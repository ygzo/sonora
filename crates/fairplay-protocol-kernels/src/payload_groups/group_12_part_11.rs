#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_40cd43_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_40cd43_chunk_11(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_40cd43_state,
) -> u32 {
    let mut v15962: u64 = (*s).v15952.wrapping_add((*s).v15961);
    let mut v15963: u64 = v15962 << 2 as u64;
    let mut v15964: u64 = (*s)
        .v15871
        .wrapping_add(16104801731966892020 as u64);
    let mut v15965: u64 = v15964.wrapping_add(v15963);
    temari_payload_write_sized::<8>(ctx, (*s).v13571, v15965);
    let mut v15967: u64 = temari_payload_read_sized::<4>(ctx, v15965);
    let mut v15968: u64 = v15967
        & (4294967040 as u64);
    let mut v15969: u64 = (*s).v15961
        ^ (1208767938463601008 as u64);
    let mut v15970: u64 = (*s).v15961 << 1 as u64;
    let mut v15971: u64 = v15970
        & (7381835038 as u64);
    let mut v15972: u64 = (*s).v15851 << 32 as u64;
    let mut v15973: u64 = (*s).v15851
        & (4294901760 as u64);
    let mut v15974: u64 = v15972 | v15973;
    let mut v15975: u64 = v15974 >> 16 as u64;
    let mut v15976: u64 = (*s).v15828 ^ v15975;
    let mut v15977: u64 = v15967 << 32 as u64;
    let mut v15978: u64 = v15977 | v15968;
    let mut v15979: u64 = v15978 >> 8 as u64;
    let mut v15980: u64 = v15976 ^ v15979;
    let mut v15981: u32 = v15980 as u32;
    let mut v15982: u32 = (*s).v15630 ^ v15981;
    let mut v15983: u32 = v15982 ^ (*s).v15634;
    let mut v15984: u32 = v15983 ^ 2631396441u32;
    let mut v15985: u64 = temari_payload_read_sized::<8>(ctx, (*s).v161);
    let mut v15986: u32 = v15985 as u32;
    let mut v15987: u32 = (v15986 as u64 >> 24 as u64)
        as u32;
    let mut v15988: u32 = v15987 ^ 88u32;
    let mut v15989: u64 = v15988 as u64;
    let mut v15990: u64 = v15969.wrapping_add(v15989);
    let mut v15991: u64 = v15990.wrapping_sub(v15971);
    let mut v15992: u64 = v15991 << 2 as u64;
    let mut v15993: u64 = v15965
        .wrapping_add(13611672319855147584 as u64);
    let mut v15994: u64 = v15993.wrapping_add(v15992);
    temari_payload_write_sized::<8>(ctx, (*s).v13571, v15994);
    let mut v15996: u64 = temari_payload_read_sized::<4>(ctx, v15994);
    let mut v15997: u64 = v15996
        & (4294901760 as u64);
    let mut v15998: u64 = v15996 << 32 as u64;
    let mut v15999: u64 = v15998 | v15997;
    let mut v16000: u64 = v15999 >> 16 as u64;
    let mut v16001: u64 = (*s).v15833 ^ (*s).v15836;
    let mut v16002: u64 = v16001 ^ (*s).v15868;
    let mut v16003: u64 = v16002 ^ (*s).v15869;
    let mut v16004: u64 = v16003 ^ (*s).v15873;
    let mut v16005: u64 = v16004 ^ v16000;
    let mut v16006: u32 = v16005 as u32;
    let mut v16007: u32 = (*s).v15630 ^ v16006;
    let mut v16008: u32 = v16007 ^ 2631396441u32;
    let mut v16009: u64 = v15989
        ^ (631841074230592644 as u64);
    let mut v16010: u32 = v15988 << 1 as u64;
    let mut v16011: u32 = v16010 & 246u32;
    let mut v16012: u64 = v16011 as u64;
    let mut v16013: u64 = v16009.wrapping_sub(v16012);
    let mut v16014: u64 = v16013 << 2 as u64;
    let mut v16015: u64 = v16014
        .wrapping_add(15919379776787181040 as u64);
    let mut v16016: u64 = v16015.wrapping_add(v15994);
    temari_payload_write_sized::<8>(ctx, (*s).v146, v16016);
    let mut v16018: u64 = temari_payload_read_sized::<1>(ctx, (*s).v40);
    let mut v16019: u64 = v16018 & (1 as u64);
    let mut v16020: u8 = ((v16019 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v16021: u64 = temari_payload_read_sized::<4>(ctx, (*s).v967);
    let mut v16022: u32 = v16021 as u32;
    let mut v16023: u32 = if v16020 as i32 != 0 {
        v16022
    } else {
        (*s).v15921
    };
    let mut v16024: u32 = if v16020 as i32 != 0 {
        (*s).v15930
    } else {
        v16022
    };
    let mut v16025: u32 = if v16020 as i32 != 0 {
        (*s).v15901
    } else {
        (*s).v15930
    };
    let mut v16026: u32 = if v16020 as i32 != 0 {
        (*s).v15921
    } else {
        (*s).v15901
    };
    let mut v16027: u32 = if v16020 as i32 != 0 {
        v15984
    } else {
        (*s).v15946
    };
    let mut v16028: u32 = if v16020 as i32 != 0 {
        (*s).v15942
    } else {
        v15984
    };
    let mut v16029: u32 = if v16020 as i32 != 0 {
        (*s).v15946
    } else {
        v16008
    };
    let mut v16030: u64 = temari_payload_read_sized::<8>(ctx, (*s).v55);
    let mut v16031: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8390);
    let mut v16032: u64 = v16030
        .wrapping_add(3 as u64);
    let mut v16033: u64 = v16032.wrapping_add(v16031);
    let mut v16034: u32 = if v16020 as i32 != 0 {
        v16008
    } else {
        (*s).v15942
    };
    let mut v16035: u64 = v16033 & (2 as u64);
    let mut v16036: u8 = ((v16035 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v16037: u32 = if v16036 as i32 != 0 {
        v16025
    } else {
        v16023
    };
    let mut v16038: u32 = if v16036 as i32 != 0 {
        v16023
    } else {
        v16025
    };
    let mut v16039: u32 = if v16036 as i32 != 0 {
        v16024
    } else {
        v16026
    };
    let mut v16040: u32 = if v16036 as i32 != 0 {
        v16026
    } else {
        v16024
    };
    let mut v16041: u32 = if v16036 as i32 != 0 {
        v16027
    } else {
        v16034
    };
    let mut v16042: u32 = if v16036 as i32 != 0 {
        v16034
    } else {
        v16027
    };
    let mut v16043: u32 = if v16036 as i32 != 0 {
        v16029
    } else {
        v16028
    };
    let mut v16044: u64 = v16043 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v161, v16044);
    let mut v16046: u32 = if v16036 as i32 != 0 {
        v16028
    } else {
        v16029
    };
    let mut v16047: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3803);
    let mut v16048: u32 = v16047 as u32;
    let mut v16049: u32 = v16046 ^ v16048;
    let mut v16050: u32 = v16040 ^ v16037;
    let mut v16051: u32 = v16050 ^ v16049;
    let mut v16052: u32 = v16051 ^ 1125382782u32;
    let mut v16053: u32 = v16052.wrapping_mul(1386702331u32);
    let mut v16054: u32 = v16053 ^ 4026216287u32;
    let mut v16055: u32 = v16052.wrapping_mul(2773404662u32);
    let mut v16056: u32 = v16055 & 3757465278u32;
    let mut v16057: u32 = v16056.wrapping_add(v16054);
    let mut v16058: u32 = v16042 ^ v16048;
    let mut v16059: u32 = v16058 ^ 1125382782u32;
    let mut v16060: u32 = v16059.wrapping_mul(1521562634u32);
    let mut v16061: u32 = v16060 & 2118090734u32;
    let mut v16062: u32 = v16039 ^ 1017023666u32;
    let mut v16063: u32 = v16059.wrapping_mul(2908264965u32);
    let mut v16064: u32 = v16063 ^ 3206529015u32;
    let mut v16065: u32 = v16062.wrapping_add(1088438281u32);
    let mut v16066: u32 = v16065.wrapping_add(v16061);
    let mut v16067: u32 = v16066.wrapping_add(v16064);
    let mut v16068: u32 = v16067 ^ 535718889u32;
    let mut v16069: u32 = v16057.wrapping_add(v16068);
    let mut v16070: u32 = v16067 << 1 as u64;
    let mut v16071: u32 = v16070 & 1071437778u32;
    let mut v16072: u32 = v16069.wrapping_add(v16071);
    let mut v16073: u32 = v16072 << 1 as u64;
    let mut v16074: u32 = v16073.wrapping_add(3761031536u32);
    let mut v16075: u32 = v16074 & 2803619782u32;
    let mut v16076: u32 = v16072.wrapping_sub(v16075);
    let mut v16077: u32 = v16076.wrapping_add(1134842011u32);
    let mut v16078: u32 = v16077 ^ v16041;
    let mut v16079: u32 = v16078 ^ v16038;
    let mut v16080: u32 = v16037 ^ v16043;
    let mut v16081: u32 = v16080 ^ v16079;
    let mut v16082: u32 = v16079 ^ v16048;
    let mut v16083: u64 = v16047 << 32 as u64;
    let mut v16084: u64 = (v16083 as i64 >> 32 as u64)
        as u64;
    let mut v16085: u64 = v16084
        ^ (18446744073424178687 as u64);
    let mut v16086: u64 = v16085
        .wrapping_mul(2840652989 as u64);
    let mut v16087: u64 = v16086
        ^ (1704984299 as u64);
    let mut v16088: u64 = v16085
        .wrapping_mul(1386338682 as u64);
    let mut v16089: u64 = v16088
        & (3409968598 as u64);
    let mut v16090: u64 = v16089.wrapping_add(v16087);
    let mut v16091: u32 = v16051 ^ 2565115367u32;
    let mut v16092: u32 = v16090 as u32;
    let mut v16093: u32 = v16091.wrapping_add(2589982997u32);
    let mut v16094: u32 = v16093.wrapping_add(v16092);
    let mut v16095: u32 = v16094 ^ 4158384185u32;
    let mut v16096: u32 = v16094 << 1 as u64;
    let mut v16097: u32 = v16096 & 4021801074u32;
    let mut v16098: u32 = v16097.wrapping_add(v16095);
    let mut v16099: u64 = temari_payload_read_sized::<4>(ctx, (*s).v161);
    let mut v16100: u32 = v16099 as u32;
    let mut v16101: u32 = v16082 ^ v16100;
    let mut v16102: u32 = v16101 ^ 2179918510u32;
    let mut v16103: u32 = v16102.wrapping_mul(761144966u32);
    let mut v16104: u32 = v16103 & 1545584632u32;
    let mut v16105: u32 = v16098.wrapping_add(v16104);
    let mut v16106: u32 = v16102.wrapping_mul(1454314307u32);
    let mut v16107: u32 = v16106 ^ 2920275964u32;
    let mut v16108: u32 = v16105.wrapping_add(v16107);
    let mut v16109: u32 = v16108 << 1 as u64;
    let mut v16110: u32 = v16109.wrapping_add(3022548886u32);
    let mut v16111: u32 = v16110 & 3347808402u32;
    let mut v16112: u32 = v16108.wrapping_sub(v16111);
    let mut v16113: u32 = v16077 ^ v16046;
    let mut v16114: u32 = v16113 ^ v16081;
    let mut v16115: u32 = v16041 ^ v16048;
    let mut v16116: u32 = v16115 ^ v16114;
    let mut v16117: u32 = v16116 ^ 4009594367u32;
    let mut v16118: u32 = v16117.wrapping_mul(3954465139u32);
    let mut v16119: u32 = v16118 ^ 2679046143u32;
    let mut v16120: u32 = v16117.wrapping_mul(392737510u32);
    let mut v16121: u32 = v16120 & 1063124990u32;
    let mut v16122: u32 = v16112.wrapping_add(3185178644u32);
    let mut v16123: u32 = v16122 ^ v16058;
    let mut v16124: u32 = v16123 ^ v16081;
    let mut v16125: u32 = v16124 ^ 2829887053u32;
    let mut v16126: u32 = v16125.wrapping_add(1615921153u32);
    let mut v16127: u32 = v16126.wrapping_add(v16119);
    let mut v16128: u32 = v16127.wrapping_add(v16121);
    let mut v16129: u32 = v16085 as u32;
    let mut v16130: u32 = v16129.wrapping_mul(340502157u32);
    let mut v16131: u32 = v16130 ^ 3317677565u32;
    let mut v16132: u32 = v16129.wrapping_mul(681004314u32);
    let mut v16133: u32 = v16132 & 2340387834u32;
    let mut v16134: u32 = v16133.wrapping_add(v16131);
    let mut v16135: u32 = v16128 ^ 2684354525u32;
    let mut v16136: u32 = v16134.wrapping_add(v16135);
    let mut v16137: u32 = v16128 << 1 as u64;
    let mut v16138: u32 = v16137 & 1073741754u32;
    let mut v16139: u32 = v16136.wrapping_add(v16138);
    let mut v16140: u32 = v16139 << 1 as u64;
    let mut v16141: u32 = v16140.wrapping_add(880837708u32);
    let mut v16142: u32 = v16141 & 868634256u32;
    let mut v16143: u32 = v16139.wrapping_sub(v16142);
    let mut v16144: u32 = v16143.wrapping_add(3022219630u32);
    let mut v16145: u32 = v16144 ^ 1705106056u32;
    let mut v16146: u64 = temari_payload_read_sized::<4>(ctx, (*s).v224);
    let mut v16147: u32 = v16146 as u32;
    let mut v16148: u32 = v16145 & v16147;
    let mut v16149: u32 = v16148 << 1 as u64;
    let mut v16150: u32 = v16149 & 3649974046u32;
    let mut v16151: u32 = v16148.wrapping_add(1824987023u32);
    let mut v16152: u32 = v16151.wrapping_sub(v16150);
    let mut v16153: u32 = (v16152 as u64 >> 1 as u64)
        as u32;
    let mut v16154: u32 = v16144 ^ v16153;
    let mut v16155: u32 = v16154 ^ 1405243727u32;
    let mut v16156: u64 = temari_payload_read_sized::<4>(ctx, (*s).v235);
    let mut v16157: u32 = v16156 as u32;
    let mut v16158: u32 = v16155 & v16157;
    let mut v16159: u32 = v16158 << 1 as u64;
    let mut v16160: u32 = v16159 & 1388766488u32;
    let mut v16161: u32 = v16158.wrapping_add(694383244u32);
    let mut v16162: u32 = v16161.wrapping_sub(v16160);
    let mut v16163: u32 = v16162 ^ 694383244u32;
    let mut v16164: u64 = v16163 as u64;
    let mut v16165: u64 = temari_payload_read_sized::<8>(ctx, (*s).v111);
    let mut v16166: u64 = v16165 & (31 as u64);
    let mut v16167: u64 = v16164 >> v16166;
    let mut v16168: u64 = temari_payload_read_sized::<4>(ctx, (*s).v117);
    let mut v16169: u32 = v16168 as u32;
    let mut v16170: u32 = v16155 & v16169;
    let mut v16171: u32 = v16170 << 1 as u64;
    let mut v16172: u32 = v16171 & 30553298u32;
    let mut v16173: u32 = v16170.wrapping_add(15276649u32);
    let mut v16174: u32 = v16173.wrapping_sub(v16172);
    let mut v16175: u32 = v16174 ^ 15276649u32;
    let mut v16176: u64 = v16175 as u64;
    let mut v16177: u64 = temari_payload_read_sized::<4>(ctx, (*s).v127);
    let mut v16178: u64 = v16177 & (31 as u64);
    let mut v16179: u64 = v16176 << v16178;
    let mut v16180: u32 = v16114 ^ v16100;
    let mut v16181: u64 = v16085
        .wrapping_mul(1751077943 as u64);
    let mut v16182: u64 = v16181
        ^ (1893072635 as u64);
    let mut v16183: u64 = v16085
        .wrapping_mul(3502155886 as u64);
    let mut v16184: u64 = v16183
        & (3786145270 as u64);
    let mut v16185: u64 = v16184.wrapping_add(v16182);
    let mut v16186: u32 = v16082 ^ 4160219830u32;
    let mut v16187: u32 = v16185 as u32;
    let mut v16188: u32 = v16187.wrapping_add(2401894661u32);
    let mut v16189: u32 = v16188.wrapping_add(v16186);
    let mut v16190: u32 = v16078 ^ 630516731u32;
    let mut v16191: u32 = v16190.wrapping_mul(2543889353u32);
    let mut v16192: u32 = v16191 ^ 4292344421u32;
    let mut v16193: u32 = v16190.wrapping_mul(792811410u32);
    let mut v16194: u32 = v16193 & 4289721546u32;
    let mut v16195: u32 = v16194.wrapping_add(v16192);
    let mut v16196: u32 = v16189 ^ 3213390838u32;
    let mut v16197: u32 = v16195.wrapping_add(v16196);
    let mut v16198: u32 = v16189 << 1 as u64;
    let mut v16199: u32 = v16198 & 2131814380u32;
    let mut v16200: u32 = v16197.wrapping_add(v16199);
    let mut v16201: u32 = v16200 << 1 as u64;
    let mut v16202: u32 = v16201.wrapping_add(20915018u32);
    let mut v16203: u32 = v16202 & 569150512u32;
    let mut v16204: u32 = v16200.wrapping_add(1368774589u32);
    let mut v16205: u32 = v16204.wrapping_sub(v16203);
    let mut v16206: u32 = v16058 ^ v16205;
    let mut v16207: u32 = v16206 ^ v16122;
    let mut v16208: u32 = v16180 ^ v16207;
    let mut v16209: u32 = v16208 ^ 1612005747u32;
    let mut v16210: u64 = temari_payload_read_sized::<4>(ctx, (*s).v90);
    let mut v16211: u32 = v16210 as u32;
    let mut v16212: u32 = v16209 & v16211;
    let mut v16213: u32 = v16212 << 1 as u64;
    let mut v16214: u32 = v16213 & 1335215876u32;
    let mut v16215: u32 = v16212.wrapping_add(667607938u32);
    let mut v16216: u32 = v16215.wrapping_sub(v16214);
    let mut v16217: u32 = (v16216 as u64 >> 1 as u64)
        as u32;
    let mut v16218: u32 = v16208 ^ v16217;
    let mut v16219: u32 = v16218 ^ 1945120946u32;
    let mut v16220: u64 = temari_payload_read_sized::<4>(ctx, (*s).v270);
    let mut v16221: u32 = v16220 as u32;
    let mut v16222: u32 = v16219 & v16221;
    let mut v16223: u32 = v16222 << 1 as u64;
    let mut v16224: u32 = v16223 & 1508524940u32;
    let mut v16225: u32 = v16222.wrapping_add(754262470u32);
    let mut v16226: u32 = v16225.wrapping_sub(v16224);
    let mut v16227: u32 = v16226 ^ 754262470u32;
    let mut v16228: u64 = v16227 as u64;
    let mut v16229: u64 = temari_payload_read_sized::<8>(ctx, (*s).v280);
    let mut v16230: u64 = v16229 & (31 as u64);
    let mut v16231: u64 = v16228 << v16230;
    let mut v16232: u64 = temari_payload_read_sized::<8>(ctx, (*s).v101);
    let mut v16233: u32 = v16232 as u32;
    let mut v16234: u32 = v16219 & v16233;
    let mut v16235: u32 = v16234 << 1 as u64;
    let mut v16236: u32 = v16235 & 891505172u32;
    let mut v16237: u32 = v16234.wrapping_add(445752586u32);
    let mut v16238: u32 = v16237.wrapping_sub(v16236);
    let mut v16239: u32 = v16238 ^ 445752586u32;
    let mut v16240: u64 = v16239 as u64;
    let mut v16241: u64 = temari_payload_read_sized::<4>(ctx, (*s).v245);
    let mut v16242: u64 = v16241 & (31 as u64);
    let mut v16243: u64 = v16240 >> v16242;
    let mut v16244: u32 = v16049 ^ 1125382782u32;
    let mut v16245: u32 = v16244.wrapping_mul(2738022475u32);
    let mut v16246: u32 = v16245 ^ 2126487478u32;
    let mut v16247: u32 = v16244.wrapping_mul(1181077654u32);
    let mut v16248: u32 = v16247 & 4252974956u32;
    let mut v16249: u32 = v16207 ^ 3956738998u32;
    let mut v16250: u32 = v16246.wrapping_add(2168479818u32);
    let mut v16251: u32 = v16250.wrapping_add(v16248);
    let mut v16252: u32 = v16251.wrapping_add(v16249);
    let mut v16253: u32 = v16252 ^ 1033811823u32;
    let mut v16254: u32 = v16252 << 1 as u64;
    let mut v16255: u32 = v16254 & 2067623646u32;
    let mut v16256: u32 = v16255.wrapping_add(v16253);
    let mut v16257: u32 = v16144 ^ 3256111313u32;
    let mut v16258: u32 = v16257.wrapping_mul(3113889642u32);
    let mut v16259: u32 = v16258 & 4227493116u32;
    let mut v16260: u32 = v16256.wrapping_add(v16259);
    let mut v16261: u32 = v16257.wrapping_mul(1556944821u32);
    let mut v16262: u32 = v16261 ^ 4261230206u32;
    let mut v16263: u32 = v16260.wrapping_add(v16262);
    let mut v16264: u32 = v16263 << 1 as u64;
    let mut v16265: u32 = v16264.wrapping_add(2294817830u32);
    let mut v16266: u32 = v16265 & 3288330250u32;
    let mut v16267: u32 = v16263.wrapping_sub(v16266);
    let mut v16268: u32 = v16267.wrapping_add(644090392u32);
    let mut v16269: u32 = v16268 ^ 4146797996u32;
    let mut v16270: u32 = v16269 & v16211;
    let mut v16271: u32 = v16270 << 1 as u64;
    let mut v16272: u32 = v16271 & 2959365006u32;
    let mut v16273: u32 = v16270.wrapping_add(1479682503u32);
    let mut v16274: u32 = v16273.wrapping_sub(v16272);
    let mut v16275: u32 = (v16274 as u64 >> 1 as u64)
        as u32;
    let mut v16276: u32 = v16268 ^ v16275;
    let mut v16277: u32 = v16276 ^ 3677489487u32;
    let mut v16278: u32 = v16277 & v16233;
    let mut v16279: u64 = temari_payload_read_sized::<4>(ctx, (*s).v117);
    let mut v16280: u32 = v16279 as u32;
    let mut v16281: u32 = v16277 & v16280;
    let mut v16282: u32 = v16281 << 1 as u64;
    let mut v16283: u32 = v16282 & 2250225278u32;
    let mut v16284: u32 = v16281.wrapping_add(1125112639u32);
    let mut v16285: u32 = v16284.wrapping_sub(v16283);
    let mut v16286: u32 = v16285 ^ 1125112639u32;
    let mut v16287: u64 = v16286 as u64;
    let mut v16288: u64 = v16287 << v16230;
    let mut v16289: u32 = v16278 << 1 as u64;
    let mut v16290: u32 = v16289 & 407926174u32;
    let mut v16291: u32 = v16278.wrapping_add(203963087u32);
    let mut v16292: u32 = v16291.wrapping_sub(v16290);
    let mut v16293: u32 = v16292 ^ 203963087u32;
    let mut v16294: u64 = v16293 as u64;
    let mut v16295: u64 = temari_payload_read_sized::<8>(ctx, (*s).v111);
    let mut v16296: u64 = v16295 & (31 as u64);
    let mut v16297: u64 = v16294 >> v16296;
    let mut v16298: u64 = v16167
        ^ (4022329335 as u64);
    let mut v16299: u64 = v16179
        ^ (1048575861 as u64);
    let mut v16300: u64 = v16299.wrapping_add(v16298);
    let mut v16301: u64 = v16179 << 1 as u64;
    let mut v16302: u64 = v16301
        & (2097151722 as u64);
    let mut v16303: u64 = v16300.wrapping_add(v16302);
    let mut v16304: u64 = v16167 << 1 as u64;
    let mut v16305: u64 = v16304
        & (3749691374 as u64);
    let mut v16306: u64 = v16303.wrapping_add(v16305);
    let mut v16307: u32 = v16306 as u32;
    let mut v16308: u32 = v16307 << 1 as u64;
    let mut v16309: u32 = v16308.wrapping_add(595607848u32);
    let mut v16310: u32 = v16309 & 1267013432u32;
    let mut v16311: u32 = v16307.wrapping_sub(v16310);
    let mut v16312: u32 = v16311.wrapping_add(4152536112u32);
    let mut v16313: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3434);
    let mut v16314: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3800);
    let mut v16315: u32 = v16314 as u32;
    let mut v16316: u64 = v16314 ^ v16313;
    let mut v16317: u32 = v16316 as u32;
    let mut v16318: u32 = v16312 ^ v16317;
    let mut v16319: u64 = v16318 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v3803, v16319);
    temari_payload_write_sized::<8>(ctx, (*s).v90, v16319);
    let mut v16322: u32 = v16318 & 255u32;
    let mut v16323: u64 = v16322 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v101, v16323);
    let mut v16325: u32 = (v16318 as u64 >> 8 as u64)
        as u32;
    let mut v16326: u32 = v16325 & 255u32;
    let mut v16327: u64 = v16326 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v280, v16327);
    let mut v16329: u32 = v16122 ^ 2127811323u32;
    let mut v16330: u64 = temari_payload_read_sized::<4>(ctx, (*s).v224);
    let mut v16331: u32 = v16330 as u32;
    let mut v16332: u32 = v16329 & v16331;
    let mut v16333: u32 = v16332 << 1 as u64;
    let mut v16334: u32 = v16333 & 1773684072u32;
    let mut v16335: u32 = v16332.wrapping_add(886842036u32);
    let mut v16336: u32 = v16335.wrapping_sub(v16334);
    let mut v16337: u32 = (v16336 as u64 >> 1 as u64)
        as u32;
    let mut v16338: u32 = v16122 ^ v16337;
    let mut v16339: u32 = v16338 ^ 1690157985u32;
    let mut v16340: u64 = temari_payload_read_sized::<8>(ctx, (*s).v235);
    let mut v16341: u32 = v16340 as u32;
    let mut v16342: u32 = v16339 & v16341;
    let mut v16343: u64 = temari_payload_read_sized::<4>(ctx, (*s).v270);
    let mut v16344: u32 = v16343 as u32;
    let mut v16345: u32 = v16339 & v16344;
    let mut v16346: u32 = v16345 << 1 as u64;
    let mut v16347: u32 = v16346 & 1609718998u32;
    let mut v16348: u32 = v16345.wrapping_add(804859499u32);
    let mut v16349: u32 = v16348.wrapping_sub(v16347);
    let mut v16350: u32 = v16349 ^ 804859499u32;
    let mut v16351: u64 = v16350 as u64;
    let mut v16352: u64 = temari_payload_read_sized::<4>(ctx, (*s).v127);
    let mut v16353: u64 = v16352 & (31 as u64);
    let mut v16354: u64 = v16351 << v16353;
    let mut v16355: u32 = v16342 << 1 as u64;
    let mut v16356: u32 = v16355 & 4125134970u32;
    let mut v16357: u32 = v16342.wrapping_add(2062567485u32);
    let mut v16358: u32 = v16357.wrapping_sub(v16356);
    let mut v16359: u32 = v16358 ^ 2062567485u32;
    let mut v16360: u64 = v16359 as u64;
    let mut v16361: u64 = temari_payload_read_sized::<4>(ctx, (*s).v245);
    let mut v16362: u64 = v16361 & (31 as u64);
    let mut v16363: u64 = v16360 >> v16362;
    let mut v16364: u64 = v16231 << 1 as u64;
    let mut v16365: u64 = v16364
        & (3959910120 as u64);
    let mut v16366: u64 = v16231
        .wrapping_add(1979955060 as u64);
    let mut v16367: u64 = v16366.wrapping_sub(v16365);
    let mut v16368: u64 = v16243 << 1 as u64;
    let mut v16369: u64 = v16368
        & (3051974386 as u64);
    let mut v16370: u64 = v16243
        .wrapping_add(1525987193 as u64);
    let mut v16371: u64 = v16370.wrapping_sub(v16369);
    let mut v16372: u64 = v16371
        ^ (1525987193 as u64);
    let mut v16373: u64 = v16367
        ^ (1979955060 as u64);
    let mut v16374: u64 = v16373 | v16372;
    let mut v16375: u64 = v16374 << 1 as u64;
    let mut v16376: u64 = v16375
        & (4244679258 as u64);
    let mut v16377: u64 = v16374.wrapping_sub(v16376);
    let mut v16378: u32 = v16377 as u32;
    let mut v16379: u32 = v16378.wrapping_add(2122339629u32);
    let mut v16380: u64 = v16288
        ^ (2042419703 as u64);
    let mut v16381: u64 = v16297
        ^ (4074471378 as u64);
    let mut v16382: u64 = v16381.wrapping_add(v16380);
    let mut v16383: u64 = v16288 << 1 as u64;
    let mut v16384: u64 = v16383
        & (4084839406 as u64);
    let mut v16385: u64 = v16382.wrapping_add(v16384);
    let mut v16386: u64 = v16297 << 1 as u64;
    let mut v16387: u64 = v16386
        & (3853975460 as u64);
    let mut v16388: u64 = v16385.wrapping_add(v16387);
    let mut v16389: u32 = v16388 as u32;
    let mut v16390: u32 = v16389 << 1 as u64;
    let mut v16391: u32 = v16390.wrapping_add(651119726u32);
    let mut v16392: u32 = v16391 & 2905630570u32;
    let mut v16393: u32 = v16389.wrapping_sub(v16392);
    let mut v16394: u32 = v16379 ^ v16315;
    let mut v16395: u32 = v16394 ^ v16312;
    let mut v16396: u32 = v16393.wrapping_add(3925858796u32);
    let mut v16397: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3394);
    let mut v16398: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3862);
    let mut v16399: u64 = v16398 ^ v16397;
    let mut v16400: u32 = v16399 as u32;
    let mut v16401: u32 = v16395 ^ v16400;
    let mut v16402: u32 = v16401 ^ v16396;
    let mut v16403: u64 = v16402 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v161, v16403);
    let mut v16405: u32 = v16402 & 255u32;
    let mut v16406: u64 = v16405 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v245, v16406);
    let mut v16408: u32 = (v16402 as u64 >> 8 as u64)
        as u32;
    let mut v16409: u32 = v16408 & 255u32;
    let mut v16410: u64 = v16409 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v111, v16410);
    let mut v16412: u64 = v16354
        ^ (503309311 as u64);
    let mut v16413: u64 = v16363
        ^ (2613371479 as u64);
    let mut v16414: u64 = v16413.wrapping_add(v16412);
    let mut v16415: u64 = v16354 << 1 as u64;
    let mut v16416: u64 = v16415
        & (1006618622 as u64);
    let mut v16417: u64 = v16414.wrapping_add(v16416);
    let mut v16418: u64 = v16363 << 1 as u64;
    let mut v16419: u64 = v16418
        & (931775662 as u64);
    let mut v16420: u64 = v16417.wrapping_add(v16419);
    let mut v16421: u32 = v16420 as u32;
    let mut v16422: u32 = v16421 << 1 as u64;
    let mut v16423: u32 = v16422.wrapping_add(2356573012u32);
    let mut v16424: u32 = v16423 & 2496263098u32;
    let mut v16425: u32 = v16421.wrapping_sub(v16424);
    let mut v16426: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3402);
    let mut v16427: u64 = temari_payload_read_sized::<4>(ctx, (*s).v48);
    let mut v16428: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3410);
    let mut v16429: u64 = v16426 ^ v16428;
    let mut v16430: u64 = v16429 ^ v16314;
    let mut v16431: u64 = v16430 ^ v16427;
    let mut v16432: u32 = v16431 as u32;
    let mut v16433: u32 = v16425.wrapping_add(2426418055u32);
    let mut v16434: u32 = v16433 ^ v16432;
    let mut v16435: u32 = v16434 ^ v16379;
    let mut v16436: u32 = v16435 ^ v16396;
    let mut v16437: u32 = v16436 & 255u32;
    let mut v16438: u32 = v16436 << 1 as u64;
    let mut v16439: u64 = v16438 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v235, v16439);
    let mut v16441: u32 = (v16436 as u64 >> 8 as u64)
        as u32;
    let mut v16442: u32 = v16441 & 255u32;
    let mut v16443: u64 = v16442 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v270, v16443);
    let mut v16445: u64 = temari_payload_read_sized::<8>(ctx, (*s).v146);
    temari_payload_write_sized::<8>(ctx, (*s).v13571, v16445);
    let mut v16447: u32 = (v16402 as u64 >> 24 as u64)
        as u32;
    let mut v16448: u32 = v16447 ^ 73u32;
    let mut v16449: u64 = v16448 as u64;
    let mut v16450: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5996);
    let mut v16451: u64 = v16449 << 2 as u64;
    let mut v16452: u64 = v16451.wrapping_add(v16450);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16452);
    let mut v16454: u64 = temari_payload_read_sized::<4>(ctx, v16452);
    let mut v16455: u32 = v16454 as u32;
    let mut v16456: u64 = v16449
        ^ (2307039277933035528 as u64);
    let mut v16457: u32 = v16448 << 1 as u64;
    let mut v16458: u32 = v16457 & 494u32;
    let mut v16459: u64 = v16458 as u64;
    let mut v16460: u32 = (v16436 as u64 >> 16 as u64)
        as u32;
    let mut v16461: u32 = v16460 & 255u32;
    let mut v16462: u32 = v16461 ^ 18u32;
    let mut v16463: u32 = v16462 << 1 as u64;
    let mut v16464: u32 = v16463 & 114u32;
    let mut v16465: u32 = v16462.wrapping_add(294231865u32);
    let mut v16466: u32 = v16465.wrapping_sub(v16464);
    let mut v16467: u32 = v16466 ^ 76056189u32;
    let mut v16468: u32 = v16467 << 1 as u64;
    let mut v16469: u32 = v16468 & 134385732u32;
    let mut v16470: u32 = v16467.wrapping_add(1824081954u32);
    let mut v16471: u32 = v16470.wrapping_sub(v16469);
    let mut v16472: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v16455 as u64
    } else {
        (v16455 as u64)
            << (8 as u64 & 31 as u64)
            | v16455 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16473: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3426);
    let mut v16474: u32 = v16473 as u32;
    let mut v16475: u32 = v16472 ^ v16474;
    let mut v16476: u32 = v16471 ^ 2042122528u32;
    let mut v16477: u64 = v16476 as u64;
    let mut v16478: u64 = v16456.wrapping_add(v16449);
    let mut v16479: u64 = v16478.wrapping_sub(v16459);
    let mut v16480: u64 = v16479.wrapping_add(v16477);
    let mut v16481: u64 = v16480 << 2 as u64;
    let mut v16482: u64 = v16450
        .wrapping_add(9218586961977409504 as u64);
    let mut v16483: u64 = v16482.wrapping_add(v16481);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16483);
    let mut v16485: u64 = temari_payload_read_sized::<4>(ctx, v16483);
    let mut v16486: u32 = v16485 as u32;
    let mut v16487: u32 = v16475 ^ v16486;
    let mut v16488: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3418);
    let mut v16489: u64 = v16488 ^ v16427;
    let mut v16490: u32 = v16489 as u32;
    let mut v16491: u32 = v16433 ^ v16490;
    let mut v16492: u32 = v16491 ^ v16395;
    let mut v16493: u32 = (v16492 as u64 >> 8 as u64)
        as u32;
    let mut v16494: u32 = v16493 & 255u32;
    let mut v16495: u32 = v16494 ^ 11u32;
    let mut v16496: u32 = v16495 << 1 as u64;
    let mut v16497: u32 = v16496 & 14u32;
    let mut v16498: u32 = v16495.wrapping_add(671020807u32);
    let mut v16499: u32 = v16498.wrapping_sub(v16497);
    let mut v16500: u64 = v16477
        ^ (2461300817525754946 as u64);
    let mut v16501: u32 = v16476 << 1 as u64;
    let mut v16502: u32 = v16501 & 469723002u32;
    let mut v16503: u64 = v16502 as u64;
    let mut v16504: u32 = v16499 ^ 381677344u32;
    let mut v16505: u32 = v16504 << 1 as u64;
    let mut v16506: u32 = v16505 & 578957844u32;
    let mut v16507: u32 = v16504.wrapping_add(501209354u32);
    let mut v16508: u32 = v16507.wrapping_sub(v16506);
    let mut v16509: u32 = v16508 ^ 748601666u32;
    let mut v16510: u64 = v16509 as u64;
    let mut v16511: u64 = v16500.wrapping_add(v16510);
    let mut v16512: u64 = v16511.wrapping_sub(v16503);
    let mut v16513: u64 = v16512 << 2 as u64;
    let mut v16514: u64 = v16483
        .wrapping_add(8601540803606531832 as u64);
    let mut v16515: u64 = v16514.wrapping_add(v16513);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16515);
    let mut v16517: u64 = temari_payload_read_sized::<4>(ctx, v16515);
    let mut v16518: u32 = v16517 as u32;
    let mut v16519: u64 = v16510
        ^ (4531368280227841 as u64);
    let mut v16520: u64 = v16510 << 1 as u64;
    let mut v16521: u64 = v16520
        & (916389884 as u64);
    let mut v16522: u64 = temari_payload_read_sized::<8>(ctx, (*s).v101);
    let mut v16523: u32 = v16522 as u32;
    let mut v16524: u32 = v16523 ^ 109u32;
    let mut v16525: u32 = v16524 << 1 as u64;
    let mut v16526: u32 = v16525 & 222u32;
    let mut v16527: u32 = v16524.wrapping_add(1045497455u32);
    let mut v16528: u32 = v16527.wrapping_sub(v16526);
    let mut v16529: u32 = v16528 ^ 1314071556u32;
    let mut v16530: u32 = v16529 << 1 as u64;
    let mut v16531: u32 = v16530 & 279662u32;
    let mut v16532: u32 = v16529.wrapping_add(7545399u32);
    let mut v16533: u32 = v16532.wrapping_sub(v16531);
    let mut v16534: u32 = v16533 ^ 1886453815u32;
    let mut v16535: u64 = v16534 as u64;
    let mut v16536: u64 = v16519.wrapping_add(v16535);
    let mut v16537: u64 = v16536.wrapping_sub(v16521);
    let mut v16538: u64 = v16537 << 2 as u64;
    let mut v16539: u64 = v16535
        ^ (2464140248020422657 as u64);
    let mut v16540: u64 = v16535 << 1 as u64;
    let mut v16541: u64 = v16540
        & (8589926396 as u64);
    let mut v16542: u64 = v16539.wrapping_sub(v16541);
    let mut v16543: u32 = (v16436 as u64 >> 24 as u64)
        as u32;
    let mut v16544: u64 = v16538
        .wrapping_add(18428618600588640252 as u64);
    let mut v16545: u64 = v16544.wrapping_add(v16515);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16545);
    let mut v16547: u32 = v16543 ^ 94u32;
    let mut v16548: u64 = v16547 as u64;
    let mut v16549: u64 = v16542.wrapping_add(v16548);
    let mut v16550: u64 = v16549 << 2 as u64;
    let mut v16551: u64 = temari_payload_read_sized::<8>(ctx, (*s).v280);
    let mut v16552: u64 = v16551
        & (4294967295 as u64);
    let mut v16553: u64 = v16552 ^ (132 as u64);
    let mut v16554: u64 = v16553 << 1 as u64;
    let mut v16555: u64 = v16554 & (120 as u64);
    let mut v16556: u64 = v16553.wrapping_sub(v16555);
    let mut v16557: u32 = v16556 as u32;
    let mut v16558: u32 = v16557.wrapping_add(412616508u32);
    let mut v16559: u64 = v16550
        .wrapping_add(8590183081627860988 as u64);
    let mut v16560: u64 = v16559.wrapping_add(v16545);
    let mut v16561: u64 = temari_payload_read_sized::<4>(ctx, v16545);
    let mut v16562: u64 = v16561
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v146, v16562);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16560);
    let mut v16565: u64 = temari_payload_read_sized::<4>(ctx, v16560);
    let mut v16566: u32 = v16565 as u32;
    let mut v16567: u64 = v16548
        ^ (288302407170917721 as u64);
    let mut v16568: u32 = v16547 << 1 as u64;
    let mut v16569: u32 = v16568 & 332u32;
    let mut v16570: u64 = v16569 as u64;
    let mut v16571: u32 = (v16492 as u64 >> 16 as u64)
        as u32;
    let mut v16572: u32 = v16571 & 255u32;
    let mut v16573: u32 = v16572 ^ 179u32;
    let mut v16574: u32 = v16573 << 1 as u64;
    let mut v16575: u32 = v16574 & 120u32;
    let mut v16576: u32 = v16573.wrapping_add(1768950076u32);
    let mut v16577: u32 = v16576.wrapping_sub(v16575);
    let mut v16578: u32 = v16577 ^ 762995004u32;
    let mut v16579: u32 = v16578 << 1 as u64;
    let mut v16580: u32 = v16579 & 135564044u32;
    let mut v16581: u32 = v16578.wrapping_add(617567622u32);
    let mut v16582: u32 = v16581.wrapping_sub(v16580);
    let mut v16583: u32 = v16582 ^ 1623539151u32;
    let mut v16584: u64 = v16583 as u64;
    let mut v16585: u64 = v16567.wrapping_add(v16584);
    let mut v16586: u64 = v16585.wrapping_sub(v16570);
    let mut v16587: u64 = v16586 << 2 as u64;
    let mut v16588: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v16566 as u64
    } else {
        (v16566 as u64)
            << (8 as u64 & 31 as u64)
            | v16566 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16589: u64 = v16587
        .wrapping_add(17293534445025880732 as u64);
    let mut v16590: u64 = v16589.wrapping_add(v16560);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16590);
    let mut v16592: u64 = temari_payload_read_sized::<4>(ctx, v16590);
    let mut v16593: u32 = v16592 as u32;
    let mut v16594: u32 = v16588 ^ v16593;
    let mut v16595: u64 = v16584
        ^ (316726298458337 as u64);
    let mut v16596: u32 = v16583 << 1 as u64;
    let mut v16597: u32 = v16596 & 1392152124u32;
    let mut v16598: u64 = v16597 as u64;
    let mut v16599: u32 = v16558 ^ 1285097260u32;
    let mut v16600: u32 = v16599 << 1 as u64;
    let mut v16601: u32 = v16600 & 2281957200u32;
    let mut v16602: u32 = v16599.wrapping_add(1830941608u32);
    let mut v16603: u32 = v16602.wrapping_sub(v16601);
    let mut v16604: u32 = v16603 ^ 958460672u32;
    let mut v16605: u64 = v16604 as u64;
    let mut v16606: u64 = v16595.wrapping_add(v16605);
    let mut v16607: u64 = v16606.wrapping_sub(v16598);
    let mut v16608: u64 = v16607 << 2 as u64;
    let mut v16609: u64 = v16608
        .wrapping_add(18445477168515718268 as u64);
    let mut v16610: u64 = v16609.wrapping_add(v16590);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16610);
    let mut v16612: u64 = temari_payload_read_sized::<4>(ctx, v16610);
    let mut v16613: u32 = v16612 as u32;
    let mut v16614: u64 = temari_payload_read_sized::<8>(ctx, (*s).v245);
    let mut v16615: u32 = v16614 as u32;
    let mut v16616: u32 = v16615 ^ 117u32;
    let mut v16617: u32 = v16616 << 1 as u64;
    let mut v16618: u32 = v16617 & 382u32;
    let mut v16619: u32 = v16616.wrapping_add(1206834623u32);
    let mut v16620: u32 = v16619.wrapping_sub(v16618);
    let mut v16621: u32 = v16620 ^ 535818559u32;
    let mut v16622: u32 = v16621 << 1 as u64;
    let mut v16623: u32 = v16622 & 2952938506u32;
    let mut v16624: u32 = v16621.wrapping_add(1505047045u32);
    let mut v16625: u32 = v16624.wrapping_sub(v16623);
    let mut v16626: u64 = v16605
        ^ (324294452988592128 as u64);
    let mut v16627: u64 = v16605 << 1 as u64;
    let mut v16628: u64 = v16627
        & (6676840446 as u64);
    let mut v16629: u64 = v16626.wrapping_sub(v16628);
    let mut v16630: u32 = v16625 ^ 28579397u32;
    let mut v16631: u64 = v16630 as u64;
    let mut v16632: u64 = v16629.wrapping_add(v16631);
    let mut v16633: u64 = v16632 << 2 as u64;
    let mut v16634: u64 = v16633
        .wrapping_add(17149566261755183104 as u64);
    let mut v16635: u64 = v16634.wrapping_add(v16610);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16635);
    let mut v16637: u64 = temari_payload_read_sized::<4>(ctx, v16635);
    let mut v16638: u32 = v16637 as u32;
    let mut v16639: u64 = v16631
        ^ (1152921530579698217 as u64);
    let mut v16640: u64 = v16631 << 1 as u64;
    let mut v16641: u64 = v16640
        & (8183839660 as u64);
    let mut v16642: u32 = (v16492 as u64 >> 24 as u64)
        as u32;
    let mut v16643: u32 = v16642 ^ 48u32;
    let mut v16644: u64 = v16643 as u64;
    let mut v16645: u64 = v16639.wrapping_add(v16644);
    let mut v16646: u64 = v16645.wrapping_sub(v16641);
    let mut v16647: u64 = v16646 << 2 as u64;
    let mut v16648: u64 = v16647
        .wrapping_add(13835057951390758748 as u64);
    let mut v16649: u64 = v16648.wrapping_add(v16635);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16649);
    let mut v16651: u64 = temari_payload_read_sized::<4>(ctx, v16649);
    let mut v16652: u32 = v16651 as u32;
    let mut v16653: u64 = v16644 << 2 as u64;
    let mut v16654: u64 = v16649.wrapping_sub(v16653);
    let mut v16655: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3803);
    let mut v16656: u32 = v16655 as u32;
    let mut v16657: u32 = (v16656 as u64 >> 16 as u64)
        as u32;
    let mut v16658: u32 = v16657 & 255u32;
    let mut v16659: u32 = v16658 ^ 49u32;
    let mut v16660: u32 = v16659 << 1 as u64;
    let mut v16661: u32 = v16660 & 452u32;
    let mut v16662: u32 = v16659.wrapping_add(3163394786u32);
    let mut v16663: u32 = v16662.wrapping_sub(v16661);
    let mut v16664: u32 = v16663 ^ 428447470u32;
    let mut v16665: u32 = v16664 << 1 as u64;
    let mut v16666: u32 = v16665 & 527548u32;
    let mut v16667: u32 = v16664.wrapping_add(2557318750u32);
    let mut v16668: u32 = v16667.wrapping_sub(v16666);
    let mut v16669: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3466);
    let mut v16670: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3458);
    let mut v16671: u64 = v16670 ^ v16669;
    let mut v16672: u32 = v16671 as u32;
    let mut v16673: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v16652 as u64
    } else {
        (v16652 as u64)
            << (8 as u64 & 31 as u64)
            | v16652 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16674: u32 = v16673 ^ v16672;
    let mut v16675: u32 = v16668 ^ 1030328892u32;
    let mut v16676: u64 = v16675 as u64;
    let mut v16677: u64 = v16676 << 2 as u64;
    let mut v16678: u64 = v16654.wrapping_add(v16677);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16678);
    let mut v16680: u64 = temari_payload_read_sized::<4>(ctx, v16678);
    let mut v16681: u32 = v16680 as u32;
    let mut v16682: u32 = v16674 ^ v16681;
    let mut v16683: u64 = v16682 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3466, v16683);
    let mut v16685: u64 = v16676
        ^ (2313745362760570880 as u64);
    let mut v16686: u64 = v16676 << 1 as u64;
    let mut v16687: u64 = v16686
        & (3756380158 as u64);
    let mut v16688: u64 = temari_payload_read_sized::<8>(ctx, (*s).v111);
    let mut v16689: u32 = v16688 as u32;
    let mut v16690: u32 = v16689 ^ 104u32;
    let mut v16691: u32 = v16690 << 1 as u64;
    let mut v16692: u32 = v16691 & 58u32;
    let mut v16693: u32 = v16690.wrapping_add(2449598749u32);
    let mut v16694: u32 = v16693.wrapping_sub(v16692);
    let mut v16695: u32 = v16694 ^ 840493917u32;
    let mut v16696: u32 = v16695 << 1 as u64;
    let mut v16697: u32 = v16696 & 3153780u32;
    let mut v16698: u32 = v16695.wrapping_add(1564245946u32);
    let mut v16699: u32 = v16698.wrapping_sub(v16697);
    let mut v16700: u32 = v16699 ^ 4247092641u32;
    let mut v16701: u64 = v16700 as u64;
    let mut v16702: u64 = v16685.wrapping_add(v16676);
    let mut v16703: u64 = v16702.wrapping_sub(v16687);
    let mut v16704: u64 = v16703.wrapping_add(v16701);
    let mut v16705: u64 = v16704 << 2 as u64;
    let mut v16706: u64 = v16705
        .wrapping_add(9191762622667268096 as u64);
    let mut v16707: u64 = v16706.wrapping_add(v16654);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16707);
    let mut v16709: u64 = temari_payload_read_sized::<4>(ctx, v16707);
    let mut v16710: u64 = v16709
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v245, v16710);
    let mut v16712: u64 = v16701
        ^ (296395421277685896 as u64);
    let mut v16713: u32 = v16700 << 1 as u64;
    let mut v16714: u32 = v16713 & 2472668910u32;
    let mut v16715: u64 = v16714 as u64;
    let mut v16716: u64 = v16712.wrapping_sub(v16715);
    let mut v16717: u32 = v16437 ^ 25u32;
    let mut v16718: u64 = temari_payload_read_sized::<4>(ctx, (*s).v235);
    let mut v16719: u32 = v16718 as u32;
    let mut v16720: u32 = v16719 & 12u32;
    let mut v16721: u32 = v16717.wrapping_add(8046598u32);
    let mut v16722: u32 = v16721.wrapping_sub(v16720);
    let mut v16723: u32 = v16722 ^ 53168261u32;
    let mut v16724: u32 = v16723 << 1 as u64;
    let mut v16725: u32 = v16724 & 100867494u32;
    let mut v16726: u32 = v16723.wrapping_add(388480723u32);
    let mut v16727: u32 = v16726.wrapping_sub(v16725);
    let mut v16728: u32 = v16727 ^ 343293655u32;
    let mut v16729: u64 = v16728 as u64;
    let mut v16730: u64 = v16716.wrapping_add(v16729);
    let mut v16731: u64 = v16730 << 2 as u64;
    let mut v16732: u64 = v16729
        ^ (596727792507457088 as u64);
    let mut v16733: u64 = v16729 << 1 as u64;
    let mut v16734: u64 = v16733
        & (4160414590 as u64);
    let mut v16735: u64 = temari_payload_read_sized::<8>(ctx, (*s).v90);
    let mut v16736: u32 = v16735 as u32;
    let mut v16737: u32 = (v16736 as u64 >> 24 as u64)
        as u32;
    let mut v16738: u64 = v16731
        .wrapping_add(17261162388598808032 as u64);
    let mut v16739: u64 = v16738.wrapping_add(v16707);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16739);
    let mut v16741: u32 = v16737 ^ 24u32;
    let mut v16742: u64 = v16741 as u64;
    let mut v16743: u64 = v16732.wrapping_add(v16742);
    let mut v16744: u64 = v16743.wrapping_sub(v16734);
    let mut v16745: u64 = v16744 << 2 as u64;
    let mut v16746: u64 = v16745
        .wrapping_add(16059832903679723264 as u64);
    let mut v16747: u64 = v16746.wrapping_add(v16739);
    let mut v16748: u64 = temari_payload_read_sized::<4>(ctx, v16739);
    let mut v16749: u64 = v16748
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v101, v16749);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16747);
    let mut v16752: u64 = temari_payload_read_sized::<4>(ctx, v16747);
    let mut v16753: u32 = v16752 as u32;
    let mut v16754: u64 = v16742
        ^ (18728483819782 as u64);
    let mut v16755: u32 = v16741 << 1 as u64;
    let mut v16756: u32 = v16755 & 498u32;
    let mut v16757: u64 = v16756 as u64;
    let mut v16758: u64 = v16754.wrapping_sub(v16757);
    let mut v16759: u64 = temari_payload_read_sized::<4>(ctx, (*s).v161);
    let mut v16760: u32 = v16759 as u32;
    let mut v16761: u32 = (v16760 as u64 >> 16 as u64)
        as u32;
    let mut v16762: u32 = v16761 & 255u32;
    let mut v16763: u32 = v16762 ^ 203u32;
    let mut v16764: u32 = v16763 << 1 as u64;
    let mut v16765: u32 = v16764 & 386u32;
    let mut v16766: u32 = v16763.wrapping_add(3118075073u32);
    let mut v16767: u32 = v16766.wrapping_sub(v16765);
    let mut v16768: u32 = v16767 ^ 148014153u32;
    let mut v16769: u32 = v16768 << 1 as u64;
    let mut v16770: u32 = v16769 & 536877262u32;
    let mut v16771: u32 = v16768.wrapping_add(3640069223u32);
    let mut v16772: u32 = v16771.wrapping_sub(v16770);
    let mut v16773: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v16753 as u64
    } else {
        (v16753 as u64)
            << (8 as u64 & 31 as u64)
            | v16753 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16774: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3498);
    let mut v16775: u32 = v16774 as u32;
    let mut v16776: u32 = v16773 ^ v16775;
    let mut v16777: u32 = v16772 ^ 1778353203u32;
    let mut v16778: u64 = v16777 as u64;
    let mut v16779: u64 = v16758.wrapping_add(v16778);
    let mut v16780: u64 = v16779 << 2 as u64;
    let mut v16781: u64 = v16780
        .wrapping_add(18446669159774272488 as u64);
    let mut v16782: u64 = v16781.wrapping_add(v16747);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16782);
    let mut v16784: u64 = temari_payload_read_sized::<4>(ctx, v16782);
    let mut v16785: u32 = v16784 as u32;
    let mut v16786: u32 = v16776 ^ v16785;
    let mut v16787: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v16518 as u64
    } else {
        (v16518 as u64)
            << (24 as u64 & 31 as u64)
            | v16518 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16788: u32 = v16492 & 255u32;
    let mut v16789: u32 = v16487 ^ v16787;
    let mut v16790: u32 = (if 6 as u64
        & 31 as u64 == 0 as u64
    {
        v16613 as u64
    } else {
        (v16613 as u64)
            << (6 as u64 & 31 as u64)
            | v16613 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        6 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16791: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v16594 as u64
    } else {
        (v16594 as u64)
            << (14 as u64 & 31 as u64)
            | v16594 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16792: u64 = temari_payload_read_sized::<8>(ctx, (*s).v270);
    let mut v16793: u32 = v16792 as u32;
    let mut v16794: u32 = v16793 ^ 152u32;
    let mut v16795: u32 = v16794 << 1 as u64;
    let mut v16796: u32 = v16795 & 246u32;
    let mut v16797: u32 = v16794.wrapping_add(1799310971u32);
    let mut v16798: u32 = v16797.wrapping_sub(v16796);
    let mut v16799: u32 = v16798 ^ 175459611u32;
    let mut v16800: u32 = v16799 << 1 as u64;
    let mut v16801: u32 = v16800 & 3255829020u32;
    let mut v16802: u32 = v16799.wrapping_add(1763483918u32);
    let mut v16803: u32 = v16802.wrapping_sub(v16801);
    let mut v16804: u64 = v16778
        ^ (2483951730660837433 as u64);
    let mut v16805: u64 = v16778 << 1 as u64;
    let mut v16806: u64 = v16805
        & (2105339788 as u64);
    let mut v16807: u64 = v16804.wrapping_sub(v16806);
    let mut v16808: u32 = v16803 ^ 139895324u32;
    let mut v16809: u64 = v16808 as u64;
    let mut v16810: u64 = v16807.wrapping_add(v16809);
    let mut v16811: u64 = v16810 << 2 as u64;
    let mut v16812: u64 = v16811
        .wrapping_add(8510937151066201884 as u64);
    let mut v16813: u64 = v16812.wrapping_add(v16782);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16813);
    let mut v16815: u64 = temari_payload_read_sized::<4>(ctx, v16813);
    let mut v16816: u32 = v16815 as u32;
    let mut v16817: u64 = v16809
        ^ (4107283880216895536 as u64);
    let mut v16818: u32 = v16808 << 1 as u64;
    let mut v16819: u32 = v16818 & 4294426526u32;
    let mut v16820: u64 = v16819 as u64;
    let mut v16821: u32 = v16788 ^ 25u32;
    let mut v16822: u32 = v16821 << 1 as u64;
    let mut v16823: u32 = v16822 & 440u32;
    let mut v16824: u32 = v16821.wrapping_add(748909276u32);
    let mut v16825: u32 = v16824.wrapping_sub(v16823);
    let mut v16826: u32 = v16825 ^ 212030536u32;
    let mut v16827: u32 = v16826 << 1 as u64;
    let mut v16828: u32 = v16827 & 1073745618u32;
    let mut v16829: u32 = v16826.wrapping_add(826541929u32);
    let mut v16830: u32 = v16829.wrapping_sub(v16828);
    let mut v16831: u32 = v16830 ^ 289677578u32;
    let mut v16832: u64 = v16831 as u64;
    let mut v16833: u64 = v16817.wrapping_add(v16832);
    let mut v16834: u64 = v16833.wrapping_sub(v16820);
    let mut v16835: u64 = v16834 << 2 as u64;
    let mut v16836: u64 = v16832
        ^ (612563253981225217 as u64);
    let mut v16837: u32 = v16831 << 1 as u64;
    let mut v16838: u32 = v16837 & 402374140u32;
    let mut v16839: u64 = v16838 as u64;
    let mut v16840: u64 = v16836.wrapping_sub(v16839);
    let mut v16841: u64 = v16835
        .wrapping_add(2017608552841969472 as u64);
    let mut v16842: u64 = v16841.wrapping_add(v16813);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16842);
    let mut v16844: u64 = temari_payload_read_sized::<4>(ctx, (*s).v146);
    let mut v16845: u32 = v16844 as u32;
    let mut v16846: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v16845 as u64
    } else {
        (v16845 as u64)
            << (16 as u64 & 31 as u64)
            | v16845 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16847: u32 = v16789 ^ v16846;
    let mut v16848: u64 = v16847 as u64;
    let mut v16849: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3450);
    let mut v16850: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3442);
    let mut v16851: u64 = v16850 ^ v16849;
    let mut v16852: u32 = v16851 as u32;
    let mut v16853: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v16638 as u64
    } else {
        (v16638 as u64)
            << (16 as u64 & 31 as u64)
            | v16638 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16854: u32 = v16791 ^ v16790;
    let mut v16855: u32 = v16854 ^ 1891227440u32;
    let mut v16856: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v16855 as u64
    } else {
        (v16855 as u64)
            << (18 as u64 & 31 as u64)
            | v16855 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16857: u32 = v16853 ^ v16856;
    let mut v16858: u32 = v16857 ^ v16852;
    let mut v16859: u64 = v16858 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3450, v16859);
    let mut v16861: u32 = (v16847 as u64 >> 24 as u64)
        as u32;
    let mut v16862: u32 = v16861 ^ 115u32;
    let mut v16863: u64 = v16862 as u64;
    let mut v16864: u64 = v16840.wrapping_add(v16863);
    let mut v16865: u64 = v16864 << 2 as u64;
    let mut v16866: u64 = v16865
        .wrapping_add(15996491057784650748 as u64);
    let mut v16867: u64 = v16866.wrapping_add(v16842);
    let mut v16868: u64 = temari_payload_read_sized::<4>(ctx, v16842);
    let mut v16869: u32 = v16868 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16867);
    let mut v16871: u64 = temari_payload_read_sized::<4>(ctx, v16867);
    let mut v16872: u32 = v16871 as u32;
    let mut v16873: u64 = v16863
        ^ (73218956992970755 as u64);
    let mut v16874: u32 = v16862 << 1 as u64;
    let mut v16875: u32 = v16874 & 504u32;
    let mut v16876: u64 = v16875 as u64;
    let mut v16877: u64 = v16873.wrapping_sub(v16876);
    let mut v16878: u32 = (v16858 as u64 >> 16 as u64)
        as u32;
    let mut v16879: u32 = v16878 & 255u32;
    let mut v16880: u32 = v16879 ^ 44u32;
    let mut v16881: u32 = v16880 << 1 as u64;
    let mut v16882: u32 = v16881 & 144u32;
    let mut v16883: u32 = v16880.wrapping_add(173630280u32);
    let mut v16884: u32 = v16883.wrapping_sub(v16882);
    let mut v16885: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v16872 as u64
    } else {
        (v16872 as u64)
            << (8 as u64 & 31 as u64)
            | v16872 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16886: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3474);
    let mut v16887: u32 = v16886 as u32;
    let mut v16888: u32 = v16885 ^ v16887;
    let mut v16889: u32 = v16884 ^ 173630429u32;
    let mut v16890: u64 = v16889 as u64;
    let mut v16891: u64 = v16877.wrapping_add(v16890);
    let mut v16892: u64 = v16891 << 2 as u64;
    let mut v16893: u64 = v16867
        .wrapping_add(18153868245737668596 as u64);
    let mut v16894: u64 = v16893.wrapping_add(v16892);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16894);
    let mut v16896: u64 = temari_payload_read_sized::<4>(ctx, v16894);
    let mut v16897: u32 = v16896 as u32;
    let mut v16898: u32 = v16888 ^ v16897;
    let mut v16899: u64 = v16898 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v3803, v16899);
    temari_payload_write_sized::<4>(ctx, (*s).v146, v16848);
    let mut v16902: u32 = v16847 & 255u32;
    let mut v16903: u64 = v16902 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v161, v16903);
    let mut v16905: u32 = (v16847 as u64 >> 8 as u64)
        as u32;
    let mut v16906: u32 = v16905 & 255u32;
    let mut v16907: u64 = v16906 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v280, v16907);
    let mut v16909: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v16816 as u64
    } else {
        (v16816 as u64)
            << (24 as u64 & 31 as u64)
            | v16816 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16910: u32 = v16786 ^ v16909;
    let mut v16911: u64 = temari_payload_read_sized::<4>(ctx, (*s).v245);
    let mut v16912: u32 = v16911 as u32;
    let mut v16913: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v16912 as u64
    } else {
        (v16912 as u64)
            << (24 as u64 & 31 as u64)
            | v16912 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16914: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v16869 as u64
    } else {
        (v16869 as u64)
            << (16 as u64 & 31 as u64)
            | v16869 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16915: u32 = v16910 ^ v16914;
    let mut v16916: u32 = (v16915 as u64 >> 16 as u64)
        as u32;
    let mut v16917: u32 = v16916 & 255u32;
    let mut v16918: u32 = v16917 ^ 54u32;
    let mut v16919: u32 = v16915 & 255u32;
    let mut v16920: u32 = (v16915 as u64 >> 8 as u64)
        as u32;
    let mut v16921: u32 = v16920 & 255u32;
    let mut v16922: u32 = (v16915 as u64 >> 15 as u64)
        as u32;
    let mut v16923: u32 = v16922 & 130u32;
    let mut v16924: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3466);
    let mut v16925: u32 = v16924 as u32;
    let mut v16926: u32 = v16913 ^ v16925;
    let mut v16927: u64 = temari_payload_read_sized::<4>(ctx, (*s).v101);
    let mut v16928: u32 = v16927 as u32;
    let mut v16929: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v16928 as u64
    } else {
        (v16928 as u64)
            << (16 as u64 & 31 as u64)
            | v16928 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16930: u32 = v16926 ^ v16929;
    let mut v16931: u32 = (v16930 as u64 >> 8 as u64)
        as u32;
    let mut v16932: u32 = v16931 & 255u32;
    let mut v16933: u32 = v16932 ^ 28u32;
    let mut v16934: u32 = (v16930 as u64 >> 7 as u64)
        as u32;
    let mut v16935: u32 = v16934 & 70u32;
    let mut v16936: u32 = v16933.wrapping_sub(v16935);
    let mut v16937: u32 = v16936.wrapping_add(1861766179u32);
    let mut v16938: u32 = v16937 ^ 720897557u32;
    let mut v16939: u32 = v16938 << 1 as u64;
    let mut v16940: u32 = v16939 & 2281739926u32;
    let mut v16941: u32 = v16938.wrapping_add(1194654539u32);
    let mut v16942: u32 = v16941.wrapping_sub(v16940);
    let mut v16943: u64 = v16890
        ^ (94578376421246408 as u64);
    let mut v16944: u64 = v16890 << 1 as u64;
    let mut v16945: u64 = v16944
        & (2079650926 as u64);
    let mut v16946: u64 = v16943.wrapping_sub(v16945);
    let mut v16947: u32 = v16942 ^ 53784907u32;
    let mut v16948: u64 = v16947 as u64;
    let mut v16949: u64 = v16946.wrapping_add(v16948);
    let mut v16950: u64 = v16949 << 2 as u64;
    let mut v16951: u64 = v16894
        .wrapping_add(18068430568024565984 as u64);
    let mut v16952: u64 = v16951.wrapping_add(v16950);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16952);
    let mut v16954: u64 = temari_payload_read_sized::<4>(ctx, v16952);
    let mut v16955: u64 = v16954
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3466, v16955);
    let mut v16957: u32 = v16919 ^ 134250637u32;
    let mut v16958: u32 = v16957 << 1 as u64;
    let mut v16959: u32 = v16958 & 334u32;
    let mut v16960: u32 = v16957.wrapping_add(1164012199u32);
    let mut v16961: u32 = v16960.wrapping_sub(v16959);
    let mut v16962: u64 = v16948
        ^ (1234622915268919324 as u64);
    let mut v16963: u64 = v16948 << 1 as u64;
    let mut v16964: u64 = v16963
        & (4021125062 as u64);
    let mut v16965: u32 = v16961 ^ 1298262663u32;
    let mut v16966: u64 = v16965 as u64;
    let mut v16967: u64 = v16962.wrapping_add(v16966);
    let mut v16968: u64 = v16967.wrapping_sub(v16964);
    let mut v16969: u64 = v16968 << 2 as u64;
    let mut v16970: u32 = v16930 & 255u32;
    let mut v16971: u64 = v16952
        .wrapping_add(13508252412633874320 as u64);
    let mut v16972: u64 = v16971.wrapping_add(v16969);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16972);
    let mut v16974: u64 = temari_payload_read_sized::<4>(ctx, v16972);
    let mut v16975: u64 = v16974
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v245, v16975);
    let mut v16977: u64 = v16966
        ^ (2387477938489559072 as u64);
    let mut v16978: u64 = v16966 << 1 as u64;
    let mut v16979: u64 = v16978
        & (1048506302 as u64);
    let mut v16980: u64 = v16977.wrapping_sub(v16979);
    let mut v16981: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3450);
    let mut v16982: u64 = v16981 >> 24 as u64;
    let mut v16983: u64 = v16982 & (255 as u64);
    let mut v16984: u64 = v16983 ^ (70 as u64);
    let mut v16985: u64 = v16980.wrapping_add(v16984);
    let mut v16986: u64 = v16985 << 2 as u64;
    let mut v16987: u64 = v16986
        .wrapping_add(8896832319751315328 as u64);
    let mut v16988: u64 = v16987.wrapping_add(v16972);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v16988);
    let mut v16990: u64 = temari_payload_read_sized::<4>(ctx, v16988);
    let mut v16991: u32 = v16990 as u32;
    let mut v16992: u64 = v16984 << 2 as u64;
    let mut v16993: u64 = v16988.wrapping_sub(v16992);
    let mut v16994: u32 = (v16930 as u64 >> 16 as u64)
        as u32;
    let mut v16995: u32 = v16994 & 255u32;
    let mut v16996: u32 = v16995 ^ 198u32;
    let mut v16997: u32 = v16996 << 1 as u64;
    let mut v16998: u32 = v16997 & 134u32;
    let mut v16999: u32 = v16996.wrapping_add(249298243u32);
    let mut v17000: u32 = v16999.wrapping_sub(v16998);
    let mut v17001: u32 = v17000 ^ 341573574u32;
    let mut v17002: u32 = v17001 << 1 as u64;
    let mut v17003: u32 = v17002 & 16780222u32;
    let mut v17004: u32 = v17001.wrapping_add(619408863u32);
    let mut v17005: u32 = v17004.wrapping_sub(v17003);
    let mut v17006: u32 = v16921 ^ 58u32;
    let mut v17007: u32 = (v16915 as u64 >> 7 as u64)
        as u32;
    let mut v17008: u32 = v17007 & 258u32;
    let mut v17009: u32 = v17006.wrapping_sub(v17008);
    let mut v17010: u32 = v17009.wrapping_add(3129421697u32);
    let mut v17011: u32 = v17010 ^ 1904610709u32;
    let mut v17012: u32 = v17011 << 1 as u64;
    let mut v17013: u32 = v17012 & 100821402u32;
    let mut v17014: u32 = v17011.wrapping_add(2739500237u32);
    let mut v17015: u32 = v17014.wrapping_sub(v17013);
    let mut v17016: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v16991 as u64
    } else {
        (v16991 as u64)
            << (8 as u64 & 31 as u64)
            | v16991 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17017: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3490);
    let mut v17018: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3482);
    let mut v17019: u64 = v17018 ^ v17017;
    let mut v17020: u32 = v17019 as u32;
    let mut v17021: u32 = v17016 ^ v17020;
    let mut v17022: u32 = v17005 ^ 1047228415u32;
    let mut v17023: u64 = v17022 as u64;
    let mut v17024: u64 = v17023 << 2 as u64;
    let mut v17025: u64 = v16993.wrapping_add(v17024);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17025);
    let mut v17027: u64 = temari_payload_read_sized::<4>(ctx, v17025);
    let mut v17028: u32 = v17027 as u32;
    let mut v17029: u32 = v17021 ^ v17028;
    let mut v17030: u64 = v17023
        ^ (1225067250854166784 as u64);
    let mut v17031: u32 = v17022 << 1 as u64;
    let mut v17032: u32 = v17031 & 1841233406u32;
    let mut v17033: u64 = v17032 as u64;
    let mut v17034: u32 = v17015 ^ 1749571308u32;
    let mut v17035: u64 = v17034 as u64;
    let mut v17036: u64 = v17023.wrapping_add(v17035);
    let mut v17037: u64 = v17036.wrapping_add(v17030);
    let mut v17038: u64 = v17037.wrapping_sub(v17033);
    let mut v17039: u64 = v17038 << 2 as u64;
    let mut v17040: u64 = v17039
        .wrapping_add(13546475070292884480 as u64);
    let mut v17041: u64 = v17040.wrapping_add(v16993);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17041);
    let mut v17043: u64 = temari_payload_read_sized::<4>(ctx, v17041);
    let mut v17044: u32 = v17043 as u32;
    let mut v17045: u64 = v17035
        ^ (9148113374364294 as u64);
    let mut v17046: u64 = v17035 << 1 as u64;
    let mut v17047: u64 = v17046
        & (3219749618 as u64);
    let mut v17048: u64 = v17045.wrapping_sub(v17047);
    let mut v17049: u64 = temari_payload_read_sized::<8>(ctx, (*s).v161);
    let mut v17050: u32 = v17049 as u32;
    let mut v17051: u32 = v17050 ^ 146u32;
    let mut v17052: u32 = v17051 << 1 as u64;
    let mut v17053: u32 = v17052 & 4294967270u32;
    let mut v17054: u32 = v17051.wrapping_add(1345796083u32);
    let mut v17055: u32 = v17054.wrapping_sub(v17053);
    let mut v17056: u32 = v17055 ^ 276182013u32;
    let mut v17057: u32 = v17056 << 1 as u64;
    let mut v17058: u32 = v17057 & 2147492164u32;
    let mut v17059: u32 = v17056.wrapping_add(1889038498u32);
    let mut v17060: u32 = v17059.wrapping_sub(v17058);
    let mut v17061: u32 = v17060 ^ 819557602u32;
    let mut v17062: u64 = v17061 as u64;
    let mut v17063: u64 = v17048.wrapping_add(v17062);
    let mut v17064: u64 = v17063 << 2 as u64;
    let mut v17065: u64 = v17062
        ^ (4646617978983072 as u64);
    let mut v17066: u64 = v17062 << 1 as u64;
    let mut v17067: u64 = v17066
        & (8118688446 as u64);
    let mut v17068: u32 = (v16930 as u64 >> 24 as u64)
        as u32;
    let mut v17069: u64 = v17041
        .wrapping_add(18410151620212094440 as u64);
    let mut v17070: u64 = v17069.wrapping_add(v17064);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17070);
    let mut v17072: u32 = v17068 ^ 86u32;
    let mut v17073: u64 = v17072 as u64;
    let mut v17074: u64 = v17065.wrapping_add(v17073);
    let mut v17075: u64 = v17074.wrapping_sub(v17067);
    let mut v17076: u64 = v17075 << 2 as u64;
    let mut v17077: u64 = v17070
        .wrapping_add(18428157601793619328 as u64);
    let mut v17078: u64 = v17077.wrapping_add(v17076);
    let mut v17079: u64 = temari_payload_read_sized::<4>(ctx, v17070);
    let mut v17080: u64 = v17079
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v161, v17080);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17078);
    let mut v17083: u64 = temari_payload_read_sized::<4>(ctx, v17078);
    let mut v17084: u32 = v17083 as u32;
    let mut v17085: u64 = v17073
        ^ (15333823522800140 as u64);
    let mut v17086: u32 = v17072 << 1 as u64;
    let mut v17087: u32 = v17086 & 486u32;
    let mut v17088: u64 = v17087 as u64;
    let mut v17089: u32 = v16918.wrapping_sub(v16923);
    let mut v17090: u32 = v17089.wrapping_add(5441u32);
    let mut v17091: u32 = v17090 ^ 9723u32;
    let mut v17092: u32 = v17091 << 1 as u64;
    let mut v17093: u32 = v17092 & 27224u32;
    let mut v17094: u32 = v17091.wrapping_add(1758213420u32);
    let mut v17095: u32 = v17094.wrapping_sub(v17093);
    let mut v17096: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17084 as u64
    } else {
        (v17084 as u64)
            << (8 as u64 & 31 as u64)
            | v17084 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17097: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3506);
    let mut v17098: u32 = v17097 as u32;
    let mut v17099: u32 = v17096 ^ v17098;
    let mut v17100: u32 = v17095 ^ 1758201133u32;
    let mut v17101: u64 = v17100 as u64;
    let mut v17102: u64 = v17085.wrapping_add(v17101);
    let mut v17103: u64 = v17102.wrapping_sub(v17088);
    let mut v17104: u64 = v17103 << 2 as u64;
    let mut v17105: u64 = v17104
        .wrapping_add(18385408779618351056 as u64);
    let mut v17106: u64 = v17105.wrapping_add(v17078);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17106);
    let mut v17108: u64 = temari_payload_read_sized::<4>(ctx, v17106);
    let mut v17109: u32 = v17108 as u32;
    let mut v17110: u32 = v17099 ^ v17109;
    let mut v17111: u64 = v17101
        ^ (2910030786184872641 as u64);
    let mut v17112: u64 = v17101 << 1 as u64;
    let mut v17113: u64 = v17112
        & (2147482236 as u64);
    let mut v17114: u64 = v17111.wrapping_sub(v17113);
    let mut v17115: u64 = temari_payload_read_sized::<8>(ctx, (*s).v280);
    let mut v17116: u32 = v17115 as u32;
    let mut v17117: u32 = v17116 ^ 224u32;
    let mut v17118: u32 = v17117 << 1 as u64;
    let mut v17119: u32 = v17118 & 4294967170u32;
    let mut v17120: u32 = v17117.wrapping_add(2591687617u32);
    let mut v17121: u32 = v17120.wrapping_sub(v17119);
    let mut v17122: u32 = v17121 ^ 406488021u32;
    let mut v17123: u32 = v17122 << 1 as u64;
    let mut v17124: u32 = v17123 & 8530846u32;
    let mut v17125: u32 = v17122.wrapping_add(3229160911u32);
    let mut v17126: u32 = v17125.wrapping_sub(v17124);
    let mut v17127: u32 = v17126 ^ 1111070149u32;
    let mut v17128: u64 = v17127 as u64;
    let mut v17129: u64 = v17114.wrapping_add(v17128);
    let mut v17130: u64 = v17129 << 2 as u64;
    let mut v17131: u64 = v17106
        .wrapping_add(6806620928970061052 as u64);
    let mut v17132: u64 = v17131.wrapping_add(v17130);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17132);
    let mut v17134: u64 = temari_payload_read_sized::<4>(ctx, v17132);
    let mut v17135: u32 = v17134 as u32;
    let mut v17136: u64 = v17128
        ^ (2318308173613891616 as u64);
    let mut v17137: u64 = v17128 << 1 as u64;
    let mut v17138: u64 = v17137
        & (6437732286 as u64);
    let mut v17139: u64 = v17136.wrapping_sub(v17138);
    let mut v17140: u64 = temari_payload_read_sized::<1>(ctx, (*s).v3450);
    let mut v17141: u32 = v17140 as u32;
    let mut v17142: u32 = v17141 & 255u32;
    let mut v17143: u32 = v17142 ^ 45u32;
    let mut v17144: u32 = v17143 << 1 as u64;
    let mut v17145: u32 = v17144 & 212u32;
    let mut v17146: u32 = v17143.wrapping_add(899944810u32);
    let mut v17147: u32 = v17146.wrapping_sub(v17145);
    let mut v17148: u32 = v17147 ^ 497860458u32;
    let mut v17149: u32 = v17148 << 1 as u64;
    let mut v17150: u32 = v17149 & 269579744u32;
    let mut v17151: u32 = v17148.wrapping_add(249477872u32);
    let mut v17152: u32 = v17151.wrapping_sub(v17150);
    let mut v17153: u32 = v17152 ^ 651564285u32;
    let mut v17154: u64 = v17153 as u64;
    let mut v17155: u64 = v17139.wrapping_add(v17154);
    let mut v17156: u64 = v17155 << 2 as u64;
    let mut v17157: u64 = v17154
        ^ (89557460029055000 as u64);
    let mut v17158: u64 = v17154 << 1 as u64;
    let mut v17159: u64 = v17158
        & (3757490126 as u64);
    let mut v17160: u64 = v17132
        .wrapping_add(9173511379253985152 as u64);
    let mut v17161: u64 = v17160.wrapping_add(v17156);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17161);
    let mut v17163: u32 = (v16915 as u64 >> 24 as u64)
        as u32;
    let mut v17164: u32 = v17163 ^ 5u32;
    let mut v17165: u64 = v17164 as u64;
    let mut v17166: u64 = v17157.wrapping_add(v17165);
    let mut v17167: u64 = v17166.wrapping_sub(v17159);
    let mut v17168: u64 = v17167 << 2 as u64;
    let mut v17169: u64 = v17161
        .wrapping_add(18088514233593331616 as u64);
    let mut v17170: u64 = v17169.wrapping_add(v17168);
    let mut v17171: u64 = temari_payload_read_sized::<4>(ctx, v17161);
    let mut v17172: u64 = v17171
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v101, v17172);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17170);
    let mut v17175: u64 = temari_payload_read_sized::<4>(ctx, v17170);
    let mut v17176: u32 = v17175 as u32;
    let mut v17177: u64 = v17165
        ^ (184718574140522626 as u64);
    let mut v17178: u32 = v17164 << 1 as u64;
    let mut v17179: u32 = v17178 & 250u32;
    let mut v17180: u64 = v17179 as u64;
    let mut v17181: u64 = v17177.wrapping_sub(v17180);
    let mut v17182: u64 = temari_payload_read_sized::<4>(ctx, (*s).v146);
    let mut v17183: u32 = v17182 as u32;
    let mut v17184: u32 = (v17183 as u64 >> 16 as u64)
        as u32;
    let mut v17185: u32 = v17184 & 255u32;
    let mut v17186: u32 = v17185 ^ 22u32;
    let mut v17187: u32 = v17186 << 1 as u64;
    let mut v17188: u32 = v17187 & 72u32;
    let mut v17189: u32 = v17186.wrapping_add(57475364u32);
    let mut v17190: u32 = v17189.wrapping_sub(v17188);
    let mut v17191: u32 = v17190 ^ 23397668u32;
    let mut v17192: u32 = v17191 << 1 as u64;
    let mut v17193: u32 = v17192 & 67280130u32;
    let mut v17194: u32 = v17191.wrapping_add(58805889u32);
    let mut v17195: u32 = v17194.wrapping_sub(v17193);
    let mut v17196: u32 = v17195 ^ 25774720u32;
    let mut v17197: u64 = v17196 as u64;
    let mut v17198: u64 = v17181.wrapping_add(v17197);
    let mut v17199: u64 = v17198 << 2 as u64;
    let mut v17200: u64 = v17170
        .wrapping_add(17707869777147461112 as u64);
    let mut v17201: u64 = v17200.wrapping_add(v17199);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17201);
    let mut v17203: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17176 as u64
    } else {
        (v17176 as u64)
            << (8 as u64 & 31 as u64)
            | v17176 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17204: u64 = temari_payload_read_sized::<4>(ctx, v17201);
    let mut v17205: u32 = v17204 as u32;
    let mut v17206: u32 = v17203 ^ v17205;
    let mut v17207: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3466);
    let mut v17208: u32 = v17207 as u32;
    let mut v17209: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17208 as u64
    } else {
        (v17208 as u64)
            << (24 as u64 & 31 as u64)
            | v17208 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17210: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3450);
    let mut v17211: u32 = v17210 as u32;
    let mut v17212: u32 = (v17211 as u64 >> 8 as u64)
        as u32;
    let mut v17213: u32 = v17212 & 255u32;
    let mut v17214: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3803);
    let mut v17215: u32 = v17214 as u32;
    let mut v17216: u32 = v17209 ^ v17215;
    let mut v17217: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17044 as u64
    } else {
        (v17044 as u64)
            << (24 as u64 & 31 as u64)
            | v17044 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17218: u32 = v17029 ^ v17217;
    let mut v17219: u64 = v17197
        ^ (72625291163435156 as u64);
    let mut v17220: u64 = v17197 << 1 as u64;
    let mut v17221: u64 = v17220
        & (1828519638 as u64);
    let mut v17222: u64 = v17219.wrapping_sub(v17221);
    let mut v17223: u32 = v17213 ^ 42u32;
    let mut v17224: u32 = v17223 << 1 as u64;
    let mut v17225: u32 = v17224 & 56u32;
    let mut v17226: u32 = v17223.wrapping_add(487157020u32);
    let mut v17227: u32 = v17226.wrapping_sub(v17225);
    let mut v17228: u32 = v17227 ^ 1295674862u32;
    let mut v17229: u32 = v17228 << 1 as u64;
    let mut v17230: u32 = v17229 & 2494104u32;
    let mut v17231: u32 = v17228.wrapping_add(580101964u32);
    let mut v17232: u32 = v17231.wrapping_sub(v17230);
    let mut v17233: u32 = v17232 ^ 1923131212u32;
    let mut v17234: u64 = v17233 as u64;
    let mut v17235: u64 = v17222.wrapping_add(v17234);
    let mut v17236: u64 = v17235 << 2 as u64;
    let mut v17237: u64 = v17201
        .wrapping_add(18156242909055810992 as u64);
    let mut v17238: u64 = v17237.wrapping_add(v17236);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17238);
    let mut v17240: u64 = temari_payload_read_sized::<4>(ctx, v17238);
    let mut v17241: u64 = v17240
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3450, v17241);
    let mut v17243: u32 = v16970 ^ 42u32;
    let mut v17244: u32 = v17243 << 1 as u64;
    let mut v17245: u32 = v17244 & 506u32;
    let mut v17246: u32 = v17243.wrapping_add(12546557u32);
    let mut v17247: u32 = v17246.wrapping_sub(v17245);
    let mut v17248: u32 = v17247 ^ 5691629u32;
    let mut v17249: u32 = v17248 << 1 as u64;
    let mut v17250: u32 = v17249 & 22099370u32;
    let mut v17251: u32 = v17248.wrapping_add(515693269u32);
    let mut v17252: u32 = v17251.wrapping_sub(v17250);
    let mut v17253: u64 = v17234
        ^ (3044719358582849541 as u64);
    let mut v17254: u64 = v17234 << 1 as u64;
    let mut v17255: u64 = v17254
        & (4258529268 as u64);
    let mut v17256: u64 = temari_payload_read_sized::<4>(ctx, (*s).v161);
    let mut v17257: u32 = v17256 as u32;
    let mut v17258: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17257 as u64
    } else {
        (v17257 as u64)
            << (16 as u64 & 31 as u64)
            | v17257 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17259: u32 = v17252 ^ 508916697u32;
    let mut v17260: u64 = v17259 as u64;
    let mut v17261: u64 = v17253.wrapping_add(v17260);
    let mut v17262: u64 = v17261.wrapping_sub(v17255);
    let mut v17263: u64 = v17262 << 2 as u64;
    let mut v17264: u64 = v17238
        .wrapping_add(6267866639378153452 as u64);
    let mut v17265: u64 = v17264.wrapping_add(v17263);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17265);
    let mut v17267: u64 = temari_payload_read_sized::<4>(ctx, v17265);
    let mut v17268: u32 = v17267 as u32;
    (*s).v17269 = v17218 ^ v17258;
    let mut v17270: u64 = v17260
        ^ (2471352701777412608 as u64);
    let mut v17271: u64 = v17260 << 1 as u64;
    let mut v17272: u64 = v17271
        & (2142632958 as u64);
    let mut v17273: u64 = v17270.wrapping_sub(v17272);
    let mut v17274: u64 = temari_payload_read_sized::<4>(ctx, (*s).v245);
    let mut v17275: u32 = v17274 as u32;
    let mut v17276: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17275 as u64
    } else {
        (v17275 as u64)
            << (16 as u64 & 31 as u64)
            | v17275 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17277: u32 = v17216 ^ v17276;
    let mut v17278: u64 = v17277 as u64;
    let mut v17279: u32 = (v17277 as u64 >> 24 as u64)
        as u32;
    let mut v17280: u32 = v17279 ^ 37u32;
    let mut v17281: u64 = v17280 as u64;
    let mut v17282: u64 = v17273.wrapping_add(v17281);
    let mut v17283: u64 = v17282 << 2 as u64;
    let mut v17284: u64 = v17283
        .wrapping_add(8561333266599901184 as u64);
    let mut v17285: u64 = v17284.wrapping_add(v17265);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17285);
    let mut v17287: u64 = temari_payload_read_sized::<4>(ctx, v17285);
    let mut v17288: u32 = v17287 as u32;
    let mut v17289: u64 = v17281
        ^ (1167027975405726979 as u64);
    let mut v17290: u32 = v17280 << 1 as u64;
    let mut v17291: u32 = v17290 & 504u32;
    let mut v17292: u64 = v17291 as u64;
    let mut v17293: u64 = v17289.wrapping_sub(v17292);
    let mut v17294: u32 = ((*s).v17269 as u64
        >> 16 as u64) as u32;
    let mut v17295: u32 = v17294 & 255u32;
    let mut v17296: u32 = v17295 ^ 196u32;
    let mut v17297: u32 = ((*s).v17269 as u64
        >> 15 as u64) as u32;
    let mut v17298: u32 = v17297 & 2u32;
    let mut v17299: u32 = v17296.wrapping_sub(v17298);
    let mut v17300: u32 = v17299.wrapping_add(1565603329u32);
    let mut v17301: u32 = v17300 ^ 783528473u32;
    let mut v17302: u32 = v17301 << 1 as u64;
    let mut v17303: u32 = v17302 & 20972504u32;
    let mut v17304: u32 = v17301.wrapping_add(12065260u32);
    let mut v17305: u32 = v17304.wrapping_sub(v17303);
    let mut v17306: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17288 as u64
    } else {
        (v17288 as u64)
            << (8 as u64 & 31 as u64)
            | v17288 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17307: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3530);
    let mut v17308: u32 = v17307 as u32;
    let mut v17309: u32 = v17306 ^ v17308;
    let mut v17310: u32 = v17305 ^ 1935318510u32;
    let mut v17311: u64 = v17310 as u64;
    let mut v17312: u64 = v17293.wrapping_add(v17311);
    let mut v17313: u64 = v17312 << 2 as u64;
    let mut v17314: u64 = v17285
        .wrapping_add(13778632172086643700 as u64);
    (*s).v17315 = v17314.wrapping_add(v17313);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, (*s).v17315);
    let mut v17317: u64 = temari_payload_read_sized::<4>(ctx, (*s).v17315);
    let mut v17318: u32 = v17317 as u32;
    let mut v17319: u32 = v17309 ^ v17318;
    let mut v17320: u64 = v17319 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v146, v17320);
    temari_payload_write_sized::<4>(ctx, (*s).v3803, v17278);
    (*s).v17323 = v17277 & 255u32;
    let mut v17324: u32 = (v17277 as u64 >> 8 as u64)
        as u32;
    let mut v17325: u32 = v17324 & 255u32;
    let mut v17326: u64 = v17325 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3466, v17326);
    let mut v17328: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17135 as u64
    } else {
        (v17135 as u64)
            << (24 as u64 & 31 as u64)
            | v17135 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17329: u32 = v17110 ^ v17328;
    let mut v17330: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3450);
    let mut v17331: u32 = v17330 as u32;
    let mut v17332: u32 = (if 4 as u64
        & 31 as u64 == 0 as u64
    {
        v17331 as u64
    } else {
        (v17331 as u64)
            << (4 as u64 & 31 as u64)
            | v17331 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        4 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17333: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v17206 as u64
    } else {
        (v17206 as u64)
            << (12 as u64 & 31 as u64)
            | v17206 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17334: u64 = temari_payload_read_sized::<4>(ctx, (*s).v101);
    let mut v17335: u32 = v17334 as u32;
    let mut v17336: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17335 as u64
    } else {
        (v17335 as u64)
            << (16 as u64 & 31 as u64)
            | v17335 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v17337 = v17329 ^ v17336;
    let mut v17338: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3522);
    let mut v17339: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3514);
    let mut v17340: u64 = v17339 ^ v17338;
    let mut v17341: u32 = v17340 as u32;
    let mut v17342: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17268 as u64
    } else {
        (v17268 as u64)
            << (16 as u64 & 31 as u64)
            | v17268 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17343: u32 = v17333 ^ v17332;
    let mut v17344: u32 = v17343 ^ 2966702446u32;
    let mut v17345: u32 = (if 20 as u64
        & 31 as u64 == 0 as u64
    {
        v17344 as u64
    } else {
        (v17344 as u64)
            << (20 as u64 & 31 as u64)
            | v17344 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        20 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17346: u32 = v17345 ^ v17342;
    (*s).v17347 = v17346 ^ v17341;
    let mut v17348: u64 = (*s).v17347 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3522, v17348);
    let mut v17350: u64 = v17311
        ^ (76561206694905552 as u64);
    let mut v17351: u64 = v17311 << 1 as u64;
    let mut v17352: u64 = v17351
        & (4005556830 as u64);
    (*s).v17353 = v17350.wrapping_sub(v17352);
    let mut v17354: u32 = ((*s).v17337 as u64 >> 8 as u64)
        as u32;
    let mut v17355: u32 = v17354 & 255u32;
    let mut v17356: u32 = v17355 ^ 200u32;
    let mut v17357: u32 = v17356 << 1 as u64;
    let mut v17358: u32 = v17357 & 30u32;
    let mut v17359: u32 = v17356.wrapping_add(607422735u32);
    let mut v17360: u32 = v17359.wrapping_sub(v17358);
    let mut v17361: u32 = v17360 ^ 74452424u32;
    let mut v17362: u32 = v17361 << 1 as u64;
    let mut v17363: u32 = v17362 & 8395622u32;
    let mut v17364: u32 = v17361.wrapping_add(315309491u32);
    let mut v17365: u32 = v17364.wrapping_sub(v17363);
    (*s).v17366 = v17365 ^ 848279971u32;
    (*s).v17367 = (*s).v17366 as u64;
    return 12 as u32;
}

