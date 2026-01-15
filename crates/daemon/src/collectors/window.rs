//! Active window tracking using Windows API

use shared::ActiveWindow;
use chrono::Utc;

#[cfg(target_os = "windows")]
use windows::{
    core::PWSTR,
    Win32::{
        Foundation::HWND,
        UI::WindowsAndMessaging::{
            GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
        },
    },
};

/// Tracks the currently active (foreground) window
pub struct WindowTracker {
    last_pid: Option<u32>,
    last_title: String,
}

impl WindowTracker {
    pub fn new() -> Self {
        Self {
            last_pid: None,
            last_title: String::new(),
        }
    }

    /// Get the current foreground window info
    #[cfg(target_os = "windows")]
    pub fn get_foreground_window(&mut self) -> Option<ActiveWindow> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() {
                return None;
            }

            // Get process ID
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));

            if pid == 0 {
                return None;
            }

            // Get window title
            let title = self.get_window_title(hwnd);

            // Get process name
            let process_name = self.get_process_name(pid).unwrap_or_else(|| "Unknown".to_string());

            Some(ActiveWindow {
                timestamp: Utc::now(),
                pid,
                process_name,
                window_title: title,
            })
        }
    }

    #[cfg(not(target_os = "windows"))]
    pub fn get_foreground_window(&mut self) -> Option<ActiveWindow> {
        // Placeholder for non-Windows platforms
        None
    }

    /// Get just the foreground PID (for marking processes)
    #[cfg(target_os = "windows")]
    pub fn get_foreground_pid(&self) -> Option<u32> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() {
                return None;
            }

            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));

            if pid == 0 {
                None
            } else {
                Some(pid)
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    pub fn get_foreground_pid(&self) -> Option<u32> {
        None
    }

    /// Check if the foreground window has changed
    pub fn has_changed(&mut self) -> bool {
        if let Some(window) = self.get_foreground_window() {
            let changed = self.last_pid != Some(window.pid) || self.last_title != window.window_title;
            
            if changed {
                self.last_pid = Some(window.pid);
                self.last_title = window.window_title;
            }
            
            changed
        } else {
            false
        }
    }

    #[cfg(target_os = "windows")]
    unsafe fn get_window_title(&self, hwnd: HWND) -> String {
        let len = GetWindowTextLengthW(hwnd);
        if len == 0 {
            return String::new();
        }

        let mut buffer: Vec<u16> = vec![0; (len + 1) as usize];
        let copied = GetWindowTextW(hwnd, &mut buffer);
        
        if copied > 0 {
            String::from_utf16_lossy(&buffer[..copied as usize])
        } else {
            String::new()
        }
    }

    #[cfg(target_os = "windows")]
    fn get_process_name(&self, pid: u32) -> Option<String> {
        use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

        let mut system = System::new();
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[Pid::from_u32(pid)]),
            true,
            ProcessRefreshKind::nothing(),
        );

        system
            .process(Pid::from_u32(pid))
            .map(|p| p.name().to_string_lossy().to_string())
    }
}

impl Default for WindowTracker {
    fn default() -> Self {
        Self::new()
    }
}
