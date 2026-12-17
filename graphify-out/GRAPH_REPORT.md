# Graph Report - Emulador_GB  (2026-12-17)

## Corpus Check
- 11 files · ~7,468 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 3, .toml 1)

## Summary
- 103 nodes · 112 edges · 11 communities (9 shown, 2 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `de5413fa`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tests/header.rs
- Fase 0
- Emulador de Game Boy, Game Boy Color e Game Boy Advance: documento de design
- Mbc
- Referências do projeto
- HeaderError
- Emulador GB / GBC / GBA
- baixar-referencias.sh
- gba-bios
- gb-core

## God Nodes (most connected - your core abstractions)
1. `Emulador de Game Boy, Game Boy Color e Game Boy Advance: documento de design` - 12 edges
2. `HeaderError` - 8 edges
3. `Mbc` - 7 edges
4. `Emulador GB / GBC / GBA` - 7 edges
5. `Referências do projeto` - 7 edges
6. `Header` - 6 edges
7. `rom()` - 6 edges
8. `CgbSupport` - 5 edges
9. `Fases 0 e 1 (fundação e protótipo de risco): plano de implementação` - 5 edges
10. `Fase 0` - 5 edges

## Surprising Connections (you probably didn't know these)
- `real()` --references--> `Header`  [EXTRACTED]
  crates/gb-core/tests/header.rs → crates/gb-core/src/header.rs

## Import Cycles
- None detected.

## Communities (11 total, 2 thin omitted)

### Community 0 - "tests/header.rs"
Cohesion: 0.15
Nodes (11): all_collection_roms_parse(), collect(), externos(), invalid_title_bytes_become_question_marks(), mbc3_with_clock_and_battery(), reads_title_and_defaults(), real(), real_roms() (+3 more)

### Community 1 - "Fase 0"
Cohesion: 0.13
Nodes (14): Antes de começar (você, uma vez), Estrutura de arquivos, Fase 0, Fase 1: protótipo descartável, Fases 0 e 1 (fundação e protótipo de risco): plano de implementação, Foco de revisão, Restrições globais, Tarefa 1: Workspace e cabeçalho do GB/GBC (+6 more)

### Community 2 - "Emulador de Game Boy, Game Boy Color e Game Boy Advance: documento de design"
Cohesion: 0.13
Nodes (14): 10. Restrições, 11. Fica a critério de quem constrói, 1. Intenção, 2. Objetivos, 3. Abordagens consideradas, 4. Arquitetura, 5. Execução, vídeo e áudio, 6. Biblioteca e dados (+6 more)

### Community 3 - "Mbc"
Cohesion: 0.18
Nodes (11): CgbSupport, Enhanced, None, Only, Header, Mbc, Mbc1, Mbc2 (+3 more)

### Community 4 - "Referências do projeto"
Cohesion: 0.17
Nodes (11): Como baixar, Documentação (`docs/refs/`), Ferramentas de apoio, GB e GBC, GBA, O que ler em cada fase, O que é baixado, Para você ler, não para o Claude (+3 more)

### Community 5 - "HeaderError"
Cohesion: 0.31
Nodes (6): HeaderError, InvalidRamSize, InvalidRomSize, TooShort, Truncated, UnsupportedCartridge

### Community 6 - "Emulador GB / GBC / GBA"
Cohesion: 0.25
Nodes (7): Comandos, Como trabalhar, Emulador GB / GBC / GBA, Estilo, Leia antes de trabalhar, Limites legais, Regras de arquitetura

### Community 7 - "baixar-referencias.sh"
Cohesion: 0.60
Nodes (4): baixa_arquivo(), baixa_git(), MSYS_NO_PATHCONV, baixar-referencias.sh script

### Community 8 - "gba-bios"
Cohesion: 0.50
Nodes (3): Accuracy, gba-bios, TODO

## Knowledge Gaps
- **12 isolated node(s):** `MSYS_NO_PATHCONV`, `gb-core`, `None`, `Enhanced`, `Only` (+7 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 66 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Header` connect `Mbc` to `tests/header.rs`, `HeaderError`?**
  _High betweenness centrality (0.089) - this node is a cross-community bridge._
- **What connects `MSYS_NO_PATHCONV`, `gb-core`, `None` to the rest of the system?**
  _12 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `tests/header.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.14736842105263157 - nodes in this community are weakly interconnected._
- **Why does `HeaderError` connect `HeaderError` to `Mbc`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Should `Fase 0` be split into smaller, more focused modules?**
  _Cohesion score 0.13333333333333333 - nodes in this community are weakly interconnected._
- **Should `Emulador de Game Boy, Game Boy Color e Game Boy Advance: documento de design` be split into smaller, more focused modules?**
  _Cohesion score 0.13333333333333333 - nodes in this community are weakly interconnected._