# Streaming: what we learned

Lessons from finding why films started late (November 2026). Read this before
changing the engine (`crates/torrent`), the race or the mpv setup.

## Measure first

- `scripts/measure_start.py` starts the engine's `stream` example with an empty
  cache and times two things: when the local URL appears and when mpv starts playing.
  Run it 5–10 times per variant: one swarm gives 1.4 s on one run and 7 s on the next.
- Test with public-domain or CC films only. Sintel, with magnet
  `08ada5a7a6183aae1e09d831df6748d566095a10`, is a good one. Its MP4 index sits at
  the end of the file, which is the hard case.
- To see which piece mpv waits on, run with
  `RUST_LOG=librqbit::torrent_state::streaming=debug,librqbit::torrent_state::live=debug`.
  Look for `poll pending … piece_id=N`, then `waking stream … piece_id=N` and
  `stole piece N`.
- `curl -r start-end` on the local URL times one region of the file. That is how we
  saw 600 KB at the end take 4–6 s while the middle came in under 1 s.

## librqbit facts that matter

- Without a stream, pieces come in order: the first piece, the last, then the rest.
  An open stream makes the next 32 MB after its position come first.
- Each piece goes to one peer. A slow peer can hold the piece the player needs for
  seconds. Upstream, the steal rule took the oldest piece of all. Our copy in
  `patches/librqbit` (see `patches/README.md`) moves streamed pieces to faster peers.
  It brought the median start on Sintel from ~5 s to ~3 s.
- Every open `FileStream` holds one of the session's blocking slots for as long as
  it lives. Writing pieces to disk needs a slot too.
  - With the default 8, eight waiting HTTP requests stop the download for good. We
    reproduced it: 0% with 39 peers.
  - `network.rs` sets 64 slots. Anything that opens streams must keep their number
    small and their life short (`warm.rs` gives up after 30 s).
- A stream is dropped when the HTTP client disconnects, so mpv's abandoned
  requests after a seek free their slot.

## What mpv reads before the first frame

- MP4: the `moov` index. YTS files keep it at the start (about 4 MB for a 1.6 GB
  film); others, like Sintel, keep it at the end.
- MKV from the start: only the beginning.
- MKV when resuming: the cues at the end first, then the resume position.
- So the race prefetches the last 2 MiB of each candidate, and resuming prefetches
  the area around the saved position. Without that, resuming waits for three regions
  one after another. `start_need` adds that 2 MiB tail, so a candidate is not
  "ready" with only the tail.

## Web seeds (Internet Archive)

- Internet Archive torrents rarely have peers. Their `.torrent` lists web seeds
  (`url-list`, BEP 19), which librqbit doesn't use. `webseed.rs` finds the film's
  HTTPS address, and the local server (`server.rs`) decides on each request: the
  torrent if it has peers (or the whole file), otherwise `proxy.rs` reads the
  web seed.
- mpv reads the film in one request until its first seek, so that request's source
  stays. With a web seed, `prepare` waits up to 2 s (`source.rs`, `PEER_WAIT`) for
  a first peer, then hands out the address. It was 5 s; with no wait at all (PR
  #31 as first written) a popular archive.org film went to the web seed and
  started twice as slowly: His Girl Friday, 3.3 GB MPEG-2, archive.org gives it at
  0.5–1 MB/s, while its 1–2 peers did better (8.1 s → 15.6 s median, 5 runs).
- Without a web-seed address, a torrent with no peers gives mpv nothing, and the
  film waits forever. `url-list` may be a single string instead of a list, and
  some lists have only `http://` addresses. Both used to give no address. Now a
  single string is read, and `http://` is asked over HTTPS (never plain HTTP).
- The log says `sursa web <url>` or `<infohash> n-are sursă web` on every open, and
  `playerul cere … de pe web` for each request read from the web seed.
- Measured with a tracker-less test torrent whose web seed is Blender's download
  server (Sintel 1080p MKV), standing in for an archive.org title with no peers.
  `stream` example plus mpv, Play to first frame, 6 runs each, interleaved:
  5.60 s (5.58–5.71) → 0.47 s (0.45–0.91), before the 2 s peer wait came back.
- Measured on archive.org itself in December 2026 (VPN, `measure_start.py`-like
  runs, interleaved): three rarely seeded films (Love Krazy, Managed Money, Making
  Friends) didn't start at all in 45 s on 8 of 9 runs before (their `url-list`
  has only `http://`); now they start in 8.0 s median (2 s of it the peer wait).
  His Girl Friday, with peers: every request went to the torrent, and the start
  time matched the version without web seeds (its 1–2 peers make it vary 7–32 s).

## Resuming a cached film after an app start

- librqbit doesn't remember between runs which pieces it has. Without that, it
  re-hashes the whole file before the player gets the address: about 2 minutes
  for 13 GB on a USB disk.
- `pieces.rs` keeps one `<infohash>.bitv` per torrent in `<cache>/.pieces`, using
  our librqbit patch (`bitv_folder.rs`).
- On the next start librqbit checks only a few random pieces. It re-hashes
  everything only if one of them doesn't match.
- The cache cleanup deletes the bitfield along with the film.
- The log has one line per stage, so a slow start shows where it waited:
  - `lista de fișiere … după`: the metadata arrived;
  - `cursa la N s`: the race, once a second;
  - `playerul cere`: the player's requests;
  - `mpv a deschis filmul` and `mpv redă`: mpv opened the film and started playing;
  - `primul cadru pe ecran`: the first frame was drawn.
- During a start, the app's lines carry the seconds since the click on Play (or on
  an episode, or since the player opened from a card), e.g. `[+2.41 s] mpv redă`
  (`start_log.rs`). The clock stops at the first frame. The engine's own lines
  (`noctura-torrent: …`) keep their durations (`după 1.7 s`) but have no clock.

## Metadata of magnets

- librqbit resolves a magnet's metadata from peers on every `list_only`, before it
  checks whether the torrent is already in the session. So every Play of a magnet
  waited for the swarm, even for the same film a second time or a film fully on disk.
- `metainfo.rs` keeps the `.torrent` of each magnet in `<cache>/.pieces`, next to
  its `.bitv`, and `add_list.rs` lists from it (or from the torrent already in the
  session) without peers. `pieces::forget` deletes both with the film.
- `metainfo_prune.rs` keeps the 200 most recently used `.torrent` files (a few MB);
  a magnet only listed, or a film deleted after an app start, would leave its file
  forever otherwise. A deleted one only means asking the peers again.
- The magnet's own `tr=` trackers are still added (`AddTorrentOptions::trackers`):
  the kept file has only those of the first magnet.
- Measured with Sintel, Direct route, 6 runs each, before and after interleaved
  (December 2026); time from `engine.open` to the local URL:
  - second open in the same session: 0.67 s median (0.66–1.05) → 0.00 s;
  - after a restart with the whole film on disk: 0.42 s (0.38–0.98) → 0.00 s, and
    a magnet whose trackers can't be reached no longer fails ("no known way to
    resolve peers") — it plays from disk;
  - after a restart with the film partly on disk: 0.37 s → 0.00 s to the URL, but
    the first 2 MiB then took 0.72 s instead of 0.35 s, because the peers found
    while resolving are no longer there to start from. To the first bytes it's
    about even on a healthy swarm; the gain is the URL reaching mpv earlier and
    not needing a peer that has the metadata.

## Disks without sparse files (HFS+)

- HFS+, often found on external USB disks, has no sparse files. librqbit gives
  each file its full length at the start. When a partly downloaded file is closed,
  macOS writes zeros over everything that is still missing, at the disk's full
  speed: 2 GB took 17 s, and 6.5 GB took 56 s on a USB HDD. The disk is busy the
  whole time, so a film starting then can't write its pieces.
- librqbit keeps files open while a torrent is paused. It closes them only when
  the torrent leaves the session, or when the app quits.
- So the cache cleanup (`clean.rs`) deletes the files first and removes the torrent
  after. A deleted file closes at once (56 s → 1 s).
- Quitting the app still zero-fills every partly downloaded film, so on HFS+
  the process can take minutes to exit. APFS doesn't have this problem.
- The engine is dropped on its own thread, on Cmd+Q (`on_app_quit`) and when the X
  button closes the window (`on_release`). On the window's thread the window stayed
  on screen, frozen, until the zero-fill was done. Now it goes away at once.
- To check a disk, run `diskutil info <volume> | grep Personality`.

## Series episodes from add-ons

- An add-on episode is picked like a film: `pick::rank`, then the race between the
  top torrents (`noctura_episode_start.rs`). Before, it started the first version
  the add-ons listed.
- Add-ons can list dead torrents first. One CC series on Torrentio has four fake
  1080p entries (1–3 "seeders", 160 MB) above a healthy 720p season pack. The
  first-version rule hung on them forever. The ranking puts them first too, but the
  race lets the season pack win when one of the three candidates is alive. When all
  three are dead the race still waits forever: `GIVE_UP` only counts candidates that
  got their metadata.
- The person's choice for the series and the previous episode's torrent (a season
  pack) start alone, without a race (`episode_pick.rs`).
- Near 90% of an add-on episode, the next one's streams are asked and its best
  torrent is opened in the engine (`noctura_next_addon.rs`). A torrent that hasn't
  opened after 15 s is replaced by the next candidate, so only one stays open.
- At the switch, a prefetched torrent with the start buffer and the 2 MiB tail
  (`ready_episode.rs`, the race's measure) goes straight to the player. Otherwise
  the kept streams are ranked and raced, without asking the add-ons again.
- `list_only` resolves a magnet from peers even when the torrent is already in the
  session. For the next file of a playing season pack, that resolve often never
  finished: the prefetch was handed over in only 3 of 10 runs. With each magnet's
  metadata kept (PR #27) it was handed over in 5 of 5, and the next episode
  played 0.14 s after the switch instead of about 4.4 s.

## UI performance

- GPUI lays out every child on every frame. The Movies grid with ~740 cards
  stuttered until it drew only the rows near the screen (`grid.rs`,
  `grid_window.rs`).
- For lists of hundreds of items, dedupe with a `HashSet`, not a scan per item.

## HDR and Dolby Vision

- mpv draws for our window through the render API (`vo=libmpv`), which uses its
  older `gpu` renderer, not `gpu-next`/libplacebo. libmpv 0.42 has no way to pick
  `gpu-next` there.
- HDR10 is fine on the GPU path: mpv tone-maps PQ/BT.2020 to the SDR window. We
  checked it with a PQ test clip rendered through the OpenGL render API (December
  2026).
- The software fallback (`player_mpv_render.rs`) converts with zimg and does no
  tone mapping: highlights clip and BT.2020 colours are not gamut-mapped. It is only
  used when OpenGL doesn't start.
- Dolby Vision profile 5 (DV with no HDR10 base layer, common in "DV" WEB-DL
  releases) needs libplacebo's reshaping; the old renderer shows it green and purple.
  So the picker gives sources that say DV but not HDR a penalty (`pick_hdr.rs`).
  DV with HDR10 (profile 8, "DV HDR") plays as HDR10.
- On a Mac whose screen has EDR headroom (MacBook Pro with XDR, HDR monitors),
  HDR10 and HLG films are shown as real HDR (`player_hdr.rs`). mpv still uses the
  old renderer, but it no longer tone-maps to SDR: `target-trc=pq`,
  `target-prim=display-p3` and `target-peak` set to the screen's current headroom
  times 100 nits (SDR white, as in Apple's players), into half-float `CVPixelBuffer`s
  (`player_gl_target.rs`). The window turns into an EDR layer only while such a
  film plays: half floats in extended Display P3, so the interface looks the same,
  and the GPUI shader turns PQ into values above 1.0 for the highlights. The
  headroom grows after EDR is requested and changes with brightness, so it is read
  again every half second. SDR films, other screens and Windows and Linux stay as
  before, tone-mapped to SDR.
