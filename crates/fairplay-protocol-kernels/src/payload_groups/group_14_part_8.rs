#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_423036_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_423036_chunk_8(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_423036_state,
) -> u32 {
    let mut v11388: u32 = (*s).v11385 << 1 as u64;
    let mut v11389: u32 = v11388 & 2186037728u32;
    let mut v11390: u32 = (*s).v11387.wrapping_add(3513759224u32);
    let mut v11391: u32 = v11390.wrapping_sub(v11389);
    let mut v11392: u32 = (*s).v11386 ^ v11391;
    let mut v11393: u32 = v11392 ^ 1389991273u32;
    let mut v11394: u32 = v11393.wrapping_add(664347917u32);
    let mut v11395: u32 = v11393 << 1 as u64;
    let mut v11396: u32 = v11395 & 1328695834u32;
    let mut v11397: u32 = v11394.wrapping_sub(v11396);
    let mut v11398: u32 = (*s).v11384 & 262144u32;
    let mut v11399: u32 = v11398 << 1 as u64;
    let mut v11400: u32 = v11398 ^ 3623878207u32;
    let mut v11401: u32 = v11399.wrapping_add(v11400);
    let mut v11402: u32 = v11401.wrapping_add(1037994982u32);
    let mut v11403: u32 = v11401.wrapping_add(671089089u32);
    let mut v11404: u32 = (*s).v11343 ^ 1119092736u32;
    let mut v11405: u32 = v11403 & v11404;
    let mut v11406: u32 = v11405 << 1 as u64;
    let mut v11407: u32 = v11406 & 2004877312u32;
    let mut v11408: u8 = ((v11405 == v11407) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v11409: u32 = 3990784100u32.wrapping_sub(v11401);
    let mut v11410: u32 = if v11408 as i32 != 0 {
        v11402
    } else {
        v11409
    };
    let mut v11411: u32 = (*s).v11343 ^ 1119135209u32;
    let mut v11412: u32 = v11410.wrapping_add(v11411);
    let mut v11413: u32 = v11412 << 1 as u64;
    let mut v11414: u32 = v11413.wrapping_add(3561155510u32);
    let mut v11415: u32 = v11414 & 2765949322u32;
    let mut v11416: u32 = v11412.wrapping_add(1016068768u32);
    let mut v11417: u32 = v11416.wrapping_sub(v11415);
    let mut v11418: u32 = v11417 ^ v11397;
    let mut v11419: u64 = v11418 as u64;
    let mut v11420: u32 = v11418 ^ (*s).v11218;
    let mut v11421: u64 = v11420 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6439, v11419);
    (*s).v11423 = (*s)
        .v7
        .wrapping_add(18446744073709550176 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v11423, v11421);
    temari_payload_write_sized::<8>(ctx, (*s).v868, v11421);
    let mut v11426: u32 = v11420 & 255u32;
    let mut v11427: u64 = v11426 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5457, v11427);
    let mut v11429: u32 = (v11420 as u64 >> 8 as u64)
        as u32;
    let mut v11430: u32 = v11429 & 255u32;
    let mut v11431: u64 = v11430 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6493, v11431);
    let mut v11433: u32 = v11420 ^ 173747162u32;
    let mut v11434: u32 = v11433 ^ (*s).v11225;
    let mut v11435: u32 = v11434 & 255u32;
    let mut v11436: u64 = v11435 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5434, v11436);
    let mut v11438: u32 = (v11434 as u64 >> 16 as u64)
        as u32;
    let mut v11439: u32 = v11438 & 255u32;
    let mut v11440: u64 = v11439 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6454, v11440);
    let mut v11442: u32 = (v11434 as u64 >> 8 as u64)
        as u32;
    let mut v11443: u32 = v11442 & 255u32;
    let mut v11444: u64 = v11443 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5658, v11444);
    let mut v11446: u32 = v11443 ^ 222u32;
    let mut v11447: u32 = v11446 << 1 as u64;
    let mut v11448: u32 = v11447 & 360u32;
    let mut v11449: u32 = v11446.wrapping_add(1050554548u32);
    let mut v11450: u32 = v11449.wrapping_sub(v11448);
    let mut v11451: u32 = v11450 ^ 1586369008u32;
    let mut v11452: u32 = v11451 << 1 as u64;
    let mut v11453: u32 = v11452 & 3221225790u32;
    let mut v11454: u32 = v11451.wrapping_add(1669709983u32);
    let mut v11455: u32 = v11454.wrapping_sub(v11453);
    let mut v11456: u32 = v11455 ^ 60154199u32;
    let mut v11457: u64 = v11456 as u64;
    let mut v11458: u64 = v11457 << 2 as u64;
    let mut v11459: u64 = v11458.wrapping_add((*s).v11330);
    let mut v11460: u64 = temari_payload_read_sized::<4>(ctx, v11459);
    let mut v11461: u64 = v11460
        & (4278190080 as u64);
    let mut v11462: u32 = v11439 ^ 61u32;
    let mut v11463: u32 = v11462 << 1 as u64;
    let mut v11464: u32 = v11463 & 156u32;
    let mut v11465: u32 = v11462.wrapping_add(298683726u32);
    let mut v11466: u32 = v11465.wrapping_sub(v11464);
    let mut v11467: u32 = v11466 ^ 4324807u32;
    let mut v11468: u32 = v11467 << 1 as u64;
    let mut v11469: u32 = v11468 & 570486440u32;
    let mut v11470: u32 = v11467.wrapping_add(1027735380u32);
    let mut v11471: u32 = v11470.wrapping_sub(v11469);
    let mut v11472: u32 = v11435 ^ 178u32;
    let mut v11473: u32 = v11472 << 1 as u64;
    let mut v11474: u32 = v11473 & 220u32;
    let mut v11475: u32 = v11472.wrapping_add(314531438u32);
    let mut v11476: u32 = v11475.wrapping_sub(v11474);
    let mut v11477: u32 = v11476 ^ 48057158u32;
    let mut v11478: u32 = v11477 << 1 as u64;
    let mut v11479: u32 = v11478 & 4203730u32;
    let mut v11480: u32 = v11477.wrapping_add(783866473u32);
    let mut v11481: u32 = v11480.wrapping_sub(v11479);
    let mut v11482: u64 = v11460 << 32 as u64;
    let mut v11483: u64 = v11482 | v11461;
    let mut v11484: u64 = v11483 >> 24 as u64;
    let mut v11485: u32 = v11484 as u32;
    let mut v11486: u32 = v11481 ^ 1054527300u32;
    let mut v11487: u64 = v11486 as u64;
    let mut v11488: u64 = v11487 << 2 as u64;
    let mut v11489: u64 = v11488.wrapping_add((*s).v11316);
    let mut v11490: u64 = temari_payload_read_sized::<4>(ctx, v11489);
    let mut v11491: u32 = v11490 as u32;
    let mut v11492: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v11491 as u64
    } else {
        (v11491 as u64)
            << (18 as u64 & 31 as u64)
            | v11491 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11493: u32 = (v11492 as u64 >> 2 as u64)
        as u32;
    let mut v11494: u32 = (v11492 as u64 >> 1 as u64)
        as u32;
    let mut v11495: u32 = v11494 & 769183000u32;
    let mut v11496: u32 = v11493.wrapping_add(921462412u32);
    let mut v11497: u32 = v11496.wrapping_sub(v11495);
    let mut v11498: u32 = v11497 & 801342987u32;
    let mut v11499: u32 = v11498 ^ 235078155u32;
    let mut v11500: u32 = v11499 << 1 as u64;
    let mut v11501: u32 = v11500 & 1149304832u32;
    let mut v11502: u32 = v11499.wrapping_add(575179136u32);
    let mut v11503: u32 = v11502.wrapping_sub(v11501);
    let mut v11504: u32 = v11503 ^ 311134595u32;
    let mut v11505: u32 = v11504 << 1 as u64;
    let mut v11506: u32 = v11505 & 773455872u32;
    let mut v11507: u32 = v11504.wrapping_add(386738384u32);
    let mut v11508: u32 = v11507.wrapping_sub(v11506);
    let mut v11509: u32 = v11471 ^ 751669197u32;
    let mut v11510: u64 = v11509 as u64;
    let mut v11511: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    let mut v11512: u64 = v11511
        .wrapping_add(18446744072575991625 as u64);
    let mut v11513: u64 = v11510 << 2 as u64;
    let mut v11514: u64 = v11512.wrapping_add(v11513);
    let mut v11515: u64 = temari_payload_read_sized::<4>(ctx, v11514);
    let mut v11516: u32 = v11515 as u32;
    let mut v11517: u32 = v11516 ^ 2656530292u32;
    let mut v11518: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11517 as u64
    } else {
        (v11517 as u64)
            << (16 as u64 & 31 as u64)
            | v11517 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11519: u32 = (v11434 as u64 >> 24 as u64)
        as u32;
    let mut v11520: u64 = v11519 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6185, v11520);
    let mut v11522: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    let mut v11523: u64 = v11522
        .wrapping_add(18446744072914961278 as u64);
    let mut v11524: u32 = v11519 << 2 as u64;
    let mut v11525: u32 = v11524 ^ 772u32;
    let mut v11526: u64 = v11525 as u64;
    let mut v11527: u64 = v11523.wrapping_add(v11526);
    let mut v11528: u64 = temari_payload_read_sized::<4>(ctx, v11527);
    let mut v11529: u32 = v11528 as u32;
    let mut v11530: u32 = v11519 ^ v11529;
    let mut v11531: u32 = v11530 ^ 1419850008u32;
    let mut v11532: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v11531 as u64
    } else {
        (v11531 as u64)
            << (24 as u64 & 31 as u64)
            | v11531 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11533: u32 = v11518 ^ v11485;
    let mut v11534: u32 = v11533 ^ v11508;
    let mut v11535: u32 = v11534 ^ v11532;
    let mut v11536: u32 = v11535 ^ v11492;
    let mut v11537: u32 = v11536 ^ v11418;
    let mut v11538: u32 = v11537 ^ 3790434105u32;
    let mut v11539: u64 = v11538 as u64;
    let mut v11540: u32 = v11538 ^ v11433;
    let mut v11541: u64 = v11540 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6691, v11541);
    temari_payload_write_sized::<4>(ctx, (*s).v6553, v11539);
    temari_payload_write_sized::<8>(ctx, (*s).v5337, v11539);
    let mut v11545: u32 = v11538 & 255u32;
    let mut v11546: u64 = v11545 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6638, v11546);
    let mut v11548: u32 = (v11538 as u64 >> 8 as u64)
        as u32;
    let mut v11549: u32 = v11548 & 255u32;
    let mut v11550: u64 = v11549 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5314, v11550);
    let mut v11552: u32 = v11537 ^ 258863u32;
    let mut v11553: u64 = v11552 as u64;
    let mut v11554: u32 = v11537 ^ 3457679360u32;
    let mut v11555: u64 = v11554 as u64;
    let mut v11556: u64 = v11553 << 46 as u64;
    let mut v11557: u64 = v11555 << 14 as u64;
    let mut v11558: u64 = v11556 | v11557;
    let mut v11559: u64 = v11558 >> 32 as u64;
    let mut v11560: u32 = v11559 as u32;
    let mut v11561: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2114);
    let mut v11562: u32 = v11561 as u32;
    let mut v11563: u32 = v11433 ^ v11562;
    let mut v11564: u64 = v11563 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5691, v11564);
    let mut v11566: u32 = v11563 ^ 282639351u32;
    let mut v11567: u64 = v11566 as u64;
    (*s).v11568 = (*s)
        .v7
        .wrapping_add(18446744073709550568 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v11568, v11567);
    let mut v11570: u32 = v11540 ^ 2861806289u32;
    let mut v11571: u64 = v11570 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v799, v11571);
    let mut v11573: u32 = v11570 ^ v11566;
    let mut v11574: u64 = v11573 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v669, v11574);
    let mut v11576: u32 = v11573 ^ v11434;
    let mut v11577: u32 = (v11576 as u64 >> 8 as u64)
        as u32;
    let mut v11578: u32 = v11577 & 255u32;
    let mut v11579: u64 = v11578 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5603, v11579);
    let mut v11581: u32 = v11578 ^ 143u32;
    let mut v11582: u32 = v11581 << 1 as u64;
    let mut v11583: u32 = v11582 & 92u32;
    let mut v11584: u32 = v11581.wrapping_add(272941870u32);
    let mut v11585: u32 = v11584.wrapping_sub(v11583);
    let mut v11586: u32 = v11585 ^ 168132972u32;
    let mut v11587: u32 = v11586 << 1 as u64;
    let mut v11588: u32 = v11587 & 67157870u32;
    let mut v11589: u32 = v11586.wrapping_add(597745591u32);
    let mut v11590: u32 = v11589.wrapping_sub(v11588);
    let mut v11591: u32 = v11590 ^ 971087133u32;
    let mut v11592: u64 = v11591 as u64;
    let mut v11593: u64 = v11592 << 2 as u64;
    let mut v11594: u64 = v11593.wrapping_add((*s).v11316);
    let mut v11595: u64 = temari_payload_read_sized::<4>(ctx, v11594);
    let mut v11596: u32 = v11595 as u32;
    let mut v11597: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v11596 as u64
    } else {
        (v11596 as u64)
            << (18 as u64 & 31 as u64)
            | v11596 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11598: u32 = v11576 & 255u32;
    let mut v11599: u64 = v11598 as u64;
    (*s).v11600 = (*s)
        .v7
        .wrapping_add(18446744073709550872 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11600, v11599);
    let mut v11602: u32 = (v11597 as u64 >> 2 as u64)
        as u32;
    let mut v11603: u32 = (v11597 as u64 >> 1 as u64)
        as u32;
    let mut v11604: u32 = v11603 & 613672320u32;
    let mut v11605: u32 = v11602.wrapping_add(306836160u32);
    let mut v11606: u32 = v11605.wrapping_sub(v11604);
    let mut v11607: u32 = v11606 & 801342987u32;
    let mut v11608: u32 = v11607 ^ 562135051u32;
    let mut v11609: u32 = v11608 << 1 as u64;
    let mut v11610: u32 = v11609 & 8651792u32;
    let mut v11611: u32 = v11608.wrapping_add(6451992u32);
    let mut v11612: u32 = v11611.wrapping_sub(v11610);
    let mut v11613: u32 = v11612 ^ 19036954u32;
    let mut v11614: u32 = v11613 << 1 as u64;
    let mut v11615: u32 = v11614 & 1069416564u32;
    let mut v11616: u32 = v11613.wrapping_sub(v11615);
    let mut v11617: u32 = v11616.wrapping_add(534716474u32);
    let mut v11618: u32 = v11617 ^ v11597;
    let mut v11619: u32 = v11618 ^ 3265320396u32;
    let mut v11620: u32 = v11619.wrapping_add(v11597);
    let mut v11621: u32 = v11620 << 1 as u64;
    let mut v11622: u32 = v11621.wrapping_add(2u32);
    let mut v11623: u32 = v11622 & 1960045254u32;
    let mut v11624: u32 = v11617 ^ 3265320396u32;
    let mut v11625: u32 = v11624 << 1 as u64;
    let mut v11626: u32 = v11625.wrapping_add(2u32);
    let mut v11627: u32 = v11626 & 2387792844u32;
    let mut v11628: u32 = v11624.wrapping_add(1193896423u32);
    let mut v11629: u32 = v11628.wrapping_sub(v11627);
    let mut v11630: u32 = v11620.wrapping_add(980022628u32);
    let mut v11631: u32 = v11630.wrapping_sub(v11623);
    let mut v11632: u32 = v11629 ^ v11631;
    let mut v11633: u32 = v11632 ^ v11617;
    let mut v11634: u32 = v11633 ^ 1075820214u32;
    let mut v11635: u32 = v11634.wrapping_add(v11597);
    let mut v11636: u32 = v11635 << 1 as u64;
    let mut v11637: u32 = v11636 & 3030447778u32;
    let mut v11638: u32 = (v11576 as u64 >> 16 as u64)
        as u32;
    let mut v11639: u32 = v11638 & 255u32;
    let mut v11640: u64 = v11639 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6642, v11640);
    let mut v11642: u32 = v11639 ^ 71u32;
    let mut v11643: u32 = v11642 << 1 as u64;
    let mut v11644: u32 = v11643 & 258u32;
    let mut v11645: u32 = v11642.wrapping_add(1972958849u32);
    let mut v11646: u32 = v11645.wrapping_sub(v11644);
    let mut v11647: u32 = v11635.wrapping_add(1515223889u32);
    let mut v11648: u32 = v11647.wrapping_sub(v11637);
    let mut v11649: u32 = v11648 ^ 657736558u32;
    let mut v11650: u32 = (if 22 as u64
        & 31 as u64 == 0 as u64
    {
        v11649 as u64
    } else {
        (v11649 as u64)
            << (22 as u64 & 31 as u64)
            | v11649 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        22 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11651: u32 = v11646 ^ 898692259u32;
    let mut v11652: u32 = v11651 << 1 as u64;
    let mut v11653: u32 = v11652 & 44u32;
    let mut v11654: u32 = v11650 ^ v11560;
    let mut v11655: u32 = v11654 ^ 604196562u32;
    let mut v11656: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v11655 as u64
    } else {
        (v11655 as u64)
            << (18 as u64 & 31 as u64)
            | v11655 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11657: u32 = v11651.wrapping_add(90460182u32);
    let mut v11658: u32 = v11657.wrapping_sub(v11653);
    let mut v11659: u32 = v11656 ^ 32735u32;
    let mut v11660: u32 = v11656 << 1 as u64;
    let mut v11661: u32 = v11660 & 65470u32;
    let mut v11662: u32 = v11661.wrapping_add(v11659);
    let mut v11663: u32 = v11662 << 1 as u64;
    let mut v11664: u32 = v11663.wrapping_add(66u32);
    let mut v11665: u32 = v11664 & 65536u32;
    let mut v11666: u32 = v11665.wrapping_add(v11656);
    let mut v11667: u32 = v11658 ^ 1164726957u32;
    let mut v11668: u64 = v11667 as u64;
    let mut v11669: u64 = v11668 << 2 as u64;
    let mut v11670: u64 = v11669.wrapping_add((*s).v11316);
    let mut v11671: u64 = temari_payload_read_sized::<4>(ctx, v11670);
    let mut v11672: u32 = v11671 as u32;
    let mut v11673: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v11672 as u64
    } else {
        (v11672 as u64)
            << (18 as u64 & 31 as u64)
            | v11672 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11674: u32 = v11673 | 3205371950u32;
    let mut v11675: u32 = v11674 ^ 4285520821u32;
    let mut v11676: u32 = v11674 << 1 as u64;
    let mut v11677: u32 = v11676 & 4276074346u32;
    let mut v11678: u32 = v11673 ^ 1089595345u32;
    let mut v11679: u32 = v11678.wrapping_add(1u32);
    let mut v11680: u32 = v11679 ^ 531595223u32;
    let mut v11681: u32 = v11679 << 1 as u64;
    let mut v11682: u32 = v11681 & 1063190446u32;
    let mut v11683: u32 = v11675.wrapping_add(3772818548u32);
    let mut v11684: u32 = v11683.wrapping_add(v11677);
    let mut v11685: u32 = v11684.wrapping_add(v11680);
    let mut v11686: u32 = v11685.wrapping_add(v11682);
    let mut v11687: u32 = (v11686 as u64 >> 2 as u64)
        as u32;
    let mut v11688: u32 = (v11686 as u64 >> 1 as u64)
        as u32;
    let mut v11689: u32 = v11688 & 2007303588u32;
    let mut v11690: u32 = (v11576 as u64 >> 24 as u64)
        as u32;
    let mut v11691: u64 = v11690 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6657, v11691);
    let mut v11693: u32 = v11690 << 2 as u64;
    let mut v11694: u32 = v11693 ^ 564u32;
    let mut v11695: u64 = v11694 as u64;
    let mut v11696: u64 = (*s).v11316.wrapping_add(v11695);
    let mut v11697: u64 = temari_payload_read_sized::<4>(ctx, v11696);
    let mut v11698: u32 = v11697 as u32;
    let mut v11699: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v11698 as u64
    } else {
        (v11698 as u64)
            << (18 as u64 & 31 as u64)
            | v11698 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11700: u32 = v11699 & 16777216u32;
    let mut v11701: u32 = v11700.wrapping_mul(3u32);
    let mut v11702: u32 = v11701 ^ 33554432u32;
    let mut v11703: u32 = 1813397916u32.wrapping_sub(v11702);
    let mut v11704: u32 = v11699 ^ 2681840249u32;
    let mut v11705: u32 = v11704 & 1536963887u32;
    let mut v11706: u32 = v11704 << 1 as u64;
    let mut v11707: u32 = v11706 & 372254792u32;
    let mut v11708: u32 = v11705.wrapping_add(259692084u32);
    let mut v11709: u32 = v11708.wrapping_sub(v11707);
    let mut v11710: u32 = v11704 & 2774780624u32;
    let mut v11711: u32 = v11710 ^ v11709;
    let mut v11712: u32 = v11711 ^ 350402077u32;
    let mut v11713: u32 = v11712 << 1 as u64;
    let mut v11714: u32 = v11713 & 1267400952u32;
    let mut v11715: u32 = v11712.wrapping_add(2781184124u32);
    let mut v11716: u32 = v11715.wrapping_sub(v11714);
    let mut v11717: u32 = (v11699 as u64 >> 2 as u64)
        as u32;
    let mut v11718: u32 = (v11699 as u64 >> 1 as u64)
        as u32;
    let mut v11719: u32 = v11718 & 880544286u32;
    let mut v11720: u32 = v11717.wrapping_add(977143055u32);
    let mut v11721: u32 = v11720.wrapping_sub(v11719);
    let mut v11722: u32 = v11721 & 801342987u32;
    let mut v11723: u32 = v11722 ^ 662798344u32;
    let mut v11724: u32 = v11723 << 1 as u64;
    let mut v11725: u32 = v11724 & 260177936u32;
    let mut v11726: u32 = v11723.wrapping_add(132737484u32);
    let mut v11727: u32 = v11726.wrapping_sub(v11725);
    let mut v11728: u32 = v11727 ^ 49620428u32;
    let mut v11729: u32 = v11728 << 1 as u64;
    let mut v11730: u32 = v11729 & 3937703136u32;
    let mut v11731: u32 = v11728.wrapping_add(1968855664u32);
    let mut v11732: u32 = v11731.wrapping_sub(v11730);
    let mut v11733: u32 = v11687.wrapping_add(1003651794u32);
    let mut v11734: u32 = v11733.wrapping_sub(v11689);
    let mut v11735: u32 = v11598 ^ 104u32;
    let mut v11736: u32 = v11735 << 1 as u64;
    let mut v11737: u32 = v11736 & 94u32;
    let mut v11738: u32 = v11735.wrapping_add(3068207u32);
    let mut v11739: u32 = v11738.wrapping_sub(v11737);
    let mut v11740: u32 = v11739 ^ 951567u32;
    let mut v11741: u32 = v11740 << 1 as u64;
    let mut v11742: u32 = v11741 & 36522u32;
    let mut v11743: u32 = v11740.wrapping_add(704956245u32);
    let mut v11744: u32 = v11743.wrapping_sub(v11742);
    let mut v11745: u32 = v11673 ^ v11734;
    let mut v11746: u32 = v11745 ^ 1186380525u32;
    let mut v11747: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11746 as u64
    } else {
        (v11746 as u64)
            << (16 as u64 & 31 as u64)
            | v11746 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11748: u32 = v11744 ^ 707040182u32;
    let mut v11749: u64 = v11748 as u64;
    let mut v11750: u64 = v11749 << 2 as u64;
    let mut v11751: u64 = v11750.wrapping_add((*s).v11330);
    let mut v11752: u64 = temari_payload_read_sized::<4>(ctx, v11751);
    let mut v11753: u32 = v11752 as u32;
    let mut v11754: u32 = v11747 ^ v11753;
    let mut v11755: u32 = v11666 << 1 as u64;
    let mut v11756: u32 = v11755.wrapping_add(268369920u32);
    let mut v11757: u32 = v11756 & 156136960u32;
    let mut v11758: u32 = v11703 ^ v11716;
    let mut v11759: u32 = v11758 ^ v11732;
    let mut v11760: u32 = v11759 ^ 1244916220u32;
    let mut v11761: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v11760 as u64
    } else {
        (v11760 as u64)
            << (24 as u64 & 31 as u64)
            | v11760 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11762: u32 = v11754 ^ v11761;
    let mut v11763: u32 = v11666.wrapping_add(78035712u32);
    let mut v11764: u32 = v11763.wrapping_sub(v11757);
    let mut v11765: u32 = v11762 ^ v11764;
    let mut v11766: u64 = v11765 as u64;
    let mut v11767: u64 = temari_payload_read_sized::<4>(ctx, (*s).v799);
    let mut v11768: u32 = v11767 as u32;
    let mut v11769: u32 = v11765 ^ v11768;
    let mut v11770: u64 = v11769 as u64;
    (*s).v11771 = (*s)
        .v7
        .wrapping_add(18446744073709550784 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11771, v11766);
    temari_payload_write_sized::<4>(ctx, (*s).v799, v11770);
    let mut v11774: u32 = v11769 ^ 3394915554u32;
    let mut v11775: u32 = v11774 ^ v11434;
    let mut v11776: u32 = (v11775 as u64 >> 16 as u64)
        as u32;
    let mut v11777: u32 = v11776 & 255u32;
    let mut v11778: u64 = v11777 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6092, v11778);
    let mut v11780: u32 = v11777 ^ 70u32;
    let mut v11781: u32 = v11780 << 1 as u64;
    let mut v11782: u32 = v11781 & 102u32;
    let mut v11783: u32 = v11780.wrapping_add(722483u32);
    let mut v11784: u32 = v11783.wrapping_sub(v11782);
    let mut v11785: u32 = v11784 ^ 218659u32;
    let mut v11786: u32 = v11785 << 1 as u64;
    let mut v11787: u32 = v11786 & 1049308u32;
    let mut v11788: u32 = v11785.wrapping_add(1472922990u32);
    let mut v11789: u32 = v11788.wrapping_sub(v11787);
    let mut v11790: u32 = (v11775 as u64 >> 8 as u64)
        as u32;
    let mut v11791: u32 = v11790 & 255u32;
    let mut v11792: u64 = v11791 as u64;
    (*s).v11793 = (*s)
        .v7
        .wrapping_add(18446744073709550832 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11793, v11792);
    let mut v11795: u32 = v11791 ^ 94u32;
    let mut v11796: u32 = v11795 << 1 as u64;
    let mut v11797: u32 = v11796 & 154u32;
    let mut v11798: u32 = v11795.wrapping_add(412665165u32);
    let mut v11799: u32 = v11798.wrapping_sub(v11797);
    let mut v11800: u32 = v11775 & 255u32;
    let mut v11801: u64 = v11800 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6222, v11801);
    let mut v11803: u32 = v11800 ^ 41u32;
    let mut v11804: u32 = v11803 << 1 as u64;
    let mut v11805: u32 = v11804 & 286u32;
    let mut v11806: u32 = v11803.wrapping_add(245691023u32);
    let mut v11807: u32 = v11806.wrapping_sub(v11805);
    let mut v11808: u32 = v11807 ^ 111501839u32;
    let mut v11809: u32 = v11808 << 1 as u64;
    let mut v11810: u32 = v11809 & 9224u32;
    let mut v11811: u32 = v11808.wrapping_add(1890193924u32);
    let mut v11812: u32 = v11811.wrapping_sub(v11810);
    let mut v11813: u32 = v11799 ^ 176735565u32;
    let mut v11814: u32 = v11813 << 1 as u64;
    let mut v11815: u32 = v11814 & 69206330u32;
    let mut v11816: u32 = v11812 ^ 2024506045u32;
    let mut v11817: u64 = v11816 as u64;
    let mut v11818: u64 = v11817 << 2 as u64;
    let mut v11819: u64 = v11818.wrapping_add((*s).v11316);
    let mut v11820: u64 = temari_payload_read_sized::<4>(ctx, v11819);
    let mut v11821: u32 = v11820 as u32;
    let mut v11822: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v11821 as u64
    } else {
        (v11821 as u64)
            << (18 as u64 & 31 as u64)
            | v11821 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11823: u32 = v11813.wrapping_add(173275293u32);
    let mut v11824: u32 = v11823.wrapping_sub(v11815);
    let mut v11825: u32 = (v11822 as u64 >> 2 as u64)
        as u32;
    let mut v11826: u32 = (v11822 as u64 >> 1 as u64)
        as u32;
    let mut v11827: u32 = v11826 & 466482524u32;
    let mut v11828: u32 = v11825.wrapping_sub(v11827);
    let mut v11829: u32 = v11828.wrapping_add(1306983086u32);
    let mut v11830: u32 = v11829 & 801342987u32;
    let mut v11831: u32 = v11830 ^ 65544u32;
    let mut v11832: u32 = v11829 << 1 as u64;
    let mut v11833: u32 = v11832 & 1409286146u32;
    let mut v11834: u32 = v11831.wrapping_sub(v11833);
    let mut v11835: u32 = v11834.wrapping_add(3929307329u32);
    let mut v11836: u32 = v11835 ^ 1722960641u32;
    let mut v11837: u32 = v11836 << 1 as u64;
    let mut v11838: u32 = v11837 & 3053666738u32;
    let mut v11839: u32 = v11836.wrapping_add(3677464793u32);
    let mut v11840: u32 = v11839.wrapping_sub(v11838);
    let mut v11841: u32 = v11824 ^ 407107622u32;
    let mut v11842: u64 = v11841 as u64;
    let mut v11843: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    let mut v11844: u64 = v11843
        .wrapping_add(18446744072575991625 as u64);
    let mut v11845: u64 = v11842 << 2 as u64;
    let mut v11846: u64 = v11845.wrapping_add(v11844);
    let mut v11847: u64 = temari_payload_read_sized::<4>(ctx, v11846);
    let mut v11848: u32 = v11847 as u32;
    let mut v11849: u32 = v11848 ^ 2656530292u32;
    let mut v11850: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v11849 as u64
    } else {
        (v11849 as u64)
            << (8 as u64 & 31 as u64)
            | v11849 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11851: u32 = v11789 ^ 1472419254u32;
    let mut v11852: u64 = v11851 as u64;
    let mut v11853: u64 = v11852 << 2 as u64;
    let mut v11854: u64 = v11853.wrapping_add(v11844);
    let mut v11855: u64 = temari_payload_read_sized::<4>(ctx, v11854);
    let mut v11856: u32 = v11855 as u32;
    let mut v11857: u32 = v11856 ^ 2656530292u32;
    let mut v11858: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11857 as u64
    } else {
        (v11857 as u64)
            << (16 as u64 & 31 as u64)
            | v11857 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11859: u32 = (v11775 as u64 >> 24 as u64)
        as u32;
    let mut v11860: u64 = v11859 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6218, v11860);
    let mut v11862: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    let mut v11863: u64 = v11862
        .wrapping_add(18446744072914961278 as u64);
    let mut v11864: u32 = v11859 << 2 as u64;
    let mut v11865: u32 = v11864 ^ 916u32;
    let mut v11866: u64 = v11865 as u64;
    let mut v11867: u64 = v11863.wrapping_add(v11866);
    let mut v11868: u64 = temari_payload_read_sized::<4>(ctx, v11867);
    let mut v11869: u32 = v11868 as u32;
    let mut v11870: u32 = v11859 ^ v11869;
    let mut v11871: u32 = v11870 ^ 1419850044u32;
    let mut v11872: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v11871 as u64
    } else {
        (v11871 as u64)
            << (24 as u64 & 31 as u64)
            | v11871 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11873: u32 = v11850 ^ v11858;
    let mut v11874: u32 = v11873 ^ v11840;
    let mut v11875: u32 = v11874 ^ v11872;
    let mut v11876: u32 = v11875 ^ v11822;
    let mut v11877: u32 = v11876 ^ v11765;
    let mut v11878: u64 = v11877 as u64;
    let mut v11879: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v11880: u32 = v11879 as u32;
    let mut v11881: u32 = v11774 ^ v11880;
    let mut v11882: u64 = v11881 as u64;
    (*s).v11883 = (*s)
        .v7
        .wrapping_add(18446744073709550720 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v11883, v11882);
    let mut v11885: u32 = v11775 ^ 2301437760u32;
    temari_payload_write_sized::<8>(ctx, (*s).v884, v11878);
    (*s).v11887 = (*s)
        .v7
        .wrapping_add(18446744073709549528 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v11887, v11878);
    let mut v11889: u32 = v11877 & 255u32;
    let mut v11890: u64 = v11889 as u64;
    (*s).v11891 = (*s)
        .v7
        .wrapping_add(18446744073709549616 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11891, v11890);
    let mut v11893: u32 = (v11877 as u64 >> 8 as u64)
        as u32;
    let mut v11894: u32 = v11893 & 255u32;
    let mut v11895: u64 = v11894 as u64;
    (*s).v11896 = (*s)
        .v7
        .wrapping_add(18446744073709550024 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11896, v11895);
    let mut v11898: u32 = v11877 ^ 1547538964u32;
    let mut v11899: u64 = v11898 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v2036, v11899);
    let mut v11901: u32 = v11898 ^ v11774;
    let mut v11902: u64 = v11901 as u64;
    (*s).v11903 = (*s)
        .v7
        .wrapping_add(18446744073709550096 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11903, v11902);
    (*s).v11905 = (*s)
        .v7
        .wrapping_add(18446744073709549984 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v11905, v11902);
    let mut v11907: u32 = v11901 & 255u32;
    let mut v11908: u64 = v11907 as u64;
    (*s).v11909 = (*s)
        .v7
        .wrapping_add(18446744073709549496 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11909, v11908);
    let mut v11911: u32 = (v11901 as u64 >> 8 as u64)
        as u32;
    let mut v11912: u32 = v11911 & 255u32;
    let mut v11913: u64 = v11912 as u64;
    (*s).v11914 = (*s)
        .v7
        .wrapping_add(18446744073709550200 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11914, v11913);
    let mut v11916: u32 = v11901 ^ 2443673744u32;
    let mut v11917: u32 = v11916 ^ v11881;
    let mut v11918: u64 = v11917 as u64;
    (*s).v11919 = (*s)
        .v7
        .wrapping_add(18446744073709550064 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11919, v11918);
    (*s).v11921 = (*s)
        .v7
        .wrapping_add(18446744073709549456 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v11921, v11918);
    let mut v11923: u32 = v11917 & 255u32;
    let mut v11924: u64 = v11923 as u64;
    (*s).v11925 = (*s)
        .v7
        .wrapping_add(18446744073709549440 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11925, v11924);
    let mut v11927: u32 = (v11917 as u64 >> 8 as u64)
        as u32;
    let mut v11928: u32 = v11927 & 255u32;
    let mut v11929: u64 = v11928 as u64;
    (*s).v11930 = (*s)
        .v7
        .wrapping_add(18446744073709550080 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11930, v11929);
    let mut v11932: u32 = v11917 ^ 2309483256u32;
    let mut v11933: u64 = v11932 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v889, v11933);
    let mut v11935: u32 = v11932 ^ v11885;
    let mut v11936: u64 = v11935 as u64;
    (*s).v11937 = (*s)
        .v7
        .wrapping_add(18446744073709549584 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v11937, v11936);
    let mut v11939: u32 = v11935 & 255u32;
    let mut v11940: u64 = v11939 as u64;
    (*s).v11941 = (*s)
        .v7
        .wrapping_add(18446744073709549656 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11941, v11940);
    let mut v11943: u32 = v11939 ^ 136u32;
    let mut v11944: u32 = v11943 << 1 as u64;
    let mut v11945: u32 = v11944 & 332u32;
    let mut v11946: u32 = v11943.wrapping_add(2047062950u32);
    let mut v11947: u32 = v11946.wrapping_sub(v11945);
    let mut v11948: u32 = v11947 ^ 980136246u32;
    let mut v11949: u32 = v11948 << 1 as u64;
    let mut v11950: u32 = v11949 & 7858u32;
    let mut v11951: u32 = v11948.wrapping_add(411381593u32);
    let mut v11952: u32 = v11951.wrapping_sub(v11950);
    let mut v11953: u32 = (v11935 as u64 >> 16 as u64)
        as u32;
    let mut v11954: u32 = v11953 & 255u32;
    let mut v11955: u64 = v11954 as u64;
    (*s).v11956 = (*s)
        .v7
        .wrapping_add(18446744073709549384 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11956, v11955);
    let mut v11958: u32 = v11954 ^ 251u32;
    let mut v11959: u32 = v11958 << 1 as u64;
    let mut v11960: u32 = v11959 & 440u32;
    let mut v11961: u32 = v11958.wrapping_add(4130259676u32);
    let mut v11962: u32 = v11961.wrapping_sub(v11960);
    let mut v11963: u32 = v11962 ^ 1948435158u32;
    let mut v11964: u32 = v11963 << 1 as u64;
    let mut v11965: u32 = v11964 & 1050144u32;
    let mut v11966: u32 = v11963.wrapping_add(2691341072u32);
    let mut v11967: u32 = v11966.wrapping_sub(v11965);
    let mut v11968: u32 = (v11935 as u64 >> 8 as u64)
        as u32;
    let mut v11969: u32 = v11968 & 255u32;
    let mut v11970: u64 = v11969 as u64;
    (*s).v11971 = (*s)
        .v7
        .wrapping_add(18446744073709549240 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v11971, v11970);
    let mut v11973: u32 = v11969 ^ 209u32;
    let mut v11974: u32 = v11973 << 1 as u64;
    let mut v11975: u32 = v11974 & 272u32;
    let mut v11976: u32 = v11973.wrapping_add(878604424u32);
    let mut v11977: u32 = v11976.wrapping_sub(v11975);
    let mut v11978: u32 = (v11935 as u64 >> 24 as u64)
        as u32;
    let mut v11979: u64 = v11978 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6037, v11979);
    let mut v11981: u32 = v11978 << 2 as u64;
    let mut v11982: u32 = v11981 ^ 244u32;
    let mut v11983: u64 = v11982 as u64;
    let mut v11984: u64 = (*s).v11316.wrapping_add(v11983);
    let mut v11985: u64 = temari_payload_read_sized::<4>(ctx, v11984);
    let mut v11986: u32 = v11985 as u32;
    let mut v11987: u32 = v11977 ^ 68658312u32;
    let mut v11988: u32 = v11987 << 1 as u64;
    let mut v11989: u32 = v11988 & 1620222504u32;
    let mut v11990: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v11986 as u64
    } else {
        (v11986 as u64)
            << (18 as u64 & 31 as u64)
            | v11986 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11991: u32 = v11987.wrapping_add(2043629844u32);
    let mut v11992: u32 = v11991.wrapping_sub(v11989);
    let mut v11993: u32 = (v11990 as u64 >> 2 as u64)
        as u32;
    let mut v11994: u32 = (v11990 as u64 >> 1 as u64)
        as u32;
    let mut v11995: u32 = v11994 & 939989448u32;
    let mut v11996: u32 = v11993.wrapping_add(469994724u32);
    let mut v11997: u32 = v11996.wrapping_sub(v11995);
    let mut v11998: u32 = v11997 & 801342987u32;
    let mut v11999: u32 = v11998 ^ 180421643u32;
    let mut v12000: u32 = v11999 << 1 as u64;
    let mut v12001: u32 = v12000 & 58787842u32;
    let mut v12002: u32 = v11999.wrapping_add(298118369u32);
    let mut v12003: u32 = v12002.wrapping_sub(v12001);
    let mut v12004: u32 = v12003 ^ 1197919704u32;
    let mut v12005: u32 = v12004 << 1 as u64;
    let mut v12006: u32 = v12005 & 173940812u32;
    let mut v12007: u32 = v12004.wrapping_add(86986918u32);
    let mut v12008: u32 = v12007.wrapping_sub(v12006);
    let mut v12009: u32 = v11992 ^ 1233552807u32;
    let mut v12010: u64 = v12009 as u64;
    let mut v12011: u64 = v12010 << 2 as u64;
    let mut v12012: u64 = v12011.wrapping_add(v11863);
    let mut v12013: u64 = temari_payload_read_sized::<4>(ctx, v12012);
    let mut v12014: u32 = v12013 as u32;
    let mut v12015: u32 = v12014 ^ 2875117173u32;
    let mut v12016: u32 = v12015 << 1 as u64;
    let mut v12017: u32 = v12016.wrapping_add(2013977044u32);
    let mut v12018: u32 = v12017 & 1684751260u32;
    let mut v12019: u32 = v12015.wrapping_add(2923105976u32);
    let mut v12020: u32 = v12019.wrapping_sub(v12018);
    let mut v12021: u32 = v12014 ^ 3613106844u32;
    let mut v12022: u32 = v12021 << 1 as u64;
    let mut v12023: u32 = v12022.wrapping_add(2u32);
    let mut v12024: u32 = v12023 & 1684971486u32;
    let mut v12025: u32 = v12021.wrapping_add(842485744u32);
    let mut v12026: u32 = v12025.wrapping_sub(v12024);
    let mut v12027: u32 = v11968 << 18 as u64;
    let mut v12028: u32 = v12027 ^ 88342528u32;
    let mut v12029: u32 = v12028 << 1 as u64;
    let mut v12030: u32 = v12029 & 37224448u32;
    let mut v12031: u32 = v12028.wrapping_add(18637138u32);
    let mut v12032: u32 = v12031.wrapping_sub(v12030);
    let mut v12033: u32 = v12032 & 66846720u32;
    let mut v12034: u32 = v12033 ^ 58720256u32;
    let mut v12035: u32 = v12034 << 1 as u64;
    let mut v12036: u32 = v12035 & 35127296u32;
    let mut v12037: u32 = v12034.wrapping_add(2031045521u32);
    let mut v12038: u32 = v12037.wrapping_sub(v12036);
    let mut v12039: u32 = v11952 ^ 1491938804u32;
    let mut v12040: u64 = v12039 as u64;
    let mut v12041: u32 = v11967 ^ 577149753u32;
    let mut v12042: u64 = v12041 as u64;
    let mut v12043: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    let mut v12044: u64 = v12043
        .wrapping_add(18446744072575991625 as u64);
    let mut v12045: u64 = v12042 << 2 as u64;
    let mut v12046: u64 = v12044.wrapping_add(v12045);
    let mut v12047: u64 = temari_payload_read_sized::<4>(ctx, v12046);
    let mut v12048: u32 = v12047 as u32;
    let mut v12049: u32 = v12048 ^ 2656530292u32;
    let mut v12050: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12049 as u64
    } else {
        (v12049 as u64)
            << (16 as u64 & 31 as u64)
            | v12049 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12051: u64 = temari_payload_read_sized::<8>(ctx, (*s).v677);
    let mut v12052: u64 = v12051
        .wrapping_add(18446744072473874778 as u64);
    let mut v12053: u64 = v12040 << 2 as u64;
    let mut v12054: u64 = v12053.wrapping_add(v12052);
    let mut v12055: u64 = temari_payload_read_sized::<4>(ctx, v12054);
    let mut v12056: u32 = v12055 as u32;
    let mut v12057: u32 = v12050 ^ v12056;
    let mut v12058: u32 = v12038 ^ 998992789u32;
    let mut v12059: u32 = v12058 << 1 as u64;
    let mut v12060: u32 = v12059 & 108527616u32;
    let mut v12061: u32 = v12058.wrapping_add(54334362u32);
    let mut v12062: u32 = v12061.wrapping_sub(v12060);
    let mut v12063: u32 = v11990 ^ v12008;
    let mut v12064: u32 = v12063 ^ 673958315u32;
    let mut v12065: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12064 as u64
    } else {
        (v12064 as u64)
            << (24 as u64 & 31 as u64)
            | v12064 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12066: u32 = v12026 ^ v12020;
    let mut v12067: u32 = v12066 ^ v12014;
    let mut v12068: u32 = v12067 ^ 682013506u32;
    let mut v12069: u32 = v12068.wrapping_add(2080730345u32);
    let mut v12070: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v12069 as u64
    } else {
        (v12069 as u64)
            << (18 as u64 & 31 as u64)
            | v12069 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12071: u32 = v12070 ^ v12062;
    let mut v12072: u32 = v12071 ^ 1567976264u32;
    let mut v12073: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v12072 as u64
    } else {
        (v12072 as u64)
            << (14 as u64 & 31 as u64)
            | v12072 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12074: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2036);
    let mut v12075: u32 = v12074 as u32;
    let mut v12076: u32 = v12057 ^ v12075;
    let mut v12077: u32 = v12073 ^ 372606964u32;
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
    let mut v12079: u32 = v12076 ^ v12065;
    let mut v12080: u32 = v12079 ^ v12078;
    let mut v12081: u64 = v12080 as u64;
    (*s).v12082 = (*s)
        .v7
        .wrapping_add(18446744073709550752 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12082, v12081);
    (*s).v12084 = (*s)
        .v7
        .wrapping_add(18446744073709550352 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12084, v12081);
    let mut v12086: u32 = v12080 & 255u32;
    let mut v12087: u64 = v12086 as u64;
    (*s).v12088 = (*s)
        .v7
        .wrapping_add(18446744073709550208 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12088, v12087);
    let mut v12090: u32 = (v12080 as u64 >> 8 as u64)
        as u32;
    let mut v12091: u32 = v12090 & 255u32;
    let mut v12092: u64 = v12091 as u64;
    (*s).v12093 = (*s)
        .v7
        .wrapping_add(18446744073709550712 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12093, v12092);
    let mut v12095: u32 = v12080 ^ 188394973u32;
    let mut v12096: u32 = v12095 ^ v11916;
    let mut v12097: u64 = v12096 as u64;
    (*s).v12098 = (*s)
        .v7
        .wrapping_add(18446744073709549648 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12098, v12097);
    (*s).v12100 = (*s)
        .v7
        .wrapping_add(18446744073709550344 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12100, v12097);
    let mut v12102: u32 = v12096 & 255u32;
    let mut v12103: u64 = v12102 as u64;
    (*s).v12104 = (*s)
        .v7
        .wrapping_add(18446744073709550448 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12104, v12103);
    let mut v12106: u32 = (v12096 as u64 >> 8 as u64)
        as u32;
    let mut v12107: u32 = v12106 & 255u32;
    let mut v12108: u64 = v12107 as u64;
    (*s).v12109 = (*s)
        .v7
        .wrapping_add(18446744073709550816 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12109, v12108);
    let mut v12111: u32 = v12096 ^ 2306326383u32;
    let mut v12112: u32 = v12111 ^ v11885;
    let mut v12113: u32 = v12112 & 255u32;
    let mut v12114: u64 = v12113 as u64;
    (*s).v12115 = (*s)
        .v7
        .wrapping_add(18446744073709549992 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12115, v12114);
    let mut v12117: u32 = v12113 ^ 41u32;
    let mut v12118: u32 = v12112 << 1 as u64;
    let mut v12119: u32 = v12118 & 416u32;
    let mut v12120: u32 = v12117.wrapping_sub(v12119);
    let mut v12121: u32 = v12120.wrapping_add(464u32);
    let mut v12122: u32 = v12121 ^ 208u32;
    let mut v12123: u32 = v12122 << 1 as u64;
    let mut v12124: u32 = v12123 & 10525480u32;
    let mut v12125: u32 = v12122.wrapping_add(5262740u32);
    let mut v12126: u32 = v12125.wrapping_sub(v12124);
    let mut v12127: u32 = (v12112 as u64 >> 16 as u64)
        as u32;
    let mut v12128: u32 = v12127 & 255u32;
    let mut v12129: u64 = v12128 as u64;
    (*s).v12130 = (*s)
        .v7
        .wrapping_add(18446744073709550280 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12130, v12129);
    let mut v12132: u32 = (v12112 as u64 >> 15 as u64)
        as u32;
    let mut v12133: u32 = v12132 & 190u32;
    let mut v12134: u32 = v12128.wrapping_sub(v12133);
    let mut v12135: u32 = v12134.wrapping_add(2296322399u32);
    let mut v12136: u32 = v12135 ^ 165612375u32;
    let mut v12137: u32 = v12136 << 1 as u64;
    let mut v12138: u32 = v12137 & 5562u32;
    let mut v12139: u32 = v12136.wrapping_add(3432434397u32);
    let mut v12140: u32 = v12139.wrapping_sub(v12138);
    let mut v12141: u32 = v12126 ^ 5262429u32;
    let mut v12142: u64 = v12141 as u64;
    let mut v12143: u32 = v12140 ^ 1301731565u32;
    let mut v12144: u64 = v12143 as u64;
    let mut v12145: u64 = v12144 << 2 as u64;
    let mut v12146: u64 = v12145.wrapping_add(v12052);
    let mut v12147: u64 = temari_payload_read_sized::<4>(ctx, v12146);
    let mut v12148: u32 = v12147 as u32;
    let mut v12149: u32 = v12148 ^ 92954447u32;
    let mut v12150: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12149 as u64
    } else {
        (v12149 as u64)
            << (16 as u64 & 31 as u64)
            | v12149 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12151: u64 = v12142 << 2 as u64;
    let mut v12152: u64 = v12151.wrapping_add(v12052);
    let mut v12153: u64 = temari_payload_read_sized::<4>(ctx, v12152);
    let mut v12154: u32 = v12153 as u32;
    let mut v12155: u32 = v12150 ^ v12154;
    let mut v12156: u32 = (v12112 as u64 >> 24 as u64)
        as u32;
    let mut v12157: u64 = v12156 as u64;
    (*s).v12158 = (*s)
        .v7
        .wrapping_add(18446744073709550320 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12158, v12157);
    let mut v12160: u32 = v12156 << 2 as u64;
    let mut v12161: u32 = v12160 ^ 876u32;
    let mut v12162: u64 = v12161 as u64;
    let mut v12163: u64 = v12052.wrapping_add(v12162);
    let mut v12164: u64 = temari_payload_read_sized::<4>(ctx, v12163);
    let mut v12165: u32 = v12164 as u32;
    let mut v12166: u32 = v12165 ^ 92954447u32;
    let mut v12167: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12166 as u64
    } else {
        (v12166 as u64)
            << (24 as u64 & 31 as u64)
            | v12166 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12168: u32 = v12155 ^ v12167;
    let mut v12169: u32 = (v12112 as u64 >> 8 as u64)
        as u32;
    let mut v12170: u32 = v12169 & 255u32;
    let mut v12171: u64 = v12170 as u64;
    (*s).v12172 = (*s)
        .v7
        .wrapping_add(18446744073709550552 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12172, v12171);
    let mut v12174: u32 = v12170 ^ 59u32;
    let mut v12175: u32 = v12174 << 1 as u64;
    let mut v12176: u32 = v12175 & 152u32;
    let mut v12177: u32 = v12174.wrapping_add(151283788u32);
    let mut v12178: u32 = v12177.wrapping_sub(v12176);
    let mut v12179: u32 = v12178 ^ 17647628u32;
    let mut v12180: u32 = v12179 << 1 as u64;
    let mut v12181: u32 = v12180 & 269486408u32;
    let mut v12182: u32 = v12179.wrapping_add(1525339300u32);
    let mut v12183: u32 = v12182.wrapping_sub(v12181);
    let mut v12184: u32 = v12183 ^ 1390670877u32;
    let mut v12185: u64 = v12184 as u64;
    let mut v12186: u64 = v12185 << 2 as u64;
    let mut v12187: u64 = v12186.wrapping_add((*s).v11316);
    let mut v12188: u64 = temari_payload_read_sized::<4>(ctx, v12187);
    let mut v12189: u32 = v12188 as u32;
    let mut v12190: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v12189 as u64
    } else {
        (v12189 as u64)
            << (18 as u64 & 31 as u64)
            | v12189 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12191: u32 = (v12190 as u64 >> 2 as u64)
        as u32;
    let mut v12192: u32 = (v12190 as u64 >> 1 as u64)
        as u32;
    let mut v12193: u32 = v12192 & 711008222u32;
    let mut v12194: u32 = v12191.wrapping_add(892375023u32);
    let mut v12195: u32 = v12194.wrapping_sub(v12193);
    let mut v12196: u32 = v12195 & 801342987u32;
    let mut v12197: u32 = v12196 ^ 226722824u32;
    let mut v12198: u32 = v12197 << 1 as u64;
    let mut v12199: u32 = v12198 & 1585774596u32;
    let mut v12200: u32 = v12197.wrapping_add(1866660246u32);
    let mut v12201: u32 = v12200.wrapping_sub(v12199);
    let mut v12202: u32 = v12201 ^ 802268085u32;
    let mut v12203: u32 = v12202 << 1 as u64;
    let mut v12204: u32 = v12203 & 815664552u32;
    let mut v12205: u32 = v12202.wrapping_add(407840724u32);
    let mut v12206: u32 = v12205.wrapping_sub(v12204);
    let mut v12207: u32 = v12190 ^ v12206;
    let mut v12208: u32 = v12207 ^ 221988811u32;
    let mut v12209: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12208 as u64
    } else {
        (v12208 as u64)
            << (8 as u64 & 31 as u64)
            | v12208 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12210: u32 = v12168 ^ v12209;
    let mut v12211: u32 = v12210 ^ v12095;
    let mut v12212: u64 = v12211 as u64;
    let mut v12213: u64 = temari_payload_read_sized::<4>(ctx, (*s).v889);
    let mut v12214: u32 = v12213 as u32;
    let mut v12215: u32 = v12111 ^ v12214;
    let mut v12216: u64 = v12215 as u64;
    (*s).v12217 = (*s)
        .v7
        .wrapping_add(18446744073709550072 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12217, v12216);
    let mut v12219: u32 = v12215 & 255u32;
    let mut v12220: u64 = v12219 as u64;
    (*s).v12221 = (*s)
        .v7
        .wrapping_add(18446744073709550224 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12221, v12220);
    (*s).v12223 = (*s)
        .v7
        .wrapping_add(18446744073709549632 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12223, v12216);
    let mut v12225: u32 = (v12215 as u64 >> 8 as u64)
        as u32;
    let mut v12226: u32 = v12225 & 255u32;
    let mut v12227: u64 = v12226 as u64;
    (*s).v12228 = (*s)
        .v7
        .wrapping_add(18446744073709550144 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12228, v12227);
    let mut v12230: u32 = v12215 ^ 2817140363u32;
    let mut v12231: u64 = v12230 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v2036, v12231);
    let mut v12233: u32 = v12111 ^ v12211;
    let mut v12234: u64 = v12233 as u64;
    (*s).v12235 = (*s)
        .v7
        .wrapping_add(18446744073709550256 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12235, v12212);
    (*s).v12237 = (*s)
        .v7
        .wrapping_add(18446744073709549576 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12237, v12234);
    (*s).v12239 = (*s)
        .v7
        .wrapping_add(18446744073709550248 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12239, v12234);
    let mut v12241: u32 = v12233 & 255u32;
    let mut v12242: u64 = v12241 as u64;
    (*s).v12243 = (*s)
        .v7
        .wrapping_add(18446744073709550592 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12243, v12242);
    let mut v12245: u32 = (v12233 as u64 >> 8 as u64)
        as u32;
    let mut v12246: u32 = v12245 & 255u32;
    let mut v12247: u64 = v12246 as u64;
    (*s).v12248 = (*s)
        .v7
        .wrapping_add(18446744073709550240 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12248, v12247);
    let mut v12250: u32 = v12233 ^ 2045693736u32;
    let mut v12251: u32 = v12250 ^ v12230;
    let mut v12252: u64 = v12251 as u64;
    (*s).v12253 = (*s)
        .v7
        .wrapping_add(18446744073709550160 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12253, v12252);
    let mut v12255: u32 = v12251 ^ v12112;
    let mut v12256: u64 = v12255 as u64;
    let mut v12257: u32 = (v12255 as u64 >> 24 as u64)
        as u32;
    let mut v12258: u64 = v12257 as u64;
    (*s).v12259 = (*s)
        .v7
        .wrapping_add(18446744073709550184 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12259, v12258);
    let mut v12261: u32 = v12257 << 2 as u64;
    let mut v12262: u32 = v12261 ^ 960u32;
    let mut v12263: u64 = v12262 as u64;
    let mut v12264: u64 = v11863.wrapping_add(v12263);
    let mut v12265: u64 = temari_payload_read_sized::<4>(ctx, v12264);
    let mut v12266: u32 = v12265 as u32;
    let mut v12267: u32 = v12266 ^ 3613106844u32;
    let mut v12268: u32 = v12267 << 1 as u64;
    let mut v12269: u32 = v12268.wrapping_add(2u32);
    let mut v12270: u32 = v12269 & 2887352442u32;
    let mut v12271: u32 = v12267.wrapping_add(1443676222u32);
    let mut v12272: u32 = v12271.wrapping_sub(v12270);
    let mut v12273: u32 = v12257 ^ v12266;
    let mut v12274: u32 = v12273 ^ 1416268554u32;
    let mut v12275: u32 = v12274.wrapping_add(1u32);
    let mut v12276: u32 = v12275 ^ 1686085053u32;
    let mut v12277: u32 = v12257 ^ 2201037206u32;
    let mut v12278: u32 = v12275 << 1 as u64;
    let mut v12279: u32 = v12278 & 3372170106u32;
    let mut v12280: u32 = v12277.wrapping_add(2608882243u32);
    let mut v12281: u32 = v12280.wrapping_add(v12276);
    let mut v12282: u32 = v12281.wrapping_add(v12279);
    let mut v12283: u32 = v12282 << 1 as u64;
    let mut v12284: u32 = v12283 & 881777884u32;
    let mut v12285: u32 = v12282.wrapping_add(440888942u32);
    let mut v12286: u32 = v12285.wrapping_sub(v12284);
    let mut v12287: u32 = v12272 ^ v12286;
    let mut v12288: u32 = v12287 ^ v12266;
    let mut v12289: u32 = v12288 ^ 1693446960u32;
    let mut v12290: u32 = v12289.wrapping_add(v12277);
    let mut v12291: u32 = (v12255 as u64 >> 16 as u64)
        as u32;
    let mut v12292: u32 = v12291 & 255u32;
    let mut v12293: u64 = v12292 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v889, v12293);
    let mut v12295: u32 = v12292 ^ 51u32;
    let mut v12296: u32 = v12295 << 1 as u64;
    let mut v12297: u32 = v12296 & 376u32;
    let mut v12298: u32 = v12295.wrapping_add(1267468220u32);
    let mut v12299: u32 = v12298.wrapping_sub(v12297);
    let mut v12300: u32 = v12299 ^ 62698392u32;
    let mut v12301: u32 = v12300 << 1 as u64;
    let mut v12302: u32 = v12301 & 275158116u32;
    let mut v12303: u32 = v12300.wrapping_add(452676146u32);
    let mut v12304: u32 = v12303.wrapping_sub(v12302);
    let mut v12305: u32 = v12255 & 255u32;
    let mut v12306: u64 = v12305 as u64;
    (*s).v12307 = (*s)
        .v7
        .wrapping_add(18446744073709549728 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12307, v12306);
    let mut v12309: u32 = v12305 ^ 117u32;
    let mut v12310: u32 = v12309 << 1 as u64;
    let mut v12311: u32 = v12310 & 296u32;
    let mut v12312: u32 = v12309.wrapping_add(1360768660u32);
    let mut v12313: u32 = v12312.wrapping_sub(v12311);
    let mut v12314: u32 = v12313 ^ 286999444u32;
    let mut v12315: u32 = v12314 << 1 as u64;
    let mut v12316: u32 = v12315 & 87056u32;
    let mut v12317: u32 = v12314.wrapping_add(84388360u32);
    let mut v12318: u32 = v12317.wrapping_sub(v12316);
    let mut v12319: u32 = v12305 ^ 105u32;
    let mut v12320: u32 = v12319 << 1 as u64;
    let mut v12321: u32 = v12320 & 406u32;
    let mut v12322: u32 = v12319.wrapping_add(3760836299u32);
    let mut v12323: u32 = v12322.wrapping_sub(v12321);
    let mut v12324: u32 = v12323 ^ 1647169219u32;
    let mut v12325: u32 = v12324 << 1 as u64;
    let mut v12326: u32 = v12325 & 67633594u32;
    let mut v12327: u32 = v12324.wrapping_add(3255731421u32);
    let mut v12328: u32 = v12327.wrapping_sub(v12326);
    let mut v12329: u32 = (v12255 as u64 >> 8 as u64)
        as u32;
    let mut v12330: u32 = v12329 & 255u32;
    let mut v12331: u64 = v12330 as u64;
    (*s).v12332 = (*s)
        .v7
        .wrapping_add(18446744073709550192 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12332, v12256);
    (*s).v12334 = (*s)
        .v7
        .wrapping_add(18446744073709550272 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12334, v12331);
    let mut v12336: u32 = v12330 ^ 228u32;
    let mut v12337: u32 = v12336 << 1 as u64;
    let mut v12338: u32 = v12337 & 374u32;
    let mut v12339: u32 = v12336.wrapping_add(4268219u32);
    let mut v12340: u32 = v12339.wrapping_sub(v12338);
    let mut v12341: u32 = v12340 ^ 2760763u32;
    let mut v12342: u32 = v12341 << 1 as u64;
    let mut v12343: u32 = v12342 & 12866464u32;
    let mut v12344: u32 = v12341.wrapping_add(603072976u32);
    let mut v12345: u32 = v12344.wrapping_sub(v12343);
    let mut v12346: u32 = v12290 << 1 as u64;
    let mut v12347: u32 = v12346 & 3702807342u32;
    let mut v12348: u32 = v12345 ^ 597240087u32;
    let mut v12349: u64 = v12348 as u64;
    let mut v12350: u64 = v12349 << 2 as u64;
    let mut v12351: u64 = v12350.wrapping_add((*s).v11316);
    let mut v12352: u64 = temari_payload_read_sized::<4>(ctx, v12351);
    let mut v12353: u32 = v12352 as u32;
    let mut v12354: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v12353 as u64
    } else {
        (v12353 as u64)
            << (18 as u64 & 31 as u64)
            | v12353 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12355: u32 = (v12354 as u64 >> 2 as u64)
        as u32;
    let mut v12356: u32 = (v12354 as u64 >> 1 as u64)
        as u32;
    let mut v12357: u32 = v12356 & 46969498u32;
    let mut v12358: u32 = v12355.wrapping_add(23484749u32);
    let mut v12359: u32 = v12358.wrapping_sub(v12357);
    let mut v12360: u32 = v12359 & 801342987u32;
    let mut v12361: u32 = v12360 ^ 125895690u32;
    let mut v12362: u32 = v12361 << 1 as u64;
    let mut v12363: u32 = v12362 & 235208710u32;
    let mut v12364: u32 = v12361.wrapping_add(117878967u32);
    let mut v12365: u32 = v12364.wrapping_sub(v12363);
    let mut v12366: u32 = v12365 ^ 286699555u32;
    let mut v12367: u32 = v12366 << 1 as u64;
    let mut v12368: u32 = v12367 & 253758816u32;
    let mut v12369: u32 = v12366.wrapping_add(126891952u32);
    let mut v12370: u32 = v12369.wrapping_sub(v12368);
    let mut v12371: u32 = v12304 ^ 1389100786u32;
    let mut v12372: u64 = v12371 as u64;
    let mut v12373: u64 = v12372 << 2 as u64;
    let mut v12374: u64 = v12373.wrapping_add(v12052);
    let mut v12375: u64 = temari_payload_read_sized::<4>(ctx, v12374);
    let mut v12376: u32 = v12375 as u32;
    let mut v12377: u32 = v12376 ^ 92954447u32;
    let mut v12378: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12377 as u64
    } else {
        (v12377 as u64)
            << (16 as u64 & 31 as u64)
            | v12377 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12379: u32 = v12328 ^ 1074431198u32;
    let mut v12380: u64 = v12379 as u64;
    let mut v12381: u64 = v12380 << 2 as u64;
    let mut v12382: u64 = v12381.wrapping_add(v11863);
    let mut v12383: u64 = temari_payload_read_sized::<4>(ctx, v12382);
    let mut v12384: u32 = v12383 as u32;
    let mut v12385: u32 = v12290.wrapping_add(1851403671u32);
    let mut v12386: u32 = v12385.wrapping_sub(v12347);
    let mut v12387: u32 = v12386 ^ 2439931979u32;
    let mut v12388: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12387 as u64
    } else {
        (v12387 as u64)
            << (24 as u64 & 31 as u64)
            | v12387 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12389: u32 = v12354 ^ v12370;
    let mut v12390: u32 = v12389 ^ 1780943640u32;
    let mut v12391: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12390 as u64
    } else {
        (v12390 as u64)
            << (8 as u64 & 31 as u64)
            | v12390 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12392: u32 = v12378 ^ v12384;
    let mut v12393: u32 = v12392 ^ v12318;
    let mut v12394: u32 = v12393 ^ v12391;
    let mut v12395: u32 = v12394 ^ v12388;
    let mut v12396: u32 = v12395 ^ v12211;
    let mut v12397: u64 = v12396 as u64;
    (*s).v12398 = (*s)
        .v7
        .wrapping_add(18446744073709549904 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12398, v12397);
    let mut v12400: u32 = v12396 ^ 678600448u32;
    let mut v12401: u32 = v12400 ^ v12250;
    let mut v12402: u64 = v12401 as u64;
    (*s).v12403 = (*s)
        .v7
        .wrapping_add(18446744073709550152 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12403, v12402);
    let mut v12405: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2036);
    let mut v12406: u32 = v12405 as u32;
    let mut v12407: u32 = v12400 ^ v12406;
    let mut v12408: u64 = v12407 as u64;
    let mut v12409: u32 = v12255 ^ 3031150262u32;
    let mut v12410: u32 = v12407 ^ v12409;
    let mut v12411: u64 = v12410 as u64;
    let mut v12412: u32 = (v12410 as u64 >> 8 as u64)
        as u32;
    let mut v12413: u32 = v12412 & 255u32;
    let mut v12414: u64 = v12413 as u64;
    (*s).v12415 = (*s)
        .v7
        .wrapping_add(18446744073709549928 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12415, v12411);
    (*s).v12417 = (*s)
        .v7
        .wrapping_add(18446744073709550168 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12417, v12414);
    let mut v12419: u32 = v12413 ^ 254u32;
    let mut v12420: u32 = v12419 << 1 as u64;
    let mut v12421: u32 = v12420 & 114u32;
    let mut v12422: u32 = v12419.wrapping_add(4214478137u32);
    let mut v12423: u32 = v12422.wrapping_sub(v12421);
    let mut v12424: u32 = v12423 ^ 1362334997u32;
    let mut v12425: u32 = v12424 << 1 as u64;
    let mut v12426: u32 = v12425 & 33186u32;
    let mut v12427: u32 = v12424.wrapping_add(67354833u32);
    let mut v12428: u32 = v12427.wrapping_sub(v12426);
    let mut v12429: u32 = v12428 << 2 as u64;
    let mut v12430: u32 = v12429 ^ 3087925316u32;
    let mut v12431: u64 = v12430 as u64;
    let mut v12432: u64 = v12052.wrapping_add(v12431);
    let mut v12433: u64 = temari_payload_read_sized::<4>(ctx, v12432);
    let mut v12434: u32 = v12433 as u32;
    let mut v12435: u32 = v12434 ^ 92954447u32;
    let mut v12436: u32 = v12410 & 255u32;
    let mut v12437: u64 = v12436 as u64;
    (*s).v12438 = (*s)
        .v7
        .wrapping_add(18446744073709550808 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12438, v12437);
    let mut v12440: u32 = v12436 ^ 173u32;
    let mut v12441: u32 = v12440 << 1 as u64;
    let mut v12442: u32 = v12441 & 138u32;
    let mut v12443: u32 = v12440.wrapping_add(1934515013u32);
    let mut v12444: u32 = v12443.wrapping_sub(v12442);
    let mut v12445: u32 = v12444 ^ 592083797u32;
    let mut v12446: u32 = v12445 << 1 as u64;
    let mut v12447: u32 = v12446 & 530184u32;
    let mut v12448: u32 = v12445.wrapping_add(957316u32);
    let mut v12449: u32 = v12448.wrapping_sub(v12447);
    let mut v12450: u32 = v12436 ^ 242u32;
    let mut v12451: u32 = v12450 << 1 as u64;
    let mut v12452: u32 = v12451 & 194u32;
    let mut v12453: u32 = v12450.wrapping_add(86378081u32);
    let mut v12454: u32 = v12453.wrapping_sub(v12452);
    let mut v12455: u32 = v12454 ^ 191280224u32;
    let mut v12456: u32 = v12455 << 1 as u64;
    let mut v12457: u32 = v12456 & 268453074u32;
    let mut v12458: u32 = v12455.wrapping_add(413753961u32);
    let mut v12459: u32 = v12458.wrapping_sub(v12457);
    let mut v12460: u32 = (v12410 as u64 >> 16 as u64)
        as u32;
    let mut v12461: u64 = v12460 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v677, v12461);
    let mut v12463: u32 = v12460 & 255u32;
    let mut v12464: u32 = v12463 ^ 25u32;
    let mut v12465: u32 = (v12410 as u64 >> 15 as u64)
        as u32;
    let mut v12466: u32 = v12465 & 256u32;
    let mut v12467: u32 = v12459 ^ 384421914u32;
    let mut v12468: u64 = v12467 as u64;
    let mut v12469: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12435 as u64
    } else {
        (v12435 as u64)
            << (8 as u64 & 31 as u64)
            | v12435 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12470: u64 = v12468 << 2 as u64;
    let mut v12471: u64 = v12470.wrapping_add(v11863);
    let mut v12472: u64 = temari_payload_read_sized::<4>(ctx, v12471);
    let mut v12473: u32 = v12472 as u32;
    let mut v12474: u32 = (v12410 as u64 >> 24 as u64)
        as u32;
    let mut v12475: u64 = v12474 as u64;
    (*s).v12476 = (*s)
        .v7
        .wrapping_add(18446744073709550216 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12476, v12475);
    let mut v12478: u32 = v12474 << 2 as u64;
    let mut v12479: u32 = v12478 ^ 204u32;
    let mut v12480: u64 = v12479 as u64;
    let mut v12481: u64 = v11863.wrapping_add(v12480);
    let mut v12482: u64 = temari_payload_read_sized::<4>(ctx, v12481);
    let mut v12483: u32 = v12482 as u32;
    let mut v12484: u32 = v12474 ^ v12483;
    let mut v12485: u32 = v12484 ^ 1419850218u32;
    let mut v12486: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12485 as u64
    } else {
        (v12485 as u64)
            << (24 as u64 & 31 as u64)
            | v12485 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12487: u32 = v12464.wrapping_sub(v12466);
    let mut v12488: u32 = v12487.wrapping_add(1433735040u32);
    let mut v12489: u32 = v12488 ^ 343363346u32;
    let mut v12490: u32 = v12489 << 1 as u64;
    let mut v12491: u32 = v12490 & 108502u32;
    let mut v12492: u32 = v12489.wrapping_add(341365739u32);
    let mut v12493: u32 = v12492.wrapping_sub(v12491);
    let mut v12494: u32 = v12493 ^ 1431999314u32;
    let mut v12495: u64 = v12494 as u64;
    let mut v12496: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    let mut v12497: u64 = v12496
        .wrapping_add(18446744072575991625 as u64);
    let mut v12498: u64 = v12495 << 2 as u64;
    let mut v12499: u64 = v12498.wrapping_add(v12497);
    let mut v12500: u64 = temari_payload_read_sized::<4>(ctx, v12499);
    let mut v12501: u32 = v12500 as u32;
    let mut v12502: u32 = v12501 ^ 2656530292u32;
    let mut v12503: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12502 as u64
    } else {
        (v12502 as u64)
            << (16 as u64 & 31 as u64)
            | v12502 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12504: u32 = v12469 ^ v12473;
    let mut v12505: u32 = v12504 ^ v12503;
    let mut v12506: u32 = v12505 ^ v12486;
    let mut v12507: u32 = v12506 ^ v12449;
    let mut v12508: u32 = v12507 ^ v12396;
    let mut v12509: u64 = v12508 as u64;
    (*s).v12510 = (*s)
        .v7
        .wrapping_add(18446744073709548672 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12510, v12509);
    (*s).v12512 = (*s)
        .v7
        .wrapping_add(18446744073709549016 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12512, v12509);
    let mut v12514: u32 = v12508 & 255u32;
    let mut v12515: u64 = v12514 as u64;
    (*s).v12516 = (*s)
        .v7
        .wrapping_add(18446744073709550232 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12516, v12515);
    let mut v12518: u32 = (v12508 as u64 >> 8 as u64)
        as u32;
    let mut v12519: u32 = v12518 & 255u32;
    let mut v12520: u64 = v12519 as u64;
    (*s).v12521 = (*s)
        .v7
        .wrapping_add(18446744073709550040 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12521, v12520);
    let mut v12523: u32 = v12508 ^ 2007556877u32;
    let mut v12524: u32 = v12523 ^ v12401;
    let mut v12525: u64 = v12524 as u64;
    (*s).v12526 = (*s)
        .v7
        .wrapping_add(18446744073709549664 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12526, v12525);
    (*s).v12528 = (*s)
        .v7
        .wrapping_add(18446744073709549688 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12528, v12525);
    let mut v12530: u32 = v12524 & 255u32;
    let mut v12531: u64 = v12530 as u64;
    (*s).v12532 = (*s)
        .v7
        .wrapping_add(18446744073709548360 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12532, v12531);
    let mut v12534: u32 = (v12524 as u64 >> 8 as u64)
        as u32;
    let mut v12535: u32 = v12534 & 255u32;
    let mut v12536: u64 = v12535 as u64;
    (*s).v12537 = (*s)
        .v7
        .wrapping_add(18446744073709550088 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12537, v12536);
    let mut v12539: u32 = v12524 ^ 3608124596u32;
    let mut v12540: u64 = v12539 as u64;
    let mut v12541: u32 = v12539 ^ v12409;
    let mut v12542: u64 = v12541 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5722, v12540);
    let mut v12544: u32 = v12541 & 255u32;
    let mut v12545: u64 = v12544 as u64;
    (*s).v12546 = (*s)
        .v7
        .wrapping_add(18446744073709548544 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12546, v12545);
    temari_payload_write_sized::<4>(ctx, (*s).v6667, v12542);
    let mut v12549: u32 = v12544 ^ 55u32;
    let mut v12550: u32 = v12549 << 1 as u64;
    let mut v12551: u32 = v12550 & 406u32;
    let mut v12552: u32 = v12549.wrapping_add(14042059u32);
    let mut v12553: u32 = v12552.wrapping_sub(v12551);
    let mut v12554: u32 = (v12541 as u64 >> 24 as u64)
        as u32;
    let mut v12555: u64 = v12554 as u64;
    (*s).v12556 = (*s)
        .v7
        .wrapping_add(18446744073709549080 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12556, v12555);
    let mut v12558: u32 = v12554 << 2 as u64;
    let mut v12559: u32 = v12558 ^ 516u32;
    let mut v12560: u64 = v12559 as u64;
    let mut v12561: u64 = v12497.wrapping_add(v12560);
    let mut v12562: u64 = temari_payload_read_sized::<4>(ctx, v12561);
    let mut v12563: u32 = v12562 as u32;
    let mut v12564: u32 = v12563 ^ 2656530292u32;
    let mut v12565: u32 = v12553 ^ 5554939u32;
    let mut v12566: u32 = v12565 << 1 as u64;
    let mut v12567: u32 = v12566 & 7578u32;
    let mut v12568: u32 = v12565.wrapping_add(1581584077u32);
    let mut v12569: u32 = v12568.wrapping_sub(v12567);
    let mut v12570: u32 = v12569 ^ 1590136771u32;
    let mut v12571: u64 = v12570 as u64;
    let mut v12572: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12564 as u64
    } else {
        (v12564 as u64)
            << (24 as u64 & 31 as u64)
            | v12564 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12573: u64 = v12571 << 2 as u64;
    let mut v12574: u64 = v12573.wrapping_add(v12497);
    let mut v12575: u64 = temari_payload_read_sized::<4>(ctx, v12574);
    let mut v12576: u32 = v12575 as u32;
    let mut v12577: u32 = v12572 ^ v12576;
    let mut v12578: u32 = v12539 ^ v12407;
    let mut v12579: u64 = v12578 as u64;
    (*s).v12580 = (*s)
        .v7
        .wrapping_add(18446744073709549888 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12580, v12579);
    (*s).v12582 = (*s)
        .v7
        .wrapping_add(18446744073709548840 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12582, v12408);
    (*s).v12584 = (*s)
        .v7
        .wrapping_add(18446744073709550120 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12584, v12408);
    let mut v12586: u32 = v12407 & 255u32;
    let mut v12587: u64 = v12586 as u64;
    (*s).v12588 = (*s)
        .v7
        .wrapping_add(18446744073709550264 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12588, v12587);
    let mut v12590: u32 = (v12407 as u64 >> 8 as u64)
        as u32;
    let mut v12591: u32 = v12590 & 255u32;
    let mut v12592: u64 = v12591 as u64;
    (*s).v12593 = (*s)
        .v7
        .wrapping_add(18446744073709549936 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12593, v12592);
    temari_payload_write_sized::<8>(ctx, (*s).v2036, v12408);
    (*s).v12596 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v12597: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6691);
    let mut v12598: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2074);
    (*s).v12599 = v12598
        .wrapping_add(18446744073708570810 as u64);
    let mut v12600: u64 = v12597 >> 22 as u64;
    let mut v12601: u64 = v12600 & (1020 as u64);
    let mut v12602: u64 = v12601 ^ (548 as u64);
    let mut v12603: u64 = v12602.wrapping_add((*s).v12599);
    let mut v12604: u64 = temari_payload_read_sized::<4>(ctx, v12603);
    let mut v12605: u64 = v12604
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v669, v12605);
    let mut v12607: u64 = temari_payload_read_sized::<4>(ctx, (*s).v793);
    let mut v12608: u64 = v12607
        & (4294967295 as u64);
    (*s).v12609 = (*s)
        .v7
        .wrapping_add(18446744073709549112 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12609, v12608);
    (*s).v12611 = (*s)
        .v7
        .wrapping_add(18446744073709549008 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12611, v12608);
    let mut v12613: u64 = v12607 & (255 as u64);
    (*s).v12614 = (*s)
        .v7
        .wrapping_add(18446744073709549064 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12614, v12613);
    let mut v12616: u64 = v12607 >> 8 as u64;
    let mut v12617: u64 = v12616 & (255 as u64);
    (*s).v12618 = (*s)
        .v7
        .wrapping_add(18446744073709548784 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12618, v12617);
    let mut v12620: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5603);
    let mut v12621: u32 = v12620 as u32;
    let mut v12622: u32 = v12621 ^ 149u32;
    let mut v12623: u32 = v12622 << 1 as u64;
    let mut v12624: u32 = v12623 & 168u32;
    let mut v12625: u32 = v12622.wrapping_add(82988372u32);
    let mut v12626: u32 = v12625.wrapping_sub(v12624);
    let mut v12627: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5314);
    let mut v12628: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2049);
    (*s).v12629 = v12628
        .wrapping_add(18446744073016577005 as u64);
    let mut v12630: u64 = v12627 << 2 as u64;
    let mut v12631: u64 = v12630
        & (17179869180 as u64);
    let mut v12632: u64 = v12631 ^ (828 as u64);
    let mut v12633: u64 = v12632.wrapping_add((*s).v12629);
    (*s).v12634 = temari_payload_read_sized::<4>(ctx, v12633);
    let mut v12635: u64 = (*s).v12596 >> 6 as u64;
    let mut v12636: u64 = v12635 & (1020 as u64);
    let mut v12637: u64 = v12636 ^ (316 as u64);
    let mut v12638: u64 = (*s).v12629.wrapping_add(v12637);
    let mut v12639: u64 = temari_payload_read_sized::<4>(ctx, v12638);
    let mut v12640: u64 = v12639
        .wrapping_add(1146631213 as u64);
    let mut v12641: u64 = v12640
        & (4294967295 as u64);
    (*s).v12642 = (*s)
        .v7
        .wrapping_add(18446744073709549864 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12642, v12641);
    let mut v12644: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6667);
    let mut v12645: u32 = v12644 as u32;
    let mut v12646: u32 = (v12645 as u64 >> 8 as u64)
        as u32;
    let mut v12647: u32 = v12646 & 255u32;
    let mut v12648: u64 = v12647 as u64;
    (*s).v12649 = (*s)
        .v7
        .wrapping_add(18446744073709549952 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12649, v12648);
    let mut v12651: u32 = v12647 ^ 10u32;
    let mut v12652: u32 = v12651 << 1 as u64;
    let mut v12653: u32 = v12652 & 246u32;
    let mut v12654: u32 = v12651.wrapping_add(121302907u32);
    let mut v12655: u32 = v12654.wrapping_sub(v12653);
    let mut v12656: u32 = v12655 ^ 53997378u32;
    let mut v12657: u32 = v12656 << 1 as u64;
    let mut v12658: u32 = v12657 & 134894176u32;
    let mut v12659: u32 = v12656.wrapping_add(1414998320u32);
    let mut v12660: u32 = v12659.wrapping_sub(v12658);
    let mut v12661: u32 = v12647 ^ 63u32;
    let mut v12662: u32 = v12661 << 1 as u64;
    let mut v12663: u32 = v12662 & 396u32;
    let mut v12664: u32 = v12661.wrapping_add(3166355654u32);
    let mut v12665: u32 = v12664.wrapping_sub(v12663);
    let mut v12666: u32 = v12665 ^ 564283594u32;
    let mut v12667: u32 = v12666 << 1 as u64;
    let mut v12668: u32 = v12667 & 35728146u32;
    let mut v12669: u32 = v12666.wrapping_add(3791033737u32);
    let mut v12670: u32 = v12669.wrapping_sub(v12668);
    let mut v12671: u32 = v12670 ^ 2095979834u32;
    let mut v12672: u64 = v12671 as u64;
    let mut v12673: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    let mut v12674: u64 = v12673
        .wrapping_add(18446744072914961278 as u64);
    let mut v12675: u64 = v12672 << 2 as u64;
    let mut v12676: u64 = v12674.wrapping_add(v12675);
    let mut v12677: u64 = temari_payload_read_sized::<4>(ctx, v12676);
    let mut v12678: u32 = v12677 as u32;
    let mut v12679: u32 = (v12645 as u64 >> 16 as u64)
        as u32;
    let mut v12680: u32 = v12679 & 255u32;
    let mut v12681: u64 = v12680 as u64;
    (*s).v12682 = (*s)
        .v7
        .wrapping_add(18446744073709548376 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v12682, v12681);
    let mut v12684: u32 = v12680 ^ 232u32;
    let mut v12685: u32 = v12684 << 1 as u64;
    let mut v12686: u32 = v12685 & 106u32;
    let mut v12687: u32 = v12684.wrapping_add(255713845u32);
    let mut v12688: u32 = v12687.wrapping_sub(v12686);
    let mut v12689: u32 = v12688 ^ 398058659u32;
    let mut v12690: u32 = v12689 << 1 as u64;
    let mut v12691: u32 = v12690 & 537398678u32;
    let mut v12692: u32 = v12689.wrapping_add(1380957899u32);
    let mut v12693: u32 = v12692.wrapping_sub(v12691);
    let mut v12694: u32 = v12693 ^ 1254865008u32;
    let mut v12695: u64 = v12694 as u64;
    let mut v12696: u64 = temari_payload_read_sized::<8>(ctx, (*s).v870);
    let mut v12697: u64 = v12696
        .wrapping_add(18446744072491186574 as u64);
    let mut v12698: u64 = v12695 << 2 as u64;
    let mut v12699: u64 = v12697.wrapping_add(v12698);
    let mut v12700: u64 = temari_payload_read_sized::<4>(ctx, v12699);
    let mut v12701: u32 = v12700 as u32;
    let mut v12702: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v12701 as u64
    } else {
        (v12701 as u64)
            << (18 as u64 & 31 as u64)
            | v12701 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12703: u32 = (v12702 as u64 >> 2 as u64)
        as u32;
    let mut v12704: u32 = (v12702 as u64 >> 1 as u64)
        as u32;
    let mut v12705: u32 = v12704 & 869211908u32;
    let mut v12706: u32 = v12703.wrapping_add(971476866u32);
    let mut v12707: u32 = v12706.wrapping_sub(v12705);
    let mut v12708: u32 = v12707 & 801342987u32;
    let mut v12709: u32 = v12708 ^ 578913290u32;
    let mut v12710: u32 = v12709 << 1 as u64;
    let mut v12711: u32 = v12710 & 344130580u32;
    let mut v12712: u32 = v12709.wrapping_add(174191470u32);
    let mut v12713: u32 = v12712.wrapping_sub(v12711);
    let mut v12714: u32 = v12713 ^ 6545510u32;
    let mut v12715: u32 = v12714 << 1 as u64;
    let mut v12716: u32 = v12715 & 4077656678u32;
    let mut v12717: u32 = v12714.wrapping_add(2038836531u32);
    let mut v12718: u32 = v12717.wrapping_sub(v12716);
    let mut v12719: u32 = v12660 ^ v12678;
    let mut v12720: u32 = v12719 ^ 83564634u32;
    let mut v12721: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12720 as u64
    } else {
        (v12720 as u64)
            << (8 as u64 & 31 as u64)
            | v12720 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12722: u32 = v12702 ^ v12718;
    let mut v12723: u32 = v12722 ^ 94503948u32;
    let mut v12724: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12723 as u64
    } else {
        (v12723 as u64)
            << (16 as u64 & 31 as u64)
            | v12723 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12725: u32 = v12577 ^ v12721;
    let mut v12726: u32 = v12725 ^ v12724;
    let mut v12727: u32 = v12726 ^ v12523;
    let mut v12728: u64 = v12727 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5314, v12728);
    (*s).v12730 = v12597 as u32;
    (*s).v12731 = (*s).v12730 ^ 1303266905u32;
    let mut v12732: u32 = ((*s).v12731 as u64
        >> 16 as u64) as u32;
    let mut v12733: u32 = v12732 & 255u32;
    let mut v12734: u32 = v12733 ^ 160u32;
    let mut v12735: u32 = v12734 << 1 as u64;
    let mut v12736: u32 = v12735 & 98u32;
    let mut v12737: u32 = v12734.wrapping_add(24864305u32);
    let mut v12738: u32 = v12737.wrapping_sub(v12736);
    let mut v12739: u32 = v12738 ^ 1111221795u32;
    let mut v12740: u32 = v12739 << 1 as u64;
    let mut v12741: u32 = v12740 & 33554738u32;
    let mut v12742: u32 = v12739.wrapping_add(486551705u32);
    let mut v12743: u32 = v12742.wrapping_sub(v12741);
    let mut v12744: u64 = (*s).v12596 << 2 as u64;
    let mut v12745: u64 = v12744 & (1020 as u64);
    let mut v12746: u64 = v12745 ^ (536 as u64);
    let mut v12747: u64 = (*s).v12629.wrapping_add(v12746);
    let mut v12748: u64 = temari_payload_read_sized::<4>(ctx, v12747);
    let mut v12749: u64 = v12748 << 1 as u64;
    let mut v12750: u64 = v12749
        .wrapping_add(2293262426 as u64);
    let mut v12751: u64 = v12750
        & (4005836638 as u64);
    let mut v12752: u64 = v12748
        .wrapping_add(3149549532 as u64);
    let mut v12753: u64 = v12752.wrapping_sub(v12751);
    let mut v12754: u64 = v12753
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v41, v12754);
    let mut v12756: u32 = v12743 ^ 1581297751u32;
    let mut v12757: u64 = v12756 as u64;
    let mut v12758: u64 = v12757 << 2 as u64;
    let mut v12759: u64 = v12758.wrapping_add((*s).v12599);
    let mut v12760: u64 = temari_payload_read_sized::<4>(ctx, v12759);
    let mut v12761: u64 = v12760
        & (4294967295 as u64);
    (*s).v12762 = (*s)
        .v7
        .wrapping_add(18446744073709549056 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v12762, v12761);
    let mut v12764: u32 = v12760 as u32;
    let mut v12765: u32 = (v12764 as u64 >> 4 as u64)
        as u32;
    let mut v12766: u32 = v12765 & 203275924u32;
    let mut v12767: u32 = v12766 ^ 368656u32;
    let mut v12768: u32 = v12767 << 1 as u64;
    let mut v12769: u32 = v12768 & 405955872u32;
    let mut v12770: u32 = v12767.wrapping_add(3755684603u32);
    let mut v12771: u32 = v12770.wrapping_sub(v12769);
    let mut v12772: u64 = v12771 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6691, v12772);
    let mut v12774: u32 = v12626 ^ 56822556u32;
    let mut v12775: u32 = v12774 << 1 as u64;
    let mut v12776: u32 = v12775 & 100829382u32;
    let mut v12777: u32 = v12774.wrapping_add(1666143331u32);
    (*s).v12778 = v12777.wrapping_sub(v12776);
    let mut v12779: u64 = (*s).v12596 >> 14 as u64;
    let mut v12780: u64 = v12779 & (1020 as u64);
    let mut v12781: u64 = v12780 ^ (304 as u64);
    let mut v12782: u64 = (*s).v12599.wrapping_add(v12781);
    (*s).v12783 = temari_payload_read_sized::<4>(ctx, v12782);
    (*s).v12784 = (*s).v12783 & (4294967295 as u64);
    (*s).v12785 = (*s)
        .v7
        .wrapping_add(18446744073709549416 as u64);
    return 9 as u32;
}

