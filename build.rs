use std::env;
use std::path::{Path, PathBuf};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("numstore");
    let header = root.join("include/numstore.h");

    assert!(
        root.join("CMakeLists.txt").exists(),
        "numstore/ is empty. Run: git submodule update --init --recursive"
    );

    // NUMSTORE_LIB_DIR points at a libnumstore you built yourself. Without
    // it, build libnumstore from the submodule.
    println!("cargo:rerun-if-env-changed=NUMSTORE_LIB_DIR");
    let lib_dirs = match env::var("NUMSTORE_LIB_DIR") {
        Ok(dir) => vec![PathBuf::from(dir)],
        Err(_) => build_numstore(&root),
    };

    // Link with the numstore library
    for dir in &lib_dirs {
        println!("cargo:rustc-link-search=native={}", dir.display());
    }
    println!("cargo:rustc-link-lib=static=numstore");

    // libnumstore has C++ objects in it, so it needs the C++ runtime
    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") | Ok("ios") => println!("cargo:rustc-link-lib=dylib=c++"),
        Ok("windows") => {}
        _ => {
            println!("cargo:rustc-link-lib=dylib=stdc++");
            println!("cargo:rustc-link-lib=dylib=pthread");
            println!("cargo:rustc-link-lib=dylib=m");
        }
    }

    println!("cargo:rerun-if-changed={}", header.display());

    bindgen::Builder::default()
        .header(header.to_str().unwrap())
        .generate()
        .unwrap()
        .write_to_file(Path::new(&env::var("OUT_DIR").unwrap()).join("bindings.rs"))
        .unwrap();
}

/// Builds the libnumstore static library. Returns the directories it can be in.
fn build_numstore(root: &Path) -> Vec<PathBuf> {
    for path in ["CMakeLists.txt", "version.txt", "cmake", "include", "src"] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }

    let dst = cmake::Config::new(root)
        .define("BUILD_APPS", "OFF")
        .define("BUILD_SAMPLES", "OFF")
        .define("BUILD_JAVA_BINDINGS", "OFF")
        .define("BUILD_PYNUMSTORE_BINDINGS", "OFF")
        .build_target("numstore")
        .build();

    // numstore puts archives in <build>/lib. Multi-config generators (Visual
    // Studio) add a <config> directory under it.
    let lib = dst.join("build/lib");
    let mut dirs = vec![lib.clone()];
    for config in ["Debug", "Release", "RelWithDebInfo", "MinSizeRel"] {
        dirs.push(lib.join(config));
    }
    dirs
}
