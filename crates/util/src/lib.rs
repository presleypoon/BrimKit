/// Finds how long it took to run a piece of code
#[macro_export]
macro_rules! elapsed {
	($text:expr, $block:block) => {
		let start = std::time::Instant::now();
		$block;
		let duration = start.elapsed();
		info!("{} took {:?}", $text, duration);
	};
}

/// Prints with info syntax
#[macro_export]
macro_rules! info {
	($($arg:tt)*) => {{
		use colored::Colorize;
		use chrono::{
			Local,
			Utc,
			format::{
				DelayedFormat,
				strftime::StrftimeItems,
			},
		};

		println!(
			"[{}] [INFO {}:{}] {}",
			Local::now().format("%y%m%d %H%M%S%z"),
			file!(),
			line!(),
			format!($($arg)*)
		);
	}};
}

/// Prints with warning syntax
#[macro_export]
macro_rules! warn {
	($($arg:tt)*) => {{
		use colored::Colorize;
		use chrono::{
			Local,
			Utc,
			format::{
				DelayedFormat,
				strftime::StrftimeItems,
			},
		};

		println!(
			"{}",
			format!(
				"[{}] [WARN {}:{}] {}",
				Local::now().format("%y%m%d %H%M%S%z"),
				file!(),
				line!(),
				format!($($arg)*)
			).yellow()
		);
	}};
}

/// Prints with error syntax
#[macro_export]
macro_rules! error {
	($($arg:tt)*) => {{
		use colored::Colorize;
		use chrono::{
			Local,
			Utc,
			format::{
				DelayedFormat,
				strftime::StrftimeItems,
			},
		};

		println!(
			"{}",
			format!(
				"[{}] [ERROR {}:{}] {}",
				Local::now().format("%y%m%d %H%M%S%z"),
				file!(),
				line!(),
				format!($($arg)*)
			).red()
		);
	}};
}
