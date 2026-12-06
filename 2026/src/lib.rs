use std::{
    fs::File,
    io::{BufRead, BufReader},
    num::ParseIntError,
    path::Path,
    str::FromStr,
    string::ParseError,
};

use nom::{IResult, Parser as _, character::complete::digit1};

pub fn get_input(
    path: impl AsRef<Path>, // ) -> Map<Lines<impl BufRead>, impl FnMut(Result<String, std::io::Error>) -> String> { // also valid
) -> impl Iterator<Item = String> {
    let file = File::open(path.as_ref()).unwrap();
    let reader = BufReader::new(file);
    reader.lines().map(|r| r.unwrap())
}

pub fn input_for_file(
    path: impl AsRef<str>,
    extra: impl AsRef<str>,
) -> Option<impl Iterator<Item = String>> {
    let path = path.as_ref();
    let file = path.rsplit_once('/').map(|(_h, t)| t).unwrap_or(path);
    let filename = file.strip_suffix(".rs")?;
    let input_path = format!("2026/inputs/{filename}{}.txt", extra.as_ref());
    dbg!(&input_path);
    Some(get_input(input_path))
}

#[macro_export]
macro_rules! input {
    ($extra:expr) => {
        $crate::input_for_file(file!(), $extra).unwrap()
    };
    () => {
        $crate::input_for_file(file!(), "").unwrap()
    };
}

// parsing

fn from_dec<T: FromStr<Err = ParseIntError>>(input: &str) -> Result<T, std::num::ParseIntError> {
    input.parse::<T>()
}

pub fn decimal<T: FromStr<Err = ParseIntError>>(input: &str) -> IResult<&str, T> {
    digit1.map_res(from_dec).parse(input)
}
