use super::*;

fn facts(f: impl FnOnce(&mut Facts)) -> Option<Pick> {
    let mut facts = Facts::default();
    f(&mut facts);
    pick(facts)
}

#[test]
fn a_page_with_nothing_wrong_shows_its_content() {
    assert_eq!(pick(Facts::default()), None);
}

#[test]
fn loading_beats_everything_else() {
    let all = Facts { loading: true, unreachable: true, error: true, node: Node::Missing, empty: true };
    assert_eq!(pick(all), Some(Pick::Loading));
}

#[test]
fn the_order_is_loading_unreachable_error_node_empty() {
    let mut f = Facts { unreachable: true, error: true, node: Node::Missing, empty: true, ..Facts::default() };
    assert_eq!(pick(f), Some(Pick::Unreachable));
    f.unreachable = false;
    assert_eq!(pick(f), Some(Pick::Error));
    f.error = false;
    assert_eq!(pick(f), Some(Pick::NoNode));
    f.node = Node::TooOld;
    assert_eq!(pick(f), Some(Pick::OldNode));
    f.node = Node::Ready;
    assert_eq!(pick(f), Some(Pick::Empty));
}

#[test]
fn each_alone_picks_itself() {
    assert_eq!(facts(|f| f.empty = true), Some(Pick::Empty));
    assert_eq!(facts(|f| f.node = Node::TooOld), Some(Pick::OldNode));
}

#[test]
fn an_error_strip_has_no_coloured_edge_but_the_other_banners_do() {
    assert!(!Kind::Error.has_edge());
    for kind in [Kind::NoNode, Kind::Empty, Kind::Unreachable, Kind::OldNode, Kind::Info] {
        assert!(kind.has_edge());
    }
}

#[test]
fn a_greyed_action_has_no_message() {
    let action = Action::<u8>::primary("Retry", None).hint("Waiting for the first data.");
    assert!(action.press.is_none());
    assert_eq!(action.hint.as_deref(), Some("Waiting for the first data."));
}
