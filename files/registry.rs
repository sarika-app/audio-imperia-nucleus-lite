//! Windows registry read helpers for Audio Imperia Nucleus Lite.

pub const APP_KEY: &str = "Software\\Audio\\Audio Imperia Nucleus Lite";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Audio Imperia Nucleus Lite";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Audio Imperia Nucleus Lite") },
        RegValue { name: "Version",     value: String::from("v4.8.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Audio Imperia Nucleus Lite") },
        RegValue { name: "Publisher",       value: String::from("Audio") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Audio Imperia Nucleus Lite\\uninstall.exe\"") },
    ]
}
