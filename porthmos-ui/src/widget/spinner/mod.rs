use std::f32::consts::{PI, TAU};
use std::time::Duration;

use iced::widget::canvas::path::Arc;
use iced::widget::canvas::{self, Canvas, Path, Stroke};
use iced::widget::text;
use iced::{Color, Element, Length, Point, Radians, Rectangle, Renderer, Theme, mouse};

use crate::font::SANS;
use crate::palette::Palette;
use crate::{size, text as scale};

const PERIOD: Duration = Duration::from_millis(900);
const SWEEP: f32 = PI * 1.5;
const STROKE: f32 = 1.5;

/// Where the ring is after `elapsed` of running. Pure, so the turn can be tested.
pub fn angle(elapsed: Duration) -> f32 {
    let into_turn = elapsed.as_nanos() % PERIOD.as_nanos();
    TAU * (into_turn as f32 / PERIOD.as_nanos() as f32)
}

struct Ring {
    angle: f32,
    color: Color,
}

impl<M> canvas::Program<M> for Ring {
    type State = ();

    fn draw(
        &self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let radius = (bounds.width.min(bounds.height) - STROKE) / 2.0;
        let arc = Arc {
            center: Point::new(bounds.width / 2.0, bounds.height / 2.0),
            radius,
            start_angle: Radians(self.angle),
            end_angle: Radians(self.angle + SWEEP),
        };
        frame.stroke(
            &Path::new(|builder| builder.arc(arc)),
            Stroke::default().with_color(self.color).with_width(STROKE),
        );
        vec![frame.into_geometry()]
    }
}

/// A small ring that turns. Feed it the time since it started (from `iced::window::frames()`).
/// With `reduced_motion` it is a still `…` instead, so nothing moves and no frames are needed.
pub fn spinner<'a, M: 'a>(elapsed: Duration, reduced_motion: bool, palette: &Palette) -> Element<'a, M> {
    if reduced_motion {
        return text("\u{2026}").size(scale::BODY).font(SANS).color(palette.fg_dim).into();
    }
    Canvas::new(Ring { angle: angle(elapsed), color: palette.fg_dim })
        .width(Length::Fixed(size::ICON))
        .height(Length::Fixed(size::ICON))
        .into()
}

#[cfg(test)]
mod tests;
