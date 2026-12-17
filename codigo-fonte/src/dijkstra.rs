// Dijkstra bidirecional com fila de baldes: encontra caminho mínimo em tempo ponderado

use crate::types::{PontoId, Resposta};
use crate::csr::Grafo;
use crate::buffers::BufferRotulos;
use crate::fila_baldes::FilaBaldes;

pub struct DijkstraBidirecional {
    rotulos_ida: BufferRotulos,
    rotulos_volta: BufferRotulos,
    fila_ida: FilaBaldes,
    fila_volta: FilaBaldes,
    fechado_ida: Vec<u32>,
    fechado_volta: Vec<u32>,
    ultima_distancia: u64,
    ultimo_ponto_encontro: PontoId,
}

impl DijkstraBidirecional {
    pub fn novo(num_pontos: u32, max_peso: u32) -> Self {
        Self {
            rotulos_ida: BufferRotulos::novo(num_pontos),
            rotulos_volta: BufferRotulos::novo(num_pontos),
            fila_ida: FilaBaldes::nova(max_peso, num_pontos),
            fila_volta: FilaBaldes::nova(max_peso, num_pontos),
            fechado_ida: vec![0; num_pontos as usize],
            fechado_volta: vec![0; num_pontos as usize],
            ultima_distancia: 0,
            ultimo_ponto_encontro: u32::MAX,
        }
    }

    pub fn distancia(&self) -> u64 {
        self.ultima_distancia
    }

    pub fn ponto_encontro(&self) -> PontoId {
        self.ultimo_ponto_encontro
    }

    pub fn buscar(&mut self, grafo: &Grafo, a: PontoId, b: PontoId, componentes: &[u32]) -> Resposta {
        if a == b {
            return Resposta::Ok;
        }

        if componentes[a as usize] != componentes[b as usize] {
            return Resposta::SemCaminho;
        }

        self.rotulos_ida.nova_busca();
        self.rotulos_volta.nova_busca();
        self.fila_ida.reiniciar(0);
        self.fila_volta.reiniciar(0);

        // Incrementa geração para marca de fechado
        self.incrementar_geracao();

        self.rotulos_ida.escrever_dist(a, 0, u32::MAX);
        self.rotulos_volta.escrever_dist(b, 0, u32::MAX);
        self.fila_ida.inserir(a, 0);
        self.fila_volta.inserir(b, 0);

        let mut mu = u64::MAX; // Melhor caminho completo encontrado
        self.ultima_distancia = u64::MAX;
        self.ultimo_ponto_encontro = u32::MAX;

        // Dijkstra bidirecional até provar que μ é ótimo
        loop {
            let menor_ida = self.fila_ida.menor_chave();
            let menor_volta = self.fila_volta.menor_chave();

            match (menor_ida, menor_volta) {
                (Some(d_a), Some(d_b)) => {
                    // Se a soma das menores chaves ultrapassou μ, paramos
                    if d_a as u64 + d_b as u64 >= mu {
                        return Resposta::Ok;
                    }

                    // Expande o lado com chave menor
                    if d_a <= d_b {
                        mu = self.relaxar_lado(grafo, true, mu);
                    } else {
                        mu = self.relaxar_lado(grafo, false, mu);
                    }
                }
                (Some(_), None) | (None, Some(_)) | (None, None) => {
                    return Resposta::SemCaminho;
                }
            }
        }
    }

    // Relaxa os vizinhos de um ponto (extrai o mínimo de um lado)
    fn relaxar_lado(&mut self, grafo: &Grafo, ida: bool, mut mu: u64) -> u64 {
        let geracao = self.geracao_atual();
        let (rotulos_x, fila_x, rotulos_y, fechado_x, fechado_y) = if ida {
            (
                &mut self.rotulos_ida,
                &mut self.fila_ida,
                &mut self.rotulos_volta,
                &mut self.fechado_ida,
                &mut self.fechado_volta,
            )
        } else {
            (
                &mut self.rotulos_volta,
                &mut self.fila_volta,
                &mut self.rotulos_ida,
                &mut self.fechado_volta,
                &mut self.fechado_ida,
            )
        };

        if let Some((u, dist_u)) = fila_x.extrair() {
            // Se já foi finalizado, ignora (inserção preguiçosa)
            if fechado_x[u as usize] == geracao {
                return mu;
            }

            fechado_x[u as usize] = geracao;

            // Relaxa vizinhos
            for (v, peso) in grafo.vizinhos_abertos(u) {
                let dist_nova = dist_u as u64 + peso as u64;
                let dist_v = rotulos_x.ler_dist(v);

                if dist_nova < dist_v {
                    rotulos_x.escrever_dist(v, dist_nova, u);
                    fila_x.inserir(v, dist_nova);

                    // Atualiza μ se y já viu v
                    if fechado_y[v as usize] == geracao {
                        let dist_v_y = rotulos_y.ler_dist(v);
                        let total = dist_nova + dist_v_y;
                        if total < mu {
                            mu = total;
                            self.ultima_distancia = total;
                            self.ultimo_ponto_encontro = v;
                        }
                    }
                }
            }
        }

        mu
    }

    fn incrementar_geracao(&mut self) {
        // Simples: usa o ID da busca anterior incrementado
        // Em uma implementação real, teríamos um campo geracao
        // Por simplicidade, zeramos os vetores
        self.fechado_ida.iter_mut().for_each(|g| *g = 0);
        self.fechado_volta.iter_mut().for_each(|g| *g = 0);
    }

    fn geracao_atual(&self) -> u32 {
        1 // Sempre 1 nesta simplificação
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csr::Grafo;
    use crate::types::InfoTrecho;

    #[test]
    fn test_dijkstra_bidirecional() {
        let trechos = vec![
            InfoTrecho { a: 0, b: 1, peso: 10 },
            InfoTrecho { a: 1, b: 2, peso: 20 },
        ];

        let mut grafo = Grafo::novo(3, 2);
        grafo.montar(&trechos);

        for i in 0..2 {
            grafo.set_estado(i, 1);
        }

        let componentes = grafo.calcular_componentes();
        let mut dijkstra = DijkstraBidirecional::novo(3, 20);
        let res = dijkstra.buscar(&grafo, 0, 2, &componentes);
        assert_eq!(res, Resposta::Ok);
    }
}
