# Changelog

All notable changes to this project will be documented in this file.

## [1.5.0] - 2026-12-13

### Build

- Fail install when Cargo.lock is stale
- [deps] Bump dependencies
- Refresh dependencies

### CI/CD

- [release] Upload the installer and latest.json to the mfp bucket
- [release] Build binaries from the locked dependencies
- [release] Run publish jobs in the prod environment
- [release] Install git-cliff from a checksummed archive
- Pin installed tools and enable unpinned-tools
- [release] Scope push tokens to a git-only step
- Pin third-party actions to commit SHAs
- Standardize workflow input descriptions
- Bump setup-uv to v10.4.2 and runners to the latest images
- [zizmor] Rename the config to zizmor.yaml

### Documentation

- [readme] Install from pivoshenko.dev/mfp/install
- [readme] Drop the crates.io badge
- [deployment] Describe the hardened release flow
- [readme] Drop the license badge
- Standardize contributing, docs, tool links and badges
- [readme] Standardize the badge row
- [changelog] Put scopes in square brackets

### Features

- [update] Check for updates at dl.mfp.pivoshenko.dev with a platform user agent

### Miscellaneous

- Drop comments from workflows and justfiles
- Format markdown with prettier
- [verify] Correct the feature maps against observed behavior
- Remove the funding config
- [changelog] Put scopes in square brackets

## [1.4.4] - 2026-12-08

### Bug fixes

- [mfp-tui] End quietly on sigpipe when stdout closes early
- [mfp-daemon] Defer to a racing daemon instead of failing to bind

### Build

- [deps] Bump serde_json to 1.0.157
- Add workspace author and drop comments in Cargo manifests
- [just] Trim the justfile to the base recipe set
- [just] Scan git history for leaks with betterleaks
- [just] Drop cargo upgrade from the update recipe
- [deps] Bump workspace dependencies

### CI/CD

- Add betterleaks secret scan job
- [release] Align gh release create flags

### Design

- [assets] Drop the tagline from the social preview

### Documentation

- [readme] Shrink the social preview card
- Tighten prose and fix stale lines in docs
- Document the audit-leaks recipe

### Miscellaneous

- Match editorconfig blocks to the languages in the repo
- [claude] Add the verify-mfp verification skill
- [herdr] Remove the herdr plugin
- Drop the claude code gitignore entry
- Align gitignore with github/gitignore templates

### Release

- V1.4.4
- V1.4.4

## [1.4.3] - 2026-11-28

### Build

- [just] Audit the whole repository with zizmor
- [deps] Refresh lockfile
- Widen clippy lint set and optimize release profile
- [just] Add workflow audit and refresh recipes

### CI/CD

- Harden workflows and audit them with zizmor

### Documentation

- Describe zizmor audit, refresh recipe and lint config

### Release

- V1.4.3

## [1.4.2] - 2026-11-20

### CI/CD

- Build the aarch64 linux release natively on an arm runner

### Release

- V1.4.2

## [1.4.1] - 2026-11-20

### Build

- [justfile] Split recipes into package parts
- [deps] Upgrade cargo dependencies
- [justfile] Rename run to run-app
- [justfile] Build the whole cargo workspace
- Standardize just recipes
- [deps] Update dependencies
- [deps] Bump tokio and webpki crates to clear RUSTSEC advisories
- [deps] Upgrade rustls to clear RUSTSEC-2026-0346..0349

### CI/CD

- Fold audit into ci and standardize the release

### Documentation

- Describe the standardized recipes
- Move agent instructions from CLAUDE.md to AGENTS.md

### Miscellaneous

- [daemon] Apply rustfmt to the audio engine

### Release

- V1.4.1

## [1.4.0] - 2026-10-09

### Features

- [audio] Play the control tick when the daemon shuts down

### Release

- V1.4.0

## [1.3.0] - 2026-10-09

### Documentation

- [readme] Square off the screenshot's shadow and corners
- [readme] Add a screenshot of the interface
- Trim source comments to what a signature cannot say
- [readme] Open with why the player exists
- [readme] Show the herdr logo beside its heading

### Features

- [audio] Play the site's control tick on transport changes

### Release

- V1.3.0

## [1.2.1] - 2026-09-27

### Bug fixes

- [tui] Start the daemon in its own session

### Documentation

- [herdr] Describe the plugin as it is now built

### Style

- Capitalize every user-facing message

### Release

- V1.2.1

## [1.2.0] - 2026-09-27

### Bug fixes

- [tui] Detach on ctrl+c instead of shutting the daemon down

### Documentation

- Move the crate layout to the contributor guide
- [readme] Group install and the plugin under an overview heading

### Features

- [herdr] Start the daemon outside the pane
- [herdr] Install the player from the plugin when it is missing
- [herdr] Add a plugin that drives the player from Herdr

### Release

- V1.2.0

## [1.1.0] - 2026-09-27

### Documentation

- [readme] Drop cargo from the installation methods

### Features

- [tui] Add self update and a background version-check notice

### Release

- V1.1.0

## [1.0.3] - 2026-09-27

### CI/CD

- Install the arm64 sysroot for the cross build

### Release

- V1.0.3

## [1.0.2] - 2026-09-27

### CI/CD

- Install the cross target under the pinned toolchain

### Release

- V1.0.2

## [1.0.1] - 2026-09-27

### CI/CD

- Point the arm64 cross build at ports.ubuntu.com

### Documentation

- [readme] Credit musicforprogramming.net and note the unofficial status
- [readme] Recolour the badges to the brand palette
- Serve the installer from pivoshenko.dev/mfp.sh

### Release

- V1.0.1

## [1.0.0] - 2026-09-27

### Build

- Carry a version on the mfp-core path dependency
- Add the metadata crates.io publishing requires

### CI/CD

- Run cargo-deny through just audit
- Add CI, release, and install pipelines

### Design

- [assets] Drop the comments and trim the preview canvas
- [assets] Redraw the social preview as the analyser band
- [assets] Add the social preview cards

### Documentation

- Nest the paths table under configuration
- Trim the project docs
- Drop the doc references to the removed spec files
- Add contributor docs and the agent map

### Features

- [cli] Report the version with --version
- Add the musicforprogramming.net terminal player

### Miscellaneous

- Trim the config comments
- Add editorconfig, git-cliff config, and just recipes

### Testing

- [audio] Ignore the end-of-stream test without a device

### Release

- V1.0.0

