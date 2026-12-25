fn main() {
    println!("cargo:rerun-if-changed=assets/rustube-music.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/rustube-music.ico")
        .set_manifest_file("assets/app.manifest")
        .set("ProductName", "Rustube Music")
        .set("FileDescription", "Rustube Music")
        .set("LegalCopyright", "MIT License");
    res.compile()
        .expect("could not embed the icon and manifest");
}
