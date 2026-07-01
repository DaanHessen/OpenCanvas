use crate::config::Config;
use crate::database::Artwork;
use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use anyhow::{Result, anyhow};
use image::{DynamicImage, GenericImageView, Rgba, RgbaImage};
use imageproc::rect::Rect;
use std::fs;
use std::process::Command;

pub fn detect_display() -> (u32, u32) {
    if let Ok(output) = Command::new("xrandr").arg("--current").output() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut fallback = None;
        for line in stdout.lines() {
            if line.contains(" connected") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                let mut res_part = "";
                for part in &parts {
                    if part.contains('x') && part.contains('+') {
                        res_part = part.split('+').next().unwrap_or("");
                        break;
                    }
                }
                if res_part.is_empty() {
                    for part in &parts {
                        if part.contains('x') && !part.contains('+') {
                            res_part = part;
                            break;
                        }
                    }
                }

                if let Some((w_str, h_str)) = res_part.split_once('x')
                    && let (Ok(w), Ok(h)) = (w_str.parse::<u32>(), h_str.parse::<u32>()) {
                        if line.contains(" primary ") {
                            return (w, h);
                        }
                        if fallback.is_none() {
                            fallback = Some((w, h));
                        }
                    }
            }
        }
        if let Some(fb) = fallback {
            return fb;
        }
    }
    (1920, 1080)
}

pub fn fetch_and_render(
    art: &Artwork,
    config: &Config,
    target_width: u32,
    target_height: u32,
    output_path: &str,
) -> Result<()> {
    // Use locally cached image if available, otherwise download
    let bytes = if let Some(ref local_path) = art.local_path {
        let path = std::path::Path::new(local_path);
        if path.exists() {
            std::fs::read(path)?
        } else {
            reqwest::blocking::get(&art.image_url)?.bytes()?.to_vec()
        }
    } else {
        reqwest::blocking::get(&art.image_url)?.bytes()?.to_vec()
    };

    let img = image::load_from_memory(&bytes)?;

    let cropped = crop_to_aspect(img, target_width, target_height);
    let mut final_img = cropped.resize_exact(
        target_width,
        target_height,
        image::imageops::FilterType::Lanczos3,
    );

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

fn hex_to_rgba(hex: &str, override_alpha: Option<u8>) -> Result<Rgba<u8>> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 && hex.len() != 8 {
        return Err(anyhow!("Invalid hex color"));
    }
    let r = u8::from_str_radix(&hex[0..2], 16)?;
    let g = u8::from_str_radix(&hex[2..4], 16)?;
    let b = u8::from_str_radix(&hex[4..6], 16)?;
    let a = if let Some(a) = override_alpha {
        a
    } else if hex.len() == 8 {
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

fn measure_text(font: &FontVec, scale: PxScale, text: &str) -> (i32, i32) {
    let scaled_font = font.as_scaled(scale);
    let mut caret = 0.0;
    let mut prev = None;
    for c in text.chars() {
        let id = scaled_font.glyph_id(c);
        if let Some(p) = prev {
            caret += scaled_font.kern(p, id);
        }
        caret += scaled_font.h_advance(id);
        prev = Some(id);
    }
    (caret.ceil() as i32, scaled_font.height().ceil() as i32)
}

fn draw_text_blended(
    canvas: &mut RgbaImage,
    font: &FontVec,
    scale: PxScale,
    text: &str,
    color: Rgba<u8>,
    start_x: i32,
    start_y: i32,
) {
    let scaled_font = font.as_scaled(scale);
    let mut caret = 0.0;
    let mut prev = None;

    // Calculate vertical offset to match top-aligned text
    let ascent = scaled_font.ascent();

    for c in text.chars() {
        let id = scaled_font.glyph_id(c);
        let mut glyph = id.with_scale_and_position(
            scale,
            ab_glyph::Point {
                x: caret,
                y: ascent,
            },
        );

        if let Some(p) = prev {
            caret += scaled_font.kern(p, id);
            glyph.position.x = caret;
        }

        if let Some(outlined) = scaled_font.outline_glyph(glyph.clone()) {
            let bounds = outlined.px_bounds();

            outlined.draw(|x, y, coverage| {
                let px_x = start_x + bounds.min.x as i32 + x as i32;
                let px_y = start_y + bounds.min.y as i32 + y as i32;

                if px_x >= 0
                    && px_y >= 0
                    && px_x < canvas.width() as i32
                    && px_y < canvas.height() as i32
                {
                    let mut pixel = *canvas.get_pixel(px_x as u32, px_y as u32);
                    let alpha = (color[3] as f32 * coverage) as u8;
                    let a = alpha as f32 / 255.0;
                    let inv_a = 1.0 - a;
                    let out_a = pixel[3] as f32 / 255.0;

                    let result_a = a + out_a * inv_a;
                    if result_a > 0.0 {
                        pixel[0] = ((color[0] as f32 * a + pixel[0] as f32 * out_a * inv_a)
                            / result_a) as u8;
                        pixel[1] = ((color[1] as f32 * a + pixel[1] as f32 * out_a * inv_a)
                            / result_a) as u8;
                        pixel[2] = ((color[2] as f32 * a + pixel[2] as f32 * out_a * inv_a)
                            / result_a) as u8;
                        pixel[3] = (result_a * 255.0) as u8;
                        canvas.put_pixel(px_x as u32, px_y as u32, pixel);
                    }
                }
            });
            caret += scaled_font.h_advance(id);
        } else {
            caret += scaled_font.h_advance(id);
        }
        prev = Some(id);
    }
}

fn draw_rounded_rect_blended(canvas: &mut RgbaImage, rect: Rect, radius: i32, color: Rgba<u8>) {
    let x0 = rect.left();
    let y0 = rect.top();
    let x1 = rect.left() + rect.width() as i32;
    let y1 = rect.top() + rect.height() as i32;

    let cx1 = x0 + radius;
    let cy1 = y0 + radius;
    let cx2 = x1 - 1 - radius;
    let cy2 = y0 + radius;
    let cx3 = x1 - 1 - radius;
    let cy3 = y1 - 1 - radius;
    let cx4 = x0 + radius;
    let cy4 = y1 - 1 - radius;

    for py in y0..y1 {
        for px in x0..x1 {
            let mut dx = 0.0;
            let mut dy = 0.0;

            if px < cx1 && py < cy1 {
                dx = (cx1 - px) as f32;
                dy = (cy1 - py) as f32;
            } else if px > cx2 && py < cy2 {
                dx = (px - cx2) as f32;
                dy = (cy2 - py) as f32;
            } else if px > cx3 && py > cy3 {
                dx = (px - cx3) as f32;
                dy = (py - cy3) as f32;
            } else if px < cx4 && py > cy4 {
                dx = (cx4 - px) as f32;
                dy = (py - cy4) as f32;
            }

            let dist = (dx * dx + dy * dy).sqrt();
            let mut coverage = 1.0;
            let rf = radius as f32;
            if dist > rf {
                coverage = (rf + 1.0 - dist).clamp(0.0, 1.0);
            }

            if coverage > 0.0
                && px >= 0 && py >= 0 && px < canvas.width() as i32 && py < canvas.height() as i32 {
                    let mut pixel = *canvas.get_pixel(px as u32, py as u32);
                    let alpha = (color[3] as f32 * coverage) as u8;
                    let a = alpha as f32 / 255.0;
                    let inv_a = 1.0 - a;
                    let out_a = pixel[3] as f32 / 255.0;
                    let result_a = a + out_a * inv_a;
                    if result_a > 0.0 {
                        pixel[0] = ((color[0] as f32 * a + pixel[0] as f32 * out_a * inv_a)
                            / result_a) as u8;
                        pixel[1] = ((color[1] as f32 * a + pixel[1] as f32 * out_a * inv_a)
                            / result_a) as u8;
                        pixel[2] = ((color[2] as f32 * a + pixel[2] as f32 * out_a * inv_a)
                            / result_a) as u8;
                        pixel[3] = (result_a * 255.0) as u8;
                        canvas.put_pixel(px as u32, py as u32, pixel);
                    }
                }
        }
    }
}

fn wrap_text(
    font: &FontVec,
    scale: PxScale,
    text: &str,
    max_width: i32,
    max_lines: usize,
) -> Vec<String> {
    let mut words = text.split_whitespace().collect::<Vec<&str>>();
    if words.is_empty() {
        return vec![];
    }

    let mut lines = Vec::new();
    let mut current = words.remove(0).to_string();

    while !words.is_empty() {
        let candidate = format!("{} {}", current, words[0]);
        let (w, _) = measure_text(font, scale, &candidate);
        if w <= max_width {
            current = candidate;
            words.remove(0);
        } else {
            lines.push(current);
            if lines.len() >= max_lines - 1 {
                current = words.join(" ");
                words.clear();
                break;
            }
            current = words.remove(0).to_string();
        }
    }
    lines.push(current);

    let last = lines.last_mut().unwrap();
    let (mut w, _) = measure_text(font, scale, last);
    while w > max_width && last.len() > 3 {
        last.pop();
        last.pop();
        last.push('…');
        let (nw, _) = measure_text(font, scale, last);
        w = nw;
    }
    lines
}

fn draw_caption(img: &mut DynamicImage, art: &Artwork, config: &Config) -> Result<()> {
    let title_font_bytes = find_font("DejaVu Sans", true).unwrap_or_else(|_| vec![]);
    let meta_font_bytes = find_font("DejaVu Sans", false).unwrap_or_else(|_| vec![]);
    if title_font_bytes.is_empty() || meta_font_bytes.is_empty() {
        return Err(anyhow!(
            "Could not find required fonts. Please install DejaVu Sans."
        ));
    }
    let title_font = FontVec::try_from_vec(title_font_bytes).unwrap();
    let meta_font = FontVec::try_from_vec(meta_font_bytes).unwrap();

    let title_scale = PxScale::from(config.caption.title_size_px);
    let meta_scale = PxScale::from(config.caption.meta_size_px);

    let max_width = (img.width() as f32 * config.caption.max_width_ratio).round() as i32;
    let padding_x = config.caption.padding_x_px as i32;
    let padding_y = config.caption.padding_y_px as i32;
    let text_width = max_width - padding_x * 2;

    let mut meta_text = art.artist.clone();
    if let Some(date) = &art.artwork_date {
        meta_text.push_str(&format!(", {}", date));
    }
    meta_text.push_str(&format!("  ·  {}", art.museum));

    let title_lines = wrap_text(&title_font, title_scale, &art.title, text_width, 2);
    let meta_lines = if !meta_text.is_empty() {
        wrap_text(&meta_font, meta_scale, &meta_text, text_width, 2)
    } else {
        vec![]
    };

    let title_line_gap = 2i32;
    let title_width = title_lines
        .iter()
        .map(|l| measure_text(&title_font, title_scale, l).0)
        .max()
        .unwrap_or(1);
    let meta_width = meta_lines
        .iter()
        .map(|l| measure_text(&meta_font, meta_scale, l).0)
        .max()
        .unwrap_or(0);

    let card_width = max_width.min(title_width.max(meta_width) + padding_x * 2);

    let title_height_sum: i32 = title_lines
        .iter()
        .map(|l| measure_text(&title_font, title_scale, l).1)
        .sum();
    let title_height = title_height_sum + 0.max(title_lines.len() as i32 - 1) * title_line_gap;

    let meta_height_sum: i32 = meta_lines
        .iter()
        .map(|l| measure_text(&meta_font, meta_scale, l).1)
        .sum();

    let mut card_height = padding_y * 2 + title_height;
    if !meta_lines.is_empty() {
        card_height += config.caption.line_gap_px as i32
            + meta_height_sum
            + 0.max(meta_lines.len() as i32 - 1) * title_line_gap;
    }

    let margin = config.caption.margin_px as i32;

    let (mut x, mut y) = (0, 0);
    if config.caption.position == "bottom-right" {
        x = img.width() as i32 - card_width - margin;
        y = img.height() as i32 - card_height - margin;
    }

    let rect = Rect::at(x, y).of_size(card_width as u32, card_height as u32);

    let mut rgba_img = img.to_rgba8();

    let shadow_rect = Rect::at(x + 2, y + 2).of_size(card_width as u32, card_height as u32);
    draw_rounded_rect_blended(&mut rgba_img, shadow_rect, 6, Rgba([0, 0, 0, 62]));

    let border_color_str = &config.caption.border;
    let border_color = if border_color_str == "auto" {
        let mut r = 0u64;
        let mut g = 0u64;
        let mut b = 0u64;
        let step_x = (img.width() / 20).max(1);
        let step_y = (img.height() / 20).max(1);
        let mut count = 0;
        for py in (0..img.height()).step_by(step_y as usize) {
            for px in (0..img.width()).step_by(step_x as usize) {
                let pixel = img.get_pixel(px, py);
                r += pixel[0] as u64;
                g += pixel[1] as u64;
                b += pixel[2] as u64;
                count += 1;
            }
        }
        if count > 0 {
            Rgba([(r / count) as u8, (g / count) as u8, (b / count) as u8, 255])
        } else {
            Rgba([65, 72, 104, 255]) // fallback
        }
    } else {
        hex_to_rgba(border_color_str, None)?
    };

    let border_rect = Rect::at(x - 1, y - 1).of_size(card_width as u32 + 2, card_height as u32 + 2);
    draw_rounded_rect_blended(&mut rgba_img, border_rect, 6, border_color);

    let bg_color = hex_to_rgba(&config.caption.background, None)?;
    draw_rounded_rect_blended(&mut rgba_img, rect, 5, bg_color);

    let title_color = hex_to_rgba(&config.caption.title_color, None)?;
    let meta_color = hex_to_rgba(&config.caption.meta_color, None)?;

    let mut ty = y + padding_y;
    for (index, line) in title_lines.iter().enumerate() {
        draw_text_blended(
            &mut rgba_img,
            &title_font,
            title_scale,
            line,
            title_color,
            x + padding_x,
            ty,
        );
        ty += measure_text(&title_font, title_scale, line).1;
        if index < title_lines.len() - 1 {
            ty += title_line_gap;
        }
    }

    if !meta_lines.is_empty() {
        ty += config.caption.line_gap_px as i32;
        for (index, line) in meta_lines.iter().enumerate() {
            draw_text_blended(
                &mut rgba_img,
                &meta_font,
                meta_scale,
                line,
                meta_color,
                x + padding_x,
                ty,
            );
            ty += measure_text(&meta_font, meta_scale, line).1;
            if index < meta_lines.len() - 1 {
                ty += title_line_gap;
            }
        }
    }

    *img = DynamicImage::ImageRgba8(rgba_img);
    Ok(())
}
