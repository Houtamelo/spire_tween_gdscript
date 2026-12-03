# SpireTween

A tweening library for Godot 4.4+ and Rust, built with
[godot-rust](https://github.com/godot-rust/gdext) and inspired by
[DOTween](https://dotween.demigiant.com/).

SpireTween focuses on an ergonomic, type-safe API:

- Tween built-in properties with methods like `do_position`, `do_scale`, and `do_modulate`.
- Combine animations in sequences, with parallel steps, delays, and callbacks.
- Use easing functions or custom curves, relative and speed-based motion, and Restart, Yoyo, or Incremental loops.
- Build effects with punch, shake, paths, and per-character text animation.

This is the Rust crate. For GDScript, editor-authored Blueprints, and downloadable
demos, see the [Godot addon](https://github.com/Houtamelo/spire_tween_gdscript).

## Showcases

The addon's Blueprint and GDScript workflows use the same tweening core:

![Staggered text reveal](https://raw.githubusercontent.com/Houtamelo/spire_tween_gdscript/main/readme_images/staggered_text_reveal.gif)

![Card deal and reveal](https://raw.githubusercontent.com/Houtamelo/spire_tween_gdscript/main/readme_images/card_deal.gif)

![Squash-and-stretch slime jump](https://raw.githubusercontent.com/Houtamelo/spire_tween_gdscript/main/readme_images/slime_jump.gif)

![3D crystal reveal](https://raw.githubusercontent.com/Houtamelo/spire_tween_gdscript/main/readme_images/crystal_reveal.gif)

![Pixel-art button hover and click](https://raw.githubusercontent.com/Houtamelo/spire_tween_gdscript/main/readme_images/ui_controls.gif)

## Installation

Add SpireTween to your godot-rust extension:

```toml
[dependencies]
godot = "0.5"
spire_tween = { version = "2.0", features = ["api-4-4"] }
```

Requires **nightly Rust** and **godot-rust 0.5.x**. This repository pins
`nightly-2026-08-11`; `api-4-4` selects Godot's 4.4 API for compatibility with
Godot 4.4 and newer.

## Tweening a property

Move a node to a new position over one second:

```rust
use godot::{classes::Node2D, prelude::*};
use spire_tween::prelude::*;

fn move_node(node: &Gd<Node2D>) {
    node.do_position(Vector2::new(640.0, 360.0), 1.0)
        .with_ease(EaseKind::Basic(Ease::OutCubic))
        .register();
}
```

Property methods return builders. Call `.register()` to start automatic playback;
the returned `TweenPtr` lets you pause, stop, or connect callbacks later. Start
tweens on Godot's main thread after the `SceneTree` is available, such as in a
node's `ready()`.

## Playing animations in series and parallel

Move and turn red together, wait, then move back:

```rust
use godot::{classes::Node2D, prelude::*};
use spire_tween::prelude::*;

fn animate_node(node: &Gd<Node2D>) {
    let start = node.get_position();
    let mut sequence = SpireTween::<Sequence>::new();

    sequence.append(node.do_position(start + Vector2::new(200.0, 0.0), 1.0));
    sequence.join(node.do_modulate(Color::RED, 1.0));
    sequence.append_interval(0.5);
    sequence.append(node.do_position(start, 1.0));

    sequence.register();
}
```

`append` adds a step after the previous steps finish. `join` runs alongside the
last step. Register the sequence; it handles playback of its children.

## Documentation and examples

- [Rust API reference](https://docs.rs/spire_tween) — tween configuration, events, templates, and manual stepping.
- [Runnable Rust examples](https://github.com/Houtamelo/spire_tween_gdscript/tree/main/spire_tween_rust/src/examples/readme) — properties, methods, and sequences, with [Godot scenes](https://github.com/Houtamelo/spire_tween_gdscript/tree/main/spire_tween_rust/examples/readme).
- [Property adapters and effect templates](https://github.com/Houtamelo/spire_tween_gdscript/blob/main/docs/adapter_templates.md).
- [Per-character animation](https://github.com/Houtamelo/spire_tween_gdscript/blob/main/docs/character_animation.md) and [reusable rich-text presets](https://github.com/Houtamelo/spire_tween_gdscript/blob/main/docs/rich_text_effect_presets.md).
- [Changelog and migration notes](https://github.com/Houtamelo/spire_tween_gdscript/blob/main/CHANGELOG.md).

## Feedback

Bug reports and feature requests are welcome on
[GitHub Issues](https://github.com/Houtamelo/spire_tween_gdscript/issues).

## License

[MIT](https://github.com/Houtamelo/spire_tween_gdscript/blob/main/LICENSE).
