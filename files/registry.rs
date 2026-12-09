//! Windows registry read helpers for Xflr5.

pub const APP_KEY: &str = "Software\\Xflr5\\Xflr5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Xflr5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Xflr5") },
        RegValue { name: "Version",     value: String::from("v2.6.15") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Xflr5") },
        RegValue { name: "Publisher",       value: String::from("Xflr5") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Xflr5\\uninstall.exe\"") },
    ]
}
