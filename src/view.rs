//! Remote-first Liquid Glass surfaces in a logical 1920×1080 layout.
use crate::{
    i18n::Language,
    model::{App, BACKGROUNDS, Input, InputMode},
    renderer::{Color, Draw, TextStyle, WHITE},
    state::{
        APPS_COLUMNS, APPS_SECTION, Control, DRAWER_NAME_HEIGHT, DRAWER_TILE, DRAWER_TOP,
        HOME_NAME_GAP, HOME_NAME_HEIGHT, HOME_SECTION, HOME_TILE_HEIGHT, HomeRow, INPUTS_SECTION,
        KEYS, Overlay, Page, Rect, SETTINGS_MARGIN, SETTINGS_RIGHT, SETTINGS_WIDTH, SETTINGS_X,
        SYSTEM_SECTION, State, Subpage, TV_INPUT_ROW, Target, TextField, TvInput,
    },
    weather::Unit,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use time::OffsetDateTime;

const MAIN_TOP: f32 = 108.8;
const SETTINGS_GAP: f32 = 72.;
const SIDEBAR_WIDTH: f32 = SETTINGS_X - SETTINGS_MARGIN - SETTINGS_GAP;
pub(crate) const APP_CARD_RADIUS: f32 = 19.2;
/// Corner radius of a square icon as a share of its size.
const ICON_RADIUS: f32 = 0.225;
const COMPANION_BACKGROUND: u32 = 0x1b2023;

fn input_icon_width(name: &str, size: f32) -> f32 {
    size * match name {
        "input-sony" => 5. / 3.,
        "input-apple-tv" | "input-dvd" | "input-blu-ray" => 4. / 3.,
        "input-playstation" => 7. / 6.,
        _ => 1.,
    }
}

pub struct Assets {
    pub root: PathBuf,
    pub version: String,
    pub metrics: BTreeMap<String, crate::font_metrics::Advances>,
    pub artwork: crate::app_artwork::Service,
}
impl Assets {
    pub fn load(root: PathBuf, webos: bool) -> Result<Self, String> {
        let load = |file: &str| {
            std::fs::read(root.join(file))
                .map_err(|e| format!("Native assets are missing: {e}. Run pnpm assets."))
        };
        // Generated artwork may outlive a binary rebuild; version the running app, not the assets.
        let version = env!("CARGO_PKG_VERSION").to_owned();
        let metrics =
            serde_json::from_slice(&load("font-metrics.json")?).map_err(|e| e.to_string())?;
        Ok(Self {
            root,
            version,
            metrics,
            artwork: crate::app_artwork::Service::new(webos),
        })
    }
    fn path(&self, path: impl AsRef<Path>) -> String {
        self.root.join(path).to_string_lossy().into_owned()
    }

    fn background(&self, state: &State, id: &str) -> String {
        if let Some(item) = state.wallpapers.iter().find(|item| item.id == id) {
            return if !state.preferences.wallpaper_gradient {
                item.unshaded_image()
            } else if state.preferences.subtle_photo_gradient {
                item.subtle_image()
            } else {
                item.image()
            };
        }
        let id = if BACKGROUNDS.iter().any(|(known, _)| *known == id) {
            id
        } else {
            crate::model::DEFAULT_BACKGROUND
        };
        let suffix = if state.preferences.wallpaper_gradient {
            ""
        } else {
            "-plain"
        };
        self.path(format!("wallpapers/{id}{suffix}.jpg"))
    }

    pub(crate) fn width(&self, value: &str, style: TextStyle) -> f32 {
        let key = format!(
            "{}{}",
            if style.size >= 32. { "display-" } else { "" },
            style.weight
        );
        let advances = self.metrics.get(&key);
        let fallback = self.metrics.get(if style.weight >= 500 {
            "fallback-500"
        } else {
            "fallback-400"
        });
        value
            .chars()
            .map(|c| {
                (advances
                    .and_then(|a| a.get(&c))
                    .or_else(|| fallback.and_then(|a| a.get(&c)))
                    .copied()
                    .unwrap_or(if c == ' ' { 0.28 } else { 0.53 })
                    + style.tracking)
                    * style.size
            })
            .sum()
    }

    fn fit_text(&self, value: &str, mut style: TextStyle, width: f32) -> TextStyle {
        // Leave a pixel for floating-point differences from the renderer's
        // font advances. Re-measure if shrinking crosses the display-font
        // threshold at 32px, where a different optical font is selected.
        let available = width - 1.;
        for _ in 0..2 {
            let measured = self.width(value, style);
            if measured <= available {
                break;
            }
            style.size *= available / measured;
        }
        style
    }

    /// One line in `width`: shrink down to `min` px, then cut with an ellipsis.
    pub(crate) fn fit_line(
        &self,
        value: &str,
        style: TextStyle,
        width: f32,
        min: f32,
    ) -> (String, TextStyle) {
        let mut style = self.fit_text(value, style, width);
        if style.size >= min {
            return (value.into(), style);
        }
        style.size = min;
        let mut chars: Vec<char> = value.chars().collect();
        let mut line = value.to_owned();
        while !chars.is_empty() && self.width(&line, style) > width - 1. {
            chars.pop();
            line = format!("{}…", chars.iter().collect::<String>().trim_end());
        }
        (line, style)
    }

    fn lines(&self, value: &str, style: TextStyle, width: f32) -> usize {
        let key = format!(
            "{}{}",
            if style.size >= 32. { "display-" } else { "" },
            style.weight
        );
        let advances = self.metrics.get(&key);
        let fallback = self.metrics.get(if style.weight >= 500 {
            "fallback-500"
        } else {
            "fallback-400"
        });
        let advance = |c: char| {
            (advances
                .and_then(|a| a.get(&c))
                .or_else(|| fallback.and_then(|a| a.get(&c)))
                .copied()
                .unwrap_or(if c == ' ' { 0.28 } else { 0.53 })
                + style.tracking)
                * style.size
        };
        let mut lines = 1;
        let mut used = 0.;
        for word in value.split_inclusive(char::is_whitespace) {
            let w: f32 = word.chars().map(advance).sum();
            if used > 0. && used + w > width {
                lines += 1;
                used = 0.;
            }
            for c in word.chars() {
                if c == '\n' {
                    lines += 1;
                    used = 0.;
                    continue;
                }
                let w = advance(c);
                if used > 0. && used + w > width {
                    lines += 1;
                    used = 0.;
                }
                used += w;
            }
        }
        lines
    }
}

pub struct Scene {
    pub draw: Vec<Draw>,
    pub controls: Vec<Control>,
    pub modal: Option<Rect>,
    /// Draws and controls that stay left to right in a mirrored (Hebrew) layout:
    /// QR codes and the Latin on-screen keyboard.
    keep_ltr: Vec<(std::ops::Range<usize>, std::ops::Range<usize>)>,
}
impl Scene {
    fn glass(&mut self, rect: Rect, radius: f32) {
        self.draw.push(Draw::Glass(rect, radius, c(0x202020, 0.96)));
    }
    fn modal_surface(&mut self, rect: Rect, radius: f32) {
        self.draw.push(Draw::RoundedGradient(
            rect,
            radius,
            c(0x34383b, 1.),
            c(0x24282d, 1.),
        ));
    }
    pub(crate) fn new() -> Self {
        Self {
            draw: Vec::new(),
            controls: Vec::new(),
            modal: None,
            keep_ltr: Vec::new(),
        }
    }
    /// Keeps everything drawn since `draw`/`controls` out of RTL mirroring.
    fn keep_ltr(&mut self, draw: usize, controls: usize) {
        self.keep_ltr
            .push((draw..self.draw.len(), controls..self.controls.len()));
    }
    /// Mirrors the finished left-to-right layout for a right-to-left language.
    /// Positions flip around the screen's vertical axis; glyphs, logos and
    /// photos are not flipped. Start-aligned text becomes right-aligned and
    /// right-aligned text becomes start (left) aligned. Direction-bearing icons
    /// swap for their mirrored counterparts.
    pub(crate) fn mirror(&mut self) {
        let flip = Rect::mirror;
        let kept = |ranges: &[(std::ops::Range<usize>, std::ops::Range<usize>)],
                    index: usize,
                    controls: bool| {
            ranges.iter().any(|(draw, control)| {
                if controls {
                    control.contains(&index)
                } else {
                    draw.contains(&index)
                }
            })
        };
        for (index, draw) in self.draw.iter_mut().enumerate() {
            if kept(&self.keep_ltr, index, false) {
                continue;
            }
            match draw {
                Draw::Glass(rect, ..)
                | Draw::Shape(rect, ..)
                | Draw::RoundedGradient(rect, ..)
                | Draw::Shadow(rect, ..)
                | Draw::Image(_, rect, ..)
                | Draw::AppImage(_, rect, ..) => flip(rect),
                Draw::TintedImage(path, rect, ..) => {
                    flip(rect);
                    *path = mirrored_icon(path);
                }
                Draw::Text(_, rect, style, _, centered) => {
                    flip(rect);
                    if !*centered {
                        style.align_right = !style.align_right;
                    }
                }
                Draw::Clip(Some(rect)) => flip(rect),
                // Edge fades are vertical only.
                Draw::Clip(None) | Draw::EdgeFade(_) => {}
                Draw::Perspective(_) => {}
            }
        }
        for (index, control) in self.controls.iter_mut().enumerate() {
            if !kept(&self.keep_ltr, index, true) {
                flip(&mut control.rect);
            }
        }
        if let Some(modal) = &mut self.modal {
            flip(modal);
        }
    }
    fn shape(&mut self, rect: Rect, radius: f32, fill: Color) {
        self.draw.push(Draw::Shape(rect, radius, 0., fill));
    }
    fn border(&mut self, rect: Rect, radius: f32, width: f32, color: Color) {
        self.draw.push(Draw::Shape(rect, radius, width, color));
    }
    fn text(
        &mut self,
        text: impl Into<String>,
        rect: Rect,
        style: TextStyle,
        color: Color,
        center: bool,
    ) {
        self.draw
            .push(Draw::Text(text.into(), rect, style, color, center));
    }
    fn image(&mut self, path: String, rect: Rect, radius: f32, contain: bool) {
        self.draw.push(Draw::Image(path, rect, radius, contain));
    }
    fn icon(&mut self, assets: &Assets, name: &str, rect: Rect, color: Color) {
        // Wide device wordmarks need more room than square hardware symbols.
        // Contain preserves their proportions; trimmed meshes remove source padding.
        let width = input_icon_width(name, rect.w);
        let rect = Rect::new(rect.x + (rect.w - width) / 2., rect.y, width, rect.h);
        self.draw.push(Draw::TintedImage(
            assets.path(format!("ui-icons/{name}.lvec")),
            rect,
            0.,
            true,
            color,
        ));
    }
    fn control(&mut self, target: Target, rect: Rect, scrollable: bool) {
        self.controls.push(Control {
            target,
            rect,
            scrollable,
        });
    }
    fn ring(&mut self, rect: Rect, radius: f32) {
        self.border(rect.inset(-6.9), radius + 6.9, 3.7, c(0xffffff, 0.10));
        self.border(rect.inset(-3.2), radius + 3.2, 3.2, c(0xf0f0f0, 1.));
    }
    fn shadow(&mut self, rect: Rect, radius: f32, blur: f32, y: f32, alpha: f32) {
        self.draw.push(Draw::Shadow(
            Rect::new(rect.x, rect.y + y, rect.w, rect.h),
            radius,
            blur,
            c(0, alpha),
        ));
    }
    fn pill(&mut self, rect: Rect, focused: bool, selected: bool) {
        self.shadow(rect, rect.h / 2., 18., 4., 0.06);
        if focused {
            self.draw
                .push(Draw::Glass(rect, rect.h / 2., c(0xe5ebf0, 1.)));
            self.border(rect, rect.h / 2., 1.5, c(0xffffff, 0.7));
        } else {
            self.glass(rect, rect.h / 2.);
            let lift = if selected { 0.14 } else { 0.055 };
            self.shape(rect, rect.h / 2., c(0xffffff, lift));
        }
    }
    pub(crate) fn fade(&mut self, from: usize, alpha: f32, brightness: f32) {
        for draw in &mut self.draw[from..] {
            let apply = |color: &mut Color| {
                for channel in &mut color[..3] {
                    *channel *= brightness;
                }
                color[3] *= alpha;
            };
            match draw {
                Draw::Glass(_, _, color)
                | Draw::Shape(_, _, _, color)
                | Draw::Shadow(_, _, _, color)
                | Draw::Text(_, _, _, color, _)
                | Draw::TintedImage(_, _, _, _, color)
                | Draw::AppImage(_, _, _, color) => apply(color),
                Draw::RoundedGradient(_, _, a, b) => {
                    apply(a);
                    apply(b);
                }
                Draw::Image(path, rect, radius, contain) => {
                    *draw = Draw::TintedImage(
                        std::mem::take(path),
                        *rect,
                        *radius,
                        *contain,
                        [brightness, brightness, brightness, alpha],
                    );
                }
                Draw::Clip(_) | Draw::EdgeFade(_) => {}
                Draw::Perspective(_) => {}
            }
        }
    }
}

/// The strings a companion dialog shows around its QR code, as message keys.
struct Companion {
    title: &'static str,
    keep_open: &'static str,
    private: &'static str,
    error: &'static str,
    starting: &'static str,
}

fn wallpaper_upload(out: &mut Scene, state: &State, assets: &Assets) {
    companion(
        out,
        state,
        assets,
        state.wallpaper_upload.as_ref(),
        Companion {
            title: "uploadWallpaper",
            keep_open: "wallpaperUploadKeepOpen",
            private: "wallpaperUploadPrivate",
            error: "wallpaperUploadError",
            starting: "wallpaperUploadStarting",
        },
    );
}

/// A QR code and address for a page on the owner's phone or computer, with a Close button.
fn companion(
    out: &mut Scene,
    state: &State,
    assets: &Assets,
    session: Option<&Result<crate::companion::Session, String>>,
    strings: Companion,
) {
    let language = state.preferences.language;
    let panel = Rect::new(520., 144., 880., 816.);
    out.modal = Some(panel);
    out.shadow(panel, 24., 40., 12., 0.3);
    out.shape(panel, 24., c(COMPANION_BACKGROUND, 1.));
    out.text(
        language.t(strings.title),
        Rect::new(584., 198., 752., 48.),
        text(32., 550, -0.02),
        WHITE,
        true,
    );
    out.text(
        language.t("wallpaperUploadHint"),
        Rect::new(604., 264., 712., 32.),
        text(19., 400, 0.).leading(1.5),
        c(0xffffff, 0.65),
        true,
    );
    match session {
        Some(Ok(session)) => {
            let scale = (336. / (session.qr_size + 8) as f32).floor();
            let size = (session.qr_size + 8) as f32 * scale;
            let x = (1920. - size) / 2.;
            let y = 310.;
            // Invert the normal QR polarity to blend into the dark modal, while
            // retaining a high-contrast foreground and the full quiet zone.
            let background = c(COMPANION_BACKGROUND, 1.);
            let modules = c(0xf5f4ef, 1.);
            // A mirrored QR code may not scan.
            let (qr_draw, qr_controls) = (out.draw.len(), out.controls.len());
            out.shape(Rect::new(x, y, size, size), 0., background);
            for row in 0..session.qr_size {
                // Merge contiguous modules so QR rendering stays a few hundred quads.
                let mut column = 0;
                while column < session.qr_size {
                    let mark_start = (session.qr_size - 11) / 2;
                    let in_mark = (mark_start..mark_start + 11).contains(&row)
                        && (mark_start..mark_start + 11).contains(&column);
                    if in_mark {
                        column += 1;
                        continue;
                    }
                    if !session.qr[(row * session.qr_size + column) as usize] {
                        column += 1;
                        continue;
                    }
                    let start = column;
                    while column < session.qr_size {
                        let in_mark = (mark_start..mark_start + 11).contains(&row)
                            && (mark_start..mark_start + 11).contains(&column);
                        if in_mark || !session.qr[(row * session.qr_size + column) as usize] {
                            break;
                        }
                        column += 1;
                    }
                    out.shape(
                        Rect::new(
                            x + (start + 4) as f32 * scale,
                            y + (row + 4) as f32 * scale,
                            (column - start) as f32 * scale,
                            scale,
                        ),
                        0.,
                        modules,
                    );
                }
            }
            out.keep_ltr(qr_draw, qr_controls);
            let mark_start = (session.qr_size - 11) / 2;
            let mark_plate = Rect::new(
                x + (mark_start + 4) as f32 * scale,
                y + (mark_start + 4) as f32 * scale,
                11. * scale,
                11. * scale,
            );
            out.shape(mark_plate, 1.1 * scale, background);
            let mark = Rect::new(
                mark_plate.x + 1.25 * scale,
                mark_plate.y + 1.25 * scale,
                8.5 * scale,
                8.5 * scale,
            );
            out.icon(assets, "luma-mark", mark, WHITE);
            out.text(
                language.t("wallpaperUploadBrowser"),
                Rect::new(604., 670., 712., 32.),
                text(19., 400, 0.).leading(1.5),
                c(0xffffff, 0.65),
                true,
            );
            // A fragment (the pairing PIN) is for the QR code only.
            let display_url = session
                .url
                .split('#')
                .next()
                .unwrap_or_default()
                .trim_end_matches('/');
            out.text(
                display_url,
                Rect::new(568., 716., 784., 36.),
                assets.fit_text(display_url, text(26., 600, 0.), 784.),
                WHITE,
                true,
            );
            out.text(
                language.t(strings.keep_open),
                Rect::new(604., 766., 712., 52.),
                text(16., 400, 0.).leading(1.4),
                c(0xffffff, 0.75),
                true,
            );
            out.text(
                language.t(strings.private),
                Rect::new(604., 820., 712., 22.),
                text(15., 400, 0.),
                c(0xffffff, 0.5),
                true,
            );
        }
        result => {
            let key = if result.is_some() {
                strings.error
            } else {
                strings.starting
            };
            out.text(
                language.t(key),
                Rect::new(604., 470., 712., 90.),
                text(22., 450, 0.).leading(1.5),
                c(0xffffff, 0.75),
                true,
            );
        }
    }
    let close = Rect::new(812., 862., 296., 56.);
    out.pill(close, state.focus == Target::CloseDialog, false);
    out.text(
        language.t("close"),
        Rect::new(close.x, close.y + 15., close.w, 28.),
        text(20., 550, 0.),
        c(0x171c20, 1.),
        true,
    );
    out.control(Target::CloseDialog, close, false);
}

pub(crate) fn c(rgb: u32, alpha: f32) -> Color {
    [
        ((rgb >> 16) & 255) as f32 / 255.,
        ((rgb >> 8) & 255) as f32 / 255.,
        (rgb & 255) as f32 / 255.,
        alpha,
    ]
}
fn text(size: f32, weight: u16, tracking: f32) -> TextStyle {
    TextStyle::new(size).weight(weight).tracking(tracking)
}

/// Arrows and chevrons that point along the reading direction.
fn mirrored_icon(path: &str) -> String {
    for (from, to) in [
        ("ui-icons/right.lvec", "ui-icons/chevron-left.lvec"),
        ("ui-icons/chevron-left.lvec", "ui-icons/right.lvec"),
        ("ui-icons/arrow.lvec", "ui-icons/left.lvec"),
        ("ui-icons/left.lvec", "ui-icons/arrow.lvec"),
    ] {
        if let Some(prefix) = path.strip_suffix(from) {
            return format!("{prefix}{to}");
        }
    }
    path.to_owned()
}

pub fn scene(state: &State, assets: &Assets, now: OffsetDateTime) -> Scene {
    let mut out = scene_ltr(state, assets, now, false);
    if state.layout_rtl() {
        out.mirror();
    }
    out
}

/// The switcher owns its controls and optional clock. Preserve the underlying
/// page and focus for Back without drawing a second carousel on Home.
pub(crate) fn switcher_backdrop(state: &State, assets: &Assets, now: OffsetDateTime) -> Vec<Draw> {
    let mut out = scene_ltr(state, assets, now, true);
    if state.layout_rtl() {
        out.mirror();
    }
    out.shape(Rect::new(0., 0., 1920., 1080.), 0., c(0x000000, 0.30));
    out.draw
}

fn scene_ltr(state: &State, assets: &Assets, now: OffsetDateTime, behind_switcher: bool) -> Scene {
    let mut out = Scene::new();
    if let Some((previous, start)) = &state.previous_background {
        out.image(
            assets.background(state, previous),
            Rect::new(0., 0., 1920., 1080.),
            0.,
            false,
        );
        let alpha = (start.elapsed().as_secs_f32() / state.background_fade).min(1.);
        out.draw.push(Draw::TintedImage(
            assets.background(state, &state.preferences.background),
            Rect::new(0., 0., 1920., 1080.),
            0.,
            false,
            [1., 1., 1., alpha],
        ));
    } else {
        out.image(
            assets.background(state, &state.preferences.background),
            Rect::new(0., 0., 1920., 1080.),
            0.,
            false,
        );
    }
    let viewport = state.content_viewport();
    let main_bottom = viewport.y + viewport.h;
    if state.page == Page::Home {
        out.draw.push(Draw::Clip(Some(viewport)));
    }
    match state.page {
        Page::Home if behind_switcher && state.overlay.is_none() => {
            home_clock(&mut out, state, assets, now)
        }
        Page::Home => home(&mut out, state, assets, now),
        Page::Apps => library(&mut out, state, assets, now),
        Page::Settings => settings(&mut out, state, assets),
    }
    if let Some(error) = &state.error
        && !state.inventory.apps.is_empty()
        && !out
            .controls
            .iter()
            .any(|control| control.target == Target::Retry)
    {
        let rect = Rect::new(84., main_bottom - 66., 1752., 54.);
        out.shape(rect, 11.2, c(0xad7c3e, 0.07));
        out.border(rect, 11.2, 1., c(0xedc596, 0.19));
        out.icon(
            assets,
            "alert",
            Rect::new(104., rect.y + 18., 18., 18.),
            c(0xf3ddbd, 1.),
        );
        out.text(
            error,
            Rect::new(138., rect.y + 16., 1500., 35.),
            text(14.4, 400, 0.),
            c(0xf3ddbd, 1.),
            false,
        );
        let retry = Rect::new(1720., rect.y + 8., 96., 38.);
        out.text(
            state.preferences.language.t("retry"),
            Rect::new(retry.x, retry.y + 10., retry.w, 20.),
            text(14.4, 500, 0.),
            c(0xf3ddbd, 1.),
            true,
        );
        if state.focus == Target::Retry {
            out.border(retry, 6.4, 2., WHITE);
        }
        out.control(Target::Retry, retry, false);
    }
    out.draw.push(Draw::EdgeFade(None));
    out.draw.push(Draw::Clip(None));
    if !behind_switcher || state.overlay.is_some() {
        let start = out.draw.len();
        header(&mut out, state, assets, now);
        if state.quiet_hidden() > 0. {
            out.fade(start, 1. - state.quiet_hidden(), 1.);
        }
    }
    if matches!(state.overlay, Some(Overlay::Inputs | Overlay::Settings)) {
        corner_menu(&mut out, state, assets);
    }
    if let Some(
        overlay @ (Overlay::Options { .. }
        | Overlay::MapperReset { .. }
        | Overlay::Delete { .. }
        | Overlay::BackgroundOptions { .. }
        | Overlay::BackgroundDelete { .. }
        | Overlay::Keyboard
        | Overlay::WallpaperUpload),
    ) = &state.overlay
    {
        let anchor = match overlay {
            Overlay::BackgroundOptions { id, .. } => out.controls.iter()
                .find(|control| matches!(control.target, Target::Background(index) if state.background_id(index) == Some(id.as_str())))
                .map(|control| Rect::new(control.rect.x, control.rect.y, control.rect.w, 202.5)),
            Overlay::Options { id, .. } => out
                .controls
                .iter()
                .find(|control| control.target == Target::App(id.clone()) || control.target == Target::RowApp(id.clone()))
                .map(|control| control.rect),
            _ => None,
        };
        out.controls.clear();
        let start = out.draw.len();
        out.shape(Rect::new(0., 0., 1920., 1080.), 0., c(0x000000, 0.72));
        if matches!(
            overlay,
            Overlay::Options { .. } | Overlay::BackgroundOptions { .. }
        ) && let Some(opened) = state.panel_started
        {
            // The lifted card stays opaque while the backdrop and popup fade.
            // Fading it over its dimmed parent copy causes a brightness dip.
            out.fade(start, (opened.elapsed().as_secs_f32() / 0.12).min(1.), 1.);
        }
        match overlay {
            Overlay::MapperReset { .. } => destructive_confirmation(
                &mut out,
                state,
                assets,
                state.preferences.language.t("mapperResetHint"),
                "",
                "webWidgetReset",
                false,
            ),
            Overlay::Options { id, .. } | Overlay::BackgroundOptions { id, .. } => {
                options(&mut out, state, assets, id, anchor)
            }
            Overlay::Delete { id, .. } | Overlay::BackgroundDelete { id, .. } => {
                delete_confirmation(&mut out, state, assets, id)
            }
            Overlay::Keyboard => keyboard(&mut out, state, assets),
            Overlay::WallpaperUpload => wallpaper_upload(&mut out, state, assets),
            Overlay::SystemKeyboard
            | Overlay::HardwareKeyboard
            | Overlay::Inputs
            | Overlay::Settings => {}
        }
        if !matches!(
            overlay,
            Overlay::Options { .. } | Overlay::BackgroundOptions { .. }
        ) && let Some(opened) = state.panel_started
        {
            out.fade(start, (opened.elapsed().as_secs_f32() / 0.12).min(1.), 1.);
        }
    }
    // Discovery owns input until the helper reports a key, cancellation or timeout.
    if state.overlay.is_none() && state.remote_page() && state.buttons.listening() {
        mapper_prompt(&mut out, state, assets);
    }
    if let Some((notice, _)) = &state.notice {
        toast(&mut out, state, assets, notice);
    }
    if state.dim_alpha() > 0. {
        out.shape(
            Rect::new(0., 0., 1920., 1080.),
            0.,
            c(0x000000, state.dim_alpha()),
        );
    }
    out
}

/// The page title, the clock away from Home, and two round buttons at the top right.
fn header(out: &mut Scene, state: &State, assets: &Assets, now: OffsetDateTime) {
    let language = state.preferences.language;
    const SIZE: f32 = 56.;
    let mut x = SETTINGS_RIGHT - SIZE;
    let mut buttons = vec![(Target::SettingsMenu, "settings")];
    if state.first_input_target() == Target::InputsMenu {
        buttons.push((Target::InputsMenu, "input-hdmi"));
    }
    for (target, icon) in buttons {
        let rect = Rect::new(x, 48., SIZE, SIZE);
        let focused = state.focus == target;
        if focused {
            out.shape(rect, SIZE / 2., c(0xe5ebf0, 1.));
        } else {
            out.shape(rect, SIZE / 2., c(0xffffff, 0.08));
        }
        out.icon(
            assets,
            icon,
            rect.inset(16.),
            if focused {
                c(0x202020, 1.)
            } else {
                c(0xffffff, 0.82)
            },
        );
        out.control(target, rect, false);
        x -= SIZE + 16.;
    }
    if state.page == Page::Home {
        return;
    }
    out.text(
        language.t(if state.page == Page::Apps {
            "apps"
        } else {
            "settings"
        }),
        Rect::new(SETTINGS_MARGIN, 52., 900., 50.),
        text(38., 600, -0.02).leading(1.2),
        WHITE,
        false,
    );
    if !state.hide_header_clock() {
        out.text(
            language.clock(now, state.hour_24_clock(), false),
            Rect::new(x + SIZE - 324., 62., 300., 32.),
            text(24., 500, -0.01).right(),
            c(0xffffff, 0.82),
            false,
        );
    }
}

fn corner_menu(out: &mut Scene, state: &State, assets: &Assets) {
    let language = state.preferences.language;
    if matches!(state.overlay, Some(Overlay::Settings)) {
        // Independent floating controls, not nested glass inside a glass panel.
        let shortcuts = state.control_center_targets();
        let columns = crate::state::CONTROL_CENTER_COLUMNS;
        let tile_columns = crate::state::CONTROL_CENTER_TILE_COLUMNS;
        let cell = crate::state::CONTROL_CENTER_CELL;
        let gap = crate::state::CONTROL_CENTER_GAP;
        let pitch = cell + gap;
        let width = columns as f32 * pitch - gap;
        let count = shortcuts.len();
        let rows = count.div_ceil(tile_columns);
        let panel = Rect::new(1836. - width, 132., width, rows as f32 * pitch - gap);
        out.controls.clear();
        out.modal = Some(panel);
        for (index, target) in shortcuts.into_iter().enumerate() {
            let row_items = (count - index / tile_columns * tile_columns).min(tile_columns);
            let column = columns - row_items + index % tile_columns;
            let rect = Rect::new(
                panel.x + column as f32 * pitch,
                panel.y + (index / tile_columns) as f32 * pitch,
                cell,
                cell,
            );
            let focused = state.focus == target;
            out.shadow(rect, cell / 2., 24., 8., 0.24);
            out.draw.push(Draw::Glass(
                rect,
                cell / 2.,
                c(if focused { 0xe5ebf0 } else { 0x202020 }, 0.96),
            ));
            if !focused {
                out.shape(rect, cell / 2., c(0xffffff, 0.08));
            }
            let foreground = if focused { c(0x000000, 1.) } else { WHITE };
            let (icon, size) = match target {
                // The Luma source has more optical padding than the line icons.
                Target::LumaSettings => ("luma-mono", 56.),
                Target::TvSettings => ("settings", 40.),
                _ => unreachable!(),
            };
            out.icon(
                assets,
                icon,
                Rect::new(
                    rect.x + (cell - size) / 2.,
                    rect.y + (cell - size) / 2.,
                    size,
                    size,
                ),
                foreground,
            );
            out.control(target, rect, false);
        }
        return;
    }
    let entries: Vec<_> = state
        .inventory
        .inputs
        .iter()
        .filter(|input| state.preferences.input_visible(input))
        .map(|input| {
            (
                Target::Input(input.id.clone()),
                state.preferences.input_title(input).to_owned(),
                input_icon_asset(state, input),
                input_status_color(input),
            )
        })
        .collect();
    let panel = Rect::new(
        SETTINGS_RIGHT - 480.,
        128.,
        480.,
        (entries.len().max(1) as f32 * 76. + 24.).min(900.),
    );
    out.controls.clear();
    out.modal = Some(panel);
    out.shadow(panel, 28., 36., 14., 0.3);
    out.shape(panel, 28., c(0x1b1c20, 0.97));
    out.draw.push(Draw::Clip(Some(panel)));
    if entries.is_empty() {
        out.text(
            language.t("noInputs"),
            Rect::new(panel.x + 24., panel.y + 30., panel.w - 48., 36.),
            text(22., 500, 0.),
            WHITE,
            true,
        );
    }
    for (index, (target, label, icon, status_color)) in entries.into_iter().enumerate() {
        let rect = Rect::new(
            panel.x + 12.,
            panel.y + 12. + index as f32 * 76.,
            panel.w - 24.,
            68.,
        );
        if state.focus == target {
            out.shape(rect, 18., c(0xffffff, 0.20));
            out.border(rect, 18., 2., c(0xffffff, 0.7));
        }
        out.icon(
            assets,
            &icon,
            Rect::new(rect.x + 18., rect.y + 16., 36., 36.),
            WHITE,
        );
        let (label, style) = assets.fit_line(&label, text(23., 550, -0.02), rect.w - 112., 18.);
        out.text(
            label,
            Rect::new(rect.x + 72., rect.y + 20., rect.w - 112., 32.),
            style,
            WHITE,
            false,
        );
        out.shape(
            Rect::new(rect.x + rect.w - 28., rect.y + 29., 10., 10.),
            5.,
            c(status_color, 1.),
        );
        out.control(target, rect, false);
    }
    out.draw.push(Draw::Clip(None));
}

/// An app name centred under its square icon.
fn icon_label(assets: &Assets, app: &App, rect: Rect, focused: bool) -> Draw {
    let width = rect.w + 28.;
    let size = if rect.w >= 200. { 23. } else { 19. };
    let (label, style) = assets.fit_line(&app.title, text(size, 500, -0.01), width, size);
    Draw::Text(
        label,
        Rect::new(
            rect.x - 14.,
            rect.y + rect.h + HOME_NAME_GAP,
            width,
            HOME_NAME_HEIGHT.max(DRAWER_NAME_HEIGHT),
        ),
        style,
        c(0xffffff, if focused { 1. } else { 0.72 }),
        true,
    )
}

/// Prepare the names of the first four rows before the list opens.
pub fn initial_drawer_labels(state: &State, assets: &Assets) -> Vec<Draw> {
    if !state.preferences.show_app_names {
        return Vec::new();
    }
    state
        .drawer_apps()
        .into_iter()
        .take(4 * APPS_COLUMNS)
        .map(|app| {
            icon_label(
                assets,
                app,
                Rect::new(0., 0., DRAWER_TILE, DRAWER_TILE),
                false,
            )
        })
        .collect()
}

/// The app options menu's labels and icons, for idle preparation. Text runs are cached by
/// layout size, not position, so these serve the menu beside any card.
pub fn options_menu_draws(state: &State, assets: &Assets) -> Vec<Draw> {
    let language = state.preferences.language;
    let mut out = Scene::new();
    let label_style = text(20.8, 600, -0.02);
    let label_height = label_style.size * label_style.line_height;
    for key in [
        "open",
        "removeFavorite",
        "addFavorite",
        "removeRow",
        "addRow",
        "showApp",
        "hideApp",
        "move",
        "deleteApp",
    ] {
        out.text(
            language.t(key),
            Rect::new(0., 0., 520. - 32. - 88., label_height),
            label_style,
            WHITE,
            false,
        );
    }
    for icon in [
        "arrow",
        "heart",
        "heart-filled",
        "house",
        "eye",
        "eye-off",
        "left",
        "circle-minus",
    ] {
        out.icon(assets, icon, Rect::new(0., 0., 21.6, 21.6), WHITE);
    }
    out.draw
}

/// Returns whether the card is focused (see batch_cards).
fn tile(
    out: &mut Scene,
    state: &State,
    assets: &Assets,
    app: &App,
    rect: Rect,
    row: Option<HomeRow>,
) -> bool {
    let square = rect.w == rect.h;
    let target = row.map_or_else(
        || Target::App(app.id.clone()),
        |row| State::home_target(row, &app.id),
    );
    out.control(target.clone(), rect, true);
    let viewport = row.map_or_else(|| state.content_viewport(), |row| state.strip_viewport(row));
    let top = if row.is_some() || state.page == Page::Apps {
        0.
    } else {
        MAIN_TOP
    };
    let radius = if square {
        rect.w * ICON_RADIUS
    } else {
        APP_CARD_RADIUS
    };
    if rect.y + rect.h < top
        || rect.y > viewport.y + viewport.h
        || rect.x + rect.w + 40. < viewport.x
        || rect.x - 40. > viewport.x + viewport.w
    {
        return false;
    }
    let start = out.draw.len();
    let focused = state.focus == target;
    out.shadow(
        rect,
        radius,
        if focused { 34. } else { 22. },
        if focused { 14. } else { 9. },
        if focused { 0.4 } else { 0.165 },
    );
    let favorite_color = app_face(out, assets, app, rect, state.preferences.language, radius);
    if !square
        && state
            .preferences
            .favorites(&state.inventory.apps)
            .contains(&app.id)
    {
        favorite_badge(out, assets, rect, favorite_color);
    }
    if state.moving.as_ref() == Some(&app.id) {
        let indicator = Rect::new(
            rect.x + rect.w / 2. - 37.6,
            rect.y + rect.h - 33.6,
            75.2,
            24.,
        );
        out.shape(indicator, 16., c(0x101318, 0.79));
        let arrow_size = 16.;
        let arrow_padding = 14.;
        out.icon(
            assets,
            "left",
            Rect::new(
                indicator.x + arrow_padding,
                indicator.y + (indicator.h - arrow_size) / 2.,
                arrow_size,
                arrow_size,
            ),
            c(0xededed, 1.),
        );
        out.icon(
            assets,
            "arrow",
            Rect::new(
                indicator.x + indicator.w - arrow_padding - arrow_size,
                indicator.y + (indicator.h - arrow_size) / 2.,
                arrow_size,
                arrow_size,
            ),
            c(0xededed, 1.),
        );
    }
    if focused {
        out.ring(rect, radius);
    }
    if square && state.preferences.show_app_names {
        out.draw.push(icon_label(assets, app, rect, focused));
    }
    if state.pressed.as_ref() == Some(&target) {
        out.fade(start, 1., 0.85);
    }
    if state.moving.is_some() && state.moving.as_ref() != Some(&app.id) {
        out.fade(start, 0.48, 1.);
    }
    focused
}

/// Reorders consecutive cards' draws (start, end, focused) so equal draws become one GPU
/// batch: unfocused cards' shadows first, then everything else in order, then their 1-px
/// edge borders, then their logos and text (another GPU program; switching costs more
/// than drawing on TV drivers). Logos and text lie inside their own card. An unfocused shadow reaches 22 px past its card and the 1-px border stays
/// inside it, while cards are 26.4 px apart: neither touches another card, so only the
/// order of overlapping shadows in the gaps changes. A focused card stays as it is.
fn batch_cards(draw: &mut Vec<Draw>, cards: &[(usize, usize, bool)]) {
    let (Some(first), Some(last)) = (cards.first(), cards.last()) else {
        return;
    };
    let (begin, end) = (first.0, last.1);
    if cards.windows(2).any(|pair| pair[0].1 != pair[1].0) {
        return;
    }
    let mut items = draw.drain(begin..end);
    let mut shadows = Vec::new();
    let mut body = Vec::new();
    let mut borders = Vec::new();
    let mut overlays = Vec::new();
    for &(start, stop, focused) in cards {
        let mut border_taken = focused;
        for (offset, command) in items.by_ref().take(stop - start).enumerate() {
            match &command {
                Draw::Shadow(..) if !focused && offset == 0 => shadows.push(command),
                Draw::Shape(_, _, width, _) if !border_taken && *width == 1. => {
                    border_taken = true;
                    borders.push(command);
                }
                Draw::Image(path, ..) | Draw::TintedImage(path, ..)
                    if !focused && path.ends_with(".lvec") =>
                {
                    overlays.push(command);
                }
                Draw::Text(..) if !focused => overlays.push(command),
                _ => body.push(command),
            }
        }
    }
    drop(items);
    draw.splice(
        begin..begin,
        shadows
            .into_iter()
            .chain(body)
            .chain(borders)
            .chain(overlays),
    );
}

fn favorite_badge(out: &mut Scene, assets: &Assets, card: Rect, color: Color) {
    let icon = Rect::new(card.x + card.w - 27.2, card.y + 11.2, 16., 16.);
    out.icon(assets, "heart-filled", icon, color);
}

/// Shared card artwork for Home, Apps and Recents. Curated vectors always take
/// precedence over installed artwork, with the same relative logo proportions.
pub(crate) fn app_face(
    out: &mut Scene,
    assets: &Assets,
    app: &App,
    rect: Rect,
    language: Language,
    radius: f32,
) -> Color {
    app_face_inset(out, assets, app, rect, language, radius, rect)
}

/// The card surface extends under its neighbor. Center its artwork on the exposed part.
pub(crate) fn app_face_inset(
    out: &mut Scene,
    assets: &Assets,
    app: &App,
    rect: Rect,
    language: Language,
    radius: f32,
    visible: Rect,
) -> Color {
    let logo = crate::branding::for_key(&app.brand);
    let artwork = logo
        .is_none()
        .then(|| {
            app.icon
                .as_ref()
                .and_then(|source| assets.artwork.get(source))
        })
        .flatten();
    // The heart's centre is 19.2px below the top, outside the inset installed icon.
    // Bundled and generic surfaces are dark, so their badge remains white.
    let favorite_color = if artwork
        .as_ref()
        .is_some_and(|image| image.dark_badge(19.2 / rect.h))
    {
        c(0x000000, 1.)
    } else {
        c(0xffffff, 1.)
    };
    let installed = artwork.is_some();
    if let Some(image) = artwork {
        out.draw.push(Draw::AppImage(image, rect, radius, [1.; 4]));
    } else {
        out.image(
            assets.path(format!("surfaces/{}.png", app.brand)),
            rect,
            radius,
            false,
        );
    }
    out.border(rect, radius, 1., c(0xffffff, 0.063));
    if let Some(brand) = logo {
        let (ratio, height) = brand.artwork_size();
        let square = rect.w == rect.h;
        // On a square the logo's width decides, with a margin that matches installed icons.
        let (ratio, height) = if square {
            (ratio.max(0.66), rect.h * 0.62)
        } else {
            (ratio, height * rect.h / HOME_TILE_HEIGHT)
        };
        let mut logo_rect = Rect::new(
            rect.x + rect.w * (1. - ratio) / 2.,
            rect.y + (rect.h - height) / 2.,
            rect.w * ratio,
            height,
        );
        if visible.w < rect.w {
            // Ease into the full logo inset as the next card covers 8% of this face.
            let overlap = ((rect.w - visible.w) / (rect.w * 0.08)).min(1.);
            logo_rect.w = logo_rect.w.min(visible.w * (1. - 0.26 * overlap));
            logo_rect.x = visible.center().0 - logo_rect.w / 2.;
        }
        out.image(
            assets.path(format!("logos/{}.lvec", app.brand)),
            logo_rect,
            0.,
            true,
        );
    } else if !installed {
        brand_mark(out, assets, app, visible, language);
    }
    favorite_color
}

/// The name stands under a square icon, so its face shows only a symbol.
fn square_mark(out: &mut Scene, assets: &Assets, app: &App, rect: Rect) {
    let (icon, color) = match app.brand.as_str() {
        "plex" => {
            let size = rect.h * 0.62;
            out.text(
                "x",
                Rect::new(rect.x, rect.center().1 - size * 0.62, rect.w, size * 1.1),
                text(size, 800, 0.).leading(1.),
                c(0xe6aa25, 1.),
                true,
            );
            return;
        }
        "spotify" => ("spotify", c(0x5ae08c, 1.)),
        "kodi" => ("kodi", WHITE),
        "live-tv" => ("tv", WHITE),
        "homebrew" => ("coffee", WHITE),
        "browser" => ("globe", WHITE),
        "moonlight" => ("moonlight", WHITE),
        "gaming" => ("gaming", WHITE),
        _ => ("generic", WHITE),
    };
    out.icon(assets, icon, rect.inset(rect.w * 0.27), color);
}

fn brand_mark(out: &mut Scene, assets: &Assets, app: &App, rect: Rect, language: Language) {
    if rect.w == rect.h {
        square_mark(out, assets, app, rect);
        return;
    }
    let scale = rect.h / HOME_TILE_HEIGHT;
    let rect = Rect::new(
        rect.x / scale,
        rect.y / scale,
        rect.w / scale,
        rect.h / scale,
    );
    let start = out.draw.len();
    let (cx, cy) = rect.center();
    match app.brand.as_str() {
        "plex" => {
            out.text(
                "ple",
                Rect::new(cx - 63., cy - 35.2, 130., 70.4),
                text(70.4, 650, -0.08).leading(1.),
                WHITE,
                false,
            );
            out.text(
                "x",
                Rect::new(cx + 20., cy - 35.2, 60., 70.4),
                text(70.4, 800, -0.08).leading(1.),
                c(0xe6aa25, 1.),
                false,
            );
        }
        "spotify" => {
            out.icon(
                assets,
                "spotify",
                Rect::new(cx - 77., cy - 20., 40., 40.),
                c(0x5ae08c, 1.),
            );
            out.text(
                "Spotify",
                Rect::new(cx - 29., cy - 14.4, 120., 36.),
                text(28.8, 650, -0.04).leading(1.),
                c(0x5ae08c, 1.),
                false,
            );
        }
        "kodi" => {
            out.icon(
                assets,
                "kodi",
                Rect::new(cx - 76., cy - 22.5, 45., 45.),
                WHITE,
            );
            out.text(
                "kodi",
                Rect::new(cx - 18., cy - 24.8, 130., 60.),
                text(49.6, 350, -0.04).leading(1.),
                WHITE,
                false,
            );
        }
        brand => {
            let (icon, label) = match brand {
                "live-tv" => ("tv", language.t("liveTV")),
                "homebrew" => ("coffee", language.t("homebrew")),
                "browser" => ("globe", language.t("browser")),
                "moonlight" => ("moonlight", "Moonlight"),
                "gaming" => ("gaming", app.title.as_str()),
                _ => ("generic", app.title.as_str()),
            };
            let font = if brand == "generic" {
                text(18.4, 500, -0.035).leading(1.35)
            } else {
                text(24., 500, -0.035).leading(1.2)
            };
            let w = (assets.width(label, font) + 54.4).min(rect.w - 32.);
            let label_w = rect.w - 54.4 - 32.;
            let label_h =
                (assets.lines(label, font, label_w) as f32 * font.size * font.line_height)
                    .min(rect.h - 32.);
            out.icon(
                assets,
                icon,
                Rect::new(cx - w / 2., cy - 20.8, 41.6, 41.6),
                WHITE,
            );
            out.text(
                label,
                Rect::new(cx - w / 2. + 54.4, cy - label_h / 2., label_w, label_h),
                font,
                WHITE,
                false,
            );
        }
    }
    if scale != 1. {
        for draw in &mut out.draw[start..] {
            let rect = match draw {
                Draw::Text(_, rect, style, _, _) => {
                    style.size *= scale;
                    rect
                }
                Draw::TintedImage(_, rect, _, _, _) => rect,
                _ => continue,
            };
            *rect = Rect::new(
                rect.x * scale,
                rect.y * scale,
                rect.w * scale,
                rect.h * scale,
            );
        }
    }
}

fn home(out: &mut Scene, state: &State, assets: &Assets, now: OffsetDateTime) {
    let drawer = state.drawer_progress();
    let start = out.draw.len();
    home_clock(out, state, assets, now);
    out.fade(start, 1. - drawer, 1.);
    let start = out.draw.len();
    home_rows(out, state, assets);
    let shown = (1. - drawer) * (1. - state.quiet_hidden());
    if shown <= 0. {
        out.draw.truncate(start);
    } else if shown < 1. {
        out.fade(start, shown, 1.);
    }
    if drawer > 0. {
        // The closing app list is only decoration.
        let controls = out.controls.len();
        library_grid(out, state, assets);
        out.controls.truncate(controls);
    }
}

/// The large clock with date and weather. It moves a few pixels every minute.
fn home_clock(out: &mut Scene, state: &State, assets: &Assets, now: OffsetDateTime) {
    let preferences = &state.preferences;
    let language = preferences.language;
    let (dx, dy) = State::clock_shift(now.unix_timestamp() / 60);
    let (x, mut y) = (SETTINGS_MARGIN + dx, 60. + dy);
    // Above everything a moving scroll clip may still hold.
    out.draw.push(Draw::Clip(None));
    if !state.hide_header_clock() {
        out.text(
            language.clock(now, state.hour_24_clock(), preferences.show_seconds),
            Rect::new(x - 5., y, 1100., 136.),
            text(124., 500, -0.035).leading(1.08),
            WHITE,
            false,
        );
    }
    y += 146.;
    let style = text(29., 450, -0.01).leading(1.3);
    let mut left = x;
    if preferences.show_date {
        let date = preferences.date_format.format(language, now);
        let width = assets.width(&date, style).ceil() + 4.;
        out.text(
            &date,
            Rect::new(left, y, width + 8., 40.),
            style,
            c(0xffffff, 0.85),
            false,
        );
        left += width + 36.;
    }
    if !preferences.show_weather {
        return;
    }
    let Some(location) = &preferences.weather_location else {
        if state.quiet_hidden() > 0. {
            return;
        }
        let label = language.t("configureWeather");
        let width = assets.width(label, text(20., 500, 0.)).ceil() + 74.;
        let rect = Rect::new(left, y - 6., width, 48.);
        let focused = state.focus == Target::WeatherConfigure;
        let color = if focused {
            c(0x202020, 1.)
        } else {
            c(0xffffff, 0.82)
        };
        out.shape(
            rect,
            24.,
            if focused {
                c(0xe5ebf0, 1.)
            } else {
                c(0xffffff, 0.08)
            },
        );
        out.icon(
            assets,
            "weather-partly-cloudy",
            Rect::new(rect.x + 18., rect.y + 12., 24., 24.),
            color,
        );
        out.text(
            label,
            Rect::new(rect.x + 52., rect.y + 11., width - 56., 28.),
            text(20., 500, 0.).leading(1.3),
            color,
            false,
        );
        if state.page == Page::Home {
            out.control(Target::WeatherConfigure, rect, false);
        }
        return;
    };
    if let Some(reading) = state.weather.reading(location) {
        let condition = crate::weather::condition(reading);
        out.icon(
            assets,
            &format!("weather-{}", condition.icon),
            Rect::new(left, y + 1., 36., 36.),
            c(0xffffff, 0.9),
        );
        out.text(
            format!(
                "{}  {}",
                crate::weather::format_temperature(
                    reading.temperature,
                    preferences.temperature_unit
                ),
                language.t(condition.key)
            ),
            Rect::new(left + 50., y, 700., 40.),
            style,
            c(0xffffff, 0.85),
            false,
        );
    }
}

fn home_rows(out: &mut Scene, state: &State, assets: &Assets) {
    let language = state.preferences.language;
    if state.inventory.apps.is_empty() {
        out.draw.push(Draw::Clip(None));
        if state.loading {
            let strip = state.strip_for(HomeRow::Favorites, 4);
            for index in 0..4 {
                let rect = strip.rect(index);
                out.shape(rect, rect.w * ICON_RADIUS, c(0xffffff, 0.06));
            }
        } else if let Some(error) = &state.error {
            empty(
                out,
                state,
                assets,
                EmptyState {
                    rect: Rect::new(84., 640., 1752., 258.7),
                    icon: "alert",
                    title: language.t("aLittleHelp"),
                    hint: error,
                    action: Some(Target::Retry),
                },
            );
        }
        return;
    }
    for row in [HomeRow::Favorites, HomeRow::More] {
        let shown = match row {
            HomeRow::Favorites => 1.,
            HomeRow::More => state.row_progress(),
        };
        if shown <= 0. {
            continue;
        }
        let apps = state.home_apps(row);
        let strip = state.strip_for(row, apps.len());
        let start = out.draw.len();
        out.draw.push(Draw::Clip(Some(state.strip_viewport(row))));
        let mut cards = Vec::new();
        for (index, app) in apps.iter().enumerate() {
            let start = out.draw.len();
            let focused = tile(out, state, assets, app, strip.rect(index), Some(row));
            cards.push((start, out.draw.len(), focused));
        }
        batch_cards(&mut out.draw, &cards);
        out.draw.push(Draw::Clip(None));
        if shown < 1. {
            out.fade(start, shown, 1.);
        }
    }
    // A small mark shows that Down has more to offer.
    if !state.row_shown() && state.row_visibility == 0. && !state.row_apps().is_empty() {
        out.icon(
            assets,
            "chevron-down",
            Rect::new(948., 1034., 24., 24.),
            c(0xffffff, 0.4),
        );
    }
}

fn library(out: &mut Scene, state: &State, assets: &Assets, now: OffsetDateTime) {
    let drawer = state.drawer_progress();
    if drawer < 1. {
        let controls = out.controls.len();
        let start = out.draw.len();
        home_clock(out, state, assets, now);
        out.fade(start, 1. - drawer, 1.);
        out.controls.truncate(controls);
    }
    library_grid(out, state, assets);
}

/// Every installed app as a grid of square icons, rising into place while it opens.
fn library_grid(out: &mut Scene, state: &State, assets: &Assets) {
    let language = state.preferences.language;
    let start = out.draw.len();
    let apps = state.drawer_apps();
    if apps.is_empty() {
        let hint = state.error.clone().unwrap_or_default();
        empty(
            out,
            state,
            assets,
            EmptyState {
                rect: Rect::new(84., DRAWER_TOP - state.scroll, 1752., 304.),
                icon: "grid",
                title: if state.loading {
                    language.t("findingApps")
                } else {
                    language.t("roomForNew")
                },
                hint: &hint,
                action: state.error.as_ref().map(|_| Target::Retry),
            },
        );
    }
    out.draw.push(Draw::Clip(Some(state.apps_viewport())));
    out.draw.push(Draw::EdgeFade(Some([0.; 4])));
    let rise = 48. * (1. - state.drawer_progress());
    let pitch_x = (SETTINGS_RIGHT - SETTINGS_MARGIN - DRAWER_TILE) / (APPS_COLUMNS - 1) as f32;
    let mut cards = Vec::new();
    for (index, app) in apps.iter().enumerate() {
        let start = out.draw.len();
        let y = DRAWER_TOP + (index / APPS_COLUMNS) as f32 * state.drawer_pitch() - state.scroll;
        let x = SETTINGS_MARGIN + (index % APPS_COLUMNS) as f32 * pitch_x;
        let focused = tile(
            out,
            state,
            assets,
            app,
            Rect::new(x, y + rise, DRAWER_TILE, DRAWER_TILE),
            None,
        );
        cards.push((start, out.draw.len(), focused));
        // Reveal and scroll against the final layout, not the moving presentation.
        if let Some(control) = out.controls.last_mut() {
            control.rect.y = y;
        }
    }
    batch_cards(&mut out.draw, &cards);
    out.draw.push(Draw::EdgeFade(None));
    out.draw.push(Draw::Clip(None));
    if state.drawer_progress() < 1. {
        out.fade(start, state.drawer_progress(), 1.);
    }
}

struct Row<'a> {
    target: Target,
    rect: Rect,
    title: &'a str,
    icon: Option<&'a str>,
    app: Option<&'a App>,
    value: Option<&'a str>,
    description: Option<&'a str>,
    selected: bool,
    chevron: bool,
}
/// The gradient: on, subtle (uploaded photos only) or off.
fn gradient_value(preferences: &crate::model::Preferences) -> &'static str {
    match (
        preferences.wallpaper_gradient,
        preferences.subtle_photo_gradient,
    ) {
        (false, _) => "stateOff",
        (true, true) => "gradientSubtle",
        (true, false) => "stateOn",
    }
}

fn gradient_value_width(assets: &Assets, language: Language) -> f32 {
    ["stateOn", "gradientSubtle", "stateOff"]
        .into_iter()
        .map(|key| assets.width(language.t(key), text(18.4, 450, 0.)))
        .fold(0., f32::max)
        .ceil()
}

fn rotation_value_width(assets: &Assets, language: Language) -> f32 {
    let style = text(18.4, 450, 0.);
    crate::wallpaper_cycle::Interval::ALL
        .into_iter()
        .map(|interval| assets.width(&interval.label(language), style))
        .fold(assets.width(language.t("stateOff"), style), f32::max)
        .ceil()
}

fn toggle_value_width(assets: &Assets, language: Language) -> f32 {
    ["stateOn", "stateOff"]
        .into_iter()
        .map(|key| assets.width(language.t(key), text(18.4, 450, 0.)))
        .fold(0., f32::max)
        .ceil()
}

impl<'a> Row<'a> {
    fn setting(target: Target, y: f32, title: &'a str) -> Self {
        Self::new(target, Rect::settings_row(y, 72.), title)
    }

    fn new(target: Target, rect: Rect, title: &'a str) -> Self {
        Self {
            target,
            rect,
            title,
            icon: None,
            app: None,
            value: None,
            description: None,
            selected: false,
            chevron: false,
        }
    }

    fn icon(self, icon: Option<&'a str>) -> Self {
        Self { icon, ..self }
    }
    fn value(self, value: Option<&'a str>) -> Self {
        Self { value, ..self }
    }
    fn description(self, description: Option<&'a str>) -> Self {
        Self {
            description,
            ..self
        }
    }
    fn selected(self, selected: bool) -> Self {
        Self { selected, ..self }
    }
    fn chevron(self, chevron: bool) -> Self {
        Self { chevron, ..self }
    }

    fn draw(self, out: &mut Scene, state: &State, assets: &Assets) {
        let focused = state.focus == self.target;
        let radius = if self.description.is_some() { 20. } else { 48. };
        if focused {
            out.draw
                .push(Draw::Glass(self.rect, radius, c(0xe5ebf0, 1.)));
            out.border(self.rect, radius, 1.5, c(0xffffff, 0.7));
        } else {
            settings_surface(out, self.rect, radius);
        }
        let color = if focused {
            c(0x2c2c2c, 1.)
        } else {
            c(0xeeeeee, 0.73)
        };
        let mut x = self.rect.x + 24.2;
        if let Some(app) = self.app {
            app_face(
                out,
                assets,
                app,
                Rect::new(x, self.rect.y + 12., 64., 36.),
                state.preferences.language,
                5.,
            );
            x += 80.;
        }
        if let Some(icon) = self.icon {
            out.icon(
                assets,
                icon,
                Rect::new(x, self.rect.y + (self.rect.h - 23.2) / 2., 23.2, 23.2),
                if focused {
                    c(0x444444, 1.)
                } else {
                    c(0xe4e4e4, 0.61)
                },
            );
            x += 39.2;
        }
        let title_y = self.rect.y
            + if self.description.is_some() {
                17.
            } else {
                (self.rect.h - 29.12) / 2.
            };
        let compact_value_width = if self.target == Target::WallpaperCycle {
            Some(rotation_value_width(assets, state.preferences.language))
        } else if state.remote_page() && self.value.is_some() && self.icon.is_none() {
            Some(
                mapper_detail_width(assets, self.title) - if self.app.is_some() { 80. } else { 0. },
            )
        } else {
            matches!(self.target, Target::WallpaperGradient)
                .then(|| toggle_value_width(assets, state.preferences.language))
        };
        let right_inset = if let Some(width) = compact_value_width {
            width + 24.2 + 24.
        } else if self.value.is_some() {
            210.
        } else if matches!(
            self.target,
            Target::UploadWallpaper | Target::WallpaperCycle
        ) {
            24.2
        } else {
            64.
        };
        let title_width = self.rect.w - (x - self.rect.x) - right_inset;
        let title_height = if self.description.is_some() {
            assets.lines(self.title, text(20.8, 550, -0.02), title_width) as f32 * 29.12
        } else {
            29.12
        };
        out.text(
            self.title,
            Rect::new(x, title_y, title_width, title_height),
            text(20.8, 550, -0.02).leading(1.4),
            color,
            false,
        );
        if let Some(description) = self.description {
            out.text(
                description,
                Rect::new(
                    x,
                    title_y + title_height + 4.8,
                    self.rect.w - 100.,
                    (self.rect.h - 34. - title_height - 4.8).max(22.8),
                ),
                text(15.2, 400, 0.).leading(1.5),
                if focused {
                    c(0x555555, 1.)
                } else {
                    c(0xf5f5f5, 0.56)
                },
                false,
            );
        }
        if let Some(value) = self.value {
            let value_width = compact_value_width.unwrap_or(170.);
            out.text(
                value,
                Rect::new(
                    self.rect.x + self.rect.w
                        - value_width
                        - 24.2
                        - if self.chevron { 34.4 } else { 0. },
                    self.rect.y + (self.rect.h - 23.) / 2.,
                    value_width,
                    24.,
                ),
                text(18.4, 450, 0.).right(),
                if focused {
                    c(0x444444, 1.)
                } else {
                    c(0xeeeeee, 0.73)
                },
                false,
            );
        }
        if self.chevron || self.selected {
            out.icon(
                assets,
                if self.selected { "check" } else { "right" },
                Rect::new(
                    self.rect.x + self.rect.w - 42.6,
                    self.rect.y + (self.rect.h - 18.4) / 2.,
                    18.4,
                    18.4,
                ),
                if focused {
                    c(0x444444, 1.)
                } else {
                    c(0xe4e4e4, 0.61)
                },
            );
        }
        let scrollable = !matches!(
            self.target,
            Target::UploadWallpaper | Target::WallpaperCycle | Target::WallpaperGradient
        );
        out.control(self.target, self.rect, scrollable);
    }
}

fn location_settings(out: &mut Scene, state: &State, assets: &Assets) {
    let language = state.preferences.language;
    let mut y = 164.8 - state.scroll;
    if let Some(place) = &state.preferences.weather_location {
        let rect = Rect::settings_row(y, 76.2);
        out.glass(rect, 20.);
        out.border(rect, 20., 1., c(0xffffff, 0.04));
        out.icon(
            assets,
            "location",
            Rect::new(rect.x + 24.2, y + 29.1, 18., 18.),
            c(0xcccccc, 1.),
        );
        out.text(
            &place.name,
            Rect::new(rect.x + 58.2, y + 17., 920., 25.),
            text(18.4, 500, 0.),
            WHITE,
            false,
        );
        out.text(
            place.detail(),
            Rect::new(rect.x + 58.2, y + 42.3, 920., 22.),
            text(14.4, 400, 0.),
            c(0xf5f5f5, 0.56),
            false,
        );
        let clear = Rect::new(rect.x + rect.w - 64.2, y + 18.1, 40., 40.);
        out.shape(clear, 20., c(0x23282c, 0.5));
        out.border(clear, 20., 1., c(0xffffff, 0.07));
        out.icon(assets, "close", clear.inset(12.), WHITE);
        if state.focus == Target::WeatherClear {
            out.border(clear.inset(-2.), 22., 2., c(0xf0f0f0, 0.95));
        }
        out.control(Target::WeatherClear, clear, true);
        y += 96.2;
    }
    let query = Rect::new(SETTINGS_X, y, SETTINGS_WIDTH - 76., 64.);
    let focused = state.focus == Target::WeatherQuery;
    out.glass(query, 48.);
    out.border(
        query,
        48.,
        1.,
        c(0xffffff, if focused { 0.70 } else { 0.07 }),
    );
    if focused {
        out.border(query.inset(-3.), 51., 3., c(0xffffff, 0.063));
    }
    out.icon(
        assets,
        "search",
        Rect::new(query.x + 24.2, y + 21.2, 21.6, 21.6),
        c(0xeeeeee, 0.73),
    );
    let query_text = if state.hardware_editing() && state.keyboard_field == TextField::Location {
        state.editing_display()
    } else {
        state.weather.query.clone()
    };
    out.text(
        if query_text.is_empty() {
            language.t("cityPostcode")
        } else {
            &query_text
        },
        Rect::new(query.x + 59.4, y + 20.9, 950., 24.),
        text(18.4, 400, -0.02),
        c(0xeeeeee, 0.73),
        false,
    );
    out.control(Target::WeatherQuery, query, true);
    let search = Rect::new(SETTINGS_RIGHT - 64., y, 64., 64.);
    out.glass(search, 32.);
    out.border(search, 32., 1., c(0xffffff, 0.07));
    out.icon(
        assets,
        if state.weather.searching {
            "refresh"
        } else {
            "search"
        },
        search.inset(20.8),
        WHITE,
    );
    if state.focus == Target::WeatherSearch {
        out.border(search.inset(-7.), 39., 2., c(0xf0f0f0, 0.95));
    }
    out.control(Target::WeatherSearch, search, true);
    y += 84.;
    if state.weather.searching || state.weather.message.is_some() {
        out.text(
            if state.weather.searching {
                language.t("searching")
            } else {
                language.t(state.weather.message.as_deref().unwrap_or(""))
            },
            Rect::new(SETTINGS_X + 24.2, y, SETTINGS_WIDTH - 48.4, 58.),
            text(16., 400, 0.).leading(1.5),
            c(0xe0e0e0, 0.68),
            false,
        );
    }
    for (index, place) in state.weather.results.iter().enumerate() {
        let detail = place.detail();
        let height = (34.
            + assets.lines(&place.name, text(20.8, 550, -0.02), 992.6) as f32 * 29.12
            + 4.8
            + assets.lines(&detail, text(15.2, 400, 0.), 1020.) as f32 * 22.8)
            .max(90.7);
        let rect = Rect::settings_row(y, height);
        Row::new(Target::WeatherResult(index), rect, &place.name)
            .icon(Some("location"))
            .description(Some(&detail))
            .draw(out, state, assets);
        if state
            .preferences
            .weather_location
            .as_ref()
            .is_some_and(|saved| saved.key() == place.key())
        {
            out.icon(
                assets,
                "check",
                Rect::new(rect.x + rect.w - 42.6, y + (height - 18.4) / 2., 18.4, 18.4),
                if state.focus == Target::WeatherResult(index) {
                    c(0x444444, 1.)
                } else {
                    c(0xe4e4e4, 0.61)
                },
            );
        }
        y += height + 12.;
    }
}

fn attributions(out: &mut Scene, state: &State, assets: &Assets) {
    let field = state.attributions_viewport();
    out.shape(field, 16., c(0x192129, 1.));
    out.border(
        field,
        16.,
        if state.focus == Target::AttributionText && !state.pointer {
            2.
        } else {
            1.
        },
        c(0xffffff, 0.3),
    );
    let viewport = Rect::new(field.x + 28., field.y + 24., field.w - 72., field.h - 48.);
    out.draw.push(Draw::Clip(Some(viewport)));
    let style = text(22., 400, 0.).leading(1.4);
    let mut offset = 24.;
    for line in include_str!("../assets/attributions.txt").lines() {
        let height =
            assets.lines(line, style, viewport.w).max(1) as f32 * style.size * style.line_height;
        let rect = Rect::new(
            viewport.x,
            field.y + offset - state.scroll,
            viewport.w,
            height,
        );
        if !line.is_empty() && rect.y + rect.h > viewport.y && rect.y < viewport.y + viewport.h {
            out.text(line, rect, style, c(0xf5f5f5, 0.9), false);
        }
        offset += height;
    }
    out.draw.push(Draw::Clip(None));
    let height = offset + 24.;
    out.control(
        Target::AttributionText,
        Rect::new(field.x, field.y - state.scroll, field.w, height),
        true,
    );
    if height > field.h {
        let track = Rect::new(field.x + field.w - 16., viewport.y, 4., viewport.h);
        out.shape(track, 2., c(0xffffff, 0.1));
        let thumb = (viewport.h * field.h / height).max(24.);
        let progress = (state.scroll / (height - field.h)).clamp(0., 1.);
        out.shape(
            Rect::new(
                track.x,
                track.y + progress * (track.h - thumb),
                track.w,
                thumb,
            ),
            2.,
            c(0xffffff, 0.65),
        );
    }
}

fn settings(out: &mut Scene, state: &State, assets: &Assets) {
    // Scrolled rows disappear below the title instead of running through it.
    out.draw
        .push(Draw::Clip(Some(Rect::new(0., 116., 1920., 964.))));
    settings_content(out, state, assets);
    out.draw.push(Draw::Clip(None));
    settings_sidebar(out, state, assets);
}

fn settings_sidebar(out: &mut Scene, state: &State, assets: &Assets) {
    let language = state.preferences.language;
    for (position, index) in crate::state::SETTINGS_ORDER.into_iter().enumerate() {
        let key = [
            "interface",
            "background",
            "home",
            "system",
            "apps",
            "inputs",
            "",
            "webRemote",
        ][index];
        let label = language.t(key);
        let rect = Rect::new(
            SETTINGS_MARGIN,
            164.8 + position as f32 * 84.,
            SIDEBAR_WIDTH,
            72.,
        );
        let focused = state.focus == Target::Sidebar(index);
        out.pill(rect, focused, state.section == index);
        let color = if focused {
            c(0x2c2c2c, 1.)
        } else if state.section == index {
            WHITE
        } else {
            c(0xeeeeee, 0.73)
        };
        if state.section == index && state.subpage.is_some() {
            let nested_path = match &state.subpage {
                Some(Subpage::SwitcherStyle) => Some(vec![
                    language.t("appSwitcher"),
                    language.t("switcherAnimation"),
                ]),
                Some(Subpage::ClockFormat) => {
                    Some(vec![language.t("clock"), language.t("clockFormat")])
                }
                Some(Subpage::TimeFormat) => {
                    Some(vec![language.t("clock"), language.t("timeFormat")])
                }
                Some(Subpage::WeatherLocation) => Some(vec![language.t("location")]),
                Some(Subpage::Temperature) => Some(vec![language.t("temperature")]),
                Some(Subpage::InputIcons(id)) => Some(vec![
                    state
                        .inventory
                        .inputs
                        .iter()
                        .find(|input| &input.id == id)
                        .map_or(language.t("inputs"), |input| {
                            state.preferences.input_title(input)
                        }),
                    language.t("inputIcon"),
                ]),
                Some(Subpage::Input(id)) => Some(vec![
                    state
                        .inventory
                        .inputs
                        .iter()
                        .find(|input| &input.id == id)
                        .map_or(language.t("inputs"), |input| {
                            state.preferences.input_title(input)
                        }),
                ]),
                _ => None,
            };
            let sub = match &state.subpage {
                Some(Subpage::Clock) => language.t("clock"),
                Some(Subpage::RemoteShortcut) => language.t("remoteShortcut"),
                Some(Subpage::SwitcherShortcut) => language.t("remoteSwitcher"),
                Some(Subpage::QuickShortcut) => language.t("remoteQuick"),
                Some(Subpage::AdvancedShortcut) => language.t("remoteAdvanced"),
                Some(Subpage::Language) => language.t("language"),
                Some(Subpage::AppSorting) => language.t("sorting"),
                Some(Subpage::DateFormat) => language.t("dateFormat"),
                Some(Subpage::AppSwitcher) => language.t("appSwitcher"),
                Some(Subpage::TextRendering) => language.t("textRendering"),
                Some(Subpage::WallpaperRotation) => language.t("wallpaperCycle"),
                Some(Subpage::Attributions) => language.t("attributions"),
                _ => "",
            };
            let mut path = vec![label];
            path.extend(nested_path.unwrap_or_else(|| vec![sub]));
            // Preserve the current page and its nearest parents instead of
            // shrinking an arbitrarily deep breadcrumb into the sidebar pill.
            let path = &path[path.len().saturating_sub(3)..];
            let gap = 6.;
            let chevron_size = 17.;
            let separators_width = (path.len() - 1) as f32 * (gap * 2. + chevron_size);
            let mut style = text(20.8, 550, -0.02);
            let text_width: f32 = path.iter().map(|part| assets.width(part, style)).sum();
            style.size *= ((rect.w - 48.4 - separators_width) / text_width).min(1.);
            let muted = if focused {
                c(0x2c2c2c, 0.7)
            } else {
                c(0xeeeeee, 0.73)
            };
            let mut x = rect.x + 24.2;
            for (position, &part) in path.iter().enumerate() {
                if position > 0 {
                    out.icon(
                        assets,
                        "right",
                        Rect::new(x + gap, rect.y + 27., chevron_size, chevron_size),
                        muted,
                    );
                    x += gap * 2. + chevron_size;
                }
                let width = assets.width(part, style);
                out.text(
                    part,
                    Rect::new(x, rect.y + 23.5, width + 2., 25.),
                    style,
                    if position == path.len() - 1 {
                        color
                    } else {
                        muted
                    },
                    false,
                );
                x += width;
            }
        } else {
            out.text(
                label,
                Rect::new(rect.x + 24.2, rect.y + 23.5, rect.w - 48.4 - 24.4, 25.),
                text(20.8, 550, -0.02),
                color,
                false,
            );
            if state.section == index {
                out.icon(
                    assets,
                    "right",
                    Rect::new(rect.x + rect.w - 42.6, rect.y + 26.8, 18.4, 18.4),
                    if focused {
                        c(0x2c2c2c, 0.6)
                    } else {
                        c(0xeeeeee, 0.5)
                    },
                );
            }
        }
        out.control(Target::Sidebar(index), rect, false);
    }
}

fn mapper_prompt(out: &mut Scene, state: &State, assets: &Assets) {
    let panel = Rect::new(650., 400., 620., 280.);
    out.controls.clear();
    out.modal = Some(panel);
    out.shape(Rect::new(0., 0., 1920., 1080.), 0., c(0x000000, 0.72));
    out.shadow(panel, 28., 100., 24., 0.47);
    out.modal_surface(panel, 28.);
    out.border(panel, 28., 1., c(0xffffff, 0.12));
    let badge = Rect::new(916., panel.y + 40., 88., 88.);
    out.shape(badge, 44., c(0xffffff, 0.08));
    out.border(badge, 44., 1., c(0xffffff, 0.10));
    out.icon(assets, "remote-control", badge.inset(18.), WHITE);
    let language = state.preferences.language;
    let hint = crate::button_mapper::discovery_hint(language);
    out.text(
        &hint,
        Rect::new(panel.x, panel.y + 211., panel.w, 32.),
        assets.fit_text(&hint, text(22., 500, 0.), panel.w - 72.),
        c(0xffffff, 0.75),
        true,
    );
    let prompt = language.t("mapperPressButton");
    let style = assets.fit_text(prompt, text(32., 550, -0.02), panel.w - 72.);
    out.text(
        prompt,
        Rect::new(panel.x, panel.y + 154., panel.w, 48.),
        style,
        WHITE,
        true,
    );
}

fn button_mapper(out: &mut Scene, state: &State, assets: &Assets) {
    use crate::button_mapper::{chevron, heading, label, show_rows};
    use magic_mapper_runtime::editor::{HOME_ROWS, PANEL_ROWS};
    let language = state.preferences.language;
    // Leave the Remote rows in place behind the capture modal.
    let listening = state.buttons.listening();
    let root = listening || !state.buttons.nested();
    let Some(m) = &state.buttons.model else {
        return;
    };
    let (title, hint) = heading(m, language);
    let line = |out: &mut Scene, value: &str, y: f32, size: f32| {
        let value: String = value.chars().take(200).collect();
        let (value, style) = assets.fit_line(
            &value.replace(['\n', '\r'], " "),
            text(size, 500, 0.),
            SETTINGS_WIDTH,
            17.,
        );
        out.text(value, Rect::settings_row(y, 40.), style, WHITE, false);
    };
    if !listening && !title.is_empty() {
        line(out, &title, 164., 26.);
    }
    if !listening && !hint.is_empty() {
        line(out, &hint, 201., 20.);
    }
    if !listening && !show_rows(m) {
        if root {
            // Reserve the first row without making a pending action focusable.
            let rect = Rect::settings_row(164.8, 60.);
            settings_surface(out, rect, 48.);
            out.shape(
                Rect::new(rect.x + 24., rect.y + 22., 156., 16.),
                8.,
                c(0xeeeeee, 0.16),
            );
        }
        return;
    }
    if let Some(k) = &m.keyboard {
        line(out, &label(language, &m.error), 253., 19.);
        line(
            out,
            &label(language, k.field["label"].as_str().unwrap_or_default()),
            310.,
            22.,
        );
        let offset = k.value.chars().count().saturating_sub(84);
        line(
            out,
            &format!("{}▏", k.value.chars().skip(offset).collect::<String>()),
            362.,
            22.,
        );
        for (index, key) in k.keys().iter().enumerate() {
            let rect = Rect::new(
                SETTINGS_X + (index % 10) as f32 * 113.,
                435. + (index / 10) as f32 * 76.,
                103.,
                62.,
            );
            let target = Target::Choice(index);
            let focused = state.focus == target;
            out.pill(rect, focused, false);
            let key = label(language, key);
            let style = assets.fit_text(&key, text(20., 550, 0.), 91.);
            out.text(
                key,
                Rect::new(rect.x, rect.y + 18., rect.w, 28.),
                style,
                if focused { c(0x2c2c2c, 1.) } else { WHITE },
                true,
            );
            out.control(target, rect, false);
        }
        return;
    }

    let (pinned, start, count) = m
        .panels
        .last()
        .map_or((2, m.start, HOME_ROWS), |p| (0, p.start, PANEL_ROWS));
    // Fit four shortcuts, the mapper's full scrolling window and both pinned rows.
    let pitch = if root && m.main.len() >= HOME_ROWS + 2 {
        68.
    } else {
        72.
    };
    let mut y = if listening || (title.is_empty() && hint.is_empty()) {
        164.8
    } else if hint.is_empty() {
        230.
    } else {
        270.
    };
    if listening || state.buttons.shortcut_visible() {
        let shortcut = match state.shortcut.as_str() {
            "unknown" if listening => None,
            "unknown" | "busy" => Some(language.t("pleaseWait")),
            key => crate::button_mapper::SHORTCUT_OPTIONS
                .iter()
                .find(|&&(v, _)| v == key)
                .map(|&(_, label)| language.t(label)),
        };
        Row::new(
            Target::Setting(crate::state::REMOTE_SHORTCUT_ROW),
            Rect::settings_row(y, 60.),
            language.t("remoteShortcut"),
        )
        .value(shortcut)
        .chevron(true)
        .draw(out, state, assets);
        y += pitch;
        let options = crate::button_mapper::switcher_options(language);
        for (row, label, current) in [
            (
                crate::state::SWITCHER_ROW,
                "remoteSwitcher",
                &state.switcher_shortcut,
            ),
            (
                crate::state::QUICK_ROW,
                "remoteQuick",
                &state.quick_shortcut,
            ),
            (
                crate::state::ADVANCED_ROW,
                "remoteAdvanced",
                &state.advanced_shortcut,
            ),
        ] {
            let value = options
                .iter()
                .find(|(key, _)| key == current)
                .map(|(_, label)| label.as_str())
                .unwrap_or_else(|| language.t("shortcutConflict"));
            Row::new(
                Target::Setting(row),
                Rect::settings_row(y, 60.),
                language.t(label),
            )
            .value(Some(value))
            .chevron(true)
            .draw(out, state, assets);
            y += pitch;
        }
    }
    if state.buttons.picking_app() {
        let query = if state.text_input_active() && state.keyboard_field == TextField::MapperSearch
        {
            state.editing_display()
        } else {
            state.buttons.query().to_owned()
        };
        let mut title = language.t("mapperSearch").to_owned();
        if !query.is_empty() {
            title.push_str(" · ");
            title.push_str(&query);
        }
        let (title, _) = assets.fit_line(&title, text(20.8, 550, -0.02), 960., 20.8);
        Row::new(Target::MapperSearch, Rect::settings_row(y, 60.), &title)
            .icon(Some("search"))
            .chevron(true)
            .draw(out, state, assets);
        y += pitch;
        if !state.buttons.has_results() {
            line(out, language.t("mapperNoMatches"), y, 20.);
        }
    }
    // The runtime scrolls back to the first key when selecting Settings (index 0).
    // Keep the last keys in view when navigating down to the footer instead.
    let start = if root
        && m.focus == 0
        && matches!(m.main[0].op, magic_mapper_runtime::editor::Op::Settings)
    {
        m.main.len().saturating_sub(pinned + count)
    } else {
        start
    };
    let window = pinned + start..pinned + start + count;
    for index in
        crate::button_mapper::visible_rows(m).filter(|&i| i < pinned || window.contains(&i))
    {
        let item = &m.rows()[index];
        if (root || index > start) && crate::button_mapper::group_start(m, index) {
            y += 16.;
        }
        let title = crate::button_mapper::row_title(language, &state.inventory, item);
        let detail = match item.op {
            _ if listening => item.detail.clone(),
            magic_mapper_runtime::editor::Op::AddRule(_)
            | magic_mapper_runtime::editor::Op::App(_) => String::new(),
            _ => state.buttons.detail(m, index, language),
        };
        mapper_row(
            out,
            state,
            assets,
            Target::Choice(index),
            y,
            crate::button_mapper::app_id(item),
            &title,
            &detail,
            chevron(m, item),
        );
        y += pitch;
    }
}

fn mapper_detail_width(assets: &Assets, title: &str) -> f32 {
    1010. - assets.width(title, text(20.8, 550, -0.02)).ceil()
}

#[allow(clippy::too_many_arguments)]
fn mapper_row(
    out: &mut Scene,
    state: &State,
    assets: &Assets,
    target: Target,
    y: f32,
    app_id: Option<&str>,
    title: &str,
    detail: &str,
    chevron: bool,
) {
    let app = app_id.and_then(|id| state.inventory.apps.iter().find(|app| app.id == id));
    let icon = (app_id == Some(crate::platform::APP_ID)).then_some("luma-mark");
    let offset = if app.is_some() {
        80.
    } else if icon.is_some() {
        40.
    } else {
        0.
    };
    let title = title
        .chars()
        .take(140)
        .collect::<String>()
        .replace(['\n', '\r'], " ");
    let detail = detail
        .chars()
        .take(160)
        .collect::<String>()
        .replace(['\n', '\r'], " ");
    let (title, _) = assets.fit_line(
        &title,
        text(20.8, 550, -0.02),
        if detail.is_empty() {
            1010. - offset
        } else {
            490.
        },
        20.8,
    );
    let (detail, _) = assets.fit_line(
        &detail,
        text(18.4, 450, 0.),
        mapper_detail_width(assets, &title) - offset - 2.,
        18.4,
    );
    let mut row = Row::new(target, Rect::settings_row(y, 60.), &title);
    row.app = app;
    row.icon(icon)
        .value((!detail.is_empty()).then_some(detail.as_str()))
        .chevron(chevron)
        .draw(out, state, assets);
}

fn settings_content(out: &mut Scene, state: &State, assets: &Assets) {
    let language = state.preferences.language;
    let s = state.scroll;
    if let Some(subpage) = &state.subpage {
        let start = out.draw.len();
        if matches!(
            subpage,
            Subpage::WeatherLocation
                | Subpage::Attributions
                | Subpage::Clock
                | Subpage::AppSwitcher
        ) {
            match subpage {
                Subpage::WeatherLocation => location_settings(out, state, assets),
                Subpage::Attributions => attributions(out, state, assets),
                Subpage::Clock => clock_settings(out, state, assets),
                Subpage::AppSwitcher => {
                    let preferences = &state.preferences;
                    let y = 164.8 - s;
                    Row::setting(Target::SwitcherStyle, y, language.t("switcherAnimation"))
                        .icon(Some("slide-card"))
                        .value(Some(language.t(preferences.switcher_style.label_key())))
                        .chevron(true)
                        .draw(out, state, assets);
                    Row::setting(Target::SwitcherClock, y + 84., language.t("switcherClock"))
                        .icon(Some("clock"))
                        .value(Some(language.t(if preferences.switcher_clock {
                            "stateOn"
                        } else {
                            "stateOff"
                        })))
                        .draw(out, state, assets);
                }
                _ => unreachable!(),
            }
            if let Some(opened) = state.panel_started {
                out.fade(start, (opened.elapsed().as_secs_f32() / 0.15).min(1.), 1.);
            }
            return;
        }
        let switcher_options;
        let rotation_labels;
        let options: Vec<(&str, Option<&str>, bool)> = match subpage {
            Subpage::WallpaperRotation => {
                rotation_labels = crate::wallpaper_cycle::Interval::ALL.map(|i| i.label(language));
                let selected = state
                    .preferences
                    .wallpaper_cycle
                    .then_some(state.preferences.wallpaper_interval_minutes);
                std::iter::once(language.t("stateOff"))
                    .chain(rotation_labels.iter().map(String::as_str))
                    .zip(crate::wallpaper_cycle::Interval::choices())
                    .map(|(label, interval)| (label, None, interval == selected))
                    .collect()
            }
            Subpage::SwitcherShortcut | Subpage::QuickShortcut | Subpage::AdvancedShortcut => {
                let current = match state.subpage {
                    Some(Subpage::AdvancedShortcut) => &state.advanced_shortcut,
                    Some(Subpage::QuickShortcut) => &state.quick_shortcut,
                    _ => &state.switcher_shortcut,
                };
                switcher_options = crate::button_mapper::switcher_options(language);
                switcher_options
                    .iter()
                    .map(|(key, label)| (label.as_str(), None, key == current))
                    .collect()
            }
            Subpage::DateFormat => crate::model::DateFormat::ALL
                .iter()
                .map(|format| {
                    (
                        format.label(language),
                        None,
                        *format == state.preferences.date_format,
                    )
                })
                .collect(),
            Subpage::ClockFormat => crate::model::CLOCK_FORMATS
                .into_iter()
                .map(|(value, key)| {
                    (
                        language.t(key),
                        None,
                        state.preferences.clock_hour_24 == value,
                    )
                })
                .collect(),
            Subpage::TimeFormat => vec![
                ("HH:MM", None, !state.preferences.show_seconds),
                ("HH:MM:SS", None, state.preferences.show_seconds),
            ],
            Subpage::InputIcons(id) => {
                let current = state.preferences.input_icon(id);
                std::iter::once((language.t("inputIconAutomatic"), None, current.is_none()))
                    .chain(
                        crate::model::INPUT_ICONS
                            .iter()
                            .map(|(icon, key)| (language.t(key), None, current == Some(*icon))),
                    )
                    .collect()
            }
            Subpage::Input(id) => {
                let current = state
                    .preferences
                    .input_modes
                    .get(id)
                    .copied()
                    .unwrap_or_default();
                vec![
                    (
                        language.t("stateOn"),
                        Some(language.t("inputAlways")),
                        current == InputMode::On,
                    ),
                    (
                        language.t("stateOff"),
                        Some(language.t("inputNever")),
                        current == InputMode::Off,
                    ),
                    (
                        language.t("stateAuto"),
                        Some(language.t("inputWhenConnected")),
                        current == InputMode::Auto,
                    ),
                ]
            }
            Subpage::Temperature => vec![
                (
                    language.t("celsius"),
                    None,
                    state.preferences.temperature_unit == Unit::Celsius,
                ),
                (
                    language.t("fahrenheit"),
                    None,
                    state.preferences.temperature_unit == Unit::Fahrenheit,
                ),
            ],
            Subpage::WeatherLocation
            | Subpage::Attributions
            | Subpage::Clock
            | Subpage::AppSwitcher => {
                unreachable!()
            }
            Subpage::RemoteShortcut => crate::button_mapper::SHORTCUT_OPTIONS
                .iter()
                .map(|&(key, label)| (language.t(label), None, state.shortcut == key))
                .collect(),
            Subpage::Language => Language::ALL
                .into_iter()
                .map(|option| (option.name(), None, option == language))
                .collect(),
            Subpage::SwitcherStyle => crate::model::SwitcherStyle::ALL
                .into_iter()
                .map(|style| {
                    (
                        language.t(style.label_key()),
                        None,
                        style == state.preferences.switcher_style,
                    )
                })
                .collect(),
            Subpage::AppSorting => crate::model::AppSorting::ALL
                .into_iter()
                .map(|mode| {
                    (
                        language.t(mode.label_key()),
                        None,
                        mode == state.preferences.app_sorting,
                    )
                })
                .collect(),
            Subpage::TextRendering => crate::text_rendering::TextRendering::ALL
                .into_iter()
                .map(|mode| {
                    (
                        language.t(mode.label_key()),
                        Some(language.t("textRenderingRestart")),
                        mode == state.preferences.text_rendering,
                    )
                })
                .collect(),
        };
        let mut top = 164.8;
        if *subpage == Subpage::RemoteShortcut {
            let help = match state.shortcut.as_str() {
                "inactive" => language.t("shortcutInactive"),
                "blocked" => language.t("shortcutBlocked"),
                "conflict" => language.t("shortcutConflict"),
                "unavailable" => language.t("shortcutUnavailable"),
                _ => language.t("remoteShortcutHelp"),
            };
            out.text(
                help,
                Rect::settings_row(top - s, 60.),
                text(20.8, 450, -0.02).leading(1.4),
                c(0xeeeeee, 0.8),
                false,
            );
            top += 68.;
        }
        for (index, (title, description, selected)) in options.into_iter().enumerate() {
            let h = if *subpage == Subpage::RemoteShortcut {
                60.
            } else if description.is_some() {
                90.7
            } else {
                72.
            };
            let icon = if matches!(subpage, Subpage::InputIcons(_)) && index > 0 {
                Some(format!("input-{}", crate::model::INPUT_ICONS[index - 1].0))
            } else {
                None
            };
            Row::new(
                Target::Choice(index),
                Rect::settings_row(top + index as f32 * (h + 12.) - s, h),
                title,
            )
            .icon(icon.as_deref())
            .description(description)
            .selected(selected)
            .draw(out, state, assets);
        }
        if let Subpage::Input(id) = subpage {
            input_name_rows(out, state, assets, id, 164.8 + 3. * 102.7 + 16. - s);
        }
        if let Some(opened) = state.panel_started {
            out.fade(start, (opened.elapsed().as_secs_f32() / 0.15).min(1.), 1.);
        }
        return;
    }
    match state.section {
        APPS_SECTION => {
            out.draw
                .push(Draw::Clip(Some(state.app_settings_viewport())));
            let apps = state.apps();
            let mut y = 164.8;
            let mut cards = Vec::new();
            for row in apps.chunks(3) {
                for (column, app) in row.iter().enumerate() {
                    let rect = Rect::new(SETTINGS_X + column as f32 * 380., y - s, 360., 202.5);
                    let start = out.draw.len();
                    let focused = tile(out, state, assets, app, rect, None);
                    if state.preferences.hidden.contains(&app.id) {
                        let badge = Rect::new(rect.x + 12., rect.y + 12., 30., 30.);
                        out.shape(badge, 15., c(0x202020, 0.85));
                        out.icon(assets, "eye-off", badge.inset(6.), WHITE);
                    }
                    cards.push((start, out.draw.len(), focused));
                }
                y += 226.5;
            }
            // As in the drawer: shadows, faces, borders, then logos, in fewer program switches.
            batch_cards(&mut out.draw, &cards);
            out.draw.push(Draw::Clip(None));
        }
        0 => {
            for (position, (index, key, icon, value, chevron)) in [
                (1, "clock", "clock", None, true),
                (4, "language", "language", Some(language.name()), true),
                (
                    11,
                    "uiSounds",
                    "volume",
                    Some(language.t(if state.preferences.ui_sounds {
                        "stateOn"
                    } else {
                        "stateOff"
                    })),
                    false,
                ),
                (
                    crate::state::APP_SWITCHER_SETTING,
                    "appSwitcher",
                    "recent",
                    None,
                    true,
                ),
                (
                    2,
                    "reducedMotion",
                    "motion",
                    Some(if state.preferences.reduced_motion {
                        language.t("stateOn")
                    } else {
                        language.t("stateOff")
                    }),
                    false,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                Row::setting(
                    Target::Setting(index),
                    164.8 + position as f32 * 84. - s,
                    language.t(key),
                )
                .icon(Some(icon))
                .value(value)
                .chevron(chevron)
                .draw(out, state, assets);
            }
        }
        1 => {
            let actions_start = out.draw.len();
            let upload_label = language.t("uploadWallpaper");
            let upload_width = (assets.width(upload_label, text(20.8, 550, -0.02)) + 88.)
                .ceil()
                .min(520.);
            let cycle_label = language.t("wallpaperCycle");
            let interval_label = state.preferences.wallpaper_interval_minutes.label(language);
            let gradient_label = language.t("wallpaperGradient");
            let label_style = text(20.8, 550, -0.02);
            let gradient =
                assets.width(gradient_label, label_style) + gradient_value_width(assets, language);
            let cycle =
                assets.width(cycle_label, label_style) + rotation_value_width(assets, language);
            // Share the remaining toolbar space after the upload button and two gaps.
            let width = (gradient.max(cycle) + 111.6)
                .ceil()
                .min((SETTINGS_WIDTH - upload_width - 40.) / 2.);
            Row::new(
                Target::WallpaperCycle,
                Rect::new(SETTINGS_RIGHT - width, 164.8, width, 64.),
                cycle_label,
            )
            .icon(Some(if state.preferences.wallpaper_cycle {
                "refresh"
            } else {
                "refresh-off"
            }))
            .value(Some(if state.preferences.wallpaper_cycle {
                &interval_label
            } else {
                language.t("stateOff")
            }))
            .draw(out, state, assets);
            Row::new(
                Target::WallpaperGradient,
                Rect::new(SETTINGS_RIGHT - 2. * width - 20., 164.8, width, 64.),
                gradient_label,
            )
            .icon(Some(if state.preferences.wallpaper_gradient {
                "eye"
            } else {
                "eye-off"
            }))
            .value(Some(language.t(gradient_value(&state.preferences))))
            .draw(out, state, assets);
            Row::new(
                Target::UploadWallpaper,
                Rect::new(
                    SETTINGS_RIGHT - 2. * width - 40. - upload_width,
                    164.8,
                    upload_width,
                    64.,
                ),
                upload_label,
            )
            .icon(Some("upload"))
            .draw(out, state, assets);
            // Fixed actions sit above the gallery, without cutting off scrolling cards.
            let actions = out.draw.split_off(actions_start);
            for index in 0..state.background_count() {
                let id = state.background_id(index).unwrap();
                let custom = state.wallpapers.iter().find(|item| item.id == id);
                let rect = Rect::new(
                    SETTINGS_X + (index % 3) as f32 * 380.,
                    252.8 + (index / 3) as f32 * 226.5 - s,
                    360.,
                    202.5,
                );
                out.shadow(rect, 16., 15., 3., 0.13);
                out.image(
                    custom.map_or_else(
                        || assets.path(format!("thumbnails/{id}.jpg")),
                        |item| item.thumbnail(),
                    ),
                    rect,
                    16.,
                    false,
                );
                out.border(rect, 16., 1., c(0xffffff, 0.086));
                if state.preferences.background == id {
                    out.border(rect.inset(-2.), 18., 2., c(0xdedede, 1.));
                    out.border(rect.inset(-7.), 23., 3., c(0xdedede, 0.10));
                    let check = Rect::new(rect.x + rect.w - 28., rect.y + rect.h - 28., 21.6, 21.6);
                    out.shape(check, 10.8, c(0xf3f3f3, 1.));
                    out.icon(assets, "check", check.inset(3.6), c(0x333333, 1.));
                }
                if state.focus == Target::Background(index) {
                    out.ring(rect, 16.);
                }
                out.control(Target::Background(index), rect, true);
            }
            out.draw.extend(actions);
        }
        INPUTS_SECTION => inputs_settings(out, state, assets),
        HOME_SECTION => home_settings(out, state, assets),
        crate::state::REMOTE_SECTION => button_mapper(out, state, assets),
        SYSTEM_SECTION => {
            let start = out.draw.len();
            let rect = Rect::settings_row(164.8 - s, 60.);
            let mut y = rect.y;
            for (target, title, icon, value, chevron) in [
                (
                    Target::Setting(7),
                    language.t("textRendering"),
                    "type",
                    Some(language.t(state.preferences.text_rendering.label_key())),
                    true,
                ),
                (
                    Target::Setting(3),
                    language.t(if state.loading {
                        "refreshNotice"
                    } else {
                        "refreshApps"
                    }),
                    "refresh",
                    None,
                    false,
                ),
                (
                    Target::Setting(9),
                    language.t("resetIconCache"),
                    "refresh",
                    None,
                    false,
                ),
                (
                    Target::Setting(TV_INPUT_ROW),
                    language.t("tvInput"),
                    "tv-input",
                    match state.tv_input {
                        TvInput::Known(true) => Some(language.t("stateOn")),
                        TvInput::Known(false) => Some(language.t("stateOff")),
                        TvInput::Unknown | TvInput::Busy => Some("…"),
                        TvInput::Unavailable => None,
                    },
                    false,
                ),
                (
                    Target::Setting(5),
                    language.t("quitApp"),
                    "power",
                    None,
                    false,
                ),
                (
                    Target::Attributions,
                    language.t("attributions"),
                    "copyright",
                    None,
                    false,
                ),
            ] {
                // Start a new group for text rendering, maintenance and quitting.
                if matches!(target, Target::Setting(3 | 5)) {
                    y += 16.;
                }
                Row::new(target, Rect::new(rect.x, y, rect.w, 60.), title)
                    .icon(Some(icon))
                    .value(value)
                    .chevron(chevron)
                    .draw(out, state, assets);
                y += 72.;
            }
            out.text(
                format!("Luma Minimal {}", assets.version),
                Rect::new(rect.x + 24.2, y + 14., rect.w - 48.4, 28.),
                text(17., 400, 0.),
                c(0xeeeeee, 0.5),
                false,
            );
            group_row_surfaces(&mut out.draw[start..]);
        }
        _ => {}
    }
}

/// Seconds as the owner reads them: off, seconds, or minutes.
fn wait_label(language: Language, seconds: u16) -> String {
    match seconds {
        0 => language.t("stateOff").to_owned(),
        s if s < 60 => language.format("secondsShort", &[("count", &s.to_string())]),
        s => language.format("minutesShort", &[("count", &(s / 60).to_string())]),
    }
}

fn home_settings(out: &mut Scene, state: &State, assets: &Assets) {
    use crate::state::{
        APP_NAMES_SETTING, APP_SORTING_SETTING, DIM_LEVEL_SETTING, DIM_SETTING,
        FAVORITE_SIZE_SETTING, HOME_ROWS, QUIET_SETTING, ROW_SIZE_SETTING, WEATHER_SETTING,
    };
    let language = state.preferences.language;
    let preferences = &state.preferences;
    let toggle = |on: bool| {
        language
            .t(if on { "stateOn" } else { "stateOff" })
            .to_owned()
    };
    for (position, target) in HOME_ROWS.into_iter().enumerate() {
        let (key, icon, value, chevron) = match target {
            Target::DateToggle => ("date", "clock", toggle(preferences.show_date), false),
            Target::DateFormat => (
                "dateFormat",
                "text-cursor-input",
                preferences.date_format.label(language).to_owned(),
                true,
            ),
            Target::WeatherLocation => (
                "location",
                "location",
                preferences
                    .weather_location
                    .as_ref()
                    .map_or(String::new(), |place| {
                        assets
                            .fit_line(&place.name, text(18.4, 450, 0.), 170., 18.4)
                            .0
                    }),
                true,
            ),
            Target::WeatherTemperature => (
                "temperature",
                "thermometer",
                preferences.temperature_unit.symbol().to_owned(),
                true,
            ),
            Target::Setting(WEATHER_SETTING) => (
                "weather",
                "weather-partly-cloudy",
                toggle(preferences.show_weather),
                false,
            ),
            Target::Setting(FAVORITE_SIZE_SETTING) => (
                "favoriteSize",
                "heart",
                language.t(preferences.favorite_size.label_key()).to_owned(),
                false,
            ),
            Target::Setting(ROW_SIZE_SETTING) => (
                "rowSize",
                "grid",
                language.t(preferences.row_size.label_key()).to_owned(),
                false,
            ),
            Target::Setting(APP_NAMES_SETTING) => (
                "showAppNames",
                "type",
                toggle(preferences.show_app_names),
                false,
            ),
            Target::Setting(APP_SORTING_SETTING) => (
                "sorting",
                "arrow-up-down",
                language.t(preferences.app_sorting.label_key()).to_owned(),
                true,
            ),
            Target::Setting(QUIET_SETTING) => (
                "quietAfter",
                "eye-off",
                wait_label(language, preferences.quiet_after),
                false,
            ),
            Target::Setting(DIM_SETTING) => (
                "dimAfter",
                "weather-moon",
                wait_label(language, preferences.dim_after),
                false,
            ),
            Target::Setting(DIM_LEVEL_SETTING) => (
                "dimLevel",
                "tone",
                format!("{}%", preferences.dim_percent),
                false,
            ),
            _ => continue,
        };
        Row::setting(
            target,
            164.8 + position as f32 * 84. - state.scroll,
            language.t(key),
        )
        .icon(Some(icon))
        .value((!value.is_empty()).then_some(value.as_str()))
        .chevron(chevron)
        .draw(out, state, assets);
    }
}

/// System rows are painted top to bottom. If every glass surface is below all
/// preceding labels and decorations, all glass can share a draw before the labels.
fn group_row_surfaces(commands: &mut [Draw]) {
    let mut bottom: f32 = f32::NEG_INFINITY;
    for command in commands.iter() {
        let Some(bounds) = crate::damage::bounds(command) else {
            return;
        };
        if matches!(command, Draw::Glass(..)) {
            if bounds.y < bottom + 4. {
                return;
            }
        } else {
            bottom = bottom.max(bounds.y + bounds.h);
        }
    }
    commands.sort_by_key(|command| !matches!(command, Draw::Glass(..)));
}

fn inputs_settings(out: &mut Scene, state: &State, assets: &Assets) {
    let language = state.preferences.language;
    let s = state.scroll;
    for (index, input) in state.inventory.inputs.iter().enumerate() {
        let mode = state
            .preferences
            .input_modes
            .get(&input.id)
            .copied()
            .unwrap_or_default();
        Row::new(
            Target::InputMode(input.id.clone()),
            Rect::settings_row(164.8 + index as f32 * 102.7 - s, 90.7),
            state.preferences.input_title(input),
        )
        .icon(Some(&input_icon_asset(state, input)))
        .value(Some(language.t(match mode {
            InputMode::On => "stateOn",
            InputMode::Off => "stateOff",
            InputMode::Auto => "stateAuto",
        })))
        .description(Some(&input_status(
            input,
            state.preferences.input_name(input).is_some(),
            language,
        )))
        .chevron(true)
        .draw(out, state, assets);
    }
    let mut y = 164.8 + state.inventory.inputs.len() as f32 * 102.7 + 16. - s;
    if state.inventory.inputs.is_empty() {
        out.text(
            language.t("noInputs"),
            Rect::new(SETTINGS_X + 24., 165. - s, 1000., 26.),
            text(16.8, 400, 0.).leading(1.5),
            c(0xf5f5f5, 0.72),
            false,
        );
        y += 36.;
    }
    Row::setting(
        Target::Setting(3),
        y,
        if state.loading {
            language.t("refreshNotice")
        } else {
            language.t("refreshInputs")
        },
    )
    .icon(Some("refresh"))
    .draw(out, state, assets);
}

fn clock_settings(out: &mut Scene, state: &State, assets: &Assets) {
    let language = state.preferences.language;
    for (index, (target, key, value)) in [
        (
            Target::ClockFormat,
            "clockFormat",
            language.t(match state.preferences.clock_hour_24 {
                None => "stateAuto",
                Some(true) => "hour24",
                Some(false) => "hour12",
            }),
        ),
        (
            Target::ClockTimeFormat,
            "timeFormat",
            if state.preferences.show_seconds {
                "HH:MM:SS"
            } else {
                "HH:MM"
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        Row::setting(
            target,
            164.8 + index as f32 * 84. - state.scroll,
            language.t(key),
        )
        .value(Some(value))
        .chevron(true)
        .draw(out, state, assets);
    }
}

fn input_name_rows(out: &mut Scene, state: &State, assets: &Assets, id: &str, y: f32) {
    let language = state.preferences.language;
    let custom = state.preferences.input_names.get(id);
    let editing = state.text_input_active() && state.keyboard_field == TextField::InputName;
    let description = if editing {
        state.editing_display()
    } else {
        custom
            .cloned()
            .unwrap_or_else(|| language.t("inputNameHint").into())
    };
    Row::new(
        Target::InputRename,
        Rect::settings_row(y, 90.7),
        language.t("renameInput"),
    )
    .icon(Some("type"))
    .description(Some(&description))
    .draw(out, state, assets);
    if custom.is_some() {
        Row::setting(Target::InputNameReset, y + 102.7, language.t("clearName"))
            .icon(Some("refresh"))
            .draw(out, state, assets);
    }
    let icon = state.preferences.input_icon(id);
    let label = icon
        .and_then(|icon| {
            crate::model::INPUT_ICONS
                .iter()
                .find(|(known, _)| *known == icon)
        })
        .map_or("inputIconAutomatic", |(_, key)| *key);
    let preview = icon
        .or_else(|| {
            state
                .inventory
                .inputs
                .iter()
                .find(|input| input.id == id)
                .map(|input| input_icon(input, state.preferences.input_name(input)))
        })
        .unwrap_or("hdmi");
    Row::setting(
        Target::InputIcon,
        y + if custom.is_some() { 186.7 } else { 102.7 },
        language.t("inputIcon"),
    )
    .icon(Some(&format!("input-{preview}")))
    .value(Some(language.t(label)))
    .chevron(true)
    .draw(out, state, assets);
}

fn settings_surface(out: &mut Scene, rect: Rect, radius: f32) {
    out.glass(rect, radius);
    // Glass alone disappears on a black background.
    out.shape(rect, radius, c(0xffffff, 0.055));
}

fn input_icon_asset(state: &State, input: &Input) -> String {
    let prefs = &state.preferences;
    let icon = prefs
        .input_icon(&input.id)
        .unwrap_or_else(|| input_icon(input, prefs.input_name(input)));
    format!("input-{icon}")
}

/// A custom name such as "PS5" can choose the icon; otherwise the TV's label.
pub fn input_icon(input: &Input, custom: Option<&str>) -> &'static str {
    if input.is_usb_storage() {
        return "usb";
    }
    custom
        .map(device_icon)
        .filter(|icon| *icon != "hdmi")
        .unwrap_or_else(|| device_icon(&input.title))
}

fn device_icon(name: &str) -> &'static str {
    // TV labels can append a device category, e.g. "PS5 Game Console".
    // Match short aliases as words so unrelated names do not acquire branding.
    let playstation_alias = name.split(|ch: char| !ch.is_alphanumeric()).any(|word| {
        ["ps1", "ps2", "ps3", "ps4", "ps5"]
            .iter()
            .any(|alias| word.eq_ignore_ascii_case(alias))
    });
    let steam_alias = name
        .split(|ch: char| !ch.is_alphanumeric())
        .any(|word| word.eq_ignore_ascii_case("steam"));
    let name = name.to_lowercase().replace(' ', "");
    if playstation_alias
        || name.contains("playstation")
        || ["ps1", "ps2", "ps3", "ps4", "ps5"].contains(&name.as_str())
    {
        "playstation"
    } else if steam_alias {
        "steam"
    } else if name.contains("appletv") {
        "apple-tv"
    } else if name.contains("usb") {
        "usb"
    } else if name.contains("switch2") {
        "switch2"
    } else if name.contains("switch") {
        "switch"
    } else if name.contains("shield") {
        "shield"
    } else if name.contains("xbox") {
        "xbox"
    } else if name.contains("blu-ray") || name.contains("bluray") {
        "blu-ray"
    } else if name.contains("dvd") {
        "dvd"
    } else if name.contains("disk") || name.contains("disc") || name.contains("cdplayer") {
        "disk"
    } else if name.contains("sony") {
        "sony"
    } else if name.contains("console") {
        "console"
    } else if ["pc", "computer", "laptop"]
        .iter()
        .any(|part| name.contains(part))
    {
        "computer"
    } else if ["stream", "fire", "roku"]
        .iter()
        .any(|part| name.contains(part))
    {
        "streamer"
    } else {
        "hdmi"
    }
}
pub(crate) fn input_status_color(input: &Input) -> u32 {
    match (input.connected, input.signal) {
        (Some(true), Some(false)) => 0xf5b84b,
        (Some(true), _) => 0x60e6a0,
        _ => 0x8c949c,
    }
}

/// Detail under an input title: the TV's own label (when connected and not just
/// the port), the port when a custom name replaces it, then the status.
pub fn input_status(input: &Input, renamed: bool, language: Language) -> String {
    let mut parts = vec![];
    if input.connected == Some(true)
        && input.title != input.port
        && (!input.is_usb_storage() || renamed)
    {
        parts.push(input.title.as_str());
    }
    if renamed {
        parts.push(input.port.as_str());
    }
    parts.push(match input.connected {
        Some(false) => language.t("noDevice"),
        None => language.t("externalInput"),
        Some(true) if input.signal == Some(false) => language.t("noSignal"),
        Some(true) => language.t("connected"),
    });
    parts.join(" · ")
}

struct EmptyState<'a> {
    rect: Rect,
    icon: &'a str,
    title: &'a str,
    hint: &'a str,
    action: Option<Target>,
}
fn empty(out: &mut Scene, state: &State, assets: &Assets, content: EmptyState<'_>) {
    let EmptyState {
        rect,
        icon,
        title,
        hint,
        action,
    } = content;
    out.shape(rect, 17.6, c(0xffffff, 0.02));
    out.border(rect, 17.6, 1., c(0xffffff, 0.05));
    let center = rect.x + rect.w / 2.;
    let top = rect.y
        + if action.is_some() {
            33.
        } else {
            (rect.h - 123.2) / 2.
        };
    out.icon(
        assets,
        icon,
        Rect::new(center - 17.6, top, 35.2, 35.2),
        c(0xd8d8d8, 0.60),
    );
    out.text(
        title,
        Rect::new(rect.x + 32., top + 52., rect.w - 64., 31.),
        text(24., 550, -0.035),
        WHITE,
        true,
    );
    out.text(
        hint,
        Rect::new(center - 352., top + 97.6, 704., 64.),
        text(16., 400, 0.).leading(1.6),
        c(0xf5f5f5, 0.72),
        true,
    );
    if let Some(target) = action {
        let label = state.preferences.language.t(if target == Target::Retry {
            "retry"
        } else {
            "exploreApps"
        });
        let width = assets.width(label, text(15.2, 600, 0.)) + 72.;
        let button = Rect::new(center - width / 2., top + 144.8, width, 46.8);
        out.shape(button, 11.2, c(0xededed, 1.));
        if state.focus == target {
            out.border(button.inset(-7.), 18.2, 2., WHITE);
        }
        out.text(
            label,
            Rect::new(button.x + 20.8, button.y + 14.4, button.w - 72., 18.4),
            text(15.2, 600, 0.),
            c(0x242424, 1.),
            false,
        );
        out.icon(
            assets,
            "arrow",
            Rect::new(button.x + button.w - 38.4, button.y + 14.6, 17.6, 17.6),
            c(0x242424, 1.),
        );
        out.control(target, button, true);
    }
}

fn options(out: &mut Scene, state: &State, assets: &Assets, id: &str, anchor: Option<Rect>) {
    let language = state.preferences.language;
    let background = matches!(state.overlay, Some(Overlay::BackgroundOptions { .. }));
    let app = state.inventory.apps.iter().find(|app| app.id == id);
    let favorite = state
        .preferences
        .favorites(&state.inventory.apps)
        .iter()
        .any(|item| item == id);
    let deletable = if background {
        state.can_delete_background(id) && state.deleting_wallpaper.is_none()
    } else {
        crate::platform::can_uninstall(id)
    };
    // Move works where the icon stands: in one of Home's own rows.
    let in_row = !favorite && state.in_home_row(id);
    let movable = !background
        && state.can_move_app()
        && (favorite || in_row)
        && !state.preferences.hidden.iter().any(|item| item == id);
    let count = if background {
        1 + usize::from(deletable)
    } else {
        4 + usize::from(movable) + usize::from(deletable)
    };
    let height = 22.4 + count as f32 * 76.8;
    let card = anchor.unwrap_or(Rect::new(460., 380., 256., 153.6));
    let x = if card.x + card.w + 32. + 520. <= 1836. {
        card.x + card.w + 32.
    } else {
        (card.x - 552.).max(84.)
    };
    let panel = Rect::new(x, card.y.clamp(164., 974. - height), 520., height);
    // Lift the selected card out of the dimmed grid without moving its hit region.
    if background {
        let path = state
            .wallpapers
            .iter()
            .find(|item| item.id == id)
            .map_or_else(
                || assets.path(format!("thumbnails/{id}.jpg")),
                |item| item.thumbnail(),
            );
        out.image(path, card, 16., false);
        out.border(card, 16., 1., c(0xffffff, 0.086));
    } else if let Some(app) = app {
        let radius = if card.w == card.h {
            card.w * ICON_RADIUS
        } else {
            APP_CARD_RADIUS
        };
        let favorite_color = app_face(out, assets, app, card, language, radius);
        if favorite && card.w != card.h {
            favorite_badge(out, assets, card, favorite_color);
        }
    }
    let panel_start = out.draw.len();
    out.modal = Some(panel);
    out.shadow(panel, 27.2, 120., 25., 0.47);
    out.modal_surface(panel, 27.2);
    out.border(panel, 27.2, 1., c(0xffffff, 0.12));
    let hidden = state.preferences.hidden.iter().any(|item| item == id);
    let actions = if background {
        let mut actions = vec![(Target::UseBackground, language.t("useBackground"))];
        if deletable {
            actions.push((Target::DeleteBackground, language.t("deleteBackground")));
        }
        actions
    } else {
        let mut actions: Vec<_> = vec![
            (Target::OpenApp, language.t("open")),
            (
                Target::Option(0),
                if favorite {
                    language.t("removeFavorite")
                } else {
                    language.t("addFavorite")
                },
            ),
            (
                Target::Option(3),
                language.t(if in_row { "removeRow" } else { "addRow" }),
            ),
            (
                Target::Option(1),
                language.t(if hidden { "showApp" } else { "hideApp" }),
            ),
            (Target::Option(2), language.t("deleteApp")),
        ]
        .into_iter()
        .take(if deletable { 5 } else { 4 })
        .collect();
        if movable {
            actions.insert(3, (Target::MoveApp, language.t("move")));
        }
        actions
    };
    for (row, (target, label)) in actions.into_iter().enumerate() {
        let rect = Rect::new(
            panel.x + 16.,
            panel.y + 16. + row as f32 * 76.8,
            panel.w - 32.,
            67.2,
        );
        let focused = state.focus == target;
        let destructive = matches!(target, Target::Option(2) | Target::DeleteBackground);
        let label_style = text(20.8, 600, -0.02);
        let label_height = label_style.size * label_style.line_height;
        let label_color = if destructive || !focused {
            WHITE
        } else {
            c(0x242424, 1.)
        };
        out.shape(
            rect,
            12.,
            if destructive {
                c(0xd63b35, if focused { 1. } else { 0.25 })
            } else {
                c(0xffffff, if focused { 0.96 } else { 0.10 })
            },
        );
        out.text(
            label,
            Rect::new(
                rect.x + 24.,
                rect.y + (rect.h - label_height) / 2.,
                rect.w - 88.,
                label_height,
            ),
            label_style,
            label_color,
            false,
        );
        out.icon(
            assets,
            match &target {
                Target::OpenApp => "arrow",
                Target::UseBackground => "check",
                Target::MoveApp => "left",
                Target::Option(0) => {
                    if favorite {
                        "heart-filled"
                    } else {
                        "heart"
                    }
                }
                Target::Option(3) => "house",
                Target::Option(1) => {
                    if hidden {
                        "eye"
                    } else {
                        "eye-off"
                    }
                }
                _ => "circle-minus",
            },
            Rect::new(rect.x + rect.w - 45.6, rect.y + 22.8, 21.6, 21.6),
            label_color,
        );
        out.control(target, rect, false);
    }
    if let Some(opened) = state.panel_started {
        out.fade(
            panel_start,
            (opened.elapsed().as_secs_f32() / 0.12).min(1.),
            1.,
        );
    }
}

fn delete_confirmation(out: &mut Scene, state: &State, assets: &Assets, id: &str) {
    let language = state.preferences.language;
    let background = matches!(state.overlay, Some(Overlay::BackgroundDelete { .. }));
    let deleting = if background {
        state.deleting_wallpaper.as_deref() == Some(id)
    } else {
        state.uninstalling.as_deref() == Some(id)
    };
    let warning_key = if background {
        "deleteBackgroundWarning"
    } else {
        "deleteAppWarning"
    };
    let deleting_key = if background {
        "deletingBackground"
    } else {
        "deletingApp"
    };
    let delete_key = if background {
        "deleteBackground"
    } else {
        "deleteApp"
    };
    let title = state
        .inventory
        .apps
        .iter()
        .find(|app| app.id == id)
        .map_or(id, |app| app.title.as_str());
    let warning = language.format(warning_key, &[("app", title)]);
    destructive_confirmation(
        out,
        state,
        assets,
        &warning,
        language.t(deleting_key),
        delete_key,
        deleting,
    );
}

fn destructive_confirmation(
    out: &mut Scene,
    state: &State,
    assets: &Assets,
    warning: &str,
    progress: &str,
    confirm_key: &str,
    busy: bool,
) {
    let language = state.preferences.language;
    let body_style = text(20.8, 600, -0.02).leading(1.5);
    // Status changes must not move the confirmation buttons under the pointer.
    let body_height = assets
        .lines(warning, body_style, 568.)
        .max(assets.lines(progress, body_style, 568.))
        .max(1) as f32
        * 31.2;
    let height = 244. + body_height;
    let panel = Rect::new(640., (1080. - height) / 2., 640., height);
    out.modal = Some(panel);
    out.shadow(panel, 28., 100., 24., 0.47);
    out.modal_surface(panel, 28.);
    out.border(panel, 28., 1., c(0xffffff, 0.12));
    out.text(
        if busy { progress } else { warning },
        Rect::new(panel.x + 36., panel.y + 36., 568., body_height),
        body_style,
        c(0xf5f5f5, 0.75),
        true,
    );
    for (index, (target, label)) in [
        (Target::ConfirmDelete, confirm_key),
        (Target::CancelDelete, "cancel"),
    ]
    .into_iter()
    .enumerate()
    {
        let rect = Rect::new(
            panel.x + 28.,
            panel.y + panel.h - 184. + index as f32 * 80.,
            panel.w - 56.,
            68.,
        );
        let focused = state.focus == target;
        let disabled = target == Target::ConfirmDelete && busy;
        let label_style = text(20.8, 600, -0.02);
        let label_height = label_style.size * label_style.line_height;
        out.shape(
            rect,
            14.,
            if index == 0 {
                c(
                    0xd63b35,
                    if disabled {
                        0.15
                    } else if focused {
                        1.
                    } else {
                        0.25
                    },
                )
            } else {
                c(0xffffff, if focused { 0.96 } else { 0.10 })
            },
        );
        out.text(
            language.t(label),
            Rect::new(
                rect.x + 20.,
                rect.y + (rect.h - label_height) / 2.,
                rect.w - 40.,
                label_height,
            ),
            label_style,
            if index == 1 && focused {
                c(0x242424, 1.)
            } else {
                WHITE
            },
            true,
        );
        if !disabled {
            out.control(target, rect, false);
        }
    }
}

fn keyboard(out: &mut Scene, state: &State, assets: &Assets) {
    let language = state.preferences.language;
    let panel = Rect::new(350., 290., 1220., 530.);
    out.modal = Some(panel);
    out.shadow(panel, 27.2, 90., 20., 0.45);
    out.modal_surface(panel, 27.2);
    out.border(panel, 27.2, 1., c(0xffffff, 0.12));
    out.text(
        match state.keyboard_field {
            TextField::Location => language.t("cityPostcode"),
            TextField::InputName => language.t("inputName"),
            TextField::MapperSearch => language.t("mapperSearch"),
        },
        Rect::new(389., 324., 1000., 44.),
        text(37.6, 500, -0.055).leading(1.1),
        WHITE,
        false,
    );
    let close = Rect::new(1497., 328., 33.6, 33.6);
    out.icon(assets, "close", close.inset(7.6), WHITE);
    out.control(Target::CloseDialog, close, false);
    if state.focus == Target::CloseDialog {
        out.border(close, 16.8, 2., WHITE);
    }
    // The Latin entry field and keys stay left to right in a mirrored layout.
    let (ltr_draw, ltr_controls) = (out.draw.len(), out.controls.len());
    out.glass(Rect::new(389., 390., 1142., 56.), 28.);
    out.icon(
        assets,
        "search",
        Rect::new(409., 408., 20., 20.),
        c(0xeeeeee, 0.73),
    );
    out.text(
        state.editing_display(),
        Rect::new(446., 406., 1058., 25.),
        text(20.8, 400, -0.02),
        WHITE,
        false,
    );
    for index in 0..KEYS.len() {
        let key = state.keyboard_key(index);
        let label = match key {
            "Space" => language.t("space"),
            "Delete" => language.t("delete"),
            "Clear" => language.t("clear"),
            "Done" => language.t("done"),
            _ => key,
        };
        let rect = Rect::new(
            389. + (index % 10) as f32 * 115.6,
            474. + (index / 10) as f32 * 74.,
            101.6,
            60.,
        );
        let focused = state.focus == Target::Key(index);
        out.pill(rect, focused, false);
        let mut style = text(18.4, 550, -0.02);
        let width = assets.width(label, style);
        if width > rect.w - 12. {
            style.size *= (rect.w - 12.) / width;
        }
        out.text(
            label,
            Rect::new(rect.x, rect.y + 18., rect.w, 25.),
            style,
            if focused { c(0x2c2c2c, 1.) } else { WHITE },
            true,
        );
        out.control(Target::Key(index), rect, false);
    }
    out.keep_ltr(ltr_draw, ltr_controls);
}

fn toast(out: &mut Scene, state: &State, assets: &Assets, notice: &str) {
    let start = out.draw.len();
    let notice = notice.trim_end_matches(['.', '。']);
    let style = text(20.8, 550, -0.02);
    let width = (assets.width(notice, style).ceil() + 42.).clamp(42., 1856.);
    let text_height =
        assets.lines(notice, style, width - 40.) as f32 * style.size * style.line_height;
    let height = 20. + text_height;
    // Home's icons and their names stand at the bottom.
    let top = if state.page == Page::Home {
        51.2
    } else {
        1080. - 51.2 - height
    };
    let rect = Rect::new(960. - width / 2., top, width, height);
    out.shadow(rect, 16., 18., 4., 0.06);
    out.shape(rect, 16., c(0x26272b, 0.97));
    out.text(
        notice,
        Rect::new(rect.x + 20., rect.y + 10., width - 40., text_height),
        style,
        WHITE,
        true,
    );
    if state.focus == Target::DismissNotice {
        out.border(rect, 16., 2., WHITE);
    }
    if state.overlay.is_none() {
        out.control(Target::DismissNotice, rect, false);
    }
    if !state.preferences.reduced_motion
        && let Some((_, opened)) = &state.notice
    {
        out.fade(start, (opened.elapsed().as_secs_f32() / 0.12).min(1.), 1.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Input, InputMode, Preferences, demo_inventory};

    #[test]
    fn hungarian_home_renders_localized_date_and_honors_date_toggle() {
        let assets = assets();
        let mut state = State::new(Preferences {
            language: Language::Hu,
            ..Default::default()
        });
        state.set_inventory(demo_inventory(), None);
        let now = OffsetDateTime::parse(
            "2026-10-21T20:41:00+02:00",
            &time::format_description::well_known::Rfc3339,
        )
        .unwrap();
        assert!(state.preferences.show_date);
        for visible in [true, false] {
            state.preferences.show_date = visible;
            let rendered = scene(&state, &assets, now);
            assert_eq!(
                rendered.draw.iter().any(|draw| matches!(draw,
                    Draw::Text(label, ..) if label == "2026. október 21., szerda"
                )),
                visible
            );
        }
    }

    #[test]
    fn input_dropdown_rows_and_names_fit_every_language() {
        let assets = assets();
        let mut state = State::new(Preferences::default());
        let mut inventory = demo_inventory();
        // The longest status per card: renamed, no signal, no device, unknown cable.
        inventory.inputs[0].signal = Some(false);
        inventory.inputs.push(Input {
            id: "com.webos.app.hdmi4".into(),
            title: "HDMI 4".into(),
            port: "HDMI 4".into(),
            connected: None,
            signal: None,
        });
        state.set_inventory(inventory, None);
        state
            .preferences
            .set_input_name("com.webos.app.hdmi1", "PS5");
        // The widest custom name allowed (W is the widest test glyph) must ellipsize.
        let widest = "W".repeat(crate::model::INPUT_NAME_LIMIT);
        state
            .preferences
            .set_input_name("com.webos.app.hdmi2", &widest);
        for id in ["com.webos.app.hdmi3", "com.webos.app.hdmi4"] {
            state
                .preferences
                .input_modes
                .insert(id.into(), InputMode::On);
        }
        for language in Language::ALL {
            state.preferences.language = language;
            let mut scene = Scene::new();
            state.overlay = Some(Overlay::Inputs);
            corner_menu(&mut scene, &state, &assets);
            let cards: Vec<_> = scene
                .controls
                .iter()
                .filter(|control| matches!(control.target, Target::Input(_)))
                .map(|control| control.rect)
                .collect();
            assert_eq!(cards.len(), 4);
            assert!(cards.iter().all(|card| card.x == cards[0].x));
            assert!(
                cards
                    .windows(2)
                    .all(|pair| pair[0].y + pair[0].h < pair[1].y)
            );
            assert!(scene.draw.iter().any(|draw| matches!(
                draw,
                Draw::Text(value, _, style, ..) if value.starts_with('W') && value.ends_with('…')
                    && style.size == 18.
            )));
            for draw in &scene.draw {
                let Draw::Text(value, rect, style, ..) = draw else {
                    continue;
                };
                if !cards.iter().any(|card| {
                    rect.x >= card.x
                        && rect.x + rect.w <= card.x + card.w
                        && rect.y > card.y
                        && rect.y < card.y + card.h
                }) {
                    continue;
                }
                // One line, still readable from the couch.
                assert!(
                    assets.width(value, *style) <= rect.w,
                    "{language:?}: {value}"
                );
                assert!(
                    style.size >= 14.,
                    "{language:?}: {value} at {}px",
                    style.size
                );
            }
        }
    }

    #[test]
    fn playstation_input_aliases_allow_device_categories() {
        for label in [
            "PS5 Game Console",
            "ps4 game console",
            "Sony PS5 (Game Console)",
            "PS3 - Console",
            "PS2",
            "PS1",
            "PS 5",
            "PlayStation 5 Game Console",
        ] {
            assert_eq!(device_icon(label), "playstation", "{label}");
        }
        assert_eq!(device_icon("Game Console"), "console");
        assert_eq!(device_icon("PS50 Game Console"), "console");
        assert_eq!(device_icon("UPS5"), "hdmi");

        let mut input = demo_inventory().inputs.remove(0);
        input.title = "PS5 Game Console".into();
        assert_eq!(input_icon(&input, None), "playstation");
        assert_eq!(input_icon(&input, Some("Living room")), "playstation");
        input.title = "Game Console".into();
        assert_eq!(input_icon(&input, Some("PS5 Game Console")), "playstation");
        assert_eq!(input_icon(&input, Some("Xbox")), "xbox");
    }

    fn assets() -> Assets {
        Assets {
            root: PathBuf::new(),
            version: "test".into(),
            metrics: BTreeMap::from([
                (
                    "display-500".into(),
                    crate::font_metrics::Advances::Individual(BTreeMap::from([('W', 1.)])),
                ),
                (
                    "500".into(),
                    crate::font_metrics::Advances::Individual(BTreeMap::from([('W', 1.2)])),
                ),
                (
                    "fallback-500".into(),
                    crate::font_metrics::Advances::Individual(BTreeMap::from([
                        ('界', 1.),
                        ('한', 1.),
                    ])),
                ),
            ]),
            artwork: crate::app_artwork::Service::new(false),
        }
    }

    #[test]
    fn settings_breadcrumbs_use_equal_gaps_and_only_highlight_the_leaf() {
        let assets = assets();
        let mut state = State::new(Preferences::default());
        state.open(2);
        state.section = 2;
        state.subpage = Some(Subpage::DateFormat);
        for language in Language::ALL {
            state.preferences.language = language;
            for focused in [false, true] {
                state.focus = if focused {
                    Target::Sidebar(2)
                } else {
                    Target::Setting(1)
                };
                let mut scene = Scene::new();
                settings_sidebar(&mut scene, &state, &assets);
                let parts: Vec<_> = scene
                    .draw
                    .iter()
                    .filter_map(|draw| match draw {
                        Draw::Text(label, rect, style, color, _)
                            if (rect.y - 272.3).abs() < 0.001 =>
                        {
                            Some((label, rect, style, color))
                        }
                        _ => None,
                    })
                    .collect();
                assert_eq!(parts.len(), 2);
                assert!(parts[1].3[3] > parts[0].3[3]);
                let chevrons: Vec<_> = scene
                    .draw
                    .iter()
                    .filter_map(|draw| match draw {
                        Draw::TintedImage(_, rect, _, _, color)
                            if (rect.y - 275.8).abs() < 0.001 =>
                        {
                            assert_eq!(color, parts[0].3);
                            Some(rect)
                        }
                        _ => None,
                    })
                    .collect();
                assert_eq!(chevrons.len(), 1);
                for (index, chevron) in chevrons.iter().enumerate() {
                    let (label, rect, style, _) = parts[index];
                    let left_gap = chevron.x - rect.x - assets.width(label, *style);
                    let right_gap = parts[index + 1].1.x - chevron.x - chevron.w;
                    assert!((left_gap - 6.).abs() < 0.001);
                    assert!((right_gap - 6.).abs() < 0.001);
                }
            }
        }
    }

    #[test]
    fn fitting_remeasures_when_shrinking_changes_the_optical_font() {
        let assets = assets();
        let greeting = "W".repeat(100);
        let fitted = assets.fit_text(&greeting, text(90.4, 500, -0.065), 1500.);
        assert!(fitted.size < 32.);
        assert!(assets.width(&greeting, fitted) < 1500.);
        assert_eq!(assets.lines(&greeting, fitted, 1500.), 1);
    }
}
