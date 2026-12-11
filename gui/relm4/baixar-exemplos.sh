#!/bin/sh
# Baixa miniaturas de exemplo para o protótipo visual do Relm4.
# As imagens ficam no cache do usuário e não entram no repositório.
set -eu

destino="${XDG_CACHE_HOME:-$HOME/.cache}/rusttube/exemplos"
mkdir -p "$destino"

baixar() {
    identificador="$1"
    nome="$2"
    curl -L --fail --silent --show-error \
        -o "$destino/$nome" \
        "https://i.ytimg.com/vi/$identificador/maxresdefault.jpg"
    printf '%s\n' "$destino/$nome"
}

baixar FGFlLPv_9ls fiuk.jpg
baixar TR_UpNvqrds direita.jpg
baixar jb9BtLjdOEs microsoft.jpg
baixar pwJ-IVJMWws jn.jpg
baixar 92d4OEVFVLc sbt.jpg
baixar 9a1u-MvqngE metropoles.jpg
