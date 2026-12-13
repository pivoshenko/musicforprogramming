pub mod install;
pub mod notice;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;

const REPO: &str = "pivoshenko/musicforprogramming";

const BINARIES: [&str; 2] = ["mfp", "mfp-daemon"];

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

const LATEST_URL: &str = "https://dl.mfp.pivoshenko.dev/latest.json";

const API_TIMEOUT: Duration = Duration::from_secs(10);

const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub assets: Vec<Asset>,
}

#[derive(Debug, Deserialize)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
}

impl Release {
    pub fn version(&self) -> &str {
        self.tag_name.trim_start_matches('v')
    }

    fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|asset| asset.name == name)
    }
}

#[derive(Debug, Deserialize)]
struct Latest {
    tag_name: String,
}

#[derive(Debug, serde::Serialize)]
struct Outcome {
    current_version: String,
    latest_version: String,
    status: &'static str,
}

fn user_agent_for(version: &str, os: &str, arch: &str, channel: Option<&str>, ci: bool) -> String {
    let mut details = vec![os, arch];
    details.extend(channel);
    if ci {
        details.push("ci");
    }
    format!("mfp/{version} ({})", details.join("; "))
}

fn is_ci(value: Option<&str>) -> bool {
    value.is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn user_agent() -> String {
    let channel = std::env::current_exe()
        .ok()
        .map(|exe| classify(&exe.to_string_lossy()).channel());
    user_agent_for(
        CURRENT,
        std::env::consts::OS,
        std::env::consts::ARCH,
        channel,
        is_ci(std::env::var("CI").ok().as_deref()),
    )
}

fn client(timeout: Duration) -> Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .user_agent(user_agent())
        .timeout(timeout)
        .build()
        .context("Cannot build an HTTP client")
}

pub fn fetch_latest_release() -> Result<Release> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let response = client(API_TIMEOUT)?
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .context("Cannot reach api.github.com")?;

    if response.status() == reqwest::StatusCode::NOT_FOUND {
        bail!("{REPO} has published no releases yet");
    }

    let body = response
        .error_for_status()
        .context("GitHub refused the request for the latest release")?
        .text()
        .context("Cannot read the release response")?;
    serde_json::from_str(&body).context("Cannot parse the release response")
}

pub fn fetch_latest_version() -> Result<String> {
    let body = client(API_TIMEOUT)?
        .get(LATEST_URL)
        .header("Accept", "application/json")
        .send()
        .context("Cannot reach dl.mfp.pivoshenko.dev")?
        .error_for_status()
        .context("dl.mfp.pivoshenko.dev refused the request for the latest version")?
        .text()
        .context("Cannot read the latest version response")?;
    parse_latest(&body)
}

fn parse_latest(body: &str) -> Result<String> {
    let latest: Latest =
        serde_json::from_str(body).context("Cannot parse the latest version response")?;
    Ok(latest.tag_name.trim_start_matches('v').to_string())
}

pub fn is_newer(current: &str, latest: &str) -> bool {
    triple(latest) > triple(current)
}

fn triple(version: &str) -> (u64, u64, u64) {
    let mut parts = version
        .split('.')
        .map(|part| part.split(['-', '+']).next().unwrap_or(part))
        .map(|part| part.parse().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn current_target() -> String {
    let arch = std::env::consts::ARCH;
    match std::env::consts::OS {
        "macos" => format!("{arch}-apple-darwin"),
        "linux" => format!("{arch}-unknown-linux-gnu"),
        other => format!("{arch}-unknown-{other}"),
    }
}

fn archive_name(target: &str) -> String {
    format!("musicforprogramming-{target}.tar.gz")
}

#[derive(Debug, PartialEq, Eq)]
pub enum InstallMethod {
    Homebrew,

    Cargo,

    Installer,
}

impl InstallMethod {
    pub fn upgrade_command(&self) -> &'static str {
        match self {
            Self::Homebrew => "brew upgrade pivoshenko/tap/musicforprogramming",
            Self::Cargo => "curl -fsSL https://pivoshenko.dev/mfp/install | sh",
            Self::Installer => "mfp self update",
        }
    }

    fn channel(&self) -> &'static str {
        match self {
            Self::Homebrew => "brew",
            Self::Cargo => "cargo",
            Self::Installer => "installer",
        }
    }

    fn installer_name(&self) -> &'static str {
        match self {
            Self::Homebrew => "Homebrew",
            Self::Cargo => "cargo",
            Self::Installer => "the standalone installer",
        }
    }
}

pub fn detect_install_method() -> InstallMethod {
    let exe = std::env::current_exe().unwrap_or_default();
    classify(&exe.to_string_lossy())
}

fn classify(path: &str) -> InstallMethod {
    if path.contains("/Cellar/")
        || path.contains("/opt/homebrew/")
        || path.contains("/Homebrew/")
        || path.contains("/linuxbrew/")
    {
        InstallMethod::Homebrew
    } else if path.contains("/.cargo/bin/") || path.contains("/cargo/bin/") {
        InstallMethod::Cargo
    } else {
        InstallMethod::Installer
    }
}

fn targets() -> Result<Vec<(&'static str, PathBuf)>> {
    let mfp = std::env::current_exe().context("Cannot locate the running executable")?;
    let daemon = match std::env::var("MFP_DAEMON") {
        Ok(path) if !path.is_empty() => PathBuf::from(path),
        _ => mfp.with_file_name("mfp-daemon"),
    };

    let mut found = vec![(BINARIES[0], mfp)];
    if daemon.is_file() {
        found.push((BINARIES[1], daemon));
    }
    Ok(found)
}

pub fn run(check: bool, json: bool) -> u8 {
    match update(check, json) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error:#}");
            crate::cli::EXIT_REJECTED
        }
    }
}

fn update(check: bool, json: bool) -> Result<u8> {
    let release = fetch_latest_release()?;
    let latest = release.version().to_string();

    if !is_newer(CURRENT, &latest) {
        report(json, &latest, "up_to_date")?;
        if !json {
            println!("musicforprogramming {CURRENT} is the latest release.");
        }
        return Ok(crate::cli::EXIT_OK);
    }

    if check {
        report(json, &latest, "available")?;
        if !json {
            println!("Update available: {CURRENT} -> {latest}");
            println!("Run `{}` to install it.", upgrade_hint());
        }
        return Ok(crate::cli::EXIT_OK);
    }

    let method = detect_install_method();
    if method != InstallMethod::Installer {
        bail!(
            "This copy was installed with {}; run `{}` instead",
            method.installer_name(),
            method.upgrade_command()
        );
    }

    let target = current_target();
    let archive = archive_name(&target);
    let asset = release
        .asset(&archive)
        .ok_or_else(|| anyhow!("Release v{latest} ships no archive for {target}"))?;
    let checksums = release
        .asset("checksums.txt")
        .ok_or_else(|| anyhow!("Release v{latest} ships no checksums.txt"))?;

    let destinations = targets()?;

    if !json {
        println!("Update available: {CURRENT} -> {latest}");
    }

    let http = client(DOWNLOAD_TIMEOUT)?;
    let body = install::download(&http, &asset.browser_download_url)
        .with_context(|| format!("Cannot download {archive}"))?;
    let expected = install::download(&http, &checksums.browser_download_url)
        .context("Cannot download checksums.txt")?;
    let expected = String::from_utf8(expected).context("checksums.txt is not text")?;
    install::verify(&body, &archive, &expected)?;
    if !json {
        println!("Downloaded and verified {archive}");
    }

    install::replace(&body, &destinations)?;

    report(json, &latest, "updated")?;
    if !json {
        for (name, path) in &destinations {
            println!("Installed {name} to {}", path.display());
        }
        if destinations.len() < BINARIES.len() {
            println!(
                "mfp-daemon was not beside mfp and was left alone; update it the way it was installed."
            );
        }

        println!("Run `mfp shutdown` when convenient to restart the daemon on {latest}.");
    }

    Ok(crate::cli::EXIT_OK)
}

fn upgrade_hint() -> &'static str {
    detect_install_method().upgrade_command()
}

fn report(json: bool, latest: &str, status: &'static str) -> Result<()> {
    if !json {
        return Ok(());
    }
    let line = serde_json::to_string(&Outcome {
        current_version: CURRENT.to_string(),
        latest_version: latest.to_string(),
        status,
    })
    .context("Cannot render the outcome as JSON")?;
    println!("{line}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_patch_minor_or_major_is_newer() {
        assert!(is_newer("1.0.0", "1.0.1"));
        assert!(is_newer("1.0.0", "1.1.0"));
        assert!(is_newer("1.9.9", "2.0.0"));
    }

    #[test]
    fn the_same_or_an_earlier_version_is_not_newer() {
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("2.0.0", "1.9.9"));
    }

    #[test]
    fn a_prerelease_suffix_is_dropped_rather_than_ordered() {
        assert!(!is_newer("1.0.0", "1.0.0-rc.1"));
        assert!(is_newer("1.0.0", "1.0.1-rc.1"));
    }

    #[test]
    fn a_malformed_version_compares_as_zero_rather_than_panicking() {
        assert!(!is_newer("1.0.0", "banana"));
        assert!(is_newer("banana", "0.0.1"));
    }

    #[test]
    fn the_current_version_is_never_newer_than_itself() {
        assert!(!is_newer(CURRENT, CURRENT));
    }

    #[test]
    fn a_tag_is_compared_without_its_v() {
        let release = Release {
            tag_name: "v1.2.3".into(),
            assets: Vec::new(),
        };
        assert_eq!(release.version(), "1.2.3");
    }

    #[test]
    fn the_archive_name_matches_what_the_release_workflow_publishes() {
        assert_eq!(
            archive_name("aarch64-apple-darwin"),
            "musicforprogramming-aarch64-apple-darwin.tar.gz"
        );
    }

    #[test]
    fn the_current_target_is_one_of_the_published_triples() {
        let target = current_target();
        assert!(
            target.ends_with("-apple-darwin") || target.ends_with("-unknown-linux-gnu"),
            "{target}"
        );
    }

    #[test]
    fn a_homebrew_prefix_is_recognised() {
        for path in [
            "/opt/homebrew/bin/mfp",
            "/usr/local/Cellar/musicforprogramming/1.0.0/bin/mfp",
            "/home/linuxbrew/.linuxbrew/bin/mfp",
        ] {
            assert_eq!(classify(path), InstallMethod::Homebrew, "{path}");
        }
    }

    #[test]
    fn a_cargo_bin_directory_is_recognised() {
        assert_eq!(classify("/home/me/.cargo/bin/mfp"), InstallMethod::Cargo);
    }

    #[test]
    fn anything_else_is_treated_as_the_installers_own_copy() {
        for path in ["/usr/local/bin/mfp", "/home/me/.local/bin/mfp", ""] {
            assert_eq!(classify(path), InstallMethod::Installer, "{path}");
        }
    }

    #[test]
    fn each_install_method_names_its_own_upgrade_command() {
        assert!(
            InstallMethod::Homebrew
                .upgrade_command()
                .starts_with("brew ")
        );
        assert_eq!(
            InstallMethod::Installer.upgrade_command(),
            "mfp self update"
        );
    }

    #[test]
    fn a_cargo_built_copy_is_pointed_at_a_supported_installation() {
        let command = InstallMethod::Cargo.upgrade_command();
        assert!(!command.starts_with("cargo "), "{command}");
        assert!(
            command.contains("https://pivoshenko.dev/mfp/install"),
            "{command}"
        );
    }

    #[test]
    fn the_user_agent_follows_the_shared_contract() {
        assert_eq!(
            user_agent_for("1.5.0", "linux", "x86_64", Some("installer"), true),
            "mfp/1.5.0 (linux; x86_64; installer; ci)"
        );
        assert_eq!(
            user_agent_for("1.5.0", "macos", "aarch64", Some("brew"), false),
            "mfp/1.5.0 (macos; aarch64; brew)"
        );
    }

    #[test]
    fn an_unknown_channel_is_left_out_of_the_user_agent() {
        assert_eq!(
            user_agent_for("1.5.0", "macos", "aarch64", None, false),
            "mfp/1.5.0 (macos; aarch64)"
        );
        assert_eq!(
            user_agent_for("1.5.0", "linux", "aarch64", None, true),
            "mfp/1.5.0 (linux; aarch64; ci)"
        );
    }

    #[test]
    fn the_real_user_agent_names_this_build_and_platform() {
        let agent = user_agent();
        assert!(
            agent.starts_with(&format!(
                "mfp/{CURRENT} ({}; {}",
                std::env::consts::OS,
                std::env::consts::ARCH
            )),
            "{agent}"
        );
    }

    #[test]
    fn ci_is_any_value_but_empty_zero_or_false() {
        for value in ["true", "1", "yes", "github"] {
            assert!(is_ci(Some(value)), "{value}");
        }
        for value in [None, Some(""), Some("0"), Some("false")] {
            assert!(!is_ci(value), "{value:?}");
        }
    }

    #[test]
    fn each_install_method_reports_its_contract_channel() {
        assert_eq!(InstallMethod::Homebrew.channel(), "brew");
        assert_eq!(InstallMethod::Cargo.channel(), "cargo");
        assert_eq!(InstallMethod::Installer.channel(), "installer");
    }

    #[test]
    fn the_published_latest_document_parses_into_a_bare_version() {
        assert_eq!(parse_latest(r#"{"tag_name":"v1.5.0"}"#).unwrap(), "1.5.0");
        assert!(parse_latest(r#"{"version":"1.5.0"}"#).is_err());
        assert!(parse_latest("not json").is_err());
    }

    #[test]
    fn an_asset_is_matched_by_its_exact_name() {
        let release = Release {
            tag_name: "v1.1.0".into(),
            assets: vec![
                Asset {
                    name: "musicforprogramming-aarch64-apple-darwin.tar.gz".into(),
                    browser_download_url: "https://example.com/a".into(),
                },
                Asset {
                    name: "checksums.txt".into(),
                    browser_download_url: "https://example.com/c".into(),
                },
            ],
        };
        assert!(
            release
                .asset("musicforprogramming-aarch64-apple-darwin.tar.gz")
                .is_some()
        );
        assert!(release.asset("checksums.txt").is_some());
        assert!(
            release
                .asset("musicforprogramming-x86_64-apple-darwin.tar.gz")
                .is_none()
        );
    }

    #[test]
    fn the_release_response_parses_into_the_fields_that_are_used() {
        let release: Release = serde_json::from_str(
            r#"{"tag_name":"v1.1.0","name":"ignored","assets":[
                {"name":"checksums.txt","browser_download_url":"https://example.com/c","size":9}
            ]}"#,
        )
        .unwrap();
        assert_eq!(release.version(), "1.1.0");
        assert_eq!(release.assets.len(), 1);
    }
}
