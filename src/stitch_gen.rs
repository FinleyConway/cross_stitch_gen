use crate::{
    chart_renderer::ChartRenderer,
    dmc_lookup::{DMC, DMCLookup, HexColour},
};
use imageproc::image::{DynamicImage, GenericImageView, RgbImage};

#[derive(Debug, Default, Clone)]
pub struct KeyPosition<'a> {
    symbol: Option<char>,
    thread: Option<&'a DMC>,
}

impl<'a> KeyPosition<'a> {
    pub fn symbol(&self) -> Option<char> {
        return self.symbol;
    }

    pub fn thread(&self) -> Option<&'a DMC> {
        return self.thread;
    }
}

pub struct StitchGen;

impl StitchGen {
    const SYMBOLS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+*#@%&=?";

    pub fn create<'a>(image: &DynamicImage, lookup: &'a DMCLookup) -> RgbImage {
        let keys = Self::map_pixel_to_keys(image, lookup);
        let chart = ChartRenderer::new();

        return chart.render(&keys, image.width(), image.height());
    }

    pub fn map_pixel_to_keys<'a>(
        image: &DynamicImage,
        lookup: &'a DMCLookup,
    ) -> Vec<KeyPosition<'a>> {
        let mut symbols: Vec<&str> = Vec::new();

        return image
            .pixels()
            .map(|(_, _, pixel)| {
                let [r, g, b, a] = pixel.0;

                // transparent pixels get no thread
                let thread = if a == 0 {
                    None
                }
                // get colour and try to find the best match
                else {
                    let colour = HexColour(u32::from_be_bytes([0, r, g, b]));
                    lookup.best_match(&colour, None)
                };

                // assign a symbol to this thread
                let symbol = thread.and_then(|t| {
                    // get index from stitch id
                    let index = match symbols.iter().position(|&id| id == t.id()) {
                        Some(i) => i,
                        None => {
                            // create and provide index if symbol doesnt exist
                            symbols.push(&t.id());
                            symbols.len() - 1
                        }
                    };

                    Self::SYMBOLS.chars().nth(index)
                });

                KeyPosition { symbol, thread }
            })
            .collect();
    }
}
