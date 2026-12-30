type Rgb = [u8; 3];

const VIRIDIS: &[(f32, Rgb)] = &[
    (0.0, [68, 1, 84]),
    (0.25, [59, 82, 139]),
    (0.5, [33, 145, 140]),
    (0.75, [94, 201, 98]),
    (1.0, [253, 231, 37]),
];
const INFERNO: &[(f32, Rgb)] = &[
    (0.0, [0, 0, 4]),
    (0.25, [87, 16, 110]),
    (0.5, [188, 55, 84]),
    (0.75, [249, 142, 9]),
    (1.0, [252, 255, 164]),
];
const PLASMA: &[(f32, Rgb)] = &[
    (0.0, [13, 8, 135]),
    (0.25, [126, 3, 168]),
    (0.5, [204, 71, 120]),
    (0.75, [248, 149, 64]),
    (1.0, [240, 249, 33]),
];
const MAGMA: &[(f32, Rgb)] = &[
    (0.0, [0, 0, 4]),
    (0.25, [81, 18, 124]),
    (0.5, [183, 55, 121]),
    (0.75, [252, 137, 97]),
    (1.0, [252, 253, 191]),
];
const TURBO: &[(f32, Rgb)] = &[
    (0.0, [48, 18, 59]),
    (0.2, [70, 134, 251]),
    (0.4, [27, 229, 181]),
    (0.6, [169, 249, 73]),
    (0.8, [251, 138, 36]),
    (1.0, [122, 4, 3]),
];
const COOLWARM: &[(f32, Rgb)] = &[
    (0.0, [59, 76, 192]),
    (0.5, [221, 221, 221]),
    (1.0, [180, 4, 38]),
];
const OCEAN: &[(f32, Rgb)] = &[
    (0.0, [2, 6, 23]),
    (0.3, [8, 47, 107]),
    (0.65, [14, 116, 144]),
    (1.0, [190, 245, 255]),
];
const FIRE: &[(f32, Rgb)] = &[
    (0.0, [0, 0, 0]),
    (0.3, [120, 20, 4]),
    (0.65, [240, 110, 12]),
    (1.0, [255, 245, 190]),
];
const NEON: &[(f32, Rgb)] = &[
    (0.0, [4, 4, 16]),
    (0.33, [30, 144, 255]),
    (0.66, [255, 42, 200]),
    (1.0, [255, 255, 255]),
];
const COPPER: &[(f32, Rgb)] = &[
    (0.0, [10, 11, 13]),
    (0.3, [79, 46, 26]),
    (0.65, [193, 124, 64]),
    (1.0, [247, 231, 198]),
];
const CYANOTYPE: &[(f32, Rgb)] = &[
    (0.0, [8, 14, 20]),
    (0.35, [24, 68, 96]),
    (0.7, [96, 166, 196]),
    (1.0, [232, 245, 250]),
];
const GRAYSCALE: &[(f32, Rgb)] = &[(0.0, [0, 0, 0]), (1.0, [255, 255, 255])];

pub const COLORMAP_NAMES: &[&str] = &[
    "viridis",
    "inferno",
    "plasma",
    "magma",
    "turbo",
    "coolwarm",
    "ocean",
    "fire",
    "neon",
    "copper",
    "cyanotype",
    "grayscale",
];

fn stops_for(name: &str) -> &'static [(f32, Rgb)] {
    match name {
        "inferno" => INFERNO,
        "plasma" => PLASMA,
        "magma" => MAGMA,
        "turbo" => TURBO,
        "coolwarm" => COOLWARM,
        "ocean" => OCEAN,
        "fire" => FIRE,
        "neon" => NEON,
        "copper" => COPPER,
        "cyanotype" => CYANOTYPE,
        "grayscale" => GRAYSCALE,
        _ => VIRIDIS,
    }
}

pub fn colormap_id(name: &str) -> i32 {
    for (i, n) in COLORMAP_NAMES.iter().enumerate() {
        if *n == name {
            return i as i32;
        }
    }
    0
}

pub fn colormap_name(id: i32) -> &'static str {
    COLORMAP_NAMES
        .get(id as usize)
        .copied()
        .unwrap_or("viridis")
}

#[inline]
pub fn sample_colormap(name: &str, t: f32) -> [u8; 3] {
    let stops = stops_for(name);
    let t = t.clamp(0.0, 1.0);
    let mut idx = 0usize;
    while idx + 2 < stops.len() && t > stops[idx + 1].0 {
        idx += 1;
    }
    let (t0, c0) = stops[idx];
    let (t1, c1) = stops[idx + 1];
    let span = (t1 - t0).max(1e-6);
    let f = ((t - t0) / span).clamp(0.0, 1.0);
    [
        (c0[0] as f32 + (c1[0] as f32 - c0[0] as f32) * f).round() as u8,
        (c0[1] as f32 + (c1[1] as f32 - c0[1] as f32) * f).round() as u8,
        (c0[2] as f32 + (c1[2] as f32 - c0[2] as f32) * f).round() as u8,
    ]
}

pub fn write_field_rgba(
    field: &[f32],
    w: usize,
    h: usize,
    out: &mut [u8],
    colormap: &str,
    min: f32,
    max: f32,
) {
    let stops = stops_for(colormap);
    let inv_span = 1.0 / (max - min).max(1e-9);
    let n = w * h;
    for i in 0..n {
        let t = ((field[i] - min) * inv_span).clamp(0.0, 1.0);
        let mut idx = 0usize;
        while idx + 2 < stops.len() && t > stops[idx + 1].0 {
            idx += 1;
        }
        let (t0, c0) = stops[idx];
        let (t1, c1) = stops[idx + 1];
        let f = ((t - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0);
        let o = i * 4;
        out[o] = (c0[0] as f32 + (c1[0] as f32 - c0[0] as f32) * f).round() as u8;
        out[o + 1] = (c0[1] as f32 + (c1[1] as f32 - c0[1] as f32) * f).round() as u8;
        out[o + 2] = (c0[2] as f32 + (c1[2] as f32 - c0[2] as f32) * f).round() as u8;
        out[o + 3] = 255;
    }
}
