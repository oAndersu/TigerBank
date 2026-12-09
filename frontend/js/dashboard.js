const token = sessionStorage.getItem("token");
sessionStorage.removeItem("conta_id");

if (!token) {
    window.location.replace("index.html");
}

const formulario = document.getElementById("consulta-form");
const mensagem = document.getElementById("mensagem");

formulario.addEventListener("submit", async (event) => {
    event.preventDefault();

    const id = document.getElementById("conta_id").value;

    mensagem.textContent = "";

    try {
        const resposta = await fetch(`/contas/${id}`, {
            headers: {
                Authorization: `Bearer ${token}`
            }
        });

        if (resposta.status === 401) {
            sessionStorage.clear();
            window.location.replace("index.html");
            return;
        }

        if (resposta.status === 403) {
            mensagem.textContent = "Você não possui acesso a essa conta.";
            return;
        }

        if (!resposta.ok) {
            mensagem.textContent = "Não foi possível consultar a conta.";
            return;
        }

        const conta = await resposta.json();

        document.getElementById("saldo").textContent =
            conta.saldo.toLocaleString("pt-BR", {
                style: "currency",
                currency: "BRL"
            });

        document.getElementById("numero-conta").textContent =
            `Conta nº ${conta.id}`;

        sessionStorage.setItem("conta_id", conta.id);

    } catch (erro) {
        mensagem.textContent = "Erro de conexão com o servidor.";
    }
});

document.getElementById("sair").addEventListener("click", () => {
    sessionStorage.clear();
    window.location.replace("index.html");
});
const transferenciaForm = document.getElementById(
    "transferencia-form"
);

const mensagemTransferencia = document.getElementById(
    "mensagem-transferencia"
);

document.getElementById("transferir").addEventListener("click", () => {
    if (!sessionStorage.getItem("conta_id")) {
        mensagem.textContent = "Consulte sua conta primeiro.";
        return;
    }

    transferenciaForm.hidden = !transferenciaForm.hidden;
});

transferenciaForm.addEventListener("submit", async (event) => {
    event.preventDefault();

    const conta_origem = Number(
        sessionStorage.getItem("conta_id")
    );

    const conta_destino = Number(
        document.getElementById("conta_destino").value
    );

    const valor = Number(
        document.getElementById("valor").value
    );

    mensagemTransferencia.style.color = "#f87171";

    try {
        const resposta = await fetch("/transferencias", {
            method: "POST",
            headers: {
                "Authorization": `Bearer ${token}`,
                "Content-Type": "application/json"
            },
            body: JSON.stringify({
                conta_origem,
                conta_destino,
                valor
            })
        });

        if (resposta.status === 401) {
            sessionStorage.clear();
            window.location.replace("index.html");
            return;
        }

        if (resposta.status === 403) {
            mensagemTransferencia.textContent = "Acesso negado.";
            return;
        }

        if (resposta.status === 400) {
            mensagemTransferencia.textContent =
                "Saldo insuficiente ou transferência inválida.";
            return;
        }

        if (resposta.status === 404) {
            mensagemTransferencia.textContent =
                "Conta não encontrada.";
            return;
        }

        if (!resposta.ok) {
            mensagemTransferencia.textContent =
                "Erro ao realizar transferência.";
            return;
        }

        mensagemTransferencia.style.color = "#4ade80";
        mensagemTransferencia.textContent =
            "Transferência realizada com sucesso!";

        transferenciaForm.reset();

        // Atualiza o saldo exibido
        document.getElementById("conta_id").value = conta_origem;
        formulario.requestSubmit();

    } catch (erro) {
        mensagemTransferencia.textContent =
            "Erro de conexão com o servidor.";
    }
});
const extratoContainer = document.getElementById("extrato-container");
const lista = document.getElementById("lista-movimentacoes");
const mensagemExtrato = document.getElementById("mensagem-extrato");

document.getElementById("extrato").addEventListener("click", async () => {

    const conta_id = Number(sessionStorage.getItem("conta_id"));

    if (!conta_id) {
        mensagem.textContent = "Consulte sua conta primeiro.";
        return;
    }

    extratoContainer.hidden = false;
    lista.replaceChildren();
    mensagemExtrato.textContent = "";

    try {
        const resposta = await fetch(
            `/contas/${conta_id}/movimentacoes`, {
                headers: {
                    Authorization: `Bearer ${token}`
                }
            }
        );

        if (resposta.status === 401) {
            sessionStorage.clear();
            window.location.replace("index.html");
            return;
        }

        if (!resposta.ok) {
            mensagemExtrato.textContent = "Erro ao consultar extrato.";
            return;
        }

        const movimentacoes = await resposta.json();

        if (movimentacoes.length === 0) {
            mensagemExtrato.textContent = "Nenhuma movimentação encontrada.";
            return;
        }

        for (const mov of movimentacoes) {
            const entrada = mov.conta_destino === conta_id;

            const valor = mov.valor.toLocaleString("pt-BR", {
                style: "currency",
                currency: "BRL"
            });

            const item = document.createElement("div");
            item.className = "movimentacao";

            const descricao = document.createElement("div");

            const titulo = document.createElement("strong");
            titulo.textContent = entrada
                ? "Transferência recebida"
                : "Transferência enviada";

            const detalhes = document.createElement("p");
            detalhes.textContent = `Conta ${entrada
                ? mov.conta_origem
                : mov.conta_destino} | ${mov.data}`;

            const quantia = document.createElement("strong");
            quantia.className = entrada ? "entrada" : "saida";
            quantia.textContent = `${entrada ? "+" : "-"} ${valor}`;

            descricao.append(titulo, detalhes);
            item.append(descricao, quantia);
            lista.appendChild(item);
        }

    } catch (erro) {
        mensagemExtrato.textContent = "Erro de conexão com o servidor.";
    }
});
async function carregarContas() {
    if (!token) return;

    const seletor = document.getElementById("conta_id");

    try {
        const resposta = await fetch("/contas", {
            headers: {
                Authorization: `Bearer ${token}`
            }
        });

        if (resposta.status === 401) {
            sessionStorage.clear();
            window.location.replace("index.html");
            return;
        }

        if (!resposta.ok) {
            throw new Error("Erro ao carregar contas.");
        }

        const contas = await resposta.json();

        seletor.replaceChildren();

        if (contas.length === 0) {
            mensagem.textContent = "Você ainda não possui contas.";
            return;
        }

        for (const conta of contas) {
            const opcao = document.createElement("option");

            opcao.value = conta.id;
            opcao.textContent = `Conta nº ${conta.id}`;

            seletor.appendChild(opcao);
        }

        // Seleciona automaticamente a primeira conta
        seletor.value = contas[0].id;
        formulario.requestSubmit();

    } catch (erro) {
        mensagem.textContent = "Não foi possível carregar suas contas.";
    }
}

document.getElementById("conta_id").addEventListener("change", () => {
    extratoContainer.hidden = true;
    transferenciaForm.hidden = true;
    sessionStorage.removeItem("conta_id");
    formulario.requestSubmit();
});

carregarContas();