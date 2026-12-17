// BFS bidirecional: expande níveis inteiros, encontro é garantidamente ótimo

use crate::types::{PontoId, Resposta};
use crate::csr::Grafo;
use crate::buffers::{BufferRotulos, FilaBFS};

pub struct BFSBidirecional {
    rotulos_ida: BufferRotulos,
    rotulos_volta: BufferRotulos,
    fila_ida: FilaBFS,
    fila_volta: FilaBFS,
    ultima_distancia: u64,
}

impl BFSBidirecional {
    pub fn novo(num_pontos: u32) -> Self {
        Self {
            rotulos_ida: BufferRotulos::novo(num_pontos),
            rotulos_volta: BufferRotulos::novo(num_pontos),
            fila_ida: FilaBFS::novo(num_pontos as usize),
            fila_volta: FilaBFS::novo(num_pontos as usize),
            ultima_distancia: 0,
        }
    }

    pub fn distancia(&self) -> u64 {
        self.ultima_distancia
    }

    // Executa BFS bidirecional
    pub fn buscar(&mut self, grafo: &Grafo, a: PontoId, b: PontoId, componentes: &[u32]) -> Resposta {
        // Caso trivial
        if a == b {
            self.ultima_distancia = 0;
            return Resposta::Ok;
        }

        // Se estão em componentes diferentes, sem caminho
        if componentes[a as usize] != componentes[b as usize] {
            return Resposta::SemCaminho;
        }

        self.rotulos_ida.nova_busca();
        self.rotulos_volta.nova_busca();
        self.fila_ida.limpar();
        self.fila_volta.limpar();

        // Inicializa os pontos de partida
        self.rotulos_ida.escrever_dist(a, 0, u32::MAX);
        self.rotulos_volta.escrever_dist(b, 0, u32::MAX);
        self.fila_ida.enfilar(a);
        self.fila_volta.enfilar(b);

        loop {
            // Expande um nível de ida
            match self.expandir_nivel(grafo, true) {
                Some(d) if d > 0 => {
                    self.ultima_distancia = d;
                    return Resposta::Ok;
                }
                None => return Resposta::SemCaminho,
                _ => {}
            }

            // Expande um nível de volta
            match self.expandir_nivel(grafo, false) {
                Some(d) if d > 0 => {
                    self.ultima_distancia = d;
                    return Resposta::Ok;
                }
                None => return Resposta::SemCaminho,
                _ => {}
            }
        }
    }

    // Expande um nível de um lado (ida=true, volta=false)
    fn expandir_nivel(&mut self, grafo: &Grafo, ida: bool) -> Option<u64> {
        let (rotulos_x, fila_x, rotulos_y) = if ida {
            (&mut self.rotulos_ida, &mut self.fila_ida, &mut self.rotulos_volta)
        } else {
            (&mut self.rotulos_volta, &mut self.fila_volta, &mut self.rotulos_ida)
        };

        if fila_x.vazia() {
            return None;
        }

        let mut proxima_fronteira = Vec::new();

        // Processa toda a fronteira atual
        while let Some(u) = fila_x.desfilar() {
            let dist_u = rotulos_x.ler_dist(u);

            // Percorre vizinhos abertos
            for (v, _peso) in grafo.vizinhos_abertos(u) {
                // Verifica se y já descobriu v
                if rotulos_y.foi_tocado(v) {
                    // Encontro! Devolve sucesso com distância
                    let dist_v_y = rotulos_y.ler_dist(v);
                    return Some(dist_u + 1 + dist_v_y);
                }

                // Se x ainda não descobriu v, marca
                if !rotulos_x.foi_tocado(v) {
                    rotulos_x.escrever_dist(v, dist_u + 1, u);
                    proxima_fronteira.push(v);
                }
            }
        }

        // Próxima fronteira fica na fila
        for v in proxima_fronteira {
            fila_x.enfilar(v);
        }

        Some(0) // Continua
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csr::Grafo;
    use crate::types::InfoTrecho;

    #[test]
    fn test_bfs_mesmo_ponto() {
        let trechos = vec![
            InfoTrecho { a: 0, b: 1, peso: 1 },
        ];

        let mut grafo = Grafo::novo(2, 1);
        grafo.montar(&trechos);

        // Desbloqueia
        grafo.set_estado(0, 1);

        let componentes = grafo.calcular_componentes();

        let mut bfs = BFSBidirecional::novo(2);
        // Mesmo ponto sempre deve dar Ok
        let res = bfs.buscar(&grafo, 0, 0, &componentes);
        assert_eq!(res, Resposta::Ok);
    }
}
