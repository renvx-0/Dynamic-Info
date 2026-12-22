use crate::tint::Tint;
use windows::{
    Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
    },
    core::{HSTRING, PCWSTR, w},
};

const MOD: &str = r"SOFTWARE\Windhawk\Engine\Mods\ios-tinted-icons";

pub fn icon_tint() -> Option<Tint> {
    let key = HSTRING::from(MOD);
    if number(HKEY_LOCAL_MACHINE, &key, w!("Disabled"))? != 0 {
        return None;
    }

    let settings = HSTRING::from(format!(r"{MOD}\Settings"));
    let read = |name| text(&settings, name).unwrap_or_default();
    let custom = u32::from_str_radix(read(w!("customColor")).trim().trim_start_matches('#'), 16).unwrap_or(0x3A7BD5);
    let accent = number(HKEY_CURRENT_USER, &HSTRING::from(r"Software\Microsoft\Windows\DWM"), w!("AccentColor"))
        .map_or(0x3478C0, |abgr| abgr.swap_bytes() >> 8);
    let brightness = number(HKEY_LOCAL_MACHINE, &settings, w!("brightness")).unwrap_or(0) as i32;

    Tint::new(&read(w!("style")), &read(w!("palette")), custom, accent, brightness)
}

fn number(root: HKEY, key: &HSTRING, name: PCWSTR) -> Option<u32> {
    let mut value = 0u32;
    let mut size = 4;
    unsafe { RegGetValueW(root, key, name, RRF_RT_REG_DWORD, None, Some((&raw mut value).cast()), Some(&mut size)) }
        .ok()
        .ok()?;
    Some(value)
}

fn text(key: &HSTRING, name: PCWSTR) -> Option<String> {
    let mut buffer = [0u16; 64];
    let mut size = size_of_val(&buffer) as u32;
    unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, key, name, RRF_RT_REG_SZ, None, Some(buffer.as_mut_ptr().cast()), Some(&mut size))
    }
    .ok()
    .ok()?;
    Some(String::from_utf16_lossy(&buffer).trim_end_matches('\0').to_string())
}
