//! Windows registry read helpers for Epic Games Launcher Latest.

pub const APP_KEY: &str = "Software\\Epic\\Epic Games Launcher Latest";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Epic Games Launcher Latest";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Epic Games Launcher Latest") },
        RegValue { name: "Version",     value: String::from("v4.7.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Epic Games Launcher Latest") },
        RegValue { name: "Publisher",       value: String::from("Epic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Epic Games Launcher Latest\\uninstall.exe\"") },
    ]
}
