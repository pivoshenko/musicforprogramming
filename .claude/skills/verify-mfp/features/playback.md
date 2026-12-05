# Playback Transport

A user starts an episode, pauses and resumes it, skips to the next or previous one or a random one, seeks within it, and stops it, from keys or subcommands, and the player pane and `mfp status` report what the daemon is actually doing.

## Sub-Features

- `play-start` starts the selected or named episode (`enter`, `mfp play <slug>`)
- `play-toggle` pauses and resumes (`space`, `mfp toggle`, `mfp pause`, `mfp play`)
- `play-stop` stops and unloads (`u`, `mfp stop`)
- `play-skip` moves to the next or previous episode (`n`/`p`, `mfp next`/`mfp prev`)
- `play-random` plays a random episode (`r`)
- `play-seek` seeks 30 seconds (`h`/`l`), 5 minutes (`H`/`L`), by offset or to `H:MM:SS` (`mfp seek`), and cancels a seek with esc

## How to Get to It (User POV)

- Select an episode in the interface and press `enter`, then the transport keys
- Run `mfp play [slug]`, `mfp pause`, `mfp toggle`, `mfp stop`, `mfp next`, `mfp prev`, `mfp seek <target>`
- `mfp status` and the interface's `// Player` pane show the result

## Driving It With mfp-verify

Preconditions:

- The user agreed to audible output: the daemon plays through the default output device with no volume of its own
- A working audio output device and network access to stream the mp3
- A fresh `$V up $R`; pick a slug from `$V cli $R list -- list`

- **Start from the CLI.** Run `$V cli $R play -- play <slug>`. Exit `0`; stdout begins `Playing:` or `Loading:`
- **Observe playing.** Run `$V cli $R st-1 -- status --json` until `playback` is `playing`; `episode.slug` is the slug, `source` is `stream`, and `position_secs` grows between two reads
- **Pause and resume.** Run `$V cli $R pause -- pause`, then `status --json` shows `paused` and a still `position_secs`; `$V cli $R toggle -- toggle` returns it to `playing`
- **Seek.** Run `$V cli $R seek -- seek +300`. `status --json` passes through `seeking` with `seek_target_secs` set, then `playing` with `position_secs` about 300 seconds further on
- **Interface keys.** Run `$V tui $R keys 'wait=// Player' 'wait=Playing' snap=playing 'keys= ' 'wait=Paused' snap=paused 'keys= ' 'wait=Playing' keys=l snap=seek keys=u 'wait=Nothing loaded' snap=stopped`. Each label follows the key
- **Skip.** Run `$V cli $R next -- next` and `$V cli $R prev -- prev`; `episode.slug` changes to the neighbouring episode each time
- **Bad input.** Run `$V cli $R bad-play -- play no-such-episode` (exit `1`, `No episode with identifier no-such-episode`) and `$V cli $R bad-seek -- seek banana` (exit `2`). Both are silent and need no consent
- **Proof.** The `status --json` records at each step and the `keys-*` snapshots; then `$V down $R`

## Gotchas

- `Loading` can last seconds while the stream connects; wait for `playing` rather than asserting straight after `play`
- A seek is an observable state, not a synchronous call: assert on the next snapshot, never on the reply to `seek`
- Load an episode before testing `space` or `mfp toggle`; toggling with nothing loaded has not been driven, so do not assert anything about it
- Position is recorded per episode in `state.json` (`positions`), so replaying an episode in the same run resumes where it stopped
- No audio output device (a headless CI box, an ssh session without one) is a missing precondition: report playback skipped rather than reading any outcome as a transport result
