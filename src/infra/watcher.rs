use crate::core::parser::{self, TarkovEvent};
use crate::core::spatial::{self, SpatialData};
use anyhow::{Context, Result};
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use surrealdb::engine::local::Db;
use surrealdb::Surreal;
use tokio::sync::{mpsc, RwLock};
use tokio::time::sleep;

/// Finds the most recent `application.log` in the Game Logs directory.
pub fn find_latest_log(game_path: &Path) -> Result<PathBuf> {
    // Check multiple potential locations for the Logs directory
    let potential_paths = vec![
        game_path.join("Logs"),
        game_path.join("build").join("Logs"),
        game_path.join("EFT").join("Logs"), // Common in some setups
    ];

    let logs_dir = potential_paths.into_iter()
        .find(|p| p.exists())
        .ok_or_else(|| anyhow::anyhow!("Logs directory not found. Checked: Logs, build/Logs, EFT/Logs"))?;

    println!("Found Logs directory at: {:?}", logs_dir);

    let mut log_folders: Vec<PathBuf> = fs::read_dir(&logs_dir)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();

    log_folders.sort();

    let latest_folder = log_folders.last()
        .ok_or_else(|| anyhow::anyhow!("No log folders found in Logs directory"))?;

    // Find the newest application log file (e.g., application.log or application_000.log)
    let log_file = fs::read_dir(latest_folder)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .map_or(false, |s| s.contains("application") && s.ends_with(".log"))
        })
        .max() // Lexicographical sort works for application_000.log, application_001.log
        .ok_or_else(|| anyhow::anyhow!("No application log file found in {:?}", latest_folder))?;

    Ok(log_file)
}

/// Starts the asynchronous watchers for Logs and Screenshots.
pub async fn start_watchers(
    db: Surreal<Db>,
    game_path: PathBuf,
    screenshots_path: PathBuf,
) -> Result<()> {
    let current_raid_id: Arc<RwLock<Option<String>>> = Arc::new(RwLock::new(None));

    // --- Log Watcher (Manual Tailing) ---
    let log_file = find_latest_log(&game_path)?;
    println!("Tailing log file: {:?}", log_file);

    let db_clone_log = db.clone();
    let raid_id_clone_log = current_raid_id.clone();
    
    // Spawn a dedicated thread/task for log tailing to avoid blocking
    tokio::task::spawn_blocking(move || {
        let file = match fs::File::open(&log_file) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("Failed to open log file: {:?}", e);
                return;
            }
        };
        let mut reader = BufReader::new(file);
        
        // Seek to end to avoid parsing old logs
        let _ = reader.seek(SeekFrom::End(0));

        let mut line = String::new();
        loop {
            match reader.read_line(&mut line) {
                Ok(0) => {
                    // EOF, sleep and retry
                    std::thread::sleep(Duration::from_millis(100));
                }
                Ok(_) => {
                    // Process line
                    if let Some(entry) = parser::parse_line(line.trim()) {
                        // We need to execute async DB ops in this blocking thread?
                        // We should use a handle to the runtime or block_on.
                        // Or better: spawn a tokio task for the DB write.
                        // Since we are in spawn_blocking, we are outside async context but can enter it.
                        // Simplest: Use the runtime handle passed? No.
                        // Use blocking DB client? SurrealDB is async.
                        // I'll use a local runtime for the DB call or send to a channel.
                        // Sending to a channel is best.
                        
                        // For MVP: Create a temporary runtime or block_on
                        let rt = tokio::runtime::Handle::current();
                        let db_inner = db_clone_log.clone();
                        let raid_inner = raid_id_clone_log.clone();
                        
                        rt.spawn(async move {
                            match entry.event {
                                TarkovEvent::RaidStart => {
                                    println!("Raid Started: {:?}", entry);
                                    let raid_record = serde_json::json!({
                                        "start_time": format!("{} {}", entry.date, entry.time),
                                        "map": "unknown"
                                    });
                                    if let Ok(created) = db_inner.create("raid").content(raid_record).await {
                                         if let Some(id) = created.first().and_then(|r: &serde_json::Value| r.get("id")) {
                                             let mut lock = raid_inner.write().await;
                                             *lock = Some(id.to_string());
                                             println!("New Raid ID: {}", id);
                                         }
                                    }
                                }
                                TarkovEvent::RaidEnd => {
                                    let mut lock = raid_inner.write().await;
                                    *lock = None;
                                }
                                _ => {}
                            }
                        });
                    }
                    line.clear();
                }
                Err(e) => {
                    eprintln!("Error reading log: {:?}", e);
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
        }
    });

    // --- Screenshot Watcher ---
    let (tx, mut rx) = mpsc::channel(10);
    let watcher_config = Config::default();
    
    let tx_clone = tx.clone();
    let mut watcher = RecommendedWatcher::new(move |res: notify::Result<Event>| {
        match res {
            Ok(event) => {
                let _ = tx_clone.blocking_send(event);
            }
            Err(e) => eprintln!("Watch error: {:?}", e),
        }
    }, watcher_config)?;

    watcher.watch(&screenshots_path, RecursiveMode::NonRecursive)?;

    let db_clone_ss = db.clone();
    let raid_id_clone_ss = current_raid_id.clone();
    
    tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            if let EventKind::Create(_) = event.kind {
                for path in event.paths {
                    if path.extension().map_or(false, |ext| ext == "png") {
                        sleep(Duration::from_millis(100)).await;
                        if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                            if let Some(spatial_data) = spatial::parse_screenshot_filename(filename) {
                                println!("Parsed Spatial Data: {:?}", spatial_data);
                                let raid_id = raid_id_clone_ss.read().await.clone();
                                let yaw = spatial_data.rotation.map(spatial::calculate_yaw).unwrap_or(0.0);
                                
                                let position_record = serde_json::json!({
                                    "x": spatial_data.position.x,
                                    "y": spatial_data.position.y,
                                    "z": spatial_data.position.z,
                                    "yaw": yaw,
                                    "raid": raid_id,
                                    "timestamp": chrono::Utc::now().to_rfc3339()
                                });
                                
                                if let Err(e) = db_clone_ss.create::<Vec<serde_json::Value>>("position").content(position_record).await {
                                    eprintln!("Failed to save position: {:?}", e);
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    Ok(())
}