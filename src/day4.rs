use std::collections::VecDeque;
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
		todo!()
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

impl Color {
	const fn all() -> [Color; 6] {
		[
			Color::Red,
			Color::Orange,
			Color::Yellow,
			Color::Green,
			Color::Blue,
			Color::Violet,
		]
	}
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Barcode(Vec<Option<Color>>);

impl Barcode {
	fn get_printing_instructions(&self) -> Vec<Color> {
		let mut queue = VecDeque::from(
			self.find_next_colors(0)
				.into_iter()
				.map(|c| (1, vec![c]))
				.collect::<Vec<_>>(),
		);
		while let Some((i, instructions)) = queue.pop_front() {
			if self.can_be_printed_with(&instructions) {
				return instructions;
			}
			self.find_next_colors(i).into_iter().for_each(|c| {
				let mut instructions = instructions.clone();
				instructions.push(c);
				queue.push_back((i + 1, instructions));
			});
		}
		unreachable!()
	}

	fn can_be_printed_with(&self, instructions: &[Color]) -> bool {
		for (i, c) in self.0.iter().enumerate() {
			let instruction = instructions[i % instructions.len()];
			if c.is_some_and(|c| c != instruction) {
				return false;
			}
		}
		true
	}

	fn find_next_colors(&self, i: usize) -> Vec<Color> {
		if i >= self.0.len() {
			Vec::new()
		} else if let Some(color) = self.0[i] {
			vec![color]
		} else {
			Color::all().to_vec()
		}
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
	fn can_be_printed_with1() {
		let barcode: Barcode = "?rv".parse().unwrap();
		assert!(barcode.can_be_printed_with(&[Violet, Red]));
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
}
