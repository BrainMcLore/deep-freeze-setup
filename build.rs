fn main() {
    winresource::WindowsResource::new()
        .set_icon("app.ico")
        .set("FileDescription", "Deep Freeze Setup")
        .compile()
        .unwrap();
}
