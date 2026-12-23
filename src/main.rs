use std::io::stdin;

fn main() {

    let mut nombres: Vec<String> = Vec::new();

    for i in 0..3 {
        println!("Escribe el nombre #{i}: ");
        let mut nombre = String::new();
        stdin().read_line(&mut nombre).unwrap();
    
        nombres.push(nombre);
    }

    println!("{nombres:?}");
    println!("Longitud del vector: {}", nombres.len());
    println!("Primera posición: {}", nombres[0]);

    for nombre in nombres {
        println!("El nombre es: {nombre}");
    }

    let my_vector = ["D","O","O","M"];
    println!("my_vector[0] -> {}", my_vector[0]);
    println!("my_vector[1] -> {}", my_vector[1]);
    println!("my_vector[2] -> {}", my_vector[2]);
    println!("my_vector[3] -> {}", my_vector[3]);
}
