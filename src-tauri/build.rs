#![warn(clippy::unwrap_used, clippy::expect_used)]

fn main() -> std::io::Result<()> {
    // `generate_context!` krever at mappen finnes, også før frontenden er bygget.
    std::fs::create_dir_all("../ui/dist")?;
    tauri_build::build();
    Ok(())
}
