//! Windows registry read helpers for Bitwarden Portable Desktop.

pub const APP_KEY: &str = "Software\\Bitwarden\\Bitwarden Portable Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bitwarden Portable Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bitwarden Portable Desktop") },
        RegValue { name: "Version",     value: String::from("v4.1.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bitwarden Portable Desktop") },
        RegValue { name: "Publisher",       value: String::from("Bitwarden") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bitwarden Portable Desktop\\uninstall.exe\"") },
    ]
}
