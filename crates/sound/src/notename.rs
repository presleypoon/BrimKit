use crate::play;

use std::{
	error::Error,
	time::Duration,
};
use rodio::{OutputStream, OutputStreamHandle};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum NoteName {
	C = -9,
	CS = -8,
	D = -7,
	DS = -6,
	E = -5,
	F = -4,
	FS = -3,
	G = -2,
	GS = -1,
	#[default]
	A = 0,
	AS = 1,
	B = 2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Note {
	octave: i32,
	note: NoteName,
}
impl Note {
	pub fn new(octave: i32, note: NoteName) -> Self {
		Self { octave, note }
	}

	pub fn play(&self, dur: Duration, stream_and_handle: Option<(OutputStream, OutputStreamHandle)>) -> Result<(), Box<dyn Error>> {
		play(440.0 * 2.0_f32.powf((12.0 * (self.octave as f32 - 4.0) + self.note as i32 as f32) / 12.0), dur, stream_and_handle)
	}
}
