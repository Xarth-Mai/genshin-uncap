use std::path::{Path, PathBuf};

pub const GAME_NAMES: [&str; 2] = ["YuanShen.exe", "GenshinImpact.exe"];

pub fn same_path(a: &Path, b: &Path) -> bool {
    a.as_os_str()
        .as_encoded_bytes()
        .eq_ignore_ascii_case(b.as_os_str().as_encoded_bytes())
}

pub fn file(path: &Path, label: &str) -> Result<PathBuf, String> {
    let actual = std::fs::canonicalize(path).map_err(|e| format!("{label} {path:?}: {e}"))?;
    if !actual.is_file() {
        return Err(format!("{label} is not a file: {actual:?}"));
    }
    Ok(actual)
}

pub fn launcher_root(path: &Path) -> Result<PathBuf, String> {
    let actual =
        std::fs::canonicalize(path).map_err(|e| format!("launcher directory {path:?}: {e}"))?;
    if !actual.is_dir() {
        return Err(format!("launcher path is not a directory: {actual:?}"));
    }
    Ok(actual)
}

fn candidates(paths: impl IntoIterator<Item = PathBuf>) -> Result<Option<PathBuf>, String> {
    let mut found = Vec::new();
    for path in paths {
        if !path.is_file() {
            continue;
        }
        let path = file(&path, "game path")?;
        if !found
            .iter()
            .any(|previous: &PathBuf| same_path(previous, &path))
        {
            found.push(path);
        }
    }
    match found.len() {
        0 => Ok(None),
        1 => Ok(found.pop()),
        _ => Err(format!(
            "multiple game installations found: {found:?}; specify --game"
        )),
    }
}

fn standard(root: &Path) -> Result<Option<PathBuf>, String> {
    let dir = root.join("games").join("Genshin Impact Game");
    candidates(GAME_NAMES.iter().map(|name| dir.join(name)))
}

fn nearby(root: &Path) -> Result<Option<PathBuf>, String> {
    let games = root.join("games");
    let dirs = match std::fs::read_dir(&games) {
        Ok(dirs) => dirs,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("read games directory {games:?}: {e}")),
    };
    let mut paths = Vec::new();
    for entry in dirs {
        let entry = entry.map_err(|e| format!("enumerate games directory: {e}"))?;
        if entry
            .file_type()
            .map_err(|e| format!("game directory type: {e}"))?
            .is_dir()
        {
            paths.extend(GAME_NAMES.iter().map(|name| entry.path().join(name)));
        }
    }
    candidates(paths)
}

#[cfg(windows)]
fn registered(keys: [(&str, &str); 2]) -> Result<Option<PathBuf>, String> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::{Foundation::*, System::Registry::*};

    let mut paths = Vec::new();
    for (key, name) in keys {
        let key: Vec<u16> = key.encode_utf16().chain(Some(0)).collect();
        let mut buffer = vec![0u16; 32768];
        let mut size = (buffer.len() * 2) as u32;
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                windows_sys::core::w!("GameInstallPath"),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if matches!(
            status,
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND | ERROR_UNSUPPORTED_TYPE | ERROR_MORE_DATA
        ) {
            continue;
        }
        if status != ERROR_SUCCESS {
            return Err(format!(
                "read GameInstallPath: {}",
                std::io::Error::from_raw_os_error(status as i32)
            ));
        }
        if size as usize > buffer.len() * 2 || !size.is_multiple_of(2) {
            continue;
        }
        let value = &buffer[..size as usize / 2];
        let end = value.iter().position(|&c| c == 0).unwrap_or(value.len());
        if end > 0 && value[end..].iter().all(|&c| c == 0) {
            let dir = PathBuf::from(OsString::from_wide(&value[..end]));
            if dir.is_absolute() {
                paths.push(dir.join(name));
            }
        }
    }
    candidates(paths)
}

#[cfg(windows)]
pub fn direct_game(root: &Path) -> Result<(PathBuf, &'static str), String> {
    if let Some(path) = standard(root)? {
        return Ok((path, "standard launcher directory"));
    }
    if let Some(path) = registered([
        (r"Software\miHoYo\HYP\1_1\hk4e_cn", GAME_NAMES[0]),
        (r"Software\Cognosphere\HYP\1_1\hk4e_global", GAME_NAMES[1]),
    ])? {
        return Ok((path, "launcher registry"));
    }
    if let Some(path) = nearby(root)? {
        return Ok((path, "launcher games directory"));
    }
    Err("game installation not found; specify --game or use --autostart 0".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_and_nearby_paths_reject_ambiguity() {
        let root = std::env::temp_dir().join(
            format!(
                "genshin-uncap-discovery-{}-{:?}",
                std::process::id(),
                std::time::SystemTime::now()
            )
            .replace(':', "_"),
        );
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(root.clone());
        let dir = root.join("games").join("Genshin Impact Game");
        std::fs::create_dir_all(&dir).unwrap();
        assert!(standard(&root).unwrap().is_none());
        let cn = dir.join(GAME_NAMES[0]);
        std::fs::write(&cn, []).unwrap();
        assert_eq!(
            standard(&root).unwrap(),
            Some(std::fs::canonicalize(&cn).unwrap())
        );
        std::fs::write(dir.join(GAME_NAMES[1]), []).unwrap();
        assert!(standard(&root).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
        let other = root.join("games").join("自定义 游戏");
        std::fs::create_dir_all(&other).unwrap();
        let global = other.join(GAME_NAMES[1]);
        std::fs::write(&global, []).unwrap();
        assert_eq!(
            nearby(&root).unwrap(),
            Some(std::fs::canonicalize(&global).unwrap())
        );
        assert!(file(&other, "game path").is_err());
        assert!(launcher_root(&global).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn registry_discovery_skips_invalid_records_and_rejects_two_clients() {
        use std::process::Command;
        let suffix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let id = format!("genshin-uncap-{}-{suffix}", std::process::id());
        let root = std::env::temp_dir().join(&id);
        std::fs::create_dir(&root).unwrap();
        let key = format!(r"Software\{id}");
        let cn = format!(r"{key}\cn");
        let global = format!(r"{key}\global");
        let discover = || registered([(&cn, GAME_NAMES[0]), (&global, GAME_NAMES[1])]);
        let set = |subkey: &str, kind: &str, value: &Path| {
            assert!(
                Command::new("reg.exe")
                    .args([
                        "add",
                        &format!(r"HKCU\{subkey}"),
                        "/v",
                        "GameInstallPath",
                        "/t",
                        kind,
                        "/d"
                    ])
                    .arg(value)
                    .arg("/f")
                    .status()
                    .unwrap()
                    .success()
            );
        };
        for name in GAME_NAMES {
            std::fs::write(root.join(name), []).unwrap();
        }
        set(&cn, "REG_DWORD", Path::new("1"));
        set(&global, "REG_SZ", &root);
        assert_eq!(
            discover().unwrap(),
            Some(root.join(GAME_NAMES[1]).canonicalize().unwrap())
        );
        set(&cn, "REG_SZ", &root);
        assert!(discover().is_err());
        set(&global, "REG_SZ", Path::new("relative"));
        assert_eq!(
            discover().unwrap(),
            Some(root.join(GAME_NAMES[0]).canonicalize().unwrap())
        );
        assert!(
            Command::new("reg.exe")
                .args(["delete", &format!(r"HKCU\{key}"), "/f"])
                .status()
                .unwrap()
                .success()
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
