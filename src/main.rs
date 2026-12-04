mod day1;
mod day2;
mod day3;
mod day4;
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
		3 => day3::Day3.execute(),
		4 => day4::Day4.execute(),
		_ => Ok(()),
	}
}
