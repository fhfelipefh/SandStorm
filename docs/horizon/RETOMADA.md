# SandStorm no Horizon: estado em 2026-12-22

Branch `feat/horizon-compat`, na worktree `SandStorm-horizon`. Publicado no remoto, sem PR. O mod Java continua sendo a referência e não foi alterado (`src/main`, `src/client` e o build são iguais aos de `main`).

## Verificado no jogo

- `native-build` compila o mod contra o motor do Horizon e o jogo carrega.
- Num mundo do tipo **Sandstorm**, a nave é igual à do Java (4454 posições, zero diferenças), o jogador nasce dentro da cabine e não há mobs na nave.
- O HUD de bateria e temperatura aparece.
- Autoteste no jogo: 210 passam, 0 falham na última rodada. A anterior, no mesmo build, teve 1 falha intermitente.

### Falha intermitente

`spike_gate_closes_on_signal_and_crushes_12`: às vezes o portão não esmaga (vida 40 em vez de 28). Causa não encontrada.

### Como rodar o autoteste

Abrir o mundo `sandstorm_fresh` com a variável `SANDSTORM_SELFTEST=1` e ler as linhas `SELFTEST` em `logs/latest.log`.

## Verificado na tela

- Datapad e resgate de quest, ícones da aba criativa, telas das máquinas, modelos das entidades e traje.
- Não conferidas no jogo: telas do criostato, da espiral holográfica, do escudo de plasma, da cápsula de sono e do drive quântico; barra do chefe após a morte.

## Não verificado no jogo

3. Cliques de itens e armas, manivela, quests e clonagem.
4. Persistência depois de recarregar o mundo.
5. Porta de biosfera, cura da cápsula, balde no módulo de overdrive e troca de modo da cerca.

## Diferenças e limites conhecidos

- O terminal quântico usa o console do porte, não o menu do Java.
- A impressora do porte faz receitas que o bloco do Java não faz (por exemplo `geological_scanner`).
- O overdrive acelera fornalhas avançando o tempo de cozimento.
- A cápsula alimenta com saturação de 1 tick; a doca não muda a viseira do ciborgue.
- Algumas partículas de railgun e incubadora são substitutas.
- Lanterna sem feixe real: dá visão noturna.
- Terreno aproximado: o Horizon não carrega o `noise_settings`.
- A areia não cai após edições em lote, porque não há atualização de vizinhos.
- Barreira Mugen contra empurrão e baú bônus sem a opção vanilla não são possíveis pela API.

## Comportamentos do Java replicados de propósito

- Armadilhas finas (2 px) não disparam ao pisar. No Java só disparam por redstone ou detonador.
- Turbina eólica, gerador térmico básico e manivela têm recepção máxima 0 e nunca armazenam energia.
- As 29 receitas vanilla sobrescritas usam o mesmo ingrediente único `ancient_data_core` (a confirmar).

## Verificação

1. `python tools/horizon_sync.py`
2. Em `horizon/`: `cargo test`, `cargo horizon-mod check`, `cargo horizon-mod build`
3. `./gradlew test --rerun` e `./gradlew build` (sem `--rerun` o cache esconde falhas dos guards)
4. Instalar o `.hmod` na instância `sandstorm-dev`, rodar `native-build` e rodar o autoteste

Última rodada: cargo 1501 passam, 0 falham, 118 ignorados; Gradle `test` e `build` verdes, inclusive em clone limpo.

Os testes Rust cobrem regras puras, e muitos espelhos `_rules` só leem o código Java. Não são prova de paridade.

## Entrega

Verificar no jogo o que falta, corrigir, push e, só com 100% garantido, o PR.

## Regras

- `AGENTS.md` vale para o Java.
- Nunca tocar na pasta do CurseForge.
- Não contar teste vazio ou ignorado como equivalência.
