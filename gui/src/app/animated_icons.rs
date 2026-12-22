use std::time::Instant;

use animateicons_iced::{Icon, compiled_icon, draw_compiled_icon};
use iced::widget::canvas::{self, Frame, Geometry};
use iced::{Color, Element, Length, Renderer, Theme};

use super::{Message, Page};

pub(crate) fn sidebar_icon(page: Page) -> Icon {
    match page {
        Page::Dashboard => Icon::LuGauge,
        Page::Profiles => Icon::LuLayers,
        Page::Cooling => Icon::LuWind,
        Page::Keyboard | Page::KeyRemapping => Icon::LuKeyboard,
        Page::System => Icon::LuSlidersHorizontal,
        Page::Battery => Icon::LuBatteryMedium,
        Page::Performance => Icon::LuChartNoAxesCombined,
        Page::Settings => Icon::LuSettings,
        Page::Maintainers => Icon::LuUsersRound,
    }
}

pub(crate) fn view(
    icon: Icon,
    started_at: Option<Instant>,
    now: Instant,
    base_color: Color,
    hover_color: Color,
) -> Element<'static, Message> {
    canvas::Canvas::new(HoverIcon {
        icon,
        started_at,
        now,
        base_color,
        hover_color,
    })
    .width(Length::Fixed(16.0))
    .height(Length::Fixed(16.0))
    .into()
}

struct HoverIcon {
    icon: Icon,
    started_at: Option<Instant>,
    now: Instant,
    base_color: Color,
    hover_color: Color,
}

impl canvas::Program<Message> for HoverIcon {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());

        if let Some(compiled) = compiled_icon(self.icon) {
            let cycle = (compiled.total_duration + 0.35).max(0.1);
            let active = self.started_at.is_some();
            let elapsed = self
                .started_at
                .map(|started_at| {
                    self.now.saturating_duration_since(started_at).as_secs_f32() % cycle
                })
                .unwrap_or_default();

            draw_compiled_icon(
                &mut frame,
                &compiled,
                active,
                elapsed,
                1.0,
                if active {
                    self.hover_color
                } else {
                    self.base_color
                },
                1.0,
            );
        }

        vec![frame.into_geometry()]
    }
}
