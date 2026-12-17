// Grafo em CSR (Compressed Sparse Row): adjacência compacta com estado no peso

use crate::types::{PontoId, TrechoId, Peso, InfoTrecho, BLOQUEIO, peso_real, esta_bloqueado};

// Uma semi-aresta: vizinho e peso (com possível bit de bloqueio)
#[derive(Debug, Clone, Copy)]
pub struct SemiAresta {
    pub destino: PontoId,
    pub peso_estado: Peso, // Bit 31 = bloqueado; bits 0-30 = peso
}

// Representa o grafo em formato CSR
pub struct Grafo {
    pub num_pontos: PontoId,
    pub num_trechos: TrechoId,

    // Vetores CSR
    pub inicio: Vec<u32>,        // inicio[u]..inicio[u+1] são as semi-arestas de u
    pub semi_arestas: Vec<SemiAresta>, // Todas as semi-arestas

    pub posicoes: Vec<[u32; 2]>, // As duas posições em semi_arestas de cada trecho
    pub pontas: Vec<(PontoId, PontoId)>, // (a, b) de cada trecho
    pub estado: Vec<u32>,        // Estado de cada trecho (0=ainda não existe, 1=aberto, 2=alagado)

    pub soma_pesos: u64,         // Soma de todos os pesos para verificar overflow
}

impl Grafo {
    // Cria grafo vazio
    pub fn novo(num_pontos: u32, num_trechos: u32) -> Self {
        Self {
            num_pontos,
            num_trechos,
            inicio: vec![0; (num_pontos + 1) as usize],
            semi_arestas: Vec::new(),
            posicoes: vec![[0; 2]; num_trechos as usize],
            pontas: vec![(0, 0); num_trechos as usize],
            estado: vec![0; num_trechos as usize], // 0 = AINDA_NAO_EXISTE
            soma_pesos: 0,
        }
    }

    // Monta o CSR a partir de uma lista de trechos
    pub fn montar(&mut self, trechos: &[InfoTrecho]) {
        let num_pontos = self.num_pontos as usize;
        let _num_trechos = trechos.len();

        // Passo 1: contar graus
        let mut graus = vec![0u32; num_pontos];
        for trecho in trechos {
            graus[trecho.a as usize] += 1;
            graus[trecho.b as usize] += 1;
        }

        // Passo 2: somas de prefixo
        let mut posicao_atual = 0u32;
        for u in 0..=num_pontos {
            self.inicio[u] = posicao_atual;
            if u < num_pontos {
                posicao_atual += graus[u];
            }
        }
        let total_semi_arestas = posicao_atual as usize;

        // Passo 3: alocar semi-arestas
        self.semi_arestas = vec![SemiAresta { destino: 0, peso_estado: 0 }; total_semi_arestas];
        let mut cursores = self.inicio[..num_pontos].to_vec();

        // Passo 4: distribuir
        for (trecho_id, trecho) in trechos.iter().enumerate() {
            let a = trecho.a as usize;
            let b = trecho.b as usize;
            let peso = trecho.peso;

            // Verifica se o peso cabe em u32
            assert!(peso < (1u32 << 31), "Peso muito grande: {}", peso);

            // Semi-aresta de a para b (inicialmente bloqueada)
            let pos_a = cursores[a] as usize;
            self.semi_arestas[pos_a] = SemiAresta {
                destino: trecho.b,
                peso_estado: peso | BLOQUEIO,
            };
            self.posicoes[trecho_id][0] = cursores[a];
            cursores[a] += 1;

            // Semi-aresta de b para a (inicialmente bloqueada)
            let pos_b = cursores[b] as usize;
            self.semi_arestas[pos_b] = SemiAresta {
                destino: trecho.a,
                peso_estado: peso | BLOQUEIO,
            };
            self.posicoes[trecho_id][1] = cursores[b];
            cursores[b] += 1;

            // Guarda as pontas e estado
            self.pontas[trecho_id] = (trecho.a, trecho.b);
            self.soma_pesos += peso as u64;
        }
    }

    // Retorna os vizinhos abertos de um ponto
    pub fn vizinhos_abertos(&self, u: PontoId) -> impl Iterator<Item = (PontoId, Peso)> + '_ {
        let inicio = self.inicio[u as usize] as usize;
        let fim = self.inicio[u as usize + 1] as usize;

        self.semi_arestas[inicio..fim]
            .iter()
            .filter(|semi| !esta_bloqueado(semi.peso_estado))
            .map(|semi| (semi.destino, peso_real(semi.peso_estado)))
    }

    // Muda o estado de um trecho (desbloqueia/bloqueia as semi-arestas)
    pub fn set_estado(&mut self, trecho_id: TrechoId, novo_estado: u32) {
        let posicoes = self.posicoes[trecho_id as usize];
        let peso = peso_real(self.semi_arestas[posicoes[0] as usize].peso_estado);

        self.estado[trecho_id as usize] = novo_estado;

        let novo_peso = if novo_estado == 0 || novo_estado == 2 {
            // AINDA_NAO_EXISTE ou ALAGADO: bloqueia
            peso | BLOQUEIO
        } else {
            // ABERTO: desbloqueia
            peso & !BLOQUEIO
        };

        self.semi_arestas[posicoes[0] as usize].peso_estado = novo_peso;
        self.semi_arestas[posicoes[1] as usize].peso_estado = novo_peso;
    }

    // Calcula a maior distância possível (soma de todos os pesos)
    pub fn distancia_maxima(&self) -> u64 {
        self.soma_pesos
    }

    // Calcula componentes conexos usando BFS no grafo final
    pub fn calcular_componentes(&self) -> Vec<u32> {
        let mut componente = vec![u32::MAX; self.num_pontos as usize];
        let mut comp_id = 0u32;

        for inicio in 0..self.num_pontos {
            if componente[inicio as usize] != u32::MAX {
                continue;
            }

            // BFS a partir de `inicio`
            let mut fila = vec![inicio];
            let mut cabeça = 0usize;
            componente[inicio as usize] = comp_id;

            while cabeça < fila.len() {
                let u = fila[cabeça];
                cabeça += 1;

                // Percorre vizinhos abertos
                for (v, _) in self.vizinhos_abertos(u) {
                    if componente[v as usize] == u32::MAX {
                        componente[v as usize] = comp_id;
                        fila.push(v);
                    }
                }
            }

            comp_id += 1;
        }

        componente
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_csr_construcao() {
        let trechos = vec![
            InfoTrecho { a: 0, b: 1, peso: 10 },
            InfoTrecho { a: 1, b: 2, peso: 20 },
        ];

        let mut grafo = Grafo::novo(3, 2);
        grafo.montar(&trechos);

        // Verifica as estruturas
        assert_eq!(grafo.num_pontos, 3);
        assert_eq!(grafo.num_trechos, 2);
    }
}
