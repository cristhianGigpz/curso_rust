struct Usuario {
    nombre: String,
    edad: u8,
    activo: bool,
}

struct Producto {
    nombre: String,
    precio: f64,
    stock: u32,
}

struct Punto(i32, i32);
struct Color(u8, u8, u8);

struct Administrador;

struct Rectangulo {
    ancho: f64,
    alto: f64,
}

impl Rectangulo {
    fn area(&self) -> f64 {
        self.ancho * self.alto
    }

    fn perimetro(&self) -> f64 {
        2.0 * (self.ancho + self.alto)
    }
}

struct Contador {
    valor: i32,
}

impl Contador {
    fn incrementar(&mut self) {
        self.valor += 1;
    }

    fn mostrar(&self) {
        println!("Valor: {}", self.valor);
    }
}

fn main() {
    let usuario = Usuario {
        nombre: String::from("Carlos"),
        edad: 25,
        activo: true,
    };

    println!("Nombre: {}", usuario.nombre);
    println!("Edad: {}", usuario.edad);
    println!("Activo: {}", usuario.activo);

    let mut producto = Producto {
        nombre: String::from("Laptop"),
        precio: 2500.0,
        stock: 10,
    };

    producto.precio = 2300.0;
    producto.stock -= 2;

    println!("Producto: {}", producto.nombre);
    println!("Precio: {}", producto.precio);
    println!("Stock: {}", producto.stock);

    let usuario = crear_usuario(String::from("Ana"), 25);

    println!("{} - {}", usuario.nombre, usuario.edad);

    ///////////////////////Tipos de Structs//////////////////////
    println!("--------------------------------------------");
    
    let usuario1 = Usuario {
        nombre: String::from("Carlos"),
        edad: 25,
        activo: true,
    };

    let usuario2 = Usuario {
        nombre: String::from("Ana"),
        ..usuario1
    };

    println!("Nombre: {}", usuario2.nombre);
    println!("Edad: {}", usuario2.edad);
    println!("Activo: {}", usuario2.activo);

    //////////////Tuple Structs//////////////////////////
    println!("--------------------------------------------");
    let punto = Punto(10, 20);
    let color = Color(255, 100, 50);

    println!("X: {}, Y: {}", punto.0, punto.1);
    println!("RGB: {}, {}, {}", color.0, color.1, color.2);
    
    /////////////////Unit-Like Structs//////////////////////////
    let _admin = Administrador;

    ///////////////////Métodos con impl/////////////////////////
    println!("--------------------------------------------");
    let rectangulo = Rectangulo {
        ancho: 10.0,
        alto: 5.0,
    };

    println!("Área: {}", rectangulo.area());
    println!("Perímetro: {}", rectangulo.perimetro());

    ////////////////////////////////////////////////////
    println!("--------------------------------------------");
    let mut contador = Contador { valor: 0 };

    contador.incrementar();
    contador.incrementar();
    contador.mostrar();

}

fn crear_usuario(nombre: String, edad: u8) -> Usuario {
    Usuario {
        nombre,
        edad,
        activo: true,
    }
}
