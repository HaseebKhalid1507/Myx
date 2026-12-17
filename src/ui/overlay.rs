//! Things drawn on top of everything else: the actions menu and the
//! startup loading screen.

use super::*;
use crate::*;

/// Context actions menu — a centered overlay list.
pub(crate) fn render_actions_overlay(f: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let Some(menu) = &app.view.actions else {
        return;
    };
    // Never bigger than the screen: a clamp to `height - 2` panicked (min >
    // max) on a terminal under 8 rows.
    let w = (area.width / 2).clamp(28, 52).min(area.width);
    let h = (menu.rows() + 4)
        .max(6)
        .min(area.height.saturating_sub(2).max(1))
        .min(area.height);
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    let rect = Rect {
        x,
        y,
        width: w,
        height: h,
    };

    f.render_widget(Clear, rect);
    f.render_widget(Block::default().style(theme.element()), rect);
    let inner = rect.inner(Margin::new(2, 1));
    let max = inner.width as usize;
    if let Some(prompt) = &menu.naming {
        let (before, after) = split_at_cursor(prompt.name(), prompt.input.cursor().1);
        let lines = vec![
            Line::from(Span::styled("New playlist", theme.heading())),
            Line::raw(""),
            Line::from(vec![
                Span::styled("name: ", theme.heading()),
                Span::styled(
                    format!("{before}▏{after}"),
                    Style::default().fg(theme.text.into()),
                ),
            ]),
            Line::raw(""),
            Line::from(Span::styled(
                truncate("Enter create · Esc back", max),
                theme.muted(),
            )),
        ];
        f.render_widget(Paragraph::new(lines), inner);
        force_area(f, rect);
        return;
    }
    let mut lines = vec![
        Line::from(Span::styled(truncate(&menu.title, max), theme.heading())),
        Line::raw(""),
    ];
    for (i, it) in menu
        .items
        .iter()
        .take(inner.height.saturating_sub(2) as usize)
        .enumerate()
    {
        let room = max.saturating_sub(2);
        let (marker, style) = if i == menu.selected {
            (
                Span::styled("› ", Style::default().fg(theme.primary.into())),
                Style::default()
                    .fg(theme.text.into())
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            (Span::raw("  "), theme.muted())
        };
        let mut spans = vec![marker];
        // Colour the + so "New playlist…" doesn't read as a playlist name.
        match (&it.kind, it.label.strip_prefix('+')) {
            (ActionKind::NewPlaylist { .. }, Some(rest)) => {
                spans.push(Span::styled("+", theme.heading()));
                spans.push(Span::styled(truncate(rest, room.saturating_sub(1)), style));
            }
            _ => spans.push(Span::styled(truncate(&it.label, room), style)),
        }
        lines.push(Line::from(spans));
    }
    f.render_widget(Paragraph::new(lines), inner);
    force_area(f, rect);
}

pub(crate) const SPINNER: [&str; 8] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧"];

/// The startup screen: wordmark, spinner, and what we're waiting on.
pub(crate) fn render_loading(f: &mut Frame, label: &str, frame: usize) {
    let theme = startup_theme();
    let area = f.area();
    f.render_widget(Block::default().style(theme.panel()), area);

    let top = area.y + area.height.saturating_sub(3) / 2;
    let row = |dy: u16| Rect {
        x: area.x,
        y: top.saturating_add(dy).min(area.bottom().saturating_sub(1)),
        width: area.width,
        height: 1,
    };

    let mark: Vec<Span> = gradient_line("\u{FF2D}\u{FF39}\u{FF38}", &[theme.primary, theme.accent])
        .into_iter()
        .map(|mut sp| {
            sp.style = sp.style.add_modifier(Modifier::BOLD);
            sp
        })
        .collect();
    f.render_widget(
        Paragraph::new(Line::from(mark)).alignment(Alignment::Center),
        row(0),
    );
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(SPINNER[frame % SPINNER.len()], theme.heading()),
            Span::styled(format!("  {label}…"), theme.muted()),
        ]))
        .alignment(Alignment::Center),
        row(2),
    );
}
