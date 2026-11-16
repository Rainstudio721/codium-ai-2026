//! Windows registry read helpers for Codium Ai 2026.

pub const APP_KEY: &str = "Software\\Codium\\Codium Ai 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Codium Ai 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Codium Ai 2026") },
        RegValue { name: "Version",     value: String::from("v4.8.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Codium Ai 2026") },
        RegValue { name: "Publisher",       value: String::from("Codium") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Codium Ai 2026\\uninstall.exe\"") },
    ]
}
