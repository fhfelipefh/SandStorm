package com.fhfelipefh.sandstorm.architecture;

import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import org.junit.jupiter.api.Test;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Stream;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

class HorizonParityArchitectureTest {

    private static final Path JAVA_ROOT = Path.of("src", "main", "java", "com", "fhfelipefh", "sandstorm", "content");
    private static final Path RESOURCES = Path.of("src", "main", "resources", "assets", "sandstorm");
    private static final Path HORIZON = Path.of("horizon");
    private static final Path DECLARATIONS = HORIZON.resolve(Path.of("data", "sandstorm", "horizon"));

    private static final Pattern BLOCK_REGISTER = Pattern.compile("=\\s*register(?:Legacy)?\\(\\s*\"([a-z0-9_]+)\"\\s*,");
    private static final Pattern ITEMLESS_BLOCK_REGISTER = Pattern.compile(
            "(?:registerWithoutItem\\(|BuiltInRegistries\\.BLOCK,\\s*SandStormMod\\.id\\()\\s*\"([a-z0-9_]+)\"");
    private static final Pattern ENTITY_REGISTER = Pattern.compile(
            "Registry\\.register\\(\\s*BuiltInRegistries\\.ENTITY_TYPE,\\s*SandStormMod\\.id\\(\"([a-z0-9_]+)\"\\)");

    private static final Set<String> FLUID_ITEMS = Set.of("radioactive_sludge_bucket", "synaptic_fluid_bucket");
    private static final Set<String> NATIVE_ONLY_ENTITIES = Set.of("graviton_sphere", "medbay_seat");
    private static final Set<String> FLUID_NAMES = Set.of("radioactive_sludge", "synaptic_fluid");

    private static Set<String> registeredNames(Path file, Pattern pattern) throws IOException {
        String content = Files.readString(file);
        Set<String> names = new TreeSet<>();
        Matcher matcher = pattern.matcher(content);
        while (matcher.find()) {
            names.add(matcher.group(1));
        }
        return names;
    }

    private static Set<String> declaredNames(String kind) throws IOException {
        Path folder = DECLARATIONS.resolve(kind);
        if (!Files.exists(folder)) {
            return Set.of();
        }
        try (Stream<Path> files = Files.list(folder)) {
            Set<String> names = new TreeSet<>();
            files.filter(path -> path.toString().endsWith(".json"))
                    .forEach(path -> names.add(path.getFileName().toString().replace(".json", "")));
            return names;
        }
    }

    private static Set<String> javaBlocks() throws IOException {
        return registeredNames(JAVA_ROOT.resolve(Path.of("block", "SandStormBlocks.java")), BLOCK_REGISTER);
    }

    private static Set<String> javaItemlessBlocks() throws IOException {
        return registeredNames(JAVA_ROOT.resolve(Path.of("block", "SandStormBlocks.java")), ITEMLESS_BLOCK_REGISTER);
    }

    private static Set<String> javaItems() throws IOException {
        return registeredNames(JAVA_ROOT.resolve(Path.of("item", "SandStormItems.java")), BLOCK_REGISTER);
    }

    private static Set<String> javaEntities() throws IOException {
        return registeredNames(JAVA_ROOT.resolve(Path.of("entity", "SandStormEntities.java")), ENTITY_REGISTER);
    }

    private static JsonObject read(Path file) throws IOException {
        JsonElement element = JsonParser.parseString(Files.readString(file));
        return element.getAsJsonObject();
    }

    @Test
    void horizonProjectMustHaveManifestForSandstormNamespace() throws IOException {
        Path manifest = HORIZON.resolve("horizon-mod.toml");
        assertTrue(Files.exists(manifest), "horizon/horizon-mod.toml must exist");
        String content = Files.readString(manifest);
        assertTrue(content.contains("id = \"sandstorm\""), "Horizon manifest must use the sandstorm id");
        assertTrue(content.contains("capabilities = [\"registries\"]"), "Horizon manifest must request registries");
        assertTrue(content.contains("side = \"both\""), "Horizon manifest must run on both sides");
    }

    @Test
    void everyJavaBlockMustHaveHorizonDeclaration() throws IOException {
        Set<String> declared = declaredNames("block");
        List<String> missing = new ArrayList<>();
        for (String block : javaBlocks()) {
            if (!declared.contains(block)) {
                missing.add(block);
            }
        }
        assertTrue(missing.isEmpty(), "Blocks without horizon declaration: " + missing);
    }

    @Test
    void everyJavaItemMustHaveHorizonDeclarationUnlessFluidBucket() throws IOException {
        Set<String> declared = declaredNames("item");
        Set<String> blocks = javaBlocks();
        List<String> missing = new ArrayList<>();
        for (String item : javaItems()) {
            if (blocks.contains(item) || FLUID_ITEMS.contains(item)) {
                continue;
            }
            if (!declared.contains(item)) {
                missing.add(item);
            }
        }
        assertTrue(missing.isEmpty(), "Items without horizon declaration: " + missing);
    }

    @Test
    void everyJavaEntityMustHaveHorizonTypeUnlessNativeOnly() throws IOException {
        Set<String> declared = declaredNames("entity_type");
        List<String> missing = new ArrayList<>();
        for (String entity : javaEntities()) {
            if (NATIVE_ONLY_ENTITIES.contains(entity)) {
                continue;
            }
            if (!declared.contains(entity)) {
                missing.add(entity);
            }
        }
        assertTrue(missing.isEmpty(), "Entities without horizon type: " + missing);
    }

    @Test
    void horizonDeclarationsMustNotReferenceUnknownJavaNames() throws IOException {
        List<String> stale = new ArrayList<>();
        for (String block : declaredNames("block")) {
            if (!javaBlocks().contains(block) && !javaItemlessBlocks().contains(block)) {
                stale.add("block:" + block);
            }
        }
        for (String item : declaredNames("item")) {
            if (!javaItems().contains(item)) {
                stale.add("item:" + item);
            }
        }
        for (String entity : declaredNames("entity_type")) {
            if (!javaEntities().contains(entity)) {
                stale.add("entity:" + entity);
            }
        }
        assertTrue(stale.isEmpty(), "Stale horizon declarations: " + stale);
    }

    @Test
    void everyFluidDeclarationMustHaveStillAndFlowTextures() throws IOException {
        Set<String> declared = declaredNames("fluid");
        assertEquals(FLUID_NAMES, declared, "Horizon fluids must match the Java fluids");
        for (String fluid : declared) {
            assertTrue(Files.exists(RESOURCES.resolve(Path.of("textures", "block", fluid + "_still.png"))),
                    "Missing still texture for fluid " + fluid);
            assertTrue(Files.exists(RESOURCES.resolve(Path.of("textures", "block", fluid + "_flow.png"))),
                    "Missing flow texture for fluid " + fluid);
        }
    }

    @Test
    void blockstatePropertiesMustBeDeclaredOrInheritedFromTemplate() throws IOException {
        Pattern keyProperty = Pattern.compile("([a-z_]+)=");
        List<String> problems = new ArrayList<>();
        for (String block : declaredNames("block")) {
            Path blockstate = RESOURCES.resolve(Path.of("blockstates", block + ".json"));
            if (!Files.exists(blockstate)) {
                continue;
            }
            JsonObject declaration = read(DECLARATIONS.resolve(Path.of("block", block + ".json")));
            String template = declaration.get("template").getAsString();
            Set<String> declaredProperties = new TreeSet<>();
            if (declaration.has("state_properties")) {
                declaredProperties.addAll(declaration.getAsJsonObject("state_properties").keySet());
            }
            JsonObject state = read(blockstate);
            if (!state.has("variants")) {
                continue;
            }
            for (String key : state.getAsJsonObject("variants").keySet()) {
                Matcher matcher = keyProperty.matcher(key);
                while (matcher.find()) {
                    String property = matcher.group(1);
                    boolean vanillaTemplate = !template.equals("minecraft:stone");
                    if (!declaredProperties.contains(property) && !vanillaTemplate) {
                        problems.add(block + " uses undeclared property " + property);
                    }
                }
            }
        }
        assertTrue(problems.isEmpty(), "Blockstate properties not declared for horizon: " + problems);
    }

    @Test
    void copiedAssetTreesMustStayOutOfGit() throws IOException {
        Path ignore = HORIZON.resolve(".gitignore");
        assertTrue(Files.exists(ignore), "horizon/.gitignore must exist");
        String content = Files.readString(ignore);
        assertTrue(content.contains("/assets/"), "Synced assets must be ignored");
        assertTrue(content.contains("/target/"), "Build output must be ignored");
        assertTrue(content.contains("/.horizon/"), "Downloaded SDK must be ignored");
        assertFalse(Files.exists(HORIZON.resolve(Path.of("data", "sandstorm", "horizon", "assets"))),
                "Declarations folder must not hold assets");
    }
}
