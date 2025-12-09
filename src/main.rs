use std::fs;

const SIZE: usize = 12;

#[derive(Debug)]
struct Pack {
    row: Vec<u8>,
    v: Vec<usize>,
    ptr: usize,
    len: usize,
}

impl Pack {
    fn new(s: String) -> Self {
        let sl = s.into_bytes();
        let len = sl.len();

        Self { row: sl, v: Vec::new(), ptr: 0, len }
    }
}

fn main() {
    let mut res = 0;
    let vln = read_lines();
    for i in vln {
        // let mut r = parse_line(i);

        // println!("{:?}", r);

        let r = parse_line(i);
        println!("{r}");
        res += r;
    }
    println!("{res}");
}

fn get_max(arr: &[u8]) -> Option<usize> {
    arr.iter()
        .enumerate()
        .rev()
        .max_by_key(|&(_, value)| value)
        .map(|(index, _)| index)
}

fn parse_line(s: String) -> usize {
    let mut pack = Pack::new(s);

    for i in 0..SIZE {
        let rb = pack.len - SIZE + i;
        let slice = &pack.row[pack.ptr..=rb];
        let max = get_max(slice).unwrap();
        pack.ptr += max + 1;
        pack.v.push(pack.ptr - 1);
    }

    let mut res = Vec::new();

    for i in pack.v {
        res.push(pack.row[i] as u8);
    }

    String::from_utf8(res)
        .unwrap()
        .parse::<usize>()
        .unwrap()

    // for i in pack.ptr..=(pack.len - SIZE + 1) {
    //     pack
    // }

    // for (i, v) in pack.row.iter().enumerate() {
    //     println!("{:?} , v: {:?}", i, v);
    // }

    // let m = get_max(&pack.row).unwrap();
    // let m = pack.v;

    // println!("{:?} , max: {:?}", pack.row, m);

    // let s_bytes = s.into_bytes();
    // let l1 = s_bytes[0];
    //
    // let mut digits = Vec::new();
    //
    // for dig in 0..12 {
    //     let (left, _) = s_bytes.split_at(s_bytes.len() - 12 + dig);
    //
    //     for i in 0..left.len() {
    //         if s_bytes[i] > l1 {
    //             digits.push(s_bytes[i]);
    //             ptr = i;
    //         }
    //     }
    // }
    //
    // let (_, right) = s_bytes.split_at(ptr + 1);
    // let l2 = right.iter().max().unwrap();
    //
    // let v = Vec::from([l1, *l2]);
    // String::from_utf8(v)
    //     .unwrap()
    //     .trim()
    //     .parse::<u32>()
    //     .unwrap()
}

fn read_lines() -> Vec<String> {
    fs::read_to_string("/home/prime/Projects/rust/adv25/input")
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}
