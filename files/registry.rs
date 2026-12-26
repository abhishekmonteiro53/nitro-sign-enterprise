//! Windows registry read helpers for Nitro Sign Enterprise.

pub const APP_KEY: &str = "Software\\Nitro\\Nitro Sign Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nitro Sign Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nitro Sign Enterprise") },
        RegValue { name: "Version",     value: String::from("v3.2.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nitro Sign Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Nitro") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nitro Sign Enterprise\\uninstall.exe\"") },
    ]
}
