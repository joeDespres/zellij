use kdl::KdlDocument;
use std::{env, fs};

fn main() {
    let file_path: String = env::args().nth(1).expect("No file provided");
    let file_string = fs::read_to_string(file_path).expect("Could not read file");

    match file_string.parse::<KdlDocument>() {
        Ok(mut doc) => {
            KdlDocument::fmt(&mut doc);
            print!("{}", doc)
        }
        Err(e) => {
            print!("Error parsing KDL: {}", e);
        }
    }
}
