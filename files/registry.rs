//! Windows registry read helpers for Keyshot Enterprise 2024.

pub const APP_KEY: &str = "Software\\Keyshot\\Keyshot Enterprise 2024";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Keyshot Enterprise 2024";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Keyshot Enterprise 2024") },
        RegValue { name: "Version",     value: String::from("v3.4.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Keyshot Enterprise 2024") },
        RegValue { name: "Publisher",       value: String::from("Keyshot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Keyshot Enterprise 2024\\uninstall.exe\"") },
    ]
}
