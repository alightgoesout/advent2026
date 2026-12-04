use std::io::{BufRead, BufReader};
use std::str::FromStr;

use crate::input::read_lines;
use crate::{error, Error, Result, Solution};

const INPUT: &[u8] = include_bytes!("../input/day4");

pub struct Day4;

impl Solution for Day4 {
	const DAY: u8 = 4;

	fn part_one(&self) -> Result<String> {
		let barcodes = parse_barcodes(INPUT)?;
		let sum: usize = barcodes
			.iter()
			.map(Barcode::get_printing_instructions)
			.map(|instructions| instructions.len())
			.sum();
		Ok(format!("Sum of all printing instructions: {sum}"))
	}

	fn part_two(&self) -> Result<String> {
		let barcode = parse_barcode(INPUT)?;
		let instructions = barcode.get_printing_instructions();
		Ok(format!(
			"Number of instructions to print barcode: {}",
			instructions.len()
		))
	}
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Color {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet,
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Barcode(Vec<Option<Color>>);

impl Barcode {
	fn get_printing_instructions(&self) -> Vec<Color> {
		'outer: for l in 1..=self.0.len() {
			let mut instructions = Vec::new();
			for i in 0..l {
				if let Some(color) = self.find_repeating_color(i, l) {
					instructions.push(color);
				} else {
					continue 'outer;
				}
			}
			return instructions;
		}
		unreachable!()
	}

	fn find_repeating_color(&self, offset: usize, size: usize) -> Option<Color> {
		let mut current = None;
		for i in (offset..self.0.len()).step_by(size) {
			let new = self.0[i];
			match (current, new) {
				(None, _) => {
					current = new;
				}
				(Some(current), Some(new)) if current != new => {
					return None;
				}
				_ => {}
			}
		}
		current.or(Some(Color::Red))
	}
}

impl FromStr for Barcode {
	type Err = Error;

	fn from_str(s: &str) -> Result<Self> {
		Ok(Barcode(
			s.chars()
				.map(|c| match c {
					'r' => Ok(Some(Color::Red)),
					'o' => Ok(Some(Color::Orange)),
					'y' => Ok(Some(Color::Yellow)),
					'g' => Ok(Some(Color::Green)),
					'b' => Ok(Some(Color::Blue)),
					'v' => Ok(Some(Color::Violet)),
					'?' => Ok(None),
					_ => Err(error!("Invalid color: {c}")),
				})
				.collect::<Result<Vec<_>>>()?,
		))
	}
}

fn parse_barcodes(input: &[u8]) -> Result<Vec<Barcode>> {
	read_lines(input)
}

fn parse_barcode(input: &[u8]) -> Result<Barcode> {
	BufReader::new(input)
		.lines()
		.map_while(std::result::Result::ok)
		.collect::<String>()
		.parse()
}

#[cfg(test)]
mod test {
	use super::Color::*;
	use super::*;

	#[test]
	fn parse_barcode_1() {
		let barcode: Barcode = "???".parse().unwrap();
		assert_eq!(barcode, Barcode(vec![None, None, None]));
	}

	#[test]
	fn parse_barcode_2() {
		let barcode: Barcode = "roy".parse().unwrap();
		assert_eq!(
			barcode,
			Barcode(vec![Some(Red), Some(Orange), Some(Yellow),])
		);
	}

	#[test]
	fn parse_barcodes_1() {
		let barcodes = parse_barcodes(
			b"\
rgbrgbrgbr
?rv
o??v???y
",
		)
		.unwrap();
		assert_eq!(
			barcodes,
			vec![
				Barcode(vec![
					Some(Red),
					Some(Green),
					Some(Blue),
					Some(Red),
					Some(Green),
					Some(Blue),
					Some(Red),
					Some(Green),
					Some(Blue),
					Some(Red),
				]),
				Barcode(vec![None, Some(Red), Some(Violet)]),
				Barcode(vec![
					Some(Orange),
					None,
					None,
					Some(Violet),
					None,
					None,
					None,
					Some(Yellow)
				]),
			],
		)
	}

	#[test]
	fn get_printing_instructions_single_color() {
		let barcode: Barcode = "rrrr".parse().unwrap();
		assert_eq!(barcode.get_printing_instructions(), vec![Red]);
	}

	#[test]
	fn get_printing_instructions_two_colors() {
		let barcode: Barcode = "rgrg".parse().unwrap();
		assert_eq!(barcode.get_printing_instructions(), vec![Red, Green]);
	}

	#[test]
	fn get_printing_instructions_all_colors() {
		let barcode: Barcode = "roygbv".parse().unwrap();
		assert_eq!(
			barcode.get_printing_instructions(),
			vec![Red, Orange, Yellow, Green, Blue, Violet],
		);
	}

	#[test]
	fn get_printing_instructions_rgbrgbrgbr() {
		let barcode: Barcode = "rgbrgbrgbr".parse().unwrap();
		assert_eq!(barcode.get_printing_instructions(), vec![Red, Green, Blue]);
	}

	#[test]
	fn get_printing_instructions_rvvr() {
		let barcode: Barcode = "rvvr".parse().unwrap();
		assert_eq!(
			barcode.get_printing_instructions(),
			vec![Red, Violet, Violet],
		);
	}

	#[test]
	fn get_printing_instructions_with_question_mark() {
		let barcode: Barcode = "?rv".parse().unwrap();
		assert_eq!(barcode.get_printing_instructions(), vec![Violet, Red]);
	}

	#[test]
	fn part1_example() {
		let barcodes = parse_barcodes(
			b"\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
",
		)
		.unwrap();
		let sum: usize = barcodes
			.iter()
			.map(Barcode::get_printing_instructions)
			.map(|i| i.len())
			.sum();
		assert_eq!(sum, 16);
	}

	#[test]
	fn part2_example() {
		let barcode = parse_barcode(
			b"\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
",
		)
		.unwrap();
		assert_eq!(barcode.get_printing_instructions().len(), 16);
	}
}
