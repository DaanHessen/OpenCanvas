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
    
    let display = env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string());
    let wayland_display = env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-0".to_string());

    let service = format!(
        "[Unit]
Description=OpenCanvas daily wallpaper rotation

[Service]
Type=oneshot
ExecStart={} apply
Environment=\"DISPLAY={}\"
Environment=\"WAYLAND_DISPLAY={}\"
KillMode=process
",
        exe_str, display, wayland_display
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

    let restore_service = format!(
        "[Unit]
Description=OpenCanvas wallpaper restore on boot
After=graphical-session.target

[Service]
Type=oneshot
ExecStart={} restore
Environment=\"DISPLAY={}\"
Environment=\"WAYLAND_DISPLAY={}\"
KillMode=process

[Install]
WantedBy=default.target
",
        exe_str, display, wayland_display
    );

    fs::write(dir.join("opencanvas.service"), service)?;
    fs::write(dir.join("opencanvas.timer"), timer)?;
    fs::write(dir.join("opencanvas-restore.service"), restore_service)?;

    let _ = std::process::Command::new("systemctl")
        .args(&["--user", "daemon-reload"])
        .status();
    
    let _ = std::process::Command::new("systemctl")
        .args(&["--user", "enable", "--now", "opencanvas.timer"])
        .status();

    let _ = std::process::Command::new("systemctl")
        .args(&["--user", "enable", "--now", "opencanvas-restore.service"])
        .status();

    Ok(())
}

pub fn uninstall_timer() -> Result<()> {
    let dir = systemd_user_dir();
    
    let _ = std::process::Command::new("systemctl")
        .args(&["--user", "disable", "--now", "opencanvas.timer"])
        .status();
        
    let _ = std::process::Command::new("systemctl")
        .args(&["--user", "disable", "--now", "opencanvas-restore.service"])
        .status();
        
    let _ = fs::remove_file(dir.join("opencanvas.timer"));
    let _ = fs::remove_file(dir.join("opencanvas.service"));
    let _ = fs::remove_file(dir.join("opencanvas-restore.service"));
    
    let _ = std::process::Command::new("systemctl")
        .args(&["--user", "daemon-reload"])
        .status();

    Ok(())
}
