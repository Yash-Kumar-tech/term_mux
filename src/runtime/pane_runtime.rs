use crate::renderer;
use crate::pane::{pane::Pane, ansi_interpreter::AnsiInterpreter};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::io::Read;
use vte::Parser;
use windows_sys::Win32::System::Console::{COORD, GetStdHandle, STD_OUTPUT_HANDLE, WriteConsoleOutputCharacterW, SetConsoleCursorPosition};

pub fn spawn_output_thread(
    pane: &Pane,
    tx: std::sync::mpsc::Sender<crate::Event>,
) -> Result<(Arc<AtomicUsize>, Arc<Mutex<(usize, usize)>>), Box<dyn std::error::Error>> {
    let mut reader = pane.output.try_clone()?;
    let title = pane.title.clone();
    let id = pane.id;
    let region = pane.region;
    let cursor_y = Arc::clone(&pane.cursor_y);
    let ready = Arc::clone(&pane.ready);
    let active = Arc::clone(&pane.active);
    let cursor_position_y = Arc::new(AtomicUsize::new(0));
    let buffer_arc = Arc::clone(&pane.buffer);
    
    let mut parser = Parser::new();
    let mut interpreter = AnsiInterpreter {
        buffer: Arc::clone(&buffer_arc),
        cursor_position_y: Arc::clone(&cursor_position_y),
    };

    std::thread::spawn(move || {
        let mut buf = [0u8; 1024];

        // Draw border and header
        renderer::draw_border(region);
        renderer::draw_header(region, id, &title);

        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    for byte in &buf[..n] {
                        parser.advance(&mut interpreter, *byte);
                    }

                    let mut max_y = 0;
                    if let Ok(buffer) = interpreter.buffer.lock() {
                        if buffer.cells.is_empty() {
                            renderer::clear_region(region);
                        }

                        // Collect cells to avoid holding lock too long or if we need to sort
                        let cells: Vec<((usize, usize), char)> = buffer.cells.iter().map(|(k, v)| (*k, *v)).collect();
                        for ((x, y), ch) in cells {
                            // Content starts after header (top+2) and left border (left+1)
                            let draw_y = region.top + 2 + y as i16;
                            let draw_x = region.left + 1 + x as i16;
                            
                            // Boundary check
                            if draw_x >= region.left + region.width - 1 || draw_y >= region.top + region.height - 1 {
                                continue;
                            }
                            
                            let cursor = COORD { X: draw_x, Y: draw_y };
                            let wide: Vec<u16> = ch.to_string().encode_utf16().into_iter().collect();
                            let mut written = 0;
                            unsafe {
                                let handle = GetStdHandle(STD_OUTPUT_HANDLE);
                                WriteConsoleOutputCharacterW(
                                    handle,
                                    wide.as_ptr(),
                                    1,
                                    cursor,
                                    &mut written,
                                );
                            }

                            max_y = max_y.max(y as i16);
                        }
                    }

                    if let Ok(mut shared_y) = cursor_y.lock() {
                        *shared_y = region.top + 2 + max_y + 1;
                    }

                    if max_y >= 1 {
                        ready.store(true, Ordering::SeqCst);
                    }

                    // Sync console cursor if active
                    if active.load(Ordering::SeqCst) {
                        if let Ok(buffer) = buffer_arc.lock() {
                            if let Ok(pos) = buffer.shell_cursor.lock() {
                                let (x, y) = *pos;
                                let cursor = COORD {
                                    X: region.left + 1 + x as i16,
                                    Y: region.top + 2 + y as i16,
                                };
                                unsafe {
                                    let handle = GetStdHandle(STD_OUTPUT_HANDLE);
                                    SetConsoleCursorPosition(handle, cursor);
                                }
                            }
                        }
                    }
                }
                Err(_) => break,
            }
        }
        let _ = tx.send(crate::Event::PaneExited(id));
    });

    let shell_cursor = pane.buffer.lock().unwrap().shell_cursor.clone();
    Ok((cursor_position_y, shell_cursor))
}