use nom::{
    bytes::complete::tag, character::complete::usize, multi::separated_list0,
    sequence::separated_pair, IResult, Parser,
};

fn parse(input: &str) -> IResult<&str, Vec<(usize, usize)>> {
    separated_list0(tag(","), separated_pair(usize, tag("-"), usize)).parse(input)
}

pub fn process(input: &str) -> String {
    let (_, data) = parse(input).unwrap();
    let mut acc = 0;
    for (first, last) in data {
        //println!("checking {first}-{last}");
        for val in first..=last {
            let log = val.ilog10();
            if log % 2 == 0 {
                continue;
            }
            let power = 10usize.pow(log.div_ceil(2));
            if val / power == val % power {
                println!("Val: {val}");
                acc += val;
            }
        }
    }

    acc.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
        assert_eq!("1227775554", process(input));
    }
}
