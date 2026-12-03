#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "menu.h"
// estrutura do noh
    // cada noh tem:
        // vertice (que também é o índice do noh dentro do vetor listaAdj)
        // peso (na criação peso = 0 e é alterado de acordo com a criação de arestas na listaAdj)
        // predecessor (vai ser utilizado por djikstra)
        // proximo (para fazer a alocação das arestas na listaAdj)

// estrutura do grafo
    // cada grafo tem:
        // id (para inicializaGrafo)
        // numNoh (número de nós inseridos no grafo - nmr de indices * na listaAdj)
        // numAresta (nmr de arestas inseridas no grafo - nmr de indices **/2 na listaAdj)

//inicializar o grafo
    // cria um grafo vazio

//criaNoh
    // cria o noh e
    //adicionar noh no grafo
        // verifica se o noh é duplicado
        // se não for cria o noh
        // insere o noh no grafo
        // aumenta o tamanho da listaAdj e do numNoh

// adicionar aresta no grafo

struct Noh {
    int vertice; // de 0 a n-1
    int peso; // minutos
    struct Noh* predecessor; // vamos usar isso no djikstra
    struct Noh* proximo; // usado na listaAdj
};

struct Grafo {
    int id;
    int numNoh;
    int numAresta;
    struct Noh** listaAdj;
};


struct Grafo* inicializaGrafo (int id) {
    struct Grafo* Grafo = malloc(sizeof(struct Grafo));     // alocação dinâmica de memória
    Grafo->id = id;
    Grafo->listaAdj = malloc(id * sizeof(struct Noh*)); // alocação dinâmica de memória
    Grafo->numNoh = 1;
    Grafo->numAresta = 0;
    Grafo->listaAdj[id-1] = NULL;

    return Grafo;
}

struct Noh* verificaNoh (struct Grafo* grafo, int vertice ) { // verifica se o noh já existe dentro do grafo
    struct Noh* aux = malloc(sizeof(struct Noh));
    aux->vertice = vertice;

    /*
    int i;
    for (i=0; i < grafo->numNoh; i++) {
        if (aux->vertice == grafo->listaAdj[vertice]->vertice) {
            printf("INVALIDO");
            return 0;
        }
    }
    */
}

// R1
struct Noh* criaNoh(struct Grafo* grafo, int vertice) {

    struct Noh* novoNoh = malloc(sizeof(struct Noh));

    if (verificaNoh(grafo, vertice) == 0)
        return 0;


    novoNoh->vertice = vertice;
    novoNoh->peso = 0;
    novoNoh->predecessor=NULL;
    novoNoh->proximo=NULL;
    printf("vertice %d\n", novoNoh->vertice);

    grafo->numNoh++;

    //printf("%d", *grafo->listaAdj[vertice]);
     //if (grafo->listaAdj[vertice] == aux)
     //   printf("\nIF\n\n");

    return 0;
}


// MAIN -----------------------------------------------------------------------

int main (){
    struct Grafo* grafo = inicializaGrafo(1);
     criaNoh(grafo, 0);
     criaNoh(grafo, 0);

    // criaNoh(1, 0);
    // criaNoh(1, -1);

    printf("\nMain \n\n");
    return 0;
}
