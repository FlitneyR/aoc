use std::str::FromStr;
use thiserror::Error;

pub const INDEX: usize = 4;

#[derive(Debug, Copy, Clone, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug, Clone, PartialEq)]
struct BarCode {
    colors: Vec<Option<Color>>,
}

#[derive(Debug, Clone)]
struct PrinterInstructions {
    colors: Vec<Color>
}

#[derive(Debug, Error, PartialEq)]
enum ColorParseError {
    #[error("Invalid character: {0}")]
    InvalidChar(char)
}

impl Color {
    fn from_char(c: char) -> Result<Option<Color>, ColorParseError> {
        match c {
            'r' => Ok(Some(Color::Red)),
            'o' => Ok(Some(Color::Orange)),
            'y' => Ok(Some(Color::Yellow)),
            'g' => Ok(Some(Color::Green)),
            'b' => Ok(Some(Color::Blue)),
            'v' => Ok(Some(Color::Violet)),
            '?' => Ok(None),
            _ => Err(ColorParseError::InvalidChar(c))
        }
    }
}

#[derive(Debug, Error, PartialEq)]
enum BarCodeParseError {
    #[error(transparent)]
    ColorParseError(#[from] ColorParseError),
}

impl FromStr for BarCode {
    type Err = BarCodeParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let colors = s.chars()
            .map(|c| Color::from_char(c))
            .collect::<Result<Vec<Option<Color>>, ColorParseError>>()?;

        Ok(Self { colors })
    }
}

impl BarCode {
    fn get_shortest_instructions_length(&self) -> usize {
        // for each length of instructions, starting from the shortest
        // check if the barcode repeats a pattern at this length
        // do this by checking if each nth character is the same
        (1..self.colors.len()).filter(|length| {
            (0..*length).all(|offset| {
                self.colors
                    .iter()
                    .skip(offset)
                    .step_by(*length)
                    .flatten()
                    .collect::<Vec<_>>()
                    .windows(2)
                    .all(|window| window[0] == window[1])
            })
        })
            .next()
            // we don't need to check that self.colors.len() is valid, we know it is
            .unwrap_or(self.colors.len())
    }
}

pub fn part1(input: &str) -> anyhow::Result<usize> {
    let mut total_instruction_count = 0;
    for line in input.lines() {
        let barcode = line.parse::<BarCode>()?;
        total_instruction_count += barcode.get_shortest_instructions_length();
    }
    Ok(total_instruction_count)
}

pub fn part2(input: &str) -> anyhow::Result<usize> {
    let very_long_input = input.lines().collect::<String>();
    let barcode = very_long_input.parse::<BarCode>()?;
    let total_instruction_count = barcode.get_shortest_instructions_length();
    Ok(total_instruction_count)
}

#[cfg(test)]
mod tests {
    use super::*;
    mod part1 {
        use super::*;

        #[test]
        fn can_parse_barcode() -> anyhow::Result<()> {
            let input = "roygbv?";
            let barcode = input.parse::<BarCode>()?;
            assert_eq!(barcode.colors, vec![
                Some(Color::Red),
                Some(Color::Orange),
                Some(Color::Yellow),
                Some(Color::Green),
                Some(Color::Blue),
                Some(Color::Violet),
                None
            ]);

            Ok(())
        }

        #[test]
        fn can_detect_invalid_barcode() -> anyhow::Result<()> {
            let input = "invalid barcode?";
            let barcode = input.parse::<BarCode>();
            assert_eq!(barcode, Err(BarCodeParseError::ColorParseError(ColorParseError::InvalidChar('i'))));
            Ok(())
        }

        #[test]
        fn test1() -> anyhow::Result<()> {
            let input = "rgbrgbrgbr";
            let barcode = input.parse::<BarCode>()?;
            assert_eq!(barcode.get_shortest_instructions_length(), 3);
            Ok(())
        }

        #[test]
        fn test2() -> anyhow::Result<()> {
            let input = "?rv";
            let barcode = input.parse::<BarCode>()?;
            assert_eq!(barcode.get_shortest_instructions_length(), 2);
            Ok(())
        }

        #[test]
        fn test3() -> anyhow::Result<()> {
            let input = "o??v???y";
            let barcode = input.parse::<BarCode>()?;
            assert_eq!(barcode.get_shortest_instructions_length(), 5);
            Ok(())
        }

        #[test]
        fn test4() -> anyhow::Result<()> {
            let input = "??bg?v??";
            let barcode = input.parse::<BarCode>()?;
            assert_eq!(barcode.get_shortest_instructions_length(), 4);
            Ok(())
        }

        #[test]
        fn test5() -> anyhow::Result<()> {
            let input = "??b?????";
            let barcode = input.parse::<BarCode>()?;
            assert_eq!(barcode.get_shortest_instructions_length(), 1);
            Ok(())
        }

        #[test]
        fn test6() -> anyhow::Result<()> {
            let input = "???";
            let barcode = input.parse::<BarCode>()?;
            assert_eq!(barcode.get_shortest_instructions_length(), 1);
            Ok(())
        }
    }
}