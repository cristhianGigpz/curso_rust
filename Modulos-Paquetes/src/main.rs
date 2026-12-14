mod matematicas;
mod operaciones;

mod servicios {
    fn conectar() {
        println!("Conexión establecida");
    }

    pub mod usuarios {
        pub fn saludar() {
            println!("Hola, usuario");
        }
        pub fn registrar() {
            super::conectar();
            self::saludar();
            println!("Usuario registrado");
        }
    }
}



mod modelos {
    #[derive(Debug)]
    pub enum Estado {
        Activo,
        Inactivo,
        Suspendido,
    }

    pub struct Usuario {
        pub nombre: String,
        edad: u8,
    }

    impl Usuario {
        pub fn new(nombre: String, edad: u8) -> Self {
            Self { nombre, edad }
        }

        pub fn obtener_edad(&self) -> u8 {
            self.edad
        }
    }
}

mod servicios2 {
    mod autenticacion {
        pub fn login() {
            println!("Sesión iniciada");
        }
    }

    pub use autenticacion::login;
}


// mod matematicas {
//     pub fn sumar(a: i32, b: i32) -> i32 {
//         a + b
//     }

//     pub fn restar(a: i32, b: i32) -> i32 {
//         a - b
//     }
    
//     pub fn multiplicar(a: i32, b: i32) -> i32 {
//         a * b
//     }
// }

// mod usuario {
//     fn validar(nombre: &str) -> bool {
//         !nombre.trim().is_empty()
//     }

//     pub fn registrar(nombre: &str) {
//         if validar(nombre) {
//             println!("Usuario registrado: {}", nombre);
//         } else {
//             println!("Nombre inválido");
//         }
//     }
// }

//use matematicas::{sumar as suma, multiplicar};
//use matematicas::multiplicar;
//use matematicas::*;

use matematicas::{multiplicar};

use operaciones::aritmetica::sumar;
use operaciones::geometria::area_cuadrado;
use modelos::{Usuario, Estado};

fn main() {
    // usuario::registrar("Alice");
    // usuario::registrar("");
    // //usuario::validar("Carlos"); // Error de compilación
    // println!("{}", matematicas::restar(10, 5));
    // println!("{}", suma(10, 5));
    // println!("{}", multiplicar(10, 5));

    //println!("Suma: {}", sumar(10, 5));
    println!("Multiplicación: {}", multiplicar(10, 5));

    println!("Suma: {}", sumar(10, 5));
    println!("Área: {}", area_cuadrado(4.0));
    
    crate::servicios::usuarios::registrar();

    let usuario = Usuario::new(String::from("Carlos"), 25);
    let estado = Estado::Activo;

    println!("Nombre: {}", usuario.nombre);
    println!("Edad: {}", usuario.obtener_edad());
    println!("Estado: {:?}", estado);

    // println!("{}", usuario.edad); // Error
    servicios2::login();
    
    
}
