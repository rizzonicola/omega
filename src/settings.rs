//! The mod's settings and its commands as plain values.

/// The settings, by the keys they are stored under.
pub const GAMMA: &str = "gamma";
pub const GAMMA_LEVEL: &str = "gamma_level";
/// The default gamma level, in percent.
pub const DEFAULT_LEVEL: u32 = 1500;
pub const NOFOG: &str = "nofog";
pub const FLUIDS: &str = "fluids";

/// Where the fog starts while NoFog is on: past anything the game draws.
const FAR: f32 = 1.0e6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub gamma: bool,
    /// The chosen gamma level in percent, 100..=1500.
    pub level: u32,
    pub nofog: bool,
    /// NoFog clears water, lava and powder snow fog too (else the air's only).
    pub fluids: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            gamma: false,
            level: DEFAULT_LEVEL,
            nofog: false,
            fluids: false,
        }
    }
}

impl Settings {
    /// Each setting by its key.
    pub fn entries(self) -> [(&'static str, bool); 3] {
        [
            (GAMMA, self.gamma),
            (NOFOG, self.nofog),
            (FLUIDS, self.fluids),
        ]
    }

    /// Whether NoFog clears this fog: the air's always, the others only with `fluids`.
    pub fn clears(self, atmospheric: bool) -> bool {
        self.nofog && (atmospheric || self.fluids)
    }
}

/// The start and end of a fog that is out of sight.
pub fn cleared_range() -> [f32; 2] {
    [FAR, FAR * 2.0]
}

/// Runs `command` (without its slash) when it is one of the mod's: the
/// settings after it. None for other commands.
pub fn run(before: Settings, command: &str) -> Option<Settings> {
    let mut words = command.split_whitespace();
    let name = words.next()?.to_ascii_lowercase();
    let arg = words.next().map(str::to_ascii_lowercase);
    if words.next().is_some() {
        // Trailing words make it not one of the mod's commands: never guess.
        return None;
    }
    let mut s = before;
    match (name.as_str(), arg.as_deref()) {
        ("omega" | "gamma" | "fullbright" | "fb", Some("max")) => {
            s.level = 1500;
            s.gamma = true;
        }
        ("omega" | "gamma" | "fullbright" | "fb", Some(arg)) if arg.parse::<u32>().is_ok() => {
            // A level sets the boost and turns it on; out-of-range clamps.
            // Parsed once in the guard; the unwrap cannot fail.
            s.level = arg.parse::<u32>().unwrap().clamp(100, 1500);
            s.gamma = true;
        }
        ("omega" | "gamma" | "fullbright" | "fb", arg) => s.gamma = switch(s.gamma, arg)?,
        ("nofog", Some("fluids")) => s.fluids = !s.fluids,
        ("nofog", arg) => s.nofog = switch(s.nofog, arg)?,
        _ => return None,
    }
    Some(s)
}

/// `on`/`off` set it, nothing toggles it; anything else is not the mod's.
fn switch(now: bool, arg: Option<&str>) -> Option<bool> {
    match arg {
        None | Some("toggle") => Some(!now),
        Some("on") => Some(true),
        Some("off") => Some(false),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_toggle_and_set() {
        let off = Settings::default();
        let s = run(off, "gamma").unwrap();
        assert!(s.gamma);
        assert!(!run(s, "FB").unwrap().gamma);
        assert!(run(off, "fullbright on").unwrap().gamma);
        // /omega alone toggles; /omega <percent> sets the level and turns on.
        assert!(run(off, "omega").unwrap().gamma);
        let s = run(off, "omega 300").unwrap();
        assert!(s.gamma && s.level == 300);
        assert_eq!(run(off, "omega 50").unwrap().level, 100);
        assert_eq!(run(off, "omega 9999").unwrap().level, 1500);
        let s = run(off, "omega max").unwrap();
        assert!(s.gamma && s.level == 1500);
        assert!(!run(s, "omega off").unwrap().gamma);
        assert!(run(off, "omega banana").is_none());
        // Trailing words are rejected, never partially run.
        assert!(run(off, "omega 300 extra").is_none());
        assert!(run(off, "omega on please").is_none());
        assert!(run(off, "nofog fluids now").is_none());
        // Overflow and signed/decimal percents are not levels.
        assert!(run(off, "omega 99999999999999999999").is_none());
        assert!(run(off, "omega -300").is_none());
        assert!(run(off, "omega 3.5").is_none());
        assert!(run(off, "nofog on").unwrap().nofog);
        assert!(!run(off, "nofog off").unwrap().nofog);
        assert!(run(off, "nofog fluids").unwrap().fluids);
        assert!(run(off, "nofog maybe").is_none());
        assert!(run(off, "gamemode creative").is_none());
        assert!(run(off, "").is_none());
    }

    #[test]
    fn fog_kinds() {
        let air = Settings {
            nofog: true,
            ..Settings::default()
        };
        assert!(air.clears(true));
        assert!(!air.clears(false));
        assert!(
            Settings {
                fluids: true,
                ..air
            }
            .clears(false)
        );
        assert!(!Settings::default().clears(true));
        let [start, end] = cleared_range();
        assert!(end > start && end.is_finite());
    }
}
