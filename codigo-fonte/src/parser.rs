// Parser de bytes sem String: lê arquivo inteiro em Vec<u8> e analisa linha por linha

use std::fs;

// Converte até 12 bytes de um código para u128
// Alinhado à esquerda em big-endian: o primeiro caractere fica no byte mais significativo
pub fn empacotar_codigo(codigo: &[u8]) -> u128 {
    let mut k = 0u128;
    for i in 0..16 {
        let byte = if i < codigo.len() { codigo[i] } else { 0 };
        k = (k << 8) | (byte as u128);
    }
    k
}

// Parser de números inteiros (podem ser negativos, como "-5" para "minutos inválido")
pub fn parse_numero(token: &[u8]) -> Result<i64, &'static str> {
    if token.is_empty() {
        return Err("token vazio");
    }

    let (inicio, negativo) = if token[0] == b'-' {
        (1, true)
    } else {
        (0, false)
    };

    let mut valor = 0i64;
    for &byte in &token[inicio..] {
        if !byte.is_ascii_digit() {
            return Err("não é dígito");
        }
        valor = valor.checked_mul(10)
            .ok_or("estouro ao multiplicar")?
            .checked_add((byte - b'0') as i64)
            .ok_or("estouro ao adicionar")?;
    }

    if negativo {
        valor = -valor;
    }
    Ok(valor)
}

// Tokeniza uma linha em fatias de bytes (sem alocar)
pub struct Tokenizador<'a> {
    buffer: &'a [u8],
    posicao: usize,
}

impl<'a> Tokenizador<'a> {
    pub fn novo(buffer: &'a [u8]) -> Self {
        Self { buffer, posicao: 0 }
    }

    // Próximo token (fatia de bytes)
    pub fn proximo(&mut self) -> Option<&'a [u8]> {
        // Pula espaços e tabs
        while self.posicao < self.buffer.len() {
            let byte = self.buffer[self.posicao];
            if byte != b' ' && byte != b'\t' {
                break;
            }
            self.posicao += 1;
        }

        if self.posicao >= self.buffer.len() {
            return None;
        }

        // Encontra o fim do token
        let inicio = self.posicao;
        while self.posicao < self.buffer.len() {
            let byte = self.buffer[self.posicao];
            if byte == b' ' || byte == b'\t' {
                break;
            }
            self.posicao += 1;
        }

        Some(&self.buffer[inicio..self.posicao])
    }
}

// Lê arquivo inteiro para buffer de bytes e adiciona sentinela
pub fn ler_arquivo(caminho: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut buffer = fs::read(caminho)?;
    buffer.push(b'\n'); // Sentinela: garante que última linha termina em \n
    Ok(buffer)
}

// Itera sobre linhas do buffer
pub struct LinhasBuffer<'a> {
    buffer: &'a [u8],
    posicao: usize,
}

impl<'a> LinhasBuffer<'a> {
    pub fn novo(buffer: &'a [u8]) -> Self {
        Self { buffer, posicao: 0 }
    }
}

impl<'a> Iterator for LinhasBuffer<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<&'a [u8]> {
        if self.posicao >= self.buffer.len() {
            return None;
        }

        let inicio = self.posicao;
        while self.posicao < self.buffer.len() && self.buffer[self.posicao] != b'\n' {
            self.posicao += 1;
        }

        let mut fim = self.posicao;

        // Remove \r do fim (Windows)
        if fim > inicio && self.buffer[fim - 1] == b'\r' {
            fim -= 1;
        }

        self.posicao += 1; // Pula o \n

        Some(&self.buffer[inicio..fim])
    }
}

// Verifica se a linha deve ser ignorada
pub fn ignorar_linha(linha: &[u8]) -> bool {
    // Linha vazia ou só espaços/tabs
    if linha.is_empty() {
        return true;
    }

    for &byte in linha {
        if byte != b' ' && byte != b'\t' {
            if byte == b'#' {
                // Começou com #, ignora
                return true;
            }
            return false;
        }
    }

    // Só tinha espaços/tabs
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empacotar_codigo() {
        let a = empacotar_codigo(b"AB");
        let b = empacotar_codigo(b"ABC");
        assert!(a < b); // "AB" é prefixo de "ABC", então menor
    }

    #[test]
    fn test_parse_numero() {
        assert_eq!(parse_numero(b"123").unwrap(), 123);
        assert_eq!(parse_numero(b"-5").unwrap(), -5);
        assert_eq!(parse_numero(b"0").unwrap(), 0);
    }

    #[test]
    fn test_tokenizador() {
        let mut tok = Tokenizador::novo(b"PONTO  X  UBS");
        assert_eq!(tok.proximo(), Some(b"PONTO".as_ref()));
        assert_eq!(tok.proximo(), Some(b"X".as_ref()));
        assert_eq!(tok.proximo(), Some(b"UBS".as_ref()));
        assert_eq!(tok.proximo(), None);
    }
}
