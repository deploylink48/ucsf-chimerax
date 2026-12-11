//! Windows registry read helpers for Ucsf Chimerax.

pub const APP_KEY: &str = "Software\\Ucsf\\Ucsf Chimerax";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ucsf Chimerax";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ucsf Chimerax") },
        RegValue { name: "Version",     value: String::from("v1.2.28") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ucsf Chimerax") },
        RegValue { name: "Publisher",       value: String::from("Ucsf") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ucsf Chimerax\\uninstall.exe\"") },
    ]
}
