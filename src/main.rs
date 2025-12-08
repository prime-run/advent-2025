use std::fs;
use std::ops::Range;

fn main() {
    let line = read_line();
    let v = parse_to_rvec(line);

    let resv = parse_range(v);
    let mut ans = 0;
    resv.iter().for_each(|d| ans += d);
    println!("res:  {}", ans);
}

fn parse_to_rvec(line: String) -> Vec<Range<usize>> {
    let spl = line.split(",");
    let mut v = Vec::new();

    for i in spl {
        let (i, f) = i.split_once("-").unwrap();
        let i = i.trim().parse::<usize>().unwrap();
        let f = f.trim().parse::<usize>().unwrap();
        let r = Range { start: i, end: f + 1 };
        v.push(r);
    }
    v
}

fn parse_range(v: Vec<Range<usize>>) -> Vec<usize> {
    let mut sims = Vec::new();

    for range in v {
        for i in range {
            // below str solution is ~10x slower:
            //
            // let istr = i.to_string();
            // let ilen = istr.to_string().len();
            // let (p1, p2) = istr.split_at(ilen / 2);
            //
            let ilen = length(i, 10);
            if !ilen.is_multiple_of(2) {
                continue;
            }

            let tpwr = 10_i32.pow(ilen / 2);
            // WARN:  shoulbe cast as usize
            let p1 = i / tpwr as usize;
            let p2 = i - (p1 * tpwr as usize);

            if p1 == p2 {
                sims.push(i);
            }
        }
    }
    sims
}

fn read_line() -> String {
    fs::read_to_string("/home/prime/Projects/rust/adv25/input").expect("failed to read file")
}

fn length(n: usize, base: usize) -> u32 {
    let mut power = base;
    let mut count = 1;
    while n >= power {
        count += 1;
        if let Some(new_power) = power.checked_mul(base) {
            power = new_power;
        } else {
            break;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let inp = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,\
                   446443-446449,38593856-38593862,565653-565659,824824821-824824827,\
                   2121212118-2121212124"
            .to_string();

        let v = parse_to_rvec(inp);
        let simsv = parse_range(v);

        let mut res = 0;
        simsv.iter().for_each(|f| res += f);
        assert_eq!(res, 1227775554);
    }
}
