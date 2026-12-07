fn main() {
    slint_build::compile("ui/app.slint").expect("slint build failed");
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=ui/icon.ico");
    #[cfg(windows)]
    embed_resource::compile("app.rc", embed_resource::NONE)
        .manifest_optional()
        .expect("icon resource failed");
}
