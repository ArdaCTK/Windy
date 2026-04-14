/// Widget pencerelerine Windows'a özgü stil uygular:
/// - WS_EX_TOOLWINDOW  → görev çubuğu + Alt+Tab'dan gizler
/// - WS_EX_APPWINDOW   → taskbar'a zorla göster bayrağını kaldır
/// - HWND_BOTTOM       → masaüstü seviyesine gönder

#[cfg(target_os = "windows")]
pub fn apply_desktop_style(hwnd_val: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos,
        GWL_EXSTYLE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOACTIVATE, SWP_FRAMECHANGED,
        HWND_BOTTOM,
    };

    const WS_EX_TOOLWINDOW: isize = 0x00000080;
    const WS_EX_APPWINDOW:  isize = 0x00040000;

    let hwnd = HWND(hwnd_val as *mut core::ffi::c_void);
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        // WS_EX_TOOLWINDOW ekle (taskbar+alt-tab gizle), WS_EX_APPWINDOW kaldır
        let new_ex = (ex | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex);

        SetWindowPos(
            hwnd,
            HWND_BOTTOM,
            0, 0, 0, 0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        ).unwrap_or(());
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_desktop_style(_hwnd_val: isize) {}
