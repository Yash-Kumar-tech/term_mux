use std::{collections::HashMap, sync::{Arc, Mutex}};

pub struct PaneBuffer {
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub cells: HashMap<(usize, usize), char>, // (x, y) -> char
    pub shell_cursor: Arc<Mutex<(usize, usize)>>, // shared cursor position
    pub max_width: usize,
    pub max_height: usize,
}

impl PaneBuffer {
    pub fn new_with_cursor(cursor: Arc<Mutex<(usize, usize)>>) -> Self {
        Self {
            cursor_x: 0,
            cursor_y: 0,
            cells: HashMap::new(),
            shell_cursor: cursor,
            max_width: 100,  // default, can be overridden
            max_height: 25,  // default, can be overridden
        }
    }

    pub fn put_char(&mut self, c: char) {
        if self.cursor_x >= self.max_width {
            self.cursor_x = 0;
            self.cursor_y += 1;
        }
        if self.cursor_y >= self.max_height {
            self.scroll_up();
            self.cursor_y = self.max_height - 1;
        }

        self.cells.insert((self.cursor_x, self.cursor_y), c);
        self.cursor_x += 1;

        if let Ok(mut pos) = self.shell_cursor.lock() {
            *pos = (self.cursor_x, self.cursor_y);
        }
    }

    pub fn move_cursor(&mut self, x: usize, y: usize) {
        self.cursor_x = x.min(self.max_width - 1);
        self.cursor_y = y.min(self.max_height - 1);
        if let Ok(mut pos) = self.shell_cursor.lock() {
            *pos = (self.cursor_x, self.cursor_y);
        }
    }

    pub fn clear(&mut self) {
        self.cells.clear();
        self.cursor_x = 0;
        self.cursor_y = 0;
        if let Ok(mut pos) = self.shell_cursor.lock() {
            *pos = (0, 0);
        }
    }

    pub fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' => {
                self.cursor_y += 1;
                if self.cursor_y >= self.max_height {
                    self.scroll_up();
                    self.cursor_y = self.max_height - 1;
                }
            }
            b'\r' => {
                self.cursor_x = 0;
            }
            0x08 | b'\x7f' => { // Backspace or Del
                if self.cursor_x > 0 {
                    self.cursor_x -= 1;
                }
            }
            _ => {}
        }

        if let Ok(mut pos) = self.shell_cursor.lock() {
            *pos = (self.cursor_x, self.cursor_y);
        }
    }

    pub fn scroll_up(&mut self) {
        let mut new_cells = HashMap::new();
        for ((x, y), ch) in &self.cells {
            if *y > 0 {
                new_cells.insert((*x, y - 1), *ch);
            }
        }
        self.cells = new_cells;
    }

    pub fn set_dimensions(&mut self, width: usize, height: usize) {
        self.max_width = width;
        self.max_height = height;
    }
}