#faculdade/projeto-aplicado-3

[[Projeto Aplicado 3]] · [[Problema 3 - Quando chove, por onde se chega à UBS]] · [[Problema 3 — A ideia em resumo]]

# Problema 3 — Explicação da ideia (texto corrido)

Texto de apoio para explicar o projeto em voz alta, sem depender dos slides. Cobre a mesma ideia, em prosa.

## O problema

O bairro é um grafo. Cada esquina é um `PONTO` — algumas delas são uma UBS. Cada rua é um `TRECHO`, com um peso que representa o tempo para atravessá-la. E, porque chove, qualquer rua pode ser bloqueada por um `ALAGA` e depois reaberta por um `LIBERA`, em qualquer momento.

Enquanto isso acontece, cinco perguntas podem chegar a qualquer hora: `PASSOS` (menor número de ruas entre dois pontos), `TEMPO` e `ROTA` (menor tempo, e o caminho completo que leva a ele), `UBSPROX` (qual a UBS mais próxima de um ponto) e `ISOLADOS` (quais pontos não têm nenhuma UBS alcançável). O desafio não é calcular essas respostas — isso qualquer Dijkstra faz. O desafio é fazer isso rápido, de novo, a cada vez que o mapa muda.

## A ideia central: olhar o futuro antes de andar

A chave de toda a solução é que o programa lê o arquivo de entrada inteiro antes de responder a primeira pergunta. Isso significa que ele já sabe, de antemão, todos os pontos e todas as ruas que vão existir — a única coisa que não sabe é quando cada rua vai estar alagada.

Isso abre espaço para uma pré-passada: antes de responder a primeira pergunta, o programa simula só as operações `PONTO` e `TRECHO`, em ordem, e monta de uma vez um grafo final — o grafo com tudo que algum dia vai existir no bairro. Isso é seguro porque a resposta de um `PONTO` ou de um `TRECHO` nunca depende de uma chuva que ainda não aconteceu.

Com o grafo final montado, aparece uma propriedade que sustenta o resto do projeto: em qualquer momento da execução, o bairro real é só um pedaço desse grafo final — tem menos pontos, menos ruas abertas, mas os mesmos pesos. Logo, a distância real nunca pode ser menor que a distância no grafo final. Dessa frase simples saem duas consequências grandes: se dois pontos já estão em partes desconectadas do grafo final, eles nunca vão ter caminho entre si, e a resposta `SEMCAMINHO` pode sair na hora, sem nem buscar; e qualquer limite inferior de distância calculado no grafo final continua valendo para sempre, mesmo com a chuva mudando o bairro real — é essa garantia que permite a técnica mais avançada do projeto, o ALT, explicada mais adiante.

## Como o Dijkstra funciona, por baixo de tudo

Vale explicar o Dijkstra puro antes de complicar: ele resolve "qual é a menor distância da origem até todo mundo" quando nenhum peso é negativo.

A ideia é gulosa. Começa com a origem em distância 0 e todo o resto em "infinito". A cada passo, o algoritmo pega o ponto não visitado com a menor distância conhecida até agora e o declara definitivo — "assentado". A partir desse ponto assentado, ele olha para os vizinhos e relaxa as arestas: se chegar a um vizinho passando por esse ponto for mais barato do que a distância que o vizinho já tinha, atualiza. Repete isso até assentar o destino, ou até assentar todo mundo.

Funciona porque todo peso é maior ou igual a zero. Isso garante que, uma vez que um ponto é assentado com a menor distância da fila, nenhum caminho futuro — que só pode somar mais peso — vai conseguir encontrar algo mais barato para ele. Não existe "atalho escondido" que apareça depois.

Um exemplo pequeno ajuda a ver isso andando: um grafo com os pontos A, C, B, D, E, e arestas A–C (peso 1), A–B (peso 4), C–B (peso 2), B–D (peso 1), D–E (peso 3) e B–E (peso 7). Partindo de A, a ordem de assentamento é A (distância 0), depois C (distância 1, porque A–C é mais barato que A–B), depois B (a rota A–C–B custa 1+2=3, mais barata que ir direto por A–B=4), depois D (B–D soma 3+1=4) e por fim E (D–E soma 4+3=7, mais barato que ir direto de B por 3+7=10). Cada vez que um ponto é assentado, ele melhora a estimativa dos vizinhos ainda não assentados — é exatamente esse processo de "melhorar aos poucos e nunca precisar desfazer" que o projeto inteiro explora.

## As estruturas escolhidas, e por quê

Para que esse Dijkstra (e suas variações) rode rápido sobre um grafo que pode ter milhares de pontos e ruas, três peças foram construídas à mão, cada uma resolvendo uma limitação específica do problema.

O grafo fica guardado em CSR (compressed sparse row): em vez de cada ponto ter sua própria lista de vizinhos espalhada pela memória, todos os vizinhos de todos os pontos ficam dentro de um único vetor contíguo, com um segundo vetor indicando onde começa a faixa de cada ponto. Isso faz com que percorrer os vizinhos de um ponto seja ler memória em sequência, que é o padrão de acesso mais rápido para o processador. O preço dessa escolha é que o CSR não cresce depois de montado — mas como a pré-passada já conhece todas as ruas que vão existir, isso nunca é um problema: o estado de cada rua (aberta ou alagada) fica guardado como um bit dentro do próprio peso, e `ALAGA`/`LIBERA` apenas ligam ou desligam esse bit, sem nunca precisar inserir ou remover nada da estrutura.

Para transformar os códigos de texto dos pontos em números inteiros — o que a execução vai usar do início ao fim, sem nunca mais comparar texto — existe uma tabela hash própria, usada só durante a pré-passada. Ela guarda cada código como um número de 128 bits com os caracteres alinhados à esquerda, resolve colisões testando a próxima posição livre (sondagem linear) e nunca remove nada, porque pontos e ruas, uma vez criados, nunca desaparecem da tabela.

E para a fila de prioridade do próprio Dijkstra — a parte que decide "qual é o próximo ponto mais próximo a assentar" — em vez de um heap, o projeto usa uma fila de baldes (o algoritmo de Dial). Como os pesos são inteiros e limitados por um valor máximo C, todas as distâncias na fila, em qualquer momento, cabem dentro de uma janela de largura C. Basta então ter C+1 baldes (o +1 é importante: com C baldes, duas distâncias que diferem exatamente por C cairiam no mesmo balde por engano), cada um guardando os pontos com aquela distância. Inserir e tirar o próximo custam tempo constante, e o Dijkstra inteiro passa a custar O(V + E + D) — sem nunca precisar de um heap.

## Uma busca para cada pergunta

`PASSOS` usa BFS, mas bidirecional: ao mesmo tempo, uma busca anda a partir da origem e outra a partir do destino, cada uma avançando um nível inteiro por vez. No instante em que as duas se encontram, já se tem o caminho mínimo — não é preciso continuar.

`TEMPO` e `ROTA` usam a mesma ideia com Dijkstra bidirecional, mas com um cuidado extra: no Dijkstra, o primeiro encontro entre as duas frentes de busca não é necessariamente o melhor caminho. Por isso o algoritmo guarda sempre o melhor caminho completo já visto e só para quando a soma das menores distâncias das duas filas alcança esse valor.

A razão de valer a pena buscar dos dois lados é geométrica: uma busca de A até B explora, mais ou menos, um círculo de raio D em torno de A. Duas buscas, uma de cada ponta, exploram dois círculos de raio D/2 cada — em um mapa de ruas, isso cobre bem menos da metade dos pontos. O ganho fica ainda mais evidente quando não existe caminho entre os dois pontos: a busca pode parar assim que o lado menor (o que tem menos para explorar) ficar sem para onde ir, em vez de varrer o bairro inteiro.

`UBSPROX` e `ISOLADOS` nem chegam a fazer uma busca nova: elas leem um cache que já foi calculado (explicado abaixo).

O último refinamento, usado só depois que o bidirecional já está pronto e testado, é o ALT — um A* guiado por pontos de referência (landmarks). Alguns pontos do grafo final têm sua distância até todo mundo pré-calculada. A desigualdade triangular então garante um palpite seguro de quão longe ainda se está do destino: a distância de um ponto v até o destino b é pelo menos a diferença entre a distância da landmark L até b e a distância de L até v. Esse palpite prioriza explorar na direção certa, em vez de se espalhar igualmente em todas as direções. E, como as landmarks foram calculadas sobre o grafo final (que nunca muda), o palpite continua valendo mesmo que qualquer rua esteja alagada naquele momento — é exatamente a garantia que vem da ideia central do projeto.

## O cache da UBS mais próxima

Em vez de fazer uma busca nova a cada `UBSPROX`, o programa mantém, para todo ponto do bairro, três informações já calculadas: qual é a UBS mais próxima, a que distância, e por qual vizinho se chega até ela. Isso é montado com um único Dijkstra que parte de todas as UBS ao mesmo tempo (um Dijkstra multi-fonte), com uma regra de desempate: entre duas UBS à mesma distância, vence a de código menor.

Os caminhos guardados por esse cache formam uma floresta — uma árvore de caminhos mínimos saindo de cada UBS. Quando o bairro muda, só é preciso consertar o que a mudança de fato afeta: um ponto novo começa sem UBS (a não ser que ele próprio seja uma); uma rua que abre só pode melhorar alguma distância, então o conserto se propaga a partir de uma das pontas, só por onde realmente melhora; um alagamento numa rua que não fazia parte de nenhuma árvore de caminho mínimo não muda nada, porque nenhuma resposta dependia dela; e um alagamento numa rua que fazia parte da árvore apaga só a subárvore que dependia daquele caminho, religando pelos vizinhos que não foram afetados. Na prática, o caso "a rua alagada estava fora da árvore" é o mais comum, e custa zero — vale até medir essa proporção nos arquivos de teste, porque é um dos melhores argumentos de desempenho do trabalho.

Existe ainda uma decisão de quando reconstruir esse cache do zero em vez de consertá-lo mudança por mudança: como o arquivo inteiro já foi lido na pré-passada, o programa sabe, antes mesmo de rodar, quantas alterações vão acontecer antes da próxima vez que alguém perguntar `UBSPROX` ou `ISOLADOS`. Se vierem poucas alterações, compensa consertar uma a uma; se vierem muitas, compensa mais abandonar o cache e reconstruí-lo de uma vez só quando a pergunta chegar. Onde fica esse limite entre "poucas" e "muitas" é algo medido com experimentos, não decidido de antemão.

## Onde entra o paralelismo

Um único Dijkstra não se paraleliza internamente — cada passo depende do resultado do passo anterior, porque é preciso saber qual ponto foi assentado antes de decidir o próximo. O paralelismo, então, não mora dentro de uma busca: mora entre buscas que não dependem uma da outra. As várias landmarks da pré-passada, por exemplo, são calculadas por Dijkstras independentes que podem rodar ao mesmo tempo, cada um escrevendo no seu próprio vetor de resultado (para que duas threads nunca disputem a mesma linha de memória). Da mesma forma, uma sequência de perguntas que não tem nenhuma alteração no meio só está lendo o grafo, nunca escrevendo nele — e pode, portanto, ser respondida em paralelo, bastando depois reordenar as respostas na ordem em que apareceram no arquivo.

As alterações do bairro e a manutenção do cache de UBS continuam sendo feitas em sequência, porque modificam o estado que todo o resto depende. Pela lei de Amdahl, essa parte sequencial é o que limita o ganho possível: se 80% do tempo total puder ser paralelizado, mesmo usando 8 threads o ganho máximo fica em torno de 3,3 vezes, nunca em 8 vezes. Por isso essa fração paralelizável é algo que o projeto mede nos próprios arquivos de teste, em vez de simplesmente supor.

## Como se garante que está certo

A mesma equipe já tem uma versão simples e direta do problema, sem nenhuma das otimizações acima — essa versão se torna o oráculo. Um gerador cria milhares de arquivos de entrada pequenos e aleatórios, propositalmente cheios de empates de distância e de alagamentos, e as duas versões (a simples e a rápida) precisam produzir exatamente a mesma saída para todos eles. Como a pergunta `ROTA` pode ter mais de uma resposta correta (podem existir dois caminhos diferentes com o mesmo tempo mínimo), ela não é comparada texto a texto: passa por um validador que confere se o caminho devolvido realmente existe no grafo, se todas as suas ruas estão abertas naquele momento e se o tempo total impresso está certo. Sempre que um erro aparece, o arquivo que o causou é encolhido, removendo partes, até restar um caso de poucas linhas — mais fácil de entender e de corrigir. E, como forma extra de garantia sobre o paralelismo, a saída rodando com uma única thread precisa ser idêntica à saída rodando com várias.

## A ordem em que o projeto foi construído

A construção seguiu do núcleo para os extras: primeiro a leitura do arquivo, a saída e a medição de tempo; depois a tabela hash própria; depois a pré-passada e o grafo em CSR; depois o gerador de testes, o validador e o encolhedor de casos de erro; depois a fila de baldes, com BFS e Dijkstra simples funcionando sobre ela; depois as versões bidirecionais das buscas; depois o cache de UBS, primeiro reconstruindo do zero e só depois de forma incremental; depois o paralelismo com Rayon nos blocos de consultas e nas landmarks; e, por último, o ALT. Cada etapa só foi considerada terminada quando os testes passavam e havia um número medido para mostrar o ganho — e, se o tempo apertasse em algum momento, o ALT era a primeira peça a ficar de fora, porque tudo antes dele já forma um núcleo completo e correto por si só.

## A ideia, resumida em uma frase

Ver o futuro inteiro antes do primeiro passo, guardar só o que compensa consertar quando o bairro muda, e nunca recalcular aquilo que o grafo final já garante para sempre.
