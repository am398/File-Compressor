use flate2::Compression;
use flate2::write::GzEncoder;
use std::env;
use std::fs::File;
use std::io::{BufReader, copy};
use std::time::{Instant, Duration};
use std::error::Error;

/// A specialized Result type to make function signatures cleaner.
type MyResult<T> = Result<T, Box<dyn Error>>;

fn main() {
    // 1. Setup and Argument Parsing
    let args: Vec<String> = env::args().collect();

    if let Err(e) = run(&args) {
        eprintln!("Application Error: {}", e);
        std::process::exit(1);
    }
}

fn run(args: &[String]) -> MyResult<()> {
    // 2. Validate Inputs
    if args.len() != 3 {
        return Err("Invalid arguments. Usage: <source_file> <target_file>".into());
    }

    let source_path = &args[1];
    let target_path = &args[2];

    // 3. Open Files and Initialize Encoder
    // We use '?' to return the error immediately if a file can't be opened/created.
    let mut input_file = BufReader::new(File::open(source_path)?);
    let output_file = File::create(target_path)?;
    
    let mut encoder = GzEncoder::new(output_file, Compression::default());

    println!("Compressing [{}] to [{}]...", source_path, target_path);

    // 4. Perform Compression and Time it
    let start_time = Instant::now();
    let bytes_copied = copy(&mut input_file, &mut encoder)?;
    let duration = start_time.elapsed();

    // 5. Report Statistics
    report_stats(source_path, target_path, bytes_copied, duration)?;

    Ok(())
}

fn report_stats(source: &str, target: &str, bytes: u64, duration: Duration) -> MyResult<()> {
    let source_metadata = std::fs::metadata(source)?;
    let target_metadata = std::fs::metadata(target)?;

    println!("-------------------------------------------");
    println!("SUCCESS: Compression complete.");
    println!("Source Size:   {} bytes", source_metadata.len());
    println!("Target Size:   {} bytes", target_metadata.len());
    println!("Bytes Copied:  {}", bytes);
    println!("Time Elapsed:  {:.2?}", duration);
    println!("-------------------------------------------");

    Ok(())
}