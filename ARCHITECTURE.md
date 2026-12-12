# Architecture and tuning guide

## Review of 1.3.3

Static Bloom is in good shape for new items, enemy variants and balance passes. A fixed simulation clock, separate gameplay and cosmetic random streams, deterministic campaigns and real Windows frame tests make incremental changes measurable. The biggest maintenance risks were parallel content lists, duplicated timing rules and gameplay choices that the HUD predicted independently. A full engine change would add risk without solving these problems.

| Finding | Change in 1.3.3 |
| --- | --- |
| The benchmark compiled its own list of game files and accepted a different tick duration. | Both executables import the same library. One call to `Run::tick` advances one fixed step. |
| Fourteen weapon attack bits filled the remaining space in a 32-bit sound field. | Weapon events have one flag per catalog entry. Named cues use a separate bank. Both drain once per rendered frame. |
| A weapon's speed, animation, melee arc, damage, audio gain and cooldown lived in different files. | Each row in [weapons.rs](src/data/weapons.rs) defines these values. The catalog generates named IDs used in combat, rendering and starting rigs. |
| Spawning, inventory, hit resolution and round transitions shared one large implementation. | Separate modules extend the same `Run`. Each tick borrows one world with no data copies between systems. |
| The UI and simulation independently chose what follows the recap. | `Run::after_wave` supplies the recap text, button and confirmation logic. |
| Repeated input could reapply choices. A pinned implant could become obsolete. Draft selection had an unbounded retry loop. | Phase guards accept a choice once. Rerolls retire exhausted implants. Drafts bound retries and fall back to a valid remaining item. |
| A bad token could shift later profile fields, and an unknown format could be overwritten. | [profile.rs](src/profile.rs) reads both shipped layouts, blocks writes on parse or read failure and retains the existing file. Valid profiles require no conversion. |
| Updating the package version required editing the Windows resource separately. | [build.rs](build.rs) reads Cargo's version when generating Explorer metadata. |

## Runtime boundaries

`src/main.rs` owns the window, focus, player input, accumulator, camera and frame presentation. It also drives the visual tour. [src/lib.rs](src/lib.rs) exposes the implementation used by both the game and the benchmark. The library is an internal project boundary. Its Rust API can change between releases.

The game ticks at 60 Hz. A timer spike contributes at most 80 ms to the simulation. Input for dash and Bloom waits for the next tick. Combat runs in a fixed order so the same seed and player actions produce repeatable results.

1. [game.rs](src/game.rs) advances timers, player abilities, movement and the Tap. Paused phases do not run combat. Hit stop suspends the combat clock.
2. [encounters.rs](src/game/encounters.rs) spawns the next pack and schedules hazards.
3. [combat.rs](src/game/combat.rs) fires equipped weapons, then [pose.rs](src/game/pose.rs) advances the rig and combat resolves projectiles.
4. Enemy AI moves, attacks and resolves contact and hazard damage. Surviving players collect drops and settle kills.
5. [waves.rs](src/game/waves.rs) settles wave rewards once. Confirmation leads to victory, a pending draft, a boss core or the shop. [progression.rs](src/game/progression.rs) owns purchases, fusion, selling and drafting.

Rendering uses the current world. The gameplay random stream controls spawns, loot and attacks. Cosmetic variation uses `vis` or local random streams. Never draw cosmetic random numbers from the gameplay stream. [batch.rs](src/batch.rs) preserves painter order and reuses geometry. Flush before drawing immediate graphics inside a batch.

## Making a change

| Task | Edit and check |
| --- | --- |
| Tune a weapon | Edit its row in [weapons.rs](src/data/weapons.rs). Times are seconds. Reach and speed use the logical 640 × 360 arena. Sweep half-angles and shot spreads are radians. Check automatic targeting and hit feedback in the tour. |
| Add a weapon | Append a catalog entry with a new key. Choose a voice and draw the silhouette and effects in [arsenal.rs](src/arsenal.rs). Implement special behavior in combat and pose code. Add a showcase tick in [sim.rs](src/sim.rs). A unique voice needs synthesis and a duration in [timbre.rs](src/timbre.rs). Run the weapon bank and damage tests. |
| Tune encounters | Edit [data/encounters.rs](src/data/encounters.rs) for wave length, pack size, hazards, district, boss, core choices and enemy base stats. A non-final core wave needs three contiguous core entries. Spawn weights and difficulty multipliers live in the encounter implementation. |
| Change rewards or shop prices | Shared prices, sell value, payout and healing constants live in [data.rs](src/data.rs). Level thresholds, rolls and upgrade effects live in progression. The market displays the actual sell value. |
| Add an upgrade | Add a named entry in [upgrades.rs](src/data/upgrades.rs). Augment application is an exhaustive match. Cyberware requires a trigger in the relevant system and a behavior test. The first and third basic draft pools end before Glass Heart. |
| Add a player setting | Update profile decoding and encoding, test an earlier layout, and wire the control into [ui.rs](src/ui.rs). Use a temporary profile for manual QA. |

## Remaining constraints

- Runner and enemy IDs still correspond to regions of the actor sheet. The six runner records and the unlock bit layout are persisted. Plan a versioned migration before changing their order or number.
- The four market cards, four rig positions and corresponding shortcuts share a fixed layout. Changing slot count also requires a UI pass. Longer labels and descriptions need a visual check.
- Some UI functions still process input while drawing. Extract menu actions into testable state transitions before adding a second input scheme or a substantially larger shop.
- Most tuning is compile-time Rust data. Rebuild to see changes. Existing daily seeds depend on catalog order and random draw order. Keep a rules version if cross-release replay compatibility becomes a requirement.
- The renderer still has an intermittent windowed frame handoff delay on the original test PC. [PERFORMANCE.md](PERFORMANCE.md) describes the observations and limits. Rerun the extended checks after renderer or mixer changes.

Use [TESTING.md](TESTING.md) for the automated balance baseline. When changing gameplay, compare all runner and difficulty combinations, explain intended differences and update the relevant assertions. A deterministic bot cannot judge game feel. Inspect the affected scenes in the native build too.
