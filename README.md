# Omega

> **Omega** is a fork of [Fullbright & NoFog](https://github.com/Nirokx/horizon-fullbright-nofog) by **Nirokx** (MIT). This **native** variant replaces the Fullbright effect with a gamma boost whose mechanism is adapted from [Gamma](https://github.com/qwinterxxx/horizon-gamma) by **qwinterx** (MIT). All original copyrights and the licence are retained (see [LICENSE](LICENSE)).
>
> Omega is a native mod: the launcher compiles it into the game after a native-code warning, and it runs **unsandboxed** with your account's permissions. Do not enable it together with the WebAssembly Omega: both use the mod id `omega`.

## What it does

| Toggle | Default key | Command |
| --- | --- | --- |
| Gamma boost | G | `/omega [on\|off\|<percent>\|max]` |
| NoFog | N | `/nofog [on\|off]` |
| NoFog in fluids | — | `/nofog fluids` |

- **G** toggles the gamma boost at the last chosen level (default **1500%**).
- **`/omega 300`** sets the level to 300% and turns the boost on. Levels are clamped to **100–1500%** (`/omega 50` becomes 100%, `/omega 9999` becomes 1500%). Renderer gamma is percent ÷ 100, so 300% is 3.0 and 1500% is 15.0.
- **`/omega max`** sets 1500% and turns the boost on. At maximum the lightmap is uniform: every block sits at the same brightness and torches, lanterns and darkness are ignored, so there is no semi-dark ring where a light source's warm tint would otherwise be amplified. Below maximum the graduated gamma look is kept. `/omega` alone toggles; `/omega on` and `/omega off` set it explicitly. `/gamma`, `/fullbright` and `/fb` accept the same arguments as aliases.
- The level is a range setting (**Options > Mods > Omega > Gamma Level %**), so it persists between sessions and can also be changed with the slider.
- Only the renderer is written, never `settings.gamma`: your configured brightness in `options.txt` is untouched and is restored exactly when the boost turns off or drops below maximum.
- The boost applies in singleplayer **and on servers**, where Horizon holds its own Fullbright off. That is the point of this variant, and it is also why it carries a **server-rules / anticheat risk**: brightness beyond the game's limits may count as an unfair advantage. Use it only where the server allows it.
- NoFog clears atmospheric fog; `/nofog fluids` also clears water, lava and powder-snow fog. Same server-rules caveat.

Horizon's own Fullbright switch is left alone below maximum; at maximum Omega forces the same uniform lightmap directly in the renderer, which is also why it works on servers where Horizon holds its switch off.

## Compatibility

Pinned to Horizon Nightly `b7fad5b` (31 December 2026), Minecraft 26.4.1. The gamma mixin makes it **exact-build-only**: rebuild for each Nightly.

## Install

Native mods are compiled by the launcher, not dropped in like WebAssembly ones. In the launcher's Mods page choose **Add a native mod from GitHub** and enter `https://github.com/rizzonicola/omega`, approve the native-code warning, then choose **Build**; or install the packaged `omega.hmod` from the [releases](https://github.com/rizzonicola/omega/releases) into the instance and choose **Build**. First disable/remove the WebAssembly Omega from the instance so the two `omega` mods never run together.

## Licence

MIT. Copyright Nirokx (Fullbright & NoFog), qwinterx (Gamma), Nicola Rizzo (Omega fork).
