use std::fmt;

#[derive(Debug)]
pub enum ParseError {
    BadFieldCount(usize),
    Score(std::num::ParseIntError),
    ScoreTooHigh(u32),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::BadFieldCount(count) => write!(f, "expected 3 fields, got {count}"),
            ParseError::Score(e) => write!(f, "invalid score: {e}"),
            ParseError::ScoreTooHigh(score) => write!(f, "score can't exceed 100, got {score}"),
        }
    }
}

impl std::error::Error for ParseError {}

impl From<std::num::ParseIntError> for ParseError {
    fn from(value: std::num::ParseIntError) -> Self {
        ParseError::Score(value)
    }
}
