//! This is a program of me trying to make what my friend vibecode, more details in
//! [README](../../../README.md)  
//! (c) Presley Poon, 2026

use std::{
	error::Error,
	time::Duration,
};

use crate::Mode::*;
use util::info;
use sound::{
	Note,
	NoteName::*,
};

use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Mode {
	#[default]
	Home,
	Metronome,
	Tuner,
	Record,
	Notes,
	Score,
}

#[macroquad::main("Presley's BrimKit")]
async fn main() -> Result<(), Box<dyn Error>> {
	info!("Program starts");
	
	let mut mode: Mode = Mode::default();

	// let (stream, stream_handle) = OutputStream::try_default()?;

	loop {
		if is_key_down(KeyCode::Escape) {
			info!("ESC detected, exitting");
			break;
		}

		render(&mut mode);

		next_frame().await
	}

	Note::new(4, E)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, E)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, F)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, G)
		.play(Duration::from_secs_f32(0.5), None)?;

	Note::new(4, G)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, F)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, E)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, D)
		.play(Duration::from_secs_f32(0.5), None)?;

	Note::new(4, C)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, C)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, D)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, E)
		.play(Duration::from_secs_f32(0.5), None)?;

	Note::new(4, E)
		.play(Duration::from_secs_f32(0.75), None)?;
	Note::new(4, D)
		.play(Duration::from_secs_f32(0.25), None)?;
	Note::new(4, D)
		.play(Duration::from_secs_f32(1.0), None)?;


	Note::new(4, E)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, E)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, F)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, G)
		.play(Duration::from_secs_f32(0.5), None)?;

	Note::new(4, G)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, F)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, E)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, D)
		.play(Duration::from_secs_f32(0.5), None)?;

	Note::new(4, C)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, C)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, D)
		.play(Duration::from_secs_f32(0.5), None)?;
	Note::new(4, E)
		.play(Duration::from_secs_f32(0.5), None)?;

	Note::new(4, D)
		.play(Duration::from_secs_f32(0.75), None)?;
	Note::new(4, C)
		.play(Duration::from_secs_f32(0.25), None)?;
	Note::new(4, C)
		.play(Duration::from_secs_f32(1.0), None)?;

	info!("Program ends");
	Ok(())
}

fn render(mode: &mut Mode) {
	clear_background(BLACK);
	const MODE_BUT_DEF_COLOUR: Color = GRAY;
	const MODE_BUT_HOVER_COLOUR: Color = WHITE;
	const MODE_BUT_TEXT_COLOUR: Color = BLACK;
	const MODE_BUT_HOVER_TEXT_COLOUR: Color = BLACK;
	if button(
		vec2(screen_width() / 14.0, screen_height() * 19.0 / 20.0),
		vec2(screen_width() / 8.0, screen_height() / 21.0),
		MODE_BUT_DEF_COLOUR,
		MODE_BUT_HOVER_COLOUR,
		"Home",
		MODE_BUT_TEXT_COLOUR,
		MODE_BUT_HOVER_TEXT_COLOUR,
	) {
		*mode = Home;
	}
	if button(
		vec2(screen_width() * 3.0 / 14.0, screen_height() * 19.0 / 20.0),
		vec2(screen_width() / 8.0, screen_height() / 21.0),
		MODE_BUT_DEF_COLOUR,
		MODE_BUT_HOVER_COLOUR,
		"Metro.",
		MODE_BUT_TEXT_COLOUR,
		MODE_BUT_HOVER_TEXT_COLOUR,
	) {
		*mode = Metronome;
	}
	if button(
		vec2(screen_width() * 5.0 / 14.0, screen_height() * 19.0 / 20.0),
		vec2(screen_width() / 8.0, screen_height() / 21.0),
		MODE_BUT_DEF_COLOUR,
		MODE_BUT_HOVER_COLOUR,
		"Tuner",
		MODE_BUT_TEXT_COLOUR,
		MODE_BUT_HOVER_TEXT_COLOUR,
	) {
		*mode = Tuner;
	}
	if button(
		vec2(screen_width() * 7.0 / 14.0, screen_height() * 19.0 / 20.0),
		vec2(screen_width() / 8.0, screen_height() / 21.0),
		MODE_BUT_DEF_COLOUR,
		MODE_BUT_HOVER_COLOUR,
		"Record",
		MODE_BUT_TEXT_COLOUR,
		MODE_BUT_HOVER_TEXT_COLOUR,
	) {
		*mode = Record;
	}
	if button(
		vec2(screen_width() * 9.0 / 14.0, screen_height() * 19.0 / 20.0),
		vec2(screen_width() / 8.0, screen_height() / 21.0),
		MODE_BUT_DEF_COLOUR,
		MODE_BUT_HOVER_COLOUR,
		"Notes",
		MODE_BUT_TEXT_COLOUR,
		MODE_BUT_HOVER_TEXT_COLOUR,
	) {
		*mode = Notes;
	}
	if button(
		vec2(screen_width() * 11.0 / 14.0, screen_height() * 19.0 / 20.0),
		vec2(screen_width() / 8.0, screen_height() / 21.0),
		MODE_BUT_DEF_COLOUR,
		MODE_BUT_HOVER_COLOUR,
		"Score",
		MODE_BUT_TEXT_COLOUR,
		MODE_BUT_HOVER_TEXT_COLOUR,
	) {
		*mode = Score;
	}
	draw_text(format!("{:?}", mode), 10.0, 30.0, 32.0, WHITE);
}

fn button(
	pos: Vec2,
	size: Vec2,
	def_colour: Color,
	hover_colour: Color,
	text: &str,
	text_colour: Color,
	hover_text_color: Color
) -> bool {
	let mouse_pos: (f32, f32) = mouse_position();
	let mouse_pos: Vec2 = vec2(mouse_pos.0, mouse_pos.1);
	let ret: bool = mouse_pos.clamp(pos, pos + size) == mouse_pos;
	draw_rectangle(
		pos.x,
		pos.y,
		size.x,
		size.y,
		if ret { hover_colour } else { def_colour }
	);
	let centre: TextDimensions = measure_text(text, None, 32, 1.0);
	draw_text(
		text,pos.x + size.x / 2.0 - centre.width / 2.0,
		pos.y + size.y / 2.0 + centre.height / 2.0,
		32.0,
		if ret { hover_text_color } else { text_colour }
	);
	ret && is_mouse_button_down(MouseButton::Left)
}
