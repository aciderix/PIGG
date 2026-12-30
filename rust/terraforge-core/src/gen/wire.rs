//! The bridge's Rust half, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;
use terraforge_rt::wire::*;
use terraforge_rt::wire_plain;

impl WireObj for Building {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.C.p()).put(w); (*v.Dir.p()).put(w); (*v.W.p()).put(w); (*v.D.p()).put(w); (*v.Floors.p()).put(w); (*v.Level.p()).put(w); (*v.DoorSlot.p()).put(w); (*v.Kind.p()).put(w); (*v.District.p()).put(w); (*v.Number.p()).put(w); (*v.Poly.p()).put(w); (*v.Stilts.p()).put(w); (*v.Deck.p()).put(w); (*v.Ruin.p()).put(w); (*v.Owner.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { Building::make() }, |v, r| unsafe { *v.C.p() = Wire::get(r); *v.Dir.p() = Wire::get(r); *v.W.p() = Wire::get(r); *v.D.p() = Wire::get(r); *v.Floors.p() = Wire::get(r); *v.Level.p() = Wire::get(r); *v.DoorSlot.p() = Wire::get(r); *v.Kind.p() = Wire::get(r); *v.District.p() = Wire::get(r); *v.Number.p() = Wire::get(r); *v.Poly.p() = Wire::get(r); *v.Stilts.p() = Wire::get(r); *v.Deck.p() = Wire::get(r); *v.Ruin.p() = Wire::get(r); *v.Owner.p() = Wire::get(r); }) }
}
impl WireObj for EngineCheck_Group {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.Name.p()).put(w); (*v.D.p()).put(w); (*v.F.p()).put(w); (*v.S.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { EngineCheck_Group::make() }, |v, r| unsafe { *v.Name.p() = Wire::get(r); *v.D.p() = Wire::get(r); *v.F.p() = Wire::get(r); *v.S.p() = Wire::get(r); }) }
}
impl WireObj for EngineWork_NodeResult {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.Data.p()).put(w); (*v.Arrays.p()).put(w); (*v.OccVertices.p()).put(w); (*v.OccIndices.p()).put(w); (*v.Cached.p()).put(w); (*v.Stale.p()).put(w); (*v.SampleMs.p()).put(w); (*v.MeshMs.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { EngineWork_NodeResult::make() }, |v, r| unsafe { *v.Data.p() = Wire::get(r); *v.Arrays.p() = Wire::get(r); *v.OccVertices.p() = Wire::get(r); *v.OccIndices.p() = Wire::get(r); *v.Cached.p() = Wire::get(r); *v.Stale.p() = Wire::get(r); *v.SampleMs.p() = Wire::get(r); *v.MeshMs.p() = Wire::get(r); }) }
}
impl WireObj for HydroMesh_Result {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.Rivers.p()).put(w); (*v.RiversFar.p()).put(w); (*v.Lakes.p()).put(w); (*v.Mist.p()).put(w); (*v.Pools.p()).put(w); (*v.Tiles.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { HydroMesh_Result::make() }, |v, r| unsafe { *v.Rivers.p() = Wire::get(r); *v.RiversFar.p() = Wire::get(r); *v.Lakes.p() = Wire::get(r); *v.Mist.p() = Wire::get(r); *v.Pools.p() = Wire::get(r); *v.Tiles.p() = Wire::get(r); }) }
}
impl WireObj for HydroMesh_Tile {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.MinX.p()).put(w); (*v.MinZ.p()).put(w); (*v.MaxX.p()).put(w); (*v.MaxZ.p()).put(w); (*v.Rivers.p()).put(w); (*v.RiversFar.p()).put(w); (*v.Lakes.p()).put(w); (*v.Mist.p()).put(w); (*v.Pools.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { HydroMesh_Tile::make() }, |v, r| unsafe { *v.MinX.p() = Wire::get(r); *v.MinZ.p() = Wire::get(r); *v.MaxX.p() = Wire::get(r); *v.MaxZ.p() = Wire::get(r); *v.Rivers.p() = Wire::get(r); *v.RiversFar.p() = Wire::get(r); *v.Lakes.p() = Wire::get(r); *v.Mist.p() = Wire::get(r); *v.Pools.p() = Wire::get(r); }) }
}
impl WireObj for IslandHydrology {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.ConfluenceFalls.p()).put(w); (*v.Cascades.p()).put(w); (*v.Gx.p()).put(w); (*v.Gz.p()).put(w); (*v.Epoch.p()).put(w); (*v.HasFeatures.p()).put(w); (*v.N.p()).put(w); (*v.X0.p()).put(w); (*v.Z0.p()).put(w); (*v.Cell.p()).put(w); (*v.Delta.p()).put(w); (*v.Ice.p()).put(w); (*v.Lake.p()).put(w); (*v.LakeLevels.p()).put(w); (*v.Height.p()).put(w); (*v.Rain.p()).put(w); (*v.LakeNear.p()).put(w); (*v.Rivers.p()).put(w); (*v.Mists.p()).put(w); (*v.Falls.p()).put(w); (*v.SeaMouths.p()).put(w); (*v.Lobes.p()).put(w); (*v.SnowLine.p()).put(w); (*v.MaxHeight.p()).put(w); (*v.Stats.p()).put(w); (*v.FitStats.p()).put(w); (*v._segs.p()).put(w); (*v._rivAlong.p()).put(w); (*v._rivLevel.p()).put(w); (*v._falls.p()).put(w); (*v._bStart.p()).put(w); (*v._bItems.p()).put(w); (*v._bn.p()).put(w); (*v._bSize.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { IslandHydrology::make() }, |v, r| unsafe { *v.ConfluenceFalls.p() = Wire::get(r); *v.Cascades.p() = Wire::get(r); *v.Gx.p() = Wire::get(r); *v.Gz.p() = Wire::get(r); *v.Epoch.p() = Wire::get(r); *v.HasFeatures.p() = Wire::get(r); *v.N.p() = Wire::get(r); *v.X0.p() = Wire::get(r); *v.Z0.p() = Wire::get(r); *v.Cell.p() = Wire::get(r); *v.Delta.p() = Wire::get(r); *v.Ice.p() = Wire::get(r); *v.Lake.p() = Wire::get(r); *v.LakeLevels.p() = Wire::get(r); *v.Height.p() = Wire::get(r); *v.Rain.p() = Wire::get(r); *v.LakeNear.p() = Wire::get(r); *v.Rivers.p() = Wire::get(r); *v.Mists.p() = Wire::get(r); *v.Falls.p() = Wire::get(r); *v.SeaMouths.p() = Wire::get(r); *v.Lobes.p() = Wire::get(r); *v.SnowLine.p() = Wire::get(r); *v.MaxHeight.p() = Wire::get(r); *v.Stats.p() = Wire::get(r); *v.FitStats.p() = Wire::get(r); *v._segs.p() = Wire::get(r); *v._rivAlong.p() = Wire::get(r); *v._rivLevel.p() = Wire::get(r); *v._falls.p() = Wire::get(r); *v._bStart.p() = Wire::get(r); *v._bItems.p() = Wire::get(r); *v._bn.p() = Wire::get(r); *v._bSize.p() = Wire::get(r); }) }
}
impl WireObj for IslandModels_Model {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.Id.p()).put(w); (*v.Name.p()).put(w); (*v.Type.p()).put(w); (*v.TypeLabel.p()).put(w); (*v.Z.p()).put(w); (*v.ZMin.p()).put(w); (*v.ZMax.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { IslandModels_Model::make() }, |v, r| unsafe { *v.Id.p() = Wire::get(r); *v.Name.p() = Wire::get(r); *v.Type.p() = Wire::get(r); *v.TypeLabel.p() = Wire::get(r); *v.Z.p() = Wire::get(r); *v.ZMin.p() = Wire::get(r); *v.ZMax.p() = Wire::get(r); }) }
}
impl WireObj for KitChunk {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.Ix.p()).put(w); (*v.Iz.p()).put(w); (*v.Insts.p()).put(w); (*v.Geo.p()).put(w); (*v.Centre.p()).put(w); (*v.Buildings.p()).put(w); (*v.Extra.p()).put(w); (*v.QuarterExtra.p()).put(w); (*v.SquareExtra.p()).put(w); (*v.Wood.p()).put(w); (*v.WoodBase.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { KitChunk::make() }, |v, r| unsafe { *v.Ix.p() = Wire::get(r); *v.Iz.p() = Wire::get(r); *v.Insts.p() = Wire::get(r); *v.Geo.p() = Wire::get(r); *v.Centre.p() = Wire::get(r); *v.Buildings.p() = Wire::get(r); *v.Extra.p() = Wire::get(r); *v.QuarterExtra.p() = Wire::get(r); *v.SquareExtra.p() = Wire::get(r); *v.Wood.p() = Wire::get(r); *v.WoodBase.p() = Wire::get(r); }) }
}
impl WireObj for KitDoor {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.Id.p()).put(w); (*v.Piece.p()).put(w); (*v.Closed.p()).put(w); (*v.Swing.p()).put(w); (*v.Width.p()).put(w); (*v.Height.p()).put(w); (*v.Base.p()).put(w); (*v.VOff.p()).put(w); (*v.Tint.p()).put(w); (*v.Paint.p()).put(w); (*v.Centre.p()).put(w); (*v.Wood.p()).put(w); (*v.House.p()).put(w); (*v.Gate.p()).put(w); (*v.Pair.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { KitDoor::make() }, |v, r| unsafe { *v.Id.p() = Wire::get(r); *v.Piece.p() = Wire::get(r); *v.Closed.p() = Wire::get(r); *v.Swing.p() = Wire::get(r); *v.Width.p() = Wire::get(r); *v.Height.p() = Wire::get(r); *v.Base.p() = Wire::get(r); *v.VOff.p() = Wire::get(r); *v.Tint.p() = Wire::get(r); *v.Paint.p() = Wire::get(r); *v.Centre.p() = Wire::get(r); *v.Wood.p() = Wire::get(r); *v.House.p() = Wire::get(r); *v.Gate.p() = Wire::get(r); *v.Pair.p() = Wire::get(r); }) }
}
impl WireObj for KitGeo {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.V.p()).put(w); (*v.N.p()).put(w); (*v.Uv.p()).put(w); (*v.Uv2.p()).put(w); (*v.Tint.p()).put(w); (*v.Centre.p()).put(w); (*v.Paint.p()).put(w); (*v.NearOnly.p()).put(w); (*v.MidOnly.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { KitGeo::make() }, |v, r| unsafe { *v.V.p() = Wire::get(r); *v.N.p() = Wire::get(r); *v.Uv.p() = Wire::get(r); *v.Uv2.p() = Wire::get(r); *v.Tint.p() = Wire::get(r); *v.Centre.p() = Wire::get(r); *v.Paint.p() = Wire::get(r); *v.NearOnly.p() = Wire::get(r); *v.MidOnly.p() = Wire::get(r); }) }
}
impl WireObj for KitHouse {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.Index.p()).put(w); (*v.B.p()).put(w); (*v.Poly.p()).put(w); (*v.Reversed.p()).put(w); (*v.Front.p()).put(w); (*v.FloorY.p()).put(w); (*v.Storey.p()).put(w); (*v.Psy.p()).put(w); (*v.Floors.p()).put(w); (*v.Wood.p()).put(w); (*v.Planks.p()).put(w); (*v.Tint.p()).put(w); (*v.Paint.p()).put(w); (*v.Openings.p()).put(w); (*v.DoorXf.p()).put(w); (*v.DoorPiece.p()).put(w); (*v.LeafPiece.p()).put(w); (*v.DoorAt.p()).put(w); (*v.DoorOut.p()).put(w); (*v.Door.p()).put(w); (*v.DoorHalf.p()).put(w); (*v.DoorHeight.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { KitHouse::make() }, |v, r| unsafe { *v.Index.p() = Wire::get(r); *v.B.p() = Wire::get(r); *v.Poly.p() = Wire::get(r); *v.Reversed.p() = Wire::get(r); *v.Front.p() = Wire::get(r); *v.FloorY.p() = Wire::get(r); *v.Storey.p() = Wire::get(r); *v.Psy.p() = Wire::get(r); *v.Floors.p() = Wire::get(r); *v.Wood.p() = Wire::get(r); *v.Planks.p() = Wire::get(r); *v.Tint.p() = Wire::get(r); *v.Paint.p() = Wire::get(r); *v.Openings.p() = Wire::get(r); *v.DoorXf.p() = Wire::get(r); *v.DoorPiece.p() = Wire::get(r); *v.LeafPiece.p() = Wire::get(r); *v.DoorAt.p() = Wire::get(r); *v.DoorOut.p() = Wire::get(r); *v.Door.p() = Wire::get(r); *v.DoorHalf.p() = Wire::get(r); *v.DoorHeight.p() = Wire::get(r); }) }
}
impl Wire for KitInst {
fn put(&self, w: &mut Out) { self.Piece.put(w); self.Xf.put(w); self.Tint.put(w); self.Paint.put(w); self.Base.put(w); self.VOff.put(w); self.Centre.put(w); self.Door.put(w); self.WorldUv.put(w); self.UOff.put(w); self.Deal.put(w); self.Leaf.put(w); self.House.put(w); self.Skin.put(w); self.Afloat.put(w); self.WinAt.put(w); self.WinIn.put(w); self.WinStorey.put(w); }
fn get(r: &mut In) -> Self { unsafe { let mut v: KitInst = zero(); v.Piece = Wire::get(r); v.Xf = Wire::get(r); v.Tint = Wire::get(r); v.Paint = Wire::get(r); v.Base = Wire::get(r); v.VOff = Wire::get(r); v.Centre = Wire::get(r); v.Door = Wire::get(r); v.WorldUv = Wire::get(r); v.UOff = Wire::get(r); v.Deal = Wire::get(r); v.Leaf = Wire::get(r); v.House = Wire::get(r); v.Skin = Wire::get(r); v.Afloat = Wire::get(r); v.WinAt = Wire::get(r); v.WinIn = Wire::get(r); v.WinStorey = Wire::get(r); v } }
}
impl WireObj for NaturePlacement_Square {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.Ix.p()).put(w); (*v.Iz.p()).put(w); (*v.Chunk.p()).put(w); (*v.Walk.p()).put(w); (*v.Casters.p()).put(w); (*v.Things.p()).put(w); (*v.Groups.p()).put(w); (*v.Tall.p()).put(w); (*v.Low.p()).put(w); (*v.Seen.p()).put(w); (*v.Notes.p()).put(w); (*v.Lo.p()).put(w); (*v.Hi.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { NaturePlacement_Square::make() }, |v, r| unsafe { *v.Ix.p() = Wire::get(r); *v.Iz.p() = Wire::get(r); *v.Chunk.p() = Wire::get(r); *v.Walk.p() = Wire::get(r); *v.Casters.p() = Wire::get(r); *v.Things.p() = Wire::get(r); *v.Groups.p() = Wire::get(r); *v.Tall.p() = Wire::get(r); *v.Low.p() = Wire::get(r); *v.Seen.p() = Wire::get(r); *v.Notes.p() = Wire::get(r); *v.Lo.p() = Wire::get(r); *v.Hi.p() = Wire::get(r); }) }
}
impl WireObj for PlaceGround {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.X0.p()).put(w); (*v.Z0.p()).put(w); (*v.Cell.p()).put(w); (*v.W.p()).put(w); (*v.H.p()).put(w); (*v.Levels.p()).put(w); (*v.Room.p()).put(w); (*v.Carve.p()).put(w); (*v.Base.p()).put(w); (*v.LevelH.p()).put(w); (*v.Name.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { PlaceGround::make() }, |v, r| unsafe { *v.X0.p() = Wire::get(r); *v.Z0.p() = Wire::get(r); *v.Cell.p() = Wire::get(r); *v.W.p() = Wire::get(r); *v.H.p() = Wire::get(r); *v.Levels.p() = Wire::get(r); *v.Room.p() = Wire::get(r); *v.Carve.p() = Wire::get(r); *v.Base.p() = Wire::get(r); *v.LevelH.p() = Wire::get(r); *v.Name.p() = Wire::get(r); }) }
}
impl WireObj for RiverForm_Form {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.WidthK.p()).put(w); (*v.DepthK.p()).put(w); (*v.LevelOff.p()).put(w); (*v.SlopeK.p()).put(w); (*v.Alt.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { RiverForm_Form::make() }, |v, r| unsafe { *v.WidthK.p() = Wire::get(r); *v.DepthK.p() = Wire::get(r); *v.LevelOff.p() = Wire::get(r); *v.SlopeK.p() = Wire::get(r); *v.Alt.p() = Wire::get(r); }) }
}
impl WireObj for RiverLine {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.X.p()).put(w); (*v.Z.p()).put(w); (*v.W.p()).put(w); (*v.Width.p()).put(w); (*v.Slope.p()).put(w); (*v.Foam.p()).put(w); (*v.Along.p()).put(w); (*v.Braid.p()).put(w); (*v.Curv.p()).put(w); (*v.Still.p()).put(w); (*v.JoinWidth.p()).put(w); (*v.JoinTo.p()).put(w); (*v.JoinK.p()).put(w); (*v.JoinCell.p()).put(w); (*v.Form.p()).put(w); (*v.SeaFade.p()).put(w); (*v.ToSea.p()).put(w); (*v.Bed.p()).put(w); (*v.Orig.p()).put(w); (*v.FallId.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { RiverLine::make() }, |v, r| unsafe { *v.X.p() = Wire::get(r); *v.Z.p() = Wire::get(r); *v.W.p() = Wire::get(r); *v.Width.p() = Wire::get(r); *v.Slope.p() = Wire::get(r); *v.Foam.p() = Wire::get(r); *v.Along.p() = Wire::get(r); *v.Braid.p() = Wire::get(r); *v.Curv.p() = Wire::get(r); *v.Still.p() = Wire::get(r); *v.JoinWidth.p() = Wire::get(r); *v.JoinTo.p() = Wire::get(r); *v.JoinK.p() = Wire::get(r); *v.JoinCell.p() = Wire::get(r); *v.Form.p() = Wire::get(r); *v.SeaFade.p() = Wire::get(r); *v.ToSea.p() = Wire::get(r); *v.Bed.p() = Wire::get(r); *v.Orig.p() = Wire::get(r); *v.FallId.p() = Wire::get(r); }) }
}
impl WireObj for SkeletonRelief {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.N.p()).put(w); (*v.H.p()).put(w); (*v.CenterX.p()).put(w); (*v.CenterZ.p()).put(w); (*v.MaxHeight.p()).put(w); (*v.LandRadius.p()).put(w); (*v.AreaKm2.p()).put(w); (*v.Centres.p()).put(w); (*v.HeightTarget.p()).put(w); (*v.Removed.p()).put(w); (*v.Seconds.p()).put(w); (*v.Source.p()).put(w); (*v.Rugged.p()).put(w); (*v.HasCaldera.p()).put(w); (*v.CraterLake.p()).put(w); (*v.Spectacle.p()).put(w); (*v.ValleyLakeCount.p()).put(w); (*v.FromGameRelief.p()).put(w); (*v.GameLakeCount.p()).put(w); (*v.Piste.p()).put(w); (*v.QStepUsed.p()).put(w); (*v.Model.p()).put(w); (*v._hash.p()).put(w); (*v.Flows.p()).put(w); (*v.Cones.p()).put(w); (*v.OldRemoved.p()).put(w); (*v.YoungRemoved.p()).put(w); (*v.Timings.p()).put(w); (*v.ErodeSteps1.p()).put(w); (*v.ErodeSteps2.p()).put(w); (*v.FlowCalls.p()).put(w); (*v.FlowSeconds.p()).put(w); (*v.YoungTopX.p()).put(w); (*v.YoungTopZ.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { SkeletonRelief::make() }, |v, r| unsafe { *v.N.p() = Wire::get(r); *v.H.p() = Wire::get(r); *v.CenterX.p() = Wire::get(r); *v.CenterZ.p() = Wire::get(r); *v.MaxHeight.p() = Wire::get(r); *v.LandRadius.p() = Wire::get(r); *v.AreaKm2.p() = Wire::get(r); *v.Centres.p() = Wire::get(r); *v.HeightTarget.p() = Wire::get(r); *v.Removed.p() = Wire::get(r); *v.Seconds.p() = Wire::get(r); *v.Source.p() = Wire::get(r); *v.Rugged.p() = Wire::get(r); *v.HasCaldera.p() = Wire::get(r); *v.CraterLake.p() = Wire::get(r); *v.Spectacle.p() = Wire::get(r); *v.ValleyLakeCount.p() = Wire::get(r); *v.FromGameRelief.p() = Wire::get(r); *v.GameLakeCount.p() = Wire::get(r); *v.Piste.p() = Wire::get(r); *v.QStepUsed.p() = Wire::get(r); *v.Model.p() = Wire::get(r); *v._hash.p() = Wire::get(r); *v.Flows.p() = Wire::get(r); *v.Cones.p() = Wire::get(r); *v.OldRemoved.p() = Wire::get(r); *v.YoungRemoved.p() = Wire::get(r); *v.Timings.p() = Wire::get(r); *v.ErodeSteps1.p() = Wire::get(r); *v.ErodeSteps2.p() = Wire::get(r); *v.FlowCalls.p() = Wire::get(r); *v.FlowSeconds.p() = Wire::get(r); *v.YoungTopX.p() = Wire::get(r); *v.YoungTopZ.p() = Wire::get(r); }) }
}
impl WireObj for TerrainNodeData {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.CenterX.p()).put(w); (*v.CenterZ.p()).put(w); (*v.Size.p()).put(w); (*v.N.p()).put(w); (*v.Ring.p()).put(w); (*v.IsEmpty.p()).put(w); (*v.MinHeight.p()).put(w); (*v.MaxHeight.p()).put(w); (*v.Heights.p()).put(w); (*v.Dominant.p()).put(w); (*v.Surfaces.p()).put(w); (*v.Default.p()).put(w); (*v.Ice.p()).put(w); (*v.Wet.p()).put(w); (*v.Bar.p()).put(w); (*v.Top.p()).put(w); (*v.Place.p()).put(w); (*v.MissingHydro.p()).put(w); (*v.MissingKeys.p()).put(w); (*v._steep.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { TerrainNodeData::make() }, |v, r| unsafe { *v.CenterX.p() = Wire::get(r); *v.CenterZ.p() = Wire::get(r); *v.Size.p() = Wire::get(r); *v.N.p() = Wire::get(r); *v.Ring.p() = Wire::get(r); *v.IsEmpty.p() = Wire::get(r); *v.MinHeight.p() = Wire::get(r); *v.MaxHeight.p() = Wire::get(r); *v.Heights.p() = Wire::get(r); *v.Dominant.p() = Wire::get(r); *v.Surfaces.p() = Wire::get(r); *v.Default.p() = Wire::get(r); *v.Ice.p() = Wire::get(r); *v.Wet.p() = Wire::get(r); *v.Bar.p() = Wire::get(r); *v.Top.p() = Wire::get(r); *v.Place.p() = Wire::get(r); *v.MissingHydro.p() = Wire::get(r); *v.MissingKeys.p() = Wire::get(r); *v._steep.p() = Wire::get(r); }) }
}
impl WireObj for TownKit_Piece {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.V.p()).put(w); (*v.N.p()).put(w); (*v.T.p()).put(w); (*v.Uv.p()).put(w); (*v.Uv2.p()).put(w); (*v.I.p()).put(w); (*v.Box.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { TownKit_Piece::make() }, |v, r| unsafe { *v.V.p() = Wire::get(r); *v.N.p() = Wire::get(r); *v.T.p() = Wire::get(r); *v.Uv.p() = Wire::get(r); *v.Uv2.p() = Wire::get(r); *v.I.p() = Wire::get(r); *v.Box.p() = Wire::get(r); }) }
}
impl WireObj for VegSpecies {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.Name.p()).put(w); (*v.Layer.p()).put(w); (*v.Variants.p()).put(w); (*v.LeafTexture.p()).put(w); (*v.BarkTexture.p()).put(w); (*v.HasLods.p()).put(w); (*v.BillboardSuffix.p()).put(w); (*v.Density.p()).put(w); (*v.ScaleMin.p()).put(w); (*v.ScaleMax.p()).put(w); (*v.MaxSlope.p()).put(w); (*v.MinHeight.p()).put(w); (*v.MinAltFrac.p()).put(w); (*v.MaxAltFrac.p()).put(w); (*v.Forest.p()).put(w); (*v.SinkDepth.p()).put(w); (*v.AtlasCells.p()).put(w); (*v.Habitat.p()).put(w); (*v.Prop.p()).put(w); (*v.VSize.p()).put(w); (*v.VHeight.p()).put(w); (*v.Tilt.p()).put(w); (*v.Stretch.p()).put(w); (*v.Roll.p()).put(w); (*v.Spin.p()).put(w); (*v.Moss.p()).put(w); (*v.PropSet.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { VegSpecies::make() }, |v, r| unsafe { *v.Name.p() = Wire::get(r); *v.Layer.p() = Wire::get(r); *v.Variants.p() = Wire::get(r); *v.LeafTexture.p() = Wire::get(r); *v.BarkTexture.p() = Wire::get(r); *v.HasLods.p() = Wire::get(r); *v.BillboardSuffix.p() = Wire::get(r); *v.Density.p() = Wire::get(r); *v.ScaleMin.p() = Wire::get(r); *v.ScaleMax.p() = Wire::get(r); *v.MaxSlope.p() = Wire::get(r); *v.MinHeight.p() = Wire::get(r); *v.MinAltFrac.p() = Wire::get(r); *v.MaxAltFrac.p() = Wire::get(r); *v.Forest.p() = Wire::get(r); *v.SinkDepth.p() = Wire::get(r); *v.AtlasCells.p() = Wire::get(r); *v.Habitat.p() = Wire::get(r); *v.Prop.p() = Wire::get(r); *v.VSize.p() = Wire::get(r); *v.VHeight.p() = Wire::get(r); *v.Tilt.p() = Wire::get(r); *v.Stretch.p() = Wire::get(r); *v.Roll.p() = Wire::get(r); *v.Spin.p() = Wire::get(r); *v.Moss.p() = Wire::get(r); *v.PropSet.p() = Wire::get(r); }) }
}
impl WireObj for VegetationPlacement_Result {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.Instances.p()).put(w); (*v.Count.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { VegetationPlacement_Result::make() }, |v, r| unsafe { *v.Instances.p() = Wire::get(r); *v.Count.p() = Wire::get(r); }) }
}
impl WireObj for WalkMap {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v._solids.p()).put(w); (*v._floors.p()).put(w); (*v._solidGrid.p()).put(w); (*v._floorGrid.p()).put(w); (*v.Owner.p()).put(w); (*v.Open.p()).put(w); (*v.Inner.p()).put(w); (*v._seen.p()).put(w); (*v._near.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { WalkMap::make() }, |v, r| unsafe { *v._solids.p() = Wire::get(r); *v._floors.p() = Wire::get(r); *v._solidGrid.p() = Wire::get(r); *v._floorGrid.p() = Wire::get(r); *v.Owner.p() = Wire::get(r); *v.Open.p() = Wire::get(r); *v.Inner.p() = Wire::get(r); *v._seen.p() = Wire::get(r); *v._near.p() = Wire::get(r); }) }
}
impl Wire for WalkMap_Solid {
fn put(&self, w: &mut Out) { self.Poly.put(w); self.C.put(w); self.R.put(w); self.Y0.put(w); self.Y1.put(w); self.Owner.put(w); }
fn get(r: &mut In) -> Self { unsafe { let mut v: WalkMap_Solid = zero(); v.Poly = Wire::get(r); v.C = Wire::get(r); v.R = Wire::get(r); v.Y0 = Wire::get(r); v.Y1 = Wire::get(r); v.Owner = Wire::get(r); v } }
}
impl WireObj for WorldParams {
fn put_ref(o: &Ref<Self>, w: &mut Out) { w.obj(o, |v, w| unsafe { (*v.gridSize.p()).put(w); (*v.oceanRatio.p()).put(w); (*v.sandbankRatio.p()).put(w); (*v.islandSeparation.p()).put(w); (*v.islandDensity.p()).put(w); (*v.smallIslandRatio.p()).put(w); (*v.mediumIslandRatio.p()).put(w); (*v.largeIslandRatio.p()).put(w); (*v.megaIslandRatio.p()).put(w); (*v.small_radiusMin.p()).put(w); (*v.small_radiusMax.p()).put(w); (*v.small_stepHeightMin.p()).put(w); (*v.small_stepHeightMax.p()).put(w); (*v.small_beachScaleMin.p()).put(w); (*v.small_beachScaleMax.p()).put(w); (*v.small_heightGainMin.p()).put(w); (*v.small_heightGainMax.p()).put(w); (*v.small_bandContrastMin.p()).put(w); (*v.small_bandContrastMax.p()).put(w); (*v.small_shoreBlendMin.p()).put(w); (*v.small_shoreBlendMax.p()).put(w); (*v.small_noiseAmpMin.p()).put(w); (*v.small_noiseAmpMax.p()).put(w); (*v.small_mountainAmpMin.p()).put(w); (*v.small_mountainAmpMax.p()).put(w); (*v.small_mountainCountMin.p()).put(w); (*v.small_mountainCountMax.p()).put(w); (*v.small_mountainSigmaMin.p()).put(w); (*v.small_mountainSigmaMax.p()).put(w); (*v.small_mountainDeformMin.p()).put(w); (*v.small_mountainDeformMax.p()).put(w); (*v.small_vegetationHeightMin.p()).put(w); (*v.small_vegetationHeightMax.p()).put(w); (*v.medium_radiusMin.p()).put(w); (*v.medium_radiusMax.p()).put(w); (*v.medium_stepHeightMin.p()).put(w); (*v.medium_stepHeightMax.p()).put(w); (*v.medium_beachScaleMin.p()).put(w); (*v.medium_beachScaleMax.p()).put(w); (*v.medium_heightGainMin.p()).put(w); (*v.medium_heightGainMax.p()).put(w); (*v.medium_bandContrastMin.p()).put(w); (*v.medium_bandContrastMax.p()).put(w); (*v.medium_shoreBlendMin.p()).put(w); (*v.medium_shoreBlendMax.p()).put(w); (*v.medium_noiseAmpMin.p()).put(w); (*v.medium_noiseAmpMax.p()).put(w); (*v.medium_mountainAmpMin.p()).put(w); (*v.medium_mountainAmpMax.p()).put(w); (*v.medium_mountainCountMin.p()).put(w); (*v.medium_mountainCountMax.p()).put(w); (*v.medium_mountainSigmaMin.p()).put(w); (*v.medium_mountainSigmaMax.p()).put(w); (*v.medium_mountainDeformMin.p()).put(w); (*v.medium_mountainDeformMax.p()).put(w); (*v.medium_vegetationHeightMin.p()).put(w); (*v.medium_vegetationHeightMax.p()).put(w); (*v.large_radiusMin.p()).put(w); (*v.large_radiusMax.p()).put(w); (*v.large_stepHeightMin.p()).put(w); (*v.large_stepHeightMax.p()).put(w); (*v.large_beachScaleMin.p()).put(w); (*v.large_beachScaleMax.p()).put(w); (*v.large_heightGainMin.p()).put(w); (*v.large_heightGainMax.p()).put(w); (*v.large_bandContrastMin.p()).put(w); (*v.large_bandContrastMax.p()).put(w); (*v.large_shoreBlendMin.p()).put(w); (*v.large_shoreBlendMax.p()).put(w); (*v.large_noiseAmpMin.p()).put(w); (*v.large_noiseAmpMax.p()).put(w); (*v.large_mountainAmpMin.p()).put(w); (*v.large_mountainAmpMax.p()).put(w); (*v.large_mountainCountMin.p()).put(w); (*v.large_mountainCountMax.p()).put(w); (*v.large_mountainSigmaMin.p()).put(w); (*v.large_mountainSigmaMax.p()).put(w); (*v.large_mountainDeformMin.p()).put(w); (*v.large_mountainDeformMax.p()).put(w); (*v.large_vegetationHeightMin.p()).put(w); (*v.large_vegetationHeightMax.p()).put(w); (*v.mega_radiusMin.p()).put(w); (*v.mega_radiusMax.p()).put(w); (*v.mega_stepHeightMin.p()).put(w); (*v.mega_stepHeightMax.p()).put(w); (*v.mega_beachScaleMin.p()).put(w); (*v.mega_beachScaleMax.p()).put(w); (*v.mega_heightGainMin.p()).put(w); (*v.mega_heightGainMax.p()).put(w); (*v.mega_bandContrastMin.p()).put(w); (*v.mega_bandContrastMax.p()).put(w); (*v.mega_shoreBlendMin.p()).put(w); (*v.mega_shoreBlendMax.p()).put(w); (*v.mega_noiseAmpMin.p()).put(w); (*v.mega_noiseAmpMax.p()).put(w); (*v.mega_mountainAmpMin.p()).put(w); (*v.mega_mountainAmpMax.p()).put(w); (*v.mega_mountainCountMin.p()).put(w); (*v.mega_mountainCountMax.p()).put(w); (*v.mega_mountainSigmaMin.p()).put(w); (*v.mega_mountainSigmaMax.p()).put(w); (*v.mega_mountainDeformMin.p()).put(w); (*v.mega_mountainDeformMax.p()).put(w); (*v.mega_vegetationHeightMin.p()).put(w); (*v.mega_vegetationHeightMax.p()).put(w); (*v.edges.p()).put(w); (*v.hexR.p()).put(w); (*v.hexGap.p()).put(w); (*v.maxSlope.p()).put(w); (*v.grassThresh.p()).put(w); (*v.beachGrassBlend.p()).put(w); (*v.fractalNoiseEnabled.p()).put(w); (*v.fractalNoiseOctaves.p()).put(w); (*v.fractalNoiseScale.p()).put(w); (*v.fractalNoiseLacunarity.p()).put(w); (*v.fractalNoisePersistence.p()).put(w); (*v.fractalNoiseAmplitude.p()).put(w); (*v.fractalNoiseUnderwaterSmoothness.p()).put(w); (*v.ridgedEnabled.p()).put(w); (*v.ridgedScale.p()).put(w); (*v.ridgedH.p()).put(w); (*v.ridgedOctaves.p()).put(w); (*v.ridgedOffset.p()).put(w); (*v.ridgedGain.p()).put(w); (*v.ridgedIntensity.p()).put(w); (*v.chunkRenderDistance.p()).put(w); }) }
fn get_ref(r: &mut In) -> Ref<Self> { r.obj(|| unsafe { WorldParams::make() }, |v, r| unsafe { *v.gridSize.p() = Wire::get(r); *v.oceanRatio.p() = Wire::get(r); *v.sandbankRatio.p() = Wire::get(r); *v.islandSeparation.p() = Wire::get(r); *v.islandDensity.p() = Wire::get(r); *v.smallIslandRatio.p() = Wire::get(r); *v.mediumIslandRatio.p() = Wire::get(r); *v.largeIslandRatio.p() = Wire::get(r); *v.megaIslandRatio.p() = Wire::get(r); *v.small_radiusMin.p() = Wire::get(r); *v.small_radiusMax.p() = Wire::get(r); *v.small_stepHeightMin.p() = Wire::get(r); *v.small_stepHeightMax.p() = Wire::get(r); *v.small_beachScaleMin.p() = Wire::get(r); *v.small_beachScaleMax.p() = Wire::get(r); *v.small_heightGainMin.p() = Wire::get(r); *v.small_heightGainMax.p() = Wire::get(r); *v.small_bandContrastMin.p() = Wire::get(r); *v.small_bandContrastMax.p() = Wire::get(r); *v.small_shoreBlendMin.p() = Wire::get(r); *v.small_shoreBlendMax.p() = Wire::get(r); *v.small_noiseAmpMin.p() = Wire::get(r); *v.small_noiseAmpMax.p() = Wire::get(r); *v.small_mountainAmpMin.p() = Wire::get(r); *v.small_mountainAmpMax.p() = Wire::get(r); *v.small_mountainCountMin.p() = Wire::get(r); *v.small_mountainCountMax.p() = Wire::get(r); *v.small_mountainSigmaMin.p() = Wire::get(r); *v.small_mountainSigmaMax.p() = Wire::get(r); *v.small_mountainDeformMin.p() = Wire::get(r); *v.small_mountainDeformMax.p() = Wire::get(r); *v.small_vegetationHeightMin.p() = Wire::get(r); *v.small_vegetationHeightMax.p() = Wire::get(r); *v.medium_radiusMin.p() = Wire::get(r); *v.medium_radiusMax.p() = Wire::get(r); *v.medium_stepHeightMin.p() = Wire::get(r); *v.medium_stepHeightMax.p() = Wire::get(r); *v.medium_beachScaleMin.p() = Wire::get(r); *v.medium_beachScaleMax.p() = Wire::get(r); *v.medium_heightGainMin.p() = Wire::get(r); *v.medium_heightGainMax.p() = Wire::get(r); *v.medium_bandContrastMin.p() = Wire::get(r); *v.medium_bandContrastMax.p() = Wire::get(r); *v.medium_shoreBlendMin.p() = Wire::get(r); *v.medium_shoreBlendMax.p() = Wire::get(r); *v.medium_noiseAmpMin.p() = Wire::get(r); *v.medium_noiseAmpMax.p() = Wire::get(r); *v.medium_mountainAmpMin.p() = Wire::get(r); *v.medium_mountainAmpMax.p() = Wire::get(r); *v.medium_mountainCountMin.p() = Wire::get(r); *v.medium_mountainCountMax.p() = Wire::get(r); *v.medium_mountainSigmaMin.p() = Wire::get(r); *v.medium_mountainSigmaMax.p() = Wire::get(r); *v.medium_mountainDeformMin.p() = Wire::get(r); *v.medium_mountainDeformMax.p() = Wire::get(r); *v.medium_vegetationHeightMin.p() = Wire::get(r); *v.medium_vegetationHeightMax.p() = Wire::get(r); *v.large_radiusMin.p() = Wire::get(r); *v.large_radiusMax.p() = Wire::get(r); *v.large_stepHeightMin.p() = Wire::get(r); *v.large_stepHeightMax.p() = Wire::get(r); *v.large_beachScaleMin.p() = Wire::get(r); *v.large_beachScaleMax.p() = Wire::get(r); *v.large_heightGainMin.p() = Wire::get(r); *v.large_heightGainMax.p() = Wire::get(r); *v.large_bandContrastMin.p() = Wire::get(r); *v.large_bandContrastMax.p() = Wire::get(r); *v.large_shoreBlendMin.p() = Wire::get(r); *v.large_shoreBlendMax.p() = Wire::get(r); *v.large_noiseAmpMin.p() = Wire::get(r); *v.large_noiseAmpMax.p() = Wire::get(r); *v.large_mountainAmpMin.p() = Wire::get(r); *v.large_mountainAmpMax.p() = Wire::get(r); *v.large_mountainCountMin.p() = Wire::get(r); *v.large_mountainCountMax.p() = Wire::get(r); *v.large_mountainSigmaMin.p() = Wire::get(r); *v.large_mountainSigmaMax.p() = Wire::get(r); *v.large_mountainDeformMin.p() = Wire::get(r); *v.large_mountainDeformMax.p() = Wire::get(r); *v.large_vegetationHeightMin.p() = Wire::get(r); *v.large_vegetationHeightMax.p() = Wire::get(r); *v.mega_radiusMin.p() = Wire::get(r); *v.mega_radiusMax.p() = Wire::get(r); *v.mega_stepHeightMin.p() = Wire::get(r); *v.mega_stepHeightMax.p() = Wire::get(r); *v.mega_beachScaleMin.p() = Wire::get(r); *v.mega_beachScaleMax.p() = Wire::get(r); *v.mega_heightGainMin.p() = Wire::get(r); *v.mega_heightGainMax.p() = Wire::get(r); *v.mega_bandContrastMin.p() = Wire::get(r); *v.mega_bandContrastMax.p() = Wire::get(r); *v.mega_shoreBlendMin.p() = Wire::get(r); *v.mega_shoreBlendMax.p() = Wire::get(r); *v.mega_noiseAmpMin.p() = Wire::get(r); *v.mega_noiseAmpMax.p() = Wire::get(r); *v.mega_mountainAmpMin.p() = Wire::get(r); *v.mega_mountainAmpMax.p() = Wire::get(r); *v.mega_mountainCountMin.p() = Wire::get(r); *v.mega_mountainCountMax.p() = Wire::get(r); *v.mega_mountainSigmaMin.p() = Wire::get(r); *v.mega_mountainSigmaMax.p() = Wire::get(r); *v.mega_mountainDeformMin.p() = Wire::get(r); *v.mega_mountainDeformMax.p() = Wire::get(r); *v.mega_vegetationHeightMin.p() = Wire::get(r); *v.mega_vegetationHeightMax.p() = Wire::get(r); *v.edges.p() = Wire::get(r); *v.hexR.p() = Wire::get(r); *v.hexGap.p() = Wire::get(r); *v.maxSlope.p() = Wire::get(r); *v.grassThresh.p() = Wire::get(r); *v.beachGrassBlend.p() = Wire::get(r); *v.fractalNoiseEnabled.p() = Wire::get(r); *v.fractalNoiseOctaves.p() = Wire::get(r); *v.fractalNoiseScale.p() = Wire::get(r); *v.fractalNoiseLacunarity.p() = Wire::get(r); *v.fractalNoisePersistence.p() = Wire::get(r); *v.fractalNoiseAmplitude.p() = Wire::get(r); *v.fractalNoiseUnderwaterSmoothness.p() = Wire::get(r); *v.ridgedEnabled.p() = Wire::get(r); *v.ridgedScale.p() = Wire::get(r); *v.ridgedH.p() = Wire::get(r); *v.ridgedOctaves.p() = Wire::get(r); *v.ridgedOffset.p() = Wire::get(r); *v.ridgedGain.p() = Wire::get(r); *v.ridgedIntensity.p() = Wire::get(r); *v.chunkRenderDistance.p() = Wire::get(r); }) }
}
impl Wire for BuildingKind { const BULK: bool = true; fn put(&self, w: &mut Out) { self.0.put(w) } fn get(r: &mut In) -> Self { BuildingKind(Wire::get(r)) } }
wire_plain! { CellClassification_CellInfo { type_, noise } }
impl Wire for CellType { const BULK: bool = true; fn put(&self, w: &mut Out) { self.0.put(w) } fn get(r: &mut In) -> Self { CellType(Wire::get(r)) } }
wire_plain! { DeltaLobe { Cx, Cz, Tx, Tz, Ra, Rc } }
impl Wire for District { const BULK: bool = true; fn put(&self, w: &mut Out) { self.0.put(w) } fn get(r: &mut In) -> Self { District(Wire::get(r)) } }
wire_plain! { GenExperiments_StripeCell { Cx, Cz, Seed, L, Run, Known, Ok, Px, Pz, Sg, Sgx, Sgz, Flat, Turn } }
wire_plain! { InteriorPlanner_Box { A0, B0, A1, B1 } }
wire_plain! { IslandHydrology_Seg { Ax, Az, Bx, Bz, Wa, Wb, Ha, Hb, Oa, Ob, F, Sl, Ka, Kb, Ba, Bb, Aa, Ab, R, K, Mx, Mz, Keep, Self_, O, Top, A, C, Lo, Hi, LoT, HiT } }
wire_plain! { IslandLocalParams { radius, stepHeight, beachScale, heightGain, bandContrast, shoreBlend, noiseAmp, mountainAmp, mountainCount, mountainSigma, mountainDeform, vegetationHeight, transitionWidth, slopeSensitivity, maxHexHeight, edges, hexR, hexGap, maxSlope, grassThresh, beachGrassBlend, sandbankMode, heightScale } }
wire_plain! { IslandSurface { stepHeight, beachScale, vegetationHeight, maxHexHeight, grassThresh, maxSlope, sandbank } }
wire_plain! { KitOpening { Edge, Storey, S0, Width, Kind } }
wire_plain! { MegaPack_Level { Verts, Indices, At, Box, UvLo, UvHi, HLo, HHi } }
wire_plain! { MistPoint { X, Z, Y, Size } }
wire_plain! { MountainUtils_MountainPreset { f1, f2, nf, a1, a2, na } }
wire_plain! { MountainUtils_MountainResult { height, peakAmplitude } }
wire_plain! { NaturePlacement_Spot { H, Slope, Dx, Dz, Water, Bank, Flow, Wet, Ice, Bar, Isl, Ok } }
impl Wire for OpeningKind { const BULK: bool = true; fn put(&self, w: &mut Out) { self.0.put(w) } fn get(r: &mut In) -> Self { OpeningKind(Wire::get(r)) } }
wire_plain! { PropPlacement_BwStone { X, Z, H, Size, Burial, Rot, Nx, Nz, Kind, Class, Id } }
impl Wire for RoomKind { const BULK: bool = true; fn put(&self, w: &mut Out) { self.0.put(w) } fn get(r: &mut In) -> Self { RoomKind(Wire::get(r)) } }
wire_plain! { SettlementMask_Rect { Cx, Cz, Ux, Uz, HalfL, HalfW } }
wire_plain! { TerrainSampler_HydroInfo { Ice, Wet, Bar, WaterLevel, Flow, BankLevel, CliffTop, Missing, MissingGx, MissingGz } }
wire_plain! { WalkMap_Tri { A, B, C, Ya, Yb, Yc } }
wire_plain! { Waterfall { LipX, LipZ, Tx, Tz, FootX, FootZ, PoolX, PoolZ, Top, Bottom, Width, PoolR, Reach, Kind } }
wire_plain! { WorldSeed { x, y } }
/// One call from the game: the method's number, its arguments read, its result written.
pub unsafe fn call(id: i32, r: &mut In, w: &mut Out) -> bool {
match id {
0 => { // EngineWork_Settings
let mut a0: bool = Wire::get(r);
let mut a1: bool = Wire::get(r);
let mut a2: bool = Wire::get(r);
let mut a3: bool = Wire::get(r);
let mut a4: bool = Wire::get(r);
let mut a5: bool = Wire::get(r);
let mut a6: f32 = Wire::get(r);
let mut a7: bool = Wire::get(r);
let v = EngineWork::Settings(a0, a1, a2, a3, a4, a5, a6, a7);
}
1 => { // KitDoor_Restart
let mut a0: i32 = Wire::get(r);
let v = KitDoor::Restart(a0);
}
2 => { // EngineCheck_Maths
let mut a0: i32 = Wire::get(r);
let v = EngineCheck::Maths(a0);
Wire::put(&v, w);
}
3 => { // EngineCheck_Vectors
let mut a0: i32 = Wire::get(r);
let v = EngineCheck::Vectors(a0);
Wire::put(&v, w);
}
4 => { // EngineCheck_Draws
let mut a0: i32 = Wire::get(r);
let v = EngineCheck::Draws(a0);
Wire::put(&v, w);
}
5 => { // EngineCheck_Texts
let mut a0: i32 = Wire::get(r);
let v = EngineCheck::Texts(a0);
Wire::put(&v, w);
}
6 => { // EngineCheck_River
let mut a0: f64 = Wire::get(r);
let mut a1: f64 = Wire::get(r);
let v = EngineCheck::River(a0, a1);
Wire::put(&v, w);
}
7 => { // EngineCheck_Rivers
let mut a0: i32 = Wire::get(r);
let mut a1: i32 = Wire::get(r);
let v = EngineCheck::Rivers(a0, a1);
Wire::put(&v, w);
}
8 => { // EngineWork_Species
let mut a0: List<Ref<VegSpecies>> = Wire::get(r);
let v = EngineWork::Species(&a0);
}
9 => { // TownKit_Take
let mut a0: Dict<Str, i32> = Wire::get(r);
let mut a1: List<Arr<Ref<TownKit_Piece>>> = Wire::get(r);
let v = TownKit::Take(&a0, &a1);
}
10 => { // ForestClimate_Take
let mut a0: f64 = Wire::get(r);
let mut a1: f64 = Wire::get(r);
let mut a2: f64 = Wire::get(r);
let mut a3: i32 = Wire::get(r);
let mut a4: Arr<u8> = Wire::get(r);
let v = ForestClimate::Take(a0, a1, a2, a3, &a4);
}
11 => { // NaturePlacement_KeepClear
let mut a0: Arr<(f64, f64)> = Wire::get(r);
let v = NaturePlacement::KeepClear(&a0);
}
12 => { // PlaceGrounds_Lay
let mut a0: Ref<PlaceGround> = Wire::get(r);
let v = PlaceGrounds::Lay(&a0);
}
13 => { // PlaceGrounds_Clear
let v = PlaceGrounds::Clear();
}
14 => { // PlaceGrounds_KeepDiggable
let mut a0: Seq<(f64, f64)> = Wire::get(r);
let v = PlaceGrounds::KeepDiggable(&a0);
}
15 => { // SettlementMask_Add
let mut a0: f64 = Wire::get(r);
let mut a1: f64 = Wire::get(r);
let mut a2: f64 = Wire::get(r);
let mut a3: f64 = Wire::get(r);
let mut a4: f64 = Wire::get(r);
let mut a5: f64 = Wire::get(r);
let v = SettlementMask::Add(a0, a1, a2, a3, a4, a5);
}
16 => { // SettlementMask_Clear
let v = SettlementMask::Clear();
}
17 => { // DigState_Configure
let mut a0: f64 = Wire::get(r);
let mut a1: f64 = Wire::get(r);
let v = DigState::Configure(a0, a1);
}
18 => { // DigState_Set
let mut a0: i64 = Wire::get(r);
let mut a1: i64 = Wire::get(r);
let mut a2: i32 = Wire::get(r);
let v = DigState::Set(a0, a1, a2);
}
19 => { // DigState_Clear
let v = DigState::Clear();
}
20 => { // EngineWork_Node
let mut a0: f64 = Wire::get(r);
let mut a1: f64 = Wire::get(r);
let mut a2: f64 = Wire::get(r);
let mut a3: i32 = Wire::get(r);
let mut a4: i32 = Wire::get(r);
let mut a5: i32 = Wire::get(r);
let mut a6: bool = Wire::get(r);
let v = EngineWork::Node(a0, a1, a2, a3, a4, a5, a6);
Wire::put(&v, w);
}
21 => { // EngineWork_Depths
let mut a0: f64 = Wire::get(r);
let mut a1: f64 = Wire::get(r);
let mut a2: i32 = Wire::get(r);
let mut a3: f64 = Wire::get(r);
let v = EngineWork::Depths(a0, a1, a2, a3);
Wire::put(&v, w);
}
22 => { // EngineWork_Water
let mut a0: i32 = Wire::get(r);
let mut a1: i32 = Wire::get(r);
let mut a2: f64 = Wire::get(r);
let mut a3: f64 = Wire::get(r);
let v = EngineWork::Water(a0, a1, a2, a3);
Wire::put(&v, w);
}
23 => { // EngineWork_Plants
let mut a0: i32 = Wire::get(r);
let mut a1: f64 = Wire::get(r);
let mut a2: f64 = Wire::get(r);
let mut a3: f64 = Wire::get(r);
let mut a4: f64 = Wire::get(r);
let v = EngineWork::Plants(a0, a1, a2, a3, a4);
Wire::put(&v, w);
}
24 => { // EngineWork_Climate
let mut a0: i32 = Wire::get(r);
let mut a1: i32 = Wire::get(r);
let v = EngineWork::Climate(a0, a1);
Wire::put(&v, w);
}
25 => { // EngineWork_Wild
let mut a0: i64 = Wire::get(r);
let mut a1: i64 = Wire::get(r);
let v = EngineWork::Wild(a0, a1);
Wire::put(&v, w);
}
26 => { // EngineWork_WildMesh
let mut a0: Ref<KitChunk> = Wire::get(r);
let mut a1: i32 = Wire::get(r);
let mut a2: i32 = Wire::get(r);
let v = EngineWork::WildMesh(&a0, a1, a2);
Wire::put(&v, w);
}
_ => return false,
}
true
}
/// The plain structures' sizes, in the order the C# knows.
pub static SIZES: [i32; 14] = [std::mem::size_of::<CellClassification_CellInfo>() as i32, std::mem::size_of::<DeltaLobe>() as i32, std::mem::size_of::<IslandHydrology_Seg>() as i32, std::mem::size_of::<IslandLocalParams>() as i32, std::mem::size_of::<IslandSurface>() as i32, std::mem::size_of::<KitOpening>() as i32, std::mem::size_of::<MegaPack_Level>() as i32, std::mem::size_of::<MistPoint>() as i32, std::mem::size_of::<MountainUtils_MountainPreset>() as i32, std::mem::size_of::<MountainUtils_MountainResult>() as i32, std::mem::size_of::<TerrainSampler_HydroInfo>() as i32, std::mem::size_of::<WalkMap_Tri>() as i32, std::mem::size_of::<Waterfall>() as i32, std::mem::size_of::<WorldSeed>() as i32];
