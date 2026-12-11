//! Finds the product photos on a leaflet page with Apple's on-device subject
//! detection. It finds only a handful of subjects at a time, so the page is
//! also looked at in pieces.

use anyhow::{anyhow, Result};
use objc2::{rc::autoreleasepool, AnyThread};
use objc2_core_graphics::CGImage;
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow, CVPixelBufferGetHeight,
    CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
};
use objc2_foundation::{NSArray, NSDictionary};
use objc2_vision::{VNGenerateForegroundInstanceMaskRequest, VNImageRequestHandler, VNRequest};

use crate::promo::image::{self, Tile};

/// Columns and rows the page is cut into for the passes.
const GRIDS: [(usize, usize); 4] = [(1, 1), (1, 3), (2, 3), (3, 4)];
/// Labels with fewer mask pixels than this are specks.
const MINIMUM_PIXELS: usize = 200;

/// Boxes around the things standing out on the page, as left, top, width and
/// height in fractions of the page. The same thing found twice is listed once.
pub fn detect(page: &CGImage) -> Result<Vec<[f64; 4]>> {
    let size = image::size(page);
    let mut found: Vec<[f64; 4]> = Vec::new();
    for (columns, rows) in GRIDS {
        for row in 0..rows {
            for column in 0..columns {
                let tile = Tile::new(size, (columns, rows), (column, row));
                for found_box in autoreleasepool(|_| subjects(page, &tile))? {
                    if !found.iter().any(|known| same(*known, found_box)) {
                        found.push(found_box);
                    }
                }
            }
        }
    }
    Ok(found)
}

fn same(a: [f64; 4], b: [f64; 4]) -> bool {
    let width = (a[0] + a[2]).min(b[0] + b[2]) - a[0].max(b[0]);
    let height = (a[1] + a[3]).min(b[1] + b[3]) - a[1].max(b[1]);
    let shared = width.max(0.0) * height.max(0.0);
    shared > 0.8 * (a[2] * a[3] + b[2] * b[3] - shared)
}

/// The subjects of one piece of the page that are whole within it.
fn subjects(page: &CGImage, tile: &Tile) -> Result<Vec<[f64; 4]>> {
    let piece = tile.cut(page)?;
    // SAFETY: no options are passed.
    let handler = unsafe {
        VNImageRequestHandler::initWithCGImage_options(VNImageRequestHandler::alloc(), &piece, &NSDictionary::new())
    };
    // SAFETY: a plain initializer of a request with no inputs.
    let request = unsafe { VNGenerateForegroundInstanceMaskRequest::new() };
    let as_request: &VNRequest = &request;
    handler
        .performRequests_error(&NSArray::from_slice(&[as_request]))
        .map_err(|error| anyhow!("finding products on a leaflet page: {error}"))?;

    let mut boxes = Vec::new();
    // SAFETY: reads the results of the request just performed.
    for observation in unsafe { request.results() }.iter().flat_map(|results| results.iter()) {
        // SAFETY: the mask belongs to the observation, which outlives it here.
        let mask = unsafe { observation.instanceMask() };
        for [left, top, right, bottom] in label_boxes(&mask)? {
            if !tile.cuts(left, top, right, bottom) {
                boxes.push(tile.on_page(left, top, right, bottom));
            }
        }
    }
    Ok(boxes)
}

/// The mask holds one byte per pixel naming the subject it belongs to, zero for
/// the background. Returns the box around each subject, in fractions of the mask.
fn label_boxes(mask: &CVPixelBuffer) -> Result<Vec<[f64; 4]>> {
    let flags = CVPixelBufferLockFlags::ReadOnly;
    // SAFETY: the buffer is unlocked again below.
    if unsafe { CVPixelBufferLockBaseAddress(mask, flags) } != 0 {
        return Err(anyhow!("reading a product mask"));
    }
    let width = CVPixelBufferGetWidth(mask);
    let height = CVPixelBufferGetHeight(mask);
    let stride = CVPixelBufferGetBytesPerRow(mask);
    let base = CVPixelBufferGetBaseAddress(mask).cast::<u8>();

    // Left, top, right, bottom and pixel count of each label.
    let mut labels = [(usize::MAX, usize::MAX, 0usize, 0usize, 0usize); 256];
    if !base.is_null() {
        for y in 0..height {
            // SAFETY: the locked buffer has `height` rows of `stride` bytes, each
            // starting with `width` one byte pixels.
            let row = unsafe { std::slice::from_raw_parts(base.add(y * stride), width) };
            for (x, label) in row.iter().enumerate().filter(|(_, label)| **label > 0) {
                let found = &mut labels[usize::from(*label)];
                *found = (found.0.min(x), found.1.min(y), found.2.max(x + 1), found.3.max(y + 1), found.4 + 1);
            }
        }
    }
    // SAFETY: locked above with the same flags.
    unsafe { CVPixelBufferUnlockBaseAddress(mask, flags) };

    Ok(labels
        .iter()
        .filter(|label| label.4 >= MINIMUM_PIXELS)
        .map(|label| {
            [
                label.0 as f64 / width as f64,
                label.1 as f64 / height as f64,
                label.2 as f64 / width as f64,
                label.3 as f64 / height as f64,
            ]
        })
        .collect())
}
