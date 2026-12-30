use aether_core::engine::colormaps::colormap_name;
use aether_core::engine::{list_meta_json, AetherEngine, ParamValue, PointerKind};
use std::sync::{Mutex, OnceLock};

#[repr(align(16))]
struct AlignedScratch([u8; 4096]);

static ENGINE: OnceLock<Mutex<AetherEngine>> = OnceLock::new();
static META_BUF: OnceLock<Vec<u8>> = OnceLock::new();
static SCRATCH: OnceLock<Mutex<AlignedScratch>> = OnceLock::new();

fn engine() -> &'static Mutex<AetherEngine> {
    ENGINE.get_or_init(|| Mutex::new(AetherEngine::new()))
}

fn scratch() -> &'static Mutex<AlignedScratch> {
    SCRATCH.get_or_init(|| Mutex::new(AlignedScratch([0u8; 4096])))
}

unsafe fn slice_from_ptr<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if ptr.is_null() || len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(ptr, len)
    }
}

unsafe fn str_from_ptr<'a>(ptr: *const u8, len: usize) -> &'a str {
    std::str::from_utf8(slice_from_ptr(ptr, len)).unwrap_or("")
}

#[no_mangle]
pub extern "C" fn aether_ping() -> i32 {
    1
}

#[no_mangle]
pub extern "C" fn aether_scratch_ptr() -> *mut u8 {
    scratch().lock().unwrap().0.as_mut_ptr()
}

#[no_mangle]
pub extern "C" fn aether_scratch_len() -> usize {
    4096
}

#[no_mangle]
pub extern "C" fn aether_list_meta_ptr() -> *const u8 {
    META_BUF
        .get_or_init(|| list_meta_json().into_bytes())
        .as_ptr()
}

#[no_mangle]
pub extern "C" fn aether_list_meta_len() -> usize {
    META_BUF
        .get_or_init(|| list_meta_json().into_bytes())
        .len()
}

#[no_mangle]
pub extern "C" fn aether_create(id_ptr: *const u8, id_len: usize, width: u32, height: u32, seed: u32) -> u32 {
    let id = unsafe { str_from_ptr(id_ptr, id_len) };
    let ok = engine().lock().unwrap().create(id, width, height, seed as u64);
    if ok { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn aether_resize(width: u32, height: u32) {
    engine().lock().unwrap().resize(width, height);
}

#[no_mangle]
pub extern "C" fn aether_reset() {
    engine().lock().unwrap().reset();
}

#[no_mangle]
pub extern "C" fn aether_apply_preset(id_ptr: *const u8, id_len: usize) {
    let id = unsafe { str_from_ptr(id_ptr, id_len) };
    engine().lock().unwrap().apply_preset(id);
}

#[no_mangle]
pub extern "C" fn aether_step(dt: f32) {
    engine().lock().unwrap().step(dt);
}

#[no_mangle]
pub extern "C" fn aether_set_param_f64(key_ptr: *const u8, key_len: usize, value: f64) {
    let key = unsafe { str_from_ptr(key_ptr, key_len) };
    engine().lock().unwrap().set_param(key, ParamValue::Float(value));
}

#[no_mangle]
pub extern "C" fn aether_set_param_bool(key_ptr: *const u8, key_len: usize, value: u32) {
    let key = unsafe { str_from_ptr(key_ptr, key_len) };
    engine().lock().unwrap().set_param(key, ParamValue::Bool(value != 0));
}

#[no_mangle]
pub extern "C" fn aether_set_param_str(key_ptr: *const u8, key_len: usize, val_ptr: *const u8, val_len: usize) {
    let key = unsafe { str_from_ptr(key_ptr, key_len) };
    let val = unsafe { str_from_ptr(val_ptr, val_len) };
    engine().lock().unwrap().set_param(key, ParamValue::Str(val.to_string()));
}

#[no_mangle]
pub extern "C" fn aether_pointer(kind: u32, x: f32, y: f32, buttons: u32) {
    let pk = match kind {
        0 => PointerKind::Down,
        1 => PointerKind::Move,
        2 => PointerKind::Up,
        _ => PointerKind::Wheel,
    };
    engine().lock().unwrap().pointer(pk, x, y, buttons);
}

#[no_mangle]
pub extern "C" fn aether_render(colormap_id: i32) -> u32 {
    let cm = colormap_name(colormap_id);
    engine().lock().unwrap().render(cm) as u32
}

#[no_mangle]
pub extern "C" fn aether_pixel_ptr() -> *const u8 {
    engine().lock().unwrap().pixel_ptr()
}

#[no_mangle]
pub extern "C" fn aether_pixel_len() -> usize {
    engine().lock().unwrap().pixel_len()
}

#[no_mangle]
pub extern "C" fn aether_pixel_width() -> u32 {
    engine().lock().unwrap().pixel_width()
}

#[no_mangle]
pub extern "C" fn aether_pixel_height() -> u32 {
    engine().lock().unwrap().pixel_height()
}

#[no_mangle]
pub extern "C" fn aether_segments_ptr() -> *const f32 {
    engine().lock().unwrap().segments_ptr()
}

#[no_mangle]
pub extern "C" fn aether_segments_len() -> usize {
    engine().lock().unwrap().segments_len()
}

#[no_mangle]
pub extern "C" fn aether_circles_ptr() -> *const f32 {
    engine().lock().unwrap().circles_ptr()
}

#[no_mangle]
pub extern "C" fn aether_circles_len() -> usize {
    engine().lock().unwrap().circles_len()
}

#[no_mangle]
pub extern "C" fn aether_background(out_ptr: *mut f32) {
    if out_ptr.is_null() {
        return;
    }
    let bg = engine().lock().unwrap().background();
    unsafe {
        *out_ptr = bg[0];
        *out_ptr.add(1) = bg[1];
        *out_ptr.add(2) = bg[2];
    }
}

#[no_mangle]
pub extern "C" fn aether_metrics_ptr() -> *const u8 {
    engine().lock().unwrap().metrics_json().as_ptr()
}

#[no_mangle]
pub extern "C" fn aether_metrics_len() -> usize {
    engine().lock().unwrap().json_len()
}
