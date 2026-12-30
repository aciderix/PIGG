//! Meshes made for Godot on the engine's own threads: the same call as the game's C# makes (MeshArrays.ToArrayMesh,
//! TerrainNodeMesh.cs), without its arrays going through the C#, and without holding the main thread: Godot packs the vertices on the
//! thread that asks, then hands the buffers to the rendering thread by its own queue.

use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::ArrayMesh;
use godot::obj::{EngineBitfield, EngineEnum};
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Mutex;
use terraforge_core::r#gen::prelude::MeshArrays;
use terraforge_rt::mem::Arr;

thread_local! {
    /// Those of the call under way.
    static MADE: RefCell<Vec<Gd<ArrayMesh>>> = const { RefCell::new(Vec::new()) };
}
struct Held(#[allow(dead_code)] Vec<Gd<ArrayMesh>>);
// (RefCounted's count is atomic, and nothing else is done with them here but letting them go)
unsafe impl Send for Held {}
/// Those handed over, by the address of their message: kept until the game has read it, and so holds them itself.
static HELD: Mutex<Option<HashMap<usize, Held>>> = Mutex::new(None);

/// The call begins: nothing of an earlier one, stopped half way, is left.
pub fn begin() {
    MADE.with(|m| m.borrow_mut().clear())
}
/// The call is over, its message at this address.
pub fn hold(message: usize) {
    let made = MADE.with(|m| std::mem::take(&mut *m.borrow_mut()));
    if !made.is_empty() {
        HELD.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().insert(message, Held(made));
    }
}
/// The message has been read.
pub fn release(message: usize) {
    let held = HELD.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|h| h.remove(&message));
    drop(held)
}

/// Our array as one of Godot's: the same numbers in memory (three floats a vector, four a colour).
unsafe fn packed<T: Copy, G: godot::meta::PackedElement>(a: &Arr<T>) -> Variant
where
    PackedArray<G>: ToGodot,
{
    const { assert!(std::mem::size_of::<T>() == std::mem::size_of::<G>() && std::mem::align_of::<T>() == std::mem::align_of::<G>()) };
    if a.is_null() {
        return Variant::nil();
    }
    let s = a.slice();
    PackedArray::<G>::from(unsafe { std::slice::from_raw_parts(s.as_ptr() as *const G, s.len()) }).to_variant()
}

unsafe fn surface(mesh: &mut Gd<ArrayMesh>, m: &MeshArrays) {
    unsafe {
        let mut arrays = VarArray::new();
        arrays.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        let mut set = |at: ArrayType, v: Variant| arrays.set(at.ord() as usize, &v);
        set(ArrayType::VERTEX, packed::<_, Vector3>(&*m.Vertices.p()));
        set(ArrayType::NORMAL, packed::<_, Vector3>(&*m.Normals.p()));
        set(ArrayType::TANGENT, packed::<_, f32>(&*m.Tangents.p()));
        set(ArrayType::COLOR, packed::<_, Color>(&*m.Colors.p()));
        set(ArrayType::TEX_UV, packed::<_, Vector2>(&*m.Uv.p()));
        set(ArrayType::TEX_UV2, packed::<_, Vector2>(&*m.Uv2.p()));
        set(ArrayType::INDEX, packed::<_, i32>(&*m.Indices.p()));
        let mut flags = 0u64;
        if *m.Compressed.p() {
            // (it asks for tangents: across the normals, where the surface has none of its own)
            if (*m.Tangents.p()).is_null() {
                set(ArrayType::TANGENT, packed::<_, f32>(&MeshArrays::Across(&*m.Normals.p())))
            }
            flags = ArrayFormat::FLAG_COMPRESS_ATTRIBUTES.ord();
        }
        if !(*m.Custom0.p()).is_null() {
            set(ArrayType::CUSTOM0, packed::<_, f32>(&*m.Custom0.p()));
            flags |= (ArrayCustomFormat::RGBA_FLOAT.ord() as u64) << ArrayFormat::CUSTOM0_SHIFT.ord();
        }
        if !(*m.Custom1.p()).is_null() {
            set(ArrayType::CUSTOM1, packed::<_, u8>(&*m.Custom1.p()));
            flags |= (ArrayCustomFormat::RGBA8_UNORM.ord() as u64) << ArrayFormat::CUSTOM1_SHIFT.ord();
        }
        if !(*m.Custom2.p()).is_null() {
            set(ArrayType::CUSTOM2, packed::<_, f32>(&*m.Custom2.p()));
            flags |= (ArrayCustomFormat::RGBA_FLOAT.ord() as u64) << ArrayFormat::CUSTOM2_SHIFT.ord();
        }
        mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &arrays).flags(ArrayFormat::from_ord(flags)).done();
    }
}

/// MeshArrays.ToArrayMesh, its materials left to the game.
pub fn make(m: &MeshArrays) -> i64 {
    unsafe {
        let some = |x: &terraforge_rt::mem::Ref<MeshArrays>| !x.is_null() && !(*x.Indices.p()).is_null() && (*x.Indices.p()).Length() > 0;
        let mut mesh = ArrayMesh::new_gd();
        // (a square of plants alone has nothing but its third surface: the leaves)
        if (*m.Vertices.p()).Length() > 0 || (*m.Third.p()).is_null() {
            surface(&mut mesh, m)
        }
        for other in [&*m.Second.p(), &*m.Third.p()] {
            if some(other) {
                surface(&mut mesh, other)
            }
        }
        let id = mesh.instance_id().to_i64();
        MADE.with(|v| v.borrow_mut().push(mesh));
        id
    }
}
