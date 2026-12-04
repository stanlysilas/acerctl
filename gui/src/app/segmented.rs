use iced::widget::{button, row, text};
use iced::{Alignment, Background, Border, Element, Theme};

use crate::components::{DARK_CHARCOAL, PRIMARY_WHITE};

use super::theme::{SIDEBAR_BG, TEXT};
use super::Message;

const SEGMENT_FILL: iced::Color = iced::Color::from_rgb(0.145, 0.145, 0.145);

/// Two-option control that uses the same fill, border, and type size as the
/// compact action buttons elsewhere in the app.
pub(super) fn segmented_pair(
    left_label: &'static str,
    left_selected: bool,
    left_message: Message,
    right_label: &'static str,
    right_message: Message,
) -> Element<'static, Message> {
    row![
        segment(left_label, left_selected, true, left_message),
        segment(right_label, !left_selected, false, right_message),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn segment(
    label: &'static str,
    selected: bool,
    left: bool,
    message: Message,
) -> Element<'static, Message> {
    button(text(label).size(12))
        .padding([7, 12])
        .style(move |_: &Theme, status| segment_style(selected, left, status))
        .on_press(message)
        .into()
}

fn segment_style(selected: bool, left: bool, status: button::Status) -> button::Style {
    let hovered = status == button::Status::Hovered;
    let active = selected || hovered;
    let radius = if left { 8.0 } else { 0.0 };
    let other = if left { 0.0 } else { 8.0 };
    button::Style {
        text_color: if active { SIDEBAR_BG } else { TEXT },
        background: Some(Background::Color(if active {
            PRIMARY_WHITE
        } else {
            SEGMENT_FILL
        })),
        border: Border {
            color: DARK_CHARCOAL,
            width: 1.0,
            radius: iced::border::Radius {
                top_left: radius,
                top_right: other,
                bottom_right: other,
                bottom_left: radius,
            },
        },
        ..Default::default()
    }
}
