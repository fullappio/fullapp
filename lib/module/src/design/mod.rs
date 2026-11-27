pub mod model;
pub mod resolve;
pub mod theme;

#[derive(Debug, Clone)]
pub struct DesignFrame {
    pub document: String,
    pub frame: u64,
    pub sizes: Vec<Option<[f32; 2]>>,
}
