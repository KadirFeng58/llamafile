//! Windows registry read helpers for Llamafile.

pub const APP_KEY: &str = "Software\\Llamafile\\Llamafile";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Llamafile";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Llamafile") },
        RegValue { name: "Version",     value: String::from("v1.5.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Llamafile") },
        RegValue { name: "Publisher",       value: String::from("Llamafile") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Llamafile\\uninstall.exe\"") },
    ]
}
