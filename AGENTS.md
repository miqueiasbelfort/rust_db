# agent.md — rustdb

## Projeto

Banco de dados simples, inspirado no SQLite, escrito em Rust **para estudo**.

Objetivos, nesta ordem:
1. Entender como um banco de dados funciona por dentro.
2. Aprender Rust na prática, escrevendo código idiomático.
3. Ter um banco funcional — não competir com o SQLite.

> Regra de ouro: **simples primeiro, correto depois, rápido por último.**
> Se uma solução é difícil de explicar, ela está complexa demais.

## Princípios

- **Um passo de cada vez.** Cada mudança implementa um conceito só (ex.: REPL, depois parser, depois storage) e deve deixar o projeto compilando e testável.
- **Explique o porquê.** Ao implementar algo novo, comente brevemente o conceito (ownership, paginação, B-Tree...) — o código é material de estudo.
- **Std primeiro.** Preferir a biblioteca padrão. Só adicionar crate se ela remover complexidade real, e justificar no commit/PR.
- **Sem over-engineering.** Nada de traits, generics, macros ou abstrações "para o futuro". Abstrair só quando algo se repetir 3 vezes.
- **Sem otimização prematura.** Clareza > performance, até medir com benchmark.

## Stack

- Rust, edition 2024, toolchain estável.
- Sem dependências por padrão. Candidatas aceitáveis quando a fase exigir (ex.: `thiserror` para erros) — sempre uma por vez, com justificativa.

## Arquitetura (evolutiva)

Comece monolítico e extraia módulos só quando um arquivo ficar grande ou uma responsabilidade ficar clara:

```
src/
  main.rs      # entrada: só chama a lib / REPL
  lib.rs       # expõe os módulos
  repl.rs      # loop de leitura de comandos (futuro)
  parser.rs    # texto SQL -> comandos/AST (futuro)
  executor.rs  # executa comandos (futuro)
  storage.rs   # leitura/escrita em arquivo, páginas (futuro)
  btree.rs     # índice/árvore de páginas (futuro, bem depois)
```

Roadmap sugerido — não pular etapas:
1. REPL que lê comandos e responde (`.exit`, `.help`).
2. Comandos em memória: `insert` / `select` com `Vec` de linhas.
3. Parser mínimo para esses comandos.
4. Persistência: salvar/carregar de um arquivo.
5. Páginas de tamanho fixo + pager.
6. B-Tree, transações e WAL — só quando o básico estiver sólido e testado.

## Boas práticas Rust

- **Erros:** usar `Result<T, E>`; erros tipados com `enum` próprio (ou `thiserror` se adotado). Nada de `panic!`/`unwrap()`/`expect()` fora de testes — em `main`, converter erro em mensagem clara e `std::process::exit`.
- **Ownership:** preferir `&str`/`&[T]` nos parâmetros, `String`/`Vec<T>` só quando há posse. Evitar `clone()` para "calar o borrow checker" — repensar quem é o dono do dado. Nada de `Rc`/`RefCell`/`Arc`/`Mutex` sem necessidade real e documentada.
- **Tipos:** modelar estados inválidos como impossíveis — `enum` em vez de `bool` soltos, newtypes simples quando um `u64` tem significado (ex.: `PageId(u32)`).
- **Funções:** curtas, uma responsabilidade, retorno cedo com `?` e `match` legível. Evitar `if` aninhado profundo.
- **Sem `unsafe`** — salvo justificativa escrita, isolada e testada. Provavelmente nunca precisaremos.
- **API pública mínima:** `pub` só no necessário; restante privado ao módulo.
- **Documentação:** `///` nas APIs públicas; `//` explicando o *porquê*, não o *o quê*. Exemplos em doc comments quando ajudarem a aprender.

## Estilo

- `cargo fmt` sempre; `cargo clippy -- -D warnings` sem avisos.
- Nomes claros e completos (`page_count`, não `pc`); tipos em `PascalCase`, funções/variáveis em `snake_case`, constantes em `SCREAMING_SNAKE_CASE`.
- Comentários e mensagens ao usuário em português; identificadores em inglês.

## Testes

- Toda funcionalidade nova nasce com teste: `#[cfg(test)]` no módulo ou `tests/`.
- Testar comportamento, não implementação: entrada → saída, round-trip de serialização, arquivos temporários para persistência (sem tocar em arquivos reais).
- Antes de concluir qualquer tarefa, rodar e mostrar o resultado:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run        # quando houver comportamento visível no REPL
```

## Como trabalhar neste repo (instruções ao agente)

1. Antes de codar: dizer em 2–3 linhas **o que** vai fazer, **qual conceito** isso ensina e **quais arquivos** muda.
2. Mudanças pequenas e revisáveis. Não reescrever módulos inteiros sem pedido.
3. Não adicionar dependência, módulo ou camada nova sem justificativa curta.
4. Ao terminar: resumir o que mudou, o conceito aprendido e como testar manualmente.
5. Em dúvida entre duas abordagens, escolher a mais simples e idiomática — e registrar a alternativa descartada em uma linha.
6. Nunca sacrificar clareza por performance sem medição.

## Evitar

- `async`, threads, rede, SQL completo, query planner ou compatibilidade com SQLite — fora de escopo até o roadmap básico estar pronto.
- Macros procedurais, lifetimes exóticos e generics encadeados: se parecer esperto demais, simplificar.
- Copiar arquitetura do SQLite literalmente; usá-lo como inspiração conceitual, não como molde.

## Definição de pronto

Uma tarefa está pronta quando: compila sem warnings, `clippy` limpo, `fmt` aplicado, testes novos passando (e os antigos também), e dá para explicar a mudança em poucas frases.
