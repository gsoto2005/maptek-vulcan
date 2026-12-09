//! Windows registry read helpers for Maptek Vulcan.

pub const APP_KEY: &str = "Software\\Maptek\\Maptek Vulcan";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Maptek Vulcan";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Maptek Vulcan") },
        RegValue { name: "Version",     value: String::from("v2.1.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Maptek Vulcan") },
        RegValue { name: "Publisher",       value: String::from("Maptek") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Maptek Vulcan\\uninstall.exe\"") },
    ]
}
