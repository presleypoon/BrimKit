mod notename;
pub use notename::*;

use util::info;

use std::{
	error::Error, thread::sleep, time::Duration,
};
use rodio::{
	OutputStream, OutputStreamHandle, Source, source::SineWave,
};

pub fn play(freq: f32, dur: Duration, stream_and_handle: Option<(OutputStream, OutputStreamHandle)>) -> Result<(), Box<dyn Error>> {
	info!("Playing {} Hz", freq);
	let stream_and_handle_is_none: bool = stream_and_handle.is_none();
	let tone = SineWave::new(freq)
		.take_duration(dur)
		.amplify(0.2);
	let (_stream, stream_handle) = stream_and_handle.unwrap_or(
		OutputStream::try_default()?
	);

	stream_handle.play_raw(tone)?;
	if stream_and_handle_is_none {
		sleep(dur);
	}

	Ok(())
}
