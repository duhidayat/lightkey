//! Windows registry read helpers for Lightkey.

pub const APP_KEY: &str = "Software\\Lightkey\\Lightkey";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lightkey";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lightkey") },
        RegValue { name: "Version",     value: String::from("v4.4.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lightkey") },
        RegValue { name: "Publisher",       value: String::from("Lightkey") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lightkey\\uninstall.exe\"") },
    ]
}
