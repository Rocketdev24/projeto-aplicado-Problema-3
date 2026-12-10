#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include "grafo.h"



/* ------------------------------------------------------------------ saida bufferizada */

static char obuf[1 << 16];  // armazena caracteres
static size_t on = 0;       // conta quantos caracteres estão armazenados em obuf

static void flushSaida(void) {  // esvazia obuf mandando para stdout
    if (on) {
        fwrite(obuf, 1, on, stdout);
        on = 0; // zera o contador
    }
}
static void putC(char c) {  // poe um caractere em obuf
    if (on == sizeof obuf) // verifica se obuf tá cheio
        flushSaida();
    obuf[on++] = c;
}
static void putS(const char* s) {   // poe uma string (vetor de caracteres) em obuf
    while (*s)
        putC(*s++);
}
static void putLL(long long x) {    // tranforme inteiros long long em char e coloca eles em obuf
    char tmp[24];   // vetor aux
    int n = 0;      // var aux
    unsigned long long u;
    if (x < 0) {    // se for negativo
        putC('-');  // armazena o sinal no buffer
        u = (unsigned long long)(-x);   // positiva o nmr
    }
    else u = (unsigned long long)x;
    if (u == 0)
        tmp[n++] = '0'; // por 0 no tmp pq se for 0 o while não roda
    while (u > 0) { // aloca em tmp os valores de u (caracteres na vdd)
        tmp[n++] = (char)('0' + (int)(u % 10ULL));  // pega o último digito de u (pelo modulo por 10) e poe em temp
        u /= 10ULL; }
    while (n > 0)
        putC(tmp[--n]);
}

static const char* NOMES[] = { "OK", "DUPLICADO", "NAOEXISTE", "INVALIDO", "JA", "SEMCAMINHO", "NENHUMA" }; // cada incice é uma resposta
static void putResp(int r) {    //  escreve a resposta
    putS(NOMES[r]); putC('\n'); }


static int igual(const char* a, const char* b) {    // vê se dois caracteres são iguais
    while (*a && *a == *b) { a++; b++; }
    return *a == *b;
}

static char* blocoEntrada = NULL; // vetor onde fica armazanada o arquivo de entrada

// le o arquivo inteiro, faz o tratamento (# e ' ') e devolve as linhas funcionais
//caminho == NULL: le a entrada padrao. Os textos apontam para dentro de um unico bloco.
static char** lerLinhas(const char* caminho, int* qtd) {
    FILE* f = caminho ? fopen(caminho, "rb") : stdin;   // abertura do arquivo (via rb ou stdin)
    size_t cap = 1 << 16, tam = 0, i, ini, fim, k;      //
    char* buf;  // buffer de leitura
    char** linhas;  //
    int n = 0, nl = 1;

    if (!f) // tratamento caso o arquivo não exista
        return NULL;

    buf = (char*)malloc(cap + 1);   // alocação de memória do buffer
    if (!buf)
        return NULL;
    for (;;) {  // laço "infinito"
        size_t r;
        if (tam == cap) {   // se o vetor lotar
            char* t;
            cap *= 2;       // capacidade dobra
            t = (char*)realloc(buf, cap + 1);
            if (!t) // verificação de alocação de memória
                return NULL;
            buf = t;
        }
        r = fread(buf + tam, 1, cap - tam, f);  // lê o arquivo a partir do tamanho do buffer (64kb)
        if (r == 0) // quando fread retornar 0, acabou o arquivo
            break;  // encerra o laço de leitura
        tam += r;   // guarda o tamanho do arquivo na memória
    }
    buf[tam] = '\0';    // adiciona \0 no final do buffer
    blocoEntrada = buf; // guarda o arquivo lido para liberação no final da execucao
    if (caminho)
        fclose(f);  // fecha o arquivo

    for (i = 0; i < tam; i++)
        if (buf[i] == '\n') // conta o nmr de espaços no arquivo
            nl++;
    linhas = (char**)malloc(sizeof(char*) * (size_t)nl); // aloca memória em linhas a partir disso
    if (!linhas)
        return NULL;

    i = 0;
    while (i < tam) {
        ini = i;
        while (i < tam && buf[i] != '\n') // varre o buffer até achar \n
            i++;
        fim = i;    // marca o indice do buffer que corresponde ao fim da strinf (frase)
        if (i < tam)
            i++;
        buf[fim] = '\0';    // altera a quebra de linha para o identificador de fim de string
        k = ini;
        if (k == fim || buf[k] == '#')  // se a linha tiver vazia ou começar com #, pula a linha
            continue;
        linhas[n++] = buf + k;  // só guarda as linhas úteis a partir do buffer
    }
    *qtd = n;   // quatidade de linhas úteis no vetor linhas
    return linhas;
}

// divide a linha em ate 'max' palavras (escrevendo \0 no lugar dos espacos)
static int tokeniza(char* s, char** tok, int max) {
    int n = 0;
    while (*s) {
        while (*s == ' ' || *s == '\t') // contabiliza o nmr de espaços na linha
            s++;
        if (!*s) break; // enquando s não for \0 o laço continua
        if (n < max)
            tok[n] = s; // salva em tok o indice do primeiro caractere 'util' string
        n++;    // incrementa n permitindo a leitura do resto da string, não só o 1° char util
        while (*s && *s != ' ' && *s != '\t') // enquanto a string não achar um espaço
            s++;    // incrementa
        if (*s) // quando achar um espaço
            *s++ = '\0';       // troca pelo operador de fim de string
    }
    return n < max ? n : max;   // devolve o valor max de tokens em tok, garantindo que nunca ultrapasse o max
}

static long long leInteiro(const char* s) { // tranforma a string minutos em long long minutos
    long long v = 0;    // var aux
    int neg = 0;
    if (*s == '-') { // se for negativo
        neg = 1; s++;   // marca como negativo e passa pro prox caractere
    } else if (*s == '+') // se não for
        s++;                // passa pro prox
    if (!*s) return 0;  // se chegar no fim da string, encerra
    for (; *s; s++) {   // varre os caracteres da string
        if (*s < '0' || *s > '9') return 0; // se um dos caracteres não for digito de 0 a 9 retorna 0
        if (v > 100000000000000000LL) v = 100000000000000000LL;   // limite aritmetico pra não estourar a função
        else v = v * 10 + (*s - '0');   // converte o codigo ascii para o digito
    }
    return neg ? -v : v;    // retorna o valor de dependendo dele ser negativo ou não
}

static int comecaCom(const char* linha, const char* cmd) {  // compara strings
    while (*cmd) {
        if (*linha++ != *cmd++)
            return 0; }
    return *linha == '\0' || *linha == ' ' || *linha == '\t';
}


// aciona a interface grafo.h, processa a linha e aciona o comando correspondente
static void processaLinha(Grafo* g, char* linha) {
    char* t[5]; // define o tamanho do buffer de linhas (cada linha vai ter no max 5 palavras)
    int nt = tokeniza(linha, t, 5);
    const char* cmd = t[0];
    long long x;
    int r;

    if (igual(cmd, "PONTO")) {
        if (nt < 2) { putResp(R_INVALIDO); return; }
        putResp(grafo_ponto(g, t[1], nt >= 3 && igual(t[2], "UBS")));
    } else if (igual(cmd, "TRECHO")) {
        if (nt < 4) { putResp(R_INVALIDO); return; }
        putResp(grafo_trecho(g, t[1], t[2], leInteiro(t[3])));
    } else if (igual(cmd, "ALAGA")) {
        if (nt < 3) { putResp(R_INVALIDO); return; }
        putResp(grafo_alaga(g, t[1], t[2]));
    } else if (igual(cmd, "LIBERA")) {
        if (nt < 3) { putResp(R_INVALIDO); return; }
        putResp(grafo_libera(g, t[1], t[2]));
    } else if (igual(cmd, "PASSOS") || igual(cmd, "TEMPO")) {
        if (nt < 3) { putResp(R_INVALIDO); return; }
        r = (cmd[0] == 'P') ? grafo_passos(g, t[1], t[2], &x) : grafo_tempo(g, t[1], t[2], &x);
        if (r == R_OK) { putLL(x); putC('\n'); } else putResp(r);
    } else if (igual(cmd, "ROTA")) {
        const char** caminho;
        int n, i;
        if (nt < 3) { putResp(R_INVALIDO); return; }
        r = grafo_rota(g, t[1], t[2], &x, &caminho, &n);
        if (r != R_OK) { putResp(r); return; }
        putLL(x);
        for (i = 0; i < n; i++) { putC(' '); putS(caminho[i]); }
        putC('\n');
    } else if (igual(cmd, "UBSPROX")) {
        const char* ubs;
        if (nt < 2) { putResp(R_INVALIDO); return; }
        r = grafo_ubsprox(g, t[1], &ubs, &x);
        if (r != R_OK) { putResp(r); return; }
        putS(ubs); putC(' '); putLL(x); putC('\n');
    } else if (igual(cmd, "ISOLADOS")) {
        const char** lista;
        int k = grafo_isolados(g, &lista), i;
        putLL(k); putC('\n');
        for (i = 0; i < k; i++) { putS(lista[i]); putC('\n'); }
    } else if (igual(cmd, "CRITICOS")) {
        const char **de, **para;
        int k = grafo_criticos(g, &de, &para), i;
        putLL(k); putC('\n');
        for (i = 0; i < k; i++) { putS(de[i]); putC(' '); putS(para[i]); putC('\n'); }
    } else {
        putResp(R_INVALIDO);
    }
}


int main(int argc, char** argv) {
    int qtd = 0, i, nPontos = 0, nTrechos = 0;
    char** linhas = lerLinhas(argc > 1 ? argv[1] : NULL, &qtd);
    Grafo* g;
    clock_t t0, t1;

    if (linhas == NULL) {
        fprintf(stderr, "erro: nao foi possivel ler a entrada\n");
        return 1;
    }

    /* o arquivo ja esta todo na memoria: conta PONTO/TRECHO para dimensionar o grafo */
    for (i = 0; i < qtd; i++) {
        if (comecaCom(linhas[i], "PONTO")) nPontos++;
        else if (comecaCom(linhas[i], "TRECHO")) nTrechos++;
    }
    g = grafo_criar(nPontos, nTrechos);

    t0 = clock();
    for (i = 0; i < qtd; i++) processaLinha(g, linhas[i]);
    flushSaida();
    fflush(stdout);
    t1 = clock();
    fprintf(stderr, "TEMPO_MS %.0f\n", (t1 - t0) * 1000.0 / CLOCKS_PER_SEC);

    grafo_liberar(g);
    free(linhas);
    free(blocoEntrada);
    return 0;
}
