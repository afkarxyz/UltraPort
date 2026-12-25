//! The launcher's profile folder and the game program it starts.
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use image::{RgbImage, codecs::jpeg::JpegEncoder, imageops};

use crate::{
    cards,
    disc::{GAMES, Game, Scene, UFE3},
    extras::{self, Kind},
    settings::{Controls, Ini, Settings},
};

/// The running game and the hidden run that draws the backdrops.
static GAME: Mutex<Option<Child>> = Mutex::new(None);
static ARTIST: Mutex<Option<Child>> = Mutex::new(None);
static PLAYING: AtomicBool = AtomicBool::new(false);

/// Lines of `ultraport.ini` that each game has its own of.
fn disc_line(game: &Game) -> String {
    format!("disc_{}", game.serial)
}

fn slot_line(game: &Game) -> String {
    format!("save_slot_{}", game.serial)
}

#[derive(Clone, Debug)]
pub struct Paths {
    pub profile: PathBuf,
    /// UltraPort.Runtime: the game programs and their patches.
    pub runtime: PathBuf,
    /// `ULTRAPORT_GAME_EXE`, for tests.
    pub program: Option<PathBuf>,
}

impl Paths {
    /// The profile is `--data-dir`, else `ULTRAPORT_PROFILE`, else `%LOCALAPPDATA%\UltraPort`.
    pub fn discover(data_dir: Option<PathBuf>) -> io::Result<Self> {
        let exe = env::current_exe()?;
        let folder = exe.parent().ok_or_else(|| io::Error::other("Launcher directory missing"))?;
        let variable = |name| env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
        let profile = data_dir
            .or_else(|| variable("ULTRAPORT_PROFILE"))
            .or_else(|| variable("LOCALAPPDATA").map(|p| p.join("UltraPort")))
            .ok_or_else(|| io::Error::other("Set ULTRAPORT_PROFILE to choose a profile folder."))?;
        fs::create_dir_all(&profile)?;
        let program = variable("ULTRAPORT_GAME_EXE");
        Ok(Self {
            profile: std::path::absolute(profile)?,
            runtime: program
                .as_ref()
                .and_then(|program| program.parent())
                .map_or_else(|| folder.join("UltraPort.Runtime"), Path::to_owned),
            program,
        })
    }

    /// A file of the runtime that belongs to one game, when it is there.
    fn part(&self, kind: &str, game: &Game, extension: &str) -> Option<PathBuf> {
        Some(self.runtime.join(kind).join(format!("{}.{extension}", game.serial))).filter(|file| file.is_file())
    }

    /// The game the launcher last had, and its disc image. Versions with one game kept only the image.
    pub fn remembered(&self) -> (&'static Game, String) {
        let launcher = Ini::read(&self.launcher_ini());
        let source = launcher.get("game").unwrap_or_default().to_owned();
        let game = GAMES.iter().find(|game| !source.is_empty() && launcher.get(&disc_line(game)) == Some(&source));
        (game.copied().unwrap_or(&UFE3), source)
    }

    /// The disc image last used for a game, while it is still there.
    pub fn disc(&self, game: &Game) -> Option<String> {
        let source = Ini::read(&self.launcher_ini()).get(&disc_line(game))?.to_owned();
        Path::new(&source).is_file().then_some(source)
    }

    /// The disc image last chosen for each game, in the order of `GAMES`, also when the file is gone. Empty: none yet.
    pub fn sources(&self) -> Vec<String> {
        let launcher = Ini::read(&self.launcher_ini());
        GAMES.iter().map(|game| launcher.get(&disc_line(game)).unwrap_or_default().to_owned()).collect()
    }

    /// Keeps the disc image of a game; `current`: the launcher is on that game.
    pub fn save_disc(&self, game: &Game, source: &str, current: bool) -> io::Result<()> {
        let mut launcher = Ini::read(&self.launcher_ini());
        launcher.set(&disc_line(game), source);
        if current {
            launcher.set("game", source);
        }
        launcher.write(&self.launcher_ini())
    }

    /// Keeps the switches of the Extras page and nothing else.
    pub fn save_extras(&self, settings: &Settings) -> io::Result<()> {
        let mut launcher = Ini::read(&self.launcher_ini());
        settings.store_extras(&mut launcher);
        launcher.write(&self.launcher_ini())
    }

    /// Frame Rate is one choice for all games: it depends on the display, not on the game. The other settings are each game's own.
    /// A game the player has not opened yet takes it over with the rest of the settings in use.
    pub fn share_rate(&self, from: &Game) -> io::Result<()> {
        let Some(rate) = Ini::read(&self.keys_ini(from)).get("fps").map(str::to_owned) else { return Ok(()) };
        for game in GAMES.iter().filter(|game| !std::ptr::eq(**game, from) && self.keys_ini(game).is_file()) {
            let mut keys = Ini::read(&self.keys_ini(game));
            if keys.get("fps") == Some(&rate) {
                continue;
            }
            keys.set("fps", &rate);
            let mut settings = Settings::load(&Ini::default(), &keys);
            if settings.suit_rate(game) {
                keys.set("renderer", settings.renderer.0);
            }
            keys.write(&self.keys_ini(game))?;
        }
        Ok(())
    }

    /// The memory card last used for a game.
    pub fn slot(&self, game: &Game) -> String {
        let launcher = Ini::read(&self.launcher_ini());
        // The first version had only Evolution 3, and one line for it.
        let old = if std::ptr::eq(game, &UFE3) { launcher.get("save_slot") } else { None };
        cards::chosen(&self.profile, game, launcher.get(&slot_line(game)).or(old))
    }

    pub fn save_slot(&self, game: &Game, slot: &str) -> io::Result<()> {
        let mut launcher = Ini::read(&self.launcher_ini());
        launcher.set(&slot_line(game), slot);
        launcher.write(&self.launcher_ini())
    }

    /// Where the game keeps its settings, quick saves, logs and translated code.
    pub fn game_dir(&self, game: &Game) -> PathBuf {
        self.profile.join("games").join(game.serial)
    }

    pub fn launcher_ini(&self) -> PathBuf {
        self.profile.join("ultraport.ini")
    }

    pub fn keys_ini(&self, game: &Game) -> PathBuf {
        self.game_dir(game).join("keys.ini")
    }

    fn log(&self) -> PathBuf {
        self.profile.join("game.log")
    }

    pub fn load(&self, game: &Game) -> (Settings, Controls) {
        let keys = Ini::read(&self.keys_ini(game));
        (Settings::load(&Ini::read(&self.launcher_ini()), &keys), Controls::load(&keys))
    }

    /// Saves everything the launcher holds. The game's file is read again first: its own quick
    /// menu may have written lines the launcher does not know.
    pub fn save(&self, game: &Game, settings: &Settings, controls: &Controls, source: &str, slot: &str) -> io::Result<()> {
        let (mut launcher, mut keys) = (Ini::read(&self.launcher_ini()), Ini::read(&self.keys_ini(game)));
        settings.store(&mut launcher, &mut keys);
        controls.store(&mut keys);
        launcher.set("game", source);
        if !source.is_empty() {
            launcher.set(&disc_line(game), source);
        }
        launcher.set(&slot_line(game), slot);
        launcher.write(&self.launcher_ini())?;
        keys.write(&self.keys_ini(game))?;
        self.share_rate(game)
    }

    fn command(&self, game: &Game) -> Result<Command, String> {
        let program = self.program.clone().unwrap_or_else(|| self.runtime.join(game.program_file));
        if !program.is_file() {
            return Err(format!("{} is missing from UltraPort.Runtime. Extract the entire UltraPort ZIP.", game.program_file));
        }
        let mut command = Command::new(program);
        command.current_dir(&self.runtime);
        // Test switches left in the player's environment must not reach the game.
        for (name, _) in env::vars_os() {
            if name.to_string_lossy().starts_with("PS2_") {
                command.env_remove(name);
            }
        }
        command.stdin(Stdio::null());
        Ok(command)
    }

    /// The camera words the game's widescreen switch changes. Without them 16:9 only stretches the picture.
    pub fn widescreen(&self, game: &Game) -> Option<PathBuf> {
        self.part("widescreen", game, "txt")
    }

    /// The English texts and pictures the game lays over the disc while it reads it, when they are installed.
    pub fn english(&self, game: &Game) -> Option<PathBuf> {
        extras::installed(self, Kind::English, game)
    }

    /// The words in the game's jump tables that lead from the memory card check to the main menu.
    pub fn skip_intro(&self, game: &Game) -> Option<PathBuf> {
        self.part("skip-intro", game, "txt")
    }

    /// Xbox buttons for the game's own pictures; the game shows them when the setting or the controller asks for it.
    pub fn buttons(&self, game: &Game) -> Option<PathBuf> {
        self.part("buttons", game, "bin")
    }

    /// A memory card with the finished game.
    pub fn finished_save(&self, game: &Game) -> Option<PathBuf> {
        self.part("saves", game, "ps2")
    }

    pub fn slots(&self, game: &Game) -> Vec<cards::Slot> {
        cards::list(&self.profile, game, self.finished_save(game).as_deref())
    }

    /// The folder with the sharper pictures for fighters and arenas, when it is installed.
    pub fn textures(&self, game: &Game) -> Option<PathBuf> {
        extras::installed(self, Kind::Textures, game)
    }

    /// Runs the game and returns when it has ended.
    pub fn play(&self, game: &Game, source: &str, settings: &Settings, slot: &str) -> Result<(), String> {
        // Set before the pictures are stopped, so none can start in between.
        PLAYING.store(true, Ordering::SeqCst);
        let result = self.run_game(game, source, settings, slot);
        PLAYING.store(false, Ordering::SeqCst);
        result
    }

    fn run_game(&self, game: &Game, source: &str, settings: &Settings, slot: &str) -> Result<(), String> {
        stop_artwork();
        let game_dir = self.game_dir(game);
        let card = cards::file(&self.profile, game, slot);
        for folder in [&game_dir, &cards::folder(&self.profile, game)] {
            fs::create_dir_all(folder).map_err(|e| format!("Could not create {}: {e}", folder.display()))?;
        }
        let log = fs::File::create(self.log()).map_err(|e| format!("Could not write the game log: {e}"))?;
        let errors = log.try_clone().map_err(|e| format!("Could not write the game log: {e}"))?;
        let mut command = self.command(game)?;
        command
            .arg("--disc")
            .arg(source)
            .arg("--game-dir")
            .arg(&game_dir)
            .arg("--quick-dir")
            .arg(&game_dir)
            .arg("--memcard")
            .arg(&card)
            // A pad recording of every session would grow without end.
            .arg("--no-record")
            .arg(if settings.mode.0 == "fullscreen" { "--fullscreen" } else { "--window" })
            .env("PS2_WINDOW_TITLE", game.name)
            .stdout(log)
            .stderr(errors);
        if let Some(patch) = self.widescreen(game) {
            command.arg("--widescreen-patches").arg(patch);
        }
        if let Some(patch) = self.english(game).filter(|_| settings.language.0 == "english") {
            command.arg("--disc-patch").arg(patch);
        }
        if let Some(patch) = self.skip_intro(game).filter(|_| settings.skip_intro) {
            command.arg("--patches").arg(patch);
        }
        if let Some(pictures) = self.buttons(game) {
            command.arg("--button-pictures").arg(pictures);
        }
        if let Some(folder) = self.textures(game).filter(|_| settings.hd_textures) {
            command.env("PS2_TEX_PACK", folder);
        }
        if env::var_os("ULTRAPORT_TEST_HIDDEN").is_some() {
            command.env("PS2_WINDOW_HIDDEN", "1");
        }
        no_console(&mut command, false);
        let child = command.spawn().map_err(|e| format!("Could not start the game: {e}"))?;
        *GAME.lock().unwrap() = Some(child);
        let status = loop {
            let mut running = GAME.lock().unwrap();
            let Some(child) = running.as_mut() else {
                return Ok(());
            };
            match child.try_wait() {
                Ok(None) => {}
                Ok(Some(status)) => {
                    *running = None;
                    break status;
                }
                Err(error) => {
                    *running = None;
                    return Err(format!("Lost track of the game: {error}"));
                }
            }
            drop(running);
            thread::sleep(Duration::from_millis(150));
        };
        if status.success() {
            return Ok(());
        }
        Err(self.last_error().unwrap_or_else(|| format!("The game ended with {status}.")))
    }

    /// The line of the log that says why the game could not go on.
    fn last_error(&self) -> Option<String> {
        let log = fs::read(self.log()).ok()?;
        let log = String::from_utf8_lossy(&log);
        let line = log.lines().rev().find(|line| {
            ["[crash]", "[elf]", "[game]", "cannot ", "SDL:"].iter().any(|mark| line.starts_with(mark))
                && !line.starts_with("[elf] read ")
        })?;
        Some(line.chars().take(220).collect())
    }

    pub fn open_log(&self) -> Result<(), String> {
        if !self.log().is_file() {
            return Err("No game log exists yet. Start the game once first.".into());
        }
        open(self.log().as_os_str())
    }

    pub fn open_folder(&self) -> Result<(), String> {
        open(self.profile.as_os_str())
    }

    /// Settings and the end of the log, without the player's folders.
    pub fn crash_report(&self, identity: &str, settings: &Settings) -> Result<String, String> {
        let log = fs::read(self.log()).map_err(|_| "No game log exists yet. Start the game once first.".to_owned())?;
        let log = String::from_utf8_lossy(&log);
        let lines: Vec<&str> = log.lines().collect();
        // The start names the graphics card and the settings, the end the trouble.
        let (head, tail) = lines.split_at(lines.len().min(40));
        let tail = &tail[tail.len().saturating_sub(80)..];
        let mut text = format!(
            "UltraPort v{} crash report\nGame: {identity}\nDisplay: {} · {} · {} · Frame Rate {} · Widescreen {} · HD Textures {}\n\n--- game.log ---\n{}\n",
            env!("CARGO_PKG_VERSION"),
            settings.mode.1,
            settings.scale.1,
            settings.renderer.1,
            settings.rate.1,
            if settings.widescreen { "on" } else { "off" },
            if settings.hd_textures { "on" } else { "off" },
            head.join("\n"),
        );
        if !tail.is_empty() {
            text.push_str("…\n");
            text.push_str(&tail.join("\n"));
            text.push('\n');
        }
        if let Some(home) = env::var_os("USERPROFILE").and_then(|home| home.into_string().ok()).filter(|h| !h.is_empty()) {
            text = text.replace(&home, "~").replace(&home.replace('\\', "/"), "~");
        }
        Ok(text)
    }

    /// Backdrops for the start page, drawn by the game itself: hidden runs go into a few story missions, in true 16:9 and
    /// without gauges where the game's row says so, and keep some of their frames. `ready` gets each picture as soon as it exists.
    pub fn artwork(&self, game: &Game, source: &Path, ready: impl Fn(PathBuf)) -> Result<(), String> {
        let stamp = fs::metadata(source)
            .map(|m| (m.len(), m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())))
            .map_err(|e| e.to_string())?;
        // A modded disc has its own pictures.
        let cache = self.profile.join("cache").join("scenes").join(format!("{}-{:x}-{:x}", game.serial, stamp.0, stamp.1));
        fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
        // Pictures of the opening film, which earlier versions used.
        let _ = fs::remove_dir_all(self.profile.join("cache").join("artwork"));
        let picture = |scene: &Scene, frame: u32| cache.join(format!("{:02}-{frame:05}.jpg", scene.mission));
        let mut left = Vec::new();
        for scene in game.artwork {
            let mut missing = scene.frames.to_vec();
            missing.retain(|&frame| {
                let file = picture(scene, frame);
                // An empty file stands for a frame that shows nothing on this disc.
                match fs::metadata(&file) {
                    Ok(found) if found.len() > 0 => ready(file),
                    Ok(_) => {}
                    Err(_) => return true,
                }
                false
            });
            if !missing.is_empty() {
                left.push((scene, missing));
            }
        }
        if left.is_empty() {
            return Ok(());
        }
        let work = tempfile::tempdir().map_err(|e| e.to_string())?;
        let read = |file: Option<PathBuf>| file.map(fs::read_to_string).transpose().map_err(|e| e.to_string());
        let skip = read(self.skip_intro(game))?.unwrap_or_default();
        if let Some(wide) = read(self.widescreen(game).filter(|_| game.wide_artwork))? {
            let bare = |line| game.bare.iter().find(|(start, _)| str::starts_with(line, start)).map_or(line, |(_, new)| new);
            let wide: Vec<&str> = wide.lines().map(bare).collect();
            fs::write(work.path().join("wide.txt"), wide.join("\n")).map_err(|e| e.to_string())?;
        }
        for (scene, frames) in left {
            if !self.draw_scene(game, source, scene, frames, &skip, work.path(), |frame, jpeg| {
                let file = picture(scene, frame);
                if fs::write(&file, &jpeg).is_ok() && !jpeg.is_empty() {
                    ready(file);
                }
            })? {
                break;
            }
        }
        Ok(())
    }

    /// One hidden run. False when it was stopped because the player starts the game or closes the launcher.
    #[allow(clippy::too_many_arguments)]
    fn draw_scene(
        &self,
        game: &Game,
        source: &Path,
        scene: &Scene,
        mut missing: Vec<u32>,
        skip: &str,
        work: &Path,
        keep: impl Fn(u32, Vec<u8>),
    ) -> Result<bool, String> {
        let folder = work.join(scene.mission.to_string());
        fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let words = folder.join("words.txt");
        fs::write(&words, format!("{}\n{}", skip.trim_end(), game.mission_words(scene.mission)).trim_start())
            .map_err(|e| e.to_string())?;
        let wide = Some(work.join("wide.txt")).filter(|file| file.is_file());
        let last = missing.iter().max().copied().unwrap_or(0);
        let mut command = self.command(game)?;
        command
            .arg("--disc")
            .arg(source)
            .arg("--game-dir")
            .arg(&folder)
            // A new card and one clock: every run comes to the same frames.
            .arg("--memcard")
            .arg(folder.join("card.ps2"))
            .args(["--rtc", "1100000000", "--patches"])
            .arg(&words)
            .args(["--frame-every", "99999999", "--frames"])
            .arg((last + 1).to_string())
            .arg("--frames-dir")
            .arg(&folder)
            .args(game.route.iter().flat_map(|(frame, button)| ["--press".to_owned(), format!("{frame}:{button}:4")]))
            .env("PS2_SCALE", "4")
            // The patched pieces of the program are few: nothing is compiled for them.
            .env("PS2_EE_INTERP", "1")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(wide) = &wide {
            command.arg("--widescreen-patches").arg(wide).arg("--widescreen");
        }
        for frame in &missing {
            command.arg("--frame-at").arg(frame.to_string());
        }
        no_console(&mut command, true);
        {
            let mut artist = ARTIST.lock().unwrap();
            if PLAYING.load(Ordering::SeqCst) {
                return Ok(false);
            }
            let child = command.spawn().map_err(|e| e.to_string())?;
            end_with_launcher(&child);
            *artist = Some(child);
        }
        loop {
            // Looked at before the folder, so the last picture is not missed.
            let ended = match ARTIST.lock().unwrap().as_mut() {
                None => return Ok(false),
                Some(child) => !matches!(child.try_wait(), Ok(None)),
            };
            missing.retain(|&frame| {
                let raw = folder.join(format!("frame_{frame:05}.ppm"));
                let Some(image) = fs::read(&raw).ok().and_then(|bytes| read_ppm(&bytes)) else {
                    return true;
                };
                let _ = fs::remove_file(raw);
                if let Ok(jpeg) = backdrop(&image, wide.is_some()) {
                    keep(frame, jpeg);
                }
                false
            });
            if missing.is_empty() || ended {
                stop_artwork();
                return if missing.is_empty() { Ok(true) } else { Err("The game could not draw its backdrops.".into()) };
            }
            thread::sleep(Duration::from_millis(250));
        }
    }
}

/// A whole binary PPM, or nothing while the game still writes it.
fn read_ppm(bytes: &[u8]) -> Option<RgbImage> {
    let mut at = 0;
    let mut word = || {
        let start = at + bytes.get(at..)?.iter().position(|b| !b.is_ascii_whitespace())?;
        let end = start + bytes[start..].iter().position(u8::is_ascii_whitespace)?;
        at = end;
        std::str::from_utf8(&bytes[start..end]).ok()
    };
    if word()? != "P6" {
        return None;
    }
    let (width, height): (u32, u32) = (word()?.parse().ok()?, word()?.parse().ok()?);
    word()?;
    let pixels = bytes.get(at + 1..)?;
    (pixels.len() == width as usize * height as usize * 3).then(|| RgbImage::from_raw(width, height, pixels.to_vec()))?
}

/// A frame drawn for 16:9 as a widescreen television shows it, or the 16:9 middle of a 4:3 one. Empty for a frame with next
/// to nothing in it.
fn backdrop(frame: &RgbImage, wide: bool) -> Result<Vec<u8>, String> {
    let height = if wide { frame.height() } else { frame.height() * 3 / 4 };
    let middle = imageops::crop_imm(frame, 0, (frame.height() - height) / 2, frame.width(), height).to_image();
    let picture = imageops::resize(&middle, 1920, 1080, imageops::FilterType::Lanczos3);
    let lights: Vec<f32> = picture.pixels().step_by(97).map(|p| p.0.iter().map(|&v| f32::from(v)).sum::<f32>() / 3.0).collect();
    let mean = lights.iter().sum::<f32>() / lights.len() as f32;
    let spread = (lights.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / lights.len() as f32).sqrt();
    if spread < 10.0 {
        return Ok(Vec::new());
    }
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 92).encode_image(&picture).map_err(|e| e.to_string())?;
    Ok(jpeg)
}

pub fn stop_artwork() {
    if let Some(mut child) = ARTIST.lock().unwrap().take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Closes the game's window, which writes the memory card, and ends it by force after five seconds.
pub fn stop_game() {
    let Some(id) = GAME.lock().unwrap().as_ref().map(Child::id) else {
        return;
    };
    close_windows(id);
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        if GAME.lock().unwrap().as_ref().map(Child::id) != Some(id) {
            return;
        }
        thread::sleep(Duration::from_millis(100));
    }
    if let Some(child) = GAME.lock().unwrap().as_mut().filter(|child| child.id() == id) {
        let _ = child.kill();
    }
}

#[cfg(windows)]
fn close_windows(process: u32) {
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM},
        UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, PostMessageW, WM_CLOSE},
    };
    unsafe extern "system" fn close(window: HWND, process: LPARAM) -> i32 {
        let mut owner = 0;
        // SAFETY: Windows hands this callback a live window, and `owner` outlives the call.
        unsafe {
            GetWindowThreadProcessId(window, &mut owner);
            if owner == process as u32 {
                PostMessageW(window, WM_CLOSE, 0, 0);
            }
        }
        1
    }
    // SAFETY: the callback matches the signature and only uses the process id it is given.
    unsafe {
        EnumWindows(Some(close), process as LPARAM);
    }
}

#[cfg(not(windows))]
fn close_windows(_: u32) {}

/// Windows ends the process when the launcher is gone, however that ended.
#[cfg(windows)]
pub fn end_with_launcher(child: &Child) {
    use std::{os::windows::io::AsRawHandle, ptr, sync::OnceLock};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectExtendedLimitInformation, SetInformationJobObject,
    };
    static JOB: OnceLock<usize> = OnceLock::new();
    // SAFETY: the structure is plain data and its size is passed along. The job is never closed: the end of this process does that.
    unsafe {
        let job = *JOB.get_or_init(|| {
            let job = CreateJobObjectW(ptr::null(), ptr::null());
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = size_of_val(&limits) as u32;
            SetInformationJobObject(job, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size);
            job as usize
        });
        AssignProcessToJobObject(job as _, child.as_raw_handle() as _);
    }
}

#[cfg(not(windows))]
pub fn end_with_launcher(_: &Child) {}

pub fn no_console(command: &mut Command, background: bool) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};
        command.creation_flags(CREATE_NO_WINDOW | if background { BELOW_NORMAL_PRIORITY_CLASS } else { 0 });
    }
    #[cfg(not(windows))]
    let _ = (command, background);
}

fn open(target: &std::ffi::OsStr) -> Result<(), String> {
    Command::new("explorer.exe").arg(target).spawn().map(|_| ()).map_err(|e| format!("Could not open it: {e}"))
}

pub fn open_coffee() -> Result<(), String> {
    Command::new("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", "https://afkarxyz.gumroad.com/coffee"])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Could not open the browser: {e}"))
}

pub fn copy_to_clipboard(text: &str) -> Result<(), String> {
    use io::Write;
    let mut command = Command::new("clip.exe");
    command.stdin(Stdio::piped());
    no_console(&mut command, false);
    let failed = |e| format!("Could not copy to the clipboard: {e}");
    let mut child = command.spawn().map_err(failed)?;
    if let Some(mut input) = child.stdin.take() {
        // clip.exe reads UTF-16 when it starts with a byte order mark.
        let bytes: Vec<u8> = std::iter::once(0xFEFF).chain(text.encode_utf16()).flat_map(u16::to_le_bytes).collect();
        input.write_all(&bytes).map_err(failed)?;
    }
    if child.wait().map_err(failed)?.success() { Ok(()) } else { Err("Could not copy to the clipboard.".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ppm_counts_only_when_it_is_whole() {
        let mut file = b"P6\n2 1\n255\n".to_vec();
        file.extend([10, 20, 30, 32, 9, 60]);
        assert_eq!(read_ppm(&file).unwrap().get_pixel(1, 0).0, [32, 9, 60]);
        assert!(read_ppm(&file[..file.len() - 1]).is_none());
        assert!(read_ppm(b"P6\n2").is_none());
    }

    #[test]
    fn english_is_offered_only_when_installed() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { profile: dir.path().to_owned(), runtime: dir.path().to_owned(), program: None };
        assert_eq!(paths.english(&crate::disc::UFE3), None);
        fs::create_dir(dir.path().join("english")).unwrap();
        let file = dir.path().join("english").join("SLPS-25441.patch");
        fs::write(&file, b"x").unwrap();
        assert_eq!(paths.english(&crate::disc::UFE3), Some(file));
    }

    #[test]
    fn hd_textures_are_offered_for_the_games_that_have_them() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { profile: dir.path().to_owned(), runtime: dir.path().to_owned(), program: None };
        assert_eq!(paths.textures(&UFE3), None);
        let folder = dir.path().join("textures").join("SLPS-25441");
        fs::create_dir_all(&folder).unwrap();
        assert_eq!(paths.textures(&UFE3), Some(folder));
        assert_eq!(paths.textures(&crate::disc::REBIRTH), None);
    }

    #[test]
    fn every_game_gets_the_frame_rate() {
        use crate::disc::{REBIRTH, UFE2};
        use crate::settings::{RATES, RENDERERS, SCALES};
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { profile: dir.path().to_owned(), runtime: dir.path().to_owned(), program: None };
        let (mut settings, controls) = paths.load(&UFE3);
        settings.scale = SCALES[3];
        paths.save(&REBIRTH, &settings, &controls, "", "").unwrap();
        settings.scale = SCALES[1];
        settings.rate = RATES[9];
        paths.save(&UFE3, &settings, &controls, "", "").unwrap();
        let rebirth = paths.load(&REBIRTH).0;
        assert_eq!((rebirth.rate, rebirth.scale, rebirth.renderer), (RATES[9], SCALES[3], RENDERERS[1]));
        assert!(!paths.keys_ini(&UFE2).exists());
        // The player's own choice of the renderer stays.
        let mut rebirth = rebirth;
        rebirth.renderer = RENDERERS[0];
        paths.save(&REBIRTH, &rebirth, &controls, "", "").unwrap();
        paths.save(&UFE3, &settings, &controls, "", "").unwrap();
        assert_eq!(paths.load(&REBIRTH).0.renderer, RENDERERS[0]);
    }

    #[test]
    fn each_game_keeps_its_disc_and_card() {
        use crate::disc::{REBIRTH, UFE2};
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { profile: dir.path().to_owned(), runtime: dir.path().to_owned(), program: None };
        assert_eq!(paths.remembered(), (&UFE3, String::new()));
        // A profile of the version with one game.
        let disc = |name: &str| {
            let file = dir.path().join(name);
            fs::write(&file, b"x").unwrap();
            file.to_string_lossy().into_owned()
        };
        let (three, rebirth) = (disc("3.iso"), disc("Rebirth.iso"));
        fs::write(paths.launcher_ini(), format!("game = {three}\nsave_slot = my-progress\n")).unwrap();
        assert_eq!(paths.remembered(), (&UFE3, three.clone()));
        let (settings, controls) = paths.load(&UFE3);
        paths.save(&UFE3, &settings, &controls, &three, "my-progress").unwrap();
        paths.save(&REBIRTH, &settings, &controls, &rebirth, "my-progress").unwrap();
        assert_eq!(paths.remembered(), (&REBIRTH, rebirth.clone()));
        assert_eq!((paths.disc(&UFE3), paths.disc(&REBIRTH)), (Some(three.clone()), Some(rebirth.clone())));
        fs::remove_file(&rebirth).unwrap();
        assert_eq!(paths.disc(&REBIRTH), None);
        assert_eq!(paths.disc(&UFE2), None);
    }

    #[test]
    fn a_4_3_frame_gives_its_middle() {
        let frame = RgbImage::from_fn(640, 480, |x, y| image::Rgb(if y < 60 || y >= 420 { [255, 0, 0] } else { [0, (x % 256) as u8, 0] }));
        let picture = image::load_from_memory(&backdrop(&frame, false).unwrap()).unwrap().to_rgb8();
        assert_eq!(picture.dimensions(), (1920, 1080));
        assert!(picture.get_pixel(960, 20).0[0] < 40 && picture.get_pixel(960, 1060).0[0] < 40);
    }

    #[test]
    fn the_report_hides_the_players_folder() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { profile: dir.path().to_owned(), runtime: PathBuf::new(), program: None };
        assert!(paths.crash_report("SLPS-25441", &Settings::default()).is_err());
        let home = env::var("USERPROFILE").unwrap_or_default();
        let log: String = (0..300).map(|i| format!("line {i} {home}\\x\n")).collect();
        fs::write(paths.log(), log).unwrap();
        let report = paths.crash_report("SLPS-25441", &Settings::default()).unwrap();
        assert!(report.contains("line 0 ") && report.contains("line 299 ") && !report.contains("line 100 "));
        assert!(home.is_empty() || !report.contains(&home));
    }
}
