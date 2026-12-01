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

struct Persona {
    nombre: String,
    edad: u8,
}

impl Persona {
    fn new(nombre: String, edad: u8) -> Self {
        Self {
            nombre,
            edad,
        }
    }

    fn saludar(&self) {
        println!("Hola, soy {}", self.nombre);
    }
}

#[derive(Debug)]
struct Producto2 {
    nombre: String,
    precio: f64,
}

struct CuentaBancaria {
    titular: String,
    saldo: i64,
}

impl CuentaBancaria {
    fn new(titular: String) -> Self {
        Self {
            titular,
            saldo: 0,
        }
    }

    fn depositar(&mut self, monto: i64) {
        if monto > 0 {
            self.saldo += monto;
        }
    }

    fn retirar(&mut self, monto: i64) {
        if monto > 0 && monto <= self.saldo {
            self.saldo -= monto;
        } else {
            println!("Monto inválido o saldo insuficiente");
        }
    }

    fn transferir(&mut self, monto: i64, cuenta_destino: &mut CuentaBancaria) {
        if monto > 0 && monto <= self.saldo {
            self.saldo -= monto;
            cuenta_destino.saldo += monto;
        } else {
            println!("Monto inválido o saldo insuficiente");
        }
    }

    fn consultar(&self) {
        println!("Titular: {}", self.titular);
        println!("Saldo: S/ {:.2}", self.saldo as f64);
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

    /////////////////////////////////////////////////////////
    println!("--------------------------------------------");
    let persona = Persona::new(String::from("Carlos"), 25);

    persona.saludar();
    println!("Edad: {}", persona.edad);

    /////////////////////////////////////////////////////////
    println!("--------------------------------------------");
    let producto = Producto2 {
        nombre: String::from("Laptop"),
        precio: 2500.0,
    };

    println!("{:?}", producto);
    println!("{:#?}", producto);

    /////////////////////////////////////////////////////////
    println!("--------------------------------------------");
    let mut cuenta = CuentaBancaria::new(
        String::from("Carlos")
    );

    cuenta.depositar(10000);
    cuenta.retirar(2500);
    cuenta.consultar();

    cuenta.transferir(3000, &mut CuentaBancaria::new(String::from("Ana")));
    cuenta.consultar();
}

fn crear_usuario(nombre: String, edad: u8) -> Usuario {
    Usuario {
        nombre,
        edad,
        activo: true,
    }
}
