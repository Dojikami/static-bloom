# Playtest notes for Static Bloom 1.3.3

The architecture update passed 27 tests across the shared library and executable. The 288 simulated campaigns produced the same 18 aggregate results as 1.3.2 for wins, waves, kills, levels, cash and remaining health at the reported precision. See [verification.txt](verification.txt). New coverage includes catalog references, attack event draining, rejected profiles, pinned cyberware, exhausted drafts and double acceptance.

The release tour produced all 48 frames. Visual checks included the field guide, level draft, shop, core choice, Regent battle and enemy attacks. A 1920 × 1080 windowed smoke test with full mixing averaged 165.12, 164.32 and 165.05 FPS across the normal, crowd and overload scenes. The crowd had one 81.24 ms frame with 80.78 ms inside the frame handoff. The [longer benchmarks](PERFORMANCE.md) are from 1.3.2.

## Earlier verification

The 1.3.2 release changes how combat is rendered and how audio commands are sent. The Windows tour captured all 48 scenes again. Spot checks covered the title, roster, final boss, a ranged build and two hostile attack scenes. The new geometry test checks that shapes in the same mesh use their own vertices and that each triangle fan closes. See [PERFORMANCE.md](PERFORMANCE.md) for stress tests, frame timing, sound mixing, memory and limitations.

The 1.3.1 Windows playtest checked the FPS overlay in menus and in combat, including toggling it with P and enabling it from Settings. The counter measures actual render frame time over quarter-second intervals. Tests cover frame timing, saving the setting and loading earlier profiles with the overlay hidden.

Version 1.3 includes Windows captures of each hostile projectile type, dash warnings, orbital strikes, blast rings and contact effects. The motion preview uses five deterministic scenes rendered at 30 fps. The player holds fire in these scenes to keep the warnings visible. Regular gameplay captures also cover the effects alongside player fire. The hazard tests check all five warning durations, damage on discharge, hit stop and harmless afterglow. The volley test checks source identity, shot counts and locked dash directions. The 288 simulation results matched 1.2.

Waves last 34 to 56 seconds. The three-second warm-up runs outside combat time. After the clearing pulse starts, the tally and confirmation button appear on frame 42. The recap waits indefinitely for input. A test holds it for another 65,535 simulation frames, then verifies that a pending upgrade still opens before the shop. Boss overtime is unchanged. The longer encounters produce more shards, so level thresholds and cash intervals were adjusted to keep progression close to the original curve.

In 1.2 the first recap ignored an off-button click, then Open Shop took the full $29 into the market. Enter on the second recap took the full $26 into the market. Neither confirmation triggered a purchase.

Live Windows testing covered the opening countdown, pause and resume during combat, wave clear, market and second countdown. The automated tour also captured the clearance pulse, final victory and defeat transition. A regression test pauses frame 75 of the countdown for four seconds, then resumes with all 105 remaining frames intact.

The automated player uses the live simulation and normal shop prices. It circles the arena, seeks the gold Tap, reacts to nearby threats, uses Bloom and tries to build around its starting style. It gets the default Sprout chip, does not accept bounties and uses automatic targeting. Each combination runs seeds 1 through 16.

| Runner | Purchase strategy | Street | Overclock | Flatline |
| --- | --- | ---: | ---: | ---: |
| Yuki | Unrestricted hybrid | 16 | 12 | 6 |
| Ronin | Melee only | 16 | 14 | 9 |
| Byte | Ranged only | 16 | 15 | 6 |
| Brick | Melee only | 16 | 16 | 10 |
| Vex | Ranged only | 15 | 12 | 3 |
| Echo | Unrestricted hybrid | 16 | 16 | 11 |
| Clears out of 96 | | 95 | 85 | 45 |

These are automated wins, not estimates of human win rates. The bot reacts every simulation step, does not manually aim and has limited shop priorities. It favors close combat. On Flatline the ranged specialists remain more demanding. The easiest mode is forgiving for a player who consistently collects shards, uses dash and upgrades in the market.

Initial simulations cleared all difficulties too easily. Iterations reduced the supply of credits and healing, adjusted weapon timing, increased late enemy durability, strengthened boss patterns and added Focus to reward ranged specialization.

The Windows checks covered the title, roster, controls, HUD, combat, character movement, shop purchases, pause and rig inspection. The automated capture run covered three districts, all three bosses, melee, ranged and hybrid play, level drafts, protocol choices and the win screen. Live visual inspection caught a vertical camera inversion and an overlapping title accent. Input checks led to a keyboard fallback, separate pause and resume input frames, and click-to-select portraits.

The 1.3.2 tests included wave timing, pause, pending upgrades on timeout, victory and defeat sequences, the 288-run benchmark, deterministic replay, damage checks for all 14 weapons, upgrade and shop behavior, boss gating, bounty payouts, build tags, dash and Bloom interactions, profile replacement and audio waveform levels. See verification.txt for raw results. The 1.2 build adds individual captures for all fourteen weapons. Every attack sets its own audio event. The sound test generates 42 distinct samples, checks their endpoints, peak amplitudes and RMS levels, and optionally exports a preview. Audio levels were tested numerically. The mix has not been evaluated by ear on different playback devices.
