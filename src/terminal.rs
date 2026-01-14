use windows_sys::Win32::System::Console::{
    GetConsoleScreenBufferInfo, FillConsoleOutputCharacterW, SetConsoleCursorPosition,
    GetStdHandle, GetConsoleMode, SetConsoleMode,
    STD_OUTPUT_HANDLE, STD_INPUT_HANDLE, COORD, CONSOLE_SCREEN_BUFFER_INFO,
    ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT, 
    ENABLE_VIRTUAL_TERMINAL_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
};

pub fn clear_screen() {
    unsafe {
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut csbi: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        GetConsoleScreenBufferInfo(handle, &mut csbi);

        let console_size = csbi.dwSize.X as u32 * csbi.dwSize.Y as u32;
        let mut written: u32 = 0;

        FillConsoleOutputCharacterW(handle, ' ' as u16, console_size, COORD { X: 0, Y: 0 }, &mut written);
        SetConsoleCursorPosition(handle, COORD { X: 0, Y: 0 });
    }
}

pub fn get_console_size() -> Result<(i16, i16), Box<dyn std::error::Error>> {
    unsafe {
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut csbi: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        if GetConsoleScreenBufferInfo(handle, &mut csbi) == 0 {
            return Err("Failed to get console size".into());
        }
        Ok((csbi.dwSize.X, csbi.dwSize.Y))
    }
}

pub fn setup_raw_mode() -> (u32, u32) {
    unsafe {
        let h_out = GetStdHandle(STD_OUTPUT_HANDLE);
        let h_in = GetStdHandle(STD_INPUT_HANDLE);

        let mut out_mode = 0;
        let mut in_mode = 0;

        GetConsoleMode(h_out, &mut out_mode);
        GetConsoleMode(h_in, &mut in_mode);

        // Raw mode for input: disable echo, line input, and processed input.
        // Enable virtual terminal input for VT sequences.
        let new_in_mode = in_mode & !(ENABLE_ECHO_INPUT | ENABLE_LINE_INPUT | ENABLE_PROCESSED_INPUT)
            | ENABLE_VIRTUAL_TERMINAL_INPUT;
        
        // Ensure VT processing is enabled for output (good for rendering and sometimes input sync)
        let new_out_mode = out_mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING;

        SetConsoleMode(h_in, new_in_mode);
        SetConsoleMode(h_out, new_out_mode);

        (in_mode, out_mode)
    }
}

pub fn restore_terminal_mode(in_mode: u32, out_mode: u32) {
    unsafe {
        let h_out = GetStdHandle(STD_OUTPUT_HANDLE);
        let h_in = GetStdHandle(STD_INPUT_HANDLE);
        SetConsoleMode(h_out, out_mode);
        SetConsoleMode(h_in, in_mode);
    }
}