use std::{collections::BTreeMap, sync::Mutex};
use windows::{
    Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize},
        UI::{
            Shell::{
                BHID_EnumItems, IEnumShellItems, IShellItem, SHCreateItemFromParsingName, SIGDN,
                SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING, ShellExecuteW,
            },
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::{Error, HSTRING, Result, h},
};

#[tauri::command(async)]
pub fn open_app(app_id: String, app: String) -> std::result::Result<(), String> {
    std::thread::spawn(move || unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = launch(&app_id, &app);
        CoUninitialize();
        result
    })
    .join()
    .map_err(|_| "Falló el hilo que abre la app".to_string())?
    .map_err(|e| format!("No se pudo abrir la app: {e}"))
}

static FOUND: Mutex<BTreeMap<String, HSTRING>> = Mutex::new(BTreeMap::new());

pub fn app_path(app_id: &str, app: &str) -> Result<HSTRING> {
    let path = HSTRING::from(format!("shell:AppsFolder\\{app_id}"));
    match unsafe { SHCreateItemFromParsingName::<_, _, IShellItem>(&path, None) } {
        Ok(_) => Ok(path),
        Err(e) => {
            let mut found = FOUND.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(path) = found.get(app_id) {
                return Ok(path.clone());
            }
            let path = find_by_name(app)?.ok_or(e)?;
            found.insert(app_id.to_string(), path.clone());
            Ok(path)
        }
    }
}

fn find_by_name(app: &str) -> Result<Option<HSTRING>> {
    unsafe {
        let folder: IShellItem = SHCreateItemFromParsingName(h!("shell:AppsFolder"), None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut item = [None];
            items.Next(&mut item, None)?;
            let [Some(item)] = item else { return Ok(None) };
            if display_name(&item, SIGDN_NORMALDISPLAY).is_ok_and(|name| name == app) {
                let id = display_name(&item, SIGDN_PARENTRELATIVEPARSING)?;
                return Ok(Some(HSTRING::from(format!("shell:AppsFolder\\{id}"))));
            }
        }
    }
}

fn display_name(item: &IShellItem, kind: SIGDN) -> Result<String> {
    unsafe {
        let text = item.GetDisplayName(kind)?;
        let name = String::from_utf16_lossy(text.as_wide());
        CoTaskMemFree(Some(text.0.cast()));
        Ok(name)
    }
}

fn launch(app_id: &str, app: &str) -> Result<()> {
    let path = app_path(app_id, app)?;
    unsafe {
        let code = ShellExecuteW(None, h!("open"), &path, None, None, SW_SHOWNORMAL);
        if code.0 as isize <= 32 {
            return Err(Error::from_thread());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_apps_with_unknown_id_by_name() {
        let explorer = "shell:AppsFolder\\Microsoft.Windows.Explorer";
        let item: IShellItem = unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            SHCreateItemFromParsingName(&HSTRING::from(explorer), None).unwrap()
        };
        let name = display_name(&item, SIGDN_NORMALDISPLAY).unwrap();

        assert_eq!(app_path("Microsoft.Windows.Explorer", "otro nombre").unwrap(), explorer);
        assert_eq!(app_path("id.que.no.existe", &name).unwrap(), explorer);
        assert!(app_path("otro.id.que.no.existe", "app que no existe").is_err());
    }
}
