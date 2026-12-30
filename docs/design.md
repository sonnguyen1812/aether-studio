# Aether Studio Design System

Visual language, tokens, component rules, motion, accessibility, and anti-slop constraints for the Aether Studio web frontend (`web/styles.css` and DOM UI).

## 1. Concept: Oxidized Copper & Cyanotype

The interface uses a dark laboratory instrument palette: deep oxidized ink and slate surfaces, warm copper accents for active controls and primary actions, cyanotype blue for scientific readouts and equations, sage for live/credit status, and terracotta for warnings. The visual reference is a precision optical/bench instrument, not a SaaS marketing page.

## 2. Palette Tokens

All colors are defined as CSS custom properties in `:root` (`web/styles.css`):

| Token | Value | Role |
|---|---|---|
| `--ink` | `#111417` | Base page background, recessed inputs and tracks |
| `--stage` | `#0b0e11` | Simulation canvas stage background |
| `--surface` | `#161a1e` | Topbar, left/right rails, panels |
| `--surface-2` | `#1c2126` | Buttons, selects, secondary cards, toasts |
| `--surface-hover` | `#242b32` | Hover state for interactive surfaces |
| `--line` | `#2a3138` | Hairline borders and dotted metric dividers |
| `--line-strong` | `#3c454f` | Input borders, slider tracks, scrollbar thumbs |
| `--text` | `#ece7dc` | Primary parchment text |
| `--muted` | `#9aa4a0` | Secondary labels, descriptions, metadata |
| `--copper` | `#d18a45` | Primary accent, active indicators, focus ring |
| `--copper-dim` | `#9d6733` | Secondary accent, button hover borders, slider progress |
| `--copper-wash` | `rgba(209, 138, 69, 0.16)` | Active row/preset fill, retry button wash |
| `--copper-glow` | `rgba(209, 138, 69, 0.38)` | Focus box-shadow halo |
| `--cyanotype` | `#6fb3c8` | Equation line, plot readouts, success/active toasts |
| `--sage` | `#7fb685` | Credit/status dot |
| `--terracotta` | `#cf6a5a` | Warning toasts and error accent |

Selection highlight: `rgba(209, 138, 69, 0.35)` with `#fff` text.

## 3. Typography

All fonts are self-hosted under `web/fonts/` via `@font-face` with `font-display: swap`:

| Family | Stack token | Files | Weight/Style | Usage |
|---|---|---|---|---|
| Newsreader | `--font-display` | `newsreader-latin.woff2`, `newsreader-italic-latin.woff2` | 400–600, normal + italic | Brand wordmark (24px), dialog titles (20px) |
| IBM Plex Sans | `--font-sans` | `ibm-plex-sans-latin.woff2` | 400–600 | UI body, labels, buttons, descriptions |
| IBM Plex Mono | `--font-mono` | `ibm-plex-mono-400-latin.woff2` | 400–500 | Equations, metric values, numeric readouts, kbd, code |

Fallbacks: Georgia/serif for display, Segoe UI/sans-serif for sans, Consolas/monospace for mono.

Rules:
- Base body: `13px`, `line-height: 1.45`, `-webkit-font-smoothing: antialiased`.
- Numeric readouts use `font-variant-numeric: tabular-nums` to prevent jitter.
- Section/block headings: `11px`, uppercase, `letter-spacing: 0.08em`, `--muted`.
- Descriptions: `12px`, `line-height: 1.55`, `max-width: 68ch`.

## 4. Spacing, Hairlines & Radius

- **Radius**: `--radius: 2px` across buttons, inputs, panels, dialogs, toasts. No pill-shaped containers except circular dots, slider thumbs, and status indicators.
- **Hairlines**: `1px solid var(--line)` for structural separators; `1px dotted var(--line)` for metric rows and help lists; `1px solid var(--line-strong)` for input fields and kbd.
- **Spacing scale**: 2, 4, 6, 8, 10, 12, 14, 16, 18, 20 px. Panel padding `12px 14px`; rail padding `8px 12px`; stage-column padding `12px` with `8px` gap.
- **Layout metrics**: Topbar `56px`; left rail `212px`; right rail `308px`; dialog max width `520px`, max height `min(80vh, 640px)`.
- **Responsive breakpoints**: `1020px` (compressed rails `168px`/`264px`), `760px` (stacked vertical layout, 44px minimum touch targets, 16px search input to prevent iOS zoom).

## 5. Component Rules

- **Buttons & presets**: `--surface-2` fill, `1px solid var(--line)`, `--radius`; hover uses `--surface-hover` and `--copper-dim` border; active presses `translateY(1px)`; selected presets use `--copper` border and warm tint (`rgba(209, 138, 69, 0.18)`).
- **Icon buttons**: `32px x 32px` desktop (`44px x 44px` mobile), centered grid; primary action uses `--copper-dim` border and `#f4d3b0` icon.
- **Sliders (`input[type="range"]`)**: `4px` track in `--ink` with `--line-strong` border; `14px` copper thumb with `2px` stage ring; hover expands outer `--copper-wash` ring.
- **Checkboxes & selects**: Custom-styled with inline SVG chevron/check; checked state fills `--copper` with `--ink` check stroke; focus uses `--copper-glow` 2px halo.
- **Stage strip**: Below canvas; equation in `--font-mono` `11.5px` `--cyanotype`; metrics as inline baseline-aligned pills separated by `18px` gaps.
- **Right rail blocks**: Divided by `1px solid var(--line)` bottom borders; last child has no border. Preset buttons wrap in a flex list (`gap: 5px`).
- **Dialogs & toasts**: Dialog has `1px solid var(--line-strong)` with `2px solid var(--copper)` top edge; toasts sit bottom-right (`16px`), `--surface-2` fill, `--copper-dim` border, variant border color by status.
- **Scrollbars**: `6px` wide, transparent track, `--line-strong` thumb (`--copper-dim` on hover).

## 6. Motion

- **Easing**: `--ease: cubic-bezier(0.22, 1, 0.36, 1)`.
- **Durations**: Micro-interactions `0.08s–0.14s` (background, border, color, active press); stage entrance `stage-in 0.45s` (`opacity 0 -> 1`, `translateY(4px) -> 0`); toasts `0.18s`.
- **Reduced motion**: Under `@media (prefers-reduced-motion: reduce)`, all animation and transition durations are forced to `0.001ms`, iteration count `1`, `scroll-behavior: auto`, and `.stage` animation disabled. Respect this for every new animated component.

## 7. Accessibility

- **11px type floor**: No interface text below `11px`; smallest labels, kbd, and metric keys sit at `11px`. Mobile search input steps up to `16px`.
- **Focus-visible**: Global `:focus-visible` uses `2px solid var(--copper)` with `2px` offset (canvas uses `-2px` offset); custom form controls replace default outline with `--copper` border + `--copper-glow` ring.
- **Contrast**: Primary text `--text` (`#ece7dc`) and muted `--muted` (`#9aa4a0`) on `--surface` (`#161a1e`) and `--ink` (`#111417`) meet readable dark-theme contrast; copper `#d18a45` is reserved for accent text/labels on dark surfaces and never paired with dark text on copper fills except high-contrast `#111` on `.skip-link`.
- **Disabled state**: `opacity: 0.45`, `cursor: not-allowed`, `pointer-events: none`.
- **Keyboard & screen readers**: Include `.sr-only` utility, `.skip-link` that reveals at `left: 12px` on focus, `kbd` styling, `aria-pressed` on toggle/preset buttons, and semantic focusable canvas.
- **Touch targets**: All interactive controls expand to `>= 44px` height/width below `760px`.

## 8. Anti-AI-Slop Rules

Do not introduce the following, even when generating new panels, empty states, or docs UI:

1. **No violet or lavender**: Stay within ink/slate/copper/cyanotype/sage/terracotta. No purple gradients, indigo accents, or neon magenta.
2. **No gradient text**: Headings and labels are flat solid colors. No `background-clip: text` or rainbow text fills.
3. **No decorative glassmorphism**: No `backdrop-filter` blur cards, translucent frosted overlays, or floating orbs. Dialogs use an opaque `rgba(11, 14, 17, 0.84)` scrim only.
4. **No side-tab borders**: Do not add thick colored left borders (e.g. `border-left: 3px solid ...`) to cards, callouts, or list rows. Use hairline borders, dotted dividers, or subtle background wash (`--copper-wash`).
5. **No nested cards**: One surface layer per region. Do not place bordered cards inside bordered cards inside bordered panels. Group content with spacing and hairline dividers.
6. **No emoji icons**: Never use emoji as UI iconography or decorative bullets. All icons are minimal inline SVG strokes (`stroke-width: 1.5–2`, `currentColor` or matching palette token) sized to the `32px`/`44px` button grid.
7. **No marketing filler or ornamental copy**: Labels are plain and functional; equations and metrics use factual notation and units.
