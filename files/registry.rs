//! Windows registry read helpers for Langfuse Evals.

pub const APP_KEY: &str = "Software\\Langfuse\\Langfuse Evals";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Langfuse Evals";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Langfuse Evals") },
        RegValue { name: "Version",     value: String::from("v2.3.19") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Langfuse Evals") },
        RegValue { name: "Publisher",       value: String::from("Langfuse") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Langfuse Evals\\uninstall.exe\"") },
    ]
}
