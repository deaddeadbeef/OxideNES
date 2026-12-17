use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub download_url: String,
    pub changelog: String,
}

pub struct Updater {
    pub update_available: Arc<Mutex<Option<UpdateInfo>>>,
    pub checking: Arc<Mutex<bool>>,
}

impl Updater {
    pub fn new() -> Self {
        Updater {
            update_available: Arc::new(Mutex::new(None)),
            checking: Arc::new(Mutex::new(false)),
        }
    }
}

impl Default for Updater {
    fn default() -> Self {
        Self::new()
    }
}

impl Updater {
    pub fn check_async(&self) {
        let available = self.update_available.clone();
        let checking = self.checking.clone();
        if let Ok(mut c) = checking.lock() {
            *c = true;
        }

        thread::spawn(move || {
            let result = Self::check_github();
            if let Ok(mut a) = available.lock() {
                *a = result;
            }
            if let Ok(mut c) = checking.lock() {
                *c = false;
            }
        });
    }

    fn check_github() -> Option<UpdateInfo> {
        let current_version = env!("CARGO_PKG_VERSION");
        let resp = ureq::get("https://api.github.com/repos/deaddeadbeef/OxideNES/releases/latest")
            .set("User-Agent", "oxidenes")
            .call()
            .ok()?;
        let body: String = resp.into_string().ok()?;
        Self::parse_latest_release(&body, current_version)
    }

    pub fn parse_latest_release(body: &str, current_version: &str) -> Option<UpdateInfo> {
        Self::parse_latest_release_for_platform(body, current_version, std::env::consts::OS)
    }

    pub fn parse_latest_release_for_platform(
        body: &str,
        current_version: &str,
        target_os: &str,
    ) -> Option<UpdateInfo> {
        let json: serde_json::Value = serde_json::from_str(body).ok()?;
        let tag = json.get("tag_name")?.as_str()?;
        let latest = semver::Version::parse(tag.trim_start_matches('v')).ok()?;
        let current = semver::Version::parse(current_version).ok()?;

        if latest > current {
            let urls: Vec<&str> = json
                .get("assets")
                .and_then(|assets| assets.as_array())
                .map(|assets| {
                    assets
                        .iter()
                        .filter_map(|asset| {
                            asset
                                .get("browser_download_url")
                                .and_then(|url| url.as_str())
                                .filter(|url| !url.is_empty())
                        })
                        .collect()
                })
                .unwrap_or_default();

            let download_url = select_asset_url_for_platform(&urls, target_os)
                .unwrap_or("")
                .to_string();

            Some(UpdateInfo {
                version: tag.to_string(),
                download_url,
                changelog: json
                    .get("body")
                    .and_then(|body| body.as_str())
                    .unwrap_or("")
                    .to_string(),
            })
        } else {
            None
        }
    }

    pub fn get_update(&self) -> Option<UpdateInfo> {
        self.update_available.lock().ok()?.clone()
    }
}

fn select_asset_url_for_platform<'a>(urls: &[&'a str], target_os: &str) -> Option<&'a str> {
    let find_matching = |predicate: fn(&str) -> bool| -> Option<&'a str> {
        urls.iter()
            .copied()
            .find(|url| predicate(&url.to_ascii_lowercase()))
    };

    match target_os {
        "windows" => find_matching(|u| u.ends_with(".msi"))
            .or_else(|| find_matching(|u| u.contains("windows") || u.ends_with(".exe")))
            .or_else(|| urls.first().copied()),
        "macos" => find_matching(|u| u.ends_with(".dmg"))
            .or_else(|| find_matching(|u| u.ends_with(".app.zip")))
            .or_else(|| find_matching(|u| u.contains("macos")))
            .or_else(|| urls.first().copied()),
        "linux" => find_matching(|u| u.ends_with(".appimage"))
            .or_else(|| find_matching(|u| u.ends_with(".deb")))
            .or_else(|| find_matching(|u| u.ends_with(".flatpak")))
            .or_else(|| find_matching(|u| u.contains("linux")))
            .or_else(|| urls.first().copied()),
        _ => urls.first().copied(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_latest_release_rejects_malformed_json() {
        assert!(Updater::parse_latest_release("not json", "0.3.1").is_none());
    }

    #[test]
    fn parse_latest_release_rejects_missing_or_invalid_tag() {
        assert!(Updater::parse_latest_release(r#"{"body":"notes"}"#, "0.3.1").is_none());
        assert!(Updater::parse_latest_release(r#"{"tag_name":"latest"}"#, "0.3.1").is_none());
    }

    #[test]
    fn parse_latest_release_ignores_current_or_older_version() {
        let body = r#"{"tag_name":"v0.3.1","assets":[],"body":"notes"}"#;
        assert!(Updater::parse_latest_release(body, "0.3.1").is_none());

        let body = r#"{"tag_name":"v0.3.0","assets":[],"body":"notes"}"#;
        assert!(Updater::parse_latest_release(body, "0.3.1").is_none());
    }

    #[test]
    fn parse_latest_release_handles_missing_assets_without_panic() {
        let body = r#"{"tag_name":"v0.3.2","body":"notes"}"#;
        let info = Updater::parse_latest_release(body, "0.3.1").expect("new version");

        assert_eq!(info.version, "v0.3.2");
        assert_eq!(info.download_url, "");
        assert_eq!(info.changelog, "notes");
    }

    #[test]
    fn parse_latest_release_uses_first_non_empty_asset_url() {
        let body = r#"{
            "tag_name":"v0.3.2",
            "body":"notes",
            "assets":[
                {"browser_download_url":""},
                {"browser_download_url":"https://example.invalid/oxidenes.exe"}
            ]
        }"#;
        let info = Updater::parse_latest_release(body, "0.3.1").expect("new version");

        assert_eq!(info.download_url, "https://example.invalid/oxidenes.exe");
    }

    #[test]
    fn parse_latest_release_for_platform_selects_os_appropriate_asset() {
        let body = r#"{
            "tag_name":"v0.4.0",
            "body":"multi-platform release",
            "assets":[
                {"browser_download_url":"https://github.com/deaddeadbeef/OxideNES/releases/download/v0.4.0/oxidenes-linux-x64"},
                {"browser_download_url":"https://github.com/deaddeadbeef/OxideNES/releases/download/v0.4.0/oxidenes-windows-x64.exe"},
                {"browser_download_url":"https://github.com/deaddeadbeef/OxideNES/releases/download/v0.4.0/oxidenes-windows-x64.msi"},
                {"browser_download_url":"https://github.com/deaddeadbeef/OxideNES/releases/download/v0.4.0/OxideNES-macos-arm64.app.zip"},
                {"browser_download_url":"https://github.com/deaddeadbeef/OxideNES/releases/download/v0.4.0/OxideNES-macos-arm64.dmg"}
            ]
        }"#;

        let win = Updater::parse_latest_release_for_platform(body, "0.3.52", "windows")
            .expect("windows update");
        assert!(win.download_url.ends_with(".msi"));

        let mac = Updater::parse_latest_release_for_platform(body, "0.3.52", "macos")
            .expect("macos update");
        assert!(mac.download_url.ends_with(".dmg"));

        let lin = Updater::parse_latest_release_for_platform(body, "0.3.52", "linux")
            .expect("linux update");
        assert!(lin.download_url.ends_with("oxidenes-linux-x64"));
    }

    #[test]
    fn parse_latest_release_for_linux_prefers_appimage_over_bare_binary() {
        let body = r#"{
            "tag_name":"v0.4.0",
            "body":"multi-package linux release",
            "assets":[
                {"browser_download_url":"https://github.com/deaddeadbeef/OxideNES/releases/download/v0.4.0/oxidenes-linux-x64"},
                {"browser_download_url":"https://github.com/deaddeadbeef/OxideNES/releases/download/v0.4.0/oxidenes_0.4.0_amd64.deb"},
                {"browser_download_url":"https://github.com/deaddeadbeef/OxideNES/releases/download/v0.4.0/OxideNES-linux-x86_64.AppImage"}
            ]
        }"#;

        let lin = Updater::parse_latest_release_for_platform(body, "0.3.52", "linux")
            .expect("linux update");
        assert!(lin.download_url.ends_with("OxideNES-linux-x86_64.AppImage"));
    }
}
