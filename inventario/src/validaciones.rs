pub fn validar_nombre(nombre: &str) -> bool {
    !nombre.trim().is_empty()
}

pub fn validar_precio(precio: f64) -> bool {
    precio > 0.0
}
