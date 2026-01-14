use windows_sys::Win32::System::Console::{COORD, GetStdHandle, STD_OUTPUT_HANDLE, WriteConsoleOutputCharacterW};
use crate::pane::pane::{Pane, PaneRegion};

pub fn draw_border(region: PaneRegion) {
    let handle = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    let mut written = 0;

    for x in 0..region.width {
        let top = COORD { X: region.left + x, Y: region.top };
        let bottom = COORD { X: region.left + x, Y: region.top + region.height - 1 };
        let ch = if x == 0 {
            '┌'
        } else if x == region.width - 1 {
            '┐'
        } else {
            '─'
        };
        let wide: Vec<u16> = ch.to_string().encode_utf16().collect();
        unsafe {
            WriteConsoleOutputCharacterW(handle, wide.as_ptr(), wide.len() as u32, top, &mut written);
            WriteConsoleOutputCharacterW(handle, wide.as_ptr(), wide.len() as u32, bottom, &mut written);
        }
    }

    for y in 1..region.height - 1 {
        let left = COORD { X: region.left, Y: region.top + y };
        let right = COORD { X: region.left + region.width - 1, Y: region.top + y };
        let ch = '│';
        let wide: Vec<u16> = ch.to_string().encode_utf16().collect();
        unsafe {
            WriteConsoleOutputCharacterW(handle, wide.as_ptr(), wide.len() as u32, left, &mut written);
            WriteConsoleOutputCharacterW(handle, wide.as_ptr(), wide.len() as u32, right, &mut written);
        }
    }

    let bl = COORD { X: region.left, Y: region.top + region.height - 1 };
    let br = COORD { X: region.left + region.width - 1, Y: region.top + region.height - 1 };
    let wide_bl: Vec<u16> = '└'.to_string().encode_utf16().collect();
    let wide_br: Vec<u16> = '┘'.to_string().encode_utf16().collect();
    unsafe {
        WriteConsoleOutputCharacterW(handle, wide_bl.as_ptr(), wide_bl.len() as u32, bl, &mut written);
        WriteConsoleOutputCharacterW(handle, wide_br.as_ptr(), wide_br.len() as u32, br, &mut written);
    }
}

pub fn draw_header(region: PaneRegion, id: usize, title: &str) {
    let handle = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    let mut written = 0;
    let header = format!("[Pane {}: {}]", id, title);
    let mut current_x = region.left + 1;
    for ch in header.chars() {
        let cursor = COORD {
            X: current_x,
            Y: region.top + 1,
        };
        let wide: Vec<u16> = ch.to_string().encode_utf16().collect();
        unsafe {
            WriteConsoleOutputCharacterW(handle, wide.as_ptr(), wide.len() as u32, cursor, &mut written);
        }
        current_x += 1;
    }
}

pub fn clear_region(region: PaneRegion) {
    let handle = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    let mut written = 0;
    for y in 1..region.height - 1 {
        for x in 1..region.width - 1{
            let cursor = COORD { X: region.left + x, Y: region.top + y};
            let wide = [' ' as u16];
            unsafe {
                WriteConsoleOutputCharacterW(handle, wide.as_ptr(), 1, cursor, &mut written);
            }
        }
    }
}

pub fn redraw_pane(pane: &Pane) {
    let region = pane.region;
    draw_border(region);
    draw_header(region, pane.id, &pane.title);
    
    if let Ok(buffer) = pane.buffer.lock() {
        let handle = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
        let mut written = 0;
        let cells: Vec<((usize, usize), char)> = buffer.cells.iter().map(|(k, v)| (*k, *v)).collect();
        for ((x, y), ch) in cells {
            let draw_y = region.top + 2 + y as i16;
            let draw_x = region.left + 1 + x as i16;
            
            if draw_x >= region.left + region.width - 1 || draw_y >= region.top + region.height - 1 {
                continue;
            }
            
            let cursor = COORD { X: draw_x, Y: draw_y };
            let wide: Vec<u16> = ch.to_string().encode_utf16().collect();
            unsafe {
                WriteConsoleOutputCharacterW(handle, wide.as_ptr(), 1, cursor, &mut written);
            }
        }
    }
}

pub fn redraw_all_panes(panes: &[Pane]) {
    for pane in panes {
        redraw_pane(pane);
    }
}