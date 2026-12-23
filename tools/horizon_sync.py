import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "src" / "main" / "java" / "com" / "fhfelipefh" / "sandstorm" / "content"
RES = ROOT / "src" / "main" / "resources"
HZ = ROOT / "horizon"
NS = "sandstorm"

MAP_COLORS = {
    "NONE": 0, "GRASS": 1, "SAND": 2, "WOOL": 3, "FIRE": 4, "ICE": 5, "METAL": 6, "PLANT": 7,
    "SNOW": 8, "CLAY": 9, "DIRT": 10, "STONE": 11, "WATER": 12, "WOOD": 13, "QUARTZ": 14,
    "COLOR_ORANGE": 15, "COLOR_MAGENTA": 16, "COLOR_LIGHT_BLUE": 17, "COLOR_YELLOW": 18,
    "COLOR_LIGHT_GREEN": 19, "COLOR_PINK": 20, "COLOR_GRAY": 21, "COLOR_LIGHT_GRAY": 22,
    "COLOR_CYAN": 23, "COLOR_PURPLE": 24, "COLOR_BLUE": 25, "COLOR_BROWN": 26,
    "COLOR_GREEN": 27, "COLOR_RED": 28, "COLOR_BLACK": 29, "GOLD": 30, "DIAMOND": 31,
    "LAPIS": 32, "EMERALD": 33, "PODZOL": 34, "NETHER": 35, "TERRACOTTA_WHITE": 36,
    "TERRACOTTA_ORANGE": 37, "TERRACOTTA_MAGENTA": 38, "TERRACOTTA_LIGHT_BLUE": 39,
    "TERRACOTTA_YELLOW": 40, "TERRACOTTA_LIGHT_GREEN": 41, "TERRACOTTA_PINK": 42,
    "TERRACOTTA_GRAY": 43, "TERRACOTTA_LIGHT_GRAY": 44, "TERRACOTTA_CYAN": 45,
    "TERRACOTTA_PURPLE": 46, "TERRACOTTA_BLUE": 47, "TERRACOTTA_BROWN": 48,
    "TERRACOTTA_GREEN": 49, "TERRACOTTA_RED": 50, "TERRACOTTA_BLACK": 51,
    "CRIMSON_NYLIUM": 52, "CRIMSON_STEM": 53, "CRIMSON_HYPHAE": 54, "WARPED_NYLIUM": 55,
    "WARPED_STEM": 56, "WARPED_HYPHAE": 57, "WARPED_WART_BLOCK": 58, "DEEPSLATE": 59,
    "RAW_IRON": 60, "GLOW_LICHEN": 61,
}

SOUND_BLOCKS = {
    "STONE": "stone", "DEEPSLATE": "deepslate", "NETHERITE_BLOCK": "netherite_block",
    "METAL": "iron_block", "COPPER": "copper_block", "GLASS": "glass", "WOOD": "oak_planks",
    "SAND": "sand", "GRAVEL": "gravel", "GRASS": "grass_block", "WOOL": "white_wool",
    "AMETHYST": "amethyst_block", "HEAVY_CORE": "heavy_core", "BONE_BLOCK": "bone_block",
    "CHAIN": "chain", "LANTERN": "lantern", "ANCIENT_DEBRIS": "ancient_debris",
    "DEEPSLATE_BRICKS": "deepslate_bricks", "DEEPSLATE_TILES": "deepslate_tiles",
    "TUFF": "tuff", "CALCITE": "calcite", "SLIME_BLOCK": "slime_block",
    "HONEY_BLOCK": "honey_block", "SNOW": "snow_block", "NETHERRACK": "netherrack",
    "BASALT": "basalt", "SCAFFOLDING": "scaffolding", "LADDER": "ladder", "CROP": "wheat",
    "MOSS": "moss_block", "AZALEA": "azalea", "ROOTS": "hanging_roots", "VINE": "vine",
    "SWEET_BERRY_BUSH": "sweet_berry_bush", "BAMBOO": "bamboo", "CORAL_BLOCK": "tube_coral_block",
    "COPPER_BULB": "copper_bulb", "COPPER_GRATE": "copper_grate", "TRIAL_SPAWNER": "trial_spawner",
    "VAULT": "vault", "SPONGE": "sponge", "WET_GRASS": "seagrass", "SOUL_SAND": "soul_sand",
    "SOUL_SOIL": "soul_soil", "MUD": "mud", "MUD_BRICKS": "mud_bricks", "PACKED_MUD": "packed_mud",
    "FROGLIGHT": "ochre_froglight", "SHROOMLIGHT": "shroomlight", "NETHER_BRICKS": "nether_bricks",
    "LODESTONE": "lodestone", "WART_BLOCK": "nether_wart_block", "ANVIL": "anvil",
    "POWDER_SNOW": "powder_snow", "DRIPSTONE_BLOCK": "dripstone_block",
    "POINTED_DRIPSTONE": "pointed_dripstone", "CHERRY_WOOD": "cherry_planks",
    "BAMBOO_WOOD": "bamboo_planks", "NETHER_WOOD": "crimson_planks", "FUNGUS": "crimson_fungus",
    "GLOW_LICHEN": "glow_lichen", "SCULK": "sculk", "SCULK_CATALYST": "sculk_catalyst",
    "SCULK_SENSOR": "sculk_sensor", "SCULK_SHRIEKER": "sculk_shrieker", "SMALL_AMETHYST_BUD": "small_amethyst_bud",
    "MEDIUM_AMETHYST_BUD": "medium_amethyst_bud", "LARGE_AMETHYST_BUD": "large_amethyst_bud",
    "AMETHYST_CLUSTER": "amethyst_cluster", "CANDLE": "candle", "RESIN": "resin_block",
    "IRON": "iron_block", "WEEPING_VINES": "weeping_vines", "TWISTING_VINES": "twisting_vines",
    "FROG_SPAWN": "frogspawn", "FROGSPAWN": "frogspawn", "STEM": "pumpkin_stem",
    "NETHER_SPROUTS": "nether_sprouts", "NETHER_GOLD_ORE": "nether_gold_ore", "NYLIUM": "crimson_nylium",
    "HANGING_ROOTS": "hanging_roots", "ROOTED_DIRT": "rooted_dirt", "SPORE_BLOSSOM": "spore_blossom",
    "BIG_DRIPLEAF": "big_dripleaf", "SMALL_DRIPLEAF": "small_dripleaf", "CAVE_VINES": "cave_vines",
    "FLOWERING_AZALEA": "flowering_azalea", "MOSS_CARPET": "moss_carpet", "COBWEB": "cobweb",
    "HARD_CRYSTAL": "amethyst_block", "DECORATED_POT": "decorated_pot",
    "DECORATED_POT_CRACKED": "decorated_pot", "PALE_HANGING_MOSS": "pale_hanging_moss",
}

STAIRS = {"facing": {"north", "south", "east", "west"}, "half": {"top", "bottom"},
          "shape": {"straight", "inner_left", "inner_right", "outer_left", "outer_right"},
          "waterlogged": {"true", "false"}}
SLAB = {"type": {"top", "bottom", "double"}, "waterlogged": {"true", "false"}}
SIDES = {s: {"true", "false"} for s in ("north", "east", "south", "west")}
PANE = {**SIDES, "waterlogged": {"true", "false"}}
WALL = {"up": {"true", "false"}, "north": {"none", "low", "tall"}, "east": {"none", "low", "tall"},
        "south": {"none", "low", "tall"}, "west": {"none", "low", "tall"},
        "waterlogged": {"true", "false"}}
GATE = {"facing": {"north", "south", "east", "west"}, "in_wall": {"true", "false"},
        "open": {"true", "false"}, "powered": {"true", "false"}}
DOOR = {"facing": {"north", "south", "east", "west"}, "half": {"upper", "lower"},
        "hinge": {"left", "right"}, "open": {"true", "false"}, "powered": {"true", "false"}}
TRAPDOOR = {"facing": {"north", "south", "east", "west"}, "half": {"top", "bottom"},
            "open": {"true", "false"}, "powered": {"true", "false"}, "waterlogged": {"true", "false"}}
PILLAR = {"axis": {"x", "y", "z"}}

NAMED_TEMPLATES = [
    (re.compile(r"_stairs$"), "minecraft:stone_stairs", STAIRS),
    (re.compile(r"_slab$"), "minecraft:stone_slab", SLAB),
    (re.compile(r"_wall$"), "minecraft:cobblestone_wall", WALL),
    (re.compile(r"_fence_gate$"), "minecraft:oak_fence_gate", GATE),
    (re.compile(r"_fence$"), "minecraft:oak_fence", PANE),
    (re.compile(r"_trapdoor$"), "minecraft:iron_trapdoor", TRAPDOOR),
    (re.compile(r"_door$"), "minecraft:iron_door", DOOR),
    (re.compile(r"_pane$"), "minecraft:glass_pane", PANE),
]

CLASS_TEMPLATES = {
    "StairBlock": ("minecraft:stone_stairs", STAIRS),
    "SlabBlock": ("minecraft:stone_slab", SLAB),
    "WallBlock": ("minecraft:cobblestone_wall", WALL),
    "RotatedPillarBlock": ("minecraft:basalt", PILLAR),
}

FLUID_BLOCK_CLASSES = set()
FLUIDS = {"radioactive_sludge": {"sprite": "sandstorm:block/radioactive_sludge_still"}, "synaptic_fluid": {"sprite": "sandstorm:block/synaptic_fluid_still"}}
THROWN_ITEMS = {"nutrient_bomb": "nutrient_bomb", "stun_grenade": "stun_grenade", "smoke_grenade": "smoke_grenade", "paralytic_toxin_dart": "paralytic_toxin_dart", "fiberglass_spear": "fiberglass_spear", "mini_nuke_projectile": "mini_nuke"}


HORIZONTAL = ["north", "east", "south", "west"]
BOOL = {"type": "boolean"}


def choice(*values):
    return {"type": "enum", "values": list(values)}


def numbers(last):
    return choice(*[str(n) for n in range(last + 1)])


EXTRA_STATES = {
    "vault_door_controller": {"open": (BOOL, "false"), "powered": (BOOL, "false")},
    "vault_door_dummy": {
        "facing": (choice(*HORIZONTAL), "north"),
        "col": (numbers(2), "1"),
        "row": (numbers(2), "1"),
        "open": (BOOL, "false"),
    },
    "heavy_sap_cactus": {"sap_level": (numbers(3), "0"), "age": (numbers(15), "0")},
    "chitinolytic_fungus": {"age": (numbers(3), "0")},
    "cyborg_incubator_vat": {"stage": (numbers(4), "0")},
}

DEFAULT_OVERRIDES = {
    "retractable_spike_wall": {"facing": "up"},
    "piezo_shock_trap": {"charged": "true"},
    "kinetic_ejector_trap": {"charged": "true"},
}

RANDOM_TICK_BLOCKS = {
    "ancient_reed_block", "halophyte_plant", "halophyte_succulent", "dune_ephedra",
    "cryo_xerophilic_lichen", "chitinolytic_fungus", "radiotrophic_mycelium", "heavy_sap_cactus",
}

PASSABLE_BLOCKS = {
    "ancient_reed_block", "halophyte_plant", "halophyte_succulent", "dune_ephedra",
    "cryo_xerophilic_lichen", "chitinolytic_fungus", "radiotrophic_mycelium",
}

STONE_BASED_BLOCKS = {"retractable_spike_wall"}

PIPE_BLOCKS = ("smart_fluid_pipe", "fiberglass_chemical_pipe")

PIPE_CONNECTORS = [
    "sandstorm:smart_fluid_pipe", "sandstorm:fiberglass_chemical_pipe", "sandstorm:dew_condenser",
    "sandstorm:irrigation_pump", "sandstorm:amniotic_incubator", "sandstorm:deep_core_drill",
    "sandstorm:synaptic_condenser", "sandstorm:synaptic_repairer", "sandstorm:xp_vacuum",
    "minecraft:cauldron", "minecraft:water_cauldron", "minecraft:lava_cauldron",
]


def boxes(*entries):
    return [[value / 16 for value in entry] for entry in entries]


def fixed(*entry):
    return {"default": boxes(entry)}


def keyed(properties, values, default):
    return {
        "properties": properties,
        "values": {key: boxes(*entry) for key, entry in values.items()},
        "default": boxes(*default),
    }


FULL = (0, 0, 0, 16, 16, 16)

BLOCK_SHAPES = {
    "serrated_jaw_trap": keyed(["snapped"], {"true": [(2, 0, 2, 14, 8, 14)]}, [(1, 0, 1, 15, 2, 15)]),
    "cryo_freeze_mine": fixed(2, 0, 2, 14, 2, 14),
    "kinetic_ejector_trap": keyed(["charged"], {"false": [(1, 0, 1, 15, 8, 15)]}, [(1, 0, 1, 15, 2, 15)]),
    "piezo_shock_trap": fixed(1, 0, 1, 15, 2, 15),
    "thermal_vent_trap": fixed(0, 0, 0, 16, 2, 16),
    "micro_singularity_trap": fixed(1, 0, 1, 15, 2, 15),
    "mirage_hologram_trap": fixed(2, 0, 2, 14, 2, 14),
    "seismic_decoy_trap": fixed(2, 0, 2, 14, 5, 14),
    "nanite_web_snare": fixed(4, 10, 4, 12, 16, 12),
    "holo_laser_tripwire": keyed(["facing"], {
        "north": [(5, 4, 12, 11, 12, 16)],
        "south": [(5, 4, 0, 11, 12, 4)],
        "west": [(12, 4, 5, 16, 12, 11)],
        "east": [(0, 4, 5, 4, 12, 11)],
    }, [(5, 4, 12, 11, 12, 16)]),
    "retractable_spike_wall": keyed(["powered", "facing"], {
        "true,up": [(1, 0, 1, 15, 15, 15)], "true,down": [(1, 0, 1, 15, 15, 15)],
        "true,north": [(1, 0, 1, 15, 15, 15)], "true,south": [(1, 0, 1, 15, 15, 15)],
        "true,west": [(1, 0, 1, 15, 15, 15)], "true,east": [(1, 0, 1, 15, 15, 15)],
        "false,up": [(0, 0, 0, 16, 13, 16)], "false,down": [(0, 3, 0, 16, 16, 16)],
        "false,north": [(0, 0, 3, 16, 16, 16)], "false,south": [(0, 0, 0, 16, 16, 13)],
        "false,west": [(3, 0, 0, 16, 16, 16)], "false,east": [(0, 0, 0, 13, 16, 16)],
    }, [FULL]),
    "fluid_pipe": fixed(4, 4, 4, 12, 12, 12),
    "heavy_sap_cactus": fixed(1, 0, 1, 15, 16, 15),
    "clay_urn": fixed(2, 0, 2, 14, 15, 14),
    "terracotta_amphora": fixed(2, 0, 2, 14, 16, 14),
}

COLLISION_SHAPES = {
    "vault_door_controller": keyed(["open"], {"true": []}, [FULL]),
    "vault_door_dummy": keyed(["col", "open"], {"1,true": []}, [FULL]),
}

BLOCK_ONLY_PATTERNS = (
    r'Registry\.register\(\s*BuiltInRegistries\.BLOCK,\s*SandStormMod\.id\("([a-z0-9_]+)"\)\s*,',
    r'=\s*registerWithoutItem\(\s*"([a-z0-9_]+)"\s*,',
)


def block_only_calls(text):
    calls = []
    for pattern in BLOCK_ONLY_PATTERNS:
        for m in re.finditer(pattern, text):
            open_idx = text.index("(", m.start())
            close_idx = matching_paren(text, open_idx)
            calls.append((m.group(1), text[m.end():close_idx]))
    return calls


def refine_block(name, info, decl):
    if name in STONE_BASED_BLOCKS:
        decl["template"] = "minecraft:stone"
    states = EXTRA_STATES.get(name, {})
    for prop, (definition, default) in states.items():
        decl.setdefault("state_properties", {})[prop] = definition
        decl.setdefault("default_state", {})[prop] = default
    for prop, default in DEFAULT_OVERRIDES.get(name, {}).items():
        decl.setdefault("default_state", {})[prop] = default
    if name in RANDOM_TICK_BLOCKS:
        decl.setdefault("properties", {})["random_ticks"] = True
    if name in PIPE_BLOCKS:
        decl["template"] = "minecraft:chorus_plant"
        decl.pop("state_properties", None)
        decl.pop("default_state", None)
        decl["connects_to"] = f"#{NS}:pipe_connectors"
        decl["thickness"] = 8.0
    if name in BLOCK_SHAPES:
        decl["shapes"] = BLOCK_SHAPES[name]
        decl["collision_shapes"] = BLOCK_SHAPES[name]
    if name in COLLISION_SHAPES:
        decl["collision_shapes"] = COLLISION_SHAPES[name]
    if name in PASSABLE_BLOCKS:
        decl["collision_shapes"] = {"default": []}
    if info.get("block_only"):
        decl["item"] = False
    return decl


def matching_paren(text, start):
    depth = 0
    i = start
    in_str = False
    while i < len(text):
        c = text[i]
        if in_str:
            if c == "\\":
                i += 1
            elif c == '"':
                in_str = False
        elif c == '"':
            in_str = True
        elif c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError("unbalanced")


def register_calls(text):
    calls = []
    for m in re.finditer(r'=\s*register(?:Legacy)?\(\s*"([a-z0-9_]+)"\s*,', text):
        open_idx = text.index("(", m.start())
        close_idx = matching_paren(text, open_idx)
        calls.append((m.group(1), text[m.end():close_idx]))
    return calls


def parse_blocks():
    text = (JAVA / "block" / "SandStormBlocks.java").read_text(encoding="utf-8")
    blocks = {}
    for name, body in register_calls(text):
        cls = re.search(r"new\s+([A-Za-z0-9_]+)\s*\(", body)
        blocks[name] = {"class": cls.group(1) if cls else "Block", "body": body}
    for name, body in block_only_calls(text):
        if name in FLUIDS:
            continue
        cls = re.search(r"new\s+([A-Za-z0-9_]+)\s*\(", body)
        blocks[name] = {"class": cls.group(1) if cls else "Block", "body": body, "block_only": True}
    return blocks


def parse_items():
    text = (JAVA / "item" / "SandStormItems.java").read_text(encoding="utf-8")
    items = {}
    for name, body in register_calls(text):
        cls = re.search(r"new\s+([A-Za-z0-9_]+)\s*\(", body)
        items[name] = {"class": cls.group(1) if cls else "Item", "body": body}
    return items


def block_properties(body):
    props = {}
    m = re.search(r"\.strength\(\s*(-?[0-9.]+)f?\s*(?:,\s*(-?[0-9.]+)f?)?\s*\)", body)
    if m:
        hardness = float(m.group(1))
        props["hardness"] = hardness
        props["explosion_resistance"] = float(m.group(2)) if m.group(2) else hardness
    if re.search(r"\.instabreak\(\)", body):
        props["hardness"] = 0.0
        props["explosion_resistance"] = 0.0
    m = re.search(r"MapColor\.([A-Z_]+)", body)
    if m and m.group(1) in MAP_COLORS:
        props["map_color"] = MAP_COLORS[m.group(1)]
    m = re.search(r"SoundType\.([A-Z_]+)", body)
    if m and m.group(1) in SOUND_BLOCKS:
        props["sounds"] = "minecraft:" + SOUND_BLOCKS[m.group(1)]
    m = re.search(r"\.lightLevel\(\s*\w+\s*->\s*(\d+)\s*\)", body)
    if m:
        props["light"] = min(15, int(m.group(1)))
    if "requiresCorrectToolForDrops" in body:
        props["requires_tool"] = True
    m = re.search(r"\.friction\(\s*([0-9.]+)f?\s*\)", body)
    if m:
        props["friction"] = float(m.group(1))
    return props


def blockstate_properties(name):
    path = RES / "assets" / NS / "blockstates" / f"{name}.json"
    if not path.exists():
        return {}
    data = json.loads(path.read_text(encoding="utf-8"))
    found = {}

    def add(prop, value):
        found.setdefault(prop, [])
        value = str(value).lower() if isinstance(value, bool) else str(value)
        for v in value.split("|"):
            if v not in found[prop]:
                found[prop].append(v)

    for key in data.get("variants", {}):
        for part in key.split(","):
            if "=" in part:
                prop, value = part.split("=", 1)
                add(prop, value)

    def walk_when(cond):
        if isinstance(cond, dict):
            for k, v in cond.items():
                if k in ("OR", "AND"):
                    for sub in v:
                        walk_when(sub)
                else:
                    add(k, v)

    for part in data.get("multipart", []):
        walk_when(part.get("when"))
    return found


def choose_template(name, cls, observed):
    candidates = []
    if cls in CLASS_TEMPLATES:
        candidates.append(CLASS_TEMPLATES[cls])
    for pattern, template, domain in NAMED_TEMPLATES:
        if pattern.search(name):
            candidates.append((template, domain))
    for template, domain in candidates:
        if all(p in domain and set(vals) <= domain[p] for p, vals in observed.items() if p in domain):
            conflict = [p for p in observed if p in domain and not set(observed[p]) <= domain[p]]
            if not conflict:
                return template, domain
    return "minecraft:stone", {}


def declare_state_properties(observed, template_domain):
    declared = {}
    defaults = {}
    for prop, values in observed.items():
        if prop in template_domain:
            continue
        if set(values) <= {"true", "false"}:
            declared[prop] = {"type": "boolean"}
            defaults[prop] = "false"
        else:
            ordered = sorted(values, key=lambda v: (not v.lstrip("-").isdigit(), int(v) if v.lstrip("-").isdigit() else 0, v != "north", v))
            declared[prop] = {"type": "enum", "values": ordered}
            defaults[prop] = ordered[0]
    return declared, defaults


def build_block(name, info):
    observed = blockstate_properties(name)
    template, domain = choose_template(name, info["class"], observed)
    declared, defaults = declare_state_properties(observed, domain)
    body = info["body"]
    decl = {"template": template}
    props = block_properties(body)
    if props:
        decl["properties"] = props
    if declared:
        decl["state_properties"] = declared
        decl["default_state"] = defaults
    extra = {}
    if "noOcclusion" in body:
        extra["occludes"] = False
    if "randomTicks" in body:
        extra["random_ticks"] = True
    if extra:
        decl.setdefault("properties", {}).update(extra)
    if "noCollision" in body:
        decl["collision_shapes"] = {"default": []}
    return decl


TOOL_TEMPLATES = {
    "silicon_pickaxe": "minecraft:iron_pickaxe",
    "silicon_shovel": "minecraft:iron_shovel",
    "silicon_sword": "minecraft:iron_sword",
    "deepslate_pickaxe": "minecraft:diamond_pickaxe",
    "deepslate_paxel": "minecraft:diamond_shovel",
    "deepslate_multitool": "minecraft:diamond_axe",
}

DEEPSLATE_DURABILITY = 1650
DEEPSLATE_SPEED = 9.0
DEEPSLATE_DAMAGE_BONUS = 3.0

DEEPSLATE_TOOLS = {
    "deepslate_pickaxe": (1.0, -2.8, ("pickaxe",)),
    "deepslate_paxel": (1.5, -3.0, ("pickaxe", "shovel")),
    "deepslate_multitool": (4.0, -3.0, ("pickaxe", "shovel", "axe")),
}

SUIT_PIECES = {
    "space_suit_helmet": ("head", "helmet", 2, 11),
    "space_suit_chestplate": ("chest", "chestplate", 6, 16),
    "space_suit_leggings": ("legs", "leggings", 5, 15),
    "space_suit_boots": ("feet", "boots", 2, 13),
}


def constructor_arguments(cls):
    files = {path.stem: path for path in (JAVA / "item").glob("*.java")}
    if cls not in files:
        return "", ""
    source = files[cls].read_text(encoding="utf-8")
    match = re.search(r"public\s+" + cls + r"\([^)]*\)\s*\{\s*super\(", source)
    if not match:
        return "", source
    start = match.end() - 1
    return source[start:matching_paren(source, start) + 1], source


def integer_constant(value, source):
    if value.isdigit():
        return int(value)
    found = re.search(r"static\s+final\s+int\s+" + value.split(".")[-1] + r"\s*=\s*(\d+)\s*;", source)
    return int(found.group(1)) if found else None


def item_rarity(name, body, source):
    found = re.search(r"Rarity\.([A-Z]+)", body)
    if found:
        return found.group(1).lower()
    named = re.search(r"\.rarity\(\s*([A-Z_]+)\s*\)", body)
    if named:
        found = re.search(named.group(1) + r"\s*=\s*Rarity\.([A-Z]+)", source)
        return found.group(1).lower() if found else None
    found = re.search(r'\(\s*"' + name + r'"\s*,\s*Rarity\.([A-Z]+)', source)
    return found.group(1).lower() if found else None


def attribute(kind, identifier, amount, slot):
    return {"type": f"minecraft:{kind}", "id": identifier, "amount": amount, "operation": "add_value", "slot": slot}


def deepslate_components(name):
    damage, speed, mineable = DEEPSLATE_TOOLS[name]
    rules = [{"blocks": "#minecraft:incorrect_for_diamond_tool", "correct_for_drops": False}]
    rules += [{"blocks": f"#minecraft:mineable/{kind}", "speed": DEEPSLATE_SPEED, "correct_for_drops": True} for kind in mineable]
    return {
        "minecraft:max_damage": DEEPSLATE_DURABILITY,
        "minecraft:tool": {"rules": rules, "default_mining_speed": 1.0, "damage_per_block": 1},
        "minecraft:attribute_modifiers": [
            attribute("attack_damage", "minecraft:base_attack_damage", damage + DEEPSLATE_DAMAGE_BONUS, "mainhand"),
            attribute("attack_speed", "minecraft:base_attack_speed", speed, "mainhand"),
        ],
        "minecraft:repairable": {"items": f"#{NS}:deepslate_tool_materials"},
        "minecraft:weapon": {"item_damage_per_attack": 2},
    }


def suit_piece(name, rarity):
    slot, kind, armor, multiplier = SUIT_PIECES[name]
    identifier = f"minecraft:armor.{kind}"
    return {
        "template": f"minecraft:iron_{kind}",
        "rarity": rarity,
        "components": {
            "minecraft:max_damage": multiplier * 25,
            "minecraft:unbreakable": {},
            "minecraft:enchantable": {"value": 15},
            "minecraft:attribute_modifiers": [
                attribute("armor", identifier, armor, slot),
                attribute("armor_toughness", identifier, 1.0, slot),
                attribute("knockback_resistance", identifier, 0.05, slot),
            ],
            "minecraft:equippable": {
                "slot": slot,
                "equip_sound": "minecraft:item.armor.equip_iron",
                "asset_id": f"{NS}:space_suit",
            },
            "minecraft:tooltip_display": {"hidden_components": ["minecraft:enchantments", "minecraft:unbreakable"]},
        },
    }


def build_item(name, info):
    arguments, source = constructor_arguments(info["class"])
    body = info["body"] + arguments
    decl = {"template": TOOL_TEMPLATES.get(name, "minecraft:stick")}
    rarity = item_rarity(name, body, source)
    if rarity:
        decl["rarity"] = rarity
    if name in SUIT_PIECES:
        return suit_piece(name, rarity)
    if name in DEEPSLATE_TOOLS:
        decl["components"] = deepslate_components(name)
        return decl
    if name in TOOL_TEMPLATES:
        return decl
    m = re.search(r"\.stacksTo\(\s*(\d+)\s*\)", body)
    if m:
        decl["max_stack_size"] = max(1, min(99, int(m.group(1))))
    m = re.search(r"\.durability\(\s*([\w.]+)\s*\)", body)
    if m:
        durability = integer_constant(m.group(1), source)
        if durability is None:
            raise ValueError(f"item:{name}: unknown durability {m.group(1)}")
        decl["max_stack_size"] = 1
        decl["components"] = {"minecraft:max_damage": durability}
    return decl


def parse_entities():
    text = (JAVA / "entity" / "SandStormEntities.java").read_text(encoding="utf-8")
    pattern = re.compile(
        r'Registry\.register\(\s*BuiltInRegistries\.ENTITY_TYPE,\s*SandStormMod\.id\("([a-z0-9_]+)"\),\s*'
        r'EntityType\.Builder\.(?:<[^>]*>)?of\((\w+)::new,\s*MobCategory\.(\w+)\)(.*?)\.build\(', re.S)
    files = {p.stem: p for p in (JAVA / "entity").rglob("*.java")}
    entities = {}
    for m in pattern.finditer(text):
        name, cls, category, chain = m.groups()
        source = files[cls].read_text(encoding="utf-8")
        base = re.search(r"class\s+" + cls + r"\s+extends\s+([\w.]+)", source).group(1)
        size = re.search(r"\.sized\(([\d.]+)f?,\s*([\d.]+)f?\)", chain)
        entities[name] = {
            "class": cls, "category": category, "base": base,
            "width": float(size.group(1)) if size else None,
            "height": float(size.group(2)) if size else None,
        }
    return entities


def build_entity(name, info, item_names):
    if info["base"] == "ThrowableItemProjectile":
        item = THROWN_ITEMS.get(name)
        if item is None or item not in item_names:
            return None
        return {"template": "minecraft:snowball", "item": f"{NS}:{item}", "damage": 0.0}
    if info["base"] == "Entity":
        return None
    template = "minecraft:wolf" if info["base"] == "TamableAnimal" else "minecraft:zombie"
    decl = {"template": template}
    return decl


def spawn_egg_entity(body):
    m = re.search(r"SandStormEntities\.([A-Z_]+)", body)
    return m.group(1).lower() if m else None


def write_json(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def sync_tree(src, dst):
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(src, dst)


MENUS = {
    "machine4": {"slots": 4, "data_slots": 16},
    "machine5": {"slots": 5, "data_slots": 16},
    "machine6": {"slots": 6, "data_slots": 16},
    "machine9": {"slots": 9, "data_slots": 16},
    "machine18": {"slots": 18, "data_slots": 16},
    "console": {"slots": 1},
    "machine1": {"slots": 1, "data_slots": 16},
    "drive": {"slots": 8, "data_slots": 16},
    "sleeper": {"slots": 42, "data_slots": 16},
    "quantum_terminal": {"slots": 1, "results": [0]},
    "ui2_radar": {"slots": 1},
    "ui2_cyborg": {"slots": 1},
}


def generate():
    blocks = parse_blocks()
    items = parse_items()
    decl_root = HZ / "data" / NS / "horizon"
    if decl_root.exists():
        shutil.rmtree(decl_root)
    skipped = []
    block_count = 0
    for name, info in sorted(blocks.items()):
        if info["class"] in FLUID_BLOCK_CLASSES:
            skipped.append(f"block:{name} (fluid)")
            continue
        write_json(decl_root / "block" / f"{name}.json", refine_block(name, info, build_block(name, info)))
        block_count += 1
    entities = parse_entities()
    item_names = set(items)
    declared_entities = set()
    for name, info in sorted(entities.items()):
        decl = build_entity(name, info, item_names)
        if decl is None:
            skipped.append(f"entity:{name} (needs native code: {info['base']})")
            continue
        write_json(decl_root / "entity_type" / f"{name}.json", decl)
        declared_entities.add(name)
    for name, decl in FLUIDS.items():
        write_json(decl_root / "fluid" / f"{name}.json", {**decl, "world": {}})
    item_count = 0
    for name, info in sorted(items.items()):
        if name in blocks:
            continue
        if info["class"] == "BucketItem":
            skipped.append(f"item:{name} (declared by its fluid)")
            continue
        if info["class"] == "SpawnEggItem":
            target = spawn_egg_entity(info["body"])
            if target in declared_entities:
                write_json(decl_root / "item" / f"{name}.json", {
                    "template": "minecraft:pig_spawn_egg",
                    "components": {"minecraft:entity_data": {"id": f"{NS}:{target}"}},
                })
                item_count += 1
            else:
                skipped.append(f"item:{name} (entity {target} not declared)")
            continue
        write_json(decl_root / "item" / f"{name}.json", build_item(name, info))
        item_count += 1
    for name, decl in MENUS.items():
        write_json(decl_root / "menu" / f"{name}.json", decl)
    return block_count, item_count, skipped


TAG_ONLY_NAMESPACES = ("minecraft", "c")
SKIPPED_DATA_DIRS = ("horizon", "loot_tables")


def sync_resources():
    sync_tree(RES / "assets" / NS, HZ / "assets" / NS)
    data_dst = HZ / "data"
    for sub in (NS, "minecraft", "c"):
        src = RES / "data" / sub
        if not src.exists():
            continue
        for child in src.iterdir():
            target = data_dst / sub / child.name
            if child.name in SKIPPED_DATA_DIRS:
                continue
            if sub in TAG_ONLY_NAMESPACES and child.name != "tags":
                continue
            if target.exists():
                shutil.rmtree(target) if target.is_dir() else target.unlink()
            if child.is_dir():
                shutil.copytree(child, target, ignore=shutil.ignore_patterns("noise_settings"))
            else:
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(child, target)
    write_json(data_dst / NS / "tags" / "block" / "pipe_connectors.json", {"replace": False, "values": PIPE_CONNECTORS})
    patch_world_presets()
    merge_horizon_lang()


def merge_horizon_lang():
    extra = json.loads((ROOT / "tools" / "ui2_lang.json").read_text(encoding="utf-8"))
    for locale, entries in extra.items():
        path = HZ / "assets" / NS / "lang" / f"{locale}.json"
        table = json.loads(path.read_text(encoding="utf-8"))
        table.update(entries)
        write_json(path, table)


def patch_world_presets():
    for preset in (HZ / "data" / NS / "worldgen" / "world_preset").glob("*.json"):
        text = preset.read_text(encoding="utf-8")
        patched = text.replace(f'"settings": "{NS}:desert_planet"', '"settings": "minecraft:overworld"')
        patched = patched.replace('"type": "minecraft:noise"', f'"type": "{NS}:desert_planet"')
        if patched != text:
            preset.write_text(patched, encoding="utf-8")


def declared_ids():
    root = HZ / "data" / NS / "horizon"
    names = {}
    for kind in ("block", "item", "fluid", "entity_type"):
        folder = root / kind
        names[kind] = {p.stem for p in folder.glob("*.json")} if folder.exists() else set()
    names["item"] |= {f"{fluid}_bucket" for fluid in names["fluid"]}
    return names


def prune_tag_values(values, allowed):
    kept = []
    dropped = []
    for value in values:
        ident = value["id"] if isinstance(value, dict) else value
        if ident.startswith(f"{NS}:") and ident.split(":", 1)[1] not in allowed:
            dropped.append(ident)
        else:
            kept.append(value)
    return kept, dropped


def sanitize_tags(names):
    dropped_report = []
    allowed_by_kind = {
        "block": names["block"],
        "item": names["item"] | names["block"],
        "fluid": names["fluid"],
        "entity_type": names["entity_type"],
    }
    for tag_file in HZ.glob("data/*/tags/**/*.json"):
        kind = tag_file.relative_to(HZ / "data").parts[2]
        if kind not in allowed_by_kind:
            continue
        data = json.loads(tag_file.read_text(encoding="utf-8"))
        kept, dropped = prune_tag_values(data.get("values", []), allowed_by_kind[kind])
        if dropped:
            data["values"] = kept
            write_json(tag_file, data)
            dropped_report.extend(f"tag {tag_file.relative_to(HZ)}: {d}" for d in dropped)
    return dropped_report


def referenced_ids(node):
    if isinstance(node, str):
        if node.startswith(f"{NS}:"):
            yield node.split(":", 1)[1]
    elif isinstance(node, dict):
        for value in node.values():
            yield from referenced_ids(value)
    elif isinstance(node, list):
        for value in node:
            yield from referenced_ids(value)


def sanitize_recipes(names):
    allowed = names["item"] | names["block"]
    dropped = []
    for recipe in sorted((HZ / "data" / NS / "recipe").glob("*.json")):
        data = json.loads(recipe.read_text(encoding="utf-8"))
        missing = sorted(i for i in set(referenced_ids(data)) if i not in allowed)
        if missing:
            recipe.unlink()
            dropped.append(f"recipe {recipe.name}: {', '.join(missing)}")
    return dropped


RECIPE_FILE = JAVA / "recipe" / "MachineRecipeRegistry.java"
RECIPE_OUT = HZ / "src" / "recipes_data.rs"


def split_top_level(text):
    parts = []
    depth = 0
    current = []
    for ch in text:
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        if ch == "," and depth == 0:
            parts.append("".join(current).strip())
            current = []
        else:
            current.append(ch)
    tail = "".join(current).strip()
    if tail:
        parts.append(tail)
    return parts


def matching_paren(text, start):
    depth = 0
    for index in range(start, len(text)):
        if text[index] == "(":
            depth += 1
        elif text[index] == ")":
            depth -= 1
            if depth == 0:
                return index
    raise ValueError("unbalanced parentheses")


STACK_PATTERN = re.compile(r"(?:new ItemStack|createUpgradedPreview)\(\s*(SandStormItems|SandStormBlocks|Items|Blocks)\.([A-Z0-9_]+)\s*(?:,\s*(\d+))?\s*\)")


def stack_ref(expression):
    m = STACK_PATTERN.search(expression)
    owner, constant, count = m.group(1), m.group(2).lower(), int(m.group(3) or 1)
    namespace = NS if owner.startswith("SandStorm") else "minecraft"
    return f"{namespace}:{constant}", count


LOCAL_LISTS = {}


def collect_local_lists(body):
    for m in re.finditer(r"List<Supplier<ItemStack>>\s+(\w+)\s*=\s*List\.of\(", body):
        open_paren = m.end() - 1
        close = matching_paren(body, open_paren)
        LOCAL_LISTS[m.group(1)] = body[m.start(): close + 1].split("=", 1)[1].strip()


def stack_list(expression):
    expression = LOCAL_LISTS.get(expression.strip(), expression)
    inner = expression[expression.index("(") + 1: expression.rindex(")")]
    return [stack_ref(part) for part in split_top_level(inner)]


COPPER_BASES = ["cut_copper", "chiseled_copper", "copper_grate", "copper_bulb", "cut_copper_stairs"]
COPPER_PREFIXES = ["", "exposed_", "weathered_", "oxidized_", "waxed_", "waxed_exposed_", "waxed_weathered_", "waxed_oxidized_"]


def copper_recipes():
    return [
        {"machine": "sandstorm:material_deconstructor", "output": ("minecraft:copper_ingot", 1),
         "slot0": [(f"minecraft:{prefix}{base}", 1)], "slot1": [], "energy": 20, "ticks": 50}
        for base in COPPER_BASES for prefix in COPPER_PREFIXES
    ]


def parse_machine_recipes():
    text = RECIPE_FILE.read_text(encoding="utf-8")
    recipes = []
    for method in re.finditer(r"private static void register\w+\(\) \{(.*?)RECIPES\.put\(\"([a-z0-9_:]+)\"", text, re.S):
        body, machine = method.group(1), method.group(2)
        LOCAL_LISTS.clear()
        collect_local_lists(body)
        cursor = 0
        while True:
            start = body.find("new MachineRecipe(", cursor)
            if start < 0:
                break
            open_paren = start + len("new MachineRecipe")
            close = matching_paren(body, open_paren)
            args = split_top_level(body[open_paren + 1: close])
            cursor = close + 1
            if "copperItem" in args[1]:
                continue
            if len(args) == 6:
                args = [args[0]] + args[2:]
            output = stack_ref(args[0])
            recipes.append({
                "machine": machine,
                "output": output,
                "slot0": stack_list(args[1]),
                "slot1": stack_list(args[2]),
                "energy": int(args[3]),
                "ticks": int(args[4]),
            })
    deconstructor_index = next(i for i, r in enumerate(recipes) if r["machine"] == "sandstorm:material_deconstructor")
    recipes[deconstructor_index:deconstructor_index] = copper_recipes()
    return recipes


def rust_stack(stack):
    return f'Stack {{ item: "{stack[0]}", count: {stack[1]} }}'


def rust_stacks(stacks):
    return "&[" + ", ".join(rust_stack(s) for s in stacks) + "]"


def write_recipes_rust(recipes):
    lines = [
        "use crate::recipe::{Recipe, Stack};",
        "",
        "pub static RECIPES: &[Recipe] = &[",
    ]
    for r in recipes:
        lines.append(
            f'    Recipe {{ machine: "{r["machine"]}", output: {rust_stack(r["output"])}, '
            f'slot0: {rust_stacks(r["slot0"])}, slot1: {rust_stacks(r["slot1"])}, '
            f'energy_cost: {r["energy"]}, process_ticks: {r["ticks"]} }},'
        )
    lines.append("];")
    RECIPE_OUT.parent.mkdir(parents=True, exist_ok=True)
    RECIPE_OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


def write_vanilla_recipes():
    source = RES / "data" / "minecraft" / "recipe"
    files = sorted(source.glob("*.json"))
    rows = "".join(
        f'    ("{path.stem}", r##"{path.read_text(encoding="utf-8").strip()}"##),\n' for path in files
    )
    text = f'''pub const OVERRIDES: [(&str, &str); {len(files)}] = [
{rows}];

pub fn pack_files() -> impl Iterator<Item = (String, Vec<u8>)> {{
    OVERRIDES.iter().map(|(name, json)| (format!("recipe/minecraft:{{name}}"), json.as_bytes().to_vec()))
}}

#[cfg(test)]
mod vanilla_recipes_rules {{
    use super::*;

    #[test]
    fn every_java_override_is_offered_under_its_vanilla_id() {{
        let files: Vec<(String, Vec<u8>)> = pack_files().collect();
        assert_eq!(files.len(), OVERRIDES.len());
        assert!(files.iter().any(|(path, _)| path == "recipe/minecraft:enchanting_table"));
        assert!(files.iter().all(|(_, bytes)| bytes.starts_with(b"{{")));
    }}
}}
'''
    (HZ / "src" / "vanilla_recipes.rs").write_text(text, encoding="utf-8", newline="\n")


def write_creative_tab(names):
    hidden = {name for name, info in parse_blocks().items() if info.get("block_only")}
    items = sorted((names["item"] | names["block"]) - hidden)
    icon = "printer_3d" if "printer_3d" in items else items[0]
    write_json(
        HZ / "data" / NS / "horizon" / "creative_tab" / "sandstorm.json",
        {"title": "SandStorm", "icon": f"{NS}:{icon}", "items": [f"{NS}:{name}" for name in items]},
    )


def write_entity_sizes(names):
    sized = sorted(
        (name, info["width"], info["height"])
        for name, info in parse_entities().items()
        if name in names and info["width"] and info["height"] and info["base"] not in ("Entity", "ThrowableItemProjectile")
    )
    rows = "".join(f'    ("{NS}:{name}", {width}, {height}),\n' for name, width, height in sized)
    text = f"pub const SIZES: [(&str, f32, f32); {len(sized)}] = [\n{rows}];\n"
    (HZ / "src" / "entity_sizes.rs").write_text(text, encoding="utf-8", newline="\n")


TOOLTIP_COLORS = {
    "BLACK": "000000", "DARK_BLUE": "0000AA", "DARK_GREEN": "00AA00", "DARK_AQUA": "00AAAA",
    "DARK_RED": "AA0000", "DARK_PURPLE": "AA00AA", "GOLD": "FFAA00", "GRAY": "AAAAAA",
    "DARK_GRAY": "555555", "BLUE": "5555FF", "GREEN": "55FF55", "AQUA": "55FFFF", "RED": "FF5555",
    "LIGHT_PURPLE": "FF55FF", "YELLOW": "FFFF55", "WHITE": "FFFFFF",
}
TOOLTIP_DYNAMIC = ("portable_energy_pack", "energized_vibro_blade", "synaptic_cartridge")


def enum_first_strings(path, enum_name):
    text = path.read_text(encoding="utf-8")
    body = text[text.index(f"enum {enum_name}"):]
    return dict(re.findall(r'^\s+([A-Z_]+)\("([^"]*)"', body, re.M))


def known_keys():
    return set(json.loads((RES / "assets" / NS / "lang" / "en_us.json").read_text(encoding="utf-8")))


def tooltip_line(key, args=(), color="WHITE"):
    rust_args = ", ".join(json.dumps(a) for a in args)
    value = TOOLTIP_COLORS.get(color)
    packed = f"0xFF{value}" if value else "u32::MAX"
    return f"({json.dumps(key)}, &[{rust_args}], {packed})"


def static_tooltip(cls):
    path = JAVA / "item" / f"{cls}.java"
    if not path.exists():
        return []
    text = path.read_text(encoding="utf-8")
    at = text.find("void appendHoverText")
    if at < 0:
        return []
    constants = dict(re.findall(r"static final (?:int|long|float|double)\s+([A-Z_]+)\s*=\s*([0-9]+|[A-Z_]+)", text))
    constants = {name: constants.get(value, value) for name, value in constants.items()}
    lines = []
    pattern = r'translatable\("((?:tooltip|item)\.sandstorm\.[\w.]+)"(?:,\s*(?:\(int\)\s*)?([A-Z_]+))?\)(?:\s*\.withStyle\(ChatFormatting\.([A-Z_]+))?'
    for key, arg, color in re.findall(pattern, text[at:]):
        lines.append(tooltip_line(key, [constants.get(arg, "?" + arg)] if arg else [], color or "WHITE"))
    return lines


def enum_tooltip(name, info):
    cls, body = info["class"], info["body"]
    if cls == "CyborgUpgradeItem":
        colors = {"acid_chitin_plating": ("GREEN", "DARK_GREEN"), "cryo_trehalose_cell": ("AQUA", "DARK_AQUA"),
                  "long_range_lidar_lens": ("YELLOW", "GOLD"), "piezo_hover_thruster": ("LIGHT_PURPLE", "DARK_PURPLE"),
                  "subdermal_tremor_sensor": ("GOLD", "YELLOW")}.get(name, ("GRAY", "GRAY"))
        return [tooltip_line("tooltip.sandstorm.cyborg_upgrade.category", color="DARK_GRAY"),
                tooltip_line(f"tooltip.sandstorm.{name}.desc1", color=colors[0]),
                tooltip_line(f"tooltip.sandstorm.{name}.desc2", color=colors[1]),
                tooltip_line("tooltip.sandstorm.cyborg_upgrade.instruction", color="GRAY")]
    if cls == "MolecularUpgradeItem":
        constant = re.search(r"UpgradeType\.([A-Z_]+)", body).group(1)
        source = (JAVA / "item" / f"{cls}.java").read_text(encoding="utf-8")
        ident, category = re.search(rf'\b{constant}\("([^"]*)",\s*Category\.([A-Z]+)', source).groups()
        base = f"tooltip.sandstorm.molecular_upgrade"
        return [tooltip_line(f"{base}.header", color="AQUA"),
                tooltip_line(f"{base}.category.{category.lower()}", color="DARK_AQUA"),
                tooltip_line(f"{base}.{ident}.desc1", color="GRAY"),
                tooltip_line(f"{base}.{ident}.desc2", color="GRAY"),
                tooltip_line(f"{base}.{ident}.effect", color="GREEN")]
    if cls == "PharmacologicalStimItem":
        constant = re.search(r"StimType\.([A-Z_]+)", body).group(1)
        ident = enum_first_strings(JAVA / "item" / f"{cls}.java", "StimType")[constant]
        return [tooltip_line("tooltip.sandstorm.stim.pharma_header", color="AQUA"),
                tooltip_line(f"tooltip.sandstorm.stim.{ident}.desc1", color="GRAY"),
                tooltip_line(f"tooltip.sandstorm.stim.{ident}.desc2", color="GRAY"),
                tooltip_line(f"tooltip.sandstorm.stim.{ident}.effect", color="GREEN")]
    if cls == "BiosphereCartridgeItem":
        constant = re.search(r"BiosphereType\.([A-Z_]+)", body).group(1)
        ident = enum_first_strings(JAVA / "world" / "biosphere" / "BiosphereType.java", "BiosphereType")[constant]
        return [tooltip_line("tooltip.sandstorm.biosphere_cartridge.type", [f"@biosphere.sandstorm.{ident}"], "AQUA"),
                tooltip_line(f"tooltip.sandstorm.biosphere_cartridge.desc.{ident}", color="GRAY")]
    if cls == "CyberSteedUpgradeItem":
        return [tooltip_line(f"item.sandstorm.{name}.desc"), tooltip_line("item.sandstorm.steed_upgrade.hint")]
    if cls == "ExoSuitChipItem":
        return [tooltip_line(f"tooltip.sandstorm.{name}")]
    if cls == "SpaceFoodItem":
        key = {"THERMAL_PASTE": "thermal_nutrient_paste", "ELECTROLYTE_JUICE": "electrolyte_juice",
               "CRYO_RATION": "cryo_glazed_ration", "FEAST": "hydroponic_feast"}
        constant = re.search(r"FoodType\.([A-Z_]+)", body)
        return [tooltip_line(f"tooltip.sandstorm.{key[constant.group(1)]}")] if constant and constant.group(1) in key else []
    if cls == "RappelWinchItem":
        if name.startswith("glowing"):
            return [tooltip_line("tooltip.sandstorm.glowing_rappel_winch_desc")]
        return [tooltip_line("tooltip.sandstorm.rappel_winch_desc"), tooltip_line("tooltip.sandstorm.rappel_winch_usage")]
    return static_tooltip(cls)


def technical_specs(known):
    source = (JAVA / "technical" / "TechnicalSpecificationRegistry.java").read_text(encoding="utf-8")
    specs = {}
    for match in re.finditer(r"register\(SandStorm(?:Blocks|Items)\.([A-Z0-9_]+),(.*?)\.build\(\)\)", source, re.S):
        name = match.group(1).lower()
        if name not in known:
            print("  technical spec without item", name)
            continue
        lines = []
        for key, rest in re.findall(r'translatable\("([\w.]+)"((?:,\s*[^,()]+)*)\)', match.group(2)):
            args = [a.strip().strip('"') for a in rest.split(",") if a.strip()]
            lines.append(tooltip_line(key, args, "WHITE" if False else ""))
        specs[name] = lines
    return specs


def write_tooltips():
    items = parse_items()
    known = set(items) | set(parse_blocks())
    descriptions = {}
    for name, info in items.items():
        if name not in TOOLTIP_DYNAMIC:
            keys = known_keys()
            lines = [line for line in enum_tooltip(name, info) if json.loads(line[1:line.index(", &[")]) in keys]
            if lines:
                descriptions[name] = lines
    for name in ("sonic_wall_emitter", "exclusion_beacon"):
        descriptions[name] = [tooltip_line(f"tooltip.sandstorm.{name}_desc1", color="GRAY"),
                              tooltip_line(f"tooltip.sandstorm.{name}_desc2", color="AQUA")]
    out = ["pub type Line = (&'static str, &'static [&'static str], u32);", ""]
    for const, table in (("DESCRIPTIONS", descriptions), ("SPECS", technical_specs(known))):
        out.append(f"pub const {const}: &[(&str, &[Line])] = &[")
        for name, lines in sorted(table.items()):
            out.append(f'    ("{name}", &[{", ".join(lines)}]),')
        out.append("];")
        out.append("")
    (HZ / "src" / "tooltips_data.rs").write_text("\n".join(out), encoding="utf-8", newline="\n")


def main():
    blocks, items, skipped = generate()
    sync_resources()
    recipes = parse_machine_recipes()
    write_recipes_rust(recipes)
    write_vanilla_recipes()
    write_tooltips()
    names = declared_ids()
    write_creative_tab(names)
    write_entity_sizes(set(names["entity_type"]))
    dropped = sanitize_tags(names) + sanitize_recipes(names)
    print(f"blocks={blocks} items={items} skipped={len(skipped)} dropped={len(dropped)} machine_recipes={len(recipes)}")
    for line in skipped:
        print("  skipped", line)
    for line in dropped:
        print("  dropped", line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
