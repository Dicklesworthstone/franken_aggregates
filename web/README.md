# franken-aggregates.com

The project's website: a static page built with Bun, plus the repository's own Rust compiled to WebAssembly.
Every number in a figure comes from that engine, both in the prerendered page and when a visitor moves a control.

```bash
bun install
bun run wasm     # compile engine/engine.rs against the workspace crates
bun run build    # write out/ and check every link, id, heading and link preview
bun run serve    # http://localhost:8847
bun run test     # types, and known answers from the engine
bun run deploy   # all of the above, then wrangler deploy
```

- `engine/engine.rs` takes one JSON request on stdin and gives one JSON reply on stdout. It is compiled with `rustc`
  against the libraries cargo builds from the root `Cargo.lock`, so it is not a workspace crate.
- `src/chapters.ts` and `src/home.ts` hold the copy. `src/client/open.ts` holds the opening state of each figure.
- `src/figures/` holds one module per figure, loaded when the reader gets near it. Files starting with `_` are shared.
- `src/facts.ts` reads the registries and counts the source at build time. `src/states.ts` holds the USGS state table.
- `media/share/` holds the link previews: `<page>.jpg` at 1200x630 for Open Graph and `<page>-x.jpg` at 1200x600 for X.
  Each is the page's own figure, running, photographed by `src/share.ts`. Retake them with
  `CHROME=/path/to/chrome bun run share` after changing a headline, a tile or a scene, then build again. Name `yard`,
  `home` or a chapter to retake only those. `yard` is the still picture shown while the 3D yard loads.
- The build overwrites `out/` in place and lists leftovers in `out/.assetsignore`, so they are never uploaded.
