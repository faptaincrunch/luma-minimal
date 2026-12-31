//! Two rows of icons on Home, Quiet mode, and square artwork.
use super::*;
use crate::renderer::Draw;
use std::time::Duration;

fn ids(apps: Vec<&App>) -> Vec<String> {
    apps.iter().map(|app| app.id.clone()).collect()
}

/// Home with the first four apps as favorites and three more in the second row.
fn home() -> State {
    let mut state = ready();
    let all: Vec<_> = state
        .inventory
        .apps
        .iter()
        .map(|app| app.id.clone())
        .collect();
    state.preferences.favorites = Some(all[..4].to_vec());
    state.preferences.home_row = Some(all[4..7].to_vec());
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
fn down_reveals_the_second_row_then_the_app_list_and_up_hides_it() {
    let mut state = home();
    let row = ids(state.row_apps());
    assert_eq!(row.len(), 3);
    let shows_row = |state: &State| {
        scene(state)
            .controls
            .iter()
            .any(|control| matches!(control.target, Target::RowApp(_)))
    };
    settle(&mut state);
    assert!(!shows_row(&state));
    state.navigate(Direction::Down);
    settle(&mut state);
    assert!(matches!(&state.focus, Target::RowApp(id) if row.contains(id)));
    assert!(shows_row(&state));
    state.navigate(Direction::Up);
    settle(&mut state);
    assert!(matches!(state.focus, Target::App(_)));
    assert!(!shows_row(&state));
    state.navigate(Direction::Down);
    state.navigate(Direction::Down);
    assert_eq!(state.page, Page::Apps);
    state.back();
    assert_eq!(state.page, Page::Home);
}

#[test]
fn both_rows_wrap_and_stay_on_the_screen_in_every_size() {
    use crate::model::IconSize;
    for size in [IconSize::Small, IconSize::Medium, IconSize::Large] {
        for names in [true, false] {
            let mut state = home();
            state.preferences.favorite_size = size;
            state.preferences.row_size = size;
            state.preferences.show_app_names = names;
            state.navigate(Direction::Down);
            settle(&mut state);
            let rects: Vec<_> = scene(&state)
                .controls
                .iter()
                .filter(|c| matches!(c.target, Target::App(_) | Target::RowApp(_)))
                .map(|c| c.rect)
                .collect();
            assert_eq!(rects.len(), 7);
            for rect in rects {
                assert!(rect.x >= 0. && rect.x + rect.w <= 1920.);
                assert!(rect.y > 300. && rect.y + rect.h < 1040., "{rect:?}");
            }
            let first = state.focus.clone();
            for _ in 0..3 {
                state.navigate(Direction::Right);
            }
            assert_eq!(state.focus, first);
        }
    }
}

#[test]
fn an_app_moves_between_the_rows_and_is_never_in_both() {
    let mut state = home();
    let row = ids(state.row_apps());
    state.navigate(Direction::Down);
    state.focus = Target::RowApp(row[0].clone());
    state.options();
    state.focus = Target::Option(0);
    assert!(state.activate().contains(&Effect::Save));
    assert!(ids(state.favorite_apps()).contains(&row[0]));
    assert!(!ids(state.row_apps()).contains(&row[0]));
    state.overlay = None;
    state.focus = Target::App(row[0].clone());
    state.options();
    state.focus = Target::Option(3);
    assert!(state.activate().contains(&Effect::Save));
    assert!(!ids(state.favorite_apps()).contains(&row[0]));
    assert!(ids(state.row_apps()).contains(&row[0]));
    // The choice survives a restart.
    let saved = serde_json::to_string(&state.preferences).unwrap();
    let mut restored = State::new(serde_json::from_str(&saved).unwrap());
    restored.set_inventory(demo_inventory(), None);
    assert_eq!(ids(restored.row_apps()), ids(state.row_apps()));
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
