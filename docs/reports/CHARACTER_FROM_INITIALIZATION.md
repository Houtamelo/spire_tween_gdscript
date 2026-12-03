# Explicit character starts initialize the selection

`SpireCharTween.from(value)` now initializes every selected, waiting character
on the first active update after the tween's outer delay. Individual character
delays still control when interpolation starts. A staggered fade needs only:

```gdscript
label.do_fade_chars(end_alpha, duration).from(start_alpha)
```

Configuration itself does not write to the label. Paused/stopped tweens and
tweens still waiting for their outer delay do not initialize. Initialization
runs once per character; subsequent external edits are preserved while it waits.
Replay, a renderer refresh, or another valid `from()` call initializes waiting
characters again on their next active update. Started characters continue at
their existing progress. No explicit start, rejected inputs, and blendable
tweens retain their previous behavior.

The initialization pass releases the renderer borrow before evaluating temporal
easing callbacks. It does not restart clocks, repeat character start delays, or
change the one-loop-per-update policy.

## Verification

The expanded GDScript regressions failed all three explicit-start fixtures
against the previous library, then passed after implementation. The existing
Rust and GDScript fixtures cover all eleven effect constructors, deferred writes,
initialization during character delays, refresh while waiting, replacement starts,
one-time initialization, pause, outer delay, stop/replay, selection boundaries,
missing/reappearing indices, invalid inputs, and ignored blendable starts.

| Engine | Native suite | GDScript suite |
|---|---|---|
| Godot 4.4 | 194 passed | 348 passed |
| Godot 4.7.2 | 194 passed | 348 passed |

Native runs use 193 fixed-120-FPS cases plus the existing unscaled-time case
with real pacing. All process exit codes were zero. GDScript intentional
invalid-enum diagnostics remain inside their existing expected-failure markers.
Logs and isolated test projects are in `dist/character-from-first-update/`.

The marketing controller no longer initializes characters in a loop. Its actual
`_ready()` executes the displayed external-label code, and the Blueprint starts
through After Ready. The private-display render checks all 96 frames and 2016
character alpha values, retains static authoring panels, and rejects a Blueprint
with a deliberately incorrect end alpha. Independent clocks agree within
5.97e-8 in character alpha and one 8-bit image channel step; exact-image matches
are reported separately. Both GIF and MP4 decode successfully.
