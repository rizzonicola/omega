//! Omega (native): G toggles an adjustable gamma boost (100-1500%,
//! uniform light at maximum), N toggles the world's fog; `/omega` and
//! `/nofog`, or the mod's page in Options > Mods. The gamma write itself
//! lives in a mixin helper (src/mixins/tick_gamma.rs). The boost and NoFog
//! state are also published to shader packs (`shader_params`, `frame.mods[0]`)
//! so a pack that lights the world itself can follow them.
pub mod gamma;
mod settings;

use mod_api::client::fog::FogType;
use mod_api::{
    self, ClientHost, ClientTickPreEvent, Command, CommandEvent, Flow, Hooks, KeyConflictContext,
    KeyRegistration, RegisterClientCommandsEvent, Registrar, RegistrationContext, RenderFogEvent,
    SettingSpec, ShaderParamsEvent,
};
use settings::{DEFAULT_LEVEL, FLUIDS, GAMMA, GAMMA_LEVEL, NOFOG, Settings};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

const ID: &str = "omega";

/// A toggle key: its id, label and default, and the command it stands for.
const KEYS: [(&str, &str, &str, &str); 2] = [
    ("gamma", "omega.key.gamma", "key.keyboard.g", "gamma"),
    (
        "nofog",
        "omega.key.nofog",
        "key.keyboard.n",
        "nofog",
    ),
];

/// Usages offered for completion/colouring; the `command` hook itself sees
/// every typed line, so parsing does not depend on this list.
const COMMANDS: [&str; 25] = [
    "omega",
    "omega on",
    "omega off",
    "omega max",
    "omega <percent:word>",
    "gamma",
    "gamma on",
    "gamma off",
    "gamma max",
    "gamma <percent:word>",
    "fullbright",
    "fullbright on",
    "fullbright off",
    "fullbright max",
    "fullbright <percent:word>",
    "fb",
    "fb on",
    "fb off",
    "fb max",
    "fb <percent:word>",
    "nofog",
    "nofog on",
    "nofog off",
    "nofog fluids",
    "omega toggle",
];

/// NoFog settings mirrored each client tick, so the per-frame `render_fog`
/// hook needs no host setting reads. At most one tick stale after a change
/// made in the Options screen; key/command changes mirror the same tick.
static NOFOG_ON: AtomicBool = AtomicBool::new(false);
static FLUIDS_ON: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct State {
    /// Whether each of `KEYS` was down last tick: holding one toggles once.
    down: [bool; 2],
}

#[derive(Default)]
struct Mod(Mutex<State>);

fn read(host: &dyn ClientHost) -> Settings {
    let flag = |key| host.setting_bool(key).unwrap_or_default();
    Settings {
        gamma: flag(GAMMA),
        level: host
            .setting_f64(GAMMA_LEVEL)
            .map_or(DEFAULT_LEVEL, |v| gamma::clamp_percent(v.round() as u32)),
        nofog: flag(NOFOG),
        fluids: flag(FLUIDS),
    }
}

/// Runs one of the mod's commands and keeps what it changed; false for any other line.
fn run(host: &dyn ClientHost, command: &str) -> bool {
    let before = read(host);
    let Some(after) = settings::run(before, command) else {
        return false;
    };
    for ((key, old), (_, new)) in before.entries().into_iter().zip(after.entries()) {
        if old != new {
            keep(host, key, new);
        }
    }
    if before.level != after.level {
        host.set_setting(ID, GAMMA_LEVEL, &after.level.to_string());
    }
    true
}

fn keep(host: &dyn ClientHost, key: &str, on: bool) {
    host.set_setting(ID, key, if on { "true" } else { "false" });
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for (key, default) in Settings::default().entries() {
            let label = format!("omega.setting.{key}");
            let tooltip = format!("{label}.tooltip");
            r.register_setting(SettingSpec::toggle(key, label, default).tooltip(tooltip))
                .expect("the setting is valid");
        }
        r.register_setting(
            SettingSpec::range(
                GAMMA_LEVEL,
                "omega.setting.gamma_level",
                100.0,
                1500.0,
                10.0,
                f64::from(DEFAULT_LEVEL),
            )
            .tooltip("omega.setting.gamma_level.tooltip"),
        )
        .expect("the setting is valid");
        for (id, label, key, _) in KEYS {
            r.register_key_mapping(
                KeyRegistration::new(id, key)
                    .label(label)
                    .category("omega.key.category")
                    .context(KeyConflictContext::InGame),
            );
        }
    }

    fn register_client_commands(
        &self,
        host: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        if host.on(ID) {
            event.commands.extend(COMMANDS.map(Command::new));
        }
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        if host.on(ID) && run(host, event.command) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let state = &mut *state;
        if !host.on(ID) {
            gamma::set_wanted(None);
            NOFOG_ON.store(false, Ordering::Relaxed);
            FLUIDS_ON.store(false, Ordering::Relaxed);
            state.down = [false; 2];
            return;
        }
        for ((id, _, _, command), down) in KEYS.into_iter().zip(&mut state.down) {
            let mut clicked = false;
            // The keyboard's repeats of a held key are clicks too.
            while host.consume_click(ID, id) {
                clicked = true;
            }
            if clicked && !*down {
                run(host, command);
            }
            // A key that was up and did not click is still up; only a click
            // or a held key needs the host call to track the release.
            *down = (clicked || *down) && host.is_down(ID, id);
        }
        // Mirror the settings for the render path (mixin helper, render_fog).
        let settings = read(host);
        gamma::set_wanted(settings.gamma.then_some(settings.level));
        NOFOG_ON.store(settings.nofog, Ordering::Relaxed);
        FLUIDS_ON.store(settings.fluids, Ordering::Relaxed);
    }

    /// The boost and NoFog state for shader packs, in `frame.mods[0]` (see
    /// `gamma::shader_params`). Mirrored settings only, like `render_fog`:
    /// the tick mirror already folds in whether the mod is on, and Horizon
    /// zeroes the array every frame, so a disabled or idle mod claims
    /// nothing. An occupied slot is another mod's and is left alone.
    fn shader_params(&self, host: &dyn ClientHost, event: &mut ShaderParamsEvent<'_>) {
        if !host.on(ID) {
            return;
        }
        let next = gamma::shader_params(
            NOFOG_ON.load(Ordering::Relaxed),
            FLUIDS_ON.load(Ordering::Relaxed),
        );
        if let Some(next) = next.and_then(|next| gamma::claim_shader_params(event.params[0], next))
        {
            event.params[0] = next;
        }
    }

    /// The final fog, pushed past the view while NoFog is on. Its colour and the
    /// sky and cloud fade stay as they are.
    fn render_fog(&self, _host: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        // Mirrored settings only: no host calls on the render path. The tick
        // mirror already folds in whether the mod is on.
        let mirrored = Settings {
            nofog: NOFOG_ON.load(Ordering::Relaxed),
            fluids: FLUIDS_ON.load(Ordering::Relaxed),
            ..Settings::default()
        };
        if !mirrored.clears(event.fog_type == FogType::Atmospheric) {
            return;
        }
        let [start, end] = settings::cleared_range();
        event.fog.environmental_start = start;
        event.fog.environmental_end = end;
        event.fog.render_distance_start = start;
        event.fog.render_distance_end = end;
    }
}
