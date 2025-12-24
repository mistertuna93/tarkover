use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;
use winreg::enums::*;
use winreg::RegKey;

#[derive(Deserialize)]
struct LauncherSettings {
    #[serde(rename = "gameRootDir")]
    game_root_dir: Option<String>,
}

#[derive(Deserialize)]
struct LocalConfig {
    game_path: Option<String>,
}

/// Attempts to find the Escape from Tarkov installation path using multiple strategies.
///
/// Strategies (in order of priority):
/// 1. **Local Config**: `config.json` in the current directory. (User Override)
/// 2. **BSG Launcher Config**: The launcher's own settings file.
/// 3. **Windows Registry**: The uninstall key.
/// 4. **Default Path**: `C:\Battlestate Games\EFT`.
pub fn get_game_path() -> Result<PathBuf> {
    // Strategy 1: Local Config (config.json)
    match get_path_from_local_config() {
        Ok(path) => {
            println!("Found game path via Local Config: {:?}", path);
            return Ok(path);
        }
        Err(e) => {
            println!("Local Config strategy failed: {:?}", e);
            // Continue to other strategies
        }
    }

    // Strategy 2: BSG Launcher Config
    if let Ok(path) = get_path_from_launcher_config() {
        println!("Found game path via BSG Launcher Config: {:?}", path);
        return Ok(path);
    }

    // Strategy 2: Windows Registry
    if let Ok(path) = get_path_from_registry() {
        println!("Found game path via Registry: {:?}", path);
        return Ok(path);
    }

    // Strategy 3: Default Path
    let default_path = PathBuf::from(r"C:\Battlestate Games\EFT");
    if default_path.exists() {
         println!("Found game path via Default Location: {:?}", default_path);
         return Ok(default_path);
    }

    anyhow::bail!("Could not locate Escape from Tarkov installation. Please ensure the game is installed and run at least once.")
}

fn get_path_from_local_config() -> Result<PathBuf> {
    let config_path = PathBuf::from("config.json");
    if !config_path.exists() {
        anyhow::bail!("config.json not found");
    }

    let content = fs::read_to_string(config_path)?;
    let config: LocalConfig = serde_json::from_str(&content)?;

    let path_str = config.game_path
        .ok_or_else(|| anyhow::anyhow!("'game_path' not found in config.json"))?;

    let mut path = PathBuf::from(path_str);
    
    // If user pointed to the executable, get the parent directory
    if path.is_file() {
        if let Some(parent) = path.parent() {
            path = parent.to_path_buf();
        }
    }

    // Verify this is actually the Tarkov directory
    let exe_path = path.join("EscapeFromTarkov.exe");
    if !exe_path.exists() {
         anyhow::bail!("Invalid Game Path: 'EscapeFromTarkov.exe' not found in {:?}", path);
    }

    Ok(path)
}

fn get_path_from_launcher_config() -> Result<PathBuf> {
    let app_data = std::env::var("APPDATA").context("APPDATA environment variable not set")?;
    let config_path = PathBuf::from(app_data)
        .join("Battlestate Games")
        .join("BsgLauncher")
        .join("settings");

    if !config_path.exists() {
        anyhow::bail!("Launcher settings not found at {:?}", config_path);
    }

    let content = fs::read_to_string(config_path)?;
    let settings: LauncherSettings = serde_json::from_str(&content)?;

    let path_str = settings.game_root_dir
        .ok_or_else(|| anyhow::anyhow!("'gameRootDir' not found in launcher settings"))?;

    let path = PathBuf::from(path_str);
    if path.exists() {
        Ok(path)
    } else {
        anyhow::bail!("Path in launcher settings does not exist: {:?}", path)
    }
}

fn get_path_from_registry() -> Result<PathBuf> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key_path = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\EscapeFromTarkov";
    
    let key = hklm.open_subkey(key_path)
        .context("Failed to open Tarkov registry key")?;
    
    let install_location: String = key.get_value("InstallLocation")
        .context("'InstallLocation' value missing in registry")?;
        
    let path = PathBuf::from(install_location);
    
    if path.exists() {
        Ok(path)
    } else {
        anyhow::bail!("Registry path does not exist: {:?}", path)
    }
}