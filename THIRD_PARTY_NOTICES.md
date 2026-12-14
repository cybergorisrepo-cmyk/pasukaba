# Third-party notices

Pasukaba is Copyright 2026 KoolHippo LLC and licensed under the Apache License 2.0 (see LICENSE).
It is built on the open-source work below. Thank you to all of these authors.

## Face finder model

- **SeetaFace Engine** frontal face model (`core/assets/seeta_fd_frontal_v1.0.bin`), Copyright (c) 2016, Visual Information Processing and Learning (VIPL) group, Institute of Computing Technology, Chinese Academy of Sciences. BSD 2-Clause license, full text: `core/assets/SEETAFACE-LICENSE.txt`. Used through the `rustface` crate (BSD-2-Clause).
- The model only finds where a face is in the picture. Pasukaba does not recognise or identify people, and nothing leaves the device.

## Fonts

- **Fredoka** (Bold, SemiBold), Copyright 2016 The Fredoka Project Authors, SIL Open Font License 1.1. Full text: `core/assets/fonts/Fredoka-OFL.txt`.
- **Ubuntu Light**, Ubuntu Font Licence 1.0; **Hack**, MIT + Bitstream Vera license; **Noto Emoji**, SIL Open Font License 1.1; **emoji-icon-font**, MIT; bundled by egui (`epaint_default_fonts`). Their license texts follow at the end of this file.

## Test picture

- `core/tests/fixtures/astronaut.png` is a NASA portrait photo, public domain (NASA media usage guidelines). It is used only in tests and is not shipped in the apps.

## Android app libraries

- AndroidX / Jetpack Compose / Material 3 (core, activity, lifecycle, exifinterface, splashscreen), Apache-2.0, Copyright The Android Open Source Project
- Kotlin standard library, Apache-2.0, Copyright JetBrains s.r.o. and contributors
- Face finding on Android uses the system `android.media.FaceDetector` (part of Android, no extra library).

## Rust crates (Windows, Mac and Linux desktop app and core)

All crates below are used under a permissive license. Where a crate offers a choice, Pasukaba uses it under MIT or Apache-2.0.

| Crate | License |
|---|---|
| ab_glyph v0.2.33 | Apache-2.0 |
| ab_glyph_rasterizer v0.1.10 | Apache-2.0 |
| accesskit v0.25.2 | MIT OR Apache-2.0 |
| accesskit_atspi_common v0.21.2 | MIT OR Apache-2.0 |
| accesskit_consumer v0.39.3 | MIT OR Apache-2.0 |
| accesskit_ios v0.3.0 | MIT OR Apache-2.0 |
| accesskit_macos v0.27.3 | MIT OR Apache-2.0 |
| accesskit_unix v0.24.2 | MIT OR Apache-2.0 |
| accesskit_windows v0.35.3 | MIT OR Apache-2.0 |
| accesskit_winit v0.34.3 | Apache-2.0 |
| adler2 v2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| ahash v0.8.17 | MIT OR Apache-2.0 |
| android-activity v0.6.1 | MIT OR Apache-2.0 |
| android-properties v0.2.2 | MIT |
| arboard v3.7.0 | MIT OR Apache-2.0 |
| arrayvec v0.7.9 | MIT OR Apache-2.0 |
| as-raw-xcb-connection v1.0.1 | MIT OR Apache-2.0 |
| async-broadcast v0.7.2 | MIT OR Apache-2.0 |
| async-channel v2.5.0 | Apache-2.0 OR MIT |
| async-executor v1.14.1 | Apache-2.0 OR MIT |
| async-io v2.6.0 | Apache-2.0 OR MIT |
| async-lock v3.5.0 | Apache-2.0 OR MIT |
| async-process v2.6.0 | Apache-2.0 OR MIT |
| async-recursion v1.2.0 | MIT OR Apache-2.0 |
| async-signal v0.2.15 | Apache-2.0 OR MIT |
| async-task v4.8.0 | Apache-2.0 OR MIT |
| async-trait v0.1.92 | MIT OR Apache-2.0 |
| atomic-waker v1.1.2 | Apache-2.0 OR MIT |
| atspi v0.29.0 | Apache-2.0 OR MIT |
| atspi-common v0.13.0 | Apache-2.0 OR MIT |
| atspi-proxies v0.13.0 | Apache-2.0 OR MIT |
| autocfg v1.5.2 | Apache-2.0 OR MIT |
| bit-set v0.10.0 | Apache-2.0 OR MIT |
| bit-vec v0.9.1 | Apache-2.0 OR MIT |
| bitflags v1.3.2 | MIT/Apache-2.0 |
| bitflags v2.13.2 | MIT OR Apache-2.0 |
| block2 v0.5.1 | MIT |
| block2 v0.6.2 | MIT |
| blocking v1.7.0 | Apache-2.0 OR MIT |
| bumpalo v3.20.4 | MIT OR Apache-2.0 |
| bytemuck v1.25.2 | Zlib OR Apache-2.0 OR MIT |
| bytemuck_derive v1.12.1 | Zlib OR Apache-2.0 OR MIT |
| byteorder v1.5.1 | Unlicense OR MIT |
| byteorder-lite v0.1.0 | Unlicense OR MIT |
| bytes v1.12.2 | MIT |
| calloop v0.13.0 | MIT |
| calloop-wayland-source v0.3.0 | MIT |
| cc v1.14.0 | MIT OR Apache-2.0 |
| cfg-if v1.0.5 | MIT OR Apache-2.0 |
| cfg_aliases v0.2.2 | MIT |
| cgl v0.3.2 | MIT / Apache-2.0 |
| clipboard-win v5.5.0 | BSL-1.0 |
| codespan-reporting v0.13.1 | Apache-2.0 |
| color v0.3.3 | Apache-2.0 OR MIT |
| color_quant v1.1.0 | MIT |
| combine v4.6.10 | MIT |
| concurrent-queue v2.5.0 | Apache-2.0 OR MIT |
| core-foundation v0.9.4 | MIT OR Apache-2.0 |
| core-foundation-sys v0.8.7 | MIT OR Apache-2.0 |
| core-graphics v0.23.2 | MIT OR Apache-2.0 |
| core-graphics-types v0.1.3 | MIT OR Apache-2.0 |
| crc32fast v1.5.6 | MIT OR Apache-2.0 |
| crossbeam-deque v0.8.8 | MIT OR Apache-2.0 |
| crossbeam-epoch v0.9.21 | MIT OR Apache-2.0 |
| crossbeam-utils v0.8.23 | MIT OR Apache-2.0 |
| crunchy v0.2.4 | MIT |
| cursor-icon v1.2.0 | MIT OR Apache-2.0 OR Zlib |
| dispatch v0.2.0 | MIT |
| dispatch2 v0.3.1 | Zlib OR Apache-2.0 OR MIT |
| dlib v0.5.3 | MIT |
| document-features v0.2.12 | MIT OR Apache-2.0 |
| downcast-rs v1.2.1 | MIT/Apache-2.0 |
| dpi v0.1.2 | Apache-2.0 AND MIT |
| ecolor v0.38.0 | MIT OR Apache-2.0 |
| eframe v0.38.0 | MIT OR Apache-2.0 |
| egui v0.38.0 | MIT OR Apache-2.0 |
| egui-wgpu v0.38.0 | MIT OR Apache-2.0 |
| egui-winit v0.38.0 | MIT OR Apache-2.0 |
| egui_glow v0.38.0 | MIT OR Apache-2.0 |
| either v1.19.0 | MIT OR Apache-2.0 |
| emath v0.38.0 | MIT OR Apache-2.0 |
| embed-resource v3.0.12 | MIT |
| endi v1.1.1 | MIT |
| enumflags2 v0.7.12 | MIT OR Apache-2.0 |
| enumflags2_derive v0.7.12 | MIT OR Apache-2.0 |
| epaint v0.38.0 | MIT OR Apache-2.0 |
| epaint_default_fonts v0.38.0 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 |
| equivalent v1.0.3 | Apache-2.0 OR MIT |
| errno v0.3.15 | MIT OR Apache-2.0 |
| error-code v3.4.0 | BSL-1.0 |
| euclid v0.22.14 | MIT OR Apache-2.0 |
| event-listener v5.4.2 | Apache-2.0 OR MIT |
| event-listener-strategy v0.5.4 | Apache-2.0 OR MIT |
| fastrand v2.5.0 | Apache-2.0 OR MIT |
| fax v0.2.7 | MIT |
| fdeflate v0.3.7 | MIT OR Apache-2.0 |
| fearless_simd v1.3.0 | Apache-2.0 OR MIT |
| fearless_simd_macros v0.1.0 | Apache-2.0 OR MIT |
| find-msvc-tools v0.1.18 | MIT OR Apache-2.0 |
| fixedbitset v0.5.9 | MIT OR Apache-2.0 |
| flate2 v1.1.11 | MIT OR Apache-2.0 |
| foldhash v0.1.5 | Zlib |
| foldhash v0.2.0 | Zlib |
| font-types v0.12.7 | MIT OR Apache-2.0 |
| foreign-types v0.5.0 | MIT/Apache-2.0 |
| foreign-types-macros v0.2.4 | MIT/Apache-2.0 |
| foreign-types-shared v0.3.1 | MIT/Apache-2.0 |
| futures-core v0.3.34 | MIT OR Apache-2.0 |
| futures-io v0.3.34 | MIT OR Apache-2.0 |
| futures-lite v2.7.0 | Apache-2.0 OR MIT |
| futures-macro v0.3.34 | MIT OR Apache-2.0 |
| futures-task v0.3.34 | MIT OR Apache-2.0 |
| futures-util v0.3.34 | MIT OR Apache-2.0 |
| gethostname v1.1.0 | Apache-2.0 |
| getrandom v0.4.4 | MIT OR Apache-2.0 |
| gif v0.14.2 | MIT OR Apache-2.0 |
| gl_generator v0.14.0 | Apache-2.0 |
| glifo v0.5.0 | Apache-2.0 OR MIT |
| glow v0.17.0 | MIT OR Apache-2.0 OR Zlib |
| glutin v0.32.3 | Apache-2.0 |
| glutin-winit v0.5.0 | MIT |
| glutin_egl_sys v0.7.1 | Apache-2.0 |
| glutin_glx_sys v0.6.1 | Apache-2.0 |
| glutin_wgl_sys v0.6.1 | Apache-2.0 |
| guillotiere v0.7.0 | MIT/Apache-2.0 |
| half v2.7.1 | MIT OR Apache-2.0 |
| harfrust v0.15.0 | MIT |
| hashbrown v0.15.5 | MIT OR Apache-2.0 |
| hashbrown v0.17.2 | MIT OR Apache-2.0 |
| hermit-abi v0.5.3 | MIT OR Apache-2.0 |
| hex v0.4.3 | MIT OR Apache-2.0 |
| image v0.25.10 | MIT OR Apache-2.0 |
| image-webp v0.2.5 | MIT OR Apache-2.0 |
| indexmap v2.15.0 | Apache-2.0 OR MIT |
| itertools v0.15.0 | MIT OR Apache-2.0 |
| itoa v1.0.19 | MIT OR Apache-2.0 |
| jni v0.22.4 | MIT OR Apache-2.0 |
| jni-macros v0.22.4 | MIT OR Apache-2.0 |
| jni-sys v0.3.1 | MIT OR Apache-2.0 |
| jni-sys v0.4.1 | MIT OR Apache-2.0 |
| jni-sys-macros v0.4.1 | MIT OR Apache-2.0 |
| jobserver v0.1.35 | MIT OR Apache-2.0 |
| js-sys v0.3.107 | MIT OR Apache-2.0 |
| kamadak-exif v0.6.2 | BSD-2-Clause |
| khronos_api v3.1.0 | Apache-2.0 |
| kurbo v0.13.1 | Apache-2.0 OR MIT |
| libc v0.2.191 | MIT OR Apache-2.0 |
| libloading v0.8.9 | ISC |
| libm v0.2.16 | MIT |
| libredox v0.1.25 | MIT |
| linebender_resource_handle v0.1.1 | Apache-2.0 OR MIT |
| linux-raw-sys v0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| linux-raw-sys v0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| litrs v1.1.0 | MIT OR Apache-2.0 |
| lock_api v0.4.14 | MIT OR Apache-2.0 |
| log v0.4.35 | MIT OR Apache-2.0 |
| memchr v2.8.4 | Unlicense OR MIT |
| memmap2 v0.9.12 | MIT OR Apache-2.0 |
| memoffset v0.9.1 | MIT |
| miniz_oxide v0.8.9 | MIT OR Zlib OR Apache-2.0 |
| miniz_oxide v0.9.1 | MIT OR Zlib OR Apache-2.0 |
| moxcms v0.8.2 | BSD-3-Clause OR Apache-2.0 |
| mutate_once v0.1.2 | BSD-2-Clause |
| naga v30.0.2 | MIT OR Apache-2.0 |
| naga-types v30.0.2 | MIT OR Apache-2.0 |
| ndk v0.9.0 | MIT OR Apache-2.0 |
| ndk-context v0.1.1 | MIT OR Apache-2.0 |
| ndk-sys v0.6.0+11769913 | MIT OR Apache-2.0 |
| nohash-hasher v0.2.0 | Apache-2.0 OR MIT |
| nom v8.0.0 | MIT |
| num v0.3.1 | MIT OR Apache-2.0 |
| num-bigint v0.3.3 | MIT OR Apache-2.0 |
| num-complex v0.3.1 | MIT OR Apache-2.0 |
| num-integer v0.1.47 | MIT OR Apache-2.0 |
| num-iter v0.1.46 | MIT OR Apache-2.0 |
| num-rational v0.3.2 | MIT OR Apache-2.0 |
| num-traits v0.2.19 | MIT OR Apache-2.0 |
| num_enum v0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| num_enum_derive v0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| objc-sys v0.3.5 | MIT |
| objc2 v0.5.3 | MIT |
| objc2 v0.6.5 | MIT |
| objc2-app-kit v0.2.2 | MIT |
| objc2-app-kit v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-cloud-kit v0.2.2 | MIT |
| objc2-contacts v0.2.2 | MIT |
| objc2-core-data v0.2.2 | MIT |
| objc2-core-foundation v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-core-graphics v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-core-image v0.2.2 | MIT |
| objc2-core-location v0.2.2 | MIT |
| objc2-encode v4.1.0 | MIT |
| objc2-foundation v0.2.2 | MIT |
| objc2-foundation v0.3.2 | MIT |
| objc2-io-surface v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-link-presentation v0.2.2 | MIT |
| objc2-metal v0.2.2 | MIT |
| objc2-quartz-core v0.2.2 | MIT |
| objc2-symbols v0.2.2 | MIT |
| objc2-ui-kit v0.2.2 | MIT |
| objc2-ui-kit v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-uniform-type-identifiers v0.2.2 | MIT |
| objc2-uniform-type-identifiers v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-user-notifications v0.2.2 | MIT |
| once_cell v1.21.4 | MIT OR Apache-2.0 |
| orbclient v0.3.55 | MIT |
| ordered-stream v0.2.0 | MIT OR Apache-2.0 |
| os_pipe v1.2.4 | MIT |
| owned_ttf_parser v0.25.3 | Apache-2.0 |
| parking v2.2.1 | Apache-2.0 OR MIT |
| parking_lot v0.12.5 | MIT OR Apache-2.0 |
| parking_lot_core v0.9.12 | MIT OR Apache-2.0 |
| peniko v0.6.1 | Apache-2.0 OR MIT |
| percent-encoding v2.3.2 | MIT OR Apache-2.0 |
| petgraph v0.8.3 | MIT OR Apache-2.0 |
| phf v0.14.0 | MIT |
| phf_generator v0.14.0 | MIT |
| phf_macros v0.14.0 | MIT |
| phf_shared v0.14.0 | MIT |
| pin-project v1.2.0 | Apache-2.0 OR MIT |
| pin-project-internal v1.2.0 | Apache-2.0 OR MIT |
| pin-project-lite v0.2.19 | Apache-2.0 OR MIT |
| piper v0.2.5 | MIT OR Apache-2.0 |
| pkg-config v0.3.34 | MIT OR Apache-2.0 |
| plain v0.2.3 | MIT/Apache-2.0 |
| png v0.18.1 | MIT OR Apache-2.0 |
| polling v3.12.0 | Apache-2.0 OR MIT |
| pollster v1.0.3 | MIT OR Apache-2.0 |
| polycool v0.4.0 | MIT OR Apache-2.0 |
| portable-atomic v1.15.0 | Apache-2.0 OR MIT |
| portable-atomic-util v0.2.8 | Apache-2.0 OR MIT |
| proc-macro-crate v3.5.0 | MIT OR Apache-2.0 |
| proc-macro2 v1.0.107 | MIT OR Apache-2.0 |
| profiling v1.0.18 | MIT OR Apache-2.0 |
| pxfm v0.2.2 | BSD-3-Clause OR Apache-2.0 |
| quick-error v2.0.1 | MIT/Apache-2.0 |
| quick-xml v0.41.0 | MIT |
| quote v1.0.47 | MIT OR Apache-2.0 |
| r-efi v7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| raw-window-handle v0.6.2 | MIT OR Apache-2.0 OR Zlib |
| rayon v1.12.0 | MIT OR Apache-2.0 |
| rayon-core v1.13.0 | MIT OR Apache-2.0 |
| read-fonts v0.46.0 | MIT OR Apache-2.0 |
| redox_syscall v0.4.1 | MIT |
| redox_syscall v0.5.18 | MIT |
| redox_syscall v0.9.5 | MIT |
| renderdoc-sys v1.1.0 | MIT OR Apache-2.0 |
| rfd v0.18.0 | MIT |
| rustc-hash v1.1.0 | Apache-2.0/MIT |
| rustc-hash v2.1.4 | Apache-2.0 OR MIT |
| rustc_version v0.4.1 | MIT OR Apache-2.0 |
| rustface v0.1.7 | BSD-2-Clause |
| rustix v0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| rustix v1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| rustversion v1.0.23 | MIT OR Apache-2.0 |
| same-file v1.0.6 | Unlicense/MIT |
| scoped-tls v1.0.1 | MIT/Apache-2.0 |
| scopeguard v1.2.0 | MIT OR Apache-2.0 |
| self_cell v1.3.0 | Apache-2.0 OR GPL-2.0-only |
| semver v1.0.28 | MIT OR Apache-2.0 |
| send_wrapper v0.6.0 | MIT/Apache-2.0 |
| serde v1.0.230 | MIT OR Apache-2.0 |
| serde_core v1.0.230 | MIT OR Apache-2.0 |
| serde_derive v1.0.230 | MIT OR Apache-2.0 |
| serde_json v1.0.157 | MIT OR Apache-2.0 |
| serde_repr v0.1.21 | MIT OR Apache-2.0 |
| serde_spanned v1.1.3 | MIT OR Apache-2.0 |
| shlex v2.0.1 | MIT OR Apache-2.0 |
| signal-hook-registry v1.4.9 | MIT OR Apache-2.0 |
| simd-adler32 v0.3.10 | MIT |
| simd_cesu8 v1.2.1 | Apache-2.0 OR MIT |
| simdutf8 v0.1.5 | MIT OR Apache-2.0 |
| siphasher v1.0.5 | MIT OR Apache-2.0 |
| skrifa v0.49.0 | MIT OR Apache-2.0 |
| slab v0.4.12 | MIT |
| slotmap v1.1.1 | Zlib |
| smallvec v1.16.6 | MIT OR Apache-2.0 |
| smithay-client-toolkit v0.19.2 | MIT |
| smol_str v0.2.2 | MIT OR Apache-2.0 |
| stable_deref_trait v1.2.1 | MIT OR Apache-2.0 |
| static_assertions v1.1.0 | MIT OR Apache-2.0 |
| syn v2.0.119 | MIT OR Apache-2.0 |
| syn v3.0.10 | MIT OR Apache-2.0 |
| synstructure v0.14.0 | MIT |
| tempfile v3.27.0 | MIT OR Apache-2.0 |
| thiserror v1.0.69 | MIT OR Apache-2.0 |
| thiserror v2.0.21 | MIT OR Apache-2.0 |
| thiserror-impl v1.0.69 | MIT OR Apache-2.0 |
| thiserror-impl v2.0.21 | MIT OR Apache-2.0 |
| tiff v0.11.3 | MIT |
| tokio v1.54.2 | MIT |
| toml v1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_datetime v1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_edit v0.25.21+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_parser v1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_writer v1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| tracing v0.1.44 | MIT |
| tracing-attributes v0.1.32 | MIT |
| tracing-core v0.1.37 | MIT |
| tree_magic_mini v3.2.2 | MIT |
| ttf-parser v0.25.1 | MIT OR Apache-2.0 |
| type-map v0.5.1 | MIT/Apache-2.0 |
| uds_windows v1.2.1 | MIT |
| unicode-general-category v1.1.0 | Apache-2.0 |
| unicode-ident v1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-properties v0.1.5 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-segmentation v1.14.0 | MIT OR Apache-2.0 |
| unicode-width v0.2.3 | MIT OR Apache-2.0 |
| uuid v1.29.3 | Apache-2.0 OR MIT |
| vello_common v0.4.0 | Apache-2.0 OR MIT |
| vello_cpu v0.4.0 | Apache-2.0 OR MIT |
| version_check v0.9.5 | MIT/Apache-2.0 |
| vswhom v0.1.0 | MIT |
| vswhom-sys v0.1.3 | MIT |
| walkdir v2.5.1 | Unlicense/MIT |
| wasm-bindgen v0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-futures v0.4.80 | MIT OR Apache-2.0 |
| wasm-bindgen-macro v0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-macro-support v0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-shared v0.2.130 | MIT OR Apache-2.0 |
| wayland-backend v0.3.17 | MIT |
| wayland-client v0.31.15 | MIT |
| wayland-csd-frame v0.3.0 | MIT |
| wayland-cursor v0.31.14 | MIT |
| wayland-protocols v0.32.13 | MIT |
| wayland-protocols-plasma v0.3.12 | MIT |
| wayland-protocols-wlr v0.3.12 | MIT |
| wayland-scanner v0.31.11 | MIT |
| wayland-sys v0.31.11 | MIT |
| web-sys v0.3.107 | MIT OR Apache-2.0 |
| web-time v1.1.0 | MIT OR Apache-2.0 |
| weezl v0.1.12 | MIT OR Apache-2.0 |
| wgpu v30.0.2 | MIT OR Apache-2.0 |
| wgpu-core v30.0.2 | MIT OR Apache-2.0 |
| wgpu-core-deps-windows-linux-android v30.0.2 | MIT OR Apache-2.0 |
| wgpu-hal v30.0.2 | MIT OR Apache-2.0 |
| wgpu-naga-bridge v30.0.2 | MIT OR Apache-2.0 |
| wgpu-types v30.0.2 | MIT OR Apache-2.0 |
| winapi-util v0.1.11 | Unlicense OR MIT |
| windows v0.62.2 | MIT OR Apache-2.0 |
| windows-collections v0.3.2 | MIT OR Apache-2.0 |
| windows-core v0.62.2 | MIT OR Apache-2.0 |
| windows-future v0.3.2 | MIT OR Apache-2.0 |
| windows-implement v0.60.2 | MIT OR Apache-2.0 |
| windows-interface v0.59.3 | MIT OR Apache-2.0 |
| windows-link v0.101.0 | MIT OR Apache-2.0 |
| windows-link v0.2.1 | MIT OR Apache-2.0 |
| windows-numerics v0.3.1 | MIT OR Apache-2.0 |
| windows-result v0.4.1 | MIT OR Apache-2.0 |
| windows-strings v0.5.1 | MIT OR Apache-2.0 |
| windows-sys v0.101.0 | MIT OR Apache-2.0 |
| windows-sys v0.52.0 | MIT OR Apache-2.0 |
| windows-sys v0.59.0 | MIT OR Apache-2.0 |
| windows-sys v0.61.2 | MIT OR Apache-2.0 |
| windows-targets v0.52.6 | MIT OR Apache-2.0 |
| windows-threading v0.2.1 | MIT OR Apache-2.0 |
| windows_aarch64_gnullvm v0.52.6 | MIT OR Apache-2.0 |
| windows_aarch64_msvc v0.52.6 | MIT OR Apache-2.0 |
| windows_i686_gnu v0.52.6 | MIT OR Apache-2.0 |
| windows_i686_gnullvm v0.52.6 | MIT OR Apache-2.0 |
| windows_i686_msvc v0.52.6 | MIT OR Apache-2.0 |
| windows_x86_64_gnu v0.52.6 | MIT OR Apache-2.0 |
| windows_x86_64_gnullvm v0.52.6 | MIT OR Apache-2.0 |
| windows_x86_64_msvc v0.52.6 | MIT OR Apache-2.0 |
| winit v0.30.13 | Apache-2.0 |
| winnow v1.0.5 | MIT |
| winreg v0.56.0 | MIT |
| wl-clipboard-rs v0.9.5 | MIT OR Apache-2.0 |
| x11-dl v2.21.0 | MIT |
| x11rb v0.13.2 | MIT OR Apache-2.0 |
| x11rb-protocol v0.13.2 | MIT OR Apache-2.0 |
| xcursor v0.3.12 | MIT |
| xkbcommon-dl v0.4.2 | MIT |
| xkeysym v0.2.1 | MIT OR Apache-2.0 OR Zlib |
| xml-rs v0.8.29 | MIT |
| yoke v0.8.4 | Unicode-3.0 |
| yoke-derive v0.8.4 | Unicode-3.0 |
| zbus v5.19.0 | MIT |
| zbus-lockstep v0.5.2 | MIT |
| zbus-lockstep-macros v0.5.2 | MIT |
| zbus_macros v5.19.0 | MIT |
| zbus_names v4.3.5 | MIT |
| zbus_xml v5.2.1 | MIT |
| zcheapstr v1.4.0 | MIT |
| zerocopy v0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| zerocopy-derive v0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| zerofrom v0.1.8 | Unicode-3.0 |
| zerofrom-derive v0.1.8 | Unicode-3.0 |
| zlib-rs v0.6.9 | Zlib |
| zmij v1.0.23 | MIT |
| zune-core v0.5.4 | MIT OR Apache-2.0 OR Zlib |
| zune-jpeg v0.5.15 | MIT OR Apache-2.0 OR Zlib |
| zvariant v5.15.1 | MIT |
| zvariant_derive v5.15.1 | MIT |
| zvariant_utils v4.2.0 | MIT |

## SIL Open Font License 1.1 (egui fonts)

```
This Font Software is licensed under the SIL Open Font License,
Version 1.1.

This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL

-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font
creation efforts of academic and linguistic communities, and to
provide a free and open framework in which fonts may be shared and
improved in partnership with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply to
any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software
components as distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to,
deleting, or substituting -- in part or in whole -- any of the
components of the Original Version, by changing formats or by porting
the Font Software to a new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed,
modify, redistribute, and sell modified and unmodified copies of the
Font Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components, in
Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the
corresponding Copyright Holder. This restriction only applies to the
primary font name as presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created using
the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```

## Ubuntu Font Licence 1.0

```
-------------------------------
UBUNTU FONT LICENCE Version 1.0
-------------------------------

PREAMBLE
This licence allows the licensed fonts to be used, studied, modified and
redistributed freely. The fonts, including any derivative works, can be
bundled, embedded, and redistributed provided the terms of this licence
are met. The fonts and derivatives, however, cannot be released under
any other licence. The requirement for fonts to remain under this
licence does not require any document created using the fonts or their
derivatives to be published under this licence, as long as the primary
purpose of the document is not to be a vehicle for the distribution of
the fonts.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this licence and clearly marked as such. This may
include source files, build scripts and documentation.

"Original Version" refers to the collection of Font Software components
as received under this licence.

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to
a new environment.

"Copyright Holder(s)" refers to all individuals and companies who have a
copyright ownership of the Font Software.

"Substantially Changed" refers to Modified Versions which can be easily
identified as dissimilar to the Font Software by users of the Font
Software comparing the Original Version with the Modified Version.

To "Propagate" a work means to do anything with it that, without
permission, would make you directly or secondarily liable for
infringement under applicable copyright law, except executing it on a
computer or modifying a private copy. Propagation includes copying,
distribution (with or without modification and with or without charging
a redistribution fee), making available to the public, and in some
countries other activities as well.

PERMISSION & CONDITIONS
This licence does not grant any rights under trademark law and all such
rights are reserved.

Permission is hereby granted, free of charge, to any person obtaining a
copy of the Font Software, to propagate the Font Software, subject to
the below conditions:

1) Each copy of the Font Software must contain the above copyright
notice and this licence. These can be included either as stand-alone
text files, human-readable headers or in the appropriate machine-
readable metadata fields within text or binary files as long as those
fields can be easily viewed by the user.

2) The font name complies with the following:
(a) The Original Version must retain its name, unmodified.
(b) Modified Versions which are Substantially Changed must be renamed to
avoid use of the name of the Original Version or similar names entirely.
(c) Modified Versions which are not Substantially Changed must be
renamed to both (i) retain the name of the Original Version and (ii) add
additional naming elements to distinguish the Modified Version from the
Original Version. The name of such Modified Versions must be the name of
the Original Version, with "derivative X" where X represents the name of
the new work, appended to that name.

3) The name(s) of the Copyright Holder(s) and any contributor to the
Font Software shall not be used to promote, endorse or advertise any
Modified Version, except (i) as required by this licence, (ii) to
acknowledge the contribution(s) of the Copyright Holder(s) or (iii) with
their explicit written permission.

4) The Font Software, modified or unmodified, in part or in whole, must
be distributed entirely under this licence, and must not be distributed
under any other licence. The requirement for fonts to remain under this
licence does not affect any document created using the Font Software,
except any version of the Font Software extracted from a document
created using the Font Software may only be distributed under this
licence.

TERMINATION
This licence becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER
DEALINGS IN THE FONT SOFTWARE.
```

## Hack font

```
The work in the Hack project is Copyright 2018 Source Foundry Authors and licensed under the MIT License

The work in the DejaVu project was committed to the public domain.

Bitstream Vera Sans Mono Copyright 2003 Bitstream Inc. and licensed under the Bitstream Vera License with Reserved Font Names "Bitstream" and "Vera"
MIT License

Copyright (c) 2018 Source Foundry Authors

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
BITSTREAM VERA LICENSE

Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved. Bitstream Vera is a trademark of Bitstream, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy of the fonts accompanying this license ("Fonts") and associated documentation files (the "Font Software"), to reproduce and distribute the Font Software, including without limitation the rights to use, copy, merge, publish, distribute, and/or sell copies of the Font Software, and to permit persons to whom the Font Software is furnished to do so, subject to the following conditions:

The above copyright and trademark notices and this permission notice shall be included in all copies of one or more of the Font Software typefaces.

The Font Software may be modified, altered, or added to, and in particular the designs of glyphs or characters in the Fonts may be modified and additional glyphs or characters may be added to the Fonts, only if the fonts are renamed to names not containing either the words "Bitstream" or the word "Vera".

This License becomes null and void to the extent applicable to Fonts or Font Software that has been modified and is distributed under the "Bitstream Vera" names.

The Font Software may be sold as part of a larger software package but no copy of one or more of the Font Software typefaces may be sold by itself.

THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL BITSTREAM OR THE GNOME FOUNDATION BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER DEALINGS IN THE FONT SOFTWARE.

Except as contained in this notice, the names of Gnome, the Gnome Foundation, and Bitstream Inc., shall not be used in advertising or otherwise to promote the sale, use or other dealings in this Font Software without prior written authorization from the Gnome Foundation or Bitstream Inc., respectively. For further information, contact: fonts at gnome dot org.
```

## emoji-icon-font (MIT)

```
MIT License

Copyright (c) 2014 John Slegers

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```
