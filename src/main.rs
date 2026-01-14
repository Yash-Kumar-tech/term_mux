mod terminal;
mod renderer;
use crate::renderer::redraw_all_panes;
mod layout;
mod runtime;
mod pane;

use windows_sys::Win32::System::Console::COORD;
use crate::terminal::{clear_screen, get_console_size, setup_raw_mode, restore_terminal_mode};
use crate::pane::pane_manager::PaneManager;
use crate::runtime::pane_runtime::spawn_output_thread;
use crate::runtime::input_handler::spawn_input_thread;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

#[derive(Debug)]
pub enum Command {
    AddPane,
    RemovePane,
    NextPane,
    Quit,
}

#[derive(Debug)]
pub enum Event {
    KeyCommand(Command),
    PaneExited(usize),
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (orig_in, orig_out) = setup_raw_mode();
    let manager = Arc::new(Mutex::new(PaneManager::new()));
    let console_size_tuple = get_console_size().unwrap();
    let console_size = COORD { X: console_size_tuple.0, Y: console_size_tuple.1 };
    let (tx, rx) = channel();

    // Initial pane
    {
        let mut mg = manager.lock().unwrap();
        mg.add_pane("PowerShell", "pwsh.exe", console_size)?;
        
        for pane in &mg.panes {
            spawn_output_thread(pane, tx.clone())?;
        }
    }

    spawn_input_thread(Arc::clone(&manager), tx.clone())?;

    loop {
        if let Ok(event) = rx.recv() {
            match event {
                Event::KeyCommand(cmd) => {
                    let mut mg = manager.lock().unwrap();
                    match cmd {
                        Command::AddPane => {
                            let _id = mg.add_pane("New Pane", "pwsh.exe", console_size)?;
                            let pane = mg.panes.last().unwrap();
                            spawn_output_thread(pane, tx.clone())?;
                            clear_screen();
                            redraw_all_panes(&mg.panes);
                        }
                        Command::RemovePane => {
                            println!("Removing active pane...");
                            if let Some(active) = mg.get_active() {
                                let id = active.id;
                                mg.remove_pane(id, console_size)?;
                                clear_screen();
                                redraw_all_panes(&mg.panes);
                            }
                        }
                        Command::NextPane => {
                            println!("Switching to next pane...");
                            mg.switch_next();
                        }
                        Command::Quit => {
                            println!("Quitting application...");
                            break;
                        }
                    }
                }
                Event::PaneExited(id) => {
                    let mut mg = manager.lock().unwrap();
                    mg.remove_pane(id, console_size)?;
                    if mg.panes.is_empty() {
                        break;
                    }
                    clear_screen();
                    redraw_all_panes(&mg.panes);
                }
            }
        }
    }

    restore_terminal_mode(orig_in, orig_out);
    Ok(())
}