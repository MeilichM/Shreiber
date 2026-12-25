//! Shreiber's icons while it runs: the quill in the tray and, on Windows, the window's icon in the
//! taskbar, both following the taskbar's light or dark mode. The pictures are made from SVG by
//! `scripts/icons.mjs`. The program file, and so its shortcuts, always has the dark icon.
use tauri::{image::Image, include_image};

/// The tray's quill: black, for the menu bar to color (a template image).
#[cfg(target_os = "macos")]
pub fn tray() -> Image<'static> {
    include_image!("icons/tray/mac-36.png")
}

/// The tray's quill: Linux panels don't tell their color, so one that reads on dark and light.
#[cfg(target_os = "linux")]
pub fn tray() -> Image<'static> {
    include_image!("icons/tray/any-48.png")
}

#[cfg(windows)]
pub use windows::{follow_theme, tray};

#[cfg(windows)]
mod windows {
    use super::{Image, include_image};
    use std::ptr::null_mut;
    use tauri::{AppHandle, Manager};
    use windows_sys::{
        Win32::{
            System::Registry::{
                HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, REG_NOTIFY_CHANGE_LAST_SET, RRF_RT_REG_DWORD,
                RegCloseKey, RegGetValueW, RegNotifyChangeKeyValue, RegOpenKeyExW,
            },
            UI::WindowsAndMessaging::{
                CreateIconFromResourceEx, GetSystemMetrics, ICON_BIG, ICON_SMALL, LR_DEFAULTCOLOR,
                SM_CXICON, SM_CXSMICON, SendMessageW, WM_SETICON,
            },
        },
        core::{PCWSTR, w},
    };

    /// Windows' light and dark settings; the taskbar's is separate from the apps'.
    const PERSONALIZE: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");

    macro_rules! window_icons {
        ($mode:literal) => {
            [
                (16, include_bytes!(concat!("../icons/window/", $mode, "-16.png"))),
                (24, include_bytes!(concat!("../icons/window/", $mode, "-24.png"))),
                (32, include_bytes!(concat!("../icons/window/", $mode, "-32.png"))),
                (48, include_bytes!(concat!("../icons/window/", $mode, "-48.png"))),
                (64, include_bytes!(concat!("../icons/window/", $mode, "-64.png"))),
            ]
        };
    }
    static DARK: [(i32, &[u8]); 5] = window_icons!("dark");
    static LIGHT: [(i32, &[u8]); 5] = window_icons!("light");

    fn taskbar_is_light() -> bool {
        let (mut value, mut size) = (0u32, 4u32);
        let read = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                PERSONALIZE,
                w!("SystemUsesLightTheme"),
                RRF_RT_REG_DWORD,
                null_mut(),
                (&raw mut value).cast(),
                &mut size,
            )
        };
        read == 0 && value != 0
    }

    /// The tray's quill for the taskbar as it is now, at the size Windows shows it.
    pub fn tray() -> Image<'static> {
        let size = unsafe { GetSystemMetrics(SM_CXSMICON) };
        match (taskbar_is_light(), size) {
            (false, ..=16) => include_image!("icons/tray/on-dark-16.png"),
            (false, ..=20) => include_image!("icons/tray/on-dark-20.png"),
            (false, ..=24) => include_image!("icons/tray/on-dark-24.png"),
            (false, ..=32) => include_image!("icons/tray/on-dark-32.png"),
            (false, _) => include_image!("icons/tray/on-dark-48.png"),
            (true, ..=16) => include_image!("icons/tray/on-light-16.png"),
            (true, ..=20) => include_image!("icons/tray/on-light-20.png"),
            (true, ..=24) => include_image!("icons/tray/on-light-24.png"),
            (true, ..=32) => include_image!("icons/tray/on-light-32.png"),
            (true, _) => include_image!("icons/tray/on-light-48.png"),
        }
    }

    /// Give the window its icon for the taskbar as it is now: the small one and the taskbar's.
    /// (Tauri's own `set_icon` sets only the small one.)
    fn set_window_icon(app: &AppHandle) {
        let Some(window) = app.get_webview_window("main") else { return };
        let Ok(hwnd) = window.hwnd() else { return };
        let icons = if taskbar_is_light() { &LIGHT } else { &DARK };
        for (kind, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
            unsafe {
                let size = GetSystemMetrics(metric);
                let (_, png) = icons.iter().find(|(s, _)| *s >= size).unwrap_or(&icons[4]);
                // An icon resource may be a PNG; 0x30000 is the resource version Windows asks for.
                let icon = CreateIconFromResourceEx(
                    png.as_ptr(),
                    png.len() as u32,
                    1,
                    0x0003_0000,
                    size,
                    size,
                    LR_DEFAULTCOLOR,
                );
                if !icon.is_null() {
                    SendMessageW(hwnd.0 as _, WM_SETICON, kind as usize, icon as isize);
                }
            }
        }
    }

    /// Set the window's icon, then change it and the tray's whenever the taskbar changes between
    /// light and dark.
    pub fn follow_theme(app: &AppHandle) {
        set_window_icon(app);
        let app = app.clone();
        std::thread::spawn(move || {
            let mut key: HKEY = null_mut();
            if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, PERSONALIZE, 0, KEY_NOTIFY, &mut key) } != 0 {
                return;
            }
            let mut shown = taskbar_is_light();
            // Waits here until a value under the key changes.
            while unsafe { RegNotifyChangeKeyValue(key, 0, REG_NOTIFY_CHANGE_LAST_SET, null_mut(), 0) } == 0 {
                let light = taskbar_is_light();
                if light == shown {
                    continue;
                }
                shown = light;
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || {
                    set_window_icon(&handle);
                    if let Some(tray) = handle.tray_by_id("main") {
                        let _ = tray.set_icon(Some(super::tray()));
                    }
                });
            }
            unsafe { RegCloseKey(key) };
        });
    }
}
