<p align="center">
  <a href="https://github.com/pivoshenko/musicforprogramming">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/pivoshenko/musicforprogramming/main/assets/preview_social_dark.svg" />
      <img alt="musicforprogramming - a terminal player for musicforprogramming.net, written in Rust" src="https://raw.githubusercontent.com/pivoshenko/musicforprogramming/main/assets/preview_social_light.svg" width="640" />
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/pivoshenko/musicforprogramming/actions/workflows/ci.yaml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/pivoshenko/musicforprogramming/ci.yaml?style=flat-square&logo=github&logoColor=white&label=CI&color=0a6847"></a>
  <a href="https://github.com/pivoshenko/musicforprogramming/releases"><img alt="Release" src="https://img.shields.io/github/v/release/pivoshenko/musicforprogramming?style=flat-square&logo=github&logoColor=white&color=4856cd&label=Release"></a>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-Stable-f74c00?style=flat-square&logo=rust&logoColor=white">
  <a href="https://stand-with-ukraine.pp.ua"><img alt="Stand with Ukraine" src="https://img.shields.io/badge/Stand_With-Ukraine-ffd700?style=flat-square&labelColor=0057b7"></a>
</p>

## Overview

I listen to [musicforprogramming.net](https://musicforprogramming.net) while I work, and the mix always lived in a browser tab - one to lose among thirty others, or close along with the window. So this is the player I wanted instead: a daemon that owns the audio and outlives every client, a key for everything and a subcommand behind every key, and a cached catalog.

All credit for the music and the curation goes to the people behind the site. This is an unofficial, independent client, not affiliated with or endorsed by musicforprogramming.net.

<p align="center">
  <img alt="The mfp interface: the episode list, the player with its spectrum analyser, and the track listing for what is playing" src="https://raw.githubusercontent.com/pivoshenko/musicforprogramming/main/assets/preview_interface.png" width="800" />
</p>

## Install

### Standalone Installer

```sh
curl -fsSL https://pivoshenko.dev/mfp/install | sh
```

### Homebrew

```sh
brew install pivoshenko/tap/musicforprogramming
```

### From Source

Requires a Rust toolchain matching `rust-toolchain.toml` (stable, 1.96+), and `libasound2-dev` on Linux.

```sh
cargo install --path crates/mfp-daemon
cargo install --path crates/mfp-tui
```

Both binaries must be on `PATH`: `mfp` autostarts `mfp-daemon` when nothing is listening on the socket, looking for it beside itself and then on `PATH`. `$MFP_DAEMON` overrides that.

## Usage

Run `mfp` with no arguments for the TUI. With a subcommand it prints one line and exits, so it composes with anything:

```sh
mfp play
mfp toggle
mfp next / mfp prev
mfp seek +30
mfp download <slug>
mfp list --json
mfp status --json
mfp shutdown
```

Exit codes: `0` ok, `1` the daemon rejected the command, `2` usage error, `3` the daemon was unreachable.

### Update

```sh
mfp self update          # replace both binaries with the latest release
mfp self update --check  # report whether one exists, install nothing
mfp self update --json   # the same as a document
```

`self update` downloads the release archive for this target, verifies it against the release's
`checksums.txt`, and replaces `mfp` and `mfp-daemon` as a pair. It refuses when [Homebrew](https://brew.sh) or cargo
installed this copy, naming the command that belongs to that install instead. It leaves the running
daemon alone, because the daemon outlives every client on purpose, so `mfp shutdown` is what restarts
it on the new version.

Once a day, in the background, `mfp` fetches `https://dl.mfp.pivoshenko.dev/latest.json` to learn
the latest release and records the answer under `~/.cache/mfp`. A later run mentions it: on stderr
after a subcommand, and in the header of the interface. The request carries no identifier and no
cookie, only a User-Agent such as `mfp/1.5.0 (macos; aarch64; brew)`: the version, the OS, the CPU
architecture, how this copy was installed (`brew`, `cargo` or `installer`), and `ci` when `CI` is set.
Cloudflare's request analytics on that host, which include the client IP, are how active machines and
updates are counted; nothing else is collected. `self update` sends the same User-Agent to GitHub.
`MFP_NO_UPDATE_CHECK=1` turns the check and the notice off.

### Keys

| Key                 | Action                          |
| ------------------- | ------------------------------- |
| `space`             | Play / pause                    |
| `u`                 | Stop                            |
| `n` / `p`           | Next / previous episode         |
| `h` / `l`           | Seek back / forward             |
| `H` / `L`           | Seek back / forward, longer     |
| `j` / `k`           | Move the selection              |
| `g` / `G`           | Jump to the top / bottom        |
| `ctrl+d` / `ctrl+u` | Half-page down / up             |
| `r`                 | Play a random episode           |
| `f`                 | Favourite the selection         |
| `d` / `x`           | Download / delete the selection |
| `/`                 | Search                          |
| `?`                 | Help                            |
| `q`                 | Quit the player, stopping it    |
| `ctrl+c`            | Leave it, keep playing          |

## Configuration

`config.toml` is optional - every setting has a default, and a missing file is not an error. A file that exists but does not parse is.

```toml
# Seconds the daemon may idle with nothing playing, nothing downloading, and no client
# attached before it exits. Omitted, it idles indefinitely
idle_timeout_secs = 900

# Downloads that may transfer at once; the rest queue
max_concurrent_downloads = 2
```

### Paths

| What                               | Where                                                                   | Override          |
| ---------------------------------- | ----------------------------------------------------------------------- | ----------------- |
| `config.toml`                      | `~/.config/mfp`                                                         | `$MFP_CONFIG_DIR` |
| Catalog cache, audio, update check | `~/.cache/mfp`                                                          | `$MFP_CACHE_DIR`  |
| `state.json` and `daemon.log`      | `~/.local/state/mfp`                                                    | `$MFP_STATE_DIR`  |
| Daemon socket                      | `$XDG_RUNTIME_DIR/mfp/daemon.sock`, else `$TMPDIR/mfp-$UID/daemon.sock` | `$MFP_SOCKET`     |
