# franken-aggregates.com

The project's website: a static page built with Bun, plus two programs in WebAssembly. The first is this repository's
own Rust. Every number in a figure comes from it, both in the prerendered page and when a visitor moves a control. The
second moves the 3D scenes, on FrankenSim's solvers.

```bash
bun install
bun run wasm     # compile engine/engine.rs against the workspace crates
bun run motion   # compile engine/motion on FrankenSim's crates, then run the plant until it is full
bun run build    # write out/ and check every link, id, heading and link preview
bun run serve    # http://localhost:8847
bun run test     # types, and known answers from both programs
bun run deploy   # wasm, test and build, then wrangler deploy; it needs a finished `bun run motion`
```

- `engine/engine.rs` takes one JSON request on stdin and gives one JSON reply on stdout. It is compiled with `rustc`
  against the libraries cargo builds from the root `Cargo.lock`, so it is not a workspace crate.
- `engine/motion/` is the program behind the 3D scenes: `world.rs` has the stones and what they hit, `machines.rs` the
  jaw's linkage and the shaken boxes, `truck.rs` the suspension, `drone.rs` the drone. `build.ts` there exports
  FrankenSim at a pinned commit into scratch space and compiles against it with RCH. FrankenSim is never a dependency
  of the product.
- `engine/dist/` holds what both builds make and is not in git. `plant.bin` is the crushing line after some minutes of
  running, so that the page opens on a full one. Make it again with `bun engine/motion/build.ts --settle` after any
  change to `src/figures/_plan.ts`, `src/figures/_stone.ts` or `src/client/motion-worker.ts`.
- `src/figures/_plan.ts` gives the plant's dimensions. The drawing and the physics both read it, so a plate on screen is
  the plate a stone hits. `src/client/motion-worker.ts` lays the scenes out and runs them off the page's main thread.
- `src/motion.test.ts` holds the motion program to answers worked by hand and to a balance of the rock through the plant.
- `src/chapters.ts` and `src/home.ts` hold the copy. `src/client/open.ts` holds the opening state of each figure.
- `src/figures/` holds one module per figure, loaded when the reader gets near it. Files starting with `_` are shared:
  the scenes, and the parts and materials they are built from.
- `src/facts.ts` reads the registries and counts the source at build time. `src/states.ts` holds the USGS state table.
- `media/share/` holds the link previews: `<page>.jpg` at 1200x630 for Open Graph and `<page>-x.jpg` at 1200x600 for X.
  Each is the page's own figure, running, photographed by `src/share.ts`. Retake them with
  `CHROME=/path/to/chrome bun run share` after changing a headline, a tile or a scene, then build again. Name `yard`,
  `strip`, `home`, a chapter or a demo to retake only those. `yard` and `strip` are the still pictures shown while those
  two scenes load.
- The build overwrites `out/` in place and lists leftovers in `out/.assetsignore`, so they are never uploaded.
