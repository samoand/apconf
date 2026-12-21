//! Prints, as JSON, what the profile directories given hold:
//! `dump '<template params as JSON>' <dir>...`.

use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let params = args.next().unwrap_or_else(|| "{}".to_string());
    let params: serde_json::Value =
        serde_json::from_str(&params).expect("template params as JSON");
    let dirs: Vec<PathBuf> = args.map(PathBuf::from).collect();
    match apconf::process_yaml_dirs(&dirs, &params) {
        Ok(all) => println!("{}", serde_json::Value::Object(all)),
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
