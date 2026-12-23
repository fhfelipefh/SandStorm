# Paridade Java x porte Horizon

Auditoria estática de 2026-12-22, por busca de identificadores, chaves de tradução, sons e métodos sobrescritos. Não é uma leitura classe por classe, e nada foi conferido no jogo.

Caminhos relativos a `src/main/java/com/fhfelipefh/sandstorm/` (cliente: `src/client/java/.../sandstorm/`). Coluna API: "sim" indica que o porte já usa o recurso necessário; "não verificado" indica que a API não foi consultada.

## Corrigido na primeira rodada

- `content/block/SeismicResonanceCatalystBlock.java:28`: o catalisador não fazia nada ao ser usado; agora invoca o Verme Ápice abaixo de y=0 ou avisa a profundidade.
- `content/block/FiberglassSlabBlock.java:16` e `FiberglassPaneBlock.java:16`: faltava a redução de dano de queda.
- `content/block/XenoGrassBlock.java:41`: faltava o drop extra de 1 a 2 sementes fora do criativo (a quantidade no porte segue o tempo do mundo).
- `content/item/ReprogrammerToolItem.java:83`, `entity/CyberHoundEntity.java:319`, `entity/CyberSteedEntity.java:551`, `item/NeuralOverrideLanceItem.java:56`: faltavam os avisos de "já domado", firewall da toupeira e "já sobrescrito".

## Fechado na segunda rodada

Verificado só por `cargo test` e `cargo horizon-mod check`; nada foi conferido no jogo.

- Fichas técnicas no Shift e linhas de descrição dos itens (`src/tooltips.rs`; dados gerados do Java por `tools/horizon_sync.py`).
- HUD das máquinas, console de enxame, cápsula de sono e disk drive traduzidos em pt_br, en_us e es_es.
- Vozes dos mobs (`src/entity_voices.rs`). Os mobs ficam `silent` para calar a voz do modelo vanilla, o que também cala os passos vanilla.
- Sons do mod: ids de evento errados corrigidos (Verme, abutre, Megazord, escavadeira, lança, assembly bay) e sons que faltavam ligados.
- Condensador enche garrafa e balde; quartzo brotante cresce; xeno grama converte e se espalha.
- Lança neural exige segurar (`src/neural_lance.rs`). Começa pela interação com a entidade, então só dentro do alcance normal de interação (no Java, 6 blocos).
- Avisos do cavalo cibernético (melhoria instalada, desmontadas, sem melhorias), da cápsula quântica e do rastreador em outra dimensão; lente no traje vestido; queda dos cavalos vanilla; lobos não miram companheiros.

## Fechado na terceira rodada

Verificado só por `cargo test` e `cargo horizon-mod check`; nada foi conferido no jogo. As posições seguem o layout das telas do porte, não o do Java.

- Rótulos, medidores e tooltips do acumulador (com o botão de modo), trocador de calor, dessalinizador, incubadora (botões traduzidos), condensador e irrigação (`src/ui_labels.rs`).
- Datapad: cabeçalho, link orbital, nomes das abas e do capítulo, selos de estado, nota da missão e motivo do bloqueio no tooltip.
- Tooltip de módulos do traje, pelo pacote de HUD. Diferença: o Java lê tags no cliente e usa nomes (`chip.glider`, `chip.capacity`) que nada no porte grava; o porte mostra o que está de fato instalado (planador e expansor de capacidade).
- Aviso e som de "exige override" no cavalo cibernético não domado.
- Cavalos, lhamas e camelos: montar correndo; cavalos: passageiro recebe metade do dano de queda além da distância segura.

## Lacunas abertas

| Java | O que falta | Motivo |
|---|---|---|
| `content/world/ShowcaseAutomation.java` e `ExhibitionGalleryManager.java` | Comandos de showcase, cinemática e galeria. | Não portado: cerca de 7.000 linhas de demonstração, sem efeito na jogabilidade. A API registra comandos; câmera cinemática não verificada. |
| `client/gui/SurvivalDatapadScreen.java` | Aba VI (multiblocos) com ponder e holograma, botão de limpar holograma, dica `[R / ENTER / CLIQUE: RESGATAR]`. | São funções, não só rótulos: o porte não tem a projeção holográfica nem resgate por teclado, então a dica seria falsa. |
| `lang` | Linhas de tooltip de 5 chips e 4 comidas. | As chaves não existem nos arquivos de idioma do Java. |
| `content/entity/CyberSteedEntity.java` | Compartimento de carga e o aviso de sem módulo de carga (`cyber_steed_no_cargo`). | O Java avisa em `openCustomInventoryScreen` (tecla de inventário montado). O porte não tem o baú de carga, e a API não tem gancho de servidor para essa tecla em montaria que não é cavalo; exige um caminho próprio cliente-servidor junto com o baú. |
| `mixin/AbstractHorseMixin.java` | Agachado com item na mão que não é armadura, não abrir o inventário do cavalo. | O Java troca só o resultado de `isSecondaryUseActive` dentro do `mobInteract`. A API só permite substituir a interação inteira (`entity_interact`), o que perderia alimentar, selar e montar do vanilla. |
| `client/mixin/ToastManagerMixin.java`, `TutorialMixin.java`, `ChatComponentAdaptiveMixin.java`, `HudAdaptiveTextMixin.java` | Supressão de toasts e tutorial; texto adaptativo. | Não verificado. |

`entity.cargo_drone.flight` existe em `sounds.json`, mas o Java também nunca o toca.

As limitações já conhecidas estão em `RETOMADA.md` e não foram repetidas.

## Cobertura

Nenhum pacote foi conferido por completo.

Triagem automática parcial:

- `content/block`, `content/item`: métodos sobrescritos contra referências ao id no porte. Só os casos sem referência ou óbvios foram abertos; um id referenciado não prova que o comportamento é igual.
- `content/entity`: mensagens, sons e interações de reprogramador e lança. IA, atributos e combate não foram comparados.
- Transversal: chaves de tradução, sons, literais de comandos, lista de mixins.

Não conferidos:

- `component`, `config` (valores configuráveis), `content/automation`, `content/block/entity`, `content/command` (argumentos e efeitos), `content/survival`, `content/world` e demais pacotes de regras.
- Eventos do Fabric (ticks, dano, morte, sono, chunk, join), rede, menus, receitas, loot e worldgen.
- Cliente: renderizadores, modelos, HUD, partículas e mixins de câmera, névoa e lanterna.
