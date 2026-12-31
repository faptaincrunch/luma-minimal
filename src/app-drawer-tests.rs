use super::*;

#[test]
fn general_lists_its_rows_in_order() {
    let mut state = ready();
    state.open(2);
    let settings: Vec<_> = controls(&state)
        .into_iter()
        .filter_map(|control| match control.target {
            Target::Setting(index) => Some((index, control.rect.y)),
            _ => None,
        })
        .collect();
    assert_eq!(
        settings.iter().map(|(index, _)| *index).collect::<Vec<_>>(),
        [1, 4, 11, crate::state::APP_SWITCHER_SETTING, 2]
    );
    assert!((settings[3].1 - settings[2].1 - 84.).abs() < 0.001);
    state.focus = Target::Setting(11);
    state.navigate(Direction::Down);
    assert_eq!(
        state.focus,
        Target::Setting(crate::state::APP_SWITCHER_SETTING)
    );
    state.navigate(Direction::Up);
    assert_eq!(state.focus, Target::Setting(11));
}
