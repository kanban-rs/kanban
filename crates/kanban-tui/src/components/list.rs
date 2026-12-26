use crate::theme::{active_item, TextStyles};
use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
};

pub struct ListItemConfig {
    pub is_selected: bool,
    pub is_focused: bool,
    pub is_active: bool,
    pub is_multi_selected: bool,
    pub highlight_bg: Color,
    pub text_styles: TextStyles,
}

impl ListItemConfig {
    pub fn new(highlight_bg: Color, text_styles: TextStyles) -> Self {
        Self {
            is_selected: false,
            is_focused: false,
            is_active: false,
            is_multi_selected: false,
            highlight_bg,
            text_styles,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.is_selected = selected;
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.is_focused = focused;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.is_active = active;
        self
    }

    pub fn multi_selected(mut self, multi_selected: bool) -> Self {
        self.is_multi_selected = multi_selected;
        self
    }

    pub fn item_style(&self) -> Style {
        let mut style = self.text_styles.normal;

        if self.is_active {
            style = active_item();
        }

        if self.is_selected && self.is_focused {
            style = style.bg(self.highlight_bg);
        }

        style
    }

    pub fn item_prefix(&self) -> &'static str {
        if self.is_active {
            "● "
        } else if self.is_multi_selected {
            "► "
        } else {
            "  "
        }
    }
}

pub fn styled_list_item(text: impl Into<String>, config: &ListItemConfig) -> Line<'static> {
    let prefix = config.item_prefix();
    let style = config.item_style();
    Line::from(Span::styled(format!("{}{}", prefix, text.into()), style))
}
