use std::{collections::VecDeque, str::FromStr};
pub use thiserror::Error;
#[derive(Debug, PartialEq, Clone)]
pub enum Command {
    Publish(String),
    Retrieve,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    MissingNewline,
    UnknownCommand,
    MissingPayload,
    UnexpectedPayload,
}

pub fn parse(input: &str) -> Result<Command, ParseError> {
    // YOUR CODE STARTS HERE
    if !input.ends_with('\n') {
        return Err(ParseError::MissingNewline);
    }
    let input = input.strip_suffix('\n').unwrap();
    let mut parts = input.splitn(2, ' ');
    let cmd = parts.next().unwrap();
    let payload = parts.next();
    
    match cmd {
        "PUBLISH" => {
            let payload = payload.ok_or(ParseError::MissingPayload)?;
            Ok(Command::Publish(payload.to_string()))
        }
        "RETRIEVE" => {
            if payload.is_some() {
                Err(ParseError::UnexpectedPayload)
            } else {
                Ok(Command::Retrieve)
            }
        }
        _ => Err(ParseError::UnknownCommand),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publish_works() {
        let result = parse("PUBLISH hello\n");
        assert_eq!(result, Ok(Command::Publish("hello".to_string())));
    }
}