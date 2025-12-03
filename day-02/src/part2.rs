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
        for val in first..=last {
            let log = val.ilog10();
            'inner: for i in 1..=(log.div_ceil(2)) {
                if (log + 1).is_multiple_of(i) {
                    let base = 10usize.pow(i);
                    let num = val % base;
                    let mut check = val;
                    while check > base && check % base == num {
                        check /= base;
                    }
                    if check == num {
                        acc += val;
                        break 'inner;
                    }
                }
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
        //let input = "1188511881-1188511881";
        assert_eq!("4174379265", process(input));
    }
}
