//! Pinned upstream release. Every download of the runtime resolves through these constants.
use crate::{
    error::{message, Result},
    manifest::Model,
};

pub(crate) const VERSION: &str = "0.3.2";
pub(crate) const MODEL_REVISION: &str = "24af681c6be59f85cca8213a898de2e0b854ea04";
/// Folder below the models directory. A new revision gets its own folder.
pub(crate) const MODEL_FOLDER: &str = "ace-music-flash/24af681c6be5";

/// One official archive and the single program the app takes out of it.
pub(super) struct Archive {
    pub url: &'static str,
    pub file: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    pub program: &'static str,
}

impl Archive {
    pub fn download(&self) -> Model {
        Model {
            file: self.file.into(),
            estimated_bytes: self.bytes,
            sha256: self.sha256.into(),
            kind: "flash-runtime".into(),
        }
    }
}

pub(super) struct Release {
    pub service: Archive,
    /// Minimum version the upstream setup accepts; without it upstream would run an installer script.
    pub uv: Archive,
    /// Sum of the wheels `uv.lock` names for this platform, where the lock file states every size.
    pub environment_bytes: Option<u64>,
}

const MACOS: Release = Release {
    service: Archive {
        url: "https://github.com/ACE-Music/ACE-Music-V1-Flash/releases/download/v0.3.2/acemusic-darwin-arm64.tar.gz",
        file: "acemusic-darwin-arm64.tar.gz",
        bytes: 4_873_688,
        sha256: "7a6e8156911ef95fe5fb66a4d0d2a1c4b1b073caad935a5873495be19fd15595",
        program: "acemusic",
    },
    uv: Archive {
        url: "https://github.com/astral-sh/uv/releases/download/0.13.12/uv-aarch64-apple-darwin.tar.gz",
        file: "uv-aarch64-apple-darwin.tar.gz",
        bytes: 14_648_604,
        sha256: "d905e1a64548255c3ed1235fc933e5f7d0d5b7351d2b458c715d47577fe1412c",
        program: "uv",
    },
    environment_bytes: Some(200_515_164),
};

const LINUX: Release = Release {
    service: Archive {
        url: "https://github.com/ACE-Music/ACE-Music-V1-Flash/releases/download/v0.3.2/acemusic-linux-x86_64.tar.gz",
        file: "acemusic-linux-x86_64.tar.gz",
        bytes: 5_186_735,
        sha256: "7d6b237f8deed6f32804f02652492567bae4bafd5c1d1ea9d03cf8726e9080ce",
        program: "acemusic",
    },
    uv: Archive {
        url: "https://github.com/astral-sh/uv/releases/download/0.13.12/uv-x86_64-unknown-linux-gnu.tar.gz",
        file: "uv-x86_64-unknown-linux-gnu.tar.gz",
        bytes: 17_324_785,
        sha256: "0bc2e0afabc7791518b20545e54bc5dec8c401b4063ce4b5060133a73210f8ee",
        program: "uv",
    },
    environment_bytes: Some(3_904_152_734),
};

#[allow(
    dead_code,
    reason = "Windows is withheld until the Defender finding is settled (#502); its pins stay for the return"
)]
const WINDOWS: Release = Release {
    service: Archive {
        url: "https://github.com/ACE-Music/ACE-Music-V1-Flash/releases/download/v0.3.2/acemusic-windows-amd64.zip",
        file: "acemusic-windows-amd64.zip",
        bytes: 4_722_327,
        sha256: "c476960e47935408309f48ba114c11283d430b8120856990b6b7d4a9c5c31154",
        program: "acemusic.exe",
    },
    uv: Archive {
        url: "https://github.com/astral-sh/uv/releases/download/0.13.12/uv-x86_64-pc-windows-msvc.zip",
        file: "uv-x86_64-pc-windows-msvc.zip",
        bytes: 15_723_714,
        sha256: "12c4aa5774d2924cbc8b9b7a6b351951f9dfc5d7f11995742ed558434114bd1d",
        program: "uv.exe",
    },
    // The lock file states no size for the CUDA builds of PyTorch and vLLM on Windows.
    environment_bytes: None,
};

/// The release for an operating system and architecture. Windows is withheld while Windows Security
/// flags the publisher's service (#502); the catalog offers no Flash profile there either.
fn for_platform(os: &str, arch: &str) -> Result<&'static Release> {
    match (os, arch) {
        ("macos", "aarch64") => Ok(&MACOS),
        ("linux", "x86_64") => Ok(&LINUX),
        ("windows", "x86_64") => Err(message("flash_windows_on_hold")),
        _ => Err(message("flash_platform_unsupported")),
    }
}

pub(super) fn current() -> Result<&'static Release> {
    for_platform(std::env::consts::OS, std::env::consts::ARCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_download_is_pinned_to_an_official_release() {
        for release in [&MACOS, &LINUX, &WINDOWS] {
            assert!(release.service.url.starts_with(&format!(
                "https://github.com/ACE-Music/ACE-Music-V1-Flash/releases/download/v{VERSION}/"
            )));
            assert!(release
                .uv
                .url
                .starts_with("https://github.com/astral-sh/uv/releases/download/0.13.12/"));
            for archive in [&release.service, &release.uv] {
                assert!(archive.url.ends_with(archive.file));
                assert_eq!(archive.sha256.len(), 64);
            }
        }
    }

    #[test]
    fn windows_is_withheld_while_macos_and_linux_keep_their_release() {
        for (os, arch, release) in [("macos", "aarch64", &MACOS), ("linux", "x86_64", &LINUX)] {
            assert_eq!(
                for_platform(os, arch).unwrap().service.url,
                release.service.url
            );
        }
        let reason = |os, arch| for_platform(os, arch).err().map(|error| error.to_string());
        assert_eq!(
            reason("windows", "x86_64").as_deref(),
            Some("flash_windows_on_hold")
        );
        for (os, arch) in [("macos", "x86_64"), ("linux", "aarch64")] {
            assert_eq!(
                reason(os, arch).as_deref(),
                Some("flash_platform_unsupported")
            );
        }
    }

    #[test]
    fn the_catalog_offers_the_service_exactly_where_a_release_is_offered() {
        let catalog = crate::catalog::catalog();
        let mut targets: Vec<_> = catalog
            .profiles
            .iter()
            .filter(|profile| profile.capabilities.flash_service)
            .flat_map(|profile| &profile.platforms)
            .map(|target| (target.os.as_str(), target.arch.as_str()))
            .collect();
        targets.sort_unstable();
        targets.dedup();
        assert_eq!(targets, [("linux", "x86_64"), ("macos", "aarch64")]);
        for (os, arch) in targets {
            assert!(for_platform(os, arch).is_ok(), "{os}/{arch}");
        }
    }

    #[test]
    fn catalog_takes_every_weight_from_the_pinned_official_repository() {
        let catalog = crate::catalog::catalog();
        let assets: Vec<_> = catalog
            .models
            .iter()
            .filter(|model| model.provider == super::super::PROVIDER)
            .collect();
        assert!(!assets.is_empty());
        for asset in assets {
            let source = asset.source.as_ref().unwrap();
            assert_eq!(source.repository, "ACE-Music/ACE-Music-V1-Flash");
            assert_eq!(source.revision, MODEL_REVISION);
            assert_eq!(asset.file, format!("{MODEL_FOLDER}/{}", source.path));
        }
    }
}
