package com.fhfelipefh.sandstorm.architecture;

import org.junit.jupiter.api.Test;

import javax.imageio.ImageIO;
import java.awt.image.BufferedImage;
import java.io.File;
import java.io.IOException;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

import static org.junit.jupiter.api.Assertions.assertTrue;

class SpawnEggUniquenessArchitectureTest {
    private static final int MIN_DIFFERENT_PIXELS = 24;

    @Test
    void everySpawnEggTextureIsVisuallyDistinct() throws IOException {
        File[] files = new File("src/main/resources/assets/sandstorm/textures/item")
                .listFiles((dir, name) -> name.endsWith("_spawn_egg.png"));
        assertTrue(files != null && files.length > 0);
        Arrays.sort(files);
        Map<String, BufferedImage> images = new HashMap<>();
        List<String> names = new ArrayList<>();
        for (File file : files) {
            images.put(file.getName(), ImageIO.read(file));
            names.add(file.getName());
        }
        List<String> problems = new ArrayList<>();
        for (int i = 0; i < names.size(); i++) {
            for (int j = i + 1; j < names.size(); j++) {
                int different = countDifferentPixels(images.get(names.get(i)), images.get(names.get(j)));
                if (different < MIN_DIFFERENT_PIXELS) {
                    problems.add(names.get(i) + " vs " + names.get(j) + ": " + different);
                }
            }
        }
        assertTrue(problems.isEmpty(), "Spawn eggs too similar: " + problems);
    }

    @Test
    void everySpawnEggHasDetailedPalette() throws IOException {
        File[] files = new File("src/main/resources/assets/sandstorm/textures/item")
                .listFiles((dir, name) -> name.endsWith("_spawn_egg.png"));
        assertTrue(files != null);
        List<String> problems = new ArrayList<>();
        for (File file : files) {
            BufferedImage image = ImageIO.read(file);
            Set<Integer> colors = new HashSet<>();
            for (int y = 0; y < image.getHeight(); y++) {
                for (int x = 0; x < image.getWidth(); x++) {
                    if (((image.getRGB(x, y) >>> 24) & 0xFF) > 0) {
                        colors.add(image.getRGB(x, y));
                    }
                }
            }
            if (colors.size() < 6) {
                problems.add(file.getName() + " has only " + colors.size() + " colors");
            }
        }
        assertTrue(problems.isEmpty(), "Spawn eggs too plain: " + problems);
    }

    private static int countDifferentPixels(BufferedImage a, BufferedImage b) {
        int different = 0;
        for (int y = 0; y < a.getHeight(); y++) {
            for (int x = 0; x < a.getWidth(); x++) {
                if (a.getRGB(x, y) != b.getRGB(x, y)) {
                    different++;
                }
            }
        }
        return different;
    }
}
