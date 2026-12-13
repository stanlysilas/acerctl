mod wayland;
mod x11;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use tokio::sync::oneshot;

use crate::libacercontrol::dbus::AcerControlDBus;

type Rgb = (u8, u8, u8);
type Sample = Arc<Mutex<Option<Result<Rgb>>>>;

const SAMPLE_INTERVAL: Duration = Duration::from_millis(250);
const REFRESH_INTERVAL: Duration = Duration::from_secs(2);

pub struct DisplaySync {
    sample: Sample,
    _stop: oneshot::Sender<()>,
    output: Option<KeyboardOutput>,
    raw_color: Option<Rgb>,
    saturation_offset: i16,
}

struct KeyboardOutput {
    bus: AcerControlDBus,
    color: Rgb,
    last_write: Instant,
}

impl DisplaySync {
    pub fn start() -> Result<Self> {
        let (stop, stopped) = oneshot::channel();
        let sample = Sample::default();
        let worker_sample = Arc::clone(&sample);
        let is_wayland = match std::env::var("XDG_SESSION_TYPE").as_deref() {
            Ok("wayland") => true,
            Ok("x11") => false,
            _ => std::env::var_os("WAYLAND_DISPLAY").is_some(),
        };
        std::thread::Builder::new()
            .name("display-sync".into())
            .spawn(move || {
                let result = if is_wayland {
                    wayland::capture(&worker_sample, stopped)
                } else {
                    x11::capture(&worker_sample, stopped)
                };
                if let Err(error) = result {
                    publish(&worker_sample, Err(error));
                }
            })
            .context("Could not start display capture")?;

        Ok(Self {
            sample,
            _stop: stop,
            output: None,
            raw_color: None,
            saturation_offset: 0,
        })
    }

    pub fn update_keyboard(&mut self, saturation_offset: i16) -> Result<(), String> {
        let sample = self.sample.lock().unwrap().take();
        let sample = sample.transpose().map_err(|error| format!("{error:#}"))?;
        if sample.is_some() {
            self.raw_color = sample;
        }
        self.saturation_offset = saturation_offset.clamp(-100, 100);
        let color = self
            .raw_color
            .map(|color| adjust_saturation(color, self.saturation_offset));

        if let Some(output) = &mut self.output {
            // Saving a brightness change can restore the static color, including from the tray.
            if color.is_some_and(|color| color != output.color)
                || output.last_write.elapsed() >= REFRESH_INTERVAL
            {
                let color = color.unwrap_or(output.color);
                output.write_color(color)?;
            }
        } else if let Some(color) = color {
            let bus = AcerControlDBus::new()?;
            bus.stop_animation()?;
            let (r, g, b) = color;
            bus.set_keyboard_color_transient(r, g, b)?;
            self.output = Some(KeyboardOutput {
                bus,
                color,
                last_write: Instant::now(),
            });
        }
        Ok(())
    }

    pub fn color(&self) -> Option<Rgb> {
        self.output.as_ref().map(|output| output.color)
    }

    pub fn reapply_color(&mut self) -> Result<(), String> {
        if let Some(output) = &mut self.output {
            output.write_color(output.color)?;
        }
        Ok(())
    }
}

impl KeyboardOutput {
    fn write_color(&mut self, (r, g, b): Rgb) -> Result<(), String> {
        self.bus.set_keyboard_color_transient(r, g, b)?;
        self.color = (r, g, b);
        self.last_write = Instant::now();
        Ok(())
    }
}

impl Drop for KeyboardOutput {
    fn drop(&mut self) {
        let result = self
            .bus
            .keyboard_color()
            .and_then(|(r, g, b)| self.bus.set_keyboard_color_transient(r, g, b));
        if let Err(error) = result {
            log::warn!("Could not restore the keyboard color after display sync: {error}");
        }
    }
}

fn publish(sample: &Sample, result: Result<Rgb>) {
    *sample.lock().unwrap() = Some(result);
}

fn sample_positions(length: usize) -> impl Iterator<Item = usize> {
    let count = length.min(16);
    (0..count).map(move |index| (2 * index + 1) * length / (2 * count))
}

#[derive(Default)]
struct ColorAverage {
    channels: [u32; 3],
    count: u32,
}

impl ColorAverage {
    fn add(&mut self, (r, g, b): Rgb) {
        for (sum, value) in self.channels.iter_mut().zip([r, g, b]) {
            *sum += u32::from(value);
        }
        self.count += 1;
    }

    fn rgb(&self) -> Option<Rgb> {
        if self.count == 0 {
            return None;
        }
        let [r, g, b] = self
            .channels
            .map(|sum| ((sum + self.count / 2) / self.count) as u8);
        Some((r, g, b))
    }
}

fn adjust_saturation((red, green, blue): Rgb, offset: i16) -> Rgb {
    if offset == 0 {
        return (red, green, blue);
    }

    let red = f32::from(red) / 255.0;
    let green = f32::from(green) / 255.0;
    let blue = f32::from(blue) / 255.0;
    let maximum = red.max(green).max(blue);
    let minimum = red.min(green).min(blue);
    let chroma = maximum - minimum;
    if chroma == 0.0 || maximum == 0.0 {
        return (
            (red * 255.0).round() as u8,
            (green * 255.0).round() as u8,
            (blue * 255.0).round() as u8,
        );
    }

    let hue = if maximum == red {
        60.0 * ((green - blue) / chroma).rem_euclid(6.0)
    } else if maximum == green {
        60.0 * ((blue - red) / chroma + 2.0)
    } else {
        60.0 * ((red - green) / chroma + 4.0)
    };
    let saturation = ((maximum - minimum) / maximum + f32::from(offset.clamp(-100, 100)) / 100.0)
        .clamp(0.0, 1.0);
    let chroma = maximum * saturation;
    let section = hue / 60.0;
    let secondary = chroma * (1.0 - (section.rem_euclid(2.0) - 1.0).abs());
    let (adjusted_red, adjusted_green, adjusted_blue) = match section as u8 {
        0 => (chroma, secondary, 0.0),
        1 => (secondary, chroma, 0.0),
        2 => (0.0, chroma, secondary),
        3 => (0.0, secondary, chroma),
        4 => (secondary, 0.0, chroma),
        _ => (chroma, 0.0, secondary),
    };
    let value_offset = maximum - chroma;
    (
        ((adjusted_red + value_offset) * 255.0).round() as u8,
        ((adjusted_green + value_offset) * 255.0).round() as u8,
        ((adjusted_blue + value_offset) * 255.0).round() as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    use x11rb::connection::Connection;
    use x11rb::image::PixelLayout;
    use x11rb::protocol::xproto::{ChangeWindowAttributesAux, ConnectionExt as _};

    #[derive(Default)]
    struct MockKeyboard {
        writes: Arc<Mutex<Vec<Rgb>>>,
    }

    #[zbus::interface(name = "io.github.stanlysilas.AcerControl")]
    impl MockKeyboard {
        fn stop_animation(&self) {}

        fn get_keyboard_color(&self) -> Rgb {
            (16, 32, 64)
        }

        fn set_keyboard_color_transient(&self, r: u8, g: u8, b: u8) {
            self.writes.lock().unwrap().push((r, g, b));
        }
    }

    #[test]
    #[ignore = "requires Xvfb and a private D-Bus session"]
    fn follows_x11_colors_and_restores_the_saved_color() {
        let keyboard = MockKeyboard::default();
        let writes = Arc::clone(&keyboard.writes);
        let _bus = zbus::blocking::connection::Builder::session()
            .unwrap()
            .name("io.github.stanlysilas.AcerControl")
            .unwrap()
            .serve_at("/io/github/stanlysilas/AcerControl", keyboard)
            .unwrap()
            .build()
            .unwrap();
        let (conn, screen_index) = x11rb::connect(None).unwrap();
        let screen = &conn.setup().roots[screen_index];
        let visual = screen
            .allowed_depths
            .iter()
            .flat_map(|depth| &depth.visuals)
            .find(|visual| visual.visual_id == screen.root_visual)
            .unwrap();
        let layout = PixelLayout::from_visual_type(*visual).unwrap();
        let mut sync = DisplaySync::start().unwrap();

        for (r, g, b) in [(255, 0, 0), (0, 0, 255)] {
            let pixel = layout.encode((u16::from(r) * 257, u16::from(g) * 257, u16::from(b) * 257));
            conn.change_window_attributes(
                screen.root,
                &ChangeWindowAttributesAux::new().background_pixel(pixel),
            )
            .unwrap()
            .check()
            .unwrap();
            conn.clear_area(false, screen.root, 0, 0, 0, 0)
                .unwrap()
                .check()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(3);
            while sync.color() != Some((r, g, b)) {
                assert!(Instant::now() < deadline, "display sample timed out");
                sync.update_keyboard(0).unwrap();
                std::thread::sleep(Duration::from_millis(25));
            }
            assert_eq!(writes.lock().unwrap().last(), Some(&(r, g, b)));
        }
        drop(sync);
        assert_eq!(writes.lock().unwrap().last(), Some(&(16, 32, 64)));
    }
}
