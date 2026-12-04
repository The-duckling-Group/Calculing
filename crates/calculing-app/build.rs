fn main() {
    println!("cargo:rerun-if-changed=../../assets/duckling-calc.ico");
    println!("cargo:rerun-if-changed=../../assets/windows/duckling-calc.manifest");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
            res.set_toolkit_path("/usr/bin");
            res.set_windres_path("x86_64-w64-mingw32-windres");
        }
        res.set_icon("../../assets/duckling-calc.ico");
        res.set_manifest_file("../../assets/windows/duckling-calc.manifest");
        res.set("ProductName", "Duckling Calc");
        res.set(
            "FileDescription",
            "Duckling Calc — Rechner-Suite (2D/3D, Tabellen, Koordinaten, CAS)",
        );
        res.set("CompanyName", "The Duckling Group");
        res.set("LegalCopyright", "Copyright (C) 2026 The Duckling Group");
        res.set("OriginalFilename", "DucklingCalc.exe");
        res.set("InternalName", "duckling-calc");
        let ver = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "2.0.2".into());
        let ver4 = format!("{}.0", ver);
        res.set("FileVersion", &ver4);
        res.set("ProductVersion", &ver4);
        if let Err(e) = res.compile() {
            println!("cargo:warning=Windows resource embedding skipped: {}", e);
        }
    }
}
