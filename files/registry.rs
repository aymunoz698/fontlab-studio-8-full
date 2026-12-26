//! Windows registry read helpers for Fontlab Studio 8 Full.

pub const APP_KEY: &str = "Software\\Fontlab\\Fontlab Studio 8 Full";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fontlab Studio 8 Full";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fontlab Studio 8 Full") },
        RegValue { name: "Version",     value: String::from("v2.6.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fontlab Studio 8 Full") },
        RegValue { name: "Publisher",       value: String::from("Fontlab") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fontlab Studio 8 Full\\uninstall.exe\"") },
    ]
}
