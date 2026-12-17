# softbuffer 0.4.8, patched

Copied from crates.io, two changes, both so the panel is see-through.
Slint's software renderer writes premultiplied alpha in the top byte of each
pixel, which is what both systems expect:

- `src/backends/wayland/buffer.rs` makes `Argb8888` buffers instead of
  `Xrgb8888` (Wayland).
- `src/backends/cg.rs` makes its `CGImage` with `PremultipliedFirst` instead
  of `NoneSkipFirst` (macOS).

Upstream is adding an `AlphaMode` setting (see CHANGELOG.md, unreleased);
drop this copy and the `[patch.crates-io]` line in the root Cargo.toml once a
softbuffer with it ships and Slint uses it.
