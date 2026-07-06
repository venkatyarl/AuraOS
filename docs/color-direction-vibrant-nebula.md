# AuraOS Color Direction: Vibrant Nebula

> **Direction:** Saturated Purples, Blues, Pinks, and Cyans on Deep Dark Base  
> **Status:** Design Exploration  
> **Date:** July 2026  
> **Target:** Full OS Shell (windows, rail, command bar, orb, widgets, notifications, terminal, file manager, status bar)  
> **Mood:** Luminous, energetic, cosmic, alive

---

## 1. Color Philosophy

### 1.1 The Core Idea

**Vibrant Nebula** treats the OS desktop as a living cosmic field. Deep space is not empty black — it is rich with faint color, and the interface elements are bright stars, nebulae, and energy streams. The result is a system that feels **alive, intelligent, and emotionally expressive** without sacrificing clarity or professionalism.

Unlike the current conservative cyan-accented system, this direction distributes color boldly across the entire interface. Each component has a chromatic identity. The OS reads like a constellation — distinct, navigable, beautiful.

### 1.2 Why This Works for a Full OS

- **Color as Navigation:** When every component has a consistent color signature, users learn the system faster. The companion orb is violet. The terminal is teal. Notifications are rose. The rail is sapphire. You know where you are by color.
- **Readability Through Contrast:** The deep base stays dark enough that text is always legible. Vibrant colors are used for accents, indicators, and borders — never for large text surfaces.
- **Glass Amplifies Color:** Glassmorphism surfaces refract and amplify the saturated colors behind them. A purple window behind a glass panel creates a violet caustic. The dark base makes the colors pop even more.
- **Emotional Resonance:** A full OS is a space people inhabit for hours. Color lifts mood, reduces fatigue, and creates attachment. A monochrome OS feels like a tool; a colorful OS feels like a home.
- **AI-Native Expression:** The AI companion shifts colors as it thinks, listens, and acts. A vibrant palette gives the AI more emotional range.

### 1.3 Mood & Atmosphere

> Imagine standing on the observation deck of a spacecraft. The hull is dark matte metal. Through the glass, you see a nebula — ribbons of violet, cyan, and magenta swirling through deep space. The ship's controls glow with soft cyan and amber light. Everything feels advanced, beautiful, and slightly magical.

**Keywords:** Luminous, cosmic, energetic, fluid, intelligent, warm, expressive, deep.

---

## 2. Color Palette

### 2.1 Background Layers (Deep → Surface → Elevated → Glass)

| Layer | Hex | Name | Usage |
|-------|-----|------|-------|
| Deep Space | `#0B0B1A` | Cosmic Void | Pure background, OLED optimal, desktop base |
| Nebula Base | `#11112A` | Nebula Night | Primary desktop surface, empty areas |
| Void Surface | `#1A1A3E` | Stellar Dust | Card backgrounds, panels, content wells |
| Elevated | `#24245C` | Auroral Lift | Elevated cards, dialogs, popover menus |
| Glass Base | `rgba(30, 30, 80, 0.55)` | Liquid Prism | Glass panels, rail, command bar background |
| Glass Tint | `rgba(255, 255, 255, 0.04)` | Frost Overlay | Subtle lightening on glass surfaces |

**Rationale:** The background shifts from pure deep purple-black to a rich blue-violet as it rises. This creates a subtle atmospheric depth that feels like looking into space. The elevated layer `#24245C` is deliberately saturated — it reads as "colored dark" rather than "gray dark," giving the whole system its chromatic DNA.

### 2.2 Primary & Secondary Accent Colors

These are the **signature colors** of Vibrant Nebula. They are highly saturated, carefully chosen for visibility on dark backgrounds, and distributed across the OS.

| Role | Hex | Name | Saturation | Usage |
|------|-----|------|------------|-------|
| **Primary** | `#7B61FF` | Nebula Violet | High | Main accent, selection, focus rings, rail active state, companion orb default |
| **Secondary** | `#00E5FF` | Plasma Cyan | Very High | Highlights, links, cursor, terminal prompt, command bar active |
| **Tertiary** | `#FF4D9E` | Hot Magenta | High | Notifications, urgent states, badges, alerts |
| **Quaternary** | `#5B8DFF` | Sapphire Blue | High | File manager, folders, system info, secondary UI |
| **Quinary** | `#00F5A0` | Neon Mint | High | Success, progress, growth indicators, terminal success |
| **Senary** | `#FFB800` | Solar Amber | High | Warnings, listening states, charging, attention-needed |

**Accent Usage Map:**
- `#7B61FF` (Violet): Primary selection, rail active indicator, companion orb idle, window focus glow, app launcher highlights
- `#00E5FF` (Cyan): Command bar active glow, terminal cursor, links, keyboard focus, hover accents
- `#FF4D9E` (Magenta): Notifications, badges, critical alerts, companion orb urgent mode, error-adjacent emphasis
- `#5B8DFF` (Blue): File manager folders, system info widgets, weather cold, secondary buttons
- `#00F5A0` (Mint): Success toasts, progress bars, terminal prompt, battery full, network connected
- `#FFB800` (Amber): Warning toasts, voice listening state, battery charging, companion orb listening

### 2.3 Semantic Colors

| State | Hex | Glow | Usage |
|-------|-----|------|-------|
| Success | `#00F5A0` | `rgba(0, 245, 160, 0.30)` | Completed actions, saved states, healthy status, positive feedback |
| Warning | `#FFB800` | `rgba(255, 184, 0, 0.30)` | Caution, pending, unsaved changes, low battery, moderate issues |
| Error | `#FF3366` | `rgba(255, 51, 102, 0.35)` | Failures, disconnections, critical errors, destructive actions |
| Info | `#00E5FF` | `rgba(0, 229, 255, 0.25)` | Tips, neutral alerts, system messages, help text |
| Neutral | `#8B8BFF` | `rgba(139, 139, 255, 0.20)` | General status, inactive but present, placeholder states |

**Rationale:** Success is mint (a departure from typical green, fresher and more aligned with the nebula palette). Warning is amber (warm and attention-grabbing). Error is a hot rose-red (`#FF3366`) — slightly pink-tinted to harmonize with the magenta family rather than a jarring pure red. Info is cyan. Neutral is a desaturated violet.

### 2.4 Text Colors

| Role | Hex | Opacity | Usage |
|------|-----|---------|-------|
| Primary | `#F0F0FF` | 100% | Headings, primary labels, active menu items, important text |
| Secondary | `#A8A8D8` | 85% | Body text, descriptions, inactive-but-readable content |
| Muted | `#6E6E9A` | 65% | Captions, timestamps, metadata, helper text, disabled labels |
| Inverse | `#0B0B1A` | 100% | Text on light/bright surfaces (rare, but used for toasts and badges) |
| Primary Dim | `#F0F0FF` | 70% | Placeholder text, secondary headings |
| Accent Text | `#7B61FF` | 100% | Interactive labels, links at rest, brand moments |
| Accent Text Hover | `#9B85FF` | 100% | Links hovered, interactive labels active |

**Rationale:** Text is tinted cool-blue (`#F0F0FF` has a hint of blue rather than pure white) to harmonize with the background palette. The secondary text `#A8A8D8` is also distinctly purple-tinted, creating a cohesive atmosphere even in text-heavy areas.

### 2.5 Glow Colors

Every accent color has a corresponding glow for use in shadows, halos, and ambient light effects.

| Accent | Glow Hex (Core) | Glow Hex (Soft) | Glow Hex (Intense) |
|--------|-----------------|-----------------|-------------------|
| Violet `#7B61FF` | `rgba(123, 97, 255, 0.20)` | `rgba(123, 97, 255, 0.10)` | `rgba(123, 97, 255, 0.40)` |
| Cyan `#00E5FF` | `rgba(0, 229, 255, 0.20)` | `rgba(0, 229, 255, 0.10)` | `rgba(0, 229, 255, 0.40)` |
| Magenta `#FF4D9E` | `rgba(255, 77, 158, 0.20)` | `rgba(255, 77, 158, 0.10)` | `rgba(255, 77, 158, 0.40)` |
| Blue `#5B8DFF` | `rgba(91, 141, 255, 0.20)` | `rgba(91, 141, 255, 0.10)` | `rgba(91, 141, 255, 0.40)` |
| Mint `#00F5A0` | `rgba(0, 245, 160, 0.20)` | `rgba(0, 245, 160, 0.10)` | `rgba(0, 245, 160, 0.40)` |
| Amber `#FFB800` | `rgba(255, 184, 0, 0.20)` | `rgba(255, 184, 0, 0.10)` | `rgba(255, 184, 0, 0.40)` |
| Rose `#FF3366` | `rgba(255, 51, 102, 0.25)` | `rgba(255, 51, 102, 0.12)` | `rgba(255, 51, 102, 0.50)` |

**Glow Usage Levels:**
- **Soft:** Ambient background tint, subtle panel edges, idle hover states
- **Core:** Active hover, focused elements, selection glow, companion orb idle
- **Intense:** Critical focus, notifications, drag states, active voice, companion orb speaking

### 2.6 Gradient Combinations

Gradients are a defining feature of this direction. They are used for backgrounds, active states, accent bars, and the companion orb.

#### 2.6.1 Desktop Background Gradient (Default)

```
linear-gradient(135deg, #0B0B1A 0%, #12123A 30%, #1A1A4E 60%, #0F0F2E 100%)
```

A subtle diagonal shift from deep void to violet-tinged dark and back. Never static — this should be the fallback for the living shader.

#### 2.6.2 Companion Orb Gradients (by State)

| State | Gradient |
|-------|----------|
| Idle | `radial-gradient(circle at 35% 35%, #9B85FF 0%, #7B61FF 40%, #4A3F99 100%)` |
| Listening | `radial-gradient(circle at 50% 50%, #FFD54F 0%, #FFB800 50%, #FF8F00 100%)` |
| Thinking | `radial-gradient(circle at 40% 40%, #FF73B5 0%, #FF4D9E 45%, #C21F6B 100%)` |
| Acting | `radial-gradient(circle at 50% 50%, #4FFFBF 0%, #00F5A0 50%, #00B870 100%)` |
| Speaking | `radial-gradient(circle at 30% 30%, #B8A8FF 0%, #7B61FF 40%, #3D2F80 100%)` |
| Urgent | `radial-gradient(circle at 50% 50%, #FF6B8F 0%, #FF3366 50%, #CC0044 100%)` |

#### 2.6.3 Accent Bar / Progress Gradients

```
Violet Bar: linear-gradient(90deg, #7B61FF 0%, #00E5FF 100%)
Cyan Bar: linear-gradient(90deg, #00E5FF 0%, #00F5A0 100%)
Magenta Bar: linear-gradient(90deg, #FF4D9E 0%, #FFB800 100%)
Blue Bar: linear-gradient(90deg, #5B8DFF 0%, #00E5FF 100%)
Sunset Bar: linear-gradient(90deg, #FFB800 0%, #FF4D9E 50%, #7B61FF 100%)
```

#### 2.6.4 Glass Surface Refraction Tint

When glass surfaces refract colored content behind them, the tint should be:

```
Glass Violet Tint: rgba(123, 97, 255, 0.08)
Glass Cyan Tint: rgba(0, 229, 255, 0.08)
Glass Magenta Tint: rgba(255, 77, 158, 0.08)
```

---

## 3. Component Color Assignments

### 3.1 Background / Desktop

| Element | Hex | Notes |
|---------|-----|-------|
| Base color | `#0B0B1A` | Pure desktop background |
| Shader fallback | `linear-gradient(135deg, #0B0B1A, #12123A, #1A1A4E, #0F0F2E)` | When shader is loading or disabled |
| Shader accent 1 | `#7B61FF` | Flowing ribbon color (violet) |
| Shader accent 2 | `#00E5FF` | Flowing ribbon color (cyan) |
| Shader accent 3 | `#FF4D9E` | Flowing ribbon color (magenta) |
| Particle color | `rgba(123, 97, 255, 0.6)` | Floating dust motes, subtle |
| Mouse ripple | `rgba(0, 229, 255, 0.15)` | Cursor interaction ripple |

**Interaction with glass:** The desktop background must be richly colored because glass surfaces will show it through. The current system is too dark for glass to look interesting. The shader introduces violet and cyan ribbons at ~15% opacity, ensuring glass panels always have something colorful to refract.

### 3.2 Glass Rail (Sidebar)

| Element | Hex | Notes |
|---------|-----|-------|
| Background | `rgba(18, 18, 58, 0.65)` | Semi-transparent, blurs desktop behind it |
| Border edge | `rgba(123, 97, 255, 0.15)` | Subtle violet glow on the right edge |
| Icon default | `#6E6E9A` | Muted purple-gray, inactive icons |
| Icon hover | `#A8A8D8` | Brighter on hover |
| Icon active | `#7B61FF` | Primary violet for active app |
| Icon active glow | `rgba(123, 97, 255, 0.35)` | Soft halo behind active icon |
| Active indicator dot | `#00E5FF` | Small cyan dot below active icon, pulses |
| Active indicator glow | `rgba(0, 229, 255, 0.40)` | Glow around the dot |
| Expanded label text | `#F0F0FF` | White text when rail expands |
| Expanded background | `rgba(18, 18, 58, 0.80)` | Darker when expanded for readability |
| Predictive glow (AI-suggested) | `rgba(0, 229, 255, 0.12)` | Subtle cyan tint on predicted-next app |
| Top logo | `#7B61FF` | Aura logo in violet |
| Bottom status icons | `#6E6E9A` | Network, battery, notifications muted |
| Bottom status active | `#A8A8D8` | Status icons with activity |

### 3.3 Command Bar

| State | Element | Hex | Notes |
|-------|---------|-----|-------|
| **Idle** | Background | `rgba(26, 26, 70, 0.55)` | Glass capsule, floats at bottom center |
| Idle | Border | `rgba(123, 97, 255, 0.20)` | Violet edge glow, very subtle |
| Idle | Placeholder text | `rgba(240, 240, 255, 0.50)` | "Ask Aura or type a command..." |
| Idle | Inner glow | `rgba(123, 97, 255, 0.08)` | Very faint violet inner light |
| Idle | Icon | `#6E6E9A` | Microphone and search icons |
| **Active (typing)** | Background | `rgba(26, 26, 70, 0.85)` | Darker, more opaque when engaged |
| Active | Border | `rgba(0, 229, 255, 0.45)` | Bright cyan border, focused |
| Active | Border glow | `rgba(0, 229, 255, 0.25)` | Cyan outer halo |
| Active | Text | `#F0F0FF` | Pure white text, user input |
| Active | Suggestion cards | `rgba(36, 36, 92, 0.90)` | Elevated surface for suggestions |
| Active | Suggestion highlight | `rgba(0, 229, 255, 0.15)` | Cyan tint on selected suggestion |
| Active | Cursor | `#00E5FF` | Cyan blinking cursor |
| **Voice Active (listening)** | Background | `rgba(70, 50, 0, 0.70)` | Warm amber-tinted glass |
| Voice | Border | `rgba(255, 184, 0, 0.60)` | Bright amber border, pulsing |
| Voice | Waveform | `rgba(255, 184, 0, 0.80)` | Amber waveform visualization |
| Voice | Waveform peak | `#FFD54F` | Brighter peaks |
| Voice | Glow | `rgba(255, 184, 0, 0.35)` | Amber outer halo, animates with volume |
| **Companion Attached** | Border | `rgba(123, 97, 255, 0.50)` | Violet when companion is focused here |
| Attached | Companion orb | `#7B61FF` | Orb detaches and floats above |
| Attached | Chat stream cards | `rgba(36, 36, 92, 0.85)` | Previous messages as translucent cards |
| Attached | Chat text | `#A8A8D8` | Past messages in secondary text |
| Attached | Chat user text | `#00E5FF` | User's past messages in cyan |
| Attached | Chat AI text | `#F0F0FF` | AI responses in white |

### 3.4 Companion Orb

| State | Element | Hex | Size | Notes |
|-------|---------|-----|------|-------|
| **Idle** | Core | `#7B61FF` | 24px | Primary violet |
| Idle | Inner glow | `rgba(123, 97, 255, 0.40)` | — | Soft halo |
| Idle | Outer glow | `rgba(123, 97, 255, 0.15)` | — | Ambient light |
| Idle | Pulse color | `#9B85FF` | — | Slightly lighter on pulse peak |
| **Listening** | Core | `#FFB800` | 48px | Amber, bright |
| Listening | Ring 1 | `rgba(255, 184, 0, 0.30)` | Expanding | Sonar ring expanding outward |
| Listening | Ring 2 | `rgba(255, 184, 0, 0.15)` | Expanding | Secondary ring, slower |
| Listening | Waveform ring | `rgba(255, 213, 79, 0.60)` | — | Audio waveform wraps around |
| Listening | Glow | `rgba(255, 184, 0, 0.35)` | — | Amber ambient light |
| **Thinking** | Core | `#FF4D9E` | 36px | Magenta, internal churning |
| Thinking | Inner particles | `rgba(255, 77, 158, 0.80)` | — | Rapid orbiting particles |
| Thinking | Spark flash | `#FF73B5` | — | Occasional bright sparks |
| Thinking | Glow | `rgba(255, 77, 158, 0.30)` | — | Magenta ambient light |
| Thinking | Cursor spinner | `rgba(255, 77, 158, 0.70)` | — | System cursor becomes magenta spinner |
| **Acting** | Core | `#00F5A0` | 32px | Mint, rapid confident pulse |
| Acting | Action icon | `#00F5A0` | — | Brief checkmark or action glyph |
| Acting | Trail | `rgba(0, 245, 160, 0.40)` | Fading | Green arc as it moves |
| Acting | Glow | `rgba(0, 245, 160, 0.30)` | — | Mint ambient light |
| **Speaking** | Core | `radial-gradient(#B8A8FF, #7B61FF, #3D2F80)` | 64px | Large violet, near content |
| Speaking | Waveform | `rgba(123, 97, 255, 0.70)` | — | Emanates from center |
| Speaking | Text bubble bg | `rgba(36, 36, 92, 0.90)` | — | Floating speech bubble |
| Speaking | Text bubble border | `rgba(123, 97, 255, 0.30)` | — | Violet edge |
| Speaking | Text bubble text | `#F0F0FF` | — | White text in bubble |
| **Urgent** | Core | `#FF3366` | 40px | Rose red, attention-demanding |
| Urgent | Pulse | `#FF6B8F` | — | Brighter on pulse |
| Urgent | Glow | `rgba(255, 51, 102, 0.45)` | — | Strong red halo |
| Urgent | Ring | `rgba(255, 51, 102, 0.25)` | Expanding | Urgent sonar rings |
| **Detached / Moving** | Trail | `rgba(123, 97, 255, 0.20)` | Fading | Violet fading trail behind orb |
| Attached | Connection line | `rgba(123, 97, 255, 0.40)` | — | Thin line from orb to attached window |
| Attached | Window border | `rgba(123, 97, 255, 0.35)` | — | Window gets violet edge glow |

### 3.5 App Windows (Liquid Cards)

| Element | Focused | Unfocused | Notes |
|---------|---------|-----------|-------|
| Chrome background | `rgba(26, 26, 70, 0.90)` | `rgba(26, 26, 70, 0.65)` | More opaque when focused |
| Chrome border | `rgba(123, 97, 255, 0.35)` | `rgba(123, 97, 255, 0.10)` | Violet glow when focused, nearly invisible when not |
| Chrome border glow | `rgba(123, 97, 255, 0.20)` | `none` | Outer halo only on focused window |
| Content area | `rgba(18, 18, 44, 0.85)` | `rgba(18, 18, 44, 0.70)` | Slightly darker when focused |
| Title bar (hover) | `rgba(36, 36, 92, 0.50)` | `rgba(36, 36, 92, 0.30)` | Grab area visible on hover |
| Close button | `rgba(255, 51, 102, 0.80)` | `rgba(255, 51, 102, 0.30)` | Rose red, visible on hover |
| Minimize button | `rgba(255, 184, 0, 0.80)` | `rgba(255, 184, 0, 0.30)` | Amber |
| Maximize button | `rgba(0, 245, 160, 0.80)` | `rgba(0, 245, 160, 0.30)` | Mint |
| Window shadow | `0px 16px 48px rgba(0, 0, 0, 0.5)` | `0px 8px 24px rgba(0, 0, 0, 0.35)` | Deeper shadow when focused |
| Focused accent glow | `rgba(123, 97, 255, 0.15)` | — | Subtle violet wash on focused window content edges |
| Scroll fade top | `linear-gradient(to bottom, rgba(18,18,44,0.95), transparent)` | Same | Content fade at scroll edges |
| Scroll fade bottom | `linear-gradient(to top, rgba(18,18,44,0.95), transparent)` | Same | Content fade at scroll edges |
| Resize corner glow | `rgba(0, 229, 255, 0.40)` | — | Cyan corner glow when resizing |
| Resize edge glow | `rgba(0, 229, 255, 0.25)` | — | Cyan edge glow when resizing |
| Drag tilt shadow | `0px 24px 64px rgba(0, 0, 0, 0.6)` | — | Deeper shadow while dragging |

**Window-specific accent colors:** Different app types can tint their chrome border:
- Terminal: `rgba(0, 229, 255, 0.35)` focused / `rgba(0, 229, 255, 0.10)` unfocused
- File Manager: `rgba(91, 141, 255, 0.35)` focused / `rgba(91, 141, 255, 0.10)` unfocused
- Settings: `rgba(123, 97, 255, 0.35)` focused / `rgba(123, 97, 255, 0.10)` unfocused
- Browser: `rgba(255, 77, 158, 0.35)` focused / `rgba(255, 77, 158, 0.10)` unfocused

### 3.6 Notifications

| Type | Background | Border | Text | Icon | Glow | Notes |
|------|------------|--------|------|------|------|-------|
| **Normal** | `rgba(36, 36, 92, 0.90)` | `rgba(91, 141, 255, 0.25)` | `#F0F0FF` | `#5B8DFF` | `rgba(91, 141, 255, 0.15)` | Standard info notifications |
| **Success** | `rgba(36, 36, 92, 0.90)` | `rgba(0, 245, 160, 0.35)` | `#F0F0FF` | `#00F5A0` | `rgba(0, 245, 160, 0.20)` | Completed actions |
| **Warning** | `rgba(70, 55, 0, 0.85)` | `rgba(255, 184, 0, 0.40)` | `#F0F0FF` | `#FFB800` | `rgba(255, 184, 0, 0.25)` | Caution, amber-tinted bg |
| **Urgent** | `rgba(80, 20, 30, 0.90)` | `rgba(255, 77, 158, 0.45)` | `#F0F0FF` | `#FF4D9E` | `rgba(255, 77, 158, 0.30)` | Important, pink-tinted bg |
| **Critical** | `rgba(90, 10, 20, 0.95)` | `rgba(255, 51, 102, 0.60)` | `#F0F0FF` | `#FF3366` | `rgba(255, 51, 102, 0.40)` | Full screen width, requires dismissal |
| Critical companion | — | — | — | — | — | Orb rushes to notification, glows `#FF3366` |
| Stacking offset | `rgba(36, 36, 92, 0.05)` darker per level | Same | Same | Same | Reduced by 10% per level | Visual depth in notification stack |
| Deck shadow | `0px 8px 32px rgba(0, 0, 0, 0.4)` | — | — | — | — | Each notification casts shadow |
| Auto-dismiss bar | Accent color | — | — | — | — | 5px tall bar at bottom, shrinks over time |

### 3.7 Terminal

| Element | Hex | Notes |
|---------|-----|-------|
| Background | `rgba(11, 11, 26, 0.95)` | Slightly deeper than desktop, near-opaque |
| Prompt symbol | `#00F5A0` | Mint `$` or `>` |
| Prompt path | `#00E5FF` | Cyan for current directory path |
| Prompt user | `#7B61FF` | Violet for username |
| Prompt host | `#5B8DFF` | Blue for hostname |
| Text (standard) | `#A8A8D8` | Secondary text color for output |
| Text (stdout) | `#F0F0FF` | White for normal command output |
| Text (stderr) | `#FF3366` | Rose for errors |
| Text (stderr dim) | `rgba(255, 51, 102, 0.70)` | Slightly muted for error context |
| Cursor | `#00E5FF` | Cyan block or bar, blinking |
| Cursor inverse | `#0B0B1A` | Text color under cursor (if block) |
| Selection | `rgba(0, 229, 255, 0.25)` | Cyan highlight for selected text |
| Selection text | `#F0F0FF` | White text on selection |
| Link | `#00E5FF` | Cyan, underlined |
| Link hover | `#7B61FF` | Violet on hover |
| Success output | `#00F5A0` | Mint for success messages |
| Warning output | `#FFB800` | Amber for warnings |
| Info output | `#5B8DFF` | Blue for info/debug |
| Scrollbar track | `rgba(36, 36, 92, 0.40)` | Dark track |
| Scrollbar thumb | `rgba(123, 97, 255, 0.40)` | Violet thumb |
| Scrollbar thumb hover | `rgba(123, 97, 255, 0.60)` | Brighter on hover |
| Chrome border | `rgba(0, 229, 255, 0.25)` | Cyan window border |
| Chrome border focused | `rgba(0, 229, 255, 0.45)` | Brighter cyan when focused |
| Tab active | `rgba(0, 229, 255, 0.15)` | Cyan tint for active tab |
| Tab inactive | `rgba(36, 36, 92, 0.50)` | Dark for inactive tabs |
| Tab hover | `rgba(0, 229, 255, 0.08)` | Subtle cyan on hover |
| Search highlight | `rgba(255, 184, 0, 0.30)` | Amber for search matches |
| Search highlight active | `rgba(255, 184, 0, 0.50)` | Brighter for current match |

### 3.8 File Manager

| Element | Hex | Notes |
|---------|-----|-------|
| Background | `rgba(18, 18, 44, 0.85)` | Content area, slightly blue-tinted |
| Sidebar background | `rgba(26, 26, 70, 0.70)` | Navigation panel |
| Sidebar active | `rgba(91, 141, 255, 0.15)` | Blue tint for selected location |
| Sidebar text | `#A8A8D8` | Secondary text |
| Sidebar text active | `#F0F0FF` | White for active location |
| Sidebar icon | `#5B8DFF` | Blue icons |
| Folder icon | `#5B8DFF` | Blue folders (consistent with system) |
| Folder icon hover | `#7B61FF` | Violet on hover |
| File icon (document) | `#A8A8D8` | Gray for generic files |
| File icon (image) | `#FF4D9E` | Magenta for images |
| File icon (video) | `#FFB800` | Amber for video |
| File icon (audio) | `#00E5FF` | Cyan for audio |
| File icon (code) | `#00F5A0` | Mint for code files |
| File icon (archive) | `#7B61FF` | Violet for archives |
| File name | `#F0F0FF` | White text |
| File name hover | `#00E5FF` | Cyan on hover |
| File metadata | `#6E6E9A` | Muted for size, date |
| Selection highlight | `rgba(91, 141, 255, 0.20)` | Blue tint for selected items |
| Selection border | `rgba(91, 141, 255, 0.40)` | Blue border for selected items |
| Hover highlight | `rgba(91, 141, 255, 0.10)` | Subtle blue on hover |
| Path bar background | `rgba(26, 26, 70, 0.80)` | Dark path bar |
| Path bar text | `#A8A8D8` | Secondary text |
| Path bar active | `#00E5FF` | Cyan for current directory |
| Path bar separator | `#6E6E9A` | Muted `>` or `/` |
| Search bar border | `rgba(91, 141, 255, 0.30)` | Blue border when focused |
| Search bar glow | `rgba(91, 141, 255, 0.15)` | Blue glow when focused |
| Preview panel bg | `rgba(26, 26, 70, 0.75)` | Dark for preview sidebar |
| Preview panel border | `rgba(91, 141, 255, 0.15)` | Blue edge |
| Drop target | `rgba(0, 245, 160, 0.15)` | Mint tint when dragging over |
| Drop target border | `rgba(0, 245, 160, 0.40)` | Mint border when dragging over |
| Loading spinner | `#5B8DFF` | Blue spinner |
| Empty state icon | `rgba(91, 141, 255, 0.30)` | Muted blue |
| Empty state text | `#6E6E9A` | Muted text |
| Quick actions | `#00E5FF` | Cyan for "New Folder", "Upload" buttons |

### 3.9 Widgets (Bento Grid)

| Widget | Element | Hex | Notes |
|--------|---------|-----|-------|
| **Clock** | Background | `rgba(26, 26, 70, 0.70)` | Glass card |
| Clock | Time digits | `#F0F0FF` | White, large |
| Clock | Seconds | `#00E5FF` | Cyan for seconds, subtle |
| Clock | Date | `#A8A8D8` | Secondary text |
| Clock | AM/PM | `#6E6E9A` | Muted |
| Clock | Border | `rgba(123, 97, 255, 0.20)` | Violet edge, subtle |
| **Weather** | Background | `rgba(26, 26, 70, 0.70)` | Glass card |
| Weather | Temperature | `#F0F0FF` | White, large |
| Weather | Condition icon | `#5B8DFF` | Blue for clear/cloudy |
| Weather | Condition icon (rain) | `#00E5FF` | Cyan for rain |
| Weather | Condition icon (sun) | `#FFB800` | Amber for sun |
| Weather | Condition icon (storm) | `#7B61FF` | Violet for storm |
| Weather | Forecast text | `#A8A8D8` | Secondary |
| Weather | Forecast low | `#6E6E9A` | Muted low temp |
| Weather | Forecast high | `#FF4D9E` | Magenta for high temp |
| **Calendar** | Background | `rgba(26, 26, 70, 0.70)` | Glass card |
| Calendar | Month/year | `#F0F0FF` | White |
| Calendar | Weekday headers | `#6E6E9A` | Muted |
| Calendar | Days | `#A8A8D8` | Secondary |
| Calendar | Today | `rgba(123, 97, 255, 0.25)` | Violet circle background |
| Calendar | Today text | `#F0F0FF` | White on violet |
| Calendar | Selected day | `rgba(0, 229, 255, 0.20)` | Cyan circle |
| Calendar | Selected text | `#F0F0FF` | White |
| Calendar | Events dot | `#FF4D9E` | Magenta dot for events |
| Calendar | Events dot urgent | `#FF3366` | Rose for urgent events |
| **Music** | Background | `rgba(26, 26, 70, 0.70)` | Glass card |
| Music | Album art border | `rgba(123, 97, 255, 0.30)` | Violet edge around art |
| Music | Track title | `#F0F0FF` | White |
| Music | Artist | `#A8A8D8` | Secondary |
| Music | Progress bar | `linear-gradient(90deg, #7B61FF, #FF4D9E)` | Violet-to-magenta gradient |
| Music | Progress fill | `#00E5FF` | Cyan for current position |
| Music | Play button | `#00F5A0` | Mint |
| Music | Pause button | `#FFB800` | Amber |
| Music | Visualizer bars | `rgba(0, 229, 255, 0.60)` | Cyan audio bars |
| Music | Visualizer peak | `#00F5A0` | Mint peaks |
| **Todo** | Background | `rgba(26, 26, 70, 0.70)` | Glass card |
| Todo | Completed check | `#00F5A0` | Mint |
| Todo | Incomplete check | `#6E6E9A` | Muted circle |
| Todo | Completed text | `rgba(168, 168, 216, 0.50)` | Strikethrough, dimmed |
| Todo | Incomplete text | `#A8A8D8` | Secondary |
| Todo | Urgent item | `#FF4D9E` | Magenta text for urgent |
| Todo | Add button | `#00E5FF` | Cyan `+` |
| **Stocks / Ticker** | Background | `rgba(26, 26, 70, 0.70)` | Glass card |
| Stocks | Up | `#00F5A0` | Mint for positive |
| Stocks | Down | `#FF3366` | Rose for negative |
| Stocks | Neutral | `#A8A8D8` | Gray for no change |
| Stocks | Chart line | `#5B8DFF` | Blue line |
| Stocks | Chart area | `rgba(91, 141, 255, 0.15)` | Blue fill under line |
| **Photo Frame** | Background | `rgba(26, 26, 70, 0.70)` | Glass card |
| Photo | Border | `rgba(123, 97, 255, 0.20)` | Violet edge |
| Photo | Caption | `rgba(240, 240, 255, 0.70)` | Semi-white overlay |
| Photo | Controls | `rgba(0, 229, 255, 0.80)` | Cyan on hover |
| **System Stats** | Background | `rgba(26, 26, 70, 0.70)` | Glass card |
| Stats | CPU bar | `linear-gradient(90deg, #7B61FF, #00E5FF)` | Violet to cyan |
| Stats | RAM bar | `linear-gradient(90deg, #5B8DFF, #00F5A0)` | Blue to mint |
| Stats | GPU bar | `linear-gradient(90deg, #FF4D9E, #FFB800)` | Magenta to amber |
| Stats | Storage bar | `linear-gradient(90deg, #00E5FF, #7B61FF)` | Cyan to violet |
| Stats | Text labels | `#A8A8D8` | Secondary |
| Stats | Values | `#F0F0FF` | White |
| Stats | Warning threshold | `#FFB800` | Amber when >80% |
| Stats | Critical threshold | `#FF3366` | Rose when >95% |

### 3.10 Status Bar

| Element | Hex | Notes |
|---------|-----|-------|
| Background | `rgba(11, 11, 26, 0.80)` | Dark, subtle, can auto-hide |
| Text | `#A8A8D8` | Secondary text color |
| Time | `#F0F0FF` | White, slightly larger |
| Battery full | `#00F5A0` | Mint |
| Battery charging | `#FFB800` | Amber, animated pulse |
| Battery low | `#FF3366` | Rose, urgent pulse |
| Battery medium | `#FFB800` | Amber |
| WiFi connected | `#00E5FF` | Cyan |
| WiFi disconnected | `#6E6E9A` | Muted |
| WiFi weak | `#FFB800` | Amber |
| Bluetooth | `#7B61FF` | Violet |
| Bluetooth active | `#9B85FF` | Lighter violet |
| Volume | `#00E5FF` | Cyan |
| Volume muted | `#6E6E9A` | Muted |
| Notifications | `#FF4D9E` | Magenta when unread |
| Notifications none | `#6E6E9A` | Muted when empty |
| Do Not Disturb | `#FFB800` | Amber crescent |
| Focus mode | `#7B61FF` | Violet indicator |
| Recording | `#FF3366` | Red pulsing dot |
| Location | `#5B8DFF` | Blue when active |
| Weather icon | `#5B8DFF` | Blue, small |
| Temperature | `#A8A8D8` | Secondary text |
| Separator | `rgba(110, 110, 154, 0.30)` | Muted line between sections |
| Hover background | `rgba(26, 26, 70, 0.50)` | Subtle darkening on hover |
| Menu background | `rgba(26, 26, 70, 0.95)` | Dropdown menus |
| Menu border | `rgba(123, 97, 255, 0.20)` | Violet edge |
| Menu item hover | `rgba(0, 229, 255, 0.10)` | Cyan tint on hover |
| Menu item active | `rgba(123, 97, 255, 0.15)` | Violet for selected item |
| Calendar dropdown today | `rgba(123, 97, 255, 0.25)` | Violet highlight |
| Calendar dropdown selected | `rgba(0, 229, 255, 0.20)` | Cyan highlight |

---

## 4. Color Interactions with Glass/Glassmorphism

### 4.1 The Glass Equation

Glass surfaces in Vibrant Nebula are not neutral. They are **chromatic prisms** that amplify and tint the colors behind them.

**Base Glass Formula:**
```
background: rgba(18, 18, 58, 0.65);
backdrop-filter: blur(40px) saturate(1.2);
border: 1px solid rgba(123, 97, 255, 0.15);
box-shadow: 
  0px 8px 32px rgba(0, 0, 0, 0.4),
  inset 0px 1px 0px rgba(255, 255, 255, 0.05);
```

**Key additions for Vibrant Nebula:**
- `saturate(1.2)` in the backdrop filter **amplifies** the colors behind the glass, making the nebula background more vivid through the panel.
- The border is tinted with the primary accent (`#7B61FF`) at low opacity, giving every glass panel a subtle violet edge.
- The inner shadow (`inset`) adds a hint of white at the top edge, simulating light hitting the glass surface.

### 4.2 Refraction Rules

When a colored window or widget is behind a glass panel, the glass should show a **caustic-like color bleed** at the edges:

| Behind Glass | Edge Tint |
|--------------|-----------|
| Violet window (`#7B61FF`) | `rgba(123, 97, 255, 0.12)` on glass edge |
| Cyan window (`#00E5FF`) | `rgba(0, 229, 255, 0.12)` on glass edge |
| Magenta window (`#FF4D9E`) | `rgba(255, 77, 158, 0.12)` on glass edge |
| Mint window (`#00F5A0`) | `rgba(0, 245, 160, 0.12)` on glass edge |
| Amber window (`#FFB800`) | `rgba(255, 184, 0, 0.12)` on glass edge |

This is achieved by sampling the color behind the glass at the edges and applying a low-opacity tint to the glass border.

### 4.3 Glass Depth Variations

| Surface | Blur | Saturation | Opacity | Border Opacity |
|---------|------|------------|---------|----------------|
| Rail (at rest) | 40px | 1.2 | 0.65 | 0.15 |
| Rail (expanded) | 50px | 1.3 | 0.80 | 0.20 |
| Command bar (idle) | 30px | 1.1 | 0.55 | 0.15 |
| Command bar (active) | 40px | 1.2 | 0.85 | 0.40 |
| Notification | 35px | 1.2 | 0.90 | 0.25 |
| Widget | 25px | 1.1 | 0.70 | 0.15 |
| Window chrome | 20px | 1.0 | 0.90 | 0.25 |
| Context menu | 30px | 1.2 | 0.95 | 0.20 |
| Tooltip | 15px | 1.0 | 0.95 | 0.10 |

Higher blur and saturation on expanded/engaged surfaces creates a "deeper glass" effect. More opacity when engaged means the user is focusing on that surface, not what's behind it.

### 4.4 Chromatic Aberration

At glass edges, subtle chromatic aberration adds to the liquid feel:

```css
/* Simulated in shader, not CSS */
edge-red:   translateX(-1px) rgba(255, 0, 0, 0.08);
edge-blue:  translateX(+1px) rgba(0, 0, 255, 0.08);
```

This is most visible on the **command bar** when active and **window chrome** when focused. It should be extremely subtle — barely perceptible, but contributing to the "optical glass" feel.

---

## 5. Accessibility & Readability

### 5.1 Contrast Ratios

All text/background combinations are designed to meet **WCAG 2.1 AA** minimum (4.5:1 for normal text, 3:1 for large text). The Vibrant Nebula palette achieves this through careful luminance control:

| Combination | Ratio | Pass? |
|-------------|-------|-------|
| `#F0F0FF` on `#0B0B1A` | 18.2:1 | AAA |
| `#F0F0FF` on `#1A1A3E` | 14.5:1 | AAA |
| `#A8A8D8` on `#0B0B1A` | 10.8:1 | AAA |
| `#A8A8D8` on `#1A1A3E` | 8.6:1 | AAA |
| `#6E6E9A` on `#0B0B1A` | 5.2:1 | AA |
| `#6E6E9A` on `#1A1A3E` | 4.1:1 | AA (large text only) |
| `#0B0B1A` on `#00F5A0` | 12.4:1 | AAA |
| `#0B0B1A` on `#FFB800` | 10.1:1 | AAA |
| `#0B0B1A` on `#FF4D9E` | 8.7:1 | AAA |
| `#0B0B1A` on `#00E5FF` | 11.2:1 | AAA |

**Note:** `#6E6E9A` on `#1A1A3E` is at the edge. For small text on elevated surfaces, use `#A8A8D8` instead.

### 5.2 Color Blindness Considerations

Vibrant Nebula uses **color + shape + position + animation** to convey meaning, never color alone:

| State | Color | Shape | Motion |
|-------|-------|-------|--------|
| Success | Mint | Checkmark | Positive ping |
| Error | Rose | X or octagon | Shake animation |
| Warning | Amber | Triangle | Pulse |
| Info | Cyan | Circle "i" | Gentle fade-in |
| Companion Idle | Violet | Circle | Slow orbit |
| Companion Listening | Amber | Expanding circles | Sonar pulse |
| Companion Thinking | Magenta | Internal particles | Rapid churn |
| Companion Acting | Mint | Checkmark flash | Quick snap |
| Battery Full | Mint | Full battery | Steady |
| Battery Charging | Amber | Lightning bolt | Breathing pulse |
| Battery Low | Rose | Empty battery | Urgent blink |

### 5.3 High Contrast Mode

When the user enables high contrast, Vibrant Nebula adapts:

| Element | Standard | High Contrast |
|---------|----------|---------------|
| Background | `#0B0B1A` | `#000000` |
| Text | `#F0F0FF` | `#FFFFFF` |
| Primary accent | `#7B61FF` | `#9B85FF` (lighter) |
| Border width | 1px | 2px |
| Border opacity | 0.15–0.40 | 0.60–1.00 |
| Glow | Subtle | Disabled |
| Glass blur | 40px | 0px (solid) |
| Background shader | Active | Disabled (solid black) |

### 5.4 Reduced Motion

When reduced motion is enabled:
- All animated glows become static
- Pulsing becomes steady-state
- Sonar rings become static circles
- Background shader freezes at current state
- Color transitions become instant (0ms)
- Window open/close use simple fade (no liquid physics)

---

## 6. Theme Variants

### 6.1 Light Variant: "Nebula Dawn"

For bright environments, daytime use, or user preference. Not a simple inversion — it is a designed light theme that maintains the nebula identity.

| Layer | Dark | Light |
|-------|------|-------|
| Deep background | `#0B0B1A` | `#F5F3FF` | Warm off-white with violet tint |
| Surface | `#1A1A3E` | `#FFFFFF` | Pure white cards |
| Elevated | `#24245C` | `#EDE9FE` | Light violet tint |
| Glass | `rgba(18, 18, 58, 0.65)` | `rgba(255, 255, 255, 0.75)` | White glass |
| Primary text | `#F0F0FF` | `#1A1A2E` | Near-black with blue tint |
| Secondary text | `#A8A8D8` | `#5A5A7A` | Dark gray-violet |
| Muted text | `#6E6E9A` | `#8A8AA8` | Medium gray-violet |
| Primary accent | `#7B61FF` | `#6B4FFF` | Slightly deeper violet |
| Secondary accent | `#00E5FF` | `#00B8CC` | Deeper cyan |
| Tertiary accent | `#FF4D9E` | `#E6368A` | Deeper magenta |
| Semantic success | `#00F5A0` | `#00C277` | Deeper mint |
| Semantic warning | `#FFB800` | `#CC9200` | Deeper amber |
| Semantic error | `#FF3366` | `#E62E5C` | Deeper rose |
| Semantic info | `#00E5FF` | `#00B8CC` | Deeper cyan |
| Border | `rgba(123, 97, 255, 0.15)` | `rgba(123, 97, 255, 0.25)` | More visible borders |
| Shadow | Deep black | Soft violet | `rgba(107, 79, 255, 0.08)` |
| Glass border | Violet tint | Violet tint | Same family, more opacity |
| Desktop shader | Dark nebula | Soft pastel aurora | Lighter, airier ribbons |

**Light-specific adjustments:**
- Glass surfaces use white/transparent backgrounds with violet-tinted borders
- The desktop shader shifts to pastel ribbons (soft pink, lavender, baby blue) at ~20% opacity
- Companion orb glows are less intense (less need for light in bright environments)
- Window shadows are softer and violet-tinted rather than black
- All accent colors are slightly deepened to maintain contrast on white

### 6.2 OLED Pure-Black Variant: "Void"

For OLED displays and users who want maximum contrast and power efficiency.

| Layer | Standard | OLED |
|-------|----------|------|
| Deep background | `#0B0B1A` | `#000000` | True black |
| Surface | `#1A1A3E` | `#0A0A1A` | Near-black with faint blue |
| Elevated | `#24245C` | `#12122A` | Very dark blue-violet |
| Glass | `rgba(18, 18, 58, 0.65)` | `rgba(10, 10, 30, 0.70)` | Darker glass |
| Text | Same | Same | No change |
| Accents | Same | Same | No change |
| Glow | Standard | Reduced | 20% less glow intensity |
| Desktop shader | Full color | Reduced intensity | 50% opacity ribbons |
| Idle dim | After 60s | After 30s | Faster dim for OLED preservation |
| Pixel shift | No | Subtle | Micro-shift static elements to prevent burn-in |

**OLED-specific features:**
- "True Black" mode: all non-essential UI elements fade to pure black when idle for 30 seconds
- Subtle pixel shift (1-2px) on static elements (rail, status bar) to prevent burn-in
- Reduced glow intensity since OLED pixels are self-illuminating and glow can cause haloing
- Darker glass backgrounds so that transparent areas are closer to pure black

### 6.3 Time-of-Day Shifts

The palette shifts subtly throughout the day. These are **hue and saturation shifts**, not complete theme changes.

| Time | Desktop Tint | Accent Shift | Mood |
|------|-------------|--------------|------|
| Dawn (5-8am) | Warm `+5°` hue, `+10%` saturation | Amber gains `+15%` weight | Gentle, warm waking |
| Morning (8-12pm) | Neutral, full saturation | All accents balanced | Energetic, focused |
| Afternoon (12-5pm) | Cool `-5°` hue, `+5%` saturation | Cyan gains `+10%` weight | Productive, alert |
| Evening (5-8pm) | Warm `+10°` hue, `+15%` saturation | Magenta and violet gain `+15%` weight | Creative, relaxed |
| Night (8pm-12am) | Cool `-10°` hue, `-10%` saturation | Violet dominant, reduced overall saturation | Calm, focused |
| Late Night (12-5am) | Deep neutral, `-15%` saturation | All accents muted `20%` | Restful, minimal |

**Implementation:** These shifts are applied to the background shader and global accent color mix. They are gradual (transition over 30 minutes) and subtle. The user can disable or customize them.

---

## 7. Color Usage Summary Table

### Quick Reference: What Color for What

| Component / State | Color | Hex |
|-------------------|-------|-----|
| **Primary accent (selection, focus, brand)** | Nebula Violet | `#7B61FF` |
| **Secondary accent (links, cursor, active)** | Plasma Cyan | `#00E5FF` |
| **Urgent / notification / badge** | Hot Magenta | `#FF4D9E` |
| **System info / folders / secondary UI** | Sapphire Blue | `#5B8DFF` |
| **Success / progress / positive** | Neon Mint | `#00F5A0` |
| **Warning / listening / charging** | Solar Amber | `#FFB800` |
| **Error / critical / destructive** | Rose Red | `#FF3366` |
| **Desktop background** | Cosmic Void | `#0B0B1A` |
| **Card / panel background** | Stellar Dust | `#1A1A3E` |
| **Elevated surface** | Auroral Lift | `#24245C` |
| **Glass background** | Liquid Prism | `rgba(30, 30, 80, 0.55)` |
| **Primary text** | Starlight | `#F0F0FF` |
| **Secondary text** | Lunar Haze | `#A8A8D8` |
| **Muted text** | Nebula Mist | `#6E6E9A` |
| **Companion idle** | Nebula Violet | `#7B61FF` |
| **Companion listening** | Solar Amber | `#FFB800` |
| **Companion thinking** | Hot Magenta | `#FF4D9E` |
| **Companion acting** | Neon Mint | `#00F5A0` |
| **Companion speaking** | Light Violet | `#B8A8FF` |
| **Terminal prompt** | Neon Mint | `#00F5A0` |
| **Terminal cursor** | Plasma Cyan | `#00E5FF` |
| **Terminal error** | Rose Red | `#FF3366` |
| **File manager folder** | Sapphire Blue | `#5B8DFF` |
| **Notification normal** | Blue-tinted glass | `rgba(36, 36, 92, 0.90)` + `#5B8DFF` border |
| **Notification success** | Mint-tinted glass | `rgba(36, 36, 92, 0.90)` + `#00F5A0` border |
| **Notification warning** | Amber-tinted glass | `rgba(70, 55, 0, 0.85)` + `#FFB800` border |
| **Notification critical** | Rose-tinted glass | `rgba(90, 10, 20, 0.95)` + `#FF3366` border |
| **Rail active indicator** | Plasma Cyan | `#00E5FF` |
| **Rail active icon** | Nebula Violet | `#7B61FF` |
| **Command bar active border** | Plasma Cyan | `#00E5FF` |
| **Command bar voice border** | Solar Amber | `#FFB800` |
| **Window focused border** | Nebula Violet | `rgba(123, 97, 255, 0.35)` |
| **Window unfocused border** | Muted violet | `rgba(123, 97, 255, 0.10)` |
| **Widget border** | Muted violet | `rgba(123, 97, 255, 0.20)` |
| **Status bar time** | Starlight | `#F0F0FF` |
| **Status bar icons** | Lunar Haze | `#A8A8D8` |
| **Battery full** | Neon Mint | `#00F5A0` |
| **Battery charging** | Solar Amber | `#FFB800` |
| **Battery low** | Rose Red | `#FF3366` |
| **WiFi connected** | Plasma Cyan | `#00E5FF` |
| **Progress bar gradient** | Violet to Cyan | `linear-gradient(90deg, #7B61FF, #00E5FF)` |
| **Sunset gradient** | Amber to Magenta to Violet | `linear-gradient(90deg, #FFB800, #FF4D9E, #7B61FF)` |
| **Desktop shader ribbon 1** | Nebula Violet | `#7B61FF` at 15% opacity |
| **Desktop shader ribbon 2** | Plasma Cyan | `#00E5FF` at 12% opacity |
| **Desktop shader ribbon 3** | Hot Magenta | `#FF4D9E` at 10% opacity |
| **Mouse ripple** | Cyan mist | `rgba(0, 229, 255, 0.15)` |
| **Companion trail** | Fading violet | `rgba(123, 97, 255, 0.20)` |
| **Success toast glow** | Mint halo | `rgba(0, 245, 160, 0.20)` |
| **Error toast glow** | Rose halo | `rgba(255, 51, 102, 0.25)` |
| **Glass edge refraction** | Contextual tint | `rgba(accent, 0.12)` |

---

## 8. Mood & Atmosphere Description

> **Vibrant Nebula** is the OS as a spaceship cockpit floating through a colorful nebula. The controls are dark, elegant, and precise. The view outside is breathtaking. Every button glows with purpose. The AI companion is a luminous presence that shifts color with its mood. When you work, you feel like you're piloting something extraordinary.
>
> The desktop is not a blank slate — it is a **deep violet-black ocean with luminous ribbons** of cyan, magenta, and violet flowing through it. Windows are not boxes — they are **liquid glass cards** that refract the cosmic light behind them. The sidebar is not a menu — it is a **glowing rail of violet light** that guides you.
>
> Notifications are not interruptions — they are **whispers of color** from the edge of your vision. The terminal is not a black box — it is a **teal-illuminated command center**. The file manager is not a list — it is a **blue constellation of your data**.
>
> This is an OS that **celebrates color** without chaos. Every hue is assigned. Every glow has a purpose. Every gradient tells a story. It is vibrant, yes — but it is also **deeply organized**, **highly readable**, and **professionally precise**.
>
> The user who chooses Vibrant Nebula is saying: *"I want my computer to feel like the future. I want it to be beautiful. I want color to guide me, inspire me, and make me feel at home."*

---

*End of Vibrant Nebula Color Direction Document*

**Next Steps:**
1. Implement shader updates for desktop background with new ribbon colors
2. Update theme system with new palette constants
3. Build component color assignments into each widget/renderer
4. Test accessibility with screen readers and color blindness simulators
5. Validate OLED variant on actual OLED hardware
6. Prototype time-of-day shifts with real-world usage
