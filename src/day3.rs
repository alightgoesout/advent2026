use crate::Solution;

const INPUT: &[u8] = include_bytes!("../input/day3");

pub struct Day3;

impl Solution for Day3 {
	const DAY: u8 = 3;

	fn part_one(&self) -> crate::Result<String> {
		let forest = parse_forest::<141>(INPUT);
		let squares = count_squares(&forest);
		Ok(format!("Number of squares in forest: {squares}"))
	}

	fn part_two(&self) -> crate::Result<String> {
		todo!()
	}
}

type Forest<const N: usize> = [[bool; N]; N];

fn count_squares<const N: usize>(forest: &Forest<N>) -> usize {
	let mut count = 0;

	(0..N).for_each(|line| {
		(0..N).for_each(|column| {
			if forest[line][column] {
				let max = (N - line).min(N - column);
				(1..max).for_each(|offset| {
					if forest[line][column + offset]
						&& forest[line + offset][column + offset]
						&& forest[line + offset][column]
					{
						count += 1;
					}
				});
			}
		})
	});

	count
}

fn parse_forest<const N: usize>(input: &[u8]) -> Forest<N> {
	let mut result = [[false; N]; N];
	(0..N).for_each(|line| {
		(0..N).for_each(|column| {
			result[line][column] = input[(N + 1) * line + column] == b'#';
		});
	});
	result
}

#[cfg(test)]
mod test {
	use super::*;

	#[test]
	fn parse_forest_empty() {
		assert_eq!(
			parse_forest::<4>(
				b"\
....
....
....
....
"
			),
			[[false; 4]; 4]
		)
	}

	#[test]
	fn parse_forest_full() {
		assert_eq!(
			parse_forest::<4>(
				b"\
####
####
####
####
"
			),
			[[true; 4]; 4]
		)
	}

	#[test]
	fn parse_forest_1() {
		assert_eq!(
			parse_forest::<5>(
				b"\
#.###
.##.#
##.##
.#.#.
.##.#
"
			),
			[
				[true, false, true, true, true],
				[false, true, true, false, true],
				[true, true, false, true, true],
				[false, true, false, true, false],
				[false, true, true, false, true]
			]
		)
	}

	#[test]
	fn count_squares_empty() {
		let forest = parse_forest::<4>(
			b"\
....
....
....
....
",
		);
		assert_eq!(count_squares(&forest), 0);
	}

	#[test]
	fn count_squares_simple() {
		let forest = parse_forest::<4>(
			b"\
#..#
....
....
#..#
",
		);
		assert_eq!(count_squares(&forest), 1);
	}

	#[test]
	fn count_squares_full() {
		let forest = parse_forest::<5>(
			b"\
#####
#####
#####
#####
#####
",
		);
		assert_eq!(count_squares(&forest), 30);
	}

	#[test]
	fn count_squares_5_squares() {
		let forest = parse_forest::<5>(
			b"\
#.#.#
.....
#.#.#
.....
#.#.#
",
		);
		assert_eq!(count_squares(&forest), 5);
	}

	#[test]
	fn count_squares_one_square() {
		let forest = parse_forest::<5>(
			b"\
.#..#
.....
.....
.#..#
.....
",
		);
		assert_eq!(count_squares(&forest), 1);
	}
}
