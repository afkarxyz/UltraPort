//! Which game a PlayStation 2 disc image holds.
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

const SECTOR: u64 = 2048;

/// A game this build can run.
#[derive(Debug, PartialEq, Eq)]
pub struct Game {
    /// The file SYSTEM.CNF starts.
    pub boot: &'static str,
    pub serial: &'static str,
    /// The same disc sold again under another number: its boot file and what it was sold as.
    reprints: &'static [(&'static str, &'static str)],
    pub name: &'static str,
    /// The name where the series goes without saying.
    pub short: &'static str,
    /// The translated game, in UltraPort.Runtime.
    pub program_file: &'static str,
    /// Pictures the game draws in a second.
    pub fps: u32,
    /// Too much for the built-in renderer at 3x and 4x when pictures in between are added.
    pub heavy: bool,
    /// FNV-1a of the unmodified program.
    checksum: u64,
    /// Launcher backdrops, in the order they are shown.
    pub artwork: &'static [Scene],
    /// The backdrops are drawn in 16:9.
    pub wide_artwork: bool,
    /// Lines of the widescreen patch (their starts, and the lines used instead) that leave the gauges, FIGHT! and the
    /// other signs out of the picture: the classes' drawing functions become ones that do nothing.
    pub bare: &'static [(&'static str, &'static str)],
    /// The word that says which story mission comes next, and what is added to the mission's number, counted from 0.
    mission: (&'static str, u32),
    /// The word that says which story, counted from 0, in the game that has several: its missions are numbered story x 100 + stage.
    story: Option<&'static str>,
    /// The way from power on into the story: the frame and the button of each press.
    pub route: &'static [(u32, &'static str)],
}

/// A story mission and the frames of it, counted from power on, that make good pictures.
#[derive(Debug, PartialEq, Eq)]
pub struct Scene {
    pub mission: u32,
    pub frames: &'static [u32],
}

const fn scene(mission: u32, frames: &'static [u32]) -> Scene {
    Scene { mission, frames }
}

impl Game {
    /// The lines for `--patches` that lead the story to one mission.
    pub fn mission_words(&self, mission: u32) -> String {
        let (word, base) = self.mission;
        match self.story {
            Some(story) => format!("1 {story} 4 {:x}\n1 {word} 4 {:x}\n", mission / 100 - 1, base + mission % 100 - 1),
            None => format!("1 {word} 4 {:x}\n", base + mission - 1),
        }
    }

    pub fn pictures(&self) -> usize {
        self.artwork.iter().map(|scene| scene.frames.len()).sum()
    }
}

pub static UFE3: Game = Game {
    boot: "SLPS_254.41",
    serial: "SLPS-25441",
    reprints: &[("SLPS_257.99", "Banpresto Best")],
    name: "Ultraman Fighting Evolution 3",
    short: "Evolution 3",
    program_file: "UltraPort.Game.exe",
    fps: 60,
    heavy: false,
    checksum: 0x7ebc_aa23_1018_6dd7,
    // Gaia, Dyna, Tiga and Golza, Ultraman and Zetton, Evil Tiga and Tiga, King Joe and Seven, Cosmos.
    artwork: &[
        scene(9, &[2390, 2500]),
        scene(15, &[1970, 2260]),
        scene(7, &[2240, 2310]),
        scene(1, &[2400, 2430]),
        scene(13, &[1960, 2210]),
        scene(2, &[2150, 2660]),
        scene(10, &[2840]),
    ],
    wide_artwork: true,
    bare: &[("1 47a3c0 ", "1 47a3c0 4 00200488 00244ef8"), ("1 47a3f0 ", "1 47a3f0 4 00200488 0024a290")],
    mission: ("3d4c1c", 0),
    story: None,
    // Ultra Mode, the story, and past its briefing.
    route: &[(450, "circle"), (700, "circle"), (1300, "circle"), (1500, "circle")],
};

/// The backdrops are the films before the fights, which have no gauges. Some are videos made for 4:3, so the middle of the 4:3
/// picture is shown.
pub static REBIRTH: Game = Game {
    boot: "SLPS_255.29",
    serial: "SLPS-25529",
    reprints: &[("SLPS_258.00", "Banpresto Best")],
    name: "Ultraman Fighting Evolution Rebirth",
    short: "Rebirth",
    program_file: "UltraPort.Game.Rebirth.exe",
    fps: 30,
    heavy: true,
    checksum: 0x7fdc_f7d1_58fe_cc21,
    // Cosmos and Neo Chaos Darkness, Ultraman and Gomora, Tyrant and Taro, EX Gomora and Cosmos, Gaia and Bullton, Ultraman,
    // Cosmos.
    artwork: &[
        scene(13, &[1900, 2300]),
        scene(2, &[2200, 2850]),
        scene(6, &[2650, 3300]),
        scene(10, &[2050, 2900]),
        scene(9, &[2150, 2500]),
        scene(1, &[3100, 3300]),
        scene(11, &[2700]),
    ],
    wide_artwork: false,
    bare: &[],
    // The first two entries of the table that gives each episode its module: the second one keeps its value.
    mission: ("314f08", 0x10000),
    story: None,
    // Ultra Mode, NO to the lesson, and the first episode.
    route: &[(460, "circle"), (560, "right"), (600, "circle"), (850, "circle"), (1000, "circle")],
};

pub static UFE2: Game = Game {
    boot: "SLPS_251.55",
    serial: "SLPS-25155",
    reprints: &[("SLPS_734.22", "PlayStation 2 the Best"), ("SCPS_550.46", "Asian Edition")],
    name: "Ultraman Fighting Evolution 2",
    short: "Evolution 2",
    program_file: "UltraPort.Game.Evolution2.exe",
    fps: 60,
    heavy: false,
    checksum: 0x34bb_f33c_a3a3_4165,
    // Zetton and Ultraman, Tyrant and Taro, King Joe and Seven, Bemstar and Jack, Gomora and Ultraman, Magma and Seven, Ultraman and
    // Dada at sunset, Leo and Magma.
    artwork: &[
        scene(308, &[2560]),
        scene(301, &[2840, 3040]),
        scene(202, &[2520, 2640]),
        scene(304, &[2680, 2840]),
        scene(105, &[2560, 3000]),
        scene(306, &[2840, 3080]),
        scene(302, &[2720]),
        scene(307, &[2840]),
    ],
    wide_artwork: true,
    // The middle that the 2D parts are squeezed towards moves far off the screen, and they go with it.
    bare: &[("1 f00dc ", "1 f00dc 4 3c0d0002 3c0d0002")],
    mission: ("3e6fb4", 0),
    story: Some("3e6fb0"),
    // Ultra Mode, a story, past its film, and past the briefing.
    route: &[(340, "down"), (370, "circle"), (700, "circle"), (1010, "circle"), (2300, "circle")],
};

/// Shop demos, which hold only a piece of a game and another program.
const TRIALS: &[&str] = &["SLPM_601.90", "SLPM_610.93"];

pub static GAMES: &[&Game] = &[&UFE2, &UFE3, &REBIRTH];

#[derive(Clone, Debug)]
pub struct Disc {
    pub game: &'static Game,
    /// The disc's own number, of the first edition or a reprint.
    pub serial: String,
    /// The program differs from the retail disc: a mod. Its size must still match.
    pub modified: bool,
}

impl Disc {
    pub fn open(path: &Path) -> Result<Self, String> {
        if !path.is_file() {
            return Err("The disc image could not be found. Choose the ISO again.".into());
        }
        let mut file = File::open(path).map_err(|e| format!("Could not open the disc image: {e}"))?;
        let not_ps2 = || "This is not a PlayStation 2 disc image (.iso).".to_owned();
        let config = read_file(&mut file, "SYSTEM.CNF").map_err(|_| not_ps2())?;
        let boot = boot_name(&String::from_utf8_lossy(&config)).ok_or_else(not_ps2)?;
        let serial = boot.replace('_', "-").replace('.', "");
        if TRIALS.contains(&boot.as_str()) {
            return Err(format!("This disc is {serial}, a trial version. UltraPort needs the full game: {}.", supported()));
        }
        let edition = |game: &Game| game.reprints.iter().find(|(name, _)| *name == boot).map(|(_, edition)| *edition);
        let game = GAMES
            .iter()
            .find(|game| game.boot == boot || edition(game).is_some())
            .ok_or_else(|| format!("This disc is {serial}. UltraPort runs {}.", supported()))?;
        let program = read_file(&mut file, &boot)
            .map_err(|e| format!("Could not read the game program from the disc image: {e}"))?;
        if !program.starts_with(b"\x7fELF") {
            return Err("The game program on this disc image is damaged.".into());
        }
        let modified = fnv1a(&program) != game.checksum;
        // A reprint is known only by its number. The translated code fits one program, so another one is not started.
        if let (true, Some(edition)) = (modified, edition(game)) {
            return Err(format!(
                "This disc is the {edition} edition of {} ({serial}), and its program is not the one UltraPort was made from. Use {}.",
                game.name, game.serial
            ));
        }
        Ok(Self { game, serial, modified })
    }

    pub fn identity(&self) -> String {
        if self.modified { format!("{}  ·  Modified", self.serial) } else { self.serial.clone() }
    }
}

fn supported() -> String {
    let games: Vec<_> = GAMES.iter().map(|game| format!("{} ({})", game.name, game.serial)).collect();
    let (last, others) = games.split_last().expect("a game");
    format!("{} and {last}", others.join(", "))
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3))
}

/// `BOOT2 = cdrom0:\SLPS_254.41;1` gives `SLPS_254.41`.
fn boot_name(config: &str) -> Option<String> {
    let line = config.lines().find(|line| line.trim_start().starts_with("BOOT2"))?;
    let path = line.split_once('=')?.1.trim();
    let name = path.rsplit(['\\', '/', ':']).next()?.split(';').next()?.trim();
    (!name.is_empty()).then(|| name.to_ascii_uppercase())
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn read_at(file: &mut File, sector: u32, size: u32) -> io::Result<Vec<u8>> {
    // Far above anything this reads whole (a directory, SYSTEM.CNF, a program), so a damaged
    // directory cannot ask for gigabytes.
    if size > 64 << 20 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "a file entry is too large"));
    }
    file.seek(SeekFrom::Start(u64::from(sector) * SECTOR))?;
    let mut bytes = vec![0; size as usize];
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// Reads a file of the ISO 9660 root folder.
fn read_file(file: &mut File, name: &str) -> io::Result<Vec<u8>> {
    let volume = read_at(file, 16, 2048)?;
    if &volume[1..6] != b"CD001" {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "not an ISO 9660 image"));
    }
    let root = read_at(file, u32_at(&volume, 158), u32_at(&volume, 166))?;
    let mut at = 0;
    while at < root.len() {
        let length = usize::from(root[at]);
        if length == 0 {
            at = (at / 2048 + 1) * 2048;
            continue;
        }
        if length < 34 || at + length > root.len() {
            break;
        }
        let end = (at + 33 + usize::from(root[at + 32])).min(at + length);
        let entry = String::from_utf8_lossy(&root[at + 33..end]).into_owned();
        if entry.split(';').next().is_some_and(|n| n.eq_ignore_ascii_case(name)) {
            return read_at(file, u32_at(&root, at + 2), u32_at(&root, at + 10));
        }
        at += length;
    }
    Err(io::Error::new(io::ErrorKind::NotFound, format!("{name} is missing")))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A small ISO whose root folder holds SYSTEM.CNF and one program.
    pub fn image(boot: &str, program: &[u8]) -> Vec<u8> {
        let config = format!("BOOT2 = cdrom0:\\{boot};1\r\nVER = 1.00\r\n");
        let mut iso = vec![0u8; 24 * 2048];
        let volume = 16 * 2048;
        iso[volume + 1..volume + 6].copy_from_slice(b"CD001");
        iso[volume + 158..volume + 162].copy_from_slice(&20u32.to_le_bytes());
        iso[volume + 166..volume + 170].copy_from_slice(&2048u32.to_le_bytes());
        let mut at = 20 * 2048;
        for (name, sector, size) in [("SYSTEM.CNF;1".to_owned(), 21u32, config.len()), (format!("{boot};1"), 22, program.len())] {
            let length = 33 + name.len() + 1;
            iso[at] = length as u8;
            iso[at + 2..at + 6].copy_from_slice(&sector.to_le_bytes());
            iso[at + 10..at + 14].copy_from_slice(&(size as u32).to_le_bytes());
            iso[at + 32] = name.len() as u8;
            iso[at + 33..at + 33 + name.len()].copy_from_slice(name.as_bytes());
            at += length;
        }
        iso[21 * 2048..21 * 2048 + config.len()].copy_from_slice(config.as_bytes());
        iso[22 * 2048..22 * 2048 + program.len()].copy_from_slice(program);
        iso
    }

    fn open(bytes: &[u8]) -> Result<Disc, String> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("disc.iso");
        std::fs::write(&path, bytes).unwrap();
        Disc::open(&path)
    }

    #[test]
    fn a_changed_program_is_a_mod() {
        let disc = open(&image("SLPS_254.41", b"\x7fELF changed")).unwrap();
        assert_eq!(disc.game.serial, "SLPS-25441");
        assert!(disc.modified);
        assert_eq!(open(&image("SLPS_255.29", b"\x7fELF")).unwrap().game.serial, "SLPS-25529");
        assert_eq!(open(&image("SLPS_251.55", b"\x7fELF")).unwrap().game.serial, "SLPS-25155");
    }

    #[test]
    fn other_discs_are_named() {
        let other = open(&image("SLUS_200.01", b"\x7fELF")).unwrap_err();
        assert!(other.contains("SLUS-20001") && other.contains("(SLPS-25155), Ultraman") && other.contains("(SLPS-25441) and Ultraman"));
        let trial = open(&image("SLPM_610.93", b"\x7fELF")).unwrap_err();
        assert!(trial.contains("SLPM-61093, a trial"));
        assert!(open(b"not a disc").unwrap_err().contains("not a PlayStation 2"));
        assert!(open(&image("SLPS_254.41", b"zeros")).unwrap_err().contains("damaged"));
    }

    #[test]
    fn a_reprint_needs_the_same_program() {
        let other = open(&image("SLPS_257.99", b"\x7fELF changed")).unwrap_err();
        assert!(other.contains("Banpresto Best") && other.contains("(SLPS-25799)") && other.contains("Use SLPS-25441"));
        let mut boots: Vec<_> = GAMES.iter().flat_map(|g| g.reprints.iter().map(|r| r.0).chain([g.boot])).chain(TRIALS.iter().copied()).collect();
        boots.sort_unstable();
        boots.dedup();
        assert_eq!(boots.len(), 9);
    }

    #[test]
    fn missions_become_words() {
        assert_eq!(UFE3.mission_words(9), "1 3d4c1c 4 8\n");
        assert_eq!(REBIRTH.mission_words(13), "1 314f08 4 1000c\n");
        assert_eq!(UFE2.mission_words(308), "1 3e6fb0 4 2\n1 3e6fb4 4 7\n");
    }

    /// The lines replaced to hide the gauges are really in the widescreen patches.
    #[test]
    fn bare_lines_exist() {
        for game in GAMES {
            let patch = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../patches/widescreen/{}.txt", game.serial));
            let patch = std::fs::read_to_string(patch).unwrap();
            for (start, _) in game.bare {
                assert_eq!(patch.lines().filter(|line| line.starts_with(start)).count(), 1, "{} {start}", game.serial);
            }
        }
    }

    /// `ULTRAPORT_TEST_ISO=<retail image>` checks a real disc, and `;` separates several.
    #[test]
    fn the_retail_disc_is_not_a_mod() {
        if let Some(path) = std::env::var_os("ULTRAPORT_TEST_ISO") {
            for path in std::env::split_paths(&path) {
                assert!(!Disc::open(&path).unwrap().modified, "{}", path.display());
            }
        }
    }
}
