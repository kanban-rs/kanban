pub mod config;
pub mod linux;
pub mod macos;
pub mod terminal;
pub mod windows;

pub use config::ConfigProvider;
pub use linux::LinuxProvider;
pub use macos::MacOsProvider;
pub use terminal::TerminalProvider;
pub use windows::WindowsProvider;

use crate::theme::provider::ThemeProvider;

/// Return the OS theme provider for the platform this binary is running on,
/// behind the shared [`ThemeProvider`] trait. The resolver and renderers never
/// learn which OS provider is active; swapping the implementation is a runtime
/// choice keyed on the running OS, so Windows, macOS, and Linux are
/// interchangeable. `None` on an unsupported platform.
pub fn os_provider() -> Option<Box<dyn ThemeProvider>> {
    match std::env::consts::OS {
        "windows" => Some(Box::new(WindowsProvider)),
        "macos" => Some(Box::new(MacOsProvider)),
        "linux" => Some(Box::new(LinuxProvider)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_os_provider_returns_the_provider_for_the_running_os() {
        let provider = os_provider();
        #[cfg(target_os = "windows")]
        assert_eq!(provider.map(|p| p.name()), Some("windows"));
        #[cfg(target_os = "macos")]
        assert_eq!(provider.map(|p| p.name()), Some("macos"));
        #[cfg(target_os = "linux")]
        assert_eq!(provider.map(|p| p.name()), Some("linux"));
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        assert!(provider.is_none());
    }

    #[test]
    fn test_os_provider_priority_is_below_config_and_terminal() {
        if let Some(provider) = os_provider() {
            assert!(provider.priority() < 50);
        }
    }
}
