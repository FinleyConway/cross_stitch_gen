use std::collections::{HashMap, HashSet};
use std::str;

#[derive(PartialEq, Eq, Hash, Debug)]
pub struct HexColour(pub u32);

impl HexColour {
    fn distance(&self, other: &HexColour) -> u32 {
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

#[derive(Debug)]
pub struct DMC {
    id: String,
    name: String,
}

impl DMC {
    pub fn id(&self) -> &str {
        return &self.id;
    }

    pub fn name(&self) -> &str {
        return &self.name;
    }
}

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
        let mut rdr = csv::Reader::from_path(dmc_path)?;
        let mut lookup = HashMap::new();

        for result in rdr.records() {
            let record = result?;
            let fields: Vec<&str> = record.iter().collect();

            if let [id, name, hex] = fields.as_slice() {
                let id: String = id.to_string();
                let name: String = name.to_string();
                let hex: u32 = u32::from_str_radix(hex.trim().trim_start_matches('#'), 16)?;

                lookup.insert(HexColour(hex), DMC { id, name });
            }
        }

        let mut rdr = csv::Reader::from_path(owned_path)?;
        let mut owned = HashSet::new();

        for result in rdr.records() {
            let record = result?;
            let fields: Vec<&str> = record.iter().collect();

            if let [id] = fields.as_slice() {
                let id: String = id.to_string();

                owned.insert(id);
            }
        }

        return Ok(Self { lookup, owned });
    }

    pub fn owns(&self, dmc_id: &str) -> bool {
        return self.owned.contains(dmc_id);
    }

    pub fn best_match(&self, target: &HexColour) -> Option<&DMC> {
        let owned = self
            .lookup
            .iter()
            .filter(|(_, dmc)| self.owns(&dmc.id))
            .min_by_key(|(hex, _)| hex.distance(target))
            .filter(|(hex, _)| hex.distance(target) <= Self::MAX_DISTANCE)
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
}
