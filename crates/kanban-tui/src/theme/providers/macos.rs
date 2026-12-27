use crate::theme::mode::ThemeMode;
use crate::theme::provider::ThemeProvider;

/// Reads the macOS `AppleInterfaceStyle` global default. The key is set to
/// `Dark` in dark mode and absent in light mode, so an unset key means light.
pub struct MacOsProvider;

impl ThemeProvider for MacOsProvider {
    fn name(&self) -> &'static str {
        "macos"
    }

    fn detect(&self) -> Option<ThemeMode> {
        let output = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .output()
            .ok()?;
        if output.status.success() {
            parse_apple_interface_style(&String::from_utf8_lossy(&output.stdout))
        } else {
            // The key is absent, which is macOS light mode.
            Some(ThemeMode::Light)
        }
    }

    fn priority(&self) -> u8 {
        40
    }
}

/// Parse the `AppleInterfaceStyle` value. `Dark` is dark mode; `Light` (or any
/// other recognized literal) is light mode. Unrecognized output defers.
pub fn parse_apple_interface_style(value: &str) -> Option<ThemeMode> {
    match value.trim().to_lowercase().as_str() {
        "dark" => Some(ThemeMode::Dark),
        "light" => Some(ThemeMode::Light),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_apple_interface_style_dark_is_dark() {
        assert_eq!(parse_apple_interface_style("Dark\n"), Some(ThemeMode::Dark));
    }

    #[test]
    fn test_parse_apple_interface_style_light_is_light() {
        assert_eq!(
            parse_apple_interface_style("Light\n"),
            Some(ThemeMode::Light)
        );
    }

    #[test]
    fn test_parse_apple_interface_style_is_inconclusive_for_junk() {
        assert_eq!(parse_apple_interface_style("chartreuse\n"), None);
        assert_eq!(parse_apple_interface_style(""), None);
    }
}
