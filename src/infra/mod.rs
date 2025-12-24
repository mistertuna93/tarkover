/// Infra module handles communication with the outside world.
/// This includes file system watchers, Windows Registry lookups,
/// and SurrealDB persistence.
pub mod db;
pub mod watcher;
pub mod discovery;
