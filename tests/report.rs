use grade_report::record::parse_all;

const DATA: &str = "\
alice,math,90
bob,math,72
alice,physics,85
bob,physics,x
carol,math,100
dave,physics,101
bob,chem,64
eve,math";

#[test]
fn parse_data() {
    let (records, errors) = parse_all(DATA);
    assert_eq!(records.len(), 5);
    assert_eq!(errors.len(), 3);
}
