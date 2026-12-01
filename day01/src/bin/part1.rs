use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::env;
use std::fs;

fn read_input(filename: &str) -> Result<Vec<String>> {
    let content = fs::read_to_string(filename)?;
    Ok(content.lines().map(|l| l.trim().to_string()).collect())
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        bail!("Wrong number of args");
    }

    let contents = read_input(&args[1])?
        .into_iter()
        .filter_map(|s| s.parse::<i32>().ok());

    let mut counts: HashMap<i32, i32> = HashMap::new();

    for num in contents {
        counts
            .entry(num)
            .and_modify(|count| *count += 1)
            .or_insert(0);
    }

    let mut count_tuples = counts.into_iter().collect::<Vec<_>>();
    count_tuples.sort_by_key(|e| e.1);
    count_tuples.reverse();

    let top3 = count_tuples.into_iter().take(3).collect::<Vec<_>>();

    println!("{top3:?}");

    let answer: i32 = top3.iter().map(|e| e.0).product();

    println!("{answer}");

    Ok(())
}
