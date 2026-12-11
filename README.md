# RustTube

Player de YouTube leve para **Linux**, escrito em **Rust** com **GTK4 +
libadwaita via Relm4**. A busca e os metadados vêm do **yt-dlp**; a reprodução
fica com o **mpv**. Sem WebEngine, sem Electron e sem a API oficial do YouTube
no MVP.

> **Status:** Parte 3 concluída — estrutura, diagnóstico, busca e reprodução
> com `mpv` controlado por IPC (pausa, seek, volume, status e encerramento).
> A interface definitiva é **Relm4/GTK4**: o protótipo visual já está pronto;
> faltam busca real, miniaturas, clique para tocar e controles na janela.

## Por que esta stack

- O motor de vídeo é o `mpv`, que já usa aceleração por hardware (VA-API).
- O `yt-dlp` resolve busca, metadados e URLs de stream, sem chave de API.
- O Rust cuida da UI, do JSON e do IPC com o `mpv`.
- O consumo deve ficar bem abaixo de um navegador completo, porque não há
  WebKit nem JavaScript do site rodando o tempo todo.
- **Relm4/GTK4** dá uma interface nativa, com licença livre (Relm4 MIT/Apache,
  GTK/libadwaita LGPL) e integração direta com o desktop.

## Dependências

- Rust recente (testado com 1.100).
- GTK4 e libadwaita de desenvolvimento.
- `yt-dlp` atualizado.
- `mpv`.

No Debian/Ubuntu/Linux Mint:

```sh
sudo apt install libgtk-4-dev libadwaita-1-dev mpv
```

O projeto usa as features `libadwaita` e `gnome_46` do Relm4, que casam com
GTK 4.14 e libadwaita 1.5. O `yt-dlp` do apt costuma ficar desatualizado:
prefira o binário oficial ou `pipx`, e atualize quando o YouTube mudar algo.

## Compilar e executar

```sh
cargo build --release

# interface gráfica (Relm4/GTK4)
cargo run -- interface

# miniaturas de exemplo do protótipo (opcional, ficam no cache)
./gui/relm4/baixar-exemplos.sh

# diagnóstico do ambiente (yt-dlp, mpv e caminho do socket)
cargo run -- diagnostico

# busca de vídeos no YouTube (10 resultados, sem baixar mídia)
cargo run -- buscar "big buck bunny"

# tocar online (inicia o mpv e carrega a URL)
cargo run -- tocar "https://www.youtube.com/watch?v=aqz-KE-bpKQ"

# controles do player em execução
cargo run -- status
cargo run -- pausar
cargo run -- continuar
cargo run -- avancar 15
cargo run -- voltar 5
cargo run -- volume 40
cargo run -- parar
cargo run -- sair

# ajuda
cargo run -- --ajuda
```

A janela abre sem decoração em 1280x660, com tema escuro. Para fechar, use
`Esc` ou clique no avatar e escolha **Sair**. Sem as miniaturas de exemplo, os
cards mostram um fundo neutro com o nome RustTube.

## Arquitetura

```
┌────────────────────┐   JSON (busca/metadados)   ┌──────────┐
│ RustTube (Relm4)   │ ─────────────────────────> │  yt-dlp  │
│ UI, fila, config   │                            └──────────┘
│                    │   JSON IPC (socket Unix)   ┌──────────┐
│                    │ <────────────────────────> │   mpv    │──VA-API──> tela
└────────────────────┘                            └──────────┘
```

O `mpv` roda em processo separado no MVP. Isso mantém o app simples e permite
medir o consumo real antes de cogitar embutir o vídeo com libmpv.

O controle usa o socket IPC em `$XDG_RUNTIME_DIR/rusttube-mpv.sock` e a saída
do player fica em `~/.cache/rusttube/mpv.log`, útil quando o YouTube muda algo
e o `yt-dlp` falha.

## Estrutura

```
src/
  main.rs          ponto de entrada e comandos do CLI
  comando.rs       execução de programas externos
  diagnostico.rs   verificação de yt-dlp, mpv e ambiente
  erro.rs          erros do aplicativo
  formato.rs       formatação de duração e visualizações
  interface.rs     janela Relm4/GTK4 (cabeçalho, sidebar, chips e cards)
  player.rs        mpv em processo separado, socket IPC e controles
  ytdlp.rs         busca via yt-dlp e interpretação do JSON
gui/relm4/
  estilo.css       tema escuro e layout
  baixar-exemplos.sh  miniaturas de exemplo para o cache
  LEIAME.md        notas do protótipo visual
```

## Documentos

- [`PROCESSO.md`](PROCESSO.md): escopo, decisões, fases, riscos e regras.
- [`PROGRESSO.md`](PROGRESSO.md): diário de bordo com data, hora e fuso.
- [`gui/relm4/LEIAME.md`](gui/relm4/LEIAME.md): detalhes do protótipo visual.
- [`docs/FULL-CLIENT.md`](docs/FULL-CLIENT.md): plano antigo de um cliente
  completo em C++/Qt, arquivado como referência.

## Licença

A definir.
