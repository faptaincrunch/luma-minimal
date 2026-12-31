use super::*;
use crate::model::AppSorting;

fn fixture() -> State {
    let mut state = ready();
    state.inventory.apps = vec![
        App::new("z", "Zulu"),
        App::new("b", "beta"),
        App::new("a2", "Alpha"),
        App::new("a1", "alpha"),
        App::new("f2", "Favorite two"),
        App::new("f1", "Favorite one"),
        App::new("c", "Charlie"),
        App::new("d", "Delta"),
    ];
    state.preferences.favorites = Some(vec!["f2".into(), "f1".into()]);
    state.preferences.app_launch_counts = BTreeMap::from([
        ("z".into(), 8),
        ("b".into(), 4),
        ("a2".into(), 4),
        ("a1".into(), 4),
        ("f1".into(), 100),
    ]);
    manage_apps(&mut state);
    state
}

fn ids(apps: Vec<&App>) -> Vec<&str> {
    apps.into_iter().map(|app| app.id.as_str()).collect()
}

#[test]
fn app_sorting_defaults_to_alphabetical_and_round_trips_counts() {
    let old: Preferences = serde_json::from_str("{}").unwrap();
    assert_eq!(old.app_sorting, AppSorting::Alphabetical);
    assert!(old.app_launch_counts.is_empty());
    let mut state = fixture();
    assert_eq!(
        ids(state.apps()),
        ["f2", "f1", "a1", "a2", "b", "c", "d", "z"]
    );
    state.preferences.app_sorting = AppSorting::Usage;
    let loaded: Preferences =
        serde_json::from_slice(&serde_json::to_vec(&state.preferences).unwrap()).unwrap();
    assert_eq!(loaded.app_sorting, AppSorting::Usage);
    assert_eq!(
        loaded.app_launch_counts,
        state.preferences.app_launch_counts
    );
}

#[test]
fn launch_counts_work_in_both_modes_and_saturate_without_counting_non_apps() {
    let mut state = fixture();
    assert_eq!(state.record_app_launch("z"), [Effect::Save]);
    assert_eq!(state.preferences.app_launch_counts["z"], 9);
    state.preferences.app_sorting = AppSorting::Usage;
    state
        .preferences
        .app_launch_counts
        .insert("z".into(), u64::MAX);
    assert_eq!(state.record_app_launch("z"), [Effect::Save]);
    assert_eq!(state.preferences.app_launch_counts["z"], u64::MAX);
    for id in ["unknown", "com.webos.app.hdmi1", "com.palm.app.settings"] {
        assert!(state.record_app_launch(id).is_empty());
        assert!(!state.preferences.app_launch_counts.contains_key(id));
    }
}

#[test]
fn the_drawer_keeps_its_order_until_something_it_sorts_by_changes() {
    let mut state = fixture();
    state.open(1);
    let sorted = |state: &State| -> Vec<String> {
        let mut apps: Vec<_> = state
            .inventory
            .apps
            .iter()
            .filter(|app| !state.preferences.hidden.contains(&app.id))
            .collect();
        apps.sort_by_cached_key(|app| state.preferences.app_sort_key(app));
        apps.into_iter().map(|app| app.id.clone()).collect()
    };
    let check = |state: &State| {
        assert_eq!(ids(state.drawer_apps()), sorted(state));
        assert_eq!(ids(state.drawer_apps()), sorted(state));
        assert_eq!(state.has_drawer_apps(), !state.drawer_apps().is_empty());
    };
    check(&state);
    state.preferences.app_sorting = AppSorting::Usage;
    check(&state);
    state.record_app_launch("d");
    state.preferences.app_launch_counts.insert("d".into(), 500);
    check(&state);
    assert_eq!(state.drawer_apps()[0].id, "d");
    state.preferences.hidden.push("d".into());
    check(&state);
    state.inventory.apps[0].title = "Aardvark".into();
    state.preferences.app_sorting = AppSorting::Alphabetical;
    check(&state);
    assert_eq!(state.drawer_apps()[0].id, "z");
    state.inventory.apps.swap(1, 4);
    check(&state);
    state.inventory.apps.remove(2);
    check(&state);
    state.inventory.apps.clear();
    check(&state);
}
