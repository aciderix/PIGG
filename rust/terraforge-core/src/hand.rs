//! What the translator leaves to be written by hand (tools/cs2rs/roots.txt, `-Name`): each stands for the C# member of that
//! name.

use crate::r#gen::prelude::*;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use terraforge_rt::wire::{In, Out, Wire, WireObj};

/// Makes a mesh of Godot's out of arrays, on the thread that worked them out (terraforge-godot): its instance number.
pub static MESH: Mutex<Option<fn(&MeshArrays) -> i64>> = Mutex::new(None);
/// Whether it is to: the game wants meshes ready to show; the comparison of the two engines wants the arrays.
pub static MESHES: AtomicBool = AtomicBool::new(false);
thread_local! {
    /// The arrays wanted all the same by the calls of this thread: the check of the two engines run beside the game (EngineProof.cs).
    pub static ARRAYS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What may go to the graphics card in one frame (bytes): the main thread copies it there, all that is waiting at once. What does not
/// fit waits here, on the thread that made it, for the next frame.
struct Room {
    share: i64,
    left: i64,
}
static ROOM: Mutex<Room> = Mutex::new(Room { share: i64::MAX, left: i64::MAX });
static NEXT: std::sync::Condvar = std::sync::Condvar::new();

/// The game's choice: its share a frame.
pub fn share_a_frame(bytes: i64) {
    let mut r = ROOM.lock().unwrap_or_else(|e| e.into_inner());
    *r = Room { share: bytes, left: bytes };
    NEXT.notify_all()
}
/// A frame has gone by.
pub fn frame() {
    let mut r = ROOM.lock().unwrap_or_else(|e| e.into_inner());
    if r.left != r.share {
        r.left = r.share;
        NEXT.notify_all()
    }
}
fn room_for(bytes: i64) {
    let mut r = ROOM.lock().unwrap_or_else(|e| e.into_inner());
    let since = std::time::Instant::now();
    // (one larger than a frame's share goes alone in its frame; a quarter of a second at most, the game may be paused)
    while r.left < bytes && r.left < r.share && since.elapsed().as_millis() < 250 {
        r = NEXT.wait_timeout(r, std::time::Duration::from_millis(50)).unwrap_or_else(|e| e.into_inner()).0
    }
    r.left = r.left.saturating_sub(bytes)
}

/// A mesh in a message (Native.cs reads it): made here, its number and what it holds; or its arrays.
impl WireObj for MeshArrays {
    fn put_ref(o: &Ref<Self>, w: &mut Out) {
        w.obj(o, |v, w| unsafe {
            fn indices(m: &Ref<MeshArrays>) -> i32 {
                unsafe { if m.is_null() || (*m.Indices.p()).is_null() { 0 } else { (*m.Indices.p()).Length() } }
            }
            let vertices = if (*v.Vertices.p()).is_null() { 0 } else { (*v.Vertices.p()).Length() };
            let third = indices(&*v.Third.p());
            let make = if MESHES.load(Ordering::Relaxed) && !ARRAYS.with(|a| a.get()) { *MESH.lock().unwrap_or_else(|e| e.into_inner()) } else { None };
            // (nothing to draw: no mesh)
            let make = make.filter(|_| vertices > 0 || third > 0);
            make.is_some().put(w);
            if let Some(make) = make {
                let bytes = MeshArrays::Weigh(v);
                room_for(bytes);
                make(v).put(w);
                (vertices, indices(v), indices(&*v.Second.p()), third).put(w);
                bytes.put(w);
                return;
            }
            (*v.Vertices.p()).put(w);
            (*v.Normals.p()).put(w);
            (*v.Tangents.p()).put(w);
            (*v.Colors.p()).put(w);
            (*v.Uv.p()).put(w);
            (*v.Uv2.p()).put(w);
            (*v.Custom0.p()).put(w);
            (*v.Custom1.p()).put(w);
            (*v.Custom2.p()).put(w);
            (*v.Indices.p()).put(w);
            (*v.Compressed.p()).put(w);
            (*v.Second.p()).put(w);
            (*v.Third.p()).put(w);
        })
    }
    fn get_ref(r: &mut In) -> Ref<Self> {
        r.obj(
            || unsafe { MeshArrays::make() },
            |v, r| unsafe {
                if Wire::get(r) {
                    throw("NotSupportedException", "a mesh already made")
                }
                *v.Vertices.p() = Wire::get(r);
                *v.Normals.p() = Wire::get(r);
                *v.Tangents.p() = Wire::get(r);
                *v.Colors.p() = Wire::get(r);
                *v.Uv.p() = Wire::get(r);
                *v.Uv2.p() = Wire::get(r);
                *v.Custom0.p() = Wire::get(r);
                *v.Custom1.p() = Wire::get(r);
                *v.Custom2.p() = Wire::get(r);
                *v.Indices.p() = Wire::get(r);
                *v.Compressed.p() = Wire::get(r);
                *v.Second.p() = Wire::get(r);
                *v.Third.p() = Wire::get(r);
            },
        )
    }
}

/// The rivers of an island are asked for (its cell): the game's own queue does the rest (HydrologySystem, C#).
pub static ASK_HYDRO: Mutex<Option<fn(i32, i32)>> = Mutex::new(None);

/// HydrologySystem.TryGet: the island's rivers if they are there; else asked for, once.
pub unsafe fn HydrologySystem_TryGet(isl: &Ref<TerrainSampler_CellIsland>) -> Ref<IslandHydrology> {
    let staged = HydrologySystem__staged.p();
    if !(*staged).is_null() && *isl.Gx.p() == *HydrologySystem__stagedGx.p() && *isl.Gz.p() == *HydrologySystem__stagedGz.p() {
        return (*staged).clone();
    }
    let hy = isl.Hydro.get();
    if !hy.is_null() {
        return hy;
    }
    if !*HydrologySystem_Enabled.p() || (*isl.RadiusWorld.p() as f64) < 900.0 || HydrologySystem::IsStale(isl) {
        return Ref::NULL;
    }
    let mut done: Ref<IslandHydrology> = Ref::NULL;
    if (*HydrologySystem_Done.p()).TryGetValue(&(*isl.Gx.p(), *isl.Gz.p()), &mut done) && *done.Epoch.p() == *isl.Epoch.p() {
        isl.Hydro.set(done.clone());
        return done;
    }
    if interlocked_i32(isl.HydroRequested.p()).swap(1, SeqCst) == 0 {
        let ask = *ASK_HYDRO.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(f) = ask {
            f(*isl.Gx.p(), *isl.Gz.p())
        }
    }
    Ref::NULL
}

/// HydroCache.Prune: the cache folder kept to its last files.
pub unsafe fn HydroCache_Prune() {
    let files = terraforge_rt::io::file::newest(&*HydroCache_Dir.p(), ".bin");
    for i in 40..files.Count() {
        let _ = try_(|| terraforge_rt::io::file::Delete(&*files.at(i)));
    }
}

/// MegaPack.Item.Lod: a level's arrays, unpacked the first time they are asked for, by any thread; then there for good, never counted:
/// all the threads that merge towns read them at every piece.
pub unsafe fn MegaPack_Item_Lod(this: &MegaPack_Item, lod: i32) -> Ref<TownKit_Piece> {
    let lod = lod.clamp(0, (*this._pieces.p()).Length() - 1);
    let at = (*this._pieces.p()).at(lod);
    if (*at).is_null() {
        let made = MegaPack::Unpack(&*this._data.p(), (*this._levels.p()).at(lod));
        for_good(&made);
        // (two threads at once: both make the same, the last one stays)
        put_shared(at, made)
    }
    (*at).clone()
}

/// NodeCache.Prune
pub unsafe fn NodeCache_Prune() {
    let _ = try_(|| unsafe {
        let files = terraforge_rt::io::file::newest(&*NodeCache_Dir.p(), ".bin");
        for i in 4000..files.Count() {
            let _ = try_(|| terraforge_rt::io::file::Delete(&*files.at(i)));
        }
    });
}
/// The game's build, which names the nodes' files: the C#'s own.
pub static BUILD: Mutex<String> = Mutex::new(String::new());
pub unsafe fn NodeCache_BuildId() -> Str {
    Str::new(&BUILD.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The world's fingerprint, worked out by the C# (it goes through the parameters' names): handed over with the configuration.
pub static PARAMS_HASH: Mutex<String> = Mutex::new(String::new());
pub unsafe fn IslandSystem_Fingerprint(_p: &Ref<WorldParams>, _scale: f32) -> Str {
    Str::new(&PARAMS_HASH.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Dev settings read by reflection: the C# engine alone knows them.
pub unsafe fn SkeletonRelief_ApplyProbeSettings(_p: &Ref<SkeletonRelief_Params>) {
    if !Str::IsNullOrEmpty(&terraforge_rt::par::GetEnvironmentVariable(&s!("TD_JEUREEL"))) {
        throw("NotSupportedException", "TD_JEUREEL: the C# engine only")
    }
}

/// SkeletonRelief.Begin and Get: the relief of the current world, made (or read) once, waited for by whoever needs it.
struct Relief {
    key: String,
    made: std::sync::Arc<std::sync::OnceLock<Ref<SkeletonRelief>>>,
}
static RELIEF: Mutex<Option<Relief>> = Mutex::new(None);

#[cfg(not(target_arch = "wasm32"))]
static RELIEF_THREADS: Mutex<Vec<std::thread::JoinHandle<()>>> = Mutex::new(Vec::new());

#[cfg(not(target_arch = "wasm32"))]
pub fn join_relief_threads() {
    let handles = std::mem::take(&mut *RELIEF_THREADS.lock().unwrap());
    for thread in handles {
        let _ = thread.join();
    }
}

/// The game's own relief file for this world (res://data/relief), its name and its bytes, handed over with the world.
pub static BUNDLED: Mutex<Option<(String, Arr<u8>)>> = Mutex::new(None);

pub unsafe fn SkeletonRelief_Begin(seed_x: f32, seed_z: f32) {
    let (rugged, spectacle, real, piste) = (*GenExperiments_Decoupe.p(), *GenExperiments_Spectacle.p(), *GenExperiments_JeuReel.p(), *GenExperiments_Piste.p());
    let key = SkeletonRelief::KeyFor_2(seed_x, seed_z, rugged, spectacle, real, piste);
    let made = {
        let mut r = RELIEF.lock().unwrap_or_else(|e| e.into_inner());
        // (one that failed is tried again)
        if r.as_ref().is_some_and(|r| r.key == key.get() && r.made.get().is_none_or(|m| !m.is_null())) {
            return;
        }
        let made = std::sync::Arc::new(std::sync::OnceLock::new());
        *r = Some(Relief { key: key.get().to_string(), made: made.clone() });
        let _g = lock_ref(&*SkeletonRelief_Gate.p());
        *SkeletonRelief__key.p() = key.clone();
        *SkeletonRelief_Progress.p() = 0.0;
        made
    };
    let bundled = match &*BUNDLED.lock().unwrap_or_else(|e| e.into_inner()) {
        Some((name, bytes)) if *name == format!("{key}.bin") => bytes.clone(),
        _ => Arr::NULL,
    };
    let done = made.clone();
    let compute = move || {
        terraforge_rt::maths::plain_floats();
        let r = try_(|| unsafe { SkeletonRelief::LoadOrMake(&key, seed_x, seed_z, &bundled, rugged, spectacle, real, piste) });
        if let Err(e) = &r {
            terraforge_rt::par::print(&format!("[rust] relief: {}", e.message), true);
        }
        let _ = done.set(r.unwrap_or(Ref::NULL));
    };
    #[cfg(target_arch = "wasm32")]
    compute();
    #[cfg(not(target_arch = "wasm32"))]
    match std::thread::Builder::new().name("terraforge-relief".into()).stack_size(8 << 20).spawn(compute) {
        Ok(thread) => {
            let mut active = RELIEF_THREADS.lock().unwrap();
            active.retain(|t| !t.is_finished());
            active.push(thread);
        }
        Err(_) => { let _ = made.set(Ref::NULL); }
    }
}

pub unsafe fn SkeletonRelief_Get(seed_x: f32, seed_z: f32) -> Ref<SkeletonRelief> {
    let key = SkeletonRelief::KeyFor(seed_x, seed_z);
    let made = {
        let r = RELIEF.lock().unwrap_or_else(|e| e.into_inner());
        match &*r {
            Some(r) if r.key == key.get() => r.made.clone(),
            _ => return Ref::NULL,
        }
    };
    made.wait().clone()
}

/// The relief of the current world if it is made (null inside: it failed).
pub unsafe fn SkeletonRelief_Ready(seed_x: f32, seed_z: f32) -> Option<Ref<SkeletonRelief>> {
    let key = SkeletonRelief::KeyFor(seed_x, seed_z);
    let r = RELIEF.lock().unwrap_or_else(|e| e.into_inner());
    match &*r {
        Some(r) if r.key == key.get() => r.made.get().cloned(),
        _ => Some(Ref::NULL),
    }
}

/// TownKit.Load: the kit's pieces come from Godot's own import of its file: read by the C#, handed over (`TownKit.Take`).
pub unsafe fn TownKit_Load() {
    if (*TownKit__data.p()).is_null() {
        throw("InvalidOperationException", "the town kit has not been handed over")
    }
}
