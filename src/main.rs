mod dmc_lookup;
mod stitch_gen;

use dmc_lookup::DMCLookup;
use stitch_gen::StitchGen;

use imageproc::image;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = "/var/home/finley/Desktop/Duck.png";
    let image = image::open(&path)?;

    let lookup = DMCLookup::load(
        "/var/home/finley/Projects/Git/cross_stitch_gen/colours.csv",
        "/var/home/finley/Projects/Git/cross_stitch_gen/dmc_lookup.csv",
    )?;

    let keys = StitchGen::create(&image, &lookup);

    for key in keys {
        println!("{key:?}");
    }

    return Ok(());
}
