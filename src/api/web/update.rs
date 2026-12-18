//! Downloading a newer BiFrost for the automatic updates, and making sure it is the
//! file the release published. Every release carries `SHA256SUMS.txt` and a minisign
//! signature of it, made by the release workflow with a key only the maintainer holds.
//! A download is handed over only when the signature matches the public key built into
//! this program and the file's SHA-256 is the one the signed list names.

use super::github::{Asset, Release};
use crate::api::ApiError;
use crate::api::client::ApiClient;
use crate::net::{Method, Transport, shared};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::time::Duration;

/// The release workflow's public key (`assets/updates/minisign.pub`).
const PUBLIC_KEY: &str = include_str!("../../../assets/updates/minisign.pub");

/// The list of checksums every release carries, and its signature.
const SUMS: &str = "SHA256SUMS.txt";
const SIGNATURE: &str = "SHA256SUMS.txt.minisig";

/// The largest download accepted. Today's are 15 to 40 MB.
const MAX_DOWNLOAD: u64 = 200 * 1024 * 1024;

/// How long a download may take, for slow connections.
const DOWNLOAD_TIME: Duration = Duration::from_secs(15 * 60);

/// The file a release has for this kind of computer, named as `release.yml` names it,
/// or `None` where BiFrost publishes no build.
pub fn archive_name(version: &str, os: &str, arch: &str) -> Option<String> {
    let target = match (os, arch) {
        ("windows", "x86_64") => "windows-x86_64.zip",
        ("macos", "aarch64") => "macos-arm64.zip",
        ("macos", "x86_64") => "macos-x86_64.zip",
        ("linux", "x86_64") => "linux-x86_64.tar.gz",
        _ => return None,
    };
    Some(format!("bifrost-v{version}-{target}"))
}

/// Plain downloads from GitHub's release storage.
pub struct Downloads<'a>(pub &'a dyn Transport);

impl ApiClient for Downloads<'_> {
    fn base_url(&self) -> &'static str {
        ""
    }

    fn transport(&self) -> &dyn Transport {
        self.0
    }

    fn max_response(&self) -> u64 {
        MAX_DOWNLOAD
    }
}

impl Downloads<'_> {
    /// Downloads `release`'s file for this kind of computer and checks it against the
    /// signed checksums. `key` is the minisign public key to trust.
    pub async fn verified(
        &self,
        release: &Release,
        os: &str,
        arch: &str,
        key: &str,
    ) -> Result<Vec<u8>, ApiError> {
        let name = archive_name(&release.version, os, arch).ok_or_else(|| {
            ApiError::Other("there is no BiFrost download for this kind of computer".into())
        })?;
        let sums = self.file(release, SUMS).await?;
        let signature = self.file(release, SIGNATURE).await?;
        let sums = verified_sums(&sums, &signature, key)?;
        let want = checksum_of(&sums, &name)
            .ok_or_else(|| ApiError::Other(format!("the release doesn't list {name}")))?;
        let archive = self.file(release, &name).await?;
        if hex_sha256(&archive) != want {
            return Err(ApiError::Other(
                "the download doesn't match the release's checksum".into(),
            ));
        }
        Ok(archive)
    }

    async fn file(&self, release: &Release, name: &str) -> Result<Vec<u8>, ApiError> {
        let asset = release
            .assets
            .iter()
            .find(|a: &&Asset| a.name == name)
            .ok_or_else(|| ApiError::Other(format!("the release has no {name}")))?;
        let req = self
            .request(Method::Get, &asset.url, &[])?
            .timeout(DOWNLOAD_TIME);
        self.fetch(req).await
    }
}

/// Downloads and checks the update for this computer.
pub async fn download(release: &Release) -> Result<Vec<u8>, ApiError> {
    Downloads(shared())
        .verified(
            release,
            std::env::consts::OS,
            std::env::consts::ARCH,
            PUBLIC_KEY,
        )
        .await
}

/// The checksum list, once its signature is known to be good.
fn verified_sums(sums: &[u8], signature: &[u8], key: &str) -> Result<String, ApiError> {
    let unsigned = || ApiError::Other("the release's signature doesn't match".into());
    let key = minisign_verify::PublicKey::decode(key.trim())
        .map_err(|_| ApiError::Other("this build has no key to check updates with".into()))?;
    let signature = std::str::from_utf8(signature)
        .ok()
        .and_then(|s| minisign_verify::Signature::decode(s).ok())
        .ok_or_else(unsigned)?;
    key.verify(sums, &signature, false)
        .map_err(|_| unsigned())?;
    String::from_utf8(sums.to_vec()).map_err(|_| unsigned())
}

/// The checksum `sha256sum` wrote for `name`, in lowercase hex.
fn checksum_of(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (sum, file) = line.split_once(char::is_whitespace)?;
        // `sha256sum` marks files read in binary mode with a `*`.
        (file.trim_start().trim_start_matches('*') == name).then(|| sum.to_ascii_lowercase())
    })
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::fake::Fake;

    /// A key made for these tests only, and what it signed.
    const TEST_KEY: &str = "untrusted comment: minisign public key A13DD1012115DAFA
RWT62hUhAdE9oZFol1EAWe2DuKibh2LFaqiXpovLXPqsXf+XwSWq5wZv
";
    const TEST_SUMS: &str = "ab2dce34b247b9f0594ab4ab05239b03ba57a45d0687aa93b798a7f05bbde284  bifrost-v0.2.0-linux-x86_64.tar.gz
80dc3ec4b78904c051e55f986109aa4626fbb3b79bad2943fb5bcb1fab4f182a  bifrost-v0.2.0-windows-x86_64.zip
";
    const TEST_SIGNATURE: &str = "untrusted comment: signature from minisign secret key
RUT62hUhAdE9oa1zbAjLNaOrpeUT2Ee0VhbEcdlW63J/jba9t0GO0FF3MRqb8cIDXqDZmhUJwWXA3kw/cN1kO/jiUkMfo3RV+gM=
trusted comment: BiFrost test
pbQb2HCGPNEtFapXA6g9TFOfoOxJTre64Fui5wtbl5Hg127PYrPvBIACKTIm9FNxxr77ZG+mZkb/WzXK9oMmCg==
";
    /// The Linux "archive" the list above names.
    const ARCHIVE: &[u8] = b"pretend archive";

    fn release() -> Release {
        let asset = |name: &str| Asset {
            name: name.into(),
            url: format!("https://github.com/nickmorell/bifrost/releases/download/v0.2.0/{name}"),
        };
        Release {
            version: "0.2.0".into(),
            url: "https://github.com/nickmorell/bifrost/releases/tag/v0.2.0".into(),
            assets: vec![
                asset("bifrost-v0.2.0-linux-x86_64.tar.gz"),
                asset(SUMS),
                asset(SIGNATURE),
            ],
        }
    }

    #[test]
    fn names_the_file_for_each_computer() {
        let name = |os, arch| archive_name("1.2.3", os, arch);
        assert_eq!(
            name("windows", "x86_64").as_deref(),
            Some("bifrost-v1.2.3-windows-x86_64.zip")
        );
        assert_eq!(
            name("macos", "aarch64").as_deref(),
            Some("bifrost-v1.2.3-macos-arm64.zip")
        );
        assert_eq!(
            name("macos", "x86_64").as_deref(),
            Some("bifrost-v1.2.3-macos-x86_64.zip")
        );
        assert_eq!(
            name("linux", "x86_64").as_deref(),
            Some("bifrost-v1.2.3-linux-x86_64.tar.gz")
        );
        assert_eq!(name("linux", "aarch64"), None);
        assert_eq!(name("freebsd", "x86_64"), None);
    }

    #[test]
    fn reads_checksum_lines() {
        assert_eq!(
            checksum_of(TEST_SUMS, "bifrost-v0.2.0-windows-x86_64.zip").as_deref(),
            Some("80dc3ec4b78904c051e55f986109aa4626fbb3b79bad2943fb5bcb1fab4f182a")
        );
        assert_eq!(checksum_of("ABC *a.zip\n", "a.zip").as_deref(), Some("abc"));
        assert_eq!(checksum_of(TEST_SUMS, "bifrost.zip"), None);
        assert_eq!(hex_sha256(ARCHIVE), &TEST_SUMS[..64]);
    }

    #[test]
    fn trusts_only_signed_lists() {
        let sums = TEST_SUMS.as_bytes();
        let sig = TEST_SIGNATURE.as_bytes();
        assert_eq!(verified_sums(sums, sig, TEST_KEY).unwrap(), TEST_SUMS);
        let changed = TEST_SUMS.replace("ab2d", "ab2e");
        assert!(verified_sums(changed.as_bytes(), sig, TEST_KEY).is_err());
        assert!(verified_sums(sums, b"not a signature", TEST_KEY).is_err());
        assert!(verified_sums(sums, sig, "not a key").is_err());
    }

    #[tokio::test]
    async fn downloads_a_verified_update() {
        let net = Fake::default()
            .reply(200, TEST_SUMS)
            .reply(200, TEST_SIGNATURE)
            .reply(200, "pretend archive");
        let got = Downloads(&net)
            .verified(&release(), "linux", "x86_64", TEST_KEY)
            .await
            .unwrap();
        assert_eq!(got, ARCHIVE);
        let seen: Vec<_> = net.seen().iter().map(|r| r.url.to_string()).collect();
        assert_eq!(
            seen,
            [
                "https://github.com/nickmorell/bifrost/releases/download/v0.2.0/SHA256SUMS.txt",
                "https://github.com/nickmorell/bifrost/releases/download/v0.2.0/SHA256SUMS.txt.minisig",
                "https://github.com/nickmorell/bifrost/releases/download/v0.2.0/bifrost-v0.2.0-linux-x86_64.tar.gz",
            ]
        );
        assert_eq!(net.seen()[2].limit, MAX_DOWNLOAD);
        assert_eq!(net.seen()[2].timeout, Some(DOWNLOAD_TIME));
    }

    #[tokio::test]
    async fn refuses_a_changed_download() {
        let net = Fake::default()
            .reply(200, TEST_SUMS)
            .reply(200, TEST_SIGNATURE)
            .reply(200, "something else");
        let err = Downloads(&net)
            .verified(&release(), "linux", "x86_64", TEST_KEY)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("checksum"), "{err}");
    }

    #[tokio::test]
    async fn refuses_an_unsigned_list_before_downloading() {
        let net = Fake::default()
            .reply(200, TEST_SUMS)
            .reply(200, "untrusted comment: x\nnope\n");
        assert!(
            Downloads(&net)
                .verified(&release(), "linux", "x86_64", TEST_KEY)
                .await
                .is_err()
        );
        assert_eq!(net.seen().len(), 2, "the archive is never fetched");
    }

    #[tokio::test]
    async fn needs_a_build_for_this_computer() {
        let net = Fake::default();
        assert!(
            Downloads(&net)
                .verified(&release(), "linux", "aarch64", TEST_KEY)
                .await
                .is_err()
        );
        assert!(net.seen().is_empty());
    }

    #[test]
    fn the_built_in_key_reads() {
        assert!(minisign_verify::PublicKey::decode(PUBLIC_KEY.trim()).is_ok());
    }
}
