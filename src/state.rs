use crate::i18n::Language;
use crate::model::{
    App, BACKGROUNDS, INPUT_NAME_LIMIT, IconSize, InputMode, Inventory, Preferences,
    clean_input_name,
};
use crate::switcher::Destination;
use crate::text_rendering::TextRendering;
use crate::weather::{self, Unit};
use serde::Serialize;
use std::time::{Duration, Instant};

mod home;
pub use home::{HOME_NAME_GAP, HOME_NAME_HEIGHT, HomeRow, Quiet, cycle};

pub const HOME_SECTION: usize = 2;
pub const SYSTEM_SECTION: usize = 3;
pub const APPS_SECTION: usize = 4;
pub const INPUTS_SECTION: usize = 5;
pub const REMOTE_SECTION: usize = 7;
pub const CONTROL_CENTER_COLUMNS: usize = 4;
pub const CONTROL_CENTER_TILE_COLUMNS: usize = 2;
pub const CONTROL_CENTER_CELL: f32 = 76.;
pub const CONTROL_CENTER_GAP: f32 = 12.;
pub const SECTION_COUNT: usize = 7;
pub const SETTINGS_ORDER: [usize; SECTION_COUNT] = [
    0,
    HOME_SECTION,
    APPS_SECTION,
    INPUTS_SECTION,
    1,
    REMOTE_SECTION,
    SYSTEM_SECTION,
];
// Match the header's safe area. The detail column also fits three 360px cards
// with 20px gutters and a 16:9 widget preview. Mirror both columns for RTL.
pub const SETTINGS_MARGIN: f32 = 84.;
pub const SETTINGS_RIGHT: f32 = 1920. - SETTINGS_MARGIN;
pub const SETTINGS_WIDTH: f32 = 1120.;
pub const SETTINGS_X: f32 = SETTINGS_RIGHT - SETTINGS_WIDTH;
pub const SETTINGS_BOTTOM_PADDING: f32 = 64.;
pub const SETTINGS_LIST_BOTTOM_PADDING: f32 = 48.;
pub const REMOTE_SHORTCUT_ROW: usize = 20;
pub const SWITCHER_ROW: usize = 21;
pub const QUICK_ROW: usize = 22;
pub const ADVANCED_ROW: usize = 23;
/// General › App Switcher, separate from the Remote button binding.
pub const APP_SWITCHER_SETTING: usize = 24;
/// System row registering Luma as a TV input (luma-helper tv-input).
pub const TV_INPUT_ROW: usize = 18;
/// Settings › Home rows, in the order they are listed.
pub const APP_SORTING_SETTING: usize = 10;
pub const WEATHER_SETTING: usize = 30;
pub const FAVORITE_SIZE_SETTING: usize = 31;
pub const ROW_SIZE_SETTING: usize = 32;
pub const APP_NAMES_SETTING: usize = 33;
pub const QUIET_SETTING: usize = 34;
pub const DIM_SETTING: usize = 35;
pub const DIM_LEVEL_SETTING: usize = 36;
pub const HOME_ROWS: [Target; 12] = [
    Target::DateToggle,
    Target::DateFormat,
    Target::Setting(WEATHER_SETTING),
    Target::WeatherLocation,
    Target::WeatherTemperature,
    Target::Setting(FAVORITE_SIZE_SETTING),
    Target::Setting(ROW_SIZE_SETTING),
    Target::Setting(APP_NAMES_SETTING),
    Target::Setting(APP_SORTING_SETTING),
    Target::Setting(QUIET_SETTING),
    Target::Setting(DIM_SETTING),
    Target::Setting(DIM_LEVEL_SETTING),
];
/// Seconds without input; zero turns the step off.
pub const QUIET_CHOICES: [u16; 6] = [0, 15, 30, 60, 120, 300];
pub const DIM_CHOICES: [u16; 6] = [0, 30, 60, 120, 300, 600];
pub const DIM_LEVELS: [u8; 4] = [40, 55, 70, 85];
pub const APPS_COLUMNS: usize = 8;
pub const DRAWER_TILE: f32 = 156.;
pub const DRAWER_TOP: f32 = 188.;
pub const DRAWER_PADDING: f32 = 24.;
pub const DRAWER_NAME_TOP: f32 = 12.;
pub const DRAWER_NAME_HEIGHT: f32 = 28.;
/// Automatic inventory retries before the error shows: with the 6.5 s Luna timeout about 50 s.
pub const INVENTORY_RETRIES: u32 = 5;
pub const INVENTORY_RETRY_DELAY: Duration = Duration::from_secs(2);
pub const HOME_STRIP_LEFT: f32 = 84.;
// Six favourites in full inside the glass card, which keeps 24 px around them.
pub const HOME_STRIP_RIGHT: f32 = 1836.;
pub const HOME_TILE_WIDTH: f32 = 270.;
pub const HOME_TILE_HEIGHT: f32 = 154.4;
pub const BACKGROUND_FADE: f32 = 0.4;
pub const CYCLE_FADE: f32 = 1.6;

pub fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Whether LG lists Luma as a TV input. Read once when the System section first shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TvInput {
    #[default]
    Unknown,
    /// A status read or a change is running on the platform worker.
    Busy,
    Known(bool),
    /// The status read failed (e.g. no Homebrew root); selecting the row still tries to add it.
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Page {
    Home,
    Apps,
    Settings,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Target {
    MapperSearch,
    Nav(usize),
    InputsMenu,
    SettingsMenu,
    LumaSettings,
    TvSettings,
    App(String),
    /// An app in Home's second row.
    RowApp(String),
    Input(String),
    Sidebar(usize),
    Setting(usize),
    SwitcherStyle,
    SwitcherClock,
    DateToggle,
    DateFormat,
    ClockFormat,
    ClockTimeFormat,
    Background(usize),
    UploadWallpaper,
    WallpaperCycle,
    WallpaperGradient,
    UseBackground,
    DeleteBackground,
    InputMode(String),
    InputRename,
    InputIcon,
    InputNameReset,
    Choice(usize),
    CloseDialog,
    Retry,
    DismissNotice,
    Option(usize),
    OpenApp,
    MoveApp,
    ConfirmDelete,
    CancelDelete,
    Key(usize),
    WeatherConfigure,
    WeatherLocation,
    WeatherTemperature,
    Attributions,
    AttributionText,
    WeatherQuery,
    WeatherSearch,
    WeatherClear,
    WeatherResult(usize),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub const fn settings_row(y: f32, height: f32) -> Self {
        Self::new(SETTINGS_X, y, SETTINGS_WIDTH, height)
    }
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn center(self) -> (f32, f32) {
        (self.x + self.w / 2., self.y + self.h / 2.)
    }
    pub fn mirror(&mut self) {
        self.x = 1920. - self.x - self.w;
    }
    pub fn inset(self, n: f32) -> Self {
        Self::new(self.x + n, self.y + n, self.w - 2. * n, self.h - 2. * n)
    }
}

#[derive(Clone, Debug)]
pub struct Control {
    pub target: Target,
    pub rect: Rect,
    pub scrollable: bool,
}

#[derive(Clone, Debug)]
pub enum Overlay {
    MapperReset { index: usize },
    Inputs,
    Settings,
    Options { id: String, restore: Target },
    Delete { id: String, restore: Target },
    Keyboard,
    SystemKeyboard,
    HardwareKeyboard,
    WallpaperUpload,
    BackgroundOptions { id: String, restore: Target },
    BackgroundDelete { id: String, restore: Target },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub enum Subpage {
    WallpaperRotation,
    DateFormat,
    Clock,
    ClockFormat,
    TimeFormat,
    Input(String),
    InputIcons(String),
    WeatherLocation,
    Temperature,
    Language,
    AppSorting,
    AppSwitcher,
    SwitcherStyle,
    RemoteShortcut,
    SwitcherShortcut,
    QuickShortcut,
    AdvancedShortcut,
    TextRendering,
    Attributions,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum TextField {
    MapperSearch,
    Location,
    InputName,
}

impl TextField {
    pub fn target(self) -> Target {
        match self {
            TextField::Location => Target::WeatherQuery,
            TextField::InputName => Target::InputRename,
            TextField::MapperSearch => Target::MapperSearch,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, PartialEq)]
pub enum Effect {
    Save,
    /// Read the app inventory again, keeping decoded icons of unchanged apps.
    Refresh,
    /// Refresh apps: read the inventory and every app icon again.
    Reload,
    Launch(String),
    Uninstall(String),
    DeleteWallpaper(String),
    /// Uploads from before the subtle gradient get their variant in the background.
    PrepareSubtleWallpapers,
    Quit,
    Weather(weather::Command),
    ButtonMapper,
    Shortcut(String),
    /// Read (`None`) or change Luma's TV input registration.
    TvInput(Option<bool>),
}

pub const KEYS: [&str; 40] = [
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S",
    "T", "U", "V", "W", "X", "Y", "Z", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "Space",
    "Delete", "Clear", "Done",
];

pub struct State {
    pub page: Page,
    pub focus: Target,
    pub inventory: Inventory,
    pub preferences: Preferences,
    pub section: usize,
    pub subpage: Option<Subpage>,
    pub scroll: f32,
    pub home_scroll: f32,
    pub row_scroll: f32,
    pub row_open: bool,
    pub row_visibility: f32,
    pub quiet: Quiet,
    pub drawer_visibility: f32,
    drawer_updated: Instant,
    pub overlay: Option<Overlay>,
    pub moving: Option<String>,
    pub loading: bool,
    /// Set by Refresh apps: the next inventory also reloads every app icon.
    pub reload_artwork: bool,
    /// System action consumed by the SDL loop, with disk work delegated to artwork's worker.
    pub reset_icon_cache: bool,
    pub launching: bool,
    pub uninstalling: Option<String>,
    pub notice: Option<(String, Instant)>,
    pub error: Option<String>,
    /// Inventory loads that failed in a row while no apps were shown yet.
    pub inventory_failures: u32,
    pub dirty: bool,
    pub pointer: bool,
    /// The control under the pointer right now; unlike focus, cleared when it leaves.
    pub hover: Option<Target>,
    pub pressed: Option<Target>,
    pub previous_background: Option<(String, Instant)>,
    pub background_fade: f32,
    pub wallpapers: Vec<crate::wallpapers::Wallpaper>,
    pub deleting_wallpaper: Option<String>,
    pub wallpaper_upload: Option<Result<crate::wallpapers::Session, String>>,
    pub panel_started: Option<Instant>,
    pub weather: weather::Weather,
    pub keyboard_field: TextField,
    pub hardware_keyboard_connected: bool,
    pub text_editor: crate::text_input::Editor,
    pub input_name: String,
    /// Only a save submitted during this visit to the TV picker can dismiss it.
    saving_shortcut: bool,
    pub shortcut: String,
    pub switcher_shortcut: String,
    pub switcher_notice: Option<&'static str>,
    pub quick_shortcut: String,
    pub quick_notice: Option<&'static str>,
    pub advanced_shortcut: String,
    pub advanced_notice: Option<&'static str>,
    pub buttons: crate::button_mapper::Session,
    pub tv_input: TvInput,
    /// Runtime-only clock format read from the TV; never written to preferences.
    pub tv_hour_24: Option<bool>,
    /// True while waiting for an initial async TV clock fallback read (before timeout).
    pub tv_clock_pending: bool,
}

impl State {
    pub fn new(preferences: Preferences) -> Self {
        Self {
            page: Page::Home,
            focus: Target::Nav(0),
            inventory: Inventory::default(),
            preferences,
            section: 0,
            subpage: None,
            scroll: 0.,
            home_scroll: 0.,
            row_scroll: 0.,
            row_open: false,
            row_visibility: 0.,
            quiet: Quiet::default(),
            drawer_visibility: 0.,
            drawer_updated: Instant::now(),
            overlay: None,
            moving: None,
            loading: false,
            reload_artwork: false,
            reset_icon_cache: false,
            launching: false,
            uninstalling: None,
            notice: None,
            error: None,
            inventory_failures: 0,
            dirty: true,
            pointer: false,
            hover: None,
            pressed: None,
            previous_background: None,
            background_fade: BACKGROUND_FADE,
            wallpapers: vec![],
            deleting_wallpaper: None,
            wallpaper_upload: None,
            panel_started: None,
            weather: weather::Weather::default(),
            keyboard_field: TextField::Location,
            hardware_keyboard_connected: false,
            text_editor: crate::text_input::Editor::default(),
            input_name: String::new(),
            saving_shortcut: false,
            shortcut: "unknown".into(),
            switcher_shortcut: "off".into(),
            switcher_notice: None,
            quick_shortcut: "off".into(),
            quick_notice: None,
            advanced_shortcut: "off".into(),
            advanced_notice: None,
            buttons: Default::default(),
            tv_input: TvInput::Unknown,
            tv_hour_24: None,
            tv_clock_pending: false,
        }
    }

    /// Effective clock format: user's saved choice, else the TV's runtime setting/region,
    /// else 12-hour for English and 24-hour for the other interface languages.
    pub fn hour_24_clock(&self) -> bool {
        self.preferences.hour_24_clock(self.tv_hour_24)
    }

    /// Hide the header clock text only while the effective format would fall back to the
    /// interface language and an initial async TV clock read is still pending.
    pub fn hide_header_clock(&self) -> bool {
        self.tv_clock_pending
            && self.preferences.clock_hour_24.is_none()
            && self.tv_hour_24.is_none()
    }

    pub fn set_tv_clock_pending(&mut self, pending: bool) {
        if self.tv_clock_pending != pending {
            self.tv_clock_pending = pending;
            self.dirty = true;
        }
    }

    pub fn tv_clock_response(&mut self, hour_24: Option<bool>) {
        if let Some(hour_24) = hour_24
            && self.tv_hour_24 != Some(hour_24)
        {
            self.tv_hour_24 = Some(hour_24);
            if self.preferences.clock_hour_24.is_none() {
                self.dirty = true;
            }
        }
    }

    pub fn notify(&mut self, text: impl Into<String>) {
        self.notice = Some((text.into(), Instant::now()));
        self.dirty = true;
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        let goal = if self.page == Page::Apps { 1. } else { 0. };
        let dt = now
            .duration_since(self.drawer_updated)
            .as_secs_f32()
            .min(0.05);
        self.drawer_updated = now;
        if self.drawer_visibility != goal {
            self.drawer_visibility = if self.preferences.reduced_motion {
                goal
            } else {
                let step = dt / 0.3;
                if goal > self.drawer_visibility {
                    (self.drawer_visibility + step).min(goal)
                } else {
                    (self.drawer_visibility - step).max(goal)
                }
            };
            self.dirty = true;
        }
        let goal = if self.row_shown() { 1. } else { 0. };
        if self.row_visibility != goal {
            let step = if self.preferences.reduced_motion {
                1.
            } else {
                dt / 0.22
            };
            self.row_visibility = if goal > self.row_visibility {
                (self.row_visibility + step).min(goal)
            } else {
                (self.row_visibility - step).max(goal)
            };
            self.dirty = true;
        }
        self.tick_quiet(dt);
        if let Some(start) = self.panel_started {
            self.dirty = true;
            let duration = match self.overlay {
                Some(_) => Duration::from_millis(120),
                None => Duration::from_millis(150),
            };
            if self.preferences.reduced_motion || start.elapsed() >= duration {
                self.panel_started = None;
            }
        }
        if self
            .notice
            .as_ref()
            .is_some_and(|(_, start)| start.elapsed() < Duration::from_millis(120))
            && !self.preferences.reduced_motion
        {
            self.dirty = true;
        }
        if let Some((_, start)) = &self.previous_background {
            self.dirty = true;
            if self.preferences.reduced_motion
                || start.elapsed().as_secs_f32() >= self.background_fade
            {
                self.previous_background = None;
            }
        }
        if self
            .notice
            .as_ref()
            .is_some_and(|(_, start)| start.elapsed() > Duration::from_secs(5))
        {
            self.notice = None;
            self.dirty = true;
        }
    }

    pub fn page_index(&self) -> usize {
        match self.page {
            Page::Home => 0,
            Page::Apps => 1,
            Page::Settings => 2,
        }
    }

    pub fn animating(&self) -> bool {
        (self.drawer_visibility != if self.page == Page::Apps { 1. } else { 0. })
            || (self.row_visibility != if self.row_shown() { 1. } else { 0. })
            || self.quiet_animating()
            || self.previous_background.is_some()
            || self.panel_started.is_some()
            || (!self.preferences.reduced_motion
                && self
                    .notice
                    .as_ref()
                    .is_some_and(|(_, start)| start.elapsed() < Duration::from_millis(120)))
    }

    /// Home's lifecycle relaunch returns directly to Home, even from an overlay.
    pub fn return_home(&mut self) -> Vec<Effect> {
        // Commit keyboard drafts before open() clears their settings subpage.
        let pending = self.finish_text_input();
        self.wallpaper_upload = None;
        self.pointer = false;
        self.hover = None;
        self.pressed = None;
        self.open(0);
        // A system relaunch reveals Home directly, not the previous app's drawer
        // closing over it. Ordinary navigation keeps its open/close animation.
        self.drawer_visibility = 0.;
        self.wake_now();
        pending
    }

    pub fn open(&mut self, index: usize) {
        self.buttons.leave();
        self.weather.cancel_search();
        self.page = match index {
            1 => Page::Apps,
            2 => Page::Settings,
            _ => Page::Home,
        };
        self.focus = Target::Nav(self.page_index());
        self.scroll = 0.;
        if self.page == Page::Home {
            self.home_scroll = 0.;
            self.close_row();
        }
        self.overlay = None;
        self.moving = None;
        self.subpage = None;
        self.panel_started = None;
        if self.page == Page::Home {
            self.focus = self.first_content();
        } else if self.page == Page::Settings {
            self.section = 0;
            self.focus = Target::Sidebar(0);
        }
        self.drawer_updated = Instant::now();
        if self.preferences.reduced_motion {
            self.drawer_visibility = if self.page == Page::Apps { 1. } else { 0. };
        }
        self.dirty = true;
    }

    pub fn managing_apps(&self) -> bool {
        self.page == Page::Settings && self.section == APPS_SECTION && self.subpage.is_none()
    }

    pub fn can_move_app(&self) -> bool {
        self.managing_apps() || matches!(self.page, Page::Home | Page::Apps)
    }

    pub fn drawer_progress(&self) -> f32 {
        let t = self.drawer_visibility;
        t * t * (3. - 2. * t)
    }

    pub fn apps(&self) -> Vec<&App> {
        if self.page == Page::Home {
            return self.favorite_apps();
        }
        self.app_list(self.page == Page::Apps)
    }

    pub fn apps_viewport(&self) -> Rect {
        let top = DRAWER_TOP - 28.;
        Rect::new(0., top, 1920., 1080. - top)
    }

    /// Distance between two rows of the app list.
    pub fn drawer_pitch(&self) -> f32 {
        DRAWER_TILE
            + if self.preferences.show_app_names {
                DRAWER_NAME_TOP + DRAWER_NAME_HEIGHT + 36.
            } else {
                48.
            }
    }

    pub fn drawer_apps(&self) -> Vec<&App> {
        self.app_list(true)
    }

    /// Count successful app launches only, never inputs, system actions or preview cards.
    pub fn record_app_launch(&mut self, id: &str) -> Vec<Effect> {
        if !self.inventory.apps.iter().any(|app| app.id == id)
            || crate::scroll_preview::is_placeholder(id)
        {
            return vec![];
        }
        let count = self
            .preferences
            .app_launch_counts
            .entry(id.into())
            .or_default();
        *count = count.saturating_add(1);
        self.dirty = true;
        vec![Effect::Save]
    }

    fn app_list(&self, drawer: bool) -> Vec<&App> {
        let ids = self.preferences.favorites(&self.inventory.apps);
        let mut apps: Vec<_> = self
            .inventory
            .apps
            .iter()
            .filter(|app| self.managing_apps() || !self.preferences.hidden.contains(&app.id))
            .collect();
        apps.sort_by_cached_key(|app| {
            let rank = ids
                .iter()
                .position(|id| !drawer && id == &app.id)
                .unwrap_or(usize::MAX);
            (rank, self.preferences.app_sort_key(app))
        });
        apps
    }

    pub fn favorite_apps(&self) -> Vec<&App> {
        self.preferences
            .favorites(&self.inventory.apps)
            .iter()
            .filter(|id| !self.preferences.hidden.contains(id))
            .filter_map(|id| self.inventory.apps.iter().find(|app| &app.id == id))
            .collect()
    }

    pub fn content_viewport(&self) -> Rect {
        Rect::new(64., 108.8, 1792., 1080. - 108.8)
    }

    fn scroll_bottom(&self) -> f32 {
        let viewport = self.content_viewport();
        viewport.y + viewport.h
            - if self.page == Page::Settings {
                if self.subpage == Some(Subpage::Language)
                    || ((self.section == 1 || self.section == APPS_SECTION)
                        && self.subpage.is_none())
                {
                    SETTINGS_LIST_BOTTOM_PADDING
                } else {
                    SETTINGS_BOTTOM_PADDING
                }
            } else if self.page == Page::Apps {
                // Scroll card-only hit regions far enough to reveal their names too.
                DRAWER_PADDING
                    + if self.preferences.show_app_names {
                        DRAWER_NAME_TOP + DRAWER_NAME_HEIGHT
                    } else {
                        0.
                    }
            } else {
                12.
            }
    }

    pub fn app_settings_viewport(&self) -> Rect {
        Rect::new(SETTINGS_X - 20., 148.8, SETTINGS_WIDTH + 40., 1080. - 148.8)
    }

    pub fn backgrounds_viewport(&self) -> Rect {
        let content = self.content_viewport();
        Rect::new(
            SETTINGS_X - 20.,
            244.8,
            SETTINGS_WIDTH + 40.,
            content.y + content.h - 244.8,
        )
    }

    pub fn attributions_viewport(&self) -> Rect {
        Rect::settings_row(164.8, 1080. - 164.8 - SETTINGS_BOTTOM_PADDING)
    }

    fn scroll_attributions(&mut self, controls: &[Control], delta: f32) {
        let viewport = self.attributions_viewport();
        let height = controls
            .iter()
            .find(|control| control.target == Target::AttributionText)
            .map_or(viewport.h, |control| control.rect.h);
        self.scroll = (self.scroll + delta).clamp(0., (height - viewport.h).max(0.));
        self.dirty = true;
    }

    // Controls are already in screen coordinates; layout viewports are not.
    fn viewport_contains(&self, mut viewport: Rect, x: f32, y: f32) -> bool {
        if self.layout_rtl() {
            viewport.mirror();
        }
        viewport.contains(x, y)
    }

    pub fn hit_test(&self, controls: &[Control], x: f32, y: f32) -> Option<Target> {
        controls
            .iter()
            .rev()
            .find(|control| {
                // Moving presentations are not pointer targets until they reach their layout.
                if matches!(control.target, Target::App(_) | Target::RowApp(_))
                    && ((self.page == Page::Apps && self.drawer_visibility < 1.)
                        || (self.page == Page::Home
                            && (self.drawer_visibility > 0.
                                || self.row_visibility != if self.row_shown() { 1. } else { 0. })))
                {
                    return false;
                }
                let viewport = if control.target == Target::AttributionText {
                    self.attributions_viewport()
                } else if self.page == Page::Home && matches!(control.target, Target::App(_)) {
                    self.strip_viewport(HomeRow::Favorites)
                } else if matches!(control.target, Target::RowApp(_)) {
                    self.strip_viewport(HomeRow::More)
                } else if matches!(control.target, Target::Background(_)) {
                    self.backgrounds_viewport()
                } else if self.managing_apps() && matches!(control.target, Target::App(_)) {
                    self.app_settings_viewport()
                } else if self.page == Page::Apps {
                    self.apps_viewport()
                } else {
                    self.content_viewport()
                };
                control.rect.contains(x, y)
                    && (!control.scrollable || self.viewport_contains(viewport, x, y))
            })
            .map(|control| control.target.clone())
    }

    /// Returns whether wheel input moved favorites or changed pages, cancelling a card press.
    pub fn wheel_scroll(
        &mut self,
        controls: &[Control],
        position: Option<(f32, f32)>,
        x: f32,
        y: f32,
    ) -> bool {
        if self.overlay.is_some() || !x.is_finite() || !y.is_finite() || (x == 0. && y == 0.) {
            return false;
        }
        if self.page == Page::Settings
            && self.subpage == Some(Subpage::Attributions)
            && self.overlay.is_none()
        {
            if position
                .is_none_or(|(x, y)| self.viewport_contains(self.attributions_viewport(), x, y))
            {
                self.scroll_attributions(controls, -y * 90.);
                self.pointer = true;
            }
            return false;
        }
        let backgrounds =
            self.page == Page::Settings && self.section == 1 && self.subpage.is_none();
        if self.managing_apps()
            && position
                .is_some_and(|(x, y)| !self.viewport_contains(self.app_settings_viewport(), x, y))
        {
            return false;
        }
        if backgrounds
            && position
                .is_some_and(|(x, y)| !self.viewport_contains(self.backgrounds_viewport(), x, y))
        {
            return false;
        }
        let over = position.and_then(|(x, y)| {
            [HomeRow::Favorites, HomeRow::More]
                .into_iter()
                .find(|&row| {
                    (row == HomeRow::Favorites || self.row_shown())
                        && self.strip_viewport(row).contains(x, y)
                })
        });
        let sideways = self.page == Page::Home && x != 0.;
        if sideways {
            let row = over.unwrap_or(HomeRow::Favorites);
            let pitch = self.strip(row).pitch;
            self.scroll_home(row, x * pitch);
        } else if self.page == Page::Home {
            if y < 0. && !self.row_shown() && !self.row_apps().is_empty() {
                self.row_open = true;
                self.dirty = true;
                return true;
            }
            if y < 0. && !self.drawer_apps().is_empty() {
                self.open(1);
                self.focus = self.first_content();
                self.pointer = true;
                return true;
            }
            if y > 0. && self.row_open {
                self.close_row();
                self.focus = self.first_content();
                self.pointer = true;
                self.dirty = true;
                return true;
            }
            return false;
        } else if self.page == Page::Apps && self.scroll == 0. && y > 0. {
            self.leave_apps(position.map_or(960., |(x, _)| x));
            self.pointer = true;
            return true;
        } else {
            let bottom = self.scroll_bottom();
            let max = controls
                .iter()
                .filter(|c| {
                    c.scrollable && (!backgrounds || matches!(c.target, Target::Background(_)))
                })
                .map(|c| c.rect.y + c.rect.h + self.scroll - bottom)
                .fold(0., f32::max);
            self.scroll = (self.scroll - y * 90.).clamp(0., max.max(0.));
        }
        self.pointer = true;
        self.dirty = true;
        sideways
    }

    fn refresh_mapper_apps(&mut self) {
        if !self.buttons.has_pickers() {
            return;
        }
        let launch = self.mapper_apps(false);
        let rules = self.mapper_apps(true);
        let depth = self.buttons.model.as_ref().map(|m| m.panels.len());
        if self.buttons.refresh_apps(&launch, &rules) && self.editing_mapper() {
            if self.text_input_active() {
                if self.keyboard_field != TextField::MapperSearch
                    || (self.buttons.picking_app()
                        && depth == self.buttons.model.as_ref().map(|m| m.panels.len()))
                {
                    return;
                }
                // The picker owning the draft disappeared. Do not apply it to its parent.
                self.finish_text_input();
            }
            if self.buttons.picking_app() && !self.buttons.has_results() {
                self.focus = Target::MapperSearch;
            } else {
                self.button_focus();
            }
        }
    }

    /// Update installed apps without disturbing already known inputs or USB storage.
    pub fn set_apps(&mut self, apps: Vec<crate::model::App>) {
        self.inventory.apps = apps;
        self.refresh_mapper_apps();
        self.loading = false;
        self.error = None;
        self.inventory_failures = 0;
        self.dirty = true;
        self.reconcile_focus();
    }

    pub fn set_inventory(&mut self, next: Inventory, warning: Option<String>) {
        self.set_apps(next.apps);
        if let Some(warning) = warning {
            self.notify(warning);
        } else {
            self.set_inputs(next.inputs);
        }
    }

    /// Replace only input status; leave installed apps, artwork and saved preferences alone.
    pub fn set_inputs(&mut self, inputs: Vec<crate::model::Input>) {
        if self.inventory.inputs == inputs {
            return;
        }
        self.inventory.inputs = inputs;
        self.dirty = true;
        self.reconcile_focus();
        let missing = |id: &str| !self.inventory.inputs.iter().any(|input| input.id == id);
        if self.page == Page::Settings
            && (matches!(&self.subpage, Some(Subpage::Input(id) | Subpage::InputIcons(id)) if missing(id))
                || matches!(&self.focus, Target::InputMode(id) if missing(id)))
        {
            self.section = INPUTS_SECTION;
            self.subpage = None;
            self.scroll = 0.;
            self.focus = self
                .inventory
                .inputs
                .first()
                .map_or(Target::Sidebar(INPUTS_SECTION), |input| {
                    Target::InputMode(input.id.clone())
                });
        }
    }

    /// A failed inventory load. Right after a cold boot, or when the TV is short of memory, the
    /// Homebrew service that reads the inventory can take longer than one request allows. While
    /// no apps are shown yet, the screen keeps loading and the caller retries after the returned
    /// delay; the error and its Retry button only appear once those retries are used up.
    pub fn inventory_failed(&mut self, error: String) -> Option<Duration> {
        self.dirty = true;
        if self.inventory.apps.is_empty() && self.inventory_failures < INVENTORY_RETRIES {
            self.inventory_failures += 1;
            return Some(INVENTORY_RETRY_DELAY);
        }
        self.inventory_failures = 0;
        self.loading = false;
        self.error = Some(error);
        None
    }

    pub fn reconcile_focus(&mut self) {
        if self.page == Page::Home {
            self.scroll_home(HomeRow::Favorites, 0.);
            self.scroll_home(HomeRow::More, 0.);
        }
        if let Target::RowApp(id) = &self.focus
            && !self.in_home_row(id)
        {
            self.focus = self.first_content();
        }
        if let Target::App(id) = &self.focus
            && !self.apps().iter().any(|app| &app.id == id)
        {
            self.focus = self.first_content();
        }
        if let Target::Input(id) = &self.focus
            && !self
                .inventory
                .inputs
                .iter()
                .any(|input| &input.id == id && self.preferences.input_visible(input))
        {
            self.focus = self.first_input_target();
        }
        if matches!(self.overlay, Some(Overlay::Inputs))
            && self.focus == Target::InputsMenu
            && let Some(input) = self
                .inventory
                .inputs
                .iter()
                .find(|input| self.preferences.input_visible(input))
        {
            self.focus = Target::Input(input.id.clone());
        }
    }

    pub fn first_content(&self) -> Target {
        match self.page {
            Page::Home => self
                .apps()
                .first()
                .map(|app| Target::App(app.id.clone()))
                .or_else(|| {
                    self.row_apps()
                        .first()
                        .map(|app| Target::RowApp(app.id.clone()))
                })
                .unwrap_or(if self.error.is_some() {
                    Target::Retry
                } else if self.preferences.show_weather
                    && self.preferences.weather_location.is_none()
                {
                    Target::WeatherConfigure
                } else {
                    Target::SettingsMenu
                }),
            Page::Apps => self
                .apps()
                .first()
                .map(|app| Target::App(app.id.clone()))
                .unwrap_or(Target::SettingsMenu),
            Page::Settings => Target::Sidebar(0),
        }
    }

    /// The first button of the header: inputs when the TV has any, else the menu.
    pub fn first_input_target(&self) -> Target {
        if self
            .inventory
            .inputs
            .iter()
            .any(|input| self.preferences.input_visible(input))
        {
            Target::InputsMenu
        } else {
            Target::SettingsMenu
        }
    }

    pub fn focus(&mut self, target: Target, controls: &[Control]) {
        self.pointer = false;
        self.focus = target;
        self.reveal_focus(controls);
        if let Target::Sidebar(section) = self.focus {
            if self.subpage == Some(Subpage::WeatherLocation) {
                self.weather.cancel_search();
            }
            if section == REMOTE_SECTION {
                self.buttons.enter_remote();
            } else if self.section == REMOTE_SECTION {
                self.buttons.leave();
            }
            self.section = section;
            self.subpage = None;
        }
        self.dirty = true;
    }

    /// Remote focus is revealed after layout changes, including hide/reorder.
    /// Pointer paths deliberately do not call this method.
    pub fn reveal_focus(&mut self, controls: &[Control]) -> bool {
        let previous = self.scroll;
        let previous_home = (self.home_scroll, self.row_scroll);
        if self.page == Page::Home {
            self.reveal_home_focus();
        }
        if let Some(control) = controls.iter().find(|c| c.target == self.focus) {
            if matches!(
                self.focus,
                Target::Nav(_)
                    | Target::InputsMenu
                    | Target::Input(_)
                    | Target::SettingsMenu
                    | Target::LumaSettings
                    | Target::Sidebar(_)
            ) {
                self.scroll = 0.;
            } else if control.scrollable
                && !matches!(self.focus, Target::AttributionText)
                && self.page != Page::Home
            {
                let top = if self.managing_apps() {
                    self.app_settings_viewport().y + 16.
                } else if matches!(self.focus, Target::Background(_)) {
                    self.backgrounds_viewport().y + 8.
                } else if self.page == Page::Apps {
                    // Remote focus stays below the dock even though cards can draw behind it.
                    DRAWER_TOP - 8.
                } else {
                    120.8
                };
                if control.rect.y < top {
                    self.scroll = (self.scroll + control.rect.y - top).max(0.);
                }
                let bottom = self.scroll_bottom();
                if control.rect.y + control.rect.h > bottom {
                    self.scroll += control.rect.y + control.rect.h - bottom;
                }
            }
        }
        let moved = self.scroll != previous || (self.home_scroll, self.row_scroll) != previous_home;
        self.dirty |= moved;
        moved
    }

    /// Hover and pointer-down must not move the control before pointer-up.
    pub fn pointer_focus(&mut self, target: Target) {
        if self.remote_page()
            && matches!(target, Target::Setting(REMOTE_SHORTCUT_ROW..=ADVANCED_ROW))
            && !self.remote_shortcuts_focusable()
        {
            return;
        }
        if !self.pointer {
            self.dirty = true;
        }
        self.pointer = true;
        if self.focus == target {
            return;
        }
        if let Target::Sidebar(section) = target {
            if self.subpage == Some(Subpage::WeatherLocation) {
                self.weather.cancel_search();
            }
            if self.section != section || self.subpage.is_some() {
                self.scroll = 0.;
            }
            if self.section == REMOTE_SECTION
                && (section != REMOTE_SECTION || self.buttons.nested())
            {
                self.buttons.leave();
            } else if section == REMOTE_SECTION {
                self.buttons.enter_remote();
            }
            self.section = section;
            self.subpage = None;
        }
        self.focus = target;
        self.dirty = true;
    }

    pub fn background_count(&self) -> usize {
        self.background_ids().count()
    }

    pub fn cycle_wallpaper(&mut self, now: u64) -> bool {
        let ids: Vec<_> = self
            .background_ids()
            .filter(|id| self.deleting_wallpaper.as_deref() != Some(*id))
            .map(str::to_owned)
            .collect();
        let next = crate::wallpaper_cycle::next(&ids, &self.preferences.background);
        self.preferences.wallpaper_changed = now;
        let Some(id) = next else {
            return false;
        };
        if self.preferences.reduced_motion {
            self.previous_background = None;
        } else {
            self.previous_background = Some((self.preferences.background.clone(), Instant::now()));
            self.background_fade = CYCLE_FADE;
        }
        self.preferences.background = id;
        self.dirty = true;
        true
    }

    pub fn background_id(&self, index: usize) -> Option<&str> {
        self.background_ids().nth(index)
    }

    fn background_ids(&self) -> impl Iterator<Item = &str> {
        BACKGROUNDS
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| {
                *id == self.preferences.background
                    || !self
                        .preferences
                        .deleted_backgrounds
                        .iter()
                        .any(|deleted| deleted == id)
            })
            .chain(self.wallpapers.iter().map(|item| item.id.as_str()))
    }

    pub fn can_delete_background(&self, id: &str) -> bool {
        id != self.preferences.background && self.background_ids().any(|known| known == id)
    }

    fn background_target(&self, id: &str) -> Target {
        Target::Background(
            self.background_ids()
                .position(|known| known == id)
                .unwrap_or(0),
        )
    }

    pub fn wallpaper_deleted(&mut self, id: String, result: Result<(), String>) {
        if self.deleting_wallpaper.as_deref() != Some(&id) {
            return;
        }
        self.deleting_wallpaper = None;
        if let Err(error) = result {
            eprintln!("Luma background deletion: {error}");
            self.notify(self.preferences.language.t("deleteBackgroundError"));
            return;
        }
        self.finish_background_delete(&id);
    }

    pub fn remote_page(&self) -> bool {
        self.page == Page::Settings && self.section == REMOTE_SECTION && self.subpage.is_none()
    }

    pub fn editing_mapper(&self) -> bool {
        self.remote_page() && !matches!(self.focus, Target::Sidebar(_))
    }

    fn finish_background_delete(&mut self, id: &str) {
        let index = self
            .background_ids()
            .position(|known| known == id)
            .unwrap_or(0);
        let focused = match self.focus {
            Target::Background(index) => self.background_id(index).map(str::to_owned),
            _ => None,
        };
        self.wallpapers.retain(|item| item.id != id);
        if BACKGROUNDS.iter().any(|(known, _)| *known == id) {
            self.preferences.deleted_backgrounds.push(id.to_owned());
        }
        if matches!(&self.overlay, Some(Overlay::BackgroundOptions { id: current, .. } | Overlay::BackgroundDelete { id: current, .. }) if current == id)
        {
            self.overlay = None;
            self.panel_started = None;
            self.focus = Target::Background(index.min(self.background_count().saturating_sub(1)));
            self.pointer = false;
        } else if let Some(focused) = focused {
            self.focus = self.background_target(&focused);
        }
        self.pressed = None;
        self.notify(self.preferences.language.t("backgroundDeleted"));
    }

    pub fn set_wallpapers(&mut self, wallpapers: Vec<crate::wallpapers::Wallpaper>) {
        // A newly uploaded ID can sort before existing entries. Keep the focused
        // image, rather than moving the pointer's target to a different photograph.
        let focused_id = if let Target::Background(index) = self.focus {
            self.background_id(index).map(str::to_owned)
        } else {
            None
        };
        self.wallpapers = wallpapers;
        if let Some(
            Overlay::BackgroundOptions { id, restore } | Overlay::BackgroundDelete { id, restore },
        ) = &self.overlay
            && !self.background_ids().any(|known| known == id)
        {
            let index = if let Target::Background(index) = restore {
                *index
            } else {
                0
            };
            self.focus = Target::Background(index.min(self.background_count().saturating_sub(1)));
            self.overlay = None;
            self.panel_started = None;
            self.pressed = None;
            self.pointer = false;
        }
        if let Some(id) = focused_id {
            let index = (0..self.background_count())
                .find(|&i| self.background_id(i) == Some(id.as_str()))
                .unwrap_or(0);
            self.focus = Target::Background(index);
        }
        self.dirty = true;
    }

    // The shortcut rows stay visible until the mapper is ready to listen.
    // Keep focus on the mapper so it follows the captured button into its editor.
    fn remote_shortcuts_focusable(&self) -> bool {
        self.buttons.shortcut_visible() && self.buttons.model.as_ref().is_some_and(|m| !m.busy)
    }

    fn section_entry(&self) -> Target {
        match self.section {
            1 => Target::Background(
                (0..self.background_count())
                    .position(|index| {
                        self.background_id(index) == Some(self.preferences.background.as_str())
                    })
                    .unwrap_or(0),
            ),
            HOME_SECTION => Target::DateToggle,
            INPUTS_SECTION => self
                .inventory
                .inputs
                .first()
                .map_or(Target::Setting(3), |input| {
                    Target::InputMode(input.id.clone())
                }),
            APPS_SECTION => self
                .apps()
                .first()
                .map_or(Target::Sidebar(APPS_SECTION), |app| {
                    Target::App(app.id.clone())
                }),
            SYSTEM_SECTION => Target::Setting(7),
            REMOTE_SECTION if self.remote_shortcuts_focusable() => {
                Target::Setting(REMOTE_SHORTCUT_ROW)
            }
            REMOTE_SECTION => Target::Choice(
                self.buttons
                    .model
                    .as_ref()
                    .map_or(1, crate::button_mapper::first_row),
            ),
            _ => Target::Setting(1),
        }
    }

    pub fn control_center_targets(&self) -> Vec<Target> {
        vec![Target::TvSettings, Target::LumaSettings]
    }

    fn animate_panel(&mut self) {
        if !self.preferences.reduced_motion {
            self.panel_started = Some(Instant::now());
        }
    }

    fn close_subpage(&mut self) {
        if self.subpage == Some(Subpage::WeatherLocation) {
            self.weather.cancel_search();
        }
        self.panel_started = None;
        self.pointer = false;
        self.focus = match self.subpage.take() {
            Some(Subpage::DateFormat) => Target::DateFormat,
            Some(Subpage::Clock) => Target::Setting(1),
            Some(Subpage::ClockFormat) => {
                self.subpage = Some(Subpage::Clock);
                Target::ClockFormat
            }
            Some(Subpage::TimeFormat) => {
                self.subpage = Some(Subpage::Clock);
                Target::ClockTimeFormat
            }
            Some(Subpage::InputIcons(id)) => {
                self.subpage = Some(Subpage::Input(id));
                Target::InputIcon
            }
            Some(Subpage::Input(id)) => {
                self.section = INPUTS_SECTION;
                Target::InputMode(id)
            }
            Some(Subpage::WeatherLocation) => Target::WeatherLocation,
            Some(Subpage::Temperature) => Target::WeatherTemperature,
            Some(Subpage::Attributions) => Target::Attributions,
            Some(Subpage::RemoteShortcut) => Target::Setting(REMOTE_SHORTCUT_ROW),
            Some(Subpage::SwitcherShortcut) => Target::Setting(SWITCHER_ROW),
            Some(Subpage::QuickShortcut) => Target::Setting(QUICK_ROW),
            Some(Subpage::AdvancedShortcut) => Target::Setting(ADVANCED_ROW),
            Some(Subpage::Language) => Target::Setting(4),
            Some(Subpage::TextRendering) => Target::Setting(7),
            Some(Subpage::WallpaperRotation) => Target::WallpaperCycle,
            Some(Subpage::AppSorting) => Target::Setting(APP_SORTING_SETTING),
            Some(Subpage::AppSwitcher) => Target::Setting(APP_SWITCHER_SETTING),
            Some(Subpage::SwitcherStyle) => {
                self.subpage = Some(Subpage::AppSwitcher);
                Target::SwitcherStyle
            }
            None => Target::Sidebar(self.section),
        };
        self.scroll = 0.;
        self.dirty = true;
    }

    pub fn button_reply(
        &mut self,
        job: crate::button_mapper::Job,
        reply: magic_mapper_runtime::editor::Reply,
    ) {
        let paired = job.paired;
        let edit = match &job.request {
            magic_mapper_runtime::editor::Request::Configure(v) => Destination::edit(v),
            _ => None,
        };
        let session = &mut self.buttons;
        use magic_mapper_runtime::editor::Request as MapperRequest;
        let status = matches!(job.request, MapperRequest::Status);
        let mut edit_notice = None;
        for (destination, shortcut, notice) in [
            (
                Destination::Switcher,
                &mut self.switcher_shortcut,
                &mut self.switcher_notice,
            ),
            (
                Destination::Quick,
                &mut self.quick_shortcut,
                &mut self.quick_notice,
            ),
            (
                Destination::Advanced,
                &mut self.advanced_shortcut,
                &mut self.advanced_notice,
            ),
        ] {
            if let Ok(result) = &reply
                && result["status"]["config"].is_object()
            {
                *shortcut = destination.current(&result["status"]["config"]);
                if shortcut == "conflict" {
                    *notice = Some("shortcutConflict");
                } else if !status || !job.prefetch {
                    *notice = None;
                }
            }
            if edit == Some(destination) {
                *notice = match &reply {
                    Err(_) => Some("shortcutUnavailable"),
                    Ok(r) if r["switcherConflict"] == true || r["stale"] == true => {
                        Some("shortcutConflict")
                    }
                    _ => None,
                };
                edit_notice = *notice;
            }
        }
        let job_request_is_apps = matches!(job.request, MapperRequest::Apps);
        let reset = job.reset.is_some();
        let reset_applied = reset && reply.as_ref().is_ok_and(|r| r["stale"] != true);
        let lifecycle = reset_applied
            || (reply.is_ok()
                && (job.startup.is_some()
                    || matches!(
                        job.request,
                        MapperRequest::Stop | MapperRequest::Start | MapperRequest::Install
                    )));
        let refresh = lifecycle
            || reset
            || matches!(
                job.request,
                MapperRequest::Import(_) | MapperRequest::Configure(_)
            );
        let settings_change = matches!(job.request, MapperRequest::Settings(_));
        let shortcut = reply
            .as_ref()
            .ok()
            .and_then(|r| r["shortcut"].as_str())
            .filter(|&value| {
                value == "conflict"
                    || crate::button_mapper::SHORTCUT_OPTIONS
                        .iter()
                        .any(|&(key, _)| key == value)
            })
            .map(str::to_owned);
        // Leaving the originating menu cannot undo a completed reset. Invalidate
        // the other editor and shortcut even if this session has since closed.
        let current = session.complete(job, reply);
        if !paired && let Some(key) = edit_notice {
            self.notify(self.preferences.language.t(key));
        }
        if !current && !reset_applied {
            return;
        }
        if !paired && let Some(destination) = edit {
            let page = match destination {
                Destination::Switcher => Subpage::SwitcherShortcut,
                Destination::Quick => Subpage::QuickShortcut,
                Destination::Advanced => Subpage::AdvancedShortcut,
            };
            self.finish_shortcut_picker(page, edit_notice.is_none());
        }
        self.dirty = true;
        if paired && (refresh || settings_change) {
            self.buttons.discard_prefetch();
        }
        if self.shortcut != "busy" {
            if refresh {
                self.shortcut = "unknown".into();
            } else if status && !paired && self.buttons.shortcut_visible() {
                self.shortcut = shortcut.unwrap_or_else(|| "unknown".into());
            }
        }
        if !job_request_is_apps {
            self.refresh_mapper_apps();
        }
        if !paired
            && self.remote_page()
            && self.overlay.is_none()
            && matches!(self.focus, Target::Choice(_))
        {
            if (status || lifecycle) && !self.buttons.nested() {
                self.focus = self.section_entry();
            } else {
                self.button_focus();
            }
        }
    }

    fn reset_tv_mapper(&mut self) {
        if self.text_input_active() && self.keyboard_field == TextField::MapperSearch {
            self.finish_text_input();
        }
        if matches!(self.overlay, Some(Overlay::MapperReset { .. })) {
            self.back();
        }
        self.buttons.leave();
        if matches!(
            self.subpage,
            Some(
                Subpage::RemoteShortcut
                    | Subpage::SwitcherShortcut
                    | Subpage::QuickShortcut
                    | Subpage::AdvancedShortcut
            )
        ) {
            self.close_subpage();
        }
        if self.editing_mapper() {
            self.focus = self.section_entry();
        }
    }

    fn button_focus(&mut self) {
        if let Some(m) = &self.buttons.model {
            self.focus = Target::Choice(
                m.keyboard
                    .as_ref()
                    .map_or_else(|| m.selection(), |k| k.focus),
            );
        }
    }
    fn button_input(
        &mut self,
        action: impl FnOnce(&mut magic_mapper_runtime::editor::Model),
    ) -> Vec<Effect> {
        self.dirty = true;
        let Some(m) = &mut self.buttons.model else {
            return vec![];
        };
        if m.busy {
            return vec![];
        }
        if let Target::Choice(i) = self.focus {
            if let Some(k) = &mut m.keyboard {
                k.focus = i.min(k.keys().len() - 1);
            } else if crate::button_mapper::visible_rows(m).any(|index| index == i) {
                m.select(i);
            } else {
                return vec![];
            }
        }
        action(m);
        crate::button_mapper::adapt_panel(m, &mut self.buttons.feedback, None);
        if m.exit {
            m.exit = false;
            self.focus = Target::Sidebar(REMOTE_SECTION);
            return vec![];
        }
        let pending = m.next.is_some();
        self.buttons.trim_searches();
        self.button_focus();
        if pending {
            vec![Effect::ButtonMapper]
        } else {
            vec![]
        }
    }
    /// Whether the scene is mirrored (see view::Scene::mirror).
    pub fn layout_rtl(&self) -> bool {
        self.preferences.language.is_rtl()
    }

    pub fn direction(&mut self, direction: Direction, controls: &[Control]) -> Vec<Effect> {
        if self.hardware_editing() {
            use sdl2::keyboard::{Keycode, Mod};
            match direction {
                Direction::Left => {
                    self.edit_key(Keycode::Left, Mod::NOMOD);
                    return vec![];
                }
                Direction::Right => {
                    self.edit_key(Keycode::Right, Mod::NOMOD);
                    return vec![];
                }
                Direction::Up | Direction::Down => {
                    let mut pending = self.finish_text_input();
                    pending.extend(self.direction(direction, controls));
                    return pending;
                }
            }
        }
        // Navigation is defined on the left-to-right layout; a mirrored scene
        // swaps what Left and Right mean on screen. The Latin on-screen
        // keyboard keeps its left-to-right keys.
        let screen_direction = direction;
        let swap = self.layout_rtl() && !matches!(self.overlay, Some(Overlay::Keyboard));
        let direction = match direction {
            Direction::Left if swap => Direction::Right,
            Direction::Right if swap => Direction::Left,
            other => other,
        };
        self.pointer = false;
        self.dirty = true;
        if self.overlay.is_none()
            && self.page == Page::Settings
            && self.subpage == Some(Subpage::Attributions)
            && self.focus == Target::AttributionText
        {
            match direction {
                Direction::Up => self.scroll_attributions(controls, -180.),
                Direction::Down => self.scroll_attributions(controls, 180.),
                Direction::Left => self.close_subpage(),
                Direction::Right => {}
            }
            return vec![];
        }
        if matches!(self.overlay, Some(Overlay::Inputs | Overlay::Settings)) {
            let targets: Vec<_> = if matches!(self.overlay, Some(Overlay::Inputs)) {
                self.inventory
                    .inputs
                    .iter()
                    .filter(|input| self.preferences.input_visible(input))
                    .map(|input| Target::Input(input.id.clone()))
                    .collect()
            } else {
                self.control_center_targets()
            };
            if let Some(index) = targets.iter().position(|target| *target == self.focus) {
                let next = if matches!(self.overlay, Some(Overlay::Settings)) {
                    // Controls occupy the rightmost two columns, with partial rows aligned right.
                    let columns = CONTROL_CENTER_TILE_COLUMNS;
                    let row_start = index / columns * columns;
                    let row_items = (targets.len() - row_start).min(columns);
                    let column = columns - row_items + index % columns;
                    match direction {
                        Direction::Up if row_start >= columns => row_start - columns + column,
                        Direction::Down if row_start + columns < targets.len() => {
                            let next_start = row_start + columns;
                            let next_items = (targets.len() - next_start).min(columns);
                            next_start
                                + column
                                    .saturating_sub(columns - next_items)
                                    .min(next_items - 1)
                        }
                        Direction::Left if index > row_start => index - 1,
                        Direction::Right if index + 1 < row_start + row_items => index + 1,
                        _ => index,
                    }
                } else {
                    match direction {
                        Direction::Up => index.saturating_sub(1),
                        Direction::Down => (index + 1).min(targets.len() - 1),
                        _ => index,
                    }
                };
                self.focus = targets[next].clone();
            }
            return vec![];
        }
        if matches!(self.overlay, Some(Overlay::SystemKeyboard)) {
            // The TV keyboard owns its arrows until Done/Back dismisses it.
            return vec![];
        }
        if matches!(self.overlay, Some(Overlay::WallpaperUpload)) {
            return vec![];
        }
        if let Some(id) = self.moving.clone() {
            if self.move_app(&id, direction) {
                return vec![Effect::Save];
            }
            return vec![];
        }
        if self.overlay.is_none() {
            if matches!(
                self.focus,
                Target::Input(_) | Target::InputsMenu | Target::SettingsMenu
            ) {
                let mut targets = vec![];
                if self.first_input_target() == Target::InputsMenu {
                    targets.push(Target::InputsMenu);
                }
                targets.push(Target::SettingsMenu);
                let index = targets
                    .iter()
                    .position(|target| *target == self.focus)
                    .unwrap_or(0);
                match direction {
                    Direction::Left => {
                        self.focus(targets[index.saturating_sub(1)].clone(), controls)
                    }
                    Direction::Right => self.focus(
                        targets[(index + 1).min(targets.len() - 1)].clone(),
                        controls,
                    ),
                    Direction::Down if matches!(self.subpage, Some(Subpage::AppSwitcher)) => {
                        if let Some(first) = controls.iter().find(|row| row.scrollable) {
                            self.focus(first.target.clone(), controls);
                        }
                    }
                    Direction::Down
                        if self.page == Page::Home && self.first_content() == self.focus =>
                    {
                        self.open_apps()
                    }
                    Direction::Down => self.focus(
                        if self.page == Page::Home
                            && self.preferences.show_weather
                            && self.preferences.weather_location.is_none()
                        {
                            Target::WeatherConfigure
                        } else {
                            self.first_content()
                        },
                        controls,
                    ),
                    Direction::Up => {}
                }
                return vec![];
            }
            if self.managing_apps()
                && let Target::App(id) = &self.focus
            {
                let apps = self.apps();
                if let Some(index) = apps.iter().position(|app| &app.id == id) {
                    let target = match direction {
                        Direction::Left if index % 3 == 0 => Target::Sidebar(APPS_SECTION),
                        Direction::Left => Target::App(apps[index - 1].id.clone()),
                        Direction::Up if index < 3 => Target::SettingsMenu,
                        Direction::Up => Target::App(apps[index - 3].id.clone()),
                        Direction::Down if (index / 3 + 1) * 3 < apps.len() => {
                            Target::App(apps[(index + 3).min(apps.len() - 1)].id.clone())
                        }
                        Direction::Right => {
                            Target::App(apps[(index + 1).min(apps.len() - 1)].id.clone())
                        }
                        _ => return vec![],
                    };
                    self.focus(target, controls);
                    return vec![];
                }
            }
            if self.page == Page::Home && self.focus == Target::WeatherConfigure {
                match direction {
                    Direction::Down => match self.first_content() {
                        target @ (Target::App(_) | Target::RowApp(_)) => {
                            self.focus(target, controls)
                        }
                        _ => self.open_apps(),
                    },
                    Direction::Up => self.focus(self.first_input_target(), controls),
                    _ => {}
                }
                return vec![];
            }
            if self.page == Page::Home && self.navigate_home(direction, controls) {
                return vec![];
            }
            let setting_rows: Option<&[Target]> = match self.subpage {
                None if self.page == Page::Settings && self.section == HOME_SECTION => {
                    Some(&HOME_ROWS)
                }
                Some(Subpage::Clock) => Some(&[Target::ClockFormat, Target::ClockTimeFormat]),
                Some(Subpage::AppSwitcher) => Some(&[Target::SwitcherStyle, Target::SwitcherClock]),
                _ => None,
            };
            if let Some(rows) = setting_rows
                && let Some(index) = rows.iter().position(|target| *target == self.focus)
            {
                match direction {
                    Direction::Left => self.close_subpage(),
                    Direction::Up => self.focus(
                        if index == 0 {
                            Target::SettingsMenu
                        } else {
                            rows[index - 1].clone()
                        },
                        controls,
                    ),
                    Direction::Down if index + 1 < rows.len() => {
                        self.focus(rows[index + 1].clone(), controls)
                    }
                    Direction::Right
                        if matches!(
                            self.focus,
                            Target::ClockFormat
                                | Target::SwitcherStyle
                                | Target::ClockTimeFormat
                                | Target::DateFormat
                                | Target::WeatherLocation
                                | Target::WeatherTemperature
                                | Target::Setting(
                                    APP_SORTING_SETTING
                                        | FAVORITE_SIZE_SETTING
                                        | ROW_SIZE_SETTING
                                        | QUIET_SETTING
                                        | DIM_SETTING
                                        | DIM_LEVEL_SETTING
                                )
                        ) =>
                    {
                        return self.activate();
                    }
                    _ => {}
                }
                return vec![];
            }
            if self.editing_mapper() {
                if self.buttons.picking_app() {
                    if self.focus == Target::MapperSearch {
                        match direction {
                            Direction::Left => return self.back(),
                            Direction::Right => return self.activate(),
                            Direction::Down if self.buttons.has_results() => self.button_focus(),
                            _ => {}
                        }
                        return vec![];
                    }
                    if self.focus == Target::Choice(0) && matches!(direction, Direction::Up) {
                        self.focus = Target::MapperSearch;
                        return vec![];
                    }
                }
                if self.buttons.shortcut_visible()
                    && let Some(m) = &self.buttons.model
                {
                    let first = Target::Choice(crate::button_mapper::first_row(m));
                    if let Target::Setting(row @ REMOTE_SHORTCUT_ROW..=ADVANCED_ROW) = self.focus {
                        match direction {
                            Direction::Left => return self.back(),
                            Direction::Right => return self.activate(),
                            Direction::Up if row > REMOTE_SHORTCUT_ROW => {
                                self.focus = Target::Setting(row - 1);
                                self.dirty = true;
                            }
                            Direction::Down if row < ADVANCED_ROW => {
                                self.focus = Target::Setting(row + 1);
                                self.dirty = true;
                            }
                            Direction::Down if !m.busy => {
                                self.focus = first;
                                self.dirty = true;
                            }
                            _ => {}
                        }
                        return vec![];
                    }
                    if self.focus == first
                        && matches!(direction, Direction::Up)
                        && self.remote_shortcuts_focusable()
                    {
                        self.focus = Target::Setting(ADVANCED_ROW);
                        self.dirty = true;
                        return vec![];
                    }
                }
                if matches!(self.focus, Target::Choice(_)) {
                    return self.button_input(|m| crate::button_mapper::navigate(m, direction));
                }
            }
            if let Target::Choice(index) = self.focus {
                let count = match self.subpage {
                    Some(Subpage::WallpaperRotation) => {
                        crate::wallpaper_cycle::Interval::choices().count()
                    }
                    Some(Subpage::ClockFormat) => crate::model::CLOCK_FORMATS.len(),
                    Some(
                        Subpage::TimeFormat
                        | Subpage::Temperature
                        | Subpage::TextRendering
                        | Subpage::AppSorting,
                    ) => 2,
                    Some(Subpage::SwitcherStyle) => crate::model::SwitcherStyle::ALL.len(),
                    Some(Subpage::InputIcons(_)) => crate::model::INPUT_ICONS.len() + 1,
                    Some(Subpage::RemoteShortcut) => crate::button_mapper::SHORTCUT_OPTIONS.len(),
                    Some(
                        Subpage::SwitcherShortcut
                        | Subpage::QuickShortcut
                        | Subpage::AdvancedShortcut,
                    ) => crate::button_mapper::switcher_options(self.preferences.language).len(),
                    Some(Subpage::Language) => Language::ALL.len(),
                    Some(Subpage::DateFormat) => crate::model::DateFormat::ALL.len(),
                    _ => 3,
                };
                match direction {
                    Direction::Left => self.close_subpage(),
                    Direction::Up => self.focus(
                        if index == 0 {
                            Target::SettingsMenu
                        } else {
                            Target::Choice(index - 1)
                        },
                        controls,
                    ),
                    Direction::Down
                        if index + 1 == count
                            && matches!(self.subpage, Some(Subpage::Input(_))) =>
                    {
                        self.focus(Target::InputRename, controls)
                    }
                    Direction::Down => self.focus(Target::Choice((index + 1) % count), controls),
                    Direction::Right => {}
                }
                return vec![];
            }
            if matches!(
                self.focus,
                Target::InputRename | Target::InputNameReset | Target::InputIcon
            ) {
                let mut rows = vec![Target::InputRename];
                if controls.iter().any(|c| c.target == Target::InputNameReset) {
                    rows.push(Target::InputNameReset);
                }
                rows.push(Target::InputIcon);
                let index = rows
                    .iter()
                    .position(|target| *target == self.focus)
                    .unwrap();
                match direction {
                    Direction::Left => self.close_subpage(),
                    Direction::Up => self.focus(
                        if index == 0 {
                            Target::Choice(2)
                        } else {
                            rows[index - 1].clone()
                        },
                        controls,
                    ),
                    Direction::Down if index + 1 < rows.len() => {
                        self.focus(rows[index + 1].clone(), controls)
                    }
                    Direction::Right if self.focus == Target::InputIcon => return self.activate(),
                    _ => {}
                }
                return vec![];
            }
            if let Target::Sidebar(index) = self.focus {
                let position = SETTINGS_ORDER
                    .iter()
                    .position(|section| *section == index)
                    .unwrap_or(0);
                match direction {
                    Direction::Right => {
                        let entry = if self.section == 1 {
                            Target::UploadWallpaper
                        } else {
                            self.section_entry()
                        };
                        self.focus(entry, controls);
                    }
                    Direction::Up => self.focus(
                        if position == 0 {
                            Target::SettingsMenu
                        } else {
                            Target::Sidebar(SETTINGS_ORDER[position - 1])
                        },
                        controls,
                    ),
                    Direction::Down => self.focus(
                        Target::Sidebar(SETTINGS_ORDER[(position + 1) % SECTION_COUNT]),
                        controls,
                    ),
                    Direction::Left => {}
                }
                return vec![];
            }
            if (matches!(
                self.focus,
                Target::InputMode(_) | Target::WeatherLocation | Target::WeatherTemperature
            ) || (self.focus == Target::Setting(3)
                && self.section == INPUTS_SECTION
                && self.subpage.is_none()))
                && matches!(direction, Direction::Left)
            {
                self.close_subpage();
                return vec![];
            }
            if matches!(
                self.focus,
                Target::Setting(0 | 1 | 4 | 7 | APP_SWITCHER_SETTING | REMOTE_SHORTCUT_ROW)
                    | Target::InputMode(_)
                    | Target::WeatherLocation
                    | Target::WeatherTemperature
                    | Target::Attributions
            ) && matches!(direction, Direction::Right)
            {
                return self.activate();
            }
            if matches!(self.focus, Target::Setting(_)) && matches!(direction, Direction::Right) {
                return vec![];
            }
            if let Target::InputMode(id) = &self.focus
                && matches!(direction, Direction::Up)
                && self
                    .inventory
                    .inputs
                    .first()
                    .is_some_and(|input| &input.id == id)
            {
                self.focus(Target::SettingsMenu, controls);
                return vec![];
            }
            if self.focus == Target::Setting(1) && matches!(direction, Direction::Up) {
                self.focus(Target::SettingsMenu, controls);
                return vec![];
            }
            if matches!(
                self.focus,
                Target::WeatherQuery | Target::WeatherSearch | Target::WeatherClear
            ) {
                match direction {
                    Direction::Left => {
                        self.close_subpage();
                        return vec![];
                    }
                    Direction::Up => {
                        self.focus(
                            if self.preferences.weather_location.is_some()
                                && self.focus != Target::WeatherClear
                            {
                                Target::WeatherClear
                            } else {
                                Target::SettingsMenu
                            },
                            controls,
                        );
                        return vec![];
                    }
                    Direction::Down => {
                        let target = if self.focus == Target::WeatherClear {
                            Some(Target::WeatherQuery)
                        } else if !self.weather.results.is_empty() {
                            Some(Target::WeatherResult(0))
                        } else if self.focus == Target::WeatherQuery {
                            Some(Target::WeatherSearch)
                        } else {
                            None
                        };
                        if let Some(target) = target {
                            self.focus(target, controls);
                        }
                        return vec![];
                    }
                    _ => {}
                }
            }
            if let Target::WeatherResult(index) = self.focus {
                match direction {
                    Direction::Left => self.close_subpage(),
                    Direction::Up => self.focus(
                        if index == 0 {
                            Target::WeatherQuery
                        } else {
                            Target::WeatherResult(index - 1)
                        },
                        controls,
                    ),
                    Direction::Down if index + 1 < self.weather.results.len() => {
                        self.focus(Target::WeatherResult(index + 1), controls)
                    }
                    _ => {}
                }
                return vec![];
            }
            if self.page == Page::Apps
                && let Target::App(id) = &self.focus
            {
                let apps = self.apps();
                if let Some(index) = apps.iter().position(|app| &app.id == id) {
                    // A preceding row may be above the visible scroll region.
                    // Its grid index still defines the route; reveal_focus then
                    // scrolls it into view, without letting the fixed nav steal Up.
                    let next = match direction {
                        Direction::Left => Some(Target::App(
                            apps[(index + apps.len() - 1) % apps.len()].id.clone(),
                        )),
                        Direction::Right => {
                            Some(Target::App(apps[(index + 1) % apps.len()].id.clone()))
                        }
                        Direction::Up if index < APPS_COLUMNS => {
                            // Reaching the top returns to Home's rows at once, close to the
                            // same column instead of requiring another Up.
                            let x = controls
                                .iter()
                                .find(|control| control.target == self.focus)
                                .map_or(960., |control| control.rect.center().0);
                            self.leave_apps(x);
                            return vec![];
                        }
                        Direction::Up => Some(Target::App(apps[index - APPS_COLUMNS].id.clone())),
                        Direction::Down
                            if (index / APPS_COLUMNS + 1) * APPS_COLUMNS < apps.len() =>
                        {
                            Some(Target::App(
                                apps[(index + APPS_COLUMNS).min(apps.len() - 1)].id.clone(),
                            ))
                        }
                        _ => None,
                    };
                    if let Some(next) = next {
                        self.focus(next, controls);
                    }
                    return vec![];
                }
            }
            if let Target::Background(index) = self.focus {
                match direction {
                    Direction::Right if index + 1 < self.background_count() => {
                        self.focus(Target::Background(index + 1), controls);
                        return vec![];
                    }
                    Direction::Right => return vec![],
                    Direction::Left if index % 3 != 0 => {
                        self.focus(Target::Background(index - 1), controls);
                        return vec![];
                    }
                    Direction::Up => {
                        self.focus(
                            if index == 2 {
                                Target::WallpaperCycle
                            } else if index == 1 {
                                Target::WallpaperGradient
                            } else if index < 3 {
                                Target::UploadWallpaper
                            } else {
                                Target::Background(index - 3)
                            },
                            controls,
                        );
                        return vec![];
                    }
                    Direction::Down => {
                        if (index / 3 + 1) * 3 < self.background_count() {
                            self.focus(
                                Target::Background((index + 3).min(self.background_count() - 1)),
                                controls,
                            );
                        }
                        return vec![];
                    }
                    _ => {}
                }
            }
            if self.focus == Target::UploadWallpaper {
                match direction {
                    Direction::Down => self.focus(Target::Background(0), controls),
                    Direction::Up => self.focus(Target::SettingsMenu, controls),
                    Direction::Left => self.focus(Target::Sidebar(1), controls),
                    Direction::Right => self.focus(Target::WallpaperGradient, controls),
                }
                return vec![];
            }
            if self.focus == Target::WallpaperGradient {
                match direction {
                    Direction::Right => self.focus(Target::WallpaperCycle, controls),
                    Direction::Left => self.focus(Target::UploadWallpaper, controls),
                    Direction::Up => self.focus(Target::SettingsMenu, controls),
                    Direction::Down => self.focus(
                        Target::Background(1.min(self.background_count().saturating_sub(1))),
                        controls,
                    ),
                }
                return vec![];
            }
            if self.focus == Target::WallpaperCycle {
                match direction {
                    Direction::Right => {}
                    Direction::Left => self.focus(Target::WallpaperGradient, controls),
                    Direction::Up => self.focus(Target::SettingsMenu, controls),
                    Direction::Down => self.focus(
                        Target::Background(2.min(self.background_count().saturating_sub(1))),
                        controls,
                    ),
                }
                return vec![];
            }
            if matches!(self.focus, Target::Nav(_)) && matches!(direction, Direction::Down) {
                if self.page == Page::Settings {
                    self.subpage = None;
                    self.section = 0;
                }
                self.focus(self.first_content(), controls);
                return vec![];
            }
            if self.page == Page::Settings
                && matches!(direction, Direction::Left)
                && !matches!(
                    self.focus,
                    Target::Nav(_) | Target::Sidebar(_) | Target::TvSettings
                )
            {
                if let Target::Background(index) = self.focus {
                    if index % 3 != 0 { /* left follows gallery order */
                    } else {
                        self.focus(Target::Sidebar(self.section), controls);
                        return vec![];
                    }
                } else {
                    self.focus(Target::Sidebar(self.section), controls);
                    return vec![];
                }
            }
        }
        let Some(current) = controls.iter().find(|c| c.target == self.focus) else {
            self.focus(self.first_content(), controls);
            return vec![];
        };
        let (x, y) = current.rect.center();
        let next = controls
            .iter()
            .filter(|candidate| candidate.target != self.focus)
            .filter(|candidate| {
                self.page != Page::Home
                    || !matches!(candidate.target, Target::App(_))
                    || (candidate.rect.x >= HOME_STRIP_LEFT - 0.1
                        && candidate.rect.x + candidate.rect.w <= HOME_STRIP_RIGHT + 0.1)
            })
            .filter_map(|candidate| {
                // Header controls never steal an Up route from the active tab.
                if self.overlay.is_none()
                    && matches!(direction, Direction::Up)
                    && candidate.rect.y < 150.
                    && candidate.target != Target::Nav(self.page_index())
                {
                    return None;
                }
                let (cx, cy) = candidate.rect.center();
                // The controls already have their final screen coordinates.
                let (primary, cross, overlap) = match screen_direction {
                    Direction::Up => (
                        y - cy,
                        (x - cx).abs(),
                        (current.rect.w + candidate.rect.w) / 2.,
                    ),
                    Direction::Down => (
                        cy - y,
                        (x - cx).abs(),
                        (current.rect.w + candidate.rect.w) / 2.,
                    ),
                    Direction::Left => (
                        x - cx,
                        (y - cy).abs(),
                        (current.rect.h + candidate.rect.h) / 2.,
                    ),
                    Direction::Right => (
                        cx - x,
                        (y - cy).abs(),
                        (current.rect.h + candidate.rect.h) / 2.,
                    ),
                };
                (primary > 1.).then_some((
                    candidate.target.clone(),
                    primary + cross * 2. + if cross >= overlap { 10000. } else { 0. },
                ))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(target, _)| target);
        if let Some(next) = next {
            self.focus(next, controls);
        }
        vec![]
    }

    pub fn context_click(&mut self) -> Vec<Effect> {
        if self.overlay.is_none()
            && matches!(
                self.focus,
                Target::Setting(REMOTE_SHORTCUT_ROW..=ADVANCED_ROW)
            )
        {
            return self.activate();
        }
        self.options();
        vec![]
    }

    pub fn options(&mut self) {
        if self.overlay.is_some() || self.moving.is_some() {
            return;
        }
        if let Target::Background(index) = self.focus {
            if let Some(id) = self.background_id(index).map(str::to_owned) {
                self.overlay = Some(Overlay::BackgroundOptions {
                    id,
                    restore: self.focus.clone(),
                });
                self.focus = Target::UseBackground;
                self.animate_panel();
                self.dirty = true;
            }
        } else if let Target::App(id) | Target::RowApp(id) = &self.focus {
            self.overlay = Some(Overlay::Options {
                id: id.clone(),
                restore: self.focus.clone(),
            });
            self.focus = Target::OpenApp;
            self.animate_panel();
            self.dirty = true;
        }
    }

    pub fn button_mapper_due(&mut self) -> Option<Effect> {
        if self.page != Page::Settings
            || self.subpage.is_some()
            || !self.buttons.prepare(self.section == REMOTE_SECTION)
        {
            return None;
        }
        self.dirty = true;
        Some(Effect::ButtonMapper)
    }

    pub fn mapper_apps(&self, rule: bool) -> serde_json::Value {
        let mut apps: Vec<_> = self
            .inventory
            .apps
            .iter()
            .filter(|app| {
                !self.preferences.hidden.contains(&app.id)
                    && !crate::scroll_preview::is_placeholder(&app.id)
                    && !app.id.starts_with("luma.usb.")
            })
            .map(|app| (app.id.as_str(), app.title.as_str()))
            .collect();
        if !rule {
            apps.push((crate::platform::APP_ID, "Luma Minimal"));
        }
        apps.sort_by_cached_key(|(_, name)| name.to_lowercase());
        // Search the same duplicate labels the companion displays. Keep the
        // original titles in the editor for saved launch actions.
        let mut labels = crate::button_mapper::picker_labels(&self.inventory);
        let mut duplicates = serde_json::Map::new();
        let mut rows = Vec::with_capacity(apps.len());
        for (id, title) in apps {
            if let Some(Some(label)) = labels.remove(id) {
                duplicates.insert(id.to_owned(), label.into());
            }
            rows.push(serde_json::json!({"id":id,"title":title}));
        }
        serde_json::json!({"apps":rows, "labels":duplicates})
    }

    fn open_shortcut_picker(&mut self, page: Subpage, selected: Option<usize>) {
        self.saving_shortcut = false;
        self.subpage = Some(page);
        self.focus = Target::Choice(selected.unwrap_or(0));
        self.scroll = 0.;
        self.animate_panel();
    }

    fn finish_shortcut_picker(&mut self, page: Subpage, saved: bool) {
        if self.subpage == Some(page)
            && std::mem::take(&mut self.saving_shortcut)
            && saved
            && self.overlay.is_none()
            && matches!(self.focus, Target::Choice(_))
        {
            self.close_subpage();
        }
    }

    fn request_switcher(
        &mut self,
        destination: Destination,
        value: &str,
        paired: bool,
    ) -> Vec<Effect> {
        let session = &mut self.buttons;
        if !session.shortcut_visible() || !luma_tv_helper::shortcut_setting::switcher::valid(value)
        {
            return vec![];
        }
        let Some(model) = session.model.as_mut().filter(|m| !m.busy) else {
            return vec![];
        };
        model.busy = true;
        let (previous, notice) = match destination {
            Destination::Switcher => (&self.switcher_shortcut, &mut self.switcher_notice),
            Destination::Quick => (&self.quick_shortcut, &mut self.quick_notice),
            Destination::Advanced => (&self.advanced_shortcut, &mut self.advanced_notice),
        };
        model.next = Some(magic_mapper_runtime::editor::Request::Configure(
            serde_json::json!({(destination.field()):value,"previous":previous}),
        ));
        *notice = Some("pleaseWait");
        if !paired {
            self.saving_shortcut = true;
        }
        self.dirty = true;
        vec![Effect::ButtonMapper]
    }

    fn request_shortcut(&mut self, button: &str) -> Vec<Effect> {
        if self.shortcut == "busy"
            || (button != "status"
                && !crate::button_mapper::SHORTCUT_OPTIONS
                    .iter()
                    .any(|&(key, _)| key == button))
        {
            return vec![];
        }
        self.shortcut = "busy".into();
        self.dirty = true;
        vec![Effect::Shortcut(button.to_owned())]
    }

    pub fn shortcut_response(&mut self, result: Result<String, String>) {
        self.buttons.discard_prefetch();
        self.shortcut = result.unwrap_or_else(|_| "unavailable".into());
        if matches!(self.shortcut.as_str(), "blocked" | "inactive") {
            self.reset_tv_mapper();
        }
        self.dirty = true;
        let notice = match self.shortcut.as_str() {
            "inactive" => Some("shortcutInactive"),
            "blocked" => Some("shortcutBlocked"),
            "conflict" => Some("shortcutConflict"),
            "unavailable" => Some("shortcutUnavailable"),
            _ => None,
        };
        if let Some(key) = notice
            && self.subpage == Some(Subpage::RemoteShortcut)
        {
            self.notify(self.preferences.language.t(key));
        }
        self.finish_shortcut_picker(Subpage::RemoteShortcut, notice.is_none());
    }

    pub fn shortcut_due(&mut self) -> Option<Effect> {
        if self.page == Page::Settings
            && self.section == REMOTE_SECTION
            && self.buttons.shortcut_visible()
            && self.shortcut == "unknown"
        {
            return self.request_shortcut("status").pop();
        }
        None
    }

    /// The first time the System section shows, read whether LG lists Luma as an input.
    pub fn tv_input_due(&mut self) -> Option<Effect> {
        if self.page != Page::Settings
            || self.section != SYSTEM_SECTION
            || self.tv_input != TvInput::Unknown
        {
            return None;
        }
        self.tv_input = TvInput::Busy;
        self.dirty = true;
        Some(Effect::TvInput(None))
    }

    /// Adds or removes Luma from LG's input list, as the System row and the web page do.
    fn toggle_tv_input(&mut self) -> Vec<Effect> {
        let enable = match self.tv_input {
            TvInput::Busy => return vec![],
            TvInput::Known(registered) => !registered,
            TvInput::Unknown | TvInput::Unavailable => true,
        };
        self.tv_input = TvInput::Busy;
        self.dirty = true;
        vec![Effect::TvInput(Some(enable))]
    }

    pub fn tv_input_response(
        &mut self,
        request: Option<bool>,
        result: Result<bool, String>,
    ) -> Vec<Effect> {
        self.dirty = true;
        match result {
            Ok(registered) => {
                self.tv_input = TvInput::Known(registered);
                vec![]
            }
            Err(error) => {
                eprintln!("Luma TV input: {error}");
                self.tv_input = TvInput::Unavailable;
                if request.is_none() {
                    return vec![];
                }
                self.notify(self.preferences.language.t("tvInputError"));
                // The helper rolls back a failed add; read what the TV actually lists now.
                self.tv_input = TvInput::Busy;
                vec![Effect::TvInput(None)]
            }
        }
    }

    pub fn uninstall_response(&mut self, id: String, result: Result<(), String>) -> Vec<Effect> {
        if self.uninstalling.as_ref() != Some(&id) {
            return vec![];
        }
        self.uninstalling = None;
        self.dirty = true;
        if let Err(error) = result {
            eprintln!("Luma uninstall: {error}");
            self.notify(self.preferences.language.t("deleteAppError"));
            if matches!(&self.overlay, Some(Overlay::Delete { id: current, .. } | Overlay::Options { id: current, .. }) if current == &id)
            {
                if let Some(Overlay::Delete { restore, .. } | Overlay::Options { restore, .. }) =
                    self.overlay.take()
                {
                    self.focus = restore;
                }
                self.panel_started = None;
                self.pressed = None;
                self.reconcile_focus();
            }
            // Even an uncertain/failed mutation may have changed TV inventory.
            // Refresh is read-only, and also clears a stale card after late removal.
            return vec![Effect::Refresh];
        }
        let old_ids: Vec<_> = self.apps().iter().map(|app| app.id.clone()).collect();
        let index = old_ids.iter().position(|item| item == &id).unwrap_or(0);
        let mut favorites = self.preferences.favorites(&self.inventory.apps);
        favorites.retain(|item| item != &id);
        self.preferences.favorites = Some(favorites);
        self.preferences.hidden.retain(|item| item != &id);
        self.inventory.apps.retain(|app| app.id != id);
        self.refresh_mapper_apps();
        if matches!(&self.overlay, Some(Overlay::Delete { id: current, .. } | Overlay::Options { id: current, .. }) if current == &id)
        {
            self.overlay = None;
            self.panel_started = None;
            self.focus = Target::App(id.clone());
        }
        if self.focus == Target::App(id) {
            self.focus = self
                .apps()
                .get(index.min(self.apps().len().saturating_sub(1)))
                .map(|app| Target::App(app.id.clone()))
                .unwrap_or_else(|| self.first_content());
        }
        self.reconcile_focus();
        self.notify(self.preferences.language.t("appDeleted"));
        vec![Effect::Save, Effect::Refresh]
    }

    pub fn hold(&mut self) {
        self.options();
    }

    pub fn text(&mut self, text: &str) {
        if !text.chars().any(|ch| !ch.is_control()) {
            return;
        }
        if !self.text_input_active() {
            self.use_hardware_keyboard();
        }
        if self.hardware_editing() {
            let mut draft = self.editing_text().to_owned();
            let limit = match self.keyboard_field {
                TextField::Location => 120,
                _ => INPUT_NAME_LIMIT,
            };
            self.text_editor.insert(&mut draft, text, limit);
            self.set_editing_text(draft);
            return;
        }
        if self.text_input_active() {
            if self.keyboard_field == TextField::Location {
                let mut query = self.weather.query.clone();
                query.extend(
                    text.chars()
                        .filter(|c| !c.is_control())
                        .take(120usize.saturating_sub(query.chars().count())),
                );
                self.weather.edit(query);
            } else {
                let length = self.input_name.chars().count();
                self.input_name.extend(
                    text.chars()
                        .filter(|c| !c.is_control())
                        .take(INPUT_NAME_LIMIT.saturating_sub(length)),
                );
            }
            self.dirty = true;
        }
    }

    pub fn delete(&mut self) {
        if self.hardware_editing() {
            self.edit_key(
                sdl2::keyboard::Keycode::Backspace,
                sdl2::keyboard::Mod::NOMOD,
            );
            return;
        }
        if self.text_input_active() {
            if self.keyboard_field == TextField::Location {
                let mut query = self.weather.query.clone();
                query.pop();
                self.weather.edit(query);
            } else {
                self.input_name.pop();
            }
            self.dirty = true;
        }
    }

    pub fn text_input_active(&self) -> bool {
        matches!(
            self.overlay,
            Some(Overlay::Keyboard | Overlay::SystemKeyboard | Overlay::HardwareKeyboard)
        )
    }

    pub fn hardware_editing(&self) -> bool {
        matches!(self.overlay, Some(Overlay::HardwareKeyboard))
    }

    pub fn focused_text_field(&self) -> Option<TextField> {
        if self.overlay.is_some() {
            return None;
        }
        match self.focus {
            Target::WeatherQuery => Some(TextField::Location),
            Target::InputRename => Some(TextField::InputName),
            Target::MapperSearch => Some(TextField::MapperSearch),
            _ => None,
        }
    }

    pub fn use_hardware_keyboard(&mut self) -> bool {
        if self.hardware_editing() {
            return true;
        }
        if !self.text_input_active() {
            let Some(field) = self.focused_text_field() else {
                return false;
            };
            self.keyboard_field = field;
            self.input_name = match field {
                TextField::InputName => {
                    if let Some(Subpage::Input(id)) = &self.subpage {
                        self.preferences
                            .input_names
                            .get(id)
                            .cloned()
                            .unwrap_or_default()
                    } else {
                        String::new()
                    }
                }
                TextField::MapperSearch => self.buttons.query().to_owned(),
                _ => String::new(),
            };
        }
        self.overlay = Some(Overlay::HardwareKeyboard);
        self.panel_started = None;
        self.pointer = false;
        self.hover = None;
        self.text_editor = crate::text_input::Editor::at_end(self.editing_text());
        self.dirty = true;
        true
    }

    fn set_editing_text(&mut self, text: String) {
        match self.keyboard_field {
            TextField::Location => self.weather.edit(text),
            _ => self.input_name = text,
        }
        self.dirty = true;
    }

    pub fn edit_key(
        &mut self,
        key: sdl2::keyboard::Keycode,
        modifiers: sdl2::keyboard::Mod,
    ) -> bool {
        if !self.hardware_editing() {
            return false;
        }
        let mut text = self.editing_text().to_owned();
        if !self.text_editor.key(&mut text, key, modifiers) {
            return false;
        }
        // Moving the caret should not restart a weather search/debounce.
        if text != self.editing_text() {
            self.set_editing_text(text);
        }
        self.dirty = true;
        true
    }

    pub fn editing_display(&self) -> String {
        if self.hardware_editing() {
            self.text_editor.display(self.editing_text())
        } else {
            format!("{}|", self.editing_text())
        }
    }

    pub fn submit_hardware_text(&mut self) -> Vec<Effect> {
        let location = self.hardware_editing() && self.keyboard_field == TextField::Location;
        let mut pending = self.submit_text_input();
        if location {
            pending.extend(self.activate());
        }
        pending
    }

    // Only Enter or Done authorizes sending a query to the provider.
    pub fn submit_text_input(&mut self) -> Vec<Effect> {
        if self.text_input_active() && self.keyboard_field == TextField::MapperSearch {
            self.buttons.filter_apps(self.input_name.trim());
            let effects = self.finish_text_input();
            if self.buttons.has_results() {
                self.button_focus();
            }
            return effects;
        }
        self.finish_text_input()
    }

    pub fn finish_text_input(&mut self) -> Vec<Effect> {
        if self.text_input_active() {
            self.overlay = None;
            self.panel_started = None;
            self.focus = self.keyboard_return();
            self.pointer = false;
            self.dirty = true;
            return self.commit_input_name();
        }
        vec![]
    }

    /// Closing the keyboard by any route keeps a typed input name. An empty
    /// field leaves the saved name unchanged; Clear name removes it explicitly.
    fn commit_input_name(&mut self) -> Vec<Effect> {
        let name = std::mem::take(&mut self.input_name);
        if self.keyboard_field != TextField::InputName || clean_input_name(&name).is_empty() {
            return vec![];
        }
        let Some(Subpage::Input(id)) = self.subpage.clone() else {
            return vec![];
        };
        if self.preferences.set_input_name(&id, &name) {
            vec![Effect::Save]
        } else {
            vec![]
        }
    }

    /// Shows `id` as the background, fading from the previous one like a choice in Settings.
    fn use_background(&mut self, id: String) {
        if !self.preferences.reduced_motion && self.preferences.background != id {
            self.previous_background = Some((self.preferences.background.clone(), Instant::now()));
            self.background_fade = BACKGROUND_FADE;
        }
        self.preferences.background = id;
        self.preferences.wallpaper_changed = unix_now();
    }

    pub fn delete_surrounding_text(&mut self, offset: i32, length: i32) {
        if !self.text_input_active() || length <= 0 {
            return;
        }
        // SDL-webOS forwards the native text model's UTF-8 byte offsets,
        // relative to the insertion cursor (at the end of our query).
        let mut query = self.editing_text().to_owned();
        let mut start =
            (query.len() as i64 + i64::from(offset)).clamp(0, query.len() as i64) as usize;
        let mut end = start.saturating_add(length as usize).min(query.len());
        while !query.is_char_boundary(start) {
            start -= 1;
        }
        while !query.is_char_boundary(end) {
            end += 1;
        }
        query.replace_range(start..end, "");
        self.set_editing_text(query);
    }

    pub fn editing_text(&self) -> &str {
        match self.keyboard_field {
            TextField::Location => &self.weather.query,
            _ => &self.input_name,
        }
    }
    pub fn keyboard_key(&self, index: usize) -> &'static str {
        KEYS[index]
    }

    pub fn open_keyboard(&mut self, field: TextField) {
        self.keyboard_field = field;
        // Pointer activation explicitly requests the on-screen keyboard, even
        // with a hardware keyboard connected. Keyboard navigation stays inline.
        if self.hardware_keyboard_connected && !self.pointer {
            self.focus = field.target();
            self.overlay = None;
            self.use_hardware_keyboard();
            return;
        }
        if field != TextField::Location {
            // The TV keyboard starts empty, so a new name replaces the old one.
            self.input_name.clear();
        }
        if cfg!(all(
            feature = "webos",
            target_os = "linux",
            target_arch = "arm"
        )) {
            self.overlay = Some(Overlay::SystemKeyboard);
            self.focus = field.target();
            self.panel_started = None;
            self.dirty = true;
            return;
        }
        self.overlay = Some(Overlay::Keyboard);
        self.focus = Target::Key(0);
        self.animate_panel();
        self.dirty = true;
    }
    fn open_location(&mut self) {
        self.weather.edit(String::new());
        self.subpage = Some(Subpage::WeatherLocation);
        self.focus = Target::WeatherQuery;
        self.scroll = 0.;
        self.animate_panel();
        self.dirty = true;
    }
    fn keyboard_return(&self) -> Target {
        match self.keyboard_field {
            TextField::Location => Target::WeatherSearch,
            field => field.target(),
        }
    }

    pub fn activate(&mut self) -> Vec<Effect> {
        if self.moving.take().is_some() {
            // Order was saved at every move. A fresh OK release finishes the
            // mode and keeps the selected favorite, rather than launching it.
            self.dirty = true;
            return vec![];
        }
        self.dirty = true;
        match self.focus.clone() {
            Target::Nav(index) => self.open(if index == 2 { 0 } else { index }),
            Target::InputsMenu => {
                self.overlay = Some(Overlay::Inputs);
                self.focus = self
                    .inventory
                    .inputs
                    .iter()
                    .find(|input| self.preferences.input_visible(input))
                    .map_or(Target::InputsMenu, |input| Target::Input(input.id.clone()));
            }
            Target::SettingsMenu => {
                self.overlay = Some(Overlay::Settings);
                self.focus = Target::LumaSettings;
            }
            Target::LumaSettings => {
                self.open(2);
                self.section = 0;
                self.focus = Target::Sidebar(0);
            }
            Target::Retry => return vec![Effect::Reload],
            Target::DismissNotice => self.notice = None,
            Target::CloseDialog => return self.back(),
            Target::UploadWallpaper => {
                self.wallpaper_upload = None;
                self.overlay = Some(Overlay::WallpaperUpload);
                self.focus = Target::CloseDialog;
                self.pressed = None;
            }
            Target::TvSettings => {
                if matches!(self.overlay, Some(Overlay::Settings)) {
                    self.back();
                }
                return vec![Effect::Launch("com.palm.app.settings".into())];
            }
            Target::App(_) if self.managing_apps() && !self.launching => self.options(),
            Target::App(id) | Target::RowApp(id) | Target::Input(id) if !self.launching => {
                if matches!(self.overlay, Some(Overlay::Inputs)) {
                    self.back();
                }
                return vec![Effect::Launch(id)];
            }
            Target::OpenApp if !self.launching => {
                if let Some(Overlay::Options { id, .. }) = &self.overlay
                    && self.inventory.apps.iter().any(|app| &app.id == id)
                {
                    let id = id.clone();
                    self.back();
                    return vec![Effect::Launch(id)];
                }
            }
            Target::MapperSearch => self.open_keyboard(TextField::MapperSearch),
            Target::WeatherConfigure => {
                self.open(2);
                self.section = HOME_SECTION;
                self.open_location();
                self.open_keyboard(TextField::Location);
            }
            Target::WeatherLocation => self.open_location(),
            Target::WeatherTemperature => {
                self.subpage = Some(Subpage::Temperature);
                self.focus = Target::Choice(usize::from(
                    self.preferences.temperature_unit == Unit::Fahrenheit,
                ));
                self.animate_panel();
            }
            Target::Attributions => {
                self.subpage = Some(Subpage::Attributions);
                self.focus = Target::AttributionText;
                self.scroll = 0.;
                self.panel_started = (!self.preferences.reduced_motion).then(Instant::now);
            }
            Target::AttributionText => {}
            Target::WeatherQuery => self.open_keyboard(TextField::Location),
            Target::DateToggle => {
                self.preferences.show_date = !self.preferences.show_date;
                return vec![Effect::Save];
            }
            Target::DateFormat => {
                self.subpage = Some(Subpage::DateFormat);
                self.focus = Target::Choice(self.preferences.date_format.index());
                self.scroll = 0.;
                self.animate_panel();
            }
            Target::ClockFormat | Target::ClockTimeFormat => {
                let format = self.focus == Target::ClockFormat;
                self.subpage = Some(if format {
                    Subpage::ClockFormat
                } else {
                    Subpage::TimeFormat
                });
                self.focus = Target::Choice(if format {
                    crate::model::CLOCK_FORMATS
                        .iter()
                        .position(|(value, _)| *value == self.preferences.clock_hour_24)
                        .unwrap_or_default()
                } else {
                    usize::from(self.preferences.show_seconds)
                });
                self.scroll = 0.;
                self.animate_panel();
            }
            Target::InputIcon => {
                if let Some(Subpage::Input(id)) = self.subpage.clone() {
                    let selected = self
                        .preferences
                        .input_icon(&id)
                        .and_then(|saved| {
                            crate::model::INPUT_ICONS
                                .iter()
                                .position(|(icon, _)| *icon == saved)
                        })
                        .map_or(0, |index| index + 1);
                    self.subpage = Some(Subpage::InputIcons(id));
                    self.focus = Target::Choice(selected);
                    self.scroll = 0.;
                    self.animate_panel();
                }
            }
            Target::InputRename => self.open_keyboard(TextField::InputName),
            Target::InputNameReset => {
                if let Some(Subpage::Input(id)) = &self.subpage
                    && self.preferences.input_names.remove(id).is_some()
                {
                    self.focus = Target::InputRename;
                    return vec![Effect::Save];
                }
            }
            Target::WeatherSearch => {
                return self
                    .weather
                    .search(self.preferences.language)
                    .map(|command| vec![Effect::Weather(command)])
                    .unwrap_or_default();
            }
            Target::WeatherClear => {
                self.preferences.weather_location = None;
                self.weather.remove_location();
                self.weather.cancel_search();
                self.focus = Target::WeatherSearch;
                return vec![Effect::Save, Effect::Weather(weather::Command::ClearCache)];
            }
            Target::WeatherResult(index) => {
                if let Some(place) = self.weather.results.get(index).cloned() {
                    self.preferences.weather_location = Some(place);
                    self.weather.invalidate_forecast();
                    self.weather.cancel_search();
                    self.focus = Target::WeatherSearch;
                    return vec![Effect::Save];
                }
            }
            Target::Sidebar(index) => {
                self.section = index;
                self.scroll = 0.;
                self.subpage = None;
                self.focus = self.section_entry();
            }
            Target::SwitcherStyle => {
                self.subpage = Some(Subpage::SwitcherStyle);
                self.focus = Target::Choice(
                    crate::model::SwitcherStyle::ALL
                        .iter()
                        .position(|&style| style == self.preferences.switcher_style)
                        .unwrap_or(0),
                );
                self.scroll = 0.;
                self.animate_panel();
            }
            Target::SwitcherClock => {
                self.preferences.switcher_clock = !self.preferences.switcher_clock;
                return vec![Effect::Save];
            }
            Target::Setting(index) => {
                match index {
                    APP_SWITCHER_SETTING => {
                        self.subpage = Some(Subpage::AppSwitcher);
                        self.focus = Target::SwitcherStyle;
                        self.scroll = 0.;
                        self.animate_panel();
                        return vec![];
                    }
                    WEATHER_SETTING => {
                        self.preferences.show_weather = !self.preferences.show_weather
                    }
                    FAVORITE_SIZE_SETTING => {
                        let size = &mut self.preferences.favorite_size;
                        *size = cycle(&IconSize::ALL, *size);
                    }
                    ROW_SIZE_SETTING => {
                        let size = &mut self.preferences.row_size;
                        *size = cycle(&IconSize::ALL, *size);
                    }
                    APP_NAMES_SETTING => {
                        self.preferences.show_app_names = !self.preferences.show_app_names
                    }
                    QUIET_SETTING => {
                        let after = &mut self.preferences.quiet_after;
                        *after = cycle(&QUIET_CHOICES, *after);
                    }
                    DIM_SETTING => {
                        let after = &mut self.preferences.dim_after;
                        *after = cycle(&DIM_CHOICES, *after);
                    }
                    DIM_LEVEL_SETTING => {
                        let level = &mut self.preferences.dim_percent;
                        *level = cycle(&DIM_LEVELS, *level);
                    }
                    10 => {
                        self.subpage = Some(Subpage::AppSorting);
                        self.focus = Target::Choice(usize::from(
                            self.preferences.app_sorting == crate::model::AppSorting::Usage,
                        ));
                        self.scroll = 0.;
                        self.animate_panel();
                        return vec![];
                    }
                    1 => {
                        self.subpage = Some(Subpage::Clock);
                        self.scroll = 0.;
                        self.animate_panel();
                        self.focus = Target::ClockFormat;
                        return vec![];
                    }
                    2 => self.preferences.reduced_motion = !self.preferences.reduced_motion,
                    11 => self.preferences.ui_sounds = !self.preferences.ui_sounds,
                    4 => {
                        self.subpage = Some(Subpage::Language);
                        self.focus = Target::Choice(self.preferences.language.index());
                        self.animate_panel();
                        return vec![];
                    }
                    5 => return vec![Effect::Quit],
                    REMOTE_SHORTCUT_ROW if self.buttons.shortcut_visible() => {
                        let selected = crate::button_mapper::SHORTCUT_OPTIONS
                            .iter()
                            .position(|&(key, _)| key == self.shortcut);
                        self.open_shortcut_picker(Subpage::RemoteShortcut, selected);
                        return self.request_shortcut("status");
                    }
                    REMOTE_SHORTCUT_ROW => return vec![],
                    row @ (SWITCHER_ROW | QUICK_ROW | ADVANCED_ROW)
                        if self.buttons.shortcut_visible() =>
                    {
                        let (page, current) = match row {
                            ADVANCED_ROW => (Subpage::AdvancedShortcut, &self.advanced_shortcut),
                            QUICK_ROW => (Subpage::QuickShortcut, &self.quick_shortcut),
                            _ => (Subpage::SwitcherShortcut, &self.switcher_shortcut),
                        };
                        let selected =
                            crate::button_mapper::switcher_options(self.preferences.language)
                                .iter()
                                .position(|(key, _)| key == current);
                        self.open_shortcut_picker(page, selected);
                        return vec![];
                    }
                    TV_INPUT_ROW => return self.toggle_tv_input(),
                    9 => {
                        self.reset_icon_cache = true;
                        return vec![];
                    }
                    7 => {
                        self.subpage = Some(Subpage::TextRendering);
                        self.focus = Target::Choice(self.preferences.text_rendering.index());
                        self.scroll = 0.;
                        self.animate_panel();
                        return vec![];
                    }
                    _ => return vec![Effect::Reload],
                }
                return vec![Effect::Save];
            }
            Target::Background(_) => {
                self.options();
            }
            Target::WallpaperCycle => {
                self.subpage = Some(Subpage::WallpaperRotation);
                let selected = self
                    .preferences
                    .wallpaper_cycle
                    .then_some(self.preferences.wallpaper_interval_minutes);
                self.focus = Target::Choice(
                    crate::wallpaper_cycle::Interval::choices()
                        .position(|choice| choice == selected)
                        .unwrap_or(0),
                );
                self.scroll = 0.;
                self.animate_panel();
                return vec![];
            }
            Target::WallpaperGradient => {
                // On, then subtle (for uploaded photos), then off.
                let preferences = &mut self.preferences;
                match (
                    preferences.wallpaper_gradient,
                    preferences.subtle_photo_gradient,
                ) {
                    (true, false) => {
                        preferences.subtle_photo_gradient = true;
                        return vec![Effect::Save, Effect::PrepareSubtleWallpapers];
                    }
                    (true, true) => preferences.wallpaper_gradient = false,
                    (false, _) => {
                        preferences.wallpaper_gradient = true;
                        preferences.subtle_photo_gradient = false;
                    }
                }
                return vec![Effect::Save];
            }
            Target::UseBackground => {
                let Some(Overlay::BackgroundOptions { id, .. }) = self.overlay.clone() else {
                    return vec![];
                };
                if self.deleting_wallpaper.as_deref() == Some(&id) {
                    return vec![];
                }
                if !self.background_ids().any(|known| known == id) {
                    return self.back();
                }
                self.use_background(id);
                self.back();
                return vec![Effect::Save];
            }
            Target::DeleteBackground => {
                if let Some(Overlay::BackgroundOptions { id, restore }) = self.overlay.clone()
                    && self.can_delete_background(&id)
                    && self.deleting_wallpaper.is_none()
                {
                    self.overlay = Some(Overlay::BackgroundDelete { id, restore });
                    self.focus = Target::CancelDelete;
                    self.pointer = false;
                    self.pressed = None;
                    self.panel_started = None;
                }
            }
            Target::InputMode(id) => {
                let mode = self
                    .preferences
                    .input_modes
                    .get(&id)
                    .copied()
                    .unwrap_or_default();
                self.subpage = Some(Subpage::Input(id));
                self.animate_panel();
                self.focus = Target::Choice(match mode {
                    InputMode::On => 0,
                    InputMode::Off => 1,
                    InputMode::Auto => 2,
                });
            }
            Target::Choice(index) => {
                match self.subpage.clone() {
                    Some(Subpage::SwitcherStyle) => {
                        let Some(&style) = crate::model::SwitcherStyle::ALL.get(index) else {
                            return vec![];
                        };
                        self.preferences.switcher_style = style;
                    }
                    Some(Subpage::AppSorting) => {
                        self.preferences.app_sorting = crate::model::AppSorting::ALL[index.min(1)];
                    }
                    Some(Subpage::ClockFormat) => {
                        self.preferences.clock_hour_24 = crate::model::CLOCK_FORMATS[index].0;
                        self.tv_clock_pending = false;
                    }
                    Some(Subpage::TimeFormat) => self.preferences.show_seconds = index == 1,
                    Some(Subpage::DateFormat) => {
                        self.preferences.date_format = crate::model::DateFormat::ALL[index.min(3)];
                    }
                    Some(Subpage::InputIcons(id)) => {
                        let icon = if index == 0 {
                            ""
                        } else if let Some((icon, _)) = crate::model::INPUT_ICONS.get(index - 1) {
                            *icon
                        } else {
                            return vec![];
                        };
                        let changed = self.preferences.set_input_icon(&id, icon);
                        self.close_subpage();
                        return if changed { vec![Effect::Save] } else { vec![] };
                    }
                    Some(Subpage::Input(id)) => {
                        self.preferences.input_modes.insert(
                            id,
                            [InputMode::On, InputMode::Off, InputMode::Auto][index.min(2)],
                        );
                    }
                    Some(Subpage::Temperature) => {
                        self.preferences.temperature_unit = if index == 1 {
                            Unit::Fahrenheit
                        } else {
                            Unit::Celsius
                        };
                    }
                    Some(Subpage::Language) => {
                        self.preferences.language =
                            Language::ALL[index.min(Language::ALL.len() - 1)];
                        self.weather.cancel_search();
                    }
                    None if self.remote_page() => {
                        if self
                            .buttons
                            .model
                            .as_ref()
                            .is_some_and(|m| !m.busy && crate::button_mapper::reset_row(m, index))
                        {
                            self.overlay = Some(Overlay::MapperReset { index });
                            self.focus = Target::CancelDelete;
                            self.animate_panel();
                            return vec![];
                        }
                        return self.button_input(crate::button_mapper::activate);
                    }
                    Some(
                        Subpage::SwitcherShortcut
                        | Subpage::QuickShortcut
                        | Subpage::AdvancedShortcut,
                    ) => {
                        let choices =
                            crate::button_mapper::switcher_options(self.preferences.language);
                        if let Some((key, _)) = choices.get(index) {
                            let destination = match self.subpage {
                                Some(Subpage::AdvancedShortcut) => Destination::Advanced,
                                Some(Subpage::QuickShortcut) => Destination::Quick,
                                _ => Destination::Switcher,
                            };
                            return self.request_switcher(destination, key, false);
                        }
                        return vec![];
                    }
                    Some(Subpage::RemoteShortcut) => {
                        if !self.buttons.shortcut_visible() {
                            return vec![];
                        }
                        let Some(&(key, _)) = crate::button_mapper::SHORTCUT_OPTIONS.get(index)
                        else {
                            return vec![];
                        };
                        let effects = self.request_shortcut(key);
                        if !effects.is_empty() {
                            self.saving_shortcut = true;
                        }
                        return effects;
                    }
                    Some(Subpage::WallpaperRotation) => {
                        let Some(choice) = crate::wallpaper_cycle::Interval::choices().nth(index)
                        else {
                            return vec![];
                        };
                        self.preferences.wallpaper_cycle = choice.is_some();
                        if let Some(interval) = choice {
                            self.preferences.wallpaper_interval_minutes = interval;
                        }
                        self.preferences.wallpaper_changed = unix_now();
                    }
                    Some(Subpage::TextRendering) => {
                        let mode = TextRendering::ALL[index.min(TextRendering::ALL.len() - 1)];
                        if mode != self.preferences.text_rendering {
                            self.preferences.text_rendering = mode;
                            self.notify(self.preferences.language.t("textRenderingRestart"));
                        }
                    }
                    Some(
                        Subpage::WeatherLocation
                        | Subpage::Clock
                        | Subpage::AppSwitcher
                        | Subpage::Attributions,
                    ) => {
                        return vec![];
                    }
                    None => return vec![],
                }
                self.close_subpage();
                return vec![Effect::Save];
            }
            Target::MoveApp => {
                if let Some(Overlay::Options { id, .. }) = &self.overlay
                    && self.can_move_app()
                    && (self.in_home_row(id)
                        || self.favorite_apps().iter().any(|app| &app.id == id))
                {
                    let id = id.clone();
                    let row = if self.in_home_row(&id) {
                        HomeRow::More
                    } else {
                        HomeRow::Favorites
                    };
                    self.open(0);
                    self.row_open = row == HomeRow::More;
                    self.focus = Self::home_target(row, &id);
                    self.reveal_home_focus();
                    self.moving = Some(id);
                    self.notice = None;
                    self.pointer = false;
                    self.pressed = None;
                }
                return vec![];
            }
            Target::Option(index) => {
                if index == 2 {
                    if let Some(Overlay::Options { id, restore }) = &self.overlay
                        && crate::platform::can_uninstall(id)
                        && self.uninstalling.is_none()
                        && self.inventory.apps.iter().any(|app| &app.id == id)
                    {
                        self.overlay = Some(Overlay::Delete {
                            id: id.clone(),
                            restore: restore.clone(),
                        });
                        self.focus = Target::CancelDelete;
                        self.pointer = false;
                        self.pressed = None;
                        self.panel_started = None;
                    }
                    return vec![];
                }
                let Some(Overlay::Options { id, restore }) = self.overlay.take() else {
                    return vec![];
                };
                self.panel_started = None;
                let row = self.home_focus_of(&restore);
                let old_ids: Vec<_> = self.apps().iter().map(|a| a.id.clone()).collect();
                let old_index = old_ids.iter().position(|item| item == &id).unwrap_or(0);
                let mut favorites = self.preferences.favorites(&self.inventory.apps);
                let title = self
                    .inventory
                    .apps
                    .iter()
                    .find(|app| app.id == id)
                    .map_or(id.clone(), |app| app.title.clone());
                if index == 0 {
                    if favorites.contains(&id) {
                        favorites.retain(|item| item != &id);
                        self.notify(
                            self.preferences
                                .language
                                .format("favoriteRemoved", &[("app", &title)]),
                        );
                    } else {
                        favorites.push(id.clone());
                        self.notify(
                            self.preferences
                                .language
                                .format("favoriteAdded", &[("app", &title)]),
                        );
                    }
                    self.preferences.hidden.retain(|item| item != &id);
                    self.preferences.favorites = Some(favorites);
                } else if index == 3 {
                    let key = if self.toggle_home_row(&id) {
                        "rowAdded"
                    } else {
                        "rowRemoved"
                    };
                    self.notify(self.preferences.language.format(key, &[("app", &title)]));
                } else if index == 1 {
                    if self.preferences.hidden.contains(&id) {
                        self.preferences.hidden.retain(|item| item != &id);
                        self.notify(
                            self.preferences
                                .language
                                .format("appRestored", &[("app", &title)]),
                        );
                    } else {
                        self.preferences.hidden.push(id.clone());
                        self.notify(
                            self.preferences
                                .language
                                .format("appHidden", &[("app", &title)]),
                        );
                    }
                }
                self.refresh_mapper_apps();
                self.focus = restore;
                self.pointer = false;
                if let Some((row, old_index)) = row {
                    // Stay at the same place in the same row after its app left it.
                    if self.home_focus().is_none() {
                        let apps = self.home_apps(row);
                        self.focus = apps
                            .get(old_index.min(apps.len().saturating_sub(1)))
                            .map_or_else(
                                || self.first_content(),
                                |app| Self::home_target(row, &app.id),
                            );
                    }
                } else if let Target::App(id) = &self.focus {
                    let apps = self.apps();
                    if !apps.iter().any(|app| &app.id == id) {
                        self.focus = apps
                            .get(old_index.min(apps.len().saturating_sub(1)))
                            .map(|app| Target::App(app.id.clone()))
                            .unwrap_or_else(|| self.first_content());
                    }
                }
                self.reconcile_focus();
                return if index != 2 {
                    vec![Effect::Save]
                } else {
                    vec![]
                };
            }
            Target::CancelDelete => return self.back(),
            Target::ConfirmDelete => {
                if let Some(Overlay::MapperReset { index }) = self.overlay {
                    self.back();
                    if self.buttons.confirm_reset(index) {
                        return vec![Effect::ButtonMapper];
                    }
                    return vec![];
                }
                if let Some(Overlay::BackgroundDelete { id, .. }) = self.overlay.clone() {
                    if self.can_delete_background(&id) && self.deleting_wallpaper.is_none() {
                        if crate::wallpapers::valid_id(&id) {
                            self.deleting_wallpaper = Some(id.clone());
                            self.focus = Target::CancelDelete;
                            return vec![Effect::DeleteWallpaper(id)];
                        }
                        // Packaged assets remain intact; persist removal from the gallery.
                        self.finish_background_delete(&id);
                        return vec![Effect::Save];
                    }
                    return vec![];
                }
                if let Some(Overlay::Delete { id, .. }) = &self.overlay
                    && self.uninstalling.is_none()
                    && crate::platform::can_uninstall(id)
                    && self.inventory.apps.iter().any(|app| &app.id == id)
                {
                    self.uninstalling = Some(id.clone());
                    self.focus = Target::CancelDelete;
                    return vec![Effect::Uninstall(id.clone())];
                }
            }
            Target::Key(index) => match self.keyboard_key(index) {
                "Space" => self.text(" "),
                "Delete" => self.delete(),
                "Clear" => self.set_editing_text(String::new()),
                "Done" => return self.submit_text_input(),
                key => self.text(key),
            },
            _ => {}
        }
        vec![]
    }

    pub fn back(&mut self) -> Vec<Effect> {
        self.pointer = false;
        self.dirty = true;
        if self.moving.take().is_some() {
            return vec![];
        }
        if let Some(overlay) = self.overlay.take() {
            self.panel_started = None;
            if let Overlay::MapperReset { index } = overlay {
                self.focus = Target::Choice(index);
                self.pressed = None;
                return vec![];
            }
            if matches!(overlay, Overlay::Inputs | Overlay::Settings) {
                self.focus = if matches!(overlay, Overlay::Inputs) {
                    Target::InputsMenu
                } else {
                    Target::SettingsMenu
                };
                self.pressed = None;
                return vec![];
            }
            if let Overlay::BackgroundDelete { id, restore } = overlay {
                self.overlay = Some(Overlay::BackgroundOptions { id, restore });
                self.focus = Target::DeleteBackground;
                self.pressed = None;
                return vec![];
            }
            if let Overlay::BackgroundOptions { id, .. } = overlay {
                self.focus = self.background_target(&id);
                self.pressed = None;
                return vec![];
            }
            if matches!(overlay, Overlay::WallpaperUpload) {
                self.wallpaper_upload = None;
                self.focus = Target::UploadWallpaper;
                self.pressed = None;
                return vec![];
            }
            if let Overlay::Delete { id, restore } = overlay {
                self.overlay = Some(Overlay::Options { id, restore });
                self.focus = Target::Option(2);
                self.pressed = None;
                return vec![];
            }
            if let Overlay::Options { restore, .. } = overlay {
                self.focus = restore;
                self.reconcile_focus();
                return vec![];
            }
            self.focus = self.keyboard_return();
            return self.commit_input_name();
        }
        if self.page == Page::Settings && matches!(self.focus, Target::Sidebar(_)) {
            self.open(0);
            return vec![];
        }
        if self.editing_mapper() && self.buttons.nested() {
            if self.buttons.model.as_ref().is_some_and(|m| !m.busy) {
                return self.button_input(crate::button_mapper::back);
            }
            self.buttons.model = None;
        }
        if self.page == Page::Settings && self.subpage.is_some() {
            self.close_subpage();
            return vec![];
        }
        if self.page == Page::Settings && !matches!(self.focus, Target::Nav(_)) {
            self.focus = Target::Sidebar(self.section);
            self.scroll = 0.;
            return vec![];
        }
        if self.page != Page::Home {
            self.open(0);
            self.focus = self.first_content();
        }
        vec![]
    }
}
