// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether there is a newer HYPED LAUNCHER: one small file of its own releases on GitHub. It is only read and said. The
//! new program is downloaded by the player from the release's page, never put in place by this one: that file has no
//! signature, and what is not signed is not started by itself. (The engines' list is another matter: `update.rs`.)

use crate::update::Release;
use serde::Deserialize;
use std::time::Duration;

pub const PROJECT_PAGE: &str = "https://github.com/Hypz36/HYPED-LAUNCHER";
pub const RELEASES_PAGE: &str = "https://github.com/Hypz36/HYPED-LAUNCHER/releases/latest";
const NEWEST: &str = "https://github.com/Hypz36/HYPED-LAUNCHER/releases/latest/download/hyped.json";
const DOWNLOADS: &str = "https://github.com/Hypz36/HYPED-LAUNCHER/releases/download/";
const NAME: &str = "hyped.json";
const MOST: usize = 16 << 10;

#[derive(Deserialize)]
struct Newest {
    version: String,
}

/// GitHub sends `latest` to the release's own address, and that one to where it keeps its files. Nowhere else.
fn redirect_allowed(from: &str, next: &reqwest::Url) -> bool {
    if next.scheme() != "https" || next.port().is_some() || !next.username().is_empty() || next.password().is_some() || next.fragment().is_some() {
        return false;
    }
    if from == NEWEST {
        if let Some((tag, file)) = next.as_str().strip_prefix(DOWNLOADS).and_then(|rest| rest.split_once('/')) {
            return !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b)) && file == NAME;
        }
    }
    from.starts_with(DOWNLOADS)
        && matches!(next.host_str(), Some("release-assets.githubusercontent.com" | "objects.githubusercontent.com"))
        && next.path().starts_with("/github-production-release-asset")
}

/// `1.2.3`, as the releases are numbered: anything else is no version.
fn read(bytes: &[u8]) -> Result<Release, String> {
    let newest: Newest = serde_json::from_slice(bytes).map_err(|_| "manifest_wrong")?;
    let parts: Vec<&str> = newest.version.split('.').collect();
    if parts.len() != 3 || !parts.iter().all(|p| (1..=5).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit())) {
        return Err("manifest_wrong".into());
    }
    Ok(Release { tag: format!("v{}", newest.version), version: newest.version, url: RELEASES_PAGE.into(), ..Release::default() })
}

/// The newest release. Nothing about the player or the PC is sent.
pub async fn fetch() -> Result<Release, String> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("HYPED-Launcher/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .referer(false)
        .redirect(reqwest::redirect::Policy::custom(|hop| {
            let allowed = hop.previous().len() <= 2 && hop.previous().last().is_some_and(|from| redirect_allowed(from.as_str(), hop.url()));
            if allowed { hop.follow() } else { hop.stop() }
        }))
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let mut answer = client.get(NEWEST).send().await.map_err(|_| "offline")?;
    if !answer.status().is_success() {
        return Err(format!("server:{}", answer.status().as_u16()));
    }
    let mut bytes = Vec::new();
    while let Some(part) = answer.chunk().await.map_err(|_| "offline")? {
        bytes.extend_from_slice(&part);
        if bytes.len() > MOST {
            return Err("manifest_wrong".into());
        }
    }
    read(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_version_is_taken_and_the_page_is_always_ours() {
        let r = read(br#"{"version":"1.2.10","url":"https://example.com/x.exe"}"#).unwrap();
        assert_eq!((r.version.as_str(), r.tag.as_str(), r.url.as_str(), r.size), ("1.2.10", "v1.2.10", RELEASES_PAGE, 0));
        for bad in [r#"{"version":"1.2"}"#, r#"{"version":"1.2.x"}"#, r#"{"version":"1..2"}"#, r#"{"version":"1.2.3/../x"}"#, r#"{"version":"123456.1.1"}"#, r#"{}"#, "", "[]"] {
            assert!(read(bad.as_bytes()).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_file_is_followed_only_where_github_keeps_it() {
        let to = |s: &str| reqwest::Url::parse(s).unwrap();
        let release = format!("{DOWNLOADS}v1.0.1/hyped.json");
        let kept = "https://release-assets.githubusercontent.com/github-production-release-asset/1/x?sig=test";
        assert!(redirect_allowed(NEWEST, &to(&release)));
        assert!(redirect_allowed(&release, &to(kept)));
        for bad in ["https://example.com/hyped.json", "http://github.com/Hypz36/HYPED-LAUNCHER/releases/download/v1/hyped.json", "https://github.com/other/other/releases/download/v1/hyped.json", &format!("{DOWNLOADS}v1/other.json"), kept] {
            assert!(!redirect_allowed(NEWEST, &to(bad)), "{bad}");
        }
        for bad in ["https://release-assets.githubusercontent.com.example.org/github-production-release-asset/1", "https://release-assets.githubusercontent.com:444/github-production-release-asset/1", "https://objects.githubusercontent.com/other"] {
            assert!(!redirect_allowed(&release, &to(bad)), "{bad}");
        }
    }

    #[test]
    fn a_newer_version_is_told_by_its_number() {
        let key = crate::engine::version_key;
        assert!(key("1.10.0") > key("1.9.9") && key("1.0.1") > key("1.0.0"));
    }
}
