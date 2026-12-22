# SandStorm no Horizon: estado em 2026-12-21

Branch `feat/horizon-compat`, na worktree `SandStorm-horizon`. Apenas commits locais: nada enviado ao remoto, sem PR. O mod Java continua sendo a referência.

## Verificado no jogo

- `native-build` compila o mod contra o motor do Horizon.
- O jogo carrega, e um mundo do tipo **Sandstorm** nasce com o jogador na cabine da nave, no deserto, com o kit inicial.
- O log dessa sessão não trouxe erros do mod.

Nada além disso foi testado no jogo. "Ligado" abaixo quer dizer compilado e registrado.

## Verificação

1. `python tools/horizon_sync.py`
2. Em `horizon/`: `cargo test`, `cargo horizon-mod check`, `cargo horizon-mod build`
3. `./gradlew test --rerun` e `./gradlew build` (sem `--rerun` o cache esconde falhas dos guards)
4. Instalar o `.hmod` na instância `sandstorm-dev`, rodar `native-build` e abrir o jogo

O passo 4 pega erros que os testes não pegam: arquivos fora dos `.rs` e partes anexadas em duplicidade.

Última rodada: cargo 1420 passam, 0 falham, 118 ignorados; Java 1833 testes e build verdes.

Os testes Rust cobrem regras puras, e muitos espelhos `_rules` só leem o código Java. Não são prova de paridade.

## Ligado ao jogo

- Blocos, itens, entidades e receitas declarados.
- Energia e máquinas de processamento, água, vida e armazenamento.
- Clima, sísmica, traje, restrições, fauna e a maior parte dos comandos `/sandstorm`.
- Nave, ruínas e dungeons mobiliadas, castelo por comando.
- Mobs hostis, verme, montarias, projéteis.
- Armas, consumíveis, ferramentas, armadilhas, pistões, tubos, porta de cofre.
- Quests, clonagem, satélites, armazenamento quântico, megaestruturas, matriz morfável.

## Testar no jogo

1. Máquinas abrem menu, recebem item e produzem; energia passa entre blocos.
2. Os menus vanilla escolhidos funcionam.
3. As receitas sobrescritas substituem as vanilla.
4. Baús das estruturas vêm com loot.
5. Persistência após salvar e recarregar.
6. Armas, armadilhas, pistões, quests, clonagem e comandos.

## Lacunas conhecidas

- Sem telas customizadas: datapad vira chat, botões viram agachar+usar ou redstone.
- Mobs aparecem como zumbi ou lobo, sem animações; projéteis são só partículas; sem hologramas nem HUD do traje.
- Vários drones, golem, cyber hound, mole, ciborgues, nômade, besouro, grazer e curator têm só atributos e objetivos básicos.
- Comandos `auto`, `terraformer`, castelo morfável e várias variantes de `build` e `debug`.
- Terraformador atmosférico e zonas de proteção (escudo, amortecimento, mob wards, chiller).
- Caixa bônus, XP de fornalha, depósito de XP no condensador, cartucho sináptico no bloco, rappel com harness, parte dos efeitos de satélite, rotina de ciborgue do uplink.
- Bomba de irrigação fora da carga sem fio.
- Terreno aproximado: o Horizon não carrega o `noise_settings`.

## A confirmar no Java

Turbina eólica, gerador térmico básico e manivela têm recepção máxima 0 e nunca armazenam energia. O porte repete o comportamento.

## Entrega

Testar no jogo, corrigir, um único push com CI verde e, só com aprovação, o PR.

## Regras

- `AGENTS.md` vale para o Java.
- Nunca tocar na pasta do CurseForge.
- Não contar teste vazio ou ignorado como equivalência.
