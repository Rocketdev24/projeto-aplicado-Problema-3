// Tipos compartilhados em toda a solução

pub type PontoId = u32;
pub type TrechoId = u32;
pub type Peso = u32;
pub type UBSRank = u32;
pub const NENHUM: PontoId = u32::MAX;
pub const NENHUM_TRECHO: TrechoId = u32::MAX;

// Estados de um trecho
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoTrecho {
    AindaNaoExiste,
    Aberto,
    Alagado,
}

// Respostas dos comandos
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resposta {
    Ok,
    Duplicado,
    Invalido,
    NaoExiste,
    Ja,
    SemCaminho,
}

// Um comando já parseado e com resposta pré-calculada
#[derive(Debug, Clone)]
pub struct Operacao {
    pub tipo: TipoOperacao,
    pub resposta_fixa: Option<Resposta>, // Some = pré-calculada na pré-passada
}

#[derive(Debug, Clone)]
pub enum TipoOperacao {
    Ponto { ponto: PontoId, eh_ubs: bool },
    Trecho { a: PontoId, b: PontoId, peso: Peso, trecho_id: TrechoId },
    Alaga { trecho_id: TrechoId },
    Libera { trecho_id: TrechoId },
    Passos { a: PontoId, b: PontoId },
    Tempo { a: PontoId, b: PontoId },
    Rota { a: PontoId, b: PontoId },
    UbsProx { ponto: PontoId },
    Isolados,
}

// Informações sobre um trecho do grafo
#[derive(Debug, Clone, Copy)]
pub struct InfoTrecho {
    pub a: PontoId,
    pub b: PontoId,
    pub peso: Peso,
}

// Bit de bloqueio no peso
pub const BLOQUEIO: u32 = 1u32 << 31;

// Extrai o peso real sem o bit de bloqueio
pub fn peso_real(peso_com_bloqueio: u32) -> u32 {
    peso_com_bloqueio & !BLOQUEIO
}

// Verifica se está bloqueado
pub fn esta_bloqueado(peso_com_bloqueio: u32) -> bool {
    (peso_com_bloqueio & BLOQUEIO) != 0
}
