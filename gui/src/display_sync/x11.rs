use anyhow::{Context, Result};
use tokio::sync::oneshot;
use x11rb::connection::Connection;
use x11rb::image::{Image, PixelLayout};
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::{self, ConnectionExt as _, ImageFormat};

use super::{ColorAverage, Rgb, SAMPLE_INTERVAL, Sample, publish, sample_positions};

pub(super) fn capture(sample: &Sample, mut stopped: oneshot::Receiver<()>) -> Result<()> {
    let (connection, screen_index) = x11rb::connect(None).context("Could not connect to X11")?;
    let screen = &connection.setup().roots[screen_index];
    let visual = screen
        .allowed_depths
        .iter()
        .flat_map(|depth| &depth.visuals)
        .find(|visual| visual.visual_id == screen.root_visual)
        .context("Could not read the X11 screen's color format")?;
    let layout = PixelLayout::from_visual_type(*visual).context("Unsupported X11 color format")?;

    while matches!(stopped.try_recv(), Err(oneshot::error::TryRecvError::Empty)) {
        let color = sample_screen(&connection, screen.root, layout)?;
        publish(sample, Ok(color));
        std::thread::sleep(SAMPLE_INTERVAL);
    }
    Ok(())
}

fn sample_screen(connection: &impl Connection, root: u32, layout: PixelLayout) -> Result<Rgb> {
    let monitors = connection
        .randr_get_monitors(root, true)
        .ok()
        .and_then(|request| request.reply().ok());
    let monitor = monitors.as_ref().and_then(|reply| {
        reply
            .monitors
            .iter()
            .find(|monitor| monitor.primary)
            .or_else(|| reply.monitors.first())
    });
    let (x, y, width, height) = if let Some(monitor) = monitor {
        (monitor.x, monitor.y, monitor.width, monitor.height)
    } else {
        let root = connection.get_geometry(root)?.reply()?;
        (0, 0, root.width, root.height)
    };

    // Read one scanline per sample row to avoid transferring an entire screenshot.
    let rows = sample_positions(usize::from(height))
        .map(|row| {
            let y = i16::try_from(i32::from(y) + row as i32)?;
            Ok(xproto::get_image(
                connection,
                ImageFormat::Z_PIXMAP,
                root,
                x,
                y,
                width,
                1,
                u32::MAX,
            )?)
        })
        .collect::<Result<Vec<_>>>()?;
    let mut average = ColorAverage::default();
    for row in rows {
        let image = Image::get_from_reply(connection.setup(), width, 1, row.reply()?)?;
        for x in sample_positions(usize::from(width)) {
            let (r, g, b) = layout.decode(image.get_pixel(x as u16, 0));
            average.add(((r >> 8) as u8, (g >> 8) as u8, (b >> 8) as u8));
        }
    }
    average
        .rgb()
        .context("The X11 display has no pixels to sample")
}
