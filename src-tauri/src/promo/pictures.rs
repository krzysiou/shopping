//! Product pictures: the part of a leaflet page showing a product, saved as a
//! small file of its own so it loads quickly and outlives the leaflet.

use std::{collections::HashSet, path::Path};

use anyhow::{anyhow, Result};

/// The longest side of a saved picture, in pixels.
#[cfg(target_os = "macos")]
const LONGEST: usize = 520;

/// The file name for a part of a page. The same part of the same page always
/// has the same name, so it is cut only once.
pub fn name(image_url: &str, crop: [f64; 4]) -> String {
    let key = format!("{image_url}#{:.3},{:.3},{:.3},{:.3}", crop[0], crop[1], crop[2], crop[3]);
    // FNV-1a: stable across builds, unlike the standard library's hasher.
    let hash = key
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3));
    format!("{hash:016x}.jpg")
}

/// Whether `name` is one this module makes, and so safe to open as a file.
pub fn is_name(name: &str) -> bool {
    name.strip_suffix(".jpg").is_some_and(|stem| stem.len() == 16 && stem.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Deletes pictures that nothing refers to any more.
pub fn keep_only(folder: &Path, names: &HashSet<String>) -> Result<()> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Ok(());
    };
    for entry in entries {
        let entry = entry?;
        let file = entry.file_name();
        let file = file.to_string_lossy();
        if !names.contains(file.as_ref()) {
            std::fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

/// Cuts `crop` (left, top, width and height as fractions) out of a page and
/// saves it at `destination`.
#[cfg(target_os = "macos")]
pub fn save(page: &objc2_core_graphics::CGImage, crop: [f64; 4], destination: &Path) -> Result<()> {
    use objc2_core_foundation::{CFString, CFURL};
    use objc2_image_io::CGImageDestination;

    use crate::promo::image::{self, Tile};

    let (page_width, page_height) = image::size(page);
    let (width, height) = (page_width as f64, page_height as f64);
    let part = Tile {
        page: (width, height),
        left: (crop[0] * width).floor().clamp(0.0, width - 1.0),
        top: (crop[1] * height).floor().clamp(0.0, height - 1.0),
        width: (crop[2] * width).ceil().max(1.0),
        height: (crop[3] * height).ceil().max(1.0),
    };
    let mut piece = part.cut(page)?;
    let (piece_width, piece_height) = image::size(&piece);
    let longest = piece_width.max(piece_height);
    if longest > LONGEST {
        let scale = |side: usize| (side * LONGEST / longest).max(1);
        piece = image::resize(&piece, scale(piece_width), scale(piece_height))?;
    }

    // Written beside its final name, so a half written file is never shown.
    let staging = destination.with_extension("tmp");
    let url = CFURL::from_file_path(&staging).ok_or_else(|| anyhow!("an unusable picture path"))?;
    let kind = CFString::from_static_str("public.jpeg");
    // SAFETY: no options or properties are passed.
    let written = unsafe {
        let target = CGImageDestination::with_url(&url, &kind, 1, None).ok_or_else(|| anyhow!("saving a picture"))?;
        target.add_image(&piece, None);
        target.finalize()
    };
    if !written {
        return Err(anyhow!("saving a picture"));
    }
    std::fs::rename(staging, destination)?;
    Ok(())
}
