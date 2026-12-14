//! The build script of sss-zine. On Windows, it puts the icon of the app into the exe file.

const ICON_FILE: &str = "../../images/icon.ico";

fn main() {
    println!("cargo:rerun-if-changed={ICON_FILE}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    winresource::WindowsResource::new()
        .set_icon(ICON_FILE)
        .compile()
        .expect("the icon file is compiled into the exe file");
}
