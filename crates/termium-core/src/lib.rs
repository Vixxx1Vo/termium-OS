#![cfg_attr(not(feature = "std"), no_std)]

pub const TINY_RAM_LIMIT: usize = 24 * 1024;
pub const MAX_ARGS: usize = 8;
pub const MAX_TOKEN: usize = 48;
pub const MAX_SHELL_TOKENS: usize = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParseError {
    TooManyArguments,
    TokenTooLong,
    EmptyCommand,
    UnterminatedQuote,
    InvalidEscape,
    TooManyShellTokens,
    MissingRedirectTarget,
    DuplicateRedirect,
    EmptyPipelineSegment,
    BackgroundNotFinal,
    InvalidRedirectPosition,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandLine {
    args: heapless::Vec<heapless::String<MAX_TOKEN>, MAX_ARGS>,
}

impl CommandLine {
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        let mut args = heapless::Vec::new();
        for word in input.split_ascii_whitespace() {
            if word.is_empty() { continue; }
            let mut token = heapless::String::new();
            token.push_str(word).map_err(|_| ParseError::TokenTooLong)?;
            args.push(token).map_err(|_| ParseError::TooManyArguments)?;
        }
        if args.is_empty() { return Err(ParseError::EmptyCommand); }
        Ok(Self { args })
    }

    pub fn command(&self) -> &str { self.args[0].as_str() }
    pub fn arg(&self, index: usize) -> Option<&str> { self.args.get(index).map(|s| s.as_str()) }
    pub fn len(&self) -> usize { self.args.len() }
    pub fn is_empty(&self) -> bool { self.args.is_empty() }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ShellToken {
    Word(heapless::String<MAX_TOKEN>),
    Pipe,
    InputRedirect,
    OutputRedirect,
    Background,
}

/// Allocation-free lexer for a deliberately small shell grammar.
/// Expansion, globbing, command substitution and environment variables are not implemented.
pub fn lex_shell(input: &str) -> Result<heapless::Vec<ShellToken, MAX_SHELL_TOKENS>, ParseError> {
    let mut out = heapless::Vec::new();
    let mut word = heapless::String::<MAX_TOKEN>::new();
    let mut quote: Option<char> = None;
    let mut chars = input.chars().peekable();
    let mut started = false;

    while let Some(ch) = chars.next() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            } else if ch == '\\' && q == '"' {
                let escaped = chars.next().ok_or(ParseError::InvalidEscape)?;
                word.push(escaped).map_err(|_| ParseError::TokenTooLong)?;
            } else {
                word.push(ch).map_err(|_| ParseError::TokenTooLong)?;
            }
            started = true;
            continue;
        }

        match ch {
            '\'' | '"' => { quote = Some(ch); started = true; }
            '\\' => {
                let escaped = chars.next().ok_or(ParseError::InvalidEscape)?;
                word.push(escaped).map_err(|_| ParseError::TokenTooLong)?;
                started = true;
            }
            ' ' | '\t' | '\n' if started => {
                out.push(ShellToken::Word(core::mem::take(&mut word))).map_err(|_| ParseError::TooManyShellTokens)?;
                started = false;
            }
            ' ' | '\t' | '\n' => {}
            '|' | '<' | '>' | '&' => {
                if started {
                    out.push(ShellToken::Word(core::mem::take(&mut word))).map_err(|_| ParseError::TooManyShellTokens)?;
                    started = false;
                }
                let token = match ch {
                    '|' => ShellToken::Pipe,
                    '<' => ShellToken::InputRedirect,
                    '>' => ShellToken::OutputRedirect,
                    '&' => ShellToken::Background,
                    _ => unreachable!(),
                };
                out.push(token).map_err(|_| ParseError::TooManyShellTokens)?;
            }
            _ => {
                word.push(ch).map_err(|_| ParseError::TokenTooLong)?;
                started = true;
            }
        }
    }

    if quote.is_some() { return Err(ParseError::UnterminatedQuote); }
    if started {
        out.push(ShellToken::Word(word)).map_err(|_| ParseError::TooManyShellTokens)?;
    }
    if out.is_empty() { return Err(ParseError::EmptyCommand); }
    Ok(out)
}

pub const MAX_PIPE_COMMANDS: usize = 4;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SimpleCommand {
    pub args: heapless::Vec<heapless::String<MAX_TOKEN>, MAX_ARGS>,
    pub stdin: Option<heapless::String<MAX_TOKEN>>,
    pub stdout: Option<heapless::String<MAX_TOKEN>>,
}

impl SimpleCommand {
    pub fn program(&self) -> Option<&str> {
        self.args.first().map(|arg| arg.as_str())
    }

    pub fn arg(&self, index: usize) -> Option<&str> {
        self.args.get(index).map(|arg| arg.as_str())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pipeline {
    pub commands: heapless::Vec<SimpleCommand, MAX_PIPE_COMMANDS>,
    pub background: bool,
}

/// Parse lexer output into a bounded pipeline. This builds a plan only; execution is platform-specific.
pub fn parse_pipeline(tokens: &[ShellToken]) -> Result<Pipeline, ParseError> {
    let mut pipeline = Pipeline {
        commands: heapless::Vec::new(),
        background: false,
    };
    let mut command = SimpleCommand {
        args: heapless::Vec::new(),
        stdin: None,
        stdout: None,
    };
    let mut index = 0;

    while index < tokens.len() {
        match &tokens[index] {
            ShellToken::Word(word) => {
                let mut copy = heapless::String::new();
                copy.push_str(word).map_err(|_| ParseError::TokenTooLong)?;
                command.args.push(copy).map_err(|_| ParseError::TooManyArguments)?;
                index += 1;
            }
            ShellToken::InputRedirect | ShellToken::OutputRedirect => {
                let is_input = matches!(&tokens[index], ShellToken::InputRedirect);
                let target = tokens.get(index + 1).ok_or(ParseError::MissingRedirectTarget)?;
                let ShellToken::Word(target) = target else {
                    return Err(ParseError::MissingRedirectTarget);
                };
                let mut copy = heapless::String::new();
                copy.push_str(target).map_err(|_| ParseError::TokenTooLong)?;
                let slot = if is_input { &mut command.stdin } else { &mut command.stdout };
                if slot.is_some() {
                    return Err(ParseError::DuplicateRedirect);
                }
                *slot = Some(copy);
                index += 2;
            }
            ShellToken::Pipe => {
                if command.args.is_empty() {
                    return Err(ParseError::EmptyPipelineSegment);
                }
                if command.stdout.is_some() {
                    return Err(ParseError::InvalidRedirectPosition);
                }
                pipeline.commands.push(command).map_err(|_| ParseError::TooManyShellTokens)?;
                command = SimpleCommand {
                    args: heapless::Vec::new(),
                    stdin: None,
                    stdout: None,
                };
                index += 1;
            }
            ShellToken::Background => {
                if index + 1 != tokens.len() {
                    return Err(ParseError::BackgroundNotFinal);
                }
                pipeline.background = true;
                index += 1;
            }
        }
    }

    if command.args.is_empty() {
        return Err(ParseError::EmptyPipelineSegment);
    }
    if !pipeline.commands.is_empty() && command.stdin.is_some() {
        return Err(ParseError::InvalidRedirectPosition);
    }
    pipeline.commands.push(command).map_err(|_| ParseError::TooManyShellTokens)?;
    Ok(pipeline)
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

    #[test]
    fn lexes_pipes_and_redirections() {
        let tokens = lex_shell("cat < input | tfetch > output &").unwrap();
        assert_eq!(tokens.len(), 7);
        assert_eq!(tokens[1], ShellToken::InputRedirect);
        assert_eq!(tokens[3], ShellToken::Pipe);
        assert_eq!(tokens[5], ShellToken::OutputRedirect);
        assert_eq!(tokens[6], ShellToken::Background);
    }

    #[test]
    fn keeps_quoted_words_together() {
        let tokens = lex_shell("echo \"hello world\"").unwrap();
        assert_eq!(tokens[1], ShellToken::Word(heapless::String::try_from("hello world").unwrap()));
    }

    #[test]
    fn rejects_unterminated_quotes() {
        assert_eq!(lex_shell("echo 'oops"), Err(ParseError::UnterminatedQuote));
    }

    #[test]
    fn parses_bounded_pipeline_and_redirections() {
        let tokens = lex_shell("cat < input | tfetch > output &").unwrap();
        let pipeline = parse_pipeline(&tokens).unwrap();
        assert_eq!(pipeline.commands.len(), 2);
        assert_eq!(pipeline.commands[0].program(), Some("cat"));
        assert_eq!(pipeline.commands[0].stdin.as_deref(), Some("input"));
        assert_eq!(pipeline.commands[1].program(), Some("tfetch"));
        assert_eq!(pipeline.commands[1].stdout.as_deref(), Some("output"));
        assert!(pipeline.background);
    }

    #[test]
    fn rejects_background_operator_in_the_middle() {
        let tokens = lex_shell("sleep 1 & tfetch").unwrap();
        assert_eq!(parse_pipeline(&tokens), Err(ParseError::BackgroundNotFinal));
    }

    #[test]
    fn rejects_missing_redirect_target() {
        let tokens = lex_shell("cat > | tfetch").unwrap();
        assert_eq!(parse_pipeline(&tokens), Err(ParseError::MissingRedirectTarget));
    }

    #[test]
    fn rejects_redirects_on_wrong_pipeline_stage() {
        let input_redirect = lex_shell("cat | wc < input").unwrap();
        assert_eq!(parse_pipeline(&input_redirect), Err(ParseError::InvalidRedirectPosition));
        let output_redirect = lex_shell("cat > output | wc").unwrap();
        assert_eq!(parse_pipeline(&output_redirect), Err(ParseError::InvalidRedirectPosition));
    }
}
