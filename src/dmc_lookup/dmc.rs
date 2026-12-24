#[derive(Debug)]
pub struct DMC {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) rgb: [u8; 3],
}

impl DMC {
    pub fn id(&self) -> &str {
        return &self.id;
    }

    pub fn name(&self) -> &str {
        return &self.name;
    }

    pub fn rgb(&self) -> [u8; 3] {
        return self.rgb;
    }
}
