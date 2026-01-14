use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::FromRawHandle;
use std::sync::{Arc, Mutex, atomic::AtomicBool};
use crate::pane::pane_buffer::PaneBuffer;

use windows_sys::Win32::Foundation::{S_OK, TRUE};
use windows_sys::Win32::System::Console::{CreatePseudoConsole, ResizePseudoConsole, COORD, HPCON};
use windows_sys::Win32::System::Threading::{
    CreateProcessW,
    InitializeProcThreadAttributeList, 
    UpdateProcThreadAttribute, 
    EXTENDED_STARTUPINFO_PRESENT, 
    PROCESS_INFORMATION, 
    PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, 
    STARTUPINFOEXW,
    TerminateProcess,
};
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Console::ClosePseudoConsole;


#[derive(Clone, Copy)]
pub struct PaneRegion {
    pub left: i16,
    pub top: i16,
    pub width: i16,
    pub height: i16,
}

pub struct Pane {
    pub id: usize,
    pub active: Arc<AtomicBool>,
    pub title: String,
    pub pty: HPCON,
    pub input: std::fs::File,
    pub output: std::fs::File,
    pub process: PROCESS_INFORMATION,
    pub region: PaneRegion,
    pub cursor_y: Arc<Mutex<i16>>,
    pub ready: Arc<AtomicBool>,
    pub buffer: Arc<Mutex<PaneBuffer>>,
}

impl Pane {
    pub fn new(id: usize, title: String, command: &str, size: COORD, active: Arc<AtomicBool>) -> Result<Self, Box<dyn std::error::Error>> {
        unsafe {
            let mut pin_read = 0 as windows_sys::Win32::Foundation::HANDLE;
            let mut pin_write = 0 as windows_sys::Win32::Foundation::HANDLE;
            let mut pout_read = 0 as windows_sys::Win32::Foundation::HANDLE;
            let mut pout_write = 0 as windows_sys::Win32::Foundation::HANDLE;

            windows_sys::Win32::System::Pipes::CreatePipe(&mut pout_read, &mut pout_write, std::ptr::null(), 0);
            windows_sys::Win32::System::Pipes::CreatePipe(&mut pin_read, &mut pin_write, std::ptr::null(), 0);

            let mut pty = 0 as HPCON;
            let hr = CreatePseudoConsole(size, pin_read, pout_write, 0, &mut pty);
            if hr != S_OK {
                return Err("Failed to create pseudo console".into());
            }

            let mut size_attr: usize = 0;
            InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut size_attr);
            let lp_attribute_list = std::alloc::alloc(std::alloc::Layout::from_size_align(size_attr, 8).unwrap());
            InitializeProcThreadAttributeList(lp_attribute_list as _, 1, 0, &mut size_attr);

            UpdateProcThreadAttribute(
                lp_attribute_list as _,
                0,
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as _,
                pty as _,
                std::mem::size_of::<HPCON>(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );

            let mut si: STARTUPINFOEXW = std::mem::zeroed();
            si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
            si.lpAttributeList = lp_attribute_list as _;

            let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
            let mut cmd: Vec<u16> = OsStr::new(command).encode_wide().chain(Some(0)).collect();

            let success = CreateProcessW(
                std::ptr::null(),
                cmd.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                TRUE,
                EXTENDED_STARTUPINFO_PRESENT,
                std::ptr::null(),
                std::ptr::null(),
                &mut si.StartupInfo,
                &mut pi,
            );

            if success == 0 {
                return Err("Failed to create process".into());
            }

            let region = PaneRegion {
                left: 0,
                top: 0,
                width: size.X,
                height: size.Y,
            };
            
            let cursor_y = Arc::new(Mutex::new(region.top));
            let ready = Arc::new(AtomicBool::new(false));
            let shell_cursor = Arc::new(Mutex::new((0, 0)));
            let mut buffer = PaneBuffer::new_with_cursor(shell_cursor);
            buffer.set_dimensions(size.X as usize, size.Y as usize);

            Ok(Pane {
                id: id,
                active: active,
                title: title,
                pty,
                input: std::fs::File::from_raw_handle(pin_write as _),
                output: std::fs::File::from_raw_handle(pout_read as _),
                process: pi,
                region: region,
                cursor_y: cursor_y,
                ready: ready,
                buffer: Arc::new(Mutex::new(buffer)),
            })
        }
    }

    pub fn resize(&mut self, region: PaneRegion) {
        self.region = region;
        let size = COORD {
            X: region.width,
            Y: region.height,
        };
        unsafe {
            ResizePseudoConsole(self.pty, size);
        }
        if let Ok(mut buffer) = self.buffer.lock() {
            buffer.set_dimensions(region.width as usize, region.height as usize);
        }
    }
}

unsafe impl Send for Pane {}
unsafe impl Sync for Pane {}

impl Drop for Pane {
    fn drop(&mut self) {
        unsafe {
            TerminateProcess(self.process.hProcess, 1);
            CloseHandle(self.process.hProcess);
            CloseHandle(self.process.hThread);
            ClosePseudoConsole(self.pty);
        }
    }
}
