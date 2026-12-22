# franken-aggregates.com

The project's website: a static page built with Bun, plus the repository's own Rust compiled to WebAssembly.
Every number in a figure comes from that engine, both in the prerendered page and when a visitor moves a control.

```bash
bun install
bun run wasm     # compile engine/engine.rs against the workspace crates
bun run build    # write out/ and check every link, id and heading
bun run serve    # http://localhost:8847
bun run test     # types, and known answers from the engine
bun run deploy   # all of the above, then wrangler deploy
```

- `engine/engine.rs` takes one JSON request on stdin and gives one JSON reply on stdout. It is compiled with `rustc`
  against the libraries cargo builds from the root `Cargo.lock`, so it is not a workspace crate.
- `src/chapters.ts` and `src/home.ts` hold the copy. `src/client/open.ts` holds the opening state of each figure.
- `src/figures/` holds one module per figure, loaded when the reader gets near it.
- `media/` holds photographs of the live figures. Retake them with `CHROME=/path/to/chrome bun run share` after
  changing a headline or a scene, then build again. Name `yard`, `home` or a chapter to retake only those.
- The build overwrites `out/` in place and lists leftovers in `out/.assetsignore`, so they are never uploaded.
