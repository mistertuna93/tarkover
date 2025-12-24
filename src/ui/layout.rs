use dioxus::prelude::*;

#[component]
pub fn MainLayout(
    header: Element,
    footer: Element,
    children: Element,
) -> Element {
    rsx! {
        div {
            // Full screen container, flex column
            class: "flex flex-col w-screen h-screen overflow-hidden bg-transparent font-sans text-white",
            
            // Header: Fixed height, anchored top
            div {
                class: "flex-none z-50 w-full",
                {header}
            }
            
            // Content: Fills remaining space
            div {
                class: "flex-1 relative overflow-hidden w-full bg-[#1A1A1A]/40 backdrop-blur-sm",
                {children}
            }
            
            // Footer: Fixed height, anchored bottom
            div {
                class: "flex-none z-50 w-full",
                {footer}
            }
        }
    }
}
