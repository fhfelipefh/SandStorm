import glob, os, re, shutil, subprocess, sys, tempfile
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..")).replace(os.sep, "/")
J = ROOT + "/src/main/java/com/fhfelipefh/sandstorm/content"
D = J + "/world/dungeon"
OUT = tempfile.mkdtemp().replace(os.sep, "/")
SRC = OUT + "/src"
shutil.rmtree(SRC, ignore_errors=True)
files = sorted(glob.glob(D + "/*Catalog.java")) + [D + "/" + n + ".java" for n in ["BaseDungeonComponent","BasePetraDungeonComponent","DungeonComponent","DungeonDirection","DungeonRotation","DungeonSocket","RotatedComponent"]]
text = "".join(open(f, encoding="utf-8").read() for f in files)
def names(prefix):
    return sorted(set(re.findall(r"\b" + prefix + r"\.([A-Z_0-9]+)\b", text)))
def put(pkg, name, body):
    p = SRC + "/" + pkg.replace(".", "/")
    os.makedirs(p, exist_ok=True)
    open(p + "/" + name + ".java", "w", encoding="utf-8").write("package " + pkg + ";\n" + body)

MC = "net.minecraft"
SS = "com.fhfelipefh.sandstorm.content"
STATE = "net.minecraft.world.level.block.state.BlockState"
PROPS = "net.minecraft.world.level.block.state.properties"
put(PROPS, "Property", "public class Property<T> { public final String name; public Property(String n){name=n;} }")
put(PROPS, "BooleanProperty", "public class BooleanProperty extends Property<Boolean> { public BooleanProperty(String n){super(n);} }")
put(PROPS, "AttachFace", "public enum AttachFace { FLOOR, WALL, CEILING }")
put(PROPS, "DoubleBlockHalf", "public enum DoubleBlockHalf { UPPER, LOWER }")
dirs = ["DOWN","UP","NORTH","SOUTH","WEST","EAST"]
fields = ""
for n in names("BlockStateProperties"):
    kind = "Property<net.minecraft.core.Direction>" if n.endswith("FACING") else "BooleanProperty"
    fields += f" public static final {kind} {n} = new " + ("Property<>" if n.endswith("FACING") else "BooleanProperty") + f"(\"{'facing' if n.endswith('FACING') else n.lower()}\");\n"
put(PROPS, "BlockStateProperties", "public class BlockStateProperties {\n" + fields + "}")
hz = ["minecraft:chest","minecraft:anvil","minecraft:ladder","minecraft:grindstone","minecraft:red_sandstone_stairs","minecraft:lever","minecraft:iron_door"]
for bs in glob.glob(ROOT + "/horizon/assets/sandstorm/blockstates/*.json"):
    body = open(bs, encoding="utf-8").read()
    if "facing=north" in body and "facing=up" not in body: hz.append("sandstorm:" + os.path.basename(bs)[:-5])
put("net.minecraft.world.level.block", "Facings", "public class Facings { public static final java.util.Set<String> HORIZONTAL = java.util.Set.of(" + ",".join('"%s"' % h for h in hz) + "); }")
put("net.minecraft.world.level.block", "Block", f"""
public class Block {{ public final String id; public Block(String i){{id=i;}}
 public {STATE} defaultBlockState(){{ var m=new java.util.TreeMap<String,String>(); if(Facings.HORIZONTAL.contains(id)) m.put("facing","north"); return new {STATE}(this, m);}}
 public net.minecraft.world.item.Item asItem(){{return new net.minecraft.world.item.Item(id);}} }}""")
put("net.minecraft.world.level.block.state", "BlockState", f"""
import net.minecraft.world.level.block.Block; import {PROPS}.Property;
public class BlockState {{ public final Block block; public final java.util.TreeMap<String,String> props;
 public BlockState(Block b, java.util.TreeMap<String,String> p){{block=b;props=p;}}
 static String ser(Object v){{ return v.toString().toLowerCase(); }}
 public <T> BlockState setValue(Property<T> p, T v){{ var m=new java.util.TreeMap<>(props); m.put(p.name, ser(v)); return new BlockState(block,m); }}
 @SuppressWarnings("unchecked") public <T> T getValue(Property<T> p){{ return (T) net.minecraft.core.Direction.valueOf(props.get(p.name).toUpperCase()); }}
 public boolean hasProperty(Property<?> p){{ return props.containsKey(p.name); }}
 public boolean is(Block b){{ return block==b; }} public Block getBlock(){{return block;}}
 public boolean isAir(){{ return block.id.equals("minecraft:air"); }}
 public boolean isSolid(){{ return !isAir(); }}
 public String text(){{ if(props.isEmpty()) return block.id; var s=new StringBuilder(block.id).append('['); boolean first=true;
   for(var e:props.entrySet()){{ if(!first)s.append(','); first=false; s.append(e.getKey()).append('=').append(e.getValue()); }} return s.append(']').toString(); }}
 @Override public boolean equals(Object o){{ return o instanceof BlockState b && b.block==block && b.props.equals(props); }}
 @Override public int hashCode(){{ return text().hashCode(); }} }}""")

PB = "public static final "
FACING = f"{PB}{PROPS}.Property<net.minecraft.core.Direction> FACING = new {PROPS}.Property<>(\"facing\");"
def block_class(pkg, name, body):
    put(pkg, name, f"import {PROPS}.*; import net.minecraft.core.*;\npublic class {name} extends net.minecraft.world.level.block.Block {{ public {name}(String i){{super(i);}}\n{body}\n}}")
B = "net.minecraft.world.level.block"
S = SS + ".block"
block_class(B, "ChestBlock", FACING)
block_class(B, "DoorBlock", FACING + f"{PB}Property<DoubleBlockHalf> HALF = new Property<>(\"half\");")
block_class(B, "LeverBlock", FACING + f"{PB}Property<AttachFace> FACE = new Property<>(\"face\");")
block_class(S, "CryoReactorCoreBlock", f"{PB}BooleanProperty OPERATIONAL = new BooleanProperty(\"operational\");")
pipe = f"""{PB}java.util.Map<Direction, BooleanProperty> PROPERTY_BY_DIRECTION = new java.util.LinkedHashMap<>();
 static {{ for (Direction d : Direction.values()) PROPERTY_BY_DIRECTION.put(d, new BooleanProperty(d.name().toLowerCase())); }}
 public static boolean canConnect(net.minecraft.world.level.LevelAccessor l, BlockPos p, Direction d) {{ return false; }}"""
block_class(S, "FiberglassChemicalPipeBlock", pipe)
block_class(S, "SmartFluidPipeBlock", pipe)
block_class(S, "QuantumSleeperPodBlock", f"{PB}Property<DoubleBlockHalf> HALF = new Property<>(\"half\");" + FACING)
block_class(S, "RustingBlock", f"""{PB}Property<Integer> RUST = new Property<>("rust");
 public static int selectRuinRust(net.minecraft.util.RandomSource r) {{ int roll = r.nextInt(100); return roll < 5 ? 0 : roll < 30 ? 1 : 2; }}""")
block_class(S, "VaultDoorControllerBlock", FACING + f"""{PB}BooleanProperty OPEN = new BooleanProperty("open");{PB}BooleanProperty POWERED = new BooleanProperty("powered");
 public static BlockPos getRelativePos(BlockPos c, Direction facing, int col, int row) {{ int off = col - 1; Direction h = off < 0 ? facing.getCounterClockWise() : facing.getClockWise(); return c.relative(h, Math.abs(off)).above(row); }}""")
block_class(S, "VaultDoorDummyBlock", FACING + f"{PB}Property<Integer> COL = new Property<>(\"col\");{PB}Property<Integer> ROW = new Property<>(\"row\");")
vc = open(J + "/block/VerticalConnection.java", encoding="utf-8").read()
consts = re.search(r"enum VerticalConnection[^{]*\{(.*?);", vc, re.S).group(1)
consts = [c.strip().split("(")[0] for c in consts.split(",") if c.strip()]
put(S, "VerticalConnection", "public enum VerticalConnection { " + ", ".join(consts) + " }")
block_class(S, "VaultWallPanelBlock", f"{PB}Property<VerticalConnection> VERTICAL = new Property<>(\"vertical\");" + FACING)

special = {"CHEST": "ChestBlock", "IRON_DOOR": "DoorBlock", "LEVER": "LeverBlock"}
put(B, "Blocks", "public class Blocks {\n" + "".join(f" {PB}Block {n} = new {special.get(n,'Block')}(\"minecraft:{n.lower()}\");\n" for n in names("Blocks")) + "}")
sbj = open(J + "/block/SandStormBlocks.java", encoding="utf-8").read()
own = {"FIBERGLASS_CHEMICAL_PIPE": "FiberglassChemicalPipeBlock", "VAULT_DOOR_CONTROLLER": "VaultDoorControllerBlock"}
decl = ""
for n in names("SandStormBlocks"):
    m = re.search(r"\b" + n + r"\s*=\s*register\w*\(\s*\"([a-z_0-9/]+)\"", sbj)
    bid = m.group(1) if m else n.lower()
    cls = own.get(n, "net.minecraft.world.level.block.Block")
    decl += f" {PB}{cls} {n} = new {cls}(\"sandstorm:{bid}\");\n"
put(S, "SandStormBlocks", "public class SandStormBlocks {\n" + decl + "}")
put("net.minecraft.world.item", "Item", "public class Item { public final String id; public Item(String i){id=i;} }")
put("net.minecraft.world.item", "Items", "public class Items {\n" + "".join(f" {PB}Item {n} = new Item(\"minecraft:{n.lower()}\");\n" for n in names("Items")) + "}")
sij = open(J + "/item/SandStormItems.java", encoding="utf-8").read()
decl = ""
for n in names("SandStormItems"):
    m = re.search(r"\b" + n + r"\s*=\s*register\w*\(\s*\"([a-z_0-9/]+)\"", sij)
    decl += f" {PB}net.minecraft.world.item.Item {n} = new net.minecraft.world.item.Item(\"sandstorm:{m.group(1) if m else n.lower()}\");\n"
put(SS + ".item", "SandStormItems", "public class SandStormItems {\n" + decl + "}")
put("net.minecraft.world.item", "ItemStack", "public class ItemStack { public final Item item; public final int count; public ItemStack(Item i){this(i,1);} public ItemStack(Item i,int c){item=i;count=c;} public ItemStack(net.minecraft.world.level.block.Block b,int c){this(b.asItem(),c);} }")
put("net.minecraft.world", "Container", "public interface Container { void setItem(int s, net.minecraft.world.item.ItemStack i); int getContainerSize(); default void clearContent(){} }")
put("net.minecraft.world.level.block.entity", "BlockEntity", "public class BlockEntity { public void setChanged(){} }")
put("net.minecraft.world.level.block.entity", "ChestBlockEntity", "public class ChestBlockEntity extends BlockEntity implements net.minecraft.world.Container { public final java.util.TreeMap<Integer,net.minecraft.world.item.ItemStack> items = new java.util.TreeMap<>(); public void setItem(int s, net.minecraft.world.item.ItemStack i){items.put(s,i);} public int getContainerSize(){return 27;} public void clearContent(){items.clear();} }")
put(S + ".entity", "SolidStateAccumulatorBlockEntity", "public class SolidStateAccumulatorBlockEntity extends net.minecraft.world.level.block.entity.BlockEntity { public static final long DEFAULT_CAPACITY = 500000; public long energy; public void setStoredEnergy(long e){energy=e;} }")
E = SS + ".entity"
put(E, "SandStormEntities", "public class SandStormEntities { public static final String DEFECTIVE_SENTINEL = \"sandstorm:defective_sentinel\"; }")
put(E, "DefectiveSentinelEntity", "public class DefectiveSentinelEntity { public final String type; public double x,y,z; public DefectiveSentinelEntity(String t, net.minecraft.server.level.ServerLevel l){type=t;} public void setPos(double a,double b,double c){x=a;y=b;z=c;} public void setPersistenceRequired(){} public static boolean canSpawnInArea(net.minecraft.server.level.ServerLevel l, net.minecraft.core.BlockPos p){return true;} }")
C = "net.minecraft.core"
put(C, "Direction", """public enum Direction { DOWN, UP, NORTH, SOUTH, WEST, EAST;
 public enum Axis { X, Y, Z; public boolean isVertical(){return this==Y;} }
 public Axis getAxis(){ return switch(this){ case DOWN,UP -> Axis.Y; case NORTH,SOUTH -> Axis.Z; default -> Axis.X; }; }
 public enum Plane implements Iterable<Direction> { HORIZONTAL; public java.util.Iterator<Direction> iterator(){ return java.util.List.of(NORTH,EAST,SOUTH,WEST).iterator(); } }
 public Direction getClockWise(){ return switch(this){ case NORTH->EAST; case EAST->SOUTH; case SOUTH->WEST; case WEST->NORTH; default->this; }; }
 public Direction getCounterClockWise(){ return getClockWise().getClockWise().getClockWise(); }
 public Direction getOpposite(){ return switch(this){ case NORTH->SOUTH; case SOUTH->NORTH; case EAST->WEST; case WEST->EAST; case UP->DOWN; default->UP; }; } }""")
put(C, "BlockPos", """public record BlockPos(int x,int y,int z) {
 public int getX(){return x;} public int getY(){return y;} public int getZ(){return z;}
 public BlockPos offset(int a,int b,int c){return new BlockPos(x+a,y+b,z+c);} public BlockPos offset(BlockPos o){return offset(o.x,o.y,o.z);}
 public BlockPos above(){return offset(0,1,0);} public BlockPos above(int n){return offset(0,n,0);}
 public BlockPos below(){return offset(0,-1,0);} public BlockPos below(int n){return offset(0,-n,0);}
 public BlockPos relative(Direction d){return relative(d,1);}
 public BlockPos relative(Direction d,int n){ return switch(d){ case DOWN->below(n); case UP->above(n); case NORTH->offset(0,0,-n); case SOUTH->offset(0,0,n); case WEST->offset(-n,0,0); case EAST->offset(n,0,0); }; }
 public BlockPos north(){return relative(Direction.NORTH);} public BlockPos south(){return relative(Direction.SOUTH);}
 public BlockPos east(){return relative(Direction.EAST);} public BlockPos west(){return relative(Direction.WEST);} }""")
put("net.minecraft.resources", "Identifier", "public record Identifier(String namespace,String path) { public static Identifier fromNamespaceAndPath(String a,String b){return new Identifier(a,b);} }")
put("net.minecraft.util", "RandomSource", "public class RandomSource { private final java.util.Random r; public RandomSource(long s){r=new java.util.Random(s);} public int nextInt(int n){return r.nextInt(n);} public boolean nextBoolean(){return r.nextBoolean();} }")
put("net.minecraft.world.level", "LevelAccessor", f"public interface LevelAccessor {{ {STATE} getBlockState(net.minecraft.core.BlockPos p); boolean setBlock(net.minecraft.core.BlockPos p, {STATE} s, int f); }}")
put("net.minecraft.server.level", "ServerLevel", f"""import net.minecraft.core.BlockPos; import {STATE}; import net.minecraft.world.level.block.Blocks;
public class ServerLevel implements net.minecraft.world.level.LevelAccessor {{
 public final java.util.LinkedHashMap<BlockPos,BlockState> blocks = new java.util.LinkedHashMap<>();
 public final java.util.HashMap<BlockPos,net.minecraft.world.level.block.entity.BlockEntity> entities = new java.util.HashMap<>();
 public final java.util.ArrayList<Object> spawned = new java.util.ArrayList<>();
 public final net.minecraft.util.RandomSource random; public ServerLevel(long s){{random=new net.minecraft.util.RandomSource(s);}}
 public net.minecraft.util.RandomSource getRandom(){{return random;}}
 public BlockState getBlockState(BlockPos p){{ var s=blocks.get(p); return s!=null?s:(p.y()<0?Blocks.DEEPSLATE:Blocks.AIR).defaultBlockState(); }}
 public boolean setBlock(BlockPos p, BlockState s, int f){{ blocks.put(p,s); entities.remove(p);
   if (s.block == Blocks.CHEST) entities.put(p, new net.minecraft.world.level.block.entity.ChestBlockEntity());
   if (s.block.id.equals("sandstorm:solid_state_accumulator")) entities.put(p, new {S}.entity.SolidStateAccumulatorBlockEntity());
   return true; }}
 public net.minecraft.world.level.block.entity.BlockEntity getBlockEntity(BlockPos p){{return entities.get(p);}}
 public boolean addFreshEntity(Object e){{spawned.add(e);return true;}} }}""")
put(D.split("/java/")[1].replace("/", "."), "NbtDungeonComponent", """import net.minecraft.resources.Identifier;
public class NbtDungeonComponent implements DungeonComponent { final String id; final int weight; final boolean unique; final java.util.Map<DungeonDirection,DungeonSocket> sockets; public final Identifier template;
 public NbtDungeonComponent(String id, Identifier t, int w, boolean u, java.util.Map<DungeonDirection,DungeonSocket> s, DungeonComponent f){this.id=id;template=t;weight=w;unique=u;sockets=s;}
 public String id(){return id;} public int weight(){return weight;} public boolean isUnique(){return unique;}
 public DungeonSocket getSocket(DungeonDirection d){return sockets.getOrDefault(d,DungeonSocket.SOLID);}
 public void build(net.minecraft.server.level.ServerLevel l, net.minecraft.core.BlockPos o, DungeonRotation r, net.minecraft.util.RandomSource x, int s){} }""")
text += " Blocks.DEEPSLATE Blocks.AIR "
for f in files:
    pkg = f.split("/java/")[1].replace("\\", "/").rsplit("/", 1)[0].replace("/", ".")
    dst = SRC + "/" + pkg.replace(".", "/") + "/" + os.path.basename(f)
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    shutil.copy(f, dst)

catalogs = [os.path.basename(f)[:-5] for f in sorted(glob.glob(D + "/*Catalog.java"))]
calls = ""
for c in catalogs:
    body = open(f"{D}/{c}.java", encoding="utf-8").read()
    getters = re.findall(r"public static DungeonComponent (get\w+)\(\)", body)
    calls += f"  all.addAll({c}.getComponents());\n" + "".join(f"  all.add({c}.{g}());\n" for g in getters)
put("com.fhfelipefh.sandstorm.content.world.dungeon", "Dump", """import net.minecraft.core.BlockPos;
public class Dump { public static void main(String[] a) throws Exception {
 var all = new java.util.ArrayList<DungeonComponent>();
""" + calls + """
 var seen = new java.util.HashSet<String>(); var out = new StringBuilder();
 for (var c : all) { if (!seen.add(c.id())) continue;
  String sockets=""; for (var d : new String[]{"NORTH","EAST","SOUTH","WEST"}) sockets += " " + c.getSocket(DungeonDirection.valueOf(d));
  out.append("C ").append(c.id()).append(' ').append(c.weight()).append(' ').append(c.isUnique()).append(sockets).append('\\n');
  if (c instanceof NbtDungeonComponent n) { out.append("T ").append(n.template.namespace()).append(':').append(n.template.path()).append('\\n'); continue; }
  for (var rot : new DungeonRotation[]{DungeonRotation.NONE}) for (int v=0; v<VARIANTS; v++) {
   var level = new net.minecraft.server.level.ServerLevel(31L*v+c.id().hashCode());
   c.build(level, new BlockPos(0,0,0), rot, level.getRandom(), 7);
   out.append("V ").append(rot.getSteps()).append('\\n');
   for (var e : level.blocks.entrySet()) { var p=e.getKey(); out.append("B ").append(p.x()).append(' ').append(p.y()).append(' ').append(p.z()).append(' ').append(e.getValue().text()).append('\\n');
     var be = level.entities.get(p);
     if (be instanceof net.minecraft.world.level.block.entity.ChestBlockEntity ch && !ch.items.isEmpty()) { out.append("I ").append(p.x()).append(' ').append(p.y()).append(' ').append(p.z()); for (var it : ch.items.entrySet()) out.append(' ').append(it.getKey()).append('=').append(it.getValue().item.id).append('*').append(it.getValue().count); out.append('\\n'); }
     if (be instanceof com.fhfelipefh.sandstorm.content.block.entity.SolidStateAccumulatorBlockEntity acc && acc.energy>0) out.append("A ").append(p.x()).append(' ').append(p.y()).append(' ').append(p.z()).append(' ').append(acc.energy).append('\\n'); }
   for (var o : level.spawned) if (o instanceof com.fhfelipefh.sandstorm.content.entity.DefectiveSentinelEntity s) out.append("E ").append(s.type).append(' ').append(s.x).append(' ').append(s.y).append(' ').append(s.z).append('\\n');
  }
 }
 java.nio.file.Files.writeString(java.nio.file.Path.of(a[0]), out);
} static final int VARIANTS = 3; }""")
srcs = glob.glob(SRC + "/**/*.java", recursive=True)
r = subprocess.run(["javac", "-encoding", "utf-8", "-nowarn", "-d", OUT + "/classes"] + srcs)
if r.returncode: sys.exit(1)
subprocess.run(["java", "-cp", OUT + "/classes", "com.fhfelipefh.sandstorm.content.world.dungeon.Dump", OUT + "/dump.txt"], check=True)

def b36(n):
    d="0123456789abcdefghijklmnopqrstuvwxyz"; o=""
    while True:
        o=d[n%36]+o; n//=36
        if not n: return o
palette=[]; rooms=[]
for line in open(OUT+"/dump.txt",encoding="utf-8").read().split("\n"):
    if not line: continue
    p=line.split(" ")
    if p[0]=="C": rooms.append({"head":line,"t":None,"v":[]})
    elif p[0]=="T": rooms[-1]["t"]=line
    elif p[0]=="V": rooms[-1]["v"].append({"cells":{},"extra":[]})
    elif p[0]=="B":
        if p[4] not in palette: palette.append(p[4])
        rooms[-1]["v"][-1]["cells"][(int(p[2]),int(p[3]),int(p[1]))]=palette.index(p[4])
    else: rooms[-1]["v"][-1]["extra"].append(line)
out=["P "+" ".join(palette)]
for r in rooms:
    out.append(r["head"])
    if r["t"]: out.append(r["t"]); continue
    seen=[]
    for v in r["v"]:
        runs=[]; cur=None; n=0
        for y in range(-8,9):
            for z in range(7):
                for x in range(7):
                    c=v["cells"].get((y,z,x))
                    if n and c==cur: n+=1
                    else:
                        if n: runs.append((cur,n))
                        cur=c; n=1
        runs.append((cur,n))
        body=" ".join(("." if c is None else b36(c))+("" if n==1 else ":"+b36(n)) for c,n in runs)
        block=["V "+body]+v["extra"]
        if block not in seen: seen.append(block); out+=block
open(ROOT+"/horizon/src/struct_rooms_data.rs","w",encoding="utf-8",newline="\n").write('pub const DATA: &str = r##"'+"\n".join(out)+'\n"##;\n')
print(len(palette), len(rooms), sum(1 for l in out if l.startswith("V ")))
