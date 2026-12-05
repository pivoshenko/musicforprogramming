# Browse and Search the Catalog

A user sees every published episode newest first, moves through it, narrows it by title or by track name, and gets the same catalog from the terminal as plain lines or JSON.

## Sub-Features

- `catalog-list-ui` shows the episode list with number, artist and duration, plus the selected episode's track listing
- `catalog-move` moves the selection with `j`/`k`, `g`/`G` and ctrl+d/ctrl+u
- `search-filter` narrows the list as the user types after `/`, matching titles and tracks
- `search-keep` keeps the filter after enter
- `search-cancel` drops the filter with esc while typing
- `catalog-list-cli` prints the catalog with `mfp list` and `mfp list --json`

## How to Get to It (User POV)

- Run `mfp` with no arguments; the episode list is the left pane
- Press `/` in the interface to search
- Run `mfp list` or `mfp list --json`

## Driving It With mfp-verify

Preconditions:

- A fresh `$V up $R` reported a non-empty catalog
- Pick a query from the run's own catalog: an artist name that appears more than once in `$V cli $R list -- list`, such as `datass` while Datassette mixes are listed

- **Open the interface.** Run `$V tui $R browse 'wait=// Episodes' 'wait=// Tracks' snap=list`. The list shows `>` on the newest episode and the tracks pane lists its tracks
- **Move the selection.** Run `$V tui $R move 'wait=// Episodes' keys=j snap=down keys=G snap=bottom keys=g snap=top`. The `>` moves one row, then to the oldest episode, then back to the newest, and the tracks pane follows it
- **Filter and keep.** Run `$V tui $R search 'wait=// Episodes' keys=/ keys=datass 'rx=\d+ match' snap=query 'keys=\r' 'wait=// Episodes /datass' snap=kept`. In `query` every listed row matches and the prompt shows the count; in `kept` the title still carries the query and the bottom line is back to the key hints
- **Cancel while typing.** Run `$V tui $R cancel 'wait=// Episodes' keys=/ keys=datass 'rx=\d+ match' 'keys=\x1b' 'gone=// Episodes /' snap=cleared`. The full list returns
- **No matches.** Run `$V tui $R nomatch 'wait=// Episodes' keys=/ keys=zzzzqq 'wait=Nothing matches' snap=empty`
- **CLI list.** Run `$V cli $R list -- list` and `$V cli $R list-json -- list --json`. Both exit `0`; each human line is `<slug>  <title>  (<duration>)` and the JSON's `episodes` count equals the `episodes=` that `up` printed
- **Proof.** The `browse-list`, `search-query`, `search-kept` and `nomatch-empty` snapshots plus both `cli` records

## Gotchas

- Esc after enter does not clear a kept filter: in normal mode esc cancels a seek. Open `/` again and press esc there
- While the search prompt is open every printable key, including `q` and `j`, goes into the query
- The track listing comes from the site's client bundle on a best-effort basis; an episode with no listing is not a failure of this feature
- The catalog is cached for six hours under `instance/cache/catalog.json`; a run never refetches it on its own
