//! Windows registry read helpers for Ample Sound Bass P Iii.

pub const APP_KEY: &str = "Software\\Ample\\Ample Sound Bass P Iii";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ample Sound Bass P Iii";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ample Sound Bass P Iii") },
        RegValue { name: "Version",     value: String::from("v2.3.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ample Sound Bass P Iii") },
        RegValue { name: "Publisher",       value: String::from("Ample") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ample Sound Bass P Iii\\uninstall.exe\"") },
    ]
}
