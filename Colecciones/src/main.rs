use std::collections::HashMap;

struct Producto {
    nombre: String,
    precio: f64,
}

fn main() {
    let numeros: Vec<i32> = Vec::new();
    let notas = vec![15, 18, 20];

    println!("{:?}", numeros);
    println!("{:?}", notas); 
    ////////////////////////////////////
    println!("----------------------------");
    let mut numeros = vec![10, 20, 30];

    numeros.push(40);
    numeros[0] = 100;
    numeros.remove(1);
    numeros.pop();

    println!("{:?}", numeros);
    println!("----------------------------");
    // push(valor)		Agrega un elemento al final
    // pop()			Elimina y devuelve el último elemento como Option
    // insert(indice, valor)	Inserta un elemento en una posición
    // remove(indice)		Elimina y devuelve un elemento
    // get(indice)		Consulta un elemento de forma segura
    // len()			Devuelve la cantidad de elementos
    // is_empty()		Comprueba si está vacío
    // contains(&valor)	Comprueba si contiene un valor
    // sort()			Ordena los elementos
    // reverse()		Invierte el orden
    // clear()			Elimina todos los elementos
    let numeros = vec![10, 20, 30];

    println!("Primero: {}", numeros[0]);

    match numeros.get(5) {
        Some(valor) => println!("Valor: {}", valor),
        None => println!("Elemento no encontrado"),
    }

    //////////////////////////////////////////////////////
    println!("----------------------------");
    let numeros = vec![10, 20, 30];

    for numero in &numeros {
        println!("{}", numero);
    }

    println!("Vector original: {:?}", numeros);

    /////////////////////////////////////////////////
    println!("----------------------------");
    let mut numeros = vec![10, 20, 30];

    for numero in &mut numeros {
        *numero *= 2;
    }

    println!("{:?}", numeros);

    numeros.iter().for_each(|numero| println!("{}", numero));
    /////////////////////////////////////////////////
    println!("----------------------------");
    
    let productos = vec![
        Producto {
            nombre: String::from("Laptop"),
            precio: 2500.0,
        },
        Producto {
            nombre: String::from("Teclado"),
            precio: 150.0,
        },
    ];

    for producto in &productos {
        println!("{}: S/ {:.2}", producto.nombre, producto.precio);
    }

    //////////////////////Mapas Hash///////////////////////////
    println!("----------------------------");
    let mut inventario = HashMap::new();
    //let inventario: HashMap<String, u32> = HashMap::new();

    inventario.insert("Laptop", 10);
    inventario.insert("Teclado", 25);
    inventario.insert("Mouse", 40);

    println!("{:?}", inventario);

    // Consultar
    match inventario.get("Laptop") {
        Some(stock) => println!("Se encontro el producto con Stock: {}", stock),
        None => println!("Producto no encontrado"),
    }

    // Actualizar
    inventario.insert("Laptop", 15);

    // Eliminar
    inventario.remove("Mouse");

    println!("{:?}", inventario);

    // Principales métodos de HashMap-----------------------------------------------
    // Método			Descripción
    // insert(clave, valor)	Agrega o actualiza un elemento
    // get(&clave)		Consulta un valor
    // get_mut(&clave)		Obtiene una referencia mutable al valor
    // remove(&clave)		Elimina un elemento
    // contains_key(&clave)	Comprueba si existe una clave
    // keys()			Iterador de claves
    // values()		Iterador de valores
    // entry(clave)		Permite gestionar una entrada
    // len()			Devuelve la cantidad de elementos
    // is_empty()		Comprueba si está vacío
    // clear()			Elimina todos los elementos

    let mut usuarios = HashMap::new();

    usuarios.insert(1, "Carlos");
    usuarios.insert(2, "Ana");
    usuarios.insert(3, "Pedro");

    for (id, nombre) in &usuarios {
        println!("ID: {} - Nombre: {}", id, nombre);
    }

    ///////////////////////////////////////////
    println!("----------------------------");
    let mut inventario = HashMap::new();

    inventario.insert("Laptop", 10);

    inventario.entry("Laptop").or_insert(20);
    inventario.entry("Mouse").or_insert(30);

    println!("{:?}", inventario);

    /////////////////////////////////////////////
    let texto = "rust python rust go python rust";

    let mut contador = HashMap::new();

    for palabra in texto.split_whitespace() {
        let cantidad = contador.entry(palabra).or_insert(0);
        *cantidad += 1;
    }

    println!("{:?}", contador);
}
