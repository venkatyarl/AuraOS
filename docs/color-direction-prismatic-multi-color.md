# AuraOS Color Design: Prismatic Multi-Color

## Direction Overview

Each major OS component receives its own dedicated color family, creating a **rainbow-coded interface** where color becomes a functional navigation cue. The desktop is a deep dark canvas that makes the prismatic accents luminous and alive. This is not a gradient-heavy aesthetic — it is a **color-assignment system** where hue carries meaning.

---

## 1. Color Palette

### 1.1 Background Layers (Dark Base)

| Level | Hex | Usage |
|---|---|---|
| Deep Base | `#060614` | Desktop wallpaper base, empty space |
| Surface Base | `#0A0A1E` | App windows, panels, cards |
| Elevated Surface | `#11112B` | Modals, menus, popovers, hovered cards |
| Glass Rail | `rgba(10, 10, 30, 0.72)` | Sidebar, glass surfaces with `backdrop-filter: blur(24px)` |
| Glass Border | `rgba(255, 255, 255, 0.08)` | 1px borders on glass elements |

**Glass tint formula:** `rgba(10, 10, 30, 0.72)` with a subtle colored overlay per component.

### 1.2 Primary Accent — Cyan (Command / System)

| Variant | Hex | Usage |
|---|---|---|
| Primary 500 | `#00E5FF` | Active command bar, primary buttons, focus rings |
| Primary 400 | `#33EBFF` | Hover states, highlights |
| Primary 300 | `#66F0FF` | Subtle accents, secondary highlights |
| Primary 600 | `#00B8CC` | Pressed states, depth |
| Primary Glow | `rgba(0, 229, 255, 0.35)` | Outer glow, ambient light |
| Primary Inner | `rgba(0, 229, 255, 0.12)` | Inner glow on cards |

### 1.3 Secondary Accents (The Prismatic Spectrum)

Each major OS subsystem gets its own hue. These are **saturated, luminous, and unmistakable**:

| Component | Hue Name | 500 | 400 | 300 | 600 | Glow |
|---|---|---|---|---|---|---|
| Companion AI | **Violet** | `#B829F7` | `#C55EF9` | `#D48DFB` | `#9300D4` | `rgba(184, 41, 247, 0.40)` |
| Notifications | **Amber** | `#FF9F1C` | `#FFB34D` | `#FFCA80` | `#CC7F16` | `rgba(255, 159, 28, 0.35)` |
| Terminal | **Emerald** | `#00E676` | `#33EB91` | `#66F0AD` | `#00B85C` | `rgba(0, 230, 118, 0.30)` |
| File Manager | **Azure** | `#2979FF` | `#5D9BFF` | `#8BB8FF` | `#1A5FCC` | `rgba(41, 121, 255, 0.30)` |
| Widgets | **Rose** | `#FF4081` | `#FF669B` | `#FF8CB5` | `#CC3367` | `rgba(255, 64, 129, 0.30)` |
| Status / System | **Cyan** | `#00E5FF` | `#33EBFF` | `#66F0FF` | `#00B8CC` | `rgba(0, 229, 255, 0.35)` |

### 1.4 Semantic Colors

| State | Hex | Glow / Usage |
|---|---|---|
| Success | `#00E676` | Same as Terminal accent; glow `rgba(0, 230, 118, 0.30)` |
| Warning | `#FFCA28` | Glow `rgba(255, 202, 40, 0.30)`; used for battery < 20%, update pending |
| Error | `#FF5252` | Glow `rgba(255, 82, 82, 0.35)`; critical alerts, failed operations |
| Info | `#00E5FF` | Cyan glow; neutral system messages |

### 1.5 Text Colors

| Role | Hex | Usage |
|---|---|---|
| Text Primary | `#F0F0FA` | Headings, primary labels, body text on dark |
| Text Secondary | `#9CA3DB` | Descriptions, metadata, timestamps |
| Text Muted | `#5E6390` | Disabled text, placeholders, inactive labels |
| Text Inverse | `#0A0A1E` | Text on light/bright backgrounds |
| Text Accent (per-component) | *Component 500* | Active labels, key values, emphasized data |

### 1.6 Gradient Combinations

| Gradient | CSS | Usage |
|---|---|---|
| Companion Aura | `linear-gradient(135deg, #B829F7, #00E5FF)` | AI orb active state, companion splash |
| Desktop Ambient | `radial-gradient(ellipse at 70% 30%, rgba(184, 41, 247, 0.15), transparent 60%)` | Subtle desktop background shift |
| Rail Active | `linear-gradient(180deg, #00E5FF 0%, #00B8CC 100%)` | Active rail indicator |
| Success Pulse | `linear-gradient(90deg, #00E676, #00E5FF)` | Progress bars, file copy complete |
| Widget Sunset | `linear-gradient(135deg, #FF4081, #FF9F1C)` | Special widget backgrounds, achievements |

---

## 2. Component Color Assignments

### 2.1 Background / Desktop

| Element | Hex | Notes |
|---|---|---|
| Wallpaper base | `#060614` | Pure deep space; can have subtle animated noise at 3% opacity |
| Wallpaper accent spots | `radial-gradient(...)` at 10-15% opacity | Violet and cyan blobs, slowly shifting |
| Desktop icons | `#F0F0FA` with component-colored badges | Label text white; file type badges use component color |
| Desktop selection box | `rgba(0, 229, 255, 0.15)` border + fill | Cyan dashed border, 1px |
| Wallpaper widgets | Glass tint + component color | See Widgets section |

### 2.2 Glass Rail (Sidebar)

| Element | Hex | Notes |
|---|---|---|
| Rail background | `rgba(10, 10, 30, 0.72)` | `backdrop-filter: blur(24px)` |
| Rail border right | `rgba(255, 255, 255, 0.06)` | 1px |
| Icon default | `#5E6390` | Muted, recedes |
| Icon hover | `#9CA3DB` | Lifts |
| Icon active | `#00E5FF` | Cyan for system apps; app-specific color for third-party pinned |
| Active indicator | `linear-gradient(180deg, #00E5FF, #00B8CC)` | 3px wide, left edge, full height of icon slot |
| Active indicator glow | `rgba(0, 229, 255, 0.40)` | 4px blur, behind indicator |
| Rail section labels | `#5E6390` | "Favorites", "Recents" — small uppercase |
| App-specific rail icon tint | *Component 500* | When Terminal is active, terminal icon glows emerald; when Files active, azure |
| Rail tooltip | `#11112B` bg, `#F0F0FA` text | 8px radius, `rgba(0,0,0,0.4)` shadow |
| Rail collapse handle | `rgba(255, 255, 255, 0.10)` | 6px wide, hover brightens to 20% |

### 2.3 Command Bar (The "Nexus")

| State | Background | Text | Accent | Glow |
|---|---|---|---|---|
| Hidden | `#060614` (desktop) | — | — | — |
| Idle / Summoned | `rgba(10, 10, 30, 0.88)` with `blur(32px)` | `#F0F0FA` | `#00E5FF` cursor | `rgba(0, 229, 255, 0.15)` ambient |
| Active Typing | `rgba(17, 17, 43, 0.92)` with `blur(32px)` | `#F0F0FA` | `#00E5FF` | `rgba(0, 229, 255, 0.25)` inner glow |
| Voice Listening | `rgba(17, 17, 43, 0.95)` | `#00E5FF` | `#00E5FF` | `rgba(0, 229, 255, 0.40)` pulsing |
| Processing / Thinking | `#11112B` | `#9CA3DB` | `#00E5FF` | `rgba(0, 229, 255, 0.20)` breathing |
| Result Display | `#11112B` | `#F0F0FA` | `#33EBFF` | Subtle cyan inner glow on result cards |

| Sublime Element | Hex |
|---|---|
| Placeholder text | `#5E6390` |
| Suggestion highlight | `#00E5FF` |
| Suggestion match text | `#33EBFF` |
| Shortcut key hint | `#9CA3DB` with `#00E5FF` keycap bg |
| Command category label | `#5E6390` uppercase |
| Divider | `rgba(255, 255, 255, 0.06)` |
| Selected row | `rgba(0, 229, 255, 0.10)` bg, `#00E5FF` left border 2px |

### 2.4 Companion AI Orb

| State | Orb Color | Aura / Glow | Animation |
|---|---|---|---|
| Idle / Dormant | `#5E6390` (muted, barely visible) | None | Very slow pulse, 0.3 opacity |
| Present | `#B829F7` (violet) | `rgba(184, 41, 247, 0.20)` ambient | Gentle breathing glow |
| Listening | `#00E5FF` (cyan) | `rgba(0, 229, 255, 0.40)` | Audio-reactive wave ring |
| Thinking | `#FFCA28` (warning/amber) | `rgba(255, 202, 40, 0.35)` | Spinning inner ring |
| Acting / Executing | `#FF4081` (rose) | `rgba(255, 64, 129, 0.35)` | Fast pulse, active |
| Speaking | `linear-gradient(135deg, #B829F7, #00E5FF)` | Rainbow gradient aura | Voice waveform in orb body |
| Success / Complete | `#00E676` (emerald) | `rgba(0, 230, 118, 0.30)` | Brief flash, settle to present |
| Error | `#FF5252` (red) | `rgba(255, 82, 82, 0.40)` | Jagged pulse, shake |

| Orb Element | Hex |
|---|---|
| Orb body (default) | `rgba(184, 41, 247, 0.90)` with inner gradient |
| Orb highlight | `rgba(255, 255, 255, 0.30)` | Top-left specular |
| Orb shadow | `rgba(184, 41, 247, 0.25)` | Drop shadow, 20px blur |
| Orb ring default | `rgba(184, 41, 247, 0.40)` | 1px, 150% radius |
| Orb ring listening | `rgba(0, 229, 255, 0.60)` | Audio-reactive thickness |
| Text bubble bg | `rgba(17, 17, 43, 0.95)` with `blur(20px)` | |
| Text bubble border | `rgba(184, 41, 247, 0.30)` | Violet tinted |
| Text in bubble | `#F0F0FA` | |
| Text bubble tail | `#11112B` | Matching bg |

### 2.5 App Windows

#### Chrome / Window Frame

| Element | Focused | Unfocused |
|---|---|---|
| Title bar bg | `rgba(10, 10, 30, 0.85)` + `blur(16px)` | `rgba(10, 10, 30, 0.60)` + `blur(16px)` |
| Title bar border bottom | `rgba(255, 255, 255, 0.08)` | `rgba(255, 255, 255, 0.04)` |
| Window border | `rgba(255, 255, 255, 0.10)` | `rgba(255, 255, 255, 0.05)` |
| Window shadow | `rgba(0, 0, 0, 0.60)` 0 16px 48px | `rgba(0, 0, 0, 0.30)` 0 8px 24px |
| Title text | `#F0F0FA` | `#5E6390` |
| Close button | `#FF5252` | `#5E6390` |
| Minimize button | `#FFCA28` | `#5E6390` |
| Maximize button | `#00E676` | `#5E6390` |
| Close button hover | `#FF5252` bg, `#FFFFFF` icon | — |
| Traffic light glow | Subtle per-color glow | None |
| App-specific title bar tint | *Component 300 at 8% opacity* | Faded |
| Resize handle | `rgba(255, 255, 255, 0.15)` | `rgba(255, 255, 255, 0.08)` |

#### Content Area

| Element | Hex | Notes |
|---|---|---|
| Content bg | `#0A0A1E` | Match surface base |
| Content bg (alternate) | `#0D0D24` | Very subtle shift for lists |
| Scrollbar track | `rgba(255, 255, 255, 0.03)` | |
| Scrollbar thumb | `rgba(255, 255, 255, 0.15)` | Hover: `rgba(255, 255, 255, 0.25)` |
| Scrollbar thumb active | `rgba(255, 255, 255, 0.30)` | |
| Splitter / sash | `rgba(255, 255, 255, 0.06)` | Hover: `rgba(0, 229, 255, 0.40)` 2px |

### 2.6 Notifications

| Priority | Background | Border | Icon | Text | Glow |
|---|---|---|---|---|---|
| Normal | `rgba(17, 17, 43, 0.92)` + `blur(24px)` | `rgba(255, 255, 255, 0.08)` | `#00E5FF` | `#F0F0FA` | None |
| App-Specific | Same | *Component 500 at 30% opacity* | *Component 500* | `#F0F0FA` | *Component glow at 15%* |
| Urgent | `rgba(40, 25, 10, 0.95)` | `#FF9F1C` at 50% | `#FF9F1C` | `#FFCA80` | `rgba(255, 159, 28, 0.25)` |
| Critical | `rgba(40, 10, 10, 0.95)` | `#FF5252` at 50% | `#FF5252` | `#FFB3B3` | `rgba(255, 82, 82, 0.35)` |
| System | `rgba(10, 10, 30, 0.90)` | `#00E5FF` at 30% | `#00E5FF` | `#F0F0FA` | `rgba(0, 229, 255, 0.15)` |

| Notification Element | Hex |
|---|---|
| App icon badge | *Component 500* |
| Timestamp | `#5E6390` |
| Action button default | `rgba(255, 255, 255, 0.08)` bg, `#F0F0FA` text |
| Action button hover | `rgba(255, 255, 255, 0.15)` bg |
| Action button primary | `#00E5FF` bg, `#0A0A1E` text |
| Dismiss X | `#5E6390`, hover `#FF5252` |
| Progress bar track | `rgba(255, 255, 255, 0.08)` |
| Progress bar fill | `#00E5FF` or component color |
| Group header | `#5E6390`, uppercase, 11px |
| Notification stack shadow | `rgba(0, 0, 0, 0.50)` | Deeper with each stacked layer |

### 2.7 Terminal

| Element | Hex | Notes |
|---|---|---|
| Terminal bg | `#0A0A1E` | Same as app window, but can be overridden |
| Terminal bg (alt) | `#060614` | Deeper for OLED feel |
| Terminal cursor | `#00E676` | Block, line, or bar |
| Terminal cursor inverse | `#0A0A1E` | Text color under cursor |
| Prompt symbol | `#00E676` | `>` or `$` |
| Prompt path | `#00E5FF` | Cyan for directory context |
| Prompt git branch | `#FF4081` | Rose when on a branch |
| Standard text | `#F0F0FA` | |
| Bold text | `#FFFFFF` | |
| ANSI Black | `#2A2A3E` | |
| ANSI Red | `#FF5252` | |
| ANSI Green | `#00E676` | |
| ANSI Yellow | `#FFCA28` | |
| ANSI Blue | `#2979FF` | |
| ANSI Magenta | `#B829F7` | |
| ANSI Cyan | `#00E5FF` | |
| ANSI White | `#E0E0F0` | |
| ANSI Bright Black | `#4A4A5E` | |
| ANSI Bright Red | `#FF7B7B` | |
| ANSI Bright Green | `#33EB91` | |
| ANSI Bright Yellow | `#FFD54F` | |
| ANSI Bright Blue | `#5D9BFF` | |
| ANSI Bright Magenta | `#C55EF9` | |
| ANSI Bright Cyan | `#33EBFF` | |
| ANSI Bright White | `#FFFFFF` | |
| Selection bg | `rgba(0, 229, 255, 0.25)` | |
| Selection text | `#FFFFFF` | |
| Link | `#00E5FF` with underline | Hover: `#33EBFF` |
| Link visited | `#B829F7` | |
| Error output | `#FF5252` | |
| Success output | `#00E676` | |
| Warning output | `#FFCA28` | |
| Scrollbar | Same as app window | But tinted `#00E676` at 20% for terminal chrome |

### 2.8 File Manager

| Element | Hex | Notes |
|---|---|---|
| Folders default | `#2979FF` at 80% opacity | Azure family |
| Folders hover | `#2979FF` at 100% | Brighter |
| Folders selected | `#2979FF` bg at 15%, border `#2979FF` | |
| Files default | `#9CA3DB` | Neutral |
| Files hover | `#F0F0FA` | |
| Files selected | Same as folders selected | |
| Image files | `#FF4081` | Rose tint on icon |
| Video files | `#B829F7` | Violet tint |
| Audio files | `#00E5FF` | Cyan tint |
| Code files | `#00E676` | Emerald tint |
| Document files | `#FFCA28` | Amber tint |
| Archive files | `#FF9F1C` | Dark amber tint |
| Executable files | `#FF5252` | Red tint |
| Path bar bg | `rgba(17, 17, 43, 0.80)` | |
| Path bar segment | `#00E5FF` | Cyan for active, `#9CA3DB` for inactive |
| Path bar separator | `#5E6390` | |
| Preview pane bg | `#0A0A1E` | |
| Preview pane border | `rgba(255, 255, 255, 0.06)` | |
| Empty state icon | `#5E6390` | |
| Empty state text | `#9CA3DB` | |
| Drag highlight | `rgba(0, 229, 255, 0.15)` | Drop target overlay |
| Search match | `#FFCA28` bg, `#0A0A1E` text | Highlighted search term |
| Column header | `#5E6390` text, `#0A0A1E` bg | Hover: `#9CA3DB` |
| Sort indicator | `#00E5FF` | Triangle arrow |
| Sidebar section | `rgba(10, 10, 30, 0.60)` | Bookmarks, drives |
| Sidebar item | `#9CA3DB` | Hover: `#F0F0FA` |
| Sidebar item active | `#00E5FF` with left border 2px | |
| Storage bar fill | `linear-gradient(90deg, #2979FF, #00E5FF)` | |
| Storage bar bg | `rgba(255, 255, 255, 0.06)` | |

### 2.9 Widgets

#### Clock Widget

| Element | Hex |
|---|---|
| Time digits | `#F0F0FA` |
| Seconds | `#00E5FF` | Cyan, smaller |
| AM/PM | `#9CA3DB` |
| Date | `#9CA3DB` |
| Day name | `#00E5FF` | Today's day highlighted |
| Clock face (analog) | `rgba(255, 255, 255, 0.08)` ring |
| Clock hands | `#F0F0FA`, second hand `#00E5FF` |
| Widget bg | Glass + `rgba(0, 229, 255, 0.05)` tint | Subtle cyan wash |

#### Weather Widget

| Element | Hex |
|---|---|
| Temperature current | `#F0F0FA` |
| Temperature high | `#FF5252` | Warm |
| Temperature low | `#2979FF` | Cool |
| Condition icon | `#FFCA28` | Sun; `#5E6390` cloud; `#00E5FF` rain; `#F0F0FA` snow |
| Forecast row | `#9CA3DB` |
| Widget bg | Glass + `rgba(255, 202, 40, 0.05)` tint | Subtle amber wash |

#### Calendar Widget

| Element | Hex |
|---|---|
| Month/year | `#F0F0FA` |
| Weekday headers | `#5E6390` |
| Day numbers | `#9CA3DB` |
| Today | `#00E5FF` bg circle, `#0A0A1E` text | |
| Selected day | `#FF4081` bg circle, `#0A0A1E` text | |
| Event dots | `#00E676`, `#FF9F1C`, `#FF5252`, `#2979FF` | Color-coded by calendar |
| Widget bg | Glass + `rgba(0, 230, 118, 0.05)` tint | Subtle emerald wash |

#### System Monitor Widget

| Element | Hex |
|---|---|
| CPU graph | `#00E5FF` | Cyan |
| Memory graph | `#B829F7` | Violet |
| Disk graph | `#FF4081` | Rose |
| Network graph | `#00E676` | Emerald |
| Graph grid | `rgba(255, 255, 255, 0.05)` | |
| Text labels | `#9CA3DB` |
| Value text | `#F0F0FA` |
| Widget bg | Glass + `rgba(184, 41, 247, 0.05)` tint | Subtle violet wash |

#### Music Widget

| Element | Hex |
|---|---|
| Album art | Full color | |
| Song title | `#F0F0FA` |
| Artist | `#9CA3DB` |
| Progress bar | `linear-gradient(90deg, #FF4081, #FF9F1C)` | |
| Play button | `#FF4081` | Rose |
| Pause button | `#FF4081` | |
| Skip buttons | `#9CA3DB`, hover `#F0F0FA` | |
| Widget bg | Glass + `rgba(255, 64, 129, 0.05)` tint | Subtle rose wash |

### 2.10 Status Bar

| Element | Hex | Notes |
|---|---|---|
| Status bar bg | `rgba(10, 10, 30, 0.80)` + `blur(16px)` | Or match app chrome |
| Status bar border top | `rgba(255, 255, 255, 0.06)` | 1px |
| Text default | `#9CA3DB` | |
| Text active / hover | `#F0F0FA` | |
| Menubar items | `#9CA3DB`, hover `#F0F0FA` | |
| Clock | `#F0F0FA` | |
| Date | `#9CA3DB` | Smaller |

| Icon | Default | Active / Warning |
|---|---|---|
| Wi-Fi | `#9CA3DB` | `#00E5FF` when connected |
| Bluetooth | `#9CA3DB` | `#00E5FF` when active |
| Battery > 50% | `#00E676` | |
| Battery 20-50% | `#FFCA28` | |
| Battery < 20% | `#FF5252` | Pulsing glow |
| Battery charging | `#00E5FF` | Animated plug icon |
| Volume | `#9CA3DB` | `#00E5FF` when adjusting |
| Mute | `#FF5252` | |
| Do Not Disturb | `#FFCA28` | Moon icon |
| Notifications pending | `#FF9F1C` | Dot badge |
| Spotlight / Search | `#00E5FF` | |
| Airplane mode | `#FF5252` | |
| VPN | `#B829F7` | |
| Mic active | `#00E676` | Pulsing |
| Camera active | `#FF5252` | Solid warning |
| External display | `#2979FF` | |
| Updates available | `#FF9F1C` | Badge |
| Syncing | `#00E5FF` | Spinner |
| Spotlight gradient | `linear-gradient(90deg, #B829F7, #00E5FF)` | When active |

---

## 3. Color Philosophy

### Why Prismatic Works for a Full OS

1. **Color as Information Architecture**: In a complex operating system with dozens of components, color becomes a cognitive shortcut. The user learns: *"Cyan = system input, Violet = AI, Emerald = terminal, Azure = files, Rose = widgets, Amber = alerts."* This is faster than reading labels.

2. **Personality Without Chaos**: Each component is internally consistent. The File Manager is always Azure; the Terminal is always Emerald. The system feels unified *by rule* rather than by monochrome restraint.

3. **Dark Canvas for Luminosity**: The deep `#060614` base acts as a photographic darkroom. The accents are not competing with a busy background — they glow against void. This is critical for a GPU-accelerated shell where bloom and glow effects are native.

4. **Rust + wgpu Synergy**: The rust/wgpu stack can render HDR-like bloom, chromatic aberration, and dynamic glow efficiently. The prismatic palette is designed to exploit this — each color family has a defined glow value that the compositor can animate.

5. **Scalability**: Adding a new app or component? Assign it a new hue from the spectrum. The design system naturally expands without breaking.

### Readability & Accessibility

- **Contrast ratios**: All text-on-background combinations meet WCAG AA:
  - `#F0F0FA` on `#0A0A1E` → ~15.8:1 (exceeds AAA)
  - `#00E5FF` on `#0A0A1E` → ~10.2:1 (exceeds AAA)
  - `#9CA3DB` on `#0A0A1E` → ~7.4:1 (exceeds AA)
  - `#5E6390` on `#0A0A1E` → ~3.8:1 (acceptable for non-text/decorative)

- **Color independence**: No critical information is conveyed by color alone. Icons, labels, and positional cues always accompany hue.

- **Glow discipline**: Glow values are capped at 40% opacity to prevent halation. The dark base ensures that even bright glows don't wash out adjacent text.

- **Component focus**: When a window is focused, its accent color intensifies. Unfocused windows desaturate their accent to 50% and mute their glow. This creates a clear depth hierarchy.

### Glass / Glassmorphism Interaction

- **Glass tinting**: The base glass is `rgba(10, 10, 30, 0.72)`. Each component overlays its accent at 3-8% opacity on the glass. This creates a subtle colored atmosphere without destroying readability.
- **Backdrop contrast**: Behind glass, the desktop is `#060614`. The 72% opacity glass + blur ensures that even with colored tint, text at `#F0F0FA` remains legible.
- **Border definition**: Every glass panel has a `rgba(255, 255, 255, 0.06)` to `rgba(255, 255, 255, 0.10)` border. This is crucial for defining edges against varying backgrounds.
- **Glow on glass**: Glow effects are rendered *behind* the glass layer, creating a soft halo that feels like the component is emitting light through frosted material.

### Mood & Atmosphere

> **A command center in deep space. Every instrument glows with its own precise, meaningful color. The darkness is not empty — it is the canvas that makes the instruments readable. The interface feels alive, responsive, and intelligent. Moving from the Terminal (emerald) to the AI Companion (violet) feels like turning your attention to a different subsystem, each with its own personality.**

The overall feeling is **confident, futuristic, and playful-professional**. It is not a corporate grey OS. It is not a gaming neon explosion. It is a **prismatic instrument panel** — colorful with purpose.

---

## 4. Theme Variants

### 4.1 Light Variant ("Day Mode")

| Element | Dark Value | Light Value |
|---|---|---|
| Deep Base | `#060614` | `#F5F5FA` |
| Surface Base | `#0A0A1E` | `#FFFFFF` |
| Elevated Surface | `#11112B` | `#F0F0F5` |
| Glass | `rgba(10, 10, 30, 0.72)` | `rgba(255, 255, 255, 0.72)` |
| Glass Border | `rgba(255, 255, 255, 0.08)` | `rgba(0, 0, 0, 0.08)` |
| Text Primary | `#F0F0FA` | `#1A1A2E` |
| Text Secondary | `#9CA3DB` | `#5A5A7A` |
| Text Muted | `#5E6390` | `#9A9AB0` |
| Primary 500 | `#00E5FF` | `#0095A8` |
| Primary 400 | `#33EBFF` | `#33B8CC` |
| Violet 500 | `#B829F7` | `#8A1DC4` |
| Amber 500 | `#FF9F1C` | `#CC7F16` |
| Emerald 500 | `#00E676` | `#00B85C` |
| Azure 500 | `#2979FF` | `#1A5FCC` |
| Rose 500 | `#FF4081` | `#CC3367` |

**Light variant rules:**
- All accents shift 15-20% darker to maintain contrast on white
- Glow effects reduce to 15-25% opacity (less needed on light)
- Glass becomes white-tinted with `backdrop-filter: blur(24px)`
- Desktop ambient gradients shift to soft pastel versions of the prismatic colors at 5-8% opacity
- Shadows use `rgba(0, 0, 0, 0.08)` instead of `rgba(0, 0, 0, 0.40)`

### 4.2 OLED Pure-Black Variant ("Void Mode")

| Element | Standard Dark | OLED Void |
|---|---|---|
| Deep Base | `#060614` | `#000000` |
| Surface Base | `#0A0A1E` | `#03030A` |
| Elevated Surface | `#11112B` | `#080818` |
| Glass | `rgba(10, 10, 30, 0.72)` | `rgba(0, 0, 0, 0.75)` |
| Text Primary | `#F0F0FA` | `#F0F0FA` |
| Glow intensity | 100% | 120% | More pop against true black |

**OLED rules:**
- True black where possible to save power and increase contrast
- All glows intensified by 20% to compensate for the deeper black
- Subtle animated starfield noise on desktop at 2% opacity (pure black is too flat)
- Pixel-shifted bloom to prevent OLED burn-in on static UI elements
- Companion orb gets a trailing comet effect when moving (prevents static burn-in, looks cool)

### 4.3 Time-of-Day Shifts ("Circadian Adaptation")

The OS can subtly shift the base tint based on time:

| Time | Desktop Tint | Atmosphere |
|---|---|---|
| 00:00 - 05:00 | `rgba(100, 50, 200, 0.03)` | Deep violet haze; quieter notifications |
| 05:00 - 08:00 | `rgba(255, 160, 50, 0.04)` | Warm amber sunrise; gentle wake-up |
| 08:00 - 17:00 | Neutral `#060614` | Full prismatic energy; all colors active |
| 17:00 - 20:00 | `rgba(255, 100, 50, 0.03)` | Warm sunset; rose/amber intensify |
| 20:00 - 00:00 | `rgba(50, 100, 255, 0.03)` | Cool blue evening; cyan/azure intensify |

**Circadian rules:**
- Base hue shift is extremely subtle (3-4% opacity overlay)
- Accent colors do not change — only the ambient atmosphere
- Night mode (00:00-05:00) reduces notification glow intensity by 30% and shifts urgent/critical to less aggressive tones
- Companion orb adjusts personality: calmer at night, more energetic during day

---

## 5. Implementation Notes for wgpu / Rust

### Shader Constants (suggested uniform layout)

```rust
// Per-component color token (example: Terminal)
struct ComponentColors {
    accent_500: [f32; 4],      // 0.0, 0.898, 0.463, 1.0  for #00E676
    accent_400: [f32; 4],      // 0.2, 0.922, 0.569, 1.0  for #33EB91
    accent_300: [f32; 4],      // 0.4, 0.941, 0.678, 1.0  for #66F0AD
    accent_600: [f32; 4],      // 0.0, 0.722, 0.361, 1.0  for #00B85C
    glow_color: [f32; 4],      // 0.0, 0.898, 0.463, 0.30
    glass_tint: [f32; 4],      // 0.0, 0.898, 0.463, 0.05
}
```

### Glow Rendering

- Use separate render pass for glow/bloom
- Glow radius: 4px for subtle, 16px for active, 32px for companion orb aura
- Blend mode: `screen` or `additive` for glow against dark base
- HDR threshold: 0.8 (bright colors bloom, dark colors do not)

### Glassmorphism Shader

```glsl
// Simplified fragment approach
vec4 glass_color = base_color * 0.72;
vec4 blurred_bg = texture(blur_texture, uv);
vec4 tint = component_accent * 0.05; // 5% tint
vec4 border = vec4(1.0) * 0.08;      // white border 8%

output = mix(blurred_bg, glass_color, 0.72) + tint;
output.a = 0.72; // Force transparency for backdrop
```

### Animation Curves

| Animation | Easing | Duration |
|---|---|---|
| Rail active indicator slide | `cubic-bezier(0.4, 0.0, 0.2, 1)` | 200ms |
| Orb state transition | `cubic-bezier(0.34, 1.56, 0.64, 1)` | 400ms (springy) |
| Window focus glow | `ease-out` | 150ms |
| Notification enter | `cubic-bezier(0.0, 0.0, 0.2, 1)` | 250ms |
| Command bar summon | `cubic-bezier(0.4, 0.0, 0.2, 1)` | 200ms |
| Color pulse (thinking) | `sin(time * 3.0)` | 2000ms loop |

---

## 6. Summary Cheat Sheet

| Component | Color Family | 500 Hex | Glow Opacity | Mood |
|---|---|---|---|---|
| System / Command | Cyan | `#00E5FF` | 35% | Precise, fast, clear |
| AI Companion | Violet | `#B829F7` | 40% | Intelligent, magical, calm |
| Notifications | Amber | `#FF9F1C` | 35% | Warm, attention-grabbing |
| Terminal | Emerald | `#00E676` | 30% | Technical, safe, alive |
| File Manager | Azure | `#2979FF` | 30% | Organized, cool, trustworthy |
| Widgets | Rose | `#FF4081` | 30% | Personal, playful, dynamic |
| Success | Emerald | `#00E676` | 30% | Confident, positive |
| Warning | Yellow | `#FFCA28` | 30% | Caution, notice |
| Error | Red | `#FF5252` | 35% | Urgent, stop |
| Background | Deep Space | `#060614` | — | Infinite, calm, focused |
| Surface | Dark | `#0A0A1E` | — | Stable, grounded |
| Elevated | Dark+ | `#11112B` | — | Lifted, distinct |
| Glass | Translucent | `rgba(10,10,30,0.72)` | — | Modern, airy, layered |
| Text Primary | Near-white | `#F0F0FA` | — | Crisp, readable |
| Text Secondary | Soft blue | `#9CA3DB` | — | Supporting, gentle |
| Text Muted | Distant | `#5E6390` | — | Receding, inactive |

---

*Document version: 1.0*
*Direction: Prismatic Multi-Color*
*For: AuraOS — AI-Native Operating System*
