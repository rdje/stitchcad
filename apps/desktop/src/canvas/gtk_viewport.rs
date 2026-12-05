//! Present the Vulkan image in GTK's drawing pass alongside the WebView.

use super::renderer::Renderer;
use super::{publish_annotations, ViewportLabel, CHROME_HEIGHT};
use crate::{EdgeMeasurement, PointerNavigation};
use gtk::{
    cairo, gdk,
    glib::{Propagation, SendWeakRef},
    prelude::*,
};
use sc_viewport::DisplayUnit;
use std::cell::{Cell, RefCell};
use std::error::Error;
use std::io;
use std::rc::Rc;
use std::sync::{mpsc, Arc, Mutex, Weak};
use std::time::Duration;
use tauri::{PhysicalSize, Webview, Window};

struct Frame {
    pixels: Vec<u8>,
    width: i32,
    height: i32,
    stride: i32,
    top: u32,
}

#[derive(Clone, Copy)]
struct Drag {
    scene: u64,
    previous: (i64, i64),
    panning: bool,
}

impl Drag {
    fn movement(&mut self, point: (i64, i64), scale: i32) -> Option<PointerNavigation> {
        let x = self.previous.0 - point.0;
        let y = self.previous.1 - point.1;
        if (x == 0 && y == 0)
            || (!self.panning && (x as f64).hypot(y as f64) < 3.0 * f64::from(scale))
        {
            return None;
        }
        self.previous = point;
        self.panning = true;
        Some(PointerNavigation::Pan { x, y })
    }
}

pub(super) fn overlay(window: &Window) -> tauri::Result<gtk::Overlay> {
    let host = window.gtk_window()?;
    let controls = window.default_vbox()?;
    let overlay = gtk::Overlay::new();
    host.remove(&controls);
    host.add(&overlay);
    overlay.add(&controls);
    Ok(overlay)
}

pub(super) fn attach_input(
    overlay: &gtk::Overlay,
    renderer: Arc<Mutex<Option<Renderer>>>,
) -> SendWeakRef<gtk::EventBox> {
    let input = gtk::EventBox::builder()
        .visible_window(false)
        .margin_top(CHROME_HEIGHT as i32)
        .build();
    input.add_events(
        gdk::EventMask::SCROLL_MASK
            | gdk::EventMask::SMOOTH_SCROLL_MASK
            | gdk::EventMask::BUTTON_PRESS_MASK
            | gdk::EventMask::BUTTON_RELEASE_MASK
            | gdk::EventMask::BUTTON1_MOTION_MASK,
    );
    overlay.add_overlay(&input);
    overlay.reorder_overlay(&input, 0);
    overlay.show_all();

    let scroll_renderer = Arc::clone(&renderer);
    input.connect_scroll_event(move |input, event| {
        let closer = match event.direction() {
            gdk::ScrollDirection::Up => true,
            gdk::ScrollDirection::Down => false,
            gdk::ScrollDirection::Smooth if event.delta().1 != 0.0 => event.delta().1 < 0.0,
            _ => return Propagation::Proceed,
        };
        let (x, y) = physical(input, event.position());
        if let Ok(mut renderer) = scroll_renderer.lock() {
            if let Some(renderer) = renderer.as_mut() {
                move_view(renderer, PointerNavigation::Zoom { closer, x, y });
            }
        }
        Propagation::Stop
    });

    let drag = Rc::new(Cell::new(None));
    let drag_origin = Rc::clone(&drag);
    let press_renderer = Arc::clone(&renderer);
    input.connect_button_press_event(move |input, event| {
        if event.button() != 1 {
            return Propagation::Proceed;
        }
        let number = press_renderer
            .lock()
            .ok()
            .and_then(|renderer| renderer.as_ref()?.ready_scene_number());
        drag_origin.set(number.map(|scene| Drag {
            scene,
            previous: physical(input, event.position()),
            panning: false,
        }));
        Propagation::Stop
    });
    let drag_motion = Rc::clone(&drag);
    let motion_renderer = Arc::clone(&renderer);
    input.connect_motion_notify_event(move |input, event| {
        let Some(mut gesture) = drag_motion.get() else {
            return Propagation::Proceed;
        };
        let point = physical(input, event.position());
        if let Some(action) = gesture.movement(point, input.scale_factor()) {
            move_scene(&motion_renderer, gesture.scene, action);
        }
        drag_motion.set(Some(gesture));
        Propagation::Stop
    });
    let release = Rc::clone(&drag);
    input.connect_button_release_event(move |input, event| {
        if event.button() != 1 {
            return Propagation::Proceed;
        }
        let Some(mut gesture) = release.take() else {
            return Propagation::Proceed;
        };
        let position = event.position();
        let point = physical(input, position);
        let scale = input.scale_factor();
        if let Some(action) = gesture.movement(point, scale) {
            move_scene(&renderer, gesture.scene, action);
        } else if !gesture.panning && contains(input, position) {
            move_scene(
                &renderer,
                gesture.scene,
                PointerNavigation::Select {
                    x: point.0,
                    y: point.1,
                    reach: u32::try_from(scale).unwrap_or(1).saturating_mul(8),
                    snap: event.state().contains(gdk::ModifierType::SHIFT_MASK),
                },
            );
        }
        Propagation::Stop
    });
    input.connect_grab_broken_event(move |_, _| {
        drag.set(None);
        Propagation::Proceed
    });
    input.downgrade().into()
}

pub(super) fn resize_chrome(
    chrome: &Webview,
    input: &SendWeakRef<gtk::EventBox>,
    height: u32,
    scale: f64,
) -> tauri::Result<()> {
    let height = (f64::from(height) / scale).round() as i32;
    if let Some(input) = input.upgrade() {
        input.set_margin_top(height);
    }
    chrome.eval(format!(
        "window.__STITCHCAD_GTK_CHROME_HEIGHT__ = {height}; window.__STITCHCAD_GTK_CHROME_CHANGED__?.({height});"
    ))
}

fn contains(input: &gtk::EventBox, (x, y): (f64, f64)) -> bool {
    let bounds = input.allocation();
    x >= 0.0 && y >= 0.0 && x < f64::from(bounds.width()) && y < f64::from(bounds.height())
}

fn physical(input: &gtk::EventBox, (x, y): (f64, f64)) -> (i64, i64) {
    let scale = f64::from(input.scale_factor());
    ((x * scale).round() as i64, (y * scale).round() as i64)
}

fn move_view(renderer: &mut Renderer, action: PointerNavigation) {
    if let Err(error) = renderer.navigate_pointer(action) {
        eprintln!("StitchCAD viewport input: {error}");
    }
}

fn move_scene(renderer: &Mutex<Option<Renderer>>, number: u64, action: PointerNavigation) {
    if let Ok(mut renderer) = renderer.lock() {
        if let Some(renderer) = renderer
            .as_mut()
            .filter(|renderer| renderer.ready_scene_number() == Some(number))
        {
            move_view(renderer, action);
        }
    }
}

#[derive(serde::Deserialize)]
struct GtkMeasurementMessages {
    measure_in: String,
    length_unavailable: String,
}

pub(super) struct GtkViewport {
    window: Window,
    chrome: Webview,
    pending: Arc<Mutex<Option<Frame>>>,
    // GTK widgets are owned by the UI thread, which also applies view changes.
    readout: SendWeakRef<gtk::Label>,
    measurement_panel: SendWeakRef<gtk::Box>,
    length_unavailable: String,
}

impl GtkViewport {
    pub(super) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8UnormSrgb;

    pub(super) fn new(
        window: Window,
        overlay: &gtk::Overlay,
        chrome: &Webview,
        renderer: Weak<Mutex<Option<Renderer>>>,
    ) -> Result<Self, Box<dyn Error>> {
        let messages: GtkMeasurementMessages =
            serde_json::from_str(include_str!("../../../../target/desktop/gtk-messages.json"))?;
        let margin = 12;
        let panel = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(8)
            .halign(gtk::Align::Start)
            .valign(gtk::Align::End)
            .margin_start(margin)
            .margin_bottom(margin)
            .no_show_all(true)
            .build();
        let readout = gtk::Label::builder()
            .single_line_mode(true)
            .max_width_chars(48)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .no_show_all(true)
            .build();
        let units = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        units.style_context().add_class(gtk::STYLE_CLASS_LINKED);
        let millimetres = gtk::RadioButton::with_label("mm");
        let centimetres = gtk::RadioButton::with_label_from_widget(&millimetres, "cm");
        let inches = gtk::RadioButton::with_label_from_widget(&millimetres, "in");
        for (button, symbol) in [(&millimetres, "mm"), (&centimetres, "cm"), (&inches, "in")] {
            button.set_mode(false);
            units.add(button);
            let Some(unit) = DisplayUnit::from_symbol(symbol) else {
                continue;
            };
            let renderer = Weak::clone(&renderer);
            button.connect_toggled(move |button| {
                if !button.is_active() {
                    return;
                }
                let Some(renderer) = renderer.upgrade() else {
                    return;
                };
                let Ok(mut renderer) = renderer.lock() else {
                    return;
                };
                if let Some(renderer) = renderer.as_mut() {
                    renderer.set_measurement_unit(unit);
                }
            });
        }
        let unit_label = gtk::Label::new(Some(&messages.measure_in));
        unit_label.set_mnemonic_widget(Some(&millimetres));
        panel.add(&unit_label);
        panel.add(&units);
        panel.add(&readout);
        unit_label.show();
        units.show_all();
        let style = gtk::CssProvider::new();
        style.load_from_data(
            br#"box {
                background-color: #fffefa;
                color: #23332c;
                border: 1px solid #d5ded8;
                border-radius: 6px;
                padding: 4px 8px;
                font-size: 13px;
            }"#,
        )?;
        panel
            .style_context()
            .add_provider(&style, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        let annotation_view = chrome.clone();
        panel.connect_size_allocate(move |_, size| {
            let width = size.width();
            let height = size.height();
            if let Err(error) = annotation_view.eval(format!(
                "window.__STITCHCAD_GTK_MEASUREMENT__ = [{width}, {height}, {margin}]; window.__STITCHCAD_LABELS_CHANGED__?.();"
            )) {
                eprintln!("StitchCAD measurement bounds: {error}");
            }
        });
        overlay.add_overlay(&panel);

        let pending = Arc::new(Mutex::new(None::<Frame>));
        let frames = Arc::clone(&pending);
        let displayed = RefCell::new(None::<(cairo::ImageSurface, u32)>);
        // Paint the viewport under the transparent area of the controls WebView.
        window.default_vbox()?.connect_draw(move |widget, context| {
            let mut displayed = displayed.borrow_mut();
            if let Some(frame) = frames.lock().ok().and_then(|mut slot| slot.take()) {
                match cairo::ImageSurface::create_for_data(
                    frame.pixels,
                    cairo::Format::Rgb24,
                    frame.width,
                    frame.height,
                    frame.stride,
                ) {
                    Ok(image) => *displayed = Some((image, frame.top)),
                    Err(error) => eprintln!("StitchCAD GTK viewport: {error}"),
                }
            }
            if let Some((image, top)) = displayed.as_ref() {
                let scale = f64::from(widget.scale_factor());
                let top = f64::from(*top) / scale;
                image.set_device_scale(scale, scale);
                let result = context.save().and_then(|()| {
                    context.rectangle(
                        0.0,
                        top,
                        f64::from(image.width()) / scale,
                        f64::from(image.height()) / scale,
                    );
                    context.clip();
                    let paint = context
                        .set_source_surface(image, 0.0, top)
                        .and_then(|()| context.paint());
                    paint.and(context.restore())
                });
                if let Err(error) = result {
                    eprintln!("StitchCAD GTK viewport: {error}");
                }
            }
            Propagation::Proceed
        });
        Ok(Self {
            window,
            chrome: chrome.clone(),
            pending,
            readout: readout.downgrade().into(),
            measurement_panel: panel.downgrade().into(),
            length_unavailable: messages.length_unavailable,
        })
    }

    pub(super) fn publish_labels(&self, labels: &[ViewportLabel<'_>]) {
        publish_annotations(&self.chrome, labels);
    }

    pub(super) fn set_measurement_available(&self, available: bool) {
        if let Some(panel) = self.measurement_panel.upgrade() {
            panel.set_visible(available);
        }
    }

    pub(super) fn show_measurement(&self, measurement: Option<EdgeMeasurement>) {
        let Some(readout) = self.readout.upgrade() else {
            return;
        };
        if let Some(EdgeMeasurement { piece, length }) = measurement {
            let length = length.as_deref().unwrap_or(&self.length_unavailable);
            let piece = piece.replace('\0', "\u{fffd}");
            readout.set_text(&format!("{length} · {piece}"));
            readout.show();
        } else {
            readout.hide();
        }
    }

    pub(super) fn render(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size: PhysicalSize<u32>,
        top: u32,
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
            top,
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
