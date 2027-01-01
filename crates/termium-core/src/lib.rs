#![cfg_attr(not(feature = "std"), no_std)]

pub const TINY_RAM_LIMIT: usize = 24 * 1024;
pub const MAX_ARGS: usize = 8;
pub const MAX_TOKEN: usize = 48;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParseError {
    TooManyArguments,
    TokenTooLong,
    EmptyCommand,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandLine {
    args: heapless::Vec<heapless::String<MAX_TOKEN>, MAX_ARGS>,
}

impl CommandLine {
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        let mut args = heapless::Vec::new();
        for word in input.split_ascii_whitespace() {
            if word.is_empty() {
                continue;
            }
            let mut token = heapless::String::new();
            token.push_str(word).map_err(|_| ParseError::TokenTooLong)?;
            args.push(token).map_err(|_| ParseError::TooManyArguments)?;
        }
        if args.is_empty() {
            return Err(ParseError::EmptyCommand);
        }
        Ok(Self { args })
    }

    pub fn command(&self) -> &str {
        self.args[0].as_str()
    }

    pub fn arg(&self, index: usize) -> Option<&str> {
        self.args.get(index).map(|s| s.as_str())
    }

    pub fn len(&self) -> usize {
        self.args.len()
    }

    pub fn is_empty(&self) -> bool {
        self.args.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_without_heap() {
        let cmd = CommandLine::parse("beep 440 250").unwrap();
        assert_eq!(cmd.command(), "beep");
        assert_eq!(cmd.arg(1), Some("440"));
        assert_eq!(cmd.len(), 3);
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(CommandLine::parse("  "), Err(ParseError::EmptyCommand));
    }
}
