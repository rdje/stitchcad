//! Draw arranged pattern lines with the platform's wgpu backend.

#[cfg(target_os = "linux")]
use super::gtk_viewport::GtkViewport;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::EdgeMeasurement;
use crate::Navigation;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::PointerNavigation;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use sc_viewport::DisplayUnit;
use sc_viewport::{LineKind, PatternScene, Point, Selection, View, ViewError};
#[cfg(target_os = "linux")]
use std::sync::{Mutex, Weak};
use std::{error::Error, io};
use tauri::{PhysicalSize, Webview, Window};
use wgpu::util::DeviceExt;
#[cfg(not(target_os = "linux"))]
use wgpu::CurrentSurfaceTexture;

const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.88,
    g: 0.90,
    b: 0.87,
    a: 1.0,
};
const VERTEX_ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x3, 2 => Float32x2];
const VERTEX_BYTES: u64 = 7 * 4;
const SELECTION_COLOR: [f32; 3] = [1.0, 0.22, 0.01];

pub(super) struct Renderer {
    #[cfg(target_os = "linux")]
    viewport: GtkViewport,
    #[cfg(not(target_os = "linux"))]
    surface: wgpu::Surface<'static>,
    #[cfg(not(target_os = "linux"))]
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    controls: Webview,
    scene: Option<PatternScene>,
    selection: Option<Selection>,
    scene_number: u64,
    #[cfg(target_os = "linux")]
    measurement_unit: DisplayUnit,
    view: View,
    size: PhysicalSize<u32>,
    chrome_height: u32,
    scale: f64,
}

impl Renderer {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub(super) fn viewport_labels(&self) -> Vec<super::ViewportLabel<'_>> {
        self.scene
            .iter()
            .flat_map(|scene| &scene.labels)
            .filter_map(|(point, text)| {
                let at = self.view.pixel_of(*point).ok()?;
                Some(super::ViewportLabel { at, text })
            })
            .collect()
    }

    pub(super) fn new(
        window: Window,
        size: PhysicalSize<u32>,
        chrome_height: u32,
        scale: f64,
        #[cfg(target_os = "linux")] overlay: &gtk::Overlay,
        chrome: &Webview,
        #[cfg(target_os = "linux")] renderer: Weak<Mutex<Option<Self>>>,
    ) -> Result<Self, Box<dyn Error>> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Instance::enabled_backend_features(),
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        #[cfg(not(target_os = "linux"))]
        let surface = instance.create_surface(window)?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            #[cfg(not(target_os = "linux"))]
            compatible_surface: Some(&surface),
            ..Default::default()
        }))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))?;
        let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
        #[cfg(not(target_os = "linux"))]
        let config = {
            let mut config = surface
                .get_default_config(&adapter, size.width.max(1), size.height.max(1))
                .ok_or_else(|| io::Error::other("The GPU cannot draw to the StitchCAD window."))?;
            if let Some(format) = surface
                .get_capabilities(&adapter)
                .formats
                .into_iter()
                .find(wgpu::TextureFormat::is_srgb)
            {
                config.format = format;
            }
            surface.configure(&device, &config);
            config
        };
        #[cfg(not(target_os = "linux"))]
        let format = config.format;
        #[cfg(target_os = "linux")]
        let format = GtkViewport::FORMAT;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Pattern lines"),
            source: wgpu::ShaderSource::Wgsl(include_str!("pattern.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Pattern viewport"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: VERTEX_BYTES,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &VERTEX_ATTRIBUTES,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        if let Some(error) = pollster::block_on(validation.pop()) {
            return Err(error.into());
        }
        Ok(Self {
            #[cfg(target_os = "linux")]
            viewport: GtkViewport::new(window, overlay, chrome, renderer)?,
            #[cfg(not(target_os = "linux"))]
            surface,
            #[cfg(not(target_os = "linux"))]
            config,
            device,
            queue,
            pipeline,
            controls: chrome.clone(),
            scene: None,
            selection: None,
            scene_number: 0,
            #[cfg(target_os = "linux")]
            measurement_unit: DisplayUnit::MILLIMETRES,
            view: View::new((1, 1))?,
            size,
            chrome_height,
            scale,
        })
    }

    pub(super) fn resize(
        &mut self,
        size: PhysicalSize<u32>,
        chrome_height: u32,
        scale: f64,
    ) -> Result<(), Box<dyn Error>> {
        if self.size != size || self.chrome_height != chrome_height || self.scale != scale {
            if let Some(scene) = &self.scene {
                self.view = fit(scene, size, chrome_height, scale)?;
            }
            self.size = size;
            self.chrome_height = chrome_height;
            self.scale = scale;
        }
        self.render()
    }

    pub(super) fn show(&mut self, scene: Option<PatternScene>) -> Result<u64, Box<dyn Error>> {
        let next_view = scene
            .as_ref()
            .map(|scene| fit(scene, self.size, self.chrome_height, self.scale))
            .transpose()?
            .unwrap_or(self.view);
        let previous_scene = std::mem::replace(&mut self.scene, scene);
        let previous_selection = self.selection.take();
        if let Err(error) = self.replace_view(next_view) {
            self.scene = previous_scene;
            self.selection = previous_selection;
            return Err(error);
        }
        self.scene_number = self.scene_number.wrapping_add(1);
        #[cfg(target_os = "linux")]
        {
            self.viewport.show_measurement(None);
            self.viewport
                .set_measurement_available(self.ready_scene_number().is_some());
        }
        Ok(self.scene_number)
    }

    pub(super) fn ready_scene_number(&self) -> Option<u64> {
        self.scene
            .as_ref()
            .filter(|scene| !scene.pieces.is_empty())
            .map(|_| self.scene_number)
    }

    pub(super) fn shows_view(&self, view: &str) -> bool {
        self.ready_scene_number()
            .is_some_and(|number| view.parse::<u64>().ok() == Some(number))
    }

    pub(super) fn navigate(&mut self, action: Navigation) -> Result<(), Box<dyn Error>> {
        let scene = self
            .scene
            .as_ref()
            .ok_or_else(|| io::Error::other("Open a drafted project before changing the view."))?;
        let size = viewport_size(self.size, self.chrome_height);
        let (x, y) = (i64::from(size.width / 2), i64::from(size.height / 2));
        let next = match action {
            Navigation::Fit => fit(scene, self.size, self.chrome_height, self.scale)?,
            Navigation::ZoomIn => self.view.zoom_by(zoom_ratio(true), x, y)?,
            Navigation::ZoomOut => self.view.zoom_by(zoom_ratio(false), x, y)?,
        };
        self.replace_view(next)
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub(super) fn navigate_pointer(
        &mut self,
        action: PointerNavigation,
    ) -> Result<(), Box<dyn Error>> {
        if self
            .scene
            .as_ref()
            .is_none_or(|scene| scene.pieces.is_empty())
        {
            return Ok(());
        }
        let next = match action {
            PointerNavigation::Pan { x, y } => self.view.pan(x, y)?,
            PointerNavigation::Zoom { closer, x, y } => {
                self.view.zoom_by(zoom_ratio(closer), x, y)?
            }
            PointerNavigation::Select { x, y, reach, snap } => {
                return self.select(x, y, reach, snap);
            }
            #[cfg(target_os = "macos")]
            PointerNavigation::Measure => return Ok(()),
        };
        self.replace_view(next)
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn select(&mut self, x: i64, y: i64, reach: u32, snap: bool) -> Result<(), Box<dyn Error>> {
        let Some(scene) = self.scene.as_ref() else {
            return Ok(());
        };
        let (point, reach) = self.view.point_with_reach(x, y, reach)?;
        let selected = if snap {
            sc_viewport::snap_within(&scene.pieces, point, reach).map(Selection::Vertex)
        } else {
            sc_viewport::pick(&scene.pieces, point, reach).map(Selection::Edge)
        };
        self.replace_selection(selected)
    }

    pub(super) fn select_piece(&mut self, piece: &str) -> Result<(), Box<dyn Error>> {
        let index = self
            .scene
            .as_ref()
            .and_then(|scene| scene.piece_index(piece))
            .ok_or_else(|| io::Error::other("The current drawing has no piece by that name."))?;
        self.replace_selection(Some(Selection::Piece(index)))
    }

    fn replace_selection(&mut self, selected: Option<Selection>) -> Result<(), Box<dyn Error>> {
        if self.selection == selected {
            return Ok(());
        }
        let previous = std::mem::replace(&mut self.selection, selected);
        if let Err(error) = self.render() {
            self.selection = previous;
            return Err(error);
        }
        #[cfg(target_os = "linux")]
        self.viewport
            .show_measurement(self.edge_measurement(self.measurement_unit));
        let piece = self
            .scene
            .as_ref()
            .and_then(|scene| scene.names.get(selected?.piece_index()));
        let detail = serde_json::json!({"view": self.scene_number.to_string(), "piece": piece});
        if let Err(error) = self.controls.eval(format!(
            "window.dispatchEvent(new CustomEvent('stitchcad-piece-selection', {{ detail: {detail} }}));"
        )) {
            eprintln!("StitchCAD piece selection: {error}");
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    pub(super) fn set_measurement_unit(&mut self, unit: DisplayUnit) {
        self.measurement_unit = unit;
        self.viewport.show_measurement(self.edge_measurement(unit));
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub(super) fn edge_measurement(&self, unit: DisplayUnit) -> Option<EdgeMeasurement> {
        let Selection::Edge(edge) = self.selection? else {
            return None;
        };
        let scene = self.scene.as_ref()?;
        let [from, to] = scene.cut_edge(edge)?;
        let length = from
            .distance_um(to)
            .ok()
            .and_then(|length| unit.format(length.unsigned_abs()))
            .map(|length| format!("{length} {}", unit.symbol()));
        Some(EdgeMeasurement {
            piece: scene.names.get(edge.piece)?.clone(),
            length,
        })
    }

    fn replace_view(&mut self, view: View) -> Result<(), Box<dyn Error>> {
        let previous = std::mem::replace(&mut self.view, view);
        if let Err(error) = self.render() {
            self.view = previous;
            return Err(error);
        }
        Ok(())
    }

    fn render(&mut self) -> Result<(), Box<dyn Error>> {
        let size = self.size;
        if size.width == 0 || size.height <= self.chrome_height {
            return Ok(());
        }
        if size.width.max(size.height) > self.device.limits().max_texture_dimension_2d {
            return Err(
                io::Error::other("The viewport exceeds the GPU's texture dimensions.").into(),
            );
        }
        #[cfg(target_os = "linux")]
        {
            let area = viewport_size(size, self.chrome_height);
            self.viewport
                .render(&self.device, &self.queue, area, self.chrome_height, |commands, view| {
                    self.record_draw(commands, view, area, 0)
                })?;
            self.viewport.publish_labels(&self.viewport_labels());
            Ok(())
        }
        #[cfg(not(target_os = "linux"))]
        self.render_surface(size)
    }

    #[cfg(not(target_os = "linux"))]
    fn render_surface(&mut self, size: PhysicalSize<u32>) -> Result<(), Box<dyn Error>> {
        if size.width != self.config.width || size.height != self.config.height {
            self.config.width = size.width;
            self.config.height = size.height;
            self.surface.configure(&self.device, &self.config);
        }
        let mut frame = self.surface.get_current_texture();
        if matches!(frame, CurrentSurfaceTexture::Outdated) {
            self.surface.configure(&self.device, &self.config);
            frame = self.surface.get_current_texture();
        }
        let texture = match frame {
            CurrentSurfaceTexture::Success(texture)
            | CurrentSurfaceTexture::Suboptimal(texture) => texture,
            CurrentSurfaceTexture::Occluded => return Ok(()),
            status => {
                return Err(io::Error::other(format!(
                    "The viewport could not acquire a frame: {status:?}"
                ))
                .into())
            }
        };
        let view = texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut commands = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        self.record_draw(&mut commands, &view, size, self.chrome_height)?;
        self.queue.submit([commands.finish()]);
        self.queue.present(texture);
        Ok(())
    }

    fn record_draw(
        &self,
        commands: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: PhysicalSize<u32>,
        chrome_height: u32,
    ) -> Result<(), Box<dyn Error>> {
        let vertices = if let Some(scene) = &self.scene {
            draw_lines(
                scene,
                self.selection,
                self.view,
                size,
                chrome_height,
                self.device.limits().max_buffer_size,
            )?
        } else {
            Vec::new()
        };
        let vertex_count = u32::try_from(u64::try_from(vertices.len())? / VERTEX_BYTES)?;
        let vertices = if vertex_count == 0 {
            None
        } else {
            Some(
                self.device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("Pattern line vertices"),
                        contents: &vertices,
                        usage: wgpu::BufferUsages::VERTEX,
                    }),
            )
        };
        {
            let mut pass = commands.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Draw pattern"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(CLEAR),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            if let Some(vertices) = &vertices {
                pass.set_pipeline(&self.pipeline);
                pass.set_scissor_rect(0, chrome_height, size.width, size.height - chrome_height);
                pass.set_vertex_buffer(0, vertices.slice(..));
                pass.draw(0..vertex_count, 0..1);
            }
        }
        Ok(())
    }
}

fn zoom_ratio(closer: bool) -> (i64, i64) {
    if closer {
        (5, 4)
    } else {
        (4, 5)
    }
}

fn viewport_size(size: PhysicalSize<u32>, chrome_height: u32) -> PhysicalSize<u32> {
    PhysicalSize::new(size.width, size.height.saturating_sub(chrome_height))
}

fn fit(
    scene: &PatternScene,
    size: PhysicalSize<u32>,
    chrome_height: u32,
    scale: f64,
) -> Result<View, ViewError> {
    const MARGIN: i64 = 48;
    const READOUT_CLEARANCE: f64 = if cfg!(target_os = "linux") {
        64.0
    } else {
        56.0
    };
    let size = viewport_size(size, chrome_height);
    let bottom = if cfg!(any(target_os = "linux", target_os = "macos")) {
        (scale * READOUT_CLEARANCE).ceil() as i64
    } else {
        MARGIN
    };
    let fit_height = i64::from(size.height) - bottom.max(MARGIN) + MARGIN;
    // At 1:1, one pixel represents 250 micrometres in sc-viewport.
    let scale_x = (
        (i64::from(size.width) - 2 * MARGIN).max(1) * 250,
        scene.width.max(1),
    );
    let scale_y = ((fit_height - 2 * MARGIN).max(1) * 250, scene.height.max(1));
    let zoom = if i128::from(scale_x.0) * i128::from(scale_y.1)
        <= i128::from(scale_y.0) * i128::from(scale_x.1)
    {
        scale_x
    } else {
        scale_y
    };
    let view = View::new(zoom)?;
    let (width, height) = view.pixel_of(sc_viewport::Point {
        x: scene.width,
        y: scene.height,
    })?;
    let x = ((f64::from(size.width) - width) * 0.5).round() as i64;
    let y = ((fit_height as f64 - height) * 0.5).round() as i64;
    view.pan(-x, -y)
}

fn draw_lines(
    scene: &PatternScene,
    selected: Option<Selection>,
    view: View,
    size: PhysicalSize<u32>,
    chrome_height: u32,
    max_bytes: u64,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let segments: usize = scene
        .lines
        .iter()
        .map(|line| line.points.len().saturating_sub(1))
        .sum();
    let outline = match selected {
        Some(Selection::Piece(index)) => scene.cut_outline(index),
        _ => None,
    };
    let selection_segments = match selected {
        Some(Selection::Piece(_)) => outline.map_or(0, |points| points.len().saturating_sub(1)),
        Some(Selection::Edge(_) | Selection::Vertex(_)) => 1,
        None => 0,
    };
    let capacity = u64::try_from(segments)?
        .checked_add(u64::try_from(selection_segments)?)
        .and_then(|segments| segments.checked_mul(6 * VERTEX_BYTES))
        .filter(|&bytes| bytes <= max_bytes)
        .ok_or_else(|| io::Error::other("The drawing exceeds the viewport buffer size."))?;
    let mut vertices = Vec::new();
    vertices.try_reserve_exact(usize::try_from(capacity)?)?;
    for line in &scene.lines {
        let style = match line.kind {
            LineKind::Cut => ([0.028, 0.057, 0.049], 1.65, 0.0),
            LineKind::Sew => ([0.33, 0.43, 0.39], 1.15, 14.0),
            LineKind::Grain => ([0.05, 0.27, 0.21], 1.1, 0.0),
            LineKind::Internal => ([0.09, 0.18, 0.16], 1.1, 0.0),
            LineKind::Notch => ([0.52, 0.16, 0.032], 1.45, 0.0),
        };
        append_line(
            &mut vertices,
            &line.points,
            view,
            size,
            chrome_height,
            style,
        )?;
    }
    let highlight = (SELECTION_COLOR, 3.5, 0.0);
    match selected {
        Some(Selection::Piece(_)) => {
            if let Some(points) = outline {
                append_line(&mut vertices, points, view, size, chrome_height, highlight)?;
            }
        }
        Some(Selection::Edge(edge)) => {
            if let Some(points) = scene.cut_edge(edge) {
                append_line(&mut vertices, &points, view, size, chrome_height, highlight)?;
            }
        }
        Some(Selection::Vertex(vertex)) => {
            if let Some(point) = scene.cut_vertex(vertex) {
                let (x, y) = view.pixel_of(point)?;
                let radius = 6.0;
                append_quad(
                    &mut vertices,
                    [
                        (x, y - radius, 0.0),
                        (x - radius, y, 0.0),
                        (x + radius, y, 0.0),
                        (x, y + radius, 0.0),
                    ],
                    size,
                    chrome_height,
                    SELECTION_COLOR,
                    0.0,
                );
            }
        }
        None => {}
    }
    Ok(vertices)
}

fn append_line(
    vertices: &mut Vec<u8>,
    points: &[Point],
    view: View,
    size: PhysicalSize<u32>,
    chrome_height: u32,
    (color, radius, dash): ([f32; 3], f64, f32),
) -> Result<(), ViewError> {
    let mut distance = 0.0;
    for pair in points.windows(2) {
        let [from, to] = pair else { continue };
        let (x0, y0) = view.pixel_of(*from)?;
        let (x1, y1) = view.pixel_of(*to)?;
        let (dx, dy) = (x1 - x0, y1 - y0);
        let length = dx.hypot(dy);
        if length == 0.0 {
            continue;
        }
        let (ox, oy) = (-dy * radius / length, dx * radius / length);
        let a = (x0 + ox, y0 + oy, distance);
        let b = (x0 - ox, y0 - oy, distance);
        let c = (x1 + ox, y1 + oy, distance + length);
        let d = (x1 - ox, y1 - oy, distance + length);
        append_quad(vertices, [a, b, c, d], size, chrome_height, color, dash);
        distance += length;
    }
    Ok(())
}

fn append_quad(
    vertices: &mut Vec<u8>,
    [a, b, c, d]: [(f64, f64, f64); 4],
    size: PhysicalSize<u32>,
    chrome_height: u32,
    color: [f32; 3],
    dash: f32,
) {
    for (x, y, along) in [a, b, c, c, b, d] {
        let values = [
            (2.0 * x / f64::from(size.width) - 1.0) as f32,
            (1.0 - 2.0 * (y + f64::from(chrome_height)) / f64::from(size.height)) as f32,
            color[0],
            color[1],
            color[2],
            along as f32,
            dash,
        ];
        vertices.extend(values.into_iter().flat_map(f32::to_le_bytes));
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use sc_viewport::PatternLine;

    #[test]
    fn fit_keeps_the_pattern_above_the_readout_at_both_display_scales() -> Result<(), ViewError> {
        let scene = PatternScene {
            width: 40_000,
            height: 900_000,
            ..PatternScene::default()
        };
        for scale in [1, 2] {
            let size = PhysicalSize::new(1080 * scale, 740 * scale);
            for open in [false, true] {
                let chrome = super::super::chrome_size(size, f64::from(scale), open);
                assert_eq!(chrome.height, if open { 444 } else { 196 } * scale);
                let view = fit(&scene, size, chrome.height, f64::from(scale))?;
                let (_, bottom) = view.pixel_of(Point { x: 0, y: scene.height })?;
                assert!(bottom + f64::from(56 * scale) <= f64::from(size.height - chrome.height) + 0.5);
            }
        }
        Ok(())
    }

    #[test]
    fn a_piece_highlight_draws_every_segment_within_the_buffer_limit() -> Result<(), Box<dyn Error>>
    {
        let scene = PatternScene {
            lines: vec![PatternLine {
                kind: LineKind::Cut,
                points: vec![
                    Point { x: 0, y: 0 },
                    Point { x: 20_000, y: 0 },
                    Point {
                        x: 20_000,
                        y: 20_000,
                    },
                    Point { x: 0, y: 20_000 },
                    Point { x: 0, y: 0 },
                ],
            }],
            ..PatternScene::default()
        };
        let size = PhysicalSize::new(1080, 740);
        let view = View::new((1, 1))?;
        let outline_bytes = 4 * 6 * VERTEX_BYTES;
        let plain = draw_lines(&scene, None, view, size, 196, outline_bytes)?;
        let selected = Some(Selection::Piece(0));
        let limit = 2 * outline_bytes;
        assert!(draw_lines(&scene, selected, view, size, 196, limit - 1).is_err());
        let highlighted = draw_lines(&scene, selected, view, size, 196, limit)?;
        assert_eq!(u64::try_from(highlighted.len())?, limit);
        let (pattern, highlight) = highlighted.split_at(plain.len());
        assert_eq!(pattern, plain);
        let color: Vec<_> = SELECTION_COLOR
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        assert!(highlight
            .chunks_exact(usize::try_from(VERTEX_BYTES)?)
            .all(|vertex| vertex[8..20] == color));
        Ok(())
    }
}
