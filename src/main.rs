use std::env;
use std::collections::VecDeque;

mod solutions;

fn main() {
    let mut args: VecDeque<String> = env::args().collect();
    // Remove the program name from the argument vec.
    args.pop_front().unwrap();

    let day_str = match args.pop_front() {
        Some(day) => day,
        None => panic!("Please enter a day (1-1)")
    };

    let day = match day_str.parse::<i32>() {
        Ok(day) => day,
        Err(err) => panic!("{err}"),
    };

    match day {
        1 => solutions::day1::solve(args),
        _ => unimplemented!("No solution implemented for day {day} yet"),
    }
}
