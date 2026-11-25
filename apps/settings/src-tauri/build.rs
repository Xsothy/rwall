fn main() {
    // the engine's files this app borrows (#[path]) can leave out engine-only parts with
    // #[cfg(not(rwall_settings))], e.g. a test that needs the renderer
    println!("cargo::rustc-check-cfg=cfg(rwall_settings)");
    println!("cargo::rustc-cfg=rwall_settings");
    tauri_build::build()
}
