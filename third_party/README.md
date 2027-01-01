# Third-party code we had to change

## wgpu-hal 30.0.2

From [gfx-rs/wgpu](https://github.com/gfx-rs/wgpu), MIT or Apache 2.0 (the licences are in the folder).

**Why:** the Mali driver of Pixel phones refuses to give out descriptor sets from a pool after a while.
wgpu 30 takes that for impossible and panics (`descriptor.rs:208`), some seconds after the start
([#10263](https://github.com/gfx-rs/wgpu/issues/10263)).

**What is changed:** `src/vulkan/descriptor.rs` is the file of commit `573944a971`, in which that was fixed
([#10264](https://github.com/gfx-rs/wgpu/pull/10264)). `KEPT` in `src/vulkan/mod.rs` is ours: it counts how long the driver
keeps the thread of the drawing, for the debug overlay. Apart from that only the examples and files made by
Cargo are left out.

**When it can go:** with Bevy 0.21, which uses wgpu 31, or with a wgpu 30.0.3 that has the fix
([#11397](https://github.com/gfx-rs/wgpu/pull/11397)). Then delete this folder and `[patch.crates-io]` in
`Cargo.toml`. If Cargo warns that the patch "was not used", a newer version has taken its place: check that
it has the fix.
