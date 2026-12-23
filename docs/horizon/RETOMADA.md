# SandStorm no Horizon: estado em 2026-12-22

Branch `feat/horizon-compat`, na worktree `SandStorm-horizon`. PR aberto: https://github.com/fhfelipefh/SandStorm/pull/3. O mod Java continua sendo a referência; o branch leva duas correções nele (armadilhas finas e impressora 3D).

## Verificado no jogo

- `native-build` compila o mod contra o motor do Horizon e o jogo carrega.
- Num mundo do tipo **Sandstorm**, a nave é igual à do Java (4454 posições, zero diferenças), o jogador nasce dentro da cabine e não há mobs na nave.
- O HUD de bateria e temperatura aparece.
- Autoteste no jogo: 216 passam, 0 falham (antes das últimas correções de tela).

### Como rodar o autoteste

Abrir o mundo `sandstorm_fresh` com a variável `SANDSTORM_SELFTEST=1` e ler as linhas `SELFTEST` em `logs/latest.log`.

## Verificado na tela

- Datapad e resgate de quest, ícones da aba criativa, telas das máquinas, modelos das entidades e traje.
- Telas do resfriador criogênico, espiral holográfica, escudo de plasma, cápsula de sono e drive quântico.
- Barra do chefe some quando ele morre; a quest resgatada continua depois de reabrir o mundo.

## Não verificado no jogo

3. Cliques de itens e armas, manivela, quests e clonagem.
4. Persistência de máquinas e inventários depois de recarregar o mundo.
5. Porta de biosfera, cura da cápsula, balde no módulo de overdrive e troca de modo da cerca.

## Diferenças e limites conhecidos

- O overdrive acelera fornalhas avançando o tempo de cozimento.
- A cápsula alimenta com saturação de 1 tick; a doca não muda a viseira do ciborgue.
- Algumas partículas de railgun e incubadora são substitutas.
- Lanterna sem feixe real: dá visão noturna.
- Terreno aproximado: o Horizon não carrega o `noise_settings`, por isso ele fica fora do pacote desde a 0.1.2.
- A areia não cai após edições em lote, porque não há atualização de vizinhos.
- Barreira Mugen contra empurrão e baú bônus sem a opção vanilla não são possíveis pela API.

## Comportamentos do Java replicados de propósito

- Turbina eólica, gerador térmico básico e manivela têm recepção máxima 0 e nunca armazenam energia.
- As 29 receitas vanilla sobrescritas usam o mesmo ingrediente único `ancient_data_core` (a confirmar).

## Verificação

1. `python tools/horizon_sync.py`
2. Em `horizon/`: `cargo test`, `cargo horizon-mod check`, `cargo horizon-mod build`
3. `./gradlew test --rerun` e `./gradlew build` (sem `--rerun` o cache esconde falhas dos guards)
4. Instalar o `.hmod` na instância `sandstorm-dev`, rodar `native-build` e rodar o autoteste

Última rodada: cargo 1507 passam, 0 falham, 118 ignorados; Gradle `test` e `build` verdes, inclusive em clone limpo.

Os testes Rust cobrem regras puras, e muitos espelhos `_rules` só leem o código Java. Não são prova de paridade.

## Entrega

PR aberto. Falta conferir no jogo o que está listado acima.

## Regras

- `AGENTS.md` vale para o Java.
- Nunca tocar na pasta do CurseForge.
- Não contar teste vazio ou ignorado como equivalência.
