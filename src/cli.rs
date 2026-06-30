use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "opencanvas", version, about = "Museum-powered daily wallpapers")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Initialize or reset configuration
    Config {
        #[command(subcommand)]
        cmd: ConfigCommands,
    },
    /// Verify system readiness
    Doctor,
    /// Download a new batch of metadata
    Bootstrap {
        #[arg(long, default_value_t = 500)]
        count: u32,
        #[arg(long, default_value_t = 5)]
        max_gb: u32,
    },
    /// Apply a new wallpaper
    Apply {
        #[arg(long)]
        force: bool,
    },
    /// Install systemd timer
    Install {
        #[arg(long, default_value = "08:00")]
        time: String,
    },
    /// Redraw the current caption
    Rerender,
    /// Remove systemd units
    Uninstall,

    /// Restore the current wallpaper
    Restore,
    
    /// Show the currently applied wallpaper
    Current {
        #[arg(long)]
        open: bool,
    },
    /// Remove current work from rotation
    RejectCurrent,
    /// Show library statistics
    Stats,
    /// Remove old rendered files
    Cleanup,
    /// Remove systemd units
    Uninstall,
}

#[derive(Subcommand, Debug)]
pub enum ConfigCommands {
    /// Create example config
    Init,
    /// Edit config
    Edit,
}
