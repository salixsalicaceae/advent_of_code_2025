use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{isize, line_ending};
use nom::multi::separated_list0;
use nom::IResult;
use nom::Parser;

fn parse_line(input: &str) -> IResult<&str, isize> {
    let (rem, (_, rotation)) =
        alt((tag("L").and(isize.map(|n| -n)), tag("R").and(isize))).parse(input)?;
    Ok((rem, rotation))
}

fn parse(input: &str) -> IResult<&str, Vec<isize>> {
    separated_list0(line_ending, parse_line).parse(input)
}

pub fn process(input: &str) -> String {
    let (_, data) = parse(input).unwrap();
    let res = data
        .into_iter()
        .scan(50, |dial_position, rotation| {
            *dial_position = (*dial_position + rotation).rem_euclid(100);
            Some(*dial_position)
        })
        .filter(|dial_position| *dial_position == 0)
        .count();
    res.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() {
        let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";
        assert_eq!("3", process(input));
    }
}
