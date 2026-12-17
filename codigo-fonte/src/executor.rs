// Executor: orquestra a pré-passada e a execução

use std::time::Instant;
use std::collections::HashMap;
use crate::types::*;
use crate::parser::{ler_arquivo, LinhasBuffer, Tokenizador, ignorar_linha, empacotar_codigo, parse_numero};
use crate::hash_table::{TabelaPontos, TabelaTrechos};
use crate::csr::Grafo;
use crate::alt::ALT;
use crate::bfs::BFSBidirecional;
use crate::dijkstra::DijkstraBidirecional;

pub struct Executor {
    operacoes: Vec<Operacao>,
    grafo: Grafo,
    existe: Vec<bool>,               // Quais pontos foram criados
    estado_trechos: Vec<EstadoTrecho>,
    componentes: Vec<u32>,
    alt: ALT,
    resposta_buffer: Vec<u8>,
    id_para_codigo: Vec<u128>,       // Mapeia id de volta para código
    eh_ubs: Vec<bool>,               // Quais pontos são UBS
    nomes_ubs: HashMap<u32, Vec<u8>>, // ID para nome de UBS
}

impl Executor {
    pub fn nova() -> Self {
        Self {
            operacoes: Vec::new(),
            grafo: Grafo::novo(0, 0),
            existe: Vec::new(),
            estado_trechos: Vec::new(),
            componentes: Vec::new(),
            alt: ALT::calcular(&Grafo::novo(0, 0), 0),
            resposta_buffer: Vec::with_capacity(1_000_000),
            id_para_codigo: Vec::new(),
            eh_ubs: Vec::new(),
            nomes_ubs: HashMap::new(),
        }
    }

    // Lê o arquivo e faz a pré-passada
    pub fn pre_passada(&mut self, caminho: &str) -> Result<(), Box<dyn std::error::Error>> {
        let buffer = ler_arquivo(caminho)?;

        // Conta PONTO e TRECHO
        let mut num_pontos_estimado = 0u32;
        let mut num_trechos_estimado = 0u32;

        for linha in LinhasBuffer::novo(&buffer) {
            if ignorar_linha(linha) {
                continue;
            }

            let mut tok = Tokenizador::novo(linha);
            if let Some(cmd) = tok.proximo() {
                match cmd {
                    b"PONTO" => num_pontos_estimado += 1,
                    b"TRECHO" => num_trechos_estimado += 1,
                    _ => {}
                }
            }
        }

        // Tabelas hash
        let mut tabela_pontos = TabelaPontos::nova(num_pontos_estimado as usize);
        let mut tabela_trechos = TabelaTrechos::nova(num_trechos_estimado as usize);

        // Varredura A: simula PONTO e TRECHO
        let mut trechos_lista = Vec::new();
        let mut pontos_reais_count = 0u32;
        self.operacoes.clear();

        for linha in LinhasBuffer::novo(&buffer) {
            if ignorar_linha(linha) {
                continue;
            }

            let mut tok = Tokenizador::novo(linha);
            let cmd = match tok.proximo() {
                Some(c) => c,
                None => continue,
            };

            match cmd {
                b"PONTO" => {
                    let codigo_token = match tok.proximo() {
                        Some(c) => c,
                        None => continue,
                    };
                    let codigo = empacotar_codigo(codigo_token);

                    let eh_ubs_flag = matches!(tok.proximo(), Some(b"UBS"));
                    let proximo_id = pontos_reais_count;
                    let (id, foi_inserido) = tabela_pontos.procurar_ou_inserir(codigo, proximo_id);

                    let resposta = if foi_inserido {
                        // Guarda mapeamento id -> código e marca se é UBS
                        self.id_para_codigo.push(codigo);
                        self.eh_ubs.push(eh_ubs_flag);
                        if eh_ubs_flag {
                            let nome = codigo_token.to_vec();
                            self.nomes_ubs.insert(id, nome);
                        }
                        pontos_reais_count += 1;
                        Resposta::Ok
                    } else {
                        Resposta::Duplicado
                    };

                    self.operacoes.push(Operacao {
                        tipo: TipoOperacao::Ponto { ponto: id, eh_ubs: eh_ubs_flag },
                        resposta_fixa: Some(resposta),
                    });
                }
                b"TRECHO" => {
                    let cod_a = match tok.proximo().map(empacotar_codigo) {
                        Some(c) => c,
                        None => continue,
                    };

                    let cod_b = match tok.proximo().map(empacotar_codigo) {
                        Some(c) => c,
                        None => continue,
                    };

                    let peso_str = match tok.proximo() {
                        Some(p) => p,
                        None => continue,
                    };

                    let peso_i64 = parse_numero(peso_str).unwrap_or(-1);

                    // Procura os pontos
                    let id_a = tabela_pontos.buscar(cod_a);
                    let id_b = tabela_pontos.buscar(cod_b);

                    let (resposta, trecho_id) = if id_a.is_none() || id_b.is_none() {
                        (Resposta::NaoExiste, u32::MAX)
                    } else if id_a == id_b {
                        (Resposta::Invalido, u32::MAX)
                    } else if peso_i64 <= 0 {
                        (Resposta::Invalido, u32::MAX)
                    } else {
                        let a = id_a.unwrap();
                        let b = id_b.unwrap();
                        let peso = peso_i64 as u32;

                        let proximo_trecho_id = trechos_lista.len() as u32; // Usa tamanho da lista, não da tabela
                        let (tid, foi_inserido) = tabela_trechos.procurar_ou_inserir(a, b, proximo_trecho_id);

                        if foi_inserido {
                            trechos_lista.push(InfoTrecho { a, b, peso });
                            (Resposta::Ok, tid)
                        } else {
                            (Resposta::Duplicado, tid)
                        }
                    };

                    self.operacoes.push(Operacao {
                        tipo: TipoOperacao::Trecho {
                            a: id_a.unwrap_or(NENHUM),
                            b: id_b.unwrap_or(NENHUM),
                            peso: peso_i64.max(0) as u32,
                            trecho_id,
                        },
                        resposta_fixa: Some(resposta),
                    });
                }
                b"ALAGA" => {
                    let cod_a = tok.proximo().map(empacotar_codigo);
                    let cod_b = tok.proximo().map(empacotar_codigo);
                    if let (Some(a_packed), Some(b_packed)) = (cod_a, cod_b) {
                        let id_a = tabela_pontos.buscar(a_packed).unwrap_or(NENHUM);
                        let id_b = tabela_pontos.buscar(b_packed).unwrap_or(NENHUM);
                        let trecho_id = tabela_trechos.buscar(id_a, id_b).unwrap_or(NENHUM_TRECHO);
                        self.operacoes.push(Operacao {
                            tipo: TipoOperacao::Alaga { trecho_id },
                            resposta_fixa: None,
                        });
                    }
                }
                b"LIBERA" => {
                    let cod_a = tok.proximo().map(empacotar_codigo);
                    let cod_b = tok.proximo().map(empacotar_codigo);
                    if let (Some(a_packed), Some(b_packed)) = (cod_a, cod_b) {
                        let id_a = tabela_pontos.buscar(a_packed).unwrap_or(NENHUM);
                        let id_b = tabela_pontos.buscar(b_packed).unwrap_or(NENHUM);
                        let trecho_id = tabela_trechos.buscar(id_a, id_b).unwrap_or(NENHUM_TRECHO);
                        self.operacoes.push(Operacao {
                            tipo: TipoOperacao::Libera { trecho_id },
                            resposta_fixa: None,
                        });
                    }
                }
                b"PASSOS" => {
                    let cod_a = tok.proximo().map(empacotar_codigo);
                    let cod_b = tok.proximo().map(empacotar_codigo);
                    if let (Some(a_packed), Some(b_packed)) = (cod_a, cod_b) {
                        let id_a = tabela_pontos.buscar(a_packed).unwrap_or(NENHUM);
                        let id_b = tabela_pontos.buscar(b_packed).unwrap_or(NENHUM);
                        self.operacoes.push(Operacao {
                            tipo: TipoOperacao::Passos { a: id_a, b: id_b },
                            resposta_fixa: None,
                        });
                    }
                }
                b"TEMPO" => {
                    let cod_a = tok.proximo().map(empacotar_codigo);
                    let cod_b = tok.proximo().map(empacotar_codigo);
                    if let (Some(a_packed), Some(b_packed)) = (cod_a, cod_b) {
                        let id_a = tabela_pontos.buscar(a_packed).unwrap_or(NENHUM);
                        let id_b = tabela_pontos.buscar(b_packed).unwrap_or(NENHUM);
                        self.operacoes.push(Operacao {
                            tipo: TipoOperacao::Tempo { a: id_a, b: id_b },
                            resposta_fixa: None,
                        });
                    }
                }
                b"ROTA" => {
                    let cod_a = tok.proximo().map(empacotar_codigo);
                    let cod_b = tok.proximo().map(empacotar_codigo);
                    if let (Some(a_packed), Some(b_packed)) = (cod_a, cod_b) {
                        let id_a = tabela_pontos.buscar(a_packed).unwrap_or(NENHUM);
                        let id_b = tabela_pontos.buscar(b_packed).unwrap_or(NENHUM);
                        self.operacoes.push(Operacao {
                            tipo: TipoOperacao::Rota { a: id_a, b: id_b },
                            resposta_fixa: None,
                        });
                    }
                }
                b"UBSPROX" => {
                    let cod_a = tok.proximo().map(empacotar_codigo);
                    if let Some(a_packed) = cod_a {
                        let id_a = tabela_pontos.buscar(a_packed).unwrap_or(NENHUM);
                        self.operacoes.push(Operacao {
                            tipo: TipoOperacao::UbsProx { ponto: id_a },
                            resposta_fixa: None,
                        });
                    }
                }
                b"ISOLADOS" => {
                    self.operacoes.push(Operacao {
                        tipo: TipoOperacao::Isolados,
                        resposta_fixa: None,
                    });
                }
                _ => {}
            }
        }

        // Monta o grafo
        let num_pontos = pontos_reais_count;
        let num_trechos = trechos_lista.len() as u32;

        self.grafo = Grafo::novo(num_pontos, num_trechos);
        self.grafo.montar(&trechos_lista);
        self.existe = vec![false; num_pontos as usize];

        // Reconstrói eh_ubs e id_para_codigo com tamanho correto
        // (já foram preenchidos com push() durante varredura A)
        // Apenas verifica que têm tamanho certo
        assert_eq!(self.eh_ubs.len(), num_pontos as usize);
        assert_eq!(self.id_para_codigo.len(), num_pontos as usize);

        self.estado_trechos = vec![EstadoTrecho::Aberto; num_trechos as usize];

        // Desbloqueia todos os trechos criados
        for i in 0..num_trechos {
            self.grafo.set_estado(i, 1); // 1 = ABERTO
        }

        self.componentes = self.grafo.calcular_componentes();

        // Calcula ALT
        self.alt = ALT::calcular(&self.grafo, 4);

        Ok(())
    }

    // Executa as operações e gera saída
    pub fn executar(&mut self) -> Result<u64, Box<dyn std::error::Error>> {
        self.resposta_buffer.clear();

        let inicio = Instant::now();

        // Itera sobre operações
        for op in &self.operacoes.clone() {
            if let Some(resposta) = op.resposta_fixa {
                // Resposta pré-calculada (PONTO, TRECHO)
                self.escrever_resposta(resposta);

                // Atualiza estado se for PONTO - marcar como existente
                if let TipoOperacao::Ponto { ponto, eh_ubs: _ } = op.tipo {
                    self.existe[ponto as usize] = true;
                }
            } else {
                // Consultas que precisam de execução
                match &op.tipo {
                    TipoOperacao::Alaga { trecho_id } => {
                        self.executar_alaga(*trecho_id);
                    }
                    TipoOperacao::Libera { trecho_id } => {
                        self.executar_libera(*trecho_id);
                    }
                    TipoOperacao::Passos { a, b } => {
                        self.executar_passos(*a, *b);
                    }
                    TipoOperacao::Tempo { a, b } => {
                        self.executar_tempo(*a, *b);
                    }
                    TipoOperacao::Rota { a, b } => {
                        self.executar_rota(*a, *b);
                    }
                    TipoOperacao::UbsProx { ponto } => {
                        self.executar_ubs_prox(*ponto);
                    }
                    TipoOperacao::Isolados => {
                        self.executar_isolados();
                    }
                    _ => {}
                }
            }
        }

        let tempo_ms = inicio.elapsed().as_millis() as u64;
        Ok(tempo_ms)
    }

    fn executar_alaga(&mut self, trecho_id: TrechoId) {
        if trecho_id >= self.grafo.num_trechos {
            self.escrever_resposta(Resposta::NaoExiste);
            return;
        }

        let estado = self.estado_trechos[trecho_id as usize];
        match estado {
            EstadoTrecho::AindaNaoExiste => {
                self.escrever_resposta(Resposta::NaoExiste);
            }
            EstadoTrecho::Alagado => {
                self.escrever_resposta(Resposta::Ja);
            }
            EstadoTrecho::Aberto => {
                self.estado_trechos[trecho_id as usize] = EstadoTrecho::Alagado;
                self.grafo.set_estado(trecho_id, 2); // 2 = ALAGADO
                self.componentes = self.grafo.calcular_componentes(); // Recalcula componentes
                self.escrever_resposta(Resposta::Ok);
            }
        }
    }

    fn executar_libera(&mut self, trecho_id: TrechoId) {
        if trecho_id >= self.grafo.num_trechos {
            self.escrever_resposta(Resposta::NaoExiste);
            return;
        }

        let estado = self.estado_trechos[trecho_id as usize];
        match estado {
            EstadoTrecho::AindaNaoExiste => {
                self.escrever_resposta(Resposta::NaoExiste);
            }
            EstadoTrecho::Aberto => {
                self.escrever_resposta(Resposta::Ja);
            }
            EstadoTrecho::Alagado => {
                self.estado_trechos[trecho_id as usize] = EstadoTrecho::Aberto;
                self.grafo.set_estado(trecho_id, 1); // 1 = ABERTO
                self.componentes = self.grafo.calcular_componentes(); // Recalcula componentes
                self.escrever_resposta(Resposta::Ok);
            }
        }
    }

    fn executar_passos(&mut self, a: PontoId, b: PontoId) {
        if a >= self.grafo.num_pontos || b >= self.grafo.num_pontos {
            self.escrever_resposta(Resposta::NaoExiste);
            return;
        }

        if !self.existe[a as usize] || !self.existe[b as usize] {
            self.escrever_resposta(Resposta::NaoExiste);
            return;
        }

        if a == b {
            self.escrever_numero(0);
            return;
        }

        if self.componentes[a as usize] != self.componentes[b as usize] {
            self.escrever_resposta(Resposta::SemCaminho);
            return;
        }

        // Executa BFS bidirecional
        let mut bfs = BFSBidirecional::novo(self.grafo.num_pontos);
        let resposta = bfs.buscar(&self.grafo, a, b, &self.componentes);

        match resposta {
            Resposta::Ok => self.escrever_numero(bfs.distancia()),
            Resposta::SemCaminho => self.escrever_resposta(Resposta::SemCaminho),
            _ => self.escrever_resposta(resposta),
        }
    }

    fn executar_tempo(&mut self, a: PontoId, b: PontoId) {
        if a >= self.grafo.num_pontos || b >= self.grafo.num_pontos {
            self.escrever_resposta(Resposta::NaoExiste);
            return;
        }

        if !self.existe[a as usize] || !self.existe[b as usize] {
            self.escrever_resposta(Resposta::NaoExiste);
            return;
        }

        if a == b {
            self.escrever_numero(0);
            return;
        }

        if self.componentes[a as usize] != self.componentes[b as usize] {
            self.escrever_resposta(Resposta::SemCaminho);
            return;
        }

        // Executa Dijkstra bidirecional
        let max_peso = self.grafo.semi_arestas.iter()
            .map(|s| s.peso_estado & !BLOQUEIO)
            .max()
            .unwrap_or(1000);

        let mut dijkstra = DijkstraBidirecional::novo(self.grafo.num_pontos, max_peso);
        let resposta = dijkstra.buscar(&self.grafo, a, b, &self.componentes);

        match resposta {
            Resposta::Ok => {
                if dijkstra.distancia() != u64::MAX {
                    self.escrever_numero(dijkstra.distancia());
                } else {
                    self.escrever_resposta(Resposta::SemCaminho);
                }
            }
            Resposta::SemCaminho => self.escrever_resposta(Resposta::SemCaminho),
            _ => self.escrever_resposta(resposta),
        }
    }

    fn executar_rota(&mut self, a: PontoId, b: PontoId) {
        if a >= self.grafo.num_pontos || b >= self.grafo.num_pontos {
            self.escrever_resposta(Resposta::NaoExiste);
            return;
        }

        if !self.existe[a as usize] || !self.existe[b as usize] {
            self.escrever_resposta(Resposta::NaoExiste);
            return;
        }

        if a == b {
            self.escrever_numero(0);
            return;
        }

        if self.componentes[a as usize] != self.componentes[b as usize] {
            self.escrever_resposta(Resposta::SemCaminho);
            return;
        }

        // Dijkstra unidirecional com rastreamento de pais
        let max_peso = self.grafo.semi_arestas.iter()
            .map(|s| s.peso_estado & !BLOQUEIO)
            .max()
            .unwrap_or(1000);

        let mut dist = vec![u64::MAX; self.grafo.num_pontos as usize];
        let mut pai = vec![u32::MAX; self.grafo.num_pontos as usize];
        let mut visitado = vec![false; self.grafo.num_pontos as usize];

        dist[a as usize] = 0;
        let mut fila = crate::fila_baldes::FilaBaldes::nova(max_peso, self.grafo.num_pontos);
        fila.inserir(a, 0);

        while let Some((u, d_u)) = fila.extrair() {
            if visitado[u as usize] {
                continue;
            }
            visitado[u as usize] = true;

            if u == b {
                break;
            }

            for (v, peso) in self.grafo.vizinhos_abertos(u) {
                let d_nova = d_u as u64 + peso as u64;
                if d_nova < dist[v as usize] {
                    dist[v as usize] = d_nova;
                    pai[v as usize] = u;
                    fila.inserir(v, d_nova);
                }
            }
        }

        if dist[b as usize] == u64::MAX {
            self.escrever_resposta(Resposta::SemCaminho);
        } else {
            // Reconstrói caminho
            let mut caminho = Vec::new();
            let mut v = b;
            while v != u32::MAX {
                caminho.push(v);
                v = pai[v as usize];
            }
            caminho.reverse();

            // Escreve distância + caminho
            let str_dist = format!("{}", dist[b as usize]);
            self.resposta_buffer.extend_from_slice(str_dist.as_bytes());

            for ponto_id in caminho {
                self.resposta_buffer.extend_from_slice(b" ");
                let codigo = self.id_para_codigo[ponto_id as usize];
                for i in (0..16).rev() {
                    let byte = ((codigo >> (i * 8)) & 0xFF) as u8;
                    if byte == 0 {
                        break;
                    }
                    self.resposta_buffer.push(byte);
                }
            }
            self.resposta_buffer.extend_from_slice(b"\n");
        }
    }

    fn executar_ubs_prox(&mut self, ponto: PontoId) {
        if ponto >= self.grafo.num_pontos {
            self.escrever_resposta(Resposta::NaoExiste);
            return;
        }

        if !self.existe[ponto as usize] {
            self.escrever_resposta(Resposta::NaoExiste);
            return;
        }

        // Se o próprio ponto é UBS, retorna ele com distância 0
        if self.eh_ubs[ponto as usize] {
            if let Some(nome_bytes) = self.nomes_ubs.get(&ponto) {
                self.resposta_buffer.extend_from_slice(nome_bytes);
            } else {
                let codigo = self.id_para_codigo[ponto as usize];
                for i in (0..16).rev() {
                    let byte = ((codigo >> (i * 8)) & 0xFF) as u8;
                    if byte == 0 {
                        break;
                    }
                    self.resposta_buffer.push(byte);
                }
            }
            self.resposta_buffer.extend_from_slice(b" 0\n");
            return;
        }

        // Busca UBS mais próxima com Dijkstra
        let max_peso = self.grafo.semi_arestas.iter()
            .map(|s| s.peso_estado & !BLOQUEIO)
            .max()
            .unwrap_or(1000);

        let mut ubs_mais_prox = u32::MAX;
        let mut dist_minima = u64::MAX;

        // Para cada UBS, calcula distância
        for ubs_id in 0..self.grafo.num_pontos {
            if !self.eh_ubs[ubs_id as usize] || !self.existe[ubs_id as usize] {
                continue;
            }

            let mut dijkstra = DijkstraBidirecional::novo(self.grafo.num_pontos, max_peso);
            if dijkstra.buscar(&self.grafo, ponto, ubs_id, &self.componentes) == Resposta::Ok {
                let dist = dijkstra.distancia();
                if dist < dist_minima {
                    dist_minima = dist;
                    ubs_mais_prox = ubs_id;
                }
            }
        }

        if ubs_mais_prox == u32::MAX {
            self.resposta_buffer.extend_from_slice(b"NENHUMA\n");
        } else {
            // Escreve nome da UBS + distância (do HashMap nomes_ubs)
            if let Some(nome_bytes) = self.nomes_ubs.get(&ubs_mais_prox) {
                self.resposta_buffer.extend_from_slice(nome_bytes);
            } else {
                // Fallback: tenta desempacotar do código
                let codigo = self.id_para_codigo[ubs_mais_prox as usize];
                for i in (0..16).rev() {
                    let byte = ((codigo >> (i * 8)) & 0xFF) as u8;
                    if byte == 0 {
                        break;
                    }
                    self.resposta_buffer.push(byte);
                }
            }
            self.resposta_buffer.extend_from_slice(b" ");
            let str_num = format!("{}\n", dist_minima);
            self.resposta_buffer.extend_from_slice(str_num.as_bytes());
        }
    }

    fn executar_isolados(&mut self) {
        // Coleta todos os pontos isolados
        let mut isolados = Vec::new();

        // Para cada ponto não-UBS: verifica se consegue chegar em alguma UBS com BFS simples
        for ponto_id in 0..self.grafo.num_pontos {
            if !self.existe[ponto_id as usize] || self.eh_ubs[ponto_id as usize] {
                continue;
            }

            // BFS simples para tentar chegar em alguma UBS
            let mut fila = vec![ponto_id];
            let mut visitado = vec![false; self.grafo.num_pontos as usize];
            visitado[ponto_id as usize] = true;
            let mut encontrou_ubs = false;
            let mut head = 0usize;

            while head < fila.len() && !encontrou_ubs {
                let u = fila[head];
                head += 1;

                // Verifica se u é uma UBS
                if self.eh_ubs[u as usize] {
                    encontrou_ubs = true;
                    break;
                }

                // Expande vizinhos
                for (v, _) in self.grafo.vizinhos_abertos(u) {
                    if !visitado[v as usize] && self.existe[v as usize] {
                        visitado[v as usize] = true;
                        fila.push(v);
                    }
                }
            }

            // Se não consegue chegar em nenhuma UBS, está isolado
            if !encontrou_ubs {
                isolados.push(ponto_id);
            }
        }

        // Escreve número de isolados
        let str_num = format!("{}\n", isolados.len());
        self.resposta_buffer.extend_from_slice(str_num.as_bytes());

        // Escreve código de cada ponto isolado
        for ponto_id in isolados {
            let codigo = self.id_para_codigo[ponto_id as usize];
            for i in (0..16).rev() {
                let byte = ((codigo >> (i * 8)) & 0xFF) as u8;
                if byte == 0 {
                    break;
                }
                self.resposta_buffer.push(byte);
            }
            self.resposta_buffer.extend_from_slice(b"\n");
        }
    }

    fn escrever_numero(&mut self, num: u64) {
        let str_num = format!("{}\n", num);
        self.resposta_buffer.extend_from_slice(str_num.as_bytes());
    }

    fn escrever_resposta(&mut self, resposta: Resposta) {
        let texto = match resposta {
            Resposta::Ok => "OK\n",
            Resposta::Duplicado => "DUPLICADO\n",
            Resposta::Invalido => "INVALIDO\n",
            Resposta::NaoExiste => "NAOEXISTE\n",
            Resposta::Ja => "JA\n",
            Resposta::SemCaminho => "SEMCAMINHO\n",
        };
        self.resposta_buffer.extend_from_slice(texto.as_bytes());
    }

    pub fn buffer_resposta(&self) -> &[u8] {
        &self.resposta_buffer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_executor_basico() {
        // Cria arquivo de teste temporário
        let conteudo = b"PONTO A UBS\nPONTO B\nTRECHO A B 10\n";
        let path = "/tmp/teste_problema3.txt";
        std::fs::write(path, conteudo).unwrap();

        let mut exec = Executor::nova();
        exec.pre_passada(path).ok();

        let _tempo = exec.executar().unwrap();
    }
}
