# AuraOS Design System 2.0
## "Liquid Intelligence" — The AI-Native Desktop Experience

> **Version:** 2.0  
> **Date:** July 2026  
> **Status:** Specification for Implementation  
> **Owner:** AuraOS Design & Shell Team

---

## 1. Design Philosophy

### The Core Idea: "Liquid Intelligence"

AuraOS is not a desktop with AI features. It is an **intelligent environment** that happens to have a desktop. The interface should feel like working inside a living, thinking system — not operating a machine.

**Metaphor:** The OS is a luminous, fluid space. Your content floats in this space. The AI companion is a persistent presence — a glowing orb of light that responds, thinks, and acts. Everything moves with purpose. Nothing is static.

### Three Design Principles

1. **Ambient Intelligence** — The interface adapts to context, time, task, and mood. It is never the same twice, yet always familiar.
2. **Tangible Fluidity** — Surfaces feel like liquid glass. They bend light, respond to motion, and flow into place. Physical without being skeuomorphic.
3. **Purposeful Motion** — Every animation explains something. Movement = meaning. Stillness = completion.

### What We Learned From the UbuntuOS Screenshot

The screenshot you shared shows several elements we want to elevate:

| Element | UbuntuOS Approach | AuraOS Elevation |
|---------|------------------|-----------------|
| Background | Static flowing gradients | **Living shader** — reacts to time, music, AI state, user mood |
| Sidebar | Fixed dark panel with icons | **Floating glass rail** — context-aware, collapsible, glows on proximity |
| Terminal | Basic window with borders | **Liquid glass card** — no borders, subtle refraction, content glows |
| Status Bar | Standard top bar | **Ambient strip** — dissolves when not needed, reappears on gesture |
| Icons | Flat line icons | **Luminous glyphs** — subtle inner glow, respond to hover with physics |
| Overall | Web-based static | **GPU-native spatial** — true depth, real-time light, 3D layering |

---

## 2. Visual Language

### 2.1 The "Nebula 2.0" Color System

Building on our existing Nebula theme, we introduce **dynamic color fields** that shift based on:
- Time of day (dawn → day → dusk → night palettes)
- AI companion state (idle cyan → listening amber → thinking violet → acting emerald)
- User context (work = cool blues, creative = warm magentas, focus = desaturated)

#### Core Palette

```
Background Layering (darkest to lightest):
  Deep Space    #060614  (pure background, OLED optimal)
  Nebula Base   #0A0A1E  (primary desktop)
  Void Surface  #12122C  (card backgrounds)
  Glass Base    #1A1A3E  (elevated surfaces, 60% opacity)
  Glass Tint    #FFFFFF  (frosted overlay, 5% opacity)

Accent Spectrum (shifts with context):
  Cyan          #00D2FF  (default / idle)
  Amber         #FFB800  (listening / voice)
  Violet        #B04CFF  (thinking / AI processing)
  Emerald       #00E676  (acting / success)
  Rose          #FF5E8A  (urgent / notification)

Text Hierarchy:
  Primary       #F0F0FF  (headings, 90% opacity)
  Secondary     #B4B4D2  (body, 70% opacity)
  Muted         #64648C  (captions, 45% opacity)
  Inverse       #060614  (on light surfaces)
```

#### Dynamic Accents

The accent color is not fixed. It flows through a **perceptually uniform color space** based on:

```rust
// Pseudocode for accent interpolation
fn accent_color(context: Context) -> Color {
    let base = match context.companion_state {
        Idle => hsl(190, 100%, 50%),      // Cyan
        Listening => hsl(45, 100%, 55%),   // Amber
        Thinking => hsl(270, 100%, 65%), // Violet
        Acting => hsl(150, 100%, 50%),    // Emerald
    };
    
    // Subtle time-of-day modulation
    let hour = context.time.hour();
    let time_shift = sin(hour * π / 12) * 10°; // ±10° hue shift
    
    // User preference override
    base.hue += context.user.accent_hue_bias;
    base.hue += time_shift;
    base
}
```

### 2.2 Typography: "Aura Sans"

We introduce a custom variable typeface optimized for:
- **Legibility at small sizes** (status text, metadata)
- **Expressiveness at large sizes** (companion responses, headings)
- **AI-generated text rendering** (dynamic weight adjustment based on importance)

| Role | Size | Weight | Usage |
|------|------|--------|-------|
| Display | 48px | 300 (Light) | Companion welcome messages, empty states |
| Heading | 24px | 500 (Medium) | Window titles, section headers |
| Body | 15px | 400 (Regular) | Content, descriptions |
| Caption | 13px | 450 | Metadata, timestamps, labels |
| Micro | 11px | 500 | Status bar, technical readouts |

**Kinetic Typography:** Text subtly shifts weight when the companion is speaking — words gain weight as they are vocalized, creating a "ripple" effect across sentences.

### 2.3 Spacing & Radii

AuraOS uses **8px base grid** with **golden ratio multipliers**:

```
xs: 4px   (half-step)
sm: 8px   (base)
md: 13px  (base × φ ≈ 1.618)
lg: 21px  (base × φ²)
xl: 34px  (base × φ³)
2xl: 55px (base × φ⁴)
```

Radii follow the same system but with **contextual adaptation**:
- **Small surfaces** (buttons, tags): 8px
- **Medium surfaces** (cards, dialogs): 16px
- **Large surfaces** (windows, panels): 24px
- **Ambient elements** (command bar, companion orb): 999px (full)

**Innovation:** Surfaces have **variable border radius** — they subtly round more when hovered or focused, creating a "breathing" effect.

### 2.4 Shadows & Glow

AuraOS uses **three shadow systems** simultaneously:

1. **Ambient Shadow** — Creates spatial depth (how high an element floats)
2. **Glow Shadow** — Accent-colored luminous halo (companion state, focus)
3. **Content Glow** — Inner light bleed from content onto surface edges

```
// Elevation system (shadow depth = height in Z-space)
Level 0: 0px 0px 0px rgba(0,0,0,0)        — Background
Level 1: 0px 2px 8px rgba(0,0,0,0.3)       — Cards at rest
Level 2: 0px 8px 24px rgba(0,0,0,0.4)      — Elevated cards
Level 3: 0px 16px 48px rgba(0,0,0,0.5)     — Floating panels
Level 4: 0px 24px 80px rgba(0,0,0,0.6)     — Modals, overlays

// Glow system (colored halos)
Idle Glow:     0px 0px 20px rgba(0,210,255,0.15)
Active Glow:   0px 0px 40px rgba(0,210,255,0.30)
Pulse Glow:    0px 0px 60px rgba(0,210,255,0.45)  (animated)
```

---

## 3. The Desktop Composition

### 3.1 Layer Architecture (Z-Space)

The desktop is organized in **depth layers**, not just 2D stacking:

```
Z-Index | Layer | Contents | Blur | Interaction
--------|-------|----------|------|------------
-100    | Deep Background | Animated shader, flowing gradients | 0 | None
-50     | Content Layer | Wallpapers, widgets, desktop files | 0 | Click through
-20     | Ambient Layer | Particle effects, subtle glow trails | 0 | Decorative
0       | Base Layer | App windows, cards, content | 0 | Primary
+20     | Glass Layer | Floating panels, rail, command bar | 20-40px | Hover/click
+50     | Overlay Layer | Notifications, toasts, companion | 0 | Interrupt
+100    | Focus Layer | Modals, dialogs, fullscreen | 40-60px | Exclusive
```

### 3.2 The "Deep Field" Background

Replacing the current static gradient blobs with a **procedural, emotionally responsive background**:

**Core Effect:** Flowing, luminous ribbons of color that weave through deep space. Like aurora borealis mixed with flowing silk — organic, never repeating, subtly reactive.

**Shader Features:**
1. **Flow Fields** — Noise-driven particle trails that flow like liquid light
2. **Reaction Diffusion** — Subtle organic patterns that evolve slowly (Turing patterns)
3. **Audio Reactivity** — When music plays, the flowing ribbons pulse to frequencies
4. **Companion State** — Colors shift dramatically when the AI is active
5. **Mouse Influence** — Cursor creates gentle ripples in the flow (like touching water)
6. **Time Evolution** — The palette slowly shifts through the day

**Implementation Note:** This is a single fullscreen WGSL shader, updated at 60fps. The current `ambient.wgsl` should be evolved into this new system.

### 3.3 The "Glass Rail" (Sidebar Evolution)

Replacing the fixed sidebar with a **context-aware, floating glass rail**:

**Position:** Left edge, 64px wide, floating 8px from screen edge
**Behavior:** 
- At rest: Semi-transparent, icons only, subtle glow
- On hover: Expands to 200px, reveals labels, full glass effect activates
- On focus: Full width with content preview
- Auto-hide: Slides away when not used for 30s (configurable)

**Visual Treatment:**
- No solid border — edge is defined by the **background blur gradient**
- Icons are **luminous glyphs** (2px inner stroke, subtle glow on hover)
- Active app has a **glowing indicator dot** (pulses gently)
- Background: `backdrop-filter: blur(40px)` + `bg: rgba(10, 10, 30, 0.6)`

**Content:**
- Top: Aura logo (companion access point)
- Middle: Favorite apps (user-pinned, AI-suggested)
- Bottom: System status (network, battery, notifications)

**Innovation:** The rail reorders itself based on **usage prediction**. The AI predicts which apps you'll need next and floats them to the top with a subtle glow preview.

### 3.4 The "Command Bar" (Evolved)

The existing command bar gets a major upgrade:

**Position:** Bottom center, floating, not docked
**Shape:** Capsule (full border-radius), expands when active
**States:**

```
At Rest:
  - Width: 400px
  - Height: 48px
  - Opacity: 60%
  - Content: "Ask Aura or type a command..." (fades in/out)
  - Subtle inner glow pulse

Active (typing):
  - Width: 600px (smooth spring animation)
  - Opacity: 95%
  - Background: Full glass with chromatic edge refraction
  - Content: Live text with kinetic weight
  - Suggestions appear above (floating cards)

Voice Active:
  - Width: 200px (shrinks to orb)
  - Visual: Waveform visualization replaces text
  - Color: Amber glow during listening
  - Companion orb detaches and floats above
```

**Innovation:** The command bar is not just a search box. It is the **conversation surface**. When you type, the bar expands upward into a "chat stream" — previous messages float above as translucent cards, creating a vertical conversation timeline that fades into the background.

### 3.5 The "Companion Orb" (Evolved)

The AI companion is no longer a tiny dot. It is a **presence**:

**States:**

```
Idle:
  - Small: 24px diameter, gentle cyan glow pulse
  - Position: Near command bar or bottom-right corner
  - Behavior: Slowly orbits, reacts to mouse proximity

Listening:
  - Expands: 48px diameter, bright amber
  - Visual: Concentric rings expand outward (sonar effect)
  - Audio: Waveform visualization wrapped around orb

Thinking:
  - Morphs: 36px diameter, violet, internal churning light
  - Visual: Particles orbit rapidly, occasional "spark" flashes
  - Cursor: Changes to companion-themed spinner

Acting:
  - Compact: 32px diameter, emerald, rapid confident pulse
  - Visual: Checkmark or action icon briefly appears
  - Trail: Leaves a fading green arc as it moves

Speaking:
  - Large: 64px diameter, positioned near relevant content
  - Visual: Audio waveform emanates from center
  - Text: Companion responses appear as floating speech bubbles
```

**Innovation:** The orb is **detachable**. You can drag it to anywhere on screen. When you drag it to a window, it "attaches" and becomes a contextual assistant for that app. The orb leaves a **fading trail** as it moves — a visual history of where the AI has been.

### 3.6 App Windows: "Liquid Cards"

Replacing traditional window chrome with **liquid glass cards**:

**Chrome:**
- No title bar (use the top 32px as a grab area, only visible on hover)
- No visible borders — edge is defined by glass refraction
- Close/minimize/maximize: Appear as luminous dots on hover (top-right)
- Corner radius: 20px (larger than standard for friendlier feel)

**Content Area:**
- Background: `rgba(18, 18, 44, 0.85)` (semi-transparent dark)
- When content scrolls: Top/bottom get a subtle gradient fade
- When focused: Edge glow intensifies (accent color)

**Shadows:**
- At rest: Deep, soft shadow (floating 16px above background)
- Active: Brighter, tighter shadow with accent glow
- Dragging: Shadow deepens, slight tilt (3D perspective shift)

**Resize:**
- No visible resize handles
- Corner resize: Cursor changes, subtle glow on the corner being dragged
- Edge resize: The edge glows brighter, content subtly compresses/stretching

**Innovation:** Windows have **inertia**. When you drag and release, they glide to a stop with physics. When you minimize, they don't just shrink — they **flow** into the rail as a luminous streak. When you maximize, they expand with a **liquid ripple** effect.

### 3.7 Notifications: "Ambient Whispers"

Notifications don't pop up and block. They **whisper** from the edge:

**Behavior:**
- Slide in from top-right (or user's preferred corner)
- Small: 320px wide, 80px tall, glass card
- Don't steal focus — they appear in the "glass layer"
- Auto-dismiss after 5s (unless critical)
- Stacking: They stack with a slight offset and depth, creating a "deck"

**Critical Notifications:**
- Expand to full width of screen
- Background shifts to rose/red accent
- Companion orb rushes to the notification to draw attention
- Require explicit dismissal

**Innovation:** Notifications have **predictive urgency**. The AI analyzes the content and assigns a "disturbance score". Low scores = subtle edge glow. High scores = full companion intervention.

---

## 4. Animations & Motion

### 4.1 Animation Philosophy

Every motion in AuraOS follows the **"Three Whys":**
1. Why is this moving? (What information does it convey?)
2. Why this speed? (Does it feel urgent? Calm? Playful?)
3. Why this path? (Does the trajectory suggest the right metaphor?)

### 4.2 Timing System

```
Micro (0-150ms):   Button presses, toggles, icon state changes
Fast (150-300ms):  Hover states, focus transitions, small reveals
Normal (300-500ms): Window open/close, panel slides, card transitions
Slow (500-800ms):  Background transitions, theme shifts, major reveals
Ambient (1-5s):    Companion idle motion, background evolution
```

**Easing Functions:**
```
Standard:    cubic-bezier(0.4, 0.0, 0.2, 1)   — Smooth, confident
Spring:      cubic-bezier(0.34, 1.56, 0.64, 1) — Bouncy, playful
Glide:       cubic-bezier(0.0, 0.0, 0.2, 1)   — Elegant, frictionless
Snap:        cubic-bezier(0.4, 0.0, 1, 1)     — Fast, decisive
Liquid:      cubic-bezier(0.23, 1, 0.32, 1)   — Fluid, organic
```

### 4.3 Key Animations

**Window Open:**
1. Start: Scale 0.9, opacity 0, blur 20px
2. Middle: Scale 1.02, opacity 1, blur 0 (slight overshoot)
3. End: Scale 1.0, blur 0, gentle settle
4. Duration: 400ms, Liquid easing
5. Shadow: Starts invisible, fades in 200ms after open

**Window Close:**
1. Scale 0.95, opacity 0, blur 10px
2. Duration: 250ms, Fast easing
3. Different from open — closing should feel faster than opening

**Window Focus Switch:**
1. Old window: Accent glow fades, shadow softens, slight desaturation
2. New window: Accent glow intensifies, shadow sharpens, slight scale bump (1.01)
3. Duration: 200ms, simultaneous

**Companion Orb State Transition:**
1. Color shift: HSL interpolation over 300ms
2. Size change: Spring easing, 400ms
3. Glow: Fades old, fades new with 100ms overlap
4. Ring effects: Expands outward with fade

**Rail Expand/Collapse:**
1. Width: Spring animation, 400ms
2. Icon labels: Fade in with 50ms stagger per item
3. Background blur: Intensifies smoothly
4. Glow: Expands to fill new width

**Background Transition (Time of Day):**
1. Palette shifts over 60 seconds
2. No abrupt changes — like a sunset, it evolves
3. All UI elements subtly tint to match new palette

---

## 5. The AI-Native Interface Elements

### 5.1 Intent Cards

When you express an intent (voice or text), the response appears as a **floating intent card** — not a traditional dialog or notification:

**Structure:**
- Top: Intent icon (dynamic, based on action type)
- Middle: Summary text (what the AI understood)
- Bottom: Action buttons (Confirm, Modify, Cancel)
- Background: Accent-colored glow based on confidence level

**Behavior:**
- Appears near the command bar or companion orb
- Floats for 5s waiting for confirmation, then auto-executes if confidence > 90%
- If user is looking away (eye tracking), waits for attention
- Can be dragged and pinned to become a persistent widget

### 5.2 Contextual HUD

A **heads-up display** that appears when the AI is actively helping:

**Content:**
- Current task context ("Organizing your photos from Japan trip")
- Progress indicators (not bars — organic filling shapes)
- Recent AI actions (fading history trail)
- Suggested next actions (predictive, subtle)

**Position:** Top edge, full width, 48px tall
**Appearance:** Slides down when active, slides up when idle
**Style:** Ultra-minimal, text-only, no background (just subtle text shadow for readability)

### 5.3 Memory Trails

The AI's recent actions leave **visual trails** on the desktop:

- A faint, fading path shows where the companion orb has traveled
- Recently accessed files have a subtle **temporal glow** (brighter = more recent)
- AI-suggested actions appear as **ghosted previews** (50% opacity, you can "solidify" them by clicking)

**Privacy:** Trails fade completely after 5 minutes. User can clear instantly with "Hey Aura, clear my trails."

---

## 6. Input & Interaction

### 6.1 Multimodal Input Fusion

AuraOS is designed for **simultaneous multimodal input**:

| Input | Primary Use | Secondary Use |
|-------|-------------|---------------|
| Voice | Commands, questions, dictation | Companion personality expression |
| Keyboard | Text entry, shortcuts, precise navigation | Command bar shortcuts |
| Mouse/Touch | Selection, dragging, gestures | Hover preview, spatial navigation |
| Eye Tracking | Focus, selection, attention detection | Gaze-based scrolling |
| Gesture | Spatial commands, dismissals, approvals | Companion interaction |

**Fusion Example:**
- User says: "Show me my photos from Japan"
- AI shows gallery
- User looks at a specific photo (eye tracking selects)
- User says: "This one, print it"
- AI confirms: "Print 'temple_sunset.jpg' to default printer?"
- User nods (gesture) or clicks confirm
- AI: "Printing. I'll let you know when it's done."

### 6.2 Gesture Language

| Gesture | Action |
|---------|--------|
| Three-finger swipe up | Open overview (all windows) |
| Three-finger swipe down | Return to desktop |
| Three-finger pinch | Open app launcher (bento grid) |
| Two-finger swipe left/right | Switch between apps |
| Tap with three fingers | Summon companion |
| Draw "circle" | Refresh/redo |
| Draw "check" | Confirm/approve |
| Draw "X" | Cancel/dismiss |
| Hover + hold | Peek preview (Quick Look) |

### 6.3 Keyboard Shortcuts

AuraOS uses **predictive shortcuts** — the AI learns your patterns and suggests shortcuts you've used before:

| Shortcut | Action |
|----------|--------|
| `Super` (tap) | Open command bar |
| `Super` (hold) | Voice command (release to send) |
| `Super + Space` | Quick launcher |
| `Super + Tab` | Switch apps (spatial carousel) |
| `Super + N` | New window (context-aware: new file, new tab, etc.) |
| `Super + W` | Close window (liquid shrink animation) |
| `Super + M` | Minimize (flow to rail) |
| `Super + F` | Fullscreen (immersive mode, all chrome hides) |
| `Super + D` | Show desktop (windows spread in Z-space) |
| `Super + ?` | Show all shortcuts (contextual, based on current app) |

---

## 7. Widgets & Desktop Objects

### 7.1 The "Bento Grid" Widget System

Desktop widgets are organized in a **bento grid** — asymmetric, modular, responsive:

**Sizes:**
- Small (1×1): Clock, weather, status indicators
- Medium (2×1): Calendar, todo list, music player
- Large (2×2): Photo frame, map, document preview
- Wide (3×1): News ticker, stock prices, timeline

**Behavior:**
- Drag to rearrange, grid auto-snaps
- Resize by dragging corners (maintains aspect ratio lock)
- Long-press to configure (AI suggests configurations based on usage)
- Background: Glass cards with subtle glow
- Content: Live, updating in real-time

**Innovation:** Widgets can **merge** when dragged together. Two small widgets become one medium widget with combined functionality. They can also **split** when a large widget is pulled apart.

### 7.2 Floating Sticky Notes

Not traditional stickies — these are **AI-augmented thought bubbles**:

- Handwritten or typed (pen input supported)
- AI can read, summarize, and act on them
- "Remind me to call mom" → becomes a calendar event + notification
- Natural language: "Buy milk" → becomes a shopping list item + location reminder
- Visual: Semi-transparent, warm yellow tint, hand-drawn border

### 7.3 Smart Folders (DEFS Integration)

Files on the desktop aren't just icons. They are **semantic particles**:

- Visual: Glow intensity = relevance (AI-determined)
- Color: Tinted by file type (documents = blue, media = purple, code = green)
- Grouping: AI clusters related files automatically
- Preview: Hover to see AI-generated summary
- Actions: Right-click shows AI-suggested actions, not just file operations

---

## 8. Responsive Design

### 8.1 Form Factors

AuraOS adapts to the device and context:

| Form Factor | Layout | Key Differences |
|-------------|--------|-----------------|
| Desktop (24"+) | Full spatial, rail, multiple windows | Maximum depth, all chrome visible |
| Laptop (13-16") | Compact spatial, auto-hide rail, stacked windows | Reduced depth, rail collapses |
| Tablet (10-12") | Touch-optimized, gesture-heavy, split-screen | Larger touch targets, no hover states |
| Phone (6-7") | Stack-based, bottom sheet, voice-first | Companion orb always visible, voice primary |
| TV / Large Screen | 10-foot UI, focus-based navigation, large type | Simplified, high contrast |
| Headset (AR/VR) | Full spatial, hand tracking, gaze | 3D windows, true depth, companion as avatar |

### 8.2 Density Modes

| Mode | Use Case | Characteristics |
|------|----------|-----------------|
| Spacious | Creative work, relaxed browsing | Large gaps, big cards, maximum breathing room |
| Comfortable | Default, everyday work | Balanced spacing, standard density |
| Compact | Coding, data work, power user | Reduced spacing, smaller text, more content visible |
| Focus | Deep work, writing, reading | All chrome hidden, single window, minimal distractions |

---

## 9. Accessibility

### 9.1 Inclusive Design

AuraOS is designed for **every human**:

| Consideration | Implementation |
|---------------|----------------|
| **Color blindness** | All info conveyed by shape + text, not just color. Companion patterns use distinct shapes (circle, square, triangle, star) |
| **Low vision** | High contrast mode, large text mode, screen reader optimized, magnifier with smart follow |
| **Motor impairments** | Full voice control, eye tracking navigation, dwell clicking, switch control |
| **Cognitive load** | Simplified mode (reduces UI chrome), focus mode, AI can explain any UI element |
| **Deaf / HoH** | Visual companion states, captioning for all audio, vibration patterns for notifications |
| **Non-native speakers** | Real-time translation, simplified language mode, cultural adaptation |

### 9.2 AI-Powered Accessibility

- **Auto-captions**: Real-time captions for any audio, including system sounds
- **Audio description**: AI describes visual content for screen reader users
- **Cognitive assistant**: "What is this button?" → AI explains context and function
- **Simplification**: "Make this simpler" → AI rewrites complex UI into basic steps

---

## 10. Themes & Personalization

### 10.1 Built-in Themes

| Theme | Mood | Description |
|-------|------|-------------|
| **Nebula** (Default) | Focused, calm | Deep space with luminous cyan/purple accents. For work. |
| **Aurora** | Creative, warm | Northern lights palette — greens, magentas, warm glows. For creating. |
| **Obsidian** | Minimal, power | Pure black with mint accents. OLED-optimized. For power users. |
| **Solar** | Energetic, bright | Warm oranges and golds. For morning energy. |
| **Ocean** | Calm, flowing | Deep blues and teals with wave-like motion. For relaxation. |
| **Forge** | Industrial, focused | Steel grays with amber sparks. For coding and building. |
| **Garden** | Organic, natural | Greens and earth tones with leaf-like particles. For wellness. |

### 10.2 Dynamic Themes

Themes can be **time-based** or **mood-based**:

```
Time-based:
  - Morning: Solar theme, warm glow, energetic
  - Afternoon: Nebula theme, focused, cool
  - Evening: Aurora theme, creative, warm
  - Night: Obsidian theme, minimal, restful

Mood-based (AI-detected or user-selected):
  - Focused: Reduced motion, high contrast, minimal chrome
  - Creative: Full color, flowing backgrounds, inspiring
  - Relaxed: Soft colors, slow motion, nature sounds
  - Social: Bright, playful, notification-friendly
  - Tired: High contrast, large text, reduced blue light
```

### 10.3 User Customization

- **Accent color**: User can set a persistent hue bias
- **Background intensity**: Subtle to vibrant (slider)
- **Motion level**: None → Reduced → Full → Extra (for fun)
- **Companion personality**: Professional, Friendly, Playful, Minimal
- **Widget layout**: AI-generated layouts based on time and task, user can pin favorites

---

## 11. Sound Design

### 11.1 Audio Philosophy

AuraOS sound is **spatial, subtle, and meaningful**:

- **No generic dings**. Every sound has a purpose and a personality.
- **Spatial audio**: Sounds come from where the action happens (notification = top-right, error = center, companion = orb location)
- **Adaptive volume**: Quieter when user is focused, louder when attention is needed
- **Haptic feedback**: Where hardware supports it, every sound has a tactile counterpart

### 11.2 Sound Palette

| Event | Sound Character | Description |
|-------|----------------|-------------|
| Boot | Warm swell | Like a sunrise in sound — starts low, builds, settles |
| Window open | Soft "whoosh" | Air displacement, like opening a curtain |
| Window close | Gentle "sip" | Air being drawn in, like a vacuum seal |
| Notification | Glass chime | Crystal resonance, varies pitch by urgency |
| Error | Dissonant wobble | Unpleasant but not alarming — "that didn't work" |
| Success | Harmonic ping | Clean, satisfying, like a tuning fork |
| Companion wake | Ethereal hum | Like a voice clearing its throat — gentle, inviting |
| Companion speak | Soft breath | Subtle inhale before speech, humanizing |
| Typing | Subtle click | Mechanical keyboard feel, spatial per key |
| Click | Soft tap | Like tapping glass — confirms without being loud |

---

## 12. Implementation Roadmap

### Phase 1: Foundation (Weeks 1-2)
- [ ] Update `ambient.wgsl` to new "Deep Field" shader
- [ ] Implement variable border-radius system in `shapes.wgsl`
- [ ] Expand theme system to support dynamic accent colors
- [ ] Add kinetic typography to text renderer
- [ ] Implement the expanded glass rail (animated expand/collapse)

### Phase 2: Core Experience (Weeks 3-4)
- [ ] Evolve command bar with conversation stream
- [ ] Redesign companion orb with all 5 states
- [ ] Implement window physics (inertia, liquid minimize)
- [ ] Add notification whisper system
- [ ] Implement the bento grid widget system

### Phase 3: Polish & Intelligence (Weeks 5-6)
- [ ] Add predictive rail reordering
- [ ] Implement intent cards
- [ ] Add contextual HUD
- [ ] Implement memory trails
- [ ] Add sound design system
- [ ] Accessibility audit and improvements

### Phase 4: Advanced (Weeks 7-8)
- [ ] Eye tracking integration
- [ ] Gesture recognition system
- [ ] AR/VR spatial mode prototype
- [ ] Dynamic theme transitions
- [ ] AI personality customization

---

## 13. Shader Specifications

### 13.1 The "Deep Field" Background Shader

This replaces the current `ambient.wgsl`. It is a single fullscreen fragment shader that runs at 60fps.

**Inputs:**
- `time`: Current time in seconds
- `resolution`: Screen dimensions
- `mouse`: Mouse position (normalized)
- `companion_state`: 0=idle, 1=listening, 2=thinking, 3=acting, 4=speaking
- `audio_spectrum`: 16-band frequency data (optional, for music reactivity)
- `mood_color`: HSL color for current theme
- `time_of_day`: 0-1 value (0=dawn, 0.25=noon, 0.5=dusk, 0.75=night)

**Key Techniques:**
1. **Flow Noise**: Curl noise for organic, divergence-free flow fields
2. **Reaction-Diffusion**: Slow-evolving Turing patterns for organic texture
3. **Particle Trails**: Thousands of particles advected by flow field, leaving luminous trails
4. **Chromatic Aberration**: Subtle color splitting at edges for "liquid glass" feel
5. **Volumetric Fog**: Depth-based fog for 3D feel in 2D space

**Performance Target:** < 2ms per frame on integrated GPU, < 0.5ms on dedicated GPU.

### 13.2 The "Liquid Glass" Surface Shader

For rendering glass panels with realistic refraction:

**Techniques:**
1. **Background blur**: Variable-radius Gaussian blur based on depth
2. **Refraction**: Chromatic aberration based on surface curvature
3. **Fresnel**: Edge brightening (glancing angle = more light)
4. **Subsurface scattering**: Light bleed through thin edges
5. **Caustics**: Subtle light concentration patterns

**Performance Target:** < 1ms per frame for all glass surfaces combined.

### 13.3 The "Companion Orb" Shader

A dedicated shader for the companion orb:

**States:**
- Each state has a unique shader program
- Transitions between states are shader-level interpolations
- Audio reactivity is real-time (waveform visualization)

**Techniques:**
1. **Signed distance fields** for perfect shape rendering
2. **Ray marching** for volumetric glow
3. **Particle systems** for "thinking" state
4. **Wave interference** for "listening" state

---

## 14. File Locations

| Design System File | Location |
|-------------------|----------|
| This specification | `docs/DESIGN_SYSTEM_2.md` |
| Theme definitions | `shell/themes/src/lib.rs` (update existing) |
| Background shader | `shell/aura-shell/src/shaders/ambient.wgsl` (replace) |
| Shape shader | `shell/aura-shell/src/shaders/shapes.wgsl` (update) |
| Orb shader | `shell/aura-shell/src/shaders/orb.wgsl` (new) |
| Glass shader | `shell/aura-shell/src/shaders/glass.wgsl` (new) |
| Renderer | `shell/aura-shell/src/renderer.rs` (major update) |
| Surface manager | `shell/aura-shell/src/surface.rs` (update) |
| Main shell | `shell/aura-shell/src/main.rs` (update) |

---

## 15. Success Metrics

How do we know the design is working?

| Metric | Target | How to Measure |
|--------|--------|--------------|
| **Visual coherence** | 90%+ user rating | Survey: "Does this feel like one consistent system?" |
| **Animation smoothness** | 60fps maintained | Frame time telemetry, < 16ms per frame |
| **Task completion time** | 20% faster than baseline | A/B test with current shell |
| **Companion engagement** | 5+ interactions/day | Telemetry (opt-in) |
| **Accessibility score** | WCAG 2.1 AA minimum | Automated + manual audit |
| **User delight** | 4.5/5 rating | NPS-style survey after 1 week of use |
| **Power efficiency** | < 5% battery impact | Power profiling on target hardware |

---

## 16. Design Principles (Reiterated)

1. **The OS is alive.** Nothing is static. Everything breathes, flows, responds.
2. **The AI is present.** The companion is not a feature. It is the interface.
3. **Depth is real.** Windows float. Glass refracts. Light behaves physically.
4. **Motion is meaning.** Every animation tells the user something.
5. **Less chrome, more content.** UI gets out of the way. Content is king.
6. **Accessibility is not optional.** Beauty must be usable by everyone.
7. **Personal, not generic.** The system adapts to you, not the other way around.
8. **Fun is functional.** Delight is not decoration. It is part of the experience.

---

*End of Design System 2.0 Specification*

**Next Step:** See `DESIGN_SYSTEM_2_IMPLEMENTATION.md` for technical implementation details, shader code, and integration guides.
