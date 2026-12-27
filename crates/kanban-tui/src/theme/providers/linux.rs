use crate::theme::mode::ThemeMode;
use crate::theme::provider::ThemeProvider;

/// Best-effort read of the GNOME/GSettings `color-scheme` key
/// (`org.gnome.desktop.interface`). `prefer-dark`/`prefer-light` are honored;
/// `default` (follow the rest of the system) and any failure defer, since
/// there is no universal Linux dark/light switch.
pub struct LinuxProvider;

impl ThemeProvider for LinuxProvider {
    fn name(&self) -> &'static str {
        "linux"
    }

    fn detect(&self) -> Option<ThemeMode> {
        let output = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "color-scheme"])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        parse_color_scheme(&String::from_utf8_lossy(&output.stdout))
    }

    fn priority(&self) -> u8 {
        40
    }
}

/// Parse a `gsettings get ... color-scheme` value. The output is a quoted
/// string (`'prefer-dark'`). `prefer-dark`/`dark` are dark, `prefer-light`/
/// `light` are light; `default` and anything unrecognized defer (`None`).
pub fn parse_color_scheme(value: &str) -> Option<ThemeMode> {
    let scheme = value.trim().trim_matches('\'').to_lowercase();
    match scheme.as_str() {
        "prefer-dark" | "dark" => Some(ThemeMode::Dark),
        "prefer-light" | "light" => Some(ThemeMode::Light),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_color_scheme_prefer_dark_is_dark() {
        assert_eq!(parse_color_scheme("'prefer-dark'\n"), Some(ThemeMode::Dark));
    }

    #[test]
    fn test_parse_color_scheme_prefer_light_is_light() {
        assert_eq!(
            parse_color_scheme("'prefer-light'\n"),
            Some(ThemeMode::Light)
        );
    }

    #[test]
    fn test_parse_color_scheme_default_and_junk_defer() {
        assert_eq!(parse_color_scheme("'default'\n"), None);
        assert_eq!(parse_color_scheme("chartreuse\n"), None);
        assert_eq!(parse_color_scheme(""), None);
    }
}
