use objc2::{MainThreadMarker, rc::Retained};
use objc2_core_location::{CLAuthorizationStatus, CLLocationManager};

// Keep the manager alive for the asynchronous system dialog.
thread_local! {
    static MANAGER: Retained<CLLocationManager> = {
        // SAFETY: only accessed after checking the AppKit main thread below.
        #[allow(unsafe_code)]
        unsafe { CLLocationManager::new() }
    };
}

pub fn request() -> Result<bool, String> {
    let _main = MainThreadMarker::new().ok_or("Location access requires the main thread.")?;
    let bundled = std::env::current_exe()
        .ok()
        .is_some_and(|p| p.ends_with("Contents/MacOS/Meridian"));
    if !bundled {
        return Err("Open Meridian.app to request location access.".into());
    }
    MANAGER.with(|manager| {
        // SAFETY: retained manager on its creating thread. The app bundle
        // supplies both macOS location usage descriptions.
        #[allow(unsafe_code)]
        unsafe {
            if manager.authorizationStatus() != CLAuthorizationStatus::NotDetermined {
                return Ok(false);
            }
            manager.requestWhenInUseAuthorization();
        }
        Ok(true)
    })
}
