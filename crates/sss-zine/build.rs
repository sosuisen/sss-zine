//! The build script of sss-zine. It puts the icon of the app into the exe file.

const ICON_FILE: &str = "../../images/icon.ico";

fn main() {
    println!("cargo:rerun-if-changed={ICON_FILE}");
    winresource::WindowsResource::new()
        .set_icon(ICON_FILE)
        .compile()
        .expect("the icon file is compiled into the exe file");
}
