# RustTube

Player de YouTube leve para **Linux**, escrito em **Rust** com **GTK4 +
libadwaita via Relm4**. Tendências, busca e metadados vêm da **YouTube Data API
v3**; quando a API falha ou a cota acaba, a busca cai automaticamente para o
**yt-dlp**. A reprodução usa o **mpv** por streaming (VA-API), embutido na
janela em X11. Sem WebEngine, sem Electron e sem login Google.

> **Status:** aplicativo funcional — interface gráfica com tendências, busca,
> modo “assistindo” (vídeo + coluna lateral), tela cheia, histórico,
> inscrições por RSS, SponsorBlock, download sob demanda e atualização pelo
> GitHub.

## Destaques

- **Leve:** sem navegador embutido; o app controla o `mpv` por IPC.
- **Player embutido:** vídeo dentro da janela (X11 `--wid`), com fallback para
  janela externa quando o embed não está disponível.
- **API oficial + fallback:** YouTube Data API v3 para tendências/busca;
  fallback automático para `yt-dlp` na busca.
- **Modo assistindo:** vídeo à esquerda e recomendações/resultados à direita;
  pesquisar durante a reprodução mantém o vídeo tocando.
- **Tela cheia:** F11 ou botão da barra; `Esc` sai da tela cheia.
- **Controles próprios:** barra com pausa, seek, volume, autoplay, SponsorBlock
  e tela cheia (sem OSC do mpv).
- **SponsorBlock:** pula trechos de patrocinador/autopromoção/interação via API
  do SponsorBlock (pode ser desligado).
- **Biblioteca local:** histórico e inscrições por RSS (sem login), salvos em
  `~/.config/rusttube/`.
- **Download opcional:** só por comando explícito, em `~/Vídeos/RustTube/`.

## Download

Baixe o pacote `.deb` (amd64) na página de releases:

- https://github.com/usergabrielXXX/RustTube/releases/latest

Instalação:

```sh
sudo dpkg -i rusttube_0.1.0_amd64.deb
sudo apt-get -f install
```

O pacote instala o binário, o atalho e os ícones. Dependências principais:
`libgtk-4-1`, `libadwaita-1-0`, `mpv`, `curl` (recomendado: `yt-dlp`).

## Dependências para compilar

- Rust recente (edition 2021).
- GTK4 e libadwaita de desenvolvimento.
- `mpv`, `curl` e `yt-dlp` atualizado.
- Uma chave da **YouTube Data API v3**.

No Debian/Ubuntu/Linux Mint:

```sh
sudo apt install libgtk-4-dev libadwaita-1-dev mpv curl yt-dlp
```

O projeto usa as features `libadwaita` e `gnome_46` do Relm4 (GTK 4.14 /
libadwaita 1.5). Prefira um `yt-dlp` recente (binário oficial ou `pipx`), pois
o do apt costuma ficar desatualizado.

## Configurar a chave da API

Crie a chave no Google Cloud, ative a **YouTube Data API v3** e restrinja a
chave a essa API. Guarde-a **fora do repositório**:

```sh
mkdir -p ~/.config/rusttube
umask 077
cat > ~/.config/rusttube/config.json <<'JSON'
{
  "youtube_api_key": "SUA_CHAVE_AQUI"
}
JSON
chmod 600 ~/.config/rusttube/config.json
```

Também é possível usar a variável `RUSTTUBE_YOUTUBE_API_KEY` (prioridade sobre
o arquivo). O RustTube nunca coloca a chave na URL, na linha de comando ou nos
logs: as chamadas usam `curl` com o cabeçalho `X-Goog-Api-Key` enviado pela
entrada padrão.

**Nunca faça commit da chave.** O `config.json` fica fora da árvore do projeto.
O diagnóstico mostra apenas se a chave existe, nunca o valor.

### Cota da API

A cota padrão é de **10.000 unidades por dia**:

| Chamada | Uso no RustTube | Custo |
| --- | --- | --- |
| `videos.list` (`chart=mostPopular`) | tendências | 1 |
| `videos.list` (por IDs) | detalhes (duração, views, ao vivo) | 1 |
| `videoCategories.list` | categorias | 1 |
| `channels.list` / `playlists.list` / `playlistItems.list` | canais/playlists | 1 |
| `search.list` | busca por termo | 100 |

Uma busca custa até **101 unidades** (busca + detalhes). Quando a API falha
(cota, rede ou chave), a busca imprime um aviso e cai para o `yt-dlp`.
Tendências/categorias dependem da API.

## Compilar e executar

Para desenvolvimento, use `cargo run` (não é necessário instalar o `.deb`):

```sh
# interface gráfica
cargo run -- interface

# diagnóstico do ambiente
cargo run -- diagnostico

# tendências (1 a 50)
cargo run -- tendencias 12

# busca (API; fallback para yt-dlp)
cargo run -- buscar "linux"

# tocar uma URL (mpv)
cargo run -- tocar "https://www.youtube.com/watch?v=VIDEO_ID"

# controles do player em execução
cargo run -- status
cargo run -- pausar
cargo run -- continuar
cargo run -- alternar-pausa
cargo run -- avancar 10
cargo run -- voltar 10
cargo run -- volume 80
cargo run -- parar
cargo run -- sair

# download sob demanda (~/Vídeos/RustTube)
cargo run -- baixar "https://www.youtube.com/watch?v=VIDEO_ID"

# verificar atualização
cargo run -- atualizar
```

Build release:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## Como usar a interface

- A janela abre maximizada, com tema escuro.
- A tela inicial mostra as **tendências do Brasil**.
- A busca no topo aceita termos; filtros de busca ficam logo abaixo.
- Clicar em um cartão abre o vídeo no modo **assistindo**: player à esquerda,
  lista “A seguir”/resultados à direita.
- Pesquisar enquanto assiste atualiza a coluna lateral sem parar o vídeo.
- **F11** (ou botão na barra) alterna tela cheia; **Esc** sai da tela cheia.
- O menu (avatar) dá acesso a histórico, inscrições RSS, atualização, download
  do vídeo atual e sair.

## Arquitetura

```
                        YouTube Data API v3
                     (tendências, busca, metadados)
                              ▲
                              │ HTTPS + X-Goog-Api-Key
┌────────────────────┐        │
│ RustTube (Relm4)   │────────┘
│ UI, fila, config   │
│                    │   fallback de busca   ┌──────────┐
│                    │──────────────────────>│  yt-dlp  │
│                    │   JSON IPC (socket)   └──────────┘
│                    │<────────────────────> ┌──────────┐
└────────────────────┘  X11 --wid (embed)     │   mpv    │──VA-API──> tela
                                             └──────────┘
```

O `mpv` roda em processo separado e é controlado por IPC JSON
(`$XDG_RUNTIME_DIR/rusttube-mpv.sock`). Na interface, o vídeo é embutido por uma
janela filha X11 (`--wid`); se o embed não for possível, o RustTube cai para a
janela externa do mpv.

Notas de desempenho:
- Tendências/busca pela API costumam responder rápido; miniaturas carregam em
  segundo plano.
- O atraso até o primeiro quadro costuma vir da extração do `yt-dlp` pelo mpv
  (alguns segundos por vídeo).

## Estrutura

```
src/
  main.rs          ponto de entrada e comandos do CLI
  atualizacao.rs   verificação/instalação de atualização via GitHub
  biblioteca.rs    histórico, inscrições RSS e preferências
  comando.rs       execução de programas externos
  configuracao.rs  chave da API e caminhos XDG
  diagnostico.rs   verificação do ambiente
  embutido.rs      janela filha X11 para embed do mpv
  erro.rs          erros do aplicativo
  fonte.rs         escolha entre API e yt-dlp, miniaturas
  formato.rs       duração, visualizações e tempo relativo
  interface.rs     janela Relm4/GTK4, player e interações
  player.rs        mpv, socket IPC, controles e observador
  sponsorblock.rs  consulta de segmentos SponsorBlock
  video.rs         tipo comum `VideoResumo`
  youtube.rs       cliente da YouTube Data API v3
  ytdlp.rs         busca/download via yt-dlp
gui/relm4/
  estilo.css       tema escuro e layout
assets/            ícones/arte do app
scripts/           empacotamento .deb
```

## Documentos

- [`PROCESSO.md`](PROCESSO.md): escopo, decisões, fases e riscos.
- [`PROGRESSO.md`](PROGRESSO.md): diário de bordo com data, hora e fuso.
- [`docs/FULL-CLIENT.md`](docs/FULL-CLIENT.md): plano antigo (C++/Qt), arquivado.

## Licença

[MIT](LICENSE)
