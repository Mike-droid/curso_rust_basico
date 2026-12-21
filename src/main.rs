use std::io::stdin;
// std -> standard
// io -> input - output
// stdin -> traer información

fn main() {
    println!("Introduce tu nombre: ");
    let mut nombre: String = String::new();
    stdin().read_line(&mut nombre).unwrap();
    nombre = nombre.trim().to_string();
    // read_line -> leer datos desde la terminal
    // unwrap -> sirve para manejar errores (aunque es mejor usar try/catch)


    println!("Introduce tu edad: ");
    let mut edad: String = String::new();
    stdin().read_line(&mut edad).unwrap();
    let edad_int: u8 = edad.trim().parse().unwrap();
    
    println!("Hola, bienvenido/a {nombre}, tienes {edad_int} años");
}
