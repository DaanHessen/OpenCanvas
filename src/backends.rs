use crate::config::Config;
use anyhow::{anyhow, Result};
use std::env;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

pub fn apply_wallpaper(path: &Path, config: &Config) -> Result<String> {
    let backend = choose_backend(config)?;
    let absolute = path.canonicalize()?.to_string_lossy().to_string();

    match backend.as_str() {
        "awww" | "swww" => {
            run_cmd(
                &backend,
                &[
                    "img",
                    &absolute,
                    "--resize",
                    "crop",
                    "--transition-type",
                    "fade",
                    "--transition-duration",
                    "2.0",
                ],
            )?;
        }
        "hyprpaper" => {
            if run_cmd("hyprctl", &["hyprpaper", "reload", &format!(",{}", absolute)]).is_err() {
                run_cmd("hyprctl", &["hyprpaper", "preload", &absolute])?;
                run_cmd("hyprctl", &["hyprpaper", "wallpaper", &format!(",{}", absolute)])?;
            }
        }
        "swaybg" => {
            let _ = run_cmd("pkill", &["-x", "swaybg"]);
            use std::os::unix::process::CommandExt;
            Command::new("swaybg")
                .arg("-i")
                .arg(&absolute)
                .arg("-m")
                .arg("fill")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .process_group(0)
                .spawn()?;
            thread::sleep(Duration::from_millis(400));
            if !is_running("swaybg") {
                return Err(anyhow!("swaybg failed to start"));
            }
        }
        "waypaper" => {
            run_cmd("waypaper", &["--wallpaper", &absolute])?;
        }
        "gnome" => {
            let uri = format!("file://{}", absolute);
            run_cmd("gsettings", &["set", "org.gnome.desktop.background", "picture-uri", &uri])?;
            run_cmd("gsettings", &["set", "org.gnome.desktop.background", "picture-uri-dark", &uri])?;
            run_cmd("gsettings", &["set", "org.gnome.desktop.background", "picture-options", "zoom"])?;
        }
        "cinnamon" => {
            let uri = format!("file://{}", absolute);
            run_cmd("gsettings", &["set", "org.cinnamon.desktop.background", "picture-uri", &uri])?;
        }
        "mate" => {
            run_cmd("gsettings", &["set", "org.mate.background", "picture-filename", &absolute])?;
        }
        "kde" => {
            run_cmd("plasma-apply-wallpaperimage", &[&absolute])?;
        }
        "xfce" => {
            let out = Command::new("xfconf-query").args(&["-c", "xfce4-desktop", "-l"]).output()?;
            let props = String::from_utf8_lossy(&out.stdout);
            let properties: Vec<&str> = props.lines().filter(|l| l.ends_with("last-image")).collect();
            if properties.is_empty() {
                return Err(anyhow!("No XFCE desktop wallpaper properties were found"));
            }
            for prop in properties {
                run_cmd("xfconf-query", &["-c", "xfce4-desktop", "-p", prop, "-s", &absolute])?;
            }
        }
        "feh" => {
            run_cmd("feh", &["--bg-fill", &absolute])?;
        }
        "nitrogen" => {
            run_cmd("nitrogen", &["--set-zoom-fill", "--save", &absolute])?;
        }
        "xwallpaper" => {
            run_cmd("xwallpaper", &["--zoom", &absolute])?;
        }
        "custom" => {
            let parts: Vec<String> = config.wallpaper.custom_command.split_whitespace()
                .map(|s| s.replace("{path}", &absolute))
                .collect();
            if !parts.is_empty() {
                run_cmd(&parts[0], &parts[1..].iter().map(|s| s.as_str()).collect::<Vec<&str>>())?;
            }
        }
        _ => return Err(anyhow!("Unsupported backend: {}", backend)),
    }

    Ok(backend)
}

fn run_cmd(cmd: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(cmd).args(args).status()?;
    if !status.success() {
        return Err(anyhow!("{} failed: {}", cmd, status));
    }
    Ok(())
}

fn is_running(name: &str) -> bool {
    Command::new("pgrep").arg("-x").arg(name).status().map(|s| s.success()).unwrap_or(false)
}

fn check_cmd(cmd: &str) -> bool {
    Command::new("which").arg(cmd).output().map(|o| o.status.success()).unwrap_or(false)
}

pub fn choose_backend(config: &Config) -> Result<String> {
    if config.wallpaper.backend != "auto" {
        return Ok(config.wallpaper.backend.clone());
    }

    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
    let display = env::var("DISPLAY").is_ok();

    if desktop.contains("gnome") && check_cmd("gsettings") {
        return Ok("gnome".to_string());
    }
    if desktop.contains("cinnamon") && check_cmd("gsettings") {
        return Ok("cinnamon".to_string());
    }
    if desktop.contains("mate") && check_cmd("gsettings") {
        return Ok("mate".to_string());
    }
    if (desktop.contains("kde") || desktop.contains("plasma")) && check_cmd("plasma-apply-wallpaperimage") {
        return Ok("kde".to_string());
    }
    if desktop.contains("xfce") && check_cmd("xfconf-query") {
        return Ok("xfce".to_string());
    }
    if desktop.contains("hyprland") {
        if check_cmd("hyprctl") && is_running("hyprpaper") {
            return Ok("hyprpaper".to_string());
        }
        if check_cmd("swww") { return Ok("swww".to_string()); }
        if check_cmd("awww") { return Ok("awww".to_string()); }
        if check_cmd("swaybg") { return Ok("swaybg".to_string()); }
        if check_cmd("waypaper") { return Ok("waypaper".to_string()); }
    } else {
        if check_cmd("swww") { return Ok("swww".to_string()); }
        if check_cmd("awww") { return Ok("awww".to_string()); }
        if check_cmd("swaybg") { return Ok("swaybg".to_string()); }
        if check_cmd("waypaper") { return Ok("waypaper".to_string()); }
    }
    if display {
        if check_cmd("feh") { return Ok("feh".to_string()); }
        if check_cmd("nitrogen") { return Ok("nitrogen".to_string()); }
        if check_cmd("xwallpaper") { return Ok("xwallpaper".to_string()); }
    }
    if !config.wallpaper.custom_command.trim().is_empty() {
        return Ok("custom".to_string());
    }

    Err(anyhow!("No supported wallpaper backend is available"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_choose_backend_fallback() {
        // Just verify it doesn't crash on empty config
        let _ = choose_backend(&Config::default());
    }
}
