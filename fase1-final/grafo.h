#ifndef GRAFO_H
#define GRAFO_H

// grafo.h - interface do NUCLEO do sistema (guarda o mapa e responde as operacoes).

enum { R_OK = 0, R_DUPLICADO, R_NAOEXISTE, R_INVALIDO, R_JA, R_SEMCAMINHO, R_NENHUMA };

typedef struct Grafo Grafo;

Grafo* grafo_criar(int pontosEstimados, int trechosEstimados);
void   grafo_liberar(Grafo* g);

int grafo_ponto (Grafo* g, const char* codigo, int ehUbs);                          /* OK | DUPLICADO */
int grafo_trecho(Grafo* g, const char* a, const char* b, long long min);            /* OK | NAOEXISTE | INVALIDO | DUPLICADO */
int grafo_alaga (Grafo* g, const char* a, const char* b);                           /* OK | NAOEXISTE | JA */
int grafo_libera(Grafo* g, const char* a, const char* b);                           /* OK | NAOEXISTE | JA */

int grafo_passos(Grafo* g, const char* a, const char* b, long long* passos);        /* OK | NAOEXISTE | SEMCAMINHO */
int grafo_tempo (Grafo* g, const char* a, const char* b, long long* minutos);       /* OK | NAOEXISTE | SEMCAMINHO */
int grafo_rota  (Grafo* g, const char* a, const char* b, long long* minutos,
                 const char*** caminho, int* n);                                    /* OK | NAOEXISTE | SEMCAMINHO */
int grafo_ubsprox(Grafo* g, const char* a, const char** ubs, long long* minutos);   /* OK | NAOEXISTE | NENHUMA */

// retorna k e os vetores (com os pontos)
int grafo_isolados(Grafo* g, const char*** codigos);
int grafo_criticos(Grafo* g, const char*** de, const char*** para);

#endif
