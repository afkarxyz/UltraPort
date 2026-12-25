//! Memory cards: each save slot is one PS2 memory card file, in the format PCSX2 also uses.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::disc::Game;

pub const DEFAULT: &str = "my-progress";
/// The finished save that comes with UltraPort. An imported card never gets this name: its `%` would become `-`.
pub const COMPLETE: &str = "100% Complete";
/// 16384 pages of 512 bytes, each with 16 spare bytes.
const CARD_SIZE: u64 = 16384 * 528;
const MAGIC: &[u8] = b"Sony PS2 Memory Card Format ";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    /// The file name without `.ps2`.
    pub id: String,
    pub label: String,
    pub has_save: bool,
}

pub fn folder(profile: &Path, game: &Game) -> PathBuf {
    profile.join("saves").join(game.serial)
}

pub fn file(profile: &Path, game: &Game, id: &str) -> PathBuf {
    folder(profile, game).join(format!("{id}.ps2"))
}

/// The slot the launcher remembers, or the player's own when that card is gone.
pub fn chosen(profile: &Path, game: &Game, remembered: Option<&str>) -> String {
    remembered.filter(|id| is_card(&file(profile, game, id))).unwrap_or(DEFAULT).to_owned()
}

/// The player's own card first, then the finished save when UltraPort has one for the game, then the imported ones by name.
pub fn list(profile: &Path, game: &Game, finished: Option<&Path>) -> Vec<Slot> {
    let mut slots = vec![Slot {
        id: DEFAULT.into(),
        label: "My Progress".into(),
        has_save: holds_save(&file(profile, game, DEFAULT), game),
    }];
    if finished.is_some() || is_card(&file(profile, game, COMPLETE)) {
        slots.push(Slot { id: COMPLETE.into(), label: COMPLETE.into(), has_save: true });
    }
    let mut imported: Vec<Slot> = fs::read_dir(folder(profile, game))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let id = path.file_stem()?.to_str()?.to_owned();
            let is_card = path.extension()?.eq_ignore_ascii_case("ps2") && id != DEFAULT && id != COMPLETE && is_card(&path);
            is_card.then(|| Slot { label: id.clone(), has_save: holds_save(&path, game), id })
        })
        .collect();
    imported.sort_by_key(|slot| slot.id.to_lowercase());
    slots.append(&mut imported);
    slots
}

fn is_card(path: &Path) -> bool {
    use io::Read;
    let mut start = [0; MAGIC.len()];
    fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == CARD_SIZE)
        && fs::File::open(path).and_then(|mut f| f.read_exact(&mut start)).is_ok()
        && start == MAGIC
}

/// A save's folder on the card is named after the game's serial.
fn holds_save(path: &Path, game: &Game) -> bool {
    let serial = game.serial.as_bytes();
    fs::read(path).is_ok_and(|card| card.windows(serial.len()).any(|bytes| bytes == serial))
}

/// Puts the finished save into its slot. The player saves on this copy, so one that is already there stays as it is.
pub fn unpack(profile: &Path, game: &Game, finished: Option<&Path>) -> Result<(), String> {
    let target = file(profile, game, COMPLETE);
    if is_card(&target) {
        return Ok(());
    }
    let finished = finished.ok_or("The finished save is missing from UltraPort.Runtime. Extract the entire UltraPort ZIP.")?;
    fs::create_dir_all(folder(profile, game)).map_err(|e| format!("Could not create the saves folder: {e}"))?;
    copy(finished, &target)
}

/// Copies a card into a new slot and returns the slot's id.
pub fn import(profile: &Path, game: &Game, source: &Path) -> Result<String, String> {
    if !is_card(source) {
        return Err("This is not a formatted 8 MB PS2 memory card (.ps2). PCSX2 keeps its cards in its memcards folder.".into());
    }
    let folder = folder(profile, game);
    fs::create_dir_all(&folder).map_err(|e| format!("Could not create the saves folder: {e}"))?;
    let name: String = source
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .chars()
        .map(|c| if c.is_alphanumeric() || " -_()".contains(c) { c } else { '-' })
        .take(48)
        .collect();
    let name = match name.trim() {
        "" => "Imported Card",
        name => name,
    };
    let id = (1..)
        .map(|n| if n == 1 { name.to_owned() } else { format!("{name} ({n})") })
        .find(|id| !id.eq_ignore_ascii_case(DEFAULT) && !folder.join(format!("{id}.ps2")).exists())
        .unwrap_or_default();
    copy(source, &folder.join(format!("{id}.ps2")))?;
    Ok(id)
}

pub fn export(profile: &Path, game: &Game, id: &str, target: &Path) -> Result<(), String> {
    let source = file(profile, game, id);
    if !source.is_file() {
        return Err("This slot has no memory card yet. Save once in the game first.".into());
    }
    if same_file(&source, target) {
        return Err("Choose a place outside UltraPort's own saves folder.".into());
    }
    copy(&source, target)
}

fn same_file(a: &Path, b: &Path) -> bool {
    matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
}

/// Copies beside the target first, so a failed copy never leaves half a card in its place.
fn copy(source: &Path, target: &Path) -> Result<(), String> {
    let run = || -> io::Result<()> {
        let folder = target.parent().ok_or_else(|| io::Error::other("missing folder"))?;
        let staged = tempfile::NamedTempFile::new_in(folder)?;
        fs::copy(source, staged.path())?;
        staged.persist(target).map_err(|e| e.error)?;
        Ok(())
    };
    run().map_err(|e| format!("Could not copy the memory card: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disc::UFE3;

    fn card(save: bool) -> Vec<u8> {
        let mut bytes = vec![0xFF; CARD_SIZE as usize];
        bytes[..MAGIC.len()].copy_from_slice(MAGIC);
        if save {
            bytes[90_000..90_012].copy_from_slice(b"BISLPS-25441");
        }
        bytes
    }

    #[test]
    fn cards_import_select_and_export() {
        let dir = tempfile::tempdir().unwrap();
        let profile = dir.path().join("profile");
        let mine = dir.path().join("Mcd001.ps2");
        fs::write(&mine, card(true)).unwrap();

        assert_eq!(list(&profile, &UFE3, None).len(), 1);
        assert_eq!(import(&profile, &UFE3, &mine).unwrap(), "Mcd001");
        assert_eq!(import(&profile, &UFE3, &mine).unwrap(), "Mcd001 (2)");
        let slots = list(&profile, &UFE3, None);
        assert_eq!(slots.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), [DEFAULT, "Mcd001", "Mcd001 (2)"]);
        assert!(!slots[0].has_save && slots[1].has_save);

        assert_eq!(chosen(&profile, &UFE3, Some("Mcd001")), "Mcd001");
        assert_eq!(chosen(&profile, &UFE3, Some("gone")), DEFAULT);
        assert_eq!(chosen(&profile, &UFE3, None), DEFAULT);

        let out = dir.path().join("out.ps2");
        export(&profile, &UFE3, "Mcd001", &out).unwrap();
        assert_eq!(fs::read(&out).unwrap(), card(true));
        assert!(export(&profile, &UFE3, DEFAULT, &out).is_err());
        assert!(export(&profile, &UFE3, "Mcd001", &file(&profile, &UFE3, "Mcd001")).is_err());
        assert_eq!(fs::read(file(&profile, &UFE3, "Mcd001")).unwrap().len() as u64, CARD_SIZE);
    }

    /// The saves that come with UltraPort are whole cards with a save of their game.
    #[test]
    fn the_finished_save_is_copied_once() {
        let dir = tempfile::tempdir().unwrap();
        for game in crate::disc::GAMES {
            let finished = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../patches/saves/{}.ps2", game.serial));
            assert!(is_card(&finished) && holds_save(&finished, game));
            let slots = list(dir.path(), game, Some(&finished));
            assert_eq!(slots.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), [DEFAULT, COMPLETE]);
            assert_eq!(chosen(dir.path(), game, Some(COMPLETE)), DEFAULT);
            unpack(dir.path(), game, Some(&finished)).unwrap();
            assert_eq!(chosen(dir.path(), game, Some(COMPLETE)), COMPLETE);
            // What the player saved on it stays.
            fs::write(file(dir.path(), game, COMPLETE), card(true)).unwrap();
            unpack(dir.path(), game, Some(&finished)).unwrap();
            assert_eq!(fs::read(file(dir.path(), game, COMPLETE)).unwrap(), card(true));
            assert_eq!(list(dir.path(), game, None).len(), 2);
        }
        assert!(unpack(&dir.path().join("other"), &UFE3, None).is_err());
        assert_eq!(import(dir.path(), &UFE3, &file(dir.path(), &UFE3, COMPLETE)).unwrap(), "100- Complete");
    }

    #[test]
    fn an_import_never_replaces_the_players_card() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("My-Progress.ps2");
        fs::write(&source, card(false)).unwrap();
        assert_eq!(import(dir.path(), &UFE3, &source).unwrap(), "My-Progress (2)");
        fs::write(&source, b"short").unwrap();
        assert!(import(dir.path(), &UFE3, &source).is_err());
    }
}
