use crate::config::Config;
use anyhow::{Result, anyhow};
use std::env;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

pub fn apply_wallpaper(path: &Path, config: &Config) -> Result<String> {
    let backends = choose_backends(config)?;
    let absolute = path.canonicalize()?.to_string_lossy().to_string();

    let mut last_error = None;

    for backend in &backends {
        let result = match backend.as_str() {
            "awww" | "swww" => run_cmd(
                backend,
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
            ),
            "hyprpaper" => {
                if run_cmd(
                    "hyprctl",
                    &["hyprpaper", "reload", &format!(",{}", absolute)],
                )
                .is_err()
                {
                    run_cmd("hyprctl", &["hyprpaper", "preload", &absolute]).and_then(|_| {
                        run_cmd(
                            "hyprctl",
                            &["hyprpaper", "wallpaper", &format!(",{}", absolute)],
                        )
                    })
                } else {
                    Ok(())
                }
            }
            "swaybg" => {
                let _ = run_cmd("pkill", &["-x", "swaybg"]);
                use std::os::unix::process::CommandExt;
                let spawn_res = Command::new("swaybg")
                    .arg("-i")
                    .arg(&absolute)
                    .arg("-m")
                    .arg("fill")
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .process_group(0)
                    .spawn();

                match spawn_res {
                    Ok(_) => {
                        thread::sleep(Duration::from_millis(400));
                        if !is_running("swaybg") {
                            Err(anyhow!("swaybg failed to start or died immediately"))
                        } else {
                            Ok(())
                        }
                    }
                    Err(e) => Err(anyhow::Error::from(e)),
                }
            }
            "waypaper" => run_cmd("waypaper", &["--wallpaper", &absolute]),
            "gnome" => {
                let uri = format!("file://{}", absolute);
                run_cmd(
                    "gsettings",
                    &["set", "org.gnome.desktop.background", "picture-uri", &uri],
                )
                .and_then(|_| {
                    run_cmd(
                        "gsettings",
                        &[
                            "set",
                            "org.gnome.desktop.background",
                            "picture-uri-dark",
                            &uri,
                        ],
                    )
                })
                .and_then(|_| {
                    run_cmd(
                        "gsettings",
                        &[
                            "set",
                            "org.gnome.desktop.background",
                            "picture-options",
                            "zoom",
                        ],
                    )
                })
            }
            "cinnamon" => {
                let uri = format!("file://{}", absolute);
                run_cmd(
                    "gsettings",
                    &[
                        "set",
                        "org.cinnamon.desktop.background",
                        "picture-uri",
                        &uri,
                    ],
                )
            }
            "mate" => run_cmd(
                "gsettings",
                &["set", "org.mate.background", "picture-filename", &absolute],
            ),
            "kde" => run_cmd("plasma-apply-wallpaperimage", &[&absolute]),
            "xfce" => Command::new("xfconf-query")
                .args(["-c", "xfce4-desktop", "-l"])
                .output()
                .map_err(anyhow::Error::from)
                .and_then(|out| {
                    let props = String::from_utf8_lossy(&out.stdout);
                    let properties: Vec<&str> = props
                        .lines()
                        .filter(|l| l.ends_with("last-image"))
                        .collect();
                    if properties.is_empty() {
                        Err(anyhow!("No XFCE desktop wallpaper properties were found"))
                    } else {
                        let mut res = Ok(());
                        for prop in properties {
                            if let Err(e) = run_cmd(
                                "xfconf-query",
                                &["-c", "xfce4-desktop", "-p", prop, "-s", &absolute],
                            ) {
                                res = Err(e);
                                break;
                            }
                        }
                        res
                    }
                }),
            "feh" => run_cmd("feh", &["--bg-fill", &absolute]),
            "nitrogen" => run_cmd("nitrogen", &["--set-zoom-fill", "--save", &absolute]),
            "xwallpaper" => run_cmd("xwallpaper", &["--zoom", &absolute]),
            "custom" => {
                let parts: Vec<String> = config
                    .wallpaper
                    .custom_command
                    .split_whitespace()
                    .map(|s| s.replace("{path}", &absolute))
                    .collect();
                if !parts.is_empty() {
                    run_cmd(
                        &parts[0],
                        &parts[1..].iter().map(|s| s.as_str()).collect::<Vec<&str>>(),
                    )
                } else {
                    Err(anyhow!("Custom command is empty"))
                }
            }
            _ => Err(anyhow!("Unsupported backend: {}", backend)),
        };

        match result {
            Ok(_) => return Ok(backend.clone()),
            Err(e) => {
                println!("OpenCanvas: {} failed: {}", backend, e);
                last_error = Some(e);
            }
        }
    }

    Err(anyhow!(
        "All available backends failed. Last error: {:?}",
        last_error
    ))
}

fn run_cmd(cmd: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(cmd).args(args).status()?;
    if !status.success() {
        return Err(anyhow!("{} failed: {}", cmd, status));
    }
    Ok(())
}

fn is_running(name: &str) -> bool {
    Command::new("pgrep")
        .arg("-x")
        .arg(name)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn check_cmd(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn choose_backends(config: &Config) -> Result<Vec<String>> {
    if config.wallpaper.backend != "auto" {
        return Ok(vec![config.wallpaper.backend.clone()]);
    }

    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
    let is_wayland = env::var("WAYLAND_DISPLAY").is_ok();
    let is_x11 = env::var("DISPLAY").is_ok();
    
    let mut backends = Vec::new();

    if desktop.contains("gnome") && check_cmd("gsettings") { backends.push("gnome".to_string()); }
    if desktop.contains("cinnamon") && check_cmd("gsettings") { backends.push("cinnamon".to_string()); }
    if desktop.contains("mate") && check_cmd("gsettings") { backends.push("mate".to_string()); }
    if (desktop.contains("kde") || desktop.contains("plasma")) && check_cmd("plasma-apply-wallpaperimage") {
        backends.push("kde".to_string());
    }
    if desktop.contains("xfce") && check_cmd("xfconf-query") { backends.push("xfce".to_string()); }
    
    if is_wayland {
        if desktop.contains("hyprland") {
            if check_cmd("hyprctl") { backends.push("hyprpaper".to_string()); }
            if check_cmd("swww") { backends.push("swww".to_string()); }
            if check_cmd("awww") { backends.push("awww".to_string()); }
            if check_cmd("swaybg") { backends.push("swaybg".to_string()); }
            if check_cmd("waypaper") { backends.push("waypaper".to_string()); }
        } else {
            if check_cmd("swww") { backends.push("swww".to_string()); }
            if check_cmd("awww") { backends.push("awww".to_string()); }
            if check_cmd("swaybg") { backends.push("swaybg".to_string()); }
            if check_cmd("waypaper") { backends.push("waypaper".to_string()); }
        }
    }
    
    if is_x11 {
        if check_cmd("feh") { backends.push("feh".to_string()); }
        if check_cmd("nitrogen") { backends.push("nitrogen".to_string()); }
        if check_cmd("xwallpaper") { backends.push("xwallpaper".to_string()); }
    }
    
    if !config.wallpaper.custom_command.trim().is_empty() {
        backends.push("custom".to_string());
    }

    if backends.is_empty() {
        Err(anyhow!("No supported wallpaper backend is available"))
    } else {
        Ok(backends)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_choose_backend_fallback() {
        // Just verify it doesn't crash on empty config
        let _ = choose_backends(&Config::default());
    }
}
