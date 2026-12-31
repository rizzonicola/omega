//! The gamma boost: while Omega's gamma setting is on, the renderer's gamma
//! is held at the chosen level (100–1500%); while it is off, the player's own brightness is restored.
//!
//! Adapted from Gamma by qwinterx (MIT, https://github.com/qwinterxxx/horizon-gamma):
//! only `renderer.gamma` is ever written below maximum, never `settings.gamma`, so the
//! configured brightness in `options.txt` survives options saves and removing
//! the mod leaves nothing stale behind. At maximum the mixin also forces the
//! renderer's uniform full-light lightmap, ignoring torches and lanterns;
//! Horizon rewrites that flag every frame before the mixin runs, so turning
//! Omega off (or below maximum) restores Horizon's own value automatically. Unlike Gamma, Omega applies the boost
//! also on external servers, where Horizon holds its own Fullbright off; that
//! is the point of this native variant, and the server-rules risk is the
//! player's to judge.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// The boosted renderer gamma: 1500%.
pub const GAMMA_HIGH: f32 = 15.0;
/// The most the vanilla brightness slider can set.
const GAMMA_VANILLA_MAX: f32 = 1.0;
/// Fallback when the configured brightness is not a sane slider value.
const DEFAULT_NORMAL_GAMMA: f32 = 0.5;

/// The boost the player wants, in percent (0 = off), mirrored from the mod's
/// gamma settings each client tick for the mixin helper on the render path.
static WANTED: AtomicU32 = AtomicU32::new(0);
/// Whether the boost is currently written into the renderer. Tracked because
/// a 100% boost writes 1.0, which the vanilla slider can also produce: only
/// this flag tells "our 1.0, restore on off" from "the player's own 1.0".
static APPLIED: AtomicBool = AtomicBool::new(false);

pub fn set_wanted(percent: Option<u32>) {
    // 0 is the off sentinel, never a level: Some(0) means off, not 100%.
    WANTED.store(
        percent.filter(|&p| p != 0).map_or(0, clamp_percent),
        Ordering::Relaxed,
    );
}

/// A chosen level kept inside 100..=1500 percent.
pub fn clamp_percent(percent: u32) -> u32 {
    percent.clamp(100, 1500)
}

/// The renderer gamma to write this frame, or `None` to leave it alone.
///
/// Near-stateless on purpose: an options save rewrites `renderer.gamma` from
/// the settings, and the next frame simply reapplies the boost. Turning the
/// setting off restores the player's configured brightness whenever the
/// boost is (or was) written: `applied` covers the 100% level and a NaN
/// renderer value, the above-vanilla check covers a boost left by a
/// previous session of the mod.
pub fn gamma_target(
    wanted_percent: Option<u32>,
    settings_gamma: f32,
    renderer_gamma: f32,
    applied: bool,
) -> Option<f32> {
    if let Some(percent) = wanted_percent.filter(|&p| p != 0) {
        let target = clamp_percent(percent) as f32 / 100.0;
        (renderer_gamma != target).then_some(target)
    } else if applied || renderer_gamma > GAMMA_VANILLA_MAX {
        Some(normal_gamma(settings_gamma))
    } else {
        None
    }
}

/// Whether the boost is at maximum, where the lightmap goes uniform.
///
/// At 1500% the gamma extrapolation alone leaves a visible artefact: warm
/// torch/lantern tint has almost no blue, so extrapolating it crushes the
/// blue channel to zero near light sources and that ring looks semi-dark
/// orange against the neutral maximum elsewhere. Forcing the renderer's
/// uniform full-light lightmap at maximum ignores every light source, so
/// all blocks sit at the same brightness. Below maximum the graduated
/// gamma look is kept, contrast near torches included.
pub fn uniform_for_percent(wanted_percent: Option<u32>) -> bool {
    wanted_percent.filter(|&p| p != 0).map(clamp_percent) == Some(1500)
}

/// The wanted level in percent, or `None` while the boost is off, reading the
/// mirrored setting.
pub fn wanted_percent() -> Option<u32> {
    let percent = WANTED.load(Ordering::Relaxed);
    (percent != 0).then_some(percent)
}

/// What Omega hands shader packs each frame, in `frame.mods[0]` (the native
/// `shader_params` channel). A pack that lights terrain itself never sees the
/// renderer's gamma this boost writes (`frame.brightness` is the Brightness
/// option), so without this the boost would brighten only what Horizon draws
/// with vanilla's light. The slot is: x the gamma level as a factor (1.0 to
/// 15.0, 0 while off), y 1 at maximum (uniform light), z a NoFog bitmask
/// (1 NoFog on, 2 its fluids option on), w a magic number saying the slot is
/// Omega's, not another mod's. A pack reads it only while its own
/// compatibility option is on; packs that never read `frame.mods` are
/// unaffected.
///
/// `None` while neither the boost nor NoFog is on: Horizon zeroes the array
/// every frame, so an idle Omega claims nothing and leaves the slot to any
/// other native mod. The fluids flag alone claims nothing either; it only
/// widens NoFog.
pub const SHADER_PARAMS_MAGIC: f32 = 7913.0;

pub fn shader_params(nofog: bool, fluids: bool) -> Option<[f32; 4]> {
    let wanted = wanted_percent();
    if wanted.is_none() && !nofog {
        return None;
    }
    Some([
        wanted.map_or(0.0, |percent| clamp_percent(percent) as f32 / 100.0),
        f32::from(uniform_for_percent(wanted)),
        f32::from(nofog) + 2.0 * f32::from(fluids),
        SHADER_PARAMS_MAGIC,
    ])
}

/// Whether Omega may write `next` into the shared slot: only when it is
/// still empty (Horizon zeroes it each frame) or already Omega's. The eight
/// `frame.mods` slots have no allocation between native mods, so a mod that
/// wrote first keeps its values; if another mod writes after Omega, the
/// magic number stops a pack from reading its values as Omega's.
pub fn claim_shader_params(current: [f32; 4], next: [f32; 4]) -> Option<[f32; 4]> {
    (current == [0.0; 4] || current[3] == SHADER_PARAMS_MAGIC).then_some(next)
}

/// `uniform_for_percent` for the mixin helper, reading the mirrored setting.
pub fn uniform_wanted() -> bool {
    let percent = WANTED.load(Ordering::Relaxed);
    uniform_for_percent((percent != 0).then_some(percent))
}

/// `gamma_target` for the mixin helper, reading the mirrored setting.
pub fn tick_target(settings_gamma: f32, renderer_gamma: f32) -> Option<f32> {
    let percent = WANTED.load(Ordering::Relaxed);
    let applied = APPLIED.load(Ordering::Relaxed);
    let write = gamma_target(
        (percent != 0).then_some(percent),
        settings_gamma,
        renderer_gamma,
        applied,
    );
    // The helper writes whatever this returns, this same frame.
    APPLIED.store(percent != 0, Ordering::Relaxed);
    write
}

fn normal_gamma(settings_gamma: f32) -> f32 {
    if settings_gamma.is_finite() && (0.0..=GAMMA_VANILLA_MAX).contains(&settings_gamma) {
        settings_gamma
    } else {
        DEFAULT_NORMAL_GAMMA
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boost_applies_and_holds() {
        assert_eq!(gamma_target(Some(1500), 0.75, 0.75, false), Some(GAMMA_HIGH));
        // Already boosted: no rewrite, frame after frame.
        assert_eq!(gamma_target(Some(1500), 0.75, GAMMA_HIGH, false), None);
    }

    #[test]
    fn boost_reapplies_after_an_options_save() {
        // Saving options rewrites renderer.gamma from settings.gamma (0.35);
        // the next frame puts the boost back, settings untouched.
        assert_eq!(gamma_target(Some(1500), 0.35, 0.35, false), Some(GAMMA_HIGH));
    }

    #[test]
    fn turning_off_restores_the_configured_brightness() {
        assert_eq!(gamma_target(None, 0.75, GAMMA_HIGH, false), Some(0.75));
        assert_eq!(gamma_target(None, 0.0, GAMMA_HIGH, false), Some(0.0));
        assert_eq!(gamma_target(None, 1.0, GAMMA_HIGH, false), Some(1.0));
    }

    #[test]
    fn idle_off_never_touches_vanilla_brightness() {
        assert_eq!(gamma_target(None, 0.25, 0.25, false), None);
        assert_eq!(gamma_target(None, 1.0, 1.0, false), None);
        // The player moved the slider while off: renderer already matches.
        assert_eq!(gamma_target(None, 0.9, 0.9, false), None);
    }

    #[test]
    fn chosen_level_is_percent_over_a_hundred() {
        assert_eq!(gamma_target(Some(300), 0.75, 0.75, false), Some(3.0));
        assert_eq!(gamma_target(Some(300), 0.75, 3.0, false), None);
        // Changing level while on rewrites to the new level.
        assert_eq!(gamma_target(Some(500), 0.75, 3.0, false), Some(5.0));
        // Out-of-range levels clamp to 100..=1500.
        assert_eq!(gamma_target(Some(50), 0.75, 0.75, false), Some(1.0));
        assert_eq!(gamma_target(Some(9999), 0.75, 0.75, false), Some(GAMMA_HIGH));
        assert_eq!(clamp_percent(300), 300);
    }

    #[test]
    fn hundred_percent_boost_still_restores_on_off() {
        // 100% writes 1.0, indistinguishable from the slider's own maximum:
        // only the applied flag knows to restore the configured 0.5.
        assert_eq!(gamma_target(Some(100), 0.5, 0.5, false), Some(1.0));
        assert_eq!(gamma_target(None, 0.5, 1.0, true), Some(0.5));
        // The player's own 1.0 with no boost applied is left alone.
        assert_eq!(gamma_target(None, 1.0, 1.0, false), None);
        // A NaN renderer value is repaired while applied, ignored otherwise.
        assert_eq!(gamma_target(None, 0.5, f32::NAN, true), Some(0.5));
        assert_eq!(gamma_target(None, 0.5, f32::NAN, false), None);
        // Some(0) is off, never a clamped-up 100% boost.
        assert_eq!(gamma_target(Some(0), 0.5, 0.5, false), None);
    }

    #[test]
    fn uniform_lightmap_only_at_maximum() {
        // Maximum ignores every light source; below it the graduated
        // gamma look (and its torch contrast) is kept.
        assert!(uniform_for_percent(Some(1500)));
        // Above-maximum requests clamp to maximum, so they are uniform too.
        assert!(uniform_for_percent(Some(9999)));
        assert!(!uniform_for_percent(Some(1490)));
        // The exact boundary: 1499% is still graduated, 1501% clamps up.
        assert!(!uniform_for_percent(Some(1499)));
        assert!(uniform_for_percent(Some(1501)));
        assert!(!uniform_for_percent(Some(300)));
        assert!(!uniform_for_percent(Some(100)));
        // Off is never uniform, whatever the stored level was.
        assert!(!uniform_for_percent(None));
        assert!(!uniform_for_percent(Some(0)));
    }

    #[test]
    fn uniform_transitions_max_below_max_off() {
        // The only test touching the mirrored WANTED/APPLIED atomics, so
        // parallel tests cannot race it. Sequence the mixin helper sees:
        // maximum (uniform + gamma 15), below maximum (graduated again,
        // Horizon's hold_fullbright has already rewritten the flag), off
        // (configured brightness restored), then idle (nothing touched).
        set_wanted(Some(1500));
        assert!(uniform_wanted());
        assert_eq!(tick_target(0.5, 0.5), Some(GAMMA_HIGH));
        set_wanted(Some(300));
        assert!(!uniform_wanted());
        assert_eq!(tick_target(0.5, GAMMA_HIGH), Some(3.0));
        set_wanted(None);
        assert!(!uniform_wanted());
        assert_eq!(tick_target(0.5, 3.0), Some(0.5));
        assert_eq!(tick_target(0.5, 0.5), None);
        // Back to maximum from off, then leave the globals clean.
        set_wanted(Some(1500));
        assert!(uniform_wanted());
        assert_eq!(tick_target(0.5, 0.5), Some(GAMMA_HIGH));
        set_wanted(None);
        assert_eq!(tick_target(0.5, GAMMA_HIGH), Some(0.5));
        // The shader-pack slot follows the same mirrored setting: idle
        // claims nothing, maximum is 15 with the uniform flag, and NoFog
        // rides along as a bitmask with its fluids option.
        assert_eq!(shader_params(false, true), None);
        assert_eq!(
            shader_params(true, true),
            Some([0.0, 0.0, 3.0, SHADER_PARAMS_MAGIC])
        );
        set_wanted(Some(300));
        assert_eq!(
            shader_params(true, false),
            Some([3.0, 0.0, 1.0, SHADER_PARAMS_MAGIC])
        );
        set_wanted(Some(1500));
        assert_eq!(
            shader_params(false, false),
            Some([15.0, 1.0, 0.0, SHADER_PARAMS_MAGIC])
        );
        set_wanted(None);
        // The shared slot is claimed only while empty or already Omega's;
        // another native mod's values are never overwritten.
        let next = [3.0, 0.0, 1.0, SHADER_PARAMS_MAGIC];
        assert_eq!(claim_shader_params([0.0; 4], next), Some(next));
        assert_eq!(
            claim_shader_params([1.0, 0.0, 0.0, SHADER_PARAMS_MAGIC], next),
            Some(next)
        );
        assert_eq!(claim_shader_params([1.0, 2.0, 3.0, 4.0], next), None);
    }

    #[test]
    fn insane_settings_gamma_restores_the_default() {
        assert_eq!(
            gamma_target(None, f32::NAN, GAMMA_HIGH, false),
            Some(DEFAULT_NORMAL_GAMMA)
        );
        assert_eq!(
            gamma_target(None, 15.0, GAMMA_HIGH, false),
            Some(DEFAULT_NORMAL_GAMMA)
        );
        assert_eq!(
            gamma_target(None, -1.0, GAMMA_HIGH, false),
            Some(DEFAULT_NORMAL_GAMMA)
        );
    }
}
