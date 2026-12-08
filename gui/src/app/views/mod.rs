mod battery;
mod cooling;
mod dashboard;
mod keyboard;
mod maintainers;
mod placeholders;
mod settings;
mod system_controls;

use iced::widget::{button, column, container, row, rule, scrollable, text};
use iced::{Alignment, Background, Border, Color, Element, Fill, Length, Theme, Vector};

use iced_font_awesome::fa_icon_solid;

use crate::components::{self, PRIMARY_WHITE};

use super::theme::{APP_BG, BORDER, MUTED, SIDEBAR_BG, SURFACE, TEXT};
use super::widgets::{panel_style, sidebar_social_link};
use super::{ControlCenter, Message, Page};

impl ControlCenter {
    pub(crate) fn view(&self) -> Element<'_, Message> {
        let labels_visible = self.sidebar_width > 112.0;
        let brand_title = container(text("AcerCtl").size(22).color(PRIMARY_WHITE)).center_x(Fill);
        let toggle_icon = if self.sidebar_collapsed {
            "angles-right"
        } else {
            "angles-left"
        };
        let toggle = button(
            fa_icon_solid::<Theme>(toggle_icon)
                .size(14.0_f32)
                .color(MUTED),
        )
        .padding(8)
        .style(|_, status| button::Style {
            text_color: TEXT,
            background: Some(Background::Color(if status == button::Status::Hovered {
                SURFACE
            } else {
                Color::TRANSPARENT
            })),
            border: Border {
                color: BORDER,
                width: 1.0,
                radius: 7.into(),
            },
            ..Default::default()
        })
        .on_press(Message::ToggleSidebar);
        let toggle = iced::widget::tooltip(
            toggle,
            components::tooltip_label(if self.sidebar_collapsed {
                "Expand sidebar"
            } else {
                "Collapse sidebar"
            }),
            iced::widget::tooltip::Position::Right,
        );
        let brand: Element<'_, Message> = if labels_visible {
            row![brand_title, iced::widget::Space::new().width(Fill), toggle]
                .width(Fill)
                .align_y(Alignment::Center)
                .into()
        } else {
            container(toggle).width(Fill).center_x(Fill).into()
        };
        let section_label: Element<'_, Message> = iced::widget::Space::new().height(4).into();
        let navigation = column(Page::ALL.into_iter().map(|page| {
            components::sidebar_button(
                page.icon(),
                page.title(),
                self.page == page,
                !labels_visible,
                Message::Navigate(page),
            )
        }))
        .spacing(5);
        let version: Element<'_, Message> = if labels_visible {
            container(
                text(format!("Version {}", env!("CARGO_PKG_VERSION")))
                    .size(12)
                    .color(MUTED),
            )
            .width(Fill)
            .center_x(Fill)
            .into()
        } else {
            container(text(env!("CARGO_PKG_VERSION")).size(9).color(MUTED))
                .width(Fill)
                .center_x(Fill)
                .into()
        };
        let social_links = column![
            sidebar_social_link(
                "code-branch",
                "GitHub",
                "https://github.com/stanlysilas/acerctl",
                labels_visible
            ),
            sidebar_social_link(
                "users",
                "Discord",
                "https://discord.gg/4eE6hSPwXr",
                labels_visible
            ),
            sidebar_social_link(
                "globe",
                "Official Site",
                "https://acerctl.vercel.app",
                labels_visible
            ),
        ]
        .spacing(6)
        .width(Fill);
        let nav = column![
            brand,
            section_label,
            navigation,
            iced::widget::Space::new().height(Fill),
            rule::horizontal(1),
            social_links,
            version
        ]
        .spacing(12)
        .padding(if labels_visible { 16 } else { 10 })
        .height(Fill);
        let header = container(
            column![
                text(self.page.title()).size(23).color(TEXT),
                text(self.page.description()).size(12).color(MUTED)
            ]
            .spacing(4)
            .padding([18, 26]),
        )
        .width(Fill)
        .style(|_| panel_style(SIDEBAR_BG));
        let content = column![self.page_content()]
            .spacing(14)
            .width(Fill)
            .max_width(840);
        let content = scrollable(
            container(content)
                .width(Fill)
                .center_x(Fill)
                .padding(iced::Padding::default().top(20).bottom(28)),
        )
        .height(Fill)
        .width(Fill);
        let content = container(content)
            .width(Fill)
            .center_x(Fill)
            .padding([0, 20]);
        let body = column![header, content].spacing(0).height(Fill).width(Fill);
        let main = container(body)
            .height(Fill)
            .width(Fill)
            .style(|_| panel_style(APP_BG));
        let body: Element<'_, Message> = row![
            container(scrollable(nav).height(Fill))
                .width(Length::Fixed(self.sidebar_width))
                .height(Fill)
                .style(|_| panel_style(SIDEBAR_BG)),
            main
        ]
        .height(Fill)
        .width(Fill)
        .into();
        let update_notice = self.update_notice.as_ref().map(|release| {
            let popup = components::update_notice(&release.tag_name, release.html_url.clone());
            let progress = self.update_notice_animation.clamp(0.0, 1.0);
            (popup, progress)
        });
        let timed_notice = self.notice.as_ref().map(|(ok, message, _)| {
            let popup = components::notice(message, *ok);
            let progress = self.notice_animation.clamp(0.0, 1.0);
            (popup, progress)
        });
        match (update_notice, timed_notice) {
            (None, None) => body,
            (Some((popup, progress)), None) => iced::widget::stack![
                body,
                iced::widget::float(popup).translate(move |bounds, viewport| {
                    Vector::new(
                        viewport.width - bounds.width - 16.0,
                        110.0 - 72.0 * (1.0 - progress),
                    )
                }),
            ]
            .width(Fill)
            .height(Fill)
            .into(),
            (None, Some((popup, progress))) => iced::widget::stack![
                body,
                iced::widget::float(popup).translate(move |bounds, viewport| {
                    Vector::new(
                        viewport.width - bounds.width - 16.0,
                        110.0 - 72.0 * (1.0 - progress),
                    )
                }),
            ]
            .width(Fill)
            .height(Fill)
            .into(),
            (Some((update_popup, update_progress)), Some((popup, progress))) => {
                iced::widget::stack![
                    body,
                    iced::widget::float(update_popup).translate(move |bounds, viewport| {
                        Vector::new(
                            viewport.width - bounds.width - 16.0,
                            110.0 - 72.0 * (1.0 - update_progress),
                        )
                    }),
                    iced::widget::float(popup).translate(move |bounds, viewport| {
                        Vector::new(
                            viewport.width - bounds.width - 16.0,
                            164.0 - 72.0 * (1.0 - progress),
                        )
                    }),
                ]
                .width(Fill)
                .height(Fill)
                .into()
            }
        }
    }

    fn page_content(&self) -> Element<'_, Message> {
        match self.page {
            Page::Dashboard => self.dashboard_view(),
            Page::Cooling => self.cooling_view(),
            Page::Keyboard => self.keyboard_view(),
            Page::Performance => self.performance_view(),
            Page::Battery => self.battery_view(),
            Page::Settings => self.settings_view(),
            Page::System => self.system_controls_view(),
            Page::Maintainers => self.maintainers_view(),
        }
    }
}
