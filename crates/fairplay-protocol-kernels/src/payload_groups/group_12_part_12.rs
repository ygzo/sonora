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
pub(crate) unsafe fn temari_payload_block_40cd43_chunk_12(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_40cd43_state,
) -> u32 {
    let mut v17368: u64 = (*s).v17353.wrapping_add((*s).v17367);
    let mut v17369: u64 = v17368 << 2 as u64;
    let mut v17370: u64 = (*s)
        .v17315
        .wrapping_add(18140499246929929408 as u64);
    let mut v17371: u64 = v17370.wrapping_add(v17369);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17371);
    let mut v17373: u64 = temari_payload_read_sized::<4>(ctx, v17371);
    let mut v17374: u32 = v17373 as u32;
    let mut v17375: u32 = (*s).v17347 & 255u32;
    let mut v17376: u32 = v17375 ^ 154u32;
    let mut v17377: u32 = v17376 << 1 as u64;
    let mut v17378: u32 = v17377 & 406u32;
    let mut v17379: u32 = v17376.wrapping_add(1328508875u32);
    let mut v17380: u32 = v17379.wrapping_sub(v17378);
    let mut v17381: u32 = v17380 ^ 227405019u32;
    let mut v17382: u32 = v17381 << 1 as u64;
    let mut v17383: u32 = v17382 & 2214658462u32;
    let mut v17384: u32 = v17381.wrapping_add(1314685135u32);
    let mut v17385: u32 = v17384.wrapping_sub(v17383);
    let mut v17386: u64 = (*s).v17367
        ^ (5570214039225864 as u64);
    let mut v17387: u32 = (*s).v17366 << 1 as u64;
    let mut v17388: u32 = v17387 & 1975317486u32;
    let mut v17389: u64 = v17388 as u64;
    let mut v17390: u64 = v17386.wrapping_sub(v17389);
    let mut v17391: u32 = v17385 ^ 217973743u32;
    let mut v17392: u64 = v17391 as u64;
    let mut v17393: u64 = v17390.wrapping_add(v17392);
    let mut v17394: u64 = v17393 << 2 as u64;
    let mut v17395: u32 = (*s).v17269 & 255u32;
    let mut v17396: u32 = ((*s).v17269 as u64 >> 8 as u64)
        as u32;
    let mut v17397: u32 = v17396 & 255u32;
    let mut v17398: u64 = v17397 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3450, v17398);
    let mut v17400: u64 = v17371
        .wrapping_add(18424463217552648160 as u64);
    let mut v17401: u64 = v17400.wrapping_add(v17394);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17401);
    let mut v17403: u64 = temari_payload_read_sized::<4>(ctx, v17401);
    let mut v17404: u32 = v17403 as u32;
    let mut v17405: u64 = v17392
        ^ (2319532205871858436 as u64);
    let mut v17406: u64 = v17392 << 1 as u64;
    let mut v17407: u64 = v17406
        & (266074614 as u64);
    let mut v17408: u32 = ((*s).v17269 as u64
        >> 24 as u64) as u32;
    let mut v17409: u32 = v17408 ^ 46u32;
    let mut v17410: u64 = v17409 as u64;
    let mut v17411: u64 = v17405.wrapping_add(v17410);
    let mut v17412: u64 = v17411.wrapping_sub(v17407);
    let mut v17413: u64 = v17412 << 2 as u64;
    let mut v17414: u64 = v17401
        .wrapping_add(9168615250222117872 as u64);
    let mut v17415: u64 = v17414.wrapping_add(v17413);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17415);
    let mut v17417: u64 = temari_payload_read_sized::<4>(ctx, v17415);
    let mut v17418: u32 = v17417 as u32;
    let mut v17419: u32 = ((*s).v17337 as u64
        >> 16 as u64) as u32;
    let mut v17420: u32 = v17419 & 255u32;
    let mut v17421: u32 = v17420 ^ 92u32;
    let mut v17422: u32 = v17421 << 1 as u64;
    let mut v17423: u32 = v17422 & 280u32;
    let mut v17424: u32 = v17421.wrapping_add(2132613516u32);
    let mut v17425: u32 = v17424.wrapping_sub(v17423);
    let mut v17426: u32 = v17425 ^ 1067334092u32;
    let mut v17427: u32 = v17426 << 1 as u64;
    let mut v17428: u32 = v17427 & 2018u32;
    let mut v17429: u32 = v17426.wrapping_add(33870833u32);
    let mut v17430: u32 = v17429.wrapping_sub(v17428);
    let mut v17431: u32 = v17430 ^ 1116206050u32;
    let mut v17432: u64 = v17431 as u64;
    let mut v17433: u64 = v17432.wrapping_sub(v17410);
    let mut v17434: u64 = v17412.wrapping_add(v17433);
    let mut v17435: u64 = v17434 << 2 as u64;
    let mut v17436: u64 = v17435.wrapping_add(v17414);
    let mut v17437: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3522);
    let mut v17438: u32 = v17437 as u32;
    let mut v17439: u32 = (v17438 as u64 >> 8 as u64)
        as u32;
    let mut v17440: u32 = v17439 & 255u32;
    let mut v17441: u32 = v17440 ^ 28u32;
    let mut v17442: u32 = v17441 << 1 as u64;
    let mut v17443: u32 = v17442 & 438u32;
    let mut v17444: u32 = v17441.wrapping_add(2412971739u32);
    let mut v17445: u32 = v17444.wrapping_sub(v17443);
    let mut v17446: u32 = v17445 ^ 366154458u32;
    let mut v17447: u32 = v17446 << 1 as u64;
    let mut v17448: u32 = v17447 & 9764u32;
    let mut v17449: u32 = v17446.wrapping_add(1090720530u32);
    let mut v17450: u32 = v17449.wrapping_sub(v17448);
    let mut v17451: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17418 as u64
    } else {
        (v17418 as u64)
            << (8 as u64 & 31 as u64)
            | v17418 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17452: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3538);
    let mut v17453: u32 = v17452 as u32;
    let mut v17454: u32 = v17451 ^ v17453;
    let mut v17455: u64 = v17432
        ^ (1702382934360654081 as u64);
    let mut v17456: u64 = v17432 << 1 as u64;
    let mut v17457: u64 = v17456
        & (1266548220 as u64);
    let mut v17458: u64 = v17455.wrapping_sub(v17457);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17436);
    let mut v17460: u32 = v17450 ^ 3674408848u32;
    let mut v17461: u64 = v17460 as u64;
    let mut v17462: u64 = temari_payload_read_sized::<4>(ctx, v17436);
    let mut v17463: u32 = v17462 as u32;
    let mut v17464: u32 = v17454 ^ v17463;
    let mut v17465: u64 = v17458.wrapping_add(v17461);
    let mut v17466: u64 = v17465 << 2 as u64;
    let mut v17467: u64 = v17436
        .wrapping_add(11637212336266935292 as u64);
    let mut v17468: u64 = v17467.wrapping_add(v17466);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17468);
    let mut v17470: u64 = temari_payload_read_sized::<4>(ctx, v17468);
    let mut v17471: u32 = v17470 as u32;
    let mut v17472: u64 = v17461
        ^ (11332254835949632 as u64);
    let mut v17473: u64 = v17461 << 1 as u64;
    let mut v17474: u64 = v17473
        & (536838014 as u64);
    let mut v17475: u32 = (*s).v17323 ^ 25u32;
    let mut v17476: u32 = v17475 << 1 as u64;
    let mut v17477: u32 = v17476 & 188u32;
    let mut v17478: u32 = v17475.wrapping_add(2360100190u32);
    let mut v17479: u32 = v17478.wrapping_sub(v17477);
    let mut v17480: u32 = v17479 ^ 418153918u32;
    let mut v17481: u32 = v17480 << 1 as u64;
    let mut v17482: u32 = v17481 & 142640012u32;
    let mut v17483: u32 = v17480.wrapping_add(2390380998u32);
    let mut v17484: u32 = v17483.wrapping_sub(v17482);
    let mut v17485: u32 = (*s).v17337 & 255u32;
    let mut v17486: u32 = v17484 ^ 440046023u32;
    let mut v17487: u64 = v17486 as u64;
    let mut v17488: u64 = v17472.wrapping_add(v17487);
    let mut v17489: u64 = v17488.wrapping_sub(v17474);
    let mut v17490: u64 = v17489 << 2 as u64;
    let mut v17491: u64 = v17468
        .wrapping_add(18401415054365753088 as u64);
    let mut v17492: u64 = v17491.wrapping_add(v17490);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17492);
    let mut v17494: u64 = temari_payload_read_sized::<4>(ctx, v17492);
    let mut v17495: u64 = v17494
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v101, v17495);
    let mut v17497: u64 = v17487
        ^ (1152957256803955104 as u64);
    let mut v17498: u64 = v17487 << 1 as u64;
    let mut v17499: u64 = v17498
        & (2516294846 as u64);
    let mut v17500: u64 = v17497.wrapping_sub(v17499);
    let mut v17501: u32 = ((*s).v17337 as u64
        >> 24 as u64) as u32;
    let mut v17502: u32 = v17501 ^ 95u32;
    let mut v17503: u64 = v17502 as u64;
    let mut v17504: u64 = v17500.wrapping_add(v17503);
    let mut v17505: u64 = v17504 << 2 as u64;
    let mut v17506: u64 = v17505
        .wrapping_add(13834915046493731200 as u64);
    let mut v17507: u64 = v17506.wrapping_add(v17492);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17507);
    let mut v17509: u64 = temari_payload_read_sized::<4>(ctx, v17507);
    let mut v17510: u32 = v17509 as u32;
    let mut v17511: u64 = v17503
        ^ (3494804396150228598 as u64);
    let mut v17512: u32 = v17502 << 1 as u64;
    let mut v17513: u32 = v17512 & 274u32;
    let mut v17514: u64 = v17513 as u64;
    let mut v17515: u64 = v17511.wrapping_sub(v17514);
    let mut v17516: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3522);
    let mut v17517: u32 = v17516 as u32;
    let mut v17518: u32 = (v17517 as u64 >> 16 as u64)
        as u32;
    let mut v17519: u32 = v17518 & 255u32;
    let mut v17520: u32 = v17519 ^ 38u32;
    let mut v17521: u32 = v17520 << 1 as u64;
    let mut v17522: u32 = v17521 & 6u32;
    let mut v17523: u32 = v17520.wrapping_add(1414607619u32);
    let mut v17524: u32 = v17523.wrapping_sub(v17522);
    let mut v17525: u32 = v17524 ^ 336671287u32;
    let mut v17526: u32 = v17525 << 1 as u64;
    let mut v17527: u32 = v17526 & 2147499106u32;
    let mut v17528: u32 = v17525.wrapping_add(1913830961u32);
    let mut v17529: u32 = v17528.wrapping_sub(v17527);
    let mut v17530: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3554);
    let mut v17531: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3546);
    let mut v17532: u64 = v17531 ^ v17530;
    let mut v17533: u32 = v17532 as u32;
    let mut v17534: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17510 as u64
    } else {
        (v17510 as u64)
            << (8 as u64 & 31 as u64)
            | v17510 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17535: u32 = v17534 ^ v17533;
    let mut v17536: u32 = v17529 ^ 844283707u32;
    let mut v17537: u64 = v17536 as u64;
    let mut v17538: u64 = v17515.wrapping_add(v17537);
    let mut v17539: u64 = v17538 << 2 as u64;
    let mut v17540: u64 = v17507
        .wrapping_add(4467526489108637224 as u64);
    let mut v17541: u64 = v17540.wrapping_add(v17539);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17541);
    let mut v17543: u64 = temari_payload_read_sized::<4>(ctx, v17541);
    let mut v17544: u32 = v17543 as u32;
    let mut v17545: u32 = v17535 ^ v17544;
    let mut v17546: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17374 as u64
    } else {
        (v17374 as u64)
            << (24 as u64 & 31 as u64)
            | v17374 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17547: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17471 as u64
    } else {
        (v17471 as u64)
            << (24 as u64 & 31 as u64)
            | v17471 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17548: u64 = temari_payload_read_sized::<4>(ctx, (*s).v146);
    let mut v17549: u32 = v17548 as u32;
    let mut v17550: u32 = v17464 ^ v17547;
    let mut v17551: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3466);
    let mut v17552: u32 = v17551 as u32;
    let mut v17553: u32 = v17552 ^ 118u32;
    let mut v17554: u32 = v17553 << 1 as u64;
    let mut v17555: u32 = v17554 & 212u32;
    let mut v17556: u32 = v17553.wrapping_add(1659210090u32);
    let mut v17557: u32 = v17556.wrapping_sub(v17555);
    let mut v17558: u32 = v17557 ^ 577096170u32;
    let mut v17559: u32 = v17558 << 1 as u64;
    let mut v17560: u32 = v17559 & 2164263528u32;
    let mut v17561: u32 = v17558.wrapping_add(2059441460u32);
    let mut v17562: u32 = v17561.wrapping_sub(v17560);
    let mut v17563: u64 = v17537
        ^ (2305845260859212104 as u64);
    let mut v17564: u64 = v17537 << 1 as u64;
    let mut v17565: u64 = v17564
        & (2129657198 as u64);
    let mut v17566: u64 = v17563.wrapping_sub(v17565);
    let mut v17567: u32 = v17562 ^ 977327392u32;
    let mut v17568: u64 = v17567 as u64;
    let mut v17569: u64 = v17566.wrapping_add(v17568);
    let mut v17570: u64 = v17569 << 2 as u64;
    let mut v17571: u64 = v17541
        .wrapping_add(9223363030272703200 as u64);
    let mut v17572: u64 = v17571.wrapping_add(v17570);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17572);
    let mut v17574: u64 = temari_payload_read_sized::<4>(ctx, v17572);
    let mut v17575: u32 = v17574 as u32;
    let mut v17576: u32 = v17395 ^ 197u32;
    let mut v17577: u32 = v17576 << 1 as u64;
    let mut v17578: u32 = v17577 & 180u32;
    let mut v17579: u32 = v17576.wrapping_add(2972794458u32);
    let mut v17580: u32 = v17579.wrapping_sub(v17578);
    let mut v17581: u32 = v17580 ^ 812715614u32;
    let mut v17582: u32 = v17581 << 1 as u64;
    let mut v17583: u32 = v17582 & 33564560u32;
    let mut v17584: u32 = v17581.wrapping_add(3541031880u32);
    let mut v17585: u32 = v17584.wrapping_sub(v17583);
    let mut v17586: u64 = v17568
        ^ (3470023873668392204 as u64);
    let mut v17587: u64 = v17568 << 1 as u64;
    let mut v17588: u64 = v17587
        & (8585590246 as u64);
    let mut v17589: u32 = v17585 ^ 1380969320u32;
    let mut v17590: u64 = v17589 as u64;
    let mut v17591: u64 = v17586.wrapping_add(v17590);
    let mut v17592: u64 = v17591.wrapping_sub(v17588);
    let mut v17593: u64 = v17592 << 2 as u64;
    let mut v17594: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17575 as u64
    } else {
        (v17575 as u64)
            << (24 as u64 & 31 as u64)
            | v17575 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17595: u32 = v17545 ^ v17594;
    let mut v17596: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3522);
    let mut v17597: u64 = v17572
        .wrapping_add(4566648579035982800 as u64);
    let mut v17598: u64 = v17597.wrapping_add(v17593);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17598);
    let mut v17600: u64 = temari_payload_read_sized::<4>(ctx, v17598);
    let mut v17601: u64 = v17600
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v146, v17601);
    let mut v17603: u64 = v17590
        ^ (3551090805852936209 as u64);
    let mut v17604: u64 = v17590 << 1 as u64;
    let mut v17605: u64 = v17604
        & (4294299612 as u64);
    let mut v17606: u64 = v17603.wrapping_sub(v17605);
    let mut v17607: u64 = v17596 >> 24 as u64;
    let mut v17608: u64 = v17607 & (255 as u64);
    let mut v17609: u64 = v17608 ^ (215 as u64);
    let mut v17610: u64 = v17606.wrapping_add(v17609);
    let mut v17611: u64 = v17610 << 2 as u64;
    let mut v17612: u64 = v17611
        .wrapping_add(4242380850297806780 as u64);
    let mut v17613: u64 = v17612.wrapping_add(v17598);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17613);
    let mut v17615: u64 = temari_payload_read_sized::<4>(ctx, v17613);
    let mut v17616: u32 = v17615 as u32;
    let mut v17617: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3803);
    let mut v17618: u32 = v17617 as u32;
    let mut v17619: u32 = (v17618 as u64 >> 16 as u64)
        as u32;
    let mut v17620: u32 = v17619 & 255u32;
    let mut v17621: u32 = v17620 ^ 130u32;
    let mut v17622: u32 = v17621 << 1 as u64;
    let mut v17623: u32 = v17622 & 156u32;
    let mut v17624: u32 = v17621.wrapping_add(3562795342u32);
    let mut v17625: u32 = v17624.wrapping_sub(v17623);
    let mut v17626: u32 = v17625 ^ 1817964556u32;
    let mut v17627: u32 = v17626 << 1 as u64;
    let mut v17628: u32 = v17627 & 1073745368u32;
    let mut v17629: u32 = v17626.wrapping_add(665585388u32);
    let mut v17630: u32 = v17629.wrapping_sub(v17628);
    let mut v17631: u32 = v17630 ^ 2678851452u32;
    let mut v17632: u64 = v17631 as u64;
    let mut v17633: u64 = v17632 << 2 as u64;
    let mut v17634: u64 = v17609 << 2 as u64;
    let mut v17635: u64 = v17613.wrapping_sub(v17634);
    let mut v17636: u64 = v17635.wrapping_add(v17633);
    let mut v17637: u64 = v17632
        ^ (2666152969787966312 as u64);
    let mut v17638: u64 = v17632 << 1 as u64;
    let mut v17639: u64 = v17638
        & (3990812974 as u64);
    let mut v17640: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3450);
    let mut v17641: u32 = v17640 as u32;
    let mut v17642: u32 = v17641 ^ 5u32;
    let mut v17643: u32 = v17642 << 1 as u64;
    let mut v17644: u32 = v17643 & 4294967250u32;
    let mut v17645: u32 = v17642.wrapping_add(1540322281u32);
    let mut v17646: u32 = v17645.wrapping_sub(v17644);
    let mut v17647: u32 = v17646 ^ 445805026u32;
    let mut v17648: u32 = v17647 << 1 as u64;
    let mut v17649: u32 = v17648 & 2191539082u32;
    let mut v17650: u32 = v17647.wrapping_add(2144370117u32);
    let mut v17651: u32 = v17650.wrapping_sub(v17649);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17636);
    let mut v17653: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17616 as u64
    } else {
        (v17616 as u64)
            << (8 as u64 & 31 as u64)
            | v17616 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17654: u64 = temari_payload_read_sized::<4>(ctx, v17636);
    let mut v17655: u32 = v17654 as u32;
    let mut v17656: u32 = v17651 ^ 1049460485u32;
    let mut v17657: u64 = v17656 as u64;
    let mut v17658: u64 = v17637.wrapping_add(v17657);
    let mut v17659: u64 = v17658.wrapping_sub(v17639);
    let mut v17660: u64 = v17659 << 2 as u64;
    let mut v17661: u64 = v17636
        .wrapping_add(7782132194557686368 as u64);
    let mut v17662: u64 = v17661.wrapping_add(v17660);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17662);
    let mut v17664: u64 = temari_payload_read_sized::<4>(ctx, v17662);
    let mut v17665: u32 = v17664 as u32;
    let mut v17666: u32 = v17485 ^ 54u32;
    let mut v17667: u32 = v17666 << 1 as u64;
    let mut v17668: u32 = v17667 & 382u32;
    let mut v17669: u32 = v17666.wrapping_add(1858310591u32);
    let mut v17670: u32 = v17669.wrapping_sub(v17668);
    let mut v17671: u32 = v17670 ^ 479448446u32;
    let mut v17672: u32 = v17671 << 1 as u64;
    let mut v17673: u32 = v17672 & 1686112964u32;
    let mut v17674: u32 = v17671.wrapping_add(1053140322u32);
    let mut v17675: u32 = v17674.wrapping_sub(v17673);
    let mut v17676: u64 = v17657
        ^ (293402551863771648 as u64);
    let mut v17677: u64 = v17657 << 1 as u64;
    let mut v17678: u64 = v17677
        & (8588819454 as u64);
    let mut v17679: u32 = v17675 ^ 1284897088u32;
    let mut v17680: u64 = v17679 as u64;
    let mut v17681: u64 = v17676.wrapping_add(v17680);
    let mut v17682: u64 = v17681.wrapping_sub(v17678);
    let mut v17683: u64 = v17682 << 2 as u64;
    let mut v17684: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17404 as u64
    } else {
        (v17404 as u64)
            << (16 as u64 & 31 as u64)
            | v17404 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17685: u32 = v17684 ^ v17546;
    let mut v17686: u32 = v17685 ^ v17549;
    let mut v17687: u64 = v17686 as u64;
    let mut v17688: u64 = v17683
        .wrapping_add(17273133866254465024 as u64);
    let mut v17689: u64 = v17688.wrapping_add(v17662);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17689);
    temari_payload_write_sized::<4>(ctx, (*s).v3803, v17687);
    let mut v17692: u32 = v17686 & 255u32;
    let mut v17693: u32 = v17686 << 1 as u64;
    let mut v17694: u32 = (v17686 as u64 >> 8 as u64)
        as u32;
    let mut v17695: u32 = v17694 & 255u32;
    let mut v17696: u64 = v17695 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3522, v17696);
    let mut v17698: u64 = temari_payload_read_sized::<4>(ctx, v17689);
    let mut v17699: u32 = v17698 as u32;
    let mut v17700: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17665 as u64
    } else {
        (v17665 as u64)
            << (24 as u64 & 31 as u64)
            | v17665 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17701: u32 = v17700 << 1 as u64;
    let mut v17702: u32 = v17701 & 413854790u32;
    let mut v17703: u32 = v17700.wrapping_add(206927395u32);
    let mut v17704: u32 = v17703.wrapping_sub(v17702);
    let mut v17705: u64 = temari_payload_read_sized::<4>(ctx, (*s).v146);
    let mut v17706: u32 = v17705 as u32;
    let mut v17707: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17706 as u64
    } else {
        (v17706 as u64)
            << (16 as u64 & 31 as u64)
            | v17706 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17708: u32 = v17653 ^ v17655;
    let mut v17709: u32 = v17708 ^ v17704;
    let mut v17710: u32 = v17709 ^ 206927395u32;
    let mut v17711: u32 = (if 29 as u64
        & 31 as u64 == 0 as u64
    {
        v17710 as u64
    } else {
        (v17710 as u64)
            << (29 as u64 & 31 as u64)
            | v17710 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        29 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17712: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v17699 as u64
    } else {
        (v17699 as u64)
            << (13 as u64 & 31 as u64)
            | v17699 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17713: u32 = v17595 ^ v17707;
    let mut v17714: u64 = v17680
        ^ (63706253503381666 as u64);
    let mut v17715: u64 = v17680 << 1 as u64;
    let mut v17716: u64 = v17715
        & (4226514618 as u64);
    let mut v17717: u64 = v17714.wrapping_sub(v17716);
    let mut v17718: u64 = v17717 << 2 as u64;
    let mut v17719: u64 = temari_payload_read_sized::<8>(ctx, (*s).v101);
    let mut v17720: u32 = v17719 as u32;
    let mut v17721: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17720 as u64
    } else {
        (v17720 as u64)
            << (16 as u64 & 31 as u64)
            | v17720 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17722: u64 = v17718
        .wrapping_add(18191919059696024952 as u64);
    let mut v17723: u64 = v17722.wrapping_add(v17689);
    let mut v17724: u32 = v17712 ^ v17711;
    let mut v17725: u32 = v17724 ^ 1729501405u32;
    let mut v17726: u32 = (if 3 as u64
        & 31 as u64 == 0 as u64
    {
        v17725 as u64
    } else {
        (v17725 as u64)
            << (3 as u64 & 31 as u64)
            | v17725 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        3 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17727: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3562);
    let mut v17728: u32 = v17727 as u32;
    let mut v17729: u32 = v17726 ^ v17728;
    let mut v17730: u32 = v17550 ^ v17721;
    let mut v17731: u32 = (v17686 as u64 >> 22 as u64)
        as u32;
    let mut v17732: u32 = v17731 & 1020u32;
    let mut v17733: u32 = v17732 ^ 156u32;
    let mut v17734: u64 = v17733 as u64;
    let mut v17735: u64 = v17723.wrapping_add(v17734);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17735);
    let mut v17737: u32 = (v17730 as u64 >> 16 as u64)
        as u32;
    let mut v17738: u32 = v17737 & 255u32;
    let mut v17739: u32 = v17738 ^ 109u32;
    let mut v17740: u32 = v17739 << 1 as u64;
    let mut v17741: u32 = v17740 & 428u32;
    let mut v17742: u32 = v17739.wrapping_add(1163326166u32);
    let mut v17743: u32 = v17742.wrapping_sub(v17741);
    let mut v17744: u64 = temari_payload_read_sized::<4>(ctx, v17735);
    let mut v17745: u32 = v17744 as u32;
    let mut v17746: u32 = v17743 ^ 368241492u32;
    let mut v17747: u32 = v17746 << 1 as u64;
    let mut v17748: u32 = v17747 & 17309926u32;
    let mut v17749: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17745 as u64
    } else {
        (v17745 as u64)
            << (8 as u64 & 31 as u64)
            | v17745 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17750: u32 = v17746.wrapping_add(584938611u32);
    let mut v17751: u32 = v17750.wrapping_sub(v17748);
    let mut v17752: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3589);
    let mut v17753: u32 = v17752 as u32;
    let mut v17754: u32 = v17749 ^ v17753;
    let mut v17755: u32 = (v17713 as u64 >> 8 as u64)
        as u32;
    let mut v17756: u32 = v17755 & 255u32;
    let mut v17757: u32 = v17756 ^ 91u32;
    let mut v17758: u32 = v17757 << 1 as u64;
    let mut v17759: u32 = v17758 & 434u32;
    let mut v17760: u32 = v17757.wrapping_add(927802329u32);
    let mut v17761: u32 = v17760.wrapping_sub(v17759);
    let mut v17762: u32 = v17761 ^ 134163929u32;
    let mut v17763: u32 = v17762 << 1 as u64;
    let mut v17764: u32 = v17763 & 17043028u32;
    let mut v17765: u32 = v17762.wrapping_add(8816426u32);
    let mut v17766: u32 = v17765.wrapping_sub(v17764);
    let mut v17767: u32 = v17751 ^ 1920560434u32;
    let mut v17768: u64 = v17767 as u64;
    let mut v17769: u64 = v17768 << 2 as u64;
    let mut v17770: u64 = v17769.wrapping_add(v17723);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17770);
    let mut v17772: u64 = temari_payload_read_sized::<4>(ctx, v17770);
    let mut v17773: u32 = v17772 as u32;
    let mut v17774: u32 = v17754 ^ v17773;
    let mut v17775: u64 = v17768
        ^ (2748462478974419336 as u64);
    let mut v17776: u64 = v17768 << 1 as u64;
    let mut v17777: u64 = v17776
        & (3967483118 as u64);
    let mut v17778: u32 = v17766 ^ 808749400u32;
    let mut v17779: u64 = v17778 as u64;
    let mut v17780: u64 = v17768.wrapping_add(v17779);
    let mut v17781: u64 = v17780.wrapping_add(v17775);
    let mut v17782: u64 = v17781.wrapping_sub(v17777);
    let mut v17783: u64 = v17782 << 2 as u64;
    let mut v17784: u64 = v17723
        .wrapping_add(7452894157811874272 as u64);
    let mut v17785: u64 = v17784.wrapping_add(v17783);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17785);
    let mut v17787: u64 = temari_payload_read_sized::<4>(ctx, v17785);
    let mut v17788: u64 = v17787
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3450, v17788);
    let mut v17790: u64 = v17779
        ^ (288815801669025874 as u64);
    let mut v17791: u64 = v17779 << 1 as u64;
    let mut v17792: u64 = v17791
        & (4294901594 as u64);
    let mut v17793: u32 = v17729 & 255u32;
    let mut v17794: u32 = v17793 ^ 197u32;
    let mut v17795: u32 = v17794 << 1 as u64;
    let mut v17796: u32 = v17795 & 400u32;
    let mut v17797: u32 = v17794.wrapping_add(20471752u32);
    let mut v17798: u32 = v17797.wrapping_sub(v17796);
    let mut v17799: u32 = v17798 ^ 69816584u32;
    let mut v17800: u32 = v17799 << 1 as u64;
    let mut v17801: u32 = v17800 & 170035846u32;
    let mut v17802: u32 = v17799.wrapping_add(89474371u32);
    let mut v17803: u32 = v17802.wrapping_sub(v17801);
    let mut v17804: u32 = v17803 ^ 4475712u32;
    let mut v17805: u64 = v17804 as u64;
    let mut v17806: u64 = v17790.wrapping_add(v17805);
    let mut v17807: u64 = v17806.wrapping_sub(v17792);
    let mut v17808: u64 = v17807 << 2 as u64;
    let mut v17809: u64 = v17805
        ^ (865843846758540296 as u64);
    let mut v17810: u64 = v17805 << 1 as u64;
    let mut v17811: u64 = v17810
        & (3053434862 as u64);
    let mut v17812: u64 = v17808
        .wrapping_add(17291480867033448120 as u64);
    let mut v17813: u64 = v17812.wrapping_add(v17785);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17813);
    let mut v17815: u32 = (v17730 as u64 >> 24 as u64)
        as u32;
    let mut v17816: u32 = v17815 ^ 49u32;
    let mut v17817: u64 = v17816 as u64;
    let mut v17818: u64 = v17809.wrapping_add(v17817);
    let mut v17819: u64 = v17818.wrapping_sub(v17811);
    let mut v17820: u64 = v17819 << 2 as u64;
    let mut v17821: u64 = v17820
        .wrapping_add(14983368686675390432 as u64);
    let mut v17822: u64 = v17821.wrapping_add(v17813);
    let mut v17823: u64 = temari_payload_read_sized::<4>(ctx, v17813);
    let mut v17824: u64 = v17823
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v146, v17824);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17822);
    let mut v17827: u64 = temari_payload_read_sized::<4>(ctx, v17822);
    let mut v17828: u32 = v17827 as u32;
    let mut v17829: u64 = v17817
        ^ (2305950401792313608 as u64);
    let mut v17830: u32 = v17816 << 1 as u64;
    let mut v17831: u32 = v17830 & 494u32;
    let mut v17832: u64 = v17831 as u64;
    let mut v17833: u64 = v17829.wrapping_sub(v17832);
    let mut v17834: u32 = (v17713 as u64 >> 16 as u64)
        as u32;
    let mut v17835: u32 = v17834 & 255u32;
    let mut v17836: u32 = v17835 ^ 151u32;
    let mut v17837: u32 = v17836 << 1 as u64;
    let mut v17838: u32 = v17837 & 210u32;
    let mut v17839: u32 = v17836.wrapping_add(4108118121u32);
    let mut v17840: u32 = v17839.wrapping_sub(v17838);
    let mut v17841: u32 = v17840 ^ 1951983820u32;
    let mut v17842: u32 = v17841 << 1 as u64;
    let mut v17843: u32 = v17842 & 17305840u32;
    let mut v17844: u32 = v17841.wrapping_add(3116853368u32);
    let mut v17845: u32 = v17844.wrapping_sub(v17843);
    let mut v17846: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3581);
    let mut v17847: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3573);
    let mut v17848: u64 = v17847 ^ v17846;
    let mut v17849: u32 = v17848 as u32;
    let mut v17850: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17828 as u64
    } else {
        (v17828 as u64)
            << (8 as u64 & 31 as u64)
            | v17828 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17851: u32 = v17850 ^ v17849;
    let mut v17852: u32 = v17845 ^ 960718960u32;
    let mut v17853: u64 = v17852 as u64;
    let mut v17854: u64 = v17833.wrapping_add(v17853);
    let mut v17855: u64 = v17854 << 2 as u64;
    let mut v17856: u64 = v17855
        .wrapping_add(9222942466540297184 as u64);
    let mut v17857: u64 = v17856.wrapping_add(v17822);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17857);
    let mut v17859: u64 = temari_payload_read_sized::<4>(ctx, v17857);
    let mut v17860: u32 = v17859 as u32;
    let mut v17861: u32 = v17851 ^ v17860;
    let mut v17862: u64 = v17861 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3581, v17862);
    let mut v17864: u32 = v17730 & 255u32;
    let mut v17865: u32 = v17730 << 1 as u64;
    let mut v17866: u32 = (v17730 as u64 >> 8 as u64)
        as u32;
    let mut v17867: u32 = v17866 & 255u32;
    let mut v17868: u64 = v17867 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3466, v17868);
    let mut v17870: u32 = (v17729 as u64 >> 8 as u64)
        as u32;
    let mut v17871: u32 = v17870 & 255u32;
    let mut v17872: u32 = v17871 ^ 178u32;
    let mut v17873: u32 = v17872 << 1 as u64;
    let mut v17874: u32 = v17873 & 316u32;
    let mut v17875: u32 = v17872.wrapping_add(286366u32);
    let mut v17876: u32 = v17875.wrapping_sub(v17874);
    let mut v17877: u32 = v17876 ^ 7722u32;
    let mut v17878: u32 = v17877 << 1 as u64;
    let mut v17879: u32 = v17878 & 34420u32;
    let mut v17880: u32 = v17877.wrapping_add(657711930u32);
    let mut v17881: u32 = v17880.wrapping_sub(v17879);
    let mut v17882: u64 = v17853
        ^ (288285351750930464 as u64);
    let mut v17883: u64 = v17853 << 1 as u64;
    let mut v17884: u64 = v17883
        & (4259307454 as u64);
    let mut v17885: u64 = v17882.wrapping_sub(v17884);
    let mut v17886: u32 = v17881 ^ 657957683u32;
    let mut v17887: u64 = v17886 as u64;
    let mut v17888: u64 = v17885.wrapping_add(v17887);
    let mut v17889: u64 = v17888 << 2 as u64;
    let mut v17890: u64 = v17889
        .wrapping_add(17293602666705829760 as u64);
    let mut v17891: u64 = v17890.wrapping_add(v17857);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17891);
    let mut v17893: u64 = temari_payload_read_sized::<4>(ctx, v17891);
    let mut v17894: u32 = v17893 as u32;
    let mut v17895: u64 = v17887
        ^ (3543000360589492225 as u64);
    let mut v17896: u64 = v17887 << 1 as u64;
    let mut v17897: u64 = v17896
        & (670498812 as u64);
    let mut v17898: u32 = v17692 ^ 4u32;
    let mut v17899: u32 = v17693 & 20u32;
    let mut v17900: u32 = v17898.wrapping_sub(v17899);
    let mut v17901: u32 = v17900.wrapping_add(124239626u32);
    let mut v17902: u32 = v17901 ^ 55951160u32;
    let mut v17903: u32 = v17902 << 1 as u64;
    let mut v17904: u32 = v17903 & 140870164u32;
    let mut v17905: u32 = v17902.wrapping_add(100647178u32);
    let mut v17906: u32 = v17905.wrapping_sub(v17904);
    let mut v17907: u32 = v17906 ^ 30261518u32;
    let mut v17908: u64 = v17907 as u64;
    let mut v17909: u64 = v17895.wrapping_add(v17908);
    let mut v17910: u64 = v17909.wrapping_sub(v17897);
    let mut v17911: u64 = v17910 << 2 as u64;
    let mut v17912: u64 = v17911
        .wrapping_add(4274742631351582716 as u64);
    let mut v17913: u64 = v17912.wrapping_add(v17891);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17913);
    let mut v17915: u64 = temari_payload_read_sized::<4>(ctx, v17913);
    let mut v17916: u64 = v17915
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v101, v17916);
    let mut v17918: u64 = v17908
        ^ (2440951032722752544 as u64);
    let mut v17919: u64 = v17908 << 1 as u64;
    let mut v17920: u64 = v17919
        & (3638556606 as u64);
    let mut v17921: u64 = v17918.wrapping_sub(v17920);
    let mut v17922: u64 = v17921 << 2 as u64;
    let mut v17923: u64 = v17922
        .wrapping_add(8682939942818541440 as u64);
    let mut v17924: u64 = v17923.wrapping_add(v17913);
    let mut v17925: u32 = (v17713 as u64 >> 22 as u64)
        as u32;
    let mut v17926: u32 = v17925 & 1020u32;
    let mut v17927: u32 = v17926 ^ 220u32;
    let mut v17928: u64 = v17927 as u64;
    let mut v17929: u64 = v17924.wrapping_add(v17928);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17929);
    let mut v17931: u32 = (v17729 as u64 >> 16 as u64)
        as u32;
    let mut v17932: u32 = v17931 & 255u32;
    let mut v17933: u32 = v17932 ^ 226u32;
    let mut v17934: u32 = v17933 << 1 as u64;
    let mut v17935: u32 = v17934 & 374u32;
    let mut v17936: u32 = v17933.wrapping_add(3855311547u32);
    let mut v17937: u32 = v17936.wrapping_sub(v17935);
    let mut v17938: u32 = v17937 ^ 1540051640u32;
    let mut v17939: u32 = v17938 << 1 as u64;
    let mut v17940: u32 = v17939 & 1409294664u32;
    let mut v17941: u32 = v17938.wrapping_add(705517732u32);
    let mut v17942: u32 = v17941.wrapping_sub(v17940);
    let mut v17943: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3605);
    let mut v17944: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3597);
    let mut v17945: u64 = v17944 ^ v17943;
    let mut v17946: u32 = v17945 as u32;
    let mut v17947: u64 = temari_payload_read_sized::<4>(ctx, v17929);
    let mut v17948: u32 = v17947 as u32;
    let mut v17949: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17948 as u64
    } else {
        (v17948 as u64)
            << (8 as u64 & 31 as u64)
            | v17948 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17950: u32 = v17949 ^ v17946;
    let mut v17951: u32 = v17942 ^ 2483906664u32;
    let mut v17952: u64 = v17951 as u64;
    let mut v17953: u64 = v17952 << 2 as u64;
    let mut v17954: u64 = v17924.wrapping_add(v17953);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17954);
    let mut v17956: u64 = temari_payload_read_sized::<4>(ctx, v17954);
    let mut v17957: u32 = v17956 as u32;
    let mut v17958: u32 = v17950 ^ v17957;
    let mut v17959: u64 = v17958 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3605, v17959);
    let mut v17961: u64 = v17952
        ^ (1237927566054009236 as u64);
    let mut v17962: u64 = v17952 << 1 as u64;
    let mut v17963: u64 = v17962
        & (4284460246 as u64);
    let mut v17964: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3522);
    let mut v17965: u32 = v17964 as u32;
    let mut v17966: u32 = v17965 ^ 105u32;
    let mut v17967: u32 = v17966 << 1 as u64;
    let mut v17968: u32 = v17967 & 154u32;
    let mut v17969: u32 = v17966.wrapping_add(2897985101u32);
    let mut v17970: u32 = v17969.wrapping_sub(v17968);
    let mut v17971: u32 = v17970 ^ 781921285u32;
    let mut v17972: u32 = v17971 << 1 as u64;
    let mut v17973: u32 = v17972 & 74622u32;
    let mut v17974: u32 = v17971.wrapping_add(2781803967u32);
    let mut v17975: u32 = v17974.wrapping_sub(v17973);
    let mut v17976: u32 = v17975 ^ 669935407u32;
    let mut v17977: u64 = v17976 as u64;
    let mut v17978: u64 = v17961.wrapping_add(v17952);
    let mut v17979: u64 = v17978.wrapping_sub(v17963);
    let mut v17980: u64 = v17979.wrapping_add(v17977);
    let mut v17981: u64 = v17980 << 2 as u64;
    let mut v17982: u64 = v17924
        .wrapping_add(13495033809493514672 as u64);
    let mut v17983: u64 = v17982.wrapping_add(v17981);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v17983);
    let mut v17985: u64 = temari_payload_read_sized::<4>(ctx, v17983);
    let mut v17986: u32 = v17985 as u32;
    let mut v17987: u32 = v17864 ^ 128u32;
    let mut v17988: u32 = v17865 & 112u32;
    let mut v17989: u32 = v17987.wrapping_sub(v17988);
    let mut v17990: u32 = v17989.wrapping_add(1181569336u32);
    let mut v17991: u32 = v17990 ^ 644546850u32;
    let mut v17992: u32 = v17991 << 1 as u64;
    let mut v17993: u32 = v17992 & 277524u32;
    let mut v17994: u32 = v17991.wrapping_add(91364874u32);
    let mut v17995: u32 = v17994.wrapping_sub(v17993);
    let mut v17996: u64 = v17977
        ^ (1747610519241635736 as u64);
    let mut v17997: u64 = v17977 << 1 as u64;
    let mut v17998: u64 = v17997
        & (8149242062 as u64);
    let mut v17999: u32 = v17995 ^ 1702120970u32;
    let mut v18000: u64 = v17999 as u64;
    let mut v18001: u64 = v17996.wrapping_add(v18000);
    let mut v18002: u64 = v18001.wrapping_sub(v17998);
    let mut v18003: u64 = v18002 << 2 as u64;
    let mut v18004: u64 = v18000
        ^ (2025072860595235072 as u64);
    let mut v18005: u32 = v17999 << 1 as u64;
    let mut v18006: u32 = v18005 & 1474276862u32;
    let mut v18007: u64 = v18006 as u64;
    let mut v18008: u64 = v17983
        .wrapping_add(11456301996743008672 as u64);
    let mut v18009: u64 = v18008.wrapping_add(v18003);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18009);
    let mut v18011: u32 = (v17729 as u64 >> 24 as u64)
        as u32;
    let mut v18012: u32 = v18011 ^ 119u32;
    let mut v18013: u64 = v18012 as u64;
    let mut v18014: u64 = v18004.wrapping_add(v18013);
    let mut v18015: u64 = v18014.wrapping_sub(v18007);
    let mut v18016: u64 = v18015 << 2 as u64;
    let mut v18017: u64 = v18016
        .wrapping_add(10346452631328611328 as u64);
    let mut v18018: u64 = v18017.wrapping_add(v18009);
    let mut v18019: u64 = temari_payload_read_sized::<4>(ctx, v18009);
    let mut v18020: u32 = v18019 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18018);
    let mut v18022: u64 = temari_payload_read_sized::<4>(ctx, v18018);
    let mut v18023: u32 = v18022 as u32;
    let mut v18024: u64 = v18013
        ^ (1443704982875496788 as u64);
    let mut v18025: u32 = v18012 << 1 as u64;
    let mut v18026: u32 = v18025 & 342u32;
    let mut v18027: u64 = v18026 as u64;
    let mut v18028: u64 = v18024.wrapping_sub(v18027);
    let mut v18029: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3803);
    let mut v18030: u32 = v18029 as u32;
    let mut v18031: u32 = (v18030 as u64 >> 16 as u64)
        as u32;
    let mut v18032: u32 = v18031 & 255u32;
    let mut v18033: u32 = v18032 ^ 186u32;
    let mut v18034: u32 = v18033 << 1 as u64;
    let mut v18035: u32 = v18034 & 140u32;
    let mut v18036: u32 = v18033.wrapping_add(949736774u32);
    let mut v18037: u32 = v18036.wrapping_sub(v18035);
    let mut v18038: u32 = v18037 ^ 143316806u32;
    let mut v18039: u32 = v18038 << 1 as u64;
    let mut v18040: u32 = v18039 & 537003864u32;
    let mut v18041: u32 = v18038.wrapping_add(1558926252u32);
    let mut v18042: u32 = v18041.wrapping_sub(v18040);
    let mut v18043: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18023 as u64
    } else {
        (v18023 as u64)
            << (8 as u64 & 31 as u64)
            | v18023 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18044: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3613);
    let mut v18045: u32 = v18044 as u32;
    let mut v18046: u32 = v18043 ^ v18045;
    let mut v18047: u32 = v18042 ^ 1828344236u32;
    let mut v18048: u64 = v18047 as u64;
    let mut v18049: u64 = v18028.wrapping_add(v18048);
    let mut v18050: u64 = v18049 << 2 as u64;
    let mut v18051: u64 = v18018
        .wrapping_add(12671924142207564464 as u64);
    let mut v18052: u64 = v18051.wrapping_add(v18050);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18052);
    let mut v18054: u64 = temari_payload_read_sized::<4>(ctx, v18052);
    let mut v18055: u32 = v18054 as u32;
    let mut v18056: u32 = v18046 ^ v18055;
    let mut v18057: u32 = v17713 & 255u32;
    let mut v18058: u64 = v18048
        ^ (3458782141003878410 as u64);
    let mut v18059: u64 = v18048 << 1 as u64;
    let mut v18060: u64 = v18059
        & (872374250 as u64);
    let mut v18061: u64 = v18058.wrapping_sub(v18060);
    let mut v18062: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3466);
    let mut v18063: u32 = v18062 as u32;
    let mut v18064: u32 = v18063 ^ 209u32;
    let mut v18065: u32 = v18064 << 1 as u64;
    let mut v18066: u32 = v18065 & 4294967202u32;
    let mut v18067: u32 = v18064.wrapping_add(703322833u32);
    let mut v18068: u32 = v18067.wrapping_sub(v18066);
    let mut v18069: u32 = v18068 ^ 65789399u32;
    let mut v18070: u32 = v18069 << 1 as u64;
    let mut v18071: u32 = v18070 & 67110380u32;
    let mut v18072: u32 = v18069.wrapping_add(130626294u32);
    let mut v18073: u32 = v18072.wrapping_sub(v18071);
    let mut v18074: u32 = v18073 ^ 768161239u32;
    let mut v18075: u64 = v18074 as u64;
    let mut v18076: u64 = v18061.wrapping_add(v18075);
    let mut v18077: u64 = v18076 << 2 as u64;
    let mut v18078: u64 = v18052
        .wrapping_add(4611615509694037976 as u64);
    let mut v18079: u64 = v18078.wrapping_add(v18077);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18079);
    let mut v18081: u64 = temari_payload_read_sized::<4>(ctx, v18079);
    let mut v18082: u32 = v18081 as u32;
    let mut v18083: u32 = v18057 ^ 132u32;
    let mut v18084: u32 = v18083 << 1 as u64;
    let mut v18085: u32 = v18084 & 312u32;
    let mut v18086: u32 = v18083.wrapping_add(506878364u32);
    let mut v18087: u32 = v18086.wrapping_sub(v18085);
    let mut v18088: u32 = v18087 ^ 246847912u32;
    let mut v18089: u32 = v18088 << 1 as u64;
    let mut v18090: u32 = v18089 & 69254u32;
    let mut v18091: u32 = v18088.wrapping_add(236427075u32);
    let mut v18092: u32 = v18091.wrapping_sub(v18090);
    let mut v18093: u64 = v18075
        ^ (2450275133806346568 as u64);
    let mut v18094: u32 = v18074 << 1 as u64;
    let mut v18095: u32 = v18094 & 4009753966u32;
    let mut v18096: u64 = v18095 as u64;
    let mut v18097: u32 = v18092 ^ 513234690u32;
    let mut v18098: u64 = v18097 as u64;
    let mut v18099: u64 = v18093.wrapping_add(v18098);
    let mut v18100: u64 = v18099.wrapping_sub(v18096);
    let mut v18101: u64 = v18100 << 2 as u64;
    let mut v18102: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18082 as u64
    } else {
        (v18082 as u64)
            << (24 as u64 & 31 as u64)
            | v18082 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18103: u32 = v18056 ^ v18102;
    let mut v18104: u64 = v18079
        .wrapping_add(8645643538484165344 as u64);
    let mut v18105: u64 = v18104.wrapping_add(v18101);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18105);
    let mut v18107: u64 = temari_payload_read_sized::<4>(ctx, v18105);
    let mut v18108: u32 = v18107 as u32;
    let mut v18109: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18108 as u64
    } else {
        (v18108 as u64)
            << (16 as u64 & 31 as u64)
            | v18108 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18110: u32 = v18103 ^ v18109;
    let mut v18111: u64 = v18110 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v3803, v18111);
    let mut v18113: u32 = v18110 & 255u32;
    let mut v18114: u32 = (v18110 as u64 >> 8 as u64)
        as u32;
    let mut v18115: u32 = v18114 & 255u32;
    let mut v18116: u32 = (v18110 as u64 >> 7 as u64)
        as u32;
    let mut v18117: u32 = v18116 | 4294967203u32;
    let mut v18118: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3450);
    let mut v18119: u32 = v18118 as u32;
    let mut v18120: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18119 as u64
    } else {
        (v18119 as u64)
            << (24 as u64 & 31 as u64)
            | v18119 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18121: u32 = v18117.wrapping_sub(v18115);
    let mut v18122: u32 = v18121.wrapping_add(2732868910u32);
    let mut v18123: u32 = v18122 ^ 720724078u32;
    let mut v18124: u32 = v18123 << 1 as u64;
    let mut v18125: u32 = v18124 & 131294u32;
    let mut v18126: u32 = v18123.wrapping_add(3804954735u32);
    let mut v18127: u32 = v18126.wrapping_sub(v18125);
    let mut v18128: u32 = v17774 ^ v18120;
    let mut v18129: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17894 as u64
    } else {
        (v17894 as u64)
            << (24 as u64 & 31 as u64)
            | v17894 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18130: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3581);
    let mut v18131: u32 = v18130 as u32;
    let mut v18132: u32 = v18129 ^ v18131;
    let mut v18133: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17986 as u64
    } else {
        (v17986 as u64)
            << (24 as u64 & 31 as u64)
            | v17986 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18134: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3605);
    let mut v18135: u32 = v18134 as u32;
    let mut v18136: u64 = v18098
        ^ (365992662790047044 as u64);
    let mut v18137: u64 = v18098 << 1 as u64;
    let mut v18138: u64 = v18137
        & (2147480950 as u64);
    let mut v18139: u64 = v18136.wrapping_sub(v18138);
    let mut v18140: u64 = v18139 << 2 as u64;
    let mut v18141: u64 = v18140
        .wrapping_add(16982773422549363440 as u64);
    let mut v18142: u64 = v18141.wrapping_add(v18105);
    let mut v18143: u64 = temari_payload_read_sized::<4>(ctx, (*s).v146);
    let mut v18144: u32 = v18143 as u32;
    let mut v18145: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18144 as u64
    } else {
        (v18144 as u64)
            << (16 as u64 & 31 as u64)
            | v18144 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18146: u32 = v18128 ^ v18145;
    let mut v18147: u64 = temari_payload_read_sized::<4>(ctx, (*s).v101);
    let mut v18148: u32 = v18147 as u32;
    let mut v18149: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18148 as u64
    } else {
        (v18148 as u64)
            << (16 as u64 & 31 as u64)
            | v18148 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18150: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18020 as u64
    } else {
        (v18020 as u64)
            << (16 as u64 & 31 as u64)
            | v18020 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18151: u32 = v18150 ^ v18133;
    let mut v18152: u32 = v18151 ^ v18135;
    let mut v18153: u32 = v18132 ^ v18149;
    let mut v18154: u32 = (v18146 as u64 >> 22 as u64)
        as u32;
    let mut v18155: u32 = v18154 & 1020u32;
    let mut v18156: u32 = v18155 ^ 156u32;
    let mut v18157: u64 = v18156 as u64;
    let mut v18158: u64 = v18142.wrapping_add(v18157);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18158);
    let mut v18160: u32 = (v18153 as u64 >> 16 as u64)
        as u32;
    let mut v18161: u32 = v18160 & 255u32;
    let mut v18162: u32 = v18161 ^ 79u32;
    let mut v18163: u32 = v18162 << 1 as u64;
    let mut v18164: u32 = v18163 & 122u32;
    let mut v18165: u32 = v18162.wrapping_add(1444306749u32);
    let mut v18166: u32 = v18165.wrapping_sub(v18164);
    let mut v18167: u64 = temari_payload_read_sized::<4>(ctx, v18158);
    let mut v18168: u32 = v18167 as u32;
    let mut v18169: u32 = v18166 ^ 374649133u32;
    let mut v18170: u32 = v18169 << 1 as u64;
    let mut v18171: u32 = v18170 & 302210u32;
    let mut v18172: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18168 as u64
    } else {
        (v18168 as u64)
            << (8 as u64 & 31 as u64)
            | v18168 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18173: u32 = v18169.wrapping_add(868109889u32);
    let mut v18174: u32 = v18173.wrapping_sub(v18171);
    let mut v18175: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3621);
    let mut v18176: u32 = v18175 as u32;
    let mut v18177: u32 = v18172 ^ v18176;
    let mut v18178: u32 = v18174 ^ 1945935950u32;
    let mut v18179: u64 = v18178 as u64;
    let mut v18180: u64 = v18179 << 2 as u64;
    let mut v18181: u64 = v18180.wrapping_add(v18142);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18181);
    let mut v18183: u64 = temari_payload_read_sized::<4>(ctx, v18181);
    let mut v18184: u32 = v18183 as u32;
    let mut v18185: u32 = v18177 ^ v18184;
    let mut v18186: u64 = v18185 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v146, v18186);
    let mut v18188: u64 = v18179
        ^ (143641964183569 as u64);
    let mut v18189: u64 = v18179 << 1 as u64;
    let mut v18190: u64 = v18189
        & (2139095004 as u64);
    let mut v18191: u32 = (v18152 as u64 >> 8 as u64)
        as u32;
    let mut v18192: u32 = v18191 & 255u32;
    let mut v18193: u32 = v18192 ^ 105u32;
    let mut v18194: u32 = (v18152 as u64 >> 7 as u64)
        as u32;
    let mut v18195: u32 = v18194 & 32u32;
    let mut v18196: u32 = v18193.wrapping_sub(v18195);
    let mut v18197: u32 = v18196.wrapping_add(859438608u32);
    let mut v18198: u32 = v18197 ^ 1216182320u32;
    let mut v18199: u32 = v18198 << 1 as u64;
    let mut v18200: u32 = v18199 & 2181039936u32;
    let mut v18201: u32 = v18198.wrapping_add(1159818144u32);
    let mut v18202: u32 = v18201.wrapping_sub(v18200);
    let mut v18203: u32 = v18202 ^ 1046867237u32;
    let mut v18204: u64 = v18203 as u64;
    let mut v18205: u64 = v18179.wrapping_add(v18204);
    let mut v18206: u64 = v18205.wrapping_add(v18188);
    let mut v18207: u64 = v18206.wrapping_sub(v18190);
    let mut v18208: u64 = v18207 << 2 as u64;
    let mut v18209: u64 = v18142
        .wrapping_add(18446169505852817340 as u64);
    let mut v18210: u64 = v18209.wrapping_add(v18208);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18210);
    let mut v18212: u64 = temari_payload_read_sized::<4>(ctx, v18210);
    let mut v18213: u64 = v18212
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v101, v18213);
    let mut v18215: u32 = v18113 ^ 178u32;
    let mut v18216: u32 = v18215 << 1 as u64;
    let mut v18217: u32 = v18216 & 386u32;
    let mut v18218: u32 = v18215.wrapping_add(49820865u32);
    let mut v18219: u32 = v18218.wrapping_sub(v18217);
    let mut v18220: u32 = v18219 ^ 544900329u32;
    let mut v18221: u32 = v18220 << 1 as u64;
    let mut v18222: u32 = v18221 & 1090784652u32;
    let mut v18223: u32 = v18220.wrapping_add(685131462u32);
    let mut v18224: u32 = v18223.wrapping_sub(v18222);
    let mut v18225: u64 = v18204
        ^ (3172874174792247816 as u64);
    let mut v18226: u64 = v18204 << 1 as u64;
    let mut v18227: u64 = v18226
        & (1291758574 as u64);
    let mut v18228: u32 = v18224 ^ 173340370u32;
    let mut v18229: u64 = v18228 as u64;
    let mut v18230: u64 = v18225.wrapping_add(v18229);
    let mut v18231: u64 = v18230.wrapping_sub(v18227);
    let mut v18232: u64 = v18231 << 2 as u64;
    let mut v18233: u32 = v18153 & 255u32;
    let mut v18234: u32 = (v18153 as u64 >> 8 as u64)
        as u32;
    let mut v18235: u32 = v18234 & 255u32;
    let mut v18236: u64 = v18235 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3466, v18236);
    let mut v18238: u64 = v18232
        .wrapping_add(5755247374540560352 as u64);
    let mut v18239: u64 = v18238.wrapping_add(v18210);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18239);
    let mut v18241: u64 = temari_payload_read_sized::<4>(ctx, v18239);
    let mut v18242: u64 = v18241
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3450, v18242);
    let mut v18244: u64 = v18229
        ^ (621567117389996068 as u64);
    let mut v18245: u64 = v18229 << 1 as u64;
    let mut v18246: u64 = v18245
        & (4157587382 as u64);
    let mut v18247: u32 = (v18153 as u64 >> 24 as u64)
        as u32;
    let mut v18248: u32 = v18247 ^ 33u32;
    let mut v18249: u64 = v18248 as u64;
    let mut v18250: u64 = v18244.wrapping_add(v18249);
    let mut v18251: u64 = v18250.wrapping_sub(v18246);
    let mut v18252: u64 = v18251 << 2 as u64;
    let mut v18253: u64 = v18252
        .wrapping_add(15960475604149567344 as u64);
    let mut v18254: u64 = v18253.wrapping_add(v18239);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18254);
    let mut v18256: u64 = temari_payload_read_sized::<4>(ctx, v18254);
    let mut v18257: u32 = v18256 as u32;
    let mut v18258: u32 = (v18152 as u64 >> 16 as u64)
        as u32;
    let mut v18259: u32 = v18258 & 255u32;
    let mut v18260: u32 = v18259 ^ 36u32;
    let mut v18261: u32 = v18260 << 1 as u64;
    let mut v18262: u32 = v18261 & 40u32;
    let mut v18263: u32 = v18260.wrapping_add(23871252u32);
    let mut v18264: u32 = v18263.wrapping_sub(v18262);
    let mut v18265: u32 = v18264 ^ 6568976u32;
    let mut v18266: u32 = v18265 << 1 as u64;
    let mut v18267: u32 = v18266 & 1494856u32;
    let mut v18268: u32 = v18265.wrapping_add(772499364u32);
    let mut v18269: u32 = v18268.wrapping_sub(v18267);
    let mut v18270: u64 = v18249
        ^ (1729823178324248598 as u64);
    let mut v18271: u32 = v18248 << 1 as u64;
    let mut v18272: u32 = v18271 & 466u32;
    let mut v18273: u64 = v18272 as u64;
    let mut v18274: u64 = v18270.wrapping_sub(v18273);
    let mut v18275: u32 = v18269 ^ 788751494u32;
    let mut v18276: u64 = v18275 as u64;
    let mut v18277: u64 = v18274.wrapping_add(v18276);
    let mut v18278: u64 = v18277 << 2 as u64;
    let mut v18279: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18257 as u64
    } else {
        (v18257 as u64)
            << (8 as u64 & 31 as u64)
            | v18257 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18280: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3629);
    let mut v18281: u32 = v18280 as u32;
    let mut v18282: u32 = v18279 ^ v18281;
    let mut v18283: u64 = v18278
        .wrapping_add(11527451360412557224 as u64);
    let mut v18284: u64 = v18283.wrapping_add(v18254);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18284);
    let mut v18286: u64 = temari_payload_read_sized::<4>(ctx, v18284);
    let mut v18287: u32 = v18286 as u32;
    let mut v18288: u32 = v18282 ^ v18287;
    let mut v18289: u64 = v18276
        ^ (160229924630831617 as u64);
    let mut v18290: u64 = v18276 << 1 as u64;
    let mut v18291: u64 = v18290
        & (133938172 as u64);
    let mut v18292: u32 = v18127 ^ 1792681203u32;
    let mut v18293: u64 = v18292 as u64;
    let mut v18294: u64 = v18289.wrapping_add(v18293);
    let mut v18295: u64 = v18294.wrapping_sub(v18291);
    let mut v18296: u64 = v18295 << 2 as u64;
    let mut v18297: u64 = v18296
        .wrapping_add(17805824375186225148 as u64);
    let mut v18298: u64 = v18297.wrapping_add(v18284);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18298);
    let mut v18300: u64 = temari_payload_read_sized::<4>(ctx, v18298);
    let mut v18301: u32 = v18300 as u32;
    let mut v18302: u32 = v18146 & 255u32;
    let mut v18303: u32 = v18302 ^ 167u32;
    let mut v18304: u32 = v18303 << 1 as u64;
    let mut v18305: u32 = v18304 & 206u32;
    let mut v18306: u32 = v18303.wrapping_add(309905511u32);
    let mut v18307: u32 = v18306.wrapping_sub(v18305);
    let mut v18308: u32 = v18307 ^ 37354091u32;
    let mut v18309: u32 = v18308 << 1 as u64;
    let mut v18310: u32 = v18309 & 8535936u32;
    let mut v18311: u32 = v18308.wrapping_add(147267520u32);
    let mut v18312: u32 = v18311.wrapping_sub(v18310);
    let mut v18313: u64 = v18293
        ^ (2324782527573696537 as u64);
    let mut v18314: u64 = v18293 << 1 as u64;
    let mut v18315: u64 = v18314
        & (2145304524 as u64);
    let mut v18316: u64 = v18313.wrapping_sub(v18315);
    let mut v18317: u32 = v18312 ^ 411446720u32;
    let mut v18318: u64 = v18317 as u64;
    let mut v18319: u64 = v18316.wrapping_add(v18318);
    let mut v18320: u64 = v18319 << 2 as u64;
    let mut v18321: u64 = v18318
        ^ (464163307170085188 as u64);
    let mut v18322: u32 = v18317 << 1 as u64;
    let mut v18323: u32 = v18322 & 1555467638u32;
    let mut v18324: u64 = v18323 as u64;
    let mut v18325: u32 = (v18152 as u64 >> 24 as u64)
        as u32;
    let mut v18326: u64 = v18320
        .wrapping_add(9147613963414765468 as u64);
    let mut v18327: u64 = v18326.wrapping_add(v18298);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18327);
    let mut v18329: u32 = v18325 ^ 80u32;
    let mut v18330: u64 = v18329 as u64;
    let mut v18331: u64 = v18321.wrapping_add(v18330);
    let mut v18332: u64 = v18331.wrapping_sub(v18324);
    let mut v18333: u64 = v18332 << 2 as u64;
    let mut v18334: u64 = v18333
        .wrapping_add(16590090845029210864 as u64);
    let mut v18335: u64 = v18334.wrapping_add(v18327);
    let mut v18336: u64 = temari_payload_read_sized::<4>(ctx, v18327);
    let mut v18337: u32 = v18336 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18335);
    let mut v18339: u64 = temari_payload_read_sized::<4>(ctx, v18335);
    let mut v18340: u32 = v18339 as u32;
    let mut v18341: u64 = v18330
        ^ (2693153127196000273 as u64);
    let mut v18342: u32 = v18329 << 1 as u64;
    let mut v18343: u32 = v18342 & 476u32;
    let mut v18344: u64 = v18343 as u64;
    let mut v18345: u64 = v18341.wrapping_sub(v18344);
    let mut v18346: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3803);
    let mut v18347: u32 = v18346 as u32;
    let mut v18348: u32 = (v18347 as u64 >> 16 as u64)
        as u32;
    let mut v18349: u32 = v18348 & 255u32;
    let mut v18350: u32 = v18349 ^ 174u32;
    let mut v18351: u32 = v18350 << 1 as u64;
    let mut v18352: u32 = v18351 & 448u32;
    let mut v18353: u32 = v18350.wrapping_add(21178848u32);
    let mut v18354: u32 = v18353.wrapping_sub(v18352);
    let mut v18355: u32 = v18354 ^ 6496416u32;
    let mut v18356: u32 = v18355 << 1 as u64;
    let mut v18357: u32 = v18356 & 37756454u32;
    let mut v18358: u32 = v18355.wrapping_add(1428659987u32);
    let mut v18359: u32 = v18358.wrapping_sub(v18357);
    let mut v18360: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18340 as u64
    } else {
        (v18340 as u64)
            << (8 as u64 & 31 as u64)
            | v18340 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18361: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3645);
    let mut v18362: u32 = v18361 as u32;
    let mut v18363: u32 = v18360 ^ v18362;
    let mut v18364: u32 = v18359 ^ 1409783435u32;
    let mut v18365: u64 = v18364 as u64;
    let mut v18366: u64 = v18345.wrapping_add(v18365);
    let mut v18367: u64 = v18366 << 2 as u64;
    let mut v18368: u64 = v18335
        .wrapping_add(7674131564925550524 as u64);
    let mut v18369: u64 = v18368.wrapping_add(v18367);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18369);
    let mut v18371: u64 = temari_payload_read_sized::<4>(ctx, v18369);
    let mut v18372: u32 = v18371 as u32;
    let mut v18373: u32 = v18363 ^ v18372;
    let mut v18374: u32 = (v18146 as u64 >> 8 as u64)
        as u32;
    let mut v18375: u32 = v18374 & 255u32;
    let mut v18376: u32 = v18375 ^ 244u32;
    let mut v18377: u32 = v18376 << 1 as u64;
    let mut v18378: u32 = v18377 & 310u32;
    let mut v18379: u32 = v18376.wrapping_add(1226772123u32);
    let mut v18380: u32 = v18379.wrapping_sub(v18378);
    let mut v18381: u32 = v18380 ^ 28904474u32;
    let mut v18382: u32 = v18381 << 1 as u64;
    let mut v18383: u32 = v18382 & 2164785862u32;
    let mut v18384: u32 = v18381.wrapping_add(1658641763u32);
    let mut v18385: u32 = v18384.wrapping_sub(v18383);
    let mut v18386: u64 = v18365
        ^ (37370227480347032 as u64);
    let mut v18387: u64 = v18365 << 1 as u64;
    let mut v18388: u64 = v18387
        & (3283582158 as u64);
    let mut v18389: u32 = v18385 ^ 712695597u32;
    let mut v18390: u64 = v18389 as u64;
    let mut v18391: u64 = v18386.wrapping_add(v18390);
    let mut v18392: u64 = v18391.wrapping_sub(v18388);
    let mut v18393: u64 = v18392 << 2 as u64;
    let mut v18394: u64 = v18369
        .wrapping_add(18297263163788163488 as u64);
    let mut v18395: u64 = v18394.wrapping_add(v18393);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18395);
    let mut v18397: u64 = temari_payload_read_sized::<4>(ctx, v18395);
    let mut v18398: u64 = v18397
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3522, v18398);
    let mut v18400: u32 = v18233 ^ 13u32;
    let mut v18401: u32 = v18400 << 1 as u64;
    let mut v18402: u32 = v18401 & 118u32;
    let mut v18403: u32 = v18400.wrapping_add(2561339u32);
    let mut v18404: u32 = v18403.wrapping_sub(v18402);
    let mut v18405: u32 = v18404 ^ 1546539u32;
    let mut v18406: u32 = v18405 << 1 as u64;
    let mut v18407: u32 = v18406 & 2103118u32;
    let mut v18408: u32 = v18405.wrapping_add(320043943u32);
    let mut v18409: u32 = v18408.wrapping_sub(v18407);
    let mut v18410: u64 = v18390
        ^ (720596352761955400 as u64);
    let mut v18411: u32 = v18389 << 1 as u64;
    let mut v18412: u32 = v18411 & 1046280046u32;
    let mut v18413: u64 = v18412 as u64;
    let mut v18414: u32 = v18409 ^ 321124196u32;
    let mut v18415: u64 = v18414 as u64;
    let mut v18416: u64 = v18410.wrapping_add(v18415);
    let mut v18417: u64 = v18416.wrapping_sub(v18413);
    let mut v18418: u64 = v18417 << 2 as u64;
    let mut v18419: u64 = v18415
        ^ (1158305075119128962 as u64);
    let mut v18420: u64 = v18415 << 1 as u64;
    let mut v18421: u64 = v18420
        & (2684091642 as u64);
    let mut v18422: u64 = v18418
        .wrapping_add(15564358662661730016 as u64);
    let mut v18423: u64 = v18422.wrapping_add(v18395);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18423);
    let mut v18425: u32 = (v18110 as u64 >> 24 as u64)
        as u32;
    let mut v18426: u32 = v18425 ^ 43u32;
    let mut v18427: u64 = v18426 as u64;
    let mut v18428: u64 = v18419.wrapping_add(v18427);
    let mut v18429: u64 = v18428.wrapping_sub(v18421);
    let mut v18430: u64 = v18429 << 2 as u64;
    let mut v18431: u64 = v18430
        .wrapping_add(13813523773233035768 as u64);
    let mut v18432: u64 = v18431.wrapping_add(v18423);
    let mut v18433: u64 = temari_payload_read_sized::<4>(ctx, v18423);
    let mut v18434: u64 = v18433
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3803, v18434);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18432);
    let mut v18437: u64 = temari_payload_read_sized::<4>(ctx, v18432);
    let mut v18438: u32 = v18437 as u32;
    let mut v18439: u64 = v18427
        ^ (191521735740279114 as u64);
    let mut v18440: u32 = v18426 << 1 as u64;
    let mut v18441: u32 = v18440 & 362u32;
    let mut v18442: u64 = v18441 as u64;
    let mut v18443: u64 = v18439.wrapping_sub(v18442);
    let mut v18444: u32 = (v18146 as u64 >> 16 as u64)
        as u32;
    let mut v18445: u32 = v18444 & 255u32;
    let mut v18446: u32 = v18445 ^ 230u32;
    let mut v18447: u32 = v18446 << 1 as u64;
    let mut v18448: u32 = v18447 & 214u32;
    let mut v18449: u32 = v18446.wrapping_add(3918898539u32);
    let mut v18450: u32 = v18449.wrapping_sub(v18448);
    let mut v18451: u32 = v18450 ^ 1821500527u32;
    let mut v18452: u32 = v18451 << 1 as u64;
    let mut v18453: u32 = v18452 & 168331260u32;
    let mut v18454: u32 = v18451.wrapping_add(3880709118u32);
    let mut v18455: u32 = v18454.wrapping_sub(v18453);
    let mut v18456: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18438 as u64
    } else {
        (v18438 as u64)
            << (8 as u64 & 31 as u64)
            | v18438 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18457: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3637);
    let mut v18458: u32 = v18457 as u32;
    let mut v18459: u32 = v18456 ^ v18458;
    let mut v18460: u32 = v18455 ^ 1649060431u32;
    let mut v18461: u64 = v18460 as u64;
    let mut v18462: u64 = v18443.wrapping_add(v18461);
    let mut v18463: u64 = v18462 << 2 as u64;
    let mut v18464: u64 = v18463
        .wrapping_add(17680657130748435160 as u64);
    let mut v18465: u64 = v18464.wrapping_add(v18432);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18465);
    let mut v18467: u64 = temari_payload_read_sized::<4>(ctx, v18465);
    let mut v18468: u32 = v18467 as u32;
    let mut v18469: u32 = v18459 ^ v18468;
    let mut v18470: u32 = v18152 & 255u32;
    let mut v18471: u64 = temari_payload_read_sized::<4>(ctx, (*s).v101);
    let mut v18472: u32 = v18471 as u32;
    let mut v18473: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18472 as u64
    } else {
        (v18472 as u64)
            << (24 as u64 & 31 as u64)
            | v18472 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18474: u64 = temari_payload_read_sized::<4>(ctx, (*s).v146);
    let mut v18475: u32 = v18474 as u32;
    let mut v18476: u32 = v18473 ^ v18475;
    let mut v18477: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18301 as u64
    } else {
        (v18301 as u64)
            << (24 as u64 & 31 as u64)
            | v18301 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18478: u32 = v18288 ^ v18477;
    let mut v18479: u64 = v18461
        ^ (1298081744528609296 as u64);
    let mut v18480: u64 = v18461 << 1 as u64;
    let mut v18481: u64 = v18480
        & (3488079838 as u64);
    let mut v18482: u64 = v18479.wrapping_sub(v18481);
    let mut v18483: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3466);
    let mut v18484: u32 = v18483 as u32;
    let mut v18485: u32 = v18484 ^ 30u32;
    let mut v18486: u32 = v18485 << 1 as u64;
    let mut v18487: u32 = v18486 & 188u32;
    let mut v18488: u32 = v18485.wrapping_add(62119774u32);
    let mut v18489: u32 = v18488.wrapping_sub(v18487);
    let mut v18490: u32 = v18489 ^ 29076186u32;
    let mut v18491: u32 = v18490 << 1 as u64;
    let mut v18492: u32 = v18491 & 67120196u32;
    let mut v18493: u32 = v18490.wrapping_add(927372834u32);
    let mut v18494: u32 = v18493.wrapping_sub(v18492);
    let mut v18495: u32 = v18494 ^ 894362410u32;
    let mut v18496: u64 = v18495 as u64;
    let mut v18497: u64 = v18482.wrapping_add(v18496);
    let mut v18498: u64 = v18497 << 2 as u64;
    let mut v18499: u64 = v18465
        .wrapping_add(13254417095595114432 as u64);
    let mut v18500: u64 = v18499.wrapping_add(v18498);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18500);
    let mut v18502: u64 = temari_payload_read_sized::<4>(ctx, v18500);
    let mut v18503: u32 = v18502 as u32;
    let mut v18504: u32 = v18470 ^ 225u32;
    let mut v18505: u32 = v18504 << 1 as u64;
    let mut v18506: u32 = v18505 & 368u32;
    let mut v18507: u32 = v18504.wrapping_add(1793208u32);
    let mut v18508: u32 = v18507.wrapping_sub(v18506);
    let mut v18509: u32 = v18508 ^ 1036416u32;
    let mut v18510: u32 = v18509 << 1 as u64;
    let mut v18511: u32 = v18510 & 68118u32;
    let mut v18512: u32 = v18509.wrapping_add(768210187u32);
    let mut v18513: u32 = v18512.wrapping_sub(v18511);
    let mut v18514: u64 = v18496
        ^ (603484704519258538 as u64);
    let mut v18515: u64 = v18496 << 1 as u64;
    let mut v18516: u64 = v18515
        & (6970866858 as u64);
    let mut v18517: u32 = v18513 ^ 769489291u32;
    let mut v18518: u64 = v18517 as u64;
    let mut v18519: u64 = v18514.wrapping_add(v18518);
    let mut v18520: u64 = v18519.wrapping_sub(v18516);
    let mut v18521: u64 = v18520 << 2 as u64;
    let mut v18522: u64 = v18518
        ^ (651324388425273618 as u64);
    let mut v18523: u32 = v18517 << 1 as u64;
    let mut v18524: u32 = v18523 & 1421467098u32;
    let mut v18525: u64 = v18524 as u64;
    let mut v18526: u64 = v18522.wrapping_sub(v18525);
    let mut v18527: u64 = v18500
        .wrapping_add(16032805255632517464 as u64);
    let mut v18528: u64 = v18527.wrapping_add(v18521);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18528);
    let mut v18530: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3450);
    let mut v18531: u32 = v18530 as u32;
    let mut v18532: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18531 as u64
    } else {
        (v18531 as u64)
            << (16 as u64 & 31 as u64)
            | v18531 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18533: u32 = v18476 ^ v18532;
    let mut v18534: u64 = v18533 as u64;
    let mut v18535: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18337 as u64
    } else {
        (v18337 as u64)
            << (16 as u64 & 31 as u64)
            | v18337 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v18536 = v18478 ^ v18535;
    let mut v18537: u32 = (v18533 as u64 >> 24 as u64)
        as u32;
    let mut v18538: u32 = v18537 ^ 120u32;
    let mut v18539: u64 = v18538 as u64;
    let mut v18540: u64 = v18526.wrapping_add(v18539);
    let mut v18541: u64 = v18540 << 2 as u64;
    let mut v18542: u64 = v18541
        .wrapping_add(15841446520008457144 as u64);
    let mut v18543: u64 = v18542.wrapping_add(v18528);
    let mut v18544: u64 = temari_payload_read_sized::<4>(ctx, v18528);
    let mut v18545: u32 = v18544 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18543);
    let mut v18547: u64 = temari_payload_read_sized::<4>(ctx, v18543);
    let mut v18548: u32 = v18547 as u32;
    let mut v18549: u64 = v18539
        ^ (651614571095856278 as u64);
    let mut v18550: u32 = v18538 << 1 as u64;
    let mut v18551: u32 = v18550 & 210u32;
    let mut v18552: u64 = v18551 as u64;
    let mut v18553: u32 = ((*s).v18536 as u64
        >> 16 as u64) as u32;
    let mut v18554: u32 = v18553 & 255u32;
    let mut v18555: u32 = v18554 ^ 11u32;
    let mut v18556: u32 = v18555 << 1 as u64;
    let mut v18557: u32 = v18556 & 20u32;
    let mut v18558: u32 = v18555.wrapping_add(832136970u32);
    let mut v18559: u32 = v18558.wrapping_sub(v18557);
    let mut v18560: u32 = v18559 ^ 269117290u32;
    let mut v18561: u32 = v18560 << 1 as u64;
    let mut v18562: u32 = v18561 & 50363002u32;
    let mut v18563: u32 = v18560.wrapping_add(466386237u32);
    let mut v18564: u32 = v18563.wrapping_sub(v18562);
    let mut v18565: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18548 as u64
    } else {
        (v18548 as u64)
            << (8 as u64 & 31 as u64)
            | v18548 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18566: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3653);
    let mut v18567: u32 = v18566 as u32;
    let mut v18568: u32 = v18565 ^ v18567;
    let mut v18569: u32 = v18564 ^ 979336489u32;
    let mut v18570: u64 = v18569 as u64;
    let mut v18571: u64 = v18549.wrapping_add(v18570);
    let mut v18572: u64 = v18571.wrapping_sub(v18552);
    let mut v18573: u64 = v18572 << 2 as u64;
    let mut v18574: u64 = v18573
        .wrapping_add(15840285789326126504 as u64);
    let mut v18575: u64 = v18574.wrapping_add(v18543);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18575);
    let mut v18577: u64 = temari_payload_read_sized::<4>(ctx, v18575);
    let mut v18578: u32 = v18577 as u32;
    let mut v18579: u32 = v18568 ^ v18578;
    let mut v18580: u64 = v18579 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v101, v18580);
    let mut v18582: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3522);
    let mut v18583: u32 = v18582 as u32;
    let mut v18584: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18583 as u64
    } else {
        (v18583 as u64)
            << (24 as u64 & 31 as u64)
            | v18583 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    temari_payload_write_sized::<4>(ctx, (*s).v3450, v18534);
    let mut v18586: u32 = v18533 & 255u32;
    let mut v18587: u32 = (v18533 as u64 >> 8 as u64)
        as u32;
    let mut v18588: u32 = v18587 & 255u32;
    let mut v18589: u64 = v18588 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v146, v18589);
    let mut v18591: u32 = v18373 ^ v18584;
    let mut v18592: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18503 as u64
    } else {
        (v18503 as u64)
            << (24 as u64 & 31 as u64)
            | v18503 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18593: u32 = v18469 ^ v18592;
    let mut v18594: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3803);
    let mut v18595: u32 = v18594 as u32;
    let mut v18596: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18595 as u64
    } else {
        (v18595 as u64)
            << (16 as u64 & 31 as u64)
            | v18595 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v18597 = v18591 ^ v18596;
    let mut v18598: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18545 as u64
    } else {
        (v18545 as u64)
            << (16 as u64 & 31 as u64)
            | v18545 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v18599 = v18593 ^ v18598;
    let mut v18600: u64 = v18570
        ^ (730797070265358096 as u64);
    let mut v18601: u64 = v18570 << 1 as u64;
    let mut v18602: u64 = v18601
        & (2145374686 as u64);
    let mut v18603: u64 = v18600.wrapping_sub(v18602);
    let mut v18604: u32 = ((*s).v18597 as u64 >> 8 as u64)
        as u32;
    let mut v18605: u32 = v18604 & 255u32;
    let mut v18606: u32 = v18605 ^ 113u32;
    let mut v18607: u32 = v18606 << 1 as u64;
    let mut v18608: u32 = v18607 & 322u32;
    let mut v18609: u32 = v18606.wrapping_add(3204153249u32);
    let mut v18610: u32 = v18609.wrapping_sub(v18608);
    let mut v18611: u32 = v18610 ^ 1022301857u32;
    let mut v18612: u32 = v18611 << 1 as u64;
    let mut v18613: u32 = v18612 & 69853944u32;
    let mut v18614: u32 = v18611.wrapping_add(3614896508u32);
    let mut v18615: u32 = v18614.wrapping_sub(v18613);
    let mut v18616: u32 = v18615 ^ 1432524910u32;
    let mut v18617: u64 = v18616 as u64;
    let mut v18618: u64 = v18603.wrapping_add(v18617);
    let mut v18619: u64 = v18618 << 2 as u64;
    let mut v18620: u64 = v18575
        .wrapping_add(15523555792648119232 as u64);
    let mut v18621: u64 = v18620.wrapping_add(v18619);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18621);
    let mut v18623: u64 = temari_payload_read_sized::<4>(ctx, v18621);
    let mut v18624: u64 = v18623
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3522, v18624);
    let mut v18626: u64 = v18617
        ^ (1009791496142197257 as u64);
    let mut v18627: u64 = v18617 << 1 as u64;
    let mut v18628: u64 = v18627
        & (4269267948 as u64);
    let mut v18629: u32 = (*s).v18599 & 255u32;
    let mut v18630: u32 = v18629 ^ 134u32;
    let mut v18631: u32 = (*s).v18599 << 1 as u64;
    let mut v18632: u32 = v18631 & 162u32;
    let mut v18633: u32 = v18630.wrapping_sub(v18632);
    let mut v18634: u32 = v18633.wrapping_add(2084072273u32);
    let mut v18635: u32 = v18634 ^ 842557778u32;
    let mut v18636: u32 = v18635 << 1 as u64;
    let mut v18637: u32 = v18636 & 67114544u32;
    let mut v18638: u32 = v18635.wrapping_add(306588440u32);
    let mut v18639: u32 = v18638.wrapping_sub(v18637);
    (*s).v18640 = (*s).v18536 & 255u32;
    let mut v18641: u32 = ((*s).v18536 as u64 >> 8 as u64)
        as u32;
    let mut v18642: u32 = v18641 & 255u32;
    let mut v18643: u64 = v18642 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3466, v18643);
    let mut v18645: u32 = v18639 ^ 1548102072u32;
    let mut v18646: u64 = v18645 as u64;
    let mut v18647: u64 = v18626.wrapping_add(v18646);
    let mut v18648: u64 = v18647.wrapping_sub(v18628);
    let mut v18649: u64 = v18648 << 2 as u64;
    let mut v18650: u64 = v18621
        .wrapping_add(14407578089140762588 as u64);
    let mut v18651: u64 = v18650.wrapping_add(v18649);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18651);
    let mut v18653: u64 = temari_payload_read_sized::<4>(ctx, v18651);
    let mut v18654: u64 = v18653
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3803, v18654);
    let mut v18656: u64 = v18646
        ^ (1596530466100372609 as u64);
    let mut v18657: u64 = v18646 << 1 as u64;
    let mut v18658: u64 = v18657
        & (3992925948 as u64);
    let mut v18659: u32 = ((*s).v18536 as u64
        >> 24 as u64) as u32;
    let mut v18660: u32 = v18659 ^ 2u32;
    let mut v18661: u64 = v18660 as u64;
    let mut v18662: u64 = v18656.wrapping_add(v18661);
    let mut v18663: u64 = v18662.wrapping_sub(v18658);
    let mut v18664: u64 = v18663 << 2 as u64;
    let mut v18665: u64 = v18664
        .wrapping_add(12060622209308061180 as u64);
    let mut v18666: u64 = v18665.wrapping_add(v18651);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18666);
    let mut v18668: u64 = temari_payload_read_sized::<4>(ctx, v18666);
    let mut v18669: u32 = v18668 as u32;
    let mut v18670: u32 = ((*s).v18597 as u64
        >> 16 as u64) as u32;
    let mut v18671: u32 = v18670 & 255u32;
    let mut v18672: u32 = v18671 ^ 53u32;
    let mut v18673: u32 = v18672 << 1 as u64;
    let mut v18674: u32 = v18673 & 334u32;
    let mut v18675: u32 = v18672.wrapping_add(1531708071u32);
    let mut v18676: u32 = v18675.wrapping_sub(v18674);
    let mut v18677: u32 = v18676 ^ 306787049u32;
    let mut v18678: u32 = v18677 << 1 as u64;
    let mut v18679: u32 = v18678 & 2416445092u32;
    let mut v18680: u32 = v18677.wrapping_add(1484558162u32);
    let mut v18681: u32 = v18680.wrapping_sub(v18679);
    let mut v18682: u64 = v18661
        ^ (128792960237046916 as u64);
    let mut v18683: u32 = v18660 << 1 as u64;
    let mut v18684: u32 = v18683 & 246u32;
    let mut v18685: u64 = v18684 as u64;
    let mut v18686: u64 = v18682.wrapping_sub(v18685);
    let mut v18687: u32 = v18681 ^ 293191539u32;
    let mut v18688: u64 = v18687 as u64;
    let mut v18689: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18669 as u64
    } else {
        (v18669 as u64)
            << (8 as u64 & 31 as u64)
            | v18669 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18690: u64 = v18686.wrapping_add(v18688);
    let mut v18691: u64 = v18690 << 2 as u64;
    let mut v18692: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3661);
    let mut v18693: u32 = v18692 as u32;
    let mut v18694: u32 = v18689 ^ v18693;
    let mut v18695: u64 = v18691
        .wrapping_add(17931572232761363952 as u64);
    let mut v18696: u64 = v18695.wrapping_add(v18666);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18696);
    let mut v18698: u64 = temari_payload_read_sized::<4>(ctx, v18696);
    let mut v18699: u32 = v18698 as u32;
    (*s).v18700 = v18694 ^ v18699;
    let mut v18701: u64 = v18688
        ^ (33227519356829770 as u64);
    let mut v18702: u32 = v18687 << 1 as u64;
    let mut v18703: u32 = v18702 & 267386730u32;
    let mut v18704: u64 = v18703 as u64;
    let mut v18705: u32 = ((*s).v18599 as u64 >> 8 as u64)
        as u32;
    let mut v18706: u32 = v18705 & 255u32;
    let mut v18707: u32 = v18706 ^ 106u32;
    let mut v18708: u32 = v18707 << 1 as u64;
    let mut v18709: u32 = v18708 & 88u32;
    let mut v18710: u32 = v18707.wrapping_add(702248748u32);
    let mut v18711: u32 = v18710.wrapping_sub(v18709);
    let mut v18712: u32 = v18711 ^ 1213194094u32;
    let mut v18713: u32 = v18712 << 1 as u64;
    let mut v18714: u32 = v18713 & 2181051112u32;
    let mut v18715: u32 = v18712.wrapping_add(1394809204u32);
    let mut v18716: u32 = v18715.wrapping_sub(v18714);
    let mut v18717: u32 = v18716 ^ 850899441u32;
    let mut v18718: u64 = v18717 as u64;
    let mut v18719: u64 = v18701.wrapping_add(v18718);
    let mut v18720: u64 = v18719.wrapping_sub(v18704);
    let mut v18721: u64 = v18720 << 2 as u64;
    let mut v18722: u64 = v18721
        .wrapping_add(18313833996282232536 as u64);
    let mut v18723: u64 = v18722.wrapping_add(v18696);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18723);
    let mut v18725: u64 = temari_payload_read_sized::<4>(ctx, v18723);
    (*s).v18726 = v18725 as u32;
    let mut v18727: u32 = v18586 ^ 111u32;
    let mut v18728: u32 = v18727 << 1 as u64;
    let mut v18729: u32 = v18728 & 222u32;
    let mut v18730: u32 = v18727.wrapping_add(3104659055u32);
    let mut v18731: u32 = v18730.wrapping_sub(v18729);
    let mut v18732: u32 = v18731 ^ 965767799u32;
    let mut v18733: u32 = v18732 << 1 as u64;
    let mut v18734: u32 = v18733 & 2099546u32;
    let mut v18735: u32 = v18732.wrapping_add(4050818221u32);
    let mut v18736: u32 = v18735.wrapping_sub(v18734);
    let mut v18737: u64 = v18718
        ^ (72159343531265602 as u64);
    let mut v18738: u64 = v18718 << 1 as u64;
    let mut v18739: u64 = v18738
        & (858776442 as u64);
    let mut v18740: u32 = v18736 ^ 1911533737u32;
    let mut v18741: u64 = v18740 as u64;
    let mut v18742: u64 = v18737.wrapping_add(v18741);
    let mut v18743: u64 = v18742.wrapping_sub(v18739);
    let mut v18744: u64 = v18743 << 2 as u64;
    let mut v18745: u64 = v18744
        .wrapping_add(18158106699584489208 as u64);
    (*s).v18746 = v18745.wrapping_add(v18723);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, (*s).v18746);
    let mut v18748: u64 = temari_payload_read_sized::<4>(ctx, (*s).v18746);
    let mut v18749: u64 = v18748
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v161, v18749);
    let mut v18751: u64 = v18741
        ^ (622349972821612929 as u64);
    let mut v18752: u32 = v18740 << 1 as u64;
    let mut v18753: u32 = v18752 & 2147273980u32;
    let mut v18754: u64 = v18753 as u64;
    let mut v18755: u64 = v18751.wrapping_sub(v18754);
    let mut v18756: u32 = ((*s).v18597 as u64
        >> 24 as u64) as u32;
    (*s).v18757 = v18756 ^ 102u32;
    (*s).v18758 = (*s).v18757 as u64;
    (*s).v18759 = v18755.wrapping_add((*s).v18758);
    return 13 as u32;
}

