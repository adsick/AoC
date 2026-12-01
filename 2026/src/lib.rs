use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::PathBuf,
};

pub fn make_path(n: u32, second: bool) -> PathBuf {
    let mut p = format!("2026/inputs/day{n}");
    if second {
        p.push_str("_s");
    }
    p.push_str(".txt");
    p.into()
}

pub fn get_input(
    n: u32,
    second: bool, // ) -> Map<Lines<impl BufRead>, impl FnMut(Result<String, std::io::Error>) -> String> { // also valid
) -> impl Iterator<Item = String> {
    let input_path = make_path(n, second);
    dbg!(&input_path);
    let file = File::open(input_path).unwrap();
    let reader = BufReader::new(file);
    reader.lines().map(|r| r.unwrap())
}

pub fn input_for_file(path: impl AsRef<str>) -> Option<impl Iterator<Item = String>> {
    let path = path.as_ref();
    let filename = path.rsplit_once('/').map(|(_h, t)| t).unwrap_or(path);
    let ns = filename.strip_circumfix("day", ".rs")?;
    let second = ns.ends_with("_s");
    let n: u32 = ns.trim_suffix("_s").parse().ok()?;
    Some(get_input(n, second))
}

#[macro_export]
macro_rules! input {
    () => {
        $crate::input_for_file(file!()).unwrap()
    };
}
