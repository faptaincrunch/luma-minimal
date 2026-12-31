//! The favorites on Home, the app list below them, and Quiet mode.
use super::*;
use crate::renderer::Draw;
use std::time::Duration;

fn ids(apps: Vec<&App>) -> Vec<String> {
    apps.iter().map(|app| app.id.clone()).collect()
}

/// Home with the first four apps as favorites.
fn home() -> State {
    let mut state = ready();
    let all: Vec<_> = state
        .inventory
        .apps
        .iter()
        .map(|app| app.id.clone())
        .collect();
    state.preferences.favorites = Some(all[..4].to_vec());
    state.preferences.reduced_motion = true;
    state.focus = Target::App(all[0].clone());
    state
}

fn settle(state: &mut State) {
    for _ in 0..5 {
        state.tick();
    }
}

#[test]
fn down_opens_the_app_list_and_up_returns_to_the_favorites() {
    let mut state = home();
    state.navigate(Direction::Right);
    let left = state.focus.clone();
    state.navigate(Direction::Down);
    assert_eq!(state.page, Page::Apps);
    assert!(matches!(state.focus, Target::App(_)));
    settle(&mut state);
    state.navigate(Direction::Up);
    assert_eq!(state.page, Page::Home);
    assert!(matches!(&state.focus, Target::App(id) if ids(state.favorite_apps()).contains(id)));
    state.focus = left;
    state.navigate(Direction::Down);
    state.back();
    assert_eq!(state.page, Page::Home);
}

#[test]
fn favorites_wrap_and_stay_sharp_and_on_the_screen_in_every_size() {
    use crate::model::IconSize;
    for size in IconSize::ALL {
        for names in [true, false] {
            let mut state = home();
            state.preferences.favorite_size = size;
            state.preferences.show_app_names = names;
            let rects: Vec<_> = scene(&state)
                .controls
                .iter()
                .filter(|c| matches!(c.target, Target::App(_)))
                .map(|c| c.rect)
                .collect();
            assert_eq!(rects.len(), 4);
            for rect in rects {
                assert!(rect.x >= 0. && rect.x + rect.w <= 1920.);
                assert!(rect.y > 700. && rect.y + rect.h < 1040., "{rect:?}");
                assert_eq!((rect.x.fract(), rect.y.fract()), (0., 0.));
            }
            let first = state.focus.clone();
            for _ in 0..4 {
                state.navigate(Direction::Right);
            }
            assert_eq!(state.focus, first);
        }
    }
}

#[test]
fn an_app_is_added_to_the_favorites_and_removed_again() {
    let mut state = home();
    state.open(1);
    let id = ids(state.drawer_apps())
        .into_iter()
        .find(|id| !ids(state.favorite_apps()).contains(id))
        .unwrap();
    for expected in [true, false] {
        state.focus = Target::App(id.clone());
        state.options();
        assert!(!state.has_control(&Target::Option(3)), "no second row");
        state.focus = Target::Option(0);
        assert!(state.activate().contains(&Effect::Save));
        assert_eq!(ids(state.favorite_apps()).contains(&id), expected);
    }
}

#[test]
fn home_goes_quiet_then_dims_and_the_first_press_only_wakes_it() {
    let mut state = home();
    state.rest(Duration::from_secs(29));
    settle(&mut state);
    assert_eq!((state.quiet_hidden(), state.dim_alpha()), (0., 0.));
    state.rest(Duration::from_secs(31));
    settle(&mut state);
    assert_eq!((state.quiet_hidden(), state.dim_alpha()), (1., 0.));
    let quiet = scene(&state);
    let has_app = |rendered: &crate::view::Scene| {
        rendered
            .controls
            .iter()
            .any(|c| matches!(c.target, Target::App(_)))
    };
    let visible = quiet
        .draw
        .iter()
        .filter(|draw| matches!(draw, Draw::Text(_, _, _, color, _) if color[3] > 0.01))
        .count();
    assert_eq!(visible, 2, "only the clock and the date stay");
    state.rest(Duration::from_secs(61));
    settle(&mut state);
    let strength = f32::from(state.preferences.dim_percent) / 100.;
    assert!((state.dim_alpha() - strength).abs() < 0.001 && strength > 0.);
    assert!(state.wake(), "the first press only wakes");
    assert!(!state.wake(), "the next one works");
    settle(&mut state);
    assert_eq!((state.quiet_hidden(), state.dim_alpha()), (0., 0.));
    assert!(has_app(&scene(&state)));
}

#[test]
fn quiet_mode_can_be_off_and_never_interrupts_settings_or_a_menu() {
    let long = Duration::from_secs(500);
    let mut state = home();
    state.preferences.quiet_after = 0;
    state.rest(long);
    settle(&mut state);
    assert!(!state.is_quiet());
    let mut state = home();
    state.preferences.dim_after = 0;
    state.rest(long);
    settle(&mut state);
    assert_eq!((state.quiet_hidden(), state.dim_alpha()), (1., 0.));
    let mut state = home();
    state.options();
    state.rest(long);
    settle(&mut state);
    assert!(!state.is_quiet());
    let mut state = home();
    for page in [1, 2] {
        state.open(page);
        state.rest(long);
        settle(&mut state);
        assert!(!state.is_quiet());
    }
}

#[test]
fn the_quiet_clock_moves_a_little_every_minute() {
    for minute in 0..24 {
        let (a, b) = (State::clock_shift(minute), State::clock_shift(minute + 1));
        assert_ne!(a, b);
        assert!((a.0 - b.0).abs() <= 8. && (a.1 - b.1).abs() <= 8.);
        assert!(a.0.abs() <= 16. && a.1.abs() <= 16.);
    }
}

#[test]
fn the_selected_icon_has_a_moving_color_ring_that_rests_when_untouched() {
    let rings = |state: &State| {
        scene(state)
            .draw
            .into_iter()
            .filter(|draw| matches!(draw, Draw::Ring(..)))
            .collect::<Vec<_>>()
    };
    let mut state = home();
    // Two bands, around the selected icon only. Reduced motion keeps them still.
    assert_eq!(rings(&state).len(), 2);
    assert!(state.ring_wait().is_none());
    state.preferences.reduced_motion = false;
    std::thread::sleep(Duration::from_millis(40));
    state.dirty = false;
    let before = state.ring.turn;
    state.tick();
    assert!(state.dirty && state.ring.turn != before);
    // Only the ring is repainted, and idle work goes on between its steps.
    assert!(!state.animating());
    let mut tracker = crate::damage::Tracker::default();
    let first = scene(&state).draw;
    tracker.push(&first);
    state.ring.turn += 0.1;
    tracker.push(&scene(&state).draw);
    let area = tracker.damage(1).expect("partial damage");
    assert!(area.w < 230. && area.h < 230. && area.w > 200.);
    // Untouched, it stops where it is and costs nothing more. Any press starts it again.
    state.preferences.quiet_after = 0;
    state.rest(Duration::from_secs(31));
    assert!(state.ring_wait().is_none());
    assert_eq!(rings(&state).len(), 2);
    state.wake();
    assert!(state.ring_wait().is_some());
    state.page = Page::Settings;
    assert!(state.ring_wait().is_none());
}
