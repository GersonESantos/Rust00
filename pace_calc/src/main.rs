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

fn formatar_tempo(minutos_decimais: f64) -> String {
    let total_segundos = (minutos_decimais * 60.0).round() as u32;
    let horas = total_segundos / 3600;
    let minutos = (total_segundos % 3600) / 60;
    let segundos = total_segundos % 60;

    if horas > 0 {
        format!("{}h {:02}min {:02}s", horas, minutos, segundos)
    } else {
        format!("{:02}:{:02}", minutos, segundos)
    }
}

fn main() {
    println!("=== Calculadora de Pace (Rust) ===");

    let distancia_km = ler_numero("Distância (km): ");
    let tempo_min = ler_numero("Tempo total (minutos): ");

    let pace_decimal = tempo_min / distancia_km;
    let pace_segundos = (pace_decimal * 60.0).round() as u32;
    let minutos = pace_segundos / 60;
    let segundos = pace_segundos % 60;
    let velocidade = distancia_km / (tempo_min / 60.0);

    let tempo_5km = formatar_tempo(pace_decimal * 5.0);
    let tempo_8km = formatar_tempo(pace_decimal * 8.0);

    println!("\nPace médio: {}:{:02} min/km", minutos, segundos);
    println!("Velocidade média: {:.2} km/h", velocidade);
    println!("\n--- Estimativas mantendo esse pace ---");
    println!("5 km: {}", tempo_5km);
    println!("8 km: {}", tempo_8km);
}