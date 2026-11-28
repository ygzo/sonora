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
pub(crate) unsafe fn temari_payload_block_40cd43_chunk_5(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_40cd43_state,
) -> u32 {
    let mut v7334: u32 = (*s).v7333 ^ 766931659u32;
    let mut v7335: u64 = v7334 as u64;
    let mut v7336: u64 = v7335 >> (*s).v7145;
    temari_payload_write_sized::<8>(ctx, (*s).v3765, v7336);
    let mut v7338: u64 = temari_payload_read_sized::<8>(ctx, (*s).v101);
    let mut v7339: u32 = v7338 as u32;
    let mut v7340: u32 = (*s).v7316 & v7339;
    let mut v7341: u64 = temari_payload_read_sized::<8>(ctx, (*s).v270);
    let mut v7342: u32 = v7341 as u32;
    let mut v7343: u32 = (*s).v7316 & v7342;
    let mut v7344: u32 = v7343 << 1 as u64;
    let mut v7345: u32 = v7344 & 3061161054u32;
    let mut v7346: u32 = v7343.wrapping_add(1530580527u32);
    let mut v7347: u32 = v7346.wrapping_sub(v7345);
    let mut v7348: u32 = v7347 ^ 1530580527u32;
    let mut v7349: u64 = v7348 as u64;
    let mut v7350: u64 = v7349 << (*s).v7325;
    let mut v7351: u64 = v7350 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7273, v7351);
    let mut v7353: u32 = v7340 << 1 as u64;
    let mut v7354: u32 = v7353 & 3797819716u32;
    let mut v7355: u32 = v7340.wrapping_add(1898909858u32);
    let mut v7356: u32 = v7355.wrapping_sub(v7354);
    let mut v7357: u32 = v7356 ^ 1898909858u32;
    let mut v7358: u64 = v7357 as u64;
    let mut v7359: u64 = v7358 >> (*s).v7186;
    temari_payload_write_sized::<8>(ctx, (*s).v1684, v7359);
    let mut v7361: u32 = (*s).v7263 ^ 2008944848u32;
    let mut v7362: u32 = v7361 & v7339;
    let mut v7363: u32 = v7362 << 1 as u64;
    let mut v7364: u32 = v7363 & 3912427812u32;
    let mut v7365: u32 = v7362.wrapping_add(1956213906u32);
    let mut v7366: u32 = v7365.wrapping_sub(v7364);
    let mut v7367: u32 = v7366 ^ 1956213906u32;
    let mut v7368: u64 = v7367 as u64;
    let mut v7369: u64 = v7368 >> (*s).v7186;
    temari_payload_write_sized::<8>(ctx, (*s).v1491, v7369);
    let mut v7371: u32 = v7361 & v7342;
    let mut v7372: u32 = v7371 << 1 as u64;
    let mut v7373: u32 = v7372 & 1445461832u32;
    let mut v7374: u32 = v7371.wrapping_add(722730916u32);
    let mut v7375: u32 = v7374.wrapping_sub(v7373);
    let mut v7376: u32 = v7375 ^ 722730916u32;
    let mut v7377: u64 = v7376 as u64;
    let mut v7378: u64 = v7377 << (*s).v7199;
    let mut v7379: u64 = v7378 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1954, v7379);
    let mut v7381: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2197);
    let mut v7382: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2152);
    let mut v7383: u64 = v7382.wrapping_add(v7381);
    let mut v7384: u32 = v7383 as u32;
    let mut v7385: u32 = v7384.wrapping_add(1124354900u32);
    let mut v7386: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1560);
    let mut v7387: u32 = v7386 as u32;
    let mut v7388: u32 = v7387 << 1 as u64;
    let mut v7389: u32 = v7388 & 3036456598u32;
    let mut v7390: u32 = v7387.wrapping_add(1518228299u32);
    let mut v7391: u32 = v7390.wrapping_sub(v7389);
    let mut v7392: u64 = temari_payload_read_sized::<8>(ctx, (*s).v430);
    let mut v7393: u32 = v7392 as u32;
    let mut v7394: u32 = v7393 << 1 as u64;
    let mut v7395: u32 = v7394 & 2326072700u32;
    let mut v7396: u32 = v7393.wrapping_add(1163036350u32);
    let mut v7397: u32 = v7396.wrapping_sub(v7395);
    let mut v7398: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1890);
    let mut v7399: u32 = v7398 as u32;
    let mut v7400: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2188);
    let mut v7401: u64 = v7400 ^ v7398;
    let mut v7402: u32 = v7401 as u32;
    let mut v7403: u64 = temari_payload_read_sized::<4>(ctx, (*s).v46);
    let mut v7404: u32 = v7403 as u32;
    let mut v7405: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1165);
    let mut v7406: u32 = v7405 as u32;
    let mut v7407: u32 = v7391 ^ v7397;
    let mut v7408: u32 = v7407 ^ v7404;
    let mut v7409: u32 = v7408 ^ v7406;
    let mut v7410: u32 = v7409 ^ v7402;
    let mut v7411: u32 = v7410 ^ v7385;
    let mut v7412: u32 = v7411 & 255u32;
    let mut v7413: u64 = v7412 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2197, v7413);
    let mut v7415: u32 = (v7411 as u64 >> 8 as u64)
        as u32;
    let mut v7416: u32 = v7415 & 255u32;
    let mut v7417: u32 = (*s).v7211 << 1 as u64;
    let mut v7418: u32 = v7417 & 2011939138u32;
    let mut v7419: u32 = (*s).v7211.wrapping_add(1005969569u32);
    let mut v7420: u32 = v7419.wrapping_sub(v7418);
    let mut v7421: u64 = temari_payload_read_sized::<8>(ctx, (*s).v7212);
    let mut v7422: u32 = v7421 as u32;
    let mut v7423: u32 = v7422 << 1 as u64;
    let mut v7424: u32 = v7423 & 2274630136u32;
    let mut v7425: u32 = v7422.wrapping_add(1137315068u32);
    let mut v7426: u32 = v7425.wrapping_sub(v7424);
    let mut v7427: u64 = temari_payload_read_sized::<4>(ctx, (*s).v172);
    let mut v7428: u32 = v7427 as u32;
    let mut v7429: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3002);
    let mut v7430: u32 = v7429 as u32;
    let mut v7431: u32 = v7420 ^ v7428;
    let mut v7432: u32 = v7431 ^ v7430;
    let mut v7433: u32 = v7432 ^ v7426;
    let mut v7434: u32 = v7433 ^ v7402;
    let mut v7435: u32 = v7434 ^ v7385;
    let mut v7436: u64 = v7435 as u64;
    let mut v7437: u32 = v7435 & 255u32;
    temari_payload_write_sized::<4>(ctx, (*s).v2152, v7436);
    let mut v7439: u32 = v7416 ^ 40u32;
    let mut v7440: u32 = (v7411 as u64 >> 7 as u64)
        as u32;
    let mut v7441: u32 = v7440 & 390u32;
    let mut v7442: u32 = v7439.wrapping_sub(v7441);
    let mut v7443: u32 = v7442.wrapping_add(4205632707u32);
    let mut v7444: u32 = v7443 ^ 1753807296u32;
    let mut v7445: u32 = v7444 << 1 as u64;
    let mut v7446: u32 = v7445 & 67637020u32;
    let mut v7447: u32 = v7444.wrapping_add(2873450382u32);
    let mut v7448: u32 = v7447.wrapping_sub(v7446);
    let mut v7449: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6805);
    let mut v7450: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2490);
    let mut v7451: u32 = (v7435 as u64 >> 8 as u64)
        as u32;
    let mut v7452: u32 = v7451 & 255u32;
    let mut v7453: u32 = v7452 ^ 24u32;
    let mut v7454: u32 = v7453 << 1 as u64;
    let mut v7455: u32 = v7454 & 144u32;
    let mut v7456: u32 = v7453.wrapping_add(2845299784u32);
    let mut v7457: u32 = v7456.wrapping_sub(v7455);
    let mut v7458: u64 = v7450 ^ v7449;
    let mut v7459: u32 = v7458 as u32;
    let mut v7460: u32 = v7385 ^ v7459;
    let mut v7461: u32 = v7460 ^ 1937138838u32;
    let mut v7462: u64 = v7461 as u64;
    let mut v7463: u64 = v7462 << 33 as u64;
    let mut v7464: u64 = v7460 as u64;
    let mut v7465: u64 = v7464 << 1 as u64;
    let mut v7466: u64 = v7463 | v7465;
    let mut v7467: u64 = v7400 << 33 as u64;
    let mut v7468: u64 = v7400 << 1 as u64;
    let mut v7469: u64 = v7468 & (4294967296 as u64);
    let mut v7470: u64 = v7469 | v7467;
    let mut v7471: u64 = v7466 ^ v7470;
    let mut v7472: u64 = v7471 >> 32 as u64;
    let mut v7473: u32 = v7472 as u32;
    let mut v7474: u32 = v7473 ^ 1056262374u32;
    let mut v7475: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3781);
    let mut v7476: u32 = v7475 as u32;
    let mut v7477: u32 = v7476 << 1 as u64;
    let mut v7478: u32 = v7477 & 2339459012u32;
    let mut v7479: u32 = v7476.wrapping_add(1169729506u32);
    let mut v7480: u32 = v7479.wrapping_sub(v7478);
    let mut v7481: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3735);
    let mut v7482: u32 = v7481 as u32;
    let mut v7483: u32 = v7482 << 1 as u64;
    let mut v7484: u32 = v7483 & 3451759854u32;
    let mut v7485: u32 = v7482.wrapping_add(1725879927u32);
    let mut v7486: u32 = v7485.wrapping_sub(v7484);
    let mut v7487: u32 = v7486 ^ 1725879927u32;
    let mut v7488: u32 = v7480 ^ 1169729506u32;
    let mut v7489: u32 = v7487 | v7488;
    let mut v7490: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v7474 as u64
    } else {
        (v7474 as u64)
            << (31 as u64 & 31 as u64)
            | v7474 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7491: u32 = v7489 << 1 as u64;
    let mut v7492: u32 = v7491 & 2749826092u32;
    let mut v7493: u32 = v7489.wrapping_add(1374913046u32);
    let mut v7494: u32 = v7493.wrapping_sub(v7492);
    let mut v7495: u32 = v7494 ^ v7399;
    let mut v7496: u32 = v7495 ^ v7490;
    let mut v7497: u64 = v7496 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v3002, v7497);
    let mut v7499: u32 = (v7496 as u64 >> 8 as u64)
        as u32;
    let mut v7500: u32 = v7499 & 255u32;
    let mut v7501: u32 = v7500 ^ 111u32;
    let mut v7502: u32 = v7501 << 1 as u64;
    let mut v7503: u32 = v7502 & 154u32;
    let mut v7504: u32 = v7501.wrapping_add(1942403661u32);
    let mut v7505: u32 = v7504.wrapping_sub(v7503);
    let mut v7506: u64 = temari_payload_read_sized::<8>(ctx, (*s).v395);
    let mut v7507: u32 = v7506 as u32;
    let mut v7508: u32 = v7507 << 1 as u64;
    let mut v7509: u32 = v7508 & 74939370u32;
    let mut v7510: u32 = v7507.wrapping_add(37469685u32);
    let mut v7511: u32 = v7510.wrapping_sub(v7509);
    let mut v7512: u64 = temari_payload_read_sized::<8>(ctx, (*s).v50);
    let mut v7513: u32 = v7512 as u32;
    let mut v7514: u32 = v7513 << 1 as u64;
    let mut v7515: u32 = v7514 & 1358614244u32;
    let mut v7516: u32 = v7513.wrapping_add(679307122u32);
    let mut v7517: u32 = v7516.wrapping_sub(v7515);
    let mut v7518: u32 = v7517 ^ 679307122u32;
    let mut v7519: u32 = v7511 ^ 37469685u32;
    let mut v7520: u32 = v7518 | v7519;
    let mut v7521: u32 = v7520 << 1 as u64;
    let mut v7522: u32 = v7521 & 495326918u32;
    let mut v7523: u32 = v7520.wrapping_add(247663459u32);
    let mut v7524: u32 = v7523.wrapping_sub(v7522);
    let mut v7525: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1003);
    let mut v7526: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1228);
    let mut v7527: u64 = v7525 ^ v7526;
    let mut v7528: u64 = v7527 ^ v7401;
    let mut v7529: u32 = v7528 as u32;
    let mut v7530: u32 = v7524 ^ v7529;
    let mut v7531: u32 = v7530 ^ v7385;
    let mut v7532: u32 = (v7411 as u64 >> 24 as u64)
        as u32;
    let mut v7533: u32 = v7532 ^ 111u32;
    let mut v7534: u64 = v7533 as u64;
    let mut v7535: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1827);
    let mut v7536: u64 = v7534 << 2 as u64;
    let mut v7537: u64 = v7535.wrapping_add(v7536);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7537);
    let mut v7539: u64 = temari_payload_read_sized::<4>(ctx, v7537);
    let mut v7540: u64 = v7539 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7212, v7540);
    let mut v7542: u64 = v7534
        ^ (4071448790299709472 as u64);
    let mut v7543: u32 = v7533 << 1 as u64;
    let mut v7544: u32 = v7543 & 446u32;
    let mut v7545: u64 = v7544 as u64;
    let mut v7546: u32 = (v7531 as u64 >> 24 as u64)
        as u32;
    let mut v7547: u32 = v7546 ^ 126u32;
    let mut v7548: u64 = v7547 as u64;
    let mut v7549: u64 = v7542.wrapping_add(v7534);
    let mut v7550: u64 = v7549.wrapping_sub(v7545);
    let mut v7551: u64 = v7550.wrapping_add(v7548);
    let mut v7552: u64 = v7551 << 2 as u64;
    let mut v7553: u64 = v7535
        .wrapping_add(2160948912510713728 as u64);
    let mut v7554: u64 = v7553.wrapping_add(v7552);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7554);
    let mut v7556: u64 = temari_payload_read_sized::<4>(ctx, v7554);
    let mut v7557: u32 = v7556 as u32;
    let mut v7558: u64 = v7548
        ^ (1316848062961844256 as u64);
    let mut v7559: u32 = v7547 << 1 as u64;
    let mut v7560: u32 = v7559 & 446u32;
    let mut v7561: u64 = v7560 as u64;
    let mut v7562: u32 = (v7435 as u64 >> 24 as u64)
        as u32;
    let mut v7563: u32 = v7562 ^ 8u32;
    let mut v7564: u64 = v7563 as u64;
    let mut v7565: u64 = v7558.wrapping_add(v7564);
    let mut v7566: u64 = v7565.wrapping_sub(v7561);
    let mut v7567: u64 = v7566 << 2 as u64;
    let mut v7568: u64 = v7554
        .wrapping_add(13179351821862174592 as u64);
    let mut v7569: u64 = v7568.wrapping_add(v7567);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7569);
    let mut v7571: u64 = temari_payload_read_sized::<4>(ctx, v7569);
    let mut v7572: u64 = v7571 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1827, v7572);
    let mut v7574: u32 = (v7411 as u64 >> 16 as u64)
        as u32;
    let mut v7575: u32 = v7574 & 255u32;
    let mut v7576: u32 = v7575 ^ 248u32;
    let mut v7577: u32 = v7576 << 1 as u64;
    let mut v7578: u32 = v7577 & 304u32;
    let mut v7579: u32 = v7576.wrapping_add(282493080u32);
    let mut v7580: u32 = v7579.wrapping_sub(v7578);
    let mut v7581: u32 = v7580 ^ 5019163u32;
    let mut v7582: u32 = v7581 << 1 as u64;
    let mut v7583: u32 = v7582 & 556920970u32;
    let mut v7584: u32 = v7581.wrapping_add(1457125445u32);
    let mut v7585: u32 = v7584.wrapping_sub(v7583);
    let mut v7586: u64 = v7564
        ^ (4035296324752646208 as u64);
    let mut v7587: u32 = v7563 << 1 as u64;
    let mut v7588: u32 = v7587 & 382u32;
    let mut v7589: u64 = v7588 as u64;
    let mut v7590: u64 = v7586.wrapping_sub(v7589);
    let mut v7591: u32 = v7585 ^ 1178856965u32;
    let mut v7592: u64 = v7591 as u64;
    let mut v7593: u64 = v7590.wrapping_add(v7592);
    let mut v7594: u64 = v7593 << 2 as u64;
    let mut v7595: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7557 as u64
    } else {
        (v7557 as u64)
            << (8 as u64 & 31 as u64)
            | v7557 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7596: u64 = v7594
        .wrapping_add(2305558774698966784 as u64);
    let mut v7597: u64 = v7596.wrapping_add(v7569);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7597);
    let mut v7599: u64 = temari_payload_read_sized::<4>(ctx, v7597);
    let mut v7600: u32 = v7599 as u32;
    let mut v7601: u32 = v7595 ^ v7600;
    let mut v7602: u64 = v7601 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v46, v7602);
    let mut v7604: u64 = v7592
        ^ (83879550601142784 as u64);
    let mut v7605: u32 = v7591 << 1 as u64;
    let mut v7606: u32 = v7605 & 2097134590u32;
    let mut v7607: u64 = v7606 as u64;
    let mut v7608: u32 = v7448 ^ 962689558u32;
    let mut v7609: u64 = v7608 as u64;
    let mut v7610: u64 = v7604.wrapping_add(v7609);
    let mut v7611: u64 = v7610.wrapping_sub(v7607);
    let mut v7612: u64 = v7611 << 2 as u64;
    let mut v7613: u64 = v7612
        .wrapping_add(18111225871304980480 as u64);
    let mut v7614: u64 = v7613.wrapping_add(v7597);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7614);
    let mut v7616: u64 = temari_payload_read_sized::<4>(ctx, v7614);
    let mut v7617: u32 = v7616 as u32;
    let mut v7618: u32 = v7437 ^ 104u32;
    let mut v7619: u32 = v7618 << 1 as u64;
    let mut v7620: u32 = v7619 & 94u32;
    let mut v7621: u32 = v7618.wrapping_add(440696623u32);
    let mut v7622: u32 = v7621.wrapping_sub(v7620);
    let mut v7623: u32 = v7622 ^ 158093110u32;
    let mut v7624: u32 = v7623 << 1 as u64;
    let mut v7625: u32 = v7624 & 608925636u32;
    let mut v7626: u32 = v7623.wrapping_add(381008866u32);
    let mut v7627: u32 = v7626.wrapping_sub(v7625);
    let mut v7628: u64 = v7609
        ^ (721209293453947136 as u64);
    let mut v7629: u64 = v7609 << 1 as u64;
    let mut v7630: u64 = v7629 & (4260306430 as u64);
    let mut v7631: u64 = v7628.wrapping_sub(v7630);
    let mut v7632: u32 = v7627 ^ 94211010u32;
    let mut v7633: u64 = v7632 as u64;
    let mut v7634: u64 = v7631.wrapping_add(v7633);
    let mut v7635: u64 = v7634 << 2 as u64;
    let mut v7636: u64 = v7635
        .wrapping_add(15561906899893763072 as u64);
    let mut v7637: u64 = v7636.wrapping_add(v7614);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7637);
    let mut v7639: u64 = temari_payload_read_sized::<4>(ctx, v7637);
    let mut v7640: u64 = v7639 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v172, v7640);
    let mut v7642: u32 = v7457 ^ 1989402058u32;
    let mut v7643: u32 = v7642 << 1 as u64;
    let mut v7644: u32 = v7643 & 603981564u32;
    let mut v7645: u32 = v7642.wrapping_add(2453668734u32);
    let mut v7646: u32 = v7645.wrapping_sub(v7644);
    let mut v7647: u64 = v7633
        ^ (3317042035382552576 as u64);
    let mut v7648: u64 = v7633 << 1 as u64;
    let mut v7649: u64 = v7648 & (3220697086 as u64);
    let mut v7650: u32 = v7646 ^ 1296304750u32;
    let mut v7651: u64 = v7650 as u64;
    let mut v7652: u64 = v7647.wrapping_add(v7651);
    let mut v7653: u64 = v7652.wrapping_sub(v7649);
    let mut v7654: u64 = v7653 << 2 as u64;
    let mut v7655: u64 = v7654
        .wrapping_add(5178575932179341312 as u64);
    let mut v7656: u64 = v7655.wrapping_add(v7637);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7656);
    let mut v7658: u64 = temari_payload_read_sized::<4>(ctx, v7656);
    let mut v7659: u64 = v7658 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2490, v7659);
    let mut v7661: u32 = v7531 & 255u32;
    let mut v7662: u32 = v7661 ^ 128u32;
    let mut v7663: u32 = v7662 << 1 as u64;
    let mut v7664: u32 = v7663 & 486u32;
    let mut v7665: u32 = v7662.wrapping_add(491240691u32);
    let mut v7666: u32 = v7665.wrapping_sub(v7664);
    let mut v7667: u32 = v7666 ^ 155658938u32;
    let mut v7668: u32 = v7667 << 1 as u64;
    let mut v7669: u32 = v7668 & 1978u32;
    let mut v7670: u32 = v7667.wrapping_add(169632733u32);
    let mut v7671: u32 = v7670.wrapping_sub(v7669);
    let mut v7672: u64 = v7651
        ^ (1304097859620177090 as u64);
    let mut v7673: u64 = v7651 << 1 as u64;
    let mut v7674: u64 = v7673 & (3925603962 as u64);
    let mut v7675: u64 = v7672.wrapping_sub(v7674);
    let mut v7676: u32 = v7671 ^ 505214331u32;
    let mut v7677: u64 = v7676 as u64;
    let mut v7678: u64 = v7675.wrapping_add(v7677);
    let mut v7679: u64 = v7678 << 2 as u64;
    let mut v7680: u64 = v7656
        .wrapping_add(13230352635228843256 as u64);
    let mut v7681: u64 = v7680.wrapping_add(v7679);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7681);
    let mut v7683: u64 = temari_payload_read_sized::<4>(ctx, v7681);
    let mut v7684: u32 = v7683 as u32;
    let mut v7685: u64 = v7677
        ^ (1227656546969850368 as u64);
    let mut v7686: u64 = v7677 << 1 as u64;
    let mut v7687: u64 = v7686 & (4149992446 as u64);
    let mut v7688: u32 = v7505 ^ 3050541638u32;
    let mut v7689: u32 = v7688 << 1 as u64;
    let mut v7690: u32 = v7689 & 2147485404u32;
    let mut v7691: u32 = v7688.wrapping_add(1763710830u32);
    let mut v7692: u32 = v7691.wrapping_sub(v7690);
    let mut v7693: u32 = v7692 ^ 2939502382u32;
    let mut v7694: u64 = v7693 as u64;
    let mut v7695: u64 = v7685.wrapping_add(v7694);
    let mut v7696: u64 = v7695.wrapping_sub(v7687);
    let mut v7697: u64 = v7696 << 2 as u64;
    let mut v7698: u64 = v7681
        .wrapping_add(13536117885830150144 as u64);
    let mut v7699: u64 = v7698.wrapping_add(v7697);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7699);
    let mut v7701: u64 = temari_payload_read_sized::<4>(ctx, v7699);
    let mut v7702: u32 = v7701 as u32;
    let mut v7703: u64 = v7694
        ^ (55875806541910018 as u64);
    let mut v7704: u64 = v7694 << 1 as u64;
    let mut v7705: u64 = v7704 & (4279230458 as u64);
    let mut v7706: u64 = v7703.wrapping_sub(v7705);
    let mut v7707: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2197);
    let mut v7708: u32 = v7707 as u32;
    let mut v7709: u32 = v7708 ^ 114u32;
    let mut v7710: u32 = v7709 << 1 as u64;
    let mut v7711: u32 = v7710 & 216u32;
    let mut v7712: u32 = v7709.wrapping_add(260571244u32);
    let mut v7713: u32 = v7712.wrapping_sub(v7711);
    let mut v7714: u32 = v7713 ^ 52699757u32;
    let mut v7715: u32 = v7714 << 1 as u64;
    let mut v7716: u32 = v7715 & 289952880u32;
    let mut v7717: u32 = v7714.wrapping_add(144976440u32);
    let mut v7718: u32 = v7717.wrapping_sub(v7716);
    let mut v7719: u32 = v7718 ^ 67635378u32;
    let mut v7720: u64 = v7719 as u64;
    let mut v7721: u64 = v7706.wrapping_add(v7720);
    let mut v7722: u64 = v7721 << 2 as u64;
    let mut v7723: u64 = v7699
        .wrapping_add(18223240847541911544 as u64);
    let mut v7724: u64 = v7723.wrapping_add(v7722);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7724);
    let mut v7726: u64 = temari_payload_read_sized::<4>(ctx, v7724);
    let mut v7727: u32 = v7726 as u32;
    let mut v7728: u64 = v7720
        ^ (2467990187985213446 as u64);
    let mut v7729: u64 = v7720 << 1 as u64;
    let mut v7730: u64 = v7729 & (8589660146 as u64);
    let mut v7731: u64 = v7728.wrapping_sub(v7730);
    let mut v7732: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2152);
    let mut v7733: u32 = v7732 as u32;
    let mut v7734: u32 = (v7733 as u64 >> 16 as u64)
        as u32;
    let mut v7735: u32 = v7734 & 255u32;
    let mut v7736: u32 = v7735 ^ 60u32;
    let mut v7737: u32 = v7736 << 1 as u64;
    let mut v7738: u32 = v7737 & 376u32;
    let mut v7739: u32 = v7736.wrapping_add(1673916u32);
    let mut v7740: u32 = v7739.wrapping_sub(v7738);
    let mut v7741: u32 = v7740 ^ 608940u32;
    let mut v7742: u32 = v7741 << 1 as u64;
    let mut v7743: u32 = v7742 & 2098522u32;
    let mut v7744: u32 = v7741.wrapping_add(656221869u32);
    let mut v7745: u32 = v7744.wrapping_sub(v7743);
    let mut v7746: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3564);
    let mut v7747: u64 = v7746 << 1 as u64;
    let mut v7748: u64 = v7747 & (4055301656 as u64);
    let mut v7749: u64 = v7746
        .wrapping_add(2027650828 as u64);
    let mut v7750: u64 = v7749.wrapping_sub(v7748);
    let mut v7751: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3789);
    let mut v7752: u64 = v7751 << 1 as u64;
    let mut v7753: u64 = v7752 & (2393087268 as u64);
    let mut v7754: u64 = v7751
        .wrapping_add(1196543634 as u64);
    let mut v7755: u64 = v7754.wrapping_sub(v7753);
    let mut v7756: u64 = v7750 ^ (2027650828 as u64);
    let mut v7757: u64 = v7755 ^ (1196543634 as u64);
    let mut v7758: u64 = v7757 | v7756;
    let mut v7759: u32 = v7745 ^ 655222441u32;
    let mut v7760: u64 = v7759 as u64;
    let mut v7761: u64 = v7731.wrapping_add(v7760);
    let mut v7762: u64 = v7761 << 2 as u64;
    let mut v7763: u64 = v7724
        .wrapping_add(8574783321768697832 as u64);
    let mut v7764: u64 = v7763.wrapping_add(v7762);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7764);
    let mut v7766: u64 = temari_payload_read_sized::<4>(ctx, (*s).v200);
    let mut v7767: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3803);
    let mut v7768: u64 = v7767 ^ v7766;
    let mut v7769: u32 = v7768 as u32;
    let mut v7770: u64 = v7768 & (4294967295 as u64);
    let mut v7771: u64 = v7758 << 1 as u64;
    let mut v7772: u64 = v7771 & (1766760716 as u64);
    let mut v7773: u64 = v7758.wrapping_sub(v7772);
    let mut v7774: u32 = v7773 as u32;
    let mut v7775: u32 = v7774.wrapping_add(883380358u32);
    temari_payload_write_sized::<4>(ctx, (*s).v200, v7770);
    let mut v7777: u64 = temari_payload_read_sized::<4>(ctx, v7764);
    let mut v7778: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7617 as u64
    } else {
        (v7617 as u64)
            << (24 as u64 & 31 as u64)
            | v7617 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7779: u64 = temari_payload_read_sized::<4>(ctx, (*s).v172);
    let mut v7780: u32 = v7779 as u32;
    let mut v7781: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7780 as u64
    } else {
        (v7780 as u64)
            << (16 as u64 & 31 as u64)
            | v7780 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7782: u32 = (v7531 as u64 >> 8 as u64)
        as u32;
    let mut v7783: u32 = v7782 & 255u32;
    let mut v7784: u32 = v7781 ^ v7778;
    let mut v7785: u64 = v7760
        ^ (867017841626316833 as u64);
    let mut v7786: u64 = v7760 << 1 as u64;
    let mut v7787: u64 = v7786 & (3219128252 as u64);
    let mut v7788: u32 = (v7531 as u64 >> 16 as u64)
        as u32;
    let mut v7789: u32 = v7788 & 255u32;
    let mut v7790: u32 = v7789 ^ 175u32;
    let mut v7791: u32 = v7790 << 1 as u64;
    let mut v7792: u32 = v7791 & 146u32;
    let mut v7793: u32 = v7790.wrapping_add(5573961u32);
    let mut v7794: u32 = v7793.wrapping_sub(v7792);
    let mut v7795: u32 = v7794 ^ 3689843u32;
    let mut v7796: u32 = v7795 << 1 as u64;
    let mut v7797: u32 = v7796 & 5246306u32;
    let mut v7798: u32 = v7795.wrapping_add(1354251953u32);
    let mut v7799: u32 = v7798.wrapping_sub(v7797);
    let mut v7800: u32 = v7799 ^ 1356168944u32;
    let mut v7801: u64 = v7800 as u64;
    let mut v7802: u64 = v7785.wrapping_add(v7801);
    let mut v7803: u64 = v7802.wrapping_sub(v7787);
    let mut v7804: u64 = v7803 << 2 as u64;
    let mut v7805: u64 = v7764
        .wrapping_add(14978672707204284284 as u64);
    let mut v7806: u64 = v7805.wrapping_add(v7804);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7806);
    let mut v7808: u64 = temari_payload_read_sized::<4>(ctx, v7806);
    let mut v7809: u32 = v7808 as u32;
    let mut v7810: u32 = v7784 ^ v7809;
    let mut v7811: u64 = v7810 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v172, v7811);
    let mut v7813: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3002);
    let mut v7814: u32 = v7813 as u32;
    let mut v7815: u32 = v7814 & 255u32;
    let mut v7816: u64 = v7801
        ^ (151645367812495380 as u64);
    let mut v7817: u32 = v7800 << 1 as u64;
    let mut v7818: u32 = v7817 & 1332203478u32;
    let mut v7819: u64 = v7818 as u64;
    let mut v7820: u64 = v7816.wrapping_sub(v7819);
    let mut v7821: u64 = v7813 >> 16 as u64;
    let mut v7822: u64 = v7821 & (255 as u64);
    let mut v7823: u64 = v7822 ^ (1 as u64);
    let mut v7824: u64 = v7813 >> 15 as u64;
    let mut v7825: u64 = v7824 & (112 as u64);
    let mut v7826: u64 = v7823.wrapping_sub(v7825);
    let mut v7827: u64 = v7826
        .wrapping_add(636860728 as u64);
    let mut v7828: u64 = v7827 ^ (100506032 as u64);
    let mut v7829: u64 = v7828 << 1 as u64;
    let mut v7830: u64 = v7829 & (1073746864 as u64);
    let mut v7831: u64 = v7828.wrapping_sub(v7830);
    let mut v7832: u64 = v7831
        .wrapping_add(1918929368 as u64);
    let mut v7833: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3765);
    let mut v7834: u64 = v7833 ^ (4261281160 as u64);
    let mut v7835: u64 = v7833 << 1 as u64;
    let mut v7836: u64 = v7835 & (4227595024 as u64);
    let mut v7837: u64 = v7836.wrapping_add(v7834);
    let mut v7838: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3773);
    let mut v7839: u64 = v7838 ^ (1599995645 as u64);
    let mut v7840: u64 = v7837.wrapping_add(v7839);
    let mut v7841: u64 = v7838 << 1 as u64;
    let mut v7842: u64 = v7841 & (3199991290 as u64);
    let mut v7843: u64 = v7840.wrapping_add(v7842);
    let mut v7844: u32 = v7843 as u32;
    let mut v7845: u32 = v7844 << 1 as u64;
    let mut v7846: u32 = v7845.wrapping_add(1162348278u32);
    let mut v7847: u32 = v7846 & 3208862500u32;
    let mut v7848: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1827);
    let mut v7849: u32 = v7848 as u32;
    let mut v7850: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7849 as u64
    } else {
        (v7849 as u64)
            << (8 as u64 & 31 as u64)
            | v7849 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7851: u32 = v7844.wrapping_add(38121741u32);
    let mut v7852: u32 = v7851.wrapping_sub(v7847);
    let mut v7853: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7727 as u64
    } else {
        (v7727 as u64)
            << (16 as u64 & 31 as u64)
            | v7727 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7854: u64 = v7832 ^ (1382590905 as u64);
    let mut v7855: u64 = v7820.wrapping_add(v7854);
    let mut v7856: u64 = v7855 << 2 as u64;
    let mut v7857: u64 = v7806
        .wrapping_add(17840162602459570096 as u64);
    let mut v7858: u64 = v7857.wrapping_add(v7856);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7858);
    let mut v7860: u64 = temari_payload_read_sized::<4>(ctx, v7858);
    let mut v7861: u32 = v7860 as u32;
    let mut v7862: u32 = v7853 ^ v7850;
    let mut v7863: u32 = v7862 ^ v7861;
    let mut v7864: u32 = v7863 ^ v7852;
    let mut v7865: u32 = v7864 ^ v7769;
    let mut v7866: u64 = v7865 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1003, v7866);
    let mut v7868: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7212);
    let mut v7869: u32 = v7868 as u32;
    let mut v7870: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7869 as u64
    } else {
        (v7869 as u64)
            << (8 as u64 & 31 as u64)
            | v7869 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7871: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7684 as u64
    } else {
        (v7684 as u64)
            << (16 as u64 & 31 as u64)
            | v7684 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7872: u32 = v7783 ^ 180u32;
    let mut v7873: u32 = v7872 << 1 as u64;
    let mut v7874: u32 = v7873 & 252u32;
    let mut v7875: u32 = v7872.wrapping_add(2027209342u32);
    let mut v7876: u32 = v7875.wrapping_sub(v7874);
    let mut v7877: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7702 as u64
    } else {
        (v7702 as u64)
            << (24 as u64 & 31 as u64)
            | v7702 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7878: u32 = v7877 ^ v7871;
    let mut v7879: u32 = v7878 ^ v7870;
    let mut v7880: u32 = v7879 & 3184653706u32;
    let mut v7881: u32 = v7880 ^ 135307394u32;
    let mut v7882: u32 = v7881 << 1 as u64;
    let mut v7883: u32 = v7882 & 1350787860u32;
    let mut v7884: u32 = v7881.wrapping_add(1783083407u32);
    let mut v7885: u32 = v7884.wrapping_sub(v7883);
    let mut v7886: u32 = v7885 ^ 709858061u32;
    let mut v7887: u32 = v7886 << 1 as u64;
    let mut v7888: u32 = v7887 & 2029484888u32;
    let mut v7889: u32 = v7886.wrapping_add(1014742445u32);
    let mut v7890: u32 = v7889.wrapping_sub(v7888);
    let mut v7891: u32 = v7879 & 1110313589u32;
    let mut v7892: u32 = v7891 ^ 1074006021u32;
    let mut v7893: u32 = v7892 << 1 as u64;
    let mut v7894: u32 = v7893 & 2152988874u32;
    let mut v7895: u32 = v7892.wrapping_add(1903895919u32);
    let mut v7896: u32 = v7895.wrapping_sub(v7894);
    let mut v7897: u32 = v7896 ^ 480978286u32;
    let mut v7898: u32 = v7897 << 1 as u64;
    let mut v7899: u32 = v7898 & 42209600u32;
    let mut v7900: u32 = v7897.wrapping_add(289639584u32);
    let mut v7901: u32 = v7900.wrapping_sub(v7899);
    let mut v7902: u32 = v7901 ^ 1016562852u32;
    let mut v7903: u32 = v7890 ^ 1952661421u32;
    let mut v7904: u32 = v7903 | v7902;
    let mut v7905: u32 = v7904 << 1 as u64;
    let mut v7906: u32 = v7905 & 3996827412u32;
    let mut v7907: u32 = v7904.wrapping_add(1998413706u32);
    let mut v7908: u32 = v7907.wrapping_sub(v7906);
    let mut v7909: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1760);
    let mut v7910: u32 = v7909 as u32;
    let mut v7911: u64 = v7832
        ^ (3477081484467669535 as u64);
    let mut v7912: u64 = v7854 << 1 as u64;
    let mut v7913: u64 = v7912 & (6354352306 as u64);
    let mut v7914: u32 = v7876 ^ 877740591u32;
    let mut v7915: u32 = v7914 << 1 as u64;
    let mut v7916: u32 = v7915 & 2281768600u32;
    let mut v7917: u32 = v7914.wrapping_add(1464895308u32);
    let mut v7918: u32 = v7917.wrapping_sub(v7916);
    let mut v7919: u32 = v7918 ^ 466945988u32;
    let mut v7920: u64 = v7919 as u64;
    let mut v7921: u64 = v7911.wrapping_add(v7920);
    let mut v7922: u64 = v7921.wrapping_sub(v7913);
    let mut v7923: u64 = v7922 << 2 as u64;
    let mut v7924: u64 = v7920
        ^ (2487397667803509248 as u64);
    let mut v7925: u64 = v7920 << 1 as u64;
    let mut v7926: u64 = v7925 & (4141849598 as u64);
    let mut v7927: u64 = v7924.wrapping_sub(v7926);
    let mut v7928: u32 = (v7814 as u64 >> 24 as u64)
        as u32;
    let mut v7929: u64 = v7858
        .wrapping_add(4538418132494020968 as u64);
    let mut v7930: u64 = v7929.wrapping_add(v7923);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7930);
    let mut v7932: u32 = v7928 ^ 77u32;
    let mut v7933: u64 = v7932 as u64;
    let mut v7934: u64 = v7927.wrapping_add(v7933);
    let mut v7935: u64 = v7934 << 2 as u64;
    let mut v7936: u64 = v7935
        .wrapping_add(8497153402495514624 as u64);
    let mut v7937: u64 = v7936.wrapping_add(v7930);
    let mut v7938: u64 = temari_payload_read_sized::<4>(ctx, v7930);
    let mut v7939: u64 = v7938 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2197, v7939);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7937);
    let mut v7942: u64 = temari_payload_read_sized::<4>(ctx, v7937);
    let mut v7943: u64 = v7942 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3781, v7943);
    let mut v7945: u64 = v7933
        ^ (3144725027780296782 as u64);
    let mut v7946: u32 = v7932 << 1 as u64;
    let mut v7947: u32 = v7946 & 354u32;
    let mut v7948: u64 = v7947 as u64;
    let mut v7949: u64 = v7945.wrapping_sub(v7948);
    let mut v7950: u32 = v7815 ^ 169u32;
    let mut v7951: u32 = v7950 << 1 as u64;
    let mut v7952: u32 = v7951 & 98u32;
    let mut v7953: u32 = v7950.wrapping_add(2082823729u32);
    let mut v7954: u32 = v7953.wrapping_sub(v7952);
    let mut v7955: u32 = v7954 ^ 749558071u32;
    let mut v7956: u32 = v7955 << 1 as u64;
    let mut v7957: u32 = v7956 & 536872426u32;
    let mut v7958: u32 = v7955.wrapping_add(487873269u32);
    let mut v7959: u32 = v7958.wrapping_sub(v7957);
    let mut v7960: u32 = v7959 ^ 1302093221u32;
    let mut v7961: u64 = v7960 as u64;
    let mut v7962: u64 = v7949.wrapping_add(v7961);
    let mut v7963: u64 = v7962 << 2 as u64;
    let mut v7964: u64 = v7963
        .wrapping_add(5867843962588364488 as u64);
    let mut v7965: u64 = v7964.wrapping_add(v7937);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v7965);
    let mut v7967: u64 = temari_payload_read_sized::<4>(ctx, v7965);
    let mut v7968: u64 = v7967 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2188, v7968);
    let mut v7970: u64 = v7961
        ^ (45179774703895072 as u64);
    let mut v7971: u64 = v7961 << 1 as u64;
    let mut v7972: u64 = v7971 & (4084988862 as u64);
    let mut v7973: u64 = v7970.wrapping_sub(v7972);
    let mut v7974: u64 = v7777 ^ v7768;
    let mut v7975: u32 = v7974 as u32;
    let mut v7976: u32 = v7775 ^ v7975;
    let mut v7977: u32 = v7976 ^ v7910;
    let mut v7978: u32 = v7977 ^ v7908;
    let mut v7979: u64 = v7978 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v7212, v7979);
    let mut v7981: u32 = v7978 & 255u32;
    let mut v7982: u32 = v7981 ^ 111u32;
    let mut v7983: u32 = v7982 << 1 as u64;
    let mut v7984: u32 = v7983 & 396u32;
    let mut v7985: u32 = v7982.wrapping_add(1501382u32);
    let mut v7986: u32 = v7985.wrapping_sub(v7984);
    let mut v7987: u32 = v7986 ^ 452291u32;
    let mut v7988: u32 = v7987 << 1 as u64;
    let mut v7989: u32 = v7988 & 8186u32;
    let mut v7990: u32 = v7987.wrapping_add(178491389u32);
    let mut v7991: u32 = v7990.wrapping_sub(v7989);
    let mut v7992: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6511);
    let mut v7993: u32 = v7992 as u32;
    let mut v7994: u32 = v7993 & 16u32;
    let mut v7995: u32 = v7994.wrapping_add(21u32);
    let mut v7996: u32 = v7991 ^ 179536207u32;
    let mut v7997: u64 = v7996 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2152, v7997);
    let mut v7999: u64 = v7973.wrapping_add(v7997);
    let mut v8000: u64 = v7999 << 2 as u64;
    let mut v8001: u64 = v7965
        .wrapping_add(18266024974893971328 as u64);
    let mut v8002: u64 = v8001.wrapping_add(v8000);
    temari_payload_write_sized::<8>(ctx, (*s).v1760, v8002);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v8002);
    let mut v8005: u64 = temari_payload_read_sized::<4>(ctx, v8002);
    let mut v8006: u64 = v8005 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3002, v8006);
    temari_payload_write_sized::<4>(ctx, (*s).v6511, v8006);
    let mut v8009: u32 = v7995 & 16u32;
    let mut v8010: u32 = v8009 ^ 16u32;
    let mut v8011: u64 = v8010 as u64;
    let mut v8012: u64 = v8005 << v8011;
    let mut v8013: u64 = v8012 << 1 as u64;
    let mut v8014: u64 = v8013 & (4228385140 as u64);
    let mut v8015: u64 = v8012
        .wrapping_add(2114192570 as u64);
    let mut v8016: u64 = v8015.wrapping_sub(v8014);
    let mut v8017: u64 = v8016 ^ (2114192570 as u64);
    let mut v8018: u64 = v8009 as u64;
    let mut v8019: u64 = v8017 << v8018;
    let mut v8020: u64 = v8019 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1827, v8020);
    let mut v8022: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3287);
    let mut v8023: u32 = v8022 as u32;
    let mut v8024: u32 = v8023 & 2107582792u32;
    let mut v8025: u32 = v8024 ^ 286859584u32;
    let mut v8026: u32 = v8025 << 1 as u64;
    let mut v8027: u32 = v8026 & 1661469184u32;
    let mut v8028: u32 = v8025.wrapping_add(870617479u32);
    let mut v8029: u32 = v8028.wrapping_sub(v8027);
    let mut v8030: u32 = v8029 ^ 289505927u32;
    let mut v8031: u32 = v8030 << 1 as u64;
    let mut v8032: u32 = v8031 & 1230899728u32;
    let mut v8033: u32 = v8030.wrapping_add(615482793u32);
    let mut v8034: u32 = v8033.wrapping_sub(v8032);
    let mut v8035: u32 = v8034 ^ 3567895856u32;
    let mut v8036: u64 = temari_payload_read_sized::<8>(ctx, (*s).v101);
    let mut v8037: u32 = v8036 as u32;
    let mut v8038: u32 = v8035 & v8037;
    let mut v8039: u32 = v8038 << 1 as u64;
    let mut v8040: u32 = v8039 & 2033087888u32;
    let mut v8041: u32 = v8038.wrapping_add(1016543944u32);
    let mut v8042: u32 = v8041.wrapping_sub(v8040);
    let mut v8043: u32 = v8042 ^ 1016543944u32;
    let mut v8044: u64 = v8043 as u64;
    let mut v8045: u64 = temari_payload_read_sized::<8>(ctx, (*s).v111);
    let mut v8046: u64 = v8045 & (31 as u64);
    let mut v8047: u64 = v8044 >> v8046;
    temari_payload_write_sized::<8>(ctx, (*s).v1228, v8047);
    let mut v8049: u64 = temari_payload_read_sized::<4>(ctx, (*s).v117);
    let mut v8050: u32 = v8049 as u32;
    let mut v8051: u32 = v8035 & v8050;
    let mut v8052: u32 = v8051 << 1 as u64;
    let mut v8053: u32 = v8052 & 2180592230u32;
    let mut v8054: u32 = v8051.wrapping_add(1090296115u32);
    let mut v8055: u32 = v8054.wrapping_sub(v8053);
    let mut v8056: u32 = v8055 ^ 1090296115u32;
    let mut v8057: u64 = v8056 as u64;
    let mut v8058: u64 = temari_payload_read_sized::<8>(ctx, (*s).v280);
    let mut v8059: u64 = v8058 & (31 as u64);
    let mut v8060: u64 = v8057 << v8059;
    let mut v8061: u64 = v8060 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1165, v8061);
    let mut v8063: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3251);
    let mut v8064: u32 = v8063 as u32;
    let mut v8065: u32 = v8064 & 2107582792u32;
    let mut v8066: u32 = v8065 ^ 201926920u32;
    let mut v8067: u32 = v8066 << 1 as u64;
    let mut v8068: u32 = v8067 & 437785088u32;
    let mut v8069: u32 = v8066.wrapping_add(225185027u32);
    let mut v8070: u32 = v8069.wrapping_sub(v8068);
    let mut v8071: u32 = v8070 ^ 360524802u32;
    let mut v8072: u32 = v8071 << 1 as u64;
    let mut v8073: u32 = v8072 & 3895587840u32;
    let mut v8074: u32 = v8071.wrapping_add(1947793972u32);
    let mut v8075: u32 = v8074.wrapping_sub(v8073);
    let mut v8076: u32 = v8075 ^ 2385420460u32;
    let mut v8077: u64 = temari_payload_read_sized::<8>(ctx, (*s).v235);
    let mut v8078: u32 = v8077 as u32;
    let mut v8079: u32 = v8076 & v8078;
    let mut v8080: u32 = v8079 << 1 as u64;
    let mut v8081: u32 = v8080 & 3027072348u32;
    let mut v8082: u32 = v8079.wrapping_add(1513536174u32);
    let mut v8083: u32 = v8082.wrapping_sub(v8081);
    let mut v8084: u32 = v8083 ^ 1513536174u32;
    let mut v8085: u64 = v8084 as u64;
    let mut v8086: u64 = temari_payload_read_sized::<4>(ctx, (*s).v245);
    let mut v8087: u64 = v8086 & (31 as u64);
    let mut v8088: u64 = v8085 >> v8087;
    temari_payload_write_sized::<8>(ctx, (*s).v1560, v8088);
    let mut v8090: u64 = temari_payload_read_sized::<8>(ctx, (*s).v270);
    let mut v8091: u32 = v8090 as u32;
    let mut v8092: u32 = v8076 & v8091;
    let mut v8093: u32 = v8092 << 1 as u64;
    let mut v8094: u32 = v8093 & 1585810044u32;
    let mut v8095: u32 = v8092.wrapping_add(792905022u32);
    let mut v8096: u32 = v8095.wrapping_sub(v8094);
    let mut v8097: u32 = v8096 ^ 792905022u32;
    let mut v8098: u64 = v8097 as u64;
    let mut v8099: u64 = temari_payload_read_sized::<4>(ctx, (*s).v127);
    let mut v8100: u64 = v8099 & (31 as u64);
    let mut v8101: u64 = v8098 << v8100;
    let mut v8102: u64 = v8101 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v395, v8102);
    let mut v8104: u32 = v8076 & v8050;
    let mut v8105: u32 = v8104 << 1 as u64;
    let mut v8106: u32 = v8105 & 31315116u32;
    let mut v8107: u32 = v8104.wrapping_add(15657558u32);
    let mut v8108: u32 = v8107.wrapping_sub(v8106);
    let mut v8109: u32 = v8108 ^ 15657558u32;
    let mut v8110: u64 = v8109 as u64;
    let mut v8111: u64 = v8110 << v8059;
    let mut v8112: u64 = v8111 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v430, v8112);
    let mut v8114: u32 = v8076 & v8037;
    let mut v8115: u32 = v8114 << 1 as u64;
    let mut v8116: u32 = v8115 & 424191702u32;
    let mut v8117: u32 = v8114.wrapping_add(212095851u32);
    let mut v8118: u32 = v8117.wrapping_sub(v8116);
    let mut v8119: u32 = v8118 ^ 212095851u32;
    let mut v8120: u64 = v8119 as u64;
    let mut v8121: u64 = v8120 >> v8046;
    temari_payload_write_sized::<8>(ctx, (*s).v50, v8121);
    let mut v8123: u32 = v8035 & v8091;
    let mut v8124: u32 = v8123 << 1 as u64;
    let mut v8125: u32 = v8124 & 2541160088u32;
    let mut v8126: u32 = v8123.wrapping_add(1270580044u32);
    let mut v8127: u32 = v8126.wrapping_sub(v8125);
    let mut v8128: u32 = v8127 ^ 1270580044u32;
    let mut v8129: u64 = v8128 as u64;
    let mut v8130: u64 = v8129 << v8100;
    let mut v8131: u64 = v8130 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3735, v8131);
    let mut v8133: u32 = v8035 & v8078;
    let mut v8134: u32 = v8133 << 1 as u64;
    let mut v8135: u32 = v8134 & 3716933842u32;
    let mut v8136: u32 = v8133.wrapping_add(1858466921u32);
    let mut v8137: u32 = v8136.wrapping_sub(v8135);
    let mut v8138: u32 = v8137 ^ 1858466921u32;
    let mut v8139: u64 = v8138 as u64;
    let mut v8140: u64 = v8139 >> v8087;
    temari_payload_write_sized::<8>(ctx, (*s).v3564, v8140);
    let mut v8142: u32 = v8064 & 2077296514u32;
    let mut v8143: u32 = v8142 ^ 1778385026u32;
    let mut v8144: u32 = v8143 << 1 as u64;
    let mut v8145: u32 = v8144 & 92277764u32;
    let mut v8146: u32 = v8143.wrapping_add(116041310u32);
    let mut v8147: u32 = v8146.wrapping_sub(v8145);
    let mut v8148: u32 = v8147 ^ 48940639u32;
    let mut v8149: u32 = v8148 << 1 as u64;
    let mut v8150: u32 = v8149 & 111311346u32;
    let mut v8151: u32 = v8148.wrapping_add(56605945u32);
    let mut v8152: u32 = v8151.wrapping_sub(v8150);
    let mut v8153: u32 = v8152 ^ 2343425020u32;
    let mut v8154: u32 = v8153 & v8091;
    let mut v8155: u32 = v8154 << 1 as u64;
    let mut v8156: u32 = v8155 & 2395059014u32;
    let mut v8157: u32 = v8154.wrapping_add(1197529507u32);
    let mut v8158: u32 = v8157.wrapping_sub(v8156);
    let mut v8159: u32 = v8158 ^ 1197529507u32;
    let mut v8160: u64 = v8159 as u64;
    let mut v8161: u64 = v8160 << v8059;
    let mut v8162: u64 = v8161 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3789, v8162);
    let mut v8164: u32 = v8153 & v8078;
    let mut v8165: u32 = v8164 << 1 as u64;
    let mut v8166: u32 = v8165 & 1370855762u32;
    let mut v8167: u32 = v8164.wrapping_add(685427881u32);
    let mut v8168: u32 = v8167.wrapping_sub(v8166);
    let mut v8169: u32 = v8168 ^ 685427881u32;
    let mut v8170: u64 = v8169 as u64;
    let mut v8171: u64 = v8170 >> v8046;
    temari_payload_write_sized::<8>(ctx, (*s).v3773, v8171);
    let mut v8173: u32 = v8153 & v8037;
    let mut v8174: u32 = v8173 << 1 as u64;
    let mut v8175: u32 = v8174 & 1058575714u32;
    let mut v8176: u32 = v8173.wrapping_add(529287857u32);
    let mut v8177: u32 = v8176.wrapping_sub(v8175);
    let mut v8178: u32 = v8177 ^ 529287857u32;
    let mut v8179: u64 = v8178 as u64;
    let mut v8180: u64 = v8179 >> v8087;
    temari_payload_write_sized::<8>(ctx, (*s).v3765, v8180);
    let mut v8182: u64 = temari_payload_read_sized::<4>(ctx, (*s).v117);
    let mut v8183: u32 = v8182 as u32;
    let mut v8184: u32 = v8153 & v8183;
    let mut v8185: u32 = v8184 << 1 as u64;
    let mut v8186: u32 = v8185 & 569231580u32;
    let mut v8187: u32 = v8184.wrapping_add(284615790u32);
    let mut v8188: u32 = v8187.wrapping_sub(v8186);
    let mut v8189: u32 = v8188 ^ 284615790u32;
    let mut v8190: u64 = v8189 as u64;
    let mut v8191: u64 = v8190 << v8059;
    let mut v8192: u64 = v8191 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3757, v8192);
    let mut v8194: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3287);
    let mut v8195: u32 = v8194 as u32;
    let mut v8196: u32 = v8195 & 2077296514u32;
    let mut v8197: u32 = v8196 ^ 402654080u32;
    let mut v8198: u32 = v8197 << 1 as u64;
    let mut v8199: u32 = v8198 & 1671564288u32;
    let mut v8200: u32 = v8197.wrapping_add(835956345u32);
    let mut v8201: u32 = v8200.wrapping_sub(v8199);
    let mut v8202: u32 = v8201 ^ 357811833u32;
    let mut v8203: u32 = v8202 << 1 as u64;
    let mut v8204: u32 = v8203 & 2037533188u32;
    let mut v8205: u32 = v8202.wrapping_add(1018766663u32);
    let mut v8206: u32 = v8205.wrapping_sub(v8204);
    let mut v8207: u32 = v8206 ^ 3445310913u32;
    let mut v8208: u32 = v8207 & v8183;
    let mut v8209: u32 = v8208 << 1 as u64;
    let mut v8210: u32 = v8209 & 3695445538u32;
    let mut v8211: u32 = v8208.wrapping_add(1847722769u32);
    let mut v8212: u32 = v8211.wrapping_sub(v8210);
    let mut v8213: u32 = v8212 ^ 1847722769u32;
    let mut v8214: u64 = v8213 as u64;
    let mut v8215: u64 = v8214 << v8100;
    let mut v8216: u64 = v8215 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3749, v8216);
    let mut v8218: u32 = v8207 & v8037;
    let mut v8219: u32 = v8218 << 1 as u64;
    let mut v8220: u32 = v8219 & 95128768u32;
    let mut v8221: u32 = v8218.wrapping_add(47564384u32);
    let mut v8222: u32 = v8221.wrapping_sub(v8220);
    let mut v8223: u32 = v8222 ^ 47564384u32;
    let mut v8224: u64 = v8223 as u64;
    let mut v8225: u64 = v8224 >> v8087;
    temari_payload_write_sized::<8>(ctx, (*s).v3741, v8225);
    let mut v8227: u32 = v8207 & v8091;
    let mut v8228: u32 = v8227 << 1 as u64;
    let mut v8229: u32 = v8228 & 122127686u32;
    let mut v8230: u32 = v8227.wrapping_add(61063843u32);
    let mut v8231: u32 = v8230.wrapping_sub(v8229);
    let mut v8232: u32 = v8231 ^ 61063843u32;
    let mut v8233: u64 = v8232 as u64;
    let mut v8234: u64 = v8233 << v8100;
    let mut v8235: u64 = v8234 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3730, v8235);
    let mut v8237: u32 = v8207 & v8078;
    let mut v8238: u32 = v8237 << 1 as u64;
    let mut v8239: u32 = v8238 & 2225629742u32;
    let mut v8240: u32 = v8237.wrapping_add(1112814871u32);
    let mut v8241: u32 = v8240.wrapping_sub(v8239);
    let mut v8242: u32 = v8241 ^ 1112814871u32;
    let mut v8243: u64 = v8242 as u64;
    let mut v8244: u64 = v8243 >> v8046;
    temari_payload_write_sized::<8>(ctx, (*s).v3722, v8244);
    let mut v8246: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7212);
    let mut v8247: u64 = v8246 & (4294967295 as u64);
    let mut v8248: u64 = v8246 >> 8 as u64;
    let mut v8249: u64 = v8248 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3690, v8249);
    temari_payload_write_sized::<4>(ctx, (*s).v3698, v8247);
    let mut v8252: u32 = v8195 & 2117404511u32;
    let mut v8253: u32 = v8252 ^ 1779696710u32;
    let mut v8254: u32 = v8253 << 1 as u64;
    let mut v8255: u32 = v8254 & 878707372u32;
    let mut v8256: u32 = v8253.wrapping_add(452495830u32);
    let mut v8257: u32 = v8256.wrapping_sub(v8255);
    let mut v8258: u32 = v8257 ^ 200409586u32;
    let mut v8259: u32 = v8258 << 1 as u64;
    let mut v8260: u32 = v8259 & 1088575338u32;
    let mut v8261: u32 = v8258.wrapping_add(544287669u32);
    let mut v8262: u32 = v8261.wrapping_sub(v8260);
    let mut v8263: u32 = v8262 ^ 2634132786u32;
    let mut v8264: u64 = v8263 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3682, v8264);
    let mut v8266: u32 = v8263 & v8091;
    let mut v8267: u32 = v8266 << 1 as u64;
    let mut v8268: u32 = v8267 & 2882698782u32;
    let mut v8269: u32 = v8266.wrapping_add(1441349391u32);
    let mut v8270: u32 = v8269.wrapping_sub(v8268);
    let mut v8271: u32 = v8270 ^ 1441349391u32;
    let mut v8272: u64 = v8271 as u64;
    let mut v8273: u64 = v8272 << v8059;
    let mut v8274: u64 = v8273 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3714, v8274);
    let mut v8276: u32 = v8263 & v8037;
    let mut v8277: u32 = v8276 << 1 as u64;
    let mut v8278: u32 = v8277 & 1029419132u32;
    let mut v8279: u32 = v8276.wrapping_add(514709566u32);
    let mut v8280: u32 = v8279.wrapping_sub(v8278);
    let mut v8281: u32 = v8280 ^ 514709566u32;
    let mut v8282: u64 = v8281 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v7212, v8282);
    let mut v8284: u64 = v8282 >> v8046;
    temari_payload_write_sized::<8>(ctx, (*s).v3706, v8284);
    let mut v8286: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3781);
    let mut v8287: u32 = v8286 as u32;
    let mut v8288: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8287 as u64
    } else {
        (v8287 as u64)
            << (8 as u64 & 31 as u64)
            | v8287 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8289: u64 = temari_payload_read_sized::<4>(ctx, (*s).v172);
    let mut v8290: u32 = v8289 as u32;
    let mut v8291: u32 = v8288 ^ v8290;
    let mut v8292: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2619);
    let mut v8293: u32 = v8292 as u32;
    let mut v8294: u32 = v8293 ^ 2447803156u32;
    let mut v8295: u32 = v8291.wrapping_add(1u32);
    let mut v8296: u32 = v8295.wrapping_add(v8294);
    let mut v8297: u32 = v8296 ^ 3890075645u32;
    let mut v8298: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6523);
    let mut v8299: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6526);
    let mut v8300: u64 = v8299 << 1 as u64;
    let mut v8301: u64 = v8300.wrapping_add(v8298);
    let mut v8302: u32 = v8301 as u32;
    let mut v8303: u32 = v8297.wrapping_add(v8302);
    let mut v8304: u32 = v8296 << 1 as u64;
    let mut v8305: u32 = v8304 & 3485183994u32;
    let mut v8306: u32 = v8303.wrapping_add(v8305);
    let mut v8307: u32 = v8306 << 1 as u64;
    let mut v8308: u32 = v8307.wrapping_add(4211735194u32);
    let mut v8309: u32 = v8308 & 3805054050u32;
    let mut v8310: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1954);
    let mut v8311: u64 = v8310 ^ (2143284095 as u64);
    let mut v8312: u64 = v8310 << 1 as u64;
    let mut v8313: u64 = v8312 & (4286568190 as u64);
    let mut v8314: u64 = v8313.wrapping_add(v8311);
    let mut v8315: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1491);
    let mut v8316: u64 = v8315 ^ (4261362938 as u64);
    let mut v8317: u64 = v8314.wrapping_add(v8316);
    let mut v8318: u64 = v8315 << 1 as u64;
    let mut v8319: u64 = v8318 & (4227758580 as u64);
    let mut v8320: u64 = v8317.wrapping_add(v8319);
    let mut v8321: u32 = v8320 as u32;
    let mut v8322: u32 = v8321 << 1 as u64;
    let mut v8323: u32 = v8322.wrapping_add(75607822u32);
    let mut v8324: u32 = v8323 & 1802287276u32;
    let mut v8325: u32 = v8321.wrapping_add(3086431197u32);
    let mut v8326: u32 = v8325.wrapping_sub(v8324);
    let mut v8327: u64 = temari_payload_read_sized::<4>(ctx, (*s).v200);
    let mut v8328: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6138);
    let mut v8329: u32 = v8306.wrapping_add(4008394622u32);
    let mut v8330: u32 = v8329.wrapping_sub(v8309);
    let mut v8331: u64 = v8328 ^ v8327;
    let mut v8332: u32 = v8331 as u32;
    let mut v8333: u32 = v8330 ^ v8332;
    let mut v8334: u32 = v8333 ^ v8326;
    let mut v8335: u64 = v8334 as u64;
    let mut v8336: u32 = v8334 & 255u32;
    temari_payload_write_sized::<8>(ctx, (*s).v3674, v8335);
    let mut v8338: u32 = (v8334 as u64 >> 8 as u64)
        as u32;
    let mut v8339: u32 = v8338 & 255u32;
    let mut v8340: u64 = v8339 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6138, v8340);
    let mut v8342: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3251);
    let mut v8343: u32 = v8342 as u32;
    let mut v8344: u32 = v8343 & 2117404511u32;
    let mut v8345: u32 = v8344 ^ 372506892u32;
    let mut v8346: u32 = v8345 << 1 as u64;
    let mut v8347: u32 = v8346 & 69862540u32;
    let mut v8348: u32 = v8345.wrapping_add(39150278u32);
    let mut v8349: u32 = v8348.wrapping_sub(v8347);
    let mut v8350: u32 = v8349 ^ 5759694u32;
    let mut v8351: u32 = v8350 << 1 as u64;
    let mut v8352: u32 = v8351 & 460223756u32;
    let mut v8353: u32 = v8350.wrapping_add(230111878u32);
    let mut v8354: u32 = v8353.wrapping_sub(v8352);
    let mut v8355: u32 = v8354 ^ 4059804986u32;
    let mut v8356: u32 = v8355 & v8078;
    let mut v8357: u64 = v8356 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3781, v8357);
    let mut v8359: u32 = v8356 << 1 as u64;
    let mut v8360: u64 = v8359 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1954, v8360);
    let mut v8362: u32 = v8359 & 1180276904u32;
    let mut v8363: u32 = v8356.wrapping_add(590138452u32);
    let mut v8364: u32 = v8363.wrapping_sub(v8362);
    let mut v8365: u32 = v8364 ^ 590138452u32;
    let mut v8366: u64 = v8365 as u64;
    let mut v8367: u64 = v8366 >> v8087;
    temari_payload_write_sized::<8>(ctx, (*s).v1491, v8367);
    let mut v8369: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1003);
    let mut v8370: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2446);
    let mut v8371: u64 = v8370 ^ v8369;
    let mut v8372: u32 = v8371 as u32;
    let mut v8373: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2197);
    let mut v8374: u32 = v8373 as u32;
    let mut v8375: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8374 as u64
    } else {
        (v8374 as u64)
            << (24 as u64 & 31 as u64)
            | v8374 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8376: u32 = v8375 ^ v8372;
    let mut v8377: u32 = v8376 & 255u32;
    let mut v8378: u64 = v8377 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2446, v8378);
    let mut v8380: u32 = (v8376 as u64 >> 8 as u64)
        as u32;
    let mut v8381: u32 = v8380 & 255u32;
    let mut v8382: u64 = v8381 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2197, v8382);
    let mut v8384: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2490);
    let mut v8385: u32 = v8384 as u32;
    let mut v8386: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8385 as u64
    } else {
        (v8385 as u64)
            << (24 as u64 & 31 as u64)
            | v8385 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8387: u64 = temari_payload_read_sized::<4>(ctx, (*s).v46);
    let mut v8388: u32 = v8387 as u32;
    let mut v8389: u32 = v8386 ^ v8388;
    (*s).v8390 = (*s)
        .v6
        .wrapping_add(18446744073709551168 as u64);
    let mut v8391: u64 = temari_payload_read_sized::<8>(ctx, (*s).v8390);
    let mut v8392: u64 = temari_payload_read_sized::<8>(ctx, (*s).v55);
    let mut v8393: u32 = v8392 as u32;
    let mut v8394: u32 = v8391 as u32;
    let mut v8395: u32 = v8394.wrapping_add(4282295451u32);
    let mut v8396: u32 = v8395.wrapping_add(v8393);
    let mut v8397: u32 = v8389 ^ v8396;
    let mut v8398: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2188);
    let mut v8399: u32 = v8398 as u32;
    let mut v8400: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v8399 as u64
    } else {
        (v8399 as u64)
            << (16 as u64 & 31 as u64)
            | v8399 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8401: u32 = v8397 ^ v8400;
    let mut v8402: u32 = v8401 << 1 as u64;
    let mut v8403: u32 = v8402 & 2781942702u32;
    let mut v8404: u32 = v8401.wrapping_add(1390971351u32);
    let mut v8405: u32 = v8404.wrapping_sub(v8403);
    let mut v8406: u64 = temari_payload_read_sized::<8>(ctx, (*s).v7273);
    let mut v8407: u32 = v8406 as u32;
    let mut v8408: u32 = v8407 << 1 as u64;
    let mut v8409: u32 = v8408 & 395797780u32;
    let mut v8410: u32 = v8407.wrapping_add(197898890u32);
    let mut v8411: u32 = v8410.wrapping_sub(v8409);
    let mut v8412: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1684);
    let mut v8413: u32 = v8412 as u32;
    let mut v8414: u32 = v8413 << 1 as u64;
    let mut v8415: u32 = v8414 & 1689714322u32;
    let mut v8416: u32 = v8413.wrapping_add(844857161u32);
    let mut v8417: u32 = v8416.wrapping_sub(v8415);
    let mut v8418: u32 = v8417 ^ 844857161u32;
    let mut v8419: u32 = v8411 ^ 197898890u32;
    let mut v8420: u32 = v8418 | v8419;
    let mut v8421: u32 = v8420 << 1 as u64;
    let mut v8422: u32 = v8421 & 1670935704u32;
    let mut v8423: u32 = v8420.wrapping_add(835467852u32);
    let mut v8424: u32 = v8423.wrapping_sub(v8422);
    let mut v8425: u64 = temari_payload_read_sized::<4>(ctx, (*s).v40);
    let mut v8426: u64 = v8292 ^ v8425;
    let mut v8427: u64 = v8426 ^ v8327;
    let mut v8428: u32 = v8427 as u32;
    let mut v8429: u32 = v8405 ^ v8428;
    (*s).v8430 = v8429 ^ v8424;
    let mut v8431: u32 = (*s).v8430 & 255u32;
    let mut v8432: u64 = v8431 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v7273, v8432);
    let mut v8434: u32 = ((*s).v8430 as u64 >> 8 as u64)
        as u32;
    let mut v8435: u32 = v8434 & 255u32;
    let mut v8436: u32 = v8435 ^ 190u32;
    let mut v8437: u32 = v8436 << 1 as u64;
    let mut v8438: u32 = v8437 & 150u32;
    let mut v8439: u32 = v8436.wrapping_add(4223542859u32);
    let mut v8440: u32 = v8439.wrapping_sub(v8438);
    let mut v8441: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2152);
    let mut v8442: u64 = v8441
        ^ (2601041009451747953 as u64);
    let mut v8443: u64 = v8441 << 1 as u64;
    let mut v8444: u64 = v8443 & (5147421468 as u64);
    let mut v8445: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1760);
    let mut v8446: u32 = v8336 ^ 67u32;
    let mut v8447: u32 = v8446 << 1 as u64;
    let mut v8448: u32 = v8447 & 486u32;
    let mut v8449: u32 = v8446.wrapping_add(103319795u32);
    let mut v8450: u32 = v8449.wrapping_sub(v8448);
    let mut v8451: u32 = v8450 ^ 2984227u32;
    let mut v8452: u32 = v8451 << 1 as u64;
    let mut v8453: u32 = v8452 & 201333298u32;
    let mut v8454: u32 = v8451.wrapping_add(936533273u32);
    let mut v8455: u32 = v8454.wrapping_sub(v8453);
    let mut v8456: u32 = v8455 ^ 836197433u32;
    let mut v8457: u64 = v8456 as u64;
    let mut v8458: u64 = v8442.wrapping_add(v8457);
    let mut v8459: u64 = v8458.wrapping_sub(v8444);
    let mut v8460: u64 = v8459 << 2 as u64;
    let mut v8461: u64 = v8445
        .wrapping_add(8042580035902559804 as u64);
    let mut v8462: u64 = v8461.wrapping_add(v8460);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v8462);
    let mut v8464: u64 = temari_payload_read_sized::<4>(ctx, v8462);
    let mut v8465: u64 = v8464 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v40, v8465);
    let mut v8467: u64 = v8457
        ^ (102470363778941969 as u64);
    let mut v8468: u32 = v8456 << 1 as u64;
    let mut v8469: u32 = v8468 & 2112288732u32;
    let mut v8470: u64 = v8469 as u64;
    let mut v8471: u32 = (v8376 as u64 >> 24 as u64)
        as u32;
    let mut v8472: u32 = v8471 ^ 97u32;
    let mut v8473: u64 = v8472 as u64;
    let mut v8474: u64 = v8467.wrapping_add(v8473);
    let mut v8475: u64 = v8474.wrapping_sub(v8470);
    let mut v8476: u64 = v8475 << 2 as u64;
    let mut v8477: u64 = v8476
        .wrapping_add(18036862618593783740 as u64);
    let mut v8478: u64 = v8477.wrapping_add(v8462);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v8478);
    let mut v8480: u64 = temari_payload_read_sized::<4>(ctx, v8478);
    let mut v8481: u32 = v8480 as u32;
    let mut v8482: u64 = v8473
        ^ (1694484043494604834 as u64);
    let mut v8483: u32 = v8472 << 1 as u64;
    let mut v8484: u32 = v8483 & 442u32;
    let mut v8485: u64 = v8484 as u64;
    let mut v8486: u64 = v8482.wrapping_sub(v8485);
    let mut v8487: u32 = (v8334 as u64 >> 16 as u64)
        as u32;
    let mut v8488: u32 = v8487 & 255u32;
    let mut v8489: u32 = v8488 ^ 41u32;
    let mut v8490: u32 = v8489 << 1 as u64;
    let mut v8491: u32 = v8490 & 110u32;
    let mut v8492: u32 = v8489.wrapping_add(2063284791u32);
    let mut v8493: u32 = v8492.wrapping_sub(v8491);
    let mut v8494: u32 = v8493 ^ 438635447u32;
    let mut v8495: u32 = v8494 << 1 as u64;
    let mut v8496: u32 = v8495 & 1092117900u32;
    let mut v8497: u32 = v8494.wrapping_add(548206278u32);
    let mut v8498: u32 = v8497.wrapping_sub(v8496);
    let mut v8499: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1228);
    let mut v8500: u32 = v8499 as u32;
    let mut v8501: u32 = v8500 << 1 as u64;
    let mut v8502: u32 = v8501 & 134028508u32;
    let mut v8503: u32 = v8500.wrapping_add(67014254u32);
    let mut v8504: u32 = v8503.wrapping_sub(v8502);
    let mut v8505: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1165);
    let mut v8506: u32 = v8505 as u32;
    let mut v8507: u32 = v8506 << 1 as u64;
    let mut v8508: u32 = v8507 & 2403933256u32;
    let mut v8509: u32 = v8506.wrapping_add(1201966628u32);
    let mut v8510: u32 = v8509.wrapping_sub(v8508);
    let mut v8511: u64 = temari_payload_read_sized::<4>(ctx, (*s).v44);
    let mut v8512: u64 = temari_payload_read_sized::<4>(ctx, (*s).v169);
    let mut v8513: u64 = v8512 ^ v8511;
    (*s).v8514 = v8513 as u32;
    let mut v8515: u64 = v8513 & (4294967295 as u64);
    let mut v8516: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8481 as u64
    } else {
        (v8481 as u64)
            << (8 as u64 & 31 as u64)
            | v8481 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8517: u32 = v8498 ^ 1081264071u32;
    let mut v8518: u64 = v8517 as u64;
    let mut v8519: u64 = v8486.wrapping_add(v8518);
    let mut v8520: u64 = v8519 << 2 as u64;
    let mut v8521: u64 = v8520
        .wrapping_add(11668807899731132280 as u64);
    let mut v8522: u64 = v8521.wrapping_add(v8478);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v8522);
    let mut v8524: u64 = temari_payload_read_sized::<4>(ctx, v8522);
    let mut v8525: u32 = v8524 as u32;
    let mut v8526: u64 = v8518
        ^ (865835863019442560 as u64);
    let mut v8527: u64 = v8518 << 1 as u64;
    let mut v8528: u64 = v8527 & (1843223806 as u64);
    let mut v8529: u64 = v8247 >> 24 as u64;
    let mut v8530: u32 = v8529 as u32;
    let mut v8531: u32 = v8530 ^ 125u32;
    let mut v8532: u64 = v8531 as u64;
    let mut v8533: u64 = v8526.wrapping_add(v8532);
    let mut v8534: u64 = v8533.wrapping_sub(v8528);
    let mut v8535: u64 = v8534 << 2 as u64;
    let mut v8536: u64 = v8535
        .wrapping_add(14983400621631781376 as u64);
    let mut v8537: u64 = v8536.wrapping_add(v8522);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v8537);
    let mut v8539: u64 = temari_payload_read_sized::<4>(ctx, v8537);
    let mut v8540: u32 = v8539 as u32;
    let mut v8541: u64 = v8532
        ^ (1442280222761714371 as u64);
    let mut v8542: u32 = v8531 << 1 as u64;
    let mut v8543: u32 = v8542 & 120u32;
    let mut v8544: u64 = v8543 as u64;
    let mut v8545: u64 = v8541.wrapping_sub(v8544);
    let mut v8546: u32 = ((*s).v8430 as u64 >> 16 as u64)
        as u32;
    let mut v8547: u32 = v8546 & 255u32;
    let mut v8548: u32 = v8547 ^ 240u32;
    let mut v8549: u32 = v8548 << 1 as u64;
    let mut v8550: u32 = v8549 & 258u32;
    let mut v8551: u32 = v8548.wrapping_add(3910578049u32);
    let mut v8552: u32 = v8551.wrapping_sub(v8550);
    let mut v8553: u32 = v8552 ^ 1802631204u32;
    let mut v8554: u32 = v8553 << 1 as u64;
    let mut v8555: u32 = v8554 & 4233168u32;
    let mut v8556: u32 = v8553.wrapping_add(3776990184u32);
    let mut v8557: u32 = v8556.wrapping_sub(v8555);
    let mut v8558: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1560);
    let mut v8559: u32 = v8558 as u32;
    let mut v8560: u32 = v8559 << 1 as u64;
    let mut v8561: u32 = v8560 & 417209980u32;
    let mut v8562: u32 = v8559.wrapping_add(208604990u32);
    (*s).v8563 = v8562.wrapping_sub(v8561);
    let mut v8564: u64 = temari_payload_read_sized::<8>(ctx, (*s).v395);
    let mut v8565: u64 = v8564 << 1 as u64;
    let mut v8566: u64 = v8565 & (3890263870 as u64);
    let mut v8567: u64 = v8564.wrapping_sub(v8566);
    let mut v8568: u32 = v8567 as u32;
    (*s).v8569 = v8568.wrapping_add(1945131935u32);
    let mut v8570: u32 = v8557 ^ 1665604856u32;
    let mut v8571: u64 = v8570 as u64;
    let mut v8572: u64 = v8545.wrapping_add(v8571);
    let mut v8573: u64 = v8572 << 2 as u64;
    let mut v8574: u64 = v8537
        .wrapping_add(12677623182662694132 as u64);
    let mut v8575: u64 = v8574.wrapping_add(v8573);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v8575);
    temari_payload_write_sized::<4>(ctx, (*s).v44, v8515);
    let mut v8578: u64 = temari_payload_read_sized::<4>(ctx, v8575);
    (*s).v8579 = v8578 as u32;
    let mut v8580: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3002);
    let mut v8581: u32 = v8580 as u32;
    let mut v8582: u32 = (v8581 as u64 >> 16 as u64)
        as u32;
    let mut v8583: u32 = v8582 ^ 2062400829u32;
    let mut v8584: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6511);
    let mut v8585: u32 = v8584 as u32;
    let mut v8586: u32 = (v8585 as u64 >> 15 as u64)
        as u32;
    let mut v8587: u32 = v8586 & 96890u32;
    let mut v8588: u32 = v8587.wrapping_add(v8583);
    let mut v8589: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1827);
    let mut v8590: u32 = v8589 as u32;
    let mut v8591: u32 = v8590 ^ 3185238007u32;
    let mut v8592: u32 = v8588.wrapping_add(v8591);
    let mut v8593: u32 = v8590 << 1 as u64;
    let mut v8594: u32 = v8593 & 2075508718u32;
    let mut v8595: u32 = v8592.wrapping_add(v8594);
    let mut v8596: u32 = v8595 << 1 as u64;
    let mut v8597: u32 = v8596.wrapping_add(242140568u32);
    let mut v8598: u32 = v8597 & 2103256094u32;
    let mut v8599: u32 = v8595.wrapping_add(98956507u32);
    let mut v8600: u32 = v8599.wrapping_sub(v8598);
    let mut v8601: u64 = temari_payload_read_sized::<4>(ctx, (*s).v19);
    let mut v8602: u32 = v8601 as u32;
    let mut v8603: u64 = v8571
        ^ (2308235547340215456 as u64);
    let mut v8604: u64 = v8571 << 1 as u64;
    let mut v8605: u64 = v8604 & (2646005438 as u64);
    let mut v8606: u64 = v8603.wrapping_sub(v8605);
    let mut v8607: u64 = v8606 << 2 as u64;
    let mut v8608: u64 = v8575
        .wrapping_add(9213801884348689792 as u64);
    let mut v8609: u64 = v8608.wrapping_add(v8607);
    let mut v8610: u64 = temari_payload_read_sized::<8>(ctx, (*s).v430);
    let mut v8611: u32 = v8610 as u32;
    let mut v8612: u32 = v8611 << 1 as u64;
    let mut v8613: u32 = v8612 & 2435798944u32;
    let mut v8614: u32 = v8611.wrapping_add(1217899472u32);
    let mut v8615: u32 = v8614.wrapping_sub(v8613);
    let mut v8616: u64 = temari_payload_read_sized::<8>(ctx, (*s).v50);
    let mut v8617: u32 = v8616 as u32;
    let mut v8618: u32 = v8617 << 1 as u64;
    let mut v8619: u32 = v8618 & 3451966218u32;
    let mut v8620: u32 = v8617.wrapping_add(1725983109u32);
    let mut v8621: u32 = v8620.wrapping_sub(v8619);
    let mut v8622: u32 = v8621 ^ 1725983109u32;
    let mut v8623: u32 = v8615 ^ 1217899472u32;
    let mut v8624: u32 = v8622 | v8623;
    let mut v8625: u32 = v8624 << 1 as u64;
    let mut v8626: u32 = v8625 & 3429118312u32;
    let mut v8627: u32 = v8624.wrapping_add(1714559156u32);
    let mut v8628: u32 = v8627.wrapping_sub(v8626);
    let mut v8629: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8540 as u64
    } else {
        (v8540 as u64)
            << (8 as u64 & 31 as u64)
            | v8540 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v8609);
    let mut v8631: u32 = (v8376 as u64 >> 14 as u64)
        as u32;
    let mut v8632: u32 = v8631 & 1020u32;
    let mut v8633: u32 = v8632 ^ 868u32;
    let mut v8634: u64 = v8633 as u64;
    let mut v8635: u64 = v8609.wrapping_add(v8634);
    let mut v8636: u64 = temari_payload_read_sized::<4>(ctx, v8635);
    let mut v8637: u32 = v8636 as u32;
    let mut v8638: u32 = v8629 ^ v8637;
    let mut v8639: u32 = v8638 ^ v8628;
    let mut v8640: u32 = v8639 ^ (*s).v8514;
    let mut v8641: u64 = v8640 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v3002, v8641);
    let mut v8643: u32 = v8440 ^ 530858587u32;
    let mut v8644: u32 = v8643 << 1 as u64;
    let mut v8645: u32 = v8644 & 134497490u32;
    let mut v8646: u32 = v8643.wrapping_add(526821993u32);
    let mut v8647: u32 = v8646.wrapping_sub(v8645);
    let mut v8648: u32 = v8647 ^ 4219260458u32;
    let mut v8649: u64 = v8648 as u64;
    let mut v8650: u64 = v8606.wrapping_add(v8649);
    let mut v8651: u64 = v8650 << 2 as u64;
    let mut v8652: u64 = v8651.wrapping_add(v8608);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v8652);
    let mut v8654: u64 = temari_payload_read_sized::<4>(ctx, v8652);
    let mut v8655: u32 = v8654 as u32;
    let mut v8656: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8655 as u64
    } else {
        (v8655 as u64)
            << (24 as u64 & 31 as u64)
            | v8655 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8657: u32 = v8504 ^ v8516;
    let mut v8658: u32 = v8657 ^ v8510;
    let mut v8659: u32 = v8658 ^ v8525;
    let mut v8660: u32 = v8659 ^ v8602;
    let mut v8661: u32 = v8660 ^ v8600;
    let mut v8662: u32 = v8661 ^ v8656;
    (*s).v8663 = v8662 ^ (*s).v8514;
    let mut v8664: u64 = (*s).v8663 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v19, v8664);
    temari_payload_write_sized::<4>(ctx, (*s).v1684, v8664);
    let mut v8667: u32 = (*s).v8663 & 255u32;
    let mut v8668: u64 = v8667 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v172, v8668);
    let mut v8670: u32 = ((*s).v8663 as u64 >> 8 as u64)
        as u32;
    let mut v8671: u32 = v8670 & 255u32;
    let mut v8672: u64 = v8671 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v200, v8672);
    let mut v8674: u64 = temari_payload_read_sized::<4>(ctx, (*s).v117);
    let mut v8675: u32 = v8674 as u32;
    let mut v8676: u32 = v8355 & v8675;
    let mut v8677: u32 = v8676 << 1 as u64;
    let mut v8678: u32 = v8677 & 246256808u32;
    let mut v8679: u32 = v8676.wrapping_add(123128404u32);
    let mut v8680: u32 = v8679.wrapping_sub(v8678);
    let mut v8681: u32 = v8680 ^ 123128404u32;
    let mut v8682: u64 = v8681 as u64;
    let mut v8683: u64 = temari_payload_read_sized::<4>(ctx, (*s).v127);
    let mut v8684: u64 = v8683 & (31 as u64);
    let mut v8685: u64 = v8682 << v8684;
    let mut v8686: u64 = v8685 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v46, v8686);
    let mut v8688: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3682);
    let mut v8689: u64 = v8688 & v8674;
    let mut v8690: u64 = v8689 << 1 as u64;
    let mut v8691: u64 = v8690 & (478927534 as u64);
    let mut v8692: u64 = v8689
        .wrapping_add(239463767 as u64);
    let mut v8693: u64 = v8692.wrapping_sub(v8691);
    let mut v8694: u64 = v8693 ^ (239463767 as u64);
    let mut v8695: u64 = v8694 << v8684;
    let mut v8696: u64 = v8695 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6511, v8696);
    let mut v8698: u64 = temari_payload_read_sized::<4>(ctx, (*s).v245);
    let mut v8699: u64 = temari_payload_read_sized::<8>(ctx, (*s).v7212);
    let mut v8700: u64 = v8698 & (31 as u64);
    let mut v8701: u64 = v8699 & (4294967295 as u64);
    let mut v8702: u64 = v8701 >> v8700;
    temari_payload_write_sized::<8>(ctx, (*s).v7212, v8702);
    let mut v8704: u64 = temari_payload_read_sized::<4>(ctx, (*s).v270);
    let mut v8705: u32 = v8704 as u32;
    let mut v8706: u32 = v8355 & v8705;
    let mut v8707: u32 = v8706 << 1 as u64;
    let mut v8708: u32 = v8707 & 1681381710u32;
    let mut v8709: u32 = v8706.wrapping_add(840690855u32);
    let mut v8710: u32 = v8709.wrapping_sub(v8708);
    let mut v8711: u32 = v8710 ^ 840690855u32;
    let mut v8712: u64 = v8711 as u64;
    let mut v8713: u64 = temari_payload_read_sized::<8>(ctx, (*s).v280);
    let mut v8714: u64 = v8713 & (31 as u64);
    let mut v8715: u64 = v8712 << v8714;
    let mut v8716: u64 = v8715 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2490, v8716);
    let mut v8718: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6138);
    let mut v8719: u32 = v8718 as u32;
    let mut v8720: u32 = v8719 ^ 212u32;
    let mut v8721: u32 = v8720 << 1 as u64;
    let mut v8722: u32 = v8721 & 180u32;
    let mut v8723: u32 = v8720.wrapping_add(1143558746u32);
    let mut v8724: u32 = v8723.wrapping_sub(v8722);
    let mut v8725: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3690);
    let mut v8726: u32 = v8725 as u32;
    let mut v8727: u32 = v8726 ^ 113u32;
    let mut v8728: u32 = v8727 << 1 as u64;
    let mut v8729: u32 = v8728 & 154u32;
    let mut v8730: u32 = v8727.wrapping_add(333u32);
    (*s).v8731 = v8730.wrapping_sub(v8729);
    let mut v8732: u32 = v8724 ^ 70050330u32;
    let mut v8733: u32 = v8732 << 1 as u64;
    let mut v8734: u32 = v8733 & 147814u32;
    let mut v8735: u32 = v8732.wrapping_add(31156403u32);
    let mut v8736: u32 = v8735.wrapping_sub(v8734);
    let mut v8737: u64 = v8649
        ^ (2306408261371233298 as u64);
    let mut v8738: u64 = v8649 << 1 as u64;
    let mut v8739: u64 = v8738 & (4091672538 as u64);
    let mut v8740: u32 = v8736 ^ 1105123355u32;
    let mut v8741: u64 = v8740 as u64;
    let mut v8742: u64 = v8737.wrapping_add(v8649);
    let mut v8743: u64 = v8742.wrapping_sub(v8739);
    let mut v8744: u64 = v8743.wrapping_add(v8741);
    let mut v8745: u64 = v8744 << 2 as u64;
    let mut v8746: u64 = v8609
        .wrapping_add(9221111028224618424 as u64);
    let mut v8747: u64 = v8746.wrapping_add(v8745);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v8747);
    let mut v8749: u64 = temari_payload_read_sized::<4>(ctx, v8747);
    (*s).v8750 = v8749 as u32;
    let mut v8751: u64 = temari_payload_read_sized::<8>(ctx, (*s).v7273);
    let mut v8752: u32 = v8751 as u32;
    let mut v8753: u32 = v8752 ^ 182u32;
    let mut v8754: u32 = v8753 << 1 as u64;
    let mut v8755: u32 = v8754 & 4294967180u32;
    let mut v8756: u32 = v8753.wrapping_add(1219027654u32);
    let mut v8757: u32 = v8756.wrapping_sub(v8755);
    let mut v8758: u32 = v8757 ^ 715973332u32;
    let mut v8759: u32 = v8758 << 1 as u64;
    let mut v8760: u32 = v8759 & 2214594044u32;
    let mut v8761: u32 = v8758.wrapping_add(1598091006u32);
    let mut v8762: u32 = v8761.wrapping_sub(v8760);
    let mut v8763: u64 = v8741
        ^ (1163354272498221317 as u64);
    let mut v8764: u64 = v8741 << 1 as u64;
    let mut v8765: u64 = v8764 & (8046706164 as u64);
    let mut v8766: u64 = v8763.wrapping_sub(v8765);
    let mut v8767: u32 = v8762 ^ 1027927806u32;
    let mut v8768: u64 = v8767 as u64;
    let mut v8769: u64 = v8766.wrapping_add(v8768);
    let mut v8770: u64 = v8769 << 2 as u64;
    let mut v8771: u64 = v8768
        ^ (163829960024586 as u64);
    let mut v8772: u32 = v8767 << 1 as u64;
    let mut v8773: u32 = v8772 & 3134962666u32;
    let mut v8774: u64 = v8773 as u64;
    let mut v8775: u64 = v8771.wrapping_sub(v8774);
    let mut v8776: u64 = v8747
        .wrapping_add(13793326983716666348 as u64);
    let mut v8777: u64 = v8776.wrapping_add(v8770);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v8777);
    let mut v8779: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2446);
    let mut v8780: u32 = v8779 as u32;
    let mut v8781: u32 = v8780 ^ 137u32;
    let mut v8782: u32 = v8781 << 1 as u64;
    let mut v8783: u32 = v8782 & 86u32;
    let mut v8784: u32 = v8781.wrapping_add(353469227u32);
    let mut v8785: u32 = v8784.wrapping_sub(v8783);
    let mut v8786: u32 = v8785 ^ 55805613u32;
    let mut v8787: u32 = v8786 << 1 as u64;
    let mut v8788: u32 = v8787 & 679798436u32;
    let mut v8789: u32 = v8786.wrapping_add(1565946706u32);
    let mut v8790: u32 = v8789.wrapping_sub(v8788);
    let mut v8791: u32 = v8790 ^ 1259632155u32;
    let mut v8792: u64 = v8791 as u64;
    let mut v8793: u64 = v8775.wrapping_add(v8792);
    let mut v8794: u64 = v8793 << 2 as u64;
    let mut v8795: u64 = v8777
        .wrapping_add(18446088753869453272 as u64);
    (*s).v8796 = v8795.wrapping_add(v8794);
    let mut v8797: u64 = temari_payload_read_sized::<4>(ctx, v8777);
    (*s).v8798 = v8797 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v5996, (*s).v8796);
    let mut v8800: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8796);
    (*s).v8801 = v8800 as u32;
    (*s).v8802 = v8792 ^ (2049393226943038596 as u64);
    let mut v8803: u64 = v8792 << 1 as u64;
    (*s).v8804 = v8803 & (7481587446 as u64);
    let mut v8805: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3674);
    let mut v8806: u32 = v8805 as u32;
    (*s).v8807 = (v8806 as u64 >> 24 as u64) as u32;
    return 6 as u32;
}

