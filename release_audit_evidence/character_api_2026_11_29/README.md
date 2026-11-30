# Shared character tween API

The eleven `SpireRichTextLabel` constructors now share one Rust/GDScript
implementation. Both APIs use `do_*_chars` names and return registered
`SpireCharTween` handles. Single-character constructors have been removed;
equal start/end indices select one character.

Required arguments are the target/strength and duration. GDScript defaults the
delay curve to `Ease::Default`, the inclusive range to `0, -1`, and the remaining
effect settings. Rust supplies every argument explicitly. The extension trait
forwards through `base_mut()` when called on borrowed label state, allowing
delay callbacks to re-enter the label.

`EaseKind` implements `GodotImmutable` for the default-argument path with a guard
rejecting every non-`Basic` default. Explicit Curve, Callable, and custom easing
arguments remain supported. Basic tweens now honor their `blendable` flag by
applying incremental channel changes; punch/shake retain their existing behavior.

The API guide, bundled text templates, examples, marketing reveal source, compile
fixtures, and both engine suites have been migrated. Release test totals are now
191 native and 345 GDScript.

## Validation

Linux x86_64 debug libraries built against the minimum Godot 4.4 API:

| Runtime | Native suite | GDScript suite | Template runtime | Template editor |
|---|---|---|---|---|
| Godot 4.4 stable | 191 passed | 345 passed, 0 skipped | 33 passed | 33 passed |
| Godot 4.7.2 stable | 191 passed | 345 passed, 0 skipped | 33 passed | 33 passed |

All runs exited successfully with zero failed tests. Added fixtures cover:

- Registered return handles, both Rust receivers, and reentrant delay callbacks.
- All eleven GDScript constructor names and two-argument calls, integer default
  metadata, default global Ease snapshotting, and removed method names.
- Rejection of resource/callable defaults while explicit curves and callables
  continue to work, using the existing invalid-range/sample tests too.
- Absolute and blendable offset, scale, color, fade, and rotation, including
  competing writes, refresh, completion, replay, and stop.

The migrated showcase rendered 250 frames at 25 FPS and 960x820 on private Xvfb
with llvmpipe. All fourteen text sample regions changed, 112 tweens completed,
and the render reported zero failures. Template editor/render checks also used
private Xvfb; no host display was accessed.

Compilation checks passed for both the minimum API with the GDScript bridge and
the default API without it, including the Rust compile fixtures. Existing
deprecation/dead-code warnings remain. Intentional failure fixtures log errors;
the non-Basic default rejections are enclosed in
`EXPECTED_INVALID_EASE_DEFAULT_BEGIN/END`, and existing invalid-enum GDScript
errors remain inside `EXPECTED_INVALID_ENUM_BEGIN/END`.

## Reproduction and logs

```sh
CARGO_BUILD_JOBS=1 nice -n 10 taskset -c 0,1 cargo build --locked -j 1 \
  -p spire_tween_rust --features api-4-4,spire_tween/include_gdscript_bridge
CARGO_BUILD_JOBS=1 nice -n 10 taskset -c 0,1 cargo build --locked -j 1 \
  -p spire_tween --features api-4-4,include_gdscript_bridge,include_gdext_lib
CARGO_BUILD_JOBS=1 nice -n 10 taskset -c 0,1 cargo check --locked -j 1 \
  -p spire_tween --tests --features api-4-4,include_gdscript_bridge
CARGO_BUILD_JOBS=1 nice -n 10 taskset -c 0,1 cargo check --locked -j 1 \
  -p spire_tween_rust -p spire_tween --tests
```

Isolated imported fixture projects and logs are in
`/tmp/spire-character-api-validation/`. Its `native-VERSION.log` and
`gdscript-VERSION.log` contain the full suite results. Engine commands use
`--headless --fixed-fps 120`, the matching project path, and either
`res://test_runner.tscn -- --no-cache` or
`res://examples/tests/test_runner.tscn -- --all-tests --no-cache`.
XDG config/cache/data directories are isolated under that directory's `xdg/`.

Template evidence is in `templates-VERSION/`; the Godot 4.4 rendered showcase is
in `rendered-4.4/`. Use `scripts/test_scene_templates.sh ENGINE OUTPUT` and
`scripts/render_text_characters.sh OUTPUT` with the newly built bridge library.
Build/check logs are `/tmp/character-api-{native-build,gdscript-build,compile-tests,default-check}.log`.

The initial Godot 4.7.2 headless editor import aborted on shutdown after importing
assets. This matches the previously recorded
[headless import issue](../nonheadless_import/README.md). The subsequent isolated
Xvfb import exited successfully, as did the runtime suites and template editor
checks. No engine or dependency changes were made for that existing issue.
