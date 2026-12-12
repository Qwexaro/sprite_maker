use image::{Rgba, RgbaImage};

pub fn remove_color_fringe(img: &mut RgbaImage, strength: f32) {
    let (w, h) = img.dimensions();
    let alpha_map: Vec<u8> = img.pixels().map(|p| p[3]).collect();
    let radius: i32 = 3;

    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize;
            let alpha = alpha_map[idx];

            if alpha == 0 || alpha == 255 {
                continue;
            }

            let (mut sum_r, mut sum_g, mut sum_b, mut weight_sum) = (0.0, 0.0, 0.0, 0.0);

            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0 && nx < w as i32 && ny >= 0 && ny < h as i32 {
                        let n_idx = (ny as u32 * w + nx as u32) as usize;
                        if alpha_map[n_idx] >= 240 {
                            let neighbor = img.get_pixel(nx as u32, ny as u32);
                            let dist_sq = (dx * dx + dy * dy) as f32;
                            let weight = 1.0 / (1.0 + dist_sq);
                            sum_r += neighbor[0] as f32 * weight;
                            sum_g += neighbor[1] as f32 * weight;
                            sum_b += neighbor[2] as f32 * weight;
                            weight_sum += weight;
                        }
                    }
                }
            }

            if weight_sum > 0.0 {
                let px = *img.get_pixel(x, y);
                let clean_r = sum_r / weight_sum;
                let clean_g = sum_g / weight_sum;
                let clean_b = sum_b / weight_sum;

                let blend = strength * (1.0 - (alpha as f32 / 255.0));
                let r = (px[0] as f32 * (1.0 - blend) + clean_r * blend) as u8;
                let g = (px[1] as f32 * (1.0 - blend) + clean_g * blend) as u8;
                let b = (px[2] as f32 * (1.0 - blend) + clean_b * blend) as u8;

                img.put_pixel(x, y, Rgba([r, g, b, alpha]));
            }
        }
    }
}
