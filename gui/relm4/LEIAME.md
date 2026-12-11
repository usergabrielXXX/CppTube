# Interface Relm4/GTK4

Interface do RustTube com **Relm4 0.11 + GTK4 + libadwaita**, inspirada no
layout desktop do YouTube. Esta é a stack definitiva do projeto desde
2026-12-11; o Slint foi removido.

## Como executar

```sh
# uma vez: baixa as miniaturas de exemplo para o cache
./gui/relm4/baixar-exemplos.sh

cargo run -- interface
```

Sem as miniaturas, os cards mostram um fundo escuro com o nome RustTube. As
imagens ficam em `~/.cache/rusttube/exemplos/` e **não são versionadas**.

A janela abre sem decoração em 1280x660. Para fechar, use `Esc` ou clique no
avatar e escolha **Sair**.

## O que já está pronto

- Cabeçalho com menu, marca, busca, atalho de teclado, microfone, “Criar”,
  notificações e avatar.
- Barra lateral compacta com Início, Shorts, Inscrições e Você.
- Faixa de chips horizontal.
- Grade de cards 3x2 com miniatura, duração, avatar do canal, título em duas
  linhas, canal verificado e metadados.
- Tema escuro forçado via `adw::StyleManager`.
- `Esc` fecha a janela; o avatar abre um menu com **Sair**.

## O que ainda é visual

- Os seis vídeos são dados fixos em `src/interface.rs`.
- A busca apenas imprime o termo no terminal.
- Clicar no card ou nos chips ainda não navega nem toca nada.
- A próxima etapa é ligar `ytdlp::buscar`, carregar miniaturas reais e os
  controles do `mpv`.

## Consumo

Medição do build release em repouso: **PSS ~96 MB**, RSS ~147 MB, **0% de
CPU**. O binário tem ~891 KB; GTK4 e libadwaita vêm do sistema.
