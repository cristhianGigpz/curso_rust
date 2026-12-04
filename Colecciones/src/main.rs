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
}
