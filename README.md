# Open QCY

Controle o **QCY H3** pelo computador. O Open QCY mostra a bateria do fone e permite trocar o cancelamento de ruído, o equalizador e o modo de baixa latência por Bluetooth. É um projeto independente da QCY.

[Instalação no Windows](#instalação-no-windows) · [Como usar](#como-usar) · [Solução de problemas](#solução-de-problemas) · [Compilar a partir do código](#compilar-a-partir-do-código)

![Tela principal do Open QCY com foto do QCY H3, bateria de 90%, status Conectado e cards de Som ambiente, EQ e Game Mode](docs/imagens/open-qcy-tela.png)

*Interface atual com conexão e bateria simuladas para a captura.*

## Funcionalidades

| Recurso | Como funciona |
| --- | --- |
| Conexão automática | Ao abrir, o app tenta usar o endereço Bluetooth salvo ou procura pelo anúncio `QCY H3-APP`. |
| Bateria | Mostra a porcentagem informada pelo fone e a atualiza a cada 30 segundos enquanto conectado. O aviso a 20% ou menos é opcional. |
| Som ambiente | Clique no card para alternar entre **Normal**, **Barulho**, **Adaptável** e **Transparência**. O fone confirma a troca antes de o app salvar a preferência. |
| Equalizador | Clique em **EQ** para alternar entre **Padrão**, **Pop**, **Graves**, **Rock** e **Suave**. O degradê muda com o preset e a transição respeita a preferência por movimento reduzido. |
| Game Mode | Clique no card para ligar ou desligar o modo de baixa latência. O estado mostrado é o confirmado pelo fone. |
| Bandeja do sistema | Consulte a bateria e alterne Som ambiente ou Game Mode sem abrir a janela. |
| Atalhos globais | **Ctrl + Alt + Shift + N** alterna Som ambiente. **Ctrl + Alt + Shift + G** alterna Game Mode. O menu da bandeja mostra os atalhos que o sistema conseguiu registrar. |

O projeto tem como alvo o **QCY H3 comum**. A disponibilidade de alguns controles depende do firmware. H3 Pro, H3S e outros modelos ainda precisam de validação específica.

## Instalação no Windows

Você precisa de um PC com Windows, Bluetooth habilitado e o QCY H3 pareado. O instalador `-setup.exe` instala o aplicativo e cria a entrada **Open QCY** no menu Iniciar. Com esse arquivo, você pode pular a etapa de compilação.

1. Abra [Releases do Open QCY](https://github.com/feapolina/open-qcy/releases). Se houver uma versão publicada, baixe o arquivo terminado em `_x64-setup.exe` em **Assets** para um PC Windows x64. Se você já recebeu o instalador, use o arquivo recebido. Se o instalador ainda não estiver disponível, siga [Gerar o instalador do Windows](#gerar-o-instalador-do-windows).
2. Feche qualquer instância do Open QCY usando **Sair** no menu da bandeja. Em seguida, abra o `-setup.exe` e siga as instruções. O instalador pode solicitar internet se o [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) precisar ser instalado.
3. No menu Iniciar, digite **Open QCY** e abra o aplicativo. Se quiser acesso com um clique, fixe-o no menu Iniciar ou na barra de tarefas.
4. Em **Configurações → Bluetooth e dispositivos** do Windows, confirme que o **QCY H3** está pareado. Se quiser ouvir o áudio do computador no fone, selecione **QCY H3** como saída de som.

Instaladores gerados localmente podem vir sem assinatura digital. Baixe o arquivo de uma fonte em que você confia ou compile a sua cópia pelo código deste repositório.

## Como usar

1. Ligue o QCY H3 perto do computador. Se o app oficial da QCY estiver conectado ao fone no celular, feche-o para liberar a conexão de controle.
2. Abra o Open QCY e espere o status **Conectado**, abaixo da bateria. Se a tentativa automática falhar, clique em **Conectar**.
3. Clique em **Som ambiente**, **EQ** ou **Game Mode**. Em **Opções de som** você pode consultar o fone, reaplicar o modo de som preferido ao conectar e ativar o aviso de bateria baixa.
4. Fechar a janela mantém o app na bandeja. Procure o ícone do Open QCY perto do relógio, inclusive sob a seta de ícones ocultos. Use **Abrir Open QCY** para voltar à janela ou **Sair** para encerrar.

![Open QCY com o preset Pop, Game Mode ativado e o painel Opções de som aberto, mostrando a consulta e o aviso de bateria a 20%](docs/imagens/open-qcy-opcoes.png)

*Captura com conexão simulada para mostrar as opções de som.*

## Solução de problemas

| Sintoma | O que conferir |
| --- | --- |
| O app não encontra o fone | Confira se o Bluetooth está ligado, se o fone está próximo e se o app da QCY no celular foi fechado. Abra **Endereços Bluetooth** e use **Buscar endereço BLE**. |
| Há mais de um QCY H3 por perto | Em **Endereços Bluetooth**, informe manualmente o endereço BLE do seu fone. O endereço de controle BLE pode ser diferente do endereço Bluetooth usado para áudio. |
| O fone toca áudio, mas o app está desconectado | O controle usa uma conexão Bluetooth de baixa energia separada do áudio. Tente **Conectar** novamente com o app oficial fechado. |
| Bateria indisponível ou preset sem confirmação | Use **Opções de som → Consultar** ou reconecte o fone. Alguns firmwares podem responder de forma diferente. |
| Um atalho não aparece no menu da bandeja | O sistema pode ter reservado a combinação para outro aplicativo. Use a opção correspondente no menu da bandeja. |
| O aviso de bateria não aparece | Confirme que o aviso está marcado em **Opções de som** e que o Windows permite notificações do Open QCY. |

Ao [relatar um problema](https://github.com/feapolina/open-qcy/issues), informe o modelo, a versão do firmware, o sistema operacional e a mensagem de erro. Evite incluir endereços Bluetooth ou capturas brutas de tráfego.

## Compilar a partir do código

### Gerar o instalador do Windows

1. Instale **Node.js 22.12+**, **Rust estável** com o toolchain MSVC e os pré-requisitos do Tauri para Windows. Os principais são **Microsoft C++ Build Tools** com a carga de trabalho **Desenvolvimento para desktop com C++** e **WebView2**. [Guia de pré-requisitos do Tauri](https://v2.tauri.app/start/prerequisites/#windows)
2. Na página do projeto no GitHub, selecione a branch que contém este README e escolha **Code → Download ZIP**. Extraia o ZIP e abra o PowerShell na pasta que contém `package.json` e `src-tauri`. Se você já recebeu a pasta do projeto, abra o terminal nela.
3. Instale as dependências e gere o instalador.

   ```powershell
   npm ci
   npm run tauri build -- --bundles nsis
   ```
4. Abra `src-tauri\target\release\bundle\nsis\` e execute o arquivo `Open QCY_<versão>_x64-setup.exe`. Depois da instalação, procure **Open QCY** no menu Iniciar. Esse `-setup.exe` é o arquivo para instalar o app em outro PC. [Guia de instaladores do Tauri](https://v2.tauri.app/distribute/windows-installer/)

### Linux e desenvolvimento

No Linux, instale os pré-requisitos do Tauri, BlueZ, `bluetoothctl` e os cabeçalhos do D-Bus, como `libdbus-1-dev` no Debian e Ubuntu. O suporte à bandeja depende do ambiente gráfico. Em **Endereços Bluetooth**, informe também o endereço Bluetooth de áudio retornado por `bluetoothctl devices`. Pode haver uma pausa breve no áudio durante a recuperação da conexão de controle. [Pré-requisitos do Tauri para Linux](https://v2.tauri.app/start/prerequisites/#linux)

```sh
npm ci
npm run tauri dev
npm run tauri build -- --bundles deb
```

A interface usa Tauri 2, React, TypeScript, Vite e Tailwind CSS. O controle Bluetooth usa Rust, btleplug e RCSP sobre GATT. As consultas e comandos podem variar por firmware. [Referência do protocolo H3](https://github.com/tsnery/h3-control/blob/main/docs/protocol/qcy-h3-rcsp.md)

### Terminal e testes

```sh
cargo run --manifest-path src-tauri/Cargo.toml --no-default-features --bin open-qcy-cli -- status
cargo run --manifest-path src-tauri/Cargo.toml --no-default-features --bin open-qcy-cli -- set transparencia
cargo test --manifest-path src-tauri/Cargo.toml --no-default-features --locked
npm run build
```

A ferramenta de terminal aceita `--config`, `--ble-address` e `--audio-address` antes do subcomando. No Windows, as preferências ficam em `%APPDATA%\qcy-h3\settings.json`. No Linux, o app usa `$XDG_CONFIG_HOME/qcy-h3/settings.json` ou `~/.config/qcy-h3/settings.json`. O app lê as preferências da versão anterior em Python e preserva arquivos de configuração corrompidos.
