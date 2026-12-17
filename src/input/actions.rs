//! Input while the actions menu overlay is open, plus the clipboard escape
//! hatch its "copy link" entries use.

use crate::*;

/// Handle input while the actions menu is open.
pub(crate) fn handle_action_key(
    app: &mut App,
    code: KeyCode,
    mods: KeyModifiers,
    chans: &UiChannels,
) {
    if app
        .view
        .actions
        .as_ref()
        .is_some_and(|m| m.naming.is_some())
    {
        handle_name_key(app, code, mods, chans);
        return;
    }
    match code {
        KeyCode::Esc | KeyCode::Char('a') => {
            app.view.actions = None;
            app.status.clear();
            return;
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if let Some(m) = app.view.actions.as_mut() {
                m.selected = m.selected.saturating_sub(1);
            }
            return;
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if let Some(m) = app.view.actions.as_mut() {
                m.selected = (m.selected + 1).min(m.items.len().saturating_sub(1));
            }
            return;
        }
        KeyCode::Enter => {}
        _ => return,
    }

    // Enter: act on the selected entry.
    let kind = app
        .view
        .actions
        .as_ref()
        .and_then(|m| m.items.get(m.selected))
        .map(|i| i.kind.clone());
    let Some(kind) = kind else { return };
    match kind {
        ActionKind::AddToPlaylistMenu { track_uri } => {
            app.view.actions = Some(playlist_picker(&app.browse.library.playlists, &track_uri));
        }
        ActionKind::NewPlaylist { track_uri } => {
            if let Some(m) = app.view.actions.as_mut() {
                m.naming = Some(NamePrompt::new(track_uri));
            }
        }
        ActionKind::Play { uri, name } => {
            // Previously called engine.play_context directly, leaving
            // source/source_name stale: PLAYING FROM showed the wrong context
            // and resume-on-launch replayed the previous one.
            let shuffle = app.transport.shuffle;
            app.play_context_row(uri, name, shuffle);
            app.view.actions = None;
        }
        ActionKind::Open { uri, name } => {
            app.status = format!("loading {name}…");
            spawn_detail_fetch(
                app.svc.webapi.clone(),
                app.svc.engine.session(),
                uri,
                name,
                chans.detail.clone(),
            );
            app.view.actions = None;
        }
        ActionKind::CopyLink { uri } => {
            app.status = if copy_to_clipboard(&uri_to_url(&uri)) {
                "link copied".to_string()
            } else {
                "clipboard unavailable".to_string()
            };
            app.view.actions = None;
        }
        other => {
            spawn_action(app.svc.webapi.clone(), other, chans.astatus.clone());
            app.view.actions = None;
        }
    }
}

/// The "Add to playlist" list: "+ New playlist…", then the library's playlists.
pub(crate) fn playlist_picker(playlists: &[LibItem], track_uri: &str) -> ActionMenu {
    let new = ActionItem {
        label: "+ New playlist…".to_string(),
        kind: ActionKind::NewPlaylist {
            track_uri: track_uri.to_string(),
        },
    };
    let existing = playlists.iter().filter_map(|p| {
        let id = p.uri.rsplit(':').next()?.to_string();
        Some(ActionItem {
            label: p.name.clone(),
            kind: ActionKind::AddToPlaylist {
                playlist_id: id,
                track_uri: track_uri.to_string(),
            },
        })
    });
    ActionMenu {
        title: "Add to playlist".to_string(),
        items: std::iter::once(new).chain(existing).collect(),
        ..Default::default()
    }
}

/// Keys while naming a new playlist: Enter creates, Esc goes back.
fn handle_name_key(app: &mut App, code: KeyCode, mods: KeyModifiers, chans: &UiChannels) {
    let Some(menu) = app.view.actions.as_mut() else {
        return;
    };
    let Some(prompt) = menu.naming.as_mut() else {
        return;
    };
    match code {
        KeyCode::Esc => menu.naming = None,
        KeyCode::Enter => {
            let name = prompt.name().trim().to_string();
            if name.is_empty() {
                app.status = "type a name for the playlist".to_string();
                return;
            }
            let track_uri = prompt.track_uri.clone();
            app.view.actions = None;
            app.status = format!("creating \u{201c}{name}\u{201d}\u{2026}");
            spawn_create_playlist(
                app.svc.webapi.clone(),
                name,
                track_uri,
                chans.lib.clone(),
                chans.astatus.clone(),
            );
        }
        KeyCode::Char('u') if mods.contains(KeyModifiers::CONTROL) => {
            prompt.input = Default::default();
        }
        _ => {
            prompt
                .input
                .input(crossterm::event::KeyEvent::new(code, mods));
        }
    }
}

/// Copy text to the system clipboard via whatever tool is available.
pub(crate) fn copy_to_clipboard(text: &str) -> bool {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let candidates: [(&str, &[&str]); 4] = [
        ("wl-copy", &[]),
        ("xclip", &["-selection", "clipboard"]),
        ("xsel", &["-b", "-i"]),
        ("pbcopy", &[]),
    ];
    for (cmd, args) in candidates {
        if let Ok(mut child) = Command::new(cmd)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut sin) = child.stdin.take() {
                let _ = sin.write_all(text.as_bytes());
            }
            let _ = child.wait();
            return true;
        }
    }
    false
}
