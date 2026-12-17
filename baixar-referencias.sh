#!/usr/bin/env bash
# Baixa as referências técnicas e os testes do emulador.
# Windows: abra o Git Bash na raiz do projeto e rode:  bash baixar-referencias.sh
# Só os testes (usado na integração contínua):  bash baixar-referencias.sh testes
# Pode rodar de novo: o que já foi baixado é pulado. Para atualizar um item, apague a pasta dele.
set -u
# O Git Bash converteria padrões como /gba.md em caminhos do Windows; isto desliga a conversão.
export MSYS_NO_PATHCONV=1

REFS=docs/refs
TESTES=tests/externos
MANIFESTO=$REFS/MANIFESTO.txt
FALHAS=()
mkdir -p "$REFS" "$TESTES"
touch "$MANIFESTO"

# baixa_git <destino> <dono/repo> [padrões do que manter...]
baixa_git() {
  local destino=$1 repo=$2; shift 2
  if [ -d "$destino" ]; then echo "já existe   $destino"; return; fi
  echo "baixando    $repo"
  local tmp="$destino.tmp"
  rm -rf "$tmp"
  if git clone -q --depth 1 --filter=blob:none --no-checkout "https://github.com/$repo" "$tmp" \
     && { [ $# -eq 0 ] || git -C "$tmp" sparse-checkout set --no-cone "$@"; } \
     && git -C "$tmp" checkout -q; then
    echo "$destino  $repo  $(git -C "$tmp" rev-parse HEAD)" >> "$MANIFESTO"
    rm -rf "$tmp/.git"
    mv "$tmp" "$destino"
  else
    rm -rf "$tmp"; FALHAS+=("$destino  <-  https://github.com/$repo")
  fi
}

# baixa_arquivo <destino> <url>
baixa_arquivo() {
  local destino=$1 url=$2
  if [ -s "$destino" ]; then echo "já existe   $destino"; return; fi
  echo "baixando    $url"
  mkdir -p "$(dirname "$destino")"
  if curl -fsSL --retry 2 -o "$destino.tmp" "$url"; then
    mv "$destino.tmp" "$destino"
    echo "$destino  $url" >> "$MANIFESTO"
  else
    rm -f "$destino.tmp"; FALHAS+=("$destino  <-  $url")
  fi
}

if [ "${1:-tudo}" != testes ]; then

# --- Documentação: Game Boy e Game Boy Color ---
baixa_git $REFS/gb/pandocs        gbdev/pandocs             '/src/**/*.md' '/LICENSE'
baixa_git $REFS/gb/gb-ctr         Gekkio/gb-ctr             '*.typ' '/opcodes.toml' '/LICENSE'
baixa_git $REFS/gb/opcodes        gbdev/gb-opcodes          '/Opcodes.json' '/LICENSE'
baixa_git $REFS/gb/ciclos         AntonioND/giibiiadvance   '/docs/TCAGBD.pdf' '/docs/other_docs/*.txt'

# --- Documentação: Game Boy Advance ---
baixa_git $REFS/gba/gbatek        mgba-emu/gbatek           '/gba.md'
baixa_git $REFS/gba/tonc          gbadev-org/tonc           '/content/*.md' '/LICENSE'
baixa_git $REFS/gba/gbadoc        gbadev-org/gbadoc         '/content/**/*.md' '/LICENSE-CC0.txt'
baixa_git $REFS/gba/artigos-mgba  mgba-emu/mgba-news        '*cycle-counting-prefetch*' '*emulation-accuracy*' '*holy-grail-bugs*'
baixa_arquivo $REFS/gba/ARM7TDMI-DDI0029E.pdf https://www.dca.fee.unicamp.br/cursos/EA871/references/ARM/ARM7TDMIDataSheet.pdf

fi

# --- Testes ---
baixa_git $TESTES/sm83            SingleStepTests/sm83
baixa_git $TESTES/gba-tests       jsmolka/gba-tests         '*.gba' '/README.md' '/LICENSE'
baixa_git $TESTES/fuzzarm         DenSinH/FuzzARM           '*.gba' '/README.md' '/LICENSE'
baixa_git $TESTES/nba-hw-test     nba-emu/hw-test           '*.gba' '*.c' '*.md' '/LICENSE' '!/lib/'
[ -d $TESTES/game-boy-test-roms ] || baixa_arquivo $TESTES/game-boy-test-roms.zip https://github.com/c-sp/game-boy-test-roms/releases/download/v7.0/game-boy-test-roms-v7.0.zip

if [ -s $TESTES/game-boy-test-roms.zip ] && [ ! -d $TESTES/game-boy-test-roms ]; then
  echo "extraindo   game-boy-test-roms.zip"
  unzip -q $TESTES/game-boy-test-roms.zip -d $TESTES/game-boy-test-roms \
    || { rm -rf $TESTES/game-boy-test-roms; FALHAS+=("extrair $TESTES/game-boy-test-roms.zip"); }
fi

# --- BIOS livre do GBA (licença MIT) ---
baixa_git assets/bios-gba         Cult-of-GBA/BIOS          '/bios.bin' '/README.md' '/LICENSE'

echo
if [ ${#FALHAS[@]} -eq 0 ]; then
  echo "Tudo baixado."
else
  echo "Estes itens falharam. Baixe pelo navegador ou rode o script de novo:"
  printf '  %s\n' "${FALHAS[@]}"
  exit 1
fi
