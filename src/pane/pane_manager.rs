use windows_sys::Win32::System::Console::COORD;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::pane::pane::{Pane, PaneRegion};

pub struct PaneManager {
    pub panes: Vec<Pane>,
    // pub active_id: usize,
}

impl PaneManager {
    pub fn new() -> Self {
        PaneManager {
            panes: Vec::new(),
            // active_id: 0,
        }
    }

    pub fn add_pane(
        &mut self,
        title: &str,
        cmd: &str,
        console_size: COORD
    ) -> Result<usize, Box<dyn std::error::Error>> {
        let id = self.panes.len();
        let active = Arc::new(AtomicBool::new(id == 0));
        
        // Initial dummy region, will be updated by layout_panes
        let _region = PaneRegion { left: 0, top: 0, width: 10, height: 10 };
        let pty_size = COORD { X: 80, Y: 24 }; // Standard initial size, will be resized immediately
        
        let pane = Pane::new(id, title.to_string(), cmd, pty_size, active)?;
        self.panes.push(pane);
        
        self.layout_panes(console_size)?;
        Ok(id)
    }

    pub fn remove_pane(&mut self, id: usize, console_size: COORD) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(pos) = self.panes.iter().position(|p| p.id == id) {
            let was_active = self.panes[pos].active.load(Ordering::SeqCst);
            self.panes.remove(pos);
            
            if was_active && !self.panes.is_empty() {
                // Activate another pane
                let next_idx = pos.min(self.panes.len() - 1);
                self.panes[next_idx].active.store(true, Ordering::SeqCst);
            }
            
            self.layout_panes(console_size)?;
        }
        Ok(())
    }

    pub fn switch_next(&mut self) {
        if self.panes.len() <= 1 { return; }
        
        let current_active_pos = self.panes.iter().position(|p| p.active.load(Ordering::SeqCst));
        if let Some(pos) = current_active_pos {
            self.panes[pos].active.store(false, Ordering::SeqCst);
            let next_pos = (pos + 1) % self.panes.len();
            self.panes[next_pos].active.store(true, Ordering::SeqCst);
        } else if !self.panes.is_empty() {
            self.panes[0].active.store(true, Ordering::SeqCst);
        }
    }

    pub fn layout_panes(&mut self, total_size: COORD) -> Result<(), Box<dyn std::error::Error>> {
        let count = self.panes.len() as i16;
        if count == 0 { return Ok(()); }
        
        let width_per_pane = total_size.X / count;
        
        for (i, pane) in self.panes.iter_mut().enumerate() {
            let left = i as i16 * width_per_pane;
            let width = if i as i16 == count - 1 {
                total_size.X - left
            } else {
                width_per_pane
            };
            
            let region = PaneRegion {
                left,
                top: 0,
                width,
                height: total_size.Y,
            };
            pane.resize(region);
        }
        Ok(())
    }

    // pub fn switch_to(&mut self, id: usize) {
    //     for pane in &mut self.panes {
    //         pane.active = pane.id == id;
    //     }
    //     self.active_id = id;
    // }

    // pub fn get_active_mut(&mut self) -> Option<&mut Pane> {
    //     self.panes.iter_mut().find(|p| p.active)
    // }

    pub fn get_active(&self) -> Option<&Pane> {
        self.panes.iter().find(|p| p.active.load(Ordering::SeqCst))
    }
}