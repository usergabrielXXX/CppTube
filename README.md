# RustTube

Player de YouTube leve para **Linux**, escrito em **Rust** com **GTK4 +
libadwaita via Relm4**. Tendências, busca e metadados vêm da **YouTube Data API
v3**; quando a API falha ou a cota acaba, a busca cai automaticamente para o
**yt-dlp**. A reprodução fica com o **mpv**, por streaming e com VA-API. Sem
WebEngine, sem Electron e sem login Google no MVP.

> **Status:** Parte 4 concluída — a interface mostra tendências reais, busca,
> filtros por categoria, miniaturas em cache e abre o vídeo no `mpv` com um
> clique. Os controles do player continuam disponíveis pela CLI.

## Por que esta stack

- O motor de vídeo é o `mpv`, que já usa aceleração por hardware (VA-API).
- A API oficial entrega tendências, busca e metadados confiáveis sem raspar o
  site; o `yt-dlp` cobre a busca quando a API não está disponível.
- O `yt-dlp` também resolve a URL de stream, tarefa que a API não faz.
- O Rust cuida da UI, do JSON e do IPC com o `mpv`.
- O consumo fica bem abaixo de um navegador completo, porque não há WebKit nem
  JavaScript do site rodando o tempo todo.
- **Relm4/GTK4** dá uma interface nativa, com licença livre (Relm4 MIT/Apache,
  GTK/libadwaita LGPL) e integração direta com o desktop.

## Dependências

- Rust recente (testado com 1.100).
- GTK4 e libadwaita de desenvolvimento.
- `yt-dlp` atualizado.
- `mpv`.
- `curl`.
- Uma chave da **YouTube Data API v3**.

No Debian/Ubuntu/Linux Mint:

```sh
sudo apt install libgtk-4-dev libadwaita-1-dev mpv curl
```

O projeto usa as features `libadwaita` e `gnome_46` do Relm4, que casam com
GTK 4.14 e libadwaita 1.5. O `yt-dlp` do apt costuma ficar desatualizado:
prefira o binário oficial ou `pipx`, e atualize quando o YouTube mudar algo.

## Configurar a chave da API

Crie a chave no Google Cloud, ative a **YouTube Data API v3** e restrinja a
chave a essa API. Guarde-a **fora do repositório**, em um arquivo legível só
pelo dono:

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

Também é possível usar a variável `RUSTTUBE_YOUTUBE_API_KEY`; ela tem
prioridade sobre o arquivo. O RustTube nunca coloca a chave na URL, na linha de
comando ou nos logs: as chamadas usam `curl` com o cabeçalho `X-Goog-Api-Key`
enviado pela entrada padrão.

**Nunca faça commit da chave.** O `config.json` é ignorado pelo git, mas a
proteção principal é mantê-lo em `~/.config`, fora da árvore do projeto. O
comando `diagnostico` mostra apenas se a chave existe, nunca o valor.

### Cota

A cota padrão é de **10.000 unidades por dia**:

| Chamada | Uso no RustTube | Custo |
| --- | --- | --- |
| `videos.list` com `chart=mostPopular` | tendências | 1 |
| `videos.list` por IDs | detalhes (duração, views, ao vivo) | 1 |
| `videoCategories.list` | categorias dos chips | 1 |
| `channels.list` | dados de canal | 1 |
| `search.list` | busca por termo | 100 |

Uma busca pela interface custa até **101 unidades** (busca + detalhes). Quando
a API recusa a requisição, seja por cota, rede ou chave inválida, a busca
imprime um aviso e continua pelo `yt-dlp`. As tendências e os chips de
categoria dependem da API.

## Compilar e executar

```sh
cargo build --release

# interface gráfica (Relm4/GTK4)
cargo run -- interface

# diagnóstico do ambiente (yt-dlp, mpv, curl, API e caminhos)
cargo run -- diagnostico

# tendências reais do Brasil (1 a 50, padrão 12)
cargo run -- tendencias 12

# busca (API oficial; fallback automático para yt-dlp)
cargo run -- buscar "jornal nacional"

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

A janela abre sem decoração em 1280x660, com tema escuro. Ao iniciar, carrega
as tendências do Brasil; a busca fica no topo e os chips filtram categorias ou
disparam termos. Clicar em um cartão abre o vídeo no `mpv`. Para fechar, use
`Esc` ou clique no avatar e escolha **Sair**.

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
└────────────────────┘                       │   mpv    │──VA-API──> tela
                                             └──────────┘
```

O `mpv` roda em processo separado no MVP. Isso mantém o app simples e permite
medir o consumo real antes de cogitar embutir o vídeo com libmpv.

O controle usa o socket IPC em `$XDG_RUNTIME_DIR/rusttube-mpv.sock` e a saída
do player fica em `~/.cache/rusttube/mpv.log`, útil quando o YouTube muda algo
e o `yt-dlp` falha. As miniaturas ficam em `~/.cache/rusttube/miniaturas/`.

## Estrutura

```
src/
  main.rs          ponto de entrada e comandos do CLI
  comando.rs       execução de programas externos (com entrada padrão)
  configuracao.rs  chave da API fora do repositório e caminhos XDG
  diagnostico.rs   verificação de yt-dlp, mpv, curl, API e ambiente
  erro.rs          erros do aplicativo
  fonte.rs         escolha entre API e yt-dlp, tendências e miniaturas
  formato.rs       duração, visualizações compactas e tempo relativo
  interface.rs     janela Relm4/GTK4, busca, chips, cards e clique para tocar
  player.rs        mpv em processo separado, socket IPC e controles
  video.rs         tipo comum `VideoResumo`
  youtube.rs       cliente da YouTube Data API v3 e cache de miniaturas
  ytdlp.rs         busca via yt-dlp e interpretação do JSON
gui/relm4/
  estilo.css       tema escuro e layout
  LEIAME.md        notas da interface
```

## Documentos

- [`PROCESSO.md`](PROCESSO.md): escopo, decisões, fases, riscos e regras.
- [`PROGRESSO.md`](PROGRESSO.md): diário de bordo com data, hora e fuso.
- [`gui/relm4/LEIAME.md`](gui/relm4/LEIAME.md): detalhes da interface.
- [`docs/FULL-CLIENT.md`](docs/FULL-CLIENT.md): plano antigo de um cliente
  completo em C++/Qt, arquivado como referência.

## Licença

[MIT](LICENSE) — livre para usar, modificar e distribuir.
