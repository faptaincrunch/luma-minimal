use crate::{
    model::{App, Input, InputMode, Preferences, demo_inventory},
    platform::{normalize_apps, normalize_inputs},
    state::{
        Direction, Effect, Overlay, Page, SETTINGS_MARGIN, SETTINGS_RIGHT, SETTINGS_WIDTH,
        SETTINGS_X, State, Target,
    },
    storage, view,
};
use serde_json::json;
use std::{
    collections::BTreeMap,
    path::PathBuf,
    time::{Duration, Instant},
};

#[path = "recents-tests.rs"]
mod recent_tests;

#[path = "wallpapers-ui-tests.rs"]
mod wallpaper_tests;

#[path = "input-refresh-tests.rs"]
mod input_refresh_tests;

#[path = "input-icon-tests.rs"]
mod input_icon_tests;

#[path = "glass-home-tests.rs"]
mod glass_home_tests;

#[path = "app-sorting-tests.rs"]
mod app_sorting_tests;

#[path = "app-drawer-tests.rs"]
mod app_drawer_tests;

#[path = "scroll-input-tests.rs"]
mod scroll_input_tests;

#[path = "keyboard-input-tests.rs"]
mod keyboard_input_tests;

#[path = "settings-contrast-tests.rs"]
mod settings_contrast_tests;

#[path = "minimal-home-tests.rs"]
mod minimal_home_tests;

#[path = "attributions-tests.rs"]
mod attributions_tests;

/// The scene in left-to-right coordinates: for a mirrored (Hebrew) layout the
/// mirror is undone, so per-language geometry checks apply to every language.
fn ltr_scene(state: &State) -> view::Scene {
    let mut scene = scene(state);
    if state.layout_rtl() {
        scene.mirror();
    }
    scene
}

fn ltr_controls(state: &State) -> Vec<crate::state::Control> {
    ltr_scene(state).controls
}

fn ready() -> State {
    let mut state = State::new(Preferences::default());
    state.set_inventory(demo_inventory(), None);
    state
}

#[test]
fn magic_remote_hold_threshold_does_not_change_remote_ok_threshold() {
    use std::time::{Duration, Instant};
    let mut press = crate::Press {
        target: Target::App("netflix".into()),
        start: Instant::now(),
        held: false,
        pointer: false,
        pointer_gap: None,
    };
    assert_eq!(press.hold_after(), Duration::from_millis(600));
    press.pointer = true;
    assert_eq!(press.hold_after(), Duration::from_millis(1100));
}

#[test]
fn pointer_gap_blocks_holds_and_expires_without_more_motion() {
    use std::time::{Duration, Instant};
    let now = Instant::now();
    let mut press = crate::Press {
        target: Target::App("netflix".into()),
        start: now - Duration::from_millis(1200),
        held: false,
        pointer: true,
        pointer_gap: None,
    };
    assert!(press.hold_ready(now));
    assert!(press.pointer_motion(None, now));
    // Even at the hold threshold, an off-target cursor cannot open move/options.
    assert!(!press.hold_ready(now));
    // More empty-space motion must not restart the grace period.
    assert!(press.pointer_motion(None, now + Duration::from_millis(100)));
    let expired = now + crate::Press::POINTER_GAP_GRACE;
    assert!(press.gap_expired(expired));
    assert!(!press.hold_ready(expired));
    assert!(!press.pointer_motion(Some(&press.target.clone()), expired));
}

#[test]
fn pointer_gap_reentry_preserves_only_brief_same_target_presses() {
    use std::time::{Duration, Instant};
    let now = Instant::now();
    let mut press = crate::Press {
        target: Target::App("netflix".into()),
        start: now - Duration::from_millis(1100),
        held: false,
        pointer: true,
        pointer_gap: None,
    };
    assert!(press.pointer_motion(None, now));
    assert!(press.pointer_motion(Some(&press.target.clone()), now + Duration::from_millis(50)));
    assert!(press.pointer_gap.is_none());
    assert!(press.hold_ready(now + Duration::from_millis(50)));
    assert!(!press.pointer_motion(Some(&Target::SettingsMenu), now));
}

#[test]
fn mixed_pointer_and_ok_releases_do_not_consume_each_other() {
    use std::time::Instant;
    for pointer in [false, true] {
        let mut press = Some(crate::Press {
            target: Target::App("netflix".into()),
            start: Instant::now(),
            held: false,
            pointer,
            pointer_gap: None,
        });
        assert!(crate::Press::release(&mut press, !pointer).is_none());
        assert!(press.is_some());
        assert!(crate::Press::release(&mut press, pointer).is_some());
        assert!(press.is_none());
        assert!(crate::Press::release(&mut press, pointer).is_none());
    }
}

#[test]
fn animations_are_paced_when_vsync_is_unavailable() {
    use std::time::Duration;

    assert_eq!(crate::animation_wait(false, Duration::ZERO), 16);
    assert_eq!(crate::animation_wait(false, Duration::from_millis(5)), 11);
    assert_eq!(crate::animation_wait(false, Duration::from_millis(16)), 0);
    assert_eq!(crate::animation_wait(false, Duration::from_millis(30)), 0);
    assert_eq!(crate::animation_wait(true, Duration::ZERO), 0);
}

#[test]
fn tv_app_and_device_settings_launches_are_quiet_and_guarded() {
    for id in ["netflix", "com.palm.app.settings"] {
        let mut state = ready();
        let mut requests = Vec::new();
        crate::launch_app(&mut state, true, id.into(), |request| {
            requests.push(request)
        });
        assert!(state.launching);
        assert!(state.notice.is_none());
        assert!(matches!(&requests[..], [crate::Request::Launch(app)] if app == id));
        crate::launch_app(&mut state, true, id.into(), |_| {
            panic!("a pending launch must not be sent twice")
        });
        assert!(state.notice.is_none());
    }
}

#[test]
fn desktop_app_and_device_settings_launches_keep_preview_notices() {
    for id in ["netflix", "com.palm.app.settings"] {
        let mut state = ready();
        crate::launch_app(&mut state, false, id.into(), |_| {
            panic!("desktop previews must not call TV services")
        });
        assert!(!state.launching);
        let title = state
            .inventory
            .apps
            .iter()
            .find(|app| app.id == id)
            .map_or(id, |app| app.title.as_str());
        assert_eq!(
            state.notice.as_ref().unwrap().0,
            state
                .preferences
                .language
                .format("desktopPreview", &[("app", title)])
        );
    }
}

#[test]
fn scroll_preview_launches_still_show_a_notice_without_sending_requests() {
    for webos in [false, true] {
        let mut state = ready();
        crate::launch_app(
            &mut state,
            webos,
            "com.luma.scroll-preview.000".into(),
            |_| panic!("scroll-preview placeholders must never launch"),
        );
        assert!(!state.launching);
        assert_eq!(
            state.notice.unwrap().0,
            state.preferences.language.t("scrollTestOnly")
        );
    }
}

#[test]
fn ui_sounds_default_off_and_toggle_without_moving_controls() {
    assert!(!Preferences::default().ui_sounds);
    for pointer in [false, true] {
        let mut state = ready();
        state.open(2);
        state.navigate(Direction::Right);
        for _ in 0..2 {
            state.navigate(Direction::Down);
        }
        assert_eq!(state.focus, Target::Setting(11));
        state.pointer = pointer;
        let before = controls(&state)
            .into_iter()
            .find(|c| c.target == state.focus)
            .unwrap()
            .rect;
        assert_eq!(state.activate(), [Effect::Save]);
        assert!(state.preferences.ui_sounds);
        assert_eq!(state.focus, Target::Setting(11));
        let loaded: Preferences =
            serde_json::from_slice(&serde_json::to_vec(&state.preferences).unwrap()).unwrap();
        assert!(loaded.ui_sounds);
        assert_eq!(loaded.clock_hour_24, state.preferences.clock_hour_24);
        let after = controls(&state)
            .into_iter()
            .find(|c| c.target == state.focus)
            .unwrap()
            .rect;
        assert_eq!(
            (before.x, before.y, before.w, before.h),
            (after.x, after.y, after.w, after.h)
        );
        assert_eq!(state.activate(), [Effect::Save]);
        assert!(!state.preferences.ui_sounds);
        state.back();
        assert!(!state.preferences.ui_sounds);
    }
}

fn manage_apps(state: &mut State) {
    state.open(2);
    state.section = crate::state::APPS_SECTION;
}

#[test]
fn home_focus_recovery_selects_the_first_favorite_and_ignores_stationary_pointer_events() {
    let mut state = ready();
    state.preferences.favorites = Some(vec!["youtube.leanback.v4".into(), "netflix".into()]);
    state.open(2);
    assert!(!crate::home_on_focus(&state, true, false));
    state.open(1);
    assert!(crate::home_on_focus(&state, true, false));
    assert!(!crate::home_on_focus(&state, false, false));
    assert!(!crate::home_on_focus(&state, true, true));
    state.loading = true;
    assert!(!crate::home_on_focus(&state, true, false));
    state.loading = false;
    state.overlay = Some(Overlay::SystemKeyboard);
    assert!(!crate::home_on_focus(&state, true, false));
    state.overlay = None;
    state.hover = Some(Target::InputsMenu);
    state.return_home();
    assert_eq!(state.focus, Target::App("youtube.leanback.v4".into()));
    assert!(state.hover.is_none());
    assert!(!crate::pointer_motion_active(&state, 0, 0));
    assert!(crate::pointer_motion_active(&state, 1, 0));
    assert!(crate::pointer_motion_active(&state, 0, -1));
    state.pointer = true;
    assert!(crate::pointer_motion_active(&state, 0, 0));
    state.set_inventory(demo_inventory(), None);
    assert_eq!(state.focus, Target::App("youtube.leanback.v4".into()));
}

#[test]
fn restored_pointer_position_does_not_steal_home_focus_even_with_a_relative_delta() {
    let mut state = ready();
    let mut motion = crate::PointerMotion::default();
    let favorite = Target::App("netflix".into());
    for (x, y) in [(1800, 100), (1600, 120), (1700, 90)] {
        state.pointer_focus(Target::InputsMenu);
        let now = Instant::now();
        motion.reset_at(now);
        let resumed = now + Duration::from_millis(750);
        state.return_home();
        assert_eq!(state.focus, favorite);
        assert!(!motion.accept_at(&state, (x, y), (x, y), resumed));
        assert!(!motion.accept_at(&state, (x, y), (5, -3), resumed));
        assert!(!motion.accept_at(&state, (x, y), (0, 0), resumed));
        assert_eq!(state.focus, favorite);
        // Real movement after the position baseline still enables pointer use.
        assert!(motion.accept_at(&state, (x + 1, y), (1, 0), resumed));
        state.pointer_focus(Target::InputsMenu);
        assert!(state.pointer);
        assert!(motion.accept_at(&state, (x + 2, y), (1, 0), resumed));
    }
}

#[test]
fn home_return_suppresses_continuing_pointer_motion_until_the_grace_period_ends() {
    let mut state = ready();
    let mut motion = crate::PointerMotion::default();
    let now = Instant::now();
    motion.reset_at(now);
    state.return_home();
    for millis in [0, 100, 400, 749] {
        let x = 1600 + millis as i32;
        assert!(!motion.accept_at(
            &state,
            (x, 100),
            (10, 2),
            now + Duration::from_millis(millis)
        ));
        assert_eq!(state.focus, Target::App("netflix".into()));
    }
    let resumed = now + Duration::from_millis(750);
    // No stale hover is applied on expiry. A fresh position change is required.
    assert!(!motion.accept_at(&state, (2349, 100), (10, 2), resumed));
    assert!(motion.accept_at(&state, (2350, 100), (1, 0), resumed));
    // Explicit clicks bypass hover suppression and can still focus immediately.
    motion.reset_at(resumed);
    state.pointer_focus(Target::InputsMenu);
    assert_eq!(state.focus, Target::InputsMenu);
    assert!(state.pointer);
    assert!(!motion.accept_at(&state, (1600, 100), (10, 2), resumed));
}

#[test]
fn general_settings_follow_the_visible_order_for_remote_navigation() {
    let mut state = ready();
    state.open(2);
    state.navigate(Direction::Right);
    for index in [1, 4, 11, crate::state::APP_SWITCHER_SETTING, 2] {
        assert_eq!(state.focus, Target::Setting(index));
        state.navigate(Direction::Down);
    }
}

#[test]
fn settings_center_the_switcher_breadcrumb_and_picker_with_matching_hit_bounds() {
    use crate::{
        i18n::Language,
        renderer::Draw,
        state::{APP_SWITCHER_SETTING, Subpage},
    };
    for language in [Language::En, Language::He] {
        let mut state = ready();
        state.preferences.language = language;
        state.open(2);
        state.focus = Target::Setting(APP_SWITCHER_SETTING);
        state.activate();
        state.activate();
        assert_eq!(state.subpage, Some(Subpage::SwitcherStyle));
        let rendered = scene(&state);
        let pill = rendered.require_control(&Target::Sidebar(0)).rect;
        let choice = rendered.require_control(&Target::Choice(0)).rect;
        let (left, right) = if language.is_rtl() {
            (choice, pill)
        } else {
            (pill, choice)
        };
        assert_eq!((pill.w, choice.w), (560., SETTINGS_WIDTH));
        assert_eq!(left.x, SETTINGS_MARGIN);
        assert_eq!(1920. - right.x - right.w, left.x);
        assert_eq!(right.x - left.x - left.w, 72.);
        for (rect, target) in [(pill, Target::Sidebar(0)), (choice, Target::Choice(0))] {
            let y = rect.center().1;
            for x in [rect.x + 1., rect.x + rect.w - 1.] {
                assert_eq!(
                    state.hit_test(&rendered.controls, x, y),
                    Some(target.clone())
                );
            }
            for x in [rect.x - 1., rect.x + rect.w + 1.] {
                assert_eq!(state.hit_test(&rendered.controls, x, y), None);
            }
        }
        let path: Vec<_> = rendered
            .draw
            .iter()
            .filter_map(|draw| match draw {
                Draw::Text(label, rect, ..) if pill.contains(rect.x, rect.y) => {
                    assert!(rect.x + rect.w <= pill.x + pill.w);
                    Some(label.as_str())
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            path,
            ["interface", "appSwitcher", "switcherAnimation"].map(|key| language.t(key))
        );
    }
}

#[test]
fn app_switcher_animation_picker_restores_the_parent_and_saves_only_on_selection() {
    use crate::{
        model::SwitcherStyle,
        renderer::Draw,
        state::{APP_SWITCHER_SETTING, Subpage},
    };
    let mut state = ready();
    state.preferences.reduced_motion = true;
    state.open(2);
    state.focus = Target::Setting(APP_SWITCHER_SETTING);
    state.activate();
    assert_eq!(state.focus, Target::SwitcherStyle);
    assert!(state.navigate(Direction::Right).is_empty());
    assert_eq!(state.subpage, Some(Subpage::SwitcherStyle));
    assert_eq!(state.focus, Target::Choice(0));
    let picker = scene(&state);
    for expected in ["App Switcher", "Animation", "tvOS", "Wings", "Cover Flow"] {
        assert!(
            picker
                .draw
                .iter()
                .any(|draw| matches!(draw, Draw::Text(label, ..) if label == expected))
        );
    }
    state.navigate(Direction::Down);
    assert!(state.back().is_empty());
    assert_eq!(state.preferences.switcher_style, SwitcherStyle::TvOs);
    assert_eq!(state.subpage, Some(Subpage::AppSwitcher));
    assert_eq!(state.focus, Target::SwitcherStyle);
    for (index, expected) in [
        (1, SwitcherStyle::Wings),
        (2, SwitcherStyle::CoverFlow),
        (0, SwitcherStyle::TvOs),
    ] {
        assert!(state.activate().is_empty());
        state.navigate(Direction::Down);
        assert_eq!(state.focus, Target::Choice(index));
        assert_eq!(state.activate(), [Effect::Save]);
        assert_eq!(state.preferences.switcher_style, expected);
        assert_eq!(state.subpage, Some(Subpage::AppSwitcher));
        assert_eq!(state.focus, Target::SwitcherStyle);
    }
}

#[test]
fn app_switcher_clock_is_opt_in_and_saves_without_leaving_the_submenu() {
    use crate::state::{APP_SWITCHER_SETTING, Subpage};
    let legacy: Preferences = serde_json::from_str("{}").unwrap();
    assert!(!legacy.switcher_clock);
    let mut state = ready();
    assert!(!state.preferences.switcher_clock);
    state.preferences.show_date = false;
    state.preferences.clock_hour_24 = Some(true);
    state.preferences.show_seconds = true;
    state.open(2);
    state.focus = Target::Setting(APP_SWITCHER_SETTING);
    assert!(state.navigate(Direction::Right).is_empty());
    assert_eq!(state.subpage, Some(Subpage::AppSwitcher));
    assert_eq!(state.focus, Target::SwitcherStyle);
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::SwitcherClock);
    assert_eq!(state.activate(), [Effect::Save]);
    let restored: Preferences = serde_json::from_value(json!(state.preferences)).unwrap();
    assert!(restored.switcher_clock);
    assert_eq!(state.subpage, Some(Subpage::AppSwitcher));
    assert_eq!(state.focus, Target::SwitcherClock);
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::SwitcherClock);
    state.navigate(Direction::Up);
    assert_eq!(state.focus, Target::SwitcherStyle);
    assert!(!state.preferences.show_date);
    assert!(state.preferences.show_seconds);
    assert_eq!(state.preferences.clock_hour_24, Some(true));
    let rendered = scene(&state);
    let animation = rendered.require_control(&Target::SwitcherStyle).rect;
    assert!(rendered.draw.iter().any(|draw| matches!(draw,
        crate::renderer::Draw::TintedImage(path, rect, ..)
            if path.ends_with("ui-icons/slide-card.lvec") && animation.contains(rect.x, rect.y))));
    let clock = rendered.require_control(&Target::SwitcherClock).rect;
    assert!(rendered.draw.iter().any(|draw| matches!(draw,
        crate::renderer::Draw::Text(label, rect, ..)
            if label == "Show time and date" && clock.contains(rect.x, rect.y))));
    assert!(rendered.draw.iter().any(|draw| matches!(draw,
        crate::renderer::Draw::TintedImage(path, rect, ..)
            if path.ends_with("ui-icons/clock.lvec") && clock.contains(rect.x, rect.y))));
    assert_eq!(
        rendered
            .controls
            .iter()
            .filter(|row| row.scrollable)
            .count(),
        2
    );
    state.pointer_focus(Target::SwitcherClock);
    assert_eq!(state.activate(), [Effect::Save]);
    assert!(!state.preferences.switcher_clock);
    state.back();
    assert_eq!(state.subpage, None);
    assert_eq!(state.focus, Target::Setting(APP_SWITCHER_SETTING));
    assert!(state.activate().is_empty());
    state.navigate(Direction::Left);
    assert_eq!(state.focus, Target::Setting(APP_SWITCHER_SETTING));
}

#[test]
fn home_relaunch_returns_from_apps_and_settings() {
    for page in [1, 2] {
        let mut state = ready();
        state.open(page);
        state.scroll = 400.;
        state.subpage = Some(crate::state::Subpage::Clock);
        state.pointer = true;
        state.pressed = Some(Target::Nav(page));
        state.dirty = false;

        assert!(state.return_home().is_empty());
        assert_eq!(state.page, Page::Home);
        assert_eq!(state.focus, Target::App("netflix".into()));
        assert_eq!(state.scroll, 0.);
        assert!(state.subpage.is_none());
        assert!(!state.pointer);
        assert!(state.pressed.is_none());
        assert!(state.dirty);
        assert!(state.return_home().is_empty());
        assert!(state.overlay.is_none(), "Home again must not open Recents");
    }
}

#[test]
fn foreground_home_key_is_native_only_without_a_takeover_or_chooser_requirement() {
    let key = sdl2::keyboard::Keycode::from_i32(crate::sdl_events::WEBOS_HOME_KEYCODE).unwrap();
    assert!(crate::is_home(key, true));
    assert!(!crate::is_home(key, false));
    for key in [
        sdl2::keyboard::Keycode::AcBack,
        sdl2::keyboard::Keycode::Escape,
        sdl2::keyboard::Keycode::Return,
    ] {
        assert!(!crate::is_home(key, true));
    }
}

#[test]
fn foreground_home_navigation_stays_at_root_and_a_second_delivery_is_harmless() {
    for page in [0, 1, 2] {
        let mut state = ready();
        state.open(page);
        state.pressed = Some(Target::Nav(page));
        for _ in 0..2 {
            assert!(state.return_home().is_empty());
            assert_eq!(state.page, Page::Home);
            assert_eq!(state.drawer_visibility, 0.);
            assert!(state.pressed.is_none());
            assert!(state.overlay.is_none());
        }
    }
}

#[test]
fn home_relaunch_commits_keyboard_edits_before_clearing_the_subpage() {
    for system in [false, true] {
        let mut state = ready();
        state.open(2);
        state.subpage = Some(crate::state::Subpage::Input("HDMI_1".into()));
        state.open_keyboard(crate::state::TextField::InputName);
        if system {
            state.overlay = Some(Overlay::SystemKeyboard);
        }
        state.text("Console");

        assert_eq!(state.return_home(), vec![Effect::Save]);
        assert_eq!(
            state
                .preferences
                .input_names
                .get("HDMI_1")
                .map(String::as_str),
            Some("Console")
        );
        assert_eq!(state.page, Page::Home);
        assert_eq!(state.focus, Target::App("netflix".into()));
        assert!(!state.text_input_active());
        assert!(state.subpage.is_none());
    }
}

fn scene(state: &State) -> view::Scene {
    let assets = view::Assets {
        root: PathBuf::new(),
        version: "test".into(),
        metrics: BTreeMap::new(),
        artwork: crate::app_artwork::Service::new(false),
    };
    view::scene(state, &assets, time::OffsetDateTime::UNIX_EPOCH)
}

fn controls(state: &State) -> Vec<crate::state::Control> {
    scene(state).controls
}

impl State {
    fn navigate(&mut self, direction: Direction) -> Vec<Effect> {
        self.direction(direction, &controls(self))
    }

    fn has_control(&self, target: &Target) -> bool {
        controls(self)
            .iter()
            .any(|control| &control.target == target)
    }
}

impl view::Scene {
    #[track_caller]
    fn require_control(&self, target: &Target) -> &crate::state::Control {
        self.controls
            .iter()
            .find(|control| &control.target == target)
            .unwrap_or_else(|| panic!("missing control: {target:?}"))
    }
}

#[test]
fn hebrew_left_reveals_the_next_offscreen_favorite() {
    let mut state = ready();
    state.preferences.language = crate::i18n::Language::He;
    let favorites: Vec<_> = state
        .inventory
        .apps
        .iter()
        .take(10)
        .map(|app| app.id.clone())
        .collect();
    state.preferences.favorites = Some(favorites.clone());
    state.focus = Target::App(favorites[6].clone());
    state.navigate(Direction::Left);
    state.reveal_focus(&controls(&state));
    assert_eq!(state.focus, Target::App(favorites[7].clone()));
    let rect = scene(&state).require_control(&state.focus).rect;
    assert!((rect.x - crate::state::HOME_STRIP_LEFT).abs() < 0.1);
}

#[test]
fn remote_routes_from_header_and_back_through_settings() {
    let mut state = ready();
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::App("netflix".into()));
    state.navigate(Direction::Up);
    assert_eq!(state.focus, state.first_input_target());
    state.open(2);
    assert_eq!(state.focus, Target::Sidebar(0));
    state.activate();
    assert_eq!(state.focus, Target::Setting(1));
    assert!(state.back().is_empty());
    assert_eq!(state.focus, Target::Sidebar(0));
    state.back();
    assert_eq!(state.page, Page::Home);
    let focus = state.focus.clone();
    assert!(state.back().is_empty());
    assert_eq!(state.focus, focus);
}

#[test]
fn hiding_keeps_the_management_card_available_for_restoring() {
    let mut state = ready();
    manage_apps(&mut state);
    state.focus = Target::App("netflix".into());
    state.options();
    state.focus = Target::Option(1);
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert!(state.preferences.hidden.contains(&"netflix".into()));
    assert_eq!(state.focus, Target::App("netflix".into()));
    assert!(state.apps().iter().any(|app| app.id == "netflix"));
    state.focus = Target::App("netflix".into());
    state.options();
    state.focus = Target::Option(1);
    state.activate();
    assert!(state.preferences.hidden.is_empty());
    assert_eq!(state.focus, Target::App("netflix".into()));
}

#[test]
fn reorder_persists_order_and_keeps_selected_identity() {
    let mut state = ready();
    state.focus = Target::App("netflix".into());
    state.hold();
    assert!(matches!(state.overlay, Some(Overlay::Options { .. })));
    state.focus = Target::MoveApp;
    state.activate();
    assert_eq!(state.navigate(Direction::Right), vec![Effect::Save]);
    assert_eq!(
        &state.preferences.favorites(&state.inventory.apps)[..2],
        &["youtube.leanback.v4", "netflix"]
    );
    assert_eq!(state.focus, Target::App("netflix".into()));
    assert!(state.back().is_empty());
    assert!(state.moving.is_none());
}

#[test]
fn keyboard_is_modal_and_back_restores_its_setting_after_editing() {
    let mut state = ready();
    state.open(2);
    state.subpage = Some(crate::state::Subpage::Input("com.webos.app.hdmi1".into()));
    state.focus = Target::InputRename;
    state.activate();
    assert!(
        controls(&state)
            .iter()
            .all(|c| matches!(c.target, Target::Key(_) | Target::CloseDialog))
    );
    state.text("netflix");
    state.delete();
    state.text("x");
    state.back();
    assert_eq!(
        state.preferences.input_names["com.webos.app.hdmi1"],
        "netflix"
    );
    assert_eq!(state.focus, Target::InputRename);
    state.back();
    assert_eq!(state.focus, Target::InputMode("com.webos.app.hdmi1".into()));
    assert_eq!(state.page, Page::Settings);
}

#[test]
fn partial_refresh_preserves_valid_inputs_and_never_invents_tv_apps() {
    let mut state = ready();
    state.set_inventory(
        crate::model::Inventory::default(),
        Some("Inputs unavailable".into()),
    );
    assert!(state.inventory.apps.is_empty());
    assert_eq!(state.inventory.inputs.len(), 3);
    assert_eq!(state.first_content(), Target::WeatherConfigure);
}

#[test]
fn inventory_filters_system_apps_duplicates_and_unsafe_identifiers() {
    let apps = normalize_apps(&json!([
        {"id":"netflix","title":" Netflix\n"}, {"id":"netflix","title":"Duplicate"},
        {"id":"bad;command","title":"Bad"}, {"id":"com.webos.app.hidden","title":"Internal"},
        {"id":"com.webos.app.livetv","visible":false,"title":"Live TV"},
        {"id":"com.luma.launcher.native","visible":true},
        {"id":"com.webos.app.hdmi1","visible":true},
        {"id":"hidden","visible":"false"}
    ]))
    .unwrap();
    assert_eq!(apps.len(), 2);
    assert_eq!(
        apps.iter().find(|a| a.id == "netflix").unwrap().title,
        "Netflix"
    );
    assert!(normalize_apps(&json!({"apps":[]})).is_err());
    let inputs = normalize_inputs(&json!([
        {"appId":"com.webos.app.hdmi1","id":"HDMI_1","port":1,"connected":true},
        {"appId":"com.webos.app.hdmi2","id":"HDMI_4"},
        {"appId":"com.webos.app.hdmi3"}, {"appId":"com.webos.app.hdmi3"},
        {"appId":"com.webos.app.hdmi4","label":"Console"}
    ]))
    .unwrap();
    assert_eq!(inputs.len(), 2);
    assert_eq!(inputs[1].connected, None);
}

#[test]
fn asset_loading_and_unknown_app_cards_do_not_require_collected_artwork() {
    let root = std::env::temp_dir().join(format!("luma-assets-no-dumps-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("version.txt"), "test").unwrap();
    std::fs::write(root.join("font-metrics.json"), "{}").unwrap();
    for webos in [false, true] {
        let assets = view::Assets::load(root.clone(), webos).unwrap();
        let mut state = State::new(Preferences::default());
        state.set_inventory(
            crate::model::Inventory {
                apps: vec![App::new("com.example.regional", "Regional App")],
                inputs: vec![],
            },
            None,
        );
        state.open(1);
        let scene = view::scene(&state, &assets, time::OffsetDateTime::UNIX_EPOCH);
        assert!(scene.draw.iter().any(|draw| matches!(draw,
            crate::renderer::Draw::TintedImage(path, ..) if path.ends_with("ui-icons/generic.lvec"))));
        assert!(scene.draw.iter().any(|draw| matches!(draw,
            crate::renderer::Draw::Text(value, ..) if value == "Regional App")));
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn auto_input_visibility_requires_a_positive_connection_report() {
    let mut preferences = Preferences::default();
    let mut input = Input {
        id: "com.webos.app.hdmi1".into(),
        title: "Console".into(),
        port: "HDMI 1".into(),
        connected: None,
        signal: None,
    };
    assert!(!preferences.input_visible(&input));
    input.connected = Some(true);
    assert!(preferences.input_visible(&input));
    preferences
        .input_modes
        .insert(input.id.clone(), InputMode::Off);
    assert!(!preferences.input_visible(&input));
    preferences
        .input_modes
        .insert(input.id.clone(), InputMode::On);
    input.connected = Some(false);
    assert!(preferences.input_visible(&input));
}

#[test]
fn preferences_round_trip_and_corrupt_data_is_not_silently_overwritten() {
    let directory = std::env::temp_dir().join(format!("luma-native-test-{}", std::process::id()));
    let path = directory.join("preferences.json");
    let mut preferences = Preferences {
        favorites: Some(vec![]),
        background: "custom-00000000000000000000000000000001".into(),
        ..Preferences::default()
    };
    preferences
        .input_modes
        .insert("com.webos.app.hdmi1".into(), InputMode::Off);
    storage::save(&path, &preferences).unwrap();
    let loaded = storage::load(&path).unwrap();
    assert_eq!(loaded.favorites, Some(vec![]));
    assert_eq!(loaded.background, "custom-00000000000000000000000000000001");
    assert_eq!(loaded.input_modes["com.webos.app.hdmi1"], InputMode::Off);
    std::fs::write(&path, "broken").unwrap();
    assert!(storage::load(&path).is_err());
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn hebrew_app_settings_accept_clicks_and_scrolling_in_the_leftmost_column() {
    let mut state = ready();
    state.preferences.language = crate::i18n::Language::He;
    state.open(2);
    state.pointer_focus(Target::Sidebar(crate::state::APPS_SECTION));
    let rows = controls(&state);
    let target = Target::App(state.apps()[2].id.clone());
    let x = SETTINGS_MARGIN + 32.;
    assert_eq!(state.hit_test(&rows, x, 266.), Some(target));
    state.wheel_scroll(&rows, Some((1920. - x, 266.)), 0., -1.);
    assert_eq!(state.scroll, 0.);
    state.wheel_scroll(&rows, Some((x, 266.)), 0., -1.);
    assert!(state.scroll > 0.);
}

#[test]
fn gallery_and_grid_navigation_scroll_to_keep_focus_visible() {
    let mut state = ready();
    state.set_wallpapers(
        (1..=9)
            .map(|index| crate::wallpapers::Wallpaper {
                id: format!("custom-{index:032x}"),
                directory: PathBuf::from(format!("/preview/wallpapers/custom-{index:032x}")),
                has_original: true,
                has_subtle: false,
            })
            .collect(),
    );
    state.open(2);
    state.section = 1;
    state.focus = Target::Background(0);
    state.preferences.language = crate::i18n::Language::He;
    let gallery = controls(&state);
    let x = SETTINGS_MARGIN + 32.;
    assert_eq!(
        state.hit_test(&gallery, x, 350.),
        Some(Target::Background(2))
    );
    state.wheel_scroll(&gallery, Some((x, 350.)), 0., -1.);
    assert!(state.scroll > 0.);
    state.scroll = 0.;
    state.preferences.language = crate::i18n::Language::En;
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::Background(3));
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::Background(6));
    assert_eq!(state.scroll, 0., "the first three gallery rows fit");
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::Background(9));
    assert!(state.scroll > 0., "the fourth gallery row must scroll");
    let control = controls(&state)
        .into_iter()
        .find(|c| c.target == state.focus)
        .unwrap();
    let viewport = state.backgrounds_viewport();
    assert!(control.rect.y >= viewport.y);
    assert!(control.rect.y + control.rect.h <= viewport.y + viewport.h);
    state.navigate(Direction::Left);
    assert_eq!(state.focus, Target::Sidebar(1));
    state.open(1);
    let last = state.apps().last().unwrap().id.clone();
    state.focus(Target::App(last), &controls(&state));
    assert!(
        state.scroll > 0.,
        "library focus includes its wrapped caption"
    );
}

#[test]
fn cancelling_options_preserves_identity_and_does_not_save() {
    let mut state = ready();
    state.focus = Target::App("netflix".into());
    state.options();
    assert!(matches!(state.overlay, Some(Overlay::Options { .. })));
    state.focus = Target::CloseDialog;
    assert!(state.activate().is_empty());
    assert_eq!(state.focus, Target::App("netflix".into()));
    assert!(state.overlay.is_none());
}

#[test]
fn pointer_focus_does_not_scroll_the_clicked_control() {
    let mut state = ready();
    state.open(1);
    state.scroll = 150.;
    state.pointer_focus(Target::App("netflix".into()));
    assert_eq!(state.scroll, 150.);
    state.focus(Target::SettingsMenu, &controls(&state));
    assert_eq!(state.scroll, 0.);
}

#[test]
fn gallery_right_crosses_rows_in_gallery_order() {
    let mut state = ready();
    state.set_wallpapers(
        (1..=3)
            .map(|index| crate::wallpapers::Wallpaper {
                id: format!("custom-{index:032x}"),
                directory: PathBuf::from(format!("/preview/wallpapers/custom-{index:032x}")),
                has_original: true,
                has_subtle: false,
            })
            .collect(),
    );
    state.open(2);
    state.section = 1;
    state.focus = Target::Background(2);
    state.navigate(Direction::Right);
    assert_eq!(state.focus, Target::Background(3));
}

#[test]
fn reordering_skips_hidden_and_unavailable_favorite_slots() {
    let mut state = ready();
    state.preferences.favorites = Some(vec![
        "netflix".into(),
        "missing".into(),
        "youtube.leanback.v4".into(),
        "amazon".into(),
    ]);
    state.preferences.hidden.push("youtube.leanback.v4".into());
    state.focus = Target::App("netflix".into());
    state.hold();
    assert!(matches!(state.overlay, Some(Overlay::Options { .. })));
    state.focus = Target::MoveApp;
    state.activate();
    state.navigate(Direction::Right);
    assert_eq!(
        state.preferences.favorites.unwrap(),
        vec!["amazon", "missing", "youtube.leanback.v4", "netflix"]
    );
    assert_eq!(state.focus, Target::App("netflix".into()));
}

#[test]
fn input_name_replacement_commits_on_every_keyboard_completion_route() {
    for route in 0..3 {
        let mut state = ready();
        state
            .preferences
            .input_names
            .insert("com.webos.app.hdmi1".into(), "HDMI".into());
        state.open(2);
        state.subpage = Some(crate::state::Subpage::Input("com.webos.app.hdmi1".into()));
        state.focus = Target::InputRename;
        state.activate();
        assert!(state.editing_text().is_empty());
        state.text("  BobX ");
        state.delete_surrounding_text(-3, 3);
        assert_eq!(state.editing_text(), "  Bo");
        state.text("b  ");
        assert_eq!(state.preferences.input_names["com.webos.app.hdmi1"], "HDMI");
        let effects = match route {
            0 => {
                state.overlay = Some(Overlay::SystemKeyboard);
                state.finish_text_input()
            }
            1 => state.back(),
            _ => {
                state.focus = Target::Key(crate::state::KEYS.len() - 1);
                state.activate()
            }
        };
        assert_eq!(effects, vec![Effect::Save]);
        assert_eq!(state.preferences.input_names["com.webos.app.hdmi1"], "Bob");
        assert_eq!(state.focus, Target::InputRename);
        assert!(state.finish_text_input().is_empty());
        state.activate();
        state.text("   ");
        assert!(state.back().is_empty());
        assert_eq!(state.preferences.input_names["com.webos.app.hdmi1"], "Bob");
    }
}

#[test]
fn input_name_actions_only_highlight_the_focused_row_and_keep_the_saved_mode() {
    let mut state = ready();
    state.preferences.reduced_motion = true;
    state
        .preferences
        .set_input_name("com.webos.app.hdmi1", "Console");
    state.open(2);
    state.focus = Target::Sidebar(crate::state::INPUTS_SECTION);
    state.activate();
    state.focus = Target::InputMode("com.webos.app.hdmi1".into());
    state.activate();
    for target in [Target::InputRename, Target::InputNameReset] {
        state.pointer_focus(target.clone());
        let scene = scene(&state);
        let highlighted: Vec<_> = scene
            .draw
            .iter()
            .filter_map(|draw| match draw {
                crate::renderer::Draw::Glass(rect, _, tint)
                    if rect.x == SETTINGS_X && rect.w == SETTINGS_WIDTH && tint[0] > 0.5 =>
                {
                    Some(rect.y)
                }
                _ => None,
            })
            .collect();
        let focused = scene.require_control(&target);
        assert_eq!(highlighted, vec![focused.rect.y]);
        assert!(scene.draw.iter().any(|draw| matches!(draw, crate::renderer::Draw::TintedImage(path, ..) if path.ends_with("check.lvec"))));
        assert_eq!(
            state
                .preferences
                .input_modes
                .get("com.webos.app.hdmi1")
                .copied()
                .unwrap_or_default(),
            InputMode::Auto
        );
        assert!(scene.draw.iter().any(
            |draw| matches!(draw, crate::renderer::Draw::Text(value, ..) if value == "Clear name")
        ));
    }
}

#[test]
fn clock_choices_only_highlight_focus_while_preserving_saved_checkmarks() {
    let mut state = ready();
    state.preferences.reduced_motion = true;
    state.preferences.show_seconds = true;
    state.open(2);
    state.focus = Target::Setting(1);
    state.activate();
    state.activate();
    for index in 0..crate::model::CLOCK_FORMATS.len() {
        state.pointer_focus(Target::Choice(index));
        let scene = scene(&state);
        let highlighted: Vec<_> = scene
            .draw
            .iter()
            .filter_map(|draw| match draw {
                crate::renderer::Draw::Glass(rect, _, tint)
                    if rect.x == SETTINGS_X && rect.w == SETTINGS_WIDTH && tint[0] > 0.5 =>
                {
                    Some(rect.y)
                }
                _ => None,
            })
            .collect();
        let focused = scene.require_control(&Target::Choice(index));
        assert_eq!(highlighted, vec![focused.rect.y]);
        let checks = scene.draw.iter().filter(|draw| matches!(draw, crate::renderer::Draw::TintedImage(path, ..) if path.ends_with("check.lvec"))).count();
        assert_eq!(checks, 1);
        assert!(!state.hour_24_clock());
        assert!(state.preferences.show_seconds);
    }
}

#[test]
fn clock_format_subpage_saves_and_restores_its_parent_row() {
    let mut state = ready();
    state.open(2);
    state.focus = Target::Setting(1);
    assert!(state.navigate(Direction::Right).is_empty());
    assert_eq!(state.subpage, Some(crate::state::Subpage::Clock));
    assert_eq!(state.focus, Target::ClockFormat);
    assert!(state.navigate(Direction::Right).is_empty());
    assert_eq!(state.subpage, Some(crate::state::Subpage::ClockFormat));
    assert_eq!(state.focus, Target::Choice(0));
    state.navigate(Direction::Down);
    state.navigate(Direction::Down);
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert_eq!(state.preferences.clock_hour_24, Some(true));
    assert!(state.hour_24_clock());
    assert!(!state.preferences.show_seconds);
    assert_eq!(state.subpage, Some(crate::state::Subpage::Clock));
    assert_eq!(state.focus, Target::ClockFormat);
    state.navigate(Direction::Left);
    assert!(state.subpage.is_none());
    assert_eq!(state.focus, Target::Setting(1));
    state.activate();
    state.activate();
    state.navigate(Direction::Left);
    assert_eq!(state.subpage, Some(crate::state::Subpage::Clock));
    assert_eq!(state.focus, Target::ClockFormat);
    state.back();
    assert_eq!(state.focus, Target::Setting(1));
    assert!(state.subpage.is_none());
}

#[test]
fn time_format_selects_seconds_without_changing_the_hour_format() {
    let mut state = ready();
    state.preferences.clock_hour_24 = Some(true);
    state.open(2);
    state.focus = Target::Setting(1);
    state.navigate(Direction::Right);
    assert_eq!(state.subpage, Some(crate::state::Subpage::Clock));
    assert!(!state.preferences.show_seconds);
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::ClockTimeFormat);
    state.navigate(Direction::Right);
    assert_eq!(state.subpage, Some(crate::state::Subpage::TimeFormat));
    assert_eq!(state.focus, Target::Choice(0));
    assert!(!state.has_control(&Target::Choice(2)));
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::Choice(1));
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert!(state.preferences.show_seconds);
    assert!(state.hour_24_clock());
    assert_eq!(state.subpage, Some(crate::state::Subpage::Clock));
    assert_eq!(state.focus, Target::ClockTimeFormat);
    state.activate();
    assert_eq!(state.focus, Target::Choice(1));
    state.back();
    assert_eq!(state.subpage, Some(crate::state::Subpage::Clock));
    assert_eq!(state.focus, Target::ClockTimeFormat);
    state.activate();
    state.navigate(Direction::Up);
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert!(!state.preferences.show_seconds);
    assert!(state.hour_24_clock());
    state.back();
    assert!(state.subpage.is_none());
    assert_eq!(state.focus, Target::Setting(1));
}

#[test]
fn system_maintenance_actions_share_an_icon_and_group_below_text_rendering() {
    let mut state = ready();
    state.open(2);
    state.section = crate::state::SYSTEM_SECTION;
    state.panel_started = None;
    let system = scene(&state);
    let rect = |index| system.require_control(&Target::Setting(index)).rect;
    let text = rect(7);
    let refresh = rect(3);
    let reset = rect(9);
    let quit = rect(5);
    let gap = |above: crate::state::Rect, below: crate::state::Rect| below.y - above.y - above.h;
    assert!(gap(text, refresh) > gap(refresh, reset));
    assert!(gap(reset, quit) > gap(refresh, reset));
    assert!((gap(refresh, reset) - 12.).abs() < 0.01);
    for action in [refresh, reset] {
        assert!(system.draw.iter().any(|draw| matches!(draw,
            crate::renderer::Draw::TintedImage(path, icon, ..)
                if path.ends_with("ui-icons/refresh.lvec")
                    && icon.y >= action.y && icon.y + icon.h <= action.y + action.h
        )));
    }
    state.focus = Target::Setting(9);
    state.direction(Direction::Up, &system.controls);
    assert_eq!(state.focus, Target::Setting(3));
    state.direction(Direction::Up, &system.controls);
    assert_eq!(state.focus, Target::Setting(7));
}

#[test]
fn text_rendering_choices_persist_and_back_restores_the_system_row() {
    use crate::{state::Subpage, text_rendering::TextRendering};
    let mut state = ready();
    state.open(2);
    state.section = crate::state::SYSTEM_SECTION;
    state.focus = Target::Setting(7);
    state.navigate(Direction::Right);
    assert_eq!(state.subpage, Some(Subpage::TextRendering));
    assert_eq!(state.focus, Target::Choice(0));
    assert!(scene(&state).draw.iter().any(|draw| matches!(
        draw,
        crate::renderer::Draw::Text(label, ..) if label == "Restart Luma to apply changes."
    )));
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::Choice(1));
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert_eq!(state.preferences.text_rendering, TextRendering::Analytic);
    assert_eq!(state.focus, Target::Setting(7));
    assert!(state.subpage.is_none());
    let saved = serde_json::to_value(&state.preferences).unwrap();
    assert_eq!(saved["text_rendering"], "analytic");
    let mut restored = State::new(serde_json::from_value(saved).unwrap());
    restored.open(2);
    restored.section = crate::state::SYSTEM_SECTION;
    restored.focus = Target::Setting(7);
    restored.activate();
    assert_eq!(restored.focus, Target::Choice(1));
    restored.direction(Direction::Down, &controls(&restored));
    assert_eq!(restored.focus, Target::Choice(0));
    restored.back();
    assert_eq!(restored.focus, Target::Setting(7));
    assert_eq!(restored.preferences.text_rendering, TextRendering::Analytic);
    restored.activate();
    restored.direction(Direction::Up, &controls(&restored));
    assert_eq!(restored.activate(), vec![Effect::Save]);
    assert_eq!(restored.preferences.text_rendering, TextRendering::Msaa);
}

#[test]
fn input_visibility_has_explicit_choices_and_returns_to_the_same_input() {
    let mut state = ready();
    state.open(2);
    state.focus = Target::Sidebar(crate::state::INPUTS_SECTION);
    state.activate();
    let id = "com.webos.app.hdmi1".to_string();
    state.focus = Target::InputMode(id.clone());
    state.activate();
    assert_eq!(state.focus, Target::Choice(2));
    state.navigate(Direction::Up);
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert_eq!(state.preferences.input_modes[&id], InputMode::Off);
    assert_eq!(state.focus, Target::InputMode(id.clone()));
    assert!(!state.preferences.input_visible(&state.inventory.inputs[0]));
    state.activate();
    state.back();
    assert_eq!(state.focus, Target::InputMode(id));
    assert_eq!(state.subpage, None);
    state.back();
    assert_eq!(state.focus, Target::Sidebar(crate::state::INPUTS_SECTION));
}

#[test]
fn background_sidebar_right_focuses_upload_and_ok_restores_the_applied_background() {
    let mut state = ready();
    state.open(2);
    state.preferences.background = "midnight".into();
    state.focus = Target::Sidebar(1);
    state.section = 1;
    state.navigate(Direction::Right);
    assert_eq!(state.focus, Target::UploadWallpaper);
    assert_eq!(state.preferences.background, "midnight");
    assert!(!state.preferences.wallpaper_cycle);
    assert!(state.overlay.is_none());
    state.navigate(Direction::Right);
    assert_eq!(state.focus, Target::WallpaperGradient);
    state.navigate(Direction::Right);
    assert_eq!(state.focus, Target::WallpaperCycle);
    state.navigate(Direction::Left);
    assert_eq!(state.focus, Target::WallpaperGradient);
    state.navigate(Direction::Left);
    assert_eq!(state.focus, Target::UploadWallpaper);
    state.navigate(Direction::Left);
    assert_eq!(state.focus, Target::Sidebar(1));
    state.navigate(Direction::Right);
    assert_eq!(state.focus, Target::UploadWallpaper);
    state.back();
    state.activate();
    assert_eq!(state.focus, Target::Background(0));
}

#[test]
fn hidden_apps_stay_out_of_the_drawer_but_remain_manageable() {
    let mut state = ready();
    state.open(1);
    let id = state.apps()[0].id.clone();
    state.preferences.hidden.push(id.clone());
    assert!(!state.apps().iter().any(|app| app.id == id));
    manage_apps(&mut state);
    assert!(state.apps().iter().any(|app| app.id == id));
}

#[test]
fn a_notice_does_not_escape_modal_focus_and_closing_restores_the_app() {
    let mut state = ready();
    manage_apps(&mut state);
    state.notify("Saved");
    state.focus = Target::App("netflix".into());
    state.options();
    assert!(controls(&state).iter().all(|c| matches!(
        c.target,
        Target::OpenApp | Target::MoveApp | Target::Option(_)
    )));
    state.focus = Target::Option(1);
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::Option(2));
    state.back();
    assert_eq!(state.focus, Target::App("netflix".into()));
}

#[test]
fn delete_confirmation_defaults_to_cancel_and_back_restores_side_popup() {
    let mut state = ready();
    state.preferences.reduced_motion = true;
    manage_apps(&mut state);
    state.focus = Target::App("netflix".into());
    let card = controls(&state)
        .into_iter()
        .find(|c| c.target == state.focus)
        .unwrap()
        .rect;
    let parent_draw_count = scene(&state).draw.len();
    state.options();
    let popup_scene = scene(&state);
    let popup = popup_scene.modal.unwrap();
    assert!(popup_scene.controls.iter().all(|control| matches!(
        control.target,
        Target::OpenApp | Target::MoveApp | Target::Option(_)
    )));
    assert!(!popup_scene.draw[parent_draw_count..].iter().any(|draw| matches!(draw,
        crate::renderer::Draw::Text(value, rect, ..) if popup.contains(rect.x, rect.y)
            && ["Netflix", "Streaming", "Select", "Close", "OK", "Back"].contains(&value.as_str()))));
    let action_icons: Vec<_> = popup_scene.draw[parent_draw_count..]
        .iter()
        .filter_map(|draw| match draw {
            crate::renderer::Draw::Image(_, rect, ..)
            | crate::renderer::Draw::TintedImage(_, rect, ..)
                if popup.contains(rect.x, rect.y) =>
            {
                Some(rect)
            }
            _ => None,
        })
        .collect();
    assert_eq!(action_icons.len(), 6);
    assert!(
        action_icons
            .iter()
            .all(|rect| rect.x > popup.x + popup.w - 80.)
    );
    assert!(
        popup.w <= 600. && card.w == 360.,
        "management keeps the gallery artwork and a compact action popup"
    );
    state.focus = Target::Option(2);
    let focused_scene = scene(&state);
    let delete_rect = focused_scene.require_control(&Target::Option(2)).rect;
    assert!(focused_scene.draw.iter().any(|draw| matches!(draw,
        crate::renderer::Draw::Shape(rect, _, _, color) if rect.x == delete_rect.x && rect.y == delete_rect.y
            && *color == [214. / 255., 59. / 255., 53. / 255., 1.])));
    assert!(focused_scene.draw.iter().any(|draw| matches!(draw,
        crate::renderer::Draw::Text(label, rect, _, color, _) if label == "Delete app" && delete_rect.contains(rect.x, rect.y)
            && *color == crate::renderer::WHITE)));
    assert!(state.activate().is_empty());
    assert!(matches!(state.overlay, Some(Overlay::Delete { .. })));
    assert_eq!(state.focus, Target::CancelDelete);
    let confirmation = scene(&state).modal.unwrap();
    assert_eq!(confirmation.w, 640.);
    assert!(confirmation.h < confirmation.w);
    assert!(
        controls(&state)
            .iter()
            .all(|c| matches!(c.target, Target::ConfirmDelete | Target::CancelDelete))
    );
    assert!(state.activate().is_empty());
    assert!(matches!(state.overlay, Some(Overlay::Options { .. })));
    assert_eq!(state.focus, Target::Option(2));
    state.activate();
    state.back();
    assert_eq!(state.focus, Target::Option(2));
    state.back();
    assert_eq!(state.focus, Target::App("netflix".into()));
}

#[test]
fn protected_apps_cannot_be_deleted_through_ui_or_worker() {
    for id in [
        crate::platform::APP_ID,
        crate::platform::HOME_ID,
        "com.webos.app.livetv",
        "com.webos.app.browser",
        "com.webos.app.settings",
        "com.webos.service.applicationmanager",
        "com.palm.app.settings",
        "com.palm.app.input",
        "com.lge.app.store",
        "com.lge.service.example",
        "com.luma.launcher",
        "com.luma.native",
        "com.luma.launcher.native",
        "org.webosbrew.hbchannel",
        "org.webosbrew.hbchannel.service",
        "org.webosbrew.homechooser",
        "invalid';command",
    ] {
        assert!(crate::platform::uninstall_request(id).is_err());
        let mut state = ready();
        state.inventory.apps.push(App::new(id, "Renamed app"));
        state.open(1);
        state.focus = Target::App(id.into());
        state.options();
        assert!(!state.has_control(&Target::Option(2)));
        state.focus = Target::Option(2);
        assert!(state.activate().is_empty());
        assert!(matches!(state.overlay, Some(Overlay::Options { .. })));
        state.overlay = Some(Overlay::Delete {
            id: id.into(),
            restore: Target::App(id.into()),
        });
        state.focus = Target::ConfirmDelete;
        assert!(state.activate().is_empty());
    }
    assert_eq!(
        crate::platform::uninstall_request("netflix").unwrap(),
        (
            "luna://com.webos.appInstallService/remove",
            json!({"id": "netflix", "subscribe": true})
        )
    );
    for id in [
        "com.example.app",
        "com.webosbrew.app",
        "com.palmtree.app",
        "com.lgeneric.app",
    ] {
        assert!(
            crate::platform::can_uninstall(id),
            "Unexpectedly protected: {id}"
        );
    }
}

#[test]
fn deletion_is_single_flight_and_only_success_cleans_up_preferences() {
    let mut state = ready();
    manage_apps(&mut state);
    state.preferences.favorites = Some(vec!["netflix".into(), "youtube.leanback.v4".into()]);
    state.preferences.hidden.push("netflix".into());
    state.focus = Target::App("netflix".into());
    state.options();
    state.focus = Target::Option(2);
    state.activate();
    state.focus = Target::ConfirmDelete;
    let cancel_before = controls(&state)
        .into_iter()
        .find(|c| c.target == Target::CancelDelete)
        .unwrap()
        .rect;
    assert_eq!(state.activate(), vec![Effect::Uninstall("netflix".into())]);
    assert_eq!(state.focus, Target::CancelDelete);
    let cancel_after = controls(&state)
        .into_iter()
        .find(|c| c.target == Target::CancelDelete)
        .unwrap()
        .rect;
    assert_eq!(
        [
            cancel_before.x,
            cancel_before.y,
            cancel_before.w,
            cancel_before.h
        ],
        [
            cancel_after.x,
            cancel_after.y,
            cancel_after.w,
            cancel_after.h
        ]
    );
    assert!(!state.has_control(&Target::ConfirmDelete));
    state.focus = Target::ConfirmDelete;
    assert!(state.activate().is_empty());
    assert!(state.uninstall_response("other".into(), Ok(())).is_empty());
    assert_eq!(state.uninstalling.as_deref(), Some("netflix"));
    assert_eq!(
        state.uninstall_response("netflix".into(), Err("denied".into())),
        vec![Effect::Refresh]
    );
    assert!(state.inventory.apps.iter().any(|a| a.id == "netflix"));
    assert!(state.preferences.hidden.contains(&"netflix".into()));
    assert_eq!(state.preferences.favorites.as_ref().unwrap().len(), 2);
    assert_eq!(state.focus, Target::App("netflix".into()));
    assert!(state.overlay.is_none());
    state.focus = Target::App("netflix".into());
    state.options();
    state.focus = Target::Option(2);
    state.activate();
    state.focus = Target::ConfirmDelete;
    state.activate();
    assert_eq!(
        state.uninstall_response("netflix".into(), Ok(())),
        vec![Effect::Save, Effect::Refresh]
    );
    assert!(!state.inventory.apps.iter().any(|a| a.id == "netflix"));
    assert!(state.preferences.hidden.is_empty());
    assert_eq!(
        state.preferences.favorites,
        Some(vec!["youtube.leanback.v4".into()])
    );
    assert!(state.overlay.is_none());
    assert_eq!(state.focus, Target::App("youtube.leanback.v4".into()));
}

#[test]
fn deletion_completion_does_not_steal_focus_after_dismissal() {
    let mut state = ready();
    state.uninstalling = Some("netflix".into());
    state.open(2);
    state.uninstall_response("netflix".into(), Ok(()));
    assert_eq!(state.page, Page::Settings);
    assert_eq!(state.focus, Target::Sidebar(0));
    assert!(state.overlay.is_none());
}

#[test]
fn main_ui_launches_directly_and_settings_opens_management() {
    for page in [0, 1] {
        let mut state = ready();
        state.open(page);
        state.focus = Target::App("netflix".into());
        assert_eq!(state.activate(), vec![Effect::Launch("netflix".into())]);
        assert!(state.overlay.is_none());
        assert_eq!(state.focus, Target::App("netflix".into()));
    }
    let mut state = ready();
    manage_apps(&mut state);
    state.focus = Target::App("netflix".into());
    assert!(state.activate().is_empty());
    assert!(matches!(state.overlay, Some(Overlay::Options { .. })));
    assert_eq!(state.focus, Target::OpenApp);
}

#[test]
fn uncertain_deletion_uses_complete_inventory_instead_of_visible_app_filtering() {
    use crate::platform::inventory_confirms_removal;
    assert_eq!(inventory_confirms_removal(&json!([]), "netflix"), Ok(true));
    assert_eq!(
        inventory_confirms_removal(&json!([{"id": "youtube.leanback.v4"}]), "netflix"),
        Ok(true)
    );
    assert_eq!(
        inventory_confirms_removal(&json!([{"id": "netflix", "visible": false}]), "netflix"),
        Ok(false)
    );
    assert!(inventory_confirms_removal(&json!({}), "netflix").is_err());
    assert!(inventory_confirms_removal(&json!([{}]), "netflix").is_err());
}

#[test]
fn failed_deletion_refreshes_inventory_and_closes_stale_confirmation() {
    let mut state = ready();
    manage_apps(&mut state);
    state.focus = Target::App("netflix".into());
    state.options();
    state.focus = Target::Option(2);
    state.activate();
    state.focus = Target::ConfirmDelete;
    state.activate();
    assert_eq!(
        state.uninstall_response("netflix".into(), Err("timeout".into())),
        vec![Effect::Refresh]
    );
    assert!(state.overlay.is_none());
    assert_eq!(state.focus, Target::App("netflix".into()));
    let mut inventory = demo_inventory();
    inventory.apps.retain(|app| app.id != "netflix");
    state.set_inventory(inventory, None);
    assert!(!state.apps().iter().any(|app| app.id == "netflix"));
    assert_ne!(state.focus, Target::App("netflix".into()));
}

#[test]
fn remote_header_focus_normalizes_scroll_but_hover_does_not() {
    let mut state = ready();
    state.open(1);
    state.scroll = 100.;
    state.pointer_focus(Target::InputsMenu);
    assert_eq!(state.scroll, 100.);
    state.focus(Target::SettingsMenu, &controls(&state));
    assert_eq!(state.scroll, 0.);
}

#[test]
fn reduced_motion_disables_panel_wallpaper_and_notification_animation() {
    let mut state = ready();
    state.preferences.reduced_motion = true;
    state.open(2);
    state.focus = Target::Setting(1);
    state.activate();
    assert!(!state.animating());
    state.back();
    state.focus = Target::Background(6);
    state.activate();
    state.notify("Saved");
    assert!(!state.animating());
}

#[test]
fn pinning_a_hidden_app_restores_it() {
    let mut state = ready();
    manage_apps(&mut state);
    state.preferences.hidden.push("org.jellyfin.webos".into());
    state.focus = Target::App("org.jellyfin.webos".into());
    state.options();
    assert_eq!(state.focus, Target::OpenApp);
    state.focus = Target::Option(0);
    state.activate();
    assert!(state.preferences.hidden.is_empty());
    assert!(
        state
            .preferences
            .favorites(&state.inventory.apps)
            .contains(&"org.jellyfin.webos".into())
    );
    assert_eq!(state.focus, Target::App("org.jellyfin.webos".into()));
}

#[test]
fn language_selection_restores_its_parent_and_is_saved_with_preferences() {
    let mut state = ready();
    state.open(2);
    state.focus = Target::Setting(4);
    state.navigate(Direction::Right);
    assert_eq!(state.subpage, Some(crate::state::Subpage::Language));
    assert_eq!(
        state.focus,
        Target::Choice(crate::i18n::Language::En.index())
    );
    state.navigate(Direction::Up);
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert_eq!(state.preferences.language, crate::i18n::Language::De);
    assert_eq!(state.focus, Target::Setting(4));
    state.activate();
    state.navigate(Direction::Left);
    assert_eq!(state.focus, Target::Setting(4));
}

#[test]
fn remote_can_select_and_restore_every_language() {
    for (index, language) in crate::i18n::Language::ALL.into_iter().enumerate() {
        let mut state = ready();
        state.open(2);
        state.focus = Target::Setting(4);
        state.activate();
        for _ in 0..crate::i18n::Language::En.index() {
            state.navigate(Direction::Up);
        }
        for _ in 0..index {
            state.navigate(Direction::Down);
        }
        assert_eq!(state.focus, Target::Choice(index));
        let focused = controls(&state)
            .into_iter()
            .find(|control| control.target == state.focus)
            .unwrap();
        let viewport = state.content_viewport();
        assert!(focused.rect.y >= viewport.y);
        assert!(focused.rect.y + focused.rect.h <= viewport.y + viewport.h);
        assert_eq!(state.activate(), vec![Effect::Save]);
        assert_eq!(state.preferences.language, language);
        assert_eq!(state.focus, Target::Setting(4));

        let saved = serde_json::to_value(&state.preferences).unwrap();
        let mut restored = State::new(serde_json::from_value(saved).unwrap());
        restored.open(2);
        restored.focus = Target::Setting(4);
        restored.activate();
        assert_eq!(restored.preferences.language, language);
        assert_eq!(restored.focus, Target::Choice(index));
        restored.direction(Direction::Down, &controls(&restored));
        assert_eq!(
            restored.focus,
            Target::Choice((index + 1) % crate::i18n::Language::ALL.len())
        );
    }
}

#[test]
fn settings_order_and_language_sort() {
    use crate::i18n::Language;
    assert!(
        Language::ALL
            .windows(2)
            .all(|pair| pair[0].name().to_lowercase() < pair[1].name().to_lowercase())
    );
    for (index, language) in Language::ALL.into_iter().enumerate() {
        assert_eq!(language.index(), index);
    }
    let mut state = ready();
    state.open(2);
    let general = controls(&state);
    let language = general
        .iter()
        .find(|control| control.target == Target::Setting(4))
        .unwrap();
    let motion = general
        .iter()
        .find(|control| control.target == Target::Setting(2))
        .unwrap();
    assert!(language.rect.y < motion.rect.y);
}

#[test]
fn unsupported_language_preferences_recover_without_losing_other_choices() {
    let preferences: Preferences = serde_json::from_value(
        json!({"language":"unknown","favorites":["netflix"],"show_home_names":true}),
    )
    .unwrap();
    assert_eq!(preferences.language, crate::i18n::Language::En);
    assert!(
        serde_json::to_value(&preferences)
            .unwrap()
            .get("show_home_names")
            .is_none()
    );
    assert_eq!(preferences.favorites, Some(vec!["netflix".into()]));
}

#[test]
fn unrelated_app_ids_and_titles_keep_their_installed_artwork() {
    for (id, title) in [
        ("com.tvweb.dashboard", "Glasshouse"),
        ("com.example.ardent", "Notes"),
        ("com.example.3ard", "Notes"),
        ("com.example.ard3", "Notes"),
        ("com.example.plexus", "Notes"),
        ("com.example.media", "Standard dashboard"),
        ("com.example.media", "netflixer"),
        ("com.example.media", "preNetflix"),
        ("amazon.alexa.view", "Amazon Alexa"),
        ("com.example.spotify", "Spotify tools"),
        ("com.example.media", "Plex"),
        ("com.example.browser", "Web Browser"),
        ("com.example.livetv", "Live TV"),
    ] {
        let app = App::new(id, title);
        assert_eq!(
            app.brand, "generic",
            "An unrelated application must not be rebranded: {id} / {title}"
        );
    }
}

#[test]
fn curated_branding_does_not_use_title_words_or_partial_id_matches() {
    for (id, title) in [
        ("com.example.ard_more", "Notes"),
        ("com.example.more-ard", "Notes"),
        ("com.example.ARD", "Notes"),
        ("com.example.media", "ARD"),
        ("com.example.media", "(ARD)"),
        ("com.example.media", "ARD미디어테크"),
        ("com.example.media", "아에르데ARD"),
        ("com.example.media", "아에르데ARD미디어테크"),
        ("com.example.dashboard", "ARD"),
        ("com.example.media", "standard ardent ARD"),
    ] {
        let app = App::new(id, title);
        assert_eq!(
            app.brand, "generic",
            "Only an exact app ID may select curated artwork: {id} / {title}"
        );
    }
}

#[test]
fn known_app_ids_keep_their_artwork() {
    let apps = demo_inventory().apps;
    let expected = [
        ("com.webos.app.livetv", "live-tv"),
        ("netflix", "netflix"),
        ("youtube.leanback.v4", "youtube"),
        ("com.apple.appletv", "apple-tv"),
        ("com.disney.disneyplus-prod", "disney-plus"),
        ("amazon", "prime-video"),
        ("plex", "plex"),
        ("spotify-beehive", "spotify"),
        ("org.jellyfin.webos", "jellyfin"),
        ("org.xbmc.kodi", "kodi"),
        ("com.limelight.webos", "moonlight"),
        ("org.webosbrew.hbchannel", "homebrew"),
        ("com.webos.app.browser", "browser"),
        ("com.arte.tv", "arte"),
        ("de.zdf.app.zdfm3", "zdf"),
        ("ard.mediathek", "das-erste"),
    ];
    for (id, brand) in expected {
        let app = apps.iter().find(|app| app.id == id).unwrap();
        assert_eq!(app.brand, brand, "Known app {id} must retain its brand");
    }
}

#[test]
fn hdmi_plug_in_reports_the_cable_state_when_connected_only_means_present() {
    let inputs = normalize_inputs(&json!([
        {"id":"HDMI_1","label":"HDMI 1","port":1,"connected":true,"appId":"com.webos.app.hdmi1","hdmiPlugIn":false},
        {"id":"HDMI_2","label":"AVR-X1800H","port":2,"connected":true,"appId":"com.webos.app.hdmi2","hdmiPlugIn":true},
        {"id":"HDMI_3","label":"HDMI 3","port":3,"connected":true,"appId":"com.webos.app.hdmi3","hdmiPlugIn":false},
        {"id":"HDMI_4","label":"HDMI 4","port":4,"connected":true,"appId":"com.webos.app.hdmi4","hdmiPlugIn":false}
    ]))
    .unwrap();
    let connected: Vec<_> = inputs
        .iter()
        .map(|input| (input.id.as_str(), input.connected))
        .collect();
    assert_eq!(
        connected,
        [
            ("com.webos.app.hdmi1", Some(false)),
            ("com.webos.app.hdmi2", Some(true)),
            ("com.webos.app.hdmi3", Some(false)),
            ("com.webos.app.hdmi4", Some(false)),
        ]
    );
    assert_eq!(inputs[1].title, "AVR-X1800H");
    let preferences = Preferences::default();
    let visible: Vec<_> = inputs
        .iter()
        .filter(|input| preferences.input_visible(input))
        .map(|input| input.id.as_str())
        .collect();
    assert_eq!(visible, ["com.webos.app.hdmi2"]);
}

#[test]
fn inputs_without_hdmi_plug_in_keep_the_connected_report() {
    let inputs = normalize_inputs(&json!([
        {"appId":"com.webos.app.hdmi1","id":"HDMI_1","port":1,"connected":true},
        {"appId":"com.webos.app.hdmi2","id":"HDMI_2","port":2,"connected":false},
        {"appId":"com.webos.app.hdmi3","connected":true,"hdmiPlugIn":"yes"},
        {"appId":"com.webos.app.hdmi4"}
    ]))
    .unwrap();
    let connected: Vec<_> = inputs.iter().map(|input| input.connected).collect();
    assert_eq!(connected, [Some(true), Some(false), Some(true), None]);
}

#[test]
fn input_names_are_sanitized_and_old_preferences_load_without_them() {
    let old: Preferences = serde_json::from_value(json!({"background": "forest"})).unwrap();
    assert!(old.input_names.is_empty());
    let mut preferences: Preferences = serde_json::from_value(json!({
        "input_names": {
            "com.webos.app.hdmi1": "  Play\nStation\t5  ",
            "com.webos.app.hdmi2": "   ",
            "bad;id": "Ignored",
            "com.webos.app.hdmi3": "A".repeat(60),
        }
    }))
    .unwrap();
    preferences.sanitize();
    assert_eq!(
        preferences.input_names,
        BTreeMap::from([
            (
                "com.webos.app.hdmi1".to_string(),
                "PlayStation5".to_string()
            ),
            (
                "com.webos.app.hdmi3".to_string(),
                "A".repeat(crate::model::INPUT_NAME_LIMIT)
            ),
        ])
    );
    assert!(preferences.set_input_name("com.webos.app.hdmi2", " DENON "));
    assert!(!preferences.set_input_name("com.webos.app.hdmi2", "DENON"));
    assert_eq!(preferences.input_names["com.webos.app.hdmi2"], "DENON");
    assert!(preferences.set_input_name("com.webos.app.hdmi2", ""));
    assert!(!preferences.input_names.contains_key("com.webos.app.hdmi2"));
    assert!(!preferences.set_input_name("bad;id", "Name"));
}

#[test]
fn custom_input_names_keep_the_label_port_and_status_as_detail() {
    let mut preferences = Preferences::default();
    let input = Input {
        id: "com.webos.app.hdmi2".into(),
        title: "AVR-X1800H".into(),
        port: "HDMI 2".into(),
        connected: Some(true),
        signal: None,
    };
    let language = preferences.language;
    let status = |preferences: &Preferences| {
        view::input_status(&input, preferences.input_name(&input).is_some(), language)
    };
    assert_eq!(preferences.input_title(&input), "HDMI 2");
    assert_eq!(status(&preferences), "AVR-X1800H · Connected");
    preferences.set_input_name(&input.id, "DENON");
    assert_eq!(preferences.input_title(&input), "DENON");
    assert_eq!(status(&preferences), "AVR-X1800H · HDMI 2 · Connected");
    let plain = Input {
        title: "HDMI 2".into(),
        ..input.clone()
    };
    assert_eq!(
        view::input_status(&plain, true, language),
        "HDMI 2 · Connected"
    );
    assert_eq!(view::input_status(&plain, false, language), "Connected");
}

#[test]
fn remote_renames_and_resets_an_input_from_its_settings_page() {
    let mut state = ready();
    state.open(2);
    state.focus = Target::Sidebar(crate::state::INPUTS_SECTION);
    state.activate();
    let id = "com.webos.app.hdmi2".to_string();
    state.focus = Target::InputMode(id.clone());
    state.activate();
    assert_eq!(state.focus, Target::Choice(2));
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::InputRename);
    assert!(!state.has_control(&Target::InputNameReset));
    state.activate();
    assert!(matches!(state.overlay, Some(Overlay::Keyboard)));
    state.text("DENONX");
    state.delete();
    assert_eq!(state.back(), vec![Effect::Save]);
    assert_eq!(state.focus, Target::InputRename);
    assert_eq!(state.preferences.input_names[&id], "DENON");
    assert_eq!(
        state.preferences.input_title(&state.inventory.inputs[1]),
        "DENON"
    );
    // Dismissing an empty keyboard keeps the saved name.
    state.activate();
    assert!(state.finish_text_input().is_empty());
    assert_eq!(state.preferences.input_names[&id], "DENON");
    state.navigate(Direction::Down);
    assert_eq!(state.focus, Target::InputNameReset);
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert!(state.preferences.input_names.is_empty());
    assert_eq!(state.focus, Target::InputRename);
    state.navigate(Direction::Up);
    assert_eq!(state.focus, Target::Choice(2));
    state.focus = Target::InputRename;
    state.navigate(Direction::Left);
    assert_eq!(state.focus, Target::InputMode(id));
    assert_eq!(state.subpage, None);
}

#[test]
fn keyboard_done_saves_a_typed_input_name() {
    let mut state = ready();
    state.open(2);
    state.focus = Target::Sidebar(crate::state::INPUTS_SECTION);
    state.activate();
    state.focus = Target::InputMode("com.webos.app.hdmi1".into());
    state.activate();
    state.focus = Target::InputRename;
    state.activate();
    state.text("PS5");
    state.focus = Target::Key(
        crate::state::KEYS
            .iter()
            .position(|k| *k == "Done")
            .unwrap(),
    );
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert_eq!(state.preferences.input_names["com.webos.app.hdmi1"], "PS5");
    assert!(state.overlay.is_none());
}

#[test]
fn home_preload_launches_start_hidden() {
    for key in ["nid", "appId"] {
        for id in [crate::platform::HOME_ID, crate::platform::FULL_HOME_ID] {
            for mode in [
                "full",
                "semi-full",
                "partial",
                "minimal",
                "criu",
                "future-mode",
            ] {
                let mut options = crate::Options::default();
                options.apply_launch_metadata(&json!({
                    "@system_native_app": true,
                    (key): id,
                    "preload": mode,
                }));
                assert!(options.webos_home);
                assert_eq!(options.preload.as_deref(), Some(mode));
                assert!(options.start_hidden(), "{key}={id}, preload={mode}");
            }
        }
    }
}

#[test]
fn ordinary_home_launches_do_not_start_hidden() {
    for metadata in [
        json!({"nid": crate::platform::HOME_ID}),
        json!({"nid": crate::platform::HOME_ID, "preload": ""}),
        json!({"nid": crate::platform::HOME_ID, "preload": true}),
        json!({"nid": crate::platform::HOME_ID, "preload": null}),
        json!({"nid": crate::platform::HOME_ID, "preload": 1}),
    ] {
        let mut options = crate::Options::default();
        options.apply_launch_metadata(&metadata);
        assert!(options.webos_home);
        assert_eq!(options.preload, None);
        assert!(!options.start_hidden(), "{metadata}");
    }
}

#[test]
fn normal_app_preload_does_not_change_startup_visibility() {
    for metadata in [
        json!({"nid": crate::platform::APP_ID, "preload": "full"}),
        json!({"appId": crate::platform::APP_ID, "preload": "full"}),
        json!({"preload": "full"}),
        json!({}),
    ] {
        let mut options = crate::Options::default();
        options.apply_launch_metadata(&metadata);
        assert!(!options.webos_home);
        assert_eq!(options.preload, None);
        assert!(!options.start_hidden(), "{metadata}");
    }
}

#[test]
fn direct_lifecycle_registration_preserves_app_and_legacy_home_identities() {
    use crate::platform::{APP_ID, direct_lifecycle_id, home_id};
    // Home Chooser and tile launches are the installed app, regardless of root status.
    assert_eq!(direct_lifecycle_id(false, false), Some(APP_ID));
    assert_eq!(direct_lifecycle_id(false, true), Some(APP_ID));
    // Executable replacement keeps LG's identity; staged Home retains its existing fallback.
    assert_eq!(direct_lifecycle_id(true, true), Some(home_id()));
    assert_eq!(direct_lifecycle_id(true, false), None);
}

#[test]
fn home_lifecycle_replies_map_for_both_registration_versions() {
    use crate::platform::Lifecycle;
    // Lifecycle v2 (registerApp, in place of LG's Home executable) names it in "event".
    assert_eq!(
        Lifecycle::from_reply(&json!({"event": "relaunch", "reason": "hotKey"})),
        Some(Lifecycle::Relaunch)
    );
    assert_eq!(
        Lifecycle::from_reply(&json!({"event": "close"})),
        Some(Lifecycle::Close)
    );
    // Lifecycle v1 (registerNativeApp for a staged Home manifest on webOS 10/11) in "message".
    assert_eq!(
        Lifecycle::from_reply(&json!({
            "parameters": {"launchType": "homeKey", "activateType": "home"},
            "returnValue": true,
            "message": "relaunch"
        })),
        Some(Lifecycle::Relaunch)
    );
    assert_eq!(
        Lifecycle::from_reply(&json!({"returnValue": true, "message": "close"})),
        Some(Lifecycle::Close)
    );
    // Acknowledgements and keep-alive need no action.
    for reply in [
        json!({"returnValue": true, "message": "registered"}),
        json!({"event": "registered"}),
        json!({"event": "pause", "reason": "keepAlive"}),
        json!({"returnValue": false, "errorText": "refused"}),
    ] {
        assert_eq!(Lifecycle::from_reply(&reply), None, "{reply}");
    }
}

#[test]
fn home_lifecycle_fallback_retries_legacy_and_other_versions_but_not_current_failures() {
    use crate::platform::{disable_home_lifecycle, home_lifecycle_disabled};
    let directory = std::env::temp_dir().join(format!(
        "luma-lifecycle-fallback-test-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let marker = directory.join("no-lifecycle");
    assert!(!home_lifecycle_disabled(&marker, "3.6.2"));

    // A legacy empty marker no longer disables registration indefinitely.
    std::fs::write(&marker, b"").unwrap();
    assert!(!home_lifecycle_disabled(&marker, "3.6.2"));

    // A failed retry records this release. Repeated launches retain the safety fallback.
    disable_home_lifecycle(&marker, "3.6.2").unwrap();
    assert!(home_lifecycle_disabled(&marker, "3.6.2"));
    assert!(home_lifecycle_disabled(&marker, "3.6.2"));

    // Upgrades (and switching releases) retry; merely reading does not erase the marker.
    assert!(!home_lifecycle_disabled(&marker, "3.6.3"));
    assert!(!home_lifecycle_disabled(&marker, "3.6.1"));
    assert!(home_lifecycle_disabled(&marker, "3.6.2"));
    disable_home_lifecycle(&marker, "3.6.3").unwrap();
    assert!(home_lifecycle_disabled(&marker, "3.6.3"));

    // Malformed, unknown and unreadable markers fail safe instead of retrying endlessly.
    for contents in ["broken", "{}", r#"{"version":null}"#, r#"{"version":""}"#] {
        std::fs::write(&marker, contents).unwrap();
        assert!(home_lifecycle_disabled(&marker, "3.6.3"), "{contents}");
    }
    assert!(home_lifecycle_disabled(&directory, "3.6.3"));
    assert!(disable_home_lifecycle(&directory, "3.6.3").is_err());
    std::fs::remove_file(marker).unwrap();
    std::fs::remove_dir(directory).unwrap();
}

#[test]
fn foreground_check_needs_focus_after_a_relaunch_from_the_background() {
    use crate::platform::ForegroundCheck;
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let late = start + ForegroundCheck::TIMEOUT;

    // Relaunch while hidden, then only Shown (SDL emits it for SDL_ShowWindow itself): fails.
    let mut check = ForegroundCheck::default();
    check.relaunched(start, false);
    assert!(!check.failed(start + Duration::from_secs(1)));
    assert!(check.failed(late));
    // Reported once.
    assert!(!check.failed(late + Duration::from_secs(1)));

    // FocusGained or a remote key in time: no failure.
    let mut check = ForegroundCheck::default();
    check.relaunched(start, false);
    check.confirmed();
    assert!(!check.failed(late));

    // Already focused and visible (Home pressed on Home): nothing to check.
    let mut check = ForegroundCheck::default();
    check.relaunched(start, true);
    assert!(!check.failed(late));

    // A later relaunch from the background is checked again.
    check.relaunched(late, false);
    assert!(check.failed(late + ForegroundCheck::TIMEOUT));
}

#[test]
fn prewarm_waits_until_idle() {
    let mut state = ready();
    let mut jobs = vec![Page::Settings, Page::Apps];
    state.dirty = false;
    assert_eq!(crate::next_prewarm(&mut jobs, &state, false), None);
    assert_eq!(
        crate::next_prewarm(&mut jobs, &state, true),
        Some(Page::Apps)
    );
    assert_eq!(
        crate::next_prewarm(&mut jobs, &state, true),
        Some(Page::Settings)
    );
    assert_eq!(crate::next_prewarm(&mut jobs, &state, true), None);
}

#[test]
fn failed_first_inventory_keeps_loading_until_retries_are_used_up() {
    let mut state = State::new(Preferences::default());
    state.loading = true;
    for attempt in 1..=crate::state::INVENTORY_RETRIES {
        assert_eq!(
            state.inventory_failed("The TV service timed out".into()),
            Some(crate::state::INVENTORY_RETRY_DELAY)
        );
        assert_eq!(state.inventory_failures, attempt);
        assert!(state.loading && state.error.is_none());
    }
    assert_eq!(
        state.inventory_failed("The TV service timed out".into()),
        None
    );
    assert!(!state.loading);
    assert_eq!(state.error.as_deref(), Some("The TV service timed out"));
    assert_eq!(state.first_content(), Target::Retry);
    // Retry by hand starts a fresh round of automatic retries.
    assert_eq!(state.inventory_failures, 0);
}

#[test]
fn inventory_success_resets_failures_and_later_failures_show_at_once() {
    let mut state = State::new(Preferences::default());
    state.loading = true;
    assert!(state.inventory_failed("timeout".into()).is_some());
    state.set_inventory(demo_inventory(), None);
    assert_eq!(state.inventory_failures, 0);
    state.loading = true;
    // Apps are on screen already: a failed refresh is reported, not retried behind them.
    assert_eq!(state.inventory_failed("timeout".into()), None);
    assert!(!state.loading && state.error.is_some());
    assert!(!state.inventory.apps.is_empty());
}

#[test]
fn settings_lists_keep_bottom_padding_for_remote_and_wheel_scrolling() {
    use crate::state::{SETTINGS_LIST_BOTTOM_PADDING, Subpage};
    for backgrounds in [false, true] {
        let mut state = ready();
        state.preferences.reduced_motion = true;
        state.open(2);
        if backgrounds {
            state.set_wallpapers(
                (1..=16)
                    .map(|index| crate::wallpapers::Wallpaper {
                        id: format!("custom-{index:032x}"),
                        directory: std::path::PathBuf::from(".build/padding-fixture"),
                        has_original: true,
                        has_subtle: false,
                    })
                    .collect(),
            );
        }
        state.section = if backgrounds { 1 } else { 0 };
        state.subpage = if backgrounds {
            None
        } else {
            Some(Subpage::Language)
        };
        let last = if backgrounds {
            Target::Background(state.background_count() - 1)
        } else {
            Target::Choice(crate::i18n::Language::ALL.len() - 1)
        };
        state.focus = last.clone();
        state.reveal_focus(&controls(&state));
        let bottom =
            state.content_viewport().y + state.content_viewport().h - SETTINGS_LIST_BOTTOM_PADDING;
        let rect = controls(&state)
            .into_iter()
            .find(|c| c.target == last)
            .unwrap()
            .rect;
        assert!(rect.y + rect.h <= bottom + 0.01);
        state.wheel_scroll(&controls(&state), Some((1000., 600.)), 0., -1000.);
        let rect = controls(&state)
            .into_iter()
            .find(|c| c.target == last)
            .unwrap()
            .rect;
        assert!((rect.y + rect.h - bottom).abs() < 0.01);
    }
}

#[test]
fn language_list_scrolls_under_fixed_ui_with_a_clip_below_the_title() {
    use crate::{renderer::Draw, state::Subpage};
    let mut state = ready();
    state.preferences.reduced_motion = true;
    state.open(2);
    state.subpage = Some(Subpage::Language);
    state.scroll = 180.;
    let rendered = scene(&state);
    let first = rendered.require_control(&Target::Choice(0));
    assert!(first.rect.y < state.content_viewport().y);
    // The rows are clipped below the title, so they never cover it.
    assert!(
        rendered
            .draw
            .iter()
            .any(|draw| matches!(draw, Draw::Clip(Some(_))))
    );
    let nav = rendered.require_control(&Target::SettingsMenu);
    let (x, y) = nav.rect.center();
    assert_eq!(
        state.hit_test(&rendered.controls, x, y),
        Some(Target::SettingsMenu)
    );
}

#[test]
fn drawer_grid_is_clipped_below_the_fixed_dock() {
    use crate::renderer::Draw;
    let mut state = ready();
    state.open(1);
    state.drawer_visibility = 1.;
    state.scroll = 400.;
    let rendered = scene(&state);
    assert!(
        rendered.draw.iter().any(
            |draw| matches!(draw, Draw::Clip(Some(rect)) if rect.y == state.apps_viewport().y)
        )
    );
    let nav = rendered.require_control(&Target::SettingsMenu);
    let (x, y) = nav.rect.center();
    assert_eq!(
        state.hit_test(&rendered.controls, x, y),
        Some(Target::SettingsMenu)
    );
}

#[test]
fn date_formats_preserve_localized_default_and_pad_numeric_dates() {
    use crate::{i18n::Language, model::DateFormat};
    let now = time::Date::from_calendar_date(2026, time::Month::February, 3)
        .unwrap()
        .midnight()
        .assume_utc();
    for language in Language::ALL {
        assert_eq!(
            DateFormat::Localized.format(language, now),
            language.date(now)
        );
        assert_eq!(DateFormat::DayMonthYear.format(language, now), "03.02.2026");
        assert_eq!(DateFormat::MonthDayYear.format(language, now), "02/03/2026");
        assert_eq!(DateFormat::YearMonthDay.format(language, now), "2026-02-03");
        for key in ["date", "dateFormat", "dateLocalized"] {
            assert_ne!(language.t(key), key);
        }
    }
}

#[test]
fn lumas_virtual_input_is_hidden_from_its_own_input_row() {
    let inputs = normalize_inputs(&json!([
        {"appId":"com.faptaincrunch.luma", "id":"LUMA", "label":"Luma"},
        {"appId":"com.webos.app.hdmi1", "id":"HDMI_1", "port":1}
    ]))
    .unwrap();
    assert_eq!(inputs.len(), 1);
    assert_eq!(inputs[0].id, "com.webos.app.hdmi1");
}

#[test]
fn tv_input_row_reads_once_toggles_and_rereads_after_a_failed_change() {
    use crate::state::{TV_INPUT_ROW, TvInput};
    let mut state = ready();
    assert_eq!(state.tv_input_due(), None);
    state.open(2);
    state.section = crate::state::SYSTEM_SECTION;
    assert_eq!(state.tv_input_due(), Some(Effect::TvInput(None)));
    assert_eq!(state.tv_input_due(), None);
    assert!(state.has_control(&Target::Setting(TV_INPUT_ROW)));
    state.focus = Target::Setting(TV_INPUT_ROW);
    assert_eq!(state.activate(), vec![]);
    assert!(state.tv_input_response(None, Ok(false)).is_empty());
    assert_eq!(state.activate(), vec![Effect::TvInput(Some(true))]);
    assert_eq!(state.tv_input, TvInput::Busy);
    assert!(state.tv_input_response(Some(true), Ok(true)).is_empty());
    assert_eq!(state.tv_input, TvInput::Known(true));
    assert_eq!(state.activate(), vec![Effect::TvInput(Some(false))]);
    assert_eq!(
        state.tv_input_response(Some(false), Err("denied".into())),
        vec![Effect::TvInput(None)]
    );
    assert!(state.notice.is_some());
    assert!(
        state
            .tv_input_response(None, Err("no root".into()))
            .is_empty()
    );
    assert_eq!(state.tv_input, TvInput::Unavailable);
    assert_eq!(state.activate(), vec![Effect::TvInput(Some(true))]);
}

#[test]
fn settings_app_cards_draw_shadows_faces_then_logos_like_the_drawer() {
    use crate::renderer::Draw;
    let mut state = ready();
    state.open(2);
    state.section = crate::state::APPS_SECTION;
    state.focus = Target::Sidebar(crate::state::APPS_SECTION);
    let draws = scene(&state).draw;
    let clip = draws
        .iter()
        .position(|draw| matches!(draw, Draw::Clip(Some(_))))
        .unwrap();
    let end = clip
        + draws[clip..]
            .iter()
            .position(|draw| matches!(draw, Draw::Clip(None)))
            .unwrap();
    let cards = &draws[clip..end];
    let last_shadow = cards
        .iter()
        .rposition(|draw| matches!(draw, Draw::Shadow(..)))
        .unwrap();
    let first_logo = cards
        .iter()
        .position(|draw| matches!(draw, Draw::Image(path, ..) | Draw::TintedImage(path, ..) if path.ends_with(".lvec")))
        .unwrap();
    let last_face = cards
        .iter()
        .rposition(|draw| {
            matches!(draw, Draw::AppImage(..))
                || matches!(draw, Draw::Image(path, ..) if !path.ends_with(".lvec"))
        })
        .unwrap();
    assert!(
        cards
            .iter()
            .filter(|draw| matches!(draw, Draw::Shadow(..)))
            .count()
            > 3
    );
    assert!(last_shadow < last_face && last_face < first_logo);
}

#[test]
fn the_clock_follows_the_language_until_a_format_is_chosen() {
    use crate::i18n::Language;
    let mut state = ready();
    assert!(!state.hour_24_clock(), "English: 12 hours");
    state.preferences.language = Language::De;
    assert!(state.hour_24_clock(), "German: 24 hours");
    state.preferences.clock_hour_24 = Some(false);
    assert!(!state.hour_24_clock(), "a chosen format wins");
    state.preferences.language = Language::En;
    state.preferences.clock_hour_24 = Some(true);
    assert!(state.hour_24_clock());
}

#[test]
fn the_clock_follows_the_tv_region_before_the_language() {
    use crate::i18n::Language;
    use crate::model::tv_hour_24;
    let regions = crate::model::TWELVE_HOUR_REGIONS;
    assert!(
        regions.windows(2).all(|pair| pair[0] < pair[1]),
        "sorted for binary_search"
    );
    let locales =
        |fmt: &str, ui: &str| json!({"clock": "locale", "locales": {"FMT": fmt, "UI": ui}});
    assert_eq!(tv_hour_24(&locales("en-GB", "de-DE")), Some(true));
    assert_eq!(tv_hour_24(&locales("en-US", "en-US")), Some(false));
    assert_eq!(tv_hour_24(&locales("en-us", "de-DE")), Some(false));
    assert_eq!(
        tv_hour_24(&locales("en-AU", "de-DE")),
        Some(false),
        "FMT wins over UI"
    );
    assert_eq!(tv_hour_24(&locales("zh-Hans-CN", "zh-Hans-CN")), Some(true));
    assert_eq!(
        tv_hour_24(&json!({"locales": {"UI": "en-CA"}})),
        Some(false)
    );
    assert_eq!(
        tv_hour_24(&json!({"clock": "24", "locales": {"FMT": "en-US"}})),
        Some(true)
    );
    assert_eq!(
        tv_hour_24(&json!({"clock": "12", "locales": {"FMT": "de-DE"}})),
        Some(false)
    );
    assert_eq!(
        tv_hour_24(&json!({"locales": {"FMT": "en"}})),
        None,
        "no region"
    );
    assert_eq!(
        tv_hour_24(&locales("en", "en-GB")),
        Some(true),
        "UI's region when FMT names none"
    );
    assert_eq!(
        tv_hour_24(&locales("en-US-u-ca-gregory", "de-DE")),
        Some(false),
        "region before -u- extension"
    );
    assert_eq!(
        tv_hour_24(&locales("ca-ES-valencia", "en-US")),
        Some(true),
        "region before variant subtag"
    );
    assert_eq!(
        tv_hour_24(&locales("en-GB.UTF-8", "en-US")),
        Some(true),
        "strip codeset suffix"
    );
    assert_eq!(
        tv_hour_24(&json!({"locales": {"FMT": "EN"}})),
        None,
        "bare tag without separator has no region"
    );
    assert_eq!(
        tv_hour_24(&locales("zh-Hans-TW", "de-DE")),
        Some(false),
        "region after script subtag"
    );
    assert_eq!(
        tv_hour_24(&json!({"locales": {"FMT": "en-u-rg-GB"}})),
        None,
        "stop at singleton extension"
    );
    assert_eq!(
        tv_hour_24(&json!({"locales": {"FMT": "es-419"}})),
        None,
        "UN M.49 numeric region counts as no region"
    );
    assert_eq!(
        tv_hour_24(&locales("es-419", "es-MX")),
        Some(false),
        "UI fallback after UN M.49 numeric region in FMT"
    );
    assert_eq!(
        tv_hour_24(&locales("de_DE@euro", "en-US")),
        Some(true),
        "strip modifier suffix"
    );
    for region in ["MX", "CO", "CR", "KR", "TW", "EG"] {
        assert_eq!(
            tv_hour_24(&locales(&format!("es-{region}"), "de-DE")),
            Some(false),
            "{region} uses 12-hour"
        );
    }
    for region in ["GB", "DE", "BR", "JP", "CN", "ZA"] {
        assert_eq!(
            tv_hour_24(&locales(&format!("en-{region}"), "en-US")),
            Some(true),
            "{region} uses 24-hour"
        );
    }
    assert_eq!(tv_hour_24(&json!({})), None);

    // Real webOS 5.6.2 reply: FMT is en-GB, clock is "locale" -> 24-hour.
    let webos5_reply = json!({
        "settings": {
            "localeInfo": {
                "locales": {"UI": "de-DE", "TV": "en-GB", "FMT": "en-GB"},
                "clock": "locale"
            }
        },
        "returnValue": true
    });
    let webos5_clock = tv_hour_24(
        webos5_reply
            .get("settings")
            .unwrap()
            .get("localeInfo")
            .unwrap(),
    );
    assert_eq!(webos5_clock, Some(true));

    // TV value beats the language and is kept runtime-only (never saved to preferences).
    let mut state = ready();
    state.preferences = serde_json::from_str(r#"{"language": "en"}"#).unwrap();
    assert!(!state.hour_24_clock(), "before TV reply, English uses 12h");
    state.dirty = false;
    state.tv_clock_response(webos5_clock);
    assert!(state.dirty);
    assert!(
        state.hour_24_clock(),
        "an English UI on a British TV: 24 hours"
    );
    assert!(
        state.preferences.clock_hour_24.is_none(),
        "runtime TV value must not be written into preferences"
    );
    let saved = serde_json::to_value(&state.preferences).unwrap();
    assert!(
        saved.get("clock_hour_24").is_none() && saved.get("hour_24").is_none(),
        "serialized preferences omit runtime TV value"
    );

    // German UI with a 12-hour TV: TV value beats the language too.
    state.preferences.language = Language::De;
    state.tv_clock_response(tv_hour_24(&locales("en-US", "en-US")));
    assert!(!state.hour_24_clock(), "TV 12h beats German fallback");
    assert!(state.preferences.clock_hour_24.is_none());

    // A transient failure (None) preserves the last known TV value.
    state.dirty = false;
    state.tv_clock_response(None);
    assert!(!state.dirty);
    assert!(!state.hour_24_clock(), "last known TV 12h is preserved");

    // The header uses the TV value while the picker distinguishes Auto from an override.
    state.preferences.language = Language::En;
    state.tv_clock_response(Some(true));
    let home = scene(&state);
    let expected_24 = Language::En.clock(time::OffsetDateTime::UNIX_EPOCH, true, false);
    assert!(home.draw.iter().any(|draw| matches!(
        draw,
        crate::renderer::Draw::Text(text, ..) if text == &expected_24
    )));
    state.open(2);
    state.focus = Target::Setting(1);
    state.activate();
    assert_eq!(state.subpage, Some(crate::state::Subpage::Clock));
    assert!(scene(&state).draw.iter().any(|draw| matches!(
        draw,
        crate::renderer::Draw::Text(text, ..) if text == "Auto"
    )));
    state.activate();
    assert_eq!(state.subpage, Some(crate::state::Subpage::ClockFormat));
    assert_eq!(state.focus, Target::Choice(0));

    // Choosing 12-hour in Settings stores Some(false) in `clock_hour_24` and beats the TV value.
    state.navigate(Direction::Down);
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert_eq!(state.preferences.clock_hour_24, Some(false));
    assert!(!state.hour_24_clock(), "chosen 12h beats TV 24h");
    let saved = serde_json::to_value(&state.preferences).unwrap();
    assert_eq!(saved.get("clock_hour_24"), Some(&json!(false)));
    assert!(saved.get("hour_24").is_none());

    state.activate();
    assert_eq!(state.focus, Target::Choice(1));
    state.navigate(Direction::Up);
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert_eq!(state.preferences.clock_hour_24, None);
    assert!(state.hour_24_clock());

    // A saved choice beats any TV value without marking dirty.
    state.preferences.clock_hour_24 = Some(true);
    state.dirty = false;
    state.tv_clock_response(Some(false));
    assert!(state.hour_24_clock(), "chosen 24h beats TV 12h");
    assert!(!state.dirty);
}

#[test]
fn clock_refresh_only_waits_on_first_automatic_read() {
    use std::time::{Duration, Instant};
    let now = Instant::now();
    let mut refresh = crate::TvClockRefresh::default();
    assert!(refresh.request(true, false, now));
    assert!(refresh.pending(now));
    assert!(!refresh.request(true, false, now));
    assert!(refresh.request(true, true, now + Duration::from_secs(1)));
    assert!(
        !refresh.pending(now + Duration::from_secs(2)),
        "focus must not extend the deadline"
    );
    assert!(!refresh.request(false, true, now));
    assert!(
        refresh.request(true, false, now),
        "returning to Auto refreshes immediately"
    );
    assert!(!refresh.pending(now));
    let mut fast = crate::TvClockRefresh::default();
    assert!(fast.request(true, false, now));
    fast.completed();
    assert!(!fast.pending(now));
    assert!(fast.request(true, true, now));
    assert!(!fast.pending(now));
}

#[test]
fn header_hides_clock_text_only_while_startup_tv_clock_fallback_is_pending() {
    use crate::i18n::Language;
    use crate::renderer::Draw;

    let mut state = ready();
    state.preferences.language = Language::En;
    let label_12 = Language::En.clock(time::OffsetDateTime::UNIX_EPOCH, false, false);
    let label_24 = Language::En.clock(time::OffsetDateTime::UNIX_EPOCH, true, false);

    // Pending async fallback with no saved or TV value: keep pill control, omit clock text.
    state.set_tv_clock_pending(true);
    let hidden = scene(&state);
    assert!(
        hidden
            .controls
            .iter()
            .any(|c| c.target == Target::SettingsMenu)
    );
    assert!(!hidden.draw.iter().any(
        |draw| matches!(draw, Draw::Text(text, ..) if text == &label_12 || text == &label_24)
    ));

    // When the TV reply arrives, the clock draws directly in the TV's format (24h).
    state.set_tv_clock_pending(false);
    state.tv_clock_response(Some(true));
    let shown_tv = scene(&state);
    assert!(
        shown_tv
            .draw
            .iter()
            .any(|draw| matches!(draw, Draw::Text(text, ..) if text == &label_24))
    );

    // After timeout with no TV reply, the language fallback draws (12h).
    let mut timed_out = ready();
    timed_out.preferences.language = Language::En;
    timed_out.set_tv_clock_pending(true);
    timed_out.set_tv_clock_pending(false);
    let shown_fallback = scene(&timed_out);
    assert!(
        shown_fallback
            .draw
            .iter()
            .any(|draw| matches!(draw, Draw::Text(text, ..) if text == &label_12))
    );

    // An explicit choice always shows the clock even if pending was set.
    let mut chosen = ready();
    chosen.preferences.clock_hour_24 = Some(false);
    chosen.set_tv_clock_pending(true);
    assert!(!chosen.hide_header_clock());
    assert!(
        scene(&chosen)
            .draw
            .iter()
            .any(|draw| matches!(draw, Draw::Text(text, ..) if text == &label_12))
    );
}

#[test]
fn remote_first_frame_uses_the_settings_status_and_shortcut() {
    use crate::state::{REMOTE_SECTION, REMOTE_SHORTCUT_ROW};
    let mut s = ready();
    assert_eq!(s.button_mapper_due(), None);
    s.open(2);
    assert_eq!(s.button_mapper_due(), Some(Effect::ButtonMapper));
    let job = s.buttons.take(false).unwrap();
    assert_eq!(s.button_mapper_due(), None);
    s.button_reply(
        job,
        Ok(json!({"status":{"installed":true,"active":true},"shortcut":"red"})),
    );
    assert_eq!(s.focus, Target::Sidebar(0));
    s.pointer_focus(Target::Sidebar(REMOTE_SECTION));
    let frame = scene(&s);
    assert!(
        frame
            .controls
            .iter()
            .any(|c| c.target == Target::Setting(REMOTE_SHORTCUT_ROW))
    );
    assert!(
        frame
            .draw
            .iter()
            .any(|d| matches!(d, crate::renderer::Draw::Text(t, ..) if t == "Map button"))
    );
    assert!(!frame.draw.iter().any(|d| matches!(d, crate::renderer::Draw::Text(t, ..) if t == s.preferences.language.t("pleaseWait"))));
    assert_eq!(s.shortcut, "red");
    assert_eq!(s.button_mapper_due(), None);
    assert_eq!(s.shortcut_due(), None);
    s.navigate(Direction::Right);
    assert_eq!(s.focus, Target::Setting(REMOTE_SHORTCUT_ROW));
}

#[test]
fn remote_refresh_does_not_keep_an_obsolete_shortcut() {
    for (value, expected) in [
        (json!("conflict"), "conflict"),
        (json!(null), "unknown"),
        (json!("invalid"), "unknown"),
    ] {
        let mut s = ready();
        s.shortcut = "red".into();
        s.open(2);
        s.button_mapper_due().unwrap();
        let job = s.buttons.take(false).unwrap();
        s.button_reply(
            job,
            Ok(json!({"status":{"installed":true,"active":true},"shortcut":value})),
        );
        s.pointer_focus(Target::Sidebar(crate::state::REMOTE_SECTION));
        assert_eq!(s.shortcut, expected);
        assert_eq!(s.shortcut_due().is_some(), expected == "unknown");
    }
}

#[test]
fn remote_picker_opens_with_right_or_context_click_and_returns_to_row() {
    use crate::state::{REMOTE_SECTION, REMOTE_SHORTCUT_ROW, Subpage};
    let mut s = ready();
    enter_remote(&mut s);
    assert_eq!(s.section, REMOTE_SECTION);
    let job = s.buttons.take(false).unwrap();
    s.button_reply(job, Ok(json!({"status":{"installed":true,"active":true}})));
    for mouse in [false, true] {
        s.shortcut_response(Ok("blue".into()));
        let request = if mouse {
            s.context_click()
        } else {
            s.direction(Direction::Right, &controls(&s))
        };
        assert_eq!(request, vec![Effect::Shortcut("status".into())]);
        assert_eq!(s.subpage, Some(Subpage::RemoteShortcut));
        assert_eq!(s.focus, Target::Choice(4));
        s.back();
        assert_eq!(s.focus, Target::Setting(REMOTE_SHORTCUT_ROW));
    }
}

fn enter_remote(s: &mut State) {
    s.open(2);
    s.pointer_focus(Target::Sidebar(crate::state::REMOTE_SECTION));
    s.navigate(Direction::Right);
    assert_eq!(s.button_mapper_due(), Some(Effect::ButtonMapper));
}

#[test]
fn shortcut_picker_ignores_failed_saves_and_replies_from_a_previous_visit() {
    use crate::state::Subpage;
    let mut s = ready();
    enter_remote(&mut s);
    let job = s.buttons.take(false).unwrap();
    let status = json!({"installed":true,"active":true,"config":{}});
    s.button_reply(job, Ok(json!({"status":status})));
    s.navigate(Direction::Down);
    s.activate();
    for reply in [
        Err("offline".into()),
        Ok(json!({"status":status,"switcherConflict":true})),
        Ok(json!({"status":status,"stale":true})),
    ] {
        assert_eq!(s.activate(), vec![Effect::ButtonMapper]);
        let job = s.buttons.take(false).unwrap();
        s.button_reply(job, reply);
        assert_eq!(s.subpage, Some(Subpage::SwitcherShortcut));
        assert_eq!(s.focus, Target::Choice(0));
    }
    assert_eq!(s.activate(), vec![Effect::ButtonMapper]);
    let job = s.buttons.take(false).unwrap();
    s.back();
    s.activate();
    s.button_reply(job, Ok(json!({"status":status})));
    assert_eq!(s.subpage, Some(Subpage::SwitcherShortcut));
}

fn select_mapper_action(s: &mut State) {
    for row in crate::state::REMOTE_SHORTCUT_ROW..=crate::state::ADVANCED_ROW {
        if s.focus == Target::Setting(row) {
            s.navigate(Direction::Down);
        }
    }
    assert_eq!(s.focus, Target::Choice(1));
}

#[test]
fn rule_labels_distinguish_duplicate_apps_only() {
    use magic_mapper_runtime::editor::{Op, Row};
    let mut s = ready();
    let label = |s: &State, title: &str, op| {
        crate::button_mapper::row_title(
            s.preferences.language,
            &s.inventory,
            &Row {
                title: title.into(),
                detail: String::new(),
                op,
            },
        )
    };
    assert_eq!(label(&s, "netflix", Op::EditRule(0)), "Netflix");
    let mut second = s
        .inventory
        .apps
        .iter()
        .find(|a| a.id == "netflix")
        .unwrap()
        .clone();
    second.id = "netflix.second".into();
    s.inventory.apps.push(second);
    assert_eq!(
        label(&s, "netflix", Op::EditRule(0)),
        "1 · Netflix (netflix)"
    );
    assert_eq!(
        label(&s, "Netflix", Op::AddRule("netflix.second".into())),
        "2 · Netflix (netflix.second)"
    );
    s.inventory.apps.reverse();
    for app in &mut s.inventory.apps {
        if app.title == "Netflix" {
            app.title = "Long name ".repeat(20);
        }
    }
    assert!(label(&s, "netflix", Op::EditRule(0)).starts_with("1 · "));
    assert!(label(&s, "netflix.second", Op::EditRule(1)).starts_with("2 · "));
}

#[test]
fn mapper_only_offers_piccap_when_available() {
    use magic_mapper_runtime::editor::{Model, Op, Request};
    for installed in [false, true] {
        let mut model = Model::launcher();
        model.complete(
            Request::Status,
            Ok(json!({"piccap":installed,"status":{"installed":true,"active":true,"config":{}}})),
        );
        model.activate();
        let request = model.next.take().unwrap();
        model.complete(request, Ok(json!({"button":"blue","code":401})));
        let automation = model
            .rows()
            .iter()
            .position(|r| matches!(&r.op,Op::Category(id) if id=="automation"))
            .unwrap();
        model.select(automation);
        model.activate();
        crate::button_mapper::adapt_panel(&mut model, &mut None, None);
        assert_eq!(
            model.rows().iter().any(|r| r.title.contains("PicCap")),
            installed
        );
        assert!(
            model
                .rows()
                .iter()
                .any(|r| matches!(r.op, Op::HomeAssistant))
        );
    }
}

#[test]
fn button_mapper_settings_stay_last_when_saved_keys_scroll() {
    use magic_mapper_runtime::editor::HOME_ROWS;
    let mut s = ready();
    enter_remote(&mut s);
    let job = s.buttons.take(false).unwrap();
    let config: serde_json::Value = (0..10)
        .map(|i| (i.to_string(), json!("disabled")))
        .collect();
    s.button_reply(
        job,
        Ok(json!({"status":{"installed":true,"active":true,"config":config}})),
    );
    select_mapper_action(&mut s);
    for index in 2..12 {
        s.navigate(Direction::Down);
        assert_eq!(s.focus, Target::Choice(index));
    }
    let visible = |state: &State| {
        controls(state)
            .into_iter()
            .filter_map(|control| match control.target {
                Target::Choice(i) => Some(i),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let last_page: Vec<_> = [1]
        .into_iter()
        .chain(12 - HOME_ROWS..12)
        .chain([0])
        .collect();
    assert_eq!(visible(&s), last_page);
    let page = scene(&s);
    let y = |index| page.require_control(&Target::Choice(index)).rect.y;
    let pitch = y(11) - y(10);
    assert!(y(0) + page.require_control(&Target::Choice(0)).rect.h <= 1080.);
    assert!((y(last_page[1]) - y(1) - pitch).abs() < 0.01);
    assert!(y(0) - y(11) > pitch);
    for _ in 0..2 {
        s.navigate(Direction::Down);
        assert_eq!(s.focus, Target::Choice(0));
        assert_eq!(visible(&s), last_page);
    }
    s.navigate(Direction::Up);
    assert_eq!(s.focus, Target::Choice(11));
}

#[test]
fn button_mapper_right_opens_and_left_returns_to_the_same_row() {
    use magic_mapper_runtime::editor::Request;
    let mut s = ready();
    enter_remote(&mut s);
    let job = s.buttons.take(false).unwrap();
    s.button_reply(
        job,
        Ok(json!({"status":{"installed":true,"active":true,"config":{"red":"disabled"}}})),
    );
    select_mapper_action(&mut s);
    let step = |s: &mut State, d| s.direction(d, &controls(s));
    step(&mut s, Direction::Down);
    assert_eq!(s.focus, Target::Choice(2));
    step(&mut s, Direction::Right);
    assert_eq!(s.buttons.model.as_ref().unwrap().panels.len(), 1);
    step(&mut s, Direction::Right);
    assert_eq!(s.buttons.model.as_ref().unwrap().panels.len(), 2);
    step(&mut s, Direction::Left);
    assert_eq!(s.buttons.model.as_ref().unwrap().panels.len(), 1);
    step(&mut s, Direction::Left);
    assert_eq!(s.focus, Target::Choice(2));
    step(&mut s, Direction::Up);
    assert_eq!(step(&mut s, Direction::Right), vec![Effect::ButtonMapper]);
    let job = s.buttons.take(false).unwrap();
    assert!(matches!(job.request, Request::Discover { target: false }));
    s.button_reply(job, Err("cancelled".into()));
    step(&mut s, Direction::Left);
    assert_eq!(s.subpage, None);
    assert_eq!(s.focus, Target::Sidebar(crate::state::REMOTE_SECTION));
}

#[test]
fn button_mapper_arrows_edit_fields_without_triggering_commands() {
    use crate::button_mapper::{chevron, navigate};
    use magic_mapper_runtime::editor::{Model, Op, Request};
    let mut m = Model::launcher();
    m.complete(
        Request::Status,
        Ok(json!({"status":{"installed":true,"active":true,"config":{}}})),
    );
    navigate(&mut m, Direction::Right);
    let req = m.next.take().unwrap();
    m.complete(
        req,
        Ok(json!({"button":"red","code":398,"source":"bluetooth"})),
    );
    crate::button_mapper::adapt_panel(&mut m, &mut None, Some("red"));
    navigate(&mut m, Direction::Right);
    crate::button_mapper::adapt_panel(&mut m, &mut None, None);
    assert_eq!(m.rows()[0].title, "Open an app");
    assert_eq!(m.rows()[1].title, "Copy another button");
    assert_eq!(m.rows()[2].title, "Disable button");
    assert_eq!(m.rows()[6].title, "Advanced");
    m.select(6);
    navigate(&mut m, Direction::Right);
    crate::button_mapper::adapt_panel(&mut m, &mut None, None);
    assert!(
        m.rows()
            .iter()
            .any(|r| matches!(r.op, Op::ListButtons(true)))
    );
    assert!(
        m.rows()
            .iter()
            .any(|r| matches!(&r.op, Op::Choose(id) if id=="play_media"))
    );
    navigate(&mut m, Direction::Left);
    assert_eq!(m.selection(), 6);
    m.select(2);
    navigate(&mut m, Direction::Right);
    assert!(m.next.is_none());
    m.select(
        m.rows()
            .iter()
            .position(|row| matches!(&row.op, Op::Choose(id) if id == "press_button"))
            .unwrap(),
    );
    navigate(&mut m, Direction::Right);
    assert!(m.next.is_none() && m.discovery.is_none());
    m.activate();
    let target = m.next.take().unwrap();
    assert!(matches!(target, Request::Discover { target: true }));
    m.complete(target, Err("timeout".into()));
    crate::button_mapper::adapt_panel(&mut m, &mut None, None);
    assert_eq!(m.panels.last().unwrap().title, "No button detected");
    assert_eq!(m.rows()[1].title, "Copy a button by name");
    assert_eq!(
        crate::button_mapper::label(crate::i18n::Language::Pt, &m.rows()[1].title),
        "Copiar um botão pelo nome"
    );
    m.activate();
    let retry = m.next.take().unwrap();
    assert!(matches!(retry, Request::Discover { target: true }));
    m.complete(retry, Err("cancelled".into()));
    m.select(
        m.rows()
            .iter()
            .position(|r| matches!(&r.op, Op::Category(id) if id=="automation"))
            .unwrap(),
    );
    navigate(&mut m, Direction::Right);
    m.select(
        m.rows()
            .iter()
            .position(|row| matches!(row.op, Op::HomeAssistant))
            .unwrap(),
    );
    navigate(&mut m, Direction::Right);
    assert!(chevron(&m, &m.rows()[0]));
    navigate(&mut m, Direction::Right);
    navigate(&mut m, Direction::Right);
    assert_eq!(m.keyboard.as_ref().unwrap().focus, 1);
    navigate(&mut m, Direction::Left);
    assert_eq!(m.keyboard.as_ref().unwrap().focus, 0);
    m.back();
    let method = m
        .rows()
        .iter()
        .position(|row| matches!(row.op,Op::Field(f) if f["name"]=="method"))
        .unwrap();
    m.select(method);
    let before = m.rows()[method].detail.clone();
    navigate(&mut m, Direction::Right);
    assert_ne!(before, m.rows()[method].detail);
    navigate(&mut m, Direction::Left);
    assert_eq!(before, m.rows()[method].detail);
}

#[test]
fn hebrew_mirrors_layout_icons_and_remote_but_keeps_the_keyboard_left_to_right() {
    use crate::{i18n::Language, renderer::Draw};
    let sidebar = |state: &State| {
        controls(state)
            .into_iter()
            .find(|control| control.target == Target::Sidebar(0))
            .unwrap()
            .rect
    };
    let mut english = ready();
    english.open(2);
    let mut hebrew = ready();
    hebrew.preferences.language = Language::He;
    hebrew.open(2);
    assert!(hebrew.layout_rtl() && !english.layout_rtl());
    let (ltr, rtl) = (sidebar(&english), sidebar(&hebrew));
    assert_eq!(rtl.x, 1920. - ltr.x - ltr.w);
    assert!(ltr.x + ltr.w < 960. && rtl.x > 960.);

    // Start-aligned settings text becomes right-aligned, and chevrons point left.
    let rendered = scene(&hebrew);
    let title = Language::He.t("clock");
    assert!(rendered.draw.iter().any(|draw| matches!(draw,
        Draw::Text(value, _, style, _, false) if value == title && style.align_right)));
    assert!(rendered.draw.iter().any(|draw| matches!(draw,
        Draw::TintedImage(path, ..) if path.ends_with("ui-icons/chevron-left.lvec"))));
    assert!(!rendered.draw.iter().any(|draw| matches!(draw,
        Draw::TintedImage(path, ..) if path.ends_with("ui-icons/right.lvec"))));

    // The content sits left of the sidebar, so Left moves into it and Right back out.
    hebrew.focus = Target::Sidebar(0);
    hebrew.direction(Direction::Right, &controls(&hebrew));
    assert_eq!(hebrew.focus, Target::Sidebar(0));
    hebrew.direction(Direction::Left, &controls(&hebrew));
    assert!(matches!(hebrew.focus, Target::Setting(_)));
    hebrew.direction(Direction::Right, &controls(&hebrew));
    assert_eq!(hebrew.focus, Target::Sidebar(0));

    // The Latin on-screen keyboard keeps its layout and remote directions.
    for state in [&mut english, &mut hebrew] {
        state.overlay = Some(Overlay::Keyboard);
        state.focus = Target::Key(0);
    }
    let keys = |state: &State| -> Vec<_> {
        controls(state)
            .into_iter()
            .filter(|control| matches!(control.target, Target::Key(_)))
            .map(|control| (control.target, control.rect.x, control.rect.y))
            .collect()
    };
    assert!(!keys(&english).is_empty());
    assert_eq!(keys(&english), keys(&hebrew));
    english.direction(Direction::Right, &controls(&english));
    hebrew.direction(Direction::Right, &controls(&hebrew));
    assert_eq!(english.focus, hebrew.focus);
    // The page behind the keyboard stays mirrored.
    assert!(hebrew.layout_rtl());
    let behind = scene(&hebrew);
    assert!(behind.draw.iter().any(|draw| matches!(draw,
        Draw::TintedImage(path, ..) if path.ends_with("ui-icons/chevron-left.lvec"))));
}

#[test]
fn hebrew_weather_widget_keeps_its_icon_beside_the_text() {
    use crate::{i18n::Language, renderer::Draw};
    for language in [Language::En, Language::He] {
        let mut state = ready();
        state.preferences.language = language;
        let rendered = scene(&state);
        let icon = rendered
            .draw
            .iter()
            .find_map(|draw| match draw {
                Draw::TintedImage(path, rect, ..) | Draw::Image(path, rect, ..)
                    if path.contains("weather") =>
                {
                    Some(*rect)
                }
                _ => None,
            })
            .unwrap();
        let label = language.t("setWeatherLocation");
        let text = rendered.draw.iter().find_map(|draw| match draw {
            Draw::Text(value, rect, style, ..) if value == label => Some((*rect, *style)),
            _ => None,
        });
        if language.is_rtl() {
            assert!(icon.x > 960., "Hebrew weather icon sits on the right");
            if let Some((rect, style)) = text {
                assert!(style.align_right && rect.x + rect.w <= icon.x + icon.w + 1.);
            }
        } else {
            assert!(icon.x < 960.);
        }
    }
}
