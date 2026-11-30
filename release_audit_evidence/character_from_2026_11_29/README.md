# Explicit character tween starting values

`SpireCharTween.from(value: Variant)` returns the same handle and overrides
first-update start capture for every selected character. It does not write the
label immediately, restart time, or change the tween's playback state. Repeated
calls replace the start at the current animation position. The value survives
delays, loops, replay, and text refresh.

Channel conversion follows Godot's typed-argument rules: Vector2 for offset and
scale, Vector3 for rotation, Color for color, and a number for fade. Compatible
integer vectors and color strings are accepted. Inputs use the existing channel
normalization. Incompatible types warn and preserve the prior start.

As with relative property tweens, blendable character tweens warn and ignore
`from()`. Absolute punch/shake (`blendable=false`) accept their channel's vector
type and restore the explicit baseline on completion. Rust can use the same
wrapper or call `set_begin_value(Variant)` on the native character tween.

## Integration coverage

| Runtime | Full native suite | Full GDScript suite |
|---|---|---|
| Godot 4.4 stable | 194 passed, 0 failed | 348 passed, 0 failed, 0 skipped |
| Godot 4.7.2 stable | 194 passed, 0 failed | 348 passed, 0 failed, 0 skipped |

All engine runs exited with code 0. Default-API compilation without the
GDScript bridge also passed for both crates and their compile fixtures.
Existing deprecation/dead-code warnings and expected failure-fixture
diagnostics remain; no dependency or engine changes were required.

Three fixtures were added to each API's real-engine suite:

- Channels: all five basic channels and six absolute punch/shake constructors,
  no immediate writes, chainable handle identity, range-wide starts, and
  completion after refresh. GDScript also checks compatible type conversions.
- Lifecycle: comparison with a real Node2D property tween, delayed characters,
  replacing captured starts, Yoyo completion, replay, refresh, and pause state.
- Rejections: nil, Callable, and Resource inputs across all five basic types;
  preservation of valid starts; integer alpha; blendable rejection; normalization;
  and cancellation after freeing the target.

Full suite logs are under `/tmp/spire-character-from-validation/`, using the
isolated projects in `/tmp/spire-character-api-validation/`. Runs use matching
Godot 4.4 / 4.7.2 engines with `--headless --fixed-fps 120`, isolated XDG paths,
and at most two CPUs. Native entry: `res://test_runner.tscn -- --no-cache`.
GDScript entry: `res://examples/tests/test_runner.tscn -- --all-tests --no-cache`.

Build logs are `/tmp/character-from-native-build.log` and
`/tmp/character-from-gdscript-build.log`; default-API compile checks are in
`/tmp/character-from-default-check.log`. The engine fixtures use debug libraries
built against the minimum 4.4 bindings, with the GDScript bridge enabled.
