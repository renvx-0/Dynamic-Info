use tauri::Manager;
use windows::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject, SetWindowRgn};
mod glass;
mod icons;
mod launch;
mod notifications;
mod tint;
mod windhawk;
use notifications::get_notifications;

#[tauri::command]
fn set_island_shape(
    window: tauri::WebviewWindow,
    left: f32,
    width: f32,
    height: f32,
    radius: f32,
) -> Result<(), String> {
    let hwnd = window.hwnd().map_err(|e| e.to_string())?;
    let scale = window.scale_factor().map_err(|e| e.to_string())? as f32;
    let visible = height > 0.5;

    if visible {
        glass::set_shape(glass::Shape {
            left: left * scale,
            width: width * scale,
            height: height * scale,
            radius: radius * scale,
            scale,
        })
        .map_err(|e| e.to_string())?;
    }

    let region_left = ((left - glass::EAR) * scale).floor() as i32;
    let region_right = ((left + width + glass::EAR) * scale).ceil() as i32;
    let region_bottom = (height * scale).ceil() as i32;

    unsafe {
        let region = if visible {
            CreateRectRgn(region_left, 0, region_right, region_bottom)
        } else {
            CreateRectRgn(0, 0, 0, 0)
        };

        if SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(region.into());
            return Err("No se pudo recortar la ventana".to_string());
        }
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![set_island_shape, get_notifications, launch::open_app])
        .setup(|app| {
            let window = app.get_webview_window("main").ok_or("No hay ventana principal")?;
            let size = window.inner_size()?;
            if let Err(e) = glass::attach(window.hwnd()?, size.width as f32, size.height as f32) {
                eprintln!("No se pudo crear el cristal: {e}");
            }

            let handle = app.handle().clone();
            std::thread::spawn(move || {
                if let Err(e) = notifications::watch(handle) {
                    eprintln!("No se pueden vigilar las notificaciones: {e}");
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
