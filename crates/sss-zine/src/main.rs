use freya::prelude::*;

fn main() {
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(app)
                .with_title("sss-zine")
                .with_size(1024., 768.),
        ),
    )
}

fn app() -> impl IntoElement {
    rect().expanded().center().child("sss-zine")
}
