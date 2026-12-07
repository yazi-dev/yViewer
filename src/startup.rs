use winreg::{RegKey, enums::HKEY_CURRENT_USER};

pub fn set(enabled: bool, relay: bool) -> Result<(), String> {
    let current = RegKey::predef(HKEY_CURRENT_USER);
    let (run, _) = current.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
        .map_err(|error| error.to_string())?;
    if enabled {
        let path = std::env::current_exe().map_err(|error| error.to_string())?;
        let command = format!("\"{}\" --autostart{}", path.display(), if relay { " --relay" } else { "" });
        run.set_value("yViewer", &command).map_err(|error| error.to_string())
    } else {
        match run.delete_value("yViewer") { Ok(()) => Ok(()), Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()), Err(error) => Err(error.to_string()) }
    }
}
