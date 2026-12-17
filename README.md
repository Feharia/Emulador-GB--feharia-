# Emulador GB / GBC / GBA

Emulador de Game Boy, Game Boy Color e Game Boy Advance para Windows e Android, com biblioteca de jogos. Os núcleos são em Rust e a interface é em Flutter. Projeto pessoal e de portfólio, desenvolvido com o Claude Code.

> **Situação:** em desenvolvimento inicial. O projeto ainda **não emula jogos**. Hoje ele lê o cabeçalho de ROMs e tem um app Flutter ligado ao Rust.

## Andamento

| Fase | Entrega | Situação |
|---|---|---|
| 0 | Projeto, integração contínua, ferramenta `headless` | Pronta |
| 1 | Protótipo descartável de vídeo, som e toque | Próxima |
| 2 | CPU do GB, timer, interrupções | A fazer |
| 3 | Vídeo do GB, controles, cartuchos MBC1, 2, 3 e 5 | A fazer |
| 4 | Som do GB, saves, tela de jogo | A fazer |
| 5 | Game Boy Color | A fazer |
| 6 | Biblioteca de jogos | A fazer |
| 7 | CPU e memória do GBA | A fazer |
| 8 | Vídeo, DMA, timers e interrupções do GBA | A fazer |
| 9 | Som e saves do GBA | A fazer |
| 10 | Save states, rewind, velocidade, filtros, acabamento | A fazer |

Os critérios de cada fase estão no [documento de design](docs/superpowers/specs/2026-12-17-emulador-design.md).

## Estrutura

```
crates/
  gb-core/    cabeçalho de cartuchos GB e GBC
  gba-core/   cabeçalho de cartuchos GBA e tipo de save
  headless/   linha de comando para inspecionar ROMs
  engine/     ponte entre o Rust e o Flutter
app/          aplicativo Flutter
docs/         design, plano e relatórios
```

Os núcleos (`gb-core` e `gba-core`) não usam disco, rede, threads, relógio do sistema nem interface. Entram bytes e saem bytes, o que permite testar sem tela. Uma ROM inválida devolve erro e nunca derruba o programa.

## Como usar

Requisitos: Rust (a versão fixada em `rust-toolchain.toml`), Flutter 3.50.1, Android Studio com SDK e NDK, e, no Windows, o Visual Studio com o workload de C++. No Windows, o Modo de Desenvolvedor precisa estar ligado.

```bash
bash baixar-referencias.sh              # documentação e ROMs de teste (uma vez)
cargo test --workspace                  # testes rápidos
cargo test --workspace -- --ignored     # testes com as ROMs de tests/externos
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p headless -- info <rom>     # mostra o cabeçalho de uma ROM
cd app && flutter run -d windows        # ou -d <id do celular>
```

Exemplo de saída do `headless`:

```
$ cargo run -p headless -- info dmg-acid2.gb
console: GB
título: DMG-ACID2
cartucho: sem MBC
rom: 32 KiB
ram: 0 KiB
bateria: não
relógio: não
checksum: ok
```

## Documentação

- [Design aprovado](docs/superpowers/specs/2026-12-17-emulador-design.md)
- [Plano das fases 0 e 1](docs/superpowers/plans/2026-12-17-fases-0-e-1.md)
- [Referências usadas em cada componente](docs/REFERENCIAS.md)

## Limites legais

O repositório não contém ROMs comerciais nem a BIOS da Nintendo. Os testes usam ROMs livres, e o GBA usa uma BIOS livre em `assets/bios-gba/`. Para jogar títulos comerciais, use cópias dos seus próprios cartuchos. O app não usa marcas nem logotipos da Nintendo.
