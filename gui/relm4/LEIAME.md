# Interface Relm4/GTK4

Interface do RustTube com **Relm4 0.11 + GTK4 + libadwaita**, inspirada no
layout desktop do YouTube. Esta é a stack definitiva do projeto desde
2026-12-11; o Slint foi removido.

## Como executar

Configure a chave da YouTube Data API v3 conforme o `README.md` — o arquivo
fica em `~/.config/rusttube/config.json`, com permissão `600`, fora do
repositório. Depois:

```sh
cargo run -- interface
```

Se a chave não estiver configurada, a tela inicial não carrega tendências, mas
a busca continua funcionando pelo `yt-dlp`. As miniaturas ficam em
`~/.cache/rusttube/miniaturas/` e **não são versionadas**.

A janela abre sem decoração em 1280x660. Para fechar, use `Esc` ou clique no
avatar e escolha **Sair**.

## O que já está pronto

- Cabeçalho com menu, marca, busca, atalho de teclado, microfone, “Criar”,
  notificações e avatar.
- Barra lateral compacta com Início, Shorts, Inscrições e Você.
- Faixa de chips horizontal: **Tudo** volta às tendências; **Notícias**,
  **Jogos** e **Música** usam categorias oficiais; os demais chips disparam
  buscas por termo.
- Tela inicial com até 12 vídeos em alta no Brasil, vindos da API oficial.
- Busca real com resposta mais recente vencendo (contador de geração evita que
  uma resposta antiga sobrescreva a nova).
- Miniaturas baixadas em segundo plano, em grupos de quatro, e cacheadas em
  `~/.cache/rusttube/miniaturas/`.
- Cards com duração, selo **AO VIVO**, avatar do canal, título em duas linhas,
  visualizações compactas e data relativa.
- Clique em qualquer card abre o vídeo no `mpv`; a linha de estado mostra o
  andamento e os erros.
- Avatar → **Atualizar tendências** recarrega a tela inicial.
- Tema escuro forçado via `adw::StyleManager`.

## Fonte dos dados

`src/fonte.rs` usa a API oficial quando há chave. Em qualquer falha da API
(cota, rede ou chave inválida), a busca avisa no terminal e cai para o
`yt-dlp`. Tendências e chips de categoria dependem da API. O `mpv` continua
resolvendo o stream pelo próprio hook do `yt-dlp`.

## Consumo

Medição do build release, com 12 miniaturas reais carregadas:

- App: **PSS ~95 MB**, RSS ~144 MB, **0% de CPU** em repouso depois da carga.
- `mpv` tocando 720p H.264 por VA-API: PSS ~149 MB.
- Binário: **~988 KB**; GTK4 e libadwaita vêm do sistema.

A versão anterior, com seis miniaturas fixas, media PSS ~96 MB. As imagens
`standard` (640x480) substituíram as `maxres` (1280x720) para manter o consumo
baixo sem perder nitidez nos cards.
