# RustTube

Player de YouTube leve para **Linux**, escrito em **Rust** com **GTK3**.
A busca e os metadados vêm do **yt-dlp**; a reprodução fica com o **mpv**.
Sem WebEngine, sem Electron e sem a API oficial do YouTube no MVP.

> **Status:** Parte 3 concluída — estrutura, diagnóstico, busca e reprodução
> com `mpv` controlado por IPC (pausa, seek, volume, status e encerramento).
> A interface GTK3 entra na próxima parte.

## Por que esta stack

- O motor de vídeo é o `mpv`, que já usa aceleração por hardware (VA-API).
- O `yt-dlp` resolve busca, metadados e URLs de stream, sem chave de API.
- O Rust cuida da UI, do JSON e do IPC com o `mpv`.
- O consumo deve ficar bem abaixo de um navegador completo, porque não há
  WebKit nem JavaScript do site rodando o tempo todo.

## Dependências

- Rust recente (testado com 1.100).
- GTK3 de desenvolvimento.
- `yt-dlp` atualizado.
- `mpv`.

No Debian/Ubuntu/Linux Mint:

```sh
sudo apt install libgtk-3-dev mpv
```

O `yt-dlp` do apt costuma ficar desatualizado. Prefira o binário oficial ou
`pipx`, e atualize quando o YouTube mudar algo.

## Compilar e executar

```sh
cargo build --release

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

## Arquitetura

```
┌────────────────────┐   JSON (busca/metadados)   ┌──────────┐
│  RustTube (GTK3)   │ ─────────────────────────> │  yt-dlp  │
│  UI, fila, config  │                            └──────────┘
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
  player.rs        mpv em processo separado, socket IPC e controles
  ytdlp.rs         busca via yt-dlp e interpretação do JSON
```

## Documentos

- [`PROCESSO.md`](PROCESSO.md): escopo, decisões, fases, riscos e regras.
- [`docs/FULL-CLIENT.md`](docs/FULL-CLIENT.md): plano antigo de um cliente
  completo em C++/Qt, arquivado como referência.

## Licença

A definir.
