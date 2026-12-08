//! Global keyboard / mouse listener.
//!
//! Privacy: Momo only needs to know *that* something happened, never *what*.
//! Key events are forwarded without the key code, nothing is written to disk,
//! and nothing leaves the machine.

use rdev::{listen, Button, EventType};
use serde::Serialize;
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

/// Mouse moves fire hundreds of times per second; ~30 updates/s is plenty for eye tracking.
const MOVE_INTERVAL: Duration = Duration::from_millis(33);

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PetInput {
    /// A key was pressed somewhere. Which key is deliberately not included.
    Key,
    /// A mouse button was pressed.
    Click { button: &'static str },
    /// Cursor position in physical screen pixels.
    Move { x: f64, y: f64 },
}

pub fn start_listener(app: AppHandle) {
    thread::spawn(move || {
        let mut last_move = Instant::now() - MOVE_INTERVAL;

        let result = listen(move |event| {
            let payload = match event.event_type {
                EventType::KeyPress(_) => Some(PetInput::Key),
                EventType::ButtonPress(button) => Some(PetInput::Click {
                    button: match button {
                        Button::Left => "left",
                        Button::Right => "right",
                        Button::Middle => "middle",
                        Button::Unknown(_) => "other",
                    },
                }),
                EventType::MouseMove { x, y } => {
                    if last_move.elapsed() >= MOVE_INTERVAL {
                        last_move = Instant::now();
                        Some(PetInput::Move { x, y })
                    } else {
                        None
                    }
                }
                _ => None,
            };

            if let Some(payload) = payload {
                let _ = app.emit_to("main", "pet-input", payload);
            }
        });

        if let Err(error) = result {
            // Momo still works without global input (it just won't react to typing elsewhere).
            eprintln!("[momo] global input listener unavailable: {error:?}");
        }
    });
}
