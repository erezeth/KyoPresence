use serde::Deserialize;
use windows::core::HSTRING;
use windows::Foundation::Uri;
use windows::Web::Http::HttpClient;
use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};

const REPO: &str = "erezeth/KyoPresence";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
}

pub struct LatestRelease {
    pub version: String,
    pub url: String,
}

/// Latest published release from the GitHub API. `None` on any failure so a
/// dropped connection never clears a known update.
pub fn fetch_latest() -> Option<LatestRelease> {
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    let result = fetch();
    unsafe {
        RoUninitialize();
    }
    result
}

fn fetch() -> Option<LatestRelease> {
    let client = HttpClient::new().ok()?;
    if let Ok(headers) = client.DefaultRequestHeaders() {
        let _ = headers.TryAppendWithoutValidation(
            &HSTRING::from("User-Agent"),
            &HSTRING::from("KyoPresence"),
        );
    }
    let uri = Uri::CreateUri(&HSTRING::from(format!(
        "https://api.github.com/repos/{REPO}/releases/latest"
    )))
    .ok()?;
    let body = client
        .GetStringAsync(&uri)
        .and_then(|op| op.get())
        .ok()?
        .to_string();
    let release: Release = serde_json::from_str(&body).ok()?;
    Some(LatestRelease {
        version: release.tag_name.trim_start_matches('v').to_string(),
        url: release.html_url,
    })
}

pub fn is_newer(current: &str, latest: &str) -> bool {
    match (parse_version(current), parse_version(latest)) {
        (Some(current), Some(latest)) => latest > current,
        _ => false,
    }
}

fn parse_version(value: &str) -> Option<(u64, u64, u64)> {
    let core = value
        .trim()
        .trim_start_matches('v')
        .split(['-', '+'])
        .next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn newer_patch_is_an_update() {
        assert!(is_newer("0.1.0", "v0.1.1"));
    }

    #[test]
    fn equal_version_is_not_an_update() {
        assert!(!is_newer("0.1.0", "0.1.0"));
    }

    #[test]
    fn older_latest_is_not_an_update() {
        assert!(!is_newer("0.2.0", "0.1.9"));
    }

    #[test]
    fn prerelease_suffix_is_ignored() {
        assert!(is_newer("0.1.0", "0.2.0-beta.1"));
    }

    #[test]
    fn unparsable_version_never_prompts() {
        assert!(!is_newer("0.1.0", "latest"));
    }
}
