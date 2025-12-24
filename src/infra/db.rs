use anyhow::Result;
use surrealdb::engine::local::{Db, RocksDb};
use surrealdb::Surreal;

/// Initializes the embedded SurrealDB instance using RocksDB.
///
/// This function:
/// 1. Establishes a connection to the local database folder (`tarkover.db`).
/// 2. Selects the 'tarkover' namespace and 'core' database.
/// 3. Defines the schema for 'raid' and 'position' tables to ensure relationships.
pub async fn init_db() -> Result<Surreal<Db>> {
    // Initialize the RocksDB engine backed by a local folder
    let db = Surreal::new::<RocksDb>("tarkover.db").await?;

    // Select the namespace and database context
    db.use_ns("tarkover").use_db("core").await?;

    // Define schema definitions
    // 'raid' table stores the session metadata
    // 'position' table stores spatial data points, linked to a specific raid
    let schema_query = "
        DEFINE TABLE raid SCHEMALESS;
        DEFINE TABLE position SCHEMALESS;
        
        -- Ensure the 'raid' field in 'position' is a valid record link to the 'raid' table
        DEFINE FIELD raid ON TABLE position TYPE record<raid>;
    ";
    
    db.query(schema_query).await?;

    Ok(db)
}
