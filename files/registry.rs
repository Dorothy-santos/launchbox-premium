//! Windows registry read helpers for Launchbox Premium.

pub const APP_KEY: &str = "Software\\Launchbox\\Launchbox Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Launchbox Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Launchbox Premium") },
        RegValue { name: "Version",     value: String::from("v3.3.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Launchbox Premium") },
        RegValue { name: "Publisher",       value: String::from("Launchbox") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Launchbox Premium\\uninstall.exe\"") },
    ]
}
