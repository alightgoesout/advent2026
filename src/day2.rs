use std::collections::HashMap;

use crate::Solution;

const INPUT: &[u8] = include_bytes!("../input/day2");

pub struct Day2(Vec<Waypoint>);

impl Day2 {
	pub fn new() -> Self {
		Self(parse_program(INPUT))
	}
}

impl Solution for Day2 {
	const DAY: u8 = 2;

	fn part_one(&self) -> crate::Result<String> {
		let distance = compute_travel_distance(&self.0);
		Ok(format!("Distance travelled by the robot: {distance}"))
	}

	fn part_two(&self) -> crate::Result<String> {
		let new_program = rearrange_program(&self.0);
		let distance = compute_travel_distance(&new_program);
		Ok(format!(
			"Distance travelled by the robot after rearranging program: {distance}"
		))
	}
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[repr(u64)]
enum Waypoint {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet,
}

impl Waypoint {
	fn previous(&self) -> Self {
		match self {
			Self::Red => Self::Violet,
			Self::Orange => Self::Red,
			Self::Yellow => Self::Orange,
			Self::Green => Self::Yellow,
			Self::Blue => Self::Green,
			Self::Violet => Self::Blue,
		}
	}
}

fn parse_program(input: &[u8]) -> Vec<Waypoint> {
	input
		.iter()
		.filter(|b| matches!(b, b'r' | b'o' | b'y' | b'g' | b'b' | b'v'))
		.map(|b| match b {
			b'r' => Waypoint::Red,
			b'o' => Waypoint::Orange,
			b'y' => Waypoint::Yellow,
			b'g' => Waypoint::Green,
			b'b' => Waypoint::Blue,
			b'v' => Waypoint::Violet,
			_ => panic!("Invalid waypoint: {} (0x{b:x})", *b as char),
		})
		.collect()
}

fn compute_travel_distance(program: &[Waypoint]) -> u64 {
	program
		.iter()
		.fold((Waypoint::Red, 0), |(waypoint, distance), next_waypoint| {
			(
				*next_waypoint,
				distance + get_distance(&waypoint, next_waypoint),
			)
		})
		.1
}

fn get_distance(source: &Waypoint, target: &Waypoint) -> u64 {
	let source_offset = *source as u64;
	let mut target_offset = *target as u64;
	if source_offset >= target_offset {
		target_offset += 6;
	}
	target_offset - source_offset
}

fn rearrange_program(program: &[Waypoint]) -> Vec<Waypoint> {
	let mut waypoints = count_waypoints(program);
	let mut result = Vec::new();
	let mut waypoint = Waypoint::Red;

	while let Some(new_waypoint) = get_furthest_waypoint(&mut waypoints, waypoint) {
		result.push(new_waypoint);
		waypoint = new_waypoint;
	}

	result
}

fn get_furthest_waypoint(
	waypoints: &mut HashMap<Waypoint, usize>,
	mut waypoint: Waypoint,
) -> Option<Waypoint> {
	for _ in 0..6 {
		match waypoints.get_mut(&waypoint) {
			Some(i) if *i > 0 => {
				*i -= 1;
				return Some(waypoint);
			}
			_ => waypoint = waypoint.previous(),
		}
	}
	None
}

fn count_waypoints(program: &[Waypoint]) -> HashMap<Waypoint, usize> {
	let mut waypoints = HashMap::new();
	program.iter().for_each(|b| {
		waypoints.entry(*b).and_modify(|c| *c += 1).or_insert(1);
	});
	waypoints
}

#[cfg(test)]
mod test {
	use super::*;

	#[test]
	fn compute_travel_distance_roygbv_should_return_11() {
		assert_eq!(compute_travel_distance(&parse_program(b"roygbv")), 11);
	}

	#[test]
	fn compute_travel_distance_vbgyor_should_return_30() {
		assert_eq!(compute_travel_distance(&parse_program(b"vbgyor")), 30);
	}

	#[test]
	fn compute_travel_distance_vvvvvv_should_return_35() {
		assert_eq!(compute_travel_distance(&parse_program(b"vvvvvv")), 35);
	}

	#[test]
	fn rearrange_program_vrvbvg_should_be_rvvvbg() {
		assert_eq!(
			rearrange_program(&parse_program(b"vrvbvg")),
			parse_program(b"rvvvbg"),
		)
	}
}
