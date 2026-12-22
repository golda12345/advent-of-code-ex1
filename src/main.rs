use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn first(file_path: &str) -> io::Result<()> {
    let reader = BufReader::new(File::open(file_path)?);

    let mut values: Vec<u32> = Vec::new();
    for line in reader.lines() {
        let line_numbers = line?
            .chars()
            .into_iter()
            .filter(|c| c.is_numeric())
            .map(|c| c.to_digit(10).unwrap())
            .collect::<Vec<_>>();

        values.push(line_numbers.first().unwrap() * 10 + line_numbers.last().unwrap());
    }

    println!("sum is {}", values.iter().sum::<u32>());

    Ok(())
}

fn second(file_path: &str) -> io::Result<()> {
    let literal_to_digit = HashMap::from([
        ("zero", 0),
        ("one", 1),
        ("two", 2),
        ("three", 3),
        ("four", 4),
        ("five", 5),
        ("six", 6),
        ("seven", 7),
        ("eight", 8),
        ("nine", 9),
    ]);
    let reader = BufReader::new(File::open(file_path)?);

    let mut values: Vec<u32> = Vec::new();
    for l in reader.lines() {
        let line = l?;

        let mut numbers_to_index: BTreeMap<usize, u32> = BTreeMap::new();

        for key in literal_to_digit.keys() {
            let x: BTreeMap<usize, u32> = (&line)
                .to_lowercase()
                .match_indices(key)
                .map(|(i, lit)| (i, literal_to_digit[lit]))
                .collect();
            numbers_to_index.extend(x);
        }

        let x: BTreeMap<usize, u32> = line
            .char_indices()
            .filter(|(_, c)| c.is_digit(10))
            .map(|(i, c)| (i, c.to_digit(10).unwrap()))
            .collect();
        numbers_to_index.extend(x);

        values.push(
            numbers_to_index.first_key_value().unwrap().1 * 10
                + numbers_to_index.last_key_value().unwrap().1,
        );
    }

    println!("sum is {}", values.iter().sum::<u32>());

    Ok(())
}

fn main() -> io::Result<()> {
    first("input.txt")?;
    second("input.txt")
}
