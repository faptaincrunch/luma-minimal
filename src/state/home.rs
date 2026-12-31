//! The minimal Home: one row of favorites, the app list below it, and Quiet mode.
use super::*;

pub const HOME_BOTTOM: f32 = 76.;
pub const HOME_NAME_GAP: f32 = 14.;
pub const HOME_NAME_HEIGHT: f32 = 30.;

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

/// The colours running around the selected icon. They rest after a while without input, so an
/// untouched screen costs nothing.
pub struct FocusRing {
    started: Instant,
    drawn: Instant,
    last_input: Instant,
    /// How far around the colours are, 0 to 1.
    pub turn: f32,
}

impl Default for FocusRing {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            started: now,
            drawn: now,
            last_input: now,
            turn: 0.,
        }
    }
}

const RING_SECONDS: f32 = 4.;
const RING_REST: Duration = Duration::from_secs(30);
const RING_FRAME: Duration = Duration::from_millis(33);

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
    // ---- Favorites --------------------------------------------------------------------

    fn name_height(&self) -> f32 {
        if self.preferences.show_app_names {
            HOME_NAME_GAP + HOME_NAME_HEIGHT
        } else {
            0.
        }
    }

    pub fn strip(&self) -> Strip {
        self.strip_for(self.favorite_apps().len())
    }

    pub fn strip_for(&self, count: usize) -> Strip {
        let size = self.preferences.favorite_size.pixels();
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
                // On a whole pixel, so the icons stay sharp.
                ((1920. - width) / 2.).round()
            },
            y: 1080. - HOME_BOTTOM - self.name_height() - size,
            scroll: self.home_scroll.clamp(0., max_scroll),
            max_scroll,
        }
    }

    /// The part of the screen the favorites draw and take pointer input in.
    pub fn strip_viewport(&self) -> Rect {
        let strip = self.strip_for(0);
        Rect::new(
            HOME_STRIP_LEFT - 30.,
            strip.y - 40.,
            HOME_STRIP_RIGHT - HOME_STRIP_LEFT + 60.,
            strip.size + self.name_height() + 80.,
        )
    }

    /// The place of the focused favorite, or of the one a menu was opened from.
    pub(super) fn favorite_index(&self, target: &Target) -> Option<usize> {
        let Target::App(id) = target else {
            return None;
        };
        if self.page != Page::Home {
            return None;
        }
        self.favorite_apps().iter().position(|app| &app.id == id)
    }

    /// The favorite nearest to a horizontal position, for coming back from the app list.
    fn nearest_favorite(&self, x: f32) -> Option<Target> {
        let apps = self.favorite_apps();
        let strip = self.strip_for(apps.len());
        apps.iter()
            .enumerate()
            .min_by(|a, b| {
                let away = |index| (strip.rect(index).center().0 - x).abs();
                away(a.0).total_cmp(&away(b.0))
            })
            .map(|(_, app)| Target::App(app.id.clone()))
    }

    pub fn scroll_home(&mut self, delta: f32) {
        let strip = self.strip();
        let next = (strip.scroll + delta).clamp(0., strip.max_scroll);
        if self.home_scroll != next {
            self.home_scroll = next;
            self.dirty = true;
        }
    }

    /// Scrolls just enough to show the focused icon completely.
    pub(super) fn reveal_home_focus(&mut self) {
        let Some(index) = self.favorite_index(&self.focus) else {
            return;
        };
        let rect = self.strip().rect(index);
        if rect.x < HOME_STRIP_LEFT {
            self.scroll_home(rect.x - HOME_STRIP_LEFT);
        } else if rect.x + rect.w > HOME_STRIP_RIGHT {
            self.scroll_home(rect.x + rect.w - HOME_STRIP_RIGHT);
        }
    }

    /// Arrow keys on the favorites. Returns whether the key was used.
    pub(super) fn navigate_home(&mut self, direction: Direction, controls: &[Control]) -> bool {
        let Some(index) = self.favorite_index(&self.focus) else {
            return false;
        };
        let apps = self.favorite_apps();
        let count = apps.len();
        let next = match direction {
            Direction::Left => (index + count - 1) % count,
            Direction::Right => (index + 1) % count,
            Direction::Up => {
                self.focus(self.first_input_target(), controls);
                return true;
            }
            Direction::Down => {
                self.open_apps();
                return true;
            }
        };
        let target = Target::App(apps[next].id.clone());
        self.focus(target, controls);
        true
    }

    pub(super) fn open_apps(&mut self) {
        if !self.has_drawer_apps() {
            return;
        }
        self.open(1);
        self.focus = self.first_content();
    }

    /// Back from the app list to the favorites, close to the same column.
    pub(super) fn leave_apps(&mut self, x: f32) {
        self.open(0);
        if let Some(target) = self.nearest_favorite(x) {
            self.focus = target;
            self.reveal_home_focus();
        }
    }

    /// Swaps the favorite being moved with its visible neighbour.
    pub(super) fn move_app(&mut self, id: &str, direction: Direction) -> bool {
        let visible: Vec<_> = self
            .favorite_apps()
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
        let mut ids = self.preferences.favorites(&self.inventory.apps);
        let slot = |wanted: &str| ids.iter().position(|known| known == wanted);
        if let (Some(a), Some(b)) = (slot(id), slot(&visible[next])) {
            ids.swap(a, b);
        }
        self.preferences.favorites = Some(ids);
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

    /// Time until the ring's next step, while it moves. It is not part of `animating`: work
    /// that waits for an idle screen goes on between its frames.
    pub fn ring_wait(&self) -> Option<Duration> {
        let moving = !self.preferences.reduced_motion
            && self.page != Page::Settings
            && self.overlay.is_none()
            && matches!(self.focus, Target::App(_))
            && self.ring.last_input.elapsed() < RING_REST;
        moving.then(|| RING_FRAME.saturating_sub(self.ring.drawn.elapsed()))
    }

    pub(super) fn tick_ring(&mut self) {
        if self.ring_wait().is_some_and(|wait| wait.is_zero()) {
            self.ring.drawn = Instant::now();
            self.ring.turn = (self.ring.started.elapsed().as_secs_f32() / RING_SECONDS).fract();
            self.dirty = true;
        }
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
        self.ring.last_input = self.quiet.last_input;
        self.dirty |= quiet;
        quiet
    }

    /// Coming back from another app starts with an ordinary, bright Home.
    pub fn wake_now(&mut self) {
        self.quiet = Quiet::default();
        self.ring.last_input = Instant::now();
        self.dirty = true;
    }

    pub fn rest(&mut self, idle: Duration) {
        if let Some(earlier) = Instant::now().checked_sub(idle) {
            self.quiet.last_input = earlier;
            self.ring.last_input = earlier;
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
