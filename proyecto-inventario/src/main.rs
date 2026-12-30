// use std::fs::OpenOptions;
// use std::io::Write;
// use std::fs;
mod modelos;
mod servicios;
mod persistencia;
mod consola;

use servicios::Inventario;
use consola::{
    leer_texto,
    leer_entero,
    leer_decimal,
    mostrar_menu,
};

fn mostrar_resultado(resultado: Result<(), String>) {
    match resultado {
        Ok(()) => println!("Operación realizada correctamente"),
        Err(error) => println!("Error: {}", error),
    }
}

fn main() {
    println!("Proyecto de inventario!");
    let mut inventario = match Inventario::new() {
        Ok(inventario) => inventario,

        Err(error) => {
            eprintln!("Error al cargar inventario: {}", error);
            return;
        }
    };
    loop {
        mostrar_menu();

        let opcion = leer_texto("Selecciona una opción: ");

        match opcion.as_str() {
            "1" => {
                let nombre = leer_texto("Nombre: ");
                let precio = leer_decimal("Precio: ");
                let stock = leer_entero("Stock: ");

                mostrar_resultado(
                    inventario.agregar(nombre, precio, stock)
                );
            }

            "2" => {
                println!("\n=== PRODUCTOS ===");
                inventario.listar();
            }

            "3" => {
                let id = leer_entero("ID del producto: ");

                match inventario.buscar(id) {
                    Some(producto) => producto.mostrar(),
                    None => println!("Producto no encontrado"),
                }
            }
            

            "4" => {
                let nombre = leer_texto("Nombre del producto: ");

                match inventario.buscar_nombre(&nombre) {
                    Some(producto) => producto.mostrar(),
                    None => println!("Producto no encontrado"),
                }
            }

            "5" => {
                println!("El valor total del inventario es: {:.2}", inventario.calcular_total());
            }

            "6" => {
                inventario.listar_productos_sin_stock();
            }

            "7" => {
                inventario.ordenar_productos_precio();
                inventario.listar();
                println!("Productos ordenados por precio");
            }

            "8" => {
                let id = leer_entero("ID del producto: ");

                if inventario.buscar(id).is_none() {
                    println!("Producto no encontrado");
                    continue;
                }

                let nombre = leer_texto("Nuevo nombre: ");
                let precio = leer_decimal("Nuevo precio: ");
                let stock = leer_entero("Nuevo stock: ");

                mostrar_resultado(
                    inventario.actualizar(id, nombre, precio, stock)
                );
            }

            "9" => {
                let id = leer_entero("ID del producto: ");

                mostrar_resultado(inventario.eliminar(id));
            }
            
            "10" => {
                mostrar_resultado(inventario.crear_copia_seguridad());
            }

            "11" => {
                println!("Programa finalizado");
                break;
            }

            _ => println!("Opción inválida"),
        }
    }
    // match fs::write("datos.txt", "Aprendiendo Rust") {
    //     Ok(()) => println!("Archivo guardado"),
    //     Err(error) => println!("Error: {}", error),
    // }
    // match fs::read_to_string("datos.txt") {
    //     Ok(contenido) => println!("{}", contenido),
    //     Err(error) => println!("Error: {}", error),
    // }
}

// fn main() -> std::io::Result<()> {
//     let mut archivo = OpenOptions::new()
//         .create(true)
//         .append(true)
//         .open("datos.txt")?;

//     writeln!(archivo, "\nNuevo registro")?;

//     Ok(())
// }

// Método			Descripción------------------------
// fs::write()		Escribe o reemplaza el contenido
// fs::read_to_string()	Lee el contenido como texto
// fs::create_dir_all()	Crea directorios
// fs::remove_file()	Elimina un archivo
// fs::rename()		Renombra o mueve un archivo
// OpenOptions		Configura la apertura de archivos
// writeln!()		Escribe contenido con salto de línea
