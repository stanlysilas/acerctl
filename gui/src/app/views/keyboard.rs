use iced::widget::{checkbox, column, container, pick_list, row, slider, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Fill, Length};

use crate::components;

use super::super::color::to_u8;
use super::super::keyboard::keyboard_card;
use super::super::theme;
use super::super::widgets::{color_slider, palette_swatches, panel, primary_slider_style};
use super::super::{ControlCenter, Message, TimeoutChoice};

impl ControlCenter {
    pub(super) fn keyboard_view(&self) -> Element<'_, Message> {
        use components::AnimationMode::{
            Breathing, Flash, Off, PaletteSequence, Rainbow, Random, Thunder,
        };

        if !self.hardware_capabilities.rgb_keyboard {
            return panel(column![
                components::section_title("Keyboard lighting"),
                components::section_hint(
                    "AcerCtl did not find a compatible keyboard-lighting interface on this device."
                ),
                components::section_hint(
                    "Lighting controls appear only when AcerCtl has a supported implementation for this model."
                ),
            ])
            .into();
        }

        if !self.hardware_capabilities.rgb_keyboard {
            return panel(column![
                components::section_title("Keyboard lighting"),
                components::section_hint(
                    "AcerCtl did not find a compatible keyboard-lighting interface on this device."
                ),
                components::section_hint(
                    "Lighting controls appear only when AcerCtl has a supported implementation for this model."
                ),
            ])
            .into();
        }

        let display_color = self.display_sync_color;
        let display_sync_active = self.effect_mode == crate::keyboard_effect::Mode::DisplaySync;
        let rainbow_active = self.effect_mode == crate::keyboard_effect::Mode::Rainbow;
        let breathing_active = self.effect_mode == crate::keyboard_effect::Mode::Breathing;
        let flash_active = self.effect_mode == crate::keyboard_effect::Mode::Flash;
        let random_active = self.effect_mode == crate::keyboard_effect::Mode::Random;
        let thunder_active = self.effect_mode == crate::keyboard_effect::Mode::Thunder;
        let palette_active = self.effect_mode == crate::keyboard_effect::Mode::PaletteSequence;
        let timeout_options = vec![
            TimeoutChoice::Off,
            TimeoutChoice::Seconds(5),
            TimeoutChoice::Seconds(10),
            TimeoutChoice::Seconds(15),
            TimeoutChoice::Seconds(20),
            TimeoutChoice::Seconds(25),
            TimeoutChoice::Seconds(30),
        ];
        let selected_timeout = if self.idle_timeout_seconds == 0 {
            TimeoutChoice::Off
        } else {
            TimeoutChoice::Seconds(self.idle_timeout_seconds)
        };
        // let timeout_status = self
        //     .idle_controller
        //     .as_ref()
        //     .map(|c| c.status())
        //     .unwrap_or_else(|| {
        //         if self.idle_timeout_seconds > 0 {
        //             "Inactivity dimming runs in the background service".to_owned()
        //         } else {
        //             "Idle dimming is off".to_owned()
        //         }
        //     });
        let mut color_controls_content = column![
            components::section_title("Backlight & color"),
            row![
                components::field_label("Brightness").width(100),
                slider(0..=255, self.brightness, Message::BrightnessChanged)
                    .width(Fill)
                    .style(primary_slider_style),
                text(format!("{} / 255", self.brightness)).width(70)
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ]
        .spacing(12);
        if self.hardware_capabilities.keyboard_rgb_zones == 3 {
            if display_sync_active
                || breathing_active
                || rainbow_active
                || flash_active
                || random_active
                || thunder_active
                || palette_active
            {
                color_controls_content = color_controls_content.push(components::section_hint(
                    "Turn keyboard effects off to edit each zone independently.",
                ));
            } else {
                let mut zones = row![components::choice_button(
                    "All zones",
                    self.selected_keyboard_zone.is_none(),
                    Message::SelectKeyboardZone(None),
                )]
                .spacing(8);
                for (index, label) in ["Left", "Center", "Right"].iter().enumerate() {
                    zones = zones.push(components::choice_button(
                        *label,
                        self.selected_keyboard_zone == Some(index),
                        Message::SelectKeyboardZone(Some(index)),
                    ));
                }
                color_controls_content = color_controls_content.push(
                    column![
                        components::field_label("RGB zones"),
                        zones.wrap(),
                        components::section_hint(
                            "Choose a zone, then edit its color. All zones applies one color everywhere.",
                        ),
                    ]
                    .spacing(8),
                );
            }
        }
        color_controls_content =
            color_controls_content.push(text("Keyboard color").size(13).style(theme::text_style));
        color_controls_content = color_controls_content.push(
            row![
                column![
                    color_slider("Red", to_u8(self.color.r), Message::RedChanged),
                    color_slider("Green", to_u8(self.color.g), Message::GreenChanged),
                    color_slider("Blue", to_u8(self.color.b), Message::BlueChanged)
                ]
                .spacing(8)
                .width(Length::FillPortion(3)),
                column![
                    text("Hex color").size(11).style(theme::muted_text_style),
                    text_input("#rrggbb", &self.hex_color)
                        .on_input(Message::HexColorChanged)
                        .size(13)
                        .padding([7, 9])
                        .style(components::rounded_text_input_style)
                        .width(Fill),
                    row![
                        container(text(" "))
                            .width(20)
                            .height(20)
                            .style(move |theme| {
                                container::Style {
                                    background: Some(Background::Color(self.color)),
                                    border: Border {
                                        color: theme::text(theme),
                                        width: 1.0,
                                        radius: 5.into(),
                                    },
                                    ..Default::default()
                                }
                            }),
                        text("Enter 6-digit hex")
                            .size(11)
                            .style(theme::muted_text_style)
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center)
                ]
                .spacing(8)
                .width(Length::FillPortion(1))
            ]
            .spacing(20)
            .align_y(Alignment::Center),
        );
        color_controls_content = color_controls_content.push(
            text(format!(
                "Manual color · red {}, green {}, blue {} · brightness {}",
                to_u8(self.color.r),
                to_u8(self.color.g),
                to_u8(self.color.b),
                self.brightness
            ))
            .size(12)
            .style(theme::text_style),
        );
        color_controls_content = color_controls_content
            .push(components::section_hint("Quick palette"))
            .push(palette_swatches(self.color));
        let color_controls = panel(color_controls_content);
        let mut effect_buttons = row![components::effect_choice_button(
            "Off",
            self.effect_mode == crate::keyboard_effect::Mode::Off && self.animation_mode == Off,
            Message::SetAnimation(Off)
        )]
        .spacing(10);
        effect_buttons = effect_buttons.push(components::effect_choice_button(
            "Breathing",
            breathing_active
                || (self.effect_mode == crate::keyboard_effect::Mode::Off
                    && self.animation_mode == Breathing),
            Message::SetAnimation(Breathing),
        ));
        if self.hardware_capabilities.rgb_animations {
            effect_buttons = effect_buttons.push(components::effect_choice_button(
                "Rainbow",
                self.effect_mode == crate::keyboard_effect::Mode::Rainbow
                    && self.animation_mode == Rainbow,
                Message::SetAnimation(Rainbow),
            ));
        }
        effect_buttons = effect_buttons
            .push(components::effect_choice_button(
                "Flash",
                flash_active,
                Message::SetAnimation(Flash),
            ))
            .push(components::effect_choice_button(
                "Random",
                random_active,
                Message::SetAnimation(Random),
            ))
            .push(components::effect_choice_button(
                "Thunder",
                thunder_active,
                Message::SetAnimation(Thunder),
            ))
            .push(components::effect_choice_button(
                "Color sequence",
                palette_active,
                Message::SetAnimation(PaletteSequence),
            ));
        if palette_active {
            effect_buttons = effect_buttons.push(components::effect_choice_button(
                "Edit sequence",
                false,
                Message::OpenPaletteEditor,
            ));
        }
        let mut effects = column![
            components::section_title("Keyboard effects"),
            effect_buttons
                .push(components::effect_choice_button(
                    "Display sync",
                    display_sync_active,
                    Message::StartDisplaySync,
                ))
                .wrap(),
        ]
        .spacing(10);
        if self.hardware_capabilities.experimental_rgb_keyboard {
            effects = effects.push(components::section_hint(
                "Experimental / community-reported support. Some newer Acer keyboards accept lighting commands but do not visibly change.",
            ));
        }
        if let Some((r, g, b)) = display_color {
            effects = effects.push(
                text(format!("Display color #{r:02x}{g:02x}{b:02x}"))
                    .size(12)
                    .style(theme::text_style),
            );
        } else if display_sync_active {
            effects = effects.push(components::section_hint("Waiting for display capture…"));
        }
        if display_sync_active {
            effects = effects.push(
                column![
                    row![
                        components::section_title("Display sync saturation"),
                        iced::widget::Space::new().width(Fill),
                        components::compact_action_icon_button(
                            "rotate",
                            "Reset",
                            Some(Message::ResetDisplaySyncSaturation)
                        )
                    ]
                    .width(Fill)
                    .align_y(Alignment::Center),
                    row![
                        components::field_label("Offset"),
                        slider(
                            -100..=100,
                            self.display_sync_saturation,
                            Message::DisplaySyncSaturationChanged
                        )
                        .width(Fill)
                        .style(primary_slider_style),
                        text(format!("{:+}%", self.display_sync_saturation)).width(54)
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                    components::section_hint(
                        "0% leaves the captured screen colors unchanged. Raise the offset to make them more vivid, or lower it to make them less vivid."
                    ),
                ]
                .spacing(10),
            );
        }
        if rainbow_active {
            effects = effects.push(
                column![
                    row![
                        components::section_title("Rainbow speed"),
                        iced::widget::Space::new().width(Fill),
                        components::compact_action_icon_button(
                            "rotate",
                            "Reset",
                            Some(Message::ResetRainbowSpeedOffset)
                        )
                    ]
                    .width(Fill)
                    .align_y(Alignment::Center),
                    row![
                        components::field_label("Offset"),
                        slider(
                            crate::keyboard_effect::RAINBOW_SPEED_OFFSET_MIN
                                ..=crate::keyboard_effect::RAINBOW_SPEED_OFFSET_MAX,
                            self.rainbow_speed_offset,
                            Message::RainbowSpeedOffsetChanged
                        )
                        .width(Fill)
                        .style(primary_slider_style),
                        text(format!("{:+}%", self.rainbow_speed_offset)).width(54)
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                    components::section_hint(
                        "0% uses the default cycle speed. Negative values slow it to half speed; positive values can double it."
                    ),
                ]
                .spacing(10),
            );
        }
        if breathing_active {
            effects = effects.push(
                column![
                    row![
                        components::section_title("Breathing speed"),
                        iced::widget::Space::new().width(Fill),
                        components::compact_action_icon_button(
                            "rotate",
                            "Reset",
                            Some(Message::ResetBreathingSpeedOffset)
                        )
                    ]
                    .width(Fill)
                    .align_y(Alignment::Center),
                    row![
                        components::field_label("Offset"),
                        slider(
                            crate::keyboard_effect::BREATHING_SPEED_OFFSET_MIN
                                ..=crate::keyboard_effect::BREATHING_SPEED_OFFSET_MAX,
                            self.breathing_speed_offset,
                            Message::BreathingSpeedOffsetChanged
                        )
                        .width(Fill)
                        .style(primary_slider_style),
                        text(format!("{:+}%", self.breathing_speed_offset)).width(54)
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                    components::section_hint(
                        "0% uses the default fade speed. Negative values slow the fade; positive values speed it up.",
                    ),
                ]
                .spacing(10),
            );
        }
        if flash_active || random_active || thunder_active {
            effects = effects.push(
                column![
                    row![
                        components::section_title("Effect speed"),
                        iced::widget::Space::new().width(Fill),
                        components::compact_action_icon_button(
                            "rotate",
                            "Reset",
                            Some(Message::ResetEffectSpeedOffset)
                        )
                    ]
                    .width(Fill)
                    .align_y(Alignment::Center),
                    row![
                        components::field_label("Offset"),
                        slider(
                            crate::keyboard_effect::EFFECT_SPEED_OFFSET_MIN
                                ..=crate::keyboard_effect::EFFECT_SPEED_OFFSET_MAX,
                            self.effect_speed_offset,
                            Message::EffectSpeedOffsetChanged
                        )
                        .width(Fill)
                        .style(primary_slider_style),
                        text(format!("{:+}%", self.effect_speed_offset)).width(54)
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                    components::section_hint(
                        "0% uses the normal pace. Lower values slow the effect; higher values speed it up, up to twice as fast."
                    ),
                ]
                .spacing(10),
            );
        }
        if thunder_active {
            effects = effects.push(
                column![
                    row![
                        components::section_title("Thunder peak brightness"),
                        text(format!("{}%", self.thunder_peak_brightness)).width(48)
                    ]
                    .width(Fill)
                    .align_y(Alignment::Center),
                    slider(
                        crate::keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MIN
                            ..=crate::keyboard_effect::THUNDER_PEAK_BRIGHTNESS_MAX,
                        self.thunder_peak_brightness,
                        Message::ThunderPeakBrightnessChanged
                    )
                    .width(Fill)
                    .style(primary_slider_style),
                    components::section_hint(
                        "Each burst chooses a random brightness up to this limit, then fades out."
                    ),
                ]
                .spacing(8),
            );
        }
        if palette_active {
            effects = effects.push(components::section_hint(
                "Edit the sequence to choose up to seven colors, a supported pattern, and the duration of each color step.",
            ));
        }
        let animation = panel(effects);
        let inactivity = panel(
            column![
                components::section_title("Fade after inactivity"),
                row![
                    components::field_label("Turn off after"),
                    pick_list(
                        timeout_options,
                        Some(selected_timeout),
                        Message::TimeoutChanged
                    )
                    .padding([7, 12])
                    .menu_window_padding(8)
                    .text_size(12)
                    .width(Length::Fixed(120.0))
                    .style(components::compact_pick_list_style)
                    .menu_style(components::compact_pick_list_menu_style)
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                checkbox(self.keep_off_after_timeout)
                    .label("Keep RGB off after timeout")
                    .size(14)
                    .style(components::primary_checkbox_style)
                    .on_toggle(Message::KeepOffAfterTimeoutChanged),
                text("When enabled, activity will not turn the keyboard back on. Turn this off to restore lighting.")
                    .size(12)
                    .style(theme::muted_text_style),
                // text(timeout_status).size(12).color(MUTED)
            ]
            .spacing(10),
        );
        let content = column![
            keyboard_card(
                display_color.map_or(self.color, |(r, g, b)| iced::Color::from_rgb8(r, g, b)),
                self.brightness,
                self.rainbow_started,
                self.rainbow_speed_offset
            ),
            color_controls,
            animation
        ]
        .spacing(14);
        content.push(inactivity).width(Fill).into()
    }

    pub(super) fn palette_editor_view(&self) -> Element<'_, Message> {
        let mut point_rows = column![].spacing(10);
        for index in 0..usize::from(self.palette_settings.count) {
            let point = self.palette_settings.points[index];
            point_rows = point_rows.push(
                row![
                    text(format!("Color {}", index + 1))
                        .size(12)
                        .style(theme::text_style)
                        .width(Length::Fixed(70.0)),
                    text_input("#rrggbb", &self.palette_color_text[index])
                        .on_input(move |value| Message::PalettePointColorChanged(index, value))
                        .size(12)
                        .padding([7, 9])
                        .style(components::rounded_text_input_style)
                        .width(Length::Fixed(120.0)),
                    components::field_label("Time").width(Length::Fixed(42.0)),
                    slider(
                        crate::keyboard_effect::PALETTE_DURATION_MIN_SECONDS
                            ..=crate::keyboard_effect::PALETTE_DURATION_MAX_SECONDS,
                        point.duration_seconds,
                        move |value| Message::PalettePointDurationChanged(index, value)
                    )
                    .width(Fill)
                    .style(primary_slider_style),
                    text(format!("{} s", point.duration_seconds)).width(42)
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            );
        }

        let can_add =
            usize::from(self.palette_settings.count) < crate::keyboard_effect::PALETTE_MAX_POINTS;
        let can_remove = self.palette_settings.count > 1;
        let mut point_actions = row![].spacing(8).align_y(Alignment::Center);
        if can_add {
            point_actions = point_actions.push(components::fitted_choice_button(
                "Add color",
                false,
                Message::AddPalettePoint,
            ));
        }
        if can_remove {
            point_actions = point_actions.push(components::fitted_choice_button(
                "Remove last",
                false,
                Message::RemovePalettePoint,
            ));
        }
        point_actions = point_actions.push(
            text(format!("{} of 7 colors", self.palette_settings.count))
                .size(11)
                .style(theme::muted_text_style),
        );
        let contents = column![
            row![
                column![
                    components::section_title("Color sequence"),
                    components::section_hint("Choose a pattern and up to seven color steps.")
                ]
                .spacing(5),
                iced::widget::Space::new().width(Fill),
                components::icon_only_action_button(
                    "xmark",
                    "Close",
                    Message::ClosePaletteEditor,
                )
            ]
            .width(Fill)
            .align_y(Alignment::Center),
            row![
                components::field_label("Pattern"),
                pick_list(
                    crate::keyboard_effect::PalettePattern::ALL.to_vec(),
                    Some(self.palette_settings.pattern),
                    Message::PalettePatternChanged
                )
                .padding([7, 12])
                .menu_window_padding(8)
                .text_size(12)
                .width(Length::Fixed(150.0))
                .style(components::compact_pick_list_style)
                .menu_style(components::compact_pick_list_menu_style)
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            point_rows,
            point_actions,
            components::section_hint(match self.palette_settings.pattern {
                crate::keyboard_effect::PalettePattern::Fade => {
                    "Each step fades to the next selected color over its time. One color stays static."
                }
                crate::keyboard_effect::PalettePattern::Breathing => {
                    "Each selected color completes one breathing cycle over its time, then advances. One color keeps breathing."
                }
                crate::keyboard_effect::PalettePattern::Flash => {
                    "Each selected color flashes on and off during its time, then advances. One color keeps flashing."
                }
            }),
            row![
                components::fitted_choice_button("Cancel", false, Message::ClosePaletteEditor),
                components::fitted_choice_button(
                    "Apply sequence",
                    true,
                    Message::ApplyPaletteSequence,
                )
            ]
            .spacing(8)
        ]
        .spacing(15)
        .width(Fill);

        let card = panel(contents)
            .width(Length::Fixed(720.0))
            .max_height(680.0);
        container(card)
            .width(Fill)
            .height(Fill)
            .center_x(Fill)
            .center_y(Fill)
            .style(|_| container::Style {
                background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.62))),
                ..Default::default()
            })
            .into()
    }
}
