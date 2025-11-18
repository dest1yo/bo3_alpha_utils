use crate::decompressor::decompress_file;
use crate::prelude::*;

mod decompressor;
mod prelude;
mod structs;
mod tests;
mod utils;

// TODO: Use results instead of unwraps and panics
fn main() {
    utils::set_cwd_to_exe_dir().unwrap();

    let mut args = env::args();

    if args.len() < 2 {
        eprintln!("Make sure to provide at least one file or directory path as an argument!");
    } else {
        // Ignore first argument (program name)
        let _ = args.next();

        for (_, arg) in args.enumerate() {
            let path = Path::new(&arg);

            if path.is_file() {
                decompress_file(&arg);
            } else if path.is_dir() {
                println!(
                    "Decompressing all files in directory `{}`...",
                    path.display()
                );

                let entries = WalkDir::new(path)
                    .into_iter()
                    .filter_map(|result| result.ok())
                    .filter(|entry| {
                        entry.file_type().is_file()
                            && entry.path().extension().is_some_and(|ext| ext == "ff")
                    })
                    .collect::<Vec<_>>();

                for entry in entries {
                    let entry_path = entry.path();

                    if entry_path.is_file() {
                        decompress_file(&entry_path);
                    }
                }
            } else {
                eprintln!("Path `{}` does not exist!", path.display());
            }
        }
    }

    println!("Done! Press any key to exit...");
    let _ = io::stdin().read(&mut [0u8]).unwrap();
}
