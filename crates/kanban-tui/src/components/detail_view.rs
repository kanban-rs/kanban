use crate::theme::{default_accent_styles, AccentStyles, TextStyles};
use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders},
};

pub struct FieldSectionConfig<'a> {
    pub title: &'a str,
    pub focused_title: &'a str,
    pub is_focused: bool,
    accent: AccentStyles,
}

impl<'a> FieldSectionConfig<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            focused_title: title,
            is_focused: false,
            accent: default_accent_styles(),
        }
    }

    /// Sets the accent styles used for the focused/unfocused border. Defaults
    /// to [`default_accent_styles`]; render boundaries with an `&App` in scope
    /// pass `app.accent_styles()` so configured colors apply.
    pub fn with_accent(mut self, accent: AccentStyles) -> Self {
        self.accent = accent;
        self
    }

    pub fn with_focus_indicator(mut self, focused_title: &'a str) -> Self {
        self.focused_title = focused_title;
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.is_focused = focused;
        self
    }

    pub fn border_style(&self) -> Style {
        if self.is_focused {
            self.accent.focused
        } else {
            self.accent.unfocused
        }
    }

    pub fn title_text(&self) -> &str {
        if self.is_focused {
            self.focused_title
        } else {
            self.title
        }
    }

    pub fn block(&'a self) -> Block<'a> {
        Block::default()
            .title(self.title_text())
            .borders(Borders::ALL)
            .border_style(self.border_style())
    }
}

pub fn metadata_line<'a>(
    label: &'a str,
    value: impl Into<String>,
    text_styles: TextStyles,
) -> Line<'a> {
    Line::from(vec![
        Span::styled(format!("{}: ", label), text_styles.secondary),
        Span::styled(value.into(), text_styles.normal),
    ])
}

pub fn metadata_line_styled<'a>(
    label: &'a str,
    value: impl Into<String>,
    style: Style,
    text_styles: TextStyles,
) -> Line<'a> {
    Line::from(vec![
        Span::styled(format!("{}: ", label), text_styles.secondary),
        Span::styled(value.into(), style),
    ])
}

pub fn metadata_line_selectable<'a>(
    label: &'a str,
    value: impl Into<String>,
    selected: bool,
    highlight_bg: Color,
    text_styles: TextStyles,
) -> Line<'a> {
    if selected {
        Line::from(vec![
            Span::styled(
                format!("{}: ", label),
                text_styles.secondary.bg(highlight_bg),
            ),
            Span::styled(value.into(), text_styles.normal.bg(highlight_bg)),
        ])
    } else {
        metadata_line(label, value, text_styles)
    }
}

pub fn metadata_line_multi<'a>(
    parts: Vec<(&'a str, String, Style)>,
    text_styles: TextStyles,
) -> Line<'a> {
    let mut spans = Vec::new();
    for (i, (label, value, style)) in parts.into_iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled(format!("{}: ", label), text_styles.secondary));
        spans.push(Span::styled(value, style));
    }
    Line::from(spans)
}
