# Emulador GB / GBC / GBA

Emulador com biblioteca de jogos para Windows e Android. Núcleos em Rust, interface em Flutter.
Projeto pessoal e de portfólio.

## Leia antes de trabalhar

- Design aprovado: `docs/superpowers/specs/2026-12-17-emulador-design.md`
- Plano atual: `docs/superpowers/plans/2026-12-17-fases-0-e-1.md`
- O que ler para cada componente: `docs/REFERENCIAS.md`

## Comandos

```
bash baixar-referencias.sh            # documentação e testes (uma vez)
cargo test --workspace                # testes rápidos
cargo test --workspace -- --ignored   # testes com ROMs de tests/externos
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo run -p headless -- info <rom>
cd app && flutter run -d windows      # ou -d <id do celular>
```

## Regras de arquitetura

- `gb-core` e `gba-core` não usam disco, rede, threads, relógio do sistema nem dependências de interface. Entram bytes, saem bytes.
- Mesma ROM e mesmos comandos geram sempre o mesmo resultado.
- ROM ruim devolve erro. Código de produção não usa `unwrap`, `expect` nem `panic!` com dados vindos da ROM.
- O callback de áudio não aloca, não trava e não acessa disco.
- Nada de ajuste para um jogo específico. Corrija o comportamento do hardware.

## Como trabalhar

- Antes de implementar hardware, leia a seção indicada em `docs/REFERENCIAS.md` e cite a fonte no código.
- Nunca leia `gba.md` inteiro. Busque o título da seção.
- Se a documentação não responder, diga isso. Não invente comportamento de hardware.
- Teste primeiro, depois o código. Só declare pronto com a saída do comando à vista.
- Não altere um teste nem uma imagem de referência para fazê-lo passar.
- Commits pequenos, um por passo concluído.

## Limites legais

- Nunca adicione ao repositório ROM comercial ou BIOS da Nintendo.
- Não copie código do mGBA nem do NanoBoyAdvance. O SameBoy pode ser consultado, com crédito.

## Estilo

- Identificadores em inglês. Comentários, documentação e textos do app em português.
