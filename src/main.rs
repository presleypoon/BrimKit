//! This is a program of me trying to make what my friend vibecode, more details in
//! [README](../../../README.md)  
//! (c) Presley Poon, 27 Dec 2026

use util::info;

use macroquad::prelude::*;

#[macroquad::main("Presley's BrimKit")]
async fn main() {
	info!("Program starts");

	loop {
		if is_key_down(KeyCode::Escape) {
			info!("ESC detected, exitting");
			break;
		}

		next_frame().await
	}

	info!("Program ends");
}
