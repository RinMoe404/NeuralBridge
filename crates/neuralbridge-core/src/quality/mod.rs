//! Still-image quality metrics implemented locally (PSNR, global SSIM, MSE).

use std::path::Path;

use image::GenericImageView;
use serde::{Deserialize, Serialize};

use crate::error::{NbError, Result, codes};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QualityReport {
    pub width: u32,
    pub height: u32,
    pub mse: f64,
    pub psnr_db: Option<f64>,
    pub ssim: f64,
    pub identical: bool,
}

/// Compare two images. Both inputs are decoded to RGB8 and must have the same
/// dimensions. SSIM is computed per channel with the standard global formula
/// and averaged; it is a coarse but deterministic baseline.
pub fn compare_images(reference: &Path, candidate: &Path) -> Result<QualityReport> {
    let a = image::open(reference).map_err(|e| {
        NbError::from_source(
            codes::IO_FAILURE,
            format!("decode {}", reference.display()),
            e,
        )
    })?;
    let b = image::open(candidate).map_err(|e| {
        NbError::from_source(
            codes::IO_FAILURE,
            format!("decode {}", candidate.display()),
            e,
        )
    })?;
    let (aw, ah) = a.dimensions();
    let (bw, bh) = b.dimensions();
    if (aw, ah) != (bw, bh) {
        return Err(NbError::new(
            codes::IO_FAILURE,
            format!("image dimensions differ: {aw}x{ah} vs {bw}x{bh}"),
        )
        .with_detail("reference", format!("{aw}x{ah}"))
        .with_detail("candidate", format!("{bw}x{bh}")));
    }

    let a = a.to_rgb8();
    let b = b.to_rgb8();
    let pixels = (aw as u64) * (ah as u64);
    let mut se = 0.0f64;
    let mut identical = true;
    for (left, right) in a.pixels().zip(b.pixels()) {
        if left != right {
            identical = false;
        }
        for channel in 0..3 {
            let diff = left[channel] as f64 - right[channel] as f64;
            se += diff * diff;
        }
    }
    let mse = se / (pixels * 3) as f64;
    let psnr_db = if mse == 0.0 {
        None
    } else {
        Some(10.0 * (255.0f64 * 255.0 / mse).log10())
    };

    let mut ssim_total = 0.0;
    for channel in 0..3 {
        ssim_total += ssim_channel(&a, &b, channel);
    }
    let ssim = ssim_total / 3.0;

    Ok(QualityReport {
        width: aw,
        height: ah,
        mse,
        psnr_db,
        ssim,
        identical,
    })
}

fn ssim_channel(a: &image::RgbImage, b: &image::RgbImage, channel: usize) -> f64 {
    let count = (a.width() * a.height()) as f64;
    let mut mean_a = 0.0;
    let mut mean_b = 0.0;
    for (left, right) in a.pixels().zip(b.pixels()) {
        mean_a += left[channel] as f64;
        mean_b += right[channel] as f64;
    }
    mean_a /= count;
    mean_b /= count;

    let mut var_a = 0.0;
    let mut var_b = 0.0;
    let mut cov = 0.0;
    for (left, right) in a.pixels().zip(b.pixels()) {
        let da = left[channel] as f64 - mean_a;
        let db = right[channel] as f64 - mean_b;
        var_a += da * da;
        var_b += db * db;
        cov += da * db;
    }
    let n = count.max(1.0);
    var_a /= n;
    var_b /= n;
    cov /= n;

    const C1: f64 = 6.5025; // (0.01 * 255)^2
    const C2: f64 = 58.5225; // (0.03 * 255)^2
    ((2.0 * mean_a * mean_b + C1) * (2.0 * cov + C2))
        / ((mean_a * mean_a + mean_b * mean_b + C1) * (var_a + var_b + C2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn solid(path: &Path, color: [u8; 3]) {
        let mut image = image::RgbImage::new(16, 16);
        for (_, _, pixel) in image.enumerate_pixels_mut() {
            *pixel = Rgb(color);
        }
        image.save(path).unwrap();
    }

    #[test]
    fn identical_images_are_perfect() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.png");
        let b = dir.path().join("b.png");
        solid(&a, [10, 20, 30]);
        solid(&b, [10, 20, 30]);
        let report = compare_images(&a, &b).unwrap();
        assert!(report.identical);
        assert_eq!(report.psnr_db, None);
        assert!((report.ssim - 1.0).abs() < 1e-9);
    }

    #[test]
    fn different_brightness_is_measured() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.png");
        let b = dir.path().join("b.png");
        solid(&a, [0, 0, 0]);
        solid(&b, [255, 255, 255]);
        let report = compare_images(&a, &b).unwrap();
        assert!(!report.identical);
        assert!(report.mse > 0.0);
        assert!(report.psnr_db.unwrap().is_finite());
        assert!(report.ssim < 0.01);
    }
}
