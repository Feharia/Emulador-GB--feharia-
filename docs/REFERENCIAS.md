# Referências do projeto

Destino no projeto: `docs/REFERENCIAS.md`

## Como baixar

1. Coloque `baixar-referencias.sh` na raiz do projeto.
2. Abra o Git Bash nessa pasta e rode `bash baixar-referencias.sh`.
3. Confira `docs/refs/MANIFESTO.txt`, que registra a versão exata de cada item.

São cerca de 5 MB de documentação e 340 MB de testes. Adicione ao `.gitignore`:

```
docs/refs/
tests/externos/
```

Os arquivos ficam fora do Git porque algumas fontes têm restrição de redistribuição ou não declaram licença.

## Regras para o Claude

1. Antes de implementar um componente, leia as seções indicadas nas tabelas abaixo.
2. Nunca abra o `gba.md` inteiro: tem mais de 23 mil linhas. Busque pelo título da seção e leia só aquele trecho.
3. Cite no código a fonte de todo comportamento não óbvio. Exemplo: `// Pan Docs, Timer_Obscure_Behaviour`.
4. Se duas fontes divergirem, vale o teste feito em hardware real. Registre a divergência em `docs/decisoes.md`.
5. Se a fonte não responder, diga isso. Não invente comportamento de hardware.

## O que é baixado

### Documentação (`docs/refs/`)

| Pasta | Fonte | Para que serve | Licença |
|---|---|---|---|
| `gb/pandocs` | [Pan Docs](https://github.com/gbdev/pandocs) | Referência principal do GB e GBC | CC0 |
| `gb/gb-ctr` | [Complete Technical Reference, Gekkio](https://github.com/Gekkio/gb-ctr) | CPU, ciclos e cartuchos em detalhe | CC BY-SA 4.0 |
| `gb/opcodes` | [gb-opcodes](https://github.com/gbdev/gb-opcodes) | Tabela de instruções em JSON | CC0 |
| `gb/ciclos` | [Cycle-Accurate Game Boy Docs, AntonioND](https://github.com/AntonioND/giibiiadvance/tree/master/docs) | Casos difíceis de tempo (PDF) | ver o repositório |
| `gba/gbatek` | [GBATEK em Markdown](https://github.com/mgba-emu/gbatek) | Referência principal do GBA e da CPU ARM | não declarada |
| `gba/tonc` | [Tonc](https://github.com/gbadev-org/tonc) | Explica o vídeo do GBA de forma didática | CC BY-NC-SA 4.0 |
| `gba/gbadoc` | [gbadoc](https://github.com/gbadev-org/gbadoc) | Segunda fonte, mais curta | CC0 |
| `gba/artigos-mgba` | [Blog do mGBA](https://github.com/mgba-emu/mgba-news) | Cinco artigos sobre ciclos, precisão e bugs famosos | não declarada |
| `gba/ARM7TDMI-DDI0029E.pdf` | [Manual da ARM](https://www.dca.fee.unicamp.br/cursos/EA871/references/ARM/ARM7TDMIDataSheet.pdf) | Reserva para dúvidas de CPU | ARM |

### Testes (`tests/externos/`) e BIOS

| Pasta | Fonte | Licença |
|---|---|---|
| `game-boy-test-roms` | [Coleção c-sp v7.0](https://github.com/c-sp/game-boy-test-roms): Blargg, Mooneye, acid2, Mealybug e outros, com imagens de referência | varia por suíte |
| `sm83` | [SingleStepTests](https://github.com/SingleStepTests/sm83): 1.000 casos por instrução | MIT |
| `gba-tests` | [jsmolka](https://github.com/jsmolka/gba-tests) | MIT |
| `fuzzarm` | [FuzzARM](https://github.com/DenSinH/FuzzARM) | GPL 3 |
| `nba-hw-test` | [Testes do NanoBoyAdvance](https://github.com/nba-emu/hw-test) | BSD 3 |
| `assets/bios-gba` | [BIOS livre](https://github.com/Cult-of-GBA/BIOS) | MIT |

## O que ler em cada fase

### GB e GBC

Caminhos a partir de `docs/refs/gb/`. Em `pandocs/src/`, os nomes são dos arquivos `.md`.

| Componente | Ler primeiro | Aprofundar | Validar com |
|---|---|---|---|
| CPU | `CPU_Registers_and_Flags`, `CPU_Instruction_Set`, `halt` | `gb-ctr/chapter/cpu/`, `opcodes/Opcodes.json` | `sm83`, `blargg/cpu_instrs` |
| Interrupções e timer | `Interrupts`, `Interrupt_Sources`, `Timer_and_Divider_Registers` | `Timer_Obscure_Behaviour`, `ciclos/docs/TCAGBD.pdf` | `blargg/instr_timing`, `mooneye-test-suite` |
| Vídeo | `Rendering`, `LCDC`, `STAT`, `Tile_Data`, `Tile_Maps`, `OAM`, `Window` | `pixel_fifo`, `gb-ctr/chapter/peripherals/ppu.typ` | `dmg-acid2` |
| DMA | `OAM_DMA_Transfer` | `gb-ctr/chapter/peripherals/dma.typ` | `mooneye-test-suite` |
| Cartuchos | `The_Cartridge_Header`, `MBC1`, `MBC2`, `MBC3`, `MBC5` | `gb-ctr/chapter/cartridges/` | `mooneye-test-suite`, `mbc3-tester`, `rtc3test` |
| Som | `Audio`, `Audio_Registers` | `Audio_details` | `blargg/dmg_sound`, `blargg/cgb_sound` |
| Cor | `CGB_Registers`, `Palettes` | `VDMA` | `cgb-acid2` |
| Início | `Power_Up_Sequence` | `gb-ctr/chapter/peripherals/boot-rom.typ` | estado inicial dos registradores |

### GBA

Os títulos são seções de `docs/refs/gba/gbatek/gba.md`.

| Componente | Seções do GBATEK | Aprofundar | Validar com |
|---|---|---|---|
| CPU ARM | `ARM CPU Register Set`, `ARM Instruction Summary`, `ARM Opcodes: ...` | PDF da ARM | `gba-tests/arm`, `fuzzarm` |
| CPU Thumb | `THUMB Instruction Summary`, `THUMB Opcodes: ...` | PDF da ARM | `gba-tests/thumb`, `fuzzarm` |
| Ciclos | `ARM CPU Instruction Cycle Times`, `GBA GamePak Prefetch` | `artigos-mgba/2015-06-27-cycle-counting-prefetch.markdown` | `nba-hw-test/bus` |
| Memória | `GBA Memory Map`, `GBA I/O Map`, `GBA System Control`, `GBA Unpredictable Things` | `tonc/content/hardware.md` | `gba-tests/memory` |
| Fundos | `LCD I/O Display Control`, `LCD I/O BG Control`, `LCD VRAM Overview` | `tonc/content/regbg.md`, `affbg.md`, `bitmaps.md` | `gba-tests/ppu` |
| Sprites | `LCD OBJ - OAM Attributes` | `tonc/content/regobj.md`, `affobj.md` | homebrew |
| Efeitos | `LCD I/O Window Feature`, `LCD I/O Color Special Effects`, `LCD I/O Mosaic Function` | `tonc/content/gfx.md` | homebrew |
| Tempo do vídeo | `LCD Dimensions and Timings`, `LCD I/O Interrupts and Status` | `tonc/content/video.md` | `nba-hw-test/ppu` |
| DMA e timers | `GBA DMA Transfers`, `GBA Timers` | `tonc/content/dma.md`, `timers.md` | `nba-hw-test/dma`, `nba-hw-test/timer` |
| Interrupções | `GBA Interrupt Control` | `tonc/content/interrupts.md` | `nba-hw-test/irq` |
| Som | `GBA Sound Channel A and B - DMA Sound`, `GBA Sound Control Registers` | `gbadoc/content/audio/` | escuta e homebrew |
| Saves | `GBA Cart Backup IDs`, `... SRAM/FRAM`, `... EEPROM`, `... Flash ROM` | `GBA Cart Backup Flash ROM` traz os comandos | `gba-tests/save` |
| BIOS | `BIOS Function Summary` | `tonc/content/swi.md` | `gba-tests/bios` |

## Para você ler, não para o Claude

- [Arquitetura do Game Boy e GBC](https://copetti.org/writings/consoles/game-boy) e [do GBA](https://copetti.org/writings/consoles/game-boy-advance/), de Rodrigo Copetti: a melhor porta de entrada, ilustrada.
- "The Ultimate Game Boy Talk", de Michael Steil: palestra em vídeo sobre o hardware inteiro.
- [awesome-gbdev](https://github.com/gbdev/awesome-gbdev) e [awesome-gbadev](https://github.com/gbadev-org/awesome-gbadev): catálogos para ir além.

## Ferramentas de apoio

- [Game Boy Doctor](https://github.com/robert/gameboy-doctor): compara o log da sua CPU com o de um emulador correto e mostra a primeira diferença.
- [Suíte do mGBA](https://github.com/mgba-emu/suite): o repositório só tem o código-fonte, então é preciso compilar. Use a partir da fase 8.
- Bibliotecas: [flutter_rust_bridge](https://github.com/fzyzcjy/flutter_rust_bridge), [irondash](https://github.com/irondash/irondash), [cpal](https://github.com/RustAudio/cpal) e, como plano B, [Oboe](https://github.com/google/oboe).
