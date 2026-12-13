use std::collections::VecDeque;

use iced::widget::canvas::Action;
use iced::widget::canvas::Event;
use iced::widget::canvas::{self, Frame, Path, Stroke};
use iced::{Color, Point, Rectangle, Renderer, Theme, mouse};

use super::theme;

use super::ChartMode;
use super::state::DashboardSample;

pub(super) struct FanCurveGraph {
    pub(super) points: [u8; 4],
    pub(super) color: Color,
    pub(super) enabled: bool,
}
impl<Message> canvas::Program<Message> for FanCurveGraph {
    type State = ();
    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let left = 42.0;
        let right = (bounds.width - 10.0).max(left + 1.0);
        let top = 12.0;
        let bottom = (bounds.height - 28.0).max(top + 1.0);
        let color = if self.enabled {
            self.color
        } else {
            theme::muted(theme)
        };
        let grid = theme::secondary(theme);
        for duty in [0, 50, 100] {
            let y = bottom - (bottom - top) * duty as f32 / 100.0;
            frame.stroke(
                &Path::line(Point::new(left, y), Point::new(right, y)),
                Stroke::default().with_color(grid).with_width(1.0),
            );
            frame.fill_text(canvas::Text {
                content: format!("{duty}%"),
                position: Point::new(0.0, y - 6.0),
                max_width: left - 4.0,
                color: theme::muted(theme),
                size: 10.0.into(),
                ..Default::default()
            });
        }
        for temperature in [30, 65, 100] {
            let x = left + (right - left) * (temperature - 30) as f32 / 70.0;
            frame.stroke(
                &Path::line(Point::new(x, top), Point::new(x, bottom)),
                Stroke::default().with_color(grid).with_width(1.0),
            );
            frame.fill_text(canvas::Text {
                content: temperature.to_string(),
                position: Point::new(x - 8.0, bottom + 7.0),
                max_width: 24.0,
                color: theme::muted(theme),
                size: 10.0.into(),
                ..Default::default()
            });
        }
        let to_point = |temperature: u8, duty: u8| {
            Point::new(
                left + (right - left) * (temperature.saturating_sub(30)) as f32 / 70.0,
                bottom - (bottom - top) * duty as f32 / 100.0,
            )
        };
        let points = [
            Point::new(left, bottom),
            to_point(self.points[0], self.points[1]),
            to_point(self.points[2], self.points[3]),
            Point::new(right, top),
        ];
        let path = Path::new(|builder| {
            builder.move_to(points[0]);
            for point in &points[1..] {
                builder.line_to(*point);
            }
        });
        frame.stroke(&path, Stroke::default().with_color(color).with_width(2.5));
        for (index, point) in points.iter().enumerate().skip(1).take(2) {
            frame.fill(&Path::circle(*point, 5.0), color);
            frame.stroke(
                &Path::circle(*point, 5.0),
                Stroke::default()
                    .with_color(theme::text(theme))
                    .with_width(1.0),
            );
            let label_width = 22.0;
            let label_height = 16.0;
            let label_x = if point.x + 7.0 + label_width > right {
                point.x - label_width - 7.0
            } else {
                point.x + 7.0
            };
            let label_y = (point.y - label_height - 3.0)
                .clamp(2.0, (bounds.height - label_height - 2.0).max(2.0));
            let label_background = Path::rounded_rectangle(
                Point::new(label_x, label_y),
                iced::Size::new(label_width, label_height),
                iced::border::Radius::new(4.0),
            );
            frame.fill(&label_background, theme::surface(theme));
            frame.stroke(
                &label_background,
                Stroke::default()
                    .with_color(theme::border(theme))
                    .with_width(1.0),
            );
            frame.fill_text(canvas::Text {
                content: format!("P{index}"),
                position: Point::new(label_x + 4.0, label_y + 2.0),
                color: theme::text(theme),
                size: 10.0.into(),
                ..Default::default()
            });
        }
        vec![frame.into_geometry()]
    }
}

pub(super) fn format_rpm(rpm: i32) -> String {
    format!("{} rpm", format_number(rpm))
}

pub(super) fn spark_values(
    samples: &VecDeque<DashboardSample>,
    mode: ChartMode,
    cpu: bool,
) -> Vec<Option<i32>> {
    samples
        .iter()
        .map(|sample| match (mode, cpu) {
            (ChartMode::Temperature, true) => sample.cpu_temp,
            (ChartMode::Temperature, false) => sample.gpu_temp,
            (ChartMode::Fans, true) => sample.cpu_fan,
            (ChartMode::Fans, false) => sample.gpu_fan,
        })
        .collect()
}

pub(super) struct Sparkline {
    pub(super) values: Vec<Option<i32>>,
    pub(super) color: Color,
}
impl<Message> canvas::Program<Message> for Sparkline {
    type State = ();
    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let points = chart_points(&self.values, bounds.width, bounds.height, 3.0);
        draw_series(&mut frame, &points, self.color, 1.5);
        vec![frame.into_geometry()]
    }
}

pub(super) struct HistoryChart {
    pub(super) samples: Vec<DashboardSample>,
    pub(super) mode: ChartMode,
    pub(super) cpu_color: Color,
    pub(super) gpu_color: Color,
}
impl<Message> canvas::Program<Message> for HistoryChart {
    type State = ();
    fn update(
        &self,
        _state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. })
                if cursor.position_over(bounds).is_some() =>
            {
                Some(Action::request_redraw())
            }
            Event::Mouse(mouse::Event::CursorLeft) => Some(Action::request_redraw()),
            _ => None,
        }
    }
    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let left = if self.mode == ChartMode::Temperature {
            38.0
        } else {
            68.0
        };
        let right = (bounds.width - 8.0).max(left + 1.0);
        let top = 12.0;
        let bottom = (bounds.height - 14.0).max(top + 1.0);
        for fraction in [0.12, 0.50, 0.88] {
            let y = top + (bottom - top) * fraction;
            frame.stroke(
                &Path::line(Point::new(left, y), Point::new(right, y)),
                Stroke::default()
                    .with_color(theme::secondary(theme))
                    .with_width(1.0),
            );
        }
        let (cpu, gpu) = match self.mode {
            ChartMode::Temperature => (
                self.samples.iter().map(|s| s.cpu_temp).collect::<Vec<_>>(),
                self.samples.iter().map(|s| s.gpu_temp).collect::<Vec<_>>(),
            ),
            ChartMode::Fans => (
                self.samples.iter().map(|s| s.cpu_fan).collect::<Vec<_>>(),
                self.samples.iter().map(|s| s.gpu_fan).collect::<Vec<_>>(),
            ),
        };
        let mut all = cpu.iter().chain(gpu.iter()).filter_map(|value| *value);
        let first = all.next();
        let (mut minimum, mut maximum) = first
            .map(|first| {
                all.fold((first, first), |(low, high), value| {
                    (low.min(value), high.max(value))
                })
            })
            .unwrap_or((0, 100));
        if minimum == maximum {
            minimum -= 1;
            maximum += 1;
        }
        let margin = if self.mode == ChartMode::Temperature {
            ((maximum - minimum) as f32 * 0.35).max(5.0)
        } else {
            ((maximum - minimum) as f32 * 0.25).max(250.0)
        };
        let minimum_f = minimum as f32 - margin;
        let maximum_f = maximum as f32 + margin;
        let cpu_points = chart_points_scaled(&cpu, left, top, right, bottom, minimum_f, maximum_f);
        let gpu_points = chart_points_scaled(&gpu, left, top, right, bottom, minimum_f, maximum_f);
        draw_series(&mut frame, &cpu_points, self.cpu_color, 2.0);
        draw_series(&mut frame, &gpu_points, self.gpu_color, 2.0);
        if let Some(position) = cursor.position_in(bounds) {
            if position.x >= left && position.x <= right {
                let index = (((position.x - left) / (right - left))
                    * self.samples.len().saturating_sub(1) as f32)
                    .round() as usize;
                if let Some(sample) = self.samples.get(index) {
                    let elapsed = self
                        .samples
                        .last()
                        .map(|last| last.sampled_at.duration_since(sample.sampled_at).as_secs());
                    let time = elapsed
                        .map(|seconds| format!("-{seconds}s"))
                        .unwrap_or_else(|| "Now".into());
                    let (cpu_v, gpu_v, heading) = match self.mode {
                        ChartMode::Temperature => (
                            sample
                                .cpu_temp
                                .map(|v| format!("{v}°C"))
                                .unwrap_or_else(|| "—".into()),
                            sample
                                .gpu_temp
                                .map(|v| format!("{v}°C"))
                                .unwrap_or_else(|| "—".into()),
                            "Temperature",
                        ),
                        ChartMode::Fans => (
                            sample.cpu_fan.map(format_rpm).unwrap_or_else(|| "—".into()),
                            sample.gpu_fan.map(format_rpm).unwrap_or_else(|| "—".into()),
                            "Fan speed",
                        ),
                    };
                    let card_w = 168.0;
                    let card_h = 62.0;
                    let marker_x = left
                        + (right - left) * index as f32
                            / self.samples.len().saturating_sub(1).max(1) as f32;
                    let mut card_x = marker_x + 12.0;
                    if card_x + card_w > right - 2.0 {
                        card_x = marker_x - card_w - 12.0;
                    }
                    card_x = card_x.clamp(4.0, (bounds.width - card_w - 4.0).max(4.0));
                    let card = Path::rounded_rectangle(
                        Point::new(card_x, top),
                        iced::Size::new(card_w, card_h),
                        iced::border::Radius::new(8.0),
                    );
                    frame.fill(&card, theme::surface(theme));
                    frame.stroke(
                        &card,
                        Stroke::default()
                            .with_color(theme::border(theme))
                            .with_width(1.0),
                    );
                    frame.fill_text(canvas::Text {
                        content: format!("{heading} · {time}"),
                        position: Point::new(card_x + 10.0, top + 8.0),
                        color: theme::muted(theme),
                        size: 11.0.into(),
                        ..Default::default()
                    });
                    frame.fill_text(canvas::Text {
                        content: format!("Processor  {cpu_v}"),
                        position: Point::new(card_x + 10.0, top + 24.0),
                        color: self.cpu_color,
                        size: 12.0.into(),
                        ..Default::default()
                    });
                    frame.fill_text(canvas::Text {
                        content: format!("Graphics processor  {gpu_v}"),
                        position: Point::new(card_x + 10.0, top + 40.0),
                        color: self.gpu_color,
                        size: 12.0.into(),
                        ..Default::default()
                    });
                    let x = left
                        + (right - left) * index as f32
                            / self.samples.len().saturating_sub(1).max(1) as f32;
                    frame.stroke(
                        &Path::line(Point::new(x, top), Point::new(x, bottom)),
                        Stroke::default()
                            .with_color(theme::text(theme))
                            .with_width(0.8),
                    );
                }
            }
        }
        for (value, color) in [
            cpu_points.last().map(|p| *p).zip(Some(self.cpu_color)),
            gpu_points.last().map(|p| *p).zip(Some(self.gpu_color)),
        ]
        .into_iter()
        .flatten()
        {
            frame.fill(&Path::circle(value, 3.5), color);
        }
        let unit = if self.mode == ChartMode::Temperature {
            "°C"
        } else {
            "rpm"
        };
        for fraction in [0.12, 0.50, 0.88] {
            let value = maximum_f - (maximum_f - minimum_f) * fraction;
            let label = if self.mode == ChartMode::Fans {
                format_number(value.round() as i32)
            } else {
                format!("{value:.0} {unit}")
            };
            frame.fill_text(canvas::Text {
                content: label,
                position: Point::new(0.0, top + (bottom - top) * fraction - 6.0),
                max_width: left - 3.0,
                color: theme::muted(theme),
                size: 10.0.into(),
                ..Default::default()
            });
        }
        vec![frame.into_geometry()]
    }
    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}

pub(super) fn chart_points(
    values: &[Option<i32>],
    width: f32,
    height: f32,
    padding: f32,
) -> Vec<Point> {
    if values.is_empty() {
        return Vec::new();
    }
    let valid = values.iter().filter_map(|value| *value).collect::<Vec<_>>();
    if valid.is_empty() {
        return Vec::new();
    }
    let min = *valid.iter().min().unwrap() as f32;
    let max = *valid.iter().max().unwrap() as f32;
    let range = (max - min).max(1.0);
    chart_points_scaled(
        values,
        padding,
        padding,
        (width - padding).max(padding + 1.0),
        (height - padding).max(padding + 1.0),
        min - range * 0.2,
        max + range * 0.2,
    )
}

pub(super) fn chart_points_scaled(
    values: &[Option<i32>],
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    minimum: f32,
    maximum: f32,
) -> Vec<Point> {
    let denominator = values.len().saturating_sub(1).max(1) as f32;
    values
        .iter()
        .enumerate()
        .filter_map(|(index, value)| {
            value.map(|value| {
                Point::new(
                    left + (right - left) * index as f32 / denominator,
                    bottom
                        - (bottom - top) * (value as f32 - minimum) / (maximum - minimum).max(1.0),
                )
            })
        })
        .collect()
}

pub(super) fn draw_series(frame: &mut Frame<Renderer>, points: &[Point], color: Color, width: f32) {
    if points.len() > 1 {
        let path = Path::new(|builder| {
            builder.move_to(points[0]);
            for point in &points[1..] {
                builder.line_to(*point);
            }
        });
        frame.stroke(&path, Stroke::default().with_color(color).with_width(width));
    } else if let Some(point) = points.first() {
        frame.fill(&Path::circle(*point, width + 0.5), color);
    }
}

pub(super) fn format_number(value: i32) -> String {
    let raw = value.to_string();
    let (sign, digits) = raw
        .strip_prefix('-')
        .map(|digits| ("-", digits))
        .unwrap_or(("", raw.as_str()));
    let mut formatted = String::with_capacity(raw.len() + raw.len() / 3);
    formatted.push_str(sign);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            formatted.push(',');
        }
        formatted.push(digit);
    }
    formatted
}
