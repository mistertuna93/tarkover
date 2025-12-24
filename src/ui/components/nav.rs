use dioxus::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tab {
    Map,
    Tasks,
    Items,
    Stats,
}

impl Tab {
    pub fn label(&self) -> &'static str {
        match self {
            Tab::Map => "MAP",
            Tab::Tasks => "TASKS",
            Tab::Items => "ITEMS",
            Tab::Stats => "STATS",
        }
    }
    
    pub fn icon(&self) -> &'static str {
        match self {
            Tab::Map => "\u{ee68}",
            Tab::Tasks => "\u{f0ae}",
            Tab::Items => "\u{f1a1e}",
            Tab::Stats => "\u{f0996}",
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum Anchor {
    Left,
    Right,
}

#[component]
pub fn UiButton(
    label: String,
    icon: Option<String>,
    on_click: EventHandler<()>,
) -> Element {
    rsx! {
        div {
            class: "
                relative cursor-pointer group select-none h-6 px-3 flex items-center justify-center
                bg-ui-bg-inactive hover:bg-ui-bg-sec border border-ui-bg-sec transition-colors duration-150
            ",
            onclick: move |_| on_click.call(()),
            
            if let Some(ic) = icon {
                div { class: "mr-1.5 font-nerd text-[10px] text-ui-text-primary", "{ic}" }
            }

            div {
                class: "font-bold text-[10px] uppercase tracking-wider text-ui-text-primary group-hover:text-ui-accent-2",
                {label}
            }
        }
    }
}

#[component]
pub fn TabButton(
    label: String, 
    icon: String,
    is_active: bool, 
    anchor: Anchor, 
    z_index: i32,
    on_select: EventHandler<()>
) -> Element {
    let text_color = if is_active { "text-ui-text-primary" } else { "text-ui-text-active" };
    
    let bg_class = if is_active { 
        "bg-gradient-to-b from-[#56614a] to-[#414A37]" 
    } else { 
        "bg-gradient-to-b from-[#353a2f] to-[#282C23]" 
    };
    
    // Select the appropriate highlight classes
    let body_highlight = if is_active { "highlight-body-active" } else { "highlight-body-inactive" };
    let tail_highlight = if is_active { "highlight-tail-active" } else { "highlight-tail-inactive" };

    rsx! {
        div {
            class: "relative flex flex-row items-stretch cursor-pointer group select-none -ml-10 h-8 min-w-[130px]",
            style: "z-index: {z_index}; filter: drop-shadow(4px 4px 6px rgba(0,0,0,0.8));",
            onclick: move |_| on_select.call(()),
            
            // Part 1: Main Body
            div {
                class: "flex-1 rounded-l-lg px-4 flex items-center justify-center {bg_class} {body_highlight}",
                
                div {
                    class: "flex flex-row items-center font-bold text-xs uppercase tracking-wider {text_color}",
                    div { class: "mr-2 font-nerd text-sm", "{icon}" }
                    span { "{label}" }
                }
            }
            
            // Part 2: Slanted Tail
            div {
                class: "w-6 h-full {bg_class} {tail_highlight}",
                style: "clip-path: polygon(0 0, 0 100%, 100% 100%); margin-left: -1px;",
            }
            
            // Active Indicator
            if is_active {
                div {
                    // Added gradient to fade the left side (from-transparent)
                    class: "absolute bottom-0 left-0 w-full h-[2px] z-30 bg-gradient-to-r from-transparent via-ui-accent-2/80 to-ui-accent-2 rounded-bl-lg",
                    style: "clip-path: polygon(0 0, calc(100% - 24px) 0, 100% 100%, 0 100%);"
                }
            }
        }
    }
}

#[component]
pub fn TabBar(active_tab: Tab, on_tab_change: EventHandler<Tab>) -> Element {
    let tabs = vec![
        Tab::Map,
        Tab::Tasks,
        Tab::Items,
        Tab::Stats,
    ];

    rsx! {
        div {
            class: "w-full h-10 flex flex-row items-end pl-12 pb-0 bg-ui-bg-inactive/90 backdrop-blur-md border-b border-ui-bg-sec",
            
            for (i, tab) in tabs.into_iter().enumerate() {
                TabButton {
                    label: tab.label().to_string(),
                    icon: tab.icon().to_string(),
                    is_active: active_tab == tab,
                    anchor: Anchor::Left,
                    z_index: if active_tab == tab { 100 } else { (50 - i) as i32 }, 
                    on_select: move |_| on_tab_change.call(tab),
                }
            }
        }
    }
}

#[component]
pub fn BottomBar() -> Element {
    rsx! {
        div {
            class: "w-full flex flex-row items-center justify-between px-2 bg-ui-bg-inactive/90 backdrop-blur-md border-t border-ui-bg-sec h-8",
            div { class: "flex-1" }
            div { 
                class: "flex-none h-6 px-4 flex items-center justify-center border border-ui-bg-sec bg-ui-bg-active text-ui-text-primary text-[10px] font-bold tracking-widest",
                "ONLINE" 
            }
            div {
                class: "flex-1 flex flex-row justify-end gap-2",
                UiButton { label: "HELP (F1)".to_string(), icon: None, on_click: move |_| {} }
                UiButton { label: "SETTINGS".to_string(), icon: Some("".to_string()), on_click: move |_| {} }
                UiButton { label: "OVERLAY".to_string(), icon: Some("".to_string()), on_click: move |_| {} }
            }
        }
    }
}