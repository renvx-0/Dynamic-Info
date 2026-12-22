use windows::{
    Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
        UI::{
            Shell::{IShellItem, SHCreateItemFromParsingName, ShellExecuteW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::{Error, HSTRING, Result, h},
};

#[tauri::command(async)]
pub fn open_app(app_id: String) -> std::result::Result<(), String> {
    std::thread::spawn(move || unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = launch(&app_id);
        CoUninitialize();
        result
    })
    .join()
    .map_err(|_| "Falló el hilo que abre la app".to_string())?
    .map_err(|e| format!("No se pudo abrir la app: {e}"))
}

fn launch(app_id: &str) -> Result<()> {
    let path = HSTRING::from(format!("shell:AppsFolder\\{app_id}"));
    unsafe {
        let _: IShellItem = SHCreateItemFromParsingName(&path, None)?;
        let code = ShellExecuteW(None, h!("open"), &path, None, None, SW_SHOWNORMAL);
        if code.0 as isize <= 32 {
            return Err(Error::from_thread());
        }
    }
    Ok(())
}
