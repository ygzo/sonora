#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_43ad19_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_43ad19_chunk_7(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_43ad19_state,
) -> u32 {
    let mut v9965: u32 = (*s).v9964 as u32;
    let mut v9966: u32 = (v9965 as u64 >> 16 as u64)
        as u32;
    let mut v9967: u32 = v9966 & 255u32;
    let mut v9968: u32 = v9967 ^ 137u32;
    let mut v9969: u32 = v9968 << 1 as u64;
    let mut v9970: u32 = v9969 & 240u32;
    let mut v9971: u32 = v9968.wrapping_add(2069046648u32);
    let mut v9972: u32 = v9971.wrapping_sub(v9970);
    let mut v9973: u32 = v9972 ^ 466707832u32;
    let mut v9974: u32 = v9973 << 1 as u64;
    let mut v9975: u32 = v9974 & 3221228740u32;
    let mut v9976: u32 = v9973.wrapping_sub(v9975);
    let mut v9977: u32 = v9976.wrapping_add(1652393570u32);
    let mut v9978: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6864);
    let mut v9979: u32 = v9978 as u32;
    let mut v9980: u32 = v9979 ^ 55u32;
    let mut v9981: u32 = v9980 << 1 as u64;
    let mut v9982: u32 = v9981 & 4294967234u32;
    let mut v9983: u32 = v9980.wrapping_add(807660513u32);
    let mut v9984: u32 = v9983.wrapping_sub(v9982);
    let mut v9985: u32 = v9984 ^ 312710592u32;
    let mut v9986: u32 = v9985 << 1 as u64;
    let mut v9987: u32 = v9986 & 1090579406u32;
    let mut v9988: u32 = v9985.wrapping_add(619410919u32);
    let mut v9989: u32 = v9988.wrapping_sub(v9987);
    let mut v9990: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5734);
    let mut v9991: u32 = v9990 as u32;
    let mut v9992: u32 = v9991 ^ 623541347u32;
    let mut v9993: u32 = v9992 << 1 as u64;
    let mut v9994: u32 = v9993 & 810044364u32;
    let mut v9995: u32 = v9992.wrapping_sub(v9994);
    let mut v9996: u32 = v9995.wrapping_add(1484553702u32);
    let mut v9997: u32 = v9996 & 240u32;
    let mut v9998: u32 = v9997 ^ 96u32;
    let mut v9999: u32 = v9998 << 1 as u64;
    let mut v10000: u32 = v9999 & 384u32;
    let mut v10001: u32 = v9998.wrapping_add(1663879369u32);
    let mut v10002: u32 = v10001.wrapping_sub(v10000);
    let mut v10003: u32 = v10002 ^ 556320969u32;
    let mut v10004: u32 = v10003 << 1 as u64;
    let mut v10005: u32 = v10004 & 67639392u32;
    let mut v10006: u32 = v10003.wrapping_add(396782640u32);
    let mut v10007: u32 = v10006.wrapping_sub(v10005);
    let mut v10008: u32 = v9989 ^ 107678604u32;
    let mut v10009: u64 = v10008 as u64;
    let mut v10010: u64 = v10009 << 2 as u64;
    let mut v10011: u64 = v10010.wrapping_add((*s).v9080);
    let mut v10012: u64 = temari_payload_read_sized::<4>(ctx, v10011);
    let mut v10013: u32 = v10012 as u32;
    let mut v10014: u32 = v10013 & 4139988464u32;
    let mut v10015: u32 = v10014 ^ 3019911392u32;
    let mut v10016: u32 = v10015 << 1 as u64;
    let mut v10017: u32 = v10016 & 2777033536u32;
    let mut v10018: u32 = v10015.wrapping_add(3689617320u32);
    let mut v10019: u32 = v10018.wrapping_sub(v10017);
    let mut v10020: u32 = v10019 ^ 1189827944u32;
    let mut v10021: u32 = v10020 << 1 as u64;
    let mut v10022: u32 = v10021 & 805654336u32;
    let mut v10023: u32 = v10020.wrapping_add(404924323u32);
    let mut v10024: u32 = v10023.wrapping_sub(v10022);
    let mut v10025: u32 = v9996 & 15u32;
    let mut v10026: u32 = v9996 << 1 as u64;
    let mut v10027: u32 = v10026 | 4294967289u32;
    let mut v10028: u32 = v10027.wrapping_sub(v10025);
    let mut v10029: u32 = v10028.wrapping_add(1410357699u32);
    let mut v10030: u32 = v10029 ^ 890567607u32;
    let mut v10031: u32 = v10030 << 1 as u64;
    let mut v10032: u32 = v10031 & 3255386362u32;
    let mut v10033: u32 = v10030.wrapping_add(1939734013u32);
    let mut v10034: u32 = v10033.wrapping_sub(v10032);
    let mut v10035: u32 = v10013 & 154978831u32;
    let mut v10036: u32 = v10035 ^ 137922571u32;
    let mut v10037: u32 = v10036 << 1 as u64;
    let mut v10038: u32 = v10037 & 3178524u32;
    let mut v10039: u32 = v10036.wrapping_add(2753056782u32);
    let mut v10040: u32 = v10039.wrapping_sub(v10038);
    let mut v10041: u32 = v10040 ^ 282595534u32;
    let mut v10042: u32 = v10041 << 1 as u64;
    let mut v10043: u32 = v10042 & 1366458584u32;
    let mut v10044: u32 = v10041.wrapping_add(3904454764u32);
    let mut v10045: u32 = v10044.wrapping_sub(v10043);
    let mut v10046: u32 = v10024 ^ v10007;
    let mut v10047: u32 = v10046 ^ 1153665427u32;
    let mut v10048: u32 = v10045 ^ v10034;
    let mut v10049: u32 = v10048 ^ 1189091155u32;
    let mut v10050: u32 = v10047 | v10049;
    let mut v10051: u32 = v10050 << 1 as u64;
    let mut v10052: u32 = v10051 & 2336726466u32;
    let mut v10053: u32 = v10050.wrapping_add(1168363233u32);
    let mut v10054: u32 = v10053.wrapping_sub(v10052);
    let mut v10055: u32 = (*s).v9897 ^ 3199695798u32;
    let mut v10056: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v10055 as u64
    } else {
        (v10055 as u64)
            << (16 as u64 & 31 as u64)
            | v10055 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10057: u32 = v9977 ^ 50316993u32;
    let mut v10058: u64 = v10057 as u64;
    let mut v10059: u64 = v10058 << 2 as u64;
    let mut v10060: u64 = v10059.wrapping_add((*s).v9080);
    let mut v10061: u64 = temari_payload_read_sized::<4>(ctx, v10060);
    let mut v10062: u32 = v10061 as u32;
    let mut v10063: u32 = v10056 ^ v10062;
    let mut v10064: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        (*s).v9963 as u64
    } else {
        ((*s).v9963 as u64)
            << (8 as u64 & 31 as u64)
            | (*s).v9963 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10065: u32 = v10054 ^ 2648478394u32;
    let mut v10066: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v10065 as u64
    } else {
        (v10065 as u64)
            << (24 as u64 & 31 as u64)
            | v10065 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10067: u32 = v10063 ^ v10064;
    let mut v10068: u32 = v10067 ^ v10066;
    let mut v10069: u32 = v10068 ^ v9977;
    let mut v10070: u64 = v10069 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v7006, v10070);
    let mut v10072: u64 = temari_payload_read_sized::<8>(ctx, (*s).v687);
    let mut v10073: u32 = v10072 as u32;
    let mut v10074: u32 = v10073 << 1 as u64;
    let mut v10075: u32 = v10074 ^ 2760904686u32;
    let mut v10076: u32 = v10075 << 1 as u64;
    let mut v10077: u32 = v10076 & 1268390412u32;
    let mut v10078: u32 = v10075.wrapping_sub(v10077);
    let mut v10079: u32 = v10078.wrapping_add(634195207u32);
    let mut v10080: u64 = temari_payload_read_sized::<8>(ctx, (*s).v775);
    let mut v10081: u32 = v10080 as u32;
    let mut v10082: u32 = v10081 ^ 3392625757u32;
    let mut v10083: u64 = v10082 as u64;
    (*s).v10084 = (*s)
        .v6
        .wrapping_add(18446744073709549864 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v10084, v10083);
    let mut v10086: u32 = v10082.wrapping_add(1971546739u32);
    let mut v10087: u32 = v10086 ^ 2599278489u32;
    let mut v10088: u32 = v10086 << 1 as u64;
    let mut v10089: u32 = v10088 & 903589682u32;
    let mut v10090: u32 = v10069 ^ 3021380668u32;
    let mut v10091: u64 = v10090 as u64;
    let mut v10092: u32 = v10087.wrapping_add(1695688807u32);
    let mut v10093: u32 = v10092.wrapping_add(v10089);
    let mut v10094: u32 = v10093.wrapping_add(v10090);
    (*s).v10095 = (*s)
        .v6
        .wrapping_add(18446744073709549848 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v10095, v10091);
    let mut v10097: u32 = v10094 << 1 as u64;
    let mut v10098: u32 = v10097 & 2863811036u32;
    let mut v10099: u32 = v10094.wrapping_sub(v10098);
    let mut v10100: u64 = v10099 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6427, v10100);
    let mut v10102: u32 = v10073 ^ 3527935991u32;
    let mut v10103: u32 = v10102.wrapping_add(4055783808u32);
    let mut v10104: u32 = v10103 ^ 4284448754u32;
    let mut v10105: u32 = v10103 << 1 as u64;
    let mut v10106: u32 = v10105 & 4273930212u32;
    let mut v10107: u32 = v10106.wrapping_add(v10104);
    let mut v10108: u32 = v10079 & 3816600320u32;
    let mut v10109: u32 = v10108 ^ 1700530969u32;
    let mut v10110: u32 = v10107.wrapping_add(v10109);
    let mut v10111: u32 = v10078 << 1 as u64;
    let mut v10112: u32 = v10111.wrapping_add(1268390414u32);
    let mut v10113: u32 = v10112 & 1188651520u32;
    let mut v10114: u32 = v10113 ^ 3177709055u32;
    let mut v10115: u32 = v10110.wrapping_add(v10114);
    let mut v10116: u32 = v10115 << 1 as u64;
    let mut v10117: u32 = v10116.wrapping_add(2032200684u32);
    let mut v10118: u32 = v10117 & 1886002258u32;
    let mut v10119: u32 = (*s).v9627 ^ 3013570248u32;
    let mut v10120: u64 = v10119 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v7826, v10120);
    let mut v10122: u32 = v10115.wrapping_add(4106585119u32);
    let mut v10123: u32 = v10122.wrapping_sub(v10118);
    let mut v10124: u64 = v10123 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v4638, v10124);
    let mut v10126: u32 = v10123 ^ 3351966166u32;
    let mut v10127: u32 = v10119.wrapping_add(1u32);
    let mut v10128: u32 = v10127.wrapping_add(v10126);
    let mut v10129: u32 = v10128 ^ 4122910251u32;
    let mut v10130: u32 = v10128 << 1 as u64;
    let mut v10131: u32 = v10130 & 3950853206u32;
    let mut v10132: u32 = v10131.wrapping_add(v10129);
    let mut v10133: u64 = v10132 as u64;
    let mut v10134: u32 = (*s).v9883 ^ 3614896250u32;
    let mut v10135: u32 = v10134.wrapping_add(143677118u32);
    let mut v10136: u32 = v10135 ^ 2009038054u32;
    let mut v10137: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6397);
    let mut v10138: u32 = v10137 as u32;
    let mut v10139: u32 = v10138 ^ 1869414820u32;
    let mut v10140: u32 = v10135 << 1 as u64;
    let mut v10141: u32 = v10140 & 4018076108u32;
    let mut v10142: u32 = v10139.wrapping_add(2285929242u32);
    let mut v10143: u32 = v10142.wrapping_add(v10136);
    let mut v10144: u32 = v10143.wrapping_add(v10141);
    let mut v10145: u32 = v10144 << 1 as u64;
    let mut v10146: u32 = v10145 & 2448621492u32;
    let mut v10147: u32 = v10144.wrapping_sub(v10146);
    let mut v10148: u64 = v10147 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v4712, v10148);
    let mut v10150: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3364);
    let mut v10151: u64 = v10150 << 1 as u64;
    let mut v10152: u64 = v10151
        & (3501357104 as u64);
    let mut v10153: u64 = v10150.wrapping_sub(v10152);
    let mut v10154: u64 = v10153
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3364, v10154);
    let mut v10156: u64 = temari_payload_read_sized::<4>(ctx, (*s).v897);
    let mut v10157: u32 = v10156 as u32;
    let mut v10158: u32 = v10157 ^ 356026773u32;
    let mut v10159: u32 = v10090.wrapping_add(v10158);
    let mut v10160: u32 = v10159 ^ 2145246971u32;
    let mut v10161: u64 = v10160 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v8924, v10161);
    let mut v10163: u32 = v10159 & 4292730619u32;
    let mut v10164: u64 = v10163 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v8936, v10164);
    let mut v10166: u32 = v10163 << 1 as u64;
    let mut v10167: u32 = v10160.wrapping_add(2149720325u32);
    let mut v10168: u32 = v10167.wrapping_add(v10166);
    let mut v10169: u32 = v10168 ^ 2317648213u32;
    let mut v10170: u32 = v10169 << 1 as u64;
    let mut v10171: u32 = v10170 & 2810278852u32;
    let mut v10172: u32 = v10169.wrapping_add(1405139426u32);
    let mut v10173: u32 = v10172.wrapping_sub(v10171);
    let mut v10174: u64 = v10173 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6399, v10174);
    temari_payload_write_sized::<8>(ctx, (*s).v5734, v10133);
    let mut v10177: u32 = v10132 << 1 as u64;
    let mut v10178: u32 = v10177.wrapping_add(1990378816u32);
    let mut v10179: u32 = v10178 & 4221103320u32;
    let mut v10180: u32 = v10132.wrapping_sub(v10179);
    let mut v10181: u64 = temari_payload_read_sized::<8>(ctx, (*s).v790);
    let mut v10182: u64 = v10181 << 32 as u64;
    let mut v10183: u64 = v10182
        .wrapping_add(18446703172735991808 as u64);
    let mut v10184: u64 = (v10183 as i64 >> 29 as u64)
        as u64;
    let mut v10185: u64 = v10184.wrapping_add((*s).v34);
    let mut v10186: u64 = temari_payload_read_sized::<4>(ctx, v10185);
    let mut v10187: u64 = v10186
        .wrapping_add(2587088218 as u64);
    let mut v10188: u64 = v10187
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5579, v10188);
    let mut v10190: u64 = v10182
        .wrapping_add(18446701600777961472 as u64);
    let mut v10191: u64 = (v10190 as i64 >> 29 as u64)
        as u64;
    let mut v10192: u64 = v10191.wrapping_add((*s).v34);
    let mut v10193: u64 = temari_payload_read_sized::<4>(ctx, v10192);
    let mut v10194: u64 = v10193
        .wrapping_add(2366544970 as u64);
    let mut v10195: u64 = v10194
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6860, v10195);
    let mut v10197: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8835);
    let mut v10198: u64 = v10197
        ^ (4261322740 as u64);
    let mut v10199: u64 = v10197 << 1 as u64;
    let mut v10200: u64 = v10199
        & (4227678184 as u64);
    let mut v10201: u64 = v10200.wrapping_add(v10198);
    let mut v10202: u32 = v10201 as u32;
    let mut v10203: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8844);
    let mut v10204: u32 = v10203 as u32;
    let mut v10205: u32 = v10204 ^ 3382013906u32;
    let mut v10206: u32 = v10205.wrapping_add(2u32);
    let mut v10207: u32 = v10206 ^ 4294967277u32;
    let mut v10208: u32 = v10207.wrapping_add(v10202);
    let mut v10209: u32 = v10206 << 1 as u64;
    let mut v10210: u32 = v10209 & 4294967256u32;
    let mut v10211: u32 = v10208.wrapping_add(v10210);
    let mut v10212: u32 = v10211 << 1 as u64;
    let mut v10213: u32 = v10212.wrapping_add(67289150u32);
    let mut v10214: u32 = v10213 & 2268329392u32;
    let mut v10215: u64 = temari_payload_read_sized::<8>(ctx, (*s).v7001);
    let mut v10216: u64 = v10215 << 2 as u64;
    let mut v10217: u64 = v10216
        & (17179869180 as u64);
    let mut v10218: u64 = v10217 ^ (320 as u64);
    let mut v10219: u64 = v10218.wrapping_add((*s).v9860);
    let mut v10220: u64 = temari_payload_read_sized::<4>(ctx, v10219);
    let mut v10221: u64 = v10220 << 1 as u64;
    let mut v10222: u64 = v10221
        .wrapping_add(110784090 as u64);
    let mut v10223: u64 = v10222
        & (767586194 as u64);
    let mut v10224: u64 = v10220.wrapping_sub(v10223);
    let mut v10225: u32 = v10224 as u32;
    let mut v10226: u32 = v10225.wrapping_add(3123539702u32);
    let mut v10227: u64 = temari_payload_read_sized::<8>(ctx, (*s).v933);
    let mut v10228: u64 = temari_payload_read_sized::<4>(ctx, (*s).v693);
    let mut v10229: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v10230: u64 = v10229
        .wrapping_add(18446744071780628166 as u64);
    let mut v10231: u64 = v10227 << 2 as u64;
    let mut v10232: u64 = v10231
        & (17179869180 as u64);
    let mut v10233: u64 = v10232 ^ (240 as u64);
    let mut v10234: u64 = v10230.wrapping_add(v10233);
    let mut v10235: u64 = temari_payload_read_sized::<4>(ctx, v10234);
    let mut v10236: u64 = v10235 ^ v10228;
    let mut v10237: u32 = v10236 as u32;
    let mut v10238: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6995);
    let mut v10239: u32 = v10238 as u32;
    let mut v10240: u32 = (v10239 as u64 >> 24 as u64)
        as u32;
    let mut v10241: u32 = v10240 & 4u32;
    let mut v10242: u32 = v10240 << 1 as u64;
    let mut v10243: u32 = v10242 & 8u32;
    let mut v10244: u64 = temari_payload_read_sized::<4>(ctx, (*s).v923);
    let mut v10245: u64 = v10244 >> 8 as u64;
    let mut v10246: u64 = v10245 & (16777215 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8835, v10246);
    let mut v10248: u32 = v10245 as u32;
    let mut v10249: u32 = v10248 & 255u32;
    let mut v10250: u32 = v10249 ^ 220u32;
    let mut v10251: u32 = v10250 << 1 as u64;
    let mut v10252: u32 = v10251 & 314u32;
    let mut v10253: u32 = v10250.wrapping_add(1665181u32);
    let mut v10254: u32 = v10253.wrapping_sub(v10252);
    let mut v10255: u32 = v10254 ^ 674971u32;
    let mut v10256: u32 = v10255 << 1 as u64;
    let mut v10257: u32 = v10256 & 135640u32;
    let mut v10258: u32 = v10255.wrapping_add(88459500u32);
    let mut v10259: u32 = v10258.wrapping_sub(v10257);
    let mut v10260: u32 = v10259 ^ 89582638u32;
    let mut v10261: u32 = v10260.wrapping_add(2175613183u32);
    let mut v10262: u32 = v10261 ^ 1526678996u32;
    let mut v10263: u32 = v10261 << 1 as u64;
    let mut v10264: u32 = v10263 & 3053357992u32;
    let mut v10265: u32 = v10240 & 251u32;
    let mut v10266: u32 = v10265 ^ 234u32;
    let mut v10267: u32 = v10266 << 1 as u64;
    let mut v10268: u32 = v10267 & 196u32;
    let mut v10269: u32 = v10266.wrapping_add(359405926u32);
    let mut v10270: u32 = v10269.wrapping_sub(v10268);
    let mut v10271: u32 = v10270 ^ 87824739u32;
    let mut v10272: u32 = v10271 << 1 as u64;
    let mut v10273: u32 = v10272 & 547360366u32;
    let mut v10274: u32 = v10271.wrapping_add(1364571959u32);
    let mut v10275: u32 = v10274.wrapping_sub(v10273);
    let mut v10276: u32 = v10241.wrapping_sub(v10243);
    let mut v10277: u32 = v10276.wrapping_add(272532383u32);
    let mut v10278: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6499);
    let mut v10279: u32 = v10278 as u32;
    let mut v10280: u32 = v10279 ^ 248u32;
    let mut v10281: u32 = v10280 << 1 as u64;
    let mut v10282: u32 = v10281 & 4294967210u32;
    let mut v10283: u32 = v10280.wrapping_add(128619477u32);
    let mut v10284: u32 = v10283.wrapping_sub(v10282);
    let mut v10285: u32 = v10284 ^ 183144445u32;
    let mut v10286: u32 = v10285 << 1 as u64;
    let mut v10287: u32 = v10286 & 310386518u32;
    let mut v10288: u32 = v10285.wrapping_sub(v10287);
    let mut v10289: u32 = v10288.wrapping_add(163934123u32);
    let mut v10290: u32 = v10289 ^ 75854842u32;
    let mut v10291: u32 = v10290 << 1 as u64;
    let mut v10292: u32 = v10291.wrapping_add(711357224u32);
    let mut v10293: u32 = v10292 & 1109038812u32;
    let mut v10294: u32 = v10290.wrapping_add(1983939842u32);
    let mut v10295: u32 = v10294.wrapping_sub(v10293);
    let mut v10296: u32 = v10249 ^ 103u32;
    let mut v10297: u32 = v10296 << 1 as u64;
    let mut v10298: u32 = v10297 & 250u32;
    let mut v10299: u32 = v10296.wrapping_add(3301360253u32);
    let mut v10300: u32 = v10299.wrapping_sub(v10298);
    let mut v10301: u32 = v10300 ^ 1153886972u32;
    let mut v10302: u32 = v10301 << 1 as u64;
    let mut v10303: u32 = v10302 & 21944u32;
    let mut v10304: u32 = v10301.wrapping_add(2652465884u32);
    let mut v10305: u32 = v10304.wrapping_sub(v10303);
    let mut v10306: u32 = v10277 ^ v10275;
    let mut v10307: u32 = v10306 ^ 1362834590u32;
    let mut v10308: u64 = v10307 as u64;
    let mut v10309: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v10310: u64 = v10309
        .wrapping_add(18446744073675450582 as u64);
    let mut v10311: u64 = v10308 << 2 as u64;
    let mut v10312: u64 = v10311.wrapping_add(v10310);
    let mut v10313: u64 = temari_payload_read_sized::<4>(ctx, v10312);
    let mut v10314: u32 = v10313 as u32;
    let mut v10315: u32 = v10226 ^ 951406369u32;
    let mut v10316: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v10315 as u64
    } else {
        (v10315 as u64)
            << (16 as u64 & 31 as u64)
            | v10315 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10317: u32 = v10240 ^ v10314;
    let mut v10318: u32 = v10317 ^ 2850049181u32;
    let mut v10319: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v10318 as u64
    } else {
        (v10318 as u64)
            << (8 as u64 & 31 as u64)
            | v10318 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10320: u32 = v10319 ^ v10316;
    let mut v10321: u32 = v10305 ^ 504971900u32;
    let mut v10322: u64 = v10321 as u64;
    let mut v10323: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v10324: u64 = v10323
        .wrapping_add(18446744072019234897 as u64);
    let mut v10325: u64 = v10322 << 2 as u64;
    let mut v10326: u64 = v10325.wrapping_add(v10324);
    let mut v10327: u64 = temari_payload_read_sized::<4>(ctx, v10326);
    let mut v10328: u32 = v10327 as u32;
    let mut v10329: u32 = v10262.wrapping_add(v10328);
    let mut v10330: u32 = v10329.wrapping_add(v10264);
    let mut v10331: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6408);
    let mut v10332: u32 = v10331 as u32;
    let mut v10333: u32 = v10332 ^ 297133228u32;
    let mut v10334: u32 = v10333 << 1 as u64;
    let mut v10335: u32 = v10334 & 1073743806u32;
    let mut v10336: u32 = v10333.wrapping_add(2133493727u32);
    let mut v10337: u32 = v10336.wrapping_sub(v10335);
    let mut v10338: u32 = v10337 ^ 1596638554u32;
    let mut v10339: u64 = v10338 as u64;
    let mut v10340: u64 = v10339 << 2 as u64;
    let mut v10341: u64 = v10340.wrapping_add(v10230);
    let mut v10342: u64 = temari_payload_read_sized::<4>(ctx, v10341);
    let mut v10343: u32 = v10342 as u32;
    let mut v10344: u32 = v10330 << 1 as u64;
    let mut v10345: u32 = v10344.wrapping_add(1374063206u32);
    let mut v10346: u32 = v10345 & 3153065426u32;
    let mut v10347: u32 = v10295 ^ v10343;
    let mut v10348: u32 = v10347 ^ v10289;
    let mut v10349: u32 = v10348 ^ 3168195890u32;
    let mut v10350: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v10349 as u64
    } else {
        (v10349 as u64)
            << (24 as u64 & 31 as u64)
            | v10349 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10351: u32 = v10320 ^ v10350;
    let mut v10352: u32 = v10244 as u32;
    let mut v10353: u32 = v10352 & 255u32;
    let mut v10354: u32 = v10353 ^ 73u32;
    let mut v10355: u32 = v10354 << 1 as u64;
    let mut v10356: u32 = v10355 & 140u32;
    let mut v10357: u32 = v10354.wrapping_sub(v10356);
    let mut v10358: u32 = v10357.wrapping_add(130773062u32);
    let mut v10359: u32 = v10358 ^ 21724356u32;
    let mut v10360: u32 = v10357 << 1 as u64;
    let mut v10361: u32 = v10360.wrapping_add(261546124u32);
    let mut v10362: u32 = v10361 & 218105380u32;
    let mut v10363: u32 = v10353 ^ 235u32;
    let mut v10364: u32 = v10363 << 1 as u64;
    let mut v10365: u32 = v10364 & 444u32;
    let mut v10366: u32 = v10363.wrapping_add(510174u32);
    let mut v10367: u32 = v10366.wrapping_sub(v10365);
    let mut v10368: u32 = v10367 ^ 215198u32;
    let mut v10369: u32 = v10368 << 1 as u64;
    let mut v10370: u32 = v10369 & 529710u32;
    let mut v10371: u32 = v10368.wrapping_add(911030935u32);
    let mut v10372: u32 = v10371.wrapping_sub(v10370);
    let mut v10373: u32 = v10372 ^ 910801421u32;
    let mut v10374: u32 = v10373.wrapping_add(2175613183u32);
    let mut v10375: u32 = v10374 ^ 2673765855u32;
    let mut v10376: u32 = v10374 << 1 as u64;
    let mut v10377: u32 = v10376 & 1052564414u32;
    let mut v10378: u32 = v10359.wrapping_add(1862083346u32);
    let mut v10379: u32 = v10378.wrapping_sub(v10362);
    let mut v10380: u32 = v10379 ^ 1753034678u32;
    let mut v10381: u64 = v10380 as u64;
    let mut v10382: u64 = v10381 << 2 as u64;
    let mut v10383: u64 = v10382.wrapping_add(v10324);
    let mut v10384: u64 = temari_payload_read_sized::<4>(ctx, v10383);
    let mut v10385: u32 = v10384 as u32;
    let mut v10386: u32 = v10375.wrapping_add(v10385);
    let mut v10387: u32 = v10386.wrapping_add(v10377);
    let mut v10388: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6997);
    let mut v10389: u32 = v10388 as u32;
    let mut v10390: u32 = (v10389 as u64 >> 16 as u64)
        as u32;
    let mut v10391: u32 = v10390 & 255u32;
    let mut v10392: u32 = v10391 ^ 211u32;
    let mut v10393: u32 = v10392 << 1 as u64;
    let mut v10394: u32 = v10393 & 284u32;
    let mut v10395: u32 = v10392.wrapping_add(200501390u32);
    let mut v10396: u32 = v10395.wrapping_sub(v10394);
    let mut v10397: u32 = v10396 ^ 1140551884u32;
    let mut v10398: u32 = v10397 << 1 as u64;
    let mut v10399: u32 = v10398 & 1049094u32;
    let mut v10400: u32 = v10397.wrapping_add(382583043u32);
    let mut v10401: u32 = v10400.wrapping_sub(v10399);
    let mut v10402: u32 = v10391 ^ 116u32;
    let mut v10403: u32 = v10402 << 1 as u64;
    let mut v10404: u32 = v10403 & 88u32;
    let mut v10405: u32 = v10402.wrapping_add(1123593772u32);
    let mut v10406: u32 = v10405.wrapping_sub(v10404);
    let mut v10407: u32 = v10406 ^ 872181581u32;
    let mut v10408: u32 = v10407 << 1 as u64;
    let mut v10409: u32 = v10408 & 525658u32;
    let mut v10410: u32 = v10407.wrapping_add(39258797u32);
    let mut v10411: u32 = v10410.wrapping_sub(v10409);
    let mut v10412: u32 = v10411 ^ 1934871400u32;
    let mut v10413: u32 = v10412.wrapping_add(2175613183u32);
    let mut v10414: u32 = v10413 ^ 2414820671u32;
    let mut v10415: u32 = v10413 << 1 as u64;
    let mut v10416: u32 = v10415 & 534674046u32;
    let mut v10417: u32 = v10401 ^ 1590024476u32;
    let mut v10418: u64 = v10417 as u64;
    let mut v10419: u64 = v10418 << 2 as u64;
    let mut v10420: u64 = v10419.wrapping_add(v10324);
    let mut v10421: u64 = temari_payload_read_sized::<4>(ctx, v10420);
    let mut v10422: u32 = v10421 as u32;
    let mut v10423: u32 = v10414.wrapping_add(v10422);
    let mut v10424: u32 = v10423.wrapping_add(v10416);
    let mut v10425: u32 = v10387 << 1 as u64;
    let mut v10426: u32 = v10425.wrapping_add(1227373136u32);
    let mut v10427: u32 = v10426 & 1775255540u32;
    let mut v10428: u32 = v10424 << 1 as u64;
    let mut v10429: u32 = v10428.wrapping_add(3892747152u32);
    let mut v10430: u32 = v10429 & 3513681998u32;
    let mut v10431: u32 = v10424.wrapping_add(1555730927u32);
    let mut v10432: u32 = v10431.wrapping_sub(v10430);
    let mut v10433: u32 = v10351 ^ v10432;
    let mut v10434: u64 = v10433 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v933, v10434);
    let mut v10436: u32 = (v10352 as u64 >> 16 as u64)
        as u32;
    let mut v10437: u32 = v10436 & 255u32;
    let mut v10438: u32 = v10437 ^ 44u32;
    let mut v10439: u32 = (v10352 as u64 >> 15 as u64)
        as u32;
    let mut v10440: u32 = v10439 & 130u32;
    let mut v10441: u32 = v10237 ^ 4102138063u32;
    let mut v10442: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v10441 as u64
    } else {
        (v10441 as u64)
            << (8 as u64 & 31 as u64)
            | v10441 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10443: u32 = v10438.wrapping_sub(v10440);
    let mut v10444: u32 = v10443.wrapping_add(4138284353u32);
    let mut v10445: u32 = v10444 ^ 2141843910u32;
    let mut v10446: u32 = v10445 << 1 as u64;
    let mut v10447: u32 = v10446 & 268468232u32;
    let mut v10448: u32 = v10445.wrapping_add(3161802756u32);
    let mut v10449: u32 = v10448.wrapping_sub(v10447);
    let mut v10450: u32 = v10449 ^ v10442;
    let mut v10451: u32 = v10330.wrapping_add(2263564316u32);
    let mut v10452: u32 = v10451.wrapping_sub(v10346);
    let mut v10453: u32 = v10452 ^ 3058387373u32;
    let mut v10454: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v10453 as u64
    } else {
        (v10453 as u64)
            << (24 as u64 & 31 as u64)
            | v10453 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10455: u32 = v10437 ^ 102u32;
    let mut v10456: u32 = v10455 << 1 as u64;
    let mut v10457: u32 = v10456 & 36u32;
    let mut v10458: u32 = v10455.wrapping_add(104024338u32);
    let mut v10459: u32 = v10458.wrapping_sub(v10457);
    let mut v10460: u32 = v10459 ^ 35740119u32;
    let mut v10461: u32 = v10460 << 1 as u64;
    let mut v10462: u32 = v10461 & 136587958u32;
    let mut v10463: u32 = v10460.wrapping_add(69186907u32);
    let mut v10464: u32 = v10463.wrapping_sub(v10462);
    let mut v10465: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8864);
    let mut v10466: u32 = v10465 as u32;
    let mut v10467: u32 = v10466 ^ 92u32;
    let mut v10468: u32 = v10467 << 1 as u64;
    let mut v10469: u32 = v10468 & 306u32;
    let mut v10470: u32 = v10467.wrapping_add(452073625u32);
    let mut v10471: u32 = v10470.wrapping_sub(v10469);
    let mut v10472: u32 = v10471 ^ 62527507u32;
    let mut v10473: u32 = v10472 << 1 as u64;
    let mut v10474: u32 = v10473 & 277877780u32;
    let mut v10475: u32 = v10472.wrapping_add(1850366474u32);
    let mut v10476: u32 = v10475.wrapping_sub(v10474);
    let mut v10477: u32 = v10466 ^ 182u32;
    let mut v10478: u32 = v10477 << 1 as u64;
    let mut v10479: u32 = v10478 & 4u32;
    let mut v10480: u32 = v10477.wrapping_add(3032834u32);
    let mut v10481: u32 = v10480.wrapping_sub(v10479);
    let mut v10482: u32 = v10481 ^ 1459970u32;
    let mut v10483: u32 = v10482 << 1 as u64;
    let mut v10484: u32 = v10483 & 5270888u32;
    let mut v10485: u32 = v10482.wrapping_add(372094644u32);
    let mut v10486: u32 = v10485.wrapping_sub(v10484);
    let mut v10487: u32 = v10486 ^ 370521634u32;
    let mut v10488: u64 = v10487 as u64;
    let mut v10489: u64 = v10488 << 2 as u64;
    let mut v10490: u64 = v10489.wrapping_add(v10310);
    let mut v10491: u64 = temari_payload_read_sized::<4>(ctx, v10490);
    let mut v10492: u32 = v10491 as u32;
    let mut v10493: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8866);
    let mut v10494: u32 = v10493 as u32;
    let mut v10495: u32 = (v10494 as u64 >> 16 as u64)
        as u32;
    let mut v10496: u32 = v10495 & 255u32;
    let mut v10497: u32 = v10496 ^ 1442783166u32;
    let mut v10498: u32 = v10495 << 1 as u64;
    let mut v10499: u32 = v10498 & 254u32;
    let mut v10500: u32 = v10499 ^ 130u32;
    let mut v10501: u32 = v10496 ^ 121u32;
    let mut v10502: u32 = v10501 << 1 as u64;
    let mut v10503: u32 = v10502 & 296u32;
    let mut v10504: u32 = v10501.wrapping_add(1063342484u32);
    let mut v10505: u32 = v10504.wrapping_sub(v10503);
    let mut v10506: u32 = v10505 ^ 457216412u32;
    let mut v10507: u32 = v10506 << 1 as u64;
    let mut v10508: u32 = v10507 & 1212267242u32;
    let mut v10509: u32 = v10506.wrapping_add(1822874997u32);
    let mut v10510: u32 = v10509.wrapping_sub(v10508);
    let mut v10511: u32 = v10510 ^ 1216814491u32;
    let mut v10512: u64 = v10511 as u64;
    let mut v10513: u64 = v10512 << 2 as u64;
    let mut v10514: u64 = v10513.wrapping_add(v10324);
    let mut v10515: u64 = temari_payload_read_sized::<4>(ctx, v10514);
    let mut v10516: u32 = v10515 as u32;
    let mut v10517: u32 = v10497.wrapping_add(v10516);
    let mut v10518: u32 = v10517.wrapping_add(v10500);
    let mut v10519: u32 = v10518 << 1 as u64;
    let mut v10520: u32 = v10519.wrapping_add(1598114062u32);
    let mut v10521: u32 = v10520 & 1512494368u32;
    let mut v10522: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8868);
    let mut v10523: u32 = v10522 as u32;
    let mut v10524: u32 = (v10523 as u64 >> 24 as u64)
        as u32;
    let mut v10525: u32 = v10524 ^ 1741513166u32;
    let mut v10526: u32 = v10525.wrapping_add(1u32);
    let mut v10527: u32 = v10526 ^ 3180126153u32;
    let mut v10528: u32 = v10524 ^ 6u32;
    let mut v10529: u32 = v10526 << 1 as u64;
    let mut v10530: u32 = v10529 & 1259898770u32;
    let mut v10531: u32 = v10528.wrapping_add(1114841143u32);
    let mut v10532: u32 = v10531.wrapping_add(v10527);
    let mut v10533: u32 = v10532.wrapping_add(v10530);
    let mut v10534: u32 = v10533 << 1 as u64;
    let mut v10535: u32 = v10534 & 1498233024u32;
    let mut v10536: u32 = v10533.wrapping_add(749116512u32);
    let mut v10537: u32 = v10536.wrapping_sub(v10535);
    let mut v10538: u32 = v10537 ^ 3545850782u32;
    let mut v10539: u32 = v10538.wrapping_add(v10528);
    let mut v10540: u32 = v10539 << 1 as u64;
    let mut v10541: u32 = v10540 & 4066750160u32;
    let mut v10542: u32 = v10539.wrapping_add(2033375080u32);
    let mut v10543: u32 = v10542.wrapping_sub(v10541);
    let mut v10544: u32 = v10524 << 2 as u64;
    let mut v10545: u32 = v10544 ^ 704u32;
    let mut v10546: u64 = v10545 as u64;
    let mut v10547: u64 = v10310.wrapping_add(v10546);
    let mut v10548: u64 = temari_payload_read_sized::<4>(ctx, v10547);
    let mut v10549: u32 = v10548 as u32;
    let mut v10550: u32 = v10476 ^ v10492;
    let mut v10551: u32 = v10550 ^ 730538950u32;
    let mut v10552: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v10551 as u64
    } else {
        (v10551 as u64)
            << (16 as u64 & 31 as u64)
            | v10551 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10553: u32 = v10518.wrapping_add(3702787863u32);
    let mut v10554: u32 = v10553.wrapping_sub(v10521);
    let mut v10555: u32 = v10554 ^ v10552;
    let mut v10556: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5438);
    let mut v10557: u32 = v10556 as u32;
    let mut v10558: u32 = v10557 << 1 as u64;
    let mut v10559: u32 = v10558.wrapping_add(1184525914u32);
    let mut v10560: u32 = v10559 & 3308899844u32;
    let mut v10561: u32 = v10557.wrapping_add(99229231u32);
    let mut v10562: u32 = v10561.wrapping_sub(v10560);
    let mut v10563: u32 = v10562 ^ 1265636303u32;
    let mut v10564: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v10563 as u64
    } else {
        (v10563 as u64)
            << (24 as u64 & 31 as u64)
            | v10563 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10565: u32 = v10555 ^ v10564;
    let mut v10566: u32 = v10543 ^ v10549;
    let mut v10567: u32 = v10566 ^ 1497966419u32;
    let mut v10568: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v10567 as u64
    } else {
        (v10567 as u64)
            << (8 as u64 & 31 as u64)
            | v10567 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10569: u32 = v10565 ^ v10568;
    let mut v10570: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3364);
    let mut v10571: u32 = v10570 as u32;
    let mut v10572: u32 = v10571.wrapping_add(1750678552u32);
    let mut v10573: u64 = v10572 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3364, v10573);
    let mut v10575: u32 = v10572 ^ 712952403u32;
    let mut v10576: u64 = v10575 as u64;
    let mut v10577: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6399);
    let mut v10578: u32 = v10577 as u32;
    temari_payload_write_sized::<4>(ctx, (*s).v7063, v10576);
    let mut v10580: u32 = v10575 ^ v10578;
    let mut v10581: u64 = v10580 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6408, v10581);
    let mut v10583: u32 = v10464 ^ 894436u32;
    let mut v10584: u64 = v10583 as u64;
    let mut v10585: u64 = v10584 << 2 as u64;
    let mut v10586: u64 = v10585.wrapping_add(v10310);
    let mut v10587: u64 = temari_payload_read_sized::<4>(ctx, v10586);
    let mut v10588: u32 = v10587 as u32;
    let mut v10589: u32 = v10387.wrapping_add(427572514u32);
    let mut v10590: u32 = v10589.wrapping_sub(v10427);
    let mut v10591: u32 = v10590 ^ 633274230u32;
    let mut v10592: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v10591 as u64
    } else {
        (v10591 as u64)
            << (16 as u64 & 31 as u64)
            | v10591 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10593: u32 = v10450 ^ v10592;
    let mut v10594: u32 = v10593 ^ v10454;
    let mut v10595: u32 = v10594 ^ v10588;
    let mut v10596: u32 = v10595 ^ v10580;
    let mut v10597: u64 = v10596 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5725, v10597);
    let mut v10599: u64 = temari_payload_read_sized::<8>(ctx, (*s).v933);
    let mut v10600: u32 = v10599 as u32;
    let mut v10601: u32 = v10580 ^ v10600;
    let mut v10602: u64 = v10601 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v933, v10602);
    let mut v10604: u32 = v10601 ^ 2301758310u32;
    let mut v10605: u32 = v10596 ^ 135023332u32;
    let mut v10606: u32 = v10604.wrapping_add(v10605);
    let mut v10607: u32 = v10606 << 1 as u64;
    let mut v10608: u32 = v10607.wrapping_add(2u32);
    let mut v10609: u32 = v10608 & 1563013558u32;
    let mut v10610: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5579);
    let mut v10611: u32 = v10610 as u32;
    let mut v10612: u32 = v10611 << 1 as u64;
    let mut v10613: u32 = v10612 & 1847780094u32;
    let mut v10614: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6860);
    let mut v10615: u64 = v10614
        ^ (3553996413 as u64);
    let mut v10616: u64 = v10614 << 1 as u64;
    let mut v10617: u64 = v10616
        & (2813025530 as u64);
    let mut v10618: u64 = v10617.wrapping_add(v10615);
    let mut v10619: u32 = v10618 as u32;
    let mut v10620: u32 = v10606.wrapping_add(781506780u32);
    let mut v10621: u32 = v10620.wrapping_sub(v10609);
    let mut v10622: u64 = v10621 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v7057, v10622);
    let mut v10624: u32 = v10611.wrapping_add(923890047u32);
    let mut v10625: u32 = v10624.wrapping_sub(v10613);
    let mut v10626: u32 = v10625 ^ v10621;
    let mut v10627: u32 = v10626 ^ 428190116u32;
    let mut v10628: u32 = v10627.wrapping_sub(v10619);
    let mut v10629: u32 = v10628 << 1 as u64;
    let mut v10630: u32 = v10629.wrapping_add(2813025530u32);
    let mut v10631: u32 = v10630 & 3030868202u32;
    let mut v10632: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5590);
    let mut v10633: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7070);
    let mut v10634: u64 = v10633 ^ v10632;
    let mut v10635: u32 = v10634 as u32;
    let mut v10636: u32 = v10635 ^ 2945568102u32;
    let mut v10637: u64 = v10636 as u64;
    let mut v10638: u32 = v10636 << 1 as u64;
    let mut v10639: u32 = v10638.wrapping_add(1804547472u32);
    let mut v10640: u32 = v10639 & 4269741590u32;
    temari_payload_write_sized::<8>(ctx, (*s).v7001, v10637);
    let mut v10642: u32 = v10636.wrapping_sub(v10640);
    let mut v10643: u32 = v10642.wrapping_add(889660883u32);
    let mut v10644: u64 = v10643 as u64;
    let mut v10645: u32 = v10180.wrapping_add(958257420u32);
    let mut v10646: u64 = v10645 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6995, v10646);
    let mut v10648: u32 = v10643 ^ v10645;
    let mut v10649: u64 = v10648 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v693, v10649);
    temari_payload_write_sized::<4>(ctx, (*s).v5585, v10644);
    let mut v10652: u32 = v10569 ^ v10648;
    let mut v10653: u64 = v10652 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6855, v10653);
    let mut v10655: u32 = v10628.wrapping_add(774463218u32);
    let mut v10656: u32 = v10655.wrapping_sub(v10631);
    let mut v10657: u32 = v10652 ^ v10656;
    let mut v10658: u64 = v10657 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6997, v10658);
    let mut v10660: u32 = v10657 & 1u32;
    let mut v10661: u32 = 1765852613u32.wrapping_sub(v10660);
    let mut v10662: u32 = v10661 ^ 681347281u32;
    let mut v10663: u32 = v10662 << 1 as u64;
    let mut v10664: u32 = v10663 & 26744874u32;
    let mut v10665: u32 = v10662.wrapping_sub(v10664);
    let mut v10666: u64 = v10665 as u64;
    let mut v10667: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6427);
    let mut v10668: u32 = v10667 as u32;
    let mut v10669: u32 = v10668.wrapping_add(1431905518u32);
    let mut v10670: u64 = v10669 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6427, v10670);
    let mut v10672: u64 = temari_payload_read_sized::<8>(ctx, (*s).v4712);
    let mut v10673: u32 = v10672 as u32;
    let mut v10674: u32 = v10673.wrapping_add(1224310746u32);
    let mut v10675: u64 = v10674 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v4712, v10675);
    let mut v10677: u32 = v10674 ^ v10669;
    let mut v10678: u64 = v10677 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8844, v10678);
    let mut v10680: u32 = v10677 ^ v10643;
    let mut v10681: u64 = v10680 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v761, v10681);
    let mut v10683: u32 = v10211.wrapping_add(1167809271u32);
    let mut v10684: u32 = v10683.wrapping_sub(v10214);
    let mut v10685: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8826);
    let mut v10686: u32 = v10685 as u32;
    let mut v10687: u32 = v10680 ^ v10686;
    let mut v10688: u32 = v10687 ^ 957489171u32;
    let mut v10689: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8821);
    let mut v10690: u32 = v10689 as u32;
    let mut v10691: u32 = v10680 ^ v10690;
    let mut v10692: u32 = v10691 ^ 877188216u32;
    let mut v10693: u64 = temari_payload_read_sized::<8>(ctx, (*s).v7031);
    let mut v10694: u32 = v10684 ^ v10680;
    let mut v10695: u32 = v10694 ^ 1654105938u32;
    temari_payload_write_sized::<8>(ctx, (*s).v928, v10666);
    let mut v10697: u8 = ((v10665
        == 1078211820 as u64 as u32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v10698: u32 = v10693 as u32;
    let mut v10699: u32 = if v10697 as i32 != 0 {
        v10695
    } else {
        v10692
    };
    let mut v10700: u64 = v10699 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v7059, v10700);
    let mut v10702: u32 = v10680 ^ v10698;
    let mut v10703: u32 = v10702 ^ 814817778u32;
    let mut v10704: u32 = if v10697 as i32 != 0 {
        v10692
    } else {
        v10688
    };
    let mut v10705: u64 = v10704 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8821, v10705);
    let mut v10707: u32 = if v10697 as i32 != 0 {
        v10703
    } else {
        v10695
    };
    let mut v10708: u64 = v10707 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6413, v10708);
    let mut v10710: u32 = if v10697 as i32 != 0 {
        v10688
    } else {
        v10703
    };
    let mut v10711: u64 = v10710 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v7031, v10711);
    let mut v10713: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8679);
    let mut v10714: u64 = v10713
        ^ (1502270459 as u64);
    let mut v10715: u64 = v10714 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5581, v10715);
    let mut v10717: u32 = v10714 as u32;
    let mut v10718: u32 = (v10717 as u64 >> 8 as u64)
        as u32;
    let mut v10719: u32 = v10718 & 255u32;
    let mut v10720: u32 = v10719 ^ 148u32;
    let mut v10721: u32 = v10720 << 1 as u64;
    let mut v10722: u32 = v10721 & 322u32;
    let mut v10723: u32 = v10720.wrapping_add(3572729505u32);
    let mut v10724: u32 = v10723.wrapping_sub(v10722);
    let mut v10725: u32 = v10719 ^ 227u32;
    let mut v10726: u32 = v10725 << 1 as u64;
    let mut v10727: u32 = v10726 & 402u32;
    let mut v10728: u32 = v10725.wrapping_add(1648672969u32);
    let mut v10729: u32 = v10728.wrapping_sub(v10727);
    let mut v10730: u32 = v10729 ^ 550355029u32;
    let mut v10731: u32 = v10730 << 1 as u64;
    let mut v10732: u32 = v10731 & 2148553288u32;
    let mut v10733: u32 = v10730.wrapping_sub(v10732);
    let mut v10734: u32 = v10733.wrapping_add(1745529124u32);
    let mut v10735: u32 = v10734 ^ 713271649u32;
    let mut v10736: u32 = v10735 << 1 as u64;
    let mut v10737: u32 = v10736.wrapping_add(711357224u32);
    let mut v10738: u32 = v10737 & 880524202u32;
    let mut v10739: u32 = v10735.wrapping_add(1869682537u32);
    let mut v10740: u32 = v10739.wrapping_sub(v10738);
    let mut v10741: u32 = v10724 ^ 1358153513u32;
    let mut v10742: u32 = v10741 << 1 as u64;
    let mut v10743: u32 = v10742 & 134218932u32;
    let mut v10744: u32 = v10741.wrapping_add(874881626u32);
    let mut v10745: u32 = v10744.wrapping_sub(v10743);
    let mut v10746: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7960);
    let mut v10747: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v10748: u64 = v10747
        .wrapping_add(18446744071780628166 as u64);
    let mut v10749: u32 = v10745 << 2 as u64;
    let mut v10750: u32 = v10749 ^ 3231157444u32;
    let mut v10751: u64 = v10750 as u64;
    let mut v10752: u64 = v10748.wrapping_add(v10751);
    let mut v10753: u64 = temari_payload_read_sized::<4>(ctx, v10752);
    let mut v10754: u32 = v10753 as u32;
    let mut v10755: u32 = v10740 ^ v10754;
    let mut v10756: u32 = v10755 ^ v10734;
    let mut v10757: u64 = v10756 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v923, v10757);
    let mut v10759: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8879);
    let mut v10760: u32 = v10759 as u32;
    let mut v10761: u32 = v10760 ^ 66u32;
    let mut v10762: u32 = v10761 << 1 as u64;
    let mut v10763: u32 = v10762 & 4294967250u32;
    let mut v10764: u32 = v10761.wrapping_add(9067241u32);
    let mut v10765: u32 = v10764.wrapping_sub(v10763);
    let mut v10766: u64 = v10765 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5729, v10766);
    let mut v10768: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5574);
    let mut v10769: u32 = v10768 as u32;
    let mut v10770: u64 = v10768
        & (4294967295 as u64);
    let mut v10771: u32 = v10769 & 255u32;
    let mut v10772: u64 = v10770 >> 16 as u64;
    let mut v10773: u32 = v10772 as u32;
    let mut v10774: u32 = v10773 & 255u32;
    let mut v10775: u32 = v10773 << 1 as u64;
    let mut v10776: u32 = v10771 ^ 143u32;
    let mut v10777: u32 = v10769 << 1 as u64;
    let mut v10778: u32 = v10777 & 96u32;
    let mut v10779: u32 = v10776.wrapping_sub(v10778);
    let mut v10780: u32 = v10779.wrapping_add(1434037296u32);
    let mut v10781: u32 = v10780 ^ 354397296u32;
    let mut v10782: u32 = v10781 << 1 as u64;
    let mut v10783: u32 = v10782 & 2155872320u32;
    let mut v10784: u32 = v10781.wrapping_add(1632176160u32);
    let mut v10785: u32 = v10784.wrapping_sub(v10783);
    let mut v10786: u32 = v10785 ^ 556730382u32;
    let mut v10787: u64 = v10786 as u64;
    let mut v10788: u64 = v10787 << 2 as u64;
    let mut v10789: u64 = v10788.wrapping_add(v10748);
    let mut v10790: u64 = temari_payload_read_sized::<4>(ctx, v10789);
    let mut v10791: u32 = v10774 ^ 39u32;
    let mut v10792: u32 = v10775 & 48u32;
    let mut v10793: u32 = v10791.wrapping_sub(v10792);
    let mut v10794: u32 = v10793.wrapping_add(4218614040u32);
    let mut v10795: u32 = v10794 ^ 1801495308u32;
    let mut v10796: u32 = v10795 << 1 as u64;
    let mut v10797: u32 = v10796 & 538973796u32;
    let mut v10798: u32 = v10795.wrapping_add(3130526514u32);
    let mut v10799: u32 = v10798.wrapping_sub(v10797);
    let mut v10800: u32 = v10799 ^ 713709999u32;
    let mut v10801: u64 = v10800 as u64;
    let mut v10802: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v10803: u64 = v10802
        .wrapping_add(18446744072019234897 as u64);
    let mut v10804: u64 = v10801 << 2 as u64;
    let mut v10805: u64 = v10804.wrapping_add(v10803);
    let mut v10806: u64 = temari_payload_read_sized::<4>(ctx, v10805);
    let mut v10807: u64 = v10770 >> 8 as u64;
    let mut v10808: u32 = v10807 as u32;
    let mut v10809: u32 = v10808 ^ 4230950659u32;
    let mut v10810: u32 = (v10769 as u64 >> 7 as u64)
        as u32;
    let mut v10811: u32 = v10810 & 16760702u32;
    let mut v10812: u32 = v10811 ^ 10592632u32;
    let mut v10813: u32 = v10809.wrapping_add(v10812);
    let mut v10814: u32 = v10813.wrapping_add(65u32);
    let mut v10815: u32 = v10814 & 255u32;
    let mut v10816: u32 = v10815 ^ 4001070431u32;
    let mut v10817: u32 = v10814 << 1 as u64;
    let mut v10818: u32 = v10817 & 190u32;
    let mut v10819: u32 = v10818.wrapping_add(293896865u32);
    let mut v10820: u32 = v10819.wrapping_add(v10816);
    let mut v10821: u64 = v10820 as u64;
    let mut v10822: u64 = v10821
        .wrapping_mul(1374389535 as u64);
    let mut v10823: u64 = v10822 >> 37 as u64;
    let mut v10824: u32 = v10823 as u32;
    let mut v10825: u32 = v10824.wrapping_mul(4294967196u32);
    let mut v10826: u32 = v10825.wrapping_add(v10820);
    let mut v10827: u32 = v10826 ^ 4294438603u32;
    let mut v10828: u32 = v10826 << 1 as u64;
    let mut v10829: u32 = v10814.wrapping_add(v10826);
    let mut v10830: u32 = v10829.wrapping_sub(v10828);
    let mut v10831: u32 = v10828 & 150u32;
    let mut v10832: u32 = v10831.wrapping_add(v10827);
    let mut v10833: u32 = v10830 & 255u32;
    let mut v10834: u32 = v10830 << 1 as u64;
    let mut v10835: u32 = v10834 & 254u32;
    let mut v10836: u32 = v10832.wrapping_add(v10835);
    let mut v10837: u32 = v10833 ^ 2909192063u32;
    let mut v10838: u32 = v10836.wrapping_add(v10837);
    let mut v10839: u32 = v10838 << 1 as u64;
    let mut v10840: u32 = v10839.wrapping_add(625124204u32);
    let mut v10841: u32 = v10840 & 1073544012u32;
    let mut v10842: u32 = v10838.wrapping_sub(v10841);
    let mut v10843: u32 = v10842.wrapping_add(1923075932u32);
    let mut v10844: u32 = v10843 ^ 536771856u32;
    let mut v10845: u64 = v10844 as u64;
    let mut v10846: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v10847: u64 = v10846
        .wrapping_add(18446744073675450582 as u64);
    let mut v10848: u64 = v10845 << 2 as u64;
    let mut v10849: u64 = v10848.wrapping_add(v10847);
    let mut v10850: u64 = temari_payload_read_sized::<4>(ctx, v10849);
    let mut v10851: u64 = v10770 >> 24 as u64;
    let mut v10852: u64 = v10851 << 2 as u64;
    let mut v10853: u64 = v10852 ^ (920 as u64);
    let mut v10854: u64 = v10847.wrapping_add(v10853);
    let mut v10855: u64 = temari_payload_read_sized::<4>(ctx, v10854);
    let mut v10856: u64 = v10855
        & (4278190080 as u64);
    let mut v10857: u64 = v10855 ^ v10851;
    let mut v10858: u32 = v10843 & 191u32;
    let mut v10859: u32 = v10858 ^ 62u32;
    let mut v10860: u32 = v10859 << 1 as u64;
    let mut v10861: u32 = v10860 & 56u32;
    let mut v10862: u32 = v10859.wrapping_add(3589918492u32);
    let mut v10863: u32 = v10862.wrapping_sub(v10861);
    let mut v10864: u32 = v10863 ^ 897443588u32;
    let mut v10865: u32 = v10864 << 1 as u64;
    let mut v10866: u32 = v10865 & 3221242670u32;
    let mut v10867: u32 = v10864.wrapping_add(3863197079u32);
    let mut v10868: u32 = v10867.wrapping_sub(v10866);
    let mut v10869: u32 = v10843 & 3325067584u32;
    let mut v10870: u32 = v10869 ^ 1073708991u32;
    let mut v10871: u32 = v10870 << 1 as u64;
    let mut v10872: u32 = v10871 & 2350907392u32;
    let mut v10873: u32 = v10872 ^ 2640565237u32;
    let mut v10874: u32 = v10870.wrapping_add(2002654726u32);
    let mut v10875: u32 = v10874.wrapping_add(v10873);
    let mut v10876: u32 = v10850 as u32;
    let mut v10877: u32 = v10775 & 222u32;
    let mut v10878: u32 = v10877 ^ 192u32;
    let mut v10879: u32 = v10774 ^ 1593833375u32;
    let mut v10880: u32 = v10806 as u32;
    let mut v10881: u32 = v10879.wrapping_add(v10880);
    let mut v10882: u32 = v10881.wrapping_add(v10878);
    let mut v10883: u32 = v10882 << 1 as u64;
    let mut v10884: u32 = v10883.wrapping_add(1296013614u32);
    let mut v10885: u32 = v10884 & 1158116382u32;
    let mut v10886: u32 = v10790 as u32;
    let mut v10887: u32 = v10771 ^ 205u32;
    let mut v10888: u32 = v10887 << 1 as u64;
    let mut v10889: u32 = v10888 & 180u32;
    let mut v10890: u32 = v10887.wrapping_add(4267306330u32);
    let mut v10891: u32 = v10890.wrapping_sub(v10889);
    let mut v10892: u32 = v10891 ^ 1984032091u32;
    let mut v10893: u32 = v10892 << 1 as u64;
    let mut v10894: u32 = v10893 & 269484064u32;
    let mut v10895: u32 = v10892.wrapping_sub(v10894);
    let mut v10896: u32 = v10895.wrapping_add(4281002000u32);
    let mut v10897: u32 = v10896 ^ 1999825008u32;
    let mut v10898: u32 = v10897 << 1 as u64;
    let mut v10899: u32 = v10898.wrapping_add(2858840872u32);
    let mut v10900: u32 = v10899 & 2541619756u32;
    let mut v10901: u32 = v10897.wrapping_add(2700230314u32);
    let mut v10902: u32 = v10901.wrapping_sub(v10900);
    let mut v10903: u32 = v10746 as u32;
    let mut v10904: u32 = v10903 & 24u32;
    let mut v10905: u32 = v10904 ^ 4294967279u32;
    let mut v10906: u32 = v10905.wrapping_add(20141791u32);
    let mut v10907: u32 = v10906 ^ 1251022u32;
    let mut v10908: u32 = v10907 << 1 as u64;
    let mut v10909: u32 = v10908 & 48u32;
    let mut v10910: u32 = v10907.wrapping_sub(v10909);
    let mut v10911: u32 = v10910.wrapping_add(31u32);
    let mut v10912: u32 = v10911 & 31u32;
    let mut v10913: u32 = v10912 ^ 7u32;
    let mut v10914: u32 = v10756 ^ 403953988u32;
    let mut v10915: u32 = 0u32.wrapping_sub(v10910);
    let mut v10916: u32 = v10915 & 31u32;
    let mut v10917: u32 = ((v10914 as u64) << v10916) as u32;
    let mut v10918: u32 = v10917 << 1 as u64;
    let mut v10919: u32 = v10918 & 1171553544u32;
    let mut v10920: u32 = v10917.wrapping_add(585776772u32);
    let mut v10921: u32 = v10920.wrapping_sub(v10919);
    let mut v10922: u32 = v10921 ^ 585776772u32;
    let mut v10923: u32 = ((v10922 as u64) << v10913) as u32;
    let mut v10924: u64 = v10857 << 32 as u64;
    let mut v10925: u64 = v10924 | v10856;
    let mut v10926: u64 = v10925 >> 24 as u64;
    let mut v10927: u32 = v10926 as u32;
    let mut v10928: u32 = v10927 ^ 2079353632u32;
    let mut v10929: u64 = v10928 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5438, v10929);
    let mut v10931: u32 = v10902 ^ v10886;
    let mut v10932: u32 = v10931 ^ v10896;
    let mut v10933: u32 = v10932 ^ 928236660u32;
    let mut v10934: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v10933 as u64
    } else {
        (v10933 as u64)
            << (16 as u64 & 31 as u64)
            | v10933 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10935: u32 = v10882.wrapping_add(3374548646u32);
    let mut v10936: u32 = v10935.wrapping_sub(v10885);
    let mut v10937: u32 = v10875 ^ v10876;
    let mut v10938: u32 = v10937 ^ v10868;
    let mut v10939: u32 = v10938 ^ 916716741u32;
    let mut v10940: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v10939 as u64
    } else {
        (v10939 as u64)
            << (24 as u64 & 31 as u64)
            | v10939 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v10941: u32 = v10936 ^ v10934;
    let mut v10942: u32 = v10941 ^ v10940;
    let mut v10943: u32 = v10942 ^ v10928;
    let mut v10944: u64 = v10943 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6499, v10944);
    let mut v10946: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8881);
    let mut v10947: u32 = v10946 as u32;
    let mut v10948: u32 = (v10947 as u64 >> 16 as u64)
        as u32;
    let mut v10949: u32 = v10948 & 255u32;
    let mut v10950: u32 = v10949 ^ 229u32;
    let mut v10951: u32 = v10950 << 1 as u64;
    let mut v10952: u32 = v10951 & 432u32;
    let mut v10953: u32 = v10950.wrapping_add(268767192u32);
    let mut v10954: u32 = v10953.wrapping_sub(v10952);
    let mut v10955: u32 = v10954 ^ 1645153240u32;
    let mut v10956: u32 = v10955 << 1 as u64;
    let mut v10957: u32 = v10956 & 1530566u32;
    let mut v10958: u32 = v10955.wrapping_sub(v10957);
    let mut v10959: u32 = v10958.wrapping_add(220966243u32);
    let mut v10960: u32 = v10959 ^ 2132912450u32;
    let mut v10961: u32 = v10960 << 1 as u64;
    let mut v10962: u32 = v10961.wrapping_add(2858840872u32);
    let mut v10963: u32 = v10962 & 3913753660u32;
    let mut v10964: u32 = v10960.wrapping_add(3386297266u32);
    let mut v10965: u32 = v10964.wrapping_sub(v10963);
    let mut v10966: u64 = v10965 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5727, v10966);
    let mut v10968: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8683);
    let mut v10969: u32 = v10968 as u32;
    let mut v10970: u32 = (v10969 as u64 >> 16 as u64)
        as u32;
    let mut v10971: u32 = v10970 & 255u32;
    let mut v10972: u32 = v10971 ^ 203u32;
    let mut v10973: u32 = v10972 << 1 as u64;
    let mut v10974: u32 = v10973 & 62u32;
    let mut v10975: u32 = v10972.wrapping_add(76960543u32);
    let mut v10976: u32 = v10975.wrapping_sub(v10974);
    let mut v10977: u32 = v10976 ^ 16672527u32;
    let mut v10978: u32 = v10977 << 1 as u64;
    let mut v10979: u32 = v10978 & 147878196u32;
    let mut v10980: u32 = v10977.wrapping_add(1417558170u32);
    let mut v10981: u32 = v10980.wrapping_sub(v10979);
    let mut v10982: u32 = v10981 ^ 1343622239u32;
    let mut v10983: u64 = v10982 as u64;
    let mut v10984: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v10985: u64 = v10984
        .wrapping_add(18446744072068163553 as u64);
    let mut v10986: u64 = v10983 << 2 as u64;
    let mut v10987: u64 = v10986.wrapping_add(v10985);
    let mut v10988: u64 = temari_payload_read_sized::<4>(ctx, v10987);
    let mut v10989: u64 = v10988 << 1 as u64;
    let mut v10990: u64 = v10989
        .wrapping_add(110784090 as u64);
    let mut v10991: u64 = v10990 & (72326798 as u64);
    let mut v10992: u64 = v10988
        .wrapping_add(2775910004 as u64);
    let mut v10993: u64 = v10992.wrapping_sub(v10991);
    let mut v10994: u64 = v10993
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5574, v10994);
    let mut v10996: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8870);
    let mut v10997: u32 = v10996 as u32;
    let mut v10998: u32 = (v10997 as u64 >> 24 as u64)
        as u32;
    let mut v10999: u32 = v10998 ^ 174u32;
    let mut v11000: u32 = v10999 << 1 as u64;
    let mut v11001: u32 = v11000.wrapping_add(808u32);
    let mut v11002: u32 = v11001 & 1460u32;
    let mut v11003: u32 = v11002 ^ 3621367807u32;
    let mut v11004: u32 = v10999.wrapping_add(2479252591u32);
    let mut v11005: u32 = v11004.wrapping_add(v11003);
    let mut v11006: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8874);
    let mut v11007: u32 = v11006 as u32;
    let mut v11008: u32 = v11007 ^ 167u32;
    let mut v11009: u32 = v11008 << 1 as u64;
    let mut v11010: u32 = v11009 & 362u32;
    let mut v11011: u32 = v11008.wrapping_add(1048245u32);
    let mut v11012: u32 = v11011.wrapping_sub(v11010);
    let mut v11013: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    (*s).v11014 = v11013
        .wrapping_add(18446744071780628166 as u64);
    let mut v11015: u32 = v10998 << 2 as u64;
    let mut v11016: u32 = v11015 ^ 908u32;
    let mut v11017: u64 = v11016 as u64;
    let mut v11018: u64 = (*s).v11014.wrapping_add(v11017);
    let mut v11019: u64 = temari_payload_read_sized::<4>(ctx, v11018);
    let mut v11020: u32 = v11019 as u32;
    let mut v11021: u32 = v11012 ^ 5501597u32;
    let mut v11022: u32 = v11021 << 1 as u64;
    let mut v11023: u32 = v11022 & 2722u32;
    let mut v11024: u32 = v11021.wrapping_add(1392596305u32);
    let mut v11025: u32 = v11024.wrapping_sub(v11023);
    let mut v11026: u32 = v10760 ^ 73u32;
    let mut v11027: u32 = v11026 << 1 as u64;
    let mut v11028: u32 = v11027 & 4294967174u32;
    let mut v11029: u32 = v11026.wrapping_add(76326851u32);
    let mut v11030: u32 = v11029.wrapping_sub(v11028);
    let mut v11031: u32 = v11030 ^ 294430407u32;
    let mut v11032: u32 = v11031 << 1 as u64;
    let mut v11033: u32 = v11032 & 570448602u32;
    let mut v11034: u32 = v11031.wrapping_sub(v11033);
    let mut v11035: u32 = v11034.wrapping_add(1362177389u32);
    let mut v11036: u32 = v11007 ^ 57u32;
    let mut v11037: u32 = v11036 << 1 as u64;
    let mut v11038: u32 = v11037 & 300u32;
    let mut v11039: u32 = v11036.wrapping_add(32375958u32);
    let mut v11040: u32 = v11039.wrapping_sub(v11038);
    let mut v11041: u32 = v11040 ^ 82511540u32;
    let mut v11042: u32 = v11041 << 1 as u64;
    let mut v11043: u32 = v11042 & 134744728u32;
    let mut v11044: u32 = v11041.wrapping_add(237278540u32);
    let mut v11045: u32 = v11044.wrapping_sub(v11043);
    let mut v11046: u32 = v11025 ^ 1398626717u32;
    let mut v11047: u32 = v11046.wrapping_add(2175613183u32);
    let mut v11048: u32 = v11047 ^ 3078584125u32;
    let mut v11049: u32 = v11045 ^ 186750794u32;
    let mut v11050: u64 = v11049 as u64;
    let mut v11051: u64 = v11050 << 2 as u64;
    let mut v11052: u64 = v11051.wrapping_add(v10803);
    let mut v11053: u64 = temari_payload_read_sized::<4>(ctx, v11052);
    let mut v11054: u32 = v11053 as u32;
    let mut v11055: u32 = v11048.wrapping_add(v11054);
    let mut v11056: u32 = v11035 ^ 1144073384u32;
    let mut v11057: u32 = v11056 << 1 as u64;
    let mut v11058: u32 = v11057.wrapping_add(2858840872u32);
    let mut v11059: u32 = v11058 & 3274220336u32;
    let mut v11060: u32 = v11056.wrapping_add(3066530604u32);
    let mut v11061: u32 = v11060.wrapping_sub(v11059);
    let mut v11062: u32 = v11047 << 1 as u64;
    let mut v11063: u32 = v11062 & 1862200954u32;
    let mut v11064: u32 = v11055.wrapping_add(v11063);
    let mut v11065: u32 = v11064 << 1 as u64;
    let mut v11066: u32 = v11065.wrapping_add(2565220244u32);
    let mut v11067: u32 = v11066 & 3314908738u32;
    let mut v11068: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5729);
    let mut v11069: u32 = v11068 as u32;
    let mut v11070: u32 = v11069 ^ 1329902u32;
    let mut v11071: u32 = v11070 << 1 as u64;
    let mut v11072: u32 = v11071 & 3408282u32;
    let mut v11073: u32 = v11070.wrapping_add(1782287565u32);
    let mut v11074: u32 = v11073.wrapping_sub(v11072);
    let mut v11075: u32 = v11074 ^ 1789238349u32;
    let mut v11076: u64 = v11075 as u64;
    let mut v11077: u64 = v11076 << 2 as u64;
    let mut v11078: u64 = v11077.wrapping_add((*s).v11014);
    let mut v11079: u64 = temari_payload_read_sized::<4>(ctx, v11078);
    let mut v11080: u32 = v11079 as u32;
    let mut v11081: u32 = v10923 << 1 as u64;
    let mut v11082: u32 = v11081 & 3613661122u32;
    let mut v11083: u32 = v10923.wrapping_add(1806830561u32);
    let mut v11084: u32 = v11083.wrapping_sub(v11082);
    let mut v11085: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5581);
    let mut v11086: u32 = v11085 as u32;
    let mut v11087: u32 = v11086 ^ 236u32;
    let mut v11088: u32 = v11087 << 1 as u64;
    let mut v11089: u32 = v11088 & 4294967172u32;
    let mut v11090: u32 = v11087.wrapping_add(2375450306u32);
    let mut v11091: u32 = v11090.wrapping_sub(v11089);
    let mut v11092: u32 = v11091 ^ 212889306u32;
    let mut v11093: u32 = v11092 << 1 as u64;
    let mut v11094: u32 = v11093 & 34349162u32;
    let mut v11095: u32 = v11092.wrapping_add(2513948725u32);
    let mut v11096: u32 = v11095.wrapping_sub(v11094);
    let mut v11097: u32 = v11096 ^ 351387665u32;
    let mut v11098: u64 = v11097 as u64;
    let mut v11099: u64 = v11098 << 2 as u64;
    let mut v11100: u64 = v11099.wrapping_add(v10985);
    let mut v11101: u64 = temari_payload_read_sized::<4>(ctx, v11100);
    let mut v11102: u32 = v11101 as u32;
    let mut v11103: u32 = v11102 << 1 as u64;
    let mut v11104: u32 = v11103.wrapping_add(1184525914u32);
    let mut v11105: u32 = v11104 & 3656044646u32;
    let mut v11106: u32 = v11102.wrapping_add(272801632u32);
    let mut v11107: u32 = v11106.wrapping_sub(v11105);
    let mut v11108: u32 = (v10969 as u64 >> 24 as u64)
        as u32;
    let mut v11109: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v11110: u32 = v11108 << 2 as u64;
    let mut v11111: u32 = v11110 ^ 424u32;
    let mut v11112: u64 = v11111 as u64;
    let mut v11113: u64 = v11112
        .wrapping_add(18446744073675450582 as u64);
    let mut v11114: u64 = v11113.wrapping_add(v11109);
    let mut v11115: u64 = temari_payload_read_sized::<4>(ctx, v11114);
    let mut v11116: u32 = v11115 as u32;
    let mut v11117: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5590);
    let mut v11118: u32 = v11117 as u32;
    let mut v11119: u32 = v11118 ^ 3250616838u32;
    let mut v11120: u64 = v11119 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5581, v11120);
    let mut v11122: u32 = v10943 ^ v11119;
    let mut v11123: u64 = v11122 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6857, v11123);
    let mut v11125: u32 = v11122 ^ 2339062036u32;
    let mut v11126: u64 = v11125 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6864, v11126);
    let mut v11128: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5585);
    let mut v11129: u32 = v11128 as u32;
    (*s).v11130 = v11125 ^ v11129;
    let mut v11131: u32 = v11108 ^ v11116;
    let mut v11132: u32 = v11131 ^ 4200948699u32;
    let mut v11133: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v11132 as u64
    } else {
        (v11132 as u64)
            << (8 as u64 & 31 as u64)
            | v11132 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11134: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5574);
    let mut v11135: u32 = v11134 as u32;
    let mut v11136: u32 = v11107 ^ 980177247u32;
    let mut v11137: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11136 as u64
    } else {
        (v11136 as u64)
            << (16 as u64 & 31 as u64)
            | v11136 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11138: u64 = temari_payload_read_sized::<4>(ctx, (*s).v923);
    let mut v11139: u32 = v11138 as u32;
    let mut v11140: u32 = (v11139 as u64 >> 8 as u64)
        as u32;
    let mut v11141: u32 = v11005 ^ v11020;
    let mut v11142: u32 = v11141 ^ v10998;
    let mut v11143: u32 = v11142 ^ 3856779993u32;
    let mut v11144: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v11143 as u64
    } else {
        (v11143 as u64)
            << (8 as u64 & 31 as u64)
            | v11143 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11145: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5727);
    let mut v11146: u32 = v11145 as u32;
    let mut v11147: u32 = v10959 ^ 2132912399u32;
    let mut v11148: u64 = v11147 as u64;
    let mut v11149: u64 = v11148 << 2 as u64;
    let mut v11150: u64 = v11149.wrapping_add((*s).v11014);
    let mut v11151: u64 = temari_payload_read_sized::<4>(ctx, v11150);
    let mut v11152: u32 = v11151 as u32;
    let mut v11153: u32 = v11061 ^ v11080;
    let mut v11154: u32 = v11153 ^ v11035;
    let mut v11155: u32 = v11154 ^ 2497496454u32;
    let mut v11156: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v11155 as u64
    } else {
        (v11155 as u64)
            << (24 as u64 & 31 as u64)
            | v11155 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11157: u32 = v11064.wrapping_add(792580843u32);
    let mut v11158: u32 = v11157.wrapping_sub(v11067);
    let mut v11159: u32 = v11158 ^ 673422027u32;
    let mut v11160: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11159 as u64
    } else {
        (v11159 as u64)
            << (16 as u64 & 31 as u64)
            | v11159 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11161: u32 = v11084 ^ v11133;
    let mut v11162: u32 = v11161 ^ v11137;
    let mut v11163: u32 = v11162 ^ v11135;
    let mut v11164: u32 = v11163 ^ v11140;
    let mut v11165: u32 = v11164 ^ (*s).v11130;
    (*s).v11166 = v11165 ^ 3662363203u32;
    let mut v11167: u32 = v11144 ^ v11156;
    let mut v11168: u32 = v11167 ^ v11146;
    let mut v11169: u32 = v11168 ^ v11152;
    let mut v11170: u32 = v11169 ^ v11160;
    let mut v11171: u32 = v11170 ^ v10959;
    let mut v11172: u32 = v11171 ^ (*s).v11130;
    let mut v11173: u32 = v11172 ^ 2172914869u32;
    let mut v11174: u64 = temari_payload_read_sized::<8>(ctx, (*s).v928);
    let mut v11175: u64 = v11174
        & (4294967295 as u64);
    (*s).v11176 = ((v11175 == (1078211820 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v11177: u64 = (*s).v11130 as u64;
    let mut v11178: u32 = if (*s).v11176 as i32 != 0 {
        v11173
    } else {
        (*s).v11166
    };
    let mut v11179: u64 = v11178 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8683, v11179);
    let mut v11181: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8733);
    let mut v11182: u32 = v11181 as u32;
    let mut v11183: u32 = v11182 ^ 159u32;
    let mut v11184: u32 = v11183 << 1 as u64;
    let mut v11185: u32 = v11184 & 374u32;
    let mut v11186: u32 = v11183.wrapping_add(937856955u32);
    let mut v11187: u32 = v11186.wrapping_sub(v11185);
    let mut v11188: u32 = v11187 ^ 535079355u32;
    let mut v11189: u32 = v11188 << 1 as u64;
    let mut v11190: u32 = v11189 & 296350u32;
    let mut v11191: u32 = v11188.wrapping_add(1460093647u32);
    let mut v11192: u32 = v11191.wrapping_sub(v11190);
    let mut v11193: u32 = v11182 ^ 184u32;
    let mut v11194: u32 = v11193 << 1 as u64;
    let mut v11195: u32 = v11194 & 336u32;
    let mut v11196: u32 = v11193.wrapping_add(414242728u32);
    let mut v11197: u32 = v11196.wrapping_sub(v11195);
    let mut v11198: u32 = v11197 ^ 162037547u32;
    let mut v11199: u32 = v11198 << 1 as u64;
    let mut v11200: u32 = v11199 & 573669264u32;
    let mut v11201: u32 = v11198.wrapping_add(899399624u32);
    let mut v11202: u32 = v11201.wrapping_sub(v11200);
    let mut v11203: u32 = v11192 ^ 2131059819u32;
    let mut v11204: u32 = v11203.wrapping_add(2175613183u32);
    let mut v11205: u32 = v11204 ^ 3895721959u32;
    let mut v11206: u32 = v11202 ^ 612571030u32;
    let mut v11207: u64 = v11206 as u64;
    let mut v11208: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    (*s).v11209 = v11208
        .wrapping_add(18446744072019234897 as u64);
    let mut v11210: u64 = v11207 << 2 as u64;
    let mut v11211: u64 = v11210.wrapping_add((*s).v11209);
    let mut v11212: u64 = temari_payload_read_sized::<4>(ctx, v11211);
    let mut v11213: u32 = v11212 as u32;
    let mut v11214: u32 = v11205.wrapping_add(v11213);
    let mut v11215: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8694);
    let mut v11216: u32 = v11215 as u32;
    let mut v11217: u32 = v11216 ^ 190u32;
    let mut v11218: u32 = v11217 << 1 as u64;
    let mut v11219: u32 = v11218 & 340u32;
    let mut v11220: u32 = v11217.wrapping_add(1455758250u32);
    let mut v11221: u32 = v11220.wrapping_sub(v11219);
    let mut v11222: u32 = v11204 << 1 as u64;
    let mut v11223: u32 = v11222 & 3496476622u32;
    let mut v11224: u32 = v11214.wrapping_add(v11223);
    let mut v11225: u32 = v11224 << 1 as u64;
    let mut v11226: u32 = v11225.wrapping_add(930944576u32);
    let mut v11227: u32 = v11226 & 4058100678u32;
    let mut v11228: u32 = v11216 ^ 77u32;
    let mut v11229: u32 = v11228 << 1 as u64;
    let mut v11230: u32 = v11229 & 130u32;
    let mut v11231: u32 = v11228.wrapping_add(35497281u32);
    let mut v11232: u32 = v11231.wrapping_sub(v11230);
    let mut v11233: u32 = v11232 ^ 1942852u32;
    let mut v11234: u32 = v11233 << 1 as u64;
    let mut v11235: u32 = v11234 & 498u32;
    let mut v11236: u32 = v11233.wrapping_sub(v11235);
    let mut v11237: u32 = v11236.wrapping_add(1967046905u32);
    let mut v11238: u32 = v11237 << 1 as u64;
    let mut v11239: u32 = v11238 ^ 4001202630u32;
    let mut v11240: u32 = v11239 << 1 as u64;
    let mut v11241: u32 = v11240 & 3798430868u32;
    let mut v11242: u32 = v11239.wrapping_add(1899215434u32);
    let mut v11243: u32 = v11242.wrapping_sub(v11241);
    let mut v11244: u32 = v11243 ^ 1899215572u32;
    let mut v11245: u32 = v11237 ^ 4136892499u32;
    let mut v11246: u32 = v11244.wrapping_add(v11245);
    let mut v11247: u32 = v11221 ^ 469310350u32;
    let mut v11248: u32 = v11247 << 1 as u64;
    let mut v11249: u32 = v11248 & 302519258u32;
    let mut v11250: u32 = v11247.wrapping_add(155539949u32);
    let mut v11251: u32 = v11250.wrapping_sub(v11249);
    let mut v11252: u32 = v11246 ^ 3320953820u32;
    let mut v11253: u32 = v11251 ^ 1148803380u32;
    let mut v11254: u64 = v11253 as u64;
    let mut v11255: u64 = v11254 << 2 as u64;
    let mut v11256: u64 = v11255.wrapping_add((*s).v11209);
    let mut v11257: u64 = temari_payload_read_sized::<4>(ctx, v11256);
    let mut v11258: u32 = v11257 as u32;
    let mut v11259: u32 = v11252.wrapping_add(v11258);
    let mut v11260: u32 = v11246 << 1 as u64;
    let mut v11261: u32 = v11260 & 2346940344u32;
    let mut v11262: u32 = v11259.wrapping_add(v11261);
    let mut v11263: u32 = v11262 << 1 as u64;
    let mut v11264: u32 = v11263.wrapping_add(2080480854u32);
    let mut v11265: u32 = v11264 & 3116019022u32;
    let mut v11266: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8714);
    let mut v11267: u32 = v11266 as u32;
    let mut v11268: u32 = v11267 ^ 25u32;
    let mut v11269: u32 = v11268 << 1 as u64;
    let mut v11270: u32 = v11269 & 4294967256u32;
    let mut v11271: u32 = v11268.wrapping_add(3735613164u32);
    let mut v11272: u32 = v11271.wrapping_sub(v11270);
    let mut v11273: u32 = v11272 ^ 1820913636u32;
    let mut v11274: u32 = v11273 << 1 as u64;
    let mut v11275: u32 = v11274 & 67109828u32;
    let mut v11276: u32 = v11273.wrapping_sub(v11275);
    let mut v11277: u32 = v11276.wrapping_add(194549218u32);
    let mut v11278: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8737);
    let mut v11279: u32 = v11278 as u32;
    let mut v11280: u32 = v11279 ^ 233u32;
    let mut v11281: u32 = v11280.wrapping_add(2175613183u32);
    let mut v11282: u32 = v11281 ^ 2112616184u32;
    let mut v11283: u64 = v11278 << 2 as u64;
    let mut v11284: u64 = v11283
        & (17179869180 as u64);
    let mut v11285: u64 = v11284 ^ (732 as u64);
    let mut v11286: u64 = v11285.wrapping_add((*s).v11209);
    let mut v11287: u64 = temari_payload_read_sized::<4>(ctx, v11286);
    let mut v11288: u32 = v11287 as u32;
    let mut v11289: u32 = v11282.wrapping_add(v11288);
    let mut v11290: u32 = v11281 << 1 as u64;
    let mut v11291: u32 = v11290 & 55730672u32;
    let mut v11292: u32 = v11289.wrapping_add(v11291);
    let mut v11293: u32 = v11292 << 1 as u64;
    let mut v11294: u32 = v11293.wrapping_add(202188830u32);
    let mut v11295: u32 = v11294 & 1969698382u32;
    let mut v11296: u32 = v11292.wrapping_add(1085943606u32);
    let mut v11297: u32 = v11296.wrapping_sub(v11295);
    let mut v11298: u32 = v11297 ^ 47045309u32;
    let mut v11299: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v11298 as u64
    } else {
        (v11298 as u64)
            << (8 as u64 & 31 as u64)
            | v11298 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11300: u32 = v11277 ^ 3115881652u32;
    let mut v11301: u32 = v11300 << 1 as u64;
    let mut v11302: u32 = v11301.wrapping_add(2858840872u32);
    let mut v11303: u32 = v11302 & 2856132978u32;
    let mut v11304: u32 = v11300.wrapping_add(2857486925u32);
    let mut v11305: u32 = v11304.wrapping_sub(v11303);
    let mut v11306: u32 = v11267 ^ 232u32;
    let mut v11307: u32 = v11306 << 1 as u64;
    let mut v11308: u32 = v11307 & 4294967224u32;
    let mut v11309: u32 = v11306.wrapping_add(266072540u32);
    let mut v11310: u32 = v11309.wrapping_sub(v11308);
    let mut v11311: u32 = v11310 ^ 91980284u32;
    let mut v11312: u32 = v11311 << 1 as u64;
    let mut v11313: u32 = v11312 & 268455400u32;
    let mut v11314: u32 = v11311.wrapping_add(692856564u32);
    let mut v11315: u32 = v11314.wrapping_sub(v11313);
    let mut v11316: u32 = v11224.wrapping_add(347038979u32);
    let mut v11317: u32 = v11316.wrapping_sub(v11227);
    let mut v11318: u32 = v11317 ^ 2196064345u32;
    let mut v11319: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11318 as u64
    } else {
        (v11318 as u64)
            << (16 as u64 & 31 as u64)
            | v11318 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11320: u32 = v11315 ^ 602691126u32;
    let mut v11321: u64 = v11320 as u64;
    let mut v11322: u64 = v11321 << 2 as u64;
    let mut v11323: u64 = v11322.wrapping_add((*s).v11014);
    let mut v11324: u64 = temari_payload_read_sized::<4>(ctx, v11323);
    let mut v11325: u32 = v11324 as u32;
    temari_payload_write_sized::<4>(ctx, (*s).v8679, v11177);
    let mut v11327: u32 = v11262.wrapping_add(450766290u32);
    let mut v11328: u32 = v11327.wrapping_sub(v11265);
    let mut v11329: u32 = v11328 ^ 592927092u32;
    let mut v11330: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v11329 as u64
    } else {
        (v11329 as u64)
            << (24 as u64 & 31 as u64)
            | v11329 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11331: u32 = v11299 ^ v11325;
    let mut v11332: u32 = v11331 ^ v11305;
    let mut v11333: u32 = v11332 ^ v11319;
    let mut v11334: u32 = v11333 ^ v11330;
    let mut v11335: u32 = v11334 ^ (*s).v11130;
    let mut v11336: u32 = v11335 ^ v11277;
    (*s).v11337 = v11336 ^ 3851015598u32;
    let mut v11338: u32 = if (*s).v11176 as i32 != 0 {
        (*s).v11337
    } else {
        v11173
    };
    let mut v11339: u64 = v11338 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8714, v11339);
    let mut v11341: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8687);
    (*s).v11342 = v11341 as u32;
    let mut v11343: u64 = v11341
        & (4294967295 as u64);
    (*s).v11344 = v11343 ^ (1420145820 as u64);
    (*s).v11345 = (*s).v11344 as u32;
    let mut v11346: u32 = ((*s).v11345 as u64 >> 8 as u64)
        as u32;
    let mut v11347: u32 = v11346 & 255u32;
    let mut v11348: u32 = v11347 ^ 90u32;
    let mut v11349: u32 = ((*s).v11345 as u64 >> 7 as u64)
        as u32;
    let mut v11350: u32 = v11349 & 320u32;
    let mut v11351: u32 = v11347 ^ 149u32;
    let mut v11352: u32 = v11351 << 1 as u64;
    let mut v11353: u32 = v11352 & 12u32;
    let mut v11354: u32 = v11351.wrapping_add(2643635206u32);
    (*s).v11355 = v11354.wrapping_sub(v11353);
    let mut v11356: u32 = v11348.wrapping_sub(v11350);
    let mut v11357: u32 = v11356.wrapping_add(260641952u32);
    (*s).v11358 = v11357 ^ 123799032u32;
    return 8 as u32;
}

