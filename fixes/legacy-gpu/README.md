# Legacy GPU compatibility – experimental Windows build

This is a test of the existing renderer, not a second game engine.
Vulkan remains the default. Windows can probe OpenGL ES (ANGLE/D3D11)
when no Vulkan adapter is found. The probe does not guarantee that the
device supports all rendering features or that Bevy can open a window.

## Installation for QA only
1. Download the Windows artifact from the legacy GPU workflow.
2. Make a separate copy of the current installed game (not the original Tzar).
3. Replace only OpenTzar.exe in that copy with the candidate executable.
4. For ANGLE, obtain a matched pair of compatible Windows x64 libEGL.dll
   and libGLESv2.dll from a trusted ANGLE build. Place them next to the EXE.
   The test artifact does not redistribute third-party DLLs.
   See https://wgpu.rs/doc/wgpu/documentation/platforms/angle/index.html
5. From CMD in the game copy, run:
   set "OT_RENDERER=opengl"
   OpenTzar.exe
   To return to automatic probing: set "OT_RENDERER=auto"
   To force Vulkan: set "OT_RENDERER=vulkan"
6. Record the adapter, driver, renderer, game startup, menu, map, sprites,
   fog, player colours, spell effects, fullscreen and any errors.
   Repeat with Vulkan on a supported PC for regression checks.

No DLL downloads, system modifications or changes to the launcher update
channels are made by this patch. The ordinary launcher is unchanged.
The build workflow assembles the same source base and gameplay overlays
as the TEST20.4 editor release workflow. The candidate must be checked
against the current installed game's resources before public rollout.
