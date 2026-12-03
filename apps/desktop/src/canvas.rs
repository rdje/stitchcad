//! Compose the project controls with the native viewport.

#[cfg(target_os = "linux")]
mod gtk_viewport;
mod renderer;

use super::{open_saved_project, DrawingStatus, Navigation, ProjectError, ProjectSummary};
use renderer::Renderer;
use sc_store::Value;
use sc_viewport::PatternScene;
use std::collections::BTreeMap;
use std::error::Error;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{async_runtime, App, AppHandle, LogicalPosition, LogicalSize, Manager, WindowEvent};
use tauri::{PhysicalSize, WebviewUrl};

const CHROME_HEIGHT: f64 = 196.0;

struct Canvas {
    renderer: Arc<Mutex<Option<Renderer>>>,
    graphics_error: Option<String>,
    opening: async_runtime::Mutex<()>,
}

fn chrome_size(size: PhysicalSize<u32>, scale: f64) -> PhysicalSize<u32> {
    let toolbar_size = LogicalSize::new(0.0, CHROME_HEIGHT).to_physical::<u32>(scale);
    PhysicalSize::new(size.width, toolbar_size.height.min(size.height))
}

pub(super) fn attach(app: &mut App, runtime: PathBuf) -> Result<(), Box<dyn Error>> {
    let window = tauri::Window::builder(app, "main")
        .title("StitchCAD")
        .inner_size(1080.0, 740.0)
        .min_inner_size(640.0, 460.0)
        .build()?;
    let size = window.inner_size()?;
    let scale = window.scale_factor()?;
    let height = chrome_size(size, scale).height;
    let chrome = window.add_child(
        tauri::webview::WebviewBuilder::new("controls", WebviewUrl::App("index.html".into()))
            .data_directory(runtime)
            .incognito(true),
        LogicalPosition::new(0.0, 0.0),
        chrome_size(size, scale),
    )?;
    let (renderer, graphics_error) = match Renderer::new(window.clone(), size, height) {
        Ok(renderer) => (Some(renderer), None),
        Err(error) => (None, Some(error.to_string())),
    };
    let renderer = Arc::new(Mutex::new(renderer));
    app.manage(Canvas {
        renderer: Arc::clone(&renderer),
        graphics_error,
        opening: async_runtime::Mutex::new(()),
    });
    let resize_window = window.clone();
    let resize_renderer = Arc::clone(&renderer);
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Focused(true)) {
            if let (Ok(size), Ok(scale)) =
                (resize_window.inner_size(), resize_window.scale_factor())
            {
                redraw(&resize_renderer, size, chrome_size(size, scale).height);
            }
            return;
        }
        let (size, scale) = match event {
            WindowEvent::Resized(size) => match resize_window.scale_factor() {
                Ok(scale) => (*size, scale),
                Err(error) => {
                    eprintln!("StitchCAD viewport scale: {error}");
                    return;
                }
            },
            WindowEvent::ScaleFactorChanged {
                scale_factor,
                new_inner_size,
                ..
            } => (*new_inner_size, *scale_factor),
            WindowEvent::Destroyed => {
                if let Ok(mut renderer) = resize_renderer.lock() {
                    *renderer = None;
                }
                return;
            }
            _ => return,
        };
        let controls = chrome_size(size, scale);
        if let Err(error) = chrome.set_size(controls) {
            eprintln!("StitchCAD controls resize: {error}");
        }
        redraw(&resize_renderer, size, controls.height);
    });
    if let Err(error) = window.set_focus() {
        eprintln!("StitchCAD viewport focus: {error}");
    }
    redraw(&renderer, size, height);
    Ok(())
}

fn redraw(renderer: &Mutex<Option<Renderer>>, size: PhysicalSize<u32>, chrome_height: u32) {
    if let Ok(mut renderer) = renderer.lock() {
        if let Some(renderer) = renderer.as_mut() {
            if let Err(error) = renderer.resize(size, chrome_height) {
                eprintln!("StitchCAD viewport: {error}");
            }
        }
    }
}

pub(super) async fn open(
    app: AppHandle,
    root: PathBuf,
    path: String,
) -> Result<ProjectSummary, ProjectError> {
    let canvas = app.state::<Canvas>();
    let _opening = canvas.opening.lock().await;
    let graphics_error = canvas.graphics_error.clone();
    let (mut summary, drawing) = async_runtime::spawn_blocking(move || {
        let (mut summary, mut api) = open_saved_project(&root, &path)?;
        if let Some(message) = graphics_error {
            summary.drawing = Some(DrawingStatus::Unavailable { message });
            return Ok((summary, None));
        }
        let args = Value::Object(BTreeMap::new());
        let drawing = api
            .call("draft_pattern", &args)
            .and_then(|_| api.drawn_pattern())
            .map_err(|error| error.message)
            .and_then(|pattern| {
                PatternScene::from_pattern(pattern).map_err(|error| error.to_string())
            });
        Ok::<_, ProjectError>((summary, Some(drawing)))
    })
    .await
    .map_err(|error| ProjectError::new("project_load", error.to_string()))??;

    let Some(drawing) = drawing else {
        return Ok(summary);
    };
    let (scene, status) = match drawing {
        Ok(scene) => {
            let piece_count = scene.pieces.len();
            (Some(scene), DrawingStatus::Ready { piece_count })
        }
        Err(message) => (None, DrawingStatus::Unavailable { message }),
    };
    apply_view(&app, &canvas, move |renderer| renderer.show(scene)).await?;
    summary.drawing = Some(status);
    Ok(summary)
}

pub(super) async fn navigate(app: AppHandle, action: Navigation) -> Result<(), ProjectError> {
    let canvas = app.state::<Canvas>();
    let _opening = canvas.opening.lock().await;
    apply_view(&app, &canvas, move |renderer| renderer.navigate(action)).await
}

async fn apply_view(
    app: &AppHandle,
    canvas: &Canvas,
    action: impl FnOnce(&mut Renderer) -> Result<(), Box<dyn Error>> + Send + 'static,
) -> Result<(), ProjectError> {
    let renderer = Arc::clone(&canvas.renderer);
    let (send, mut receive) = async_runtime::channel(1);
    app.run_on_main_thread(move || {
        let result = renderer
            .lock()
            .map_err(|error| error.to_string())
            .and_then(|mut renderer| {
                let renderer = renderer
                    .as_mut()
                    .ok_or_else(|| "The viewport is closed.".to_owned())?;
                action(renderer).map_err(|error| error.to_string())
            });
        let _ = send.try_send(result);
    })
    .map_err(|error| ProjectError::new("viewport", error.to_string()))?;
    receive
        .recv()
        .await
        .ok_or_else(|| {
            ProjectError::new(
                "viewport",
                "The viewport closed before it could draw the frame.",
            )
        })?
        .map_err(|error| ProjectError::new("viewport", error))
}
