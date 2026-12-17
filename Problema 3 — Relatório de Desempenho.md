#faculdade/projeto-aplicado-3

[[Projeto Aplicado 3]] · [[Problema 3 - Quando chove, por onde se chega à UBS]] · [[Problema 3 — Explicação da ideia (texto corrido)]]

# Relatório de Desempenho — Problema 3 (Roteamento com Alagamentos)

## Resumo

Este relatório mede tempo de execução e consumo de memória da implementação em Rust do Problema 3, usando os quatro arquivos de carga oficiais da disciplina, pasta `material_alunos_P3_v3-2` (aproximadamente 1.000, 5.000, 20.000 e 50.000 pontos) — esta é a versão correta do material de medição, e os valores finais abaixo vêm dela. Cada carga foi executada 5 vezes em modo release com o computador livre de outros aplicativos abertos; os valores abaixo são médias e desvios padrão dessas repetições, medidos diretamente no binário compilado — nenhum número foi estimado ou extrapolado.

## 1. Metodologia

**Ambiente de medição.** Apple M3, 16 GB de RAM, macOS 26.7.3 (arm64). Binário compilado com `cargo build --release` (Rust 1.94.0, toolchain Homebrew).

**Dados de entrada.** Os quatro arquivos de carga da pasta oficial `material_alunos_P3_v3-2/cargas/` (`carga_01000.txt`, `carga_05000.txt`, `carga_20000.txt`, `carga_50000.txt`), descritos no `LEIA-ME.txt` dessa pasta como "os arquivos das medições do relatório". O tamanho de cada um, em linhas de operação do arquivo de entrada, está na tabela de resultados.

**Procedimento.** Para cada arquivo, o binário foi executado 5 vezes com `/usr/bin/time -l`, descartando a saída padrão (`> /dev/null`) para que o tempo medido reflita o processamento e não a escrita no terminal, com o computador sem outros aplicativos abertos. Dois tempos foram coletados por execução:

- **Tempo de parede (externo):** campo `real` do `/usr/bin/time`, do início ao fim do processo.
- **TEMPO_MS (interno):** o tempo que o próprio programa reporta, medido com `Instant` entre o fim da leitura do arquivo e o fim da execução das operações — ou seja, inclui a pré-passada mas exclui a leitura do arquivo para a memória, conforme a documentação do projeto.

A memória foi medida pelo campo `peak memory footprint` do mesmo utilitário (métrica específica do macOS, mais precisa que o `maximum resident set size` para este fim).

**Verificação de corretude prévia.** Antes de medir desempenho, a saída do binário para o arquivo oficial `pequeno.txt` foi comparada com `pequeno_esperado.txt` via `diff`: nenhuma diferença encontrada.

## 2. Resultados

| Tamanho da carga | Operações no arquivo | Tempo médio (ms) | Desvio padrão (ms) | Desvio relativo | Memória de pico média (MB) | Desvio padrão (MB) | Vazão (operações/s) |
| ---------------- | -------------------- | ---------------- | ------------------ | --------------- | -------------------------- | ------------------ | ------------------- |
| ~1.000 pontos    | 3.311                | 22,0             | 1,5                | 7,0%            | 1,78                       | 0,02               | ≈ 150.500           |
| ~5.000 pontos    | 15.007               | 663,0            | 14,2               | 2,1%            | 4,03                       | 0,03               | ≈ 22.635            |
| ~20.000 pontos   | 58.880               | 3.860,4          | 49,7               | 1,3%            | 10,03                      | 0,01               | ≈ 15.252            |
| ~50.000 pontos   | 147.156              | 24.416,0         | 191,0              | 0,8%            | 23,37                      | 0,17               | ≈ 6.027             |

*(n = 5 repetições por tamanho, computador sem outros aplicativos abertos, dados de `material_alunos_P3_v3-2`; tempo = TEMPO_MS interno, que coincidiu em todas as execuções com o `real` externo arredondado ao centésimo de segundo.)*

## 3. Discussão

**Memória.** O crescimento é sublinear em relação ao número de operações: de ~1.000 para ~50.000 pontos, as operações aumentam ≈44,4× e a memória de pico aumenta ≈13,1× (1,78 MB → 23,37 MB). Isso é consistente com o desenho descrito para o projeto — grafo em CSR (vetores contíguos, sem ponteiro por aresta) e estado de alagamento guardado em um bit do próprio peso, em vez de estruturas por-trecho.

**Tempo.** O crescimento do tempo é claramente **super-linear**: entre o menor e o maior arquivo, as operações aumentam ≈44,4× e o tempo aumenta ≈1.110×. Ajustando uma lei de potência simples entre esses dois pontos (tempo ∝ nᵏ), o expoente observado é k ≈ 1,85 — mais perto de quadrático do que do O(V + E + D) por busca que o desenho do projeto pretende para cada consulta individual. A razão de crescimento também não é constante entre os saltos (30,1× de tempo para 4,5× de operações entre 1.000 e 5.000; depois 5,8× e 6,3× nos saltos seguintes), o que sugere que o custo não vem de uma única busca ficando mais cara, e sim de algo que se repete com mais frequência ou fica mais caro por operação conforme o arquivo cresce — por exemplo, o número de vezes que o cache de UBS precisa ser reconstruído versus remendado, ou quantas consultas caem no caminho mais lento (ALT) em vez do bidirecional. Este relatório não teve uma etapa de *profiling* interno por função, então essa é uma leitura dos números medidos, não uma causa confirmada — identificar exatamente qual etapa domina o tempo total exigiria instrumentar o programa por fase (pré-passada, buscas, manutenção do cache de UBS) e mediria um experimento à parte.

**Variabilidade.** Com o computador sem outros aplicativos abertos, o desvio relativo ficou baixo em todos os tamanhos: 7,0% em 1.000 pontos, 2,1% em 5.000, 1,3% em 20.000 e 0,8% em 50.000 — a carga maior, que em uma medição anterior (feita com outros programas rodando em segundo plano) havia chegado a 4,4% de desvio relativo, ficou estável e previsível depois de fechar os outros aplicativos.

## 4. Limitações

- Medição em uma única máquina, sem repetição em hardware diferente.
- Sem *profiling* por fase: os números mostram o tempo total, não onde ele é gasto.
- 5 repetições por tamanho; suficiente para um desvio relativo baixo (≤7%) nesta rodada, mas mais repetições apertariam ainda mais o intervalo de confiança.
- As quatro cargas testadas vêm do mesmo gerador (mesmo tipo de bairro fictício); o comportamento pode variar com uma proporção diferente de alagamentos, consultas `ROTA`/`ALT` ou tamanho de bairro desconectado.

## 5. Conclusão

Na configuração testada, o programa processa a carga de ~50.000 pontos (147 mil operações) em aproximadamente 24,4 segundos e 23,4 MB de memória de pico — dentro do que se espera de um programa de linha de comando em Rust para esse volume de dados. O consumo de memória escala bem (sublinear), confirmando que as escolhas de estrutura de dados (CSR, estado por bit) cumprem o papel pretendido. Já o tempo escala de forma super-linear (k ≈ 1,85), o que é o ponto a investigar antes de considerar o desempenho encerrado: a direção mais natural, a partir destes dados, é medir separadamente o tempo da pré-passada, das buscas e da manutenção do cache de UBS em cada tamanho de carga, para achar qual delas cresce mais rápido que as outras.
