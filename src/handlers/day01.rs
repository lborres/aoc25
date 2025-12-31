use tracing::debug;

use crate::{handlers::Handler, reader::reader::{CsvInputReader, InputReader}};

pub struct Day01Handler;

impl Handler for Day01Handler {
    fn process(input: String, part: Option<u8>) -> anyhow::Result<()> {
        let input_reader = CsvInputReader;
        let records = input_reader.read_csv(input);
        debug!("Records Read: {:?}", records);

        Ok(())
    }
}