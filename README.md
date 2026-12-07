# TigerBank 🏦

Sistema bancário com caixa eletrônico seguro, desenvolvido como projeto acadêmico para simular operações bancárias e aplicar conceitos de programação, banco de dados e segurança da informação.

## 📌 Sobre o projeto

O TigerBank é uma aplicação bancária fictícia que permite o gerenciamento de clientes e contas, além da realização de operações financeiras simuladas.

O projeto tem como objetivo desenvolver um sistema organizado e seguro, com controle de acesso às informações de cada usuário e registro das movimentações realizadas.

> **Aviso:** o TigerBank é um projeto acadêmico. Não realiza operações financeiras reais.

## 🎯 Funcionalidades

- Cadastro de clientes
- Abertura e gerenciamento de contas bancárias
- Consulta de saldo
- Transferências fictícias entre contas
- Histórico de movimentações
- Autenticação de usuários
- Controle de acesso às informações de cada cliente

## 🛠️ Tecnologias utilizadas

| Tecnologia                 | Utilização                                   |
| -------------------------- | -------------------------------------------- |
| **Rust**                   | Linguagem principal do sistema               |
| **Axum**                   | Framework para criação da API HTTP           |
| **SQLx**                   | Acesso e interação com o banco de dados      |
| **SQLite**                 | Armazenamento persistente dos dados          |
| **Serde**                  | Serialização e desserialização de dados JSON |
| **Tokio**                  | Runtime assíncrono utilizado pelo servidor   |
| **HTML, CSS e JavaScript** | Interface web planejada para o sistema       |

## 🏗️ Arquitetura

O sistema utiliza uma arquitetura cliente-servidor:

- **Backend:** responsável pelas regras de negócio, validações e operações bancárias.
- **API REST:** permite a comunicação entre o frontend e o backend por meio de requisições HTTP.
- **Banco de dados:** armazena clientes, contas e movimentações.
- **Frontend:** interface para interação dos usuários com o sistema.

## 🗄️ Banco de dados

O SQLite é utilizado para armazenar os dados de forma persistente.

As principais entidades do sistema são:

- **Clientes:** informações dos usuários cadastrados.
- **Contas:** contas bancárias vinculadas aos clientes.
- **Movimentações:** registros de transferências e demais operações realizadas.

## 🔐 Segurança

O projeto considera medidas de segurança para proteger as informações dos usuários e garantir a integridade das operações, incluindo:

- Autenticação de usuários
- Controle de acesso por conta
- Validação dos dados recebidos
- Proteção contra operações inválidas
- Uso de transações no banco de dados para operações financeiras

## 🚀 Executando o projeto

### Pré-requisitos

- Rust e Cargo
- Git

### Instalação

Clone o repositório:

```bash
git clone https://github.com/oAndersu/TigerBank.git
```

Entre no diretório:

```bash
cd TigerBank
```

Compile e execute o projeto:

```bash
cargo run
```

O servidor será iniciado localmente, disponibilizando a API HTTP.

## 📚 Objetivos acadêmicos

O desenvolvimento do TigerBank permite aplicar conhecimentos de:

- Programação com Rust
- Desenvolvimento de APIs
- Banco de dados relacional
- Modelagem de dados
- Programação assíncrona
- Segurança e controle de acesso
- Organização e versionamento de projetos com Git

## 📈 Status do desenvolvimento

O projeto está em desenvolvimento.

As funcionalidades de cadastro de clientes, consulta de clientes e abertura de contas já foram implementadas. As demais funcionalidades estão previstas para as próximas etapas.

## 👨‍💻 Autor

Desenvolvido por [Anderson ](https://github.com/oAndersu)Silva, como projeto acadêmico do curso técnico de informática integrado ao ensino médio.
