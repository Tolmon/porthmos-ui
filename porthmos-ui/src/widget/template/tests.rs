use super::{PANEL_MIN_WIDTH, columns_for};

#[test]
fn a_narrow_window_has_one_column_and_never_zero() {
    assert_eq!(columns_for(0.0), 1);
    assert_eq!(columns_for(PANEL_MIN_WIDTH - 1.0), 1);
}

#[test]
fn a_column_is_added_for_each_full_panel_width() {
    assert_eq!(columns_for(PANEL_MIN_WIDTH), 1);
    assert_eq!(columns_for(PANEL_MIN_WIDTH * 2.0), 2);
    assert_eq!(columns_for(1100.0), 3);
}
