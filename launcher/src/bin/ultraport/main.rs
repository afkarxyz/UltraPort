#![cfg_attr(windows, windows_subsystem = "windows")]

mod astryx;
mod cards;
mod disc;
mod extras;
mod icons;
mod kit;
mod runtime;
mod settings;
mod view;

use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use cards::Slot;
use disc::{Disc, Game};
use extras::{Extra, Kind, Progress, State};
use rfd::FileDialog;
use rune::{AppHandle, AppSpec, Image, ImageCache, Tx, Waker, WindowHandle, WindowOptions};
use runtime::Paths;
use settings::{Choice, Controls, LANGUAGES, Preset, Settings};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Welcome,
    Arena,
    Settings,
    Controls,
    Saves,
    Extras,
}

/// The pages in the title bar.
const PAGES: [Page; 5] = [Page::Arena, Page::Settings, Page::Controls, Page::Saves, Page::Extras];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    Graphics,
    Sound,
    System,
}

#[derive(Clone, Copy)]
enum Picker {
    Disc,
    Card,
}

#[derive(Clone, Copy)]
enum GamepadAction {
    PrevTab,
    NextTab,
    Confirm,
    Back,
}

/// One change of a setting.
#[derive(Clone)]
enum Change {
    Preset(Preset),
    Mode(Choice),
    SkipIntro(bool),
    Scale(Choice),
    Renderer(Choice),
    Rate(Choice),
    Look(Choice),
    Widescreen(bool),
    Deinterlace(Choice),
    Bilinear(Choice),
    ArtFilter(Choice),
    Volume(u16),
    Mute(bool),
    MuteBackground(bool),
    SlowSound(Choice),
    InputMode(Choice),
    ButtonIcons(Choice),
    Defaults,
}

#[derive(Clone)]
enum Message {
    Page(Page),
    Game(&'static Game),
    Pick(Picker),
    Picked(Picker, Option<PathBuf>),
    Inspected(String, Result<Disc, String>, bool),
    /// Another disc image for one of the games, from the list of sources.
    PickSource(&'static Game),
    SourceChecked(&'static Game, String, Result<Disc, String>),
    Sources(Vec<Source>),
    GetExtra(&'static Extra),
    CancelExtra(&'static Extra),
    /// The download has more of the file: the page shows it.
    ExtraTick,
    ExtraDone(&'static Extra, Result<bool, String>),
    RemoveExtra(&'static Extra),
    ExtraRemoved(&'static Extra, Result<(), String>),
    PickExtras,
    ExtrasInstalled(Vec<Result<&'static Extra, String>>),
    UseExtra(Kind, bool),
    Change(Change),
    MapKey(usize, String),
    MapPad(usize, String),
    ResetControls,
    Save,
    Play,
    Commit(String, Result<Option<Disc>, String>, bool),
    StopGame,
    GameDone(Result<(), String>),
    SelectSlot(String),
    ImportDone(Result<String, String>),
    ExportSave(Slot),
    ExportDone(Option<Result<PathBuf, String>>),
    Backdrop(String, Result<Image, String>),
    ArtworkDone,
    NextBackdrop(u64),
    OpenLog,
    OpenFolder,
    CopyReport,
    ReportCopied(Result<(), String>),
    OpenCoffee,
    DismissToast(u64),
    Gamepad(GamepadAction),
    Minimize,
    Close,
}

#[derive(Clone, Debug)]
pub struct ToastNotice {
    pub id: u64,
    pub title: String,
    pub detail: Option<String>,
    pub error: bool,
    pub crash_action: bool,
}

/// A game's disc image in the list of sources, in the order of `GAMES`.
#[derive(Clone, Debug, Default)]
pub struct Source {
    /// Empty: none yet.
    pub path: String,
    /// What the image is; `None` while it is looked at.
    pub check: Option<Result<Disc, String>>,
}

const READY: &str = "Ready to Play";

struct App {
    paths: Paths,
    handle: AppHandle<Self>,
    native_window: Rc<RefCell<Option<WindowHandle>>>,
    page: Page,
    settings_tab: SettingsTab,
    settings: Settings,
    controls: Controls,
    game: &'static Game,
    disc: Option<(String, Disc)>,
    source: String,
    sources: Vec<Source>,
    /// The extras on their way, and the state of all of them in the order of `extras::all`.
    downloads: Vec<(&'static Extra, Arc<Progress>)>,
    extras: Vec<State>,
    /// The game whose disc the player is asked for.
    wanted: Option<&'static Game>,
    slots: Vec<Slot>,
    selected: String,
    assets: Option<view::Artwork>,
    backdrops: Vec<Image>,
    backdrop: usize,
    backdrop_seq: u64,
    drawing: bool,
    /// The disc changed while pictures were drawn: they start over.
    redraw: bool,
    menu: Option<String>,
    toast: Option<ToastNotice>,
    toast_seq: u64,
    busy: bool,
    playing: bool,
    playing_flag: Arc<AtomicBool>,
    stopping: bool,
    status: String,
}

/// A headless `--snap` run opens one page with `ULTRAPORT_SMOKE_PAGE` and `ULTRAPORT_SMOKE_TAB`.
fn smoke(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

fn look_at(paths: Vec<String>) -> Vec<Source> {
    let check = |path: &String| (!path.is_empty()).then(|| Disc::open(Path::new(path)));
    paths.into_iter().map(|path| Source { check: check(&path), path }).collect()
}

impl App {
    fn open(paths: Paths, handle: AppHandle<Self>, native_window: Rc<RefCell<Option<WindowHandle>>>) -> Self {
        let (game, source) = paths.remembered();
        let (settings, controls) = paths.load(game);
        let selected = paths.slot(game);
        let mut app = Self {
            settings,
            controls,
            game,
            disc: None,
            page: Page::Welcome,
            settings_tab: SettingsTab::Graphics,
            busy: !source.is_empty(),
            status: if source.is_empty() { READY.into() } else { format!("Loading {}…", game.name) },
            source,
            sources: Vec::new(),
            downloads: Vec::new(),
            extras: Vec::new(),
            wanted: None,
            slots: paths.slots(game),
            selected,
            assets: None,
            backdrops: Vec::new(),
            backdrop: 0,
            backdrop_seq: 0,
            drawing: false,
            redraw: false,
            menu: None,
            toast: None,
            toast_seq: 0,
            playing: false,
            playing_flag: Arc::new(AtomicBool::new(false)),
            stopping: false,
            handle,
            native_window,
            paths,
        };
        app.check_extras();
        if let Some(page) = smoke("ULTRAPORT_SMOKE_PAGE") {
            app.busy = false;
            app.status = READY.into();
            app.page = match page.as_str() {
                "arena" => Page::Arena,
                "settings" => Page::Settings,
                "controls" => Page::Controls,
                "saves" => Page::Saves,
                "extras" => Page::Extras,
                _ => Page::Welcome,
            };
            app.settings_tab = match smoke("ULTRAPORT_SMOKE_TAB").as_deref() {
                Some("sound") => SettingsTab::Sound,
                Some("system") => SettingsTab::System,
                _ => SettingsTab::Graphics,
            };
        }
        app
    }

    fn setup(&mut self, wake: Waker) {
        self.assets = Some(view::Artwork::load(Arc::new(ImageCache::new(wake))));
        #[cfg(windows)]
        start_gamepad_poller(self.handle.clone(), self.playing_flag.clone());
        let source = self.source.clone();
        if smoke("ULTRAPORT_SMOKE_PAGE").is_some() {
            if let Ok(disc) = Disc::open(Path::new(&source)) {
                self.set_disc(&source, disc);
            }
            self.sources = look_at(self.paths.sources());
            return;
        }
        extras::tidy(&self.paths);
        if !source.is_empty() {
            self.inspect(source, false);
        }
        self.check_sources();
    }

    /// Looks at the disc images of all games, for the list of sources.
    fn check_sources(&mut self) {
        let paths = self.paths.sources();
        self.sources = paths.iter().map(|path| Source { path: path.clone(), check: None }).collect();
        self.background(move || Message::Sources(look_at(paths)));
    }

    fn check_extras(&mut self) {
        self.extras = extras::all().iter().map(|extra| extras::state(&self.paths, extra)).collect();
    }

    fn use_extra(&mut self, kind: Kind, on: bool) {
        match kind {
            Kind::English => self.settings.language = LANGUAGES[usize::from(!on)],
            Kind::Textures => self.settings.hd_textures = on,
        }
        if let Err(error) = self.paths.save_extras(&self.settings) {
            self.fail("Could Not Save Settings", error.to_string());
        }
    }

    fn background(&mut self, work: impl FnOnce() -> Message + Send + 'static) {
        let handle = self.handle.clone();
        if let Err(error) = rune::task::spawn("UltraPort worker", move || {
            let message = work();
            handle.update(move |state, tx| state.update(message, tx));
        }) {
            self.busy = false;
            self.set_playing(false);
            self.fail("Operation Failed", format!("Could not start a launcher task: {error}"));
        }
    }

    fn set_playing(&mut self, playing: bool) {
        self.playing = playing;
        self.playing_flag.store(playing, Ordering::Relaxed);
    }

    fn push_toast(&mut self, title: impl Into<String>, detail: Option<String>, error: bool, crash_action: bool) {
        self.toast_seq += 1;
        let id = self.toast_seq;
        self.toast = Some(ToastNotice { id, title: title.into(), detail, error, crash_action });
        let seconds = if crash_action {
            10
        } else if error {
            6
        } else {
            4
        };
        self.later(seconds, Message::DismissToast(id));
    }

    fn fail(&mut self, title: &str, detail: String) {
        self.status = READY.into();
        self.push_toast(title, Some(detail), true, false);
    }

    fn later(&self, seconds: u64, message: Message) {
        let handle = self.handle.clone();
        let _ = rune::task::spawn("UltraPort timer", move || {
            std::thread::sleep(std::time::Duration::from_secs(seconds));
            handle.update(move |state, tx| state.update(message, tx));
        });
    }

    fn dirty(&mut self) {
        self.status = "Unsaved Changes".into();
    }

    fn identity(&self) -> Option<String> {
        self.disc.as_ref().map(|(_, disc)| disc.identity())
    }

    /// Every game has its own settings, controls and cards. A game new to the player starts with the ones in use.
    fn set_game(&mut self, game: &'static Game) -> Result<(), String> {
        if std::ptr::eq(self.game, game) {
            return Ok(());
        }
        if self.disc.is_some() {
            self.save_now(&self.source)?;
        }
        self.game = game;
        if self.paths.keys_ini(game).is_file() || self.disc.is_none() {
            (self.settings, self.controls) = self.paths.load(game);
        } else {
            self.settings.widescreen &= self.paths.widescreen(game).is_some();
            self.settings.suit_rate(game);
        }
        self.slots = self.paths.slots(game);
        self.selected = self.paths.slot(game);
        Ok(())
    }

    fn set_disc(&mut self, source: &str, disc: Disc) {
        if let Err(error) = self.set_game(disc.game) {
            self.fail("Could Not Save Settings", error);
        }
        let changed = self.disc.as_ref().is_none_or(|(path, _)| path != source);
        self.disc = Some((source.to_owned(), disc));
        if changed {
            runtime::stop_artwork();
            self.backdrops.clear();
            self.backdrop = 0;
            self.draw_backdrops();
        }
    }

    /// Shows the backdrops of the disc in use, drawing the ones that do not exist yet.
    fn draw_backdrops(&mut self) {
        let (Some((source, _)), Some(cache)) = (&self.disc, self.assets.as_ref().map(|a| a.cache.clone())) else {
            return;
        };
        if self.drawing {
            self.redraw = true;
            return;
        }
        if self.backdrops.len() >= self.game.pictures() {
            return;
        }
        self.drawing = true;
        self.backdrops.clear();
        let (source, paths, game, handle) = (source.clone(), self.paths.clone(), self.game, self.handle.clone());
        self.background(move || {
            let _ = paths.artwork(game, Path::new(&source), |file| {
                let image = fs::read(&file).map_err(|e| e.to_string()).and_then(|bytes| {
                    let image = cache.load(bytes);
                    if image.wait().is_ok() { Ok(image) } else { Err("damaged picture".to_owned()) }
                });
                if image.is_err() {
                    // Drawn again at the next start.
                    let _ = fs::remove_file(&file);
                }
                let source = source.clone();
                handle.update(move |state, tx| state.update(Message::Backdrop(source, image), tx));
            });
            Message::ArtworkDone
        });
    }

    fn show_backdrop(&mut self, index: usize) {
        self.backdrop = index;
        self.backdrop_seq += 1;
        self.later(6, Message::NextBackdrop(self.backdrop_seq));
    }

    fn inspect(&mut self, path: String, picked: bool) {
        self.busy = true;
        self.background(move || {
            let result = Disc::open(Path::new(&path));
            Message::Inspected(path, result, picked)
        });
    }

    fn choose(&mut self, kind: Picker) {
        self.menu = None;
        self.busy = true;
        let folder = Path::new(&self.source).parent().filter(|p| p.is_dir()).map(Path::to_owned);
        let title = match self.wanted {
            Some(game) => format!("Choose Your {} Disc Image", game.name),
            None => "Choose Your Ultraman Fighting Evolution Disc Image".to_owned(),
        };
        self.background(move || {
            let mut dialog = FileDialog::new();
            let picked = match kind {
                Picker::Disc => {
                    if let Some(folder) = folder {
                        dialog = dialog.set_directory(folder);
                    }
                    dialog
                        .set_title(title)
                        .add_filter("PlayStation 2 Disc Image", &["iso"])
                        .pick_file()
                }
                Picker::Card => dialog
                    .set_title("Import a PS2 Memory Card Into a New Slot")
                    .add_filter("PS2 Memory Card", &["ps2"])
                    .pick_file(),
            };
            Message::Picked(kind, picked)
        });
    }

    fn save_now(&self, source: &str) -> Result<(), String> {
        self.paths
            .save(self.game, &self.settings, &self.controls, source, &self.selected)
            .map_err(|error| format!("Could not save the settings: {error}"))
    }

    fn commit(&mut self, play: bool) {
        let source = self.source.clone();
        if play && source.is_empty() {
            self.choose(Picker::Disc);
            return;
        }
        self.menu = None;
        self.busy = true;
        self.status = if play { "Checking Game Source…" } else { "Saving Settings…" }.into();
        let (paths, game, settings, controls, selected) =
            (self.paths.clone(), self.game, self.settings.clone(), self.controls.clone(), self.selected.clone());
        self.background(move || {
            let result = (|| {
                let disc = if play { Some(Disc::open(Path::new(&source))?) } else { None };
                if disc.as_ref().is_some_and(|disc| !std::ptr::eq(disc.game, game)) {
                    // Another game than these settings are for: `set_game` takes care of both.
                    return Ok(disc);
                }
                paths
                    .save(game, &settings, &controls, &source, &selected)
                    .map_err(|error| format!("Could not save the settings: {error}"))?;
                Ok(disc)
            })();
            Message::Commit(source, result, play)
        });
    }

    fn change(&mut self, change: Change) {
        let rate = matches!(change, Change::Rate(_));
        let s = &mut self.settings;
        match change {
            Change::Preset(preset) => s.apply_preset(preset),
            Change::Mode(value) => s.mode = value,
            Change::SkipIntro(on) => s.skip_intro = on,
            Change::Scale(value) => s.scale = value,
            Change::Renderer(value) => s.renderer = value,
            Change::Rate(value) => s.rate = value,
            Change::Look(value) => s.look = value,
            Change::Widescreen(on) => s.widescreen = on,
            Change::Deinterlace(value) => s.deinterlace = value,
            Change::Bilinear(value) => s.bilinear = value,
            Change::ArtFilter(value) => s.art_filter = value,
            Change::Volume(value) => s.volume = value,
            Change::Mute(on) => s.mute = on,
            Change::MuteBackground(on) => s.mute_background = on,
            Change::SlowSound(value) => s.slow_sound = value,
            Change::InputMode(value) => s.input_mode = value,
            Change::ButtonIcons(value) => s.button_icons = value,
            // The switches of the Extras page are not on the page this button is on.
            Change::Defaults => *s = Settings { language: s.language, hd_textures: s.hd_textures, ..Settings::default() },
        }
        self.dirty();
        if rate && self.settings.suit_rate(self.game) {
            let detail = format!("{} is too heavy for the built-in renderer at this resolution and frame rate.", self.game.short);
            self.push_toast("Renderer Set to PCSX2", Some(detail), false, false);
        }
    }

    fn update(&mut self, message: Message, tx: &mut Tx) {
        match message {
            Message::Page(page) if self.page != Page::Welcome => {
                self.page = page;
                self.menu = None;
                if page == Page::Saves && !self.busy {
                    self.slots = self.paths.slots(self.game);
                }
                if page == Page::Extras {
                    self.check_extras();
                }
            }
            Message::PickSource(game) if !self.busy => {
                self.menu = None;
                self.busy = true;
                let last = self.paths.disc(game).unwrap_or_else(|| self.source.clone());
                let folder = Path::new(&last).parent().filter(|p| p.is_dir()).map(Path::to_owned);
                self.background(move || {
                    let mut dialog = FileDialog::new();
                    if let Some(folder) = folder {
                        dialog = dialog.set_directory(folder);
                    }
                    let picked = dialog
                        .set_title(format!("Choose Your {} Disc Image", game.name))
                        .add_filter("PlayStation 2 Disc Image", &["iso"])
                        .pick_file()
                        .map(|path| path.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let result = if picked.is_empty() { Err(String::new()) } else { Disc::open(Path::new(&picked)) };
                    Message::SourceChecked(game, picked, result)
                });
            }
            Message::SourceChecked(wanted, path, result) => {
                self.busy = false;
                if path.is_empty() {
                    return;
                }
                tx.animated();
                let disc = match result {
                    Ok(disc) => disc,
                    Err(error) => return self.fail("Invalid Game Source", error),
                };
                let game = disc.game;
                let current = self.disc.is_none() || std::ptr::eq(game, self.game);
                if let Err(error) = self.paths.save_disc(game, &path, current) {
                    return self.fail("Could Not Save the Game Source", error.to_string());
                }
                if current {
                    self.set_disc(&path, disc);
                    self.source = path;
                }
                let detail = if std::ptr::eq(game, wanted) {
                    game.name.to_owned()
                } else {
                    format!("This disc is {}, so it was saved for that game.", game.name)
                };
                self.push_toast("Game Source Saved", Some(detail), false, false);
                self.check_sources();
            }
            // Only while the list is still the one that was looked at.
            Message::Sources(sources) if sources.iter().map(|s| &s.path).eq(self.sources.iter().map(|s| &s.path)) => self.sources = sources,
            Message::GetExtra(extra) if !self.downloads.iter().any(|(other, _)| std::ptr::eq(*other, extra)) => {
                let progress = Arc::new(Progress::default());
                self.downloads.push((extra, progress.clone()));
                let (paths, handle) = (self.paths.clone(), self.handle.clone());
                self.background(move || {
                    let tick = || handle.update(|state, tx| state.update(Message::ExtraTick, tx));
                    let result = extras::download(&paths, extra, &progress, tick);
                    Message::ExtraDone(extra, result)
                });
            }
            Message::CancelExtra(extra) => {
                if let Some((_, progress)) = self.downloads.iter().find(|(other, _)| std::ptr::eq(*other, extra)) {
                    progress.cancel.store(true, Ordering::Relaxed);
                }
            }
            Message::ExtraDone(extra, result) => {
                self.downloads.retain(|(other, _)| !std::ptr::eq(*other, extra));
                self.check_extras();
                match result {
                    Ok(false) => {}
                    Ok(true) => {
                        tx.animated();
                        self.use_extra(extra.kind, true);
                        self.push_toast(format!("{} Installed", extra.kind.title()), Some(extra.game.name.into()), false, false);
                    }
                    Err(error) => {
                        tx.animated();
                        self.push_toast(format!("Could Not Get {}", extra.kind.title()), Some(error), true, false);
                    }
                }
            }
            Message::RemoveExtra(extra) if !self.busy => {
                self.busy = true;
                let paths = self.paths.clone();
                self.background(move || Message::ExtraRemoved(extra, extras::remove(&paths, extra)));
            }
            Message::ExtraRemoved(extra, result) => {
                self.busy = false;
                self.check_extras();
                tx.animated();
                match result {
                    Ok(()) => self.push_toast(format!("{} Removed", extra.kind.title()), Some(extra.game.name.into()), false, false),
                    Err(error) => self.fail("Could Not Remove It", error),
                }
            }
            Message::PickExtras if !self.busy => {
                self.busy = true;
                let paths = self.paths.clone();
                self.background(move || {
                    let picked = FileDialog::new()
                        .set_title("Install Extras From Downloaded ZIP Files")
                        .add_filter("UltraPort Extras", &["zip"])
                        .pick_files()
                        .unwrap_or_default();
                    Message::ExtrasInstalled(picked.iter().map(|zip| extras::install(&paths, zip)).collect())
                });
            }
            Message::ExtrasInstalled(results) => {
                self.busy = false;
                self.check_extras();
                if results.is_empty() {
                    return;
                }
                tx.animated();
                let (mut names, mut errors) = (Vec::new(), Vec::new());
                for result in results {
                    match result {
                        Ok(extra) => {
                            self.use_extra(extra.kind, true);
                            names.push(format!("{} for {}", extra.kind.title(), extra.game.short));
                        }
                        Err(error) => errors.push(error),
                    }
                }
                match errors.first() {
                    None => self.push_toast("Extras Installed", Some(names.join(", ")), false, false),
                    Some(error) => self.push_toast("Could Not Install Extras", Some(error.clone()), true, false),
                }
            }
            Message::UseExtra(kind, on) if !self.busy => self.use_extra(kind, on),
            Message::Game(game) if !self.busy && !std::ptr::eq(self.game, game) => match self.paths.disc(game) {
                Some(source) => {
                    self.menu = None;
                    self.status = "Checking Game Source…".into();
                    self.inspect(source, true);
                }
                None => {
                    self.wanted = Some(game);
                    self.choose(Picker::Disc);
                }
            },
            Message::Pick(kind) if !self.busy => self.choose(kind),
            Message::Picked(kind, picked) => {
                self.busy = false;
                self.wanted = None;
                let Some(path) = picked else {
                    return;
                };
                match kind {
                    Picker::Disc => {
                        self.status = "Checking Game Source…".into();
                        self.inspect(path.to_string_lossy().into_owned(), true);
                    }
                    Picker::Card => {
                        self.busy = true;
                        let (paths, game) = (self.paths.clone(), self.game);
                        self.background(move || Message::ImportDone(cards::import(&paths.profile, game, &path)));
                    }
                }
            }
            Message::Inspected(path, result, picked) => {
                self.busy = false;
                self.status = READY.into();
                match result {
                    Ok(disc) => {
                        let switched = self.disc.is_some() && !std::ptr::eq(self.game, disc.game);
                        if switched {
                            tx.animated();
                        }
                        self.set_disc(&path, disc);
                        self.source = path;
                        if self.page == Page::Welcome {
                            self.page = Page::Arena;
                        }
                        if picked {
                            if let Err(error) = self.save_now(&self.source) {
                                self.fail("Could Not Save Settings", error);
                            }
                            self.check_sources();
                        }
                    }
                    Err(error) => {
                        tx.animated();
                        self.fail("Invalid Game Source", error);
                    }
                }
            }
            Message::Change(change) if !self.busy => self.change(change),
            Message::MapKey(index, key) if !self.busy => {
                Controls::map(&mut self.controls.keys, index, &key);
                self.dirty();
            }
            Message::MapPad(index, input) if !self.busy => {
                Controls::map(&mut self.controls.pads, index, &input);
                self.dirty();
            }
            Message::ResetControls if !self.busy => {
                self.controls = Controls::default();
                self.dirty();
            }
            Message::Save if !self.busy => self.commit(false),
            Message::Play if !self.busy => self.commit(true),
            Message::Commit(source, result, play) => {
                self.busy = false;
                self.status = READY.into();
                match result {
                    Err(error) => {
                        tx.animated();
                        let title = if play { "Could Not Start the Game" } else { "Could Not Save Settings" };
                        self.fail(title, error);
                    }
                    Ok(disc) => {
                        if let Some(disc) = disc {
                            let switched = !std::ptr::eq(self.game, disc.game);
                            self.set_disc(&source, disc);
                            if switched && let Err(error) = self.save_now(&source) {
                                tx.animated();
                                self.fail("Could Not Save Settings", error);
                                return;
                            }
                        }
                        self.source = source.clone();
                        if play {
                            self.busy = true;
                            self.set_playing(true);
                            self.status = "Game Running".into();
                            self.minimize(tx);
                            let (paths, game, slot) = (self.paths.clone(), self.game, self.selected.clone());
                            let settings = self.settings.clone();
                            self.background(move || Message::GameDone(paths.play(game, &source, &settings, &slot)));
                        } else {
                            tx.animated();
                            self.push_toast("Settings Saved", None, false, false);
                        }
                    }
                }
            }
            Message::StopGame if self.playing && !self.stopping => {
                self.stopping = true;
                self.status = "Stopping Game…".into();
                let _ = rune::task::spawn("UltraPort stop game", runtime::stop_game);
            }
            Message::GameDone(result) => {
                self.busy = false;
                self.set_playing(false);
                let stopped = std::mem::take(&mut self.stopping);
                // The game's quick menu may have changed settings and keys.
                let _ = self.paths.share_rate(self.game);
                (self.settings, self.controls) = self.paths.load(self.game);
                self.slots = self.paths.slots(self.game);
                self.selected = cards::chosen(&self.paths.profile, self.game, Some(&self.selected));
                self.status = READY.into();
                if let (Err(error), false) = (result, stopped) {
                    tx.animated();
                    self.push_toast("Game Exited With an Error", Some(error), true, true);
                }
                self.draw_backdrops();
                self.handle.open();
            }
            Message::SelectSlot(id) if !self.busy && id != self.selected => {
                tx.animated();
                if id == cards::COMPLETE
                    && let Err(error) = cards::unpack(&self.paths.profile, self.game, self.paths.finished_save(self.game).as_deref())
                {
                    return self.fail("Save Slot Error", error);
                }
                self.selected = id;
                match self.paths.save_slot(self.game, &self.selected) {
                    Ok(()) => {
                        let label = self.slots.iter().find(|s| s.id == self.selected).map(|s| s.label.clone());
                        self.push_toast("Save Slot Selected", label, false, false);
                    }
                    Err(error) => self.fail("Save Slot Error", error.to_string()),
                }
            }
            Message::ImportDone(result) => {
                self.busy = false;
                tx.animated();
                self.slots = self.paths.slots(self.game);
                match result {
                    Ok(id) => self.update(Message::SelectSlot(id), tx),
                    Err(error) => self.fail("Could Not Import Memory Card", error),
                }
            }
            Message::ExportSave(slot) if !self.busy => {
                self.busy = true;
                let (paths, game) = (self.paths.clone(), self.game);
                self.background(move || {
                    let target = FileDialog::new()
                        .set_title("Export Memory Card")
                        .set_file_name(format!("{} - {}.ps2", game.serial, slot.label))
                        .add_filter("PS2 Memory Card", &["ps2"])
                        .save_file();
                    Message::ExportDone(
                        target.map(|target| {
                            if slot.id == cards::COMPLETE {
                                cards::unpack(&paths.profile, game, paths.finished_save(game).as_deref())?;
                            }
                            cards::export(&paths.profile, game, &slot.id, &target).map(|()| target)
                        }),
                    )
                });
            }
            Message::ExportDone(result) => {
                self.busy = false;
                tx.animated();
                match result {
                    Some(Ok(path)) => {
                        let name = path.file_name().map(|name| name.to_string_lossy().into_owned());
                        self.push_toast("Memory Card Exported", name, false, false);
                    }
                    Some(Err(error)) => self.fail("Could Not Export Memory Card", error),
                    None => {}
                }
            }
            Message::Backdrop(source, Ok(image)) if self.disc.as_ref().is_some_and(|(path, _)| *path == source) => {
                self.backdrops.push(image);
                if self.backdrops.len() == 1 {
                    tx.animated();
                    self.show_backdrop(0);
                }
            }
            Message::ArtworkDone => {
                self.drawing = false;
                if std::mem::take(&mut self.redraw) {
                    self.draw_backdrops();
                }
            }
            Message::NextBackdrop(token) if token == self.backdrop_seq && !self.backdrops.is_empty() => {
                if self.page == Page::Arena && !self.busy && self.backdrops.len() > 1 {
                    tx.animated();
                    self.show_backdrop((self.backdrop + 1) % self.backdrops.len());
                } else {
                    self.later(2, Message::NextBackdrop(token));
                }
            }
            Message::OpenLog => {
                if let Err(error) = self.paths.open_log() {
                    tx.animated();
                    self.push_toast("Could Not Open Log", Some(error), true, false);
                }
            }
            Message::OpenFolder => {
                if let Err(error) = self.paths.open_folder() {
                    tx.animated();
                    self.push_toast("Could Not Open Folder", Some(error), true, false);
                }
            }
            Message::CopyReport if !self.busy => {
                self.busy = true;
                let identity = self.identity().unwrap_or_else(|| "No disc".into());
                let (paths, settings) = (self.paths.clone(), self.settings.clone());
                self.background(move || {
                    Message::ReportCopied(
                        paths.crash_report(&identity, &settings).and_then(|text| runtime::copy_to_clipboard(&text)),
                    )
                });
            }
            Message::ReportCopied(result) => {
                self.busy = false;
                tx.animated();
                match result {
                    Ok(()) => self.push_toast(
                        "Crash Report Copied",
                        Some("Settings and log details are on your clipboard.".into()),
                        false,
                        false,
                    ),
                    Err(error) => self.push_toast("Could Not Copy Crash Report", Some(error), true, false),
                }
            }
            Message::OpenCoffee => {
                if let Err(error) = runtime::open_coffee() {
                    tx.animated();
                    self.push_toast("Could Not Open Browser", Some(error), true, false);
                }
            }
            Message::DismissToast(id) => {
                if self.toast.as_ref().is_some_and(|toast| toast.id == id) {
                    tx.animated();
                    self.toast = None;
                }
            }
            Message::Gamepad(action) if !self.busy && self.page != Page::Welcome => {
                let at = PAGES.iter().position(|page| *page == self.page).unwrap_or(0);
                match action {
                    GamepadAction::NextTab => self.update(Message::Page(PAGES[(at + 1) % PAGES.len()]), tx),
                    GamepadAction::PrevTab => {
                        self.update(Message::Page(PAGES[(at + PAGES.len() - 1) % PAGES.len()]), tx);
                    }
                    GamepadAction::Confirm => match self.page {
                        Page::Arena => self.commit(true),
                        Page::Settings | Page::Controls => self.commit(false),
                        _ => {}
                    },
                    GamepadAction::Back => {
                        if self.menu.take().is_none() {
                            self.page = Page::Arena;
                        }
                    }
                }
            }
            Message::Minimize => self.minimize(tx),
            Message::Close => {
                runtime::stop_artwork();
                tx.close_window();
            }
            _ => {}
        }
    }

    fn minimize(&self, tx: &mut Tx) {
        #[cfg(windows)]
        if let Some(window) = self.native_window.borrow().as_ref()
            && matches!(
                window.with_raw_handle(|handle| {
                    use rune::raw_window_handle::RawWindowHandle;
                    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_MINIMIZE, ShowWindow};
                    if let RawWindowHandle::Win32(handle) = handle.as_raw() {
                        // Rune skips minimization for borderless windows.
                        unsafe {
                            ShowWindow(handle.hwnd.get() as _, SW_MINIMIZE);
                        }
                        true
                    } else {
                        false
                    }
                }),
                Ok(true)
            )
        {
            return;
        }
        tx.minimize();
    }
}

#[cfg(windows)]
fn center_window(window: &rune::WindowHandle) {
    use rune::raw_window_handle::RawWindowHandle;
    use windows_sys::Win32::{
        Foundation::RECT,
        Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
        },
        UI::WindowsAndMessaging::{
            GetWindowRect, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
        },
    };

    let _ = window.with_raw_handle(|handle| {
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return;
        };
        let hwnd = handle.hwnd.get() as _;
        let mut frame = RECT::default();
        let mut display = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..MONITORINFO::default()
        };
        // The borrowed HWND belongs to Rune's hidden window and is live in this callback.
        unsafe {
            #[link(name = "dwmapi")]
            unsafe extern "system" {
                fn DwmSetWindowAttribute(
                    hwnd: *mut std::ffi::c_void,
                    dw_attribute: u32,
                    pv_attribute: *const std::ffi::c_void,
                    cb_attribute: u32,
                ) -> i32;
            }
            const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
            const DWMWCP_ROUND: u32 = 2;
            let pref = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&raw const pref).cast(),
                std::mem::size_of::<u32>() as u32,
            );
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if GetWindowRect(hwnd, &mut frame) == 0 || GetMonitorInfoW(monitor, &mut display) == 0 {
                return;
            }
            let area = display.rcMonitor;
            let x = area.left + ((area.right - area.left) - (frame.right - frame.left)) / 2;
            let y = area.top + ((area.bottom - area.top) - (frame.bottom - frame.top)) / 2;
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
            );
        }
    });
}

#[cfg(windows)]
fn start_gamepad_poller(handle: AppHandle<App>, playing: Arc<AtomicBool>) {
    use std::ffi::c_void;
    use std::time::Duration;

    #[repr(C)]
    #[derive(Default)]
    struct XInputGamepad {
        buttons: u16,
        left_trigger: u8,
        right_trigger: u8,
        thumb_lx: i16,
        thumb_ly: i16,
        thumb_rx: i16,
        thumb_ry: i16,
    }

    #[repr(C)]
    #[derive(Default)]
    struct XInputState {
        packet_number: u32,
        gamepad: XInputGamepad,
    }

    unsafe extern "system" {
        fn LoadLibraryA(name: *const u8) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *const c_void;
    }

    type GetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

    let _ = std::thread::Builder::new()
        .name("UltraPort gamepad".into())
        .spawn(move || {
            let get_state: GetStateFn = unsafe {
                let mut module = LoadLibraryA(c"xinput1_4.dll".as_ptr().cast());
                if module.is_null() {
                    module = LoadLibraryA(c"xinput9_1_0.dll".as_ptr().cast());
                }
                if module.is_null() {
                    return;
                }
                let symbol = GetProcAddress(module, c"XInputGetState".as_ptr().cast());
                if symbol.is_null() {
                    return;
                }
                std::mem::transmute(symbol)
            };
            let mut prev = [0u16; 4];
            loop {
                std::thread::sleep(Duration::from_millis(50));
                // Another program's presses are not for the launcher.
                if playing.load(Ordering::Relaxed) || !in_front() {
                    prev = [0u16; 4];
                    continue;
                }
                for (slot, previous) in prev.iter_mut().enumerate() {
                    let mut state = XInputState::default();
                    let status = unsafe { get_state(slot as u32, &mut state) };
                    if status != 0 {
                        *previous = 0;
                        continue;
                    }
                    let buttons = state.gamepad.buttons;
                    let pressed = buttons & !*previous;
                    *previous = buttons;
                    let action = if pressed & 0x0100 != 0 {
                        Some(GamepadAction::PrevTab)
                    } else if pressed & 0x0200 != 0 {
                        Some(GamepadAction::NextTab)
                    } else if pressed & (0x1000 | 0x0010) != 0 {
                        Some(GamepadAction::Confirm)
                    } else if pressed & 0x2000 != 0 {
                        Some(GamepadAction::Back)
                    } else {
                        None
                    };
                    if let Some(action) = action {
                        handle.update(move |app, tx| app.update(Message::Gamepad(action), tx));
                    }
                }
            }
        });
}

#[cfg(windows)]
fn in_front() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut owner = 0;
    // SAFETY: a window that is gone only leaves `owner` at zero.
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), &mut owner);
    }
    owner == std::process::id()
}

/// `--play [--game <iso>] [--data-dir <folder>]` starts the game without the launcher's window.
#[derive(Default)]
struct Arguments {
    play: bool,
    game: Option<String>,
    data_dir: Option<PathBuf>,
    /// Everything else goes to Rune (`--snap` and its other tools).
    rest: Vec<String>,
}

impl Arguments {
    fn parse(arguments: impl Iterator<Item = String>) -> Self {
        let mut parsed = Self::default();
        let mut arguments = arguments;
        while let Some(argument) = arguments.next() {
            match argument.as_str() {
                "--play" | "--launch" => parsed.play = true,
                "--game" => parsed.game = arguments.next(),
                "--data-dir" => parsed.data_dir = arguments.next().map(PathBuf::from),
                _ => parsed.rest.push(argument),
            }
        }
        parsed
    }
}

fn play_directly(paths: &Paths, game: Option<String>) -> Result<(), String> {
    let source = game.unwrap_or_else(|| paths.remembered().1);
    let disc = Disc::open(Path::new(&source))?;
    let (settings, controls) = paths.load(disc.game);
    let slot = paths.slot(disc.game);
    paths.save(disc.game, &settings, &controls, &source, &slot).map_err(|e| e.to_string())?;
    paths.play(disc.game, &source, &settings, &slot)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = Arguments::parse(std::env::args().skip(1));
    let paths = Paths::discover(arguments.data_dir.take())?;
    if arguments.play {
        return play_directly(&paths, arguments.game.take()).map_err(Into::into);
    }
    let instance = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(paths.profile.join(".ultraport-launcher.lock"))?;
    if fs2::FileExt::try_lock_exclusive(&instance).is_err() {
        return Ok(());
    }
    #[cfg(windows)]
    rune::set_app_icon_resource(1);
    let spec = AppSpec {
        setup: Some(App::setup),
        min_size: Some((860.0, 525.0)),
        ..AppSpec::new(
            "UltraPort",
            (1024.0, 600.0),
            || unreachable!("The launcher acquires its own profile before opening"),
            view::view,
        )
    };
    let native_window = Rc::new(RefCell::new(None));
    let remember_window = native_window.clone();
    let app = rune::App::new(spec).on_window(move |window| {
        #[cfg(windows)]
        center_window(window);
        *remember_window.borrow_mut() = Some(window.clone());
    });
    let mut rune_args = arguments.rest;
    if !rune_args.iter().any(|arg| arg == "--scroll-bars") {
        rune_args.push("--scroll-bars".into());
        rune_args.push("always".into());
    }
    let handle = app.handle();
    app.args(rune_args)
        .init(move || App::open(paths, handle, native_window))
        .window_options(WindowOptions { borderless: true, ..WindowOptions::default() })
        .run();
    runtime::stop_artwork();
    Ok(())
}
