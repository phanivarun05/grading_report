use crate::record::Record;
use std::collections::BTreeMap;

pub fn average_by_subject(records: &[Record]) -> BTreeMap<String, f64> {
    records
        .iter()
        .fold(BTreeMap::<String, (u64, usize)>::new(), |mut acc, rec| {
            let entry = acc.entry(rec.subject().to_string()).or_insert((0, 0));
            entry.0 += u64::from(rec.score());
            entry.1 += 1;
            acc
        })
        .into_iter()
        .map(|(subject, (sum, count))| (subject, sum as f64 / count as f64))
        .collect()
}

pub fn top_students(records: &[Record], n: usize) -> Vec<(String, u32)> {
    let mut totals: Vec<(String, u32)> = records
        .iter()
        .fold(BTreeMap::<String, u32>::new(), |mut acc, rec| {
            *acc.entry(rec.name().to_string()).or_insert(0) += rec.score();
            acc
        })
        .into_iter()
        .collect();
    totals.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    totals.truncate(n);
    totals
}

/*Rust's lifetime elision rules only guess the output lifetime automatically when
there is a single input reference (or `&self` / `&mut self`). Because this
function takes two input references (`records` and `subject`), the compiler
refuses to guess which one the returned `Option<&Record>` borrows from.
Attaching `'a` to both `records` and the return type tells Rust that the
returned `&Record` borrows directly from `records` (not from `subject`), so
subject` can even be dropped right after the call as long as `records` stays alive.*/
pub fn best_in_subject<'a>(records: &'a [Record], subject: &str) -> Option<&'a Record> {
    records
        .iter()
        .filter(|rec| rec.subject() == subject)
        .max_by_key(|rec| rec.score())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::parse_all;

    fn sample_records() -> Vec<Record> {
        let input = "\
        carol,math,90
        alice,math,60
        alice,physics,30
        bob,chem,75";
        let (records, errors) = parse_all(input);
        assert!(errors.is_empty(), "unexpected parse errors: {errors:?}");
        records
    }

    #[test]
    fn avg_by_sbj() {
        let records = sample_records();
        let averages = average_by_subject(&records);
        let tolerance = 1e-9;

        assert_eq!(averages.len(), 3);

        let expected = [
            ("chem", 75.0_f64),
            ("math", 75.0_f64),
            ("physics", 30.0_f64),
        ];

        for (subject, want) in expected {
            match averages.get(subject) {
                Some(&got) => assert!(
                    (got - want).abs() < tolerance,
                    "{subject}: expected {want}, got {got}"
                ),
                None => panic!("missing subject: {subject}"),
            }
        }
    }

    #[test]
    fn top_students_tie_break() {
        let records = sample_records();

        let top = top_students(&records, 3);

        assert_eq!(
            top,
            vec![
                (String::from("alice"), 90),
                (String::from("carol"), 90),
                (String::from("bob"), 75),
            ]
        );
    }
}
