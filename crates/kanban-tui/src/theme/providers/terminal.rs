use crate::theme::mode::ThemeMode;
use crate::theme::provider::ThemeProvider;

/// Best-effort detection from the terminal's `COLORFGBG` environment variable.
/// Returns `None` when the variable is unset or its background cannot be
/// judged, so the resolver falls through.
pub struct TerminalProvider;

impl ThemeProvider for TerminalProvider {
    fn name(&self) -> &'static str {
        "terminal"
    }

    fn detect(&self) -> Option<ThemeMode> {
        std::env::var("COLORFGBG")
            .ok()
            .and_then(|value| parse_colorfgbg(&value))
    }

    fn priority(&self) -> u8 {
        50
    }
}

/// Parse a `COLORFGBG` value (`fg;bg` or `fg:bg`). The trailing field is the
/// background; a 6-digit hex RGB is judged by relative luminance. Index-only
/// values are inconclusive (`None`) because the terminal palette is unknown.
pub fn parse_colorfgbg(value: &str) -> Option<ThemeMode> {
    let background = value.split([';', ':']).next_back()?.trim();
    if background.len() != 6 || !background.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let rgb = u32::from_str_radix(background, 16).ok()?;
    let r = ((rgb >> 16) & 0xFF) as f32;
    let g = ((rgb >> 8) & 0xFF) as f32;
    let b = (rgb & 0xFF) as f32;
    let luminance = 0.299 * r + 0.587 * g + 0.114 * b;
    Some(if luminance < 128.0 {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_colorfgbg_judges_dark_and_light_backgrounds() {
        assert_eq!(parse_colorfgbg("255;000000"), Some(ThemeMode::Dark));
        assert_eq!(parse_colorfgbg("0;FFFFFF"), Some(ThemeMode::Light));
    }

    #[test]
    fn test_parse_colorfgbg_accepts_colon_separator() {
        assert_eq!(parse_colorfgbg("15:1a1a1a"), Some(ThemeMode::Dark));
    }

    #[test]
    fn test_parse_colorfgbg_is_inconclusive_for_indices_and_junk() {
        assert_eq!(parse_colorfgbg("7;0"), None);
        assert_eq!(parse_colorfgbg(""), None);
        assert_eq!(parse_colorfgbg("not-a-color"), None);
    }
}
