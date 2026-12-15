use crate::modelos::Producto;
use crate::validaciones::{validar_nombre, validar_precio};

pub struct Inventario {
    productos: Vec<Producto>,
}

impl Inventario {
    pub fn new() -> Self {
        Self {
            productos: Vec::new(),
        }
    }

    pub fn agregar(&mut self, producto: Producto) {
        if validar_nombre(&producto.nombre) && validar_precio(producto.precio) {
            self.productos.push(producto);
        }else{
            println!("Producto inválido: {:?}", producto);
        }
    }

    pub fn buscar(&self, id: u32) -> Option<&Producto> {
        for producto in &self.productos {
            if producto.id == id {
                return Some(producto);
            }
        }

        None
    }

    pub fn listar(&self) {
        for producto in &self.productos {
            println!(
                "{} - {} - S/ {:.2}",
                producto.id,
                producto.nombre,
                producto.precio
            );
        }
    }
}
