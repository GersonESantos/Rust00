use std::io::{self, Write};

fn ler_numero(mensagem: &str) -> f64 {
    loop {
        print!("{}", mensagem);
        io::stdout().flush().unwrap(); // Garante que o texto apareça antes de ler

        let mut entrada = String::new();
        io::stdin()
            .read_line(&mut entrada)
            .expect("Falha ao ler a entrada");

        match entrada.trim().replace(',', ".").parse::<f64>() {
            Ok(valor) if valor > 0.0 => return valor,
            _ => println!("Digite um número válido maior que zero."),
        }
    }
}

fn main() {
    println!("=== Calculadora de Pace (Rust) ===");

    let distancia_km = ler_numero("Distância (km): ");
    let tempo_min = ler_numero("Tempo total (minutos): ");

    let pace_decimal = tempo_min / distancia_km;
    let minutos = pace_decimal.floor() as u32;
    let segundos = ((pace_decimal - minutos as f64) * 60.0).round() as u32;
    let velocidade = distancia_km / (tempo_min / 60.0);

    println!("\nPace médio: {}:{:02} min/km", minutos, segundos);
    println!("Velocidade média: {:.2} km/h", velocidade);
}