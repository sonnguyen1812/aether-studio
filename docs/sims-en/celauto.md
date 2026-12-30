# Cellular Automata Zoo

## 1. What You See on Screen
A 140×100 toroidal cellular-automaton grid rendered in a fixed rule-specific palette against a dark `[8, 12, 18]` background. You can switch between Conway Life, HighLife, Brian's Brain, Rule 110, Wireworld, and Langton's Ant, watching gliders, oscillators, logic circuits, and triangular spacetime patterns evolve in real time.

## 2. Physical & Mathematical Mechanism
- **Update equation:** `s(t+1) = F(N(s(t), r), s(t))`.
- **Rules implemented:**
  - **Conway Life (`life`):** Live cell survives with 2–3 live Moore neighbors; dead cell is born with exactly 3 (`B3/S23`).
  - **HighLife (`highlife`):** Same as Life plus birth on exactly 6 neighbors (`B36/S23`).
  - **Brian's Brain (`brians`):** 3-state automaton (`0` dead, `1` firing, `2` refractory): `1 → 2`, `2 → 0`, and `0 → 1` with exactly 2 live Moore neighbors.
  - **Rule 110 (`rule110`):** 1D elementary CA applied to the top row using neighborhood index `(left<<2)|(center<<1)|right` and bit `(110 >> idx) & 1`; each step inserts the new row at the top and shifts prior rows down.
  - **Wireworld (`wireworld`):** 4-state circuit CA (`0` empty, `1` conductor, `2` electron head, `3` electron tail): `2 → 3`, `3 → 1`, and `1 → 2` when 1–2 Moore neighbors are heads.
  - **Langton's Ant (`ant`):** Starts at center facing up; on `0` flips to `1` and turns right (`+90°`); on `1` flips to `0` and turns left (`-90°`), then steps forward.
- **Stepping:** Accumulates `speed · dt` and executes up to 32 generations per frame. `wrap` selects toroidal (`rem_euclid`) versus bounded neighbor lookup.
- **Interaction:** Left-drag paints live/conductor cells (`state = 1`) within radius `clamp(cell_size/2, 0, 6)`; mouse wheel adjusts `speed` by ±0.5 steps/s.

## 3. Controls & Presets
| Key | Label | Range / Options | Step | Default |
|---|---|---|---|---|
| `rule` | Rule | `life`, `highlife`, `brians`, `rule110`, `wireworld`, `ant` | — | `life` |
| `cell_size` | Cell Size | 1–12 px | 1 | 4 px |
| `speed` | Speed | 0.5–60 steps/s | 0.5 | 12.0 |
| `density` | Density | 0.02–0.9 | 0.01 | 0.28 |
| `seed` | Seed | 1–9999 | 1 | 1337 |
| `wrap` | Wrap Edges | toggle | — | `true` |
| `clear` | Clear | button | — | — |
| `step` | Step | button | — | — |

**Presets:**
- `glider_gun` (Gosper Glider Gun): Conway Life with a centered 36×9 glider gun emitting a stream of gliders.
- `pulsar` (Pulsar): Conway Life with a centered 13×13 period-3 oscillator.
- `soup` (Random Soup): Conway Life randomized using current `density` and `seed`.
- `diode` (Wireworld Diode): Wireworld with a centered 24×5 conductor-and-heads diode structure.
- `ether` (Rule 110 Ether): Rule 110 initialized with the 14-bit ether tile `00010011011111` repeated across the top row.

## 4. Metrics & How to Read Them
- **Live Cells (primary):** Count of state `1` cells (for Wireworld, counts active head+tail states `≥ 2`; for Rule 110, counts state `1` cells in the top row only).
- **Generation:** Number of CA steps executed since reset.
- **Rule:** Human-readable name of the active rule.
- **Activity:** Percentage of cells that changed state during the most recent step; drops to 0% for still lifes or periodic oscillators at specific phases.
- **Entropy:** Shannon entropy in bits over states `0–3` (`0` to `2 bits`); high for disordered soups, lower for sparse structures.

## 5. Guided Experiments
1. **Oscillator periodicity:** Load `pulsar` and watch `Activity` and `Entropy`. Do they repeat every 3 generations? Now toggle `wrap` off or drag to break symmetry — how does the pattern degrade?
2. **Rule 110 gliders on ether:** Load `ether` at `speed = 20 steps/s`. Observe the regular background texture on the right and irregular glider collisions near the left — how does `Activity` change once the front settles?
3. **Langton's Ant highway:** Select `rule = ant`, press `clear`, set `speed = 60 steps/s`, and let it run past ~10,000 generations. Watch the chaotic center condense into a periodic diagonal "highway" and compare `Activity` and `Live Cells` growth before and after.

## 6. Model Limitations
- The grid is fixed at 140×100 cells and rendered by nearest-neighbor upscaling; `cell_size` does not change grid resolution and only sets the paint brush radius.
- Langton's Ant executes at most one ant move per generation (capped at 32 steps/frame), so reaching the highway takes noticeable wall time even at `speed = 60`.
- Rendering uses rule-specific fixed colors rather than the active colormap, and `density`/`seed` apply only when a random rule (not stamped presets) is reset.
