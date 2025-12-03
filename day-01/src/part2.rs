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
    let full_rotations: usize = data.iter().map(|amt| (amt.abs() / 100) as usize).sum();
    let clicks = data
        .iter()
        .map(|amt| amt % 100)
        .filter(|amt| *amt != 0)
        .scan(50, |dial_position, amt| {
            let init_position = *dial_position;
            let new_position = init_position + amt;
            *dial_position = new_position.rem_euclid(100);
            Some((init_position, new_position))
        })
        .filter(|(init_position, dial_position)| {
            *init_position != 0 && (*dial_position > 99 || *dial_position <= 0)
        })
        .count();
    (full_rotations + clicks).to_string()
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
L82
";
        assert_eq!("6", process(input));
    }

    #[test]
    fn test_cycling() {
        let input = "R1000";
        assert_eq!("10", process(input));
    }
}
