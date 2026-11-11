//! Windows registry read helpers for Typecast Ai Pro.

pub const APP_KEY: &str = "Software\\Typecast\\Typecast Ai Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Typecast Ai Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Typecast Ai Pro") },
        RegValue { name: "Version",     value: String::from("v3.7.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Typecast Ai Pro") },
        RegValue { name: "Publisher",       value: String::from("Typecast") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Typecast Ai Pro\\uninstall.exe\"") },
    ]
}
