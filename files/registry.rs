//! Windows registry read helpers for Webroot Wifi Security.

pub const APP_KEY: &str = "Software\\Webroot\\Webroot Wifi Security";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Webroot Wifi Security";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Webroot Wifi Security") },
        RegValue { name: "Version",     value: String::from("v4.7.28") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Webroot Wifi Security") },
        RegValue { name: "Publisher",       value: String::from("Webroot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Webroot Wifi Security\\uninstall.exe\"") },
    ]
}
