#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_spc_key_setup_2f9f1d_chunk_0,temari_spc_key_setup_2f9f1d_chunk_1,temari_spc_key_setup_2f9f1d_chunk_2,temari_spc_key_setup_2f9f1d_chunk_3,temari_spc_key_setup_2f9f1d_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2f9f1d(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut s: temari_spc_key_setup_2f9f1d_state = temari_spc_key_setup_2f9f1d_state {
        p0: ::core::ptr::null_mut::<u64>(),
        p1: 0,
        p2: 0,
        p3: 0,
        p4: 0,
        p5: 0,
        p6: 0,
        result: 0,
        v0: ::core::ptr::null_mut::<u64>(),
        v1: 0,
        v2: ::core::ptr::null_mut::<u64>(),
        v3: 0,
        v4: ::core::ptr::null_mut::<u64>(),
        v6: ::core::ptr::null_mut::<u64>(),
        v7: 0,
        v8: 0,
        v26: 0,
        v72: 0,
        v78: 0,
        v95: 0,
        v171: 0,
        v402: 0,
        v480: 0,
        v490: 0,
        v558: 0,
        v560: 0,
        v566: 0,
        v572: 0,
        v638: 0,
        v643: 0,
        v716: 0,
        v718: 0,
        v809: ::core::ptr::null_mut::<u64>(),
        v810: ::core::ptr::null_mut::<u64>(),
        v811: ::core::ptr::null_mut::<u64>(),
        v812: ::core::ptr::null_mut::<u64>(),
        v813: ::core::ptr::null_mut::<u64>(),
        v814: ::core::ptr::null_mut::<u64>(),
        v815: ::core::ptr::null_mut::<u64>(),
        v816: ::core::ptr::null_mut::<u64>(),
        v817: ::core::ptr::null_mut::<u64>(),
        v818: ::core::ptr::null_mut::<u64>(),
        v819: ::core::ptr::null_mut::<u64>(),
        v820: ::core::ptr::null_mut::<u64>(),
        v821: ::core::ptr::null_mut::<u64>(),
        v957: 0,
        v962: 0,
        v967: 0,
        v972: 0,
        v977: 0,
        v979: 0,
        v984: 0,
        v989: 0,
        v994: 0,
        v1000: 0,
        v1005: 0,
        v1007: 0,
        v1012: 0,
        v1014: 0,
        v1018: 0,
        v1020: 0,
        v1025: 0,
        v1030: 0,
        v1035: 0,
        v1040: 0,
        v1164: 0,
        v1169: 0,
        v1171: 0,
        v1175: 0,
        v1180: 0,
        v1182: 0,
        v1186: 0,
        v1191: 0,
        v1197: 0,
        v1202: 0,
        v1304: 0,
        v1323: 0,
        v1327: 0,
        v1332: 0,
        v1336: 0,
        v1341: 0,
        v1343: 0,
        v1344: 0,
        v1348: 0,
        v1353: 0,
        v1358: 0,
        v1360: 0,
        v1361: 0,
        v1364: 0,
        v1369: 0,
        v1374: 0,
        v1376: 0,
        v1377: 0,
        v1381: 0,
        v1388: 0,
        v1390: 0,
        v1394: 0,
        v1401: 0,
        v1405: 0,
        v1407: 0,
        v1411: 0,
        v1416: 0,
        v1421: 0,
        v1426: 0,
        v1428: 0,
        v1432: 0,
        v1434: 0,
        v1438: 0,
        v1440: 0,
        v1443: 0,
        v1448: 0,
        v1453: 0,
        v1458: 0,
        v1463: 0,
        v1470: 0,
        v1475: 0,
        v1480: 0,
        v1485: 0,
        v1490: 0,
        v1495: 0,
        v1500: 0,
        v1629: 0,
        v1635: 0,
        v1641: 0,
        v1646: 0,
        v1652: 0,
        v1658: 0,
        v1663: 0,
        v1667: 0,
        v1672: 0,
        v1677: 0,
        v1682: 0,
        v1687: 0,
        v1693: 0,
        v1698: 0,
        v1703: 0,
        v1709: 0,
        v1716: 0,
        v1722: 0,
        v1727: 0,
        v1733: 0,
        v1738: 0,
        v1743: 0,
        v1748: 0,
        v1753: 0,
        v1760: 0,
        v1767: 0,
        v1773: 0,
        v1778: 0,
        v1782: 0,
        v1789: 0,
        v1794: 0,
        v1799: 0,
        v1927: 0,
        v1933: 0,
        v1938: 0,
        v1942: 0,
        v1947: 0,
        v1953: 0,
        v1957: 0,
        v1962: 0,
        v1968: 0,
        v1973: 0,
        v1977: 0,
        v1981: 0,
        v1986: 0,
        v1992: 0,
        v1997: 0,
        v2002: 0,
        v2007: 0,
        v2012: 0,
        v2017: 0,
        v2147: 0,
        v2153: 0,
        v2158: 0,
        v2163: 0,
        v2288: 0,
        v2293: 0,
        v2296: 0,
        v2301: 0,
        v2501: 0,
        v2561: 0,
        v2629: 0,
        v2695: 0,
        v2767: 0,
        v2827: 0,
        v2861: 0,
        v2868: 0,
        v3593: 0,
        v4047: 0,
        v4229: 0,
        v4232: 0,
        v4236: 0,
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
                pc = temari_spc_key_setup_2f9f1d_chunk_0(ctx, &raw mut s);
            }
            1 => {
                pc = temari_spc_key_setup_2f9f1d_chunk_1(ctx, &raw mut s);
            }
            2 => {
                pc = temari_spc_key_setup_2f9f1d_chunk_2(ctx, &raw mut s);
            }
            3 => {
                pc = temari_spc_key_setup_2f9f1d_chunk_3(ctx, &raw mut s);
            }
            _ => return 0 as u64,
        }
    }
    return s.result;
}
