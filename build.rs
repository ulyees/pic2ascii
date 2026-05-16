#[cfg(windows)]
fn main() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set("ProductName", "Pic2Ascii");
    res.set("FileDescription", "Lightweight image to ASCII art converter");
    res.set("OriginalFilename", "pic2ascii.exe");

    if let Err(err) = res.compile() {
        panic!("failed to embed Windows resources: {err}");
    }
}

#[cfg(not(windows))]
fn main() {}
