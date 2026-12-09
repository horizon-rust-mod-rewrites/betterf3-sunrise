# BetterF3 for Sunrise

A native Rust rewrite of [TreyRuffy/BetterF3](https://github.com/TreyRuffy/BetterF3) for [Sunrise](https://github.com/sunrise-org/sunrise) (Minecraft: Java Edition 26.3).

## Features

- **Modular, multi-colored debug HUD** split into customizable left and right columns:
  - **Left (default):** Minecraft version & Sunrise build, FPS (color-coded by tier with frame time, FPS cap, and VSync), Graphics options, Server / Ping / Players / Language, Coordinates (color-coded X/Y/Z, Block, Chunk Relative, Chunk, Velocity, Absolute & Horizontal Velocity), Chunks & Region file (`r.x.z.mca`), Location (Dimension, Facing, Rotation, Sky/Block Light, Highest Block heightmaps, Biome, Local Difficulty, Day Ticks, Days Played, Weather), Entity / Camera / Vehicle, Sound, and Help.
  - **Right (default):** System (UTC time, Rust OS/arch runtime, CPU logical cores, GUI display resolution & scale, rendered frame counter) and Targeted Block / Fluid / Entity (coordinates, registry ID, color-coded block/fluid states).
- **Smooth slide-in / slide-out animation** with configurable speed (or instant toggle when animations are disabled).
- **HUD decluttering:** Optionally hides `minecraft:boss_overlay` and `minecraft:scoreboard_sidebar` while BetterF3 is open.
- **Native Sunrise Options > Mods integration** (toggles, sliders, and RGB color picker) plus persistent `config/betterf3.json` for module ordering, colors, and per-line toggles.
- **Chord-safe F3 toggle** (ignores `F3 + <key>` debug chords) plus optional rebindable toggle and config-reload keybindings in Controls.

## Building & Checking

Install `cargo-sunrise-mod` per the [Sunrise modding documentation](https://playsunrise.net/docs/modding/for-agents), then:

```sh
cargo sunrise-mod check
cargo test
cargo sunrise-mod build
```

## License

MIT — see [LICENSE](LICENSE).
