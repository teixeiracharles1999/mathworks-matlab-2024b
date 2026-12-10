//! Windows registry read helpers for Mathworks Matlab 2024B.

pub const APP_KEY: &str = "Software\\Mathworks\\Mathworks Matlab 2024B";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mathworks Matlab 2024B";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mathworks Matlab 2024B") },
        RegValue { name: "Version",     value: String::from("v4.0.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mathworks Matlab 2024B") },
        RegValue { name: "Publisher",       value: String::from("Mathworks") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mathworks Matlab 2024B\\uninstall.exe\"") },
    ]
}
