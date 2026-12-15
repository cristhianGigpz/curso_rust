mod modelos;
mod servicios;
mod validaciones;

use modelos::Producto;
use servicios::Inventario;

fn main() {
    let mut inventario = Inventario::new();

    inventario.agregar(Producto::new(1, "Laptop", 2500.0));
    inventario.agregar(Producto::new(2, "Mouse", 50.0));
    inventario.agregar(Producto::new(3, "Teclado", 0.0));

    println!("=== Inventario ===");
    inventario.listar();

    println!("\n=== Buscar producto ===");

    match inventario.buscar(2) {
        Some(producto) => println!("{:?}", producto),
        None => println!("Producto no encontrado"),
    }
}
