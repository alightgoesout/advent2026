mod day1;
mod day2;
mod error;
mod input;
mod solution;

pub(crate) use error::{error, Error};

pub use crate::solution::Solution;
pub(crate) type Result<T> = std::result::Result<T, Error>;

fn main() -> Result<()> {
	let day: u8 = std::env::args()
		.nth(1)
		.map(|arg| arg.parse())
		.expect("Missing day")?;
	match day {
		1 => day1::Day1::new()?.execute(),
		2 => day2::Day2::new().execute(),
		_ => Ok(()),
	}
}
