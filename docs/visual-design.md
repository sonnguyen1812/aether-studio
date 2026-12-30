# Visual design

Reference for the Aether interface in `web/index.html` and `web/styles.css`. The studio presents computational physics simulations in a dense, instrument-like workspace with two themes.

## Themes

Aether defines two themes. The default theme, Oxidized Copper, sets tokens directly on `:root`. The light theme, Archive Paper, activates when `data-theme="paper"` is set on `:root` or `html`. Users toggle themes with `#theme-toggle-btn` or the `T` key.

Oxidized Copper uses dark graphite fills (`--ink: #111417`, `--stage: #0b0e11`, `--surface: #161a1e`) with warm off-white text (`--text: #ece7dc`) and copper accents. Archive Paper uses warm paper fills (`--ink: #f2ede2`, `--stage: #f7f3ea`, `--surface: #e8e1d3`) with dark ink text (`--text: #1d2226`) and darker copper ink (`--copper: #9a561c`).

## Color tokens

| Token | Oxidized Copper | Archive Paper | Role |
| --- | --- | --- | --- |
| `--ink` | `#111417` | `#f2ede2` | Recessed inputs, plot and canvas wells, stage column fill |
| `--stage` | `#0b0e11` | `#f7f3ea` | Simulation stage fill, loading overlay |
| `--surface` | `#161a1e` | `#e8e1d3` | Topbar, left rail, right rail, panels, help dialog |
| `--surface-2` | `#1c2126` | `#dfd6c6` | Default buttons, selects, toasts |
| `--surface-hover` | `#242b32` | `#d5cab8` | Hover fill for controls |
| `--line` | `#2a3138` | `#cfc6b6` | Default 1px borders and dividers |
| `--line-strong` | `#3c454f` | `#a89d89` | Input borders, dialog border, scrollbar thumb |
| `--text` | `#ece7dc` | `#1d2226` | Primary text |
| `--muted` | `#9aa4a0` | `#5d6668` | Secondary labels, descriptions, headings |
| `--copper` | `#d18a45` | `#9a561c` | Primary accent, focus ring, active border, slider thumb |
| `--copper-dim` | `#9d6733` | `#7a4314` | Hover border, primary border, secondary accent text |
| `--copper-wash` | `rgba(209, 138, 69, 0.16)` | `rgba(154, 86, 28, 0.14)` | Selected and primary button fill |
| `--copper-glow` | `rgba(209, 138, 69, 0.38)` | `rgba(154, 86, 28, 0.30)` | Input focus shadow |
| `--cyanotype` | `#6fb3c8` | `#226c82` | Governing equation, metric values, copied and success state |
| `--sage` | `#7fb685` | `#3f7a4c` | Live credit status dot |
| `--terracotta` | `#cf6a5a` | `#a84533` | Recording indicator, destructive actions, warnings and errors |

Shape and motion tokens live in `:root` for both themes: `--radius: 2px` and `--ease: cubic-bezier(0.22, 1, 0.36, 1)`.

## Typography

Fonts load from `web/fonts/` as local WOFF2 files with `font-display: swap`.

- `Newsreader` (`--font-display`, weights 400 to 600, normal and italic) is the display serif. It is limited to `.brand-name` at 24px weight 600 with `-0.02em` tracking and `.help-dialog h2` at 20px weight 600.
- `IBM Plex Sans` (`--font-sans`, weights 400 to 600) is the interface sans. Body text is 13px with 1.45 line height. Controls use 11.5px to 12.5px. Block titles and panel headings use 11px uppercase with `0.08em` tracking and `--muted`.
- `IBM Plex Mono` (`--font-mono`, weights 400 to 500) renders equations at 11.5px in `--cyanotype`, metric values at 11.5px with `font-variant-numeric: tabular-nums`, control values at 11px in `--copper`, status text and metadata at 11px, and `kbd` hints at 11px.

Descriptions and explanations use 12px with 1.6 line height and a `68ch` maximum width.

## Layout grid

`#app` fills `100vh` as a flex column with `overflow: hidden` on desktop.

- **Topbar.** 56px tall with `--surface` fill, 1px `--line` bottom border, 20px gap, and 18px horizontal padding. It holds the brand block on the left, the `#sim-select` picker and `.sim-category` tag in `.sim-selector-wrap`, and `.topbar-right` on the right with `#fps-badge`, `#credit-badge`, `#lang-toggle-btn`, and `.transport` buttons.
- **Workspace.** A flex row filling remaining height. It contains the left rail, center stage column, and right rail.
- **Left rail.** 212px wide with `--surface` fill and a 1px `--line` right border. It stacks `.rail-heading`, scrollable `#sim-list`, and a two-column `.rail-foot` showing keyboard shortcuts.
- **Stage column.** `flex: 1` on `--ink` with 12px padding and 8px gap. The `.stage` box fills available height on `--stage` with a 1px `--line` border and 8px padding, holding `#sim-canvas` and `.loading-overlay`. Below it, `.stage-strip` on `--surface` holds `.equation` and `.metric-strip`.
- **Right rail.** 308px wide with `--surface` fill, a 1px `--line` left border, and vertical scroll. Content groups into `.panel-block` sections with 12px 14px padding and 1px `--line` bottom dividers: presets, parameters, field colormap, telemetry plot and metrics, description, explanation, and dynamic notebook or state controls.

Overlays sit above the workspace. `.help-overlay` uses a fixed full-viewport backdrop (`rgba(11, 14, 17, 0.84)` in dark, `rgba(29, 34, 38, 0.38)` in paper) around `.help-dialog` at `min(520px, 100%)` width. `.toast-region` anchors to the bottom-right at 16px with 220 z-index.

Responsive breakpoints tighten the layout. At `max-width: 1020px`, the left rail narrows to 168px, the right rail to 264px, and `.brand-sub` hides. At `max-width: 760px`, `.workspace` stacks vertically, the topbar wraps, `.mobile-rail-toggles` appears to collapse either rail via `.rail-collapsed`, the stage keeps `min-height: 52vh`, and interactive controls expand to 44px touch targets.

## Component rules

- **Fills and borders.** Every panel and control uses `border-radius: var(--radius)` at 2px. Use 1px solid `--line` borders for containers and `--line-strong` for inputs. Use 1px dotted `--line` dividers between rows inside lists, metrics, and explanations.
- **Buttons.** `.icon-btn` is 32px square. Text buttons such as `.preset-btn`, `.action-btn`, `.snapshot-btn`, and `.notebook-btn` use `--surface-2` fill, `--line` border, 11.5px sans font, and 28px to 30px minimum height. Hover switches to `--surface-hover` and `--copper-dim` border. Active state shifts down 1px via `translateY(1px)`. Selected and primary states use `--copper-wash` with `--copper` border. Copied feedback uses `rgba(111, 179, 200, 0.12)` with `--cyanotype`. Destructive buttons use a `rgba(207, 106, 90, 0.45)` border and switch to `rgba(207, 106, 90, 0.14)` on hover. Disabled controls use `opacity: 0.45` and `pointer-events: none`.
- **Inputs.** Range sliders use a 4px `--ink` track and a 14px circular `--copper` thumb ringed by 2px `--stage`. Selects use a 12px sans font and a custom inline SVG chevron. Checkboxes are 16px square with an inline SVG checkmark when checked. Scrollbars are 6px wide with `--line-strong` thumbs and `--copper-dim` hover.
- **Telemetry and text.** `.plot-canvas` is 88px tall on `--ink`. `.metrics-table` is a two-column grid with dotted row dividers. `.equation` truncates with ellipsis in `--cyanotype` monospace.
- **Overlays.** Only `.help-dialog` and `.toast` carry drop shadows. No modal or panel uses blur.

## Craft floor rules

These rules keep the interface consistent and prevent generic AI-generated UI patterns.

- **Font floor.** Never set text below 11px. The stylesheet explicitly overrides 10.5px notebook text to 11px.
- **No side-tab accent borders.** Never use thick colored left borders on cards, callouts, or list items. Selected states use a full border plus `--copper-wash` fill.
- **No violet or lavender.** Keep all hues within copper, cyanotype, sage, terracotta, and neutral grays.
- **No gradient text.** Text uses solid tokens only.
- **No glass blur.** Never apply `backdrop-filter` or translucent blur panels. Use solid fills and flat dim backdrops.
- **No nested cards.** Keep panel sections flat inside rails. Empty states use transparent backgrounds and a dotted top border instead of inset boxes.
- **No emoji.** Use inline SVG icons with `stroke="currentColor"`, `stroke-width="1.8"`, and 13px to 16px dimensions.
- **Focus visible.** Every interactive control defines `:focus-visible` with a 2px solid `--copper` outline, 2px offset, and `0 0 0 3px var(--copper-wash)` shadow. `#sim-canvas` uses `outline-offset: -2px`.
- **Reduced motion.** Every animation and transition must respect `@media (prefers-reduced-motion: reduce)`. The global rule clamps animation and transition durations to `0.001ms`, disables `stage-in`, `rec-pulse`, and toast transitions, and removes `translateY(1px)` active transforms.

## Adding new UI

Follow these steps when adding a panel, control, or indicator.

1. Reuse existing semantic tokens from `:root`. Do not hardcode hex values in base rules.
2. Add an `html[data-theme="paper"]` override for every new component. Paper overrides typically map light text highlights such as `#fbead6` to `var(--copper-dim)` or `var(--text)`, and map `rgba(209, 138, 69, ...)` fills to `rgba(154, 86, 28, ...)`.
3. Reuse existing button classes such as `.preset-btn`, `.action-btn`, `.snapshot-btn`, `.notebook-btn`, and `.icon-btn` instead of adding parallel button styles.
4. Place new right-rail sections inside `.panel-block` and label them with `.block-title`.
5. Use `--font-mono` with `tabular-nums` for numbers, equations, and timestamps. Use `--font-sans` for labels and prose.
6. Keep `border-radius` at `var(--radius)` and omit shadows except on dialogs and toasts.
7. Use inline SVG icons at 13px to 16px with `stroke="currentColor"` and `aria-hidden="true"` when paired with visible text.
8. Set `aria-pressed` or `.active` for toggle state and `role="status"` for transient messages.
9. Add a `:focus-visible` rule, a `:disabled` rule, a 44px touch target inside `@media (max-width: 760px)`, and a `prefers-reduced-motion: reduce` rule for any new transition or transform.
