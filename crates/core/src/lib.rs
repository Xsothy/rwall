//! rwall-core: everything that decides how a scene looks, shared by the Windows app
//! (rwall.exe), the settings app and the browser preview.
//!
//! No window, desktop, sound or video code lives here. Live weather (airport reports and
//! Open-Meteo) is behind the `net` feature, since the browser preview doesn't need it. The
//! renderer (`gpu`, with shader.wgsl) is behind the `render` feature, on by default; the
//! Settings app turns it off.

pub mod config;
pub mod flash;
#[cfg(feature = "render")]
pub mod gpu;
pub mod grade;
pub mod motion;
pub mod piano;
pub mod sky;
pub mod sway;
pub mod weather;

/// Log a line: the desktop app also writes rwall.log, the browser shows the console.
pub fn log(msg: &str) {
    #[cfg(target_arch = "wasm32")]
    web_log(msg);
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{msg}");
}

#[cfg(target_arch = "wasm32")]
fn web_log(msg: &str) {
    // kept dependency-free: the web crate forwards panics and messages to the console itself
    let _ = msg;
}
