//! Logic/CellClassification.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// CellClassification.cs:3
pub struct CellClassification {}

/// CellClassification.cs:5
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CellClassification_CellInfo {
pub type_: CellType,
pub noise: f32,
}
impl Val for CellClassification_CellInfo {
const PLAIN: bool = true;
}
impl CellClassification_CellInfo {
pub unsafe fn make() -> CellClassification_CellInfo {
let mut __o: CellClassification_CellInfo = zero();
__o
}
}

impl CellClassification {
/// CellClassification.cs:11
pub unsafe fn GetCellInfoAt(gx: i32, gz: i32, currentParams: &Ref<WorldParams>, currentWorldSeed: WorldSeed) -> CellClassification_CellInfo {
let mut noise_value: f32 = NoiseUtils::valueNoise((((gx as f32) - (((*(*currentParams).gridSize.p()) as f32) / 2f32)) * (*(*currentParams).islandDensity.p())), (((gz as f32) - (((*(*currentParams).gridSize.p()) as f32) / 2f32)) * (*(*currentParams).islandDensity.p())), currentWorldSeed);
let mut ISLAND_EDGE_MARGIN: i32 = 3i32;
if (((gx < 3i32) || (gx >= ((*(*currentParams).gridSize.p()) - 3i32))) || (gz < 3i32)) || (gz >= ((*(*currentParams).gridSize.p()) - 3i32)) {
return { let mut __o1 = zero::<CellClassification_CellInfo>(); __o1.type_ = CellType::Ocean;__o1.noise = noise_value;__o1 };
}
let mut type_: CellType = CellType::Island;
if noise_value < (*(*currentParams).oceanRatio.p()) {
type_ = CellType::Ocean;
} else if noise_value < ((*(*currentParams).oceanRatio.p()) + (*(*currentParams).sandbankRatio.p())) {
type_ = CellType::Sandbank;
}
let mut isCulled: bool = false;
if type_ != CellType::Ocean {
let mut separation_radius: i32 = Mathf::Max_2(1i32, Mathf::FloorToInt((*(*currentParams).islandSeparation.p())));
let mut isLocalMaximum: bool = true;
let mut halfSize: i32 = ((*(*currentParams).gridSize.p()) / 2i32);
{
let mut offset_x: i32 = (-separation_radius);
'l2: while offset_x <= separation_radius {
{
{
let mut offset_z: i32 = (-separation_radius);
'l3: while offset_z <= separation_radius {
'c3: {
if (offset_x == 0i32) && (offset_z == 0i32) {
break 'c3;
}
let mut neighbor_grid_x: i32 = (gx + offset_x);
let mut neighbor_grid_z: i32 = (gz + offset_z);
if (((neighbor_grid_x < 0i32) || (neighbor_grid_x >= (*(*currentParams).gridSize.p()))) || (neighbor_grid_z < 0i32)) || (neighbor_grid_z >= (*(*currentParams).gridSize.p())) {
break 'c3;
}
let mut neighbor_noise: f32 = NoiseUtils::valueNoise((((neighbor_grid_x - halfSize) as f32) * (*(*currentParams).islandDensity.p())), (((neighbor_grid_z - halfSize) as f32) * (*(*currentParams).islandDensity.p())), currentWorldSeed);
let mut neighbor_is_ocean: bool = (neighbor_noise < (*(*currentParams).oceanRatio.p()));
if !neighbor_is_ocean {
if neighbor_noise > noise_value {
isLocalMaximum = false;
break 'l3;
}
if (neighbor_noise == noise_value) && ((neighbor_grid_x < gx) || ((neighbor_grid_x == gx) && (neighbor_grid_z < gz))) {
isLocalMaximum = false;
break 'l3;
}
}
}
offset_z += 1;
}
}
if !isLocalMaximum {
break 'l2;
}
}
offset_x += 1;
}
}
if !isLocalMaximum {
isCulled = true;
}
}
return { let mut __o4 = zero::<CellClassification_CellInfo>(); __o4.type_ = (if isCulled { CellType::Ocean } else { type_ });__o4.noise = noise_value;__o4 };

unreachable!()
}
/// CellClassification.cs:75
#[inline]
pub unsafe fn IsLand(t: CellType) -> bool {
((t == CellType::Island) || (t == CellType::Sandbank))
}
}
