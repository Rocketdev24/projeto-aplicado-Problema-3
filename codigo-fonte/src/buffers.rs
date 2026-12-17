// Buffers reutilizáveis com geração: limpeza em O(1) em vez de O(V)

use crate::types::PontoId;

// Um rótulo para cada ponto: marca (geração), pai, distância
#[derive(Debug, Clone, Copy)]
pub struct Rotulo {
    pub marca: u32,      // Marca de geração
    pub pai: PontoId,    // Ponto anterior no caminho
    pub dist: u64,       // Distância
}

impl Default for Rotulo {
    fn default() -> Self {
        Self {
            marca: 0,
            pai: u32::MAX,
            dist: u64::MAX,
        }
    }
}

// Buffer de rótulos com geração
pub struct BufferRotulos {
    rotulos: Vec<Rotulo>,
    geracao: u32,
}

impl BufferRotulos {
    pub fn novo(num_pontos: u32) -> Self {
        Self {
            rotulos: vec![Rotulo::default(); num_pontos as usize],
            geracao: 1,
        }
    }

    // Começar nova busca: incrementa geração
    pub fn nova_busca(&mut self) {
        self.geracao += 1;
        if self.geracao == 0 {
            // Overflow: zera o buffer uma vez e recomeça
            self.rotulos.iter_mut().for_each(|r| r.marca = 0);
            self.geracao = 1;
        }
    }

    // Lê a distância de um ponto
    pub fn ler_dist(&self, v: PontoId) -> u64 {
        let r = &self.rotulos[v as usize];
        if r.marca == self.geracao {
            r.dist
        } else {
            u64::MAX // Infinito
        }
    }

    // Escreve distância e marca
    pub fn escrever_dist(&mut self, v: PontoId, dist: u64, pai: PontoId) {
        let r = &mut self.rotulos[v as usize];
        r.marca = self.geracao;
        r.dist = dist;
        r.pai = pai;
    }

    // Lê o pai de um ponto
    pub fn ler_pai(&self, v: PontoId) -> PontoId {
        self.rotulos[v as usize].pai
    }

    // Verifica se um ponto foi tocado nesta busca
    pub fn foi_tocado(&self, v: PontoId) -> bool {
        self.rotulos[v as usize].marca == self.geracao
    }

    pub fn tamanho(&self) -> usize {
        self.rotulos.len()
    }
}

// Fila simples para BFS (não circular, já que cada ponto entra no máximo 1 vez)
pub struct FilaBFS {
    fila: Vec<PontoId>,
    cabeca: usize,
}

impl FilaBFS {
    pub fn novo(capacidade: usize) -> Self {
        Self {
            fila: Vec::with_capacity(capacidade),
            cabeca: 0,
        }
    }

    pub fn limpar(&mut self) {
        self.fila.clear();
        self.cabeca = 0;
    }

    pub fn enfilar(&mut self, v: PontoId) {
        self.fila.push(v);
    }

    pub fn desfilar(&mut self) -> Option<PontoId> {
        if self.cabeca < self.fila.len() {
            let resultado = self.fila[self.cabeca];
            self.cabeca += 1;
            Some(resultado)
        } else {
            None
        }
    }

    pub fn vazia(&self) -> bool {
        self.cabeca >= self.fila.len()
    }

    // Retorna os pontos visitados (para depuração)
    pub fn visitados(&self) -> &[PontoId] {
        &self.fila[..self.cabeca.min(self.fila.len())]
    }

    pub fn tamanho(&self) -> usize {
        self.fila.len() - self.cabeca
    }
}

// Rascunho de uma busca: agrupa tudo que uma thread do Rayon precisa
pub struct Rascunho {
    pub rotulos_ida: BufferRotulos,
    pub rotulos_volta: BufferRotulos,
    pub fila_ida: FilaBFS,
    pub fila_volta: FilaBFS,
}

impl Rascunho {
    pub fn novo(num_pontos: u32) -> Self {
        Self {
            rotulos_ida: BufferRotulos::novo(num_pontos),
            rotulos_volta: BufferRotulos::novo(num_pontos),
            fila_ida: FilaBFS::novo(num_pontos as usize),
            fila_volta: FilaBFS::novo(num_pontos as usize),
        }
    }

    pub fn limpar(&mut self) {
        self.fila_ida.limpar();
        self.fila_volta.limpar();
    }

    pub fn nova_busca(&mut self) {
        self.rotulos_ida.nova_busca();
        self.rotulos_volta.nova_busca();
        self.limpar();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buffer_rotulos() {
        let mut buf = BufferRotulos::novo(5);
        buf.nova_busca();

        // Inicialmente tudo é infinito
        assert_eq!(buf.ler_dist(0), u64::MAX);

        // Escreve uma distância
        buf.escrever_dist(0, 42, u32::MAX);
        assert_eq!(buf.ler_dist(0), 42);

        // Nova busca: distâncias antigas viram infinito
        buf.nova_busca();
        assert_eq!(buf.ler_dist(0), u64::MAX);
    }

    #[test]
    fn test_fila_bfs() {
        let mut fila = FilaBFS::novo(10);
        fila.enfilar(1);
        fila.enfilar(2);
        fila.enfilar(3);

        assert_eq!(fila.desfilar(), Some(1));
        assert_eq!(fila.desfilar(), Some(2));
        assert_eq!(fila.desfilar(), Some(3));
        assert_eq!(fila.desfilar(), None);
    }
}
