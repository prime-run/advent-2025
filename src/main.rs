use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};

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
        Knob { pin: start }
    }

    fn rotate(&mut self, m: Move) {
        match m.dir {
            Dir::Left => self.rot_left(m.val),
            Dir::Right => self.rot_right(m.val),
        };
    }
}

fn main() {
    let mut sp = String::new();
    println!("starting poin:");
    io::stdin().read_line(&mut sp).unwrap();
    let k = sp
        .trim()
        .parse::<i32>()
        .unwrap_or_default();

    //     Ok(v) => v,
    //     _ => 0,
    let mut knob = Knob::new(k);
    run(&mut knob);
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
    let mut c = 0;
    let file = File::open("/home/prime/Projects/rust/adv25/input").unwrap();
    let reader = BufReader::new(file);
    for line in reader.lines() {
        let m = parse_move(line.unwrap());
        knob.rotate(m);
        if knob.pin == 0 {
            c += 1;
        };
    }
    println!("{c}");
}

// NOTE: not really needed but cool!
fn read_int() -> String {
    println!("enter move:");

    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    inp
    // parse_move(inp)
}

fn parse_move(s: String) -> Move {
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
