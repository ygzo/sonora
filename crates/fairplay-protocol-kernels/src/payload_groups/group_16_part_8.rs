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
pub(crate) unsafe fn temari_payload_block_43ad19_chunk_8(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_43ad19_state,
) -> u32 {
    let mut v11359: u32 = (*s).v11358 << 1 as u64;
    let mut v11360: u32 = v11359 & 8397234u32;
    let mut v11361: u32 = (*s).v11358.wrapping_add(357587161u32);
    let mut v11362: u32 = v11361.wrapping_sub(v11360);
    let mut v11363: u32 = v11362 ^ 3796350525u32;
    let mut v11364: u32 = v11363 << 1 as u64;
    let mut v11365: u32 = v11364.wrapping_add(190u32);
    let mut v11366: u32 = v11365 & 4152402400u32;
    let mut v11367: u32 = v11363.wrapping_add(2076201295u32);
    let mut v11368: u32 = v11367.wrapping_sub(v11366);
    let mut v11369: u32 = (*s).v11355 ^ 751961236u32;
    let mut v11370: u32 = v11369 << 1 as u64;
    let mut v11371: u32 = v11370 & 578833480u32;
    let mut v11372: u32 = v11369.wrapping_sub(v11371);
    let mut v11373: u32 = v11372.wrapping_add(393635364u32);
    let mut v11374: u32 = v11373 ^ 1506357659u32;
    let mut v11375: u32 = v11374 << 1 as u64;
    let mut v11376: u32 = v11375.wrapping_add(2u32);
    let mut v11377: u32 = v11376 & 438604966u32;
    let mut v11378: u32 = v11374.wrapping_add(219302484u32);
    let mut v11379: u32 = v11378.wrapping_sub(v11377);
    let mut v11380: u32 = v11368 ^ v11379;
    let mut v11381: u32 = v11380 ^ v11373;
    let mut v11382: u32 = v11381 ^ 3504657607u32;
    let mut v11383: u32 = v11382.wrapping_add(94u32);
    let mut v11384: u64 = v11383 as u64;
    let mut v11385: u32 = v11373 ^ 2788609636u32;
    let mut v11386: u32 = v11385.wrapping_add(2175613183u32);
    let mut v11387: u32 = v11386 ^ 2080370617u32;
    let mut v11388: u64 = v11384 << 2 as u64;
    let mut v11389: u64 = v11388.wrapping_add((*s).v11209);
    let mut v11390: u64 = temari_payload_read_sized::<4>(ctx, v11389);
    let mut v11391: u32 = v11390 as u32;
    let mut v11392: u32 = v11387.wrapping_add(v11391);
    let mut v11393: u32 = v11386 << 1 as u64;
    let mut v11394: u32 = v11393 & 4160741234u32;
    let mut v11395: u32 = v11392.wrapping_add(v11394);
    let mut v11396: u32 = (*s).v11342 & 255u32;
    let mut v11397: u32 = v11396 ^ 64u32;
    let mut v11398: u32 = (*s).v11342 << 1 as u64;
    let mut v11399: u32 = v11398 & 306u32;
    let mut v11400: u32 = v11397.wrapping_sub(v11399);
    let mut v11401: u32 = v11400.wrapping_add(5140889u32);
    let mut v11402: u32 = v11401 ^ 17133976u32;
    let mut v11403: u32 = v11402 << 1 as u64;
    let mut v11404: u32 = v11403 & 1318438u32;
    let mut v11405: u32 = v11402.wrapping_add(104476435u32);
    let mut v11406: u32 = v11405.wrapping_sub(v11404);
    let mut v11407: u32 = v11396 ^ 126u32;
    let mut v11408: u32 = v11407 << 1 as u64;
    let mut v11409: u32 = v11408 & 210u32;
    let mut v11410: u32 = v11407.wrapping_add(3310857833u32);
    let mut v11411: u32 = v11410.wrapping_sub(v11409);
    let mut v11412: u32 = v11411 ^ 1699194425u32;
    let mut v11413: u32 = v11412 << 1 as u64;
    let mut v11414: u32 = v11413 & 5298u32;
    let mut v11415: u32 = v11412.wrapping_add(3234511449u32);
    let mut v11416: u32 = v11415.wrapping_sub(v11414);
    let mut v11417: u32 = v11416 ^ 1624945334u32;
    let mut v11418: u64 = v11417 as u64;
    let mut v11419: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v11420: u64 = v11419
        .wrapping_add(18446744073675450582 as u64);
    let mut v11421: u64 = v11418 << 2 as u64;
    let mut v11422: u64 = v11420.wrapping_add(v11421);
    let mut v11423: u64 = temari_payload_read_sized::<4>(ctx, v11422);
    let mut v11424: u32 = v11423 as u32;
    let mut v11425: u32 = v11395 << 1 as u64;
    let mut v11426: u32 = v11425.wrapping_add(266679964u32);
    let mut v11427: u32 = v11426 & 824950298u32;
    let mut v11428: u32 = ((*s).v11345 as u64
        >> 16 as u64) as u32;
    let mut v11429: u32 = v11428 & 255u32;
    let mut v11430: u32 = v11429 ^ 53u32;
    let mut v11431: u32 = v11430 << 1 as u64;
    let mut v11432: u32 = v11431 & 312u32;
    let mut v11433: u32 = v11430.wrapping_add(28276124u32);
    let mut v11434: u32 = v11433.wrapping_sub(v11432);
    let mut v11435: u32 = v11434 ^ 552531222u32;
    let mut v11436: u32 = v11435 << 1 as u64;
    let mut v11437: u32 = v11436 & 1107298620u32;
    let mut v11438: u32 = v11435.wrapping_sub(v11437);
    let mut v11439: u32 = v11438.wrapping_add(725245086u32);
    let mut v11440: u32 = v11439 ^ 175889567u32;
    let mut v11441: u32 = v11440 << 1 as u64;
    let mut v11442: u32 = v11441.wrapping_add(174486312u32);
    let mut v11443: u32 = v11442 & 199013774u32;
    let mut v11444: u32 = v11440.wrapping_add(1528927323u32);
    let mut v11445: u32 = v11444.wrapping_sub(v11443);
    let mut v11446: u32 = v11429 ^ 208u32;
    let mut v11447: u32 = v11446 << 1 as u64;
    let mut v11448: u32 = v11447 & 276u32;
    let mut v11449: u32 = v11446.wrapping_add(791725194u32);
    let mut v11450: u32 = v11449.wrapping_sub(v11448);
    let mut v11451: u32 = v11450 ^ 221388426u32;
    let mut v11452: u32 = v11451 << 1 as u64;
    let mut v11453: u32 = v11452 & 1073752412u32;
    let mut v11454: u32 = v11451.wrapping_add(676345006u32);
    let mut v11455: u32 = v11454.wrapping_sub(v11453);
    let mut v11456: u64 = (*s).v11344 >> 24 as u64;
    let mut v11457: u64 = v11456 << 1 as u64;
    let mut v11458: u64 = v11457
        .wrapping_add(808 as u64);
    let mut v11459: u64 = v11458 & (1194 as u64);
    let mut v11460: u64 = v11459
        ^ (1440452607 as u64);
    let mut v11461: u64 = v11460.wrapping_add(v11456);
    let mut v11462: u32 = v11461 as u32;
    let mut v11463: u32 = v11462.wrapping_add(3033675754u32);
    let mut v11464: u64 = v11456 << 2 as u64;
    let mut v11465: u64 = v11464 ^ (308 as u64);
    let mut v11466: u64 = v11465.wrapping_add((*s).v11014);
    let mut v11467: u64 = temari_payload_read_sized::<4>(ctx, v11466);
    let mut v11468: u64 = v11467 ^ v11456;
    let mut v11469: u32 = v11468 as u32;
    let mut v11470: u32 = v11463 ^ v11469;
    let mut v11471: u32 = v11470 ^ 1183305432u32;
    let mut v11472: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v11471 as u64
    } else {
        (v11471 as u64)
            << (8 as u64 & 31 as u64)
            | v11471 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11473: u32 = v11455 ^ 173207181u32;
    let mut v11474: u64 = v11473 as u64;
    let mut v11475: u64 = v11474 << 2 as u64;
    let mut v11476: u64 = v11475.wrapping_add((*s).v11014);
    let mut v11477: u64 = temari_payload_read_sized::<4>(ctx, v11476);
    let mut v11478: u32 = v11477 as u32;
    let mut v11479: u32 = v11406 ^ v11424;
    let mut v11480: u32 = v11479 ^ 3208134953u32;
    let mut v11481: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11480 as u64
    } else {
        (v11480 as u64)
            << (16 as u64 & 31 as u64)
            | v11480 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11482: u32 = v11395.wrapping_add(545815131u32);
    let mut v11483: u32 = v11482.wrapping_sub(v11427);
    let mut v11484: u32 = v11483 ^ 1086055288u32;
    let mut v11485: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v11484 as u64
    } else {
        (v11484 as u64)
            << (24 as u64 & 31 as u64)
            | v11484 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11486: u32 = v11481 ^ v11478;
    let mut v11487: u32 = v11486 ^ v11472;
    let mut v11488: u32 = v11487 ^ v11445;
    let mut v11489: u32 = v11488 ^ v11485;
    let mut v11490: u32 = v11489 ^ (*s).v11130;
    let mut v11491: u32 = v11490 ^ v11439;
    let mut v11492: u32 = v11491 ^ 1823543264u32;
    let mut v11493: u32 = if (*s).v11176 as i32 != 0 {
        (*s).v11166
    } else {
        v11492
    };
    let mut v11494: u64 = v11493 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5574, v11494);
    let mut v11496: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6076);
    let mut v11497: u64 = v11496 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v923, v11497);
    let mut v11499: u32 = if (*s).v11176 as i32 != 0 {
        v11492
    } else {
        (*s).v11337
    };
    let mut v11500: u64 = v11499 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6403, v11500);
    let mut v11502: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6714);
    let mut v11503: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6543);
    let mut v11504: u64 = v11503 ^ v11502;
    let mut v11505: u64 = v11504
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5727, v11505);
    temari_payload_write_sized::<8>(ctx, (*s).v5729, v11505);
    let mut v11508: u64 = v11504 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6469, v11508);
    let mut v11510: u32 = v11504 as u32;
    let mut v11511: u32 = (v11510 as u64 >> 8 as u64)
        as u32;
    let mut v11512: u32 = v11511 & 255u32;
    let mut v11513: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8546);
    let mut v11514: u64 = v11513
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8687, v11514);
    temari_payload_write_sized::<4>(ctx, (*s).v8737, v11514);
    let mut v11517: u64 = v11513 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8694, v11517);
    let mut v11519: u32 = v11513 as u32;
    let mut v11520: u32 = (v11519 as u64 >> 8 as u64)
        as u32;
    let mut v11521: u32 = v11520 & 255u32;
    temari_payload_write_sized::<4>(ctx, (*s).v8733, v11514);
    let mut v11523: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8671);
    let mut v11524: u64 = v11523
        & (4294967295 as u64);
    let mut v11525: u64 = v11523 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8826, v11525);
    let mut v11527: u32 = v11523 as u32;
    let mut v11528: u32 = (v11527 as u64 >> 8 as u64)
        as u32;
    let mut v11529: u32 = v11528 & 255u32;
    let mut v11530: u64 = v11529 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8546, v11524);
    let mut v11532: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8675);
    let mut v11533: u64 = v11532
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v8870, v11533);
    let mut v11535: u64 = v11532 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8874, v11535);
    temari_payload_write_sized::<4>(ctx, (*s).v8864, v11533);
    let mut v11538: u64 = v11532 >> 8 as u64;
    let mut v11539: u64 = v11538 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v8866, v11539);
    let mut v11541: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v11542: u64 = v11541
        .wrapping_add(18446744072068163553 as u64);
    let mut v11543: u64 = v11496 >> 6 as u64;
    let mut v11544: u64 = v11543 & (1020 as u64);
    let mut v11545: u64 = v11544 ^ (840 as u64);
    let mut v11546: u64 = v11542.wrapping_add(v11545);
    let mut v11547: u64 = temari_payload_read_sized::<4>(ctx, v11546);
    let mut v11548: u32 = v11547 as u32;
    let mut v11549: u32 = v11512 ^ 154u32;
    let mut v11550: u32 = v11549 << 1 as u64;
    let mut v11551: u32 = v11550 & 282u32;
    let mut v11552: u32 = v11549.wrapping_add(106338701u32);
    let mut v11553: u32 = v11552.wrapping_sub(v11551);
    let mut v11554: u32 = v11521 ^ 86u32;
    let mut v11555: u32 = v11554 << 1 as u64;
    let mut v11556: u32 = v11555 & 346u32;
    let mut v11557: u32 = v11554.wrapping_add(1823917u32);
    let mut v11558: u32 = v11557.wrapping_sub(v11556);
    temari_payload_write_sized::<8>(ctx, (*s).v8881, v11530);
    let mut v11560: u32 = v11529 ^ 69u32;
    let mut v11561: u32 = v11560 << 1 as u64;
    let mut v11562: u32 = v11561 & 254u32;
    let mut v11563: u32 = v11560.wrapping_add(3765921919u32);
    let mut v11564: u32 = v11563.wrapping_sub(v11562);
    let mut v11565: u64 = v11564 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v8675, v11565);
    let mut v11567: u64 = v11496 >> 24 as u64;
    let mut v11568: u64 = v11567 & (255 as u64);
    let mut v11569: u32 = v11568 as u32;
    let mut v11570: u32 = v11569 ^ 53u32;
    let mut v11571: u32 = v11570 << 1 as u64;
    let mut v11572: u32 = v11571.wrapping_add(808u32);
    let mut v11573: u32 = v11572 & 588u32;
    let mut v11574: u32 = v11573 ^ 4254973951u32;
    let mut v11575: u32 = v11570.wrapping_add(1999445691u32);
    let mut v11576: u32 = v11575.wrapping_add(v11574);
    let mut v11577: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v11578: u64 = v11568 << 2 as u64;
    let mut v11579: u64 = v11578 ^ (480 as u64);
    let mut v11580: u64 = v11579
        .wrapping_add(18446744071780628166 as u64);
    let mut v11581: u64 = v11580.wrapping_add(v11577);
    let mut v11582: u64 = temari_payload_read_sized::<4>(ctx, v11581);
    let mut v11583: u64 = v11582 ^ v11568;
    let mut v11584: u32 = v11583 as u32;
    let mut v11585: u32 = v11496 as u32;
    let mut v11586: u32 = (v11585 as u64 >> 16 as u64)
        as u32;
    let mut v11587: u32 = v11586 & 255u32;
    let mut v11588: u32 = v11587 ^ 84u32;
    let mut v11589: u32 = v11588 << 1 as u64;
    let mut v11590: u32 = v11589 & 440u32;
    let mut v11591: u32 = v11588.wrapping_add(1329680860u32);
    let mut v11592: u32 = v11591.wrapping_sub(v11590);
    let mut v11593: u32 = v11592 ^ 264573389u32;
    let mut v11594: u32 = v11593 << 1 as u64;
    let mut v11595: u32 = v11594 & 17304852u32;
    let mut v11596: u32 = v11593.wrapping_add(1017480842u32);
    let mut v11597: u32 = v11596.wrapping_sub(v11595);
    let mut v11598: u32 = v11587 ^ 139u32;
    let mut v11599: u32 = v11598 << 1 as u64;
    let mut v11600: u32 = v11599 & 2u32;
    let mut v11601: u32 = v11598.wrapping_add(2078600705u32);
    let mut v11602: u32 = v11601.wrapping_sub(v11600);
    let mut v11603: u32 = v11602 ^ 969600585u32;
    let mut v11604: u32 = v11603 << 1 as u64;
    let mut v11605: u32 = v11604 & 2152990210u32;
    let mut v11606: u32 = v11603.wrapping_add(1417361153u32);
    let mut v11607: u32 = v11606.wrapping_sub(v11605);
    let mut v11608: u64 = temari_payload_read_sized::<8>(ctx, (*s).v923);
    let mut v11609: u64 = v11608 << 2 as u64;
    let mut v11610: u64 = v11609
        & (17179869180 as u64);
    let mut v11611: u64 = v11610 ^ (636 as u64);
    let mut v11612: u64 = v11611.wrapping_add(v11542);
    let mut v11613: u64 = temari_payload_read_sized::<4>(ctx, v11612);
    let mut v11614: u32 = v11613 as u32;
    let mut v11615: u32 = v11614 << 1 as u64;
    let mut v11616: u32 = v11615.wrapping_add(110784090u32);
    let mut v11617: u32 = v11616 & 744140070u32;
    let mut v11618: u32 = v11614.wrapping_add(3111816640u32);
    let mut v11619: u32 = v11618.wrapping_sub(v11617);
    let mut v11620: u32 = v11576 ^ v11584;
    let mut v11621: u32 = v11620 ^ 1667174648u32;
    let mut v11622: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v11621 as u64
    } else {
        (v11621 as u64)
            << (8 as u64 & 31 as u64)
            | v11621 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11623: u32 = v11548 << 1 as u64;
    let mut v11624: u32 = v11623.wrapping_add(1184525914u32);
    let mut v11625: u32 = v11624 & 3532337928u32;
    let mut v11626: u32 = v11619 ^ 642935347u32;
    let mut v11627: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11626 as u64
    } else {
        (v11626 as u64)
            << (16 as u64 & 31 as u64)
            | v11626 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11628: u32 = v11548.wrapping_add(210948273u32);
    let mut v11629: u32 = v11628.wrapping_sub(v11625);
    let mut v11630: u32 = v11607 ^ 374683483u32;
    let mut v11631: u64 = v11630 as u64;
    let mut v11632: u32 = v11629 ^ 2570107491u32;
    let mut v11633: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v11632 as u64
    } else {
        (v11632 as u64)
            << (24 as u64 & 31 as u64)
            | v11632 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11634: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v11635: u64 = v11634
        .wrapping_add(18446744073675450582 as u64);
    let mut v11636: u64 = v11631 << 2 as u64;
    let mut v11637: u64 = v11635.wrapping_add(v11636);
    let mut v11638: u64 = temari_payload_read_sized::<4>(ctx, v11637);
    let mut v11639: u32 = v11638 as u32;
    let mut v11640: u32 = v11633 ^ v11597;
    let mut v11641: u32 = v11640 ^ v11622;
    let mut v11642: u32 = v11641 ^ v11639;
    let mut v11643: u32 = v11642 ^ v11627;
    let mut v11644: u64 = v11643 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6076, v11644);
    let mut v11646: u64 = v11505 >> 24 as u64;
    let mut v11647: u64 = v11646 << 2 as u64;
    let mut v11648: u64 = v11647 ^ (376 as u64);
    let mut v11649: u64 = v11635.wrapping_add(v11648);
    let mut v11650: u64 = temari_payload_read_sized::<4>(ctx, v11649);
    let mut v11651: u64 = v11650 ^ v11646;
    let mut v11652: u32 = v11651 as u32;
    let mut v11653: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5727);
    let mut v11654: u32 = v11653 as u32;
    let mut v11655: u32 = (v11654 as u64 >> 16 as u64)
        as u32;
    let mut v11656: u32 = v11655 & 255u32;
    let mut v11657: u32 = v11656 ^ 244u32;
    let mut v11658: u32 = v11657 << 1 as u64;
    let mut v11659: u32 = v11658 & 350u32;
    let mut v11660: u32 = v11657.wrapping_add(2965388207u32);
    let mut v11661: u32 = v11660.wrapping_sub(v11659);
    let mut v11662: u32 = v11661 ^ 583217583u32;
    let mut v11663: u32 = v11662 << 1 as u64;
    let mut v11664: u32 = v11663 & 604379106u32;
    let mut v11665: u32 = v11662.wrapping_add(4067658737u32);
    let mut v11666: u32 = v11665.wrapping_sub(v11664);
    let mut v11667: u32 = v11656 ^ 2147179276u32;
    let mut v11668: u32 = v11666 ^ 1617985966u32;
    let mut v11669: u64 = v11668 as u64;
    let mut v11670: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v11671: u64 = v11670
        .wrapping_add(18446744072019234897 as u64);
    let mut v11672: u64 = v11669 << 2 as u64;
    let mut v11673: u64 = v11672.wrapping_add(v11671);
    let mut v11674: u64 = temari_payload_read_sized::<4>(ctx, v11673);
    let mut v11675: u32 = v11674 as u32;
    let mut v11676: u32 = v11667.wrapping_add(v11675);
    let mut v11677: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5729);
    let mut v11678: u32 = v11677 as u32;
    let mut v11679: u32 = (v11678 as u64 >> 15 as u64)
        as u32;
    let mut v11680: u32 = v11679 & 498u32;
    let mut v11681: u32 = v11680 ^ 482u32;
    let mut v11682: u32 = v11676.wrapping_add(v11681);
    let mut v11683: u32 = v11682.wrapping_add(2242144269u32);
    let mut v11684: u32 = v11652 ^ 271181535u32;
    let mut v11685: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v11684 as u64
    } else {
        (v11684 as u64)
            << (8 as u64 & 31 as u64)
            | v11684 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11686: u32 = v11685.wrapping_mul(2147483646u32);
    let mut v11687: u32 = v11686 & 1116453612u32;
    let mut v11688: u32 = v11685.wrapping_add(v11687);
    let mut v11689: u32 = 558226806u32.wrapping_sub(v11688);
    let mut v11690: u32 = v11683 ^ v11685;
    let mut v11691: u32 = v11690 << 1 as u64;
    let mut v11692: u32 = v11691 & 1406468752u32;
    let mut v11693: u32 = v11690.wrapping_add(703234376u32);
    let mut v11694: u32 = v11693.wrapping_sub(v11692);
    let mut v11695: u32 = v11694 ^ 3591732919u32;
    let mut v11696: u32 = v11682.wrapping_add(1525699321u32);
    let mut v11697: u32 = v11696.wrapping_add(v11695);
    let mut v11698: u32 = v11697 << 1 as u64;
    let mut v11699: u32 = v11698.wrapping_add(1432889898u32);
    let mut v11700: u32 = v11699 & 2765624234u32;
    let mut v11701: u32 = v11697.wrapping_add(2099257066u32);
    let mut v11702: u32 = v11701.wrapping_sub(v11700);
    let mut v11703: u32 = v11689 ^ v11702;
    let mut v11704: u32 = v11703 ^ v11685;
    let mut v11705: u32 = v11704 ^ 1932121251u32;
    let mut v11706: u32 = v11683.wrapping_add(v11705);
    let mut v11707: u32 = v11706 << 1 as u64;
    let mut v11708: u32 = v11707 & 4205102732u32;
    let mut v11709: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6469);
    let mut v11710: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v11711: u64 = v11710
        .wrapping_add(18446744072068163553 as u64);
    let mut v11712: u64 = v11709 << 2 as u64;
    let mut v11713: u64 = v11712
        & (17179869180 as u64);
    let mut v11714: u64 = v11713 ^ (360 as u64);
    let mut v11715: u64 = v11714.wrapping_add(v11711);
    let mut v11716: u64 = temari_payload_read_sized::<4>(ctx, v11715);
    let mut v11717: u32 = v11716 as u32;
    let mut v11718: u32 = v11717 << 1 as u64;
    let mut v11719: u32 = v11718.wrapping_add(1184525914u32);
    let mut v11720: u32 = v11719 & 1834829054u32;
    let mut v11721: u32 = v11717.wrapping_add(3657161132u32);
    let mut v11722: u32 = v11721.wrapping_sub(v11720);
    let mut v11723: u32 = v11512 ^ 247u32;
    let mut v11724: u32 = v11723 << 1 as u64;
    let mut v11725: u32 = v11724 & 112u32;
    let mut v11726: u32 = v11723.wrapping_add(819018296u32);
    let mut v11727: u32 = v11726.wrapping_sub(v11725);
    let mut v11728: u32 = v11727 ^ 327236496u32;
    let mut v11729: u32 = v11728 << 1 as u64;
    let mut v11730: u32 = v11729 & 1140852014u32;
    let mut v11731: u32 = v11728.wrapping_sub(v11730);
    let mut v11732: u32 = v11731.wrapping_add(1789782679u32);
    let mut v11733: u32 = v11732 ^ 1241377693u32;
    let mut v11734: u32 = v11733 << 1 as u64;
    let mut v11735: u32 = v11734.wrapping_add(711357224u32);
    let mut v11736: u32 = v11735 & 1706593010u32;
    let mut v11737: u32 = v11733.wrapping_add(2282716941u32);
    let mut v11738: u32 = v11737.wrapping_sub(v11736);
    let mut v11739: u32 = v11553 ^ 853428556u32;
    let mut v11740: u32 = v11739 << 1 as u64;
    let mut v11741: u32 = v11740 & 671093544u32;
    let mut v11742: u32 = v11739.wrapping_add(520300948u32);
    let mut v11743: u32 = v11742.wrapping_sub(v11741);
    let mut v11744: u32 = v11743 ^ 730593751u32;
    let mut v11745: u64 = v11744 as u64;
    let mut v11746: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v11747: u64 = v11746
        .wrapping_add(18446744071780628166 as u64);
    let mut v11748: u64 = v11745 << 2 as u64;
    let mut v11749: u64 = v11747.wrapping_add(v11748);
    let mut v11750: u64 = temari_payload_read_sized::<4>(ctx, v11749);
    let mut v11751: u32 = v11750 as u32;
    let mut v11752: u32 = v11722 ^ 132016857u32;
    let mut v11753: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11752 as u64
    } else {
        (v11752 as u64)
            << (16 as u64 & 31 as u64)
            | v11752 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11754: u32 = v11738 ^ v11751;
    let mut v11755: u32 = v11754 ^ v11732;
    let mut v11756: u32 = v11755 ^ 3712437391u32;
    let mut v11757: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v11756 as u64
    } else {
        (v11756 as u64)
            << (24 as u64 & 31 as u64)
            | v11756 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11758: u32 = v11757 ^ v11753;
    let mut v11759: u32 = v11706.wrapping_add(2102551366u32);
    let mut v11760: u32 = v11759.wrapping_sub(v11708);
    let mut v11761: u32 = v11758 ^ v11760;
    let mut v11762: u64 = v11761 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6873, v11762);
    let mut v11764: u32 = v11643 ^ 2489348923u32;
    let mut v11765: u32 = v11764.wrapping_add(3595730604u32);
    let mut v11766: u32 = v11765 ^ 3218472447u32;
    let mut v11767: u32 = v11765 << 1 as u64;
    let mut v11768: u32 = v11767 & 2141977598u32;
    let mut v11769: u32 = v11768.wrapping_add(v11766);
    let mut v11770: u32 = v11761 ^ 607668112u32;
    let mut v11771: u32 = v11770.wrapping_add(699236693u32);
    let mut v11772: u32 = v11771 ^ 3942502398u32;
    let mut v11773: u32 = v11769.wrapping_add(v11772);
    let mut v11774: u32 = v11771 << 1 as u64;
    let mut v11775: u32 = v11774 & 3590037500u32;
    let mut v11776: u32 = v11773.wrapping_add(v11775);
    let mut v11777: u64 = v11776 as u64;
    let mut v11778: u32 = v11776 << 1 as u64;
    let mut v11779: u32 = v11778.wrapping_add(3982418698u32);
    let mut v11780: u32 = v11779 & 3957780368u32;
    temari_payload_write_sized::<8>(ctx, (*s).v8671, v11777);
    let mut v11782: u32 = v11776.wrapping_sub(v11780);
    let mut v11783: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8826);
    let mut v11784: u64 = v11783 << 2 as u64;
    let mut v11785: u64 = v11784
        & (17179869180 as u64);
    let mut v11786: u64 = v11785 ^ (960 as u64);
    let mut v11787: u64 = v11786.wrapping_add(v11711);
    let mut v11788: u64 = temari_payload_read_sized::<4>(ctx, v11787);
    let mut v11789: u64 = v11788 << 1 as u64;
    let mut v11790: u64 = v11789
        .wrapping_add(43675226 as u64);
    let mut v11791: u64 = v11790 & (35010294 as u64);
    let mut v11792: u64 = v11788.wrapping_sub(v11791);
    let mut v11793: u32 = v11792 as u32;
    let mut v11794: u32 = v11793.wrapping_add(2757251752u32);
    let mut v11795: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8733);
    let mut v11796: u64 = v11795 >> 14 as u64;
    let mut v11797: u64 = v11796 & (1020 as u64);
    let mut v11798: u64 = v11797 ^ (180 as u64);
    let mut v11799: u64 = v11798.wrapping_add(v11711);
    let mut v11800: u64 = temari_payload_read_sized::<4>(ctx, v11799);
    let mut v11801: u32 = v11800 as u32;
    let mut v11802: u32 = v11801 << 1 as u64;
    let mut v11803: u32 = v11802.wrapping_add(1184525914u32);
    let mut v11804: u32 = v11803 & 1578063656u32;
    let mut v11805: u32 = v11801.wrapping_add(3528778433u32);
    let mut v11806: u32 = v11805.wrapping_sub(v11804);
    let mut v11807: u32 = v11558 ^ 742466u32;
    let mut v11808: u32 = v11807 << 1 as u64;
    let mut v11809: u32 = v11808 & 2100242u32;
    let mut v11810: u32 = v11807.wrapping_add(194258441u32);
    let mut v11811: u32 = v11810.wrapping_sub(v11809);
    let mut v11812: u32 = v11521 ^ 3212771206u32;
    let mut v11813: u32 = v11811 ^ 193242711u32;
    let mut v11814: u64 = v11813 as u64;
    let mut v11815: u64 = v11814 << 2 as u64;
    let mut v11816: u64 = v11671.wrapping_add(v11815);
    let mut v11817: u64 = temari_payload_read_sized::<4>(ctx, v11816);
    let mut v11818: u32 = v11817 as u32;
    let mut v11819: u32 = v11812.wrapping_add(v11818);
    let mut v11820: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8687);
    let mut v11821: u64 = v11820 >> 22 as u64;
    let mut v11822: u64 = v11821 & (1020 as u64);
    let mut v11823: u64 = v11822 ^ (588 as u64);
    let mut v11824: u64 = v11823.wrapping_add(v11711);
    let mut v11825: u64 = temari_payload_read_sized::<4>(ctx, v11824);
    let mut v11826: u32 = v11825 as u32;
    let mut v11827: u32 = v11826 << 1 as u64;
    let mut v11828: u32 = v11827.wrapping_add(1184525914u32);
    let mut v11829: u32 = v11828 & 1168030550u32;
    let mut v11830: u32 = v11826.wrapping_add(3323761880u32);
    let mut v11831: u32 = v11830.wrapping_sub(v11829);
    let mut v11832: u32 = v11831 ^ 676343172u32;
    let mut v11833: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v11832 as u64
    } else {
        (v11832 as u64)
            << (8 as u64 & 31 as u64)
            | v11832 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11834: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8737);
    let mut v11835: u32 = v11834 as u32;
    let mut v11836: u32 = (v11835 as u64 >> 7 as u64)
        as u32;
    let mut v11837: u32 = v11836 & 126u32;
    let mut v11838: u32 = v11837 ^ 114u32;
    let mut v11839: u32 = v11819.wrapping_add(v11838);
    let mut v11840: u32 = v11839 << 1 as u64;
    let mut v11841: u32 = v11840.wrapping_add(2353105294u32);
    let mut v11842: u32 = v11841 & 3782328988u32;
    let mut v11843: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8694);
    let mut v11844: u32 = v11843 as u32;
    let mut v11845: u32 = v11844 ^ 107u32;
    let mut v11846: u32 = v11845 << 1 as u64;
    let mut v11847: u32 = v11846 & 210u32;
    let mut v11848: u32 = v11845.wrapping_add(1406583657u32);
    let mut v11849: u32 = v11848.wrapping_sub(v11847);
    let mut v11850: u32 = v11849 ^ 320046049u32;
    let mut v11851: u32 = v11850 << 1 as u64;
    let mut v11852: u32 = v11851 & 2164271588u32;
    let mut v11853: u32 = v11850.wrapping_add(1301812466u32);
    let mut v11854: u32 = v11853.wrapping_sub(v11852);
    let mut v11855: u32 = v11844 ^ 102u32;
    let mut v11856: u32 = v11855 << 1 as u64;
    let mut v11857: u32 = v11856 & 220u32;
    let mut v11858: u32 = v11855.wrapping_add(774521966u32);
    let mut v11859: u32 = v11858.wrapping_sub(v11857);
    let mut v11860: u32 = v11859 ^ 184569903u32;
    let mut v11861: u32 = v11860 << 1 as u64;
    let mut v11862: u32 = v11861 & 34875966u32;
    let mut v11863: u32 = v11860.wrapping_add(455021855u32);
    let mut v11864: u32 = v11863.wrapping_sub(v11862);
    let mut v11865: u32 = v11864 ^ 1043661219u32;
    let mut v11866: u64 = v11865 as u64;
    let mut v11867: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v11868: u64 = v11867
        .wrapping_add(18446744073675450582 as u64);
    let mut v11869: u64 = v11866 << 2 as u64;
    let mut v11870: u64 = v11868.wrapping_add(v11869);
    let mut v11871: u64 = temari_payload_read_sized::<4>(ctx, v11870);
    let mut v11872: u32 = v11871 as u32;
    let mut v11873: u32 = v11854 ^ v11872;
    let mut v11874: u32 = v11873 ^ 1616949453u32;
    let mut v11875: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11874 as u64
    } else {
        (v11874 as u64)
            << (16 as u64 & 31 as u64)
            | v11874 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11876: u32 = v11839.wrapping_add(3067717141u32);
    let mut v11877: u32 = v11876.wrapping_sub(v11842);
    let mut v11878: u32 = v11877 ^ 2013179673u32;
    let mut v11879: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v11878 as u64
    } else {
        (v11878 as u64)
            << (24 as u64 & 31 as u64)
            | v11878 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11880: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8881);
    let mut v11881: u32 = v11880 as u32;
    let mut v11882: u32 = v11881 ^ 144u32;
    let mut v11883: u32 = v11882 << 1 as u64;
    let mut v11884: u32 = v11883 & 178u32;
    let mut v11885: u32 = v11882.wrapping_add(2919148377u32);
    let mut v11886: u32 = v11885.wrapping_sub(v11884);
    let mut v11887: u32 = v11886 ^ 662617881u32;
    let mut v11888: u32 = v11887 << 1 as u64;
    let mut v11889: u32 = v11888 & 285214364u32;
    let mut v11890: u32 = v11887.wrapping_sub(v11889);
    let mut v11891: u32 = v11890.wrapping_add(3102950222u32);
    let mut v11892: u32 = v11891 ^ 846419930u32;
    let mut v11893: u32 = v11892 << 1 as u64;
    let mut v11894: u32 = v11893.wrapping_add(2858840872u32);
    let mut v11895: u32 = v11894 & 3631046384u32;
    let mut v11896: u32 = v11892.wrapping_add(3244943628u32);
    let mut v11897: u32 = v11896.wrapping_sub(v11895);
    let mut v11898: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8548);
    let mut v11899: u64 = v11898 >> 22 as u64;
    let mut v11900: u64 = v11899 & (1020 as u64);
    let mut v11901: u64 = v11900 ^ (876 as u64);
    let mut v11902: u64 = v11901.wrapping_add(v11711);
    let mut v11903: u64 = temari_payload_read_sized::<4>(ctx, v11902);
    let mut v11904: u64 = v11903 << 1 as u64;
    let mut v11905: u64 = v11904
        .wrapping_add(1184525914 as u64);
    let mut v11906: u64 = v11905
        & (4075932058 as u64);
    let mut v11907: u64 = v11903.wrapping_sub(v11906);
    let mut v11908: u32 = v11907 as u32;
    let mut v11909: u32 = v11908.wrapping_add(482745338u32);
    let mut v11910: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8546);
    let mut v11911: u32 = v11910 as u32;
    let mut v11912: u32 = (v11911 as u64 >> 16 as u64)
        as u32;
    let mut v11913: u32 = v11912 & 255u32;
    let mut v11914: u32 = v11913 ^ 13u32;
    let mut v11915: u32 = v11914 << 1 as u64;
    let mut v11916: u32 = v11915 & 370u32;
    let mut v11917: u32 = v11914.wrapping_add(643671993u32);
    let mut v11918: u32 = v11917.wrapping_sub(v11916);
    let mut v11919: u32 = v11909 ^ 187422054u32;
    let mut v11920: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v11919 as u64
    } else {
        (v11919 as u64)
            << (8 as u64 & 31 as u64)
            | v11919 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11921: u32 = v11918 ^ 1602043673u32;
    let mut v11922: u32 = v11921 << 1 as u64;
    let mut v11923: u32 = v11922 & 268461566u32;
    let mut v11924: u32 = v11921.wrapping_sub(v11923);
    let mut v11925: u32 = v11924.wrapping_add(177042175u32);
    let mut v11926: u32 = v11925 ^ 1940777726u32;
    let mut v11927: u32 = v11926 << 1 as u64;
    let mut v11928: u32 = v11927.wrapping_add(2858840872u32);
    let mut v11929: u32 = v11928 & 3176975496u32;
    let mut v11930: u32 = v11926.wrapping_add(3017908184u32);
    let mut v11931: u32 = v11930.wrapping_sub(v11929);
    let mut v11932: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8675);
    let mut v11933: u32 = v11932 as u32;
    let mut v11934: u32 = v11933 ^ 1384079999u32;
    let mut v11935: u32 = v11934 << 1 as u64;
    let mut v11936: u32 = v11935 & 1678773678u32;
    let mut v11937: u32 = v11934.wrapping_add(1987000023u32);
    let mut v11938: u32 = v11937.wrapping_sub(v11936);
    let mut v11939: u32 = v11913 ^ 148u32;
    let mut v11940: u32 = v11939 << 1 as u64;
    let mut v11941: u32 = v11940 & 178u32;
    let mut v11942: u32 = v11939.wrapping_add(464202841u32);
    let mut v11943: u32 = v11942.wrapping_sub(v11941);
    let mut v11944: u32 = v11938 ^ 3295100059u32;
    let mut v11945: u64 = v11944 as u64;
    let mut v11946: u64 = v11945 << 2 as u64;
    let mut v11947: u64 = v11946.wrapping_add(v11747);
    let mut v11948: u64 = temari_payload_read_sized::<4>(ctx, v11947);
    let mut v11949: u32 = v11948 as u32;
    let mut v11950: u32 = v11943 ^ 732540225u32;
    let mut v11951: u32 = v11950 << 1 as u64;
    let mut v11952: u32 = v11951 & 69586u32;
    let mut v11953: u32 = v11950.wrapping_add(151121897u32);
    let mut v11954: u32 = v11953.wrapping_sub(v11952);
    let mut v11955: u64 = temari_payload_read_sized::<8>(ctx, (*s).v687);
    let mut v11956: u32 = v11955 as u32;
    let mut v11957: u32 = v11956 ^ 2999386966u32;
    let mut v11958: u64 = v11957 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v687, v11958);
    let mut v11960: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6543);
    let mut v11961: u32 = v11960 as u32;
    let mut v11962: u32 = v11957 ^ v11961;
    let mut v11963: u64 = v11962 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6543, v11963);
    let mut v11965: u32 = v11962 ^ 607412114u32;
    let mut v11966: u64 = v11965 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8694, v11966);
    let mut v11968: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5590);
    let mut v11969: u32 = v11968 as u32;
    let mut v11970: u32 = v11962 ^ v11969;
    let mut v11971: u32 = v11970 ^ 758724669u32;
    let mut v11972: u64 = v11971 as u64;
    let mut v11973: u32 = v11971 << 1 as u64;
    let mut v11974: u32 = v11973.wrapping_add(950401196u32);
    let mut v11975: u32 = v11974 & 4294125826u32;
    temari_payload_write_sized::<8>(ctx, (*s).v8546, v11972);
    let mut v11977: u32 = v11971.wrapping_sub(v11975);
    let mut v11978: u32 = v11977.wrapping_add(474779863u32);
    let mut v11979: u64 = v11978 as u64;
    let mut v11980: u32 = v11782.wrapping_add(3970099533u32);
    let mut v11981: u64 = v11980 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8548, v11981);
    temari_payload_write_sized::<4>(ctx, (*s).v8675, v11979);
    let mut v11984: u32 = v11978 ^ v11980;
    let mut v11985: u64 = v11984 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5727, v11985);
    let mut v11987: u32 = v11794 ^ 1620100937u32;
    let mut v11988: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11987 as u64
    } else {
        (v11987 as u64)
            << (16 as u64 & 31 as u64)
            | v11987 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11989: u32 = v11954 ^ 956526212u32;
    let mut v11990: u64 = v11989 as u64;
    let mut v11991: u64 = v11990 << 2 as u64;
    let mut v11992: u64 = v11991.wrapping_add(v11747);
    let mut v11993: u64 = temari_payload_read_sized::<4>(ctx, v11992);
    let mut v11994: u32 = v11993 as u32;
    let mut v11995: u32 = v11897 ^ v11949;
    let mut v11996: u32 = v11995 ^ v11891;
    let mut v11997: u32 = v11996 ^ 2019870690u32;
    let mut v11998: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v11997 as u64
    } else {
        (v11997 as u64)
            << (24 as u64 & 31 as u64)
            | v11997 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11999: u32 = v11806 ^ v11833;
    let mut v12000: u32 = v11999 ^ v11879;
    let mut v12001: u32 = v12000 ^ v11875;
    let mut v12002: u32 = v12001 ^ v11984;
    let mut v12003: u32 = v12002 ^ 2074287015u32;
    let mut v12004: u32 = v11988 ^ v11920;
    let mut v12005: u32 = v12004 ^ v11994;
    let mut v12006: u32 = v12005 ^ v11998;
    let mut v12007: u32 = v12006 ^ v11931;
    let mut v12008: u32 = v12007 ^ v11925;
    let mut v12009: u32 = v12008 ^ v11984;
    let mut v12010: u32 = v12009 ^ 2136992145u32;
    let mut v12011: u64 = temari_payload_read_sized::<8>(ctx, (*s).v928);
    let mut v12012: u64 = v12011
        & (4294967295 as u64);
    let mut v12013: u8 = ((v12012
        == (1078211820 as u64)) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v12014: u32 = if v12013 as i32 != 0 {
        v12003
    } else {
        v12010
    };
    let mut v12015: u64 = v12014 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8687, v12015);
    let mut v12017: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8866);
    let mut v12018: u32 = v12017 as u32;
    let mut v12019: u32 = v12018 ^ 238u32;
    let mut v12020: u32 = v12019 << 1 as u64;
    let mut v12021: u32 = v12020 & 52u32;
    let mut v12022: u32 = v12019.wrapping_add(184437274u32);
    let mut v12023: u32 = v12022.wrapping_sub(v12021);
    let mut v12024: u64 = v11533 >> 24 as u64;
    let mut v12025: u32 = v12024 as u32;
    let mut v12026: u32 = v12025 ^ 157u32;
    let mut v12027: u32 = v12026.wrapping_add(2175613183u32);
    let mut v12028: u32 = v12027 ^ 2398015351u32;
    let mut v12029: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v12030: u64 = v12024 << 2 as u64;
    let mut v12031: u64 = v12030 ^ (780 as u64);
    let mut v12032: u64 = v12031
        .wrapping_add(18446744072019234897 as u64);
    let mut v12033: u64 = v12032.wrapping_add(v12029);
    let mut v12034: u64 = temari_payload_read_sized::<4>(ctx, v12033);
    let mut v12035: u32 = v12034 as u32;
    let mut v12036: u32 = v12027 << 1 as u64;
    let mut v12037: u32 = v12036 & 22549230u32;
    let mut v12038: u32 = v12037.wrapping_add(v12028);
    let mut v12039: u32 = v12038.wrapping_add(v12035);
    let mut v12040: u32 = v12039 << 1 as u64;
    let mut v12041: u32 = v12040.wrapping_add(3926357792u32);
    let mut v12042: u32 = v12041 & 3515920100u32;
    let mut v12043: u32 = v12018 ^ 146u32;
    let mut v12044: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8870);
    let mut v12045: u32 = v12044 as u32;
    let mut v12046: u32 = (v12045 as u64 >> 7 as u64)
        as u32;
    let mut v12047: u32 = v12046 & 90u32;
    let mut v12048: u32 = v12043.wrapping_add(1321699373u32);
    let mut v12049: u32 = v12048.wrapping_sub(v12047);
    let mut v12050: u32 = v12049 ^ 2397410793u32;
    let mut v12051: u32 = v12050 << 1 as u64;
    let mut v12052: u32 = v12051 & 4458632u32;
    let mut v12053: u32 = v12050.wrapping_sub(v12052);
    let mut v12054: u32 = v12053.wrapping_add(498811972u32);
    let mut v12055: u32 = v12054 ^ 3717814587u32;
    let mut v12056: u32 = v12055 << 1 as u64;
    let mut v12057: u32 = v12056.wrapping_add(711357224u32);
    let mut v12058: u32 = v12057 & 1984763678u32;
    let mut v12059: u32 = v12055.wrapping_add(2421802275u32);
    let mut v12060: u32 = v12059.wrapping_sub(v12058);
    let mut v12061: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8864);
    let mut v12062: u32 = v12061 as u32;
    let mut v12063: u32 = (v12062 as u64 >> 16 as u64)
        as u32;
    let mut v12064: u32 = v12063 & 255u32;
    let mut v12065: u32 = v12064 ^ 104u32;
    let mut v12066: u32 = v12065 << 1 as u64;
    let mut v12067: u32 = v12066 & 54u32;
    let mut v12068: u32 = v12065.wrapping_add(62459675u32);
    let mut v12069: u32 = v12068.wrapping_sub(v12067);
    let mut v12070: u32 = v12069 ^ 293080891u32;
    let mut v12071: u32 = v12070 << 1 as u64;
    let mut v12072: u32 = v12071 & 612452396u32;
    let mut v12073: u32 = v12070.wrapping_add(1987093526u32);
    let mut v12074: u32 = v12073.wrapping_sub(v12072);
    let mut v12075: u32 = v12039.wrapping_add(1573655298u32);
    let mut v12076: u32 = v12075.wrapping_sub(v12042);
    let mut v12077: u32 = v12076 ^ 2998958411u32;
    let mut v12078: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12077 as u64
    } else {
        (v12077 as u64)
            << (8 as u64 & 31 as u64)
            | v12077 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12079: u32 = v12064 ^ 226u32;
    let mut v12080: u32 = v12079 << 1 as u64;
    let mut v12081: u32 = v12080 & 404u32;
    let mut v12082: u32 = v12079.wrapping_add(32970442u32);
    let mut v12083: u32 = v12082.wrapping_sub(v12081);
    let mut v12084: u32 = v12023 ^ 117328410u32;
    let mut v12085: u32 = v12084 << 1 as u64;
    let mut v12086: u32 = v12085 & 1658u32;
    let mut v12087: u32 = v12084.wrapping_add(31687485u32);
    let mut v12088: u32 = v12087.wrapping_sub(v12086);
    let mut v12089: u32 = v12088 ^ 233014199u32;
    let mut v12090: u64 = v12089 as u64;
    let mut v12091: u64 = v12090 << 2 as u64;
    let mut v12092: u64 = v12091.wrapping_add(v11747);
    let mut v12093: u64 = temari_payload_read_sized::<4>(ctx, v12092);
    let mut v12094: u32 = v12093 as u32;
    let mut v12095: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8874);
    let mut v12096: u32 = v12095 as u32;
    let mut v12097: u32 = v12096 ^ 114u32;
    let mut v12098: u32 = v12097 << 1 as u64;
    let mut v12099: u32 = v12098 & 104u32;
    let mut v12100: u32 = v12097.wrapping_add(1921698356u32);
    let mut v12101: u32 = v12100.wrapping_sub(v12099);
    let mut v12102: u32 = v12101 ^ 866830932u32;
    let mut v12103: u32 = v12102 << 1 as u64;
    let mut v12104: u32 = v12103 & 2181038706u32;
    let mut v12105: u32 = v12102.wrapping_sub(v12104);
    let mut v12106: u32 = v12105.wrapping_add(1224868153u32);
    let mut v12107: u32 = v12096 ^ 251u32;
    let mut v12108: u32 = v12107 << 1 as u64;
    let mut v12109: u32 = v12108 & 146u32;
    let mut v12110: u32 = v12107.wrapping_add(2002385737u32);
    let mut v12111: u32 = v12110.wrapping_sub(v12109);
    let mut v12112: u32 = v12111 ^ 3024208488u32;
    let mut v12113: u32 = v12112 << 1 as u64;
    let mut v12114: u32 = v12113 & 33583980u32;
    let mut v12115: u32 = v12112.wrapping_add(2164357558u32);
    let mut v12116: u32 = v12115.wrapping_sub(v12114);
    let mut v12117: u32 = v12106 << 1 as u64;
    let mut v12118: u32 = v12117 ^ 272892842u32;
    let mut v12119: u32 = v12118 << 1 as u64;
    let mut v12120: u32 = v12119 & 188u32;
    let mut v12121: u32 = v12118.wrapping_sub(v12120);
    let mut v12122: u32 = v12121.wrapping_add(95u32);
    let mut v12123: u32 = v12106 ^ 136446421u32;
    let mut v12124: u32 = v12123.wrapping_add(969899711u32);
    let mut v12125: u32 = v12124 ^ 4275302191u32;
    let mut v12126: u32 = v12124 << 1 as u64;
    let mut v12127: u32 = v12126 & 4255637086u32;
    let mut v12128: u32 = v12127.wrapping_add(v12125);
    let mut v12129: u32 = v12122 & 382u32;
    let mut v12130: u32 = v12129 ^ 4195390491u32;
    let mut v12131: u32 = v12128.wrapping_add(v12130);
    let mut v12132: u32 = v12121 << 1 as u64;
    let mut v12133: u32 = v12132.wrapping_add(190u32);
    let mut v12134: u32 = v12133 & 628u32;
    let mut v12135: u32 = v12134 ^ 4294967243u32;
    let mut v12136: u32 = v12131.wrapping_add(v12135);
    let mut v12137: u32 = v12136 << 1 as u64;
    let mut v12138: u32 = v12137.wrapping_add(238483738u32);
    let mut v12139: u32 = v12138 & 3426090878u32;
    let mut v12140: u32 = v12116 ^ 1108951076u32;
    let mut v12141: u64 = v12140 as u64;
    let mut v12142: u32 = v12136.wrapping_add(1832287308u32);
    let mut v12143: u32 = v12142.wrapping_sub(v12139);
    let mut v12144: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v12145: u64 = v12144
        .wrapping_add(18446744073675450582 as u64);
    let mut v12146: u64 = v12141 << 2 as u64;
    let mut v12147: u64 = v12146.wrapping_add(v12145);
    let mut v12148: u64 = temari_payload_read_sized::<4>(ctx, v12147);
    let mut v12149: u32 = v12148 as u32;
    let mut v12150: u32 = v12083 ^ 47648330u32;
    let mut v12151: u32 = v12150 << 1 as u64;
    let mut v12152: u32 = v12151 & 100672690u32;
    let mut v12153: u32 = v12060 ^ v12094;
    let mut v12154: u32 = v12153 ^ v12054;
    let mut v12155: u32 = v12154 ^ 2856617541u32;
    let mut v12156: u32 = (if 25 as u64
        & 31 as u64 == 0 as u64
    {
        v12155 as u64
    } else {
        (v12155 as u64)
            << (25 as u64 & 31 as u64)
            | v12155 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        25 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12157: u32 = v12156 ^ 1312798981u32;
    let mut v12158: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v12157 as u64
    } else {
        (v12157 as u64)
            << (31 as u64 & 31 as u64)
            | v12157 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12159: u32 = v12150.wrapping_add(127316569u32);
    let mut v12160: u32 = v12159.wrapping_sub(v12152);
    let mut v12161: u32 = v12143 ^ v12149;
    let mut v12162: u32 = v12161 ^ 2182402465u32;
    let mut v12163: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12162 as u64
    } else {
        (v12162 as u64)
            << (16 as u64 & 31 as u64)
            | v12162 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12164: u32 = v12160 ^ 79079991u32;
    let mut v12165: u64 = v12164 as u64;
    let mut v12166: u64 = v12165 << 2 as u64;
    let mut v12167: u64 = v12166.wrapping_add(v12145);
    let mut v12168: u64 = temari_payload_read_sized::<4>(ctx, v12167);
    let mut v12169: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5727);
    let mut v12170: u64 = v12169 ^ v12168;
    let mut v12171: u32 = v12170 as u32;
    let mut v12172: u32 = v12078 ^ v12171;
    let mut v12173: u32 = v12172 ^ v12074;
    let mut v12174: u32 = v12173 ^ v12158;
    let mut v12175: u32 = v12174 ^ v12163;
    let mut v12176: u32 = v12175 ^ 3999907734u32;
    let mut v12177: u32 = if v12013 as i32 != 0 {
        v12010
    } else {
        v12176
    };
    let mut v12178: u64 = v12177 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8737, v12178);
    let mut v12180: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8556);
    let mut v12181: u32 = v12180 as u32;
    let mut v12182: u32 = v12181 ^ 253u32;
    let mut v12183: u32 = v12182 << 1 as u64;
    let mut v12184: u32 = v12183 & 36u32;
    let mut v12185: u32 = v12182.wrapping_add(4876306u32);
    let mut v12186: u32 = v12185.wrapping_sub(v12184);
    let mut v12187: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8582);
    let mut v12188: u32 = v12187 as u32;
    let mut v12189: u32 = v12188 ^ 45u32;
    let mut v12190: u32 = v12189 << 1 as u64;
    let mut v12191: u32 = v12190 & 4294967174u32;
    let mut v12192: u32 = v12189.wrapping_add(163512259u32);
    let mut v12193: u32 = v12192.wrapping_sub(v12191);
    let mut v12194: u32 = v12193 ^ 301907854u32;
    let mut v12195: u32 = v12194 << 1 as u64;
    let mut v12196: u32 = v12195 & 545620956u32;
    let mut v12197: u32 = v12194.wrapping_sub(v12196);
    let mut v12198: u32 = v12197.wrapping_add(1433584110u32);
    let mut v12199: u32 = v12198 ^ 1295155548u32;
    let mut v12200: u32 = v12199 << 1 as u64;
    let mut v12201: u32 = v12200.wrapping_add(2858840872u32);
    let mut v12202: u32 = v12201 & 3333027574u32;
    let mut v12203: u32 = v12199.wrapping_add(3095934223u32);
    let mut v12204: u32 = v12203.wrapping_sub(v12202);
    let mut v12205: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8630);
    let mut v12206: u32 = v12205 as u32;
    let mut v12207: u32 = v12206 ^ 224u32;
    let mut v12208: u32 = v12207 << 1 as u64;
    let mut v12209: u32 = v12208 & 94u32;
    let mut v12210: u32 = v12207.wrapping_add(531152687u32);
    let mut v12211: u32 = v12210.wrapping_sub(v12209);
    let mut v12212: u32 = v12211 ^ 48771879u32;
    let mut v12213: u32 = v12212 << 1 as u64;
    let mut v12214: u32 = v12213 & 704757420u32;
    let mut v12215: u32 = v12212.wrapping_add(389472086u32);
    let mut v12216: u32 = v12215.wrapping_sub(v12214);
    let mut v12217: u32 = v12216 ^ 175526884u32;
    let mut v12218: u64 = v12217 as u64;
    let mut v12219: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8664);
    let mut v12220: u64 = v12218 << 2 as u64;
    let mut v12221: u64 = v12220.wrapping_add(v12145);
    let mut v12222: u64 = temari_payload_read_sized::<4>(ctx, v12221);
    let mut v12223: u64 = v12222 ^ v12219;
    let mut v12224: u32 = v12223 as u32;
    let mut v12225: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8607);
    let mut v12226: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v12227: u64 = v12226
        .wrapping_add(18446744072068163553 as u64);
    let mut v12228: u64 = v12225 << 2 as u64;
    let mut v12229: u64 = v12228
        & (17179869180 as u64);
    let mut v12230: u64 = v12229 ^ (632 as u64);
    let mut v12231: u64 = v12227.wrapping_add(v12230);
    let mut v12232: u64 = temari_payload_read_sized::<4>(ctx, v12231);
    let mut v12233: u64 = v12232 << 1 as u64;
    let mut v12234: u64 = v12233
        .wrapping_add(1184525914 as u64);
    let mut v12235: u64 = v12234
        & (2502053336 as u64);
    let mut v12236: u64 = v12232.wrapping_sub(v12235);
    let mut v12237: u32 = v12236 as u32;
    let mut v12238: u32 = v12237.wrapping_add(3990773273u32);
    let mut v12239: u32 = v12181 ^ 208u32;
    let mut v12240: u32 = v12239 << 1 as u64;
    let mut v12241: u32 = v12240 & 270u32;
    let mut v12242: u32 = v12239.wrapping_add(427868807u32);
    let mut v12243: u32 = v12242.wrapping_sub(v12241);
    let mut v12244: u32 = v12243 ^ 160787203u32;
    let mut v12245: u32 = v12244 << 1 as u64;
    let mut v12246: u32 = v12245 & 539493070u32;
    let mut v12247: u32 = v12244.wrapping_add(2101085543u32);
    let mut v12248: u32 = v12247.wrapping_sub(v12246);
    let mut v12249: u32 = v12186 ^ 98098u32;
    let mut v12250: u32 = v12249 << 1 as u64;
    let mut v12251: u32 = v12250 & 1447394u32;
    let mut v12252: u32 = v12249.wrapping_sub(v12251);
    let mut v12253: u32 = v12252.wrapping_add(504359665u32);
    let mut v12254: u32 = v12253 ^ 507837719u32;
    let mut v12255: u32 = v12254 << 1 as u64;
    let mut v12256: u32 = v12255.wrapping_add(711357224u32);
    let mut v12257: u32 = v12256 & 1743109688u32;
    let mut v12258: u32 = v12254.wrapping_add(2300975280u32);
    let mut v12259: u32 = v12258.wrapping_sub(v12257);
    let mut v12260: u32 = v12248 ^ 1831447621u32;
    let mut v12261: u64 = v12260 as u64;
    let mut v12262: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v12263: u64 = v12262
        .wrapping_add(18446744071780628166 as u64);
    let mut v12264: u64 = v12261 << 2 as u64;
    let mut v12265: u64 = v12264.wrapping_add(v12263);
    let mut v12266: u64 = temari_payload_read_sized::<4>(ctx, v12265);
    let mut v12267: u32 = v12266 as u32;
    let mut v12268: u32 = v12238 ^ 3242622958u32;
    let mut v12269: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12268 as u64
    } else {
        (v12268 as u64)
            << (8 as u64 & 31 as u64)
            | v12268 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12270: u32 = v12224 ^ 2179916859u32;
    let mut v12271: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12270 as u64
    } else {
        (v12270 as u64)
            << (16 as u64 & 31 as u64)
            | v12270 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12272: u32 = v12259 ^ v12267;
    let mut v12273: u32 = v12272 ^ v12253;
    let mut v12274: u32 = v12273 ^ 3998809805u32;
    let mut v12275: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12274 as u64
    } else {
        (v12274 as u64)
            << (24 as u64 & 31 as u64)
            | v12274 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12276: u32 = v12198 ^ 1295155473u32;
    let mut v12277: u64 = v12276 as u64;
    let mut v12278: u64 = v12277 << 2 as u64;
    let mut v12279: u64 = v12278.wrapping_add(v12263);
    let mut v12280: u64 = temari_payload_read_sized::<4>(ctx, v12279);
    let mut v12281: u64 = v12280 ^ v12169;
    let mut v12282: u32 = v12281 as u32;
    let mut v12283: u32 = v12271 ^ v12282;
    let mut v12284: u32 = v12283 ^ v12269;
    let mut v12285: u32 = v12284 ^ v12204;
    let mut v12286: u32 = v12285 ^ v12275;
    let mut v12287: u32 = v12286 ^ v12198;
    let mut v12288: u32 = v12287 ^ 2583035018u32;
    let mut v12289: u32 = if v12013 as i32 != 0 {
        v12176
    } else {
        v12288
    };
    let mut v12290: u64 = v12289 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6469, v12290);
    let mut v12292: u32 = if v12013 as i32 != 0 {
        v12288
    } else {
        v12003
    };
    let mut v12293: u64 = v12292 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5729, v12293);
    let mut v12295: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6709);
    let mut v12296: u64 = v12295
        & (4294967295 as u64);
    let mut v12297: u32 = v12295 as u32;
    let mut v12298: u32 = (v12297 as u64 >> 8 as u64)
        as u32;
    let mut v12299: u32 = v12298 & 255u32;
    let mut v12300: u32 = v12299 ^ 62u32;
    let mut v12301: u32 = v12297 & 255u32;
    temari_payload_write_sized::<4>(ctx, (*s).v923, v12296);
    let mut v12303: u32 = (v12297 as u64 >> 7 as u64)
        as u32;
    let mut v12304: u32 = v12303 & 258u32;
    let mut v12305: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5633);
    let mut v12306: u32 = v12305 as u32;
    let mut v12307: u32 = v12306 ^ 86u32;
    let mut v12308: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5598);
    let mut v12309: u32 = v12308 as u32;
    let mut v12310: u32 = v12309 << 1 as u64;
    let mut v12311: u32 = (v12309 as u64 >> 15 as u64)
        as u32;
    let mut v12312: u32 = v12311 & 338u32;
    let mut v12313: u32 = v12300.wrapping_sub(v12304);
    let mut v12314: u32 = v12313.wrapping_add(273438849u32);
    let mut v12315: u32 = v12314 ^ 139217972u32;
    let mut v12316: u32 = v12315 << 1 as u64;
    let mut v12317: u32 = v12316 & 268439746u32;
    let mut v12318: u32 = v12315.wrapping_add(1253591137u32);
    let mut v12319: u32 = v12318.wrapping_sub(v12317);
    let mut v12320: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5600);
    let mut v12321: u32 = v12320 as u32;
    let mut v12322: u32 = v12321 ^ 171u32;
    let mut v12323: u32 = v12322 << 1 as u64;
    let mut v12324: u32 = v12323 & 302u32;
    let mut v12325: u32 = v12322.wrapping_add(616532375u32);
    let mut v12326: u32 = v12325.wrapping_sub(v12324);
    let mut v12327: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5647);
    let mut v12328: u32 = v12327 as u32;
    let mut v12329: u32 = v12328 ^ 222u32;
    let mut v12330: u32 = v12329 << 1 as u64;
    let mut v12331: u32 = v12330 & 246u32;
    let mut v12332: u32 = v12329.wrapping_add(604903291u32);
    let mut v12333: u32 = v12332.wrapping_sub(v12331);
    let mut v12334: u32 = v12333 ^ 2155747003u32;
    let mut v12335: u32 = v12334 << 1 as u64;
    let mut v12336: u32 = v12335 & 6296674u32;
    let mut v12337: u32 = v12334.wrapping_add(2444905009u32);
    let mut v12338: u32 = v12337.wrapping_sub(v12336);
    let mut v12339: u32 = v12301 ^ 149u32;
    let mut v12340: u32 = v12339 << 1 as u64;
    let mut v12341: u32 = v12340 & 126u32;
    let mut v12342: u32 = v12339.wrapping_add(1956067647u32);
    let mut v12343: u32 = v12342.wrapping_sub(v12341);
    let mut v12344: u32 = v12343 ^ 824671499u32;
    let mut v12345: u32 = v12344 << 1 as u64;
    let mut v12346: u32 = v12345 & 174066318u32;
    let mut v12347: u32 = v12344.wrapping_add(360219975u32);
    let mut v12348: u32 = v12347.wrapping_sub(v12346);
    let mut v12349: u32 = v12301 ^ 191u32;
    let mut v12350: u32 = v12349 << 1 as u64;
    let mut v12351: u32 = v12350 & 444u32;
    let mut v12352: u32 = v12349.wrapping_add(2803863006u32);
    let mut v12353: u32 = v12352.wrapping_sub(v12351);
    let mut v12354: u32 = v12353 ^ 124881212u32;
    let mut v12355: u32 = v12354 << 1 as u64;
    let mut v12356: u32 = v12355 & 1078198488u32;
    let mut v12357: u32 = v12354.wrapping_add(3862098028u32);
    let mut v12358: u32 = v12357.wrapping_sub(v12356);
    let mut v12359: u32 = v12358 ^ 1180497089u32;
    let mut v12360: u64 = v12359 as u64;
    let mut v12361: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v12362: u64 = v12361
        .wrapping_add(18446744073675450582 as u64);
    let mut v12363: u64 = v12360 << 2 as u64;
    let mut v12364: u64 = v12363.wrapping_add(v12362);
    let mut v12365: u64 = temari_payload_read_sized::<4>(ctx, v12364);
    let mut v12366: u32 = v12365 as u32;
    let mut v12367: u64 = v12296 >> 24 as u64;
    let mut v12368: u32 = v12367 as u32;
    let mut v12369: u32 = v12368 ^ 189u32;
    let mut v12370: u32 = v12369.wrapping_add(2175613183u32);
    let mut v12371: u32 = v12370 ^ 1140848511u32;
    let mut v12372: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v12373: u64 = v12372
        .wrapping_add(18446744072019234897 as u64);
    let mut v12374: u64 = v12367 << 2 as u64;
    let mut v12375: u64 = v12374 ^ (908 as u64);
    let mut v12376: u64 = v12373.wrapping_add(v12375);
    let mut v12377: u64 = temari_payload_read_sized::<4>(ctx, v12376);
    let mut v12378: u32 = v12377 as u32;
    let mut v12379: u32 = v12370 << 1 as u64;
    let mut v12380: u32 = v12379 & 56255230u32;
    let mut v12381: u32 = v12380.wrapping_add(v12371);
    let mut v12382: u32 = v12381.wrapping_add(v12378);
    let mut v12383: u32 = v12382 << 1 as u64;
    let mut v12384: u32 = v12383.wrapping_add(535111440u32);
    let mut v12385: u32 = v12384 & 441215452u32;
    let mut v12386: u32 = v12319 ^ 1387813902u32;
    let mut v12387: u64 = v12386 as u64;
    let mut v12388: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v12389: u64 = v12388
        .wrapping_add(18446744072068163553 as u64);
    let mut v12390: u64 = v12387 << 2 as u64;
    let mut v12391: u64 = v12389.wrapping_add(v12390);
    let mut v12392: u64 = temari_payload_read_sized::<4>(ctx, v12391);
    let mut v12393: u64 = v12392 << 1 as u64;
    let mut v12394: u64 = v12393
        .wrapping_add(1184525914 as u64);
    let mut v12395: u64 = v12394
        & (1573518288 as u64);
    let mut v12396: u64 = v12392.wrapping_sub(v12395);
    let mut v12397: u32 = v12396 as u32;
    let mut v12398: u32 = v12397.wrapping_add(3526505749u32);
    let mut v12399: u64 = temari_payload_read_sized::<4>(ctx, (*s).v923);
    let mut v12400: u32 = v12399 as u32;
    let mut v12401: u32 = (v12400 as u64 >> 16 as u64)
        as u32;
    let mut v12402: u32 = v12401 & 255u32;
    let mut v12403: u32 = v12402 ^ 237u32;
    let mut v12404: u32 = v12403 << 1 as u64;
    let mut v12405: u32 = v12404 & 80u32;
    let mut v12406: u32 = v12403.wrapping_add(1885304104u32);
    let mut v12407: u32 = v12406.wrapping_sub(v12405);
    let mut v12408: u32 = v12407 ^ 676166844u32;
    let mut v12409: u32 = v12408 << 1 as u64;
    let mut v12410: u32 = v12409 & 538971218u32;
    let mut v12411: u32 = v12408.wrapping_add(865142313u32);
    let mut v12412: u32 = v12411.wrapping_sub(v12410);
    let mut v12413: u32 = v12348 ^ v12366;
    let mut v12414: u32 = v12413 ^ 2663480472u32;
    let mut v12415: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12414 as u64
    } else {
        (v12414 as u64)
            << (16 as u64 & 31 as u64)
            | v12414 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12416: u32 = v12382.wrapping_add(1293469814u32);
    let mut v12417: u32 = v12416.wrapping_sub(v12385);
    let mut v12418: u32 = v12417 ^ 1767783479u32;
    let mut v12419: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12418 as u64
    } else {
        (v12418 as u64)
            << (8 as u64 & 31 as u64)
            | v12418 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12420: u32 = v12402 ^ 92u32;
    let mut v12421: u32 = v12420 << 1 as u64;
    let mut v12422: u32 = v12421 & 450u32;
    let mut v12423: u32 = v12420.wrapping_add(39409121u32);
    let mut v12424: u32 = v12423.wrapping_sub(v12422);
    let mut v12425: u32 = v12424 ^ 156258497u32;
    let mut v12426: u32 = v12425 << 1 as u64;
    let mut v12427: u32 = v12426 & 1051898u32;
    let mut v12428: u32 = v12425.wrapping_add(1884825213u32);
    let mut v12429: u32 = v12428.wrapping_sub(v12427);
    let mut v12430: u32 = v12398 ^ 1955633491u32;
    let mut v12431: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12430 as u64
    } else {
        (v12430 as u64)
            << (24 as u64 & 31 as u64)
            | v12430 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12432: u32 = v12429 ^ 2068915125u32;
    let mut v12433: u64 = v12432 as u64;
    let mut v12434: u64 = v12433 << 2 as u64;
    let mut v12435: u64 = v12434.wrapping_add(v12362);
    let mut v12436: u64 = temari_payload_read_sized::<4>(ctx, v12435);
    let mut v12437: u32 = v12436 as u32;
    let mut v12438: u32 = v12415 ^ v12437;
    let mut v12439: u32 = v12438 ^ v12419;
    let mut v12440: u32 = v12439 ^ v12431;
    let mut v12441: u32 = v12440 ^ v12412;
    let mut v12442: u64 = v12441 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8664, v12442);
    let mut v12444: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5673);
    let mut v12445: u32 = v12444 as u32;
    let mut v12446: u32 = v12445 ^ 9u32;
    let mut v12447: u32 = v12446.wrapping_add(2175613183u32);
    let mut v12448: u32 = v12447 ^ 4026531058u32;
    let mut v12449: u32 = v12447 << 1 as u64;
    let mut v12450: u32 = v12449 & 56259044u32;
    let mut v12451: u64 = v12444 << 2 as u64;
    let mut v12452: u64 = v12451
        & (17179869180 as u64);
    let mut v12453: u64 = v12452 ^ (348 as u64);
    let mut v12454: u64 = v12453.wrapping_add(v12373);
    let mut v12455: u64 = temari_payload_read_sized::<4>(ctx, v12454);
    let mut v12456: u32 = v12455 as u32;
    let mut v12457: u32 = v12448.wrapping_add(v12456);
    let mut v12458: u32 = v12457.wrapping_add(v12450);
    let mut v12459: u32 = v12458 << 1 as u64;
    let mut v12460: u32 = v12459.wrapping_add(669326378u32);
    let mut v12461: u32 = v12460 & 1578452912u32;
    let mut v12462: u32 = v12326 ^ 79004951u32;
    let mut v12463: u32 = v12462 << 1 as u64;
    let mut v12464: u32 = v12463 & 6760u32;
    let mut v12465: u32 = v12462.wrapping_sub(v12464);
    let mut v12466: u32 = v12465.wrapping_add(28429620u32);
    let mut v12467: u32 = v12328 ^ 16u32;
    let mut v12468: u32 = v12310 & 278u32;
    let mut v12469: u32 = v12467.wrapping_sub(v12468);
    let mut v12470: u32 = v12469.wrapping_add(370968459u32);
    let mut v12471: u32 = v12470 ^ 114656907u32;
    let mut v12472: u32 = v12471 << 1 as u64;
    let mut v12473: u32 = v12472 & 8506790u32;
    let mut v12474: u32 = v12471.wrapping_add(172025555u32);
    let mut v12475: u32 = v12474.wrapping_sub(v12473);
    let mut v12476: u32 = v12475 ^ 445245269u32;
    let mut v12477: u64 = v12476 as u64;
    let mut v12478: u64 = v12477 << 2 as u64;
    let mut v12479: u64 = v12478.wrapping_add(v12362);
    let mut v12480: u64 = temari_payload_read_sized::<4>(ctx, v12479);
    let mut v12481: u32 = v12480 as u32;
    let mut v12482: u32 = v12458.wrapping_add(3271373293u32);
    let mut v12483: u32 = v12482.wrapping_sub(v12461);
    let mut v12484: u32 = v12483 ^ 3245233118u32;
    let mut v12485: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12484 as u64
    } else {
        (v12484 as u64)
            << (8 as u64 & 31 as u64)
            | v12484 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12486: u32 = v12338 ^ v12481;
    let mut v12487: u32 = v12486 ^ 2304021063u32;
    let mut v12488: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12487 as u64
    } else {
        (v12487 as u64)
            << (16 as u64 & 31 as u64)
            | v12487 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12489: u32 = v12466 ^ 565952890u32;
    let mut v12490: u32 = v12489.wrapping_add(2175613183u32);
    let mut v12491: u32 = v12490 ^ 3015407605u32;
    let mut v12492: u32 = v12490 << 1 as u64;
    let mut v12493: u32 = v12492 & 1735847914u32;
    let mut v12494: u32 = v12493.wrapping_add(v12491);
    let mut v12495: u32 = v12466 ^ 565952804u32;
    let mut v12496: u64 = v12495 as u64;
    let mut v12497: u64 = v12496 << 2 as u64;
    let mut v12498: u64 = v12497.wrapping_add(v12373);
    let mut v12499: u64 = temari_payload_read_sized::<4>(ctx, v12498);
    let mut v12500: u32 = v12499 as u32;
    let mut v12501: u32 = v12494.wrapping_add(v12500);
    let mut v12502: u32 = v12501 << 1 as u64;
    let mut v12503: u32 = v12502.wrapping_add(2691573284u32);
    let mut v12504: u32 = v12503 & 2547413886u32;
    let mut v12505: u32 = v12306 ^ 194u32;
    let mut v12506: u32 = v12505 << 1 as u64;
    let mut v12507: u32 = v12506 & 116u32;
    let mut v12508: u32 = v12505.wrapping_add(82318394u32);
    let mut v12509: u32 = v12508.wrapping_sub(v12507);
    let mut v12510: u32 = v12509 ^ 12096522u32;
    let mut v12511: u32 = v12510 << 1 as u64;
    let mut v12512: u32 = v12511 & 10555112u32;
    let mut v12513: u32 = v12510.wrapping_add(1809174388u32);
    let mut v12514: u32 = v12513.wrapping_sub(v12512);
    let mut v12515: u32 = v12307.wrapping_add(118389929u32);
    let mut v12516: u32 = v12515.wrapping_sub(v12312);
    let mut v12517: u32 = v12516 ^ 189693576u32;
    let mut v12518: u32 = v12517 << 1 as u64;
    let mut v12519: u32 = v12518 & 268436426u32;
    let mut v12520: u32 = v12517.wrapping_add(405144037u32);
    let mut v12521: u32 = v12520.wrapping_sub(v12519);
    let mut v12522: u32 = v12521 ^ 342230003u32;
    let mut v12523: u32 = v12522.wrapping_add(2175613183u32);
    let mut v12524: u32 = v12523 ^ 2109304767u32;
    let mut v12525: u32 = v12523 << 1 as u64;
    let mut v12526: u32 = v12525 & 4218609534u32;
    let mut v12527: u32 = v12526.wrapping_add(v12524);
    let mut v12528: u32 = v12514 ^ 1871007673u32;
    let mut v12529: u64 = v12528 as u64;
    let mut v12530: u64 = v12529 << 2 as u64;
    let mut v12531: u64 = v12530.wrapping_add(v12373);
    let mut v12532: u64 = temari_payload_read_sized::<4>(ctx, v12531);
    let mut v12533: u32 = v12532 as u32;
    let mut v12534: u32 = v12527.wrapping_add(v12533);
    let mut v12535: u32 = v12534 << 1 as u64;
    let mut v12536: u32 = v12535.wrapping_add(208811664u32);
    let mut v12537: u32 = v12536 & 1780276512u32;
    let mut v12538: u32 = v12534.wrapping_add(994544088u32);
    let mut v12539: u32 = v12538.wrapping_sub(v12537);
    let mut v12540: u32 = v12501.wrapping_add(472009937u32);
    let mut v12541: u32 = v12540.wrapping_sub(v12504);
    let mut v12542: u32 = v12541 ^ 3591854543u32;
    let mut v12543: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12542 as u64
    } else {
        (v12542 as u64)
            << (24 as u64 & 31 as u64)
            | v12542 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12544: u32 = v12539 ^ v12488;
    let mut v12545: u32 = v12544 ^ v12543;
    let mut v12546: u32 = v12545 ^ v12485;
    let mut v12547: u64 = v12546 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5600, v12547);
    let mut v12549: u32 = v12441 ^ 2838233880u32;
    let mut v12550: u32 = v12549.wrapping_add(3610376490u32);
    let mut v12551: u32 = v12550 ^ 4191940205u32;
    let mut v12552: u32 = v12546 ^ 1900511037u32;
    let mut v12553: u32 = v12550 << 1 as u64;
    let mut v12554: u32 = v12553 & 4088913114u32;
    let mut v12555: u32 = v12554.wrapping_add(v12551);
    let mut v12556: u32 = v12555.wrapping_add(v12552);
    let mut v12557: u32 = v12556 << 1 as u64;
    let mut v12558: u32 = v12557.wrapping_add(206054182u32);
    let mut v12559: u32 = v12558 & 3872165424u32;
    let mut v12560: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7016);
    let mut v12561: u32 = v12560 as u32;
    let mut v12562: u32 = (v12561 as u64 >> 8 as u64)
        as u32;
    let mut v12563: u64 = v12562 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v8556, v12563);
    let mut v12565: u32 = v12556.wrapping_add(2039109803u32);
    let mut v12566: u32 = v12565.wrapping_sub(v12559);
    let mut v12567: u64 = v12566 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5647, v12567);
    let mut v12569: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6864);
    let mut v12570: u32 = v12569 as u32;
    let mut v12571: u32 = v12566 ^ v12570;
    let mut v12572: u64 = v12571 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v923, v12572);
    let mut v12574: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8835);
    let mut v12575: u64 = temari_payload_read_sized::<4>(ctx, (*s).v683);
    let mut v12576: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8542);
    let mut v12577: u32 = v12562 ^ 12753988u32;
    let mut v12578: u32 = v12577.wrapping_add(255u32);
    let mut v12579: u32 = v12578 ^ 191u32;
    let mut v12580: u32 = v12578 << 1 as u64;
    let mut v12581: u32 = v12580 & 126u32;
    let mut v12582: u32 = v12579.wrapping_add(65u32);
    let mut v12583: u32 = v12582.wrapping_add(v12581);
    let mut v12584: u32 = v12583 | v12577;
    let mut v12585: u8 = v12584 as u8;
    let mut v12586: u8 = v12585 << 1 as u64;
    let mut v12587: u8 = v12586 & 100u8;
    let mut v12588: u8 = ((v12587 as i32
        == v12585 as i32) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v12589: u64 = v12576 >> 24 as u64;
    let mut v12590: u64 = v12589 & (255 as u64);
    let mut v12591: u32 = v12590 as u32;
    let mut v12592: u64 = v12575 ^ (139 as u64);
    let mut v12593: u64 = v12574 ^ (154 as u64);
    let mut v12594: u64 = if v12588 as i32 != 0 {
        v12593
    } else {
        v12592
    };
    let mut v12595: u64 = v12594
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v683, v12595);
    let mut v12597: u32 = v12576 as u32;
    let mut v12598: u32 = (v12597 as u64 >> 8 as u64)
        as u32;
    let mut v12599: u32 = v12598 & 255u32;
    let mut v12600: u32 = v12599 ^ 705053659u32;
    let mut v12601: u32 = v12600 << 1 as u64;
    let mut v12602: u32 = v12601 & 336365474u32;
    let mut v12603: u32 = v12600.wrapping_add(709878737u32);
    (*s).v12604 = v12603.wrapping_sub(v12602);
    let mut v12605: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8409);
    (*s).v12606 = v12605 as u32;
    let mut v12607: u32 = ((*s).v12606 as u64
        >> 24 as u64) as u32;
    let mut v12608: u32 = ((*s).v12606 as u64
        >> 23 as u64) as u32;
    let mut v12609: u32 = v12608 & 166u32;
    (*s).v12610 = v12607.wrapping_sub(v12609);
    let mut v12611: u32 = v12591 ^ 243u32;
    let mut v12612: u32 = v12611.wrapping_add(2175613183u32);
    let mut v12613: u32 = v12612 ^ 1719582379u32;
    let mut v12614: u64 = v12590 << 2 as u64;
    let mut v12615: u64 = v12614 ^ (692 as u64);
    let mut v12616: u64 = v12615.wrapping_add(v12373);
    let mut v12617: u64 = temari_payload_read_sized::<4>(ctx, v12616);
    let mut v12618: u32 = v12617 as u32;
    let mut v12619: u32 = v12613.wrapping_add(v12618);
    let mut v12620: u32 = v12612 << 1 as u64;
    let mut v12621: u32 = v12620 & 5796182u32;
    let mut v12622: u32 = v12619.wrapping_add(v12621);
    let mut v12623: u32 = v12622 << 1 as u64;
    let mut v12624: u32 = v12623.wrapping_add(988256440u32);
    let mut v12625: u32 = v12624 & 1025760602u32;
    let mut v12626: u32 = (*s).v12606 ^ 3980448464u32;
    let mut v12627: u32 = v12626 & 2371719333u32;
    let mut v12628: u32 = v12626 << 1 as u64;
    let mut v12629: u32 = v12628 & 270671936u32;
    let mut v12630: u32 = v12627.wrapping_add(2853393192u32);
    let mut v12631: u32 = v12630.wrapping_sub(v12629);
    let mut v12632: u32 = v12626 & 2371719258u32;
    let mut v12633: u32 = v12632 ^ v12631;
    let mut v12634: u32 = v12633 ^ 659801000u32;
    let mut v12635: u32 = v12634 << 1 as u64;
    let mut v12636: u32 = v12635 & 332751774u32;
    let mut v12637: u32 = v12634.wrapping_add(2313861583u32);
    let mut v12638: u32 = v12637.wrapping_sub(v12636);
    let mut v12639: u32 = v12638 ^ 78260524u32;
    let mut v12640: u64 = v12639 as u64;
    let mut v12641: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    (*s).v12642 = v12641
        .wrapping_add(18446744072068163553 as u64);
    let mut v12643: u64 = v12640 << 2 as u64;
    let mut v12644: u64 = v12643.wrapping_add((*s).v12642);
    let mut v12645: u64 = temari_payload_read_sized::<4>(ctx, v12644);
    let mut v12646: u32 = v12645 as u32;
    let mut v12647: u32 = v12646 << 1 as u64;
    let mut v12648: u32 = v12647.wrapping_add(1184525914u32);
    let mut v12649: u32 = v12648 & 1969411052u32;
    let mut v12650: u32 = v12646.wrapping_add(3724452131u32);
    let mut v12651: u32 = v12650.wrapping_sub(v12649);
    let mut v12652: u32 = ((*s).v12606 as u64 >> 8 as u64)
        as u32;
    let mut v12653: u32 = ((*s).v12606 as u64 >> 7 as u64)
        as u32;
    let mut v12654: u32 = v12653 & 118u32;
    let mut v12655: u32 = (v12597 as u64 >> 16 as u64)
        as u32;
    let mut v12656: u32 = v12655 & 255u32;
    let mut v12657: u32 = v12656 ^ 212u32;
    let mut v12658: u32 = v12657 << 1 as u64;
    let mut v12659: u32 = v12658 & 426u32;
    let mut v12660: u32 = v12657.wrapping_add(343525845u32);
    let mut v12661: u32 = v12660.wrapping_sub(v12659);
    let mut v12662: u32 = v12661 ^ 75343890u32;
    let mut v12663: u32 = v12662 << 1 as u64;
    let mut v12664: u32 = v12663 & 581356u32;
    let mut v12665: u32 = v12662.wrapping_add(220491638u32);
    (*s).v12666 = v12665.wrapping_sub(v12664);
    let mut v12667: u32 = v12622.wrapping_add(1007008521u32);
    let mut v12668: u32 = v12667.wrapping_sub(v12625);
    let mut v12669: u32 = v12668 ^ 1369475077u32;
    (*s).v12670 = (if 8 as u64 & 31 as u64
        == 0 as u64
    {
        v12669 as u64
    } else {
        (v12669 as u64)
            << (8 as u64 & 31 as u64)
            | v12669 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12671: u32 = v12652.wrapping_add(187u32);
    let mut v12672: u32 = v12671.wrapping_sub(v12654);
    let mut v12673: u32 = v12672 & 255u32;
    let mut v12674: u32 = v12673 ^ 108u32;
    let mut v12675: u32 = v12674 << 1 as u64;
    let mut v12676: u32 = v12675 & 492u32;
    let mut v12677: u32 = v12674.wrapping_add(163472374u32);
    let mut v12678: u32 = v12677.wrapping_sub(v12676);
    let mut v12679: u32 = v12678 ^ 297181986u32;
    let mut v12680: u32 = v12679 << 1 as u64;
    let mut v12681: u32 = v12680 & 806390994u32;
    let mut v12682: u32 = v12679.wrapping_add(415123049u32);
    let mut v12683: u32 = v12682.wrapping_sub(v12681);
    let mut v12684: u32 = v12656 ^ 171u32;
    let mut v12685: u32 = v12684 << 1 as u64;
    let mut v12686: u32 = v12685 & 262u32;
    let mut v12687: u32 = v12684.wrapping_add(4189978499u32);
    let mut v12688: u32 = v12687.wrapping_sub(v12686);
    let mut v12689: u32 = v12688 ^ 976723715u32;
    let mut v12690: u32 = v12689 << 1 as u64;
    let mut v12691: u32 = v12690 & 645532u32;
    let mut v12692: u32 = v12689.wrapping_add(742714574u32);
    (*s).v12693 = v12692.wrapping_sub(v12691);
    let mut v12694: u32 = v12683 ^ 11961913u32;
    let mut v12695: u64 = v12694 as u64;
    let mut v12696: u64 = v12695 << 2 as u64;
    let mut v12697: u64 = v12696.wrapping_add((*s).v12642);
    let mut v12698: u64 = temari_payload_read_sized::<4>(ctx, v12697);
    let mut v12699: u64 = v12698 << 1 as u64;
    let mut v12700: u64 = v12699
        .wrapping_add(1184525914 as u64);
    let mut v12701: u64 = v12700
        & (1494676094 as u64);
    let mut v12702: u64 = v12698.wrapping_sub(v12701);
    let mut v12703: u32 = v12702 as u32;
    let mut v12704: u32 = v12703.wrapping_add(3487084652u32);
    let mut v12705: u32 = v12599 ^ 42u32;
    let mut v12706: u32 = v12705 << 1 as u64;
    let mut v12707: u32 = v12706 & 398u32;
    let mut v12708: u32 = v12705.wrapping_add(2194202311u32);
    let mut v12709: u32 = v12708.wrapping_sub(v12707);
    let mut v12710: u32 = v12709 ^ 1099471574u32;
    let mut v12711: u32 = v12710 << 1 as u64;
    let mut v12712: u32 = v12711 & 2181074166u32;
    let mut v12713: u32 = v12710.wrapping_sub(v12712);
    (*s).v12714 = v12713.wrapping_add(2039408251u32);
    let mut v12715: u32 = (*s).v12714 ^ 3134104115u32;
    let mut v12716: u32 = v12715 << 1 as u64;
    let mut v12717: u32 = v12716.wrapping_add(711357224u32);
    let mut v12718: u32 = v12717 & 1176488510u32;
    let mut v12719: u32 = v12715.wrapping_add(2017664691u32);
    (*s).v12720 = v12719.wrapping_sub(v12718);
    let mut v12721: u32 = v12651 ^ 350490910u32;
    let mut v12722: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12721 as u64
    } else {
        (v12721 as u64)
            << (16 as u64 & 31 as u64)
            | v12721 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12723: u32 = v12704 ^ 3217038422u32;
    let mut v12724: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12723 as u64
    } else {
        (v12723 as u64)
            << (24 as u64 & 31 as u64)
            | v12723 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v12725 = v12724 ^ v12722;
    let mut v12726: u32 = (*s).v12725 & 1338014091u32;
    let mut v12727: u32 = v12726 ^ 1145069699u32;
    let mut v12728: u32 = v12727 << 1 as u64;
    (*s).v12729 = v12728 & 411075090u32;
    (*s).v12730 = v12727.wrapping_add(476136217u32);
    return 9 as u32;
}

