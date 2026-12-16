//! Breadcrumbs widget showing the jq-style path to the focused node.

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::core::model::Node;
use crate::tui::theme::Theme;

pub fn render(
    f: &mut Frame,
    area: Rect,
    theme: &Theme,
    node: Option<&Node>,
    store: Option<&crate::core::store::Store>,
) {
    let full_path = node
        .zip(store)
        .and_then(|(n, s)| s.get_path(n.id).ok())
        .unwrap_or_default();
    let max_width = (area.width as usize).saturating_sub(8).max(16);
    let display = if full_path.is_empty() {
        ".".to_string()
    } else {
        truncate(&full_path, max_width)
    };
    let line = Line::from(vec![
        Span::styled(
            " Path ",
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("› ", Style::default().add_modifier(Modifier::DIM)),
        Span::styled(display, theme.primary_style()),
    ]);
    f.render_widget(Paragraph::new(line).style(theme.base_style()), area);
}

fn truncate(path: &str, max: usize) -> String {
    super::text::truncate(path, max)
}
