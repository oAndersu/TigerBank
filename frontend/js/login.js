const formulario = document.getElementById("login-form");
const mensagem = document.getElementById("mensagem");

formulario.addEventListener("submit", async (event) => {
    event.preventDefault();

    const cpf = document.getElementById("cpf").value.trim();

    const senha = document.getElementById("senha").value;

    mensagem.textContent = "";

    try {
       const resposta = await fetch("/login", {
    method: "POST",
    headers: {
        "Content-Type": "application/json"
    },
    body: JSON.stringify({
        cpf,
        senha
    })
});

        if (!resposta.ok) {
            mensagem.textContent = resposta.status === 401
                ? "ID ou senha incorretos."
                : "Não foi possível realizar o login.";
            return;
        }

        const dados = await resposta.json();

        if (!dados.token) {
            mensagem.textContent = "Token não recebido.";
            return;
        }

        sessionStorage.setItem("token", dados.token);

        window.location.href = "dashboard.html";

    } catch (erro) {
        mensagem.textContent = "Erro de conexão com o servidor.";
    }
});