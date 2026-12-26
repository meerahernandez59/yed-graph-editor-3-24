//! Windows registry read helpers for Yed Graph Editor 3 24.

pub const APP_KEY: &str = "Software\\Yed\\Yed Graph Editor 3 24";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Yed Graph Editor 3 24";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Yed Graph Editor 3 24") },
        RegValue { name: "Version",     value: String::from("v2.8.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Yed Graph Editor 3 24") },
        RegValue { name: "Publisher",       value: String::from("Yed") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Yed Graph Editor 3 24\\uninstall.exe\"") },
    ]
}
