//! Beta 18: the vector landscapes and the illustrated lesson map (drawn by scene.js, coloured by CSS tokens).
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/scene.js")]
extern "C" {
    /// The Tokyo ("ja") or Seoul ("ko") landscape as one <svg>, with ids of its own.
    pub fn landscape(city: &str) -> String;
    pub fn set_art(json: &str);
    /// The map of one unit, `w` wide, with `n` stops (the last is the unit test when `test`), lit up to `done`.
    pub fn map_svg(lang: &str, w: f64, n: u32, test: bool, done: i32, seed: u32) -> String;
    pub fn node_x(i: u32, n: u32, test: bool, w: f64) -> f64;
    pub fn node_y(i: u32, n: u32, test: bool) -> f64;
    pub fn map_height(n: u32, test: bool) -> f64;
}

/// The map pieces (torii, cafés, hanok...) are handed to scene.js once.
pub fn start() {
    set_art(include_str!("../assets/map-art.json"));
}
