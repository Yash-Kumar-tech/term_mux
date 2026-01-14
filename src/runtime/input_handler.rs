use crate::pane::pane_manager::PaneManager;
use crate::{Event, Command};
use std::sync::{Arc, Mutex};
use std::io::{Read, Write};

enum InputState {
    Normal,
    PrefixReceived,
}

pub fn spawn_input_thread(
    manager: Arc<Mutex<PaneManager>>,
    tx: std::sync::mpsc::Sender<Event>,
) -> Result<(), Box<dyn std::error::Error>> {
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin();
        let mut buf = [0u8; 1024];
        let mut state = InputState::Normal;

        loop {
            match stdin.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    for &byte in &buf[..n] {
                        match state {
                            InputState::Normal => {
                                if byte == 0x01 { // Ctrl+A
                                    state = InputState::PrefixReceived;
                                } else {
                                    // Send to active pane
                                    let mg = manager.lock().unwrap();
                                    if let Some(active) = mg.get_active() {
                                        let mut input = active.input.try_clone().unwrap();
                                        input.write_all(&[byte]).unwrap();
                                        input.flush().unwrap();
                                    }
                                }
                            }
                            InputState::PrefixReceived => {
                                match byte {
                                    b'c' => { let _ = tx.send(Event::KeyCommand(Command::AddPane)); }
                                    b'x' => { let _ = tx.send(Event::KeyCommand(Command::RemovePane)); }
                                    b'n' => { let _ = tx.send(Event::KeyCommand(Command::NextPane)); }
                                    b'q' => { let _ = tx.send(Event::KeyCommand(Command::Quit)); }
                                    0x01 => { // Escaped Ctrl+A
                                        let mg = manager.lock().unwrap();
                                        if let Some(active) = mg.get_active() {
                                            let mut input = active.input.try_clone().unwrap();
                                            input.write_all(&[0x01]).unwrap();
                                            input.flush().unwrap();
                                        }
                                    }
                                    _ => {} // Ignore unknown commands
                                }
                                state = InputState::Normal;
                            }
                        }
                    }
                }
                Err(_) => break,
            }
        }
    });

    Ok(())
}