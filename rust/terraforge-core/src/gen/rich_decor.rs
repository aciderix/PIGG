//! Logic/Settlements/RichDecor.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// RichDecor.cs:12
pub struct RichDecor {}

/// RichDecor.cs:14
pub static RichDecor_On: Lazy<bool> = Lazy::new(|| unsafe { (terraforge_rt::par::GetEnvironmentVariable(&s!("TD_RICH")) != s!("0")) });
impl RichDecor {
/// RichDecor.cs:17
#[inline]
pub unsafe fn Draw(c: NVector2, salt: u32) -> u32 {
let mut h: u32 = ((((m::f32_i32(((c.X * 4f32).floor())) as u32) * 2654435761u32) ^ ((m::f32_i32(((c.Y * 4f32).floor())) as u32) * 2246822519u32)) ^ (salt * 3266489917u32));
h ^= h >> 15i32;
h *= 739982445u32;
h ^= h >> 12i32;
h *= 695872825u32;
h ^= h >> 15i32;
return h;

unreachable!()
}
}
