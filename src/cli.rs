use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "opencanvas",
    version,
    about = "Museum-powered daily wallpapers"
)]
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
    /// Download a new batch of paintings
    Bootstrap {
        #[arg(long, default_value_t = 150)]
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

    /// Manage painting packs / categories
    Pack {
        #[command(subcommand)]
        cmd: PackCommands,
    },
}

#[derive(Subcommand, Debug)]
pub enum ConfigCommands {
    /// Create example config
    Init,
    /// Edit config
    Edit,
}

#[derive(Subcommand, Debug)]
pub enum PackCommands {
    /// List all available packs
    List,
    /// Switch to a pack (comma-separated for multiple, e.g. "landscapes,portraits")
    Set {
        /// Pack name(s), comma-separated
        name: String,
    },
    /// Show details about a specific pack
    Info {
        /// Pack name
        name: String,
    },
}
