//! The minimal Home: a favorites row, a second row revealed with Down, and Quiet mode.
use super::*;

pub const HOME_BOTTOM: f32 = 76.;
pub const HOME_NAME_GAP: f32 = 14.;
pub const HOME_NAME_HEIGHT: f32 = 30.;
/// Space between the two rows, including the focus ring of either.
const HOME_ROW_GAP: f32 = 46.;
/// Without an own selection the second row offers this many apps.
const HOME_ROW_DEFAULT: usize = 10;

const HIDE_SECONDS: f32 = 0.7;
const DIM_SECONDS: f32 = 2.;
const WAKE_SECONDS: f32 = 0.18;
/// Clock positions relative to its place, one per minute. Neighbours differ by a few pixels
/// and the whole walk stays inside the safe area.
const CLOCK_WALK: [(f32, f32); 12] = [
    (0., 0.),
    (4., 2.),
    (8., 5.),
    (12., 8.),
    (15., 12.),
    (11., 15.),
    (6., 13.),
    (2., 10.),
    (-3., 7.),
    (-7., 4.),
    (-9., 0.),
    (-5., -3.),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeRow {
    Favorites,
    More,
}

/// One horizontal row of square icons, in logical pixels.
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    pub size: f32,
    pub pitch: f32,
    pub left: f32,
    pub y: f32,
    pub scroll: f32,
    pub max_scroll: f32,
}

impl Strip {
    pub fn rect(&self, index: usize) -> Rect {
        Rect::new(
            self.left + index as f32 * self.pitch - self.scroll,
            self.y,
            self.size,
            self.size,
        )
    }
}

/// How far the screen has gone quiet: 0 is the ordinary Home.
pub struct Quiet {
    last_input: Instant,
    pub hidden: f32,
    pub dimmed: f32,
}

impl Default for Quiet {
    fn default() -> Self {
        Self {
            last_input: Instant::now(),
            hidden: 0.,
            dimmed: 0.,
        }
    }
}

fn smooth(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

fn approach(value: &mut f32, goal: f32, step: f32) -> bool {
    if *value == goal {
        return false;
    }
    *value = if goal > *value {
        (*value + step).min(goal)
    } else {
        (*value - step).max(goal)
    };
    true
}

impl State {
    // ---- Rows -------------------------------------------------------------------------

    /// The second row: the owner's choice, or the first other apps until there is one.
    pub fn row_apps(&self) -> Vec<&App> {
        let favorites = self.preferences.favorites(&self.inventory.apps);
        let shown =
            |app: &&App| !self.preferences.hidden.contains(&app.id) && !favorites.contains(&app.id);
        if let Some(ids) = &self.preferences.home_row {
            return ids
                .iter()
                .filter_map(|id| self.inventory.apps.iter().find(|app| &app.id == id))
                .filter(shown)
                .collect();
        }
        let mut apps: Vec<_> = self.inventory.apps.iter().filter(shown).collect();
        apps.sort_by_cached_key(|app| self.preferences.app_sort_key(app));
        apps.truncate(HOME_ROW_DEFAULT);
        apps
    }

    pub fn home_apps(&self, row: HomeRow) -> Vec<&App> {
        match row {
            HomeRow::Favorites => self.favorite_apps(),
            HomeRow::More => self.row_apps(),
        }
    }

    pub fn in_home_row(&self, id: &str) -> bool {
        self.row_apps().iter().any(|app| app.id == id)
    }

    /// Adds or removes an app from the second row, fixing the automatic choice first.
    pub(super) fn toggle_home_row(&mut self, id: &str) -> bool {
        let mut ids: Vec<_> = self.row_apps().iter().map(|app| app.id.clone()).collect();
        let present = ids.iter().any(|known| known == id);
        if present {
            ids.retain(|known| known != id);
        } else {
            let mut favorites = self.preferences.favorites(&self.inventory.apps);
            favorites.retain(|known| known != id);
            self.preferences.favorites = Some(favorites);
            self.preferences.hidden.retain(|known| known != id);
            ids.push(id.to_owned());
        }
        self.preferences.home_row = Some(ids);
        !present
    }

    /// Down from the favorites shows the second row. Without favorites it is always there.
    pub fn row_shown(&self) -> bool {
        self.row_open || self.favorite_apps().is_empty()
    }

    pub fn row_progress(&self) -> f32 {
        smooth(self.row_visibility)
    }

    fn name_height(&self) -> f32 {
        if self.preferences.show_app_names {
            HOME_NAME_GAP + HOME_NAME_HEIGHT
        } else {
            0.
        }
    }

    pub fn strip(&self, row: HomeRow) -> Strip {
        self.strip_for(row, self.home_apps(row).len())
    }

    pub fn strip_for(&self, row: HomeRow, count: usize) -> Strip {
        let bottom = 1080. - HOME_BOTTOM - self.name_height();
        let row_size = self.preferences.row_size.pixels();
        let row_y = bottom - row_size;
        let (size, y, scroll) = match row {
            HomeRow::More => (
                row_size,
                row_y + 36. * (1. - self.row_progress()),
                self.row_scroll,
            ),
            HomeRow::Favorites => {
                let size = self.preferences.favorite_size.pixels();
                let closed = bottom - size;
                let open = row_y - HOME_ROW_GAP - self.name_height() - size;
                (
                    size,
                    closed + (open - closed) * self.row_progress(),
                    self.home_scroll,
                )
            }
        };
        let gap = (size * 0.2).round().max(28.);
        let pitch = size + gap;
        let width = (count as f32 * pitch - gap).max(0.);
        let room = HOME_STRIP_RIGHT - HOME_STRIP_LEFT;
        let max_scroll = (width - room).max(0.);
        Strip {
            size,
            pitch,
            left: if max_scroll > 0. {
                HOME_STRIP_LEFT
            } else {
                (1920. - width) / 2.
            },
            y,
            scroll: scroll.clamp(0., max_scroll),
            max_scroll,
        }
    }

    /// The part of the screen a row draws and takes pointer input in.
    pub fn strip_viewport(&self, row: HomeRow) -> Rect {
        let strip = self.strip_for(row, 0);
        Rect::new(
            HOME_STRIP_LEFT - 30.,
            strip.y - 40.,
            HOME_STRIP_RIGHT - HOME_STRIP_LEFT + 60.,
            strip.size + self.name_height() + 80.,
        )
    }

    pub fn home_target(row: HomeRow, id: &str) -> Target {
        match row {
            HomeRow::Favorites => Target::App(id.to_owned()),
            HomeRow::More => Target::RowApp(id.to_owned()),
        }
    }

    pub(super) fn home_focus(&self) -> Option<(HomeRow, usize)> {
        self.home_focus_of(&self.focus)
    }

    /// The row and place a menu was opened from, when that was one of Home's rows.
    pub(super) fn home_focus_of(&self, target: &Target) -> Option<(HomeRow, usize)> {
        if self.page != Page::Home {
            return None;
        }
        let (row, id) = match target {
            Target::App(id) => (HomeRow::Favorites, id),
            Target::RowApp(id) => (HomeRow::More, id),
            _ => return None,
        };
        self.home_apps(row)
            .iter()
            .position(|app| &app.id == id)
            .map(|index| (row, index))
    }

    /// The app of `row` nearest to a horizontal position, for moving between rows.
    pub(super) fn nearest(&self, row: HomeRow, x: f32) -> Option<Target> {
        let apps = self.home_apps(row);
        let strip = self.strip_for(row, apps.len());
        apps.iter()
            .enumerate()
            .min_by(|a, b| {
                let away = |index| (strip.rect(index).center().0 - x).abs();
                away(a.0).total_cmp(&away(b.0))
            })
            .map(|(_, app)| Self::home_target(row, &app.id))
    }

    pub fn scroll_home(&mut self, row: HomeRow, delta: f32) {
        let strip = self.strip(row);
        let next = (strip.scroll + delta).clamp(0., strip.max_scroll);
        let scroll = match row {
            HomeRow::Favorites => &mut self.home_scroll,
            HomeRow::More => &mut self.row_scroll,
        };
        if *scroll != next {
            *scroll = next;
            self.dirty = true;
        }
    }

    /// Scrolls just enough to show the focused icon completely.
    pub(super) fn reveal_home_focus(&mut self) {
        let Some((row, index)) = self.home_focus() else {
            return;
        };
        let rect = self.strip(row).rect(index);
        if rect.x < HOME_STRIP_LEFT {
            self.scroll_home(row, rect.x - HOME_STRIP_LEFT);
        } else if rect.x + rect.w > HOME_STRIP_RIGHT {
            self.scroll_home(row, rect.x + rect.w - HOME_STRIP_RIGHT);
        }
    }

    pub(super) fn close_row(&mut self) {
        self.row_open = false;
        self.row_scroll = 0.;
    }

    /// Arrow keys on either Home row. Returns whether the key was used.
    pub(super) fn navigate_home(&mut self, direction: Direction, controls: &[Control]) -> bool {
        let Some((row, index)) = self.home_focus() else {
            return false;
        };
        let apps = self.home_apps(row);
        let x = self.strip_for(row, apps.len()).rect(index).center().0;
        match (direction, row) {
            (Direction::Left | Direction::Right, _) => {
                let count = apps.len();
                let next = if matches!(direction, Direction::Left) {
                    (index + count - 1) % count
                } else {
                    (index + 1) % count
                };
                let target = Self::home_target(row, &apps[next].id);
                self.focus(target, controls);
            }
            (Direction::Up, HomeRow::More) => {
                if let Some(target) = self.nearest(HomeRow::Favorites, x) {
                    self.close_row();
                    self.focus(target, controls);
                } else {
                    self.focus(self.first_input_target(), controls);
                }
            }
            (Direction::Up, HomeRow::Favorites) => {
                self.focus(self.first_input_target(), controls);
            }
            (Direction::Down, HomeRow::Favorites) if !self.row_apps().is_empty() => {
                self.row_open = true;
                if let Some(target) = self.nearest(HomeRow::More, x) {
                    self.focus(target, controls);
                }
            }
            (Direction::Down, _) => self.open_apps(),
        }
        true
    }

    pub(super) fn open_apps(&mut self) {
        if self.drawer_apps().is_empty() {
            return;
        }
        self.open(1);
        self.focus = self.first_content();
    }

    /// Back from the app list to where Down opened it.
    pub(super) fn leave_apps(&mut self, x: f32) {
        self.open(0);
        if let Some(target) = self.nearest(HomeRow::More, x) {
            self.row_open = true;
            self.focus = target;
        }
    }

    /// Swaps the app being moved with its visible neighbour in its own row.
    pub(super) fn move_app(&mut self, id: &str, direction: Direction) -> bool {
        let row = if self.favorite_apps().iter().any(|app| app.id == id) {
            HomeRow::Favorites
        } else {
            HomeRow::More
        };
        let visible: Vec<_> = self
            .home_apps(row)
            .iter()
            .map(|app| app.id.clone())
            .collect();
        let Some(index) = visible.iter().position(|known| known == id) else {
            return false;
        };
        let next = match direction {
            Direction::Left => index.saturating_sub(1),
            Direction::Right => (index + 1).min(visible.len() - 1),
            _ => index,
        };
        if next == index {
            return false;
        }
        // Uninstalled or hidden apps keep their saved places between the visible ones.
        let mut ids = match row {
            HomeRow::Favorites => self.preferences.favorites(&self.inventory.apps),
            HomeRow::More => self
                .preferences
                .home_row
                .clone()
                .unwrap_or_else(|| visible.clone()),
        };
        let slot = |wanted: &str| ids.iter().position(|known| known == wanted);
        if let (Some(a), Some(b)) = (slot(id), slot(&visible[next])) {
            ids.swap(a, b);
        }
        match row {
            HomeRow::Favorites => self.preferences.favorites = Some(ids),
            HomeRow::More => self.preferences.home_row = Some(ids),
        }
        self.reveal_home_focus();
        self.dirty = true;
        true
    }

    // ---- Quiet mode -------------------------------------------------------------------

    /// Only an untouched Home goes quiet, never Settings, a menu or an app being moved.
    fn may_rest(&self) -> bool {
        self.page == Page::Home
            && self.overlay.is_none()
            && self.moving.is_none()
            && !self.launching
            && !self.loading
            && self.uninstalling.is_none()
    }

    fn quiet_goals(&self, idle: Duration) -> (f32, f32) {
        let after = self.preferences.quiet_after;
        if after == 0 || !self.may_rest() {
            return (0., 0.);
        }
        let idle = idle.as_secs();
        let hidden = idle >= u64::from(after);
        // Dimming follows hiding, even when its own time is shorter.
        let dim = self.preferences.dim_after;
        let dimmed = hidden && dim > 0 && idle >= u64::from(dim);
        (f32::from(u8::from(hidden)), f32::from(u8::from(dimmed)))
    }

    pub fn is_quiet(&self) -> bool {
        self.quiet_goals(self.quiet.last_input.elapsed()).0 > 0.
    }

    pub(super) fn tick_quiet(&mut self, dt: f32) {
        if !self.may_rest() {
            // The wait starts again when Home is back.
            self.quiet.last_input = Instant::now();
        }
        let (hidden, dimmed) = self.quiet_goals(self.quiet.last_input.elapsed());
        if hidden > 0. && self.quiet.hidden == 0. {
            // Come back to just the favorites, like opening Home.
            self.close_row();
            self.hover = None;
            self.pressed = None;
            self.pointer = false;
            self.focus = self.first_content();
            self.dirty = true;
        }
        let instant = self.preferences.reduced_motion;
        let step = |goal: f32, seconds: f32| {
            if instant {
                1.
            } else {
                dt / if goal > 0. { seconds } else { WAKE_SECONDS }
            }
        };
        let changed = approach(&mut self.quiet.hidden, hidden, step(hidden, HIDE_SECONDS))
            | approach(&mut self.quiet.dimmed, dimmed, step(dimmed, DIM_SECONDS));
        self.dirty |= changed;
    }

    pub(super) fn quiet_animating(&self) -> bool {
        let goals = self.quiet_goals(self.quiet.last_input.elapsed());
        (self.quiet.hidden, self.quiet.dimmed) != goals
    }

    /// Any key, click or pointer movement. True when it only woke the screen: the caller
    /// then drops the press, so nothing opens by accident.
    pub fn wake(&mut self) -> bool {
        let quiet = self.is_quiet();
        self.quiet.last_input = Instant::now();
        self.dirty |= quiet;
        quiet
    }

    /// Coming back from another app starts with an ordinary, bright Home.
    pub fn wake_now(&mut self) {
        self.quiet = Quiet::default();
        self.dirty = true;
    }

    pub fn rest(&mut self, idle: Duration) {
        if let Some(earlier) = Instant::now().checked_sub(idle) {
            self.quiet.last_input = earlier;
        }
    }

    pub fn quiet_hidden(&self) -> f32 {
        smooth(self.quiet.hidden)
    }

    /// Opacity of the black layer over everything.
    pub fn dim_alpha(&self) -> f32 {
        smooth(self.quiet.dimmed) * f32::from(self.preferences.dim_percent) / 100.
    }

    /// Where the clock stands this minute. It never rests long enough to burn in.
    pub fn clock_shift(minute: i64) -> (f32, f32) {
        CLOCK_WALK[minute.rem_euclid(CLOCK_WALK.len() as i64) as usize]
    }
}

/// The value after `current`, wrapping; an unknown saved value continues at the first.
pub fn cycle<T: Copy + PartialEq>(choices: &[T], current: T) -> T {
    let next = choices
        .iter()
        .position(|&choice| choice == current)
        .map_or(0, |index| (index + 1) % choices.len());
    choices[next]
}
