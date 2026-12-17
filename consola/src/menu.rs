use std::io::{self, Write};

pub fn menu(){
     loop {
        println!("\n=== MENÚ PRINCIPAL ===");
        println!("1. Saludar");
        println!("2. Mostrar información");
        println!("3. Salir");
        print!("Selecciona una opción: ");
        io::stdout().flush().expect("Error de salida");

        let mut opcion = String::new();

        let bytes = io::stdin()
            .read_line(&mut opcion)
            .expect("Error de lectura");

        if bytes == 0 {
            break;
        }

        match opcion.trim() {
            "1" => println!("¡Hola, bienvenido!"),
            "2" => println!("Aplicación desarrollada en Rust"),
            "3" => {
                println!("Hasta pronto");
                break;
            }
            _ => println!("Opción inválida"),
        }
    }
}