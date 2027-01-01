#[cfg(windows)]
use std::path::PathBuf;
#[cfg(windows)]
use std::sync::OnceLock;

#[cfg(windows)]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

#[cfg(windows)]
use super::icons::render_logo_rgba;

#[cfg(windows)]
static TRANSPARENT_HICON: OnceLock<isize> = OnceLock::new();
#[cfg(windows)]
static TASKBAR_HICON: OnceLock<isize> = OnceLock::new();

pub fn set_app_user_model_id(_appid: &str) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
        let wide: Vec<u16> = _appid.encode_utf16().chain(std::iter::once(0)).collect();
        let _ = SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
    }
}

#[cfg(windows)]
pub fn extract_hwnd_from_window(window: &impl HasWindowHandle) -> Option<isize> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

pub fn apply_dwm_titlebar(hwnd: isize) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
        // Match the top of the sidebar gradient (#121216 -> COLORREF 0x00161212)
        let color: i32 = 0x00161212;
        const DWMWA_CAPTION_COLOR: u32 = 35;
        const DWMWA_TEXT_COLOR: u32 = 36;
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_CAPTION_COLOR,
            (&color as *const i32).cast(),
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_TEXT_COLOR,
            (&color as *const i32).cast(),
            std::mem::size_of::<i32>() as u32,
        );
    }
    let _ = hwnd;
}

#[cfg(windows)]
fn create_hicon_from_rgba(rgba: &[u8], size: i32) -> Option<isize> {
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection,
        DIB_RGB_COLORS, DeleteDC, DeleteObject,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, ICONINFO};

    if rgba.len() != (size * size * 4) as usize {
        return None;
    }

    unsafe {
        let hdc = CreateCompatibleDC(std::ptr::null_mut());
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = size;
        bmi.bmiHeader.biHeight = -size; // top-down DIB
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let hbm_color = CreateDIBSection(
            hdc,
            &bmi,
            DIB_RGB_COLORS,
            &mut bits,
            std::ptr::null_mut(),
            0,
        );
        if hbm_color.is_null() || bits.is_null() {
            if !hdc.is_null() {
                DeleteDC(hdc);
            }
            return None;
        }

        // Convert RGBA -> BGRA
        let dst = std::slice::from_raw_parts_mut(bits as *mut u8, (size * size * 4) as usize);
        for (src_px, dst_px) in rgba.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
            dst_px[0] = src_px[2];
            dst_px[1] = src_px[1];
            dst_px[2] = src_px[0];
            dst_px[3] = src_px[3];
        }

        // 1bpp AND mask (all 0 since 32bpp alpha controls transparency)
        let mask_stride = (((size + 31) / 32) * 4) as usize;
        let mask_bytes = vec![0u8; mask_stride * size as usize];
        let hbm_mask = windows_sys::Win32::Graphics::Gdi::CreateBitmap(
            size,
            size,
            1,
            1,
            mask_bytes.as_ptr().cast(),
        );

        let ii = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };
        let hicon = CreateIconIndirect(&ii);

        if !hbm_mask.is_null() {
            DeleteObject(hbm_mask);
        }
        DeleteObject(hbm_color);
        if !hdc.is_null() {
            DeleteDC(hdc);
        }

        if hicon.is_null() {
            None
        } else {
            Some(hicon as isize)
        }
    }
}

#[cfg(windows)]
fn resolve_ico_path() -> Option<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            roots.push(dir.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd);
    }
    for root in roots {
        let candidate = root.join("assets").join("orbit.ico");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(windows)]
fn get_taskbar_hicon(hwnd: isize) -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        ICON_BIG, IMAGE_ICON, LR_LOADFROMFILE, LoadImageW, SendMessageW, WM_GETICON,
    };

    *TASKBAR_HICON.get_or_init(|| {
        let rgba = render_logo_rgba(256);
        if let Some(h) = create_hicon_from_rgba(&rgba, 256) {
            return h;
        }
        if let Some(ico) = resolve_ico_path() {
            let wide: Vec<u16> = ico
                .to_string_lossy()
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let h = unsafe {
                LoadImageW(
                    std::ptr::null_mut(),
                    wide.as_ptr(),
                    IMAGE_ICON,
                    256,
                    256,
                    LR_LOADFROMFILE,
                )
            };
            if !h.is_null() {
                return h as isize;
            }
        }
        unsafe { SendMessageW(hwnd as _, WM_GETICON, ICON_BIG as usize, 0) }
    })
}

pub fn hide_titlebar_icon(hwnd: isize) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            CreateIcon, ICON_SMALL, SendMessageW, WM_SETICON,
        };
        let hicon = *TRANSPARENT_HICON.get_or_init(|| {
            let and_mask = [0xFFu8; 32];
            let xor_mask = [0x00u8; 32];
            CreateIcon(
                std::ptr::null_mut(),
                16,
                16,
                1,
                1,
                and_mask.as_ptr(),
                xor_mask.as_ptr(),
            ) as isize
        });
        if hicon != 0 {
            SendMessageW(hwnd as _, WM_SETICON, ICON_SMALL as usize, hicon);
        }
    }
    let _ = hwnd;
}

pub fn set_taskbar_icon(hwnd: isize) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GCLP_HICON, ICON_BIG, SendMessageW, SetClassLongPtrW, WM_SETICON,
        };
        let taskbar_hicon = get_taskbar_hicon(hwnd);
        if taskbar_hicon != 0 {
            SendMessageW(hwnd as _, WM_SETICON, ICON_BIG as usize, taskbar_hicon);
            SetClassLongPtrW(hwnd as _, GCLP_HICON, taskbar_hicon);
        }
    }
    let _ = hwnd;
}
