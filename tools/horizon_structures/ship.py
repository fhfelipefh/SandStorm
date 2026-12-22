import glob, gzip, io, os, struct, subprocess, sys, tempfile

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..")).replace(os.sep, "/")
MOD = "com.fhfelipefh.sandstorm"
OUT = tempfile.mkdtemp().replace(os.sep, "/")
SRC = OUT + "/src"


def read_nbt(path):
    data = open(path, "rb").read()
    if data[:2] == b"\x1f\x8b":
        data = gzip.decompress(data)
    f = io.BytesIO(data)

    def num(fmt):
        return struct.unpack(fmt, f.read(struct.calcsize(fmt)))[0]

    def text():
        return f.read(num(">H")).decode("utf-8")

    def value(tag):
        if tag in (1, 2, 3, 4, 5, 6):
            return num({1: ">b", 2: ">h", 3: ">i", 4: ">q", 5: ">f", 6: ">d"}[tag])
        if tag == 7:
            return f.read(num(">i"))
        if tag == 8:
            return text()
        if tag == 9:
            kind = num(">b")
            return [value(kind) for _ in range(num(">i"))]
        if tag == 10:
            out = {}
            while True:
                kind = num(">b")
                if kind == 0:
                    return out
                name = text()
                out[name] = value(kind)
        if tag in (11, 12):
            return [num(">i" if tag == 11 else ">q") for _ in range(num(">i"))]
        raise ValueError(tag)

    root = num(">b")
    text()
    return value(root)


def state_text(entry):
    props = entry.get("Properties")
    if not props:
        return entry["Name"]
    return entry["Name"] + "[" + ",".join(f"{k}={v}" for k, v in sorted(props.items())) + "]"


template = read_nbt(ROOT + "/src/main/resources/data/sandstorm/structure/spaceship_crash_site.nbt")
states = [state_text(e) for e in template["palette"]]
lines = [f"{b['pos'][0]} {b['pos'][1]} {b['pos'][2]} {states[b['state']]}" for b in template["blocks"]]
open(OUT + "/template.txt", "w", encoding="utf-8", newline="\n").write("\n".join(lines))


def put(package, name, body):
    path = SRC + "/" + package.replace(".", "/")
    os.makedirs(path, exist_ok=True)
    open(f"{path}/{name}.java", "w", encoding="utf-8").write(f"package {package};\n{body}\n")


MC = "net.minecraft"
STATE = MC + ".world.level.block.state.BlockState"
POS = MC + ".core.BlockPos"
FAPI = "net.fabricmc.fabric.api.event.lifecycle.v1"

put(FAPI, "ServerLevelEvents", """public class ServerLevelEvents { public interface Load { void on(net.minecraft.server.MinecraftServer s, net.minecraft.server.level.ServerLevel l); }
 public static final class Event { public void register(Load l) {} } public static final Event LOAD = new Event(); }""")
put(FAPI, "ServerLifecycleEvents", """public class ServerLifecycleEvents { public interface Started { void on(net.minecraft.server.MinecraftServer s); }
 public static final class Event { public void register(Started l) {} } public static final Event SERVER_STARTED = new Event(); }""")
put(MC + ".core", "Direction", "public enum Direction { DOWN, UP, NORTH, SOUTH, WEST, EAST }")
put(MC + ".core", "BlockPos", """import java.util.Objects;
public class BlockPos { protected int x, y, z;
 public BlockPos(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
 public int getX() { return x; } public int getY() { return y; } public int getZ() { return z; }
 public BlockPos offset(int a, int b, int c) { return new BlockPos(x + a, y + b, z + c); }
 public BlockPos above() { return offset(0, 1, 0); } public BlockPos below() { return offset(0, -1, 0); }
 public BlockPos immutable() { return new BlockPos(x, y, z); }
 @Override public boolean equals(Object o) { return o instanceof BlockPos p && p.x == x && p.y == y && p.z == z; }
 @Override public int hashCode() { return Objects.hash(x, y, z); }
 public static class MutableBlockPos extends BlockPos { public MutableBlockPos(int x, int y, int z) { super(x, y, z); }
  public MutableBlockPos move(Direction d) { if (d == Direction.DOWN) y--; else if (d == Direction.UP) y++; return this; } } }""")
put(MC + ".world.level.block", "Block", f"""public class Block {{ public final String id; public Block(String id) {{ this.id = id; }}
 public {STATE} defaultBlockState() {{ return new {STATE}(this, new java.util.TreeMap<>()); }} }}""")
put(MC + ".world.level.block.state", "BlockState", """import net.minecraft.world.level.block.Block;
public class BlockState { public final Block block; public final java.util.TreeMap<String, String> props;
 static final java.util.Set<String> SOFT = java.util.Set.of("minecraft:air", "minecraft:dead_bush", "minecraft:torch", "minecraft:wall_torch", "minecraft:short_dry_grass", "minecraft:tall_dry_grass", "minecraft:water", "minecraft:lava");
 public BlockState(Block block, java.util.TreeMap<String, String> props) { this.block = block; this.props = props; }
 public <T> BlockState setValue(String name, T value) { var m = new java.util.TreeMap<>(props); m.put(name, value.toString().toLowerCase()); return new BlockState(block, m); }
 public boolean is(Block other) { return block.id.equals(other.id); }
 public boolean isAir() { return block.id.equals("minecraft:air"); }
 public boolean isSolid() { return !SOFT.contains(block.id); }
 public String text() { if (props.isEmpty()) return block.id; var s = new java.util.StringJoiner(",", block.id + "[", "]"); props.forEach((k, v) -> s.add(k + "=" + v)); return s.toString(); } }""")
BLOCKS = ["AIR", "SAND", "SANDSTONE", "STONE", "DEEPSLATE", "CHEST", "TRAPPED_CHEST", "TORCH", "WALL_TORCH", "POLISHED_DEEPSLATE", "POLISHED_BASALT", "IRON_BLOCK", "PRISMARINE", "TINTED_GLASS", "SEA_LANTERN", "CRYING_OBSIDIAN", "SMOOTH_STONE", "SMOOTH_STONE_SLAB"]
put(MC + ".world.level.block", "Blocks", "public class Blocks {\n" + "".join(f' public static final Block {n} = new Block("minecraft:{n.lower()}");\n' for n in BLOCKS) + "}")
put(MC + ".world.level.block", "FurnaceBlock", 'public class FurnaceBlock { public static final String FACING = "facing"; }')
S = MOD + ".content.block"
OWN = ["SANDSTONE_WORKBENCH", "PRINTER_3D", "NANITE_FABRICATOR", "DESALINATION_FILTER", "SANDSTONE_FURNACE", "SANDSTONE_CRATE", "WIRELESS_SOLAR_RECEIVER", "WIRELESS_SOLAR_RECEIVER_TIER2"]
registry = open(ROOT + "/src/main/java/com/fhfelipefh/sandstorm/content/block/SandStormBlocks.java", encoding="utf-8").read()
for n in OWN:
    assert f'"{n.lower()}"' in registry, n
put(S, "SandStormBlocks", "import net.minecraft.world.level.block.Block;\npublic class SandStormBlocks {\n" + "".join(f' public static final Block {n} = new Block("sandstorm:{n.lower()}");\n' for n in OWN) + "}")
for name in ["NaniteFabricatorBlock", "Printer3DBlock", "SandstoneCrateBlock"]:
    put(S, name, f'public class {name} {{ public static final String FACING = "facing"; }}')
put(S, "WirelessSolarReceiverManager", f"public class WirelessSolarReceiverManager {{ public static void registerReceiver(Object dimension, {POS} pos, int tier) {{}} }}")
put(MC + ".world.level.block.entity", "BlockEntity", "public class BlockEntity { public void setChanged() {} }")
put(S + ".entity", "WirelessSolarReceiverBlockEntity", """public class WirelessSolarReceiverBlockEntity extends net.minecraft.world.level.block.entity.BlockEntity { public long stored;
 public WirelessSolarReceiverBlockEntity getEnergyStorage() { return this; } public void setStoredEnergy(long v) { stored = v; } }""")
put(MOD + ".content.survival", "SpawnSafety", f"""public class SpawnSafety {{ public static boolean isSafePosition(net.minecraft.server.level.ServerLevel l, {POS} p) {{
 return !l.getBlockState(p).isSolid() && !l.getBlockState(p.above()).isSolid() && l.getBlockState(p.below()).isSolid(); }} }}""")
put(MOD + ".core", "SandStormMod", """public class SandStormMod { public static final class Log { public void info(String s, Object... a) {} } public static final Log LOGGER = new Log();
 public static String id(String path) { return "sandstorm:" + path; } }""")
W = MOD + ".content.world"
put(W, "SandStormWorldHelper", "public class SandStormWorldHelper { public static boolean isSandStormWorld(net.minecraft.server.MinecraftServer s) { return true; } }")
put(W, "SandStormLootTables", 'public class SandStormLootTables { public static final String SPAWN_BONUS_CHEST = "sandstorm:chests/spawn_bonus_chest"; }')
put(W, "SpaceshipSavedData", f"""public class SpaceshipSavedData {{ public static final Object TYPE = new Object(); boolean placed; int version; {POS} cabin = new {POS}(0, 64, 0);
 public boolean isPlaced() {{ return placed; }} public void setPlaced(boolean v) {{ placed = v; }} public {POS} getCabinPos() {{ return cabin; }}
 public void setCabinPos(int x, int y, int z) {{ cabin = new {POS}(x, y, z); }} public int getDesignVersion() {{ return version; }} public void setDesignVersion(int v) {{ version = v; }} }}""")
put(MC + ".world", "RandomizableContainer", f"""public interface RandomizableContainer {{ static void setBlockEntityLootTable(net.minecraft.server.level.ServerLevel l, Object random, {POS} pos, String table) {{ l.loot.put(pos, table); }} }}""")
put(MC + ".world.level", "Level", 'public class Level { public static final String OVERWORLD = "minecraft:overworld"; }')
put(MC + ".world.level.gamerules", "GameRules", """public class GameRules { public static final Boolean SPAWN_PHANTOMS = true, ALLOW_ENTERING_NETHER_USING_PORTALS = true, SPAWN_MOBS = true, SPAWN_MONSTERS = true, SPAWN_PATROLS = true, SPAWN_WANDERING_TRADERS = true, SPAWN_WARDENS = true, WATER_SOURCE_CONVERSION = true, BLOCK_DROPS = true;
 public static final Integer RESPAWN_RADIUS = 1; public <T> void set(T rule, T value, Object server) {} }""")
put(MC + ".world.level.levelgen", "Heightmap", "public class Heightmap { public enum Types { WORLD_SURFACE, MOTION_BLOCKING } }")
put(MC + ".world.level.levelgen", "WorldGenSettings", """public class WorldGenSettings { public boolean bonus;
 public WorldGenSettings options() { return this; } public boolean generateBonusChest() { return bonus; } }""")
T = MC + ".world.level.levelgen.structure.templatesystem"
put(T, "StructurePlaceSettings", "public class StructurePlaceSettings { public StructurePlaceSettings setIgnoreEntities(boolean b) { return this; } }")
put(T, "StructureTemplate", f"""public class StructureTemplate {{ public java.util.List<String> lines;
 public boolean placeInWorld(net.minecraft.server.level.ServerLevel l, {POS} at, {POS} pivot, StructurePlaceSettings s, Object random, int flags) {{
  for (String line : lines) {{ var p = line.split(" "); l.setBlock(at.offset(Integer.parseInt(p[0]), Integer.parseInt(p[1]), Integer.parseInt(p[2])), new {STATE}(new net.minecraft.world.level.block.Block(p[3]), new java.util.TreeMap<>()), flags); }}
  return true; }} }}""")
put(T, "StructureTemplateManager", """public class StructureTemplateManager { public StructureTemplate template;
 public java.util.Optional<StructureTemplate> get(String id) { return java.util.Optional.of(template); } }""")
put(MC + ".world.level.storage", "LevelData", f"""public class LevelData {{ public static class RespawnData {{ public static RespawnData of(String d, {POS} p, float a, float b) {{ return new RespawnData(); }} }} }}""")
put(MC + ".server", "MinecraftServer", f"""public class MinecraftServer {{ public net.minecraft.server.level.ServerLevel level;
 public final net.minecraft.world.level.gamerules.GameRules rules = new net.minecraft.world.level.gamerules.GameRules();
 public final {T}.StructureTemplateManager templates = new {T}.StructureTemplateManager();
 public final net.minecraft.world.level.levelgen.WorldGenSettings settings = new net.minecraft.world.level.levelgen.WorldGenSettings();
 public net.minecraft.world.level.gamerules.GameRules getGameRules() {{ return rules; }}
 public {T}.StructureTemplateManager getStructureTemplateManager() {{ return templates; }}
 public net.minecraft.world.level.levelgen.WorldGenSettings getWorldGenSettings() {{ return settings; }}
 public net.minecraft.server.level.ServerLevel overworld() {{ return level; }} }}""")
put(MC + ".server.level", "ServerLevel", f"""import {POS}; import {STATE}; import net.minecraft.world.level.block.Block; import net.minecraft.world.level.block.entity.BlockEntity;
public class ServerLevel {{
 public final java.util.HashMap<BlockPos, BlockState> written = new java.util.HashMap<>();
 public final java.util.HashMap<BlockPos, String> loot = new java.util.HashMap<>();
 public final java.util.HashMap<BlockPos, BlockEntity> entities = new java.util.HashMap<>();
 public java.util.function.Function<BlockPos, String> terrain; public net.minecraft.server.MinecraftServer server;
 public net.minecraft.server.MinecraftServer getServer() {{ return server; }}
 public String dimension() {{ return "minecraft:overworld"; }}
 public int getMinY() {{ return -64; }} public int getMaxY() {{ return 319; }}
 public Object getRandom() {{ return null; }}
 public BlockState base(BlockPos p) {{ return new Block(terrain.apply(p)).defaultBlockState(); }}
 public BlockState getBlockState(BlockPos p) {{ var s = written.get(p); return s != null ? s : base(p); }}
 public boolean setBlock(BlockPos p, BlockState s, int flags) {{ var at = p.immutable(); var old = getBlockState(at); written.put(at, s);
  if (!old.block.id.equals(s.block.id)) {{ entities.remove(at); loot.remove(at);
   if (s.block.id.equals("sandstorm:wireless_solar_receiver")) entities.put(at, new {S}.entity.WirelessSolarReceiverBlockEntity()); }}
  return true; }}
 public BlockEntity getBlockEntity(BlockPos p) {{ return entities.get(p); }}
 public int getHeight(net.minecraft.world.level.levelgen.Heightmap.Types t, int x, int z) {{
  for (int y = 200; y >= -64; y--) if (!getBlockState(new BlockPos(x, y, z)).isAir()) return y + 1; return -64; }}
 public static class Chunk {{ public void markUnsaved() {{}} }}
 public Chunk getChunk(int x, int z) {{ return new Chunk(); }}
 public static class Storage {{ final {W}.SpaceshipSavedData data = new {W}.SpaceshipSavedData();
  public {W}.SpaceshipSavedData computeIfAbsent(Object type) {{ return data; }} public void set(Object type, {W}.SpaceshipSavedData d) {{}} }}
 private final Storage storage = new Storage(); public Storage getDataStorage() {{ return storage; }}
 public void setRespawnData(Object d) {{}} }}""")
put(W, "ShipDump", f"""import {POS}; import net.minecraft.server.MinecraftServer; import net.minecraft.server.level.ServerLevel; import net.minecraft.world.level.block.Blocks;
public class ShipDump {{
 static int surface(int s, int x, int z) {{
  if (s == 1) return 72 + Math.abs(Math.floorMod(x, 24) - 12) / 2 + Math.abs(Math.floorMod(z, 18) - 9) / 2;
  if (s == 2) return x >= 10 && x <= 30 && z >= -30 && z <= 0 ? 95 : 75;
  return 79; }}
 static String terrain(int s, BlockPos p) {{
  int x = p.getX(), y = p.getY(), z = p.getZ(), h = surface(s, x, z);
  if (s == 3) {{
   if (x == 1 && y == 73 && z == 5) return "minecraft:chest";
   if (x == 1 && y == 74 && z == 6) return "minecraft:torch";
   if (x == -3 && y == 78 && z == -2) return "minecraft:trapped_chest";
   if (y >= 70 && y <= 75 && x >= -5 && x <= 5 && z >= -6 && z <= 8) return "minecraft:air";
   if (y == h + 1 && Math.floorMod(x * 7 + z, 11) == 0) return "minecraft:dead_bush"; }}
  if (y > h) return "minecraft:air";
  if (y > h - 4) return s == 2 ? "minecraft:stone" : "minecraft:sand";
  return y > h - 12 ? "minecraft:sandstone" : "minecraft:stone"; }}
 public static void main(String[] args) throws Exception {{
  var out = new StringBuilder();
  for (int s = 0; s < 4; s++) {{
   final int scenario = s;
   var server = new MinecraftServer(); var level = new ServerLevel(); server.level = level; level.server = server;
   level.terrain = p -> terrain(scenario, p);
   server.templates.template = new net.minecraft.world.level.levelgen.structure.templatesystem.StructureTemplate();
   server.templates.template.lines = java.nio.file.Files.readAllLines(java.nio.file.Path.of(args[0]));
   server.settings.bonus = s == 3;
   SpaceshipLandingManager.onServerStarted(server);
   SpaceshipLandingManager.ensureSpaceshipPlaced(server, level);
   BlockPos cabin = SpaceshipLandingManager.getCabinSpawnPos();
   level.setBlock(cabin, Blocks.AIR.defaultBlockState(), 3);
   level.setBlock(cabin.above(), Blocks.AIR.defaultBlockState(), 3);
   level.setBlock(cabin.below(), Blocks.SMOOTH_STONE_SLAB.defaultBlockState(), 3);
   out.append("S ").append(s).append(' ').append(cabin.getY() - 1).append(' ').append(s == 3 ? 1 : 0).append('\\n');
   var cells = new java.util.ArrayList<BlockPos>();
   for (var e : level.written.entrySet()) if (!e.getValue().text().equals(level.base(e.getKey()).text())) cells.add(e.getKey());
   cells.sort(java.util.Comparator.<BlockPos>comparingInt(BlockPos::getY).thenComparingInt(BlockPos::getZ).thenComparingInt(BlockPos::getX));
   for (int i = 0; i < cells.size();) {{
    var p = cells.get(i); var state = level.written.get(p).text(); int n = 1;
    while (i + n < cells.size() && cells.get(i + n).equals(p.offset(n, 0, 0)) && level.written.get(cells.get(i + n)).text().equals(state)) n++;
    out.append("B ").append(p.getX()).append(' ').append(p.getY()).append(' ').append(p.getZ()).append(' ').append(n).append(' ').append(state).append('\\n');
    i += n; }}
   for (var e : level.loot.entrySet()) out.append("L ").append(e.getKey().getX()).append(' ').append(e.getKey().getY()).append(' ').append(e.getKey().getZ()).append(' ').append(e.getValue()).append('\\n');
   for (var e : level.entities.entrySet()) if (e.getValue() instanceof {S}.entity.WirelessSolarReceiverBlockEntity r) out.append("E ").append(e.getKey().getX()).append(' ').append(e.getKey().getY()).append(' ').append(e.getKey().getZ()).append(' ').append(r.stored).append('\\n');
  }}
  java.nio.file.Files.writeString(java.nio.file.Path.of(args[1]), out);
 }} }}""")
manager = SRC + "/" + W.replace(".", "/") + "/SpaceshipLandingManager.java"
open(manager, "w", encoding="utf-8").write(open(ROOT + "/src/main/java/com/fhfelipefh/sandstorm/content/world/SpaceshipLandingManager.java", encoding="utf-8").read())
sources = glob.glob(SRC + "/**/*.java", recursive=True)
if subprocess.run(["javac", "-encoding", "utf-8", "-nowarn", "-d", OUT + "/classes"] + sources).returncode:
    sys.exit(1)
subprocess.run(["java", "-cp", OUT + "/classes", W + ".ShipDump", OUT + "/template.txt", OUT + "/dump.txt"], check=True)
dump = open(OUT + "/dump.txt", encoding="utf-8").read().replace("\r", "")
rust = 'pub const TEMPLATE_DATA: &str = r##"\n' + "\n".join(lines) + '\n"##;\n\npub const JAVA_DUMP: &str = r##"\n' + dump + '"##;\n'
open(ROOT + "/horizon/src/ship_java_dump.rs", "w", encoding="utf-8", newline="\n").write(rust)
print(len(lines), "template blocks,", dump.count("\n"), "dump lines")
