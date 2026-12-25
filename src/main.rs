mod chart_renderer;
mod dmc_lookup;
mod stitch_gen;

use dmc_lookup::{DMC, DMCLookup};
use imageproc::image;
use stitch_gen::{KeyPosition, StitchGen};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = "/var/home/finley/Desktop/Duck.png";
    let image = image::open(&path)?;

    let lookup = DMCLookup::load(
        "/var/home/finley/Projects/Git/cross_stitch_gen/colours.csv",
        "/var/home/finley/Projects/Git/cross_stitch_gen/dmc_lookup.csv",
    )?;

    let stitch_chart = StitchGen::create(&image, &lookup);

    stitch_chart.save("chart.png")?;

    return Ok(());
}
