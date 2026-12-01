use std::num::ParseIntError;

#[derive(Debug, Clone)]
pub struct Error(pub String);

impl From<ParseIntError> for Error {
	fn from(value: ParseIntError) -> Self {
		Self(format!("Error while parsing integer: {value}"))
	}
}

macro_rules! error {
	($($x:expr),+$(,)?) => { $crate::Error(format!($($x),+)) };
}

pub(crate) use error;
