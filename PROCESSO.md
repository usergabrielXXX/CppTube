# RustTube — processo e decisões

Data: 2026-12-11

Este documento registra o escopo, as decisões e o plano do RustTube. Ele
substitui o `PROCESSO.md` antigo (cliente completo em C++/Qt), preservado em
[`docs/FULL-CLIENT.md`](docs/FULL-CLIENT.md).

## 1. Objetivo

Um player de YouTube **leve e Linux-first**, com busca, reprodução, fila e
histórico. O foco é consumir poucos recursos: nada de WebEngine, Electron ou
JavaScript do site rodando permanentemente.

## 2. Não objetivos (por agora)

- Clone completo da interface do YouTube.
- Login Google, comentários, curtidas e inscrições via API oficial.
- Suporte a Windows no curto prazo.
- Reprodução dentro da janela do app (embutir libmpv fica para depois).
- Bloqueio de anúncios como recurso de produto (o `yt-dlp` extrai o stream
  direto; isso é consequência, não objetivo).

## 3. Decisões

| Tema | Decisão |
| --- | --- |
| Linguagem | Rust, edição 2021 |
| Interface | GTK4 + libadwaita via Relm4 0.11, Linux-first |
| Licença da UI | GTK4/libadwaita (LGPL) e Relm4 (MIT/Apache) |
| Busca/metadados | `yt-dlp` em processo separado, saída JSON |
| Reprodução | `mpv` em processo separado, **online por streaming** |
| Download | Só por comando explícito, em fase futura; nada é salvo por padrão |
| Controle do player | IPC JSON em socket Unix (`--input-ipc-server`) |
| Vídeo embutido | Adiado; se necessário, libmpv depois |
| Configuração | XDG (`~/.config/rusttube`, `~/.cache/rusttube`) |
| Nomes | Funções, variáveis, tipos e comentários em português |
| Commits | Pequenos, por etapa concluída |
| Segredos | Fora do git; `config.json` ignorado |

## 4. Arquitetura

```
┌────────────────────┐   JSON (busca/metadados)   ┌──────────┐
│ RustTube (Relm4)   │ ─────────────────────────> │  yt-dlp  │
│ UI, fila, config   │                            └──────────┘
│                    │   JSON IPC (socket Unix)   ┌──────────┐
│                    │ <────────────────────────> │   mpv    │──VA-API──> tela
└────────────────────┘                            └──────────┘
```

Fluxo de reprodução:

1. O usuário busca ou cola uma URL.
2. O app chama o `yt-dlp` para obter metadados e resultados.
3. Ao tocar, o app inicia o `mpv` (uma vez) com um socket IPC.
4. O app envia `loadfile <url> append-play` e acompanha o estado pelo socket.
5. O `mpv` resolve a URL com o próprio hook do `yt-dlp` e toca com VA-API.

Por que não extrair a URL direta no app: URLs de stream expiram e exigem
cabeçalhos. Entregar a URL da página ao `mpv` deixa ele cuidar disso.

## 5. Módulos

- `main.rs`: parsing do CLI e despacho de comandos.
- `comando.rs`: execução de processos externos com captura de saída.
- `diagnostico.rs`: versões e verificação do ambiente.
- `erro.rs`: tipo de erro do app, com mensagens em português.
- `formato.rs`: formatação de duração e contagem de visualizações.
- `ytdlp.rs`: busca via `ytsearch`, interpretação do JSON e `VideoResumo`.
- `player.rs`: processo do mpv, socket IPC, controles e estado.
- `interface.rs`: janela Relm4/GTK4, resultados, fila e atalhos (Parte 4).
- `gui/relm4/estilo.css`: tema escuro e layout da interface.
- `gui/relm4/baixar-exemplos.sh`: miniaturas de exemplo para o protótipo.
- `configuracao.rs`: preferências e caminhos XDG (Parte 4/5).

## 6. Fases

1. **Estrutura + documentação + diagnóstico** (concluída).
2. **Busca via yt-dlp** (concluída): `--flat-playlist -J`, parsing dos campos
   usados (id, título, canal, duração, visualizações, miniaturas) e comando
   `rusttube buscar <termo>` com 10 resultados.
3. **Player mpv + IPC** (concluída): inicia o mpv uma vez, carrega a URL,
   pausa, retoma, seek, volume, status (fim/ocioso) e encerramento. O log do
   player fica em `~/.cache/rusttube/mpv.log`.
4. **Interface GTK4/Relm4**: cabeçalho, busca, chips, sidebar, grade de cards
   e barra de player. Assina os eventos do mpv para detectar fim e falhas de
   reprodução em tempo real. O protótipo visual está pronto; faltam busca real,
   miniaturas, clique para tocar e controles na janela.
5. **Biblioteca**: fila, histórico, inscrições por RSS, configuração e cache.
6. **Opcional**: embutir o vídeo com libmpv; legendas; SponsorBlock.

Cada fase termina com build limpo, teste manual e commit.

## 7. Metas e medição

- Medir **PSS** do app, do `mpv` e do `yt-dlp` (transitório), não RSS somado.
- Meta inicial: **app abaixo de 100 MB** e **total abaixo de 300 MB** em 720p.
- Comparar com a linha de base do `browser-c` (~630 MB PSS na home do YouTube).
- Medir CPU em 720p e 1080p com H.264/VA-API.

## 8. Riscos

- **yt-dlp desatualizado** quebra com frequência. O app deve detectar falha e
  orientar a atualização. A versão do apt (2024.04.09) já está velha.
- **Codecs**: a GPU Ivy Bridge acelera só H.264. VP9/AV1 caem em software;
  forçar `avc1` e limitar a 720p é o padrão seguro.
- **Termos de uso**: extração de stream é uso pessoal; não é o caminho oficial.
- **mpv ausente**: o diagnóstico deve avisar; instalar é um pacote.
- **GTK4 + libadwaita** estão instalados (runtime) e os pacotes de
  desenvolvimento são `libgtk-4-dev` e `libadwaita-1-dev`. O Relm4 depende
  dessas bibliotecas do sistema.
- **Windows** exigiria MSYS2/GTK4 ou outra UI; o núcleo (yt-dlp + mpv) é
  portátil, então a troca não exigiria reescrever a lógica.

## 9. Regras do projeto

- Comentários, nomes de funções, variáveis e tipos em português.
- Commits pequenos e descritivos, uma etapa por vez.
- Erros sempre visíveis ao usuário, sem silenciar.
- Nada de segredo no git; `config.json` e afins ficam fora.
- Não introduzir WebEngine/Electron.
- Preferir o mínimo de dependências; justificar cada crate nova.

## 10. Pendências

- Licença do projeto.
- Formato da configuração (TOML?) e local exato dos arquivos.
- Miniaturas: baixar e cachear ou começar sem?
- Inscrições: RSS dos canais (sem login) é suficiente?
- Embutir o vídeo no futuro ou manter janela separada do mpv?
- Atualização automática do yt-dlp ou apenas aviso?
