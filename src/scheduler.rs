use anyhow::Result;
use std::env;
use std::fs;
use std::path::PathBuf;

pub fn systemd_user_dir() -> PathBuf {
    let mut path = PathBuf::from(env::var("HOME").unwrap());
    path.push(".config");
    path.push("systemd");
    path.push("user");
    path
}

pub fn install_timer(time: &str) -> Result<()> {
    let dir = systemd_user_dir();
    fs::create_dir_all(&dir)?;

    let exe_path = env::current_exe()?;
    let exe_str = exe_path.to_string_lossy();

    let service = format!(
        "[Unit]
Description=OpenCanvas daily wallpaper rotation

[Service]
Type=oneshot
ExecStart={} apply
Environment=\"DISPLAY=:0\"
Environment=\"WAYLAND_DISPLAY=wayland-0\"
",
        exe_str
    );

    let timer = format!(
        "[Unit]
Description=Timer for OpenCanvas wallpaper rotation

[Timer]
OnCalendar={}
Persistent=true

[Install]
WantedBy=timers.target
",
        time
    );

    fs::write(dir.join("opencanvas.service"), service)?;
    fs::write(dir.join("opencanvas.timer"), timer)?;

    // Ideally we'd also run `systemctl --user daemon-reload` and `systemctl --user enable --now opencanvas.timer`
    // but we can just tell the user or run it here.
    let _ = std::process::Command::new("systemctl")
        .args(&["--user", "daemon-reload"])
        .status();
    
    let _ = std::process::Command::new("systemctl")
        .args(&["--user", "enable", "--now", "opencanvas.timer"])
        .status();

    Ok(())
}

pub fn uninstall_timer() -> Result<()> {
    let dir = systemd_user_dir();
    
    let _ = std::process::Command::new("systemctl")
        .args(&["--user", "disable", "--now", "opencanvas.timer"])
        .status();
        
    let _ = fs::remove_file(dir.join("opencanvas.timer"));
    let _ = fs::remove_file(dir.join("opencanvas.service"));
    
    let _ = std::process::Command::new("systemctl")
        .args(&["--user", "daemon-reload"])
        .status();

    Ok(())
}
