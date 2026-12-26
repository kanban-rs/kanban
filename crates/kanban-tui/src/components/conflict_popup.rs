use crate::app::App;
use crate::components::centered_rect;
use crate::theme::ThemeToken;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn render_conflict_resolution_popup(app: &App, frame: &mut Frame) {
    let theme = app.theme();
    let area = centered_rect(70, 40, frame.area());
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title("File Conflict Detected")
        .borders(Borders::ALL)
        .style(Style::default().bg(theme.color(ThemeToken::PopupBg)));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(4),
            Constraint::Min(0),
        ])
        .split(inner);

    let message = Paragraph::new(
        "The file was modified by another instance.\nChoose how to resolve this conflict:",
    )
    .style(theme.style(ThemeToken::HighlightText));
    frame.render_widget(message, chunks[0]);

    let options = vec![
        Line::from(Span::styled(
            "(O)verwrite",
            theme.style(ThemeToken::FieldLabel),
        )),
        Line::from(Span::styled(
            "  Keep your changes and overwrite the file",
            app.text_styles().secondary,
        )),
        Line::from(""),
        Line::from(Span::styled(
            "(T)ake theirs",
            theme.style(ThemeToken::FieldLabel),
        )),
        Line::from(Span::styled(
            "  Discard your changes and reload the file",
            app.text_styles().secondary,
        )),
    ];
    let options_para = Paragraph::new(options);
    frame.render_widget(options_para, chunks[1]);

    let instructions = Paragraph::new("Press O or T to choose, ESC to retry later")
        .style(app.text_styles().secondary);
    frame.render_widget(instructions, chunks[2]);
}

pub fn render_external_change_detected_popup(app: &App, frame: &mut Frame) {
    let theme = app.theme();
    let area = centered_rect(70, 40, frame.area());
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title("External File Change Detected")
        .borders(Borders::ALL)
        .style(Style::default().bg(theme.color(ThemeToken::PopupBg)));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(4),
            Constraint::Min(0),
        ])
        .split(inner);

    let message = Paragraph::new(
        "The file was modified by another instance.\nYou have unsaved changes. Choose an action:",
    )
    .style(theme.style(ThemeToken::HighlightText));
    frame.render_widget(message, chunks[0]);

    let options = vec![
        Line::from(Span::styled(
            "(R)eload",
            theme.style(ThemeToken::FieldLabel),
        )),
        Line::from(Span::styled(
            "  Discard your changes and reload the file",
            app.text_styles().secondary,
        )),
        Line::from(""),
        Line::from(Span::styled("(K)eep", theme.style(ThemeToken::FieldLabel))),
        Line::from(Span::styled(
            "  Continue with your changes (save will overwrite)",
            app.text_styles().secondary,
        )),
    ];
    let options_para = Paragraph::new(options);
    frame.render_widget(options_para, chunks[1]);

    let instructions = Paragraph::new("Press R or K to choose, ESC to continue")
        .style(app.text_styles().secondary);
    frame.render_widget(instructions, chunks[2]);
}
