use std::num::ParseIntError;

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