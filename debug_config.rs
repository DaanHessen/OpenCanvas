use opencanvas::config::Config;

fn main() {
    let config = Config::load().unwrap();
    println!("max_crop_percent: {}", config.selection.max_crop_percent);
}
