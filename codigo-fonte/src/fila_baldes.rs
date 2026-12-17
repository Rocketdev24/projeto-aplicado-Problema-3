// Fila de baldes (algoritmo de Dial): O(1) por inserção/extração para Dijkstra com pesos pequenos

use crate::types::PontoId;

// Fila circular de baldes: cada balde é uma pilha de ids
// Invariante: todas as chaves na fila estão em [cursor, cursor + C]
pub struct FilaBaldes {
    baldes: Vec<Vec<PontoId>>,  // Cada balde é uma pilha
    ger_balde: Vec<u32>,         // Geração de cada balde (evita limpar O(C))
    geracao: u32,                // Geração atual
    cursor: u64,                 // Chave sendo processada
    total: u32,                  // Entradas vivas (incluindo obsoletas)
    mascara: usize,              // NB - 1, para operação & em vez de %
}

impl FilaBaldes {
    // Cria com capacidade para C (maior peso possível)
    pub fn nova(max_peso: u32, num_pontos: u32) -> Self {
        // NB = menor potência de 2 ≥ max_peso + 1
        let nb = (max_peso as usize + 1).next_power_of_two().max(16);

        Self {
            baldes: (0..nb).map(|_| Vec::with_capacity(num_pontos as usize / 10)).collect(),
            ger_balde: vec![0; nb],
            geracao: 1,
            cursor: 0,
            total: 0,
            mascara: nb - 1,
        }
    }

    // Inicializa para nova busca
    pub fn reiniciar(&mut self, chave_inicial: u64) {
        self.geracao += 1;
        if self.geracao == 0 {
            self.ger_balde.iter_mut().for_each(|g| *g = 0);
            self.geracao = 1;
        }
        self.cursor = chave_inicial;
        self.total = 0;
    }

    // Insere um ponto com chave (assume cursor ≤ chave ≤ cursor + C)
    pub fn inserir(&mut self, v: PontoId, chave: u64) {
        let b = (chave as usize) & self.mascara;

        // Inicializa balde se for a primeira vez nesta geração
        if self.ger_balde[b] != self.geracao {
            self.baldes[b].clear();
            self.ger_balde[b] = self.geracao;
        }

        self.baldes[b].push(v);
        self.total += 1;
    }

    // Encontra a menor chave sem extrair
    pub fn menor_chave(&mut self) -> Option<u64> {
        while self.total > 0 {
            let b = (self.cursor as usize) & self.mascara;

            if self.ger_balde[b] == self.geracao && !self.baldes[b].is_empty() {
                return Some(self.cursor);
            }

            self.cursor += 1;
        }
        None
    }

    // Extrai e devolve (ponto, chave)
    pub fn extrair(&mut self) -> Option<(PontoId, u64)> {
        let chave = self.menor_chave()?;
        let b = (chave as usize) & self.mascara;

        self.total -= 1;

        if let Some(v) = self.baldes[b].pop() {
            Some((v, chave))
        } else {
            self.extrair() // Encontra o próximo não-vazio
        }
    }

    // Número de baldes
    pub fn num_baldes(&self) -> usize {
        self.baldes.len()
    }

    // Para estatísticas
    pub fn baldes_vazios(&self) -> usize {
        self.baldes.iter().filter(|b| b.is_empty()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fila_baldes() {
        let mut fila = FilaBaldes::nova(100, 10);
        fila.reiniciar(0);

        // Insere alguns pontos em chaves diferentes
        fila.inserir(1, 5);
        fila.inserir(2, 10);
        fila.inserir(3, 5);

        // Extrai: deve vir primeiro o de chave 5
        let (v1, k1) = fila.extrair().unwrap();
        assert_eq!(k1, 5);

        let (v2, k2) = fila.extrair().unwrap();
        assert_eq!(k2, 5);

        let (v3, k3) = fila.extrair().unwrap();
        assert_eq!(k3, 10);

        assert!(fila.extrair().is_none());
    }
}
