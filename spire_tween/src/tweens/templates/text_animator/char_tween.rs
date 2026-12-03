//! Batched character playback. Duration is per character; completion belongs to the range.

use anyhow::{Result, ensure};

use super::{
    super::shake_path::ShakePath,
    presets::{Effect, ShakeSettings},
    *,
};

/// Runtime data for a character range, owned by one [`SpireTween`].
/// Each character animates for `character_duration` seconds per leg. The total
/// duration includes the latest start delay and every requested leg.
pub struct CharTweenData {
    target: Gd<SpireRichTextLabel>,
    effect: Effect,
    character_duration: f64,
    ease: EaseKind,
    blendable: bool,
    explicit_initial: Option<Initial>,
    characters: Vec<CharacterPlayback>,
}

#[derive(Clone, Copy)]
enum Initial {
    Color(Color),
    Alpha(f64),
    Vector2(Vector2),
    Vector3(Vector3),
}

struct CharacterPlayback {
    index: i64,
    delay: f64,
    remaining_delay: f64,
    time: f64,
    legs: i64,
    started: bool,
    finished: bool,
    sample: Option<f64>,
    initial: Option<Initial>,
    initial_applied: bool,
    previous_progress: f64,
    previous: Vector3,
    generated: bool,
    epoch: u64,
    path: Option<ShakePath<3>>,
}

impl CharacterPlayback {
    fn new(index: i64, delay: f64) -> Self {
        Self {
            index,
            delay,
            remaining_delay: delay,
            time: 0.0,
            legs: 0,
            started: false,
            finished: false,
            sample: None,
            initial: None,
            initial_applied: false,
            previous_progress: 0.0,
            previous: Vector3::ZERO,
            generated: false,
            epoch: 0,
            path: None,
        }
    }

    fn restart(&mut self) {
        self.remaining_delay = self.delay;
        self.time = 0.0;
        self.legs = 0;
        self.started = false;
        self.finished = false;
        self.sample = None;
        self.initial_applied = false;
        self.previous_progress = 0.0;
        self.generated = false;
    }

    fn initialize(&mut self, renderer: &mut SpireCharRenderer, effect: Effect, initial: Initial) {
        if self.started
            || self.finished
            || self.initial_applied && self.epoch == renderer.epoch
            || !renderer.is_valid_char(self.index)
        {
            return;
        }
        match (effect, initial) {
            (_, Initial::Color(value)) => renderer.set_char_color(self.index, value),
            (_, Initial::Alpha(value)) => renderer.set_char_alpha(self.index, value),
            (Effect::Offset(..), Initial::Vector2(value)) => renderer.set_char_offset(self.index, value),
            (Effect::Scale(..), Initial::Vector2(value)) => renderer.set_char_scale(self.index, value),
            (_, Initial::Vector3(value)) => {
                write_channel(renderer, self.index, effect.impulse_channel().unwrap_or(Channel::Rotation), value);
            }
            _ => unreachable!("explicit initial value matches its effect"),
        }
        self.initial_applied = true;
        self.epoch = renderer.epoch;
    }

    fn apply(
        &mut self,
        renderer: &mut SpireCharRenderer,
        effect: Effect,
        blendable: bool,
        explicit_initial: Option<Initial>,
    ) {
        let Some(p) = self.sample.take() else { return };
        if !renderer.is_valid_char(self.index) {
            return;
        }
        if effect.impulse_channel().is_some() && self.epoch != renderer.epoch {
            self.initial = explicit_initial;
            self.previous = Vector3::ZERO;
            self.generated = false;
            self.epoch = renderer.epoch;
        }
        if self.epoch != renderer.epoch {
            // A refresh discarded our previous contribution along with the text state.
            self.previous_progress = 0.0;
            self.epoch = renderer.epoch;
        }
        let index = self.index;
        let initial = *self.initial.get_or_insert_with(|| match effect {
            Effect::Color(..) => Initial::Color(renderer.get_char_color(index)),
            Effect::Fade(..) => Initial::Alpha(renderer.get_char_alpha(index)),
            Effect::Offset(..) => Initial::Vector2(renderer.get_char_offset(index)),
            Effect::Scale(..) => Initial::Vector2(renderer.get_char_scale(index)),
            Effect::Rotation(..) => Initial::Vector3(renderer.get_char_rotation(index)),
            _ => Initial::Vector3(read_channel(renderer, index, effect.impulse_channel().unwrap())),
        });
        match (effect, initial) {
            (Effect::Color(_, to), Initial::Color(from)) => {
                let value = if blendable {
                    renderer.get_char_color(index) + from.lerp(to, p) - from.lerp(to, self.previous_progress)
                } else {
                    from.lerp(to, p)
                };
                renderer.write(index, |c, stamp| c.set_color(value, stamp));
            }
            (Effect::Fade(_, to), Initial::Alpha(from)) => {
                let value = if blendable {
                    renderer.get_char_alpha(index) + (to - from) * (p - self.previous_progress)
                } else {
                    from + (to - from) * p
                };
                renderer.write(index, |c, stamp| c.alpha.set(Some(value), stamp));
            }
            (Effect::Offset(_, to), Initial::Vector2(from)) => {
                let value = if blendable {
                    renderer.get_char_offset(index) + (to - from) * (p - self.previous_progress) as real
                } else {
                    from.lerp(to, p as real)
                };
                renderer.set_char_offset(index, value);
            }
            (Effect::Scale(_, to), Initial::Vector2(from)) => {
                let value = if blendable {
                    renderer.get_char_scale(index) + (to - from) * (p - self.previous_progress) as real
                } else {
                    from.lerp(to, p as real)
                };
                renderer.set_char_scale(index, value);
            }
            (Effect::Rotation(_, to, mode), Initial::Vector3(from)) => {
                let value = if blendable {
                    renderer.get_char_rotation(index) + tween::rotation_at(from, to, p, mode)
                        - tween::rotation_at(from, to, self.previous_progress, mode)
                } else {
                    tween::rotation_at(from, to, p, mode)
                };
                renderer.set_char_rotation(index, value);
            }
            (_, Initial::Vector3(from)) => {
                let channel = effect.impulse_channel().expect("impulse initial value");
                let periodic = p.rem_euclid(1.0);
                let next = match effect {
                    Effect::Punch(_, settings) => {
                        settings.strength * punch_sample(periodic, settings.segments.get(), settings.elasticity) as real
                    }
                    Effect::Shake2(_, settings) => self.shake(settings.into_3d(), periodic),
                    Effect::Shake3(settings) => self.shake(settings, periodic),
                    _ => unreachable!("basic effect initial value has its matching type"),
                };
                let value =
                    if blendable { read_channel(renderer, index, channel) - self.previous + next } else { from + next };
                self.previous = next;
                self.generated = true;
                write_channel(renderer, index, channel, value);
                if self.finished {
                    self.cleanup(renderer, channel, blendable);
                }
            }
            _ => unreachable!("initial value is captured from this effect"),
        }
        self.previous_progress = p;
    }

    fn shake(&mut self, settings: ShakeSettings<3>, progress: f64) -> Vector3 {
        if !self.generated {
            self.path = Some(settings.path(rand::random()));
        }
        let value = self
            .path
            .as_ref()
            .expect("shake path generated before sampling")
            .sample(progress);
        Vector3::new(value[0] as real, value[1] as real, value[2] as real)
    }

    fn cleanup(&mut self, renderer: &mut SpireCharRenderer, channel: Channel, blendable: bool) {
        if self.epoch != renderer.epoch || !self.generated || !renderer.is_valid_char(self.index) {
            return;
        }
        let value = if blendable {
            read_channel(renderer, self.index, channel) - self.previous
        } else if let Some(Initial::Vector3(initial)) = self.initial {
            initial
        } else {
            return
        };
        write_channel(renderer, self.index, channel, value);
        self.previous = Vector3::ZERO;
    }
}

fn read_channel(renderer: &SpireCharRenderer, index: i64, channel: Channel) -> Vector3 {
    match channel {
        Channel::Offset => {
            let v = renderer.get_char_offset(index);
            Vector3::new(v.x, v.y, 0.0)
        }
        Channel::Scale => {
            let v = renderer.get_char_scale(index);
            Vector3::new(v.x, v.y, 0.0)
        }
        Channel::Rotation => renderer.get_char_rotation(index),
    }
}

fn write_channel(renderer: &mut SpireCharRenderer, index: i64, channel: Channel, value: Vector3) {
    match channel {
        Channel::Offset => renderer.set_char_offset(index, Vector2::new(value.x, value.y)),
        Channel::Scale => renderer.set_char_scale(index, Vector2::new(value.x, value.y)),
        Channel::Rotation => renderer.set_char_rotation(index, value),
    }
}

impl Effect {
    pub(super) fn impulse_channel(self) -> Option<Channel> {
        match self {
            Self::Punch(channel, _) | Self::Shake2(channel, _) => Some(channel),
            Self::Shake3(_) => Some(Channel::Rotation),
            _ => None,
        }
    }
}

impl ShakeSettings<2> {
    fn into_3d(self) -> ShakeSettings<3> {
        ShakeSettings {
            strength: [self.strength[0], self.strength[1], 0.0],
            segments: self.segments,
            randomness: self.randomness,
            fade_out: self.fade_out,
            mode: self.mode,
        }
    }
}

/// Validate and snapshot the curve at the selected indices. The curve supplies
/// non-negative start delays in multiples of each character's duration.
pub(crate) fn resolve_char_start_delays(first: i64, last: i64, duration: f64, curve: &EaseKind) -> Result<Vec<f64>> {
    ensure!(first == last || first >= 0 && last >= first, "`first` and `last` must form a non-empty range.");
    ensure!(duration.is_finite() && duration > 0.0, "`duration` must be finite and positive.");
    let count = last
        .checked_sub(first)
        .and_then(|n| n.checked_add(1))
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| anyhow::anyhow!("`first` and `last` must form a representable range."))?;
    let mut delays = Vec::new();
    delays.try_reserve_exact(count)?;
    for ordinal in 0..count {
        let x = if count == 1 { 0.0 } else { ordinal as f64 / (count - 1) as f64 };
        // Start times are sampled once: retain authored Curve points exactly
        // instead of approximating peaks through EaseKind's per-frame bake.
        let factor = match curve {
            EaseKind::GodotCurve(curve) => curve.sample(x as f32) as f64,
            _ => curve.sample(x),
        };
        let delay = factor * duration;
        ensure!(
            factor.is_finite() && factor >= 0.0 && delay.is_finite() && (delay + duration).is_finite(),
            "`delay_curve` samples must be finite and non-negative and produce finite completion times."
        );
        delays.push(delay);
    }
    Ok(delays)
}

impl CharTweenData {
    pub(super) fn build(
        target: Gd<SpireRichTextLabel>,
        first: i64,
        last: i64,
        duration: f64,
        curve: EaseKind,
        effect: Effect,
        blendable: bool,
    ) -> SpireTween<Self> {
        let duration = duration_or_default(duration);
        let last = if last == -1 && first != -1 {
            target.upcast_ref::<RichTextLabel>().get_total_character_count() as i64 - 1
        } else {
            last
        };
        let result = (|| -> Result<Vec<f64>> {
            if first != last {
                ensure!(
                    last < target.upcast_ref::<RichTextLabel>().get_total_character_count() as i64,
                    "`last` must select an existing character or be -1."
                );
            }
            resolve_char_start_delays(first, last, duration, &curve)
        })();
        let characters = match result {
            Ok(delays) => delays
                .into_iter()
                .enumerate()
                .map(|(ordinal, delay)| CharacterPlayback::new(first + ordinal as i64, delay))
                .collect(),
            Err(error) => {
                godot_warn!("[spire characters] {error}");
                Vec::new()
            }
        };
        SpireTween::new_with_data(Self {
            target,
            effect,
            character_duration: duration,
            ease: EaseKind::default(),
            blendable,
            explicit_initial: None,
            characters,
        })
    }
}

impl SpireTween<CharTweenData> {
    /// Seconds per animation leg for each character, excluding its start delay.
    pub fn get_character_duration(&self) -> f64 { self.t.character_duration }
    /// Total nominal range duration, including all start delays and requested
    /// legs. Returns infinity for infinite looping. Pauses and deliberate
    /// one-loop-per-update stalls can extend wall-clock completion.
    pub fn get_duration(&self) -> f64 {
        if self.loop_max < 0 {
            return f64::INFINITY;
        }
        self.t
            .characters
            .iter()
            .map(|c| c.delay + self.t.character_duration * self.loop_max.max(1) as f64)
            .fold(0.0, f64::max)
    }
    pub fn get_ease(&self) -> &EaseKind { &self.t.ease }
    pub fn set_ease(&mut self, ease: EaseKind) { self.t.ease = ease; }
    pub fn with_ease(mut self, ease: EaseKind) -> Self {
        self.set_ease(ease);
        self
    }
    /// Override the starting value for every character without writing or restarting.
    /// Blendable tweens ignore this setting, like relative property tweens.
    /// A mismatched Variant warns and preserves the previous starting value.
    pub fn set_begin_value(&mut self, value: Variant) {
        if self.t.blendable {
            godot_warn!("[spire characters] Starting value (set by `from(value)`) is ignored in blendable tweens.");
            return;
        }
        let initial = match self.t.effect {
            Effect::Color(..) => value.try_to_relaxed::<Color>().map(|v| Initial::Color(clean_color(v))),
            Effect::Fade(..) => value
                .try_to_relaxed::<f64>()
                .map(|v| Initial::Alpha(unit(v, 1.0, "alpha"))),
            Effect::Offset(..) | Effect::Scale(..) => value
                .try_to_relaxed::<Vector2>()
                .map(|v| Initial::Vector2(clean_vec2(v, false))),
            Effect::Rotation(..) | Effect::Punch(Channel::Rotation, _) | Effect::Shake3(_) => value
                .try_to_relaxed::<Vector3>()
                .map(|v| Initial::Vector3(clean_vec3(v, false))),
            Effect::Punch(..) | Effect::Shake2(..) => value.try_to_relaxed::<Vector2>().map(|v| {
                let v = clean_vec2(v, false);
                Initial::Vector3(Vector3::new(v.x, v.y, 0.0))
            }),
        };
        let initial = match initial {
            Ok(initial) => initial,
            Err(error) => {
                godot_warn!("[spire characters] Invalid `from(value)`: {error}");
                return;
            }
        };
        self.t.explicit_initial = Some(initial);
        for character in &mut self.t.characters {
            character.initial = Some(initial);
            character.initial_applied = false;
        }
    }
    pub fn get_owner(&self) -> &Gd<SpireRichTextLabel> { &self.t.target }
}

impl SpireTweener for SpireTween<CharTweenData> {
    fn play_internal(&mut self) {
        if self.state == State::Stopped {
            self.reset_counters();
            for character in &mut self.t.characters {
                character.restart();
            }
        }
    }
    fn pause_internal(&mut self) {}
    fn stop_internal(&mut self) {
        for character in &mut self.t.characters {
            character.generated = false;
        }
    }
    fn force_complete_internal(&mut self) -> bool {
        if !self.t.target.is_instance_valid() || self.t.characters.is_empty() {
            return false;
        }
        for character in &mut self.t.characters {
            if character.finished {
                continue;
            }
            let leg = if self.loop_max < 0 { character.legs } else { self.loop_max.max(1) - 1 };
            character.sample = Some(calc_animation_position(
                self.t.character_duration,
                self.t.character_duration,
                leg,
                self.loop_mode,
                &self.t.ease,
            ));
        }
        if !self.t.target.is_instance_valid() {
            return false;
        }
        let mut renderer = self.t.target.bind().char_renderer.clone();
        {
            let mut renderer = renderer.bind_mut();
            for character in &mut self.t.characters {
                if character.finished {
                    continue;
                }
                character.finished = true;
                character.apply(&mut renderer, self.t.effect, self.t.blendable, self.t.explicit_initial);
            }
        }
        self.t.target.queue_redraw();
        true
    }
    fn process_internal(&mut self, delta_time: f64, _is_tree_paused: bool) -> AdvanceTimeResult {
        if !self.t.target.is_instance_valid() || self.t.characters.is_empty() {
            return AdvanceTimeResult::ShouldDespawn;
        }
        let owner = ObjectOrNode::Node(self.t.target.clone().upcast());
        match self.check_owner_validity_and_pause_mode(&owner) {
            NodesValidityResult::CanProcess => {}
            NodesValidityResult::DontProcess => return AdvanceTimeResult::Paused,
            NodesValidityResult::SomeNodesDead => return AdvanceTimeResult::ShouldDespawn,
        }
        let Some(step) = self.handle_time_step(delta_time) else { return AdvanceTimeResult::Playing };
        if let Some(initial) = self.t.explicit_initial {
            let mut renderer = self.t.target.bind().char_renderer.clone();
            let mut renderer = renderer.bind_mut();
            for character in &mut self.t.characters {
                character.initialize(&mut renderer, self.t.effect, initial);
            }
        }
        // A previous update may have carried excess across a loop boundary.
        // Preserve it even when this update supplies zero new time.
        let mut shared_excess = f64::INFINITY;
        for character in &mut self.t.characters {
            character.sample = None;
            if character.finished && (self.loop_max < 0 || character.legs < self.loop_max.max(1)) {
                character.finished = false;
            }
            if character.finished {
                continue;
            }
            let local_step = if !character.started {
                character.remaining_delay -= step;
                if character.remaining_delay > 0.0 {
                    continue;
                }
                character.started = true;
                -character.remaining_delay
            } else {
                step
            };
            character.time += local_step;
            character.sample = Some(calc_animation_position(
                self.t.character_duration,
                character.time,
                character.legs,
                self.loop_mode,
                &self.t.ease,
            ));
            if character.time >= self.t.character_duration {
                character.legs += 1;
                let excess = character.time - self.t.character_duration;
                if self.loop_max >= 0 && character.legs >= self.loop_max.max(1) {
                    character.finished = true;
                    shared_excess = shared_excess.min(excess);
                }
                character.time = excess;
            }
        }
        // Callable easing runs before borrowing the renderer, just as method
        // tweens evaluate easing before invoking their update callback.
        if !self.t.target.is_instance_valid() {
            return AdvanceTimeResult::ShouldDespawn;
        }
        let mut renderer = self.t.target.bind().char_renderer.clone();
        {
            let mut renderer = renderer.bind_mut();
            for character in &mut self.t.characters {
                character.apply(&mut renderer, self.t.effect, self.t.blendable, self.t.explicit_initial);
            }
        }
        self.t.target.queue_redraw();
        let legs = self.t.characters.iter().map(|c| c.legs).min().unwrap_or(0);
        let finished = self.t.characters.iter().all(|c| c.finished);
        if legs > self.loop_counter {
            self.handle_loop_finished(if finished { shared_excess } else { 0.0 });
        }
        if finished {
            AdvanceTimeResult::Completed {
                unscaled_excess_time: unscale_time(shared_excess, self.speed_scale),
            }
        } else {
            AdvanceTimeResult::Playing
        }
    }
}

/// A character range with one tween handle. Constructor `duration` is seconds
/// per character per leg; [method get_duration] reports the whole range duration.
/// Each character's initial delay applies once, preserving continuous travelling
/// loops. [signal loop_finished] fires when all characters complete that leg.
#[derive(GodotClass)]
#[class(base = RefCounted, no_init)]
pub struct SpireCharTween {
    pub base:  Base<RefCounted>,
    pub inner: UnsafeCell<TweenPtr<CharTweenData>>,
}

define_base_gd_methods! { SpireCharTween, SpireTween<CharTweenData>, CharTweenData }

#[godot_api(secondary)]
impl SpireCharTween {
    /// Override the starting value for every selected character. Like property
    /// tween [method SpireProperty.from], this replaces first-update capture;
    /// it does not write immediately or restart the tween. On the first active
    /// update after the tween's outer delay, all waiting characters receive this
    /// value before their individual delays. Initialization runs once, and again
    /// after replay, text refresh, or another from() call for waiting characters.
    /// Paused/stopped tweens do not initialize. The value persists
    /// through loops, replay, and text refresh. Later calls replace the start
    /// value at the current playback position, including for delayed characters.
    /// Use Vector2 for offset/scale, Vector3 for rotation, Color for color, and
    /// a number for fade. Punch/shake use their channel's vector type.
    /// Godot-compatible conversions are accepted. Inputs normalize like character
    /// setters. Mismatched types warn and preserve the previous start. Blendable tweens warn and ignore this setting,
    /// like relative property tweens. Returns this same handle for chaining.
    #[func(gd_self)]
    pub fn from(this: Gd<Self>, value: Variant) -> Gd<Self> {
        this.bind().to_mut().set_begin_value(value);
        this
    }

    /// Seconds per animation leg for each character, excluding its start delay.
    #[func]
    pub fn get_character_duration(&self) -> f64 { self.to_ref().get_character_duration() }
    /// Total nominal range duration, including character start delays and all
    /// requested legs. Infinite looping returns infinity.
    #[func]
    pub fn get_duration(&self) -> f64 { self.to_ref().get_duration() }
    #[func]
    pub fn get_ease(&self) -> EaseKind { self.to_ref().get_ease().clone() }
    /// Set easing for each character after its individual start delay.
    #[func(gd_self)]
    pub fn set_ease(this: Gd<Self>, easing: Ease) -> Gd<Self> {
        this.bind().to_mut().set_ease(EaseKind::Basic(easing));
        this
    }
    /// Set each character's temporal easing curve. This is independent of the
    /// spatial curve that determines character start delays.
    #[func(gd_self)]
    pub fn set_ease_curve(this: Gd<Self>, curve: Option<Gd<Curve>>) -> Gd<Self> {
        this.bind()
            .to_mut()
            .set_ease(curve.map_or_else(EaseKind::default, EaseKind::GodotCurve));
        this
    }
    #[func(gd_self)]
    pub fn set_ease_func(this: Gd<Self>, callable: Callable) -> Gd<Self> {
        this.bind().to_mut().set_ease(EaseKind::Callable(callable));
        this
    }
}
