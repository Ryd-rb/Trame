# Ember

A two-dimensional falling-sand planet for a Windows handheld. A fresh seed makes a new planet at startup. The world lives in memory until you quit or confirm a new planet.

## Play

| Control | Action |
| --- | --- |
| Touch and drag | Paint a continuous stroke. Hold to pour. Tap a toolbar tool to select it. |
| X or D-pad right | Cycle sand, water, rock, lava, fire, tree, wood, leaves and smoke. D-pad left goes back. |
| B | Hold to erase. The last toolbar tool toggles the eraser. |
| Left stick | Orbit horizontally. Move up and down to pan radially while zoomed in. |
| Right stick | Zoom vertically and fine-tune the orbit horizontally. Click either stick to reset. |
| RT | Paint at the orbit cursor. |
| LB / RB | Shrink or enlarge the brush from 1 to 28 cells. D-pad down and up also work. |
| Y / View | Toggle quarter speed or hide the tools. |
| Menu | Pause. Use D-pad up and down with A, or touch a row. New planet and quit require confirmation. B resumes. |

The mouse draws with the left button and erases with the right. The wheel zooms. Arrow keys orbit and zoom, W and S pan, R resets, 1–9 select a tool, X cycles, E erases, Y changes speed and H hides the tools. Use the bracket keys for brush size and Escape or Space for the menu.

## Build from Trame source

The separate [Ember repository](https://github.com/Ryd-rb/Ember) contains only Trame modules. Its tree at [693a50d](https://github.com/Ryd-rb/Ember/tree/693a50dacad5dcd0e0e35096f121380972ab7a4c) matches [the application here](ember/). Use the Windows prerequisites and one-time dependency fetch in [the surface compiler guide](../bootstrap/surface/). From this Trame checkout, with a sibling Ember checkout and an unused local destination, run

```powershell
New-Item -ItemType Directory -Force private/ember/local | Out-Null
node tools/tramec-surface.mjs ../Ember private/ember/local/Ember.exe
```

You can also supply `games/ember` as the first argument. Run the resulting private development candidate directly for fullscreen play. `--windowed` selects a window and `--seed 6221105` fixes the starting world. The executable is built for the local CPU unless `--portable` is specified at build time. The Windows player uses Vulkan 1.3 and the system fonts. The compiler, native device runtime and operating system have dependencies outside Trame. No game-specific code, assets or shader source are supplied by the device runtime.

## How it works

* [The application](ember/main.trame) declares the devices, memory, checks, loop and render passes. [The kernel profile](../bootstrap/kernel/) expands the CPU functions to validated UM-S. The development bootstrap lowers them to native code through Rust and LLVM. The game loop does not interpret source at run time.
* [The planet](ember/planet.trame) packs a kind, variation, lifetime and step tag into each of 1,048,576 words. Two banks of 16,384 words schedule active 8 × 8 tiles. Changes wake neighboring tiles. The core attracts grains and liquids, while gases rise outward. Sand displaces water. Lava ignites wood and leaves and cools to rock against water. Trees grow roots, tapering trunks, branches and foliage using only wood and leaves. Empty space and the tree brush introduce no additional substance.
* [The camera](ember/orbit.trame) uses fixed point and a shared view transform for projection and input. [The controller](ember/hands.trame) tracks up to twelve simultaneous contacts, including mouse and trigger. It schedules 120 simulation steps per second at normal speed and limits catch-up to five steps per frame. Loss of focus suspends painting and pauses the planet.
* [The interface](ember/interface.trame) lays out the controls and produces draw commands. [The six shader functions](ember/optics.trame) run the screen triangle, sky, light field, scene, panel geometry and ink. The [GPU compiler](../bootstrap/gpu/) emits binary SPIR-V directly. Vulkan builds native pipelines on the device. No separate shader language or external shader frontend is required.

## Evidence and limits

Run `node tools/verify.mjs --ember` to check the four compiler components and the application on a provisioned Windows host. Build through the wrapper above to include the comparison with the actual candidate. The [Trame checks](ember/checks.trame) cover generated terrain, gravity, material interactions, conservation in a closed test, tree growth and burning, borders, clock rollovers, touch and controller input, menu behavior, camera geometry and bounded interface work. The CPU replay compares declared gameplay arrays. Device probes exercise the render path and check submission and validation results. Review appearance manually.

| [Finite property](ember/laws.trame) | Tested domain | Tuples |
| --- | --- | ---: |
| Address and tile extents | Every cell, including the inactive margin | 1,048,576 |
| Gravity direction | Both bias endpoints at each offset from −510 to 510 on each axis | 2,084,882 |
| Signed orbit range and cardinal points | Every phase in one revolution | 4,194,304 |
| Stick dead zone, range and sign | Every signed 16-bit value and both dead zones | 131,072 |
| Update tag and clock transition | Every phase in the first and last 65,535-step windows | 131,070 |
| Fresh cell fields | Nine kinds, 32 grain values and 64 life values | 18,432 |
| Brush rules | Nine prior kinds and nine deposits over the field combinations with a fixed prior tag | 165,888 |
| Palette mapping | Every pair of ten positions including erase | 100 |

The [finite evaluator](../bootstrap/finite/) checked all 7,774,324 tuples against the original source and the typed UM-S expansion, with 650,714,385 UM-S ticks. The native replay also checked every result and the tick totals. The reference test exercised 532 of 532 syntactic decision outcomes for startup and frame functions across the combined workloads, including direct kernel checks. Across the complete CPU source including test and proof functions the result was 845 of 1,002. The executable matched the source evaluator at twelve checkpoints for the fixed replay. These are separate observations. None establishes every path, every generated guard or every machine instruction.

Two structural checks cover the source translations. The CPU check matched 130 functions, 1,231 blocks, 5,293 steps and 1,323 control transfers in the serialized UM-S. The GPU check matched 27 functions, six stage adapters, 2,943 expanded source expressions and 1,948 body instructions in a 44,832-byte SPIR-V module. The build checked that exact module against the embedded candidate payload.

Initial development measurements used the Radeon 890M on this Windows handheld at 1920 × 1080. A 240-frame hidden Vulkan validation run measured median GPU command time of 0.907 ms and p95 of 0.930 ms. Median update through presentation was 8.312 ms with p95 of 9.441 ms. In a separate 600-frame trial under concurrent compiler load those latter values were 8.203 and 50.830 ms. A subsequent 720-frame validation run from the separate source checkout measured 0.899 ms median GPU time, and 8.300 ms median and 8.851 ms p95 through presentation. The latter timings include presentation backpressure and do not measure physical input latency. The driver returned AMD instruction listings for all four pipelines. The probe detected ten touch contacts and an XInput controller. A hands-on physical input trial remains open.

The compiler's initial forced inlining of wrappers with different buffer lengths duplicated large bodies. A compiler profile motivated sharing slice implementations and restricting eager inlining to leaves. Captured unoptimized IR dropped from about 203 MB to 22.6 MB. Four paired 720-step trials per workload preserved the mixed and flood activity totals but did not show a consistent run-time speedup. Local logs and symbols remain under the ignored `private/ember` evidence directory.

This is a development exercise. The [release requirements](../design/spec/05-coverage.md) remain in effect. End-to-end translation, all paths and faults, device scheduling, physical input and timing, correct rendering and the final machine bytes for all admissible inputs have no complete certification. This work changes no accepted work order or release status.
