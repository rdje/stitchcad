//! Present the Vulkan image in GTK's drawing pass alongside the WebView.

use super::CHROME_HEIGHT;
use gtk::{cairo, prelude::*};
use std::cell::RefCell;
use std::error::Error;
use std::io;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use tauri::{PhysicalSize, Window};

struct Frame {
    pixels: Vec<u8>,
    width: i32,
    height: i32,
    stride: i32,
}

pub(super) struct GtkViewport {
    window: Window,
    pending: Arc<Mutex<Option<Frame>>>,
}

impl GtkViewport {
    pub(super) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8UnormSrgb;

    pub(super) fn new(window: Window) -> tauri::Result<Self> {
        let pending = Arc::new(Mutex::new(None::<Frame>));
        let frames = Arc::clone(&pending);
        let displayed = RefCell::new(None::<cairo::ImageSurface>);
        // Let the box paint its children first, then paint only the viewport below the controls.
        window
            .default_vbox()?
            .connect_local("draw", true, move |values| {
                let widget = values.first()?.get::<gtk::Box>().ok()?;
                let context = values.get(1)?.get::<cairo::Context>().ok()?;
                let mut displayed = displayed.borrow_mut();
                if let Some(frame) = frames.lock().ok().and_then(|mut slot| slot.take()) {
                    match cairo::ImageSurface::create_for_data(
                        frame.pixels,
                        cairo::Format::Rgb24,
                        frame.width,
                        frame.height,
                        frame.stride,
                    ) {
                        Ok(image) => *displayed = Some(image),
                        Err(error) => eprintln!("StitchCAD GTK viewport: {error}"),
                    }
                }
                if let Some(image) = displayed.as_ref() {
                    let scale = f64::from(widget.scale_factor());
                    image.set_device_scale(scale, scale);
                    context.rectangle(
                        0.0,
                        CHROME_HEIGHT,
                        f64::from(image.width()) / scale,
                        f64::from(image.height()) / scale,
                    );
                    context.clip();
                    let result = context
                        .set_source_surface(image, 0.0, CHROME_HEIGHT)
                        .and_then(|()| context.paint());
                    if let Err(error) = result {
                        eprintln!("StitchCAD GTK viewport: {error}");
                    }
                }
                Some(false.to_value())
            });
        Ok(Self { window, pending })
    }

    pub(super) fn render(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size: PhysicalSize<u32>,
        record: impl FnOnce(&mut wgpu::CommandEncoder, &wgpu::TextureView) -> Result<(), Box<dyn Error>>,
    ) -> Result<(), Box<dyn Error>> {
        let row_alignment = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let stride = (size.width * 4).div_ceil(row_alignment) * row_alignment;
        let bytes = u64::from(stride) * u64::from(size.height);
        if bytes > device.limits().max_buffer_size {
            return Err(
                io::Error::other("The viewport exceeds the GPU's readback buffer size.").into(),
            );
        }
        let extent = wgpu::Extent3d {
            width: size.width,
            height: size.height,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("GTK viewport image"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: Self::FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("GTK viewport readback"),
            size: bytes,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut commands =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        record(&mut commands, &view)?;
        commands.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    bytes_per_row: Some(stride),
                    ..Default::default()
                },
            },
            extent,
        );
        let submission = queue.submit([commands.finish()]);
        let slice = buffer.slice(..);
        let (ready, result) = mpsc::sync_channel(1);
        slice.map_async(wgpu::MapMode::Read, move |outcome| {
            let _ = ready.send(outcome);
        });
        device.poll(wgpu::PollType::Wait {
            submission_index: Some(submission),
            timeout: Some(Duration::from_secs(2)),
        })?;
        result.try_recv()??;
        let mut pixels = Vec::new();
        pixels.try_reserve_exact(usize::try_from(bytes)?)?;
        pixels.extend_from_slice(&slice.get_mapped_range()?);
        buffer.unmap();
        // Cairo RGB24 expects a native-endian word with the red channel in bits 16–23.
        #[cfg(target_endian = "big")]
        for pixel in pixels.chunks_exact_mut(4) {
            pixel.reverse();
        }
        let frame = Frame {
            pixels,
            width: i32::try_from(size.width)?,
            height: i32::try_from(size.height)?,
            stride: i32::try_from(stride)?,
        };
        let container = self.window.default_vbox()?;
        *self
            .pending
            .lock()
            .map_err(|error| io::Error::other(error.to_string()))? = Some(frame);
        container.queue_draw();
        Ok(())
    }
}
