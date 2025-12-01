use std::env;
use std::time::{Duration, Instant};
use std::path::{Path, PathBuf};

use cb_aoc::*;

struct Solution {
    day: u32,
    path: PathBuf,
    callback: fn(String) -> (String, String, SolutionTimes),
}

struct SolutionTimes {
    parse_time: u128,
    part1_time: u128,
    part2_time: u128,
}

fn values_to_ascii_colors(values: &[u128]) -> Vec<String> {
    if values.len() != 3 {
        panic!("Expect values to have length of exactly 3.")
    }

    let total: u128 = values.iter().sum();
    if total == 0 {
        return values.iter().map(|_| format!("\x1b[0;38;5;46m")).collect()
    }

    let color_codes = [46, 82, 118, 154, 190, 226, 11, 196];
    let num_colors = color_codes.len();

    values
        .iter()
        .map(|val| {
            let percentage = *val as f64 / total as f64;
            let mut color_index = ((percentage * (num_colors as f64 - 1.0)).round() as usize).min(num_colors - 1);

            // HOT HOT HOT!!!
            if percentage > 0.90 {
                format!("\x1b[4;38;5;{}m🔥", color_codes[num_colors - 1])
            }
            // Pretty hot
            else if percentage > 0.75 {
                // Color penalty
                if color_index != 0 {color_index -= 1; }
                format!("\x1b[4;38;5;{}m", color_codes[color_index])
            }
            // Majority of time, but not terribly hot
            else if percentage > 0.50 {
                format!("\x1b[1;38;5;{}m", color_codes[color_index])
            }
            // Other cases
            else {
                format!("\x1b[0;38;5;{}m", color_codes[color_index])
            }

        })
        .collect()
}

/// Formats time, given in microseconds.
macro_rules! format_time {
    ($time:expr) => {{
        if      $time < 1_000     { format!("{:.2}μs", $time) }
        else if $time < 1_000_000 { format!("{:.2}ms", $time as f64 / 1e3) }
        else                      { format!("{:.2}s" , $time as f64 / 1e6) }
    }};
}

macro_rules! solution {
    ($day:tt) => {{
        let day = stringify!($day);
        let path = Path::new("input").join(day).with_extension("txt");
        let callback = |data: String| {
            use $day::*;
            let parse_start = Instant::now();
            let input = parse(&data);
            let parse_time = parse_start.elapsed().as_micros();

            let part1_start = Instant::now();
            let part1 = part1(&input);
            let part1_time = part1_start.elapsed().as_micros();

            let part2_start = Instant::now();
            let part2 = part2(&input);
            let part2_time = part2_start.elapsed().as_micros();
            
            (part1.to_string(), part2.to_string(), SolutionTimes {parse_time, part1_time, part2_time})
        };

        let day = day[3..]
            .parse::<u32>()
            .expect("Error parsing solution filename: Expected solution in format: 'day<XX>.rs'");

        Solution { day, path, callback }
    }};
}

fn main() {
    let mut solutions = vec![
            solution!(day01),
    ];
    let num_sols = solutions.len();

    // Get the solutions we intend to show the user
    let shown_sols: Vec<_> = if env::args().len() > 1 {
        env::args()
            .filter_map(|arg| arg.parse::<usize>().ok())
            .filter(|&arg| arg < num_sols)
            .map(|idx| idx - 1)
            .collect()
    }
    else {
        (0..num_sols).collect()
    };

    // Filter to only show the ones necessary (default all)
    solutions = solutions
        .into_iter()
        .enumerate()
        .filter(|(i, _)| shown_sols.contains(i))
        .map(|(_, solution)| solution)
        .collect();

    let mut duration = Duration::ZERO;
    for Solution { day, path, callback } in solutions {
        if let Ok(data) = std::fs::read_to_string(&path) {
            let time_start = Instant::now();
            let (part1, part2, times) = callback(data);
            let time_took = time_start.elapsed();

            duration += time_took;

            let colors = values_to_ascii_colors(&[times.parse_time, times.part1_time, times.part2_time]);

            println!("\x1b[38;5;160;1;4mDay {day}:                       \x1b[0m");
            println!("   \x1b[38;5;214;1mPart 1: \x1b[0m{part1}");
            println!("   \x1b[38;5;220;1mPart 2: \x1b[0m{part2}");
            println!();
            println!("   \x1b[38;5;166;1mParse time:   {}{}\x1b[0m", colors[0], format_time!(times.parse_time));
            println!("   \x1b[38;5;214;1mPart 1 time:  {}{}\x1b[0m", colors[1], format_time!(times.part1_time));
            println!("   \x1b[38;5;220;1mPart 2 time:  {}{}\x1b[0m", colors[2], format_time!(times.part2_time));

            println!("   \x1b[38;5;229mElapsed time: \x1b[0m{}", format_time!(time_took.as_micros()));
        }
        else {
            eprintln!("ERROR: Missing input file for day {day}")
        }
    }

    println!("\nTotal duration: {}", format_time!(duration.as_micros()));
}