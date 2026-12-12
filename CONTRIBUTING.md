# Contributing

- [Contributing](#contributing)
  - [Reporting Bugs](#reporting-bugs)
    - [How to Submit a Bug Report](#how-to-submit-a-bug-report)
  - [Suggesting Enhancements](#suggesting-enhancements)
    - [How to Submit an Enhancement](#how-to-submit-an-enhancement)
  - [Code Contributions](#code-contributions)
    - [Local Development](#local-development)
    - [Branches](#branches)
    - [Commits](#commits)
    - [Pull Requests](#pull-requests)

Thank you for taking the time to contribute.

These guidelines are intended to make contributions consistent and easy to review across repositories. They are guidance, not hard instructions, and maintainers may adapt them when needed.

## Reporting Bugs

Before creating a bug report, search existing issues to avoid duplicates.

When opening a bug report, include enough context for someone else to reproduce the issue and understand the impact.

> [!NOTE]
> If you find a closed issue that looks similar, open a new issue and link the previous one.

### How to Submit a Bug Report

Open a bug report and provide the following:

- A clear, descriptive title
- Reproduction steps (minimal and reliable if possible)
- Current behavior and expected behavior
- Relevant environment details (for example OS, runtime, browser, framework versions)
- Logs, stack traces, screenshots, or recordings when useful

If the issue is intermittent, describe how often it happens and known triggers. If the issue appeared after a change, mention the last known working version or commit if available.

## Suggesting Enhancements

Before submitting an enhancement, check whether a similar request already exists.

Enhancement requests can include new features, changes to existing behavior, usability improvements, or performance improvements.

### How to Submit an Enhancement

Open a feature request and provide the following:

- A clear problem statement
- The proposed solution
- Alternatives considered or current workarounds
- Expected impact (who benefits and how)

Concrete examples, API sketches, UI mockups, or references are helpful when relevant.

## Code Contributions

### Local Development

This project needs a Rust toolchain (`cargo`) matching `rust-toolchain.toml`, and `libasound2-dev` on Linux - [`rodio`](https://github.com/RustAudio/rodio) links against [ALSA](https://www.alsa-project.org). macOS needs nothing beyond the toolchain to build and test. `just audit` also needs [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) for `audit-package`, [`betterleaks`](https://github.com/betterleaks/betterleaks) (`brew install betterleaks`) for `audit-leaks`, and [`zizmor`](https://github.com/zizmorcore/zizmor) (`brew install zizmor`) for `audit-workflows`.

This project uses [`just`](https://github.com/casey/just) as its task runner. Run `just --list` for the full set; these are the ones you need day to day:

| Command                | What it does                                                                                                                                                     |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `just install`         | Fetches the crate dependencies into the cargo cache                                                                                                              |
| `just install-package` | `install` runs this part on its own, the only part today                                                                                                         |
| `just format`          | Applies [Clippy](https://github.com/rust-lang/rust-clippy) autofixes, then reformats the Rust sources in place                                                   |
| `just format-package`  | `format` runs this part on its own, the only part today                                                                                                          |
| `just lint`            | Checks formatting, then runs Clippy on all targets, denying warnings                                                                                             |
| `just lint-package`    | `lint` runs this part on its own, the only part today                                                                                                            |
| `just audit`           | Checks licences, advisories, and banned crates with cargo-deny, scans the git history for leaked secrets with betterleaks, then audits the workflows with zizmor |
| `just audit-package`   | `audit` runs this part on its own: the cargo-deny checks                                                                                                         |
| `just audit-leaks`     | `audit` runs this part on its own: betterleaks over the git history                                                                                              |
| `just audit-workflows` | `audit` runs this part on its own: `zizmor` over `.github/workflows`                                                                                             |
| `just test`            | Runs the workspace tests                                                                                                                                         |
| `just test-package`    | `test` runs this part on its own, the only part today                                                                                                            |
| `just check`           | Runs `lint`, `audit`, and `test`                                                                                                                                 |
| `just refresh`         | Runs `install`, `update`, `format`, then `check`                                                                                                                 |
| `just update`          | Refreshes `Cargo.lock` within the `Cargo.toml` requirements                                                                                                      |
| `just update-package`  | `update` runs this part on its own, the only part today                                                                                                          |

The default run is hermetic - nothing issues a network request and nothing opens an audio device - so a failure is a real failure rather than a sandbox artifact. Tests that need a daemon bring up their own against a scratch instance, which is why every path in `mfp-core/src/paths.rs` carries an `$MFP_*` override. To run part of it:

```bash
cargo test -p mfp-core                  # one crate
cargo test seek                         # by test-name substring
cargo test -- --nocapture               # keep stdout
cargo test -p mfp-daemon -- --ignored   # the tests skipped by default
```

The tests that do touch the real world are `#[ignore]`d with the reason in the attribute, and are run explicitly:

```sh
cargo test -p mfp-daemon --test end_to_end -- --ignored --nocapture
```

That one streams a real episode and is audible; the player has no volume of its own, so turn the system volume down first.

1. Fork the repository and clone your fork locally
2. Create a branch using the naming pattern described below
3. Run `just install`, make your changes, then run `just check` before opening a pull request

> [!IMPORTANT]
> Behavioral code changes should include or update tests.

What CI runs, how a release ships, and the audit exceptions are in [`docs/deployment/ci_cd.md`](docs/deployment/ci_cd.md).

### Branches

Branch names follow the pattern `<type>/<short-description>` using the same type prefixes as commits. The description should be lowercase kebab-case, brief, and specific enough to identify the change at a glance.

Examples:

```
feat/random-episode-key
fix/backward-seek-decoder-wedge
docs/document-socket-overrides
refactor/split-spectrum-smoothing
```

A branch covering multiple unrelated changes should be split. One concern per branch makes review and bisect much easier.

### Commits

Use clear, focused commits with descriptive messages.

This project follows [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).

**Format**

```
<type>(<scope>): <subject>

[optional body]
```

- **type** - one of the prefixes from the table below
- **scope** - the module, command, or area being changed (e.g. `tui`, `audio`, `daemon`, `cli`, `herdr`, `readme`); omit when the change is truly cross-cutting
- **subject** - imperative mood, lowercase, no trailing period, 72 characters or fewer
- **body** - optional; use it to explain _why_, not _what_; wrap at 72 characters

**Type prefixes**

| Prefix     | When to use                                                                                             |
| ---------- | ------------------------------------------------------------------------------------------------------- |
| `feat`     | A new feature or user-facing capability                                                                 |
| `fix`      | A bug fix that corrects incorrect behavior                                                              |
| `docs`     | Changes to documentation only (README, comments, guides)                                                |
| `refactor` | Code restructuring that does not change external behavior (renaming, extracting functions, simplifying) |
| `test`     | Adding, updating, or fixing tests without changing production code                                      |
| `chore`    | Maintenance tasks that don't affect source code or tests (dependency bumps, config tweaks, .gitignore)  |
| `ci`       | Changes to CI/CD configuration and scripts (GitHub Actions, workflows, pipelines)                       |
| `build`    | Changes to the build system or external dependencies (manifests, build scripts, justfile)               |
| `perf`     | A code change that improves performance without altering functionality                                  |
| `style`    | Formatting-only changes (whitespace, semicolons, linting) with no logic changes                         |
| `design`   | Changes to visual or UI design assets and layout                                                        |
| `revert`   | Reverts a previous commit (reference the reverted commit hash in the body)                              |
| `release`  | The version and changelog commit the Release workflow creates; never written by hand                    |

**Examples**

```
feat(tui): add a random-episode key to the catalog pane
fix(audio): rebuild the decoder chain instead of seeking in place
refactor(daemon): fold enrichment failures into a partial catalog
docs(readme): document the $MFP_* overrides needed to isolate an instance
```

### Pull Requests

- Fill out the pull request template completely
- Keep the pull request focused and scoped to one change set
- Ensure tests and checks pass before requesting review
- CI must be green before a pull request is merged
- Update documentation when behavior or interfaces change
- Respond to review feedback and keep the branch up to date with the target branch

Maintainers may ask for changes, additional tests, or scope adjustments before merging.
