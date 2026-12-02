use crate::{Result, Solution};

const INPUT: &[u8] = include_bytes!("../input/day2");

pub struct Day2;

impl Solution for Day2 {
	const DAY: u8 = 2;

	fn part_one(&self) -> crate::Result<String> {
		let distance = compute_travel_distance(INPUT);
		Ok(format!("Distance travelled by the robot: {distance}"))
	}

	fn part_two(&self) -> crate::Result<String> {
		todo!()
	}
}

fn compute_travel_distance(program: &[u8]) -> u64 {
	program
		.iter()
		.filter(|b| is_waypoint(b))
		.fold((b'r', 0), |(waypoint, distance), next_waypoint| {
			(
				*next_waypoint,
				distance + get_distance(waypoint, *next_waypoint),
			)
		})
		.1
}

fn is_waypoint(byte: &u8) -> bool {
	matches!(byte, b'r' | b'o' | b'y' | b'g' | b'b' | b'v')
}

fn get_distance(source: u8, target: u8) -> u64 {
	let source_offset = get_offset(source);
	let mut target_offset = get_offset(target);
	if source_offset >= target_offset {
		target_offset += 6;
	}
	target_offset - source_offset
}

fn get_offset(waypoint: u8) -> u64 {
	match waypoint {
		b'r' => 0,
		b'o' => 1,
		b'y' => 2,
		b'g' => 3,
		b'b' => 4,
		b'v' => 5,
		_ => panic!("Invalid waypoint: {} (0x{waypoint:x})", waypoint as char),
	}
}

#[cfg(test)]
mod test {
	use super::*;

	#[test]
	fn compute_travel_distance_roygbv_should_return_11() {
		assert_eq!(compute_travel_distance(b"roygbv"), 11);
	}

	#[test]
	fn compute_travel_distance_vbgyor_should_return_30() {
		assert_eq!(compute_travel_distance(b"vbgyor"), 30);
	}

	#[test]
	fn compute_travel_distance_vvvvvv_should_return_35() {
		assert_eq!(compute_travel_distance(b"vvvvvv"), 35);
	}
}
