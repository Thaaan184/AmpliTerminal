---
version: "alpha"
name: "AmpliTerminal"
description: "Tactile dark studio rack and multitrack mixer design system grounded in neat.rebase.pro dark tonal discipline, vibeprompts.dev hardware control cues, and motion.dev spring interaction physics."
colors:
  canvas: "#08090B"
  surface: "#101114"
  elevated: "#17181C"
  recessed: "#1F2127"
  border: "#282A30"
  border-strong: "#3A3D46"
  ink: "#F4F4F5"
  ink-muted: "#A1A3AB"
  ink-subtle: "#8B8E98"
  primary: "#F59E0B"
  primary-hover: "#FBBF24"
  on-primary: "#08090B"
  action: "#F4F4F5"
  action-hover: "#E4E4E7"
  on-action: "#101114"
  signal-ok: "#34D399"
  signal-ok-bg: "#0F2920"
  signal-warn-bg: "#2C1F0A"
  signal-clip: "#F87171"
  signal-clip-bg: "#2D1417"
typography:
  display-amp:
    fontFamily: "-apple-system, BlinkMacSystemFont, 'Segoe UI Variable', 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "24px"
    fontWeight: "600"
  heading-module:
    fontFamily: "-apple-system, BlinkMacSystemFont, 'Segoe UI Variable', 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "15px"
    fontWeight: "600"
  heading-section:
    fontFamily: "-apple-system, BlinkMacSystemFont, 'Segoe UI Variable', 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "12px"
    fontWeight: "600"
  body-ui:
    fontFamily: "-apple-system, BlinkMacSystemFont, 'Segoe UI Variable', 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "13px"
    fontWeight: "400"
  label-control:
    fontFamily: "-apple-system, BlinkMacSystemFont, 'Segoe UI Variable', 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "11px"
    fontWeight: "500"
  mono-readout:
    fontFamily: "'Cascadia Mono', ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace"
    fontSize: "13px"
    fontWeight: "600"
  mono-micro:
    fontFamily: "'Cascadia Mono', ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace"
    fontSize: "11px"
    fontWeight: "500"
rounded:
  xs: "4px"
  sm: "6px"
  md: "10px"
  lg: "14px"
  pill: "9999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "16px"
  lg: "24px"
  xl: "32px"
components:
  app-shell:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    typography: "{typography.body-ui}"
    rounded: "{rounded.xs}"
    padding: "0px"
  status-topbar:
    backgroundColor: "{colors.elevated}"
    textColor: "{colors.ink}"
    borderColor: "{colors.border}"
    typography: "{typography.mono-micro}"
    rounded: "{rounded.xs}"
    padding: "8px 16px"
  rack-panel:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    borderColor: "{colors.border}"
    typography: "{typography.body-ui}"
    rounded: "{rounded.lg}"
    padding: "16px"
  drawer-panel:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    borderColor: "{colors.border-strong}"
    typography: "{typography.body-ui}"
    rounded: "{rounded.lg}"
    padding: "16px"
  stompbox-card:
    backgroundColor: "{colors.elevated}"
    textColor: "{colors.ink}"
    borderColor: "{colors.border}"
    typography: "{typography.heading-module}"
    rounded: "{rounded.md}"
    padding: "12px"
  stompbox-card-active:
    backgroundColor: "{colors.elevated}"
    textColor: "{colors.ink}"
    borderColor: "{colors.border-strong}"
    typography: "{typography.heading-module}"
    rounded: "{rounded.md}"
    padding: "12px"
  mixer-strip:
    backgroundColor: "{colors.elevated}"
    textColor: "{colors.ink-muted}"
    borderColor: "{colors.border}"
    typography: "{typography.label-control}"
    rounded: "{rounded.md}"
    padding: "12px 10px"
  segmented-track:
    backgroundColor: "{colors.recessed}"
    textColor: "{colors.ink-muted}"
    borderColor: "{colors.border}"
    typography: "{typography.label-control}"
    rounded: "{rounded.md}"
    padding: "3px"
  segmented-item:
    backgroundColor: "{colors.recessed}"
    textColor: "{colors.ink-muted}"
    typography: "{typography.label-control}"
    rounded: "{rounded.sm}"
    padding: "6px 12px"
  button-action:
    backgroundColor: "{colors.action}"
    textColor: "{colors.on-action}"
    typography: "{typography.body-ui}"
    rounded: "{rounded.sm}"
    padding: "8px 14px"
  button-action-hover:
    backgroundColor: "{colors.action-hover}"
    textColor: "{colors.on-action}"
    typography: "{typography.body-ui}"
    rounded: "{rounded.sm}"
    padding: "8px 14px"
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.body-ui}"
    rounded: "{rounded.sm}"
    padding: "8px 14px"
  button-primary-hover:
    backgroundColor: "{colors.primary-hover}"
    textColor: "{colors.on-primary}"
    typography: "{typography.body-ui}"
    rounded: "{rounded.sm}"
    padding: "8px 14px"
  button-secondary:
    backgroundColor: "{colors.elevated}"
    textColor: "{colors.ink}"
    borderColor: "{colors.border}"
    typography: "{typography.body-ui}"
    rounded: "{rounded.sm}"
    padding: "8px 12px"
  button-secondary-hover:
    backgroundColor: "{colors.recessed}"
    textColor: "{colors.ink}"
    borderColor: "{colors.border-strong}"
    typography: "{typography.body-ui}"
    rounded: "{rounded.sm}"
    padding: "8px 12px"
  footswitch-engaged:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.label-control}"
    rounded: "{rounded.sm}"
    padding: "8px 12px"
  input-field:
    backgroundColor: "{colors.recessed}"
    textColor: "{colors.ink}"
    borderColor: "{colors.border-strong}"
    typography: "{typography.body-ui}"
    rounded: "{rounded.sm}"
    padding: "8px 10px"
  telemetry-caption:
    backgroundColor: "{colors.elevated}"
    textColor: "{colors.ink-subtle}"
    typography: "{typography.mono-micro}"
    rounded: "{rounded.xs}"
    padding: "2px 6px"
  badge-exclusive:
    backgroundColor: "{colors.signal-ok-bg}"
    textColor: "{colors.signal-ok}"
    typography: "{typography.mono-micro}"
    rounded: "{rounded.pill}"
    padding: "4px 10px"
  badge-multiapp:
    backgroundColor: "{colors.signal-warn-bg}"
    textColor: "{colors.primary}"
    typography: "{typography.mono-micro}"
    rounded: "{rounded.pill}"
    padding: "4px 10px"
  badge-clip:
    backgroundColor: "{colors.signal-clip-bg}"
    textColor: "{colors.signal-clip}"
    typography: "{typography.mono-micro}"
    rounded: "{rounded.pill}"
    padding: "4px 10px"
  button-rec-armed:
    backgroundColor: "{colors.signal-clip-bg}"
    textColor: "{colors.signal-clip}"
    borderColor: "{colors.signal-clip}"
    typography: "{typography.mono-micro}"
    rounded: "{rounded.sm}"
    padding: "8px 12px"
---

# AmpliTerminal

## Overview

AmpliTerminal is a native Windows desktop guitar amp simulator and multitrack mixer built on a Rust real-time audio engine and a Tauri WebView2 interface.

Design Read: Operate-mode desktop audio workstation for guitarists playing hands-on-instrument, in a restrained dark studio-rack visual language, dial `ENERGY 2 / RHYTHM 2 / MOTION 2`.

Physical scene: A guitarist sits at a dimly lit desk with their left hand on the fretboard and right hand holding a pick, glancing between chord sheets and the monitor. Dark matte tonal surfaces eliminate screen glare while preserving crisp high-contrast readouts for signal chain order, gain values, tuning cents, and real-time latency telemetry.

Reference provenance:
- Surface tonal ladder, hairline borders, crisp text contrast, and native system font discipline are grounded directly in `neat.rebase.pro` (Dark Mode).
- Token structure, YAML frontmatter schema, and linter-compliant section ordering follow `design.dev/ai/design-md-generator/` (`@google/design.md`).
- Hardware control anatomy (recessed segmented switches, arm/kill toggles, high-contrast dial readouts, in-situ feedback) adapts patterns from `vibeprompts.dev`.
- UI micro-interaction spring physics and compositor-only performance rules follow `motion.dev/#lnl-library`.

## Colors

Use semantic role tokens (for example `{colors.elevated}`, `{colors.ink}`) rather than raw hex literals when authoring components. Every foreground/background pair below is computationally verified above WCAG AA (`5.42:1` to `18.12:1`).

Rationale (R-31): The palette inherits the exact stepped neutral dark surfaces from `neat.rebase.pro` (`#08090B`, `#101114`, `#17181C`) and uses a single warm tube-amp amber accent (`#F59E0B`) for engaged audio states so active guitar modules read instantly without generic blue-purple gradients. Emerald and red tokens exist strictly for physical audio telemetry (signal lock, clipping, recording arm), never as decorative colors.

- **canvas (`#08090B`)**: App viewport ground (`rgb(8, 9, 11)` from `neat.rebase.pro` Dark Mode).
- **surface (`#101114`)**: Primary workspace rack panels and slide-over drawers (`rgb(16, 17, 20)` from `neat.rebase.pro`).
- **elevated (`#17181C`)**: Top telemetry bar, stompbox enclosures, amp faceplate, and mixer strips (`rgb(23, 24, 28)` from `neat.rebase.pro`).
- **recessed (`#1F2127`)**: Recessed control wells, segmented tracks, slider channels, and text inputs.
- **border (`#282A30`)**: Structural `1px` hairline divider (solid equivalent of `rgba(255, 255, 255, 0.09)` over `#101114`).
- **border-strong (`#3A3D46`)**: Interactive hover/engaged border edge (solid equivalent of `rgba(255, 255, 255, 0.16)` over `#101114`).
- **ink (`#F4F4F5`)**: Primary text, active headings, and knob pointer ticks (`rgb(244, 244, 245)` from `neat.rebase.pro`; `16.14:1` on `elevated`).
- **ink-muted (`#A1A3AB`)**: Secondary labels, inactive tabs, and channel metadata (`7.05:1` on `elevated`).
- **ink-subtle (`#8B8E98`)**: Micro units (`ms`, `dBFS`, `Hz`) and scale ticks (`5.42:1` on `elevated`).
- **primary (`#F59E0B`)**: Single studio instrument accent for engaged stompboxes, active amp channel LED, focus rings, and Multi-App mode status (`8.26:1` on `elevated`).
- **primary-hover (`#FBBF24`)**: Hover state for amber-accented primary controls (`11.93:1` with `on-primary`).
- **on-primary (`#08090B`)**: Dark ink over `primary` fills (`9.28:1`).
- **action (`#F4F4F5`)**: High-contrast white utility CTA (Save Preset, Load IR, Add Line), matching `neat.rebase.pro` dark-mode primary action pills.
- **action-hover (`#E4E4E7`)**: Hover state for white utility CTAs (`14.88:1` with `on-action`).
- **on-action (`#101114`)**: Dark ink over white utility CTAs (`17.18:1`).
- **signal-ok (`#34D399`)**: Safe signal range, WASAPI Exclusive lock status, and in-tune indicator (`9.23:1` on `elevated`).
- **signal-ok-bg (`#0F2920`)**: Tinted chip background for Exclusive lock status (`8.04:1` with `signal-ok`).
- **signal-warn-bg (`#2C1F0A`)**: Tinted chip background for Multi-App Shared mode status (`7.48:1` with `primary`).
- **signal-clip (`#F87171`)**: Digital clipping (`0 dBFS`), XRun audio dropout alert, and active WAV recording arm (`6.41:1` on `elevated`).
- **signal-clip-bg (`#2D1417`)**: Tinted surface for Clip/XRun alert and armed WAV record button (`6.20:1` with `signal-clip`).

## Typography

Rationale (R-31): Native OS UI sans (`Segoe UI Variable` / system stack, mirroring `neat.rebase.pro` and `impeccable` Operate guidance) avoids font-load layout shift inside WebView2 and stays legible at compact studio density. Monospace is reserved strictly for numeric telemetry, DSP parameter readouts, and hardware identifiers, always paired with `font-variant-numeric: tabular-nums` so live millisecond and decibel numbers never jitter horizontally.

| Token | Font | Size | Weight |
|---|---|---|---|
| `display-amp` | System UI Sans | 24px | 600 |
| `heading-module` | System UI Sans | 15px | 600 |
| `heading-section` | System UI Sans | 12px | 600 |
| `body-ui` | System UI Sans | 13px | 400 |
| `label-control` | System UI Sans | 11px | 500 |
| `mono-readout` | Cascadia Mono / ui-monospace | 13px | 600 |
| `mono-micro` | Cascadia Mono / ui-monospace | 11px | 500 |

Scale rules:
- Use a fixed rem/px product scale (no fluid `clamp()` headings that jump across window resizes).
- Apply `letter-spacing: -0.025em` on `display-amp` and `0.06em` uppercase strictly on compact hardware panel section kickers (`heading-section`, `11px` to `12px`), never wide-tracked giant display caps.
- Set `font-variant-numeric: tabular-nums` on every numeric value (`ms`, `Hz`, `frames`, `dBFS`, `cents`, `%`, `BPM`, timecode).

## Layout

Spacing follows a strict `4px` base grid (`spacing.xs: 4px`, `spacing.sm: 8px`, `spacing.md: 16px`, `spacing.lg: 24px`, `spacing.xl: 32px`). Avoid arbitrary spacing values outside this scale.

Rationale (R-31): A guitarist playing live cannot hunt through nested menus or modal walls. The layout locks telemetry at the top, exposes the full guitar signal chain left-to-right in the main deck, and anchors the dynamic multi-line mixer directly accessible below or beside it without obscuring amp controls.

### Persistent Top Telemetry Bar

Fixed height `48px` at the top edge (`{colors.elevated}`, `1px solid {colors.border}` bottom hairline), always visible across every view:
- **Left**: App wordmark (`AmpliTerminal`) + compact `Start / Stop Audio` engine power toggle (shows `IDLE` on first run until started) + active Preset selector trigger (opens slide-over Preset / Cab IR drawer) + Quick Tuner toggle (`T`).
- **Center**: Audio Mode segmented switch (`WASAPI Exclusive` vs `Multi-App`) with live status badge (`badge-exclusive` or `badge-multiapp`) and honest real-time telemetry readouts: active **Master Clock** source (for example `CLK: Realtek 48 kHz`), Sample Rate & Buffer (`48 kHz / 144f`), estimated RTL (`ms`), CPU DSP load (`%`), and clickable Clip / XRun counter (resets on click; lights `badge-clip` only on actual clip or dropout).
- **Mode Switcher Honesty Helper**: Hovering, focusing, or toggling the Audio Mode switch surfaces a portal-anchored inline helper/tooltip (`role="tooltip"`, never clipped by bar overflow) explaining exact behavior:
  - `WASAPI Exclusive`: locks `Bus A` speaker and Guitar `Line In` for lowest latency (~8.5 to 9.5 ms honest RTL in `Tight 0.5x` ring, or ~10.5 to 11.5 ms in `Safe 1.0x` on Realtek ALC897 at 144f / 48 kHz); external apps cannot output to `Bus A` while locked (use the built-in Backing Track Player), while `USB Mic` and `Bus B` (Voicemeeter VAIO / VB-Cable) stay active in Shared Low-Latency for OBS/Discord. Any `SystemLoopback` strip targeting the locked `Bus A` endpoint pauses cleanly in place (`PAUSED (EXCL)`).
  - `Multi-App`: allows concurrent Windows audio on `Bus A` alongside `Bus B` routing and `SystemLoopback` strips (excluding active `Bus A`/`Bus B` endpoints to prevent digital feedback loops); explicitly warns that OEM Realtek drivers lock Shared buffers to 480f (10 ms/direction, ~25 to 35 ms RTL) unless switched to Microsoft inbox `hdaudio.sys` (~10.7 ms RTL) or routed via a low-period virtual bus.
- **Right**: Bus A (`Monitor`) and Bus B (`Stream`) output routing status indicators + one-click `REC WAV` arm/record control (`R`) + Audio Device Settings trigger (includes `Safety Ring: Tight 0.5x / Safe 1.0x` and re-openable `Direct Monitor Check`).

### Dual-Workspace Architecture (Rig + Dynamic Mixer)

Default desktop viewport (`>= 1024px` wide, `100vh` locked shell with zero outer page scroll):
- **Upper Deck (~58% height, `rack-panel`)**: Full 9-module guitar signal chain flowing strictly **left-to-right**:
  1. `Input Hi-Z & Gate`: Input gain, Line-In Bright EQ switch, Adaptive Noise Gate threshold, inline chromatic Tuner strip when toggled, plus a compact dismissible **Direct Monitor Check** hint warning the user to mute Realtek analog Line-In loopback in Windows Sound (`Speakers -> Levels -> Line In`) if raw clean guitar bleeds alongside the processed DSP signal (always re-accessible inside Audio Settings once dismissed).
  2. `Pre-Amp Stompboxes`: Compressor, Overdrive, and Distortion compact vertical pedals (`min-width: 112px` each).
  3. `Amp Head`: Primary focal block (`min-width: 288px`, `300px` to `340px` at wide widths) with Clean / Crunch / High-Gain selector, **Oversampling selector (`1x` / `2x` / `4x` minimum-phase IIR)**, and Gain, Bass, Mid, Treble, Presence, Master rotary knobs.
  4. `Cab IR`: Built-in / custom `.wav` IR selector, Hi-Cut / Lo-Cut, and zero-latency partitioned convolution status.
  5. `Post FX`: Chorus, Delay (with clickable `TAP` button / `D` tap tempo), and Reverb (`min-width: 112px` each).
- **1024px to 1440px Overflow & Hit-Target Discipline**:
  - At `>= 1440px`, all 9 modules render side-by-side in one row without scrolling.
  - At `1024px` to `1439px` (including `1280px`), `Amp Head` retains its full `min-width: 288px` focal footprint while the 9-module chain sits inside an internal horizontally scrollable rack rail (`overflow-x: auto`, `layoutScroll` on the Motion wrapper) paired with subtle edge scroll indicators and quick stage-jump tabs (`Input` / `Stomp` / `Amp` / `Cab` / `Post`). No module may compress below its minimum width (`112px` pedal, `288px` amp head) and no rotary knob hit target may shrink below `44px x 44px`.
- **Lower Deck (~42% height, collapsible or resizable split)**: **Dynamic Multi-Line Mixer** + compact **Backing Track Player** dock:
  - Fixed channel strips: `CH 1 Guitar`, `CH 2 Mic` (expandable inline vocal EQ/Gate/Comp popover), `CH 3 Backing Track` (load MP3/WAV/FLAC, play/pause, A-B loop, speed).
  - Dynamic lines: `+ Add Line` button spawns additional hardware input or system loopback strips (scrollable horizontally with `layoutScroll` when more than 5 strips exist).
  - Right-pinned Master Section: `Bus A (Monitor)` fader + `Bus B (Stream)` fader (with auto-detected virtual device selector such as Voicemeeter VAIO / VB-Cable) + `REC WAV` status and elapsed timecode.
- **Narrow Window (`< 1024px`)**: Switches cleanly between `Rig` (reusing the internal `overflow-x: auto` signal-chain rail with `layoutScroll`) and `Mixer` via a segmented deck switcher while keeping the Top Telemetry Bar and Master Mute/Rec accessible at all times, with zero outer horizontal overflow.

## Elevation & Depth

Hierarchy relies on **stepped near-black tonal surfaces** separated by `1px` hairline borders (`{colors.border}`), directly adopting `neat.rebase.pro`'s Dark Mode window layering:
- **Level 0 (Ground)**: `{colors.canvas}` (`#08090B`) for the outer window frame and gaps between decks.
- **Level 1 (Workspace Panel)**: `{colors.surface}` (`#101114`) with `1px solid {colors.border}` for the Signal Chain deck, Mixer deck, and slide-over Drawers.
- **Level 2 (Module / Card / Topbar)**: `{colors.elevated}` (`#17181C`) with `1px solid {colors.border}` for individual stompboxes, amp head, mixer strips, and the top bar.
- **Level 3 (Recessed Control Well)**: `{colors.recessed}` (`#1F2127`) for slider grooves, knob tracks, segmented switch wells, and input fields.
- **Overlay Elevation**: Slide-over Preset / Cab IR / Device Settings drawers sit on Level 1 (`{colors.surface}`) with `border-strong`, optional `backdrop-filter: blur(12px)` capped strictly to this single overlay surface (dose cap R-10), and a deep grounded drop shadow (`0 24px 48px -16px rgba(0, 0, 0, 0.85)`).
- **Zero Glow Spam**: Hardware LEDs are crisp solid `6px` to `8px` indicators (`signal-ok`, `primary`, `signal-clip`) paired with a text state label (`ON`, `BYPASS`, `CLIP`, `EXCL`). No blurred neon halos around cards, knobs, or buttons.

## Shapes

Corner radius encodes component hierarchy (R-11):
- `xs` (`4px`): Compact telemetry readout blocks and micro indicator chips.
- `sm` (`6px`): Tactile buttons, footswitches, segmented active tabs, inputs, and mixer fader caps.
- `md` (`10px`): Stompbox pedals, amp head module, mixer channel strips, and recessed segmented tracks.
- `lg` (`14px`): Major workspace decks (`rack-panel`) and slide-over drawers (`drawer-panel`).
- `pill` (`9999px`): Reserved strictly for status telemetry badges (`badge-exclusive`, `badge-multiapp`, `badge-clip`) and circular rotary knobs. Never turn regular buttons, cards, or inputs into pills.

## Components

Every interactive component MUST implement all applicable states: `default`, `hover`, `focus-visible` (`2px solid {colors.primary}`, `outline-offset: 2px`), `active`, `disabled` (`opacity: 0.45`, `cursor: not-allowed`), plus `empty`, `loading`, and `error` states on data views (Presets, Cab IR list, Audio Devices, Backing Track).

### `status-topbar`
- `backgroundColor`: `{colors.elevated}`
- `textColor`: `{colors.ink}`
- `borderColor`: `{colors.border}`
- `typography`: `{typography.mono-micro}`
- `rounded`: `{rounded.xs}`
- `padding`: `8px 16px`

### `rack-panel`
- `backgroundColor`: `{colors.surface}`
- `textColor`: `{colors.ink}`
- `borderColor`: `{colors.border}`
- `typography`: `{typography.body-ui}`
- `rounded`: `{rounded.lg}`
- `padding`: `16px`

### `stompbox-card` & `stompbox-card-active`
- `backgroundColor`: `{colors.elevated}`
- `textColor`: `{colors.ink}`
- `borderColor`: `{colors.border}` (bypassed) / `{colors.border-strong}` (engaged)
- `typography`: `{typography.heading-module}`
- `rounded`: `{rounded.md}`
- `padding`: `12px`
- Engaged state adds a `2px` top edge bar in `{colors.primary}` and lights the solid LED + `ON` label; bypassed state dims parameter controls to `0.55` opacity while keeping them editable.

### `mixer-strip`
- `backgroundColor`: `{colors.elevated}`
- `textColor`: `{colors.ink-muted}`
- `borderColor`: `{colors.border}`
- `typography`: `{typography.label-control}`
- `rounded`: `{rounded.md}`
- `padding`: `12px 10px`
- Includes: Input source selector, monospace **ASRC / Clock Sync** micro-indicator (`MASTER` on master-clock devices such as Realtek Line-In, or `ASRC OK` / `ASRC ±ppm` / `ASRC DRIFT` on non-master hardware like USB Mic and System Loopback, always paired with text rather than color alone), Mute (`M`), Solo (`S`), Bus A / Bus B routing toggles, vertical gain fader with numeric dB readout, and dedicated Canvas 2D stereo peak meter.

### `segmented-track` & `segmented-item`
- `backgroundColor`: `{colors.recessed}`
- `textColor`: `{colors.ink-muted}`
- `borderColor`: `{colors.border}`
- `typography`: `{typography.label-control}`
- `rounded`: `{rounded.md}` (track) / `{rounded.sm}` (item)
- `padding`: `3px` (track) / `6px 12px` (item)
- Active indicator slides smoothly via `motion/react` `layoutId` with `{colors.elevated}` fill, `1px solid {colors.border-strong}`, and `{colors.ink}` text.

### `button-action` & `button-action-hover`
- `backgroundColor`: `{colors.action}` / `{colors.action-hover}`
- `textColor`: `{colors.on-action}`
- `typography`: `{typography.body-ui}`
- `rounded`: `{rounded.sm}`
- `padding`: `8px 14px`

### `button-primary` & `button-primary-hover`
- `backgroundColor`: `{colors.primary}` / `{colors.primary-hover}`
- `textColor`: `{colors.on-primary}`
- `typography`: `{typography.body-ui}`
- `rounded`: `{rounded.sm}`
- `padding`: `8px 14px`

### `button-secondary` & `button-secondary-hover`
- `backgroundColor`: `{colors.elevated}` / `{colors.recessed}`
- `textColor`: `{colors.ink}`
- `borderColor`: `{colors.border}` / `{colors.border-strong}`
- `typography`: `{typography.body-ui}`
- `rounded`: `{rounded.sm}`
- `padding`: `8px 12px`

### `footswitch-engaged`
- `backgroundColor`: `{colors.primary}`
- `textColor`: `{colors.on-primary}`
- `typography`: `{typography.label-control}`
- `rounded`: `{rounded.sm}`
- `padding`: `8px 12px`

### `input-field`
- `backgroundColor`: `{colors.recessed}`
- `textColor`: `{colors.ink}`
- `borderColor`: `{colors.border-strong}`
- `typography`: `{typography.body-ui}`
- `rounded`: `{rounded.sm}`
- `padding`: `8px 10px`

### `telemetry-caption`, `badge-exclusive`, `badge-multiapp`, `badge-clip`, `button-rec-armed`
- `telemetry-caption`: `{colors.elevated}` bg, `{colors.ink-subtle}` text, `{typography.mono-micro}`, `2px 6px`.
- `badge-exclusive`: `{colors.signal-ok-bg}` bg, `{colors.signal-ok}` text, `{rounded.pill}`, `4px 10px`.
- `badge-multiapp`: `{colors.signal-warn-bg}` bg, `{colors.primary}` text, `{rounded.pill}`, `4px 10px`.
- `badge-clip`: `{colors.signal-clip-bg}` bg, `{colors.signal-clip}` text, `{rounded.pill}`, `4px 10px`.
- `button-rec-armed`: `{colors.signal-clip-bg}` bg, `{colors.signal-clip}` text, `1px solid {colors.signal-clip}`, `{rounded.sm}`, `8px 12px`.

### Tactile Hardware Controls (Guitarist Ergonomics)

- **Rotary Knob (`role="slider"`, keyboard accessible)**:
  - Minimum hit area `44px x 44px` (`cursor: ns-resize` during drag, `cursor: pointer` on hover).
  - **Vertical drag**: upward increases value, downward decreases value (`150px` full sweep).
  - **Fine-tune (`Shift + drag`)**: `5x` higher precision (`750px` equivalent sweep) for dialing subtle gain or EQ.
  - **Scroll wheel**: adjusts value in clean step increments (`Shift + wheel` for fine step).
  - **Double-click**: resets immediately to the parameter's factory default and flashes a brief in-situ numeric confirmation (`250ms`, inspired by `vibeprompts.dev`).
  - **Keyboard**: `ArrowUp`/`ArrowRight` step up, `ArrowDown`/`ArrowLeft` step down, `Home`/`End` min/max, `Enter`/`Delete` reset default; announces `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, `aria-valuetext`.
- **Channel Fader (`role="slider"`, `aria-orientation="vertical"`)**:
  - Vertical track with `0 dB` unity detent notch, supports vertical drag, `Shift + drag` fine-tune, wheel, and double-click snap to `0.0 dB` unity.
- **Footswitch Bypass Button (`<button type="button" aria-pressed>`)**:
  - Generous tactile target (minimum `44px` height, spanning bottom width of each stompbox card) so it can be clicked quickly between bars with minimal mouse precision.
  - Shows clear hardware state via mechanical press travel + solid LED dot + explicit text (`ON` / `BYPASS`) so status never relies on color alone.
- **Guitarist Keyboard Shortcuts (disabled while focus is inside `<input>`, `<textarea>`, `<select>`, or `[contenteditable]`)**:
  - `T`: Toggle Chromatic Tuner
  - `Space`: Play/Pause Backing Track
  - `M`: Toggle Mic Channel Mute
  - `R`: Arm/Start or Stop `REC WAV` recording
  - `D`: Tap Tempo for Delay (mirrors the clickable `TAP` button in the Delay module; averages the last 4 intervals and resets gaps over `2500ms`)
  - `1` to `5`: Switch Active Presets 1 to 5
  - `Escape`: Close active drawer/popover

### Motion Language (`motion/react`)

All UI motion uses `motion/react` (`motion.dev/#lnl-library`) with hardware-accelerated compositor-only properties (`transform`: `x`, `y`, `scale`, and `opacity`). Global `<MotionConfig reducedMotion="user">` disables non-essential motion automatically under `prefers-reduced-motion: reduce`.

| Interaction | Implementation (`motion/react`) | Physics / Timing |
|---|---|---|
| Footswitch Stompbox Bypass Click | `motion.button` with `whileTap={{ scale: 0.96, y: 1 }}`, `propagate={{ tap: false }}` | `{ type: "spring", stiffness: 600, damping: 32, mass: 0.8 }` (crisp mechanical snap, zero mushy overshoot) |
| Audio Mode Switch (`Exclusive` vs `Multi-App`) & Amp Channel Tabs | `<LayoutGroup>` + active pill `<motion.div layoutId="audio-mode-pill" />` | `{ type: "spring", visualDuration: 0.18, bounce: 0.08 }` (instant glide, redirects cleanly mid-flight) |
| Preset / Cab IR / Settings Slide-Over Drawer | `<AnimatePresence initial={false}>` animating `x` and `opacity` only | `{ type: "spring", visualDuration: 0.22, bounce: 0 }` (critically damped, zero overshoot) |
| Dynamic Mixer Strip Add / Remove (`+ Add Line`) | `<AnimatePresence mode="popLayout">` + `layout` on strip container with `layoutScroll` | `{ type: "spring", visualDuration: 0.2, bounce: 0 }` |
| Button / Control Hover & Press Feedback | `whileHover` + `whileTap={{ scale: 0.98 }}` + CSS border/background transition (`150ms`) | Only `transform` and `opacity` animated by Motion; never animate `boxShadow` or `width`/`height` |

### Real-Time Audio Metering Performance Boundary & Playwright Contract

Strict performance isolation between UI interaction motion and real-time audio telemetry:
- **Canvas 2D / Raw Transform Only**: Every 60fps real-time signal display (input/output VU & peak meters, stereo mixer strip meters, chromatic tuner needle, optional signal waveform) MUST render on an isolated `<canvas>` 2D context driven by `requestAnimationFrame` reading a lock-free telemetry snapshot from Rust (or single-element raw `transform: scaleY(...)` without React state updates).
- **Zero `motion.dev` or React Re-Render Loops on Meters**: Never bind audio RMS/peak levels to React `useState`, `motion.div` springs, or DOM layout properties. Audio callbacks remain 100% isolated on the Rust MMCSS `"Pro Audio"` thread, and WebView telemetry frames are throttled to `<= 60 Hz` with drop-if-busy semantics so UI rendering can never cause audio buffer underruns (XRuns).
- **Deterministic Playwright Telemetry Hooks**: Every Canvas 2D meter and tuner wrapper element MUST expose stable `data-testid` hooks and numeric DOM attributes updated imperatively via `ref.current.setAttribute(...)` inside the `requestAnimationFrame` loop (throttled to `<= 15 Hz`, zero React re-renders) so `playwright-cli` tests telemetry deterministically without pixel scraping:
  - **VU / Peak Meter Wrapper**: `data-testid="meter-<channel-id>"` (for example `meter-guitar`, `meter-mic`, `meter-bus-a`, `meter-bus-b`), `role="meter"`, `aria-valuemin="-60"`, `aria-valuemax="0"`, `aria-valuenow` (numeric dBFS), `data-peak-db`, `data-rms-db`, and `data-clipped` (`"true"` or `"false"`).
  - **Chromatic Tuner Wrapper**: `data-testid="tuner-display"`, `role="status"`, `aria-valuemin="-50"`, `aria-valuemax="50"`, `aria-valuenow` (numeric cents), `data-note` (for example `"E2"` or `"--"`), `data-cents`, and `data-freq-hz`.

## Do's and Don'ts

- Do keep the guitar signal chain strictly readable left-to-right from `Input Hi-Z` through `Post FX` so the guitarist never loses track of effect order.
- Do render every numeric audio readout (`ms`, `Hz`, `frames`, `dBFS`, `cents`) in monospace with `font-variant-numeric: tabular-nums`.
- Do support vertical drag, `Shift + drag` fine-tune, scroll wheel, double-click reset, and keyboard arrow control on every rotary knob and mixer fader.
- Do show honest, live telemetry in the top bar (actual audio mode, Master Clock source, sample rate, buffer frames, estimated RTL, real XRun/clip counts) plus ASRC sync indicators on non-master mixer strips, and display `--` or an explicit idle/disconnected state when the audio engine is stopped.
- Do surface honest inline mode-switch helpers (explaining Exclusive speaker lock vs Multi-App OEM Realtek latency and Bus B routing) and a dismissible Realtek direct-monitoring check hint inside Input Hi-Z / Audio Settings.
- Do expose deterministic `data-testid`, `aria-valuenow`, and `data-peak-db` / `data-cents` attributes on every Canvas 2D meter and tuner wrapper via imperative ref updates (zero React re-renders) for `playwright-cli` verification.
- Do pair every color-coded audio indicator (`signal-ok`, `primary`, `signal-clip`) with an explicit text label (`EXCL`, `SHARED`, `ON`, `BYPASS`, `CLIP`, `REC`) so states never rely on color alone.
- Do set `cursor: pointer` on every enabled interactive control, `cursor: not-allowed` on disabled controls, and a `2px solid {colors.primary}` `:focus-visible` ring on every focusable element.
- Do keep `motion/react` strictly for tactile UI clicks, segmented pills, and drawers using GPU-composited `transform` and `opacity` only, wrapped in `<MotionConfig reducedMotion="user">`.
- Do render all real-time VU meters, peak holds, and the chromatic tuner on Canvas 2D via `requestAnimationFrame` without React re-renders.
- Don't use `motion.dev`, React state loops, or CSS layout animations (`width`, `height`, `boxShadow`) for real-time audio meters, waveforms, or tuner needles.
- Don't add decorative purple-blue gradients, radial glowing orbs, blurred glass on every card, background blueprint grids, or pulsing ambient status dots.
- Don't use em dashes (`—`), AI marketing buzzwords, fake latency numbers, or dead buttons with no wired behavior.
- Don't hide core mixer controls (`Guitar`, `Mic`, `Backing Track`, `Bus A`, `Bus B`, `Rec WAV`) behind modal dialogs that block access while playing.
- Don't fabricate Preset, Cab IR, or Audio Device entries when none exist; display an informative empty state with the exact next action (for example `Load custom .wav IR`).
