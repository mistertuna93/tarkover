#!/bin/bash

# Define the target directory on the Windows C Drive
TARGET_PATH="/mnt/c/Users/Charl/Documents/tarkover"

# Create the directory structure
echo "Creating directory structure at $TARGET_PATH..."
mkdir -p "$TARGET_PATH/src/core"
mkdir -p "$TARGET_PATH/src/infra"
mkdir -p "$TARGET_PATH/src/ui/components"
mkdir -p "$TARGET_PATH/assets/maps"
mkdir -p "$TARGET_PATH/tests"

cd "$TARGET_PATH"

# Initialize Cargo project
echo "Initializing Cargo project..."
cat <<EOF > Cargo.toml
[package]
name = "tarkover"
version = "0.1.0"
edition = "2021"

[dependencies]
# UI and HUD
dioxus = { version = "0.5", features = ["desktop"] }
tailwind-fuse = "0.3"

# Database
surrealdb = { version = "1.0", features = ["kv-rocksdb"] }

# System / IO
notify = "6.1"
linemux = "0.3"
regex = "1.10"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.35", features = ["full"] }
winreg = "0.51" # Specifically for Windows path discovery

[dev-dependencies]
anyhow = "1.0"
EOF

# Create initial mod files with educational annotations
echo "Generating annotated boilerplate..."

cat <<EOF > src/core/mod.rs
/// Core module contains the pure business logic of the application.
/// It is decoupled from the UI and Database to ensure that the coordinate
/// math and log parsing logic can be tested in isolation.
pub mod spatial;
pub mod parser;
EOF

cat <<EOF > src/infra/mod.rs
/// Infra module handles communication with the outside world.
/// This includes file system watchers, Windows Registry lookups,
/// and SurrealDB persistence.
pub mod db;
pub mod watcher;
pub mod registry;
EOF

cat <<EOF > src/main.rs
use dioxus::prelude::*;

/// Entry point for the Tarkover application.
/// This function initializes the Dioxus Desktop window and 
/// spawns the background threads for log monitoring.
fn main() {
    dioxus_desktop::launch(app);
}

fn app(cx: Scope) -> Element {
    render! {
        div { class: "bg-slate-900 text-white p-4",
            h1 { "Tarkover Intelligence HUD" }
            p { "Initializing local-first engine..." }
        }
    }
}
EOF

echo "Scaffolding complete. Project is ready at $TARGET_PATH"
