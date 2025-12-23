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
