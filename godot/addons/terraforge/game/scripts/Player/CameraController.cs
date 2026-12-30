using Godot;
using TreasureDigger.Logic;
using TreasureDigger.World;
using Mathf = Godot.Mathf;

namespace TreasureDigger.Player
{
    /// <summary>
    /// Port of the Unity BoatController (free camera + boat mode) for keyboard/mouse AND touch.
    ///
    /// Keyboard: WASD / arrows move, Space up, C or Ctrl down, Shift sprint, B toggles boat mode.
    /// Mouse: hold right button to look. Touch: see TouchControls.
    ///
    /// Boat mode reproduces the Unity Rigidbody behaviour (ForceMode.Acceleration with the forces scaled
    /// by Unity's 0.02 s fixed step, linear damping 1 - 0.92, angular damping 2, buoyancy below sea level)
    /// but integrates it frame-rate independently.
    /// Improvement: the camera can no longer go through the terrain (CAMERA_MIN_HEIGHT above ground).
    /// </summary>
    public partial class CameraController : Camera3D
    {
        [ExportGroup("Boat Settings")]
        [Export] public float Speed = 8.0f;
        [Export] public float RotationSpeed = 1.5f;
        [Export] public float Damping = 0.92f;
        [Export] public bool IsBoatMode = false;

        [ExportGroup("Free Camera Settings")]
        [Export] public float FreeCameraSpeed = 35.0f;
        [Export] public float FreeCameraFastSpeed = 110.0f;
        /// <summary>Speed grows with altitude so that exploring a kilometre-scale world stays pleasant.</summary>
        [Export] public float AltitudeSpeedFactor = 0.025f;
        [Export] public float MouseSensitivity = 2.0f;
        [Export] public bool KeepAboveTerrain = true;

        [ExportGroup("Walk Mode")]
        /// <summary>On foot: eyes at <see cref="EyeHeight"/> above the ground, walking / running pace.</summary>
        [Export] public bool IsWalkMode = false;
        [Export] public float WalkSpeed = 5.0f;
        [Export] public float RunSpeed = 8.0f;
        [Export] public float EyeHeight = 1.7f;

        /// <summary>Distance walked on foot (m) since the pace counter was reset.</summary>
        public float WalkDistance { get; private set; }
        public void ResetPaces() => WalkDistance = 0f;

        private const float UnityFixedDelta = 0.02f;
        private float _yaw;   // radians, Godot convention
        private float _pitch; // radians, Godot convention (positive = look up)
        private Vector3 _velocity;
        private float _angularVelocity;
        private Vector2 _mouseLook;

        public override void _Ready()
        {
            var e = Rotation;
            _pitch = e.X;
            _yaw = e.Y;
        }

        /// <summary>Teleports the camera (Godot frame). Yaw/pitch in degrees, Godot convention.</summary>
        public void SetView(Vector3 position, float yawDegrees, float pitchDegrees)
        {
            GlobalPosition = position;
            _yaw = Mathf.DegToRad(yawDegrees);
            _pitch = Mathf.DegToRad(pitchDegrees);
            _velocity = Vector3.Zero;
            _angularVelocity = 0;
            Rotation = new Vector3(_pitch, _yaw, 0);
        }

        public override void _UnhandledInput(InputEvent e)
        {
            if (e is InputEventMouseMotion mm && Input.IsMouseButtonPressed(MouseButton.Right))
                _mouseLook += mm.Relative * MouseSensitivity * 0.1f;
            if (e is InputEventKey k && k.Pressed && !k.Echo && k.PhysicalKeycode == Key.B)
                IsBoatMode = !IsBoatMode;
            if (e is InputEventKey g && g.Pressed && !g.Echo && g.PhysicalKeycode == Key.G)
                IsWalkMode = !IsWalkMode;
            if (e is InputEventKey n && n.Pressed && !n.Echo && n.PhysicalKeycode == Key.N)
                WorldManager.Instance?.NewRandomWorld();
        }

        private Vector2 ReadMove()
        {
            var move = Vector2.Zero;
            if (Input.IsPhysicalKeyPressed(Key.W) || Input.IsPhysicalKeyPressed(Key.Up)) move.Y = 1f;
            else if (Input.IsPhysicalKeyPressed(Key.S) || Input.IsPhysicalKeyPressed(Key.Down)) move.Y = -1f;
            if (Input.IsPhysicalKeyPressed(Key.D) || Input.IsPhysicalKeyPressed(Key.Right)) move.X = 1f;
            else if (Input.IsPhysicalKeyPressed(Key.A) || Input.IsPhysicalKeyPressed(Key.Left)) move.X = -1f;

            return move;
        }

        public override void _Process(double delta)
        {
            float dt = (float)delta;

            // Look (mouse right button or touch drag). Degrees -> radians.
            Vector2 look = _mouseLook;
            _mouseLook = Vector2.Zero;
            if (look.LengthSquared() > 0.0001f)
            {
                _yaw -= Mathf.DegToRad(look.X);
                if (!IsBoatMode)
                    _pitch = Mathf.Clamp(_pitch - Mathf.DegToRad(look.Y), Mathf.DegToRad(-89f), Mathf.DegToRad(89f));
            }

            // On foot the near plane at 15 cm (the walker keeps 40 cm off the walls): at 30 cm, its corners went through
            // a wall one walked along, and one saw into the house (v84). Flying, 30 cm (depth precision far off).
            float near = IsWalkMode && !IsBoatMode ? 0.15f : 0.3f;
            if (Near != near) Near = near;

            if (IsWalkMode && !IsBoatMode)
            {
                // On foot: horizontal moves only, eyes follow the ground (the water surface at sea).
                Vector2 move = ReadMove();
                bool run = Input.IsPhysicalKeyPressed(Key.Shift);
                Rotation = new Vector3(_pitch, _yaw, 0);
                var fwd = new Vector3(-Mathf.Sin(_yaw), 0f, -Mathf.Cos(_yaw));
                var rgt = new Vector3(Mathf.Cos(_yaw), 0f, -Mathf.Sin(_yaw));
                Vector3 step = (fwd * move.Y + rgt * move.X);
                if (step.LengthSquared() > 1f) step = step.Normalized();
                var walked = step * (run ? RunSpeed : WalkSpeed) * dt;
                var p = GlobalPosition + walked;
                var wm = WorldManager.Instance;
                // the places' houses and walls stop the walker; piers, quays, galleries and stairs carry them
                float feet = GlobalPosition.Y - EyeHeight;
                if (wm != null) p = wm.WalkMove(GlobalPosition, p, feet);
                WalkDistance += new Vector2(p.X - GlobalPosition.X, p.Z - GlobalPosition.Z).Length();
                if (wm != null && wm.TryGetWalkHeight(p, feet, out float gnd))
                {
                    float target = Mathf.Max(gnd, 0f) + EyeHeight;
                    // Smooth steps; a long way down (mode switched in the air) is a quick glide.
                    float k = p.Y - target > 20f ? 1f - Mathf.Exp(-3f * dt) : 1f - Mathf.Exp(-14f * dt);
                    p.Y += (target - p.Y) * k;
                }
                GlobalPosition = p;
                return;
            }

            if (!IsBoatMode)
            {
                Vector2 move = ReadMove();
                float vertical = 0f;
                if (Input.IsPhysicalKeyPressed(Key.Space)) vertical = 1f;
                else if (Input.IsPhysicalKeyPressed(Key.C) || Input.IsPhysicalKeyPressed(Key.Ctrl)) vertical = -1f;
                bool fast = Input.IsPhysicalKeyPressed(Key.Shift);
                float speed = (fast ? FreeCameraFastSpeed : FreeCameraSpeed) * (1f + Mathf.Max(GlobalPosition.Y, 0f) * AltitudeSpeedFactor);

                Rotation = new Vector3(_pitch, _yaw, 0);
                var b = GlobalTransform.Basis;
                Vector3 forward = -b.Z, right = b.X;
                Vector3 dir = forward * move.Y + right * move.X + Vector3.Up * vertical;
                GlobalPosition += dir * speed * dt;
            }

            ClampAboveTerrain();
        }

        public override void _PhysicsProcess(double delta)
        {
            if (!IsBoatMode) return;
            float dt = (float)delta;
            Vector2 move = ReadMove();
            float h = move.X, v = move.Y;

            // Rotation: Unity AddTorque(up * h * rot * 50 * fixedDt, Acceleration).
            if (Mathf.Abs(h) > 0.1f)
                _angularVelocity += h * RotationSpeed * 50f * UnityFixedDelta * dt;
            _angularVelocity /= 1f + 2.0f * dt; // angularDamping = 2
            _yaw -= _angularVelocity * dt;      // Unity +torque turns right == Godot negative yaw

            // Forward / backward on the horizontal plane (a boat does not fly).
            Rotation = new Vector3(_pitch, _yaw, 0);
            Vector3 forward = -GlobalTransform.Basis.Z;
            forward.Y = 0;
            forward = forward.LengthSquared() > 0.0001f ? forward.Normalized() : Vector3.Forward;
            if (Mathf.Abs(v) > 0.1f)
            {
                float speedFactor = v > 0 ? 1f : 0.6f;
                _velocity += forward * v * Speed * speedFactor * 100f * UnityFixedDelta * dt;
            }

            // Buoyancy (simple mock, like Unity).
            if (GlobalPosition.Y < GameConstants.SEA_LEVEL)
                _velocity.Y += (GameConstants.SEA_LEVEL - GlobalPosition.Y) * 20.0f * dt;

            _velocity /= 1f + (1f - Damping) * dt; // linearDamping = 1 - damping
            GlobalPosition += _velocity * dt;
        }

        private void ClampAboveTerrain()
        {
            if (!KeepAboveTerrain || WorldManager.Instance == null) return;
            if (WorldManager.Instance.TryGetTerrainHeight(GlobalPosition, out float ground))
            {
                float minY = ground + GameConstants.CAMERA_MIN_HEIGHT;
                if (GlobalPosition.Y < minY)
                {
                    GlobalPosition = new Vector3(GlobalPosition.X, minY, GlobalPosition.Z);
                    if (_velocity.Y < 0) _velocity.Y = 0;
                }
            }
        }
    }
}
