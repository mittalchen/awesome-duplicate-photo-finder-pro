//! Windows registry read helpers for Awesome Duplicate Photo Finder Pro.

pub const APP_KEY: &str = "Software\\Awesome\\Awesome Duplicate Photo Finder Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Awesome Duplicate Photo Finder Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Awesome Duplicate Photo Finder Pro") },
        RegValue { name: "Version",     value: String::from("v1.8.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Awesome Duplicate Photo Finder Pro") },
        RegValue { name: "Publisher",       value: String::from("Awesome") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Awesome Duplicate Photo Finder Pro\\uninstall.exe\"") },
    ]
}
