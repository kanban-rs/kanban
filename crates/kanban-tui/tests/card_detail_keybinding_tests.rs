//! KAN-1823: pin that Card Detail's `d` help row is advertised as archive, not delete.

use kanban_tui::app::CardFocus;
use kanban_tui::keybindings::card_detail::CardDetailProvider;
use kanban_tui::keybindings::{KeybindingAction, KeybindingProvider};

#[test]
fn test_card_detail_keybindings_list_points_and_priority_without_duplicates() {
    // KAN-1822: 'r'/'R' were pushed once by the per-focus match AND again by
    // the shared block (duplicate help rows on the Parents/Children focus),
    // while 'p'/'P' (set points / set priority, both bound by
    // handle_card_detail_key) were never listed at all.
    for focus in [
        CardFocus::Title,
        CardFocus::Metadata,
        CardFocus::Description,
        CardFocus::Parents,
        CardFocus::Children,
    ] {
        let context = CardDetailProvider::new(focus).get_context();
        let r_count = context.bindings.iter().filter(|b| b.key == "r").count();
        let big_r_count = context.bindings.iter().filter(|b| b.key == "R").count();
        assert_eq!(
            r_count, 1,
            "'r' must appear exactly once in the {focus:?} context"
        );
        assert_eq!(
            big_r_count, 1,
            "'R' must appear exactly once in the {focus:?} context"
        );

        let p = context
            .bindings
            .iter()
            .find(|b| b.key == "p")
            .unwrap_or_else(|| panic!("'p' (set points) must be listed in the {focus:?} context"));
        assert_eq!(p.action, KeybindingAction::SetCardPoints);

        let big_p = context
            .bindings
            .iter()
            .find(|b| b.key == "P")
            .unwrap_or_else(|| {
                panic!("'P' (set priority) must be listed in the {focus:?} context")
            });
        assert_eq!(big_p.action, KeybindingAction::SetCardPriority);
    }
}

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
