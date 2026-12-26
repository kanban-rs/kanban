use crate::app::{App, AppMode};
use crate::theme::{TextStyles, ThemeToken};
use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render_footer(app: &App, frame: &mut Frame, area: Rect) {
    let theme = app.theme();
    if let Some(search) = app
        .filter
        .active_search()
        .filter(|_| app.mode != AppMode::Search)
    {
        let search_text = format!("/{}", search.query());
        let help_text = "j/k: navigate | ESC: clear";

        let available_width = area.width.saturating_sub(4);
        let help_len = help_text.len() as u16;
        let search_len = search_text.len() as u16;

        let padding = if available_width > search_len + help_len + 1 {
            available_width
                .saturating_sub(search_len)
                .saturating_sub(help_len)
        } else {
            1
        };

        let footer_line = Line::from(vec![
            Span::styled(search_text, theme.style(ThemeToken::HighlightText)),
            Span::styled(
                format!("{:width$}", "", width = padding as usize),
                app.text_styles().secondary,
            ),
            Span::styled(help_text, app.text_styles().secondary),
        ]);

        let help = Paragraph::new(footer_line).block(Block::default().borders(Borders::ALL));
        frame.render_widget(help, area);
        return;
    }

    if app.mode == AppMode::Search {
        let query = app.filter.active_search().map(|s| s.query()).unwrap_or("");
        let search_text = format!("/{query}");
        let help_text = "ESC: clear | Enter: apply";

        let available_width = area.width.saturating_sub(4);
        let help_len = help_text.len() as u16;
        let search_len = search_text.len() as u16;

        let padding = if available_width > search_len + help_len + 1 {
            available_width
                .saturating_sub(search_len)
                .saturating_sub(help_len)
        } else {
            1
        };

        let footer_line = Line::from(vec![
            Span::styled(search_text, theme.style(ThemeToken::NormalText)),
            Span::styled(
                format!("{:width$}", "", width = padding as usize),
                app.text_styles().secondary,
            ),
            Span::styled(help_text, app.text_styles().secondary),
        ]);

        let help = Paragraph::new(footer_line).block(Block::default().borders(Borders::ALL));
        frame.render_widget(help, area);
        return;
    }

    let selection_prefix = if app.multi_select.selection_mode_active {
        format!(
            "-- SELECT ({}) -- | ",
            app.multi_select.selected_cards.len()
        )
    } else if !app.multi_select.selected_cards.is_empty() {
        format!("({} selected) | ", app.multi_select.selected_cards.len())
    } else {
        String::new()
    };

    let error_badge: String = {
        let (unread_count,) = app.with_error_log(|log| (log.unread_count,));
        if unread_count > 0 {
            format!("  [!] {} new  F12: diagnostics", unread_count)
        } else {
            String::new()
        }
    };

    let text_styles = app.text_styles();
    let mut spans: Vec<Span<'static>> = Vec::new();
    if !selection_prefix.is_empty() {
        spans.push(Span::styled(selection_prefix, text_styles.secondary));
    }
    spans.extend(footer_keybinding_spans(app, text_styles));
    if let AppMode::SprintDetail = app.mode {
        let component = match app.sprint_view.panel {
            crate::app::SprintTaskPanel::Uncompleted => &app.sprint_view.uncompleted_component,
            crate::app::SprintTaskPanel::Completed => &app.sprint_view.completed_component,
        };
        spans.push(Span::styled(
            format!(" | {}", component.help_text()),
            text_styles.secondary,
        ));
    }
    if !error_badge.is_empty() {
        spans.push(Span::styled(error_badge, text_styles.secondary));
    }

    // The border keeps the built-in de-emphasized style: a Paragraph's
    // widget style would leak onto the border cells (ratatui patches the
    // whole area before rendering the block), and configured text colors
    // must not reach chrome.
    let help = Paragraph::new(Line::from(spans)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(crate::theme::default_text_styles().secondary),
    );
    frame.render_widget(help, area);
}

/// The footer's shortcut list for the active context, with `panel N` focus
/// hints filtered out (issue #361): panel numbers already show as `[1]`/`[2]`
/// in the panel titles, and the keys still work and appear in the `?` help.
///
/// The key renders in the primary text style and its description in the
/// secondary one, so the actionable hint stays readable when the two are
/// configured to different colors.
fn footer_keybinding_spans(app: &App, text_styles: TextStyles) -> Vec<Span<'static>> {
    use crate::keybindings::{KeybindingAction, KeybindingRegistry};

    let provider = KeybindingRegistry::get_provider(app);
    let mut spans = Vec::new();
    for (idx, b) in provider
        .get_context()
        .bindings
        .iter()
        .filter(|b| !matches!(b.action, KeybindingAction::FocusPanel(_)))
        .enumerate()
    {
        if idx > 0 {
            spans.push(Span::styled(" | ", text_styles.secondary));
        }
        spans.push(Span::styled(b.key.to_string(), text_styles.normal));
        spans.push(Span::styled(
            format!(": {}", b.short_description),
            text_styles.secondary,
        ));
    }
    spans
}
