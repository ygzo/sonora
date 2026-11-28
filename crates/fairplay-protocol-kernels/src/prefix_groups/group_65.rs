#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_key_setup_2fe625_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2fe625_chunk_5(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_key_setup_2fe625_state,
) -> u32 {
    let mut v7002: u32 = ((*s).v7001 as u64)
        .wrapping_sub((*s).v7000 as u64) as u32;
    let mut v7003: u32 = v7002 ^ 5031637u32;
    let mut v7004: u32 = v7003 << 1 as u64;
    let mut v7005: u32 = v7004 & 25167886u32;
    let mut v7006: u32 = v7003.wrapping_add(198206471u32);
    let mut v7007: u32 = v7006.wrapping_sub(v7005);
    let mut v7008: u32 = v7007 ^ 187754187u32;
    let mut v7009: u32 = v7008.wrapping_mul(6419u32);
    let mut v7010: u32 = v7009 ^ 3209952750u32;
    let mut v7011: u32 = v7008.wrapping_mul(12838u32);
    let mut v7012: u32 = v7011 & 2124938204u32;
    let mut v7013: u32 = v7010.wrapping_add(1103103288u32);
    let mut v7014: u32 = v7013.wrapping_add(v7012);
    let mut v7015: u64 = v7014 as u64;
    let mut v7016: u64 = v7015
        .wrapping_mul(125400505 as u64);
    let mut v7017: u64 = v7016 >> 40 as u64;
    let mut v7018: u32 = v7017 as u32;
    let mut v7019: u32 = v7018.wrapping_mul(4294958528u32);
    let mut v7020: u32 = v7019.wrapping_add(v7014);
    let mut v7021: u64 = v7020 as u64;
    let mut v7022: u32 = ((*s).v6961 as u64
        ^ (35554842 as u64)) as u32;
    let mut v7023: u32 = v7022 << 1 as u64;
    let mut v7024: u32 = v7023 & 33555158u32;
    let mut v7025: u32 = v7022.wrapping_add(53095787u32);
    let mut v7026: u32 = v7025.wrapping_sub(v7024);
    let mut v7027: u32 = ((*s).v6952 as u64
        ^ (50 as u64)) as u32;
    let mut v7028: u32 = v7027 << 1 as u64;
    let mut v7029: u32 = v7028 & 124u32;
    let mut v7030: u32 = v7027.wrapping_add(2573582910u32);
    let mut v7031: u32 = v7030.wrapping_sub(v7029);
    let mut v7032: u64 = (*s)
        .v10
        .wrapping_add(18446744073709541264 as u64);
    let mut v7033: u64 = prefix_read_sized::<8>(ctx, v7032);
    let mut v7034: u64 = (*s)
        .v10
        .wrapping_add(18446744073709541096 as u64);
    let mut v7035: u64 = prefix_read_sized::<4>(ctx, v7034);
    let mut v7036: u64 = v7035 ^ v7033;
    let mut v7037: u64 = (*s)
        .v10
        .wrapping_add(18446744073709549368 as u64);
    let mut v7038: u64 = prefix_read_sized::<4>(ctx, v7037);
    let mut v7039: u64 = v7036 ^ v7038;
    let mut v7040: u64 = (*s)
        .v10
        .wrapping_add(18446744073709541440 as u64);
    let mut v7041: u64 = prefix_read_sized::<4>(ctx, v7040);
    let mut v7042: u64 = v7039 ^ v7041;
    let mut v7043: u64 = prefix_read_sized::<8>(ctx, (*s).v2324);
    let mut v7044: u64 = (*s).v6993 << 2 as u64;
    let mut v7045: u64 = v7043.wrapping_add(v7044);
    let mut v7046: u64 = prefix_read_sized::<4>(ctx, v7045);
    let mut v7047: u64 = v7042 ^ v7046;
    let mut v7048: u32 = v7031 ^ 291622454u32;
    let mut v7049: u32 = v7048 << 1 as u64;
    let mut v7050: u32 = v7049 & 268960024u32;
    let mut v7051: u32 = v7048.wrapping_add(2369167500u32);
    let mut v7052: u32 = v7051.wrapping_sub(v7050);
    let mut v7053: u64 = v7021 << 2 as u64;
    let mut v7054: u64 = v7053.wrapping_add(v7043);
    let mut v7055: u64 = prefix_read_sized::<4>(ctx, v7054);
    let mut v7056: u64 = v7047 ^ v7055;
    let mut v7057: u32 = v7052 ^ 87207086u32;
    let mut v7058: u32 = v7057.wrapping_mul(6419u32);
    let mut v7059: u32 = v7058 ^ 4157012991u32;
    let mut v7060: u32 = v7057.wrapping_mul(12838u32);
    let mut v7061: u32 = v7060 & 1871575038u32;
    let mut v7062: u32 = v7059.wrapping_add(162628941u32);
    let mut v7063: u32 = v7062.wrapping_add(v7061);
    let mut v7064: u64 = v7063 as u64;
    let mut v7065: u64 = v7064
        .wrapping_mul(125400505 as u64);
    let mut v7066: u64 = v7065 >> 40 as u64;
    let mut v7067: u32 = v7066 as u32;
    let mut v7068: u32 = v7067.wrapping_mul(4294958528u32);
    let mut v7069: u32 = v7068.wrapping_add(v7063);
    let mut v7070: u64 = v7069 as u64;
    let mut v7071: u32 = v7026 ^ 237677843u32;
    let mut v7072: u32 = v7071.wrapping_mul(6419u32);
    let mut v7073: u32 = v7072 ^ 4148640863u32;
    let mut v7074: u32 = v7071.wrapping_mul(12838u32);
    let mut v7075: u32 = v7074 & 1854830782u32;
    let mut v7076: u32 = v7073.wrapping_add(179249484u32);
    let mut v7077: u32 = v7076.wrapping_add(v7075);
    let mut v7078: u64 = v7077 as u64;
    let mut v7079: u64 = v7078
        .wrapping_mul(125400505 as u64);
    let mut v7080: u64 = v7079 >> 40 as u64;
    let mut v7081: u32 = v7080 as u32;
    let mut v7082: u32 = v7081.wrapping_mul(4294958528u32);
    let mut v7083: u32 = v7082.wrapping_add(v7077);
    let mut v7084: u64 = v7083 as u64;
    let mut v7085: u64 = (*s)
        .v10
        .wrapping_add(18446744073709551360 as u64);
    let mut v7086: u64 = prefix_read_sized::<8>(ctx, v7085);
    let mut v7087: u64 = v7086
        .wrapping_add(2845 as u64);
    prefix_write_sized::<1>(ctx, v7087, 13 as u64);
    let mut v7089: u64 = v7070 << 2 as u64;
    let mut v7090: u64 = v7043.wrapping_add(v7089);
    let mut v7091: u64 = prefix_read_sized::<4>(ctx, v7090);
    let mut v7092: u64 = v7056 ^ v7091;
    let mut v7093: u32 = ((*s).v6951 as u64 >> 24 as u64)
        as u32;
    let mut v7094: u32 = v7093 ^ 21u32;
    let mut v7095: u32 = v7094.wrapping_mul(6419u32);
    let mut v7096: u32 = v7095 ^ 3200909287u32;
    let mut v7097: u32 = v7094.wrapping_mul(12838u32);
    let mut v7098: u32 = v7097 & 1310670u32;
    let mut v7099: u32 = v7096.wrapping_add(1113790015u32);
    let mut v7100: u32 = v7099.wrapping_add(v7098);
    let mut v7101: u64 = v7100 as u64;
    let mut v7102: u64 = v7101
        .wrapping_mul(125400505 as u64);
    let mut v7103: u64 = v7102 >> 40 as u64;
    let mut v7104: u32 = v7103 as u32;
    let mut v7105: u32 = v7104.wrapping_mul(4294958528u32);
    let mut v7106: u32 = v7105.wrapping_add(v7100);
    let mut v7107: u64 = v7106 as u64;
    let mut v7108: u64 = v7084 << 2 as u64;
    let mut v7109: u64 = v7108.wrapping_add(v7043);
    let mut v7110: u64 = prefix_read_sized::<4>(ctx, v7109);
    let mut v7111: u64 = v7092 ^ v7110;
    let mut v7112: u64 = v7111 & (4294967295 as u64);
    (*s).v7113 = (*s)
        .v10
        .wrapping_add(18446744073709549968 as u64);
    let mut v7114: u64 = prefix_read_sized::<8>(ctx, (*s).v7113);
    let mut v7115: u64 = (*s)
        .v10
        .wrapping_add(18446744073709546840 as u64);
    let mut v7116: u64 = prefix_read_sized::<4>(ctx, v7115);
    let mut v7117: u64 = v7116 ^ v7114;
    let mut v7118: u64 = (*s)
        .v10
        .wrapping_add(18446744073709549728 as u64);
    let mut v7119: u64 = prefix_read_sized::<4>(ctx, v7118);
    let mut v7120: u64 = v7117 ^ v7119;
    let mut v7121: u64 = (*s)
        .v10
        .wrapping_add(18446744073709545480 as u64);
    let mut v7122: u64 = prefix_read_sized::<4>(ctx, v7121);
    let mut v7123: u64 = v7120 ^ v7122;
    let mut v7124: u64 = v7107 << 2 as u64;
    let mut v7125: u64 = v7043.wrapping_add(v7124);
    let mut v7126: u64 = prefix_read_sized::<4>(ctx, v7125);
    let mut v7127: u64 = v7123 ^ v7126;
    let mut v7128: u64 = prefix_read_sized::<8>(ctx, (*s).v6133);
    let mut v7129: u64 = v7128 & (4294967295 as u64);
    let mut v7130: u64 = v7129 ^ (190 as u64);
    let mut v7131: u64 = v7130 << 1 as u64;
    let mut v7132: u64 = v7131 & (368 as u64);
    let mut v7133: u64 = v7130
        .wrapping_add(131298488 as u64);
    let mut v7134: u64 = v7133.wrapping_sub(v7132);
    let mut v7135: u32 = ((*s).v6940 as u64
        ^ (30 as u64)) as u32;
    let mut v7136: u32 = v7135 << 1 as u64;
    let mut v7137: u32 = v7136 & 90u32;
    let mut v7138: u32 = v7135.wrapping_add(402317613u32);
    let mut v7139: u32 = v7138.wrapping_sub(v7137);
    let mut v7140: u32 = v7139 ^ 2402200589u32;
    let mut v7141: u32 = v7140 << 1 as u64;
    let mut v7142: u32 = v7141 & 833125064u32;
    let mut v7143: u32 = v7140.wrapping_add(4194254180u32);
    let mut v7144: u32 = v7143.wrapping_sub(v7142);
    let mut v7145: u64 = prefix_read_sized::<4>(ctx, (*s).v2261);
    let mut v7146: u32 = v7145 as u32;
    let mut v7147: u32 = (v7146 as u64 >> 16 as u64)
        as u32;
    let mut v7148: u32 = v7147 & 255u32;
    let mut v7149: u32 = v7148 ^ 9u32;
    let mut v7150: u32 = v7149 << 1 as u64;
    let mut v7151: u32 = v7150 & 208u32;
    let mut v7152: u32 = v7149.wrapping_add(32676200u32);
    let mut v7153: u32 = v7152.wrapping_sub(v7151);
    let mut v7154: u32 = v7153 ^ 47487291u32;
    let mut v7155: u32 = v7154 << 1 as u64;
    let mut v7156: u32 = v7155 & 265662u32;
    let mut v7157: u32 = v7154.wrapping_add(144402143u32);
    let mut v7158: u32 = v7157.wrapping_sub(v7156);
    let mut v7159: u32 = v7158 ^ 196962007u32;
    let mut v7160: u32 = v7159.wrapping_mul(6419u32);
    let mut v7161: u32 = v7160 ^ 3470646643u32;
    let mut v7162: u32 = v7159.wrapping_mul(12838u32);
    let mut v7163: u32 = v7162 & 498842342u32;
    let mut v7164: u32 = v7161.wrapping_add(842409395u32);
    let mut v7165: u32 = v7164.wrapping_add(v7163);
    let mut v7166: u64 = v7165 as u64;
    let mut v7167: u64 = v7166
        .wrapping_mul(125400505 as u64);
    let mut v7168: u64 = v7167 >> 40 as u64;
    let mut v7169: u32 = v7168 as u32;
    let mut v7170: u32 = v7169.wrapping_mul(4294958528u32);
    let mut v7171: u32 = v7170.wrapping_add(v7165);
    let mut v7172: u64 = v7171 as u64;
    let mut v7173: u32 = (*s).v6972 as u32;
    let mut v7174: u32 = v7173.wrapping_add(1465756459u32);
    let mut v7175: u32 = v7174 ^ 1331128867u32;
    let mut v7176: u32 = v7175.wrapping_mul(6419u32);
    let mut v7177: u32 = v7176 ^ 1744313854u32;
    let mut v7178: u32 = v7175.wrapping_mul(12838u32);
    let mut v7179: u32 = v7178 & 3488627708u32;
    let mut v7180: u32 = v7179.wrapping_add(2583576493u32);
    let mut v7181: u32 = v7180.wrapping_add(v7177);
    let mut v7182: u64 = v7181 as u64;
    let mut v7183: u64 = v7182
        .wrapping_mul(125400505 as u64);
    let mut v7184: u64 = v7183 >> 40 as u64;
    let mut v7185: u32 = v7184 as u32;
    let mut v7186: u32 = v7185.wrapping_mul(4294958528u32);
    let mut v7187: u32 = v7186.wrapping_add(v7181);
    let mut v7188: u64 = v7187 as u64;
    let mut v7189: u64 = prefix_read_sized::<8>(ctx, (*s).v2389);
    let mut v7190: u64 = v7189
        .wrapping_add(4978 as u64);
    prefix_write_sized::<1>(ctx, v7190, 165 as u64);
    let mut v7192: u64 = prefix_read_sized::<8>(ctx, (*s).v2324);
    let mut v7193: u64 = v7172 << 2 as u64;
    let mut v7194: u64 = v7193.wrapping_add(v7192);
    let mut v7195: u64 = prefix_read_sized::<4>(ctx, v7194);
    let mut v7196: u64 = v7127 ^ v7195;
    let mut v7197: u64 = v7188 << 2 as u64;
    let mut v7198: u64 = v7192.wrapping_add(v7197);
    let mut v7199: u64 = prefix_read_sized::<4>(ctx, v7198);
    let mut v7200: u64 = v7196 ^ v7199;
    let mut v7201: u32 = v7144 ^ 1630236717u32;
    let mut v7202: u32 = v7201.wrapping_mul(6419u32);
    let mut v7203: u32 = v7202 ^ 1861745661u32;
    let mut v7204: u32 = v7201.wrapping_mul(12838u32);
    let mut v7205: u32 = v7204 & 1576007674u32;
    let mut v7206: u32 = v7203.wrapping_add(2457896271u32);
    let mut v7207: u32 = v7206.wrapping_add(v7205);
    let mut v7208: u64 = v7207 as u64;
    let mut v7209: u64 = v7208
        .wrapping_mul(125400505 as u64);
    let mut v7210: u64 = v7209 >> 40 as u64;
    let mut v7211: u32 = v7210 as u32;
    let mut v7212: u32 = v7211.wrapping_mul(4294958528u32);
    let mut v7213: u32 = v7212.wrapping_add(v7207);
    let mut v7214: u64 = v7213 as u64;
    let mut v7215: u32 = ((*s).v6936 as u64 >> 24 as u64)
        as u32;
    let mut v7216: u32 = v7215 ^ 36u32;
    let mut v7217: u32 = v7216.wrapping_mul(6419u32);
    let mut v7218: u32 = v7217 ^ 4284415903u32;
    let mut v7219: u32 = v7216.wrapping_mul(12838u32);
    let mut v7220: u32 = v7219 & 4063038u32;
    let mut v7221: u32 = v7220.wrapping_add(30283399u32);
    let mut v7222: u32 = v7221.wrapping_add(v7218);
    let mut v7223: u64 = v7222 as u64;
    let mut v7224: u64 = v7223
        .wrapping_mul(125400505 as u64);
    let mut v7225: u64 = v7224 >> 40 as u64;
    let mut v7226: u32 = v7225 as u32;
    let mut v7227: u32 = v7226.wrapping_mul(4294958528u32);
    let mut v7228: u32 = v7227.wrapping_add(v7222);
    let mut v7229: u64 = v7228 as u64;
    let mut v7230: u64 = v7189
        .wrapping_add(3582 as u64);
    prefix_write_sized::<1>(ctx, v7230, 188 as u64);
    let mut v7232: u64 = v7214 << 2 as u64;
    let mut v7233: u64 = v7192.wrapping_add(v7232);
    let mut v7234: u64 = prefix_read_sized::<4>(ctx, v7233);
    let mut v7235: u64 = v7200 ^ v7234;
    let mut v7236: u64 = v7235 & (4294967295 as u64);
    (*s).v7237 = (*s)
        .v10
        .wrapping_add(18446744073709550912 as u64);
    let mut v7238: u64 = prefix_read_sized::<8>(ctx, (*s).v7237);
    (*s).v7239 = (*s)
        .v10
        .wrapping_add(18446744073709549904 as u64);
    let mut v7240: u64 = prefix_read_sized::<4>(ctx, (*s).v7239);
    let mut v7241: u64 = v7240 ^ v7238;
    let mut v7242: u64 = (*s)
        .v10
        .wrapping_add(18446744073709549280 as u64);
    let mut v7243: u64 = prefix_read_sized::<4>(ctx, v7242);
    let mut v7244: u64 = v7241 ^ v7243;
    let mut v7245: u64 = prefix_read_sized::<4>(ctx, (*s).v152);
    let mut v7246: u64 = v7244 ^ v7245;
    let mut v7247: u64 = v7229 << 2 as u64;
    let mut v7248: u64 = v7192.wrapping_add(v7247);
    let mut v7249: u64 = prefix_read_sized::<4>(ctx, v7248);
    let mut v7250: u64 = v7246 ^ v7249;
    let mut v7251: u64 = prefix_read_sized::<8>(ctx, (*s).v831);
    let mut v7252: u64 = v7251
        .wrapping_add(486 as u64);
    prefix_write_sized::<1>(ctx, v7252, 79 as u64);
    let mut v7254: u64 = (*s)
        .v10
        .wrapping_add(18446744073709534504 as u64);
    let mut v7255: u64 = prefix_read_sized::<8>(ctx, v7254);
    let mut v7256: u64 = v7255
        .wrapping_add(5864 as u64);
    prefix_write_sized::<1>(ctx, v7256, 156 as u64);
    let mut v7258: u64 = v7189
        .wrapping_add(3438 as u64);
    prefix_write_sized::<1>(ctx, v7258, 240 as u64);
    let mut v7260: u64 = v7189
        .wrapping_add(4265 as u64);
    prefix_write_sized::<1>(ctx, v7260, 189 as u64);
    let mut v7262: u32 = ((*s).v6951 as u64 >> 16 as u64)
        as u32;
    let mut v7263: u32 = v7262 & 255u32;
    let mut v7264: u32 = v7263 ^ 27u32;
    let mut v7265: u32 = v7264 << 1 as u64;
    let mut v7266: u32 = v7265 & 332u32;
    let mut v7267: u32 = v7264.wrapping_add(117162918u32);
    let mut v7268: u32 = v7267.wrapping_sub(v7266);
    let mut v7269: u32 = v7268 ^ 43720836u32;
    let mut v7270: u32 = v7269 << 1 as u64;
    let mut v7271: u32 = v7270 & 8424768u32;
    let mut v7272: u32 = v7269.wrapping_add(29968032u32);
    let mut v7273: u32 = v7272.wrapping_sub(v7271);
    let mut v7274: u32 = v7273 ^ 95004017u32;
    let mut v7275: u32 = v7274.wrapping_mul(6419u32);
    let mut v7276: u32 = v7275 ^ 3958304638u32;
    let mut v7277: u32 = v7274.wrapping_mul(12838u32);
    let mut v7278: u32 = v7277 & 1474158332u32;
    let mut v7279: u32 = v7276.wrapping_add(354751400u32);
    let mut v7280: u32 = v7279.wrapping_add(v7278);
    let mut v7281: u64 = v7280 as u64;
    let mut v7282: u64 = v7281
        .wrapping_mul(125400505 as u64);
    let mut v7283: u64 = v7282 >> 40 as u64;
    let mut v7284: u32 = v7283 as u32;
    let mut v7285: u32 = v7284.wrapping_mul(4294958528u32);
    let mut v7286: u32 = v7285.wrapping_add(v7280);
    let mut v7287: u64 = v7286 as u64;
    let mut v7288: u64 = v7287 << 2 as u64;
    let mut v7289: u64 = v7192.wrapping_add(v7288);
    let mut v7290: u64 = prefix_read_sized::<4>(ctx, v7289);
    let mut v7291: u64 = v7250 ^ v7290;
    let mut v7292: u32 = ((*s).v6977 as u64
        ^ (2355334141 as u64)) as u32;
    let mut v7293: u32 = v7292 << 1 as u64;
    let mut v7294: u32 = v7293 & 50465338u32;
    let mut v7295: u32 = v7292.wrapping_add(1804461341u32);
    let mut v7296: u32 = v7295.wrapping_sub(v7294);
    let mut v7297: u64 = prefix_read_sized::<8>(ctx, (*s).v5070);
    let mut v7298: u32 = v7297 as u32;
    let mut v7299: u32 = v7298 ^ 118u32;
    let mut v7300: u32 = v7299 << 1 as u64;
    let mut v7301: u32 = v7300 & 228u32;
    let mut v7302: u32 = v7299.wrapping_add(281452658u32);
    let mut v7303: u32 = v7302.wrapping_sub(v7301);
    let mut v7304: u32 = v7303 ^ 1086750838u32;
    let mut v7305: u32 = v7304 << 1 as u64;
    let mut v7306: u32 = v7305 & 986u32;
    let mut v7307: u32 = v7304.wrapping_add(107315693u32);
    let mut v7308: u32 = v7307.wrapping_sub(v7306);
    let mut v7309: u64 = prefix_read_sized::<8>(ctx, (*s).v2389);
    let mut v7310: u64 = v7309
        .wrapping_add(5949 as u64);
    prefix_write_sized::<1>(ctx, v7310, 125 as u64);
    let mut v7312: u64 = v7309
        .wrapping_add(912 as u64);
    prefix_write_sized::<1>(ctx, v7312, 174 as u64);
    let mut v7314: u32 = v7308 ^ 1449501087u32;
    let mut v7315: u32 = v7314.wrapping_mul(6419u32);
    let mut v7316: u32 = v7315 ^ 936326655u32;
    let mut v7317: u32 = v7314.wrapping_mul(12838u32);
    let mut v7318: u32 = v7317 & 1872653310u32;
    let mut v7319: u32 = v7316.wrapping_add(3383315277u32);
    let mut v7320: u32 = v7319.wrapping_add(v7318);
    let mut v7321: u64 = v7320 as u64;
    let mut v7322: u64 = v7321
        .wrapping_mul(125400505 as u64);
    let mut v7323: u64 = v7322 >> 40 as u64;
    let mut v7324: u32 = v7323 as u32;
    let mut v7325: u32 = v7324.wrapping_mul(4294958528u32);
    let mut v7326: u32 = v7325.wrapping_add(v7320);
    let mut v7327: u64 = v7326 as u64;
    let mut v7328: u64 = v7134 & (4294967295 as u64);
    let mut v7329: u64 = v7328 ^ (64189994 as u64);
    let mut v7330: u64 = v7329 << 1 as u64;
    let mut v7331: u64 = v7330 & (948 as u64);
    let mut v7332: u64 = v7329.wrapping_sub(v7331);
    let mut v7333: u64 = prefix_read_sized::<8>(ctx, (*s).v698);
    let mut v7334: u64 = v7333 ^ (2146951679 as u64);
    let mut v7335: u64 = prefix_read_sized::<8>(ctx, (*s).v4674);
    let mut v7336: u64 = v7335 & (3130366 as u64);
    let mut v7337: u64 = v7336.wrapping_add(v7334);
    let mut v7338: u32 = v7337 as u32;
    let mut v7339: u32 = v7338.wrapping_add(2167747623u32);
    let mut v7340: u64 = v7339 as u64;
    let mut v7341: u64 = v7340
        .wrapping_mul(125400505 as u64);
    let mut v7342: u64 = v7341 >> 40 as u64;
    let mut v7343: u32 = v7342 as u32;
    let mut v7344: u32 = v7343.wrapping_mul(4294958528u32);
    let mut v7345: u32 = v7344.wrapping_add(v7339);
    let mut v7346: u64 = v7345 as u64;
    let mut v7347: u32 = ((*s).v6939 as u64)
        .wrapping_sub((*s).v6944 as u64) as u32;
    let mut v7348: u32 = v7347.wrapping_add(3930284356u32);
    let mut v7349: u32 = v7348 ^ 1782834276u32;
    let mut v7350: u32 = v7349 << 1 as u64;
    let mut v7351: u32 = v7350 & 13158u32;
    let mut v7352: u32 = v7349.wrapping_add(4160051635u32);
    let mut v7353: u32 = v7352.wrapping_sub(v7351);
    let mut v7354: u32 = v7353 ^ 2012601515u32;
    let mut v7355: u32 = v7354.wrapping_mul(6419u32);
    let mut v7356: u32 = v7355 ^ 1844413947u32;
    let mut v7357: u32 = v7354.wrapping_mul(12838u32);
    let mut v7358: u32 = v7357 & 1541344246u32;
    let mut v7359: u32 = v7356.wrapping_add(2468642091u32);
    let mut v7360: u32 = v7359.wrapping_add(v7358);
    let mut v7361: u64 = v7360 as u64;
    let mut v7362: u64 = v7361
        .wrapping_mul(125400505 as u64);
    let mut v7363: u64 = v7362 >> 40 as u64;
    let mut v7364: u32 = v7363 as u32;
    let mut v7365: u32 = v7364.wrapping_mul(4294958528u32);
    let mut v7366: u32 = v7365.wrapping_add(v7360);
    let mut v7367: u64 = v7366 as u64;
    let mut v7368: u64 = prefix_read_sized::<8>(ctx, (*s).v338);
    let mut v7369: u64 = prefix_read_sized::<8>(ctx, (*s).v2324);
    let mut v7370: u64 = v7327 << 2 as u64;
    let mut v7371: u64 = v7370.wrapping_add(v7369);
    let mut v7372: u64 = prefix_read_sized::<4>(ctx, v7371);
    let mut v7373: u64 = v7291 ^ v7372;
    let mut v7374: u32 = v7296 ^ 4262263069u32;
    let mut v7375: u32 = v7374.wrapping_mul(6419u32);
    let mut v7376: u32 = v7375 ^ 3883793394u32;
    let mut v7377: u32 = v7374.wrapping_mul(12838u32);
    let mut v7378: u32 = v7377 & 1325135844u32;
    let mut v7379: u32 = v7376.wrapping_add(444096953u32);
    let mut v7380: u32 = v7379.wrapping_add(v7378);
    let mut v7381: u64 = v7380 as u64;
    let mut v7382: u64 = v7381
        .wrapping_mul(125400505 as u64);
    let mut v7383: u64 = v7382 >> 40 as u64;
    let mut v7384: u32 = v7383 as u32;
    let mut v7385: u32 = v7384.wrapping_mul(4294958528u32);
    let mut v7386: u32 = v7385.wrapping_add(v7380);
    let mut v7387: u64 = v7386 as u64;
    let mut v7388: u64 = v7387 << 2 as u64;
    let mut v7389: u64 = v7369.wrapping_add(v7388);
    let mut v7390: u64 = prefix_read_sized::<4>(ctx, v7389);
    let mut v7391: u64 = v7373 ^ v7390;
    let mut v7392: u64 = v7391 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, (*s).v7237, v7392);
    let mut v7394: u64 = (*s)
        .v10
        .wrapping_add(18446744073709541088 as u64);
    let mut v7395: u64 = prefix_read_sized::<8>(ctx, v7394);
    let mut v7396: u64 = (*s)
        .v10
        .wrapping_add(18446744073709542944 as u64);
    let mut v7397: u64 = prefix_read_sized::<4>(ctx, v7396);
    let mut v7398: u64 = (*s)
        .v10
        .wrapping_add(18446744073709549064 as u64);
    let mut v7399: u64 = prefix_read_sized::<4>(ctx, v7398);
    let mut v7400: u64 = prefix_read_sized::<4>(ctx, (*s).v354);
    let mut v7401: u64 = v7346 << 2 as u64;
    let mut v7402: u64 = v7401.wrapping_add(v7369);
    let mut v7403: u64 = prefix_read_sized::<4>(ctx, v7402);
    let mut v7404: u64 = v7367 << 2 as u64;
    let mut v7405: u64 = v7369.wrapping_add(v7404);
    let mut v7406: u64 = prefix_read_sized::<4>(ctx, v7405);
    let mut v7407: u32 = v7332 as u32;
    let mut v7408: u32 = v7407.wrapping_add(567321050u32);
    let mut v7409: u32 = v7408 ^ 634430426u32;
    let mut v7410: u32 = v7409.wrapping_mul(6419u32);
    let mut v7411: u32 = v7410 ^ 1610054655u32;
    let mut v7412: u32 = v7409.wrapping_mul(12838u32);
    let mut v7413: u32 = v7412 & 3220109310u32;
    let mut v7414: u32 = v7413.wrapping_add(2717835692u32);
    let mut v7415: u32 = v7414.wrapping_add(v7411);
    let mut v7416: u64 = v7415 as u64;
    let mut v7417: u64 = v7416
        .wrapping_mul(125400505 as u64);
    let mut v7418: u64 = v7417 >> 40 as u64;
    let mut v7419: u32 = v7418 as u32;
    let mut v7420: u32 = v7419.wrapping_mul(4294958528u32);
    let mut v7421: u32 = v7420.wrapping_add(v7415);
    let mut v7422: u64 = v7421 as u64;
    let mut v7423: u64 = v7422 << 2 as u64;
    let mut v7424: u64 = v7369.wrapping_add(v7423);
    let mut v7425: u64 = prefix_read_sized::<4>(ctx, v7424);
    let mut v7426: u64 = v7112 >> 16 as u64;
    prefix_write_sized::<4>(ctx, (*s).v4674, v7426);
    let mut v7428: u64 = v7236 >> 24 as u64;
    prefix_write_sized::<4>(ctx, (*s).v1181, v7428);
    let mut v7430: u64 = v7236 >> 16 as u64;
    prefix_write_sized::<4>(ctx, (*s).v698, v7430);
    let mut v7432: u64 = v7397 ^ v7395;
    let mut v7433: u64 = v7432 ^ v7399;
    let mut v7434: u64 = v7433 ^ v7400;
    let mut v7435: u64 = v7434 ^ v7403;
    let mut v7436: u64 = v7435 ^ v7406;
    let mut v7437: u64 = v7436 & (2048 as u64);
    let mut v7438: u64 = v7437 ^ (3719601460 as u64);
    let mut v7439: u64 = v7436 << 1 as u64;
    let mut v7440: u64 = v7439 & (4096 as u64);
    let mut v7441: u64 = v7440.wrapping_add(v7438);
    let mut v7442: u64 = v7441
        .wrapping_add(2147483644 as u64);
    let mut v7443: u32 = v7441 as u32;
    let mut v7444: u32 = v7443.wrapping_add(575365836u32);
    let mut v7445: u32 = v7425 as u32;
    let mut v7446: u32 = v7445 ^ 1307564032u32;
    let mut v7447: u32 = v7444 & v7446;
    let mut v7448: u32 = v7447 << 1 as u64;
    let mut v7449: u32 = v7448 & 3717189632u32;
    let mut v7450: u8 = ((v7447 == v7449) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v7451: u32 = v7436 as u32;
    let mut v7452: u32 = v7451 & 4294965247u32;
    let mut v7453: u32 = v7452 ^ 2337780045u32;
    let mut v7454: u32 = v7453 << 1 as u64;
    let mut v7455: u32 = v7454 & 4053967154u32;
    let mut v7456: u32 = v7453.wrapping_add(4174467225u32);
    let mut v7457: u32 = v7456.wrapping_sub(v7455);
    let mut v7458: u32 = v7457 ^ 1825984763u32;
    let mut v7459: u32 = v7458 << 1 as u64;
    let mut v7460: u32 = v7459 & 1365179256u32;
    let mut v7461: u64 = v7112 >> 24 as u64;
    let mut v7462: u64 = (996751972 as u64)
        .wrapping_sub(v7441);
    let mut v7463: u32 = v7368 as u32;
    let mut v7464: u32 = v7463 ^ 233u32;
    let mut v7465: u32 = v7464 << 1 as u64;
    let mut v7466: u32 = v7465 & 310u32;
    let mut v7467: u32 = v7464.wrapping_add(2460984731u32);
    let mut v7468: u32 = v7467.wrapping_sub(v7466);
    let mut v7469: u32 = v7468 ^ 1403753913u32;
    let mut v7470: u32 = v7469 << 1 as u64;
    let mut v7471: u32 = v7470 & 2147494524u32;
    let mut v7472: u32 = v7469.wrapping_add(4208172350u32);
    let mut v7473: u32 = v7472.wrapping_sub(v7471);
    let mut v7474: u32 = v7473 ^ 1003990330u32;
    let mut v7475: u32 = v7474.wrapping_mul(12838u32);
    let mut v7476: u32 = v7475 & 4017088238u32;
    let mut v7477: u32 = v7474.wrapping_mul(6419u32);
    let mut v7478: u32 = v7477 ^ 2008544119u32;
    let mut v7479: u32 = v7478.wrapping_add(2311097813u32);
    let mut v7480: u32 = v7479.wrapping_add(v7476);
    let mut v7481: u64 = v7480 as u64;
    let mut v7482: u64 = v7481
        .wrapping_mul(125400505 as u64);
    let mut v7483: u64 = v7482 >> 40 as u64;
    let mut v7484: u32 = v7483 as u32;
    let mut v7485: u32 = v7484.wrapping_mul(4294958528u32);
    let mut v7486: u32 = v7485.wrapping_add(v7480);
    let mut v7487: u64 = v7486 as u64;
    let mut v7488: u64 = if v7450 as i32 != 0 {
        v7442
    } else {
        v7462
    };
    let mut v7489: u64 = v7488 & (1572142384 as u64);
    let mut v7490: u32 = v7458.wrapping_add(682589628u32);
    let mut v7491: u32 = v7490.wrapping_sub(v7460);
    let mut v7492: u64 = v7487 << 2 as u64;
    let mut v7493: u64 = v7492.wrapping_add(v7369);
    let mut v7494: u64 = prefix_read_sized::<4>(ctx, v7493);
    let mut v7495: u32 = v7494 as u32;
    let mut v7496: u32 = v7491 ^ v7495;
    let mut v7497: u64 = v7425 ^ (1307565876 as u64);
    let mut v7498: u64 = v7489.wrapping_add(v7497);
    let mut v7499: u32 = v7498 as u32;
    let mut v7500: u32 = v7499 << 1 as u64;
    let mut v7501: u32 = v7500.wrapping_add(1150731680u32);
    let mut v7502: u32 = v7501 & 1709334024u32;
    let mut v7503: u32 = v7499.wrapping_add(3577516500u32);
    let mut v7504: u32 = v7503.wrapping_sub(v7502);
    let mut v7505: u32 = v7496 ^ v7504;
    let mut v7506: u64 = v7505 as u64;
    prefix_write_sized::<4>(ctx, (*s).v5070, v7506);
    let mut v7508: u32 = v7505 & 255u32;
    let mut v7509: u32 = (v7505 as u64 >> 8 as u64)
        as u32;
    let mut v7510: u32 = v7509 & 255u32;
    let mut v7511: u64 = prefix_read_sized::<8>(ctx, (*s).v7237);
    let mut v7512: u64 = v7511 & (255 as u64);
    let mut v7513: u64 = v7512 ^ (177 as u64);
    let mut v7514: u32 = v7511 as u32;
    let mut v7515: u32 = (v7514 as u64 >> 8 as u64)
        as u32;
    let mut v7516: u32 = v7515 & 255u32;
    let mut v7517: u64 = v7511 << 1 as u64;
    let mut v7518: u64 = v7517 & (140 as u64);
    let mut v7519: u32 = v7111 as u32;
    let mut v7520: u32 = (v7519 as u64 >> 8 as u64)
        as u32;
    let mut v7521: u32 = v7520 & 255u32;
    let mut v7522: u32 = v7519 & 255u32;
    let mut v7523: u32 = v7235 as u32;
    let mut v7524: u32 = v7523 & 255u32;
    let mut v7525: u64 = v7235 >> 8 as u64;
    let mut v7526: u64 = v7525 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v28, v7526);
    let mut v7528: u32 = v7516 ^ 237u32;
    let mut v7529: u32 = v7528 << 1 as u64;
    let mut v7530: u32 = v7529 & 376u32;
    let mut v7531: u32 = v7528.wrapping_add(18611900u32);
    let mut v7532: u32 = v7531.wrapping_sub(v7530);
    let mut v7533: u32 = v7510 ^ 181u32;
    let mut v7534: u32 = v7533 << 1 as u64;
    let mut v7535: u32 = v7534 & 484u32;
    let mut v7536: u32 = v7533.wrapping_add(1031242226u32);
    let mut v7537: u32 = v7536.wrapping_sub(v7535);
    let mut v7538: u32 = v7521 ^ 245u32;
    let mut v7539: u32 = v7538 << 1 as u64;
    let mut v7540: u32 = v7539 & 238u32;
    let mut v7541: u32 = v7538.wrapping_add(539487863u32);
    let mut v7542: u32 = v7541.wrapping_sub(v7540);
    let mut v7543: u64 = prefix_read_sized::<8>(ctx, (*s).v2389);
    let mut v7544: u64 = v7543
        .wrapping_add(821 as u64);
    prefix_write_sized::<1>(ctx, v7544, 9 as u64);
    let mut v7546: u32 = (v7505 as u64 >> 16 as u64)
        as u32;
    let mut v7547: u32 = v7546 & 255u32;
    let mut v7548: u32 = v7547 ^ 41u32;
    let mut v7549: u32 = v7548 << 1 as u64;
    let mut v7550: u32 = v7549 & 378u32;
    let mut v7551: u32 = v7548.wrapping_add(1643755453u32);
    let mut v7552: u32 = v7551.wrapping_sub(v7550);
    let mut v7553: u32 = v7552 ^ 565272357u32;
    let mut v7554: u32 = v7553 << 1 as u64;
    let mut v7555: u32 = v7554 & 2155875918u32;
    let mut v7556: u32 = v7553.wrapping_add(1299187495u32);
    let mut v7557: u32 = v7556.wrapping_sub(v7555);
    let mut v7558: u32 = v7461 as u32;
    let mut v7559: u32 = v7558 ^ 100u32;
    let mut v7560: u32 = v7559.wrapping_mul(6419u32);
    let mut v7561: u32 = v7560 ^ 4294533111u32;
    let mut v7562: u32 = v7559.wrapping_mul(12838u32);
    let mut v7563: u32 = v7562 & 3325934u32;
    let mut v7564: u32 = v7563.wrapping_add(21815874u32);
    let mut v7565: u32 = v7564.wrapping_add(v7561);
    let mut v7566: u64 = v7565 as u64;
    let mut v7567: u64 = v7566
        .wrapping_mul(125400505 as u64);
    let mut v7568: u64 = v7567 >> 40 as u64;
    let mut v7569: u32 = v7568 as u32;
    let mut v7570: u32 = v7569.wrapping_mul(4294958528u32);
    let mut v7571: u32 = v7570.wrapping_add(v7565);
    let mut v7572: u64 = v7571 as u64;
    let mut v7573: u64 = (*s)
        .v10
        .wrapping_add(18446744073709547784 as u64);
    let mut v7574: u64 = prefix_read_sized::<8>(ctx, v7573);
    let mut v7575: u64 = (*s)
        .v10
        .wrapping_add(18446744073709547016 as u64);
    let mut v7576: u64 = prefix_read_sized::<4>(ctx, v7575);
    let mut v7577: u64 = v7576 ^ v7574;
    let mut v7578: u64 = (*s)
        .v10
        .wrapping_add(18446744073709546224 as u64);
    let mut v7579: u64 = prefix_read_sized::<4>(ctx, v7578);
    let mut v7580: u64 = v7577 ^ v7579;
    let mut v7581: u64 = prefix_read_sized::<4>(ctx, (*s).v186);
    let mut v7582: u64 = v7580 ^ v7581;
    let mut v7583: u64 = prefix_read_sized::<8>(ctx, (*s).v831);
    let mut v7584: u64 = v7583
        .wrapping_add(4491 as u64);
    prefix_write_sized::<1>(ctx, v7584, 75 as u64);
    let mut v7586: u64 = prefix_read_sized::<8>(ctx, (*s).v984);
    let mut v7587: u64 = v7586
        .wrapping_add(2056 as u64);
    prefix_write_sized::<1>(ctx, v7587, 253 as u64);
    let mut v7589: u64 = prefix_read_sized::<8>(ctx, (*s).v2324);
    let mut v7590: u64 = v7572 << 2 as u64;
    let mut v7591: u64 = v7589.wrapping_add(v7590);
    let mut v7592: u64 = prefix_read_sized::<4>(ctx, v7591);
    let mut v7593: u64 = v7582 ^ v7592;
    let mut v7594: u32 = v7557 ^ 221835047u32;
    let mut v7595: u32 = v7594.wrapping_mul(6419u32);
    let mut v7596: u32 = v7595 ^ 2137907836u32;
    let mut v7597: u32 = v7594.wrapping_mul(12838u32);
    let mut v7598: u32 = v7597 & 2128332024u32;
    let mut v7599: u32 = v7596.wrapping_add(2188326409u32);
    let mut v7600: u32 = v7599.wrapping_add(v7598);
    let mut v7601: u64 = v7600 as u64;
    let mut v7602: u64 = v7601
        .wrapping_mul(125400505 as u64);
    let mut v7603: u64 = v7602 >> 40 as u64;
    let mut v7604: u32 = v7603 as u32;
    let mut v7605: u32 = v7604.wrapping_mul(4294958528u32);
    let mut v7606: u32 = v7605.wrapping_add(v7600);
    let mut v7607: u64 = v7606 as u64;
    let mut v7608: u64 = v7607 << 2 as u64;
    let mut v7609: u64 = v7608.wrapping_add(v7589);
    let mut v7610: u64 = prefix_read_sized::<4>(ctx, v7609);
    let mut v7611: u64 = v7593 ^ v7610;
    let mut v7612: u32 = v7611 as u32;
    let mut v7613: u32 = v7532 ^ 9170686u32;
    let mut v7614: u32 = v7613 << 1 as u64;
    let mut v7615: u32 = v7614 & 52438262u32;
    let mut v7616: u32 = v7613.wrapping_add(1775375995u32);
    let mut v7617: u32 = v7616.wrapping_sub(v7615);
    let mut v7618: u32 = v7617 ^ 1749157451u32;
    let mut v7619: u32 = v7618.wrapping_mul(6419u32);
    let mut v7620: u32 = v7619 ^ 3740262241u32;
    let mut v7621: u32 = v7618.wrapping_mul(12838u32);
    let mut v7622: u32 = v7621 & 1038073538u32;
    let mut v7623: u32 = v7620.wrapping_add(582666219u32);
    let mut v7624: u32 = v7623.wrapping_add(v7622);
    let mut v7625: u64 = prefix_read_sized::<4>(ctx, (*s).v1181);
    let mut v7626: u32 = v7625 as u32;
    let mut v7627: u32 = v7626 ^ 69u32;
    let mut v7628: u32 = v7627.wrapping_mul(6419u32);
    let mut v7629: u32 = v7628 ^ 1069510558u32;
    let mut v7630: u32 = v7627.wrapping_mul(12838u32);
    let mut v7631: u32 = v7630 & 4120380u32;
    let mut v7632: u32 = v7631.wrapping_add(3246838427u32);
    let mut v7633: u32 = v7632.wrapping_add(v7629);
    let mut v7634: u64 = v7633 as u64;
    let mut v7635: u64 = v7634
        .wrapping_mul(125400505 as u64);
    let mut v7636: u64 = v7635 >> 40 as u64;
    let mut v7637: u32 = v7636 as u32;
    let mut v7638: u32 = v7637.wrapping_mul(4294958528u32);
    let mut v7639: u32 = v7638.wrapping_add(v7633);
    let mut v7640: u64 = v7639 as u64;
    let mut v7641: u64 = prefix_read_sized::<8>(ctx, (*s).v554);
    let mut v7642: u64 = v7641
        .wrapping_add(3118 as u64);
    prefix_write_sized::<1>(ctx, v7642, 174 as u64);
    let mut v7644: u64 = prefix_read_sized::<8>(ctx, (*s).v1607);
    let mut v7645: u64 = v7640 << 2 as u64;
    let mut v7646: u64 = v7645.wrapping_add(v7589);
    let mut v7647: u64 = prefix_read_sized::<4>(ctx, v7646);
    let mut v7648: u64 = v7647 ^ v7644;
    let mut v7649: u32 = v7612 ^ 4018490580u32;
    let mut v7650: u32 = (if 15 as u64
        & 31 as u64 == 0 as u64
    {
        v7649 as u64
    } else {
        (v7649 as u64)
            << (15 as u64 & 31 as u64)
            | v7649 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        15 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7651: u32 = v7650 ^ 2773939259u32;
    let mut v7652: u64 = v7624 as u64;
    let mut v7653: u64 = v7652
        .wrapping_mul(125400505 as u64);
    let mut v7654: u64 = v7653 >> 40 as u64;
    let mut v7655: u32 = v7654 as u32;
    let mut v7656: u32 = v7655.wrapping_mul(4294958528u32);
    let mut v7657: u32 = (if 17 as u64
        & 31 as u64 == 0 as u64
    {
        v7651 as u64
    } else {
        (v7651 as u64)
            << (17 as u64 & 31 as u64)
            | v7651 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        17 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7658: u32 = v7656.wrapping_add(v7624);
    let mut v7659: u64 = v7658 as u64;
    let mut v7660: u64 = v7659 << 2 as u64;
    let mut v7661: u64 = v7660.wrapping_add(v7589);
    let mut v7662: u64 = prefix_read_sized::<4>(ctx, v7661);
    let mut v7663: u32 = v7662 as u32;
    let mut v7664: u32 = v7657 ^ v7663;
    let mut v7665: u64 = v7513.wrapping_sub(v7518);
    let mut v7666: u64 = v7665
        .wrapping_add(3824788550 as u64);
    let mut v7667: u64 = v7666 ^ (696198219 as u64);
    let mut v7668: u64 = v7667 << 1 as u64;
    let mut v7669: u64 = v7668 & (2483290688 as u64);
    let mut v7670: u64 = v7667.wrapping_sub(v7669);
    let mut v7671: u32 = v7537 ^ 208897010u32;
    let mut v7672: u32 = v7671 << 1 as u64;
    let mut v7673: u32 = v7672 & 536935554u32;
    let mut v7674: u32 = v7671.wrapping_add(410025537u32);
    let mut v7675: u32 = v7674.wrapping_sub(v7673);
    let mut v7676: u32 = v7675 ^ 695499880u32;
    let mut v7677: u32 = v7676.wrapping_mul(6419u32);
    let mut v7678: u32 = v7677 ^ 3588062205u32;
    let mut v7679: u32 = v7676.wrapping_mul(12838u32);
    let mut v7680: u32 = v7679 & 733673466u32;
    let mut v7681: u32 = v7680.wrapping_add(734866255u32);
    let mut v7682: u32 = v7681.wrapping_add(v7678);
    let mut v7683: u64 = v7682 as u64;
    let mut v7684: u64 = v7683
        .wrapping_mul(125400505 as u64);
    let mut v7685: u64 = v7684 >> 40 as u64;
    let mut v7686: u32 = v7685 as u32;
    let mut v7687: u32 = v7686.wrapping_mul(4294958528u32);
    let mut v7688: u32 = v7687.wrapping_add(v7682);
    let mut v7689: u64 = v7688 as u64;
    let mut v7690: u64 = prefix_read_sized::<1>(ctx, (*s).v4674);
    let mut v7691: u32 = v7690 as u32;
    let mut v7692: u32 = v7691 & 255u32;
    let mut v7693: u32 = v7692 ^ 235u32;
    let mut v7694: u32 = v7693 << 1 as u64;
    let mut v7695: u32 = v7694 & 192u32;
    let mut v7696: u32 = v7693.wrapping_add(308752992u32);
    let mut v7697: u32 = v7696.wrapping_sub(v7695);
    let mut v7698: u32 = v7697 ^ 176404001u32;
    let mut v7699: u32 = v7698 << 1 as u64;
    let mut v7700: u32 = v7699 & 541592972u32;
    let mut v7701: u32 = v7698.wrapping_add(1898272454u32);
    let mut v7702: u32 = v7701.wrapping_sub(v7700);
    let mut v7703: u32 = v7524 ^ 203u32;
    let mut v7704: u32 = v7703 << 1 as u64;
    let mut v7705: u32 = v7704 & 48u32;
    let mut v7706: u32 = v7703.wrapping_add(4186756888u32);
    let mut v7707: u32 = v7706.wrapping_sub(v7705);
    let mut v7708: u32 = v7707 ^ 764155656u32;
    let mut v7709: u32 = v7708 << 1 as u64;
    let mut v7710: u32 = v7709 & 2281710676u32;
    let mut v7711: u32 = v7708.wrapping_add(3448255018u32);
    let mut v7712: u32 = v7711.wrapping_sub(v7710);
    let mut v7713: u32 = v7702 ^ 1774310090u32;
    let mut v7714: u32 = v7713.wrapping_mul(6419u32);
    let mut v7715: u32 = v7714 ^ 2012339863u32;
    let mut v7716: u32 = v7713.wrapping_mul(12838u32);
    let mut v7717: u32 = v7716 & 1877196078u32;
    let mut v7718: u32 = v7717.wrapping_add(2313894382u32);
    let mut v7719: u32 = v7718.wrapping_add(v7715);
    let mut v7720: u64 = v7719 as u64;
    let mut v7721: u64 = v7720
        .wrapping_mul(125400505 as u64);
    let mut v7722: u64 = v7721 >> 40 as u64;
    let mut v7723: u32 = v7722 as u32;
    let mut v7724: u32 = v7723.wrapping_mul(4294958528u32);
    let mut v7725: u32 = v7724.wrapping_add(v7719);
    let mut v7726: u64 = v7725 as u64;
    let mut v7727: u64 = prefix_read_sized::<8>(ctx, (*s).v2324);
    let mut v7728: u64 = v7689 << 2 as u64;
    let mut v7729: u64 = v7728.wrapping_add(v7727);
    let mut v7730: u64 = prefix_read_sized::<4>(ctx, v7729);
    let mut v7731: u64 = v7648 ^ v7730;
    let mut v7732: u32 = (v7514 as u64 >> 24 as u64)
        as u32;
    let mut v7733: u32 = v7732 ^ 8u32;
    let mut v7734: u32 = v7733.wrapping_mul(6419u32);
    let mut v7735: u32 = v7734 ^ 1308497391u32;
    let mut v7736: u32 = v7733.wrapping_mul(12838u32);
    let mut v7737: u32 = v7736 & 3943390u32;
    let mut v7738: u32 = v7737.wrapping_add(3007851594u32);
    let mut v7739: u32 = v7738.wrapping_add(v7735);
    let mut v7740: u64 = v7739 as u64;
    let mut v7741: u64 = v7740
        .wrapping_mul(125400505 as u64);
    let mut v7742: u64 = v7741 >> 40 as u64;
    let mut v7743: u32 = v7742 as u32;
    let mut v7744: u32 = v7743.wrapping_mul(4294958528u32);
    let mut v7745: u32 = v7744.wrapping_add(v7739);
    let mut v7746: u64 = v7745 as u64;
    let mut v7747: u64 = v7726 << 2 as u64;
    let mut v7748: u64 = v7747.wrapping_add(v7727);
    let mut v7749: u64 = prefix_read_sized::<4>(ctx, v7748);
    let mut v7750: u64 = v7731 ^ v7749;
    let mut v7751: u32 = v7670 as u32;
    let mut v7752: u32 = v7751.wrapping_add(2130934048u32);
    let mut v7753: u32 = v7752 ^ 3045456226u32;
    let mut v7754: u32 = v7753.wrapping_mul(6419u32);
    let mut v7755: u32 = v7754 ^ 1870578175u32;
    let mut v7756: u32 = v7753.wrapping_mul(12838u32);
    let mut v7757: u32 = v7756 & 3741156350u32;
    let mut v7758: u32 = v7755.wrapping_add(2430975015u32);
    let mut v7759: u32 = v7758.wrapping_add(v7757);
    let mut v7760: u64 = v7759 as u64;
    let mut v7761: u64 = v7760
        .wrapping_mul(125400505 as u64);
    let mut v7762: u64 = v7761 >> 40 as u64;
    let mut v7763: u32 = v7762 as u32;
    let mut v7764: u32 = v7763.wrapping_mul(4294958528u32);
    let mut v7765: u32 = v7764.wrapping_add(v7759);
    let mut v7766: u64 = v7765 as u64;
    let mut v7767: u64 = v7766 << 2 as u64;
    let mut v7768: u64 = v7767.wrapping_add(v7727);
    let mut v7769: u64 = prefix_read_sized::<4>(ctx, v7768);
    let mut v7770: u64 = v7750 ^ v7769;
    let mut v7771: u64 = v7770 & (4294967295 as u64);
    let mut v7772: u32 = v7712 ^ 428405376u32;
    let mut v7773: u32 = v7772.wrapping_mul(6419u32);
    let mut v7774: u32 = v7773 ^ 1056962303u32;
    let mut v7775: u32 = v7772.wrapping_mul(12838u32);
    let mut v7776: u32 = v7775 & 2113924606u32;
    let mut v7777: u32 = v7776.wrapping_add(3244590887u32);
    let mut v7778: u32 = v7777.wrapping_add(v7774);
    let mut v7779: u64 = v7778 as u64;
    let mut v7780: u64 = v7779
        .wrapping_mul(125400505 as u64);
    let mut v7781: u64 = v7780 >> 40 as u64;
    let mut v7782: u32 = v7781 as u32;
    let mut v7783: u32 = v7782.wrapping_mul(4294958528u32);
    let mut v7784: u32 = v7783.wrapping_add(v7778);
    let mut v7785: u64 = v7784 as u64;
    let mut v7786: u64 = prefix_read_sized::<1>(ctx, (*s).v698);
    let mut v7787: u32 = v7786 as u32;
    let mut v7788: u32 = v7787 & 255u32;
    let mut v7789: u32 = v7788 ^ 156u32;
    let mut v7790: u32 = v7789 << 1 as u64;
    let mut v7791: u32 = v7790 & 190u32;
    let mut v7792: u32 = v7789.wrapping_add(58993503u32);
    let mut v7793: u32 = v7792.wrapping_sub(v7791);
    let mut v7794: u32 = v7793 ^ 30713946u32;
    let mut v7795: u32 = v7794 << 1 as u64;
    let mut v7796: u32 = v7795 & 8461774u32;
    let mut v7797: u32 = v7794.wrapping_add(944238311u32);
    let mut v7798: u32 = v7797.wrapping_sub(v7796);
    let mut v7799: u32 = v7542 ^ 1124937587u32;
    let mut v7800: u32 = v7799 << 1 as u64;
    let mut v7801: u32 = v7800 & 3226829254u32;
    let mut v7802: u32 = v7799.wrapping_add(1626268899u32);
    let mut v7803: u32 = v7802.wrapping_sub(v7801);
    let mut v7804: u64 = v7785 << 2 as u64;
    let mut v7805: u64 = v7727.wrapping_add(v7804);
    let mut v7806: u64 = prefix_read_sized::<4>(ctx, v7805);
    let mut v7807: u32 = v7806 as u32;
    (*s).v7808 = v7664 ^ v7807;
    let mut v7809: u32 = v7798 ^ 974613927u32;
    let mut v7810: u32 = v7809.wrapping_mul(6419u32);
    let mut v7811: u32 = v7810 ^ 2949316347u32;
    let mut v7812: u32 = v7809.wrapping_mul(12838u32);
    let mut v7813: u32 = v7812 & 1603665398u32;
    let mut v7814: u32 = v7813.wrapping_add(1376917898u32);
    let mut v7815: u32 = v7814.wrapping_add(v7811);
    let mut v7816: u64 = v7815 as u64;
    let mut v7817: u64 = v7816
        .wrapping_mul(125400505 as u64);
    let mut v7818: u64 = v7817 >> 40 as u64;
    let mut v7819: u32 = v7818 as u32;
    let mut v7820: u32 = v7819.wrapping_mul(4294958528u32);
    let mut v7821: u32 = v7820.wrapping_add(v7815);
    let mut v7822: u64 = v7821 as u64;
    let mut v7823: u32 = v7803 ^ 63186370u32;
    let mut v7824: u32 = v7823.wrapping_mul(6419u32);
    let mut v7825: u32 = v7824 ^ 2814246911u32;
    let mut v7826: u32 = v7823.wrapping_mul(12838u32);
    let mut v7827: u32 = v7826 & 1333526526u32;
    let mut v7828: u32 = v7827.wrapping_add(1508681549u32);
    let mut v7829: u32 = v7828.wrapping_add(v7825);
    let mut v7830: u64 = v7829 as u64;
    let mut v7831: u64 = v7830
        .wrapping_mul(125400505 as u64);
    let mut v7832: u64 = v7831 >> 40 as u64;
    let mut v7833: u32 = v7832 as u32;
    let mut v7834: u32 = v7833.wrapping_mul(4294958528u32);
    let mut v7835: u32 = v7834.wrapping_add(v7829);
    let mut v7836: u64 = v7835 as u64;
    let mut v7837: u64 = (*s)
        .v10
        .wrapping_add(18446744073709540936 as u64);
    let mut v7838: u64 = prefix_read_sized::<8>(ctx, v7837);
    let mut v7839: u64 = (*s)
        .v10
        .wrapping_add(18446744073709540624 as u64);
    let mut v7840: u64 = prefix_read_sized::<4>(ctx, v7839);
    let mut v7841: u64 = v7840 ^ v7838;
    let mut v7842: u64 = (*s)
        .v10
        .wrapping_add(18446744073709546408 as u64);
    let mut v7843: u64 = prefix_read_sized::<4>(ctx, v7842);
    let mut v7844: u64 = v7841 ^ v7843;
    let mut v7845: u64 = prefix_read_sized::<4>(ctx, (*s).v178);
    let mut v7846: u64 = v7844 ^ v7845;
    let mut v7847: u64 = v7746 << 2 as u64;
    let mut v7848: u64 = v7727.wrapping_add(v7847);
    let mut v7849: u64 = prefix_read_sized::<4>(ctx, v7848);
    let mut v7850: u64 = v7846 ^ v7849;
    let mut v7851: u64 = v7836 << 2 as u64;
    let mut v7852: u64 = v7727.wrapping_add(v7851);
    let mut v7853: u64 = prefix_read_sized::<4>(ctx, v7852);
    let mut v7854: u64 = v7850 ^ v7853;
    let mut v7855: u64 = v7822 << 2 as u64;
    let mut v7856: u64 = v7855.wrapping_add(v7727);
    let mut v7857: u64 = prefix_read_sized::<4>(ctx, v7856);
    let mut v7858: u64 = v7854 ^ v7857;
    let mut v7859: u64 = prefix_read_sized::<8>(ctx, (*s).v28);
    let mut v7860: u32 = v7859 as u32;
    let mut v7861: u32 = v7860 ^ 196u32;
    let mut v7862: u32 = v7861 << 1 as u64;
    let mut v7863: u32 = v7862 & 4294967190u32;
    let mut v7864: u32 = v7861.wrapping_add(3322800587u32);
    let mut v7865: u32 = v7864.wrapping_sub(v7863);
    let mut v7866: u32 = (v7514 as u64 >> 16 as u64)
        as u32;
    let mut v7867: u32 = v7866 & 255u32;
    let mut v7868: u32 = v7867 ^ 45u32;
    let mut v7869: u32 = v7868 << 1 as u64;
    let mut v7870: u32 = v7869 & 188u32;
    let mut v7871: u32 = v7868.wrapping_add(347445598u32);
    let mut v7872: u32 = v7871.wrapping_sub(v7870);
    let mut v7873: u32 = v7872 ^ 605400134u32;
    let mut v7874: u32 = v7873 << 1 as u64;
    let mut v7875: u32 = v7874 & 536884598u32;
    let mut v7876: u32 = v7873.wrapping_add(320723643u32);
    let mut v7877: u32 = v7876.wrapping_sub(v7875);
    let mut v7878: u64 = prefix_read_sized::<8>(ctx, (*s).v2389);
    let mut v7879: u64 = v7878
        .wrapping_add(2103 as u64);
    prefix_write_sized::<1>(ctx, v7879, 239 as u64);
    let mut v7881: u32 = v7522 ^ 88u32;
    let mut v7882: u32 = v7881 << 1 as u64;
    let mut v7883: u32 = v7882 & 462u32;
    let mut v7884: u32 = v7881.wrapping_add(518400999u32);
    let mut v7885: u32 = v7884.wrapping_sub(v7883);
    let mut v7886: u32 = v7885 ^ 74724215u32;
    let mut v7887: u32 = v7886 << 1 as u64;
    let mut v7888: u32 = v7887 & 69207498u32;
    let mut v7889: u32 = v7886.wrapping_add(578560741u32);
    let mut v7890: u32 = v7889.wrapping_sub(v7888);
    let mut v7891: u32 = v7508 ^ 96u32;
    let mut v7892: u32 = v7891 << 1 as u64;
    let mut v7893: u32 = v7892 & 86u32;
    let mut v7894: u32 = v7891.wrapping_add(1206313771u32);
    let mut v7895: u32 = v7894.wrapping_sub(v7893);
    let mut v7896: u32 = v7895 ^ 902101827u32;
    let mut v7897: u32 = v7896 << 1 as u64;
    let mut v7898: u32 = v7897 & 2684645346u32;
    let mut v7899: u32 = v7896.wrapping_add(1360443377u32);
    let mut v7900: u32 = v7899.wrapping_sub(v7898);
    let mut v7901: u32 = v7865 ^ 1183689034u32;
    let mut v7902: u32 = v7901 << 1 as u64;
    let mut v7903: u32 = v7902 & 16784652u32;
    let mut v7904: u32 = v7901.wrapping_add(1472794246u32);
    let mut v7905: u32 = v7904.wrapping_sub(v7903);
    let mut v7906: u32 = v7900 ^ 590655477u32;
    let mut v7907: u32 = v7906.wrapping_mul(6419u32);
    let mut v7908: u32 = v7907 ^ 4159561623u32;
    let mut v7909: u32 = v7906.wrapping_mul(12838u32);
    let mut v7910: u32 = v7909 & 1876672302u32;
    let mut v7911: u32 = v7908.wrapping_add(141991567u32);
    let mut v7912: u32 = v7911.wrapping_add(v7910);
    let mut v7913: u64 = v7912 as u64;
    let mut v7914: u64 = v7913
        .wrapping_mul(125400505 as u64);
    let mut v7915: u64 = v7914 >> 40 as u64;
    let mut v7916: u32 = v7915 as u32;
    let mut v7917: u32 = v7916.wrapping_mul(4294958528u32);
    let mut v7918: u32 = v7917.wrapping_add(v7912);
    let mut v7919: u64 = v7918 as u64;
    let mut v7920: u32 = v7877 ^ 599650238u32;
    let mut v7921: u32 = v7920.wrapping_mul(6419u32);
    let mut v7922: u32 = v7921 ^ 2140466854u32;
    let mut v7923: u32 = v7920.wrapping_mul(12838u32);
    let mut v7924: u32 = v7923 & 2133450060u32;
    let mut v7925: u32 = v7922.wrapping_add(2185767391u32);
    let mut v7926: u32 = v7925.wrapping_add(v7924);
    let mut v7927: u64 = v7926 as u64;
    let mut v7928: u64 = v7927
        .wrapping_mul(125400505 as u64);
    let mut v7929: u64 = v7928 >> 40 as u64;
    let mut v7930: u32 = v7929 as u32;
    let mut v7931: u32 = v7930.wrapping_mul(4294958528u32);
    let mut v7932: u32 = v7931.wrapping_add(v7926);
    let mut v7933: u64 = v7932 as u64;
    let mut v7934: u64 = prefix_read_sized::<4>(ctx, (*s).v5070);
    let mut v7935: u32 = v7934 as u32;
    let mut v7936: u32 = (v7935 as u64 >> 24 as u64)
        as u32;
    let mut v7937: u32 = v7936 ^ 119u32;
    let mut v7938: u32 = v7937.wrapping_mul(6419u32);
    let mut v7939: u32 = v7938 ^ 3204389343u32;
    let mut v7940: u32 = v7937.wrapping_mul(12838u32);
    let mut v7941: u32 = v7940 & 4076478u32;
    let mut v7942: u32 = v7941.wrapping_add(1111959642u32);
    let mut v7943: u32 = v7942.wrapping_add(v7939);
    let mut v7944: u64 = v7943 as u64;
    let mut v7945: u64 = v7944
        .wrapping_mul(125400505 as u64);
    let mut v7946: u64 = v7945 >> 40 as u64;
    let mut v7947: u32 = v7946 as u32;
    let mut v7948: u32 = v7947.wrapping_mul(4294958528u32);
    let mut v7949: u32 = v7948.wrapping_add(v7943);
    let mut v7950: u64 = v7949 as u64;
    let mut v7951: u64 = prefix_read_sized::<8>(ctx, (*s).v2324);
    let mut v7952: u64 = v7919 << 2 as u64;
    let mut v7953: u64 = v7951.wrapping_add(v7952);
    let mut v7954: u64 = prefix_read_sized::<4>(ctx, v7953);
    let mut v7955: u64 = v7858 ^ v7954;
    let mut v7956: u64 = prefix_read_sized::<8>(ctx, (*s).v2109);
    let mut v7957: u64 = v7950 << 2 as u64;
    let mut v7958: u64 = v7957.wrapping_add(v7951);
    let mut v7959: u64 = prefix_read_sized::<4>(ctx, v7958);
    let mut v7960: u64 = v7959 ^ v7956;
    let mut v7961: u64 = v7933 << 2 as u64;
    let mut v7962: u64 = v7951.wrapping_add(v7961);
    let mut v7963: u64 = prefix_read_sized::<4>(ctx, v7962);
    let mut v7964: u64 = v7960 ^ v7963;
    let mut v7965: u32 = v7905 ^ 3611905724u32;
    let mut v7966: u32 = v7965.wrapping_mul(6419u32);
    let mut v7967: u32 = v7966 ^ 3732206591u32;
    let mut v7968: u32 = v7965.wrapping_mul(12838u32);
    let mut v7969: u32 = v7968 & 3169445886u32;
    let mut v7970: u32 = v7967.wrapping_add(590721869u32);
    let mut v7971: u32 = v7970.wrapping_add(v7969);
    let mut v7972: u64 = v7971 as u64;
    let mut v7973: u64 = v7972
        .wrapping_mul(125400505 as u64);
    let mut v7974: u64 = v7973 >> 40 as u64;
    let mut v7975: u32 = v7974 as u32;
    let mut v7976: u32 = v7975.wrapping_mul(4294958528u32);
    let mut v7977: u32 = v7976.wrapping_add(v7971);
    let mut v7978: u64 = v7977 as u64;
    let mut v7979: u64 = prefix_read_sized::<8>(ctx, (*s).v497);
    let mut v7980: u64 = v7979
        .wrapping_add(3194 as u64);
    prefix_write_sized::<1>(ctx, v7980, 89 as u64);
    let mut v7982: u64 = v7978 << 2 as u64;
    let mut v7983: u64 = v7982.wrapping_add(v7951);
    let mut v7984: u64 = prefix_read_sized::<4>(ctx, v7983);
    let mut v7985: u64 = v7964 ^ v7984;
    let mut v7986: u32 = v7890 ^ 955136711u32;
    let mut v7987: u32 = v7986.wrapping_mul(6419u32);
    let mut v7988: u32 = v7987 ^ 4287496159u32;
    let mut v7989: u32 = v7986.wrapping_mul(12838u32);
    let mut v7990: u32 = v7989 & 2132541374u32;
    let mut v7991: u32 = v7988.wrapping_add(14057031u32);
    let mut v7992: u32 = v7991.wrapping_add(v7990);
    let mut v7993: u64 = v7992 as u64;
    let mut v7994: u64 = v7993
        .wrapping_mul(125400505 as u64);
    let mut v7995: u64 = v7994 >> 40 as u64;
    let mut v7996: u32 = v7995 as u32;
    let mut v7997: u32 = v7996.wrapping_mul(4294958528u32);
    let mut v7998: u32 = v7997.wrapping_add(v7992);
    let mut v7999: u64 = v7998 as u64;
    let mut v8000: u64 = v7999 << 2 as u64;
    let mut v8001: u64 = v7951.wrapping_add(v8000);
    let mut v8002: u64 = prefix_read_sized::<4>(ctx, v8001);
    let mut v8003: u64 = v7985 ^ v8002;
    let mut v8004: u64 = v8003 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, (*s).v5070, v7771);
    prefix_write_sized::<4>(ctx, (*s).v698, v7771);
    let mut v8007: u32 = v7770 as u32;
    let mut v8008: u32 = v8007 & 255u32;
    let mut v8009: u32 = (v8007 as u64 >> 8 as u64)
        as u32;
    let mut v8010: u32 = v8009 & 255u32;
    let mut v8011: u64 = v8003 >> 8 as u64;
    let mut v8012: u64 = v8011 & (255 as u64);
    let mut v8013: u64 = v8012 ^ (217 as u64);
    prefix_write_sized::<4>(ctx, (*s).v6133, v8004);
    let mut v8015: u32 = v8003 as u32;
    let mut v8016: u32 = v8015 & 255u32;
    let mut v8017: u64 = v8003 >> 7 as u64;
    let mut v8018: u64 = v8017 & (4 as u64);
    let mut v8019: u32 = v7955 as u32;
    let mut v8020: u32 = v8019 & 255u32;
    let mut v8021: u32 = (v8019 as u64 >> 8 as u64)
        as u32;
    let mut v8022: u32 = v8021 & 255u32;
    let mut v8023: u32 = v8010 ^ 47u32;
    let mut v8024: u32 = v8023 << 1 as u64;
    let mut v8025: u32 = v8024 & 240u32;
    let mut v8026: u32 = v8023.wrapping_add(3986999160u32);
    let mut v8027: u32 = v8026.wrapping_sub(v8025);
    let mut v8028: u64 = v8013.wrapping_sub(v8018);
    let mut v8029: u64 = v8028
        .wrapping_add(693038594 as u64);
    let mut v8030: u64 = v8029 ^ (31355562 as u64);
    let mut v8031: u64 = v8030 << 1 as u64;
    let mut v8032: u64 = v8031 & (2113402 as u64);
    let mut v8033: u64 = v8030.wrapping_sub(v8032);
    let mut v8034: u32 = v8022 ^ 58u32;
    let mut v8035: u32 = v8034 << 1 as u64;
    let mut v8036: u32 = v8035 & 90u32;
    let mut v8037: u32 = v8034.wrapping_sub(v8036);
    let mut v8038: u64 = v8037 as u64;
    prefix_write_sized::<8>(ctx, (*s).v28, v8038);
    let mut v8040: u32 = v8037.wrapping_add(954155309u32);
    let mut v8041: u32 = (v8015 as u64 >> 16 as u64)
        as u32;
    let mut v8042: u32 = v8041 & 255u32;
    let mut v8043: u32 = v8042 ^ 58u32;
    let mut v8044: u32 = v8043 << 1 as u64;
    let mut v8045: u32 = v8044 & 364u32;
    let mut v8046: u32 = v8043.wrapping_add(855940022u32);
    let mut v8047: u32 = v8046.wrapping_sub(v8045);
    let mut v8048: u32 = v8047 ^ 437571350u32;
    let mut v8049: u32 = v8048 << 1 as u64;
    let mut v8050: u32 = v8049 & 270575900u32;
    let mut v8051: u32 = v8048.wrapping_add(448779406u32);
    let mut v8052: u32 = v8051.wrapping_sub(v8050);
    let mut v8053: u32 = v8052 ^ 867139740u32;
    let mut v8054: u32 = v8053.wrapping_mul(5621u32);
    let mut v8055: u32 = v8054 ^ 3757529069u32;
    let mut v8056: u32 = v8053.wrapping_mul(11242u32);
    let mut v8057: u32 = v8056 & 1072607194u32;
    let mut v8058: u32 = v8055.wrapping_add(541777639u32);
    let mut v8059: u32 = v8058.wrapping_add(v8057);
    let mut v8060: u64 = v8059 as u64;
    let mut v8061: u64 = v8060
        .wrapping_mul(2859588109 as u64);
    let mut v8062: u64 = v8061 >> 44 as u64;
    let mut v8063: u32 = v8062 as u32;
    let mut v8064: u32 = v8063.wrapping_mul(4294961144u32);
    let mut v8065: u32 = v8064.wrapping_add(v8059);
    let mut v8066: u64 = v8065 as u64;
    let mut v8067: u64 = prefix_read_sized::<4>(ctx, (*s).v698);
    let mut v8068: u32 = v8067 as u32;
    let mut v8069: u32 = (v8068 as u64 >> 16 as u64)
        as u32;
    let mut v8070: u32 = v8069 & 255u32;
    let mut v8071: u32 = v8070 ^ 216u32;
    let mut v8072: u32 = v8071 << 1 as u64;
    let mut v8073: u32 = v8072 & 94u32;
    let mut v8074: u32 = v8071.wrapping_add(583159343u32);
    let mut v8075: u32 = v8074.wrapping_sub(v8073);
    let mut v8076: u32 = v8075 ^ 134434811u32;
    let mut v8077: u32 = v8076 << 1 as u64;
    let mut v8078: u32 = v8077 & 25167610u32;
    let mut v8079: u32 = v8076.wrapping_add(98217853u32);
    let mut v8080: u32 = v8079.wrapping_sub(v8078);
    let mut v8081: u32 = v8008 ^ 253u32;
    let mut v8082: u32 = v8081 << 1 as u64;
    let mut v8083: u32 = v8082 & 404u32;
    let mut v8084: u32 = v8081.wrapping_add(3207093962u32);
    let mut v8085: u32 = v8084.wrapping_sub(v8083);
    let mut v8086: u32 = v8085 ^ 1866009754u32;
    let mut v8087: u32 = v8086 << 1 as u64;
    let mut v8088: u32 = v8087 & 2149712958u32;
    let mut v8089: u32 = v8086.wrapping_add(4022177311u32);
    let mut v8090: u32 = v8089.wrapping_sub(v8088);
    let mut v8091: u64 = v7955 >> 24 as u64;
    let mut v8092: u64 = v8091 & (255 as u64);
    let mut v8093: u64 = v8092 ^ (85 as u64);
    let mut v8094: u64 = v8093
        .wrapping_mul(5621 as u64);
    let mut v8095: u64 = v8094 ^ (1752628671 as u64);
    let mut v8096: u64 = v8093
        .wrapping_mul(11242 as u64);
    let mut v8097: u64 = v8096 & (3013502 as u64);
    let mut v8098: u64 = v8097.wrapping_add(v8095);
    let mut v8099: u32 = v8098 as u32;
    let mut v8100: u32 = v8099.wrapping_add(2558330370u32);
    let mut v8101: u64 = v8100 as u64;
    let mut v8102: u64 = v8101
        .wrapping_mul(2859588109 as u64);
    let mut v8103: u64 = v8102 >> 44 as u64;
    let mut v8104: u32 = v8103 as u32;
    let mut v8105: u32 = v8104.wrapping_mul(4294961144u32);
    let mut v8106: u32 = v8105.wrapping_add(v8100);
    let mut v8107: u64 = v8106 as u64;
    let mut v8108: u32 = v8080 ^ 790343253u32;
    let mut v8109: u32 = v8108.wrapping_mul(5621u32);
    let mut v8110: u32 = v8109 ^ 4290744062u32;
    let mut v8111: u32 = v8108.wrapping_mul(11242u32);
    let mut v8112: u32 = v8111 & 2139037180u32;
    let mut v8113: u32 = v8110.wrapping_add(8562646u32);
    let mut v8114: u32 = v8113.wrapping_add(v8112);
    let mut v8115: u64 = v8114 as u64;
    let mut v8116: u64 = v8115
        .wrapping_mul(2859588109 as u64);
    let mut v8117: u64 = v8116 >> 44 as u64;
    let mut v8118: u32 = v8117 as u32;
    let mut v8119: u32 = v8118.wrapping_mul(4294961144u32);
    let mut v8120: u32 = v8119.wrapping_add(v8114);
    let mut v8121: u64 = v8120 as u64;
    let mut v8122: u64 = prefix_read_sized::<8>(ctx, (*s).v2389);
    let mut v8123: u64 = v8122
        .wrapping_add(3893 as u64);
    prefix_write_sized::<1>(ctx, v8123, 138 as u64);
    let mut v8125: u64 = v8122
        .wrapping_add(3605 as u64);
    prefix_write_sized::<1>(ctx, v8125, 200 as u64);
    let mut v8127: u64 = v8122
        .wrapping_add(4644 as u64);
    prefix_write_sized::<1>(ctx, v8127, 0 as u64);
    let mut v8129: u64 = v8122
        .wrapping_add(927 as u64);
    prefix_write_sized::<1>(ctx, v8129, 165 as u64);
    let mut v8131: u64 = v8122
        .wrapping_add(2945 as u64);
    prefix_write_sized::<1>(ctx, v8131, 109 as u64);
    let mut v8133: u64 = v8122
        .wrapping_add(3620 as u64);
    prefix_write_sized::<1>(ctx, v8133, 251 as u64);
    let mut v8135: u64 = v8122
        .wrapping_add(2907 as u64);
    prefix_write_sized::<1>(ctx, v8135, 55 as u64);
    let mut v8137: u64 = v8122.wrapping_add(v8066);
    let mut v8138: u64 = prefix_read_sized::<1>(ctx, v8137);
    let mut v8139: u64 = v8138 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v698, v8139);
    let mut v8141: u64 = v8122
        .wrapping_add(3878 as u64);
    prefix_write_sized::<1>(ctx, v8141, 249 as u64);
    let mut v8143: u64 = v8122.wrapping_add(v8107);
    let mut v8144: u64 = prefix_read_sized::<1>(ctx, v8143);
    let mut v8145: u32 = v8144 as u32;
    (*s).v8146 = v8145 & 255u32;
    let mut v8147: u64 = prefix_read_sized::<8>(ctx, (*s).v1235);
    let mut v8148: u64 = v8147
        .wrapping_add(1032 as u64);
    prefix_write_sized::<1>(ctx, v8148, 195 as u64);
    let mut v8150: u64 = v8122.wrapping_add(v8121);
    let mut v8151: u64 = prefix_read_sized::<1>(ctx, v8150);
    let mut v8152: u64 = v8151 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v6884, v8152);
    let mut v8154: u32 = ((*s).v7808 as u64 >> 8 as u64)
        as u32;
    let mut v8155: u32 = v8154 & 255u32;
    let mut v8156: u32 = v8155 ^ 200u32;
    let mut v8157: u32 = v8156 << 1 as u64;
    let mut v8158: u32 = v8157 & 148u32;
    let mut v8159: u32 = v8156.wrapping_add(1538164298u32);
    let mut v8160: u32 = v8159.wrapping_sub(v8158);
    let mut v8161: u32 = v8160 ^ 455902858u32;
    let mut v8162: u32 = v8161 << 1 as u64;
    let mut v8163: u32 = v8162 & 16777496u32;
    let mut v8164: u32 = v8161.wrapping_add(329255052u32);
    let mut v8165: u32 = v8164.wrapping_sub(v8163);
    let mut v8166: u32 = v8154 << 1 as u64;
    let mut v8167: u32 = ((*s).v7808 as u64 >> 6 as u64)
        as u32;
    let mut v8168: u32 = v8167 & 20u32;
    let mut v8169: u32 = v8027 ^ 1837418224u32;
    let mut v8170: u32 = v8169 << 1 as u64;
    let mut v8171: u32 = v8170 & 4206068u32;
    let mut v8172: u32 = v8169.wrapping_add(304649978u32);
    let mut v8173: u32 = v8172.wrapping_sub(v8171);
    let mut v8174: u32 = v8166.wrapping_sub(v8168);
    let mut v8175: u32 = v8174.wrapping_add(10u32);
    let mut v8176: u32 = v8175 & 16u32;
    let mut v8177: u32 = v8176.wrapping_mul(3u32);
    let mut v8178: u32 = v8177 ^ 3485989853u32;
    let mut v8179: u32 = v8165 ^ 1394740620u32;
    let mut v8180: u32 = v8178.wrapping_add(808977443u32);
    let mut v8181: u32 = v8180.wrapping_add(v8179);
    let mut v8182: u32 = v8181 ^ 2130673582u32;
    let mut v8183: u32 = v8181 << 1 as u64;
    let mut v8184: u32 = v8183 & 4261347164u32;
    let mut v8185: u32 = v8184.wrapping_add(v8182);
    let mut v8186: u32 = v8016 ^ 174u32;
    let mut v8187: u32 = v8186 << 1 as u64;
    let mut v8188: u32 = v8187 & 228u32;
    let mut v8189: u32 = v8186.wrapping_add(1007960178u32);
    let mut v8190: u32 = v8189.wrapping_sub(v8188);
    let mut v8191: u32 = v8190 ^ 354173619u32;
    let mut v8192: u32 = v8191 << 1 as u64;
    let mut v8193: u32 = v8192 & 1073803456u32;
    let mut v8194: u32 = v8191.wrapping_add(607647840u32);
    let mut v8195: u32 = v8194.wrapping_sub(v8193);
    let mut v8196: u32 = v8195 ^ 222296676u32;
    let mut v8197: u32 = v8196.wrapping_mul(5621u32);
    let mut v8198: u32 = v8197 ^ 4290768887u32;
    let mut v8199: u32 = v8196.wrapping_mul(11242u32);
    let mut v8200: u32 = v8199 & 4286570478u32;
    let mut v8201: u32 = v8198.wrapping_add(21629130u32);
    let mut v8202: u32 = v8201.wrapping_add(v8200);
    let mut v8203: u64 = v8202 as u64;
    let mut v8204: u64 = v8203
        .wrapping_mul(2859588109 as u64);
    let mut v8205: u64 = v8204 >> 44 as u64;
    let mut v8206: u32 = v8205 as u32;
    let mut v8207: u32 = v8206.wrapping_mul(4294961144u32);
    let mut v8208: u32 = v8207.wrapping_add(v8202);
    let mut v8209: u64 = v8208 as u64;
    let mut v8210: u32 = (v8019 as u64 >> 16 as u64)
        as u32;
    let mut v8211: u32 = v8210 & 255u32;
    let mut v8212: u32 = v8211 ^ 107u32;
    let mut v8213: u32 = v8212 << 1 as u64;
    let mut v8214: u32 = v8213 & 330u32;
    let mut v8215: u32 = v8212.wrapping_add(481841829u32);
    let mut v8216: u32 = v8215.wrapping_sub(v8214);
    let mut v8217: u32 = v8216 ^ 79268581u32;
    let mut v8218: u32 = v8217 << 1 as u64;
    let mut v8219: u32 = v8218 & 268472486u32;
    let mut v8220: u32 = v8217.wrapping_add(231499859u32);
    let mut v8221: u32 = v8220.wrapping_sub(v8219);
    let mut v8222: u32 = v8185.wrapping_mul(5621u32);
    let mut v8223: u32 = v8222.wrapping_add(2147584122u32);
    let mut v8224: u64 = v8223 as u64;
    let mut v8225: u64 = v8224
        .wrapping_mul(2859588109 as u64);
    let mut v8226: u64 = v8225 >> 44 as u64;
    let mut v8227: u32 = v8226 as u32;
    let mut v8228: u32 = v8227.wrapping_mul(4294961144u32);
    let mut v8229: u32 = v8228.wrapping_add(v8223);
    let mut v8230: u64 = v8229 as u64;
    let mut v8231: u32 = v8173 ^ 2450036664u32;
    let mut v8232: u32 = v8231.wrapping_mul(5621u32);
    let mut v8233: u32 = v8232 ^ 2511339359u32;
    let mut v8234: u32 = v8231.wrapping_mul(11242u32);
    let mut v8235: u32 = v8234 & 727711422u32;
    let mut v8236: u32 = v8235.wrapping_add(1790867785u32);
    let mut v8237: u32 = v8236.wrapping_add(v8233);
    let mut v8238: u64 = v8237 as u64;
    let mut v8239: u64 = v8238
        .wrapping_mul(2859588109 as u64);
    let mut v8240: u64 = v8239 >> 44 as u64;
    let mut v8241: u32 = v8240 as u32;
    let mut v8242: u32 = v8241.wrapping_mul(4294961144u32);
    let mut v8243: u32 = v8242.wrapping_add(v8237);
    let mut v8244: u64 = v8243 as u64;
    let mut v8245: u32 = v8090 ^ 1068293310u32;
    let mut v8246: u32 = v8245.wrapping_mul(5621u32);
    let mut v8247: u32 = v8246 ^ 2134890687u32;
    let mut v8248: u32 = v8245.wrapping_mul(11242u32);
    let mut v8249: u32 = v8248 & 2122297726u32;
    let mut v8250: u32 = v8249.wrapping_add(2177507330u32);
    let mut v8251: u32 = v8250.wrapping_add(v8247);
    let mut v8252: u64 = v8251 as u64;
    let mut v8253: u64 = v8252
        .wrapping_mul(2859588109 as u64);
    let mut v8254: u64 = v8253 >> 44 as u64;
    let mut v8255: u32 = v8254 as u32;
    let mut v8256: u32 = v8255.wrapping_mul(4294961144u32);
    let mut v8257: u32 = v8256.wrapping_add(v8251);
    let mut v8258: u64 = v8257 as u64;
    let mut v8259: u32 = v8221 ^ 365801568u32;
    let mut v8260: u32 = v8259.wrapping_mul(5621u32);
    let mut v8261: u32 = v8260 ^ 1330641598u32;
    let mut v8262: u32 = v8259.wrapping_mul(11242u32);
    let mut v8263: u32 = v8262 & 513799548u32;
    let mut v8264: u32 = v8261.wrapping_add(2968665110u32);
    let mut v8265: u32 = v8264.wrapping_add(v8263);
    let mut v8266: u64 = v8265 as u64;
    let mut v8267: u64 = v8266
        .wrapping_mul(2859588109 as u64);
    let mut v8268: u64 = v8267 >> 44 as u64;
    let mut v8269: u32 = v8268 as u32;
    let mut v8270: u32 = v8269.wrapping_mul(4294961144u32);
    let mut v8271: u32 = v8270.wrapping_add(v8265);
    let mut v8272: u64 = v8271 as u64;
    let mut v8273: u64 = prefix_read_sized::<8>(ctx, (*s).v2389);
    let mut v8274: u64 = v8273.wrapping_add(v8244);
    let mut v8275: u64 = prefix_read_sized::<1>(ctx, v8274);
    let mut v8276: u32 = v8275 as u32;
    (*s).v8277 = v8276 & 255u32;
    let mut v8278: u64 = v8273.wrapping_add(v8230);
    let mut v8279: u64 = prefix_read_sized::<1>(ctx, v8278);
    let mut v8280: u64 = v8279 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v2261, v8280);
    let mut v8282: u64 = v8273.wrapping_add(v8209);
    let mut v8283: u64 = prefix_read_sized::<1>(ctx, v8282);
    let mut v8284: u64 = v8283 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v4674, v8284);
    let mut v8286: u64 = v8273.wrapping_add(v8258);
    let mut v8287: u64 = prefix_read_sized::<1>(ctx, v8286);
    let mut v8288: u64 = v8287 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v338, v8288);
    let mut v8290: u64 = v8273.wrapping_add(v8272);
    let mut v8291: u64 = prefix_read_sized::<1>(ctx, v8290);
    let mut v8292: u64 = v8291 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1181, v8292);
    let mut v8294: u64 = prefix_read_sized::<8>(ctx, (*s).v5125);
    let mut v8295: u64 = v8294
        .wrapping_add(888 as u64);
    prefix_write_sized::<1>(ctx, v8295, 234 as u64);
    let mut v8297: u32 = v8033 as u32;
    let mut v8298: u32 = v8297.wrapping_add(389578685u32);
    let mut v8299: u32 = v8298 ^ 1068033005u32;
    let mut v8300: u32 = v8299.wrapping_mul(5621u32);
    let mut v8301: u32 = v8300 ^ 1574918121u32;
    let mut v8302: u32 = v8299.wrapping_mul(11242u32);
    let mut v8303: u32 = v8302 & 1002352594u32;
    let mut v8304: u32 = v8303.wrapping_add(2727289023u32);
    let mut v8305: u32 = v8304.wrapping_add(v8301);
    let mut v8306: u64 = v8305 as u64;
    let mut v8307: u64 = v8306
        .wrapping_mul(2859588109 as u64);
    let mut v8308: u64 = v8307 >> 44 as u64;
    let mut v8309: u32 = v8308 as u32;
    let mut v8310: u32 = v8309.wrapping_mul(4294961144u32);
    let mut v8311: u32 = v8310.wrapping_add(v8305);
    let mut v8312: u64 = v8311 as u64;
    let mut v8313: u32 = v8020 ^ 80u32;
    let mut v8314: u32 = v8313 << 1 as u64;
    let mut v8315: u32 = v8314 & 50u32;
    let mut v8316: u32 = v8313.wrapping_add(3353684761u32);
    let mut v8317: u32 = v8316.wrapping_sub(v8315);
    let mut v8318: u32 = v8317 ^ 1692736281u32;
    let mut v8319: u32 = v8318 << 1 as u64;
    let mut v8320: u32 = v8319 & 1140852182u32;
    let mut v8321: u32 = v8318.wrapping_add(2865873643u32);
    let mut v8322: u32 = v8321.wrapping_sub(v8320);
    let mut v8323: u32 = v8040 ^ 146261771u32;
    let mut v8324: u64 = prefix_read_sized::<8>(ctx, (*s).v28);
    let mut v8325: u32 = v8324 as u32;
    let mut v8326: u32 = v8325 << 1 as u64;
    let mut v8327: u32 = v8326.wrapping_add(12485210u32);
    let mut v8328: u32 = v8327 & 8388672u32;
    let mut v8329: u64 = v8273.wrapping_add(v8312);
    let mut v8330: u64 = prefix_read_sized::<1>(ctx, v8329);
    let mut v8331: u64 = v8330 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v28, v8331);
    let mut v8333: u32 = v8323.wrapping_add(231014432u32);
    let mut v8334: u32 = v8333.wrapping_sub(v8328);
    let mut v8335: u32 = v8334 ^ 1034782240u32;
    let mut v8336: u32 = v8335.wrapping_mul(5621u32);
    let mut v8337: u32 = v8336 ^ 1341783158u32;
    let mut v8338: u32 = v8335.wrapping_mul(11242u32);
    let mut v8339: u32 = v8338 & 2683566316u32;
    let mut v8340: u32 = v8337.wrapping_add(2960423986u32);
    let mut v8341: u32 = v8340.wrapping_add(v8339);
    let mut v8342: u64 = v8341 as u64;
    let mut v8343: u64 = v8342
        .wrapping_mul(2859588109 as u64);
    let mut v8344: u64 = v8343 >> 44 as u64;
    let mut v8345: u32 = v8344 as u32;
    let mut v8346: u32 = v8345.wrapping_mul(4294961144u32);
    let mut v8347: u32 = v8346.wrapping_add(v8341);
    (*s).v8348 = v8347 as u64;
    let mut v8349: u32 = v8322 ^ 164754029u32;
    let mut v8350: u32 = v8349.wrapping_mul(5621u32);
    let mut v8351: u32 = v8350 ^ 2885058299u32;
    let mut v8352: u32 = v8349.wrapping_mul(11242u32);
    let mut v8353: u32 = v8352 & 1475149302u32;
    let mut v8354: u32 = v8351.wrapping_add(1427339718u32);
    let mut v8355: u32 = v8354.wrapping_add(v8353);
    let mut v8356: u64 = v8355 as u64;
    let mut v8357: u64 = v8356
        .wrapping_mul(2859588109 as u64);
    let mut v8358: u64 = v8357 >> 44 as u64;
    let mut v8359: u32 = v8358 as u32;
    let mut v8360: u32 = v8359.wrapping_mul(4294961144u32);
    let mut v8361: u32 = v8360.wrapping_add(v8355);
    (*s).v8362 = v8361 as u64;
    let mut v8363: u32 = ((*s).v7808 as u64 >> 16 as u64)
        as u32;
    let mut v8364: u32 = v8363 & 255u32;
    let mut v8365: u32 = v8364 ^ 249u32;
    let mut v8366: u32 = v8365 << 1 as u64;
    let mut v8367: u32 = v8366 & 408u32;
    let mut v8368: u32 = v8365.wrapping_add(444108u32);
    let mut v8369: u32 = v8368.wrapping_sub(v8367);
    let mut v8370: u32 = v8369 ^ 16971436u32;
    let mut v8371: u32 = v8370 << 1 as u64;
    let mut v8372: u32 = v8371 & 525956u32;
    let mut v8373: u32 = v8370.wrapping_add(2062976834u32);
    let mut v8374: u32 = v8373.wrapping_sub(v8372);
    let mut v8375: u64 = prefix_read_sized::<4>(ctx, (*s).v6133);
    let mut v8376: u64 = v8375 >> 24 as u64;
    let mut v8377: u64 = v8376 & (255 as u64);
    let mut v8378: u64 = v8377 ^ (5 as u64);
    let mut v8379: u64 = v8378
        .wrapping_mul(5621 as u64);
    let mut v8380: u64 = v8379 ^ (63896151 as u64);
    let mut v8381: u64 = v8378
        .wrapping_mul(11242 as u64);
    let mut v8382: u64 = v8381 & (1963182 as u64);
    let mut v8383: u64 = v8382.wrapping_add(v8380);
    let mut v8384: u32 = v8383 as u32;
    let mut v8385: u32 = v8384.wrapping_add(4247062890u32);
    let mut v8386: u64 = v8385 as u64;
    let mut v8387: u64 = v8386
        .wrapping_mul(2859588109 as u64);
    let mut v8388: u64 = v8387 >> 44 as u64;
    let mut v8389: u32 = v8388 as u32;
    let mut v8390: u32 = v8389.wrapping_mul(4294961144u32);
    let mut v8391: u32 = v8390.wrapping_add(v8385);
    (*s).v8392 = v8391 as u64;
    (*s).v8393 = v8374 ^ 2079504347u32;
    let mut v8394: u32 = ((*s).v8393 as u64)
        .wrapping_mul(5621 as u64) as u32;
    (*s).v8395 = v8394 ^ 4009754527u32;
    return 6 as u32;
}
