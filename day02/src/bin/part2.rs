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

    let mut contents: Vec<char> = read_input(&args[1])?
        .iter()
        .flat_map(|a| a.chars())
        .collect();

    // Read cur char
    // Remaining chars :
    //   Iterate from self (biggest) to next in sequence (lowest)
    //   First found, swap; break

    let mut cur_char = COLORS[0];

    for i in 0..contents.len() - 1 {
        let best_idx = i + find_best(cur_char, &contents[i..]);
        println!("Cur : {i}, best next : {best_idx}");

        if best_idx != i {
            contents.swap(i, best_idx);
        }
        println!("After swap : {contents:?}");

        cur_char = contents[i];
    }

    let mut total_distance = 0;
    let mut cur_char = COLORS[0];

    for waypoint in contents {
        total_distance += distance(cur_char, waypoint)?;
        cur_char = waypoint;
    }

    println!("{total_distance}");

    Ok(())
}

fn find_best(current: char, remaining: &[char]) -> usize {
    let best_iter = COLORS
        .iter()
        .rev()
        .cycle()
        .skip_while(|f| f != &&current)
        .take(COLORS.len());

    for cur_best in best_iter {
        if let Some(position) = remaining.iter().position(|f| f == cur_best) {
            println!("Found {cur_best} at position {position}");
            return position;
        }
    }

    // Shouldn't happen
    println!("Didn't find a best char position");
    0
}
