use crate::sys_util as util;
use mod_api::{Compound, ItemStack, Tag};

const CUSTOM_DATA: &str = "minecraft:custom_data";

pub fn data(stack: &ItemStack) -> Compound {
    stack.components().and_then(|all| util::child(all.as_nbt(), CUSTOM_DATA)).unwrap_or_default()
}

pub fn set_data(stack: &mut ItemStack, data: Compound) -> bool {
    let mut patch = Compound::new();
    util::put(&mut patch, CUSTOM_DATA, Tag::Compound(data));
    stack.apply_components(&patch).is_ok()
}

pub fn int(stack: &ItemStack, key: &str) -> i32 {
    util::int(&data(stack), key)
}

pub fn set_int(stack: &mut ItemStack, key: &str, value: i32) -> bool {
    let mut all = data(stack);
    util::put_int(&mut all, key, value);
    set_data(stack, all)
}

pub fn flag(stack: &ItemStack, key: &str) -> bool {
    util::flag(&data(stack), key)
}

pub fn set_flag(stack: &mut ItemStack, key: &str, value: bool) -> bool {
    let mut all = data(stack);
    util::put_flag(&mut all, key, value);
    set_data(stack, all)
}
