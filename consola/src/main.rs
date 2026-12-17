mod menu;
use std::io::{self, Write};

use menu::menu;

fn leer_texto(mensaje: &str) -> String {
    let mut entrada = String::new();

    print!("{}", mensaje);
    io::stdout().flush().expect("Error de salida");

    io::stdin()
        .read_line(&mut entrada)
        .expect("Error de lectura");

    entrada.trim().to_string()
}

fn leer_numero(mensaje: &str) -> i32 {
    loop {
        let entrada = leer_texto(mensaje);

        match entrada.parse::<i32>() {
            Ok(numero) => return numero,
            Err(_) => println!("Número inválido"),
        }
    }
}

fn limpiar_consola() {
    print!("\x1B[2J\x1B[H");
}

fn main() {
    // print!("Hola ");
    // print!("Mundo");
    // print!(" Gigpz");

    // println!("\nBienvenido a Rust");
    // println!("Aprendiendo programación");
    // eprintln!("Error: No se puede encontrar el archivo especificado"); 
    
    /////////////////////////////////////////////////////////
    // let mut nombre = String::new();

    // println!("Ingresa tu nombre:");

    // io::stdin()
    //     .read_line(&mut nombre)
    //     .expect("Error al leer la entrada");

    // println!("Hola, {}", nombre.trim());
    // /////////////////////////////////////////////////////////

    // let mut entrada = String::new();

    // println!("Ingresa tu edad:");

    // io::stdin()
    //     .read_line(&mut entrada)
    //     .expect("Error de lectura");

    // let edad: u8 = entrada.trim().parse::<u8>()
    //     .expect("Debes ingresar un número válido");

    // println!("Tu edad es: {}", edad);

    // ////////////////////////////////////////////////////////
    // let mut entrada = String::new();

    // println!("Ingresa un número entero:");

    // io::stdin()
    //     .read_line(&mut entrada)
    //     .expect("Error de lectura");

    // match entrada.trim().parse::<i32>() {
    //     Ok(numero) => {
    //         println!("Número ingresado: {}", numero);
    //     }
    //     Err(_) => {
    //         println!("Debes ingresar un número válido");
    //     }
    // }
    // println!("Fin del programa");

    ////////////////////////////////////////////////////////
    // let numero = loop {
    //     let mut entrada = String::new();

    //     println!("Ingresa un número positivo:");

    //     io::stdin()
    //         .read_line(&mut entrada)
    //         .expect("Error de lectura");

    //     match entrada.trim().parse::<i32>() {
    //         Ok(n) if n > 0 => break n,
    //         _ => println!("Número inválido. Intenta nuevamente."),
    //     }
    // };

    // println!("Número aceptado: {}", numero);
    //////////////////////////////////////////////////////////

    // let mut nombre = String::new();

    // print!("Ingresa tu nombre: ");
    // io::stdout().flush().expect("Error de salida");

    // io::stdin()
    //     .read_line(&mut nombre)
    //     .expect("Error de lectura");

    // println!("Bienvenido, {}", nombre.trim());

    /////////////////////////////////////////////////////////
    // let nombre = leer_texto("Nombre: ");
    // let edad = leer_numero("Edad: ");

    // println!("{} tiene {} años", nombre, edad);
    ////////////////////////////////////////////////////////
    limpiar_consola();
    menu();

}
