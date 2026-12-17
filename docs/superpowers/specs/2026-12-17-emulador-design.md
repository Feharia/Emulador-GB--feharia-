# Emulador de Game Boy, Game Boy Color e Game Boy Advance: documento de design

Data: 17/12/2026. Situação: aprovado em 17/12/2026.
Destino no projeto: `docs/superpowers/specs/2026-12-17-emulador-design.md`

Itens marcados com **(proposta)** foram sugeridos pelo Claude e aprovados junto com o documento.

## 1. Intenção

Um emulador próprio, com biblioteca de jogos bem desenhada, que roda GB, GBC e GBA no Windows e no Android. O desenvolvimento é feito com o Claude Code.

Finalidade: uso pessoal e portfólio. Se um dia a ideia for vender, revise a seção 10 antes.

## 2. Objetivos

- Rodar jogos de GB, GBC e GBA do início ao fim, com som e save.
- Um só código de emulação e uma só interface para as duas plataformas.
- Biblioteca que dê vontade de abrir: capas, busca e "continuar jogando".
- Verificação automática: um teste diz se a emulação está certa, sem depender de olhar a tela.

**Fora da primeira versão (proposta):** cabo link, jogo em rede, trapaças, conquistas, Super Game Boy, Game Boy Camera, iOS, recompilador dinâmico (JIT) e sincronização de saves entre aparelhos.

**O que seria fracasso mesmo funcionando:** perder um save; som estalando no celular; biblioteca com cara de gerenciador de arquivos; código que só funciona por ajustes feitos para um jogo específico.

## 3. Abordagens consideradas

| Abordagem | Prós | Contras |
|---|---|---|
| **Flutter + Rust (escolhida por você)** | Uma interface para as duas plataformas; toque, rolagem e animação prontos | Duas linguagens; a imagem precisa passar do Rust ao Flutter |
| Slint + Rust | Quase tudo em Rust | Menos componentes prontos para mobile |
| Compose no Android + app separado no Windows | Melhor integração com o Android | Duas interfaces para manter |

O egui foi descartado quando o Android entrou no escopo, por falta de integração com o teclado nativo.

## 4. Arquitetura

```
emulador/
  crates/
    gb-core/    GB e GBC
    gba-core/   GBA
    library/    varredura, identificação e banco de dados
    engine/     loop de emulação, áudio, save states; API para o Flutter
    headless/   roda ROMs de teste pela linha de comando
  app/          Flutter: biblioteca, tela de jogo, ajustes
  assets/bios-gba/    BIOS livre
  docs/refs/          referências baixadas (fora do Git)
  tests/externos/     testes baixados (fora do Git)
```

**Regra central:** `gb-core` e `gba-core` não conhecem janela, som, disco, relógio do sistema nem threads. Recebem bytes e devolvem bytes. Com a mesma ROM e os mesmos comandos, o resultado é sempre idêntico. É isso que permite testar sem tela e usar o mesmo código nas duas plataformas.

### Interface dos núcleos

Os dois núcleos oferecem as mesmas operações:

| Operação | Função |
|---|---|
| criar com ROM e save | Valida o cabeçalho e devolve erro claro se o cartucho não for suportado |
| definir botões | Estado atual dos botões |
| avançar um quadro | Executa até o próximo quadro completo |
| ler imagem | 160×144 (GB/GBC) ou 240×160 (GBA), cor de 15 bits |
| retirar áudio | Amostras estéreo geradas desde a última chamada |
| ler save, e saber se mudou | RAM de bateria, Flash ou EEPROM |
| salvar e carregar estado | Bytes com número de versão |
| informar a hora | Para cartuchos com relógio |

### Decisões de emulação (proposta)

- **GB/GBC:** a CPU avança os outros componentes a cada acesso à memória (precisão de ciclo M). O vídeo começa com renderização por linha e só evolui para pixel a pixel se um jogo exigir.
- **GBA:** interpretador ARM/Thumb com agenda de eventos para vídeo, timers e DMA. Vídeo por linha. A primeira versão conta os tempos de espera da memória e simplifica o prefetch do cartucho.
- **Boot:** o GB inicia já no estado pós-boot, sem a ROM da Nintendo. O GBA usa a BIOS livre, e o usuário pode indicar a própria.
- **Jogos de GB/GBC** rodam no `gb-core`, sem simular o modo de compatibilidade do GBA.

## 5. Execução, vídeo e áudio

- A emulação roda em uma thread própria em Rust. A interface nunca espera por ela.
- O som dita o ritmo: a thread produz quadros para manter a fila de áudio no nível desejado. A taxa de conversão varia de leve para evitar estalos.
- O callback de áudio não aloca memória, não usa travas e não acessa disco.
- A interface mostra sempre o quadro completo mais recente. Isso resolve telas de 60, 90, 120 ou 180 Hz.
- A imagem chega ao Flutter por textura externa (`irondash_texture`). **É o maior risco do projeto**, por isso tem um teste próprio na fase 1.
- Áudio: `cpal` nas duas plataformas. No Android ele usa o AAudio, o áudio nativo do sistema. O Oboe fica como plano B se houver estalos na fase 1. (Alterado após a aprovação: o pacote Oboe para Rust depende de versões antigas, e uma biblioteca só simplifica o código.)
- Plano B da imagem: enviar os pixels e montar a imagem no próprio Flutter, sem textura externa.

**Metas (proposta), em um celular intermediário seu:**

- cada quadro de GBA emulado em até 8 ms, metade do tempo disponível;
- 30 minutos de jogo sem estalos audíveis;
- rolagem da biblioteca fluida com 500 jogos.

## 6. Biblioteca e dados

- **Adicionar jogos:** o usuário escolhe uma pasta. No Android, pelo seletor do sistema, sem permissão para todos os arquivos. Aceita `.gb`, `.gbc`, `.gba` e `.zip`.
- **Identificação:** por hash do conteúdo, comparado aos dados do libretro-database. Sem correspondência, usa o nome do arquivo.
- **Capas:** baixadas do servidor do libretro só se o usuário ativar, e guardadas no aparelho. Sem capa, o app desenha uma com o título e a cor do console.
- **Banco (SQLite):** jogo, console, hash, local, favorito, última vez jogado, tempo de jogo e capa. Apagar o banco nunca apaga saves.
- **Saves:** arquivo `.sav` simples, para abrir em outros emuladores. Grava em arquivo temporário e depois troca, para não corromper. Grava alguns segundos após a última mudança, ao pausar e ao sair.
- **Save states:** quatro por jogo mais um automático, com miniatura. Estado de versão incompatível é recusado com aviso e não afeta o `.sav`.

## 7. Interface

```
+--------------------------------------------------+
|  Biblioteca                        [buscar]  [=] |
|                                                  |
|  CONTINUAR JOGANDO                               |
|  +--------+  Nome do jogo                        |
|  | último |  GBA · há 2 horas                    |
|  | quadro |  [ Continuar ]                       |
|  +--------+                                      |
|                                                  |
|  Todos   GB   GBC   GBA   Favoritos              |
|  +-----+  +-----+  +-----+  +-----+  +-----+     |
|  |capa |  |capa |  |capa |  |capa |  |capa |     |
|  +-----+  +-----+  +-----+  +-----+  +-----+     |
+--------------------------------------------------+
```

- **Tom:** escuro, pouco texto, a capa como protagonista e uma cor de destaque por console.
- **Referências:** Delta (simplicidade), Analogue OS (tipografia), Playnite (filtros), ES-DE (navegação por controle). Servem de inspiração; não copiamos ícones, marcas nem telas.
- **Navegação:** tudo funciona por toque, mouse, teclado e controle, com foco sempre visível.
- **Celular em pé:** jogo em cima, botões embaixo. **Deitado:** jogo no centro, botões translúcidos nas laterais. Tamanho, posição, opacidade e vibração ajustáveis.
- **Menu durante o jogo:** continuar, salvar e carregar estado, velocidade, filtro de imagem, sair.
- **Estados a desenhar:** biblioteca vazia, varredura em andamento, pasta sem acesso, ROM inválida e cartucho não suportado.

## 8. Erros e ciclo de vida

- ROM ruim nunca derruba o app: o núcleo devolve erro, e a interface explica.
- Comportamento não implementado vai para o log com endereço e contexto, para o Claude Code investigar.
- Ao ir para segundo plano no Android: pausa, grava o `.sav` e o estado automático, libera o áudio.

## 9. Fases

Cada fase termina com todos os testes anteriores ainda passando.

| Fase | Entrega | Pronto quando |
|---|---|---|
| 0 | Projeto, integração contínua, `headless` | Compila para Windows e Android arm64; o `headless` abre uma ROM e mostra o cabeçalho |
| 1 | Protótipo descartável de vídeo, som e toque | Um padrão animado gerado em Rust roda a 60 fps, sem estalos, por 10 minutos no PC e no celular. Se falhar, reabrimos a escolha do Flutter |
| 2 | CPU do GB, timer, interrupções | Passa SM83 e, do Blargg, `cpu_instrs`, `instr_timing` e `mem_timing` |
| 3 | Vídeo do GB, controles, cartuchos MBC1, 2, 3 e 5 | `dmg-acid2` idêntico à imagem de referência; testes de MBC do Mooneye |
| 4 | Som do GB, saves, tela de jogo | `dmg_sound` do Blargg; um homebrew jogável nas duas plataformas |
| 5 | Game Boy Color | `cgb-acid2` idêntico à referência; `cgb_sound` do Blargg |
| 6 | Biblioteca de jogos | Adicionar pasta, buscar e jogar usando só o controle e só o toque |
| 7 | CPU e memória do GBA, com o vídeo mínimo para ler o resultado dos testes | `arm`, `thumb`, `memory` e `bios` do gba-tests; FuzzARM |
| 8 | Vídeo, DMA, timers e interrupções do GBA | Testes `ppu` do gba-tests; um homebrew jogável |
| 9 | Som e saves do GBA | Testes `save` do gba-tests; metas da seção 5 |
| 10 | Save states, rewind, velocidade, filtros, acabamento | Ida e volta de estado idêntica nos três consoles |

Fora do caminho obrigatório: Mealybug, SameSuite, AGE, nba-hw-test e a suíte do mGBA. A pontuação é registrada e não pode cair, mas não precisa chegar a 100%.

## 10. Restrições

- **Plataformas (proposta):** Windows 10 ou mais novo, 64 bits; Android 8.1 ou mais novo, arm64.
- **ROMs e BIOS da Nintendo** não entram no repositório, nos testes nem no instalador. Os testes usam ROMs livres. Para jogos comerciais, cópias dos seus próprios cartuchos.
- **Nome e visual:** o app não usa marcas nem logotipos da Nintendo.
- **Código de terceiros:** o Claude não copia código de outros emuladores. O SameBoy tem licença permissiva e pode ser consultado. mGBA (MPL 2.0) e NanoBoyAdvance (GPL 3) servem só para comparar comportamento.
- **Se for vender:** o Tonc tem licença não comercial, e os dados do libretro exigem crédito e compartilhamento igual. Vale consultar um advogado sobre isso e sobre as capas.

## 11. Fica a critério de quem constrói

Organização interna dos crates, técnica de decodificação de instruções, formato binário dos save states, gerenciamento de estado no Flutter e bibliotecas auxiliares, desde que respeitem as seções 4 a 10.
