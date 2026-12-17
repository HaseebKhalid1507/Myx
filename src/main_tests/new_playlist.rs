//! "+ New playlist…" in the Add to playlist picker.
//!
//! Needs `--features test-support` (CI's `--all-features` has it).

#![cfg(feature = "test-support")]

use super::sizes::{chans, test_app};
use crate::*;

const TRACK: &str = "spotify:track:abc";

fn press(app: &mut App, code: KeyCode) {
    handle_key(app, code, KeyModifiers::empty(), &chans());
}

fn type_str(app: &mut App, s: &str) {
    for c in s.chars() {
        press(app, KeyCode::Char(c));
    }
}

/// An app with the picker open on `TRACK` and two playlists in the library.
fn picker_app() -> App {
    let mut app = test_app();
    app.browse.library.playlists = vec![
        LibItem::ctx(
            "Road trip".into(),
            String::new(),
            "spotify:playlist:p1".into(),
        ),
        LibItem::ctx("Focus".into(), String::new(), "spotify:playlist:p2".into()),
    ];
    app.view.actions = Some(ActionMenu {
        title: "x".into(),
        items: vec![ActionItem {
            label: "≡  Add to Playlist…".into(),
            kind: ActionKind::AddToPlaylistMenu {
                track_uri: TRACK.into(),
            },
        }],
        ..Default::default()
    });
    press(&mut app, KeyCode::Enter);
    app
}

fn labels(app: &App) -> Vec<String> {
    app.view
        .actions
        .as_ref()
        .unwrap()
        .items
        .iter()
        .map(|i| i.label.clone())
        .collect()
}

fn naming(app: &App) -> Option<&NamePrompt> {
    app.view.actions.as_ref()?.naming.as_ref()
}

#[test]
fn new_playlist_comes_first_then_the_library_playlists() {
    let app = picker_app();
    assert_eq!(
        labels(&app),
        ["+ New playlist…", "Road trip", "Focus"].map(String::from)
    );
}

#[test]
fn an_empty_library_still_offers_new_playlist() {
    let menu = playlist_picker(&[], TRACK);
    assert_eq!(menu.items.len(), 1);
    assert!(matches!(
        &menu.items[0].kind,
        ActionKind::NewPlaylist { track_uri } if track_uri == TRACK
    ));
}

#[test]
fn picking_it_asks_for_a_name_for_that_track() {
    let mut app = picker_app();
    press(&mut app, KeyCode::Enter);
    let prompt = naming(&app).expect("name prompt open");
    assert_eq!(prompt.track_uri, TRACK);
    assert_eq!(prompt.name(), "");
}

#[test]
fn menu_keys_type_into_the_name_instead() {
    // j, k and a move and close the menu; while naming they're letters.
    let mut app = picker_app();
    press(&mut app, KeyCode::Enter);
    type_str(&mut app, "jak");
    assert_eq!(naming(&app).unwrap().name(), "jak");
    assert!(app.view.actions.is_some());
    press(&mut app, KeyCode::Backspace);
    assert_eq!(naming(&app).unwrap().name(), "ja");
}

#[test]
fn ctrl_u_clears_the_name() {
    let mut app = picker_app();
    press(&mut app, KeyCode::Enter);
    type_str(&mut app, "lofi");
    handle_key(
        &mut app,
        KeyCode::Char('u'),
        KeyModifiers::CONTROL,
        &chans(),
    );
    assert_eq!(naming(&app).unwrap().name(), "");
}

#[test]
fn esc_goes_back_to_the_list_not_out_of_the_menu() {
    let mut app = picker_app();
    press(&mut app, KeyCode::Enter);
    type_str(&mut app, "lofi");
    press(&mut app, KeyCode::Esc);
    assert!(naming(&app).is_none());
    assert_eq!(labels(&app).len(), 3);
    // A second Esc closes the menu as always.
    press(&mut app, KeyCode::Esc);
    assert!(app.view.actions.is_none());
}

#[test]
fn a_blank_name_creates_nothing() {
    let mut app = picker_app();
    press(&mut app, KeyCode::Enter);
    type_str(&mut app, "   ");
    press(&mut app, KeyCode::Enter);
    assert!(naming(&app).is_some(), "still asking");
    assert_eq!(app.status, "type a name for the playlist");
}

#[tokio::test(flavor = "multi_thread")]
async fn enter_creates_it_and_closes_the_menu() {
    let mut app = picker_app();
    press(&mut app, KeyCode::Enter);
    type_str(&mut app, "  new genre ");
    let (tx, rx) = flume::unbounded();
    let mut ch = chans();
    ch.astatus = tx;
    handle_key(&mut app, KeyCode::Enter, KeyModifiers::empty(), &ch);
    assert!(app.view.actions.is_none());
    assert_eq!(app.status, "creating \u{201c}new genre\u{201d}\u{2026}");
    // The test app is offline, so nothing is created.
    let msg = rx.recv_async().await.unwrap();
    assert_eq!(msg, "not authorized");
}

#[test]
fn the_id_comes_from_the_create_response() {
    let v = serde_json::json!({ "id": "37i9", "uri": "spotify:playlist:37i9" });
    assert_eq!(created_playlist_id(&v).as_deref(), Some("37i9"));
    let only_uri = serde_json::json!({ "uri": "spotify:playlist:xyz" });
    assert_eq!(created_playlist_id(&only_uri).as_deref(), Some("xyz"));
    assert_eq!(created_playlist_id(&serde_json::json!({})), None);
}

#[test]
fn the_prompt_draws_at_every_size() {
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;
    let mut app = picker_app();
    press(&mut app, KeyCode::Enter);
    type_str(
        &mut app,
        "a long name for a playlist of brand new genre finds",
    );
    for (w, h) in [(20, 5), (40, 8), (80, 24), (200, 60)] {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| crate::ui::render_actions_overlay(f, &app, TOKYONIGHT, f.area()))
            .unwrap();
    }
    let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
    term.draw(|f| crate::ui::render_actions_overlay(f, &app, TOKYONIGHT, f.area()))
        .unwrap();
    let screen: String = term
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(screen.contains("New playlist"));
    assert!(screen.contains("name: a long"));
}

#[test]
fn the_name_prompt_is_its_own_size_not_the_lists() {
    let mut app = test_app();
    app.browse.library.playlists = (0..30)
        .map(|i| {
            LibItem::ctx(
                format!("p{i}"),
                String::new(),
                format!("spotify:playlist:{i}"),
            )
        })
        .collect();
    app.view.actions = Some(playlist_picker(&app.browse.library.playlists, TRACK));
    assert_eq!(app.view.actions.as_ref().unwrap().rows(), 31);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.view.actions.as_ref().unwrap().rows(), NamePrompt::ROWS);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.view.actions.as_ref().unwrap().rows(), 31);
}

#[test]
fn the_plus_sits_one_space_from_the_label_in_the_heading_colour() {
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;
    let mut app = test_app();
    app.view.actions = Some(playlist_picker(&[], TRACK));
    let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
    term.draw(|f| crate::ui::render_actions_overlay(f, &app, TOKYONIGHT, f.area()))
        .unwrap();
    let buf = term.backend().buffer();
    let row = (0..buf.area.height)
        .find(|&y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
                .contains("+ New playlist…")
        })
        .expect("label drawn with one space after the +");
    let plus = (0..buf.area.width)
        .find(|&x| buf[(x, row)].symbol() == "+")
        .unwrap();
    assert_eq!(buf[(plus, row)].fg, TOKYONIGHT.heading().fg.unwrap());
}
