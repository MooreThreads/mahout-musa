use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(qdp_no_cuda)");

    println!("cargo:rerun-if-changed=src/amplitude.cu");
    println!("cargo:rerun-if-changed=src/basis.cu");
    println!("cargo:rerun-if-changed=src/angle.cu");
    println!("cargo:rerun-if-changed=src/validation.cu");
    println!("cargo:rerun-if-changed=src/iqp.cu");
    println!("cargo:rerun-if-changed=src/phase.cu");
    println!("cargo:rerun-if-env-changed=QDP_NO_CUDA");
    println!("cargo:rerun-if-changed=src/kernel_config.h");

    let force_no_cuda = env::var("QDP_NO_CUDA")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("yes"))
        .unwrap_or(false);

    let has_mcc = !force_no_cuda && Command::new("mcc").arg("--version").output().is_ok();

    if !has_mcc {
        println!("cargo:rustc-cfg=qdp_no_cuda");
        println!("cargo:warning=MUSA compiler (mcc) not found. Skipping kernel compilation.");
        println!("cargo:warning=The project will build, but GPU functionality will not be available.");
        return;
    }

    let musa_path = env::var("MUSA_PATH").unwrap_or_else(|_| "/usr/local/musa".to_string());
    let out_dir = env::var("OUT_DIR").unwrap();

    println!("cargo:rustc-link-search=native={}/lib", musa_path);
    println!("cargo:rustc-link-lib=musart");

    let cu_files = [
        "src/amplitude.cu",
        "src/basis.cu",
        "src/angle.cu",
        "src/validation.cu",
        "src/iqp.cu",
        "src/phase.cu",
    ];

    let mut obj_files = Vec::new();

    for cu_file in &cu_files {
        let stem = Path::new(cu_file).file_stem().unwrap().to_str().unwrap();
        let obj_file = format!("{}/{}.o", out_dir, stem);

        let status = Command::new("mcc")
            .args(&[
                "-c",
                "-x", "musa",
                "-std=c++17",
                "-fPIC",
                &format!("-I{}/include", musa_path),
                "-Isrc",
                "-o", &obj_file,
                cu_file,
            ])
            .status()
            .expect("Failed to execute mcc");

        if !status.success() {
            panic!("mcc compilation failed for {}", cu_file);
        }
        obj_files.push(obj_file);
    }

    let lib_file = format!("{}/libkernels.a", out_dir);
    let mut ar_cmd = Command::new("ar");
    ar_cmd.arg("rcs").arg(&lib_file);
    for obj in &obj_files {
        ar_cmd.arg(obj);
    }
    let status = ar_cmd.status().expect("Failed to execute ar");
    if !status.success() {
        panic!("ar failed to create static library");
    }

    println!("cargo:rustc-link-search=native={}", out_dir);
    println!("cargo:rustc-link-lib=static=kernels");
}
