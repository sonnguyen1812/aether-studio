# Fourier Optics & Diffraction (`fourier_optics`)

**Category:** Optics · **Equation:** `I = |FFT(aperture)|^2, Fresnel = |IFFT(FFT(a) * exp(-i pi lambda z (fx^2+fy^2)))|^2`

## 1. What You See on Screen

A 64×64 scalar diffraction intensity pattern stretched to fill the canvas, with the zero-order peak centered in the frame and rendered through logarithmic compression (`ln(1 + g·I) / ln(1 + g·I_max)`) using the `copper` colormap. Bright bands, Airy rings, hexagonal star-like lobes, or multi-slit interference fringes stand out against a dark background. Moving the pointer shifts the aperture mask in real space, so the diffraction pattern translates and acquires phase-related asymmetries in Fresnel mode.

## 2. Physical & Mathematical Mechanism

The simulation builds a 64×64 binary aperture mask centered at `(31.5 + cx·32, 31.5 + cy·32)` using `w = max(slit_width·32, 0.8)` and `d = max(slit_sep·32, 1.5)`:

- **Single Slit:** vertical slit `|dx| ≤ w/2`, `|dy| ≤ 16`.
- **Double Slit:** two slits at `dx = ±d/2`, each `||dx| − d/2| ≤ 0.35w`, `|dy| ≤ 16`.
- **Circular:** disk `dx² + dy² ≤ (1.2w)²`.
- **Hexagonal:** regular hexagon with circumradius `r = 1.2w`: `|dx| ≤ 0.866r`, `|dy| ≤ r`, `0.5|dx| + 0.866|dy| ≤ 0.866r`.
- **Grating:** periodic slits with pitch `max(1.6w, 3.0)`, width `0.5w`, `|k| ≤ 4` (up to 9 slits).

A 2D FFT (`fft2d`) transforms the mask to spatial frequency. In `fraunhofer` mode the spectrum itself is used. In `fresnel` mode the spectrum is multiplied by the paraxial propagation transfer phase `exp(−i π λ z · 32 · (fx² + fy²))` with `fx = (kx − 32)/64`, `fy = (ky − 32)/64` and `z = propagate_z`, then inverse-transformed. The output intensity `I = |field|²` is centered with an `(N/2, N/2)` roll so the DC maximum sits at the image center.

The display maps `I` through a log-compressed normalized value in `[0, 1]` with gain `log_gain`, exposing faint higher-order diffraction orders. `step()` only marks the field dirty (when `time_scale > 0`) so recomputation occurs on demand at render time.

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Meaning |
|---|---|---|---|---|
| `wavelength` | Wavelength | `0.2..4.0` (0.05) `um` | `1.5` | Optical wavelength `λ` in Fresnel phase scaling |
| `slit_width` | Slit Width | `0.05..0.8` (0.01) | `0.25` | Feature width parameter `w` (fraction of 32-px half grid) |
| `slit_separation` | Slit Separation | `0.05..0.9` (0.01) | `0.45` | Center-to-center slit spacing `d` (for double slit) |
| `propagate_z` | Propagation z | `0.0..100.0` (1.0) | `30.0` | Propagation distance `z` in Fresnel mode |
| `mode` | Mode | `fraunhofer` / `fresnel` | `fraunhofer` | Far-field FFT intensity or near-field Fresnel propagation |
| `aperture` | Aperture | `single_slit` / `double_slit` / `circular` / `hexagonal` / `grating` | `single_slit` | Binary mask geometry |
| `log_gain` | Log Gain | `0.1..20.0` (0.1) | `4.0` | Gain `g` in `ln(1 + g·I)` display compression |
| `time_scale` | Time Scale | `0.1..4.0` (0.1) | `1.0` | If `> 0`, forces recomputation each step |
| `seed` | Seed | `1..9999` (1) | `42` | Stored seed (does not alter the deterministic pattern) |

**Pointer:** press or drag sets the aperture offset `cx = clamp((nx − 0.5)·1.2, −0.7, 0.7)`, `cy = clamp((ny − 0.5)·1.2, −0.7, 0.7)` from normalized pointer coordinates.

**Presets:**

| ID | Name | Parameters set |
|---|---|---|
| `single_slit` | Single Slit | aperture `single_slit`, mode `fraunhofer`, `slit_width = 0.25` |
| `double_slit` | Double Slit | aperture `double_slit`, mode `fresnel`, `slit_width = 0.25`, `slit_sep = 0.45`, `λ = 1.5`, `z = 30` |
| `airy_disk` | Airy Disk | aperture `circular`, mode `fraunhofer`, `slit_width = 0.3` |
| `hex_aperture` | Hexagonal Aperture | aperture `hexagonal`, mode `fraunhofer`, `slit_width = 0.3` |
| `grating` | Diffraction Grating | aperture `grating`, mode `fraunhofer`, `slit_width = 0.35` |

## 4. Metrics

All metrics inspect the central horizontal row (`y = 32`) of the centered intensity image:

- **Peak Intensity:** maximum `I` on the center row (raw FFT power units).
- **Central Width:** number of center-row pixels with `I ≥ 0.5·Peak` (px); narrows as the aperture widens.
- **First Minimum:** distance in px from the center to the first local minimum to the right; `0` if no minimum exists. Encodes the sinc/Airy zero position.
- **Fringe Count:** count of local maxima along the center row exceeding `0.1·Peak`; increases with slit separation or grating pitch.
- **Energy:** sum of `I` over all 4096 cells (Parseval-style total; phase-only Fresnel propagation leaves it nearly conserved).
- **Steps:** update ticks; primary metric is Peak Intensity.

## 5. Guided Experiments

1. **Aperture width and central lobe (`single_slit` / `airy_disk`):** Start with `single_slit` (`λ = 1.5`, `slit_width = 0.25`) and record `Central Width` and `First Minimum`; then double `slit_width` to `0.5`. Observe the central sinc lobe narrow roughly in proportion to `1/w`. Switch to `airy_disk` and compare the ring structure to the Cartesian sinc side lobes. Question: what is the inverse Fourier relationship between aperture width and diffraction spread?
2. **Fringe spacing in Fresnel propagation (`double_slit`):** Load `double_slit` (`fresnel`, `λ = 1.5`, `z = 30`, `d = 0.45`). Watch the interference fringes in the near-to-mid field. Change `propagate_z` to `5` and `80`, then vary `wavelength` between `0.75` and `3.0` and `slit_separation` between `0.25` and `0.8`. Track `Fringe Count` and the fringe spacing. Question: how do fringe spacing and visibility scale with `λ`, `z`, and `d`?
3. **Grating orders (`grating`):** Load `grating` (`slit_width = 0.35`, Fraunhofer). Observe the sharp, evenly spaced diffraction orders produced by the 9-slit comb; reduce `slit_width` to `0.15` and note the envelope widening relative to the orders. Question: why does changing slit width change the envelope width while the order spacing stays fixed?

## 6. Model Limitations

This is a 64×64 scalar paraxial model with hard binary apertures and no polarization, material absorption, lens aberrations, or vector diffraction. The Fresnel mode applies a single quadratic spectral phase with a fixed `32×` scaling (`scale = λ·z·32`) and periodic FFT wrap, so high `propagate_z` or short `wavelength` aliases into wrap-around artifacts. `slit_width` and `slit_separation` are abstract grid-fraction parameters rather than physical micrometers, and the displayed image is logarithmically compressed rather than linear intensity.
