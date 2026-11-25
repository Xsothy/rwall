//! Stub executable for testing the RWall installer.
//! This logs its arguments and does nothing else, so it's safe to "install" and test.
//! Build with: rustc --crate-type bin -o test-stub.exe installer/test-stub.rs

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let log_path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("test-stub.log")))
        .unwrap_or_else(|| std::path::PathBuf::from("test-stub.log"));
    
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log_path) {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let _ = writeln!(f, "[{}] {:?}", timestamp, args);
    }
    
    // For testing: sleep briefly if --quit or --settings was passed, to simulate the real app
    if args.iter().any(|a| a == "--quit" || a == "--settings") {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
