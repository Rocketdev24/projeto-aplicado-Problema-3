// Programa principal: lê arquivo, faz pré-passada, executa e escreve saída

use std::env;
use std::io::Write;
use problema3::Executor;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Uso: {} <arquivo_entrada>", args[0]);
        std::process::exit(1);
    }

    let caminho_entrada = &args[1];

    // Cria executor
    let mut executor = Executor::nova();

    // Pré-passada (detecta entrada, monta tabelas, calcula CSR)
    eprintln!("Iniciando pré-passada...");
    executor.pre_passada(caminho_entrada)?;
    eprintln!("Pré-passada completa.");

    // Executa (processa operações)
    eprintln!("Executando operações...");
    let tempo_ms = executor.executar()?;
    eprintln!("Execução completa em {} ms", tempo_ms);

    // Escreve saída
    let buffer = executor.buffer_resposta();
    std::io::stdout().write_all(buffer)?;

    eprintln!("TEMPO_MS={}", tempo_ms);

    Ok(())
}
