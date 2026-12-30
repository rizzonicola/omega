# Omega

> **Omega** is a WebAssembly fork of [Fullbright & NoFog](https://github.com/Nirokx/horizon-fullbright-nofog) by **Nirokx**, used under the MIT licence with the original copyright and licence retained (see [LICENSE](LICENSE)). Unlike the native original, Omega runs sandboxed in the game with time and memory limits: no native-code permission and no launcher Build step. The mod logic is unchanged from upstream 2.0.0; the fork renames the mod to Omega and ships it as WebAssembly.

Toggle full brightness and the world's fog in [Horizon](https://github.com/horizon-rust/horizon) 26.3.

| Toggle | Default key | Command |
| --- | --- | --- |
| Fullbright | G | `/fullbright [on\|off]` (or `/fb`) |
| NoFog | N | `/nofog [on\|off]` |
| NoFog also in water, lava and powder snow | – | `/nofog fluids` |

The keys can be changed in Controls. The same three toggles are on the mod's page in Options > Mods. Everything is
off until you turn it on, and your choices are kept. Toggling shows no message.

**Fullbright** is the same switch as Horizon's own Fullbright in Video Settings: turning either on or off moves the
other. Your brightness slider is never changed. If you remove the mod while Fullbright is on, turn it off in Video
Settings.

**NoFog** clears the distance fog, including the fog of Blindness and Darkness. The fog's colour and the way
the sky and clouds fade stay as they are.

## Multiplayer

Some servers may not allow brightness or fog changes, and they may trigger an anticheat. Check a server's rules first.

- **Fullbright does nothing on other people's servers.** Horizon holds its Fullbright off there, and this mod respects
  that. You can still flip the toggle; it takes effect once you are back in single player or in a world you host.
- **NoFog does work on servers** when you have turned it on, so you may see further through fog than other players do.
  Turn it off (N or `/nofog off`) where it isn't allowed.

The mod changes only what you see. It sends nothing to the server, and its commands are not sent either.

## Install

Install it from the launcher's **Mods** page, or download `omega.hmod` from
[Releases](https://github.com/rizzonicola/omega/releases) and add it there from the file, or copy it into the
instance game folder's `horizon-mods/`. It is a WebAssembly mod: it runs sandboxed in the game, with time and
memory limits, and needs no native-code permission or Build step.

Omega has its own mod id (`omega`), so its settings and keys are separate from the original Fullbright & NoFog; do not enable both at once.

## What it reads and writes

- Its three settings, in `horizon-mods/.horizon-mod-data/omega/` (`fullbright`, `nofog`, `fluids`).
- Horizon's Fullbright switch, which the game saves with its own settings.

It uses no network and no other files.

## Build

```sh
cargo horizon-mod build --wasm
cargo test
```

The package is written to `target/horizon-mod/omega.hmod`. The mod uses only Horizon's mod API, with no mixins.

## Tested

Built against the `c666da0` SDK pinned in `Cargo.toml`, on Linux x64: the package builds, passes
`cargo horizon-mod check` as sandboxed WebAssembly, fits the Horizon Nightlies of 20-29 December 2026
(`cargo horizon-mod fits`), and the unit tests pass. They cover the commands, which fogs are cleared, and keeping Fullbright
in step with Horizon's switch, including while a server holds it off.

## License

MIT, see [LICENSE](LICENSE). Original mod by Nirokx; Omega fork by Nicola Rizzo.
