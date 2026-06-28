use crate::config::Config;
use crate::database::Artwork;
use anyhow::{anyhow, Result};
use image::{imageops, DynamicImage, GenericImageView, Rgba, RgbaImage};
use imageproc::drawing::{draw_filled_rect_mut, draw_hollow_rect_mut, draw_text_mut};
use imageproc::rect::Rect;
use ab_glyph::{FontVec, PxScale};
use std::fs;
use std::process::Command;

pub fn fetch_and_render(
    art: &Artwork,
    config: &Config,
    target_width: u32,
    target_height: u32,
    output_path: &str,
) -> Result<()> {
    // 1. Download image bytes
    let response = reqwest::blocking::get(&art.image_url)?;
    let bytes = response.bytes()?;
    
    // 2. Decode image
    let img = image::load_from_memory(&bytes)?;
    
    // 3. Crop
    let cropped = crop_to_aspect(img, target_width, target_height);
    
    // 4. Resize to target (optional, but let's do it if we want exact wallpaper dimensions)
    let mut final_img = cropped.resize_exact(target_width, target_height, image::imageops::FilterType::Lanczos3);

    // 5. Draw caption
    if config.caption.enabled {
        draw_caption(&mut final_img, art, config)?;
    }

    final_img.save(output_path)?;
    Ok(())
}

fn crop_to_aspect(mut img: DynamicImage, target_width: u32, target_height: u32) -> DynamicImage {
    let (w, h) = img.dimensions();
    let source_ratio = w as f32 / h as f32;
    let target_ratio = target_width as f32 / target_height as f32;

    if (source_ratio - target_ratio).abs() < 0.01 {
        return img;
    }

    if source_ratio > target_ratio {
        let new_w = (h as f32 * target_ratio) as u32;
        let x = (w - new_w) / 2;
        img.crop(x, 0, new_w, h)
    } else {
        let new_h = (w as f32 / target_ratio) as u32;
        let y = (h - new_h) / 2;
        img.crop(0, y, w, new_h)
    }
}

fn hex_to_rgba(hex: &str) -> Result<Rgba<u8>> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 && hex.len() != 8 {
        return Err(anyhow!("Invalid hex color"));
    }
    let r = u8::from_str_radix(&hex[0..2], 16)?;
    let g = u8::from_str_radix(&hex[2..4], 16)?;
    let b = u8::from_str_radix(&hex[4..6], 16)?;
    let a = if hex.len() == 8 {
        u8::from_str_radix(&hex[6..8], 16)?
    } else {
        255
    };
    Ok(Rgba([r, g, b, a]))
}

fn find_font(family: &str, bold: bool) -> Result<Vec<u8>> {
    let pattern = if bold {
        format!("{}:style=Bold", family)
    } else {
        family.to_string()
    };
    let output = Command::new("fc-match")
        .arg("--format=%{file}")
        .arg(&pattern)
        .output()?;
    let path_str = String::from_utf8_lossy(&output.stdout).to_string();
    if path_str.is_empty() {
        return Err(anyhow!("No font found for {}", pattern));
    }
    let bytes = fs::read(path_str.trim())?;
    Ok(bytes)
}

fn draw_caption(img: &mut DynamicImage, art: &Artwork, config: &Config) -> Result<()> {
    let bg_color = hex_to_rgba(&config.caption.background)?;
    let border_color = hex_to_rgba(&config.caption.border)?;
    let title_color = hex_to_rgba(&config.caption.title_color)?;
    let meta_color = hex_to_rgba(&config.caption.meta_color)?;

    // Simplified caption drawing without text wrapping for brevity in this stage.
    // In a full implementation we'd wrap text to config.caption.max_width_ratio.
    let title_font_bytes = find_font("DejaVu Sans", true).unwrap_or_else(|_| vec![]);
    let meta_font_bytes = find_font("DejaVu Sans", false).unwrap_or_else(|_| vec![]);
    
    if title_font_bytes.is_empty() || meta_font_bytes.is_empty() {
        return Err(anyhow!("Could not find required fonts. Please install DejaVu Sans."));
    }
    
    let title_font = FontVec::try_from_vec(title_font_bytes).unwrap();
    let meta_font = FontVec::try_from_vec(meta_font_bytes).unwrap();
    
    let title_scale = PxScale::from(config.caption.title_size_px);
    let meta_scale = PxScale::from(config.caption.meta_size_px);

    use imageproc::drawing::text_size;
    
    let (title_w, title_h) = text_size(title_scale, &title_font, &art.title);
    
    let mut meta_text = art.artist.clone();
    if let Some(date) = &art.artwork_date {
        meta_text.push_str(&format!(", {}", date));
    }
    let (meta_w, meta_h) = text_size(meta_scale, &meta_font, &meta_text);

    let content_w = title_w.max(meta_w) as i32;
    let box_width = content_w + config.caption.padding_x_px as i32 * 2;
    let box_height = title_h as i32 + meta_h as i32 + config.caption.line_gap_px as i32 + config.caption.padding_y_px as i32 * 2;

    let margin = config.caption.margin_px as i32;
    
    let (mut x, mut y) = (0, 0);
    if config.caption.position == "bottom-right" {
        x = img.width() as i32 - box_width - margin;
        y = img.height() as i32 - box_height - margin;
    }

    let rect = Rect::at(x, y).of_size(box_width as u32, box_height as u32);
    
    // imageproc drawing operates on generic images. We need to cast our dynamic image to an RgbaImage
    // or use draw_filled_rect_mut which works on the image directly if it supports it.
    let mut rgba_img = img.to_rgba8();
    
    draw_filled_rect_mut(&mut rgba_img, rect, bg_color);
    draw_hollow_rect_mut(&mut rgba_img, rect, border_color);

    let pad_x = config.caption.padding_x_px as i32;
    let pad_y = config.caption.padding_y_px as i32;
    
    draw_text_mut(&mut rgba_img, title_color, x + pad_x, y + pad_y, title_scale, &title_font, &art.title);
    
    let meta_y = y + pad_y + title_h as i32 + config.caption.line_gap_px as i32;
    draw_text_mut(&mut rgba_img, meta_color, x + pad_x, meta_y, meta_scale, &meta_font, &meta_text);

    *img = DynamicImage::ImageRgba8(rgba_img);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbImage;

    #[test]
    fn test_crop_aspect() {
        let img = DynamicImage::ImageRgb8(RgbImage::new(200, 100));
        let cropped = crop_to_aspect(img, 100, 100);
        assert_eq!(cropped.dimensions(), (100, 100));
    }
}
