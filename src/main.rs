use std::{env, fs::File};
use toy_pay_engine::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <csv_file>", args[0]);
        std::process::exit(1);
    }

    let filepath = &args[1];
    let file = File::open(filepath)?;
    let mut reader = csv::Reader::from_reader(file);

    let mut engine = ToyPayEngine::new();

    for result in reader.deserialize() {
        match result {
            Ok(record) => {
                engine.process_record(record);
            }
            Err(e) => {
                eprintln!("Error parsing CSV: {}", e);
            }
        }
    }

    engine.output()?;

    Ok(())
}
