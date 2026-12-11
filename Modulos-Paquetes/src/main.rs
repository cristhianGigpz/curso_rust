mod matematicas {
    pub fn sumar(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn restar(a: i32, b: i32) -> i32 {
        a - b
    }
    
    pub fn multiplicar(a: i32, b: i32) -> i32 {
        a * b
    }
}

mod usuario {
    fn validar(nombre: &str) -> bool {
        !nombre.trim().is_empty()
    }

    pub fn registrar(nombre: &str) {
        if validar(nombre) {
            println!("Usuario registrado: {}", nombre);
        } else {
            println!("Nombre inválido");
        }
    }
}

use matematicas::{sumar as suma, multiplicar};
//use matematicas::multiplicar;
//use matematicas::*;

fn main() {
    usuario::registrar("Alice");
    usuario::registrar("");
    //usuario::validar("Carlos"); // Error de compilación
    println!("{}", matematicas::restar(10, 5));
    println!("{}", suma(10, 5));
    println!("{}", multiplicar(10, 5));
    
}
