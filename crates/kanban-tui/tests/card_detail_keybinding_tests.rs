//! KAN-1823: pin that Card Detail's `d` help row is advertised as archive, not delete.

use kanban_tui::app::CardFocus;
use kanban_tui::keybindings::card_detail::CardDetailProvider;
use kanban_tui::keybindings::{KeybindingAction, KeybindingProvider};

#[test]
fn test_card_detail_key_d_is_advertised_as_archive_not_delete() {
    let provider = CardDetailProvider::new(CardFocus::Title);
    let context = provider.get_context();
    let d = context
        .bindings
        .iter()
        .find(|b| b.key == "d")
        .expect("'d' must still be advertised in the Card Detail help context");
    assert_eq!(
        d.action,
        KeybindingAction::ArchiveCard,
        "'d' in Card Detail must be advertised as the archive action, not delete"
    );
    assert!(
        !d.description.to_lowercase().starts_with("delete"),
        "the user-facing description of 'd' must not say 'Delete' — it reads: {:?}",
        d.description
    );
}
