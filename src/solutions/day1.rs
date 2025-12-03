use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

struct Dial {
    pub current_val: i32,
}
impl Dial {
    pub fn new() -> Dial {
        Dial { current_val: 50 }
    }

    pub fn read(&self) -> i32 {
        self.current_val
    }

    pub fn rotate_right(&mut self, amount: i32) {
        self.current_val += amount;
        self.normalize();
    }

    pub fn rotate_left(&mut self, amount: i32) {
        self.current_val -= amount;
        self.normalize();
    }

    fn normalize(&mut self) {
        if self.current_val > 99 {
            self.current_val -= 100;
            self.normalize();
        } else if self.current_val < 0 {
            self.current_val = 100 + self.current_val;
            self.normalize();
        }
    }


}

pub fn solve(mut args: VecDeque<String>) -> () {
    println!("Solving for day 1");
    let filename = match args.pop_front() {
        Some(path) => match Path::new(&path).canonicalize() {
            Ok(filename) => filename,
            Err(err) => panic!("{err}"),
        },
        None => panic!("Please enter a path to the input file"),
    };
    
    let lines = match File::open(filename) {
        Ok(file) => io::BufReader::new(file).lines(), 
        Err(err) => panic!("{err}"),
    };

    let mut dial = Dial::new();
    let mut count = 0;
    for line in lines.map_while(Result::ok) {
        let line = String::from(line);
        let direction = match line.chars().next() {
            Some(char) => char,
            None => break,
        };
        let amount = line[1..].parse::<i32>().unwrap();
        match direction {
            'R' => dial.rotate_right(amount),
            'L' => dial.rotate_left(amount),
            _ => unimplemented!("Whoops, unsupported character!"),
        };
        if dial.read() == 0 {
            count += 1;
        }
    }
    println!("The dial landed on zero {count} times!");
}

