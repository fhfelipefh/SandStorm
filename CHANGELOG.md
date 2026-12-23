# Changelog - SandStorm

Todas as alterações notáveis no projeto **SandStorm** serão documentadas neste arquivo.

## [1.19.135] - 2026-12-23

### 🔧 Correções
* **Ferramentas vanilla**: desfeita a mudança da 1.19.134. Os padrões vanilla de espadas, picaretas, machados e enxadas voltam a ficar desativados, como planejado.

---

## [1.19.134] - 2026-12-23

### 🔧 Correções
* **Ferramentas vanilla**: espadas, picaretas, machados e enxadas voltam a usar a receita original do Minecraft. As substituições por Núcleo de Dados Ancestral tinham todas o mesmo ingrediente, então só uma podia ser fabricada.

---

## [1.19.133] - 2026-12-23

### 🔧 Correções
* **Geradores**: a turbina eólica de tempestade, o gerador térmico básico e o gerador de manivela voltam a acumular a energia que produzem.
* **Armadilhas finas**: armadilhas de piso baixas disparam ao contato de entidades.
* **Impressora 3D**: todas as receitas listadas podem ser produzidas, permitindo concluir as missões.
* **Dicas de itens**: 5 chips de traje e 4 alimentos espaciais agora têm descrição traduzida.
* **Drone de carga**: o som de voo passa a tocar.
* **Garrafas de água**: texturas próprias para água potável e salobra.

---

## [1.19.112] - 2026-11-17

### 🧭 Variações Direcionais e Orientação 3D de Blocos Decorativos e Industriais
* **Variações Horizontais (North, East, South, West)**:
  * `sandstone_workbench`: A bancada de trabalho de arenito agora se orienta automaticamente de frente para o jogador na colocação, alinhando suas ferramentas frontais e gavetas.
  * `tactical_radar_console` & `broken_radar_console`: Consoles de radar militares agora possuem rotação horizontal de 4 faces, permitindo compor pontes de comando e estações de monitoramento.
  * `military_munitions_crate` & `damaged_munitions_crate`: Caixotes de munição agora giram de acordo com o clique do jogador, alinhando-se a barricadas e arsenais.
  * `drone_dock` & `assembly_bay`: Plataformas de drones e baias de montagem agora possuem orientação frontal para docagem e lançamento.
  * `ancient_data_core` & `buried_tech_ruins`: Núcleos de dados ancestrais e ruínas tecnológicas agora se posicionam em qualquer face horizontal ao serem colocados.
  * `chiseled_cryo_insulation`: Bloco decorativo de isolamento criogênico esculpido com orientação horizontal para detalhes de arquitetura de alta tecnologia.
  * `cryo_revival_vat`: Tanque de reanimação criogênica agora se volta para o operador ao ser instalado.
  * `atmospheric_terraformer`: Terraformatador atmosférico agora rotaciona conforme a posição do jogador.
  * `synaptic_condenser` & `synaptic_repairer`: Condensador sináptico e reparador de chips agora possuem orientação frontal.
  * `xp_vacuum`: Aspirador quântico de XP agora orienta suas entradas e painéis na direção desejada.
* **Variações em Eixo 3D (X, Y, Z)**:
  * `radioactive_waste_barrel`: Barris de rejeitos radioativos agora utilizam o sistema `RotatedPillarBlock`, podendo ser empilhados na vertical ou deitados horizontalmente ao longo dos eixos X e Z.
  * `neural_overdrive_module`: Módulos de aceleração neural agora podem ser instalados verticalmente ou horizontalmente nas paredes de circuitos de controle.
  * `seismic_resonance_catalyst`: Catalisador de ressonância sísmica com rotação de pilar nos eixos X, Y e Z.
  * `wpc_planks`: Tábuas compostas de madeira-plástico (WPC) agora podem ser assentadas nos eixos X, Y ou Z, permitindo criar corredores com veios direcionais.
  * `lead_shielding_block`: Blocos de blindagem de chumbo agora possuem rotação de eixo para estruturação de vigas e barreiras antirradiação.

---

## [1.19.111] - 2026-11-17

### 🎯 Radar MK-II, Preservação de Companheiros, Bio-Armadura & Granada de PEM Automática
* **Radar MK-II com Waypoints Holográficos (30s)**:
  * Exibição de waypoints 3D temporários em vermelho no mundo na localização de anomalias detectadas durante 30 segundos após inspeção/clique na interface.
* **Traje Espacial Bio-Fundido & Inspeção de Módulos**:
  * Traje espacial com propriedade inquebrável nativa (`DataComponents.UNBREAKABLE`), eliminando redução visual de durabilidade e desgaste da armadura no HUD.
  * Tooltip com inspeção visual detalhada de todos os módulos de upgrade e chips bio-cibernéticos instalados ao passar o mouse.
* **Tolerância e Preservação de Companheiros (Cão e Cavalo)**:
  * Companheiros domesticados nunca atacam uns aos outros (imunidade mútua a fogo amigo).
  * Golpes acidentais com ferramentas de trabalho (picaretas, pás, machados, enxadas ou mãos) não provocam hostilidade nem causam dano entre pets domesticados.
* **Sistema Anti-Sufocamento de Cavalos**:
  * Cavalos detectados em sufocamento contínuo em dunas ou paredes teleportam deterministicamente para áreas abertas e seguras a cada segundo.
* **Navegação Segura em Penhascos para Lobos**:
  * Bloqueio de quedas de 3+ blocos na malha de nós de navegação dos lobos para prevenir saltos suicidas em despenhadeiros, aguardando o teletransporte vanilla.
* **Liberação de Ferramentas Vanilla**:
  * Removidos bloqueios forçados e mensagens intrusivas na tela ao minerar com ferramentas vanilla. Progressão orientada naturalmente pela superioridade do mod.
* **Granada de PEM Automática de Emergência**:
  * Adicionada a Granada de PEM de acionamento automático de emergência: se portada no inventário/hotbar, detona automaticamente ao receber dano de mob hostil, paralisando todas as entidades ao redor (10m) por 15s.

---

## [1.19.84] - 2026-11-02

### 🌐 Internacionalização Multilíngue Completa & UX de Missões
* **Localização Total (EN, PT, ES)**:
  * Mensagens de feedback da lanterna de capacete internacionalizadas (`[Flashlight] Mode: Low/Medium/High/Off`).
  * Telemetria e tooltips de rede WPT (`⚡ WPT Active/Online/Offline`, `Progress`, `Energy`) em telas de máquinas e geradores.
  * Painel de controle da Torreta Sônica Autônoma totalmente traduzido (Whitelist, Blacklist, Estratégias de Alvo).
* **Persistência de Sessão no Datapad**:
  * O Datapad agora retém o último capítulo/tier selecionado entre aberturas da interface (`lastSelectedChapter`), evitando resets para o capítulo 1.

---

## [1.19.83] - 2026-11-02

### 📦 Sincronização e Distribuição Remota
* **Incremento de Versão e Estabilidade**:
  * Build estável sincronizada com os repositórios remotos, CurseForge, Modrinth e GitHub Releases oficiais.
  * Validação física da integridade dos assets e arquitetura zero-warning.

---

## [1.19.82] - 2026-11-02

### 🌐 Internacionalização Completa de Máquinas, Display Holográfico & GitHub Releases com Jar
* **Tradução Dinâmica do Display Holográfico das Máquinas**:
  * O **Filtro Dessalinizador** agora exibe seu status operacional 3D no mundo traduzido dinamicamente de acordo com o idioma do jogador (`DESSALINIZANDO %s%%`, `SEM CARTUCHO`, `SAÍDA CHEIA`, `PRONTO (%sB)`, `SEM ÁGUA`), eliminando completamente textos fixos em inglês (`DESALING`, `NO CARTRIDGE`, etc.).
  * A **Impressora 3D** e o **Fabricador de Nanites** foram atualizados com o mesmo padrão (`IMPRIMINDO %s%%`, `CONCLUÍDO`, `EM ESPERA`, `SÍNTESE %s%%`, `PRONTO`, `ONLINE`).
* **Correções e Refinamentos de Idioma (PT-BR e ES-ES)**:
  * Botão de inspeção de multiblocos no PDA atualizado para `"Simular"` (em vez do termo em inglês `"Ponder"`).
  * Atualizada tradução da faca de sílica (`item.sandstorm.vibro_crysknife`) para `"Vibro-Crisaca"`.
* **Disponibilização Remota Direta via GitHub Releases**:
  * Adicionada geração automática de **GitHub Releases** com anexação direta do binário `.jar` (`build/libs/*-${MOD_VERSION}.jar`) a cada build de tag/push no workflow `publish-curseforge.yml`.
  * Isso garante acesso imediato e transparente para download direto pelo repositório remoto sem depender do tempo de moderação/revisão de arquivos do CurseForge.

---

## [1.19.81] - 2026-11-02

### ⚔️ Nova Armadilha Early Game: Espinhos de Fibra de Vidro (Fiberglass Spikes)
* **Defesa Prática e Acessível para o Início do Jogo**:
  * Adicionado o bloco de armadilha `sandstorm:fiberglass_spikes` (**Espinhos de Fibra de Vidro**).
  * Pode ser fabricado logo no early game utilizando fibra de vidro (`sandstorm:fiberglass`) combinada com cobre (`minecraft:copper_ingot`) ou ferro (`minecraft:iron_ingot`).
* **Mecânica de Entrapment e Dano Moderado**:
  * Inimigos e entidades hostis que pisam na armadilha ficam presos (`makeStuckInBlock` com fator `0.2`) e recebem lentidão (`SLOWNESS II`), sofrendo 2.0 pontos de dano perfurante por tick de impacto.
  * Jogadores agachados (Sneak / Shift) conseguem passar com total segurança sobre os espinhos sem sofrer dano e sem desgastar a armadilha, permitindo transitar pela base com facilidade.
* **Degradação e Durabilidade Balanceada**:
  * O bloco possui 5 estágios de desgaste (`wear` de 0 a 4). A cada dano efetivamente causado, a armadilha se desgasta.
  * Ao atingir o limite de dano (estágio 4), os espinhos se estilhaçam por completo (`GLASS_BREAK`) gerando partículas de quebra e liberando o espaço, impedindo armadilhas eternas ou "apelonas" no início da jornada.
* **Receitas, Modelagem e Texturas**:
  * Receitas formatadas para 3 fibras de vidro + 3 barras de cobre ou ferro -> 4 espinhos de fibra de vidro.
  * Textura 16x16 dedicada com grade metálica e agulhas translúcidas de sílica, modelo 3D com padrão de caltrops e tags de mineração com picareta.
* **Auditoria de Arquitetura**:
  * Criado `FiberglassSpikesArchitectureTest` e integrado ao `ItemGuiExhibitionArchitectureTest` e JEI.

---

## [1.19.80] - 2026-11-02

### 🤖 Androide Atirador: Jatos de Silício, Limite de 5 Tiros & Recarga por Sucção de Areia
* **Mecânica Baseada em Ciência (Sucessor do Esqueleto Vanilla)**:
  * O mob bípede atirador agora dispara **jatos pressurizados de silício/areia** coletados do ambiente ao invés de projéteis convencionais, acompanhados de partículas densas de poeira de areia e efeitos sonoros pneumáticos.
  * **Limite de Disparos (5 Tiros)**: O androide monitora cada tiro disparado (`DATA_SHOT_COUNT`). Ao atingir 5 disparos consecutivos, seu reservatório interno de silício se esgota, forçando uma recarga obrigatória.
* **Janela Tática de Recarga (Vulnerabilidade para o Jogador)**:
  * Ao esgotar a munição, o androide entra no estado de recarga (`DATA_RECHARGING`) durante **5 segundos (100 ticks)**.
  * Durante a recarga, o androide para completamente de andar e atacar, apontando a cabeça e braços para o solo enquanto suga partículas de areia do chão.
  * Essa janela de 5 segundos dá tempo perfeito para o jogador se aproximar e eliminá-lo em até 2 picaretadas de silício antes que ele possa recarregar.
* **Animações e Feedback Visual (`ScoutDroneModel`)**:
  * Adicionada animação procedural de recarga onde o androide inclina a cabeça e o canhão do braço em direção à areia com vibração mecânica de sucção.
* **Padronização de Nomenclatura e Identidade**:
  * Atualizada a tradução do mob para **Androide Atirador** (`pt_br`), **Marksman Android** (`en_us`) e **Androide Tirador** (`es_es`), eliminando qualquer confusão com drones aéreos.
* **Auditoria Permanente por Teste de Arquitetura**:
  * `DesertMobEcosystemArchitectureTest` atualizado para validar a regra dos 5 tiros (`MAX_SHOTS = 5`), a duração de recarga de 100 ticks (`RECHARGE_DURATION_TICKS = 100`) e a sincronização de recarga.

---

## [1.19.79] - 2026-11-02

### 🎯 Balanceamento Crítico de Drones Atiradores (`ScoutDroneEntity`) para o Early Game
* **Redução Drástica de Vida e Remoção de Armadura**:
  * Vida máxima (`Attributes.MAX_HEALTH`) reduzida de 18.0 para 6.0 (3 corações).
  * Armadura (`Attributes.ARMOR`) zerada de 4.0 para 0.0, garantindo que dano de picareta e armas iniciais não sofram atenuação de proteção.
  * Com essa alteração, um jogador equipado com uma Picareta de Silício (`Silicon Pickaxe`) derrota o drone atirador em no máximo duas picaretadas.
  * Resistência a repulsão (`Attributes.KNOCKBACK_RESISTANCE`) zerada (de 0.4 para 0.0), permitindo afastar o drone a cada acerto.
* **Nerf no Ataque à Distância e Perseguição**:
  * Dano do projétil/laser (`performRangedAttack`) reduzido de 4.5 para 1.5 por disparo, eliminando o efeito punitivo que eliminava o jogador em segundos sem armadura.
  * Intervalo entre disparos aumentado de 30-45 ticks (1.5-2.25s) para 50-75 ticks (2.5-3.75s).
  * Alcance máximo de disparo reduzido de 14 para 10 blocos e alcance de perseguição (`FOLLOW_RANGE`) reduzido de 64 para 20 blocos.
  * Velocidade de movimento reduzida de 0.28 para 0.22.
* **Raridade de Spawn & Exclusão em Cavernas (`DesertMobSpawnManager`)**:
  * Taxa de geração de drones atiradores na superfície reduzida para apenas 4% (antes 15%).
  * Drones atiradores não nascem no subsolo/cavernas (`isUnderground`), mantendo as expedições subterrâneas focadas em mineradores e autômatos terrestres.
* **Novo Teste de Arquitetura (`DesertMobEcosystemArchitectureTest`)**:
  * Adicionado teste automatizado `scoutDroneMustBeFragileAndRareForEarlyGameBalance` validando integridade de atributos de vida, armadura, dano e passagem de contexto subterrâneo.

---

## [1.19.78] - 2026-11-02

### 🤖 Correção Crítica do Sistema de Spawn de Mobs Artificiais no Early Game
* **Remoção da Trava Indevida de Safe Zone para Robôs & Androides (`DesertMobSpawnManager`)**:
  * Removida a verificação global de `isInsideSafeZone` que impedia o nascimento de autômatos, drones e cães cibernéticos em um raio de 96 blocos ao redor do spawn inicial (área onde o jogador estabelece sua base, forja circuitos e opera a impressora 3D).
  * A Safe Zone sísmica permanece restrita exclusivamente à contenção do Verme da Areia gigante (`SandwormEntity` e `DesertPredationHandler`), enquanto autômatos agora povoam normalmente os desertos adjacentes.
  * Mantida a blindagem contra spawns no interior do casco da nave acidentada (raio < 16 blocos de (0,0)), além de defesas do jogador com Escudo Cinético e Amortecimento Acústico.
* **Suporte Completo a Spawns Subterrâneos em Cavernas & Túneis de Mineração**:
  * O algoritmo agora detecta quando o jogador está minerando no subsolo e busca ativamente superfícies sólidas habitáveis em sua cota Y (ao invés de tentar gerar a 60 blocos acima na superfície).
  * Habilitado o spawn de autômatos no bioma `minecraft:sulfur_caves`, permitindo encontros com autômatos hostis ativos e drones durante expedições subterrâneas.
* **Auditoria Permanente por Teste de Arquitetura (`DesertMobEcosystemArchitectureTest`)**:
  * Adicionado teste automatizado garantindo que `DesertMobSpawnManager` nunca seja restringido pela zona segura do Verme da Areia e que suporte cavernas de enxofre.

---

## [1.19.77] - 2026-11-02

### 🔮 Hologramas Multibloco: Desativação Global, Icon Button Procedural & Limpeza de Quests
* **Desativação Completa e Acessível de Projeções Holográficas (`SurvivalDatapadScreen`, `DatapadClientHelper`)**:
  * Adicionado atalho in-world: agachar e clicar com o botão direito (`Shift + Botão Direito`) segurando o Datapad de Sobrevivência encerra e desativa imediatamente qualquer projeção holográfica ativa no mundo, emitindo som de desativação e notificação HUD.
  * Adicionado botão de desativação emergencial no cabeçalho do Datapad (`[ ✕ DESATIVAR HOLO ]`), visível e clicável em vermelho a partir de qualquer aba do Datapad enquanto houver projeção ativa.
  * O botão de projeção nas abas agora alterna o estado do holograma (liga se inativo, desliga se ativo).
* **Novo Icon Button Procedural de Holograma**:
  * Substituído o botão textual "HOLO" por um Icon Button vetorial procedural com emissor de projeção e cubo holográfico isométrico 3D, com scanline ciano quando ativo e tooltips descritivos no Datapad.
* **Desvinculação de Estruturas Multibloco de Máquinas Monobloco (`MultiblockRegistry`)**:
  * Removida a vinculação indevida de estruturas multibloco (ex: Cluster Quântico) na missão de máquinas monobloco como a "Impressora 3D" e "Receptor Solar WPT" nos capítulos I-V. As estruturas multibloco pertencem exclusivamente à Aba VI ("VI. Multiblocos").
* **Auditoria Contínua (`MultiblockHologramArchitectureTest`)**:
  * Expandido teste de arquitetura para validar a ausência de poluição de multiblocos em missões monobloco, presença dos botões de controle e integridade das chaves de tradução em pt_br, en_us e es_es.

---

## [1.19.76] - 2026-11-02

### 🛡️ Paridade Arquitetural entre Modo Sobrevivência e Modo Intenso (Hardcore)
* **Blindagem de Regras de Spawn e Perigos Ambientais (`HardcoreParityArchitectureTest`)**:
  * Formalizada e auditada por teste de arquitetura a paridade estrita entre os modos Survival e Intenso (Hardcore).
  * O algoritmo de geração natural de autômatos e androides fora da visão do jogador (`DesertMobSpawnManager`), a mecânica de predação por vermes gigantes (`DesertPredationHandler`) e os sistemas de clima tóxico e tempestades (`SandstormWeatherHandler`) são permanentemente blindados contra divergências ou penalidades assimétricas entre modos de jogo.
  * A única distinção entre Survival e Modo Intenso permanece rigorosamente a mecânica vanilla: morte definitiva e perda do mapa.

---

## [1.19.75] - 2026-11-02

### 💧 Depleção de Aquífero Salobro & Mineralização de Sal
* **Mecânica de Esgotamento Sustentável (`BrackishWaterBlock`)**:
  * Adicionada a propriedade `DRAINS` (0 a 6) ao bloco de Aquífero Salobro (`sandstorm:brackish_aquifer`).
  * Cada extração com garrafa de vidro consome a reserva subterrânea (capacidade de 3 a 6 utilizações calculada por coordenada).
  * Ao atingir a capacidade máxima, o aquífero mineraliza completamente: o bloco vira sal puro, dropa de 2 a 4 unidades de `sandstorm:mineral_salt` e se autodestrói sem necessidade de mineração.
* **Mapeamento de Variantes de Blockstate**:
  * Atualizado `brackish_aquifer.json` com suporte para todas as variantes de drenagem (`drains=0..6`).

### 📱 Correção de UI do Datapad de Sobrevivência (`SurvivalDatapadScreen`)
* **Eliminação de Sobreposição de Botões e Recompensas**:
  * Corrigida a colisão na aba de missões onde os botões `[Ponder]` e `[HOLO]` (em missões com estruturas multibloco associadas, como "Impressora 3D" e "Receptor Solar WPT") colidiam e cobriam a renderização da recompensa e da contagem de itens. O renderizador agora desloca a recompensa dinamicamente à esquerda dos botões holográficos.
* **Scissor Clipping e Bloqueio de Sangramento na Moldura**:
  * Implementado corte estrito por scissor (`enableScissor` / `disableScissor`) e filtros de renderização e clique (`questAreaTop` / `questAreaBottom`) tanto na aba de missões quanto na aba de multiblocos.
  * Cartões como "Radar Sísmico" não mais vazam para fora da borda ciano inferior do Datapad.
* **Barra de Rolagem Dinâmica**:
  * Adicionada renderização de barra de rolagem ciano em ambas as abas quando o conteúdo ultrapassa a área visível do Datapad.

---

## [1.19.74] - 2026-11-02

### 🚫 Supressão Estrita de Notificações Vanilla & Desativação do Tutorial
* **Bloqueio do Sistema de Tutorial Vanilla (`TutorialMixin`)**:
  * Interrompe e impede a execução do tutorial vanilla do Minecraft (`Tutorial.start()`, `Tutorial.tick()` e `Tutorial.setStep()`) em mundos e sessões do SandStorm.
  * Elimina definitivamente a notificação de coletar madeira ("Encontre uma árvore / Quebre para coletar madeira"), impossível de ser concluída no ecossistema desértico e que ficava presa na tela durante gravações de vídeo.
* **Filtro de Toasts Vanilla no HUD (`ToastManagerMixin`)**:
  * Intercepta `ToastManager.addToast()` e descarta automaticamente `TutorialToast`, `RecipeToast` (notificações de receitas desbloqueadas) e `AdvancementToast` em mundos do SandStorm.
* **Limpeza Ativa no Login e Sincronização de Traje (`SandStormClient` & `SandStormClientWorldHelper`)**:
  * Ao carregar ou entrar em qualquer mapa SandStorm/Showcase, limpa a fila e o cache ativo de toasts (`client.gui.toastManager().clear()`) e fixa `tutorialStep:none` nas opções do cliente.
* **Auditoria de Arquitetura**:
  * Adicionado teste de arquitetura dedicado `VanillaNotificationSuppressionArchitectureTest` garantindo a preservação permanente do bloqueio e ausência de regressões.

---

## [1.19.73] - 2026-11-01

### 🎯 Formalização da Especificação Oficial Minecraft 26.3 & Blindagem de Runtime
* **Alinhamento Rigoroso de Versão (`>=26.2 <=26.3` / Java 25)**:
  * Formalizada a declaração oficial no `fabric.mod.json` para Minecraft `26.3` e `Java 25`, impedindo que launchers legados (como 1.21.4) tentem carregar o bytecode desofuscado do 26.3 e causem `NoClassDefFoundError`.
  * Atualizado o `compatibilityLevel` dos Mixins para `JAVA_25`, refletindo a JVM oficial do Minecraft 26.3.
  * Bytecode do mod compilado com alvo estrito `release = 25` no `build.gradle`.
* **Documentação & Instruções de Instalação no CurseForge e README**:
  * Atualizado `CURSEFORGE_PROJECT.md` e `README.md` destacando com aviso em evidência o perfil necessário no launcher: **Minecraft 26.3**, **Fabric Loader 0.19.0+** e **Java 25**.
* **Proteção Automatizada de Arquitetura**:
  * Atualizado `CurseForgeAndRuntimeCompatibilityArchitectureTest` para auditar a integridade das declarações de versão 26.3 e Java 25.

---

## [1.19.72] - 2026-11-01

### 📡 Correção Crítica de Networking & Ponte de Compatibilidade Dupla (1.21.4 e 26.3)
* **Ponte Dinâmica de Registro de Payloads (`PayloadRegistryHelper`)**:
  * Resolvido crash de inicialização `NoSuchMethodError: PayloadTypeRegistry.clientboundPlay()` na abertura do jogo em clientes Minecraft 1.21.4 (onde o Fabric Networking API v1 4.x utiliza os métodos `playS2C` e `playC2S`).
  * Implementado `PayloadRegistryHelper` com resolução reflexiva resiliente que detecta e invoca dinamicamente `playS2C`/`playC2S` em ambientes 1.21.4 ou `clientboundPlay`/`serverboundPlay` em versões futuras (26.3).
* **Migração de Pacotes de Rede no `SandStormMod`**:
  * Migrados todos os 12 canais de pacotes (trajes, clima de tempestade de areia, missões, interferência magnética, pulso EMP, terminal e uplink) para o `PayloadRegistryHelper`.
* **Auditoria de Arquitetura**:
  * Adicionado teste em `CurseForgeAndRuntimeCompatibilityArchitectureTest` para prevenir chamadas diretas que quebrem a compatibilidade com a Fabric Networking API 1.21.4.

---

## [1.19.71] - 2026-11-01

### 🛡️ Correção Crítica de Bootstrap de Mixin & Blindagem Contra Falhas de Injeção
* **Remoção de Mixins Dummy do Template (`SandStormServerMixin` e `SandStormClientMixin`)**:
  * Eliminado `SandStormServerMixin`, que causava `InvalidInjectionException` fatal no bootstrap do Minecraft 1.21.4 ao tentar injetar no método inexistente `loadLevel` de `MinecraftServer`.
  * Eliminado `SandStormClientMixin` que também continha injeção dummy não funcional.
* **Tolerância e Resiliência de Injetores (`defaultRequire: 0`)**:
  * Configurado `"defaultRequire": 0` em `sandstorm.mixins.json` e `sandstorm.client.mixins.json` para evitar que qualquer discrepância de assinatura entre sub-versões cause aborto do processo do jogo.
* **Geração e Referência de Refmap Físico**:
  * Criado `sandstorm.refmap.json` e referenciado em todas as configurações de mixin para suprimir warnings e falhas de resolução de alvos em produção.
* **Garantia de Arquitetura Permanente**:
  * Atualizado `CurseForgeAndRuntimeCompatibilityArchitectureTest` para auditar a ausência definitiva dos mixins dummy e a presença do refmap e `defaultRequire: 0`.

---

## [1.19.70] - 2026-11-01

### 🔧 Correção Crítica de Compatibilidade de Mixin com Java 21
* **Ajuste de CompatibilityLevel do SpongePowered Mixin**:
  * Atualizado `compatibilityLevel` de `JAVA_25` para `JAVA_21` em `sandstorm.mixins.json` e `sandstorm.client.mixins.json`.
  * Elimina o erro de inicialização `IllegalArgumentException: The requested compatibility level JAVA_25 could not be set` no bootstrap do Fabric Loader em clientes com Java 21.

---

## [1.19.69] - 2026-11-01

### ☢️ Lançador de Mini Bombas Nucleares & Cadeia de Refino Radioativo
* **Compatibilidade Oficial com CurseForge, Minecraft 1.21.4 & Java 21**:
  * Resolvida incompatibilidade de dependência no `fabric.mod.json`: declarada compatibilidade ampla com Minecraft (`>=1.21.4 <=26.3`) e Java (`>=21`).
  * Bytecode do mod compilado com alvo estrito Java 21 (`it.options.release = 21`), permitindo execução transparente em clientes padrão do CurseForge sem exigir instalação manual de Java 25.
  * Compatibilidade retroativa do Fabric Loader expandida para `>=0.16.0`.
* **Lançador de Mini Bombas Nucleares (`mini_nuke_launcher`) & Mini Nuke (`mini_nuke`)**:
  * Arma de calibre pesado de endgame capaz de aniquilar chefes e alvos massivos com uma detonação nuclear devastadora.
  * Área de impacto radioativa persistente gerando radiação térmica e partículas cinemáticas de desintegração.
* **Cadeia de Refino Radioativo (Sem Atalhos)**:
  * Refino de lixo radioativo e tambores de resíduos das dungeons em Alto-Forno para obtenção de Concentrado de Urânio Bruto (`raw_uranium_concentrate`).
  * Processamento avançado em Pelotas de Urânio Enriquecido (`enriched_uranium_pellet`) e Núcleo de Fissão Subcrítica (`subcritical_fission_core`).
* **Escorpião Sísmico (`seismic_scorpion`) & Toxina Paralisante**:
  * Predador robótico/quitínico das dunas com ferrão sônico e carapaça pesada de quitina (`scorpion_chitin_plate`).
  * Drop do Ferrão Sísmico (`seismic_scorpion_stinger`) utilizado para sintetizar Dardos de Toxina Paralisante (`paralytic_toxin_dart`), capazes de imobilizar completamente Vermes de Areia (`sandworm`).
* **Correção Acústica e de Partículas nos Super Pistões**:
  * Eliminado falso positivo de destruição de bloco que gerava som e partículas de detrito no recolhimento dos pistões cinéticos e tectônicos.
* **Showcase Proving Ground Reformulado**:
  * Nuvens desligadas automaticamente em runtime no cliente e em `options.txt`.
  * Torre de rapel isolada em espaço aberto com poço vertical de 128 metros totalmente desobstruído.
  * Placas de identificação frente e verso em todos os pedestais de entidades e orientação frontal (SOUTH) das muralhas de espinhos.
  * Prevenção de despawn vanilla para entidades biomecânicas em qualquer dificuldade.

## [1.19.59] - 2026-10-30

### 👑 Androide Guardião & Reator de Singularidade Estelar
* **Androide Guardião (warden_android)**:
  * Adicionado chefe androide de alta complexidade com 500 HP, 20 de armadura, 12 de tenacidade e inteligência de combate avançada.
  * Habilidades de combate: Feixe Sônico perfurante (20 de dano com repulsão cinemática), Pisotão Sísmico em área (16 de dano, lançamento aéreo, Lentidão III e Fraqueza II), Pulso EMP drenador de exoesqueletos e modo Fúria dinâmico abaixo de 35% de vida com partículas de fogo das almas.
  * Recompensas únicas ao derrotar: 1 a 3 Estrelas do Nether garantidas, 1x Núcleo de Singularidade Guardiã (warden_singularity_core), 6 a 12 Compósitos de Titânio-Quitina, atuadores nano e placas de circuito.
* **Reator de Singularidade Estelar (stellar_singularity_reactor)**:
  * Gerador de energia de hiper-escala forjado com o Núcleo de Singularidade Guardiã do chefe.
  * Alimentado por Estrelas do Nether: consome 1 Estrela do Nether para produzir massivos 25.000 J/tick continuamente por 72.000 ticks (1 hora real de queima = 1,8 Bilhões de Joules por estrela!).
  * Capacidade interna de 100.000.000 Joules, transferência direta de 100.000 J/tick para máquinas adjacentes e transmissão global WPT de 10.000 J/tick cobrindo bases e trajes sem fio.
  * Interface gráfica procedimental com câmara de contenção estelar, indicador de queima e sincronização bitwise de 32 bits livre de overflow.
* **Galerias Dinâmicas Atualizadas**:
  * Adicionado o Androide Guardião na galeria isométrica 3D de entidades e o Reator de Singularidade Estelar na galeria de blocos do README.md.

## [1.19.58] - 2026-10-30

### 🧱 Galerias Isométricas 3D de Blocos, Armas & Correção do Verme da Areia
* **Correção Anatômica do Verme da Areia (`sandworm.png`)**:
  * Resolvido o colapso hierárquico de variáveis (`seg1`, `seg2`...) no parser do modelo (`SandwormModel.java`), restaurando a cadeia cinemática completa de 104 cubóides.
  * Aplicada postura de erupção sísmica em curva S inspirada em *Duna*, com o verme emergindo das areias com anéis de dentes e fauce circular abertos para a câmera, preenchendo o enquadramento isométrico.
* **Galeria Isométrica 3D de Novos Blocos & Maquinários (`tools/generate_block_gallery.py`)**:
  * Adicionada seção retrátil no `README.md` com 24 blocos e maquinários tecnológicos (Terraformador, Pilone de Defesa Acústica, Biorreator, Linha de Montagem, Controlador ME, Terminais Quânticos, Fabricador de Nanitas, etc.).
  * Renderização em projeção isométrica verdadeira com ângulo canônico de $30^\circ$ (topo em losango, faces laterais em paralelogramos e aresta vertical central), iluminação direcional e transparência alfa nativa.
* **Galeria Isométrica 3D de Arsenal Tático & Equipamentos (`tools/generate_weapon_gallery.py`)**:
  * Adicionada seção retrátil no `README.md` com 16 armas táticas, fuzis de plasma, canhões sônicos, facas vibro, granadas, radar de anomalias, traje espacial e munições.
  * Suporte híbrido a modelos geométricos 3D com elementos e texturas pixel-art de alta definição.
* **Orquestrador Unificado (`tools/generate_all_galleries.py`)**:
  * Script central que executa e sincroniza todas as galerias de entidades, blocos e armas de forma dinâmica e automatizada.

## [1.19.57] - 2026-10-30

### 👾 Galeria Isométrica 3D Dinâmica de Entidades & Auditoria Completa de Texturas
* **Galeria Isométrica 3D Retrátil no `README.md`**:
  * Adicionada a seção retrátil `<details>` com grade responsiva contendo fotos em alta resolução de todas as 26 entidades do mod (Titã Megazord, Presalonga, Garragélida, Falcão Cintilante, Pastador, Asa d'Água, Corcel Cibernético, Cão Cibernético, Drones, Ciborgues, etc.).
  * Pipeline automatizado em Python (`tools/generate_entity_gallery.py`) que analisa os modelos Java (`*Model.java`), computa as matrizes de transformação 3D ($4 \times 4$), projeta em perspectiva isométrica exata a $30^\circ$ com descarte Z-buffer e iluminação direcional idêntica à do Minecraft, exportando com canal alfa transparente nativo.
  * Atualização dinâmica e incremental do README a cada nova entidade adicionada ao mod.
* **Auditoria Abrangente de Texturas & Conformidade de Assets**:
  * Validação física e estrutural de 100% dos arquivos PNG de entidades, blocos, itens e armaduras com conformidade estrita de cabeçalho (`89 50 4E 47 0D 0A 1A 0A`).
  * Cobertura completa de testes de integridade (`AssetIntegrityTest`, `EntityTextureIntegrityArchitectureTest`, `TextureFlickeringPreventionArchitectureTest`, `JeiCompatibilityTest`).

## [1.19.56] - 2026-10-30

### 🛡️ Teste de Arquitetura de Integridade de Texturas de Entidades & Sincronização de Assets
* **Auditoria de Texturas de Entidades (`EntityTextureIntegrityArchitectureTest`)**:
  * Implementada suíte de testes de arquitetura que varre todos os renderizadores de clientes (`*Renderer.java`) e valida a existência física, legibilidade e formato dos arquivos PNG no disco e na saída de build.
  * Verificação estrita de assinatura de cabeçalho (`89 50 4E 47 0D 0A 1A 0A`), dimensões em potências de dois ($64\times 64$, $128\times 128$, $256\times 256$), paletas ricas com cores válidas (prevenção de texturas lisas/chapadas) e conformidade de variantes desativadas por PEM (`_deactivated.png`).
* **Sincronização de Recursos de Build**:
  * Garantia de sincronização completa de assets entre `src/main/resources` e `build/resources/main`, impedindo bloqueios de concorrência e falhas de carregamento em tempo de execução.

## [1.19.55] - 2026-10-30

### 🌀 Desembarque Seguro, Cooldown Anti-Bounce & Pareamento 1:1 de Portais
* **Eliminação de Loop Infinito de Teletransporte (Bouncing Loop)**:
  * Ao aterrissar em outra dimensão, o jogador agora desembarca de forma segura sobre a soleira de obsidiana da plataforma (`z + 1.5`), voltado para o portal, em vez de cair diretamente sobre a hitbox de acionamento do bloco.
  * Implementado cooldown interdimensional de trânsito de 5 segundos (`TRANSIT_COOLDOWN_TICKS = 100L`) tanto para o jogador (`PLAYER_COOLDOWNS`) quanto para o bloco de chegada (`destBe.cooldown`), evitando ricochete imediato de volta à dimensão de origem.
* **Pareamento 1:1 Determinístico e Busca de Proximidade**:
  * O Portal Subespacial agora armazena e persiste em NBT a coordenada exata do portal pareado (`linkedGatewayPos`).
  * Na ausência de link prévio, realiza varredura volumétrica tridimensional por portais existentes nas proximidades antes de gerar novas plataformas, eliminando duplicatas e desvios de coordenadas decorrentes da conversão 8:1 do Nether.

## [1.19.54] - 2026-10-30

### 🌋 Absorção Geotérmica Ambiental no Nether & Prevenção de Soft-Lock Subespacial
* **Termo-Recarga Ambiental no Nether (Geothermal Trickle Charge)**:
  * O Portal Subespacial (`SubspaceGatewayBlockEntity`) agora absorve passivamente a radiação geotérmica extrema do Nether (+20 J/tick base), ampliada por proximidade a lagos de lava (+5 J/tick adicionais) e blocos de magma/fogo (+2 J/tick adicionais).
  * Um portal descarregado a 0 J atinge os 20.000 J necessários para o salto quântico de retorno em ~40 a 50 segundos sem necessidade de geradores ou rede WPT no Nether.
* **Cevamento Confiável da Plataforma de Destino**:
  * Ao cruzar as dimensões, o portal de desembarque (`ensureDestinationLandingGate`) agora é energizado automaticamente para no mínimo 20.000 J (`JUMP_COST`), garantindo que o explorador sempre tenha um retorno imediato disponível.
* **Combustíveis Térmicos & Nether de Emergência**:
  * O bloco aceita balde de lava via botão direito (concede 20.000 J instantâneos e devolve o balde vazio ao jogador), além de varas de blaze (5.000 J), blocos de magma/glowstone (4.000 J), cargas de fogo (3.000 J), pó de blaze (2.500 J), creme de magma (2.000 J) e carvão.
* **Telemetria e Partículas Procedurais**:
  * Adicionada animação cliente de chamas ambientais sendo absorvidas pela base do portal no Nether e telemetria clara no chat indicando a termo-carga ativa.
  * Implementado teste arquitetural `SubspacePortalGeothermalSafetyArchitectureTest` para blindar a regra de recarga geotérmica.

## [1.19.53] - 2026-10-30

### ⚙️ Correção Crítica de Retração dos Super Pistões Cinéticos
* **Prevenção de Destruição e Duplicação do Bloco Base**:
  * Ao desativar o sinal de redstone ou recolher a alavanca em pistões pesados (`HeavyKineticPistonBlock`), de meia-laje (`CompactSlabPistonBlock`) e tectônicos (`TectonicKineticPistonBlock`), a propriedade `EXTENDED` do bloco base agora é redefinida para `false` antes da remoção ou retração da cabeça (`PistonHead`).
  * Adicionada trava de segurança `!movedByPiston` em `affectNeighborsAfterRemoval` nas classes de cabeça de pistão (`HeavyKineticPistonHeadBlock`, `CompactSlabPistonHeadBlock`, `TectonicKineticPistonHeadBlock`), impedindo que a remoção procedimental da cabeça invoque destruição indevida da base com drop de itens duplicados.
* **Teste de Arquitetura de Integridade Cinética**:
  * Implementado `PistonRetractionSafetyArchitectureTest` para auditar estaticamente o fluxo de retração e a proteção contra duplicações em todas as variantes de pistão.

## [1.19.52] - 2026-10-30

### 🦌 Blindagem Horizon de Alta Fidelidade, Eliminação de Z-Fighting & PEM Universal
* **Reformulação Visual dos 5 Androides Horizon**:
  * Redesenhadas as texturas de `Grazer`, `Fanghorn`, `Frostclaw`, `Glinthawk` e `Waterwing` adotando a paleta de 15 tons de titânio e aço ardósia, chanfros metálicos realistas, juntas de cobre e cilindros de combustível com emissão de luz.
  * Geometria dos chifres do Fanghorn desacoplada em planos distintos, eliminando totalmente o *flickering* (Z-fighting) entre base e riser.
  * O Glinthawk agora posiciona-se e persiste perfeitamente sobre o pedestal de exibição do Showcase sem risco de despawn por dificuldade ou distância.
* **Física Eletromagnética Universal (PEM)**:
  * Todos os robôs e androides (`DeactivatableAndroid`), incluindo espécimes pacíficos e montarias, são paralisados por disparos do Rifle PEM, desligando temporariamente sua IA e sistemas de navegação por 10 segundos.
* **Empuxo Confiável dos Super Pistões**:
  * Pistões cinéticos de meia-laje, pesados e tectônicos acionam empuxo e retração com sinal de redstone direto sem exigir pré-carga elétrica.
  * Ancorado suporte estrutural sob a alavanca de controle no cofre do Showcase, eliminando alavancas suspensas no ar.

## [1.19.51] - 2026-10-30

### 🧱 Inventário 3D e Campo de Pistões Energizado
* Aplicada transformação 3D de GUI a todos os 154 modelos de item que representam blocos, evitando ícones parciais no inventário.
* Adicionada validação automática para impedir que novos blocos sejam exibidos sem rotação e escala de GUI.
* As seis pistas de super pistões agora usam alavancas com linha de redstone conectada para testes de extensão e retração.

## [1.19.50] - 2026-10-30

### ❄️ Correção de Geometria dos Androides Apex
* Corrigidas as caixas físicas do Guardião Criogênico, Grazer, Fanghorn, Glinthawk e Waterwing para coincidirem com a geometria renderizada.
* O Guardião Criogênico deixou de ocupar uma colisão invisível muito acima do seu corpo, restaurando seleção, combate e navegação coerentes.
* Adicionada regressão automatizada para manter as dimensões físicas sincronizadas com os cinco modelos.

## [1.19.49] - 2026-10-30

### 🧭 Reconstrução do Showcase com Isolamento Espacial
* Realocadas as atrações que compartilhavam blocos e adicionada validação geométrica contra sobreposições.
* Recriado o mundo `SandStorm_Showcase` a partir de chunks limpos.

## [1.19.36] - 2026-10-29

### 🌐 Reestruturação Espacial das 4 Grandes Avenidas do Showcase, Terminal de Trânsito Rápido & Renderização Sólida do Caixote
* **Expansão Espacial & Fim da Superlotação no Proving Ground (`SandStorm_Showcase`)**:
  * **Grandes Avenidas Cardeais Dedicadas**:
    * **Avenida Oeste (Indústria & Mobilidade)**: Complexo de Carbono e Forjas expandido para 25x25 em `(-50, 160, 0)`, totalmente isolado da praça central e do tabuleiro de blocos; Circuito de testes Maglev expandido para 30x30 em `(-90, 160, 0)`, interligado por via expressa de 5 blocos de largura.
    * **Avenida Leste (Computação Quântica, Cofres & Órbita)**: Computador Quântico movido para `(50, 160, 0)` em plataforma 15x15; Câmara de Cofre Blindada isolada em `(50, 160, -45)`; Portal Subespacial em `(80, 160, -45)`; Base Espacial Orbital com canhão de massa em `(80, 160, 25)`.
    * **Avenida Norte (Defesa, Balística, Rapel & Ciborgues)**: Perímetro de Defesa e Balística com railgun em `(-45, 160, -50)`; Estação de Rapel e Abismo de 128 blocos ampliada para plataforma 15x15 em `(45, 160, -50)`; Complexo de Ciborgues e Doca de Drones movidos para o extremo norte em `z = -80..-115`.
    * **Avenida Sul (Galeria de Tecnologias, Domo & Biosferas)**: Tabuleiro de blocos do mod com espaçamento aumentado para 5 blocos (`spacing = 5`), corredores de circulação amplos e desimpedidos que desembocam no Domo de Megaestruturas e nas 7 Biosferas Planetárias Gigantes.
* **Isolamento Total do Sistema de Teleporte ("Afastar Tapetes")**:
  * **Terminal de Trânsito Rápido Noroeste**: todas as 16 placas de teleporte do showcase (8 setores cardeais/instalações de superfície e 6 megadungeons subterrâneas) foram reunidas em um pavilhão elevado de transporte rápido em `x = -15..-33, z = -14..-29`.
  * **Eliminação de Minas de Teleporte**: removidas todas as placas de pressão do piso que interceptavam o fluxo de caminhada e exploração do jogador pela praça central e corredores.
  * **Sensibilidade de Gatilho Aperfeiçoada**: raio horizontal de ativação reduzido para `<= 0.35` blocos (`distX`, `distZ`), exigindo pisada deliberada sobre o pedestal para evitar qualquer ativação acidental durante a caminhada.
* **Fim do Flickering e Limpeza Visual na Galeria de Blocos**:
  * **Renderização Opaque-Solid do Caixote de Arenito (`SandstoneCrateBlockEntityRenderer`)**: migrado o render type de `RenderTypes.entityCutoutCull` para `RenderTypes.entitySolid(TEXTURE)`, garantindo escrita estrita no buffer de profundidade (*depth buffer*) e teste Z opaco correto contra vidros e blocos translúcidos adjacentes.
  * **Remoção de Placas de Carvalho Conflitantes**: eliminadas placas de sinalização de carvalho na parede que causavam *z-fighting* e *clipping* através de modelos de blocos; toda identificação passa a ser realizada exclusivamente por hologramas tridimensionais nítidos.

## [1.19.35] - 2026-10-29

### 🧗 Refinamento do Sistema de Rapel, Modelo 3D da Turbina do Capturador & Correção de Z-Fighting no Caixote
* **Correção de Z-Fighting / Cintilação no Caixote de Arenito (`SandstoneCrateBlock`)**:
  * Substituído o render type em `SandstoneCrateBlockEntityRenderer` de `RenderTypes.entityCutout` para `RenderTypes.entityCutoutCull` com descarte de faces posteriores (*backface culling*).
  * Afastado o fecho/trinco frontal da tampa (`lock`) em `0.01f` em `SandstoneCrateModel`, eliminando sobreposição coplanar exata com a parede frontal do baú e erradicando qualquer *flickering* visual em qualquer ângulo de câmera.
* **Redesign Completo do Duto e Ventilador 3D do Capturador de Carbono Atmosférico**:
  * Textura superior (`atmospheric_carbon_extractor_top.png`) totalmente redesenhada: removida a hélice 2D pintada e substituída por uma abertura cilíndrica de sucção ("buraco") com chanfro metálico de admissão, gradiente radial escurecido e grade/malha metálica protetora no fundo da cavidade.
  * Criado o modelo 3D dedicado `AtmosphericCarbonExtractorFanModel`: rotor industrial com 6 pás aerodinâmicas inclinadas (*pitched blades*), cubo central e ogiva de rotação girando no interior do duto superior.
  * Renderizado em `AtmosphericCarbonExtractorBlockEntityRenderer` com velocidade de rotação dinâmica (suave em repouso e hiper-acelerada quando em processamento ou com tiragem por combustão).
* **Aprimoramento da Mecânica de Rapel & Correção Estrutural no Showcase**:
  * **Correção do Abismo e Passarela no Showcase**: corrigida a geração da passarela em `ShowcaseAutomation.java` que pavimentava pedras sobre o poço de descida; alinhados os guinchos e o poço de 128 blocos em queda livre para que as cordas desçam sem obstrução até o piso de amortecimento sísmico.
  * **Auto-Captura Inteligente e Não-Invasiva**: restrita a captura automática exclusivamente a jogadores em queda livre (`!player.onGround() && player.fallDistance > 0.5f`), impedindo que o arnês capture jogadores caminhando normalmente no chão da plataforma.
  * **Propulsão Motorizada com Sprint**: segurar `Ctrl` (corrida) durante a subida ou descida aciona o impulso de alta rotação (+75% de velocidade).
  * **Desengate Suave no Solo**: ao atingir o fundo do abismo ou tocar o chão com `S`, o jogador desce suavemente do arnês.
  * **Recolhimento à Distância na Base**: Shift + Botão Direito em qualquer bloco da corda inicia o recolhimento automático do guincho até a base.
  * **Hologramas de Orientação Atualizados**: comandos de operação exibidos com precisão na estação de testes.

## [1.19.34] - 2026-10-29

### ⚡ Complexo de Carbono & Indução Térmica no Showcase & Comandos Dedicados
* **Estação Interativa Completa no Proving Ground (`SandStorm_Showcase`)**:
  * Adicionado o **Complexo de Carbono & Indução Térmica** em `center.offset(-18, 0, 0)` com 5 setups funcionais demonstrando todas as novas tecnologias:
    * **Setup 1 (Fornalha a Arco Elétrico)**: energizada via Acumulador de Estado Sólido e WPT, fundindo silício bruto em wafers de silício com efeito de indução térmica.
    * **Setup 2 (Capturador de Carbono em Modo Carvão)**: operando sob céu aberto, demonstrando a conversão de $CO_2$ atmosférico em carbono sólido/carvão.
    * **Setup 3 (Síntese Epitaxial CVD de Diamante)**: com semente natural de diamante no substrato e feixe de plasma ativo gerando novos diamantes.
    * **Setup 4 (Tiragem Térmica por Combustão)**: Capturador de Carbono adjacente a chamas de Netherrack com boost de velocidade (+200%) demonstrado na prática.
    * **Setup 5 (Logística & Deserto Primário)**: Fornalha Solar de Arenito e Caixote de Arenito com tampa procedural 3D articulada e 54 slots de inventário.
  * **Passarela e Acesso**: passarela envidraçada ligando a Praça Central ao Complexo Oeste, com placas de teleporte bidirecionais e holográficas.
  * **Baús de Suprimento Atualizados**:
    * Novo Baú na Praça Central (`chestPos3`) abastecido com todos os itens, máquinas e materiais recentes (`ATMOSPHERIC_CARBON_EXTRACTOR`, `ELECTRIC_ARC_FURNACE`, `SANDSTONE_CRATE`, `SANDSTONE_FURNACE`, `SYNAPTIC_CARTRIDGE`, `SIGNAL_TRACKER`, `MOLECULAR_CARGO_CAPSULE`, silício, carvão e diamantes).
    * Baú de Suprimento dedicado instalado no próprio Complexo.
* **Comandos Dedicados de Demonstração e Debug**:
  * Comandos de rota: `/sandstorm carbon`, `/sandstorm extractor`, `/sandstorm furnace`, `/sandstorm induction`.
  * Comandos de debug: `/sandstorm_debug carbon`, `/sandstorm_debug extractor`, `/sandstorm_debug furnace`, `/sandstorm_debug induction`.
  * Comandos diretos na raiz: `/sandstorm_carbon`, `/sandstorm_extractor`, `/sandstorm_furnace`.
  * Integração de autocompletação em `SandstormDebugCommand.FACILITIES` com `carbon_foundry`, `carbon`, `extractor` e `furnace`.
* **Auditoria de Arquitetura & Testes de Unidade**:
  * `ShowcaseComputerAndBlocksTest`: validação de nós de comando, explicações de blocos no showcase e cobertura total dos novos blocos no tabuleiro de exibição.

## [1.19.33] - 2026-10-28

### 🔥 Efeito Termodinâmico de Tiragem por Combustão no Capturador de Carbono
* **Aceleração por Combustão Térmica Externa**:
  * Implementação da mecânica de termodinâmica e concentração de $CO_2$: a presença de chamas vivas e fontes de combustão ao redor do Capturador de Carbono Atmosférico (`Blocks.FIRE`, netherrack em chamas, fogueiras acesas `Blocks.CAMPFIRE`, `Blocks.SOUL_FIRE`, `Blocks.LAVA`, `Blocks.MAGMA_BLOCK`) injeta calor e gás carbônico concentrado nas entradas da máquina.
  * **Escala de Eficiência e Velocidade**:
    * 0 chamas: velocidade base (1x).
    * 1 chama adjacente (ex: netherrack aceso): **+100% de velocidade (2x mais rápido)** — carvão em 30s, diamante em 2 min.
    * 2 chamas adjacentes: **+200% de velocidade (3x mais rápido)** — carvão em 20s, diamante em 80s.
    * 3 ou mais chamas adjacentes: **+300% de velocidade (4x mais rápido)** — carvão em 15s, diamante em 60s.
  * **Feedback Visual e Sensorial**:
    * Renderizador 3D: rotação da turbina acelerada dinamicamente proporcional à tiragem térmica com linhas de indução térmica radiante no piso.
    * Partículas: sucção ativa de pequenas chamas (`SMALL_FLAME`) e fumaça quente (`SMOKE`) para a câmara de eletrólise.
    * GUI & Tooltip: micro-ícone de chama pulsante na câmara e tooltip multinível com porcentagem de tiragem térmica ativa (`+100% Velocidade de Reação Térmica`).

## [1.19.32] - 2026-10-28

### 💎 Síntese Epitaxial CVD de Diamante & Upgrade do Capturador Atmosférico
* **Síntese de Diamantes por Deposição Química de Vapor (CVD)**:
  * Expansão da câmara de reação do Capturador de Carbono Atmosférico com slot dedicado para semente de cristalização (`minecraft:diamond`).
  * Requisito de substrato epitaxial natural fiel à vida real: o processo de deposição de carbono puro do plasma exige um diamante como semente/matriz de nucleação cristalina. A semente em si é preservada na matriz.
  * Curva de esforço termodinâmico e balanceamento industrial:
    * Modo Carvão (sem semente): 1.200 ticks (60s), 20 E/tick, totalizando 24.000 E por carvão.
    * Modo Diamante (com semente): 4.800 ticks (240s = 4 minutos), 35 E/tick, totalizando 168.000 E por diamante gerado.
  * Automação sided aprimorada com 3 slots dedicados: topo (semente / matriz de diamante), base (saída automatizada de carvão ou diamante), laterais (baterias e redstone).
  * Renderizador procedural 3D com feixe laser/plasma de deposição CVD ciano de alta voltagem e partículas de faíscas elétricas e brilho de diamante.
  * Integração ao catálogo visual de receitas in-game com preview animado da nucleação de cristais na GUI.

## [1.19.31] - 2026-10-28

### ⚡ Fornalha Elétrica de Indução & Captura Atmosférica de Carbono
* **Fornalha a Arco Elétrico (`electric_arc_furnace`)**:
  * Fornalha industrial de alta temperatura sem queima de carvão, alimentada pela rede elétrica sem fio de energia solar (WPT), geradores térmicos, acumuladores de estado sólido e baterias.
  * Consumo inteligente sob demanda: zero gasto de energia em modo de espera (`LIT = false`), acionando os enrolamentos de indução apenas na presença de itens para fundição.
  * Alta velocidade (80 ticks / 4s por item) com suporte completo a receitas de fundição vanilla (`SMELTING`) e alto-forno (`BLASTING`), viabilizando a obtenção de lâminas de silício a partir de silício bruto sem gastar combustível fóssil.
  * Renderizador 3D procedural com câmara de quartzo, item suspenso em levitação indutiva e arcos elétricos dinâmicos de alta voltagem.
* **Capturador de Carbono Atmosférico (`atmospheric_carbon_extractor`)**:
  * Sistema de Captura Direta de Ar (DAC) e eletrólise de carbonatos fundidos a quente ($CO_2 + \text{energia} \rightarrow C + O_2$).
  * Desbloqueio definitivo de progressão para seeds desérticas sem carvão ou biomassa, sintetizando carvão sólido (`minecraft:coal`) do ar.
  * Balanceamento industrial estrito anti-OP: taxa lenta e alta demanda termodinâmica de energia (1.200 ticks / 60s por unidade, 20 E/tick, totalizando 24.000 unidades de energia por carvão).
  * Requisito de desobstrução atmosférica superior com exaustão de plumas de oxigênio puro (`CLOUD`).
  * Renderizador 3D com rotor de turbina centrífuga animado em rotação contínua ($15^\circ/\text{tick}$) e núcleo de eletrólito fundido.
* **Cadeia de Insumos para Early-Game**:
  * Receitas acessíveis sem dependência circular de carvão ou silício (combinando cobre, arenito, sucata metálica, redstone e grades de ferro).

## [1.19.30] - 2026-10-28

### 🧪 Ecossistema Sináptico de XP Verde Vanilla & Renderizadores Procedurais
* Paleta líquida de XP padronizada com verde luminoso esmeralda vanilla (`#55FF20` / `#7CFC00`).
* Condensador sináptico, aspirador de XP, reparador molecular e módulo de sobremarcha neural.
* Renderizadores 3D procedurais e polimento de animações de caminhada (gait) para drones e cães cibernéticos.

## [1.19.29] - 2026-10-28

### 📡 Sistema de Telemetria e Rastreamento Tático & Caixote 3D Animado
* **Microtransponder Bio-Mecânico (`transponder_tag`)**:
  * Equivalente tecnológico da etiqueta vanilla, confeccionado com biopolímeros flexíveis e circuitos integrados.
  * Clique com botão direito em criatura viva (`LivingEntity`) para nomeá-la, travar persistência (`Mob.setPersistenceRequired()`) e registrar frequência na base persistente.
  * Shift + clique com botão direito em qualquer bloco para fixar uma baliza de telemetria estática persistente (ex: bases, caixotes, minas).
  * Operação 100% silenciosa sem sons ou ruídos emitidos.
* **Rastreador Tático de Sinais (`signal_tracker`)**:
  * Localizador omnidirecional de frequências de telemetria portátil.
  * Clique direito para alternar sequencialmente entre os transponders ativos sintonizados.
  * Telemetria na barra de ação (HUD Actionbar) com vetor direcional de mira relativo à visão do jogador (`⬆`, `↗`, `➡`, `↘`, `⬇`, `↙`, `⬅`, `↖`), distância em metros com gradação de cores (Verde, Ciano, Amarelo, Laranja e Vermelho), indicador de altitude (`▲`/`▼`) e detecção interdimensional.
  * Alcance dimensional global sem sobrecarga de processamento ou carregamento forçado de chunks, preservando TPS e memória.
* **Caixote de Arenito 3D Animado (`sandstone_crate`)**:
  * Modelo e renderizador 3D dedicado (`SandstoneCrateBlockEntityRenderer`, `SandstoneCrateModel`) com textura mapeada de 64x64.
  * Animação mecânica suave de rotação da tampa com controle de abertura/fechamento e sincronização com áudio de baú vanilla.

## [1.19.28] - 2026-10-28

### 🚀 Cápsula de Carga Molecular & Logística Portátil Anti-Nesting
* **Cápsula de Carga Molecular (`molecular_cargo_capsule`)**:
  * Alternativa avançada ao Shulker Box, permitindo carregar um inventário portátil de 27 slots no deserto sem depender de acesso ao End.
  * Abertura direta pela mão com clique direito integrando menu persistente via `DataComponents.CONTAINER`.
  * Regra inviolável de segurança anti-nesting: impede a inserção da cápsula dentro de Shulkers, Bundles ou de outras Cápsulas de Carga Molecular (`canFitInsideContainerItems() == false`), além de travar o slot ativo durante o uso.
  * Receita desafiadora combinando ligas de titânio-quitina, biopolímero flexível, caixote de arenito, carcaça de armazenamento, placa de circuito e vedação de pressão.

## [1.19.27] - 2026-10-28

### 📦 Armazenamento Early-Game, Tiers de Fornalha & Refinamento de Sobrevivência
* **Caixote de Arenito (`sandstone_crate`)**:
  * Recipiente de armazenamento acessível para early-game no ermo desértico (sem necessidade de madeira), com capacidade de 54 slots (3.456 itens) e drop seguro de conteúdo.
  * Texturas redesenhadas com cantoneiras de sucata metálica, tampa articulada e alças reforçadas de transporte.
* **Tiers Avançados de Fornalha**:
  * `insulated_furnace` (**Fornalha Isolada**): estrutura refratária envolta em manta acolchoada de lã de vidro (*fiberglass*) com cintas de bronze, queimando 2x mais itens por unidade de combustível; frente equipada com termômetro analógico e visor de inspeção.
  * `steel_furnace` (**Fornalha de Aço**): forno industrial blindado com parafusos estruturais, escotilha de detonação, trava mecânica de latão e manômetro; velocidade de fundição 2x mais rápida (100 ticks), 2x mais eficiência de combustível, resistência a explosões (1200) e partículas de chamas azuladas de plasma (`SOUL_FIRE_FLAME`) com estalos de alto-forno (`BLASTFURNACE_FIRE_CRACKLE`).
* **Qualidade de Vida no Early Game**:
  * Filtro dessalinizador (`desalination_filter`): receita flexibilizada para aceitar balde comum (`minecraft:bucket`) e qualquer arenito via tag `#c:sandstones`.
  * Aqüífero salobro (`brackish_aquifer`): mineração passa a dropar sal mineral (`mineral_salt`) com suporte a Fortuna.
  * Frascos de água: texturas de `brackish_water_bottle` e `potable_water_bottle` alinhadas à silhueta icônica vanilla com rolha e reflexos de vidro.
* **Rede Quântica de Armazenamento**:
  * Receitas data-driven integradas para cartuchos quânticos (1k a 64k), cabos, controlador e terminal de acesso.

## [1.19.26] - 2026-10-26

### 📡 Utilitários Táticos, Armadilhas de Teto & Emboscadas Holográficas
* **Novas Ferramentas e Dispositivos Táticos**:
  * `tactical_detonator` (**Detonador Remoto Tático**): dispositivo portátil que sintoniza e detona remotamente até 64 blocos de distância qualquer mina ou alçapão instalado.
  * `trap_disarmer_kit` (**Kit de Desarme Tático**): ferramenta essencial de campo para sobreviventes desativarem minas, tripwires e armadilhas inimigas sem detoná-las.
  * `mirage_hologram_trap` (**Mina de Camuflagem Holográfica**): gera uma projeção holográfica de androide em movimento que atrai a inteligência artificial dos mobs para longe.
  * `nanite_web_snare` (**Rede Aérea de Contenção Nanítica**): armadilha de teto que detecta alvos por baixo e dispara microcabos naníticos que suspendem e imobilizam a criatura no ar.
  * `neurotoxic_spikes` (**Esteira de Espinhos com Neurotoxina**): esteira com espinhos embebidos em toxinas desérticas que infligem dano perfurante, veneno contínuo e fraqueza.

## [1.19.25] - 2026-10-26

### 🛡️ Arsenal Tático de Defesa & Família de Armadilhas Mecânicas de Chão
* **Novas Armadilhas de Chão e Dispositivos Táticos**:
  * `collapsible_trapdoor` (**Alçapão Basculante Falso**): alçapão basculante nivelado com o solo que sobrescreve `isPathfindable(LAND) = true`, enganando a inteligência artificial dos mobs para que tratem a armadilha como piso sólido e caminhem sobre ela. Ao ser pisado, colapsa instantaneamente abrindo o vão sob a entidade, retornando à posição fechada após 2.5 segundos (50 ticks).
  * `kinetic_ejector_trap` (**Ejetor Cinético de Chão**): placa mecânica pneumática acionada por pistão sob pressão que projeta entidades a 14 blocos de altura com impulso vetorial, causando dano de impacto em tetos/paredes e recarregando em 3 segundos.
  * `thermal_vent_trap` (**Grelha Térmica de Vapor**): respiradouro geotérmico industrial com textura passiva e ativa em ponto de fusão; inflige dano por chão escaldante, incendeia alvos e aplica cegueira e lentidão a androides e jogadores.
  * `serrated_jaw_trap` (**Armadilha de Mandíbula Serrada**): clássica armadilha de dentes de aço móveis; tranca a vítima no local com lentidão severa até ser desarmada com Shift + botão direito ou picareta.
  * `piezo_shock_trap` (**Mina de Choque Piezoelétrica**): mina subterrânea de cristais piezoelétricos que descarrega arcos elétricos e raios em área ao detectar pressão.
* **Novos Projéteis Táticos Arremessáveis**:
  * `stun_grenade` (**Granada de Luz Fotônica**): clarão concussivo que cega jogadores e reseta o alvo de inteligência artificial de androides.
  * `smoke_grenade` (**Granada de Fumaça Aerossol**): dispersão de névoa volumétrica densa que quebra rastreamento visual.
* **Demonstração Interativa no Mapa de Showcase**:
  * Linha dedicada de testes de armadilhas táticas no Perímetro de Defesa (`ShowcaseAutomation`), com fosso de estacas sob o alçapão basculante, baú de suprimentos táticos e manequim especialista na Praça Central.

## [1.19.20] - 2026-10-15

### ❄️ Cofre Criogênico Subglacial (*Subglacial Cryo-Vault*) & Blocos Mecânicos
* **Nova Megadungeon Procedural Subterrânea Multi-Andar**:
  * Gerada nas profundezas congeladas do subsolo desértico (`Y = -48`), apresentando arquitetura hermética com isolamento térmico avançado (`CRYO_INSULATION`), câmaras de estase, compressores de nitrogênio e o cobiçado **Cofre Sub-Zero de Sementes** (*Sub-Zero Seed Vault*).
  * Iluminação 100% atmosférica orgânica por líquen luminoso (`GLOW_LICHEN`), sem uso de tochas ou lanternas convencionais.
* **Novos Blocos com Mecânicas Ativas**:
  * `cryo_sprayer` (**Pulverizador Criogênico**): mecanismo direcional acionado por redstone que projeta jatos de nitrogênio subzero; congela água em gelo compactado, resfria lava em obsidiana, apaga fogo, inflige dano por congelamento, aplica lentidão e acumula hipotermia extrema em entidades vivas.
  * `brittle_permafrost` (**Permafrost Quebradiço**): sedimento de gelo instável que suporta caminhada cuidadosa/agachada; corridas ou impactos pesados fraturam o bloco, quebrando-o em estilhaços sonoros e derrubando invasores em abismos de estacas pontiagudas.
  * `subglacial_ice_spike` (**Espinho de Gelo Subglacial**): estalagmites/estalactites congeladas que causam perfuração letal e hipotermia em qualquer criatura que cair ou pisar sobre elas.
  * `cryostasis_pod` (**Câmara de Estase Criogênica**): dispositivo de estase médica com BlockEntity integrada. Cura 1 HP a cada 10 ticks e expurga veneno/wither, acumulando risco de hipotermia se ocupada por mais de 100 ticks, além de ejeção emergencial via redstone.
  * `cryo_insulation` e `chiseled_cryo_insulation` (**Isolamento Criogênico**): blocos de contenção térmica de alta tecnologia para salas limpas e laboratórios criogênicos.
* **Comandos e Showcase Automation**:
  * Adicionados `/sandstorm build cryo_vault` e `/sandstorm_build_cryo_vault` para construção procedural instantânea.
  * Integração total na vitrine do Showcase (`ShowcaseAutomation`), com plataforma de fundação, teto reforçado e terminal com teleporte rápido na Praça Central.

## [1.19.15] - 2026-10-14

### 🔧 Correções Estruturais nas Dungeons Procedurais & Poços Verticais
* **Eliminação de Correntes Flutuantes (*Dangling Chains*)**:
  * Em `CargoHoistShaft`, as correntes do guincho agora são ancoradas diretamente em vigas de suporte e no motor de guincho industrial (`IRON_BLOCK` e `CHISELED_DEEPSLATE`) no teto da sala.
  * O teto no nível `ly = 5` permanece 100% sólido e fechado, prevenindo aberturas involuntárias para o vácuo ou céu. A corrente desce com carga suspensa (`RADIOACTIVE_WASTE_BARREL`) diretamente sobre o poço inferior.
* **Correção da Sobreposição de Grades de Ferro em Escadas (*Ladder / Iron Bars Overlap*)**:
  * O poço vertical do guincho agora possui um pilar estrutural dedicado de deepslate polido em `(2, ly, 1)`.
  * As escadas de mão (`LADDER`) são instaladas na face sul do pilar sem qualquer interferência de grades de ferro. O guarda-corpo perimétrico foi reajustado para manter a entrada da escada totalmente desobstruída e acessível.
* **Vedação e Blindagem de Tetos nas Megadungeons do Showcase**:
  * `StairwellUp` agora verifica se há pavimentos acima antes de abrir o teto; no pavimento superior (Floor 0), o teto permanece hermeticamente vedado e iluminado com luminária de redstone.
  * Adicionada a rotina `buildRoofCap` em `ShowcaseAutomation`, cobrindo as 4 megadungeons com laje espessa de contenção de concreto armado e concreto milenar.

## [1.19.14] - 2026-10-14

### 🛡️ Metalurgia Pesada, Concreto Armado & Blindagem Radiológica de Chumbo
* **Novos Blocos Ultra-Resistentes para Dungeons e Bunkers Subterrâneos**:
  * `reinforced_concrete` (**Concreto Armado**): concreto de alta densidade estrutural com armação interna de vergalhões de aço. Possui dureza 55.0 e resistência a explosões 1500.0 (superando a obsidiana vanilla!), exigindo picareta de diamante/netherite para extração e sendo imune a explosões convencionais de TNT e mísseis.
  * `weathered_reinforced_concrete` (**Concreto Armado Milenar**): variante envelhecida de concreto armado exposta a milênios de pressão tectônica e corrosão geológica, revelando fissuras e malha de aço oxidada. Dureza 50.0 e resistência 1200.0.
  * `lead_block` (**Bloco de Chumbo**): bloco maciço metálico de chumbo denso com acabamento bisotado e tom cinza-azulado característico.
  * `lead_shielding_block` (**Bloco de Blindagem de Chumbo**): placa reforçada de blindagem radiológica com rebites perimetrais e carcaça de contenção de radiação pesada, utilizada para isolar piscinas de combustível e depósitos de resíduos.
* **Novos Itens Metalúrgicos**:
  * `steel_rebar` (**Vergalhão de Aço**): barras caneladas de aço industrial para armação de estruturas e manufatura de concreto armado.
  * `lead_ingot` (**Lingote de Chumbo**): lingote de metal pesado denso para proteção radiológica e equipamentos de contenção.
  * `raw_lead` (**Chumbo Bruto**): fragmento de galena/minério bruto denso de chumbo encontrado em cofres de depósitos e estratos profundos.
* **Integração Arquitetônica nas Dungeons Procedurais**:
  * `BaseDungeonComponent`: o exoesqueleto estrutural dos complexos agora intercala Concreto Armado e Concreto Armado Milenar em tetos e paredes de contenção.
  * `MillennialRepositoryCatalog`: as piscinas de combustível irradiado (`SpentFuelPoolVault`) e áreas de descarte (`CorrodedWasteDepot`) possuem perímetros blindados com Bloco de Chumbo e Blindagem de Chumbo. Baús de espólio agora contêm Vergalhões de Aço, Lingotes de Chumbo e Chumbo Bruto.
  * `AncientBunkerCatalog`: câmaras de armazenamento de resíduos ganham contenção de blindagem de chumbo e espólio metalúrgico reforçado.
* **Rede Subterrânea do Showcase (`ShowcaseAutomation`)**:
  * O subsolo sob a exibição de blocos foi preenchido com 4 megadungeons colossais (693 salas no total), passarelas de vidro fúlgurita com vista para o abismo, tubos de descida com escadas e teleportadores rápidos.

### ☢️ Depósito Geológico Profundo Multi-Andar & Barris Radioativos Milenares
* **Dungeon Procedural Multi-Andar (`MillennialRepositoryDungeon` / `MillennialRepositoryCatalog`)**:
  * Implementação de gerador procedural de megadungeons verticais com $N$ andares (2 a 6 andares, padrão de 3 andares e salas $7 \times 7$).
  * Inspirado em depósitos geológicos de lixo nuclear milenares (Onkalo/WIPP) abandonados nas profundezas do deserto sob o deepslate.
  * Conexão física garantida entre pavimentos vizinhos via alinhamento exato de coordenadas $(X, Z)$ entre âncoras verticais:
    * `StairwellDown`: escadaria helicoidal em espiral ao redor de pilar central que desce 8 blocos até o piso inferior.
    * `StairwellUp`: poço receptor de escada helicoidal conectando ao nível superior.
    * `CargoHoistShaft`: poço vertical de montacargas de carga ($3 \times 3$) com correntes de ferro (`IRON_CHAIN`), escadas de serviço e grades de contenção perimetrais.
    * `SpentFuelPoolVault`: câmara de contenção primária no andar mais profundo contendo piscina de lodo radioativo, resíduos milenares e cofre com Núcleo de Dados Antigo e compósito de titânio.
    * `SurfaceAccessTerminal`: antecâmara de despressurização e acesso de superfície no topo do complexo.
* **Texturas de Barris Radioativos Envelhecidos e Corroídos**:
  * Renovação completa das texturas de `radioactive_waste_barrel` (`side`, `top`, `bottom`) para refletir milênios de exposição.
  * Adição de oxidação ferrosa realista, manchas de ferrugem, escorrimento químico e desgaste superficial com estêncil de perigo radioativo rasgado e desbotado pelo tempo.
* **Novos Comandos de Construção Rápida**:
  * `/sandstorm_build_multidungeon [andares] [largura] [profundidade] [pos]`: geração instantânea da megadungeon multi-andar com teleporte para a antecâmara do primeiro piso.
  * `/sandstorm_build_multi_floor_dungeon`: atalho direto configurável.
  * Integração de `multi_floor_dungeon` e `millennial_repository` no comando `/sandstorm build` e `/sandstorm structure`.
* **Geração Natural em Camadas Profundas (`ProceduralRuinsManager`)**:
  * Nova raridade `MULTIFLOOR_DUNGEON_RARITY = 220`, gerando complexos entre $Y = -28$ e $Y = -43$ na camada de deepslate.
  * Preservação integral da dungeon térrea pré-existente (`AncientBunkerComplexDungeon`, raridade 160).
  * Execução assíncrona por fila em `ServerTickEvents.END_SERVER_TICK` evitando deadlocks e travamento de threads.

## [1.19.13] - 2026-10-14

### 🔭 Observatório Astronômico & Varredura Procedural de Galáxias em Tempo Real
* **Interface Gráfica do Telescópio de Varredura Espectral (`spectral_survey_telescope`)**:
  * Substituição do envio de texto no chat por uma GUI imersiva com chassi de observatório em ciano (`230x208`) e visor astronômico de espaço profundo (`120x90`).
  * Varredura procedural simulada em tempo real com rotação contínua de campo estelar, cintilação e renderização vetorial de 5 corpos celestes:
    * **Galáxia de Andrômeda**: núcleo elíptico denso com braços espirais em rotação matemática contínua.
    * **Nebulosa do Caranguejo**: filamentos difusos, lóbulos de gás ionizado e pulso radiativo.
    * **Exoplaneta Kepler**: esfera planetária com sombreamento volumétrico e anéis orbitais elípticos inclinados.
    * **Pulsar de Cygnus**: estrela de nêutrons compacta com jatos relativísticos opostos e pulsação periódica.
    * **Corona Solar**: núcleo incandescente com proeminências magnéticas dinâmicas e flare solar.
  * **HUD de Observação Astronômica**:
    * Coordenadas equatoriais celestes dinâmicas (Ascensão Reta $\alpha$ e Declinação $\delta$) calculadas proceduralmente em função do alvo e tempo orbital.
    * Retículo de mira com cantoneiras, anel central de foco e escala métrica espacial.
  * **Sintonia de Filtros Espectrais**:
    * **Banda Óptica / Visível (`OPT`)**: mapeia estrelas visíveis e poeira reflexiva em tons de ciano e dourado.
    * **Banda Infravermelha Térmica (`INF`)**: revela calor latente de exoplanetas e protoestrelas em tons quentes e âmbar.
    * **Banda de Rádio & Raios-X (`RAD`)**: destaca radiações de alta energia de pulsares e remanescentes de supernova em magenta e verde néon.
  * **Sistemas do Bloco & Integração de Energia**:
    * Acumulador interno de 50.000 EU com recarga solar contínua sob o céu aberto (50 EU/tick) e medidor visual segmentado com percentual de carga.
    * Disparo manual de varredura profunda com consumo de 500 EU, avanço percentual e efeitos sonoros e visuais de partículas no mundo.
    * Radar orbital meteorológico acoplado detectando frentes de tempestade de areia e contagem regressiva para impactos no setor.
    * Slot de inserção para dados e documentos ópticos integrado ao inventário do jogador.

## [1.19.12] - 2026-10-14

### ☣️ Salas Radioativas, Perigos Químicos & Sentinelas Defeituosos
* **Líquido de Lixo Radioativo (`radioactive_sludge`)**:
  * Implementação completa de fluido customizado (`FlowingFluid` / `Source` / `Flowing`) e bloco de fluido (`RadioactiveSludgeBlock`).
  * Efeitos imediatos de dano mágico ao tocar ou submergir, aplicando Enjoo (`NAUSEA`), Lentidão (`SLOWNESS`) e Veneno (`POISON`).
  * Item de Balde de Lodo Radioativo (`radioactive_sludge_bucket`) integrado à aba criativa SandStorm e cadeias de renderização completas.
* **Barris de Resíduos Radioativos (`radioactive_waste_barrel`)**:
  * Bloco tecnológico de contenção industrial com BlockEntity ativa (`RadioactiveWasteBarrelBlockEntity`).
  * Emissão de radiação contínua em raio de 4 blocos com partículas de fumaça verde e efeito sonoro de vazamento, aplicando Decomposição (`WITHER`) e Enjoo (`NAUSEA`) a jogadores que permaneçam expostos na vizinhança.
  * Tag de mineração com picareta (`mineable/pickaxe`) e tabela de loot associada.
* **Sentinela Defeituoso (`defective_sentinel`)**:
  * Nova entidade hostil exclusiva de dungeons profundas e oficinas subterrâneas abandonadas.
  * Comportamento errático com espasmos visuais em alta frequência, faíscas elétricas constantes e descarga de choque em área (5 blocos) com desaceleração.
  * Ataque corpo a corpo eletrificado e autodestruição violenta por curto-circuito (explosão com faíscas ao morrer).
  * Renderizador customizado (`DefectiveSentinelRenderer`), modelo tridimensional (`DefectiveSentinelModel`) e ovo de spawn (`defective_sentinel_spawn_egg`).
* **Novas Variações Criativas de Salas WFC (`AncientBunkerCatalog`)**:
  * `SludgeCorridor` (`bunker_sludge_corridor`): canal central inundado de lodo radioativo com pedras de salto para parkour e barreiras de ferro laterais.
  * `WasteStorageDepot` (`bunker_waste_storage_depot`): depósito de barris de resíduos empilhados, poças de vazamento radioativo e baú de suprimentos com abertura voltada para o corredor.
  * `DefectiveSentinelWorkshop` (`bunker_sentinel_workshop`): oficina abandonada com sentinelas defeituosos patrulhando entre bancadas, peças de tecnologia enterrada e bigornas.
* **Geração Natural de Megadungeons em Grandes Profundidades**:
  * Integração ao `ProceduralRuinsManager` gerando complexos subterrâneos entre `Y = -52` e `Y = -20` na camada de deepslate.
  * Variação procedural de dimensões de grade (3x3 até 6x6, totalizando de 9 a 36 módulos conectados via WFC por dungeon).
  * Execução assíncrona desacoplada em fila `END_SERVER_TICK` prevenindo deadlocks no carregamento de chunks.
* **Teto Rígido de Densidade para Sentinelas por m²**:
  * Implementação de verificador de densidade volumétrica (`DENSITY_RADIUS_TIGHT = 8.0` máx 2, `DENSITY_RADIUS_WIDE = 16.0` máx 3) em `DefectiveSentinelEntity` e `ScrapSentinelEntity`.
  * Verificação preemptiva em `canSpawnInArea` e expurgo de segurança no tick (`enforceDensityCap`) para impedir acúmulo excessivo e quedas de FPS em qualquer hardware.
* **Correção da Porta de Liga Morfoenergética & Hologramas do Showcase**:
  * Registro de portas convertido para `DoubleHighBlockItem`, garantindo posicionamento atômico das metades inferior (`LOWER`) e superior (`UPPER`).
  * Posicionamento programático de ambas as metades da porta nos pedestais de `ShowcaseAutomation` e `ExhibitionGalleryManager`.
  * Elevação do texto dos hologramas de porta para `Y + 2.45` e `Y + 2.15`, posicionando-o limpo acima da porta de 2 blocos.
  * Hologramas convertidos com `setNoBasePlate(true)` e flag `CLIENT_FLAG_MARKER`, removendo contornos de hitbox, placa de chão e interferência na mira do jogador.
  * Testes de arquitetura dedicados `DoorBlockstateArchitectureTest` e `SentinelDensityArchitectureTest` para prevenir regressões.


## [1.19.11] - 2026-10-14

### 🏛️ Espaçamento Dinâmico no Showcase & Bunker Subterrâneo
* **Espaçamento Dinâmico do Complexo de Biosferas**:
  * Implementado cálculo procedural e dinâmico (`getBiosphereFrontZ()`) que afasta as 7 biosferas automaticamente com base na quantidade real de blocos e baús registrados no mod.
  * Resolução definitiva do conflito onde os domos (especialmente o Domo Xeno-Fúngico) cortavam pedestais de blocos e paredes do mostruário.
  * Abertura de corredor central desimpedido no mostruário de blocos (`X = -2..2`), posicionando colunas de pedestais organizadamente em ambos os lados (`X = -18..-6` e `X = 6..18`).
  * Deslocamento das alas de baús para os flancos externos (`X = -24` e `X = 24`), garantindo avenidas amplas de circulação.
  * Otimização da limpeza de área (`wipeBiospheresArea`) para operar estritamente na zona pós-mostruário, preservando todos os blocos expostos.
* **Geração e Comandos do Bunker Antigo**:
  * Adicionado suporte a posicionamento na localização do jogador (`@s`, entidade do jogador ou padrão sem argumentos).
  * Reposicionamento seguro na entrada do bunker `(0, 1, -4)` para prevenir sufocamento dentro do pedestal do Núcleo de Dados Antigo.
  * Registro de novos atalhos `/sandstorm_build_bunker` e `/sandstorm_build_ancient_bunker`.
* **Engine Procedural de Dungeons Modulares (WFC)**:
  * Criação do sistema modular de componentes com conectores (*sockets* direcionais: `WALL`, `CORRIDOR`, `DOOR`, `SOLID`) e álgebra de rotações discretas 2D/3D.
  * Implementação do algoritmo Wave Function Collapse (`WaveFunctionCollapseSolver`) com heurística de menor entropia, propagação de restrições em cascata (AC-3), suporte a âncoras fixas e salas únicas.
  * Catálogo de 10 módulos subterrâneos (`AncientBunkerCatalog`): câmara de entrada, corredores retos, esquinas em L, entroncamentos em T, encruzilhadas 4-way, becos com baús, cofre do Núcleo de Dados, sala de acumuladores de energia, arquivo de servidores técnicos e rocha sólida de preenchimento.
  * Passagem de acabamento estético (`AncientBunkerClutterPass`) com desgaste de tijolos rachados, teias de aranha e cristais de quartzo piezoelétrico.
* **Correção Visual da Porta de Liga Morfogenética (`morphing_alloy_door`)**:
  * Implementação dos 8 modelos canônicos do sistema de portas do Minecraft 1.21.4 (`bottom_left`, `bottom_left_open`, `bottom_right`, `bottom_right_open`, `top_left`, `top_left_open`, `top_right`, `top_right_open`).
  * Reestruturação completa do blockstate com as 32 combinações de rotação Y e modelos correspondentes ao padrão do `iron_door` vanilla, eliminando a discrepância ortogonal de 90° onde o modelo 3D ficava desconectado da hitbox/bounding box do bloco.
  * Criação do teste de arquitetura dedicado `DoorBlockstateArchitectureTest` para prevenir regressões nos estados e modelos de portas.
* **Ativação e Iluminação das Lâmpadas de Redstone nas Dungeons**:
  * Correção do estado de inicialização das lâmpadas de redstone (`Blocks.REDSTONE_LAMP`), que anteriormente permaneciam apagadas (`lit=false`) por serem instanciadas com flag 2 sem notificação de vizinhos (`UPDATE_NEIGHBORS`).
  * Atualização de `AncientBunkerCatalog` e `AncientBunkerGenerator` para definir `BlockStateProperties.LIT = true` e aplicar flag 3 (`Block.UPDATE_ALL`) no bloco de redstone e lâmpada, garantindo propagação imediata de sinal e emissão de luz nível 15 através dos claraboias de vidro fulgurito.
  * Criação do teste de arquitetura `AncientBunkerLightingArchitectureTest` para auditar e garantir a ativação correta de fontes de redstone e iluminação.
* **Orientação Automática de Baús em Dungeons e Estruturas**:
  * Adicionado algoritmo de rotação direcional em `DungeonRotation.rotateDirection(Direction)` e detecção de face desimpedida (`determineOpenFacing`) em `BaseDungeonComponent`.
  * Todos os baús em salas de dungeon (`AncientBunkerCatalog.DeadEnd`, `AncientBunkerGenerator`, `AbandonedOutpostGenerator` e comandos de laboratórios/bunkers) agora orientam seu fecho frontal (`ChestBlock.FACING`) em direção ao interior e às entradas das salas, nunca virados de costas para o jogador ou contra paredes sólidas.
  * Criado o teste unitário e de arquitetura `DungeonChestOrientationTest` para auditar a rotação das faces e validar a ausência de baús desorientados.
* **Componente de Estrutura NBT (`NbtDungeonComponent`) e Comandos de Megadungeon**:
  * Integração nativa com templates `.nbt` do Minecraft (`StructureTemplateManager`) mapeando rotações discretas (`Rotation.NONE`, `CLOCKWISE_90`, `CLOCKWISE_180`, `COUNTERCLOCKWISE_90`) com fallback procedural.
  * Expansão dos comandos `/sandstorm_build_dungeon` e `/sandstorm build procedural_dungeon` para suportar dimensões customizadas de grade (ex.: 5x5 = 25 salas, 7x7 = 49 salas).

---

## [1.14.0] - 2026-10-07

### 🌿 Showcase de Biosferas Expandidas
* Adicionada uma segunda ala com biosferas temperada, florestal e tropical.
* Cada domo recebe pisos, água, vegetação e fauna próprios.
* A vegetação do showcase valida o bloco de suporte antes de ser colocada.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/)
e este projeto adere ao [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [1.10.2] - 2026-10-06

### 🔧 Correção de Ancoragem das Articulações & Emissão de Luz dos Golens Cibernéticos
* **Ancoragem Geométrica das Articulações Incandescentes**:
  * Implementação de `CyberneticGolemHeatLayer` como camada dedicada `RenderLayer` renderizada dentro da matriz de transformações ativa dos membros do modelo.
  * Remoção do envio manual posterior a `super.submit()` que causava a renderização flutuante e deslocada do corpo do mob no espaço global.
  * Regeneração com precisão matemática das coordenadas UV de `cybernetic_golem_heat_glow.png` nos limites exatos dos cotovelos, joelhos, peito e olhos da malha 128x128.
* **Origem Confinada de Faíscas & Emissão de Luz Ambiente**:
  * As partículas elétricas de overdrive (`ELECTRIC_SPARK`) agora têm emissão estritamente restrita aos pontos de junta articular no chassi físico dos golens (raio curto de 0.35 a 0.5 blocos e velocidade nula), eliminando faíscas espalhadas no chão ou no ar vazio.
  * Os golens cibernéticos em modo Overdrive ou aquecidos passam a emitir nível de luz em bloco 9 (`getBlockLightLevel`) na renderização e ambiente.
* **Auditoria Contínua com Testes de Arquitetura**:
  * Expandido `CyberneticGolemVisualIntegrityArchitectureTest` para auditar a existência de `CyberneticGolemHeatLayer`, seu registro no renderer, a sobreposição de `getBlockLightLevel` e o confinamento das partículas aos pontos de articulação.

---

## [1.10.1] - 2026-10-06

### 🚀 Flag de Boost Permanente nos Comandos & Testes de Arquitetura de Texturas
* **Flag de Overdrive Permanente nos Comandos de Debug**:
  * Adicionado suporte ao argumento booleano `permanentBoost` nos comandos `/sandstorm golem <tier> [permanentBoost]` e `/sandstorm_golem <tier> [permanentBoost]`.
  * Novos atalhos no auto-completar: `/sandstorm golem all_boost` e `/sandstorm golem all_overdrive`, além de suporte ao comando `/sandstorm golem boost true` para ativar overdrive perpétuo nos golens próximos.
  * Suporte nativo em `CyberneticGolemEntity`: flag e persistência NBT `PermanentOverdrive`, mantendo partículas elétricas, propulsores e brilho emissivo do reator sem resfriamento.
* **Teste de Arquitetura Dedicado para Preservação Visual de Texturas**:
  * Criado `CyberneticGolemVisualIntegrityArchitectureTest` garantindo que nenhuma das 5 texturas metálicas (128x128), a camada de brilho térmico (`heat_glow.png`) e os blocos/itens da cabeça de autômato possam ser deletados, corrompidos ou terem resolução alterada em atualizações futuras.

---

## [1.10.0] - 2026-10-06

### 🤖 Chamado Remoto & Companheirismo Tático dos Golens Cibernéticos
* **Sistema de Chamado Remoto via Tecla (`V` remapeável)**:
  * Adicionada a tecla dedicada `key.sandstorm.call_golem` (padrão `V`, remapeável no menu de controles).
  * Envia pacote de rede C2S `CallGolemPayload` acionando o manipulador `CyberneticGolemRecallHandler`, que comanda todos os golens cibernéticos ativos do jogador carregados no mundo para se deslocarem até sua posição.
* **Navegação Inteligente e Distância de Respeito**:
  * Alcance de percepção e perseguição estendido para 128 blocos (`FOLLOW_RANGE = 128.0`).
  * Deslocamento estritamente terrestre e cinemático (sem teleporte mágico vanilla).
  * Distância de parada de 4.5 blocos e início de perseguição aos 6.5 blocos, garantindo que o golem nunca colida nem fique "em cima" do jogador.
  * Aumento dinâmico de velocidade de perseguição quando o jogador corre em arrancada (`sprint`).
  * Ativação automática de Overdrive com propulsores se estiver a mais de 20 blocos ou sob comando de recall remoto.
* **Defesa Proativa & Priorização de Androides**:
  * Goal `CyberneticDefendOwnerGoal` que detecta instantaneamente agressores ou alvos hostis mirando no jogador.
  * Prioridade absoluta de retaliação e ativação imediata de Overdrive ao combater Androides.
* **Postura Tática e Animação Correta das Armas**:
  * Rifles e canhões (`PlasmaRifleItem`, `SonicCannonItem`, `HeavyPlasmaCannonItem` e `EmpBlasterItem`) agora utilizam `ItemUseAnimation.CROSSBOW`, corrigindo a pose errônea de ferramenta/picareta.
  * Transformações de modelo (`display`) em 3ª pessoa (`thirdperson_righthand`) e 1ª pessoa (`firstperson_righthand`) alinhadas horizontalmente para a frente como armas de fogo reais.

---

## [1.9.0] - 2026-10-06

### 🎨 Correção Visual Crítica & Texturização de Alta Fidelidade dos Golens Cibernéticos
* **Correção Estrutural do Modelo (`CyberneticGolemModel`)**:
  * Correção da hierarquia de partes corporais: a cabeça (`head`), braços (`right_arm`, `left_arm`) e tronco (`body`) foram reestruturados como filhos diretos da raiz (`root`), corrigindo o bug visual crítico em que a cabeça flutuava desacoplada no ar e os braços se projetavam acima dos ombros.
  * Alinhamento estrito com a anatomia e poses padrão do Iron Golem do Minecraft 1.21.4, preservando inclinações de arrancada em Overdrive e oscilações táteis.
* **Texturização Profissional Completa de Todos os Metais (128x128)**:
  * Mapeamento UV preciso sem sobreposições de coordenadas para as 5 variantes metálicas e a camada emissiva:
    * **Cobre (Copper)**: Blindagem cobreada industrial com pátina de oxidação verdigris/ciano, tubulações de latão e reator de plasma esmeralda.
    * **Ferro (Iron)**: Aço escovado e titânio balístico com juntas em fibra de carbono escura e reator de arco ciano elétrico.
    * **Ouro (Gold)**: Proteção térmica aeroespacial com placas douradas espelhadas e núcleo de singularidade violeta/magenta.
    * **Netherita (Netherite)**: Chassi blindado de carbeto de tungstênio e netherita fosca com ranhuras térmicas em brasa carmesim.
    * **Compósito (Titanium-Chitin Composite)**: Carapaça biocibernética de quitina de vermes das dunas com iridescência e matriz iônica solar âmbar.
  * **Face de Abóbora Cibernética Integrada**: Todos os modelos agora ostentam a face estilizada da Cabeça de Autômato na fronte, com olhos angulares e boca dentada iluminada.
  * **Textura Emissiva de Sobreaquecimento (`cybernetic_golem_heat_glow.png`)**: Olhos, boca cibernética, reator frontal e propulsores traseiros e articulares brilham em alta intensidade no escuro durante o estado de Overdrive.

---

## [1.8.0] - 2026-10-06

### ⚡ Armamento Tático de PEM & Paralisia em Massa de Androides
* **Emissor de Pulso Eletromagnético (EMP Blaster)**:
  * Novo armamento tático de alto risco e recompensa extrema (`EmpBlasterItem`), disparando uma onda expansiva de sobrecarga eletromagnética com raio de 48 blocos.
* **Sobrecarga e Paralisia Escalar em Massa**:
  * Neutraliza dezenas, centenas ou milhares de unidades cibernéticas e autômatos simultaneamente no raio de ação (`EmpParalysisHandler`).
  * Duração escalar proporcional à distância do epicentro: no limite do alcance (48 blocos), dura no mínimo 1 minuto (1200 ticks); a queima-roupa, atinge até 2 minutos (2400 ticks) de inabilitação completa.
  * Inibe locomoção, reseta alvos de IA, neutraliza pavios de autodestruição em autômatos abandonados e desativa arrancadas de golens, emitindo arcos elétricos contínuos e estalos de sobrecarga térmica.
* **Efeito Adverso Severo no Operador (Backlash)**:
  * Ao detonar o dispositivo, o jogador sofre imediatamente um contra-golpe eletromagnético por 7 segundos:
    * **Visão Reduzida**: Cegueira e escuridão intensas (`MobEffects.BLINDNESS` e `MobEffects.DARKNESS`).
    * **Ensurdecimento e Tinnitus**: Bloqueio total de sons ambientes e do mundo através de supressão seletiva de áudio no cliente (`EmpDeafenClientHandler`) acompanhado de zumbido agudo e estática magnética no visor HUD (`SurvivalHudOverlay`).
    * **Incapacidade de Correr**: Aplicação de Lentidão extrema nível V (`MobEffects.SLOWNESS`) e corte forçado de arrancada/sprint a cada tick.
* **Cadeia Completa de Assets e Receita Tecnológica**:
  * Textura detalhada 16x16 com bobinas condutoras e capacitores emissores ciano, modelos e definições JSON 1.21.4, receita de manufatura balanceada com placas estruturais, circuitos e nano-atuadores.

---

## [1.7.0] - 2026-10-06

### 🧭 Ecossistema Autônomo e Predação Dinâmica nas Dunas
* **Geração Inteligente Fora do Campo de Visão (Out-of-Sight Spawning)**:
  * Sistema de spawn procedural (`DesertMobSpawnManager`) no deserto do SandStorm que elimina o surgimento abrupto de mobs na visão direta do jogador.
  * Validação trigonométrica de cone de visão (`look.dot`) e traçado de raio (`ClipContext.Block.VISUAL`): autômatos surgem exclusivamente atrás de dunas, cristas de relevo ou fora do alcance periférico da câmera.
* **I.A. de Exploração e Varredura de Terreno (Desert Exploration Wander)**:
  * Implementação de `DesertExplorationWanderGoal` substituindo o passeio estático vanilla por navegação de longo alcance (24 a 48 blocos) através das dunas.
  * Rotina de inspeção e busca sensorial: autômatos pausam periodicamente em cumes de areia para escanear o horizonte com rotação de cabeça, inclinação ótica e faíscas cibernéticas, simulando procura ativa por sinais e recursos.
  * Geração de vibrações sísmicas dinâmicas a cada passo mecânico sobre a areia (`SeismicSurvivalHandler`), com intensidade proporcional ao porte da unidade (unidades operárias e drones pesados causam maior perturbação).
* **Predação Cinematográfica de Vermes de Areia (Sandworm Apex Hunting)**:
  * Evento de predação ambiental (`DesertPredationHandler`): vermes gigantes emergem violentamente das profundezas para caçar e devorar autômatos errantes diante dos olhos do jogador.
  * Sequência de choque com tremor prévio, abalo de partículas de areia, ruptura de solo e mordida esmagadora que destrói as máquinas em fragmentos de sucata e sons de mastigação mecânica.
* **Bloqueio de Golens de Ferro Vanilla & Autômatos Guardiões Cibernéticos**:
  * **Supressão do Golem Vanilla**: Impedida a criação de golens de ferro convencionais no deserto do SandStorm (`VanillaMonsterSuppressionHandler`), interceptando abóboras entalhadas sobre blocos de ferro com feedback sonoro e aviso de telemetria.
  * **Cabeça Robótica de Autômatos (`Cybernetic Golem Head`)**: Bloco direcional estilizado como abóbora entalhada cibernética de Halloween com matriz de circuitos e LEDs frontais. Usado como núcleo de senciência para montagem de autômatos em padrão clássico em T.
  * **Forjamento Multimetálico Universal (`GolemMetalTier`)**: O golem cibernético pode ser erguido com qualquer bloco metálico (Ferro, Cobre, Ouro, Netherita e Compósito de Titânio/Quitina), escalando atributos de vida máxima, blindagem, resistência a recuo, dano de impacto e taxa de recarga térmica.
  * **Sistema de Propulsão em Sobrecarga (5X Overdrive Boost)**: Mecânica automática de proteção ao jogador. Ao detectar ameaças distantes, sobrecarrega os atuadores hidráulicos com faíscas elétricas (`ELECTRIC_SPARK`), juntas incandescentes de alta emissividade e velocidade extrema de arrancada.
  * **Ciclo Térmico & Resfriamento Gradual**: Após o combate, dissipa calor progressivamente liberando plumas de vapor (`CAMPFIRE_COSY_SMOKE`) e chiado térmico (`FIRE_EXTINGUISH`), permitindo nova arrancada apenas quando os dissipadores esfriarem por completo.

---

## [1.6.0] - 2026-10-05

### 🤖 Fauna Mecanoide do Apocalipse Tecnológico
* **Substituição de Mobs Orgânicos por Autômatos Antigos**:
  * **Autômato Abandonado (Derelict Automaton)**: Andróide bípede de combate com rotina corrompida de autodestruição. Ao se aproximar de alvos, trava no solo e sobrecarrega o núcleo de fusão, gerando explosão física e **onda de choque EMP** que drena a energia do traje espacial (`SuitPowerComponent`). Dropar de sucata e placas de circuito danificadas.
  * **Cão Cibernético (Cyber Hound)**: Robô quadrúpede batedor da série *K-9 Recon*. Não procria nem consome matéria orgânica; domesticado exclusivamente via reprogramação de firmware e reparado com sucata metálica (`scrap_metal`). Possui visor óptico que alterna entre âmbar (selvagem) e ciano (amigável), modo *Stand-by* e sistema de alerta sensorial para tempestades e ameaças nas dunas.
  * **Ferramenta de Reprogramação (Reprogrammer Tool)**: Novo dispositivo portátil ergonômico com antena e interface holográfica. Consome energia do traje espacial para hackear e sobrescrever diretrizes de firmware em unidades mecânicas do mundo.
  * **Unidade Operária (Laborer Unit)**: Autômato industrial de blindagem pesada e pistões hidráulicos reforçados. Imune a calor/fogo, resistente a recuo e com ataques pesados que causam lentidão momentânea.
  * **Drone Explorador (Scout Drone)**: Andróide esbelto de reconhecimento tático com chassi de titânio e canhão de feixe cinético acoplado ao braço direito, mantendo distância e disparando contra alvos.
  * **Drone Rastreador (Crawler Drone)**: Robô hexápode/octópode de perfuração e escalada ágil de cânions, munido de serras e lâminas de alta rotação.
* **Geração Natural em Ruínas Tecnológicas**:
  * Autômatos, cães cibernéticos e drones sentinelas patrulham e guarnecem estruturas abandonadas geradas proceduralmente (`AbandonedOutpostGenerator`).
* **Novas Quests & Árvore de Progressão**:
  * Adicionadas quests "Reprogrammer Tool", "Titanium Companion" e "Mechanical Menace" nos Capítulos 3 e 4 do Datapad de Sobrevivência.
* **Showcase Monumental & Ferramental de Depuração**:
  * Incorporação de vitrines dedicadas para todas as 5 entidades mecânicas na Galeria de Exibição (`ExhibitionGalleryManager`).
  * Expansão dos comandos de depuração `/sandstorm_debug robot <tipo>` e `/sandstorm_debug spawn <tipo>` suportando todas as novas unidades.

---

## [1.5.4] - 2026-09-30

### 🔊 Feedback Sonoro e Partículas de Conclusão nas Máquinas
* **Feedback Multissensorial de Produção**:
  * Implementação do ciclo `onProcessCompleted` em `BaseMachineBlockEntity` propagado deterministicamente para todas as máquinas funcionais do SandStorm.
  * **Impressora 3D (3D Printer)**: Efeitos sonoros mecânicos com duplo clique (`PRINTER_3D_CRAFT` e `CRAFTER_CRAFT`), acompanhados de faíscas laser de solda (`ELECTRIC_SPARK`), fumaça térmica de assentamento (`WHITE_SMOKE`) e poof de finalização.
  * **Fabricador de Nanites (Nanite Fabricator)**: Ressonância quântica de ativação (`NANITE_ACTIVATE` e `BEACON_POWER_SELECT`) com matriz geométrica de nanorrobôs (`WAX_OFF`, `GLOW`, `ELECTRIC_SPARK`).
  * **Refinaria Química (Chemical Refinery)**: Alívio despressurizador de vapor industrial (`FIRE_EXTINGUISH`), borbulho ativo (`BREWING_STAND_BREW`) e batida de válvula metálica pesada (`IRON_TRAPDOOR_CLOSE`), liberando plumas densas de vapor na chaminé (`CAMPFIRE_COSY_SMOKE`, `WHITE_SMOKE`, `SMOKE`).
  * **Modificador Molecular (Molecular Modifier)**: Ativação quântica e ressonância atômica (`BEACON_ACTIVATE` e `AMETHYST_BLOCK_RESONATE`) com runas energéticas de encantamento (`ENCHANT`, `ELECTRIC_SPARK`, `GLOW`).
  * **Linha de Montagem Automatizada (Auto Assembly Line)**: Prensagem e estalo pneumático (`ASSEMBLY_CONSTRUCT`, `ANVIL_USE`, `CRAFTER_CRAFT`) com descarga de pressão (`POOF`, `ELECTRIC_SPARK`).
  * **Tanque Biorreator (Bioreactor Vat)**: Borbulho orgânico e gelatinoso (`BREWING_STAND_BREW`, `SLIME_BLOCK_PLACE`) com efervescência de nutrientes (`HAPPY_VILLAGER`, `SPLASH`, `COMPOSTER`).
  * **Filtro Dessalinizador (Desalination Filter)**: Descarga pressurizada de água potável (`DESALINATION_PROCESS`, `BOTTLE_FILL`) com jatos de gotículas filtradas (`SPLASH`, `DRIPPING_WATER`, `CLOUD`).
  * **Tanque Incubador Ciborgue (Cyborg Incubator Vat)**: Despertar cibernético (`BEACON_ACTIVATE`, `IRON_GOLEM_REPAIR`) com centelhas elétricas e fumaça biológica (`ELECTRIC_SPARK`, `CAMPFIRE_COSY_SMOKE`, `GLOW`).
  * **Broca de Núcleo Profundo (Deep Core Drill)**: Impacto de perfuração do manto planetário (`HEAVY_CORE_HIT`, `NETHERITE_BLOCK_BREAK`) com fumaça vulcânica e partículas incandescentes (`LARGE_SMOKE`, `LAVA`, `ELECTRIC_SPARK`).
  * **Câmara Hidropônica (Hydroponic Chamber)**: Efeito de colheita vegetal abundante (`CROP_BREAK`, `EXPERIENCE_ORB_PICKUP`) e fertilização verde (`HAPPY_VILLAGER`, `COMPOSTER`).
  * **Extrator de Plasma Lítico (Litho-Plasma Extractor)**: Descarga centrífuga com despressurização térmica e chamas de plasma (`BEACON_ACTIVATE`, `FIRE_EXTINGUISH`, `ELECTRIC_SPARK`, `SOUL_FIRE_FLAME`).

### ℹ️ Sistema Padronizado de Tooltips "SHIFT para Detalhes"
* **Padronização Universal de Tooltips**:
  * Integrada sinalização clara e elegante de tecla SHIFT em todos os módulos, tecnologias, componentes e equipamentos do mod, evitando poluição visual nas barras rápidas e inventários.

### 🏗️ Pré-visualização e Custo de Blueprints no Construtor de Megastruturas
* **Hologramas e Estimativas de Custo**:
  * Pré-visualização com análise em tempo real dos blocos necessários para as megastruturas em andamento.

### ⚡ Feedback Visual e LEDs no Drive de Disco Quântico
* **Indicadores Luminosos de Capacidade e Atividade**:
  * LEDs dinâmicos de alta visibilidade refletindo o estado de energia, integridade de dados e transferências no Quantum Disk Drive.

---

## [1.5.3] - 2026-09-30

### 🛠️ Bug Fixes & Stability
* **Terminal Shift-Click Freeze**: Resolved an infinite loop on the client render thread when shift-clicking items into the Quantum Access Terminal.
* **Header & Text Layout**: Fixed item count numbers overlapping the container title in the Quantum Access Terminal.
* **Adaptive Title Scaling**: Container titles now dynamically scale down if custom names or large storage counts exceed screen margins.

### ⚡ Performance
* **Optimized Terminal GUI**: Item grid filtering and sorting are now lazy-evaluated (`clientStateDirty`), running only when contents update, queries change, or sort modes toggle.

### 🧪 Architecture & Quality
* Added comprehensive anti-crash battery architecture tests auditing all container menus to permanently prevent shift-click infinite loops.

---

## [1.4.6] - 2026-09-27

### ⚔️ Paredes de Espinhos & Barreiras Defensivas
* **Colisão Perfurante & Caixa de Dano Físico**:
  * Recuo de colisão de 1 pixel em todas as faces laterais (`COLLISION_SHAPE`), permitindo que entidades e jogadores encostando na parede cruzem a borda física e recebam dano de contato imediato (`entityInside`).
* **Varredura Ativa Contínua por Proximidade**:
  * Implementado ciclo de checagem proativa a cada 10 ticks (0.5s) com detecção expandida (`AABB.inflate(0.15)`). Mobs estáticos ou pressionando a parede recebem dano contínuo, repulsão cinética e efeitos sonoros/partículas sem ficarem imunes.
  * **Paredes de Espinhos de Titânio**: 8.0 de dano de contato, repulsão de impacto e partículas críticas.
  * **Barreiras de Quitina Corrosiva**: 6.0 de dano biológico, envenenamento e corrosão contínua da armadura do atacante.
  * **Barreiras de Espinhos Eletrificadas**: 10.0 de dano de choque e lentidão paralisante quando energizadas (reduzido para 2.0 com traje espacial isolante); 4.0 de dano físico quando desenergizadas.
  * **Espinhos Retráteis de Parede**: Dano esmagador de 14.0 ao armar e 10.0 de contato contínuo no modo estendido.
  * **Espinhos Cinéticos de Chão**: Adicionada detecção lateral de penetração além da pisada vertical.
* **Modelagem 3D & Texturas com Pontas Salientes**:
  * Substituição dos antigos cubos lisos por modelos 3D com geometria pontiaguda tridimensional projetada para fora em todas as faces.
  * Texturas atualizadas com detalhes metálicos, quitinosos e centelhas energizadas.
  * Configuração isométrica calibrada para exibição adequada no GUI e inventário.

---

## [1.4.5] - 2026-09-27

### 🚀 Correções Críticas, Lore Isolada & Deploy Oficial no CurseForge
* **Isolamento de Lore & Compatibilidade com Modpacks**:
  * O jogador só nasce com o traje de sobrevivência e sofre penalidades ambientais (ausência de sono, oxigênio, radiação solar e atração de vermes da areia) quando o mundo for do tipo SandStorm (`sandstorm:desert_planet`).
  * Em outros mundos (Vanilla, Default, Flat, modpacks com outros biomas), o SandStorm atua como mod de conteúdo tecnológico sem aplicar restrições forçadas de Lore ao jogador.
* **Portão de Espinhos Esmagadores (`crushing_spike_gate`)**:
  * Correção de empilhamento: os blocos podem ser colocados um sobre o outro ou lateralmente sem sobreposição interna.
  * Modelos 3D dinâmicos industriais para estados Aberto e Fechado com dentes retráteis e pistões reforçados.
  * Colisão dinâmica permitindo passagem desimpedida quando aberto e bloqueio impenetrável com dano hidráulico quando fechado.
* **Interface & Tooltips**:
  * Linhas curtas em todos os tooltips do mod (máximo 50 caracteres) estruturadas via `List<Component>`, sem corte na interface.
* **CurseForge & Pipeline de Lançamento**:
  * Versão do Minecraft sincronizada estritamente com `1.21.4` para o catálogo da CurseForge.
  * Compatibilidade explícita com **Java 25** e **Java 21**.
  * Modo de falha estrito (`fail-mode: 'fail'`) no pipeline, impedindo que falhas de deploy sejam mascaradas como sucesso e prevenindo tags falsas no repositório.

---

## [1.4.4] - 2026-09-27

### 🔄 Distribuição & Metadados
* **CurseForge & Pipeline de Lançamento**:
  * Incremento de versão e consolidação dos metadados de execução com tags de compatibilidade explícitas para **Java 25** e **Java 21**.
  * Geração e empacotamento automatizado das notas de release diretamente do changelog do repositório.

---

## [1.4.3] - 2026-09-27

### 🚀 Correções Críticas & Melhorias de Jogabilidade
* **Portão de Espinhos Esmagadores (`crushing_spike_gate`)**:
  * **Empilhamento & Posicionamento Corrigidos**: Implementada delegação de interação para `BlockItem` no método `useItemOn`. Agora você pode empilhar portões perfeitamente um em cima do outro, no chão ou nas laterais sem que o bloco seja colocado "dentro" e sem alternar o portão involuntariamente.
  * **Novo Modelo 3D e Textura Industrial**: Substituído o antigo cubo genérico por modelos 3D customizados para os estados **Aberto** e **Fechado**. A textura agora conta com colunas reforçadas de titânio, rebites industriais, pistões cromados, sinalização mecânica de advertência (*hazard stripes*) e dentes de lâmina afiados.
  * **Colisão & Passagem Dinâmica**: Quando aberto, o vão central é 100% livre para caminhada sem travar o jogador ou entidades. Quando fechado, bloqueia totalmente a passagem e aplica 12 de dano de esmagamento com som pesado de impacto hidráulico (`ANVIL_LAND`).
* **Interface & Tooltips**:
  * Linhas de texto e tooltips otimizadas para não ultrapassarem 50 caracteres, eliminando cortes ou vazamentos fora da tela mesmo em escalas altas de GUI do Minecraft.
* **Documentação & Wiki**:
  * Adicionada galeria fotográfica completa em `docs/screenshots/` e integrada à Wiki do GitHub e CurseForge, ilustrando a Torreta Sônica em combate, Domo de Escudo de Plasma, Ciborgues Autônomos e malha ferroviária Maglev.
* **Plataforma & Pipeline**:
  * Configuração explícita de metadados de execução com **Java 25** e **Java 21** para o CurseForge e geração automatizada de changelogs no CI/CD.

---

## [1.4.2] - 2026-09-27

### 🌟 Lançamento Oficial no CurseForge
* **Sobrevivência Planetária**:
  * Traje espacial com suporte à vida contínuo regulado por energia solar e temperatura ambiente.
  * Ciclo circadiano contínuo (24/7): camas vanilla desativadas para exigir engenharia térmica e isolamento de base.
* **Predadores Sísmicos (Vermes de Areia)**:
  * Mecânica de ressonância sísmica acumulada por passos e mineração na areia solta.
  * Dispositivos de dispersão e distração (*Thumpers*).
* **Indústria & Automação**:
  * Malha de energia sem fio por indução e ressonância magnética (WPT).
  * Filtragem osmótica de aquíferos salobres subterrâneos para obtenção de água potável estéril.
  * Manufatura aditiva de precisão via Impressora 3D e Fabricador de Nanorobôs.
* **Robótica & Defesa**:
  * Clonagem criogênica e comando tático de Ciborgues Autônomos via Torre Holo-Tática.
  * Armamento anti-titã: Canhões Cinéticos (*Railguns*), Pilões Acústicos e Torretas Sônicas.
* **Terraformação Setorial (Endgame)**:
  * Processadores Atmosféricos e Geradores de Escudo de Plasma gerando microclimas verdes protegidos no deserto infinito.
