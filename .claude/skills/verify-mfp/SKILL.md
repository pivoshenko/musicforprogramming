---
name: verify-mfp
description: Launch and drive the real mfp terminal player (musicforprogramming.net client) to prove a behaviour end to end - an isolated mfp-daemon, the mfp CLI with recorded exit codes, and the ratatui interface driven in a PTY with screen snapshots. Use when a change to mfp-core, mfp-daemon or mfp-tui needs proof in the running app rather than in cargo test, or when asked to run, check, screenshot or verify mfp.
---

# Verify mfp

mfp is a Rust workspace: `mfp-daemon` owns playback, downloads and state and outlives every client, while `mfp` is both the interface (no arguments) and a one-line CLI (any subcommand). This skill drives both against a private daemon so a run never touches the user's real player, and leaves proof on disk.

Everything goes through one helper, `.claude/skills/verify-mfp/mfp-verify` (Python, run by `uv`, pulls `pyte` on first use). Invoke it from the repo root. Pick a short run id per verification, such as `fav1`.

```bash
V=.claude/skills/verify-mfp/mfp-verify
$V up fav1                     # build, start an isolated daemon, wait for the catalog
$V doctor fav1                 # read-only health check
$V cli fav1 status-0 -- status --json
$V tui fav1 favourite 'wait=// Episodes' snap=before keys=f 'rx=^.>\s+\d+ .+\*\s+\d+:\d+' snap=after
$V down fav1                   # shut down, remove scratch state, keep evidence
```

## Isolation

- A run's daemon gets all four `$MFP_CONFIG_DIR`, `$MFP_CACHE_DIR`, `$MFP_STATE_DIR` and `$MFP_SOCKET` overrides, plus `MFP_DAEMON` pinned to `target/debug/mfp-daemon` and `MFP_NO_UPDATE_CHECK=1`. Scoping the socket alone would share `state.json` and the cache with the user's player
- Scratch state is `target/verify-mfp/<run>/instance/`, the socket is `/tmp/mfp-verify-<run>/daemon.sock`. The socket cannot live under the repo: that path overruns macOS's 104-byte socket path limit
- Two runs with different ids run side by side. Never point the helper, or a bare `mfp`, at the user's default socket: their player may be playing
- `$V env <run>` prints the export lines if you need a raw shell against the instance. Without them, a bare `mfp` talks to (or autostarts) the user's real daemon

## Launch

`$V up <run>` runs `cargo build --workspace` (skip with `--no-build`), creates the instance dirs, starts `mfp-daemon` itself and records its PID in `instance/daemon.pid`. It prints `READY run=<run> pid=<pid> episodes=<n>` once usable.

- On Linux the build needs `pkg-config` and `libasound2-dev` (rodio links ALSA). Without them `cargo build` fails in `alsa-sys` and `up` cannot start; install them or point `up --no-build` at an existing `target/debug` build
- Ready means the catalog is loaded, not that the socket exists. The daemon binds the socket first, then loads the catalog, so `up` polls `mfp list --json` until it returns episodes (up to 60s)
- From an empty cache dir the first start fetches the feed and the site's client bundle from musicforprogramming.net. No network on a cold run means `up` fails with `catalog still empty after 60s`. A stale cache is served when a refresh fails, but a fresh run has none
- `up` refuses when the run's socket already accepts connections. Run `$V down <run>` or pick another id
- No client runs until the daemon has bound its socket: a client that finds nothing listening autostarts a second daemon. Whichever daemon finds the socket already live exits `0` without logging anything. When that is the one `up` started, `up` either fails with `mfp-daemon exited with 0` or prints `READY` against the other daemon, leaving `daemon.pid` naming a dead process that `doctor` reports as `daemon alive` FAIL

## Doctor

`$V doctor <run>` is read-only and exits non-zero on any `FAIL` line. It checks the PID file, that the PID is alive and is `target/debug/mfp-daemon`, that `lsof` shows that PID holding the socket (skipped with no output when `lsof` is not installed, as on minimal Linux images; `down` then also cannot find an autostarted holder, so prefer `fuser <socket>` or `ss -xlp` for the holder PID there), that `status --json` exits 0, that the catalog is non-empty, that `mfp --version` matches `Cargo.toml`, and that both binaries are newer than every `crates/**/*.rs`. Run it first whenever anything looks off; a stale-binary failure means rerun `up` (which builds).

## Drive

### CLI

`$V cli <run> <name> -- <mfp args...>` runs one subcommand against the instance, prints and saves `evidence/<name>.txt` with the command, exit code, stdout and stderr, and exits with mfp's own code.

- Exit codes are a contract: `0` ok, `1` the daemon rejected the command, `2` usage error, `3` the daemon was unreachable
- `status --json` and `list --json` are the stable machine views. `status --json` carries `playback` (`stopped`, `loading`, `playing`, `paused`, `seeking`, `error`), `episode`, `position_secs`, `source` (`stream` or `local`), `downloads[]` (`slug`, `downloaded_bytes`, `total_bytes`, `state`) and `favourites[]`
- Episodes are addressed by slug, the first column of `mfp list`, such as `eighty`
- A subcommand whose stdout reader closes early (`mfp list | head`) dies of SIGPIPE, status 141 under `pipefail`, outside the 0-3 codes. Use `cli` records, which capture the full output, for exit-code proof

### Interface

`$V tui <run> <name> STEP...` opens `mfp` in a 120x36 PTY (`--size COLSxROWS` to change), renders it with `pyte`, runs the steps in order, then detaches with ctrl+c. It refuses to start when the run's daemon is down, because the interface would autostart an unowned one.

| Step            | Effect                                                                          |
| --------------- | ------------------------------------------------------------------------------- |
| `wait=TEXT`     | Wait until TEXT is on screen (default 10s, `--timeout` to change)               |
| `gone=TEXT`     | Wait until TEXT is off screen                                                   |
| `rx=REGEX`      | Wait until a line matches REGEX (multiline mode)                                |
| `keys=STR`      | Send keys. Python escapes: `\r` enter, `\x1b` esc, `\x03` ctrl+c, `\x04` ctrl+d |
| `snap=LABEL`    | Save the screen to `evidence/<name>-<label>.txt`                                |
| `sleep=SECONDS` | Keep rendering for a fixed time. Prefer a wait                                  |

A failed wait saves `evidence/<name>-FAILED.txt`, detaches and exits 1. The step transcript goes to `evidence/<name>.log`.

Stable handles on screen (ASCII, safe to wait on):

- `// Episodes` - the episode list title; it becomes `// Episodes /<query>` while a search filter is active
- `// Episodes <i>/<n>` - the selection counter in the title with no filter, such as `// Episodes 1/80`
- `// Player`, `// Keys` (the `?` overlay), and `// Tracks` - the right-hand pane, titled `// Notes` instead for an episode with no track listing
- `Nothing loaded, please select an episode` - the player pane with nothing loaded
- `Playing`, `Paused`, `Loading`, `Seeking`, `Error` - the player's state label. `Stopped` is never drawn: a stopped player has unloaded, so the pane shows `Nothing loaded, please select an episode`
- `N match` - the search prompt's match count, such as `8 match`
- The selected row starts with `>`; a favourite shows `*` before the duration and a downloaded episode shows `v`

## Evidence

Proof lives in `target/verify-mfp/<run>/evidence/` and survives `down`; `cargo clean` deletes it, so copy anything you must keep. `down` copies `final-daemon.log` and `final-state.json` there (each when it exists; the daemon writes `state.json` only once something changes) before removing the instance.

- Exercise the real user path: keys in the interface, subcommands on the CLI. Never write `state.json` or speak raw JSON to the socket to stage a result
- Capture the action and the resulting state: a `snap` before and after the key, or the `cli` record of the command itself
- Confirm a mutation from a second view: a key pressed in the interface is proven by `status --json` and by `instance/state/state.json` (favourites, positions) or `instance/cache/audio/episodes/` (downloads), and the reverse for a CLI change
- The interface never draws what it asked for, only what the daemon reports, so a changed screen is already daemon-confirmed. Still pair it with the second view
- Report a journey whose precondition is missing (no network, no audio device) as failed or skipped with the reason. Never prove it through a different entry point and call it verified

## Cleanup

`$V down <run>` sends `mfp shutdown` to the run's socket, waits until the socket stops accepting and both the recorded PID and the socket's `lsof` holder (an autostarted daemon) have exited, sends SIGTERM to either only if it is still `target/debug/mfp-daemon`, copies the final log and state into evidence, then removes `instance/` and `/tmp/mfp-verify-<run>/`. It never kills by process name and never touches the default socket. Run it after every attempt, failed ones included. Remove old evidence with `rm -rf target/verify-mfp/<run>` once it is no longer needed.

## Feature Map

`features/README.md` indexes the user-facing features with a recipe per feature. Read it before driving, and cover every entry point a feature lists.
