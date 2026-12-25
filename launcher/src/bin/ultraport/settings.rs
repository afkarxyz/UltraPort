//! The launcher's settings.
//!
//! The game's own quick menu (F1) changes most of these too, and keeps them in `keys.ini` in the
//! game's folder. That file is therefore where picture, sound and control settings live; only
//! what the game cannot store itself is in `ultraport.ini`.
use std::{
    fs, io,
    io::Write,
    path::Path,
};

use crate::disc::Game;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice(pub &'static str, pub &'static str);

pub const MODES: &[Choice] = &[Choice("windowed", "Windowed"), Choice("fullscreen", "Fullscreen")];
/// What the game's own text is shown in; the first needs the English patch, one of the extras.
pub const LANGUAGES: &[Choice] = &[Choice("english", "English"), Choice("japanese", "Japanese (Original)")];
pub const SCALES: &[Choice] = &[
    Choice("1", "1x (640 × 448)"),
    Choice("2", "2x (1280 × 896)"),
    Choice("3", "3x (1920 × 1344)"),
    Choice("4", "4x (2560 × 1792)"),
];
pub const RENDERERS: &[Choice] = &[Choice("classic", "Built-In"), Choice("pcsx2", "PCSX2")];
/// Pictures a second. The game itself always runs at its own speed: above that, pictures in between are drawn.
/// The same steps as the game's quick menu.
pub const RATES: &[Choice] = &[
    Choice("original", "Original"),
    Choice("60", "60 FPS"),
    Choice("120", "120 FPS"),
    Choice("144", "144 FPS"),
    Choice("165", "165 FPS"),
    Choice("180", "180 FPS"),
    Choice("240", "240 FPS"),
    Choice("360", "360 FPS"),
    Choice("display", "Match Display"),
    Choice("unlimited", "Unlimited"),
];
pub const LOOKS: &[Choice] = &[
    Choice("sharp_edges", "Sharp + Smooth Edges"),
    Choice("sharp", "Sharp"),
    Choice("crisp_edges", "Crisp + Smooth Edges"),
    Choice("crisp", "Crisp Pixels"),
    Choice("soft_edges", "Soft + Smooth Edges"),
    Choice("soft", "Soft (Old TV)"),
];
pub const DEINTERLACE: &[Choice] = &[Choice("auto", "Auto"), Choice("off", "Off"), Choice("blend", "Blend")];
pub const BILINEAR: &[Choice] = &[
    Choice("auto", "Auto"),
    Choice("off", "Off"),
    Choice("smooth", "Smooth"),
    Choice("sharp", "Sharp"),
];
pub const ART_FILTERS: &[Choice] = &[
    Choice("soft", "Soft"),
    Choice("sharp", "Sharp"),
    Choice("sharpest", "Sharpest"),
];
pub const SLOW_SOUND: &[Choice] = &[Choice("stretched", "Stretch"), Choice("as_it_comes", "Leave Gaps")];
/// The buttons the game's own pictures show: Auto follows the controller in use.
pub const BUTTON_ICONS: &[Choice] = &[Choice("auto", "Auto"), Choice("playstation", "PlayStation"), Choice("xbox", "Xbox")];
pub const INPUT_MODES: &[Choice] = &[
    Choice("keyboard_mouse", "Keyboard + Controller"),
    Choice("controller", "Controller Only"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Retro,
    Balanced,
    Ultra,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub mode: Choice,
    pub language: Choice,
    /// Past the health warning, the logo and the opening film.
    pub skip_intro: bool,
    /// The sharper pictures for fighters and arenas, when they are installed.
    pub hd_textures: bool,
    pub scale: Choice,
    pub renderer: Choice,
    pub rate: Choice,
    pub look: Choice,
    pub widescreen: bool,
    pub deinterlace: Choice,
    pub bilinear: Choice,
    pub art_filter: Choice,
    pub volume: u16,
    pub mute: bool,
    pub mute_background: bool,
    pub slow_sound: Choice,
    pub input_mode: Choice,
    pub button_icons: Choice,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: MODES[0],
            language: LANGUAGES[0],
            skip_intro: true,
            hd_textures: true,
            scale: SCALES[1],
            renderer: RENDERERS[0],
            rate: RATES[0],
            look: LOOKS[0],
            widescreen: false,
            deinterlace: DEINTERLACE[0],
            bilinear: BILINEAR[0],
            art_filter: ART_FILTERS[1],
            volume: 100,
            mute: false,
            mute_background: false,
            slow_sound: SLOW_SOUND[0],
            input_mode: INPUT_MODES[0],
            button_icons: BUTTON_ICONS[0],
        }
    }
}

impl Settings {
    pub fn apply_preset(&mut self, preset: Preset) {
        let (scale, look, art_filter) = match preset {
            Preset::Retro => (SCALES[0], LOOKS[5], ART_FILTERS[0]),
            Preset::Balanced => (SCALES[1], LOOKS[0], ART_FILTERS[1]),
            Preset::Ultra => (SCALES[3], LOOKS[0], ART_FILTERS[1]),
        };
        self.scale = scale;
        self.hd_textures = preset != Preset::Retro;
        if preset == Preset::Retro {
            self.rate = RATES[0];
        }
        self.look = look;
        self.art_filter = art_filter;
        self.renderer = RENDERERS[0];
        self.deinterlace = DEINTERLACE[0];
        self.bilinear = BILINEAR[0];
    }

    /// `launcher` is `ultraport.ini`, `game` the game's `keys.ini`.
    pub fn load(launcher: &Ini, game: &Ini) -> Self {
        let d = Self::default();
        let pick = |key: &str, choices: &[Choice], fallback| {
            game.get(key).and_then(|v| find(choices, v)).unwrap_or(fallback)
        };
        let on = |key: &str| game.get(key).is_some_and(|v| matches!(squash(v).as_str(), "on" | "yes" | "1" | "169"));
        Self {
            mode: launcher.get("display_mode").and_then(|v| find(MODES, v)).unwrap_or(d.mode),
            language: launcher.get("game_language").and_then(|v| find(LANGUAGES, v)).unwrap_or(d.language),
            skip_intro: launcher.get("skip_intro").map_or(d.skip_intro, |v| v != "off"),
            hd_textures: launcher.get("hd_textures").map_or(d.hd_textures, |v| v != "off"),
            scale: pick("scale", SCALES, d.scale),
            renderer: pick("renderer", RENDERERS, d.renderer),
            rate: pick("fps", RATES, d.rate),
            look: pick("look", LOOKS, d.look),
            widescreen: on("widescreen"),
            deinterlace: pick("deinterlace", DEINTERLACE, d.deinterlace),
            bilinear: pick("bilinear", BILINEAR, d.bilinear),
            art_filter: pick("sharp_2d", ART_FILTERS, d.art_filter),
            volume: game
                .get("volume")
                .and_then(|v| v.trim_end_matches('%').trim().parse::<u16>().ok())
                .map_or(d.volume, |v| v.min(100)),
            mute: on("mute"),
            mute_background: on("mute_in_background"),
            slow_sound: pick("sound_when_slow", SLOW_SOUND, d.slow_sound),
            input_mode: pick("input_mode", INPUT_MODES, d.input_mode),
            button_icons: pick("button_icons", BUTTON_ICONS, d.button_icons),
        }
    }

    /// The built-in renderer draws Rebirth's pictures too slowly at 3x and 4x to add any in between, so a higher frame rate
    /// comes with the other renderer. `true`: it was changed.
    pub fn suit_rate(&mut self, game: &Game) -> bool {
        let change = game.heavy && self.rate != RATES[0] && self.renderer == RENDERERS[0] && matches!(self.scale.0, "3" | "4");
        if change {
            self.renderer = RENDERERS[1];
        }
        change
    }

    /// The lines the Extras page changes.
    pub fn store_extras(&self, launcher: &mut Ini) {
        launcher.set("game_language", self.language.0);
        launcher.set("hd_textures", if self.hd_textures { "on" } else { "off" });
    }

    pub fn store(&self, launcher: &mut Ini, game: &mut Ini) {
        launcher.set("display_mode", self.mode.0);
        self.store_extras(launcher);
        let switch = |on: bool| if on { "on" } else { "off" };
        launcher.set("skip_intro", switch(self.skip_intro));
        for (key, value) in [
            ("scale", self.scale.0),
            ("renderer", self.renderer.0),
            ("fps", self.rate.0),
            ("look", self.look.0),
            ("widescreen", switch(self.widescreen)),
            ("deinterlace", self.deinterlace.0),
            ("bilinear", self.bilinear.0),
            ("sharp_2d", self.art_filter.0),
            ("mute", switch(self.mute)),
            ("mute_in_background", switch(self.mute_background)),
            ("sound_when_slow", self.slow_sound.0),
            ("input_mode", self.input_mode.0),
            ("button_icons", self.button_icons.0),
        ] {
            game.set(key, value);
        }
        game.set("volume", &self.volume.to_string());
    }
}

fn find(choices: &[Choice], value: &str) -> Option<Choice> {
    choices.iter().find(|choice| squash(choice.0) == squash(value)).copied()
}

/// One of the pad's buttons: its line in `keys.ini` and what works it unless the player says otherwise.
pub struct Action {
    pub name: &'static str,
    pub label: &'static str,
    pub key: &'static str,
    /// Empty for the stick, which a controller's own stick does.
    pub pad: &'static str,
}

const fn action(name: &'static str, label: &'static str, key: &'static str, pad: &'static str) -> Action {
    Action { name, label, key, pad }
}

pub const STICK: usize = 4;
pub const ACTIONS: [Action; 20] = [
    action("left_up", "Move Up", "W", ""),
    action("left_down", "Move Down", "S", ""),
    action("left_left", "Move Left", "A", ""),
    action("left_right", "Move Right", "D", ""),
    action("circle", "Circle (Confirm)", "L", "b"),
    action("cross", "Cross (Cancel)", "K", "a"),
    action("square", "Square", "J", "x"),
    action("triangle", "Triangle", "I", "y"),
    action("l1", "L1", "U", "leftshoulder"),
    action("r1", "R1", "O", "rightshoulder"),
    action("l2", "L2", "Q", "axis:lefttrigger+"),
    action("r2", "R2", "E", "axis:righttrigger+"),
    action("start", "Start (Pause)", "Enter", "start"),
    action("select", "Select", "Backspace", "back"),
    action("dpad_up", "D-Pad Up", "Up", "dpup"),
    action("dpad_down", "D-Pad Down", "Down", "dpdown"),
    action("dpad_left", "D-Pad Left", "Left", "dpleft"),
    action("dpad_right", "D-Pad Right", "Right", "dpright"),
    action("l3", "L3", "Z", "leftstick"),
    action("r3", "R3", "C", "rightstick"),
];

/// Lines the engine fills with keys of its own that these defaults use for something else.
const UNUSED: [&str; 6] = ["right_up", "right_down", "right_left", "right_right", "roll", "rage"];

pub const UNBOUND: &str = "none";

/// Names the engine reads (SDL's), as the launcher offers them.
pub const KEYS: &[&str] = &[
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W",
    "X", "Y", "Z", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "Up", "Down", "Left", "Right", "Space", "Enter",
    "Esc", "Tab", "Backspace", "Left Shift", "Right Shift", "Left Ctrl", "Right Ctrl", "Left Alt", "Right Alt",
    "Comma", "Period", "Semicolon", "Minus", "Keypad 0", "Keypad 1", "Keypad 2", "Keypad 3", "Keypad 4", "Keypad 5",
    "Keypad 6", "Keypad 7", "Keypad 8", "Keypad 9", "Keypad Enter", "Left Mouse", "Right Mouse", "Middle Mouse",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Controls {
    /// The key (or keys, separated by commas) of each action.
    pub keys: [String; ACTIONS.len()],
    pub pads: [String; ACTIONS.len()],
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            keys: std::array::from_fn(|i| ACTIONS[i].key.to_owned()),
            pads: std::array::from_fn(|i| ACTIONS[i].pad.to_owned()),
        }
    }
}

impl Controls {
    pub fn load(game: &Ini) -> Self {
        let mut controls = Self::default();
        for (i, action) in ACTIONS.iter().enumerate() {
            if let Some(value) = game.get(action.name) {
                controls.keys[i] = if value.is_empty() { UNBOUND.into() } else { value.to_owned() };
            }
            if i >= STICK
                && let Some(value) = game.get(&format!("pad_{}", action.name))
            {
                controls.pads[i] = if value.is_empty() { UNBOUND.into() } else { value.to_owned() };
            }
        }
        controls
    }

    pub fn store(&self, game: &mut Ini) {
        for (i, action) in ACTIONS.iter().enumerate() {
            game.set(action.name, &self.keys[i]);
            if i >= STICK {
                game.set(&format!("pad_{}", action.name), &self.pads[i]);
            }
        }
        for name in UNUSED {
            if game.get(name).is_none() {
                game.set(name, UNBOUND);
            }
        }
    }

    /// Two actions never share an input: the other one takes the input this one had.
    pub fn map(slots: &mut [String], index: usize, input: &str) {
        if input != UNBOUND
            && let Some(other) = slots.iter().position(|slot| slot.eq_ignore_ascii_case(input))
        {
            slots.swap(index, other);
        }
        slots[index] = input.to_owned();
    }
}

/// `name = value` lines whose order, comments and unknown names survive a change. As in the
/// engine, case, spaces and punctuation of a name do not matter and the last line wins.
#[derive(Clone, Debug, Default)]
pub struct Ini {
    lines: Vec<String>,
}

fn squash(text: &str) -> String {
    text.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

fn field(line: &str) -> Option<(String, &str)> {
    let line = line.trim();
    if line.starts_with(['#', ';', '[']) {
        return None;
    }
    let (name, value) = line.split_once('=')?;
    let value = value.split(" #").next().unwrap_or_default();
    Some((squash(name), value.trim()))
}

impl Ini {
    pub fn read(path: &Path) -> Self {
        let text = fs::read_to_string(path).unwrap_or_default();
        Self { lines: text.trim_start_matches('\u{feff}').lines().map(str::to_owned).collect() }
    }

    pub fn write(&self, path: &Path) -> io::Result<()> {
        let mut text = self.lines.join("\n");
        text.push('\n');
        if fs::read_to_string(path).is_ok_and(|old| old == text) {
            return Ok(());
        }
        let folder = path.parent().ok_or_else(|| io::Error::other("missing folder"))?;
        fs::create_dir_all(folder)?;
        let mut staged = tempfile::NamedTempFile::new_in(folder)?;
        staged.write_all(text.as_bytes())?;
        staged.persist(path).map_err(|e| e.error)?;
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        let name = squash(name);
        self.lines.iter().rev().filter_map(|line| field(line)).find(|(key, _)| *key == name).map(|(_, value)| value)
    }

    pub fn set(&mut self, name: &str, value: &str) {
        let line = format!("{name} = {value}");
        let name = squash(name);
        let is_same = |line: &String| field(line).is_some_and(|(key, _)| key == name);
        match self.lines.iter().position(is_same) {
            Some(first) => {
                self.lines[first] = line;
                let mut at = 0;
                self.lines.retain(|line| {
                    at += 1;
                    at - 1 <= first || !is_same(line)
                });
            }
            None => self.lines.push(line),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ini(text: &str) -> Ini {
        Ini { lines: text.lines().map(str::to_owned).collect() }
    }

    #[test]
    fn settings_round_trip_and_keep_the_games_own_lines() {
        let (mut launcher, mut game) = (Ini::default(), ini("# mine\nmouse_speed = 2\nSound Device = DAC #1\nscale = 1\nSCALE = 3"));
        let mut settings = Settings::load(&launcher, &game);
        assert_eq!(settings.scale.0, "3");
        settings.apply_preset(Preset::Ultra);
        settings.mode = MODES[1];
        settings.volume = 45;
        settings.rate = RATES[9];
        settings.widescreen = true;
        settings.language = LANGUAGES[1];
        settings.skip_intro = false;
        settings.hd_textures = false;
        settings.mute_background = true;
        settings.slow_sound = SLOW_SOUND[1];
        settings.input_mode = INPUT_MODES[1];
        settings.button_icons = BUTTON_ICONS[2];
        settings.store(&mut launcher, &mut game);
        assert_eq!(Settings::load(&launcher, &game), settings);
        assert_eq!(game.get("fps"), Some("unlimited"));
        settings.apply_preset(Preset::Retro);
        assert_eq!(settings.rate, RATES[0]);
        assert_eq!(game.lines[..4], ["# mine", "mouse_speed = 2", "Sound Device = DAC #1", "scale = 4"]);
        assert_eq!(game.lines.iter().filter(|l| l.to_lowercase().starts_with("scale")).count(), 1);
    }

    #[test]
    fn bad_values_fall_back() {
        let game = ini("scale = 9\nlook = shiny\nvolume = loud\nfps = 7\nrenderer = pcsx2 # try");
        let settings = Settings::load(&Ini::default(), &game);
        assert_eq!(settings, Settings { renderer: RENDERERS[1], ..Settings::default() });
    }

    #[test]
    fn controls_round_trip_and_swap() {
        let mut controls = Controls::default();
        Controls::map(&mut controls.keys, 4, "K");
        assert_eq!((controls.keys[4].as_str(), controls.keys[5].as_str()), ("K", "L"));
        Controls::map(&mut controls.pads, 4, UNBOUND);
        Controls::map(&mut controls.pads, 5, UNBOUND);
        assert_eq!((controls.pads[4].as_str(), controls.pads[5].as_str()), (UNBOUND, UNBOUND));
        let mut game = ini("right_up = T");
        controls.store(&mut game);
        assert_eq!(Controls::load(&game), controls);
        assert_eq!(game.get("right_up"), Some("T"));
        assert_eq!(game.get("rage"), Some("none"));
    }

    #[test]
    fn default_inputs_are_unique_and_offered() {
        for (i, action) in ACTIONS.iter().enumerate() {
            assert!(KEYS.contains(&action.key), "{}", action.key);
            assert_eq!(action.pad.is_empty(), i < STICK);
            assert_eq!(ACTIONS.iter().filter(|a| a.key == action.key).count(), 1);
        }
    }
}
