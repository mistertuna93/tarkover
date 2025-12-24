use dioxus::prelude::*;

#[component]
pub fn Map(x: f64, z: f64, yaw: f64, map_id: String) -> Element {
    // Note: Tarkov coordinates are X (East/West), Y (Height), Z (North/South).
    // For a 2D Top-Down map, we care about X and Z.
    // The 'y' prop passed here represents the Game's Z coordinate.
    
    // Logic: Player is always center of screen. Map moves underneath.
    // Transform: Translate map by (-x, -z).
    // Note: We need a scale factor. Tarkov maps are huge. 
    // Let's assume 1 unit = 1 pixel for now, or add a scale multiplier.
    let scale = 1.0; 

    // We center the view, so we need to offset by half screen? 
    // Easier to rely on Flexbox centering for the container and just translate the image.
    
    rsx! {
        div {
            class: "relative w-full h-full overflow-hidden bg-gray-900",
            
            // HUD Info Panel
            div {
                class: "absolute top-4 left-4 text-green-400 font-mono text-sm z-50 bg-black/80 p-3 rounded border border-green-800",
                div { "MAP: {map_id.to_uppercase()}" }
                div { "POS: {x:.1}, {z:.1}" }
                div { "HDG: {yaw:.0}°" }
            }

            // Map Layer (Moves opposite to player)
            div {
                class: "absolute w-full h-full flex items-center justify-center",
                
                img {
                    // Dioxus Desktop resolves paths relative to the executable or CWD
                    src: format!("assets/maps/{}.png", map_id),
                    class: "max-w-none opacity-80 transition-transform duration-75 ease-linear",
                    // Invert coordinates because if player moves Right (X+), Map must move Left (X-)
                    style: "transform: scale({scale}) translate({-x}px, {z}px) rotate(0deg);", 
                    // Note: 'z' might need inversion depending on map coordinate system (Unity Z+ is North)
                }
                
                // Player Marker (Always Centered)
                // Arrow shape using borders
                div {
                    class: "absolute w-0 h-0 z-10",
                    style: "
                        border-left: 10px solid transparent;
                        border-right: 10px solid transparent;
                        border-bottom: 20px solid #00ff00;
                        filter: drop-shadow(0 0 4px rgba(0,255,0,0.5));
                        transform: rotate({yaw}deg);
                    ",
                }
            }
        }
    }
}
