//! Spotify Connect from the app's side: the device myx is the remote for, when
//! another one holds playback, and following what it plays.
//!
//! Remote mode is `DevicesState::remote` being `Some`. Its playhead is the
//! ordinary `NowPlaying`, so Now Playing, the cover, lyrics, progress and the
//! MXC broadcast follow the remote device with nothing of their own to learn.

use crate::*;

pub(crate) struct DevicesState {
    /// This myx's Connect id, as other devices list it.
    pub(crate) here_id: String,
    /// The name other devices list this myx under.
    pub(crate) here_name: String,
    /// The device holding playback while it isn't this myx. `Some` is remote
    /// mode: what's on screen is that device's, and transport keys drive it
    /// through the Web API.
    pub(crate) remote: Option<Remote>,
    /// The active device's id, as last heard (push, `GET /me/player`, or the
    /// device list); `None` when nothing plays anywhere.
    pub(crate) active: Option<String>,
    /// The devices `GET /me/player/devices` listed last; `None` until it has.
    pub(crate) listed: Option<Vec<Device>>,
    /// The devices the last cluster push carried.
    pub(crate) pushed: Vec<Device>,
    /// The devices menu (`d`), while it's open.
    pub(crate) menu: Option<DevicesMenu>,
    /// The newest cluster change applied, on Spotify's clock.
    pub(crate) last_change_ms: i64,
}

impl DevicesState {
    pub(crate) fn new(here_id: String, here_name: String) -> Self {
        Self {
            here_id,
            here_name,
            remote: None,
            active: None,
            listed: None,
            pushed: Vec::new(),
            menu: None,
            last_change_ms: 0,
        }
    }
}

/// The device remote mode drives, and its settings as last heard. Kept apart
/// from this myx's own: the phone's volume is not the volume this PC plays at
/// once playback comes back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Remote {
    pub(crate) device_id: String,
    pub(crate) name: String,
    /// `None`: its volume can't be set from here.
    pub(crate) volume: Option<u8>,
    pub(crate) shuffle: bool,
    pub(crate) repeat: Repeat,
    pub(crate) controllable: bool,
}

impl Remote {
    pub(crate) fn of(p: &Playback) -> Self {
        Self {
            device_id: p.device.id.clone(),
            name: device_label(&p.device.name).to_string(),
            volume: p.device.volume,
            shuffle: p.shuffle,
            repeat: p.repeat,
            controllable: p.device.controllable,
        }
    }
}

/// A device's name for the screen; Connect lets a device go without one.
pub(crate) fn device_label(name: &str) -> &str {
    if name.trim().is_empty() {
        "another device"
    } else {
        name
    }
}

/// What resuming here should play once a remote device stops: its context, when
/// it's one this myx's player can load, else just the track. Kept in step with
/// the track on screen, so `resume_source` never plays one context's track out
/// of another.
pub(crate) fn remote_source(context_uri: &str) -> PlaySource {
    let user = context_uri.starts_with("spotify:user:");
    if user && context_uri.ends_with(":collection") {
        return PlaySource::Liked;
    }
    let loadable = ["spotify:playlist:", "spotify:album:", "spotify:artist:"]
        .iter()
        .any(|kind| context_uri.starts_with(kind))
        || (user && context_uri.contains(":playlist:"));
    if loadable {
        PlaySource::Context(context_uri.to_string())
    } else {
        PlaySource::None
    }
}

impl App {
    /// The volume the meter shows: the remote device's in remote mode (`None`
    /// when it can't be set from here), else this myx's.
    pub(crate) fn shown_volume(&self) -> Option<u8> {
        match &self.devices.remote {
            Some(remote) => remote.volume,
            None => Some(self.transport.volume),
        }
    }

    /// Shuffle as the footer shows it: the remote device's, or this myx's.
    pub(crate) fn shown_shuffle(&self) -> bool {
        self.devices
            .remote
            .as_ref()
            .map_or(self.transport.shuffle, |remote| remote.shuffle)
    }

    /// Repeat as the footer shows it: the remote device's, or this myx's.
    pub(crate) fn shown_repeat(&self) -> Repeat {
        self.devices
            .remote
            .as_ref()
            .map_or_else(|| self.svc.engine.repeat_mode(), |remote| remote.repeat)
    }

    /// Whether anything is playing that the Queue view could show: this myx's
    /// own playback, or the remote device's (the Web API queue is the active
    /// device's either way).
    pub(crate) fn playing_somewhere(&self) -> bool {
        self.transport.playback_started || self.devices.remote.is_some()
    }
}

/// Apply what a cluster push, or `GET /me/player`, says about who plays what.
pub(crate) fn apply_snapshot(app: &mut App, snap: Snapshot, meta_tx: &flume::Sender<TrackMeta>) {
    if snap.changed_ms > 0 {
        // Pushes come in order over one socket; this only drops one overtaken
        // on the way, which would flip the mode back for a moment.
        if snap.changed_ms < app.devices.last_change_ms {
            return;
        }
        app.devices.last_change_ms = snap.changed_ms;
    }
    if let Some(devices) = snap.devices {
        app.devices.pushed = devices;
    }
    match snap.holder {
        Holder::Elsewhere(p) => {
            let here = &app.devices.here_id;
            let had_playback = app.transport.playback_started
                || app.devices.active.as_ref().is_some_and(|a| a == here);
            app.devices.active = Some(p.device.id.clone());
            if follows(app.devices.remote.is_some(), p.is_playing, had_playback) {
                follow_remote(app, p, meta_tx);
            }
        }
        Holder::Here => {
            app.devices.active = Some(app.devices.here_id.clone());
            leave_remote(app, false);
        }
        Holder::Nobody => {
            app.devices.active = None;
            leave_remote(app, true);
        }
    }
}

/// Whether another device holding playback takes the screen: when it's
/// playing, when it took playback from this myx (`had_playback`: this myx had
/// something loaded, or was the active device), or when myx already follows a
/// device. A phone left paused an hour ago, still nominally active, doesn't
/// replace the track this myx restored at launch — but once it plays, or
/// anything else on it moves while myx follows it, it does.
pub(crate) fn follows(following: bool, playing_there: bool, had_playback: bool) -> bool {
    following || playing_there || had_playback
}

/// Another device holds playback: drive it, and show what it plays.
fn follow_remote(app: &mut App, p: Playback, meta_tx: &flume::Sender<TrackMeta>) {
    let remote = Remote::of(&p);
    let changed_device = app
        .devices
        .remote
        .as_ref()
        .is_none_or(|r| r.device_id != remote.device_id);
    if changed_device {
        liblog(format!("connect: following {}", remote.name));
        app.status = format!("playing on {} — myx is its remote", remote.name);
        // This myx's player stopped when the other device took over (Spirc's
        // `handle_cluster_update`), so nothing is loaded here any more: the
        // first play press back here has to load, not toggle. Nor is there
        // anything of ours to resume after a dropped connection.
        app.transport.playback_started = false;
        app.transport.resume_after_reconnect = false;
    }
    app.devices.remote = Some(remote);

    let new_track = !p.track_uri.is_empty()
        && app
            .playback
            .now
            .as_ref()
            .is_none_or(|n| n.uri != p.track_uri);
    if new_track {
        let fetching = request_track_meta(app, &p.track_uri, meta_tx);
        // Until the metadata lands, the last track's title stays up (as it
        // does locally), under the new uri so the next push doesn't ask
        // again. With none on screen, or none coming (an episode), the
        // progress still shows.
        if fetching && app.playback.now.is_some() {
            if let Some(n) = app.playback.now.as_mut() {
                n.uri = p.track_uri.clone();
            }
        } else {
            app.playback.now = Some(NowPlaying {
                uri: p.track_uri.clone(),
                title: String::new(),
                artist: String::new(),
                album: String::new(),
                duration_ms: p.duration_ms,
                position_ms: 0,
                position_at: Instant::now(),
                is_playing: p.is_playing,
                cover: None,
            });
        }
    }
    // Another device, or another track, can each mean another context.
    if changed_device || new_track {
        follow_context(app, &p);
    }
    if let Some(n) = app.playback.now.as_mut() {
        n.is_playing = p.is_playing;
        if p.duration_ms > 0 {
            n.duration_ms = p.duration_ms;
        }
    }
    app.playback.set_local_position(p.position_ms, true);
    if let Some(controls) = app.media_controls.as_mut() {
        let progress = Some(MediaPosition(Duration::from_millis(u64::from(
            app.playback.position_ms(),
        ))));
        let _ = controls.set_playback(if p.is_playing {
            MediaPlayback::Playing { progress }
        } else {
            MediaPlayback::Paused { progress }
        });
    }
}

/// Keep the source in step with the remote's context. A track list started
/// from here (a section's tracks, Liked Songs sorted here) has none on
/// Spotify's side and keeps the one myx gave it.
fn follow_context(app: &mut App, p: &Playback) {
    if p.context_uri.is_empty() {
        return;
    }
    let source = remote_source(&p.context_uri);
    let same = match (&source, &app.transport.source) {
        (PlaySource::Context(a), PlaySource::Context(b)) => a == b,
        (PlaySource::Liked, PlaySource::Liked) => true,
        _ => false,
    };
    if matches!(source, PlaySource::Liked) {
        app.transport.source_name = "Liked Songs".to_string();
    } else if !p.context_name.is_empty() {
        app.transport.source_name = p.context_name.clone();
    } else if !same {
        app.transport.source_name.clear();
    }
    if !same {
        app.transport.source = source;
        // The old queue belongs to the old source; the next sync fetches the
        // remote device's.
        app.transport.queue.clear();
        app.transport.queue_uris.clear();
    }
}

/// Back to driving this myx's own player. `stopped`: the remote device went
/// away (closed, asleep, signed out) and nothing plays anywhere; otherwise this
/// myx took over, and librespot's own events carry on from here.
pub(crate) fn leave_remote(app: &mut App, stopped: bool) {
    let Some(remote) = app.devices.remote.take() else {
        return;
    };
    liblog(format!(
        "connect: no longer following {} ({})",
        remote.name,
        if stopped {
            "it stopped"
        } else {
            "playing here"
        }
    ));
    if stopped {
        // Its track stays on screen, paused, and the source with it: the first
        // play press picks it up here, where it left off.
        app.playback.freeze();
        app.status = format!("{} stopped — ␣ plays it here", remote.name);
        if let Some(controls) = app.media_controls.as_mut() {
            let _ = controls.set_playback(MediaPlayback::Paused {
                progress: Some(MediaPosition(Duration::from_millis(u64::from(
                    app.playback.position_ms(),
                )))),
            });
        }
    } else {
        // Shuffle and repeat came with the playback; the volume is the
        // device's own and stays this myx's. Without this, the first play
        // here reapplies myx's last settings over the phone's.
        app.transport.shuffle = remote.shuffle;
        app.svc.engine.adopt_repeat(remote.repeat);
        app.status = "playing here".to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resuming_here_replays_contexts_this_player_can_load() {
        for uri in [
            "spotify:playlist:1",
            "spotify:album:1",
            "spotify:artist:1",
            "spotify:user:me:playlist:1",
        ] {
            assert!(
                matches!(remote_source(uri), PlaySource::Context(ref c) if c == uri),
                "{uri}"
            );
        }
        // Liked Songs is Liked Songs, as if it had been started here.
        assert!(matches!(
            remote_source("spotify:user:me:collection"),
            PlaySource::Liked
        ));
        // A station, a bare track list, nothing: just the track.
        for uri in ["spotify:station:track:1", "", "spotify:track:1"] {
            assert!(matches!(remote_source(uri), PlaySource::None), "{uri}");
        }
    }

    #[test]
    fn a_paused_device_elsewhere_takes_the_screen_only_from_a_myx_that_had_playback() {
        // (following, playing there, had playback)
        assert!(follows(false, true, false), "it's playing");
        assert!(follows(false, false, true), "it took playback from here");
        assert!(follows(true, false, false), "already following: it paused");
        assert!(
            !follows(false, false, false),
            "a phone paused an hour ago, at launch"
        );
    }

    #[test]
    fn a_device_without_a_name_still_has_one_on_screen() {
        assert_eq!(device_label("Pixel"), "Pixel");
        assert_eq!(device_label("  "), "another device");
    }
}
