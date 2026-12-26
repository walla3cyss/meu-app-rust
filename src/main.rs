use std::io::{self, Write};

fn main() {
    print!("Qual seu nome? ");
    io::stdout().flush().unwrap();

    let mut nome = String::new();
    io::stdin().read_line(&mut nome).unwrap();

    let nome = nome.trim();
    println!("Salve, {}! Seu app em Rust ta rodando liso.", nome);
}
