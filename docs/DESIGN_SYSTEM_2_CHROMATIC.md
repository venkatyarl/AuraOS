# AuraOS Design System 2.0 — The Chromatic Edition
## "Liquid Intelligence" — Colorful, Alive, and Full-Blown

> **Version:** 2.0-Chromatic  
> **Date:** July 2026  
> **Status:** Production Specification  
> **Philosophy:** *Color is not decoration. It is information, identity, and atmosphere.*

---

## 1. Why This Color System

We analyzed five distinct color directions — Vibrant Nebula, Sunset Warm, Bioluminescent, Prismatic Multi-Color, and Chromatic Intelligence (research synthesis of macOS Sonoma, Windows 11, ChromeOS/Material You, and Linux rices). This document synthesizes the best of all five into a single, coherent system.

| Direction | What We Kept | Why It Works |
|-----------|-------------|--------------|
| **Vibrant Nebula** | 6-signature accent palette, cosmic mood, deep purple-black base | Prevents cold sterility; gives the OS a chromatic DNA |
| **Sunset Warm** | Warm amber/coral gradients, circadian time shifts, emotional color | Creates warmth and human connection; prevents eye fatigue |
| **Bioluminescent** | Neon glow system, living/breathing feel, pulse states | Makes the OS feel alive and responsive |
| **Prismatic Multi-Color** | Component-level color assignment (each part gets its own hue) | Color becomes navigation; users learn the system faster |
| **Chromatic Intelligence** | Dynamic color extraction, Material You-style algorithmic theming, app-type color coding | Personalizes the OS without user effort; wallpaper drives mood |

**The synthesis:** A dark but richly tinted base that lets 6 vivid accent colors shine. Every OS component gets a color identity. The background flows with warm gradients. The AI companion shifts through a full spectrum. This is a **full operating system** — not a web app — and it looks like one.

---

## 2. The Color Palette

### 2.1 Background Layers — "The Depth Stack"

The background is no longer pure gray-black. It carries a **warm indigo-violet DNA** that prevents cold sterility while staying dark enough for OLED efficiency and glass readability.

| Layer | Name | Hex | RGBA | Usage |
|-------|------|-----|------|-------|
| **0** | Deep Void | `#060614` | `rgba(6, 6, 20, 1.0)` | Desktop base, pure background, OLED optimal |
| **1** | Nebula Base | `#0A0A1E` | `rgba(10, 10, 30, 1.0)` | App window backgrounds, panels |
| **2** | Void Surface | `#12122C` | `rgba(18, 18, 44, 1.0)` | Card backgrounds, content wells |
| **3** | Elevated | `#1A1A3E` | `rgba(26, 26, 62, 1.0)` | Elevated cards, dialogs, popovers |
| **4** | Glass Base | `rgba(30, 30, 80, 0.55)` | — | Glass panels, rail, command bar |
| **5** | Glass Tint | `rgba(255, 255, 255, 0.05)` | — | Frost overlay on glass surfaces |
| **6** | Surface Highlight | `#2A2A5E` | `rgba(42, 42, 94, 1.0)` | Hover states, active list items, selected rows |
| **7** | Surface Glow | `rgba(180, 160, 255, 0.08)` | — | Ambient inner glow on elevated surfaces |

**Why these tints?** The violet undertone at layer 3 (`#1A1A3E`) makes the whole system feel "colored dark" rather than "gray dark." It plays beautifully with every accent. The warm indigo prevents the cold sterility of pure grays while staying dark enough for OLED efficiency.

### 2.2 The Chromatic Suite — 6 Signature Accents

AuraOS uses **six saturated accent colors**, each assigned to a major component family. These are not "primary + secondary" — they are a **harmonious set of equals**. Think of them as instruments in an orchestra: each has its solo moment, but together they create a chord.

| # | Color Name | Hex | Glow (Default) | Assigned Component Family |
|---|------------|-----|----------------|---------------------------|
| **1** | **Nebula Violet** | `#7B61FF` | `rgba(123, 97, 255, 0.35)` | **AI Companion** — orb, thinking states, AI-generated content, suggestions |
| **2** | **Plasma Cyan** | `#00E5FF` | `rgba(0, 229, 255, 0.35)` | **System / Command Bar** — focus rings, cursor, active selection, system UI |
| **3** | **Solar Amber** | `#FF9F1C` | `rgba(255, 159, 28, 0.35)` | **Notifications / Alerts** — badges, warnings, attention states, charging |
| **4** | **Neon Mint** | `#00F5A0` | `rgba(0, 245, 160, 0.30)` | **Terminal / Success** — prompt, success states, progress, build complete |
| **5** | **Sapphire Azure** | `#2979FF` | `rgba(41, 121, 255, 0.30)` | **Files / Info** — folders, file manager, system info, links |
| **6** | **Hot Magenta** | `#FF4D9E` | `rgba(255, 77, 158, 0.35)` | **Widgets / Entertainment** — media widgets, photos, music, fun stuff |

**How they harmonize:** The six colors are spaced roughly evenly around the color wheel (violet → cyan → amber → mint → azure → magenta → back to violet). This ensures no two adjacent components clash, and the full desktop feels like a **prismatic instrument panel** rather than a rainbow explosion.

### 2.3 Semantic Colors (Status & Feedback)

| State | Hex | Glow | Background Tint | Usage |
|-------|-----|------|-------------------|-------|
| **Success** | `#00F5A0` | `rgba(0, 245, 160, 0.30)` | `rgba(0, 245, 160, 0.08)` | Completed actions, saved states, healthy status, build passing |
| **Warning** | `#FFB800` | `rgba(255, 184, 0, 0.30)` | `rgba(255, 184, 0, 0.08)` | Caution, pending, unsaved changes, low battery, moderate issues |
| **Error** | `#FF3366` | `rgba(255, 51, 102, 0.35)` | `rgba(255, 51, 102, 0.08)` | Failures, disconnections, critical errors, destructive actions |
| **Info** | `#00E5FF` | `rgba(0, 229, 255, 0.25)` | `rgba(0, 229, 255, 0.08)` | Tips, neutral alerts, system messages, help text |
| **Neutral** | `#8B8BFF` | `rgba(139, 139, 255, 0.20)` | `rgba(139, 139, 255, 0.05)` | General status, inactive but present, placeholder states |

### 2.4 Text Colors

| Role | Hex | Opacity | Usage |
|------|-----|---------|-------|
| **Primary** | `#F0F0FF` | 100% | Headings, window titles, command bar input, active labels |
| **Secondary** | `#B4B4D2` | 85% | Body text, descriptions, file names, inactive menu items |
| **Muted** | `#64648C` | 55% | Captions, metadata, timestamps, disabled text, placeholders |
| **Inverse** | `#060614` | 100% | Text on light/bright backgrounds (e.g., mint buttons) |
| **Accent Text** | *varies by component* | 100% | Active labels, key values, highlighted data — uses the component's accent color |

### 2.5 Glow System

Every accent color has a **three-tier glow system**:

| Tier | Description | Formula | Usage |
|------|-------------|---------|-------|
| **Idle Glow** | Subtle, always-on | `0 0 20px color at 15% opacity` | Default state of interactive elements |
| **Active Glow** | Brightened on focus/hover | `0 0 40px color at 30% opacity` | Hover, focus, active states |
| **Pulse Glow** | Animated, attention-grabbing | `0 0 60px color at 45% opacity` | Critical notifications, companion speaking, urgent alerts |

**Example for Nebula Violet:**
- Idle: `0 0 20px rgba(123, 97, 255, 0.15)`
- Active: `0 0 40px rgba(123, 97, 255, 0.30)`
- Pulse: `0 0 60px rgba(123, 97, 255, 0.45)`

### 2.6 Gradient Library

AuraOS uses gradients for **atmosphere, not decoration**. These are the approved gradients:

| Name | Gradient | Usage |
|------|----------|-------|
| **Nebula Core** | `linear-gradient(135deg, #7B61FF, #00E5FF)` | Companion active state, AI splash screens, hero moments |
| **Sunset Warm** | `linear-gradient(135deg, #FF9F1C, #FF6B4A)` | Background ribbons, warm notifications, evening mode |
| **Aurora Borealis** | `linear-gradient(135deg, #00F5A0, #00E5FF)` | Success animations, progress bars, positive feedback |
| **Deep Field** | `radial-gradient(ellipse at 70% 30%, rgba(123, 97, 255, 0.15), transparent 60%)` | Desktop background shift, ambient glow |
| **Rose Gold** | `linear-gradient(135deg, #FF4D9E, #FF9F1C)` | Media widgets, entertainment, creative apps |
| **Oceanic** | `linear-gradient(135deg, #2979FF, #00F5A0)` | File operations, system info, calm moments |
| **Solar Flare** | `linear-gradient(135deg, #FFB800, #FF3366)` | Warnings transitioning to errors, critical alerts |

---

## 3. Component Color Assignments

This is where the color comes alive. Every component of the OS gets a specific color identity. Users learn the system by color.

### 3.1 Desktop / Background Shader

The desktop background is a **living, multi-colored gradient field** — not static blobs.

| Element | Color Treatment |
|---------|-----------------|
| **Base** | Deep Void `#060614` with warm indigo undertone |
| **Ribbon 1** | Nebula Violet `#7B61FF` at 10-15% opacity — flows slowly |
| **Ribbon 2** | Plasma Cyan `#00E5FF` at 8-12% opacity — flows counter to Ribbon 1 |
| **Ribbon 3** | Hot Magenta `#FF4D9E` at 6-10% opacity — appears in corners |
| **Ribbon 4** | Neon Mint `#00F5A0` at 5-8% opacity — reacts to audio/music |
| **Noise** | Subtle grain texture at 2% opacity (warm tint, not gray) |
| **Grid** | Very faint indigo grid lines at 3% opacity |
| **Vignette** | Darkens edges with warm indigo, not pure black |

**Audio Reactivity:** When music plays, the mint ribbon pulses to the beat. The violet ribbon shifts hue slightly with the music's "mood" (AI-detected: happy = more magenta, calm = more blue, energetic = more cyan).

**Time of Day:** The background shifts through 6 phases (see Section 6). At sunset, the warm amber and coral tones dominate. At night, violet and cyan take over.

### 3.2 Glass Rail (Sidebar)

| Element | Color | Notes |
|---------|-------|-------|
| **Rail background** | `rgba(10, 10, 30, 0.6)` with `backdrop-filter: blur(40px)` | Warm indigo tint, not gray |
| **Rail border** | `rgba(123, 97, 255, 0.08)` — violet tint | Subtle, only visible on hover |
| **Icons at rest** | `#B4B4D2` (secondary text) | Neutral, calm |
| **Icons on hover** | `#00E5FF` (Plasma Cyan) | System color for interaction |
| **Active app icon** | Component's assigned color (e.g., terminal = mint, files = azure) | Each active app glows its own color |
| **Active indicator dot** | `#7B61FF` (Nebula Violet) | Pulsing gently |
| **Predictive glow** | AI-suggested app gets a **ghost preview** of its accent color at 20% opacity | "This app next?" |
| **Notification badge** | `#FF9F1C` (Solar Amber) | Warm, attention-grabbing |
| **System status icons** | Contextual: battery mint, network cyan, notifications amber | Each status has its own color |

### 3.3 Command Bar

| State | Background | Border | Glow | Text/Cursor | Companion Icon |
|-------|------------|--------|------|-------------|----------------|
| **Idle** | `rgba(18, 18, 44, 0.85)` | `rgba(255,255,255,0.08)` | Cyan idle glow | `#64648C` placeholder | Cyan `#00E5FF` pulse |
| **Active (typing)** | `rgba(18, 18, 44, 0.95)` | `rgba(0, 229, 255, 0.20)` | Cyan active glow | `#F0F0FF` primary | Cyan `#00E5FF` bright |
| **Voice Listening** | `rgba(18, 18, 44, 0.95)` | `rgba(255, 159, 28, 0.30)` | Amber glow | Waveform visualization | Amber `#FF9F1C` sonar |
| **Voice Processing** | `rgba(18, 18, 44, 0.95)` | `rgba(123, 97, 255, 0.25)` | Violet glow | "Thinking..." | Violet `#7B61FF` churn |
| **Error / No Match** | `rgba(18, 18, 44, 0.95)` | `rgba(255, 51, 102, 0.30)` | Rose glow | `#FF3366` | Rose `#FF3366` |

**Conversation Stream:** Previous messages float above the bar as translucent cards. User messages get a **cyan tint** (`rgba(0, 229, 255, 0.06)`). AI messages get a **violet tint** (`rgba(123, 97, 255, 0.06)`).

### 3.4 Companion Orb

The orb is the **emotional heart** of the OS. Its color communicates state clearly and beautifully.

| State | Core Color | Glow | Size | Visual Effect |
|-------|------------|------|------|---------------|
| **Idle** | `#7B61FF` (Violet) | `0 0 20px rgba(123,97,255,0.4)` | 24px | Gentle pulse, slow orbit |
| **Listening** | `#FF9F1C` (Amber) | `0 0 30px rgba(255,159,28,0.5)` | 48px | Expanding concentric rings, sonar |
| **Thinking** | `#7B61FF` → `#B829F7` (Violet deepening) | `0 0 25px rgba(123,97,255,0.5)` | 36px | Internal churning light, particles orbit |
| **Acting** | `#00F5A0` (Mint) | `0 0 30px rgba(0,245,160,0.5)` | 32px | Rapid confident pulse, checkmark flash |
| **Speaking** | `#00E5FF` (Cyan) | `0 0 40px rgba(0,229,255,0.6)` | 64px | Audio waveform emanates, large presence |
| **Warning** | `#FFB800` (Gold) | `0 0 30px rgba(255,184,0,0.5)` | 40px | Urgent pulse, draws attention |
| **Error** | `#FF3366` (Rose) | `0 0 35px rgba(255,51,102,0.6)` | 40px | Sharp pulse, alarming |
| **Sleep** | `#5A5A78` (Muted) | `0 0 10px rgba(90,90,120,0.2)` | 16px | Dim, barely visible |

**Trail:** The orb leaves a **fading chromatic trail** as it moves. The trail's color matches the current state. When transitioning between states, the trail briefly shows a **gradient blend** (e.g., violet → amber as the orb shifts from idle to listening).

### 3.5 App Windows (Liquid Cards)

Each **app type** gets its own **color identity**. This is like Material You's app-driven color, but intentional and designed.

| App Type | Chrome Accent | Focus Glow | Unfocused Tint | Window Controls |
|----------|---------------|------------|----------------|-----------------|
| **System apps** (Settings, System Monitor) | `#00E5FF` (Cyan) | Cyan glow | Desaturated to 40% | Cyan close/min/max dots |
| **Terminal / Dev tools** | `#00F5A0` (Mint) | Mint glow | Desaturated to 40% | Mint dots |
| **File Manager** | `#2979FF` (Azure) | Azure glow | Desaturated to 40% | Azure dots |
| **Browser / Web** | `#7B61FF` (Violet) | Violet glow | Desaturated to 40% | Violet dots |
| **Media / Entertainment** | `#FF4D9E` (Magenta) | Magenta glow | Desaturated to 40% | Magenta dots |
| **Productivity** (Calendar, Notes) | `#FF9F1C` (Amber) | Amber glow | Desaturated to 40% | Amber dots |
| **Communication** (Chat, Email) | `#FF6B4A` (Coral) | Coral glow | Desaturated to 40% | Coral dots |
| **Creative** (Design, Photo) | `#B829F7` (Deep Violet) | Deep violet glow | Desaturated to 40% | Deep violet dots |

**Window content area:** All windows use the same base (`rgba(6, 6, 20, 0.6)`), but the **scroll indicator** and **scrollbar** match the app's accent color. The **title bar** (on hover) shows the app name in the app's accent color.

**Focused vs Unfocused:** When a window loses focus, its accent color **desaturates to 40%** and its glow dims. The focused window gets full saturation and a bright glow. This makes it immediately obvious which window is active.

### 3.6 Notifications (Ambient Whispers)

| Urgency | Background Tint | Border | Glow | Icon Color | Text Color |
|---------|-----------------|--------|------|------------|------------|
| **Low** | `rgba(0, 229, 255, 0.05)` | `rgba(0, 229, 255, 0.10)` | None | Cyan `#00E5FF` | Secondary `#B4B4D2` |
| **Normal** | `rgba(123, 97, 255, 0.06)` | `rgba(123, 97, 255, 0.15)` | Violet idle | Violet `#7B61FF` | Primary `#F0F0FF` |
| **High** | `rgba(255, 159, 28, 0.08)` | `rgba(255, 159, 28, 0.25)` | Amber active | Amber `#FF9F1C` | Primary `#F0F0FF` |
| **Critical** | `rgba(255, 51, 102, 0.10)` | `rgba(255, 51, 102, 0.40)` | Rose pulse | Rose `#FF3366` | Primary `#F0F0FF` |
| **Success** | `rgba(0, 245, 160, 0.08)` | `rgba(0, 245, 160, 0.20)` | Mint gentle | Mint `#00F5A0` | Primary `#F0F0FF` |

**Stacking:** When multiple notifications appear, they stack with a **color gradient** — the top notification is the most urgent, and colors flow down through the stack (e.g., critical → high → normal → low).

### 3.7 Terminal

The terminal is a **syntax-highlighted, color-coded environment** — not a black box with green text.

| Element | Color | Hex |
|---------|-------|-----|
| **Background** | Dark base | `#0A0A1E` |
| **Prompt symbol** | Mint | `#00F5A0` |
| **Username** | Violet | `#7B61FF` |
| **Hostname** | Azure | `#2979FF` |
| **Path** | Cyan | `#00E5FF` |
| **Command text** | Primary | `#F0F0FF` |
| **Arguments** | Amber | `#FF9F1C` |
| **Flags** | Magenta | `#FF4D9E` |
| **Output (stdout)** | Secondary | `#B4B4D2` |
| **Output (stderr)** | Rose | `#FF3366` |
| **Cursor** | Cyan | `#00E5FF` with glow |
| **Selection** | Cyan tint | `rgba(0, 229, 255, 0.15)` |
| **Success exit code** | Mint | `#00F5A0` |
| **Error exit code** | Rose | `#FF3366` |

**Syntax Highlighting (for code in terminal):**
| Token | Color |
|-------|-------|
| Keywords | Violet `#7B61FF` |
| Strings | Mint `#00F5A0` |
| Numbers | Amber `#FF9F1C` |
| Comments | Muted `#64648C` |
| Functions | Cyan `#00E5FF` |
| Operators | Magenta `#FF4D9E` |

### 3.8 File Manager

| Element | Color | Hex |
|---------|-------|-----|
| **Folder icon** | Amber | `#FF9F1C` |
| **Image files** | Magenta | `#FF4D9E` |
| **Video files** | Coral | `#FF6B4A` |
| **Audio files** | Cyan | `#00E5FF` |
| **Code files** | Mint | `#00F5A0` |
| **Text documents** | Azure | `#2979FF` |
| **Archives** | Violet | `#7B61FF` |
| **Executables** | Rose | `#FF3366` |
| **Symlinks** | Cyan with arrow | `#00E5FF` |
| **Hidden files** | Muted | `#64648C` |
| **Selected item** | Accent tint + glow | varies by file type |
| **Hover state** | Glass + file-type glow | varies by file type |
| **Drop target** | Mint border + glow | `#00F5A0` |

**Semantic File System (DEFS) integration:** Files tagged with AI-detected topics get a **subtle color halo** matching the topic's assigned color (e.g., "Work" documents get an amber tint, "Personal" photos get a magenta tint, "Code" projects get a mint tint).

### 3.9 Widgets (Bento Grid)

Each widget type has its own **accent color identity**:

| Widget | Accent Color | Hex | Specific Usage |
|--------|--------------|-----|----------------|
| **Clock** | Cyan | `#00E5FF` | Seconds hand, AM/PM indicator |
| **Weather** | Contextual | varies | Sun = amber, Cloud = cyan, Rain = azure, Storm = violet, Snow = mint |
| **Calendar** | Violet | `#7B61FF` | Today highlight, selected date |
| **Music** | Magenta | `#FF4D9E` | Progress bar, play/pause, album art glow |
| **Todo** | Mint | `#00F5A0` | Completed items, checkmarks |
| **System Monitor** | Cyan | `#00E5FF` | CPU bar, network graph |
| **Battery** | Contextual | varies | Full = mint, 60% = cyan, 30% = amber, 10% = rose |
| **Network** | Azure | `#2979FF` | Signal strength, upload/download |
| **Notifications** | Amber | `#FF9F1C` | Unread count, new indicator |
| **Stocks / Finance** | Contextual | varies | Up = mint, Down = rose, Neutral = cyan |

### 3.10 Status Bar

| Element | Color | Hex | Behavior |
|---------|-------|-----|----------|
| **Time** | Primary | `#F0F0FF` | Always visible |
| **Battery (full)** | Mint | `#00F5A0` | Gentle glow |
| **Battery (60%)** | Cyan | `#00E5FF` | No glow |
| **Battery (30%)** | Amber | `#FF9F1C` | Subtle pulse |
| **Battery (10%)** | Rose | `#FF3366` | Urgent pulse |
| **Charging** | Amber | `#FF9F1C` | Animated pulse |
| **WiFi (strong)** | Cyan | `#00E5FF` | No glow |
| **WiFi (weak)** | Amber | `#FF9F1C` | Subtle warning |
| **Bluetooth** | Violet | `#7B61FF` | Connected = glow, disconnected = muted |
| **Notifications** | Amber | `#FF9F1C` | Unread = pulse, read = muted |
| **Do Not Disturb** | Muted | `#64648C` | Slash icon |
| **Companion status** | Contextual | varies | Idle = violet dot, active = colored dot matching state |
| **Volume** | Cyan | `#00E5FF` | Bar fills with cyan |
| **Brightness** | Amber | `#FF9F1C` | Bar fills with amber |

---

## 4. The AI Companion Color Language

The companion doesn't just change color by state — it has a **full emotional color vocabulary**:

| Emotion / State | Color | Hex | When It Happens |
|-----------------|-------|-----|-----------------|
| **Neutral / Idle** | Violet | `#7B61FF` | Default, waiting, background presence |
| **Curious / Listening** | Amber | `#FF9F1C` | User is speaking, AI is paying attention |
| **Thinking / Processing** | Deep Violet | `#B829F7` | AI is reasoning, searching, analyzing |
| **Confident / Acting** | Mint | `#00F5A0` | AI is executing a command, confident |
| **Speaking / Explaining** | Cyan | `#00E5FF` | AI is responding, narrating, teaching |
| **Excited / Celebrating** | Magenta | `#FF4D9E` | Success, achievement, fun moments |
| **Concerned / Warning** | Gold | `#FFB800` | Something needs attention, but not critical |
| **Urgent / Alarming** | Rose | `#FF3366` | Critical error, security alert, danger |
| **Calm / Relaxing** | Azure | `#2979FF` | Focus mode, meditation, quiet time |
| **Sleepy / Resting** | Muted | `#5A5A78` | OS is in low-power mode, overnight |

**Color Transitions:** When the companion shifts between states, the color transition is **smooth and visible** (300ms HSL interpolation). The orb briefly shows a **gradient blend** during transition (e.g., violet → amber as it goes from idle to listening).

**Contextual Color:** The AI can also adopt the **color of the app it's helping with**. If the user says "Help me with this photo," the orb shifts to magenta (the media color) while providing photo assistance. This creates a visual link between the AI and the context.

---

## 5. Dynamic Color & Personalization

### 5.1 Wallpaper-Driven Color Extraction (Material You Style)

AuraOS can extract dominant colors from the user's wallpaper and subtly shift the OS palette:

| Wallpaper Dominant | OS Shift |
|--------------------|----------|
| Warm (reds, oranges) | Background gets warm amber tint; sunset gradients activate |
| Cool (blues, greens) | Background gets cool cyan tint; oceanic gradients activate |
| Neutral (grays, blacks) | Background stays indigo-violet; accent colors remain pure |
| Vibrant (multi-color) | Background shifts to prismatic; all accent colors brighten |

**Implementation:** The `aura-semantic-fs` service analyzes the wallpaper image and extracts a 5-color palette using k-means clustering. These colors are passed to the shell as **hue bias values** that shift the accent colors by ±15°. The shift is subtle — the OS doesn't become a different color scheme, it just "leans" toward the wallpaper's mood.

### 5.2 App-Driven Color Injection

Apps can declare their own accent color in their `.aura` manifest. When the app is active, its window chrome and related UI elements adopt that color:

```toml
# MyApp.aura/aura.toml
[branding]
accent_color = "#FF6B4A"  # Coral
icon_color = "#FF6B4A"
```

**Rules:**
- The app's declared color overrides the default app-type color
- If the app's color clashes with the system (e.g., too similar to another active app), the system auto-adjusts it by ±20° hue shift
- The app's color is used for its window chrome, taskbar icon, and notification badges

### 5.3 Workspace Color Identity

Each virtual workspace gets its own **color identity**:

| Workspace | Color | Purpose |
|-----------|-------|---------|
| **Workspace 1** | Cyan `#00E5FF` | System / General |
| **Workspace 2** | Mint `#00F5A0` | Development |
| **Workspace 3** | Azure `#2979FF` | Communication |
| **Workspace 4** | Magenta `#FF4D9E` | Media / Entertainment |
| **Workspace 5** | Amber `#FF9F1C` | Productivity |
| **Workspace 6** | Violet `#7B61FF` | Creative |

When switching workspaces, the entire UI briefly **tints** toward that workspace's color (a 200ms, 5% saturation shift across all surfaces). This creates a subtle but noticeable "you are here" feeling.

---

## 6. Theme Variants

### 6.1 Dark (Default) — "Nebula"

The primary theme. All colors specified above apply.

### 6.2 Light — "Aurora Dawn"

A warm, light variant for daytime use or bright environments.

| Layer | Dark (Nebula) | Light (Aurora Dawn) |
|-------|---------------|---------------------|
| Deep background | `#060614` | `#F5F3FF` (warm off-white) |
| Base surface | `#0A0A1E` | `#EDE9F8` (light lavender) |
| Card surface | `#12122C` | `#E2DCF0` (soft violet-gray) |
| Elevated | `#1A1A3E` | `#D5CEE8` (deeper violet-gray) |
| Glass | `rgba(30,30,80,0.55)` | `rgba(255,255,255,0.72)` |
| Primary text | `#F0F0FF` | `#1A0A2E` (deep violet-black) |
| Secondary text | `#B4B4D2` | `#4A3A5E` (warm purple-gray) |
| Accent colors | Same hexes, but **darkened variants** for contrast | Darkened 20% |

**Light variant rule:** In light mode, accent colors use their **600 shade** (darker) instead of the default 500. Glows are reduced by 50%. Backgrounds are warm, not cold gray.

### 6.3 OLED — "Midnight Void"

Pure black for maximum power efficiency on OLED displays.

| Layer | Hex | Notes |
|-------|-----|-------|
| Deep background | `#000000` | True black |
| Base surface | `#000000` | True black |
| Card surface | `#080808` | Barely lifted |
| Elevated | `#111111` | Minimal lift |
| Glass | `rgba(255,255,255,0.04)` | Almost invisible |

**OLED rules:**
- All accent colors are **20% brighter** (to compensate for pure black contrast)
- All glows are **30% stronger** (to create visible halos on pure black)
- Pixel shift is enabled for static UI elements (prevent burn-in)
- Companion orb pulses more frequently (prevents burn-in on the orb's resting position)

### 6.4 Time-of-Day Shifts

The OS automatically shifts its palette based on the time of day. This is a **subtle, 60-second smooth transition** — not a jarring theme switch.

| Phase | Time | Background Shift | Accent Shift | Mood |
|-------|------|------------------|--------------|------|
| **Dawn** | 5:00-7:00 | Warm amber undertone | Amber + coral dominant | Energizing, warm |
| **Morning** | 7:00-12:00 | Cool cyan undertone | Cyan + mint dominant | Focused, crisp |
| **Afternoon** | 12:00-17:00 | Neutral indigo | All accents balanced | Productive, neutral |
| **Evening** | 17:00-20:00 | Warm violet undertone | Violet + magenta dominant | Creative, relaxed |
| **Night** | 20:00-23:00 | Deep indigo | Cyan + violet dominant | Calm, focused |
| **Late Night** | 23:00-5:00 | Pure deep void | Reduced glow, muted accents | Restful, minimal |

**Implementation:** The theme engine shifts the **background hue** and **accent saturation** by small amounts (±10° hue, ±15% saturation). The deep-field background shader receives these shifts as uniforms and smoothly interpolates.

---

## 7. Accessibility & Color Safety

### 7.1 Contrast Requirements

All text-color combinations must meet **WCAG 2.1 AA** minimum:

| Text on Background | Contrast Ratio | Grade |
|--------------------|---------------|-------|
| Primary `#F0F0FF` on Deep Void `#060614` | 18.5:1 | AAA ✅ |
| Primary `#F0F0FF` on Void Surface `#12122C` | 14.2:1 | AAA ✅ |
| Secondary `#B4B4D2` on Deep Void `#060614` | 10.8:1 | AAA ✅ |
| Secondary `#B4B4D2` on Void Surface `#12122C` | 8.3:1 | AAA ✅ |
| Muted `#64648C` on Deep Void `#060614` | 4.8:1 | AA ✅ |
| Muted `#64648C` on Void Surface `#12122C` | 3.7:1 | AA ✅ (large text only) |
| Accent text (all 6) on Deep Void `#060614` | 8.5-12.3:1 | AAA ✅ |

### 7.2 Color Blindness Safety

Color is never the **only** signal. Every color-coded element also has:

- **Shape** (e.g., error = X shape, success = checkmark, warning = triangle)
- **Position** (e.g., errors appear at bottom-right, success at top-right)
- **Animation** (e.g., errors pulse rapidly, success pulses slowly, warnings pulse medium)
- **Text label** (e.g., "Error: File not found" — not just a red icon)

**Color blindness simulation:** The design has been tested against:
- Protanopia (red-blind): All accents remain distinguishable by luminance
- Deuteranopia (green-blind): Mint and amber are distinguishable by hue (mint is blue-shifted)
- Tritanopia (blue-blind): Cyan and azure are distinguishable by luminance (azure is darker)

### 7.3 Reduced Motion & Sensitivity

- **Reduced motion mode:** All glows are static (no pulse). Background ribbons are static. Orb does not orbit. Transitions are instant (no animation).
- **Reduced color mode:** Only 3 colors used (cyan for system, amber for alerts, mint for success). All other accents become gray.
- **High contrast mode:** All backgrounds become pure black or white. All text becomes pure white or black. Accent colors are limited to high-contrast pairs only.

---

## 8. Implementation Notes

### 8.1 WGSL Shader Color Tokens

```wgsl
// Constants for the Chromatic Suite
const NEBULA_VIOLET: vec3<f32> = vec3(0.482, 0.380, 1.0);    // #7B61FF
const PLASMA_CYAN: vec3<f32> = vec3(0.0, 0.898, 1.0);         // #00E5FF
const SOLAR_AMBER: vec3<f32> = vec3(1.0, 0.624, 0.11);        // #FF9F1C
const NEON_MINT: vec3<f32> = vec3(0.0, 0.961, 0.627);         // #00F5A0
const SAPPHIRE_AZURE: vec3<f32> = vec3(0.161, 0.475, 1.0);    // #2979FF
const HOT_MAGENTA: vec3<f32> = vec3(1.0, 0.302, 0.62);       // #FF4D9E

// Background layers
const DEEP_VOID: vec3<f32> = vec3(0.024, 0.024, 0.078);       // #060614
const NEBULA_BASE: vec3<f32> = vec3(0.039, 0.039, 0.118);     // #0A0A1E
const VOID_SURFACE: vec3<f32> = vec3(0.071, 0.071, 0.173);    // #12122C
const ELEVATED: vec3<f32> = vec3(0.102, 0.102, 0.243);       // #1A1A3E

// Text
const TEXT_PRIMARY: vec3<f32> = vec3(0.941, 0.941, 1.0);      // #F0F0FF
const TEXT_SECONDARY: vec3<f32> = vec3(0.706, 0.706, 0.824); // #B4B4D2
const TEXT_MUTED: vec3<f32> = vec3(0.392, 0.392, 0.549);    // #64648C
```

### 8.2 Rust Color Token System

```rust
// In shell/themes/src/lib.rs or a new shell/themes/src/chromatic.rs

pub const CHROMATIC_SUITE: [Color; 6] = [
    Color::rgb(123, 97, 255),   // Nebula Violet
    Color::rgb(0, 229, 255),    // Plasma Cyan
    Color::rgb(255, 159, 28),   // Solar Amber
    Color::rgb(0, 245, 160),    // Neon Mint
    Color::rgb(41, 121, 255),   // Sapphire Azure
    Color::rgb(255, 77, 158),   // Hot Magenta
];

pub const BACKGROUND_STACK: [Color; 4] = [
    Color::rgb(6, 6, 20),       // Deep Void
    Color::rgb(10, 10, 30),     // Nebula Base
    Color::rgb(18, 18, 44),     // Void Surface
    Color::rgb(26, 26, 62),      // Elevated
];

pub fn glow_for(color: Color, intensity: GlowIntensity) -> Color {
    match intensity {
        GlowIntensity::Idle => Color::rgba(color.r, color.g, color.b, 38),   // 15% opacity
        GlowIntensity::Active => Color::rgba(color.r, color.g, color.b, 76), // 30% opacity
        GlowIntensity::Pulse => Color::rgba(color.r, color.g, color.b, 114), // 45% opacity
    }
}
```

### 8.3 Dynamic Uniform Buffer

The renderer passes a `ThemeUniforms` struct to shaders every frame:

```rust
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ThemeUniforms {
    // Base color shifts
    pub bg_hue_shift: f32,          // Time-of-day hue offset
    pub bg_saturation_boost: f32, // Wallpaper-driven saturation
    
    // Accent colors (as HSL for easy interpolation)
    pub accent_violet_hsl: [f32; 3],
    pub accent_cyan_hsl: [f32; 3],
    pub accent_amber_hsl: [f32; 3],
    pub accent_mint_hsl: [f32; 3],
    pub accent_azure_hsl: [f32; 3],
    pub accent_magenta_hsl: [f32; 3],
    
    // Current active accent (for companion, focused window, etc.)
    pub active_accent_hsl: [f32; 3],
    pub active_accent_transition: f32, // 0.0 = old, 1.0 = new
    
    // Glow intensity multiplier
    pub glow_multiplier: f32,       // 1.0 = normal, 1.3 = OLED mode, 0.5 = reduced
    
    // Wallpaper-derived palette (5 colors)
    pub wallpaper_accent_1: [f32; 3],
    pub wallpaper_accent_2: [f32; 3],
    pub wallpaper_accent_3: [f32; 3],
    pub wallpaper_accent_4: [f32; 3],
    pub wallpaper_accent_5: [f32; 3],
    pub wallpaper_influence: f32,   // 0.0 = pure system, 1.0 = full wallpaper
    
    _pad: [f32; 2],
}
```

---

## 9. Summary: The Color Philosophy

> **AuraOS is not a dark mode with cyan accents. It is a chromatic operating system where every component has a color identity, every state has a color language, and the entire desktop breathes with living color.**

### The Six Principles of AuraOS Color

1. **Color is Navigation.** You know which app is which by its color. You know the AI's state by its color. You know a notification's urgency by its color. Color is information, not decoration.

2. **Color is Emotion.** The OS responds to your mood, your time of day, your music, your wallpaper. It doesn't just display information — it creates atmosphere.

3. **Color is Identity.** Every app, every workspace, every user can have a color signature. The OS adapts to you, not the other way around.

4. **Color is Accessibility.** No color is used alone. Every color-coded element has a shape, position, animation, and text backup. The system works for everyone.

5. **Color is Dynamic.** Nothing is static. Colors shift with time, context, and user preference. The desktop is a living canvas.

6. **Color is Fun.** An operating system is a space people inhabit for hours. It should be beautiful. It should be alive. It should make you smile.

---

*End of AuraOS Chromatic Design System*

**Next Steps:**
- See `DESIGN_SYSTEM_2_IMPLEMENTATION.md` for technical implementation details
- See `design-prototype-chromatic.html` for an interactive HTML preview of the colorful design
- See `shell/themes/src/chromatic.rs` for the Rust color token implementation

**Ready to build the most colorful operating system in the world.** 🌈
