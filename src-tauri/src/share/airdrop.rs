use std::path::Path;

#[cfg(target_os = "macos")]
thread_local! {
    /// The service of the last AirDrop, kept alive while its window is open.
    static ACTIVE: std::cell::RefCell<Option<objc2::rc::Retained<objc2_app_kit::NSSharingService>>> =
        const { std::cell::RefCell::new(None) };
}

/// Opens the AirDrop window to send `file`. Must run on the main thread.
#[cfg(target_os = "macos")]
pub fn send(file: &Path) -> anyhow::Result<()> {
    use objc2::{rc::Retained, runtime::AnyObject, MainThreadMarker};
    use objc2_app_kit::{NSSharingService, NSSharingServiceNameSendViaAirDrop};
    use objc2_foundation::{NSArray, NSString, NSURL};

    MainThreadMarker::new().ok_or_else(|| anyhow::anyhow!("AirDrop must be opened from the main thread"))?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(&file.to_string_lossy()));
    let object: Retained<AnyObject> = url.into_super().into_super();
    let items = NSArray::from_retained_slice(&[object]);

    // SAFETY: the name is a constant provided by AppKit.
    let name = unsafe { NSSharingServiceNameSendViaAirDrop };
    let service = NSSharingService::sharingServiceNamed(name)
        .ok_or_else(|| anyhow::anyhow!("AirDrop is not available on this Mac"))?;
    unsafe {
        if !service.canPerformWithItems(Some(&items)) {
            anyhow::bail!("AirDrop is not available. Turn on Wi-Fi and Bluetooth and try again.");
        }
        service.performWithItems(&items);
    }
    ACTIVE.set(Some(service));
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn send(_file: &Path) -> anyhow::Result<()> {
    anyhow::bail!("AirDrop needs macOS")
}
