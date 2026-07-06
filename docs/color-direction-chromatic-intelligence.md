# AuraOS Color Direction: "Chromatic Intelligence"
## A Comprehensive Color Design System for the AI-Native Desktop

> **Direction:** Colorful OS Research — macOS Sonoma · Windows 11 · ChromeOS · Linux Rices  
> **Date:** July 2026  
> **Status:** Design Exploration  
> **Philosophy:** *More color. Everywhere. Crisp, clean, alive.*

---

## 1. Research Synthesis: How Modern OSes Use Color

### macOS Sonoma
- **Vibrant Accent Colors**: System-wide accent (blue, purple, pink, red, orange, yellow, green) bleeds into selection states, focus rings, toggle switches, and window chrome
- **Dynamic Wallpapers**: Aerial shifts color temperature across the whole OS chrome subtly
- **Translucency as Color Amplifier**: The menu bar and sidebars use vibrancy — the background color *tints* the glass, so your wallpaper affects the whole UI palette
- **Colorful Icons**: Every app icon is a saturated gem; the Dock becomes a rainbow of color
- **Key Takeaway**: Color is **ambient**, not just functional. It seeps into every surface.

### Windows 11
- **Mica Material**: Alt-F4 dialog, settings, file manager — all pull color from the wallpaper beneath, creating a cohesive but subtle colored base
- **Accent in Details**: Taskbar hover states, window borders, progress bars, toggle switches
- **Fluent Emojis**: Full-color, expressive emoji set everywhere
- **Key Takeaway**: Color is **systemic** — the wallpaper drives the whole OS mood through the material system.

### ChromeOS / Material You
- **Dynamic Color Extraction**: The OS extracts the dominant color from your wallpaper and generates a tonal palette (primary, secondary, tertiary, surface variants)
- **Colorful Everywhere**: Every button, icon, card, and surface gets a color family assignment — nothing is pure gray
- **Monet Engine**: Tonal palettes mean even "white" surfaces have a warm or cool tint
- **Key Takeaway**: Color is **algorithmic** — the system generates color harmony so nothing clashes.

### Linux Rices (r/unixporn, Hyprland, etc.)
- **Unapologetic Color**: Neon pinks, electric cyans, deep violets — users fully commit to a color identity
- **Gradients as Identity**: Bar gradients, window borders, terminal backgrounds all share a gradient DNA
- **Color for Information Density**: Different colors for different window types, workspace indicators, active/inactive states
- **Key Takeaway**: Color is **expressive** — it declares personality without apology.

### The AuraOS Synthesis

We take the **systemic harmony** of Material You, the **ambient color bleed** of macOS vibrancy, the **cohesive material tinting** of Windows 11 Mica, and the **expressive boldness** of Linux rices. The result: an OS where color is not decoration — it is **information, identity, and atmosphere**.

---

## 2. The Color Palette

### 2.1 Background Layering (The "Depth Stack")

AuraOS layers backgrounds from the deepest void to the most elevated glass surface. Each layer gets a subtle color tint so nothing is pure gray/black.

| Level | Name | Hex | Usage | Tint Direction |
|-------|------|-----|-------|--------------|
| **0** | Deep Void | `#060614` | OLED pure black, deepest background | Neutral (absorbs light) |
| **1** | Nebula Base | `#0A0A1E` | Primary desktop, window chrome | Deep indigo undertone |
| **2** | Void Surface | `#12122C` | Card backgrounds, panel interiors | Warm indigo, slightly elevated |
| **3** | Glass Base | `#1A1A3E` | Elevated cards, floating panels | Rich indigo with violet warmth |
| **4** | Glass Tint | `rgba(255,255,255,0.05)` | Frosted glass overlay | Pure white at 5% opacity |
| **5** | Surface Highlight | `#2A2A5E` | Hover states, active list items, selected rows | Luminous indigo-violet |
| **6** | Surface Glow | `rgba(180, 160, 255, 0.08)` | Ambient inner glow on elevated surfaces | Soft violet luminescence |

**Why these tints?** The background stack carries a **warm indigo-violet DNA** — it prevents the cold sterility of pure grays while staying dark enough for OLED efficiency and glass readability. The violet undertone plays beautifully with every accent color in the system.

### 2.2 Primary Accent Color

The primary accent is **adaptive by default** but defaults to a vibrant, energetic cyan that feels AI-native and futuristic.

| State | Hex | Glow | Usage |
|-------|-----|------|-------|
| **Default (Idle)** | `#00E0FF` | `rgba(0, 224, 255, 0.35)` | Default selection, focus rings, toggle switches, active indicators |
| **Hover** | `#33E9FF` | `rgba(0, 224, 255, 0.50)` | Hover states on accent-colored elements |
| **Pressed** | `#00C4E0` | `rgba(0, 196, 224, 0.60)` | Active/pressed states |
| **Disabled** | `rgba(0, 224, 255, 0.30)` | `rgba(0, 224, 255, 0.10)` | Muted accent when interaction is blocked |

**The Primary Accent shifts dynamically** based on context (see Section 5), but `#00E0FF` is the "home" color users return to.

### 2.3 Secondary Accent Colors (The "Chromatic Suite")

These five colors are used for distinct component families, status states, and app branding. They are intentionally **saturated and vivid** — this is a colorful OS, not a muted one.

| Color Name | Hex | Glow | Assigned To |
|------------|-----|------|-------------|
| **Cyan (Primary)** | `#00E0FF` | `rgba(0, 224, 255, 0.35)` | Default accent, focus, AI idle, selection, links |
| **Amber (Voice)** | `#FFB800` | `rgba(255, 184, 0, 0.35)` | Voice/listening states, warnings, warm notifications, media |
| **Violet (AI)** | `#B04CFF` | `rgba(176, 76, 255, 0.35)` | AI thinking, creative tools, purple-tinted apps, magic/wonder moments |
| **Emerald (Action)** | `#00E676` | `rgba(0, 230, 118, 0.35)` | Success, active tasks, file operations, building/coding, positive feedback |
| **Rose (Urgent)** | `#FF5E8A` | `rgba(255, 94, 138, 0.35)` | Errors, critical notifications, destructive actions, alerts, love/hearts |
| **Coral (Social)** | `#FF7A45` | `rgba(255, 122, 69, 0.35)` | Communication, messages, collaboration, human connection, social widgets |

**Glow intensities scale with interaction depth:**
- Rest: `0.15` opacity
- Hover: `0.30` opacity
- Active/Focused: `0.45` opacity
- Pulse/Animated: `0.55` opacity (with 1.5s ease-in-out pulse)

### 2.4 Semantic Colors (Enhanced with Personality)

Semantic colors are not flat. They carry subtle glow and are assigned expressive names.

| Semantic | Hex | Glow | Dark Variant | Usage |
|----------|-----|------|--------------|-------|
| **Success** | `#00E676` | `rgba(0, 230, 118, 0.30)` | `#00C060` | Task completed, file saved, checkmark, progress complete, terminal success |
| **Warning** | `#FFB800` | `rgba(255, 184, 0, 0.30)` | `#E0A000` | Caution, pending, low battery, unsaved changes, attention needed |
| **Error** | `#FF5E8A` | `rgba(255, 94, 138, 0.30)` | `#E05070` | Failure, critical alert, disconnected, delete confirmation, crash |
| **Info** | `#00E0FF` | `rgba(0, 224, 255, 0.30)` | `#00C0E0` | Tip, notification, update available, neutral status, educational |
| **Neutral** | `#8A8AB4` | `rgba(138, 138, 180, 0.20)` | `#6A6A94` | Disabled, placeholder, offline, unknown status, loading idle |

### 2.5 Text Colors (Luminous Hierarchy)

Text colors are designed for maximum readability on dark surfaces while carrying subtle warmth to avoid the harshness of pure white.

| Role | Hex | Opacity | Glow | Usage |
|------|-----|---------|------|-------|
| **Primary** | `#F0F0FF` | 100% | None | Headings, body text, important labels, window titles |
| **Secondary** | `#B4B4D2` | 75% | None | Descriptions, metadata, secondary labels, captions |
| **Muted** | `#7A7AA0` | 50% | None | Timestamps, placeholders, disabled text, hints, technical readouts |
| **Inverse** | `#060614` | 100% | None | Text on light/bright surfaces (buttons, toasts, light mode) |
| **Accent Text** | `#00E0FF` | 100% | `rgba(0,224,255,0.15)` | Links, interactive text, highlighted keywords, AI-generated text |
| **Ghost Text** | `#5A5A80` | 35% | None | Very subtle labels, watermark text, background typography |

### 2.6 Gradient Combinations (The "Atmosphere System")

Gradients are used for **atmospheric backgrounds, hero surfaces, and accent halos**. They are not decorative — they communicate state, depth, and emotion.

| Gradient Name | Colors | Direction | Usage |
|---------------|--------|-----------|-------|
| **Deep Field** | `#060614` → `#0A0A1E` → `#12122C` | Radial from center | Default desktop background, the "void" |
| **Aurora Glow** | `#00E0FF` → `#B04CFF` → `#FF5E8A` | 135° diagonal | AI companion active state, creative mode, background when AI is processing |
| **Solar Flare** | `#FFB800` → `#FF7A45` → `#FF5E8A` | 90° vertical | Morning energy mode, warm notifications, sunrise background shift |
| **Oceanic** | `#00E0FF` → `#00A0C0` → `#2A2A5E` | 180° vertical | Focus mode, calm state, deep work session, cool atmosphere |
| **Emerald City** | `#00E676` → `#00E0FF` → `#2A2A5E` | 45° diagonal | Success/completion celebration, build mode, coding session, productive state |
| **Rose Gold** | `#FF5E8A` → `#FFB800` → `#2A2A5E` | 120° diagonal | Urgent but warm, social notification, love/favorites, critical but human |
| **Glass Reflection** | `rgba(255,255,255,0.10)` → `rgba(255,255,255,0.02)` | Top-to-bottom | All glass surfaces, simulating light hitting the top edge of a glass panel |
| **Edge Refraction** | `rgba(0,224,255,0.15)` → `rgba(0,224,255,0.00)` | Inward from border | Focused window borders, active selection glow, companion orb edge |

---

## 3. Component Color Assignments

### 3.1 Desktop / Background

| Element | Hex | Notes |
|---------|-----|-------|
| **Base background** | `#060614` | Deep void, OLED-optimal |
| **Ambient shader base** | `#0A0A1E` | The living background has indigo DNA |
| **Shader ribbons** | Gradient: `#00E0FF` → `#B04CFF` → `#FF5E8A` | Flowing, luminous, reactive to AI state |
| **Shader accent shift** | `#FFB800` / `#00E676` | When companion changes state, dominant ribbon color shifts |
| **Desktop icons** | Per-file-type coloring (see File Manager) | Icons glow with their type color at rest |
| **Mouse trail** | `rgba(0,224,255,0.20)` | Fading cyan trail following cursor, 800ms fade |
| **Selection lasso** | `rgba(0,224,255,0.15)` fill, `#00E0FF` stroke | Semi-transparent fill with bright cyan border |

### 3.2 Glass Rail (Sidebar)

| Element | State | Background | Icon | Indicator | Glow |
|---------|-------|------------|------|-----------|------|
| **Rail background** | Collapsed | `rgba(10, 10, 30, 0.65)` | — | — | `rgba(0,224,255,0.05)` ambient |
| **Rail background** | Expanded | `rgba(10, 10, 30, 0.80)` | — | — | `rgba(0,224,255,0.10)` ambient |
| **App icon** | Idle | — | `#B4B4D2` | — | None |
| **App icon** | Hover | — | `#F0F0FF` | — | `rgba(0,224,255,0.25)` |
| **App icon** | Active | — | `#00E0FF` | `#00E0FF` dot | `rgba(0,224,255,0.40)` |
| **Active indicator** | Pulsing | — | — | `#00E0FF` 4px dot | `rgba(0,224,255,0.50)` pulse |
| **AI-suggested app** | Predicted | — | `#B04CFF` | `#B04CFF` dot | `rgba(176,76,255,0.30)` |
| **System icons** | Bottom | — | `#7A7AA0` | — | None |
| **Divider** | — | `rgba(255,255,255,0.06)` | — | — | — |
| **Expand handle** | — | `#2A2A5E` | `#B4B4D2` | — | `rgba(0,224,255,0.15)` on hover |

**The Rail has a colored "aura"** — when the companion is in a specific state, the entire rail subtly tints:
- Idle: No tint (neutral)
- Listening: `rgba(255,184,0,0.08)` — warm amber wash
- Thinking: `rgba(176,76,255,0.08)` — violet wash
- Acting: `rgba(0,230,118,0.08)` — emerald wash

### 3.3 Command Bar

| Element | State | Background | Border | Text | Glow | Accent |
|---------|-------|------------|--------|------|------|--------|
| **Bar** | Idle | `rgba(18, 18, 44, 0.50)` | `rgba(255,255,255,0.06)` | `#7A7AA0` | None | Inner cyan pulse at 0.8s |
| **Bar** | Hover | `rgba(18, 18, 44, 0.70)` | `rgba(255,255,255,0.10)` | `#B4B4D2` | `rgba(0,224,255,0.10)` | — |
| **Bar** | Active (typing) | `rgba(18, 18, 44, 0.90)` | `#00E0FF` 1px | `#F0F0FF` | `rgba(0,224,255,0.30)` | Chromatic edge refraction |
| **Bar** | Voice (listening) | `rgba(40, 30, 10, 0.85)` | `#FFB800` 1px | `#FFB800` | `rgba(255,184,0,0.40)` | Waveform inside bar |
| **Bar** | Voice (processing) | `rgba(30, 20, 50, 0.85)` | `#B04CFF` 1px | `#B04CFF` | `rgba(176,76,255,0.40)` | Spinner particles |
| **Placeholder** | — | — | — | `#7A7AA0` | — | — |
| **Suggestion card** | — | `rgba(26, 26, 62, 0.90)` | `rgba(0,224,255,0.15)` | `#F0F0FF` | `rgba(0,224,255,0.15)` | Accent-tinted top border |
| **Shortcut hint** | — | — | — | `#B04CFF` | — | Violet to distinguish from content |
| **Mic icon** | Idle | — | — | `#7A7AA0` | — | — |
| **Mic icon** | Active | — | — | `#FFB800` | `rgba(255,184,0,0.40)` | Pulsing |

### 3.4 Companion Orb

| State | Fill | Core Glow | Outer Ring | Secondary Effect | Size |
|-------|------|-----------|------------|------------------|------|
| **Idle** | `#00E0FF` | `rgba(0,224,255,0.35)` | None | Gentle 2.5s breathe pulse | 24px |
| **Idle (hover)** | `#33E9FF` | `rgba(0,224,255,0.50)` | None | Brighten + slight expansion | 28px |
| **Listening** | `#FFB800` | `rgba(255,184,0,0.45)` | Expanding amber rings | Waveform wrapping orb | 48px |
| **Thinking** | `#B04CFF` | `rgba(176,76,255,0.45)` | Rapid violet particle orbit | Internal "churning" light noise | 36px |
| **Acting** | `#00E676` | `rgba(0,230,118,0.45)` | Fading green trail arc | Checkmark flash overlay | 32px |
| **Speaking** | Gradient: `#00E0FF` → `#B04CFF` | `rgba(0,224,255,0.50)` | Audio waveform emanating | Text bubble appears nearby | 64px |
| **Error** | `#FF5E8A` | `rgba(255,94,138,0.50)` | Shaking + red pulse | Warning icon overlay | 36px |
| **Success** | `#00E676` | `rgba(0,230,118,0.50)` | Expanding green ring | Checkmark + sparkle | 36px |
| **Drag (moving)** | `#00E0FF` | `rgba(0,224,255,0.30)` | Fading trail | Motion blur + physics | 24px |

**Orb Trail Colors**: When the orb moves, it leaves a fading trail of the current state color. Trail opacity fades from 0.30 to 0 over 600ms.

### 3.5 App Windows (Liquid Cards)

| Element | State | Background | Border | Title | Shadow | Glow |
|---------|-------|------------|--------|-------|--------|------|
| **Window chrome** | Unfocused | `rgba(18, 18, 44, 0.70)` | `rgba(255,255,255,0.04)` | `#7A7AA0` | `0 16px 48px rgba(0,0,0,0.5)` | None |
| **Window chrome** | Focused | `rgba(18, 18, 44, 0.85)` | `rgba(0,224,255,0.20)` | `#F0F0FF` | `0 24px 64px rgba(0,0,0,0.6)` | `rgba(0,224,255,0.15)` edge |
| **Window chrome** | Dragging | `rgba(18, 18, 44, 0.90)` | `rgba(0,224,255,0.30)` | `#F0F0FF` | `0 32px 80px rgba(0,0,0,0.7)` | `rgba(0,224,255,0.25)` edge |
| **Content area** | — | `rgba(12, 12, 28, 0.95)` | None | — | Inner shadow for scroll | None |
| **Top grab area** | Hover | `rgba(255,255,255,0.02)` | None | `#B4B4D2` | — | None |
| **Close button** | — | `#FF5E8A` | None | — | — | `rgba(255,94,138,0.40)` on hover |
| **Minimize button** | — | `#FFB800` | None | — | — | `rgba(255,184,0,0.40)` on hover |
| **Maximize button** | — | `#00E676` | None | — | — | `rgba(0,230,118,0.40)` on hover |
| **Resize corner** | — | `#2A2A5E` | — | — | — | `rgba(0,224,255,0.30)` on drag |
| **Scroll thumb** | — | `rgba(0,224,255,0.30)` | None | — | — | `rgba(0,224,255,0.20)` |
| **Scroll track** | — | `rgba(255,255,255,0.03)` | None | — | — | None |

**Window Color Identity by App Type**:
| App Type | Tinted Border | Content Accent | Example |
|----------|--------------|----------------|---------|
| System | `#00E0FF` | Cyan | Settings, file manager |
| Creative | `#B04CFF` | Violet | Photo editor, music, design |
| Communication | `#FF7A45` | Coral | Chat, email, video call |
| Development | `#00E676` | Emerald | Terminal, code editor, git |
| Productivity | `#FFB800` | Amber | Calendar, notes, tasks |
| Entertainment | `#FF5E8A` | Rose | Games, video player |

**The window border color is a subtle 1px tint** that matches the app's accent family. This creates a "color-coded workspace" effect.

### 3.6 Notifications (Ambient Whispers)

| Priority | Background | Border | Icon | Title | Body | Glow | Sound |
|----------|------------|--------|------|-------|------|------|-------|
| **Subtle** | `rgba(18, 18, 44, 0.75)` | `rgba(255,255,255,0.06)` | `#B4B4D2` | `#B4B4D2` | `#7A7AA0` | `rgba(0,224,255,0.10)` | None |
| **Normal** | `rgba(18, 18, 44, 0.85)` | `rgba(0,224,255,0.15)` | `#00E0FF` | `#F0F0FF` | `#B4B4D2` | `rgba(0,224,255,0.20)` | Glass chime |
| **Urgent** | `rgba(40, 18, 30, 0.90)` | `rgba(255,94,138,0.30)` | `#FF5E8A` | `#FF5E8A` | `#FFB4C8` | `rgba(255,94,138,0.35)` | Alert tone |
| **Critical** | `rgba(60, 20, 30, 0.95)` | `#FF5E8A` 2px | `#FF5E8A` | `#FFFFFF` | `#FFB4C8` | `rgba(255,94,138,0.50)` pulse | Urgent alarm |
| **Success** | `rgba(18, 40, 30, 0.85)` | `rgba(0,230,118,0.20)` | `#00E676` | `#00E676` | `#B4FFD2` | `rgba(0,230,118,0.25)` | Success ping |
| **Social** | `rgba(40, 25, 20, 0.85)` | `rgba(255,122,69,0.20)` | `#FF7A45` | `#FF7A45` | `#FFD4C0` | `rgba(255,122,69,0.25)` | Social chime |

**Notification Stack Colors**: When multiple notifications stack, each one gets a slightly different background tint to create depth:
- Bottom (oldest): `rgba(18, 18, 44, 0.60)` — most transparent
- Middle: `rgba(18, 18, 44, 0.75)` — medium
- Top (newest): `rgba(18, 18, 44, 0.90)` — most opaque, brightest border

### 3.7 Terminal

| Element | Hex | Glow | Notes |
|---------|-----|------|-------|
| **Background** | `#0A0A14` | None | Slightly warmer than desktop |
| **Prompt** | `#00E0FF` | `rgba(0,224,255,0.15)` | Cyan, user@host |
| **Prompt path** | `#B04CFF` | None | Violet, current directory |
| **Command text** | `#F0F0FF` | None | User input |
| **Output text** | `#B4B4D2` | None | Command output |
| **Success output** | `#00E676` | None | `0` exit code, green |
| **Error output** | `#FF5E8A` | None | Non-zero exit, red |
| **Warning output** | `#FFB800` | None | STDERR, yellow |
| **Info output** | `#00E0FF` | None | Info messages, cyan |
| **Cursor** | `#00E0FF` | `rgba(0,224,255,0.30)` | Block cursor, blinks at 1.2Hz |
| **Selection** | `rgba(0,224,255,0.20)` | None | Cyan-tinted highlight |
| **Scrollbar** | `rgba(0,224,255,0.20)` | None | Matches terminal accent |
| **Line numbers** | `#5A5A80` | None | Ghost text, gutter |
| **Git branch** | `#00E676` | None | Green = clean, `#FF5E8A` = dirty |
| **URL/link** | `#00E0FF` + underline | `rgba(0,224,255,0.15)` | Clickable links |
| **Comment** | `#5A5A80` | None | Muted, gray-violet |
| **Keyword** | `#FFB800` | None | Amber for reserved words |
| **String** | `#00E676` | None | Green for strings |
| **Number** | `#FF7A45` | None | Coral for literals |
| **Function** | `#B04CFF` | None | Violet for function names |

**Terminal Color Schemes**: Users can switch between:
- **Default**: Cyan prompt, violet path (as above)
- **Amber**: `#FFB800` prompt, warm retro feel
- **Matrix**: `#00E676` everything, green phosphor
- **Ocean**: `#00E0FF` + `#00A0C0` cool blues
- **Sunset**: `#FF5E8A` + `#FFB800` warm tones

### 3.8 File Manager

| Element | State | Background | Icon | Text | Border | Glow |
|---------|-------|------------|------|------|--------|------|
| **Window** | — | `rgba(18, 18, 44, 0.85)` | — | — | `#00E0FF` at 0.15 | System cyan tint |
| **Sidebar** | — | `rgba(12, 12, 28, 0.80)` | `#B4B4D2` | `#B4B4D2` | None | None |
| **Sidebar item** | Hover | `rgba(42, 42, 94, 0.50)` | `#F0F0FF` | `#F0F0FF` | None | None |
| **Sidebar item** | Active | `rgba(0, 224, 255, 0.12)` | `#00E0FF` | `#00E0FF` | `rgba(0,224,255,0.20)` left | `rgba(0,224,255,0.15)` |
| **Folder** | — | — | `#FFB800` | `#F0F0FF` | — | `rgba(255,184,0,0.10)` on hover |
| **File** | — | — | Per type | `#B4B4D2` | — | Per type glow |
| **Image file** | — | `#B04CFF` | `#B04CFF` | — | — | `rgba(176,76,255,0.10)` |
| **Document** | — | `#00E0FF` | `#00E0FF` | — | — | `rgba(0,224,255,0.10)` |
| **Code file** | — | `#00E676` | `#00E676` | — | — | `rgba(0,230,118,0.10)` |
| **Media file** | — | `#FF5E8A` | `#FF5E8A` | — | — | `rgba(255,94,138,0.10)` |
| **Archive** | — | `#FF7A45` | `#FF7A45` | — | — | `rgba(255,122,69,0.10)` |
| **Executable** | — | `#00E676` | `#00E676` | — | — | `rgba(0,230,118,0.10)` |
| **Hidden file** | — | — | `#5A5A80` | `#5A5A80` | — | None |
| **Selected item** | — | `rgba(0, 224, 255, 0.15)` | — | `#F0F0FF` | `rgba(0,224,255,0.25)` | `rgba(0,224,255,0.20)` |
| **Hover item** | — | `rgba(255, 255, 255, 0.05)` | — | `#F0F0FF` | None | None |
| **Path bar** | — | `rgba(12, 12, 28, 0.90)` | `#B4B4D2` | `#B4B4D2` | `rgba(255,255,255,0.06)` | None |
| **Path segment** | Hover | `#2A2A5E` | `#F0F0FF` | `#F0F0FF` | None | None |
| **Search bar** | — | `rgba(255,255,255,0.05)` | `#7A7AA0` | `#7A7AA0` | `rgba(0,224,255,0.15)` focused | `rgba(0,224,255,0.10)` |
| **Preview panel** | — | `rgba(12, 12, 28, 0.90)` | — | — | `rgba(255,255,255,0.04)` left | None |
| **Empty state** | — | — | `#2A2A5E` | `#7A7AA0` | — | None |
| **Drag selection** | — | `rgba(0,224,255,0.10)` | — | — | `#00E0FF` dashed | None |

### 3.9 Widgets (Bento Grid)

| Widget | Background | Primary Color | Secondary Color | Accent | Glow |
|--------|------------|---------------|-----------------|--------|------|
| **Clock** | `rgba(18, 18, 44, 0.80)` | `#F0F0FF` | `#B4B4D2` | `#00E0FF` | `rgba(0,224,255,0.15)` — second hand |
| **Weather** | Gradient: `#1A1A3E` → `#0A0A1E` | `#F0F0FF` temp | `#B4B4D2` details | `#FFB800` sun / `#00E0FF` rain / `#B4B4D2` clouds | `rgba(255,184,0,0.20)` for sun |
| **Calendar** | `rgba(18, 18, 44, 0.80)` | `#F0F0FF` | `#B4B4D2` | `#00E0FF` today / `#B04CFF` event | `rgba(0,224,255,0.15)` |
| **Todo** | `rgba(18, 18, 44, 0.80)` | `#F0F0FF` | `#B4B4D2` | `#00E676` complete / `#FF5E8A` urgent | `rgba(0,230,118,0.10)` |
| **Music** | `rgba(30, 20, 50, 0.85)` | `#F0F0FF` | `#B4B4D2` | `#B04CFF` / `#FF5E8A` | `rgba(176,76,255,0.25)` album art glow |
| **Photos** | `rgba(18, 18, 44, 0.80)` | — | — | Full color from image | Image-based dynamic glow |
| **System monitor** | `rgba(18, 18, 44, 0.80)` | `#F0F0FF` | `#B4B4D2` | `#00E0FF` CPU / `#00E676` RAM / `#FFB800` network | Per-metric glow |
| **News** | `rgba(18, 18, 44, 0.80)` | `#F0F0FF` | `#B4B4D2` | `#FF7A45` breaking / `#00E0FF` tech | `rgba(255,122,69,0.15)` for breaking |
| **Stocks** | `rgba(18, 18, 44, 0.80)` | `#F0F0FF` | `#B4B4D2` | `#00E676` up / `#FF5E8A` down | `rgba(0,230,118,0.15)` or `rgba(255,94,138,0.15)` |
| **Battery** | `rgba(18, 18, 44, 0.80)` | `#F0F0FF` | `#B4B4D2` | `#00E676` healthy / `#FFB800` warning / `#FF5E8A` critical | Color-matched glow |
| **Network** | `rgba(18, 18, 44, 0.80)` | `#F0F0FF` | `#B4B4D2` | `#00E0FF` connected / `#FF5E8A` offline | `rgba(0,224,255,0.15)` |
| **AI Status** | `rgba(30, 20, 50, 0.85)` | `#F0F0FF` | `#B4B4D2` | `#B04CFF` | `rgba(176,76,255,0.25)` |

**Widget Merged State**: When two widgets merge, their background becomes a **gradient blend** of their individual colors, and their accent colors become a split gradient. Example: Clock (cyan) + Weather (amber) → Background gradient: `#1A1A3E` → `#2A2A5E`, Accent split: top half `#00E0FF`, bottom half `#FFB800`.

### 3.10 Status Bar (Ambient Strip)

| Element | Hex | Glow | Notes |
|---------|-----|------|-------|
| **Bar background** | `rgba(6, 6, 20, 0.70)` | None | Dissolves when idle, appears on gesture |
| **Text** | `#B4B4D2` | None | System font, 11px |
| **Time** | `#F0F0FF` | None | Slightly brighter than other text |
| **Battery icon** | `#00E676` (good) / `#FFB800` (low) / `#FF5E8A` (critical) | Color-matched at 0.20 | Segments fill with color |
| **Battery %** | Same as icon | None | Dynamic color |
| **Network** | `#00E0FF` (connected) / `#FF5E8A` (offline) | `rgba(0,224,255,0.15)` | WiFi/Ethernet icon |
| **Volume** | `#00E0FF` | `rgba(0,224,255,0.10)` | Icon + slider |
| **Bluetooth** | `#B04CFF` | `rgba(176,76,255,0.15)` | Violet for wireless |
| **Do Not Disturb** | `#FF5E8A` | `rgba(255,94,138,0.15)` | Moon icon, rose tint |
| **Notifications** | `#FFB800` | `rgba(255,184,0,0.15)` | Badge count |
| **Companion status** | Per state | Per state | Small orb dot matching companion |
| **Focus mode** | `#00E0FF` (focus) / `#B04CFF` (creative) / `#FFB800` (personal) | Color-matched | Current mode indicator |
| **Weather mini** | `#FFB800` sun / `#00E0FF` rain | None | Temperature + icon |
| **Separator** | `rgba(255,255,255,0.08)` | None | Vertical dot |
| **Menu icon** | `#B4B4D2` | `rgba(0,224,255,0.15)` on hover | App menu trigger |

---

## 4. Color Philosophy: Why This Works for a Full OS

### 4.1 The "Color as Information" Principle

In most operating systems, color is an afterthought — a single accent color for selection, and everything else is gray. AuraOS inverts this: **color carries meaning at every level**.

- **Window border color** tells you what *type* of app you're looking at (cyan = system, violet = creative, emerald = dev)
- **Rail icon color** tells you which app is active (cyan = your app, violet = AI-suggested, gray = idle)
- **Notification color** tells you urgency before you read a word (green = good, amber = attention, rose = urgent)
- **Companion orb color** tells you the AI's state from across the room (amber = listening, violet = thinking, emerald = done)

**This is not decoration. This is communication.**

### 4.2 Readability & Accessibility

Despite the bold colors, readability is maintained through three mechanisms:

1. **Text stays neutral**: All body text is `#F0F0FF` or `#B4B4D2`. Color never touches text unless it's a link, a status, or an interactive element. This ensures WCAG AA compliance.
2. **Color is contextual, not background**: The background remains deep indigo (#0A0A1E to #1A1A3E). Color appears as **accents, borders, glows, and indicators** — not as large filled surfaces behind text.
3. **Glow provides contrast**: The luminous glow around colored elements creates a halo effect that increases perceived contrast against dark backgrounds. A `#00E0FF` dot with `rgba(0,224,255,0.35)` glow is more visible than a flat `#00E0FF` dot on `#0A0A1E`.
4. **Color blindness safety**: Every color-coded element also has a shape or position variant. The companion orb changes *size* (24px idle → 48px listening), not just color. Notifications have *icons* that convey urgency, not just border color.

**Contrast ratios** (verified):
- Primary text `#F0F0FF` on `#0A0A1E`: **17.3:1** (AAA)
- Secondary text `#B4B4D2` on `#0A0A1E`: **9.8:1** (AAA)
- Muted text `#7A7AA0` on `#0A0A1E`: **4.6:1** (AA)
- Accent `#00E0FF` on `#0A0A1E`: **12.4:1** (AAA)
- Semantic colors all exceed 4.5:1 on dark backgrounds.

### 4.3 Glassmorphism + Color: The Luminous Edge Effect

The glass surfaces in AuraOS are not just "frosted white." They are **tinted glass** — the color of the background bleeds through, and the accent color refracts at the edges.

**How it works:**
- The base glass is `rgba(10, 10, 30, 0.6)` — a dark indigo that lets the background shader show through while providing enough opacity for readability
- The **top edge** of glass panels gets a `rgba(255,255,255,0.08)` reflection — simulating a light source from above
- The **border** of focused glass panels gets a 1px accent color at 15-30% opacity — this is the "colored edge" that makes the glass feel like a physical object with colored glass
- The **blur radius** (40px) is large enough that colored background elements (widgets, wallpapers) create an ambient color wash inside the glass panel

**The result**: When you have a weather widget with amber sun coloring behind a glass panel, the panel subtly glows amber. When you move the widget, the glass tint shifts. This is the **macOS vibrancy effect** dialed up for a colorful AI-native OS.

### 4.4 Mood & Atmosphere

This color direction creates an atmosphere of **luminous intelligence** — the feeling of working inside a thinking, responsive system.

- **Deep void backgrounds** create focus and reduce eye strain for long sessions
- **Cyan accents** feel futuristic, AI-native, and clean — this is the "default" personality
- **Violet accents** trigger wonder, creativity, and magic — "the AI is doing something amazing"
- **Emerald accents** feel productive, constructive, and satisfying — "your work is being built"
- **Amber accents** feel warm, human, and conversational — "the AI is listening to you"
- **Rose accents** feel urgent and human — "something needs your attention, but it's not scary"
- **Coral accents** feel social and connected — "people are here, you're not alone"

The overall effect is **not sterile** (like too many dark-mode UIs) and **not overwhelming** (like garish rainbow themes). It is **purposefully colorful** — every color has a job, and the jobs add up to a feeling of working with an intelligent, expressive companion.

---

## 5. Theme Variants

### 5.1 Light Variant: "Aurora Day"

For bright environments, outdoor use, or users who simply prefer light mode. The light variant is not a simple inversion — it is a **reimagined palette** that preserves the colorful identity while shifting to light backgrounds.

| Element | Dark | Light | Notes |
|---------|------|-------|-------|
| **Deep background** | `#060614` | `#F5F5FA` | Warm white, not sterile gray |
| **Base surface** | `#0A0A1E` | `#FFFFFF` | Pure white cards |
| **Elevated surface** | `#12122C` | `#F0F0F8` | Slightly blue-tinted gray for elevation |
| **Glass surface** | `#1A1A3E` | `rgba(255,255,255,0.70)` | Frosted white glass |
| **Surface highlight** | `#2A2A5E` | `#E0E0F0` | Light blue-gray for hover states |
| **Primary accent** | `#00E0FF` | `#0088AA` | Darker cyan for contrast on white |
| **Amber accent** | `#FFB800` | `#CC8800` | Darker amber |
| **Violet accent** | `#B04CFF` | `#8833CC` | Darker violet |
| **Emerald accent** | `#00E676` | `#00AA55` | Darker emerald |
| **Rose accent** | `#FF5E8A` | `#CC3366` | Darker rose |
| **Coral accent** | `#FF7A45` | `#CC5522` | Darker coral |
| **Primary text** | `#F0F0FF` | `#1A1A2E` | Near-black with blue undertone |
| **Secondary text** | `#B4B4D2` | `#5A5A7A` | Medium gray |
| **Muted text** | `#7A7AA0` | `#9A9AB0` | Light gray |
| **Inverse text** | `#060614` | `#FFFFFF` | White on dark accent elements |
| **Glass border** | `rgba(255,255,255,0.06)` | `rgba(0,0,0,0.06)` | Dark borders on light glass |
| **Glow** | All accent glows | All accent glows at 0.20 | Reduced intensity for light mode |
| **Shadow** | Deep black | `rgba(0,0,20,0.10)` | Soft blue-tinted shadows |

**Light mode window example**: White card (`#FFFFFF`) with a `#0088AA` 1px border when focused, `#1A1A2E` text, `#E0E0F0` hover states, soft blue-tinted shadows.

**Light mode terminal**: `#FFFFFF` background, `#0088AA` prompt, `#1A1A2E` text, `#00AA55` success, `#CC3366` error.

### 5.2 OLED Pure-Black Variant: "Obsidian"

For OLED displays where pure black saves power and looks stunning. This is the "power user" mode — maximum contrast, minimal eye strain, maximum battery life.

| Element | Standard | OLED | Notes |
|---------|----------|------|-------|
| **Deep background** | `#060614` | `#000000` | Pure black |
| **Base surface** | `#0A0A1E` | `#000000` | Everything that can be black, is black |
| **Elevated surface** | `#12122C` | `#0A0A0A` | Near-black for cards |
| **Glass surface** | `#1A1A3E` | `#111111` | Very dark gray for glass |
| **Primary accent** | `#00E0FF` | `#00FFFF` | Brighter, more saturated cyan for visibility |
| **Amber accent** | `#FFB800` | `#FFCC00` | Brighter amber |
| **Violet accent** | `#B04CFF` | `#CC66FF` | Brighter violet |
| **Emerald accent** | `#00E676` | `#00FF88` | Brighter emerald |
| **Rose accent** | `#FF5E8A` | `#FF77AA` | Brighter rose |
| **Primary text** | `#F0F0FF` | `#FFFFFF` | Pure white for maximum contrast |
| **Secondary text** | `#B4B4D2` | `#AAAAAA` | Brighter gray for pure black bg |
| **Muted text** | `#7A7AA0` | `#888888` | Brighter muted |
| **Glow intensity** | 0.35 max | 0.50 max | More glow needed on pure black |
| **Ambient shader** | `#0A0A1E` base | `#000000` base | Only bright ribbons remain, no dark midtones |

**OLED mode visual**: The screen looks like colored light floating in a void. The pure black background makes every accent color pop with maximum vibrancy. The glass panels are nearly invisible at rest, only revealing themselves through subtle edge refraction and the glow of their contents.

### 5.3 Time-of-Day Shifts (Dynamic Palette)

The OS automatically shifts its color temperature based on time of day, like a more sophisticated Night Shift / f.lux that affects the entire design system.

| Time | Name | Background Shift | Accent Shift | Atmosphere |
|------|------|------------------|--------------|------------|
| **06:00 - 09:00** | Dawn | `#0A0A1E` → `#1A0A1E` (warm indigo) | Cyan `#00E0FF` → `#00F0FF` (brighter) | Gentle awakening, cool but bright |
| **09:00 - 12:00** | Morning | `#0A0A1E` → `#0A0A28` (neutral indigo) | Standard palette | Energetic, focused |
| **12:00 - 15:00** | Midday | `#0A0A1E` → `#0A0A1E` (neutral) | Standard palette | Peak productivity, neutral |
| **15:00 - 18:00** | Afternoon | `#0A0A1E` → `#0A0A28` (cooler) | Cyan `#00E0FF` → `#00D0FF` (slightly cooler) | Sustained focus |
| **18:00 - 21:00** | Dusk | `#0A0A1E` → `#1A0A1E` (warm indigo) | Violet `#B04CFF` becomes dominant accent | Creative, warm, winding down |
| **21:00 - 00:00** | Evening | `#0A0A1E` → `#140A1E` (deep warm) | Rose `#FF5E8A` and amber `#FFB800` mix | Relaxing, social, warm |
| **00:00 - 06:00** | Night | `#0A0A1E` → `#060614` (deepest) | All accents dim to 80% saturation | Minimal, restful, dark |

**The shift is gradual**: Over 60 seconds, all colors interpolate. The background shader smoothly transitions its ribbon colors. The UI elements subtly tint. The companion orb's default color shifts from cyan to violet to rose. It's like a sunset, but for your entire OS.

**User override**: Users can lock a time-of-day palette, disable shifts entirely, or set their own schedule.

---

## 6. Advanced Color Behaviors

### 6.1 Wallpaper-Driven Color Extraction (The "Monet" Effect)

Like Android's Material You and Windows 11 Mica, AuraOS can extract colors from the user's wallpaper and subtly tint the entire UI.

**How it works:**
1. User sets a wallpaper
2. The system extracts 5 dominant colors using a quantized color palette algorithm
3. The system maps these to the accent palette:
   - Dominant color → Primary accent variant (if within "safe" hue range, otherwise shifts to nearest safe hue)
   - Secondary color → Secondary accent variant
   - Tertiary color → Tertiary tint for widgets
4. The background shader uses the dominant color as the base ribbon color
5. The glass rail and window chrome subtly tint with the wallpaper's warmth/coolness

**Safety guardrails:**
- Extracted colors are clamped to a minimum saturation (40%) and brightness range (avoids muddy colors)
- Colors are shifted to the nearest "safe" hue if they fall too close to red-green confusion zones (for colorblind accessibility)
- The user can always override with a custom accent color

**Example**: A sunset beach wallpaper might extract:
- Dominant: `#FF7A45` (coral/orange) → Primary accent becomes coral-tinged cyan
- Secondary: `#FFB800` (amber) → Secondary accent becomes amber-tinged
- The whole OS gets a warm, sunset vibe while keeping the dark backgrounds

### 6.2 App-Driven Color Injection

Apps can request a color tint for their window chrome, allowing them to brand their presence in the OS.

**Rules:**
- App requests a hue (0-360) and saturation (0-100)
- The OS maps this to the nearest safe accent color family
- The window border and rail icon glow with this color when the app is active
- The companion orb subtly shifts toward this color when interacting with the app (e.g., violet when using a creative app)

**Example**: A music app requests hue 280 (purple). The OS gives it a violet window border (`#B04CFF`), the rail icon glows violet when active, and the companion orb shifts to violet when the user asks the AI about music.

### 6.3 Color for AI Confidence & Emotion

The AI companion can communicate its "emotional state" and confidence through color subtleties:

| AI State | Color | Intensity | Meaning |
|----------|-------|-----------|---------|
| **Confident** | Pure accent color | 100% saturation | The AI is sure about this |
| **Uncertain** | Desaturated accent | 60% saturation | The AI is guessing, verify this |
| **Learning** | Pulsing between old and new | — | The AI is updating its understanding |
| **Apologetic** | Softer, warmer version | — | The AI made a mistake |
| **Excited** | Brighter, faster pulse | 120% brightness | The AI found something great |
| **Focused** | Steady, no pulse | — | The AI is concentrating deeply |

This is subtle — a slight shift in the companion orb's glow or a desaturation of the border color. But it adds a layer of **emotional intelligence** to the interface.

### 6.4 Color for Workspace Identity

Users can assign colors to virtual workspaces/desktops, creating a "color-coded memory palace" for their work.

| Workspace | Color | Border | Rail indicator | Background shader tint |
|-----------|-------|--------|--------------|------------------------|
| **Personal** | `#FF7A45` (coral) | Coral window border | Coral dot | Warm orange ribbons |
| **Work** | `#00E0FF` (cyan) | Cyan window border | Cyan dot | Cool blue ribbons |
| **Creative** | `#B04CFF` (violet) | Violet window border | Violet dot | Purple ribbons |
| **Dev** | `#00E676` (emerald) | Emerald window border | Emerald dot | Green-teal ribbons |
| **Focus** | `#FFB800` (amber) | Amber window border | Amber dot | Warm gold ribbons |

Switching workspaces is a **color transition** — the shader shifts, window borders change, the rail indicator moves. This creates strong spatial memory for where things are.

---

## 7. Implementation Notes for Developers

### 7.1 Color Token System

All colors should be implemented as **design tokens** that can be dynamically interpolated:

```rust
// Example token structure (Rust/wgpu compatible)
pub struct ColorTokens {
    pub background: BackgroundTokens,
    pub accent: AccentTokens,
    pub semantic: SemanticTokens,
    pub text: TextTokens,
    pub glow: GlowTokens,
}

pub struct AccentTokens {
    pub primary: Color,      // #00E0FF default
    pub secondary: [Color; 5], // [Amber, Violet, Emerald, Rose, Coral]
    pub current: Color,    // Dynamic, based on context
}

// Interpolation function for smooth transitions
fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    // HSL interpolation for perceptually smooth transitions
    // Not RGB lerp (which goes through gray)
}
```

### 7.2 Glow Rendering in wgpu

Glows are not CSS box-shadows. They are **post-process bloom effects** or **pre-rendered glow textures**:

```wgsl
// Simplified glow shader approach
// 1. Render element with base color
// 2. Render a larger, blurred version of the element with accent color at 0.3 opacity
// 3. Additive blend the glow layer
// 4. Use a separate "glow intensity" uniform that animates for pulse effects
```

**Performance**: All glows in a frame should be batched into a single additive blend pass. Glow intensity should be driven by a uniform buffer, not per-fragment calculations.

### 7.3 Dynamic Theme Updates

When the theme shifts (time of day, wallpaper change, user preference), all colors update through a **single uniform buffer** that the GPU reads every frame:

```rust
struct ThemeUniform {
    primary_accent: [f32; 4],     // RGBA
    secondary_accents: [[f32; 4]; 5],
    background_base: [f32; 4],
    time_of_day_shift: f32,        // 0.0 = dawn, 1.0 = night
    wallpaper_tint: [f32; 4],      // Extracted wallpaper color
    transition_progress: f32,      // 0.0 = old theme, 1.0 = new theme
}
```

The `transition_progress` field drives a 60-second interpolation. The shader smoothly blends between old and new colors using HSL interpolation.

### 7.4 Accessibility Mode Override

When high-contrast mode is enabled:
- All glow effects are disabled (reduces visual noise for low vision users)
- All accent colors shift to maximum saturation and 100% brightness
- Backgrounds become pure black (`#000000`) and pure white (`#FFFFFF`) with no glass translucency
- All color-coded elements get **pattern overlays** (stripes, dots, checkers) for colorblind safety
- The companion orb uses **shape changes** (circle, square, star, triangle) for every state, not just color changes

---

## 8. Summary: The "Chromatic Intelligence" Identity

This color direction transforms AuraOS from a "dark mode with cyan accents" into a **fully chromatic, emotionally intelligent operating system**.

### What Changed (from Design System 2.0 baseline):

| Aspect | Before | After (This Direction) |
|--------|--------|-------------------------|
| **Accent philosophy** | Cyan is default, others are rare states | Six saturated accents are co-equal, used for different component families |
| **Window identity** | All windows look the same | Windows have **color-coded borders** by app type |
| **Background** | Static deep indigo | Dynamic, time-of-day shifting, wallpaper-reactive |
| **Rail** | Neutral gray icons | Color-coded active states, AI suggestions glow violet |
| **Notifications** | Gray cards with subtle borders | Color-coded by urgency (cyan, amber, rose) |
| **Widgets** | Generic glass cards | Each widget type has its own accent color identity |
| **Terminal** | Basic dark with green text | Full color-coded syntax highlighting, custom schemes |
| **Companion** | Color changes with state | Color + size + shape + glow all change, visible from across the room |
| **File manager** | Gray icons | Color-coded file types with per-type glow |
| **Overall feel** | Subtle, restrained, minimal | Bold, colorful, alive, expressive |

### The Core Promise

> **"Your OS is not a gray tool. It is a luminous, colorful companion that communicates with you through light and color. Every hue has meaning. Every glow has purpose. The interface is not decoration — it is information, emotion, and atmosphere, all at once."**

This is **Chromatic Intelligence**. This is AuraOS.

---

*End of Color Direction Document: "Chromatic Intelligence"*

**Next Steps:**
1. Prototype the six accent colors in the wgpu renderer
2. Implement wallpaper color extraction for dynamic theming
3. Build the time-of-day interpolation system
4. Test all color combinations for WCAG AA compliance
5. Create user preference panel for accent color selection
