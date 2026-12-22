// use std::fs::OpenOptions;
// use std::io::Write;
// use std::fs;

fn main() {
    println!("Proyecto de inventario!");
    // match fs::write("datos.txt", "Aprendiendo Rust") {
    //     Ok(()) => println!("Archivo guardado"),
    //     Err(error) => println!("Error: {}", error),
    // }
    // match fs::read_to_string("datos.txt") {
    //     Ok(contenido) => println!("{}", contenido),
    //     Err(error) => println!("Error: {}", error),
    // }
}

// fn main() -> std::io::Result<()> {
//     let mut archivo = OpenOptions::new()
//         .create(true)
//         .append(true)
//         .open("datos.txt")?;

//     writeln!(archivo, "\nNuevo registro")?;

//     Ok(())
// }

// Método			Descripción------------------------
// fs::write()		Escribe o reemplaza el contenido
// fs::read_to_string()	Lee el contenido como texto
// fs::create_dir_all()	Crea directorios
// fs::remove_file()	Elimina un archivo
// fs::rename()		Renombra o mueve un archivo
// OpenOptions		Configura la apertura de archivos
// writeln!()		Escribe contenido con salto de línea
