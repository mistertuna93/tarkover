To ensure the **Gemini CLI** and **CodeRabbit** can generate a pixel-perfect UI, we need a **UI Specification Document** (or a new section in `GEMINI.md`). This describes the visual tokens and structural layout in the "Tarkov Industrial" aesthetic.

Below is the raw markdown for a **UI_SPEC.md** file. This file uses specific Tailwind values and Dioxus component logic to replicate the image you provided.

---

### UI_SPEC.md

```markdown
# UI Specification: Tarkover HUD

## 1. Visual Identity & Color Palette
The UI must use a "Tactical Industrial" theme, characterized by dark desaturated grays, sharp angles, and amber highlights.

| Element | Hex Code | Tailwind Class | Usage |
| :--- | :--- | :--- | :--- |
| **Primary Background** | `#1A1A1A` | `bg-[#1A1A1A]` | Main window backdrop (semi-transparent) |
| **Header/Footer Bar** | `#0D0D0D` | `bg-[#0D0D0D]` | Top and bottom persistent bars |
| **Accent Amber** | `#E2A329` | `text-[#E2A329]` | Selected tabs, active icons, alerts |
| **Muted Text** | `#9A9A9A` | `text-[#9A9A9A]` | Inactive tabs, metadata |
| **Border Slate** | `#2D2D2D` | `border-[#2D2D2D]`| Grid lines and button outlines |

## 2. Structural Layout

### A. Top Navigation Bar (The "Tab System")
- **Shape:** Rectangular with a "clipped" or "notched" feel.
- **Dioxus Logic:** A horizontal flex container (`flex-row`).
- **Tab Styling:** - **Inactive:** Transparent background, `text-[#9A9A9A]`, uppercase bold text, hover effect `bg-[#FFFFFF10]`.
    - **Active:** Bottom border (2px) in `Accent Amber` OR a subtle amber gradient background (`bg-gradient-to-t from-[#E2A32933] to-transparent`).
- **Items:** `OVERALL`, `INFO`, `HEALTH`, `SKILLS`, `MAP`, `TASKS`.

### B. Bottom Utility Bar (The "Global Controller")
- **Shape:** Solid black bar with a slight top border.
- **Global Buttons:**
    - `HELP (F1)`: Far left. Triggers hotkey modal.
    - `SETTINGS`: Center-left. Toggles settings menu.
    - `OVERLAY MODE`: Center-right. Toggles `Click-Thru` via Win32 API calls.
    - `STATUS`: Far right. Shows raid status (e.g., "IN RAID - CUSTOMS").
- **Button Styling:** - `bg-[#2D2D2D]` background with a 1px border.
    - Padding: `px-4 py-1`.
    - Hover: Amber glow on text.

### C. Grid & Modal Styling (The "Popup Engine")
- **Backdrop:** `bg-[#000000CC]` (80% opacity blur).
- **Grid Layout:** 64px x 64px cells defined via `grid-cols-X`.
- **Borders:** Every cell has a 1px solid `#2D2D2D` border to replicate the inventory grid.

## 3. Dioxus Component Definitions

### Component: `TarkovButton`
```rust
rsx! {
    button {
        class: "border border-[#2D2D2D] bg-[#1A1A1A] hover:border-[#E2A329] text-[#9A9A9A] hover:text-[#E2A329] px-4 py-1 uppercase text-xs tracking-widest transition-all",
        onclick: move |_| { /* logic */ },
        {label}
    }
}

```

### Component: `TarkovTab`

```rust
rsx! {
    div {
        class: if is_active { "border-b-2 border-[#E2A329] text-[#E2A329]" } else { "text-[#9A9A9A]" },
        class: "px-6 py-2 cursor-pointer uppercase font-bold text-sm hover:bg-[#FFFFFF05]",
        onclick: move |_| { /* set_active_page */ },
        {name}
    }
}

```

## 4. Overlay Behavior Instructions

* **Window Transparency:** The Dioxus window must have a background of `rgba(0,0,0,0.6)` to allow game visibility.
* **Blur:** Apply `backdrop-blur-md` to the main container for a high-end glass-morphism effect that mimics the game's menu depth.

```
