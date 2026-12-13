#[cfg(unix)]
use crate::run;
use crate::{Profile, Result, command, verified_profile};
use serde::Deserialize;
use std::net::{IpAddr, Ipv4Addr};

#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    pub interface: String,
    pub source: Ipv4Addr,
    pub tunnel: bool,
}

#[cfg(target_os = "macos")]
pub fn route() -> Option<Route> {
    let table = run("/sbin/route", &["-n", "get", "1.1.1.1"]).ok()?;
    let name = table
        .lines()
        .find_map(|l| l.trim().strip_prefix("interface: "))?;
    let info = run("/sbin/ifconfig", &[name]).ok()?;
    let source = info
        .lines()
        .find_map(|l| l.trim().strip_prefix("inet "))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some(Route {
        interface: name.into(),
        source,
        tunnel: name.starts_with("utun") || name.starts_with("ppp"),
    })
}

#[cfg(target_os = "linux")]
pub fn route() -> Option<Route> {
    let ip = if std::path::Path::new("/usr/sbin/ip").exists() {
        "/usr/sbin/ip"
    } else {
        "/usr/bin/ip"
    };
    let table = run(ip, &["-4", "route", "get", "1.1.1.1"]).ok()?;
    let after = |key| table.split_whitespace().skip_while(|v| *v != key).nth(1);
    let name = after("dev")?;
    let source = after("src")?.parse().ok()?;
    let link = run(ip, &["-d", "link", "show", "dev", name]).ok()?;
    let tunnel = link
        .split_whitespace()
        .any(|t| matches!(t, "wireguard" | "tun" | "ppp" | "link/ppp"));
    Some(Route {
        interface: name.into(),
        source,
        tunnel,
    })
}

#[cfg(windows)]
pub fn route() -> Option<Route> {
    let summary = crate::powershell(r"
        $ip = Find-NetRoute -RemoteIPAddress 1.1.1.1 | Where-Object IPAddress | Select-Object -First 1
        $nic = Get-NetAdapter -IncludeHidden -InterfaceIndex $ip.InterfaceIndex -ErrorAction SilentlyContinue
        $vpn = ($nic.InterfaceDescription -match 'WireGuard|Wintun|OpenVPN|TAP-Windows|VPN') -or
            ($ip.InterfaceAlias -in @(Get-VpnConnection | Where-Object ConnectionStatus -eq Connected | ForEach-Object Name))
        $ip.IPAddress; $ip.InterfaceAlias; $vpn").ok()?;
    let mut fields = summary.lines();
    Some(Route {
        source: fields.next()?.parse().ok()?,
        interface: fields.next()?.into(),
        tunnel: fields.next()? == "True",
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Exit {
    pub ip: IpAddr,
    pub city: String,
    pub profile: Profile,
    pub latitude: f64,
    pub longitude: f64,
    pub route: Route,
}

#[derive(Deserialize)]
struct Response {
    success: bool,
    ip: IpAddr,
    city: String,
    country_code: String,
    latitude: f64,
    longitude: f64,
    timezone: Zone,
}
#[derive(Deserialize)]
struct Zone {
    id: String,
}

const IRAN_IP: &str = "https://api.ipmyp.ir/";

pub fn iran_ip() -> Result<(Route, IpAddr)> {
    let (route, body) = get(false, IRAN_IP, 64)?;
    let ip = body
        .trim()
        .parse()
        .map_err(|_| "IPMYP returned an invalid IP address.")?;
    Ok((route, ip))
}

pub(crate) fn get(tunnel_only: bool, url: &'static str, limit: usize) -> Result<(Route, String)> {
    let before = route().ok_or("IPv4 route unavailable. Check network settings.")?;
    let domestic = url == IRAN_IP;
    if domestic && before.tunnel {
        return Err("VPN detected. Direct check cancelled.".into());
    }
    if tunnel_only && !before.tunnel {
        return Err("Waiting for a VPN tunnel.".into());
    }
    #[cfg(unix)]
    let curl = || command("/usr/bin/curl");
    #[cfg(windows)]
    let curl = || command("curl.exe");

    let request = |resolver: &str| {
        let mut curl = curl();
        curl.arg("-q");
        if !domestic {
            curl.args([
                "--doh-url",
                "https://cloudflare-dns.com/dns-query",
                "--resolve",
                resolver,
            ]);
        }
        // Bind to the observed source. No curlrc, environment proxy, redirect or remote URL input.
        let output = curl
            .args([
                "--silent",
                "--fail",
                "--ipv4",
                "--noproxy",
                "*",
                "--interface",
                &before.source.to_string(),
                "--max-time",
                "10",
                "--max-filesize",
                &limit.to_string(),
                "--user-agent",
                "Meridian-Desktop",
                "--proto",
                "=https",
                "--write-out",
                "\n%{local_ip}",
                url,
            ])
            .env_remove("CURL_CA_BUNDLE")
            .env_remove("SSL_CERT_FILE")
            .env_remove("SSL_CERT_DIR")
            .output()
            .map_err(|_| "System curl is missing.")?;
        Ok::<_, String>(output)
    };
    let mut output = request("cloudflare-dns.com:443:1.1.1.1")?;
    if !domestic && matches!(output.status.code(), Some(6 | 7 | 28 | 45 | 52 | 56)) {
        if route().as_ref() != Some(&before) {
            return Err("Connection changed. Check again on the new network.".into());
        }
        output = request("cloudflare-dns.com:443:1.0.0.1")?;
    }
    if !output.status.success() || output.stdout.len() > limit + 48 {
        return Err(match output.status.code() {
            Some(6) if domestic => "Cannot resolve api.ipmyp.ir. Check your network DNS.",
            Some(6) => "Encrypted DNS unavailable on this connection. Retry after reconnecting.",
            Some(22) => "The service declined this request. Try again later.",
            Some(45) => "Network adapter changed. Refresh the connection and try again.",
            Some(35 | 60) => "Secure connection failed. Check your network and system clock.",
            _ => "The service is unreachable on this route. Check the connection and try again.",
        }
        .into());
    }
    let raw = std::str::from_utf8(&output.stdout).map_err(|_| "Invalid lookup encoding.")?;
    let (body, local) = raw.rsplit_once('\n').ok_or("Missing route information.")?;
    if local != before.source.to_string() || route().as_ref() != Some(&before) {
        return Err("Network changed during the lookup. Check again.".into());
    }
    Ok((before, body.to_owned()))
}

pub fn lookup(tunnel_only: bool) -> Result<Exit> {
    let (before, body) = get(tunnel_only, "https://ipwho.is/", 16384)?;
    let data: Response =
        serde_json::from_str(&body).map_err(|_| "Location service returned no usable result.")?;
    if !data.success
        || !(-90.0..=90.0).contains(&data.latitude)
        || !(-180.0..=180.0).contains(&data.longitude)
    {
        return Err("Location service returned invalid coordinates.".into());
    }
    let profile = verified_profile(&data.country_code, &data.timezone.id)
        .ok_or("Country and time zone do not match. No changes made.")?;
    Ok(Exit {
        ip: data.ip,
        profile,
        route: before,
        latitude: data.latitude,
        longitude: data.longitude,
        city: data
            .city
            .chars()
            .filter(|c| c.is_alphanumeric() || " -'.".contains(*c))
            .take(48)
            .collect(),
    })
}
