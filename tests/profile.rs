use csv_peek::profile;
use std::io::Cursor;

#[test]
fn counts_missing_values_and_inferred_types() {
    let input = Cursor::new("name,age,active\nAda,37,true\nGrace,,false\nLee,4.5,\n");
    let report = profile(input).expect("valid CSV");

    assert_eq!(report.rows, 3);
    assert_eq!(report.columns[0].name, "name");
    assert_eq!(report.columns[0].types["text"], 3);
    assert_eq!(report.columns[1].missing, 1);
    assert_eq!(report.columns[1].types["integer"], 1);
    assert_eq!(report.columns[1].types["number"], 1);
    assert_eq!(report.columns[2].types["boolean"], 2);
}

#[test]
fn parses_quoted_commas_as_one_field() {
    let report = profile(Cursor::new("note,count\n\"one, two\",2\n")).expect("valid CSV");

    assert_eq!(report.rows, 1);
    assert_eq!(report.columns.len(), 2);
    assert_eq!(report.columns[0].types["text"], 1);
}

#[test]
fn reports_inconsistent_row_width() {
    let error = profile(Cursor::new("a,b\n1,2\n3\n")).expect_err("ragged CSV should fail");

    assert!(error.to_string().contains("record"));
}
