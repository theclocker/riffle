//! Embeds the app icon on Windows, where gpui reads icon resource 1 for its
//! windows and Explorer shows it for the executable. A no-op elsewhere.

fn main() {
    println!("cargo:rerun-if-changed=riffle.rc");
    println!("cargo:rerun-if-changed=assets/icons/riffle.ico");
    // The icon is cosmetic: a missing resource compiler must not fail the build.
    if let Err(error) =
        embed_resource::compile("riffle.rc", embed_resource::NONE).manifest_optional()
    {
        println!("cargo:warning=app icon not embedded: {error}");
    }
}
