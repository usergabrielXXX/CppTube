# Progresso do RustTube

> Diário de bordo para retomada por qualquer agente. Toda atualização deve
> trazer **data, hora e fuso**. Antes de encerrar uma sessão, atualize este
> arquivo e faça commit.
>
> **Última atualização:** 2026-12-11 01:39 -04
> **Branch:** `main`
> **Remoto:** `git@github.com:usergabrielXXX/RustTube.git`
> **Último commit antes da Parte 3:** `aa2d152`

## Estado em uma olhada

- **Produto:** player de YouTube leve, Linux-first, em Rust + GTK3.
- **Reprodução:** `mpv` em processo separado, por **streaming** (não baixa por
  padrão). Download só por comando explícito, em fase futura.
- **Busca/metadados:** `yt-dlp` em processo separado, saída JSON.
- **Parte 1 concluída:** renomeação, documentação, esqueleto Rust e diagnóstico.
- **Parte 2 concluída:** `rusttube buscar <termo>` com 10 resultados, tipos em
  português e testes unitários do JSON.
- **Parte 3 concluída:** mpv iniciado uma vez, socket IPC e comandos
  `tocar`, `pausar`, `continuar`, `alternar-pausa`, `avancar`, `voltar`,
  `volume`, `status`, `parar` e `sair`.
- **Ambiente:** mpv 0.37.0; yt-dlp 2026.12.06 (binário oficial em
  `~/.local/bin`, com prioridade no PATH).
- **Streaming validado:** mpv tocou YouTube via IPC, h264 720p, `hwdec=vaapi`,
  PSS ~109 MB e ~17% de CPU em uma janela de 960x540.
- **Próximo:** Parte 4 — interface GTK3 e assinatura de eventos do mpv.

## Linha do tempo

### 2026-12-09 04:17 -04 — CppTube

- Repositório inicializado com o plano antigo (C++/Qt, cliente completo).
- 04:36: `PROCESSO.md` com escopo, decisões e limites da API do YouTube.

### 2026-12-11 01:07 -04 — renomeação para RustTube

- Diretório `CppTube` renomeado para `RustTube`.
- Remoto trocado para `git@github.com:usergabrielXXX/RustTube.git`.
- Plano antigo preservado em `docs/FULL-CLIENT.md`.

### 2026-12-11 01:08 -04 — novo escopo

- `README.md` e `PROCESSO.md` reescritos para o player leve:
  Rust + GTK3 + yt-dlp + mpv, sem WebEngine e sem API oficial no MVP.

### 2026-12-11 01:09 -04 — esqueleto do projeto

- Criados `Cargo.toml` e os módulos `main`, `comando`, `diagnostico`, `erro`,
  `player` e `ytdlp`.
- Comandos: `ajuda`, `versao`, `diagnostico`.
- Validação: `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`
  e build release, todos limpos.
- Diagnóstico na época: yt-dlp 2024.04.09; mpv ainda ausente.
- Push para `origin/main` no commit `7b1f131`.

### 2026-12-11 01:16 -04 — diário de bordo

- Criado este `PROGRESSO.md`.
- Usuário instalou `mpv 0.37.0`.
- Decisão: reprodução **online por streaming**; download apenas por comando
  explícito. O `mpv` usará buffer em RAM e `--cache-on-disk=no`.

### 2026-12-11 01:18 -04 — yt-dlp atualizado e streaming validado

- `yt-dlp` atualizado de 2024.04.09 para **2026.12.06** em `~/.local/bin`
  (sem sudo; essa pasta vem antes de `/usr/bin` no PATH). O binário do apt
  continua intacto em `/usr/bin/yt-dlp`.
- Teste real de `mpv` + IPC em `https://www.youtube.com/watch?v=aqz-KE-bpKQ`:
  - `loadfile` aceito e reprodução iniciada em **0,6 s**.
  - Título e duração (634,6 s) lidos pelo socket.
  - Vídeo **1280x720**, `video-format: h264`, `hwdec-current: vaapi`.
  - PSS do mpv: **~118 MB**; CPU: **~26%**; nenhum arquivo baixado.
  - Log confirma `Using hardware decoding (vaapi)` e `VO: [gpu] 1280x720
    vaapi[nv12]`. Há um aviso de `libva: .../iHD_drv_video.so init failed`,
    mas a aceleração entra pelo driver `i965`.
- O script de teste ficou fora do repositório, em `/tmp/opencode/teste_mpv.py`.

### 2026-12-11 01:22 -04 — Parte 2: busca via yt-dlp

- Adicionada a dependência `serde_json` (leitura tolerante do JSON do yt-dlp).
- `ytdlp.rs`: `VideoResumo` (id, título, canal, duração, visualizações, URL e
  miniatura), `buscar(termo, limite)` com `ytsearchN:` + `--flat-playlist -J`
  e `interpretar_busca` tolerante a entradas incompletas.
- `formato.rs`: duração (`m:ss` / `h:mm:ss`) e visualizações com milhares.
- `erro.rs`: variantes `ArgumentoAusente` e `RespostaInvalida`.
- CLI: `rusttube buscar <termo>`, juntando palavras e exibindo 10 resultados.
- Validação: `cargo test` (9 testes), `cargo clippy -- -D warnings`,
  `cargo fmt --check` e `cargo build --release`, todos limpos.
- Teste real: `cargo run -- buscar "big buck bunny"` devolveu 10 vídeos com
  canal, duração, visualizações e URL.

### 2026-12-11 01:39 -04 — Parte 3: player mpv com IPC

- `player.rs` reescrito para controlar o mpv por socket Unix:
  - inicia o mpv em segundo plano (`--idle=yes`, `--force-window=yes`,
    `--hwdec=vaapi`, 720p H.264, `--cache-on-disk=no`) e espera o socket;
  - reutiliza a instância já em execução;
  - protocolo JSON com `request_id`, ignorando eventos e respostas alheias;
  - socket em `$XDG_RUNTIME_DIR/rusttube-mpv.sock`;
  - log em `~/.cache/rusttube/mpv.log`, truncado ao passar de 1 MB.
- Comandos novos: `tocar`, `pausar`, `continuar`, `alternar-pausa`, `avancar`,
  `voltar`, `volume`, `status`, `parar` e `sair` (este último limpa o socket).
- `status` mostra título, posição/duração, estado e volume; quando o mpv está
  ocioso, informa se chegou ao fim do vídeo.
- Validação: 13 testes, `cargo clippy -- -D warnings`, `cargo fmt --check` e
  build release, todos limpos.
- Teste real completo (Big Buck Bunny):
  - primeira imagem em ~7 s (tempo do yt-dlp resolver o stream);
  - título, duração (10:34), pausa, retomada, avanço/retrocesso e volume OK;
  - `hwdec-current: vaapi`, `video-format: h264`, 1280x720;
  - PSS do mpv **~109 MB** e CPU **~17%** com a janela em 960x540;
  - `parar` deixa o player ocioso; `sair` encerra o mpv e remove o socket.
- Observação: um dos primeiros testes recebeu **HTTP 403** transitório do
  googlevideo e ficou no log; a mesma URL tocou normalmente nas tentativas
  seguintes. Por enquanto, falhas são diagnosticadas por `status` (ocioso/fim)
  e pelo log; a UI da Parte 4 vai assinar os eventos do mpv.

## Próximos passos

1. Parte 4: interface GTK3 com campo de busca, lista, miniaturas, controles e
   assinatura de eventos do mpv (fim e falhas em tempo real).
2. Parte 5: biblioteca (fila, histórico, inscrições por RSS, configuração).

## Como retomar

```sh
cd /home/gabriel/RustTube
cargo test
cargo run -- diagnostico
cargo run -- tocar "https://www.youtube.com/watch?v=aqz-KE-bpKQ"
cargo run -- status
git log --oneline -5
```

Leia também `README.md` e `PROCESSO.md`. O escopo é **leve**: não introduzir
WebEngine/Electron. Atualize este arquivo com data/hora antes de terminar.

## Comandos úteis

```sh
# busca no próprio RustTube (10 resultados)
cargo run -- buscar "termo"

# player controlado por IPC
cargo run -- tocar URL
cargo run -- status
cargo run -- pausar
cargo run -- avancar 15
cargo run -- volume 40
cargo run -- parar
cargo run -- sair

# busca rápida no yt-dlp (sem baixar)
yt-dlp "ytsearch5:termo" --flat-playlist -J

# reprodução direta no mpv (streaming)
mpv --hwdec=vaapi --ytdl-format="bv*[height<=720][vcodec^=avc1]+ba/b[height<=720]" URL

# diagnóstico do projeto
cargo run -- diagnostico
```

## Pendências e riscos

- Licença do projeto ainda não definida.
- `yt-dlp` precisa ser atualizado e mantido; quebra quando o YouTube muda.
- O YouTube pode devolver **403 transitório** em URLs do googlevideo; tentar
  de novo costuma resolver. O log do mpv registra o caso.
- Eventos de fim/falha do mpv ainda não são assinados; `status` e o log cobrem
  o básico até a interface GTK3.
- GPU Ivy Bridge acelera só H.264; VP9/AV1 caem em software.
- Embutir o vídeo com libmpv é opcional e fica para depois.
- Inscrições por RSS e download explícito ainda não foram decididos em detalhe.
