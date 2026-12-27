#[cfg(target_os = "macos")]
pub mod macos;

use crate::{error::Result, types::UpdateStream};
use semver::Version;
use serde_json::{json, Value};
use std::cmp::Ordering;

pub(crate) const RELEASE_REPOSITORY: &str = "rabbitfiremediacreation/music-generator-desktop";
const API_ROOT: &str = "https://api.github.com/repos";
const INSTALLED_BUILD: Option<&str> = option_env!("MUSIC_GENERATOR_UPDATE_BUILD");

impl UpdateStream {
    fn preview_channel(self) -> Option<&'static str> {
        match self {
            Self::Stable => None,
            Self::Daily => Some("daily"),
            Self::Develop => Some("develop"),
        }
    }
}

pub(crate) fn bundled_stream() -> UpdateStream {
    stream_for_build(INSTALLED_BUILD)
}

fn stream_for_build(build: Option<&str>) -> UpdateStream {
    match build.and_then(build_number) {
        Some(("daily", 1..)) => UpdateStream::Daily,
        Some(("develop", 1..)) => UpdateStream::Develop,
        _ => UpdateStream::Stable,
    }
}

pub(crate) fn installed_version() -> String {
    version_label(env!("CARGO_PKG_VERSION"), installed_build())
}

fn installed_build() -> Option<&'static str> {
    INSTALLED_BUILD.filter(|tag| stream_for_build(Some(tag)) != UpdateStream::Stable)
}

pub async fn check(stream: UpdateStream) -> Result<Value> {
    let client = reqwest::Client::builder()
        .user_agent("music-generator-desktop")
        .timeout(std::time::Duration::from_secs(20))
        .build()?;
    let current = Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
    let current_label = installed_version();
    let empty = || json!({"available":false,"current":current_label});
    let Some(suffix) = asset_suffix(
        std::env::consts::OS,
        std::env::consts::ARCH,
        env!("MUSIC_GENERATOR_LINUX_BACKEND"),
    ) else {
        return Ok(empty());
    };
    let channel = stream.preview_channel();
    let endpoint = match channel {
        Some(_) => "releases",
        None => "releases/latest",
    };
    let response = client
        .get(format!("{API_ROOT}/{RELEASE_REPOSITORY}/{endpoint}"))
        .send()
        .await?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(empty());
    }
    let body: Value = response.error_for_status()?.json().await?;
    let (release, preview_tag) = match channel {
        Some(channel) => match newest_preview(&body, channel) {
            Some((release, tag)) => (release, Some(tag)),
            None => return Ok(empty()),
        },
        None => (&body, None),
    };
    let Some((version, url)) = platform_release(release, preview_tag, suffix) else {
        return Ok(empty());
    };
    let latest = version_label(&version.to_string(), preview_tag);
    let kind = update_kind(&current, installed_build(), &version, preview_tag);
    Ok(json!({
        "available": kind.is_some(), "return_to_stable": kind == Some(UpdateKind::ReturnToStable),
        "current": current_label, "latest": latest,
        "url": url, "notes": release["body"]
    }))
}

fn version_label(version: &str, build: Option<&str>) -> String {
    match build {
        Some(build) => format!("{version} ({build})"),
        None => version.to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UpdateKind {
    Update,
    ReturnToStable,
}

fn update_kind(
    current: &Version,
    installed_build: Option<&str>,
    candidate: &Version,
    candidate_build: Option<&str>,
) -> Option<UpdateKind> {
    let precedence = candidate.cmp_precedence(current);
    if precedence != Ordering::Greater
        && candidate_build.is_none()
        && stream_for_build(installed_build) != UpdateStream::Stable
    {
        return Some(UpdateKind::ReturnToStable);
    }
    let newer = match precedence {
        Ordering::Less => false,
        Ordering::Greater => true,
        Ordering::Equal => match (installed_build, candidate_build) {
            (None, None) => false,
            (Some(installed), Some(candidate)) => {
                match (build_number(installed), build_number(candidate)) {
                    (
                        Some((installed_stream, installed_run)),
                        Some((candidate_stream, candidate_run)),
                    ) => installed_stream != candidate_stream || candidate_run > installed_run,
                    _ => false,
                }
            }
            _ => true,
        },
    };
    newer.then_some(UpdateKind::Update)
}

fn build_number(tag: &str) -> Option<(&str, u64)> {
    let (stream, run) = tag.split_once('-')?;
    Some((stream, run.parse().ok()?))
}

/// Returns the published release with the highest build number of a preview channel and its tag.
/// The branch it was built from does not matter, so the channel can move to another branch.
fn newest_preview<'a>(releases: &'a Value, channel: &str) -> Option<(&'a Value, &'a str)> {
    releases
        .as_array()?
        .iter()
        .filter(|release| release["draft"].as_bool() == Some(false))
        .filter_map(|release| {
            let tag = release["tag_name"].as_str()?;
            let (stream, run) = build_number(tag)?;
            (stream == channel).then_some((run, release, tag))
        })
        .max_by_key(|(run, ..)| *run)
        .map(|(_, release, tag)| (release, tag))
}

fn platform_release<'a>(
    release: &'a Value,
    preview_tag: Option<&str>,
    suffix: &str,
) -> Option<(Version, &'a str)> {
    if release["draft"].as_bool() != Some(false)
        || release["prerelease"].as_bool() != Some(preview_tag.is_some())
    {
        return None;
    }
    let tag = release["tag_name"].as_str()?;
    if preview_tag.is_some_and(|expected| expected != tag) {
        return None;
    }
    release["assets"].as_array()?.iter().find_map(|asset| {
        let name = asset["name"].as_str()?;
        let version = name
            .strip_prefix("Music-Generator-")?
            .strip_suffix(suffix)?
            .strip_suffix('-')?;
        if preview_tag.is_none() && tag.strip_prefix('v').unwrap_or(tag) != version {
            return None;
        }
        Some((Version::parse(version).ok()?, release_asset_url(asset)?))
    })
}

fn release_asset_url(asset: &Value) -> Option<&str> {
    asset["browser_download_url"].as_str().filter(|url| {
        url.starts_with(&format!(
            "https://github.com/{RELEASE_REPOSITORY}/releases/download/"
        ))
    })
}

/// Returns the update package suffix for this platform, or `None` where no package is published.
/// Intel Macs get `None`, so a source build there is never offered the Apple Silicon package.
fn asset_suffix(os: &str, arch: &str, linux_backend: &str) -> Option<&'static str> {
    match (os, arch) {
        ("macos", "aarch64") => Some("macos-arm64.zip"),
        ("macos", _) => None,
        ("windows", _) => Some("windows-x64.zip"),
        _ if linux_backend == "cuda" => Some("linux-x64-cuda.AppImage"),
        _ => Some("linux-x64.AppImage"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_the_channel_of_the_installed_build() {
        assert_eq!(stream_for_build(Some("daily-289")), UpdateStream::Daily);
        assert_eq!(stream_for_build(Some("develop-288")), UpdateStream::Develop);
        for build in [
            None,
            Some(""),
            Some("daily-0"),
            Some("test-101"),
            Some("daily-next"),
        ] {
            assert_eq!(stream_for_build(build), UpdateStream::Stable);
        }
    }

    #[test]
    fn update_comparison_handles_same_version_builds_and_stream_switches() {
        use UpdateKind::Update;

        let current = Version::parse("0.3.0").unwrap();
        for (installed, candidate, expected) in [
            (None, None, None),
            (None, Some("daily-10"), Some(Update)),
            (Some("develop-9"), Some("develop-10"), Some(Update)),
            (Some("develop-10"), Some("develop-10"), None),
            (Some("develop-10"), Some("develop-9"), None),
            (Some("develop-10"), Some("daily-9"), Some(Update)),
        ] {
            assert_eq!(
                update_kind(&current, installed, &current, candidate),
                expected
            );
        }
        let earlier = Version::parse("0.2.0").unwrap();
        assert_eq!(update_kind(&current, None, &earlier, None), None);
        assert_eq!(
            update_kind(&current, Some("develop-10"), &earlier, Some("daily-11")),
            None
        );
        assert_eq!(
            update_kind(&earlier, Some("daily-999"), &current, Some("daily-10")),
            Some(Update)
        );
    }

    #[test]
    fn offers_same_and_older_stable_releases_as_a_return_from_preview() {
        use UpdateKind::{ReturnToStable, Update};

        let current = Version::parse("0.3.0").unwrap();
        for installed in [Some("daily-289"), Some("develop-288")] {
            for (version, expected) in [
                ("0.2.0", ReturnToStable),
                ("0.3.0", ReturnToStable),
                ("0.4.0", Update),
            ] {
                let candidate = Version::parse(version).unwrap();
                assert_eq!(
                    update_kind(&current, installed, &candidate, None),
                    Some(expected)
                );
            }
        }
    }

    #[test]
    fn platform_downloads_require_a_published_release_from_the_requested_stream() {
        let url = "https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/daily-10/Music-Generator-0.3.0-linux-x64-cuda.AppImage";
        let mut release = json!({
            "tag_name": "daily-10", "draft": false, "prerelease": true,
            "assets": [{"name": "Music-Generator-0.3.0-linux-x64-cuda.AppImage", "browser_download_url": url}],
        });
        let cuda = asset_suffix("linux", "x86_64", "cuda").unwrap();
        let vulkan = asset_suffix("linux", "x86_64", "vulkan").unwrap();
        assert_eq!(
            platform_release(&release, Some("daily-10"), cuda),
            Some((Version::parse("0.3.0").unwrap(), url))
        );
        assert!(platform_release(&release, Some("daily-10"), vulkan).is_none());
        assert!(platform_release(&release, Some("develop-10"), cuda).is_none());
        assert!(platform_release(&release, None, cuda).is_none());
        release["draft"] = json!(true);
        assert!(platform_release(&release, Some("daily-10"), cuda).is_none());
    }

    #[test]
    fn the_highest_published_build_of_a_channel_is_the_newest_preview() {
        let release = |tag: &str, draft: bool| json!({"tag_name": tag, "draft": draft});
        let releases = json!([
            release("develop-1002", true),
            release("v0.5.1", false),
            release("develop-999", false),
            release("daily-1001", false),
            release("develop-1000", false),
            release("develop-next", false),
        ]);
        let newest = |channel| newest_preview(&releases, channel).map(|(_, tag)| tag);
        assert_eq!(newest("develop"), Some("develop-1000"));
        assert_eq!(newest("daily"), Some("daily-1001"));
        assert_eq!(newest_preview(&json!([]), "develop"), None);
    }

    #[test]
    fn update_links_are_limited_to_the_desktop_release_repository() {
        for (url, accepted) in [
            ("https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/v0.3.0/Music-Generator-0.3.0-macos-arm64.zip", true),
            ("https://github.com/frankhildebrandt/music-generator/releases/download/v0.3.0/app.zip", false),
            ("https://github.com/rabbitfiremediacreation/music-generator/releases/download/v0.3.0/app.zip", false),
            ("https://github.com/rabbitfiremediacreation/music-generator-desktop-fake/releases/download/v0.3.0/app.zip", false),
            ("http://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/v0.3.0/app.zip", false),
        ] {
            let asset = serde_json::json!({ "browser_download_url": url });
            assert_eq!(super::release_asset_url(&asset).is_some(), accepted, "{url}");
        }
        assert!(super::release_asset_url(&serde_json::json!({})).is_none());
    }

    #[test]
    fn updates_select_the_correct_architecture() {
        assert_eq!(super::asset_suffix("macos", "x86_64", "vulkan"), None);
        assert_eq!(
            super::asset_suffix("macos", "aarch64", "cuda"),
            Some("macos-arm64.zip")
        );
        assert_eq!(
            super::asset_suffix("windows", "x86_64", "cuda"),
            Some("windows-x64.zip")
        );
        assert_eq!(
            super::asset_suffix("linux", "x86_64", "vulkan"),
            Some("linux-x64.AppImage")
        );
    }

    #[test]
    fn preview_updater_ignores_separate_engine_zip_assets() {
        let url = "https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/daily-10/Music-Generator-0.3.0-macos-arm64.zip";
        let release = json!({
            "tag_name": "daily-10", "draft": false, "prerelease": true,
            "assets": [
                {"name":"Music-Generator-Engine-ace-step-0.3.0-macos-arm64.zip", "browser_download_url":format!("{url}.engine")},
                {"name":"Music-Generator-0.3.0-macos-arm64.zip", "browser_download_url":url}
            ],
        });
        assert_eq!(
            platform_release(&release, Some("daily-10"), "macos-arm64.zip"),
            Some((Version::parse("0.3.0").unwrap(), url)),
        );
    }

    #[test]
    fn intel_installations_find_no_update_in_a_release_without_intel_packages() {
        let url = "https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/v0.5.0/Music-Generator-0.5.0-macos-arm64.zip";
        let release = json!({
            "tag_name": "v0.5.0", "draft": false, "prerelease": false,
            "assets": [{"name": "Music-Generator-0.5.0-macos-arm64.zip", "browser_download_url": url}],
        });
        // 0.4.1 on Intel searches for this suffix.
        assert!(platform_release(&release, None, "macos-x64.zip").is_none());
    }

    #[test]
    fn linux_updates_keep_the_installed_backend_when_both_assets_exist() {
        let names = [
            "Music-Generator-0.3.0-linux-x64.AppImage",
            "Music-Generator-0.3.0-linux-x64-cuda.AppImage",
        ];
        for backend in ["vulkan", "cuda"] {
            let suffix = super::asset_suffix("linux", "x86_64", backend).unwrap();
            let matching: Vec<_> = names.iter().filter(|name| name.ends_with(suffix)).collect();
            assert_eq!(matching.len(), 1);
            assert_eq!(matching[0].contains("-cuda.AppImage"), backend == "cuda");
        }
    }
}
