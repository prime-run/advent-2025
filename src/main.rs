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
}

impl Knob {
    fn rot_right(&mut self, times: i32) {
        let f = (self.pin + times) % MAX;
        self.pin = f;
    }

    // a -n turn i 99-n
    fn rot_left(&mut self, times: i32) {
        let l_times = MAX - (times % MAX);
        self.rot_right(l_times);
    }

    fn new(start: i32) -> Knob {
        Knob { pin: start, zs: 0 }
    }

    fn rotate(&mut self, m: Move) {
        match m.dir {
            Dir::Left => self.rot_left(m.val),
            Dir::Right => self.rot_right(m.val),
        };
        if self.pin == 0 {
            self.zs += 1;
        };
    }
}

fn main() {
    let mut knob = Knob::new(50);
    run(&mut knob);
    println!("{}", knob.zs);

    // loop {
    //     let inp = read_int();
    //     let rot = parse_move(inp);
    //     match rot.dir {
    //         Dir::Left => knob.rot_left(rot.val),
    //         Dir::Right => knob.rot_right(rot.val),
    //     };
    //
    //     println!("res \t\n: {:#?}", knob.pin);
    // }
}

fn run(knob: &mut Knob) {
    read_to_string("/home/prime/Projects/rust/adv25/input")
    .unwrap()
    .lines() // This is the iterator
    .for_each(|line| knob.rotate(parse_move(line)));

    // for l in lines {
    //     println!("{l}");
    // }

    // let reader = BufReader::new(file);
    // for line in reader.lines() {
    //     let m = parse_move(line.unwrap());
    //     knob.rotate(m);
    //     if knob.pin == 0 {
    //         c += 1;
    //     };
    // }
    // println!("{c}");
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
        let mut knob = Knob::new(5);
        knob.rot_left(10);
        knob.rot_right(5);
        knob.rot_right(100);
        knob.rot_right(105);
        assert_eq!(knob.pin, 5)
    }
}
