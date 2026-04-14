/// Windows'ta aktif pencerenin tam ekran olup olmadığını kontrol eder.
pub fn is_fullscreen_active() -> bool {
    #[cfg(target_os = "windows")]
    unsafe {
        let hwnd = windows_get_foreground_window();
        if hwnd == 0 { return false; }
        let (w, h) = windows_get_window_size(hwnd);
        let (sw, sh) = windows_get_screen_size();
        w >= sw && h >= sh
    }
    #[cfg(not(target_os = "windows"))]
    { false }
}

#[cfg(target_os = "windows")]
unsafe fn windows_get_foreground_window() -> isize {
    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> isize;
    }
    GetForegroundWindow()
}

#[cfg(target_os = "windows")]
unsafe fn windows_get_window_size(hwnd: isize) -> (i32, i32) {
    #[repr(C)]
    struct RECT { left: i32, top: i32, right: i32, bottom: i32 }
    #[link(name = "user32")]
    extern "system" {
        fn GetWindowRect(hwnd: isize, rect: *mut RECT) -> i32;
    }
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    GetWindowRect(hwnd, &mut rect);
    (rect.right - rect.left, rect.bottom - rect.top)
}

#[cfg(target_os = "windows")]
unsafe fn windows_get_screen_size() -> (i32, i32) {
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(n_index: i32) -> i32;
    }
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;
    (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
}

/// Fullscreen state'i polling ile izler ve değişince callback'i çağırır.
pub fn start_fullscreen_watcher<F>(mut on_change: F) -> tauri::async_runtime::JoinHandle<()>
where
    F: FnMut(bool) + Send + 'static,
{
    tauri::async_runtime::spawn(async move {
        let mut last_state = false;
        loop {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            let current = is_fullscreen_active();
            if current != last_state {
                last_state = current;
                on_change(current);
            }
        }
    })
}
