# Decisões e divergências

Registro de pontos em que o plano ou o design escolheram algo diferente da fonte, ou em que a fonte não responde. Regra 4 de `docs/REFERENCIAS.md`.

## Cabeçalho de cartucho GB/GBC (`gb-core`)

| # | Ponto | O que a fonte diz | O que fazemos | Por quê |
|---|---|---|---|---|
| 1 | Checksum errado (`0x14D`) | Pan Docs, "014D — Header checksum": a boot ROM trava e o cartucho não roda. | Abre a ROM e devolve `checksum_ok = false`. | Decisão de design: homebrew com checksum errado deve abrir com aviso (plano, foco de revisão 4). O emulador não simula a boot ROM. |
| 2 | RAM, código `0x01` | Pan Docs, "0149 — RAM size": código inutilizado; 2 KiB só aparece em documentos não oficiais. | Aceita e devolve 2048 bytes. | O plano manda aceitar. ROMs "PD" antigas usam esse código por engano e quase sempre não usam RAM. Revisar se algum teste mostrar o contrário. |
| 3 | Tamanho do título | Pan Docs, "0134-0143 — Title": 16 caracteres, ou 15 (`0x134`–`0x142`) em cartuchos com flag CGB, ou 11 (`0x134`–`0x13E`) quando há código de fabricante em `0x13F`–`0x142`. | 15 caracteres com flag CGB, 16 sem. Não cortamos em 11. | Regra do plano. Um título de 11 caracteres cheios, seguido do código de fabricante, sairia com o código colado. Não foi verificado contra a coleção de testes, que só confere se o cabeçalho lê sem erro, não os títulos. |
| 4 | Cartuchos `0x08` e `0x09` (ROM+RAM) | Pan Docs: nenhum cartucho licenciado usa; "o comportamento exato é desconhecido". | Tratados como "sem MBC". | Regra do plano. A fonte não responde; não inventamos comportamento. |
| 5 | MMM01, MBC6, MBC7, Pocket Camera, TAMA5, HuC1 e HuC3 | Pan Docs, "0147 — Cartridge type": existem. | Devolve `UnsupportedCartridge`. | Fora da primeira versão (design, seção 2). |

## Protótipo da fase 1

Nada registrado ainda. O relatório da tarefa 7 registra o que o protótipo mostrar.
