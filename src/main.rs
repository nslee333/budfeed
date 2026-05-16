use std::fs::{self, File};

use clap::Parser;

fn main() {
    let result = calculate();

}

#[derive(Parser, Debug)]
struct Args {
    // Dollars & cents
    #[arg(short)]
    input: f64
}


fn calculate() -> Result<(), Err> {
    let args = Args::parse();

    let input = args.input;

    Ok(())
}

fn file_io() -> Result<f64, Err> {

    match File::create_new("/var/lib/feed.txt") {
        Ok(_) => todo!(),
        Err(_) => {
            let mut file = file::open("/var/lib/feed.txt")?;
        },
    }

    // create or read the file, latest value is fine.

    // read the file 

    // /var/lib/feed.txt
    
    Ok(0.0)
}