use dioxus::desktop::{Config, WindowBuilder};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_LAYERED, WS_EX_TRANSPARENT,
};

/// Configures the Dioxus Desktop window for a HUD overlay.
///
/// Sets transparency, always-on-top, and removes decorations to make it look like an overlay.
pub fn get_config() -> Config {
    Config::new()
        .with_window(
            WindowBuilder::new()
                .with_transparent(true)
                .with_always_on_top(true)
                .with_decorations(false)
                .with_title("Tarkover HUD")
        )
        // Embed compiled Tailwind CSS directly
        .with_custom_head(format!(r#"<style>{}</style>"#, include_str!("../../public/tailwind.css")))
}

/// Applies Win32 styles to make the window transparent to mouse clicks.
///
/// This allows the user to interact with the game *through* the overlay.
/// It adds `WS_EX_TRANSPARENT` and `WS_EX_LAYERED` to the extended window styles.
///
/// # Safety
/// This function uses unsafe Win32 API calls (`GetWindowLongPtrW`, `SetWindowLongPtrW`).
pub unsafe fn make_clickthrough(hwnd: isize) {
    let hwnd = HWND(hwnd);
    
    // Get current extended window styles
    let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
    
    // Add Click-Through style
    // WS_EX_LAYERED (0x80000) is often required for transparency
    // WS_EX_TRANSPARENT (0x20) makes mouse events pass through the window to the game underneath
    let new_style = style | (WS_EX_LAYERED.0 as isize) | (WS_EX_TRANSPARENT.0 as isize);
    
    SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style);
}
