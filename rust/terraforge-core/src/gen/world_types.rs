//! Logic/WorldTypes.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// WorldTypes.cs:5
#[derive(Clone, Copy)]
#[repr(C)]
pub struct WorldSeed {
pub x: f32,
pub y: f32,
}
impl Val for WorldSeed {
const PLAIN: bool = true;
}
impl WorldSeed {
pub unsafe fn make() -> WorldSeed {
let mut __o: WorldSeed = zero();
__o
}
}

impl WorldSeed {
/// WorldTypes.cs:10
#[inline]
pub unsafe fn new(x: f32, y: f32) -> WorldSeed {
let mut __made: WorldSeed = WorldSeed::make();
let this: *mut WorldSeed = &raw mut __made;
(*this).x = x;
(*this).y = y;
__made
}
}
/// WorldTypes.cs:17
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(transparent)]
pub struct CellType(pub i32);
impl CellType {
pub const Ocean: CellType = CellType(0i32);
pub const Island: CellType = CellType(1i32);
pub const Sandbank: CellType = CellType(2i32);
}
plain_val!(CellType);
impl Key for CellType { fn hash_(&self) -> u64 { self.0.hash_() } fn eq_(&self, o: &Self) -> bool { self.0 == o.0 } }
impl Ord_ for CellType { fn cmp_(&self, o: &Self) -> i32 { self.0.cmp_(&o.0) } }
impl Fmt for CellType { fn fmt_(&self, f: &str, o: &mut String) { match self.0 { 0i32 => o.push_str("Ocean"), 1i32 => o.push_str("Island"), 2i32 => o.push_str("Sandbank"), _ => Fmt::fmt_(&self.0, f, o) } } }

/// WorldTypes.cs:24
#[derive(Clone, Copy)]
#[repr(C)]
pub struct IslandLocalParams {
pub radius: f32,
pub stepHeight: f32,
pub beachScale: f32,
pub heightGain: f32,
pub bandContrast: f32,
pub shoreBlend: f32,
pub noiseAmp: f32,
pub mountainAmp: f32,
pub mountainCount: f32,
pub mountainSigma: f32,
pub mountainDeform: f32,
pub vegetationHeight: f32,
pub transitionWidth: f32,
pub slopeSensitivity: f32,
pub maxHexHeight: f32,
pub edges: bool,
pub hexR: f32,
pub hexGap: f32,
pub maxSlope: f32,
pub grassThresh: f32,
pub beachGrassBlend: f32,
pub sandbankMode: bool,
pub heightScale: f32,
}
impl Val for IslandLocalParams {
const PLAIN: bool = true;
}
impl IslandLocalParams {
pub unsafe fn make() -> IslandLocalParams {
let mut __o: IslandLocalParams = zero();
__o
}
}

/// WorldTypes.cs:52
pub struct PeakData {
pub x: F<f32>,
pub z: F<f32>,
pub a: F<f32>,
pub sigma: F<f32>,
pub sigmaMajor: F<f32>,
pub sigmaMinor: F<f32>,
pub ridgeDirCos: F<f32>,
pub ridgeDirSin: F<f32>,
pub id: F<i32>,
pub deformAngle: F<f32>,
pub groovePhase: F<f32>,
}
impl Body for PeakData {
fn mark(&self, r: &mut Region) { }
}
impl PeakData {
pub unsafe fn make() -> Ref<PeakData> {
let __o: Ref<PeakData> = Ref::new(zero());
__o
}
}

/// WorldTypes.cs:63
#[derive(Clone, Copy)]
#[repr(C)]
pub struct IslandSurface {
pub stepHeight: f32,
pub beachScale: f32,
pub vegetationHeight: f32,
pub maxHexHeight: f32,
pub grassThresh: f32,
pub maxSlope: f32,
pub sandbank: bool,
}
impl Val for IslandSurface {
const PLAIN: bool = true;
}
impl IslandSurface {
pub unsafe fn make() -> IslandSurface {
let mut __o: IslandSurface = zero();
__o
}
}

