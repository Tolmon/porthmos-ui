use iced::widget::svg::Handle;

use super::Kind;

// Line icons, 16 px grid, 1.2 stroke. The stroke colour here is a placeholder: the view tints the whole mark.
macro_rules! line_icon {
    ($shapes:literal) => {
        concat!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="#fff" stroke-width="1.2">"##,
            $shapes,
            "</svg>"
        )
        .as_bytes()
    };
}

const CROSS_IN_CIRCLE: &[u8] = line_icon!(r#"<circle cx="8" cy="8" r="6.5"/><path d="M5.5 5.5l5 5M10.5 5.5l-5 5"/>"#);
const TRIANGLE: &[u8] = line_icon!(r#"<path d="M8 2l6.5 11.5h-13z"/><path d="M8 6.5v3.2M8 11.4v.1"/>"#);
const CLOUD_PLUS: &[u8] = line_icon!(
    r#"<path d="M4.5 13a3 3 0 0 1-.3-5.98A4 4 0 0 1 12 6.6 3.2 3.2 0 0 1 11.5 13z"/><path d="M8 8v3.6M6.2 9.8h3.6"/>"#
);
const INBOX: &[u8] = line_icon!(r#"<path d="M2.5 9.5v4h11v-4l-2-6h-7zM2.5 9.5h3.5l.5 1.5h3l.5-1.5h3.5"/>"#);
const INFO: &[u8] = line_icon!(r#"<circle cx="8" cy="8" r="6.5"/><path d="M8 7.2v4.3M8 4.8v.1"/>"#);

pub fn handle(kind: Kind) -> Handle {
    let bytes = match kind {
        Kind::Error => CROSS_IN_CIRCLE,
        Kind::Unreachable | Kind::OldNode => TRIANGLE,
        Kind::NoNode => CLOUD_PLUS,
        Kind::Empty => INBOX,
        Kind::Info => INFO,
    };
    Handle::from_memory(bytes)
}
