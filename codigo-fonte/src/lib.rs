// Solução ótima para o Problema 3: Roteamento com alagamentos
// Arquitetura: 2 fases (pré-passada e execução)

pub mod types;
pub mod parser;
pub mod hash_table;
pub mod csr;
pub mod buffers;
pub mod fila_baldes;
pub mod bfs;
pub mod dijkstra;
pub mod alt;
pub mod executor;

pub use executor::Executor;
