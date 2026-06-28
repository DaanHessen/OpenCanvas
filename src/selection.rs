pub fn crop_loss_fraction(source_width: u32, source_height: u32, target_ratio: f32) -> f32 {
    let source_width = source_width as f32;
    let source_height = source_height as f32;
    let source_ratio = source_width / source_height;

    if source_ratio > target_ratio {
        let new_width = source_height * target_ratio;
        (source_width - new_width) / source_width
    } else {
        let new_height = source_width / target_ratio;
        (source_height - new_height) / source_height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crop_loss_fraction() {
        // Source 200x100 (ratio 2.0). Target ratio 1.0 (square).
        // It must crop width from 200 to 100. Loss is 100/200 = 0.5.
        let loss = crop_loss_fraction(200, 100, 1.0);
        assert!((loss - 0.5).abs() < f32::EPSILON);
    }
}
