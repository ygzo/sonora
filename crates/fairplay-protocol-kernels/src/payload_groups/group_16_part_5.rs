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
pub(crate) unsafe fn temari_payload_block_43ad19_chunk_5(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_43ad19_state,
) -> u32 {
    let mut v7124: u64 = ((*s).v7123 as i64 >> 29 as u64)
        as u64;
    let mut v7125: u64 = v7124.wrapping_add((*s).v34);
    let mut v7126: u64 = temari_payload_read_sized::<8>(ctx, v7125);
    let mut v7127: u32 = (*s).v7112 ^ 2147163059u32;
    let mut v7128: u32 = (*s).v7122 ^ 1861883173u32;
    let mut v7129: u64 = v7128 as u64;
    let mut v7130: u64 = v7126
        .wrapping_add(18446744072019234897 as u64);
    let mut v7131: u64 = v7129 << 2 as u64;
    let mut v7132: u64 = v7131.wrapping_add(v7130);
    let mut v7133: u64 = temari_payload_read_sized::<4>(ctx, v7132);
    let mut v7134: u32 = v7133 as u32;
    let mut v7135: u32 = ((*s).v7075 as u64 >> 15 as u64)
        as u32;
    let mut v7136: u32 = v7135 & 442u32;
    let mut v7137: u32 = v7136 ^ 152u32;
    let mut v7138: u32 = v7137.wrapping_add(v7127);
    let mut v7139: u32 = v7138.wrapping_add(v7134);
    let mut v7140: u32 = v7139 << 1 as u64;
    let mut v7141: u32 = v7140.wrapping_add(189354066u32);
    let mut v7142: u32 = v7141 & 3183995342u32;
    let mut v7143: u64 = (*s).v7074 >> 24 as u64;
    let mut v7144: u32 = v7143 as u32;
    let mut v7145: u32 = v7144 ^ 248u32;
    let mut v7146: u32 = v7145.wrapping_add(2175613183u32);
    let mut v7147: u32 = v7146 ^ 1728036855u32;
    let mut v7148: u64 = v7143 << 2 as u64;
    let mut v7149: u64 = v7148 ^ (664 as u64);
    let mut v7150: u64 = v7130.wrapping_add(v7149);
    let mut v7151: u64 = temari_payload_read_sized::<4>(ctx, v7150);
    let mut v7152: u32 = v7151 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v849, v7126);
    let mut v7154: u32 = v7146 << 1 as u64;
    let mut v7155: u32 = v7154 & 22705134u32;
    let mut v7156: u32 = v7155.wrapping_add(v7147);
    let mut v7157: u32 = v7156.wrapping_add(v7152);
    let mut v7158: u32 = v7157 << 1 as u64;
    let mut v7159: u32 = v7158.wrapping_add(434476576u32);
    let mut v7160: u32 = v7159 & 441084592u32;
    let mut v7161: u32 = (*s).v7077 ^ 39u32;
    let mut v7162: u32 = v7161 << 1 as u64;
    let mut v7163: u32 = v7162 & 134u32;
    let mut v7164: u32 = v7161.wrapping_add(350693955u32);
    let mut v7165: u32 = v7164.wrapping_sub(v7163);
    let mut v7166: u32 = v7165 ^ 73869387u32;
    let mut v7167: u32 = v7166 << 1 as u64;
    let mut v7168: u32 = v7167 & 553648244u32;
    let mut v7169: u32 = v7166.wrapping_sub(v7168);
    let mut v7170: u32 = v7169.wrapping_add(2146337850u32);
    let mut v7171: u32 = (*s).v7082 ^ 475194918u32;
    let mut v7172: u32 = v7171 << 1 as u64;
    let mut v7173: u32 = v7172 & 1050468u32;
    let mut v7174: u32 = v7171.wrapping_add(2757455794u32);
    let mut v7175: u32 = v7174.wrapping_sub(v7173);
    let mut v7176: u64 = (*s)
        .v7093
        .wrapping_add(18446700509856268288 as u64);
    let mut v7177: u64 = (v7176 as i64 >> 29 as u64)
        as u64;
    let mut v7178: u64 = v7177.wrapping_add((*s).v34);
    let mut v7179: u64 = temari_payload_read_sized::<8>(ctx, v7178);
    let mut v7180: u32 = v7175 ^ 743665647u32;
    let mut v7181: u64 = v7180 as u64;
    let mut v7182: u64 = v7179
        .wrapping_add(18446744071780628166 as u64);
    let mut v7183: u64 = v7181 << 2 as u64;
    let mut v7184: u64 = v7183.wrapping_add(v7182);
    let mut v7185: u64 = temari_payload_read_sized::<4>(ctx, v7184);
    let mut v7186: u32 = v7185 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v27, v7179);
    let mut v7188: u32 = v7170 ^ 1869514362u32;
    let mut v7189: u32 = v7188 << 1 as u64;
    let mut v7190: u32 = v7189.wrapping_add(711357224u32);
    let mut v7191: u32 = v7190 & 1058390192u32;
    let mut v7192: u32 = v7188.wrapping_add(1958615532u32);
    let mut v7193: u32 = v7192.wrapping_sub(v7191);
    let mut v7194: u32 = (*s).v7110 ^ 846200951u32;
    let mut v7195: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7194 as u64
    } else {
        (v7194 as u64)
            << (16 as u64 & 31 as u64)
            | v7194 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7196: u32 = v7157.wrapping_add(706216040u32);
    let mut v7197: u32 = v7196.wrapping_sub(v7160);
    let mut v7198: u32 = v7197 ^ 2375887361u32;
    let mut v7199: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7198 as u64
    } else {
        (v7198 as u64)
            << (8 as u64 & 31 as u64)
            | v7198 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7200: u32 = v7193 ^ v7186;
    let mut v7201: u32 = v7200 ^ v7170;
    let mut v7202: u32 = v7201 ^ 2036039767u32;
    let mut v7203: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7202 as u64
    } else {
        (v7202 as u64)
            << (24 as u64 & 31 as u64)
            | v7202 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7204: u32 = v7139.wrapping_add(3834158352u32);
    let mut v7205: u32 = v7204.wrapping_sub(v7142);
    let mut v7206: u32 = v7205 ^ v7195;
    let mut v7207: u32 = v7206 ^ v7199;
    let mut v7208: u32 = v7207 ^ v7203;
    let mut v7209: u64 = v7208 as u64;
    (*s).v7210 = (*s)
        .v6
        .wrapping_add(18446744073709550952 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7210, v7209);
    let mut v7212: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6543);
    let mut v7213: u32 = v7212 as u32;
    let mut v7214: u32 = v7213 & 255u32;
    let mut v7215: u32 = v7214 ^ 130u32;
    let mut v7216: u32 = v7213 << 1 as u64;
    let mut v7217: u32 = v7216 & 208u32;
    let mut v7218: u32 = v7215.wrapping_sub(v7217);
    let mut v7219: u32 = v7218.wrapping_add(608872u32);
    let mut v7220: u32 = v7219 ^ 330344u32;
    let mut v7221: u32 = v7220 << 1 as u64;
    let mut v7222: u32 = v7221 & 1574088u32;
    let mut v7223: u32 = v7220.wrapping_sub(v7222);
    let mut v7224: u32 = v7223.wrapping_add(631192164u32);
    let mut v7225: u32 = v7214 ^ 58u32;
    let mut v7226: u32 = v7225 << 1 as u64;
    let mut v7227: u32 = v7226 & 468u32;
    let mut v7228: u32 = v7225.wrapping_add(31467498u32);
    let mut v7229: u32 = v7228.wrapping_sub(v7227);
    let mut v7230: u32 = v7229 ^ 2399847u32;
    let mut v7231: u32 = v7230 << 1 as u64;
    let mut v7232: u32 = v7231 & 13204u32;
    let mut v7233: u32 = v7230.wrapping_add(606230986u32);
    let mut v7234: u32 = v7233.wrapping_sub(v7232);
    let mut v7235: u32 = v7234 ^ 635887762u32;
    let mut v7236: u64 = v7235 as u64;
    let mut v7237: u64 = v7236 << 2 as u64;
    let mut v7238: u64 = v7237.wrapping_add(v7182);
    let mut v7239: u64 = temari_payload_read_sized::<4>(ctx, v7238);
    let mut v7240: u32 = v7239 as u32;
    let mut v7241: u32 = v7224 ^ 630422084u32;
    let mut v7242: u32 = v7241 << 1 as u64;
    let mut v7243: u32 = v7242.wrapping_add(711357224u32);
    let mut v7244: u32 = v7243 & 2085570460u32;
    let mut v7245: u32 = v7241.wrapping_add(2472205666u32);
    let mut v7246: u32 = v7245.wrapping_sub(v7244);
    let mut v7247: u32 = (v7213 as u64 >> 16 as u64)
        as u32;
    let mut v7248: u32 = v7247 & 255u32;
    let mut v7249: u32 = v7248 ^ 188u32;
    let mut v7250: u32 = v7249 << 1 as u64;
    let mut v7251: u32 = v7250 & 250u32;
    let mut v7252: u32 = v7249.wrapping_add(282070653u32);
    let mut v7253: u32 = v7252.wrapping_sub(v7251);
    let mut v7254: u32 = v7253 ^ 148903192u32;
    let mut v7255: u32 = v7254 << 1 as u64;
    let mut v7256: u32 = v7255 & 268439672u32;
    let mut v7257: u32 = v7254.wrapping_add(243976252u32);
    let mut v7258: u32 = v7257.wrapping_sub(v7256);
    let mut v7259: u32 = v7248 ^ 99u32;
    let mut v7260: u32 = (v7213 as u64 >> 15 as u64)
        as u32;
    let mut v7261: u32 = v7260 & 304u32;
    let mut v7262: u32 = v7259.wrapping_sub(v7261);
    let mut v7263: u32 = v7262.wrapping_add(379289240u32);
    let mut v7264: u32 = v7263 ^ 2257812536u32;
    let mut v7265: u32 = v7262 << 1 as u64;
    let mut v7266: u32 = v7265.wrapping_add(758578480u32);
    let mut v7267: u32 = v7266 & 536872322u32;
    let mut v7268: u32 = (*s).v7091 ^ 35500328u32;
    let mut v7269: u32 = v7268 << 1 as u64;
    let mut v7270: u32 = v7269 & 4201524u32;
    let mut v7271: u32 = v7268.wrapping_add(581217818u32);
    let mut v7272: u32 = v7271.wrapping_sub(v7270);
    let mut v7273: u32 = (*s).v7086 ^ 3996024428u32;
    let mut v7274: u32 = v7272 ^ 734324398u32;
    let mut v7275: u64 = v7274 as u64;
    let mut v7276: u64 = v7275 << 2 as u64;
    let mut v7277: u64 = v7276.wrapping_add(v7130);
    let mut v7278: u64 = temari_payload_read_sized::<4>(ctx, v7277);
    let mut v7279: u32 = v7278 as u32;
    let mut v7280: u32 = v7273.wrapping_add(v7279);
    let mut v7281: u32 = (v7213 as u64 >> 7 as u64)
        as u32;
    let mut v7282: u32 = v7281 & 508u32;
    let mut v7283: u32 = v7282 ^ 292u32;
    let mut v7284: u32 = v7280.wrapping_add(v7283);
    let mut v7285: u64 = (*s)
        .v7093
        .wrapping_add(18446702640160047104 as u64);
    let mut v7286: u64 = (v7285 as i64 >> 29 as u64)
        as u64;
    let mut v7287: u64 = v7286.wrapping_add((*s).v34);
    let mut v7288: u64 = temari_payload_read_sized::<8>(ctx, v7287);
    temari_payload_write_sized::<8>(ctx, (*s).v38, v7288);
    let mut v7290: u32 = (v7213 as u64 >> 24 as u64)
        as u32;
    let mut v7291: u64 = v7288
        .wrapping_add(18446744073675450582 as u64);
    let mut v7292: u32 = v7290 << 2 as u64;
    let mut v7293: u32 = v7292 ^ 692u32;
    let mut v7294: u64 = v7293 as u64;
    let mut v7295: u64 = v7291.wrapping_add(v7294);
    let mut v7296: u64 = temari_payload_read_sized::<4>(ctx, v7295);
    let mut v7297: u32 = v7296 as u32;
    let mut v7298: u32 = v7264.wrapping_add(2590116545u32);
    let mut v7299: u32 = v7298.wrapping_sub(v7267);
    let mut v7300: u32 = v7299 ^ 174721149u32;
    let mut v7301: u64 = v7300 as u64;
    let mut v7302: u32 = v7290 ^ v7297;
    let mut v7303: u32 = v7302 ^ 4178270333u32;
    let mut v7304: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7303 as u64
    } else {
        (v7303 as u64)
            << (8 as u64 & 31 as u64)
            | v7303 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7305: u64 = v7301 << 2 as u64;
    let mut v7306: u64 = v7305.wrapping_add(v7291);
    let mut v7307: u64 = temari_payload_read_sized::<4>(ctx, v7306);
    let mut v7308: u32 = v7307 as u32;
    let mut v7309: u32 = v7304 ^ v7308;
    let mut v7310: u32 = v7284 << 1 as u64;
    let mut v7311: u32 = v7310.wrapping_add(786598416u32);
    let mut v7312: u32 = v7311 & 4109865696u32;
    let mut v7313: u32 = v7246 ^ v7240;
    let mut v7314: u32 = v7313 ^ v7224;
    let mut v7315: u32 = v7314 ^ 1298353629u32;
    let mut v7316: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7315 as u64
    } else {
        (v7315 as u64)
            << (16 as u64 & 31 as u64)
            | v7315 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7317: u32 = v7309 ^ v7258;
    let mut v7318: u32 = v7284.wrapping_add(2448232056u32);
    let mut v7319: u32 = v7318.wrapping_sub(v7312);
    let mut v7320: u32 = v7319 ^ 2721249u32;
    let mut v7321: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7320 as u64
    } else {
        (v7320 as u64)
            << (24 as u64 & 31 as u64)
            | v7320 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7322: u32 = v7317 ^ v7321;
    let mut v7323: u32 = v7322 ^ v7316;
    let mut v7324: u64 = v7323 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v900, v7324);
    let mut v7326: u32 = v7323 ^ 3498672348u32;
    let mut v7327: u32 = v7208 ^ 3899205267u32;
    let mut v7328: u32 = v7326.wrapping_add(v7327);
    let mut v7329: u64 = v7328 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3364, v7329);
    let mut v7331: u64 = (*s).v7056 << 1 as u64;
    let mut v7332: u64 = v7331 & (2222024232 as u64);
    let mut v7333: u64 = (*s)
        .v7056
        .wrapping_add(1111012116 as u64);
    let mut v7334: u64 = v7333.wrapping_sub(v7332);
    let mut v7335: u64 = v7334 ^ (1111012116 as u64);
    let mut v7336: u64 = temari_payload_read_sized::<4>(ctx, (*s).v683);
    let mut v7337: u64 = v7336 & (31 as u64);
    let mut v7338: u64 = v7337 ^ (13 as u64);
    let mut v7339: u64 = v7335 << v7338;
    let mut v7340: u64 = temari_payload_read_sized::<8>(ctx, (*s).v7029);
    let mut v7341: u32 = v7340 as u32;
    let mut v7342: u32 = v7341 ^ 158u32;
    let mut v7343: u32 = v7342 << 1 as u64;
    let mut v7344: u32 = v7343 & 4294967242u32;
    let mut v7345: u32 = v7342.wrapping_add(94633189u32);
    let mut v7346: u32 = v7345.wrapping_sub(v7344);
    let mut v7347: u32 = v7346 ^ 53108185u32;
    let mut v7348: u32 = v7347 << 1 as u64;
    let mut v7349: u32 = v7348 & 16994246u32;
    let mut v7350: u32 = v7347.wrapping_add(13887459u32);
    let mut v7351: u32 = v7350.wrapping_sub(v7349);
    let mut v7352: u32 = v7351 ^ 106579583u32;
    let mut v7353: u64 = v7352 as u64;
    let mut v7354: u64 = temari_payload_read_sized::<8>(ctx, (*s).v775);
    (*s).v7355 = v7354
        .wrapping_add(18446744073218305093 as u64);
    let mut v7356: u64 = v7353 << 2 as u64;
    let mut v7357: u64 = v7356.wrapping_add((*s).v7355);
    let mut v7358: u64 = temari_payload_read_sized::<4>(ctx, v7357);
    let mut v7359: u32 = v7358 as u32;
    let mut v7360: u32 = v7359 << 1 as u64;
    let mut v7361: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7010);
    let mut v7362: u64 = v7361 ^ v7358;
    let mut v7363: u32 = v7362 as u32;
    let mut v7364: u64 = temari_payload_read_sized::<8>(ctx, (*s).v7036);
    let mut v7365: u32 = v7364 as u32;
    let mut v7366: u32 = v7365 ^ 76u32;
    let mut v7367: u32 = v7366 << 1 as u64;
    let mut v7368: u32 = v7367 & 4294967266u32;
    let mut v7369: u32 = v7366.wrapping_add(387818225u32);
    let mut v7370: u32 = v7369.wrapping_sub(v7368);
    let mut v7371: u32 = v7370 ^ 2189231713u32;
    let mut v7372: u32 = v7371 << 1 as u64;
    let mut v7373: u32 = v7372 & 679562556u32;
    let mut v7374: u32 = v7371.wrapping_add(1457448606u32);
    let mut v7375: u32 = v7374.wrapping_sub(v7373);
    let mut v7376: u32 = v7365 ^ 23u32;
    let mut v7377: u32 = v7376 << 1 as u64;
    let mut v7378: u32 = v7377 & 348u32;
    let mut v7379: u32 = v7376.wrapping_add(20502446u32);
    let mut v7380: u32 = v7379.wrapping_sub(v7378);
    let mut v7381: u32 = v7380 ^ 12310501u32;
    let mut v7382: u32 = v7381 << 1 as u64;
    let mut v7383: u32 = v7382 & 134214u32;
    let mut v7384: u32 = v7381.wrapping_add(1180239395u32);
    let mut v7385: u32 = v7384.wrapping_sub(v7383);
    let mut v7386: u32 = v7360 ^ 2946973482u32;
    let mut v7387: u32 = v7386 << 1 as u64;
    let mut v7388: u32 = v7387 & 8418288u32;
    let mut v7389: u32 = v7386.wrapping_add(4209145u32);
    let mut v7390: u32 = v7389.wrapping_sub(v7388);
    let mut v7391: u32 = v7390 ^ v7363;
    let mut v7392: u32 = v7385 ^ 1205470935u32;
    let mut v7393: u64 = v7392 as u64;
    let mut v7394: u64 = temari_payload_read_sized::<8>(ctx, (*s).v693);
    let mut v7395: u64 = v7394
        .wrapping_add(18446744072237523098 as u64);
    let mut v7396: u64 = v7393 << 2 as u64;
    let mut v7397: u64 = v7396.wrapping_add(v7395);
    let mut v7398: u64 = temari_payload_read_sized::<4>(ctx, v7397);
    let mut v7399: u32 = v7398 as u32;
    let mut v7400: u32 = v7375 ^ v7399;
    let mut v7401: u32 = v7400 << 26 as u64;
    let mut v7402: u32 = v7401 ^ 3892314112u32;
    let mut v7403: u32 = v7400 << 27 as u64;
    let mut v7404: u32 = v7403 & 134217728u32;
    let mut v7405: u32 = (v7400 as u64 >> 6 as u64)
        as u32;
    let mut v7406: u32 = v7405 & 262143u32;
    let mut v7407: u32 = v7406 ^ 175340u32;
    let mut v7408: u32 = v7407 << 1 as u64;
    let mut v7409: u32 = v7408 & 126862u32;
    let mut v7410: u32 = v7407.wrapping_add(204273607u32);
    let mut v7411: u32 = v7410.wrapping_sub(v7409);
    let mut v7412: u32 = v7411 ^ 71083978u32;
    let mut v7413: u32 = v7412 << 1 as u64;
    let mut v7414: u32 = v7413 & 6021714u32;
    let mut v7415: u32 = v7412.wrapping_add(275640617u32);
    let mut v7416: u32 = v7415.wrapping_sub(v7414);
    let mut v7417: u32 = v7402.wrapping_sub(v7404);
    let mut v7418: u32 = v7417.wrapping_add(104551033u32);
    let mut v7419: u32 = v7418 ^ 104551033u32;
    let mut v7420: u32 = v7416 ^ 410900875u32;
    let mut v7421: u32 = v7420 | v7419;
    let mut v7422: u32 = v7421 << 1 as u64;
    let mut v7423: u32 = v7422 & 1546458460u32;
    let mut v7424: u32 = v7421.wrapping_add(773229230u32);
    let mut v7425: u32 = v7424.wrapping_sub(v7423);
    let mut v7426: u32 = v7405 & 66846720u32;
    let mut v7427: u32 = v7426 ^ 25690112u32;
    let mut v7428: u32 = v7427 << 1 as u64;
    let mut v7429: u32 = v7428 & 117964800u32;
    let mut v7430: u32 = v7427.wrapping_add(797386705u32);
    let mut v7431: u32 = v7430.wrapping_sub(v7429);
    let mut v7432: u32 = v7431 ^ 260521809u32;
    let mut v7433: u32 = v7432 << 1 as u64;
    let mut v7434: u32 = v7433 & 866128128u32;
    let mut v7435: u32 = v7432.wrapping_add(433245615u32);
    let mut v7436: u32 = v7435.wrapping_sub(v7434);
    let mut v7437: u32 = v7436 ^ 962254127u32;
    let mut v7438: u32 = v7425 ^ 773229230u32;
    let mut v7439: u32 = v7438 | v7437;
    let mut v7440: u32 = v7439 << 1 as u64;
    let mut v7441: u32 = v7440 & 244342056u32;
    let mut v7442: u32 = v7439.wrapping_add(122171028u32);
    let mut v7443: u32 = v7442.wrapping_sub(v7441);
    let mut v7444: u32 = v7443 ^ 457875625u32;
    let mut v7445: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v7444 as u64
    } else {
        (v7444 as u64)
            << (14 as u64 & 31 as u64)
            | v7444 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7446: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7031);
    let mut v7447: u32 = v7446 as u32;
    let mut v7448: u32 = (v7447 as u64 >> 16 as u64)
        as u32;
    let mut v7449: u32 = v7448 & 255u32;
    let mut v7450: u64 = v7449 as u64;
    (*s).v7451 = (*s)
        .v6
        .wrapping_add(18446744073709550088 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7451, v7450);
    let mut v7453: u32 = v7449 ^ 196u32;
    let mut v7454: u32 = v7453 << 1 as u64;
    let mut v7455: u32 = v7454 & 228u32;
    let mut v7456: u32 = v7453.wrapping_add(2582938226u32);
    let mut v7457: u32 = v7456.wrapping_sub(v7455);
    let mut v7458: u32 = v7457 ^ 496009542u32;
    let mut v7459: u32 = v7458 << 1 as u64;
    let mut v7460: u32 = v7459 & 142606378u32;
    let mut v7461: u32 = v7458.wrapping_add(4106242069u32);
    let mut v7462: u32 = v7461.wrapping_sub(v7460);
    let mut v7463: u32 = v7449 ^ 226u32;
    let mut v7464: u32 = v7463 << 1 as u64;
    let mut v7465: u32 = v7464 & 288u32;
    let mut v7466: u32 = v7463.wrapping_add(1020945040u32);
    let mut v7467: u32 = v7466.wrapping_sub(v7465);
    let mut v7468: u32 = v7467 ^ 81269392u32;
    let mut v7469: u32 = v7468 << 1 as u64;
    let mut v7470: u32 = v7469 & 1342226886u32;
    let mut v7471: u32 = v7468.wrapping_add(1851352291u32);
    let mut v7472: u32 = v7471.wrapping_sub(v7470);
    let mut v7473: u32 = v7472 ^ 1448809679u32;
    let mut v7474: u64 = v7473 as u64;
    let mut v7475: u64 = v7474 << 2 as u64;
    let mut v7476: u64 = v7475.wrapping_add(v7395);
    let mut v7477: u64 = temari_payload_read_sized::<4>(ctx, v7476);
    let mut v7478: u32 = v7477 as u32;
    let mut v7479: u32 = v7462 ^ v7478;
    let mut v7480: u32 = v7479 << 10 as u64;
    let mut v7481: u32 = v7480 ^ 3160730624u32;
    let mut v7482: u32 = v7481 << 1 as u64;
    let mut v7483: u32 = v7482 & 1297561600u32;
    let mut v7484: u32 = v7481.wrapping_add(648780939u32);
    let mut v7485: u32 = v7484.wrapping_sub(v7483);
    let mut v7486: u32 = v7485 & 4227858432u32;
    let mut v7487: u32 = v7486 ^ 2080374784u32;
    let mut v7488: u32 = v7487 << 1 as u64;
    let mut v7489: u32 = v7488 & 536870912u32;
    let mut v7490: u32 = v7487.wrapping_add(302834008u32);
    let mut v7491: u32 = v7490.wrapping_sub(v7489);
    let mut v7492: u32 = v7491 ^ 34595144u32;
    let mut v7493: u32 = v7492 << 1 as u64;
    let mut v7494: u32 = v7493 & 537264128u32;
    let mut v7495: u32 = v7492.wrapping_add(314032292u32);
    let mut v7496: u32 = v7495.wrapping_sub(v7494);
    let mut v7497: u32 = (v7479 as u64 >> 22 as u64)
        as u32;
    let mut v7498: u32 = v7497 ^ 974u32;
    let mut v7499: u32 = v7496 ^ 1521795252u32;
    let mut v7500: u32 = v7499 | v7498;
    let mut v7501: u32 = v7500 << 1 as u64;
    let mut v7502: u32 = v7501 & 2399379172u32;
    let mut v7503: u32 = v7500.wrapping_add(1199689586u32);
    let mut v7504: u32 = v7503.wrapping_sub(v7502);
    let mut v7505: u32 = v7482 & 50188288u32;
    let mut v7506: u32 = v7481.wrapping_add(58649425u32);
    let mut v7507: u32 = v7506.wrapping_sub(v7505);
    let mut v7508: u32 = v7507 & 67107840u32;
    let mut v7509: u32 = v7508 ^ 29643776u32;
    let mut v7510: u32 = v7509 << 1 as u64;
    let mut v7511: u32 = v7510 & 5875712u32;
    let mut v7512: u32 = v7509.wrapping_add(472700783u32);
    let mut v7513: u32 = v7512.wrapping_sub(v7511);
    let mut v7514: u32 = v7513 ^ 76480295u32;
    let mut v7515: u32 = v7514 << 1 as u64;
    let mut v7516: u32 = v7515 & 1656713360u32;
    let mut v7517: u32 = v7514.wrapping_add(828357087u32);
    let mut v7518: u32 = v7517.wrapping_sub(v7516);
    let mut v7519: u32 = v7504 ^ 1199689586u32;
    let mut v7520: u32 = v7518 ^ 726085015u32;
    let mut v7521: u32 = v7519 | v7520;
    let mut v7522: u32 = v7521 << 1 as u64;
    let mut v7523: u32 = v7522 & 882735360u32;
    let mut v7524: u32 = v7521.wrapping_add(441367680u32);
    let mut v7525: u32 = v7524.wrapping_sub(v7523);
    let mut v7526: u64 = v7339 << 1 as u64;
    let mut v7527: u64 = v7526 & (3803413126 as u64);
    let mut v7528: u64 = v7339
        .wrapping_add(1901706563 as u64);
    let mut v7529: u64 = v7528.wrapping_sub(v7527);
    let mut v7530: u64 = temari_payload_read_sized::<4>(ctx, (*s).v4455);
    let mut v7531: u64 = v7530 ^ v7529;
    let mut v7532: u32 = v7531 as u32;
    let mut v7533: u32 = v7532 << 30 as u64;
    let mut v7534: u32 = 1237405181u32.wrapping_sub(v7533);
    let mut v7535: u32 = v7534 ^ 1237405181u32;
    let mut v7536: u32 = (v7532 as u64 >> 2 as u64)
        as u32;
    let mut v7537: u32 = v7536 & 63u32;
    let mut v7538: u32 = v7537 ^ 25u32;
    let mut v7539: u32 = v7538 << 1 as u64;
    let mut v7540: u32 = v7539 & 44u32;
    let mut v7541: u32 = v7538.wrapping_add(3997099478u32);
    let mut v7542: u32 = v7541.wrapping_sub(v7540);
    let mut v7543: u32 = v7542 ^ 1850590535u32;
    let mut v7544: u32 = v7543 << 1 as u64;
    let mut v7545: u32 = v7544 & 6425542u32;
    let mut v7546: u32 = v7543.wrapping_add(2235110883u32);
    let mut v7547: u32 = v7546.wrapping_sub(v7545);
    let mut v7548: u32 = v7547 | v7535;
    let mut v7549: u32 = v7548 ^ 88749415u32;
    let mut v7550: u32 = v7549 << 1 as u64;
    let mut v7551: u32 = v7550 & 2287504400u32;
    let mut v7552: u32 = v7549.wrapping_add(1143752200u32);
    let mut v7553: u32 = v7552.wrapping_sub(v7551);
    let mut v7554: u32 = v7536 & 1073741760u32;
    let mut v7555: u32 = v7554 ^ 92992896u32;
    let mut v7556: u32 = v7555 << 1 as u64;
    let mut v7557: u32 = v7556 & 4254976u32;
    let mut v7558: u32 = v7555.wrapping_add(2127541u32);
    let mut v7559: u32 = v7558.wrapping_sub(v7557);
    let mut v7560: u32 = v7559 ^ 4749021u32;
    let mut v7561: u32 = v7560 << 1 as u64;
    let mut v7562: u32 = v7561 & 4105011280u32;
    let mut v7563: u32 = v7560.wrapping_add(2052505658u32);
    let mut v7564: u32 = v7563.wrapping_sub(v7562);
    let mut v7565: u32 = v7553 ^ 1143752200u32;
    let mut v7566: u32 = v7564 ^ 1784088082u32;
    let mut v7567: u32 = v7565 | v7566;
    let mut v7568: u32 = v7567 << 1 as u64;
    let mut v7569: u32 = v7568 & 309168296u32;
    let mut v7570: u32 = v7567.wrapping_add(154584148u32);
    let mut v7571: u32 = v7570.wrapping_sub(v7569);
    let mut v7572: u32 = v7571 ^ 3675241535u32;
    let mut v7573: u32 = (if 26 as u64
        & 31 as u64 == 0 as u64
    {
        v7572 as u64
    } else {
        (v7572 as u64)
            << (26 as u64 & 31 as u64)
            | v7572 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        26 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7574: u32 = v7525 ^ 538924080u32;
    let mut v7575: u32 = (if 6 as u64
        & 31 as u64 == 0 as u64
    {
        v7574 as u64
    } else {
        (v7574 as u64)
            << (6 as u64 & 31 as u64)
            | v7574 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        6 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7576: u32 = v7391 ^ v7573;
    let mut v7577: u32 = v7576 ^ v7445;
    let mut v7578: u32 = v7577 ^ v7575;
    let mut v7579: u64 = v7578 as u64;
    (*s).v7580 = (*s)
        .v6
        .wrapping_add(18446744073709550224 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7580, v7579);
    let mut v7582: u64 = temari_payload_read_sized::<4>(ctx, (*s).v4572);
    let mut v7583: u32 = v7582 as u32;
    let mut v7584: u32 = v7583 ^ 3516095825u32;
    let mut v7585: u32 = v7578 ^ 18288953u32;
    let mut v7586: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5427);
    let mut v7587: u32 = v7586 as u32;
    let mut v7588: u32 = v7585 ^ v7587;
    let mut v7589: u64 = v7588 as u64;
    (*s).v7590 = (*s)
        .v6
        .wrapping_add(18446744073709550376 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7590, v7589);
    let mut v7592: u32 = v7588 ^ 2668145731u32;
    let mut v7593: u32 = v7592 ^ v7584;
    let mut v7594: u32 = v7593 & 255u32;
    let mut v7595: u64 = v7594 as u64;
    (*s).v7596 = (*s)
        .v6
        .wrapping_add(18446744073709550096 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7596, v7595);
    let mut v7598: u32 = (v7593 as u64 >> 8 as u64)
        as u32;
    let mut v7599: u32 = v7598 & 255u32;
    let mut v7600: u64 = v7599 as u64;
    (*s).v7601 = (*s)
        .v6
        .wrapping_add(18446744073709550928 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7601, v7600);
    let mut v7603: u32 = (v7593 as u64 >> 16 as u64)
        as u32;
    let mut v7604: u32 = v7603 & 255u32;
    let mut v7605: u64 = v7604 as u64;
    (*s).v7606 = (*s)
        .v6
        .wrapping_add(18446744073709551184 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7606, v7605);
    let mut v7608: u32 = v7604 ^ 25u32;
    let mut v7609: u32 = (v7593 as u64 >> 15 as u64)
        as u32;
    let mut v7610: u32 = v7609 & 396u32;
    let mut v7611: u32 = v7608.wrapping_sub(v7610);
    let mut v7612: u32 = v7611.wrapping_add(1898641606u32);
    let mut v7613: u32 = v7612 ^ 958655623u32;
    let mut v7614: u32 = v7613 << 1 as u64;
    let mut v7615: u32 = v7614 & 156u32;
    let mut v7616: u32 = v7613.wrapping_add(307675214u32);
    let mut v7617: u32 = v7616.wrapping_sub(v7615);
    let mut v7618: u32 = v7617 ^ 1516229728u32;
    let mut v7619: u64 = v7618 as u64;
    let mut v7620: u64 = temari_payload_read_sized::<8>(ctx, (*s).v897);
    (*s).v7621 = v7620
        .wrapping_add(18446744072338387142 as u64);
    let mut v7622: u64 = v7619 << 2 as u64;
    let mut v7623: u64 = v7622.wrapping_add((*s).v7621);
    let mut v7624: u64 = temari_payload_read_sized::<4>(ctx, v7623);
    let mut v7625: u32 = v7624 as u32;
    let mut v7626: u64 = v7624 << 32 as u64;
    let mut v7627: u64 = (v7626 as i64 >> 32 as u64)
        as u64;
    let mut v7628: u64 = v7627 ^ (1058325080 as u64);
    let mut v7629: u64 = v7628.wrapping_mul(v7628);
    let mut v7630: u64 = v7629 << 1 as u64;
    let mut v7631: u64 = v7630 & (107002994 as u64);
    let mut v7632: u64 = v7629.wrapping_sub(v7631);
    let mut v7633: u32 = v7632 as u32;
    let mut v7634: u32 = v7633 << 4 as u64;
    let mut v7635: u32 = v7634.wrapping_add(856023952u32);
    let mut v7636: u32 = v7635 ^ 856023952u32;
    let mut v7637: u32 = v7636 << 1 as u64;
    let mut v7638: u32 = v7637 & 2507853344u32;
    let mut v7639: u32 = v7636.wrapping_add(1253926685u32);
    let mut v7640: u32 = v7639.wrapping_sub(v7638);
    let mut v7641: u32 = v7640 ^ v7625;
    let mut v7642: u32 = v7641 << 16 as u64;
    let mut v7643: u32 = v7642 ^ 1372127232u32;
    let mut v7644: u32 = v7643 << 1 as u64;
    let mut v7645: u32 = v7644 & 3738173440u32;
    let mut v7646: u32 = v7643.wrapping_sub(v7645);
    let mut v7647: u32 = v7646.wrapping_add(1869131349u32);
    let mut v7648: u32 = (v7641 as u64 >> 16 as u64)
        as u32;
    let mut v7649: u32 = v7648 ^ 3737478408u32;
    let mut v7650: u32 = (v7641 as u64 >> 15 as u64)
        as u32;
    let mut v7651: u32 = v7650 & 63454u32;
    let mut v7652: u32 = v7651 ^ 13774u32;
    let mut v7653: u32 = v7652.wrapping_add(v7649);
    let mut v7654: u32 = v7653.wrapping_add(557483025u32);
    let mut v7655: u32 = v7647 ^ 2425835946u32;
    let mut v7656: u32 = v7655 << 1 as u64;
    let mut v7657: u32 = v7656.wrapping_add(2u32);
    let mut v7658: u32 = v7657 & 1659112784u32;
    let mut v7659: u32 = v7655.wrapping_add(829556393u32);
    let mut v7660: u32 = v7659.wrapping_sub(v7658);
    let mut v7661: u32 = v7647 ^ 1869131349u32;
    let mut v7662: u32 = v7661 | v7654;
    let mut v7663: u32 = v7662 ^ 268910595u32;
    let mut v7664: u32 = v7662 << 1 as u64;
    let mut v7665: u32 = v7664 & 3757146104u32;
    let mut v7666: u32 = v7663.wrapping_add(v7653);
    let mut v7667: u32 = v7666.wrapping_sub(v7665);
    let mut v7668: u32 = v7667 << 1 as u64;
    let mut v7669: u32 = v7668.wrapping_add(577144860u32);
    let mut v7670: u32 = v7669 & 4149943650u32;
    let mut v7671: u32 = v7667.wrapping_add(2363544255u32);
    let mut v7672: u32 = v7671.wrapping_sub(v7670);
    let mut v7673: u32 = v7660 ^ v7672;
    let mut v7674: u32 = v7673 ^ v7647;
    let mut v7675: u32 = v7674 ^ 632759884u32;
    let mut v7676: u32 = v7654.wrapping_add(v7675);
    let mut v7677: u32 = v7676 << 1 as u64;
    let mut v7678: u32 = v7677 & 933085070u32;
    let mut v7679: u32 = (v7593 as u64 >> 24 as u64)
        as u32;
    let mut v7680: u64 = v7679 as u64;
    (*s).v7681 = (*s)
        .v6
        .wrapping_add(18446744073709550072 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7681, v7680);
    let mut v7683: u32 = v7679 << 2 as u64;
    let mut v7684: u32 = v7683 ^ 372u32;
    let mut v7685: u64 = v7684 as u64;
    let mut v7686: u64 = (*s).v7355.wrapping_add(v7685);
    let mut v7687: u64 = temari_payload_read_sized::<4>(ctx, v7686);
    let mut v7688: u32 = v7687 as u32;
    let mut v7689: u32 = v7688 << 1 as u64;
    let mut v7690: u32 = v7689 ^ 2946973482u32;
    let mut v7691: u32 = v7690 << 1 as u64;
    let mut v7692: u32 = v7691 & 521350052u32;
    let mut v7693: u32 = v7690.wrapping_sub(v7692);
    let mut v7694: u32 = v7693.wrapping_add(1334416851u32);
    let mut v7695: u32 = v7688 ^ 1473486741u32;
    let mut v7696: u32 = v7695.wrapping_add(2764284386u32);
    let mut v7697: u32 = v7696 ^ 2027912181u32;
    let mut v7698: u32 = v7696 << 1 as u64;
    let mut v7699: u32 = v7698 & 4055824362u32;
    let mut v7700: u32 = v7699.wrapping_add(v7697);
    let mut v7701: u32 = v7694 & 1233601476u32;
    let mut v7702: u32 = v7701 ^ 2206417385u32;
    let mut v7703: u32 = v7700.wrapping_add(v7702);
    let mut v7704: u32 = v7694 << 1 as u64;
    let mut v7705: u32 = v7704 & 50988936u32;
    let mut v7706: u32 = v7705 ^ 4244503679u32;
    let mut v7707: u32 = v7703.wrapping_add(v7706);
    let mut v7708: u32 = v7707.wrapping_add(1u32);
    let mut v7709: u32 = v7707 << 1 as u64;
    let mut v7710: u32 = v7709.wrapping_add(2050787270u32);
    let mut v7711: u32 = v7710 & 4074365416u32;
    let mut v7712: u32 = v7708.wrapping_sub(v7711);
    let mut v7713: u32 = v7712 << 1 as u64;
    let mut v7714: u32 = v7713.wrapping_add(1830185388u32);
    let mut v7715: u32 = v7714 ^ 4074365416u32;
    let mut v7716: u32 = v7715 << 1 as u64;
    let mut v7717: u32 = v7716 & 250867300u32;
    let mut v7718: u32 = v7715.wrapping_add(125433651u32);
    let mut v7719: u32 = v7718.wrapping_sub(v7717);
    let mut v7720: u32 = v7712.wrapping_add(915092694u32);
    let mut v7721: u64 = temari_payload_read_sized::<8>(ctx, (*s).v7601);
    let mut v7722: u32 = v7721 as u32;
    let mut v7723: u32 = v7722 ^ 150u32;
    let mut v7724: u32 = v7723 << 1 as u64;
    let mut v7725: u32 = v7724 & 172u32;
    let mut v7726: u32 = v7723.wrapping_add(1409380438u32);
    let mut v7727: u32 = v7726.wrapping_sub(v7725);
    let mut v7728: u32 = v7727 ^ 337737559u32;
    let mut v7729: u32 = v7728 << 1 as u64;
    let mut v7730: u32 = v7729 & 9020u32;
    let mut v7731: u32 = v7728.wrapping_add(626758046u32);
    let mut v7732: u32 = v7731.wrapping_sub(v7730);
    let mut v7733: u32 = v7594 ^ 202u32;
    let mut v7734: u32 = v7733 << 1 as u64;
    let mut v7735: u32 = v7734 & 240u32;
    let mut v7736: u32 = v7733.wrapping_add(351543672u32);
    let mut v7737: u32 = v7736.wrapping_sub(v7735);
    let mut v7738: u32 = v7737 ^ 1119101305u32;
    let mut v7739: u32 = v7738 << 1 as u64;
    let mut v7740: u32 = v7739 & 545267168u32;
    let mut v7741: u32 = v7738.wrapping_add(969166576u32);
    let mut v7742: u32 = v7741.wrapping_sub(v7740);
    let mut v7743: u32 = v7720 ^ v7719;
    let mut v7744: u32 = v7743 ^ 1955056283u32;
    let mut v7745: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7744 as u64
    } else {
        (v7744 as u64)
            << (24 as u64 & 31 as u64)
            | v7744 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7746: u32 = v7676.wrapping_add(466542535u32);
    let mut v7747: u32 = v7746.wrapping_sub(v7678);
    let mut v7748: u32 = v7578 ^ v7747;
    let mut v7749: u32 = v7748 ^ 3229387197u32;
    let mut v7750: u32 = v7749 & v7745;
    let mut v7751: u32 = v7750 ^ 278941862u32;
    let mut v7752: u32 = v7751 << 1 as u64;
    let mut v7753: u32 = v7752 & 2030880656u32;
    let mut v7754: u32 = v7751.wrapping_sub(v7753);
    let mut v7755: u32 = v7749.wrapping_add(v7745);
    let mut v7756: u32 = v7732 ^ 1702598369u32;
    let mut v7757: u64 = v7756 as u64;
    let mut v7758: u64 = v7757 << 2 as u64;
    let mut v7759: u64 = v7758.wrapping_add((*s).v7355);
    let mut v7760: u64 = temari_payload_read_sized::<4>(ctx, v7759);
    let mut v7761: u32 = v7760 as u32;
    let mut v7762: u32 = v7761 << 1 as u64;
    let mut v7763: u32 = v7762 ^ 2946973482u32;
    let mut v7764: u32 = v7763 << 1 as u64;
    let mut v7765: u32 = v7764 & 3817190568u32;
    let mut v7766: u32 = v7763.wrapping_add(1908595284u32);
    let mut v7767: u32 = v7766.wrapping_sub(v7765);
    let mut v7768: u32 = v7755 ^ 2013193112u32;
    let mut v7769: u32 = v7755 << 1 as u64;
    let mut v7770: u32 = v7769 & 4026386224u32;
    let mut v7771: u32 = v7770.wrapping_add(v7768);
    let mut v7772: u32 = v7754 << 1 as u64;
    let mut v7773: u32 = v7772.wrapping_add(2030880656u32);
    let mut v7774: u32 = v7773 ^ 2813565218u32;
    let mut v7775: u32 = v7774.wrapping_add(2u32);
    let mut v7776: u32 = v7775 ^ 4286492655u32;
    let mut v7777: u32 = v7771.wrapping_add(v7776);
    let mut v7778: u32 = v7775 << 1 as u64;
    let mut v7779: u32 = v7778 & 4278018012u32;
    let mut v7780: u32 = v7777.wrapping_add(v7779);
    let mut v7781: u32 = v7780 << 1 as u64;
    let mut v7782: u32 = v7781.wrapping_add(285530354u32);
    let mut v7783: u32 = v7782 & 2341629888u32;
    let mut v7784: u32 = v7767 ^ v7761;
    let mut v7785: u32 = v7784 ^ 3251071675u32;
    let mut v7786: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7785 as u64
    } else {
        (v7785 as u64)
            << (8 as u64 & 31 as u64)
            | v7785 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7787: u32 = v7786 << 1 as u64;
    let mut v7788: u32 = v7787 & 2341629888u32;
    let mut v7789: u32 = v7786.wrapping_add(1170814944u32);
    let mut v7790: u32 = v7789.wrapping_sub(v7788);
    let mut v7791: u32 = v7780.wrapping_add(3461063769u32);
    let mut v7792: u32 = v7791.wrapping_sub(v7783);
    let mut v7793: u32 = v7742 ^ 1870941929u32;
    let mut v7794: u64 = v7793 as u64;
    let mut v7795: u64 = v7794 << 2 as u64;
    let mut v7796: u64 = v7795.wrapping_add((*s).v7621);
    let mut v7797: u64 = temari_payload_read_sized::<4>(ctx, v7796);
    let mut v7798: u32 = v7797 as u32;
    let mut v7799: u64 = v7797 << 32 as u64;
    let mut v7800: u64 = (v7799 as i64 >> 32 as u64)
        as u64;
    let mut v7801: u64 = v7800 ^ (1058325080 as u64);
    let mut v7802: u64 = v7801.wrapping_mul(v7801);
    let mut v7803: u64 = v7802 << 1 as u64;
    let mut v7804: u64 = v7803 & (216306270 as u64);
    let mut v7805: u64 = v7802.wrapping_sub(v7804);
    let mut v7806: u32 = v7805 as u32;
    let mut v7807: u32 = v7806 << 4 as u64;
    let mut v7808: u32 = v7807.wrapping_add(3877933808u32);
    let mut v7809: u32 = v7808 ^ 3877933808u32;
    let mut v7810: u32 = v7809 << 1 as u64;
    let mut v7811: u32 = v7810 & 375656672u32;
    let mut v7812: u32 = v7809.wrapping_add(187828339u32);
    let mut v7813: u32 = v7812.wrapping_sub(v7811);
    let mut v7814: u32 = v7790 ^ v7798;
    let mut v7815: u32 = v7814 ^ v7813;
    let mut v7816: u32 = v7815 ^ v7792;
    let mut v7817: u32 = v7816 ^ 874957355u32;
    let mut v7818: u32 = (if 27 as u64
        & 31 as u64 == 0 as u64
    {
        v7817 as u64
    } else {
        (v7817 as u64)
            << (27 as u64 & 31 as u64)
            | v7817 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        27 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7819: u32 = v7818 ^ 918652781u32;
    let mut v7820: u32 = (if 5 as u64
        & 31 as u64 == 0 as u64
    {
        v7819 as u64
    } else {
        (v7819 as u64)
            << (5 as u64 & 31 as u64)
            | v7819 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        5 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7821: u64 = v7820 as u64;
    let mut v7822: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7016);
    let mut v7823: u32 = v7822 as u32;
    let mut v7824: u32 = v7585 ^ v7823;
    let mut v7825: u64 = v7824 as u64;
    (*s).v7826 = (*s)
        .v6
        .wrapping_add(18446744073709550232 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7826, v7825);
    (*s).v7828 = (*s)
        .v6
        .wrapping_add(18446744073709550152 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7828, v7821);
    let mut v7830: u32 = v7820 ^ v7824;
    let mut v7831: u64 = v7830 as u64;
    (*s).v7832 = (*s)
        .v6
        .wrapping_add(18446744073709550080 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7832, v7831);
    let mut v7834: u32 = v7830 ^ 1648272268u32;
    let mut v7835: u32 = v7834 ^ v7584;
    let mut v7836: u32 = (v7835 as u64 >> 8 as u64)
        as u32;
    let mut v7837: u32 = v7836 & 255u32;
    let mut v7838: u64 = v7837 as u64;
    (*s).v7839 = (*s)
        .v6
        .wrapping_add(18446744073709550184 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7839, v7838);
    let mut v7841: u32 = v7837 ^ 181u32;
    let mut v7842: u32 = v7841 << 1 as u64;
    let mut v7843: u32 = v7842 & 280u32;
    let mut v7844: u32 = v7841.wrapping_sub(v7843);
    let mut v7845: u32 = v7844.wrapping_add(149576844u32);
    let mut v7846: u32 = v7845 ^ 8277513u32;
    let mut v7847: u32 = v7844 << 1 as u64;
    let mut v7848: u32 = v7847.wrapping_add(299153688u32);
    let mut v7849: u32 = v7848 & 285213676u32;
    let mut v7850: u32 = v7846.wrapping_add(413223414u32);
    let mut v7851: u32 = v7850.wrapping_sub(v7849);
    let mut v7852: u32 = v7851 ^ 271932361u32;
    let mut v7853: u64 = v7852 as u64;
    let mut v7854: u64 = v7853 << 2 as u64;
    let mut v7855: u64 = v7854.wrapping_add((*s).v7355);
    let mut v7856: u64 = temari_payload_read_sized::<4>(ctx, v7855);
    let mut v7857: u32 = v7856 as u32;
    let mut v7858: u32 = v7857 << 1 as u64;
    let mut v7859: u32 = v7858 ^ 2946973482u32;
    let mut v7860: u32 = v7859 << 1 as u64;
    let mut v7861: u32 = v7860 & 3569459632u32;
    let mut v7862: u32 = v7859.wrapping_add(1784729816u32);
    let mut v7863: u32 = v7862.wrapping_sub(v7861);
    let mut v7864: u32 = (v7835 as u64 >> 16 as u64)
        as u32;
    let mut v7865: u32 = v7864 & 255u32;
    let mut v7866: u64 = v7865 as u64;
    (*s).v7867 = (*s)
        .v6
        .wrapping_add(18446744073709550136 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7867, v7866);
    let mut v7869: u32 = v7865 ^ 15u32;
    let mut v7870: u32 = v7869 << 1 as u64;
    let mut v7871: u32 = v7870 & 438u32;
    let mut v7872: u32 = v7869.wrapping_add(1600494043u32);
    let mut v7873: u32 = v7872.wrapping_sub(v7871);
    let mut v7874: u32 = v7873 ^ 522533330u32;
    let mut v7875: u32 = v7874 << 1 as u64;
    let mut v7876: u32 = v7875 & 2147491478u32;
    let mut v7877: u32 = v7874.wrapping_add(1872961355u32);
    let mut v7878: u32 = v7877.wrapping_sub(v7876);
    let mut v7879: u32 = v7878 ^ 803454908u32;
    let mut v7880: u64 = v7879 as u64;
    let mut v7881: u64 = v7880 << 2 as u64;
    let mut v7882: u64 = v7881.wrapping_add((*s).v7355);
    let mut v7883: u64 = temari_payload_read_sized::<4>(ctx, v7882);
    let mut v7884: u32 = v7883 as u32;
    let mut v7885: u32 = v7884 << 1 as u64;
    let mut v7886: u32 = v7885 ^ 2946973482u32;
    let mut v7887: u32 = v7886 << 1 as u64;
    let mut v7888: u32 = v7887 & 2600924464u32;
    let mut v7889: u32 = v7886.wrapping_add(1300462232u32);
    let mut v7890: u32 = v7889.wrapping_sub(v7888);
    let mut v7891: u32 = (v7835 as u64 >> 24 as u64)
        as u32;
    let mut v7892: u64 = v7891 as u64;
    (*s).v7893 = (*s)
        .v6
        .wrapping_add(18446744073709549984 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7893, v7892);
    let mut v7895: u32 = v7891 & 149u32;
    let mut v7896: u32 = v7895 ^ 2076583275u32;
    let mut v7897: u32 = v7891 << 1 as u64;
    let mut v7898: u32 = v7897 & 8u32;
    let mut v7899: u32 = v7898 ^ 3363829675u32;
    let mut v7900: u32 = v7896.wrapping_add(535905327u32);
    let mut v7901: u32 = v7900.wrapping_add(v7899);
    let mut v7902: u32 = v7891 & 106u32;
    let mut v7903: u32 = v7902 ^ 2u32;
    let mut v7904: u32 = v7897 & 16u32;
    let mut v7905: u32 = v7903.wrapping_sub(v7904);
    let mut v7906: u32 = v7905.wrapping_add(3769982857u32);
    let mut v7907: u32 = v7906 ^ 1634799497u32;
    let mut v7908: u32 = v7907 << 1 as u64;
    let mut v7909: u32 = v7908 & 58753316u32;
    let mut v7910: u32 = v7907.wrapping_add(3321620627u32);
    let mut v7911: u32 = v7910.wrapping_sub(v7909);
    let mut v7912: u32 = v7891 << 2 as u64;
    let mut v7913: u32 = v7912 ^ 68u32;
    let mut v7914: u64 = v7913 as u64;
    let mut v7915: u64 = v7395.wrapping_add(v7914);
    let mut v7916: u64 = temari_payload_read_sized::<4>(ctx, v7915);
    let mut v7917: u32 = v7916 as u32;
    let mut v7918: u32 = v7835 & 255u32;
    let mut v7919: u64 = v7918 as u64;
    (*s).v7920 = (*s)
        .v6
        .wrapping_add(18446744073709550200 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7920, v7919);
    let mut v7922: u32 = v7918 ^ 174u32;
    let mut v7923: u32 = v7922 << 1 as u64;
    let mut v7924: u32 = v7923 & 72u32;
    let mut v7925: u32 = v7922.wrapping_add(1704877604u32);
    let mut v7926: u32 = v7925.wrapping_sub(v7924);
    let mut v7927: u32 = v7926 ^ 715816487u32;
    let mut v7928: u32 = v7927 << 1 as u64;
    let mut v7929: u32 = v7928 & 2420638430u32;
    let mut v7930: u32 = v7927.wrapping_add(1487394159u32);
    let mut v7931: u32 = v7930.wrapping_sub(v7929);
    let mut v7932: u32 = v7931 ^ 395572683u32;
    let mut v7933: u64 = v7932 as u64;
    let mut v7934: u64 = temari_payload_read_sized::<8>(ctx, (*s).v933);
    let mut v7935: u64 = v7934
        .wrapping_add(18446744073657387105 as u64);
    let mut v7936: u64 = v7933 << 2 as u64;
    let mut v7937: u64 = v7935.wrapping_add(v7936);
    let mut v7938: u64 = temari_payload_read_sized::<4>(ctx, v7937);
    let mut v7939: u64 = v7938 << 1 as u64;
    let mut v7940: u64 = v7939
        .wrapping_add(348540114 as u64);
    let mut v7941: u64 = v7940 & (1231661824 as u64);
    let mut v7942: u64 = v7938.wrapping_sub(v7941);
    let mut v7943: u32 = v7942 as u32;
    let mut v7944: u32 = v7943.wrapping_add(2937584617u32);
    let mut v7945: u32 = v7863 ^ v7857;
    let mut v7946: u32 = v7945 ^ 3664076855u32;
    let mut v7947: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7946 as u64
    } else {
        (v7946 as u64)
            << (8 as u64 & 31 as u64)
            | v7946 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7948: u32 = v7901 ^ v7917;
    let mut v7949: u32 = v7948 ^ v7911;
    let mut v7950: u32 = v7949 ^ 2734918613u32;
    let mut v7951: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7950 as u64
    } else {
        (v7950 as u64)
            << (24 as u64 & 31 as u64)
            | v7950 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7952: u32 = v7890 ^ v7884;
    let mut v7953: u32 = v7952 ^ 4253469303u32;
    let mut v7954: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7953 as u64
    } else {
        (v7953 as u64)
            << (16 as u64 & 31 as u64)
            | v7953 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7955: u32 = v7954 ^ v7947;
    let mut v7956: u32 = v7955 ^ v7944;
    let mut v7957: u32 = v7956 ^ v7951;
    let mut v7958: u32 = v7957 ^ v7820;
    let mut v7959: u64 = v7958 as u64;
    (*s).v7960 = (*s)
        .v6
        .wrapping_add(18446744073709550944 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7960, v7959);
    let mut v7962: u32 = v7834 ^ v7592;
    let mut v7963: u64 = v7962 as u64;
    let mut v7964: u32 = v7958 ^ 1049594934u32;
    let mut v7965: u32 = v7964 ^ v7834;
    let mut v7966: u64 = v7965 as u64;
    (*s).v7967 = (*s)
        .v6
        .wrapping_add(18446744073709550016 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7967, v7966);
    let mut v7969: u32 = v7965 ^ 2040072936u32;
    let mut v7970: u32 = v7969 ^ v7962;
    let mut v7971: u64 = v7970 as u64;
    (*s).v7972 = (*s)
        .v6
        .wrapping_add(18446744073709550840 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7972, v7971);
    (*s).v7974 = (*s)
        .v6
        .wrapping_add(18446744073709550808 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7974, v7963);
    let mut v7976: u32 = v7970 ^ v7835;
    let mut v7977: u64 = v7976 as u64;
    let mut v7978: u32 = v7976 & 255u32;
    let mut v7979: u64 = v7978 as u64;
    (*s).v7980 = (*s)
        .v6
        .wrapping_add(18446744073709549912 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7980, v7979);
    let mut v7982: u32 = v7978 ^ 183u32;
    let mut v7983: u32 = v7982 << 1 as u64;
    let mut v7984: u32 = v7983 & 100u32;
    let mut v7985: u32 = v7982.wrapping_add(1258032946u32);
    let mut v7986: u32 = v7985.wrapping_sub(v7984);
    let mut v7987: u32 = v7986 ^ 2821988310u32;
    let mut v7988: u32 = v7987 << 1 as u64;
    let mut v7989: u32 = v7988 & 8881476u32;
    let mut v7990: u32 = v7987.wrapping_add(2622735010u32);
    let mut v7991: u32 = v7990.wrapping_sub(v7989);
    let mut v7992: u32 = (v7976 as u64 >> 24 as u64)
        as u32;
    let mut v7993: u64 = v7992 as u64;
    (*s).v7994 = (*s)
        .v6
        .wrapping_add(18446744073709549856 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7994, v7993);
    let mut v7996: u32 = v7992 << 2 as u64;
    let mut v7997: u32 = v7996 ^ 524u32;
    let mut v7998: u64 = v7997 as u64;
    let mut v7999: u64 = (*s).v7355.wrapping_add(v7998);
    let mut v8000: u64 = temari_payload_read_sized::<4>(ctx, v7999);
    let mut v8001: u32 = v8000 as u32;
    let mut v8002: u64 = v8000 << 1 as u64;
    let mut v8003: u64 = v8002 & (4294967294 as u64);
    let mut v8004: u64 = v8003 ^ (2946973482 as u64);
    let mut v8005: u64 = v8004 << 1 as u64;
    let mut v8006: u64 = v8005 & (3135227660 as u64);
    let mut v8007: u64 = v8004.wrapping_sub(v8006);
    let mut v8008: u32 = v8007 as u32;
    let mut v8009: u32 = v8008.wrapping_add(1567613831u32);
    let mut v8010: u32 = v7991 ^ 2124141189u32;
    let mut v8011: u64 = v8010 as u64;
    let mut v8012: u32 = v8009 ^ v8001;
    let mut v8013: u32 = v8012 ^ 3983168360u32;
    let mut v8014: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8013 as u64
    } else {
        (v8013 as u64)
            << (24 as u64 & 31 as u64)
            | v8013 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8015: u64 = v8011 << 2 as u64;
    let mut v8016: u64 = v8015.wrapping_add((*s).v7621);
    let mut v8017: u64 = temari_payload_read_sized::<4>(ctx, v8016);
    let mut v8018: u32 = v8017 as u32;
    let mut v8019: u32 = v8014 ^ v8018;
    let mut v8020: u64 = v8017 << 32 as u64;
    let mut v8021: u64 = (v8020 as i64 >> 32 as u64)
        as u64;
    let mut v8022: u64 = v8021 ^ (1058325080 as u64);
    let mut v8023: u64 = v8022.wrapping_mul(v8022);
    let mut v8024: u64 = v8023 << 1 as u64;
    let mut v8025: u64 = v8024 & (140819926 as u64);
    let mut v8026: u64 = v8023.wrapping_sub(v8025);
    let mut v8027: u64 = v8026 << 4 as u64;
    let mut v8028: u64 = v8027
        .wrapping_add(1126559408 as u64);
    let mut v8029: u64 = v8028 & (4294967280 as u64);
    let mut v8030: u64 = v8029 ^ (1126559408 as u64);
    let mut v8031: u64 = v8030 << 1 as u64;
    let mut v8032: u64 = v8031 & (2591757728 as u64);
    let mut v8033: u64 = v8030.wrapping_sub(v8032);
    let mut v8034: u32 = v8033 as u32;
    let mut v8035: u32 = v8034.wrapping_add(1295878865u32);
    let mut v8036: u32 = (v7976 as u64 >> 8 as u64)
        as u32;
    let mut v8037: u32 = v8036 & 255u32;
    let mut v8038: u64 = v8037 as u64;
    (*s).v8039 = (*s)
        .v6
        .wrapping_add(18446744073709550104 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8039, v8038);
    let mut v8041: u32 = v8037 ^ 137u32;
    let mut v8042: u32 = v8041 << 1 as u64;
    let mut v8043: u32 = v8042 & 126u32;
    let mut v8044: u32 = v8041.wrapping_add(3554802495u32);
    let mut v8045: u32 = v8044.wrapping_sub(v8043);
    let mut v8046: u32 = v8045 ^ 1500048182u32;
    let mut v8047: u32 = v8046 << 1 as u64;
    let mut v8048: u32 = v8047 & 84944884u32;
    let mut v8049: u32 = v8046.wrapping_add(2280272890u32);
    let mut v8050: u32 = v8049.wrapping_sub(v8048);
    let mut v8051: u32 = v8050 ^ 224601049u32;
    let mut v8052: u64 = v8051 as u64;
    let mut v8053: u64 = v8052 << 2 as u64;
    let mut v8054: u64 = v8053.wrapping_add((*s).v7355);
    let mut v8055: u64 = temari_payload_read_sized::<4>(ctx, v8054);
    let mut v8056: u32 = v8055 as u32;
    let mut v8057: u32 = v8056 << 1 as u64;
    let mut v8058: u32 = v8057 ^ 2946973482u32;
    let mut v8059: u32 = v8058 << 1 as u64;
    let mut v8060: u32 = v8059 & 1048295104u32;
    let mut v8061: u32 = v8058.wrapping_add(524147553u32);
    let mut v8062: u32 = v8061.wrapping_sub(v8060);
    let mut v8063: u32 = (v7976 as u64 >> 16 as u64)
        as u32;
    let mut v8064: u32 = v8063 & 255u32;
    let mut v8065: u64 = v8064 as u64;
    (*s).v8066 = (*s)
        .v6
        .wrapping_add(18446744073709549896 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8066, v8065);
    let mut v8068: u32 = v8064 ^ 191u32;
    let mut v8069: u32 = v8068 << 1 as u64;
    let mut v8070: u32 = v8069 & 112u32;
    let mut v8071: u32 = v8068.wrapping_add(3670467384u32);
    let mut v8072: u32 = v8071.wrapping_sub(v8070);
    let mut v8073: u32 = v8072 ^ 230873136u32;
    let mut v8074: u32 = v8073 << 1 as u64;
    let mut v8075: u32 = v8074 & 201851782u32;
    let mut v8076: u32 = v8073.wrapping_add(2793374147u32);
    let mut v8077: u32 = v8076.wrapping_sub(v8075);
    let mut v8078: u32 = v8077 ^ 1903933972u32;
    let mut v8079: u64 = v8078 as u64;
    let mut v8080: u64 = v8079 << 2 as u64;
    let mut v8081: u64 = v8080.wrapping_add((*s).v7355);
    let mut v8082: u64 = temari_payload_read_sized::<4>(ctx, v8081);
    let mut v8083: u32 = v8082 as u32;
    let mut v8084: u32 = v8083 << 1 as u64;
    let mut v8085: u32 = v8084 ^ 2946973482u32;
    let mut v8086: u32 = v8085 << 1 as u64;
    let mut v8087: u32 = v8086 & 2568769612u32;
    let mut v8088: u32 = v8085.wrapping_add(1284384806u32);
    let mut v8089: u32 = v8088.wrapping_sub(v8087);
    let mut v8090: u32 = v8062 ^ v8056;
    let mut v8091: u32 = v8090 ^ 2939710350u32;
    let mut v8092: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8091 as u64
    } else {
        (v8091 as u64)
            << (8 as u64 & 31 as u64)
            | v8091 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8093: u32 = v8019 ^ v8092;
    let mut v8094: u32 = v8089 ^ v8083;
    let mut v8095: u32 = v8094 ^ 4237007049u32;
    let mut v8096: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v8095 as u64
    } else {
        (v8095 as u64)
            << (16 as u64 & 31 as u64)
            | v8095 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8097: u32 = v8093 ^ v8096;
    let mut v8098: u32 = v8097 ^ v8035;
    let mut v8099: u32 = v8098 ^ v7964;
    let mut v8100: u64 = v8099 as u64;
    (*s).v8101 = (*s)
        .v6
        .wrapping_add(18446744073709549936 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8101, v8100);
    let mut v8103: u32 = v8099 ^ 534284708u32;
    let mut v8104: u32 = v7969 ^ v8103;
    let mut v8105: u64 = v8104 as u64;
    (*s).v8106 = (*s)
        .v6
        .wrapping_add(18446744073709550056 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8106, v8105);
    let mut v8108: u32 = v8103 ^ v7962;
    let mut v8109: u64 = v8108 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v4572, v7977);
    let mut v8111: u32 = v7976 ^ v8108;
    let mut v8112: u64 = v8111 as u64;
    (*s).v8113 = (*s)
        .v6
        .wrapping_add(18446744073709551224 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8113, v8109);
    let mut v8115: u32 = (v8111 as u64 >> 24 as u64)
        as u32;
    let mut v8116: u64 = v8115 as u64;
    (*s).v8117 = (*s)
        .v6
        .wrapping_add(18446744073709550048 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8117, v8116);
    let mut v8119: u32 = v8115 << 2 as u64;
    let mut v8120: u32 = v8119 ^ 844u32;
    let mut v8121: u64 = v8120 as u64;
    let mut v8122: u64 = (*s).v7621.wrapping_add(v8121);
    let mut v8123: u64 = temari_payload_read_sized::<4>(ctx, v8122);
    let mut v8124: u32 = v8123 as u32;
    let mut v8125: u64 = v8123 << 32 as u64;
    let mut v8126: u64 = (v8125 as i64 >> 32 as u64)
        as u64;
    let mut v8127: u64 = v8126 ^ (1058325080 as u64);
    let mut v8128: u64 = v8127.wrapping_mul(v8127);
    let mut v8129: u64 = v8128 << 1 as u64;
    let mut v8130: u64 = v8129 & (245654618 as u64);
    let mut v8131: u64 = v8128.wrapping_sub(v8130);
    let mut v8132: u64 = v8131 << 4 as u64;
    let mut v8133: u64 = v8132
        .wrapping_add(4112720592 as u64);
    let mut v8134: u64 = v8133 & (4294967280 as u64);
    let mut v8135: u64 = v8134 ^ (4112720592 as u64);
    let mut v8136: u64 = v8135 << 1 as u64;
    let mut v8137: u64 = v8136 & (177805568 as u64);
    let mut v8138: u64 = v8135.wrapping_sub(v8137);
    let mut v8139: u32 = v8138 as u32;
    let mut v8140: u32 = v8139.wrapping_add(88902798u32);
    let mut v8141: u32 = (v8111 as u64 >> 16 as u64)
        as u32;
    let mut v8142: u32 = v8141 & 255u32;
    let mut v8143: u64 = v8142 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v7010, v8143);
    let mut v8145: u32 = v8142 ^ 129u32;
    let mut v8146: u32 = v8145 << 1 as u64;
    let mut v8147: u32 = v8146 & 450u32;
    let mut v8148: u32 = v8145.wrapping_add(611336929u32);
    let mut v8149: u32 = v8148.wrapping_sub(v8147);
    let mut v8150: u32 = v8149 ^ 27075311u32;
    let mut v8151: u32 = v8150 << 1 as u64;
    let mut v8152: u32 = v8151 & 30966602u32;
    let mut v8153: u32 = v8150.wrapping_add(49076645u32);
    let mut v8154: u32 = v8153.wrapping_sub(v8152);
    let mut v8155: u32 = v8111 & 255u32;
    let mut v8156: u64 = v8155 as u64;
    (*s).v8157 = (*s)
        .v6
        .wrapping_add(18446744073709549904 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8157, v8112);
    (*s).v8159 = (*s)
        .v6
        .wrapping_add(18446744073709550728 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8159, v8156);
    let mut v8161: u32 = v8155 ^ 107u32;
    let mut v8162: u32 = v8161 << 1 as u64;
    let mut v8163: u32 = v8162 & 438u32;
    let mut v8164: u32 = v8161.wrapping_add(191410907u32);
    let mut v8165: u32 = v8164.wrapping_sub(v8163);
    let mut v8166: u32 = v8165 ^ 40416975u32;
    let mut v8167: u32 = v8166 << 1 as u64;
    let mut v8168: u32 = v8167 & 268435974u32;
    let mut v8169: u32 = v8166.wrapping_add(238739715u32);
    let mut v8170: u32 = v8169.wrapping_sub(v8168);
    let mut v8171: u32 = v8140 ^ v8124;
    let mut v8172: u32 = v8171 ^ 1360443994u32;
    let mut v8173: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8172 as u64
    } else {
        (v8172 as u64)
            << (24 as u64 & 31 as u64)
            | v8172 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8174: u32 = v8170 ^ 121300445u32;
    let mut v8175: u64 = v8174 as u64;
    let mut v8176: u64 = v8175 << 2 as u64;
    let mut v8177: u64 = v8176.wrapping_add((*s).v7621);
    let mut v8178: u64 = temari_payload_read_sized::<4>(ctx, v8177);
    let mut v8179: u32 = v8178 as u32;
    let mut v8180: u64 = v8178 << 32 as u64;
    let mut v8181: u64 = (v8180 as i64 >> 32 as u64)
        as u64;
    let mut v8182: u64 = v8181 ^ (1058325080 as u64);
    let mut v8183: u64 = v8182.wrapping_mul(v8182);
    let mut v8184: u64 = v8183 << 1 as u64;
    let mut v8185: u64 = v8184 & (235084012 as u64);
    let mut v8186: u64 = v8183.wrapping_sub(v8185);
    let mut v8187: u64 = v8186 << 4 as u64;
    let mut v8188: u64 = v8187
        .wrapping_add(1880672096 as u64);
    let mut v8189: u64 = v8188 & (4294967280 as u64);
    let mut v8190: u64 = v8189 ^ (1880672096 as u64);
    let mut v8191: u64 = v8190 << 1 as u64;
    let mut v8192: u64 = v8191 & (2231388704 as u64);
    let mut v8193: u64 = v8190.wrapping_sub(v8192);
    let mut v8194: u32 = v8193 as u32;
    let mut v8195: u32 = v8194.wrapping_add(1115694355u32);
    let mut v8196: u32 = v8154 ^ 654424338u32;
    let mut v8197: u64 = v8196 as u64;
    let mut v8198: u64 = v8197 << 2 as u64;
    let mut v8199: u64 = v8198.wrapping_add((*s).v7355);
    let mut v8200: u64 = temari_payload_read_sized::<4>(ctx, v8199);
    let mut v8201: u32 = v8200 as u32;
    let mut v8202: u32 = v8201 << 1 as u64;
    let mut v8203: u32 = v8202 ^ 2946973482u32;
    let mut v8204: u32 = v8203 << 1 as u64;
    let mut v8205: u32 = v8204 & 1609745608u32;
    let mut v8206: u32 = v8203.wrapping_add(804872804u32);
    let mut v8207: u32 = v8206.wrapping_sub(v8205);
    let mut v8208: u32 = (v8111 as u64 >> 8 as u64)
        as u32;
    let mut v8209: u32 = v8208 & 255u32;
    let mut v8210: u64 = v8209 as u64;
    (*s).v8211 = (*s)
        .v6
        .wrapping_add(18446744073709550064 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8211, v8210);
    let mut v8213: u32 = v8209 ^ 149u32;
    let mut v8214: u32 = v8213 << 1 as u64;
    let mut v8215: u32 = v8214 & 96u32;
    let mut v8216: u32 = v8213.wrapping_add(703070000u32);
    let mut v8217: u32 = v8216.wrapping_sub(v8215);
    let mut v8218: u32 = v8217 ^ 31645498u32;
    let mut v8219: u32 = v8218 << 1 as u64;
    let mut v8220: u32 = v8219 & 7166610u32;
    let mut v8221: u32 = v8218.wrapping_add(389459273u32);
    let mut v8222: u32 = v8221.wrapping_sub(v8220);
    let mut v8223: u32 = v8209 ^ 60u32;
    let mut v8224: u32 = v8223 << 1 as u64;
    let mut v8225: u32 = v8224 & 408u32;
    let mut v8226: u32 = v8223.wrapping_add(3885818572u32);
    let mut v8227: u32 = v8226.wrapping_sub(v8225);
    let mut v8228: u32 = v8227 ^ 1933190860u32;
    let mut v8229: u32 = v8228 << 1 as u64;
    let mut v8230: u32 = v8229 & 675905608u32;
    let mut v8231: u32 = v8228.wrapping_add(1031598116u32);
    let mut v8232: u32 = v8231.wrapping_sub(v8230);
    let mut v8233: u32 = v8232 ^ 2849649874u32;
    let mut v8234: u64 = v8233 as u64;
    let mut v8235: u64 = temari_payload_read_sized::<8>(ctx, (*s).v693);
    let mut v8236: u64 = v8235
        .wrapping_add(18446744072237523098 as u64);
    let mut v8237: u64 = v8234 << 2 as u64;
    let mut v8238: u64 = v8236.wrapping_add(v8237);
    let mut v8239: u64 = temari_payload_read_sized::<4>(ctx, v8238);
    let mut v8240: u32 = v8239 as u32;
    let mut v8241: u32 = v8207 ^ v8201;
    let mut v8242: u32 = v8241 ^ 2684146315u32;
    let mut v8243: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v8242 as u64
    } else {
        (v8242 as u64)
            << (16 as u64 & 31 as u64)
            | v8242 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8244: u32 = v8222 ^ v8240;
    let mut v8245: u32 = v8244 ^ 3157843724u32;
    let mut v8246: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8245 as u64
    } else {
        (v8245 as u64)
            << (8 as u64 & 31 as u64)
            | v8245 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8247: u32 = v8243 ^ v8179;
    let mut v8248: u32 = v8247 ^ v8173;
    let mut v8249: u32 = v8248 ^ v8195;
    let mut v8250: u32 = v8249 ^ v8246;
    let mut v8251: u32 = v8250 ^ v8099;
    let mut v8252: u64 = v8251 as u64;
    (*s).v8253 = (*s)
        .v6
        .wrapping_add(18446744073709549920 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8253, v8252);
    let mut v8255: u32 = v8251 ^ v8104;
    let mut v8256: u64 = v8255 as u64;
    (*s).v8257 = (*s)
        .v6
        .wrapping_add(18446744073709549888 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8257, v8256);
    let mut v8259: u32 = v8255 ^ 4163449403u32;
    let mut v8260: u32 = v8259 ^ v7976;
    let mut v8261: u64 = v8260 as u64;
    (*s).v8262 = (*s)
        .v6
        .wrapping_add(18446744073709550160 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8262, v8261);
    (*s).v8264 = v8260 ^ 3873195812u32;
    let mut v8265: u32 = ((*s).v8264 as u64 >> 8 as u64)
        as u32;
    let mut v8266: u32 = v8265 & 255u32;
    let mut v8267: u64 = v8266 as u64;
    (*s).v8268 = (*s)
        .v6
        .wrapping_add(18446744073709550640 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8268, v8267);
    let mut v8270: u32 = v8266 ^ 95u32;
    let mut v8271: u32 = v8270 << 1 as u64;
    let mut v8272: u32 = v8271 & 68u32;
    let mut v8273: u32 = v8270.wrapping_add(1053837346u32);
    let mut v8274: u32 = v8273.wrapping_sub(v8272);
    let mut v8275: u32 = v8274 ^ 1421986310u32;
    let mut v8276: u32 = v8275 << 1 as u64;
    let mut v8277: u32 = v8276 & 1075977930u32;
    let mut v8278: u32 = v8275.wrapping_add(821395301u32);
    let mut v8279: u32 = v8278.wrapping_sub(v8277);
    let mut v8280: u32 = v8279 ^ 1524956441u32;
    let mut v8281: u64 = v8280 as u64;
    let mut v8282: u64 = v8281 << 2 as u64;
    let mut v8283: u64 = v8282.wrapping_add((*s).v7355);
    let mut v8284: u64 = temari_payload_read_sized::<4>(ctx, v8283);
    let mut v8285: u32 = v8284 as u32;
    let mut v8286: u32 = v8285 << 1 as u64;
    let mut v8287: u32 = v8286 ^ 2946973482u32;
    let mut v8288: u32 = v8287 << 1 as u64;
    let mut v8289: u32 = v8288 & 2886085980u32;
    let mut v8290: u32 = v8287.wrapping_add(1443042990u32);
    let mut v8291: u32 = v8290.wrapping_sub(v8289);
    let mut v8292: u32 = ((*s).v8264 as u64 >> 24 as u64)
        as u32;
    let mut v8293: u64 = v8292 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v4455, v8293);
    let mut v8295: u64 = temari_payload_read_sized::<8>(ctx, (*s).v933);
    (*s).v8296 = v8295
        .wrapping_add(18446744073657387105 as u64);
    let mut v8297: u32 = v8292 << 2 as u64;
    let mut v8298: u32 = v8297 ^ 312u32;
    let mut v8299: u64 = v8298 as u64;
    let mut v8300: u64 = (*s).v8296.wrapping_add(v8299);
    let mut v8301: u64 = temari_payload_read_sized::<4>(ctx, v8300);
    let mut v8302: u32 = v8301 as u32;
    let mut v8303: u32 = v8302 << 1 as u64;
    let mut v8304: u32 = v8303.wrapping_add(348540114u32);
    let mut v8305: u32 = v8304 & 923352730u32;
    let mut v8306: u32 = v8302.wrapping_add(2783430070u32);
    let mut v8307: u32 = v8306.wrapping_sub(v8305);
    let mut v8308: u32 = ((*s).v8264 as u64 >> 16 as u64)
        as u32;
    let mut v8309: u32 = v8308 & 255u32;
    let mut v8310: u64 = v8309 as u64;
    (*s).v8311 = (*s)
        .v6
        .wrapping_add(18446744073709550256 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8311, v8310);
    let mut v8313: u32 = v8309 ^ 194u32;
    let mut v8314: u32 = ((*s).v8264 as u64 >> 15 as u64)
        as u32;
    let mut v8315: u32 = v8314 & 72u32;
    let mut v8316: u32 = v8313.wrapping_sub(v8315);
    let mut v8317: u32 = v8316.wrapping_add(1530474532u32);
    let mut v8318: u32 = v8317 ^ 439951252u32;
    let mut v8319: u32 = v8318 << 1 as u64;
    let mut v8320: u32 = v8319 & 27382u32;
    let mut v8321: u32 = v8318.wrapping_add(542700923u32);
    let mut v8322: u32 = v8321.wrapping_sub(v8320);
    let mut v8323: u32 = (*s).v8264 & 255u32;
    let mut v8324: u64 = v8323 as u64;
    (*s).v8325 = (*s)
        .v6
        .wrapping_add(18446744073709549992 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8325, v8324);
    let mut v8327: u32 = v8323 ^ 25u32;
    let mut v8328: u32 = v8327 << 1 as u64;
    let mut v8329: u32 = v8328 & 20u32;
    let mut v8330: u32 = v8327.wrapping_add(164134666u32);
    let mut v8331: u32 = v8330.wrapping_sub(v8329);
    let mut v8332: u32 = v8331 ^ 30034826u32;
    let mut v8333: u32 = v8332 << 1 as u64;
    let mut v8334: u32 = v8333 & 270278670u32;
    let mut v8335: u32 = v8332.wrapping_add(1058934791u32);
    let mut v8336: u32 = v8335.wrapping_sub(v8334);
    let mut v8337: u32 = v8307 ^ 2160923680u32;
    let mut v8338: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8337 as u64
    } else {
        (v8337 as u64)
            << (24 as u64 & 31 as u64)
            | v8337 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8339: u32 = v8336 ^ 924591136u32;
    let mut v8340: u64 = v8339 as u64;
    let mut v8341: u64 = v8340 << 2 as u64;
    let mut v8342: u64 = v8341.wrapping_add((*s).v8296);
    let mut v8343: u64 = temari_payload_read_sized::<4>(ctx, v8342);
    let mut v8344: u32 = v8343 as u32;
    let mut v8345: u32 = v8344 << 1 as u64;
    let mut v8346: u32 = v8345.wrapping_add(348540114u32);
    let mut v8347: u32 = v8346 & 538607868u32;
    let mut v8348: u32 = v8344.wrapping_add(2591057639u32);
    let mut v8349: u32 = v8348.wrapping_sub(v8347);
    let mut v8350: u32 = v8291 ^ v8285;
    let mut v8351: u32 = v8350 ^ 3859195457u32;
    let mut v8352: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8351 as u64
    } else {
        (v8351 as u64)
            << (8 as u64 & 31 as u64)
            | v8351 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8353: u32 = v8322 ^ 1633213064u32;
    let mut v8354: u64 = v8353 as u64;
    let mut v8355: u64 = v8354 << 2 as u64;
    let mut v8356: u64 = v8355.wrapping_add((*s).v7621);
    let mut v8357: u64 = temari_payload_read_sized::<4>(ctx, v8356);
    let mut v8358: u32 = v8357 as u32;
    let mut v8359: u64 = v8357 << 32 as u64;
    let mut v8360: u64 = (v8359 as i64 >> 32 as u64)
        as u64;
    let mut v8361: u64 = v8360 ^ (1058325080 as u64);
    let mut v8362: u64 = v8361.wrapping_mul(v8361);
    let mut v8363: u64 = v8362 << 1 as u64;
    let mut v8364: u64 = v8363 & (157598240 as u64);
    let mut v8365: u64 = v8362.wrapping_sub(v8364);
    let mut v8366: u32 = v8365 as u32;
    let mut v8367: u32 = v8366 << 4 as u64;
    let mut v8368: u32 = v8367.wrapping_add(3408269568u32);
    let mut v8369: u32 = v8368 ^ 3408269568u32;
    let mut v8370: u32 = v8369 << 1 as u64;
    let mut v8371: u32 = v8370 & 3678688000u32;
    let mut v8372: u32 = v8369.wrapping_add(1839344010u32);
    let mut v8373: u32 = v8372.wrapping_sub(v8371);
    let mut v8374: u32 = v8373 ^ v8358;
    let mut v8375: u32 = v8374 ^ 972562270u32;
    let mut v8376: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v8375 as u64
    } else {
        (v8375 as u64)
            << (16 as u64 & 31 as u64)
            | v8375 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8377: u32 = v8338 ^ v8352;
    let mut v8378: u32 = v8377 ^ v8349;
    let mut v8379: u32 = v8378 ^ v8376;
    let mut v8380: u32 = v8379 ^ v8251;
    let mut v8381: u64 = v8380 as u64;
    let mut v8382: u32 = v8259 ^ v8380;
    let mut v8383: u64 = v8382 as u64;
    (*s).v8384 = (*s)
        .v6
        .wrapping_add(18446744073709549816 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8384, v8381);
    temari_payload_write_sized::<4>(ctx, (*s).v683, v8383);
    let mut v8387: u32 = v8259 ^ v8108;
    let mut v8388: u64 = v8387 as u64;
    (*s).v8389 = (*s)
        .v6
        .wrapping_add(18446744073709549928 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8389, v8388);
    let mut v8391: u32 = v8387 ^ 1810024744u32;
    let mut v8392: u64 = v8391 as u64;
    let mut v8393: u32 = v8387 ^ 3u32;
    let mut v8394: u64 = v8393 as u64;
    let mut v8395: u32 = v8382 ^ 1u32;
    let mut v8396: u64 = v8395 as u64;
    let mut v8397: u64 = v8396 << 32 as u64;
    let mut v8398: u32 = v8382 ^ 866320496u32;
    let mut v8399: u64 = v8398 as u64;
    let mut v8400: u64 = v8397 | v8399;
    let mut v8401: u64 = v8394 << 32 as u64;
    let mut v8402: u64 = v8401 | v8392;
    let mut v8403: u64 = v8402 ^ v8400;
    let mut v8404: u64 = v8403 >> 3 as u64;
    let mut v8405: u32 = v8404 as u32;
    let mut v8406: u32 = v8405 ^ 4189048004u32;
    (*s).v8407 = (if 3 as u64 & 31 as u64
        == 0 as u64
    {
        v8406 as u64
    } else {
        (v8406 as u64)
            << (3 as u64 & 31 as u64)
            | v8406 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        3 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8408: u64 = (*s).v8407 as u64;
    (*s).v8409 = (*s)
        .v6
        .wrapping_add(18446744073709550168 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8409, v8408);
    let mut v8411: u32 = (*s).v8407 ^ (*s).v8264;
    let mut v8412: u32 = (v8411 as u64 >> 16 as u64)
        as u32;
    let mut v8413: u32 = v8412 & 255u32;
    let mut v8414: u64 = v8413 as u64;
    (*s).v8415 = (*s)
        .v6
        .wrapping_add(18446744073709549952 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8415, v8414);
    let mut v8417: u32 = v8413 ^ 208u32;
    let mut v8418: u32 = v8417 << 1 as u64;
    let mut v8419: u32 = v8418 & 396u32;
    let mut v8420: u32 = v8417.wrapping_add(489964486u32);
    let mut v8421: u32 = v8420.wrapping_sub(v8419);
    let mut v8422: u32 = v8421 ^ 208982870u32;
    let mut v8423: u32 = v8422 << 1 as u64;
    let mut v8424: u32 = v8423 & 33619924u32;
    let mut v8425: u32 = v8422.wrapping_add(185237482u32);
    let mut v8426: u32 = v8425.wrapping_sub(v8424);
    let mut v8427: u32 = v8411 & 255u32;
    let mut v8428: u64 = v8427 as u64;
    (*s).v8429 = (*s)
        .v6
        .wrapping_add(18446744073709549960 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8429, v8428);
    let mut v8431: u32 = v8427 ^ 103u32;
    let mut v8432: u32 = v8431 << 1 as u64;
    let mut v8433: u32 = v8432 & 352u32;
    let mut v8434: u32 = v8431.wrapping_add(43050160u32);
    let mut v8435: u32 = v8434.wrapping_sub(v8433);
    let mut v8436: u32 = v8435 ^ 1109680u32;
    let mut v8437: u32 = v8436 << 1 as u64;
    let mut v8438: u32 = v8437 & 16778090u32;
    let mut v8439: u32 = v8436.wrapping_add(367034805u32);
    let mut v8440: u32 = v8439.wrapping_sub(v8438);
    let mut v8441: u32 = v8426 ^ 441118677u32;
    let mut v8442: u64 = v8441 as u64;
    let mut v8443: u64 = v8442 << 2 as u64;
    let mut v8444: u64 = v8443.wrapping_add((*s).v7355);
    let mut v8445: u64 = temari_payload_read_sized::<4>(ctx, v8444);
    let mut v8446: u32 = v8445 as u32;
    let mut v8447: u32 = v8446 << 1 as u64;
    let mut v8448: u32 = v8447 ^ 2946973482u32;
    let mut v8449: u32 = v8448 << 1 as u64;
    let mut v8450: u32 = v8449 & 2458980004u32;
    let mut v8451: u32 = v8448.wrapping_add(1229490003u32);
    let mut v8452: u32 = v8451.wrapping_sub(v8450);
    let mut v8453: u32 = (v8411 as u64 >> 8 as u64)
        as u32;
    let mut v8454: u32 = v8453 & 255u32;
    let mut v8455: u64 = v8454 as u64;
    (*s).v8456 = (*s)
        .v6
        .wrapping_add(18446744073709549832 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8456, v8455);
    let mut v8458: u32 = v8454 ^ 205u32;
    let mut v8459: u32 = v8458 << 1 as u64;
    let mut v8460: u32 = v8459 & 40u32;
    let mut v8461: u32 = v8458.wrapping_add(2422230804u32);
    let mut v8462: u32 = v8461.wrapping_sub(v8460);
    let mut v8463: u32 = v8462 ^ 272715092u32;
    let mut v8464: u32 = v8463 << 1 as u64;
    let mut v8465: u32 = v8464 & 4243498u32;
    let mut v8466: u32 = v8463.wrapping_add(560488469u32);
    let mut v8467: u32 = v8466.wrapping_sub(v8465);
    let mut v8468: u32 = v8440 ^ 392203194u32;
    let mut v8469: u64 = v8468 as u64;
    let mut v8470: u64 = v8469 << 2 as u64;
    let mut v8471: u64 = v8470.wrapping_add((*s).v7621);
    let mut v8472: u64 = temari_payload_read_sized::<4>(ctx, v8471);
    let mut v8473: u32 = v8472 as u32;
    let mut v8474: u32 = v8467 ^ 2705941009u32;
    let mut v8475: u64 = v8474 as u64;
    let mut v8476: u64 = v8475 << 2 as u64;
    let mut v8477: u64 = v8476.wrapping_add((*s).v8296);
    let mut v8478: u64 = temari_payload_read_sized::<4>(ctx, v8477);
    let mut v8479: u64 = v8478 << 1 as u64;
    let mut v8480: u64 = v8479
        .wrapping_add(348540114 as u64);
    let mut v8481: u64 = v8480 & (4108524140 as u64);
    let mut v8482: u64 = v8478.wrapping_sub(v8481);
    let mut v8483: u32 = v8482 as u32;
    let mut v8484: u32 = v8483.wrapping_add(81048479u32);
    let mut v8485: u32 = v8484 ^ 3778545243u32;
    let mut v8486: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8485 as u64
    } else {
        (v8485 as u64)
            << (8 as u64 & 31 as u64)
            | v8485 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8487: u64 = v8472 << 32 as u64;
    let mut v8488: u64 = (v8487 as i64 >> 32 as u64)
        as u64;
    let mut v8489: u64 = v8488 ^ (1058325080 as u64);
    let mut v8490: u64 = v8489.wrapping_mul(v8489);
    let mut v8491: u64 = v8490 << 1 as u64;
    let mut v8492: u64 = v8491 & (239503814 as u64);
    let mut v8493: u64 = v8490.wrapping_sub(v8492);
    let mut v8494: u64 = v8493 << 4 as u64;
    let mut v8495: u64 = v8494
        .wrapping_add(1916030512 as u64);
    let mut v8496: u64 = v8495 & (4294967280 as u64);
    let mut v8497: u64 = v8496 ^ (1916030512 as u64);
    let mut v8498: u64 = v8497 << 1 as u64;
    let mut v8499: u64 = v8498 & (4239418080 as u64);
    let mut v8500: u64 = v8497.wrapping_sub(v8499);
    let mut v8501: u32 = v8500 as u32;
    let mut v8502: u32 = v8501.wrapping_add(2119709053u32);
    let mut v8503: u32 = (v8411 as u64 >> 24 as u64)
        as u32;
    let mut v8504: u64 = v8503 as u64;
    (*s).v8505 = (*s)
        .v6
        .wrapping_add(18446744073709549840 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8505, v8504);
    let mut v8507: u32 = v8503 << 2 as u64;
    let mut v8508: u32 = v8507 ^ 596u32;
    let mut v8509: u64 = v8508 as u64;
    let mut v8510: u64 = (*s).v7621.wrapping_add(v8509);
    let mut v8511: u64 = temari_payload_read_sized::<4>(ctx, v8510);
    let mut v8512: u32 = v8511 as u32;
    let mut v8513: u64 = v8511 << 32 as u64;
    let mut v8514: u64 = (v8513 as i64 >> 32 as u64)
        as u64;
    let mut v8515: u64 = v8514 ^ (1058325080 as u64);
    let mut v8516: u64 = v8515.wrapping_mul(v8515);
    let mut v8517: u64 = v8516 << 1 as u64;
    let mut v8518: u64 = v8517 & (228327162 as u64);
    let mut v8519: u64 = v8516.wrapping_sub(v8518);
    let mut v8520: u32 = v8519 as u32;
    let mut v8521: u32 = v8520 << 4 as u64;
    let mut v8522: u32 = v8521.wrapping_add(3974100944u32);
    let mut v8523: u32 = v8522 ^ 3974100944u32;
    let mut v8524: u32 = v8523 << 1 as u64;
    let mut v8525: u32 = v8524 & 1160277024u32;
    let mut v8526: u32 = v8523.wrapping_add(580138527u32);
    let mut v8527: u32 = v8526.wrapping_sub(v8525);
    let mut v8528: u32 = v8452 ^ v8446;
    let mut v8529: u32 = v8528 ^ 4182587324u32;
    let mut v8530: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v8529 as u64
    } else {
        (v8529 as u64)
            << (16 as u64 & 31 as u64)
            | v8529 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8531: u32 = v8527 ^ v8512;
    let mut v8532: u32 = v8531 ^ 1993212107u32;
    let mut v8533: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8532 as u64
    } else {
        (v8532 as u64)
            << (24 as u64 & 31 as u64)
            | v8532 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8534: u32 = v8530 ^ v8473;
    let mut v8535: u32 = v8534 ^ v8486;
    let mut v8536: u32 = v8535 ^ v8502;
    let mut v8537: u32 = v8536 ^ v8533;
    (*s).v8538 = v8537 ^ v8380;
    (*s).v8539 = (*s).v8538 as u64;
    let mut v8540: u32 = v8382 ^ 206669482u32;
    let mut v8541: u64 = v8540 as u64;
    (*s).v8542 = (*s)
        .v6
        .wrapping_add(18446744073709549824 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8542, v8541);
    (*s).v8544 = v8540 ^ (*s).v8538;
    return 6 as u32;
}

