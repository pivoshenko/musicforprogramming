# mfp Verification Map

This directory is the maintained source for verifying what a user of mfp can see and do. Read this index before driving the player, then follow the matching feature file as the recipe. The harness itself (`mfp-verify up|doctor|cli|tui|down`) is described in `../SKILL.md`.

## Baseline Preconditions

- Start a fresh instance with `.claude/skills/verify-mfp/mfp-verify up <run>` and require `READY ... episodes=<n>` with `n` above zero
- `mfp-verify doctor <run>` passes every line
- The first start needs network access to musicforprogramming.net to fill the catalog cache
- Never drive the user's own daemon or default socket, and never a run another agent started

## Driving Conventions

- Below, `V` is `.claude/skills/verify-mfp/mfp-verify` and `R` is the run id; commands run from the repo root
- Start every recipe from a fresh `up` unless its preconditions say otherwise
- Wait on the ASCII screen handles listed in `../SKILL.md`, never on a fixed sleep when a handle exists
- End interface sessions with the default ctrl+c detach. Press `q` only when quitting is the behaviour under test, because it shuts the daemon down
- Episode slugs and titles come from the live feed and change as episodes are published. Read them from `mfp list` in the run rather than hard-coding them

## Proof and Skip Reporting

- Interface proof is a `snap` before and after the action plus the `.log` transcript
- CLI proof is the `cli` record: command, exit code, stdout, stderr
- A mutation needs a second view: `status --json`, `instance/state/state.json`, or the audio cache directory
- Record the feature ID and the entry point used with every artifact
- Playback is audible on the machine's default output (the player has no volume) and a download moves around 100 MB. Ask before running either, and report it as skipped with the reason when declined
- Never report an entry point as verified through a different one

## Feature Entry Contract

Each feature file opens with an H1 title and one paragraph describing the user-visible behaviour, then exactly four H2 sections in this order.

1. `Sub-Features` lists short IDs with one line per behaviour
2. `How to Get to It (User POV)` lists every user entry point
3. `Driving It With mfp-verify` starts with `Preconditions:` and pairs each user action with an exact command and its observable result
4. `Gotchas` lists traps that waste or invalidate a run

## Features

- [Browse and search the catalog](./catalog_search.md) covers the episode list, search filtering in the interface, and `mfp list`
- [Favourites](./favourites.md) covers toggling a favourite in the interface and its persistence in the daemon
- [Playback transport](./playback.md) covers play, pause, stop, next, previous, random and seek from keys and subcommands. Audible. Written from source and the silent bad-input steps only; the audible journey has not been driven yet
- [Downloads](./downloads.md) covers download, cancel and delete from keys and subcommands. Network heavy. Written from source; not driven yet
- [Daemon lifecycle](./daemon_lifecycle.md) covers autostart, detach versus quit, `shutdown`, and the CLI exit codes
