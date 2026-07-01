use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[derive(Default)]
pub struct Config {
    #[serde(default)]
    pub selection: SelectionConfig,
    #[serde(default)]
    pub caption: CaptionConfig,
    #[serde(default)]
    pub wallpaper: WallpaperConfig,
}


#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SelectionConfig {
    #[serde(default = "default_pack")]
    pub pack: String,
    #[serde(default = "default_max_crop_percent")]
    pub max_crop_percent: f32,
    #[serde(default = "default_min_source_long_edge")]
    pub min_source_long_edge: u32,
    #[serde(default = "default_max_per_pack")]
    pub max_per_pack: u32,
    #[serde(default)]
    pub clear_on_switch: bool,
}

impl Default for SelectionConfig {
    fn default() -> Self {
        Self {
            pack: default_pack(),
            max_crop_percent: default_max_crop_percent(),
            min_source_long_edge: default_min_source_long_edge(),
            max_per_pack: default_max_per_pack(),
            clear_on_switch: false,
        }
    }
}

fn default_pack() -> String {
    "random".to_string()
}
fn default_max_crop_percent() -> f32 {
    30.0
}
fn default_min_source_long_edge() -> u32 {
    2400
}
fn default_max_per_pack() -> u32 {
    150
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CaptionConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_position")]
    pub position: String,
    #[serde(default = "default_title_size_px")]
    pub title_size_px: f32,
    #[serde(default = "default_meta_size_px")]
    pub meta_size_px: f32,
    #[serde(default = "default_margin_px")]
    pub margin_px: f32,
    #[serde(default = "default_padding_x_px")]
    pub padding_x_px: f32,
    #[serde(default = "default_padding_y_px")]
    pub padding_y_px: f32,
    #[serde(default = "default_line_gap_px")]
    pub line_gap_px: f32,
    #[serde(default = "default_max_width_ratio")]
    pub max_width_ratio: f32,
    #[serde(default = "default_background")]
    pub background: String,
    #[serde(default = "default_border")]
    pub border: String,
    #[serde(default = "default_title_color")]
    pub title_color: String,
    #[serde(default = "default_meta_color")]
    pub meta_color: String,
}

impl Default for CaptionConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            position: default_position(),
            title_size_px: default_title_size_px(),
            meta_size_px: default_meta_size_px(),
            margin_px: default_margin_px(),
            padding_x_px: default_padding_x_px(),
            padding_y_px: default_padding_y_px(),
            line_gap_px: default_line_gap_px(),
            max_width_ratio: default_max_width_ratio(),
            background: default_background(),
            border: default_border(),
            title_color: default_title_color(),
            meta_color: default_meta_color(),
        }
    }
}

fn default_true() -> bool {
    true
}
fn default_position() -> String {
    "bottom-right".to_string()
}
fn default_title_size_px() -> f32 {
    15.0
}
fn default_meta_size_px() -> f32 {
    11.5
}
fn default_margin_px() -> f32 {
    12.0
}
fn default_padding_x_px() -> f32 {
    12.0
}
fn default_padding_y_px() -> f32 {
    9.0
}
fn default_line_gap_px() -> f32 {
    4.0
}
fn default_max_width_ratio() -> f32 {
    0.34
}
fn default_background() -> String {
    "#1a1b26".to_string()
}
fn default_border() -> String {
    "#414868".to_string()
}
fn default_title_color() -> String {
    "#c0caf5".to_string()
}
fn default_meta_color() -> String {
    "#a9b1d6".to_string()
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WallpaperConfig {
    #[serde(default = "default_backend")]
    pub backend: String,
    #[serde(default = "default_custom_command")]
    pub custom_command: String,
}

impl Default for WallpaperConfig {
    fn default() -> Self {
        Self {
            backend: default_backend(),
            custom_command: default_custom_command(),
        }
    }
}

fn default_backend() -> String {
    "auto".to_string()
}
fn default_custom_command() -> String {
    "".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        let toml_str = toml::to_string(&config).unwrap();
        let parsed: Config = toml::from_str(&toml_str).unwrap();
        assert_eq!(parsed.selection.max_crop_percent, 30.0);
        assert_eq!(parsed.selection.pack, "random");
        assert_eq!(parsed.selection.max_per_pack, 150);
        assert_eq!(parsed.caption.background, "#1a1b26");
    }
}
