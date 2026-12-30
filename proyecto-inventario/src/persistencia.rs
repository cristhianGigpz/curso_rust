// 1|Laptop|2500.00|10
// 2|Mouse|50.00|25
// 3|Teclado|150.00|15
use crate::modelos::Producto;
use std::fs;
use std::io::{self, ErrorKind};

const RUTA: &str = "data/productos.txt";

pub fn guardar(productos: &[Producto]) -> io::Result<()> {
    fs::create_dir_all("data")?;

    let mut contenido = String::new();

    for producto in productos {
        let linea = format!(
            "{}|{}|{}|{}\n",
            producto.id, producto.nombre, producto.precio, producto.stock
        );

        contenido.push_str(&linea);
    }

    fs::write(RUTA, contenido)?;

    Ok(())
}

pub fn cargar() -> io::Result<Vec<Producto>> {
    let contenido = match fs::read_to_string(RUTA) {
        Ok(texto) => texto,

        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(Vec::new());
        }

        Err(error) => return Err(error),
    };

    let mut productos = Vec::new();

    for (indice, linea) in contenido.lines().enumerate() {
        let campos: Vec<&str> = linea.split('|').collect();

        if campos.len() != 4 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Formato inválido en línea {}", indice + 1),
            ));
        }

        let id = campos[0].parse::<u32>();
        let precio = campos[2].parse::<f64>();
        let stock = campos[3].parse::<u32>();

        match (id, precio, stock) {
            (Ok(id), Ok(precio), Ok(stock))
              if id > 0 && precio.is_finite() && precio > 0.0 && !campos[1].trim().is_empty() =>
              {
                productos.push(Producto::new(id, campos[1].to_string(), precio, stock));
              }

            _ => {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("Datos inválidos en línea {}", indice + 1),
                ));
            }
        }
    }

    Ok(productos)
}

pub fn backup() -> io::Result<()> {
    let contenido = fs::read_to_string(RUTA)?;

    fs::write("data/backup_productos.txt", contenido)?;

    Ok(())
}
