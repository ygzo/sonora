#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_3ddd70_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_3ddd70_chunk_7(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_3ddd70_state,
) -> u32 {
    let mut v10149: u64 = (*s).v10148 as u64;
    let mut v10150: u64 = (*s).v10078.wrapping_add(v10149);
    let mut v10151: u64 = temari_payload_read_sized::<1>(ctx, v10150);
    let mut v10152: u64 = v10151 << 2 as u64;
    let mut v10153: u64 = v10152 & (248 as u64);
    let mut v10154: u64 = v10153 ^ (184 as u64);
    let mut v10155: u64 = v10151 << 1 as u64;
    let mut v10156: u64 = v10155 ^ (160 as u64);
    let mut v10157: u64 = v10154.wrapping_add(v10156);
    let mut v10158: u64 = v10157 << 1 as u64;
    let mut v10159: u64 = v10158
        .wrapping_add(24 as u64);
    let mut v10160: u64 = v10159 & (32 as u64);
    let mut v10161: u64 = v10157
        .wrapping_add(220 as u64);
    let mut v10162: u64 = v10161.wrapping_sub(v10160);
    let mut v10163: u64 = v10162 & (254 as u64);
    let mut v10164: u64 = temari_payload_read_sized::<8>(ctx, (*s).v32);
    let mut v10165: u64 = temari_payload_read_sized::<8>(ctx, (*s).v359);
    let mut v10166: u64 = v10165.wrapping_add(v10164);
    let mut v10167: u64 = v10151 & (255 as u64);
    let mut v10168: u64 = v10167 ^ v10163;
    let mut v10169: u64 = v10168 ^ (10 as u64);
    temari_payload_write_sized::<1>(ctx, v10166, v10169);
    let mut v10171: u32 = ((*s).v9820 as u64 >> 24 as u64)
        as u32;
    let mut v10172: u32 = v10171 ^ 192u32;
    let mut v10173: u64 = v10172 as u64;
    let mut v10174: u64 = (*s).v9722.wrapping_add(v10173);
    let mut v10175: u64 = temari_payload_read_sized::<1>(ctx, v10174);
    let mut v10176: u64 = temari_payload_read_sized::<8>(ctx, (*s).v32);
    let mut v10177: u64 = temari_payload_read_sized::<8>(ctx, (*s).v225);
    let mut v10178: u64 = v10177.wrapping_add(v10176);
    let mut v10179: u64 = v10175 & (255 as u64);
    let mut v10180: u64 = v10179 ^ (14 as u64);
    temari_payload_write_sized::<1>(ctx, v10178, v10180);
    let mut v10182: u32 = (*s).v9867 & 255u32;
    let mut v10183: u32 = v10182 ^ 212u32;
    let mut v10184: u32 = v10183 << 1 as u64;
    let mut v10185: u32 = v10184 & 372u32;
    let mut v10186: u32 = v10183.wrapping_add(2633504442u32);
    let mut v10187: u32 = v10186.wrapping_sub(v10185);
    let mut v10188: u32 = v10187 ^ 104399547u32;
    let mut v10189: u32 = v10188 << 1 as u64;
    let mut v10190: u32 = v10189 & 805316406u32;
    let mut v10191: u32 = v10188.wrapping_add(1477245851u32);
    let mut v10192: u32 = v10191.wrapping_sub(v10190);
    let mut v10193: u32 = v10192 ^ 3268276110u32;
    let mut v10194: u64 = v10193 as u64;
    let mut v10195: u64 = (*s).v9922.wrapping_add(v10194);
    let mut v10196: u64 = temari_payload_read_sized::<1>(ctx, v10195);
    let mut v10197: u64 = temari_payload_read_sized::<8>(ctx, (*s).v32);
    let mut v10198: u64 = temari_payload_read_sized::<8>(ctx, (*s).v392);
    let mut v10199: u64 = v10198.wrapping_add(v10197);
    let mut v10200: u64 = v10196 & (255 as u64);
    let mut v10201: u64 = v10200 ^ (136 as u64);
    temari_payload_write_sized::<1>(ctx, v10199, v10201);
    let mut v10203: u64 = (*s).v10066 << 1 as u64;
    let mut v10204: u64 = v10203
        .wrapping_add(32 as u64);
    let mut v10205: u64 = v10204
        & (895269920 as u64);
    let mut v10206: u64 = (*s).v10066.wrapping_sub(v10205);
    let mut v10207: u32 = v10206 as u32;
    let mut v10208: u32 = v10207.wrapping_add(447634976u32);
    let mut v10209: u64 = v10208 as u64;
    let mut v10210: u32 = v10208 ^ 447634960u32;
    let mut v10211: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549072 as u64);
    let mut v10212: u64 = temari_payload_read_sized::<4>(ctx, v10211);
    let mut v10213: u32 = v10212 as u32;
    let mut v10214: u8 = ((v10210 < v10213) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v10215: u64 = v10214 as u64;
    let mut v10216: u64 = (if v10214 as i32 != 0 {
        4294967292 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v10217: u64 = (*s).v9596.wrapping_add(v10215);
    let mut v10218: u64 = v10217
        .wrapping_add(4294967295 as u64);
    let mut v10219: u64 = v10218.wrapping_add(v10216);
    let mut v10220: u64 = v10219
        & (4294967295 as u64);
    let mut v10221: u64 = v10217 << 32 as u64;
    let mut v10222: u64 = (*s)
        .p1
        .wrapping_add(29520 as u64);
    let mut v10223: u64 = (v10221 as i64 >> 30 as u64)
        as u64;
    let mut v10224: u64 = v10223.wrapping_add(v10222);
    let mut v10225: u64 = temari_payload_read_sized::<4>(ctx, v10224);
    let mut v10226: u64 = v10225 << 32 as u64;
    let mut v10227: u64 = (v10226 as i64 >> 32 as u64)
        as u64;
    let mut v10228: u64 = (*s)
        .p1
        .wrapping_add(4054384 as u64);
    let mut v10229: u64 = v10227.wrapping_add(v10228);
    let mut v10230: u8 = ((v10229 < v10227) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v10231: u64 = (18446744073705497231 as u64)
        .wrapping_sub((*s).p1);
    let mut v10232: u64 = v10231 ^ v10227;
    let mut v10233: u64 = v10229 ^ v10227;
    let mut v10234: u64 = v10233 & v10232;
    let mut v10235: u8 = ((v10229 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v10236: u8 = v10229 as u8;
    let mut v10237: u8 = (v10236 as u64 >> 4 as u64)
        as u8;
    let mut v10238: u8 = v10237 ^ v10236;
    let mut v10239: u8 = (v10238 as u64 >> 2 as u64)
        as u8;
    let mut v10240: u8 = v10239 ^ v10238;
    let mut v10241: u8 = (v10240 as u64 >> 1 as u64)
        as u8;
    let mut v10242: u8 = v10241 ^ v10240;
    *(*s).p0 = v10229;
    *(*s).v0 = (*s).v10128;
    *(*s).v1 = v10228;
    *(*s).v2 = v10198;
    *(*s).v3 = v10222;
    *(*s).v4 = (*s).v10119;
    *(*s).v5 = (*s).v6;
    *(*s).v7 = (*s).v8;
    *(*s).v9 = (*s).v9866;
    *(*s).v10 = (*s).v10066;
    *(*s).v11 = (*s).v9921;
    *(*s).v12 = (*s).v10073;
    *(*s).v13 = (*s).v9599;
    *(*s).v14 = (*s).v9596;
    *(*s).v15 = v10209;
    *(*s).v17 = v10220;
    let mut v10259: u8 = v10242 << 2 as u64;
    let mut v10260: u8 = v10259 & 4u8;
    let mut v10261: u8 = v10230;
    let mut v10262: u8 = v10260 | v10261;
    let mut v10263: u8 = v10262 ^ 4u8;
    let mut v10264: u64 = v10263 as u64;
    let mut v10265: u64 = (if v10235 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v10266: u64 = v10229 >> 56 as u64;
    let mut v10267: u64 = v10266 & (128 as u64);
    let mut v10268: u64 = v10234 >> 52 as u64;
    let mut v10269: u64 = v10268 & (2048 as u64);
    let mut v10270: u64 = v10267 | v10265;
    let mut v10271: u64 = v10270 | v10269;
    let mut v10272: u64 = v10271 | v10264;
    *(*s).v18 = v10272;
    *(*s).v19 = 2245 as u64;
    let mut v10275: u64 = v10229.wrapping_sub((*s).p1);
    (*s).result = v10275;
    return 0xffffffff as u32;
}

