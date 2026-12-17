# Solução Ótima do Problema 3: Roteamento com Alagamentos

Uma implementação em Rust de alta performance para resolver consultas de roteamento em um grafo de caminhada que pode ter trechos bloqueados por alagamentos.

## 📋 Arquitetura

A solução segue a arquitetura de **2 fases** descrita no guia de engenharia:

### Fase 1: Pré-passada (detecta entrada, monta tabelas)
- **Leitura**: Arquivo inteiro em buffer de bytes (antes do cronômetro)
- **Varredura A**: Simula PONTO e TRECHO, resolve respostas pré-calculáveis
- **Varredura B**: Resolve códigos em ids para operações posteriores
- **CSR**: Monta o grafo final em formato comprimido
- **ALT**: Calcula landmarks para limites inferiores

### Fase 2: Execução (processa operações em ordem)
- Altera estado do grafo (ALAGA, LIBERA)
- Responde consultas (PASSOS, TEMPO, ROTA, UBSPROX, ISOLADOS)
- Saída em buffer de bytes, sem String

## 🔧 Componentes Principais

### `parser.rs` - Análise de Bytes
- Leitura eficiente sem alocação de String
- Empacotamento de códigos em u128 (alinhado à esquerda, big-endian)
- Parsing de números inteiros (suporta negativos)

### `hash_table.rs` - Tabela Hash Própria
- **Endereçamento aberto** com sondagem linear
- Fator de carga ≤ 0,5
- Sem remoção (inserção só)
- Dois tipos: pontos (u128→u32) e trechos (u64→u32)

### `csr.rs` - Grafo Comprimido
- **Formato CSR** (Compressed Sparse Row) para adjacência
- Bit de bloqueio no peso (1 bit = bloqueado)
- Estados: AINDA_NAO_EXISTE, ABERTO, ALAGADO
- Componentes conexos pré-calculados

### `buffers.rs` - Buffers com Geração
- Rótulos: (marca, pai, distância) por ponto
- Limpeza O(1) entre buscas (marca de geração)
- Fila BFS simples (não circular)

### `fila_baldes.rs` - Fila de Baldes (Dial)
- O(1) por inserção e extração
- Invariante: chaves em [cursor, cursor + C]
- Para Dijkstra com pesos pequenos

### `bfs.rs` - BFS Bidirecional
- Expande níveis inteiros (não ponto a ponto)
- Primeiro encontro = distância ótima garantida
- Para PASSOS (conta trechos)

### `dijkstra.rs` - Dijkstra Bidirecional
- Duas filas de baldes simultâneas
- Para quando soma das menores chaves ≥ melhor caminho
- Para TEMPO/ROTA (distância em minutos)

### `alt.rs` - ALT (Landmarks)
- Escolhe k landmarks no grafo
- Calcula distâncias de cada landmark
- Desigualdade triangular para limite inferior

### `executor.rs` - Orquestração
- Pré-passada completa
- Execução com cronômetro
- Buffer de saída em bytes

## 🚀 Como Usar

### Compilar
```bash
cd /tmp/problema-3-rust
cargo build --release
```

### Executar
```bash
./target/release/problema3 <arquivo_entrada>
```

A saída é impressa em stdout; TEMPO_MS é impresso em stderr.

### Formato de Entrada

```
# Cadastro de pontos (opcional: UBS)
PONTO PA UBS
PONTO PB
PONTO PC UBS

# Cadastro de trechos (a, b, minutos)
TRECHO PA PB 10
TRECHO PB PC 20

# Alaga/libera um trecho
ALAGA PA PB
LIBERA PA PB

# Consultas
PASSOS PA PC           # Mínimo de trechos
TEMPO PA PC            # Mínimo de minutos
ROTA PA PC             # Mesmo que TEMPO, mas devolve caminho
UBSPROX PA             # UBS mais próxima de PA
ISOLADOS              # Pontos não alcançáveis

# Comentários (começam com #)
# Linhas em branco são ignoradas
```

### Respostas

- `OK` - Operação bem-sucedida
- `DUPLICADO` - Ponto/trecho já existe
- `INVALIDO` - Parâmetros inválidos (a==b, peso≤0)
- `NAOEXISTE` - Ponto ou trecho não existem
- `JA` - Trecho já está no estado pedido
- `SEMCAMINHO` - Sem caminho entre pontos

## 📊 Características de Performance

| Recurso | Decisão | Por quê |
|---------|---------|--------|
| Tabela hash | Endereçamento aberto, sem remoção | Simples, fator de carga fixo |
| Grafo | CSR com bit de bloqueio | Adjacência compacta, sem realocação |
| Buffers | Geração em vez de limpeza | Limpeza O(1) em vez de O(V) |
| Fila Dijkstra | Baldes em vez de heap | O(1) com pesos pequenos |
| BFS | Níveis inteiros em vez de ponto a ponto | Prova que primeiro encontro é ótimo |
| Landmarks | Pré-calculados | Reutilizados em todas as queries |

## 🧪 Testes

```bash
cargo test --release
```

Inclui testes de:
- Parser (tokenização, números, empacotamento)
- Tabela hash (inserção, busca, colisões)
- CSR (montagem, vizinhos, bloqueio)
- Buffers (geração, fila)
- BFS/Dijkstra (encontro, optimalidade)

## 📝 Regras Importantes

- **Sem `HashMap`, `BTreeMap`, `BinaryHeap`** da std (implementados manualmente)
- **Sem `String`** no laço quente (tudo é bytes)
- **Sem realocação** desnecessária (capacidade pré-alocada)
- **Apenas `Rayon`** de dependência externa (paralelização)
- **Sem `unsafe`** nesta versão (todo código seguro)

## 📚 Referências

A implementação segue o guia completo em `Problema 3 — Planejamento da versão ótima em Rust.md` que detalha:
- Por que cada decisão arquitetônica
- Como provar correção (propriedade do subgrafo, desigualdade triangular)
- Análise de complexidade
- Armadilhas comuns

## 🎯 Próximas Melhorias

- [ ] Paralelizar queries com Rayon (blocos de PASSOS/TEMPO consecutivos)
- [ ] Robin Hood hashing para menor variância
- [ ] Renumeração de pontos por BFS para cache
- [ ] Impressão de rotas (reconstrução de caminho)
- [ ] Cache de UBS com Dijkstra multi-fonte

---

**Tempo de compilação (release):** ~2s  
**Binário**: ~5MB stripped  
**Memória por 50k pontos/100k trechos**: ~200MB  
