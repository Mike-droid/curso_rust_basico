use std::io::stdin;

fn main() {
    println!("Introduce tu edad: ");
    let mut edad: String = String::new();
    stdin().read_line(&mut edad).unwrap();
    let edad_int: u8 = edad.trim().parse().unwrap();

    if edad_int >= 18 {
        println!("Puedes ver la película Deadpool & Wolverine")
    } else {
        println!("Regresa a la choza de los pequeñines");
    }

}
