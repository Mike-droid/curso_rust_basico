use regex::Regex;
use std::io::{Write, stdin, stdout};

// Cada pieza de la expresión: un número, un operador o un paréntesis
#[derive(Debug, Clone, PartialEq)]
enum Token {
    Numero(f64),
    Mas,
    Menos,
    Por,
    Entre,
    ParIzq,
    ParDer,
}

// Convierte el texto en una lista de tokens usando una expresión regular
fn tokenizar(expresion: &str) -> Result<Vec<Token>, String> {
    let re = Regex::new(r"\s*(?:(\d+(?:\.\d+)?)|([-+*/()]))").unwrap();
    let mut tokens = Vec::new();
    let mut posicion = 0;

    while posicion < expresion.len() {
        let resto = &expresion[posicion..];

        // Ignora espacios al final
        if resto.trim().is_empty() {
            break;
        }

        let caps = match re.captures(resto) {
            Some(caps) if caps.get(0).unwrap().start() == 0 => caps,
            _ => {
                let caracter = resto.trim_start().chars().next().unwrap();
                return Err(format!("Carácter no válido: '{caracter}'"));
            }
        };

        if let Some(numero) = caps.get(1) {
            tokens.push(Token::Numero(numero.as_str().parse().unwrap()));
        } else if let Some(simbolo) = caps.get(2) {
            let token = match simbolo.as_str() {
                "+" => Token::Mas,
                "-" => Token::Menos,
                "*" => Token::Por,
                "/" => Token::Entre,
                "(" => Token::ParIzq,
                _ => Token::ParDer,
            };
            tokens.push(token);
        }

        posicion += caps.get(0).unwrap().end();
    }

    Ok(tokens)
}

// Analizador recursivo: cada nivel de la jerarquía es una función.
//   expresion -> termino (('+' | '-') termino)*
//   termino   -> factor (('*' | '/') factor)*
//   factor    -> numero | '-' factor | '(' expresion ')'
struct Calculadora {
    tokens: Vec<Token>,
    posicion: usize,
}

impl Calculadora {
    fn new(tokens: Vec<Token>) -> Self {
        Calculadora { tokens, posicion: 0 }
    }

    fn actual(&self) -> Option<&Token> {
        self.tokens.get(self.posicion)
    }

    fn avanzar(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.posicion).cloned();
        self.posicion += 1;
        token
    }

    fn resolver(&mut self) -> Result<f64, String> {
        let resultado = self.expresion()?;

        if let Some(token) = self.actual() {
            return Err(format!("Token inesperado: {token:?}"));
        }

        Ok(resultado)
    }

    // Sumas y restas (menor prioridad)
    fn expresion(&mut self) -> Result<f64, String> {
        let mut resultado = self.termino()?;

        loop {
            match self.actual() {
                Some(Token::Mas) => {
                    self.avanzar();
                    resultado += self.termino()?;
                }
                Some(Token::Menos) => {
                    self.avanzar();
                    resultado -= self.termino()?;
                }
                _ => break,
            }
        }

        Ok(resultado)
    }

    // Multiplicaciones y divisiones (mayor prioridad)
    fn termino(&mut self) -> Result<f64, String> {
        let mut resultado = self.factor()?;

        loop {
            match self.actual() {
                Some(Token::Por) => {
                    self.avanzar();
                    resultado *= self.factor()?;
                }
                Some(Token::Entre) => {
                    self.avanzar();
                    let divisor = self.factor()?;
                    if divisor == 0.0 {
                        return Err("División entre cero".to_string());
                    }
                    resultado /= divisor;
                }
                _ => break,
            }
        }

        Ok(resultado)
    }

    // Números, negativos y paréntesis (máxima prioridad)
    fn factor(&mut self) -> Result<f64, String> {
        match self.avanzar() {
            Some(Token::Numero(valor)) => Ok(valor),
            Some(Token::Menos) => Ok(-self.factor()?),
            Some(Token::ParIzq) => {
                let resultado = self.expresion()?;
                match self.avanzar() {
                    Some(Token::ParDer) => Ok(resultado),
                    _ => Err("Falta cerrar un paréntesis".to_string()),
                }
            }
            Some(token) => Err(format!("Token inesperado: {token:?}")),
            None => Err("La expresión está incompleta".to_string()),
        }
    }
}

fn calcular(expresion: &str) -> Result<f64, String> {
    let tokens = tokenizar(expresion)?;
    Calculadora::new(tokens).resolver()
}

fn main() {
    println!("Calculadora (escribe 'salir' para terminar)");

    loop {
        print!("> ");
        stdout().flush().unwrap();

        let mut expresion = String::new();
        if stdin().read_line(&mut expresion).unwrap() == 0 {
            break;
        }

        let expresion = expresion.trim();
        if expresion.is_empty() {
            continue;
        }
        if expresion == "salir" {
            break;
        }

        match calcular(expresion) {
            Ok(resultado) => println!("Resultado: {resultado}"),
            Err(error) => println!("Error: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respeta_jerarquia() {
        assert_eq!(calcular("10+80*4/5"), Ok(74.0));
        assert_eq!(calcular("2+3*4"), Ok(14.0));
        assert_eq!(calcular("10-4-3"), Ok(3.0));
        assert_eq!(calcular("100/10/2"), Ok(5.0));
    }

    #[test]
    fn parentesis_y_negativos() {
        assert_eq!(calcular("(2+3)*4"), Ok(20.0));
        assert_eq!(calcular("1-2*-3"), Ok(7.0));
        assert_eq!(calcular("-(4+1) * 2"), Ok(-10.0));
        assert_eq!(calcular("7 / 2"), Ok(3.5));
    }

    #[test]
    fn errores() {
        assert!(calcular("5/0").is_err());
        assert!(calcular("5+").is_err());
        assert!(calcular("(5+1").is_err());
        assert!(calcular("5 & 2").is_err());
    }
}
