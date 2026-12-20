# Replacement Shaders (Empty in Clean-Room Public Export)

This directory is reserved for user-supplied HLSL SM 6.6 shader replacements named `<16 hex>.<compute|pixel|vertex|mesh>.hlsl`.

This clean-room public export ships **no** game-specific or reverse-engineered replacement shaders. When you place custom shaders here, `apps/larp/build.rs` generates `nohitch_slots.hlsli` from `crates/larp-gpu/src/descriptor/slots.in.rs` and compiles each `.hlsl` file with `dxc` into `$CARGO_TARGET_DIR/shader-replace/<16 hex>.<stage>.dxil`.
