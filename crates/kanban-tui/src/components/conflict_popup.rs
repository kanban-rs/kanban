use crate::app::App;
use crate::components::render_popup_with_block;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

pub fn render_conflict_resolution_popup(app: &App, frame: &mut Frame) {
    let inner = render_popup_with_block(
        frame,
        "File Conflict Detected",
        70,
        40,
        app.accent_styles().focused,
    );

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
    .style(Style::default().fg(Color::Yellow));
    frame.render_widget(message, chunks[0]);

    let options = vec![
        Line::from(Span::styled(
            "(O)verwrite",
            Style::default().fg(Color::Cyan),
        )),
        Line::from(Span::styled(
            "  Keep your changes and overwrite the file",
            app.text_styles().secondary,
        )),
        Line::from(""),
        Line::from(Span::styled(
            "(T)ake theirs",
            Style::default().fg(Color::Cyan),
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
    let inner = render_popup_with_block(
        frame,
        "External File Change Detected",
        70,
        40,
        app.accent_styles().focused,
    );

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
    .style(Style::default().fg(Color::Yellow));
    frame.render_widget(message, chunks[0]);

    let options = vec![
        Line::from(Span::styled("(R)eload", Style::default().fg(Color::Cyan))),
        Line::from(Span::styled(
            "  Discard your changes and reload the file",
            app.text_styles().secondary,
        )),
        Line::from(""),
        Line::from(Span::styled("(K)eep", Style::default().fg(Color::Cyan))),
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
