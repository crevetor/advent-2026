use anyhow::{bail, Context, Result};
use std::env;
use std::fs;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn read_input(filename: &str) -> Result<Vec<String>> {
    let content = fs::read_to_string(filename)?;
    Ok(content.lines().map(|l| l.trim().to_string()).collect())
}

fn distance(pos: char, waypoint: char) -> Result<usize> {
    if pos == waypoint {
        return Ok(COLORS.len());
    }

    let start_pos = COLORS
        .iter()
        .position(|i| i == &pos)
        .context("Could't find pos in color")?;

    let mut end_pos = COLORS
        .iter()
        .position(|i| i == &waypoint)
        .context("Coulnd't find waypoint in color")?;

    if start_pos > end_pos {
        end_pos += 6;
    }

    Ok(end_pos - start_pos)
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        bail!("Wrong number of args");
    }

    let contents: Vec<char> = read_input(&args[1])?
        .iter()
        .flat_map(|a| a.chars())
        .collect();

    let mut total_distance = 0;
    let mut cur_char = COLORS[0];

    for waypoint in contents {
        total_distance += distance(cur_char, waypoint)?;
        cur_char = waypoint;
    }

    println!("{total_distance}");

    Ok(())
}
