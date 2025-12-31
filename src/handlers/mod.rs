pub mod day01;

pub trait Handler {
    fn process(input: String, part: Option<u8>) -> anyhow::Result<()>;
}