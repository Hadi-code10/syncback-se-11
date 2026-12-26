//! Windows registry read helpers for Syncback Se 11.

pub const APP_KEY: &str = "Software\\Syncback\\Syncback Se 11";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Syncback Se 11";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Syncback Se 11") },
        RegValue { name: "Version",     value: String::from("v1.0.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Syncback Se 11") },
        RegValue { name: "Publisher",       value: String::from("Syncback") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Syncback Se 11\\uninstall.exe\"") },
    ]
}
