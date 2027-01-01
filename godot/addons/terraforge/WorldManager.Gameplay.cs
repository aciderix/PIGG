using Godot;
using System;
using System.Collections.Generic;
using Tile = TerraForge.World.TerrainQuadtree.QNode;

namespace TerraForge.World;

public partial class WorldManager
{
    [ExportGroup("Gameplay / Jeu")]
    /// <summary>Optional player root, moved with the floating origin. Its own camera can remain current.</summary>
    [Export] public Node3D FollowTarget { get; set; }
    [Export] public bool TerrainCollisions { get; set; }
    [Export(PropertyHint.Range, "8,256,1,suffix:m")] public float CollisionRadius { get; set; } = 96;
    [Export(PropertyHint.Layers3DPhysics)] public uint TerrainCollisionLayer { get; set; } = 1;
    [Export(PropertyHint.Layers3DPhysics)] public uint TerrainCollisionMask { get; set; } = 1;

    /// <summary>Local translation already applied to the player and landscape.</summary>
    [Signal] public delegate void OriginShiftedEventHandler(Vector3 translation);

    private bool _following;
    private bool _cameraProcessed, _cameraHandledInput;
    private bool CanFollow() => IsInstanceValid(FollowTarget) && FollowTarget.IsInsideTree()
        && !FollowTarget.IsQueuedForDeletion() && FollowTarget != Camera && !FollowTarget.IsAncestorOf(Camera)
        && FollowTarget != this && !IsAncestorOf(FollowTarget) && !Camera.IsAncestorOf(FollowTarget);

    private void FollowPlayer()
    {
        if (!_following && FollowTarget == null) return;
        bool active = CanFollow();
        if (_following != active)
        {
            if (active)
            {
                _cameraProcessed = Camera.IsProcessing();
                _cameraHandledInput = Camera.IsProcessingUnhandledInput();
            }
            Camera.SetProcess(!active && _cameraProcessed);
            Camera.SetProcessUnhandledInput(!active && _cameraHandledInput);
            _following = active;
        }
        if (!active) return;

        // Keep v162's streaming and culling camera at the player's feet, facing
        // the game's active camera. Never change which camera is current.
        Camera.GlobalPosition = FollowTarget.GlobalPosition;
        var current = GetViewport().GetCamera3D();
        if (current != null && current != Camera)
            Camera.GlobalBasis = current.GlobalBasis.Orthonormalized();
    }

    private void ShiftGameplay(Vector3 shift)
    {
        if (shift == Vector3.Zero || !IsNodeReady()) return;
        if (_following && CanFollow())
        {
            FollowTarget.GlobalPosition += shift;
            FollowTarget.ResetPhysicsInterpolation();
        }
        foreach (var item in _colliders.Values)
        {
            item.Body.Position += shift;
            item.Body.ForceUpdateTransform();
        }
        EmitSignal(SignalName.OriginShifted, shift);
    }

    private Node3D _terrainPhysics;
    private uint _appliedLayer, _appliedMask;
    private readonly Dictionary<Tile, (ArrayMesh Mesh, StaticBody3D Body, CollisionShape3D Shape)> _colliders = new();
    private readonly HashSet<Tile> _wanted = new();
    private readonly List<(Tile Tile, double Distance)> _pendingShapes = new();
    private readonly List<Tile> _obsolete = new();

    public int TerrainCollisionCount => _colliders.Count;

    /// <summary>Tests local XZ coverage. A physics ray gives the actual triangle hit and normal.</summary>
    public bool HasTerrainCollision(Vector3 position)
    {
        if (!TerrainCollisions || !position.IsFinite()) return false;
        foreach (var tile in _colliders.Keys)
            if (Math.Abs(tile.Cx - OriginX - position.X) <= tile.Size / 2 &&
                Math.Abs(OriginZ - tile.Cz - position.Z) <= tile.Size / 2)
                return true;
        return false;
    }

    private void ClearTerrainCollisions()
    {
        if (_terrainPhysics == null) return;
        // A regeneration can be requested inside a physics callback. Retire
        // the old bodies before the next simulation step.
        _terrainPhysics.QueueFree();
        _terrainPhysics = null;
        _colliders.Clear();
        _wanted.Clear();
        _pendingShapes.Clear();
        _obsolete.Clear();
    }

    private void CollectCollision(Tile tile, double distance)
    {
        _wanted.Add(tile);
        if (!_colliders.TryGetValue(tile, out var item) || item.Mesh != tile.Mesh)
            _pendingShapes.Add((tile, distance));
    }

    private void UpdateTerrainCollisions(double x, double z)
    {
        if (!TerrainCollisions || !InitialLoadDone || !float.IsFinite(CollisionRadius))
        {
            ClearTerrainCollisions();
            return;
        }
        if (_terrainPhysics == null)
        {
            _terrainPhysics = new Node3D { Name = "TerrainPhysics" };
            AddChild(_terrainPhysics);
        }
        if (_appliedLayer != TerrainCollisionLayer || _appliedMask != TerrainCollisionMask)
        {
            _appliedLayer = TerrainCollisionLayer;
            _appliedMask = TerrainCollisionMask;
            foreach (var item in _colliders.Values)
            {
                item.Body.CollisionLayer = _appliedLayer;
                item.Body.CollisionMask = _appliedMask;
            }
        }

        _wanted.Clear();
        _pendingShapes.Clear();
        _quadtree.VisitNearby(x, z, Math.Clamp(CollisionRadius, 8, 256), CollectCollision);
        _obsolete.Clear();
        foreach (var tile in _colliders.Keys)
            if (!_wanted.Contains(tile)) _obsolete.Add(tile);
        foreach (var tile in _obsolete)
        {
            _colliders[tile].Body.Free();
            _colliders.Remove(tile);
        }

        // At a tile junction all immediate neighbours must be solid in the
        // same physics step. Spread the rest of the radius across frames.
        _pendingShapes.Sort(static (a, b) => a.Distance.CompareTo(b.Distance));
        int built = 0;
        foreach (var (tile, distance) in _pendingShapes)
        {
            if (built >= 2 && distance > 8) break;
            var faces = tile.Mesh.GetFaces();
            // TerrainNodeMesh.Build appends four vertical rendering skirts.
            // Physical walls here would trap characters at every tile edge.
            int ground = tile.Data.N * tile.Data.N * 6;
            if (ground <= 0 || faces.Length < ground) continue;
            Array.Resize(ref faces, ground);
            var shape = new ConcavePolygonShape3D { Data = faces };
            if (!_colliders.TryGetValue(tile, out var current))
            {
                // Independent static bodies keep the broad phase local and avoid
                // rebuilding a compound shape when a neighbouring LOD changes.
                current.Body = new StaticBody3D
                {
                    Position = tile.Instance.Position,
                    CollisionLayer = _appliedLayer,
                    CollisionMask = _appliedMask
                };
                current.Shape = new CollisionShape3D();
                current.Body.AddChild(current.Shape);
                _terrainPhysics.AddChild(current.Body);
            }
            current.Shape.Shape = shape;
            _colliders[tile] = (tile.Mesh, current.Body, current.Shape);
            built++;
        }
    }
}
