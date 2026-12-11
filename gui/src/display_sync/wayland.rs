use std::cell::Cell;
use std::io::Cursor;
use std::os::fd::OwnedFd;
use std::rc::Rc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use ashpd::desktop::PersistMode;
use ashpd::desktop::screencast::{CursorMode, Screencast, SourceType};
use pipewire as pw;
use pw::spa::param::ParamType;
use pw::spa::param::format::{FormatProperties, MediaSubtype, MediaType};
use pw::spa::param::video::{VideoFormat, VideoInfoRaw};
use pw::spa::pod::{Pod, Value, object, property, serialize::PodSerializer};
use pw::spa::utils::{Direction, Fraction, Rectangle, SpaTypes};
use pw::stream::{StreamFlags, StreamState};
use tokio::sync::oneshot;

use super::{ColorAverage, Rgb, SAMPLE_INTERVAL, Sample, publish, sample_positions};

pub(super) fn capture(sample: &Sample, mut stopped: oneshot::Receiver<()>) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;
    runtime.block_on(async {
        let init_portal = async {
            let portal = Screencast::new()
                .await
                .context("Could not open the screen sharing portal")?;
            let session = portal
                .create_session()
                .await
                .context("Could not start screen sharing")?;
            Ok::<_, anyhow::Error>((portal, session))
        };
        let (portal, session) = tokio::select! {
            _ = &mut stopped => return Ok(()),
            result = tokio::time::timeout(Duration::from_secs(10), init_portal) => {
                result.context("The screen sharing portal did not respond")??
            }
        };
        let open_stream = async {
            portal
                .select_sources(
                    &session,
                    CursorMode::Hidden,
                    SourceType::Monitor.into(),
                    false,
                    None,
                    PersistMode::DoNot,
                )
                .await?
                .response()?;
            let streams = portal.start(&session, None).await?.response()?;
            let stream = streams.streams().first().context("No display was shared")?;
            let remote = portal.open_pipe_wire_remote(&session).await?;
            Ok::<_, anyhow::Error>((remote, stream.pipe_wire_node_id()))
        };
        let stream = tokio::select! {
            _ = &mut stopped => Ok(None),
            result = open_stream => result.map(Some).context("Could not share a display"),
        };
        let result = match stream {
            Ok(Some((remote, node))) => receive_frames(remote, node, sample, &mut stopped),
            Ok(None) => Ok(()),
            Err(error) => Err(error),
        };
        let _ = tokio::time::timeout(Duration::from_secs(1), session.close()).await;
        result
    })
}

fn receive_frames(
    remote: OwnedFd,
    node: u32,
    sample: &Sample,
    stopped: &mut oneshot::Receiver<()>,
) -> Result<()> {
    pw::init();
    let main_loop = pw::main_loop::MainLoopRc::new(None)?;
    let context = pw::context::ContextRc::new(&main_loop, None)?;
    let core = context.connect_fd_rc(remote, None)?;
    let stream = pw::stream::StreamBox::new(
        &core,
        "AcerCtl display sync",
        pw::properties::properties! {
            *pw::keys::MEDIA_TYPE => "Video",
            *pw::keys::MEDIA_CATEGORY => "Capture",
            *pw::keys::MEDIA_ROLE => "Screen",
        },
    )?;
    let first_frame = Rc::new(Cell::new(false));
    let frame_received = Rc::clone(&first_frame);
    let sample = Sample::clone(sample);
    let _listener = stream
        .add_local_listener_with_user_data(VideoInfoRaw::default())
        .param_changed(|_, format, id, param| {
            if id == ParamType::Format.as_raw() {
                *format = param
                    .and_then(|param| {
                        let mut format = VideoInfoRaw::default();
                        format.parse(param).ok().map(|_| format)
                    })
                    .unwrap_or_default();
            }
        })
        .process(move |stream, format| {
            let Some(mut buffer) = stream.dequeue_buffer() else {
                return;
            };
            let Some(data) = buffer.datas_mut().first_mut() else {
                return;
            };
            let offset = data.chunk().offset() as usize;
            let size = data.chunk().size() as usize;
            let Ok(stride) = usize::try_from(data.chunk().stride()) else {
                return;
            };
            let Some(pixels) = data.data().and_then(|data| {
                let end = offset.checked_add(size)?;
                data.get(offset..end)
            }) else {
                return;
            };
            if let Some(color) = frame_color(pixels, stride, *format) {
                frame_received.set(true);
                publish(&sample, Ok(color));
            }
        })
        .register()?;

    let format = object!(
        SpaTypes::ObjectParamFormat,
        ParamType::EnumFormat,
        property!(FormatProperties::MediaType, Id, MediaType::Video),
        property!(FormatProperties::MediaSubtype, Id, MediaSubtype::Raw),
        property!(
            FormatProperties::VideoFormat,
            Choice,
            Enum,
            Id,
            VideoFormat::BGRx,
            VideoFormat::BGRx,
            VideoFormat::RGBx,
            VideoFormat::BGRA,
            VideoFormat::RGBA,
        ),
        property!(
            FormatProperties::VideoSize,
            Choice,
            Range,
            Rectangle,
            Rectangle {
                width: 1920,
                height: 1080
            },
            Rectangle {
                width: 1,
                height: 1
            },
            Rectangle {
                width: 16384,
                height: 16384
            }
        ),
        property!(
            FormatProperties::VideoFramerate,
            Choice,
            Range,
            Fraction,
            Fraction { num: 4, denom: 1 },
            Fraction { num: 0, denom: 1 },
            Fraction { num: 240, denom: 1 }
        ),
    );
    let bytes = PodSerializer::serialize(Cursor::new(Vec::new()), &Value::Object(format))?
        .0
        .into_inner();
    let mut params = [Pod::from_bytes(&bytes).context("Invalid PipeWire video format")?];
    stream.connect(
        Direction::Input,
        Some(node),
        StreamFlags::AUTOCONNECT | StreamFlags::MAP_BUFFERS,
        &mut params,
    )?;

    let started = Instant::now();
    while matches!(stopped.try_recv(), Err(oneshot::error::TryRecvError::Empty)) {
        if main_loop.loop_().iterate(SAMPLE_INTERVAL) < 0 {
            bail!("The PipeWire capture loop failed");
        }
        match stream.state() {
            StreamState::Error(error) => bail!("PipeWire capture failed: {error}"),
            StreamState::Unconnected => bail!("Display sharing ended"),
            _ => {}
        }
        if !first_frame.get() && started.elapsed() >= Duration::from_secs(10) {
            bail!("The shared display did not send a readable frame");
        }
    }
    Ok(())
}

fn frame_color(pixels: &[u8], stride: usize, format: VideoInfoRaw) -> Option<Rgb> {
    let width = format.size().width as usize;
    let height = format.size().height as usize;
    let (red, blue) = match format.format() {
        VideoFormat::RGBx | VideoFormat::RGBA => (0, 2),
        VideoFormat::BGRx | VideoFormat::BGRA => (2, 0),
        _ => return None,
    };
    let row_bytes = width.checked_mul(4)?;
    if stride < row_bytes {
        return None;
    }
    let mut average = ColorAverage::default();
    for y in sample_positions(height) {
        let start = y.checked_mul(stride)?;
        let row = pixels.get(start..start.checked_add(row_bytes)?)?;
        for x in sample_positions(width) {
            let pixel = &row[x * 4..][..4];
            average.add((pixel[red], pixel[1], pixel[blue]));
        }
    }
    average.rgb()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_bgr_frames_with_stride_padding() {
        let mut format = VideoInfoRaw::default();
        format.set_format(VideoFormat::BGRx);
        format.set_size(Rectangle {
            width: 1,
            height: 2,
        });
        let pixels = [0, 0, 255, 0, 255, 255, 255, 255, 255, 0, 0, 0];
        assert_eq!(frame_color(&pixels, 8, format), Some((128, 0, 128)));
        assert_eq!(frame_color(&pixels[..9], 8, format), None);
    }
}
