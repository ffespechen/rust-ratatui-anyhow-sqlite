use crossterm::event::{self, Event as CrosstermEvent, KeyEvent};
use std::time::Duration;

pub enum Event {
    Input(KeyEvent),
    Tick,
}

/// Lee el siguiente evento de teclado o un evento de tick después de un tiempo de espera.
/// Si no se recibe ningún evento de teclado dentro del tiempo de espera, devuelve un evento de tick.
pub fn read_events() -> Event {
    let timeout = Duration::from_millis(250);
    if event::poll(timeout).unwrap() {
        if let CrosstermEvent::Key(key_event) = event::read().unwrap() {
            return Event::Input(key_event);
        }
    }
    Event::Tick
}
