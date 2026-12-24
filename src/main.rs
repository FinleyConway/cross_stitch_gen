mod dmc_lookup;
mod stitch_gen;

use dmc_lookup::DMCLookup;
use stitch_gen::{StitchGen, KeyPosition};
use imageproc::image;
use imageproc::image::{Rgb, RgbImage};
use imageproc::drawing;

const CELL: u32 = 20;

fn draw_chart(grid: &[KeyPosition], width: u32, height: u32) -> RgbImage {
    let font = FontRef::try_from_slice(include_bytes!("../DejaVuSans.ttf"))
        .expect("invalid font");

    let (w, h) = (width * CELL + 1, height * CELL + 1);
    let mut chart = RgbImage::from_pixel(w, h, Rgb([255, 255, 255]));

    for (i, key) in grid.iter().enumerate() {
        if let Some(symbol) = key.symbol {
            let x = (i as u32 % width) * CELL;
            let y = (i as u32 / width) * CELL;
            drawing::draw_text_mut(
                &mut chart,
                Rgb([0, 0, 0]),
                x as i32 + 4,
                y as i32 + 2,
                16.0,
                &font,
                &symbol.to_string(),
            );
        }
    }

    // grid lines, darker every 10 stitches
    let shade = |n: u32| if n % 10 == 0 { Rgb([0, 0, 0]) } else { Rgb([180, 180, 180]) };

    for col in 0..=width {
        let x = (col * CELL) as f32;
        draw_line_segment_mut(&mut chart, (x, 0.0), (x, h as f32 - 1.0), shade(col));
    }
    for row in 0..=height {
        let y = (row * CELL) as f32;
        draw_line_segment_mut(&mut chart, (0.0, y), (w as f32 - 1.0, y), shade(row));
    }

    chart
}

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
