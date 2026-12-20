fn main() {
    println!("cargo:rerun-if-changed=assets/eblanbrowser.ico");
    println!("cargo:rerun-if-changed=assets/eblanbrowser-icon.png");
    println!("cargo:rerun-if-changed=assets/companion-sprite.png");

    // Embed the .ico into the Windows executable. The regular PNG is also
    // loaded by winit at runtime for the window/taskbar icon.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resources = winres::WindowsResource::new();
        resources.set_icon("assets/eblanbrowser.ico");
        resources.set("FileDescription", "EblanBrowser");
        resources.set("ProductName", "EblanBrowser");
        resources.set("FileVersion", "0.5.1.0");
        resources.set("ProductVersion", "0.5.1.0");
        resources.compile().expect("Не удалось встроить иконку EblanBrowser.exe");
    }
}
