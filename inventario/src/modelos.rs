#[derive(Debug)]
pub struct Producto {
    pub id: u32,
    pub nombre: String,
    pub precio: f64,
}

impl Producto {
    pub fn new(id: u32, nombre: &str, precio: f64) -> Self {
        Self {
            id,
            nombre: nombre.to_string(),
            precio,
        }
    }
}