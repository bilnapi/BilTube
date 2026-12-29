fn main() {
    println!("cargo:rerun-if-env-changed=BTUBE_LICENSE_URL");
    println!("cargo:rerun-if-env-changed=BTUBE_LEASE_PUBLIC_KEY");
    println!("cargo:rerun-if-env-changed=BILTUBE_LICENSE_URL");
    println!("cargo:rerun-if-env-changed=BILTUBE_LEASE_PUBLIC_KEY");
    #[cfg(not(windows))]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/btube.rc");
        println!("cargo:rerun-if-changed=assets/btube.ico");
        println!("cargo:rerun-if-changed=assets/accent");
        let dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let target = std::env::var("TARGET").unwrap();
        if target.ends_with("-gnu") {
            let obj = dir.join("btube-resource.o");
            let status = std::process::Command::new("x86_64-w64-mingw32-windres")
                .current_dir("assets").arg("-i").arg("btube.rc")
                .arg("-o").arg(&obj).arg("-O").arg("coff").status().expect("windres must be installed");
            assert!(status.success(), "Windows application icon compilation failed");
            println!("cargo:rustc-link-arg-bin=btube={}", obj.display());
            return;
        }
        let res = dir.join("btube.res");
        let status = std::process::Command::new("llvm-rc")
            .current_dir("assets")
            .arg("/fo").arg(&res).arg("btube.rc").status().expect("llvm-rc must be installed");
        assert!(status.success(), "Windows application icon compilation failed");
        println!("cargo:rustc-link-arg-bin=btube={}", res.display());
    }
    // application icon (resource id 1 is what the window and taskbar use)
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/btube.rc");
        println!("cargo:rerun-if-changed=assets/btube.ico");
        println!("cargo:rerun-if-changed=assets/accent");
        let _ = embed_resource::compile("assets/btube.rc", embed_resource::NONE);
    }
}
