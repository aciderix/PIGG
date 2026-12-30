//! The extension Godot loads (Godot/native/td2.gdextension). Its class gives the C# the addresses of two C functions, which it
//! then calls directly (3 ns a call): no name to look up in a library, the same way on every system.

mod mesh;

use godot::classes::FileAccess;
use godot::prelude::*;

struct Td2;

#[gdextension]
unsafe impl ExtensionLibrary for Td2 {}

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
struct Td2Native {
    _base: Base<RefCounted>,
}

#[godot_api]
impl Td2Native {
    /// The addresses: call, free.
    #[func]
    fn api(&self) -> PackedInt64Array {
        td2_core::api::start(|p| {
            let mounted = p.replacen("res://", "res://addons/terraforge/game/", 1);
            let p = GString::from(mounted.as_str());
            FileAccess::file_exists(&p).then(|| FileAccess::get_file_as_bytes(&p).to_vec())
        });
        *td2_core::hand::MESH.lock().unwrap_or_else(|e| e.into_inner()) = Some(mesh::make);
        PackedInt64Array::from(&[td2_call as *const () as i64, td2_free as *const () as i64][..])
    }
}

/// `td2_core::api::call`: the result is the engine's memory, given back with `td2_free`.
extern "C" fn td2_call(id: i32, input: *const u8, n: i64, out: *mut *mut u8, out_n: *mut i64, out_cap: *mut i64) -> i32 {
    let input = if n == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(input, n as usize) } };
    let mut v = Vec::new();
    mesh::begin();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| td2_core::api::call(id, input, &mut v))).unwrap_or(1);
    let mut v = std::mem::ManuallyDrop::new(v);
    mesh::hold(v.as_ptr() as usize);
    unsafe {
        *out = v.as_mut_ptr();
        *out_n = v.len() as i64;
        *out_cap = v.capacity() as i64;
    }
    r
}

extern "C" fn td2_free(p: *mut u8, n: i64, cap: i64) {
    if cap > 0 {
        mesh::release(p as usize);
        drop(unsafe { Vec::from_raw_parts(p, n as usize, cap as usize) })
    }
}
