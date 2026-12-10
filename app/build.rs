fn main() {
    slint_build::compile("ui/app.slint").expect("slint build failed");
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=ui/icon.ico");
    #[cfg(windows)]
    embed_resource::compile(substituted_rc(), embed_resource::NONE)
        .manifest_optional()
        .expect("icon resource failed");
}

/// Fill __VERSION__/__QUAD__ in app.rc from CARGO_PKG_VERSION so a bump only
/// edits package.json + app/Cargo.toml.
/// shortcut: prerelease suffixes are cut to digits per component; revisit if
/// versions ever carry build metadata.
#[cfg(windows)]
fn substituted_rc() -> std::path::PathBuf {
    let version = env!("CARGO_PKG_VERSION");
    let num = |part: &str| -> u16 {
        part.chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or(0)
    };
    let mut parts: Vec<u16> = version.split('.').map(num).collect();
    parts.resize(4, 0);
    let quad = format!("{},{},{},{}", parts[0], parts[1], parts[2], parts[3]);
    let rc = std::fs::read_to_string("app.rc")
        .expect("read app.rc")
        .replace("__QUAD__", &quad)
        .replace("__VERSION__", version);
    let path = std::path::Path::new(&std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("app.rc");
    std::fs::write(&path, rc).expect("write substituted app.rc");
    path
}
