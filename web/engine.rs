// One instance per world. Exports are called serially from one Web Worker.
use std::cell::RefCell;
use terraforge_core::r#gen::prelude::*;
thread_local! {
    static REQUESTED: RefCell<Vec<(i32,i32)>> = const { RefCell::new(Vec::new()) };
    static MISSING: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = RefCell::new(Vec::new());
    static VALUES: RefCell<Vec<f32>> = RefCell::new(include!("defaults.rs").to_vec());
}
#[no_mangle]
pub extern "C" fn data() -> *const u8 {
    OUTPUT.with(|v| v.borrow().as_ptr())
}
#[no_mangle]
pub extern "C" fn len() -> usize {
    OUTPUT.with(|v| v.borrow().len())
}
#[no_mangle]
pub extern "C" fn set_param(index: usize, value: f32) {
    VALUES.with(|v| v.borrow_mut()[index] = value);
}
#[no_mangle]
pub unsafe extern "C" fn start(x: f32, z: f32, relief: i32, scale: i32) -> i32 {
    *terraforge_core::hand::ASK_HYDRO.lock().unwrap() = Some(|x,z| {
        REQUESTED.with(|queue| queue.borrow_mut().push((x,z)));
    });
    let p = WorldParams::make();
    VALUES.with(|v| {
        let values = v.borrow();
        include!("params.rs");
    });
    let piste = if relief <= 3 { relief } else { 0 };
    *GenExperiments_Piste.p() = piste;
    *GenExperiments_JeuReel.p() = relief == 4;
    *GenExperiments_Squelette.p() = relief >= 2;
    macro_rules! bundled {
        ($name:literal) => {
            Some(($name.into(), Arr::from_vec(include_bytes!($name).to_vec())))
        };
    }
    *terraforge_core::hand::BUNDLED.lock().unwrap() = match relief {
        2 => bundled!("relief_12345-67890_v6_piste2r3.bin"),
        3 => bundled!("relief_12345-67890_v6_piste3.bin"),
        4 => bundled!("relief_12345-67890_v6_jeureel.bin"),
        5 => bundled!("relief_12345-67890_v6.bin"),
        _ => None,
    };
    let (h, v) = match scale {
        2 => (90., 28.),
        1 => (3., 3.),
        _ => (1., 1.),
    };
    IslandSystem::UpdateSystemParams(&p, WorldSeed { x, y: z }, 1.);
    TerrainSampler::Configure(h, v);
    *HydrologySystem_Enabled.p() = h >= 30.;
    let cell = *IslandSystem_StartCell.p();
    if !cell.has {
        return 0;
    }
    let (gx, gz) = cell.v;
    let island = TerrainSampler::GetCellIsland(gx, gz);
    let radius = *island.RadiusWorld.p() as f64;
    let half = *p.gridSize.p() / 2;
    let wx = (gx - half) as f64 * TerrainSampler::get_CellSize() as f64;
    let wz = (gz - half) as f64 * TerrainSampler::get_CellSize() as f64;
    // WorldManager.StartView, before the hydrology is published.
    let dl = 0.35_f64.hypot(1.);
    let (dx, dz) = (0.35 / dl, -1. / dl);
    let f = TerrainSampler::GetField(
        wx - radius * 2.,
        wz - radius * 2.,
        wx + radius * 2.,
        wz + radius * 2.,
    );
    let mut coast = radius * 0.75;
    let mut land = -1.;
    let mut sea = 0;
    let mut t = radius * 0.15;
    while t < radius * 2. {
        if TerrainSampler::Sample(&f, wx + dx * t, wz + dz * t, false, &mut 0) > 0. {
            land = t;
            sea = 0;
        } else if land > 0. {
            sea += 1;
            if sea >= 5 {
                coast = land;
                break;
            }
        }
        t += 120.;
    }
    let d = coast + 1500.;
    OUTPUT.with(|o| {
        let mut b = o.borrow_mut();
        b.clear();
        for n in [
            wx + dx * d,
            (radius * 0.012).clamp(15., 260.),
            wz + dz * d,
            gx as f64,
            gz as f64,
        ] {
            b.extend(n.to_le_bytes());
        }
    });
    1
}
#[no_mangle]
pub unsafe extern "C" fn hydro(gx: i32, gz: i32) {
    let job = TerrainSampler::GetCellIsland(gx, gz);
    if !*HydrologySystem_Enabled.p()
        || job.is_null()
        || *job.RadiusWorld.p() < 900.
        || !job.Hydro.get().is_null()
    {
        return;
    }
    let hy = IslandHydrology::Compute(&job, 1);
    IslandHydrology::FitToFinalGround(&hy, &job, 1);
    *hy.Epoch.p() = *job.Epoch.p();
    (*HydrologySystem_Done.p()).set((gx, gz), hy.clone());
    job.Hydro.set(hy);
}
#[no_mangle]
pub unsafe extern "C" fn height(x: f64, z: f64) -> f32 {
    let f = TerrainSampler::GetField(x - 800., z - 800., x + 800., z + 800.);
    TerrainSampler::Sample(&f, x, z, true, &mut 0)
}
#[no_mangle]
pub unsafe extern "C" fn terrain(x: f64, z: f64, size: f64) {
    let d = TerrainBuilders::BuildNode(x, z, size, 32);
    MISSING.with(|buffer| {
        let mut bytes = buffer.borrow_mut();
        bytes.clear();
        let keys = &*d.MissingKeys.p();
        if !keys.is_null() {
            for &key in keys.slice() {
                bytes.extend(((key >> 32) as i32).to_le_bytes());
                bytes.extend((key as i32).to_le_bytes());
            }
        }
    });
    OUTPUT.with(|o| {
        let mut b = o.borrow_mut();
        b.clear();
        if !*d.IsEmpty.p() {
            b.extend((*d.MinHeight.p()).to_le_bytes());
            b.extend((*d.MaxHeight.p()).to_le_bytes());
            mesh(&mut b, &TerrainNodeMesh::Build(&d));
        }
    });
}
unsafe fn mesh(b: &mut Vec<u8>, m: &Ref<MeshArrays>) {
    macro_rules! channel {
        ($name:ident, $v:ident, $values:expr) => {{
            let a = &*m.$name.p();
            b.extend((if a.is_null() { 0 } else { a.Length() }).to_le_bytes());
            if !a.is_null() {
                for $v in a.slice() {
                    for f in $values {
                        b.extend(f.to_le_bytes());
                    }
                }
            }
        }};
    }
    channel!(Vertices, v, [v.X, v.Y, v.Z]);
    channel!(Normals, v, [v.X, v.Y, v.Z]);
    channel!(Tangents, v, [*v]);
    channel!(Colors, v, [v.R, v.G, v.B, v.A]);
    channel!(Uv, v, [v.X, v.Y]);
    channel!(Uv2, v, [v.X, v.Y]);
    channel!(Custom0, v, [*v]);
    channel!(Custom1, v, [*v]);
    channel!(Custom2, v, [*v]);
    channel!(Indices, v, [*v]);
}
#[no_mangle]
pub unsafe extern "C" fn depths(x: f64, z: f64, cell: f64) {
    let a = EngineWork::Depths(x, z, 512, cell);
    OUTPUT.with(|o| {
        let mut b = o.borrow_mut();
        b.clear();
        for v in a.slice() {
            b.extend(v.to_le_bytes());
        }
    });
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub unsafe extern "C" fn clock_ms() -> f64 {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn now() -> f64;
    }
    now()
}

#[no_mangle]
pub unsafe extern "C" fn water(gx: i32, gz: i32) {
    let island = TerrainSampler::GetCellIsland(gx, gz);
    let hy = island.Hydro.get();
    OUTPUT.with(|o| {
        let mut b = o.borrow_mut();
        b.clear();
        if hy.is_null() {
            return;
        }
        let ax = (IslandHydrology::get_MinX(&hy) + IslandHydrology::get_MaxX(&hy)) * 0.5;
        let az = (IslandHydrology::get_MinZ(&hy) + IslandHydrology::get_MaxZ(&hy)) * 0.5;
        let r = HydroMesh::Build(&hy, ax, az);
        let tiles = &*r.Tiles.p();
        for i in 0..tiles.Count() {
            let tile = &*tiles.at(i);
            let meshes = [&*tile.Rivers.p(), &*tile.RiversFar.p(), &*tile.Mist.p()];
            for (j, m) in meshes.iter().enumerate() {
                if m.is_null() || (*m.Indices.p()).is_null() || (*m.Indices.p()).Length() == 0 {
                    continue;
                }
                b.extend(ax.to_le_bytes());
                b.extend(az.to_le_bytes());
                b.extend((j as u32).to_le_bytes());
                let pos = b.len();
                b.extend(0u32.to_le_bytes());
                mesh(&mut b, m);
                let bytes = (b.len() - pos - 4) as u32;
                b[pos..pos + 4].copy_from_slice(&bytes.to_le_bytes());
            }
        }
    });
}

// Consume the very same binary messages sent by WorldEngine.Settings and Species.
#[no_mangle]
pub extern "C" fn reserve_input(bytes: usize) -> *mut u8 {
    OUTPUT.with(|o| {
        let mut b = o.borrow_mut();
        b.resize(bytes, 0);
        b.as_mut_ptr()
    })
}
#[no_mangle]
pub extern "C" fn settings(id: i32) -> i32 {
    if !matches!(id, 0 | 8 | 9) {
        return 2;
    }
    OUTPUT.with(|o| terraforge_core::api::call(id, &o.borrow(), &mut Vec::new()))
}
#[no_mangle]
pub unsafe extern "C" fn plants(layer: i32, x: f64, z: f64, size: f64, spacing: f64) {
    let patch = EngineWork::Plants(layer, x, z, size, spacing);
    OUTPUT.with(|o| {
        let mut b = o.borrow_mut();
        b.clear();
        let species = &*patch.Instances.p();
        for (s, variants) in species.slice().iter().enumerate() {
            if variants.is_null() {
                continue;
            }
            for (v, items) in variants.slice().iter().enumerate() {
                if items.is_null() || items.Count() == 0 {
                    continue;
                }
                b.extend((s as u32).to_le_bytes());
                b.extend((v as u32).to_le_bytes());
                b.extend(items.Count().to_le_bytes());
                for f in items.slice() {
                    b.extend(f.to_le_bytes());
                }
            }
        }
    });
}

// Distances used by HydrologySystem.PendingNear. Once computed the Rust
// world retains the island's hydrology when the camera travels elsewhere.
#[no_mangle]
pub unsafe extern "C" fn nearby(x: f64, z: f64, range: f64) {
    let field = TerrainSampler::GetField(x - range, z - range, x + range, z + range);
    OUTPUT.with(|o| {
        let mut b = o.borrow_mut();
        b.clear();
        for island in (*field.Islands.p()).slice() {
            if island.is_null() || *island.RadiusWorld.p() < 900. {
                continue;
            }
            let dx = *island.CenterX.p() - x;
            let dz = *island.CenterZ.p() - z;
            if dx.hypot(dz) - *island.RadiusWorld.p() * 1.3 >= range {
                continue;
            }
            b.extend((*island.Gx.p()).to_le_bytes());
            b.extend((*island.Gz.p()).to_le_bytes());
        }
    });
}

thread_local! {
    static PACK: RefCell<std::collections::HashMap<String,Vec<u8>>> = RefCell::new(Default::default());
}
fn resource(path: &str) -> Option<Vec<u8>> {
    PACK.with(|m| m.borrow().get(path).cloned())
}
#[no_mangle]
pub extern "C" fn mount() -> i32 {
    OUTPUT.with(|o| {
        let input = o.borrow();
        let mut b = &input[..];
        while !b.is_empty() {
            if b.len() < 8 {
                return 1;
            }
            let a = u32::from_le_bytes(b[0..4].try_into().unwrap()) as usize;
            let n = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
            b = &b[8..];
            if a > b.len() || n > b.len() - a {
                return 1;
            }
            let Ok(name) = std::str::from_utf8(&b[..a]) else {
                return 1;
            };
            PACK.with(|m| {
                m.borrow_mut()
                    .insert(name.to_string(), b[a..a + n].to_vec())
            });
            b = &b[a + n..];
        }
        *terraforge_rt::par::READ.lock().unwrap() = Some(resource);
        0
    })
}
#[no_mangle]
pub unsafe extern "C" fn wild(ix: i32, iz: i32, mask: u32) {
    let (ix, iz) = (ix as i64, iz as i64);
    OUTPUT.with(|o| {
        let mut b = o.borrow_mut();
        b.clear();
        // NaturePlacement.MayBeFar. Only trees and landmarks reach the far rings.
        if mask & 63 == 0
            && NaturePlacement::HeroDraw(ix, iz) >= 0.11
            && !NaturePlacement::CoastDraw(ix, iz)
            && !NaturePlacement::SiteOf(ix, iz, &mut 0., &mut 0., &mut 0)
        {
            return;
        }
        let data = EngineWork::Wild(ix, iz);
        if data.is_null() || *data.Things.p() == 0 {
            return;
        }
        for bit in 0..9 {
            if mask & (1 << bit) == 0 {
                continue;
            }
            let ring = (bit - 3i32).max(0);
            let q = if ring == 0 { bit } else { 0 };
            if (if ring < 3 {
                *data.Low.p()
            } else {
                *data.Tall.p()
            }) == 0
            {
                continue;
            }
            let m = EngineWork::WildMesh(&*data.Chunk.p(), ring, q);
            if m.is_null() {
                continue;
            }
            for (id, s) in [&m, &*m.Second.p(), &*m.Third.p()].into_iter().enumerate() {
                if s.is_null() || (*s.Indices.p()).is_null() || (*s.Indices.p()).Length() == 0 {
                    continue;
                }
                b.extend(ring.to_le_bytes());
                b.extend((id as u32).to_le_bytes());
                let pos = b.len();
                b.extend(0u32.to_le_bytes());
                mesh(&mut b, s);
                let bytes = (b.len() - pos - 4) as u32;
                b[pos..pos + 4].copy_from_slice(&bytes.to_le_bytes());
            }
        }
    });
}


// Retain v162's per-tile dependencies. Publishing a river invalidates only
// the meshes which sampled its island before the calculation completed.
#[no_mangle]
pub extern "C" fn missing() {
    MISSING.with(|m| OUTPUT.with(|o| std::mem::swap(&mut *o.borrow_mut(), &mut *m.borrow_mut())));
}

// Same priority as HydrologySystem.Dist. The worker runs one pending job
// between camera updates and yields to incoming messages at each island.
#[no_mangle]
pub unsafe extern "C" fn next_island(x: f64, z: f64, limit: f64) -> i32 {
    REQUESTED.with(|queue| {
        let mut tasks = queue.take();
        tasks.retain(|&(gx,gz)| {
            let item = TerrainSampler::GetCellIsland(gx, gz);
            !item.is_null() && item.Hydro.get().is_null()
        });
        let mut best = 0;
        let mut nearest = f64::INFINITY;
        if tasks.is_empty() { return 0; }
        for (i,&(gx,gz)) in tasks.iter().enumerate() {
            let island = TerrainSampler::GetCellIsland(gx,gz);
            let d = ((*island.CenterX.p()-x).hypot(*island.CenterZ.p()-z) - *island.RadiusWorld.p()*1.3).max(0.);
            if d < nearest { nearest = d; best = i; }
        }
        if nearest >= limit {
            queue.borrow_mut().extend(tasks);
            return 0;
        }
        let (gx,gz) = tasks.remove(best);
        queue.borrow_mut().extend(tasks);
        OUTPUT.with(|o| {
            let mut b = o.borrow_mut();
            b.clear();
            b.extend(gx.to_le_bytes());
            b.extend(gz.to_le_bytes());
        });
        1
    })
}

// An isolated, short-lived worker runs erosion. The streaming worker only
// needs to fit the result to the ground, as when loading a native cache.
#[no_mangle]
pub unsafe extern "C" fn catchment(gx: i32, gz: i32) {
    let job = TerrainSampler::GetCellIsland(gx, gz);
    let hy = IslandHydrology::Compute(&job, 1);
    let bytes = HydroCache::to_memory(&hy);
    OUTPUT.with(|o| *o.borrow_mut() = bytes.slice().to_vec());
}
#[no_mangle]
pub unsafe extern "C" fn fit_rivers(gx: i32, gz: i32) -> i32 {
    let job = TerrainSampler::GetCellIsland(gx, gz);
    if !job.Hydro.get().is_null() { return 0; }
    let bytes = OUTPUT.with(|o| Arr::from_slice(&o.borrow()));
    let hy = HydroCache::from_memory(&job, &bytes);
    if hy.is_null() { return -1; }
    IslandHydrology::FitToFinalGround(&hy, &job, 1);
    *hy.Epoch.p() = *job.Epoch.p();
    (*HydrologySystem_Done.p()).set((gx, gz), hy.clone());
    job.Hydro.set(hy);
    1
}
