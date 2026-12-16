//! The program a template is linked to: the presence shows only while it runs.

/// The file name the user means, whether they typed it or picked a whole path.
pub fn program_name(value: &str) -> Option<String> {
    let name = value.trim().rsplit(['\\', '/']).next()?.trim();
    (!name.is_empty()).then(|| name.to_string())
}

#[cfg(windows)]
pub fn is_running(program: &str) -> bool {
    use windows::Win32::{
        Foundation::CloseHandle,
        System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
    };

    let wanted = program.to_lowercase();
    let mut entry = PROCESSENTRY32W {
        dwSize: u32::try_from(size_of::<PROCESSENTRY32W>()).unwrap_or(u32::MAX),
        ..PROCESSENTRY32W::default()
    };
    // SAFETY: a snapshot of the running processes, walked with an entry of the size it states,
    // then closed.
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return false;
        };
        let mut found = false;
        let mut more = Process32FirstW(snapshot, &raw mut entry).is_ok();
        while more && !found {
            let length = entry
                .szExeFile
                .iter()
                .position(|&unit| unit == 0)
                .unwrap_or(entry.szExeFile.len());
            found = String::from_utf16_lossy(&entry.szExeFile[..length]).to_lowercase() == wanted;
            more = Process32NextW(snapshot, &raw mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
        found
    }
}

#[cfg(not(windows))]
pub fn is_running(_: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_file_name() {
        assert_eq!(program_name(" obs64.exe "), Some("obs64.exe".into()));
        assert_eq!(
            program_name(r"C:\Program Files\obs-studio\bin\64bit\obs64.exe"),
            Some("obs64.exe".into())
        );
        assert_eq!(program_name(""), None);
        assert_eq!(program_name(r"C:\Games\"), None);
    }

    #[cfg(windows)]
    #[test]
    fn finds_a_running_program_whatever_its_case() {
        let own = std::env::current_exe().unwrap();
        let name = own.file_name().unwrap().to_string_lossy().to_uppercase();
        assert!(is_running(&name));
        assert!(!is_running("no-such-program-arthex.exe"));
    }
}
