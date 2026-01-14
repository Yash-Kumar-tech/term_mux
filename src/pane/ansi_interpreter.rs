use vte::{Params, Perform};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use crate::pane::pane_buffer::PaneBuffer;

pub struct AnsiInterpreter {
    pub buffer: Arc<Mutex<PaneBuffer>>,
    pub cursor_position_y: Arc<AtomicUsize>,
}

impl Perform for AnsiInterpreter {
    fn print(&mut self, c: char) {
        if c.is_control() {
            return; // Skip control chars
        }
        if let Ok(mut buffer) = self.buffer.lock() {
            buffer.put_char(c);
        }
    }

    fn execute(&mut self, byte: u8) {
        if let Ok(mut buffer) = self.buffer.lock() {
            buffer.execute(byte);
        }
    }

    fn csi_dispatch(
        &mut self,
        params: &Params,
        _intermediates: &[u8],
        _ignore: bool,
        action: char,
    ) {
        match action {
            'H' | 'f' | 'R' => {
                let row = params.iter().nth(0).and_then(|g| g.first()).copied().unwrap_or(1);
                let col = params.iter().nth(1).and_then(|g| g.first()).copied().unwrap_or(1);
                // Convert 1-based terminal coordinates to 0-based buffer coordinates
                if let Ok(mut buffer) = self.buffer.lock() {
                    buffer.move_cursor(
                        (col as usize).saturating_sub(1),
                        (row as usize).saturating_sub(1),
                    );
                }
                self.cursor_position_y.store(row as usize, Ordering::SeqCst);
            }
            'A' => { // CUU - Cursor Up
                let n = params.iter().nth(0).and_then(|g| g.first()).copied().unwrap_or(1) as usize;
                if let Ok(mut buffer) = self.buffer.lock() {
                    let y = buffer.cursor_y.saturating_sub(n);
                    let x = buffer.cursor_x;
                    buffer.move_cursor(x, y);
                }
            }
            'B' => { // CUD - Cursor Down
                let n = params.iter().nth(0).and_then(|g| g.first()).copied().unwrap_or(1) as usize;
                if let Ok(mut buffer) = self.buffer.lock() {
                    let y = buffer.cursor_y + n;
                    let x = buffer.cursor_x;
                    buffer.move_cursor(x, y);
                }
            }
            'C' => { // CUF - Cursor Forward
                let n = params.iter().nth(0).and_then(|g| g.first()).copied().unwrap_or(1) as usize;
                if let Ok(mut buffer) = self.buffer.lock() {
                    let x = buffer.cursor_x + n;
                    let y = buffer.cursor_y;
                    buffer.move_cursor(x, y);
                }
            }
            'D' => { // CUB - Cursor Back
                let n = params.iter().nth(0).and_then(|g| g.first()).copied().unwrap_or(1) as usize;
                if let Ok(mut buffer) = self.buffer.lock() {
                    let x = buffer.cursor_x.saturating_sub(n);
                    let y = buffer.cursor_y;
                    buffer.move_cursor(x, y);
                }
            }
            'J' => {
                if let Ok(mut buffer) = self.buffer.lock() {
                    buffer.clear();
                }
            }
            'K' => {
                if let Ok(mut buffer) = self.buffer.lock() {
                    let y = buffer.cursor_y;
                    let start_x = buffer.cursor_x;
                    buffer.cells.retain(|(x, yy), _| !(*yy == y && *x >= start_x));
                }
            }
            _ => {}
        }
    }
}