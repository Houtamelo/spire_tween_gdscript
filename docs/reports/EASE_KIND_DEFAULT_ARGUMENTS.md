# EaseKind and GDScript method defaults

Character range constructors default `delay_curve` to `EaseKind::Basic(Ease::Default)`.
GDScript accepts an Ease integer, a scalar Godot `Curve`, or a `Callable`.
Rust additionally accepts custom `EasingFunction` implementations.

godot-rust 0.5.5 requires parameter types used with `#[opt(default = ...)]` to
implement `GodotImmutable`. `EaseKind` implements it with a runtime guard:
only `Basic` values may be used as defaults. They convert to independent integer
Variants. Attempting to use a Curve, Callable, or custom easing value as a
default panics before godot-rust can store it as a shared default. Explicit
arguments retain all variants.

The default conversion runs through `godot-macros-0.5.5`'s
`make_default_argument_vec` and `godot-core-0.5.5`'s `opt_default_value`.
See the [trait documentation](https://docs.rs/godot/0.5.5/godot/meta/trait.GodotImmutable.html)
for the storage requirements. All default expressions in the character
constructors use the `Basic` branch.

Blueprint exports use separate `EaseSource`, `Ease`, and optional `Curve`
properties. Their start-delay settings default to Enum with Linear. Runtime
callers can omit the delay curve to follow the global default Ease, or select
Linear explicitly. The default stores the `Ease::Default` integer; delay samples
resolve against the current global Ease when constructing the tween.
