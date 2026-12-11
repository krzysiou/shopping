//! Page pictures: decoding them and cutting them into pieces.

use anyhow::{anyhow, Result};
use objc2_core_foundation::{CFData, CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGBitmapContextCreateImage, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo,
    CGInterpolationQuality,
};
use objc2_image_io::CGImageSource;

/// A downloaded page picture.
pub fn decode(bytes: &[u8]) -> Result<CFRetained<CGImage>> {
    let data = CFData::from_bytes(bytes);
    // SAFETY: no options are passed, and the source keeps the data alive.
    unsafe { CGImageSource::with_data(&data, None).and_then(|source| source.image_at_index(0, None)) }
        .ok_or_else(|| anyhow!("a leaflet page is not a readable image"))
}

pub fn size(image: &CGImage) -> (usize, usize) {
    (CGImage::width(Some(image)), CGImage::height(Some(image)))
}

/// A rectangle of the page, in pixels from its top left corner.
pub struct Tile {
    pub page: (f64, f64),
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Tile {
    /// One piece of a grid of columns and rows laid over the page.
    pub fn new(page: (usize, usize), grid: (usize, usize), at: (usize, usize)) -> Self {
        let page = (page.0 as f64, page.1 as f64);
        // Pieces overlap, so that anything on a seam is whole in one of them.
        let span = |length: f64, count: usize, index: usize, margin: f64| {
            let step = length / count as f64;
            let margin = if count > 1 { length * margin } else { 0.0 };
            let start = (index as f64 * step - margin).max(0.0).floor();
            let end = ((index + 1) as f64 * step + margin).min(length);
            (start, (end - start).floor())
        };
        let (left, width) = span(page.0, grid.0, at.0, 0.12);
        let (top, height) = span(page.1, grid.1, at.1, 0.06);
        Self { page, left, top, width, height }
    }

    pub fn cut(&self, image: &CGImage) -> Result<CFRetained<CGImage>> {
        let rect = CGRect::new(CGPoint::new(self.left, self.top), CGSize::new(self.width, self.height));
        CGImage::with_image_in_rect(Some(image), rect).ok_or_else(|| anyhow!("cutting a leaflet page"))
    }

    /// Whether a box, in fractions of this piece from its top left, runs into
    /// a side that is not also a side of the page.
    pub fn cuts(&self, left: f64, top: f64, right: f64, bottom: f64) -> bool {
        (left < 0.004 && self.left > 0.0)
            || (right > 0.996 && self.left + self.width < self.page.0 - 1.0)
            || (top < 0.003 && self.top > 0.0)
            || (bottom > 0.997 && self.top + self.height < self.page.1 - 1.0)
    }

    /// The same box in fractions of the whole page, as left, top, width, height.
    pub fn on_page(&self, left: f64, top: f64, right: f64, bottom: f64) -> [f64; 4] {
        [
            (self.left + left * self.width) / self.page.0,
            (self.top + top * self.height) / self.page.1,
            (right - left) * self.width / self.page.0,
            (bottom - top) * self.height / self.page.1,
        ]
    }
}

/// The image drawn at `width` by `height` pixels, smoothly.
pub fn resize(image: &CGImage, width: usize, height: usize) -> Result<CFRetained<CGImage>> {
    let colors = CGColorSpace::new_device_rgb().ok_or_else(|| anyhow!("no colour space"))?;
    // SAFETY: Core Graphics allocates and owns the pixel buffer.
    let context = unsafe {
        CGBitmapContextCreate(
            std::ptr::null_mut(),
            width,
            height,
            8,
            0,
            Some(&colors),
            CGImageAlphaInfo::NoneSkipLast.0,
        )
    }
    .ok_or_else(|| anyhow!("preparing a picture"))?;
    CGContext::set_interpolation_quality(Some(&context), CGInterpolationQuality::High);
    let all = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(width as f64, height as f64));
    CGContext::draw_image(Some(&context), all, Some(image));
    CGBitmapContextCreateImage(Some(&context)).ok_or_else(|| anyhow!("preparing a picture"))
}
