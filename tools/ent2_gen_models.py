import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODELS = ROOT / "src" / "client" / "java" / "com" / "fhfelipefh" / "sandstorm" / "client" / "renderer"
OUT = ROOT / "horizon" / "src" / "ent2_models.rs"

NAMES = [
    "AquiferBeetle", "BuilderDrone", "CargoDrone", "CrawlerDrone", "CuratorSentinel", "CyberHound",
    "CyberMole", "CyberSteed", "CyberneticGolem", "Cyborg", "DefectiveSentinel", "DerelictAutomaton",
    "ExcavatorVehicle", "Fanghorn", "Frostclaw", "Glinthawk", "Grazer", "LaborerUnit", "Megazord",
    "NomadScavenger", "RappelHarness", "Sandboard", "Sandworm", "ScavengerVulture", "ScoutDrone",
    "ScrapSentinel", "SeismicScorpion", "WardenAndroid", "Waterwing",
]


def snake(name):
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name).lower()


def block(source, start):
    depth = 0
    opened = source.index("{", start)
    for index in range(opened, len(source)):
        if source[index] == "{":
            depth += 1
        elif source[index] == "}":
            depth -= 1
            if depth == 0:
                return source[opened + 1:index]
    raise ValueError("unbalanced block")


def split_args(text):
    parts, depth, last = [], 0, 0
    for index, char in enumerate(text):
        if char in "([{":
            depth += 1
        elif char in ")]}":
            depth -= 1
        elif char == "," and depth == 0:
            parts.append(text[last:index])
            last = index + 1
    tail = text[last:]
    if tail.strip():
        parts.append(tail)
    return [part.strip() for part in parts]


def calls(chain):
    found, index = [], 0
    while True:
        match = re.compile(r"\s*\.\s*(\w+)\s*\(").match(chain, index)
        if not match:
            if chain[index:].strip():
                raise ValueError("unparsed chain: " + chain[index:])
            return found
        depth, cursor = 1, match.end()
        while depth:
            depth += {"(": 1, ")": -1}.get(chain[cursor], 0)
            cursor += 1
        found.append((match.group(1), split_args(chain[match.end():cursor - 1])))
        index = cursor


def literals(text):
    text = re.sub(r"\(float\)\s*", "", text)
    text = re.sub(r"Math\.PI", "PI", text)
    text = re.sub(r"(?<![\w.])(\d+\.\d*(?:[eE]-?\d+)?|\d+)[fFdD](?![\w.])", lambda m: m.group(1), text)
    return re.sub(r"(?<![\w.\[])(\d+)(?![\w.\]])", r"\1.0", text)


def number(text):
    return literals(text.strip())


def builder(expression, variables):
    expression = expression.strip()
    if expression in variables:
        return variables[expression] + ".clone()"
    head = "CubeListBuilder.create()"
    if not expression.startswith(head):
        raise ValueError("unknown builder: " + expression)
    out = "CubeListBuilder::create()"
    for name, args in calls(expression[len(head):]):
        if name == "texOffs":
            out += f".tex_offs({args[0]}, {args[1]})"
        elif name == "mirror":
            out += ".mirror()" if not args else f".set_mirror({args[0]})"
        elif name == "addBox":
            origin = ", ".join(number(value) for value in args[0:3])
            size = ", ".join(number(value) for value in args[3:6])
            if len(args) == 6:
                out += f".add_box([{origin}], [{size}])"
            else:
                grow = re.fullmatch(r"new CubeDeformation\((.*)\)", args[6]).group(1)
                out += f".add_box_with([{origin}], [{size}], CubeDeformation::new({number(grow)}))"
        else:
            raise ValueError("unknown builder call: " + name)
    return out


def pose(expression):
    expression = expression.strip()
    if expression == "PartPose.ZERO":
        return "PartPose::ZERO"
    match = re.fullmatch(r"PartPose\.(offset|offsetAndRotation|rotation)\((.*)\)", expression, re.S)
    values = ", ".join(number(value) for value in split_args(match.group(2)))
    return f"PartPose::{snake(match.group(1))}({values})"


def layer(name, source):
    body = block(source, source.index("createBodyLayer"))
    lines, variables, parts, used = [], {}, {"root": "root"}, set()
    for statement in body.split(";"):
        statement = " ".join(statement.split())
        if not statement or statement.startswith(("MeshDefinition ", "PartDefinition root = mesh")):
            continue
        made = re.fullmatch(r"CubeListBuilder (\w+) = (.*)", statement)
        if made:
            local = snake(made.group(1))
            lines.append(f"let {local} = {builder(made.group(2), variables)};")
            variables[made.group(1)] = local
            continue
        child = re.fullmatch(r"(?:PartDefinition (\w+) = )?(\w+)\.addOrReplaceChild\((.*)\)", statement)
        if child:
            args = split_args(child.group(3))
            call = f"mesh.add_or_replace_child({parts[child.group(2)]}, {args[0]}, {builder(args[1], variables)}, {pose(args[2])})"
            if child.group(1):
                local = "part_" + snake(child.group(1))
                parts[child.group(1)] = local
                lines.append(f"let {local} = {call};")
            else:
                lines.append(f"{call};")
            continue
        done = re.fullmatch(r"return LayerDefinition\.create\(mesh, (\d+), (\d+)\)", statement)
        if done:
            lines.append(f"LayerDefinition::create(mesh, {done.group(1)}, {done.group(2)})")
            continue
        raise ValueError(f"{name}: unparsed layer statement: {statement}")
    text = "\n    ".join(lines)
    for local in set(re.findall(r"let (part_\w+) =", text)):
        if len(re.findall(rf"\b{local}\b", text)) == 1:
            text = text.replace(f"let {local} = ", "")
    return f"fn layer_{snake(name)}() -> LayerDefinition {{\n    let mut mesh = MeshDefinition::new();\n    let root = mesh.root();\n    {text}\n}}\n"


def paths(name, source):
    constructor = block(source, source.index(f"public {name}Model(ModelPart"))
    found = {}
    for field, value in re.findall(r"this\.(\w+) = ([^;]+);", constructor):
        value = value.strip()
        children = re.findall(r'getChild\("(\w+)"\)', value)
        base = re.match(r"(?:this\.)?(\w+)", value).group(1)
        prefix = found.get(base, []) if base not in ("root",) else []
        found[field] = prefix + children
    return found


def access(path):
    if not path:
        return "root"
    joined = ", ".join(f'"{step}"' for step in path)
    return f"bone(root, &[{joined}])"


def ternaries(text):
    text = re.sub(r"\(([^()?;]+?) \? ([^():;]*(?:\([^()]*\))?[^():;]*) : ([^():;]+)\)", r"(if \1 { \2 } else { \3 })", text)
    return re.sub(r"(?<![=!<>])= ([^?;{}]+?) \? ([^?:;]+) : ([^?:;]+);", r"= if \1 { \2 } else { \3 };", text)


def conditions(text):
    out, index = "", 0
    while True:
        match = re.compile(r"\bif \(").search(text, index)
        if not match:
            return out + text[index:]
        depth, cursor = 1, match.end()
        while depth:
            depth += {"(": 1, ")": -1}.get(text[cursor], 0)
            cursor += 1
        out += text[index:match.start()] + "if " + text[match.end():cursor - 1]
        index = cursor


def animation(name, source):
    start = source.index("void setupAnim(")
    body = block(source, start)
    fields = paths(name, source)
    body = body.replace("super.setupAnim(state);", "")
    body = literals(body)
    body = ternaries(body)
    body = conditions(body)
    for function in ("cos", "sin", "abs", "clamp", "lerp", "triangleWave"):
        body = body.replace(f"Mth.{function}(", f"{snake(function)}(")
    body = body.replace("Math.abs(", "abs(").replace("Math.max(", "max(")
    body = re.sub(r"\.setPos\(", ".set_pos(", body)
    body = re.sub(r"\.resetPose\(\)", ".reset_pose()", body)
    body = re.sub(r"\.(xRot|yRot|zRot|xScale|yScale|zScale)\b", lambda m: "." + snake(m.group(1)), body)
    body = re.sub(r"\bstate\.(\w+)", lambda m: "s." + snake(m.group(1)), body)
    for field in sorted(fields, key=len, reverse=True):
        body = re.sub(rf"\bthis\.{field}\b", access(fields[field]).replace("\\", "\\\\"), body)
    for local in re.findall(r"\bfloat (\w+)", body):
        assigned = len(re.findall(rf"(?<![\w.])(?<!float ){local}\s*[+\-*/]?=(?!=)", body))
        declared = re.search(rf"\bfloat {local}\s*;", body)
        mutable = "mut " if not declared and assigned else ""
        body = re.sub(rf"\bfloat {local}\b", f"let {mutable}{snake(local)}", body)
        body = re.sub(rf"(?<![\w.]){local}\b", snake(local), body)
    if "this." in body or "Math." in body or "Mth." in body:
        raise ValueError(f"{name}: unconverted setupAnim: {body}")
    lines = [line.rstrip()[4:] for line in body.splitlines() if line.strip()]
    used_state = "s" if re.search(r"\bs\.", body) else "_s"
    return f"fn anim_{snake(name)}(root: &mut ModelPart, {used_state}: &State) {{\n" + "\n".join(lines) + "\n}\n"


def main():
    pieces, variants = [], []
    for name in NAMES:
        source = (MODELS / f"{name}Model.java").read_text(encoding="utf-8")
        source = re.sub(r"//[^\n]*", "", source)
        pieces.append(layer(name, source))
        pieces.append(animation(name, source))
        variants.append(name)
    header = [
        "use crate::ent2_pose::{State, abs, clamp, cos, lerp, max, bone, sin, triangle_wave};",
        "use mod_api::{CubeDeformation, CubeListBuilder, LayerDefinition, MeshDefinition, ModelPart, PartPose};",
        "use std::f32::consts::PI;",
        "",
        "#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
        "pub enum Model {",
        *[f"    {name}," for name in variants],
        "}",
        "",
        "#[cfg(test)]",
        f"pub const MODELS: [Model; {len(variants)}] = [",
        *[f"    Model::{name}," for name in variants],
        "];",
        "",
        "pub fn layer(model: Model) -> LayerDefinition {",
        "    match model {",
        *[f"        Model::{name} => layer_{snake(name)}()," for name in variants],
        "    }",
        "}",
        "",
        "pub fn animate(model: Model, root: &mut ModelPart, state: &State) {",
        "    match model {",
        *[f"        Model::{name} => anim_{snake(name)}(root, state)," for name in variants],
        "    }",
        "}",
        "",
    ]
    text = "\n".join(header) + "\n" + "\n".join(pieces)
    text = re.sub(r"= \(([^()]*)\);", r"= \1;", text)
    text = re.sub(r"(, |\()\((PI / [\d.]+)\)(?=[,)])", r"\1\2", text)
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {OUT} with {len(variants)} models")


if __name__ == "__main__":
    sys.exit(main())
