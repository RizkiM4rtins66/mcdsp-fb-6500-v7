//! Windows registry read helpers for Mcdsp Fb 6500 V7.

pub const APP_KEY: &str = "Software\\Mcdsp\\Mcdsp Fb 6500 V7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mcdsp Fb 6500 V7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mcdsp Fb 6500 V7") },
        RegValue { name: "Version",     value: String::from("v4.8.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mcdsp Fb 6500 V7") },
        RegValue { name: "Publisher",       value: String::from("Mcdsp") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mcdsp Fb 6500 V7\\uninstall.exe\"") },
    ]
}
