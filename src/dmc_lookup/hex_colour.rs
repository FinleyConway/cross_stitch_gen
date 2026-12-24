#[derive(PartialEq, Eq, Hash, Debug)]
pub struct HexColour(pub u32);

impl HexColour {
    pub fn distance(&self, other: &HexColour) -> u32 {
        // get hex bytes
        let a = self.0.to_be_bytes();
        let b = other.0.to_be_bytes();

        return a
            .iter()
            .zip(b)
            .map(|(&x, y)| (x.abs_diff(y) as u32).pow(2))
            .sum();
    }
}