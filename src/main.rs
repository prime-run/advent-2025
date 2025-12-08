use std::fs::read_to_string;
use std::io::{self};

const MAX: i32 = 100;

#[derive(Debug)]
enum Dir {
    Left,
    Right,
}

#[derive(Debug)]
struct Move {
    dir: Dir,
    val: i32,
}

#[derive(Debug)]
struct Knob {
    pin: i32,
    zs: i32,
    passes: i32,
}

impl Knob {
    fn rot_right(&mut self, times: i32) {
        self.passes += times / MAX;
        let i = self.pin;
        let f = (i + times) % MAX;

        if f == 0 {
            self.zs += 1;
        } else if f - i < 0 {
            self.passes += 1;
        };
        self.pin = f;
    }

    // a -n turn i 99-n
    fn rot_left(&mut self, times: i32) {
        self.passes += times / MAX; // 0
        let l_times = MAX - (times % MAX); // 97
        let i = self.pin; // 0
        let f = (i + l_times) % MAX; // 0 + 97 % 97 -> 97
        if f == 0 {
            self.zs += 1;
        } else if f - i > 0 && i != 0 {
            self.passes += 1;
        };
        self.pin = f;

        // self.rot_right(l_times);
    }

    // fn counter(&mut self, times: i32) {
    //     let i = self.pin;
    //     let tmpc = times / MAX;
    //
    //     // adding: f - i > 0 unless passing 0
    //     // adding with round trip: (f%max)-i < 0 => we have passed 0 for sure!
    //     //
    //     // value of times / max is a pass for sure!
    //     // (pin + times % max)
    //     //
    //     let xx = (self.pin + times) / MAX;
    //     // println!("{times}");
    //     self.passes += xx
    // }

    fn new(start: i32) -> Knob {
        Knob { pin: start, zs: 0, passes: 0 }
    }

    fn rotate(&mut self, m: Move) {
        match m.dir {
            Dir::Right => {
                // self.counter(m.val);
                self.rot_right(m.val);
            },
            Dir::Left => {
                // self.counter(-m.val);
                self.rot_left(m.val);
            },
        };
    }
}

fn main() {
    let mut knob = Knob::new(50);
    run(&mut knob);
    println!("landings: {}", knob.zs);
    println!("passes: {}", knob.passes);
    println!("final pin: {}", knob.pin);
    println!("ans: {}", knob.passes + knob.zs);
    // loop {
    //     let inp = read_int();
    //     let rot = parse_move(inp.as_str());
    //
    //     knob.rotate(rot);
    //
    //     println!("landings: {}", knob.zs);
    //     println!("passes: {}", knob.passes);
    //     println!("final pin: {} \n", knob.pin);
    // }
}

fn run(knob: &mut Knob) {
    read_to_string("/home/prime/Projects/rust/adv25/input")
    .unwrap()
    .lines() // This is the iterator
    .for_each(|line| knob.rotate(parse_move(line)));
}

// NOTE: not really needed but cool!
fn read_int() -> String {
    println!("enter move:");

    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    inp
    // parse_move(inp)
}

fn parse_move(s: &str) -> Move {
    let (dir, val) = s.split_at(1);
    let dir = match dir.trim() {
        "L" => Dir::Left,
        "R" => Dir::Right,
        _ => panic!("invalid move instruction"),
    };
    Move { dir, val: val.trim().parse::<i32>().unwrap() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rot_l_edges() {
        let mut knob = Knob::new(50);
        let case = [
            "L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82",
        ];

        for i in case {
            knob.rotate(parse_move(i));
        }

        // knob.rot_left(10);
        // knob.rot_right(5);
        // knob.rot_right(100);
        // knob.rot_right(105);
        print!("{:?}", knob);
        assert_eq!(knob.passes, 3);
        assert_eq!(knob.zs, 3)
    }
}
