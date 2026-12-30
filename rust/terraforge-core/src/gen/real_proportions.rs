//! Logic/Settlements/RealProportions.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// RealProportions.cs:14
pub struct RealProportions {}

/// RealProportions.cs:18
pub static RealProportions_On: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("batiments")) });
impl RealProportions {
/// RealProportions.cs:25
#[inline]
pub unsafe fn StoreyOf(kind: BuildingKind, district: District) -> f32 {
(if ((*RealProportions_On.p()) && (kind == BuildingKind::House)) && (((district == District::Town) || (district == District::LowerTown)) || (district == District::HighTown)) { 3.3f32 } else { 0f32 })
}
}
