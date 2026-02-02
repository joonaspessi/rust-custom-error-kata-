use crate::csv::{CsvData, read_csv};

mod csv;
fn main() {
    let csv_data: CsvData<i32> = read_csv("input.csv").unwrap();
    println!("{:?}", csv_data);
}
