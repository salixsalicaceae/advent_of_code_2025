use nom::{
    character::complete::{line_ending, one_of},
    multi::{many1, separated_list1},
    IResult, Parser,
};

fn parse(input: &str) -> IResult<&str, Vec<Vec<u32>>> {
    separated_list1(
        line_ending,
        many1(one_of("0123456789").map(|d| d.to_digit(10).unwrap())),
    )
    .parse(input)
}

pub fn process(input: &str) -> String {
    let (_, data) = parse(input).unwrap();
    let mut acc = 0;
    for line in data {
        let mut remaining: isize = 1;
        let mut start = 0;
        let mut vals = vec![];
        while remaining >= 0 {
            let (idx, max) = line
                .iter()
                .take(line.len() - remaining as usize)
                .enumerate()
                .skip(start)
                .fold(
                    (0, 0),
                    |(idx, max), (i, n)| if *n > max { (i, *n) } else { (idx, max) },
                );
            start = idx + 1;
            vals.push(max);
            remaining -= 1;
            // for (i, num) in line.iter().enumerate().take((line.len() - 11)) {
            //     if *num > max {
            //         max = *num;
            //         idx = i;
            //     }
            // }
        }
        let val = vals
            .iter()
            .rev()
            .enumerate()
            .fold(0, |acc, (i, n)| acc + n * 10_u32.pow(i as u32));
        println!("{val}");
        acc += val;
    }
    acc.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() {
        let input = "987654321111111
811111111111119
234234234234278
818181911112111";
        assert_eq!("357", process(input));
    }
}
