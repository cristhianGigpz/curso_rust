use std::io::{self, Write};

pub fn leer_texto(mensaje: &str) -> String {
    let mut entrada = String::new();

    print!("{}", mensaje);

    io::stdout()
        .flush()
        .expect("Error de salida");

    let bytes = io::stdin()
        .read_line(&mut entrada)
        .expect("Error de lectura");

    if bytes == 0 {
        std::process::exit(0);
    }

    entrada.trim().to_string()
}

pub fn leer_entero(mensaje: &str) -> u32 {
    loop {
        let entrada = leer_texto(mensaje);

        match entrada.parse::<u32>() {
            Ok(numero) => return numero,
            Err(_) => println!("Ingresa un entero válido"),
        }
    }
}

pub fn leer_decimal(mensaje: &str) -> f64 {
    loop {
        let entrada = leer_texto(mensaje);

        match entrada.parse::<f64>() {
            Ok(numero) if numero.is_finite() && numero > 0.0 => {
                return numero;
            }

            _ => println!("Ingresa un precio válido"),
        }
    }
}

pub fn mostrar_menu() {
    println!("\n=== SISTEMA DE INVENTARIO ===");
    println!("1. Registrar producto");
    println!("2. Listar productos");
    println!("3. Buscar producto");
    println!("4. Buscar producto por nombre");
    println!("5. Calcular el valor total del inventario");
    println!("6. Listar productos sin stock");
    println!("7. Ordenar productos por precio");
    println!("8. Actualizar producto");
    println!("9. Eliminar producto");
    println!("10. Crear copia de seguridad");
    println!("11. Salir");
}