#[derive(Debug)]
// #[allow(dead_code)]
enum Estado {
    Pendiente,
    Procesando,
    Completado,
}

#[derive(Debug)]
enum Mensaje {
    Salir,
    Texto(String),
    Mover { x: i32, y: i32 },
    Color(u8, u8, u8),
}

enum Pago {
    Efectivo(f64),
    Tarjeta(String),
    Transferencia { banco: String, monto: f64 },
}

// enum Option<T> {
//     Some(T),
//     None,
// }
enum Figura {
    Circulo(f64),
    Rectangulo(f64, f64),
    Cuadrado(f64),
}

impl Figura {
    fn area(&self) -> f64 {
        match self {
            Figura::Circulo(radio) => {
                std::f64::consts::PI * radio * radio
            }
            Figura::Rectangulo(ancho, alto) => ancho * alto,
            Figura::Cuadrado(lado) => lado * lado,
        }
    }
}

#[derive(PartialEq)]
enum EstadoPedido {
    Pendiente,
    Enviado(String),
    Entregado,
    Cancelado(String),
}

struct Pedido {
    id: u32,
    estado: EstadoPedido,
}

impl Pedido {
    fn new(id: u32) -> Self {
        Self {
            id,
            estado: EstadoPedido::Pendiente,
        }
    }

    fn actualizar_estado(&mut self, estado: EstadoPedido) {
        if estado == EstadoPedido::Cancelado(String::from("Cancelado")) {
            println!("No se puede actualizar el estado de un pedido cancelado.");
            return;
        }else{
            self.estado = estado;
        }
    }

    fn mostrar_estado(&self) {
        println!("Pedido #{}", self.id);

        match &self.estado {
            EstadoPedido::Pendiente => {
                println!("Estado: Pendiente");
            }
            EstadoPedido::Enviado(codigo) => {
                println!("Enviado. Seguimiento: {}", codigo);
            }
            EstadoPedido::Entregado => {
                println!("Estado: Entregado");
            }
            EstadoPedido::Cancelado(motivo) => {
                println!("Cancelado: {}", motivo);
            }
        }
    }
}

fn main() {
    let pedido = Estado::Pendiente;

    println!("Estado: {:?}", pedido);

    //////////////////////////////////////////
    let mensaje1 = Mensaje::Salir;
    let mensaje2 = Mensaje::Texto(String::from("Hola Rust"));
    let mensaje3 = Mensaje::Mover { x: 10, y: 20 };
    let mensaje4 = Mensaje::Color(255, 0, 0);

    println!("{:?}", mensaje1);
    println!("{:?}", mensaje2);
    println!("{:?}", mensaje3);
    println!("{:?}", mensaje4);
    
    //////////////////Matching/////////////////////////
    let pedido = Estado::Procesando;

    match pedido {
        Estado::Pendiente => println!("Pedido pendiente"),
        Estado::Procesando => println!("Procesando pedido"),
        Estado::Completado => println!("Pedido completado"),
    }

    //////////////////////////////////////////////
    let numero = 5;

    let resultado = match numero {
        1 => "Uno",
        2 => "Dos",
        3 => "Tres",
        _ => "Desconocido",
    };

    println!("{}", resultado);

    /////////////////////////////////
    let pago = Pago::Transferencia {
        banco: String::from("Interbank"),
        monto: 150.0,
    };

    match pago {
        Pago::Efectivo(monto) => {
            println!("Efectivo: S/ {:.2}", monto);
        }
        Pago::Tarjeta(numero) => {
            println!("Tarjeta: {}", numero);
        }
        Pago::Transferencia { banco, monto } => {
            println!("Banco: {}", banco);
            println!("Monto: S/ {:.2}", monto);
        }
    }
    ////////////////////////////////////////////
    // Sintaxis	Descripción-----------------------
    // 1		Coincide con un valor específico
    // 1 \| 2		Coincide con cualquiera de los valores
    // 1..=5		Coincide con un rango inclusivo
    // n if n > 10	Patrón con condición adicional
    // _		Coincide con cualquier valor
    let nota = 17;

    match nota {
        0..=10 => println!("Desaprobado"),
        11..=14 => println!("Regular"),
        15..=17 => println!("Bueno"),
        18..=20 => println!("Excelente"),
        _ => println!("Nota inválida"),
    }
    /////////////////////////////////////////
    let numero = 8;

    match numero {
        n if n % 2 == 0 => println!("Número par"),
        _ => println!("Número impar"),
    }

    //////////////////////////////////////
    let usuario = buscar_usuario(1);

    match usuario {
        Some(nombre) => println!("Usuario: {}", nombre),
        None => println!("Usuario no encontrado"),
    }

    ////////////////////Pattern Matching con if let/////////////////////
    let numero = Some(25);

    if let Some(valor) = numero {
        println!("Valor encontrado: {}", valor);
    } else {
        println!("No existe un valor");
    }

    match numero {
        Some(valor) => println!("Valor encontrado: {}", valor),
        None => println!("No existe un valor"),
    }
    ////////////////////Pattern Matching con let else/////////////////////

    mostrar_usuario(Some(String::from("Ana")));
    mostrar_usuario(None);

    ////////////Enum Implementation/////////////////////
    let circulo = Figura::Circulo(5.0);
    let rectangulo = Figura::Rectangulo(10.0, 5.0);
    let cuadrado = Figura::Cuadrado(4.0);

    println!("Círculo: {:.2}", circulo.area());
    println!("Rectángulo: {}", rectangulo.area());
    println!("Cuadrado: {}", cuadrado.area());

    ///////////////////EJERCICIO PRACTICO/////////////////////////
    let mut pedido = Pedido::new(1001);

    pedido.mostrar_estado();

    pedido.actualizar_estado(
        EstadoPedido::Enviado(String::from("PE12345"))
    );

    pedido.mostrar_estado();

    pedido.actualizar_estado(EstadoPedido::Entregado);

    pedido.mostrar_estado();

    pedido.actualizar_estado(
        EstadoPedido::Cancelado(String::from("Cancelado"))
    );

    pedido.mostrar_estado();
    

}

fn buscar_usuario(id: u32) -> Option<String> {
    if id == 1 {
        Some(String::from("Carlos"))
    } else {
        None
    }
}

fn mostrar_usuario(usuario: Option<String>) {
    let Some(nombre) = usuario else {
        println!("Usuario no encontrado");
        return;
    };

    println!("Bienvenido, {}", nombre);
}
