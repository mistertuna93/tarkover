#![allow(non_snake_case)]

use dioxus::prelude::*;
use dioxus::prelude::LaunchBuilder;
use std::time::Duration;
use tokio::time::sleep;
use serde::Deserialize;

mod core;
mod infra;
mod ui;

use infra::{db, discovery, watcher};
use ui::{
    overlay, 
    layout::MainLayout,
    components::{map::Map, nav::{TabBar, BottomBar, Tab}}
};

fn main() {
    LaunchBuilder::desktop()
        .with_cfg(overlay::get_config())
        .launch(App);
}

#[derive(Clone, Debug, PartialEq)]
struct PlayerState {
    x: f64,
    z: f64, 
    yaw: f64,
    map: String,
}

#[derive(Deserialize)]
struct PositionResult {
    x: f64,
    y: f64,
    z: f64,
    yaw: f64,
}

fn App() -> Element {
    let player_state = use_signal(|| PlayerState { 
        x: 0.0, 
        z: 0.0, 
        yaw: 0.0, 
        map: "customs".to_string() 
    });

    let mut active_tab = use_signal(|| Tab::Map);

    use_hook(|| {
        let mut state_setter = player_state;
        spawn(async move {
            println!("Initializing Backend Systems...");
            
            let db = match db::init_db().await {
                Ok(d) => d,
                Err(e) => { eprintln!("CRITICAL: DB Init Failed: {e}"); return; }
            };
            
            let game_path = match discovery::get_game_path() {
                Ok(p) => p,
                Err(e) => { eprintln!("CRITICAL: Game Path Discovery Failed: {e}"); return; }
            };

            let screenshots_path = game_path.join("Screenshots"); 
            let db_watch = db.clone();
            let game_path_clone = game_path.clone();
            
            tokio::spawn(async move {
                if let Err(e) = watcher::start_watchers(db_watch, game_path_clone, screenshots_path).await {
                     eprintln!("Watcher Error: {e}");
                }
            });
            
            println!("Backend Initialized. Starting UI Polling Loop.");

            loop {
                 match db.query("SELECT * FROM position ORDER BY timestamp DESC LIMIT 1").await {
                     Ok(mut response) => {
                         if let Ok(results) = response.take::<Vec<PositionResult>>(0) {
                             if let Some(pos) = results.first() {
                                 state_setter.set(PlayerState {
                                     x: pos.x,
                                     z: pos.z, 
                                     yaw: pos.yaw,
                                     map: "customs".to_string(), 
                                 });
                             }
                         }
                     }
                     Err(e) => eprintln!("Polling Error: {e}"),
                 }
                 sleep(Duration::from_millis(100)).await;
            }
        });
    });

    rsx! {
        div {
            class: "font-nerd text-ui-text-primary",
            MainLayout {
                header: rsx! {
                    TabBar {
                        active_tab: active_tab(),
                        on_tab_change: move |tab| active_tab.set(tab),
                    }
                },
                footer: rsx! {
                    BottomBar {}
                },
                
                // Content Background
                div {
                    class: "w-full h-full bg-ui-bg-active/40 backdrop-blur-md",
                    
                    match active_tab() {
                        Tab::Map => rsx! {
                            Map {
                                x: player_state().x,
                                z: player_state().z, 
                                yaw: player_state().yaw,
                                map_id: player_state().map.clone()
                            }
                        },
                        Tab::Tasks => rsx! {
                            div { class: "p-8 text-ui-text-primary", "ACTIVE TASKS - COMING SOON" }
                        },
                        Tab::Items => rsx! {
                            div { class: "p-8 text-ui-text-primary", "ITEM TRACKER - COMING SOON" }
                        },
                        Tab::Stats => rsx! {
                            div { class: "p-8 text-ui-text-primary", "SESSION STATS - COMING SOON" }
                        },
                    }
                }
            }
        }
    }
}