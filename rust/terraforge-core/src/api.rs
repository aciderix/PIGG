//! What the game calls (Godot/scripts/Native): one entry for everything the translator exports and a few of its own below, by
//! number, arguments and result in a message (terraforge_rt::wire). Nothing here calls the game back: what the engine has to say
//! (log lines, rivers wanted) waits in a queue until the game takes it (`POLL`).

use crate::r#gen::prelude::*;
use crate::r#gen::wire;
use crate::hand;
use std::sync::Mutex;
use terraforge_rt::wire::{In, Out, Wire};

/// Changed with the shape of the messages written by hand below (the generated ones are checked by `STAMP`).
pub const VERSION: i32 = 3;

pub const INFO: i32 = 1000;
pub const WORLD: i32 = 1001;
pub const EPOCH: i32 = 1002;
pub const HYDRO: i32 = 1003;
pub const RELIEF: i32 = 1004;
pub const POLL: i32 = 1005;
pub const STOP: i32 = 1006;
pub const MESHES: i32 = 1007;
pub const ARRAYS: i32 = 1008;

static LINES: Mutex<Vec<(bool, String)>> = Mutex::new(Vec::new());
static WANTED: Mutex<Vec<(i32, i32)>> = Mutex::new(Vec::new());

fn log(s: &str, error: bool) {
    let mut l = LINES.lock().unwrap_or_else(|e| e.into_inner());
    // (nobody listening: not kept for ever)
    if l.len() < 10_000 {
        l.push((error, s.to_string()))
    }
}

/// Once, before anything else. `read`: one of the game's own files (res://).
pub fn start(read: fn(&str) -> Option<Vec<u8>>) {
    *terraforge_rt::par::READ.lock().unwrap_or_else(|e| e.into_inner()) = Some(read);
    terraforge_rt::par::quiet_panics();
    *terraforge_rt::par::LOG.lock().unwrap_or_else(|e| e.into_inner()) = Some(log);
    *hand::ASK_HYDRO.lock().unwrap_or_else(|e| e.into_inner()) = Some(|gx, gz| WANTED.lock().unwrap_or_else(|e| e.into_inner()).push((gx, gz)));
}

/// 0: done, `out` holds the result; 1: stopped, `out` holds why; 2: no such number.
pub fn call(id: i32, input: &[u8], out: &mut Vec<u8>) -> i32 {
    terraforge_rt::maths::plain_floats();
    let _w = Working::begin();
    let r = try_(|| unsafe {
        let mut r = In::new(input);
        let mut w = Out::default();
        let known = if id < 1000 { wire::call(id, &mut r, &mut w) } else { own(id, &mut r, &mut w) };
        known.then_some(w.b)
    });
    match r {
        Ok(Some(b)) => {
            *out = b;
            0
        }
        Ok(None) => 2,
        Err(e) => {
            *out = format!("{}: {}", e.kind, e.message).into_bytes();
            1
        }
    }
}

unsafe fn own(id: i32, r: &mut In, w: &mut Out) -> bool {
    match id {
        INFO => {
            VERSION.put(w);
            Str::new(if cfg!(target_arch = "aarch64") { "aarch64" } else { "x86_64" }).put(w);
            Arr::from_slice(&wire::SIZES).put(w)
        }
        WORLD => world(r),
        EPOCH => *TerrainSampler__epoch.p() = Wire::get(r),
        HYDRO => {
            let (gx, gz, epoch, par): (i32, i32, i32, i32) = Wire::get(r);
            hydro(gx, gz, epoch, par, w)
        }
        RELIEF => {
            // its progress while it is made; then the relief itself, if it is wanted
            let (x, y, take): (f32, f32, bool) = Wire::get(r);
            let made = hand::SkeletonRelief_Ready(x, y);
            made.is_some().put(w);
            (*SkeletonRelief_Progress.p()).put(w);
            (*SkeletonRelief_LastStats.p()).put(w);
            if let (true, Some(rel)) = (take, made) {
                rel.put(w)
            }
        }
        POLL => {
            hand::frame();
            let l = std::mem::take(&mut *LINES.lock().unwrap_or_else(|e| e.into_inner()));
            (l.len() as i32).put(w);
            for (e, s) in l {
                e.put(w);
                Str::new(&s).put(w)
            }
            let a = std::mem::take(&mut *WANTED.lock().unwrap_or_else(|e| e.into_inner()));
            (a.len() as i32).put(w);
            for x in a {
                x.0.put(w);
                x.1.put(w)
            }
        }
        STOP => HydrologySystem::Reset(false),
        MESHES => {
            // made here (or their arrays handed over), and how much of them may go to the graphics card a frame
            hand::MESHES.store(Wire::get(r), std::sync::atomic::Ordering::Relaxed);
            hand::share_a_frame(Wire::get(r))
        }
        ARRAYS => {
            let on: bool = Wire::get(r);
            hand::ARRAYS.with(|a| a.set(on))
        }
        _ => return false,
    }
    true
}

/// The world as the game has set it: its settings, then the same two calls as there.
unsafe fn world(r: &mut In) {
    HydroCache_Dir.put(Wire::get(r));
    SkeletonRelief_CacheDir.put(Wire::get(r));
    NodeCache_Dir.put(Wire::get(r));
    let build: Str = Wire::get(r);
    *hand::BUILD.lock().unwrap_or_else(|e| e.into_inner()) = build.or_empty().to_string();
    *GenExperiments_Squelette.p() = Wire::get(r);
    *GenExperiments_Decoupe.p() = Wire::get(r);
    *GenExperiments_Spectacle.p() = Wire::get(r);
    *GenExperiments_JeuReel.p() = Wire::get(r);
    *GenExperiments_Piste.p() = Wire::get(r);
    let hash: Str = Wire::get(r);
    *hand::PARAMS_HASH.lock().unwrap_or_else(|e| e.into_inner()) = hash.or_empty().to_string();
    let bundled: Str = Wire::get(r);
    let bytes: Arr<u8> = Wire::get(r);
    *hand::BUNDLED.lock().unwrap_or_else(|e| e.into_inner()) = Some((bundled.or_empty().to_string(), bytes));
    let params: Ref<WorldParams> = Wire::get(r);
    let seed: WorldSeed = Wire::get(r);
    let (world_scale, h, v): (f32, f32, f32) = Wire::get(r);
    let (enabled, epoch): (bool, i32) = Wire::get(r);
    WANTED.lock().unwrap_or_else(|e| e.into_inner()).clear();
    // (the world before: what was attached to its islands and rivers, then their memory once nobody reads them)
    terraforge_rt::coll::forget_attached();
    retire();
    IslandSystem::UpdateSystemParams(&params, seed, world_scale);
    TerrainSampler::Configure(h, v);
    *HydrologySystem_Enabled.p() = enabled;
    *TerrainSampler__epoch.p() = epoch;
}

/// HydrologySystem.RunJob, the computing part: an island's rivers read from the cache or worked out, kept there, fitted to the
/// final ground, then published here; given back whole to the C#, whose own code still reads them.
unsafe fn hydro(gx: i32, gz: i32, epoch: i32, par: i32, w: &mut Out) {
    let t = std::time::Instant::now();
    let job = TerrainSampler::GetCellIsland(gx, gz);
    if *job.Epoch.p() != epoch {
        throw("StaleWorldException", "world made again")
    }
    let file = HydroCache::PathFor(&job);
    let mut hy = try_(|| unsafe { HydroCache::TryLoad(&job, &file) }).unwrap_or(Ref::NULL);
    let cached = !hy.is_null();
    if !cached {
        hy = IslandHydrology::Compute(&job, par);
        if !HydrologySystem::IsStale(&job) {
            HydroCache::Save(&job, &hy, &file)
        }
    }
    let read = t.elapsed();
    IslandHydrology::FitToFinalGround(&hy, &job, par);
    if HydrologySystem::IsStale(&job) {
        throw("StaleWorldException", "world made again")
    }
    *hy.Epoch.p() = *job.Epoch.p();
    (*HydrologySystem_Done.p()).set((gx, gz), hy.clone());
    job.Hydro.set(hy.clone());
    let all = t.elapsed();
    cached.put(w);
    (read.as_secs_f64() * 1000.0).put(w);
    ((all - read).as_secs_f64() * 1000.0).put(w);
    hy.put(w)
}
