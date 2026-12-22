use crate::toast_ids::ToastIds;
use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds, UserNotification};
use windows::Win32::Foundation::E_ACCESSDENIED;
use tauri::{Emitter, Manager};
use std::collections::HashSet;
use std::time::Duration;

const CHECK_EVERY: Duration = Duration::from_millis(200);
const SLOW_CHECK_EVERY: Duration = Duration::from_secs(3);

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    id: u32,
    app: String,
    app_id: String,
    title: String,
    body: String,
    icon: Option<String>,
}

fn read_notification(n: &UserNotification) -> windows::core::Result<Notification> {
    let texts = n
        .Notification()?
        .Visual()?
        .GetBinding(&KnownNotificationBindings::ToastGeneric()?)?
        .GetTextElements()?;

    let mut lines = Vec::new();
    for text in &texts {
        lines.push(text.Text()?.to_string());
    }

    let app_id = n.AppInfo()?.AppUserModelId()?;

    Ok(Notification {
        id: n.Id()?,
        app: n.AppInfo()?.DisplayInfo()?.DisplayName()?.to_string(),
        title: lines.first().cloned().unwrap_or_default(),
        body: lines.get(1..).unwrap_or_default().join(" "),
        icon: crate::icons::read_icon(&app_id).ok(),
        app_id: app_id.to_string(),
    })
}

pub fn watch(app: tauri::AppHandle) -> windows::core::Result<()> {
    let listener = UserNotificationListener::Current()?;
    if listener.RequestAccessAsync()?.join()? != UserNotificationListenerAccessStatus::Allowed {
        return Err(E_ACCESSDENIED.into());
    }

    let mut toasts = ToastIds::open();
    let mut seen: Option<HashSet<u32>> = None;
    loop {
        // Asking the listener for the whole list takes seconds on some PCs.
        let ids = toasts.as_ref().and_then(ToastIds::read);
        let wait = if ids.is_some() { CHECK_EVERY } else { SLOW_CHECK_EVERY };
        if ids.is_none() {
            toasts = ToastIds::open();
        }

        if let Some(ids) = ids.or_else(|| listed_ids(&listener).ok()) {
            if let Some(seen) = &seen {
                for id in ids.iter().filter(|id| !seen.contains(id)) {
                    if let Some(n) = find(&listener, *id) {
                        show(&app, &n);
                    }
                }
            }
            seen = Some(ids.into_iter().collect());
        }
        std::thread::sleep(wait);
    }
}

fn listed_ids(listener: &UserNotificationListener) -> windows::core::Result<Vec<u32>> {
    let list = listener.GetNotificationsAsync(NotificationKinds::Toast)?.join()?;
    let mut ids: Vec<u32> = list.into_iter().filter_map(|n| n.Id().ok()).collect();
    ids.sort();
    Ok(ids)
}

fn find(listener: &UserNotificationListener, id: u32) -> Option<UserNotification> {
    for _ in 0..5 {
        if let Ok(n) = listener.GetNotification(id) {
            return Some(n);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    None
}

fn show(app: &tauri::AppHandle, n: &UserNotification) {
    match read_notification(n) {
        Ok(notification) => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = crate::center(&window);
            }
            let _ = app.emit("notification", notification);
        }
        Err(e) => eprintln!("No se pudo leer el aviso: {e}"),
    }
}

#[tauri::command(async)]
pub fn get_notifications() -> Result<Vec<Notification>, String> {
    let listener = UserNotificationListener::Current().map_err(|e| e.to_string())?;
    let access = listener.RequestAccessAsync().and_then(|op| op.join()).map_err(|e| e.to_string())?;
    if access != UserNotificationListenerAccessStatus::Allowed {
        return Err("Sin permiso para leer notificaciones".to_string());
    }

    let list = listener
        .GetNotificationsAsync(NotificationKinds::Toast)
        .and_then(|op| op.join())
        .map_err(|e| e.to_string())?;

    let mut result = Vec::new();
    for n in &list {
        if let Ok(notification) = read_notification(&n) {
            result.push(notification);
        }
    }
    Ok(result)
}