A ideia é criar um banco de dados usando a linguagem rust, entender como funciona todo um banco de dados e construir um do zero usando a linguagem. 

## Entender como funciona o banco de dados

### Problemas que o banco resolve

Vamos começar com um exercício de imaginação, imagine que você precisa salvar informações de usuários para isso você usa um csv, separado por virgulas. Então você tem cerca de 100 mil usuários, sendo que para poder buscar o usuário 100 mil, você vai precisar percorrer todo o arquivo, isso é ineficiente.

Existem 5 problemas que um banco de dados resolve:

1. **Buscar um registro:** Você quer o usuário com `id = 742318`. Como o arquivo é só texto, não há como saber onde essa linha começa. Você precisa ler o arquivo do início e ir comparando linha por linha. Com um milhão de linhas, cada busca lê o arquivo inteiro. → É isso que motiva os índices.
2. **Alterar um registro:** A Ana trocou o email para `ana.silva.nova@email.com`, que é mais longo que o anterior. No arquivo, os bytes da linha 2 vêm logo depois dos da linha 1. Não há espaço para o texto crescer, então você precisaria reescrever tudo o que vem depois. Alterar um campo custa reescrever o arquivo. → É isso que motiva a organização em páginas com espaço livre.
3. **Queda no meio da escrita:** Você está reescrevendo o arquivo e a energia cai na metade. Agora metade do arquivo é a versão nova, metade é lixo ou a versão antiga. Você perdeu dados e nem sabe quais. → *É isso que motiva o **WAL** (log de escrita antecipada) e a **recuperação**.*
4. **Duas pessoas ao mesmo tempo:** Duas requisições alteram o arquivo simultaneamente. Uma lê, a outra lê, as duas escrevem, e a alteração da primeira some. → *É isso que motiva o **controle de concorrência** (locks, MVCC) e as **transações**.*
5. **Perguntas complexas:** "Quais usuários de Brasília fizeram mais de 3 pedidos no último mês?" Com o CSV, você escreve um programa novo para cada pergunta. → *É isso que motiva a **linguagem de consulta** (SQL), o **parser**, o **otimizador** e o **executor**.*

Também a outros problemas como o disco é lento, muito mais lento que a RAM por exemplo, então por conta disso o banco sempre tem que minimizar as requisições para ele. 

Por conta disso o disco do computador não lê um byte isolado, ele pega um bloco de tamanho fixo 4KB, o banco usa as paginas ou seja ele tente usar esse próprios blocos da leitura de disco, e cria as suas **paginas**. Uma pagina pode ter 4KB a menor unidade que o computador pode ler, ou 8 que é o múltiplo de 4 ou 16KB que é o quadruplo.

### Como funciona as paginas

Agora que sabemos sobre as paginas e que todo o dado fica salvo nelas, vamos tentar entender como elas funcionam, já que isso é a base do banco de dados, todo o resto se apoia nelas.

Um único arquivo armazena as informações da tabela o **heap file** é o jeito mais comum de armazenar os dados da pagina. 

É como ele funciona: Esse é um arquivo que armazena as informações sem ordem, ele coloca a informação em qualquer parte dês de que o espeço esteja vazio. Dentro dele tem o **slotted page,**  que é forma de organizar, ex:

usuarios.db   (heap file: o arquivo da tabela)
├── página 0  → [header | slots | espaço livre | linhas]
├── página 1  → [header | slots | espaço livre | linhas]
├── página 2  → [header | slots | espaço livre | linhas]
└── ...

O Slotted page, tem algumas informações nele o header, que é fica primeiro na parte da frente onde fica responsável por armazenas os metadados da pagina, o slot é o ponteiro que aponta para o local onde as informações estão de fato, já as linhas são as informações de fato.

Ex de como o slot é numa página de 4096 bytes com duas linhas:

```
Slot 1: offset = 3996, tamanho = 100
Slot 2: offset = 3916, tamanho = 80
```

Para ler a linha do slot 2, o banco olha o slot, vê "começa no byte 3916, tem 80 bytes", vai até essa posição e lê os bytes 3916 a 3995. É ali que estão `42, "Ana", "ana@email.com"`.

Pense no sumário de um livro: a entrada "Capítulo 3 ... página 57" não contém o capítulo, só diz onde encontrá-lo. O slot é a entrada do sumário; a linha é o capítulo.

image.png

Exemplo de uma pagina de usuários:

```markdown
Byte    Conteúdo (hex)              Significado
─────── ─────────────────────────── ─────────────────────────────
HEADER
0–1     00 02                       2 slots
2–3     00 2C                       tuplas começam no byte 44

SLOTS
4–5     00 37                       slot 1 → offset 55
6–7     00 09                       slot 1 → tamanho 9
8–9     00 2C                       slot 2 → offset 44
10–11   00 0B                       slot 2 → tamanho 11

ESPAÇO LIVRE
12–43   00 00 00 ... (32 bytes)     vazio

TUPLA DO SLOT 2 (Bruno)
44–47   00 00 00 02                 id = 2
48      05                          nome tem 5 bytes
49–53   42 72 75 6E 6F              "Bruno"
54      00                          ativo = false

TUPLA DO SLOT 1 (Ana)
55–58   00 00 00 01                 id = 1
59      03                          nome tem 3 bytes
60–62   41 6E 61                    "Ana"
63      01                          ativo = true
```

### Buffer Pool

Por conta da dificuldade de acessar o banco por disco, sua lentidão, a melhor forma é armazenar um cache na RAM, dessa forma fica mais rápido fazer alterações ou então chamar novamente esses valores. Por isso que existe o Buffer Pool, ele serve justamente para poder armazenar na RAM os dados, porém um disco pode superar os 500GB mas a RAM somente 32GB, então precisamos fazer algo.

**Nenhuma camada do banco lê ou escreve no disco diretamente.** O executor, os índices e o heap file sempre pedem a página ao buffer pool: "me dá a página 7". O buffer pool decide se ela já está na memória ou se precisa buscá-la. Para quem está em cima, é como se todas as páginas estivessem sempre na memória.

O desenho abaixo mostra as peças.

image.png

#### *1. Frames*

Quando o banco inicia, ele reserva de uma vez um bloco grande de memória e o divide em **frames**: espaços do tamanho exato de uma página (4 KB no seu caso). Um buffer pool de 4 MB com páginas de 4 KB tem 1024 frames.

**Frame** é o lugar na memória; **página** é o conteúdo vindo do disco. A página 7 pode estar no frame 1 agora e, mais tarde, depois de sair e voltar, no frame 0. Essa distinção é importante.

#### *2. Page table*

Um mapa (um `HashMap`, na prática) que responde: **"a página X está em qual frame?"**. Se a página não está no mapa, ela não está na memória.

Cuidado com o nome: essa *page table* do buffer pool não tem relação com a *page table* do sistema operacional (memória virtual), e também é diferente do *page directory* que vimos no passo 2 (aquele mapeia páginas para posições no arquivo e para espaço livre, e fica no disco). A page table do buffer pool vive só na memória e some quando o banco desliga.

#### *3. Metadados de cada frame*

Cada frame guarda, além dos 4 KB da página:

- **page_id:** qual página está ali.
- **pin count (contador de uso):** quantas partes do banco estão usando essa página agora. Enquanto for maior que zero, **a página não pode sair da memória**. Imagine o executor lendo uma tupla da página 2 e, no meio da leitura, o buffer pool decidir trocar a página 2 pela 5: o executor estaria lendo lixo. O pin impede isso.
- **dirty flag (página suja):** indica se a página foi **alterada** na memória e ainda não foi gravada no disco. Se uma página suja for expulsa, precisa ser gravada antes; se estiver limpa, basta descartá-la, porque o disco já tem a mesma cópia.

## índices e B+tree

### O tamanho do problema

Tabela `usuarios` com 1 milhão de linhas, cerca de 100 bytes cada. Numa página de 4 KB cabem umas 40 tuplas, então a tabela ocupa **25.000 páginas**.

Consulta: `SELECT * FROM usuarios WHERE id = 742318;`

Como o heap file não tem ordem, o banco não sabe em qual página o `id` 742318 está. Ele precisa fazer um **sequential scan**: ler as 25.000 páginas e testar cada tupla. Com o SSD a ~100 µs por leitura aleatória, isso dá uns **2,5 segundos** para achar uma única linha. Com 100 requisições por segundo, o banco para.

https://youtu.be/K1a2Bk8NrYQ