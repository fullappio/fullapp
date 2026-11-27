//! Compiles Yoga as rive_common 0.4.15 does, for the layout of Rive files (third_party/rive_yoga/README.md).
fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../third_party/rive_yoga");
    let dir = dir.as_path();
    let mut build = cc::Build::new();
    build.cpp(true).std("c++11").include(dir).define("YOGA_EXPORT", Some("")).warnings(false).flag_if_supported("-w");
    for f in ["Utils.cpp", "YGConfig.cpp", "YGLayout.cpp", "YGEnums.cpp", "YGNodePrint.cpp", "YGNode.cpp", "YGValue.cpp", "YGStyle.cpp", "Yoga.cpp", "log.cpp", "event/event.cpp"] {
        build.file(dir.join("yoga").join(f));
    }
    build.file(dir.join("layout_engine_ffi_bindings.cpp"));
    build.compile("rive_yoga");
    println!("cargo:rerun-if-changed=../../third_party/rive_yoga");
    println!("cargo:rerun-if-changed=build.rs");
}
