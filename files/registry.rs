//! Windows registry read helpers for Docker Desktop Business.

pub const APP_KEY: &str = "Software\\Docker\\Docker Desktop Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Docker Desktop Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Docker Desktop Business") },
        RegValue { name: "Version",     value: String::from("v1.3.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Docker Desktop Business") },
        RegValue { name: "Publisher",       value: String::from("Docker") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Docker Desktop Business\\uninstall.exe\"") },
    ]
}
