# Open QCY

Aplicativo desktop para consultar e alterar o cancelamento de ruído do QCY H3. O backend usa Rust e btleplug para Bluetooth LE. A interface usa Tauri 2, React, TypeScript, Vite, Tailwind CSS e componentes do shadcn/ui.

## Uso

1. Ligue o QCY H3 e feche o app oficial no celular se ele estiver conectado ao fone.
2. Ao abrir, o app tenta conectar automaticamente. Se o campo BLE estiver vazio, ele busca um anúncio `QCY H3-APP`. Se houver vários candidatos ou o fone anunciar sem nome, abra **Endereços Bluetooth** para preencher o endereço BLE e clique em **Conectar**.
3. No Linux, preencha também o endereço Bluetooth de áudio em **Endereços Bluetooth**. Você pode encontrá-lo com `bluetoothctl devices`. No Windows, o campo de áudio é opcional.
4. Clique em **Som ambiente** para alternar entre **Normal**, **Barulho**, **Adaptável** e **Transparência**. O modo só é salvo após confirmação pelo fone.

Em **Opções de som** você pode consultar o modo atual e marcar **Restaurar modo preferido ao conectar** para reaplicar a preferência na próxima conexão. No Linux, pode haver uma breve pausa de áudio durante a recuperação da conexão de controle.

A porcentagem de bateria abaixo da [foto oficial do QCY H3](https://www.qcy.com/products/qcy-h3-wireless-headphone) vem do próprio fone. O app atualiza a leitura a cada 30 segundos enquanto conectado, inclusive na bandeja. Em **Opções de som**, você pode ativar o aviso de bateria a 20%.

O menu do ícone na bandeja mostra a bateria e permite alternar **Som ambiente** e **Game Mode**. Fechar a janela mantém o app na bandeja. Use **Sair** no menu para encerrar. Quando disponíveis, **Ctrl+Alt+Shift+N** alterna o som ambiente e **Ctrl+Alt+Shift+G** alterna o Game Mode. O menu indica quais atalhos foram registrados.

Clique no card **EQ** para alternar entre **Padrão**, **Pop**, **Graves**, **Rock** e **Suave**. O app mostra o preset após confirmar a configuração no fone. A disponibilidade depende do firmware e do suporte a um dos formatos de EQ 0x20 ou 0x22, documentados no [protocolo do H3](https://github.com/tsnery/h3-control/blob/main/docs/protocol/qcy-h3-rcsp.md#62-eq).

Use **Game Mode** para ativar ou desativar o modo de baixa latência do fone. O card mostra o estado confirmado pelo QCY H3.

## Desenvolvimento e distribuição

Instale Node.js 22.12+ e Rust estável, além dos [pré-requisitos do Tauri](https://v2.tauri.app/start/prerequisites/). No Windows, a configuração recomendada usa o toolchain MSVC e WebView2. No Linux, instale também BlueZ, `bluetoothctl` e os cabeçalhos de desenvolvimento do D-Bus, como `libdbus-1-dev` no Debian e Ubuntu.

```sh
npm ci
npm run tauri dev
```

`npm run tauri build -- --bundles nsis` cria o instalador Windows. O aplicativo instalado pode ser aberto pelo menu Iniciar procurando por **Open QCY**. No Linux, use `npm run tauri build -- --bundles deb` para gerar o pacote Debian.

Para adicionar um componente à interface, use, por exemplo, `npx shadcn@latest add dialog`.

## Terminal e testes

```sh
cargo run --manifest-path src-tauri/Cargo.toml --no-default-features --bin open-qcy-cli -- status
cargo run --manifest-path src-tauri/Cargo.toml --no-default-features --bin open-qcy-cli -- set adaptavel
cargo test --manifest-path src-tauri/Cargo.toml --no-default-features --locked
npm run build
```

O terminal aceita `--config`, `--ble-address` e `--audio-address` antes de `status` ou `set`.

## Preferências e protocolo

A nova versão lê as preferências da versão Python em `%APPDATA%\qcy-h3\settings.json` no Windows ou `$XDG_CONFIG_HOME/qcy-h3/settings.json` no Linux, com fallback para `~/.config/qcy-h3/settings.json`. A gravação usa substituição atômica. Configurações corrompidas são preservadas.

O controle usa RCSP sobre o serviço GATT `0000a002-0000-1000-8000-00805f9b34fb`, com características de escrita e notificação identificadas por UUID. O protocolo foi identificado no QCY H3 comum com firmware V0.9.1.2 pela observação do app Android oficial e da comunicação com o próprio fone. A confirmação dos modos depende do firmware do aparelho. Ao relatar problemas, informe o sistema, firmware e mensagem de erro, omitindo endereços Bluetooth e capturas brutas.
