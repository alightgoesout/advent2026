use std::collections::HashMap;

use crate::input::read_lines;
use crate::{Result, Solution};

const INPUT: &[u8] = include_bytes!("../input/day1");

pub struct Day1(Vec<u64>);

impl Day1 {
	pub fn new() -> Result<Self> {
		Ok(Self(read_lines(INPUT)?))
	}
}

impl Solution for Day1 {
	const DAY: u8 = 1;

	fn part_one(&self) -> crate::Result<String> {
		let (i1, i2, i3) = find_three_most_common_ids(&self.0);
		Ok(format!(
			"Product of the three most common ids: {}",
			i1 * i2 * i3
		))
	}

	fn part_two(&self) -> crate::Result<String> {
		let (i1, i2, i3) = find_three_least_common_ids(&self.0);
		Ok(format!(
			"Product of the three least common ids: {}",
			i1 * i2 * i3
		))
	}
}

fn count_ids(ids: &[u64]) -> HashMap<u64, u32> {
	let mut ids_by_count = HashMap::new();

	ids.iter().for_each(|id| {
		ids_by_count
			.entry(*id)
			.and_modify(|count| *count += 1)
			.or_insert(1);
	});

	ids_by_count
}

fn find_three_most_common_ids(ids: &[u64]) -> (u64, u64, u64) {
	let ids_by_count = count_ids(ids);
	let mut ids: Vec<_> = ids_by_count.into_iter().collect();
	ids.sort_by(|a, b| b.1.cmp(&a.1).then(a.cmp(b)));

	(ids[0].0, ids[1].0, ids[2].0)
}

fn find_three_least_common_ids(ids: &[u64]) -> (u64, u64, u64) {
	let ids_by_count = count_ids(ids);
	let mut ids: Vec<_> = ids_by_count.into_iter().collect();
	ids.sort_by(|a, b| a.1.cmp(&b.1).then(a.cmp(b)));

	(ids[0].0, ids[1].0, ids[2].0)
}

#[cfg(test)]
mod test {
	use super::*;

	#[test]
	fn find_three_most_common_ids_3_ids() {
		assert_eq!(find_three_most_common_ids(&[1, 2, 3]), (1, 2, 3));
	}

	#[test]
	fn find_three_most_common_ids_4_ids() {
		assert_eq!(
			find_three_most_common_ids(&[57, 57, 55, 57, 45, 43, 45]),
			(57, 45, 43),
		);
	}

	#[test]
	fn find_three_most_common_ids_example() {
		let example = b"\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
		let ids = read_lines(example).unwrap();
		let result = find_three_most_common_ids(&ids);
		assert_eq!(result, (57, 43, 76));
	}

	#[test]
	fn find_three_least_common_ids_example() {
		let example = b"\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
		let ids = read_lines(example).unwrap();
		let result = find_three_least_common_ids(&ids);
		assert_eq!(result, (55, 45, 78));
	}
}
