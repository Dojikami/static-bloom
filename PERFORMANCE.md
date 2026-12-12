# Static Bloom 1.3.2 Windows performance

Tested on 12 December 2026 with an Intel Core i9-13900K and GeForce RTX 4090. These are release builds using the game's own drawing, sound and simulation code. The display normally paced the application at about 165 FPS. The results describe this machine.

## What changed

Combat used to switch textures between actors, light, geometry and text. The graphics library keeps streaming buffers for the largest number of draw calls it has needed. A crowded frame could leave a large memory commitment for the rest of a run. That behavior can resemble a leak.

The new renderer shares a texture, reuses vertex and index buffers, caches circle geometry and batches whole shapes in their original order. Combat lists reserve space at the start of a run and can still grow. Damage numbers reuse a formatting buffer within each frame. The audio thread receives volume changes only when the values change. The changes preserve the effect counts, game rules, 60 Hz simulation and default display synchronization.

## Uncapped rendering and audio

With 230 enemies at 1920 × 1080, average uncapped throughput increased **6.8×**. The 99th percentile for draw submission fell from 5.22 to 0.83 ms. The game continues to use its usual synchronization. Only the test's uncapped mode requested swap interval zero. These are average completed application frames per second, including repeated renders between simulation ticks. They measure throughput on this hardware, not monitor refresh or input latency.

| Scene | Original mixed FPS | New mixed FPS | New muted FPS | New fullscreen mixed FPS | Original → new frame P99 at 1080p, mixed |
| --- | ---: | ---: | ---: | ---: | ---: |
| Wave 11 | 2,176 | 6,202 | 6,299 | 3,581 | 0.790 → 0.392 ms |
| 115 enemies | 442 | 2,577 | 2,546 | 2,650 | 2.941 → 0.566 ms |
| 230 enemies | 248 | 1,686 | 1,670 | 1,775 | 5.577 → 0.863 ms |

Fullscreen measured 5119 × 2160 with side bars. The other columns use 1920 × 1080. The two mixed 1080p runs reached the same peak enemy, projectile and effect counts in each scene. In the overload scene the process ended at 270 MiB of private memory, down from 2,713 MiB, and 175 MiB of resident memory, down from 215 MiB.

Mixed runs enabled the game’s normal sound effects, voice limits, fades, three looping music stems and Windows audio mixer. The test multiplied output levels by 0.00001 so the unattended run stayed nearly silent. The muted control skipped one-shot playback and retained the silent music loops. Mixed versus muted uncapped performance differed by less than 2% in each 1080p scene. Small differences can be ordinary run variation. During the soak, the highest block P99 for submitting audio commands was 1.7 microseconds. That timer excludes the asynchronous mixer's CPU time. The test measured its impact on frame pacing without checking audible glitches or output latency.

## Extended sessions

One window, renderer, mixer and temporary profile ran for 15 minutes after warm-up. The test reset combat every 30 seconds, alternating 115 and 230 enemies. It recorded 149,445 frames and 40,413 one-shot sound starts. Peaks reached 230 simultaneous projectiles, 914 effects and 1,290 pickups. The peaks need not occur on the same frame.

![Private memory and frame times sampled every 30 seconds](soak.svg)

| Measurement | First 3 minutes | Final 3 minutes |
| --- | ---: | ---: |
| Average FPS | 164.88 | 165.05 |
| Median of the six block P99 intervals | 6.48 ms | 6.61 ms |
| Median of the six block P99 draw times | 0.79 ms | 0.77 ms |
| Frames over 16.67 ms | 2 | 0 |
| Private memory at interval end | 255.11 MiB | 260.77 MiB |
| Working set at interval end | 164.18 MiB | 168.63 MiB |
| Windows handles at interval end | 391 | 387 |

Private memory stepped from 243.62 MiB after the first crowd to 252.11 MiB after the first overload. It increased another 8.66 MiB over the remaining 14 minutes. The last three minutes stayed between 260.49 and 260.77 MiB. No sustained slowdown or accumulating handles appeared. The observed growth warrants a longer test before ruling out a small leak.

A separate process completed 120 identical campaigns with one temporary profile, handling upgrade, shop, transition, victory and reward logic. All produced the same 36,396 score and 32,475 fight ticks. This covered 18.04 simulated combat hours at 60 Hz, including hit stop. It omitted graphics, audio and profile writes. Private memory ended within 4 KiB of the first campaign, with 65 handles throughout. Median time per campaign was 32.65 ms for the first 20 and 32.77 ms for the last 20.

## Where the long frames occurred

During the soak, **14 of 149,445 frames exceeded 16.67 ms**, nine exceeded 33.33 ms and seven exceeded 50 ms. The P99 in every 30-second block stayed under 6.77 ms. P99 alone conceals the interruptions.

Ten slow frames occurred between minutes 8 and 8½ during the 115-enemy scene. In that same block the application briefly ran above the usual refresh rate, averaging 195.51 FPS despite the stalls. The worst interval lasted 1,325.69 ms. Simulation took 0.026 ms, draw submission 0.411 ms, and audio commands 0.001 ms. The other 1,325.26 ms passed inside `next_frame()`. The Windows System log showed no events during that interval. The subsequent 13 blocks had no frames over 16.67 ms.

The handoff includes framework processing, buffer swapping, Windows messages and scheduling. These measurements isolate the interval but cannot assign the delay to a particular driver or process. The game's brief hit stop when the player takes damage or defeats a boss also pauses combat intentionally while the renderer continues to run.

### Does it follow combat?

One windowed hitch appeared about 10.5 seconds into the second measured scene with both synchronized and uncapped rendering, with sound enabled and muted. Repeating the test with the crowd first and overload second moved the hitch to overload. It ended 30.23 seconds after window configuration began. Just 130,283 main-thread cycles elapsed during the 63.16 ms handoff in that diagnostic run. This suggests a wait rather than heavy combat processing. It does not explain the separate cluster at minute eight.

| New build, mixed audio | Wave 11 P99 | 115 P99 | 230 P99 | Worst frame | Frames over 16.67 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Windowed, default sync | 6.34 ms | 6.34 ms | 6.42 ms | 61.97 ms | 1 |
| Windowed, reordered, default sync | 6.39 ms | 6.42 ms | 6.32 ms | 63.74 ms | 1 |
| Windowed, uncapped | 0.39 ms | 0.57 ms | 0.86 ms | 56.50 ms | 1 |
| Fullscreen, default sync | 6.57 ms | 6.45 ms | 6.54 ms | 10.85 ms | 0 |
| Fullscreen, uncapped | 0.53 ms | 0.56 ms | 0.70 ms | 9.51 ms | 0 |

**If you notice the windowed hitch, try `StaticBloom.exe --fullscreen`.** F11 still toggles the mode. Neither fullscreen pass reproduced the hitch, though each measured only 45 seconds. The timed fullscreen tests used startup fullscreen. The final game executable also completed a 48-scene tour in that mode. No system settings were changed.

## How to reproduce the tests

From the source root on Windows, run each command separately. Keep the window visible, leave the keyboard idle and wait for auto-exit. Escape cancels a graphical test. Each command writes under `captures/timing/after` and replaces its own previous samples. Successful graphical runs write `done.txt`. The comparison baseline was measured before the renderer changes with the same workloads and audio instrumentation.

```powershell
cargo run --release --locked --example frame_times -- --sound
cargo run --release --locked --example frame_times -- --sound --uncapped
cargo run --release --locked --example frame_times -- --uncapped
cargo run --release --locked --example frame_times -- --rotate --sound
cargo run --release --locked --example frame_times -- --fullscreen --sound
cargo run --release --locked --example frame_times -- --fullscreen --uncapped --sound
cargo run --release --locked --example frame_times -- --soak --sound
cargo test --release --locked --example frame_times campaign_soak -- --ignored --nocapture
```

The regular test warms each scene for two seconds and measures 15 seconds. Wave 11 uses Street, Yuki and seed 42 with normal gear and spawns starting 34 seconds into combat. The stress scenes replenish casualties to 115 or 230 before each tick on Flatline wave 12. They use an invulnerable runner, a durable boss and four boosted weapons. AI, damage, drops and VFX remain live. The normal spawn check stops requesting packs around 115. Overload deliberately goes beyond this.

Frame times use the elapsed wall clock between consecutive returns from `next_frame()`, before the 80 ms simulation time cap. P99 is the interval met by 99% of frames. The engine can queue work, so drawing and frame handoff timings are elapsed times on the main thread. A single stage can include scheduling delays. Separate stage percentiles do not add up to the total percentile. In the extended run, short logging and scene reset work between blocks is included in the next interval. Process memory is sampled after each block with the Windows process memory counters. Private bytes measure committed private memory. The working set measures resident pages including shared pages. Neither measures dedicated GPU memory.
