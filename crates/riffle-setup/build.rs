//! Packs the app into the installer and gives the installer Riffle's icon.
//!
//! `RIFFLE_SETUP_PAYLOAD` names a built `riffle.exe`; it is deflate-compressed
//! into `OUT_DIR/payload.deflate`, which `main.rs` embeds. Without it (an
//! ordinary `cargo build`), the payload is empty and the installer says so
//! instead of installing.

use std::error::Error;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-env-changed=RIFFLE_SETUP_PAYLOAD");
    println!("cargo:rerun-if-changed=setup.rc");
    println!("cargo:rerun-if-changed=../riffle-app/assets/icons/riffle.ico");
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?);
    let payload = match std::env::var_os("RIFFLE_SETUP_PAYLOAD") {
        Some(path) => {
            let path = PathBuf::from(path);
            println!("cargo:rerun-if-changed={}", path.display());
            let app = std::fs::read(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            miniz_oxide::deflate::compress_to_vec(&app, 8)
        }
        None => Vec::new(),
    };
    std::fs::write(out_dir.join("payload.deflate"), payload)?;

    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        embed_resource::compile("setup.rc", embed_resource::NONE)
            .manifest_optional()
            .map_err(|error| format!("cannot embed the installer icon: {error}"))?;
    }
    Ok(())
}
