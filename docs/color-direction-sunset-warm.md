# AuraOS Color Direction — Sunset Warm

> **Direction:** Sunset Warm — Amber, Orange, Coral, Rose Gold  
> **Status:** Design Exploration  
> **Date:** July 2026  
> **Target:** Full OS replacement for the current Nebula cyan-dominant palette  

---

## 1. Color Palette

### 1.1 Background Layers

The Sunset Warm direction replaces the cool blue-void depths with **warm twilight depth**. The background is no longer "deep space" — it is **the moment after sunset**, where the sky holds deep indigo, embers glow low on the horizon, and warm light pools in the darkness.

| Layer | Hex | Usage | Notes |
|-------|-----|-------|-------|
| **Deep Embers** | `#0D0705` | Pure background, OLED optimal | Warm black with a hint of burnt sienna. Not dead black — alive. |
| **Dusk Base** | `#140C09` | Primary desktop background | The color of the sky 20 minutes after sunset. Deep, warm, infinite. |
| **Twilight Surface** | `#1E1410` | Card backgrounds, app content areas | Rich brown-red with depth. Warm enough to feel sunset, dark enough for contrast. |
| **Elevated Surface** | `#2A1E18` | Raised cards, dialogs, menus | Lighter warm tone — the last embers catching light. |
| **Glass Base** | `#3A2A22` | Floating glass panels at 60% opacity | Warm translucent amber. When blurred, this creates a "backlit cognac" effect. |
| **Glass Tint** | `#FFFFFF` | Frosted overlay | 5% opacity white — universal across variants. |

**Rationale:** These backgrounds are dramatically warmer than the current `#060614` / `#0A0A1E` but retain the darkness needed for OLED efficiency and eye comfort. The warm undertone makes every accent pop with more intensity than the old blue base ever could.

---

### 1.2 Primary & Secondary Accent Colors

The accent spectrum shifts from cool cyan to a **sunset gradient family** — colors that appear in the sky during golden hour, sustained through twilight.

| Role | Hex | HSL | Usage |
|------|-----|-----|-------|
| **Solar Amber** | `#FF9D2E` | `29°, 100%, 59%` | **Primary accent** — the dominant OS color. Default state, idle glow, brand identity. |
| **Coral Flame** | `#FF6B4A` | `13°, 100%, 65%` | **Secondary accent** — energetic, human. Notifications, interactive elements, hover states. |
| **Rose Gold** | `#E07A8A` | `350°, 58%, 67%` | **Tertiary accent** — elegant, premium. Companion orb speaking, highlights, romantic UI moments. |
| **Peach Glow** | `#FFCBA0` | `26°, 100%, 81%` | **Quaternary accent** — soft, inviting. Input fields, subtle highlights, light surfaces on dark. |
| **Sunset Violet** | `#9D6BFF` | `263°, 100%, 71%` | **Quinary accent** — the twilight surprise. AI thinking states, deep information, creative tools. |
| **Burnt Copper** | `#B85C38` | `17°, 55%, 47%` | **Structural accent** — muted, grounded. Active indicators, pressed states, borders. |

**Gradient Combinations:**

```
Hero Gradient:    #FF9D2E → #FF6B4A  (amber to coral — the core sunset)
Twilight Glow:   #9D6BFF → #FF6B4A  (violet to coral — the dusk sky)
Warm Gold:       #FFCBA0 → #FF9D2E  (peach to amber — candlelight warmth)
Rose Fire:       #E07A8A → #FF6B4A  (rose gold to coral — passionate warmth)
Deep Ember:      #B85C38 → #FF9B45  (burnt copper to amber — slow burn)
```

**Rationale:** This palette is bold. It is not "an orange accent on a dark UI." It is a **sunset exploded across an entire operating system**. Every component gets a specific color assignment. The amber is primary because it is the most visible and emotionally warm. Coral provides the energy. Rose gold adds sophistication. Peach lightens the mood. Sunset violet provides the necessary cool counterpoint to prevent visual fatigue. Burnt copper grounds the system.

---

### 1.3 Semantic Colors

Semantic colors are **tuned to the warm palette** — they harmonize rather than clash.

| State | Hex | Glow | Usage |
|-------|-----|------|-------|
| **Success** | `#00D9A5` | `#00D9A5` at 20% opacity | Action complete, file saved, confirmation. Warm-tuned mint — not cold green. |
| **Warning** | `#FFB800` | `#FFB800` at 25% opacity | Caution, unsaved changes, low battery. Pure golden warning. |
| **Error** | `#FF4757` | `#FF4757` at 30% opacity | Critical failure, deletion, disconnect. Warm red — stops you without screaming. |
| **Info** | `#5CA8FF` | `#5CA8FF` at 20% opacity | Tips, help, neutral AI messages. The only cool color — deliberately reserved for "cold facts." |

**Rationale:** The success color is intentionally shifted from the current emerald (`#00E676`) to a warmer mint (`#00D9A5`) so it harmonizes with the sunset palette. The warning is pure gold. The error is a warm, desaturated red rather than a harsh `#FF0000` — it communicates urgency without creating a visual jarring effect against the warm background. Info is kept as cool blue specifically because it signals "objective, neutral information" — it provides a temperature contrast that helps semantic parsing.

---

### 1.4 Text Colors

| Role | Hex | Opacity | Usage |
|------|-----|---------|-------|
| **Primary** | `#FFF5F0` | 100% | Headings, window titles, command bar input. Warm white — like reading by candlelight. |
| **Secondary** | `#D9C8BD` | 85% | Body text, descriptions, file names. Warm gray — the color of parchment. |
| **Muted** | `#8C7A70` | 55% | Captions, metadata, timestamps, disabled text. Ashen warmth. |
| **Inverse** | `#140C09` | 100% | Text on light surfaces (elevated panels, light widgets). Deep warm black. |
| **Accent Text** | `#FF9D2E` | 100% | Active menu items, highlighted text, links. Solar amber for focus. |

**Rationale:** Text on warm backgrounds must shift from cool blue-white to warm cream-white. `#FFF5F0` is perceptually white but contains a subtle warmth that prevents the "cold surgical light" effect of pure `#FFFFFF` on warm backgrounds. The muted color `#8C7A70` is specifically warm — it reads as "intentionally quiet" rather than "broken."

---

### 1.5 Glow Colors

Every accent has a corresponding glow — soft, diffuse halos that make glass surfaces feel luminous.

```
Solar Amber Glow:     0px 0px 20px rgba(255, 157, 46, 0.20)
Solar Amber Active:   0px 0px 40px rgba(255, 157, 46, 0.35)
Solar Amber Pulse:    0px 0px 60px rgba(255, 157, 46, 0.50)

Coral Glow:           0px 0px 20px rgba(255, 107, 74, 0.18)
Coral Active:         0px 0px 40px rgba(255, 107, 74, 0.32)

Rose Gold Glow:       0px 0px 24px rgba(224, 122, 138, 0.22)
Rose Gold Active:     0px 0px 48px rgba(224, 122, 138, 0.38)

Peach Glow:           0px 0px 16px rgba(255, 203, 160, 0.15)

Sunset Violet Glow:   0px 0px 24px rgba(157, 107, 255, 0.20)
Sunset Violet Active: 0px 0px 48px rgba(157, 107, 255, 0.35)

Success Glow:         0px 0px 16px rgba(0, 217, 165, 0.18)
Error Glow:           0px 0px 24px rgba(255, 71, 87, 0.22)
```

---

## 2. Component Color Assignments

### 2.1 Background / Desktop

```
Desktop Background:      #140C09  (Dusk Base)
Shader Base:             #0D0705 → #140C09  (Deep Embers to Dusk Base radial gradient)
Shader Ribbons:          #FF9D2E, #FF6B4A, #9D6BFF  (flowing sunset aurora)
Mouse Ripple:            #FFCBA0  at 15% opacity
Ambient Particles:       #E07A8A  at 20% opacity (fading sparkle trails)
```

**Visual:** The desktop is no longer a cold void. It is a **warm, living dusk**. The shader background features flowing ribbons of amber and coral that drift like aurora made of sunset light. The particle effects are subtle embers that float upward and fade. The mouse creates a warm peach ripple in the field.

---

### 2.2 Glass Rail (Sidebar)

```
Background (at rest):    rgba(42, 30, 24, 0.55)  (#2A1E18 at 55% opacity) + blur(40px)
Background (expanded):   rgba(42, 30, 24, 0.75)  (#2A1E18 at 75% opacity) + blur(48px)

Icon Color (default):    #8C7A70  (Muted)
Icon Color (hover):      #FFCBA0  (Peach Glow)
Icon Color (active):     #FF9D2E  (Solar Amber)

Active Indicator:        #FF9D2E  dot, 8px diameter, pulsing glow
  - Glow: 0px 0px 12px rgba(255, 157, 46, 0.50)
  - Pulse animation: scale 1.0 → 1.3 → 1.0, 2s loop

Rail Edge (subtle):      linear-gradient(180deg, rgba(255,157,46,0.08) 0%, transparent 50%, rgba(255,107,74,0.08) 100%)
  - A barely-visible sunset glow along the left edge

Hover Expansion Glow:    rgba(255, 157, 46, 0.06)  subtle warm tint on expand

Reorder Preview:         rgba(255, 203, 160, 0.12)  peach ghost preview for predicted apps
```

**Visual:** The rail is a warm cognac glass. The icons are luminous amber when active. The active indicator is a pulsing sun-dot. The entire rail has a barely-visible warm gradient along its edge — not a border, but a **refraction of sunset light**. When the AI predicts you'll need an app, a peach ghost glow appears at the predicted position.

---

### 2.3 Command Bar

```
Idle:
  Background:      rgba(58, 42, 34, 0.50)  (#3A2A22 at 50%) + blur(32px)
  Border:          1px solid rgba(255, 157, 46, 0.10)
  Text:            #8C7A70  (Muted) "Ask Aura or type a command..."
  Inner Glow:      0px 0px 12px rgba(255, 157, 46, 0.08)  (subtle amber pulse)
  Width:           400px, Height: 48px, Opacity: 60%

Active (Typing):
  Background:      rgba(58, 42, 34, 0.85)  (#3A2A22 at 85%) + blur(40px)
  Border:          1px solid rgba(255, 157, 46, 0.35)
  Text:            #FFF5F0  (Primary) — live input
  Text Glow:       0px 0px 8px rgba(255, 157, 46, 0.15)  (kinetic weight shimmer)
  Suggestion BG:   rgba(42, 30, 24, 0.90)  floating cards with warm glass
  Suggestion Text: #D9C8BD  (Secondary)
  Suggestion Highlight: #FF9D2E  (accent on selected)
  Width:           600px, Opacity: 95%

Voice Active:
  Background:      rgba(255, 157, 46, 0.15)  (warm amber tint)
  Border:          1px solid rgba(255, 157, 46, 0.60)
  Waveform Color:  #FF9D2E → #FFCBA0  gradient
  Waveform Glow:   0px 0px 20px rgba(255, 157, 46, 0.30)
  Companion:       Detaches to amber orb above
  Width:           200px (shrinks to orb), Height: 48px
```

**Visual:** The command bar is a **glass capsule floating in warm air**. At idle, it barely exists — a whisper of amber light. When active, it becomes a solid piece of warm glass with a bright amber edge. When listening, it becomes a **singing amber object** — the waveform is golden, the companion orb floats above as a bright sun.

---

### 2.4 Companion Orb

The companion orb is the emotional center of the OS. Each state is a **distinct color experience** — not just a dot changing color, but a living light source.

```
Idle:
  Diameter:        24px
  Color:           #FF9D2E  (Solar Amber)
  Glow:            0px 0px 16px rgba(255, 157, 46, 0.30)
  Pulse:           Gentle 3s breath cycle, glow 0.20 → 0.35 → 0.20
  Movement:        Slow orbit, reacts to mouse with magnetic drift
  Trail:           None (subtle)

Listening:
  Diameter:        48px
  Color:           #FF9D2E  (Solar Amber, bright)
  Glow:            0px 0px 32px rgba(255, 157, 46, 0.50)
  Rings:           Concentric amber rings expanding outward (sonar)
    Ring 1: rgba(255, 157, 46, 0.30), 2s expansion
    Ring 2: rgba(255, 203, 160, 0.15), 3s expansion
  Waveform:        Wrapped around lower hemisphere, #FFCBA0 → #FF9D2E
  Audio Reactivity: Real-time amplitude response

Thinking:
  Diameter:        36px
  Color:           #9D6BFF  (Sunset Violet)
  Core:            Churning violet-white light, #C4A8FF  at center
  Glow:            0px 0px 28px rgba(157, 107, 255, 0.40)
  Particles:       6-8 small violet sparks orbiting rapidly
    Spark Color: #BFA0FF, trailing fade
  Cursor:          Companion-themed spinner, violet, 3 dots

Acting:
  Diameter:        32px
  Color:           #00D9A5  (Success Mint — warm-tuned)
  Glow:            0px 0px 24px rgba(0, 217, 165, 0.35)
  Pulse:           Rapid confident pulse, 0.5s cycle, sharp attack
  Icon:            Brief checkmark or action glyph, #00D9A5, fade in 150ms
  Trail:           Fading mint arc, 120px tail, 0.8s fade

Speaking:
  Diameter:        64px
  Color:           #E07A8A  (Rose Gold)
  Core:            Warm pink-white center, #FFD6DE
  Glow:            0px 0px 48px rgba(224, 122, 138, 0.45)
  Waveform:        Emanates from center, #FFC4CF → #E07A8A
  Position:        Near relevant content (follows context)
  Text Bubble BG:  rgba(42, 30, 24, 0.90)  warm glass
  Text Bubble Text: #FFF5F0  (Primary)
  Text Bubble Border: 1px solid rgba(224, 122, 138, 0.25)

Urgent / Attention:
  Diameter:        40px
  Color:           #FF4757  (Error Red)
  Glow:            0px 0px 36px rgba(255, 71, 87, 0.50)
  Pulse:           Urgent stutter pulse, 0.3s cycle
  Movement:        Rushes to notification location, leaves fading red trail
```

**Visual:** The orb is a **mood ring for the entire OS**. Idle = a warm candle. Listening = a bright sun. Thinking = a violet nebula. Acting = a green spark of action. Speaking = a warm, friendly face. The colors are not arbitrary — they are **thermal**: amber (warm/attentive), violet (cool/contemplative), mint (fresh/active), rose (human/social), red (hot/urgent). The thermal metaphor maps naturally to human intuition.

---

### 2.5 App Windows (Liquid Cards)

```
Window Chrome (Focused):
  Background:      rgba(30, 20, 16, 0.90)  (#1E1410 at 90%) + blur(24px)
  Edge Gradient:   1px linear-gradient(135deg, rgba(255,157,46,0.20) 0%, rgba(255,107,74,0.10) 50%, transparent 100%)
  Edge Glow:       0px 0px 16px rgba(255, 157, 46, 0.15)
  Corner Radius:   20px
  Shadow:          0px 16px 48px rgba(0, 0, 0, 0.50), 0px 0px 24px rgba(255, 157, 46, 0.08)

Window Chrome (Unfocused):
  Background:      rgba(30, 20, 16, 0.70)  (#1E1410 at 70%) + blur(16px)
  Edge Gradient:   1px solid rgba(255, 157, 46, 0.05)  (barely visible)
  Edge Glow:       none
  Shadow:          0px 8px 24px rgba(0, 0, 0, 0.40)
  Desaturation:    15% (subtle warm fade)

Content Area:
  Background:      rgba(20, 12, 9, 0.85)  (#140C09 at 85%)
  Top Fade:        linear-gradient(180deg, rgba(20,12,9,0.95) 0%, rgba(20,12,9,0.00) 24px)  (scroll mask)
  Bottom Fade:     linear-gradient(0deg, rgba(20,12,9,0.95) 0%, rgba(20,12,9,0.00) 24px)
  Text:            #D9C8BD  (Secondary)
  Heading Text:    #FFF5F0  (Primary)

Window Controls (top-right, appear on hover):
  Close:           #FF4757  with rose glow
  Minimize:        #FFB800  with gold glow
  Maximize:        #00D9A5  with mint glow
  Hover Ring:      2px solid [color] at 80% opacity

Resize Corner:
  Glow:            0px 0px 8px rgba(255, 157, 46, 0.30)  on grab
  Cursor:          nwse-resize with amber tint
```

**Visual:** Focused windows have a **warm, amber-lit edge** — like a window catching the last rays of sunset. Unfocused windows recede into the warm dusk, still present but quiet. The content area is a pool of dark warmth. The window controls are colored — the close button is warm red, minimize is gold, maximize is mint — because the user wants MORE COLOR, and even tiny controls deserve color coding.

---

### 2.6 Notifications (Ambient Whispers)

```
Normal Notification:
  Background:      rgba(42, 30, 24, 0.80)  warm glass
  Border:          1px solid rgba(255, 157, 46, 0.12)
  Icon Color:      #FF9D2E  (Solar Amber)
  Title:           #FFF5F0  (Primary)
  Body:            #D9C8BD  (Secondary)
  Timestamp:       #8C7A70  (Muted)
  Glow:            0px 0px 16px rgba(255, 157, 46, 0.10)
  Dismiss:         Auto after 5s, slide out with fade

Urgent Notification:
  Background:      rgba(42, 30, 24, 0.90)
  Border:          1px solid rgba(255, 107, 74, 0.35)
  Left Accent:     4px solid #FF6B4A  (Coral Flame) vertical bar on left edge
  Icon Color:      #FF6B4A  (Coral)
  Icon Glow:       0px 0px 12px rgba(255, 107, 74, 0.30)
  Title:           #FFCBA0  (Peach Glow — brighter for urgency)
  Body:            #FFF5F0  (Primary)
  Glow:            0px 0px 24px rgba(255, 107, 74, 0.15)
  Dismiss:         Auto after 12s, requires attention

Critical Notification:
  Background:      linear-gradient(135deg, rgba(140, 40, 30, 0.85) 0%, rgba(42, 30, 24, 0.90) 100%)
  Border:          1px solid rgba(255, 71, 87, 0.50)
  Left Accent:     4px solid #FF4757  (Error Red)
  Full Width:      100% screen width, top edge
  Icon Color:      #FF4757  (Error Red)
  Icon Glow:       0px 0px 20px rgba(255, 71, 87, 0.40)
  Title:           #FFF5F0  (Primary) — bold, larger
  Body:            #FFD6D6  (warm light pink)
  Companion:       Orb rushes to notification, turns red, pulses urgently
  Glow:            0px 0px 40px rgba(255, 71, 87, 0.20)
  Dismiss:         Requires explicit action (button or gesture)

Notification Stack (multiple):
  Offset:          8px vertical, 4px horizontal per card
  Depth Shadow:    Increasing shadow + slight desaturation for lower cards
  Card 2:          opacity 0.90, shadow 0px 8px 24px
  Card 3:          opacity 0.80, shadow 0px 4px 12px
```

**Visual:** Normal notifications are warm whispers — a gentle amber glow. Urgent notifications bring the coral flame. Critical notifications are **fire alarms** — the entire top of the screen becomes a warm red gradient, the companion rushes in as a red emergency light, and the user must explicitly acknowledge. The stack creates a cascading deck of warm glass cards, each slightly deeper in shadow.

---

### 2.7 Terminal

```
Background:            #0D0705  (Deep Embers — slightly darker than desktop for focus)
Prompt Symbol:         #FF9D2E  (Solar Amber, e.g., "aura~$")
Prompt Glow:           0px 0px 8px rgba(255, 157, 46, 0.20)
User Input:            #FFF5F0  (Primary, warm white)
Command Output:        #D9C8BD  (Secondary, warm parchment)
Error Output:          #FF6B4A  (Coral Flame — warmer than standard error)
Success Output:        #00D9A5  (Mint — warm-tuned green)
Path/Directory:        #FFCBA0  (Peach Glow — directories feel warm and inviting)
Executable:            #00D9A5  (Mint — action-ready)
Symlink:               #9D6BFF  (Sunset Violet — linked, mysterious)
Hidden File:           #8C7A70  (Muted — quiet, present but not demanding)
Cursor:                #FF9D2E  block cursor, 1.2s blink, glow on active
  Cursor Glow:         0px 0px 6px rgba(255, 157, 46, 0.30)
Selection:             rgba(255, 157, 46, 0.20)  warm amber selection
Selection Text:        #FFF5F0  (Primary on amber tint)
Scrollbar:             rgba(255, 157, 46, 0.15)  thumb, warm tint
Scrollbar Track:       transparent
```

**Visual:** The terminal is **warm engineering**. It is not the cold, green-on-black of retro computing. It is the color of working by lantern light. The amber prompt is a warm invitation. The peach directory names feel like home. The mint executables are fresh and ready. Even the error text is coral — warm, human, "this didn't work" rather than "YOU FAILED."

---

### 2.8 File Manager

```
Background:            #140C09  (Dusk Base, same as desktop)
Folder Icon:           #FFCBA0  (Peach Glow — folders are warm and inviting)
Folder Icon Hover:     #FF9D2E  (Solar Amber — bright on hover)
Folder Icon Open:      #FF9D2E  with subtle glow

File Icon (Document):  #D9C8BD  (Secondary, warm neutral)
File Icon (Image):     #E07A8A  (Rose Gold — images are emotional)
File Icon (Video):     #FF6B4A  (Coral — video is energy)
File Icon (Audio):     #9D6BFF  (Sunset Violet — sound is ethereal)
File Icon (Code):      #00D9A5  (Mint — code is fresh construction)
File Icon (Archive):   #B85C38  (Burnt Copper — compressed, dense)
File Icon (System):    #5CA8FF  (Info Blue — system is cool, objective)

Selection:             rgba(255, 157, 46, 0.18)  warm amber wash
Selection Border:      1px solid rgba(255, 157, 46, 0.40)

Hover State:           rgba(255, 157, 46, 0.08)  subtle amber tint
Hover Border:          1px solid rgba(255, 157, 46, 0.15)

Preview Panel:         rgba(30, 20, 16, 0.85)  warm glass
Preview Text:          #D9C8BD  (Secondary)
Preview Highlight:     #FF9D2E  (accent for metadata)

Path Bar:              rgba(42, 30, 24, 0.70)  warm glass
Path Text:             #FFCBA0  (Peach — the path is a warm journey)
Path Separator:        #8C7A70  (Muted)
Path Home:             #FF9D2E  (home is amber)

Search Highlight:      #FF9D2E  background, #140C09  text (inverted)
Empty State:           #8C7A70  (Muted) with #FF9D2E  accent illustration
```

**Visual:** The file manager is **warm organization**. Every file type has a color — not just a generic icon. Documents are warm parchment. Images are rose gold. Videos are coral fire. Audio is violet. Code is mint. Archives are burnt copper. The selection is a warm amber bath. The path bar is a peach-lit breadcrumb trail. This is MORE COLOR applied to the most mundane OS component — and it makes the file manager feel alive, not bureaucratic.

---

### 2.9 Widgets (Bento Grid)

```
Widget Card Background:  rgba(42, 30, 24, 0.65)  warm glass
Widget Card Border:    1px solid rgba(255, 157, 46, 0.08)
Widget Card Glow:        0px 0px 12px rgba(255, 157, 46, 0.06)
Widget Corner Radius:  20px (medium surfaces)

// Clock Widget
Clock Face:            #FFF5F0  (Primary)
Clock Glow:            0px 0px 20px rgba(255, 157, 46, 0.15)
Hour Hand:             #FF9D2E  (Solar Amber)
Minute Hand:           #FFCBA0  (Peach Glow)
Second Hand:           #FF6B4A  (Coral — the seconds are alive)
Second Hand Glow:      0px 0px 8px rgba(255, 107, 74, 0.20)
Date Text:             #D9C8BD  (Secondary)

// Weather Widget
Sun Icon:              #FF9D2E  with warm glow
Cloud Icon:            #D9C8BD  (Secondary)
Rain Icon:             #5CA8FF  (Info Blue — rain is cool, the exception)
Storm Icon:            #9D6BFF  (Sunset Violet — lightning is electric)
Temperature:           #FFF5F0  (Primary) for current, #FF9D2E  for high, #FFCBA0  for low
Forecast Line:         rgba(255, 157, 46, 0.20)  subtle warm graph

// Calendar Widget
Current Day BG:        #FF9D2E  (Solar Amber) with #140C09  text (inverted)
Current Day Glow:      0px 0px 12px rgba(255, 157, 46, 0.30)
Event Dot:             #FF6B4A  (Coral — events have energy)
Past Date:             #8C7A70  (Muted)
Future Date:           #D9C8BD  (Secondary)
Weekend Header:        #E07A8A  (Rose Gold — weekends are warm and personal)

// Music Widget
Album Art Glow:        0px 0px 24px [dominant album color]  (dynamic)
Progress Bar:          #FF9D2E  (filled), #2A1E18  (empty)
Progress Bar Glow:     0px 0px 8px rgba(255, 157, 46, 0.25) on active
Play Button:           #FF9D2E  circle, #140C09  triangle
Visualizer:            #FF9D2E → #FF6B4A → #E07A8A  warm sunset bars

// Todo / Task Widget
Task Complete:         #00D9A5  checkmark
Task Incomplete:       #8C7A70  empty circle
Task Urgent:           #FF6B4A  coral dot + coral text
Task Overdue:          #FF4757  red dot + red glow
Priority High:         #FF6B4A  border-left 3px
Priority Medium:       #FF9D2E  border-left 3px
Priority Low:          #FFCBA0  border-left 3px

// News / Ticker Widget
Headline:              #FFF5F0  (Primary)
Category Tag:          #FF9D2E  pill background, #140C09  text
Timestamp:           #8C7A70  (Muted)
Ticker Line:           1px solid rgba(255, 157, 46, 0.10)  separator
```

**Visual:** Widgets are **jewels of warm glass**. Each one has its own color personality, but they all share the warm glass container. The clock has a living coral second hand that sweeps with a glow. The weather adapts its icon colors to the condition. The calendar makes the weekend rose-gold and the current day a bright amber sun. The music visualizer is a sunset-colored bar chart. The todo list uses warm priority colors. This is MORE COLOR in the most delightful way — every widget is a small work of art.

---

### 2.10 Status Bar (Ambient Strip)

```
Background:            transparent  (text-only, ambient strip)
Text Shadow:           0px 1px 4px rgba(0, 0, 0, 0.60)  for readability

Time:                  #FFF5F0  (Primary)
Date:                  #D9C8BD  (Secondary)

Battery (Full):        #00D9A5  (Mint)
Battery (Charging):    #00D9A5  with pulse glow 0px 0px 8px rgba(0,217,165,0.30)
Battery (Mid):         #FF9D2E  (Solar Amber — warming up)
Battery (Low):         #FF6B4A  (Coral — getting warm, urgent)
Battery (Critical):    #FF4757  (Red) with urgent pulse

Network (Connected):   #FF9D2E  (Amber — warm, stable)
Network (Connecting):  #FFB800  (Gold — searching, warm)
Network (Offline):     #8C7A70  (Muted — quiet, disconnected)

Volume (High):         #FF9D2E  (Amber)
Volume (Muted):        #8C7A70  (Muted — literally)

Do Not Disturb:        #E07A8A  (Rose Gold — personal, quiet)
DND Glow:              0px 0px 8px rgba(224, 122, 138, 0.20)

Notifications Pending: #FF6B4A  (Coral) dot with glow
Notifications None:    #8C7A70  (Muted) outline

System Status Icon:    #D9C8BD  (Secondary) default
System Status Alert:   #FF6B4A  (Coral) for warnings
System Status OK:      #00D9A5  (Mint) for healthy
```

**Visual:** The status bar is **warm telemetry**. Every icon is a colored light. Battery is a thermal indicator — mint when cool, amber when warm, coral when hot, red when critical. Network is amber when connected (stable and warm), gold when connecting, muted when offline. Do Not Disturb is rose gold — a personal, gentle color. The entire strip floats as text with subtle shadows, dissolving when not needed and reappearing as warm, glowing glyphs.

---

## 3. Color Philosophy

### 3.1 Why This Direction Works for a Full OS

The Sunset Warm palette is not a superficial theme. It is a **complete environmental shift** that addresses fundamental design challenges of operating systems:

**Human Circadian Alignment:** Humans are biologically attuned to warm light. Blue-white screens at night suppress melatonin and cause eye strain. A warm-base OS reduces blue light emission at the system level without requiring a "night mode" that turns everything orange. The background is already warm dusk — the OS is **designed for human biology**.

**Emotional Resonance:** Cool colors communicate corporate, clinical, detached. Warm colors communicate home, hearth, creativity, comfort. An AI-native OS should feel **companionable**, not institutional. The sunset palette makes the machine feel welcoming. The user is not "working on a computer" — they are **in a warm space with a helpful presence**.

**Color Hierarchy Through Temperature:** The palette creates natural hierarchy without relying solely on saturation. The primary accent (amber, 29° hue) is the warmest and most attention-grabbing. The secondary accents (coral at 13°, rose gold at 350°) provide emotional nuance. The violet (263°) provides necessary cool counterpoint. The eye naturally flows from warm to cool, from bright to muted — this is **thermal visual hierarchy**.

**Differentiation Across Components:** With 6 distinct accent colors and 4 semantic colors, every major OS component can have a **unique color identity** while remaining harmonious. The rail is amber. The companion is color-coded by state. Notifications have coral urgency. The terminal is peach and mint. The file manager uses the full rainbow. Widgets are jewel-toned. This is MORE COLOR — not more of one color, but **more meaningful colors**.

### 3.2 Readability and Accessibility

**Contrast Ratios (WCAG 2.1 AA):**

| Text | Background | Ratio | Pass |
|------|------------|-------|------|
| `#FFF5F0` (Primary) | `#140C09` (Dusk Base) | 17.8:1 | AAA ✓ |
| `#FFF5F0` (Primary) | `#1E1410` (Twilight Surface) | 14.2:1 | AAA ✓ |
| `#D9C8BD` (Secondary) | `#140C09` (Dusk Base) | 10.4:1 | AAA ✓ |
| `#D9C8BD` (Secondary) | `#1E1410` (Twilight Surface) | 8.3:1 | AA ✓ |
| `#8C7A70` (Muted) | `#140C09` (Dusk Base) | 4.8:1 | AA ✓ |
| `#140C09` (Inverse) | `#FFCBA0` (Peach) | 11.2:1 | AAA ✓ |
| `#FF9D2E` (Amber) | `#140C09` (Dusk Base) | 9.1:1 | AA ✓ |

All text-on-background combinations meet WCAG 2.1 AA minimums. The warm background is dark enough for high contrast without being pure black (which can cause halation on OLED).

**Color Blindness Considerations:**

- **Protanopia (red-blind):** Amber (`#FF9D2E`) and coral (`#FF6B4A`) may appear similar. **Mitigation:** Active states use **shape + animation + glow**, not just color. The amber idle state is a slow pulse; the coral urgent state is a fast pulse. The companion orb changes **size** (idle 24px, listening 48px) in addition to color. The file manager uses **icon shape** (folder, document, image) in addition to color.

- **Deuteranopia (green-blind):** Success mint (`#00D9A5`) and amber may be challenging. **Mitigation:** Success states use **checkmarks, check sounds, and positive animations** (scale-up). The semantic meaning is reinforced through motion and iconography.

- **Tritanopia (blue-blind):** Sunset violet (`#9D6BFF`) and rose gold (`#E07A8A`) may appear similar. **Mitigation:** The AI thinking state (violet) uses **particle animation**; the speaking state (rose gold) uses **waveform expansion**. The states are visually distinct through motion.

- **Monochromacy:** All information is conveyed through **luminance contrast + shape + text + animation**. No critical state relies on color alone.

### 3.3 Glass and Glassmorphism Effects

Glassmorphism on warm backgrounds is **more effective than on cool backgrounds** for three reasons:

1. **Light Behavior:** Warm light creates natural chromatic aberration at glass edges. In the Sunset Warm palette, the glass edge gradients (`rgba(255,157,46,0.20)`) simulate **sunlight refracting through warm-tinted glass**. This is physically plausible — sunset light is amber, and glass would refract it accordingly. Cool blue glass edges feel artificial; warm amber edges feel **natural**.

2. **Depth Perception:** Warm colors advance; cool colors recede. A warm glass panel (`#3A2A22` at 60% opacity) feels **closer to the user** than a cool glass panel (`#1A1A3E`) because warm tones are perceptually forward. The OS gains **real spatial depth** without additional shadows.

3. **Content Visibility:** The warm tint of the glass (`#3A2A22`) is complementary to the warm background (`#140C09`). When content passes behind the glass, the warm filter makes it feel like **looking through cognac or sunset haze** — still visible, but softened. Cool glass creates a "dirty window" effect; warm glass creates a **romantic filter**.

**Implementation Note:** The glass shader should include:
- **Fresnel edge warm-up:** Edges at glancing angles get a stronger amber tint (`#FF9D2E` at 0.15 opacity)
- **Subsurface scattering:** Thin areas of glass (near edges, corners) show warm light bleed (`#FFCBA0` at 0.10 opacity)
- **Chromatic aberration:** Red-shifted refraction (`#FF6B4A`) on the left edge, amber (`#FF9D2E`) on the center, violet (`#9D6BFF`) on the right edge — a **sunset spectrum split**

### 3.4 Mood and Atmosphere

The Sunset Warm OS evokes a **specific emotional geography**:

> It is 7:30 PM in late summer. You are in a room with the windows open. The sun has just set, and the sky is a gradient of deep amber at the horizon to violet overhead. The room is lit by a single candle on the desk. You are working on something important, but the environment feels warm and safe. The AI companion is a small, friendly light that pulses nearby. When you ask it something, it brightens like a struck match. When it thinks, it becomes a violet spark. When it answers, it speaks in a warm, rose-colored voice. The file manager is a drawer of warm, colored stones. The terminal is a lantern-lit workshop. The notifications are whispered messages from a helpful friend. The entire OS is not a tool — it is a **companionable space**.

This is not "productive software." This is **habitable software**.

---

## 4. Theme Variants

### 4.1 Light Variant — "Sunrise Warm"

The light variant is not a simple inversion. It is a **sunrise to sunset duality** — the OS wakes up bright and energetic, and winds down warm and intimate.

| Role | Dark (Sunset) | Light (Sunrise) | Rationale |
|------|---------------|-----------------|-----------|
| Deep Background | `#0D0705` | `#FFF8F5` | Warm cream, not cold white |
| Primary BG | `#140C09` | `#FFEDE6` | Blush white — the color of morning light |
| Surface | `#1E1410` | `#FFE4D8` | Warm peach surface |
| Elevated | `#2A1E18` | `#FFD5C4` | Lighter warm peach |
| Glass | `#3A2A22` | `rgba(255, 200, 180, 0.55)` | Warm-tinted frosted glass |
| Primary Accent | `#FF9D2E` | `#E85D00` | Deeper, more saturated orange for light contrast |
| Coral | `#FF6B4A` | `#D94A2B` | Deeper coral for visibility |
| Rose Gold | `#E07A8A` | `#C45A6A` | Deeper rose for light bg |
| Peach | `#FFCBA0` | `#FF9D6B` | Becomes a mid-tone, not a highlight |
| Violet | `#9D6BFF` | `#7A4DDB` | Deeper violet for contrast |
| Text Primary | `#FFF5F0` | `#2A1A12` | Warm dark brown, not black |
| Text Secondary | `#D9C8BD` | `#5C4A40` | Warm medium brown |
| Text Muted | `#8C7A70` | `#9C8A80` | Warm gray-brown |
| Text Inverse | `#140C09` | `#FFF5F0` | Warm white on dark elements |
| Success | `#00D9A5` | `#00B386` | Deeper mint for light bg |
| Warning | `#FFB800` | `#CC9200` | Deeper gold |
| Error | `#FF4757` | `#CC2A3A` | Deeper red |
| Info | `#5CA8FF` | `#2A7AE0` | Deeper blue |

**Light Variant Visual:** The Sunrise OS is bright, energetic, and clear. The background is a warm cream — like fresh parchment. The accents are deeper and more saturated to maintain visibility. The glass effect becomes a **frosted peach window** rather than a cognac glass. The overall mood is **morning productivity** — optimistic, clear, warm.

**Light Terminal:**
- Background: `#FFF8F5` (warm cream)
- Prompt: `#E85D00` (deep orange)
- Text: `#2A1A12` (warm dark brown)
- Error: `#D94A2B` (deep coral)
- Success: `#00B386` (deep mint)
- Selection: `rgba(232, 93, 0, 0.15)` (orange tint)

### 4.2 OLED Pure-Black Variant — "Midnight Embers"

For OLED displays, the OS can shift to a **pure-black + ember accent** mode that maximizes power efficiency while preserving the warm identity.

| Role | Standard | OLED Variant | Rationale |
|------|----------|--------------|-----------|
| Deep Background | `#0D0705` | `#000000` | True black for OLED power savings |
| Primary BG | `#140C09` | `#050302` | Near-black with warm whisper |
| Surface | `#1E1410` | `#0A0604` | Slightly lifted for OLED (prevent black crush) |
| Elevated | `#2A1E18` | `#120C08` | Just enough to separate from background |
| Glass | `#3A2A22` | `rgba(20, 12, 8, 0.70)` | Darker glass |
| Primary Accent | `#FF9D2E` | `#FF9D2E` (same, but brighter) | Unchanged — amber pops more on black |
| Glow Multiplier | 1.0x | 1.3x | Stronger glow on OLED for visibility |
| Text Primary | `#FFF5F0` | `#FFF8F5` | Slightly brighter white for OLED contrast |
| Text Secondary | `#D9C8BD` | `#E5D4C9` | Brighter for OLED readability |
| All other accents | Same hex | Same hex | The palette is already dark-friendly |

**OLED Visual:** The OS becomes a **night sky with ember sparks**. The true black background makes the amber accents feel like **campfire light in absolute darkness**. The glow effects are intensified. The glass panels are more transparent. The overall effect is **intimate and cinematic**.

### 4.3 Time-of-Day Shifts

The OS can dynamically shift its palette based on time, creating a **sun-cycle experience**:

```
Dawn (5:00–8:00):   Sunrise Light theme active
                    Background: #FFF8F5 → #FFEDE6 gradient
                    Accent: #E85D00 (deep orange, sunrise)
                    Mood: Energetic, fresh, optimistic

Morning (8:00–12:00): Sunrise Light theme with brightening
                    Background: #FFEDE6 solid
                    Accent: #FF9D2E (amber, full sun)
                    Mood: Productive, clear, warm

Afternoon (12:00–17:00): Neutral warm
                    Background: #FFEDE6 → #FFE8DF (slightly deeper)
                    Accent: #FF9D2E (amber, sustained)
                    Mood: Stable, focused, comfortable

Golden Hour (17:00–19:00): Sunset Warm theme begins transition
                    Background: #FFEDE6 → #140C09 (60s transition)
                    Accent: #FF9D2E → #FF6B4A (amber to coral)
                    Mood: Winding down, creative, reflective

Evening (19:00–22:00): Sunset Warm theme fully active
                    Background: #140C09
                    Accent: #FF9D2E (amber, evening light)
                    Mood: Intimate, companionable, warm

Night (22:00–5:00): Midnight Embers (OLED variant)
                    Background: #000000 or #050302
                    Accent: #FF9D2E with 1.3x glow
                    Mood: Restful, minimal, firelight
```

**Transition Behavior:**
- All transitions occur over **60 seconds** — no abrupt changes
- The background shader interpolates its base color
- UI element tints shift via HSL interpolation
- The companion orb's color shifts with the time (dawn = orange, night = amber with stronger glow)
- Glow intensities adjust automatically (brighter at night for visibility)
- Text brightness adjusts to maintain contrast throughout the transition

---

## 5. Implementation Notes for Developers

### 5.1 Color Token Structure

```rust
// Proposed Rust token structure for theme system
pub struct SunsetWarmTheme {
    pub bg: BackgroundLayer,
    pub accent: AccentSpectrum,
    pub semantic: SemanticColors,
    pub text: TextColors,
    pub glow: GlowValues,
}

pub struct BackgroundLayer {
    pub deep: Color,      // #0D0705
    pub base: Color,      // #140C09
    pub surface: Color,   // #1E1410
    pub elevated: Color,  // #2A1E18
    pub glass: Color,     // #3A2A22
}

pub struct AccentSpectrum {
    pub primary: Color,   // #FF9D2E
    pub secondary: Color, // #FF6B4A
    pub tertiary: Color,  // #E07A8A
    pub quaternary: Color,// #FFCBA0
    pub quinary: Color,   // #9D6BFF
    pub structural: Color,// #B85C38
}
```

### 5.2 Shader Modifications

The `ambient.wgsl` shader needs new uniform inputs for the Sunset Warm palette:

```wgsl
struct SunsetWarmParams {
    base_color: vec3<f32>,      // #140C09 as normalized RGB
    ribbon_color_1: vec3<f32>,  // #FF9D2E
    ribbon_color_2: vec3<f32>,  // #FF6B4A
    ribbon_color_3: vec3<f32>,  // #9D6BFF
    particle_color: vec3<f32>,   // #E07A8A
    glow_intensity: f32,        // 1.0 default, 1.3 for OLED
    time_of_day: f32,           // 0.0=dawn, 0.5=evening, 1.0=night
};
```

### 5.3 Accessibility Overrides

Users can override the dynamic palette with:
- **High Contrast:** All text becomes `#FFFFFF` or `#000000`, all backgrounds become `#000000` or `#FFFFFF`, accents become pure `#FF9D2E` only
- **Reduced Color:** All accents become `#FF9D2E` (monochromatic amber), removing multi-color complexity
- **Color Blind Mode:** Companion orb states use distinct shapes (circle, square, triangle, star) in addition to color

---

## 6. Summary

The Sunset Warm direction transforms AuraOS from a **cool, clinical AI tool** into a **warm, companionable intelligent space**. The palette is bold and colorful — 6 accent colors, 4 semantic colors, 4 text colors, 4 glow variants, and component-specific color assignments across 10 major OS components. Every pixel has a color decision behind it.

This is not "dark mode with orange accents." This is a **complete thermal and emotional redesign** of the operating system. The OS breathes with warm light. The AI companion glows like a candle. The notifications whisper in amber and coral. The file manager is a rainbow of warm stones. The terminal is a lantern-lit workshop. The widgets are jewels of sunset glass.

**The user asked for MORE COLOR. This is more color.**

---

*End of Sunset Warm Color Direction Document*
