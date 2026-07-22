# Carteira de Investimentos — Fullstack em Rust

Projeto do desafio de código "Carteira de Investimentos Fullstack com Rust" da
[Digital Innovation One](https://www.dio.me), a partir do repositório base
[`digitalinnovationone/rust-fullstack-carteira-investimentos`](https://github.com/digitalinnovationone/rust-fullstack-carteira-investimentos).

## O que o projeto faz

A aplicação é uma API + interface web para cadastrar ativos de investimento
(ações, criptomoedas, etc.) e acompanhar uma carteira pessoal:

- Qualquer pessoa pode se cadastrar/logar (usuário e senha).
- Um "administrador" (autenticado por uma chave fixa, apenas para fins
  didáticos) pode cadastrar e atualizar ativos disponíveis (nome e valor
  unitário) via API.
- Cada usuário autenticado tem seu próprio **dashboard** (`/dashboard`), onde
  vê os ativos que possui, a quantidade de cada um, o valor unitário atual e
  o **valor total investido** — tanto por ativo quanto da carteira inteira.
- Pelo próprio dashboard, o usuário registra ou atualiza quanto possui de
  cada ativo através de um formulário simples.

## Tecnologias usadas

- **Rust** + **Axum** — servidor web e rotas (API e frontend).
- **SQLx** + **PostgreSQL** — persistência dos dados, com verificação das
  queries em tempo de compilação.
- **Askama** — templates HTML server-side (login e dashboard).
- **JWT** (`jwt-simple`) + cookies (`axum-extra`) — autenticação da sessão.
- **password-auth** — hashing seguro de senhas.
- **Docker Compose** — sobe o Postgres localmente.
- **insta** — snapshot testing dos endpoints da API.

## Como executar

1. Suba o banco de dados:
   ```bash
   docker compose up -d
   ```
2. Rode as migrações (usando o [sqlx-cli](https://crates.io/crates/sqlx-cli)):
   ```bash
   cargo install sqlx-cli --no-default-features --features postgres
   sqlx migrate run
   ```
3. Rode a aplicação:
   ```bash
   cargo run
   ```
4. Acesse `http://localhost:3000`. Como ainda não há usuário cadastrado, o
   primeiro login com um usuário/senha novos já cria a conta automaticamente.

Para cadastrar ativos (rota protegida pela chave de administrador fixa no
código, `im-the-admin`, apenas para fins de estudo):

```bash
curl -X POST http://localhost:3000/api/assets \
  -H "Authorization: im-the-admin" \
  -H "Content-Type: application/json" \
  -d '{"name": "Bitcoin", "unit_value": 350000.0}'
```

## Melhoria implementada

O projeto base tinha apenas o cadastro de ativos (via API) e uma tela de
login que, após autenticar, só exibia "Hello, `<usuário>`" — não havia
nenhuma noção de **quanto** cada pessoa possuía de cada ativo, nem cálculo de
valor de carteira.

Implementei a funcionalidade de **holdings (posições) por usuário e o
dashboard da carteira**:

- Nova tabela `holdings` (migração `20260329170000_create_holdings`),
  relacionando `user_id` + `asset_id` + `quantity`, com constraint `UNIQUE`
  para impedir posições duplicadas.
- Novo model `Holding` (`src/models.rs`), com o método `total_value()`
  (`quantidade * valor_unitário`).
- Dois métodos novos no `Repository` (`src/repository.rs`):
  - `list_holdings(user_id)`: lista as posições do usuário já com os dados
    do ativo (`JOIN` com `assets`).
  - `upsert_holding(user_id, asset_id, quantity)`: cria a posição se ela não
    existir, ou apenas atualiza a quantidade se já existir (`INSERT ... ON
    CONFLICT DO UPDATE`).
- Nova rota `GET /dashboard` (`src/routes/frontend.rs`), que renderiza um
  template Askama (`templates/dashboard.html`) mostrando a tabela de
  posições, o valor total da carteira e um formulário para adicionar ou
  atualizar uma posição.
- Nova rota `POST /holdings`, que recebe o formulário e chama
  `upsert_holding`.
- A rota `/` agora redireciona usuários autenticados direto para
  `/dashboard`, em vez de mostrar apenas um texto de saudação.

## Como testar

Testes de repositório usando um banco de testes real (via `sqlx::test`, que
sobe/derruba um banco isolado por teste, aplicando as migrações
automaticamente):

```bash
cargo test
```

Testes adicionados para a nova funcionalidade
(`src/routes/frontend.rs::tests`):

- `test_list_holdings_computes_totals`: garante que o `JOIN` retorna o ativo
  certo e que `total_value()` calcula corretamente.
- `test_upsert_holding_creates_and_updates`: garante que a primeira chamada
  cria a posição e que uma segunda chamada sobre o mesmo ativo **atualiza**
  a quantidade em vez de duplicar a linha.

Para testar manualmente pela interface:

1. Suba a aplicação normalmente (`docker compose up -d` + `cargo run`).
2. Cadastre pelo menos um ativo pela API (veja exemplo acima).
3. Acesse `http://localhost:3000/login`, entre com um usuário novo.
4. Você será redirecionado para `/dashboard`. Escolha o ativo e a
   quantidade no formulário e clique em "salvar".
5. A tabela e o valor total da carteira são atualizados na hora.

## O que eu aprendi

- Como o **extractor pattern** do Axum (`FromRequestParts`) permite implementar
  autenticação (`User`, `Admin`) e acesso ao banco (`Repository`) de forma
  declarativa, apenas assinando o handler com o tipo certo.
- Como usar `INSERT ... ON CONFLICT ... DO UPDATE` no Postgres para
  implementar um "upsert" idempotente, evitando ter que checar antes se o
  registro já existe.
- Como o SQLx verifica as queries em tempo de compilação contra o banco real
  (por isso é necessário ter o Postgres rodando, via Docker Compose, mesmo
  só para compilar o projeto).
- Como o Askama compila os templates HTML junto com o restante do código,
  dando erros de compilação se um campo referenciado no template não existir
  na struct — o que pega bastante erro de "digitação" cedo.
- Como estruturar testes de integração com `sqlx::test` e fixtures SQL
  reutilizáveis (`src/routes/fixtures`), montando um cenário de dados antes
  de cada teste sem precisar repetir os `INSERT`s no corpo do teste.

## Possíveis próximos passos

- Calcular também a variação percentual da carteira ao longo do tempo
  (exigiria guardar um histórico de preços).
- Adicionar um botão de "remover posição" (quantidade zero) no dashboard.
- Trocar a chave de admin fixa (`im-the-admin`) por um sistema de papéis
  (roles) de verdade, ligado à tabela `users`.
