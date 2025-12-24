use regex::Regex;
use std::sync::OnceLock;

/// Represents distinct events relevant to the intelligence engine.
#[derive(Debug, PartialEq, Clone)]
pub enum TarkovEvent {
    RaidStart,
    WorldSpawn,
    Kill,
    RaidEnd,
    Other(String), // For unhandled messages that we still want to log or inspect
}

/// Structured representation of a single log line.
#[derive(Debug)]
pub struct LogEntry {
    pub date: String,
    pub time: String,
    pub message: String,
    pub event: TarkovEvent,
}

/// Parses a raw log line into a structured LogEntry.
///
/// Uses a Regex to split the standard Tarkov log format:
/// `YYYY-MM-DD HH:MM:SS.mmm|Message...`
///
/// # Arguments
/// * `line` - A string slice containing a single log line.
///
/// # Returns
/// * `Option<LogEntry>` - The parsed entry, or None if the format didn't match.
pub fn parse_line(line: &str) -> Option<LogEntry> {
    // Initialize Regex only once for performance
    static LOG_REGEX: OnceLock<Regex> = OnceLock::new();
    let re = LOG_REGEX.get_or_init(|| {
        // Regex pattern matches: Date Time|Message
        // Example: 2023-12-23 12:00:00.123|TRACE-NetworkGameCreate...
        Regex::new(r"(?P<date>^\d{4}-\d{2}-\d{2}) (?P<time>\d{2}:\d{2}:\d{2}\.\d{3})\|(?P<message>.+$)")
            .expect("Invalid Regex Pattern")
    });

    let caps = re.captures(line)?;
    
    let date = caps.name("date")?.as_str().to_string();
    let time = caps.name("time")?.as_str().to_string();
    let message = caps.name("message")?.as_str().to_string();

    // Categorize the event based on the message content
    // These patterns trigger specific state changes in the engine
    let event = if message.contains("TRACE-NetworkGameCreate") {
        TarkovEvent::RaidStart
    } else if message.contains("WorldSpawn") {
        TarkovEvent::WorldSpawn
    } else if message.contains("Kill") { 
        // Note: Real kill logs often have more complex structure, this is a basic catch-all
        TarkovEvent::Kill
    } else if message.contains("RaidEnd") { 
        // Note: Exact string for RaidEnd needs verification from logs, using placeholder
        TarkovEvent::RaidEnd
    } else {
        TarkovEvent::Other(message.clone())
    };

    Some(LogEntry {
        date,
        time,
        message,
        event,
    })
}
