use rand::Rng;
use utilidades::{restar, sumar};

fn main() {
    println!("{}", sumar(10, 5));
    println!("{}", restar(10, 5));

    let mut rng = rand::rng();

    let numero = rng.random_range(1..=100);

    println!("Número aleatorio: {}", numero);
}
// cargo new		Crea un paquete
// cargo add		Agrega una dependencia
// cargo remove		Elimina una dependencia
// cargo build		Compila el proyecto
// cargo run		Compila y ejecuta el proyecto
// cargo check		Comprueba errores de compilación sin generar el ejecutable
// cargo update		Actualiza las dependencias permitidas
// cargo test		Ejecuta las pruebas
// cargo doc --open	Genera y abre la documentación
// cargo fmt		Formatea el código