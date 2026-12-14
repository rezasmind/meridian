#![cfg(any(target_os = "android", test))]

use meridian::{updates, verified_profile};
use serde_json::{Value, json};

fn validate(body: &str, release: bool) -> Option<Value> {
    if release {
        return Some(match updates::available(body).ok()? {
            Some(u) => json!({
                "tag": u.tag(),
                "url": u.url(true),
                "checksums": u.checksums_url(),
                "apk": u.package().is_some(),
                "canInstall": u.can_install()
            }),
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
    let city = data["city"].as_str().unwrap_or("");
    let mut result = json!({
        "ip":ip.to_string(), "city":city, "zone":zone, "locale":profile.locale, "country":profile.country
    });
    if let (Some(lat), Some(lon)) = (data["latitude"].as_f64(), data["longitude"].as_f64())
        && (-90.0..=90.0).contains(&lat)
        && (-180.0..=180.0).contains(&lon)
    {
        result["latitude"] = json!(lat);
        result["longitude"] = json!(lon);
    }
    Some(result)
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
        let mut sample: Value = serde_json::from_str(valid).unwrap();
        sample["latitude"] = json!(52.52);
        sample["longitude"] = json!(13.4);
        let location = validate(&sample.to_string(), false).unwrap();
        assert_eq!(location["latitude"], 52.52);
        sample["longitude"] = json!(181);
        assert!(validate(&sample.to_string(), false).unwrap()["latitude"].is_null());
        assert!(validate(&valid.replace("DE", "US"), false).is_none());
        assert!(validate(&valid.replace("2001:db8::1", "bad"), false).is_none());
    }
}
