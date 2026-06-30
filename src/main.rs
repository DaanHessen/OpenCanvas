mod backends;
mod cli;
mod config;
mod database;
mod paths;
mod providers;
mod renderer;
mod scheduler;
mod selection;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands, ConfigCommands};
use config::Config;
use paths::AppPaths;
use std::fs;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let paths = AppPaths::new();
    paths.ensure()?;

    let config = if paths.config_file.exists() {
        let text = fs::read_to_string(&paths.config_file)?;
        toml::from_str(&text).unwrap_or_default()
    } else {
        Config::default()
    };

    let conn = database::connect(&paths.database_file)?;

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
        }
        Commands::Bootstrap { count, max_gb: _ } => {
            println!("Bootstrapping {} items...", count);
            let provider = providers::ClevelandProvider::new()?;
            let mut skip = 0;
            let mut total_downloaded = 0;
            while total_downloaded < *count {
                let ignore_aspect = config.selection.mode == "any";
                let (works, _total, fetched) = provider.fetch_page(
                    skip,
                    50,
                    16.0 / 9.0, // Assuming 16:9 monitor for bootstrapping roughly
                    config.selection.max_crop_percent / 100.0,
                    ignore_aspect,
                )?;
                if fetched == 0 {
                    break; // No more results from API
                }
                for work in works {
                    database::upsert_artwork(&conn, &work)?;
                    total_downloaded += 1;
                    if total_downloaded >= *count {
                        break;
                    }
                }
                skip += 50;
            }
            println!("Bootstrap complete! Total items: {}", total_downloaded);
        }
        Commands::Apply { force: _ } => {
            let mut stmt = conn.prepare("SELECT key FROM artworks WHERE excluded = 0 ORDER BY last_used ASC NULLS FIRST, RANDOM() LIMIT 1")?;
            let mut rows = stmt.query([])?;
            if let Some(row) = rows.next()? {
                let key: String = row.get(0)?;
                let mut artwork = database::get_artwork(&conn, &key)?.unwrap();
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
                let _ = std::os::unix::fs::symlink(output_path.file_name().unwrap(), &current_path);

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
            let mut stmt = conn.prepare("SELECT key, title, artist FROM artworks WHERE last_used IS NOT NULL ORDER BY last_used DESC LIMIT 1")?;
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
            println!("Total artworks in library: {}", count);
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
    }

    Ok(())
}
