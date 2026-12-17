// ALT (A*, Landmarks, Triangle inequality): landmarks para limites inferiores

use crate::types::PontoId;
use crate::csr::Grafo;
use crate::buffers::BufferRotulos;
use crate::fila_baldes::FilaBaldes;

pub struct ALT {
    landmarks: Vec<PontoId>,
    distancias: Vec<Vec<u64>>, // distancias[landmark][ponto]
}

impl ALT {
    // Escolhe k landmarks estrategicamente
    pub fn calcular(grafo: &Grafo, k: usize) -> Self {
        let mut landmarks = Vec::new();
        let num_pontos = grafo.num_pontos as usize;

        // Escolha 1: alguns pontos "periféricos" do grafo
        // Para simplicidade, escolhe pontos com índices distribuídos
        let passo = num_pontos.max(1) / k.max(1);
        for i in 0..k {
            let idx = (i * passo).min(num_pontos - 1);
            landmarks.push(idx as PontoId);
        }

        // Calcula Dijkstra de cada landmark até todos os outros
        let mut distancias = vec![vec![u64::MAX; num_pontos]; landmarks.len()];

        let max_peso = grafo.semi_arestas.iter()
            .map(|s| s.peso_estado & !crate::types::BLOQUEIO)
            .max()
            .unwrap_or(1000);

        for (i, &landmark) in landmarks.iter().enumerate() {
            let mut dijkstra_buffer = BufferRotulos::novo(grafo.num_pontos);
            let mut dijkstra_fila = FilaBaldes::nova(max_peso, grafo.num_pontos);

            dijkstra_buffer.nova_busca();
            dijkstra_fila.reiniciar(0);
            dijkstra_buffer.escrever_dist(landmark, 0, u32::MAX);
            dijkstra_fila.inserir(landmark, 0);

            // Dijkstra simples de um landmark
            while let Some((u, dist_u)) = dijkstra_fila.extrair() {
                if dijkstra_buffer.ler_dist(u) < dist_u as u64 {
                    continue; // Versão obsoleta
                }

                for (v, peso) in grafo.vizinhos_abertos(u) {
                    let dist_nova = dist_u as u64 + peso as u64;
                    let dist_v = dijkstra_buffer.ler_dist(v);

                    if dist_nova < dist_v {
                        dijkstra_buffer.escrever_dist(v, dist_nova, u);
                        dijkstra_fila.inserir(v, dist_nova);
                    }
                }
            }

            // Copia as distâncias calculadas
            for v in 0..num_pontos {
                distancias[i][v] = dijkstra_buffer.ler_dist(v as PontoId);
            }
        }

        Self { landmarks, distancias }
    }

    // Calcula limite inferior para a distância de a até b
    pub fn limite_inferior(&self, a: PontoId, b: PontoId) -> u64 {
        let a_idx = a as usize;
        let b_idx = b as usize;

        let mut limite = 0u64;

        // Desigualdade triangular: d(a,b) ≥ |d(L,a) - d(L,b)| para qualquer landmark L
        for (i, &_landmark) in self.landmarks.iter().enumerate() {
            let d_la = self.distancias[i][a_idx];
            let d_lb = self.distancias[i][b_idx];

            if d_la != u64::MAX && d_lb != u64::MAX {
                let diff = (d_la as i128 - d_lb as i128).abs() as u64;
                limite = limite.max(diff);
            }
        }

        limite
    }

    pub fn num_landmarks(&self) -> usize {
        self.landmarks.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::InfoTrecho;

    #[test]
    fn test_alt_calcula_landmarks() {
        let trechos = vec![
            InfoTrecho { a: 0, b: 1, peso: 10 },
            InfoTrecho { a: 1, b: 2, peso: 20 },
        ];

        let mut grafo = Grafo::novo(3, 2);
        grafo.montar(&trechos);

        for i in 0..2 {
            grafo.set_estado(i, 1);
        }

        let alt = ALT::calcular(&grafo, 2);
        assert!(alt.num_landmarks() > 0);
    }
}
