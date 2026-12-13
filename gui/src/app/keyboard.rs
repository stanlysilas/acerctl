use iced::widget::{column, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Fill, Length};
use std::time::Instant;

use super::Message;
use super::theme;

pub(super) fn keyboard_keys(
    color: Color,
    brightness: u8,
    rainbow_started: Option<Instant>,
    rainbow_speed_offset: i16,
) -> Element<'static, Message> {
    let color = rainbow_started.map_or(color, |started| {
        let hue = (started.elapsed().as_secs_f32()
            / crate::keyboard_effect::rainbow_period(rainbow_speed_offset))
        .fract();
        let position = hue * 6.0;
        let sector = position.floor() as u8;
        let fraction = position - f32::from(sector);
        let rising = (fraction * 255.0) as u8;
        let falling = ((1.0 - fraction) * 255.0) as u8;
        let (red, green, blue) = match sector % 6 {
            0 => (255, rising, 0),
            1 => (falling, 255, 0),
            2 => (0, 255, rising),
            3 => (0, falling, 255),
            4 => (rising, 0, 255),
            _ => (255, 0, falling),
        };
        Color::from_rgb8(red, green, blue)
    });
    let factor = brightness as f32 / 255.0;
    let key_border = Color::from_rgb(color.r * factor, color.g * factor, color.b * factor);
    let key_fill = Color::from_rgb(
        key_border.r * 0.58,
        key_border.g * 0.58,
        key_border.b * 0.58,
    );
    let rows: [&[&str]; 5] = [
        &[
            "Esc", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "Del",
        ],
        &[
            "Tab", "Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]",
        ],
        &[
            "Caps", "A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'", "Enter",
        ],
        &[
            "Shift", "Z", "X", "C", "V", "B", "N", "M", ",", ".", "/", "Shift",
        ],
        &["Ctrl", "Alt", "Spacebar", "Alt", "Fn"],
    ];
    let mut keyboard = column![
        row![
            text("Live preview").size(10).style(theme::muted_text_style),
            iced::widget::Space::new().width(Fill),
            // text("Uniform RGB preview").size(10).color(MUTED)
        ]
        .width(Fill)
        .align_y(Alignment::Center)
    ]
    .spacing(4);
    for labels in rows.iter() {
        let keys = labels
            .iter()
            .map(|label| {
                container(text(*label).size(9).style(theme::text_style))
                    .width(if *label == "Spacebar" {
                        Length::FillPortion(8)
                    } else if label.len() > 4 {
                        Length::FillPortion(2)
                    } else {
                        Length::FillPortion(1)
                    })
                    .center_x(Fill)
                    .padding([5, 2])
                    .style(move |_| container::Style {
                        background: Some(Background::Color(key_fill)),
                        border: Border {
                            color: key_border,
                            width: 0.8,
                            radius: 3.into(),
                        },
                        ..Default::default()
                    })
                    .into()
            })
            .collect::<Vec<Element<'static, Message>>>();
        keyboard = keyboard.push(row(keys).spacing(3));
    }
    keyboard.into()
}

pub(super) fn keyboard_card(
    color: Color,
    brightness: u8,
    rainbow_started: Option<Instant>,
    rainbow_speed_offset: i16,
) -> Element<'static, Message> {
    container(keyboard_keys(
        color,
        brightness,
        rainbow_started,
        rainbow_speed_offset,
    ))
    .padding(18)
    .style(|theme| container::Style {
        background: Some(Background::Color(theme::surface(theme))),
        border: Border {
            color: theme::border(theme),
            width: 1.0,
            radius: 12.into(),
        },
        ..Default::default()
    })
    .into()
}
