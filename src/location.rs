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

pub fn status() -> &'static str {
    let Some(_) = MainThreadMarker::new() else {
        return "Check System Settings";
    };
    // SAFETY: the manager is created and queried on the main thread.
    #[allow(unsafe_code)]
    MANAGER.with(|manager| unsafe {
        match manager.authorizationStatus() {
            CLAuthorizationStatus::NotDetermined => "Access not requested",
            CLAuthorizationStatus::Denied => "Denied or Location Services off",
            CLAuthorizationStatus::Restricted => "Access restricted",
            CLAuthorizationStatus::AuthorizedAlways
            | CLAuthorizationStatus::AuthorizedWhenInUse => "Allowed by macOS",
            _ => "Check System Settings",
        }
    })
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
