//! Windows registry read helpers for Wolfram Alpha Notebook Edition.

pub const APP_KEY: &str = "Software\\Wolfram\\Wolfram Alpha Notebook Edition";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wolfram Alpha Notebook Edition";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wolfram Alpha Notebook Edition") },
        RegValue { name: "Version",     value: String::from("v3.7.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wolfram Alpha Notebook Edition") },
        RegValue { name: "Publisher",       value: String::from("Wolfram") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wolfram Alpha Notebook Edition\\uninstall.exe\"") },
    ]
}
