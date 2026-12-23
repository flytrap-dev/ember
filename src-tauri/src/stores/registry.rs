use std::path::PathBuf;
use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
};
use winreg::RegKey;

const VIEWS: [u32; 2] = [KEY_WOW64_32KEY, KEY_WOW64_64KEY];

pub fn text(key: &RegKey, name: &str) -> Option<String> {
    let value: String = key.get_value(name).ok()?;
    let trimmed = value.trim_matches(['"', ' ', '\0']);
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

pub fn path(key: &RegKey, name: &str) -> Option<PathBuf> {
    text(key, name).map(|value| PathBuf::from(value.replace('/', "\\")))
}

pub fn machine_subkeys(parent: &str) -> Vec<(String, RegKey)> {
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    let mut found = Vec::new();
    for view in VIEWS {
        let Ok(root) = machine.open_subkey_with_flags(parent, KEY_READ | view) else {
            continue;
        };
        for name in root.enum_keys().flatten() {
            if let Ok(key) = root.open_subkey_with_flags(&name, KEY_READ | view) {
                found.push((name, key));
            }
        }
    }
    found
}

pub fn uninstall_entries() -> Vec<(String, RegKey)> {
    const PARENT: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall";
    let mut found = machine_subkeys(PARENT);
    if let Ok(root) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(PARENT) {
        for name in root.enum_keys().flatten() {
            if let Ok(key) = root.open_subkey(&name) {
                found.push((name, key));
            }
        }
    }
    found
}
