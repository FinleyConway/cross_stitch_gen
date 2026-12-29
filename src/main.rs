mod chart_renderer;
mod dmc_lookup;
mod stitch_gen;

use dmc_lookup::{DMC, DMCLookup};
use imageproc::image;
use std::{error::Error, path::Path};
use std::{fs, io};
use stitch_gen::{KeyPosition, StitchGen};

const OWNED_THREADS: &str = "dmc_threads/owned_threads.csv";
const DMC_THREADS: &str = "dmc_threads/dmc_threads.csv";
const IN_IMAGES: &str = "in_images";
const OUT_IMAGES: &str = "out_images";

fn read_images(dir: &Path, cb: &mut dyn FnMut(&Path)) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();

        if path.is_dir() {
            read_images(&path, cb)?;
        } else {
            cb(&path);
        }
    }

    return Ok(());
}

fn convert(path: &Path, lookup: &DMCLookup) -> Result<(), Box<dyn Error>> {
    let name = path.file_name().ok_or("no file name")?;
    let image = image::open(path)?;
    let out = Path::new(OUT_IMAGES).join(name).with_extension("png");

    StitchGen::create(&image, lookup).save(out)?;

    return Ok(());
}

fn run() -> Result<(), Box<dyn Error>> {
    println!("Loading thread colours...");
    let lookup = DMCLookup::load(OWNED_THREADS, DMC_THREADS)
        .map_err(|e| format!("Couldn't load the thread lists: {e}"))?;

    fs::create_dir_all(OUT_IMAGES)
        .map_err(|e| format!("Couldn't create the '{OUT_IMAGES}' folder: {e}"))?;

    let (mut done, mut failed) = (0, Vec::new());

    read_images(Path::new(IN_IMAGES), &mut |path| {
        println!("Working on {}...", path.display());

        match convert(path, &lookup) {
            Ok(()) => {
                done += 1;
                println!("  Done");
            }
            Err(e) => {
                println!("  Couldn't convert this one ({e})");
                failed.push(path.display().to_string());
            }
        }
    })
    .map_err(|e| format!("Couldn't read the '{IN_IMAGES}' folder: {e}"))?;

    if done == 0 && failed.is_empty() {
        println!("\nNo pictures found. Put some in '{IN_IMAGES}' and run this again.");
        return Ok(());
    }

    println!("\nFinished: {done} chart(s) saved in '{OUT_IMAGES}'.");

    if !failed.is_empty() {
        println!("These files couldn't be converted:");

        for file in &failed {
            println!("  - {file}");
        }
    }

    return Ok(());
}

fn main() {
    if let Err(e) = run() {
        println!("\nSomething went wrong. {e}");
    }

    // stops the window closing before the messages can be read
    println!("\nPress Enter to close.");
    let _ = std::io::stdin().read_line(&mut String::new());
}
