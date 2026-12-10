#include <stdio.h>
#include <stdlib.h>
#include "grafo.h"

// representa INFINITO
#define INF 0x3fffffffffffffffLL

// estrutura do grafo
struct Grafo {
    int n, cap;             // numero de nohs no grafo e a capacidade do grafo
    char** cod;             // vetor de códigos de cada noh
    unsigned char* ehUbs;   // indicador se é ou não UBS
    int* mat;               // matriz de adjacencia a partir da capacidade
    const char** saidaA;    // saída A de que???
    const char** saidaB;    // saída B de que???
    int capSaida;           // capacidade da Saída???
};

// a partir de M(g, i, j) traduz para a posição no vetor mat
#define M(g, i, j) ((g)->mat[(size_t)(i) * (size_t)(g)->cap + (size_t)(j)])

// função auxiliar aloca (memória) e verificação de alocação de memória
static void* aloca(size_t n) {
    void* p = malloc(n ? n : 1);    // garante que retorne pelo menos 1 byte (evita falso NULL)
    if (!p) {   // se p == NULL (faltar memória)
        fputs("erro: memoria insuficiente\n", stderr);
        exit(2);  // encerra a execução do código e 'retorna' 2
    }
    return p; // retorna p
}

static int cmpCodigo(const char* a, const char* b) {    // versão caseira do strcmp
    while (*a && *a == *b) {
        a++; // a = a+1
        b++; // b = b+1
    }
    return (int)(unsigned char)*a - (int)(unsigned char)*b; // retorna se as strings são iguais e se forem diferentes qual é a primeira em ordem alfabética
}

// cria o grafo a partir de dois valores: pontos estimados e trechos estimados
Grafo* grafo_criar(int pontosEstimados, int trechosEstimados) {
    Grafo* g = (Grafo*)aloca(sizeof(Grafo)); // alocação de memória do grafo, usando a função auxiliar aloca
    size_t total;   // variavel aux
    (void)trechosEstimados; // altera o tipo de trechosEstimados
    g->cap = pontosEstimados < 1 ? 1 : pontosEstimados; // capacidade do grafo = pontosEstimados e macumba da pesada
    g->n = 0;   // numero de nohs = 0
    g->cod = (char**)aloca(sizeof(char*) * g->cap); // alocação de memória para os códigos dos nohs
    g->ehUbs = (unsigned char*)aloca(g->cap);   // alocação de memoria do ponteiro de se ehUbs (usando a func aux aloca)
    total = (size_t)g->cap * (size_t)g->cap;    // tamanho total da matriz a partir da capacidade do grafo
    g->mat = (int*)calloc(total, sizeof(int));  // alocação de memória/criação da matriz a partir do total
    if (!g->mat) {  // verificação de alocação de memória
        fputs("erro: memoria insuficiente para a matriz\n", stderr);
        exit(2); }
    g->saidaA = g->saidaB = NULL; g->capSaida = 0; //
    return g; // retorna o grafo
}

// libera o grafo
// não é um requisito do projeto mas é uma boa prática
// recebe o grafo a ser liberado
void grafo_liberar(Grafo* g) {
    int i;
    for (i = 0; i < g->n; i++)
        free(g->cod[i]); // libera o apontado pelo ponteiro dos codigos
    free(g->cod); // libera o ponteiro dos códigos
    free(g->ehUbs);
    free(g->mat);
    free((void*)g->saidaA);
    free((void*)g->saidaB);
    free(g);
}

// busca linear no grafo
// curso O(n)
static int busca(const Grafo* g, const char* c) {
    int i;
    for (i = 0; i < g->n; i++)
        if (cmpCodigo(g->cod[i], c) == 0)   // compara o código do parametro com o código do indice do vetor de códigos do grafo
            return i;   // quando achar retorna o indice em que o código buscado tá localizado
    return -1;  // se não achar retorna -1
}

// garantir que a saída comporta o tamanho
static void garantirSaida(Grafo* g, int n) {    // recebe o grafo e um numero
    if (n <= g->capSaida) // se n for menor ou igual a capacidade de saída do grafo
        return;
    if (n < 16) n = 16;   // define um tamanho mínimo de n (16)
    free((void*)g->saidaA);
    free((void*)g->saidaB); // libera a saída A e B
    g->saidaA = (const char**)aloca(sizeof(char*) * n); // aloca memória para a saida A
    g->saidaB = (const char**)aloca(sizeof(char*) * n); // aloca memória para a saida B
    g->capSaida = n;    // capacidade de saida =  nD
}

// R1 ----------------------------------------------------------------------------------------
int grafo_ponto(Grafo* g, const char* codigo, int ehUbs) {  // insere um ponto (noh) no grafo
    size_t len = 0, i;  //
    if (busca(g, codigo) >= 0)
        return R_DUPLICADO; // verifica duplicidade do ponto
    if (g->n >= g->cap) { // verifica se o grafo está cheio
        fputs("erro: mais pontos do que o estimado\n", stderr);
        exit(2);
    }
    while (codigo[len])
        len++;
    g->cod[g->n] = (char*)aloca(len + 1);   // atualiza o tamanho do vetor de codigos do grafo (eu acho)
    for (i = 0; i <= len; i++)
        g->cod[g->n][i] = codigo[i]; // atualiza o código do vetor pelo código a ser inserido (eu acho tb,)
    g->ehUbs[g->n] = ehUbs ? 1 : 0; //  atualiza o vetor de ubs de acordo com o vetor
    g->n++; // aumento o numero de nos no grafo
    return R_OK;    // retorno padronizado da função
}

// R2 -------------------------------------------------------------------------
int grafo_trecho(Grafo* g, const char* a, const char* b, long long minutos) { // cria uma aresta entre dois pontos (com peso)
    int ia = busca(g, a), ib = busca(g, b); // busca os indices dos pontos a partir dos codigos na entrada
    if (ia < 0 || ib < 0) return R_NAOEXISTE;   // tratamento para indices inválidos
    if (ia == ib || minutos <= 0) return R_INVALIDO;    // tratamento para pontos iguais ou minutos invalidos
    if (M(g, ia, ib) != 0) return R_DUPLICADO;  // verifica se já existe aresta entre os dois pontos
    M(g, ia, ib) = (int)minutos;    // atualiza o valor da matriz para criar a aresta
    M(g, ib, ia) = (int)minutos;
    return R_OK;
}

// R3 e R4 -------------------------------------------------------------------------
static int mudaEstado(Grafo* g, const char* a, const char* b, int alagar) { // inverte o valor da aresta
    int ia = busca(g, a), ib = busca(g, b), x;  // busca os indices dos codigos
    if (ia < 0 || ib < 0) return R_NAOEXISTE;   // etapas de verificação
    x = M(g, ia, ib);
    if (x == 0) return R_NAOEXISTE;
    if ((x < 0) == (alagar != 0)) // verifica (se alagar for 1) se a aresta já tá alagada
        return R_JA;
    M(g, ia, ib) = -x;  // inverte o estado da aresta nos dois sentidos
    M(g, ib, ia) = -x;
    return R_OK;
}

int grafo_alaga (Grafo* g, const char* a, const char* b) { return mudaEstado(g, a, b, 1); } // chama a função
int grafo_libera(Grafo* g, const char* a, const char* b) { return mudaEstado(g, a, b, 0); }

// Busca em largura pela matriz de a ate b
static int* bfs(const Grafo* g, int a, int b) {     // O(n²)
    int* dist = (int*)aloca(sizeof(int) * g->n);    // cria vetor aux distancia e fila
    int* fila = (int*)aloca(sizeof(int) * g->n);
    int ini = 0, fim = 0, i;    // var aux
    for (i = 0; i < g->n; i++)
        dist[i] = -1;   // não sabe nenhuma distância a princípio
    dist[a] = 0;        // distância de um ponto para ele mesmo é 0
    fila[fim++] = a;    // preenche a fila com 'a' inicialmente
    while (ini < fim) {
        int u = fila[ini++];    // u recebe os valores da fila[0 a n-1]
        int v;
        if (u == b) break;      // se u igual ao ponto b, sai do while
        for (v = 0; v < g->n; v++) {    // varre todos os elementos da matriz
            if (M(g, u, v) > 0 && dist[v] < 0) { // se tiver aresta entre os dois pontos && a distancia não estiver atualizada ainda
                dist[v] = dist[u] + 1; // atualiza a distância
                fila[fim++] = v;    // atualiza o fim da fila
            }
        }
    }
    free(fila);  // libera a fila
    return dist; // Devolve vetor de distancias até o ponto b
}

// Dijkstra com vetor
// recebe o grafo, o ponto a e b
static void dijkstraVetor(const Grafo* g, int a, int b, long long* dist, int* pred) {
    unsigned char* feito = (unsigned char*)aloca(g->n); //aloca memória para os pontos que já tem a distancia final aferida
    int i, passo;
    for (i = 0; i < g->n; i++) {
        dist[i] = INF;  // todos os ponteiros dist vão receber INF pq não sabemos a distancia real ainda
        pred[i] = -1;   // os predecessores são desconhecidos inicialmente então recebem -1
        feito[i] = 0;   // não fechamos nenhum ponto ainda, então colocamos 0
    }
    dist[a] = 0;    // a distância de um ponto para ele mesmo é zero
    for (passo = 0; passo < g->n; passo++) {
        int u = -1;
        int v;
        for (i = 0; i < g->n; i++)
            if (!feito[i] && dist[i] != INF && (u < 0 || dist[i] < dist[u])) // se o nó não foi fechado, e é adjacente E u < 0 (ou seja, nenhum ponto foi fechado nessa iteração ainda) ou a nova distância é menor que a distância calculada anteriomente
                u = i;  // atualiza o valor de u para i
        if (u < 0)
            break;  // não tem nós adjacentes em aberto;
        feito[u] = 1;   // atualiza a lista de nós fechados
        if (u == b) break;  // se chegar no nó buscado, sai do laço
        for (v = 0; v < g->n; v++) {    //
            int w = M(g, u, v);
            if (w > 0 && !feito[v] && dist[u] + w < dist[v]) { // se a aresta existe, e o nó tá aberto e a distância for menor que a atual
                dist[v] = dist[u] + w;  // atualiza a menor distância
                pred[v] = u;
            }
        }
    }
    free(feito);    // libera o vetor
}

// R5 ------------------------------------------------------------------------------
int grafo_passos(Grafo* g, const char* a, const char* b, long long* passos) {
    int ia = busca(g, a), ib = busca(g, b), *d; // busca dos indices
    if (ia < 0 || ib < 0) return R_NAOEXISTE;   // etapas de verificação
    if (ia == ib) { *passos = 0; return R_OK; }
    d = bfs(g, ia, ib); // menor distância em numere de pontos entre a e b
    if (d[ib] < 0) { // se for negativo libera o vetor
        free(d);
        return R_SEMCAMINHO;    // retorna que não tem caminho entre os dois pontos (pode existir uma aresta alagada)
    }
    *passos = d[ib];    // vetor dos pontos percorridos até a chegada (ponto b)
    free(d);
    return R_OK;
}

// R6 -------------------------------------------------------------------------------
int grafo_tempo(Grafo* g, const char* a, const char* b, long long* minutos) {
    int ia = busca(g, a), ib = busca(g, b); // busca os indices dos codigos
    long long* dist; int* pred;             // cria ponteiro(vetor) distancia e  predecessor
    if (ia < 0 || ib < 0) return R_NAOEXISTE;   // etapas de verificação
    if (ia == ib) { *minutos = 0; return R_OK; }
    dist = (long long*)aloca(sizeof(long long) * g->n); // alocação de memória dos vetores
    pred = (int*)aloca(sizeof(int) * g->n);
    dijkstraVetor(g, ia, ib, dist, pred);   // djikstra para saber o menor caminho (menor custo em minutos)
    if (dist[ib] == INF) {      // se for INF é pq não tem caminho
        free(dist); free(pred);     // libera os vetores
        return R_SEMCAMINHO; }
    *minutos = dist[ib];        // guarda o menor caminho em minutos
    free(dist); free(pred);
    return R_OK;
}

// R7 --------------------------------------------------------------------------
int grafo_rota(Grafo* g, const char* a, const char* b, long long* minutos, const char*** caminho, int* n) {
    int ia = busca(g, a), ib = busca(g, b), k, v;   // pega o indice dos ponto na matriz
    long long* dist; int* pred;     // cria os vetores (ponteiros) distancia e predecessor
    if (ia < 0 || ib < 0) return R_NAOEXISTE;   // etapas de validação
    garantirSaida(g, g->n);     // função auxiliar
    if (ia == ib) {             // se o ponto final for o ponto de partida
        *minutos = 0;                  // peso 0
        g->saidaA[0] = g->cod[ia];      // rota é o ponto A
        *n = 1;
        *caminho = g->saidaA;
        return R_OK;
    }

    dist = (long long*)aloca(sizeof(long long) * g->n);     // alocação de memória com a função auxiliar aloca
    pred = (int*)aloca(sizeof(int) * g->n);
    dijkstraVetor(g, ia, ib, dist, pred);                   // caminho mínimo a partir de a até b (se não tiver rota até b, mapeia a matriz inteira);
    if (dist[ib] == INF) {                                  // se a distância for infinita (não tem rota até b)
        free(dist);     // libera os vetores auxiliares
        free(pred);
        return R_SEMCAMINHO;
    }

    k = 0;
    for (v = ib; v != -1; v = pred[v]) k++;
        *n = k;     // armazena a rota para chegar em b
    for (v = ib; v != -1; v = pred[v])
        g->saidaA[--k] = g->cod[v]; // poe na saídaA os códigos dos pontos no trajeto a b
    *minutos = dist[ib];    // armazena a distancia (caminho mínino) de b
    *caminho = g->saidaA;   // armazena a rota a b
    free(dist); free(pred);     // libera as funções auxiliares
    return R_OK;
}

// R8 ------------------------------------------------------------------------------------------------
int grafo_ubsprox(Grafo* g, const char* a, const char** ubs, long long* minutos) {
    int ia = busca(g, a), i, melhor = -1;   // busca o indice do pontoA na matriz
    long long* dist; int* pred;             //  cria vetores auxiliares distancia e predecessor
    if (ia < 0) // etapa de verificação
        return R_NAOEXISTE;
    if (g->ehUbs[ia]) {    // se o ponto A for ubs
        *ubs = g->cod[ia]; // ubs mais próxima vai ser ela mesma
        *minutos = 0;       // custo 0
        return R_OK; }
    dist = (long long*)aloca(sizeof(long long) * g->n);     // alocação de memória
    pred = (int*)aloca(sizeof(int) * g->n);
    dijkstraVetor(g, ia, -1, dist, pred);   // calcula o caminho mínino para todos os pontos da matriz
    for (i = 0; i < g->n; i++) {    // varre todos os pontos do grafo par
        if (!g->ehUbs[i] || dist[i] == INF) // se o ponto não for UBS ou se não houver rota para aquele ponto
            continue;
        if (melhor < 0 || dist[i] < dist[melhor] || // se não foi encontrado o melhor ainda (-1)    OU
            (dist[i] == dist[melhor] &&             // se a nova distancia for menor que a distancia que a atual OU atual = melhor E
            cmpCodigo(g->cod[i], g->cod[melhor]) < 0))  //  se a diferença entre o atual e o melhor for negativo

                melhor = i;     // atualiza o melhor
    }
    if (melhor < 0) {   // se após varrer a matriz toda o melhor não atualizar
        free(dist);     // libera vetor auxiliar
        free(pred);
        return R_NENHUMA;
    }

    *ubs = g->cod[melhor]; // armazena o codigo da ubs mais proxima
    *minutos = dist[melhor];    // armazena o custo
    free(dist);
    free(pred);     // libera vetor auxiliar
    return R_OK;
}

// mergeSort a partir dos indices dos nós
static void ordenaNos(const Grafo* g, int* a, int n) {
    int* tmp = (int*)aloca(sizeof(int) * (n + 1));
    int larg, lo, i, j, k, mid, hi;
    for (larg = 1; larg < n; larg *= 2) {
        for (lo = 0; lo < n; lo += 2 * larg) {
            mid = lo + larg;
            if (mid > n)
                mid = n;
            hi = lo + 2 * larg;
            if (hi > n)
                hi = n;
            i = lo;
            j = mid;
            k = lo;
            while (i < mid && j < hi) {
                if (cmpCodigo(g->cod[a[j]], g->cod[a[i]]) < 0)
                    tmp[k++] = a[j++];
                else tmp[k++] = a[i++];
            }
            while (i < mid)
                tmp[k++] = a[i++];
            while (j < hi)
                tmp[k++] = a[j++];
        }
        for (i = 0; i < n; i++)
            a[i] = tmp[i];
    }
    free(tmp);
}

// R9 ------------------------------------------------------------------------------------------
int grafo_isolados(Grafo* g, const char*** codigos) {
    int n = g->n, ini = 0, fim = 0, i, k = 0;   // criação das variaveis aux

    int* fila = (int*)aloca(sizeof(int) * (n + 1));     // criação dos vetores aux fila e lista e alocação de memória
    int* lista = (int*)aloca(sizeof(int) * (n + 1));
    unsigned char* vis = (unsigned char*)aloca(n + 1);  // vetor de pontos visitados

    for (i = 0; i < n; i++) {
        vis[i] = 0;     // marca todos os pontos como não visitados (não tem caminho até a ubs)
        if (g->ehUbs[i]) {  // se o ponto for ubs
            vis[i] = 1; // tem caminho que leve à ubs
            fila[fim++] = i;   // adiciona esse ponto no fim da fila
        }
    }

    while (ini < fim) {     // da fila
        int u = fila[ini++], v; // atualiza o inicio da fila e cria v
        for (v = 0; v < n; v++)
            if (M(g, u, v) > 0 && !vis[v]) {    // se houver aresta entre u e v e essa aresta não estiver alagada
                vis[v] = 1;     // esse ponto vai ter caminho para UBS, põe ele nos visitados
                fila[fim++] = v;    // poe ele no fim da fila (para que seus vizinhos sejam analisados)
            }
    }

    for (i = 0; i < n; i++)
        if (!vis[i])    // guarda em lista todos os vetores que não tem caminho pra ubs vis[i]=1
            lista[k++] = i;

    ordenaNos(g, lista, k); // ordena esses pontos
    garantirSaida(g, k);    // garante que o buffer de saída tenha espaço para o vetor
    for (i = 0; i < k; i++)
        g->saidaA[i] = g->cod[lista[i]];    // armazena na saída os pontos ordenados da lista

    free(fila);     // libera os vetores auxiliares
    free(lista);
    free(vis);

    *codigos = g->saidaA;   // armazena a saída no vetor(ponteiro) códigos
    return k;
}

// Rextra -----------------------------------------------------------------
int grafo_criticos(Grafo* g, const char*** de, const char*** para) {
    int n = g->n, i, j, k = 0, *d, *ord, *rank; // variaveis aux
    long long *chaves, *tmp;    // vetores aux chaves e temporario
    int* pa = (int*)aloca(sizeof(int) * (n + 1));   // vetor pontosA e pontos B
    int* pb = (int*)aloca(sizeof(int) * (n + 1));   // alocação de memória com função aux aloca

    for (i = 0; i < n; i++) {
        for (j = i + 1; j < n; j++) {   // varre apenas a metade superior da diagonal central (a matriz é simétrica)
            int x = M(g, i, j); // guarda se tem aresta entra i e j e qual seu peso
            if (x <= 0)     // se não existir aresta entra i e j, x=-1
                continue;
            M(g, i, j) = -x;    // simula alagamento na aresta
            M(g, j, i) = -x;
            d = bfs(g, i, j);   // realiza a busca em largura entre os pontos
            if (d[j] < 0) { // se não houver caminho alternativo à aresta temporariamente alagada
                pa[k] = i;  // guarda os indices dos pontos no par de vetores
                pb[k] = j;
                k++;        // atualiza o nmr de vetores criticos
            }
            free(d);
            M(g, i, j) = x; // retorna a aresta ao normal
            M(g, j, i) = x;
        }
    }

    ord = (int*)aloca(sizeof(int) * (n + 1));   // criação e alocação dos vetores aux
    rank = (int*)aloca(sizeof(int) * (n + 1));  // ordenados e rank

    for (i = 0; i < n; i++) // ordena os nohs em ordem alfabetica a partir dos códigos
        ord[i] = i;
    ordenaNos(g, ord, n);

    for (i = 0; i < n; i++) // tranfere esses indices para o vetor rank para comparação
        rank[ord[i]] = i;

    chaves = (long long*)aloca(sizeof(long long) * (k + 1));    // criação e alocação dos vetores aux
    tmp = (long long*)aloca(sizeof(long long) * (k + 1));

    for (i = 0; i < k; i++) {   // empacotamento do par
        int x = rank[pa[i]], y = rank[pb[i]], t;    // ordenação interna do par
        if (x > y) {
            t = x;
            x = y;
            y = t;
        }

        chaves[i] = (long long)x * n + y;   // chave composta (tranforma o par num indice unico)
    }
    {   // mergeSort das chaves
        int larg, lo, a, b, c, mid, hi;
        for (larg = 1; larg < k; larg *= 2) {
            for (lo = 0; lo < k; lo += 2 * larg) {
                mid = lo + larg;
                if (mid > k)
                    mid = k;
                hi = lo + 2 * larg;
                if (hi > k)
                    hi = k;
                a = lo;
                b = mid;
                c = lo;
                while (a < mid && b < hi)
                    tmp[c++] = (chaves[b] < chaves[a]) ? chaves[b++] : chaves[a++];
                while (a < mid)
                    tmp[c++] = chaves[a++];
                while (b < hi)
                    tmp[c++] = chaves[b++];
            }
            for (a = 0; a < k; a++)
                chaves[a] = tmp[a];
        }
    }
    garantirSaida(g, k);    // garante que o buffer de saída comporta o vetor das chaves
    for (i = 0; i < k; i++) {
        g->saidaA[i] = g->cod[ord[chaves[i] / n]];  // atualiza as saídas de acordo com ovalor das chaves
        g->saidaB[i] = g->cod[ord[chaves[i] % n]];
    }
    free(pa); free(pb); free(ord); free(rank); free(chaves); free(tmp); // libera vet aux
    *de = g->saidaA;    // armazena as saídas nos vetores
    *para = g->saidaB;
    return k;
}
