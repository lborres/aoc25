use csv::StringRecord;

pub mod day01;

pub trait CsvParser<T> {
    fn parse_record(records: Vec<StringRecord>) -> anyhow::Result<T>;
}
