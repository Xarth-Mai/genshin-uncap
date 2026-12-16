#[cfg(windows)]
fn main() -> std::io::Result<()> {
    use std::{process::Command, thread, time::Duration};

    // Test fixture only: delay launch until the integration test allows it.
    let root = std::env::current_dir()?;
    let game = std::env::var_os("GENSHIN_UNCAP_FIXTURE_GAME")
        .ok_or_else(|| std::io::Error::other("missing fixture game path"))?;
    std::fs::write(root.join("launcher.started"), [])?;
    for _ in 0..200 {
        if root.join("launch.signal").exists() {
            Command::new(game)
                .args([
                    root.join("report.txt"),
                    root.join("reset.signal"),
                    root.join("exit.signal"),
                ])
                .spawn()?;
            return Ok(());
        }
        thread::sleep(Duration::from_millis(50));
    }
    Err(std::io::Error::other("fixture launch signal timeout"))
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The launcher fixture requires Windows");
}
