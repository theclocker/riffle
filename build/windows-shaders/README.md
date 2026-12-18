# Precompiled Windows shaders

gpui draws on Windows with Direct3D 11. Its HLSL shaders are compiled at build
time with `fxc.exe`, which only exists on Windows. Release builds cross-compile
from Linux, so CI points `GPUI_SHADERS_DIR` here instead.

These `.cso` files were compiled from `gpui_renderer_d3d11` 0.3.0's
`src/shaders.hlsl` (Apache-2.0) exactly as its `build.rs` does for release
builds (`/O3`, shader model 4.1). Regenerate them on Windows whenever the
pinned gpui version changes:

```powershell
./build/compile-shaders.ps1
```
