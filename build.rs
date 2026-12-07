fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/yviewer.ico")
            .set("ProductName", "yViewer")
            .set("FileDescription", "Private remote desktop for Windows")
            .compile().expect("compile Windows icon");
    }
}
