//! The four page templates. Each takes content that is already built plus plain data, so a screen cannot
//! draw its own header. Banners (an old Node, an unreachable server) are passed in and sit under the header.
//! Files and Terminals are tool pages and use none of these.

use iced::widget::{Column, Row, column, container, row, scrollable, space, text};
use iced::{Alignment, Background, Element, Length};

use crate::card::{card, heading};
use crate::font::{SANS, SANS_MEDIUM, SANS_SEMIBOLD};
use crate::page_header::page_header;
use crate::palette::Palette;
use crate::state::Action;
use crate::table::column_header;
use crate::{spacing, text as scale};

/// Smallest width of an overview panel; the grid fits as many columns as this allows.
pub const PANEL_MIN_WIDTH: f32 = 360.0;
const STEP_RULE: f32 = 2.0;

/// The top of every page: title, a short summary and the command row.
pub struct Head<'a, M> {
    pub title: String,
    pub summary: Option<String>,
    pub controls: Vec<Element<'a, M>>,
}

/// How many overview columns fit in `width`. Call it inside `iced::widget::responsive`.
pub fn columns_for(width: f32) -> usize {
    ((width / PANEL_MIN_WIDTH).floor() as usize).max(1)
}

fn frame<'a, M: Clone + 'a>(
    head: Head<'a, M>, banners: Vec<Element<'a, M>>, body: Element<'a, M>, palette: &Palette,
) -> Element<'a, M> {
    let mut page = column![page_header(head.title, head.summary, head.controls, palette)].width(Length::Fill);
    page = page.push(Column::with_children(banners).spacing(spacing::XS).width(Length::Fill));
    page.push(body).height(Length::Fill).into()
}

fn padded<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    container(content).padding([0.0, spacing::LG]).width(Length::Fill).into()
}

/// One thing and its state: an Essentials row of `label : value`, then bordered panels in a grid.
/// `columns` normally comes from [`columns_for`]. No primary button: the commands are in `head`.
pub fn overview<'a, M: Clone + 'a>(
    head: Head<'a, M>, banners: Vec<Element<'a, M>>, essentials: Vec<(String, Element<'a, M>)>,
    panels: Vec<(String, Element<'a, M>)>, columns: usize, palette: &Palette,
) -> Element<'a, M> {
    let facts = Row::with_children(essentials.into_iter().map(|(label, value)| {
        column![text(label).size(scale::SMALL).font(SANS).color(palette.fg_dim), value].spacing(spacing::XS).into()
    }))
    .spacing(spacing::XL);
    let columns = columns.max(1);
    let mut cards: Vec<Element<'a, M>> =
        panels.into_iter().map(|(title, body)| card(heading(title, palette), Some(body), palette)).collect();
    let mut grid = Column::new().spacing(spacing::MD).width(Length::Fill);
    while !cards.is_empty() {
        let rest = cards.split_off(columns.min(cards.len()));
        let mut line: Vec<Element<'a, M>> = std::mem::replace(&mut cards, rest);
        // Short last row: pad with empty cells so its panels keep the width of the rows above.
        while line.len() < columns {
            line.push(space().width(Length::Fill).into());
        }
        grid = grid.push(Row::with_children(line).spacing(spacing::MD).width(Length::Fill));
    }
    let body = column![facts, grid].spacing(spacing::LG);
    frame(head, banners, scrollable(padded(body)).height(Length::Fill).into(), palette)
}

/// Many things of one kind. `toolbar` is the command bar with New and search, `columns` the header cells.
/// With no rows and an `empty` state, the header row stays and the state fills the body.
pub fn list<'a, M: Clone + 'a>(
    head: Head<'a, M>, banners: Vec<Element<'a, M>>, toolbar: Element<'a, M>, columns: Element<'a, M>,
    rows: Vec<Element<'a, M>>, empty: Option<Element<'a, M>>, palette: &Palette,
) -> Element<'a, M> {
    let body: Element<'a, M> = match (rows.is_empty(), empty) {
        (true, Some(empty)) => empty,
        _ => scrollable(Column::with_children(rows).width(Length::Fill)).height(Length::Fill).into(),
    };
    let table = column![column_header(columns, palette), body].height(Length::Fill);
    frame(head, banners, column![padded(toolbar), table].spacing(spacing::SM).height(Length::Fill).into(), palette)
}

/// Changing the properties of one thing: grouped cards of form rows, and one primary at the bottom.
/// `save` is `Save`, or `Review changes` when the change goes through a plan; greyed while nothing changed.
/// `unsaved` is the line shown while there are unsaved changes. A button the role may not use is left out.
pub fn settings_form<'a, M: Clone + 'a>(
    head: Head<'a, M>, banners: Vec<Element<'a, M>>, groups: Vec<(String, Vec<Element<'a, M>>)>,
    unsaved: Option<String>, discard: Option<Action<M>>, save: Option<Action<M>>, palette: &Palette,
) -> Element<'a, M> {
    let cards = groups.into_iter().map(|(title, rows)| {
        card(heading(title, palette), Some(Column::with_children(rows).spacing(spacing::MD).into()), palette)
    });
    let mut footer = row![].spacing(spacing::SM).align_y(Alignment::Center);
    if let Some(line) = unsaved {
        footer = footer.push(text(line).size(scale::BODY).font(SANS).color(palette.fg_muted));
    }
    footer = footer.push(space().width(Length::Fill));
    for action in [discard, save].into_iter().flatten() {
        footer = footer.push(action_button(action, palette));
    }
    let body = column![Column::with_children(cards).spacing(spacing::LG), footer].spacing(spacing::LG);
    frame(head, banners, scrollable(padded(body)).height(Length::Fill).into(), palette)
}

/// The numbered row of a step-by-step page: the names, and the current one counted from 0.
pub struct Steps {
    pub names: Vec<String>,
    pub current: usize,
}

/// A task with an order.
/// Shows one step (`body`), then Back and the one primary, which is the next step or the final approval.
pub fn step_by_step<'a, M: Clone + 'a>(
    head: Head<'a, M>, banners: Vec<Element<'a, M>>, steps: Steps, body: Element<'a, M>, back: Option<Action<M>>,
    next: Action<M>, palette: &Palette,
) -> Element<'a, M> {
    let current = steps.current;
    let numbered = Row::with_children(
        steps.names.into_iter().enumerate().map(|(index, name)| step_mark(index, current, name, palette)),
    )
    .spacing(spacing::XL);
    let mut footer = row![space().width(Length::Fill)].spacing(spacing::SM).align_y(Alignment::Center);
    if let Some(back) = back {
        footer = footer.push(action_button(back, palette));
    }
    footer = footer.push(action_button(next, palette));
    let page =
        column![numbered, container(body).height(Length::Fill), footer].spacing(spacing::LG).height(Length::Fill);
    frame(head, banners, container(page).padding([0.0, spacing::LG]).height(Length::Fill).into(), palette)
}

fn step_mark<'a, M: 'a>(index: usize, current: usize, name: String, palette: &Palette) -> Element<'a, M> {
    let (font, color) = match index.cmp(&current) {
        std::cmp::Ordering::Equal => (SANS_SEMIBOLD, palette.fg_bright),
        std::cmp::Ordering::Less => (SANS_MEDIUM, palette.fg),
        std::cmp::Ordering::Greater => (SANS, palette.fg_dim),
    };
    let underline = if index == current { palette.accent } else { iced::Color::TRANSPARENT };
    column![
        text(format!("{}  {name}", index + 1)).size(scale::BODY).font(font).color(color),
        container(space())
            .width(Length::Fill)
            .height(Length::Fixed(STEP_RULE))
            .style(move |_| container::Style { background: Some(Background::Color(underline)), ..Default::default() }),
    ]
    .spacing(spacing::XS)
    .into()
}

fn action_button<'a, M: Clone + 'a>(action: Action<M>, palette: &Palette) -> Element<'a, M> {
    crate::state::action_view(action, palette)
}

#[cfg(test)]
mod tests;
