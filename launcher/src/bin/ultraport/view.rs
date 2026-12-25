use std::sync::Arc;

use rune::{
    Align, Cx, Edge, El, Icon, Image, ImageCache, Spring, SpringPair, SurfaceFit, Transition, col, el, row, text,
};

use crate::astryx::{self, Kit, Tab, Tone, WindowButtons};
use crate::cards::{self, Slot};
use crate::disc::{GAMES, Game};
use crate::extras::{self, Extra, Kind, State};
use crate::icons;
use crate::kit::{self as ui, Placement};
use crate::settings::{
    ACTIONS, ART_FILTERS, BILINEAR, BUTTON_ICONS, Choice, DEINTERLACE, INPUT_MODES, KEYS, LOOKS, MODES, Preset, RATES, RENDERERS, SCALES,
    SLOW_SOUND, STICK, UNBOUND,
};
use crate::{App, Change, Message, Page, Picker, SettingsTab, Source, ToastNotice};

const ICON: &[u8] = include_bytes!("../../../assets/ultraport.png");
const PADS: usize = ACTIONS.len() - STICK;

macro_rules! pad_art {
    ($system:literal: $($name:literal),+ $(,)?) => {
        [$(include_bytes!(concat!("../../../assets/pads/icons/", $system, "/", $name, ".png")) as &[u8]),+]
    };
}

/// In the order of `ACTIONS`, after the stick's four directions.
const DUALSHOCK_ART: [&[u8]; PADS] = pad_art!("playstation":
    "playstation_button_color_circle", "playstation_button_color_cross", "playstation_button_color_square",
    "playstation_button_color_triangle", "playstation_trigger_l1", "playstation_trigger_r1", "playstation_trigger_l2",
    "playstation_trigger_r2", "playstation_button_start", "playstation_button_select", "playstation_dpad_up",
    "playstation_dpad_down", "playstation_dpad_left", "playstation_dpad_right", "playstation_button_l3",
    "playstation_button_r3",
);
const XBOX_ART: [&[u8]; PADS] = pad_art!("xbox":
    "xbox_button_color_b", "xbox_button_color_a", "xbox_button_color_x", "xbox_button_color_y", "xbox_lb", "xbox_rb",
    "xbox_lt", "xbox_rt", "xbox_button_menu", "xbox_button_view", "xbox_dpad_up", "xbox_dpad_down", "xbox_dpad_left",
    "xbox_dpad_right", "xbox_ls", "xbox_rs",
);
const DUALSHOCK_LABELS: [&str; PADS] = [
    "Circle", "Cross", "Square", "Triangle", "L1", "R1", "L2", "R2", "Start", "Select", "Up", "Down", "Left", "Right",
    "L3", "R3",
];
const XBOX_LABELS: [&str; PADS] = [
    "B", "A", "X", "Y", "LB", "RB", "LT", "RT", "Menu", "View", "D-Pad Up", "D-Pad Down", "D-Pad Left", "D-Pad Right",
    "LS Click", "RS Click",
];
const DUALSHOCK_STICK: &[u8] = include_bytes!("../../../assets/pads/icons/playstation/playstation_stick_l.png");
const XBOX_STICK: &[u8] = include_bytes!("../../../assets/pads/icons/xbox/xbox_stick_l.png");

pub struct Artwork {
    pub cache: Arc<ImageCache>,
    icon: Image,
    dualshock_stick: Image,
    xbox_stick: Image,
    dualshock: [Image; PADS],
    xbox: [Image; PADS],
}

impl Artwork {
    pub fn load(cache: Arc<ImageCache>) -> Self {
        Self {
            icon: cache.load(ICON),
            dualshock_stick: cache.load(DUALSHOCK_STICK),
            xbox_stick: cache.load(XBOX_STICK),
            dualshock: DUALSHOCK_ART.map(|bytes| cache.load(bytes)),
            xbox: XBOX_ART.map(|bytes| cache.load(bytes)),
            cache,
        }
    }
}

fn enter_only(transition: Transition) -> Transition {
    transition.springs(SpringPair::new(Spring::new(0.2, 0.0), Spring::NONE))
}

fn body(kit: &Kit, value: impl Into<String>) -> El {
    text(value).font(kit.ty.ui).color(kit.c.text_base)
}

fn muted(kit: &Kit, value: impl Into<String>) -> El {
    text(value).font(kit.ty.ui).color(kit.c.text_muted)
}

fn medium(kit: &Kit, value: &str) -> El {
    text(value).font(kit.ty.ui_medium).color(kit.c.text_base)
}

fn section_header(kit: &Kit, title: &str) -> El {
    astryx::section(kit, title, None).pb(4.0)
}

fn art(image: Option<&Image>, width: f32, height: f32) -> El {
    let area = el().size(width, height);
    if let Some(image) = image {
        area.pixels_fit(image.pixels(), SurfaceFit::Fit)
    } else {
        area
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonVariant {
    Contrast,
    Neutral,
    GhostMuted,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ControlSize {
    Regular,
    Large,
}

#[allow(clippy::too_many_arguments)]
fn ultra_button(
    kit: &Kit,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Option<&'static Icon>,
    variant: ButtonVariant,
    size: ControlSize,
    disabled: bool,
    on_press: ui::Press<App>,
) -> El {
    let astryx_variant = match variant {
        ButtonVariant::Contrast => ui::Variant::Primary,
        ButtonVariant::Neutral => ui::Variant::Secondary,
        ButtonVariant::GhostMuted => ui::Variant::Ghost,
    };
    let astryx_size = match size {
        ControlSize::Regular => ui::Size::Regular,
        ControlSize::Large => ui::Size::Large,
    };
    ui::button(
        kit,
        key,
        label,
        glyph,
        astryx_variant,
        astryx_size,
        disabled,
        on_press,
    )
}

#[allow(clippy::too_many_arguments)]
fn ultra_icon_button(
    kit: &Kit,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: &'static Icon,
    neutral: bool,
    danger_hover: bool,
    size: ControlSize,
    on_press: impl Fn(&mut App, &mut rune::Tx) + 'static,
) -> El {
    let astryx_size = match size {
        ControlSize::Regular => ui::Size::Regular,
        ControlSize::Large => ui::Size::Large,
    };
    ui::icon_button(
        kit,
        key,
        label,
        glyph,
        neutral,
        danger_hover,
        astryx_size,
        on_press,
    )
}

fn action(
    kit: &Kit,
    key: &str,
    label: &str,
    glyph: &'static Icon,
    message: Option<Message>,
    variant: ButtonVariant,
) -> El {
    let disabled = message.is_none();
    let cb: ui::Press<App> = message.map(|m| {
        let f: ui::Handler<App> =
            Box::new(move |app: &mut App, tx| app.update(m.clone(), tx));
        f
    });
    ultra_button(kit, key, label, Some(glyph), variant, ControlSize::Large, disabled, cb)
}

/// A destination in the title bar.
fn nav_button(kit: &Kit, key: &str, label: &str, glyph: &'static Icon, message: Option<Message>, variant: ButtonVariant) -> El {
    let disabled = message.is_none();
    let cb: ui::Press<App> =
        message.map(|m| Box::new(move |app: &mut App, tx: &mut rune::Tx| app.update(m.clone(), tx)) as ui::Handler<App>);
    ultra_button(kit, key, label, Some(glyph), variant, ControlSize::Regular, disabled, cb)
}

fn caption(kit: &Kit, key: &str, label: &str, glyph: &'static Icon, message: Message) -> El {
    let danger = matches!(message, Message::Close);
    let muted_icon = matches!(message, Message::OpenCoffee);
    ultra_icon_button(
        kit,
        key,
        label,
        glyph,
        !muted_icon,
        danger,
        ControlSize::Regular,
        move |app: &mut App, tx| app.update(message.clone(), tx),
    )
}

pub fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = ui::theme();
    let mut overlays = Vec::new();
    let brand = row()
        .gap(8.0)
        .center_y()
        .window_drag()
        .child(art(app.assets.as_ref().map(|a| &a.icon), 26.0, 26.0))
        .child(text("UltraPort").font(kit.subheading).color(kit.c.text_strong))
        .child(muted(kit, concat!("v", env!("CARGO_PKG_VERSION"))));
    let nav = (app.page != Page::Welcome).then(|| {
        let tabs = [
            ("Arena", "arena", &icons::ARENA, Page::Arena),
            ("Settings", "settings", &icons::SETTINGS, Page::Settings),
            ("Controls", "controls", &icons::GAMEPAD, Page::Controls),
            ("Saves", "saves", &icons::SAVE, Page::Saves),
            ("Extras", "extras", &icons::PACKAGE, Page::Extras),
        ];
        row().key("navigation").gap(4.0).children(tabs.into_iter().map(|(label, key, glyph, page)| {
            let variant = if app.page == page { ButtonVariant::Neutral } else { ButtonVariant::GhostMuted };
            nav_button(kit, key, label, glyph, Some(Message::Page(page)), variant)
        }))
    });
    // The window buttons are the launcher's own: Rune doesn't minimize a borderless window.
    let window_buttons = vec![
        caption(kit, "buy-coffee", "Buy Me a Coffee", &icons::COFFEE, Message::OpenCoffee),
        caption(kit, "minimize", "Minimize", &icons::MINUS, Message::Minimize),
        caption(kit, "close", "Close", &icons::CLOSE, Message::Close),
    ];
    let header = astryx::title_bar::<App>(
        kit,
        brand,
        nav,
        window_buttons,
        WindowButtons { minimize: false, maximize: false, close: false },
    )
    .key("header");
    let page = match app.page {
        Page::Welcome => welcome(app, kit),
        Page::Arena => arena(app, kit),
        Page::Settings => settings(app, kit, &mut overlays),
        Page::Controls => controls(app, kit, &mut overlays),
        Page::Saves => saves(app, kit),
        Page::Extras => extras_page(app, kit),
    };
    let mut shell = col()
        .key("shell")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .items_stretch()
        .child(header)
        .child(page);
    if app.page != Page::Welcome {
        shell = shell.child(footer(app, kit));
    }
    if let Some(notice) = &app.toast {
        let footer_clearance = if app.page == Page::Welcome { 0.0 } else { FOOTER_HEIGHT };
        overlays.push(astryx::toast_stack_above(vec![toast_card(app, kit, notice)], footer_clearance));
    }
    astryx::root(shell, overlays)
}

fn toast_card(app: &App, kit: &Kit, notice: &ToastNotice) -> El {
    let id = notice.id;
    let tone = if notice.error { Tone::Error } else { Tone::Success };
    let mut toast = astryx::Toast::new(&format!("toast-{id}"), tone, notice.detail.clone().unwrap_or_default())
        .title(notice.title.clone())
        .on_close(kit, move |app: &mut App| {
            if app.toast.as_ref().is_some_and(|t| t.id == id) {
                app.toast = None;
            }
        });
    if notice.crash_action && !app.busy {
        toast = toast.action(kit, "Copy Crash Report", move |app: &mut App, tx| {
            app.toast = None;
            app.update(Message::CopyReport, tx);
        });
    }
    toast.build(kit).transition(Transition::move_edge(Edge::Bottom)).motion(Spring::new(0.28, 0.0))
}

fn choose_disc(app: &App, kit: &Kit) -> El {
    action(
        kit,
        "pick-disc",
        "Choose ISO…",
        &icons::DISC,
        (!app.busy).then_some(Message::Pick(Picker::Disc)),
        ButtonVariant::Contrast,
    )
}

fn welcome(app: &App, kit: &Kit) -> El {
    if app.busy {
        return col()
            .key("welcome-page")
            .grow(1.0)
            .min_h(0.0)
            .center()
            .gap(14.0)
            .child(ui::loader(kit, "welcome-loader", 28.0))
            .child(muted(kit, &app.status));
    }
    astryx::empty_page(
        kit,
        "welcome-page",
        &icons::DISC,
        "Choose Your Game Disc",
        "Select your Ultraman Fighting Evolution 2, 3 or Rebirth ISO file.",
        Some(row().mt(8.0).child(choose_disc(app, kit))),
    )
}

fn arena(app: &App, kit: &Kit) -> El {
    let page = el().key("arena-page").grow(1.0).min_h(0.0).fill(kit.c.bg_base).transition(Transition::none());
    let Some(backdrop) = app.backdrops.get(app.backdrop) else {
        let mut empty = col().w_full().h_full().center().gap(14.0);
        if app.drawing {
            empty = empty
                .child(ui::loader(kit, "arena-loader", 28.0))
                .child(muted(kit, "Drawing backdrops from your disc. You can play right away."));
        }
        return page.child(empty.key("arena-empty"));
    };
    page.child(
        el().key("arena-stage").absolute(0.0, 0.0).w_full().h_full().dissolve().child(
            el().key(format!("arena-backdrop-{}", app.backdrop_seq))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pixels_fit(backdrop.pixels(), SurfaceFit::Fill)
                .surface_anchor(Align::Center, Align::Start)
                .transition(Transition::opacity())
                .motion(Spring::new(0.65, 0.0)),
        ),
    )
}

fn footer(app: &App, kit: &Kit) -> El {
    let status = col()
        .min_w(0.0)
        .gap(3.0)
        .child(body(kit, &app.status))
        .child(
            text(format!(
                "{}  ·  {}  ·  {}  ·  {}",
                app.settings.scale.1,
                match app.settings.rate.0 {
                    "original" => format!("{} FPS", app.game.fps),
                    "display" => "Display's FPS".to_owned(),
                    "unlimited" => "Unlimited FPS".to_owned(),
                    _ => app.settings.rate.1.to_owned(),
                },
                app.settings.mode.1,
                if app.settings.renderer.0 == "pcsx2" { "PCSX2 Renderer" } else { "Built-In Renderer" },
            ))
            .font(kit.ty.small)
            .color(kit.c.text_muted),
        );
    let play_action = if app.playing {
        let label = if app.stopping { "Stopping…" } else { "Stop" };
        ui::button(
            kit,
            "footer-play-action",
            label,
            Some(&icons::STOP),
            ui::Variant::Destructive,
            ui::Size::Large,
            false,
            (!app.stopping).then(|| {
                let f: ui::Handler<App> =
                    Box::new(|app: &mut App, tx| app.update(Message::StopGame, tx));
                f
            }),
        )
    } else {
        action(kit, "footer-play-action", "Play", &icons::PLAY, (!app.busy).then_some(Message::Play), ButtonVariant::Contrast)
    }
    .w(124.0)
    .transition(Transition::none());
    let at = GAMES.iter().position(|game| std::ptr::eq(*game, app.game));
    let games = astryx::SegmentedControl::new(&GAMES.iter().map(|game| game.short).collect::<Vec<_>>(), at)
        .label("Game")
        .on_pick(|app: &mut App, at: usize, tx: &mut rune::Tx| app.update(Message::Game(GAMES[at]), tx));
    astryx::status_bar(kit, status, vec![astryx::segmented(kit, "games", games), play_action]).key("footer").min_h(FOOTER_HEIGHT)
}

/// The footer's height, which toasts keep clear of.
const FOOTER_HEIGHT: f32 = 64.0;

#[allow(clippy::too_many_arguments)]
fn selection<T: Clone + 'static>(
    key: &str,
    title: &str,
    current: &str,
    options: Vec<(T, String)>,
    width: f32,
    placement: Placement,
    app: &App,
    kit: &Kit,
    overlays: &mut Vec<El>,
    choose: impl Fn(T) -> Message + Clone + 'static,
) -> El {
    let labels: Vec<_> = options.iter().map(|(_, label)| label.clone()).collect();
    let toggle = key.to_owned();
    let min_menu_w = width.max(160.0);
    ui::select(
        kit,
        key,
        title,
        current,
        &labels,
        width,
        min_menu_w,
        placement,
        app.busy,
        app.menu.as_deref() == Some(key),
        move |app: &mut App| {
            app.menu = (app.menu.as_ref() != Some(&toggle)).then(|| toggle.clone());
        },
        |app: &mut App| app.menu = None,
        move |app: &mut App, label, tx| {
            app.menu = None;
            if let Some((choice, _)) = options.iter().find(|(_, name)| name == label) {
                app.update(choose(choice.clone()), tx);
            }
        },
        overlays,
    )
}

fn page_frame(kit: &Kit, key: &str, title: &str, subtitle: &str, actions: El) -> El {
    col()
        .key(key.to_owned())
        .grow(1.0)
        .min_h(0.0)
        .fill(kit.c.page)
        .items_stretch()
        .gap(16.0)
        .px(astryx::layout::PAGE_INSET)
        .pt(20.0)
        .transition(enter_only(Transition::offset(0.0, 8.0).combined(Transition::opacity())))
        .child(astryx::page_header(kit, title, subtitle, vec![actions]))
}

fn setting_row(kit: &Kit, label: &str, control: El) -> El {
    astryx::field_row(kit, label, "", control).key(format!("row-{label}"))
}

fn toggle_switch(
    kit: &Kit,
    key: &str,
    label: &str,
    checked: bool,
    active: bool,
    on_toggle: impl Fn(&mut App, &mut rune::Tx) + 'static,
) -> El {
    ui::switch(kit, key, label, checked, !active, on_toggle)
}

type Toggle = (&'static str, &'static str, bool, fn(bool) -> Change);

fn switch_row(app: &App, kit: &Kit, (key, label, on, change): Toggle) -> El {
    setting_row(
        kit,
        label,
        toggle_switch(kit, key, label, on, !app.busy, move |app, tx| app.update(Message::Change(change(!on)), tx)),
    )
}

type Options = (&'static str, &'static str, Choice, &'static [Choice], fn(Choice) -> Change);

fn choice_row(app: &App, kit: &Kit, overlays: &mut Vec<El>, (key, label, current, choices, change): Options) -> El {
    let options = choices.iter().map(|choice| (*choice, choice.1.to_owned())).collect();
    let control = selection(
        key,
        label,
        current.1,
        options,
        196.0,
        Placement::BottomEnd,
        app,
        kit,
        overlays,
        move |choice| Message::Change(change(choice)),
    );
    setting_row(kit, label, control)
}

fn column(kit: &Kit, key: &str, title: &str, rows: Vec<El>) -> El {
    col().key(key.to_owned()).grow(1.0).min_w(0.0).gap(2.0).child(section_header(kit, title)).children(rows)
}

fn two_columns(kit: &Kit, key: &str, left: El, right: El) -> El {
    row().key(key.to_owned()).w_full().gap(24.0).child(left).child(ui::v_divider(kit).key("divider")).child(right)
}

fn settings(app: &App, kit: &Kit, overlays: &mut Vec<El>) -> El {
    let cfg = &app.settings;
    let active = !app.busy;
    let groups = [SettingsTab::Graphics, SettingsTab::Sound, SettingsTab::System];
    let tabs = vec![Tab::new("Display & Graphics"), Tab::new("Sound & Input"), Tab::new("Source & Support")];
    let current = groups.iter().position(|tab| *tab == app.settings_tab).unwrap_or(0);
    let tab_bar = astryx::tabs(kit, "settings-group-tabs", "Settings groups", tabs, current, move |app: &mut App, i| {
        app.settings_tab = groups[i];
        app.menu = None;
    });
    let content = match app.settings_tab {
        SettingsTab::Graphics => {
            let preset = |key: &str, label: &str, preset| {
                ultra_button(
                    kit,
                    key,
                    label,
                    None,
                    ButtonVariant::Neutral,
                    ControlSize::Regular,
                    !active,
                    active.then(|| {
                        Box::new(move |app: &mut App, tx: &mut rune::Tx| {
                            app.update(Message::Change(Change::Preset(preset)), tx);
                        }) as ui::Handler<App>
                    }),
                )
            };
            let presets = astryx::action_card(
                kit,
                "presets",
                "Quick Presets",
                "",
                vec![
                    preset("preset-retro", "Old TV (1x)", Preset::Retro),
                    preset("preset-balanced", "Balanced (2x)", Preset::Balanced),
                    preset("preset-ultra", "Ultra (4x)", Preset::Ultra),
                ],
            );
            let mut left = vec![
                choice_row(app, kit, overlays, ("display-mode", "Display Mode", cfg.mode, MODES, Change::Mode)),
                choice_row(app, kit, overlays, ("scale", "Internal Resolution", cfg.scale, SCALES, Change::Scale)),
                choice_row(app, kit, overlays, ("rate", "Frame Rate", cfg.rate, RATES, Change::Rate)),
            ];
            if app.paths.widescreen(app.game).is_some() {
                left.push(switch_row(app, kit, ("widescreen", "Widescreen 16:9", cfg.widescreen, Change::Widescreen)));
            }
            if app.paths.skip_intro(app.game).is_some() {
                left.push(switch_row(app, kit, ("skip-intro", "Skip Intro", cfg.skip_intro, Change::SkipIntro)));
            }
            let right = vec![
                choice_row(app, kit, overlays, ("renderer", "Renderer", cfg.renderer, RENDERERS, Change::Renderer)),
                choice_row(app, kit, overlays, ("look", "Picture Scaling", cfg.look, LOOKS, Change::Look)),
                choice_row(
                    app,
                    kit,
                    overlays,
                    ("bilinear", "Texture Filtering", cfg.bilinear, BILINEAR, Change::Bilinear),
                ),
                choice_row(
                    app,
                    kit,
                    overlays,
                    ("art-filter", "2D Art Filter", cfg.art_filter, ART_FILTERS, Change::ArtFilter),
                ),
                choice_row(
                    app,
                    kit,
                    overlays,
                    ("deinterlace", "Deinterlacing", cfg.deinterlace, DEINTERLACE, Change::Deinterlace),
                ),
            ];
            col().key("settings-graphics-content").w_full().gap(16.0).child(presets.key("presets-card")).child(
                two_columns(
                    kit,
                    "graphics-columns",
                    column(kit, "graphics-left", "Display", left),
                    column(kit, "graphics-right", "Picture Quality", right),
                ),
            )
        }
        SettingsTab::Sound => {
            let volume = selection(
                "volume",
                "Master Volume",
                &format!("{}%", cfg.volume),
                (0..=100).step_by(5).map(|value| (value, format!("{value}%"))).collect(),
                100.0,
                Placement::BottomEnd,
                app,
                kit,
                overlays,
                |value| Message::Change(Change::Volume(value)),
            );
            let left = vec![
                setting_row(kit, "Master Volume", volume),
                switch_row(app, kit, ("mute", "Mute", cfg.mute, Change::Mute)),
                switch_row(
                    app,
                    kit,
                    ("mute-background", "Mute in Background", cfg.mute_background, Change::MuteBackground),
                ),
                choice_row(
                    app,
                    kit,
                    overlays,
                    ("slow-sound", "Sound When Slow", cfg.slow_sound, SLOW_SOUND, Change::SlowSound),
                ),
            ];
            let mut right = vec![choice_row(
                app,
                kit,
                overlays,
                ("input-mode", "Player 1 Input", cfg.input_mode, INPUT_MODES, Change::InputMode),
            )];
            if app.paths.buttons(app.game).is_some() {
                right.push(choice_row(
                    app,
                    kit,
                    overlays,
                    ("button-icons", "Button Icons", cfg.button_icons, BUTTON_ICONS, Change::ButtonIcons),
                ));
            }
            two_columns(
                kit,
                "settings-sound-content",
                column(kit, "sound-left", "Sound", left),
                column(kit, "sound-right", "Input", right),
            )
        }
        SettingsTab::System => system(app, kit),
    };
    let scroll_key = match app.settings_tab {
        SettingsTab::Graphics => "settings-graphics-scroll",
        SettingsTab::Sound => "settings-sound-scroll",
        SettingsTab::System => "settings-system-scroll",
    };
    let actions = row()
        .gap(8.0)
        .child(action(
            kit,
            "reset-settings",
            "Restore Defaults",
            &icons::RESET,
            active.then_some(Message::Change(Change::Defaults)),
            ButtonVariant::Neutral,
        ))
        .child(action(
            kit,
            "save-settings",
            "Save Settings",
            &icons::SAVE,
            active.then_some(Message::Save),
            ButtonVariant::Contrast,
        ));
    page_frame(kit, "settings-page", "Settings", "", actions).child(tab_bar).child(
        ui::scroll_area(kit, scroll_key, content.pb(12.0))
            .transition(enter_only(Transition::offset(0.0, 8.0).combined(Transition::opacity()))),
    )
}

fn small(kit: &Kit, value: impl Into<String>) -> El {
    text(value).font(kit.ty.small).color(kit.c.text_muted)
}

/// A game and the disc image it is played from.
fn source_row(app: &App, kit: &Kit, source: &Source, game: &'static Game) -> El {
    let (note, wrong) = match &source.check {
        _ if source.path.is_empty() => (None, None),
        None => (Some("Checking…".to_owned()), None),
        Some(Ok(disc)) if std::ptr::eq(disc.game, game) => (Some(disc.identity()), None),
        Some(Ok(disc)) => (None, Some(format!("This file is now {}.", disc.game.name))),
        Some(Err(error)) => (None, Some(error.clone())),
    };
    let detail = match wrong {
        Some(wrong) => text(wrong).font(kit.ty.small).color(kit.c.danger.fg).truncate(),
        None if source.path.is_empty() => small(kit, "No disc image chosen yet."),
        None => small(kit, &source.path).truncate_middle(),
    };
    let (label, variant) =
        if source.path.is_empty() { ("Choose ISO…", ButtonVariant::Contrast) } else { ("Change…", ButtonVariant::Neutral) };
    let choose = action(
        kit,
        &format!("source-{}", game.serial),
        label,
        &icons::DISC,
        (!app.busy).then_some(Message::PickSource(game)),
        variant,
    );
    row()
        .key(format!("source-row-{}", game.serial))
        .w_full()
        .center_y()
        .gap(16.0)
        .child(col().grow(1.0).shrink().min_w(0.0).gap(2.0).child(medium(kit, game.name)).child(detail.min_w(0.0)))
        .children(note.map(|note| muted(kit, note)))
        .child(choose)
}

fn megabytes(bytes: u64) -> String {
    format!("{} MB", (bytes as f64 / f64::from(1 << 20)).round())
}

/// One extra of one game: what it is, and the button for what can be done with it.
fn extra_row(app: &App, kit: &Kit, extra: &'static Extra, state: State) -> El {
    let key = format!("{:?}-{}", extra.kind, extra.game.serial).to_lowercase();
    let button = |name: &str, label: &str, glyph, message: Option<Message>, variant| {
        action(kit, &format!("{name}-{key}"), label, glyph, message, variant).transition(Transition::none())
    };
    if let Some((_, progress)) = app.downloads.iter().find(|(other, _)| std::ptr::eq(*other, extra)) {
        use std::sync::atomic::Ordering::Relaxed;
        let done = progress.bytes.load(Relaxed).min(extra.size);
        let installing = progress.installing.load(Relaxed);
        let part = done as f32 / extra.size as f32;
        let said = if installing {
            "Installing…".to_owned()
        } else {
            format!("{} of {}", megabytes(done), megabytes(extra.size))
        };
        let words = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(5.0)
            .child(row().w_full().justify_between().child(medium(kit, extra.game.short)).child(small(kit, said)))
            .child(astryx::progress_bar(kit, format!("bar-{key}"), format!("{} download", extra.game.short), (!installing).then_some(part)));
        let cancel = (!installing).then_some(Message::CancelExtra(extra));
        return row()
            .key(format!("row-{key}"))
            .w_full()
            .min_h(44.0)
            .center_y()
            .gap(16.0)
            .child(words)
            .child(button("cancel", "Cancel", &icons::CLOSE, cancel, ButtonVariant::Neutral));
    }
    let get = |label, glyph, variant| button("get", label, glyph, Some(Message::GetExtra(extra)), variant);
    let remove = || button("remove", "Remove", &icons::CLOSE, (!app.busy).then_some(Message::RemoveExtra(extra)), ButtonVariant::GhostMuted);
    let (detail, controls) = match state {
        State::Missing => (megabytes(extra.size), vec![get("Download", &icons::DOWNLOAD, ButtonVariant::Neutral)]),
        State::Installed => ("Installed".to_owned(), vec![remove()]),
        State::Outdated => {
            (format!("Update available · {}", megabytes(extra.size)), vec![remove(), get("Update", &icons::DOWNLOAD, ButtonVariant::Contrast)])
        }
    };
    let controls = row().gap(8.0).center_y().children(controls);
    astryx::field_row(kit, extra.game.short, &detail, controls).key(format!("row-{key}")).min_h(44.0)
}

fn extras_page(app: &App, kit: &Kit) -> El {
    let part = |kind: Kind, key: &'static str, label: &'static str, about: &str, on: bool| {
        let rows: Vec<_> = extras::all().iter().zip(&app.extras).filter(|(extra, _)| extra.kind == kind).collect();
        let any = rows.iter().any(|(_, state)| **state != State::Missing);
        let switch = toggle_switch(kit, key, label, on && any, any && !app.busy, move |app, tx| {
            app.update(Message::UseExtra(kind, !on), tx);
        });
        col()
            .key(format!("extra-{key}"))
            .grow(1.0)
            .min_w(0.0)
            .gap(6.0)
            .child(section_header(kit, kind.title()))
            .child(small(kit, about).wrap())
            .child(setting_row(kit, label, switch))
            .children(rows.into_iter().map(|(extra, state)| extra_row(app, kit, extra, *state)))
    };
    let english = part(
        Kind::English,
        "use-english",
        "Use English",
        "Menus, stories, briefings and names in English. Off: the original Japanese.",
        app.settings.language.0 == "english",
    );
    let textures = part(
        Kind::Textures,
        "use-hd-textures",
        "Use HD Textures",
        "Sharper pictures for the fighters and arenas. Off: the original ones.",
        app.settings.hd_textures,
    );
    let install = action(
        kit,
        "install-extras",
        "Install From File…",
        &icons::FOLDER,
        (!app.busy).then_some(Message::PickExtras),
        ButtonVariant::Neutral,
    );
    page_frame(kit, "extras-page", "Extras", "Optional downloads. UltraPort works without them.", install)
        .child(ui::scroll_area(kit, "extras-scroll", two_columns(kit, "extras-columns", english, textures).pb(12.0)))
}

fn system(app: &App, kit: &Kit) -> El {
    let active = !app.busy;
    let source_card = astryx::card(
        kit,
        "source",
        col()
            .w_full()
            .gap(10.0)
            .padding(4.0)
            .child(medium(kit, "Game Sources"))
            .children(app.sources.iter().zip(GAMES).map(|(source, game)| source_row(app, kit, source, game))),
    );
    let diagnostics = astryx::action_card(
        kit,
        "diagnostics",
        "Diagnostics & Crash Reports",
        "Open the last game log, or copy your settings and the log to the clipboard.",
        vec![
            action(kit, "open-log", "Open Log", &icons::FOLDER, Some(Message::OpenLog), ButtonVariant::Neutral),
            action(
                kit,
                "copy-report",
                "Copy Crash Report",
                &icons::PACKAGE,
                active.then_some(Message::CopyReport),
                ButtonVariant::Neutral,
            ),
        ],
    );
    let folder = astryx::action_card(
        kit,
        "folder",
        "UltraPort Folder",
        "Memory cards, quick saves, settings and logs.",
        vec![action(kit, "open-folder", "Open Folder", &icons::FOLDER, Some(Message::OpenFolder), ButtonVariant::Neutral)],
    );
    let support = astryx::action_card(
        kit,
        "support",
        "Support UltraPort",
        "Enjoying Ultraman Fighting Evolution on PC? Support ongoing development.",
        vec![action(
            kit,
            "support-coffee",
            "Buy Me a Coffee",
            &icons::COFFEE,
            Some(Message::OpenCoffee),
            ButtonVariant::Neutral,
        )],
    );
    col()
        .key("settings-system-content")
        .w_full()
        .gap(12.0)
        .child(source_card.key("source-card"))
        .child(diagnostics.key("diagnostics-card"))
        .child(folder.key("folder-card"))
        .child(support.key("support-card"))
}

fn control_columns(action: El, keyboard: El, playstation: El, xbox: El) -> El {
    row()
        .w_full()
        .center_y()
        .h(35.0)
        .gap(12.0)
        .px(10.0)
        .child(el().grow(1.0).min_w(0.0).child(action))
        .child(el().w(144.0).child(keyboard))
        .child(el().w(182.0).child(playstation))
        .child(el().w(182.0).child(xbox))
}

/// A pad picture beside its control.
fn pad_cell(image: Option<&Image>, control: El) -> El {
    row().gap(7.0).center_y().child(art(image, 21.0, 21.0)).child(control)
}

fn controls(app: &App, kit: &Kit, overlays: &mut Vec<El>) -> El {
    let active = !app.busy;
    let actions = row()
        .gap(8.0)
        .child(action(
            kit,
            "reset-controls",
            "Restore Defaults",
            &icons::RESET,
            active.then_some(Message::ResetControls),
            ButtonVariant::Neutral,
        ))
        .child(action(
            kit,
            "save-controls",
            "Save Controls",
            &icons::SAVE,
            active.then_some(Message::Save),
            ButtonVariant::Contrast,
        ));
    let headings = control_columns(
        medium(kit, "Action"),
        medium(kit, "Keyboard"),
        medium(kit, "DualShock"),
        medium(kit, "Xbox Controller"),
    )
    .pr(24.0)
    .fill(kit.c.layer_01)
    .radius(kit.radius.sm);
    let unbound = || (UNBOUND.to_owned(), "Unbound".to_owned());
    let assets = app.assets.as_ref();
    let mut list = col().w_full();
    for (index, input) in ACTIONS.iter().enumerate() {
        let key = app.controls.keys[index].as_str();
        let key_label = if key.eq_ignore_ascii_case(UNBOUND) { "Unbound" } else { key };
        let keyboard = selection(
            &format!("key-{}", input.name),
            input.label,
            key_label,
            KEYS.iter().map(|key| ((*key).to_owned(), (*key).to_owned())).chain([unbound()]).collect(),
            132.0,
            Placement::BottomStart,
            app,
            kit,
            overlays,
            move |key| Message::MapKey(index, key),
        );
        let (dualshock, xbox) = if index < STICK {
            (
                pad_cell(assets.map(|a| &a.dualshock_stick), body(kit, "Left Stick")),
                pad_cell(assets.map(|a| &a.xbox_stick), body(kit, "Left Stick")),
            )
        } else {
            let assigned = &app.controls.pads[index];
            let mapped = ACTIONS[STICK..].iter().position(|a| a.pad.eq_ignore_ascii_case(assigned));
            let mut pad = |system: &str, labels: &[&str; PADS], image: Option<&Image>| {
                // The game can hold an input that has no picture here, such as a stick direction.
                let label = match mapped {
                    Some(at) => labels[at],
                    None if assigned.eq_ignore_ascii_case(UNBOUND) => "Unbound",
                    None => assigned,
                };
                let options = ACTIONS[STICK..].iter().zip(labels).map(|(a, label)| (a.pad.to_owned(), (*label).to_owned()));
                let control = selection(
                    &format!("{system}-{}", input.name),
                    input.label,
                    label,
                    options.chain([unbound()]).collect(),
                    142.0,
                    Placement::BottomStart,
                    app,
                    kit,
                    overlays,
                    move |input| Message::MapPad(index, input),
                );
                pad_cell(image, control)
            };
            (
                pad("dualshock", &DUALSHOCK_LABELS, mapped.and_then(|at| assets.map(|a| &a.dualshock[at]))),
                pad("xbox", &XBOX_LABELS, mapped.and_then(|at| assets.map(|a| &a.xbox[at]))),
            )
        };
        list = list.child(control_columns(body(kit, input.label), keyboard, dualshock, xbox).key(input.name));
    }
    page_frame(kit, "controls-page", "Controls", "", actions)
        .child(headings)
        .child(ui::scroll_area(kit, "controls-scroll", list.pr(14.0)))
}

fn save_row(app: &App, kit: &Kit, slot: &Slot) -> El {
    let control = if app.selected == slot.id {
        row().key(format!("active-save-{}", slot.id)).center_y().child(ui::active_badge(kit, "Active"))
    } else {
        action(
            kit,
            &format!("use-save-{}", slot.id),
            "Use Card",
            &icons::CHECK,
            (!app.busy).then(|| Message::SelectSlot(slot.id.clone())),
            ButtonVariant::Neutral,
        )
    }
    .transition(enter_only(Transition::scale(0.94).combined(Transition::opacity())));
    let export = action(
        kit,
        &format!("export-save-{}", slot.id),
        "Export…",
        &icons::SAVE,
        (!app.busy && slot.has_save).then(|| Message::ExportSave(slot.clone())),
        ButtonVariant::GhostMuted,
    );
    let detail = if slot.id == cards::COMPLETE {
        "Everything unlocked and finished. My Progress stays as it is.".to_owned()
    } else if slot.has_save {
        format!("Holds a save of {}.", app.game.name)
    } else if slot.id == cards::DEFAULT {
        "No save yet. The game makes one here when you save.".to_owned()
    } else {
        format!("No save of {} on this card.", app.game.name)
    };
    astryx::action_card(kit, &format!("save-row-{}", slot.id), &slot.label, &detail, vec![export, control])
        .transition(Transition::offset(0.0, 6.0).combined(Transition::opacity()))
}

fn saves(app: &App, kit: &Kit) -> El {
    let mut list = col().w_full().gap(8.0);
    let own = app.slots.iter().take_while(|slot| [cards::DEFAULT, cards::COMPLETE].contains(&slot.id.as_str())).count();
    for (index, slot) in app.slots.iter().enumerate() {
        if index == own {
            list = list.child(astryx::section(kit, "Imported Memory Cards", None).pt(12.0).key("saves-imported"));
        }
        list = list.child(save_row(app, kit, slot));
    }
    let import = action(
        kit,
        "import-save",
        "Import Memory Card…",
        &icons::UPLOAD,
        (!app.busy).then_some(Message::Pick(Picker::Card)),
        ButtonVariant::Contrast,
    );
    page_frame(kit, "saves-page", "Saves", "", import).child(ui::scroll_area(kit, "saves-scroll", list))
}
