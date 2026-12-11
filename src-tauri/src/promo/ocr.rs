use serde::{Deserialize, Serialize};

#[cfg(target_os = "macos")]
use crate::promo::{
    image::{self, Tile},
    merge,
};

/// One line of text on a leaflet page. Positions are fractions of the page,
/// measured from its top left corner.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Line {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub text: String,
}

/// How the stored text and photo boxes of a page were read. Raised when either
/// changes, so that pages are read again.
pub const VERSION: u32 = 3;

/// The readings taken of every page: columns and rows it is cut into, and how
/// much each piece is enlarged. The whole page at its own size comes first.
#[cfg(target_os = "macos")]
const PASSES: [(usize, usize, usize); 4] = [(1, 1, 1), (1, 1, 2), (2, 3, 1), (2, 3, 2)];

/// Reads the text of a page image with Apple's on-device text recognition: as a
/// whole and in overlapping pieces, at two sizes, merged into one result.
#[cfg(target_os = "macos")]
pub fn recognize(page: &objc2_core_graphics::CGImage) -> anyhow::Result<Vec<Line>> {
    use objc2::rc::autoreleasepool;

    let size = image::size(page);
    let mut readings = Vec::new();
    for (columns, rows, scale) in PASSES {
        let mut lines = Vec::new();
        for row in 0..rows {
            for column in 0..columns {
                let tile = Tile::new(size, (columns, rows), (column, row));
                // Each piece releases its images before the next is read.
                lines.extend(autoreleasepool(|_| read(page, &tile, scale))?);
            }
        }
        readings.push(lines);
    }
    Ok(merge::merge(readings))
}

/// The lines of one piece, positioned on the whole page. Lines running into a
/// seam are dropped: a neighbouring piece has them whole.
#[cfg(target_os = "macos")]
fn read(page: &objc2_core_graphics::CGImage, tile: &Tile, scale: usize) -> anyhow::Result<Vec<Line>> {
    use objc2::AnyThread;
    use objc2_foundation::{NSArray, NSDictionary, NSString};
    use objc2_vision::{VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel};

    let mut piece = tile.cut(page)?;
    if scale > 1 {
        let (width, height) = image::size(&piece);
        piece = image::resize(&piece, width * scale, height * scale)?;
    }
    // SAFETY: no options are passed.
    let handler = unsafe {
        VNImageRequestHandler::initWithCGImage_options(VNImageRequestHandler::alloc(), &piece, &NSDictionary::new())
    };
    let request = VNRecognizeTextRequest::new();
    request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
    request.setUsesLanguageCorrection(true);
    request.setRecognitionLanguages(&NSArray::from_retained_slice(&[NSString::from_str("pl-PL")]));

    let as_request: &VNRequest = &request;
    handler
        .performRequests_error(&NSArray::from_slice(&[as_request]))
        .map_err(|error| anyhow::anyhow!("reading text from a leaflet page: {error}"))?;

    let mut lines = Vec::new();
    for observation in request.results().iter().flat_map(|results| results.iter()) {
        let Some(candidate) = observation.topCandidates(1).firstObject() else {
            continue;
        };
        // SAFETY: reads a value of an observation Vision just produced.
        let bounds = unsafe { observation.boundingBox() };
        // Vision measures from the bottom left, in fractions of the piece.
        let (left, right) = (bounds.origin.x, bounds.origin.x + bounds.size.width);
        let (top, bottom) = (1.0 - bounds.origin.y - bounds.size.height, 1.0 - bounds.origin.y);
        if tile.cuts(left, top, right, bottom) {
            continue;
        }
        let [x, y, w, h] = tile.on_page(left, top, right, bottom);
        lines.push(Line { x, y, w, h, text: candidate.string().to_string() });
    }
    Ok(lines)
}
