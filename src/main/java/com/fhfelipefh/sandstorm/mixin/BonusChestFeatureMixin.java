package com.fhfelipefh.sandstorm.mixin;

import com.fhfelipefh.sandstorm.content.world.SandStormWorldHelper;
import com.fhfelipefh.sandstorm.content.world.SpaceshipLandingManager;
import net.minecraft.core.BlockPos;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.chunk.ChunkGenerator;
import net.minecraft.world.level.levelgen.feature.BonusChestFeature;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(BonusChestFeature.class)
public class BonusChestFeatureMixin {

    @Inject(method = "place", at = @At("HEAD"), cancellable = true)
    private void sandstorm$redirectBonusChestToSpaceship(WorldGenLevel level, ChunkGenerator generator, RandomSource random, BlockPos pos, CallbackInfoReturnable<Boolean> cir) {
        if (SandStormWorldHelper.isSandStormGenerator(generator) || (level instanceof ServerLevel serverLevel && SandStormWorldHelper.isSandStormWorld(serverLevel))) {
            SpaceshipLandingManager.setBonusChestRequested(true);
            cir.setReturnValue(true);
        }
    }
}
