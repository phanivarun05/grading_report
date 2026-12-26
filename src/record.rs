use crate::errors::ParseError;

#[derive(Debug)]
pub struct Record {
    name: String,
    subject: String,
    score: u32,
}

impl Record {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn subject(&self) -> &str {
        &self.subject
    }

    pub fn score(&self) -> u32 {
        self.score
    }
}

/// Parses a single `name,subject,score` CSV line into a [`Record`].
///
/// # Errors
///
/// Returns [`ParseError::BadFieldCount`] if the line does not have 3 comma-separated
/// fields, [`ParseError::Score`] if the score is not a valid `u32`, or
/// [`ParseError::ScoreTooHigh`] if the score is greater than `100`.
///
/// # Examples
///
/// ```
/// use grade_report::record::parse_line;
///
/// # fn main() -> Result<(), grade_report::errors::ParseError> {
/// let rec = parse_line("alice,math,90")?;
/// assert_eq!(rec.name(), "alice");
/// assert_eq!(rec.subject(), "math");
/// assert_eq!(rec.score(), 90);
/// # Ok(())
/// # }
/// ```
pub fn parse_line(line: &str) -> Result<Record, ParseError> {
    let record: Vec<&str> = line.split(',').map(str::trim).collect();
    let [name, subject, raw_score] = record.as_slice() else {
        return Err(ParseError::BadFieldCount(record.len()));
    };
    let score = raw_score.parse::<u32>()?;
    if score > 100 {
        return Err(ParseError::ScoreTooHigh(score));
    }

    Ok(Record {
        name: (*name).to_string(),
        subject: (*subject).to_string(),
        score,
    })
}

pub fn parse_all(text: &str) -> (Vec<Record>, Vec<(usize, ParseError)>) {
    let mut records = Vec::new();
    let mut errors = Vec::new();

    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        match parse_line(line) {
            Ok(rec) => records.push(rec),
            Err(err) => errors.push((line_no, err)),
        }
    }
    (records, errors)
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    #[test]
    fn valid_line_boundary_scores() {
        let cases = [
            ("alice,math,90", "alice", "math", 90),
            ("bob,chem,0", "bob", "chem", 0),
            ("carol,physics,100", "carol", "physics", 100),
        ];

        for (line, expected_name, expected_subject, expected_score) in cases {
            match parse_line(line) {
                Ok(rec) => {
                    assert_eq!(rec.name(), expected_name);
                    assert_eq!(rec.subject(), expected_subject);
                    assert_eq!(rec.score(), expected_score);
                }
                Err(err) => panic!("expected Ok for {line:?}, got Err({err})"),
            }
        }
    }

    #[test]
    fn score_too_high() {
        let result = parse_line("phani,love,143");
        assert_matches!(
            result,
            Err(ParseError::ScoreTooHigh(143)),
            "expected Err(ScoreTooHigh(143)), got {result:?}"
        );
    }

    #[test]
    fn bad_field_count() {
        let result = parse_line("alice,match");
        assert_matches!(
            result,
            Err(ParseError::BadFieldCount(2)),
            "expected Err(BadFieldCount(2)), got {result:?}"
        );
    }

    #[test]
    fn score_error() {
        let result = parse_line("alice,match,x");
        assert_matches!(
            result,
            Err(ParseError::Score(_)),
            "expected Err(Score(_)), got {result:?}"
        );
    }
}
