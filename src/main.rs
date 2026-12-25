mod errors;
mod record;
mod stats;

use record::parse_all;
use stats::{average_by_subject, best_in_subject, top_students};

const DATA: &str = "\
alice,math,90
bob,math,72
alice,physics,85
bob,physics,x
carol,math,100
dave,physics,101
bob,chem,64
eve,math";

fn main() {
    let (records, parse_errors) = parse_all(DATA);

    for (line_no, err) in &parse_errors {
        eprintln!("line {line_no}: {err}");
    }

    println!("Subject averages:");
    for (subject, avg) in average_by_subject(&records) {
        println!("  {subject}: {avg:.1}");
    }

    println!("Top 3 students:");
    for (name, total) in top_students(&records, 3) {
        println!("  {name}: {total}");
    }

    match best_in_subject(&records, "math") {
        Some(rec) => println!(
            "Best in math: {} ({}, {})",
            rec.name(),
            rec.subject(),
            rec.score()
        ),
        None => println!("Best in math: none"),
    }
}
