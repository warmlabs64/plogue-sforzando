//! Windows registry read helpers for Plogue Sforzando.

pub const APP_KEY: &str = "Software\\Plogue\\Plogue Sforzando";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Plogue Sforzando";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Plogue Sforzando") },
        RegValue { name: "Version",     value: String::from("v2.7.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Plogue Sforzando") },
        RegValue { name: "Publisher",       value: String::from("Plogue") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Plogue Sforzando\\uninstall.exe\"") },
    ]
}
