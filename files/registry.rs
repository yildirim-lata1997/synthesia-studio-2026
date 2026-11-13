//! Windows registry read helpers for Synthesia Studio 2026.

pub const APP_KEY: &str = "Software\\Synthesia\\Synthesia Studio 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Synthesia Studio 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Synthesia Studio 2026") },
        RegValue { name: "Version",     value: String::from("v2.3.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Synthesia Studio 2026") },
        RegValue { name: "Publisher",       value: String::from("Synthesia") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Synthesia Studio 2026\\uninstall.exe\"") },
    ]
}
