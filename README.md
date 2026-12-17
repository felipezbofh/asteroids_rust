# Asteroids (1979) — Native Rust Arcade Clone

A native Rust implementation of the classic **Atari Asteroids (1979)** vector arcade game built without a 6502 CPU emulator and without loading any external ROM files at runtime. Vector geometry, font glyphs, text strings, sound synthesis, physics, flying saucer AI, and high-score entry are compiled natively into standalone Rust modules.

## Architecture

- [`src/assets.rs`](src/assets.rs) — Native DVG vector geometry (`SHIP_SEGS`, `THRUST_SEGS`, `SAUCER_SEGS`, `ASTEROID_SHAPES`, `SHRAPNEL_FRAMES`, `COPYRIGHT_SEGS`), 37-glyph vector font (`FONT_GLYPHS`), and authentic attract/prompt strings decoded from ROM `035127.02`.
- [`src/audio.rs`](src/audio.rs) — Native 44,100 Hz synthesizer (`AsteroidsAudio`) producing 60 Hz frames (`735` samples) for the dynamic two-tone heartbeat thump, laser fire sweeps, LFSR thrust rumble, size-scaled explosions, large/small saucer FM warbles, hyperspace warp, and extra-life chime.
- [`src/audio_macos.rs`](src/audio_macos.rs) — Low-latency macOS CoreAudio ring-buffer output stream (`AudioOutput`).
- [`src/game.rs`](src/game.rs) — Complete native Asteroids simulation & 1024×768 Quadrascan CRT vector renderer (`AsteroidsGame`):
  - Authentic 4-shape asteroid splitting (`20` / `50` / `100` pts), toroidal wrap-around, and wave progression (`4` → `6` → `8` → `10` → `11` rocks)
  - Ship inertia, subtle space drag, 4-bullet limit, and hyperspace with re-entry risk
  - Large (`200` pts) & Small (`1,000` pts) flying saucers with score-scaled aiming accuracy
  - Extra life every `10,000` points, 1P/2P alternating play, Top-10 High Score initial entry, and Attract mode
- [`src/controller.rs`](src/controller.rs) — Game controller subsystem (`ControllerManager`) using Apple `GameController.framework` (`GCController`) with `IOKit` (`IOHIDManager`) HID fallback on macOS, featuring **Auto**, **PS5 DualSense**, **Xbox**, and **Generic** controller profiles.
- [`src/main.rs`](src/main.rs) — Native `macroquad` arcade cabinet window with smooth scaling, CRT phosphor afterglow & scanlines, Free Play default, live controller/status side panel, and audio output.

## Keyboard Controls

| Action | Keys |
| :--- | :--- |
| Insert Coin (`P1` / `P2`) | `5` / `C` (`P2`: `6`) |
| Start Game (`1P` / `2P`) | `1` or `Enter` (`1P`) / `2` (`2P`) |
| Rotate Left / Right | `Left` / `Right` or `A` / `D` (`P2`: `J` / `L`) |
| Thrust | `Up` or `W` (`P2`: `I`) |
| Fire | `Space`, `Z`, or `LCtrl` (`P2`: `K`) |
| Hyperspace | `Down`, `S`, `X`, or `LShift` (`P2`: `O`) |
| Cycle Controller Profile (`Auto` / `PS5` / `Xbox` / `Generic`) | `F5` |
| Toggle Status & Controllers Panel | `Tab` or `E` |
| Toggle Free Play Mode (`FREE PLAY` default / `1C/1C`) | `F3` |
| Toggle CRT Vector Glow & Scanlines | `V` |
| Mute Audio | `M` |
| Pause / Frame Step | `P` / `.` |
| Toggle Bottom Controls Legend | `H` |
| Reset to Attract Mode | `R` |

## Game Controller Profiles

Controllers can insert coins, start 1P/2P games, toggle panels, and fly directly with D-Pad or Left Stick. Connected controllers default to **Auto** detection (`0x054C` Sony/PlayStation, `0x045E` Microsoft/Xbox, or `Generic`), and you can cycle profiles at any time with `F5` or `R3`.

| Profile | Rotate | Thrust | Fire | Hyperspace | Coin / 1P / 2P | Panel / CRT / Profile |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **PS5 DualSense** | D-Pad / Stick | `Up` / `R2` / `Triangle` | `Cross` / `Square` | `Circle` / `Down` | `Create`/`L1` / `Options` / `R1`/`Pad` | `L3`/`PS` / `L2` / `R3` |
| **Xbox** | D-Pad / Stick | `Up` / `RT` / `Y` | `A` / `X` | `B` / `Down` | `View`/`LB` / `Menu` / `RB`/`Share` | `L3`/`Xbox` / `LT` / `R3` |
| **Generic** | D-Pad / Stick | `Up` / `R2` / `North` | `South` / `West` | `East` / `Down` | `Select`/`L1` / `Start` / `R1` | `L3`/`Home` / `L2` / `R3` |

## Build, Run & Test

```bash
# Run in release mode
cargo run --release

# Run the test suite (use --offline if offline)
cargo test --offline
```
