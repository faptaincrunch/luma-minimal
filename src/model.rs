use crate::i18n::Language;
use crate::weather::{Location, Unit};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub const BACKGROUNDS: [(&str, &str); 3] = [
    ("stars", "Stars"),
    ("milky-way", "Milky Way"),
    ("horizon", "Horizon"),
];
/// Favorites on a new installation.
const HOME_FAVORITES: usize = 4;
pub const DEFAULT_BACKGROUND: &str = "stars";

// Generic fallbacks use delimited words, so "game" does not match "endgame".
// Non-ASCII bytes count as boundaries for localized titles. Curated vector
// branding is selected separately by exact ID in branding.rs.
fn contains_word(haystack: &str, needle: &str) -> bool {
    let bytes = haystack.as_bytes();
    haystack.match_indices(needle).any(|(start, matched)| {
        let end = start + matched.len();
        let before_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
        let after_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        before_ok && after_ok
    })
}

#[derive(Clone, Debug, Serialize)]
pub struct App {
    pub id: String,
    pub title: String,
    pub brand: String,
    #[serde(skip)]
    pub icon: Option<crate::app_artwork::Source>,
}

impl App {
    pub fn new(id: &str, title: &str) -> Self {
        let brand = crate::branding::for_app(id)
            .map(|brand| brand.key)
            .unwrap_or_else(|| {
                let identity = format!("{id} {title}").to_lowercase();
                [
                    ("kodi", "kodi"),
                    ("moonlight", "moonlight"),
                    ("limelight", "moonlight"),
                    ("game", "gaming"),
                    ("hbchannel", "homebrew"),
                ]
                .into_iter()
                .find_map(|(needle, brand)| contains_word(&identity, needle).then_some(brand))
                .unwrap_or("generic")
            });
        Self {
            id: id.into(),
            title: title.into(),
            brand: brand.into(),
            icon: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Input {
    pub id: String,
    pub title: String,
    pub port: String,
    pub connected: Option<bool>,
    /// Optional signal information; never overrides the cable state or Auto visibility.
    pub signal: Option<bool>,
}

impl Input {
    /// A storage identity, not an application ID or a TV input source.
    pub fn is_usb_storage(&self) -> bool {
        self.id.starts_with("luma.usb.")
    }
}

#[derive(Clone, Debug, Default)]
pub struct Inventory {
    pub apps: Vec<App>,
    pub inputs: Vec<Input>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
pub enum InputMode {
    #[default]
    Auto,
    On,
    Off,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DateFormat {
    #[default]
    Localized,
    DayMonthYear,
    MonthDayYear,
    YearMonthDay,
}

impl DateFormat {
    pub const ALL: [Self; 4] = [
        Self::Localized,
        Self::DayMonthYear,
        Self::MonthDayYear,
        Self::YearMonthDay,
    ];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|format| *format == self).unwrap()
    }

    pub fn label(self, language: Language) -> &'static str {
        match self {
            Self::Localized => language.t("dateLocalized"),
            Self::DayMonthYear => "DD.MM.YYYY",
            Self::MonthDayYear => "MM/DD/YYYY",
            Self::YearMonthDay => "YYYY-MM-DD",
        }
    }

    pub fn format(self, language: Language, now: time::OffsetDateTime) -> String {
        let (year, month, day) = (now.year(), now.month() as u8, now.day());
        match self {
            Self::Localized => language.date(now),
            Self::DayMonthYear => format!("{day:02}.{month:02}.{year:04}"),
            Self::MonthDayYear => format!("{month:02}/{day:02}/{year:04}"),
            Self::YearMonthDay => format!("{year:04}-{month:02}-{day:02}"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SwitcherStyle {
    #[default]
    #[serde(rename = "tvos")]
    TvOs,
    Wings,
    CoverFlow,
}

impl SwitcherStyle {
    pub const ALL: [Self; 3] = [Self::TvOs, Self::Wings, Self::CoverFlow];

    pub fn label_key(self) -> &'static str {
        match self {
            Self::TvOs => "appDrawerTvos",
            Self::Wings => "switcherWings",
            Self::CoverFlow => "switcherCoverFlow",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AppSorting {
    #[default]
    Alphabetical,
    Usage,
}

impl AppSorting {
    pub const ALL: [Self; 2] = [Self::Alphabetical, Self::Usage];

    pub fn label_key(self) -> &'static str {
        match self {
            Self::Alphabetical => "appSortingAlphabetical",
            Self::Usage => "appSortingUsage",
        }
    }
}

/// Icon sizes for Home's rows, in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IconSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl IconSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Medium, Self::Large];

    pub fn pixels(self) -> f32 {
        match self {
            Self::Small => 112.,
            Self::Medium => 148.,
            Self::Large => 208.,
        }
    }

    pub fn label_key(self) -> &'static str {
        match self {
            Self::Small => "sizeSmall",
            Self::Medium => "sizeMedium",
            Self::Large => "sizeLarge",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct Preferences {
    pub app_sorting: AppSorting,
    /// Opt-in TV compatibility mode for physical keyboards that never send native text commits.
    pub keyboard_keycode_text: bool,
    pub app_launch_counts: BTreeMap<String, u64>,
    pub favorites: Option<Vec<String>>,
    /// Home's second row; `None` offers the first other apps until the owner changes it.
    pub home_row: Option<Vec<String>>,
    pub favorite_size: IconSize,
    pub row_size: IconSize,
    pub show_app_names: bool,
    /// Seconds without input until Home hides everything but the clock; zero is off.
    pub quiet_after: u16,
    /// Seconds without input until a quiet Home also dims; zero is off.
    pub dim_after: u16,
    /// Opacity of the dimming, in percent.
    pub dim_percent: u8,
    pub hidden: Vec<String>,
    pub background: String,
    pub deleted_backgrounds: Vec<String>,
    /// The chosen clock format, if any; `None` follows the TV's setting/region, then the language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clock_hour_24: Option<bool>,
    pub reduced_motion: bool,
    pub switcher_style: SwitcherStyle,
    pub switcher_clock: bool,
    pub ui_sounds: bool,
    pub show_seconds: bool,
    pub show_date: bool,
    pub date_format: DateFormat,
    pub input_modes: BTreeMap<String, InputMode>,
    /// Custom names by input app ID; the TV's port and label stay visible as detail.
    pub input_names: BTreeMap<String, String>,
    /// Bundled input icon overrides by input app ID; absent means automatic detection.
    pub input_icons: BTreeMap<String, String>,
    #[serde(deserialize_with = "crate::weather::deserialize_enabled")]
    pub show_weather: bool,
    #[serde(deserialize_with = "crate::weather::deserialize_location")]
    pub weather_location: Option<Location>,
    #[serde(deserialize_with = "crate::weather::deserialize_unit")]
    pub temperature_unit: Unit,
    #[serde(deserialize_with = "crate::i18n::deserialize_language")]
    pub language: Language,
    /// Applied at launch because MSAA is selected when SDL creates the GL window.
    #[serde(deserialize_with = "crate::text_rendering::deserialize")]
    pub text_rendering: crate::text_rendering::TextRendering,
    /// Applied at launch. None selects the platform default, false forces full redraw.
    pub partial_redraw: Option<bool>,
    #[serde(deserialize_with = "crate::wallpaper_cycle::deserialize")]
    pub wallpaper_cycle: bool,
    #[serde(deserialize_with = "crate::wallpaper_cycle::deserialize_interval")]
    pub wallpaper_interval_minutes: crate::wallpaper_cycle::Interval,
    pub wallpaper_gradient: bool,
    /// With the gradient on: uploaded photos get the subtle, photo-aware one instead.
    pub subtle_photo_gradient: bool,
    /// Unix seconds of the last automatic or chosen wallpaper change, for the timed modes.
    pub wallpaper_changed: u64,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            app_sorting: AppSorting::default(),
            keyboard_keycode_text: false,
            app_launch_counts: BTreeMap::new(),
            favorites: None,
            home_row: None,
            favorite_size: IconSize::Large,
            row_size: IconSize::Medium,
            show_app_names: true,
            quiet_after: 30,
            dim_after: 60,
            dim_percent: 55,
            hidden: vec![],
            background: DEFAULT_BACKGROUND.into(),
            deleted_backgrounds: vec![],
            clock_hour_24: None,
            reduced_motion: false,
            switcher_style: SwitcherStyle::default(),
            switcher_clock: false,
            ui_sounds: false,
            show_seconds: false,
            show_date: true,
            date_format: DateFormat::default(),
            input_modes: BTreeMap::new(),
            input_names: BTreeMap::new(),
            input_icons: BTreeMap::new(),
            show_weather: true,
            weather_location: None,
            temperature_unit: Unit::Celsius,
            language: Language::En,
            text_rendering: crate::text_rendering::TextRendering::default(),
            partial_redraw: None,
            wallpaper_cycle: false,
            wallpaper_interval_minutes: Default::default(),
            wallpaper_gradient: false,
            subtle_photo_gradient: false,
            wallpaper_changed: 0,
        }
    }
}

impl Preferences {
    pub fn hour_24_clock(&self, tv_hour_24: Option<bool>) -> bool {
        self.clock_hour_24
            .or(tv_hour_24)
            .unwrap_or(self.language != crate::i18n::Language::En)
    }

    pub fn app_sort_key<'a>(&self, app: &'a App) -> (std::cmp::Reverse<u64>, String, &'a str) {
        let count = match self.app_sorting {
            AppSorting::Alphabetical => 0,
            AppSorting::Usage => self.app_launch_counts.get(&app.id).copied().unwrap_or(0),
        };
        (std::cmp::Reverse(count), app.title.to_lowercase(), &app.id)
    }

    pub fn favorites(&self, apps: &[App]) -> Vec<String> {
        self.favorites.clone().unwrap_or_else(|| {
            let mut ids = Vec::new();
            for brand in [
                "netflix",
                "youtube",
                "apple-tv",
                "disney-plus",
                "prime-video",
            ] {
                if ids.len() < HOME_FAVORITES
                    && let Some(app) = apps.iter().find(|app| app.brand == brand)
                {
                    ids.push(app.id.clone());
                }
            }
            for app in apps {
                if ids.len() >= HOME_FAVORITES {
                    break;
                }
                if !ids.contains(&app.id) {
                    ids.push(app.id.clone());
                }
            }
            ids
        })
    }

    pub fn input_visible(&self, input: &Input) -> bool {
        match self.input_modes.get(&input.id).copied().unwrap_or_default() {
            InputMode::On => true,
            InputMode::Off => false,
            InputMode::Auto => input.connected == Some(true),
        }
    }

    pub fn input_name(&self, input: &Input) -> Option<&str> {
        self.input_names.get(&input.id).map(String::as_str)
    }

    /// The custom name, otherwise the TV input port or the storage device's name.
    pub fn input_title<'a>(&'a self, input: &'a Input) -> &'a str {
        self.input_name(input).unwrap_or(if input.is_usb_storage() {
            &input.title
        } else {
            &input.port
        })
    }

    /// Saves a cleaned name; an empty name restores the port title.
    pub fn set_input_name(&mut self, id: &str, name: &str) -> bool {
        if !valid_app_id(id) {
            return false;
        }
        let name = clean_input_name(name);
        if name.is_empty() {
            self.input_names.remove(id).is_some()
        } else {
            self.input_names.insert(id.into(), name.clone()) != Some(name)
        }
    }

    pub fn input_icon(&self, id: &str) -> Option<&'static str> {
        self.input_icons.get(id).and_then(|saved| {
            INPUT_ICONS
                .iter()
                .find(|(icon, _)| *icon == saved)
                .map(|(icon, _)| *icon)
        })
    }

    /// An empty icon restores automatic detection. Unknown assets are never saved.
    pub fn set_input_icon(&mut self, id: &str, icon: &str) -> bool {
        if !valid_app_id(id) {
            return false;
        }
        if icon.is_empty() {
            return self.input_icons.remove(id).is_some();
        }
        if !INPUT_ICONS.iter().any(|(known, _)| *known == icon) {
            return false;
        }
        self.input_icons.insert(id.into(), icon.into()) != Some(icon.into())
    }

    pub fn sanitize(&mut self) {
        if !BACKGROUNDS.iter().any(|(id, _)| *id == self.background)
            && !crate::wallpapers::valid_id(&self.background)
        {
            self.background = DEFAULT_BACKGROUND.into();
        }
        let mut seen = HashSet::new();
        self.deleted_backgrounds.retain(|id| {
            id != &self.background
                && BACKGROUNDS.iter().any(|(known, _)| *known == id)
                && seen.insert(id.clone())
        });
        fn clean(ids: &mut Vec<String>) {
            let mut seen = HashSet::new();
            ids.retain(|id| valid_app_id(id) && seen.insert(id.clone()));
            ids.truncate(1000);
        }
        if let Some(ids) = &mut self.favorites {
            clean(ids);
        }
        clean(&mut self.hidden);
        if let Some(ids) = &mut self.home_row {
            clean(ids);
        }
        // Hand-edited values stay within what the pickers offer.
        self.quiet_after = self.quiet_after.min(3600);
        self.dim_after = self.dim_after.min(7200);
        self.dim_percent = self.dim_percent.min(95);
        self.input_icons.retain(|id, icon| {
            valid_app_id(id) && INPUT_ICONS.iter().any(|(known, _)| *known == icon)
        });
        self.input_modes.retain(|id, _| valid_app_id(id));
        self.input_names = std::mem::take(&mut self.input_names)
            .into_iter()
            .filter(|(id, _)| valid_app_id(id))
            .map(|(id, name)| (id, clean_input_name(&name)))
            .filter(|(_, name)| !name.is_empty())
            .take(128)
            .collect();
    }
}

/// Every bundled device SVG offered by the native input icon picker.
pub const INPUT_ICONS: [(&str, &str); 16] = [
    ("hdmi", "inputIconHdmi"),
    ("usb", "inputIconUsb"),
    ("apple-tv", "inputIconAppleTv"),
    ("computer", "inputIconComputer"),
    ("console", "inputIconConsole"),
    ("playstation", "inputIconPlaystation"),
    ("shield", "inputIconShield"),
    ("steam", "inputIconSteam"),
    ("streamer", "inputIconStreamer"),
    ("switch", "inputIconSwitch"),
    ("switch2", "inputIconSwitch2"),
    ("sony", "inputIconSony"),
    ("dvd", "inputIconDvd"),
    ("blu-ray", "inputIconBluRay"),
    ("disk", "inputIconDisk"),
    ("xbox", "inputIconXbox"),
];

pub const INPUT_NAME_LIMIT: usize = 40;

pub fn clean_input_name(name: &str) -> String {
    let clean: String = name.chars().filter(|c| !c.is_control()).collect();
    let clean: String = clean.trim().chars().take(INPUT_NAME_LIMIT).collect();
    clean.trim_end().into()
}

pub fn valid_app_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .split(['.', '_', '-'])
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric()))
}

pub fn demo_inventory() -> Inventory {
    let mut inventory = Inventory {
        apps: [
            ("com.webos.app.livetv", "Live TV"),
            ("netflix", "Netflix"),
            ("youtube.leanback.v4", "YouTube"),
            ("com.apple.appletv", "Apple TV"),
            ("com.disney.disneyplus-prod", "Disney+"),
            ("amazon", "Prime Video"),
            ("plex", "Plex"),
            ("spotify-beehive", "Spotify"),
            ("org.jellyfin.webos", "Jellyfin"),
            ("org.xbmc.kodi", "Kodi"),
            ("com.limelight.webos", "Moonlight"),
            ("org.webosbrew.hbchannel", "Homebrew Channel"),
            ("com.webos.app.browser", "Web Browser"),
            ("com.arte.tv", "ARTE"),
            ("de.zdf.app.zdfm3", "ZDF"),
            ("ard.mediathek", "Das Erste"),
            ("coupangplay", "Coupang Play"),
            ("com.frograms.watchaplay.webos", "Watcha Play"),
            ("pooq", "Wavve"),
            ("com.cmb.rainbowtv", "Rainbow TV"),
            ("com.lgtvod.kr.app", "LG TV VOD"),
            ("com.webos.app.igallery", "올레드 갤러리"),
            ("com.webos.app.roomconnect", "룸투룸 셰어"),
        ]
        .into_iter()
        .map(|(id, title)| App::new(id, title))
        .collect(),
        inputs: vec![
            Input {
                id: "com.webos.app.hdmi1".into(),
                title: "PlayStation 5".into(),
                port: "HDMI 1".into(),
                connected: Some(true),
                signal: None,
            },
            Input {
                id: "com.webos.app.hdmi2".into(),
                title: "Apple TV".into(),
                port: "HDMI 2".into(),
                connected: Some(true),
                signal: None,
            },
            Input {
                id: "com.webos.app.hdmi3".into(),
                title: "HDMI 3".into(),
                port: "HDMI 3".into(),
                connected: Some(false),
                signal: None,
            },
        ],
    };
    // Desktop-only artwork gallery. TV inventory is always read from services.
    for brand in crate::branding::BRANDS {
        if !inventory.apps.iter().any(|app| app.brand == brand.key) {
            inventory.apps.push(App::new(brand.ids[0], brand.title));
        }
    }
    inventory
}

/// Shared picker order for the TV and companion. None follows the TV.
pub const CLOCK_FORMATS: [(Option<bool>, &str); 3] = [
    (None, "stateAuto"),
    (Some(false), "hour12"),
    (Some(true), "hour24"),
];

/// Regions whose preferred hour cycle is 12-hour (`_preferred` `h`) in CLDR 49 `timeData`, sorted.
pub(crate) const TWELVE_HOUR_REGIONS: [&str; 99] = [
    "AE", "AG", "AL", "AS", "AU", "BB", "BD", "BH", "BM", "BN", "BO", "BS", "BT", "CA", "CO", "CR",
    "CU", "CY", "DJ", "DM", "DO", "DZ", "EC", "EG", "EH", "ER", "ET", "FJ", "FM", "GD", "GH", "GM",
    "GR", "GT", "GU", "GY", "HK", "HN", "IN", "IQ", "JM", "JO", "KH", "KI", "KN", "KP", "KR", "KW",
    "KY", "LB", "LC", "LR", "LS", "LY", "MH", "MO", "MP", "MR", "MW", "MX", "MY", "NA", "NI", "NZ",
    "OM", "PA", "PE", "PG", "PH", "PK", "PR", "PS", "PW", "QA", "SA", "SB", "SD", "SG", "SL", "SO",
    "SS", "SV", "SY", "SZ", "TC", "TD", "TN", "TO", "TT", "TW", "UM", "US", "VC", "VE", "VG", "VI",
    "VU", "WS", "YE",
];

fn locale_region(tag: &str) -> Option<&str> {
    let base = tag.split(['.', '@']).next()?;
    let mut subtags = base.split(['-', '_']);
    if subtags.next().is_none_or(str::is_empty) {
        return None;
    }
    subtags
        .take_while(|subtag| subtag.len() != 1)
        .find(|subtag| subtag.len() == 2 && subtag.bytes().all(|b| b.is_ascii_alphabetic()))
}

/// The clock format in the TV's `localeInfo` setting: webOS's own 12/24 choice, else the
/// region of the formatting locale (`FMT`, which can differ from the menu language), else
/// of the menu locale, whichever first names a region. None when neither does.
pub fn tv_hour_24(locale_info: &serde_json::Value) -> Option<bool> {
    match locale_info.get("clock").and_then(|clock| clock.as_str()) {
        Some("12") => return Some(false),
        Some("24") => return Some(true),
        _ => {}
    }
    let locales = locale_info.get("locales")?;
    let region = ["FMT", "UI"]
        .iter()
        .find_map(|key| locale_region(locales.get(key)?.as_str()?))?;
    Some(
        TWELVE_HOUR_REGIONS
            .binary_search(&region.to_ascii_uppercase().as_str())
            .is_err(),
    )
}
