use std::{
    os::unix::process::CommandExt,
    process::{Command, Stdio},
};

fn main() -> std::io::Result<()> {
    // Open the file picker
    let Some(wallpaper) = rfd::FileDialog::new()
        .set_title("Pick a wallpaper")
        .add_filter("Images", &["png", "jpg", "jpeg"])
        .pick_file()
    else {
        return Ok(()); // You cancelled, so leave everything alone
    };

    // Kill the old swaybg
    Command::new("pkill").args(["-x", "swaybg"]).status()?;

    // Start a new one with your chosen file
    Command::new("swaybg")
        .arg("-i")
        .arg(&wallpaper)
        .args(["-m", "fill"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()?;

    Ok(())
}
