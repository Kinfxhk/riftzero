use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LcuCredentials {
    pub pid: u32,
    pub port: u16,
    pub password: String,
    pub protocol: String,
    pub install_dir: PathBuf,
}

impl LcuCredentials {
    pub fn base_url(&self) -> String {
        format!(
            "{}://{}:{}",
            self.protocol,
            std::net::Ipv4Addr::LOCALHOST,
            self.port
        )
    }

    pub fn ws_url(&self) -> String {
        format!("wss://{}:{}/", std::net::Ipv4Addr::LOCALHOST, self.port)
    }

    pub fn auth_header(&self) -> String {
        use base64::Engine;
        let raw = format!("riot:{}", self.password);
        let b64 = base64::engine::general_purpose::STANDARD.encode(raw.as_bytes());
        format!("Basic {}", b64)
    }
}

pub fn parse_lockfile_content(content: &str, install_dir: PathBuf) -> Option<LcuCredentials> {
    let parts: Vec<&str> = content.trim().split(':').collect();
    if parts.len() != 5 || parts[4] != "https" {
        return None;
    }
    let pid = parts[1].parse::<u32>().ok()?;
    let port = parts[2].parse::<u16>().ok()?;
    let password = parts[3].to_string();
    let protocol = parts[4].to_string();
    if password.is_empty() || port == 0 || pid == 0 {
        return None;
    }
    Some(LcuCredentials {
        pid,
        port,
        password,
        protocol,
        install_dir,
    })
}

fn read_lockfile_in_dir(dir: &Path) -> Option<LcuCredentials> {
    let lf = dir.join("lockfile");
    if !lf.exists() {
        return None;
    }
    // On Windows, LeagueClient holds lockfile with FILE_SHARE_READ | FILE_SHARE_WRITE;
    // standard std::fs::read_to_string opens with share read/write/delete in Rust std.
    let content = std::fs::read_to_string(&lf).ok()?;
    let creds = parse_lockfile_content(&content, dir.to_path_buf())?;
    if !is_lcu_pid_alive(creds.pid) {
        return None;
    }
    Some(creds)
}

/// Validates that the PID recorded in `lockfile` is genuinely alive and belongs to League Client,
/// preventing stale lockfiles left behind after a client crash from holding RiftZero "connected".
pub fn is_lcu_pid_alive(pid: u32) -> bool {
    #[cfg(windows)]
    if pid == 0 {
        return false;
    }
    #[cfg(windows)]
    {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
            QueryFullProcessImageNameW,
        };
        const STILL_ACTIVE: u32 = 259;

        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return false;
            }
            let mut exit_code: u32 = 0;
            let alive = GetExitCodeProcess(h, &mut exit_code) != 0 && exit_code == STILL_ACTIVE;
            let mut name_ok = false;
            if alive {
                let mut buf = [0u16; 512];
                let mut sz = buf.len() as u32;
                if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut sz) != 0 && sz > 0 {
                    let img = OsString::from_wide(&buf[..sz as usize])
                        .to_string_lossy()
                        .to_lowercase();
                    name_ok = img.ends_with("\\leagueclient.exe")
                        || img.ends_with("\\leagueclientux.exe");
                }
            }
            CloseHandle(h);
            alive && name_ok
        }
    }
    #[cfg(not(windows))]
    {
        pid != 0
    }
}

/// Discovers active League Client credentials purely via lockfile & safe process image path.
/// Zero ReadProcessMemory calls, metadata only.
pub fn discover_lcu(custom_lol_path: &str) -> Option<LcuCredentials> {
    // 1. User-specified custom directory (normalize quotes & Riot Games / Riot Client parent folders)
    let cleaned = custom_lol_path
        .trim()
        .trim_matches(|c| c == '"' || c == '\'');
    if !cleaned.is_empty() {
        let p = PathBuf::from(cleaned);
        let mut custom_candidates = vec![p.clone(), p.join("League of Legends")];
        if let Some(parent) = p.parent() {
            custom_candidates.push(parent.join("League of Legends"));
        }
        for dir in custom_candidates {
            if let Some(c) = read_lockfile_in_dir(&dir) {
                return Some(c);
            }
        }
    }

    // 2. Active process executable directory (Windows ToolHelp32 + QueryFullProcessImageNameW)
    #[cfg(windows)]
    if let Some(dir) = find_league_dir_from_running_process()
        && let Some(c) = read_lockfile_in_dir(&dir)
    {
        return Some(c);
    }

    // 3. Standard Riot install paths
    let mut candidates: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        for drive in 'C'..='Z' {
            candidates.push(PathBuf::from(format!(
                "{}:\\Riot Games\\League of Legends",
                drive
            )));
            candidates.push(PathBuf::from(format!(
                "{}:\\Program Files\\Riot Games\\League of Legends",
                drive
            )));
            candidates.push(PathBuf::from(format!(
                "{}:\\Games\\Riot Games\\League of Legends",
                drive
            )));
        }
    }
    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from(
            "/Applications/League of Legends.app/Contents/LoL",
        ));
    }

    for dir in candidates {
        if let Some(c) = read_lockfile_in_dir(&dir) {
            return Some(c);
        }
    }

    None
}

#[cfg(windows)]
fn find_league_dir_from_running_process() -> Option<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };

    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE || snapshot.is_null() {
            return None;
        }

        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        let mut found_dir: Option<PathBuf> = None;
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let exe_name = OsString::from_wide(&entry.szExeFile[..len])
                    .to_string_lossy()
                    .to_lowercase();

                if exe_name == "leagueclientux.exe" || exe_name == "leagueclient.exe" {
                    let proc_handle =
                        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
                    if !proc_handle.is_null() {
                        let mut buf = [0u16; 1024];
                        let mut size = buf.len() as u32;
                        let ok =
                            QueryFullProcessImageNameW(proc_handle, 0, buf.as_mut_ptr(), &mut size);
                        CloseHandle(proc_handle);
                        if ok != 0 && size > 0 {
                            let full = PathBuf::from(OsString::from_wide(&buf[..size as usize]));
                            if let Some(parent) = full.parent() {
                                found_dir = Some(parent.to_path_buf());
                                break;
                            }
                        }
                    }
                }

                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);
        found_dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_lockfile() {
        let raw = "LeagueClient:12345:54321:abcDEF_123:https";
        let creds =
            parse_lockfile_content(raw, PathBuf::from("League of Legends")).expect("should parse");
        assert_eq!(creds.pid, 12345);
        assert_eq!(creds.port, 54321);
        assert_eq!(creds.password, "abcDEF_123");
        assert_eq!(creds.protocol, "https");
        assert!(creds.auth_header().starts_with("Basic "));
    }
}
