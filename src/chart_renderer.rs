use crate::{DMC, KeyPosition};
use ab_glyph::FontRef;
use imageproc::image::{Rgb, RgbImage};
use imageproc::{drawing, rect::Rect};
use std::collections::HashSet;

struct LegendEntry<'a> {
    thread: &'a DMC,
    label: String,
}

pub struct ChartRenderer {
    font: FontRef<'static>,
}

impl ChartRenderer {
    const CELL: u32 = 20;
    const ROW: u32 = 24;
    const PAD: u32 = 10;
    const FONT_SIZE: f32 = 16.0;
    const BLACK: Rgb<u8> = Rgb([0, 0, 0]);
    const WHITE: Rgb<u8> = Rgb([255, 255, 255]);

    pub fn new() -> Self {
        let font = FontRef::try_from_slice(include_bytes!("../fonts/dejavu-sans.extralight.ttf"))
            .expect("invalid font");

        return Self { font };
    }

    pub fn render(&self, keys: &[KeyPosition], width: u32, height: u32) -> RgbImage {
        // get all the unique threads used for this stitch
        let legend = self.build_legend(keys);

        // get the overall size of the image to generate
        let grid_w = width * Self::CELL + 1;
        let grid_h = height * Self::CELL + 1;
        let legend_w = legend
            .iter()
            .map(|e| {
                let text_w = drawing::text_size(Self::FONT_SIZE, &self.font, &e.label).0;
                Self::PAD * 3 + Self::CELL + text_w
            })
            .max()
            .unwrap_or(0);
        let legend_h = Self::PAD * 2 + legend.len() as u32 * Self::ROW;

        // create and modify the chart
        let mut chart = RgbImage::from_pixel(grid_w.max(legend_w), grid_h + legend_h, Self::WHITE);

        self.draw_cells(&mut chart, keys, width);
        self.draw_grid_lines(&mut chart, width, height);
        self.draw_legend(&mut chart, &legend, grid_h + Self::PAD);

        return chart;
    }

    fn build_legend<'a>(&self, keys: &'a [KeyPosition]) -> Vec<LegendEntry<'a>> {
        let mut seen = HashSet::new();

        return keys
            .iter()
            .filter_map(|k| Some((k.symbol()?, k.thread()?)))
            .filter(|(symbol, _)| seen.insert(*symbol))
            .map(|(symbol, thread)| LegendEntry {
                thread,
                label: format!("{symbol}  DMC {}  {}", thread.id(), thread.name()),
            })
            .collect();
    }

    fn draw_cells(&self, chart: &mut RgbImage, keys: &[KeyPosition], width: u32) {
        for (i, key) in keys.iter().enumerate() {
            let (Some(symbol), Some(thread)) = (key.symbol(), key.thread()) else {
                continue;
            };

            let x = (i as u32 % width) * Self::CELL;
            let y = (i as u32 / width) * Self::CELL;
            let rgb = thread.rgb();

            self.draw_tile(chart, x, y, rgb);
            self.draw_text(
                chart,
                Self::text_colour(rgb),
                x + 4,
                y + 2,
                &symbol.to_string(),
            );
        }
    }

    fn draw_grid_lines(&self, chart: &mut RgbImage, width: u32, height: u32) {
        let right = (width * Self::CELL) as f32;
        let bottom = (height * Self::CELL) as f32;

        for col in 0..=width {
            let x = (col * Self::CELL) as f32;

            drawing::draw_line_segment_mut(chart, (x, 0.0), (x, bottom), Self::BLACK);
        }

        for row in 0..=height {
            let y = (row * Self::CELL) as f32;

            drawing::draw_line_segment_mut(chart, (0.0, y), (right, y), Self::BLACK);
        }
    }

    fn draw_legend(&self, chart: &mut RgbImage, legend: &[LegendEntry], top: u32) {
        for (i, entry) in legend.iter().enumerate() {
            let y = top + i as u32 * Self::ROW;
            let text_x = Self::PAD * 2 + Self::CELL;

            self.draw_tile(chart, Self::PAD, y, entry.thread.rgb());
            self.draw_text(chart, Self::BLACK, text_x, y + 2, &entry.label);
        }
    }

    fn draw_text(&self, chart: &mut RgbImage, colour: Rgb<u8>, x: u32, y: u32, text: &str) {
        let (x, y) = (x as i32, y as i32);

        drawing::draw_text_mut(chart, colour, x, y, Self::FONT_SIZE, &self.font, text);
    }

    fn draw_tile(&self, chart: &mut RgbImage, x: u32, y: u32, rgb: [u8; 3]) {
        let rect = Rect::at(x as i32, y as i32).of_size(Self::CELL, Self::CELL);

        drawing::draw_filled_rect_mut(chart, rect, Rgb(rgb));
    }

    fn text_colour([r, g, b]: [u8; 3]) -> Rgb<u8> {
        let brightness = (299 * r as u32 + 587 * g as u32 + 114 * b as u32) / 1000;

        // just so text can be seen on dark tiles and vice versa
        if brightness < 128 {
            return Self::WHITE;
        } else {
            return Self::BLACK;
        }
    }
}
