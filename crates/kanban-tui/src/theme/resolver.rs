use crate::theme::mode::ThemeMode;
use crate::theme::provider::ThemeProvider;

/// Resolve the active mode: the highest-priority provider that returns an
/// opinion wins; with no opinion anywhere, fall back to [`ThemeMode::Dark`].
pub fn resolve_mode(providers: &[&dyn ThemeProvider]) -> ThemeMode {
    let mut best: Option<(u8, ThemeMode)> = None;
    for provider in providers {
        let Some(mode) = provider.detect() else {
            continue;
        };
        match best {
            None => best = Some((provider.priority(), mode)),
            Some((best_priority, _)) if provider.priority() > best_priority => {
                best = Some((provider.priority(), mode))
            }
            Some(_) => {}
        }
    }
    best.map(|(_, mode)| mode).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed(&'static str, Option<ThemeMode>, u8);

    impl ThemeProvider for Fixed {
        fn name(&self) -> &'static str {
            self.0
        }
        fn detect(&self) -> Option<ThemeMode> {
            self.1
        }
        fn priority(&self) -> u8 {
            self.2
        }
    }

    #[test]
    fn test_resolve_mode_prefers_highest_priority_opinion() {
        let low = Fixed("low", Some(ThemeMode::Light), 10);
        let high = Fixed("high", Some(ThemeMode::Dark), 90);
        assert_eq!(resolve_mode(&[&low, &high]), ThemeMode::Dark);
        assert_eq!(resolve_mode(&[&high, &low]), ThemeMode::Dark);
    }

    #[test]
    fn test_resolve_mode_skips_providers_that_defer() {
        let deferred = Fixed("deferred", None, 100);
        let fallback = Fixed("fallback", Some(ThemeMode::Light), 50);
        assert_eq!(resolve_mode(&[&deferred, &fallback]), ThemeMode::Light);
    }

    #[test]
    fn test_resolve_mode_falls_back_to_dark_when_no_opinion() {
        let deferred = Fixed("deferred", None, 100);
        assert_eq!(resolve_mode(&[&deferred]), ThemeMode::Dark);
        assert_eq!(resolve_mode(&[]), ThemeMode::Dark);
    }

    #[test]
    fn test_resolve_mode_first_wins_on_priority_tie() {
        let first = Fixed("first", Some(ThemeMode::Light), 50);
        let second = Fixed("second", Some(ThemeMode::Dark), 50);
        assert_eq!(resolve_mode(&[&first, &second]), ThemeMode::Light);
    }
}
