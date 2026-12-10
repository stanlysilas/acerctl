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
        })
    }

    pub fn update_keyboard(&mut self) -> Result<(), String> {
        let sample = self.sample.lock().unwrap().take();
        let sample = sample.transpose().map_err(|error| format!("{error:#}"))?;

        if let Some(output) = &mut self.output {
            let color = sample.unwrap_or(output.color);
            // Saving a brightness change can restore the static color, including from the tray.
            if color != output.color || output.last_write.elapsed() >= REFRESH_INTERVAL {
                output.write_color(color)?;
            }
        } else if let Some(color) = sample {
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
                sync.update_keyboard().unwrap();
                std::thread::sleep(Duration::from_millis(25));
            }
            assert_eq!(writes.lock().unwrap().last(), Some(&(r, g, b)));
        }
        drop(sync);
        assert_eq!(writes.lock().unwrap().last(), Some(&(16, 32, 64)));
    }
}
