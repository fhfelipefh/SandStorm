# Paridade Java x porte Horizon

Auditoria estática de 2026-12-22, por busca de identificadores, chaves de tradução, sons e métodos sobrescritos. Não é uma leitura classe por classe, e nada foi conferido no jogo.

Caminhos relativos a `src/main/java/com/fhfelipefh/sandstorm/` (cliente: `src/client/java/.../sandstorm/`). Coluna API: "sim" indica que o porte já usa o recurso necessário; "não verificado" indica que a API não foi consultada.

## Corrigido nesta rodada

- `content/block/SeismicResonanceCatalystBlock.java:28`: o catalisador não fazia nada ao ser usado; agora invoca o Verme Ápice abaixo de y=0 ou avisa a profundidade.
- `content/block/FiberglassSlabBlock.java:16` e `FiberglassPaneBlock.java:16`: faltava a redução de dano de queda.
- `content/block/XenoGrassBlock.java:41`: faltava o drop extra de 1 a 2 sementes fora do criativo (a quantidade no porte segue o tempo do mundo).
- `content/item/ReprogrammerToolItem.java:83`, `entity/CyberHoundEntity.java:319`, `entity/CyberSteedEntity.java:551`, `item/NeuralOverrideLanceItem.java:56`: faltavam os avisos de "já domado", firewall da toupeira e "já sobrescrito".

## Lacunas abertas

| Java | O que falta | API |
|---|---|---|
| `content/technical/TechnicalSpecificationRegistry.java` e `client/tooltip/SandStormTechnicalTooltipHandler.java:25` | Ficha técnica no Shift (cerca de 100 chaves). Só a mochila de energia tem tooltip de item no porte. | Sim (`ItemPart::tooltip`); leitura do Shift não verificada |
| `content/item/*` (`appendHoverText`) | Linhas de descrição dos itens (`tooltip.sandstorm.*.desc*`). | Sim |
| `client/gui/*Screen.java` | Telas das máquinas usam texto fixo em português; en_us e es_es não são respeitados (quase todas as chaves `gui.sandstorm.*`). | Sim (o porte já traduz em algumas telas) |
| `content/entity/*Entity.java` (`getAmbientSound`, `getHurtSound`, `getDeathSound`; 21 classes) | Vozes dos mobs. Nenhum som de papagaio, phantom ou ravager no porte. | Sim (tocar som nos eventos e no tick); voz nativa não verificada |
| Registro de sons do mod | 18 sons nunca tocados: impressora 3D, dessalinizador, fabricador de nanitos, assembly bay, relé WPT, laser e camada do construtor, drone de carga, escavadeira, servos, abutre, lança de fibra, passo do Megazord, ataque do verme. | Sim |
| `content/block/DewCondenserBlock.java:90` | Encher garrafa ou balde clicando no condensador, e o aviso de vazio. | Sim (`use_item_on`) |
| `content/block/BuddingPiezoQuartzBlock.java:19` | Quartzo brotante não cresce. | Provável (`random_tick`); ticks aleatórios no bloco não verificados |
| `content/block/XenoGrassBlock.java:21` | Xeno grama não converte areia em terra nem se espalha. | Provável, mesma ressalva |
| `content/item/NeuralOverrideLanceItem.java:52` | Override é instantâneo; no Java exige segurar, com feixe, sino, desgaste e mensagem de sucesso. | Não verificado para entidade sob a mira |
| `content/entity/CyberSteedEntity.java:217,478,572,650,654` | Avisos de sem carga, melhoria instalada, exige override, melhorias desmontadas e sem melhorias. | Sim |
| `content/item/AdvancedRefractionLensItem.java:65` | Instalar a lente no traje usando o item com o peitoral vestido. | Sim |
| `content/item/SignalTrackerItem.java:95` | Aviso de alvo em outra dimensão. | Sim |
| `content/block/entity/QuantumSleeperPodBlockEntity.java:167,176` | Avisos de biomonitor estável e sem nutrientes ou energia. | Sim |
| `content/world/ShowcaseAutomation.java:600-930` e `content/world/ExhibitionGalleryManager.java:145` | Comandos de showcase, cinemática e galeria (`sandstorm_vault`, `sandstorm_cinematic`, `build_gallery` etc.). | Sim para comandos; câmera cinemática não verificada |
| `mixin/AbstractHorseMixin.java`, `mixin/WolfCompanionSafetyMixin.java` | Sem equivalente encontrado por nome (ajustes de cavalo; lobos não atacarem companheiros). Confirmar. | Não verificado |
| `client/mixin/ToastManagerMixin.java`, `TutorialMixin.java`, `ChatComponentAdaptiveMixin.java`, `HudAdaptiveTextMixin.java` | Sem equivalente encontrado por nome (supressão de toasts e tutorial; texto adaptativo). Confirmar. | Não verificado |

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
