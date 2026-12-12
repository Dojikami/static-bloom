# Static Bloom for Windows

Fight through the Ninth Ward in a single-player pixel-art action roguelite for Windows. Choose a runner, fuse weapons, take bounties and build around melee, ranged or hybrid attacks over twelve waves.

![The Regent battle in the Palace Spire](docs/combat.png)

- Six runners, fourteen weapons, eighteen augments, twenty cybernetic upgrades and six boss cores
- Three difficulty modes, a daily seeded run and permanent unlocks
- Original pixel art and procedurally synthesized sound in one native executable

[Player guide](PLAY.md) · [Architecture and tuning guide](ARCHITECTURE.md) · [Balance and testing](TESTING.md) · [Performance](PERFORMANCE.md)

## Build

Use a current stable Rust MSVC toolchain for x86_64-pc-windows-msvc, Visual Studio C++ Build Tools and the Windows SDK. From the project root run the following commands.

```powershell
cargo build --release --locked
cargo test --release --locked -- --nocapture
cargo clippy --release --all-targets -- -D warnings
.\target\release\static_bloom.exe
```

The first build needs the locked crates available locally or via Cargo. The Windows build links the C runtime statically. The resource compiler adds the Explorer icon and version metadata. No service, network connection or external asset directory is needed to play.

## Development

The executable and performance example share [one library](src/lib.rs). Start with [the tuning guide](ARCHITECTURE.md) for weapon and encounter settings, the fixed-step update order and the remaining constraints on expansion. The Windows workflow builds both targets, checks formatting and lints, and runs the automated tests.

Run the game with --playtest for a muted, temporary profile with all runners and chips available. F10 closes this mode. Use --tour to replay scripted gameplay and write 48 numbered PNG captures under captures in the current directory. Frames 20 through 33 isolate each weapon in inventory order. Frames 34 through 47 show enemy attacks, including the windup and release of the final boss volley. Use --tour --attacks to capture five short sequences in captures/attacks at 30 fps for animation review. Set BLOOM_PREVIEW=1 when running the weapon_bank test to render captures/armory.wav in the same order. Existing capture files with the same names are replaced. Neither mode writes to the player profile.

The title illustration, character sheet and three arena backgrounds were generated specifically for Static Bloom using OpenAI image generation. Actor animation, weapon silhouettes, HUD, lettering, sound design and music are implemented in Rust. Macroquad supplies windowing, graphics, audio playback and input. See THIRD_PARTY.txt for dependencies.
