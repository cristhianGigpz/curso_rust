#[derive(Debug, Clone)]
pub struct Producto {
    pub id: u32,
    pub nombre: String,
    pub precio: f64,
    pub stock: u32,
}

impl Producto {
    pub fn new(
        id: u32,
        nombre: String,
        precio: f64,
        stock: u32,
    ) -> Self {
        Self {
            id,
            nombre,
            precio,
            stock,
        }
    }

    pub fn mostrar(&self) {
        println!(
            "ID: {} | {} | S/ {:.2} | Stock: {}",
            self.id,
            self.nombre,
            self.precio,
            self.stock
        );
    }
}
