mod backends;
mod cli;
mod config;
mod database;
mod packs;
mod paths;
mod providers;
mod renderer;
mod scheduler;
mod selection;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands, ConfigCommands, PackCommands};
use config::Config;
use paths::AppPaths;
use std::fs;
use std::path::Path;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let paths = AppPaths::new();
    paths.ensure()?;

    let mut config = if paths.config_file.exists() {
        let text = fs::read_to_string(&paths.config_file)?;
        toml::from_str(&text).unwrap_or_default()
    } else {
        Config::default()
    };

    let conn = database::connect(&paths.database_file)?;

    // Ensure images directory exists
    let images_dir = paths.data_dir.join("images");
    fs::create_dir_all(&images_dir)?;

    match &cli.command {
        Commands::Config { cmd } => match cmd {
            ConfigCommands::Init => {
                let text = toml::to_string_pretty(&Config::default())?;
                fs::write(&paths.config_file, text)?;
                println!("Created default configuration at {:?}", paths.config_file);
            }
            ConfigCommands::Edit => {
                println!("Config file is at {:?}", paths.config_file);
            }
        },
        Commands::Doctor => {
            println!("Configuration: {:?}", config);
            println!("Paths:");
            println!("  Config: {:?}", paths.config_file);
            println!("  Database: {:?}", paths.database_file);
            println!("  Data dir: {:?}", paths.data_dir);
            println!("Active pack: {}", config.selection.pack);
        }
        Commands::Bootstrap { count, max_gb: _ } => {
            let pack_str = config.selection.pack.clone();
            let (active_packs, not_found) = packs::parse_packs(&pack_str);

            if !not_found.is_empty() {
                eprintln!(
                    "Warning: unknown pack(s): {}. Use `opencanvas pack list` to see available packs.",
                    not_found.join(", ")
                );
            }

            if active_packs.is_empty() {
                eprintln!("No valid packs configured. Falling back to 'random'.");
                bootstrap_pack(
                    &conn,
                    &providers::ClevelandProvider::new()?,
                    "",
                    *count,
                    &config,
                    &images_dir,
                )?;
            } else {
                let per_pack = count / active_packs.len() as u32;
                let per_pack = per_pack.max(1);
                for pack in &active_packs {
                    println!("📦 Bootstrapping pack: {} ({})", pack.name, pack.id);
                    bootstrap_pack(
                        &conn,
                        &providers::ClevelandProvider::new()?,
                        pack.query_params,
                        per_pack,
                        &config,
                        &images_dir,
                    )?;
                }
            }

            let count: i64 =
                conn.query_row("SELECT COUNT(*) FROM artworks", [], |row| row.get(0))?;
            println!("Library now contains {} paintings.", count);
        }
        Commands::Apply { force: _ } => {
            // Pick a painting, preferring ones not recently used
            let mut stmt = conn.prepare(
                "SELECT key FROM artworks WHERE excluded = 0 AND broken = 0 \
                 ORDER BY last_used ASC NULLS FIRST, RANDOM() LIMIT 1",
            )?;
            let mut rows = stmt.query([])?;
            if let Some(row) = rows.next()? {
                let key: String = row.get(0)?;
                let mut artwork = database::get_artwork(&conn, &key)?.unwrap();

                // Check for local cached image first (offline mode)
                let cached_path = images_dir.join(format!("{}.jpg", artwork.source_id));
                if !cached_path.exists() {
                    // Download the image on the fly
                    println!("Downloading {}...", artwork.title);
                    match download_image(&artwork.image_url, &cached_path) {
                        Ok(_) => {
                            artwork.local_path = Some(cached_path.to_string_lossy().to_string());
                            database::upsert_artwork(&conn, &artwork)?;
                        }
                        Err(e) => {
                            eprintln!("Failed to download image: {}. Marking as broken.", e);
                            artwork.broken = true;
                            artwork.error = Some(e.to_string());
                            database::upsert_artwork(&conn, &artwork)?;
                            // Try another painting
                            println!("No artworks found in database. Run `opencanvas bootstrap` first.");
                            return Ok(());
                        }
                    }
                }

                let output_path = paths.data_dir.join(format!("{}.jpg", artwork.source_id));

                println!("Rendering {}...", artwork.title);
                let (tw, th) = renderer::detect_display();
                renderer::fetch_and_render(
                    &artwork,
                    &config,
                    tw,
                    th,
                    output_path.to_str().unwrap(),
                )?;

                let current_path = paths.data_dir.join("current.jpg");
                let _ = fs::remove_file(&current_path);
                let _ =
                    std::os::unix::fs::symlink(output_path.file_name().unwrap(), &current_path);

                println!("Applying wallpaper...");
                backends::apply_wallpaper(&output_path, &config)?;

                artwork.last_used = Some(chrono::Utc::now().to_rfc3339());
                artwork.use_count += 1;
                database::upsert_artwork(&conn, &artwork)?;
                println!("Success!");
            } else {
                println!("No artworks found in database. Run `opencanvas bootstrap` first.");
            }
        }
        Commands::Install { time } => {
            scheduler::install_timer(time)?;
            println!("Installed systemd timer to run at {}", time);
        }
        Commands::Uninstall => {
            scheduler::uninstall_timer()?;
            println!("Uninstalled systemd timer");
        }
        Commands::Restore => {
            let current_path = paths.data_dir.join("current.jpg");
            if current_path.exists() {
                backends::apply_wallpaper(&current_path, &config)?;
                println!("Wallpaper restored successfully.");
            } else {
                println!("No current wallpaper found to restore.");
            }
        }
        Commands::Current { open: _ } => {
            let mut stmt = conn.prepare(
                "SELECT key, title, artist FROM artworks \
                 WHERE last_used IS NOT NULL ORDER BY last_used DESC LIMIT 1",
            )?;
            let mut rows = stmt.query([])?;
            if let Some(row) = rows.next()? {
                let title: String = row.get(1)?;
                let artist: String = row.get(2)?;
                println!("Current: {} by {}", title, artist);
            } else {
                println!("No wallpaper is currently active.");
            }
        }
        Commands::Stats => {
            let count: i64 =
                conn.query_row("SELECT COUNT(*) FROM artworks", [], |row| row.get(0))?;
            let cached: i64 = conn.query_row(
                "SELECT COUNT(*) FROM artworks WHERE local_path IS NOT NULL",
                [],
                |row| row.get(0),
            )?;
            println!("Total artworks in library: {}", count);
            println!("Cached locally: {}", cached);
            println!("Active pack: {}", config.selection.pack);
        }
        Commands::RejectCurrent => {
            println!("RejectCurrent not fully implemented in this rewrite stage");
        }
        Commands::Cleanup => {
            println!("Cleanup not fully implemented in this rewrite stage");
        }
        Commands::Rerender => {
            println!("Rerender not fully implemented in this rewrite stage");
        }
        Commands::Pack { cmd } => match cmd {
            PackCommands::List => {
                let active_ids: Vec<&str> =
                    config.selection.pack.split(',').map(|s| s.trim()).collect();
                println!("Available painting packs:\n");
                for pack in packs::PACKS {
                    let marker = if active_ids.contains(&pack.id) {
                        "●"
                    } else {
                        "○"
                    };
                    println!("  {} {:20} {}", marker, pack.id, pack.description);
                }
                println!("\nActive: {}", config.selection.pack);
                println!("Use `opencanvas pack set <name>` to switch.");
            }
            PackCommands::Set { name } => {
                let (found, not_found) = packs::parse_packs(name);
                if !not_found.is_empty() {
                    eprintln!(
                        "Unknown pack(s): {}. Use `opencanvas pack list` to see available packs.",
                        not_found.join(", ")
                    );
                    return Ok(());
                }
                if found.is_empty() {
                    eprintln!("No valid packs specified.");
                    return Ok(());
                }

                let pack_names: Vec<&str> = found.iter().map(|p| p.id).collect();
                let new_pack_str = pack_names.join(",");

                // Clear library if configured
                if config.selection.clear_on_switch {
                    conn.execute("DELETE FROM artworks", [])?;
                    println!("Cleared existing library.");
                }

                // Update config file
                config.selection.pack = new_pack_str.clone();
                if paths.config_file.exists() {
                    let text = fs::read_to_string(&paths.config_file)?;
                    let updated = update_pack_in_config(&text, &new_pack_str);
                    fs::write(&paths.config_file, updated)?;
                } else {
                    let text = toml::to_string_pretty(&config)?;
                    fs::write(&paths.config_file, text)?;
                }

                println!("Pack set to: {}", new_pack_str);
                println!(
                    "Run `opencanvas bootstrap` to fetch paintings for this pack."
                );
            }
            PackCommands::Info { name } => {
                if let Some(pack) = packs::get_pack(name) {
                    println!("Pack: {} ({})", pack.name, pack.id);
                    println!("Description: {}", pack.description);
                    println!("API query: {}", pack.query_params);

                    // Count paintings for this pack in the library
                    // (we can't easily filter by pack in the DB, so just show total)
                    let count: i64 = conn.query_row(
                        "SELECT COUNT(*) FROM artworks",
                        [],
                        |row| row.get(0),
                    )?;
                    println!("Paintings in library: {}", count);
                } else {
                    eprintln!("Unknown pack: '{}'. Use `opencanvas pack list`.", name);
                }
            }
        },
    }

    Ok(())
}

/// Bootstrap paintings for a single pack's query into the database.
fn bootstrap_pack(
    conn: &rusqlite::Connection,
    provider: &providers::ClevelandProvider,
    query_params: &str,
    count: u32,
    config: &Config,
    images_dir: &Path,
) -> Result<()> {
    let mut skip = 0u32;
    let mut total_downloaded = 0u32;
    let max_crop = config.selection.max_crop_percent / 100.0;

    while total_downloaded < count {
        let (works, _total, fetched) = provider.fetch_page(
            skip,
            50,
            16.0 / 9.0,
            max_crop,
            max_crop >= 1.0, // If max_crop is 100%, effectively ignore aspect ratio
            query_params,
        )?;

        if fetched == 0 {
            break;
        }

        for work in works {
            // Skip if already in DB
            if database::get_artwork(conn, &work.key)?.is_some() {
                continue;
            }

            database::upsert_artwork(conn, &work)?;
            total_downloaded += 1;

            // Download image in the background
            let cached_path = images_dir.join(format!("{}.jpg", work.source_id));
            if !cached_path.exists() {
                println!(
                    "  Downloading {}/{}... {}",
                    total_downloaded, count, work.title
                );
                match download_image(&work.image_url, &cached_path) {
                    Ok(_) => {
                        let mut updated = work.clone();
                        updated.local_path =
                            Some(cached_path.to_string_lossy().to_string());
                        database::upsert_artwork(conn, &updated)?;
                    }
                    Err(e) => {
                        eprintln!("\n  Warning: failed to download {}: {}", work.title, e);
                    }
                }
            }

            if total_downloaded >= count {
                break;
            }
        }
        skip += 50;
    }
    println!("  Downloaded {} paintings.", total_downloaded);
    Ok(())
}

/// Download an image from a URL to a local path.
fn download_image(url: &str, dest: &Path) -> Result<()> {
    let response = reqwest::blocking::get(url)?;
    let bytes = response.bytes()?;
    fs::write(dest, &bytes)?;
    Ok(())
}

/// Update the pack value in an existing TOML config string.
fn update_pack_in_config(toml_text: &str, new_pack: &str) -> String {
    let mut result = String::new();
    let mut found = false;
    for line in toml_text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("pack") && trimmed.contains('=') {
            result.push_str(&format!("pack = \"{}\"", new_pack));
            found = true;
        } else if trimmed.starts_with("mode") && trimmed.contains('=') {
            // Replace old `mode` field with `pack`
            result.push_str(&format!("pack = \"{}\"", new_pack));
            found = true;
        } else {
            result.push_str(line);
        }
        result.push('\n');
    }

    // If pack wasn't found in the file, add it under [selection]
    if !found {
        let mut final_result = String::new();
        for line in result.lines() {
            final_result.push_str(line);
            final_result.push('\n');
            if line.trim() == "[selection]" {
                final_result.push_str(&format!("pack = \"{}\"\n", new_pack));
            }
        }
        return final_result;
    }

    result
}
