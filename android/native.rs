#![cfg(any(target_os = "android", test))]

use meridian::{updates, verified_profile};
use serde_json::{Value, json};

fn validate(body: &str, release: bool) -> Option<Value> {
    if release {
        return Some(match updates::available(body).ok()? {
            Some(u) => json!({"tag":u.tag(), "url":u.url(true), "apk":u.package().is_some()}),
            None => json!({}),
        });
    }
    let data: Value = serde_json::from_str(body).ok()?;
    if data["success"] != true {
        return None;
    }
    let ip = data["ip"].as_str()?.parse::<std::net::IpAddr>().ok()?;
    let code = data["country_code"].as_str()?;
    let zone = data["timezone"]["id"].as_str()?;
    let profile = verified_profile(code, zone)?;
    Some(json!({"ip":ip.to_string(),"zone":zone,"locale":profile.locale,"country":profile.country}))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_meridian_mobile_MainActivity_validate(
    mut env: jni::JNIEnv,
    _: jni::objects::JClass,
    body: jni::objects::JString,
    release: jni::sys::jboolean,
) -> jni::sys::jstring {
    let result = env.get_string(&body).ok().and_then(|s| {
        let input: String = s.into();
        validate(&input, release != 0)
    });
    result
        .and_then(|v| env.new_string(v.to_string()).ok())
        .map_or(std::ptr::null_mut(), |s| s.into_raw())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_location_pair() {
        let valid = r#"{"success":true,"ip":"2001:db8::1","country_code":"DE","timezone":{"id":"Europe/Berlin"}}"#;
        assert_eq!(validate(valid, false).unwrap()["locale"], "de-DE");
        assert!(validate(&valid.replace("DE", "US"), false).is_none());
        assert!(validate(&valid.replace("2001:db8::1", "bad"), false).is_none());
    }
}
