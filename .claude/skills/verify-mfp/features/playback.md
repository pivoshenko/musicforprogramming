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

- **Nothing loaded.** Before anything plays, run `$V cli $R toggle0 -- toggle` (exit `0`, `Nothing is loaded.`), `$V cli $R next0 -- next` and `$V cli $R seek0 -- seek +30` (each exit `1`, `Nothing is loaded`), and `$V cli $R pause0 -- pause` and `$V cli $R stop0 -- stop` (exit `0`, `Paused.` and `Stopped.`). All silent; `status --json` stays `stopped` with `episode` null
- **Bad input.** Run `$V cli $R bad-play -- play no-such-episode` (exit `1`, `No episode with identifier no-such-episode`), `$V cli $R bad-seek -- seek banana` and `$V cli $R bad-seek2 -- seek 30` (exit `2`, `'<arg>' is not a valid seek offset or H:MM:SS timestamp`). Silent, no consent needed
- **Start from the CLI.** Run `$V cli $R play -- play <slug>`. Exit `0`; stdout begins `Playing:` or `Loading:` followed by the episode title
- **Observe playing.** Run `$V cli $R st-1 -- status --json` until `playback` is `playing`; `episode.slug` is the slug, `source` is `stream`, and `position_secs` grows between two reads
- **Pause and resume.** Run `$V cli $R pause -- pause` (`Paused.`), then `status --json` shows `paused` and a still `position_secs`; `$V cli $R toggle -- toggle` returns it to `playing`
- **Seek.** Run `$V cli $R seek -- seek +300` (`Seek by +300s requested.`) and `$V cli $R seek2 -- seek 0:10:00` (`Seek to 0:10:00 requested.`); `status --json` settles on `playing` about 300 seconds on, then near 600. Then run `$V cli $R seek3 -- seek -120`: `status --json` reads `seeking` with `seek_target_secs` set for a moment before `playing` resumes
- **Interface keys.** With an episode playing, run `$V tui $R keys --timeout 20 'wait=// Player' 'wait=Playing' snap=playing 'keys= ' 'wait=Paused' snap=paused 'keys= ' 'wait=Playing' keys=H 'wait=Seeking' snap=seek 'keys=\x1b' 'wait=Playing' snap=seek-esc keys=n 'wait=Playing' snap=next keys=p 'wait=Playing' snap=prev keys=r 'wait=Playing' snap=random keys=u 'wait=Nothing loaded' snap=stopped`. Each label follows its key; the `>` moves to the next older episode on `n`, back on `p`, and to a random one on `r`
- **Start from the list.** Run `$V tui $R enter --timeout 20 'wait=// Episodes' 'wait=Nothing loaded' 'keys=\r' 'wait=Playing' snap=playing`. The selected episode starts
- **Skip.** Run `$V cli $R next -- next` and `$V cli $R prev -- prev`; `episode.slug` in `status --json` moves to the next older episode and back
- **Position.** Run `$V cli $R stop -- stop`; `instance/state/state.json` holds a `positions` entry for the episode sought to `0:10:00` above, which was left well inside its length, and `last_played` names the last one loaded
- **Proof.** The `status --json` records at each step and the `keys-*` and `enter-playing` snapshots; then `$V down $R`

## Gotchas

- `Loading` can last seconds while the stream connects; wait for `playing` rather than asserting straight after `play`
- A seek is an observable state, not a synchronous call: assert on the next snapshot, never on the reply to `seek`. A forward seek on a stream can finish before the next `status --json`, so prove the `seeking` state with a backward seek
- `toggle`, `next` and `prev` print a status read taken straight after the command, so the line can still name the episode that was playing before. Assert on `status --json`, not on that line
- `Stopped` is never drawn as a label: stopping unloads the episode, so the pane shows `Nothing loaded, please select an episode`
- Position is recorded per episode in `state.json` (`positions`), so replaying an episode in the same run resumes where it stopped. A position in the first 30 seconds or the last 60 is dropped rather than stored
- No audio output device (a headless CI box, an ssh session without one) is a missing precondition: report playback skipped rather than reading any outcome as a transport result
