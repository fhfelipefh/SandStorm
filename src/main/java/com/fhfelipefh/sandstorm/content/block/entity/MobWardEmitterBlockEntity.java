package com.fhfelipefh.sandstorm.content.block.entity;

import com.fhfelipefh.sandstorm.content.block.MobWardEmitterBlock;
import com.fhfelipefh.sandstorm.content.block.SandStormBlocks;
import com.fhfelipefh.sandstorm.content.block.WirelessSolarReceiverManager;
import com.fhfelipefh.sandstorm.content.defense.MobWardTracker;
import com.fhfelipefh.sandstorm.content.defense.MobWardType;
import com.fhfelipefh.sandstorm.content.defense.MobWardZoneBuilder;
import com.fhfelipefh.sandstorm.content.world.EmpParalysisHandler;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.storage.ValueInput;
import net.minecraft.world.level.storage.ValueOutput;
import net.minecraft.world.phys.AABB;

public class MobWardEmitterBlockEntity extends BlockEntity {
    public static final int MAX_ENERGY = 20000;
    private static final int ZONE_REFRESH_TICKS = 40;
    private static final int EMP_PULSE_TICKS = 20;
    private static final int EMP_PULSE_COST = 40;
    private static final int EMP_PARALYSIS_TICKS = 60;

    private int storedEnergy = MAX_ENERGY;
    private boolean active = false;
    private int zoneTimer = 0;
    private boolean zoneSealed = false;

    public MobWardEmitterBlockEntity(BlockPos pos, BlockState state) {
        super(SandStormBlocks.MOB_WARD_EMITTER_BE, pos, state);
    }

    private MobWardType wardType() {
        return getBlockState().getBlock() instanceof MobWardEmitterBlock block ? block.getWardType() : MobWardType.EXCLUSION_BEACON;
    }

    public void serverTick(Level level, BlockPos pos, BlockState state) {
        if (level.isClientSide()) {
            return;
        }
        MobWardType type = wardType();
        recharge(level, pos);

        boolean powered = this.storedEnergy >= type.upkeepPerTick();
        if (powered) {
            this.storedEnergy -= type.upkeepPerTick();
        }

        if (!powered) {
            deactivate(level, pos, state);
            return;
        }

        if (!this.active) {
            this.active = true;
            this.zoneTimer = 0;
        }

        if (type == MobWardType.IONIC_PERIMETER) {
            MobWardTracker.registerIonicPost(level.dimension(), pos);
        }

        if (this.zoneTimer-- <= 0) {
            this.zoneTimer = ZONE_REFRESH_TICKS;
            MobWardTracker.Zone zone = MobWardZoneBuilder.build(type, level, pos);
            if (zone != null) {
                MobWardTracker.register(level.dimension(), pos, zone);
                this.zoneSealed = true;
            } else {
                MobWardTracker.unregister(level.dimension(), pos);
                if (type == MobWardType.IONIC_PERIMETER) {
                    MobWardTracker.registerIonicPost(level.dimension(), pos);
                }
                this.zoneSealed = false;
            }
            syncLitState(level, pos, state);
            setChanged();
        }

        if (this.zoneSealed && level instanceof ServerLevel serverLevel) {
            if (level.getGameTime() % 20L == 0L) {
                serverLevel.sendParticles(ParticleTypes.ELECTRIC_SPARK, pos.getX() + 0.5, pos.getY() + 1.1, pos.getZ() + 0.5, 4, 0.3, 0.2, 0.3, 0.02);
            }
            if (type == MobWardType.EMP_NET && level.getGameTime() % EMP_PULSE_TICKS == 0L && this.storedEnergy >= EMP_PULSE_COST) {
                pulseElectronicIntruders(serverLevel, pos, type);
            }
        }
    }

    private void pulseElectronicIntruders(ServerLevel level, BlockPos pos, MobWardType type) {
        AABB area = new AABB(pos).inflate(type.range());
        boolean pulsed = false;
        for (LivingEntity entity : level.getEntitiesOfClass(LivingEntity.class, area, EmpParalysisHandler::isAndroidOrAutomaton)) {
            EmpParalysisHandler.paralyze(entity, EMP_PARALYSIS_TICKS);
            pulsed = true;
        }
        if (pulsed) {
            this.storedEnergy -= EMP_PULSE_COST;
            level.sendParticles(ParticleTypes.ELECTRIC_SPARK, pos.getX() + 0.5, pos.getY() + 1.0, pos.getZ() + 0.5, 30, 1.2, 0.6, 1.2, 0.3);
        }
    }

    private void recharge(Level level, BlockPos pos) {
        if (this.storedEnergy >= MAX_ENERGY) {
            return;
        }
        long wpt = WirelessSolarReceiverManager.getWptChargeAt(level, pos);
        if (wpt > 0L) {
            this.storedEnergy += (int) Math.min(MAX_ENERGY - this.storedEnergy, Math.max(10, wpt * 15L));
        }
        for (Direction dir : Direction.values()) {
            BlockEntity neighbor = level.getBlockEntity(pos.relative(dir));
            if (neighbor instanceof SolidStateAccumulatorBlockEntity accumulator && accumulator.getStoredEnergy() > 0) {
                int drain = Math.min(MAX_ENERGY - this.storedEnergy, Math.min(500, accumulator.getStoredEnergy()));
                accumulator.setStoredEnergy(accumulator.getStoredEnergy() - drain);
                this.storedEnergy += drain;
                if (this.storedEnergy >= MAX_ENERGY) {
                    break;
                }
            }
        }
    }

    private void deactivate(Level level, BlockPos pos, BlockState state) {
        if (!this.active && !this.zoneSealed) {
            return;
        }
        this.active = false;
        this.zoneSealed = false;
        MobWardTracker.unregister(level.dimension(), pos);
        syncLitState(level, pos, state);
        setChanged();
    }

    private void syncLitState(Level level, BlockPos pos, BlockState state) {
        boolean lit = this.active && this.zoneSealed;
        if (state.hasProperty(MobWardEmitterBlock.ACTIVE) && state.getValue(MobWardEmitterBlock.ACTIVE) != lit) {
            level.setBlock(pos, state.setValue(MobWardEmitterBlock.ACTIVE, lit), 3);
        }
    }

    public void cleanup() {
        if (this.level != null && !this.level.isClientSide()) {
            MobWardTracker.unregister(this.level.dimension(), getBlockPos());
        }
    }

    @Override
    public void setRemoved() {
        cleanup();
        super.setRemoved();
    }

    public int getStoredEnergy() {
        return this.storedEnergy;
    }

    public void setStoredEnergy(int energy) {
        this.storedEnergy = Math.max(0, Math.min(MAX_ENERGY, energy));
        setChanged();
    }

    public boolean isActive() {
        return this.active;
    }

    @Override
    protected void saveAdditional(ValueOutput output) {
        super.saveAdditional(output);
        output.putInt("storedEnergy", this.storedEnergy);
    }

    @Override
    protected void loadAdditional(ValueInput input) {
        super.loadAdditional(input);
        this.storedEnergy = input.getIntOr("storedEnergy", MAX_ENERGY);
    }
}
