use super::{
    presets::{Effect, PunchSettings, ShakeSettings},
    *,
};

pub(super) fn rotation_at(from: Vector3, to: Vector3, p: f64, mode: RotateMode) -> Vector3 {
    match mode {
        RotateMode::Fast | RotateMode::FastBeyond360 => {
            let mut delta = to - from;
            if mode == RotateMode::Fast {
                for axis in [Vector3Axis::X, Vector3Axis::Y, Vector3Axis::Z] {
                    delta[axis] = (delta[axis] + std::f64::consts::PI as real)
                        .rem_euclid(std::f64::consts::TAU as real)
                        - std::f64::consts::PI as real;
                }
            }
            from + delta * p as real
        }
        RotateMode::WorldAxisAdd => (Quaternion::from_euler(to * p as real) * Quaternion::from_euler(from)).get_euler(),
        RotateMode::LocalAxisAdd => (Quaternion::from_euler(from) * Quaternion::from_euler(to * p as real)).get_euler(),
    }
}

fn punch(channel: Channel, strength: Vector3, duration: f64, vibrato: i32, elasticity: f64) -> Effect {
    Effect::Punch(channel, PunchSettings {
        strength:   clean_vec3(strength, false),
        segments:   segment_count(vibrato, duration),
        elasticity: unit(elasticity, 1.0, "elasticity"),
    })
}

fn shake(
    channel: Channel,
    strength: Vector3,
    duration: f64,
    vibrato: i32,
    randomness: real,
    fade_out: bool,
    mode: ShakeRandomnessMode,
) -> Effect {
    let strength = clean_vec3(strength, true);
    let settings = ShakeSettings {
        strength: [strength.x as f64, strength.y as f64, strength.z as f64],
        segments: segment_count(vibrato, duration),
        randomness: angle(randomness),
        fade_out,
        mode,
    };
    match channel {
        Channel::Rotation => Effect::Shake3(settings),
        _ => Effect::Shake2(channel, ShakeSettings {
            strength: [settings.strength[0], settings.strength[1]],
            segments: settings.segments,
            randomness: settings.randomness,
            fade_out,
            mode,
        }),
    }
}

#[godot_api(secondary)]
impl SpireRichTextLabel {
    /// Animate additional character offsets in pixels.
    /// Select inclusive logical indices; `end_index = -1` selects through the text end.
    /// Use equal start/end indices to animate one character. `duration` is seconds
    /// per character per leg; invalid duration becomes one second. Delay-curve samples
    /// are captured at construction and must be finite, non-negative multiples of duration.
    /// Initial values are captured when each character starts. Missing indices ignore
    /// writes while playback continues. Returns one registered [SpireCharTween].
    /// Blendable playback adds each incremental change, preserving concurrent writes.
    #[func(gd_self, rename = do_offset_chars)]
    pub fn tween_offset_chars(
        this: Gd<Self>,
        to: Vector2,
        duration: f64,
        #[opt(default = EaseKind::Basic(Ease::Default))] delay_curve: EaseKind,
        #[opt(default = 0)] start_index: i64,
        #[opt(default = -1)] end_index: i64,
        #[opt(default = false)] blendable: bool,
    ) -> Gd<SpireCharTween> {
        let duration = duration_or_default(duration);
        let effect = Effect::Offset(Vector2::ZERO, clean_vec2(to, false));
        let tween =
            CharTweenData::build(this, start_index, end_index, duration, delay_curve, effect, blendable).register();
        gd_from_native_tween(tween)
    }

    /// Animate per-axis character scale multipliers; negative values mirror.
    /// Select inclusive logical indices; `end_index = -1` selects through the text end.
    /// Use equal start/end indices to animate one character. `duration` is seconds
    /// per character per leg; invalid duration becomes one second. Delay-curve samples
    /// are captured at construction and must be finite, non-negative multiples of duration.
    /// Initial values are captured when each character starts. Missing indices ignore
    /// writes while playback continues. Returns one registered [SpireCharTween].
    /// Blendable playback adds each incremental change, preserving concurrent writes.
    #[func(gd_self, rename = do_scale_chars)]
    pub fn tween_scale_chars(
        this: Gd<Self>,
        to: Vector2,
        duration: f64,
        #[opt(default = EaseKind::Basic(Ease::Default))] delay_curve: EaseKind,
        #[opt(default = 0)] start_index: i64,
        #[opt(default = -1)] end_index: i64,
        #[opt(default = false)] blendable: bool,
    ) -> Gd<SpireCharTween> {
        let duration = duration_or_default(duration);
        let effect = Effect::Scale(Vector2::ONE, clean_vec2(to, false));
        let tween =
            CharTweenData::build(this, start_index, end_index, duration, delay_curve, effect, blendable).register();
        gd_from_native_tween(tween)
    }

    /// Animate character fill RGBA; target alpha clamps to 0..1 and RGB allows HDR.
    /// Select inclusive logical indices; `end_index = -1` selects through the text end.
    /// Use equal start/end indices to animate one character. `duration` is seconds
    /// per character per leg; invalid duration becomes one second. Delay-curve samples
    /// are captured at construction and must be finite, non-negative multiples of duration.
    /// Initial values are captured when each character starts. Missing indices ignore
    /// writes while playback continues. Returns one registered [SpireCharTween].
    /// Wait for the label's first draw to capture its effective BBCode color.
    /// Blendable playback adds each incremental change, preserving concurrent writes.
    #[func(gd_self, rename = do_color_chars)]
    pub fn tween_color_chars(
        this: Gd<Self>,
        to: Color,
        duration: f64,
        #[opt(default = EaseKind::Basic(Ease::Default))] delay_curve: EaseKind,
        #[opt(default = 0)] start_index: i64,
        #[opt(default = -1)] end_index: i64,
        #[opt(default = false)] blendable: bool,
    ) -> Gd<SpireCharTween> {
        let duration = duration_or_default(duration);
        let effect = Effect::Color(Color::WHITE, clean_color(to));
        let tween =
            CharTweenData::build(this, start_index, end_index, duration, delay_curve, effect, blendable).register();
        gd_from_native_tween(tween)
    }

    /// Animate character alpha toward a target in 0..1, preserving RGB.
    /// Select inclusive logical indices; `end_index = -1` selects through the text end.
    /// Use equal start/end indices to animate one character. `duration` is seconds
    /// per character per leg; invalid duration becomes one second. Delay-curve samples
    /// are captured at construction and must be finite, non-negative multiples of duration.
    /// Initial values are captured when each character starts. Missing indices ignore
    /// writes while playback continues. Returns one registered [SpireCharTween].
    /// Wait for the label's first draw to capture its effective BBCode color.
    /// Blendable playback adds each incremental change, preserving concurrent writes.
    #[func(gd_self, rename = do_fade_chars)]
    pub fn tween_fade_chars(
        this: Gd<Self>,
        to: f64,
        duration: f64,
        #[opt(default = EaseKind::Basic(Ease::Default))] delay_curve: EaseKind,
        #[opt(default = 0)] start_index: i64,
        #[opt(default = -1)] end_index: i64,
        #[opt(default = false)] blendable: bool,
    ) -> Gd<SpireCharTween> {
        let duration = duration_or_default(duration);
        let effect = Effect::Fade(1.0, unit(to, 1.0, "alpha"));
        let tween =
            CharTweenData::build(this, start_index, end_index, duration, delay_curve, effect, blendable).register();
        gd_from_native_tween(tween)
    }

    /// Animate three-axis YXZ Euler rotation in radians, projected orthographically.
    /// Select inclusive logical indices; `end_index = -1` selects through the text end.
    /// Use equal start/end indices to animate one character. `duration` is seconds
    /// per character per leg; invalid duration becomes one second. Delay-curve samples
    /// are captured at construction and must be finite, non-negative multiples of duration.
    /// Initial values are captured when each character starts. Missing indices ignore
    /// writes while playback continues. Returns one registered [SpireCharTween].
    /// Fast uses shortest per-axis deltas; FastBeyond360 retains turns.
    /// WorldAxisAdd/LocalAxisAdd compose before/after the initial rotation.
    /// Blendable playback adds each incremental change, preserving concurrent writes.
    #[func(gd_self, rename = do_rotate_chars)]
    pub fn tween_rotate_chars(
        this: Gd<Self>,
        to: Vector3,
        duration: f64,
        #[opt(default = EaseKind::Basic(Ease::Default))] delay_curve: EaseKind,
        #[opt(default = 0)] start_index: i64,
        #[opt(default = -1)] end_index: i64,
        #[opt(default = RotateMode::Fast)] mode: RotateMode,
        #[opt(default = false)] blendable: bool,
    ) -> Gd<SpireCharTween> {
        let duration = duration_or_default(duration);
        let effect = Effect::Rotation(Vector3::ZERO, clean_vec3(to, false), mode);
        let tween =
            CharTweenData::build(this, start_index, end_index, duration, delay_curve, effect, blendable).register();
        gd_from_native_tween(tween)
    }

    /// Punch character offset using additive deltas; successful completion removes this contribution.
    /// Select inclusive logical indices; `end_index = -1` selects through the text end.
    /// Use equal start/end indices to animate one character. `duration` is seconds
    /// per character per leg; invalid duration becomes one second. Delay-curve samples
    /// are captured at construction and must be finite, non-negative multiples of duration.
    /// Initial values are captured when each character starts. Missing indices ignore
    /// writes while playback continues. Returns one registered [SpireCharTween].
    /// Stopping leaves the last deformation. Blendable playback preserves other contributions.
    #[func(gd_self, rename = do_punch_chars_offset)]
    pub fn tween_punch_chars_offset(
        this: Gd<Self>,
        punch_value: Vector2,
        duration: f64,
        #[opt(default = EaseKind::Basic(Ease::Default))] delay_curve: EaseKind,
        #[opt(default = 0)] start_index: i64,
        #[opt(default = -1)] end_index: i64,
        #[opt(default = 10)] vibrato: i32,
        #[opt(default = 1.0)] elasticity: f64,
        #[opt(default = true)] blendable: bool,
    ) -> Gd<SpireCharTween> {
        let duration = duration_or_default(duration);
        let effect =
            punch(Channel::Offset, Vector3::new(punch_value.x, punch_value.y, 0.0), duration, vibrato, elasticity);
        let tween =
            CharTweenData::build(this, start_index, end_index, duration, delay_curve, effect, blendable).register();
        gd_from_native_tween(tween)
    }

    /// Punch character rotation using additive deltas; successful completion removes this contribution.
    /// Select inclusive logical indices; `end_index = -1` selects through the text end.
    /// Use equal start/end indices to animate one character. `duration` is seconds
    /// per character per leg; invalid duration becomes one second. Delay-curve samples
    /// are captured at construction and must be finite, non-negative multiples of duration.
    /// Initial values are captured when each character starts. Missing indices ignore
    /// writes while playback continues. Returns one registered [SpireCharTween].
    /// Stopping leaves the last deformation. Blendable playback preserves other contributions.
    #[func(gd_self, rename = do_punch_chars_rotation)]
    pub fn tween_punch_chars_rotation(
        this: Gd<Self>,
        punch_value: Vector3,
        duration: f64,
        #[opt(default = EaseKind::Basic(Ease::Default))] delay_curve: EaseKind,
        #[opt(default = 0)] start_index: i64,
        #[opt(default = -1)] end_index: i64,
        #[opt(default = 10)] vibrato: i32,
        #[opt(default = 1.0)] elasticity: f64,
        #[opt(default = true)] blendable: bool,
    ) -> Gd<SpireCharTween> {
        let duration = duration_or_default(duration);
        let effect = punch(Channel::Rotation, punch_value, duration, vibrato, elasticity);
        let tween =
            CharTweenData::build(this, start_index, end_index, duration, delay_curve, effect, blendable).register();
        gd_from_native_tween(tween)
    }

    /// Punch character scale using additive deltas; successful completion removes this contribution.
    /// Select inclusive logical indices; `end_index = -1` selects through the text end.
    /// Use equal start/end indices to animate one character. `duration` is seconds
    /// per character per leg; invalid duration becomes one second. Delay-curve samples
    /// are captured at construction and must be finite, non-negative multiples of duration.
    /// Initial values are captured when each character starts. Missing indices ignore
    /// writes while playback continues. Returns one registered [SpireCharTween].
    /// Stopping leaves the last deformation. Blendable playback preserves other contributions.
    #[func(gd_self, rename = do_punch_chars_scale)]
    pub fn tween_punch_chars_scale(
        this: Gd<Self>,
        punch_value: Vector2,
        duration: f64,
        #[opt(default = EaseKind::Basic(Ease::Default))] delay_curve: EaseKind,
        #[opt(default = 0)] start_index: i64,
        #[opt(default = -1)] end_index: i64,
        #[opt(default = 10)] vibrato: i32,
        #[opt(default = 1.0)] elasticity: f64,
        #[opt(default = true)] blendable: bool,
    ) -> Gd<SpireCharTween> {
        let duration = duration_or_default(duration);
        let effect =
            punch(Channel::Scale, Vector3::new(punch_value.x, punch_value.y, 0.0), duration, vibrato, elasticity);
        let tween =
            CharTweenData::build(this, start_index, end_index, duration, delay_curve, effect, blendable).register();
        gd_from_native_tween(tween)
    }

    /// Shake character offset with interpolated waypoints; successful completion removes this contribution.
    /// Select inclusive logical indices; `end_index = -1` selects through the text end.
    /// Use equal start/end indices to animate one character. `duration` is seconds
    /// per character per leg; invalid duration becomes one second. Delay-curve samples
    /// are captured at construction and must be finite, non-negative multiples of duration.
    /// Initial values are captured when each character starts. Missing indices ignore
    /// writes while playback continues. Returns one registered [SpireCharTween].
    /// Stopping leaves the last deformation. Blendable playback preserves other contributions.
    #[func(gd_self, rename = do_shake_chars_offset)]
    pub fn tween_shake_chars_offset(
        this: Gd<Self>,
        strength: Vector2,
        duration: f64,
        #[opt(default = EaseKind::Basic(Ease::Default))] delay_curve: EaseKind,
        #[opt(default = 0)] start_index: i64,
        #[opt(default = -1)] end_index: i64,
        #[opt(default = 10)] vibrato: i32,
        #[opt(default = 90.0)] randomness: real,
        #[opt(default = true)] fade_out: bool,
        #[opt(default = ShakeRandomnessMode::Full)] randomness_mode: ShakeRandomnessMode,
        #[opt(default = true)] blendable: bool,
    ) -> Gd<SpireCharTween> {
        let duration = duration_or_default(duration);
        let effect = shake(
            Channel::Offset,
            Vector3::new(strength.x, strength.y, 0.0),
            duration,
            vibrato,
            randomness,
            fade_out,
            randomness_mode,
        );
        let tween =
            CharTweenData::build(this, start_index, end_index, duration, delay_curve, effect, blendable).register();
        gd_from_native_tween(tween)
    }

    /// Shake character rotation with interpolated waypoints; successful completion removes this contribution.
    /// Select inclusive logical indices; `end_index = -1` selects through the text end.
    /// Use equal start/end indices to animate one character. `duration` is seconds
    /// per character per leg; invalid duration becomes one second. Delay-curve samples
    /// are captured at construction and must be finite, non-negative multiples of duration.
    /// Initial values are captured when each character starts. Missing indices ignore
    /// writes while playback continues. Returns one registered [SpireCharTween].
    /// Stopping leaves the last deformation. Blendable playback preserves other contributions.
    #[func(gd_self, rename = do_shake_chars_rotation)]
    pub fn tween_shake_chars_rotation(
        this: Gd<Self>,
        strength: Vector3,
        duration: f64,
        #[opt(default = EaseKind::Basic(Ease::Default))] delay_curve: EaseKind,
        #[opt(default = 0)] start_index: i64,
        #[opt(default = -1)] end_index: i64,
        #[opt(default = 10)] vibrato: i32,
        #[opt(default = 90.0)] randomness: real,
        #[opt(default = true)] fade_out: bool,
        #[opt(default = ShakeRandomnessMode::Full)] randomness_mode: ShakeRandomnessMode,
        #[opt(default = true)] blendable: bool,
    ) -> Gd<SpireCharTween> {
        let duration = duration_or_default(duration);
        let effect = shake(Channel::Rotation, strength, duration, vibrato, randomness, fade_out, randomness_mode);
        let tween =
            CharTweenData::build(this, start_index, end_index, duration, delay_curve, effect, blendable).register();
        gd_from_native_tween(tween)
    }

    /// Shake character scale with interpolated waypoints; successful completion removes this contribution.
    /// Select inclusive logical indices; `end_index = -1` selects through the text end.
    /// Use equal start/end indices to animate one character. `duration` is seconds
    /// per character per leg; invalid duration becomes one second. Delay-curve samples
    /// are captured at construction and must be finite, non-negative multiples of duration.
    /// Initial values are captured when each character starts. Missing indices ignore
    /// writes while playback continues. Returns one registered [SpireCharTween].
    /// Stopping leaves the last deformation. Blendable playback preserves other contributions.
    #[func(gd_self, rename = do_shake_chars_scale)]
    pub fn tween_shake_chars_scale(
        this: Gd<Self>,
        strength: Vector2,
        duration: f64,
        #[opt(default = EaseKind::Basic(Ease::Default))] delay_curve: EaseKind,
        #[opt(default = 0)] start_index: i64,
        #[opt(default = -1)] end_index: i64,
        #[opt(default = 10)] vibrato: i32,
        #[opt(default = 90.0)] randomness: real,
        #[opt(default = true)] fade_out: bool,
        #[opt(default = ShakeRandomnessMode::Full)] randomness_mode: ShakeRandomnessMode,
        #[opt(default = true)] blendable: bool,
    ) -> Gd<SpireCharTween> {
        let duration = duration_or_default(duration);
        let effect = shake(
            Channel::Scale,
            Vector3::new(strength.x, strength.y, 0.0),
            duration,
            vibrato,
            randomness,
            fade_out,
            randomness_mode,
        );
        let tween =
            CharTweenData::build(this, start_index, end_index, duration, delay_curve, effect, blendable).register();
        gd_from_native_tween(tween)
    }
}

/// Registered character-range constructors shared with GDScript.
/// Duration is per character per leg. Start-delay samples are captured at
/// construction; initial values are captured when each character starts.
/// Select one character with equal start/end indices, or use `0, -1` for all text.
pub trait SpireDoRichTextCharacters {
    /// See [`SpireRichTextLabel::tween_offset_chars`].
    fn do_offset_chars(
        &mut self,
        to: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween>;
    /// See [`SpireRichTextLabel::tween_scale_chars`].
    fn do_scale_chars(
        &mut self,
        to: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween>;
    /// See [`SpireRichTextLabel::tween_color_chars`].
    fn do_color_chars(
        &mut self,
        to: Color,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween>;
    /// See [`SpireRichTextLabel::tween_fade_chars`].
    fn do_fade_chars(
        &mut self,
        to: f64,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween>;
    /// See [`SpireRichTextLabel::tween_rotate_chars`].
    fn do_rotate_chars(
        &mut self,
        to: Vector3,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        mode: RotateMode,
        blendable: bool,
    ) -> Gd<SpireCharTween>;
    /// See [`SpireRichTextLabel::tween_punch_chars_offset`].
    fn do_punch_chars_offset(
        &mut self,
        punch_value: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        elasticity: f64,
        blendable: bool,
    ) -> Gd<SpireCharTween>;
    /// See [`SpireRichTextLabel::tween_punch_chars_rotation`].
    fn do_punch_chars_rotation(
        &mut self,
        punch_value: Vector3,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        elasticity: f64,
        blendable: bool,
    ) -> Gd<SpireCharTween>;
    /// See [`SpireRichTextLabel::tween_punch_chars_scale`].
    fn do_punch_chars_scale(
        &mut self,
        punch_value: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        elasticity: f64,
        blendable: bool,
    ) -> Gd<SpireCharTween>;
    /// See [`SpireRichTextLabel::tween_shake_chars_offset`].
    fn do_shake_chars_offset(
        &mut self,
        strength: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        randomness: real,
        fade_out: bool,
        randomness_mode: ShakeRandomnessMode,
        blendable: bool,
    ) -> Gd<SpireCharTween>;
    /// See [`SpireRichTextLabel::tween_shake_chars_rotation`].
    fn do_shake_chars_rotation(
        &mut self,
        strength: Vector3,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        randomness: real,
        fade_out: bool,
        randomness_mode: ShakeRandomnessMode,
        blendable: bool,
    ) -> Gd<SpireCharTween>;
    /// See [`SpireRichTextLabel::tween_shake_chars_scale`].
    fn do_shake_chars_scale(
        &mut self,
        strength: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        randomness: real,
        fade_out: bool,
        randomness_mode: ShakeRandomnessMode,
        blendable: bool,
    ) -> Gd<SpireCharTween>;
}

impl SpireDoRichTextCharacters for SpireRichTextLabel {
    fn do_offset_chars(
        &mut self,
        to: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        let this = self.to_gd();
        let _guard = self.base_mut();
        SpireRichTextLabel::tween_offset_chars(this, to, duration, delay_curve, start_index, end_index, blendable)
    }

    fn do_scale_chars(
        &mut self,
        to: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        let this = self.to_gd();
        let _guard = self.base_mut();
        SpireRichTextLabel::tween_scale_chars(this, to, duration, delay_curve, start_index, end_index, blendable)
    }

    fn do_color_chars(
        &mut self,
        to: Color,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        let this = self.to_gd();
        let _guard = self.base_mut();
        SpireRichTextLabel::tween_color_chars(this, to, duration, delay_curve, start_index, end_index, blendable)
    }

    fn do_fade_chars(
        &mut self,
        to: f64,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        let this = self.to_gd();
        let _guard = self.base_mut();
        SpireRichTextLabel::tween_fade_chars(this, to, duration, delay_curve, start_index, end_index, blendable)
    }

    fn do_rotate_chars(
        &mut self,
        to: Vector3,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        mode: RotateMode,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        let this = self.to_gd();
        let _guard = self.base_mut();
        SpireRichTextLabel::tween_rotate_chars(this, to, duration, delay_curve, start_index, end_index, mode, blendable)
    }

    fn do_punch_chars_offset(
        &mut self,
        punch_value: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        elasticity: f64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        let this = self.to_gd();
        let _guard = self.base_mut();
        SpireRichTextLabel::tween_punch_chars_offset(
            this,
            punch_value,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            elasticity,
            blendable,
        )
    }

    fn do_punch_chars_rotation(
        &mut self,
        punch_value: Vector3,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        elasticity: f64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        let this = self.to_gd();
        let _guard = self.base_mut();
        SpireRichTextLabel::tween_punch_chars_rotation(
            this,
            punch_value,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            elasticity,
            blendable,
        )
    }

    fn do_punch_chars_scale(
        &mut self,
        punch_value: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        elasticity: f64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        let this = self.to_gd();
        let _guard = self.base_mut();
        SpireRichTextLabel::tween_punch_chars_scale(
            this,
            punch_value,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            elasticity,
            blendable,
        )
    }

    fn do_shake_chars_offset(
        &mut self,
        strength: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        randomness: real,
        fade_out: bool,
        randomness_mode: ShakeRandomnessMode,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        let this = self.to_gd();
        let _guard = self.base_mut();
        SpireRichTextLabel::tween_shake_chars_offset(
            this,
            strength,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            randomness,
            fade_out,
            randomness_mode,
            blendable,
        )
    }

    fn do_shake_chars_rotation(
        &mut self,
        strength: Vector3,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        randomness: real,
        fade_out: bool,
        randomness_mode: ShakeRandomnessMode,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        let this = self.to_gd();
        let _guard = self.base_mut();
        SpireRichTextLabel::tween_shake_chars_rotation(
            this,
            strength,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            randomness,
            fade_out,
            randomness_mode,
            blendable,
        )
    }

    fn do_shake_chars_scale(
        &mut self,
        strength: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        randomness: real,
        fade_out: bool,
        randomness_mode: ShakeRandomnessMode,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        let this = self.to_gd();
        let _guard = self.base_mut();
        SpireRichTextLabel::tween_shake_chars_scale(
            this,
            strength,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            randomness,
            fade_out,
            randomness_mode,
            blendable,
        )
    }
}

impl SpireDoRichTextCharacters for Gd<SpireRichTextLabel> {
    fn do_offset_chars(
        &mut self,
        to: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        SpireRichTextLabel::tween_offset_chars(
            self.clone(),
            to,
            duration,
            delay_curve,
            start_index,
            end_index,
            blendable,
        )
    }

    fn do_scale_chars(
        &mut self,
        to: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        SpireRichTextLabel::tween_scale_chars(
            self.clone(),
            to,
            duration,
            delay_curve,
            start_index,
            end_index,
            blendable,
        )
    }

    fn do_color_chars(
        &mut self,
        to: Color,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        SpireRichTextLabel::tween_color_chars(
            self.clone(),
            to,
            duration,
            delay_curve,
            start_index,
            end_index,
            blendable,
        )
    }

    fn do_fade_chars(
        &mut self,
        to: f64,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        SpireRichTextLabel::tween_fade_chars(self.clone(), to, duration, delay_curve, start_index, end_index, blendable)
    }

    fn do_rotate_chars(
        &mut self,
        to: Vector3,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        mode: RotateMode,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        SpireRichTextLabel::tween_rotate_chars(
            self.clone(),
            to,
            duration,
            delay_curve,
            start_index,
            end_index,
            mode,
            blendable,
        )
    }

    fn do_punch_chars_offset(
        &mut self,
        punch_value: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        elasticity: f64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        SpireRichTextLabel::tween_punch_chars_offset(
            self.clone(),
            punch_value,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            elasticity,
            blendable,
        )
    }

    fn do_punch_chars_rotation(
        &mut self,
        punch_value: Vector3,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        elasticity: f64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        SpireRichTextLabel::tween_punch_chars_rotation(
            self.clone(),
            punch_value,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            elasticity,
            blendable,
        )
    }

    fn do_punch_chars_scale(
        &mut self,
        punch_value: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        elasticity: f64,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        SpireRichTextLabel::tween_punch_chars_scale(
            self.clone(),
            punch_value,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            elasticity,
            blendable,
        )
    }

    fn do_shake_chars_offset(
        &mut self,
        strength: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        randomness: real,
        fade_out: bool,
        randomness_mode: ShakeRandomnessMode,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        SpireRichTextLabel::tween_shake_chars_offset(
            self.clone(),
            strength,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            randomness,
            fade_out,
            randomness_mode,
            blendable,
        )
    }

    fn do_shake_chars_rotation(
        &mut self,
        strength: Vector3,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        randomness: real,
        fade_out: bool,
        randomness_mode: ShakeRandomnessMode,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        SpireRichTextLabel::tween_shake_chars_rotation(
            self.clone(),
            strength,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            randomness,
            fade_out,
            randomness_mode,
            blendable,
        )
    }

    fn do_shake_chars_scale(
        &mut self,
        strength: Vector2,
        duration: f64,
        delay_curve: EaseKind,
        start_index: i64,
        end_index: i64,
        vibrato: i32,
        randomness: real,
        fade_out: bool,
        randomness_mode: ShakeRandomnessMode,
        blendable: bool,
    ) -> Gd<SpireCharTween> {
        SpireRichTextLabel::tween_shake_chars_scale(
            self.clone(),
            strength,
            duration,
            delay_curve,
            start_index,
            end_index,
            vibrato,
            randomness,
            fade_out,
            randomness_mode,
            blendable,
        )
    }
}
