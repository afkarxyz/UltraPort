//! The optional downloads: the English patch and the HD textures of each game. They are far bigger than UltraPort itself, so they are
//! files of a GitHub release of their own, and live in the player's profile, where a new version of UltraPort finds them again.
use std::{
    env, fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::Duration,
};

use sha2::{Digest, Sha256};

use crate::{
    disc::{GAMES, Game},
    runtime::{Paths, end_with_launcher, no_console},
};

/// `scripts\build-extras.ps1` writes this list with the files.
const LIST: &str = include_str!("../../../assets/extras.txt");
const RELEASES: &str = "https://github.com/afkarxyz/UltraPort/releases/download";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    English,
    Textures,
}

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Self::English => "English Patch",
            Self::Textures => "HD Textures",
        }
    }

    fn folder(self) -> &'static str {
        match self {
            Self::English => "english",
            Self::Textures => "textures",
        }
    }

    /// What the kind installs for a game, below UltraPort.Runtime or the profile's `extras`.
    fn part(self, game: &Game) -> PathBuf {
        Path::new(self.folder()).join(match self {
            Self::English => format!("{}.patch", game.serial),
            Self::Textures => game.serial.to_owned(),
        })
    }
}

#[derive(Debug)]
pub struct Extra {
    pub kind: Kind,
    pub game: &'static Game,
    pub file: &'static str,
    pub size: u64,
    sha256: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Missing,
    Installed,
    /// Installed, but not the one this version of UltraPort knows.
    Outdated,
}

/// How far a download is.
#[derive(Debug, Default)]
pub struct Progress {
    pub bytes: AtomicU64,
    pub installing: AtomicBool,
    pub cancel: AtomicBool,
}

fn list() -> &'static (&'static str, Vec<Extra>) {
    static ALL: OnceLock<(&str, Vec<Extra>)> = OnceLock::new();
    ALL.get_or_init(|| parse(LIST).expect("assets/extras.txt is damaged"))
}

pub fn all() -> &'static [Extra] {
    &list().1
}

fn parse(text: &'static str) -> Option<(&'static str, Vec<Extra>)> {
    let mut lines = text.lines().filter(|line| !line.starts_with('#') && !line.is_empty());
    let tag = lines.next()?.strip_prefix("tag ")?;
    let extras = lines
        .map(|line| {
            let fields: Vec<_> = line.split(' ').collect();
            let [kind, serial, file, size, sha256] = fields[..] else { return None };
            Some(Extra {
                kind: [Kind::English, Kind::Textures].into_iter().find(|k| k.folder() == kind)?,
                game: GAMES.iter().find(|game| game.serial == serial)?,
                file,
                size: size.parse().ok()?,
                sha256,
            })
        })
        .collect::<Option<_>>()?;
    Some((tag, extras))
}

/// Where the profile keeps its extras.
fn home(paths: &Paths) -> PathBuf {
    paths.profile.join("extras")
}

/// The installed extra: the profile's, else one that was extracted beside the game programs.
pub fn installed(paths: &Paths, kind: Kind, game: &Game) -> Option<PathBuf> {
    let part = kind.part(game);
    [home(paths), paths.runtime.clone()].into_iter().map(|folder| folder.join(&part)).find(|path| match kind {
        Kind::English => path.is_file(),
        Kind::Textures => path.is_dir(),
    })
}

/// The file that says which version of an extra the profile has.
fn mark(paths: &Paths, extra: &Extra) -> PathBuf {
    home(paths).join(extra.kind.folder()).join(format!("{}.sha256", extra.game.serial))
}

pub fn state(paths: &Paths, extra: &Extra) -> State {
    let Some(path) = installed(paths, extra.kind, extra.game) else { return State::Missing };
    // One extracted by hand has no mark, and is taken as it is.
    let known = !path.starts_with(home(paths)) || fs::read_to_string(mark(paths, extra)).is_ok_and(|sha| sha.trim() == extra.sha256);
    if known { State::Installed } else { State::Outdated }
}

fn delete(path: &Path) -> Result<(), String> {
    let result = if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) };
    match result {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(format!("Could not remove {}: {error}", path.display())),
        _ => Ok(()),
    }
}

/// Takes an extra away again, from both places it can be in.
pub fn remove(paths: &Paths, extra: &Extra) -> Result<(), String> {
    delete(&mark(paths, extra))?;
    let part = extra.kind.part(extra.game);
    delete(&home(paths).join(&part))?;
    delete(&paths.runtime.join(&part))
}

/// A tool every Windows since 10 (1803) has.
fn system_tool(name: &str) -> Result<Command, String> {
    let tool = PathBuf::from(env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join("System32").join(name);
    if !tool.is_file() {
        return Err(format!("{name} is missing from Windows. Download the file in your browser and use Install From File."));
    }
    let mut command = Command::new(tool);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    no_console(&mut command, false);
    Ok(command)
}

/// Downloads an extra and installs it. `false`: the player cancelled it. `tick` is called a few times a second.
pub fn download(paths: &Paths, extra: &Extra, progress: &Progress, tick: impl Fn()) -> Result<bool, String> {
    let folder = home(paths);
    fs::create_dir_all(&folder).map_err(|e| format!("Could not create {}: {e}", folder.display()))?;
    let file = folder.join(format!("{}.part", extra.file));
    let result = fetch(extra, &file, progress, &tick).and_then(|whole| {
        if whole {
            progress.installing.store(true, Ordering::Relaxed);
            tick();
            install(paths, &file)?;
        }
        Ok(whole)
    });
    let _ = fs::remove_file(&file);
    result
}

fn fetch(extra: &Extra, file: &Path, progress: &Progress, tick: &impl Fn()) -> Result<bool, String> {
    let _ = fs::remove_file(file);
    let mut command = system_tool("curl.exe")?;
    // ULTRAPORT_EXTRAS_URL: another place, for tests.
    let base = env::var("ULTRAPORT_EXTRAS_URL").ok().filter(|url| !url.is_empty());
    if base.is_none() {
        command.args(["--proto", "=https", "--proto-redir", "=https"]);
    }
    let base = base.unwrap_or_else(|| format!("{RELEASES}/{}", list().0));
    // -q: not the player's own curl settings.
    let mut child = command
        .args(["-q", "--fail", "--location", "--silent", "--show-error", "--user-agent", "UltraPort"])
        .args(["--connect-timeout", "20", "--speed-limit", "1000", "--speed-time", "30", "--output"])
        .arg(file)
        .arg(format!("{base}/{}", extra.file))
        .spawn()
        .map_err(|e| format!("Could not start the download: {e}"))?;
    end_with_launcher(&child);
    let status = loop {
        if progress.cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(false);
        }
        if let Some(status) = child.try_wait().map_err(|e| format!("Lost track of the download: {e}"))? {
            break status;
        }
        progress.bytes.store(fs::metadata(file).map_or(0, |m| m.len()), Ordering::Relaxed);
        tick();
        thread::sleep(Duration::from_millis(200));
    };
    if status.success() {
        return Ok(true);
    }
    let mut said = String::new();
    if let Some(mut errors) = child.stderr.take() {
        let _ = errors.read_to_string(&mut said);
    }
    Err(match status.code() {
        Some(22) => "GitHub does not have this file. It may not be published yet, or you may need a newer UltraPort.".into(),
        Some(5 | 6 | 7) => "Could not reach GitHub. Check your internet connection.".into(),
        Some(18 | 28 | 52 | 55 | 56) => "The connection was lost. Try again.".into(),
        Some(23) => "Could not write the file. Check the free space on your drive.".into(),
        _ => format!("The download failed: {}", said.trim()),
    })
}

fn sha256(path: &Path) -> Result<String, String> {
    let failed = |e| format!("Could not read {}: {e}", path.display());
    let mut file = fs::File::open(path).map_err(failed)?;
    let (mut hash, mut buffer) = (Sha256::new(), vec![0; 1 << 20]);
    loop {
        match file.read(&mut buffer).map_err(failed)? {
            0 => break,
            n => hash.update(&buffer[..n]),
        }
    }
    Ok(hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Installs one of the extras' ZIPs. Only the files of the list are taken: anything else, or a damaged one, has another SHA-256.
pub fn install(paths: &Paths, zip: &Path) -> Result<&'static Extra, String> {
    install_from(paths, zip, all())
}

fn install_from<'a>(paths: &Paths, zip: &Path, extras: &'a [Extra]) -> Result<&'a Extra, String> {
    let sha = sha256(zip)?;
    let extra = extras.iter().find(|extra| extra.sha256 == sha).ok_or_else(|| {
        let name = zip.file_name().unwrap_or_default().to_string_lossy();
        format!("{} is damaged, or not an extra for this version of UltraPort.", name.trim_end_matches(".part"))
    })?;
    let stage = home(paths).join(format!("{}.tmp", extra.file));
    let result = (|| {
        delete(&stage)?;
        fs::create_dir_all(&stage).map_err(|e| format!("Could not create {}: {e}", stage.display()))?;
        let output = system_tool("tar.exe")?
            .arg("-xf")
            .arg(zip)
            .arg("-C")
            .arg(&stage)
            .output()
            .map_err(|e| format!("Could not unpack the file: {e}"))?;
        if !output.status.success() {
            return Err(format!("Could not unpack the file: {}", String::from_utf8_lossy(&output.stderr).trim()));
        }
        let part = extra.kind.part(extra.game);
        let target = home(paths).join(&part);
        delete(&mark(paths, extra))?;
        delete(&target)?;
        let folder = target.parent().expect("a folder");
        fs::create_dir_all(folder).map_err(|e| format!("Could not create {}: {e}", folder.display()))?;
        fs::rename(stage.join("UltraPort.Runtime").join(&part), &target).map_err(|e| format!("Could not install the file: {e}"))?;
        fs::write(mark(paths, extra), extra.sha256).map_err(|e| format!("Could not install the file: {e}"))?;
        Ok(extra)
    })();
    let _ = delete(&stage);
    result
}

/// What a launcher that was closed in the middle of a download left behind.
pub fn tidy(paths: &Paths) {
    for extra in all() {
        for ending in ["part", "tmp"] {
            let _ = delete(&home(paths).join(format!("{}.{ending}", extra.file)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disc::{REBIRTH, UFE3};

    #[test]
    fn every_game_has_both_extras() {
        for game in GAMES {
            for kind in [Kind::English, Kind::Textures] {
                let extra = all().iter().find(|e| std::ptr::eq(e.game, *game) && e.kind == kind).unwrap();
                assert!(extra.size > 1 << 20 && extra.sha256.len() == 64 && extra.file.ends_with(".zip"));
            }
        }
        assert!(parse("tag x\nenglish SLUS-1 a.zip 1 00").is_none());
    }

    #[test]
    fn an_extra_is_installed_updated_and_removed() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { profile: dir.path().join("profile"), runtime: dir.path().join("runtime"), program: None };
        let source = dir.path().join("UltraPort.Runtime").join("english");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("SLPS-25441.patch"), b"DISCPAT2").unwrap();
        let zip = dir.path().join("a.zip");
        let made = system_tool("tar.exe").unwrap().args(["-a", "-cf"]).arg(&zip).arg("-C").arg(dir.path()).arg("UltraPort.Runtime").status();
        assert!(made.unwrap().success());
        let sha = Box::leak(sha256(&zip).unwrap().into_boxed_str());
        let extras = [Extra { kind: Kind::English, game: &UFE3, file: "a.zip", size: 1, sha256: sha }];

        assert_eq!(state(&paths, &extras[0]), State::Missing);
        install_from(&paths, &zip, &extras).unwrap();
        assert_eq!(state(&paths, &extras[0]), State::Installed);
        assert_eq!(fs::read(installed(&paths, Kind::English, &UFE3).unwrap()).unwrap(), b"DISCPAT2");
        assert_eq!(installed(&paths, Kind::English, &REBIRTH), None);
        assert!(!paths.profile.join("extras").join("a.zip.tmp").exists());
        // The next version of UltraPort knows another file.
        let newer = Extra { sha256: "00", ..Extra { kind: Kind::English, game: &UFE3, file: "a.zip", size: 1, sha256: sha } };
        assert_eq!(state(&paths, &newer), State::Outdated);
        // Another file is refused and changes nothing.
        assert!(install_from(&paths, &source.join("SLPS-25441.patch"), &extras).unwrap_err().contains("damaged"));
        assert_eq!(state(&paths, &extras[0]), State::Installed);
        remove(&paths, &extras[0]).unwrap();
        assert_eq!(state(&paths, &extras[0]), State::Missing);

        // Extracted by hand beside the game programs.
        fs::create_dir_all(paths.runtime.join("english")).unwrap();
        fs::copy(source.join("SLPS-25441.patch"), paths.runtime.join("english").join("SLPS-25441.patch")).unwrap();
        assert_eq!(state(&paths, &extras[0]), State::Installed);
        remove(&paths, &extras[0]).unwrap();
        assert_eq!(state(&paths, &extras[0]), State::Missing);
    }
}
