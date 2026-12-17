use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

static IS_HIDDEN: AtomicBool = AtomicBool::new(false);

/// Recursively collect all descendant PIDs (children, grandchildren, etc.) of `parent_pid`.
fn collect_descendants_recursive(
    parent_pid: u32,
    entries: &[(u32, u32)],
    visited: &mut HashSet<u32>,
    out: &mut Vec<u32>,
) {
    for &(pid, ppid) in entries {
        if ppid == parent_pid && visited.insert(pid) {
            out.push(pid);
            collect_descendants_recursive(pid, entries, visited, out);
        }
    }
}

fn find_process_tree(root_pid: u32, entries: &[(u32, u32)]) -> Vec<u32> {
    let mut visited = HashSet::new();
    visited.insert(root_pid);
    let mut descendants = Vec::new();
    collect_descendants_recursive(root_pid, entries, &mut visited, &mut descendants);
    descendants
}

/// Called right after hiding the main window to System Tray.
/// Engages Efficiency Mode (EcoQoS) immediately, then trims RAM after a short delay
/// so the hide transition remains smooth.
pub fn on_window_hidden() {
    IS_HIDDEN.store(true, Ordering::SeqCst);
    set_efficiency_mode(true);
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(1200));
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
    use super::find_process_tree;
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32First, Process32Next, PROCESSENTRY32, TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::ProcessStatus::EmptyWorkingSet;
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, ProcessPowerThrottling, SetPriorityClass,
        SetProcessInformation, IDLE_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
        PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        PROCESS_POWER_THROTTLING_STATE, PROCESS_QUERY_LIMITED_INFORMATION,
        PROCESS_SET_INFORMATION, PROCESS_SET_QUOTA,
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

    fn snapshot_descendant_pids(root_pid: u32) -> Vec<u32> {
        // SAFETY: CreateToolhelp32Snapshot with TH32CS_SNAPPROCESS does not dereference pointers.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snapshot.is_null() || snapshot == INVALID_HANDLE_VALUE {
            return Vec::new();
        }
        let _guard = HandleGuard(snapshot);

        let mut entry: PROCESSENTRY32 = unsafe { std::mem::zeroed() };
        entry.dwSize = size_of::<PROCESSENTRY32>() as u32;

        let mut pairs = Vec::new();
        // SAFETY: `entry` has `dwSize` initialized to sizeof(PROCESSENTRY32).
        let mut ok = unsafe { Process32First(snapshot, &mut entry) };
        while ok != 0 {
            pairs.push((entry.th32ProcessID, entry.th32ParentProcessID));
            ok = unsafe { Process32Next(snapshot, &mut entry) };
        }

        find_process_tree(root_pid, &pairs)
    }

    fn open_descendant_handle(pid: u32) -> Option<HandleGuard> {
        let full_access =
            PROCESS_SET_INFORMATION | PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION;
        // SAFETY: OpenProcess returns null on failure; valid handles are wrapped in HandleGuard.
        let handle = unsafe { OpenProcess(full_access, 0, pid) };
        if !handle.is_null() {
            return Some(HandleGuard(handle));
        }

        // Fallback for tightly sandboxed WebView2 child processes that deny SET_QUOTA
        let fallback_access = PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION;
        let handle = unsafe { OpenProcess(fallback_access, 0, pid) };
        if !handle.is_null() {
            return Some(HandleGuard(handle));
        }

        None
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
        // Windows 11 Task Manager requires IDLE_PRIORITY_CLASS + EcoQoS to display the green leaf icon
        let priority = if enable {
            IDLE_PRIORITY_CLASS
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

        for pid in snapshot_descendant_pids(std::process::id()) {
            if let Some(guard) = open_descendant_handle(pid) {
                apply_eco_qos(guard.0, enable);
            }
        }
    }

    pub fn trim_memory_working_set() {
        // SAFETY: EmptyWorkingSet on the current process pseudo-handle is safe.
        unsafe {
            EmptyWorkingSet(GetCurrentProcess());
        }

        for pid in snapshot_descendant_pids(std::process::id()) {
            if let Some(guard) = open_descendant_handle(pid) {
                // SAFETY: `guard.0` is a valid process handle with SET_QUOTA | QUERY_LIMITED_INFORMATION.
                unsafe {
                    EmptyWorkingSet(guard.0);
                }
            }
        }
    }
}

/// Enable or disable Windows Efficiency Mode (EcoQoS) + priority throttling across the process tree.
pub fn set_efficiency_mode(enable: bool) {
    #[cfg(target_os = "windows")]
    win::set_efficiency_mode(enable);
    #[cfg(not(target_os = "windows"))]
    let _ = enable;
}

/// Trim working set RAM on WaLite and all its WebView2 child & grandchild processes.
pub fn trim_memory_working_set() {
    #[cfg(target_os = "windows")]
    win::trim_memory_working_set();
}

#[cfg(test)]
mod tests {
    use super::find_process_tree;

    #[test]
    fn collects_recursive_process_tree_without_cycles() {
        let entries = vec![
            (100, 1),   // main walite.exe
            (200, 100), // webview2 browser (child)
            (201, 200), // webview2 renderer (grandchild)
            (202, 200), // webview2 gpu (grandchild)
            (203, 201), // webview2 utility (great-grandchild)
            (300, 1),   // unrelated process
            (100, 202), // hypothetical cycle back to root
        ];
        let mut descendants = find_process_tree(100, &entries);
        descendants.sort_unstable();
        assert_eq!(descendants, vec![200, 201, 202, 203]);
    }
}
