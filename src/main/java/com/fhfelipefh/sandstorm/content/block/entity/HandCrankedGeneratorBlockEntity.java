package com.fhfelipefh.sandstorm.content.block.entity;

import com.fhfelipefh.sandstorm.component.EnergyStorageComponent;
import com.fhfelipefh.sandstorm.content.block.HandCrankedGeneratorBlock;
import com.fhfelipefh.sandstorm.content.block.HandCrankedGeneratorManager;
import com.fhfelipefh.sandstorm.content.block.SandStormBlocks;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.HolderLookup;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.protocol.Packet;
import net.minecraft.network.protocol.game.ClientGamePacketListener;
import net.minecraft.network.protocol.game.ClientboundBlockEntityDataPacket;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.storage.ValueInput;
import net.minecraft.world.level.storage.ValueOutput;

public class HandCrankedGeneratorBlockEntity extends BlockEntity {
    public static final long CAPACITY = 5000L;
    public static final long MAX_TRANSFER = 100L;

    private final EnergyStorageComponent energyStorage = new EnergyStorageComponent(CAPACITY, 0L, MAX_TRANSFER);
    private int activeTicks = 0;

    public HandCrankedGeneratorBlockEntity(BlockPos pos, BlockState state) {
        this(SandStormBlocks.HAND_CRANKED_GENERATOR_BE, pos, state);
    }

    public HandCrankedGeneratorBlockEntity(BlockEntityType<?> type, BlockPos pos, BlockState state) {
        super(type, pos, state);
    }

    public EnergyStorageComponent getEnergyStorage() {
        return energyStorage;
    }

    public int getActiveTicks() {
        return activeTicks;
    }

    public void crank(int energyAmount, int durationTicks) {
        this.energyStorage.generateEnergy(energyAmount);
        this.activeTicks = Math.min(200, this.activeTicks + durationTicks);
        if (this.level != null && !this.level.isClientSide()) {
            HandCrankedGeneratorManager.registerActive(this.level.dimension(), this.worldPosition, this.activeTicks);
        }
        setChanged();
    }

    public void serverTick(Level level, BlockPos pos, BlockState state) {
        boolean dirty = false;

        if (activeTicks > 0) {
            activeTicks--;
            dirty = true;
            HandCrankedGeneratorManager.registerActive(level.dimension(), pos, activeTicks);

            if (energyStorage.getStoredEnergy() > 0) {
                for (Direction dir : Direction.values()) {
                    BlockEntity neighbor = level.getBlockEntity(pos.relative(dir));
                    if (neighbor instanceof BaseMachineBlockEntity machine) {
                        int needed = machine.getMaxEnergy() - machine.getEnergy();
                        if (needed > 0) {
                            int toPush = (int) Math.min(needed, Math.min(MAX_TRANSFER, energyStorage.getStoredEnergy()));
                            if (toPush > 0) {
                                energyStorage.setStoredEnergy(energyStorage.getStoredEnergy() - toPush);
                                machine.setEnergy(machine.getEnergy() + toPush);
                                dirty = true;
                            }
                        }
                    }
                }
            }

            if (activeTicks == 0 && state.getValue(HandCrankedGeneratorBlock.ACTIVE)) {
                level.setBlock(pos, state.setValue(HandCrankedGeneratorBlock.ACTIVE, false), 3);
                dirty = true;
            }
        }

        if (dirty) {
            setChanged();
        }
    }

    @Override
    public void setRemoved() {
        if (level != null && !level.isClientSide()) {
            HandCrankedGeneratorManager.unregisterGenerator(level.dimension(), worldPosition);
        }
        super.setRemoved();
    }

    @Override
    protected void saveAdditional(ValueOutput output) {
        super.saveAdditional(output);
        output.putLong("storedEnergy", this.energyStorage.getStoredEnergy());
        output.putInt("activeTicks", this.activeTicks);
    }

    @Override
    protected void loadAdditional(ValueInput input) {
        super.loadAdditional(input);
        this.energyStorage.setStoredEnergy(input.getLongOr("storedEnergy", 0L));
        this.activeTicks = input.getIntOr("activeTicks", 0);
    }

    @Override
    public Packet<ClientGamePacketListener> getUpdatePacket() {
        return ClientboundBlockEntityDataPacket.create(this);
    }

    @Override
    public CompoundTag getUpdateTag(HolderLookup.Provider registries) {
        return this.saveCustomOnly(registries);
    }
}
