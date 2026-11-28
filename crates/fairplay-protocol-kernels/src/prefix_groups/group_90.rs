#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_spc_skr1_cipher_30cff0_chunk_0,temari_spc_skr1_cipher_30cff0_chunk_1,temari_spc_skr1_cipher_30cff0_chunk_10,temari_spc_skr1_cipher_30cff0_chunk_11,temari_spc_skr1_cipher_30cff0_chunk_12,temari_spc_skr1_cipher_30cff0_chunk_13,temari_spc_skr1_cipher_30cff0_chunk_14,temari_spc_skr1_cipher_30cff0_chunk_15,temari_spc_skr1_cipher_30cff0_chunk_16,temari_spc_skr1_cipher_30cff0_chunk_2,temari_spc_skr1_cipher_30cff0_chunk_3,temari_spc_skr1_cipher_30cff0_chunk_4,temari_spc_skr1_cipher_30cff0_chunk_5,temari_spc_skr1_cipher_30cff0_chunk_6,temari_spc_skr1_cipher_30cff0_chunk_7,temari_spc_skr1_cipher_30cff0_chunk_8,temari_spc_skr1_cipher_30cff0_chunk_9,temari_spc_skr1_cipher_30cff0_state};

pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
#[inline]
unsafe fn _OSSwapInt16(mut _data: u16) -> u16 {
    return ((_data as i32) << 8 as i32
        | _data as i32 >> 8 as i32) as u16;
}
#[inline]
unsafe fn _OSSwapInt32(mut _data: u32) -> u32 {
    _data = _data.swap_bytes() as u32;
    return _data;
}
#[inline]
unsafe fn _OSSwapInt64(mut _data: u64) -> u64 {
    return _data.swap_bytes();
}
pub(crate) unsafe fn temari_spc_skr1_cipher_30cff0(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut s: temari_spc_skr1_cipher_30cff0_state = temari_spc_skr1_cipher_30cff0_state {
        p0: ::core::ptr::null_mut::<u64>(),
        p1: 0,
        p2: 0,
        p3: 0,
        p4: 0,
        p5: 0,
        p6: 0,
        result: 0,
        v0: ::core::ptr::null_mut::<u64>(),
        v1: ::core::ptr::null_mut::<u64>(),
        v2: ::core::ptr::null_mut::<u64>(),
        v3: ::core::ptr::null_mut::<u64>(),
        v5: ::core::ptr::null_mut::<u64>(),
        v7: ::core::ptr::null_mut::<u64>(),
        v8: 0,
        v9: ::core::ptr::null_mut::<u64>(),
        v10: 0,
        v11: ::core::ptr::null_mut::<u64>(),
        v13: ::core::ptr::null_mut::<u64>(),
        v15: ::core::ptr::null_mut::<u64>(),
        v16: ::core::ptr::null_mut::<u64>(),
        v17: ::core::ptr::null_mut::<u64>(),
        v18: ::core::ptr::null_mut::<u64>(),
        v19: ::core::ptr::null_mut::<u64>(),
        v20: ::core::ptr::null_mut::<u64>(),
        v21: ::core::ptr::null_mut::<u64>(),
        v22: ::core::ptr::null_mut::<u64>(),
        v23: 0,
        v25: 0,
        v27: 0,
        v45: 0,
        v85: 0,
        v142: 0,
        v151: 0,
        v226: 0,
        v239: 0,
        v289: 0,
        v608: 0,
        v677: 0,
        v1079: 0,
        v1182: 0,
        v1183: 0,
        v1260: 0,
        v1290: 0,
        v1297: 0,
        v1316: 0,
        v1342: 0,
        v1366: 0,
        v1380: 0,
        v1392: 0,
        v1409: 0,
        v1416: 0,
        v1418: 0,
        v1745: 0,
        v1897: 0,
        v2514: 0,
        v2652: 0,
        v2655: 0,
        v2656: 0,
        v2658: 0,
        v2704: 0,
        v2705: 0,
        v2752: 0,
        v2758: 0,
        v2776: 0,
        v2800: 0,
        v2809: 0,
        v2813: 0,
        v2987: 0,
        v3994: 0,
        v3995: 0,
        v4157: 0,
        v4163: 0,
        v4164: 0,
        v4198: 0,
        v4202: 0,
        v4440: 0,
        v4746: 0,
        v5071: 0,
        v5348: 0,
        v5411: 0,
        v5482: 0,
        v5483: 0,
        v5530: 0,
        v5535: 0,
        v5536: 0,
        v5539: 0,
        v5540: 0,
        v5544: 0,
        v5555: 0,
        v5560: 0,
        v5573: 0,
        v5584: 0,
        v5594: 0,
        v5598: 0,
        v5807: 0,
        v5814: 0,
        v6240: 0,
        v6335: 0,
        v6513: 0,
        v6522: 0,
        v6534: 0,
        v6536: 0,
        v6625: 0,
        v6638: 0,
        v6683: 0,
        v6685: 0,
        v6773: 0,
        v6818: 0,
        v6843: 0,
        v6847: 0,
        v6849: 0,
        v6851: 0,
        v6853: 0,
        v6857: 0,
        v6982: 0,
        v6983: 0,
        v6997: 0,
        v7016: 0,
        v7017: 0,
        v7019: 0,
        v7024: 0,
        v7028: 0,
        v7068: 0,
        v7142: 0,
        v7182: 0,
        v7321: 0,
        v7371: 0,
        v7451: 0,
        v7457: 0,
        v7461: 0,
        v7619: 0,
        v7628: 0,
        v7753: 0,
        v7761: 0,
        v7905: 0,
        v7910: 0,
        v7923: 0,
        v8010: 0,
        v8177: 0,
        v8305: 0,
        v8310: 0,
        v8314: 0,
        v8315: 0,
        v8344: 0,
        v8358: 0,
        v8363: 0,
        v8371: 0,
        v8393: 0,
        v8412: 0,
        v8424: 0,
        v8431: 0,
        v8434: 0,
        v8704: 0,
        v8716: 0,
        v8721: 0,
        v9520: 0,
        v9711: 0,
        v9717: 0,
        v9719: 0,
        v9724: 0,
        v9725: 0,
        v9799: 0,
        v9810: 0,
        v9824: 0,
        v9833: 0,
        v9838: 0,
        v10981: 0,
        v11115: 0,
        v11127: 0,
        v11128: 0,
        v11157: 0,
        v11171: 0,
        v11201: 0,
        v11203: 0,
        v12084: 0,
        v12463: 0,
        v12473: 0,
        v12478: 0,
        v12492: 0,
        v12510: 0,
        v12511: 0,
        v12547: 0,
        v12561: 0,
        v12564: 0,
        v12565: 0,
        v13377: 0,
        v13565: 0,
        v13695: 0,
        v13863: 0,
        v13865: 0,
        v13868: 0,
        v13881: 0,
        v13883: 0,
        v13884: 0,
        v13886: 0,
        v13905: 0,
        v13929: 0,
        v14837: 0,
        v14849: 0,
        v14851: 0,
        v14946: 0,
        v15001: 0,
        v15071: 0,
        v15136: 0,
        v15140: 0,
        v15145: 0,
        v15174: 0,
        v15219: 0,
        v15281: 0,
        v15300: 0,
        v15301: 0,
        v15304: 0,
        v15306: 0,
        v15308: 0,
        v15309: 0,
        v15311: 0,
        v16178: 0,
        v16179: 0,
        v16180: 0,
        v16182: 0,
        v16243: 0,
        v16344: 0,
        v16347: 0,
        v16349: 0,
        v16429: 0,
        v16550: 0,
        v16588: 0,
        v16589: 0,
        v16590: 0,
        v16591: 0,
        v16594: 0,
        v16597: 0,
        v16633: 0,
        v16679: 0,
        v16681: 0,
        v16684: 0,
        v17743: 0,
        v17854: 0,
        v17855: 0,
        v17952: 0,
        v17977: 0,
        v17979: 0,
        v18014: 0,
        v18045: 0,
        v18050: 0,
        v18057: 0,
        v18058: 0,
        v18931: 0,
        v19318: 0,
        v19344: 0,
        v19345: 0,
        v19360: 0,
        v19363: 0,
        v19366: 0,
        v19385: 0,
        v19412: 0,
        v19415: 0,
        v19416: 0,
        v20580: 0,
        v20680: 0,
        v20685: 0,
        v20686: 0,
        v20699: 0,
        v20707: 0,
        v20724: 0,
        v20754: 0,
        v20768: 0,
        v20773: 0,
        v20780: 0,
        v21846: 0,
        v21864: 0,
        v21903: 0,
        v22015: 0,
        v22123: 0,
        v22133: 0,
        v22134: 0,
        v22141: 0,
        v22143: 0,
    };
    s.p0 = p0;
    s.p1 = p1;
    s.p2 = p2;
    s.p3 = p3;
    s.p4 = p4;
    s.p5 = p5;
    s.p6 = p6;
    let mut pc: u32 = 0 as u32;
    while pc != 0xffffffff as u32 {
        match pc {
            0 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_0(ctx, &raw mut s);
            }
            1 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_1(ctx, &raw mut s);
            }
            2 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_2(ctx, &raw mut s);
            }
            3 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_3(ctx, &raw mut s);
            }
            4 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_4(ctx, &raw mut s);
            }
            5 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_5(ctx, &raw mut s);
            }
            6 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_6(ctx, &raw mut s);
            }
            7 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_7(ctx, &raw mut s);
            }
            8 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_8(ctx, &raw mut s);
            }
            9 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_9(ctx, &raw mut s);
            }
            10 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_10(ctx, &raw mut s);
            }
            11 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_11(ctx, &raw mut s);
            }
            12 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_12(ctx, &raw mut s);
            }
            13 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_13(ctx, &raw mut s);
            }
            14 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_14(ctx, &raw mut s);
            }
            15 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_15(ctx, &raw mut s);
            }
            16 => {
                pc = temari_spc_skr1_cipher_30cff0_chunk_16(ctx, &raw mut s);
            }
            _ => return 0 as u64,
        }
    }
    return s.result;
}
