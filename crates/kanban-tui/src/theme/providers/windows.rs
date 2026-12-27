use crate::theme::mode::ThemeMode;
use crate::theme::provider::ThemeProvider;

/// Reads the Windows `AppsUseLightTheme` personalization value. `0` means the
/// system apps run dark, `1` means light. Best-effort: returns `None` when the
/// registry cannot be read so the resolver falls through.
pub struct WindowsProvider;

impl ThemeProvider for WindowsProvider {
    fn name(&self) -> &'static str {
        "windows"
    }

    fn detect(&self) -> Option<ThemeMode> {
        let output = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        parse_apps_use_light_theme(&String::from_utf8_lossy(&output.stdout))
    }

    fn priority(&self) -> u8 {
        40
    }
}

/// Parse `reg query` output for the `AppsUseLightTheme` REG_DWORD value. The
/// value line ends with the hex literal (`0x0`/`0x1`); `0` is dark, `1` is
/// light. Anything else is inconclusive.
pub fn parse_apps_use_light_theme(reg_query_output: &str) -> Option<ThemeMode> {
    for line in reg_query_output.lines() {
        if !line.contains("AppsUseLightTheme") {
            continue;
        }
        let value = line.split_whitespace().last()?;
        let digits = value.strip_prefix("0x").unwrap_or(value);
        let raw = u32::from_str_radix(digits, 16).ok()?;
        return Some(match raw {
            0 => ThemeMode::Dark,
            1 => ThemeMode::Light,
            _ => return None,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_apps_use_light_theme_zero_is_dark() {
        let output = "HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\n    AppsUseLightTheme    REG_DWORD    0x0\n";
        assert_eq!(parse_apps_use_light_theme(output), Some(ThemeMode::Dark));
    }

    #[test]
    fn test_parse_apps_use_light_theme_one_is_light() {
        let output = "    AppsUseLightTheme    REG_DWORD    0x1\n";
        assert_eq!(parse_apps_use_light_theme(output), Some(ThemeMode::Light));
    }

    #[test]
    fn test_parse_apps_use_light_theme_is_inconclusive_when_absent_or_odd() {
        assert_eq!(
            parse_apps_use_light_theme(
                "ERROR: The system was unable to find the specified registry key.\n"
            ),
            None
        );
        assert_eq!(
            parse_apps_use_light_theme("    AppsUseLightTheme    REG_DWORD    0x2\n"),
            None
        );
    }
}
