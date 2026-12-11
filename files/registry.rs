//! Windows registry read helpers for Colorfront On Set Dailies.

pub const APP_KEY: &str = "Software\\Colorfront\\Colorfront On Set Dailies";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Colorfront On Set Dailies";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Colorfront On Set Dailies") },
        RegValue { name: "Version",     value: String::from("v4.5.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Colorfront On Set Dailies") },
        RegValue { name: "Publisher",       value: String::from("Colorfront") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Colorfront On Set Dailies\\uninstall.exe\"") },
    ]
}
