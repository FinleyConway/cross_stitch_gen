use super::dmc::DMC;
use super::hex_colour::HexColour;
use std::collections::{HashMap, HashSet};
use std::str;

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),

    #[error("invalid hex: {0}")]
    Hex(#[from] std::num::ParseIntError),
}

pub struct DMCLookup {
    lookup: HashMap<HexColour, DMC>,
    owned: HashSet<String>,
}

impl DMCLookup {
    const MAX_DISTANCE: u32 = 38 * 38; // 38 units apart

    pub fn load(owned_path: &str, dmc_path: &str) -> Result<Self, LoadError> {
        return Ok(Self {
            lookup: Self::create_dmc_lookup(dmc_path)?,
            owned: Self::create_owned_lookup(owned_path)?,
        });
    }

    pub fn owns(&self, dmc_id: &str) -> bool {
        return self.owned.contains(dmc_id);
    }

    pub fn best_match(&self, target: &HexColour, max_distance: Option<u32>) -> Option<&DMC> {
        let owned = self
            .lookup
            .iter()
            .filter(|(_, dmc)| self.owns(&dmc.id))
            .min_by_key(|(hex, _)| hex.distance(target))
            .filter(|(hex, _)| hex.distance(target) <= max_distance.unwrap_or(Self::MAX_DISTANCE))
            .map(|(_, dmc)| dmc);

        return owned.or_else(|| self.closest(target));
    }

    fn closest(&self, target: &HexColour) -> Option<&DMC> {
        return self
            .lookup
            .iter()
            .min_by_key(|(hex, _)| hex.distance(&target))
            .map(|(_, dmc)| dmc);
    }

    fn create_dmc_lookup(path: &str) -> Result<HashMap<HexColour, DMC>, LoadError> {
        let mut rdr = csv::Reader::from_path(path)?;
        let mut lookup = HashMap::new();

        for result in rdr.records() {
            let record = result?;
            let fields: Vec<&str> = record.iter().collect();

            if let [id, name, hex] = fields.as_slice() {
                let id: String = id.to_string();
                let name: String = name.to_string();
                let hex: u32 = u32::from_str_radix(hex.trim().trim_start_matches('#'), 16)?;
                let [_, r, g, b] = hex.to_be_bytes();

                lookup.insert(
                    HexColour(hex),
                    DMC {
                        id,
                        name,
                        rgb: [r, g, b],
                    },
                );
            }
        }

        return Ok(lookup);
    }

    fn create_owned_lookup(path: &str) -> Result<HashSet<String>, LoadError> {
        let mut rdr = csv::Reader::from_path(path)?;
        let mut owned = HashSet::new();

        for result in rdr.records() {
            let record = result?;
            let fields: Vec<&str> = record.iter().collect();

            if let [id] = fields.as_slice() {
                let id: String = id.to_string();

                owned.insert(id);
            }
        }

        return Ok(owned);
    }
}
