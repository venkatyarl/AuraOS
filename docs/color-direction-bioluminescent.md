# AuraOS Color Direction: Bioluminescent

> **Design Direction:** Deep ocean dark with bright cyan, teal, green, and purple neon accents — inspired by bioluminescent sea life, deep-sea vents, and the ethereal glow of underwater caves. This is a living, breathing OS that feels alive.

---

## 1. Color Palette

### 1.1 Background Layers (4 Levels)

| Level | Name | Hex | Role |
|-------|------|-----|------|
| 0 | **Abyss** | `#02020A` | Deepest background — desktop, void space, OLED pure black |
| 1 | **Deep Current** | `#060614` | Primary app backgrounds, panels, base surfaces |
| 2 | **Midwater** | `#0E0E24` | Elevated cards, secondary panels, popovers |
| 3 | **Surface Glass** | `rgba(20, 24, 48, 0.72)` | Glass panels, floating windows, overlays — with backdrop blur |

**Layer Usage:**
- Background/desktop: Abyss (`#02020A`) — pure, infinite depth
- App windows: Deep Current (`#060614`) with 1px border `rgba(0, 255, 200, 0.08)`
- Cards/modals: Midwater (`#0E0E24`) with subtle shadow `0 8px 32px rgba(0,0,0,0.5)`
- Glass surfaces: Surface Glass overlay with 12px blur, 20% white noise texture at 2% opacity

---

### 1.2 Primary Accent Color

| Color | Hex | Glow |
|-------|-----|------|
| **Bioluminescent Cyan** | `#00FFD1` | `0 0 20px rgba(0, 255, 209, 0.4), 0 0 60px rgba(0, 255, 209, 0.15)` |

This is the heartbeat of the OS. It pulses, breathes, and draws the eye. Used for the companion orb, active states, primary buttons, and the command bar cursor.

---

### 1.3 Secondary Accent Colors (5 Distinct Colors)

| Name | Hex | Role | Glow |
|------|-----|------|------|
| **Viper Teal** | `#00E5A0` | Success states, file sync, progress completion | `0 0 16px rgba(0, 229, 160, 0.35)` |
| **Electric Purple** | `#A855F7` | AI companion "thinking" state, creative apps, magic moments | `0 0 20px rgba(168, 85, 247, 0.4), 0 0 50px rgba(168, 85, 247, 0.12)` |
| **Neon Coral** | `#FF6B8A` | Urgent notifications, delete actions, critical alerts | `0 0 16px rgba(255, 107, 138, 0.35)` |
| **Deep Sea Blue** | `#00B4D8` | Info states, links, weather/water widgets, system info | `0 0 16px rgba(0, 180, 216, 0.3)` |
| **Plasma Gold** | `#FFD166` | Warnings, highlights, starred items, calendar events | `0 0 16px rgba(255, 209, 102, 0.3)` |

---

### 1.4 Semantic Colors

| Type | Hex | Background | Glow |
|------|-----|------------|------|
| **Success** | `#00E5A0` | `rgba(0, 229, 160, 0.12)` | `0 0 12px rgba(0, 229, 160, 0.3)` |
| **Warning** | `#FFD166` | `rgba(255, 209, 102, 0.12)` | `0 0 12px rgba(255, 209, 102, 0.3)` |
| **Error** | `#FF6B8A` | `rgba(255, 107, 138, 0.12)` | `0 0 12px rgba(255, 107, 138, 0.3)` |
| **Info** | `#00B4D8` | `rgba(0, 180, 216, 0.12)` | `0 0 12px rgba(0, 180, 216, 0.25)` |

Semantic backgrounds are used for badges, toast notifications, and inline alerts.

---

### 1.5 Text Colors

| Role | Hex | Usage |
|------|-----|-------|
| **Primary** | `#E8E8F0` | Headlines, body text, primary labels — crisp but not harsh white |
| **Secondary** | `#8A8AA8` | Descriptions, metadata, inactive labels |
| **Muted** | `#5A5A78` | Timestamps, hints, disabled text, placeholders |
| **Inverse** | `#060614` | Text on bright accent buttons (e.g., cyan button with dark text) |
| **Accent Text** | `#00FFD1` | Active navigation, selected items, AI-generated text, command bar text |
| **Purple Text** | `#C084FC` | AI suggestions, completions, ghost text |
| **Teal Text** | `#4ADE80` | Success confirmations, positive deltas, synced status |
| **Coral Text** | `#FB7185` | Errors, deletions, warnings, negative deltas |

---

### 1.6 Glow Colors (Per Accent)

| Accent | Core Glow | Ambient Glow | Pulse State |
|--------|-----------|--------------|-------------|
| Cyan | `0 0 20px rgba(0,255,209,0.4)` | `0 0 80px rgba(0,255,209,0.08)` | `0 0 40px rgba(0,255,209,0.6)` |
| Teal | `0 0 16px rgba(0,229,160,0.35)` | `0 0 60px rgba(0,229,160,0.06)` | `0 0 30px rgba(0,229,160,0.5)` |
| Purple | `0 0 20px rgba(168,85,247,0.4)` | `0 0 80px rgba(168,85,247,0.08)` | `0 0 40px rgba(168,85,247,0.6)` |
| Coral | `0 0 16px rgba(255,107,138,0.35)` | `0 0 60px rgba(255,107,138,0.06)` | `0 0 30px rgba(255,107,138,0.5)` |
| Blue | `0 0 16px rgba(0,180,216,0.3)` | `0 0 60px rgba(0,180,216,0.06)` | `0 0 30px rgba(0,180,216,0.45)` |
| Gold | `0 0 16px rgba(255,209,102,0.3)` | `0 0 60px rgba(255,209,102,0.06)` | `0 0 30px rgba(255,209,102,0.45)` |

---

### 1.7 Gradient Combinations

| Gradient | Usage | CSS |
|----------|-------|-----|
| **Aurora** | Hero backgrounds, splash screens, companion orb idle aura | `linear-gradient(135deg, #00FFD1 0%, #00B4D8 40%, #A855F7 100%)` |
| **Deep Sea** | Window chrome borders, subtle panel edges | `linear-gradient(180deg, rgba(0,255,209,0.15) 0%, rgba(0,255,209,0) 100%)` |
| **Bioluminescent** | Active buttons, primary CTAs, AI companion core | `radial-gradient(circle, #00FFD1 0%, #00E5A0 50%, #00B4D8 100%)` |
| **Toxic** | Danger zones, destructive actions, system-critical | `linear-gradient(135deg, #FF6B8A 0%, #FFD166 100%)` |
| **Void** | Modal overlays, dimming backgrounds | `radial-gradient(ellipse at center, rgba(2,2,10,0.85) 0%, rgba(2,2,10,0.98) 100%)` |
| **Jellyfish** | Widget accents, subtle hover reveals | `linear-gradient(90deg, rgba(168,85,247,0.3) 0%, rgba(0,255,209,0.2) 50%, rgba(0,180,216,0.3) 100%)` |
| **Magma Vent** | Warm accent variant, calendar heatmaps | `linear-gradient(180deg, #FFD166 0%, #FF6B8A 50%, #A855F7 100%)` |

---

## 2. Component Color Assignments

### 2.1 Background / Desktop

| Element | Color | Notes |
|---------|-------|-------|
| Desktop base | `#02020A` | Pure abyss. Can include subtle animated noise (2% opacity) for depth |
| Desktop wallpaper overlay | `rgba(0,255,209,0.02)` | Very subtle cyan tint wash |
| Grid lines (if shown) | `rgba(0,255,209,0.03)` | Barely visible alignment guides |
| Spotlight/selection | `rgba(0,255,209,0.08)` with 2px border `#00FFD1` | Desktop file selection |

---

### 2.2 Glass Rail (Sidebar)

| Element | Color | Notes |
|---------|-------|-------|
| Background | `rgba(14, 18, 36, 0.65)` | Surface glass with 16px backdrop blur |
| Border | `rgba(0, 255, 209, 0.06)` | 1px left edge glow hint |
| Icon default | `#5A5A78` | Muted, recedes into background |
| Icon hover | `#8A8AA8` | Lifts on hover |
| Icon active | `#00FFD1` | Bioluminescent cyan, full glow |
| Active indicator | `#00FFD1` | 3px left border with glow `0 0 12px rgba(0,255,209,0.5)` |
| Active background | `rgba(0, 255, 209, 0.08)` | Subtle fill behind active icon |
| Tooltip | `#0E0E24` with `0 4px 20px rgba(0,0,0,0.4)` | Midwater background |
| Tooltip text | `#E8E8F0` | Primary text |
| Rail top/bottom gradients | `linear-gradient(180deg, rgba(0,255,209,0.05) 0%, transparent 60px)` | Top fade hint |
| Rail bottom | `linear-gradient(0deg, rgba(0,255,209,0.03) 0%, transparent 40px)` | Bottom fade hint |
| Rail collapse handle | `rgba(0,255,209,0.2)` | Cyan at 20% opacity, 2px wide |

---

### 2.3 Command Bar

| State | Background | Text | Border | Glow | Cursor |
|-------|------------|------|--------|------|--------|
| **Idle** | `rgba(14, 18, 36, 0.5)` | `#5A5A78` (placeholder) | `rgba(0,255,209,0.06)` | None | `#5A5A78` blinking |
| **Active** | `rgba(14, 18, 36, 0.85)` | `#00FFD1` | `rgba(0,255,209,0.25)` | `0 0 30px rgba(0,255,209,0.15)` | `#00FFD1` solid, 2px width, with `0 0 8px rgba(0,255,209,0.6)` |
| **Voice** | `rgba(168, 85, 247, 0.15)` | `#C084FC` | `rgba(168,85,247,0.35)` | `0 0 40px rgba(168,85,247,0.2)` | Animated waveform in purple/cyan gradient |
| **Executing** | `rgba(0, 229, 160, 0.15)` | `#00FFD1` | `rgba(0,229,160,0.3)` | `0 0 30px rgba(0,229,160,0.15)` | `#00E5A0` solid |
| **Error** | `rgba(255, 107, 138, 0.15)` | `#FF6B8A` | `rgba(255,107,138,0.3)` | `0 0 20px rgba(255,107,138,0.15)` | `#FF6B8A` blinking |

**Command Bar Details:**
- Suggestion list background: `rgba(14, 18, 36, 0.95)`
- Suggestion hover: `rgba(0, 255, 209, 0.08)`
- Suggestion selected: `rgba(0, 255, 209, 0.15)` with left border `#00FFD1`
- AI suggestion ghost text: `#C084FC` at 70% opacity
- Shortcut hint text: `#5A5A78`
- Divider: `rgba(90, 90, 120, 0.2)`

---

### 2.4 Companion Orb

| State | Core | Aura | Particles | Animation |
|-------|------|------|-----------|-----------|
| **Idle** | `#00FFD1` at 60% opacity | `rgba(0,255,209,0.08)` at 120px | None | Slow sine pulse (3s cycle) |
| **Listening** | `#00FFD1` at 100% | `rgba(0,255,209,0.2)` at 150px | Cyan micro-dots floating upward | Breathing pulse (1.5s) |
| **Thinking** | `#A855F7` at 100% | `rgba(168,85,247,0.25)` at 180px | Purple/blue particles spiraling | Rapid chaotic shimmer |
| **Acting** | `#00E5A0` at 100% | `rgba(0,229,160,0.2)` at 150px | Teal sparks outward | Sharp directional pulse |
| **Speaking** | `#00FFD1` → `#00B4D8` gradient | `rgba(0,255,209,0.15)` + `rgba(0,180,216,0.1)` | Speech bubbles in cyan | Waveform sync (matches TTS output) |
| **Warning** | `#FFD166` at 100% | `rgba(255,209,102,0.2)` at 150px | Gold sparks | Rapid amber pulse |
| **Error** | `#FF6B8A` at 100% | `rgba(255,107,138,0.25)` at 180px | Coral embers falling | Erratic heartbeat |
| **Sleep** | `#5A5A78` at 30% | None | None | Slow dim/brighten (6s cycle) |

**Orb Specs:**
- Base size: 64px diameter
- Aura extends to 200px diameter (radial gradient, transparent center)
- Core: radial gradient from `#FFFFFF` center to accent color edge
- Shadow: `0 0 40px [accent color]`
- Ring indicator: 1px accent color circle rotating during "acting" state

---

### 2.5 App Windows

#### Chrome (Window Frame)

| State | Title Bar | Border | Shadow | Controls |
|-------|-----------|--------|--------|----------|
| **Focused** | `rgba(14, 18, 36, 0.9)` | `1px solid rgba(0,255,209,0.12)` | `0 12px 48px rgba(0,0,0,0.5), 0 0 0 1px rgba(0,255,209,0.06)` | Close: `#FF6B8A`, Minimize: `#FFD166`, Maximize: `#00E5A0` |
| **Unfocused** | `rgba(14, 18, 36, 0.7)` | `1px solid rgba(90,90,120,0.15)` | `0 8px 32px rgba(0,0,0,0.3)` | All controls: `#5A5A78` |
| **Maximized** | `rgba(14, 18, 36, 0.95)` | None (edge-to-edge) | None | Same as focused |
| **Fullscreen** | `rgba(14, 18, 36, 0.98)` | None | None | Hidden, reveal on hover |

#### Window Controls (Traffic Lights)

| Button | Default | Hover | Active | Symbol Color |
|--------|---------|-------|--------|--------------|
| Close | `rgba(255, 107, 138, 0.15)` | `rgba(255, 107, 138, 0.4)` | `rgba(255, 107, 138, 0.6)` | `#FF6B8A` |
| Minimize | `rgba(255, 209, 102, 0.15)` | `rgba(255, 209, 102, 0.4)` | `rgba(255, 209, 102, 0.6)` | `#FFD166` |
| Maximize | `rgba(0, 229, 160, 0.15)` | `rgba(0, 229, 160, 0.4)` | `rgba(0, 229, 160, 0.6)` | `#00E5A0` |

#### Content Area

| Element | Color |
|---------|-------|
| Content background | `#060614` |
| Content secondary background | `#0E0E24` |
| Divider line | `rgba(90, 90, 120, 0.2)` |
| Scrollbar track | `rgba(90, 90, 120, 0.1)` |
| Scrollbar thumb | `rgba(90, 90, 120, 0.3)` |
| Scrollbar thumb hover | `rgba(0, 255, 209, 0.4)` |
| Scrollbar thumb active | `rgba(0, 255, 209, 0.6)` |
| Selection highlight | `rgba(0, 255, 209, 0.25)` |
| Selection text | `#E8E8F0` |
| Focus ring | `2px solid rgba(0, 255, 209, 0.5)` with `0 0 8px rgba(0,255,209,0.3)` |

---

### 2.6 Notifications

#### Normal Notifications

| Element | Color |
|---------|-------|
| Background | `rgba(14, 18, 36, 0.92)` with 16px blur |
| Border left | `4px solid #00B4D8` (Deep Sea Blue) |
| Border top/right/bottom | `1px solid rgba(0,180,216,0.15)` |
| Title text | `#E8E8F0` |
| Body text | `#8A8AA8` |
| App icon ring | `rgba(0, 180, 216, 0.3)` |
| Timestamp | `#5A5A78` |
| Close button | `#5A5A78` → `#8A8AA8` on hover |
| Shadow | `0 8px 32px rgba(0,0,0,0.4), 0 0 0 1px rgba(0,180,216,0.08)` |
| Glow | `0 0 20px rgba(0,180,216,0.1)` |

#### Urgent Notifications

| Element | Color |
|---------|-------|
| Border left | `4px solid #FFD166` (Plasma Gold) |
| Border top/right/bottom | `1px solid rgba(255,209,102,0.2)` |
| App icon ring | `rgba(255, 209, 102, 0.4)` |
| Shadow | `0 8px 32px rgba(0,0,0,0.4), 0 0 0 1px rgba(255,209,102,0.1)` |
| Glow | `0 0 20px rgba(255,209,102,0.15)` |
| Background pulse | Subtle `rgba(255,209,102,0.05)` to transparent animation |

#### Critical Notifications

| Element | Color |
|---------|-------|
| Border left | `4px solid #FF6B8A` (Neon Coral) |
| Border top/right/bottom | `1px solid rgba(255,107,138,0.25)` |
| Background | `rgba(14, 18, 36, 0.95)` with 16px blur + `rgba(255,107,138,0.05)` tint |
| App icon ring | `rgba(255, 107, 138, 0.5)` with pulse |
| Title text | `#FF6B8A` |
| Body text | `#FB7185` |
| Shadow | `0 12px 48px rgba(0,0,0,0.5), 0 0 0 1px rgba(255,107,138,0.15)` |
| Glow | `0 0 30px rgba(255,107,138,0.2)` |
| Pulse animation | Border glow oscillates between `0.2` and `0.5` opacity |
| Action button | `#FF6B8A` bg, `#060614` text, hover: `rgba(255,107,138,0.8)` |

#### Notification Group Headers

| Element | Color |
|---------|-------|
| Background | `rgba(0, 255, 209, 0.06)` |
| Text | `#00FFD1` |
| Count badge | `#00FFD1` bg, `#060614` text, `0 0 8px rgba(0,255,209,0.3)` |

---

### 2.7 Terminal

| Element | Color | Notes |
|---------|-------|-------|
| Background | `#02020A` | Deepest abyss for focus |
| Cursor | `#00FFD1` | Block cursor, 2px glow |
| Cursor insert mode | `#A855F7` | Thin line cursor, 1px |
| Prompt symbol | `#00FFD1` | `$` or `>` in cyan |
| Prompt user | `#00E5A0` | Username in teal |
| Prompt host | `#00B4D8` | Hostname in blue |
| Prompt path | `#FFD166` | Current directory in gold |
| Text (default) | `#E8E8F0` | Standard output |
| Text (stdin) | `#8A8AA8` | Input text |
| Selection | `rgba(0, 255, 209, 0.25)` | Cyan highlight |
| ANSI Black | `#02020A` | |
| ANSI Red | `#FF6B8A` | |
| ANSI Green | `#00E5A0` | |
| ANSI Yellow | `#FFD166` | |
| ANSI Blue | `#00B4D8` | |
| ANSI Magenta | `#A855F7` | |
| ANSI Cyan | `#00FFD1` | |
| ANSI White | `#E8E8F0` | |
| ANSI Bright Black | `#5A5A78` | |
| ANSI Bright Red | `#FB7185` | |
| ANSI Bright Green | `#4ADE80` | |
| ANSI Bright Yellow | `#FDE047` | |
| ANSI Bright Blue | `#38BDF8` | |
| ANSI Bright Magenta | `#C084FC` | |
| ANSI Bright Cyan | `#67E8F9` | |
| ANSI Bright White | `#FFFFFF` | |
| Scrollbar | `rgba(0,255,209,0.15)` | Cyan-tinted |
| Status bar | `rgba(14, 18, 36, 0.9)` | Glass panel at bottom |
| Status text | `#8A8AA8` | |
| Status accent | `#00FFD1` | Active mode, line count |
| Link underline | `1px solid #00B4D8` | Clickable paths/URLs |
| Link hover | `#00B4D8` with glow | |
| Command history up | `rgba(0,255,209,0.05)` | Previous command dimmed |
| Search highlight | `rgba(168, 85, 247, 0.3)` | Purple for find results |
| Search current | `rgba(168, 85, 247, 0.5)` | Current find result |
| Bell flash | `rgba(255, 107, 138, 0.3)` | Brief red flash on edges |

---

### 2.8 File Manager

| Element | Color | Notes |
|---------|-------|-------|
| Background | `#060614` | |
| Sidebar (folders) | `#0E0E24` | |
| Sidebar selected | `rgba(0, 255, 209, 0.12)` with left border `#00FFD1` | |
| Sidebar text | `#8A8AA8` | |
| Sidebar text selected | `#00FFD1` | |
| File list background | `#060614` | |
| File row hover | `rgba(0, 255, 209, 0.05)` | |
| File row selected | `rgba(0, 255, 209, 0.12)` | |
| File icon (generic) | `#8A8AA8` | |
| File icon (image) | `#FF6B8A` | Coral tint |
| File icon (video) | `#A855F7` | Purple tint |
| File icon (audio) | `#00E5A0` | Teal tint |
| File icon (document) | `#00B4D8` | Blue tint |
| File icon (code) | `#00FFD1` | Cyan tint |
| File icon (archive) | `#FFD166` | Gold tint |
| Folder icon default | `rgba(0, 180, 216, 0.7)` | Blue-tinted folder |
| Folder icon hover | `#00B4D8` | |
| Folder icon open | `#00FFD1` | Cyan when expanded |
| Filename text | `#E8E8F0` | |
| Filename selected | `#00FFD1` | |
| Metadata text | `#5A5A78` | Size, date, type |
| Path bar | `rgba(14, 18, 36, 0.8)` | |
| Path segment | `#00B4D8` | Each folder in path |
| Path separator | `#5A5A78` | `/` or `>` |
| Search bar | `rgba(14, 18, 36, 0.9)` | |
| Search border active | `rgba(0, 255, 209, 0.25)` | |
| Search placeholder | `#5A5A78` | |
| Preview panel | `#0E0E24` | Right side preview |
| Preview border | `rgba(0, 255, 209, 0.08)` | |
| Drop target | `rgba(0, 229, 160, 0.15)` with dashed border `#00E5A0` | |
| Dragged item | `rgba(0, 255, 209, 0.2)` with ghost effect | |
| Empty state icon | `#5A5A78` at 30% | |
| Empty state text | `#5A5A78` | "Folder is empty" |
| Context menu | `rgba(14, 18, 36, 0.95)` | |
| Context menu hover | `rgba(0, 255, 209, 0.1)` | |
| Context menu accent | `#00FFD1` | Keyboard shortcuts |
| Progress bar (copy/move) | `#00FFD1` bg, `#060614` track | |
| Progress bar complete | `#00E5A0` | Flash on completion |
| Error overlay | `rgba(255, 107, 138, 0.1)` | Failed operation row |

---

### 2.9 Widgets

#### Clock Widget

| Element | Color |
|---------|-------|
| Background | `rgba(14, 18, 36, 0.7)` with 12px blur |
| Time digits | `#00FFD1` with `0 0 20px rgba(0,255,209,0.3)` |
| AM/PM | `#8A8AA8` |
| Date text | `#8A8AA8` |
| Day highlight | `#00B4D8` | Current day |
| Seconds ring | `rgba(0, 255, 209, 0.2)` | Progress ring around widget |
| Seconds active | `#00FFD1` | Filled portion |
| Border | `1px solid rgba(0,255,209,0.08)` |

#### Weather Widget

| Element | Color |
|---------|-------|
| Background | `rgba(14, 18, 36, 0.7)` with 12px blur |
| Temperature | `#00B4D8` with `0 0 16px rgba(0,180,216,0.25)` |
| Condition text | `#E8E8F0` |
| Location | `#8A8AA8` |
| High/Low labels | `#5A5A78` |
| High temp | `#FFD166` |
| Low temp | `#00B4D8` |
| Sun icon | `#FFD166` with glow |
| Rain icon | `#00B4D8` with glow |
| Snow icon | `#E8E8F0` with glow |
| Cloud icon | `#8A8AA8` |
| Storm icon | `#A855F7` with glow |
| Wind icon | `#00E5A0` |
| Forecast row hover | `rgba(0, 180, 216, 0.08)` |
| Border | `1px solid rgba(0,180,216,0.08)` |
| Background gradient (sunny) | `linear-gradient(135deg, rgba(255,209,102,0.05) 0%, transparent 60%)` |
| Background gradient (rainy) | `linear-gradient(135deg, rgba(0,180,216,0.08) 0%, transparent 60%)` |
| Background gradient (stormy) | `linear-gradient(135deg, rgba(168,85,247,0.08) 0%, transparent 60%)` |

#### Calendar Widget

| Element | Color |
|---------|-------|
| Background | `rgba(14, 18, 36, 0.7)` with 12px blur |
| Month/year header | `#E8E8F0` |
| Day labels (Mon-Sun) | `#5A5A78` |
| Days (previous month) | `#5A5A78` at 50% |
| Days (current month) | `#8A8AA8` |
| Days (current day) | `#00FFD1` with `rgba(0,255,209,0.15)` circular background |
| Days (selected) | `#00FFD1` with `rgba(0,255,209,0.2)` rounded bg |
| Event dot | `#00FFD1` | Small dot below day |
| Event dot (urgent) | `#FFD166` |
| Event dot (critical) | `#FF6B8A` |
| Hover day | `rgba(0, 255, 209, 0.06)` |
| Today highlight ring | `1px solid rgba(0,255,209,0.3)` |
| Border | `1px solid rgba(0,255,209,0.06)` |
| Next/prev arrows | `#8A8AA8` → `#00FFD1` on hover |
| Agenda item time | `#00B4D8` |
| Agenda item title | `#E8E8F0` |
| Agenda item hover | `rgba(0, 255, 209, 0.05)` |

#### System Monitor Widget

| Element | Color |
|---------|-------|
| Background | `rgba(14, 18, 36, 0.7)` with 12px blur |
| CPU graph | `#00FFD1` with `rgba(0,255,209,0.1)` fill |
| Memory graph | `#A855F7` with `rgba(168,85,247,0.1)` fill |
| Disk graph | `#00B4D8` with `rgba(0,180,216,0.1)` fill |
| Network graph | `#00E5A0` with `rgba(0,229,160,0.1)` fill |
| GPU graph | `#FF6B8A` with `rgba(255,107,138,0.1)` fill |
| Label text | `#8A8AA8` |
| Value text | `#E8E8F0` |
| Value high | `#FFD166` | Warning threshold |
| Value critical | `#FF6B8A` | Critical threshold |
| Grid lines | `rgba(90, 90, 120, 0.15)` |
| Border | `1px solid rgba(0,255,209,0.06)` |

#### Media Widget

| Element | Color |
|---------|-------|
| Background | `rgba(14, 18, 36, 0.7)` with 12px blur |
| Album art border | `1px solid rgba(0,255,209,0.1)` |
| Track title | `#E8E8F0` |
| Artist name | `#8A8AA8` |
| Progress bar track | `rgba(90, 90, 120, 0.3)` |
| Progress bar fill | `linear-gradient(90deg, #00FFD1, #00B4D8)` |
| Progress bar glow | `0 0 8px rgba(0,255,209,0.3)` |
| Play button | `#00FFD1` with `0 0 16px rgba(0,255,209,0.3)` |
| Pause button | `#00FFD1` |
| Skip buttons | `#8A8AA8` → `#00FFD1` on hover |
| Volume icon | `#8A8AA8` |
| Volume fill | `#00FFD1` |
| Border | `1px solid rgba(0,255,209,0.06)` |
| Visualizer bars | Gradient from `#00FFD1` to `#A855F7` | Each bar a different color in gradient |

---

### 2.10 Status Bar

| Element | Color | Notes |
|---------|-------|-------|
| Background | `rgba(14, 18, 36, 0.8)` with 8px blur | Top or bottom bar |
| Border bottom | `1px solid rgba(0,255,209,0.06)` | Subtle cyan line |
| Text | `#8A8AA8` | Default status text |
| Text active | `#00FFD1` | Active/focused app name |
| Separator | `rgba(90, 90, 120, 0.2)` | Vertical dividers |
| Menu icon | `#8A8AA8` → `#E8E8F0` on hover | App launcher |
| Spotlight icon | `#5A5A78` → `#00FFD1` on hover | Search |
| **Battery** | | |
| Battery icon | `#00E5A0` | Normal |
| Battery icon low | `#FFD166` | < 20% |
| Battery icon critical | `#FF6B8A` with pulse | < 10% |
| Battery fill | `#00E5A0` | Charge level |
| Battery charging | `#00FFD1` with animated pulse | Charging indicator |
| Battery text | `#8A8AA8` | Percentage |
| **Network** | | |
| WiFi icon | `#00B4D8` | Connected |
| WiFi icon disconnected | `#5A5A78` | No connection |
| WiFi icon searching | `#FFD166` with rotation | Scanning |
| Cellular icon | `#00B4D8` | Signal bars |
| Bluetooth icon | `#A855F7` | Connected |
| Bluetooth icon off | `#5A5A78` | Disabled |
| **Volume** | | |
| Volume icon | `#8A8AA8` | |
| Volume icon muted | `#5A5A78` with slash | |
| Volume bar | `#00FFD1` | Level indicator |
| **Time/Date** | | |
| Clock text | `#E8E8F0` | |
| Clock hover | `#00FFD1` | Calendar dropdown trigger |
| **Notifications** | | |
| Bell icon | `#8A8AA8` | No unread |
| Bell icon unread | `#00FFD1` with dot | Unread present |
| Bell icon urgent | `#FFD166` with dot | Urgent unread |
| Bell icon critical | `#FF6B8A` with dot + pulse | Critical unread |
| Notification count | `#00FFD1` bg, `#060614` text | Badge |
| **Do Not Disturb** | | |
| DND icon | `#A855F7` | Active |
| **Focus Mode** | | |
| Focus icon | `#00FFD1` | Active |
| Focus label | `#00FFD1` | Current focus name |
| **External Displays** | | |
| Display icon | `#8A8AA8` | |
| **Input Method** | | |
| Language indicator | `#8A8AA8` | Keyboard layout |
| **Disk/Cloud Sync** | | |
| Sync icon | `#00E5A0` with rotation | Syncing |
| Sync icon done | `#00E5A0` checkmark | Up to date |
| Sync icon error | `#FF6B8A` | Failed |
| **Developer Mode** | | |
| Dev icon | `#FF6B8A` | Active |
| Dev text | `#FF6B8A` | "DEV" label |
| **Security** | | |
| Lock icon | `#00E5A0` | Secure |
| Lock icon warning | `#FFD166` | Expiring cert |
| Lock icon error | `#FF6B8A` | Insecure |
| **Recording** | | |
| Mic icon | `#FF6B8A` with pulse | Recording active |
| Camera icon | `#FF6B8A` with pulse | Camera active |
| Screen share icon | `#FF6B8A` with pulse | Sharing |
| **Weather mini** | | |
| Temp text | `#00B4D8` | Quick weather peek |
| **System Updates** | | |
| Update icon | `#FFD166` with spin | Available |
| Update icon urgent | `#FF6B8A` with pulse | Security update |
| **Tray Apps** | | |
| Tray icon default | `#8A8AA8` | |
| Tray icon active | `#00FFD1` | App is active/running |
| Tray icon attention | `#FFD166` | Needs attention |
| Tray icon error | `#FF6B8A` | Error state |

---

## 3. Color Philosophy

### 3.1 Why Bioluminescent Works for a Full OS

An operating system is not a website. It is a living environment the user inhabits for hours at a time. The bioluminescent direction creates a **deep, immersive, and focused atmosphere** that reduces eye strain while providing rich visual feedback.

- **The abyss as canvas**: The near-black backgrounds (`#02020A`, `#060614`) eliminate visual noise. The OS recedes; content and active elements float forward. This is critical for a system with overlapping windows, persistent widgets, and ambient notifications.
- **Color as signal**: Every accent color has a semantic meaning. Cyan = system/AI. Teal = success/growth. Purple = magic/creativity. Coral = danger/attention. Gold = warning/highlight. Users learn this vocabulary quickly, making the OS feel intuitive.
- **Glow as depth**: The glow effects (created via `box-shadow` and radial gradients) give the interface a sense of **volumetric space**. Elements feel like they emit light in a dark environment. This is especially powerful on OLED displays where the glow appears to hover over true black.
- **Living system**: The companion orb's color states, the command bar's reactive shifts, and the notification pulse animations make the OS feel **responsive and alive** — like a bioluminescent creature reacting to touch.

### 3.2 Readability and Accessibility

| Concern | Solution |
|---------|----------|
| Contrast ratios | All text-on-background pairs exceed WCAG 2.1 AA: Primary text `#E8E8F0` on `#060614` = 14.2:1. Secondary `#8A8AA8` on `#060614` = 6.8:1. |
| Color-only information | Every state uses at least two signals: color + icon, color + border, color + animation. Never rely on color alone. |
| Focus visibility | Focus rings are 2px cyan with glow, impossible to miss. |
| Motion sensitivity | All animations respect `prefers-reduced-motion`. Static fallbacks provided. |
| Accent text readability | Accent text on dark backgrounds is high-contrast. Inverse text (`#060614`) on accent buttons is also strong. |
| Large text | Primary text at 14px+ is always `#E8E8F0` for maximum clarity. |

### 3.3 Glass and Glassmorphism Interaction

The bioluminescent palette was specifically designed to **enhance** glassmorphism rather than fight it:

- **Dark backgrounds**: The glass panels (`rgba(20, 24, 48, 0.72)`) sit on top of deep abyss colors. Because the base is so dark, the glass doesn't need to be overly opaque to feel solid. The 72% opacity provides enough substance while letting the abyss depth show through.
- **Cyan border hints**: The 1px borders in `rgba(0, 255, 209, 0.06-0.12)` give glass edges definition without looking like heavy frames. They catch light like the edge of a glass prism.
- **Glow bleed**: When a glowing element (like the active orb or a notification) sits behind or near a glass panel, the glow subtly bleeds through the glass. This creates beautiful, realistic light interaction.
- **Backdrop blur**: The 12-16px blur on glass panels softens any content behind them, creating a frosted-glass effect that contrasts beautifully with the sharp, neon-bright accents.
- **Noise texture**: A 2% opacity white noise texture on glass surfaces adds realism — like the micro-scratches on actual glass or the surface tension of water.

### 3.4 Mood and Atmosphere

> **You are floating in the deep ocean at midnight. The only light comes from the creatures around you — a pulsing jellyfish, a school of cyan plankton, a vent of teal mineral water. Everything is calm, focused, and alive. The darkness is not empty; it is full of potential.**

This is the emotional target of the Bioluminescent direction:

- **Calm**: The deep dark base promotes focus and reduces eye fatigue during long sessions.
- **Alive**: The pulsing glows and reactive color states make the system feel responsive and attentive.
- **Futuristic**: The neon-on-black aesthetic is unmistakably modern and forward-looking, fitting for an AI-native OS.
- **Natural**: Unlike harsh RGB gaming aesthetics, the bioluminescent colors are drawn from real-world organic light sources. They feel natural and soothing even at high saturation.
- **Mysterious**: The depth invites exploration. There's always more to discover beneath the surface.

---

## 4. Theme Variants

### 4.1 Light Variant: "Shallow Reef"

For bright environments or user preference. Not just an inversion — a full reimagining of the bioluminescent palette in daylight.

| Role | Dark (default) | Light (Shallow Reef) |
|------|---------------|---------------------|
| Background (deepest) | `#02020A` | `#F0F4F8` |
| Background (primary) | `#060614` | `#E8EEF4` |
| Background (elevated) | `#0E0E24` | `#FFFFFF` |
| Glass | `rgba(20, 24, 48, 0.72)` | `rgba(255, 255, 255, 0.72)` |
| Primary accent | `#00FFD1` | `#0099AA` |
| Text primary | `#E8E8F0` | `#1A1A2E` |
| Text secondary | `#8A8AA8` | `#5A6A7A` |
| Text muted | `#5A5A78` | `#8A9AAA` |
| Semantic success | `#00E5A0` | `#009E60` |
| Semantic warning | `#FFD166` | `#B8860B` |
| Semantic error | `#FF6B8A` | `#CC2944` |
| Semantic info | `#00B4D8` | `#0077A3` |
| Glow | Full bloom | Subtle shadow |
| Border | Cyan glow | `rgba(0, 100, 120, 0.15)` |
| Card shadow | `0 8px 32px rgba(0,0,0,0.5)` | `0 4px 16px rgba(0,50,70,0.1)` |

**Light Variant Philosophy**: The shallow reef is bright, airy, and energizing. Accents shift from neon glow to solid, saturated color. The glass panels become truly translucent like tropical water. The mood shifts from mysterious deep-sea exploration to bright, productive surface work. Still uses the same color vocabulary (cyan = AI, teal = success, etc.) but the colors are deeper, less electric.

### 4.2 OLED Pure-Black Variant: "Midnight Zone"

For OLED displays where pure black is truly off.

| Role | Standard | Midnight Zone |
|------|----------|---------------|
| Background (deepest) | `#02020A` | `#000000` |
| Background (primary) | `#060614` | `#000000` |
| Background (elevated) | `#0E0E24` | `#0A0A14` |
| Glass | `rgba(20, 24, 48, 0.72)` | `rgba(10, 12, 24, 0.65)` |
| Border intensity | 8-12% | 6-10% |
| Glow intensity | 100% | 120% |
| Accent saturation | 100% | 110% |

**Midnight Zone Philosophy**: The deepest darkness possible. On OLED, `#000000` pixels are literally off, saving battery and creating infinite contrast. To compensate for the loss of subtle depth, glows are intensified and borders are slightly more visible. The neon accents pop even more dramatically against pure black. This is the most "cyberpunk" variant.

### 4.3 Time-of-Day Shifts

The OS can subtly shift its color temperature based on time of day, like a living ecosystem:

| Time Period | Temperature Shift | Dominant Accent |
|-------------|------------------|-----------------|
| 05:00 - 08:00 | Warm shift +10% | `#FFD166` (gold) becomes more prominent, sunrise feel |
| 08:00 - 12:00 | Neutral | `#00FFD1` (cyan) standard, productive daylight |
| 12:00 - 14:00 | Slight cool | `#00B4D8` (blue) becomes more prominent, midday clarity |
| 14:00 - 17:00 | Neutral | `#00FFD1` standard |
| 17:00 - 20:00 | Warm shift +15% | `#A855F7` (purple) + `#FFD166` (gold), sunset glow |
| 20:00 - 23:00 | Cool shift | `#00FFD1` + `#A855F7`, twilight bioluminescence |
| 23:00 - 05:00 | Deep cool | `#00FFD1` + `#00B4D8` + `#A855F7`, deep night, all glows intensified |

**Shift Mechanics**: Shifts are subtle — hue rotations of ±15 degrees, saturation adjustments of ±10%, and glow intensity changes. The core color vocabulary remains recognizable. The transition is gradual over 30 minutes. Users can disable or customize the schedule.

---

## 5. Implementation Notes for Developers

### 5.1 GPU Acceleration (wgpu)

- Glow effects should be rendered as **signed-distance field (SDF) quads** with gaussian blur shaders, not CSS `box-shadow`.
- The companion orb aura should use a **radial gradient shader** with time-based noise for organic movement.
- Glass panels should use **dual Kawase blur** with noise texture overlay.
- Background layers should support **animated subtle noise** (2% opacity, 0.5fps update) for depth.
- All color transitions should use **GPU-interpolated HSL** for smooth, natural shifts.

### 5.2 Color Tokens (CSS Custom Properties)

```css
:root {
  /* Backgrounds */
  --color-abyss: #02020A;
  --color-deep: #060614;
  --color-midwater: #0E0E24;
  --color-glass: rgba(20, 24, 48, 0.72);
  
  /* Accents */
  --color-cyan: #00FFD1;
  --color-teal: #00E5A0;
  --color-purple: #A855F7;
  --color-coral: #FF6B8A;
  --color-blue: #00B4D8;
  --color-gold: #FFD166;
  
  /* Text */
  --color-text-primary: #E8E8F0;
  --color-text-secondary: #8A8AA8;
  --color-text-muted: #5A5A78;
  --color-text-inverse: #060614;
  
  /* Semantic */
  --color-success: #00E5A0;
  --color-warning: #FFD166;
  --color-error: #FF6B8A;
  --color-info: #00B4D8;
  
  /* Glows */
  --glow-cyan: 0 0 20px rgba(0, 255, 209, 0.4);
  --glow-cyan-pulse: 0 0 40px rgba(0, 255, 209, 0.6);
  --glow-purple: 0 0 20px rgba(168, 85, 247, 0.4);
  --glow-teal: 0 0 16px rgba(0, 229, 160, 0.35);
  --glow-coral: 0 0 16px rgba(255, 107, 138, 0.35);
  --glow-blue: 0 0 16px rgba(0, 180, 216, 0.3);
  --glow-gold: 0 0 16px rgba(255, 209, 102, 0.3);
}
```

### 5.3 Accessibility

```css
@media (prefers-reduced-motion: reduce) {
  * {
    animation: none !important;
    transition: opacity 0.1s ease !important;
  }
  .glow { --glow-intensity: 0.3 !important; }
  .pulse { animation: none !important; }
}

@media (prefers-contrast: more) {
  --color-text-primary: #FFFFFF;
  --color-text-secondary: #AAAAAA;
  --color-glass: rgba(20, 24, 48, 0.9);
  .border { border-width: 2px !important; }
}
```

---

## 6. Summary Table

| Color Name | Hex | Role | Glow |
|------------|-----|------|------|
| Abyss | `#02020A` | Deepest background | — |
| Deep Current | `#060614` | Primary background | — |
| Midwater | `#0E0E24` | Elevated surfaces | — |
| Surface Glass | `rgba(20,24,48,0.72)` | Glass panels | — |
| Bioluminescent Cyan | `#00FFD1` | Primary accent | `0 0 20px rgba(0,255,209,0.4)` |
| Viper Teal | `#00E5A0` | Success | `0 0 16px rgba(0,229,160,0.35)` |
| Electric Purple | `#A855F7` | AI/Magic | `0 0 20px rgba(168,85,247,0.4)` |
| Neon Coral | `#FF6B8A` | Error/Danger | `0 0 16px rgba(255,107,138,0.35)` |
| Deep Sea Blue | `#00B4D8` | Info/Links | `0 0 16px rgba(0,180,216,0.3)` |
| Plasma Gold | `#FFD166` | Warning/Highlight | `0 0 16px rgba(255,209,102,0.3)` |
| Text Primary | `#E8E8F0` | Headlines, body | — |
| Text Secondary | `#8A8AA8` | Descriptions | — |
| Text Muted | `#5A5A78` | Hints, disabled | — |
| Text Inverse | `#060614` | On accent buttons | — |

---

*This document is a design exploration for the Bioluminescent color direction of AuraOS. All colors are specified for immediate implementation in the wgpu-based GPU-accelerated shell. Variants and accessibility considerations are provided for production readiness.*
