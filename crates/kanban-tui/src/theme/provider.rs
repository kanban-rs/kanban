use super::mode::ThemeMode;

/// A source of theme-mode opinions. The config and terminal providers are
/// cross-platform; the Windows/macOS/Linux providers (added by the OS provider
/// card) implement this same trait so the resolver can swap them by the
/// running OS. The resolver picks the highest-priority opinion.
pub trait ThemeProvider: Send + Sync {
    /// Stable identifier for logging and debugging.
    fn name(&self) -> &'static str;

    /// The mode this provider recommends, or `None` to defer to the next.
    fn detect(&self) -> Option<ThemeMode>;

    /// Higher wins. The explicit config override outranks every detection
    /// provider.
    fn priority(&self) -> u8;
}
