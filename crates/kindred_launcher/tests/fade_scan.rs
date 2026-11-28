use image::{Rgba, RgbaImage};

const AGREEMENT_BLOCK_ROWS: u32 = 16;
const SPIKE_WINDOW_COLUMNS: usize = 6;

pub struct FadeScan {
    pub largest_neighbour_step: u8,
    pub largest_column_spike: f32,
}

pub struct ScanRegion {
    pub left: u32,
    pub right: u32,
    pub top: u32,
    pub bottom: u32,
}

pub fn scan_fade(image: &RgbaImage, region: &ScanRegion) -> FadeScan {
    let columns = (region.right - region.left - 1) as usize;
    let mut scan = FadeScan {
        largest_neighbour_step: 0,
        largest_column_spike: 0.0,
    };
    let mut block_top = region.top;
    while block_top + AGREEMENT_BLOCK_ROWS <= region.bottom {
        let mut agreement = vec![0.0f32; columns];
        for (column, share) in agreement.iter_mut().enumerate() {
            let x = region.left + column as u32;
            let (mut ups, mut downs) = (0u32, 0u32);
            for y in block_top..block_top + AGREEMENT_BLOCK_ROWS {
                let step =
                    i16::from(image.get_pixel(x + 1, y)[1]) - i16::from(image.get_pixel(x, y)[1]);
                scan.largest_neighbour_step =
                    scan.largest_neighbour_step.max(step.unsigned_abs() as u8);
                ups += u32::from(step > 0);
                downs += u32::from(step < 0);
            }
            *share = ups.max(downs) as f32 / AGREEMENT_BLOCK_ROWS as f32;
        }
        for column in SPIKE_WINDOW_COLUMNS..columns - SPIKE_WINDOW_COLUMNS {
            let around: f32 = (column - SPIKE_WINDOW_COLUMNS..=column + SPIKE_WINDOW_COLUMNS)
                .filter(|&other| other != column)
                .map(|other| agreement[other])
                .sum::<f32>()
                / (SPIKE_WINDOW_COLUMNS * 2) as f32;
            scan.largest_column_spike = scan.largest_column_spike.max(agreement[column] - around);
        }
        block_top += AGREEMENT_BLOCK_ROWS;
    }
    scan
}

pub fn region_image(image: &RgbaImage, region: &ScanRegion) -> RgbaImage {
    image::imageops::crop_imm(
        image,
        region.left,
        region.top,
        region.right - region.left,
        region.bottom - region.top,
    )
    .to_image()
}

pub fn boosted(image: &RgbaImage, factor: f32) -> RgbaImage {
    let count = image.pixels().count() as f32;
    let mean = image.pixels().map(|pixel| f32::from(pixel[1])).sum::<f32>() / count;
    let mut out = image.clone();
    for pixel in out.pixels_mut() {
        let stretch =
            |level: u8| (128.0 + (f32::from(level) - mean) * factor).clamp(0.0, 255.0) as u8;
        *pixel = Rgba([stretch(pixel[0]), stretch(pixel[1]), stretch(pixel[2]), 255]);
    }
    out
}
