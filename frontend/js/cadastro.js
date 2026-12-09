const formulario = document.getElementById("cadastro-form");
const mensagem = document.getElementById("mensagem");

async function post(rota, dados, token = null) {
    const headers = {
        "Content-Type": "application/json"
    };

    if (token) {
        headers.Authorization = `Bearer ${token}`;
    }

    const resposta = await fetch(rota, {
        method: "POST",
        headers,
        body: JSON.stringify(dados)
    });

    if (!resposta.ok) {
        throw new Error(`${rota}: erro ${resposta.status}`);
    }

    return resposta.json();
}

formulario.addEventListener("submit", async (event) => {
    event.preventDefault();

    const nome = document.getElementById("nome").value.trim();
    const cpf = document.getElementById("cpf").value.trim();
    const senha = document.getElementById("senha").value;
    const confirmar = document.getElementById("confirmar-senha").value;

    mensagem.style.color = "#f87171";

    if (senha !== confirmar) {
        mensagem.textContent = "As senhas não coincidem.";
        return;
    }

    const botao = formulario.querySelector("button");
    botao.disabled = true;

    try {
        // Cadastra o cliente
        const cliente = await post("/clientes", {
            nome,
            cpf
        });

        // Registra a senha
        await post("/usuarios", {
            cliente_id: cliente.cliente_id,
            senha
        });

        // Realiza o login
        const login = await post("/login", {
            cpf,
            senha
        });

        // Abre a conta bancária
        const conta = await post("/contas", {
            cliente_id: cliente.cliente_id
        }, login.token);

        mensagem.style.color = "#4ade80";
        mensagem.textContent =
            `Cadastro realizado! Sua conta é a nº ${conta.id}.`;

        formulario.reset();

    } catch (erro) {
        mensagem.textContent =
            "Não foi possível concluir o cadastro. " + erro.message;
    } finally {
        botao.disabled = false;
    }
});