use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds, UserNotification};
use tauri::Emitter;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{UserNotificationChangedEventArgs, UserNotificationChangedKind};
use windows::core::Ref;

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
    let reader = listener.clone();

    let handler = TypedEventHandler::new(move |_, args: Ref<UserNotificationChangedEventArgs>| {
        let args = args.ok()?;
        if args.ChangeKind()? == UserNotificationChangedKind::Added {
            let notification = reader
            .GetNotification(args.UserNotificationId()?)
            .and_then(|n| read_notification(&n))
            .inspect_err(|e| eprintln!("No se pudo leer el aviso: {e}"))?;
            let _ = app.emit("notification", notification);
        }
        Ok(())
    });

    listener.NotificationChanged(&handler)?;
    Ok(())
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