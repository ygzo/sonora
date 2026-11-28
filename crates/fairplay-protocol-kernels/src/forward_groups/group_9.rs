#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::forward_state;
use super::super::forward_runtime::{profile_read,profile_write};
#[inline]
pub(super) unsafe fn forward_block_251(mut s: *mut forward_state) -> u32 {
    let mut v49302: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v49303: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v49304: u32 = v49303 as u32;
    let mut v49305: u32 = (v49304 as u64
        & 231 as u64 as u64) as u32;
    let mut v49306: u32 = ((v49304 as u64) << 1 as u64)
        as u32;
    let mut v49307: u32 = (v49306 as u64
        & 10 as u64 as u64) as u32;
    let mut v49308: u32 = v49302 as u32;
    let mut v49309: u32 = (v49308 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v49310: u32 = (v49305 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v49311: u32 = (v49310 as u64).wrapping_sub(v49307 as u64)
        as u32;
    let mut v49312: u64 = v49309 as i32 as u64;
    let mut v49313: u32 = (v49311 as u64 >> 1 as u64)
        as u32;
    let mut v49314: u32 = (v49313 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v49315: u32 = ((v49314 as u64) << 1 as u64)
        as u32;
    let mut v49316: u32 = (v49315 as u64
        & 96 as u64 as u64) as u32;
    let mut v49317: u32 = (v49314 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v49318: u32 = (v49317 as u64).wrapping_sub(v49316 as u64)
        as u32;
    let mut v49319: u32 = (v49318 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v49320: u32 = ((v49319 as u64) << 1 as u64)
        as u32;
    let mut v49321: u32 = (v49320 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v49322: u32 = (v49319 as u64).wrapping_sub(v49321 as u64)
        as u32;
    let mut v49323: u32 = (v49322 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v49324: u32 = (v49323 as u64
        ^ 428247178 as u64 as u64) as u32;
    let mut v49325: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v49326: u32 = v49325 as u32;
    let mut v49327: u32 = (v49324 as u64 & v49326 as u64) as u32;
    let mut v49328: u32 = ((v49327 as u64) << 1 as u64)
        as u32;
    let mut v49329: u32 = (v49328 as u64
        & 206 as u64 as u64) as u32;
    let mut v49330: u32 = (v49327 as u64).wrapping_sub(v49329 as u64)
        as u32;
    let mut v49331: u8 = v49330 as u8;
    let mut v49332: u8 = (v49331 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v49333: u8 = (v49332 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v49334: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v49335: u8 = v49334 as u8;
    let mut v49336: u8 = (v49335 as u64
        & 31 as u64 as u64) as u8;
    let mut v49337: u8 = (v49333 as u64 >> v49336 as i32)
        as u8;
    let mut v49338: u64 = v49312 << 3 as u64;
    let mut v49339: u64 = v49338.wrapping_add((*s).v84);
    let mut v49340: u64 = profile_read((*s).ctx, v49339, 8 as u64);
    let mut v49341: u8 = ((v49337 as u64) << 1 as u64)
        as u8;
    let mut v49342: u8 = v49323 as u8;
    let mut v49343: u8 = (v49342 as u64
        ^ 138 as u64 as u64) as u8;
    let mut v49344: u8 = (v49341 as u64
        & 20 as u64 as u64) as u8;
    let mut v49345: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v49346: u8 = v49345 as u8;
    let mut v49347: u8 = (v49346 as u64
        & 31 as u64 as u64) as u8;
    let mut v49348: u8 = ((v49343 as u64) << v49347 as i32)
        as u8;
    let mut v49349: u8 = ((v49348 as u64) << 1 as u64)
        as u8;
    let mut v49350: u8 = (v49349 as u64
        & 100 as u64 as u64) as u8;
    let mut v49351: u64 = v49340
        .wrapping_add(18446744072017983018 as u64 as u64);
    let mut v49352: u64 = profile_read((*s).ctx, v49351, 4 as u64);
    let mut v49353: u32 = v49352 as u32;
    let mut v49354: u32 = (v49353 as u64
        ^ 2885863508 as u64 as u64) as u32;
    let mut v49355: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v49356: u32 = v49355 as u32;
    let mut v49357: u32 = (v49354 as u64 & v49356 as u64) as u32;
    let mut v49358: u32 = ((v49357 as u64) << 1 as u64)
        as u32;
    let mut v49359: u32 = (v49358 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v49360: u32 = (v49357 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v49361: u32 = (v49360 as u64).wrapping_sub(v49359 as u64)
        as u32;
    let mut v49362: u8 = (v49337 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v49363: u8 = (v49362 as u64).wrapping_sub(v49344 as u64)
        as u8;
    let mut v49364: u8 = (v49348 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v49365: u8 = (v49364 as u64).wrapping_sub(v49350 as u64)
        as u8;
    let mut v49366: u32 = (v49361 as u64 >> 1 as u64)
        as u32;
    let mut v49367: u8 = (v49365 as u64 ^ v49363 as u64) as u8;
    let mut v49368: u8 = (v49367 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v49369: u8 = (v49368 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v49370: u32 = v49369 as u32;
    let mut v49371: u64 = v49369 as u64;
    let mut v49372: u32 = (v49370 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v49373: u32 = ((v49370 as u64) << 1 as u64)
        as u32;
    let mut v49374: u32 = (v49373 as u64
        & 500 as u64 as u64) as u32;
    let mut v49375: u32 = (v49372 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v49376: u32 = (v49375 as u64).wrapping_add(v49374 as u64)
        as u32;
    let mut v49377: u64 = v49376 as u64;
    let mut v49378: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49379: u32 = (v49366 as u64 ^ v49353 as u64) as u32;
    let mut v49380: u32 = (v49379 as u64
        ^ 2724496956 as u64 as u64) as u32;
    let mut v49381: u64 = v49371 << 2 as u64;
    let mut v49382: u64 = v49381.wrapping_add(v49378);
    profile_write((*s).ctx, v49382, 4 as u64, v49377);
    let mut v49384: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v49385: u32 = v49384 as u32;
    let mut v49386: u32 = (v49380 as u64 & v49385 as u64) as u32;
    let mut v49387: u32 = ((v49386 as u64) << 1 as u64)
        as u32;
    let mut v49388: u32 = (v49387 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v49389: u32 = (v49386 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v49390: u32 = (v49389 as u64).wrapping_sub(v49388 as u64)
        as u32;
    let mut v49391: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v49392: u32 = v49391 as u32;
    let mut v49393: u32 = (v49380 as u64 & v49392 as u64) as u32;
    let mut v49394: u32 = ((v49393 as u64) << 1 as u64)
        as u32;
    let mut v49395: u32 = (v49394 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v49396: u32 = (v49393 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v49397: u32 = (v49396 as u64).wrapping_sub(v49395 as u64)
        as u32;
    let mut v49398: u32 = (v49390 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v49399: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v49400: u32 = v49399 as u32;
    let mut v49401: u32 = (v49400 as u64
        & 31 as u64 as u64) as u32;
    let mut v49402: u32 = ((v49398 as u64) << v49401) as u32;
    let mut v49403: u32 = ((v49402 as u64) << 1 as u64)
        as u32;
    let mut v49404: u32 = (v49403 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v49405: u32 = (v49397 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v49406: u32 = (v49402 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v49407: u32 = (v49406 as u64).wrapping_sub(v49404 as u64)
        as u32;
    let mut v49408: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v49409: u32 = v49408 as u32;
    let mut v49410: u32 = (v49409 as u64
        & 31 as u64 as u64) as u32;
    let mut v49411: u32 = (v49405 as u64 >> v49410) as u32;
    let mut v49412: u32 = ((v49411 as u64) << 1 as u64)
        as u32;
    let mut v49413: u32 = (v49412 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v49414: u32 = (v49411 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v49415: u32 = (v49414 as u64).wrapping_sub(v49413 as u64)
        as u32;
    let mut v49416: u32 = (v49415 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v49417: u32 = (v49407 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v49418: u32 = (v49417 as u64 | v49416 as u64) as u32;
    let mut v49419: u32 = ((v49418 as u64) << 1 as u64)
        as u32;
    let mut v49420: u32 = (v49419 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v49421: u32 = (v49418 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v49422: u32 = (v49421 as u64).wrapping_sub(v49420 as u64)
        as u32;
    let mut v49423: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v49424: u64 = v49423 ^ (*s).v14059;
    let mut v49425: u32 = v49424 as u32;
    let mut v49426: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49427: u64 = v49381.wrapping_add(v49426);
    let mut v49428: u64 = profile_read((*s).ctx, v49427, 1 as u64);
    let mut v49429: u32 = (v49422 as u64 ^ v49425 as u64) as u32;
    let mut v49430: u32 = (v49429 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v49431: u64 = v49430 as u64;
    let mut v49432: u64 = v49428 << 2 as u64;
    let mut v49433: u64 = v49432 & 1020 as u64 as u64;
    let mut v49434: u64 = v49433.wrapping_add(v49426);
    profile_write((*s).ctx, v49434, 4 as u64, v49431);
    let mut v49436: u64 = (*s)
        .v14058
        .wrapping_add(132 as u64 as u64);
    let mut v49437: u64 = profile_read((*s).ctx, v49436, 4 as u64);
    let mut v49438: u64 = v49437 ^ (*s).v14157;
    let mut v49439: u32 = v49438 as u32;
    let mut v49440: u32 = (v49439 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v49441: u64 = v49440 as u64;
    let mut v49442: u64 = v49302
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v49442);
    let mut v49444: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v49445: u32 = (v49308 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v49446: u64 = v49381.wrapping_add(v49444);
    profile_write((*s).ctx, v49446, 4 as u64, v49441);
    let mut v49448: u64 = v49445 as i32 as u64;
    let mut v49449: u64 = v49448 << 2 as u64;
    let mut v49450: u64 = v49449.wrapping_add((*s).v61);
    let mut v49451: u64 = profile_read((*s).ctx, v49450, 4 as u64);
    let mut v49452: u64 = v49451
        & 4294967295 as u64 as u64;
    let mut v49453: u8 = ((v49452 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v49453 != 0 {
        return 252 as u32
    } else {
        (*s).v68 = 209554 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_252(mut s: *mut forward_state) -> u32 {
    let mut v49455: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v49456: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v49457: u32 = v49456 as u32;
    let mut v49458: u32 = (v49457 as u64
        & 232 as u64 as u64) as u32;
    let mut v49459: u32 = ((v49457 as u64) << 1 as u64)
        as u32;
    let mut v49460: u32 = (v49459 as u64
        & 16 as u64 as u64) as u32;
    let mut v49461: u32 = v49455 as u32;
    let mut v49462: u32 = (v49461 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v49463: u32 = (v49458 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v49464: u32 = (v49463 as u64).wrapping_sub(v49460 as u64)
        as u32;
    let mut v49465: u64 = v49462 as i32 as u64;
    let mut v49466: u32 = (v49464 as u64 >> 1 as u64)
        as u32;
    let mut v49467: u32 = (v49466 as u64
        & 126 as u64 as u64) as u32;
    let mut v49468: u32 = (v49467 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v49469: u32 = ((v49468 as u64) << 1 as u64)
        as u32;
    let mut v49470: u32 = (v49469 as u64
        & 96 as u64 as u64) as u32;
    let mut v49471: u32 = (v49468 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v49472: u32 = (v49471 as u64).wrapping_sub(v49470 as u64)
        as u32;
    let mut v49473: u32 = (v49472 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v49474: u32 = ((v49473 as u64) << 1 as u64)
        as u32;
    let mut v49475: u32 = (v49474 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v49476: u32 = (v49473 as u64).wrapping_sub(v49475 as u64)
        as u32;
    let mut v49477: u32 = (v49476 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v49478: u32 = (v49477 as u64
        ^ 428247173 as u64 as u64) as u32;
    let mut v49479: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v49480: u32 = v49479 as u32;
    let mut v49481: u32 = (v49478 as u64 & v49480 as u64) as u32;
    let mut v49482: u32 = ((v49481 as u64) << 1 as u64)
        as u32;
    let mut v49483: u32 = (v49482 as u64
        & 206 as u64 as u64) as u32;
    let mut v49484: u32 = (v49481 as u64).wrapping_sub(v49483 as u64)
        as u32;
    let mut v49485: u8 = v49484 as u8;
    let mut v49486: u8 = (v49485 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v49487: u8 = (v49486 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v49488: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v49489: u8 = v49488 as u8;
    let mut v49490: u8 = (v49489 as u64
        & 31 as u64 as u64) as u8;
    let mut v49491: u8 = (v49487 as u64 >> v49490 as i32)
        as u8;
    let mut v49492: u64 = v49465 << 3 as u64;
    let mut v49493: u64 = v49492.wrapping_add((*s).v84);
    let mut v49494: u64 = profile_read((*s).ctx, v49493, 8 as u64);
    let mut v49495: u8 = ((v49491 as u64) << 1 as u64)
        as u8;
    let mut v49496: u8 = v49477 as u8;
    let mut v49497: u8 = (v49496 as u64
        ^ 133 as u64 as u64) as u8;
    let mut v49498: u8 = (v49495 as u64
        & 20 as u64 as u64) as u8;
    let mut v49499: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v49500: u8 = v49499 as u8;
    let mut v49501: u8 = (v49500 as u64
        & 31 as u64 as u64) as u8;
    let mut v49502: u8 = ((v49497 as u64) << v49501 as i32)
        as u8;
    let mut v49503: u8 = ((v49502 as u64) << 1 as u64)
        as u8;
    let mut v49504: u8 = (v49503 as u64
        & 100 as u64 as u64) as u8;
    let mut v49505: u64 = v49494
        .wrapping_add(18446744072017983014 as u64 as u64);
    let mut v49506: u64 = profile_read((*s).ctx, v49505, 4 as u64);
    let mut v49507: u32 = v49506 as u32;
    let mut v49508: u32 = (v49507 as u64
        ^ 2885863515 as u64 as u64) as u32;
    let mut v49509: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v49510: u32 = v49509 as u32;
    let mut v49511: u32 = (v49508 as u64 & v49510 as u64) as u32;
    let mut v49512: u32 = ((v49511 as u64) << 1 as u64)
        as u32;
    let mut v49513: u32 = (v49512 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v49514: u32 = (v49511 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v49515: u32 = (v49514 as u64).wrapping_sub(v49513 as u64)
        as u32;
    let mut v49516: u8 = (v49491 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v49517: u8 = (v49516 as u64).wrapping_sub(v49498 as u64)
        as u8;
    let mut v49518: u8 = (v49502 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v49519: u8 = (v49518 as u64).wrapping_sub(v49504 as u64)
        as u8;
    let mut v49520: u32 = (v49515 as u64 >> 1 as u64)
        as u32;
    let mut v49521: u8 = (v49519 as u64 ^ v49517 as u64) as u8;
    let mut v49522: u8 = (v49521 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v49523: u8 = (v49522 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v49524: u32 = v49523 as u32;
    let mut v49525: u64 = v49523 as u64;
    let mut v49526: u32 = (v49524 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v49527: u32 = ((v49524 as u64) << 1 as u64)
        as u32;
    let mut v49528: u32 = (v49527 as u64
        & 500 as u64 as u64) as u32;
    let mut v49529: u32 = (v49526 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v49530: u32 = (v49529 as u64).wrapping_add(v49528 as u64)
        as u32;
    let mut v49531: u64 = v49530 as u64;
    let mut v49532: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49533: u32 = (v49520 as u64 ^ v49507 as u64) as u32;
    let mut v49534: u32 = (v49533 as u64
        ^ 2724496947 as u64 as u64) as u32;
    let mut v49535: u64 = v49525 << 2 as u64;
    let mut v49536: u64 = v49535.wrapping_add(v49532);
    profile_write((*s).ctx, v49536, 4 as u64, v49531);
    let mut v49538: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v49539: u32 = v49538 as u32;
    let mut v49540: u32 = (v49534 as u64 & v49539 as u64) as u32;
    let mut v49541: u32 = ((v49540 as u64) << 1 as u64)
        as u32;
    let mut v49542: u32 = (v49541 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v49543: u32 = (v49540 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v49544: u32 = (v49543 as u64).wrapping_sub(v49542 as u64)
        as u32;
    let mut v49545: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v49546: u32 = v49545 as u32;
    let mut v49547: u32 = (v49534 as u64 & v49546 as u64) as u32;
    let mut v49548: u32 = ((v49547 as u64) << 1 as u64)
        as u32;
    let mut v49549: u32 = (v49548 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v49550: u32 = (v49547 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v49551: u32 = (v49550 as u64).wrapping_sub(v49549 as u64)
        as u32;
    let mut v49552: u32 = (v49544 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v49553: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v49554: u32 = v49553 as u32;
    let mut v49555: u32 = (v49554 as u64
        & 31 as u64 as u64) as u32;
    let mut v49556: u32 = ((v49552 as u64) << v49555) as u32;
    let mut v49557: u32 = ((v49556 as u64) << 1 as u64)
        as u32;
    let mut v49558: u32 = (v49557 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v49559: u32 = (v49551 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v49560: u32 = (v49556 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v49561: u32 = (v49560 as u64).wrapping_sub(v49558 as u64)
        as u32;
    let mut v49562: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v49563: u32 = v49562 as u32;
    let mut v49564: u32 = (v49563 as u64
        & 31 as u64 as u64) as u32;
    let mut v49565: u32 = (v49559 as u64 >> v49564) as u32;
    let mut v49566: u32 = ((v49565 as u64) << 1 as u64)
        as u32;
    let mut v49567: u32 = (v49566 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v49568: u32 = (v49565 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v49569: u32 = (v49568 as u64).wrapping_sub(v49567 as u64)
        as u32;
    let mut v49570: u32 = (v49569 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v49571: u32 = (v49561 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v49572: u32 = (v49571 as u64 | v49570 as u64) as u32;
    let mut v49573: u32 = ((v49572 as u64) << 1 as u64)
        as u32;
    let mut v49574: u32 = (v49573 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v49575: u32 = (v49572 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v49576: u32 = (v49575 as u64).wrapping_sub(v49574 as u64)
        as u32;
    let mut v49577: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v49578: u64 = v49577 ^ (*s).v14059;
    let mut v49579: u32 = v49578 as u32;
    let mut v49580: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49581: u64 = v49535.wrapping_add(v49580);
    let mut v49582: u64 = profile_read((*s).ctx, v49581, 1 as u64);
    let mut v49583: u32 = (v49576 as u64 ^ v49579 as u64) as u32;
    let mut v49584: u32 = (v49583 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v49585: u64 = v49584 as u64;
    let mut v49586: u64 = v49582 << 2 as u64;
    let mut v49587: u64 = v49586 & 1020 as u64 as u64;
    let mut v49588: u64 = v49587.wrapping_add(v49580);
    profile_write((*s).ctx, v49588, 4 as u64, v49585);
    let mut v49590: u64 = (*s)
        .v14058
        .wrapping_add(184 as u64 as u64);
    let mut v49591: u64 = profile_read((*s).ctx, v49590, 4 as u64);
    let mut v49592: u64 = v49591 ^ (*s).v14157;
    let mut v49593: u32 = v49592 as u32;
    let mut v49594: u32 = (v49593 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v49595: u64 = v49594 as u64;
    let mut v49596: u64 = v49455
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v49596);
    let mut v49598: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v49599: u32 = (v49461 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v49600: u64 = v49535.wrapping_add(v49598);
    profile_write((*s).ctx, v49600, 4 as u64, v49595);
    let mut v49602: u64 = v49599 as i32 as u64;
    let mut v49603: u64 = v49602 << 2 as u64;
    let mut v49604: u64 = v49603.wrapping_add((*s).v61);
    let mut v49605: u64 = profile_read((*s).ctx, v49604, 4 as u64);
    let mut v49606: u64 = v49605
        & 4294967295 as u64 as u64;
    let mut v49607: u8 = ((v49606 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v49607 != 0 {
        return 253 as u32
    } else {
        (*s).v68 = 209706 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_253(mut s: *mut forward_state) -> u32 {
    let mut v49609: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v49610: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v49611: u32 = v49610 as u32;
    let mut v49612: u32 = (v49611 as u64
        & 233 as u64 as u64) as u32;
    let mut v49613: u32 = ((v49611 as u64) << 1 as u64)
        as u32;
    let mut v49614: u32 = (v49613 as u64
        & 18 as u64 as u64) as u32;
    let mut v49615: u32 = v49609 as u32;
    let mut v49616: u32 = (v49615 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v49617: u32 = (v49612 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v49618: u32 = (v49617 as u64).wrapping_sub(v49614 as u64)
        as u32;
    let mut v49619: u64 = v49616 as i32 as u64;
    let mut v49620: u32 = (v49618 as u64 >> 1 as u64)
        as u32;
    let mut v49621: u32 = (v49620 as u64
        & 127 as u64 as u64) as u32;
    let mut v49622: u32 = (v49621 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v49623: u32 = ((v49622 as u64) << 1 as u64)
        as u32;
    let mut v49624: u32 = (v49623 as u64
        & 96 as u64 as u64) as u32;
    let mut v49625: u32 = (v49622 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v49626: u32 = (v49625 as u64).wrapping_sub(v49624 as u64)
        as u32;
    let mut v49627: u32 = (v49626 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v49628: u32 = ((v49627 as u64) << 1 as u64)
        as u32;
    let mut v49629: u32 = (v49628 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v49630: u32 = (v49627 as u64).wrapping_sub(v49629 as u64)
        as u32;
    let mut v49631: u32 = (v49630 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v49632: u32 = (v49631 as u64
        ^ 428247172 as u64 as u64) as u32;
    let mut v49633: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v49634: u32 = v49633 as u32;
    let mut v49635: u32 = (v49632 as u64 & v49634 as u64) as u32;
    let mut v49636: u32 = ((v49635 as u64) << 1 as u64)
        as u32;
    let mut v49637: u32 = (v49636 as u64
        & 206 as u64 as u64) as u32;
    let mut v49638: u32 = (v49635 as u64).wrapping_sub(v49637 as u64)
        as u32;
    let mut v49639: u8 = v49638 as u8;
    let mut v49640: u8 = (v49639 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v49641: u8 = (v49640 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v49642: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v49643: u8 = v49642 as u8;
    let mut v49644: u8 = (v49643 as u64
        & 31 as u64 as u64) as u8;
    let mut v49645: u8 = (v49641 as u64 >> v49644 as i32)
        as u8;
    let mut v49646: u64 = v49619 << 3 as u64;
    let mut v49647: u64 = v49646.wrapping_add((*s).v84);
    let mut v49648: u64 = profile_read((*s).ctx, v49647, 8 as u64);
    let mut v49649: u8 = ((v49645 as u64) << 1 as u64)
        as u8;
    let mut v49650: u8 = v49631 as u8;
    let mut v49651: u8 = (v49650 as u64
        ^ 132 as u64 as u64) as u8;
    let mut v49652: u8 = (v49649 as u64
        & 20 as u64 as u64) as u8;
    let mut v49653: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v49654: u8 = v49653 as u8;
    let mut v49655: u8 = (v49654 as u64
        & 31 as u64 as u64) as u8;
    let mut v49656: u8 = ((v49651 as u64) << v49655 as i32)
        as u8;
    let mut v49657: u8 = ((v49656 as u64) << 1 as u64)
        as u8;
    let mut v49658: u8 = (v49657 as u64
        & 100 as u64 as u64) as u8;
    let mut v49659: u64 = v49648
        .wrapping_add(18446744072017983010 as u64 as u64);
    let mut v49660: u64 = profile_read((*s).ctx, v49659, 4 as u64);
    let mut v49661: u32 = v49660 as u32;
    let mut v49662: u32 = (v49661 as u64
        ^ 2885863514 as u64 as u64) as u32;
    let mut v49663: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v49664: u32 = v49663 as u32;
    let mut v49665: u32 = (v49662 as u64 & v49664 as u64) as u32;
    let mut v49666: u32 = ((v49665 as u64) << 1 as u64)
        as u32;
    let mut v49667: u32 = (v49666 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v49668: u32 = (v49665 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v49669: u32 = (v49668 as u64).wrapping_sub(v49667 as u64)
        as u32;
    let mut v49670: u8 = (v49645 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v49671: u8 = (v49670 as u64).wrapping_sub(v49652 as u64)
        as u8;
    let mut v49672: u8 = (v49656 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v49673: u8 = (v49672 as u64).wrapping_sub(v49658 as u64)
        as u8;
    let mut v49674: u32 = (v49669 as u64 >> 1 as u64)
        as u32;
    let mut v49675: u8 = (v49673 as u64 ^ v49671 as u64) as u8;
    let mut v49676: u8 = (v49675 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v49677: u8 = (v49676 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v49678: u32 = v49677 as u32;
    let mut v49679: u64 = v49677 as u64;
    let mut v49680: u32 = (v49678 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v49681: u32 = ((v49678 as u64) << 1 as u64)
        as u32;
    let mut v49682: u32 = (v49681 as u64
        & 500 as u64 as u64) as u32;
    let mut v49683: u32 = (v49680 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v49684: u32 = (v49683 as u64).wrapping_add(v49682 as u64)
        as u32;
    let mut v49685: u64 = v49684 as u64;
    let mut v49686: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49687: u32 = (v49674 as u64 ^ v49661 as u64) as u32;
    let mut v49688: u32 = (v49687 as u64
        ^ 2724496946 as u64 as u64) as u32;
    let mut v49689: u64 = v49679 << 2 as u64;
    let mut v49690: u64 = v49689.wrapping_add(v49686);
    profile_write((*s).ctx, v49690, 4 as u64, v49685);
    let mut v49692: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v49693: u32 = v49692 as u32;
    let mut v49694: u32 = (v49688 as u64 & v49693 as u64) as u32;
    let mut v49695: u32 = ((v49694 as u64) << 1 as u64)
        as u32;
    let mut v49696: u32 = (v49695 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v49697: u32 = (v49694 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v49698: u32 = (v49697 as u64).wrapping_sub(v49696 as u64)
        as u32;
    let mut v49699: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v49700: u32 = v49699 as u32;
    let mut v49701: u32 = (v49688 as u64 & v49700 as u64) as u32;
    let mut v49702: u32 = ((v49701 as u64) << 1 as u64)
        as u32;
    let mut v49703: u32 = (v49702 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v49704: u32 = (v49701 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v49705: u32 = (v49704 as u64).wrapping_sub(v49703 as u64)
        as u32;
    let mut v49706: u32 = (v49698 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v49707: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v49708: u32 = v49707 as u32;
    let mut v49709: u32 = (v49708 as u64
        & 31 as u64 as u64) as u32;
    let mut v49710: u32 = ((v49706 as u64) << v49709) as u32;
    let mut v49711: u32 = ((v49710 as u64) << 1 as u64)
        as u32;
    let mut v49712: u32 = (v49711 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v49713: u32 = (v49705 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v49714: u32 = (v49710 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v49715: u32 = (v49714 as u64).wrapping_sub(v49712 as u64)
        as u32;
    let mut v49716: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v49717: u32 = v49716 as u32;
    let mut v49718: u32 = (v49717 as u64
        & 31 as u64 as u64) as u32;
    let mut v49719: u32 = (v49713 as u64 >> v49718) as u32;
    let mut v49720: u32 = ((v49719 as u64) << 1 as u64)
        as u32;
    let mut v49721: u32 = (v49720 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v49722: u32 = (v49719 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v49723: u32 = (v49722 as u64).wrapping_sub(v49721 as u64)
        as u32;
    let mut v49724: u32 = (v49723 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v49725: u32 = (v49715 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v49726: u32 = (v49725 as u64 | v49724 as u64) as u32;
    let mut v49727: u32 = ((v49726 as u64) << 1 as u64)
        as u32;
    let mut v49728: u32 = (v49727 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v49729: u32 = (v49726 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v49730: u32 = (v49729 as u64).wrapping_sub(v49728 as u64)
        as u32;
    let mut v49731: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v49732: u64 = v49731 ^ (*s).v14059;
    let mut v49733: u32 = v49732 as u32;
    let mut v49734: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49735: u64 = v49689.wrapping_add(v49734);
    let mut v49736: u64 = profile_read((*s).ctx, v49735, 1 as u64);
    let mut v49737: u32 = (v49730 as u64 ^ v49733 as u64) as u32;
    let mut v49738: u32 = (v49737 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v49739: u64 = v49738 as u64;
    let mut v49740: u64 = v49736 << 2 as u64;
    let mut v49741: u64 = v49740 & 1020 as u64 as u64;
    let mut v49742: u64 = v49741.wrapping_add(v49734);
    profile_write((*s).ctx, v49742, 4 as u64, v49739);
    let mut v49744: u64 = (*s)
        .v14058
        .wrapping_add(188 as u64 as u64);
    let mut v49745: u64 = profile_read((*s).ctx, v49744, 4 as u64);
    let mut v49746: u64 = v49745 ^ (*s).v14157;
    let mut v49747: u32 = v49746 as u32;
    let mut v49748: u32 = (v49747 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v49749: u64 = v49748 as u64;
    let mut v49750: u64 = v49609
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v49750);
    let mut v49752: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v49753: u32 = (v49615 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v49754: u64 = v49689.wrapping_add(v49752);
    profile_write((*s).ctx, v49754, 4 as u64, v49749);
    let mut v49756: u64 = v49753 as i32 as u64;
    let mut v49757: u64 = v49756 << 2 as u64;
    let mut v49758: u64 = v49757.wrapping_add((*s).v61);
    let mut v49759: u64 = profile_read((*s).ctx, v49758, 4 as u64);
    let mut v49760: u64 = v49759
        & 4294967295 as u64 as u64;
    let mut v49761: u8 = ((v49760 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v49761 != 0 {
        return 254 as u32
    } else {
        (*s).v68 = 209858 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_254(mut s: *mut forward_state) -> u32 {
    let mut v49763: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v49764: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v49765: u32 = v49764 as u32;
    let mut v49766: u32 = (v49765 as u64
        & 234 as u64 as u64) as u32;
    let mut v49767: u32 = ((v49765 as u64) << 1 as u64)
        as u32;
    let mut v49768: u32 = (v49767 as u64
        & 16 as u64 as u64) as u32;
    let mut v49769: u32 = v49763 as u32;
    let mut v49770: u32 = (v49769 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v49771: u32 = (v49766 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v49772: u32 = (v49771 as u64).wrapping_sub(v49768 as u64)
        as u32;
    let mut v49773: u64 = v49770 as i32 as u64;
    let mut v49774: u32 = (v49772 as u64 >> 1 as u64)
        as u32;
    let mut v49775: u32 = (v49774 as u64
        & 127 as u64 as u64) as u32;
    let mut v49776: u32 = (v49775 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v49777: u32 = ((v49776 as u64) << 1 as u64)
        as u32;
    let mut v49778: u32 = (v49777 as u64
        & 96 as u64 as u64) as u32;
    let mut v49779: u32 = (v49776 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v49780: u32 = (v49779 as u64).wrapping_sub(v49778 as u64)
        as u32;
    let mut v49781: u32 = (v49780 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v49782: u32 = ((v49781 as u64) << 1 as u64)
        as u32;
    let mut v49783: u32 = (v49782 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v49784: u32 = (v49781 as u64).wrapping_sub(v49783 as u64)
        as u32;
    let mut v49785: u32 = (v49784 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v49786: u32 = (v49785 as u64
        ^ 428247175 as u64 as u64) as u32;
    let mut v49787: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v49788: u32 = v49787 as u32;
    let mut v49789: u32 = (v49786 as u64 & v49788 as u64) as u32;
    let mut v49790: u32 = ((v49789 as u64) << 1 as u64)
        as u32;
    let mut v49791: u32 = (v49790 as u64
        & 206 as u64 as u64) as u32;
    let mut v49792: u32 = (v49789 as u64).wrapping_sub(v49791 as u64)
        as u32;
    let mut v49793: u8 = v49792 as u8;
    let mut v49794: u8 = (v49793 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v49795: u8 = (v49794 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v49796: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v49797: u8 = v49796 as u8;
    let mut v49798: u8 = (v49797 as u64
        & 31 as u64 as u64) as u8;
    let mut v49799: u8 = (v49795 as u64 >> v49798 as i32)
        as u8;
    let mut v49800: u64 = v49773 << 3 as u64;
    let mut v49801: u64 = v49800.wrapping_add((*s).v84);
    let mut v49802: u64 = profile_read((*s).ctx, v49801, 8 as u64);
    let mut v49803: u8 = ((v49799 as u64) << 1 as u64)
        as u8;
    let mut v49804: u8 = v49785 as u8;
    let mut v49805: u8 = (v49804 as u64
        ^ 135 as u64 as u64) as u8;
    let mut v49806: u8 = (v49803 as u64
        & 20 as u64 as u64) as u8;
    let mut v49807: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v49808: u8 = v49807 as u8;
    let mut v49809: u8 = (v49808 as u64
        & 31 as u64 as u64) as u8;
    let mut v49810: u8 = ((v49805 as u64) << v49809 as i32)
        as u8;
    let mut v49811: u8 = ((v49810 as u64) << 1 as u64)
        as u8;
    let mut v49812: u8 = (v49811 as u64
        & 100 as u64 as u64) as u8;
    let mut v49813: u64 = v49802
        .wrapping_add(18446744072017983006 as u64 as u64);
    let mut v49814: u64 = profile_read((*s).ctx, v49813, 4 as u64);
    let mut v49815: u32 = v49814 as u32;
    let mut v49816: u32 = (v49815 as u64
        ^ 2885863513 as u64 as u64) as u32;
    let mut v49817: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v49818: u32 = v49817 as u32;
    let mut v49819: u32 = (v49816 as u64 & v49818 as u64) as u32;
    let mut v49820: u32 = ((v49819 as u64) << 1 as u64)
        as u32;
    let mut v49821: u32 = (v49820 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v49822: u32 = (v49819 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v49823: u32 = (v49822 as u64).wrapping_sub(v49821 as u64)
        as u32;
    let mut v49824: u8 = (v49799 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v49825: u8 = (v49824 as u64).wrapping_sub(v49806 as u64)
        as u8;
    let mut v49826: u8 = (v49810 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v49827: u8 = (v49826 as u64).wrapping_sub(v49812 as u64)
        as u8;
    let mut v49828: u32 = (v49823 as u64 >> 1 as u64)
        as u32;
    let mut v49829: u8 = (v49827 as u64 ^ v49825 as u64) as u8;
    let mut v49830: u8 = (v49829 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v49831: u8 = (v49830 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v49832: u32 = v49831 as u32;
    let mut v49833: u64 = v49831 as u64;
    let mut v49834: u32 = (v49832 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v49835: u32 = ((v49832 as u64) << 1 as u64)
        as u32;
    let mut v49836: u32 = (v49835 as u64
        & 500 as u64 as u64) as u32;
    let mut v49837: u32 = (v49834 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v49838: u32 = (v49837 as u64).wrapping_add(v49836 as u64)
        as u32;
    let mut v49839: u64 = v49838 as u64;
    let mut v49840: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49841: u32 = (v49828 as u64 ^ v49815 as u64) as u32;
    let mut v49842: u32 = (v49841 as u64
        ^ 2724496945 as u64 as u64) as u32;
    let mut v49843: u64 = v49833 << 2 as u64;
    let mut v49844: u64 = v49843.wrapping_add(v49840);
    profile_write((*s).ctx, v49844, 4 as u64, v49839);
    let mut v49846: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v49847: u32 = v49846 as u32;
    let mut v49848: u32 = (v49842 as u64 & v49847 as u64) as u32;
    let mut v49849: u32 = ((v49848 as u64) << 1 as u64)
        as u32;
    let mut v49850: u32 = (v49849 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v49851: u32 = (v49848 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v49852: u32 = (v49851 as u64).wrapping_sub(v49850 as u64)
        as u32;
    let mut v49853: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v49854: u32 = v49853 as u32;
    let mut v49855: u32 = (v49842 as u64 & v49854 as u64) as u32;
    let mut v49856: u32 = ((v49855 as u64) << 1 as u64)
        as u32;
    let mut v49857: u32 = (v49856 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v49858: u32 = (v49855 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v49859: u32 = (v49858 as u64).wrapping_sub(v49857 as u64)
        as u32;
    let mut v49860: u32 = (v49852 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v49861: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v49862: u32 = v49861 as u32;
    let mut v49863: u32 = (v49862 as u64
        & 31 as u64 as u64) as u32;
    let mut v49864: u32 = ((v49860 as u64) << v49863) as u32;
    let mut v49865: u32 = ((v49864 as u64) << 1 as u64)
        as u32;
    let mut v49866: u32 = (v49865 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v49867: u32 = (v49859 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v49868: u32 = (v49864 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v49869: u32 = (v49868 as u64).wrapping_sub(v49866 as u64)
        as u32;
    let mut v49870: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v49871: u32 = v49870 as u32;
    let mut v49872: u32 = (v49871 as u64
        & 31 as u64 as u64) as u32;
    let mut v49873: u32 = (v49867 as u64 >> v49872) as u32;
    let mut v49874: u32 = ((v49873 as u64) << 1 as u64)
        as u32;
    let mut v49875: u32 = (v49874 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v49876: u32 = (v49873 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v49877: u32 = (v49876 as u64).wrapping_sub(v49875 as u64)
        as u32;
    let mut v49878: u32 = (v49877 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v49879: u32 = (v49869 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v49880: u32 = (v49879 as u64 | v49878 as u64) as u32;
    let mut v49881: u32 = ((v49880 as u64) << 1 as u64)
        as u32;
    let mut v49882: u32 = (v49881 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v49883: u32 = (v49880 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v49884: u32 = (v49883 as u64).wrapping_sub(v49882 as u64)
        as u32;
    let mut v49885: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v49886: u64 = v49885 ^ (*s).v14059;
    let mut v49887: u32 = v49886 as u32;
    let mut v49888: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49889: u64 = v49843.wrapping_add(v49888);
    let mut v49890: u64 = profile_read((*s).ctx, v49889, 1 as u64);
    let mut v49891: u32 = (v49884 as u64 ^ v49887 as u64) as u32;
    let mut v49892: u32 = (v49891 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v49893: u64 = v49892 as u64;
    let mut v49894: u64 = v49890 << 2 as u64;
    let mut v49895: u64 = v49894 & 1020 as u64 as u64;
    let mut v49896: u64 = v49895.wrapping_add(v49888);
    profile_write((*s).ctx, v49896, 4 as u64, v49893);
    let mut v49898: u64 = (*s)
        .v14058
        .wrapping_add(176 as u64 as u64);
    let mut v49899: u64 = profile_read((*s).ctx, v49898, 4 as u64);
    let mut v49900: u64 = v49899 ^ (*s).v14157;
    let mut v49901: u32 = v49900 as u32;
    let mut v49902: u32 = (v49901 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v49903: u64 = v49902 as u64;
    let mut v49904: u64 = v49763
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v49904);
    let mut v49906: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v49907: u32 = (v49769 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v49908: u64 = v49843.wrapping_add(v49906);
    profile_write((*s).ctx, v49908, 4 as u64, v49903);
    let mut v49910: u64 = v49907 as i32 as u64;
    let mut v49911: u64 = v49910 << 2 as u64;
    let mut v49912: u64 = v49911.wrapping_add((*s).v61);
    let mut v49913: u64 = profile_read((*s).ctx, v49912, 4 as u64);
    let mut v49914: u64 = v49913
        & 4294967295 as u64 as u64;
    let mut v49915: u8 = ((v49914 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v49915 != 0 {
        return 255 as u32
    } else {
        (*s).v68 = 210010 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_255(mut s: *mut forward_state) -> u32 {
    let mut v49917: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v49918: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v49919: u32 = v49918 as u32;
    let mut v49920: u32 = (v49919 as u64
        & 235 as u64 as u64) as u32;
    let mut v49921: u32 = ((v49919 as u64) << 1 as u64)
        as u32;
    let mut v49922: u32 = (v49921 as u64
        & 18 as u64 as u64) as u32;
    let mut v49923: u32 = v49917 as u32;
    let mut v49924: u32 = (v49923 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v49925: u32 = (v49920 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v49926: u32 = (v49925 as u64).wrapping_sub(v49922 as u64)
        as u32;
    let mut v49927: u64 = v49924 as i32 as u64;
    let mut v49928: u32 = (v49926 as u64 >> 1 as u64)
        as u32;
    let mut v49929: u32 = (v49928 as u64
        & 127 as u64 as u64) as u32;
    let mut v49930: u32 = (v49929 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v49931: u32 = ((v49930 as u64) << 1 as u64)
        as u32;
    let mut v49932: u32 = (v49931 as u64
        & 96 as u64 as u64) as u32;
    let mut v49933: u32 = (v49930 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v49934: u32 = (v49933 as u64).wrapping_sub(v49932 as u64)
        as u32;
    let mut v49935: u32 = (v49934 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v49936: u32 = ((v49935 as u64) << 1 as u64)
        as u32;
    let mut v49937: u32 = (v49936 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v49938: u32 = (v49935 as u64).wrapping_sub(v49937 as u64)
        as u32;
    let mut v49939: u32 = (v49938 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v49940: u32 = (v49939 as u64
        ^ 428247174 as u64 as u64) as u32;
    let mut v49941: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v49942: u32 = v49941 as u32;
    let mut v49943: u32 = (v49940 as u64 & v49942 as u64) as u32;
    let mut v49944: u32 = ((v49943 as u64) << 1 as u64)
        as u32;
    let mut v49945: u32 = (v49944 as u64
        & 206 as u64 as u64) as u32;
    let mut v49946: u32 = (v49943 as u64).wrapping_sub(v49945 as u64)
        as u32;
    let mut v49947: u8 = v49946 as u8;
    let mut v49948: u8 = (v49947 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v49949: u8 = (v49948 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v49950: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v49951: u8 = v49950 as u8;
    let mut v49952: u8 = (v49951 as u64
        & 31 as u64 as u64) as u8;
    let mut v49953: u8 = (v49949 as u64 >> v49952 as i32)
        as u8;
    let mut v49954: u64 = v49927 << 3 as u64;
    let mut v49955: u64 = v49954.wrapping_add((*s).v84);
    let mut v49956: u64 = profile_read((*s).ctx, v49955, 8 as u64);
    let mut v49957: u8 = ((v49953 as u64) << 1 as u64)
        as u8;
    let mut v49958: u8 = v49939 as u8;
    let mut v49959: u8 = (v49958 as u64
        ^ 134 as u64 as u64) as u8;
    let mut v49960: u8 = (v49957 as u64
        & 20 as u64 as u64) as u8;
    let mut v49961: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v49962: u8 = v49961 as u8;
    let mut v49963: u8 = (v49962 as u64
        & 31 as u64 as u64) as u8;
    let mut v49964: u8 = ((v49959 as u64) << v49963 as i32)
        as u8;
    let mut v49965: u8 = ((v49964 as u64) << 1 as u64)
        as u8;
    let mut v49966: u8 = (v49965 as u64
        & 100 as u64 as u64) as u8;
    let mut v49967: u64 = v49956
        .wrapping_add(18446744072017983002 as u64 as u64);
    let mut v49968: u64 = profile_read((*s).ctx, v49967, 4 as u64);
    let mut v49969: u32 = v49968 as u32;
    let mut v49970: u32 = (v49969 as u64
        ^ 2885863512 as u64 as u64) as u32;
    let mut v49971: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v49972: u32 = v49971 as u32;
    let mut v49973: u32 = (v49970 as u64 & v49972 as u64) as u32;
    let mut v49974: u32 = ((v49973 as u64) << 1 as u64)
        as u32;
    let mut v49975: u32 = (v49974 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v49976: u32 = (v49973 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v49977: u32 = (v49976 as u64).wrapping_sub(v49975 as u64)
        as u32;
    let mut v49978: u8 = (v49953 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v49979: u8 = (v49978 as u64).wrapping_sub(v49960 as u64)
        as u8;
    let mut v49980: u8 = (v49964 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v49981: u8 = (v49980 as u64).wrapping_sub(v49966 as u64)
        as u8;
    let mut v49982: u32 = (v49977 as u64 >> 1 as u64)
        as u32;
    let mut v49983: u8 = (v49981 as u64 ^ v49979 as u64) as u8;
    let mut v49984: u8 = (v49983 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v49985: u8 = (v49984 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v49986: u32 = v49985 as u32;
    let mut v49987: u64 = v49985 as u64;
    let mut v49988: u32 = (v49986 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v49989: u32 = ((v49986 as u64) << 1 as u64)
        as u32;
    let mut v49990: u32 = (v49989 as u64
        & 500 as u64 as u64) as u32;
    let mut v49991: u32 = (v49988 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v49992: u32 = (v49991 as u64).wrapping_add(v49990 as u64)
        as u32;
    let mut v49993: u64 = v49992 as u64;
    let mut v49994: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49995: u32 = (v49982 as u64 ^ v49969 as u64) as u32;
    let mut v49996: u32 = (v49995 as u64
        ^ 2724496944 as u64 as u64) as u32;
    let mut v49997: u64 = v49987 << 2 as u64;
    let mut v49998: u64 = v49997.wrapping_add(v49994);
    profile_write((*s).ctx, v49998, 4 as u64, v49993);
    let mut v50000: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v50001: u32 = v50000 as u32;
    let mut v50002: u32 = (v49996 as u64 & v50001 as u64) as u32;
    let mut v50003: u32 = ((v50002 as u64) << 1 as u64)
        as u32;
    let mut v50004: u32 = (v50003 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v50005: u32 = (v50002 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v50006: u32 = (v50005 as u64).wrapping_sub(v50004 as u64)
        as u32;
    let mut v50007: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v50008: u32 = v50007 as u32;
    let mut v50009: u32 = (v49996 as u64 & v50008 as u64) as u32;
    let mut v50010: u32 = ((v50009 as u64) << 1 as u64)
        as u32;
    let mut v50011: u32 = (v50010 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v50012: u32 = (v50009 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v50013: u32 = (v50012 as u64).wrapping_sub(v50011 as u64)
        as u32;
    let mut v50014: u32 = (v50006 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v50015: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v50016: u32 = v50015 as u32;
    let mut v50017: u32 = (v50016 as u64
        & 31 as u64 as u64) as u32;
    let mut v50018: u32 = ((v50014 as u64) << v50017) as u32;
    let mut v50019: u32 = ((v50018 as u64) << 1 as u64)
        as u32;
    let mut v50020: u32 = (v50019 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v50021: u32 = (v50013 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v50022: u32 = (v50018 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v50023: u32 = (v50022 as u64).wrapping_sub(v50020 as u64)
        as u32;
    let mut v50024: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v50025: u32 = v50024 as u32;
    let mut v50026: u32 = (v50025 as u64
        & 31 as u64 as u64) as u32;
    let mut v50027: u32 = (v50021 as u64 >> v50026) as u32;
    let mut v50028: u32 = ((v50027 as u64) << 1 as u64)
        as u32;
    let mut v50029: u32 = (v50028 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v50030: u32 = (v50027 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v50031: u32 = (v50030 as u64).wrapping_sub(v50029 as u64)
        as u32;
    let mut v50032: u32 = (v50031 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v50033: u32 = (v50023 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v50034: u32 = (v50033 as u64 | v50032 as u64) as u32;
    let mut v50035: u32 = ((v50034 as u64) << 1 as u64)
        as u32;
    let mut v50036: u32 = (v50035 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v50037: u32 = (v50034 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v50038: u32 = (v50037 as u64).wrapping_sub(v50036 as u64)
        as u32;
    let mut v50039: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v50040: u64 = v50039 ^ (*s).v14059;
    let mut v50041: u32 = v50040 as u32;
    let mut v50042: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50043: u64 = v49997.wrapping_add(v50042);
    let mut v50044: u64 = profile_read((*s).ctx, v50043, 1 as u64);
    let mut v50045: u32 = (v50038 as u64 ^ v50041 as u64) as u32;
    let mut v50046: u32 = (v50045 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v50047: u64 = v50046 as u64;
    let mut v50048: u64 = v50044 << 2 as u64;
    let mut v50049: u64 = v50048 & 1020 as u64 as u64;
    let mut v50050: u64 = v50049.wrapping_add(v50042);
    profile_write((*s).ctx, v50050, 4 as u64, v50047);
    let mut v50052: u64 = (*s)
        .v14058
        .wrapping_add(180 as u64 as u64);
    let mut v50053: u64 = profile_read((*s).ctx, v50052, 4 as u64);
    let mut v50054: u64 = v50053 ^ (*s).v14157;
    let mut v50055: u32 = v50054 as u32;
    let mut v50056: u32 = (v50055 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v50057: u64 = v50056 as u64;
    let mut v50058: u64 = v49917
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v50058);
    let mut v50060: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v50061: u32 = (v49923 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v50062: u64 = v49997.wrapping_add(v50060);
    profile_write((*s).ctx, v50062, 4 as u64, v50057);
    let mut v50064: u64 = v50061 as i32 as u64;
    let mut v50065: u64 = v50064 << 2 as u64;
    let mut v50066: u64 = v50065.wrapping_add((*s).v61);
    let mut v50067: u64 = profile_read((*s).ctx, v50066, 4 as u64);
    let mut v50068: u64 = v50067
        & 4294967295 as u64 as u64;
    let mut v50069: u8 = ((v50068 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v50069 != 0 {
        return 256 as u32
    } else {
        (*s).v68 = 210162 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_256(mut s: *mut forward_state) -> u32 {
    let mut v50071: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v50072: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v50073: u32 = v50072 as u32;
    let mut v50074: u32 = (v50073 as u64
        & 236 as u64 as u64) as u32;
    let mut v50075: u32 = ((v50073 as u64) << 1 as u64)
        as u32;
    let mut v50076: u32 = (v50075 as u64
        & 24 as u64 as u64) as u32;
    let mut v50077: u32 = v50071 as u32;
    let mut v50078: u32 = (v50077 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v50079: u32 = (v50074 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v50080: u32 = (v50079 as u64).wrapping_sub(v50076 as u64)
        as u32;
    let mut v50081: u64 = v50078 as i32 as u64;
    let mut v50082: u32 = (v50080 as u64 >> 1 as u64)
        as u32;
    let mut v50083: u32 = (v50082 as u64
        & 126 as u64 as u64) as u32;
    let mut v50084: u32 = (v50083 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v50085: u32 = ((v50084 as u64) << 1 as u64)
        as u32;
    let mut v50086: u32 = (v50085 as u64
        & 96 as u64 as u64) as u32;
    let mut v50087: u32 = (v50084 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v50088: u32 = (v50087 as u64).wrapping_sub(v50086 as u64)
        as u32;
    let mut v50089: u32 = (v50088 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v50090: u32 = ((v50089 as u64) << 1 as u64)
        as u32;
    let mut v50091: u32 = (v50090 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v50092: u32 = (v50089 as u64).wrapping_sub(v50091 as u64)
        as u32;
    let mut v50093: u32 = (v50092 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v50094: u32 = (v50093 as u64
        ^ 428247169 as u64 as u64) as u32;
    let mut v50095: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v50096: u32 = v50095 as u32;
    let mut v50097: u32 = (v50094 as u64 & v50096 as u64) as u32;
    let mut v50098: u32 = ((v50097 as u64) << 1 as u64)
        as u32;
    let mut v50099: u32 = (v50098 as u64
        & 206 as u64 as u64) as u32;
    let mut v50100: u32 = (v50097 as u64).wrapping_sub(v50099 as u64)
        as u32;
    let mut v50101: u8 = v50100 as u8;
    let mut v50102: u8 = (v50101 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v50103: u8 = (v50102 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v50104: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v50105: u8 = v50104 as u8;
    let mut v50106: u8 = (v50105 as u64
        & 31 as u64 as u64) as u8;
    let mut v50107: u8 = (v50103 as u64 >> v50106 as i32)
        as u8;
    let mut v50108: u64 = v50081 << 3 as u64;
    let mut v50109: u64 = v50108.wrapping_add((*s).v84);
    let mut v50110: u64 = profile_read((*s).ctx, v50109, 8 as u64);
    let mut v50111: u8 = ((v50107 as u64) << 1 as u64)
        as u8;
    let mut v50112: u8 = v50093 as u8;
    let mut v50113: u8 = (v50112 as u64
        ^ 129 as u64 as u64) as u8;
    let mut v50114: u8 = (v50111 as u64
        & 20 as u64 as u64) as u8;
    let mut v50115: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v50116: u8 = v50115 as u8;
    let mut v50117: u8 = (v50116 as u64
        & 31 as u64 as u64) as u8;
    let mut v50118: u8 = ((v50113 as u64) << v50117 as i32)
        as u8;
    let mut v50119: u8 = ((v50118 as u64) << 1 as u64)
        as u8;
    let mut v50120: u8 = (v50119 as u64
        & 100 as u64 as u64) as u8;
    let mut v50121: u64 = v50110
        .wrapping_add(18446744072017982998 as u64 as u64);
    let mut v50122: u64 = profile_read((*s).ctx, v50121, 4 as u64);
    let mut v50123: u32 = v50122 as u32;
    let mut v50124: u32 = (v50123 as u64
        ^ 2885863519 as u64 as u64) as u32;
    let mut v50125: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v50126: u32 = v50125 as u32;
    let mut v50127: u32 = (v50124 as u64 & v50126 as u64) as u32;
    let mut v50128: u32 = ((v50127 as u64) << 1 as u64)
        as u32;
    let mut v50129: u32 = (v50128 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v50130: u32 = (v50127 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v50131: u32 = (v50130 as u64).wrapping_sub(v50129 as u64)
        as u32;
    let mut v50132: u8 = (v50107 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v50133: u8 = (v50132 as u64).wrapping_sub(v50114 as u64)
        as u8;
    let mut v50134: u8 = (v50118 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v50135: u8 = (v50134 as u64).wrapping_sub(v50120 as u64)
        as u8;
    let mut v50136: u32 = (v50131 as u64 >> 1 as u64)
        as u32;
    let mut v50137: u8 = (v50135 as u64 ^ v50133 as u64) as u8;
    let mut v50138: u8 = (v50137 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v50139: u8 = (v50138 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v50140: u32 = v50139 as u32;
    let mut v50141: u64 = v50139 as u64;
    let mut v50142: u32 = (v50140 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v50143: u32 = ((v50140 as u64) << 1 as u64)
        as u32;
    let mut v50144: u32 = (v50143 as u64
        & 500 as u64 as u64) as u32;
    let mut v50145: u32 = (v50142 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v50146: u32 = (v50145 as u64).wrapping_add(v50144 as u64)
        as u32;
    let mut v50147: u64 = v50146 as u64;
    let mut v50148: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50149: u32 = (v50136 as u64 ^ v50123 as u64) as u32;
    let mut v50150: u32 = (v50149 as u64
        ^ 2724496951 as u64 as u64) as u32;
    let mut v50151: u64 = v50141 << 2 as u64;
    let mut v50152: u64 = v50151.wrapping_add(v50148);
    profile_write((*s).ctx, v50152, 4 as u64, v50147);
    let mut v50154: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v50155: u32 = v50154 as u32;
    let mut v50156: u32 = (v50150 as u64 & v50155 as u64) as u32;
    let mut v50157: u32 = ((v50156 as u64) << 1 as u64)
        as u32;
    let mut v50158: u32 = (v50157 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v50159: u32 = (v50156 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v50160: u32 = (v50159 as u64).wrapping_sub(v50158 as u64)
        as u32;
    let mut v50161: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v50162: u32 = v50161 as u32;
    let mut v50163: u32 = (v50150 as u64 & v50162 as u64) as u32;
    let mut v50164: u32 = ((v50163 as u64) << 1 as u64)
        as u32;
    let mut v50165: u32 = (v50164 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v50166: u32 = (v50163 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v50167: u32 = (v50166 as u64).wrapping_sub(v50165 as u64)
        as u32;
    let mut v50168: u32 = (v50160 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v50169: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v50170: u32 = v50169 as u32;
    let mut v50171: u32 = (v50170 as u64
        & 31 as u64 as u64) as u32;
    let mut v50172: u32 = ((v50168 as u64) << v50171) as u32;
    let mut v50173: u32 = ((v50172 as u64) << 1 as u64)
        as u32;
    let mut v50174: u32 = (v50173 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v50175: u32 = (v50167 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v50176: u32 = (v50172 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v50177: u32 = (v50176 as u64).wrapping_sub(v50174 as u64)
        as u32;
    let mut v50178: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v50179: u32 = v50178 as u32;
    let mut v50180: u32 = (v50179 as u64
        & 31 as u64 as u64) as u32;
    let mut v50181: u32 = (v50175 as u64 >> v50180) as u32;
    let mut v50182: u32 = ((v50181 as u64) << 1 as u64)
        as u32;
    let mut v50183: u32 = (v50182 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v50184: u32 = (v50181 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v50185: u32 = (v50184 as u64).wrapping_sub(v50183 as u64)
        as u32;
    let mut v50186: u32 = (v50185 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v50187: u32 = (v50177 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v50188: u32 = (v50187 as u64 | v50186 as u64) as u32;
    let mut v50189: u32 = ((v50188 as u64) << 1 as u64)
        as u32;
    let mut v50190: u32 = (v50189 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v50191: u32 = (v50188 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v50192: u32 = (v50191 as u64).wrapping_sub(v50190 as u64)
        as u32;
    let mut v50193: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v50194: u64 = v50193 ^ (*s).v14059;
    let mut v50195: u32 = v50194 as u32;
    let mut v50196: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50197: u64 = v50151.wrapping_add(v50196);
    let mut v50198: u64 = profile_read((*s).ctx, v50197, 1 as u64);
    let mut v50199: u32 = (v50192 as u64 ^ v50195 as u64) as u32;
    let mut v50200: u32 = (v50199 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v50201: u64 = v50200 as u64;
    let mut v50202: u64 = v50198 << 2 as u64;
    let mut v50203: u64 = v50202 & 1020 as u64 as u64;
    let mut v50204: u64 = v50203.wrapping_add(v50196);
    profile_write((*s).ctx, v50204, 4 as u64, v50201);
    let mut v50206: u64 = (*s)
        .v14058
        .wrapping_add(168 as u64 as u64);
    let mut v50207: u64 = profile_read((*s).ctx, v50206, 4 as u64);
    let mut v50208: u64 = v50207 ^ (*s).v14157;
    let mut v50209: u32 = v50208 as u32;
    let mut v50210: u32 = (v50209 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v50211: u64 = v50210 as u64;
    let mut v50212: u64 = v50071
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v50212);
    let mut v50214: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v50215: u32 = (v50077 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v50216: u64 = v50151.wrapping_add(v50214);
    profile_write((*s).ctx, v50216, 4 as u64, v50211);
    let mut v50218: u64 = v50215 as i32 as u64;
    let mut v50219: u64 = v50218 << 2 as u64;
    let mut v50220: u64 = v50219.wrapping_add((*s).v61);
    let mut v50221: u64 = profile_read((*s).ctx, v50220, 4 as u64);
    let mut v50222: u64 = v50221
        & 4294967295 as u64 as u64;
    let mut v50223: u8 = ((v50222 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v50223 != 0 {
        return 257 as u32
    } else {
        (*s).v68 = 210314 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_257(mut s: *mut forward_state) -> u32 {
    let mut v50225: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v50226: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v50227: u32 = v50226 as u32;
    let mut v50228: u32 = (v50227 as u64
        & 237 as u64 as u64) as u32;
    let mut v50229: u32 = ((v50227 as u64) << 1 as u64)
        as u32;
    let mut v50230: u32 = (v50229 as u64
        & 26 as u64 as u64) as u32;
    let mut v50231: u32 = v50225 as u32;
    let mut v50232: u32 = (v50231 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v50233: u32 = (v50228 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v50234: u32 = (v50233 as u64).wrapping_sub(v50230 as u64)
        as u32;
    let mut v50235: u64 = v50232 as i32 as u64;
    let mut v50236: u32 = (v50234 as u64 >> 1 as u64)
        as u32;
    let mut v50237: u32 = (v50236 as u64
        & 127 as u64 as u64) as u32;
    let mut v50238: u32 = (v50237 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v50239: u32 = ((v50238 as u64) << 1 as u64)
        as u32;
    let mut v50240: u32 = (v50239 as u64
        & 96 as u64 as u64) as u32;
    let mut v50241: u32 = (v50238 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v50242: u32 = (v50241 as u64).wrapping_sub(v50240 as u64)
        as u32;
    let mut v50243: u32 = (v50242 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v50244: u32 = ((v50243 as u64) << 1 as u64)
        as u32;
    let mut v50245: u32 = (v50244 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v50246: u32 = (v50243 as u64).wrapping_sub(v50245 as u64)
        as u32;
    let mut v50247: u32 = (v50246 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v50248: u32 = (v50247 as u64
        ^ 428247168 as u64 as u64) as u32;
    let mut v50249: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v50250: u32 = v50249 as u32;
    let mut v50251: u32 = (v50248 as u64 & v50250 as u64) as u32;
    let mut v50252: u32 = ((v50251 as u64) << 1 as u64)
        as u32;
    let mut v50253: u32 = (v50252 as u64
        & 206 as u64 as u64) as u32;
    let mut v50254: u32 = (v50251 as u64).wrapping_sub(v50253 as u64)
        as u32;
    let mut v50255: u8 = v50254 as u8;
    let mut v50256: u8 = (v50255 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v50257: u8 = (v50256 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v50258: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v50259: u8 = v50258 as u8;
    let mut v50260: u8 = (v50259 as u64
        & 31 as u64 as u64) as u8;
    let mut v50261: u8 = (v50257 as u64 >> v50260 as i32)
        as u8;
    let mut v50262: u64 = v50235 << 3 as u64;
    let mut v50263: u64 = v50262.wrapping_add((*s).v84);
    let mut v50264: u64 = profile_read((*s).ctx, v50263, 8 as u64);
    let mut v50265: u8 = ((v50261 as u64) << 1 as u64)
        as u8;
    let mut v50266: u8 = v50247 as u8;
    let mut v50267: u8 = (v50266 as u64
        ^ 128 as u64 as u64) as u8;
    let mut v50268: u8 = (v50265 as u64
        & 20 as u64 as u64) as u8;
    let mut v50269: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v50270: u8 = v50269 as u8;
    let mut v50271: u8 = (v50270 as u64
        & 31 as u64 as u64) as u8;
    let mut v50272: u8 = ((v50267 as u64) << v50271 as i32)
        as u8;
    let mut v50273: u8 = ((v50272 as u64) << 1 as u64)
        as u8;
    let mut v50274: u8 = (v50273 as u64
        & 100 as u64 as u64) as u8;
    let mut v50275: u64 = v50264
        .wrapping_add(18446744072017982994 as u64 as u64);
    let mut v50276: u64 = profile_read((*s).ctx, v50275, 4 as u64);
    let mut v50277: u32 = v50276 as u32;
    let mut v50278: u32 = (v50277 as u64
        ^ 2885863518 as u64 as u64) as u32;
    let mut v50279: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v50280: u32 = v50279 as u32;
    let mut v50281: u32 = (v50278 as u64 & v50280 as u64) as u32;
    let mut v50282: u32 = ((v50281 as u64) << 1 as u64)
        as u32;
    let mut v50283: u32 = (v50282 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v50284: u32 = (v50281 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v50285: u32 = (v50284 as u64).wrapping_sub(v50283 as u64)
        as u32;
    let mut v50286: u8 = (v50261 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v50287: u8 = (v50286 as u64).wrapping_sub(v50268 as u64)
        as u8;
    let mut v50288: u8 = (v50272 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v50289: u8 = (v50288 as u64).wrapping_sub(v50274 as u64)
        as u8;
    let mut v50290: u32 = (v50285 as u64 >> 1 as u64)
        as u32;
    let mut v50291: u8 = (v50289 as u64 ^ v50287 as u64) as u8;
    let mut v50292: u8 = (v50291 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v50293: u8 = (v50292 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v50294: u32 = v50293 as u32;
    let mut v50295: u64 = v50293 as u64;
    let mut v50296: u32 = (v50294 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v50297: u32 = ((v50294 as u64) << 1 as u64)
        as u32;
    let mut v50298: u32 = (v50297 as u64
        & 500 as u64 as u64) as u32;
    let mut v50299: u32 = (v50296 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v50300: u32 = (v50299 as u64).wrapping_add(v50298 as u64)
        as u32;
    let mut v50301: u64 = v50300 as u64;
    let mut v50302: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50303: u32 = (v50290 as u64 ^ v50277 as u64) as u32;
    let mut v50304: u32 = (v50303 as u64
        ^ 2724496950 as u64 as u64) as u32;
    let mut v50305: u64 = v50295 << 2 as u64;
    let mut v50306: u64 = v50305.wrapping_add(v50302);
    profile_write((*s).ctx, v50306, 4 as u64, v50301);
    let mut v50308: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v50309: u32 = v50308 as u32;
    let mut v50310: u32 = (v50304 as u64 & v50309 as u64) as u32;
    let mut v50311: u32 = ((v50310 as u64) << 1 as u64)
        as u32;
    let mut v50312: u32 = (v50311 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v50313: u32 = (v50310 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v50314: u32 = (v50313 as u64).wrapping_sub(v50312 as u64)
        as u32;
    let mut v50315: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v50316: u32 = v50315 as u32;
    let mut v50317: u32 = (v50304 as u64 & v50316 as u64) as u32;
    let mut v50318: u32 = ((v50317 as u64) << 1 as u64)
        as u32;
    let mut v50319: u32 = (v50318 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v50320: u32 = (v50317 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v50321: u32 = (v50320 as u64).wrapping_sub(v50319 as u64)
        as u32;
    let mut v50322: u32 = (v50314 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v50323: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v50324: u32 = v50323 as u32;
    let mut v50325: u32 = (v50324 as u64
        & 31 as u64 as u64) as u32;
    let mut v50326: u32 = ((v50322 as u64) << v50325) as u32;
    let mut v50327: u32 = ((v50326 as u64) << 1 as u64)
        as u32;
    let mut v50328: u32 = (v50327 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v50329: u32 = (v50321 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v50330: u32 = (v50326 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v50331: u32 = (v50330 as u64).wrapping_sub(v50328 as u64)
        as u32;
    let mut v50332: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v50333: u32 = v50332 as u32;
    let mut v50334: u32 = (v50333 as u64
        & 31 as u64 as u64) as u32;
    let mut v50335: u32 = (v50329 as u64 >> v50334) as u32;
    let mut v50336: u32 = ((v50335 as u64) << 1 as u64)
        as u32;
    let mut v50337: u32 = (v50336 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v50338: u32 = (v50335 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v50339: u32 = (v50338 as u64).wrapping_sub(v50337 as u64)
        as u32;
    let mut v50340: u32 = (v50339 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v50341: u32 = (v50331 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v50342: u32 = (v50341 as u64 | v50340 as u64) as u32;
    let mut v50343: u32 = ((v50342 as u64) << 1 as u64)
        as u32;
    let mut v50344: u32 = (v50343 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v50345: u32 = (v50342 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v50346: u32 = (v50345 as u64).wrapping_sub(v50344 as u64)
        as u32;
    let mut v50347: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v50348: u64 = v50347 ^ (*s).v14059;
    let mut v50349: u32 = v50348 as u32;
    let mut v50350: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50351: u64 = v50305.wrapping_add(v50350);
    let mut v50352: u64 = profile_read((*s).ctx, v50351, 1 as u64);
    let mut v50353: u32 = (v50346 as u64 ^ v50349 as u64) as u32;
    let mut v50354: u32 = (v50353 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v50355: u64 = v50354 as u64;
    let mut v50356: u64 = v50352 << 2 as u64;
    let mut v50357: u64 = v50356 & 1020 as u64 as u64;
    let mut v50358: u64 = v50357.wrapping_add(v50350);
    profile_write((*s).ctx, v50358, 4 as u64, v50355);
    let mut v50360: u64 = (*s)
        .v14058
        .wrapping_add(172 as u64 as u64);
    let mut v50361: u64 = profile_read((*s).ctx, v50360, 4 as u64);
    let mut v50362: u64 = v50361 ^ (*s).v14157;
    let mut v50363: u32 = v50362 as u32;
    let mut v50364: u32 = (v50363 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v50365: u64 = v50364 as u64;
    let mut v50366: u64 = v50225
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v50366);
    let mut v50368: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v50369: u32 = (v50231 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v50370: u64 = v50305.wrapping_add(v50368);
    profile_write((*s).ctx, v50370, 4 as u64, v50365);
    let mut v50372: u64 = v50369 as i32 as u64;
    let mut v50373: u64 = v50372 << 2 as u64;
    let mut v50374: u64 = v50373.wrapping_add((*s).v61);
    let mut v50375: u64 = profile_read((*s).ctx, v50374, 4 as u64);
    let mut v50376: u64 = v50375
        & 4294967295 as u64 as u64;
    let mut v50377: u8 = ((v50376 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v50377 != 0 {
        return 258 as u32
    } else {
        (*s).v68 = 210466 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_258(mut s: *mut forward_state) -> u32 {
    let mut v50379: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v50380: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v50381: u32 = v50380 as u32;
    let mut v50382: u32 = (v50381 as u64
        & 238 as u64 as u64) as u32;
    let mut v50383: u32 = ((v50381 as u64) << 1 as u64)
        as u32;
    let mut v50384: u32 = (v50383 as u64
        & 24 as u64 as u64) as u32;
    let mut v50385: u32 = v50379 as u32;
    let mut v50386: u32 = (v50385 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v50387: u32 = (v50382 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v50388: u32 = (v50387 as u64).wrapping_sub(v50384 as u64)
        as u32;
    let mut v50389: u64 = v50386 as i32 as u64;
    let mut v50390: u32 = (v50388 as u64 >> 1 as u64)
        as u32;
    let mut v50391: u32 = (v50390 as u64
        & 127 as u64 as u64) as u32;
    let mut v50392: u32 = (v50391 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v50393: u32 = ((v50392 as u64) << 1 as u64)
        as u32;
    let mut v50394: u32 = (v50393 as u64
        & 96 as u64 as u64) as u32;
    let mut v50395: u32 = (v50392 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v50396: u32 = (v50395 as u64).wrapping_sub(v50394 as u64)
        as u32;
    let mut v50397: u32 = (v50396 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v50398: u32 = ((v50397 as u64) << 1 as u64)
        as u32;
    let mut v50399: u32 = (v50398 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v50400: u32 = (v50397 as u64).wrapping_sub(v50399 as u64)
        as u32;
    let mut v50401: u32 = (v50400 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v50402: u32 = (v50401 as u64
        ^ 428247171 as u64 as u64) as u32;
    let mut v50403: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v50404: u32 = v50403 as u32;
    let mut v50405: u32 = (v50402 as u64 & v50404 as u64) as u32;
    let mut v50406: u32 = ((v50405 as u64) << 1 as u64)
        as u32;
    let mut v50407: u32 = (v50406 as u64
        & 206 as u64 as u64) as u32;
    let mut v50408: u32 = (v50405 as u64).wrapping_sub(v50407 as u64)
        as u32;
    let mut v50409: u8 = v50408 as u8;
    let mut v50410: u8 = (v50409 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v50411: u8 = (v50410 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v50412: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v50413: u8 = v50412 as u8;
    let mut v50414: u8 = (v50413 as u64
        & 31 as u64 as u64) as u8;
    let mut v50415: u8 = (v50411 as u64 >> v50414 as i32)
        as u8;
    let mut v50416: u64 = v50389 << 3 as u64;
    let mut v50417: u64 = v50416.wrapping_add((*s).v84);
    let mut v50418: u64 = profile_read((*s).ctx, v50417, 8 as u64);
    let mut v50419: u8 = ((v50415 as u64) << 1 as u64)
        as u8;
    let mut v50420: u8 = v50401 as u8;
    let mut v50421: u8 = (v50420 as u64
        ^ 131 as u64 as u64) as u8;
    let mut v50422: u8 = (v50419 as u64
        & 20 as u64 as u64) as u8;
    let mut v50423: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v50424: u8 = v50423 as u8;
    let mut v50425: u8 = (v50424 as u64
        & 31 as u64 as u64) as u8;
    let mut v50426: u8 = ((v50421 as u64) << v50425 as i32)
        as u8;
    let mut v50427: u8 = ((v50426 as u64) << 1 as u64)
        as u8;
    let mut v50428: u8 = (v50427 as u64
        & 100 as u64 as u64) as u8;
    let mut v50429: u64 = v50418
        .wrapping_add(18446744072017982990 as u64 as u64);
    let mut v50430: u64 = profile_read((*s).ctx, v50429, 4 as u64);
    let mut v50431: u32 = v50430 as u32;
    let mut v50432: u32 = (v50431 as u64
        ^ 2885863517 as u64 as u64) as u32;
    let mut v50433: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v50434: u32 = v50433 as u32;
    let mut v50435: u32 = (v50432 as u64 & v50434 as u64) as u32;
    let mut v50436: u32 = ((v50435 as u64) << 1 as u64)
        as u32;
    let mut v50437: u32 = (v50436 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v50438: u32 = (v50435 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v50439: u32 = (v50438 as u64).wrapping_sub(v50437 as u64)
        as u32;
    let mut v50440: u8 = (v50415 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v50441: u8 = (v50440 as u64).wrapping_sub(v50422 as u64)
        as u8;
    let mut v50442: u8 = (v50426 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v50443: u8 = (v50442 as u64).wrapping_sub(v50428 as u64)
        as u8;
    let mut v50444: u32 = (v50439 as u64 >> 1 as u64)
        as u32;
    let mut v50445: u8 = (v50443 as u64 ^ v50441 as u64) as u8;
    let mut v50446: u8 = (v50445 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v50447: u8 = (v50446 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v50448: u32 = v50447 as u32;
    let mut v50449: u64 = v50447 as u64;
    let mut v50450: u32 = (v50448 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v50451: u32 = ((v50448 as u64) << 1 as u64)
        as u32;
    let mut v50452: u32 = (v50451 as u64
        & 500 as u64 as u64) as u32;
    let mut v50453: u32 = (v50450 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v50454: u32 = (v50453 as u64).wrapping_add(v50452 as u64)
        as u32;
    let mut v50455: u64 = v50454 as u64;
    let mut v50456: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50457: u32 = (v50444 as u64 ^ v50431 as u64) as u32;
    let mut v50458: u32 = (v50457 as u64
        ^ 2724496949 as u64 as u64) as u32;
    let mut v50459: u64 = v50449 << 2 as u64;
    let mut v50460: u64 = v50459.wrapping_add(v50456);
    profile_write((*s).ctx, v50460, 4 as u64, v50455);
    let mut v50462: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v50463: u32 = v50462 as u32;
    let mut v50464: u32 = (v50458 as u64 & v50463 as u64) as u32;
    let mut v50465: u32 = ((v50464 as u64) << 1 as u64)
        as u32;
    let mut v50466: u32 = (v50465 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v50467: u32 = (v50464 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v50468: u32 = (v50467 as u64).wrapping_sub(v50466 as u64)
        as u32;
    let mut v50469: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v50470: u32 = v50469 as u32;
    let mut v50471: u32 = (v50458 as u64 & v50470 as u64) as u32;
    let mut v50472: u32 = ((v50471 as u64) << 1 as u64)
        as u32;
    let mut v50473: u32 = (v50472 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v50474: u32 = (v50471 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v50475: u32 = (v50474 as u64).wrapping_sub(v50473 as u64)
        as u32;
    let mut v50476: u32 = (v50468 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v50477: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v50478: u32 = v50477 as u32;
    let mut v50479: u32 = (v50478 as u64
        & 31 as u64 as u64) as u32;
    let mut v50480: u32 = ((v50476 as u64) << v50479) as u32;
    let mut v50481: u32 = ((v50480 as u64) << 1 as u64)
        as u32;
    let mut v50482: u32 = (v50481 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v50483: u32 = (v50475 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v50484: u32 = (v50480 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v50485: u32 = (v50484 as u64).wrapping_sub(v50482 as u64)
        as u32;
    let mut v50486: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v50487: u32 = v50486 as u32;
    let mut v50488: u32 = (v50487 as u64
        & 31 as u64 as u64) as u32;
    let mut v50489: u32 = (v50483 as u64 >> v50488) as u32;
    let mut v50490: u32 = ((v50489 as u64) << 1 as u64)
        as u32;
    let mut v50491: u32 = (v50490 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v50492: u32 = (v50489 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v50493: u32 = (v50492 as u64).wrapping_sub(v50491 as u64)
        as u32;
    let mut v50494: u32 = (v50493 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v50495: u32 = (v50485 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v50496: u32 = (v50495 as u64 | v50494 as u64) as u32;
    let mut v50497: u32 = ((v50496 as u64) << 1 as u64)
        as u32;
    let mut v50498: u32 = (v50497 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v50499: u32 = (v50496 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v50500: u32 = (v50499 as u64).wrapping_sub(v50498 as u64)
        as u32;
    let mut v50501: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v50502: u64 = v50501 ^ (*s).v14059;
    let mut v50503: u32 = v50502 as u32;
    let mut v50504: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50505: u64 = v50459.wrapping_add(v50504);
    let mut v50506: u64 = profile_read((*s).ctx, v50505, 1 as u64);
    let mut v50507: u32 = (v50500 as u64 ^ v50503 as u64) as u32;
    let mut v50508: u32 = (v50507 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v50509: u64 = v50508 as u64;
    let mut v50510: u64 = v50506 << 2 as u64;
    let mut v50511: u64 = v50510 & 1020 as u64 as u64;
    let mut v50512: u64 = v50511.wrapping_add(v50504);
    profile_write((*s).ctx, v50512, 4 as u64, v50509);
    let mut v50514: u64 = (*s)
        .v14058
        .wrapping_add(160 as u64 as u64);
    let mut v50515: u64 = profile_read((*s).ctx, v50514, 4 as u64);
    let mut v50516: u64 = v50515 ^ (*s).v14157;
    let mut v50517: u32 = v50516 as u32;
    let mut v50518: u32 = (v50517 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v50519: u64 = v50518 as u64;
    let mut v50520: u64 = v50379
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v50520);
    let mut v50522: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v50523: u32 = (v50385 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v50524: u64 = v50459.wrapping_add(v50522);
    profile_write((*s).ctx, v50524, 4 as u64, v50519);
    let mut v50526: u64 = v50523 as i32 as u64;
    let mut v50527: u64 = v50526 << 2 as u64;
    let mut v50528: u64 = v50527.wrapping_add((*s).v61);
    let mut v50529: u64 = profile_read((*s).ctx, v50528, 4 as u64);
    let mut v50530: u64 = v50529
        & 4294967295 as u64 as u64;
    let mut v50531: u8 = ((v50530 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v50531 != 0 {
        return 259 as u32
    } else {
        (*s).v68 = 210618 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_259(mut s: *mut forward_state) -> u32 {
    let mut v50533: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v50534: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v50535: u32 = v50534 as u32;
    let mut v50536: u32 = (v50535 as u64
        & 239 as u64 as u64) as u32;
    let mut v50537: u32 = ((v50535 as u64) << 1 as u64)
        as u32;
    let mut v50538: u32 = (v50537 as u64
        & 26 as u64 as u64) as u32;
    let mut v50539: u32 = v50533 as u32;
    let mut v50540: u32 = (v50539 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v50541: u32 = (v50536 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v50542: u32 = (v50541 as u64).wrapping_sub(v50538 as u64)
        as u32;
    let mut v50543: u64 = v50540 as i32 as u64;
    let mut v50544: u32 = (v50542 as u64 >> 1 as u64)
        as u32;
    let mut v50545: u32 = (v50544 as u64
        & 127 as u64 as u64) as u32;
    let mut v50546: u32 = (v50545 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v50547: u32 = ((v50546 as u64) << 1 as u64)
        as u32;
    let mut v50548: u32 = (v50547 as u64
        & 96 as u64 as u64) as u32;
    let mut v50549: u32 = (v50546 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v50550: u32 = (v50549 as u64).wrapping_sub(v50548 as u64)
        as u32;
    let mut v50551: u32 = (v50550 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v50552: u32 = ((v50551 as u64) << 1 as u64)
        as u32;
    let mut v50553: u32 = (v50552 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v50554: u32 = (v50551 as u64).wrapping_sub(v50553 as u64)
        as u32;
    let mut v50555: u32 = (v50554 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v50556: u32 = (v50555 as u64
        ^ 428247170 as u64 as u64) as u32;
    let mut v50557: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v50558: u32 = v50557 as u32;
    let mut v50559: u32 = (v50556 as u64 & v50558 as u64) as u32;
    let mut v50560: u32 = ((v50559 as u64) << 1 as u64)
        as u32;
    let mut v50561: u32 = (v50560 as u64
        & 206 as u64 as u64) as u32;
    let mut v50562: u32 = (v50559 as u64).wrapping_sub(v50561 as u64)
        as u32;
    let mut v50563: u8 = v50562 as u8;
    let mut v50564: u8 = (v50563 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v50565: u8 = (v50564 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v50566: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v50567: u8 = v50566 as u8;
    let mut v50568: u8 = (v50567 as u64
        & 31 as u64 as u64) as u8;
    let mut v50569: u8 = (v50565 as u64 >> v50568 as i32)
        as u8;
    let mut v50570: u64 = v50543 << 3 as u64;
    let mut v50571: u64 = v50570.wrapping_add((*s).v84);
    let mut v50572: u64 = profile_read((*s).ctx, v50571, 8 as u64);
    let mut v50573: u8 = ((v50569 as u64) << 1 as u64)
        as u8;
    let mut v50574: u8 = v50555 as u8;
    let mut v50575: u8 = (v50574 as u64
        ^ 130 as u64 as u64) as u8;
    let mut v50576: u8 = (v50573 as u64
        & 20 as u64 as u64) as u8;
    let mut v50577: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v50578: u8 = v50577 as u8;
    let mut v50579: u8 = (v50578 as u64
        & 31 as u64 as u64) as u8;
    let mut v50580: u8 = ((v50575 as u64) << v50579 as i32)
        as u8;
    let mut v50581: u8 = ((v50580 as u64) << 1 as u64)
        as u8;
    let mut v50582: u8 = (v50581 as u64
        & 100 as u64 as u64) as u8;
    let mut v50583: u64 = v50572
        .wrapping_add(18446744072017982986 as u64 as u64);
    let mut v50584: u64 = profile_read((*s).ctx, v50583, 4 as u64);
    let mut v50585: u32 = v50584 as u32;
    let mut v50586: u32 = (v50585 as u64
        ^ 2885863516 as u64 as u64) as u32;
    let mut v50587: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v50588: u32 = v50587 as u32;
    let mut v50589: u32 = (v50586 as u64 & v50588 as u64) as u32;
    let mut v50590: u32 = ((v50589 as u64) << 1 as u64)
        as u32;
    let mut v50591: u32 = (v50590 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v50592: u32 = (v50589 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v50593: u32 = (v50592 as u64).wrapping_sub(v50591 as u64)
        as u32;
    let mut v50594: u8 = (v50569 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v50595: u8 = (v50594 as u64).wrapping_sub(v50576 as u64)
        as u8;
    let mut v50596: u8 = (v50580 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v50597: u8 = (v50596 as u64).wrapping_sub(v50582 as u64)
        as u8;
    let mut v50598: u32 = (v50593 as u64 >> 1 as u64)
        as u32;
    let mut v50599: u8 = (v50597 as u64 ^ v50595 as u64) as u8;
    let mut v50600: u8 = (v50599 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v50601: u8 = (v50600 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v50602: u32 = v50601 as u32;
    let mut v50603: u64 = v50601 as u64;
    let mut v50604: u32 = (v50602 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v50605: u32 = ((v50602 as u64) << 1 as u64)
        as u32;
    let mut v50606: u32 = (v50605 as u64
        & 500 as u64 as u64) as u32;
    let mut v50607: u32 = (v50604 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v50608: u32 = (v50607 as u64).wrapping_add(v50606 as u64)
        as u32;
    let mut v50609: u64 = v50608 as u64;
    let mut v50610: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50611: u32 = (v50598 as u64 ^ v50585 as u64) as u32;
    let mut v50612: u32 = (v50611 as u64
        ^ 2724496948 as u64 as u64) as u32;
    let mut v50613: u64 = v50603 << 2 as u64;
    let mut v50614: u64 = v50613.wrapping_add(v50610);
    profile_write((*s).ctx, v50614, 4 as u64, v50609);
    let mut v50616: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v50617: u32 = v50616 as u32;
    let mut v50618: u32 = (v50612 as u64 & v50617 as u64) as u32;
    let mut v50619: u32 = ((v50618 as u64) << 1 as u64)
        as u32;
    let mut v50620: u32 = (v50619 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v50621: u32 = (v50618 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v50622: u32 = (v50621 as u64).wrapping_sub(v50620 as u64)
        as u32;
    let mut v50623: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v50624: u32 = v50623 as u32;
    let mut v50625: u32 = (v50612 as u64 & v50624 as u64) as u32;
    let mut v50626: u32 = ((v50625 as u64) << 1 as u64)
        as u32;
    let mut v50627: u32 = (v50626 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v50628: u32 = (v50625 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v50629: u32 = (v50628 as u64).wrapping_sub(v50627 as u64)
        as u32;
    let mut v50630: u32 = (v50622 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v50631: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v50632: u32 = v50631 as u32;
    let mut v50633: u32 = (v50632 as u64
        & 31 as u64 as u64) as u32;
    let mut v50634: u32 = ((v50630 as u64) << v50633) as u32;
    let mut v50635: u32 = ((v50634 as u64) << 1 as u64)
        as u32;
    let mut v50636: u32 = (v50635 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v50637: u32 = (v50629 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v50638: u32 = (v50634 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v50639: u32 = (v50638 as u64).wrapping_sub(v50636 as u64)
        as u32;
    let mut v50640: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v50641: u32 = v50640 as u32;
    let mut v50642: u32 = (v50641 as u64
        & 31 as u64 as u64) as u32;
    let mut v50643: u32 = (v50637 as u64 >> v50642) as u32;
    let mut v50644: u32 = ((v50643 as u64) << 1 as u64)
        as u32;
    let mut v50645: u32 = (v50644 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v50646: u32 = (v50643 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v50647: u32 = (v50646 as u64).wrapping_sub(v50645 as u64)
        as u32;
    let mut v50648: u32 = (v50647 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v50649: u32 = (v50639 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v50650: u32 = (v50649 as u64 | v50648 as u64) as u32;
    let mut v50651: u32 = ((v50650 as u64) << 1 as u64)
        as u32;
    let mut v50652: u32 = (v50651 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v50653: u32 = (v50650 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v50654: u32 = (v50653 as u64).wrapping_sub(v50652 as u64)
        as u32;
    let mut v50655: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v50656: u64 = v50655 ^ (*s).v14059;
    let mut v50657: u32 = v50656 as u32;
    let mut v50658: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50659: u64 = v50613.wrapping_add(v50658);
    let mut v50660: u64 = profile_read((*s).ctx, v50659, 1 as u64);
    let mut v50661: u32 = (v50654 as u64 ^ v50657 as u64) as u32;
    let mut v50662: u32 = (v50661 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v50663: u64 = v50662 as u64;
    let mut v50664: u64 = v50660 << 2 as u64;
    let mut v50665: u64 = v50664 & 1020 as u64 as u64;
    let mut v50666: u64 = v50665.wrapping_add(v50658);
    profile_write((*s).ctx, v50666, 4 as u64, v50663);
    let mut v50668: u64 = (*s)
        .v14058
        .wrapping_add(164 as u64 as u64);
    let mut v50669: u64 = profile_read((*s).ctx, v50668, 4 as u64);
    let mut v50670: u64 = v50669 ^ (*s).v14157;
    let mut v50671: u32 = v50670 as u32;
    let mut v50672: u32 = (v50671 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v50673: u64 = v50672 as u64;
    let mut v50674: u64 = v50533
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v50674);
    let mut v50676: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v50677: u32 = (v50539 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v50678: u64 = v50613.wrapping_add(v50676);
    profile_write((*s).ctx, v50678, 4 as u64, v50673);
    let mut v50680: u64 = v50677 as i32 as u64;
    let mut v50681: u64 = v50680 << 2 as u64;
    let mut v50682: u64 = v50681.wrapping_add((*s).v61);
    let mut v50683: u64 = profile_read((*s).ctx, v50682, 4 as u64);
    let mut v50684: u64 = v50683
        & 4294967295 as u64 as u64;
    let mut v50685: u8 = ((v50684 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v50685 != 0 {
        return 260 as u32
    } else {
        (*s).v68 = 210770 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_260(mut s: *mut forward_state) -> u32 {
    let mut v50687: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v50688: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v50689: u32 = v50688 as u32;
    let mut v50690: u32 = v50687 as u32;
    let mut v50691: u32 = (v50690 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v50692: u64 = v50691 as i32 as u64;
    let mut v50693: u32 = (v50689 as u64 >> 1 as u64)
        as u32;
    let mut v50694: u32 = (v50693 as u64
        & 120 as u64 as u64) as u32;
    let mut v50695: u32 = (v50694 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v50696: u32 = ((v50695 as u64) << 1 as u64)
        as u32;
    let mut v50697: u32 = (v50696 as u64
        & 96 as u64 as u64) as u32;
    let mut v50698: u32 = (v50695 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v50699: u32 = (v50698 as u64).wrapping_sub(v50697 as u64)
        as u32;
    let mut v50700: u32 = (v50699 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v50701: u32 = ((v50700 as u64) << 1 as u64)
        as u32;
    let mut v50702: u32 = (v50701 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v50703: u32 = (v50700 as u64).wrapping_sub(v50702 as u64)
        as u32;
    let mut v50704: u32 = (v50703 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v50705: u32 = (v50704 as u64
        ^ 428247197 as u64 as u64) as u32;
    let mut v50706: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v50707: u32 = v50706 as u32;
    let mut v50708: u32 = (v50705 as u64 & v50707 as u64) as u32;
    let mut v50709: u32 = ((v50708 as u64) << 1 as u64)
        as u32;
    let mut v50710: u32 = (v50709 as u64
        & 206 as u64 as u64) as u32;
    let mut v50711: u32 = (v50708 as u64).wrapping_sub(v50710 as u64)
        as u32;
    let mut v50712: u8 = v50711 as u8;
    let mut v50713: u8 = (v50712 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v50714: u8 = (v50713 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v50715: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v50716: u8 = v50715 as u8;
    let mut v50717: u8 = (v50716 as u64
        & 31 as u64 as u64) as u8;
    let mut v50718: u8 = (v50714 as u64 >> v50717 as i32)
        as u8;
    let mut v50719: u64 = v50692 << 3 as u64;
    let mut v50720: u64 = v50719.wrapping_add((*s).v84);
    let mut v50721: u64 = profile_read((*s).ctx, v50720, 8 as u64);
    let mut v50722: u8 = ((v50718 as u64) << 1 as u64)
        as u8;
    let mut v50723: u8 = v50704 as u8;
    let mut v50724: u8 = (v50723 as u64
        ^ 157 as u64 as u64) as u8;
    let mut v50725: u8 = (v50722 as u64
        & 20 as u64 as u64) as u8;
    let mut v50726: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v50727: u8 = v50726 as u8;
    let mut v50728: u8 = (v50727 as u64
        & 31 as u64 as u64) as u8;
    let mut v50729: u8 = ((v50724 as u64) << v50728 as i32)
        as u8;
    let mut v50730: u8 = ((v50729 as u64) << 1 as u64)
        as u8;
    let mut v50731: u8 = (v50730 as u64
        & 100 as u64 as u64) as u8;
    let mut v50732: u64 = v50721
        .wrapping_add(18446744072017983110 as u64 as u64);
    let mut v50733: u64 = profile_read((*s).ctx, v50732, 4 as u64);
    let mut v50734: u32 = v50733 as u32;
    let mut v50735: u32 = (v50734 as u64
        ^ 2885863491 as u64 as u64) as u32;
    let mut v50736: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v50737: u32 = v50736 as u32;
    let mut v50738: u32 = (v50735 as u64 & v50737 as u64) as u32;
    let mut v50739: u32 = ((v50738 as u64) << 1 as u64)
        as u32;
    let mut v50740: u32 = (v50739 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v50741: u32 = (v50738 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v50742: u32 = (v50741 as u64).wrapping_sub(v50740 as u64)
        as u32;
    let mut v50743: u8 = (v50718 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v50744: u8 = (v50743 as u64).wrapping_sub(v50725 as u64)
        as u8;
    let mut v50745: u8 = (v50729 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v50746: u8 = (v50745 as u64).wrapping_sub(v50731 as u64)
        as u8;
    let mut v50747: u32 = (v50742 as u64 >> 1 as u64)
        as u32;
    let mut v50748: u8 = (v50746 as u64 ^ v50744 as u64) as u8;
    let mut v50749: u8 = (v50748 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v50750: u8 = (v50749 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v50751: u32 = v50750 as u32;
    let mut v50752: u64 = v50750 as u64;
    let mut v50753: u32 = (v50751 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v50754: u32 = ((v50751 as u64) << 1 as u64)
        as u32;
    let mut v50755: u32 = (v50754 as u64
        & 500 as u64 as u64) as u32;
    let mut v50756: u32 = (v50753 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v50757: u32 = (v50756 as u64).wrapping_add(v50755 as u64)
        as u32;
    let mut v50758: u64 = v50757 as u64;
    let mut v50759: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50760: u32 = (v50747 as u64 ^ v50734 as u64) as u32;
    let mut v50761: u32 = (v50760 as u64
        ^ 2724496939 as u64 as u64) as u32;
    let mut v50762: u64 = v50752 << 2 as u64;
    let mut v50763: u64 = v50762.wrapping_add(v50759);
    profile_write((*s).ctx, v50763, 4 as u64, v50758);
    let mut v50765: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v50766: u32 = v50765 as u32;
    let mut v50767: u32 = (v50761 as u64 & v50766 as u64) as u32;
    let mut v50768: u32 = ((v50767 as u64) << 1 as u64)
        as u32;
    let mut v50769: u32 = (v50768 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v50770: u32 = (v50767 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v50771: u32 = (v50770 as u64).wrapping_sub(v50769 as u64)
        as u32;
    let mut v50772: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v50773: u32 = v50772 as u32;
    let mut v50774: u32 = (v50761 as u64 & v50773 as u64) as u32;
    let mut v50775: u32 = ((v50774 as u64) << 1 as u64)
        as u32;
    let mut v50776: u32 = (v50775 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v50777: u32 = (v50774 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v50778: u32 = (v50777 as u64).wrapping_sub(v50776 as u64)
        as u32;
    let mut v50779: u32 = (v50771 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v50780: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v50781: u32 = v50780 as u32;
    let mut v50782: u32 = (v50781 as u64
        & 31 as u64 as u64) as u32;
    let mut v50783: u32 = ((v50779 as u64) << v50782) as u32;
    let mut v50784: u32 = ((v50783 as u64) << 1 as u64)
        as u32;
    let mut v50785: u32 = (v50784 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v50786: u32 = (v50778 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v50787: u32 = (v50783 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v50788: u32 = (v50787 as u64).wrapping_sub(v50785 as u64)
        as u32;
    let mut v50789: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v50790: u32 = v50789 as u32;
    let mut v50791: u32 = (v50790 as u64
        & 31 as u64 as u64) as u32;
    let mut v50792: u32 = (v50786 as u64 >> v50791) as u32;
    let mut v50793: u32 = ((v50792 as u64) << 1 as u64)
        as u32;
    let mut v50794: u32 = (v50793 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v50795: u32 = (v50792 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v50796: u32 = (v50795 as u64).wrapping_sub(v50794 as u64)
        as u32;
    let mut v50797: u32 = (v50796 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v50798: u32 = (v50788 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v50799: u32 = (v50798 as u64 | v50797 as u64) as u32;
    let mut v50800: u32 = ((v50799 as u64) << 1 as u64)
        as u32;
    let mut v50801: u32 = (v50800 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v50802: u32 = (v50799 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v50803: u32 = (v50802 as u64).wrapping_sub(v50801 as u64)
        as u32;
    let mut v50804: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v50805: u64 = v50804 ^ (*s).v14059;
    let mut v50806: u32 = v50805 as u32;
    let mut v50807: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50808: u64 = v50762.wrapping_add(v50807);
    let mut v50809: u64 = profile_read((*s).ctx, v50808, 1 as u64);
    let mut v50810: u32 = (v50803 as u64 ^ v50806 as u64) as u32;
    let mut v50811: u32 = (v50810 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v50812: u64 = v50811 as u64;
    let mut v50813: u64 = v50809 << 2 as u64;
    let mut v50814: u64 = v50813 & 1020 as u64 as u64;
    let mut v50815: u64 = v50814.wrapping_add(v50807);
    profile_write((*s).ctx, v50815, 4 as u64, v50812);
    let mut v50817: u64 = (*s)
        .v14058
        .wrapping_add(216 as u64 as u64);
    let mut v50818: u64 = profile_read((*s).ctx, v50817, 4 as u64);
    let mut v50819: u64 = v50818 ^ (*s).v14157;
    let mut v50820: u32 = v50819 as u32;
    let mut v50821: u32 = (v50820 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v50822: u64 = v50821 as u64;
    let mut v50823: u64 = v50687
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v50823);
    let mut v50825: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v50826: u32 = (v50690 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v50827: u64 = v50762.wrapping_add(v50825);
    profile_write((*s).ctx, v50827, 4 as u64, v50822);
    let mut v50829: u64 = v50826 as i32 as u64;
    let mut v50830: u64 = v50829 << 2 as u64;
    let mut v50831: u64 = v50830.wrapping_add((*s).v61);
    let mut v50832: u64 = profile_read((*s).ctx, v50831, 4 as u64);
    let mut v50833: u64 = v50832
        & 4294967295 as u64 as u64;
    let mut v50834: u8 = ((v50833 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v50834 != 0 {
        return 261 as u32
    } else {
        (*s).v68 = 210922 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_261(mut s: *mut forward_state) -> u32 {
    let mut v50836: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v50837: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v50838: u32 = v50837 as u32;
    let mut v50839: u32 = (v50838 as u64
        & 241 as u64 as u64) as u32;
    let mut v50840: u32 = ((v50838 as u64) << 1 as u64)
        as u32;
    let mut v50841: u32 = (v50840 as u64
        & 2 as u64 as u64) as u32;
    let mut v50842: u32 = v50836 as u32;
    let mut v50843: u32 = (v50842 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v50844: u32 = (v50839 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v50845: u32 = (v50844 as u64).wrapping_sub(v50841 as u64)
        as u32;
    let mut v50846: u64 = v50843 as i32 as u64;
    let mut v50847: u32 = (v50845 as u64 >> 1 as u64)
        as u32;
    let mut v50848: u32 = (v50847 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v50849: u32 = ((v50848 as u64) << 1 as u64)
        as u32;
    let mut v50850: u32 = (v50849 as u64
        & 96 as u64 as u64) as u32;
    let mut v50851: u32 = (v50848 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v50852: u32 = (v50851 as u64).wrapping_sub(v50850 as u64)
        as u32;
    let mut v50853: u32 = (v50852 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v50854: u32 = ((v50853 as u64) << 1 as u64)
        as u32;
    let mut v50855: u32 = (v50854 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v50856: u32 = (v50853 as u64).wrapping_sub(v50855 as u64)
        as u32;
    let mut v50857: u32 = (v50856 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v50858: u32 = (v50857 as u64
        ^ 428247196 as u64 as u64) as u32;
    let mut v50859: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v50860: u32 = v50859 as u32;
    let mut v50861: u32 = (v50858 as u64 & v50860 as u64) as u32;
    let mut v50862: u32 = ((v50861 as u64) << 1 as u64)
        as u32;
    let mut v50863: u32 = (v50862 as u64
        & 206 as u64 as u64) as u32;
    let mut v50864: u32 = (v50861 as u64).wrapping_sub(v50863 as u64)
        as u32;
    let mut v50865: u8 = v50864 as u8;
    let mut v50866: u8 = (v50865 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v50867: u8 = (v50866 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v50868: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v50869: u8 = v50868 as u8;
    let mut v50870: u8 = (v50869 as u64
        & 31 as u64 as u64) as u8;
    let mut v50871: u8 = (v50867 as u64 >> v50870 as i32)
        as u8;
    let mut v50872: u64 = v50846 << 3 as u64;
    let mut v50873: u64 = v50872.wrapping_add((*s).v84);
    let mut v50874: u64 = profile_read((*s).ctx, v50873, 8 as u64);
    let mut v50875: u8 = ((v50871 as u64) << 1 as u64)
        as u8;
    let mut v50876: u8 = v50857 as u8;
    let mut v50877: u8 = (v50876 as u64
        ^ 156 as u64 as u64) as u8;
    let mut v50878: u8 = (v50875 as u64
        & 20 as u64 as u64) as u8;
    let mut v50879: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v50880: u8 = v50879 as u8;
    let mut v50881: u8 = (v50880 as u64
        & 31 as u64 as u64) as u8;
    let mut v50882: u8 = ((v50877 as u64) << v50881 as i32)
        as u8;
    let mut v50883: u8 = ((v50882 as u64) << 1 as u64)
        as u8;
    let mut v50884: u8 = (v50883 as u64
        & 100 as u64 as u64) as u8;
    let mut v50885: u64 = v50874
        .wrapping_add(18446744072017983106 as u64 as u64);
    let mut v50886: u64 = profile_read((*s).ctx, v50885, 4 as u64);
    let mut v50887: u32 = v50886 as u32;
    let mut v50888: u32 = (v50887 as u64
        ^ 2885863490 as u64 as u64) as u32;
    let mut v50889: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v50890: u32 = v50889 as u32;
    let mut v50891: u32 = (v50888 as u64 & v50890 as u64) as u32;
    let mut v50892: u32 = ((v50891 as u64) << 1 as u64)
        as u32;
    let mut v50893: u32 = (v50892 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v50894: u32 = (v50891 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v50895: u32 = (v50894 as u64).wrapping_sub(v50893 as u64)
        as u32;
    let mut v50896: u8 = (v50871 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v50897: u8 = (v50896 as u64).wrapping_sub(v50878 as u64)
        as u8;
    let mut v50898: u8 = (v50882 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v50899: u8 = (v50898 as u64).wrapping_sub(v50884 as u64)
        as u8;
    let mut v50900: u32 = (v50895 as u64 >> 1 as u64)
        as u32;
    let mut v50901: u8 = (v50899 as u64 ^ v50897 as u64) as u8;
    let mut v50902: u8 = (v50901 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v50903: u8 = (v50902 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v50904: u32 = v50903 as u32;
    let mut v50905: u64 = v50903 as u64;
    let mut v50906: u32 = (v50904 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v50907: u32 = ((v50904 as u64) << 1 as u64)
        as u32;
    let mut v50908: u32 = (v50907 as u64
        & 500 as u64 as u64) as u32;
    let mut v50909: u32 = (v50906 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v50910: u32 = (v50909 as u64).wrapping_add(v50908 as u64)
        as u32;
    let mut v50911: u64 = v50910 as u64;
    let mut v50912: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50913: u32 = (v50900 as u64 ^ v50887 as u64) as u32;
    let mut v50914: u32 = (v50913 as u64
        ^ 2724496938 as u64 as u64) as u32;
    let mut v50915: u64 = v50905 << 2 as u64;
    let mut v50916: u64 = v50915.wrapping_add(v50912);
    profile_write((*s).ctx, v50916, 4 as u64, v50911);
    let mut v50918: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v50919: u32 = v50918 as u32;
    let mut v50920: u32 = (v50914 as u64 & v50919 as u64) as u32;
    let mut v50921: u32 = ((v50920 as u64) << 1 as u64)
        as u32;
    let mut v50922: u32 = (v50921 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v50923: u32 = (v50920 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v50924: u32 = (v50923 as u64).wrapping_sub(v50922 as u64)
        as u32;
    let mut v50925: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v50926: u32 = v50925 as u32;
    let mut v50927: u32 = (v50914 as u64 & v50926 as u64) as u32;
    let mut v50928: u32 = ((v50927 as u64) << 1 as u64)
        as u32;
    let mut v50929: u32 = (v50928 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v50930: u32 = (v50927 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v50931: u32 = (v50930 as u64).wrapping_sub(v50929 as u64)
        as u32;
    let mut v50932: u32 = (v50924 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v50933: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v50934: u32 = v50933 as u32;
    let mut v50935: u32 = (v50934 as u64
        & 31 as u64 as u64) as u32;
    let mut v50936: u32 = ((v50932 as u64) << v50935) as u32;
    let mut v50937: u32 = ((v50936 as u64) << 1 as u64)
        as u32;
    let mut v50938: u32 = (v50937 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v50939: u32 = (v50931 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v50940: u32 = (v50936 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v50941: u32 = (v50940 as u64).wrapping_sub(v50938 as u64)
        as u32;
    let mut v50942: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v50943: u32 = v50942 as u32;
    let mut v50944: u32 = (v50943 as u64
        & 31 as u64 as u64) as u32;
    let mut v50945: u32 = (v50939 as u64 >> v50944) as u32;
    let mut v50946: u32 = ((v50945 as u64) << 1 as u64)
        as u32;
    let mut v50947: u32 = (v50946 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v50948: u32 = (v50945 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v50949: u32 = (v50948 as u64).wrapping_sub(v50947 as u64)
        as u32;
    let mut v50950: u32 = (v50949 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v50951: u32 = (v50941 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v50952: u32 = (v50951 as u64 | v50950 as u64) as u32;
    let mut v50953: u32 = ((v50952 as u64) << 1 as u64)
        as u32;
    let mut v50954: u32 = (v50953 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v50955: u32 = (v50952 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v50956: u32 = (v50955 as u64).wrapping_sub(v50954 as u64)
        as u32;
    let mut v50957: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v50958: u64 = v50957 ^ (*s).v14059;
    let mut v50959: u32 = v50958 as u32;
    let mut v50960: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v50961: u64 = v50915.wrapping_add(v50960);
    let mut v50962: u64 = profile_read((*s).ctx, v50961, 1 as u64);
    let mut v50963: u32 = (v50956 as u64 ^ v50959 as u64) as u32;
    let mut v50964: u32 = (v50963 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v50965: u64 = v50964 as u64;
    let mut v50966: u64 = v50962 << 2 as u64;
    let mut v50967: u64 = v50966 & 1020 as u64 as u64;
    let mut v50968: u64 = v50967.wrapping_add(v50960);
    profile_write((*s).ctx, v50968, 4 as u64, v50965);
    let mut v50970: u64 = (*s)
        .v14058
        .wrapping_add(220 as u64 as u64);
    let mut v50971: u64 = profile_read((*s).ctx, v50970, 4 as u64);
    let mut v50972: u64 = v50971 ^ (*s).v14157;
    let mut v50973: u32 = v50972 as u32;
    let mut v50974: u32 = (v50973 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v50975: u64 = v50974 as u64;
    let mut v50976: u64 = v50836
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v50976);
    let mut v50978: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v50979: u32 = (v50842 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v50980: u64 = v50915.wrapping_add(v50978);
    profile_write((*s).ctx, v50980, 4 as u64, v50975);
    let mut v50982: u64 = v50979 as i32 as u64;
    let mut v50983: u64 = v50982 << 2 as u64;
    let mut v50984: u64 = v50983.wrapping_add((*s).v61);
    let mut v50985: u64 = profile_read((*s).ctx, v50984, 4 as u64);
    let mut v50986: u64 = v50985
        & 4294967295 as u64 as u64;
    let mut v50987: u8 = ((v50986 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v50987 != 0 {
        return 262 as u32
    } else {
        (*s).v68 = 211074 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_262(mut s: *mut forward_state) -> u32 {
    let mut v50989: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v50990: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v50991: u32 = v50990 as u32;
    let mut v50992: u32 = v50989 as u32;
    let mut v50993: u32 = (v50992 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v50994: u64 = v50993 as i32 as u64;
    let mut v50995: u32 = (v50991 as u64 >> 1 as u64)
        as u32;
    let mut v50996: u32 = (v50995 as u64
        & 121 as u64 as u64) as u32;
    let mut v50997: u32 = (v50996 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v50998: u32 = ((v50997 as u64) << 1 as u64)
        as u32;
    let mut v50999: u32 = (v50998 as u64
        & 96 as u64 as u64) as u32;
    let mut v51000: u32 = (v50997 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v51001: u32 = (v51000 as u64).wrapping_sub(v50999 as u64)
        as u32;
    let mut v51002: u32 = (v51001 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v51003: u32 = ((v51002 as u64) << 1 as u64)
        as u32;
    let mut v51004: u32 = (v51003 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v51005: u32 = (v51002 as u64).wrapping_sub(v51004 as u64)
        as u32;
    let mut v51006: u32 = (v51005 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v51007: u32 = (v51006 as u64
        ^ 428247199 as u64 as u64) as u32;
    let mut v51008: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v51009: u32 = v51008 as u32;
    let mut v51010: u32 = (v51007 as u64 & v51009 as u64) as u32;
    let mut v51011: u32 = ((v51010 as u64) << 1 as u64)
        as u32;
    let mut v51012: u32 = (v51011 as u64
        & 206 as u64 as u64) as u32;
    let mut v51013: u32 = (v51010 as u64).wrapping_sub(v51012 as u64)
        as u32;
    let mut v51014: u8 = v51013 as u8;
    let mut v51015: u8 = (v51014 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v51016: u8 = (v51015 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v51017: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v51018: u8 = v51017 as u8;
    let mut v51019: u8 = (v51018 as u64
        & 31 as u64 as u64) as u8;
    let mut v51020: u8 = (v51016 as u64 >> v51019 as i32)
        as u8;
    let mut v51021: u64 = v50994 << 3 as u64;
    let mut v51022: u64 = v51021.wrapping_add((*s).v84);
    let mut v51023: u64 = profile_read((*s).ctx, v51022, 8 as u64);
    let mut v51024: u8 = ((v51020 as u64) << 1 as u64)
        as u8;
    let mut v51025: u8 = v51005 as u8;
    let mut v51026: u8 = (151 as u64 as u64)
        .wrapping_sub(v51025 as u64) as u8;
    let mut v51027: u8 = (v51026 as u64
        ^ 96 as u64 as u64) as u8;
    let mut v51028: u8 = (v51024 as u64
        & 20 as u64 as u64) as u8;
    let mut v51029: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v51030: u8 = v51029 as u8;
    let mut v51031: u8 = (v51030 as u64
        & 31 as u64 as u64) as u8;
    let mut v51032: u8 = ((v51027 as u64) << v51031 as i32)
        as u8;
    let mut v51033: u8 = ((v51032 as u64) << 1 as u64)
        as u8;
    let mut v51034: u8 = (v51033 as u64
        & 100 as u64 as u64) as u8;
    let mut v51035: u64 = v51023
        .wrapping_add(18446744072017983102 as u64 as u64);
    let mut v51036: u64 = profile_read((*s).ctx, v51035, 4 as u64);
    let mut v51037: u32 = v51036 as u32;
    let mut v51038: u32 = (v51037 as u64
        ^ 2885863489 as u64 as u64) as u32;
    let mut v51039: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v51040: u32 = v51039 as u32;
    let mut v51041: u32 = (v51038 as u64 & v51040 as u64) as u32;
    let mut v51042: u32 = ((v51041 as u64) << 1 as u64)
        as u32;
    let mut v51043: u32 = (v51042 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v51044: u32 = (v51041 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v51045: u32 = (v51044 as u64).wrapping_sub(v51043 as u64)
        as u32;
    let mut v51046: u8 = (v51020 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v51047: u8 = (v51046 as u64).wrapping_sub(v51028 as u64)
        as u8;
    let mut v51048: u8 = (v51032 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v51049: u8 = (v51048 as u64).wrapping_sub(v51034 as u64)
        as u8;
    let mut v51050: u32 = (v51045 as u64 >> 1 as u64)
        as u32;
    let mut v51051: u8 = (v51049 as u64 ^ v51047 as u64) as u8;
    let mut v51052: u8 = (v51051 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v51053: u8 = (v51052 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v51054: u32 = v51053 as u32;
    let mut v51055: u64 = v51053 as u64;
    let mut v51056: u32 = (v51054 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v51057: u32 = ((v51054 as u64) << 1 as u64)
        as u32;
    let mut v51058: u32 = (v51057 as u64
        & 500 as u64 as u64) as u32;
    let mut v51059: u32 = (v51056 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v51060: u32 = (v51059 as u64).wrapping_add(v51058 as u64)
        as u32;
    let mut v51061: u64 = v51060 as u64;
    let mut v51062: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51063: u32 = (v51050 as u64 ^ v51037 as u64) as u32;
    let mut v51064: u32 = (v51063 as u64
        ^ 2724496937 as u64 as u64) as u32;
    let mut v51065: u64 = v51055 << 2 as u64;
    let mut v51066: u64 = v51065.wrapping_add(v51062);
    profile_write((*s).ctx, v51066, 4 as u64, v51061);
    let mut v51068: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v51069: u32 = v51068 as u32;
    let mut v51070: u32 = (v51064 as u64 & v51069 as u64) as u32;
    let mut v51071: u32 = ((v51070 as u64) << 1 as u64)
        as u32;
    let mut v51072: u32 = (v51071 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v51073: u32 = (v51070 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v51074: u32 = (v51073 as u64).wrapping_sub(v51072 as u64)
        as u32;
    let mut v51075: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v51076: u32 = v51075 as u32;
    let mut v51077: u32 = (v51064 as u64 & v51076 as u64) as u32;
    let mut v51078: u32 = ((v51077 as u64) << 1 as u64)
        as u32;
    let mut v51079: u32 = (v51078 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v51080: u32 = (v51077 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v51081: u32 = (v51080 as u64).wrapping_sub(v51079 as u64)
        as u32;
    let mut v51082: u32 = (v51074 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v51083: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v51084: u32 = v51083 as u32;
    let mut v51085: u32 = (v51084 as u64
        & 31 as u64 as u64) as u32;
    let mut v51086: u32 = ((v51082 as u64) << v51085) as u32;
    let mut v51087: u32 = ((v51086 as u64) << 1 as u64)
        as u32;
    let mut v51088: u32 = (v51087 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v51089: u32 = (v51081 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v51090: u32 = (v51086 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v51091: u32 = (v51090 as u64).wrapping_sub(v51088 as u64)
        as u32;
    let mut v51092: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v51093: u32 = v51092 as u32;
    let mut v51094: u32 = (v51093 as u64
        & 31 as u64 as u64) as u32;
    let mut v51095: u32 = (v51089 as u64 >> v51094) as u32;
    let mut v51096: u32 = ((v51095 as u64) << 1 as u64)
        as u32;
    let mut v51097: u32 = (v51096 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v51098: u32 = (v51095 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v51099: u32 = (v51098 as u64).wrapping_sub(v51097 as u64)
        as u32;
    let mut v51100: u32 = (v51099 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v51101: u32 = (v51091 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v51102: u32 = (v51101 as u64 | v51100 as u64) as u32;
    let mut v51103: u32 = ((v51102 as u64) << 1 as u64)
        as u32;
    let mut v51104: u32 = (v51103 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v51105: u32 = (v51102 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v51106: u32 = (v51105 as u64).wrapping_sub(v51104 as u64)
        as u32;
    let mut v51107: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v51108: u64 = v51107 ^ (*s).v14059;
    let mut v51109: u32 = v51108 as u32;
    let mut v51110: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51111: u64 = v51065.wrapping_add(v51110);
    let mut v51112: u64 = profile_read((*s).ctx, v51111, 1 as u64);
    let mut v51113: u32 = (v51106 as u64 ^ v51109 as u64) as u32;
    let mut v51114: u32 = (v51113 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v51115: u64 = v51114 as u64;
    let mut v51116: u64 = v51112 << 2 as u64;
    let mut v51117: u64 = v51116 & 1020 as u64 as u64;
    let mut v51118: u64 = v51117.wrapping_add(v51110);
    profile_write((*s).ctx, v51118, 4 as u64, v51115);
    let mut v51120: u64 = (*s)
        .v14058
        .wrapping_add(208 as u64 as u64);
    let mut v51121: u64 = profile_read((*s).ctx, v51120, 4 as u64);
    let mut v51122: u64 = v51121 ^ (*s).v14157;
    let mut v51123: u32 = v51122 as u32;
    let mut v51124: u32 = (v51123 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v51125: u64 = v51124 as u64;
    let mut v51126: u64 = v50989
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v51126);
    let mut v51128: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v51129: u32 = (v50992 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v51130: u64 = v51065.wrapping_add(v51128);
    profile_write((*s).ctx, v51130, 4 as u64, v51125);
    let mut v51132: u64 = v51129 as i32 as u64;
    let mut v51133: u64 = v51132 << 2 as u64;
    let mut v51134: u64 = v51133.wrapping_add((*s).v61);
    let mut v51135: u64 = profile_read((*s).ctx, v51134, 4 as u64);
    let mut v51136: u64 = v51135
        & 4294967295 as u64 as u64;
    let mut v51137: u8 = ((v51136 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v51137 != 0 {
        return 263 as u32
    } else {
        (*s).v68 = 211226 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_263(mut s: *mut forward_state) -> u32 {
    let mut v51139: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v51140: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v51141: u32 = v51140 as u32;
    let mut v51142: u32 = (v51141 as u64
        & 243 as u64 as u64) as u32;
    let mut v51143: u32 = ((v51141 as u64) << 1 as u64)
        as u32;
    let mut v51144: u32 = (v51143 as u64
        & 2 as u64 as u64) as u32;
    let mut v51145: u32 = v51139 as u32;
    let mut v51146: u32 = (v51145 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v51147: u32 = (v51142 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v51148: u32 = (v51147 as u64).wrapping_sub(v51144 as u64)
        as u32;
    let mut v51149: u64 = v51146 as i32 as u64;
    let mut v51150: u32 = (v51148 as u64 >> 1 as u64)
        as u32;
    let mut v51151: u32 = (v51150 as u64
        & 127 as u64 as u64) as u32;
    let mut v51152: u32 = (v51151 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v51153: u32 = ((v51152 as u64) << 1 as u64)
        as u32;
    let mut v51154: u32 = (v51153 as u64
        & 96 as u64 as u64) as u32;
    let mut v51155: u32 = (v51152 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v51156: u32 = (v51155 as u64).wrapping_sub(v51154 as u64)
        as u32;
    let mut v51157: u32 = (v51156 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v51158: u32 = ((v51157 as u64) << 1 as u64)
        as u32;
    let mut v51159: u32 = (v51158 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v51160: u32 = (v51157 as u64).wrapping_sub(v51159 as u64)
        as u32;
    let mut v51161: u32 = (v51160 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v51162: u32 = (v51161 as u64
        ^ 428247198 as u64 as u64) as u32;
    let mut v51163: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v51164: u32 = v51163 as u32;
    let mut v51165: u32 = (v51162 as u64 & v51164 as u64) as u32;
    let mut v51166: u32 = ((v51165 as u64) << 1 as u64)
        as u32;
    let mut v51167: u32 = (v51166 as u64
        & 206 as u64 as u64) as u32;
    let mut v51168: u32 = (v51165 as u64).wrapping_sub(v51167 as u64)
        as u32;
    let mut v51169: u8 = v51168 as u8;
    let mut v51170: u8 = (v51169 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v51171: u8 = (v51170 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v51172: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v51173: u8 = v51172 as u8;
    let mut v51174: u8 = (v51173 as u64
        & 31 as u64 as u64) as u8;
    let mut v51175: u8 = (v51171 as u64 >> v51174 as i32)
        as u8;
    let mut v51176: u64 = v51149 << 3 as u64;
    let mut v51177: u64 = v51176.wrapping_add((*s).v84);
    let mut v51178: u64 = profile_read((*s).ctx, v51177, 8 as u64);
    let mut v51179: u8 = ((v51175 as u64) << 1 as u64)
        as u8;
    let mut v51180: u8 = v51161 as u8;
    let mut v51181: u8 = (v51180 as u64
        ^ 158 as u64 as u64) as u8;
    let mut v51182: u8 = (v51179 as u64
        & 20 as u64 as u64) as u8;
    let mut v51183: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v51184: u8 = v51183 as u8;
    let mut v51185: u8 = (v51184 as u64
        & 31 as u64 as u64) as u8;
    let mut v51186: u8 = ((v51181 as u64) << v51185 as i32)
        as u8;
    let mut v51187: u8 = ((v51186 as u64) << 1 as u64)
        as u8;
    let mut v51188: u8 = (v51187 as u64
        & 100 as u64 as u64) as u8;
    let mut v51189: u64 = v51178
        .wrapping_add(18446744072017983098 as u64 as u64);
    let mut v51190: u64 = profile_read((*s).ctx, v51189, 4 as u64);
    let mut v51191: u32 = v51190 as u32;
    let mut v51192: u32 = (v51191 as u64
        ^ 2885863488 as u64 as u64) as u32;
    let mut v51193: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v51194: u32 = v51193 as u32;
    let mut v51195: u32 = (v51192 as u64 & v51194 as u64) as u32;
    let mut v51196: u32 = ((v51195 as u64) << 1 as u64)
        as u32;
    let mut v51197: u32 = (v51196 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v51198: u32 = (v51195 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v51199: u32 = (v51198 as u64).wrapping_sub(v51197 as u64)
        as u32;
    let mut v51200: u8 = (v51175 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v51201: u8 = (v51200 as u64).wrapping_sub(v51182 as u64)
        as u8;
    let mut v51202: u8 = (v51186 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v51203: u8 = (v51202 as u64).wrapping_sub(v51188 as u64)
        as u8;
    let mut v51204: u32 = (v51199 as u64 >> 1 as u64)
        as u32;
    let mut v51205: u8 = (v51203 as u64 ^ v51201 as u64) as u8;
    let mut v51206: u8 = (v51205 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v51207: u8 = (v51206 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v51208: u32 = v51207 as u32;
    let mut v51209: u64 = v51207 as u64;
    let mut v51210: u32 = (v51208 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v51211: u32 = ((v51208 as u64) << 1 as u64)
        as u32;
    let mut v51212: u32 = (v51211 as u64
        & 500 as u64 as u64) as u32;
    let mut v51213: u32 = (v51210 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v51214: u32 = (v51213 as u64).wrapping_add(v51212 as u64)
        as u32;
    let mut v51215: u64 = v51214 as u64;
    let mut v51216: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51217: u32 = (v51204 as u64 ^ v51191 as u64) as u32;
    let mut v51218: u32 = (v51217 as u64
        ^ 2724496936 as u64 as u64) as u32;
    let mut v51219: u64 = v51209 << 2 as u64;
    let mut v51220: u64 = v51219.wrapping_add(v51216);
    profile_write((*s).ctx, v51220, 4 as u64, v51215);
    let mut v51222: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v51223: u32 = v51222 as u32;
    let mut v51224: u32 = (v51218 as u64 & v51223 as u64) as u32;
    let mut v51225: u32 = ((v51224 as u64) << 1 as u64)
        as u32;
    let mut v51226: u32 = (v51225 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v51227: u32 = (v51224 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v51228: u32 = (v51227 as u64).wrapping_sub(v51226 as u64)
        as u32;
    let mut v51229: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v51230: u32 = v51229 as u32;
    let mut v51231: u32 = (v51218 as u64 & v51230 as u64) as u32;
    let mut v51232: u32 = ((v51231 as u64) << 1 as u64)
        as u32;
    let mut v51233: u32 = (v51232 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v51234: u32 = (v51231 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v51235: u32 = (v51234 as u64).wrapping_sub(v51233 as u64)
        as u32;
    let mut v51236: u32 = (v51228 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v51237: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v51238: u32 = v51237 as u32;
    let mut v51239: u32 = (v51238 as u64
        & 31 as u64 as u64) as u32;
    let mut v51240: u32 = ((v51236 as u64) << v51239) as u32;
    let mut v51241: u32 = ((v51240 as u64) << 1 as u64)
        as u32;
    let mut v51242: u32 = (v51241 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v51243: u32 = (v51235 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v51244: u32 = (v51240 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v51245: u32 = (v51244 as u64).wrapping_sub(v51242 as u64)
        as u32;
    let mut v51246: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v51247: u32 = v51246 as u32;
    let mut v51248: u32 = (v51247 as u64
        & 31 as u64 as u64) as u32;
    let mut v51249: u32 = (v51243 as u64 >> v51248) as u32;
    let mut v51250: u32 = ((v51249 as u64) << 1 as u64)
        as u32;
    let mut v51251: u32 = (v51250 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v51252: u32 = (v51249 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v51253: u32 = (v51252 as u64).wrapping_sub(v51251 as u64)
        as u32;
    let mut v51254: u32 = (v51253 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v51255: u32 = (v51245 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v51256: u32 = (v51255 as u64 | v51254 as u64) as u32;
    let mut v51257: u32 = ((v51256 as u64) << 1 as u64)
        as u32;
    let mut v51258: u32 = (v51257 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v51259: u32 = (v51256 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v51260: u32 = (v51259 as u64).wrapping_sub(v51258 as u64)
        as u32;
    let mut v51261: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v51262: u64 = v51261 ^ (*s).v14059;
    let mut v51263: u32 = v51262 as u32;
    let mut v51264: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51265: u64 = v51219.wrapping_add(v51264);
    let mut v51266: u64 = profile_read((*s).ctx, v51265, 1 as u64);
    let mut v51267: u32 = (v51260 as u64 ^ v51263 as u64) as u32;
    let mut v51268: u32 = (v51267 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v51269: u64 = v51268 as u64;
    let mut v51270: u64 = v51266 << 2 as u64;
    let mut v51271: u64 = v51270 & 1020 as u64 as u64;
    let mut v51272: u64 = v51271.wrapping_add(v51264);
    profile_write((*s).ctx, v51272, 4 as u64, v51269);
    let mut v51274: u64 = (*s)
        .v14058
        .wrapping_add(212 as u64 as u64);
    let mut v51275: u64 = profile_read((*s).ctx, v51274, 4 as u64);
    let mut v51276: u64 = v51275 ^ (*s).v14157;
    let mut v51277: u32 = v51276 as u32;
    let mut v51278: u32 = (v51277 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v51279: u64 = v51278 as u64;
    let mut v51280: u64 = v51139
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v51280);
    let mut v51282: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v51283: u32 = (v51145 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v51284: u64 = v51219.wrapping_add(v51282);
    profile_write((*s).ctx, v51284, 4 as u64, v51279);
    let mut v51286: u64 = v51283 as i32 as u64;
    let mut v51287: u64 = v51286 << 2 as u64;
    let mut v51288: u64 = v51287.wrapping_add((*s).v61);
    let mut v51289: u64 = profile_read((*s).ctx, v51288, 4 as u64);
    let mut v51290: u64 = v51289
        & 4294967295 as u64 as u64;
    let mut v51291: u8 = ((v51290 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v51291 != 0 {
        return 264 as u32
    } else {
        (*s).v68 = 211378 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_264(mut s: *mut forward_state) -> u32 {
    let mut v51293: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v51294: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v51295: u32 = v51294 as u32;
    let mut v51296: u32 = (v51295 as u64
        & 244 as u64 as u64) as u32;
    let mut v51297: u32 = ((v51295 as u64) << 1 as u64)
        as u32;
    let mut v51298: u32 = (v51297 as u64
        & 8 as u64 as u64) as u32;
    let mut v51299: u32 = v51293 as u32;
    let mut v51300: u32 = (v51299 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v51301: u32 = (v51296 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v51302: u32 = (v51301 as u64).wrapping_sub(v51298 as u64)
        as u32;
    let mut v51303: u64 = v51300 as i32 as u64;
    let mut v51304: u32 = (v51302 as u64 >> 1 as u64)
        as u32;
    let mut v51305: u32 = (v51304 as u64
        & 126 as u64 as u64) as u32;
    let mut v51306: u32 = (v51305 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v51307: u32 = ((v51306 as u64) << 1 as u64)
        as u32;
    let mut v51308: u32 = (v51307 as u64
        & 96 as u64 as u64) as u32;
    let mut v51309: u32 = (v51306 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v51310: u32 = (v51309 as u64).wrapping_sub(v51308 as u64)
        as u32;
    let mut v51311: u32 = (v51310 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v51312: u32 = ((v51311 as u64) << 1 as u64)
        as u32;
    let mut v51313: u32 = (v51312 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v51314: u32 = (v51311 as u64).wrapping_sub(v51313 as u64)
        as u32;
    let mut v51315: u32 = (v51314 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v51316: u32 = (v51315 as u64
        ^ 428247193 as u64 as u64) as u32;
    let mut v51317: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v51318: u32 = v51317 as u32;
    let mut v51319: u32 = (v51316 as u64 & v51318 as u64) as u32;
    let mut v51320: u32 = ((v51319 as u64) << 1 as u64)
        as u32;
    let mut v51321: u32 = (v51320 as u64
        & 206 as u64 as u64) as u32;
    let mut v51322: u32 = (v51319 as u64).wrapping_sub(v51321 as u64)
        as u32;
    let mut v51323: u8 = v51322 as u8;
    let mut v51324: u8 = (v51323 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v51325: u8 = (v51324 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v51326: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v51327: u8 = v51326 as u8;
    let mut v51328: u8 = (v51327 as u64
        & 31 as u64 as u64) as u8;
    let mut v51329: u8 = (v51325 as u64 >> v51328 as i32)
        as u8;
    let mut v51330: u64 = v51303 << 3 as u64;
    let mut v51331: u64 = v51330.wrapping_add((*s).v84);
    let mut v51332: u64 = profile_read((*s).ctx, v51331, 8 as u64);
    let mut v51333: u8 = ((v51329 as u64) << 1 as u64)
        as u8;
    let mut v51334: u8 = v51315 as u8;
    let mut v51335: u8 = (v51334 as u64
        ^ 153 as u64 as u64) as u8;
    let mut v51336: u8 = (v51333 as u64
        & 20 as u64 as u64) as u8;
    let mut v51337: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v51338: u8 = v51337 as u8;
    let mut v51339: u8 = (v51338 as u64
        & 31 as u64 as u64) as u8;
    let mut v51340: u8 = ((v51335 as u64) << v51339 as i32)
        as u8;
    let mut v51341: u8 = ((v51340 as u64) << 1 as u64)
        as u8;
    let mut v51342: u8 = (v51341 as u64
        & 100 as u64 as u64) as u8;
    let mut v51343: u64 = v51332
        .wrapping_add(18446744072017983094 as u64 as u64);
    let mut v51344: u64 = profile_read((*s).ctx, v51343, 4 as u64);
    let mut v51345: u32 = v51344 as u32;
    let mut v51346: u32 = (v51345 as u64
        ^ 2885863495 as u64 as u64) as u32;
    let mut v51347: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v51348: u32 = v51347 as u32;
    let mut v51349: u32 = (v51346 as u64 & v51348 as u64) as u32;
    let mut v51350: u32 = ((v51349 as u64) << 1 as u64)
        as u32;
    let mut v51351: u32 = (v51350 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v51352: u32 = (v51349 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v51353: u32 = (v51352 as u64).wrapping_sub(v51351 as u64)
        as u32;
    let mut v51354: u8 = (v51329 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v51355: u8 = (v51354 as u64).wrapping_sub(v51336 as u64)
        as u8;
    let mut v51356: u8 = (v51340 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v51357: u8 = (v51356 as u64).wrapping_sub(v51342 as u64)
        as u8;
    let mut v51358: u32 = (v51353 as u64 >> 1 as u64)
        as u32;
    let mut v51359: u8 = (v51357 as u64 ^ v51355 as u64) as u8;
    let mut v51360: u8 = (v51359 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v51361: u8 = (v51360 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v51362: u32 = v51361 as u32;
    let mut v51363: u64 = v51361 as u64;
    let mut v51364: u32 = (v51362 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v51365: u32 = ((v51362 as u64) << 1 as u64)
        as u32;
    let mut v51366: u32 = (v51365 as u64
        & 500 as u64 as u64) as u32;
    let mut v51367: u32 = (v51364 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v51368: u32 = (v51367 as u64).wrapping_add(v51366 as u64)
        as u32;
    let mut v51369: u64 = v51368 as u64;
    let mut v51370: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51371: u32 = (v51358 as u64 ^ v51345 as u64) as u32;
    let mut v51372: u32 = (v51371 as u64
        ^ 2724496943 as u64 as u64) as u32;
    let mut v51373: u64 = v51363 << 2 as u64;
    let mut v51374: u64 = v51373.wrapping_add(v51370);
    profile_write((*s).ctx, v51374, 4 as u64, v51369);
    let mut v51376: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v51377: u32 = v51376 as u32;
    let mut v51378: u32 = (v51372 as u64 & v51377 as u64) as u32;
    let mut v51379: u32 = ((v51378 as u64) << 1 as u64)
        as u32;
    let mut v51380: u32 = (v51379 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v51381: u32 = (v51378 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v51382: u32 = (v51381 as u64).wrapping_sub(v51380 as u64)
        as u32;
    let mut v51383: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v51384: u32 = v51383 as u32;
    let mut v51385: u32 = (v51372 as u64 & v51384 as u64) as u32;
    let mut v51386: u32 = ((v51385 as u64) << 1 as u64)
        as u32;
    let mut v51387: u32 = (v51386 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v51388: u32 = (v51385 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v51389: u32 = (v51388 as u64).wrapping_sub(v51387 as u64)
        as u32;
    let mut v51390: u32 = (v51382 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v51391: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v51392: u32 = v51391 as u32;
    let mut v51393: u32 = (v51392 as u64
        & 31 as u64 as u64) as u32;
    let mut v51394: u32 = ((v51390 as u64) << v51393) as u32;
    let mut v51395: u32 = ((v51394 as u64) << 1 as u64)
        as u32;
    let mut v51396: u32 = (v51395 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v51397: u32 = (v51389 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v51398: u32 = (v51394 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v51399: u32 = (v51398 as u64).wrapping_sub(v51396 as u64)
        as u32;
    let mut v51400: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v51401: u32 = v51400 as u32;
    let mut v51402: u32 = (v51401 as u64
        & 31 as u64 as u64) as u32;
    let mut v51403: u32 = (v51397 as u64 >> v51402) as u32;
    let mut v51404: u32 = ((v51403 as u64) << 1 as u64)
        as u32;
    let mut v51405: u32 = (v51404 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v51406: u32 = (v51403 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v51407: u32 = (v51406 as u64).wrapping_sub(v51405 as u64)
        as u32;
    let mut v51408: u32 = (v51407 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v51409: u32 = (v51399 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v51410: u32 = (v51409 as u64 | v51408 as u64) as u32;
    let mut v51411: u32 = ((v51410 as u64) << 1 as u64)
        as u32;
    let mut v51412: u32 = (v51411 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v51413: u32 = (v51410 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v51414: u32 = (v51413 as u64).wrapping_sub(v51412 as u64)
        as u32;
    let mut v51415: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v51416: u64 = v51415 ^ (*s).v14059;
    let mut v51417: u32 = v51416 as u32;
    let mut v51418: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51419: u64 = v51373.wrapping_add(v51418);
    let mut v51420: u64 = profile_read((*s).ctx, v51419, 1 as u64);
    let mut v51421: u32 = (v51414 as u64 ^ v51417 as u64) as u32;
    let mut v51422: u32 = (v51421 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v51423: u64 = v51422 as u64;
    let mut v51424: u64 = v51420 << 2 as u64;
    let mut v51425: u64 = v51424 & 1020 as u64 as u64;
    let mut v51426: u64 = v51425.wrapping_add(v51418);
    profile_write((*s).ctx, v51426, 4 as u64, v51423);
    let mut v51428: u64 = (*s)
        .v14058
        .wrapping_add(200 as u64 as u64);
    let mut v51429: u64 = profile_read((*s).ctx, v51428, 4 as u64);
    let mut v51430: u64 = v51429 ^ (*s).v14157;
    let mut v51431: u32 = v51430 as u32;
    let mut v51432: u32 = (v51431 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v51433: u64 = v51432 as u64;
    let mut v51434: u64 = v51293
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v51434);
    let mut v51436: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v51437: u32 = (v51299 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v51438: u64 = v51373.wrapping_add(v51436);
    profile_write((*s).ctx, v51438, 4 as u64, v51433);
    let mut v51440: u64 = v51437 as i32 as u64;
    let mut v51441: u64 = v51440 << 2 as u64;
    let mut v51442: u64 = v51441.wrapping_add((*s).v61);
    let mut v51443: u64 = profile_read((*s).ctx, v51442, 4 as u64);
    let mut v51444: u64 = v51443
        & 4294967295 as u64 as u64;
    let mut v51445: u8 = ((v51444 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v51445 != 0 {
        return 265 as u32
    } else {
        (*s).v68 = 211530 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_265(mut s: *mut forward_state) -> u32 {
    let mut v51447: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v51448: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v51449: u32 = v51448 as u32;
    let mut v51450: u32 = (v51449 as u64
        & 245 as u64 as u64) as u32;
    let mut v51451: u32 = ((v51449 as u64) << 1 as u64)
        as u32;
    let mut v51452: u32 = (v51451 as u64
        & 10 as u64 as u64) as u32;
    let mut v51453: u32 = v51447 as u32;
    let mut v51454: u32 = (v51453 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v51455: u32 = (v51450 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v51456: u32 = (v51455 as u64).wrapping_sub(v51452 as u64)
        as u32;
    let mut v51457: u64 = v51454 as i32 as u64;
    let mut v51458: u32 = (v51456 as u64 >> 1 as u64)
        as u32;
    let mut v51459: u32 = (v51458 as u64
        & 127 as u64 as u64) as u32;
    let mut v51460: u32 = (v51459 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v51461: u32 = ((v51460 as u64) << 1 as u64)
        as u32;
    let mut v51462: u32 = (v51461 as u64
        & 96 as u64 as u64) as u32;
    let mut v51463: u32 = (v51460 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v51464: u32 = (v51463 as u64).wrapping_sub(v51462 as u64)
        as u32;
    let mut v51465: u32 = (v51464 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v51466: u32 = ((v51465 as u64) << 1 as u64)
        as u32;
    let mut v51467: u32 = (v51466 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v51468: u32 = (v51465 as u64).wrapping_sub(v51467 as u64)
        as u32;
    let mut v51469: u32 = (v51468 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v51470: u32 = (v51469 as u64
        ^ 428247192 as u64 as u64) as u32;
    let mut v51471: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v51472: u32 = v51471 as u32;
    let mut v51473: u32 = (v51470 as u64 & v51472 as u64) as u32;
    let mut v51474: u32 = ((v51473 as u64) << 1 as u64)
        as u32;
    let mut v51475: u32 = (v51474 as u64
        & 206 as u64 as u64) as u32;
    let mut v51476: u32 = (v51473 as u64).wrapping_sub(v51475 as u64)
        as u32;
    let mut v51477: u8 = v51476 as u8;
    let mut v51478: u8 = (v51477 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v51479: u8 = (v51478 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v51480: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v51481: u8 = v51480 as u8;
    let mut v51482: u8 = (v51481 as u64
        & 31 as u64 as u64) as u8;
    let mut v51483: u8 = (v51479 as u64 >> v51482 as i32)
        as u8;
    let mut v51484: u64 = v51457 << 3 as u64;
    let mut v51485: u64 = v51484.wrapping_add((*s).v84);
    let mut v51486: u64 = profile_read((*s).ctx, v51485, 8 as u64);
    let mut v51487: u8 = ((v51483 as u64) << 1 as u64)
        as u8;
    let mut v51488: u8 = v51469 as u8;
    let mut v51489: u8 = (v51488 as u64
        ^ 152 as u64 as u64) as u8;
    let mut v51490: u8 = (v51487 as u64
        & 20 as u64 as u64) as u8;
    let mut v51491: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v51492: u8 = v51491 as u8;
    let mut v51493: u8 = (v51492 as u64
        & 31 as u64 as u64) as u8;
    let mut v51494: u8 = ((v51489 as u64) << v51493 as i32)
        as u8;
    let mut v51495: u8 = ((v51494 as u64) << 1 as u64)
        as u8;
    let mut v51496: u8 = (v51495 as u64
        & 100 as u64 as u64) as u8;
    let mut v51497: u64 = v51486
        .wrapping_add(18446744072017983090 as u64 as u64);
    let mut v51498: u64 = profile_read((*s).ctx, v51497, 4 as u64);
    let mut v51499: u32 = v51498 as u32;
    let mut v51500: u32 = (v51499 as u64
        ^ 2885863494 as u64 as u64) as u32;
    let mut v51501: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v51502: u32 = v51501 as u32;
    let mut v51503: u32 = (v51500 as u64 & v51502 as u64) as u32;
    let mut v51504: u32 = ((v51503 as u64) << 1 as u64)
        as u32;
    let mut v51505: u32 = (v51504 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v51506: u32 = (v51503 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v51507: u32 = (v51506 as u64).wrapping_sub(v51505 as u64)
        as u32;
    let mut v51508: u8 = (v51483 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v51509: u8 = (v51508 as u64).wrapping_sub(v51490 as u64)
        as u8;
    let mut v51510: u8 = (v51494 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v51511: u8 = (v51510 as u64).wrapping_sub(v51496 as u64)
        as u8;
    let mut v51512: u32 = (v51507 as u64 >> 1 as u64)
        as u32;
    let mut v51513: u8 = (v51511 as u64 ^ v51509 as u64) as u8;
    let mut v51514: u8 = (v51513 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v51515: u8 = (v51514 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v51516: u32 = v51515 as u32;
    let mut v51517: u64 = v51515 as u64;
    let mut v51518: u32 = (v51516 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v51519: u32 = ((v51516 as u64) << 1 as u64)
        as u32;
    let mut v51520: u32 = (v51519 as u64
        & 500 as u64 as u64) as u32;
    let mut v51521: u32 = (v51518 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v51522: u32 = (v51521 as u64).wrapping_add(v51520 as u64)
        as u32;
    let mut v51523: u64 = v51522 as u64;
    let mut v51524: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51525: u32 = (v51512 as u64 ^ v51499 as u64) as u32;
    let mut v51526: u32 = (v51525 as u64
        ^ 2724496942 as u64 as u64) as u32;
    let mut v51527: u64 = v51517 << 2 as u64;
    let mut v51528: u64 = v51527.wrapping_add(v51524);
    profile_write((*s).ctx, v51528, 4 as u64, v51523);
    let mut v51530: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v51531: u32 = v51530 as u32;
    let mut v51532: u32 = (v51526 as u64 & v51531 as u64) as u32;
    let mut v51533: u32 = ((v51532 as u64) << 1 as u64)
        as u32;
    let mut v51534: u32 = (v51533 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v51535: u32 = (v51532 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v51536: u32 = (v51535 as u64).wrapping_sub(v51534 as u64)
        as u32;
    let mut v51537: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v51538: u32 = v51537 as u32;
    let mut v51539: u32 = (v51526 as u64 & v51538 as u64) as u32;
    let mut v51540: u32 = ((v51539 as u64) << 1 as u64)
        as u32;
    let mut v51541: u32 = (v51540 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v51542: u32 = (v51539 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v51543: u32 = (v51542 as u64).wrapping_sub(v51541 as u64)
        as u32;
    let mut v51544: u32 = (v51536 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v51545: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v51546: u32 = v51545 as u32;
    let mut v51547: u32 = (v51546 as u64
        & 31 as u64 as u64) as u32;
    let mut v51548: u32 = ((v51544 as u64) << v51547) as u32;
    let mut v51549: u32 = ((v51548 as u64) << 1 as u64)
        as u32;
    let mut v51550: u32 = (v51549 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v51551: u32 = (v51543 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v51552: u32 = (v51548 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v51553: u32 = (v51552 as u64).wrapping_sub(v51550 as u64)
        as u32;
    let mut v51554: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v51555: u32 = v51554 as u32;
    let mut v51556: u32 = (v51555 as u64
        & 31 as u64 as u64) as u32;
    let mut v51557: u32 = (v51551 as u64 >> v51556) as u32;
    let mut v51558: u32 = ((v51557 as u64) << 1 as u64)
        as u32;
    let mut v51559: u32 = (v51558 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v51560: u32 = (v51557 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v51561: u32 = (v51560 as u64).wrapping_sub(v51559 as u64)
        as u32;
    let mut v51562: u32 = (v51561 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v51563: u32 = (v51553 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v51564: u32 = (v51563 as u64 | v51562 as u64) as u32;
    let mut v51565: u32 = ((v51564 as u64) << 1 as u64)
        as u32;
    let mut v51566: u32 = (v51565 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v51567: u32 = (v51564 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v51568: u32 = (v51567 as u64).wrapping_sub(v51566 as u64)
        as u32;
    let mut v51569: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v51570: u64 = v51569 ^ (*s).v14059;
    let mut v51571: u32 = v51570 as u32;
    let mut v51572: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51573: u64 = v51527.wrapping_add(v51572);
    let mut v51574: u64 = profile_read((*s).ctx, v51573, 1 as u64);
    let mut v51575: u32 = (v51568 as u64 ^ v51571 as u64) as u32;
    let mut v51576: u32 = (v51575 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v51577: u64 = v51576 as u64;
    let mut v51578: u64 = v51574 << 2 as u64;
    let mut v51579: u64 = v51578 & 1020 as u64 as u64;
    let mut v51580: u64 = v51579.wrapping_add(v51572);
    profile_write((*s).ctx, v51580, 4 as u64, v51577);
    let mut v51582: u64 = (*s)
        .v14058
        .wrapping_add(204 as u64 as u64);
    let mut v51583: u64 = profile_read((*s).ctx, v51582, 4 as u64);
    let mut v51584: u64 = v51583 ^ (*s).v14157;
    let mut v51585: u32 = v51584 as u32;
    let mut v51586: u32 = (v51585 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v51587: u64 = v51586 as u64;
    let mut v51588: u64 = v51447
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v51588);
    let mut v51590: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v51591: u32 = (v51453 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v51592: u64 = v51527.wrapping_add(v51590);
    profile_write((*s).ctx, v51592, 4 as u64, v51587);
    let mut v51594: u64 = v51591 as i32 as u64;
    let mut v51595: u64 = v51594 << 2 as u64;
    let mut v51596: u64 = v51595.wrapping_add((*s).v61);
    let mut v51597: u64 = profile_read((*s).ctx, v51596, 4 as u64);
    let mut v51598: u64 = v51597
        & 4294967295 as u64 as u64;
    let mut v51599: u8 = ((v51598 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v51599 != 0 {
        return 266 as u32
    } else {
        (*s).v68 = 211682 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_266(mut s: *mut forward_state) -> u32 {
    let mut v51601: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v51602: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v51603: u32 = v51602 as u32;
    let mut v51604: u32 = (v51603 as u64
        & 246 as u64 as u64) as u32;
    let mut v51605: u32 = ((v51603 as u64) << 1 as u64)
        as u32;
    let mut v51606: u32 = (v51605 as u64
        & 8 as u64 as u64) as u32;
    let mut v51607: u32 = v51601 as u32;
    let mut v51608: u32 = (v51607 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v51609: u32 = (v51604 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v51610: u32 = (v51609 as u64).wrapping_sub(v51606 as u64)
        as u32;
    let mut v51611: u64 = v51608 as i32 as u64;
    let mut v51612: u32 = (v51610 as u64 >> 1 as u64)
        as u32;
    let mut v51613: u32 = (v51612 as u64
        & 127 as u64 as u64) as u32;
    let mut v51614: u32 = (v51613 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v51615: u32 = ((v51614 as u64) << 1 as u64)
        as u32;
    let mut v51616: u32 = (v51615 as u64
        & 96 as u64 as u64) as u32;
    let mut v51617: u32 = (v51614 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v51618: u32 = (v51617 as u64).wrapping_sub(v51616 as u64)
        as u32;
    let mut v51619: u32 = (v51618 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v51620: u32 = ((v51619 as u64) << 1 as u64)
        as u32;
    let mut v51621: u32 = (v51620 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v51622: u32 = (v51619 as u64).wrapping_sub(v51621 as u64)
        as u32;
    let mut v51623: u32 = (v51622 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v51624: u32 = (v51623 as u64
        ^ 428247195 as u64 as u64) as u32;
    let mut v51625: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v51626: u32 = v51625 as u32;
    let mut v51627: u32 = (v51624 as u64 & v51626 as u64) as u32;
    let mut v51628: u32 = ((v51627 as u64) << 1 as u64)
        as u32;
    let mut v51629: u32 = (v51628 as u64
        & 206 as u64 as u64) as u32;
    let mut v51630: u32 = (v51627 as u64).wrapping_sub(v51629 as u64)
        as u32;
    let mut v51631: u8 = v51630 as u8;
    let mut v51632: u8 = (v51631 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v51633: u8 = (v51632 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v51634: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v51635: u8 = v51634 as u8;
    let mut v51636: u8 = (v51635 as u64
        & 31 as u64 as u64) as u8;
    let mut v51637: u8 = (v51633 as u64 >> v51636 as i32)
        as u8;
    let mut v51638: u64 = v51611 << 3 as u64;
    let mut v51639: u64 = v51638.wrapping_add((*s).v84);
    let mut v51640: u64 = profile_read((*s).ctx, v51639, 8 as u64);
    let mut v51641: u8 = ((v51637 as u64) << 1 as u64)
        as u8;
    let mut v51642: u8 = v51623 as u8;
    let mut v51643: u8 = (v51642 as u64
        ^ 155 as u64 as u64) as u8;
    let mut v51644: u8 = (v51641 as u64
        & 20 as u64 as u64) as u8;
    let mut v51645: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v51646: u8 = v51645 as u8;
    let mut v51647: u8 = (v51646 as u64
        & 31 as u64 as u64) as u8;
    let mut v51648: u8 = ((v51643 as u64) << v51647 as i32)
        as u8;
    let mut v51649: u8 = ((v51648 as u64) << 1 as u64)
        as u8;
    let mut v51650: u8 = (v51649 as u64
        & 100 as u64 as u64) as u8;
    let mut v51651: u64 = v51640
        .wrapping_add(18446744072017983086 as u64 as u64);
    let mut v51652: u64 = profile_read((*s).ctx, v51651, 4 as u64);
    let mut v51653: u32 = v51652 as u32;
    let mut v51654: u32 = (v51653 as u64
        ^ 2885863493 as u64 as u64) as u32;
    let mut v51655: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v51656: u32 = v51655 as u32;
    let mut v51657: u32 = (v51654 as u64 & v51656 as u64) as u32;
    let mut v51658: u32 = ((v51657 as u64) << 1 as u64)
        as u32;
    let mut v51659: u32 = (v51658 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v51660: u32 = (v51657 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v51661: u32 = (v51660 as u64).wrapping_sub(v51659 as u64)
        as u32;
    let mut v51662: u8 = (v51637 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v51663: u8 = (v51662 as u64).wrapping_sub(v51644 as u64)
        as u8;
    let mut v51664: u8 = (v51648 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v51665: u8 = (v51664 as u64).wrapping_sub(v51650 as u64)
        as u8;
    let mut v51666: u32 = (v51661 as u64 >> 1 as u64)
        as u32;
    let mut v51667: u8 = (v51665 as u64 ^ v51663 as u64) as u8;
    let mut v51668: u8 = (v51667 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v51669: u8 = (v51668 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v51670: u32 = v51669 as u32;
    let mut v51671: u64 = v51669 as u64;
    let mut v51672: u32 = (v51670 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v51673: u32 = ((v51670 as u64) << 1 as u64)
        as u32;
    let mut v51674: u32 = (v51673 as u64
        & 500 as u64 as u64) as u32;
    let mut v51675: u32 = (v51672 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v51676: u32 = (v51675 as u64).wrapping_add(v51674 as u64)
        as u32;
    let mut v51677: u64 = v51676 as u64;
    let mut v51678: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51679: u32 = (v51666 as u64 ^ v51653 as u64) as u32;
    let mut v51680: u32 = (v51679 as u64
        ^ 2724496941 as u64 as u64) as u32;
    let mut v51681: u64 = v51671 << 2 as u64;
    let mut v51682: u64 = v51681.wrapping_add(v51678);
    profile_write((*s).ctx, v51682, 4 as u64, v51677);
    let mut v51684: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v51685: u32 = v51684 as u32;
    let mut v51686: u32 = (v51680 as u64 & v51685 as u64) as u32;
    let mut v51687: u32 = ((v51686 as u64) << 1 as u64)
        as u32;
    let mut v51688: u32 = (v51687 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v51689: u32 = (v51686 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v51690: u32 = (v51689 as u64).wrapping_sub(v51688 as u64)
        as u32;
    let mut v51691: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v51692: u32 = v51691 as u32;
    let mut v51693: u32 = (v51680 as u64 & v51692 as u64) as u32;
    let mut v51694: u32 = ((v51693 as u64) << 1 as u64)
        as u32;
    let mut v51695: u32 = (v51694 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v51696: u32 = (v51693 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v51697: u32 = (v51696 as u64).wrapping_sub(v51695 as u64)
        as u32;
    let mut v51698: u32 = (v51690 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v51699: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v51700: u32 = v51699 as u32;
    let mut v51701: u32 = (v51700 as u64
        & 31 as u64 as u64) as u32;
    let mut v51702: u32 = ((v51698 as u64) << v51701) as u32;
    let mut v51703: u32 = ((v51702 as u64) << 1 as u64)
        as u32;
    let mut v51704: u32 = (v51703 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v51705: u32 = (v51697 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v51706: u32 = (v51702 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v51707: u32 = (v51706 as u64).wrapping_sub(v51704 as u64)
        as u32;
    let mut v51708: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v51709: u32 = v51708 as u32;
    let mut v51710: u32 = (v51709 as u64
        & 31 as u64 as u64) as u32;
    let mut v51711: u32 = (v51705 as u64 >> v51710) as u32;
    let mut v51712: u32 = ((v51711 as u64) << 1 as u64)
        as u32;
    let mut v51713: u32 = (v51712 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v51714: u32 = (v51711 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v51715: u32 = (v51714 as u64).wrapping_sub(v51713 as u64)
        as u32;
    let mut v51716: u32 = (v51715 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v51717: u32 = (v51707 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v51718: u32 = (v51717 as u64 | v51716 as u64) as u32;
    let mut v51719: u32 = ((v51718 as u64) << 1 as u64)
        as u32;
    let mut v51720: u32 = (v51719 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v51721: u32 = (v51718 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v51722: u32 = (v51721 as u64).wrapping_sub(v51720 as u64)
        as u32;
    let mut v51723: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v51724: u64 = v51723 ^ (*s).v14059;
    let mut v51725: u32 = v51724 as u32;
    let mut v51726: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51727: u64 = v51681.wrapping_add(v51726);
    let mut v51728: u64 = profile_read((*s).ctx, v51727, 1 as u64);
    let mut v51729: u32 = (v51722 as u64 ^ v51725 as u64) as u32;
    let mut v51730: u32 = (v51729 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v51731: u64 = v51730 as u64;
    let mut v51732: u64 = v51728 << 2 as u64;
    let mut v51733: u64 = v51732 & 1020 as u64 as u64;
    let mut v51734: u64 = v51733.wrapping_add(v51726);
    profile_write((*s).ctx, v51734, 4 as u64, v51731);
    let mut v51736: u64 = (*s)
        .v14058
        .wrapping_add(192 as u64 as u64);
    let mut v51737: u64 = profile_read((*s).ctx, v51736, 4 as u64);
    let mut v51738: u64 = v51737 ^ (*s).v14157;
    let mut v51739: u32 = v51738 as u32;
    let mut v51740: u32 = (v51739 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v51741: u64 = v51740 as u64;
    let mut v51742: u64 = v51601
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v51742);
    let mut v51744: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v51745: u32 = (v51607 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v51746: u64 = v51681.wrapping_add(v51744);
    profile_write((*s).ctx, v51746, 4 as u64, v51741);
    let mut v51748: u64 = v51745 as i32 as u64;
    let mut v51749: u64 = v51748 << 2 as u64;
    let mut v51750: u64 = v51749.wrapping_add((*s).v61);
    let mut v51751: u64 = profile_read((*s).ctx, v51750, 4 as u64);
    let mut v51752: u64 = v51751
        & 4294967295 as u64 as u64;
    let mut v51753: u8 = ((v51752 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v51753 != 0 {
        return 267 as u32
    } else {
        (*s).v68 = 211834 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_267(mut s: *mut forward_state) -> u32 {
    let mut v51755: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v51756: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v51757: u32 = v51756 as u32;
    let mut v51758: u32 = (v51757 as u64
        & 247 as u64 as u64) as u32;
    let mut v51759: u32 = ((v51757 as u64) << 1 as u64)
        as u32;
    let mut v51760: u32 = (v51759 as u64
        & 10 as u64 as u64) as u32;
    let mut v51761: u32 = v51755 as u32;
    let mut v51762: u32 = (v51761 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v51763: u32 = (v51758 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v51764: u32 = (v51763 as u64).wrapping_sub(v51760 as u64)
        as u32;
    let mut v51765: u64 = v51762 as i32 as u64;
    let mut v51766: u32 = (v51764 as u64 >> 1 as u64)
        as u32;
    let mut v51767: u32 = (v51766 as u64
        & 127 as u64 as u64) as u32;
    let mut v51768: u32 = (v51767 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v51769: u32 = ((v51768 as u64) << 1 as u64)
        as u32;
    let mut v51770: u32 = (v51769 as u64
        & 96 as u64 as u64) as u32;
    let mut v51771: u32 = (v51768 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v51772: u32 = (v51771 as u64).wrapping_sub(v51770 as u64)
        as u32;
    let mut v51773: u32 = (v51772 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v51774: u32 = ((v51773 as u64) << 1 as u64)
        as u32;
    let mut v51775: u32 = (v51774 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v51776: u32 = (v51773 as u64).wrapping_sub(v51775 as u64)
        as u32;
    let mut v51777: u32 = (v51776 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v51778: u32 = (v51777 as u64
        ^ 428247194 as u64 as u64) as u32;
    let mut v51779: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v51780: u32 = v51779 as u32;
    let mut v51781: u32 = (v51778 as u64 & v51780 as u64) as u32;
    let mut v51782: u32 = ((v51781 as u64) << 1 as u64)
        as u32;
    let mut v51783: u32 = (v51782 as u64
        & 206 as u64 as u64) as u32;
    let mut v51784: u32 = (v51781 as u64).wrapping_sub(v51783 as u64)
        as u32;
    let mut v51785: u8 = v51784 as u8;
    let mut v51786: u8 = (v51785 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v51787: u8 = (v51786 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v51788: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v51789: u8 = v51788 as u8;
    let mut v51790: u8 = (v51789 as u64
        & 31 as u64 as u64) as u8;
    let mut v51791: u8 = (v51787 as u64 >> v51790 as i32)
        as u8;
    let mut v51792: u64 = v51765 << 3 as u64;
    let mut v51793: u64 = v51792.wrapping_add((*s).v84);
    let mut v51794: u64 = profile_read((*s).ctx, v51793, 8 as u64);
    let mut v51795: u8 = ((v51791 as u64) << 1 as u64)
        as u8;
    let mut v51796: u8 = v51777 as u8;
    let mut v51797: u8 = (v51796 as u64
        ^ 154 as u64 as u64) as u8;
    let mut v51798: u8 = (v51795 as u64
        & 20 as u64 as u64) as u8;
    let mut v51799: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v51800: u8 = v51799 as u8;
    let mut v51801: u8 = (v51800 as u64
        & 31 as u64 as u64) as u8;
    let mut v51802: u8 = ((v51797 as u64) << v51801 as i32)
        as u8;
    let mut v51803: u8 = ((v51802 as u64) << 1 as u64)
        as u8;
    let mut v51804: u8 = (v51803 as u64
        & 100 as u64 as u64) as u8;
    let mut v51805: u64 = v51794
        .wrapping_add(18446744072017983082 as u64 as u64);
    let mut v51806: u64 = profile_read((*s).ctx, v51805, 4 as u64);
    let mut v51807: u32 = v51806 as u32;
    let mut v51808: u32 = (v51807 as u64
        ^ 2885863492 as u64 as u64) as u32;
    let mut v51809: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v51810: u32 = v51809 as u32;
    let mut v51811: u32 = (v51808 as u64 & v51810 as u64) as u32;
    let mut v51812: u32 = ((v51811 as u64) << 1 as u64)
        as u32;
    let mut v51813: u32 = (v51812 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v51814: u32 = (v51811 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v51815: u32 = (v51814 as u64).wrapping_sub(v51813 as u64)
        as u32;
    let mut v51816: u8 = (v51791 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v51817: u8 = (v51816 as u64).wrapping_sub(v51798 as u64)
        as u8;
    let mut v51818: u8 = (v51802 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v51819: u8 = (v51818 as u64).wrapping_sub(v51804 as u64)
        as u8;
    let mut v51820: u32 = (v51815 as u64 >> 1 as u64)
        as u32;
    let mut v51821: u8 = (v51819 as u64 ^ v51817 as u64) as u8;
    let mut v51822: u8 = (v51821 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v51823: u8 = (v51822 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v51824: u32 = v51823 as u32;
    let mut v51825: u64 = v51823 as u64;
    let mut v51826: u32 = (v51824 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v51827: u32 = ((v51824 as u64) << 1 as u64)
        as u32;
    let mut v51828: u32 = (v51827 as u64
        & 500 as u64 as u64) as u32;
    let mut v51829: u32 = (v51826 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v51830: u32 = (v51829 as u64).wrapping_add(v51828 as u64)
        as u32;
    let mut v51831: u64 = v51830 as u64;
    let mut v51832: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51833: u32 = (v51820 as u64 ^ v51807 as u64) as u32;
    let mut v51834: u32 = (v51833 as u64
        ^ 2724496940 as u64 as u64) as u32;
    let mut v51835: u64 = v51825 << 2 as u64;
    let mut v51836: u64 = v51835.wrapping_add(v51832);
    profile_write((*s).ctx, v51836, 4 as u64, v51831);
    let mut v51838: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v51839: u32 = v51838 as u32;
    let mut v51840: u32 = (v51834 as u64 & v51839 as u64) as u32;
    let mut v51841: u32 = ((v51840 as u64) << 1 as u64)
        as u32;
    let mut v51842: u32 = (v51841 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v51843: u32 = (v51840 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v51844: u32 = (v51843 as u64).wrapping_sub(v51842 as u64)
        as u32;
    let mut v51845: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v51846: u32 = v51845 as u32;
    let mut v51847: u32 = (v51834 as u64 & v51846 as u64) as u32;
    let mut v51848: u32 = ((v51847 as u64) << 1 as u64)
        as u32;
    let mut v51849: u32 = (v51848 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v51850: u32 = (v51847 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v51851: u32 = (v51850 as u64).wrapping_sub(v51849 as u64)
        as u32;
    let mut v51852: u32 = (v51844 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v51853: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v51854: u32 = v51853 as u32;
    let mut v51855: u32 = (v51854 as u64
        & 31 as u64 as u64) as u32;
    let mut v51856: u32 = ((v51852 as u64) << v51855) as u32;
    let mut v51857: u32 = ((v51856 as u64) << 1 as u64)
        as u32;
    let mut v51858: u32 = (v51857 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v51859: u32 = (v51851 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v51860: u32 = (v51856 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v51861: u32 = (v51860 as u64).wrapping_sub(v51858 as u64)
        as u32;
    let mut v51862: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v51863: u32 = v51862 as u32;
    let mut v51864: u32 = (v51863 as u64
        & 31 as u64 as u64) as u32;
    let mut v51865: u32 = (v51859 as u64 >> v51864) as u32;
    let mut v51866: u32 = ((v51865 as u64) << 1 as u64)
        as u32;
    let mut v51867: u32 = (v51866 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v51868: u32 = (v51865 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v51869: u32 = (v51868 as u64).wrapping_sub(v51867 as u64)
        as u32;
    let mut v51870: u32 = (v51869 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v51871: u32 = (v51861 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v51872: u32 = (v51871 as u64 | v51870 as u64) as u32;
    let mut v51873: u32 = ((v51872 as u64) << 1 as u64)
        as u32;
    let mut v51874: u32 = (v51873 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v51875: u32 = (v51872 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v51876: u32 = (v51875 as u64).wrapping_sub(v51874 as u64)
        as u32;
    let mut v51877: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v51878: u64 = v51877 ^ (*s).v14059;
    let mut v51879: u32 = v51878 as u32;
    let mut v51880: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51881: u64 = v51835.wrapping_add(v51880);
    let mut v51882: u64 = profile_read((*s).ctx, v51881, 1 as u64);
    let mut v51883: u32 = (v51876 as u64 ^ v51879 as u64) as u32;
    let mut v51884: u32 = (v51883 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v51885: u64 = v51884 as u64;
    let mut v51886: u64 = v51882 << 2 as u64;
    let mut v51887: u64 = v51886 & 1020 as u64 as u64;
    let mut v51888: u64 = v51887.wrapping_add(v51880);
    profile_write((*s).ctx, v51888, 4 as u64, v51885);
    let mut v51890: u64 = (*s)
        .v14058
        .wrapping_add(196 as u64 as u64);
    let mut v51891: u64 = profile_read((*s).ctx, v51890, 4 as u64);
    let mut v51892: u64 = v51891 ^ (*s).v14157;
    let mut v51893: u32 = v51892 as u32;
    let mut v51894: u32 = (v51893 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v51895: u64 = v51894 as u64;
    let mut v51896: u64 = v51755
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v51896);
    let mut v51898: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v51899: u32 = (v51761 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v51900: u64 = v51835.wrapping_add(v51898);
    profile_write((*s).ctx, v51900, 4 as u64, v51895);
    let mut v51902: u64 = v51899 as i32 as u64;
    let mut v51903: u64 = v51902 << 2 as u64;
    let mut v51904: u64 = v51903.wrapping_add((*s).v61);
    let mut v51905: u64 = profile_read((*s).ctx, v51904, 4 as u64);
    let mut v51906: u64 = v51905
        & 4294967295 as u64 as u64;
    let mut v51907: u8 = ((v51906 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v51907 != 0 {
        return 268 as u32
    } else {
        (*s).v68 = 211986 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_268(mut s: *mut forward_state) -> u32 {
    let mut v51909: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v51910: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v51911: u32 = v51910 as u32;
    let mut v51912: u32 = (v51911 as u64
        & 248 as u64 as u64) as u32;
    let mut v51913: u32 = ((v51911 as u64) << 1 as u64)
        as u32;
    let mut v51914: u32 = (v51913 as u64
        & 16 as u64 as u64) as u32;
    let mut v51915: u32 = v51909 as u32;
    let mut v51916: u32 = (v51915 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v51917: u32 = (v51912 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v51918: u32 = (v51917 as u64).wrapping_sub(v51914 as u64)
        as u32;
    let mut v51919: u64 = v51916 as i32 as u64;
    let mut v51920: u32 = (v51918 as u64 >> 1 as u64)
        as u32;
    let mut v51921: u32 = (v51920 as u64
        & 126 as u64 as u64) as u32;
    let mut v51922: u32 = (v51921 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v51923: u32 = ((v51922 as u64) << 1 as u64)
        as u32;
    let mut v51924: u32 = (v51923 as u64
        & 96 as u64 as u64) as u32;
    let mut v51925: u32 = (v51922 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v51926: u32 = (v51925 as u64).wrapping_sub(v51924 as u64)
        as u32;
    let mut v51927: u32 = (v51926 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v51928: u32 = ((v51927 as u64) << 1 as u64)
        as u32;
    let mut v51929: u32 = (v51928 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v51930: u32 = (v51927 as u64).wrapping_sub(v51929 as u64)
        as u32;
    let mut v51931: u32 = (v51930 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v51932: u32 = (v51931 as u64
        ^ 428247189 as u64 as u64) as u32;
    let mut v51933: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v51934: u32 = v51933 as u32;
    let mut v51935: u32 = (v51932 as u64 & v51934 as u64) as u32;
    let mut v51936: u32 = ((v51935 as u64) << 1 as u64)
        as u32;
    let mut v51937: u32 = (v51936 as u64
        & 206 as u64 as u64) as u32;
    let mut v51938: u32 = (v51935 as u64).wrapping_sub(v51937 as u64)
        as u32;
    let mut v51939: u8 = v51938 as u8;
    let mut v51940: u8 = (v51939 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v51941: u8 = (v51940 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v51942: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v51943: u8 = v51942 as u8;
    let mut v51944: u8 = (v51943 as u64
        & 31 as u64 as u64) as u8;
    let mut v51945: u8 = (v51941 as u64 >> v51944 as i32)
        as u8;
    let mut v51946: u64 = v51919 << 3 as u64;
    let mut v51947: u64 = v51946.wrapping_add((*s).v84);
    let mut v51948: u64 = profile_read((*s).ctx, v51947, 8 as u64);
    let mut v51949: u8 = ((v51945 as u64) << 1 as u64)
        as u8;
    let mut v51950: u8 = v51931 as u8;
    let mut v51951: u8 = (v51950 as u64
        ^ 149 as u64 as u64) as u8;
    let mut v51952: u8 = (v51949 as u64
        & 20 as u64 as u64) as u8;
    let mut v51953: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v51954: u8 = v51953 as u8;
    let mut v51955: u8 = (v51954 as u64
        & 31 as u64 as u64) as u8;
    let mut v51956: u8 = ((v51951 as u64) << v51955 as i32)
        as u8;
    let mut v51957: u8 = ((v51956 as u64) << 1 as u64)
        as u8;
    let mut v51958: u8 = (v51957 as u64
        & 100 as u64 as u64) as u8;
    let mut v51959: u64 = v51948
        .wrapping_add(18446744072017983078 as u64 as u64);
    let mut v51960: u64 = profile_read((*s).ctx, v51959, 4 as u64);
    let mut v51961: u32 = v51960 as u32;
    let mut v51962: u32 = (v51961 as u64
        ^ 2885863499 as u64 as u64) as u32;
    let mut v51963: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v51964: u32 = v51963 as u32;
    let mut v51965: u32 = (v51962 as u64 & v51964 as u64) as u32;
    let mut v51966: u32 = ((v51965 as u64) << 1 as u64)
        as u32;
    let mut v51967: u32 = (v51966 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v51968: u32 = (v51965 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v51969: u32 = (v51968 as u64).wrapping_sub(v51967 as u64)
        as u32;
    let mut v51970: u8 = (v51945 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v51971: u8 = (v51970 as u64).wrapping_sub(v51952 as u64)
        as u8;
    let mut v51972: u8 = (v51956 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v51973: u8 = (v51972 as u64).wrapping_sub(v51958 as u64)
        as u8;
    let mut v51974: u32 = (v51969 as u64 >> 1 as u64)
        as u32;
    let mut v51975: u8 = (v51973 as u64 ^ v51971 as u64) as u8;
    let mut v51976: u8 = (v51975 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v51977: u8 = (v51976 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v51978: u32 = v51977 as u32;
    let mut v51979: u64 = v51977 as u64;
    let mut v51980: u32 = (v51978 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v51981: u32 = ((v51978 as u64) << 1 as u64)
        as u32;
    let mut v51982: u32 = (v51981 as u64
        & 500 as u64 as u64) as u32;
    let mut v51983: u32 = (v51980 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v51984: u32 = (v51983 as u64).wrapping_add(v51982 as u64)
        as u32;
    let mut v51985: u64 = v51984 as u64;
    let mut v51986: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v51987: u32 = (v51974 as u64 ^ v51961 as u64) as u32;
    let mut v51988: u32 = (v51987 as u64
        ^ 2724496931 as u64 as u64) as u32;
    let mut v51989: u64 = v51979 << 2 as u64;
    let mut v51990: u64 = v51989.wrapping_add(v51986);
    profile_write((*s).ctx, v51990, 4 as u64, v51985);
    let mut v51992: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v51993: u32 = v51992 as u32;
    let mut v51994: u32 = (v51988 as u64 & v51993 as u64) as u32;
    let mut v51995: u32 = ((v51994 as u64) << 1 as u64)
        as u32;
    let mut v51996: u32 = (v51995 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v51997: u32 = (v51994 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v51998: u32 = (v51997 as u64).wrapping_sub(v51996 as u64)
        as u32;
    let mut v51999: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v52000: u32 = v51999 as u32;
    let mut v52001: u32 = (v51988 as u64 & v52000 as u64) as u32;
    let mut v52002: u32 = ((v52001 as u64) << 1 as u64)
        as u32;
    let mut v52003: u32 = (v52002 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v52004: u32 = (v52001 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v52005: u32 = (v52004 as u64).wrapping_sub(v52003 as u64)
        as u32;
    let mut v52006: u32 = (v51998 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v52007: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v52008: u32 = v52007 as u32;
    let mut v52009: u32 = (v52008 as u64
        & 31 as u64 as u64) as u32;
    let mut v52010: u32 = ((v52006 as u64) << v52009) as u32;
    let mut v52011: u32 = ((v52010 as u64) << 1 as u64)
        as u32;
    let mut v52012: u32 = (v52011 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v52013: u32 = (v52005 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v52014: u32 = (v52010 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v52015: u32 = (v52014 as u64).wrapping_sub(v52012 as u64)
        as u32;
    let mut v52016: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v52017: u32 = v52016 as u32;
    let mut v52018: u32 = (v52017 as u64
        & 31 as u64 as u64) as u32;
    let mut v52019: u32 = (v52013 as u64 >> v52018) as u32;
    let mut v52020: u32 = ((v52019 as u64) << 1 as u64)
        as u32;
    let mut v52021: u32 = (v52020 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v52022: u32 = (v52019 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v52023: u32 = (v52022 as u64).wrapping_sub(v52021 as u64)
        as u32;
    let mut v52024: u32 = (v52023 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v52025: u32 = (v52015 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v52026: u32 = (v52025 as u64 | v52024 as u64) as u32;
    let mut v52027: u32 = ((v52026 as u64) << 1 as u64)
        as u32;
    let mut v52028: u32 = (v52027 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v52029: u32 = (v52026 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v52030: u32 = (v52029 as u64).wrapping_sub(v52028 as u64)
        as u32;
    let mut v52031: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v52032: u64 = v52031 ^ (*s).v14059;
    let mut v52033: u32 = v52032 as u32;
    let mut v52034: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52035: u64 = v51989.wrapping_add(v52034);
    let mut v52036: u64 = profile_read((*s).ctx, v52035, 1 as u64);
    let mut v52037: u32 = (v52030 as u64 ^ v52033 as u64) as u32;
    let mut v52038: u32 = (v52037 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v52039: u64 = v52038 as u64;
    let mut v52040: u64 = v52036 << 2 as u64;
    let mut v52041: u64 = v52040 & 1020 as u64 as u64;
    let mut v52042: u64 = v52041.wrapping_add(v52034);
    profile_write((*s).ctx, v52042, 4 as u64, v52039);
    let mut v52044: u64 = (*s)
        .v14058
        .wrapping_add(248 as u64 as u64);
    let mut v52045: u64 = profile_read((*s).ctx, v52044, 4 as u64);
    let mut v52046: u64 = v52045 ^ (*s).v14157;
    let mut v52047: u32 = v52046 as u32;
    let mut v52048: u32 = (v52047 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v52049: u64 = v52048 as u64;
    let mut v52050: u64 = v51909
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v52050);
    let mut v52052: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v52053: u32 = (v51915 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v52054: u64 = v51989.wrapping_add(v52052);
    profile_write((*s).ctx, v52054, 4 as u64, v52049);
    let mut v52056: u64 = v52053 as i32 as u64;
    let mut v52057: u64 = v52056 << 2 as u64;
    let mut v52058: u64 = v52057.wrapping_add((*s).v61);
    let mut v52059: u64 = profile_read((*s).ctx, v52058, 4 as u64);
    let mut v52060: u64 = v52059
        & 4294967295 as u64 as u64;
    let mut v52061: u8 = ((v52060 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v52061 != 0 {
        return 269 as u32
    } else {
        (*s).v68 = 212138 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_269(mut s: *mut forward_state) -> u32 {
    let mut v52063: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v52064: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v52065: u32 = v52064 as u32;
    let mut v52066: u32 = (v52065 as u64
        & 249 as u64 as u64) as u32;
    let mut v52067: u32 = ((v52065 as u64) << 1 as u64)
        as u32;
    let mut v52068: u32 = (v52067 as u64
        & 18 as u64 as u64) as u32;
    let mut v52069: u32 = v52063 as u32;
    let mut v52070: u32 = (v52069 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v52071: u32 = (v52066 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v52072: u32 = (v52071 as u64).wrapping_sub(v52068 as u64)
        as u32;
    let mut v52073: u64 = v52070 as i32 as u64;
    let mut v52074: u32 = (v52072 as u64 >> 1 as u64)
        as u32;
    let mut v52075: u32 = (v52074 as u64
        & 127 as u64 as u64) as u32;
    let mut v52076: u32 = (v52075 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v52077: u32 = ((v52076 as u64) << 1 as u64)
        as u32;
    let mut v52078: u32 = (v52077 as u64
        & 96 as u64 as u64) as u32;
    let mut v52079: u32 = (v52076 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v52080: u32 = (v52079 as u64).wrapping_sub(v52078 as u64)
        as u32;
    let mut v52081: u32 = (v52080 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v52082: u32 = ((v52081 as u64) << 1 as u64)
        as u32;
    let mut v52083: u32 = (v52082 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v52084: u32 = (v52081 as u64).wrapping_sub(v52083 as u64)
        as u32;
    let mut v52085: u32 = (v52084 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v52086: u32 = (v52085 as u64
        ^ 428247188 as u64 as u64) as u32;
    let mut v52087: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v52088: u32 = v52087 as u32;
    let mut v52089: u32 = (v52086 as u64 & v52088 as u64) as u32;
    let mut v52090: u32 = ((v52089 as u64) << 1 as u64)
        as u32;
    let mut v52091: u32 = (v52090 as u64
        & 206 as u64 as u64) as u32;
    let mut v52092: u32 = (v52089 as u64).wrapping_sub(v52091 as u64)
        as u32;
    let mut v52093: u8 = v52092 as u8;
    let mut v52094: u8 = (v52093 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v52095: u8 = (v52094 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v52096: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v52097: u8 = v52096 as u8;
    let mut v52098: u8 = (v52097 as u64
        & 31 as u64 as u64) as u8;
    let mut v52099: u8 = (v52095 as u64 >> v52098 as i32)
        as u8;
    let mut v52100: u64 = v52073 << 3 as u64;
    let mut v52101: u64 = v52100.wrapping_add((*s).v84);
    let mut v52102: u64 = profile_read((*s).ctx, v52101, 8 as u64);
    let mut v52103: u8 = ((v52099 as u64) << 1 as u64)
        as u8;
    let mut v52104: u8 = v52085 as u8;
    let mut v52105: u8 = (v52104 as u64
        ^ 148 as u64 as u64) as u8;
    let mut v52106: u8 = (v52103 as u64
        & 20 as u64 as u64) as u8;
    let mut v52107: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v52108: u8 = v52107 as u8;
    let mut v52109: u8 = (v52108 as u64
        & 31 as u64 as u64) as u8;
    let mut v52110: u8 = ((v52105 as u64) << v52109 as i32)
        as u8;
    let mut v52111: u8 = ((v52110 as u64) << 1 as u64)
        as u8;
    let mut v52112: u8 = (v52111 as u64
        & 100 as u64 as u64) as u8;
    let mut v52113: u64 = v52102
        .wrapping_add(18446744072017983074 as u64 as u64);
    let mut v52114: u64 = profile_read((*s).ctx, v52113, 4 as u64);
    let mut v52115: u32 = v52114 as u32;
    let mut v52116: u32 = (v52115 as u64
        ^ 2885863498 as u64 as u64) as u32;
    let mut v52117: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v52118: u32 = v52117 as u32;
    let mut v52119: u32 = (v52116 as u64 & v52118 as u64) as u32;
    let mut v52120: u32 = ((v52119 as u64) << 1 as u64)
        as u32;
    let mut v52121: u32 = (v52120 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v52122: u32 = (v52119 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v52123: u32 = (v52122 as u64).wrapping_sub(v52121 as u64)
        as u32;
    let mut v52124: u8 = (v52099 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v52125: u8 = (v52124 as u64).wrapping_sub(v52106 as u64)
        as u8;
    let mut v52126: u8 = (v52110 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v52127: u8 = (v52126 as u64).wrapping_sub(v52112 as u64)
        as u8;
    let mut v52128: u32 = (v52123 as u64 >> 1 as u64)
        as u32;
    let mut v52129: u8 = (v52127 as u64 ^ v52125 as u64) as u8;
    let mut v52130: u8 = (v52129 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v52131: u8 = (v52130 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v52132: u32 = v52131 as u32;
    let mut v52133: u64 = v52131 as u64;
    let mut v52134: u32 = (v52132 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v52135: u32 = ((v52132 as u64) << 1 as u64)
        as u32;
    let mut v52136: u32 = (v52135 as u64
        & 500 as u64 as u64) as u32;
    let mut v52137: u32 = (v52134 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v52138: u32 = (v52137 as u64).wrapping_add(v52136 as u64)
        as u32;
    let mut v52139: u64 = v52138 as u64;
    let mut v52140: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52141: u32 = (v52128 as u64 ^ v52115 as u64) as u32;
    let mut v52142: u32 = (v52141 as u64
        ^ 2724496930 as u64 as u64) as u32;
    let mut v52143: u64 = v52133 << 2 as u64;
    let mut v52144: u64 = v52143.wrapping_add(v52140);
    profile_write((*s).ctx, v52144, 4 as u64, v52139);
    let mut v52146: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v52147: u32 = v52146 as u32;
    let mut v52148: u32 = (v52142 as u64 & v52147 as u64) as u32;
    let mut v52149: u32 = ((v52148 as u64) << 1 as u64)
        as u32;
    let mut v52150: u32 = (v52149 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v52151: u32 = (v52148 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v52152: u32 = (v52151 as u64).wrapping_sub(v52150 as u64)
        as u32;
    let mut v52153: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v52154: u32 = v52153 as u32;
    let mut v52155: u32 = (v52142 as u64 & v52154 as u64) as u32;
    let mut v52156: u32 = ((v52155 as u64) << 1 as u64)
        as u32;
    let mut v52157: u32 = (v52156 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v52158: u32 = (v52155 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v52159: u32 = (v52158 as u64).wrapping_sub(v52157 as u64)
        as u32;
    let mut v52160: u32 = (v52152 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v52161: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v52162: u32 = v52161 as u32;
    let mut v52163: u32 = (v52162 as u64
        & 31 as u64 as u64) as u32;
    let mut v52164: u32 = ((v52160 as u64) << v52163) as u32;
    let mut v52165: u32 = ((v52164 as u64) << 1 as u64)
        as u32;
    let mut v52166: u32 = (v52165 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v52167: u32 = (v52159 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v52168: u32 = (v52164 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v52169: u32 = (v52168 as u64).wrapping_sub(v52166 as u64)
        as u32;
    let mut v52170: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v52171: u32 = v52170 as u32;
    let mut v52172: u32 = (v52171 as u64
        & 31 as u64 as u64) as u32;
    let mut v52173: u32 = (v52167 as u64 >> v52172) as u32;
    let mut v52174: u32 = ((v52173 as u64) << 1 as u64)
        as u32;
    let mut v52175: u32 = (v52174 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v52176: u32 = (v52173 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v52177: u32 = (v52176 as u64).wrapping_sub(v52175 as u64)
        as u32;
    let mut v52178: u32 = (v52177 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v52179: u32 = (v52169 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v52180: u32 = (v52179 as u64 | v52178 as u64) as u32;
    let mut v52181: u32 = ((v52180 as u64) << 1 as u64)
        as u32;
    let mut v52182: u32 = (v52181 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v52183: u32 = (v52180 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v52184: u32 = (v52183 as u64).wrapping_sub(v52182 as u64)
        as u32;
    let mut v52185: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v52186: u64 = v52185 ^ (*s).v14059;
    let mut v52187: u32 = v52186 as u32;
    let mut v52188: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52189: u64 = v52143.wrapping_add(v52188);
    let mut v52190: u64 = profile_read((*s).ctx, v52189, 1 as u64);
    let mut v52191: u32 = (v52184 as u64 ^ v52187 as u64) as u32;
    let mut v52192: u32 = (v52191 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v52193: u64 = v52192 as u64;
    let mut v52194: u64 = v52190 << 2 as u64;
    let mut v52195: u64 = v52194 & 1020 as u64 as u64;
    let mut v52196: u64 = v52195.wrapping_add(v52188);
    profile_write((*s).ctx, v52196, 4 as u64, v52193);
    let mut v52198: u64 = (*s)
        .v14058
        .wrapping_add(252 as u64 as u64);
    let mut v52199: u64 = profile_read((*s).ctx, v52198, 4 as u64);
    let mut v52200: u64 = v52199 ^ (*s).v14157;
    let mut v52201: u32 = v52200 as u32;
    let mut v52202: u32 = (v52201 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v52203: u64 = v52202 as u64;
    let mut v52204: u64 = v52063
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v52204);
    let mut v52206: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v52207: u32 = (v52069 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v52208: u64 = v52143.wrapping_add(v52206);
    profile_write((*s).ctx, v52208, 4 as u64, v52203);
    let mut v52210: u64 = v52207 as i32 as u64;
    let mut v52211: u64 = v52210 << 2 as u64;
    let mut v52212: u64 = v52211.wrapping_add((*s).v61);
    let mut v52213: u64 = profile_read((*s).ctx, v52212, 4 as u64);
    let mut v52214: u64 = v52213
        & 4294967295 as u64 as u64;
    let mut v52215: u8 = ((v52214 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v52215 != 0 {
        return 270 as u32
    } else {
        (*s).v68 = 212290 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_270(mut s: *mut forward_state) -> u32 {
    let mut v52217: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v52218: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v52219: u32 = v52218 as u32;
    let mut v52220: u32 = (v52219 as u64
        & 250 as u64 as u64) as u32;
    let mut v52221: u32 = ((v52219 as u64) << 1 as u64)
        as u32;
    let mut v52222: u32 = (v52221 as u64
        & 16 as u64 as u64) as u32;
    let mut v52223: u32 = v52217 as u32;
    let mut v52224: u32 = (v52223 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v52225: u32 = (v52220 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v52226: u32 = (v52225 as u64).wrapping_sub(v52222 as u64)
        as u32;
    let mut v52227: u64 = v52224 as i32 as u64;
    let mut v52228: u32 = (v52226 as u64 >> 1 as u64)
        as u32;
    let mut v52229: u32 = (v52228 as u64
        & 127 as u64 as u64) as u32;
    let mut v52230: u32 = (v52229 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v52231: u32 = ((v52230 as u64) << 1 as u64)
        as u32;
    let mut v52232: u32 = (v52231 as u64
        & 96 as u64 as u64) as u32;
    let mut v52233: u32 = (v52230 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v52234: u32 = (v52233 as u64).wrapping_sub(v52232 as u64)
        as u32;
    let mut v52235: u32 = (v52234 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v52236: u32 = ((v52235 as u64) << 1 as u64)
        as u32;
    let mut v52237: u32 = (v52236 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v52238: u32 = (v52235 as u64).wrapping_sub(v52237 as u64)
        as u32;
    let mut v52239: u32 = (v52238 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v52240: u32 = (v52239 as u64
        ^ 428247191 as u64 as u64) as u32;
    let mut v52241: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v52242: u32 = v52241 as u32;
    let mut v52243: u32 = (v52240 as u64 & v52242 as u64) as u32;
    let mut v52244: u32 = ((v52243 as u64) << 1 as u64)
        as u32;
    let mut v52245: u32 = (v52244 as u64
        & 206 as u64 as u64) as u32;
    let mut v52246: u32 = (v52243 as u64).wrapping_sub(v52245 as u64)
        as u32;
    let mut v52247: u8 = v52246 as u8;
    let mut v52248: u8 = (v52247 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v52249: u8 = (v52248 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v52250: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v52251: u8 = v52250 as u8;
    let mut v52252: u8 = (v52251 as u64
        & 31 as u64 as u64) as u8;
    let mut v52253: u8 = (v52249 as u64 >> v52252 as i32)
        as u8;
    let mut v52254: u64 = v52227 << 3 as u64;
    let mut v52255: u64 = v52254.wrapping_add((*s).v84);
    let mut v52256: u64 = profile_read((*s).ctx, v52255, 8 as u64);
    let mut v52257: u8 = ((v52253 as u64) << 1 as u64)
        as u8;
    let mut v52258: u8 = v52239 as u8;
    let mut v52259: u8 = (v52258 as u64
        ^ 151 as u64 as u64) as u8;
    let mut v52260: u8 = (v52257 as u64
        & 20 as u64 as u64) as u8;
    let mut v52261: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v52262: u8 = v52261 as u8;
    let mut v52263: u8 = (v52262 as u64
        & 31 as u64 as u64) as u8;
    let mut v52264: u8 = ((v52259 as u64) << v52263 as i32)
        as u8;
    let mut v52265: u8 = ((v52264 as u64) << 1 as u64)
        as u8;
    let mut v52266: u8 = (v52265 as u64
        & 100 as u64 as u64) as u8;
    let mut v52267: u64 = v52256
        .wrapping_add(18446744072017983070 as u64 as u64);
    let mut v52268: u64 = profile_read((*s).ctx, v52267, 4 as u64);
    let mut v52269: u32 = v52268 as u32;
    let mut v52270: u32 = (v52269 as u64
        ^ 2885863497 as u64 as u64) as u32;
    let mut v52271: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v52272: u32 = v52271 as u32;
    let mut v52273: u32 = (v52270 as u64 & v52272 as u64) as u32;
    let mut v52274: u32 = ((v52273 as u64) << 1 as u64)
        as u32;
    let mut v52275: u32 = (v52274 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v52276: u32 = (v52273 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v52277: u32 = (v52276 as u64).wrapping_sub(v52275 as u64)
        as u32;
    let mut v52278: u8 = (v52253 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v52279: u8 = (v52278 as u64).wrapping_sub(v52260 as u64)
        as u8;
    let mut v52280: u8 = (v52264 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v52281: u8 = (v52280 as u64).wrapping_sub(v52266 as u64)
        as u8;
    let mut v52282: u32 = (v52277 as u64 >> 1 as u64)
        as u32;
    let mut v52283: u8 = (v52281 as u64 ^ v52279 as u64) as u8;
    let mut v52284: u8 = (v52283 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v52285: u8 = (v52284 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v52286: u32 = v52285 as u32;
    let mut v52287: u64 = v52285 as u64;
    let mut v52288: u32 = (v52286 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v52289: u32 = ((v52286 as u64) << 1 as u64)
        as u32;
    let mut v52290: u32 = (v52289 as u64
        & 500 as u64 as u64) as u32;
    let mut v52291: u32 = (v52288 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v52292: u32 = (v52291 as u64).wrapping_add(v52290 as u64)
        as u32;
    let mut v52293: u64 = v52292 as u64;
    let mut v52294: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52295: u32 = (v52282 as u64 ^ v52269 as u64) as u32;
    let mut v52296: u32 = (v52295 as u64
        ^ 2724496929 as u64 as u64) as u32;
    let mut v52297: u64 = v52287 << 2 as u64;
    let mut v52298: u64 = v52297.wrapping_add(v52294);
    profile_write((*s).ctx, v52298, 4 as u64, v52293);
    let mut v52300: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v52301: u32 = v52300 as u32;
    let mut v52302: u32 = (v52296 as u64 & v52301 as u64) as u32;
    let mut v52303: u32 = ((v52302 as u64) << 1 as u64)
        as u32;
    let mut v52304: u32 = (v52303 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v52305: u32 = (v52302 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v52306: u32 = (v52305 as u64).wrapping_sub(v52304 as u64)
        as u32;
    let mut v52307: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v52308: u32 = v52307 as u32;
    let mut v52309: u32 = (v52296 as u64 & v52308 as u64) as u32;
    let mut v52310: u32 = ((v52309 as u64) << 1 as u64)
        as u32;
    let mut v52311: u32 = (v52310 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v52312: u32 = (v52309 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v52313: u32 = (v52312 as u64).wrapping_sub(v52311 as u64)
        as u32;
    let mut v52314: u32 = (v52306 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v52315: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v52316: u32 = v52315 as u32;
    let mut v52317: u32 = (v52316 as u64
        & 31 as u64 as u64) as u32;
    let mut v52318: u32 = ((v52314 as u64) << v52317) as u32;
    let mut v52319: u32 = ((v52318 as u64) << 1 as u64)
        as u32;
    let mut v52320: u32 = (v52319 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v52321: u32 = (v52313 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v52322: u32 = (v52318 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v52323: u32 = (v52322 as u64).wrapping_sub(v52320 as u64)
        as u32;
    let mut v52324: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v52325: u32 = v52324 as u32;
    let mut v52326: u32 = (v52325 as u64
        & 31 as u64 as u64) as u32;
    let mut v52327: u32 = (v52321 as u64 >> v52326) as u32;
    let mut v52328: u32 = ((v52327 as u64) << 1 as u64)
        as u32;
    let mut v52329: u32 = (v52328 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v52330: u32 = (v52327 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v52331: u32 = (v52330 as u64).wrapping_sub(v52329 as u64)
        as u32;
    let mut v52332: u32 = (v52331 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v52333: u32 = (v52323 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v52334: u32 = (v52333 as u64 | v52332 as u64) as u32;
    let mut v52335: u32 = ((v52334 as u64) << 1 as u64)
        as u32;
    let mut v52336: u32 = (v52335 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v52337: u32 = (v52334 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v52338: u32 = (v52337 as u64).wrapping_sub(v52336 as u64)
        as u32;
    let mut v52339: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v52340: u64 = v52339 ^ (*s).v14059;
    let mut v52341: u32 = v52340 as u32;
    let mut v52342: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52343: u64 = v52297.wrapping_add(v52342);
    let mut v52344: u64 = profile_read((*s).ctx, v52343, 1 as u64);
    let mut v52345: u32 = (v52338 as u64 ^ v52341 as u64) as u32;
    let mut v52346: u32 = (v52345 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v52347: u64 = v52346 as u64;
    let mut v52348: u64 = v52344 << 2 as u64;
    let mut v52349: u64 = v52348 & 1020 as u64 as u64;
    let mut v52350: u64 = v52349.wrapping_add(v52342);
    profile_write((*s).ctx, v52350, 4 as u64, v52347);
    let mut v52352: u64 = (*s)
        .v14058
        .wrapping_add(240 as u64 as u64);
    let mut v52353: u64 = profile_read((*s).ctx, v52352, 4 as u64);
    let mut v52354: u64 = v52353 ^ (*s).v14157;
    let mut v52355: u32 = v52354 as u32;
    let mut v52356: u32 = (v52355 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v52357: u64 = v52356 as u64;
    let mut v52358: u64 = v52217
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v52358);
    let mut v52360: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v52361: u32 = (v52223 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v52362: u64 = v52297.wrapping_add(v52360);
    profile_write((*s).ctx, v52362, 4 as u64, v52357);
    let mut v52364: u64 = v52361 as i32 as u64;
    let mut v52365: u64 = v52364 << 2 as u64;
    let mut v52366: u64 = v52365.wrapping_add((*s).v61);
    let mut v52367: u64 = profile_read((*s).ctx, v52366, 4 as u64);
    let mut v52368: u64 = v52367
        & 4294967295 as u64 as u64;
    let mut v52369: u8 = ((v52368 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v52369 != 0 {
        return 271 as u32
    } else {
        (*s).v68 = 212442 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_271(mut s: *mut forward_state) -> u32 {
    let mut v52371: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v52372: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v52373: u32 = v52372 as u32;
    let mut v52374: u32 = (v52373 as u64
        & 251 as u64 as u64) as u32;
    let mut v52375: u32 = ((v52373 as u64) << 1 as u64)
        as u32;
    let mut v52376: u32 = (v52375 as u64
        & 18 as u64 as u64) as u32;
    let mut v52377: u32 = v52371 as u32;
    let mut v52378: u32 = (v52377 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v52379: u32 = (v52374 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v52380: u32 = (v52379 as u64).wrapping_sub(v52376 as u64)
        as u32;
    let mut v52381: u64 = v52378 as i32 as u64;
    let mut v52382: u32 = (v52380 as u64 >> 1 as u64)
        as u32;
    let mut v52383: u32 = (v52382 as u64
        & 127 as u64 as u64) as u32;
    let mut v52384: u32 = (v52383 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v52385: u32 = ((v52384 as u64) << 1 as u64)
        as u32;
    let mut v52386: u32 = (v52385 as u64
        & 96 as u64 as u64) as u32;
    let mut v52387: u32 = (v52384 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v52388: u32 = (v52387 as u64).wrapping_sub(v52386 as u64)
        as u32;
    let mut v52389: u32 = (v52388 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v52390: u32 = ((v52389 as u64) << 1 as u64)
        as u32;
    let mut v52391: u32 = (v52390 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v52392: u32 = (v52389 as u64).wrapping_sub(v52391 as u64)
        as u32;
    let mut v52393: u32 = (v52392 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v52394: u32 = (v52393 as u64
        ^ 428247190 as u64 as u64) as u32;
    let mut v52395: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v52396: u32 = v52395 as u32;
    let mut v52397: u32 = (v52394 as u64 & v52396 as u64) as u32;
    let mut v52398: u32 = ((v52397 as u64) << 1 as u64)
        as u32;
    let mut v52399: u32 = (v52398 as u64
        & 206 as u64 as u64) as u32;
    let mut v52400: u32 = (v52397 as u64).wrapping_sub(v52399 as u64)
        as u32;
    let mut v52401: u8 = v52400 as u8;
    let mut v52402: u8 = (v52401 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v52403: u8 = (v52402 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v52404: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v52405: u8 = v52404 as u8;
    let mut v52406: u8 = (v52405 as u64
        & 31 as u64 as u64) as u8;
    let mut v52407: u8 = (v52403 as u64 >> v52406 as i32)
        as u8;
    let mut v52408: u64 = v52381 << 3 as u64;
    let mut v52409: u64 = v52408.wrapping_add((*s).v84);
    let mut v52410: u64 = profile_read((*s).ctx, v52409, 8 as u64);
    let mut v52411: u8 = ((v52407 as u64) << 1 as u64)
        as u8;
    let mut v52412: u8 = v52393 as u8;
    let mut v52413: u8 = (v52412 as u64
        ^ 150 as u64 as u64) as u8;
    let mut v52414: u8 = (v52411 as u64
        & 20 as u64 as u64) as u8;
    let mut v52415: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v52416: u8 = v52415 as u8;
    let mut v52417: u8 = (v52416 as u64
        & 31 as u64 as u64) as u8;
    let mut v52418: u8 = ((v52413 as u64) << v52417 as i32)
        as u8;
    let mut v52419: u8 = ((v52418 as u64) << 1 as u64)
        as u8;
    let mut v52420: u8 = (v52419 as u64
        & 100 as u64 as u64) as u8;
    let mut v52421: u64 = v52410
        .wrapping_add(18446744072017983066 as u64 as u64);
    let mut v52422: u64 = profile_read((*s).ctx, v52421, 4 as u64);
    let mut v52423: u32 = v52422 as u32;
    let mut v52424: u32 = (v52423 as u64
        ^ 2885863496 as u64 as u64) as u32;
    let mut v52425: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v52426: u32 = v52425 as u32;
    let mut v52427: u32 = (v52424 as u64 & v52426 as u64) as u32;
    let mut v52428: u32 = ((v52427 as u64) << 1 as u64)
        as u32;
    let mut v52429: u32 = (v52428 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v52430: u32 = (v52427 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v52431: u32 = (v52430 as u64).wrapping_sub(v52429 as u64)
        as u32;
    let mut v52432: u8 = (v52407 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v52433: u8 = (v52432 as u64).wrapping_sub(v52414 as u64)
        as u8;
    let mut v52434: u8 = (v52418 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v52435: u8 = (v52434 as u64).wrapping_sub(v52420 as u64)
        as u8;
    let mut v52436: u32 = (v52431 as u64 >> 1 as u64)
        as u32;
    let mut v52437: u8 = (v52435 as u64 ^ v52433 as u64) as u8;
    let mut v52438: u8 = (v52437 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v52439: u8 = (v52438 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v52440: u32 = v52439 as u32;
    let mut v52441: u64 = v52439 as u64;
    let mut v52442: u32 = (v52440 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v52443: u32 = ((v52440 as u64) << 1 as u64)
        as u32;
    let mut v52444: u32 = (v52443 as u64
        & 500 as u64 as u64) as u32;
    let mut v52445: u32 = (v52442 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v52446: u32 = (v52445 as u64).wrapping_add(v52444 as u64)
        as u32;
    let mut v52447: u64 = v52446 as u64;
    let mut v52448: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52449: u32 = (v52436 as u64 ^ v52423 as u64) as u32;
    let mut v52450: u32 = (v52449 as u64
        ^ 2724496928 as u64 as u64) as u32;
    let mut v52451: u64 = v52441 << 2 as u64;
    let mut v52452: u64 = v52451.wrapping_add(v52448);
    profile_write((*s).ctx, v52452, 4 as u64, v52447);
    let mut v52454: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v52455: u32 = v52454 as u32;
    let mut v52456: u32 = (v52450 as u64 & v52455 as u64) as u32;
    let mut v52457: u32 = ((v52456 as u64) << 1 as u64)
        as u32;
    let mut v52458: u32 = (v52457 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v52459: u32 = (v52456 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v52460: u32 = (v52459 as u64).wrapping_sub(v52458 as u64)
        as u32;
    let mut v52461: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v52462: u32 = v52461 as u32;
    let mut v52463: u32 = (v52450 as u64 & v52462 as u64) as u32;
    let mut v52464: u32 = ((v52463 as u64) << 1 as u64)
        as u32;
    let mut v52465: u32 = (v52464 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v52466: u32 = (v52463 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v52467: u32 = (v52466 as u64).wrapping_sub(v52465 as u64)
        as u32;
    let mut v52468: u32 = (v52460 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v52469: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v52470: u32 = v52469 as u32;
    let mut v52471: u32 = (v52470 as u64
        & 31 as u64 as u64) as u32;
    let mut v52472: u32 = ((v52468 as u64) << v52471) as u32;
    let mut v52473: u32 = ((v52472 as u64) << 1 as u64)
        as u32;
    let mut v52474: u32 = (v52473 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v52475: u32 = (v52467 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v52476: u32 = (v52472 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v52477: u32 = (v52476 as u64).wrapping_sub(v52474 as u64)
        as u32;
    let mut v52478: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v52479: u32 = v52478 as u32;
    let mut v52480: u32 = (v52479 as u64
        & 31 as u64 as u64) as u32;
    let mut v52481: u32 = (v52475 as u64 >> v52480) as u32;
    let mut v52482: u32 = ((v52481 as u64) << 1 as u64)
        as u32;
    let mut v52483: u32 = (v52482 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v52484: u32 = (v52481 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v52485: u32 = (v52484 as u64).wrapping_sub(v52483 as u64)
        as u32;
    let mut v52486: u32 = (v52485 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v52487: u32 = (v52477 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v52488: u32 = (v52487 as u64 | v52486 as u64) as u32;
    let mut v52489: u32 = ((v52488 as u64) << 1 as u64)
        as u32;
    let mut v52490: u32 = (v52489 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v52491: u32 = (v52488 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v52492: u32 = (v52491 as u64).wrapping_sub(v52490 as u64)
        as u32;
    let mut v52493: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v52494: u64 = v52493 ^ (*s).v14059;
    let mut v52495: u32 = v52494 as u32;
    let mut v52496: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52497: u64 = v52451.wrapping_add(v52496);
    let mut v52498: u64 = profile_read((*s).ctx, v52497, 1 as u64);
    let mut v52499: u32 = (v52492 as u64 ^ v52495 as u64) as u32;
    let mut v52500: u32 = (v52499 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v52501: u64 = v52500 as u64;
    let mut v52502: u64 = v52498 << 2 as u64;
    let mut v52503: u64 = v52502 & 1020 as u64 as u64;
    let mut v52504: u64 = v52503.wrapping_add(v52496);
    profile_write((*s).ctx, v52504, 4 as u64, v52501);
    let mut v52506: u64 = (*s)
        .v14058
        .wrapping_add(244 as u64 as u64);
    let mut v52507: u64 = profile_read((*s).ctx, v52506, 4 as u64);
    let mut v52508: u64 = v52507 ^ (*s).v14157;
    let mut v52509: u32 = v52508 as u32;
    let mut v52510: u32 = (v52509 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v52511: u64 = v52510 as u64;
    let mut v52512: u64 = v52371
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v52512);
    let mut v52514: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v52515: u32 = (v52377 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v52516: u64 = v52451.wrapping_add(v52514);
    profile_write((*s).ctx, v52516, 4 as u64, v52511);
    let mut v52518: u64 = v52515 as i32 as u64;
    let mut v52519: u64 = v52518 << 2 as u64;
    let mut v52520: u64 = v52519.wrapping_add((*s).v61);
    let mut v52521: u64 = profile_read((*s).ctx, v52520, 4 as u64);
    let mut v52522: u64 = v52521
        & 4294967295 as u64 as u64;
    let mut v52523: u8 = ((v52522 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v52523 != 0 {
        return 272 as u32
    } else {
        (*s).v68 = 212594 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_272(mut s: *mut forward_state) -> u32 {
    let mut v52525: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v52526: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v52527: u32 = v52526 as u32;
    let mut v52528: u32 = (v52527 as u64
        & 252 as u64 as u64) as u32;
    let mut v52529: u32 = ((v52527 as u64) << 1 as u64)
        as u32;
    let mut v52530: u32 = (v52529 as u64
        & 24 as u64 as u64) as u32;
    let mut v52531: u32 = v52525 as u32;
    let mut v52532: u32 = (v52531 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v52533: u32 = (v52528 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v52534: u32 = (v52533 as u64).wrapping_sub(v52530 as u64)
        as u32;
    let mut v52535: u64 = v52532 as i32 as u64;
    let mut v52536: u32 = (v52534 as u64 >> 1 as u64)
        as u32;
    let mut v52537: u32 = (v52536 as u64
        & 126 as u64 as u64) as u32;
    let mut v52538: u32 = (v52537 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v52539: u32 = ((v52538 as u64) << 1 as u64)
        as u32;
    let mut v52540: u32 = (v52539 as u64
        & 96 as u64 as u64) as u32;
    let mut v52541: u32 = (v52538 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v52542: u32 = (v52541 as u64).wrapping_sub(v52540 as u64)
        as u32;
    let mut v52543: u32 = (v52542 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v52544: u32 = ((v52543 as u64) << 1 as u64)
        as u32;
    let mut v52545: u32 = (v52544 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v52546: u32 = (v52543 as u64).wrapping_sub(v52545 as u64)
        as u32;
    let mut v52547: u32 = (v52546 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v52548: u32 = (v52547 as u64
        ^ 428247185 as u64 as u64) as u32;
    let mut v52549: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v52550: u32 = v52549 as u32;
    let mut v52551: u32 = (v52548 as u64 & v52550 as u64) as u32;
    let mut v52552: u32 = ((v52551 as u64) << 1 as u64)
        as u32;
    let mut v52553: u32 = (v52552 as u64
        & 206 as u64 as u64) as u32;
    let mut v52554: u32 = (v52551 as u64).wrapping_sub(v52553 as u64)
        as u32;
    let mut v52555: u8 = v52554 as u8;
    let mut v52556: u8 = (v52555 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v52557: u8 = (v52556 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v52558: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v52559: u8 = v52558 as u8;
    let mut v52560: u8 = (v52559 as u64
        & 31 as u64 as u64) as u8;
    let mut v52561: u8 = (v52557 as u64 >> v52560 as i32)
        as u8;
    let mut v52562: u64 = v52535 << 3 as u64;
    let mut v52563: u64 = v52562.wrapping_add((*s).v84);
    let mut v52564: u64 = profile_read((*s).ctx, v52563, 8 as u64);
    let mut v52565: u8 = ((v52561 as u64) << 1 as u64)
        as u8;
    let mut v52566: u8 = v52547 as u8;
    let mut v52567: u8 = (v52566 as u64
        ^ 145 as u64 as u64) as u8;
    let mut v52568: u8 = (v52565 as u64
        & 20 as u64 as u64) as u8;
    let mut v52569: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v52570: u8 = v52569 as u8;
    let mut v52571: u8 = (v52570 as u64
        & 31 as u64 as u64) as u8;
    let mut v52572: u8 = ((v52567 as u64) << v52571 as i32)
        as u8;
    let mut v52573: u8 = ((v52572 as u64) << 1 as u64)
        as u8;
    let mut v52574: u8 = (v52573 as u64
        & 100 as u64 as u64) as u8;
    let mut v52575: u64 = v52564
        .wrapping_add(18446744072017983062 as u64 as u64);
    let mut v52576: u64 = profile_read((*s).ctx, v52575, 4 as u64);
    let mut v52577: u32 = v52576 as u32;
    let mut v52578: u32 = (v52577 as u64
        ^ 2885863503 as u64 as u64) as u32;
    let mut v52579: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v52580: u32 = v52579 as u32;
    let mut v52581: u32 = (v52578 as u64 & v52580 as u64) as u32;
    let mut v52582: u32 = ((v52581 as u64) << 1 as u64)
        as u32;
    let mut v52583: u32 = (v52582 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v52584: u32 = (v52581 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v52585: u32 = (v52584 as u64).wrapping_sub(v52583 as u64)
        as u32;
    let mut v52586: u8 = (v52561 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v52587: u8 = (v52586 as u64).wrapping_sub(v52568 as u64)
        as u8;
    let mut v52588: u8 = (v52572 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v52589: u8 = (v52588 as u64).wrapping_sub(v52574 as u64)
        as u8;
    let mut v52590: u32 = (v52585 as u64 >> 1 as u64)
        as u32;
    let mut v52591: u8 = (v52589 as u64 ^ v52587 as u64) as u8;
    let mut v52592: u8 = (v52591 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v52593: u8 = (v52592 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v52594: u32 = v52593 as u32;
    let mut v52595: u64 = v52593 as u64;
    let mut v52596: u32 = (v52594 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v52597: u32 = ((v52594 as u64) << 1 as u64)
        as u32;
    let mut v52598: u32 = (v52597 as u64
        & 500 as u64 as u64) as u32;
    let mut v52599: u32 = (v52596 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v52600: u32 = (v52599 as u64).wrapping_add(v52598 as u64)
        as u32;
    let mut v52601: u64 = v52600 as u64;
    let mut v52602: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52603: u32 = (v52590 as u64 ^ v52577 as u64) as u32;
    let mut v52604: u32 = (v52603 as u64
        ^ 2724496935 as u64 as u64) as u32;
    let mut v52605: u64 = v52595 << 2 as u64;
    let mut v52606: u64 = v52605.wrapping_add(v52602);
    profile_write((*s).ctx, v52606, 4 as u64, v52601);
    let mut v52608: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v52609: u32 = v52608 as u32;
    let mut v52610: u32 = (v52604 as u64 & v52609 as u64) as u32;
    let mut v52611: u32 = ((v52610 as u64) << 1 as u64)
        as u32;
    let mut v52612: u32 = (v52611 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v52613: u32 = (v52610 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v52614: u32 = (v52613 as u64).wrapping_sub(v52612 as u64)
        as u32;
    let mut v52615: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v52616: u32 = v52615 as u32;
    let mut v52617: u32 = (v52604 as u64 & v52616 as u64) as u32;
    let mut v52618: u32 = ((v52617 as u64) << 1 as u64)
        as u32;
    let mut v52619: u32 = (v52618 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v52620: u32 = (v52617 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v52621: u32 = (v52620 as u64).wrapping_sub(v52619 as u64)
        as u32;
    let mut v52622: u32 = (v52614 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v52623: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v52624: u32 = v52623 as u32;
    let mut v52625: u32 = (v52624 as u64
        & 31 as u64 as u64) as u32;
    let mut v52626: u32 = ((v52622 as u64) << v52625) as u32;
    let mut v52627: u32 = ((v52626 as u64) << 1 as u64)
        as u32;
    let mut v52628: u32 = (v52627 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v52629: u32 = (v52621 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v52630: u32 = (v52626 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v52631: u32 = (v52630 as u64).wrapping_sub(v52628 as u64)
        as u32;
    let mut v52632: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v52633: u32 = v52632 as u32;
    let mut v52634: u32 = (v52633 as u64
        & 31 as u64 as u64) as u32;
    let mut v52635: u32 = (v52629 as u64 >> v52634) as u32;
    let mut v52636: u32 = ((v52635 as u64) << 1 as u64)
        as u32;
    let mut v52637: u32 = (v52636 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v52638: u32 = (v52635 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v52639: u32 = (v52638 as u64).wrapping_sub(v52637 as u64)
        as u32;
    let mut v52640: u32 = (v52639 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v52641: u32 = (v52631 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v52642: u32 = (v52641 as u64 | v52640 as u64) as u32;
    let mut v52643: u32 = ((v52642 as u64) << 1 as u64)
        as u32;
    let mut v52644: u32 = (v52643 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v52645: u32 = (v52642 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v52646: u32 = (v52645 as u64).wrapping_sub(v52644 as u64)
        as u32;
    let mut v52647: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v52648: u64 = v52647 ^ (*s).v14059;
    let mut v52649: u32 = v52648 as u32;
    let mut v52650: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52651: u64 = v52605.wrapping_add(v52650);
    let mut v52652: u64 = profile_read((*s).ctx, v52651, 1 as u64);
    let mut v52653: u32 = (v52646 as u64 ^ v52649 as u64) as u32;
    let mut v52654: u32 = (v52653 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v52655: u64 = v52654 as u64;
    let mut v52656: u64 = v52652 << 2 as u64;
    let mut v52657: u64 = v52656 & 1020 as u64 as u64;
    let mut v52658: u64 = v52657.wrapping_add(v52650);
    profile_write((*s).ctx, v52658, 4 as u64, v52655);
    let mut v52660: u64 = (*s)
        .v14058
        .wrapping_add(232 as u64 as u64);
    let mut v52661: u64 = profile_read((*s).ctx, v52660, 4 as u64);
    let mut v52662: u64 = v52661 ^ (*s).v14157;
    let mut v52663: u32 = v52662 as u32;
    let mut v52664: u32 = (v52663 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v52665: u64 = v52664 as u64;
    let mut v52666: u64 = v52525
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v52666);
    let mut v52668: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v52669: u32 = (v52531 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v52670: u64 = v52605.wrapping_add(v52668);
    profile_write((*s).ctx, v52670, 4 as u64, v52665);
    let mut v52672: u64 = v52669 as i32 as u64;
    let mut v52673: u64 = v52672 << 2 as u64;
    let mut v52674: u64 = v52673.wrapping_add((*s).v61);
    let mut v52675: u64 = profile_read((*s).ctx, v52674, 4 as u64);
    let mut v52676: u64 = v52675
        & 4294967295 as u64 as u64;
    let mut v52677: u8 = ((v52676 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v52677 != 0 {
        return 273 as u32
    } else {
        (*s).v68 = 212746 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_273(mut s: *mut forward_state) -> u32 {
    let mut v52679: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v52680: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v52681: u32 = v52680 as u32;
    let mut v52682: u32 = (v52681 as u64
        & 253 as u64 as u64) as u32;
    let mut v52683: u32 = ((v52681 as u64) << 1 as u64)
        as u32;
    let mut v52684: u32 = (v52683 as u64
        & 26 as u64 as u64) as u32;
    let mut v52685: u32 = v52679 as u32;
    let mut v52686: u32 = (v52685 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v52687: u32 = (v52682 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v52688: u32 = (v52687 as u64).wrapping_sub(v52684 as u64)
        as u32;
    let mut v52689: u64 = v52686 as i32 as u64;
    let mut v52690: u32 = (v52688 as u64 >> 1 as u64)
        as u32;
    let mut v52691: u32 = (v52690 as u64
        & 127 as u64 as u64) as u32;
    let mut v52692: u32 = (v52691 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v52693: u32 = ((v52692 as u64) << 1 as u64)
        as u32;
    let mut v52694: u32 = (v52693 as u64
        & 96 as u64 as u64) as u32;
    let mut v52695: u32 = (v52692 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v52696: u32 = (v52695 as u64).wrapping_sub(v52694 as u64)
        as u32;
    let mut v52697: u32 = (v52696 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v52698: u32 = ((v52697 as u64) << 1 as u64)
        as u32;
    let mut v52699: u32 = (v52698 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v52700: u32 = (v52697 as u64).wrapping_sub(v52699 as u64)
        as u32;
    let mut v52701: u32 = (v52700 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v52702: u32 = (v52701 as u64
        ^ 428247184 as u64 as u64) as u32;
    let mut v52703: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v52704: u32 = v52703 as u32;
    let mut v52705: u32 = (v52702 as u64 & v52704 as u64) as u32;
    let mut v52706: u32 = ((v52705 as u64) << 1 as u64)
        as u32;
    let mut v52707: u32 = (v52706 as u64
        & 206 as u64 as u64) as u32;
    let mut v52708: u32 = (v52705 as u64).wrapping_sub(v52707 as u64)
        as u32;
    let mut v52709: u8 = v52708 as u8;
    let mut v52710: u8 = (v52709 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v52711: u8 = (v52710 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v52712: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v52713: u8 = v52712 as u8;
    let mut v52714: u8 = (v52713 as u64
        & 31 as u64 as u64) as u8;
    let mut v52715: u8 = (v52711 as u64 >> v52714 as i32)
        as u8;
    let mut v52716: u64 = v52689 << 3 as u64;
    let mut v52717: u64 = v52716.wrapping_add((*s).v84);
    let mut v52718: u64 = profile_read((*s).ctx, v52717, 8 as u64);
    let mut v52719: u8 = ((v52715 as u64) << 1 as u64)
        as u8;
    let mut v52720: u8 = v52701 as u8;
    let mut v52721: u8 = (v52720 as u64
        ^ 144 as u64 as u64) as u8;
    let mut v52722: u8 = (v52719 as u64
        & 20 as u64 as u64) as u8;
    let mut v52723: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v52724: u8 = v52723 as u8;
    let mut v52725: u8 = (v52724 as u64
        & 31 as u64 as u64) as u8;
    let mut v52726: u8 = ((v52721 as u64) << v52725 as i32)
        as u8;
    let mut v52727: u8 = ((v52726 as u64) << 1 as u64)
        as u8;
    let mut v52728: u8 = (v52727 as u64
        & 100 as u64 as u64) as u8;
    let mut v52729: u64 = v52718
        .wrapping_add(18446744072017983058 as u64 as u64);
    let mut v52730: u64 = profile_read((*s).ctx, v52729, 4 as u64);
    let mut v52731: u32 = v52730 as u32;
    let mut v52732: u32 = (v52731 as u64
        ^ 2885863502 as u64 as u64) as u32;
    let mut v52733: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v52734: u32 = v52733 as u32;
    let mut v52735: u32 = (v52732 as u64 & v52734 as u64) as u32;
    let mut v52736: u32 = ((v52735 as u64) << 1 as u64)
        as u32;
    let mut v52737: u32 = (v52736 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v52738: u32 = (v52735 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v52739: u32 = (v52738 as u64).wrapping_sub(v52737 as u64)
        as u32;
    let mut v52740: u8 = (v52715 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v52741: u8 = (v52740 as u64).wrapping_sub(v52722 as u64)
        as u8;
    let mut v52742: u8 = (v52726 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v52743: u8 = (v52742 as u64).wrapping_sub(v52728 as u64)
        as u8;
    let mut v52744: u32 = (v52739 as u64 >> 1 as u64)
        as u32;
    let mut v52745: u8 = (v52743 as u64 ^ v52741 as u64) as u8;
    let mut v52746: u8 = (v52745 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v52747: u8 = (v52746 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v52748: u32 = v52747 as u32;
    let mut v52749: u64 = v52747 as u64;
    let mut v52750: u32 = (v52748 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v52751: u32 = ((v52748 as u64) << 1 as u64)
        as u32;
    let mut v52752: u32 = (v52751 as u64
        & 500 as u64 as u64) as u32;
    let mut v52753: u32 = (v52750 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v52754: u32 = (v52753 as u64).wrapping_add(v52752 as u64)
        as u32;
    let mut v52755: u64 = v52754 as u64;
    let mut v52756: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52757: u32 = (v52744 as u64 ^ v52731 as u64) as u32;
    let mut v52758: u32 = (v52757 as u64
        ^ 2724496934 as u64 as u64) as u32;
    let mut v52759: u64 = v52749 << 2 as u64;
    let mut v52760: u64 = v52759.wrapping_add(v52756);
    profile_write((*s).ctx, v52760, 4 as u64, v52755);
    let mut v52762: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v52763: u32 = v52762 as u32;
    let mut v52764: u32 = (v52758 as u64 & v52763 as u64) as u32;
    let mut v52765: u32 = ((v52764 as u64) << 1 as u64)
        as u32;
    let mut v52766: u32 = (v52765 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v52767: u32 = (v52764 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v52768: u32 = (v52767 as u64).wrapping_sub(v52766 as u64)
        as u32;
    let mut v52769: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v52770: u32 = v52769 as u32;
    let mut v52771: u32 = (v52758 as u64 & v52770 as u64) as u32;
    let mut v52772: u32 = ((v52771 as u64) << 1 as u64)
        as u32;
    let mut v52773: u32 = (v52772 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v52774: u32 = (v52771 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v52775: u32 = (v52774 as u64).wrapping_sub(v52773 as u64)
        as u32;
    let mut v52776: u32 = (v52768 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v52777: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v52778: u32 = v52777 as u32;
    let mut v52779: u32 = (v52778 as u64
        & 31 as u64 as u64) as u32;
    let mut v52780: u32 = ((v52776 as u64) << v52779) as u32;
    let mut v52781: u32 = ((v52780 as u64) << 1 as u64)
        as u32;
    let mut v52782: u32 = (v52781 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v52783: u32 = (v52775 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v52784: u32 = (v52780 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v52785: u32 = (v52784 as u64).wrapping_sub(v52782 as u64)
        as u32;
    let mut v52786: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v52787: u32 = v52786 as u32;
    let mut v52788: u32 = (v52787 as u64
        & 31 as u64 as u64) as u32;
    let mut v52789: u32 = (v52783 as u64 >> v52788) as u32;
    let mut v52790: u32 = ((v52789 as u64) << 1 as u64)
        as u32;
    let mut v52791: u32 = (v52790 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v52792: u32 = (v52789 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v52793: u32 = (v52792 as u64).wrapping_sub(v52791 as u64)
        as u32;
    let mut v52794: u32 = (v52793 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v52795: u32 = (v52785 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v52796: u32 = (v52795 as u64 | v52794 as u64) as u32;
    let mut v52797: u32 = ((v52796 as u64) << 1 as u64)
        as u32;
    let mut v52798: u32 = (v52797 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v52799: u32 = (v52796 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v52800: u32 = (v52799 as u64).wrapping_sub(v52798 as u64)
        as u32;
    let mut v52801: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v52802: u64 = v52801 ^ (*s).v14059;
    let mut v52803: u32 = v52802 as u32;
    let mut v52804: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52805: u64 = v52759.wrapping_add(v52804);
    let mut v52806: u64 = profile_read((*s).ctx, v52805, 1 as u64);
    let mut v52807: u32 = (v52800 as u64 ^ v52803 as u64) as u32;
    let mut v52808: u32 = (v52807 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v52809: u64 = v52808 as u64;
    let mut v52810: u64 = v52806 << 2 as u64;
    let mut v52811: u64 = v52810 & 1020 as u64 as u64;
    let mut v52812: u64 = v52811.wrapping_add(v52804);
    profile_write((*s).ctx, v52812, 4 as u64, v52809);
    let mut v52814: u64 = (*s)
        .v14058
        .wrapping_add(236 as u64 as u64);
    let mut v52815: u64 = profile_read((*s).ctx, v52814, 4 as u64);
    let mut v52816: u64 = v52815 ^ (*s).v14157;
    let mut v52817: u32 = v52816 as u32;
    let mut v52818: u32 = (v52817 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v52819: u64 = v52818 as u64;
    let mut v52820: u64 = v52679
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v52820);
    let mut v52822: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v52823: u32 = (v52685 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v52824: u64 = v52759.wrapping_add(v52822);
    profile_write((*s).ctx, v52824, 4 as u64, v52819);
    let mut v52826: u64 = v52823 as i32 as u64;
    let mut v52827: u64 = v52826 << 2 as u64;
    let mut v52828: u64 = v52827.wrapping_add((*s).v61);
    let mut v52829: u64 = profile_read((*s).ctx, v52828, 4 as u64);
    let mut v52830: u64 = v52829
        & 4294967295 as u64 as u64;
    let mut v52831: u8 = ((v52830 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v52831 != 0 {
        return 274 as u32
    } else {
        (*s).v68 = 212898 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_274(mut s: *mut forward_state) -> u32 {
    let mut v52833: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v52834: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v52835: u32 = v52834 as u32;
    let mut v52836: u32 = (v52835 as u64
        & 254 as u64 as u64) as u32;
    let mut v52837: u32 = ((v52835 as u64) << 1 as u64)
        as u32;
    let mut v52838: u32 = (v52837 as u64
        & 24 as u64 as u64) as u32;
    let mut v52839: u32 = v52833 as u32;
    let mut v52840: u32 = (v52839 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v52841: u32 = (v52836 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v52842: u32 = (v52841 as u64).wrapping_sub(v52838 as u64)
        as u32;
    let mut v52843: u64 = v52840 as i32 as u64;
    let mut v52844: u32 = (v52842 as u64 >> 1 as u64)
        as u32;
    let mut v52845: u32 = (v52844 as u64
        & 127 as u64 as u64) as u32;
    let mut v52846: u32 = (v52845 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v52847: u32 = ((v52846 as u64) << 1 as u64)
        as u32;
    let mut v52848: u32 = (v52847 as u64
        & 96 as u64 as u64) as u32;
    let mut v52849: u32 = (v52846 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v52850: u32 = (v52849 as u64).wrapping_sub(v52848 as u64)
        as u32;
    let mut v52851: u32 = (v52850 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v52852: u32 = ((v52851 as u64) << 1 as u64)
        as u32;
    let mut v52853: u32 = (v52852 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v52854: u32 = (v52851 as u64).wrapping_sub(v52853 as u64)
        as u32;
    let mut v52855: u32 = (v52854 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v52856: u32 = (v52855 as u64
        ^ 428247187 as u64 as u64) as u32;
    let mut v52857: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v52858: u32 = v52857 as u32;
    let mut v52859: u32 = (v52856 as u64 & v52858 as u64) as u32;
    let mut v52860: u32 = ((v52859 as u64) << 1 as u64)
        as u32;
    let mut v52861: u32 = (v52860 as u64
        & 206 as u64 as u64) as u32;
    let mut v52862: u32 = (v52859 as u64).wrapping_sub(v52861 as u64)
        as u32;
    let mut v52863: u8 = v52862 as u8;
    let mut v52864: u8 = (v52863 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v52865: u8 = (v52864 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v52866: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v52867: u8 = v52866 as u8;
    let mut v52868: u8 = (v52867 as u64
        & 31 as u64 as u64) as u8;
    let mut v52869: u8 = (v52865 as u64 >> v52868 as i32)
        as u8;
    let mut v52870: u64 = v52843 << 3 as u64;
    let mut v52871: u64 = v52870.wrapping_add((*s).v84);
    let mut v52872: u64 = profile_read((*s).ctx, v52871, 8 as u64);
    let mut v52873: u8 = ((v52869 as u64) << 1 as u64)
        as u8;
    let mut v52874: u8 = v52855 as u8;
    let mut v52875: u8 = (v52874 as u64
        ^ 147 as u64 as u64) as u8;
    let mut v52876: u8 = (v52873 as u64
        & 20 as u64 as u64) as u8;
    let mut v52877: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v52878: u8 = v52877 as u8;
    let mut v52879: u8 = (v52878 as u64
        & 31 as u64 as u64) as u8;
    let mut v52880: u8 = ((v52875 as u64) << v52879 as i32)
        as u8;
    let mut v52881: u8 = ((v52880 as u64) << 1 as u64)
        as u8;
    let mut v52882: u8 = (v52881 as u64
        & 100 as u64 as u64) as u8;
    let mut v52883: u64 = v52872
        .wrapping_add(18446744072017983054 as u64 as u64);
    let mut v52884: u64 = profile_read((*s).ctx, v52883, 4 as u64);
    let mut v52885: u32 = v52884 as u32;
    let mut v52886: u32 = (v52885 as u64
        ^ 2885863501 as u64 as u64) as u32;
    let mut v52887: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v52888: u32 = v52887 as u32;
    let mut v52889: u32 = (v52886 as u64 & v52888 as u64) as u32;
    let mut v52890: u32 = ((v52889 as u64) << 1 as u64)
        as u32;
    let mut v52891: u32 = (v52890 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v52892: u32 = (v52889 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v52893: u32 = (v52892 as u64).wrapping_sub(v52891 as u64)
        as u32;
    let mut v52894: u8 = (v52869 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v52895: u8 = (v52894 as u64).wrapping_sub(v52876 as u64)
        as u8;
    let mut v52896: u8 = (v52880 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v52897: u8 = (v52896 as u64).wrapping_sub(v52882 as u64)
        as u8;
    let mut v52898: u32 = (v52893 as u64 >> 1 as u64)
        as u32;
    let mut v52899: u8 = (v52897 as u64 ^ v52895 as u64) as u8;
    let mut v52900: u8 = (v52899 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v52901: u8 = (v52900 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v52902: u32 = v52901 as u32;
    let mut v52903: u64 = v52901 as u64;
    let mut v52904: u32 = (v52902 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v52905: u32 = ((v52902 as u64) << 1 as u64)
        as u32;
    let mut v52906: u32 = (v52905 as u64
        & 500 as u64 as u64) as u32;
    let mut v52907: u32 = (v52904 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v52908: u32 = (v52907 as u64).wrapping_add(v52906 as u64)
        as u32;
    let mut v52909: u64 = v52908 as u64;
    let mut v52910: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52911: u32 = (v52898 as u64 ^ v52885 as u64) as u32;
    let mut v52912: u32 = (v52911 as u64
        ^ 2724496933 as u64 as u64) as u32;
    let mut v52913: u64 = v52903 << 2 as u64;
    let mut v52914: u64 = v52913.wrapping_add(v52910);
    profile_write((*s).ctx, v52914, 4 as u64, v52909);
    let mut v52916: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v52917: u32 = v52916 as u32;
    let mut v52918: u32 = (v52912 as u64 & v52917 as u64) as u32;
    let mut v52919: u32 = ((v52918 as u64) << 1 as u64)
        as u32;
    let mut v52920: u32 = (v52919 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v52921: u32 = (v52918 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v52922: u32 = (v52921 as u64).wrapping_sub(v52920 as u64)
        as u32;
    let mut v52923: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v52924: u32 = v52923 as u32;
    let mut v52925: u32 = (v52912 as u64 & v52924 as u64) as u32;
    let mut v52926: u32 = ((v52925 as u64) << 1 as u64)
        as u32;
    let mut v52927: u32 = (v52926 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v52928: u32 = (v52925 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v52929: u32 = (v52928 as u64).wrapping_sub(v52927 as u64)
        as u32;
    let mut v52930: u32 = (v52922 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v52931: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v52932: u32 = v52931 as u32;
    let mut v52933: u32 = (v52932 as u64
        & 31 as u64 as u64) as u32;
    let mut v52934: u32 = ((v52930 as u64) << v52933) as u32;
    let mut v52935: u32 = ((v52934 as u64) << 1 as u64)
        as u32;
    let mut v52936: u32 = (v52935 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v52937: u32 = (v52929 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v52938: u32 = (v52934 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v52939: u32 = (v52938 as u64).wrapping_sub(v52936 as u64)
        as u32;
    let mut v52940: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v52941: u32 = v52940 as u32;
    let mut v52942: u32 = (v52941 as u64
        & 31 as u64 as u64) as u32;
    let mut v52943: u32 = (v52937 as u64 >> v52942) as u32;
    let mut v52944: u32 = ((v52943 as u64) << 1 as u64)
        as u32;
    let mut v52945: u32 = (v52944 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v52946: u32 = (v52943 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v52947: u32 = (v52946 as u64).wrapping_sub(v52945 as u64)
        as u32;
    let mut v52948: u32 = (v52947 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v52949: u32 = (v52939 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v52950: u32 = (v52949 as u64 | v52948 as u64) as u32;
    let mut v52951: u32 = ((v52950 as u64) << 1 as u64)
        as u32;
    let mut v52952: u32 = (v52951 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v52953: u32 = (v52950 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v52954: u32 = (v52953 as u64).wrapping_sub(v52952 as u64)
        as u32;
    let mut v52955: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v52956: u64 = v52955 ^ (*s).v14059;
    let mut v52957: u32 = v52956 as u32;
    let mut v52958: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v52959: u64 = v52913.wrapping_add(v52958);
    let mut v52960: u64 = profile_read((*s).ctx, v52959, 1 as u64);
    let mut v52961: u32 = (v52954 as u64 ^ v52957 as u64) as u32;
    let mut v52962: u32 = (v52961 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v52963: u64 = v52962 as u64;
    let mut v52964: u64 = v52960 << 2 as u64;
    let mut v52965: u64 = v52964 & 1020 as u64 as u64;
    let mut v52966: u64 = v52965.wrapping_add(v52958);
    profile_write((*s).ctx, v52966, 4 as u64, v52963);
    let mut v52968: u64 = (*s)
        .v14058
        .wrapping_add(224 as u64 as u64);
    let mut v52969: u64 = profile_read((*s).ctx, v52968, 4 as u64);
    let mut v52970: u64 = v52969 ^ (*s).v14157;
    let mut v52971: u32 = v52970 as u32;
    let mut v52972: u32 = (v52971 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v52973: u64 = v52972 as u64;
    let mut v52974: u64 = v52833
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v52974);
    let mut v52976: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v52977: u32 = (v52839 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v52978: u64 = v52913.wrapping_add(v52976);
    profile_write((*s).ctx, v52978, 4 as u64, v52973);
    let mut v52980: u64 = v52977 as i32 as u64;
    let mut v52981: u64 = v52980 << 2 as u64;
    let mut v52982: u64 = v52981.wrapping_add((*s).v61);
    let mut v52983: u64 = profile_read((*s).ctx, v52982, 4 as u64);
    let mut v52984: u64 = v52983
        & 4294967295 as u64 as u64;
    let mut v52985: u8 = ((v52984 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v52985 != 0 {
        return 275 as u32
    } else {
        (*s).v68 = 213050 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_275(mut s: *mut forward_state) -> u32 {
    let mut v52987: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v52988: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v52989: u32 = v52988 as u32;
    let mut v52990: u32 = ((v52989 as u64) << 1 as u64)
        as u32;
    let mut v52991: u32 = (v52990 as u64
        & 26 as u64 as u64) as u32;
    let mut v52992: u32 = v52987 as u32;
    let mut v52993: u32 = (v52992 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v52994: u32 = (v52989 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v52995: u32 = (v52994 as u64).wrapping_sub(v52991 as u64)
        as u32;
    let mut v52996: u64 = v52993 as i32 as u64;
    let mut v52997: u32 = (v52995 as u64 >> 1 as u64)
        as u32;
    let mut v52998: u32 = (v52997 as u64
        & 127 as u64 as u64) as u32;
    let mut v52999: u32 = (v52998 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v53000: u32 = ((v52999 as u64) << 1 as u64)
        as u32;
    let mut v53001: u32 = (v53000 as u64
        & 96 as u64 as u64) as u32;
    let mut v53002: u32 = (v52999 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v53003: u32 = (v53002 as u64).wrapping_sub(v53001 as u64)
        as u32;
    let mut v53004: u32 = (v53003 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v53005: u32 = ((v53004 as u64) << 1 as u64)
        as u32;
    let mut v53006: u32 = (v53005 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v53007: u32 = (v53004 as u64).wrapping_sub(v53006 as u64)
        as u32;
    let mut v53008: u32 = (v53007 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v53009: u32 = (v53008 as u64
        ^ 428247186 as u64 as u64) as u32;
    let mut v53010: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v53011: u32 = v53010 as u32;
    let mut v53012: u32 = (v53009 as u64 & v53011 as u64) as u32;
    let mut v53013: u32 = ((v53012 as u64) << 1 as u64)
        as u32;
    let mut v53014: u32 = (v53013 as u64
        & 206 as u64 as u64) as u32;
    let mut v53015: u32 = (v53012 as u64).wrapping_sub(v53014 as u64)
        as u32;
    let mut v53016: u8 = v53015 as u8;
    let mut v53017: u8 = (v53016 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v53018: u8 = (v53017 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v53019: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v53020: u8 = v53019 as u8;
    let mut v53021: u8 = (v53020 as u64
        & 31 as u64 as u64) as u8;
    let mut v53022: u8 = (v53018 as u64 >> v53021 as i32)
        as u8;
    let mut v53023: u64 = v52996 << 3 as u64;
    let mut v53024: u64 = v53023.wrapping_add((*s).v84);
    let mut v53025: u64 = profile_read((*s).ctx, v53024, 8 as u64);
    let mut v53026: u8 = ((v53022 as u64) << 1 as u64)
        as u8;
    let mut v53027: u8 = v53008 as u8;
    let mut v53028: u8 = (v53027 as u64
        ^ 146 as u64 as u64) as u8;
    let mut v53029: u8 = (v53026 as u64
        & 20 as u64 as u64) as u8;
    let mut v53030: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v53031: u8 = v53030 as u8;
    let mut v53032: u8 = (v53031 as u64
        & 31 as u64 as u64) as u8;
    let mut v53033: u8 = ((v53028 as u64) << v53032 as i32)
        as u8;
    let mut v53034: u8 = ((v53033 as u64) << 1 as u64)
        as u8;
    let mut v53035: u8 = (v53034 as u64
        & 100 as u64 as u64) as u8;
    let mut v53036: u64 = v53025
        .wrapping_add(18446744072017983050 as u64 as u64);
    let mut v53037: u64 = profile_read((*s).ctx, v53036, 4 as u64);
    let mut v53038: u32 = v53037 as u32;
    let mut v53039: u32 = (v53038 as u64
        ^ 2885863500 as u64 as u64) as u32;
    let mut v53040: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v53041: u32 = v53040 as u32;
    let mut v53042: u32 = (v53039 as u64 & v53041 as u64) as u32;
    let mut v53043: u32 = ((v53042 as u64) << 1 as u64)
        as u32;
    let mut v53044: u32 = (v53043 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v53045: u32 = (v53042 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v53046: u32 = (v53045 as u64).wrapping_sub(v53044 as u64)
        as u32;
    let mut v53047: u8 = (v53022 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v53048: u8 = (v53047 as u64).wrapping_sub(v53029 as u64)
        as u8;
    let mut v53049: u8 = (v53033 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v53050: u8 = (v53049 as u64).wrapping_sub(v53035 as u64)
        as u8;
    let mut v53051: u32 = (v53046 as u64 >> 1 as u64)
        as u32;
    let mut v53052: u8 = (v53050 as u64 ^ v53048 as u64) as u8;
    let mut v53053: u8 = (v53052 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v53054: u8 = (v53053 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v53055: u32 = v53054 as u32;
    let mut v53056: u64 = v53054 as u64;
    let mut v53057: u32 = (v53055 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v53058: u32 = ((v53055 as u64) << 1 as u64)
        as u32;
    let mut v53059: u32 = (v53058 as u64
        & 500 as u64 as u64) as u32;
    let mut v53060: u32 = (v53057 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v53061: u32 = (v53060 as u64).wrapping_add(v53059 as u64)
        as u32;
    let mut v53062: u64 = v53061 as u64;
    let mut v53063: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v53064: u32 = (v53051 as u64 ^ v53038 as u64) as u32;
    let mut v53065: u32 = (v53064 as u64
        ^ 2724496932 as u64 as u64) as u32;
    let mut v53066: u64 = v53056 << 2 as u64;
    let mut v53067: u64 = v53066.wrapping_add(v53063);
    profile_write((*s).ctx, v53067, 4 as u64, v53062);
    let mut v53069: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v53070: u32 = v53069 as u32;
    let mut v53071: u32 = (v53065 as u64 & v53070 as u64) as u32;
    let mut v53072: u32 = ((v53071 as u64) << 1 as u64)
        as u32;
    let mut v53073: u32 = (v53072 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v53074: u32 = (v53071 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v53075: u32 = (v53074 as u64).wrapping_sub(v53073 as u64)
        as u32;
    let mut v53076: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v53077: u32 = v53076 as u32;
    let mut v53078: u32 = (v53065 as u64 & v53077 as u64) as u32;
    let mut v53079: u32 = ((v53078 as u64) << 1 as u64)
        as u32;
    let mut v53080: u32 = (v53079 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v53081: u32 = (v53078 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v53082: u32 = (v53081 as u64).wrapping_sub(v53080 as u64)
        as u32;
    let mut v53083: u32 = (v53075 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v53084: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v53085: u32 = v53084 as u32;
    let mut v53086: u32 = (v53085 as u64
        & 31 as u64 as u64) as u32;
    let mut v53087: u32 = ((v53083 as u64) << v53086) as u32;
    let mut v53088: u32 = ((v53087 as u64) << 1 as u64)
        as u32;
    let mut v53089: u32 = (v53088 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v53090: u32 = (v53082 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v53091: u32 = (v53087 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v53092: u32 = (v53091 as u64).wrapping_sub(v53089 as u64)
        as u32;
    let mut v53093: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v53094: u32 = v53093 as u32;
    let mut v53095: u32 = (v53094 as u64
        & 31 as u64 as u64) as u32;
    let mut v53096: u32 = (v53090 as u64 >> v53095) as u32;
    let mut v53097: u32 = ((v53096 as u64) << 1 as u64)
        as u32;
    let mut v53098: u32 = (v53097 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v53099: u32 = (v53096 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v53100: u32 = (v53099 as u64).wrapping_sub(v53098 as u64)
        as u32;
    let mut v53101: u32 = (v53100 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v53102: u32 = (v53092 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v53103: u32 = (v53102 as u64 | v53101 as u64) as u32;
    let mut v53104: u32 = ((v53103 as u64) << 1 as u64)
        as u32;
    let mut v53105: u32 = (v53104 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v53106: u32 = (v53103 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v53107: u32 = (v53106 as u64).wrapping_sub(v53105 as u64)
        as u32;
    let mut v53108: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v53109: u64 = v53108 ^ (*s).v14059;
    let mut v53110: u32 = v53109 as u32;
    let mut v53111: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v53112: u64 = v53066.wrapping_add(v53111);
    let mut v53113: u64 = profile_read((*s).ctx, v53112, 1 as u64);
    let mut v53114: u32 = (v53107 as u64 ^ v53110 as u64) as u32;
    let mut v53115: u32 = (v53114 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v53116: u64 = v53115 as u64;
    let mut v53117: u64 = v53113 << 2 as u64;
    let mut v53118: u64 = v53117 & 1020 as u64 as u64;
    let mut v53119: u64 = v53118.wrapping_add(v53111);
    profile_write((*s).ctx, v53119, 4 as u64, v53116);
    let mut v53121: u64 = (*s)
        .v14058
        .wrapping_add(228 as u64 as u64);
    let mut v53122: u64 = profile_read((*s).ctx, v53121, 4 as u64);
    let mut v53123: u64 = v53122 ^ (*s).v14157;
    let mut v53124: u32 = v53123 as u32;
    let mut v53125: u32 = (v53124 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v53126: u64 = v53125 as u64;
    let mut v53127: u32 = (v52992 as u64)
        .wrapping_add(3 as u64 as u64) as u32;
    let mut v53128: u64 = v53127 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v53128);
    let mut v53130: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v53131: u64 = v53066.wrapping_add(v53130);
    profile_write((*s).ctx, v53131, 4 as u64, v53126);
    let mut v53133: u64 = v52992 as i32 as u64;
    let mut v53134: u64 = v53133 << 2 as u64;
    let mut v53135: u64 = v53134.wrapping_add((*s).v61);
    let mut v53136: u64 = profile_read((*s).ctx, v53135, 4 as u64);
    let mut v53137: u64 = v53136
        & 4294967295 as u64 as u64;
    let mut v53138: u8 = ((v53137 == 579 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v53138 != 0 {
        return 276 as u32
    } else {
        (*s).v68 = 213202 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_276(mut s: *mut forward_state) -> u32 {
    let mut v53140: u64 = profile_read((*s).ctx, (*s).v3954, 8 as u64);
    let mut v53141: u64 = profile_read((*s).ctx, (*s).v13120, 4 as u64);
    let mut v53142: u64 = v53141 ^ v53140;
    let mut v53143: u64 = v53142
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3954, 8 as u64, v53143);
    let mut v53145: u64 = profile_read((*s).ctx, (*s).v5742, 4 as u64);
    let mut v53146: u64 = profile_read((*s).ctx, (*s).v5748, 4 as u64);
    let mut v53147: u64 = profile_read((*s).ctx, (*s).v4780, 4 as u64);
    let mut v53148: u64 = profile_read((*s).ctx, (*s).v5704, 4 as u64);
    let mut v53149: u64 = profile_read((*s).ctx, (*s).v4766, 4 as u64);
    let mut v53150: u64 = profile_read((*s).ctx, (*s).v1756, 4 as u64);
    let mut v53151: u64 = profile_read((*s).ctx, (*s).v4804, 4 as u64);
    let mut v53152: u64 = profile_read((*s).ctx, (*s).v945, 4 as u64);
    let mut v53153: u64 = profile_read((*s).ctx, (*s).v1578, 4 as u64);
    let mut v53154: u64 = profile_read((*s).ctx, (*s).v8304, 4 as u64);
    let mut v53155: u64 = profile_read((*s).ctx, (*s).v4131, 4 as u64);
    let mut v53156: u64 = profile_read((*s).ctx, (*s).v9179, 4 as u64);
    let mut v53157: u64 = profile_read((*s).ctx, (*s).v8606, 4 as u64);
    let mut v53158: u32 = v53157 as u32;
    let mut v53159: u64 = profile_read((*s).ctx, (*s).v3566, 4 as u64);
    let mut v53160: u64 = profile_read((*s).ctx, (*s).v4811, 4 as u64);
    let mut v53161: u64 = profile_read((*s).ctx, (*s).v9307, 4 as u64);
    let mut v53162: u64 = profile_read((*s).ctx, (*s).v4818, 4 as u64);
    let mut v53163: u64 = profile_read((*s).ctx, (*s).v1384, 4 as u64);
    let mut v53164: u64 = profile_read((*s).ctx, (*s).v10221, 8 as u64);
    let mut v53165: u32 = v53164 as u32;
    let mut v53166: u64 = profile_read((*s).ctx, (*s).v1189, 4 as u64);
    let mut v53167: u64 = v53145 ^ v53146;
    let mut v53168: u64 = v53167 ^ v53147;
    let mut v53169: u64 = v53168 ^ v53148;
    let mut v53170: u64 = v53169 ^ v53149;
    let mut v53171: u64 = v53170 ^ v53150;
    let mut v53172: u64 = v53171 ^ v53151;
    let mut v53173: u64 = v53172 ^ v53152;
    let mut v53174: u64 = v53173 ^ v53153;
    let mut v53175: u64 = v53174 ^ v53154;
    let mut v53176: u64 = v53175 ^ v53155;
    let mut v53177: u64 = v53176 ^ v53156;
    let mut v53178: u64 = v53177 ^ v53159;
    let mut v53179: u64 = v53178 ^ v53160;
    let mut v53180: u64 = v53179 ^ v53161;
    let mut v53181: u64 = v53180 ^ v53162;
    let mut v53182: u64 = v53181 ^ v53163;
    let mut v53183: u64 = v53182 ^ v53166;
    let mut v53184: u64 = v53183 ^ v53142;
    let mut v53185: u64 = v53184 ^ v53157;
    let mut v53186: u64 = v53185 ^ v53164;
    let mut v53187: u32 = v53186 as u32;
    let mut v53188: u32 = (v53187 as u64
        ^ 3873353080 as u64 as u64) as u32;
    let mut v53189: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v53190: u32 = v53189 as u32;
    let mut v53191: u32 = (v53188 as u64 & v53190 as u64) as u32;
    let mut v53192: u32 = ((v53191 as u64) << 1 as u64)
        as u32;
    let mut v53193: u32 = (v53192 as u64
        & 320500192 as u64 as u64) as u32;
    let mut v53194: u32 = (v53191 as u64)
        .wrapping_add(160250096 as u64 as u64) as u32;
    let mut v53195: u32 = (v53194 as u64).wrapping_sub(v53193 as u64)
        as u32;
    let mut v53196: u32 = (v53195 as u64 >> 1 as u64)
        as u32;
    let mut v53197: u32 = (v53196 as u64 ^ v53187 as u64) as u32;
    let mut v53198: u32 = (v53197 as u64
        ^ 3793236224 as u64 as u64) as u32;
    let mut v53199: u64 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    let mut v53200: u32 = v53199 as u32;
    let mut v53201: u32 = (v53198 as u64 & v53200 as u64) as u32;
    let mut v53202: u32 = ((v53201 as u64) << 1 as u64)
        as u32;
    let mut v53203: u32 = (v53202 as u64
        & 1907490220 as u64 as u64) as u32;
    let mut v53204: u32 = (v53201 as u64)
        .wrapping_add(953745110 as u64 as u64) as u32;
    let mut v53205: u32 = (v53204 as u64).wrapping_sub(v53203 as u64)
        as u32;
    let mut v53206: u32 = (v53205 as u64
        ^ 953745110 as u64 as u64) as u32;
    let mut v53207: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v53208: u32 = v53207 as u32;
    let mut v53209: u32 = (v53208 as u64
        & 31 as u64 as u64) as u32;
    let mut v53210: u32 = (v53206 as u64 >> v53209) as u32;
    let mut v53211: u64 = v53210 as u64;
    profile_write((*s).ctx, (*s).v527, 8 as u64, v53211);
    let mut v53213: u64 = profile_read((*s).ctx, (*s).v955, 4 as u64);
    let mut v53214: u32 = v53213 as u32;
    let mut v53215: u32 = (v53198 as u64 & v53214 as u64) as u32;
    let mut v53216: u32 = ((v53215 as u64) << 1 as u64)
        as u32;
    let mut v53217: u32 = (v53216 as u64
        & 3867753984 as u64 as u64) as u32;
    let mut v53218: u32 = (v53215 as u64)
        .wrapping_add(1933876992 as u64 as u64) as u32;
    let mut v53219: u32 = (v53218 as u64).wrapping_sub(v53217 as u64)
        as u32;
    let mut v53220: u32 = (v53219 as u64
        ^ 1933876992 as u64 as u64) as u32;
    let mut v53221: u64 = profile_read((*s).ctx, (*s).v818, 4 as u64);
    let mut v53222: u32 = v53221 as u32;
    let mut v53223: u32 = (v53222 as u64
        & 31 as u64 as u64) as u32;
    let mut v53224: u32 = ((v53220 as u64) << v53223) as u32;
    let mut v53225: u64 = v53224 as u64;
    profile_write((*s).ctx, (*s).v674, 8 as u64, v53225);
    let mut v53227: u64 = profile_read((*s).ctx, (*s).v4762, 4 as u64);
    let mut v53228: u64 = profile_read((*s).ctx, (*s).v13020, 4 as u64);
    let mut v53229: u64 = v53228 ^ v53227;
    let mut v53230: u32 = v53229 as u32;
    let mut v53231: u64 = profile_read((*s).ctx, (*s).v1389, 4 as u64);
    let mut v53232: u64 = profile_read((*s).ctx, (*s).v13073, 4 as u64);
    let mut v53233: u64 = v53232 ^ v53231;
    let mut v53234: u32 = v53233 as u32;
    let mut v53235: u64 = profile_read((*s).ctx, (*s).v931, 8 as u64);
    let mut v53236: u32 = v53235 as u32;
    let mut v53237: u64 = profile_read((*s).ctx, (*s).v13740, 4 as u64);
    let mut v53238: u32 = v53237 as u32;
    let mut v53239: u32 = (v53236 as u64)
        .wrapping_add(240413244 as u64 as u64) as u32;
    let mut v53240: u32 = (v53239 as u64).wrapping_sub(v53238 as u64)
        as u32;
    let mut v53241: u32 = (v53240 as u64 ^ v53230 as u64) as u32;
    let mut v53242: u64 = v53241 as u64;
    profile_write((*s).ctx, (*s).v931, 8 as u64, v53242);
    let mut v53244: u64 = profile_read((*s).ctx, (*s).v13788, 4 as u64);
    let mut v53245: u32 = v53244 as u32;
    let mut v53246: u32 = (v53245 as u64
        & 1411189276 as u64 as u64) as u32;
    let mut v53247: u64 = profile_read((*s).ctx, (*s).v745, 8 as u64);
    let mut v53248: u32 = v53247 as u32;
    let mut v53249: u32 = (v53248 as u64).wrapping_sub(v53246 as u64)
        as u32;
    let mut v53250: u32 = (v53249 as u64)
        .wrapping_add(2863568142 as u64 as u64) as u32;
    let mut v53251: u32 = (v53250 as u64 ^ v53234 as u64) as u32;
    let mut v53252: u64 = v53251 as u64;
    profile_write((*s).ctx, (*s).v745, 8 as u64, v53252);
    let mut v53254: u64 = profile_read((*s).ctx, (*s).v687, 8 as u64);
    let mut v53255: u32 = v53254 as u32;
    let mut v53256: u64 = profile_read((*s).ctx, (*s).v691, 4 as u64);
    let mut v53257: u64 = profile_read((*s).ctx, (*s).v4727, 4 as u64);
    let mut v53258: u64 = profile_read((*s).ctx, (*s).v1855, 4 as u64);
    let mut v53259: u64 = profile_read((*s).ctx, (*s).v6514, 4 as u64);
    let mut v53260: u64 = profile_read((*s).ctx, (*s).v5723, 4 as u64);
    let mut v53261: u64 = profile_read((*s).ctx, (*s).v6565, 4 as u64);
    let mut v53262: u64 = profile_read((*s).ctx, (*s).v8506, 4 as u64);
    let mut v53263: u64 = profile_read((*s).ctx, (*s).v8005, 4 as u64);
    let mut v53264: u64 = profile_read((*s).ctx, (*s).v883, 4 as u64);
    let mut v53265: u64 = profile_read((*s).ctx, (*s).v1394, 4 as u64);
    let mut v53266: u64 = profile_read((*s).ctx, (*s).v3403, 4 as u64);
    let mut v53267: u64 = profile_read((*s).ctx, (*s).v2625, 4 as u64);
    let mut v53268: u64 = profile_read((*s).ctx, (*s).v5257, 4 as u64);
    let mut v53269: u64 = profile_read((*s).ctx, (*s).v9322, 4 as u64);
    let mut v53270: u64 = profile_read((*s).ctx, (*s).v8419, 4 as u64);
    let mut v53271: u64 = profile_read((*s).ctx, (*s).v8217, 4 as u64);
    let mut v53272: u64 = v53256 ^ v53257;
    let mut v53273: u64 = v53272 ^ v53258;
    let mut v53274: u64 = v53273 ^ v53259;
    let mut v53275: u64 = v53274 ^ v53260;
    let mut v53276: u64 = v53275 ^ v53261;
    let mut v53277: u64 = v53276 ^ v53262;
    let mut v53278: u64 = v53277 ^ v53263;
    let mut v53279: u64 = v53278 ^ v53264;
    let mut v53280: u64 = v53279 ^ v53265;
    let mut v53281: u64 = v53280 ^ v53266;
    let mut v53282: u64 = v53281 ^ v53267;
    let mut v53283: u64 = v53282 ^ v53268;
    let mut v53284: u64 = v53283 ^ v53269;
    let mut v53285: u64 = v53284 ^ v53270;
    let mut v53286: u64 = v53285 ^ v53271;
    let mut v53287: u64 = v53286 ^ v53254;
    let mut v53288: u32 = v53287 as u32;
    let mut v53289: u32 = (v53241 as u64 ^ v53288 as u64) as u32;
    let mut v53290: u32 = (v53289 as u64 ^ v53251 as u64) as u32;
    let mut v53291: u32 = (v53290 as u64
        ^ 22583298 as u64 as u64) as u32;
    (*s).v53292 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    (*s).v53293 = (*s).v53292 as u32;
    let mut v53294: u32 = (v53291 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53295: u32 = ((v53294 as u64) << 1 as u64)
        as u32;
    let mut v53296: u32 = (v53295 as u64
        & 2665327926 as u64 as u64) as u32;
    let mut v53297: u32 = (v53294 as u64)
        .wrapping_add(1332663963 as u64 as u64) as u32;
    let mut v53298: u32 = (v53297 as u64).wrapping_sub(v53296 as u64)
        as u32;
    let mut v53299: u32 = (v53298 as u64 >> 1 as u64)
        as u32;
    let mut v53300: u32 = (v53290 as u64 ^ v53299 as u64) as u32;
    let mut v53301: u32 = (v53300 as u64
        ^ 653259599 as u64 as u64) as u32;
    let mut v53302: u64 = profile_read((*s).ctx, (*s).v427, 8 as u64);
    let mut v53303: u32 = v53302 as u32;
    let mut v53304: u32 = (v53301 as u64 & v53303 as u64) as u32;
    let mut v53305: u32 = ((v53304 as u64) << 1 as u64)
        as u32;
    let mut v53306: u32 = (v53305 as u64
        & 2156500640 as u64 as u64) as u32;
    let mut v53307: u32 = (v53304 as u64)
        .wrapping_add(1078250320 as u64 as u64) as u32;
    let mut v53308: u32 = (v53307 as u64).wrapping_sub(v53306 as u64)
        as u32;
    let mut v53309: u32 = (v53308 as u64
        ^ 1078250320 as u64 as u64) as u32;
    let mut v53310: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v53311: u32 = v53310 as u32;
    let mut v53312: u32 = (v53311 as u64
        & 31 as u64 as u64) as u32;
    let mut v53313: u32 = (v53309 as u64 >> v53312) as u32;
    let mut v53314: u64 = v53313 as u64;
    profile_write((*s).ctx, (*s).v1389, 8 as u64, v53314);
    let mut v53316: u32 = (v53158 as u64
        ^ 1420147285 as u64 as u64) as u32;
    let mut v53317: u32 = (v53316 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53318: u32 = ((v53317 as u64) << 1 as u64)
        as u32;
    let mut v53319: u32 = (v53318 as u64
        & 2224800378 as u64 as u64) as u32;
    let mut v53320: u32 = (v53317 as u64)
        .wrapping_add(1112400189 as u64 as u64) as u32;
    let mut v53321: u32 = (v53320 as u64).wrapping_sub(v53319 as u64)
        as u32;
    let mut v53322: u32 = (v53321 as u64 >> 1 as u64)
        as u32;
    let mut v53323: u32 = (v53322 as u64 ^ v53158 as u64) as u32;
    let mut v53324: u32 = (v53323 as u64
        ^ 1971538635 as u64 as u64) as u32;
    let mut v53325: u32 = (v53324 as u64 & v53200 as u64) as u32;
    let mut v53326: u32 = (v53324 as u64 & v53214 as u64) as u32;
    let mut v53327: u32 = ((v53326 as u64) << 1 as u64)
        as u32;
    let mut v53328: u32 = (v53327 as u64
        & 1984188398 as u64 as u64) as u32;
    let mut v53329: u32 = (v53326 as u64)
        .wrapping_add(992094199 as u64 as u64) as u32;
    let mut v53330: u32 = (v53329 as u64).wrapping_sub(v53328 as u64)
        as u32;
    let mut v53331: u32 = (v53330 as u64
        ^ 992094199 as u64 as u64) as u32;
    let mut v53332: u32 = ((v53331 as u64) << v53223) as u32;
    let mut v53333: u64 = v53332 as u64;
    profile_write((*s).ctx, (*s).v4762, 8 as u64, v53333);
    let mut v53335: u64 = profile_read((*s).ctx, (*s).v466, 8 as u64);
    let mut v53336: u32 = v53335 as u32;
    let mut v53337: u32 = (v53301 as u64 & v53336 as u64) as u32;
    let mut v53338: u32 = ((v53337 as u64) << 1 as u64)
        as u32;
    let mut v53339: u32 = (v53338 as u64
        & 1343901948 as u64 as u64) as u32;
    let mut v53340: u32 = (v53337 as u64)
        .wrapping_add(671950974 as u64 as u64) as u32;
    let mut v53341: u32 = (v53340 as u64).wrapping_sub(v53339 as u64)
        as u32;
    let mut v53342: u32 = (v53341 as u64
        ^ 671950974 as u64 as u64) as u32;
    let mut v53343: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v53344: u32 = v53343 as u32;
    let mut v53345: u32 = (v53344 as u64
        & 31 as u64 as u64) as u32;
    let mut v53346: u32 = ((v53342 as u64) << v53345) as u32;
    let mut v53347: u64 = v53346 as u64;
    profile_write((*s).ctx, (*s).v6814, 8 as u64, v53347);
    let mut v53349: u32 = ((v53325 as u64) << 1 as u64)
        as u32;
    let mut v53350: u32 = (v53349 as u64
        & 434981806 as u64 as u64) as u32;
    let mut v53351: u32 = (v53325 as u64)
        .wrapping_add(217490903 as u64 as u64) as u32;
    let mut v53352: u32 = (v53351 as u64).wrapping_sub(v53350 as u64)
        as u32;
    let mut v53353: u32 = (v53352 as u64
        ^ 217490903 as u64 as u64) as u32;
    let mut v53354: u32 = (v53353 as u64 >> v53209) as u32;
    let mut v53355: u64 = v53354 as u64;
    profile_write((*s).ctx, (*s).v8219, 8 as u64, v53355);
    let mut v53357: u32 = (v53255 as u64
        ^ 1246544170 as u64 as u64) as u32;
    let mut v53358: u32 = (v53357 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53359: u32 = ((v53358 as u64) << 1 as u64)
        as u32;
    let mut v53360: u32 = (v53359 as u64
        & 1951337206 as u64 as u64) as u32;
    let mut v53361: u32 = (v53358 as u64)
        .wrapping_add(975668603 as u64 as u64) as u32;
    let mut v53362: u32 = (v53361 as u64).wrapping_sub(v53360 as u64)
        as u32;
    let mut v53363: u32 = (v53362 as u64 >> 1 as u64)
        as u32;
    let mut v53364: u32 = (v53363 as u64 ^ v53255 as u64) as u32;
    let mut v53365: u32 = (v53364 as u64
        & 1581936863 as u64 as u64) as u32;
    let mut v53366: u32 = (v53365 as u64
        ^ 406859848 as u64 as u64) as u32;
    let mut v53367: u32 = ((v53366 as u64) << 1 as u64)
        as u32;
    let mut v53368: u32 = (v53367 as u64
        & 2751725720 as u64 as u64) as u32;
    let mut v53369: u32 = (v53366 as u64)
        .wrapping_add(1404209228 as u64 as u64) as u32;
    let mut v53370: u32 = (v53369 as u64).wrapping_sub(v53368 as u64)
        as u32;
    let mut v53371: u32 = (v53370 as u64
        ^ 531147093 as u64 as u64) as u32;
    let mut v53372: u32 = ((v53371 as u64) << 1 as u64)
        as u32;
    let mut v53373: u32 = (v53372 as u64
        & 1285613476 as u64 as u64) as u32;
    let mut v53374: u32 = (v53371 as u64)
        .wrapping_add(670069714 as u64 as u64) as u32;
    let mut v53375: u32 = (v53374 as u64).wrapping_sub(v53373 as u64)
        as u32;
    let mut v53376: u32 = (v53255 as u64
        & 2713030432 as u64 as u64) as u32;
    let mut v53377: u32 = (v53376 as u64
        ^ 18907936 as u64 as u64) as u32;
    let mut v53378: u32 = ((v53377 as u64) << 1 as u64)
        as u32;
    let mut v53379: u32 = (v53378 as u64
        & 52628992 as u64 as u64) as u32;
    let mut v53380: u32 = (v53377 as u64)
        .wrapping_add(500926340 as u64 as u64) as u32;
    let mut v53381: u32 = (v53380 as u64).wrapping_sub(v53379 as u64)
        as u32;
    let mut v53382: u32 = (v53381 as u64
        ^ 268412240 as u64 as u64) as u32;
    let mut v53383: u32 = ((v53382 as u64) << 1 as u64)
        as u32;
    let mut v53384: u32 = (v53383 as u64
        & 249719592 as u64 as u64) as u32;
    let mut v53385: u32 = (v53382 as u64)
        .wrapping_add(124859806 as u64 as u64) as u32;
    let mut v53386: u32 = (v53385 as u64).wrapping_sub(v53384 as u64)
        as u32;
    let mut v53387: u32 = (v53363 as u64
        & 565546784 as u64 as u64) as u32;
    let mut v53388: u32 = (v53387 as u64
        ^ 34080 as u64 as u64) as u32;
    let mut v53389: u32 = ((v53388 as u64) << 1 as u64)
        as u32;
    let mut v53390: u32 = (v53389 as u64
        & 21043776 as u64 as u64) as u32;
    let mut v53391: u32 = (v53388 as u64)
        .wrapping_add(413851041 as u64 as u64) as u32;
    let mut v53392: u32 = (v53391 as u64).wrapping_sub(v53390 as u64)
        as u32;
    let mut v53393: u32 = (v53392 as u64
        ^ 162197100 as u64 as u64) as u32;
    let mut v53394: u32 = ((v53393 as u64) << 1 as u64)
        as u32;
    let mut v53395: u32 = (v53394 as u64
        & 331164674 as u64 as u64) as u32;
    let mut v53396: u32 = (v53393 as u64)
        .wrapping_add(165582339 as u64 as u64) as u32;
    let mut v53397: u32 = (v53396 as u64).wrapping_sub(v53395 as u64)
        as u32;
    let mut v53398: u32 = (v53375 as u64
        ^ 635462164 as u64 as u64) as u32;
    let mut v53399: u32 = (v53386 as u64 ^ v53397 as u64) as u32;
    let mut v53400: u32 = (v53399 as u64
        ^ 230602628 as u64 as u64) as u32;
    let mut v53401: u32 = (v53398 as u64 | v53400 as u64) as u32;
    let mut v53402: u32 = ((v53401 as u64) << 1 as u64)
        as u32;
    let mut v53403: u32 = (v53402 as u64
        & 3029362830 as u64 as u64) as u32;
    let mut v53404: u32 = (v53401 as u64)
        .wrapping_add(1514681415 as u64 as u64) as u32;
    let mut v53405: u32 = (v53404 as u64).wrapping_sub(v53403 as u64)
        as u32;
    let mut v53406: u32 = (v53405 as u64
        ^ 1514681415 as u64 as u64) as u32;
    let mut v53407: u32 = (v53406 as u64 & v53336 as u64) as u32;
    let mut v53408: u32 = ((v53407 as u64) << 1 as u64)
        as u32;
    let mut v53409: u32 = (v53408 as u64
        & 1628153194 as u64 as u64) as u32;
    let mut v53410: u32 = (v53407 as u64)
        .wrapping_add(814076597 as u64 as u64) as u32;
    let mut v53411: u32 = (v53410 as u64).wrapping_sub(v53409 as u64)
        as u32;
    let mut v53412: u32 = (v53411 as u64
        ^ 814076597 as u64 as u64) as u32;
    let mut v53413: u32 = ((v53412 as u64) << v53345) as u32;
    let mut v53414: u64 = v53413 as u64;
    profile_write((*s).ctx, (*s).v687, 8 as u64, v53414);
    let mut v53416: u32 = (v53406 as u64 & v53303 as u64) as u32;
    let mut v53417: u32 = ((v53416 as u64) << 1 as u64)
        as u32;
    let mut v53418: u32 = (v53417 as u64
        & 486291894 as u64 as u64) as u32;
    let mut v53419: u32 = (v53416 as u64)
        .wrapping_add(243145947 as u64 as u64) as u32;
    let mut v53420: u32 = (v53419 as u64).wrapping_sub(v53418 as u64)
        as u32;
    let mut v53421: u32 = (v53420 as u64
        ^ 243145947 as u64 as u64) as u32;
    let mut v53422: u32 = (v53421 as u64 >> v53312) as u32;
    let mut v53423: u64 = v53422 as u64;
    profile_write((*s).ctx, (*s).v7899, 8 as u64, v53423);
    let mut v53425: u32 = (v53165 as u64
        ^ 3654417595 as u64 as u64) as u32;
    let mut v53426: u32 = (v53425 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53427: u32 = ((v53426 as u64) << 1 as u64)
        as u32;
    let mut v53428: u32 = (v53427 as u64
        & 2588615672 as u64 as u64) as u32;
    let mut v53429: u32 = (v53426 as u64)
        .wrapping_add(1294307836 as u64 as u64) as u32;
    let mut v53430: u32 = (v53429 as u64).wrapping_sub(v53428 as u64)
        as u32;
    let mut v53431: u32 = (v53430 as u64 >> 1 as u64)
        as u32;
    let mut v53432: u32 = (v53431 as u64 ^ v53165 as u64) as u32;
    let mut v53433: u32 = (v53432 as u64
        ^ 4282594373 as u64 as u64) as u32;
    let mut v53434: u32 = (v53433 as u64 & v53336 as u64) as u32;
    let mut v53435: u32 = ((v53434 as u64) << 1 as u64)
        as u32;
    let mut v53436: u32 = (v53435 as u64
        & 3035194660 as u64 as u64) as u32;
    let mut v53437: u32 = (v53434 as u64)
        .wrapping_add(1517597330 as u64 as u64) as u32;
    let mut v53438: u32 = (v53437 as u64).wrapping_sub(v53436 as u64)
        as u32;
    let mut v53439: u32 = (v53438 as u64
        ^ 1517597330 as u64 as u64) as u32;
    let mut v53440: u32 = ((v53439 as u64) << v53345) as u32;
    let mut v53441: u64 = v53440 as u64;
    profile_write((*s).ctx, (*s).v9307, 8 as u64, v53441);
    let mut v53443: u64 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    let mut v53444: u32 = v53443 as u32;
    let mut v53445: u32 = (v53433 as u64 & v53444 as u64) as u32;
    let mut v53446: u32 = ((v53445 as u64) << 1 as u64)
        as u32;
    let mut v53447: u32 = (v53446 as u64
        & 890489496 as u64 as u64) as u32;
    let mut v53448: u32 = (v53445 as u64)
        .wrapping_add(445244748 as u64 as u64) as u32;
    let mut v53449: u32 = (v53448 as u64).wrapping_sub(v53447 as u64)
        as u32;
    let mut v53450: u32 = (v53449 as u64
        ^ 445244748 as u64 as u64) as u32;
    let mut v53451: u32 = (v53450 as u64 >> v53209) as u32;
    let mut v53452: u64 = v53451 as u64;
    profile_write((*s).ctx, (*s).v5225, 8 as u64, v53452);
    let mut v53454: u64 = profile_read((*s).ctx, (*s).v5742, 4 as u64);
    let mut v53455: u32 = v53454 as u32;
    let mut v53456: u32 = (v53455 as u64
        ^ 1246544170 as u64 as u64) as u32;
    let mut v53457: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v53458: u32 = v53457 as u32;
    let mut v53459: u32 = (v53456 as u64 & v53458 as u64) as u32;
    let mut v53460: u32 = ((v53459 as u64) << 1 as u64)
        as u32;
    let mut v53461: u32 = (v53460 as u64
        & 2876240374 as u64 as u64) as u32;
    let mut v53462: u32 = (v53459 as u64)
        .wrapping_add(1438120187 as u64 as u64) as u32;
    let mut v53463: u32 = (v53462 as u64).wrapping_sub(v53461 as u64)
        as u32;
    let mut v53464: u32 = (v53463 as u64 >> 1 as u64)
        as u32;
    let mut v53465: u32 = (v53464 as u64 ^ v53455 as u64) as u32;
    let mut v53466: u32 = (v53465 as u64
        ^ 1620524375 as u64 as u64) as u32;
    let mut v53467: u32 = (v53466 as u64 & v53336 as u64) as u32;
    let mut v53468: u32 = ((v53467 as u64) << 1 as u64)
        as u32;
    let mut v53469: u32 = (v53468 as u64
        & 411926616 as u64 as u64) as u32;
    let mut v53470: u32 = (v53467 as u64)
        .wrapping_add(205963308 as u64 as u64) as u32;
    let mut v53471: u32 = (v53470 as u64).wrapping_sub(v53469 as u64)
        as u32;
    let mut v53472: u32 = (v53471 as u64
        ^ 205963308 as u64 as u64) as u32;
    let mut v53473: u64 = profile_read((*s).ctx, (*s).v818, 4 as u64);
    let mut v53474: u32 = v53473 as u32;
    let mut v53475: u32 = (v53474 as u64
        & 31 as u64 as u64) as u32;
    let mut v53476: u32 = ((v53472 as u64) << v53475) as u32;
    let mut v53477: u64 = v53476 as u64;
    profile_write((*s).ctx, (*s).v5742, 8 as u64, v53477);
    let mut v53479: u32 = (v53466 as u64 & v53303 as u64) as u32;
    let mut v53480: u32 = ((v53479 as u64) << 1 as u64)
        as u32;
    let mut v53481: u32 = (v53480 as u64
        & 179118726 as u64 as u64) as u32;
    let mut v53482: u32 = (v53479 as u64)
        .wrapping_add(89559363 as u64 as u64) as u32;
    let mut v53483: u32 = (v53482 as u64).wrapping_sub(v53481 as u64)
        as u32;
    let mut v53484: u32 = (v53483 as u64
        ^ 89559363 as u64 as u64) as u32;
    let mut v53485: u32 = (v53484 as u64 >> v53312) as u32;
    let mut v53486: u64 = v53485 as u64;
    profile_write((*s).ctx, (*s).v7948, 8 as u64, v53486);
    let mut v53488: u64 = profile_read((*s).ctx, (*s).v2453, 4 as u64);
    let mut v53489: u32 = v53488 as u32;
    let mut v53490: u32 = (v53489 as u64
        ^ 1504753788 as u64 as u64) as u32;
    let mut v53491: u32 = (v53490 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53492: u32 = ((v53491 as u64) << 1 as u64)
        as u32;
    let mut v53493: u32 = (v53492 as u64
        & 1480376068 as u64 as u64) as u32;
    let mut v53494: u32 = (v53491 as u64)
        .wrapping_add(740188034 as u64 as u64) as u32;
    let mut v53495: u32 = (v53494 as u64).wrapping_sub(v53493 as u64)
        as u32;
    let mut v53496: u32 = (v53495 as u64 >> 1 as u64)
        as u32;
    let mut v53497: u32 = (v53496 as u64 ^ v53489 as u64) as u32;
    let mut v53498: u32 = (v53497 as u64
        ^ 1337956285 as u64 as u64) as u32;
    let mut v53499: u32 = (v53498 as u64 & v53444 as u64) as u32;
    let mut v53500: u32 = ((v53499 as u64) << 1 as u64)
        as u32;
    let mut v53501: u32 = (v53500 as u64
        & 936980884 as u64 as u64) as u32;
    let mut v53502: u32 = (v53499 as u64)
        .wrapping_add(468490442 as u64 as u64) as u32;
    let mut v53503: u32 = (v53502 as u64).wrapping_sub(v53501 as u64)
        as u32;
    let mut v53504: u32 = (v53503 as u64
        ^ 468490442 as u64 as u64) as u32;
    let mut v53505: u32 = (v53504 as u64 >> v53209) as u32;
    let mut v53506: u64 = v53505 as u64;
    profile_write((*s).ctx, (*s).v8606, 8 as u64, v53506);
    let mut v53508: u64 = profile_read((*s).ctx, (*s).v955, 4 as u64);
    (*s).v53509 = v53508 as u32;
    let mut v53510: u32 = (v53498 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v53511: u32 = ((v53510 as u64) << 1 as u64)
        as u32;
    let mut v53512: u32 = (v53511 as u64
        & 1552872508 as u64 as u64) as u32;
    let mut v53513: u32 = (v53510 as u64)
        .wrapping_add(776436254 as u64 as u64) as u32;
    let mut v53514: u32 = (v53513 as u64).wrapping_sub(v53512 as u64)
        as u32;
    let mut v53515: u32 = (v53514 as u64
        ^ 776436254 as u64 as u64) as u32;
    let mut v53516: u32 = ((v53515 as u64) << v53345) as u32;
    let mut v53517: u64 = v53516 as u64;
    profile_write((*s).ctx, (*s).v13020, 8 as u64, v53517);
    let mut v53519: u64 = profile_read((*s).ctx, (*s).v691, 4 as u64);
    let mut v53520: u32 = v53519 as u32;
    let mut v53521: u32 = (v53520 as u64
        ^ 1308763680 as u64 as u64) as u32;
    let mut v53522: u32 = (v53521 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53523: u32 = ((v53522 as u64) << 1 as u64)
        as u32;
    let mut v53524: u32 = (v53523 as u64
        & 1879503542 as u64 as u64) as u32;
    let mut v53525: u32 = (v53522 as u64)
        .wrapping_add(939751771 as u64 as u64) as u32;
    let mut v53526: u32 = (v53525 as u64).wrapping_sub(v53524 as u64)
        as u32;
    let mut v53527: u32 = (v53526 as u64 >> 1 as u64)
        as u32;
    let mut v53528: u32 = (v53527 as u64 ^ v53520 as u64) as u32;
    let mut v53529: u32 = (v53528 as u64
        ^ 1375967885 as u64 as u64) as u32;
    let mut v53530: u32 = (v53529 as u64 & v53444 as u64) as u32;
    let mut v53531: u32 = ((v53530 as u64) << 1 as u64)
        as u32;
    let mut v53532: u32 = (v53531 as u64
        & 1851906736 as u64 as u64) as u32;
    let mut v53533: u32 = (v53530 as u64)
        .wrapping_add(925953368 as u64 as u64) as u32;
    let mut v53534: u32 = (v53533 as u64).wrapping_sub(v53532 as u64)
        as u32;
    let mut v53535: u32 = (v53534 as u64
        ^ 925953368 as u64 as u64) as u32;
    let mut v53536: u32 = (v53535 as u64 >> v53209) as u32;
    let mut v53537: u64 = v53536 as u64;
    profile_write((*s).ctx, (*s).v13073, 8 as u64, v53537);
    let mut v53539: u32 = (v53529 as u64 & v53336 as u64) as u32;
    let mut v53540: u32 = ((v53539 as u64) << 1 as u64)
        as u32;
    let mut v53541: u32 = (v53540 as u64
        & 779028692 as u64 as u64) as u32;
    let mut v53542: u32 = (v53539 as u64)
        .wrapping_add(389514346 as u64 as u64) as u32;
    let mut v53543: u32 = (v53542 as u64).wrapping_sub(v53541 as u64)
        as u32;
    let mut v53544: u32 = (v53543 as u64
        ^ 389514346 as u64 as u64) as u32;
    let mut v53545: u32 = ((v53544 as u64) << v53475) as u32;
    let mut v53546: u64 = v53545 as u64;
    profile_write((*s).ctx, (*s).v13740, 8 as u64, v53546);
    let mut v53548: u64 = profile_read((*s).ctx, (*s).v883, 8 as u64);
    let mut v53549: u32 = v53548 as u32;
    let mut v53550: u32 = (v53549 as u64
        ^ 1589009912 as u64 as u64) as u32;
    let mut v53551: u32 = (v53550 as u64 & v53458 as u64) as u32;
    let mut v53552: u32 = ((v53551 as u64) << 1 as u64)
        as u32;
    let mut v53553: u32 = (v53552 as u64
        & 2083038498 as u64 as u64) as u32;
    let mut v53554: u32 = (v53551 as u64)
        .wrapping_add(1041519249 as u64 as u64) as u32;
    let mut v53555: u32 = (v53554 as u64).wrapping_sub(v53553 as u64)
        as u32;
    let mut v53556: u32 = (v53555 as u64 >> 1 as u64)
        as u32;
    let mut v53557: u32 = (v53556 as u64 ^ v53549 as u64) as u32;
    let mut v53558: u32 = (v53557 as u64
        ^ 1102869680 as u64 as u64) as u32;
    let mut v53559: u32 = (v53558 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v53560: u32 = ((v53559 as u64) << 1 as u64)
        as u32;
    let mut v53561: u32 = (v53560 as u64
        & 4078096566 as u64 as u64) as u32;
    let mut v53562: u32 = (v53559 as u64)
        .wrapping_add(2039048283 as u64 as u64) as u32;
    let mut v53563: u32 = (v53562 as u64).wrapping_sub(v53561 as u64)
        as u32;
    let mut v53564: u32 = (v53563 as u64
        ^ 2039048283 as u64 as u64) as u32;
    let mut v53565: u32 = ((v53564 as u64) << v53475) as u32;
    let mut v53566: u64 = v53565 as u64;
    profile_write((*s).ctx, (*s).v883, 8 as u64, v53566);
    let mut v53568: u64 = profile_read((*s).ctx, (*s).v427, 8 as u64);
    let mut v53569: u32 = v53568 as u32;
    let mut v53570: u32 = (v53558 as u64 & v53569 as u64) as u32;
    let mut v53571: u32 = ((v53570 as u64) << 1 as u64)
        as u32;
    let mut v53572: u32 = (v53571 as u64
        & 3459919198 as u64 as u64) as u32;
    let mut v53573: u32 = (v53570 as u64)
        .wrapping_add(1729959599 as u64 as u64) as u32;
    let mut v53574: u32 = (v53573 as u64).wrapping_sub(v53572 as u64)
        as u32;
    let mut v53575: u32 = (v53574 as u64
        ^ 1729959599 as u64 as u64) as u32;
    let mut v53576: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v53577: u32 = v53576 as u32;
    let mut v53578: u32 = (v53577 as u64
        & 31 as u64 as u64) as u32;
    let mut v53579: u32 = (v53575 as u64 >> v53578) as u32;
    let mut v53580: u64 = v53579 as u64;
    profile_write((*s).ctx, (*s).v13788, 8 as u64, v53580);
    let mut v53582: u64 = profile_read((*s).ctx, (*s).v1384, 8 as u64);
    let mut v53583: u32 = v53582 as u32;
    let mut v53584: u32 = (v53583 as u64
        ^ 523271865 as u64 as u64) as u32;
    let mut v53585: u32 = (v53584 as u64 & v53458 as u64) as u32;
    let mut v53586: u32 = ((v53585 as u64) << 1 as u64)
        as u32;
    let mut v53587: u32 = (v53586 as u64
        & 603354748 as u64 as u64) as u32;
    let mut v53588: u32 = (v53585 as u64)
        .wrapping_add(301677374 as u64 as u64) as u32;
    let mut v53589: u32 = (v53588 as u64).wrapping_sub(v53587 as u64)
        as u32;
    let mut v53590: u32 = (v53589 as u64 >> 1 as u64)
        as u32;
    let mut v53591: u32 = (v53590 as u64 ^ v53583 as u64) as u32;
    let mut v53592: u32 = (v53591 as u64
        ^ 399368998 as u64 as u64) as u32;
    let mut v53593: u32 = (v53592 as u64 & v53444 as u64) as u32;
    let mut v53594: u32 = ((v53593 as u64) << 1 as u64)
        as u32;
    let mut v53595: u32 = (v53594 as u64
        & 3441059412 as u64 as u64) as u32;
    let mut v53596: u32 = (v53593 as u64)
        .wrapping_add(1720529706 as u64 as u64) as u32;
    let mut v53597: u32 = (v53596 as u64).wrapping_sub(v53595 as u64)
        as u32;
    let mut v53598: u32 = (v53597 as u64
        ^ 1720529706 as u64 as u64) as u32;
    let mut v53599: u32 = (v53598 as u64 >> v53578) as u32;
    let mut v53600: u64 = v53599 as u64;
    profile_write((*s).ctx, (*s).v1384, 8 as u64, v53600);
    let mut v53602: u32 = (v53592 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v53603: u32 = ((v53602 as u64) << 1 as u64)
        as u32;
    let mut v53604: u32 = (v53603 as u64
        & 141303830 as u64 as u64) as u32;
    let mut v53605: u32 = (v53602 as u64)
        .wrapping_add(70651915 as u64 as u64) as u32;
    let mut v53606: u32 = (v53605 as u64).wrapping_sub(v53604 as u64)
        as u32;
    let mut v53607: u32 = (v53606 as u64
        ^ 70651915 as u64 as u64) as u32;
    let mut v53608: u32 = ((v53607 as u64) << v53345) as u32;
    let mut v53609: u64 = v53608 as u64;
    profile_write((*s).ctx, (*s).v13120, 8 as u64, v53609);
    let mut v53611: u64 = profile_read((*s).ctx, (*s).v8217, 4 as u64);
    let mut v53612: u32 = v53611 as u32;
    let mut v53613: u32 = (v53612 as u64
        ^ 1528527326 as u64 as u64) as u32;
    let mut v53614: u32 = (v53613 as u64 & v53458 as u64) as u32;
    let mut v53615: u32 = ((v53614 as u64) << 1 as u64)
        as u32;
    let mut v53616: u32 = (v53615 as u64
        & 3673487624 as u64 as u64) as u32;
    let mut v53617: u32 = (v53614 as u64)
        .wrapping_add(1836743812 as u64 as u64) as u32;
    let mut v53618: u32 = (v53617 as u64).wrapping_sub(v53616 as u64)
        as u32;
    let mut v53619: u32 = (v53618 as u64 >> 1 as u64)
        as u32;
    let mut v53620: u32 = (v53619 as u64 ^ v53612 as u64) as u32;
    let mut v53621: u32 = (v53620 as u64
        ^ 1839613852 as u64 as u64) as u32;
    let mut v53622: u32 = (v53621 as u64 & v53336 as u64) as u32;
    let mut v53623: u32 = ((v53622 as u64) << 1 as u64)
        as u32;
    let mut v53624: u32 = (v53623 as u64
        & 3191283296 as u64 as u64) as u32;
    let mut v53625: u32 = (v53622 as u64)
        .wrapping_add(1595641648 as u64 as u64) as u32;
    let mut v53626: u32 = (v53625 as u64).wrapping_sub(v53624 as u64)
        as u32;
    let mut v53627: u32 = (v53626 as u64
        ^ 1595641648 as u64 as u64) as u32;
    let mut v53628: u32 = ((v53627 as u64) << v53475) as u32;
    let mut v53629: u64 = v53628 as u64;
    profile_write((*s).ctx, (*s).v8217, 8 as u64, v53629);
    let mut v53631: u32 = (v53621 as u64 & v53444 as u64) as u32;
    let mut v53632: u32 = ((v53631 as u64) << 1 as u64)
        as u32;
    let mut v53633: u32 = (v53632 as u64
        & 3075375988 as u64 as u64) as u32;
    let mut v53634: u32 = (v53631 as u64)
        .wrapping_add(1537687994 as u64 as u64) as u32;
    let mut v53635: u32 = (v53634 as u64).wrapping_sub(v53633 as u64)
        as u32;
    let mut v53636: u32 = (v53635 as u64
        ^ 1537687994 as u64 as u64) as u32;
    let mut v53637: u32 = (v53636 as u64 >> v53578) as u32;
    let mut v53638: u64 = v53637 as u64;
    (*s).v53639 = (*s)
        .v7
        .wrapping_add(18446744073709548784 as u64 as u64);
    profile_write((*s).ctx, (*s).v53639, 8 as u64, v53638);
    let mut v53641: u64 = profile_read((*s).ctx, (*s).v4780, 4 as u64);
    let mut v53642: u32 = v53641 as u32;
    let mut v53643: u32 = (v53642 as u64
        ^ 180751694 as u64 as u64) as u32;
    let mut v53644: u32 = (v53643 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53645: u32 = ((v53644 as u64) << 1 as u64)
        as u32;
    let mut v53646: u32 = (v53645 as u64
        & 252812888 as u64 as u64) as u32;
    let mut v53647: u32 = (v53644 as u64)
        .wrapping_add(126406444 as u64 as u64) as u32;
    let mut v53648: u32 = (v53647 as u64).wrapping_sub(v53646 as u64)
        as u32;
    let mut v53649: u32 = (v53648 as u64 >> 1 as u64)
        as u32;
    let mut v53650: u32 = (v53649 as u64 ^ v53642 as u64) as u32;
    let mut v53651: u32 = (v53650 as u64
        ^ 151153368 as u64 as u64) as u32;
    let mut v53652: u32 = (v53651 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v53653: u32 = ((v53652 as u64) << 1 as u64)
        as u32;
    let mut v53654: u32 = (v53653 as u64
        & 2528911826 as u64 as u64) as u32;
    let mut v53655: u32 = (v53652 as u64)
        .wrapping_add(1264455913 as u64 as u64) as u32;
    let mut v53656: u32 = (v53655 as u64).wrapping_sub(v53654 as u64)
        as u32;
    let mut v53657: u32 = (v53656 as u64
        ^ 1264455913 as u64 as u64) as u32;
    let mut v53658: u32 = ((v53657 as u64) << v53475) as u32;
    let mut v53659: u64 = v53658 as u64;
    profile_write((*s).ctx, (*s).v4780, 8 as u64, v53659);
    let mut v53661: u32 = (v53651 as u64 & v53569 as u64) as u32;
    let mut v53662: u32 = ((v53661 as u64) << 1 as u64)
        as u32;
    let mut v53663: u32 = (v53662 as u64
        & 4220145668 as u64 as u64) as u32;
    let mut v53664: u32 = (v53661 as u64)
        .wrapping_add(2110072834 as u64 as u64) as u32;
    let mut v53665: u32 = (v53664 as u64).wrapping_sub(v53663 as u64)
        as u32;
    let mut v53666: u32 = (v53665 as u64
        ^ 2110072834 as u64 as u64) as u32;
    let mut v53667: u32 = (v53666 as u64 >> v53578) as u32;
    let mut v53668: u64 = v53667 as u64;
    (*s).v53669 = (*s)
        .v7
        .wrapping_add(18446744073709548840 as u64 as u64);
    profile_write((*s).ctx, (*s).v53669, 8 as u64, v53668);
    let mut v53671: u64 = profile_read((*s).ctx, (*s).v945, 4 as u64);
    let mut v53672: u32 = v53671 as u32;
    let mut v53673: u32 = (v53672 as u64
        ^ 180751694 as u64 as u64) as u32;
    let mut v53674: u32 = (v53673 as u64 & v53458 as u64) as u32;
    let mut v53675: u32 = ((v53674 as u64) << 1 as u64)
        as u32;
    let mut v53676: u32 = (v53675 as u64
        & 2708728404 as u64 as u64) as u32;
    let mut v53677: u32 = (v53674 as u64)
        .wrapping_add(1354364202 as u64 as u64) as u32;
    let mut v53678: u32 = (v53677 as u64).wrapping_sub(v53676 as u64)
        as u32;
    let mut v53679: u32 = (v53678 as u64 >> 1 as u64)
        as u32;
    let mut v53680: u32 = (v53679 as u64 ^ v53672 as u64) as u32;
    let mut v53681: u32 = (v53680 as u64
        ^ 580581339 as u64 as u64) as u32;
    let mut v53682: u32 = (v53681 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v53683: u32 = ((v53682 as u64) << 1 as u64)
        as u32;
    let mut v53684: u32 = (v53683 as u64
        & 908895868 as u64 as u64) as u32;
    let mut v53685: u32 = (v53682 as u64)
        .wrapping_add(454447934 as u64 as u64) as u32;
    let mut v53686: u32 = (v53685 as u64).wrapping_sub(v53684 as u64)
        as u32;
    let mut v53687: u32 = (v53686 as u64
        ^ 454447934 as u64 as u64) as u32;
    let mut v53688: u32 = ((v53687 as u64) << v53475) as u32;
    let mut v53689: u64 = v53688 as u64;
    (*s).v53690 = (*s)
        .v7
        .wrapping_add(18446744073709549016 as u64 as u64);
    profile_write((*s).ctx, (*s).v53690, 8 as u64, v53689);
    let mut v53692: u32 = (v53681 as u64 & v53569 as u64) as u32;
    let mut v53693: u32 = ((v53692 as u64) << 1 as u64)
        as u32;
    let mut v53694: u32 = (v53693 as u64
        & 3209447398 as u64 as u64) as u32;
    let mut v53695: u32 = (v53692 as u64)
        .wrapping_add(1604723699 as u64 as u64) as u32;
    let mut v53696: u32 = (v53695 as u64).wrapping_sub(v53694 as u64)
        as u32;
    let mut v53697: u32 = (v53696 as u64
        ^ 1604723699 as u64 as u64) as u32;
    let mut v53698: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v53699: u32 = v53698 as u32;
    (*s).v53700 = (v53699 as u64 & 31 as u64 as u64)
        as u32;
    let mut v53701: u32 = (v53697 as u64 >> (*s).v53700) as u32;
    let mut v53702: u64 = v53701 as u64;
    (*s).v53703 = (*s)
        .v7
        .wrapping_add(18446744073709548616 as u64 as u64);
    profile_write((*s).ctx, (*s).v53703, 8 as u64, v53702);
    let mut v53705: u64 = profile_read((*s).ctx, (*s).v8506, 4 as u64);
    let mut v53706: u32 = v53705 as u32;
    let mut v53707: u32 = (v53706 as u64
        ^ 2061993755 as u64 as u64) as u32;
    let mut v53708: u32 = (v53707 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53709: u32 = ((v53708 as u64) << 1 as u64)
        as u32;
    let mut v53710: u32 = (v53709 as u64
        & 2829510542 as u64 as u64) as u32;
    let mut v53711: u32 = (v53708 as u64)
        .wrapping_add(1414755271 as u64 as u64) as u32;
    let mut v53712: u32 = (v53711 as u64).wrapping_sub(v53710 as u64)
        as u32;
    let mut v53713: u32 = (v53712 as u64 >> 1 as u64)
        as u32;
    let mut v53714: u32 = (v53713 as u64 ^ v53706 as u64) as u32;
    let mut v53715: u32 = (v53714 as u64
        ^ 1355693816 as u64 as u64) as u32;
    let mut v53716: u32 = (v53715 as u64 & v53444 as u64) as u32;
    let mut v53717: u32 = ((v53716 as u64) << 1 as u64)
        as u32;
    let mut v53718: u32 = (v53717 as u64
        & 1742142416 as u64 as u64) as u32;
    let mut v53719: u32 = (v53716 as u64)
        .wrapping_add(871071208 as u64 as u64) as u32;
    let mut v53720: u32 = (v53719 as u64).wrapping_sub(v53718 as u64)
        as u32;
    let mut v53721: u32 = (v53720 as u64
        ^ 871071208 as u64 as u64) as u32;
    let mut v53722: u32 = (v53721 as u64 >> (*s).v53700) as u32;
    let mut v53723: u64 = v53722 as u64;
    profile_write((*s).ctx, (*s).v8506, 8 as u64, v53723);
    let mut v53725: u32 = (v53715 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v53726: u32 = ((v53725 as u64) << 1 as u64)
        as u32;
    let mut v53727: u32 = (v53726 as u64
        & 1299150102 as u64 as u64) as u32;
    let mut v53728: u32 = (v53725 as u64)
        .wrapping_add(649575051 as u64 as u64) as u32;
    let mut v53729: u32 = (v53728 as u64).wrapping_sub(v53727 as u64)
        as u32;
    let mut v53730: u32 = (v53729 as u64
        ^ 649575051 as u64 as u64) as u32;
    let mut v53731: u32 = ((v53730 as u64) << v53345) as u32;
    let mut v53732: u64 = v53731 as u64;
    (*s).v53733 = (*s)
        .v7
        .wrapping_add(18446744073709548744 as u64 as u64);
    profile_write((*s).ctx, (*s).v53733, 8 as u64, v53732);
    let mut v53735: u64 = profile_read((*s).ctx, (*s).v5748, 8 as u64);
    let mut v53736: u32 = v53735 as u32;
    let mut v53737: u32 = (v53736 as u64
        ^ 180751694 as u64 as u64) as u32;
    let mut v53738: u32 = (v53737 as u64 & v53458 as u64) as u32;
    let mut v53739: u32 = ((v53738 as u64) << 1 as u64)
        as u32;
    let mut v53740: u32 = (v53739 as u64
        & 4201103142 as u64 as u64) as u32;
    let mut v53741: u32 = (v53738 as u64)
        .wrapping_add(2100551571 as u64 as u64) as u32;
    let mut v53742: u32 = (v53741 as u64).wrapping_sub(v53740 as u64)
        as u32;
    let mut v53743: u32 = (v53742 as u64 >> 1 as u64)
        as u32;
    let mut v53744: u32 = (v53743 as u64 ^ v53736 as u64) as u32;
    let mut v53745: u32 = (v53744 as u64
        ^ 878699143 as u64 as u64) as u32;
    let mut v53746: u32 = (v53745 as u64 & v53444 as u64) as u32;
    let mut v53747: u32 = ((v53746 as u64) << 1 as u64)
        as u32;
    let mut v53748: u32 = (v53747 as u64
        & 542439770 as u64 as u64) as u32;
    let mut v53749: u32 = (v53746 as u64)
        .wrapping_add(271219885 as u64 as u64) as u32;
    let mut v53750: u32 = (v53749 as u64).wrapping_sub(v53748 as u64)
        as u32;
    let mut v53751: u32 = (v53750 as u64
        ^ 271219885 as u64 as u64) as u32;
    let mut v53752: u32 = (v53751 as u64 >> v53578) as u32;
    let mut v53753: u64 = v53752 as u64;
    profile_write((*s).ctx, (*s).v5748, 8 as u64, v53753);
    let mut v53755: u32 = (v53745 as u64 & v53336 as u64) as u32;
    let mut v53756: u32 = ((v53755 as u64) << 1 as u64)
        as u32;
    let mut v53757: u32 = (v53756 as u64
        & 1704439130 as u64 as u64) as u32;
    let mut v53758: u32 = (v53755 as u64)
        .wrapping_add(852219565 as u64 as u64) as u32;
    let mut v53759: u32 = (v53758 as u64).wrapping_sub(v53757 as u64)
        as u32;
    let mut v53760: u32 = (v53759 as u64
        ^ 852219565 as u64 as u64) as u32;
    let mut v53761: u32 = ((v53760 as u64) << v53475) as u32;
    let mut v53762: u64 = v53761 as u64;
    (*s).v53763 = (*s)
        .v7
        .wrapping_add(18446744073709548672 as u64 as u64);
    profile_write((*s).ctx, (*s).v53763, 8 as u64, v53762);
    let mut v53765: u64 = profile_read((*s).ctx, (*s).v4727, 4 as u64);
    let mut v53766: u32 = v53765 as u32;
    let mut v53767: u32 = (v53766 as u64
        ^ 1501969631 as u64 as u64) as u32;
    let mut v53768: u32 = (v53767 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53769: u32 = ((v53768 as u64) << 1 as u64)
        as u32;
    let mut v53770: u32 = (v53769 as u64
        & 2433587326 as u64 as u64) as u32;
    let mut v53771: u32 = (v53768 as u64)
        .wrapping_add(1216793663 as u64 as u64) as u32;
    let mut v53772: u32 = (v53771 as u64).wrapping_sub(v53770 as u64)
        as u32;
    let mut v53773: u32 = (v53772 as u64 >> 1 as u64)
        as u32;
    let mut v53774: u32 = (v53773 as u64 ^ v53766 as u64) as u32;
    let mut v53775: u32 = (v53774 as u64
        ^ 2110085824 as u64 as u64) as u32;
    let mut v53776: u32 = (v53775 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v53777: u32 = ((v53776 as u64) << 1 as u64)
        as u32;
    let mut v53778: u32 = (v53777 as u64
        & 606922876 as u64 as u64) as u32;
    let mut v53779: u32 = (v53776 as u64)
        .wrapping_add(303461438 as u64 as u64) as u32;
    let mut v53780: u32 = (v53779 as u64).wrapping_sub(v53778 as u64)
        as u32;
    let mut v53781: u32 = (v53780 as u64
        ^ 303461438 as u64 as u64) as u32;
    let mut v53782: u32 = ((v53781 as u64) << v53345) as u32;
    let mut v53783: u64 = v53782 as u64;
    profile_write((*s).ctx, (*s).v4727, 8 as u64, v53783);
    let mut v53785: u32 = (v53775 as u64 & v53444 as u64) as u32;
    let mut v53786: u32 = ((v53785 as u64) << 1 as u64)
        as u32;
    let mut v53787: u32 = (v53786 as u64
        & 3151903788 as u64 as u64) as u32;
    let mut v53788: u32 = (v53785 as u64)
        .wrapping_add(1575951894 as u64 as u64) as u32;
    let mut v53789: u32 = (v53788 as u64).wrapping_sub(v53787 as u64)
        as u32;
    let mut v53790: u32 = (v53789 as u64
        ^ 1575951894 as u64 as u64) as u32;
    let mut v53791: u32 = (v53790 as u64 >> (*s).v53700) as u32;
    let mut v53792: u64 = v53791 as u64;
    (*s).v53793 = (*s)
        .v7
        .wrapping_add(18446744073709548360 as u64 as u64);
    profile_write((*s).ctx, (*s).v53793, 8 as u64, v53792);
    let mut v53795: u64 = profile_read((*s).ctx, (*s).v1189, 8 as u64);
    let mut v53796: u32 = v53795 as u32;
    let mut v53797: u32 = (v53796 as u64
        ^ 359586822 as u64 as u64) as u32;
    let mut v53798: u32 = (v53797 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53799: u32 = ((v53798 as u64) << 1 as u64)
        as u32;
    let mut v53800: u32 = (v53799 as u64
        & 1175578428 as u64 as u64) as u32;
    let mut v53801: u32 = (v53798 as u64)
        .wrapping_add(587789214 as u64 as u64) as u32;
    let mut v53802: u32 = (v53801 as u64).wrapping_sub(v53800 as u64)
        as u32;
    let mut v53803: u32 = (v53802 as u64 >> 1 as u64)
        as u32;
    let mut v53804: u32 = (v53803 as u64 ^ v53796 as u64) as u32;
    let mut v53805: u32 = (v53804 as u64
        ^ 82486729 as u64 as u64) as u32;
    let mut v53806: u32 = (v53805 as u64 & v53569 as u64) as u32;
    let mut v53807: u32 = ((v53806 as u64) << 1 as u64)
        as u32;
    let mut v53808: u32 = (v53807 as u64
        & 1341017060 as u64 as u64) as u32;
    let mut v53809: u32 = (v53806 as u64)
        .wrapping_add(670508530 as u64 as u64) as u32;
    let mut v53810: u32 = (v53809 as u64).wrapping_sub(v53808 as u64)
        as u32;
    let mut v53811: u32 = (v53810 as u64
        ^ 670508530 as u64 as u64) as u32;
    let mut v53812: u32 = (v53811 as u64 >> v53578) as u32;
    let mut v53813: u64 = v53812 as u64;
    profile_write((*s).ctx, (*s).v1189, 8 as u64, v53813);
    let mut v53815: u32 = (v53805 as u64 & v53336 as u64) as u32;
    let mut v53816: u32 = ((v53815 as u64) << 1 as u64)
        as u32;
    let mut v53817: u32 = (v53816 as u64
        & 3880575050 as u64 as u64) as u32;
    let mut v53818: u32 = (v53815 as u64)
        .wrapping_add(1940287525 as u64 as u64) as u32;
    let mut v53819: u32 = (v53818 as u64).wrapping_sub(v53817 as u64)
        as u32;
    let mut v53820: u32 = (v53819 as u64
        ^ 1940287525 as u64 as u64) as u32;
    let mut v53821: u32 = ((v53820 as u64) << v53345) as u32;
    let mut v53822: u64 = v53821 as u64;
    (*s).v53823 = (*s)
        .v7
        .wrapping_add(18446744073709548544 as u64 as u64);
    profile_write((*s).ctx, (*s).v53823, 8 as u64, v53822);
    let mut v53825: u64 = profile_read((*s).ctx, (*s).v5704, 4 as u64);
    let mut v53826: u32 = v53825 as u32;
    let mut v53827: u32 = (v53826 as u64
        ^ 1501969631 as u64 as u64) as u32;
    let mut v53828: u32 = (v53827 as u64 & v53458 as u64) as u32;
    let mut v53829: u32 = ((v53828 as u64) << 1 as u64)
        as u32;
    let mut v53830: u32 = (v53829 as u64
        & 3495040168 as u64 as u64) as u32;
    let mut v53831: u32 = (v53828 as u64)
        .wrapping_add(1747520084 as u64 as u64) as u32;
    let mut v53832: u32 = (v53831 as u64).wrapping_sub(v53830 as u64)
        as u32;
    let mut v53833: u32 = (v53832 as u64 >> 1 as u64)
        as u32;
    let mut v53834: u32 = (v53833 as u64 ^ v53826 as u64) as u32;
    let mut v53835: u32 = (v53834 as u64
        ^ 1838332405 as u64 as u64) as u32;
    let mut v53836: u32 = (v53835 as u64 & v53336 as u64) as u32;
    let mut v53837: u32 = ((v53836 as u64) << 1 as u64)
        as u32;
    let mut v53838: u32 = (v53837 as u64
        & 352200008 as u64 as u64) as u32;
    let mut v53839: u32 = (v53836 as u64)
        .wrapping_add(176100004 as u64 as u64) as u32;
    let mut v53840: u32 = (v53839 as u64).wrapping_sub(v53838 as u64)
        as u32;
    let mut v53841: u32 = (v53840 as u64
        ^ 176100004 as u64 as u64) as u32;
    let mut v53842: u32 = ((v53841 as u64) << v53345) as u32;
    let mut v53843: u64 = v53842 as u64;
    profile_write((*s).ctx, (*s).v5704, 8 as u64, v53843);
    let mut v53845: u32 = (v53835 as u64 & v53444 as u64) as u32;
    let mut v53846: u32 = ((v53845 as u64) << 1 as u64)
        as u32;
    let mut v53847: u32 = (v53846 as u64
        & 3460626066 as u64 as u64) as u32;
    let mut v53848: u32 = (v53845 as u64)
        .wrapping_add(1730313033 as u64 as u64) as u32;
    let mut v53849: u32 = (v53848 as u64).wrapping_sub(v53847 as u64)
        as u32;
    let mut v53850: u32 = (v53849 as u64
        ^ 1730313033 as u64 as u64) as u32;
    let mut v53851: u32 = (v53850 as u64 >> (*s).v53700) as u32;
    let mut v53852: u64 = v53851 as u64;
    (*s).v53853 = (*s)
        .v7
        .wrapping_add(18446744073709548256 as u64 as u64);
    profile_write((*s).ctx, (*s).v53853, 8 as u64, v53852);
    let mut v53855: u64 = profile_read((*s).ctx, (*s).v8419, 4 as u64);
    let mut v53856: u32 = v53855 as u32;
    let mut v53857: u32 = (v53856 as u64
        ^ 1917152440 as u64 as u64) as u32;
    let mut v53858: u32 = (v53857 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53859: u32 = ((v53858 as u64) << 1 as u64)
        as u32;
    let mut v53860: u32 = (v53859 as u64
        & 3490528156 as u64 as u64) as u32;
    let mut v53861: u32 = (v53858 as u64)
        .wrapping_add(1745264078 as u64 as u64) as u32;
    let mut v53862: u32 = (v53861 as u64).wrapping_sub(v53860 as u64)
        as u32;
    let mut v53863: u32 = (v53862 as u64 >> 1 as u64)
        as u32;
    let mut v53864: u32 = (v53863 as u64 ^ v53856 as u64) as u32;
    let mut v53865: u32 = (v53864 as u64
        ^ 1179001439 as u64 as u64) as u32;
    let mut v53866: u32 = (v53865 as u64 & v53569 as u64) as u32;
    let mut v53867: u32 = ((v53866 as u64) << 1 as u64)
        as u32;
    let mut v53868: u32 = (v53867 as u64
        & 4167431128 as u64 as u64) as u32;
    let mut v53869: u32 = (v53866 as u64)
        .wrapping_add(2083715564 as u64 as u64) as u32;
    let mut v53870: u32 = (v53869 as u64).wrapping_sub(v53868 as u64)
        as u32;
    let mut v53871: u32 = (v53870 as u64
        ^ 2083715564 as u64 as u64) as u32;
    let mut v53872: u32 = (v53871 as u64 >> (*s).v53700) as u32;
    let mut v53873: u64 = v53872 as u64;
    profile_write((*s).ctx, (*s).v8419, 8 as u64, v53873);
    let mut v53875: u32 = (v53865 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v53876: u32 = ((v53875 as u64) << 1 as u64)
        as u32;
    let mut v53877: u32 = (v53876 as u64
        & 2795850576 as u64 as u64) as u32;
    let mut v53878: u32 = (v53875 as u64)
        .wrapping_add(1397925288 as u64 as u64) as u32;
    let mut v53879: u32 = (v53878 as u64).wrapping_sub(v53877 as u64)
        as u32;
    let mut v53880: u32 = (v53879 as u64
        ^ 1397925288 as u64 as u64) as u32;
    let mut v53881: u32 = ((v53880 as u64) << v53345) as u32;
    let mut v53882: u64 = v53881 as u64;
    (*s).v53883 = (*s)
        .v7
        .wrapping_add(18446744073709548368 as u64 as u64);
    profile_write((*s).ctx, (*s).v53883, 8 as u64, v53882);
    let mut v53885: u64 = profile_read((*s).ctx, (*s).v4131, 8 as u64);
    let mut v53886: u32 = v53885 as u32;
    let mut v53887: u32 = (v53886 as u64
        ^ 3997862171 as u64 as u64) as u32;
    let mut v53888: u32 = (v53887 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53889: u32 = ((v53888 as u64) << 1 as u64)
        as u32;
    let mut v53890: u32 = (v53889 as u64
        & 3453589656 as u64 as u64) as u32;
    let mut v53891: u32 = (v53888 as u64)
        .wrapping_add(1726794828 as u64 as u64) as u32;
    let mut v53892: u32 = (v53891 as u64).wrapping_sub(v53890 as u64)
        as u32;
    let mut v53893: u32 = (v53892 as u64 >> 1 as u64)
        as u32;
    let mut v53894: u32 = (v53893 as u64 ^ v53886 as u64) as u32;
    let mut v53895: u32 = (v53894 as u64
        ^ 3711758141 as u64 as u64) as u32;
    let mut v53896: u32 = (v53895 as u64 & v53336 as u64) as u32;
    let mut v53897: u32 = ((v53896 as u64) << 1 as u64)
        as u32;
    let mut v53898: u32 = (v53897 as u64
        & 3275396722 as u64 as u64) as u32;
    let mut v53899: u32 = (v53896 as u64)
        .wrapping_add(1637698361 as u64 as u64) as u32;
    let mut v53900: u32 = (v53899 as u64).wrapping_sub(v53898 as u64)
        as u32;
    let mut v53901: u32 = (v53900 as u64
        ^ 1637698361 as u64 as u64) as u32;
    let mut v53902: u32 = ((v53901 as u64) << v53345) as u32;
    let mut v53903: u64 = v53902 as u64;
    profile_write((*s).ctx, (*s).v4131, 8 as u64, v53903);
    let mut v53905: u32 = (v53895 as u64 & v53444 as u64) as u32;
    let mut v53906: u32 = ((v53905 as u64) << 1 as u64)
        as u32;
    let mut v53907: u32 = (v53906 as u64
        & 1330003916 as u64 as u64) as u32;
    let mut v53908: u32 = (v53905 as u64)
        .wrapping_add(665001958 as u64 as u64) as u32;
    let mut v53909: u32 = (v53908 as u64).wrapping_sub(v53907 as u64)
        as u32;
    let mut v53910: u32 = (v53909 as u64
        ^ 665001958 as u64 as u64) as u32;
    let mut v53911: u32 = (v53910 as u64 >> v53578) as u32;
    let mut v53912: u64 = v53911 as u64;
    (*s).v53913 = (*s)
        .v7
        .wrapping_add(18446744073709548376 as u64 as u64);
    profile_write((*s).ctx, (*s).v53913, 8 as u64, v53912);
    let mut v53915: u64 = profile_read((*s).ctx, (*s).v3403, 8 as u64);
    let mut v53916: u32 = v53915 as u32;
    let mut v53917: u32 = (v53916 as u64
        ^ 1009201461 as u64 as u64) as u32;
    let mut v53918: u32 = (v53917 as u64 & v53458 as u64) as u32;
    let mut v53919: u32 = ((v53918 as u64) << 1 as u64)
        as u32;
    let mut v53920: u32 = (v53919 as u64
        & 3455645846 as u64 as u64) as u32;
    let mut v53921: u32 = (v53918 as u64)
        .wrapping_add(1727822923 as u64 as u64) as u32;
    let mut v53922: u32 = (v53921 as u64).wrapping_sub(v53920 as u64)
        as u32;
    let mut v53923: u32 = (v53922 as u64 >> 1 as u64)
        as u32;
    let mut v53924: u32 = (v53923 as u64 ^ v53916 as u64) as u32;
    let mut v53925: u32 = (v53924 as u64
        ^ 257494800 as u64 as u64) as u32;
    let mut v53926: u32 = (v53925 as u64 & v53336 as u64) as u32;
    let mut v53927: u32 = ((v53926 as u64) << 1 as u64)
        as u32;
    let mut v53928: u32 = (v53927 as u64
        & 112179222 as u64 as u64) as u32;
    let mut v53929: u32 = (v53926 as u64)
        .wrapping_add(56089611 as u64 as u64) as u32;
    let mut v53930: u32 = (v53929 as u64).wrapping_sub(v53928 as u64)
        as u32;
    let mut v53931: u32 = (v53930 as u64
        ^ 56089611 as u64 as u64) as u32;
    let mut v53932: u64 = profile_read((*s).ctx, (*s).v818, 4 as u64);
    let mut v53933: u32 = v53932 as u32;
    let mut v53934: u32 = (v53933 as u64
        & 31 as u64 as u64) as u32;
    let mut v53935: u32 = ((v53931 as u64) << v53934) as u32;
    let mut v53936: u64 = v53935 as u64;
    profile_write((*s).ctx, (*s).v3403, 8 as u64, v53936);
    let mut v53938: u32 = (v53925 as u64 & v53444 as u64) as u32;
    let mut v53939: u32 = ((v53938 as u64) << 1 as u64)
        as u32;
    let mut v53940: u32 = (v53939 as u64
        & 195820800 as u64 as u64) as u32;
    let mut v53941: u32 = (v53938 as u64)
        .wrapping_add(97910400 as u64 as u64) as u32;
    let mut v53942: u32 = (v53941 as u64).wrapping_sub(v53940 as u64)
        as u32;
    let mut v53943: u32 = (v53942 as u64
        ^ 97910400 as u64 as u64) as u32;
    let mut v53944: u32 = (v53943 as u64 >> (*s).v53700) as u32;
    let mut v53945: u64 = v53944 as u64;
    (*s).v53946 = (*s)
        .v7
        .wrapping_add(18446744073709548472 as u64 as u64);
    profile_write((*s).ctx, (*s).v53946, 8 as u64, v53945);
    let mut v53948: u64 = profile_read((*s).ctx, (*s).v8005, 4 as u64);
    let mut v53949: u32 = v53948 as u32;
    let mut v53950: u32 = (v53949 as u64
        ^ 1170088208 as u64 as u64) as u32;
    let mut v53951: u32 = (v53950 as u64 & v53458 as u64) as u32;
    let mut v53952: u32 = ((v53951 as u64) << 1 as u64)
        as u32;
    let mut v53953: u32 = (v53952 as u64
        & 579052006 as u64 as u64) as u32;
    let mut v53954: u32 = (v53951 as u64)
        .wrapping_add(289526003 as u64 as u64) as u32;
    let mut v53955: u32 = (v53954 as u64).wrapping_sub(v53953 as u64)
        as u32;
    let mut v53956: u32 = (v53955 as u64 >> 1 as u64)
        as u32;
    let mut v53957: u32 = (v53956 as u64 ^ v53949 as u64) as u32;
    let mut v53958: u32 = (v53957 as u64
        ^ 1293863273 as u64 as u64) as u32;
    let mut v53959: u32 = (v53958 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v53960: u32 = (v53958 as u64 & v53569 as u64) as u32;
    let mut v53961: u32 = ((v53960 as u64) << 1 as u64)
        as u32;
    let mut v53962: u32 = (v53961 as u64
        & 3143130488 as u64 as u64) as u32;
    let mut v53963: u32 = (v53960 as u64)
        .wrapping_add(1571565244 as u64 as u64) as u32;
    let mut v53964: u32 = (v53963 as u64).wrapping_sub(v53962 as u64)
        as u32;
    let mut v53965: u32 = (v53964 as u64
        ^ 1571565244 as u64 as u64) as u32;
    let mut v53966: u32 = (v53965 as u64 >> (*s).v53700) as u32;
    let mut v53967: u64 = v53966 as u64;
    profile_write((*s).ctx, (*s).v8005, 8 as u64, v53967);
    let mut v53969: u32 = ((v53959 as u64) << 1 as u64)
        as u32;
    let mut v53970: u32 = (v53969 as u64
        & 3883262438 as u64 as u64) as u32;
    let mut v53971: u32 = (v53959 as u64)
        .wrapping_add(1941631219 as u64 as u64) as u32;
    let mut v53972: u32 = (v53971 as u64).wrapping_sub(v53970 as u64)
        as u32;
    let mut v53973: u32 = (v53972 as u64
        ^ 1941631219 as u64 as u64) as u32;
    let mut v53974: u32 = ((v53973 as u64) << v53934) as u32;
    let mut v53975: u64 = v53974 as u64;
    (*s).v53976 = (*s)
        .v7
        .wrapping_add(18446744073709548296 as u64 as u64);
    profile_write((*s).ctx, (*s).v53976, 8 as u64, v53975);
    let mut v53978: u64 = profile_read((*s).ctx, (*s).v8304, 4 as u64);
    let mut v53979: u32 = v53978 as u32;
    let mut v53980: u32 = (v53979 as u64
        ^ 169524499 as u64 as u64) as u32;
    let mut v53981: u32 = (v53980 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v53982: u32 = ((v53981 as u64) << 1 as u64)
        as u32;
    let mut v53983: u32 = (v53982 as u64
        & 870355486 as u64 as u64) as u32;
    let mut v53984: u32 = (v53981 as u64)
        .wrapping_add(435177743 as u64 as u64) as u32;
    let mut v53985: u32 = (v53984 as u64).wrapping_sub(v53983 as u64)
        as u32;
    let mut v53986: u32 = (v53985 as u64 >> 1 as u64)
        as u32;
    let mut v53987: u32 = (v53986 as u64 ^ v53979 as u64) as u32;
    let mut v53988: u32 = (v53987 as u64
        ^ 115513748 as u64 as u64) as u32;
    let mut v53989: u32 = (v53988 as u64 & v53336 as u64) as u32;
    let mut v53990: u32 = ((v53989 as u64) << 1 as u64)
        as u32;
    let mut v53991: u32 = (v53990 as u64
        & 4110950240 as u64 as u64) as u32;
    let mut v53992: u32 = (v53989 as u64)
        .wrapping_add(2055475120 as u64 as u64) as u32;
    let mut v53993: u32 = (v53992 as u64).wrapping_sub(v53991 as u64)
        as u32;
    let mut v53994: u32 = (v53993 as u64
        ^ 2055475120 as u64 as u64) as u32;
    let mut v53995: u32 = ((v53994 as u64) << v53345) as u32;
    let mut v53996: u64 = v53995 as u64;
    profile_write((*s).ctx, (*s).v8304, 8 as u64, v53996);
    let mut v53998: u32 = (v53988 as u64 & v53444 as u64) as u32;
    let mut v53999: u32 = ((v53998 as u64) << 1 as u64)
        as u32;
    let mut v54000: u32 = (v53999 as u64
        & 1652281994 as u64 as u64) as u32;
    let mut v54001: u32 = (v53998 as u64)
        .wrapping_add(826140997 as u64 as u64) as u32;
    let mut v54002: u32 = (v54001 as u64).wrapping_sub(v54000 as u64)
        as u32;
    let mut v54003: u32 = (v54002 as u64
        ^ 826140997 as u64 as u64) as u32;
    let mut v54004: u32 = (v54003 as u64 >> (*s).v53700) as u32;
    let mut v54005: u64 = v54004 as u64;
    (*s).v54006 = (*s)
        .v7
        .wrapping_add(18446744073709548304 as u64 as u64);
    profile_write((*s).ctx, (*s).v54006, 8 as u64, v54005);
    let mut v54008: u64 = profile_read((*s).ctx, (*s).v3285, 8 as u64);
    let mut v54009: u32 = v54008 as u32;
    let mut v54010: u32 = (v54009 as u64
        ^ 87548656 as u64 as u64) as u32;
    let mut v54011: u64 = v54010 as u64;
    let mut v54012: u32 = (v54009 as u64
        ^ 1610612736 as u64 as u64) as u32;
    let mut v54013: u64 = v54012 as u64;
    let mut v54014: u64 = v54011 << 32 as u64;
    let mut v54015: u64 = v54014 | v54013;
    let mut v54016: u64 = v54015 >> 28 as u64;
    let mut v54017: u32 = v54016 as u32;
    let mut v54018: u32 = (v54009 as u64
        ^ 1698161392 as u64 as u64) as u32;
    let mut v54019: u32 = (v54018 as u64 & v53458 as u64) as u32;
    let mut v54020: u32 = (if 3 as u64
        & 31 as u64 == 0 as u64
    {
        v54019 as u64
    } else {
        (v54019 as u64)
            << (3 as u64 & 31 as u64)
            | v54019 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        3 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v54021: u32 = (v54020 as u64 ^ v54017 as u64) as u32;
    let mut v54022: u32 = (v54021 as u64
        ^ 2504592439 as u64 as u64) as u32;
    let mut v54023: u32 = (if 28 as u64
        & 31 as u64 == 0 as u64
    {
        v54022 as u64
    } else {
        (v54022 as u64)
            << (28 as u64 & 31 as u64)
            | v54022 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        28 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v54024: u32 = (v54023 as u64
        ^ 2035585219 as u64 as u64) as u32;
    let mut v54025: u32 = (v54024 as u64 & v53569 as u64) as u32;
    let mut v54026: u32 = ((v54025 as u64) << 1 as u64)
        as u32;
    let mut v54027: u32 = (v54026 as u64
        & 2739642898 as u64 as u64) as u32;
    let mut v54028: u32 = (v54025 as u64)
        .wrapping_add(1369821449 as u64 as u64) as u32;
    let mut v54029: u32 = (v54028 as u64).wrapping_sub(v54027 as u64)
        as u32;
    let mut v54030: u32 = (v54029 as u64
        ^ 1369821449 as u64 as u64) as u32;
    let mut v54031: u32 = (v54030 as u64 >> v53578) as u32;
    let mut v54032: u64 = v54031 as u64;
    (*s).v54033 = (*s)
        .v7
        .wrapping_add(18446744073709548392 as u64 as u64);
    profile_write((*s).ctx, (*s).v54033, 8 as u64, v54032);
    let mut v54035: u32 = (v54024 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v54036: u32 = ((v54035 as u64) << 1 as u64)
        as u32;
    let mut v54037: u32 = (v54036 as u64
        & 3420816702 as u64 as u64) as u32;
    let mut v54038: u32 = (v54035 as u64)
        .wrapping_add(1710408351 as u64 as u64) as u32;
    let mut v54039: u32 = (v54038 as u64).wrapping_sub(v54037 as u64)
        as u32;
    let mut v54040: u32 = (v54039 as u64
        ^ 1710408351 as u64 as u64) as u32;
    let mut v54041: u32 = ((v54040 as u64) << v53934) as u32;
    let mut v54042: u64 = v54041 as u64;
    (*s).v54043 = (*s)
        .v7
        .wrapping_add(18446744073709548144 as u64 as u64);
    profile_write((*s).ctx, (*s).v54043, 8 as u64, v54042);
    let mut v54045: u64 = profile_read((*s).ctx, (*s).v5101, 8 as u64);
    let mut v54046: u64 = v54045 & v53457;
    let mut v54047: u32 = v54046 as u32;
    let mut v54048: u32 = ((v54047 as u64) << 1 as u64)
        as u32;
    let mut v54049: u32 = (v54048 as u64
        & 2690494910 as u64 as u64) as u32;
    let mut v54050: u32 = (v54047 as u64)
        .wrapping_add(1345247455 as u64 as u64) as u32;
    let mut v54051: u32 = (v54050 as u64).wrapping_sub(v54049 as u64)
        as u32;
    let mut v54052: u32 = (v54051 as u64 >> 1 as u64)
        as u32;
    let mut v54053: u64 = profile_read((*s).ctx, (*s).v4804, 4 as u64);
    let mut v54054: u32 = v54053 as u32;
    let mut v54055: u32 = (v54052 as u64 ^ v54054 as u64) as u32;
    let mut v54056: u32 = (v54055 as u64
        ^ 2049649772 as u64 as u64) as u32;
    let mut v54057: u32 = (v54056 as u64 & v53336 as u64) as u32;
    let mut v54058: u32 = ((v54057 as u64) << 1 as u64)
        as u32;
    let mut v54059: u32 = (v54058 as u64
        & 841507850 as u64 as u64) as u32;
    let mut v54060: u32 = (v54057 as u64)
        .wrapping_add(420753925 as u64 as u64) as u32;
    let mut v54061: u32 = (v54060 as u64).wrapping_sub(v54059 as u64)
        as u32;
    let mut v54062: u32 = (v54061 as u64
        ^ 420753925 as u64 as u64) as u32;
    let mut v54063: u32 = ((v54062 as u64) << v53934) as u32;
    let mut v54064: u64 = v54063 as u64;
    profile_write((*s).ctx, (*s).v5101, 8 as u64, v54064);
    let mut v54066: u32 = (v54056 as u64 & v53569 as u64) as u32;
    let mut v54067: u32 = ((v54066 as u64) << 1 as u64)
        as u32;
    let mut v54068: u32 = (v54067 as u64
        & 2665752146 as u64 as u64) as u32;
    let mut v54069: u32 = (v54066 as u64)
        .wrapping_add(1332876073 as u64 as u64) as u32;
    let mut v54070: u32 = (v54069 as u64).wrapping_sub(v54068 as u64)
        as u32;
    let mut v54071: u32 = (v54070 as u64
        ^ 1332876073 as u64 as u64) as u32;
    let mut v54072: u32 = (v54071 as u64 >> (*s).v53700) as u32;
    let mut v54073: u64 = v54072 as u64;
    (*s).v54074 = (*s)
        .v7
        .wrapping_add(18446744073709548400 as u64 as u64);
    profile_write((*s).ctx, (*s).v54074, 8 as u64, v54073);
    let mut v54076: u64 = profile_read((*s).ctx, (*s).v1855, 8 as u64);
    let mut v54077: u32 = v54076 as u32;
    let mut v54078: u32 = (v54077 as u64
        ^ 1379680259 as u64 as u64) as u32;
    let mut v54079: u32 = (v54078 as u64 & v53458 as u64) as u32;
    let mut v54080: u32 = ((v54079 as u64) << 1 as u64)
        as u32;
    let mut v54081: u32 = (v54080 as u64
        & 3057548752 as u64 as u64) as u32;
    let mut v54082: u32 = (v54079 as u64)
        .wrapping_add(1528774376 as u64 as u64) as u32;
    let mut v54083: u32 = (v54082 as u64).wrapping_sub(v54081 as u64)
        as u32;
    let mut v54084: u32 = (v54083 as u64 >> 1 as u64)
        as u32;
    let mut v54085: u32 = (v54084 as u64 ^ v54077 as u64) as u32;
    let mut v54086: u32 = (v54085 as u64
        ^ 2142494583 as u64 as u64) as u32;
    let mut v54087: u32 = (v54086 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v54088: u32 = ((v54087 as u64) << 1 as u64)
        as u32;
    let mut v54089: u32 = (v54088 as u64
        & 365999280 as u64 as u64) as u32;
    let mut v54090: u32 = (v54087 as u64)
        .wrapping_add(182999640 as u64 as u64) as u32;
    let mut v54091: u32 = (v54090 as u64).wrapping_sub(v54089 as u64)
        as u32;
    let mut v54092: u32 = (v54091 as u64
        ^ 182999640 as u64 as u64) as u32;
    let mut v54093: u32 = ((v54092 as u64) << v53934) as u32;
    let mut v54094: u64 = v54093 as u64;
    (*s).v54095 = (*s)
        .v7
        .wrapping_add(18446744073709548408 as u64 as u64);
    profile_write((*s).ctx, (*s).v54095, 8 as u64, v54094);
    let mut v54097: u32 = (v54086 as u64 & v53444 as u64) as u32;
    let mut v54098: u32 = ((v54097 as u64) << 1 as u64)
        as u32;
    let mut v54099: u32 = (v54098 as u64
        & 2305370176 as u64 as u64) as u32;
    let mut v54100: u32 = (v54097 as u64)
        .wrapping_add(1152685088 as u64 as u64) as u32;
    let mut v54101: u32 = (v54100 as u64).wrapping_sub(v54099 as u64)
        as u32;
    let mut v54102: u32 = (v54101 as u64
        ^ 1152685088 as u64 as u64) as u32;
    let mut v54103: u32 = (v54102 as u64 >> v53578) as u32;
    let mut v54104: u64 = v54103 as u64;
    (*s).v54105 = (*s)
        .v7
        .wrapping_add(18446744073709548416 as u64 as u64);
    profile_write((*s).ctx, (*s).v54105, 8 as u64, v54104);
    let mut v54107: u64 = profile_read((*s).ctx, (*s).v3566, 8 as u64);
    let mut v54108: u32 = v54107 as u32;
    let mut v54109: u32 = (v54108 as u64
        ^ 1432187361 as u64 as u64) as u32;
    let mut v54110: u32 = (v54109 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v54111: u32 = ((v54110 as u64) << 1 as u64)
        as u32;
    let mut v54112: u32 = (v54111 as u64
        & 759654724 as u64 as u64) as u32;
    let mut v54113: u32 = (v54110 as u64)
        .wrapping_add(379827362 as u64 as u64) as u32;
    let mut v54114: u32 = (v54113 as u64).wrapping_sub(v54112 as u64)
        as u32;
    let mut v54115: u32 = (v54114 as u64 >> 1 as u64)
        as u32;
    let mut v54116: u32 = (v54115 as u64 ^ v54108 as u64) as u32;
    let mut v54117: u32 = (v54116 as u64
        ^ 1577888688 as u64 as u64) as u32;
    let mut v54118: u32 = (v54117 as u64 & v53569 as u64) as u32;
    let mut v54119: u32 = ((v54118 as u64) << 1 as u64)
        as u32;
    let mut v54120: u32 = (v54119 as u64
        & 3915665070 as u64 as u64) as u32;
    let mut v54121: u32 = (v54118 as u64)
        .wrapping_add(1957832535 as u64 as u64) as u32;
    let mut v54122: u32 = (v54121 as u64).wrapping_sub(v54120 as u64)
        as u32;
    let mut v54123: u32 = (v54122 as u64
        ^ 1957832535 as u64 as u64) as u32;
    let mut v54124: u32 = (v54123 as u64 >> v53578) as u32;
    let mut v54125: u64 = v54124 as u64;
    profile_write((*s).ctx, (*s).v3566, 8 as u64, v54125);
    let mut v54127: u32 = (v54117 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v54128: u32 = ((v54127 as u64) << 1 as u64)
        as u32;
    let mut v54129: u32 = (v54128 as u64
        & 2307219966 as u64 as u64) as u32;
    let mut v54130: u32 = (v54127 as u64)
        .wrapping_add(1153609983 as u64 as u64) as u32;
    let mut v54131: u32 = (v54130 as u64).wrapping_sub(v54129 as u64)
        as u32;
    let mut v54132: u32 = (v54131 as u64
        ^ 1153609983 as u64 as u64) as u32;
    let mut v54133: u32 = ((v54132 as u64) << v53934) as u32;
    let mut v54134: u64 = v54133 as u64;
    (*s).v54135 = (*s)
        .v7
        .wrapping_add(18446744073709548424 as u64 as u64);
    profile_write((*s).ctx, (*s).v54135, 8 as u64, v54134);
    let mut v54137: u64 = profile_read((*s).ctx, (*s).v9322, 4 as u64);
    let mut v54138: u32 = v54137 as u32;
    let mut v54139: u32 = (v54138 as u64
        ^ 1704898341 as u64 as u64) as u32;
    let mut v54140: u32 = (v54139 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v54141: u32 = ((v54140 as u64) << 1 as u64)
        as u32;
    let mut v54142: u32 = (v54141 as u64
        & 2228817292 as u64 as u64) as u32;
    let mut v54143: u32 = (v54140 as u64)
        .wrapping_add(1114408646 as u64 as u64) as u32;
    let mut v54144: u32 = (v54143 as u64).wrapping_sub(v54142 as u64)
        as u32;
    let mut v54145: u32 = (v54144 as u64 >> 1 as u64)
        as u32;
    let mut v54146: u32 = (v54145 as u64 ^ v54138 as u64) as u32;
    let mut v54147: u32 = (v54146 as u64
        ^ 1151921222 as u64 as u64) as u32;
    let mut v54148: u32 = (v54147 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v54149: u32 = ((v54148 as u64) << 1 as u64)
        as u32;
    let mut v54150: u32 = (v54149 as u64
        & 1780423840 as u64 as u64) as u32;
    let mut v54151: u32 = (v54148 as u64)
        .wrapping_add(890211920 as u64 as u64) as u32;
    let mut v54152: u32 = (v54151 as u64).wrapping_sub(v54150 as u64)
        as u32;
    let mut v54153: u32 = (v54152 as u64
        ^ 890211920 as u64 as u64) as u32;
    let mut v54154: u32 = ((v54153 as u64) << v53934) as u32;
    let mut v54155: u64 = v54154 as u64;
    profile_write((*s).ctx, (*s).v9322, 8 as u64, v54155);
    let mut v54157: u32 = (v54147 as u64 & v53444 as u64) as u32;
    let mut v54158: u32 = ((v54157 as u64) << 1 as u64)
        as u32;
    let mut v54159: u32 = (v54158 as u64
        & 3752831342 as u64 as u64) as u32;
    let mut v54160: u32 = (v54157 as u64)
        .wrapping_add(1876415671 as u64 as u64) as u32;
    let mut v54161: u32 = (v54160 as u64).wrapping_sub(v54159 as u64)
        as u32;
    let mut v54162: u32 = (v54161 as u64
        ^ 1876415671 as u64 as u64) as u32;
    let mut v54163: u32 = (v54162 as u64 >> (*s).v53700) as u32;
    let mut v54164: u64 = v54163 as u64;
    (*s).v54165 = (*s)
        .v7
        .wrapping_add(18446744073709548264 as u64 as u64);
    profile_write((*s).ctx, (*s).v54165, 8 as u64, v54164);
    let mut v54167: u64 = profile_read((*s).ctx, (*s).v745, 8 as u64);
    let mut v54168: u32 = v54167 as u32;
    let mut v54169: u32 = (v54168 as u64
        ^ 611365948 as u64 as u64) as u32;
    let mut v54170: u32 = (v54169 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v54171: u32 = ((v54170 as u64) << 1 as u64)
        as u32;
    let mut v54172: u32 = (v54171 as u64
        & 1830481784 as u64 as u64) as u32;
    let mut v54173: u32 = (v54170 as u64)
        .wrapping_add(915240892 as u64 as u64) as u32;
    let mut v54174: u32 = (v54173 as u64).wrapping_sub(v54172 as u64)
        as u32;
    let mut v54175: u32 = (v54174 as u64 >> 1 as u64)
        as u32;
    let mut v54176: u32 = (v54175 as u64 ^ v54168 as u64) as u32;
    let mut v54177: u32 = (v54176 as u64
        ^ 1060507618 as u64 as u64) as u32;
    let mut v54178: u64 = profile_read((*s).ctx, (*s).v466, 8 as u64);
    let mut v54179: u32 = v54178 as u32;
    let mut v54180: u32 = (v54177 as u64 & v54179 as u64) as u32;
    let mut v54181: u32 = ((v54180 as u64) << 1 as u64)
        as u32;
    let mut v54182: u32 = (v54181 as u64
        & 357732512 as u64 as u64) as u32;
    let mut v54183: u32 = (v54180 as u64)
        .wrapping_add(178866256 as u64 as u64) as u32;
    let mut v54184: u32 = (v54183 as u64).wrapping_sub(v54182 as u64)
        as u32;
    let mut v54185: u32 = (v54184 as u64
        ^ 178866256 as u64 as u64) as u32;
    let mut v54186: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v54187: u32 = v54186 as u32;
    let mut v54188: u32 = (v54187 as u64
        & 31 as u64 as u64) as u32;
    let mut v54189: u32 = ((v54185 as u64) << v54188) as u32;
    let mut v54190: u64 = v54189 as u64;
    profile_write((*s).ctx, (*s).v745, 8 as u64, v54190);
    let mut v54192: u32 = (v54177 as u64 & v53569 as u64) as u32;
    let mut v54193: u32 = ((v54192 as u64) << 1 as u64)
        as u32;
    let mut v54194: u32 = (v54193 as u64
        & 4020912208 as u64 as u64) as u32;
    let mut v54195: u32 = (v54192 as u64)
        .wrapping_add(2010456104 as u64 as u64) as u32;
    let mut v54196: u32 = (v54195 as u64).wrapping_sub(v54194 as u64)
        as u32;
    let mut v54197: u32 = (v54196 as u64
        ^ 2010456104 as u64 as u64) as u32;
    let mut v54198: u32 = (v54197 as u64 >> v53578) as u32;
    let mut v54199: u64 = v54198 as u64;
    (*s).v54200 = (*s)
        .v7
        .wrapping_add(18446744073709548480 as u64 as u64);
    profile_write((*s).ctx, (*s).v54200, 8 as u64, v54199);
    let mut v54202: u64 = profile_read((*s).ctx, (*s).v5886, 4 as u64);
    let mut v54203: u32 = v54202 as u32;
    let mut v54204: u32 = (v54203 as u64
        ^ 101201861 as u64 as u64) as u32;
    let mut v54205: u32 = (v54204 as u64 & v53458 as u64) as u32;
    let mut v54206: u32 = ((v54205 as u64) << 1 as u64)
        as u32;
    let mut v54207: u32 = (v54206 as u64
        & 1097879754 as u64 as u64) as u32;
    let mut v54208: u32 = (v54205 as u64)
        .wrapping_add(548939877 as u64 as u64) as u32;
    let mut v54209: u32 = (v54208 as u64).wrapping_sub(v54207 as u64)
        as u32;
    let mut v54210: u32 = (v54209 as u64 >> 1 as u64)
        as u32;
    let mut v54211: u32 = (v54210 as u64 ^ v54203 as u64) as u32;
    let mut v54212: u32 = (v54211 as u64
        ^ 374612983 as u64 as u64) as u32;
    let mut v54213: u32 = (v54212 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v54214: u32 = (v54212 as u64 & v53444 as u64) as u32;
    let mut v54215: u32 = ((v54214 as u64) << 1 as u64)
        as u32;
    let mut v54216: u32 = (v54215 as u64
        & 4177001138 as u64 as u64) as u32;
    let mut v54217: u32 = (v54214 as u64)
        .wrapping_add(2088500569 as u64 as u64) as u32;
    let mut v54218: u32 = (v54217 as u64).wrapping_sub(v54216 as u64)
        as u32;
    let mut v54219: u32 = (v54218 as u64
        ^ 2088500569 as u64 as u64) as u32;
    let mut v54220: u32 = (v54219 as u64 >> (*s).v53700) as u32;
    let mut v54221: u64 = v54220 as u64;
    profile_write((*s).ctx, (*s).v5886, 8 as u64, v54221);
    let mut v54223: u32 = ((v54213 as u64) << 1 as u64)
        as u32;
    let mut v54224: u32 = (v54223 as u64
        & 1599890642 as u64 as u64) as u32;
    let mut v54225: u32 = (v54213 as u64)
        .wrapping_add(799945321 as u64 as u64) as u32;
    let mut v54226: u32 = (v54225 as u64).wrapping_sub(v54224 as u64)
        as u32;
    let mut v54227: u32 = (v54226 as u64
        ^ 799945321 as u64 as u64) as u32;
    let mut v54228: u32 = ((v54227 as u64) << v53934) as u32;
    let mut v54229: u64 = v54228 as u64;
    (*s).v54230 = (*s)
        .v7
        .wrapping_add(18446744073709548488 as u64 as u64);
    profile_write((*s).ctx, (*s).v54230, 8 as u64, v54229);
    let mut v54232: u64 = profile_read((*s).ctx, (*s).v2625, 8 as u64);
    let mut v54233: u32 = v54232 as u32;
    let mut v54234: u32 = (v54233 as u64
        ^ 1378823675 as u64 as u64) as u32;
    let mut v54235: u32 = (v54234 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v54236: u32 = ((v54235 as u64) << 1 as u64)
        as u32;
    let mut v54237: u32 = (v54236 as u64
        & 1574387256 as u64 as u64) as u32;
    let mut v54238: u32 = (v54235 as u64)
        .wrapping_add(787193628 as u64 as u64) as u32;
    let mut v54239: u32 = (v54238 as u64).wrapping_sub(v54237 as u64)
        as u32;
    let mut v54240: u32 = (v54239 as u64 >> 1 as u64)
        as u32;
    let mut v54241: u32 = (v54240 as u64 ^ v54233 as u64) as u32;
    let mut v54242: u32 = (v54241 as u64
        ^ 1163584117 as u64 as u64) as u32;
    let mut v54243: u32 = (v54242 as u64 & v53444 as u64) as u32;
    let mut v54244: u32 = ((v54243 as u64) << 1 as u64)
        as u32;
    let mut v54245: u32 = (v54244 as u64
        & 1727206560 as u64 as u64) as u32;
    let mut v54246: u32 = (v54243 as u64)
        .wrapping_add(863603280 as u64 as u64) as u32;
    let mut v54247: u32 = (v54246 as u64).wrapping_sub(v54245 as u64)
        as u32;
    let mut v54248: u32 = (v54247 as u64
        ^ 863603280 as u64 as u64) as u32;
    let mut v54249: u32 = (v54248 as u64 >> (*s).v53700) as u32;
    let mut v54250: u64 = v54249 as u64;
    profile_write((*s).ctx, (*s).v2625, 8 as u64, v54250);
    let mut v54252: u32 = (v54242 as u64 & v54179 as u64) as u32;
    let mut v54253: u32 = ((v54252 as u64) << 1 as u64)
        as u32;
    let mut v54254: u32 = (v54253 as u64
        & 3933782402 as u64 as u64) as u32;
    let mut v54255: u32 = (v54252 as u64)
        .wrapping_add(1966891201 as u64 as u64) as u32;
    let mut v54256: u32 = (v54255 as u64).wrapping_sub(v54254 as u64)
        as u32;
    let mut v54257: u32 = (v54256 as u64
        ^ 1966891201 as u64 as u64) as u32;
    let mut v54258: u32 = ((v54257 as u64) << v54188) as u32;
    let mut v54259: u64 = v54258 as u64;
    (*s).v54260 = (*s)
        .v7
        .wrapping_add(18446744073709548496 as u64 as u64);
    profile_write((*s).ctx, (*s).v54260, 8 as u64, v54259);
    let mut v54262: u64 = profile_read((*s).ctx, (*s).v5910, 4 as u64);
    let mut v54263: u32 = v54262 as u32;
    let mut v54264: u32 = (v54263 as u64
        ^ 101201861 as u64 as u64) as u32;
    let mut v54265: u32 = (v54264 as u64 & v53458 as u64) as u32;
    let mut v54266: u32 = ((v54265 as u64) << 1 as u64)
        as u32;
    let mut v54267: u32 = (v54266 as u64
        & 3045106126 as u64 as u64) as u32;
    let mut v54268: u32 = (v54265 as u64)
        .wrapping_add(1522553063 as u64 as u64) as u32;
    let mut v54269: u32 = (v54268 as u64).wrapping_sub(v54267 as u64)
        as u32;
    let mut v54270: u32 = (v54269 as u64 >> 1 as u64)
        as u32;
    let mut v54271: u32 = (v54270 as u64 ^ v54263 as u64) as u32;
    let mut v54272: u32 = (v54271 as u64
        ^ 728244150 as u64 as u64) as u32;
    let mut v54273: u32 = (v54272 as u64 & v53569 as u64) as u32;
    let mut v54274: u32 = ((v54273 as u64) << 1 as u64)
        as u32;
    let mut v54275: u32 = (v54274 as u64
        & 2358828022 as u64 as u64) as u32;
    let mut v54276: u32 = (v54273 as u64)
        .wrapping_add(1179414011 as u64 as u64) as u32;
    let mut v54277: u32 = (v54276 as u64).wrapping_sub(v54275 as u64)
        as u32;
    let mut v54278: u32 = (v54277 as u64
        ^ 1179414011 as u64 as u64) as u32;
    let mut v54279: u32 = (v54278 as u64 >> v53578) as u32;
    let mut v54280: u64 = v54279 as u64;
    profile_write((*s).ctx, (*s).v5910, 8 as u64, v54280);
    let mut v54282: u32 = (v54272 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v54283: u32 = ((v54282 as u64) << 1 as u64)
        as u32;
    let mut v54284: u32 = (v54283 as u64
        & 264220060 as u64 as u64) as u32;
    let mut v54285: u32 = (v54282 as u64)
        .wrapping_add(132110030 as u64 as u64) as u32;
    let mut v54286: u32 = (v54285 as u64).wrapping_sub(v54284 as u64)
        as u32;
    let mut v54287: u32 = (v54286 as u64
        ^ 132110030 as u64 as u64) as u32;
    let mut v54288: u32 = ((v54287 as u64) << v53934) as u32;
    let mut v54289: u64 = v54288 as u64;
    (*s).v54290 = (*s)
        .v7
        .wrapping_add(18446744073709548272 as u64 as u64);
    profile_write((*s).ctx, (*s).v54290, 8 as u64, v54289);
    let mut v54292: u64 = profile_read((*s).ctx, (*s).v6514, 4 as u64);
    let mut v54293: u32 = v54292 as u32;
    let mut v54294: u32 = (v54293 as u64
        ^ 1378982781 as u64 as u64) as u32;
    let mut v54295: u32 = (v54294 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v54296: u32 = ((v54295 as u64) << 1 as u64)
        as u32;
    let mut v54297: u32 = (v54296 as u64
        & 1393692032 as u64 as u64) as u32;
    let mut v54298: u32 = (v54295 as u64)
        .wrapping_add(696846016 as u64 as u64) as u32;
    let mut v54299: u32 = (v54298 as u64).wrapping_sub(v54297 as u64)
        as u32;
    let mut v54300: u32 = (v54299 as u64 >> 1 as u64)
        as u32;
    let mut v54301: u32 = (v54300 as u64 ^ v54293 as u64) as u32;
    let mut v54302: u32 = (v54301 as u64
        ^ 1190467613 as u64 as u64) as u32;
    let mut v54303: u32 = (v54302 as u64 & v54179 as u64) as u32;
    let mut v54304: u32 = (v54302 as u64 & v53569 as u64) as u32;
    let mut v54305: u32 = ((v54304 as u64) << 1 as u64)
        as u32;
    let mut v54306: u32 = (v54305 as u64
        & 3455769506 as u64 as u64) as u32;
    let mut v54307: u32 = (v54304 as u64)
        .wrapping_add(1727884753 as u64 as u64) as u32;
    let mut v54308: u32 = (v54307 as u64).wrapping_sub(v54306 as u64)
        as u32;
    let mut v54309: u32 = (v54308 as u64
        ^ 1727884753 as u64 as u64) as u32;
    let mut v54310: u32 = (v54309 as u64 >> (*s).v53700) as u32;
    let mut v54311: u64 = v54310 as u64;
    profile_write((*s).ctx, (*s).v6514, 8 as u64, v54311);
    let mut v54313: u32 = ((v54303 as u64) << 1 as u64)
        as u32;
    let mut v54314: u32 = (v54313 as u64
        & 1384746638 as u64 as u64) as u32;
    let mut v54315: u32 = (v54303 as u64)
        .wrapping_add(692373319 as u64 as u64) as u32;
    let mut v54316: u32 = (v54315 as u64).wrapping_sub(v54314 as u64)
        as u32;
    let mut v54317: u32 = (v54316 as u64
        ^ 692373319 as u64 as u64) as u32;
    let mut v54318: u32 = ((v54317 as u64) << v54188) as u32;
    let mut v54319: u64 = v54318 as u64;
    (*s).v54320 = (*s)
        .v7
        .wrapping_add(18446744073709548552 as u64 as u64);
    profile_write((*s).ctx, (*s).v54320, 8 as u64, v54319);
    let mut v54322: u64 = profile_read((*s).ctx, (*s).v1394, 8 as u64);
    let mut v54323: u32 = v54322 as u32;
    let mut v54324: u32 = (v54323 as u64
        ^ 1232282674 as u64 as u64) as u32;
    let mut v54325: u32 = (v54324 as u64 & v53458 as u64) as u32;
    let mut v54326: u32 = ((v54325 as u64) << 1 as u64)
        as u32;
    let mut v54327: u32 = (v54326 as u64
        & 1344765000 as u64 as u64) as u32;
    let mut v54328: u32 = (v54325 as u64)
        .wrapping_add(672382500 as u64 as u64) as u32;
    let mut v54329: u32 = (v54328 as u64).wrapping_sub(v54327 as u64)
        as u32;
    let mut v54330: u32 = (v54329 as u64 >> 1 as u64)
        as u32;
    let mut v54331: u32 = (v54330 as u64 ^ v54323 as u64) as u32;
    let mut v54332: u32 = (v54331 as u64
        ^ 1568340768 as u64 as u64) as u32;
    let mut v54333: u64 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    (*s).v54334 = v54333 as u32;
    let mut v54335: u32 = (v54332 as u64 & (*s).v54334 as u64)
        as u32;
    let mut v54336: u32 = (v54332 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v54337: u32 = ((v54336 as u64) << 1 as u64)
        as u32;
    let mut v54338: u32 = (v54337 as u64
        & 3405765056 as u64 as u64) as u32;
    let mut v54339: u32 = (v54336 as u64)
        .wrapping_add(1702882528 as u64 as u64) as u32;
    let mut v54340: u32 = (v54339 as u64).wrapping_sub(v54338 as u64)
        as u32;
    let mut v54341: u32 = (v54340 as u64
        ^ 1702882528 as u64 as u64) as u32;
    let mut v54342: u32 = ((v54341 as u64) << v54188) as u32;
    let mut v54343: u64 = v54342 as u64;
    profile_write((*s).ctx, (*s).v1394, 8 as u64, v54343);
    let mut v54345: u32 = ((v54335 as u64) << 1 as u64)
        as u32;
    let mut v54346: u32 = (v54345 as u64
        & 36330872 as u64 as u64) as u32;
    let mut v54347: u32 = (v54335 as u64)
        .wrapping_add(18165436 as u64 as u64) as u32;
    let mut v54348: u32 = (v54347 as u64).wrapping_sub(v54346 as u64)
        as u32;
    let mut v54349: u32 = (v54348 as u64
        ^ 18165436 as u64 as u64) as u32;
    let mut v54350: u32 = (v54349 as u64 >> (*s).v53700) as u32;
    let mut v54351: u64 = v54350 as u64;
    (*s).v54352 = (*s)
        .v7
        .wrapping_add(18446744073709548560 as u64 as u64);
    profile_write((*s).ctx, (*s).v54352, 8 as u64, v54351);
    let mut v54354: u64 = profile_read((*s).ctx, (*s).v3399, 4 as u64);
    let mut v54355: u32 = v54354 as u32;
    let mut v54356: u32 = (v54355 as u64
        ^ 101201861 as u64 as u64) as u32;
    let mut v54357: u32 = (v54356 as u64 & v53458 as u64) as u32;
    let mut v54358: u32 = ((v54357 as u64) << 1 as u64)
        as u32;
    let mut v54359: u32 = (v54358 as u64
        & 1351099680 as u64 as u64) as u32;
    let mut v54360: u32 = (v54357 as u64)
        .wrapping_add(675549840 as u64 as u64) as u32;
    let mut v54361: u32 = (v54360 as u64).wrapping_sub(v54359 as u64)
        as u32;
    let mut v54362: u32 = (v54361 as u64 >> 1 as u64)
        as u32;
    let mut v54363: u32 = (v54362 as u64 ^ v54355 as u64) as u32;
    let mut v54364: u32 = (v54363 as u64
        ^ 304758413 as u64 as u64) as u32;
    let mut v54365: u32 = (v54364 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v54366: u32 = (v54364 as u64 & (*s).v54334 as u64)
        as u32;
    let mut v54367: u32 = ((v54366 as u64) << 1 as u64)
        as u32;
    let mut v54368: u32 = (v54367 as u64
        & 830744722 as u64 as u64) as u32;
    let mut v54369: u32 = (v54366 as u64)
        .wrapping_add(415372361 as u64 as u64) as u32;
    let mut v54370: u32 = (v54369 as u64).wrapping_sub(v54368 as u64)
        as u32;
    let mut v54371: u32 = (v54370 as u64
        ^ 415372361 as u64 as u64) as u32;
    let mut v54372: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v54373: u32 = v54372 as u32;
    let mut v54374: u32 = (v54373 as u64
        & 31 as u64 as u64) as u32;
    let mut v54375: u32 = (v54371 as u64 >> v54374) as u32;
    let mut v54376: u64 = v54375 as u64;
    profile_write((*s).ctx, (*s).v3399, 8 as u64, v54376);
    let mut v54378: u32 = ((v54365 as u64) << 1 as u64)
        as u32;
    let mut v54379: u32 = (v54378 as u64
        & 2136894830 as u64 as u64) as u32;
    let mut v54380: u32 = (v54365 as u64)
        .wrapping_add(1068447415 as u64 as u64) as u32;
    let mut v54381: u32 = (v54380 as u64).wrapping_sub(v54379 as u64)
        as u32;
    let mut v54382: u32 = (v54381 as u64
        ^ 1068447415 as u64 as u64) as u32;
    let mut v54383: u32 = ((v54382 as u64) << v53934) as u32;
    let mut v54384: u64 = v54383 as u64;
    (*s).v54385 = (*s)
        .v7
        .wrapping_add(18446744073709548568 as u64 as u64);
    profile_write((*s).ctx, (*s).v54385, 8 as u64, v54384);
    let mut v54387: u64 = profile_read((*s).ctx, (*s).v3562, 4 as u64);
    let mut v54388: u32 = v54387 as u32;
    let mut v54389: u32 = (v54388 as u64
        ^ 101201861 as u64 as u64) as u32;
    let mut v54390: u32 = (v54389 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v54391: u32 = ((v54390 as u64) << 1 as u64)
        as u32;
    let mut v54392: u32 = (v54391 as u64
        & 4086736334 as u64 as u64) as u32;
    let mut v54393: u32 = (v54390 as u64)
        .wrapping_add(2043368167 as u64 as u64) as u32;
    let mut v54394: u32 = (v54393 as u64).wrapping_sub(v54392 as u64)
        as u32;
    let mut v54395: u32 = (v54394 as u64 >> 1 as u64)
        as u32;
    let mut v54396: u32 = (v54395 as u64 ^ v54388 as u64) as u32;
    let mut v54397: u32 = (v54396 as u64
        ^ 988651190 as u64 as u64) as u32;
    let mut v54398: u64 = profile_read((*s).ctx, (*s).v427, 8 as u64);
    (*s).v54399 = v54398 as u32;
    let mut v54400: u32 = (v54397 as u64 & (*s).v54399 as u64)
        as u32;
    let mut v54401: u64 = profile_read((*s).ctx, (*s).v466, 8 as u64);
    let mut v54402: u32 = v54401 as u32;
    let mut v54403: u32 = (v54397 as u64 & v54402 as u64) as u32;
    let mut v54404: u32 = ((v54403 as u64) << 1 as u64)
        as u32;
    let mut v54405: u32 = (v54404 as u64
        & 1577061956 as u64 as u64) as u32;
    let mut v54406: u32 = (v54403 as u64)
        .wrapping_add(788530978 as u64 as u64) as u32;
    let mut v54407: u32 = (v54406 as u64).wrapping_sub(v54405 as u64)
        as u32;
    let mut v54408: u32 = (v54407 as u64
        ^ 788530978 as u64 as u64) as u32;
    let mut v54409: u32 = ((v54408 as u64) << v53934) as u32;
    let mut v54410: u64 = v54409 as u64;
    profile_write((*s).ctx, (*s).v3562, 8 as u64, v54410);
    let mut v54412: u32 = ((v54400 as u64) << 1 as u64)
        as u32;
    let mut v54413: u32 = (v54412 as u64
        & 3147472360 as u64 as u64) as u32;
    let mut v54414: u32 = (v54400 as u64)
        .wrapping_add(1573736180 as u64 as u64) as u32;
    let mut v54415: u32 = (v54414 as u64).wrapping_sub(v54413 as u64)
        as u32;
    let mut v54416: u32 = (v54415 as u64
        ^ 1573736180 as u64 as u64) as u32;
    let mut v54417: u32 = (v54416 as u64 >> v54374) as u32;
    let mut v54418: u64 = v54417 as u64;
    (*s).v54419 = (*s)
        .v7
        .wrapping_add(18446744073709548232 as u64 as u64);
    profile_write((*s).ctx, (*s).v54419, 8 as u64, v54418);
    let mut v54421: u64 = profile_read((*s).ctx, (*s).v4811, 4 as u64);
    let mut v54422: u32 = v54421 as u32;
    let mut v54423: u32 = (v54422 as u64
        ^ 3786161618 as u64 as u64) as u32;
    let mut v54424: u32 = (v54423 as u64 & v53458 as u64) as u32;
    let mut v54425: u32 = ((v54424 as u64) << 1 as u64)
        as u32;
    let mut v54426: u32 = (v54425 as u64
        & 3016109276 as u64 as u64) as u32;
    let mut v54427: u32 = (v54424 as u64)
        .wrapping_add(1508054638 as u64 as u64) as u32;
    let mut v54428: u32 = (v54427 as u64).wrapping_sub(v54426 as u64)
        as u32;
    let mut v54429: u32 = (v54428 as u64 >> 1 as u64)
        as u32;
    let mut v54430: u32 = (v54429 as u64 ^ v54422 as u64) as u32;
    let mut v54431: u32 = (v54430 as u64
        ^ 3445470949 as u64 as u64) as u32;
    let mut v54432: u32 = (v54431 as u64 & (*s).v54334 as u64)
        as u32;
    let mut v54433: u32 = ((v54432 as u64) << 1 as u64)
        as u32;
    let mut v54434: u32 = (v54433 as u64
        & 2431584924 as u64 as u64) as u32;
    let mut v54435: u32 = (v54432 as u64)
        .wrapping_add(1215792462 as u64 as u64) as u32;
    let mut v54436: u32 = (v54435 as u64).wrapping_sub(v54434 as u64)
        as u32;
    let mut v54437: u32 = (v54436 as u64
        ^ 1215792462 as u64 as u64) as u32;
    let mut v54438: u32 = (v54437 as u64 >> (*s).v53700) as u32;
    let mut v54439: u64 = v54438 as u64;
    (*s).v54440 = (*s)
        .v7
        .wrapping_add(18446744073709548312 as u64 as u64);
    profile_write((*s).ctx, (*s).v54440, 8 as u64, v54439);
    let mut v54442: u32 = (v54431 as u64 & v54402 as u64) as u32;
    let mut v54443: u32 = ((v54442 as u64) << 1 as u64)
        as u32;
    let mut v54444: u32 = (v54443 as u64
        & 2250489318 as u64 as u64) as u32;
    let mut v54445: u32 = (v54442 as u64)
        .wrapping_add(1125244659 as u64 as u64) as u32;
    let mut v54446: u32 = (v54445 as u64).wrapping_sub(v54444 as u64)
        as u32;
    let mut v54447: u32 = (v54446 as u64
        ^ 1125244659 as u64 as u64) as u32;
    let mut v54448: u32 = ((v54447 as u64) << v53934) as u32;
    let mut v54449: u64 = v54448 as u64;
    (*s).v54450 = (*s)
        .v7
        .wrapping_add(18446744073709548096 as u64 as u64);
    profile_write((*s).ctx, (*s).v54450, 8 as u64, v54449);
    let mut v54452: u64 = profile_read((*s).ctx, (*s).v3570, 4 as u64);
    let mut v54453: u32 = v54452 as u32;
    let mut v54454: u32 = (v54453 as u64
        ^ 1444115723 as u64 as u64) as u32;
    let mut v54455: u32 = (v54454 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v54456: u32 = ((v54455 as u64) << 1 as u64)
        as u32;
    let mut v54457: u32 = (v54456 as u64
        & 2029958926 as u64 as u64) as u32;
    let mut v54458: u32 = (v54455 as u64)
        .wrapping_add(1014979463 as u64 as u64) as u32;
    let mut v54459: u32 = (v54458 as u64).wrapping_sub(v54457 as u64)
        as u32;
    let mut v54460: u32 = (v54459 as u64 >> 1 as u64)
        as u32;
    let mut v54461: u32 = (v54460 as u64 ^ v54453 as u64) as u32;
    let mut v54462: u32 = (v54461 as u64
        ^ 1210898632 as u64 as u64) as u32;
    let mut v54463: u32 = (v54462 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v54464: u32 = ((v54463 as u64) << 1 as u64)
        as u32;
    let mut v54465: u32 = (v54464 as u64
        & 2811169006 as u64 as u64) as u32;
    let mut v54466: u32 = (v54463 as u64)
        .wrapping_add(1405584503 as u64 as u64) as u32;
    let mut v54467: u32 = (v54466 as u64).wrapping_sub(v54465 as u64)
        as u32;
    let mut v54468: u32 = (v54467 as u64
        ^ 1405584503 as u64 as u64) as u32;
    let mut v54469: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v54470: u32 = v54469 as u32;
    let mut v54471: u32 = (v54470 as u64
        & 31 as u64 as u64) as u32;
    let mut v54472: u32 = ((v54468 as u64) << v54471) as u32;
    let mut v54473: u64 = v54472 as u64;
    profile_write((*s).ctx, (*s).v3570, 8 as u64, v54473);
    let mut v54475: u32 = (v54462 as u64 & (*s).v54399 as u64)
        as u32;
    let mut v54476: u32 = ((v54475 as u64) << 1 as u64)
        as u32;
    let mut v54477: u32 = (v54476 as u64
        & 3344725770 as u64 as u64) as u32;
    let mut v54478: u32 = (v54475 as u64)
        .wrapping_add(1672362885 as u64 as u64) as u32;
    let mut v54479: u32 = (v54478 as u64).wrapping_sub(v54477 as u64)
        as u32;
    let mut v54480: u32 = (v54479 as u64
        ^ 1672362885 as u64 as u64) as u32;
    let mut v54481: u32 = (v54480 as u64 >> v54374) as u32;
    let mut v54482: u64 = v54481 as u64;
    (*s).v54483 = (*s)
        .v7
        .wrapping_add(18446744073709548104 as u64 as u64);
    profile_write((*s).ctx, (*s).v54483, 8 as u64, v54482);
    let mut v54485: u64 = profile_read((*s).ctx, (*s).v1578, 8 as u64);
    let mut v54486: u32 = v54485 as u32;
    let mut v54487: u32 = (v54486 as u64
        ^ 727899782 as u64 as u64) as u32;
    let mut v54488: u32 = (v54487 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v54489: u32 = ((v54488 as u64) << 1 as u64)
        as u32;
    let mut v54490: u32 = (v54489 as u64
        & 2798155000 as u64 as u64) as u32;
    let mut v54491: u32 = (v54488 as u64)
        .wrapping_add(1399077500 as u64 as u64) as u32;
    let mut v54492: u32 = (v54491 as u64).wrapping_sub(v54490 as u64)
        as u32;
    let mut v54493: u32 = (v54492 as u64 >> 1 as u64)
        as u32;
    let mut v54494: u32 = (v54493 as u64 ^ v54486 as u64) as u32;
    let mut v54495: u32 = (v54494 as u64
        ^ 47236024 as u64 as u64) as u32;
    let mut v54496: u32 = (v54495 as u64 & (*s).v54334 as u64)
        as u32;
    let mut v54497: u32 = ((v54496 as u64) << 1 as u64)
        as u32;
    let mut v54498: u32 = (v54497 as u64
        & 3331189804 as u64 as u64) as u32;
    let mut v54499: u32 = (v54496 as u64)
        .wrapping_add(1665594902 as u64 as u64) as u32;
    let mut v54500: u32 = (v54499 as u64).wrapping_sub(v54498 as u64)
        as u32;
    let mut v54501: u32 = (v54500 as u64
        ^ 1665594902 as u64 as u64) as u32;
    let mut v54502: u32 = (v54501 as u64 >> (*s).v53700) as u32;
    let mut v54503: u64 = v54502 as u64;
    profile_write((*s).ctx, (*s).v1578, 8 as u64, v54503);
    let mut v54505: u32 = (v54495 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v54506: u32 = ((v54505 as u64) << 1 as u64)
        as u32;
    let mut v54507: u32 = (v54506 as u64
        & 633390036 as u64 as u64) as u32;
    let mut v54508: u32 = (v54505 as u64)
        .wrapping_add(316695018 as u64 as u64) as u32;
    let mut v54509: u32 = (v54508 as u64).wrapping_sub(v54507 as u64)
        as u32;
    let mut v54510: u32 = (v54509 as u64
        ^ 316695018 as u64 as u64) as u32;
    let mut v54511: u32 = ((v54510 as u64) << v54471) as u32;
    let mut v54512: u64 = v54511 as u64;
    (*s).v54513 = (*s)
        .v7
        .wrapping_add(18446744073709548112 as u64 as u64);
    profile_write((*s).ctx, (*s).v54513, 8 as u64, v54512);
    let mut v54515: u64 = profile_read((*s).ctx, (*s).v4073, 4 as u64);
    let mut v54516: u32 = v54515 as u32;
    let mut v54517: u32 = (v54516 as u64
        ^ 1444115723 as u64 as u64) as u32;
    let mut v54518: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    (*s).v54519 = v54518 as u32;
    let mut v54520: u32 = (v54517 as u64 & (*s).v54519 as u64)
        as u32;
    let mut v54521: u32 = ((v54520 as u64) << 1 as u64)
        as u32;
    let mut v54522: u32 = (v54521 as u64
        & 155810862 as u64 as u64) as u32;
    let mut v54523: u32 = (v54520 as u64)
        .wrapping_add(77905431 as u64 as u64) as u32;
    let mut v54524: u32 = (v54523 as u64).wrapping_sub(v54522 as u64)
        as u32;
    let mut v54525: u32 = (v54524 as u64 >> 1 as u64)
        as u32;
    let mut v54526: u32 = (v54525 as u64 ^ v54516 as u64) as u32;
    let mut v54527: u32 = (v54526 as u64
        ^ 1413556736 as u64 as u64) as u32;
    let mut v54528: u32 = (v54527 as u64 & (*s).v54399 as u64)
        as u32;
    let mut v54529: u32 = ((v54528 as u64) << 1 as u64)
        as u32;
    let mut v54530: u32 = (v54529 as u64
        & 1960735120 as u64 as u64) as u32;
    let mut v54531: u32 = (v54528 as u64)
        .wrapping_add(980367560 as u64 as u64) as u32;
    let mut v54532: u32 = (v54531 as u64).wrapping_sub(v54530 as u64)
        as u32;
    let mut v54533: u32 = (v54532 as u64
        ^ 980367560 as u64 as u64) as u32;
    let mut v54534: u32 = (v54533 as u64 >> v54374) as u32;
    let mut v54535: u64 = v54534 as u64;
    (*s).v54536 = (*s)
        .v7
        .wrapping_add(18446744073709548120 as u64 as u64);
    profile_write((*s).ctx, (*s).v54536, 8 as u64, v54535);
    let mut v54538: u32 = (v54527 as u64 & v54402 as u64) as u32;
    let mut v54539: u32 = ((v54538 as u64) << 1 as u64)
        as u32;
    let mut v54540: u32 = (v54539 as u64
        & 431754792 as u64 as u64) as u32;
    let mut v54541: u32 = (v54538 as u64)
        .wrapping_add(215877396 as u64 as u64) as u32;
    let mut v54542: u32 = (v54541 as u64).wrapping_sub(v54540 as u64)
        as u32;
    let mut v54543: u32 = (v54542 as u64
        ^ 215877396 as u64 as u64) as u32;
    let mut v54544: u64 = profile_read((*s).ctx, (*s).v818, 4 as u64);
    let mut v54545: u32 = v54544 as u32;
    (*s).v54546 = (v54545 as u64 & 31 as u64 as u64)
        as u32;
    let mut v54547: u32 = ((v54543 as u64) << (*s).v54546) as u32;
    let mut v54548: u64 = v54547 as u64;
    (*s).v54549 = (*s)
        .v7
        .wrapping_add(18446744073709547784 as u64 as u64);
    profile_write((*s).ctx, (*s).v54549, 8 as u64, v54548);
    let mut v54551: u64 = profile_read((*s).ctx, (*s).v4818, 4 as u64);
    let mut v54552: u32 = v54551 as u32;
    let mut v54553: u32 = (v54552 as u64
        ^ 2996344685 as u64 as u64) as u32;
    let mut v54554: u32 = (v54553 as u64 & (*s).v54519 as u64)
        as u32;
    let mut v54555: u32 = ((v54554 as u64) << 1 as u64)
        as u32;
    let mut v54556: u32 = (v54555 as u64
        & 1491183284 as u64 as u64) as u32;
    let mut v54557: u32 = (v54554 as u64)
        .wrapping_add(745591642 as u64 as u64) as u32;
    let mut v54558: u32 = (v54557 as u64).wrapping_sub(v54556 as u64)
        as u32;
    let mut v54559: u32 = (v54558 as u64 >> 1 as u64)
        as u32;
    let mut v54560: u32 = (v54559 as u64 ^ v54552 as u64) as u32;
    let mut v54561: u32 = (v54560 as u64
        ^ 2762014400 as u64 as u64) as u32;
    let mut v54562: u32 = (v54561 as u64 & (*s).v54399 as u64)
        as u32;
    let mut v54563: u32 = ((v54562 as u64) << 1 as u64)
        as u32;
    let mut v54564: u32 = (v54563 as u64
        & 3100145322 as u64 as u64) as u32;
    let mut v54565: u32 = (v54562 as u64)
        .wrapping_add(1550072661 as u64 as u64) as u32;
    let mut v54566: u32 = (v54565 as u64).wrapping_sub(v54564 as u64)
        as u32;
    let mut v54567: u32 = (v54566 as u64
        ^ 1550072661 as u64 as u64) as u32;
    let mut v54568: u32 = (v54567 as u64 >> (*s).v53700) as u32;
    let mut v54569: u64 = v54568 as u64;
    (*s).v54570 = (*s)
        .v7
        .wrapping_add(18446744073709547792 as u64 as u64);
    profile_write((*s).ctx, (*s).v54570, 8 as u64, v54569);
    let mut v54572: u32 = (v54561 as u64 & (*s).v53509 as u64)
        as u32;
    let mut v54573: u32 = ((v54572 as u64) << 1 as u64)
        as u32;
    let mut v54574: u32 = (v54573 as u64
        & 4030054336 as u64 as u64) as u32;
    let mut v54575: u32 = (v54572 as u64)
        .wrapping_add(2015027168 as u64 as u64) as u32;
    let mut v54576: u32 = (v54575 as u64).wrapping_sub(v54574 as u64)
        as u32;
    let mut v54577: u32 = (v54576 as u64
        ^ 2015027168 as u64 as u64) as u32;
    let mut v54578: u32 = ((v54577 as u64) << v54471) as u32;
    let mut v54579: u64 = v54578 as u64;
    (*s).v54580 = (*s)
        .v7
        .wrapping_add(18446744073709547800 as u64 as u64);
    profile_write((*s).ctx, (*s).v54580, 8 as u64, v54579);
    let mut v54582: u64 = profile_read((*s).ctx, (*s).v6642, 4 as u64);
    let mut v54583: u32 = v54582 as u32;
    let mut v54584: u32 = (v54583 as u64
        ^ 1444115723 as u64 as u64) as u32;
    let mut v54585: u32 = (v54584 as u64 & (*s).v53293 as u64)
        as u32;
    let mut v54586: u32 = ((v54585 as u64) << 1 as u64)
        as u32;
    let mut v54587: u32 = (v54586 as u64
        & 1543064838 as u64 as u64) as u32;
    let mut v54588: u32 = (v54585 as u64)
        .wrapping_add(771532419 as u64 as u64) as u32;
    let mut v54589: u32 = (v54588 as u64).wrapping_sub(v54587 as u64)
        as u32;
    let mut v54590: u32 = (v54589 as u64 >> 1 as u64)
        as u32;
    let mut v54591: u32 = (v54590 as u64 ^ v54583 as u64) as u32;
    let mut v54592: u32 = (v54591 as u64
        ^ 1089283658 as u64 as u64) as u32;
    let mut v54593: u32 = (v54592 as u64 & v54402 as u64) as u32;
    let mut v54594: u32 = ((v54593 as u64) << 1 as u64)
        as u32;
    let mut v54595: u32 = (v54594 as u64
        & 103519372 as u64 as u64) as u32;
    let mut v54596: u32 = (v54593 as u64)
        .wrapping_add(51759686 as u64 as u64) as u32;
    let mut v54597: u32 = (v54596 as u64).wrapping_sub(v54595 as u64)
        as u32;
    let mut v54598: u32 = (v54597 as u64
        ^ 51759686 as u64 as u64) as u32;
    let mut v54599: u32 = ((v54598 as u64) << (*s).v54546) as u32;
    let mut v54600: u64 = v54599 as u64;
    profile_write((*s).ctx, (*s).v6642, 8 as u64, v54600);
    let mut v54602: u32 = (v54592 as u64 & (*s).v54334 as u64)
        as u32;
    let mut v54603: u32 = ((v54602 as u64) << 1 as u64)
        as u32;
    (*s).v54604 = (v54603 as u64
        & 1445946710 as u64 as u64) as u32;
    (*s).v54605 = (v54602 as u64)
        .wrapping_add(722973355 as u64 as u64) as u32;
    return 277 as u32;
}
