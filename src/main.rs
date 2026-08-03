mod scanner;
mod analyzer;
mod output;

use std::env;
use std::path::Path;

fn main(){
    let args: Vec<String> = env::args().collect();
    commands(args);
}

fn commands(args: Vec<String>){
    match args.get(1) {
        Some(cmd) if cmd == "--help" => {output::help()}

        Some(cmd) if cmd == "--version" => {output::version();}

        Some(cmd) if cmd == "--scan" => {
            match args.get(2) {
                Some(path) => {
                    let files = scanner::scan(Path::new(path));
                    let result = analyzer::analyze(files);
                    output::display(result);
                }

                _ => {
                    output::error("No path provided for scan command");
                }
            }
        }

        _ => {output::error("Unknown command. Type '--help' for information.");}
    }
}
