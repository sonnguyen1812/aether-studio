# Aether Studio Design System

Visual language, tokens, typography, component patterns, focus states, motion, mobile behavior, and anti-AI-slop craft floor for the Aether Studio web frontend (`web/index.html`, `web/styles.css`, and `web/app.js`).

## 1. Concept: Oxidized Copper & Cyanotype (Dark) + Archive Paper (Light)

Aether Studio reads as a precision optical/bench instrument, not a SaaS marketing page.

- **Default dark theme — Oxidized Copper & Cyanotype**: deep oxidized ink and slate surfaces, warm copper accents for active controls and primary actions, cyanotype blue for equations/readouts/success states, sage for live status dots, and terracotta for warnings/recording/destructive actions.
- **Light theme — Archive Paper**: warm rag-paper neutrals (`data-theme="paper"` on `<html>` / `:root`), darker oxidized copper and cyanotype inks for legibility on light surfaces, toggled via the header theme button (`aria-pressed`) or the `T` shortcut.

## 2. Palette Tokens

All colors are CSS custom properties in `:root` (`web/styles.css`). The Archive Paper theme overrides the same token names under `:root[data-theme="paper"], html[data-theme="paper"]`, so components stay theme-agnostic.

### Dark theme (default)

| Token | Value | Role |
|---|---|---|
| `--ink` | `#111417` | Base page background, recessed inputs, slider tracks |
| `--stage` | `#0b0e11` | Simulation canvas stage background |
| `--surface` | `#161a1e` | Topbar, left/right rails, panels, dialogs |
| `--surface-2` | `#1c2126` | Buttons, selects, secondary surfaces, toasts |
| `--surface-hover` | `#242b32` | Hover state for interactive surfaces |
| `--line` | `#2a3138` | Hairline borders and dotted metric dividers |
| `--line-strong` | `#3c454f` | Input borders, slider tracks, scrollbar thumbs, dialog border |
| `--text` | `#ece7dc` | Primary parchment text |
| `--muted` | `#9aa4a0` | Secondary labels, descriptions, metadata |
| `--copper` | `#d18a45` | Primary accent, active indicators, focus ring |
| `--copper-dim` | `#9d6733` | Secondary accent, button hover borders, slider progress |
| `--copper-wash` | `rgba(209, 138, 69, 0.16)` | Active row/preset fill, retry/primary button wash |
| `--copper-glow` | `rgba(209, 138, 69, 0.38)` | Focus box-shadow halo |
| `--cyanotype` | `#6fb3c8` | Equation line, plot readouts, copied/success state |
| `--sage` | `#7fb685` | Credit/live status dot |
| `--terracotta` | `#cf6a5a` | Warning toasts, recording state, danger actions |

Dark selection highlight: `rgba(209, 138, 69, 0.35)` with `#fff` text.

### Archive Paper light theme (`[data-theme="paper"]`)

| Token | Value | Role |
|---|---|---|
| `--ink` | `#f2ede2` | Base page background, recessed inputs, slider tracks |
| `--stage` | `#f7f3ea` | Simulation canvas stage background, paper toasts/FPS badge |
| `--surface` | `#e8e1d3` | Topbar, rails, panels, dialogs |
| `--surface-2` | `#dfd6c6` | Buttons, selects, secondary surfaces |
| `--surface-hover` | `#d5cab8` | Hover state for interactive surfaces |
| `--line` | `#cfc6b6` | Hairline borders and dotted dividers |
| `--line-strong` | `#a89d89` | Input borders, slider tracks, scrollbar thumbs |
| `--text` | `#1d2226` | Primary dark ink text |
| `--muted` | `#5d6668` | Secondary labels, descriptions, metadata |
| `--copper` | `#9a561c` | Primary accent, active borders, focus ring |
| `--copper-dim` | `#7a4314` | Accent text on paper surfaces, hover borders |
| `--copper-wash` | `rgba(154, 86, 28, 0.14)` | Active row/preset fill, primary button wash |
| `--copper-glow` | `rgba(154, 86, 28, 0.30)` | Focus box-shadow halo |
| `--cyanotype` | `#226c82` | Equation line, plot readouts, success/copied accent |
| `--sage` | `#3f7a4c` | Credit/live status dot |
| `--terracotta` | `#a84533` | Warnings, recording state, danger actions |

Paper-specific overrides:
- Selection: `rgba(154, 86, 28, 0.22)` on `#1d2226`.
- Skip link: `--copper-dim` background with `--stage` text.
- Dialog scrim: `rgba(29, 34, 38, 0.38)` (dark default: `rgba(11, 14, 17, 0.84)`); lighter elevation shadows (`rgba(29, 34, 38, 0.14–0.16)`).
- Active/primary/copied button text uses `--copper-dim` or `#1a5768` (copied cyanotype) rather than light-theme pale tints, so contrast holds on paper.
- Form SVG data-URIs swap stroke color: select chevron `#5d6668`, checked checkbox stroke `#f7f3ea`.
- Plot canvas, credit readout, FPS badge, and toasts use `--stage` as their recessed/raised neutral fill.

## 3. Typography

All fonts are self-hosted under `web/fonts/` via `@font-face` with `font-display: swap`:

| Family | Stack token | Files | Weight/Style | Usage |
|---|---|---|---|---|
| Newsreader | `--font-display` | `newsreader-latin.woff2`, `newsreader-italic-latin.woff2` | 400–600, normal + italic | Brand wordmark (24px, `-0.02em`), dialog titles (20px, `-0.01em`) |
| IBM Plex Sans | `--font-sans` | `ibm-plex-sans-latin.woff2` | 400–600 | UI body, labels, buttons, descriptions, headings |
| IBM Plex Mono | `--font-mono` | `ibm-plex-mono-400-latin.woff2` | 400–500 | Equations, metric values, numeric readouts, kbd, status lines, timestamps |

Fallbacks: Georgia/serif (`--font-display`), Segoe UI/sans-serif (`--font-sans`), Consolas/monospace (`--font-mono`).

Rules:
- Base body: `13px`, `line-height: 1.45`, `-webkit-font-smoothing: antialiased`.
- Numeric readouts, metrics, FPS, control values, and timestamps use `font-variant-numeric: tabular-nums` to prevent jitter.
- Section/block headings: `11px`, uppercase, `letter-spacing: 0.08em`, `--muted`.
- Descriptions: `12px`, `line-height: 1.55`, `max-width: 68ch`.
- Inline `kbd`: `--font-mono`, `11px`, `1px solid var(--line-strong)` border, `--ink` fill, `--radius`.

## 4. Spacing, Hairlines & Radius

- **Radius**: `--radius: 2px` across buttons, inputs, panels, dialogs, toasts. No pill-shaped containers except circular dots, slider thumbs, and status indicators.
- **Hairlines**: `1px solid var(--line)` for structural separators; `1px dotted var(--line)` for metric rows, notebook items, and help lists; `1px solid var(--line-strong)` for input fields, `kbd`, and dialog frames.
- **Spacing scale**: 2, 4, 6, 8, 10, 12, 14, 16, 18, 20 px. Panel padding `12px 14px`; rail padding `8px 12px`; stage-column padding `12px` with `8px` gap.
- **Layout metrics**: Topbar `56px`; left rail `212px`; right rail `308px`; dialog max width `520px`, max height `min(80vh, 640px)`.
- **Responsive breakpoints**: `1020px` (compressed rails `168px`/`264px`), `760px` (stacked vertical layout, 44px touch targets, 16px search input).

## 5. Component Patterns

- **Topbar**: 56px bar with Newsreader brand + uppercase subtitle, simulation `<select>` with mono copper category readout, and right cluster: mobile rail toggles (`Simulations` / `Controls`, hidden on desktop), FPS badge, credit monitor with sage status dot, and transport icon buttons (step, primary play/pause, reset, fullscreen).
- **Left rail (Disciplines)**: Search field, grouped simulation list with category labels and hairline group separators, favorite star toggle (`aria-pressed`), and footer `kbd` shortcuts (hidden on mobile). Active row uses `--copper-wash` fill, warm border, and copper dot; hover uses subtle neutral wash (`rgba(236, 231, 220, 0.05)` dark / `rgba(29, 34, 38, 0.06)` paper).
- **Stage column & canvas**: Recessed `--ink` column with `.stage` frame (`--stage` fill, 1px `--line`, 2px radius, `8px` padding). Canvas is focusable (`tabindex="0"`, `role="img"`, `aria-label`) with crosshair cursor; `.loading-overlay` covers the stage in `--font-mono` while initializing.
- **Stage strip**: Equation in `--font-mono` `11.5px` `--cyanotype` (hidden when empty); inline metric pills in a wrap flex row (`gap: 6px 18px`) with sans `11px` muted keys and mono `11.5px` tabular-nums values.
- **Right rail blocks**: `.panel-block` and `.notebook-section` separated by `1px solid var(--line)` bottom borders; last child has no border. Preset buttons wrap in a flex list (`gap: 5px`).
- **Buttons, presets & actions**: `--surface-2` fill, `1px solid var(--line)`, `--radius`; hover uses `--surface-hover` and `--copper-dim` border; active presses `translateY(1px)`. Selected/active/primary variants use `--copper-wash` / `rgba(209, 138, 69, 0.18)` with `--copper` border. Copied state uses cyanotype wash (`rgba(111, 179, 200, 0.12)`) and `--cyanotype` border/text. Danger/clear state uses terracotta border (`rgba(207, 106, 90, 0.45)`) and terracotta hover wash.
- **Icon buttons**: `32px x 32px` desktop (`44px x 44px` mobile), centered grid; primary action uses `--copper-dim` border and `#f4d3b0` icon (paper: `--copper-dim`).
- **Sliders (`input[type="range"]`)**: `4px` track in `--ink` with `--line-strong` border; `14px` copper thumb with `2px` `--stage` ring and `1px` `--copper-dim` outer ring; hover expands `--copper-wash` ring; Firefox parity via `::-moz-range-progress` (`--copper-dim`).
- **Checkboxes & selects**: Custom-styled with inline SVG data-URI chevron/check; checked state fills `--copper` with `--ink` check stroke (paper: `--stage` stroke); hover shifts border to `--copper-dim`.
- **Telemetry & plot**: Header with muted metric name and mono `--cyanotype` value; `88px` plot canvas framed in `--ink` (`--stage` on paper); 2-column metrics grid with `1px dotted var(--line)` row dividers and `11px` mono tabular-nums values.
- **Lab Notebook**: Action bar (save/export copper-accented, import neutral/cyanotype hover, clear terracotta), mono `11px` status line (`--cyanotype` success, `--terracotta` warn/error), and snapshot rows with dotted dividers, `12px` sans titles, `11px` mono metadata, and compact `26px` inline action buttons (44px on mobile).
- **Dialogs & toasts**: Help dialog centered on an opaque scrim (`rgba(11, 14, 17, 0.84)` dark / `rgba(29, 34, 38, 0.38)` paper), `--surface` fill, `1px solid var(--line-strong)` border, `2px` radius, and `32px` close button (`44px` mobile); shortcut rows use dotted dividers and `kbd` chips. Toasts sit bottom-right (`16px`), `--surface-2` (paper `--stage`), `--copper-dim` border, with `--cyanotype` (success) or `--terracotta` (warn) border variants.
- **Recording state**: Active `#record-telemetry-btn` uses terracotta border/wash, a pulsing icon (`rec-pulse 1.4s`), and `.recording-indicator` mono label with terracotta dot.
- **Scrollbars**: `6px` wide, transparent track, `--line-strong` thumb (`--copper-dim` on hover), `scrollbar-width: thin`.

## 6. Focus States

- **Global `:focus-visible`**: `outline: 2px solid var(--copper); outline-offset: 2px;`.
- **Interactive buttons & rows** (`.icon-btn`, `.sim-item`, `.preset-btn`, `.rail-toggle`, `.fav-toggle`, `.action-btn`, notebook/export/help buttons, `#record-telemetry-btn`): `outline: 2px solid var(--copper); outline-offset: 2px; box-shadow: 0 0 0 3px var(--copper-wash);`.
- **Canvas**: `#sim-canvas:focus-visible` uses inset `outline-offset: -2px` so the ring stays inside the stage frame.
- **Search input**: `.rail-search input:focus-visible` removes native outline and uses `border-color: var(--copper)` + `box-shadow: 0 0 0 2px var(--copper-glow)`; `#sim-search:focus-visible` uses `2px solid var(--copper)` at `1px` offset.
- **Custom form controls** (`select`, `input[type="checkbox"]`): `outline: none`, `border-color: var(--copper)`, `box-shadow: 0 0 0 2px var(--copper-glow)`.
- **Slider thumb**: `outline: none` on the input; thumb ring becomes `0 0 0 2px var(--stage), 0 0 0 4px var(--copper)`.
- **Dialog container**: `.help-dialog:focus { outline: none; }` since focus lands programmatically on the dialog and interactive children carry their own rings.

## 7. Motion & Reduced Motion

- **Easing**: `--ease: cubic-bezier(0.22, 1, 0.36, 1)`.
- **Durations**:
  - Micro-interactions: `0.08s–0.14s` (background, border, color, active `translateY(1px)` press).
  - Slider thumb: `0.10s–0.12s`.
  - Stage entrance: `stage-in 0.45s` (`opacity 0 -> 1`, `translateY(4px) -> 0`).
  - Toasts: `0.18s` opacity/transform (`translateY(6px)` on leave).
  - Recording pulse: `rec-pulse 1.4s ease-in-out infinite` (`opacity 1 <-> 0.35`).
- **Reduced motion**: Under `@media (prefers-reduced-motion: reduce)`:
  - All `animation-duration` and `transition-duration` forced to `0.001ms`, `animation-iteration-count: 1`, `scroll-behavior: auto`.
  - `.stage` entrance animation, recording icon pulse, and `.recording-indicator::before` pulse are disabled (`animation: none`).
  - Active button press transforms (`translateY(1px)`) are removed; `.toast` and notebook row/button transitions are disabled.
  - Respect this for every new animated component.

## 8. Mobile Behavior

### `<= 1020px` (compressed desktop/tablet)
- Topbar gap `10px`, padding `0 14px`; `.brand-sub` hidden; `.sim-select` min-width `180px`; `.topbar-right` gap `8px`.
- Rails compress to `168px` (left) and `264px` (right); `.credit-readout` max-width `140px`; `.fps-badge` min-width `52px`; panel/notebook padding `10px 12px`.

### `<= 760px` (mobile stacked layout)
- **Page & topbar**: Document scrolls vertically (`overflow-y: auto`, `#app` height auto / `min-height: 100vh`). Topbar wraps (`height: auto`, padding `10px 12px`), simulation selector spans a full row (`min-height: 44px`), and category label caps at `42%` width.
- **Rail toggles**: `.mobile-rail-toggles` becomes visible in the topbar with `Simulations` and `Controls` buttons (`44px` min height/width, `aria-controls`, `aria-expanded`). Toggling adds `.rail-collapsed` (`display: none !important`).
- **Topbar readouts & transport**: `.credit-readout` hides while `#fps-badge` stays visible at `44px` min-height; transport `.icon-btn` grows to `44px x 44px`.
- **Workspace stacking**: `.workspace` switches to `flex-direction: column`. Left rail becomes full-width (`max-height: 220px`, bottom hairline, `.rail-foot` hidden); right rail becomes full-width with a top hairline; `.stage-column` padding drops to `8px`; `.stage` has `min-height: 52vh`.
- **Touch targets**: All interactive controls (icon buttons, favorite/theme toggles, simulation items, preset/action/export/retry/notebook buttons, selects, help close, notebook snapshot buttons) expand to `>= 44px`. Notebook action buttons split into two columns (`calc(50% - 3px)`) and snapshot row actions wrap full-width.
- **Inputs & sliders**: Search inputs step up to `16px` font-size and `44px` min-height to prevent iOS zoom; checkboxes enlarge to `22px x 22px`; range inputs grow to `28px` hit area with `22px` thumbs.
- **Dialogs & toasts**: Help overlay padding `12px`, dialog padding `16px` with `max-height: 86vh`, close button `44px`; toasts span the bottom edge (`left: 12px; right: 12px; bottom: 12px; max-width: none`).

## 9. Anti-AI-Slop Craft Floor

Non-negotiable constraints for every new panel, component, empty state, or doc UI:

1. **Minimum 11px text**: No interface text below `11px` (legacy inline `10.5px` notebook styles are clamped to `11px`; mobile search steps up to `16px` to prevent iOS zoom).
2. **No side-tab accent borders**: Never add thick colored left/right borders (`border-left: 3px solid ...`) to cards, callouts, or list rows. Use hairline borders, dotted dividers, or subtle `--copper-wash` / terracotta washes. (Structural rail and dialog dividers are 1px hairlines only.)
3. **No violet or lavender**: Stay strictly within ink/slate/copper/cyanotype/sage/terracotta. No purple gradients, indigo accents, or neon magenta.
4. **No gradient text**: Headings and labels are flat solid colors. No `background-clip: text` or rainbow text fills.
5. **No glass blur**: No `backdrop-filter` blur cards, translucent frosted overlays, or floating orbs. Dialogs use an opaque scrim only (`rgba(11, 14, 17, 0.84)` dark, `rgba(29, 34, 38, 0.38)` paper).
6. **No nested cards**: One surface layer per region. Do not place bordered cards inside bordered cards inside bordered panels. Group content with spacing and hairline dividers.
7. **No emoji icons**: Never use emoji as UI iconography or decorative bullets. All icons are minimal inline SVG strokes (`stroke-width: 1.5–1.8`, `currentColor` or matching palette token) sized to the `32px`/`44px` button grid.
8. **No marketing filler or ornamental copy**: Labels are plain and functional; equations and metrics use factual notation and units.
9. **Disabled & accessibility baseline**: Disabled controls use `opacity: 0.45`, `cursor: not-allowed`, `pointer-events: none`. Maintain `.sr-only`, `.skip-link` (reveals at `left: 12px` on focus), `aria-pressed` on toggles/presets, `aria-live` on status readouts, and semantic focusable canvas.
