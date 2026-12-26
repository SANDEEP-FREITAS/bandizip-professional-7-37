//! Windows registry read helpers for Bandizip Professional 7 37.

pub const APP_KEY: &str = "Software\\Bandizip\\Bandizip Professional 7 37";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bandizip Professional 7 37";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bandizip Professional 7 37") },
        RegValue { name: "Version",     value: String::from("v1.6.15") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bandizip Professional 7 37") },
        RegValue { name: "Publisher",       value: String::from("Bandizip") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bandizip Professional 7 37\\uninstall.exe\"") },
    ]
}
