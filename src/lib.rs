use std::collections::BTreeMap;
use std::io::Read;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ColumnProfile {
    pub name: String,
    pub non_empty: usize,
    pub missing: usize,
    pub types: BTreeMap<String, usize>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Profile {
    pub rows: usize,
    pub columns: Vec<ColumnProfile>,
}

pub fn profile<R: Read>(input: R) -> Result<Profile, csv::Error> {
    let mut reader = csv::ReaderBuilder::new().from_reader(input);
    let headers = reader.headers()?.clone();
    let mut result = Profile {
        rows: 0,
        columns: headers
            .iter()
            .map(|name| ColumnProfile {
                name: name.to_owned(),
                ..ColumnProfile::default()
            })
            .collect(),
    };

    for record in reader.records() {
        let record = record?;
        result.rows += 1;
        for (index, column) in result.columns.iter_mut().enumerate() {
            let value = record.get(index).unwrap_or_default().trim();
            if value.is_empty() {
                column.missing += 1;
                continue;
            }

            column.non_empty += 1;
            *column.types.entry(classify(value).to_owned()).or_default() += 1;
        }
    }

    Ok(result)
}

fn classify(value: &str) -> &'static str {
    if value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("false") {
        "boolean"
    } else if value.parse::<i64>().is_ok() {
        "integer"
    } else if value.parse::<f64>().is_ok() {
        "number"
    } else {
        "text"
    }
}
