package com.fhfelipefh.sandstorm.content.recipe;

import com.fhfelipefh.sandstorm.content.block.SandStormBlocks;
import com.fhfelipefh.sandstorm.content.item.SandStormItems;
import net.minecraft.SharedConstants;
import net.minecraft.core.MappedRegistry;
import net.minecraft.core.component.DataComponentMap;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.server.Bootstrap;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import java.io.IOException;
import java.lang.reflect.Field;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.IdentityHashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;

class HorizonMachineRecipeParityTest {

    private static final Path RUST_TABLE = Path.of("horizon", "src", "recipes_data.rs");

    private static final Pattern RECIPE_LINE = Pattern.compile(
            "Recipe \\{ machine: \"([a-z0-9_:]+)\", output: Stack \\{ item: \"([a-z0-9_:]+)\", count: (\\d+) \\}, "
                    + "slot0: &\\[(.*?)\\], slot1: &\\[(.*?)\\], energy_cost: (\\d+), process_ticks: (\\d+) \\},");

    private static final Pattern STACK = Pattern.compile("Stack \\{ item: \"([a-z0-9_:]+)\", count: (\\d+) \\}");

    @BeforeAll
    static void setup() throws Exception {
        SharedConstants.tryDetectVersion();
        Bootstrap.bootStrap();

        Field frozenField = MappedRegistry.class.getDeclaredField("frozen");
        frozenField.setAccessible(true);
        Field holdersField = MappedRegistry.class.getDeclaredField("unregisteredIntrusiveHolders");
        holdersField.setAccessible(true);
        for (MappedRegistry<?> registry : List.of(
                (MappedRegistry<?>) BuiltInRegistries.BLOCK,
                (MappedRegistry<?>) BuiltInRegistries.ITEM,
                (MappedRegistry<?>) BuiltInRegistries.BLOCK_ENTITY_TYPE,
                (MappedRegistry<?>) BuiltInRegistries.ENTITY_TYPE)) {
            frozenField.set(registry, false);
            holdersField.set(registry, new IdentityHashMap<>());
        }
        frozenField.set(BuiltInRegistries.CREATIVE_MODE_TAB, false);

        Class.forName(SandStormItems.class.getName());
        Class.forName(SandStormBlocks.class.getName());

        DataComponentMap defaultComponents = DataComponentMap.builder()
                .set(DataComponents.MAX_STACK_SIZE, 64)
                .build();
        for (Item item : BuiltInRegistries.ITEM) {
            if (!item.builtInRegistryHolder().areComponentsBound()) {
                item.builtInRegistryHolder().bindComponents(defaultComponents);
            }
        }
    }

    private record Row(String output, int outputCount, List<String> slot0, List<String> slot1, int energy, int ticks) {
    }

    private static String describe(ItemStack stack) {
        return BuiltInRegistries.ITEM.getKey(stack.getItem()) + "x" + stack.getCount();
    }

    private static List<String> parseStacks(String text) {
        List<String> stacks = new ArrayList<>();
        Matcher matcher = STACK.matcher(text);
        while (matcher.find()) {
            stacks.add(matcher.group(1) + "x" + matcher.group(2));
        }
        return stacks;
    }

    private static Map<String, List<Row>> rustRows() throws IOException {
        Map<String, List<Row>> rows = new LinkedHashMap<>();
        Matcher matcher = RECIPE_LINE.matcher(Files.readString(RUST_TABLE));
        while (matcher.find()) {
            rows.computeIfAbsent(matcher.group(1), key -> new ArrayList<>()).add(new Row(
                    matcher.group(2),
                    Integer.parseInt(matcher.group(3)),
                    parseStacks(matcher.group(4)),
                    parseStacks(matcher.group(5)),
                    Integer.parseInt(matcher.group(6)),
                    Integer.parseInt(matcher.group(7))));
        }
        return rows;
    }

    @Test
    void rustRecipeTableMatchesJavaRegistryForEveryMachine() throws IOException {
        Map<String, List<Row>> rust = rustRows();
        assertFalse(rust.isEmpty(), "Generated Rust recipe table must not be empty");

        for (Map.Entry<String, List<Row>> entry : rust.entrySet()) {
            List<MachineRecipe> java = MachineRecipeRegistry.getRecipes(entry.getKey());
            List<Row> rows = entry.getValue();
            assertEquals(java.size(), rows.size(), "Recipe count for " + entry.getKey());
            for (int index = 0; index < rows.size(); index++) {
                MachineRecipe recipe = java.get(index);
                Row row = rows.get(index);
                String where = entry.getKey() + "#" + index;
                assertEquals(row.output() + "x" + row.outputCount(), describe(recipe.getOutput()), "output of " + where);
                assertEquals(row.energy(), recipe.getEnergyCost(), "energy of " + where);
                assertEquals(row.ticks(), recipe.getProcessTicks(), "ticks of " + where);
                assertEquals(row.slot0(), recipe.getSlot0Inputs().stream().map(HorizonMachineRecipeParityTest::describe).toList(), "slot0 of " + where);
                assertEquals(row.slot1(), recipe.getSlot1Inputs().stream().map(HorizonMachineRecipeParityTest::describe).toList(), "slot1 of " + where);
            }
        }
    }
}
