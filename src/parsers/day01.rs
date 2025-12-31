use crate::parsers::CsvParser;

pub struct Day01Parser;

impl CsvParser for Day01Parser {
    fn parse_record(records: Vec<csv::StringRecord>) -> anyhow::Result<T> {
    }
}