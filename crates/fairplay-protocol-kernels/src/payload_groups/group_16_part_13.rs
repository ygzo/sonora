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
pub(crate) unsafe fn temari_payload_block_43ad19_chunk_13(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_43ad19_state,
) -> u32 {
    let mut v18243: u64 = (*s).v18242
        & (4294967295 as u64);
    let mut v18244: u8 = ((v18243
        == (2101346303 as u64)) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v18245: u32 = if v18244 as i32 != 0 {
        (*s).v18240
    } else {
        (*s).v18241
    };
    let mut v18246: u64 = v18245 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6391, v18246);
    let mut v18248: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6397);
    let mut v18249: u64 = v18248 ^ (*s).v18210;
    let mut v18250: u32 = v18249 as u32;
    let mut v18251: u32 = v18250 ^ 1184177732u32;
    let mut v18252: u64 = v18251 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6397, v18252);
    let mut v18254: u32 = if v18244 as i32 != 0 {
        (*s).v18241
    } else {
        v18251
    };
    let mut v18255: u64 = v18254 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5065, v18255);
    let mut v18257: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6234);
    let mut v18258: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7068);
    let mut v18259: u64 = v18258 ^ (*s).v18210;
    let mut v18260: u32 = v18259 as u32;
    let mut v18261: u32 = v18260 ^ 2590470440u32;
    let mut v18262: u64 = v18261 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v923, v18262);
    let mut v18264: u32 = v18257 as u32;
    let mut v18265: u32 = v18264 & 255u32;
    let mut v18266: u32 = if v18244 as i32 != 0 {
        v18261
    } else {
        (*s).v18240
    };
    let mut v18267: u64 = v18266 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5727, v18267);
    let mut v18269: u64 = v18257 >> 6 as u64;
    let mut v18270: u64 = v18269 & (1020 as u64);
    let mut v18271: u64 = v18270 ^ (880 as u64);
    let mut v18272: u64 = v18271.wrapping_add((*s).v18052);
    let mut v18273: u64 = temari_payload_read_sized::<4>(ctx, v18272);
    let mut v18274: u64 = v18257 >> 24 as u64;
    let mut v18275: u64 = v18274 & (255 as u64);
    let mut v18276: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v18277: u64 = v18275 << 2 as u64;
    let mut v18278: u64 = v18277 ^ (856 as u64);
    let mut v18279: u64 = v18278
        .wrapping_add(18446744073675450582 as u64);
    let mut v18280: u64 = v18279.wrapping_add(v18276);
    let mut v18281: u64 = temari_payload_read_sized::<4>(ctx, v18280);
    let mut v18282: u64 = v18257 >> 14 as u64;
    let mut v18283: u64 = v18282 & (1020 as u64);
    let mut v18284: u64 = v18283 ^ (528 as u64);
    let mut v18285: u64 = v18284.wrapping_add((*s).v18052);
    let mut v18286: u64 = temari_payload_read_sized::<4>(ctx, v18285);
    let mut v18287: u32 = v18265 ^ 95u32;
    let mut v18288: u32 = v18287 << 1 as u64;
    let mut v18289: u32 = v18288 & 88u32;
    let mut v18290: u32 = v18287.wrapping_add(4239106348u32);
    let mut v18291: u32 = v18290.wrapping_sub(v18289);
    let mut v18292: u32 = v18291 ^ 2014049025u32;
    let mut v18293: u32 = v18292 << 1 as u64;
    let mut v18294: u32 = v18293 & 151019180u32;
    let mut v18295: u32 = v18292.wrapping_add(629878614u32);
    let mut v18296: u32 = v18295.wrapping_sub(v18294);
    let mut v18297: u32 = v18296 << 2 as u64;
    let mut v18298: u32 = v18297 ^ 2225993288u32;
    let mut v18299: u64 = v18298 as u64;
    let mut v18300: u64 = (*s).v17877.wrapping_add(v18299);
    let mut v18301: u64 = temari_payload_read_sized::<4>(ctx, v18300);
    let mut v18302: u32 = v18265 ^ 75u32;
    let mut v18303: u32 = v18302 << 1 as u64;
    let mut v18304: u32 = v18303 & 6u32;
    let mut v18305: u32 = v18302.wrapping_add(411149827u32);
    let mut v18306: u32 = v18305.wrapping_sub(v18304);
    let mut v18307: u32 = v18306 ^ 42279459u32;
    let mut v18308: u32 = v18307 << 1 as u64;
    let mut v18309: u32 = v18308 & 67109832u32;
    let mut v18310: u32 = v18307.wrapping_sub(v18309);
    let mut v18311: u32 = v18310.wrapping_add(43528676u32);
    let mut v18312: u32 = v18311 ^ 412923252u32;
    let mut v18313: u32 = v18312 << 1 as u64;
    let mut v18314: u32 = v18313.wrapping_add(711357224u32);
    let mut v18315: u32 = v18314 & 1506955846u32;
    let mut v18316: u32 = v18312.wrapping_add(2182898359u32);
    let mut v18317: u32 = v18316.wrapping_sub(v18315);
    let mut v18318: u32 = v18301 as u32;
    let mut v18319: u32 = v18317 ^ v18318;
    let mut v18320: u32 = v18319 ^ v18311;
    let mut v18321: u32 = v18320 ^ 2714119206u32;
    let mut v18322: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18321 as u64
    } else {
        (v18321 as u64)
            << (16 as u64 & 31 as u64)
            | v18321 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18323: u32 = v18286 as u32;
    let mut v18324: u32 = v18323 << 1 as u64;
    let mut v18325: u32 = v18324.wrapping_add(1184525914u32);
    let mut v18326: u32 = v18325 & 2030378872u32;
    let mut v18327: u32 = v18323.wrapping_add(3754936041u32);
    let mut v18328: u32 = v18327.wrapping_sub(v18326);
    let mut v18329: u64 = v18281 ^ v18275;
    let mut v18330: u32 = v18329 as u32;
    let mut v18331: u32 = v18330 ^ 3704530119u32;
    let mut v18332: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18331 as u64
    } else {
        (v18331 as u64)
            << (8 as u64 & 31 as u64)
            | v18331 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18333: u32 = v18328 ^ v18332;
    let mut v18334: u32 = v18333 ^ v18322;
    let mut v18335: u32 = v18334 & 2u32;
    let mut v18336: u32 = v18335 | 1111774380u32;
    let mut v18337: u32 = v18273 as u32;
    let mut v18338: u32 = v18337 << 1 as u64;
    let mut v18339: u32 = v18338.wrapping_add(110784090u32);
    let mut v18340: u32 = v18339 & 848704238u32;
    let mut v18341: u32 = v18337.wrapping_add(3164098724u32);
    let mut v18342: u32 = v18341.wrapping_sub(v18340);
    let mut v18343: u32 = v18342 ^ 781036018u32;
    let mut v18344: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18343 as u64
    } else {
        (v18343 as u64)
            << (24 as u64 & 31 as u64)
            | v18343 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18345: u32 = v18335 & v18344;
    let mut v18346: u8 = ((v18345 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v18347: u32 = 1111774380u32.wrapping_sub(v18335);
    let mut v18348: u32 = v18334 & 4294967293u32;
    let mut v18349: u32 = v18348 ^ 2177842868u32;
    let mut v18350: u32 = v18349 << 1 as u64;
    let mut v18351: u32 = v18350 & 1698385528u32;
    let mut v18352: u32 = v18349.wrapping_add(2996676412u32);
    let mut v18353: u32 = v18352.wrapping_sub(v18351);
    let mut v18354: u32 = v18353 ^ 781199166u32;
    let mut v18355: u32 = v18354 << 1 as u64;
    let mut v18356: u32 = v18355 & 524883562u32;
    let mut v18357: u32 = v18354.wrapping_add(262441781u32);
    let mut v18358: u32 = v18357.wrapping_sub(v18356);
    let mut v18359: u32 = if v18346 as i32 != 0 {
        v18336
    } else {
        v18347
    };
    let mut v18360: u32 = v18344.wrapping_add(3183192916u32);
    let mut v18361: u32 = v18360.wrapping_add(v18359);
    let mut v18362: u32 = v18361 << 1 as u64;
    let mut v18363: u32 = v18362 & 853039060u32;
    let mut v18364: u32 = v18361.wrapping_add(426519530u32);
    let mut v18365: u32 = v18364.wrapping_sub(v18363);
    let mut v18366: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7210);
    let mut v18367: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8253);
    let mut v18368: u32 = v18367 as u32;
    let mut v18369: u64 = v18367 ^ v18366;
    let mut v18370: u32 = v18369 as u32;
    let mut v18371: u32 = v18370 ^ 2204547861u32;
    let mut v18372: u32 = v18365 ^ v18368;
    let mut v18373: u32 = v18372 ^ v18358;
    let mut v18374: u32 = v18373 ^ 849373858u32;
    let mut v18375: u32 = if v18244 as i32 != 0 {
        v18371
    } else {
        v18374
    };
    let mut v18376: u64 = v18375 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6234, v18376);
    let mut v18378: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6720);
    let mut v18379: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6735);
    let mut v18380: u64 = v18379 ^ v18378;
    let mut v18381: u64 = temari_payload_read_sized::<4>(ctx, (*s).v897);
    let mut v18382: u64 = v18381 ^ v18380;
    let mut v18383: u32 = v18382 as u32;
    let mut v18384: u32 = v18383 ^ 2862992463u32;
    let mut v18385: u64 = v18384 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v897, v18385);
    let mut v18387: u32 = if v18244 as i32 != 0 {
        v18384
    } else {
        v18371
    };
    let mut v18388: u64 = v18387 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v7210, v18388);
    let mut v18390: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6338);
    let mut v18391: u32 = v18390 as u32;
    let mut v18392: u32 = v18391 ^ 242u32;
    let mut v18393: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6340);
    let mut v18394: u32 = v18393 as u32;
    let mut v18395: u32 = v18394 << 1 as u64;
    let mut v18396: u32 = v18395 & 16u32;
    let mut v18397: u32 = v18391 ^ 192u32;
    let mut v18398: u32 = v18395 & 58u32;
    let mut v18399: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6253);
    let mut v18400: u32 = v18399 as u32;
    let mut v18401: u32 = v18400 ^ 2u32;
    let mut v18402: u32 = v18401 << 1 as u64;
    let mut v18403: u32 = v18402 & 318u32;
    let mut v18404: u32 = v18401.wrapping_add(4111891871u32);
    let mut v18405: u32 = v18404.wrapping_sub(v18403);
    let mut v18406: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6301);
    let mut v18407: u32 = v18406 as u32;
    let mut v18408: u32 = v18407 ^ 49u32;
    let mut v18409: u32 = v18408 << 1 as u64;
    let mut v18410: u32 = v18409 & 370u32;
    let mut v18411: u32 = v18408.wrapping_add(140430521u32);
    let mut v18412: u32 = v18411.wrapping_sub(v18410);
    let mut v18413: u32 = v18412 ^ 4638127u32;
    let mut v18414: u32 = v18413 << 1 as u64;
    let mut v18415: u32 = v18414 & 6038u32;
    let mut v18416: u32 = v18413.wrapping_add(101323u32);
    let mut v18417: u32 = v18416.wrapping_sub(v18415);
    let mut v18418: u32 = v18392.wrapping_add(24819976u32);
    let mut v18419: u32 = v18418.wrapping_sub(v18396);
    let mut v18420: u32 = v18419 ^ 7252265u32;
    let mut v18421: u32 = v18420 << 1 as u64;
    let mut v18422: u32 = v18421 & 35653378u32;
    let mut v18423: u32 = v18420.wrapping_add(1494754177u32);
    let mut v18424: u32 = v18423.wrapping_sub(v18422);
    let mut v18425: u32 = v18397.wrapping_add(1057944861u32);
    let mut v18426: u32 = v18425.wrapping_sub(v18398);
    let mut v18427: u32 = v18426 ^ 460256596u32;
    let mut v18428: u32 = v18427 << 1 as u64;
    let mut v18429: u32 = v18428 & 1220545952u32;
    let mut v18430: u32 = v18427.wrapping_sub(v18429);
    let mut v18431: u32 = v18430.wrapping_add(1072979664u32);
    let mut v18432: u32 = v18430 << 1 as u64;
    let mut v18433: u32 = v18432.wrapping_add(2145959328u32);
    let mut v18434: u32 = v18433 ^ 925416558u32;
    let mut v18435: u32 = v18434 << 1 as u64;
    let mut v18436: u32 = v18435 & 68u32;
    let mut v18437: u32 = v18434.wrapping_add(34u32);
    let mut v18438: u32 = v18437.wrapping_sub(v18436);
    let mut v18439: u32 = v18431 & 139u32;
    let mut v18440: u32 = v18439 ^ 136u32;
    let mut v18441: u32 = v18440 << 1 as u64;
    let mut v18442: u32 = v18441 & 274u32;
    let mut v18443: u32 = v18440.wrapping_add(2420137133u32);
    let mut v18444: u32 = v18443.wrapping_sub(v18442);
    let mut v18445: u32 = v18444 ^ 2017613872u32;
    let mut v18446: u32 = v18445 << 1 as u64;
    let mut v18447: u32 = v18446 & 1073742426u32;
    let mut v18448: u32 = v18445.wrapping_add(2801287469u32);
    let mut v18449: u32 = v18448.wrapping_sub(v18447);
    let mut v18450: u32 = v18438 & 296u32;
    let mut v18451: u32 = v18450 ^ 4294852511u32;
    let mut v18452: u32 = v18431 ^ 1319593891u32;
    let mut v18453: u32 = v18450 << 1 as u64;
    let mut v18454: u32 = v18453 ^ 64u32;
    let mut v18455: u32 = v18452.wrapping_add(114753u32);
    let mut v18456: u32 = v18455.wrapping_add(v18451);
    let mut v18457: u32 = v18456.wrapping_add(v18454);
    let mut v18458: u32 = v18457 ^ 904844734u32;
    let mut v18459: u32 = v18457 << 1 as u64;
    let mut v18460: u32 = v18459 & 1809689468u32;
    let mut v18461: u32 = v18460.wrapping_add(v18458);
    let mut v18462: u32 = v18461.wrapping_add(1124930u32);
    let mut v18463: u32 = v18461.wrapping_add(1242638914u32);
    let mut v18464: u32 = v18461 << 1 as u64;
    let mut v18465: u32 = v18464.wrapping_add(2249860u32);
    let mut v18466: u32 = v18462 & 2240651u32;
    let mut v18467: u32 = v18465 & 4219136u32;
    let mut v18468: u32 = v18466.wrapping_add(527792768u32);
    let mut v18469: u32 = v18468.wrapping_sub(v18467);
    let mut v18470: u32 = v18463 & 1427180404u32;
    let mut v18471: u32 = v18463 << 1 as u64;
    let mut v18472: u32 = v18471 & 2720011264u32;
    let mut v18473: u32 = v18431 & 116u32;
    let mut v18474: u32 = v18433 & 128u32;
    let mut v18475: u32 = v18473.wrapping_add(436228674u32);
    let mut v18476: u32 = v18475.wrapping_sub(v18474);
    let mut v18477: u32 = v18476 ^ 237113424u32;
    let mut v18478: u32 = v18477 << 1 as u64;
    let mut v18479: u32 = v18478 & 4194344u32;
    let mut v18480: u32 = v18477.wrapping_add(136854548u32);
    let mut v18481: u32 = v18480.wrapping_sub(v18479);
    let mut v18482: u32 = v18470.wrapping_add(2074009098u32);
    let mut v18483: u32 = v18482.wrapping_sub(v18472);
    let mut v18484: u32 = v18481 ^ v18483;
    let mut v18485: u32 = v18484 ^ 1737793592u32;
    let mut v18486: u32 = v18449 ^ v18469;
    let mut v18487: u32 = v18486 ^ 1368342459u32;
    let mut v18488: u32 = v18487 | v18485;
    let mut v18489: u32 = v18488 << 1 as u64;
    let mut v18490: u32 = v18489 & 924671098u32;
    let mut v18491: u32 = v18488.wrapping_add(462335549u32);
    let mut v18492: u32 = v18491.wrapping_sub(v18490);
    let mut v18493: u32 = v18424 ^ 1477194609u32;
    let mut v18494: u64 = v18493 as u64;
    let mut v18495: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v18496: u64 = v18495
        .wrapping_add(18446744071780628166 as u64);
    let mut v18497: u64 = v18494 << 2 as u64;
    let mut v18498: u64 = v18497.wrapping_add(v18496);
    let mut v18499: u64 = temari_payload_read_sized::<4>(ctx, v18498);
    let mut v18500: u32 = v18499 as u32;
    let mut v18501: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6238);
    let mut v18502: u32 = v18501 as u32;
    let mut v18503: u32 = v18502 ^ 20u32;
    let mut v18504: u32 = v18503.wrapping_add(2175613183u32);
    let mut v18505: u32 = v18504 ^ 1264381686u32;
    let mut v18506: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v18507: u64 = v18506
        .wrapping_add(18446744072019234897 as u64);
    let mut v18508: u64 = v18501 << 2 as u64;
    let mut v18509: u64 = v18508
        & (17179869180 as u64);
    let mut v18510: u64 = v18509 ^ (296 as u64);
    let mut v18511: u64 = v18510.wrapping_add(v18507);
    let mut v18512: u64 = temari_payload_read_sized::<4>(ctx, v18511);
    let mut v18513: u32 = v18512 as u32;
    let mut v18514: u32 = v18505.wrapping_add(v18513);
    let mut v18515: u32 = v18504 << 1 as u64;
    let mut v18516: u32 = v18515 & 35148268u32;
    let mut v18517: u32 = v18514.wrapping_add(v18516);
    let mut v18518: u32 = v18517 << 1 as u64;
    let mut v18519: u32 = v18518.wrapping_add(288045090u32);
    let mut v18520: u32 = v18519 & 300341686u32;
    let mut v18521: u32 = v18407 ^ 3u32;
    let mut v18522: u32 = v18521 << 1 as u64;
    let mut v18523: u32 = v18522 & 108u32;
    let mut v18524: u32 = v18521.wrapping_add(1768592182u32);
    let mut v18525: u32 = v18524.wrapping_sub(v18523);
    let mut v18526: u32 = v18525 ^ 722113334u32;
    let mut v18527: u32 = v18526 << 1 as u64;
    let mut v18528: u32 = v18527 & 2147496098u32;
    let mut v18529: u32 = v18526.wrapping_add(1888811089u32);
    let mut v18530: u32 = v18529.wrapping_sub(v18528);
    let mut v18531: u32 = v18400 ^ 232u32;
    let mut v18532: u32 = v18531 << 1 as u64;
    let mut v18533: u32 = v18532 & 320u32;
    let mut v18534: u32 = v18531.wrapping_add(1167315872u32);
    let mut v18535: u32 = v18534.wrapping_sub(v18533);
    let mut v18536: u32 = v18535 ^ 93540000u32;
    let mut v18537: u32 = v18536 << 1 as u64;
    let mut v18538: u32 = v18537 & 2147558840u32;
    let mut v18539: u32 = v18536.wrapping_sub(v18538);
    let mut v18540: u32 = v18539.wrapping_add(1678160604u32);
    let mut v18541: u32 = v18540 ^ 604385213u32;
    let mut v18542: u32 = v18541 << 1 as u64;
    let mut v18543: u32 = v18542.wrapping_add(711357224u32);
    let mut v18544: u32 = v18543 & 711880554u32;
    let mut v18545: u32 = v18541.wrapping_add(1785360713u32);
    let mut v18546: u32 = v18545.wrapping_sub(v18544);
    let mut v18547: u32 = v18405 ^ 1729460183u32;
    let mut v18548: u32 = v18547 << 1 as u64;
    let mut v18549: u32 = v18548 & 67375474u32;
    let mut v18550: u32 = v18547.wrapping_add(2859919545u32);
    let mut v18551: u32 = v18550.wrapping_sub(v18549);
    let mut v18552: u32 = v18551 ^ 947249719u32;
    let mut v18553: u64 = v18552 as u64;
    let mut v18554: u64 = v18553 << 2 as u64;
    let mut v18555: u64 = v18554.wrapping_add(v18496);
    let mut v18556: u64 = temari_payload_read_sized::<4>(ctx, v18555);
    let mut v18557: u32 = v18556 as u32;
    let mut v18558: u32 = v18530 ^ 854915134u32;
    let mut v18559: u64 = v18558 as u64;
    let mut v18560: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v18561: u64 = v18560
        .wrapping_add(18446744073675450582 as u64);
    let mut v18562: u64 = v18559 << 2 as u64;
    let mut v18563: u64 = v18561.wrapping_add(v18562);
    let mut v18564: u64 = temari_payload_read_sized::<4>(ctx, v18563);
    let mut v18565: u32 = v18517.wrapping_add(1099499756u32);
    let mut v18566: u32 = v18565.wrapping_sub(v18520);
    let mut v18567: u32 = v18566 ^ 4251294679u32;
    let mut v18568: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18567 as u64
    } else {
        (v18567 as u64)
            << (8 as u64 & 31 as u64)
            | v18567 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18569: u32 = v18546 ^ v18557;
    let mut v18570: u32 = v18569 ^ v18540;
    let mut v18571: u32 = v18570 ^ 4117121259u32;
    let mut v18572: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18571 as u64
    } else {
        (v18571 as u64)
            << (24 as u64 & 31 as u64)
            | v18571 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18573: u32 = v18492 ^ v18500;
    let mut v18574: u32 = v18573 ^ 322878542u32;
    let mut v18575: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18574 as u64
    } else {
        (v18574 as u64)
            << (16 as u64 & 31 as u64)
            | v18574 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18576: u64 = v18380 ^ v18564;
    let mut v18577: u32 = v18576 as u32;
    let mut v18578: u32 = v18417 ^ v18577;
    let mut v18579: u32 = v18578 ^ v18568;
    let mut v18580: u32 = v18579 ^ v18572;
    let mut v18581: u32 = v18580 ^ v18575;
    let mut v18582: u32 = v18581 ^ 3929904659u32;
    let mut v18583: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7016);
    let mut v18584: u64 = v18583
        & (4294967295 as u64);
    let mut v18585: u8 = ((v18584
        == (2101346303 as u64)) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v18586: u64 = temari_payload_read_sized::<4>(ctx, (*s).v923);
    let mut v18587: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6397);
    let mut v18588: u64 = if v18585 as i32 != 0 {
        v18587
    } else {
        v18586
    };
    let mut v18589: u64 = v18588
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v923, v18589);
    let mut v18591: u64 = temari_payload_read_sized::<4>(ctx, (*s).v897);
    let mut v18592: u32 = v18591 as u32;
    let mut v18593: u32 = if v18585 as i32 != 0 {
        v18582
    } else {
        v18592
    };
    let mut v18594: u64 = v18593 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v897, v18594);
    let mut v18596: u32 = if v18585 as i32 != 0 {
        v18374
    } else {
        v18582
    };
    let mut v18597: u64 = v18596 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6573, v18597);
    let mut v18599: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6078);
    let mut v18600: u32 = v18599 as u32;
    let mut v18601: u32 = (v18600 as u64 >> 8 as u64)
        as u32;
    let mut v18602: u32 = v18601 & 255u32;
    let mut v18603: u32 = v18602 ^ 226u32;
    let mut v18604: u32 = v18603 << 1 as u64;
    let mut v18605: u32 = v18604 & 426u32;
    let mut v18606: u32 = v18603.wrapping_add(35242965u32);
    let mut v18607: u32 = v18606.wrapping_sub(v18605);
    let mut v18608: u32 = v18607 ^ 353616449u32;
    let mut v18609: u32 = v18608 << 1 as u64;
    let mut v18610: u32 = v18609 & 68201458u32;
    let mut v18611: u32 = v18608.wrapping_add(707646969u32);
    let mut v18612: u32 = v18611.wrapping_sub(v18610);
    let mut v18613: u32 = v18602 ^ 1571707447u32;
    let mut v18614: u32 = v18612 ^ 1026020493u32;
    let mut v18615: u64 = v18614 as u64;
    let mut v18616: u64 = v18615 << 2 as u64;
    let mut v18617: u64 = v18616.wrapping_add(v18507);
    let mut v18618: u64 = temari_payload_read_sized::<4>(ctx, v18617);
    let mut v18619: u32 = v18618 as u32;
    let mut v18620: u32 = v18613.wrapping_add(v18619);
    let mut v18621: u32 = v18600 & 255u32;
    let mut v18622: u32 = v18600 << 1 as u64;
    let mut v18623: u32 = (v18600 as u64 >> 7 as u64)
        as u32;
    let mut v18624: u32 = v18623 & 214u32;
    let mut v18625: u32 = v18624 ^ 144u32;
    let mut v18626: u32 = v18620.wrapping_add(v18625);
    let mut v18627: u32 = v18621 ^ 188u32;
    let mut v18628: u32 = v18627 << 1 as u64;
    let mut v18629: u32 = v18628 & 272u32;
    let mut v18630: u32 = v18627.wrapping_add(698838152u32);
    let mut v18631: u32 = v18630.wrapping_sub(v18629);
    let mut v18632: u32 = v18631 ^ 233301453u32;
    let mut v18633: u32 = v18632 << 1 as u64;
    let mut v18634: u32 = v18633 & 68326u32;
    let mut v18635: u32 = v18632.wrapping_add(319341939u32);
    let mut v18636: u32 = v18635.wrapping_sub(v18634);
    let mut v18637: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v18638: u64 = v18637
        .wrapping_add(18446744072068163553 as u64);
    let mut v18639: u64 = v18599 >> 14 as u64;
    let mut v18640: u64 = v18639 & (1020 as u64);
    let mut v18641: u64 = v18640 ^ (128 as u64);
    let mut v18642: u64 = v18638.wrapping_add(v18641);
    let mut v18643: u64 = temari_payload_read_sized::<4>(ctx, v18642);
    let mut v18644: u32 = v18643 as u32;
    let mut v18645: u32 = v18644 << 1 as u64;
    let mut v18646: u32 = v18645.wrapping_add(110784090u32);
    let mut v18647: u32 = v18646 & 492777560u32;
    let mut v18648: u32 = v18644.wrapping_add(2986135385u32);
    let mut v18649: u32 = v18648.wrapping_sub(v18647);
    let mut v18650: u32 = v18621 ^ 152u32;
    let mut v18651: u32 = v18622 & 66u32;
    let mut v18652: u32 = v18650.wrapping_sub(v18651);
    let mut v18653: u32 = v18652.wrapping_add(55887905u32);
    let mut v18654: u32 = v18653 ^ 1091103969u32;
    let mut v18655: u32 = v18654 << 1 as u64;
    let mut v18656: u32 = v18655 & 2625752u32;
    let mut v18657: u32 = v18654.wrapping_add(892721260u32);
    let mut v18658: u32 = v18657.wrapping_sub(v18656);
    let mut v18659: u32 = v18636 ^ 927485144u32;
    let mut v18660: u64 = v18659 as u64;
    let mut v18661: u32 = v18658 ^ 2003434552u32;
    let mut v18662: u32 = v18661.wrapping_add(2175613183u32);
    let mut v18663: u32 = v18662 ^ 3748054783u32;
    let mut v18664: u64 = v18660 << 2 as u64;
    let mut v18665: u64 = v18664.wrapping_add(v18507);
    let mut v18666: u64 = temari_payload_read_sized::<4>(ctx, v18665);
    let mut v18667: u32 = v18666 as u32;
    let mut v18668: u32 = v18663.wrapping_add(v18667);
    let mut v18669: u32 = v18662 << 1 as u64;
    let mut v18670: u32 = v18669 & 3201142270u32;
    let mut v18671: u32 = v18668.wrapping_add(v18670);
    let mut v18672: u32 = v18671 << 1 as u64;
    let mut v18673: u32 = v18672.wrapping_add(1226278928u32);
    let mut v18674: u32 = v18673 & 1535689906u32;
    let mut v18675: u32 = v18626 << 1 as u64;
    let mut v18676: u32 = v18675.wrapping_add(1340265270u32);
    let mut v18677: u32 = v18676 & 3454042448u32;
    let mut v18678: u32 = v18626.wrapping_add(249670211u32);
    let mut v18679: u32 = v18678.wrapping_sub(v18677);
    let mut v18680: u32 = v18679 ^ 881154345u32;
    let mut v18681: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18680 as u64
    } else {
        (v18680 as u64)
            << (24 as u64 & 31 as u64)
            | v18680 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18682: u32 = v18681 ^ v18649;
    let mut v18683: u32 = (v18600 as u64 >> 24 as u64)
        as u32;
    let mut v18684: u32 = v18683 ^ 177u32;
    let mut v18685: u32 = v18684.wrapping_add(2175613183u32);
    let mut v18686: u32 = v18685 ^ 4291148534u32;
    let mut v18687: u32 = v18683 << 2 as u64;
    let mut v18688: u32 = v18687 ^ 956u32;
    let mut v18689: u64 = v18688 as u64;
    let mut v18690: u64 = v18507.wrapping_add(v18689);
    let mut v18691: u64 = temari_payload_read_sized::<4>(ctx, v18690);
    let mut v18692: u32 = v18691 as u32;
    let mut v18693: u32 = v18686.wrapping_add(v18692);
    let mut v18694: u32 = v18685 << 1 as u64;
    let mut v18695: u32 = v18694 & 51016172u32;
    let mut v18696: u32 = v18693.wrapping_add(v18695);
    let mut v18697: u32 = v18696 << 1 as u64;
    let mut v18698: u32 = v18697.wrapping_add(140091426u32);
    let mut v18699: u32 = v18698 & 3185710470u32;
    let mut v18700: u32 = v18671.wrapping_add(3528468065u32);
    let mut v18701: u32 = v18700.wrapping_sub(v18674);
    let mut v18702: u32 = v18701 ^ 2399145444u32;
    let mut v18703: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18702 as u64
    } else {
        (v18702 as u64)
            << (16 as u64 & 31 as u64)
            | v18702 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18704: u32 = v18696.wrapping_add(3810384596u32);
    let mut v18705: u32 = v18704.wrapping_sub(v18699);
    let mut v18706: u32 = v18705 ^ 3002348962u32;
    let mut v18707: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18706 as u64
    } else {
        (v18706 as u64)
            << (8 as u64 & 31 as u64)
            | v18706 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18708: u32 = v18682 ^ v18703;
    let mut v18709: u32 = v18707.wrapping_mul(1073741822u32);
    let mut v18710: u32 = v18709 & 962177312u32;
    let mut v18711: u32 = v18707.wrapping_add(v18710);
    let mut v18712: u32 = 481088656u32.wrapping_sub(v18711);
    let mut v18713: u32 = v18708 ^ 246388780u32;
    let mut v18714: u32 = v18707 ^ v18708;
    let mut v18715: u32 = v18714 ^ 4048578515u32;
    let mut v18716: u32 = v18713.wrapping_add(v18715);
    let mut v18717: u32 = v18716 << 1 as u64;
    let mut v18718: u32 = v18717.wrapping_add(2u32);
    let mut v18719: u32 = v18718 & 2906273914u32;
    let mut v18720: u32 = v18716.wrapping_add(1453136958u32);
    let mut v18721: u32 = v18720.wrapping_sub(v18719);
    let mut v18722: u32 = v18712 ^ v18721;
    let mut v18723: u32 = v18722 ^ v18707;
    let mut v18724: u32 = v18723 ^ 1244776621u32;
    let mut v18725: u32 = v18724.wrapping_add(v18713);
    let mut v18726: u32 = v18725 << 1 as u64;
    let mut v18727: u32 = v18726 & 2759693876u32;
    let mut v18728: u32 = v18725.wrapping_add(1379846938u32);
    let mut v18729: u32 = v18728.wrapping_sub(v18727);
    let mut v18730: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6076);
    let mut v18731: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6804);
    let mut v18732: u32 = v18731 as u32;
    let mut v18733: u64 = v18731 ^ v18730;
    let mut v18734: u32 = v18733 as u32;
    let mut v18735: u32 = v18734 ^ 801318004u32;
    let mut v18736: u32 = v18729 ^ v18732;
    let mut v18737: u32 = v18736 ^ 3823182649u32;
    let mut v18738: u32 = if v18585 as i32 != 0 {
        v18735
    } else {
        v18737
    };
    let mut v18739: u64 = v18738 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6078, v18739);
    let mut v18741: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5873);
    let mut v18742: u32 = v18741 as u32;
    let mut v18743: u32 = v18742 & 255u32;
    let mut v18744: u32 = v18743 ^ 81u32;
    let mut v18745: u32 = (v18742 as u64 >> 8 as u64)
        as u32;
    let mut v18746: u32 = v18745 & 255u32;
    let mut v18747: u32 = v18742 << 1 as u64;
    let mut v18748: u32 = v18747 & 332u32;
    let mut v18749: u32 = v18746 ^ 111u32;
    let mut v18750: u32 = v18749 << 1 as u64;
    let mut v18751: u32 = v18750 & 414u32;
    let mut v18752: u32 = v18749.wrapping_add(3546739919u32);
    let mut v18753: u32 = v18752.wrapping_sub(v18751);
    let mut v18754: u32 = (v18742 as u64 >> 16 as u64)
        as u32;
    let mut v18755: u32 = v18754 & 255u32;
    let mut v18756: u32 = v18755 ^ 42u32;
    let mut v18757: u32 = v18756 << 1 as u64;
    let mut v18758: u32 = v18757 & 382u32;
    let mut v18759: u32 = v18756.wrapping_add(665093823u32);
    let mut v18760: u32 = v18759.wrapping_sub(v18758);
    let mut v18761: u32 = v18760 ^ 1207699167u32;
    let mut v18762: u32 = v18761 << 1 as u64;
    let mut v18763: u32 = v18762 & 2163840u32;
    let mut v18764: u32 = v18761.wrapping_add(202877504u32);
    let mut v18765: u32 = v18764.wrapping_sub(v18763);
    let mut v18766: u32 = v18755 ^ 169u32;
    let mut v18767: u32 = v18766 << 1 as u64;
    let mut v18768: u32 = v18767 & 238u32;
    let mut v18769: u32 = v18766.wrapping_add(850036343u32);
    let mut v18770: u32 = v18769.wrapping_sub(v18768);
    let mut v18771: u32 = v18770 ^ 443198486u32;
    let mut v18772: u32 = v18771 << 1 as u64;
    let mut v18773: u32 = v18772 & 1082131488u32;
    let mut v18774: u32 = v18771.wrapping_add(660226576u32);
    let mut v18775: u32 = v18774.wrapping_sub(v18773);
    let mut v18776: u32 = v18755 ^ 102u32;
    let mut v18777: u32 = v18776 << 1 as u64;
    let mut v18778: u32 = v18777 & 286u32;
    let mut v18779: u32 = v18776.wrapping_add(308116623u32);
    let mut v18780: u32 = v18779.wrapping_sub(v18778);
    let mut v18781: u32 = v18780 ^ 6125099u32;
    let mut v18782: u32 = v18781 << 1 as u64;
    let mut v18783: u32 = v18782 & 536874234u32;
    let mut v18784: u32 = v18781.wrapping_add(1363510909u32);
    let mut v18785: u32 = v18784.wrapping_sub(v18783);
    let mut v18786: u32 = v18765 ^ 2860493767u32;
    let mut v18787: u32 = v18786.wrapping_add(1u32);
    let mut v18788: u32 = v18787 ^ 921959167u32;
    let mut v18789: u32 = v18785 ^ 1128631346u32;
    let mut v18790: u32 = v18788.wrapping_add(v18789);
    let mut v18791: u32 = v18787 << 1 as u64;
    let mut v18792: u32 = v18791 & 1843918334u32;
    let mut v18793: u32 = v18790.wrapping_add(v18792);
    let mut v18794: u32 = v18793 << 1 as u64;
    let mut v18795: u32 = v18794.wrapping_add(35129858u32);
    let mut v18796: u32 = v18795 & 72034990u32;
    let mut v18797: u32 = v18793.wrapping_add(3409025624u32);
    let mut v18798: u32 = v18797.wrapping_sub(v18796);
    let mut v18799: u32 = v18798 ^ 4258949801u32;
    let mut v18800: u32 = v18799.wrapping_add(v18789);
    let mut v18801: u32 = v18746 ^ 34u32;
    let mut v18802: u32 = v18801 << 1 as u64;
    let mut v18803: u32 = v18802 & 114u32;
    let mut v18804: u32 = v18801.wrapping_add(3274869049u32);
    let mut v18805: u32 = v18804.wrapping_sub(v18803);
    let mut v18806: u32 = v18805 ^ 186812985u32;
    let mut v18807: u32 = v18806 << 1 as u64;
    let mut v18808: u32 = v18807 & 2149582012u32;
    let mut v18809: u32 = v18806.wrapping_add(4099768926u32);
    let mut v18810: u32 = v18809.wrapping_sub(v18808);
    let mut v18811: u32 = v18753 ^ 1398936205u32;
    let mut v18812: u32 = v18811 << 1 as u64;
    let mut v18813: u32 = v18812 & 67788u32;
    let mut v18814: u32 = v18811.wrapping_add(3020983398u32);
    let mut v18815: u32 = v18814.wrapping_sub(v18813);
    let mut v18816: u32 = v18815 ^ 873753206u32;
    let mut v18817: u64 = v18816 as u64;
    let mut v18818: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v18819: u64 = v18818
        .wrapping_add(18446744073675450582 as u64);
    let mut v18820: u64 = v18817 << 2 as u64;
    let mut v18821: u64 = v18820.wrapping_add(v18819);
    let mut v18822: u64 = temari_payload_read_sized::<4>(ctx, v18821);
    let mut v18823: u32 = v18822 as u32;
    let mut v18824: u32 = v18800 << 1 as u64;
    let mut v18825: u32 = v18824 & 1937272760u32;
    let mut v18826: u32 = v18743 ^ 158u32;
    let mut v18827: u32 = v18826 << 1 as u64;
    let mut v18828: u32 = v18827 & 198u32;
    let mut v18829: u32 = v18826.wrapping_add(1777653603u32);
    let mut v18830: u32 = v18829.wrapping_sub(v18828);
    let mut v18831: u32 = v18830 ^ 678745922u32;
    let mut v18832: u32 = v18831 << 1 as u64;
    let mut v18833: u32 = v18832 & 50332402u32;
    let mut v18834: u32 = v18831.wrapping_add(434635129u32);
    let mut v18835: u32 = v18834.wrapping_sub(v18833);
    let mut v18836: u32 = v18744.wrapping_sub(v18748);
    let mut v18837: u32 = v18836.wrapping_add(1044395942u32);
    let mut v18838: u32 = v18837 ^ 409891244u32;
    let mut v18839: u32 = v18838 << 1 as u64;
    let mut v18840: u32 = v18839 & 1275076836u32;
    let mut v18841: u32 = v18838.wrapping_add(1715540082u32);
    let mut v18842: u32 = v18841.wrapping_sub(v18840);
    let mut v18843: u32 = v18835 ^ 1483211055u32;
    let mut v18844: u32 = v18843.wrapping_add(2175613183u32);
    let mut v18845: u32 = v18844 ^ 3963617070u32;
    let mut v18846: u32 = v18842 ^ 1081038494u32;
    let mut v18847: u64 = v18846 as u64;
    let mut v18848: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v18849: u64 = v18848
        .wrapping_add(18446744072019234897 as u64);
    let mut v18850: u64 = v18847 << 2 as u64;
    let mut v18851: u64 = v18850.wrapping_add(v18849);
    let mut v18852: u64 = temari_payload_read_sized::<4>(ctx, v18851);
    let mut v18853: u32 = v18852 as u32;
    let mut v18854: u32 = v18845.wrapping_add(v18853);
    let mut v18855: u32 = v18844 << 1 as u64;
    let mut v18856: u32 = v18855 & 3632266844u32;
    let mut v18857: u32 = v18854.wrapping_add(v18856);
    let mut v18858: u32 = v18857 << 1 as u64;
    let mut v18859: u32 = v18858.wrapping_add(795154354u32);
    let mut v18860: u32 = v18859 & 2919084324u32;
    let mut v18861: u32 = (v18742 as u64 >> 24 as u64)
        as u32;
    let mut v18862: u32 = v18861 ^ 224u32;
    let mut v18863: u32 = v18862.wrapping_add(2175613183u32);
    let mut v18864: u32 = v18863 ^ 4273389435u32;
    let mut v18865: u32 = v18861 << 2 as u64;
    let mut v18866: u32 = v18865 ^ 760u32;
    let mut v18867: u64 = v18866 as u64;
    let mut v18868: u64 = v18849.wrapping_add(v18867);
    let mut v18869: u64 = temari_payload_read_sized::<4>(ctx, v18868);
    let mut v18870: u32 = v18869 as u32;
    let mut v18871: u32 = v18864.wrapping_add(v18870);
    let mut v18872: u32 = v18863 << 1 as u64;
    let mut v18873: u32 = v18872 & 21525238u32;
    let mut v18874: u32 = v18871.wrapping_add(v18873);
    let mut v18875: u32 = v18874 << 1 as u64;
    let mut v18876: u32 = v18875.wrapping_add(175609624u32);
    let mut v18877: u32 = v18876 & 387476640u32;
    let mut v18878: u32 = v18775 ^ 261777635u32;
    let mut v18879: u64 = v18878 as u64;
    let mut v18880: u32 = v18810 ^ v18823;
    let mut v18881: u32 = v18880 ^ 932602058u32;
    let mut v18882: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18881 as u64
    } else {
        (v18881 as u64)
            << (24 as u64 & 31 as u64)
            | v18881 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18883: u64 = v18879 << 2 as u64;
    let mut v18884: u64 = v18883.wrapping_add(v18819);
    let mut v18885: u64 = temari_payload_read_sized::<4>(ctx, v18884);
    let mut v18886: u32 = v18874.wrapping_add(2429026780u32);
    let mut v18887: u32 = v18886.wrapping_sub(v18877);
    let mut v18888: u32 = v18887 ^ 2198782874u32;
    let mut v18889: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18888 as u64
    } else {
        (v18888 as u64)
            << (8 as u64 & 31 as u64)
            | v18888 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18890: u32 = v18857.wrapping_add(4004602987u32);
    let mut v18891: u32 = v18890.wrapping_sub(v18860);
    let mut v18892: u32 = v18891 ^ 3226888464u32;
    let mut v18893: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18892 as u64
    } else {
        (v18892 as u64)
            << (16 as u64 & 31 as u64)
            | v18892 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18894: u32 = v18800.wrapping_add(968636380u32);
    let mut v18895: u32 = v18894.wrapping_sub(v18825);
    let mut v18896: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6804);
    let mut v18897: u64 = v18885 ^ v18896;
    let mut v18898: u32 = v18897 as u32;
    let mut v18899: u32 = v18882 ^ v18898;
    let mut v18900: u32 = v18899 ^ v18889;
    let mut v18901: u32 = v18900 ^ v18893;
    let mut v18902: u32 = v18901 ^ v18895;
    let mut v18903: u32 = v18902 ^ 2913750907u32;
    let mut v18904: u32 = if v18585 as i32 != 0 {
        v18737
    } else {
        v18903
    };
    let mut v18905: u64 = v18904 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6238, v18905);
    let mut v18907: u64 = temari_payload_read_sized::<8>(ctx, (*s).v4712);
    let mut v18908: u32 = v18907 as u32;
    let mut v18909: u32 = v18908 & 1613869244u32;
    let mut v18910: u32 = v18909 ^ 1612779544u32;
    let mut v18911: u32 = v18910 << 1 as u64;
    let mut v18912: u32 = v18911 & 2105408u32;
    let mut v18913: u32 = v18910.wrapping_add(5791331u32);
    let mut v18914: u32 = v18913.wrapping_sub(v18912);
    let mut v18915: u32 = v18914 ^ 9985763u32;
    let mut v18916: u32 = v18915 << 1 as u64;
    let mut v18917: u32 = v18916 & 2106688520u32;
    let mut v18918: u32 = v18915.wrapping_add(1053344263u32);
    let mut v18919: u32 = v18918.wrapping_sub(v18917);
    let mut v18920: u32 = v18908 & 2681098051u32;
    let mut v18921: u32 = v18920 ^ 2441086529u32;
    let mut v18922: u32 = v18921 << 1 as u64;
    let mut v18923: u32 = v18922 & 412388484u32;
    let mut v18924: u32 = v18921.wrapping_add(1816880886u32);
    let mut v18925: u32 = v18924.wrapping_sub(v18923);
    let mut v18926: u32 = v18925 ^ 72034166u32;
    let mut v18927: u32 = v18926 << 1 as u64;
    let mut v18928: u32 = v18927 & 83432746u32;
    let mut v18929: u32 = v18926.wrapping_add(2189200021u32);
    let mut v18930: u32 = v18929.wrapping_sub(v18928);
    let mut v18931: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7967);
    let mut v18932: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5647);
    let mut v18933: u64 = v18931 ^ v18932;
    let mut v18934: u32 = v18933 as u32;
    let mut v18935: u32 = v18919 ^ v18934;
    let mut v18936: u32 = v18935 ^ v18930;
    let mut v18937: u32 = v18936 ^ 2492084815u32;
    let mut v18938: u32 = if v18585 as i32 != 0 {
        v18937
    } else {
        v18735
    };
    let mut v18939: u64 = v18938 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6076, v18939);
    let mut v18941: u32 = if v18585 as i32 != 0 {
        v18903
    } else {
        v18937
    };
    let mut v18942: u64 = v18941 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5873, v18942);
    let mut v18944: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5883);
    let mut v18945: u32 = v18944 as u32;
    let mut v18946: u32 = v18945 ^ 226u32;
    let mut v18947: u32 = v18946 << 1 as u64;
    let mut v18948: u32 = v18947 & 266u32;
    let mut v18949: u32 = v18946.wrapping_add(2459079813u32);
    let mut v18950: u32 = v18949.wrapping_sub(v18948);
    let mut v18951: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5878);
    let mut v18952: u32 = v18951 as u32;
    let mut v18953: u32 = v18952 ^ 84u32;
    let mut v18954: u32 = v18953 << 1 as u64;
    let mut v18955: u32 = v18954 & 34u32;
    let mut v18956: u32 = v18953.wrapping_add(2007428369u32);
    let mut v18957: u32 = v18956.wrapping_sub(v18955);
    let mut v18958: u32 = v18957 ^ 3220074509u32;
    let mut v18959: u32 = v18958 << 1 as u64;
    let mut v18960: u32 = v18959 & 277947224u32;
    let mut v18961: u32 = v18958.wrapping_add(2345382316u32);
    let mut v18962: u32 = v18961.wrapping_sub(v18960);
    let mut v18963: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5954);
    let mut v18964: u32 = v18963 as u32;
    let mut v18965: u32 = v18964 ^ 57u32;
    let mut v18966: u32 = v18965.wrapping_add(2175613183u32);
    let mut v18967: u32 = v18966 ^ 1992287931u32;
    let mut v18968: u32 = v18966 << 1 as u64;
    let mut v18969: u32 = v18968 & 22692214u32;
    let mut v18970: u32 = v18962 ^ 1132670152u32;
    let mut v18971: u64 = v18970 as u64;
    let mut v18972: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v18973: u64 = v18972
        .wrapping_add(18446744072068163553 as u64);
    let mut v18974: u64 = v18971 << 2 as u64;
    let mut v18975: u64 = v18974.wrapping_add(v18973);
    let mut v18976: u64 = temari_payload_read_sized::<4>(ctx, v18975);
    let mut v18977: u32 = v18976 as u32;
    let mut v18978: u32 = v18977 << 1 as u64;
    let mut v18979: u32 = v18978.wrapping_add(1184525914u32);
    let mut v18980: u32 = v18979 & 2153264404u32;
    let mut v18981: u32 = v18977.wrapping_add(3816378807u32);
    let mut v18982: u32 = v18981.wrapping_sub(v18980);
    let mut v18983: u64 = v18963 << 2 as u64;
    let mut v18984: u64 = v18983
        & (17179869180 as u64);
    let mut v18985: u64 = v18984 ^ (412 as u64);
    let mut v18986: u64 = v18985.wrapping_add(v18849);
    let mut v18987: u64 = temari_payload_read_sized::<4>(ctx, v18986);
    let mut v18988: u32 = v18987 as u32;
    let mut v18989: u32 = v18967.wrapping_add(v18988);
    let mut v18990: u32 = v18989.wrapping_add(v18969);
    let mut v18991: u32 = v18990 << 1 as u64;
    let mut v18992: u32 = v18991.wrapping_add(442845336u32);
    let mut v18993: u32 = v18992 & 2037848646u32;
    let mut v18994: u32 = v18945 ^ 67u32;
    let mut v18995: u32 = v18994 << 1 as u64;
    let mut v18996: u32 = v18995 & 338u32;
    let mut v18997: u32 = v18994.wrapping_add(31109033u32);
    let mut v18998: u32 = v18997.wrapping_sub(v18996);
    let mut v18999: u32 = v18998 ^ 1424666024u32;
    let mut v19000: u32 = v18999 << 1 as u64;
    let mut v19001: u32 = v19000 & 2724211312u32;
    let mut v19002: u32 = v18999.wrapping_add(1366857016u32);
    let mut v19003: u32 = v19002.wrapping_sub(v19001);
    let mut v19004: u32 = v19003 ^ 71866314u32;
    let mut v19005: u32 = v19004.wrapping_add(2175613183u32);
    let mut v19006: u32 = v19005 ^ 1064107503u32;
    let mut v19007: u32 = v19005 << 1 as u64;
    let mut v19008: u32 = v19007 & 2128215006u32;
    let mut v19009: u32 = v18950 ^ 1385569059u32;
    let mut v19010: u32 = v19009 << 1 as u64;
    let mut v19011: u32 = v19010 & 597322u32;
    let mut v19012: u32 = v19009.wrapping_add(2347622053u32);
    let mut v19013: u32 = v19012.wrapping_sub(v19011);
    let mut v19014: u32 = v19013 ^ 1273581839u32;
    let mut v19015: u64 = v19014 as u64;
    let mut v19016: u64 = v19015 << 2 as u64;
    let mut v19017: u64 = v19016.wrapping_add(v18849);
    let mut v19018: u64 = temari_payload_read_sized::<4>(ctx, v19017);
    let mut v19019: u32 = v19018 as u32;
    let mut v19020: u32 = v19006.wrapping_add(v19019);
    let mut v19021: u32 = v19020.wrapping_add(v19008);
    let mut v19022: u32 = v19021 << 1 as u64;
    let mut v19023: u32 = v19022.wrapping_add(2299206192u32);
    let mut v19024: u32 = v19023 & 3646557698u32;
    let mut v19025: u32 = v18982 ^ 3248514684u32;
    let mut v19026: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19025 as u64
    } else {
        (v19025 as u64)
            << (16 as u64 & 31 as u64)
            | v19025 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19027: u32 = v18990.wrapping_add(1240346991u32);
    let mut v19028: u32 = v19027.wrapping_sub(v18993);
    let mut v19029: u32 = v19028 ^ 3333299353u32;
    let mut v19030: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19029 as u64
    } else {
        (v19029 as u64)
            << (8 as u64 & 31 as u64)
            | v19029 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19031: u32 = v19021.wrapping_add(2972881945u32);
    let mut v19032: u32 = v19031.wrapping_sub(v19024);
    let mut v19033: u32 = v19032 ^ 3198141355u32;
    let mut v19034: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19033 as u64
    } else {
        (v19033 as u64)
            << (24 as u64 & 31 as u64)
            | v19033 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19035: u32 = v19030 ^ v19026;
    let mut v19036: u32 = v19035 ^ v19034;
    let mut v19037: u64 = temari_payload_read_sized::<1>(ctx, (*s).v5887);
    let mut v19038: u32 = v19037 as u32;
    let mut v19039: u32 = v19038 & 255u32;
    let mut v19040: u32 = v19039 ^ 230u32;
    let mut v19041: u32 = v19040 << 1 as u64;
    let mut v19042: u32 = v19041 & 396u32;
    let mut v19043: u32 = v19040.wrapping_sub(v19042);
    let mut v19044: u32 = v19043.wrapping_add(16594118u32);
    let mut v19045: u32 = v19043 << 1 as u64;
    let mut v19046: u32 = v19045.wrapping_add(33188236u32);
    let mut v19047: u32 = v19044 ^ 2181312531u32;
    let mut v19048: u32 = v19046 & 16909576u32;
    let mut v19049: u32 = v19047.wrapping_add(2575393412u32);
    let mut v19050: u32 = v19049.wrapping_sub(v19048);
    let mut v19051: u32 = v19050 ^ 460875384u32;
    let mut v19052: u64 = v19051 as u64;
    let mut v19053: u64 = v19052 << 2 as u64;
    let mut v19054: u64 = v19053.wrapping_add(v18973);
    let mut v19055: u64 = temari_payload_read_sized::<4>(ctx, v19054);
    let mut v19056: u32 = v19055 as u32;
    let mut v19057: u32 = v19056 << 1 as u64;
    let mut v19058: u32 = 962957734u32.wrapping_sub(v19057);
    let mut v19059: u32 = v19057.wrapping_add(1184525914u32);
    let mut v19060: u32 = v19059 & 1704118428u32;
    let mut v19061: u32 = v19056.wrapping_sub(v19060);
    let mut v19062: u32 = v19061.wrapping_add(3591805819u32);
    let mut v19063: u32 = v19058 & 1197255076u32;
    let mut v19064: u32 = v19063.wrapping_add(v19056);
    let mut v19065: u32 = 2153848229u32.wrapping_sub(v19064);
    let mut v19066: u32 = v19062 ^ v19036;
    let mut v19067: u32 = v19066 ^ 3442908081u32;
    let mut v19068: u32 = v19067.wrapping_add(v19036);
    let mut v19069: u32 = v19068 << 1 as u64;
    let mut v19070: u32 = v19069.wrapping_add(2u32);
    let mut v19071: u32 = v19070 & 1732035220u32;
    let mut v19072: u32 = v19068.wrapping_add(866017611u32);
    let mut v19073: u32 = v19072.wrapping_sub(v19071);
    let mut v19074: u32 = v19065 ^ v19073;
    let mut v19075: u32 = v19074 ^ v19062;
    let mut v19076: u32 = v19075 ^ 586764758u32;
    let mut v19077: u32 = v19076.wrapping_add(v19036);
    let mut v19078: u32 = v19077 << 1 as u64;
    let mut v19079: u32 = v19078 & 3992270372u32;
    let mut v19080: u32 = v19077.wrapping_add(1996135186u32);
    let mut v19081: u32 = v19080.wrapping_sub(v19079);
    let mut v19082: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5717);
    let mut v19083: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8113);
    let mut v19084: u32 = v19083 as u32;
    let mut v19085: u64 = v19083 ^ v19082;
    let mut v19086: u32 = v19085 as u32;
    let mut v19087: u32 = v19086 ^ 3309536046u32;
    let mut v19088: u64 = v19087 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5717, v19088);
    let mut v19090: u32 = v19081 ^ v19084;
    (*s).v19091 = v19090 ^ 1036484396u32;
    let mut v19092: u32 = if v18585 as i32 != 0 {
        (*s).v19091
    } else {
        v19087
    };
    let mut v19093: u64 = v19092 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5887, v19093);
    let mut v19095: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5869);
    let mut v19096: u32 = v19095 as u32;
    let mut v19097: u32 = (v19096 as u64 >> 24 as u64)
        as u32;
    let mut v19098: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v19099: u64 = v19098
        .wrapping_add(18446744073675450582 as u64);
    let mut v19100: u32 = v19097 << 2 as u64;
    let mut v19101: u32 = v19100 ^ 524u32;
    let mut v19102: u64 = v19101 as u64;
    let mut v19103: u64 = v19099.wrapping_add(v19102);
    let mut v19104: u64 = temari_payload_read_sized::<4>(ctx, v19103);
    let mut v19105: u32 = v19104 as u32;
    let mut v19106: u32 = v19097 ^ v19105;
    let mut v19107: u32 = v19106 ^ 9384186u32;
    let mut v19108: u64 = v19107 as u64;
    let mut v19109: u32 = (v19096 as u64 >> 16 as u64)
        as u32;
    let mut v19110: u32 = v19109 & 255u32;
    let mut v19111: u32 = v19110 ^ 221u32;
    let mut v19112: u32 = v19111 << 1 as u64;
    let mut v19113: u32 = v19112 & 462u32;
    let mut v19114: u32 = v19111.wrapping_add(1165936359u32);
    let mut v19115: u32 = v19114.wrapping_sub(v19113);
    let mut v19116: u32 = v19115 ^ 628894967u32;
    let mut v19117: u32 = v19116 << 1 as u64;
    let mut v19118: u32 = v19117 & 381276u32;
    let mut v19119: u32 = v19116.wrapping_add(256633006u32);
    let mut v19120: u32 = v19119.wrapping_sub(v19118);
    let mut v19121: u32 = v19110 ^ 88u32;
    let mut v19122: u32 = v19121 << 1 as u64;
    let mut v19123: u32 = v19122 & 434u32;
    let mut v19124: u32 = v19121.wrapping_add(852501209u32);
    let mut v19125: u32 = v19124.wrapping_sub(v19123);
    let mut v19126: u32 = v19125 ^ 174073497u32;
    let mut v19127: u32 = v19126 << 1 as u64;
    let mut v19128: u32 = v19127 & 1348469014u32;
    let mut v19129: u32 = v19126.wrapping_add(775864459u32);
    let mut v19130: u32 = v19129.wrapping_sub(v19128);
    let mut v19131: u32 = (v19096 as u64 >> 8 as u64)
        as u32;
    let mut v19132: u32 = v19131 & 255u32;
    let mut v19133: u32 = v19132 ^ 238u32;
    let mut v19134: u32 = v19133 << 1 as u64;
    let mut v19135: u32 = v19134 & 20u32;
    let mut v19136: u32 = v19133.wrapping_add(62835210u32);
    let mut v19137: u32 = v19136.wrapping_sub(v19135);
    let mut v19138: u32 = (v19096 as u64 >> 7 as u64)
        as u32;
    let mut v19139: u32 = v19138 & 374u32;
    let mut v19140: u32 = v19139 ^ 306u32;
    let mut v19141: u32 = v19132 ^ 2113781542u32;
    let mut v19142: u32 = v19140.wrapping_add(v19141);
    let mut v19143: u32 = v19096 << 1 as u64;
    let mut v19144: u32 = v19096 & 255u32;
    let mut v19145: u64 = v19108 << 40 as u64;
    let mut v19146: u64 = v19104 << 8 as u64;
    let mut v19147: u64 = v19146
        & (1095216660480 as u64);
    let mut v19148: u64 = v19145 | v19147;
    let mut v19149: u64 = v19148 >> 32 as u64;
    let mut v19150: u32 = v19144 ^ 1976555736u32;
    let mut v19151: u32 = v19143 & 252u32;
    let mut v19152: u32 = v19151 ^ 76u32;
    let mut v19153: u32 = v19152.wrapping_add(v19150);
    let mut v19154: u32 = v19143 ^ 1796291404u32;
    let mut v19155: u32 = v19154 << 1 as u64;
    let mut v19156: u32 = v19155 & 56u32;
    let mut v19157: u32 = v19154.wrapping_sub(v19156);
    let mut v19158: u32 = v19157.wrapping_add(156u32);
    let mut v19159: u32 = v19157 << 1 as u64;
    let mut v19160: u32 = v19159.wrapping_add(312u32);
    let mut v19161: u32 = v19158 & 188u32;
    let mut v19162: u32 = v19161 ^ 2216428181u32;
    let mut v19163: u32 = v19160 & 360u32;
    let mut v19164: u32 = v19163 ^ 4294966999u32;
    let mut v19165: u32 = v19153.wrapping_add(101983704u32);
    let mut v19166: u32 = v19165.wrapping_add(v19162);
    let mut v19167: u32 = v19166.wrapping_add(v19164);
    let mut v19168: u64 = v19167 as u64;
    let mut v19169: u64 = v19168 << 2 as u64;
    let mut v19170: u64 = v19169.wrapping_add(v18849);
    let mut v19171: u64 = temari_payload_read_sized::<4>(ctx, v19170);
    let mut v19172: u32 = v19171 as u32;
    let mut v19173: u32 = v19153.wrapping_add(v19172);
    let mut v19174: u32 = v19173 << 1 as u64;
    let mut v19175: u32 = v19174.wrapping_add(530568976u32);
    let mut v19176: u32 = v19175 & 1704786358u32;
    let mut v19177: u32 = v19137 ^ 100191259u32;
    let mut v19178: u32 = v19177 << 1 as u64;
    let mut v19179: u32 = v19178 & 76285976u32;
    let mut v19180: u32 = v19177.wrapping_add(1003990028u32);
    let mut v19181: u32 = v19180.wrapping_sub(v19179);
    let mut v19182: u32 = v19181 ^ 1032956464u32;
    let mut v19183: u64 = v19182 as u64;
    let mut v19184: u64 = v19183 << 2 as u64;
    let mut v19185: u64 = v19184.wrapping_add(v18849);
    let mut v19186: u64 = temari_payload_read_sized::<4>(ctx, v19185);
    let mut v19187: u32 = v19186 as u32;
    let mut v19188: u32 = v19142.wrapping_add(v19187);
    let mut v19189: u32 = v19188 << 1 as u64;
    let mut v19190: u32 = v19189.wrapping_add(256116886u32);
    let mut v19191: u32 = v19190 & 3767730736u32;
    let mut v19192: u32 = v19120 ^ 1867055709u32;
    let mut v19193: u64 = v19192 as u64;
    let mut v19194: u64 = v19193 << 2 as u64;
    let mut v19195: u64 = v19194.wrapping_add(v19099);
    let mut v19196: u64 = temari_payload_read_sized::<4>(ctx, v19195);
    let mut v19197: u32 = v19173.wrapping_add(3265161315u32);
    let mut v19198: u32 = v19197.wrapping_sub(v19176);
    let mut v19199: u32 = v19198 ^ 4102937037u32;
    let mut v19200: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19199 as u64
    } else {
        (v19199 as u64)
            << (16 as u64 & 31 as u64)
            | v19199 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19201: u32 = v19188.wrapping_add(4159407459u32);
    let mut v19202: u32 = v19201.wrapping_sub(v19191);
    let mut v19203: u32 = v19202 ^ 574396569u32;
    let mut v19204: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19203 as u64
    } else {
        (v19203 as u64)
            << (24 as u64 & 31 as u64)
            | v19203 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19205: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5713);
    let mut v19206: u64 = v19205 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6804, v19206);
    let mut v19208: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5723);
    let mut v19209: u64 = v19208
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5713, v19209);
    let mut v19211: u64 = v19208 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5869, v19211);
    let mut v19213: u64 = v19208 >> 8 as u64;
    let mut v19214: u64 = v19213 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5954, v19214);
    let mut v19216: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8113);
    let mut v19217: u32 = v19216 as u32;
    let mut v19218: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8268);
    let mut v19219: u64 = v19218 ^ v19216;
    let mut v19220: u32 = v19219 as u32;
    let mut v19221: u64 = v19196 ^ v19149;
    let mut v19222: u32 = v19221 as u32;
    let mut v19223: u32 = v19130 ^ v19222;
    let mut v19224: u32 = v19223 ^ v19200;
    let mut v19225: u32 = v19224 ^ v19204;
    let mut v19226: u32 = v19225 ^ v19217;
    let mut v19227: u32 = v19226 ^ 3543337642u32;
    let mut v19228: u64 = v19227 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v928, v19228);
    let mut v19230: u32 = v19220 ^ 2193840736u32;
    let mut v19231: u64 = v19230 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8113, v19231);
    let mut v19233: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7016);
    let mut v19234: u64 = v19233
        & (4294967295 as u64);
    let mut v19235: u8 = ((v19234
        == (2101346303 as u64)) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v19236: u32 = v19205 as u32;
    let mut v19237: u32 = (v19236 as u64 >> 8 as u64)
        as u32;
    let mut v19238: u32 = v19237 & 255u32;
    let mut v19239: u64 = v19205
        & (4294967295 as u64);
    let mut v19240: u32 = if v19235 as i32 != 0 {
        v19230
    } else {
        v19227
    };
    let mut v19241: u64 = v19240 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6397, v19241);
    let mut v19243: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5783);
    let mut v19244: u32 = v19243 as u32;
    let mut v19245: u32 = v19244 ^ 135u32;
    let mut v19246: u32 = v19245 << 1 as u64;
    let mut v19247: u32 = v19246 & 4294967180u32;
    let mut v19248: u32 = v19245.wrapping_add(3379322310u32);
    let mut v19249: u32 = v19248.wrapping_sub(v19247);
    let mut v19250: u32 = v19238 ^ 212u32;
    let mut v19251: u32 = (v19236 as u64 >> 7 as u64)
        as u32;
    let mut v19252: u32 = v19251 & 84u32;
    let mut v19253: u32 = v19250.wrapping_sub(v19252);
    let mut v19254: u32 = v19253.wrapping_add(2470438954u32);
    let mut v19255: u32 = v19254 ^ 388943018u32;
    let mut v19256: u32 = v19255 << 1 as u64;
    let mut v19257: u32 = v19256 & 134219766u32;
    let mut v19258: u32 = v19255.wrapping_add(2620179451u32);
    let mut v19259: u32 = v19258.wrapping_sub(v19257);
    let mut v19260: u64 = v19239 >> 16 as u64;
    let mut v19261: u32 = v19260 as u32;
    let mut v19262: u32 = v19261 & 255u32;
    let mut v19263: u32 = v19262 ^ 1005912054u32;
    let mut v19264: u32 = v19261 << 1 as u64;
    let mut v19265: u32 = v19264 & 506u32;
    let mut v19266: u32 = v19265 ^ 18u32;
    let mut v19267: u32 = v19264 ^ 22u32;
    let mut v19268: u32 = (v19236 as u64 >> 14 as u64)
        as u32;
    let mut v19269: u32 = v19268 & 320u32;
    let mut v19270: u32 = v19267.wrapping_sub(v19269);
    let mut v19271: u32 = v19270 << 1 as u64;
    let mut v19272: u32 = v19271 & 8u32;
    let mut v19273: u32 = v19270.wrapping_add(417u32);
    let mut v19274: u32 = v19273 & 268u32;
    let mut v19275: u32 = v19274 ^ 6828089u32;
    let mut v19276: u32 = v19263.wrapping_add(3282227024u32);
    let mut v19277: u32 = v19276.wrapping_add(v19266);
    let mut v19278: u32 = v19277.wrapping_sub(v19272);
    let mut v19279: u32 = v19278.wrapping_add(v19275);
    let mut v19280: u64 = v19279 as u64;
    let mut v19281: u64 = v19239 >> 24 as u64;
    let mut v19282: u64 = v19281 ^ (114 as u64);
    let mut v19283: u64 = v19282 << 1 as u64;
    let mut v19284: u64 = v19283
        .wrapping_add(808 as u64);
    let mut v19285: u64 = v19284 & (980 as u64);
    let mut v19286: u64 = v19285
        ^ (2111819775 as u64);
    let mut v19287: u64 = v19286.wrapping_add(v19282);
    let mut v19288: u32 = v19287 as u32;
    let mut v19289: u32 = v19288.wrapping_add(3062585215u32);
    let mut v19290: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v19291: u64 = v19290
        .wrapping_add(18446744072068163553 as u64);
    let mut v19292: u64 = v19280 << 2 as u64;
    let mut v19293: u64 = v19291.wrapping_add(v19292);
    let mut v19294: u64 = temari_payload_read_sized::<4>(ctx, v19293);
    let mut v19295: u32 = v19294 as u32;
    let mut v19296: u32 = v19295 << 1 as u64;
    let mut v19297: u32 = v19296.wrapping_add(110784090u32);
    let mut v19298: u32 = v19297 & 963117098u32;
    let mut v19299: u32 = v19295.wrapping_add(3221305154u32);
    let mut v19300: u32 = v19299.wrapping_sub(v19298);
    let mut v19301: u32 = v19244 ^ 196u32;
    let mut v19302: u32 = v19301 << 1 as u64;
    let mut v19303: u32 = v19302 & 126u32;
    let mut v19304: u32 = v19301.wrapping_add(1515071u32);
    let mut v19305: u32 = v19304.wrapping_sub(v19303);
    let mut v19306: u32 = v19305 ^ 334943u32;
    let mut v19307: u32 = v19306 << 1 as u64;
    let mut v19308: u32 = v19307 & 262548u32;
    let mut v19309: u32 = v19306.wrapping_sub(v19308);
    let mut v19310: u32 = v19309.wrapping_add(612541642u32);
    let mut v19311: u32 = v19310 << 12 as u64;
    let mut v19312: u32 = v19311 ^ 4113685831u32;
    let mut v19313: u32 = v19310 << 13 as u64;
    let mut v19314: u32 = v19313 & 4272881664u32;
    let mut v19315: u32 = v19314 ^ 344719360u32;
    let mut v19316: u32 = v19315.wrapping_add(v19312);
    let mut v19317: u32 = v19316 << 1 as u64;
    let mut v19318: u32 = v19317.wrapping_add(1753441650u32);
    let mut v19319: u32 = v19318 & 3993657344u32;
    let mut v19320: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v19321: u64 = v19320
        .wrapping_add(18446744071780628166 as u64);
    let mut v19322: u64 = v19281 << 2 as u64;
    let mut v19323: u64 = v19322 ^ (252 as u64);
    let mut v19324: u64 = v19321.wrapping_add(v19323);
    let mut v19325: u64 = temari_payload_read_sized::<4>(ctx, v19324);
    let mut v19326: u64 = v19325 ^ v19281;
    let mut v19327: u32 = v19326 as u32;
    let mut v19328: u32 = v19311 ^ 174477312u32;
    let mut v19329: u32 = v19328 << 1 as u64;
    let mut v19330: u32 = v19329 & 1234001920u32;
    let mut v19331: u32 = v19328.wrapping_add(617001767u32);
    let mut v19332: u32 = v19331.wrapping_sub(v19330);
    let mut v19333: u32 = v19316.wrapping_add(2873550230u32);
    let mut v19334: u32 = v19333.wrapping_sub(v19319);
    let mut v19335: u32 = v19334 ^ v19332;
    let mut v19336: u32 = v19249 ^ 1359240674u32;
    let mut v19337: u32 = v19336 << 1 as u64;
    let mut v19338: u32 = v19337 & 810552604u32;
    let mut v19339: u32 = v19336.wrapping_add(414127758u32);
    let mut v19340: u32 = v19339.wrapping_sub(v19338);
    let mut v19341: u32 = v19340 ^ 2160531051u32;
    let mut v19342: u64 = v19341 as u64;
    let mut v19343: u32 = (v19335 as u64 >> 12 as u64)
        as u32;
    let mut v19344: u64 = v19342 << 2 as u64;
    let mut v19345: u64 = v19344.wrapping_add(v19321);
    let mut v19346: u64 = temari_payload_read_sized::<4>(ctx, v19345);
    let mut v19347: u32 = v19346 as u32;
    let mut v19348: u32 = v19289 ^ v19327;
    let mut v19349: u32 = v19348 ^ 2850164908u32;
    let mut v19350: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19349 as u64
    } else {
        (v19349 as u64)
            << (8 as u64 & 31 as u64)
            | v19349 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19351: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5834);
    let mut v19352: u32 = v19351 as u32;
    let mut v19353: u64 = v19351 << 2 as u64;
    let mut v19354: u64 = v19353
        & (17179869180 as u64);
    let mut v19355: u64 = v19354 ^ (200 as u64);
    let mut v19356: u64 = v19355.wrapping_add(v19321);
    let mut v19357: u64 = temari_payload_read_sized::<4>(ctx, v19356);
    let mut v19358: u64 = v19357 ^ v19351;
    let mut v19359: u32 = v19358 as u32;
    let mut v19360: u32 = v19352 ^ 127u32;
    let mut v19361: u32 = v19360 << 1 as u64;
    let mut v19362: u32 = v19361.wrapping_add(808u32);
    let mut v19363: u32 = v19362 & 4294967212u32;
    let mut v19364: u32 = v19360.wrapping_add(848548202u32);
    let mut v19365: u32 = v19364.wrapping_sub(v19363);
    let mut v19366: u32 = v19259 ^ 406710035u32;
    let mut v19367: u64 = v19366 as u64;
    let mut v19368: u64 = v19367 << 2 as u64;
    let mut v19369: u64 = v19291.wrapping_add(v19368);
    let mut v19370: u64 = temari_payload_read_sized::<4>(ctx, v19369);
    let mut v19371: u64 = v19370 << 1 as u64;
    let mut v19372: u64 = v19371
        .wrapping_add(1184525914 as u64);
    let mut v19373: u64 = v19372
        & (1306354026 as u64);
    let mut v19374: u64 = v19370.wrapping_sub(v19373);
    let mut v19375: u32 = v19374 as u32;
    let mut v19376: u32 = v19375.wrapping_add(3392923618u32);
    let mut v19377: u32 = v19376 ^ 640345454u32;
    let mut v19378: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19377 as u64
    } else {
        (v19377 as u64)
            << (24 as u64 & 31 as u64)
            | v19377 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19379: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5740);
    let mut v19380: u32 = v19379 as u32;
    let mut v19381: u32 = v19380 ^ 185u32;
    let mut v19382: u32 = v19381 << 1 as u64;
    let mut v19383: u32 = v19382 & 4294967202u32;
    let mut v19384: u32 = v19381.wrapping_add(685596369u32);
    let mut v19385: u32 = v19384.wrapping_sub(v19383);
    let mut v19386: u32 = v19385 ^ 312360513u32;
    let mut v19387: u32 = v19386 << 1 as u64;
    let mut v19388: u32 = v19387 & 537183592u32;
    let mut v19389: u32 = v19386.wrapping_add(336786100u32);
    let mut v19390: u32 = v19389.wrapping_sub(v19388);
    let mut v19391: u32 = v19380 ^ 213u32;
    let mut v19392: u32 = v19391 << 1 as u64;
    let mut v19393: u32 = v19392 & 10u32;
    let mut v19394: u32 = v19391.wrapping_add(3802194693u32);
    let mut v19395: u32 = v19394.wrapping_sub(v19393);
    let mut v19396: u32 = v19395 ^ 1671458681u32;
    let mut v19397: u32 = v19396 << 1 as u64;
    let mut v19398: u32 = v19397 & 33624484u32;
    let mut v19399: u32 = v19396.wrapping_add(1676380370u32);
    let mut v19400: u32 = v19399.wrapping_sub(v19398);
    let mut v19401: u32 = v19390 ^ 777097841u32;
    let mut v19402: u32 = v19401.wrapping_add(2175613183u32);
    let mut v19403: u32 = v19402 ^ 1740242684u32;
    let mut v19404: u32 = v19400 ^ 3807053001u32;
    let mut v19405: u64 = v19404 as u64;
    let mut v19406: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v19407: u64 = v19406
        .wrapping_add(18446744072019234897 as u64);
    let mut v19408: u64 = v19405 << 2 as u64;
    let mut v19409: u64 = v19408.wrapping_add(v19407);
    let mut v19410: u64 = temari_payload_read_sized::<4>(ctx, v19409);
    let mut v19411: u32 = v19410 as u32;
    let mut v19412: u32 = v19403.wrapping_add(v19411);
    let mut v19413: u32 = v19402 << 1 as u64;
    let mut v19414: u32 = v19413 & 3480485368u32;
    let mut v19415: u32 = v19412.wrapping_add(v19414);
    let mut v19416: u32 = v19415 << 1 as u64;
    let mut v19417: u32 = v19416.wrapping_add(946935830u32);
    let mut v19418: u32 = v19417 & 2790545688u32;
    let mut v19419: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6804);
    let mut v19420: u32 = v19419 as u32;
    let mut v19421: u32 = v19420 ^ 226u32;
    let mut v19422: u32 = v19421 << 1 as u64;
    let mut v19423: u32 = v19422 & 168u32;
    let mut v19424: u32 = v19421.wrapping_add(3808214868u32);
    let mut v19425: u32 = v19424.wrapping_sub(v19423);
    let mut v19426: u32 = v19425 ^ 1690236756u32;
    let mut v19427: u32 = v19426 << 1 as u64;
    let mut v19428: u32 = v19427 & 67206762u32;
    let mut v19429: u32 = v19426.wrapping_add(2183184181u32);
    let mut v19430: u32 = v19429.wrapping_sub(v19428);
    let mut v19431: u32 = v19420 ^ 242u32;
    let mut v19432: u32 = v19431 << 1 as u64;
    let mut v19433: u32 = v19432 & 120u32;
    let mut v19434: u32 = v19431.wrapping_add(1772498748u32);
    let mut v19435: u32 = v19434.wrapping_sub(v19433);
    let mut v19436: u32 = v19435 ^ 632696108u32;
    let mut v19437: u32 = v19436 << 1 as u64;
    let mut v19438: u32 = v19437 & 270539746u32;
    let mut v19439: u32 = v19436.wrapping_add(165400049u32);
    let mut v19440: u32 = v19439.wrapping_sub(v19438);
    let mut v19441: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5768);
    let mut v19442: u32 = v19441 as u32;
    let mut v19443: u32 = v19442 ^ 120u32;
    let mut v19444: u32 = v19443 << 1 as u64;
    let mut v19445: u32 = v19444 & 284u32;
    let mut v19446: u32 = v19443.wrapping_add(474373006u32);
    let mut v19447: u32 = v19446.wrapping_sub(v19445);
    let mut v19448: u32 = v19447 ^ 138828621u32;
    let mut v19449: u32 = v19448 << 1 as u64;
    let mut v19450: u32 = v19449 & 671092524u32;
    let mut v19451: u32 = v19448.wrapping_sub(v19450);
    let mut v19452: u32 = v19451.wrapping_add(1411827606u32);
    let mut v19453: u32 = v19452 ^ 1076283324u32;
    let mut v19454: u32 = v19453 << 1 as u64;
    let mut v19455: u32 = v19454.wrapping_add(2858840872u32);
    let mut v19456: u32 = v19455 & 3145148974u32;
    let mut v19457: u32 = v19453.wrapping_add(3001994923u32);
    let mut v19458: u32 = v19457.wrapping_sub(v19456);
    let mut v19459: u32 = v19430 ^ 73594810u32;
    let mut v19460: u32 = v19459.wrapping_add(2175613183u32);
    let mut v19461: u32 = v19460 ^ 1518317311u32;
    let mut v19462: u32 = v19440 ^ 1170984736u32;
    let mut v19463: u64 = v19462 as u64;
    let mut v19464: u64 = v19463 << 2 as u64;
    let mut v19465: u64 = v19464.wrapping_add(v19407);
    let mut v19466: u64 = temari_payload_read_sized::<4>(ctx, v19465);
    let mut v19467: u32 = v19466 as u32;
    let mut v19468: u32 = v19461.wrapping_add(v19467);
    let mut v19469: u32 = v19460 << 1 as u64;
    let mut v19470: u32 = v19469 & 3036634622u32;
    let mut v19471: u32 = v19468.wrapping_add(v19470);
    let mut v19472: u32 = v19471 << 1 as u64;
    let mut v19473: u32 = v19472.wrapping_add(1390786576u32);
    let mut v19474: u32 = v19473 & 3909167210u32;
    let mut v19475: u32 = v19452 ^ 1076283377u32;
    let mut v19476: u64 = v19475 as u64;
    let mut v19477: u64 = v19476 << 2 as u64;
    let mut v19478: u64 = v19477.wrapping_add(v19321);
    let mut v19479: u64 = temari_payload_read_sized::<4>(ctx, v19478);
    let mut v19480: u32 = v19479 as u32;
    let mut v19481: u32 = v19471.wrapping_add(2649976893u32);
    let mut v19482: u32 = v19481.wrapping_sub(v19474);
    let mut v19483: u32 = v19482 ^ 4097346412u32;
    let mut v19484: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19483 as u64
    } else {
        (v19483 as u64)
            << (16 as u64 & 31 as u64)
            | v19483 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19485: u32 = v19365 ^ v19359;
    let mut v19486: u32 = v19485 ^ 1033518633u32;
    let mut v19487: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19486 as u64
    } else {
        (v19486 as u64)
            << (8 as u64 & 31 as u64)
            | v19486 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19488: u32 = v19458 ^ v19480;
    let mut v19489: u32 = v19488 ^ v19452;
    let mut v19490: u32 = v19489 ^ 2489674229u32;
    let mut v19491: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19490 as u64
    } else {
        (v19490 as u64)
            << (16 as u64 & 31 as u64)
            | v19490 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19492: u32 = v19415.wrapping_add(1868740759u32);
    let mut v19493: u32 = v19492.wrapping_sub(v19418);
    let mut v19494: u32 = v19343 ^ v19347;
    let mut v19495: u32 = v19494 ^ 3005094975u32;
    let mut v19496: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19495 as u64
    } else {
        (v19495 as u64)
            << (24 as u64 & 31 as u64)
            | v19495 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19497: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6150);
    let mut v19498: u32 = v19497 as u32;
    let mut v19499: u32 = v19487 ^ v19496;
    let mut v19500: u32 = v19499 ^ v19493;
    let mut v19501: u32 = v19500 ^ v19491;
    (*s).v19502 = v19501 ^ v19498;
    let mut v19503: u32 = v19300 ^ v19350;
    let mut v19504: u32 = v19503 ^ v19378;
    let mut v19505: u32 = v19504 ^ v19484;
    let mut v19506: u32 = v19505 ^ v19498;
    (*s).v19507 = v19506 ^ 39836838u32;
    let mut v19508: u32 = (*s).v19502 ^ 1006844039u32;
    let mut v19509: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7016);
    let mut v19510: u64 = v19509
        & (4294967295 as u64);
    (*s).v19511 = ((v19510 == (2101346303 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v19512: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8113);
    let mut v19513: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5717);
    let mut v19514: u64 = if (*s).v19511 as i32 != 0 {
        v19513
    } else {
        v19512
    };
    let mut v19515: u64 = v19514
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8113, v19515);
    let mut v19517: u32 = if (*s).v19511 as i32 != 0 {
        v19508
    } else {
        (*s).v19507
    };
    let mut v19518: u64 = v19517 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8268, v19518);
    let mut v19520: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5713);
    let mut v19521: u32 = v19520 as u32;
    let mut v19522: u32 = (v19521 as u64 >> 16 as u64)
        as u32;
    let mut v19523: u32 = v19522 & 255u32;
    let mut v19524: u32 = v19523 ^ 73u32;
    let mut v19525: u32 = v19524 << 1 as u64;
    let mut v19526: u32 = v19525 & 80u32;
    let mut v19527: u32 = v19524.wrapping_add(421177384u32);
    let mut v19528: u32 = v19527.wrapping_sub(v19526);
    let mut v19529: u32 = v19528 ^ 765390881u32;
    let mut v19530: u32 = v19529 << 1 as u64;
    let mut v19531: u32 = v19530 & 671623590u32;
    let mut v19532: u32 = v19529.wrapping_add(373142739u32);
    let mut v19533: u32 = v19532.wrapping_sub(v19531);
    let mut v19534: u32 = v19523 ^ 6u32;
    let mut v19535: u32 = v19208 as u32;
    let mut v19536: u32 = (v19535 as u64 >> 15 as u64)
        as u32;
    let mut v19537: u32 = v19536 & 114u32;
    let mut v19538: u32 = v19534.wrapping_sub(v19537);
    let mut v19539: u32 = v19538.wrapping_add(24736057u32);
    let mut v19540: u32 = v19539 ^ 8176953u32;
    let mut v19541: u32 = v19540 << 1 as u64;
    let mut v19542: u32 = v19541 & 554834u32;
    let mut v19543: u32 = v19540.wrapping_add(875838377u32);
    let mut v19544: u32 = v19543.wrapping_sub(v19542);
    let mut v19545: u32 = v19533 ^ 582610085u32;
    let mut v19546: u64 = v19545 as u64;
    let mut v19547: u32 = v19544 ^ 892440519u32;
    let mut v19548: u32 = v19547.wrapping_add(2175613183u32);
    let mut v19549: u32 = v19548 ^ 3489398351u32;
    let mut v19550: u64 = v19546 << 2 as u64;
    let mut v19551: u64 = v19550.wrapping_add(v19407);
    let mut v19552: u64 = temari_payload_read_sized::<4>(ctx, v19551);
    let mut v19553: u32 = v19552 as u32;
    let mut v19554: u32 = v19549.wrapping_add(v19553);
    let mut v19555: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5954);
    let mut v19556: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v19557: u64 = v19556
        .wrapping_add(18446744072068163553 as u64);
    let mut v19558: u64 = v19555 << 2 as u64;
    let mut v19559: u64 = v19558
        & (17179869180 as u64);
    let mut v19560: u64 = v19559 ^ (72 as u64);
    let mut v19561: u64 = v19560.wrapping_add(v19557);
    let mut v19562: u64 = temari_payload_read_sized::<4>(ctx, v19561);
    let mut v19563: u32 = v19562 as u32;
    let mut v19564: u32 = v19563 << 1 as u64;
    let mut v19565: u32 = v19564.wrapping_add(1184525914u32);
    let mut v19566: u32 = v19565 & 1981330882u32;
    let mut v19567: u32 = v19563.wrapping_add(3730412046u32);
    let mut v19568: u32 = v19567.wrapping_sub(v19566);
    let mut v19569: u32 = v19548 << 1 as u64;
    let mut v19570: u32 = v19569 & 2683829406u32;
    let mut v19571: u32 = v19554.wrapping_add(v19570);
    let mut v19572: u32 = v19571 << 1 as u64;
    let mut v19573: u32 = v19572.wrapping_add(1743591792u32);
    let mut v19574: u32 = v19573 & 1854312924u32;
    let mut v19575: u32 = v19568 ^ 3949250181u32;
    let mut v19576: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19575 as u64
    } else {
        (v19575 as u64)
            << (24 as u64 & 31 as u64)
            | v19575 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19577: u64 = v19208 >> 22 as u64;
    let mut v19578: u64 = v19577 & (1020 as u64);
    let mut v19579: u64 = v19578 ^ (544 as u64);
    let mut v19580: u64 = v19557.wrapping_add(v19579);
    let mut v19581: u64 = temari_payload_read_sized::<4>(ctx, v19580);
    let mut v19582: u32 = v19581 as u32;
    let mut v19583: u32 = v19582 << 1 as u64;
    let mut v19584: u32 = v19583.wrapping_add(1184525914u32);
    let mut v19585: u32 = v19584 & 1483131800u32;
    let mut v19586: u32 = v19582.wrapping_add(3481312505u32);
    let mut v19587: u32 = v19586.wrapping_sub(v19585);
    let mut v19588: u32 = v19587 ^ 1465207538u32;
    let mut v19589: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19588 as u64
    } else {
        (v19588 as u64)
            << (8 as u64 & 31 as u64)
            | v19588 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19590: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5869);
    let mut v19591: u64 = v19590 << 2 as u64;
    let mut v19592: u64 = v19591
        & (17179869180 as u64);
    let mut v19593: u64 = v19592 ^ (108 as u64);
    let mut v19594: u64 = v19593.wrapping_add(v19557);
    let mut v19595: u64 = temari_payload_read_sized::<4>(ctx, v19594);
    let mut v19596: u64 = v19595 << 1 as u64;
    let mut v19597: u64 = v19596
        .wrapping_add(1184525914 as u64);
    let mut v19598: u64 = v19597
        & (2747837306 as u64);
    let mut v19599: u64 = v19595.wrapping_sub(v19598);
    let mut v19600: u32 = v19599 as u32;
    let mut v19601: u32 = v19600.wrapping_add(4113665258u32);
    let mut v19602: u32 = v19601 ^ 1016255576u32;
    let mut v19603: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19602 as u64
    } else {
        (v19602 as u64)
            << (16 as u64 & 31 as u64)
            | v19602 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19604: u32 = v19571.wrapping_add(3946436006u32);
    let mut v19605: u32 = v19604.wrapping_sub(v19574);
    let mut v19606: u32 = v19576 ^ v19589;
    let mut v19607: u32 = v19606 ^ v19603;
    let mut v19608: u32 = v19607 ^ v19605;
    (*s).v19609 = v19608 ^ v19498;
    let mut v19610: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7070);
    let mut v19611: u64 = v19610 ^ v19497;
    let mut v19612: u32 = v19611 as u32;
    (*s).v19613 = v19612 ^ 201466956u32;
    (*s).v19614 = (*s).v19609 ^ 2664840065u32;
    (*s).v19615 = temari_payload_read_sized::<8>(ctx, (*s).v928);
    return 14 as u32;
}

