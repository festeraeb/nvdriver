//! P106-100 (GP106, `10de:1c07`, 6 GB GDDR5) board facts for the signed-PMU clock path.
//!
//! Evidence class: original-driver mmiotrace observation and read-only register reads on one
//! P106-100 (VBIOS 86.06.58.00.1C), plus a read-only copy of its PMU surface under the original
//! driver. No NVIDIA binary or firmware was disassembled.
//!
//! The P106-090 (`10de:1c09`) has one GPC; its clock groups leave FLL controller 3 out
//! (`gp107_clock_fll::serialize_group_gp106`). The P106-100 is the full GP106: both GPC
//! controllers (3 and 4) are on the die and the original driver's CLK_FLL_DEVICE group holds four
//! objects. It takes the two-GPC groups of the GP107 path.

use super::gp106_mclk::PCI_ID_P106_090;
use super::gp107_clock_transition::GPC2CLK;
use nv_rs_abi::NvStatus;

pub const PCI_ID_P106_100: u32 = 0x1c07_10de;

/// GP106 boards admitted to the signed-PMU clock path.
pub const fn clock_board(pci_id: u32) -> bool {
    matches!(pci_id, PCI_ID_P106_090 | PCI_ID_P106_100)
}

/// True for the GP106 board with a single GPC (FLL controller 4 only).
pub const fn single_gpc(pci_id: u32) -> bool {
    pci_id == PCI_ID_P106_090
}

/// True for the board the original driver hands over with its logic rail below the boost point's
/// minimum voltage. On the P106-100 its last request before it lets go of the card is 687,500 uV
/// with all three clock domains at 1215 MHz, and the boost point is 800,000 uV with a 793,750 uV
/// minimum: the rail is raised first, then the clocks, as the original driver does at the next
/// start. The GP107 board path and the P106-090 start at or above that minimum and keep the check
/// that refuses a lower rail.
pub const fn rail_starts_below_boost_minimum(pci_id: u32) -> bool {
    pci_id == PCI_ID_P106_100
}

const FLL_HEADER: usize = 0x30;
const FLL_RECORD: usize = 0x40;
const FLL_OBJECTS: usize = 32;

/// Turn the CLK_FLL_DEVICE group built from the P106-100 VBIOS into the group the original driver
/// sent on that board. Its VBIOS FLL parameter word is `0x0010` for all four controllers, so the
/// builder leaves byte `+0x23` of every object and the header mask at `+0x20` clear. In the
/// original driver's group the XBAR and SYS controllers (the objects whose clock domain is not
/// GPC2CLK) have byte `+0x23` set and are named in the header mask; the two GPC controllers are
/// not. After this the group is byte-identical to the captured one
/// (`p106_100_groups_against_the_stock_surface`).
pub fn mark_non_gpc_controllers(group: &mut [u8]) -> Result<(), NvStatus> {
    if group.len() != FLL_HEADER + FLL_OBJECTS * FLL_RECORD {
        return Err(NvStatus::INVALID_ARGUMENT);
    }
    let mut named = 0u32;
    for index in 0..FLL_OBJECTS {
        let base = FLL_HEADER + index * FLL_RECORD;
        if group[base] != 1 {
            continue;
        }
        let domain = u32::from_le_bytes([
            group[base + 0x10],
            group[base + 0x11],
            group[base + 0x12],
            group[base + 0x13],
        ]);
        if domain != GPC2CLK {
            group[base + 0x23] = 1;
            named |= 1 << index;
        }
    }
    for (target, source) in group[0x20..0x24].iter_mut().zip(named.to_le_bytes()) {
        *target = core::hint::black_box(source);
    }
    Ok(())
}

// Memory clock: P8 (405 MHz) <-> P0 (4004 MHz).
//
// The host steps around the scripts are the P106-090 ones (`gp106_mclk`): on this board the original
// driver wrote the same registers with the same values (the `0x900050` set, the clock-latch
// read-modify-writes, both `0x9a04xx` sets, `0x137300`, `0x132000`, `0x137270`), and its training
// pattern load is `gp106_mclk::TRAINING_PATTERN` entry for entry. The four PMU SEQ scripts are this
// board's own: other memory timing words than the P106-090 tables, broadcast `0x9a0910` writes in
// place of the per-partition ones, and no register fix-ups after them.

/// Memory clock the original driver reports at P0 on this board (`PERF` function `0x0a`).
pub const MCLK_P0_KHZ: u32 = 4_004_000;

/// Headless P106-100 `SEQ_P8_RETRAIN`: P8 (405 MHz) retrain ahead of the P8 -> P0 switch (trace line 1807962, command 92).
///
/// Captured script `9ad8d84d`, 164 words; without the opcode `0x34` items: 160 words.
pub const SEQ_P8_RETRAIN: [u32; 160] = [
    0x00030020, 0x00000001, 0x00000000, 0x00090021, 0x009a0200, 0x028f9000, 0x009a0910, 0x080c0000,
    0x009a0914, 0x080c0000, 0x009a0210, 0x00000000, 0x0002002e, 0x000003e8, 0x00030021, 0x009a0310,
    0x00000001, 0x0002002e, 0x000003e8, 0x000b0021, 0x009a0200, 0x828f9000, 0x009a0314, 0x00000001,
    0x009a0200, 0x028f9000, 0x009a0090, 0x00000061, 0x009a0090, 0xc000007f, 0x0002002e, 0x000003e8,
    0x00230021, 0x009a0698, 0x00000000, 0x009a069c, 0x00000000, 0x009a0824, 0x40878fe7, 0x009a1f38,
    0x00010000, 0x009a1f34, 0x00010000, 0x009a0d34, 0x00000000, 0x009a0824, 0xc08f8fe7, 0x009a0824,
    0x40878fe7, 0x001373f4, 0x00011111, 0x001373f4, 0x00011110, 0x001373f4, 0x00011100, 0x001373f4,
    0x00011110, 0x001373ec, 0x00010000, 0x001373f4, 0x00011111, 0x001373f4, 0x00001111, 0x0000d630,
    0x00003000, 0x0000d604, 0x00000001, 0x0002002e, 0x0000fa00, 0x000f0021, 0x00100750, 0x04000009,
    0x00100750, 0x04000001, 0x009a065c, 0x00000000, 0x009a0698, 0x06060606, 0x009a069c, 0x06060606,
    0x009a0694, 0x06100610, 0x009a0824, 0x40848fe7, 0x00020013, 0x0000012c, 0x000d0021, 0x009a0604,
    0x00000001, 0x009a0614, 0x40033e77, 0x009a0610, 0x40033e77, 0x00100778, 0x82000433, 0x009a08e0,
    0x00000000, 0x009a0090, 0x4000007e, 0x0002002e, 0x000007d0, 0x00090021, 0x009a0314, 0x00000001,
    0x009a0310, 0x00000001, 0x009a0210, 0x80000000, 0x009a0300, 0x00000125, 0x0002002e, 0x000003e8,
    0x00070021, 0x009a0200, 0x828f9000, 0x009a0318, 0x00000001, 0x009a0200, 0x028f9000, 0x0002002e,
    0x000003e8, 0x00090021, 0x009a0978, 0x887a3e0f, 0x009a0830, 0x00271091, 0x009a0910, 0x880a0000,
    0x009a0914, 0x880a0000, 0x00020000, 0x00000000, 0x00020001, 0x00900974, 0x00030015, 0x0000000f,
    0x0007a120, 0x00020001, 0x00904974, 0x00030015, 0x0000000f, 0x0007a120, 0x00020001, 0x00908974,
    0x00030015, 0x0000000f, 0x0007a120, 0x00050021, 0x009a0830, 0x01271091, 0x009a0830, 0x00271091,
    0x00030020, 0x00000000, 0x00000000, 0x00030021, 0x009a0200, 0x028f9800, 0x00020016, 0x00000000,
];

/// Headless P106-100 `SEQ_P8_TO_P0`: P8 -> P0 `4004 MHz`, REFMPLL `0x132024 = 0x00053401` (trace line 1808590, command 93).
///
/// Captured script `6a29150a`, 276 words; without the opcode `0x34` items: 272 words.
///
/// One pair is added to the capture: `0x132004 = 0x00010e01`, the DRAMPLL divider, between the two
/// `0x132000` writes. The original driver read that value on the host just before the script (trace line
/// 1808128) and wrote nothing; the P106-090 and GTX 1070 Ti scripts carry the pair at this place.
pub const SEQ_P8_TO_P0: [u32; 274] = [
    0x00030020, 0x00000001, 0x00000000, 0x00070021, 0x009a0330, 0x00100014, 0x0000d638, 0x00006000,
    0x0000d604, 0x00000001, 0x0002002e, 0x00004e20, 0x00090021, 0x009a0200, 0x028f9000, 0x009a0910,
    0x080c0000, 0x009a0914, 0x080c0000, 0x009a0210, 0x00000000, 0x0002002e, 0x000003e8, 0x00030021,
    0x009a0310, 0x00000001, 0x0002002e, 0x000003e8, 0x000b0021, 0x009a0200, 0x828f9000, 0x009a0314,
    0x00000001, 0x009a0200, 0x028f9000, 0x009a0090, 0x00000061, 0x009a0090, 0xc000007f, 0x0002002e,
    0x000003e8, 0x00290021, 0x009a0698, 0x00000000, 0x009a069c, 0x00000000, 0x009a0824, 0xf78c8fe7,
    0x009a0d40, 0x0001e020, 0x00100750, 0x04000009, 0x00100750, 0x04000001, 0x009a0800, 0x00000000,
    0x001373f0, 0x00000003, 0x009a0830, 0x00679090, 0x001373f4, 0x00011111, 0x001373f4, 0x00011110,
    0x001373f4, 0x00011100, 0x00132020, 0x20030000, 0x00137320, 0x00000000, 0x00132030, 0x10000004,
    0x00132034, 0x09381000, 0x00132024, 0x00053401, 0x0013202c, 0x00000100, 0x00132028, 0x10080010,
    0x00132020, 0x20030001, 0x00020000, 0x00020000, 0x00020001, 0x00137390, 0x00030015, 0x00020000,
    0x0000fa00, 0x000d0021, 0x0013202c, 0x00000300, 0x00132028, 0x10040010, 0x001373f4, 0x00001100,
    0x00132000, 0x98010000, 0x00132004, 0x00010e01, 0x00132000, 0x98010001, 0x00020000, 0x00000002,
    0x00020001, 0x00137390, 0x00030015, 0x00000002, 0x0000fa00, 0x001b0021, 0x001373f4, 0x00001110,
    0x001373ec, 0x00030000, 0x001373f0, 0x00000002, 0x001373f4, 0x00001112, 0x001373f4, 0x00000012,
    0x009a0808, 0x48080070, 0x009a0200, 0x028f1000, 0x009a0824, 0xf78c8fe5, 0x009a0808, 0x4aa80070,
    0x009a0824, 0xf78c8f85, 0x009a1f38, 0x00010000, 0x009a1f34, 0x00010000, 0x009a0d34, 0x00000000,
    0x00020013, 0x0000012c, 0x00050021, 0x009a065c, 0x00000022, 0x009a060c, 0xfd0020d0, 0x00020013,
    0x0000012c, 0x00230021, 0x009a082c, 0x00050000, 0x009a0830, 0x0067a090, 0x009a0248, 0x992844a7,
    0x009a0290, 0x1c78dc58, 0x009a0294, 0x29278299, 0x009a0298, 0x881c0a00, 0x009a029c, 0x2300414c,
    0x009a02a0, 0xd5840032, 0x009a02a4, 0xa6b270e2, 0x009a02a8, 0x0200860f, 0x009a0614, 0x40044e77,
    0x009a0610, 0x40044e77, 0x00100778, 0x82000444, 0x009a024c, 0x190521f3, 0x009a1f30, 0x002c1803,
    0x009a08e0, 0x00000000, 0x009a0090, 0x4000007e, 0x0002002e, 0x000007d0, 0x000d0021, 0x009a0314,
    0x00000001, 0x009a0310, 0x00000001, 0x009a0210, 0x80000000, 0x009a0294, 0x25278299, 0x009a0910,
    0xa4010000, 0x009a0914, 0xa4010000, 0x00020000, 0x00000000, 0x00020001, 0x00900974, 0x00030015,
    0x0000000f, 0x0007a120, 0x00020001, 0x00904974, 0x00030015, 0x0000000f, 0x0007a120, 0x00020001,
    0x00908974, 0x00030015, 0x0000000f, 0x0007a120, 0x0002002e, 0x000003e8, 0x00090021, 0x009a0294,
    0x29278299, 0x009a0338, 0x00300103, 0x009a0300, 0x00000825, 0x009a0354, 0x00800003, 0x0002002e,
    0x000003e8, 0x00090021, 0x009a0348, 0x00700000, 0x009a0200, 0x828f1000, 0x009a0318, 0x00000001,
    0x009a0200, 0x028f1000, 0x0002002e, 0x000003e8, 0x00070021, 0x009a0978, 0x887e1e0f, 0x009a0910,
    0xa40e0000, 0x009a0914, 0xa40e0000, 0x00020000, 0x00000000, 0x00020001, 0x00900974, 0x00030015,
    0x0000000f, 0x0007a120, 0x00020001, 0x00904974, 0x00030015, 0x0000000f, 0x0007a120, 0x00020001,
    0x00908974, 0x00030015, 0x0000000f, 0x0007a120, 0x0002002e, 0x000003e8, 0x00070021, 0x009a0800,
    0x00000004, 0x009a0910, 0x250c0000, 0x009a0914, 0x250c0000, 0x00030020, 0x00000000, 0x00000000,
    0x00020016, 0x00000000,
];

/// Headless P106-100 `SEQ_P0_TO_P8`: P0 -> P8 405 MHz, REFMPLL `0x132024 = 0x00043b01` (trace line 1972301, command 109).
///
/// Captured script `6e777a39`, 244 words; without the opcode `0x34` items: 240 words.
pub const SEQ_P0_TO_P8: [u32; 240] = [
    0x00030020, 0x00000001, 0x00000000, 0x00070021, 0x009a0910, 0x240c0000, 0x009a0914, 0x240c0000,
    0x009a0210, 0x00000000, 0x0002002e, 0x000003e8, 0x00030021, 0x009a0310, 0x00000001, 0x0002002e,
    0x000003e8, 0x000b0021, 0x009a0200, 0x828f1000, 0x009a0314, 0x00000001, 0x009a0200, 0x028f1000,
    0x009a0090, 0x00000061, 0x009a0090, 0xc000007f, 0x0002002e, 0x000003e8, 0x00350021, 0x009a0698,
    0x00000000, 0x009a069c, 0x00000000, 0x009a0824, 0xf78f8f85, 0x009a1f38, 0x00010000, 0x009a1f34,
    0x00010000, 0x009a0d34, 0x00000000, 0x009a0824, 0xf78f8fe7, 0x009a0d40, 0x0001e000, 0x009a0824,
    0x40878fe7, 0x009a0808, 0x4aa00070, 0x009a0200, 0x028f9000, 0x009a0830, 0x01672090, 0x009a0830,
    0x00672090, 0x001373f4, 0x00001112, 0x001373f4, 0x00001110, 0x001373f4, 0x00001100, 0x00132000,
    0x98030000, 0x00132000, 0x98030002, 0x00132020, 0x20030000, 0x00137320, 0x00000000, 0x00132030,
    0x10000006, 0x00132034, 0x06671000, 0x00132024, 0x00043b01, 0x0013202c, 0x00000100, 0x00132028,
    0x10080010, 0x00132020, 0x20030001, 0x00020000, 0x00020000, 0x00020001, 0x00137390, 0x00030015,
    0x00020000, 0x0000fa00, 0x00230021, 0x0013202c, 0x00000300, 0x00132028, 0x10040010, 0x001373f4,
    0x00011100, 0x001373f4, 0x00011110, 0x001373f0, 0x00000001, 0x001373ec, 0x00010000, 0x001373f4,
    0x00011111, 0x001373f4, 0x00001111, 0x009a0830, 0x00272091, 0x00100750, 0x04000009, 0x00100750,
    0x04000001, 0x009a065c, 0x00000000, 0x009a0698, 0x06060606, 0x009a069c, 0x06060606, 0x009a0694,
    0x06100610, 0x009a060c, 0xfd002050, 0x009a0824, 0x40848fe7, 0x00020013, 0x0000012c, 0x00250021,
    0x009a082c, 0x00150000, 0x009a0830, 0x00271091, 0x009a0248, 0xc4145547, 0x009a0290, 0x0410190c,
    0x009a0294, 0x24310289, 0x009a0298, 0x88050411, 0x009a029c, 0x220018ec, 0x009a02a0, 0xd3618032,
    0x009a02a4, 0xa6b27092, 0x009a02a8, 0x0200860b, 0x009a0614, 0x40033e77, 0x009a0610, 0x40033e77,
    0x009a0808, 0x48000070, 0x00100778, 0x82000433, 0x009a024c, 0x040521f3, 0x009a1f30, 0x002c1603,
    0x009a08e0, 0x00000000, 0x009a0090, 0x4000007e, 0x0002002e, 0x000007d0, 0x000d0021, 0x009a0314,
    0x00000001, 0x009a0310, 0x00000001, 0x009a0210, 0x80000000, 0x009a0338, 0x00300023, 0x009a0300,
    0x00000125, 0x009a0354, 0x00800000, 0x0002002e, 0x000003e8, 0x00090021, 0x009a0330, 0x00100030,
    0x009a0348, 0x00700088, 0x0000d638, 0x00003000, 0x0000d604, 0x00000001, 0x0002002e, 0x00004e20,
    0x00070021, 0x009a0200, 0x828f9000, 0x009a0318, 0x00000001, 0x009a0200, 0x028f9000, 0x0002002e,
    0x000003e8, 0x00090021, 0x009a0978, 0x887a3e0f, 0x009a0830, 0x00271091, 0x009a0910, 0x880a0000,
    0x009a0914, 0x880a0000, 0x00020000, 0x00000000, 0x00020001, 0x00900974, 0x00030015, 0x0000000f,
    0x0007a120, 0x00020001, 0x00904974, 0x00030015, 0x0000000f, 0x0007a120, 0x00020001, 0x00908974,
    0x00030015, 0x0000000f, 0x0007a120, 0x00050021, 0x009a0830, 0x01271091, 0x009a0830, 0x00271091,
    0x00030020, 0x00000000, 0x00000000, 0x00030021, 0x009a0200, 0x028f9800, 0x00020016, 0x00000000,
];

/// Headless P106-100 `SEQ_P8_SETTLE`: P8 retrain that ends the P0 -> P8 switch (trace line 1972848, command 110).
///
/// Captured script `4233e2e6`, 164 words; without the opcode `0x34` items: 160 words.
pub const SEQ_P8_SETTLE: [u32; 160] = [
    0x00030020, 0x00000001, 0x00000000, 0x00090021, 0x009a0200, 0x028f9000, 0x009a0910, 0x080c0000,
    0x009a0914, 0x080c0000, 0x009a0210, 0x00000000, 0x0002002e, 0x000003e8, 0x00030021, 0x009a0310,
    0x00000001, 0x0002002e, 0x000003e8, 0x000b0021, 0x009a0200, 0x828f9000, 0x009a0314, 0x00000001,
    0x009a0200, 0x028f9000, 0x009a0090, 0x00000061, 0x009a0090, 0xc000007f, 0x0002002e, 0x000003e8,
    0x00230021, 0x009a0698, 0x00000000, 0x009a069c, 0x00000000, 0x009a0824, 0x40878fe7, 0x009a1f38,
    0x00010000, 0x009a1f34, 0x00010000, 0x009a0d34, 0x00000000, 0x009a0824, 0xc08f8fe7, 0x009a0824,
    0x40878fe7, 0x001373f4, 0x00011111, 0x001373f4, 0x00011110, 0x001373f4, 0x00011100, 0x001373f4,
    0x00011110, 0x001373ec, 0x00010000, 0x001373f4, 0x00011111, 0x001373f4, 0x00001111, 0x0000d630,
    0x00006000, 0x0000d604, 0x00000001, 0x0002002e, 0x0000fa00, 0x000f0021, 0x00100750, 0x04000009,
    0x00100750, 0x04000001, 0x009a065c, 0x00000000, 0x009a0698, 0x06060606, 0x009a069c, 0x06060606,
    0x009a0694, 0x06100610, 0x009a0824, 0x40848fe7, 0x00020013, 0x0000012c, 0x000d0021, 0x009a0604,
    0x00000201, 0x009a0614, 0x30033e77, 0x009a0610, 0x30033e77, 0x00100778, 0x82000333, 0x009a08e0,
    0x00000000, 0x009a0090, 0x4000007e, 0x0002002e, 0x000007d0, 0x00090021, 0x009a0314, 0x00000001,
    0x009a0310, 0x00000001, 0x009a0210, 0x80000000, 0x009a0300, 0x00000125, 0x0002002e, 0x000003e8,
    0x00070021, 0x009a0200, 0x828f9000, 0x009a0318, 0x00000001, 0x009a0200, 0x028f9000, 0x0002002e,
    0x000003e8, 0x00090021, 0x009a0978, 0x887a3e0f, 0x009a0830, 0x00271091, 0x009a0910, 0x880a0000,
    0x009a0914, 0x880a0000, 0x00020000, 0x00000000, 0x00020001, 0x00900974, 0x00030015, 0x0000000f,
    0x0007a120, 0x00020001, 0x00904974, 0x00030015, 0x0000000f, 0x0007a120, 0x00020001, 0x00908974,
    0x00030015, 0x0000000f, 0x0007a120, 0x00050021, 0x009a0830, 0x01271091, 0x009a0830, 0x00271091,
    0x00030020, 0x00000000, 0x00000000, 0x00030021, 0x009a0200, 0x028f9800, 0x00020016, 0x00000000,
];

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;

    #[test]
    fn p106_100_is_a_two_gpc_clock_board() {
        assert!(clock_board(PCI_ID_P106_100));
        assert!(!single_gpc(PCI_ID_P106_100));
        // The P106-090 keeps its single-GPC groups.
        assert!(clock_board(PCI_ID_P106_090));
        assert!(single_gpc(PCI_ID_P106_090));
        // Other GP106 boards have no captured groups to compare with.
        assert!(!clock_board(0x1c03_10de));
        assert!(!clock_board(0x1c02_10de));
    }

    #[test]
    fn only_the_p106_100_may_start_below_the_boost_minimum() {
        // The original driver's last voltage request on the board (mmiotrace 2026-12-13, command
        // 137 of the loaded session) against the minimum of the boost point this driver computed
        // on the same board (run of 2026-12-22, note 0x4c4701a5).
        const STOCK_HAND_OVER_REQUEST_UV: u32 = 687_500;
        const BOOST_MINIMUM_UV: u32 = 793_750;
        const { assert!(STOCK_HAND_OVER_REQUEST_UV < BOOST_MINIMUM_UV) };
        assert!(rail_starts_below_boost_minimum(PCI_ID_P106_100));
        assert!(!rail_starts_below_boost_minimum(PCI_ID_P106_090));
        assert!(!rail_starts_below_boost_minimum(0x1cba_10de));
    }

    /// Objects 0 and 1 are GPC controllers, 2 is SYS, 3 is XBAR, as in the P106-100 group.
    fn synthetic_fll_group() -> std::vec::Vec<u8> {
        let mut group = std::vec![0u8; FLL_HEADER + FLL_OBJECTS * FLL_RECORD];
        for (index, domain) in [GPC2CLK, GPC2CLK, 0x8000, 0x4000].into_iter().enumerate() {
            let base = FLL_HEADER + index * FLL_RECORD;
            group[base] = 1;
            group[base + 0x10..base + 0x14].copy_from_slice(&domain.to_le_bytes());
        }
        group
    }

    #[test]
    fn xbar_and_sys_controllers_are_marked_and_named() {
        let mut group = synthetic_fll_group();
        assert_eq!(mark_non_gpc_controllers(&mut group), Ok(()));
        let flag = |index: usize| group[FLL_HEADER + index * FLL_RECORD + 0x23];
        assert_eq!([flag(0), flag(1), flag(2), flag(3)], [0, 0, 1, 1]);
        assert_eq!(
            u32::from_le_bytes(group[0x20..0x24].try_into().unwrap()),
            0x0c
        );
        // An unused object is left alone.
        assert_eq!(flag(4), 0);
    }

    #[test]
    fn a_group_of_another_size_is_refused() {
        let mut short = std::vec![0u8; FLL_HEADER + FLL_RECORD];
        assert_eq!(
            mark_non_gpc_controllers(&mut short),
            Err(NvStatus::INVALID_ARGUMENT)
        );
    }

    fn items(words: &[u32]) -> std::vec::Vec<&[u32]> {
        let mut out = std::vec::Vec::new();
        let mut at = 0;
        while at < words.len() {
            let size = (words[at] >> 16) as usize;
            assert!(size != 0 && at + size <= words.len());
            out.push(&words[at..at + size]);
            at += size;
        }
        out
    }

    const SCRIPTS: [(&str, &[u32]); 4] = [
        ("9ad8d84d", &SEQ_P8_RETRAIN),
        ("6a29150a", &SEQ_P8_TO_P0),
        ("6e777a39", &SEQ_P0_TO_P8),
        ("4233e2e6", &SEQ_P8_SETTLE),
    ];

    #[test]
    fn scripts_are_well_formed_and_headless() {
        for (name, table) in SCRIPTS {
            let all = items(table);
            // FB_STOP(1) first, EXIT last, no opcode 0x34 item, no display register.
            assert_eq!(all[0], &[0x0003_0020, 1, 0], "{name}");
            assert_eq!(all[all.len() - 1][0] & 0xffff, 0x16, "{name}");
            assert!(!all.iter().any(|item| item[0] & 0xffff == 0x34), "{name}");
            // Polls read the training status of the three partitions (three per training pass) or
            // the PLL lock register, nothing else.
            let polled = |register: u32| {
                all.iter()
                    .filter(|item| item[0] & 0xffff == 0x01 && item[1] == register)
                    .count()
            };
            let training = [
                polled(0x0090_0974),
                polled(0x0090_4974),
                polled(0x0090_8974),
            ];
            assert!(
                training[0] >= 1 && training[1] == training[0] && training[2] == training[0],
                "{name}"
            );
            let all_polls = all.iter().filter(|item| item[0] & 0xffff == 0x01).count();
            assert_eq!(all_polls, 3 * training[0] + polled(0x0013_7390), "{name}");
            assert!(
                table.len() * 4 <= crate::gpu::gp10x_mclk_p0::SEQ_MAX_BYTES,
                "{name}"
            );
        }
        // Only the up script enables the DRAMPLL, with the divider written between the two control writes.
        let up: std::vec::Vec<u32> = SEQ_P8_TO_P0.to_vec();
        let at = up
            .windows(6)
            .position(|w| {
                w == [
                    0x0013_2000,
                    0x9801_0000,
                    0x0013_2004,
                    0x0001_0e01,
                    0x0013_2000,
                    0x9801_0001,
                ]
            })
            .unwrap();
        assert!(at > 0);
        assert!(!SEQ_P0_TO_P8.contains(&0x0013_2004) && !SEQ_P8_RETRAIN.contains(&0x0013_2004));
        // P0 and P8 REFMPLL coefficients of the two switch scripts.
        assert!(SEQ_P8_TO_P0
            .windows(2)
            .any(|w| w == [0x0013_2024, 0x0005_3401]));
        assert!(SEQ_P0_TO_P8
            .windows(2)
            .any(|w| w == [0x0013_2024, 0x0004_3b01]));
    }

    /// The tables against the scripts captured on the board. `P106_SEQ_DIR` holds
    /// `seq_script_<sha8>.bin` as the original driver wrote them (session 0 of the trace).
    #[test]
    #[ignore = "requires the SEQ scripts captured on a P106-100 (10de:1c07) in P106_SEQ_DIR"]
    fn p106_100_scripts_equal_the_captured_ones() {
        let dir = std::path::PathBuf::from(std::env::var_os("P106_SEQ_DIR").unwrap());
        for (name, table) in SCRIPTS {
            let raw = std::fs::read(dir.join(std::format!("seq_script_{name}.bin"))).unwrap();
            let words: std::vec::Vec<u32> = raw
                .as_chunks::<4>()
                .0
                .iter()
                .map(|bytes| u32::from_le_bytes(*bytes))
                .collect();
            // The headless rule of `gp104_mclk`: nothing before FB_STOP(1), no opcode 0x34 item.
            let all = items(&words);
            let start = all
                .iter()
                .position(|item| item[0] & 0xffff == 0x20 && item[1] == 1)
                .unwrap();
            let mut headless: std::vec::Vec<u32> = std::vec::Vec::new();
            for item in &all[start..] {
                if item[0] & 0xffff != 0x34 {
                    headless.extend_from_slice(item);
                }
            }
            if name == "6a29150a" {
                // The one added pair (see `SEQ_P8_TO_P0`): the capture has the two control writes
                // next to each other.
                let at = headless
                    .windows(4)
                    .position(|w| w == [0x0013_2000, 0x9801_0000, 0x0013_2000, 0x9801_0001])
                    .unwrap();
                let mut header = at;
                while headless[header] & 0xffff != 0x21
                    || (headless[header] >> 16) as usize <= at - header
                {
                    header -= 1;
                }
                headless[header] += 2 << 16;
                headless.splice(at + 2..at + 2, [0x0013_2004, 0x0001_0e01]);
            }
            assert_eq!(headless.as_slice(), table, "script {name}");
        }
    }

    fn fixture_rom() -> std::vec::Vec<u8> {
        let raw = std::fs::read(std::env::var_os("P106_BOARD_ROM").unwrap()).unwrap();
        let mut assembled = std::vec![0u8; raw.len().max(0x40000)];
        match crate::gpu::gp107_voltage::assemble_prom_image(&raw, &mut assembled) {
            Ok(len) => {
                assembled.truncate(len);
                assembled
            }
            Err(status) => panic!("PROM image refused: {:#x}", status.0),
        }
    }

    fn differing(name: &str, built: &[u8], stock: &[u8]) -> usize {
        let at: std::vec::Vec<usize> = (0..built.len())
            .filter(|&at| built[at] != stock[at])
            .collect();
        std::eprintln!(
            "P106-100 {name}: {} bytes, {} differ",
            built.len(),
            at.len()
        );
        for &at in at.iter().take(48) {
            std::eprintln!(
                "P106-100   +{at:#06x}: built {:02x} stock {:02x}",
                built[at],
                stock[at]
            );
        }
        at.len()
    }

    /// The operating point this driver asks for on the P106-100 against the original driver's top
    /// request under load on the same board (mmiotrace 2026-12-22, load session, commands 124-126:
    /// GPC2CLK 3,822,000 kHz, XBAR2CLK 3,695,000, SYS2CLK 3,417,000, rail 1,043,750 uV with a
    /// 787,500 uV minimum). It reaches that point from 3,012,000 kHz at 800,000 uV within half a
    /// second of the load starting and holds it (nvidia-smi: 1911 MHz core, 72-73 W).
    ///
    /// `P106_VF_CURVE`: the voltage-frequency curve the PMU returned in that session, one
    /// `index MHz uV` line per point (92 points).
    #[test]
    #[ignore = "requires a P106-100 (10de:1c07) PROM image and its PMU voltage-frequency curve from the original driver's load session"]
    fn p106_100_operating_point_is_the_stock_load_point() {
        use crate::gpu::{
            gp107_clock_domains, gp107_clock_fll, gp107_clock_points, gp107_clock_transition,
        };
        let rom = fixture_rom();
        let domains = gp107_clock_domains::ClockDomains::from_rom(&rom).unwrap();
        let mut fll = std::vec![0u8; gp107_clock_fll::GROUP_BYTES];
        gp107_clock_fll::serialize_group(&rom, &domains, &mut fll).unwrap();
        mark_non_gpc_controllers(&mut fll).unwrap();
        // The status surface as the PMU fills it: class 5 header, one bit per point, 0xa0-byte
        // records after the 0x110-byte header with the frequency at +12 and the voltage at +16.
        let mut status = std::vec![0u8; gp107_clock_points::STATUS_BYTES];
        status[..3].copy_from_slice(&[5, 0xff, 5]);
        let curve = std::fs::read_to_string(std::env::var_os("P106_VF_CURVE").unwrap()).unwrap();
        let mut points = 0;
        for line in curve
            .lines()
            .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        {
            let mut words = line
                .split_whitespace()
                .map(|word| word.parse::<u32>().unwrap());
            let (index, mhz, uv) = (
                words.next().unwrap() as usize,
                words.next().unwrap(),
                words.next().unwrap(),
            );
            status[8 + index / 8] |= 1 << (index % 8);
            let row = 0x110 + index * 0xa0;
            status[row] = 2;
            status[row + 12..row + 14].copy_from_slice(&(mhz as u16).to_le_bytes());
            status[row + 16..row + 20].copy_from_slice(&uv.to_le_bytes());
            points += 1;
        }
        assert_eq!(points, 92);
        let point = gp107_clock_transition::boost_operating_point(&rom, &fll, &status).unwrap();
        std::eprintln!(
            "P106-100 POINT gpc {} xbar {} sys {} target {} minimum {}",
            point.clocks.gpc_khz,
            point.clocks.xbar_khz,
            point.clocks.sys_khz,
            point.rail.target_uv,
            point.rail.minimum_uv
        );
        assert_eq!(
            (
                point.clocks.gpc_khz,
                point.clocks.xbar_khz,
                point.clocks.sys_khz
            ),
            (3_822_000, 3_695_000, 3_417_000)
        );
        assert_eq!(
            (point.rail.target_uv, point.rail.minimum_uv),
            (1_043_750, 787_500)
        );
    }

    /// The clock and voltage groups built from the P106-100 VBIOS and VIN fuses with the two-GPC
    /// builders, against the groups in the PMU surface of the same board under the original driver.
    ///
    /// `P106_BOARD_ROM`: raw PROM image. `P106_VIN_FUSES`: five hex words (registers 0x2164c,
    /// 0x21650, 0x21654, 0x21668, 0x2166c). `P106_SURFACE`: read-only copy of the PMU surface.
    #[test]
    #[ignore = "requires a P106-100 (10de:1c07) PROM image, its VIN fuse words and a copy of its PMU surface under the original driver"]
    fn p106_100_groups_against_the_stock_surface() {
        use crate::gpu::{
            gp107_clock_control, gp107_clock_domains, gp107_clock_fll, gp107_clock_points,
            gp107_clock_programs, gp107_clock_vin, gp107_voltage,
        };
        let rom = fixture_rom();
        let surface = std::fs::read(std::env::var_os("P106_SURFACE").unwrap()).unwrap();
        let words: std::vec::Vec<u32> = std::env::var("P106_VIN_FUSES")
            .unwrap()
            .split_whitespace()
            .map(|word| u32::from_str_radix(word.trim_start_matches("0x"), 16).unwrap())
            .collect();
        let fuses = gp107_clock_vin::Fuses {
            revision: words[0],
            gpc0: words[1],
            gpc1: words[2],
            gpc2: 0,
            gpc3: 0,
            gpc4: 0,
            gpc5: 0,
            shared: words[3],
            sram: words[4],
        };
        let domains = gp107_clock_domains::ClockDomains::from_rom(&rom).unwrap();
        let programs = gp107_clock_programs::ClockPrograms::from_rom(&rom).unwrap();

        let mut vin = std::vec![0u8; gp107_clock_vin::GROUP_BYTES];
        gp107_clock_vin::serialize_group(&rom, &fuses, &mut vin).unwrap();
        let mut fll = std::vec![0u8; gp107_clock_fll::GROUP_BYTES];
        gp107_clock_fll::serialize_group(&rom, &domains, &mut fll).unwrap();
        // Before the board step the group is not the captured one (three bytes).
        assert_ne!(&fll[..], &surface[0x07_ebc0..0x07_ebc0 + fll.len()]);
        mark_non_gpc_controllers(&mut fll).unwrap();
        let mut control = std::vec![0u8; gp107_clock_control::GROUP_BYTES];
        gp107_clock_control::serialize_group(&rom, &domains, &mut control).unwrap();
        let mut domain = std::vec![0u8; gp107_clock_domains::GROUP_BYTES];
        domains.serialize_group(&mut domain).unwrap();
        let mut program = std::vec![0u8; gp107_clock_programs::GROUP_BYTES];
        programs
            .serialize_group(&domains, gp107_clock_fll::LUT_POINTS, &mut program)
            .unwrap();
        let mut points = std::vec![0u8; gp107_clock_points::GROUP_BYTES];
        gp107_clock_points::serialize_group(&programs, &domains, &mut points).unwrap();
        let mut voltage = std::vec![0u8; gp107_voltage::GROUP_BYTES];
        gp107_voltage::serialize_groups(&rom, &mut voltage).unwrap();
        let (volt_device, rest) = voltage.split_at(gp107_voltage::DEVICE_GROUP_BYTES);
        let (volt_rail, volt_policy) = rest.split_at(gp107_voltage::RAIL_GROUP_BYTES);

        let at = |offset: usize, len: usize| &surface[offset..offset + len];
        // The three groups that depend on which GPC controllers are on the die.
        let vin_diff = differing("CLK_VIN_DEVICE (class 3)", &vin, at(0x07_9500, vin.len()));
        let fll_diff = differing("CLK_FLL_DEVICE (class 4)", &fll, at(0x07_ebc0, fll.len()));
        let control_diff = differing(
            "CLK_FREQ_CONTROLLER (class 6)",
            &control,
            at(0x07_cfa0, control.len()),
        );
        // The rest, reported for the record.
        differing("CLK_DOMAIN (class 1)", &domain, at(0x07_9d30, domain.len()));
        differing("CLK_PROG (class 2)", &program, at(0x07_f3f0, program.len()));
        differing(
            "CLK_VF_POINT (class 5)",
            &points,
            at(0x08_a370, points.len()),
        );
        differing(
            "VOLT_DEVICE (class 0x13)",
            volt_device,
            at(0x1e_4b50, volt_device.len()),
        );
        differing(
            "VOLT_RAIL (class 0x12)",
            volt_rail,
            at(0x1e_5770, volt_rail.len()),
        );
        differing(
            "VOLT_POLICY (class 0x14)",
            volt_policy,
            at(0x1e_5360, volt_policy.len()),
        );
        assert_eq!((vin_diff, fll_diff, control_diff), (0, 0, 0));
    }
}
