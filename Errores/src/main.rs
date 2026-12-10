use std::num::ParseIntError;
use std::fs;
use std::io::ErrorKind;

#[derive(Debug)]
enum ErrorRegistro {
    NombreVacio,
    EdadInvalida,
}

#[derive(Debug)]
enum ErrorBancario {
    MontoInvalido,
    SaldoInsuficiente,
}

struct Cuenta {
    saldo: i64,
}

impl Cuenta {
    fn new(saldo: i64) -> Self {
        Self { saldo }
    }

    fn retirar(&mut self, monto: i64) -> Result<i64, ErrorBancario> {
        if monto <= 0 {
            return Err(ErrorBancario::MontoInvalido);
        }

        if monto > self.saldo {
            return Err(ErrorBancario::SaldoInsuficiente);
        }

        self.saldo -= monto;

        Ok(self.saldo)
    }

    fn depositar(&mut self, monto: i64) -> Result<i64, ErrorBancario> {
        if monto <= 0 {
            return Err(ErrorBancario::MontoInvalido);
        }

        self.saldo += monto;

        Ok(self.saldo)
    }
}

fn main() {
    // let edad = -5;

    // if edad < 0 {
    //     panic!("La edad no puede ser negativa");
    // }

    // println!("Edad: {}", edad);
    ////////////////////////////////////
    //let numeros = vec![10, 20, 30];

    //println!("{}", numeros[5]); // Panic
    /////////////////////////////////////////
    // enum Result<T, E> {
    //  Ok(T),
    //  Err(E),
    // }
     match dividir(10.0, 0.0) {
        Ok(resultado) => println!("Resultado: {}", resultado),
        Err(error) => println!("Error: {}", error),
    }
    //println!("Programa finalizado correctamente");

    ////////////////////////////////////////////////
    // enum Option<T> {
    //    Some(T),
    //     None,
    // }
    match buscar_producto(5) {
        Some(producto) => println!("Producto: {}", producto),
        None => println!("Producto no encontrado"),
    }
    
    ////////////////////Método unwrap()///////////////////////////////
    let texto = "150";

    let numero: i32 = texto.parse().unwrap();

    println!("Número: {}", numero);
    //let numero: i32 = "Hola".parse().unwrap(); // Panic
    
    ////////////////////////Método expect()////////////////////////////////
    // let texto = "abc";

    // let numero: i32 = texto
    //     .parse()
    //     .expect("Se esperaba un número entero válido");

    // println!("{}", numero);

    ///////////////unwrap_or()/////////////////////////
    let texto = "abc";
    let numero: i32 = texto.parse().unwrap_or(0);

    let nombre: Option<&str> = None;
    let usuario = nombre.unwrap_or("Invitado");

    println!("Número: {}", numero);
    println!("Usuario: {}", usuario);

    // Método-------------		Descripción-------------------------
    // unwrap()			Extrae el valor o genera un panic
    // expect(mensaje)			Extrae el valor o genera un panic personalizado
    // unwrap_or(valor)		Devuelve un valor alternativo
    // unwrap_or_else(funcion)		Calcula un valor alternativo cuando es necesario
    // unwrap_or_default()		Devuelve el valor predeterminado del tipo
    // is_ok()				Comprueba si un Result es exitoso
    // is_err()			Comprueba si un Result contiene un error
    // is_some()			Comprueba si un Option contiene un valor
    // is_none()			Comprueba si un Option está vacío

    ////////////////////////////////////////////////////////
    println!("{:?}", convertir("10"));

    println!("{:?}", convertir2("10"));
    println!("{:?}", convertir2("abc"));

    ////////////////////////////////////////////////////////
    println!("--------------------------------------");
    // match fs::read_to_string("datos.txt") {
    //     Ok(contenido) => {
    //         println!("Contenido: {}", contenido);
    //     }
    //     Err(error) => {
    //         println!("Error al leer el archivo: {}", error);
    //     }
    // }
    ///////////////////////////////////////////////
    match fs::read_to_string("datos.txt") {
        Ok(contenido) => println!("{}", contenido),

        Err(error) => match error.kind() {
            ErrorKind::NotFound => {
                println!("El archivo no existe");
            }
            ErrorKind::PermissionDenied => {
                println!("Permiso denegado");
            }
            _ => {
                println!("Error inesperado: {}", error);
            }
        },
    }
    ///////////////////////////////////////////
    println!("--------------------------------------");
    match registrar("Carlos", 18) {
        Ok(()) => println!("Registro exitoso"),
        Err(ErrorRegistro::NombreVacio) => {
            println!("El nombre es obligatorio");
        }
        Err(ErrorRegistro::EdadInvalida) => {
            println!("Debes ser mayor de edad");
        }
    }

    ///////////////////////////////////////////
    println!("--------------------------------------");
    let mut cuenta = Cuenta::new(1000);

    let retiros = [300, 900, -50, 200];

    for monto in retiros {
        match cuenta.retirar(monto) {
            Ok(saldo) => {
                println!("Retiro: {} - Saldo: {}", monto, saldo);
            }
            Err(ErrorBancario::MontoInvalido) => {
                println!("Error: monto inválido");
            }
            Err(ErrorBancario::SaldoInsuficiente) => {
                println!("Error: saldo insuficiente");
            }
        }
    }

    match cuenta.depositar(500) {
        Ok(saldo) => {
            println!("Depósito exitoso - Saldo: {}", saldo);
        }
        Err(ErrorBancario::MontoInvalido) => {
            println!("Error: monto inválido");
        }
        _ => {} // Ignora cualquier otro caso (como SaldoInsuficiente)
	
    }
    
    // match cuenta.depositar(500) {
    //     Ok(saldo) => println!("Depósito exitoso - Saldo: {}", saldo),
    //     Err(error) => println!("Error al depositar: {:?}", error),
    // }
    // if let Ok(saldo) = cuenta.depositar(500) {
    //     println!("Depósito exitoso - Saldo: {}", saldo);
    // } else {
    //     println!("Error: monto inválido");
    // }

}

fn registrar(nombre: &str, edad: i32) -> Result<(), ErrorRegistro> {
    if nombre.trim().is_empty() {
        return Err(ErrorRegistro::NombreVacio);
    }

    if edad < 18 {
        return Err(ErrorRegistro::EdadInvalida);
    }

    Ok(())
}


fn convertir(texto: &str) -> Result<i32, ParseIntError> {
    let numero = match texto.parse::<i32>() {
        Ok(valor) => valor,
        Err(error) => return Err(error),
    };

    Ok(numero * 2)
}

fn convertir2(texto: &str) -> Result<i32, ParseIntError> {
    let numero = texto.parse::<i32>()?;

    Ok(numero * 2)
}


fn dividir(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("No se puede dividir entre cero"))
    } else {
        Ok(a / b)
    }
}

fn buscar_producto(id: u32) -> Option<String> {
    if id == 1 {
        Some(String::from("Laptop"))
    } else {
        None
    }
}