# 👁️ Zanvexis Shield - Process Sentry

> Monitoramento de processos em tempo real focado em detectar comportamentos maliciosos e "Fileless Malware".

![Rust](https://img.shields.io/badge/Made_with-Rust-orange?style=for-the-badge&logo=rust)
![Platform](https://img.shields.io/badge/Platform-Windows-blue?style=for-the-badge&logo=windows)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

## 📖 Sobre o Projeto

O **Process Sentry** é a segunda ferramenta da suíte *Zanvexis Shield*. Enquanto o *Persistence Hunter* foca em como os vírus iniciam, o **Process Sentry** foca no que está rodando na memória RAM agora.

Muitos malwares modernos (Droppers, Miners e Infostealers) tentam se esconder usando nomes genéricos (como `svchost.exe` ou `chrome.exe`) mas executam a partir de diretórios temporários ou se injetam na memória para não deixar rastros no disco. Esta ferramenta expõe essas anomalias.

## 🚀 Funcionalidades

- **Detecção de Diretórios Suspeitos:** Alerta imediatamente se um processo estiver rodando de pastas como `AppData\Local\Temp` (comportamento clássico de Droppers).
- **Análise de "Fileless":** Identifica processos que não possuem um caminho de origem no disco (podem ser processos do sistema ou injeção de código).
- **Caça-Mineradores:** Lista os processos com maior consumo de memória RAM para identificar cripto-mineradores escondidos.
- **Sanitização de Nomes:** Tratamento de caracteres especiais do Windows para leitura clara dos logs.

## 🛠️ Como Usar

### Pré-requisitos
- Rust instalado (Cargo).
- Sistema Operacional Windows.

### Rodando a ferramenta

1. Clone o repositório:
   ```bash
   git clone [https://github.com/SEU_USUARIO/process_sentry.git](https://github.com/SEU_USUARIO/process_sentry.git)
   cd process_sentry
Execute o scanner:

Bash

cargo run
💡 Dica Pro (Modo Administrador)
Para visualizar os caminhos de processos protegidos do sistema (System32), execute o terminal ou o arquivo .exe como Administrador. Isso elimina os alertas de "MISTÉRIO" causados por falta de permissão de leitura.

Gerando o Executável (.exe)
Para criar a versão portátil otimizada:

Bash

cargo build --release
O arquivo estará em: target/release/process_sentry.exe

📦 Dependências
sysinfo - Para acesso de baixo nível ao Kernel e hardware.

⚠️ Aviso Legal
Esta ferramenta é destinada para fins educacionais e de pesquisa em segurança. O autor não se responsabiliza pelo uso indevido.

Desenvolvido com 🦀 por [vinicius / Zanvexis]