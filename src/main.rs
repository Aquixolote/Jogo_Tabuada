use colored::*;
use rand::Rng;
use std::io::{self, Write};

struct GameStats {
    correct: u32,
    incorrect: u32,
}
fn main() {
    loop {
        print_menu();
        let choice = read_input();

        match choice.trim() {
            "1" => start_game(),
            "2" => show_rules(),
            "3" => {
                println!("\n{}", "Obrigado por jogar! Até a próxima! 👋".green().bold());
                break;
            }
            _ => {
                println!("\n{}\n", "Opção inválida! Escolha 1, 2 ou 3.".red());
            }
        }
    }
}

fn print_menu() {
    println!("{}", "========================================".cyan());
    println!("{}", "            🎮 JOGO DA TABUADA      ".cyan().bold());
    println!("{}", "========================================".cyan());
    println!("1. Jogar");
    println!("2. Ver Regras");
    println!("3. Sair");
    print!("{} ", "Escolha uma opção:".yellow());
    let _ = io::stdout().flush();
}

fn show_rules() {
    println!("\n{}", "--- REGRAS DO JOGO ---".yellow().bold());
    println!("- Você pode escolher treinar uma tabuada específica (0 a 10) ou o modo Desafio Completo (misturado).");
    println!("- Cada rodada possui 10 perguntas.");
    println!("- Digite apenas números inteiros válidos como resposta.");
    println!("- Ao final, veja seu relatório de desempenho com estatísticas detalhadas!\n");
}

fn start_game() {
    println!("\n{}", "--- SELEÇÃO DE MODO ---".magenta().bold());
    println!("Escolha a tabuada (0 a 10) ou digite '11' para o Desafio Completo:");
    print!("{} ", "Opção (0-11):".yellow());
    let _ = io::stdout().flush();

    let input = read_input();
    let mode: i32 = match input.trim().parse() {
        Ok(num) if (0..=11).contains(&num) => num,
        _ => {
            println!("{}", "Opção inválida! Retornando ao menu principal.\n".red());
            return;
        }
    };

    let mut stats = GameStats {
        correct: 0,
        incorrect: 0,
    };

    let mut rng = rand::thread_rng();

    println!("\n{}", "🚀 Iniciando o jogo! Boa sorte!".green().bold());

    for i in 1..=10 {
        let (num1, num2) = if mode == 11 {
            (rng.gen_range(0..=10), rng.gen_range(0..=10))
        } else {
            (mode, rng.gen_range(0..=10))
        };

        let correct_answer = num1 * num2;

        loop {
            print!("\nPergunta [{}/10] ➔ Quanto é {} × {}? R: ", i, num1, num2);
            let _ = io::stdout().flush();

            let user_input = read_input();
            match user_input.trim().parse::<i32>() {
                Ok(answer) => {
                    if answer == correct_answer {
                        println!("{}", "Correto! 👏👏".green().bold());
                        stats.correct += 1;
                    } else {
                        println!(
                            "{}",
                            format!("Incorreto. A resposta certa era {}.", correct_answer).red()
                        );
                        stats.incorrect += 1;
                    }
                    break;
                }
                Err(_) => {
                    println!("{}", "⚠️ Entrada inválida. Por favor, digite apenas um número inteiro.".yellow());
                }
            }
        }
    }

    show_report(&stats);
}

fn show_report(stats: &GameStats) {
    let total = stats.correct + stats.incorrect;
    let percentage = if total > 0 {
        (stats.correct as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    println!("\n{}", "========================================".cyan());
    println!("{}", "          📊 RELATÓRIO FINAL            ".cyan().bold());
    println!("{}", "========================================".cyan());
    println!("Total de perguntas: {}", total);
    println!("Acertos: {}", stats.correct.to_string().green());
    println!("Erros: {}", stats.incorrect.to_string().red());
    println!("Aproveitamento: {:.1}%", percentage);

    let message = match percentage {
        100.0 => "Perfeito! Você domina essa tabuada completamente! 🏆",
        80.0..=99.9 => "Excelente desempenho! Continue assim! 🌟",
        50.0..=79.9 => "Bom trabalho! Com um pouco mais de treino você chega lá. 👍",
        _ => "Continue praticando! A persistência leva à perfeição. 💪",
    };

    println!("\n{}\n", message.yellow().bold());
}

fn read_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Falha ao ler a entrada do usuário");
    input
}
