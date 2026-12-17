//! The context actions overlay: what an entry does and what's on the menu.

/// What an action-menu entry does when activated.
#[derive(Clone)]
pub(crate) enum ActionKind {
    ToggleLike {
        id: String,
        saved: bool,
    },
    Queue {
        uri: String,
    },
    AddToPlaylistMenu {
        track_uri: String,
    },
    AddToPlaylist {
        playlist_id: String,
        track_uri: String,
    },
    /// "+ New playlist…": asks for a name, then creates it with the track.
    NewPlaylist {
        track_uri: String,
    },
    ToggleFollowArtist {
        id: String,
        following: bool,
    },
    ToggleSaveAlbum {
        id: String,
        saved: bool,
    },
    FollowPlaylist {
        id: String,
    },
    Play {
        uri: String,
        /// Carried so the play path can set `source_name` — without it the
        /// Queue view's PLAYING FROM header and the persisted resume source
        /// go stale.
        name: String,
    },
    Open {
        uri: String,
        name: String,
    },
    CopyLink {
        uri: String,
    },
}

pub(crate) struct ActionItem {
    pub(crate) label: String,
    pub(crate) kind: ActionKind,
}

#[derive(Default)]
pub(crate) struct ActionMenu {
    pub(crate) title: String,
    pub(crate) items: Vec<ActionItem>,
    pub(crate) selected: usize,
    /// Set while asking for a new playlist's name.
    pub(crate) naming: Option<NamePrompt>,
}

impl ActionMenu {
    pub(crate) fn rows(&self) -> u16 {
        if self.naming.is_some() {
            NamePrompt::ROWS
        } else {
            self.items.len() as u16
        }
    }
}

/// The name prompt behind "+ New playlist…".
pub(crate) struct NamePrompt {
    pub(crate) track_uri: String,
    pub(crate) input: tui_textarea::TextArea<'static>,
}

impl NamePrompt {
    /// Title, gap, name, gap, hint.
    pub(crate) const ROWS: u16 = 5;

    pub(crate) fn new(track_uri: String) -> Self {
        Self {
            track_uri,
            input: Default::default(),
        }
    }

    /// The typed name (first line only, so a pasted newline is dropped).
    pub(crate) fn name(&self) -> &str {
        self.input.lines().first().map_or("", String::as_str)
    }
}
