# Progresso do RustTube

> Diário de bordo para retomada por qualquer agente. Toda atualização deve
> trazer **data, hora e fuso**. Antes de encerrar uma sessão, atualize este
> arquivo e faça commit.
>
> **Última atualização:** 2026-12-11 01:16 -04
> **Branch:** `main`
> **Remoto:** `git@github.com:usergabrielXXX/RustTube.git`
> **Último commit:** `7b1f131`

## Estado em uma olhada

- **Produto:** player de YouTube leve, Linux-first, em Rust + GTK3.
- **Reprodução:** `mpv` em processo separado, por **streaming** (não baixa por
  padrão). Download só por comando explícito, em fase futura.
- **Busca/metadados:** `yt-dlp` em processo separado, saída JSON.
- **Parte 1 concluída:** renomeação, documentação, esqueleto Rust e diagnóstico.
- **Ambiente:** mpv 0.37.0 instalado; yt-dlp 2024.04.09 (desatualizado).
- **Próximo:** atualizar o yt-dlp, testar streaming + IPC e implementar
  `rusttube buscar`.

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

## Próximos passos

1. Atualizar o `yt-dlp` em `~/.local/bin` (o do apt está velho).
2. Testar streaming real com `mpv` + IPC, medindo PSS e CPU.
3. Parte 2: implementar `rusttube buscar <termo>` com JSON do yt-dlp.
4. Parte 3: `rusttube tocar <url>` iniciando o mpv e controlando por IPC.
5. Parte 4: interface GTK3.

## Como retomar

```sh
cd /home/gabriel/RustTube
cargo test
cargo run -- diagnostico
git log --oneline -5
```

Leia também `README.md` e `PROCESSO.md`. O escopo é **leve**: não introduzir
WebEngine/Electron. Atualize este arquivo com data/hora antes de terminar.

## Comandos úteis

```sh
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
- GPU Ivy Bridge acelera só H.264; VP9/AV1 caem em software.
- Embutir o vídeo com libmpv é opcional e fica para depois.
- Inscrições por RSS e download explícito ainda não foram decididos em detalhe.
