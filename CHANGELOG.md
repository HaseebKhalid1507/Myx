# Changelog

Newest first. Format follows [Keep a Changelog](https://keepachangelog.com);
versions follow [semver](https://semver.org). Released sections are a record —
they are added to, never rewritten.

## [Unreleased]

### Added

- **Devices, and myx as a remote** (#49). `d` lists your Spotify Connect
  devices with ▶ on the one playing; `⏎` moves playback there and keeps it
  playing. While another device plays — your phone, say — myx follows it:
  Now Playing, the cover, lyrics and progress are the phone's, and the
  transport keys, volume, shuffle, repeat and picking a track act on the
  phone rather than pulling playback onto the computer, which any key used
  to do. The footer names the device being driven. Playback comes back only
  when you pick "this device" in `d`, carrying the phone's shuffle and
  repeat with it. If the phone is already playing when myx starts, myx comes
  up as its remote instead of offering the track it restored. Devices that
  can't be controlled are greyed; refusals (Premium needed, a device asleep,
  rate limits) are said on the status line.
- **`device_name`** in `config.toml`: the name this myx goes by in Spotify's
  device lists. Without it, myx is now `myx · <hostname>` instead of plain
  `myx`, so two machines can be told apart.

### Fixed

- Liked Songs now plays as Spotify's own Liked Songs, all of it, so your
  phone and Spotify's other apps show "Liked Songs" instead of an unnamed
  list. myx used to send the loaded tracks one by one, which on a remote
  device meant only the first 500. Sorted by title or artist in myx, Liked
  Songs still plays in the order shown.
- Spotify saw a new device every time myx started or reconnected. librespot
  makes up a device id per session unless it's given one, so each launch was a
  stranger that happened to share the name. myx now makes one id per install,
  keeps it in `~/.cache/myx/device_id`, and reuses it, renamed or not.


## [0.6.0] — 2026-11-13

### Added
- **Layouts for every size.** With room for both, the library sits beside the
  view as before; below that (80×14) myx shows one pane at a time and the
  library becomes one of the views `←` `→` step through, with `/` bringing it
  up to search in. Zoom in or shrink the window and it rearranges itself;
  `layout = "full"` or `"focus"` in `config.toml` keeps one. Zen still means
  no library anywhere.
- **Transparent background**, `transparent` in `config.toml` and `T` to flip
  it. The screen and panel backgrounds are left to the terminal — its own
  colour, opacity and blur — instead of the album-tinted fill; the selected row
  and popups keep theirs so they still read. Text, accents and borders still
  follow the cover. New installs start transparent. An existing config keeps
  the album background until you press `T`, which rewrites that one line and
  leaves the rest of the file alone.
- **Themes** (#54), `theme` in `config.toml`. `album` (the default) keeps
  following each cover; `tokyonight`, `catppuccin`, `rosepine` or `gruvbox`
  keep that palette whatever plays. Your own theme is a file in
  `~/.config/myx/themes/`: start from a palette (`base`) and set any of the 16
  colours, or give a few `seed` colours and let myx build the rest the way it
  does for album art. `wal` uses pywal's current colours, and a base16 scheme
  dropped in as `<name>.yaml` works as a theme or a base. A theme that can't be
  read falls back to the album's colours and says why in the status line; a
  bad colour or unknown key costs only that line.
- **Find in the list on screen** (#42): `f`, in a playlist, an album, Liked
  Songs or search results. Typing narrows the list to rows with every word in
  the title or artist; arrows pick, `⏎` plays — the whole list from that
  track, as if unfiltered — and `Esc` clears it. Leaving the list drops it.
- **Startup timing in the debug log** (#72). With `MYX_LOG` set, each step
  between launch and the first frame — credentials, Web API token, terminal
  query, connecting to Spotify, the first frame itself — is a `startup:` line
  in `~/.cache/myx/myx.log` saying when it began and how long it took, so a
  slow start names its step. A rate-limited request that waits before
  retrying now says so too. The README has a Debug log section.
- **A first-run Client ID prompt** instead of an error. With no Spotify Client
  ID configured, myx walks you through creating one (four steps, about a
  minute) and saves what you paste to `config.toml`, rather than stopping with
  "No Spotify client id found" and leaving you to write the file by hand. It
  asks once, and checks the id before saving it (#50, #55).

### Fixed
- A network that silently drops Spotify's preferred access-point port (4070)
  no longer holds startup on "connecting to Spotify" for minutes (possibly
  #72).
  librespot waits out the operating system on each unanswered access point —
  about two minutes on Linux, twice per access point — before trying the
  next. A login that hasn't finished after 20 seconds now starts over on the
  port-443 access points, which such networks let through. Reconnects do the
  same.
- `/` inside an open playlist, album or artist page showed nothing: the
  prompt was drawn behind the page title, and the results behind the page.
  Both now show, and the results replace the page.
- macOS: launching myx no longer takes keyboard focus from the terminal. The
  media-key event loop activated its windowless app at launch, so keys went
  nowhere until you switched apps and back.
- Startup no longer starts playing on its own. `restore_on_startup` puts the
  saved track back on screen paused, and the first play press resumes it.
- Album art no longer blinks inside tmux. Ending a synchronized update makes
  tmux redraw the whole pane and send the image again, every frame; inside
  tmux frames are now written without one.
- The album art no longer breaks when the terminal's font size changes while
  myx is running. The cover was sized for the cell measured at startup, so a
  bigger font left it too small and off-centre, and a smaller one cropped it.
  After a resize settles (150 ms), myx measures the cell again — from tmux when
  inside it, otherwise by asking the terminal — and redraws the cover for it;
  until then the cover's spot stays blank rather than showing a wrong one.
- Opening the actions menu (`a`) in a terminal shorter than 8 rows crashed
  myx. The menu now fits whatever space there is. A test draws every screen at
  every size, so a crash like it can't come back unnoticed.
- Small terminals keep what matters. The screen used to be laid out by
  ratatui's constraint solver, which squeezes fixed-height rows first, so on a
  short terminal the now-playing strip vanished before anything else. Now:
  - the title, artist and position stay on screen at every size (down to one
    row, where the progress bar carries them);
  - the key hints show only whole hints that fit, most useful first, instead of
    a row cut off mid-word at almost every width;
  - the view tabs never run into the status text; when space is tight they
    shrink to `◀ Now Playing ▶`;
  - the visualizer makes way before the album art shrinks, and nothing on the
    Now Playing screen overlaps anything else.
- Killing myx (`kill`, closing its terminal window, `kill -INT`) no longer
  leaves the terminal in raw mode on the alternate screen, or loses the last
  half-minute of saved state. SIGTERM, SIGHUP and SIGINT now quit the way `q`
  does: state saved, terminal restored, colour subscribers told.
- With no audio output device — typically PipeWire without its ALSA plugin —
  myx crashed once the player started (`rodio.rs … NoDeviceAvailable`, #53).
  It now says so before logging in, with the plugin to install for each
  distribution (#17: no PulseAudio needed). If the device disappears mid-
  session, playback carries on silently and the status line explains.
- `R` didn't repeat the song (#68). It only set repeat for the playlist,
  which shows once the whole list has played; nothing on screen changed when
  it was pressed; and starting anything new turned repeat off again while myx
  still took it to be on. `R` now steps off → all → one like Spotify's button:
  all starts the list over, one plays the track again until you skip (a skip
  drops back to all). The status line says which, the footer's
  `R` lights up, and every playlist, album, track and radio starts in that
  mode. A terminal that sends Shift+letter as a kitty escape code no longer
  turns `R` into `r` (reload).
- Large and public playlists open again (#45). Spotify's February 2026 Web API
  changes cut playlist pages to 50 items and stopped listing the tracks of
  playlists you don't own or follow, so those showed `no tracks — empty or
  restricted` even though they play. myx now pages 50 at a time up to 1,000
  tracks, falls back to Spotify Connect's own resolver for public playlists the
  Web API won't list, looks track names up a few at a time so a big playlist
  doesn't hit the rate limit, and says it's loading while it does.
- Long lyric lines wrap instead of being cut off with `…` (#37). A line splits
  into rows of about the same width, at most three of them, and the line being
  sung stays mid-pane. Double-width (CJK) lyrics are measured by display width.
- Picking a track from an artist's Popular list plays from that track down the
  list as shown, like Spotify does (#69). It used to start that song's radio,
  or play Spotify's own artist list, which isn't the one on screen.
- Sound no longer stops for good when Spotify drops the connection mid-song
  (#46). myx reconnected, but the new player sat idle: the audio went silent
  while the progress bar kept moving, and play, pause and next did nothing. A
  dropped connection now costs a short gap: the same track resumes at the
  same position.
- A crash or power cut while myx saves its state can no longer leave a
  half-written `state.json`. It's written to a temporary file and renamed
  into place.

Thanks to @odiumuniverse, @robler43, @AndersonVanzo, @Xclipsen and
@rosscondie for their pull requests in this release, and to everyone who
filed the issues they fixed.


## [0.5.0] — 2026-09-09

### Added

- **Ten-band graphic equalizer** (open with `e`). Cookbook peaking filters
  across ten bands from 31 Hz to 16 kHz, ±12 dB each, with seven presets
  (Bass Boost, Rock, Jazz, Vocal, Electronic, Treble Boost, and Flat). An
  automatic preamp tracks the curve's peak response so boosted bands never
  clip, and the curve persists across restarts. The filters run in the audio
  sink ahead of the visualizer — the spectrum on screen is the spectrum you
  hear — and settings are read between packets, so adjusting a band never
  interrupts playback.
- `bitrate` and `normalize_volume` in `config.toml`. Streaming quality (96, 160
  or 320 kbps) and loudness normalization were pinned to librespot's defaults
  with no key, flag or environment variable to reach them. Both keep the old
  values as their defaults, so an existing install is unchanged until you opt
  in.

### Fixed

- Closing a popup that covered the album art no longer blanks the cover for one
  visible frame before redrawing it. The cached image is now replayed directly
  in the same synchronized update, so the art reappears without a flicker.
- macOS: AirPods, headphone and Control Center controls now work without the
  terminal focused. The handlers were registered but nothing ran the
  main-thread event loop that delivers them.


## [0.4.0] — 2026-08-04

### Added

- **MXC — the Myx Color Protocol.** Myx's 16-token semantic palette (derived
  from album art on every track change) is now a published local resource: a
  Unix-socket publisher (`$XDG_RUNTIME_DIR/myx/theme.sock`, newline-delimited
  JSON, full state every message, snapshot on connect) fans the palette out to
  any number of subscribers. The publisher is structurally incapable of
  stalling playback: non-blocking publishes, bounded per-peer queues with
  dedicated writer threads, and slow consumers are dropped, never waited on.
  Ships with a subscriber client, `myx theme` CLI, and a ratatui demo.
  First external consumer: SynapsCLI's `myx` theme (Synaps v0.8.0) — including
  cross-machine over an SSH Unix-socket forward.

### Changed

- **Architecture split.** `main.rs` split into four modules (`src/app/`,
  `src/api/`, `src/input/`, plus the render layer), with `CONTRIBUTING.md`
  documenting the architecture map.

### Fixed

- A bad LRC tag no longer discards the rest of its lyric line.
- Windows builds: the socket layer is gated to Unix.


## [0.3.1] — 2026-08-01

### Added

- Nix flake. `nix run github:HaseebKhalid1507/Myx` runs myx without installing
  it, `nix build` produces the binary, and `nix develop` opens a shell with the
  Rust toolchain and the ALSA and OpenSSL headers already in place. Covers
  x86_64 and aarch64 on both Linux and macOS. This is not the same as being in
  nixpkgs — that needs a separate PR against `NixOS/nixpkgs`.
- `~/.config/myx/config.toml` is written on first run with every key commented
  out, so there is a file to edit instead of a path to guess.
- `protocol` config key (`kitty`, `iterm2`, `sixel`, `halfblocks`) for when the
  startup detection picks wrong. `MYX_PROTOCOL` still overrides it.
- `MYX_LOG` also captures librespot's own log, which is where Spotify Connect
  explains itself. Any value turns the log on; `debug` and `trace` widen it,
  `warn` narrows it.
- On-disk cache for catalogue reads and album art in `~/.cache/myx/api`. Repeat
  visits skip the network, and a stale entry is served when a request fails —
  which is what a spent API quota looks like. Entries older than 30 days are
  swept once per run.

### Changed

- Redraws are driven by changes rather than a fixed rate: input redraws within
  one terminal refresh, animation runs at 30fps, an untouched screen at 2fps
  instead of 60. A held arrow key now scrolls smoothly.
- Queue refresh and session persistence run on a timer instead of a frame
  counter — at 60fps they were firing every four seconds.
- The visualizer's frame rate only applies while Now Playing is on screen, and
  synced lyrics animate at the same rate so the highlighted line stays on time.
- Frames are presented atomically (synchronized output, DECSET 2026). A track
  change recolours every glyph at once, and the terminal used to render that
  half-applied.
- The theme cross-fade runs 1800ms instead of 300ms. Smoothness comes from the
  duration, not the frame rate: every present recomposes the viewport, and the
  inline cover shimmers if that happens 60 times a second.
- Zen mode ignores the keys that only drive the hidden library — `Tab`, `↑`/`↓`,
  `Enter`, `/`, `o`, `r`, `P`, `S`, `Esc` — instead of moving a selection nobody
  can see, and the footer drops their hints. `a` stays, retargeted onto the
  playing track rather than the invisible selection.

### Fixed

- A black-and-white cover no longer tints the whole UI burgundy. `rgb_to_hsl`
  reports hue 0 for every grey, and hue 0 is red, so an achromatic dominant
  swatch painted every surface with it. The base hue now comes from the most
  saturated swatch in the palette, and the tint's strength scales with how
  colourful the art actually is — greyscale art gets a neutral UI.
- Album art is transmitted only when it changes. The escape was written into its
  cell on every frame, so a recolour that repaints the screen dozens of times in
  a row made the cover flicker; other frames now just hold the cells.
- Overlays draw over the cover instead of under it, and closing one no longer
  leaves half a popup stencilled across the art. `ratatui-image` marks the image
  cells `Skip` without changing their symbols, and a blank cell compares equal to
  the blank already there — so `Clear` over an image wrote nothing at all.
  Wiping and overdrawing now use `CellDiffOption::AlwaysUpdate`.
- Switching back to Now Playing no longer drags the previous view's text across
  the cover.
- myx reconnects itself after an idle spell instead of needing a restart.
  librespot invalidates its session when the access point stops answering the
  keep-alive and leaves recovery to the caller, so every command afterwards
  failed with `Internal error { channel closed }`. A watchdog now rebuilds the
  session, player and Connect device — usually before a key is pressed — and the
  status line says so. Whatever was playing is not resumed: the replacement
  device starts idle.
- Album art no longer disappears after switching tmux windows. Where tmux
  reports sixel support it is drawn as sixel, unwrapped, so tmux stores the
  image itself and repaints it; kitty and iTerm2 images pass through untracked
  and are lost on the next repaint.
- The blind two-second art resend under tmux is gone. It re-encoded the cover to
  produce an identical cell the diff discarded, so it never recovered anything;
  `focus-events on` (see the README) and sixel do.
- `protocol` and `MYX_PROTOCOL` are honoured inside a sixel-capable tmux. The
  sixel picker deliberately drops tmux passthrough, so a forced kitty or iTerm2
  used to leave its escapes for tmux to eat, and no image appeared at all.
- kitty is detected from the client tmux has attached *now* rather than from
  `KITTY_WINDOW_ID`, which lingers in a session's environment and made a session
  reattached from another terminal ask for kitty images it couldn't draw.
- The graphics query runs before the tokio runtime and the player exist. Picking
  sixel swaps `TERM` around it, and `setenv` is only safe without concurrent
  readers.
- Cover requests that fail are no longer cached as image bytes, which would have
  meant a permanently broken cover — those entries never expire.
- Cache writes go through a temporary file and a rename, so an interrupted write
  can't leave a truncated entry behind. The temp name is unique per write, so two
  threads fetching the same URL can't interleave into one corrupt entry.
- Playback controls keep working after Spotify drops myx from the Connect
  cluster, which it does to a device left paused. librespot answers that by
  clearing its context and discarding every later command, and the state it then
  publishes reads as paused — so the phone greyed out its pause button and
  neither it nor the keyboard could resume. Transport commands now reclaim the
  active-device role first, and a forced stop routes the next play through a
  fresh load, which is the only thing that resumes from there.
- Position corrections are emitted once a second instead of ten times, since
  each one pushes the whole Connect state to Spotify. Position is extrapolated
  locally, so nothing on screen moves less smoothly.

## [0.3.0] — 2026-07-28

### Added

- Native media controls (macOS, Windows, Linux) via souvlaki, with a winit event
  loop on macOS.
- CI: fmt, clippy and tests on push and pull request, once per change.

### Fixed

- Migrated to the February 2026 Web API: liking a track, artist pages, adding to
  a playlist and the Home feed all called endpoints that had been removed.
- Web API recovery completes before the TUI starts, so a re-authorization prompt
  can't be hidden by the alternate screen.
- Hour-long `429` backoffs are no longer waited out; a drill-in fails fast
  instead of appearing to hang.
- Native controls lifecycle hardened.
- Seeking updated for the changed librespot API.

## [0.2.5] — 2026-07-26

### Added

- `P` / `S` play the highlighted playlist directly.
- Scroll wheel adjusts volume — local mixer immediately, Spotify in the
  background.

### Fixed

- Album art transitions keep the old cover until the new one loads, and a
  dropped image is retransmitted rather than leaving the previous track's art.
- Album art renders in Warp, which does not support kitty placeholders.
- Select loop no longer spins at 2.9M iterations/sec.
- Saved state restores when the last session was stopped.
- Graceful fallback when the terminal has no keyboard-enhancement support.
- Playlist track listing.

### Changed

- Enter is labelled "select", space shows play or pause depending on state.

## [0.2.3] — 2026-07-24

### Added

- Media keys.

### Fixed

- Full Windows support: cross-platform `home_dir()` in place of raw `HOME`
  lookups, unix permissions guarded by `#[cfg(unix)]`.
- Action failures surface the real error instead of "action failed".

## [0.2.0] — 2026-07-23

### Added

- UX overhaul and mouse support.

### Fixed

- Post-audit hardening.

## [0.1.3] — 2026-07-23

### Added

- Seek with shift+arrows or a click on the progress bar.
- Sort lists with `o` (added / title / artist).
- Queue persists track URIs, so resume continues past the first song.
- Homebrew, AUR, `.deb` and crates.io publishing; cargo-dist release pipeline
  with prebuilt binaries.

### Changed

- Adaptive framerate; tokio workers capped at 4.
- Library sections reordered (Home / Liked / Playlists / Albums / Artists /
  Recent), with Shuffle and Play rows on Liked.
- Fat-LTO release profile.

### Fixed

- Frozen UI, single-instance safety, resilient library loading.
- `vergen` pinned so a fresh `cargo install` resolves librespot-core.

### Security

- Bundled client id removed — `MYX_CLIENT_ID` or `~/.config/myx/client_id` is
  now required.

## [0.1.0] — 2026-07-22

First release: terminal Spotify player with reactive theming, an FFT
visualizer, synced lyrics, library, search, radio and context resume.
