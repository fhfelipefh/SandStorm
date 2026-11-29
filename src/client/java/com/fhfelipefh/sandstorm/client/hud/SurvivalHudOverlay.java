package com.fhfelipefh.sandstorm.client.hud;

import com.fhfelipefh.sandstorm.client.FlashlightState;
import com.fhfelipefh.sandstorm.client.renderer.FlashlightFocalRenderer;
import com.fhfelipefh.sandstorm.component.SandstormWeatherComponent;
import com.fhfelipefh.sandstorm.component.SuitPowerComponent;
import com.fhfelipefh.sandstorm.content.world.SandstormWeatherHandler;
import com.fhfelipefh.sandstorm.core.SandStormMod;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElement;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.network.chat.Component;

import com.fhfelipefh.sandstorm.content.item.HypoInjectorItem;
import com.fhfelipefh.sandstorm.content.item.SandStormItems;
import com.fhfelipefh.sandstorm.content.survival.MugenInfinityHandler;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;

import java.util.Locale;

public class SurvivalHudOverlay implements HudElement {
    private static final SuitPowerComponent CLIENT_SUIT = new SuitPowerComponent();

    public static void initialize() {
        HudElementRegistry.addLast(SandStormMod.id("survival_hud"), new SurvivalHudOverlay());
    }

    public static void updateSuitData(long storedEnergy, long capacity, double temperature, int armorCount) {
        CLIENT_SUIT.getEnergyStorage().setStoredEnergy(storedEnergy);
        CLIENT_SUIT.getThermal().setCurrentTemperature(temperature);
        CLIENT_SUIT.updateEquippedArmorCount(armorCount);
    }

    public static SuitPowerComponent getClientSuit() {
        return CLIENT_SUIT;
    }

    private static int magneticInterferenceTicks = 0;

    public static void triggerMagneticInterference(int ticks) {
        magneticInterferenceTicks = Math.max(magneticInterferenceTicks, ticks);
    }

    public static int getMagneticInterferenceTicks() {
        return magneticInterferenceTicks;
    }

    private static long lastStoredEnergy = -1;
    private static long lastCapacity = -1;
    private static double lastTemperature = -999.0;

    private static Component cachedEnergyComp = Component.empty();
    private static Component cachedTempComp = Component.empty();
    private static int cachedBatWidth = 0;
    private static int cachedTempWidth = 0;
    private static int cachedMaxTextWidth = 0;
    private static int cachedBatteryColor = 0xFF55FF55;
    private static int cachedTempColor = 0xFF00E5FF;

    @Override
    public void extractRenderState(GuiGraphicsExtractor extractor, DeltaTracker deltaTracker) {
        Minecraft client = Minecraft.getInstance();
        if (client.player == null) {
            return;
        }

        long storedEnergy = CLIENT_SUIT.getEnergyStorage().getStoredEnergy();
        long capacity = CLIENT_SUIT.getEnergyStorage().getCapacity();
        double temperature = CLIENT_SUIT.getThermal().getCurrentTemperature();

        int screenWidth = extractor.guiWidth();
        int screenHeight = extractor.guiHeight();

        if (client.level != null && client.level.dimension() == Level.OVERWORLD) {
            SandstormWeatherComponent weather = SandstormWeatherHandler.getWeather();
            if (weather.isActive() && weather.getIntensity() > 0.02) {
                int alpha = (int) Math.clamp(weather.getIntensity() * 25, 0, 32);
                int sandColor = (alpha << 24) | 0xC29B62;
                extractor.fill(0, 0, screenWidth, screenHeight, sandColor);
                renderSandGrains(extractor, client, screenWidth, screenHeight, weather.getIntensity());
            }
        }

        FlashlightFocalRenderer.render(extractor, client, screenWidth, screenHeight);

        boolean showSuitTelemetry = CLIENT_SUIT.getEquippedArmorCount() > 0;
        boolean mugenActive = MugenInfinityHandler.isClientMugenActive(client.player.getId());
        int flashMode = FlashlightState.getMode();
        boolean holdsHypo = client.player.getMainHandItem().is(SandStormItems.HYPO_INJECTOR) || client.player.getOffhandItem().is(SandStormItems.HYPO_INJECTOR);
        if (!showSuitTelemetry && !mugenActive && flashMode == FlashlightState.MODE_OFF && !holdsHypo) {
            return;
        }

        if (mugenActive) {
            float impactFlash = MugenInfinityHandler.getClientImpactFlashStrength(client.player.getId());
            int borderAlpha = (int) (18 + impactFlash * 55);
            int borderColor = (borderAlpha << 24) | 0x00E5FF;
            extractor.fill(0, 0, screenWidth, 2, borderColor);
            extractor.fill(0, screenHeight - 2, screenWidth, screenHeight, borderColor);
            extractor.fill(0, 0, 2, screenHeight, borderColor);
            extractor.fill(screenWidth - 2, 0, screenWidth, screenHeight, borderColor);
        }

        boolean energyChanged = storedEnergy != lastStoredEnergy || capacity != lastCapacity;
        if (energyChanged) {
            lastStoredEnergy = storedEnergy;
            lastCapacity = capacity;
            double energyPercent = capacity > 0 ? ((double) storedEnergy * 100.0 / (double) capacity) : 0.0;
            String energyText = capacity > 100000L
                    ? String.format(Locale.ROOT, "BAT: %.2f%% (%dK)", energyPercent, capacity / 1000L)
                    : String.format(Locale.ROOT, "BAT: %.2f%%", energyPercent);
            cachedEnergyComp = Component.literal(energyText);
            cachedBatWidth = client.font.width(energyText);
            cachedBatteryColor = getBatteryColor(energyPercent);
        }

        boolean tempChanged = Math.abs(temperature - lastTemperature) >= 0.01;
        if (tempChanged) {
            lastTemperature = temperature;
            String tempText = String.format(Locale.ROOT, "TEMP: %.2f °C", temperature);
            cachedTempComp = Component.literal(tempText);
            cachedTempWidth = client.font.width(tempText);
            cachedTempColor = getTemperatureColor(temperature);
        }

        if (energyChanged || tempChanged) {
            cachedMaxTextWidth = Math.max(cachedBatWidth, cachedTempWidth);
        }

        int maxTextWidth = showSuitTelemetry ? cachedMaxTextWidth : 0;
        Component hypoComponent = Component.empty();
        int hypoColor = 0xFF00E5FF;
        if (holdsHypo) {
            ItemStack stimStack = HypoInjectorItem.findStim(client.player);
            if (stimStack != null && !stimStack.isEmpty()) {
                int total = HypoInjectorItem.countTotalStims(client.player);
                hypoComponent = Component.literal(String.format(Locale.ROOT, "HYPO: %s [%d]", stimStack.getHoverName().getString().toUpperCase(Locale.ROOT), total));
                hypoColor = 0xFF00E5FF;
            } else {
                hypoComponent = Component.literal("HYPO: VAZIO [0]");
                hypoColor = 0xFFFF5252;
            }
            maxTextWidth = Math.max(maxTextWidth, client.font.width(hypoComponent.getString()));
        }

        if (flashMode != FlashlightState.MODE_OFF) {
            maxTextWidth = Math.max(maxTextWidth, client.font.width(getFlashlightComponent(flashMode).getString()));
        }

        Component mugenComp = mugenActive ? Component.translatable("hud.sandstorm.mugen_active") : Component.empty();
        if (mugenActive) {
            maxTextWidth = Math.max(maxTextWidth, client.font.width(mugenComp.getString()));
        }

        int margin = 8;
        int x = screenWidth - maxTextWidth - margin;
        int y = screenHeight - 34;

        int hotbarRight = (screenWidth / 2) + 95;
        if (x < hotbarRight) {
            if (screenHeight > 160) {
                y = screenHeight - 54;
            } else {
                y = margin;
            }
            x = Math.max(margin, screenWidth - maxTextWidth - margin);
        }

        if (magneticInterferenceTicks > 0) {
            magneticInterferenceTicks--;
            int glitchColor = (magneticInterferenceTicks % 4 < 2) ? 0x55FF1744 : 0x5500E5FF;
            extractor.fill(0, 0, screenWidth, 3, glitchColor);
            extractor.fill(0, screenHeight - 3, screenWidth, screenHeight, glitchColor);
            if (magneticInterferenceTicks % 6 < 3) {
                int lineY = (int) ((client.player.tickCount * 17) % Math.max(screenHeight, 1));
                extractor.fill(0, lineY, screenWidth, lineY + 1, 0x4400E5FF);
            }
            Component warningComp = Component.literal("§c[! INTERFERÊNCIA MAGNÉTICA !]");
            int warnX = (screenWidth - client.font.width(warningComp.getString())) / 2;
            extractor.text(client.font, warningComp, warnX, 8, 0xFFFF1744, true);
        }

        Component renderEnergyComp = cachedEnergyComp;
        Component renderTempComp = cachedTempComp;
        int renderBatColor = cachedBatteryColor;
        int renderTempColor = cachedTempColor;
        if (magneticInterferenceTicks > 0) {
            renderEnergyComp = Component.literal("BAT: ERR_#" + (client.player.tickCount % 99) + "%");
            renderTempComp = Component.literal("TEMP: " + (client.player.tickCount % 2 == 0 ? "???.?? °C" : "---.-- °C"));
            renderBatColor = 0xFFFF1744;
            renderTempColor = 0xFFFF9100;
        }

        float maxAllowed = screenWidth - (margin * 2f);
        if (maxTextWidth > maxAllowed && maxAllowed > 0) {
            float scale = maxAllowed / (float) maxTextWidth;
            extractor.pose().pushMatrix();
            extractor.pose().translate(margin, y);
            extractor.pose().scale(scale, scale);
            int currentY = 0;
            if (showSuitTelemetry) {
                extractor.text(client.font, renderEnergyComp, 0, currentY, renderBatColor);
                currentY += 11;
                extractor.text(client.font, renderTempComp, 0, currentY, renderTempColor);
                currentY += 11;
            }
            if (flashMode != FlashlightState.MODE_OFF) {
                extractor.text(client.font, getFlashlightComponent(flashMode), 0, currentY, getFlashlightColor(flashMode));
                currentY += 11;
            }
            if (mugenActive) {
                extractor.text(client.font, mugenComp, 0, currentY, 0xFF80F4FF);
                currentY += 11;
            }
            if (holdsHypo) {
                extractor.text(client.font, hypoComponent, 0, currentY, hypoColor);
            }
            extractor.pose().popMatrix();
        } else {
            int currentY = y;
            int renderX = x;
            if (magneticInterferenceTicks > 0) {
                renderX += (client.player.tickCount % 5) - 2;
                currentY += (client.player.tickCount % 3) - 1;
            }
            if (showSuitTelemetry) {
                extractor.text(client.font, renderEnergyComp, renderX, currentY, renderBatColor);
                currentY += 11;
                extractor.text(client.font, renderTempComp, renderX, currentY, renderTempColor);
                currentY += 11;
            }
            if (flashMode != FlashlightState.MODE_OFF) {
                extractor.text(client.font, getFlashlightComponent(flashMode), renderX, currentY, getFlashlightColor(flashMode));
                currentY += 11;
            }
            if (mugenActive) {
                extractor.text(client.font, mugenComp, renderX, currentY, 0xFF80F4FF);
                currentY += 11;
            }
            if (holdsHypo) {
                extractor.text(client.font, hypoComponent, renderX, currentY, hypoColor);
            }
        }
    }

    public static Component getFlashlightComponent(int mode) {
        if (mode == FlashlightState.MODE_LOW) {
            return Component.literal("[LAMP: FRACO]");
        } else if (mode == FlashlightState.MODE_MEDIUM) {
            return Component.literal("[LAMP: MÉDIO]");
        } else if (mode == FlashlightState.MODE_HIGH) {
            return Component.literal("[LAMP: FORTE]");
        }
        return Component.empty();
    }

    public static int getFlashlightColor(int mode) {
        if (mode == FlashlightState.MODE_LOW) {
            return 0xFF00E676;
        } else if (mode == FlashlightState.MODE_MEDIUM) {
            return 0xFFFFD600;
        } else if (mode == FlashlightState.MODE_HIGH) {
            return 0xFF00E5FF;
        }
        return 0xFFFFEE44;
    }

    public static int getBatteryColor(double percent) {
        if (percent > 30.0) {
            return 0xFF55FF55;
        } else if (percent > 15.0) {
            float t = (float) ((percent - 15.0) / 15.0);
            return lerpColor(0xFFFFA500, 0xFF55FF55, t);
        } else {
            float t = (float) (percent / 15.0);
            return lerpColor(0xFFFF3333, 0xFFFFA500, t);
        }
    }

    public static int getTemperatureColor(double temp) {
        if (temp >= 45.0) {
            float t = (float) Math.clamp((temp - 45.0) / 5.0, 0.0, 1.0);
            return lerpColor(0xFFFFA500, 0xFFFF2222, t);
        } else if (temp >= 38.0) {
            float t = (float) Math.clamp((temp - 38.0) / 7.0, 0.0, 1.0);
            return lerpColor(0xFF55FF55, 0xFFFFA500, t);
        } else if (temp >= 24.0) {
            float t = (float) Math.clamp((temp - 24.0) / 14.0, 0.0, 1.0);
            return lerpColor(0xFF00E5FF, 0xFF55FF55, t);
        } else {
            float t = (float) Math.clamp((temp - 5.0) / 19.0, 0.0, 1.0);
            return lerpColor(0xFF2979FF, 0xFF00E5FF, t);
        }
    }

    public static int lerpColor(int colorA, int colorB, float t) {
        float factor = Math.clamp(t, 0.0f, 1.0f);
        int rA = (colorA >> 16) & 0xFF;
        int gA = (colorA >> 8) & 0xFF;
        int bA = colorA & 0xFF;
        int rB = (colorB >> 16) & 0xFF;
        int gB = (colorB >> 8) & 0xFF;
        int bB = colorB & 0xFF;
        int r = Math.round(rA + (rB - rA) * factor);
        int g = Math.round(gA + (gB - gA) * factor);
        int b = Math.round(bA + (bB - bA) * factor);
        return 0xFF000000 | (r << 16) | (g << 8) | b;
    }

    private static void renderSandGrains(GuiGraphicsExtractor extractor, Minecraft client, int width, int height, double intensity) {
        if (client.player == null) {
            return;
        }
        int tick = client.player.tickCount;
        int grainCount = (int) (6 + intensity * 14);
        for (int i = 0; i < grainCount; i++) {
            int seed = (i * 37) ^ 0x5DEECE66;
            int speed = 8 + (seed % 14);
            int streakLength = 4 + (seed % 14);
            int startX = (int) ((seed + (long) tick * speed) % (width + streakLength + 40)) - streakLength;
            int x = width - startX;
            int y = Math.abs((seed * 31 + i * 17) % Math.max(1, height));

            int grainAlpha = (int) Math.clamp(intensity * (30 + (seed % 30)), 15, 60);
            int colorIndex = (seed >> 3) & 3;
            int rgb = switch (colorIndex) {
                case 0 -> 0xD8B880;
                case 1 -> 0xC29B62;
                case 2 -> 0xE0C896;
                default -> 0xA88048;
            };
            int grainColor = (grainAlpha << 24) | rgb;
            extractor.fill(x, y, x + streakLength, y + 1, grainColor);
            if ((seed & 1) == 0) {
                extractor.fill(x + 1, y + 1, x + (streakLength / 2) + 1, y + 2, ((grainAlpha / 2) << 24) | rgb);
            }
        }
    }
}
