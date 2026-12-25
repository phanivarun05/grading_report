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
