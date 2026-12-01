use std::io::{BufRead, BufReader};
use std::str::FromStr;

use crate::{Error, Result};

pub fn read_lines<T>(input: &[u8]) -> Result<Vec<T>>
where
	T: FromStr,
	T::Err: Into<Error>,
{
	BufReader::new(input)
		.lines()
		.map_while(std::result::Result::ok)
		.map(|line| line.parse().map_err(Into::into))
		.collect()
}
