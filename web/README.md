# franken-aggregates.com

The project's website: a static page built with Bun, plus two programs in WebAssembly. The first is this repository's
own Rust. Every number in a figure comes from it, both in the prerendered page and when a visitor moves a control. The
second moves the 3D scenes, on FrankenSim's solvers.

```bash
bun install
bun run wasm     # compile engine/engine.rs against the workspace crates
bun run motion   # compile engine/motion on FrankenSim's crates, then run the plant until it is full
bun run twin     # record the ground waves and the loader's round, then measure every machine; hours on a busy computer
bun run build    # write out/ and check every link, id, heading and link preview
bun run serve    # http://localhost:8847
bun run test     # types, and known answers from both programs
bun run deploy   # wasm, test and build, then wrangler deploy; it needs a finished `bun run motion`
```

- `engine/engine.rs` takes one JSON request on stdin and gives one JSON reply on stdout. It is compiled with `rustc`
  against the libraries cargo builds from the root `Cargo.lock`, so it is not a workspace crate.
- `engine/motion/` is the program behind the 3D scenes. `build.ts` there exports FrankenSim at a pinned commit into
  scratch space and compiles against it with RCH. FrankenSim is never a dependency of the product.
- `engine/dist/` holds what the builds and recordings make and is not in git. `plant.bin` is the crushing line after some
  minutes of running, so that the page opens on a full one.
- `src/figures/_plan.ts` gives the plant's dimensions. The drawing and the physics both read it, so a plate on screen is
  the plate a stone hits. `src/client/motion-worker.ts` lays the scenes out and runs them off the page's main thread.
- `src/motion.test.ts` holds the motion program to answers worked by hand and to a balance of the rock through the plant.
  `src/twin.test.ts` holds the machines to published figures.
- `src/chapters.ts` and `src/home.ts` hold the copy. `src/client/open.ts` holds the opening state of each figure.
- `src/figures/` holds one module per figure, loaded when the reader gets near it, or in idle moments on a computer.
  Files starting with `_` are shared: the scenes, and the parts and materials they are built from.
- A 3D scene is built while the page is being read, so nothing in it may hold up the page. Code that builds one puts
  `await breathe()` (`src/figures/lib.ts`) between its steps, each of a few milliseconds at most. `stage()` there queues
  the scenes: one in view first, then one close by, then the rest. `studio()` (`src/figures/_studio.ts`) puts a finished
  scene on the graphics card in portions and shows the canvas only once it holds a whole picture. All scenes share one
  physics worker, which lets them take turns. `READABLE=1 OUT_DIR=<folder> bun src/build.ts` makes a build to profile.
- `src/facts.ts` reads the registries and counts the source at build time. `src/states.ts` holds the USGS state table.
- `media/share/` holds the link previews: `<page>.jpg` at 1200x630 for Open Graph and `<page>-x.jpg` at 1200x600 for X.
  Each is the page's own figure, running, photographed by `src/share.ts`. Retake them with
  `CHROME=/path/to/chrome bun run share` after changing a headline, a tile or a scene, then build again. Name `yard`,
  `strip`, `home`, a chapter or a demo to retake only those. `yard` and `strip` are the still pictures shown while those
  two scenes load.
- The build overwrites `out/` in place. Scripts and data of the builds before it, over three days, stay online for pages
  that are still open. All other leftovers are listed in `out/.assetsignore`, so they are never uploaded.
- While a new version goes up, a page can ask for a script a moment before it is there. `worker.js` keeps browsers from
  remembering that answer, and `src/client/again.ts` asks again for scripts, data files, programs and workers.

## The digital twin

Every machine in the 3D scenes is built from published figures, moved by FrankenSim's solvers, and then measured against
what its papers print. `/machines/` on the site shows all of it, and is written from the same files:

| File | What it holds |
| --- | --- |
| `src/measured.ts` | Every published figure, with its paper, its place in the paper and the day it was read. Estimates of ours say how they were made. |
| `src/twin.ts` | What each machine is held against, how far off it may be, and whether anything in the model was fitted to it. |
| `src/weaver.ts` | 214 gage readings from sixteen test shots at Weaver Quarry, Iowa (Bureau of Mines Bulletin 656). |
| `engine/measure.ts` | Runs the machines and writes what they did to `engine/dist/twin.json`. |
| `engine/survey.ts` | Measures a heap of stones the way a drone survey does: the space under its top, and how much of that is rock. |
| `engine/sieve.ts` | Runs the jaw crusher and puts what it makes through the openings of a published size chart. |
| `src/twin.test.ts` | Fails if a result has moved out of bounds, or if the record was made by another program than the one the page loads. |

| Machine | Program | Its figures and drawing | What is worked out |
| --- | --- | --- | --- |
| Stones | `world.rs` | `_stone.ts` | Rigid polyhedra with rounded edges, contact with friction, and breakage by the energy of a squeeze |
| Crushing plant | `machines.rs`, `world.rs` | `_plan.ts`, `_plant.ts` | The jaw's crank and toggle, the feeder and the screen on their springs, and every stone on them |
| Wheel loader | `loader.rs` | `_digger.ts`, `_loader.ts` | Frame, axles, Z-bar linkage, cylinders, pump, gears and tires, in the upright plane it drives in |
| Road truck | `truck.rs` | `_tractor.ts`, `_rig.ts` | Axles on springs, engine, twelve gears, air brakes and a driver, in the upright plane it drives in |
| Survey drone | `drone.rs` | `_craft.ts`, `_drone.ts` | Four rotors that each draw air through their disc, an autopilot, and Dryden gusts |
| Blast | `quake.rs`, `world.rs` | `_shake.ts`, `_bench3d.ts` | Waves through layered ground around each hole, the frame of a house, and the rock as it falls |

What has to be made again after a change:

| Changed | Run |
| --- | --- |
| Anything in `engine/motion/` | `bun run motion`, then `bun run twin` |
| `_plan.ts`, `_stone.ts` or the plant in `motion-worker.ts` | `bun engine/motion/build.ts --settle`, then `bun engine/measure.ts` |
| `_digger.ts`, `_face.ts` or `_round.ts`, or the shapes that `family()` cuts | `bun engine/dig.ts pile`, `bun engine/dig.ts`, then `bun engine/measure.ts` |
| The layers or the hole in `_shake.ts` | `bun engine/ground.ts`, then `bun engine/measure.ts` |
| A figure in `measured.ts` that a machine reads | `bun run twin` |

`engine/dig.ts` pours a face of blasted rock, lets it run out to its own slope, and works one round of the loader through
it. Stones are followed one by one at half-millisecond steps, which takes many times longer than the round itself, so
the page plays the record. The rock's sizes are those of a real shot whose muckpile was weighed over sieves. Pieces under
0.2 m are left out, and the loader's turns are laid on afterwards along the path its joint allows; the page says both.
The bucket's fill is the space its load takes up over the shell, against the rated heap. The face is held against a
muckpile that was surveyed before anybody dug it. Tables of loose rock are for rock after digging, which lies looser.

The jaw is held against the 6 in column of a published size chart, the nearest to the 158 mm at which its linkage
closes. The chart doesn't say how full its crushers ran. With the chamber kept full the jaw is within 8 points of it
at every sieve; fed at the plant's 520 tons an hour it is coarser, by up to 13 points in one run and 11 in another.
Nothing in the jaw was adjusted to the chart, but the full chamber and the 8 points were settled on after both results
were in. The page draws both curves and says so.

The jaw's rate does not match. With its chamber kept full it passes 914 metric tons an hour, where Metso's table gives
484 to 654 at a 150 mm setting and 581 to 800 at 175, and it draws about 205 kW of a rated 160. Its sizes come out
right and its rate too high, so take no capacity from it. The plant on the page feeds it 520 short tons an hour, well
below both.
