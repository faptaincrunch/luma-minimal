use super::*;
use crate::{sdl_events, state::Subpage};
use sdl2::{event::Event, keyboard::Keycode, mouse::MouseWheelDirection, sys};

#[test]
fn wheel_input_preserves_fractional_motion_without_counting_integer_ticks_twice() {
    let normal = MouseWheelDirection::Normal;
    assert_eq!(
        sdl_events::wheel_delta(0, 0, 0.1, -0.25, normal),
        (0.1, -0.25)
    );
    assert_eq!(
        sdl_events::wheel_delta(1, -1, 0.1, -0.25, normal),
        (0.1, -0.25)
    );
    assert_eq!(sdl_events::wheel_delta(2, -3, 0., 0., normal), (2., -3.));
    assert_eq!(
        sdl_events::wheel_delta(2, -3, f32::NAN, f32::INFINITY, normal),
        (2., -3.)
    );
    assert_eq!(
        sdl_events::wheel_delta(1, -1, 0.1, -0.25, MouseWheelDirection::Flipped),
        (-0.1, 0.25)
    );
}

#[test]
fn fractional_wheel_input_scrolls_settings_without_changing_values_or_snapping_back() {
    let mut state = ready();
    state.open(2);
    state.subpage = Some(Subpage::Language);
    state.focus = Target::Choice(0);
    let preferences = serde_json::to_value(&state.preferences).unwrap();
    state.wheel_scroll(&controls(&state), Some((1000., 600.)), 0., -0.1);
    assert!((state.scroll - 9.).abs() < 0.001);
    let assets = view::Assets {
        root: PathBuf::new(),
        version: "test".into(),
        metrics: BTreeMap::new(),
        artwork: crate::app_artwork::Service::new(false),
    };
    crate::compose(&mut state, &assets, time::OffsetDateTime::UNIX_EPOCH);
    assert!((state.scroll - 9.).abs() < 0.001);
    assert_eq!(
        serde_json::to_value(&state.preferences).unwrap(),
        preferences
    );
    state.wheel_scroll(&controls(&state), None, 0., 0.1);
    assert_eq!(state.scroll, 0.);
    state.pointer = false;
    state.dirty = false;
    for (x, y) in [(0., 0.), (f32::NAN, 1.), (0., f32::INFINITY)] {
        assert!(!state.wheel_scroll(&controls(&state), None, x, y));
        assert_eq!(state.scroll, 0.);
        assert!(!state.pointer && !state.dirty);
    }
}

fn key_event(scancode: u32, keycode: i32, down: bool, webos: bool) -> Event {
    // Write the scancode's ABI integer without constructing a native extension enum.
    let mut raw: sys::SDL_Event = unsafe { std::mem::zeroed() };
    raw.key.type_ = if down {
        sys::SDL_EventType::SDL_KEYDOWN
    } else {
        sys::SDL_EventType::SDL_KEYUP
    } as u32;
    raw.key.keysym.sym = keycode;
    unsafe {
        std::ptr::addr_of_mut!(raw.key.keysym.scancode)
            .cast::<u32>()
            .write(scancode);
    }
    sdl_events::decode(raw, webos)
}

#[test]
fn remote_navigation_recovers_missing_symbols_and_preserves_existing_keymaps() {
    for (scancode, expected) in [
        (40, Keycode::Return),
        (79, Keycode::Right),
        (80, Keycode::Left),
        (81, Keycode::Down),
        (82, Keycode::Up),
        (88, Keycode::KpEnter),
    ] {
        for down in [false, true] {
            let event_key = |event| match event {
                Event::KeyDown { keycode, .. } | Event::KeyUp { keycode, .. } => keycode,
                _ => panic!("Not a keyboard event"),
            };
            assert_eq!(
                event_key(key_event(scancode, 0, down, true)),
                Some(expected)
            );
            assert_eq!(
                event_key(key_event(scancode, i32::from(Keycode::A), down, true)),
                Some(Keycode::A)
            );
            assert_eq!(event_key(key_event(scancode, 0, down, false)), None);
        }
    }
    let mut state = ready();
    state.open(2);
    state.subpage = Some(Subpage::Language);
    state.focus = Target::Choice(0);
    for _ in 1..crate::i18n::Language::ALL.len() {
        assert!(matches!(
            key_event(81, 0, true, true),
            Event::KeyDown {
                keycode: Some(Keycode::Down),
                ..
            }
        ));
        state.navigate(Direction::Down);
    }
    assert_eq!(
        state.focus,
        Target::Choice(crate::i18n::Language::ALL.len() - 1)
    );
    assert!(state.scroll > 0.);
    let focused = controls(&state)
        .into_iter()
        .find(|c| c.target == state.focus)
        .unwrap();
    assert!(focused.rect.y + focused.rect.h <= 1080.);
}
