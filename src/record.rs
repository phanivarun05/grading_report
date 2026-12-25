use crate::errors::ParseError;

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
