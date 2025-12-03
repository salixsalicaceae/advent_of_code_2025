use nom::{IResult};

fn parse(input: &str) -> IResult<&str, ()> {
    todo!("{{crate_name}} - part 2 - parser")
}

pub fn process(input: &str) -> String {
    todo!("{{crate_name}} - part 2");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() {
        let input = "";
        assert_eq!("", process(input));
    }
}