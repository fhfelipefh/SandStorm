# SandStorm no Horizon: estado em 2026-12-22

Branch `feat/horizon-compat`, na worktree `SandStorm-horizon`. Publicado no remoto, sem PR. O mod Java continua sendo a referência.

## Verificado no jogo

- `native-build` compila o mod contra o motor do Horizon e o jogo carrega.
- Num mundo do tipo **Sandstorm**, a nave é igual à do Java (4454 posições salvas, zero diferenças) e não há mobs dentro dela.
- O HUD de bateria e temperatura aparece.

Nada além disso foi testado no jogo. Em especial, o nascimento na cabine num mundo novo, depois das últimas correções, ainda não foi conferido.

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

1. Mundo novo: o jogador nasce dentro da cabine.
2. Modelos e texturas das entidades, inclusive escala e orientação.
3. Telas das máquinas, datapad, terminal quântico, cápsula e estação terrestre.
4. Máquinas produzem e a energia passa entre blocos.
5. Receitas sobrescritas, baús das estruturas, persistência após recarregar.
6. Armas, armadilhas, pistões, quests, clonagem e comandos.

## Lacunas conhecidas

- Sem telas próprias para radar, torreta, telescópio, tanque criogênico, ciborgues, lançador de massa, escudo cinético e terraformador.
- HUD sem Mugen, injetor e interferência magnética; sem partículas de tempestade; rótulos das telas fixos em inglês.
- Lanterna sem feixe real: dá visão noturna.
- Graviton sphere e assento da medbay sem renderização; laser do drone construtor, item do drone de carga e viseira dos ciborgues sem visual.
- Ciborgues sem ordem global do holo spire, emergência, refrigerante e integridade; golem sem tecla de recall.
- Comandos `debug setup|structure <instalação>`, `debug swarm` e a construção `armored_vault`.
- Escudo de plasma, rappel com harness e caixa bônus sem mundo com baú vanilla.
- Terreno aproximado: o Horizon não carrega o `noise_settings`.
- A areia não cai após edições em lote, porque não há atualização de vizinhos.

## A confirmar no Java

Turbina eólica, gerador térmico básico e manivela têm recepção máxima 0 e nunca armazenam energia. O porte repete o comportamento.

## Entrega

Testar no jogo, corrigir, um único push com CI verde e, só com aprovação, o PR.

## Regras

- `AGENTS.md` vale para o Java.
- Nunca tocar na pasta do CurseForge.
- Não contar teste vazio ou ignorado como equivalência.
