//! This is a program of me trying to make what my friend vibecode, more details in
//! [README](../../../README.md)  
//! (c) Presley Poon, 27 Dec 2026

use util::info;

use macroquad::prelude::*;

enum Mode {
	Main,
	Metronome,
	Tuner,
	Record
}

#[macroquad::main("Presley's BrimKit")]
async fn main() {
	info!("Program starts");

	loop {
		if is_key_down(KeyCode::Escape) {
			info!("ESC detected, exitting");
			break;
		}
		render();

		next_frame().await
	}

	info!("Program ends");
}

fn render(mode: Mode) {
	draw_text(format!("{}", mode), x, y, font_size, color)
}
