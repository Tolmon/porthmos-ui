use std::time::{Duration, Instant};

use iced::widget::{column, container, responsive, row, scrollable, space, svg, text};
use iced::{Background, Color, Element, Length};
use porthmos_ui::button::{Kind, Size, button};
use porthmos_ui::card::{card, heading};
use porthmos_ui::elevation::{Level, floating};
use porthmos_ui::form_row::form_row;
use porthmos_ui::page_header::page_header;
use porthmos_ui::spinner::spinner;
use porthmos_ui::state::{self, Action, Collapse, Details, Kind as StateKind, State};
use porthmos_ui::status::status_mark;
use porthmos_ui::table::{column_header, table_row};
use porthmos_ui::template::{self, Head, Steps};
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
        info: hex(0x5ab4d6),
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
    Tick(Instant),
    ToggleBanner,
    ToggleDetails,
}

struct Gallery {
    started: Instant,
    now: Instant,
    banner_open: bool,
    details_open: bool,
}

impl Gallery {
    fn new() -> Self {
        let now = Instant::now();
        Self { started: now, now, banner_open: true, details_open: false }
    }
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
        ("info", palette.info),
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

fn slot<'a>(content: Element<'a, Message>, height: f32, palette: &Palette) -> Element<'a, Message> {
    let line = palette.line;
    container(content)
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .style(move |_| container::Style {
            border: iced::Border { color: line, width: 1.0, radius: radius::CONTROL.into() },
            ..container::Style::default()
        })
        .into()
}

fn states<'a>(gallery: &Gallery, palette: &Palette) -> Element<'a, Message> {
    let spin = gallery.now - gallery.started;
    let press = Some(Message::Pressed);
    let loading = |waited| {
        state::loading(
            "Reading services\u{2026}".into(),
            "Still reading services\u{2026} This is taking longer than usual.".into(),
            Some(Action::link("Cancel", press.clone())),
            waited,
            spin,
            false,
            palette,
        )
    };
    let empty = State::new(StateKind::Empty, "No tunnels yet")
        .line("A tunnel forwards a port through a connection.")
        .primary(Action::primary("New tunnel", press.clone()));
    let no_node = State::new(StateKind::NoNode, "Apps need Porthmos Node")
        .line("Install Node on web-1 to deploy and run apps. Terminal, files and health keep working without it.")
        .primary(Action::primary("Install Porthmos Node", press.clone()))
        .secondary(Action::link("See what it adds", press.clone()));
    let error = State::new(StateKind::Error, "Couldn't read the services of web-1")
        .line("The server refused: permission denied.")
        .line("Nothing was changed. Showing no data.")
        .primary(Action::primary("Retry", press.clone()))
        .details(Details {
            label: "Details".into(),
            text: "SVC-READ-13: sudo: a password is required".into(),
            open: gallery.details_open,
            toggle: Message::ToggleDetails,
        });
    let unreachable = State::new(StateKind::Unreachable, "web-1 can't be reached")
        .line("No answer on port 22 since 14:02 (3 attempts). Porthmos tries again every 5 s.")
        .primary(Action::primary("Retry now", press.clone()))
        .secondary(Action::link("Edit connection", press.clone()));
    let inline = State::new(StateKind::Error, "Couldn't read the ports")
        .line("The server refused: permission denied.")
        .primary(Action::plain("Retry", press.clone()));
    let collapse =
        |label: &str| Collapse { open: gallery.banner_open, label: label.into(), press: Message::ToggleBanner };
    let old_node = State::new(StateKind::OldNode, "web-1 runs Porthmos Node 0.3")
        .line("This app needs 0.5 for Apps and Routes. Update Node to use them.")
        .primary(Action::plain("Update Node", press.clone()))
        .secondary(Action::link("Details", press.clone()));
    let control_plane = State::new(StateKind::Unreachable, "The control plane isn't answering")
        .line("You can still work on each server directly. Desired state is read-only until it is back.")
        .primary(Action::plain("Retry now", press.clone()));
    let newer = State::new(StateKind::Info, "web-1 runs a newer Node than this app understands")
        .line("Update Porthmos to use all its features.")
        .primary(Action::plain("Update Porthmos", None).hint("No newer version of Porthmos is available."));
    let greyed = State::new(StateKind::NoNode, "A greyed action")
        .line("Hover the button to see why it is not available.")
        .primary(Action::primary("Update Node", None).hint("Needs Porthmos Node 0.5; web-1 runs 0.3."));
    let label = if gallery.banner_open { "Hide" } else { "Show" };
    column![
        caption("Loading (150 ms hidden, spinner, slow note at 10 s) and the spinner with reduced motion", palette),
        row![
            slot(loading(Duration::from_secs(2)), 150.0, palette),
            slot(loading(Duration::from_secs(12)), 150.0, palette),
            slot(
                container(
                    row![
                        spinner::<Message>(spin, true, palette),
                        text("still \u{2026}").size(13).color(palette.fg_dim)
                    ]
                    .spacing(spacing::SM)
                )
                .center(Length::Fill)
                .into(),
                150.0,
                palette
            ),
        ]
        .spacing(spacing::MD),
        caption("Page placement: empty, no Node, error with details, unreachable", palette),
        row![slot(state::page(empty, palette), 260.0, palette), slot(state::page(no_node, palette), 260.0, palette)]
            .spacing(spacing::MD),
        row![
            slot(state::page(error, palette), if gallery.details_open { 330.0 } else { 280.0 }, palette),
            slot(state::page(unreachable, palette), 280.0, palette)
        ]
        .spacing(spacing::MD),
        caption("Inline placement, and a greyed action with its reason", palette),
        row![slot(state::inline(inline, palette), 120.0, palette), slot(state::page(greyed, palette), 200.0, palette)]
            .spacing(spacing::MD),
        caption("Banners: old Node (collapsible), control plane, newer Node", palette),
        state::banner(old_node, Some(collapse(label)), palette),
        state::banner(control_plane, None, palette),
        state::banner(newer, None, palette),
    ]
    .spacing(spacing::MD)
    .into()
}

fn head<'a>(title: &str, summary: &str, palette: &Palette) -> Head<'a, Message> {
    let press = Some(Message::Pressed);
    Head {
        title: title.to_string(),
        summary: Some(summary.to_string()),
        controls: vec![button("Refresh").kind(Kind::Subtle).on_press_maybe(press).view(palette)],
    }
}

fn templates<'a>(palette: &Palette) -> Element<'a, Message> {
    let palette = *palette;
    let cell = move |content: &'static str, color: Color| -> Element<'static, Message> {
        text(content).size(13).color(color).into()
    };
    let overview = responsive(move |size| {
        let panel =
            |name: &str| (name.to_string(), cell("Content of the panel, built by the screen.", palette.fg_muted));
        let notice = State::new(StateKind::OldNode, "web-1 runs Porthmos Node 0.3")
            .line("This app needs 0.5 for Apps and Routes.")
            .primary(Action::plain("Update Node", Some(Message::Pressed)));
        template::overview(
            head("web-1", "Debian 12", &palette),
            vec![state::banner(notice, None, &palette)],
            vec![
                ("Status".into(), cell("Connected", palette.ok)),
                ("Address".into(), cell("203.0.113.10", palette.fg)),
                ("Node".into(), cell("0.3 (update needed)", palette.warn)),
            ],
            vec![panel("Health"), panel("Services"), panel("Containers"), panel("Recent activity"), panel("Ports")],
            template::columns_for(size.width),
            &palette,
        )
    });
    let list = {
        let rows =
            (1..=4).map(|n| table_row(cell("a row of the table", palette.fg), n == 2, &palette).into()).collect();
        template::list(
            head("Tunnels", "4 tunnels", &palette),
            vec![],
            button("New tunnel").kind(Kind::Subtle).on_press_maybe(Some(Message::Pressed)).view(&palette),
            cell("Name", palette.fg_dim),
            rows,
            None,
            &palette,
        )
    };
    let empty_list = {
        let none = State::new(StateKind::Empty, "No tunnels yet")
            .line("A tunnel forwards a port through a connection.")
            .primary(Action::primary("New tunnel", Some(Message::Pressed)));
        template::list(
            head("Tunnels", "", &palette),
            vec![],
            button("New tunnel").kind(Kind::Subtle).on_press_maybe(Some(Message::Pressed)).view(&palette),
            cell("Name", palette.fg_dim),
            vec![],
            Some(state::page(none, &palette)),
            &palette,
        )
    };
    let settings = template::settings_form(
        head("Settings", "", &palette),
        vec![],
        vec![(
            "Appearance".into(),
            vec![
                form_row(
                    "Row density".into(),
                    Some("Compact fits more rows.".into()),
                    cell("control", palette.fg_muted),
                    false,
                    &palette,
                ),
                form_row("Text size".into(), None, cell("control", palette.fg_muted), false, &palette),
            ],
        )],
        Some("You have unsaved changes.".into()),
        Some(Action::link("Discard", Some(Message::Pressed))),
        Some(Action::primary("Save", Some(Message::Pressed))),
        &palette,
    );
    let steps = template::step_by_step(
        head("New resource", "", &palette),
        vec![],
        Steps { names: ["Type", "Details", "Plan", "Run"].map(String::from).to_vec(), current: 1 },
        cell("The body of the current step.", palette.fg_muted),
        Some(Action::link("Back", Some(Message::Pressed))),
        Action::primary("Next: Plan", Some(Message::Pressed)),
        &palette,
    );
    column![
        caption("Template: overview (resize the window: the panels change columns)", &palette),
        slot(overview.into(), 430.0, &palette),
        caption("Template: list, and its empty state", &palette),
        row![slot(list, 300.0, &palette), slot(empty_list, 300.0, &palette)].spacing(spacing::MD),
        caption("Template: settings form", &palette),
        slot(settings, 300.0, &palette),
        caption("Template: step by step", &palette),
        slot(steps, 300.0, &palette),
    ]
    .spacing(spacing::MD)
    .into()
}

fn view(gallery: &Gallery) -> Element<'_, Message> {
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
        caption("States", &palette),
        states(gallery, &palette),
        caption("Page templates", &palette),
        templates(&palette),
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

fn update(gallery: &mut Gallery, message: Message) {
    match message {
        Message::Tick(now) => gallery.now = now,
        Message::ToggleBanner => gallery.banner_open = !gallery.banner_open,
        Message::ToggleDetails => gallery.details_open = !gallery.details_open,
        Message::Pressed => {}
    }
}

fn main() -> iced::Result {
    let mut application = iced::application(Gallery::new, update, view)
        .subscription(|_| iced::window::frames().map(Message::Tick))
        .title("Porthmos gallery")
        .default_font(SANS);
    for font in porthmos_ui::fonts() {
        application = application.font(font);
    }
    application.window_size((1180.0, 820.0)).run()
}
