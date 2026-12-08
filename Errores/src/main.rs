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