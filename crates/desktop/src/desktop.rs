//! Win32 glue: put a window behind the desktop icons, detect fullscreen apps,
//! and restore the static wallpaper on exit.
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{CloseHandle, BOOL, HANDLE, HWND, LPARAM, POINT, RECT, SYSTEMTIME, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_LBUTTON, VK_MENU};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const TITLE: &str = "rwall-surface";

/// Serializes overlapping launches (startup + Settings Restart) until windows are ready.
pub struct StartupLock {
    handle: HANDLE,
    owned: bool,
}

impl Drop for StartupLock {
    fn drop(&mut self) {
        unsafe {
            if self.owned {
                ReleaseMutex(self.handle);
            }
            if !self.handle.is_null() {
                CloseHandle(self.handle);
            }
        }
    }
}

pub fn acquire_startup_lock(timeout_ms: u32) -> Option<StartupLock> {
    let name = wide("Local\\rwall-startup");
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if handle.is_null() {
            return None;
        }
        let r = WaitForSingleObject(handle, timeout_ms);
        let owned = r == WAIT_OBJECT_0 || r == WAIT_ABANDONED;
        if !owned {
            CloseHandle(handle);
            return None;
        }
        Some(StartupLock { handle, owned })
    }
}

pub fn is_window(hwnd: HWND) -> bool {
    unsafe { !hwnd.is_null() && IsWindow(hwnd) != 0 }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

unsafe fn find(parent: HWND, after: HWND, class: &str) -> HWND {
    FindWindowExW(parent, after, wide(class).as_ptr(), std::ptr::null())
}

unsafe extern "system" fn find_worker(top: HWND, out: LPARAM) -> BOOL {
    if !find(top, null_mut(), "SHELLDLL_DefView").is_null() {
        // classic layout: the WorkerW that comes right after the icon host is the wallpaper
        // layer. On newer Windows (24H2+) the icons stay in Progman and the next WorkerW is a
        // small hidden helper window: drawing into it shows nothing, so only take a visible
        // one that covers a screen (otherwise attach() uses the 24H2 layout).
        let w = find(null_mut(), top, "WorkerW");
        *(out as *mut HWND) = if is_wallpaper_layer(w) { w } else { null_mut() };
    }
    1
}

/// A visible window at least 200 px each way: the real wallpaper layer, not a helper window.
unsafe fn is_wallpaper_layer(w: HWND) -> bool {
    if w.is_null() || IsWindowVisible(w) == 0 {
        return false;
    }
    let mut r: RECT = std::mem::zeroed();
    GetWindowRect(w, &mut r);
    r.right - r.left >= 200 && r.bottom - r.top >= 200
}

unsafe extern "system" fn has_icon_view(top: HWND, out: LPARAM) -> BOOL {
    let dv = find(top, null_mut(), "SHELLDLL_DefView");
    if !dv.is_null() && IsWindowVisible(dv) != 0 && IsWindowVisible(top) != 0 {
        *(out as *mut bool) = true;
        return 0; // found, stop
    }
    1
}

/// On Windows 11 24H2+, Explorer keeps `SHELLDLL_DefView` and `WorkerW` as siblings under
/// `Progman`. Verify our window sits after `SHELLDLL_DefView` and before any visible wallpaper
/// `WorkerW` so Explorer cannot push a static wallpaper layer in front of us unnoticed.
unsafe fn is_above_progman_worker(progman: HWND, hwnd: HWND) -> bool {
    let defview = find(progman, null_mut(), "SHELLDLL_DefView");
    if defview.is_null() {
        return false;
    }
    let mut cur = GetWindow(defview, GW_HWNDNEXT);
    while !cur.is_null() {
        if cur == hwnd {
            return true;
        }
        if class_of(cur) == "WorkerW" && is_wallpaper_layer(cur) {
            return false;
        }
        cur = GetWindow(cur, GW_HWNDNEXT);
    }
    false
}

/// Explorer's desktop (wallpaper + icon layer) is up. Right after sign-in, apps in the Run
/// list can start before it is, and attaching then would leave the wallpaper invisible.
pub fn desktop_ready() -> bool {
    unsafe {
        if find(null_mut(), null_mut(), "Progman").is_null() {
            return false;
        }
        let mut found = false;
        EnumWindows(Some(has_icon_view), &mut found as *mut bool as LPARAM);
        found
    }
}

/// Parent `hwnd` to the desktop wallpaper layer and place it at screen rect (x, y, w, h).
pub fn attach(hwnd: HWND, x: i32, y: i32, w: i32, h: i32) -> Result<(), String> {
    unsafe {
        if hwnd.is_null() || IsWindow(hwnd) == 0 {
            return Err("window was destroyed".into());
        }
        let progman = find(null_mut(), null_mut(), "Progman");
        if progman.is_null() {
            return Err("Progman not found".into());
        }
        // Ask Explorer to spawn the WorkerW layer between wallpaper and icons.
        let mut r = 0usize;
        SendMessageTimeoutW(progman, 0x052C, 0xD, 0x1, SMTO_NORMAL, 1000, &mut r);
        SendMessageTimeoutW(progman, 0x052C, 0, 0, SMTO_NORMAL, 1000, &mut r);

        let mut worker: HWND = null_mut();
        EnumWindows(Some(find_worker), &mut worker as *mut HWND as LPARAM);

        let (parent, insert_after) = if !worker.is_null() {
            (worker, null_mut()) // classic layout (Win10 / Win11 before 24H2)
        } else {
            // 24H2+: WorkerW and the icon view are both children of Progman;
            // our window must sit just below the icon view.
            let defview = find(progman, null_mut(), "SHELLDLL_DefView");
            if defview.is_null() {
                return Err("desktop icon layer not found".into());
            }
            (progman, defview)
        };

        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        SetWindowLongPtrW(hwnd, GWL_STYLE, (style & !(WS_POPUP as isize | WS_CAPTION as isize)) | WS_CHILD as isize);
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_NOACTIVATE as isize | WS_EX_TOOLWINDOW as isize);
        SetParent(hwnd, parent);
        if GetParent(hwnd) != parent {
            return Err("SetParent failed".into());
        }

        // child coordinates are relative to the parent's origin
        let mut pr: RECT = std::mem::zeroed();
        GetWindowRect(parent, &mut pr);
        if SetWindowPos(hwnd, insert_after, x - pr.left, y - pr.top, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED) == 0 {
            return Err("SetWindowPos failed".into());
        }
        if IsWindowVisible(hwnd) == 0 {
            ShowWindow(hwnd, SW_SHOWNA);
        }
        Ok(())
    }
}

/// Is `hwnd` still placed in the desktop's wallpaper layer? Explorer can rebuild that layer
/// after sign-in (or when it restarts), which leaves the wallpaper detached and invisible.
pub fn still_attached(hwnd: HWND) -> bool {
    unsafe {
        if hwnd.is_null() || IsWindow(hwnd) == 0 {
            return false;
        }
        let parent = GetParent(hwnd);
        if parent.is_null() || IsWindow(parent) == 0 || IsWindowVisible(parent) == 0 || IsWindowVisible(hwnd) == 0 {
            return false;
        }
        let progman = find(null_mut(), null_mut(), "Progman");
        if progman.is_null() {
            return true; // Explorer is restarting: wait for it
        }
        if parent == progman {
            return is_above_progman_worker(progman, hwnd); // 24H2 layout
        }
        // classic layout: the WorkerW we sit in must be the current one
        let mut worker: HWND = null_mut();
        EnumWindows(Some(find_worker), &mut worker as *mut HWND as LPARAM);
        if worker.is_null() && !find(progman, null_mut(), "SHELLDLL_DefView").is_null() {
            return false; // Explorer switched to the 24H2 Progman layout
        }
        worker.is_null() || worker == parent
    }
}

/// True when the foreground window is a non-shell window covering its whole monitor.
pub fn fullscreen_app_active() -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() || IsWindowVisible(fg) == 0 {
            return false;
        }
        let mut buf = [0u16; 64];
        let n = GetClassNameW(fg, buf.as_mut_ptr(), buf.len() as i32) as usize;
        let class = String::from_utf16_lossy(&buf[..n]);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            return false;
        }
        let mut wr: RECT = std::mem::zeroed();
        GetWindowRect(fg, &mut wr);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 {
            return false;
        }
        let m = mi.rcMonitor;
        wr.left <= m.left && wr.top <= m.top && wr.right >= m.right && wr.bottom >= m.bottom
    }
}

/// Re-apply the user's static wallpaper so no frozen frame is left behind.
pub fn restore_wallpaper() {
    unsafe {
        let mut buf = [0u16; 520];
        if SystemParametersInfoW(SPI_GETDESKWALLPAPER, buf.len() as u32, buf.as_mut_ptr().cast(), 0) != 0 {
            SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, buf.as_mut_ptr().cast(), SPIF_SENDCHANGE);
        }
    }
}

/// For each wallpaper window: close it (`l` = 0), or just note that one exists (`l` = *mut bool).
unsafe extern "system" fn visit_ours(hwnd: HWND, l: LPARAM) -> BOOL {
    let mut buf = [0u16; 32];
    // InternalGetWindowText reads the title directly. GetWindowTextW would *ask* each other
    // program's window and wait for the answer, so two programs scanning at once (the
    // installer starting the wallpaper and the settings together) froze each other.
    let n = InternalGetWindowText(hwnd, buf.as_mut_ptr(), buf.len() as i32).max(0) as usize;
    if String::from_utf16_lossy(&buf[..n]) == TITLE {
        if l == 0 {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        } else {
            *(l as *mut bool) = true;
        }
    }
    1
}

unsafe extern "system" fn visit_in_children(top: HWND, l: LPARAM) -> BOOL {
    visit_ours(top, l);
    EnumChildWindows(top, Some(visit_ours), l);
    1
}

/// Ask any running instance to quit (its windows live under the desktop, so search children too).
pub fn quit_running() {
    unsafe {
        EnumWindows(Some(visit_in_children), 0);
    }
}

/// Is the wallpaper running?
pub fn is_running() -> bool {
    let mut found = false;
    unsafe {
        EnumWindows(Some(visit_in_children), &mut found as *mut bool as LPARAM);
    }
    found
}

// ---------- start with Windows: HKCU\...\Run\rwall ----------
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_NAME: &str = "rwall";

pub fn startup_enabled() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let mut size = 0u32;
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), wide(RUN_NAME).as_ptr(), RRF_RT_REG_SZ, null_mut(), null_mut(), &mut size) == 0
    }
}

/// Start (or stop starting) this exe with Windows.
pub fn set_startup(on: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    set_startup_for(on, &exe)
}

/// Start (or stop starting) `exe` with Windows (the settings app passes rwall.exe).
pub fn set_startup_for(on: bool, exe: &std::path::Path) -> Result<(), String> {
    use windows_sys::Win32::System::Registry::{RegDeleteKeyValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};
    unsafe {
        let r = if on {
            let cmd = wide(&format!("\"{}\"", exe.display()));
            RegSetKeyValueW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), wide(RUN_NAME).as_ptr(), REG_SZ, cmd.as_ptr().cast(), (cmd.len() * 2) as u32)
        } else {
            match RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), wide(RUN_NAME).as_ptr()) {
                2 => 0, // already gone
                r => r,
            }
        };
        if r == 0 { Ok(()) } else { Err(format!("registry error {r}")) }
    }
}

// ---------- input polling for the widget toggle ----------
// The wallpaper never receives mouse messages (the icon layer sits on top), so we
// poll the global button/cursor state a few times per second instead.

pub fn key_down(vk: u16) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

pub fn left_button_down() -> bool {
    key_down(VK_LBUTTON)
}

pub fn ctrl_alt(vk: u16) -> bool {
    key_down(VK_CONTROL) && key_down(VK_MENU) && key_down(vk)
}

pub fn cursor() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

fn class_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

/// True when the point shows the desktop itself (not a window covering it).
pub fn desktop_at(x: i32, y: i32) -> bool {
    let h = unsafe { WindowFromPoint(POINT { x, y }) };
    !h.is_null() && matches!(class_of(h).as_str(), "SysListView32" | "SHELLDLL_DefView" | "Progman" | "WorkerW")
}

/// Work area (screen minus taskbar) of the monitor containing (x, y): left, top, right, bottom.
pub fn work_area(x: i32, y: i32) -> (i32, i32, i32, i32) {
    unsafe {
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST), &mut mi);
        let r = mi.rcWork;
        (r.left, r.top, r.right, r.bottom)
    }
}

/// Minutes since local midnight on this PC.
pub fn local_minutes() -> f32 {
    unsafe {
        let mut st: SYSTEMTIME = std::mem::zeroed();
        GetLocalTime(&mut st);
        st.wHour as f32 * 60.0 + st.wMinute as f32 + st.wSecond as f32 / 60.0
    }
}

/// Windows "Open" dialog for a text file. Blocks, so call it from its own thread.
pub fn pick_file(title: &str, dir: Option<&std::path::Path>) -> Option<std::path::PathBuf> {
    use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    unsafe {
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let mut buf = [0u16; 1024];
        let filter: Vec<u16> = "Piano sheet (*.txt)\0*.txt\0All files\0*.*\0\0".encode_utf16().collect();
        let title = wide(title);
        let dir = dir.map(|d| wide(&d.to_string_lossy()));
        let mut ofn: OPENFILENAMEW = std::mem::zeroed();
        ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.lpstrFilter = filter.as_ptr();
        ofn.lpstrFile = buf.as_mut_ptr();
        ofn.nMaxFile = buf.len() as u32;
        ofn.lpstrTitle = title.as_ptr();
        ofn.lpstrInitialDir = dir.as_ref().map_or(std::ptr::null(), |d| d.as_ptr());
        ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER;
        if GetOpenFileNameW(&mut ofn) == 0 {
            return None;
        }
        let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..n]).into())
    }
}

// ---------- is the desktop covered by windows? ----------

struct Cover {
    /// monitor work areas: left, top, right, bottom
    areas: Vec<(i32, i32, i32, i32)>,
    covered: Vec<bool>,
    me: u32,
}

unsafe extern "system" fn check_cover(hwnd: HWND, l: LPARAM) -> BOOL {
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
    let c = &mut *(l as *mut Cover);
    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return 1;
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == c.me {
        return 1;
    }
    // hidden UWP / other-desktop windows are "visible" but cloaked
    let mut cloaked = 0u32;
    DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as u32, (&mut cloaked as *mut u32).cast(), 4);
    if cloaked != 0 {
        return 1;
    }
    // click-through overlays (game / GPU overlays) don't hide anything
    let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
    if ex & WS_EX_TRANSPARENT != 0 || (ex & WS_EX_LAYERED != 0 && ex & WS_EX_TOOLWINDOW != 0) {
        return 1;
    }
    if matches!(class_of(hwnd).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
        return 1;
    }
    let mut r: RECT = std::mem::zeroed();
    if DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS as u32, (&mut r as *mut RECT).cast(), std::mem::size_of::<RECT>() as u32) != 0 {
        GetWindowRect(hwnd, &mut r);
    }
    for (i, &(al, at, ar, ab)) in c.areas.iter().enumerate() {
        if r.left <= al + 2 && r.top <= at + 2 && r.right >= ar - 2 && r.bottom >= ab - 2 {
            c.covered[i] = true;
        }
    }
    1
}

/// For each monitor (by a point on it): does a window cover its whole desktop (work area)?
pub fn covered(points: &[(i32, i32)]) -> Vec<bool> {
    let areas: Vec<_> = points.iter().map(|&(x, y)| work_area(x, y)).collect();
    let mut c = Cover { covered: vec![false; areas.len()], areas, me: std::process::id() };
    unsafe {
        EnumWindows(Some(check_cover), &mut c as *mut Cover as LPARAM);
    }
    c.covered
}
