/// The resolved dark/light theme mode. There is no `System` mode: `System`
/// means "defer to the providers," and the resolver collapses it to a concrete
/// [`ThemeMode`], falling back to [`ThemeMode::Dark`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}
