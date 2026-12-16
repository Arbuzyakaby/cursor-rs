//! WinAPI wrapper for loading `.cur`/`.ani` files, replacing/restoring Windows system cursors,
//! and applying native Windows 11 DWM titlebar styling.

/// Individual standard Windows system cursor roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CursorRole {
    Normal,
    IBeam,
    Wait,
    Cross,
    Up,
    SizeNwSe,
    SizeNeSw,
    SizeWe,
    SizeNs,
    SizeAll,
    No,
    Hand,
    AppStarting,
}

impl CursorRole {
    pub const ALL: &'static [CursorRole] = &[
        CursorRole::Normal,
        CursorRole::Hand,
        CursorRole::IBeam,
        CursorRole::AppStarting,
        CursorRole::Wait,
        CursorRole::Cross,
        CursorRole::SizeAll,
        CursorRole::SizeNs,
        CursorRole::SizeWe,
        CursorRole::SizeNwSe,
        CursorRole::SizeNeSw,
        CursorRole::Up,
        CursorRole::No,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal Select",
            Self::Hand => "Link Select (Hand)",
            Self::IBeam => "Text Select (I-Beam)",
            Self::AppStarting => "Working in Background",
            Self::Wait => "Busy (Wait)",
            Self::Cross => "Precision Select",
            Self::SizeAll => "Move",
            Self::SizeNs => "Vertical Resize",
            Self::SizeWe => "Horizontal Resize",
            Self::SizeNwSe => "Diagonal Resize 1",
            Self::SizeNeSw => "Diagonal Resize 2",
            Self::Up => "Alternate Select",
            Self::No => "Unavailable",
        }
    }

    pub fn code_name(self) -> &'static str {
        match self {
            Self::Normal => "OCR_NORMAL",
            Self::Hand => "OCR_HAND",
            Self::IBeam => "OCR_IBEAM",
            Self::AppStarting => "OCR_APPSTARTING",
            Self::Wait => "OCR_WAIT",
            Self::Cross => "OCR_CROSS",
            Self::SizeAll => "OCR_SIZEALL",
            Self::SizeNs => "OCR_SIZENS",
            Self::SizeWe => "OCR_SIZEWE",
            Self::SizeNwSe => "OCR_SIZENWSE",
            Self::SizeNeSw => "OCR_SIZENESW",
            Self::Up => "OCR_UP",
            Self::No => "OCR_NO",
        }
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::{OsStr, OsString, c_void};
    use std::mem::size_of;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::{Path, PathBuf};
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::{BOOL, FALSE, GetLastError, HWND, TRUE};
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_ROUND, DwmSetWindowAttribute,
    };
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR,
        OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DestroyCursor, FindWindowW, LoadCursorFromFileW, OCR_APPSTARTING, OCR_CROSS, OCR_HAND,
        OCR_IBEAM, OCR_NO, OCR_NORMAL, OCR_SIZEALL, OCR_SIZENESW, OCR_SIZENS, OCR_SIZENWSE,
        OCR_SIZEWE, OCR_UP, OCR_WAIT, SPI_SETCURSORS, SYSTEM_CURSOR_ID, SetSystemCursor,
        SystemParametersInfoW,
    };

    use super::CursorRole;

    fn role_to_id(role: CursorRole) -> SYSTEM_CURSOR_ID {
        match role {
            CursorRole::Normal => OCR_NORMAL,
            CursorRole::IBeam => OCR_IBEAM,
            CursorRole::Wait => OCR_WAIT,
            CursorRole::Cross => OCR_CROSS,
            CursorRole::Up => OCR_UP,
            CursorRole::SizeNwSe => OCR_SIZENWSE,
            CursorRole::SizeNeSw => OCR_SIZENESW,
            CursorRole::SizeWe => OCR_SIZEWE,
            CursorRole::SizeNs => OCR_SIZENS,
            CursorRole::SizeAll => OCR_SIZEALL,
            CursorRole::No => OCR_NO,
            CursorRole::Hand => OCR_HAND,
            CursorRole::AppStarting => OCR_APPSTARTING,
        }
    }

    pub(super) fn to_wide_null(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    /// Loads a `.cur` or `.ani` file and applies it to `OCR_NORMAL` (or all standard cursor roles).
    pub fn apply_cursor_file(path: &Path, all_roles: bool) -> Result<(), String> {
        if all_roles {
            apply_cursor_to_roles(path, CursorRole::ALL)
        } else {
            apply_cursor_to_roles(path, &[CursorRole::Normal])
        }
    }

    /// Loads a `.cur` or `.ani` file and applies it to the specified Windows cursor roles.
    pub fn apply_cursor_to_roles(path: &Path, roles: &[CursorRole]) -> Result<(), String> {
        if roles.is_empty() {
            return Err("Select at least one cursor role to apply.".into());
        }

        let abs_path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()
                .map_err(|e| format!("Failed to get current directory: {e}"))?
                .join(path)
        };

        if !abs_path.exists() {
            return Err(format!("Cursor file not found: {}", abs_path.display()));
        }

        let wide_path = to_wide_null(abs_path.as_os_str());

        for &role in roles {
            let cursor_id = role_to_id(role);
            // Load a fresh handle for each cursor role because `SetSystemCursor` takes ownership
            // and destroys the handle (also preserves animation frames for `.ani` cursors).
            let hcur = unsafe { LoadCursorFromFileW(wide_path.as_ptr()) };
            if hcur.is_null() {
                let err = unsafe { GetLastError() };
                return Err(format!(
                    "LoadCursorFromFileW failed to load '{}' (Win32 error {err})",
                    abs_path.display()
                ));
            }

            let ok = unsafe { SetSystemCursor(hcur, cursor_id) };
            if ok == FALSE {
                let err = unsafe { GetLastError() };
                unsafe { DestroyCursor(hcur) };
                return Err(format!(
                    "SetSystemCursor failed for cursor {} (Win32 error {err})",
                    role.code_name()
                ));
            }
        }

        Ok(())
    }

    /// Applies Windows 11 DWM immersive dark/light mode, rounded corners, and caption color
    /// to the application window matching `window_title`.
    pub fn apply_win11_window_theme(window_title: &str, dark: bool) {
        let wide_title = to_wide_null(OsStr::new(window_title));
        let hwnd: HWND = unsafe { FindWindowW(std::ptr::null(), wide_title.as_ptr()) };
        if hwnd.is_null() {
            return;
        }

        let dark_val: BOOL = if dark { TRUE } else { FALSE };
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                &dark_val as *const BOOL as *const c_void,
                size_of::<BOOL>() as u32,
            );

            let corner_pref = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                &corner_pref as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            );

            // COLORREF is 0x00BBGGRR: match Win11 Mica surface (#1C1C1C dark / #F3F3F3 light).
            let caption_color: u32 = if dark { 0x001C_1C1C } else { 0x00F3_F3F3 };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_CAPTION_COLOR as u32,
                &caption_color as *const u32 as *const c_void,
                size_of::<u32>() as u32,
            );
        }
    }

    /// Restores the user's configured Windows system cursor scheme.
    pub fn restore_system_cursors() -> Result<(), String> {
        let ok = unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0) };
        if ok == FALSE {
            let err = unsafe { GetLastError() };
            return Err(format!(
                "SystemParametersInfoW(SPI_SETCURSORS) failed (Win32 error {err})"
            ));
        }
        Ok(())
    }

    unsafe extern "system" fn ctrl_handler(_ctrl_type: u32) -> BOOL {
        let _ = restore_system_cursors();
        // Return FALSE so the default handler terminates the process after restoration.
        FALSE
    }

    /// Registers a console Ctrl+C / close handler that restores system cursors before exit.
    pub fn install_ctrlc_restore_handler() {
        unsafe {
            let _ = SetConsoleCtrlHandler(Some(ctrl_handler), TRUE);
        }
    }

    fn utf16_z_to_path(buf: &[u16]) -> PathBuf {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        PathBuf::from(OsString::from_wide(&buf[..len]))
    }

    /// Opens a native Windows "Save As" dialog for `.cur` or `.ani`.
    pub fn pick_save_cursor_path(animated: bool, default_name: &str) -> Option<PathBuf> {
        let mut file_buf = vec![0u16; 1024];
        for (dst, src) in file_buf
            .iter_mut()
            .zip(OsStr::new(default_name).encode_wide())
        {
            *dst = src;
        }

        let filter: Vec<u16> = if animated {
            "Animated Cursor (*.ani)\0*.ani\0All Files (*.*)\0*.*\0\0"
                .encode_utf16()
                .collect()
        } else {
            "Windows Cursor (*.cur)\0*.cur\0All Files (*.*)\0*.*\0\0"
                .encode_utf16()
                .collect()
        };
        let def_ext: Vec<u16> = if animated {
            "ani\0".encode_utf16().collect()
        } else {
            "cur\0".encode_utf16().collect()
        };

        let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
        ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        ofn.lpstrFilter = filter.as_ptr();
        ofn.lpstrFile = file_buf.as_mut_ptr();
        ofn.nMaxFile = file_buf.len() as u32;
        ofn.lpstrDefExt = def_ext.as_ptr();
        ofn.Flags = OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR;

        let ok = unsafe { GetSaveFileNameW(&mut ofn) };
        if ok != 0 {
            Some(utf16_z_to_path(&file_buf))
        } else {
            None
        }
    }

    /// Opens a native Windows "Open File" dialog for `.cur` or `.ani`.
    pub fn pick_open_cursor_path() -> Option<PathBuf> {
        let mut file_buf = vec![0u16; 1024];
        let filter: Vec<u16> =
            "Windows Cursors (*.cur;*.ani)\0*.cur;*.ani\0All Files (*.*)\0*.*\0\0"
                .encode_utf16()
                .collect();

        let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
        ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        ofn.lpstrFilter = filter.as_ptr();
        ofn.lpstrFile = file_buf.as_mut_ptr();
        ofn.nMaxFile = file_buf.len() as u32;
        ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

        let ok = unsafe { GetOpenFileNameW(&mut ofn) };
        if ok != 0 {
            Some(utf16_z_to_path(&file_buf))
        } else {
            None
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use std::path::{Path, PathBuf};

    use super::CursorRole;

    pub fn apply_cursor_file(_path: &Path, _all_roles: bool) -> Result<(), String> {
        Err("Replacing the system cursor via WinAPI is only supported on Windows.".into())
    }

    pub fn apply_cursor_to_roles(_path: &Path, _roles: &[CursorRole]) -> Result<(), String> {
        Err("Replacing the system cursor via WinAPI is only supported on Windows.".into())
    }

    pub fn apply_win11_window_theme(_window_title: &str, _dark: bool) {}

    pub fn restore_system_cursors() -> Result<(), String> {
        Err("Restoring the system cursor is only supported on Windows.".into())
    }

    pub fn install_ctrlc_restore_handler() {}

    pub fn pick_save_cursor_path(_animated: bool, _default_name: &str) -> Option<PathBuf> {
        None
    }

    pub fn pick_open_cursor_path() -> Option<PathBuf> {
        None
    }
}

pub use imp::{
    apply_cursor_file, apply_cursor_to_roles, apply_win11_window_theme,
    install_ctrlc_restore_handler, pick_open_cursor_path, pick_save_cursor_path,
    restore_system_cursors,
};

#[cfg(all(test, windows))]
mod tests {
    use super::imp::to_wide_null;
    use crate::format::{encode_ani, encode_cur};
    use crate::render::{CursorStyle, Rgb, render_animation, render_frame};
    use std::fs;
    use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyCursor, LoadCursorFromFileW};

    #[test]
    fn winapi_loads_generated_cur_and_ani() {
        let color = Rgb::from_hex("#00E5FF").unwrap();
        let tmp = std::env::temp_dir();

        // Test .cur
        let cur_path = tmp.join("cursor_rs_test.cur");
        let cur_bytes = encode_cur(&render_frame(CursorStyle::Modern, 48, color, 0.0));
        fs::write(&cur_path, cur_bytes).unwrap();
        let wide = to_wide_null(cur_path.as_os_str());
        let hcur = unsafe { LoadCursorFromFileW(wide.as_ptr()) };
        let _ = fs::remove_file(&cur_path);
        assert!(!hcur.is_null(), "WinAPI LoadCursorFromFileW failed on generated .cur");
        unsafe { DestroyCursor(hcur) };

        // Test .ani
        let ani_path = tmp.join("cursor_rs_test.ani");
        let frames = render_animation(CursorStyle::Neon, 48, color, 12);
        let ani_bytes = encode_ani(&frames, 3);
        fs::write(&ani_path, ani_bytes).unwrap();
        let wide = to_wide_null(ani_path.as_os_str());
        let hani = unsafe { LoadCursorFromFileW(wide.as_ptr()) };
        let _ = fs::remove_file(&ani_path);
        assert!(!hani.is_null(), "WinAPI LoadCursorFromFileW failed on generated .ani");
        unsafe { DestroyCursor(hani) };
    }
}
