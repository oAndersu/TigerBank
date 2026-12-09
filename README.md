# 🐯 TigerBank

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![SQLite](https://img.shields.io/badge/SQLite-003B57?style=for-the-badge&logo=sqlite&logoColor=white)
![HTML5](https://img.shields.io/badge/HTML5-E34F26?style=for-the-badge&logo=html5&logoColor=white)
![CSS3](https://img.shields.io/badge/CSS3-1572B6?style=for-the-badge&logo=css3&logoColor=white)
![JavaScript](https://img.shields.io/badge/JavaScript-F7DF1E?style=for-the-badge&logo=javascript&logoColor=black)

**TigerBank** é um sistema bancário fictício desenvolvido como projeto acadêmico de curso técnico em Informática. Seu objetivo é simular operações bancárias e demonstrar a integração entre interfaces web, APIs REST, bancos de dados relacionais e mecanismos de autenticação e controle de acesso.

O projeto utiliza Rust no backend e HTML, CSS e JavaScript puro no frontend, com uma interface de identidade visual preta e laranja.

## Funcionalidades

- [x] Cadastro de clientes e usuários.
- [x] Login utilizando CPF e senha.
- [x] Criação de contas bancárias com saldo inicial zero.
- [x] Dashboard com consulta de saldo.
- [x] Listagem e seleção automática das próprias contas.
- [x] Transferências fictícias entre contas.
- [x] Histórico de movimentações com identificação de entradas e saídas.
- [x] Atualização do saldo após transferências.
- [x] Autenticação JWT e controle de acesso às operações bancárias.
- [x] Logout e gerenciamento de sessão no navegador.

## Tecnologias utilizadas

| Tecnologia | Finalidade |
|---|---|
| Rust | Linguagem principal do backend |
| Axum | API REST e roteamento HTTP |
| Tokio | Execução assíncrona |
| SQLx | Comunicação com o banco de dados |
| SQLite | Persistência dos dados |
| Serde / Serde JSON | Serialização e desserialização |
| Argon2 | Hash de senhas com salt |
| JSON Web Token (JWT) | Autenticação de usuários |
| Dotenvy | Carregamento de variáveis de ambiente |
| Tower HTTP | Disponibilização dos arquivos estáticos |
| HTML, CSS e JavaScript | Interface web e integração com a API |

## Arquitetura

```mermaid
flowchart TD
    A[Frontend: HTML, CSS e JavaScript] -->|Requisições HTTP / JSON| B[API REST: Axum]
    B --> C[Middleware JWT nas rotas protegidas]
    C --> D[Rotas e regras de negócio]
    B -->|Rotas públicas| D
    D -->|SQLx| E[(SQLite)]
    D --> F[Argon2 e JWT]
```

O próprio servidor Axum disponibiliza o frontend e a API, permitindo que ambos funcionem na mesma origem, sem a necessidade de um servidor web separado.

### Estrutura do projeto

```text
TigerBank/
├── src/
│   ├── main.rs
│   ├── database.rs
│   ├── models/
│   │   ├── mod.rs
│   │   ├── cliente.rs
│   │   ├── conta.rs
│   │   ├── nova_conta.rs
│   │   ├── transferencia.rs
│   │   └── usuario.rs
│   └── routes/
│       ├── mod.rs
│       ├── auth.rs
│       ├── clientes.rs
│       ├── contas.rs
│       ├── login.rs
│       ├── movimentacoes.rs
│       ├── transferencias.rs
│       └── usuarios.rs
├── frontend/
│   ├── index.html
│   ├── cadastro.html
│   ├── dashboard.html
│   ├── css/
│   │   └── style.css
│   └── js/
│       ├── login.js
│       ├── cadastro.js
│       └── dashboard.js
├── Cargo.toml
├── Cargo.lock
├── .gitignore
└── README.md
```

O arquivo `.env` deve ser criado localmente. O banco `banco.db` armazena os dados da aplicação e não deve conter informações pessoais reais.

## Segurança

- Senhas armazenadas como hashes Argon2 com salt, e não em texto puro.
- Tokens JWT com validade de uma hora.
- Middleware de autenticação nas rotas bancárias protegidas.
- Verificação de propriedade da conta antes de consultar saldo, acessar extratos ou realizar transferências.
- Consultas SQL parametrizadas.
- Validação de valores, saldo suficiente e contas de origem e destino.
- Transações SQL para garantir a atomicidade das transferências.
- Segredo JWT configurado por variável de ambiente.
- Token armazenado no `sessionStorage` durante a sessão do navegador.

## Banco de dados

O SQLite organiza os dados em quatro tabelas principais:

| Tabela | Responsabilidade |
|---|---|
| `clientes` | Identificação e cadastro dos clientes |
| `usuarios` | Credenciais de autenticação |
| `contas` | Contas bancárias e saldos |
| `movimentacoes` | Histórico de transferências |

## Rotas da API

| Método | Endpoint | Descrição | Autenticação |
|---|---|---|---|
| POST | `/clientes` | Cadastrar cliente | Não |
| POST | `/usuarios` | Registrar credenciais | Não |
| POST | `/login` | Autenticar e gerar JWT | Não |
| GET | `/contas` | Listar as próprias contas | Sim |
| POST | `/contas` | Criar uma conta própria | Sim |
| GET | `/contas/{id}` | Consultar conta e saldo | Sim |
| POST | `/transferencias` | Realizar transferência | Sim |
| GET | `/contas/{id}/movimentacoes` | Consultar extrato | Sim |

As rotas protegidas exigem o cabeçalho `Authorization: Bearer <token>`.

## Como executar

### Pré-requisitos

- Rust e Cargo instalados ([rustup.rs](https://rustup.rs/)).
- Git.
- OpenSSL, caso deseje utilizar o comando abaixo para gerar o segredo JWT.
- SQLite CLI (opcional, para inspeção local do banco).

### 1. Clone o repositório

```bash
git clone https://github.com/oAndersu/TigerBank.git
cd TigerBank
```

### 2. Configure o ambiente

Crie um arquivo `.env` na raiz do projeto com a variável:

```env
JWT_SECRET=seu_segredo_aleatorio
```

Para gerar um segredo aleatório no Linux:

```bash
openssl rand -hex 32
```

Copie o resultado para a variável `JWT_SECRET`. Nunca publique esse segredo.

### 3. Confira o caminho do banco de dados

Caso `src/database.rs` ainda utilize um caminho absoluto específico do ambiente de desenvolvimento original, ajuste-o para um caminho válido em sua máquina antes de executar o projeto.

### 4. Inicie o servidor

```bash
cargo run
```

Acesse no navegador:

**http://127.0.0.1:3000**

Não é necessário instalar Node.js nem iniciar um servidor separado para o frontend.

## Utilização

1. Acesse a tela de cadastro e informe nome, CPF fictício e senha com pelo menos oito caracteres.
2. Realize o login utilizando CPF e senha.
3. Consulte o saldo e selecione uma de suas contas no dashboard.
4. Realize transferências entre contas de teste com saldo disponível.
5. Consulte o extrato para visualizar entradas e saídas.

As contas são criadas com saldo zero. Para uma demonstração local, é possível definir um saldo fictício diretamente no SQLite (utilize apenas uma conta de teste existente):

```bash
sqlite3 banco.db "UPDATE contas SET saldo = 1000.0 WHERE id = 1;"
```

Essa alteração administrativa não gera uma movimentação no extrato.

## Exemplo de utilização da API

### Login

```bash
curl -i -X POST http://127.0.0.1:3000/login \
  -H "Content-Type: application/json" \
  -d '{"cpf":"SEU_CPF_DE_TESTE","senha":"SUA_SENHA"}'
```

Armazene o token retornado em uma variável:

```bash
TOKEN="COLE_O_TOKEN_AQUI"
```

### Consultar as próprias contas

```bash
curl -i http://127.0.0.1:3000/contas \
  -H "Authorization: Bearer $TOKEN"
```

### Realizar uma transferência

```bash
curl -i -X POST http://127.0.0.1:3000/transferencias \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"conta_origem":1,"conta_destino":2,"valor":50.0}'
```

Use contas existentes e um token do proprietário da conta de origem.

## Testes realizados

O projeto foi validado manualmente pelo terminal e pelo navegador, incluindo:

| Cenário | Resultado esperado e observado |
|---|---|
| Login válido | Autenticação bem-sucedida |
| Cadastro e abertura de conta válidos | Conta criada |
| Consulta da própria conta | `200 OK` |
| Acesso a conta de outro cliente | `403 Forbidden` |
| Operação bancária sem token | `401 Unauthorized` |
| Transferência válida | `200 OK` |
| Transferência com saldo insuficiente | `400 Bad Request` |
| Consulta do próprio extrato | `200 OK` |
| Consulta de extrato de outro cliente | `403 Forbidden` |
| Seleção de contas pelo dashboard | Saldo e extrato da conta selecionada |

## Limitações e melhorias futuras

O TigerBank é um protótipo acadêmico, não um sistema financeiro de produção. Não realiza transações com dinheiro real e não deve receber dados pessoais reais.

Possíveis evoluções:

- Unificar o cadastro de cliente, credenciais e conta em uma operação transacional e revisar o vínculo de identidade no cadastro público.
- Revisar todas as rotas de dados pessoais e suas permissões.
- Armazenar valores monetários em centavos inteiros, em vez de ponto flutuante.
- Implementar testes automatizados, limitação de tentativas de login e mecanismos adicionais de proteção de sessão.
- Adicionar depósitos fictícios, auditoria e recuperação de senha.

## Autor

Desenvolvido por [oAndersu](https://github.com/oAndersu) como projeto acadêmico de curso técnico em Informática.
