//! Windows registry read helpers for Acdsee Luxea Video Editor 7.

pub const APP_KEY: &str = "Software\\Acdsee\\Acdsee Luxea Video Editor 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Acdsee Luxea Video Editor 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Acdsee Luxea Video Editor 7") },
        RegValue { name: "Version",     value: String::from("v4.0.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Acdsee Luxea Video Editor 7") },
        RegValue { name: "Publisher",       value: String::from("Acdsee") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Acdsee Luxea Video Editor 7\\uninstall.exe\"") },
    ]
}
