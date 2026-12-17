use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

static IS_HIDDEN: AtomicBool = AtomicBool::new(false);

/// Collect all descendant PIDs (children, grandchildren, etc.) of `root_pid` using BFS.
fn find_descendants(root_pid: u32, entries: &[(u32, u32)]) -> Vec<u32> {
    let mut visited = HashSet::new();
    visited.insert(root_pid);
    let mut queue = VecDeque::new();
    queue.push_back(root_pid);
    let mut result = Vec::new();

    while let Some(parent) = queue.pop_front() {
        for &(pid, ppid) in entries {
            if ppid == parent && visited.insert(pid) {
                result.push(pid);
                queue.push_back(pid);
            }
        }
    }

    result
}

/// Called right after hiding the main window to System Tray.
/// Waits briefly so the hide transition stays smooth, then engages EcoQoS and trims RAM.
pub fn on_window_hidden() {
    IS_HIDDEN.store(true, Ordering::SeqCst);
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(1500));
        if IS_HIDDEN.load(Ordering::SeqCst) {
            set_efficiency_mode(true);
            trim_memory_working_set();
        }
    });
}

/// Called when bringing the main window back to the foreground.
pub fn on_window_shown() {
    IS_HIDDEN.store(false, Ordering::SeqCst);
    set_efficiency_mode(false);
}

#[cfg(target_os = "windows")]
mod win {
    use super::find_descendants;
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32First, Process32Next, PROCESSENTRY32, TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::ProcessStatus::EmptyWorkingSet;
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, ProcessPowerThrottling, SetPriorityClass,
        SetProcessInformation, BELOW_NORMAL_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
        PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        PROCESS_POWER_THROTTLING_STATE, PROCESS_QUERY_INFORMATION, PROCESS_SET_INFORMATION,
        PROCESS_SET_QUOTA,
    };

    struct HandleGuard(HANDLE);

    impl Drop for HandleGuard {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                // SAFETY: `self.0` is an owned Win32 HANDLE opened by OpenProcess or CreateToolhelp32Snapshot.
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }

    fn collect_descendant_pids(root_pid: u32) -> Vec<u32> {
        // SAFETY: CreateToolhelp32Snapshot with TH32CS_SNAPPROCESS does not dereference pointers.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snapshot.is_null() || snapshot == INVALID_HANDLE_VALUE {
            return Vec::new();
        }
        let _guard = HandleGuard(snapshot);

        let mut entry: PROCESSENTRY32 = unsafe { std::mem::zeroed() };
        entry.dwSize = size_of::<PROCESSENTRY32>() as u32;

        let mut pairs = Vec::new();
        // SAFETY: `entry` is properly initialized with `dwSize` set to sizeof(PROCESSENTRY32).
        let mut ok = unsafe { Process32First(snapshot, &mut entry) };
        while ok != 0 {
            pairs.push((entry.th32ProcessID, entry.th32ParentProcessID));
            ok = unsafe { Process32Next(snapshot, &mut entry) };
        }

        find_descendants(root_pid, &pairs)
    }

    fn apply_eco_qos(handle: HANDLE, enable: bool) {
        let state = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
            StateMask: if enable {
                PROCESS_POWER_THROTTLING_EXECUTION_SPEED
            } else {
                0
            },
        };
        let priority = if enable {
            BELOW_NORMAL_PRIORITY_CLASS
        } else {
            NORMAL_PRIORITY_CLASS
        };

        // SAFETY: `state` is a valid repr(C) struct with exact byte size passed to SetProcessInformation.
        unsafe {
            SetProcessInformation(
                handle,
                ProcessPowerThrottling,
                (&state as *const PROCESS_POWER_THROTTLING_STATE) as *const c_void,
                size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
            );
            SetPriorityClass(handle, priority);
        }
    }

    pub fn set_efficiency_mode(enable: bool) {
        // SAFETY: GetCurrentProcess returns a pseudo-handle that does not need to be closed.
        let current = unsafe { GetCurrentProcess() };
        apply_eco_qos(current, enable);

        for pid in collect_descendant_pids(std::process::id()) {
            // SAFETY: OpenProcess returns null on failure; valid handles are closed by HandleGuard.
            let handle = unsafe { OpenProcess(PROCESS_SET_INFORMATION, 0, pid) };
            if !handle.is_null() {
                let _guard = HandleGuard(handle);
                apply_eco_qos(handle, enable);
            }
        }
    }

    pub fn trim_memory_working_set() {
        // SAFETY: EmptyWorkingSet on the current process pseudo-handle is safe.
        unsafe {
            EmptyWorkingSet(GetCurrentProcess());
        }

        for pid in collect_descendant_pids(std::process::id()) {
            // SAFETY: PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA is the required access for EmptyWorkingSet.
            let handle =
                unsafe { OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA, 0, pid) };
            if !handle.is_null() {
                let _guard = HandleGuard(handle);
                unsafe {
                    EmptyWorkingSet(handle);
                }
            }
        }
    }
}

/// Enable or disable Windows Efficiency Mode (EcoQoS) + process priority throttling.
pub fn set_efficiency_mode(enable: bool) {
    #[cfg(target_os = "windows")]
    win::set_efficiency_mode(enable);
    #[cfg(not(target_os = "windows"))]
    let _ = enable;
}

/// Trim working set RAM on WaLite and all its WebView2 descendant processes.
pub fn trim_memory_working_set() {
    #[cfg(target_os = "windows")]
    win::trim_memory_working_set();
}

#[cfg(test)]
mod tests {
    use super::find_descendants;

    #[test]
    fn collects_multi_level_descendants_without_cycles() {
        let entries = vec![
            (100, 1),   // main walite.exe
            (200, 100), // webview2 browser
            (201, 200), // webview2 renderer
            (202, 200), // webview2 gpu
            (300, 1),   // unrelated process
            (100, 202), // hypothetical cycle back to root
        ];
        let mut descendants = find_descendants(100, &entries);
        descendants.sort_unstable();
        assert_eq!(descendants, vec![200, 201, 202]);
    }
}
