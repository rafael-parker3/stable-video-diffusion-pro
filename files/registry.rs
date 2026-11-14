//! Windows registry read helpers for Stable Video Diffusion Pro.

pub const APP_KEY: &str = "Software\\Stable\\Stable Video Diffusion Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Stable Video Diffusion Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Stable Video Diffusion Pro") },
        RegValue { name: "Version",     value: String::from("v3.7.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Stable Video Diffusion Pro") },
        RegValue { name: "Publisher",       value: String::from("Stable") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Stable Video Diffusion Pro\\uninstall.exe\"") },
    ]
}
