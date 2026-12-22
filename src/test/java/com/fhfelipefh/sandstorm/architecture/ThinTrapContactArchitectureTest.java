package com.fhfelipefh.sandstorm.architecture;

import org.junit.jupiter.api.Test;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Stream;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;

class ThinTrapContactArchitectureTest {

    private static final Path BLOCKS = Path.of("src", "main", "java", "com", "fhfelipefh", "sandstorm", "content", "block");
    private static final Pattern FLOOR_BOX = Pattern.compile(
            "Block\\.box\\(\\s*[\\d.]+,\\s*0(?:\\.0)?,\\s*[\\d.]+,\\s*[\\d.]+,\\s*([\\d.]+),");
    private static final double STEP_PROBE_PIXELS = 3.2;

    @Test
    void thinBlocksThatReactToStepsAlsoReactToContact() throws IOException {
        List<String> thinStepBlocks = new ArrayList<>();
        List<String> missingContact = new ArrayList<>();
        try (Stream<Path> files = Files.list(BLOCKS)) {
            for (Path file : files.filter(path -> path.toString().endsWith(".java")).sorted().toList()) {
                String source = Files.readString(file);
                if (!source.contains("void stepOn(") || !hasThinFloorShape(source)) {
                    continue;
                }
                String name = file.getFileName().toString();
                thinStepBlocks.add(name);
                if (!source.contains("void entityInside(")) {
                    missingContact.add(name);
                }
            }
        }
        assertFalse(thinStepBlocks.isEmpty());
        assertEquals(List.of(), missingContact,
                "stepOn is probed 0.2 below the feet, so these thin blocks need entityInside");
    }

    private static boolean hasThinFloorShape(String source) {
        Matcher boxes = FLOOR_BOX.matcher(source);
        while (boxes.find()) {
            if (Double.parseDouble(boxes.group(1)) < STEP_PROBE_PIXELS) {
                return true;
            }
        }
        return false;
    }
}
