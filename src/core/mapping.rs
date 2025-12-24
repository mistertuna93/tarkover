/// Normalizes internal map names to their corresponding asset IDs.
///
/// The game uses internal bundle names (e.g., "Interchange") that often do not match
/// the filenames of the static map assets (e.g., "shopping_mall").
///
/// # Arguments
/// * `raw_id` - The raw map name from the game logs or memory.
///
/// # Returns
/// * `String` - The normalized ID suitable for loading map assets from the `assets/` folder.
pub fn normalize_map_id(raw_id: &str) -> String {
    // Convert to lowercase to ensure case-insensitive matching
    match raw_id.to_lowercase().as_str() {
        "interchange" => "shopping_mall".to_string(),
        "customs" => "bigmap".to_string(),
        "reserve" => "rezerv_base".to_string(),
        // Factory has day and night variants sharing the same map
        "factory4_day" | "factory4_night" => "factory".to_string(), 
        "woods" => "woods".to_string(),
        "shoreline" => "shoreline".to_string(),
        "lighthouse" => "lighthouse".to_string(),
        "tarkovstreets" => "tarkovstreets".to_string(),
        "sandbox" => "sandbox".to_string(), // Ground Zero
        "laboratory" => "laboratory".to_string(), // Labs
        _ => raw_id.to_string(), // Fallback to original if unknown
    }
}
