use crate::modelos::Producto;
use crate::persistencia;
use crate::consola::{
    leer_texto,
};

pub struct Inventario {
    productos: Vec<Producto>,
}

impl Inventario {
    pub fn new() -> Result<Self, String> {
        let productos = persistencia::cargar()
            .map_err(|error| error.to_string())?;

        Ok(Self { productos })
    }

    // Validar los datos de un producto
    fn validar(nombre: &str, precio: f64) -> Result<(), String> {
        if nombre.trim().is_empty() {
            return Err("El nombre es obligatorio".to_string());
        }

        if nombre.contains('|')
            || nombre.contains('\n')
            || nombre.contains('\r')
        {
            return Err("El nombre contiene caracteres inválidos".to_string());
        }

        if !precio.is_finite() || precio <= 0.0 {
            return Err("El precio debe ser mayor que cero".to_string());
        }

        Ok(())
    }

    // Guardar y actualizar los datos en memoria
    fn guardar_cambios(
        &mut self,
        productos: Vec<Producto>,
    ) -> Result<(), String> {
        persistencia::guardar(&productos)
            .map_err(|error| error.to_string())?;

        self.productos = productos;

        Ok(())
    }

    // CREATE
    pub fn agregar(
        &mut self,
        nombre: String,
        precio: f64,
        stock: u32,
    ) -> Result<(), String> {
        Self::validar(&nombre, precio)?;

        let id = self.productos
            .iter()
            .map(|producto| producto.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or("No hay más IDs disponibles")?;

        let producto = Producto::new(
            id, nombre, precio, stock
        );

        let mut productos = self.productos.clone();

        productos.push(producto);

        self.guardar_cambios(productos)
    }

    // READ: Listar
    pub fn listar(&self) {
        if self.productos.is_empty() {
            println!("No hay productos registrados");
            return;
        }

        for producto in &self.productos {
            producto.mostrar();
        }
    }

    // READ: Buscar
    pub fn buscar(&self, id: u32) -> Option<&Producto> {
        self.productos
            .iter()
            .find(|producto| producto.id == id)
    }

    pub fn buscar_nombre(&self, nombre: &str) -> Option<&Producto> {
        self.productos
            .iter()
            .find(|producto| producto.nombre == nombre)
    }

    pub fn calcular_total(&self) -> f64 {
        self.productos
            .iter()
            .map(|producto| producto.precio * producto.stock as f64)
            .sum()
    }

    pub fn listar_productos_sin_stock(&self) {
        let productos_sin_stock: Vec<&Producto> = self.productos
            .iter()
            .filter(|producto| producto.stock == 0)
            .collect();

        if productos_sin_stock.is_empty() {
            println!("Todos los productos tienen stock disponible");
            return;
        }

        println!("Productos sin stock:");
        for producto in productos_sin_stock {
            producto.mostrar();
        }
    }

    pub fn ordenar_productos_precio(&mut self) {
        self.productos.sort_by(|a, b| a.precio.total_cmp(&b.precio));
    }


    // UPDATE
    pub fn actualizar(
        &mut self,
        id: u32,
        nombre: String,
        precio: f64,
        stock: u32,
    ) -> Result<(), String> {
        Self::validar(&nombre, precio)?;

        let mut productos = self.productos.clone();
        //flecha (x => x.id) o 
        //expresiones lambda (lambda x: x.id).
        match productos.iter_mut().find(|p| p.id == id) {
            Some(producto) => {
                producto.nombre = nombre;
                producto.precio = precio;
                producto.stock = stock;
            }

            None => {
                return Err("Producto no encontrado".to_string());
            }
        }

        self.guardar_cambios(productos)
    }
    
    // DELETE
    pub fn eliminar(&mut self, id: u32) -> Result<(), String> {
        let mut productos = self.productos.clone();

        let posicion = productos
            .iter()
            .position(|producto| producto.id == id)
            .ok_or("Producto no encontrado")?;
        
        let confirmacion = leer_texto("¿Estás seguro de que quieres eliminar este producto? (s/n): ");
        if confirmacion != "s" {
            return Err("Operación cancelada".to_string());
        }

        productos.remove(posicion);

        self.guardar_cambios(productos)
    }

    pub fn crear_copia_seguridad(&self) -> Result<(), String> {
        persistencia::backup()
            .map_err(|error| error.to_string())
    }
}