# Yoga, as rive_common 0.4.15 builds it

The layout engine the Rive runtime of the exported app (rive 0.13.20, through rive_common 0.4.15) lays out its
`LayoutComponent`s with: Yoga's sources and the C bindings rive_common's Dart code calls
(`layout_engine_ffi_bindings.cpp`), copied unchanged from `rive_common-0.4.15/macos/yoga/yoga/` and
`rive_common-0.4.15/common_source/`. `build.rs` compiles them with the flags of rive_common's CMakeLists
(`-DYOGA_EXPORT=`, C++11); `src/rive_paint/layout.rs` calls the bindings as `layout_engine_ffi.dart` does.

Licences: Yoga, MIT (Facebook, `LICENSE-yoga`); the bindings, MIT (Rive, `LICENSE-rive_common`).
