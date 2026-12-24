mod dmc_lookup;
mod stitch_gen;

use dmc_lookup::DMCLookup;
// use image;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    //     let path = "/var/home/finley/Desktop/Top-Down_Retro_Interior/Duck.png";
    //
    //     let image = image::open(&path)?;

    let d = DMCLookup::load(
        "/var/home/finley/Projects/Git/cross_stitch_gen/colours.csv",
        "/var/home/finley/Projects/Git/cross_stitch_gen/dmc_lookup.csv",
    )?;

    
    
    return Ok(());
}
