use crossterm::event::{self, Event as CrosstermEvent, KeyCode, KeyEvent, KeyEventKind};
use std::time::Duration;
use tokio::sync::mpsc;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Key(KeyEvent),
    Resize(u16, u16),
    Tick,
}

pub fn classify_event(ev: &CrosstermEvent) -> Option<Event> {
    match ev {
        CrosstermEvent::Key(key) if key.kind == KeyEventKind::Press => Some(Event::Key(*key)),
        CrosstermEvent::Resize(width, height) => Some(Event::Resize(*width, *height)),
        _ => None,
    }
}

pub struct EventHandler {
    rx: mpsc::UnboundedReceiver<Event>,
    shutdown_tx: mpsc::UnboundedSender<()>,
}

impl Default for EventHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let (shutdown_tx, mut shutdown_rx) = mpsc::unbounded_channel();

        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = shutdown_rx.recv() => {
                        break;
                    }
                    _ = tokio::time::sleep(Duration::from_millis(16)) => {
                        let mut had_activity = false;
                        while event::poll(Duration::from_millis(0)).unwrap_or(false) {
                            if let Ok(raw) = event::read() {
                                if let Some(ev) = classify_event(&raw) {
                                    match &ev {
                                        Event::Key(key) => {
                                            tracing::trace!(code = ?key.code, kind = ?key.kind, modifiers = ?key.modifiers, "raw key event");
                                        }
                                        Event::Resize(width, height) => {
                                            tracing::trace!(width, height, "terminal resize event");
                                        }
                                        Event::Tick => {}
                                    }

                                    had_activity = true;
                                    if tx.send(ev).is_err() {
                                        break;
                                    }
                                }
                            }
                        }
                        if !had_activity && tx.send(Event::Tick).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        Self { rx, shutdown_tx }
    }

    pub async fn next(&mut self) -> Option<Event> {
        self.rx.recv().await
    }

    pub fn try_next(&mut self) -> Option<Event> {
        self.rx.try_recv().ok()
    }

    pub fn stop(&self) {
        let _ = self.shutdown_tx.send(());
    }
}

pub fn should_quit(key: &KeyEvent) -> bool {
    matches!(key.code, KeyCode::Char('q') | KeyCode::Char('Q'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyEventState, KeyModifiers};

    fn press_key(code: KeyCode) -> CrosstermEvent {
        CrosstermEvent::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn key_event(kind: KeyEventKind) -> CrosstermEvent {
        CrosstermEvent::Key(KeyEvent {
            code: KeyCode::Char('a'),
            modifiers: KeyModifiers::NONE,
            kind,
            state: KeyEventState::NONE,
        })
    }

    #[test]
    fn test_classify_resize_event_maps_to_event_resize() {
        assert_eq!(
            classify_event(&CrosstermEvent::Resize(100, 30)),
            Some(Event::Resize(100, 30))
        );
    }

    #[test]
    fn test_classify_non_press_key_is_dropped() {
        assert_eq!(
            classify_event(&press_key(KeyCode::Char('a'))),
            Some(Event::Key(KeyEvent::new(
                KeyCode::Char('a'),
                KeyModifiers::NONE
            )))
        );
        assert_eq!(classify_event(&key_event(KeyEventKind::Release)), None);
        assert_eq!(classify_event(&key_event(KeyEventKind::Repeat)), None);
    }

    #[test]
    fn test_classify_paste_is_ignored() {
        assert_eq!(
            classify_event(&CrosstermEvent::Paste("hello".to_string())),
            None
        );
        assert_eq!(classify_event(&CrosstermEvent::FocusGained), None);
        assert_eq!(classify_event(&CrosstermEvent::FocusLost), None);
        assert_eq!(
            classify_event(&CrosstermEvent::Mouse(crossterm::event::MouseEvent {
                kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
                column: 1,
                row: 1,
                modifiers: KeyModifiers::NONE,
            })),
            None
        );
    }
}
