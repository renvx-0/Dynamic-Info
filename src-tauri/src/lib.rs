use tauri::{
    Manager,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};
use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::{CreateRectRgn, DeleteObject, SetWindowRgn},
        System::Threading::CreateMutexW,
        UI::{
            Shell::{DefSubclassProc, SetWindowSubclass},
            WindowsAndMessaging::WM_NCACTIVATE,
        },
    },
    core::w,
};
mod glass;
mod icons;
mod launch;
mod notifications;
mod tint;
mod toast_ids;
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

fn centered_x(monitor_x: i32, monitor_width: u32, window_width: f64) -> i32 {
    monitor_x + ((monitor_width as f64 - window_width) / 2.0).round() as i32
}

pub(crate) fn center(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    let Some(monitor) = window.primary_monitor()? else { return Ok(()) };
    let width = window.outer_size()?.width as f64 / window.scale_factor()? * monitor.scale_factor();
    let x = centered_x(monitor.position().x, monitor.size().width, width);
    window.set_position(tauri::PhysicalPosition::new(x, monitor.position().y))
}

// Al activarse la ventana, Windows pinta una barra de titulo detras de la isla. Con lParam -1 no la pinta
unsafe extern "system" fn hide_title_bar(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    let lparam = if message == WM_NCACTIVATE { LPARAM(-1) } else { lparam };
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

fn already_running() -> bool {
    unsafe { CreateMutexW(None, false, w!("DynamicInfoIsland")).is_ok() && GetLastError() == ERROR_ALREADY_EXISTS }
}

fn add_tray(app: &tauri::App) -> tauri::Result<()> {
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("Dynamic Info")
        .menu(&Menu::with_items(app, &[&quit])?)
        .on_menu_event(|app, event| {
            if event.id() == "quit" {
                app.exit(0);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if !cfg!(debug_assertions) && already_running() {
        return;
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![set_island_shape, get_notifications, launch::open_app])
        .setup(|app| {
            let window = app.get_webview_window("main").ok_or("No hay ventana principal")?;

            if !unsafe { SetWindowSubclass(window.hwnd()?, Some(hide_title_bar), 1, 0) }.as_bool() {
                eprintln!("No se pudo ocultar la barra de titulo");
            }
            center(&window)?;
            add_tray(app)?;
            if let Err(e) = glass::attach(window.hwnd()?) {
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

#[cfg(test)]
mod tests {
    use super::centered_x;

    #[test]
    fn centers_on_any_screen() {
        assert_eq!(centered_x(0, 1920, 600.0), 660);
        assert_eq!(centered_x(0, 1520, 600.0), 460);
        assert_eq!(centered_x(0, 1920, 750.0), 585);
        assert_eq!(centered_x(0, 3840, 900.0), 1470);
        assert_eq!(centered_x(-1080, 1080, 600.0), -840);
    }
}
