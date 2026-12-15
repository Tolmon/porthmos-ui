//! The shared states of a page: loading, empty, error, unreachable, no Node and old Node.
//!
//! Every text comes in as a string, so the app keeps its own translations. A state is described once
//! ([`State`]) and drawn in the placement that fits: [`page`] (whole body), [`inline`] (one panel) or
//! [`banner`] (a strip above the page). Colour is never the only signal: each kind has its own icon and words.

mod icon;

use std::time::Duration;

use iced::widget::{column, container, row, space, svg, text, tooltip};
use iced::{Alignment, Background, Color, Element, Length, alignment};

use crate::button::{self, Kind as ButtonKind};
use crate::elevation::{Level, floating};
use crate::font::{MONO, SANS, SANS_SEMIBOLD};
use crate::palette::Palette;
use crate::wait::{self, Phase};
use crate::{radius, size, spacing, spinner, text as scale};

const PAGE_WIDTH: f32 = 480.0;
const PAGE_ICON: f32 = 32.0;
const EDGE: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The server works over plain SSH and has no Node.
    NoNode,
    /// It works and there is nothing here yet.
    Empty,
    /// Something failed and we know what.
    Error,
    /// The server or the control plane cannot be reached.
    Unreachable,
    /// The Node is older than this app needs.
    OldNode,
    /// A neutral notice, for example a Node newer than this app understands.
    Info,
}

impl Kind {
    pub fn color(self, palette: &Palette) -> Color {
        match self {
            Kind::NoNode | Kind::Empty => palette.fg_dim,
            Kind::Error => palette.err,
            Kind::Unreachable | Kind::OldNode => palette.warn,
            Kind::Info => palette.info,
        }
    }

    /// Whether a banner of this kind has the coloured edge on its left. An error strip has none.
    fn has_edge(self) -> bool {
        self != Kind::Error
    }
}

/// One button or link of a state. With no `press` it is greyed, and `hint` says why.
pub struct Action<M> {
    label: String,
    press: Option<M>,
    hint: Option<String>,
    kind: ButtonKind,
}

impl<M> Action<M> {
    /// The one recommended action of the view.
    pub fn primary(label: impl Into<String>, press: Option<M>) -> Self {
        Self { label: label.into(), press, hint: None, kind: ButtonKind::Primary }
    }

    /// A default (bordered-looking) button, for a banner that sits above a page with its own primary.
    pub fn plain(label: impl Into<String>, press: Option<M>) -> Self {
        Self { label: label.into(), press, hint: None, kind: ButtonKind::Subtle }
    }

    /// A link-like secondary action.
    pub fn link(label: impl Into<String>, press: Option<M>) -> Self {
        Self { label: label.into(), press, hint: None, kind: ButtonKind::Ghost }
    }

    /// The reason shown in a tooltip when the action is greyed.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

/// The raw message and code behind an error, folded until the user opens it.
pub struct Details<M> {
    pub label: String,
    pub text: String,
    pub open: bool,
    pub toggle: M,
}

/// Folds a banner to one line. `label` is the word for the action that is available now (Show or Hide).
pub struct Collapse<M> {
    pub open: bool,
    pub label: String,
    pub press: M,
}

pub struct State<M> {
    kind: Kind,
    title: String,
    lines: Vec<String>,
    primary: Option<Action<M>>,
    secondary: Option<Action<M>>,
    details: Option<Details<M>>,
    icon: Option<svg::Handle>,
}

impl<M> State<M> {
    pub fn new(kind: Kind, title: impl Into<String>) -> Self {
        Self { kind, title: title.into(), lines: Vec::new(), primary: None, secondary: None, details: None, icon: None }
    }

    /// One sentence under the title; call again for the cause, what it affected and the fix.
    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.lines.push(line.into());
        self
    }

    pub fn primary(mut self, action: Action<M>) -> Self {
        self.primary = Some(action);
        self
    }

    pub fn secondary(mut self, action: Action<M>) -> Self {
        self.secondary = Some(action);
        self
    }

    pub fn details(mut self, details: Details<M>) -> Self {
        self.details = Some(details);
        self
    }

    /// The feature's own icon, for an empty state. Tinted like the built-in ones.
    pub fn icon(mut self, icon: svg::Handle) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }
}

/// What the page body shows when several things are true at once. The first that applies wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Loading,
    Unreachable,
    Error,
    NoNode,
    OldNode,
    Empty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Node {
    #[default]
    Ready,
    Missing,
    TooOld,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Facts {
    pub loading: bool,
    pub unreachable: bool,
    pub error: bool,
    pub node: Node,
    pub empty: bool,
}

/// `None` means the page has content and shows it.
pub fn pick(facts: Facts) -> Option<Pick> {
    if facts.loading {
        Some(Pick::Loading)
    } else if facts.unreachable {
        Some(Pick::Unreachable)
    } else if facts.error {
        Some(Pick::Error)
    } else if facts.node == Node::Missing {
        Some(Pick::NoNode)
    } else if facts.node == Node::TooOld {
        Some(Pick::OldNode)
    } else if facts.empty {
        Some(Pick::Empty)
    } else {
        None
    }
}

pub(crate) fn action_view<'a, M: Clone + 'a>(action: Action<M>, palette: &Palette) -> Element<'a, M> {
    let hint = action.hint.filter(|_| action.press.is_none());
    let view = button::button(action.label).kind(action.kind).on_press_maybe(action.press).view(palette);
    match hint {
        Some(hint) => {
            let tip =
                container(text(hint).size(scale::SMALL).font(SANS).color(palette.fg)).padding(spacing::SM).style({
                    let style = floating(Level::Elevated, radius::FLOATING, palette);
                    move |_| style
                });
            tooltip(view, tip, tooltip::Position::Top).into()
        }
        None => view,
    }
}

fn mark<'a, M: 'a>(state: &State<M>, side: f32, palette: &Palette) -> Element<'a, M> {
    let color = state.kind.color(palette);
    let handle = state.icon.clone().unwrap_or_else(|| icon::handle(state.kind));
    svg(handle).width(side).height(side).style(move |_, _| svg::Style { color: Some(color) }).into()
}

fn paragraph<'a, M: 'a>(line: String, color: Color) -> Element<'a, M> {
    text(line).size(scale::BODY).font(SANS).color(color).into()
}

fn body_color(kind: Kind, palette: &Palette) -> Color {
    if kind == Kind::Error { palette.fg } else { palette.fg_muted }
}

fn details_view<'a, M: Clone + 'a>(details: Details<M>, palette: &Palette) -> (Element<'a, M>, Option<Element<'a, M>>) {
    let toggle = action_view(Action::link(details.label, Some(details.toggle)), palette);
    let raw = details.open.then(|| {
        let ground = palette.terminal;
        container(text(details.text).size(scale::SMALL).font(MONO).color(palette.fg))
            .padding(spacing::SM)
            .width(Length::Fill)
            .style(move |_| container::Style { background: Some(Background::Color(ground)), ..Default::default() })
            .into()
    });
    (toggle, raw)
}

/// Pieces shared by the page and inline placements.
fn texts<'a, M: Clone + 'a>(state: &mut State<M>, palette: &Palette) -> iced::widget::Column<'a, M> {
    let mut stack =
        column![text(std::mem::take(&mut state.title)).size(scale::BODY).font(SANS_SEMIBOLD).color(palette.fg_bright)]
            .spacing(spacing::SM)
            .width(Length::Fill);
    for line in std::mem::take(&mut state.lines) {
        stack = stack.push(paragraph(line, body_color(state.kind, palette)));
    }
    stack
}

fn actions<'a, M: Clone + 'a>(state: &mut State<M>, palette: &Palette) -> (Element<'a, M>, Option<Element<'a, M>>) {
    let mut line = row![].spacing(spacing::SM).align_y(Alignment::Center);
    if let Some(primary) = state.primary.take() {
        line = line.push(action_view(primary, palette));
    }
    if let Some(secondary) = state.secondary.take() {
        line = line.push(action_view(secondary, palette));
    }
    let mut raw = None;
    if let Some(details) = state.details.take() {
        let (toggle, shown) = details_view(details, palette);
        line = line.push(toggle);
        raw = shown;
    }
    (line.into(), raw)
}

/// Replaces the body of a page: centred, content at most 480 wide.
pub fn page<'a, M: Clone + 'a>(mut state: State<M>, palette: &Palette) -> Element<'a, M> {
    let icon = mark(&state, PAGE_ICON, palette);
    let (buttons, raw) = actions(&mut state, palette);
    let mut stack = column![icon, texts(&mut state, palette).align_x(Alignment::Center), buttons]
        .spacing(spacing::LG)
        .align_x(Alignment::Center)
        .width(Length::Fill);
    if let Some(raw) = raw {
        stack = stack.push(raw);
    }
    container(container(stack).max_width(PAGE_WIDTH).padding(spacing::XL))
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}

/// The same content, left-aligned and small, inside the one panel that has the problem.
pub fn inline<'a, M: Clone + 'a>(mut state: State<M>, palette: &Palette) -> Element<'a, M> {
    let icon = mark(&state, size::ICON, palette);
    let (buttons, raw) = actions(&mut state, palette);
    let mut stack = column![texts(&mut state, palette), buttons].spacing(spacing::MD).width(Length::Fill);
    if let Some(raw) = raw {
        stack = stack.push(raw);
    }
    container(row![icon, stack].spacing(spacing::MD).width(Length::Fill))
        .padding(spacing::LG)
        .width(Length::Fill)
        .into()
}

/// A full-width strip above the page. With `collapse` it can fold to a single line; it never takes focus.
pub fn banner<'a, M: Clone + 'a>(
    mut state: State<M>, collapse: Option<Collapse<M>>, palette: &Palette,
) -> Element<'a, M> {
    let color = state.kind.color(palette);
    let open = collapse.as_ref().is_none_or(|collapse| collapse.open);
    let icon = mark(&state, size::ICON, palette);
    let title = text(state.title.clone()).size(scale::BODY).font(SANS_SEMIBOLD).color(palette.fg_bright);
    let content: Element<'a, M> = if open {
        let (buttons, raw) = actions(&mut state, palette);
        let mut stack = column![texts(&mut state, palette)].spacing(spacing::SM).width(Length::Fill);
        if let Some(raw) = raw {
            stack = stack.push(raw);
        }
        let mut line = row![icon, stack].spacing(spacing::MD).width(Length::Fill);
        line = line.push(container(buttons).align_y(alignment::Vertical::Center));
        line.into()
    } else {
        row![icon, title.wrapping(text::Wrapping::None)]
            .spacing(spacing::MD)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .into()
    };
    let mut line = row![content].spacing(spacing::SM).align_y(Alignment::Center).width(Length::Fill);
    if let Some(collapse) = collapse {
        line = line.push(action_view(Action::link(collapse.label, Some(collapse.press)), palette));
    }
    let ground = palette.raised;
    let body = container(line).padding([spacing::SM, spacing::MD]).width(Length::Fill);
    let edge = state.kind.has_edge();
    let strip = container(space())
        .width(Length::Fixed(if edge { EDGE } else { 0.0 }))
        .height(Length::Fill)
        .style(move |_| container::Style { background: Some(Background::Color(color)), ..Default::default() });
    container(row![strip, body].width(Length::Fill))
        .width(Length::Fill)
        .style(move |_| container::Style { background: Some(Background::Color(ground)), ..Default::default() })
        .into()
}

/// The loading state. Draws nothing for the first 150 ms; adds the slow note after 10 s. At 60 s
/// ([`Phase::GaveUp`]) the caller should switch to an error or unreachable state, so the note stays.
/// `spin` is the time since the spinner started; `what` and `slow` come from the app's translations.
pub fn loading<'a, M: Clone + 'a>(
    what: String, slow: String, cancel: Option<Action<M>>, waited: Duration, spin: Duration, reduced_motion: bool,
    palette: &Palette,
) -> Element<'a, M> {
    let phase = wait::phase(waited);
    if phase == Phase::Hidden {
        return space().into();
    }
    let note = if matches!(phase, Phase::Slow | Phase::GaveUp) { slow } else { what };
    let mut stack = column![spinner::spinner(spin, reduced_motion, palette), paragraph(note, palette.fg_dim)]
        .spacing(spacing::MD)
        .align_x(Alignment::Center);
    if let Some(cancel) = cancel {
        stack = stack.push(action_view(cancel, palette));
    }
    container(stack).center_x(Length::Fill).center_y(Length::Fill).padding(spacing::XL).into()
}

#[cfg(test)]
mod tests;
