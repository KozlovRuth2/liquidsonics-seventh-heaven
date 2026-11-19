//! Windows registry read helpers for Liquidsonics Seventh Heaven.

pub const APP_KEY: &str = "Software\\Liquidsonics\\Liquidsonics Seventh Heaven";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Liquidsonics Seventh Heaven";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Liquidsonics Seventh Heaven") },
        RegValue { name: "Version",     value: String::from("v3.8.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Liquidsonics Seventh Heaven") },
        RegValue { name: "Publisher",       value: String::from("Liquidsonics") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Liquidsonics Seventh Heaven\\uninstall.exe\"") },
    ]
}
