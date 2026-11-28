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
    locale();
}

fn locale() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("locale");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("locale");
    std::fs::create_dir_all(&out).expect("locale output");
    println!("cargo:rerun-if-changed=locale");
    for language in ["en", "fr"] {
        let dir = root.join(language);
        println!("cargo:rerun-if-changed={}", dir.display());
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir).map(|entries| entries.flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|ext| ext == "ftl")).collect()).unwrap_or_default();
        files.sort();
        let mut text = String::new();
        for file in files {
            println!("cargo:rerun-if-changed={}", file.display());
            text.push_str(&std::fs::read_to_string(&file).expect("locale file"));
            text.push('\n');
        }
        std::fs::write(out.join(format!("{language}.ftl")), text).expect("locale output");
    }
}
