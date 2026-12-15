//! WinAPI wrapper for loading `.cur`/`.ani` files and replacing/restoring Windows system cursors.

#[cfg(windows)]
mod imp {
    use std::ffi::{OsStr, OsString};
    use std::mem::size_of;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::{Path, PathBuf};
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::{BOOL, FALSE, GetLastError, TRUE};
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR,
        OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DestroyCursor, LoadCursorFromFileW, OCR_APPSTARTING, OCR_CROSS, OCR_HAND, OCR_IBEAM,
        OCR_NO, OCR_NORMAL, OCR_SIZEALL, OCR_SIZENESW, OCR_SIZENS, OCR_SIZENWSE, OCR_SIZEWE,
        OCR_UP, OCR_WAIT, SPI_SETCURSORS, SYSTEM_CURSOR_ID, SetSystemCursor, SystemParametersInfoW,
    };

    const ALL_CURSOR_IDS: &[SYSTEM_CURSOR_ID] = &[
        OCR_NORMAL,
        OCR_IBEAM,
        OCR_WAIT,
        OCR_CROSS,
        OCR_UP,
        OCR_SIZENWSE,
        OCR_SIZENESW,
        OCR_SIZEWE,
        OCR_SIZENS,
        OCR_SIZEALL,
        OCR_NO,
        OCR_HAND,
        OCR_APPSTARTING,
    ];

    pub(super) fn to_wide_null(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    /// Loads a `.cur` or `.ani` file and applies it to `OCR_NORMAL` (or all standard cursor roles).
    pub fn apply_cursor_file(path: &Path, all_roles: bool) -> Result<(), String> {
        let abs_path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()
                .map_err(|e| format!("Не удалось получить текущую директорию: {e}"))?
                .join(path)
        };

        if !abs_path.exists() {
            return Err(format!("Файл курсора не найден: {}", abs_path.display()));
        }

        let wide_path = to_wide_null(abs_path.as_os_str());
        let ids: &[SYSTEM_CURSOR_ID] = if all_roles {
            ALL_CURSOR_IDS
        } else {
            &[OCR_NORMAL]
        };

        for &cursor_id in ids {
            // Load a fresh handle for each cursor role because `SetSystemCursor` takes ownership
            // and destroys the handle (also preserves animation frames for `.ani` cursors).
            let hcur = unsafe { LoadCursorFromFileW(wide_path.as_ptr()) };
            if hcur.is_null() {
                let err = unsafe { GetLastError() };
                return Err(format!(
                    "LoadCursorFromFileW не смог загрузить '{}' (Win32 error {err})",
                    abs_path.display()
                ));
            }

            let ok = unsafe { SetSystemCursor(hcur, cursor_id) };
            if ok == FALSE {
                let err = unsafe { GetLastError() };
                unsafe { DestroyCursor(hcur) };
                return Err(format!(
                    "SetSystemCursor не смог установить курсор ID={cursor_id} (Win32 error {err})"
                ));
            }
        }

        Ok(())
    }

    /// Restores the user's configured Windows system cursor scheme.
    pub fn restore_system_cursors() -> Result<(), String> {
        let ok = unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0) };
        if ok == FALSE {
            let err = unsafe { GetLastError() };
            return Err(format!(
                "SystemParametersInfoW(SPI_SETCURSORS) завершился ошибкой (Win32 error {err})"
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

    pub fn apply_cursor_file(_path: &Path, _all_roles: bool) -> Result<(), String> {
        Err("Замена системного курсора через WinAPI поддерживается только на Windows.".into())
    }

    pub fn restore_system_cursors() -> Result<(), String> {
        Err("Восстановление системного курсора поддерживается только на Windows.".into())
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
    apply_cursor_file, install_ctrlc_restore_handler, pick_open_cursor_path, pick_save_cursor_path,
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
