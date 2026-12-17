// Tabela hash própria: endereçamento aberto com sondagem linear
// Fator de carga ≤ 0,5; sem remoção (pontos e trechos só são criados)

// Função de hash: mistura bem para distribuição uniforme
fn mistura_hash(mut x: u64) -> u64 {
    // SplitMix64: cada bit depende de todos
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58476d1ce4e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

// Hash para u128: mistura os 64 bits altos com os baixos
fn hash_u128(x: u128) -> u64 {
    let alto = (x >> 64) as u64;
    let baixo = x as u64;
    let misturado = alto ^ baixo.wrapping_mul(0x85ebca6b4c476b6d);
    mistura_hash(misturado)
}

// Hash para u64 (par de ids)
fn hash_u64(x: u64) -> u64 {
    mistura_hash(x)
}

// Tabela de pontos: código (u128) -> id (u32)
pub struct TabelaPontos {
    chaves: Vec<u128>,  // 0 = vazio
    valores: Vec<u32>,  // ids dos pontos
    mascara: usize,     // m - 1, para operação & em vez de %
}

impl TabelaPontos {
    pub fn nova(capacidade_estimada: usize) -> Self {
        // Capacidade = menor potência de 2 ≥ 2 * estimativa
        let cap_minima = (capacidade_estimada * 2).next_power_of_two();
        let cap = cap_minima.max(16);

        Self {
            chaves: vec![0u128; cap],
            valores: vec![0u32; cap],
            mascara: cap - 1,
        }
    }

    // Procura ou insere; devolve (id, foi_inserido)
    pub fn procurar_ou_inserir(&mut self, codigo: u128, novo_id: u32) -> (u32, bool) {
        if codigo == 0 {
            panic!("Código inválido: 0");
        }

        let hash = hash_u128(codigo);
        let mut i = (hash as usize) & self.mascara;

        loop {
            if self.chaves[i] == 0 {
                // Posição vazia: insere
                self.chaves[i] = codigo;
                self.valores[i] = novo_id;
                return (novo_id, true);
            }

            if self.chaves[i] == codigo {
                // Já existia
                return (self.valores[i], false);
            }

            // Colisão: próxima posição
            i = (i + 1) & self.mascara;
        }
    }

    // Apenas busca (nunca insere)
    pub fn buscar(&self, codigo: u128) -> Option<u32> {
        if codigo == 0 {
            return None;
        }

        let hash = hash_u128(codigo);
        let mut i = (hash as usize) & self.mascara;

        loop {
            if self.chaves[i] == 0 {
                return None;
            }

            if self.chaves[i] == codigo {
                return Some(self.valores[i]);
            }

            i = (i + 1) & self.mascara;
        }
    }

    pub fn tamanho(&self) -> usize {
        self.chaves.len()
    }
}

// Tabela de trechos: par de ids (u64) -> id do trecho (u32)
pub struct TabelaTrechos {
    chaves: Vec<u64>,  // 0 = vazio
    valores: Vec<u32>, // ids dos trechos
    mascara: usize,
}

impl TabelaTrechos {
    pub fn nova(capacidade_estimada: usize) -> Self {
        let cap_minima = (capacidade_estimada * 2).next_power_of_two();
        let cap = cap_minima.max(16);

        Self {
            chaves: vec![0u64; cap],
            valores: vec![0u32; cap],
            mascara: cap - 1,
        }
    }

    // Normaliza a chave do trecho (min, max)
    fn normalizar_trecho(a: u32, b: u32) -> u64 {
        let min = a.min(b);
        let max = a.max(b);
        ((min as u64) << 32) | (max as u64)
    }

    pub fn procurar_ou_inserir(&mut self, a: u32, b: u32, novo_id: u32) -> (u32, bool) {
        let chave = Self::normalizar_trecho(a, b);

        // Chave nunca é zero pois a ≠ b em um trecho válido
        if chave == 0 {
            panic!("Trecho inválido");
        }

        let hash = hash_u64(chave);
        let mut i = (hash as usize) & self.mascara;

        loop {
            if self.chaves[i] == 0 {
                self.chaves[i] = chave;
                self.valores[i] = novo_id;
                return (novo_id, true);
            }

            if self.chaves[i] == chave {
                return (self.valores[i], false);
            }

            i = (i + 1) & self.mascara;
        }
    }

    pub fn buscar(&self, a: u32, b: u32) -> Option<u32> {
        let chave = Self::normalizar_trecho(a, b);

        let hash = hash_u64(chave);
        let mut i = (hash as usize) & self.mascara;

        loop {
            if self.chaves[i] == 0 {
                return None;
            }

            if self.chaves[i] == chave {
                return Some(self.valores[i]);
            }

            i = (i + 1) & self.mascara;
        }
    }

    pub fn tamanho(&self) -> usize {
        self.chaves.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tabela_pontos() {
        let mut tbl = TabelaPontos::nova(10);

        let cod_a = 0x4100000000000000u128; // "A" com 15 zeros
        let cod_b = 0x4200000000000000u128; // "B" com 15 zeros

        let (id_a, inserido_a) = tbl.procurar_ou_inserir(cod_a, 0);
        assert!(inserido_a);
        assert_eq!(id_a, 0);

        let (id_a2, inserido_a2) = tbl.procurar_ou_inserir(cod_a, 0);
        assert!(!inserido_a2);
        assert_eq!(id_a2, 0);

        let resultado = tbl.buscar(cod_a);
        assert_eq!(resultado, Some(0));

        let resultado_b = tbl.buscar(cod_b);
        assert_eq!(resultado_b, None);
    }

    #[test]
    fn test_tabela_trechos() {
        let mut tbl = TabelaTrechos::nova(10);

        let (id1, ins1) = tbl.procurar_ou_inserir(5, 10, 0);
        assert!(ins1);

        let (id2, ins2) = tbl.procurar_ou_inserir(10, 5, 0); // Ordem invertida
        assert!(!ins2);
        assert_eq!(id1, id2); // Mesmo trecho

        let resultado = tbl.buscar(5, 10);
        assert_eq!(resultado, Some(0));
    }
}
