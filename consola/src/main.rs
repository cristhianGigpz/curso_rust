use std::io;

fn main() {
    print!("Hola ");
    print!("Mundo");
    print!(" Gigpz");

    println!("\nBienvenido a Rust");
    println!("Aprendiendo programación");
    eprintln!("Error: No se puede encontrar el archivo especificado"); 
    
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
    let numero = loop {
        let mut entrada = String::new();

        println!("Ingresa un número positivo:");

        io::stdin()
            .read_line(&mut entrada)
            .expect("Error de lectura");

        match entrada.trim().parse::<i32>() {
            Ok(n) if n > 0 => break n,
            _ => println!("Número inválido. Intenta nuevamente."),
        }
    };

    println!("Número aceptado: {}", numero);
}
