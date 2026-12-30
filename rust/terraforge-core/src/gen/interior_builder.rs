//! World/InteriorBuilder.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// InteriorBuilder.cs:20
pub struct InteriorBuilder {}

/// InteriorBuilder.cs:52
pub static InteriorBuilder_TileTints: Lazy<Arr<Color>> = Lazy::new(|| unsafe { Arr::<Color>::of([Color::new(0.74f32, 0.55f32, 0.45f32, 1f32), Color::new(0.86f32, 0.8f32, 0.68f32, 1f32), Color::new(0.9f32, 0.87f32, 0.8f32, 1f32), Color::new(0.76f32, 0.75f32, 0.72f32, 1f32), Color::new(0.66f32, 0.65f32, 0.62f32, 1f32), Color::new(0.82f32, 0.72f32, 0.58f32, 1f32)]) });
impl InteriorBuilder {
/// InteriorBuilder.cs:61
#[inline]
pub unsafe fn TileTintIndex(c: NVector2) -> i32 {
let mut hsh: u32 = (m::f32_u32(((c.X * 10f32).round_ties_even() * 73856100f32)) ^ m::f32_u32(((c.Y * 10f32).round_ties_even() * 19349664f32)));
return ((hsh % (((*InteriorBuilder_TileTints.p()).Length()) as u32)) as i32);

unreachable!()
}
}
