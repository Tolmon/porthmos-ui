use iced::widget::{column, container, row, scrollable, space, svg, text};
use iced::{Background, Color, Element, Length};
use porthmos_ui::button::{Kind, Size, button};
use porthmos_ui::card::{card, heading};
use porthmos_ui::elevation::{Level, floating};
use porthmos_ui::form_row::form_row;
use porthmos_ui::page_header::page_header;
use porthmos_ui::status::status_mark;
use porthmos_ui::table::{column_header, table_row};
use porthmos_ui::{MONO, Palette, SANS, SANS_SEMIBOLD, radius, spacing};

const KINDS: [Kind; 5] = [Kind::Primary, Kind::Subtle, Kind::Ghost, Kind::Danger, Kind::Chosen];
const ICON: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#8a8c94" stroke-width="2"><path d="M12 5v14M5 12h14"/></svg>"##;
const LABEL_WIDTH: f32 = 90.0;
const SWATCH: f32 = 56.0;

fn hex(rgb: u32) -> Color {
    Color::from_rgb8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// The dark scheme; the gallery stays independent of the app's own theme crate.
fn palette() -> Palette {
    Palette {
        window: hex(0x16171a),
        bg: hex(0x111214),
        fg_bright: hex(0xf5f5f7),
        fg_focus: hex(0xffffff),
        fg: hex(0xe3e4e8),
        fg_muted: hex(0xa5a7af),
        fg_dim: hex(0x92949c),
        line: hex(0x25262b),
        line_strong: hex(0x36373d),
        row_focus: hex(0x1d2c45),
        row_focus_inactive: hex(0x26282d),
        surface: hex(0x1d1e22),
        accent: hex(0x4a93ff),
        ok: hex(0x3fb67a),
        ok_dim: hex(0x3aa56f),
        err: hex(0xf0675f),
        idle: hex(0x4c4c54),
        paused: hex(0x9a9aa3),
        inactive_file: hex(0xa4a4ac),
        inactive_dir: hex(0xbcbcc4),
        warn: hex(0xe0a33a),
        raised: hex(0x26272c),
        elevated: hex(0x28292e),
        terminal: hex(0x0c0d0e),
        syntax_keyword: hex(0xc4a3dd),
        syntax_string: hex(0xa5c58a),
        syntax_number: hex(0xd9a07c),
        syntax_type: hex(0x7fc4c4),
        syntax_function: hex(0x8fb4e8),
        server: [hex(0xe88ac4), hex(0xf29b54), hex(0xe6cc5c), hex(0x63c986), hex(0x66a8f2), hex(0xb88cf0)],
        light: false,
    }
}

#[derive(Debug, Clone)]
enum Message {
    Pressed,
}

fn caption<'a>(content: &'a str, palette: &Palette) -> Element<'a, Message> {
    text(content).size(12).font(SANS_SEMIBOLD).color(palette.fg_muted).into()
}

fn swatches<'a>(palette: &Palette) -> Element<'a, Message> {
    let roles = [
        ("window", palette.window),
        ("bg", palette.bg),
        ("surface", palette.surface),
        ("raised", palette.raised),
        ("elevated", palette.elevated),
        ("terminal", palette.terminal),
        ("selected", palette.row_focus),
        ("accent", palette.accent),
        ("ok", palette.ok),
        ("warn", palette.warn),
        ("err", palette.err),
    ];
    let line = palette.line_strong;
    row(roles.map(|(name, fill)| {
        let block = container(space()).width(Length::Fixed(SWATCH)).height(Length::Fixed(SWATCH)).style(move |_| {
            container::Style {
                background: Some(Background::Color(fill)),
                border: iced::Border { color: line, width: 1.0, radius: radius::CONTROL.into() },
                ..container::Style::default()
            }
        });
        column![block, text(name).size(12).color(palette.fg_muted)].spacing(spacing::XS).into()
    }))
    .spacing(spacing::SM)
    .into()
}

fn buttons<'a>(palette: &Palette) -> Element<'a, Message> {
    let icon = svg::Handle::from_memory(ICON);
    let mut rows = column![].spacing(spacing::SM);
    for kind in KINDS {
        let mut line = row![
            container(text(format!("{kind:?}")).size(12).color(palette.fg_muted)).width(Length::Fixed(LABEL_WIDTH))
        ]
        .spacing(spacing::SM)
        .align_y(iced::Alignment::Center);
        for size in [Size::Large, Size::Medium, Size::Small] {
            let enabled = button("Save changes").kind(kind).size(size).on_press_maybe(Some(Message::Pressed));
            line = line.push(enabled.view(palette));
        }
        line = line.push(
            button("New folder").kind(kind).icon(icon.clone()).on_press_maybe(Some(Message::Pressed)).view(palette),
        );
        line = line
            .push(button("").kind(kind).icon_only(icon.clone()).on_press_maybe(Some(Message::Pressed)).view(palette));
        line = line.push(button("Disabled").kind(kind).view(palette));
        rows = rows.push(line);
    }
    rows.into()
}

fn sample<'a>(size: f32, palette: &Palette) -> Element<'a, Message> {
    let line = |content: &'static str, color: Color| text(content).size(size).font(SANS).color(color);
    column![
        text(format!("{size} px")).size(size).font(SANS_SEMIBOLD).color(palette.fg_bright),
        line("deploy-production_backup.tar.gz    82.4 MB    Dec 8, 21:00", palette.fg),
        line("Αναφορά αρχείων και ρυθμίσεις συνδέσεων", palette.fg),
        line("Help text under a setting, in the muted grey.", palette.fg_muted),
        line("Placeholder and disabled text.", palette.fg_dim),
        text("/home/tester/docs  SHA256:L5zOPw7NjKv5VRS1").size(size - 1.0).font(MONO).color(palette.fg),
    ]
    .spacing(spacing::XS)
    .into()
}

fn marks<'a>(palette: &Palette) -> Element<'a, Message> {
    let mark = |color, filled, name: &'a str| {
        row![status_mark(color, filled), text(name).size(13).color(palette.fg)].spacing(spacing::SM)
    };
    let menu = floating(Level::Elevated, radius::FLOATING, palette);
    let panel = container(
        column![
            text("Open").size(13).color(palette.fg),
            text("Rename\u{2026}").size(13).color(palette.fg),
            text("Delete\u{2026}").size(13).color(palette.err),
        ]
        .spacing(spacing::SM),
    )
    .padding(spacing::MD)
    .width(Length::Fixed(180.0))
    .style(move |_| menu);
    row![
        mark(palette.ok, true, "Connected"),
        mark(palette.fg_dim, false, "Not connected"),
        mark(palette.err, true, "Lost"),
        panel
    ]
    .spacing(spacing::XL)
    .into()
}

fn header<'a>(palette: &Palette) -> Element<'a, Message> {
    let action = |title, kind| button(title).kind(kind).on_press_maybe(Some(Message::Pressed)).view(palette);
    let controls = vec![action("Refresh", Kind::Subtle), action("New tunnel\u{2026}", Kind::Primary)];
    page_header("Tunnels".to_string(), Some("1 of 3 running".to_string()), controls, palette)
}

fn view(_: &()) -> Element<'_, Message> {
    let palette = palette();
    let page = column![
        caption("Page header", &palette),
        header(&palette),
        caption("Card", &palette),
        card(
            heading("Sign in".to_string(), &palette),
            Some(text("Fields of one subject sit together.").size(13).color(palette.fg_muted).into()),
            &palette,
        ),
        caption("Form row", &palette),
        form_row(
            "Row density".to_string(),
            Some("Label and help on the left, the control on the right.".to_string()),
            text("control").size(13).color(palette.fg_muted).into(),
            false,
            &palette,
        ),
        caption("Table", &palette),
        column_header(text("Name").size(13).color(palette.fg_dim), &palette),
        table_row(text("postgres").size(13).color(palette.fg), false, &palette),
        table_row(text("selected row").size(13).color(palette.fg_focus), true, &palette),
        caption("Colour roles", &palette),
        swatches(&palette),
        caption("Buttons: large, medium, small, with icon, icon only, disabled", &palette),
        buttons(&palette),
        caption("Body text size", &palette),
        row![sample(13.0, &palette), sample(14.0, &palette)].spacing(spacing::XL),
        caption("Status marks and a floating menu", &palette),
        marks(&palette),
    ]
    .spacing(spacing::LG)
    .padding(spacing::XL);
    let ground = palette.bg;
    container(scrollable(page))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style { background: Some(Background::Color(ground)), ..container::Style::default() })
        .into()
}

fn update(_: &mut (), _: Message) {}

fn main() -> iced::Result {
    let mut application = iced::application(|| (), update, view).title("Porthmos gallery").default_font(SANS);
    for font in porthmos_ui::fonts() {
        application = application.font(font);
    }
    application.window_size((1180.0, 820.0)).run()
}
