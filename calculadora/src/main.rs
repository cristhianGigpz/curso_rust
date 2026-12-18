use std::io::{self, Write};

fn leer_texto(mensaje: &str) -> String {
    let mut entrada = String::new();

    print!("{}", mensaje);
    io::stdout().flush().expect("Error de salida");

    let bytes = io::stdin()
        .read_line(&mut entrada)
        .expect("Error de lectura");

    if bytes == 0 {
        std::process::exit(0);
    }

    entrada.trim().to_string()
}

fn leer_numero(mensaje: &str) -> f64 {
    loop {
        match leer_texto(mensaje).parse::<f64>() {
            Ok(numero) if numero.is_finite() => return numero,
            _ => println!("Número inválido"),
        }
    }
}

fn calcular(a: f64, b: f64, opcion: &str) -> Result<f64, String> {
    match opcion {
        "1" => Ok(a + b),
        "2" => Ok(a - b),
        "3" => Ok(a * b),
        "4" if b != 0.0 => Ok(a / b),
        "4" => Err(String::from("No se puede dividir entre cero")),
        "5" => Ok(a.powf(b)),
        "6" => Ok(a.sqrt()),
        _ => Err(String::from("Operación inválida")),
    }
}

fn mostrar_menu() {
    println!("\n=== CALCULADORA ===");
    println!("1. Sumar");
    println!("2. Restar");
    println!("3. Multiplicar");
    println!("4. Dividir");
    println!("5. Potencia");
    println!("6. Raíz cuadrada");
    println!("7. Salir");
}

fn main() {
    loop {
        mostrar_menu();

        let opcion = leer_texto("Selecciona una opción: ");

        match opcion.as_str() {
            "1" | "2" | "3" | "4" | "5" => {
                let a = leer_numero("Primer número: ");
                let b = leer_numero("Segundo número: ");

                match calcular(a, b, &opcion) {
                    Ok(resultado) => {
                        println!("Resultado: {}", resultado);
                    }
                    Err(error) => {
                        println!("Error: {}", error);
                    }
                }
            }
            "6" => {
                let a = leer_numero("Número: ");

                match calcular(a, 0.0, &opcion) {
                    Ok(resultado) => {
                        println!("Resultado: {}", resultado);
                    }
                    Err(error) => {
                        println!("Error: {}", error);
                    }
                }
            }
            "7" => {
                println!("Programa finalizado");
                break;
            }
            _ => println!("Opción inválida"),
        }
    }
}
