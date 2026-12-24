use crate::dmc_lookup::{DMC, DMCLookup, HexColour};
use image::{DynamicImage, GenericImageView};

#[derive(Debug, Default, Clone)]
pub struct KeyPosition<'a> {
    thread: Option<&'a DMC>,
}

pub struct StitchGen;

impl StitchGen {
    pub fn create<'a>(image: &DynamicImage, lookup: &'a DMCLookup) -> Vec<KeyPosition<'a>> {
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
                    lookup.best_match(&colour)
                };

                KeyPosition { thread }
            })
            .collect();
    }
}
