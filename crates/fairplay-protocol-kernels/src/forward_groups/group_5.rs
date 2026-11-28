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
pub(super) unsafe fn forward_block_107(mut s: *mut forward_state) -> u32 {
    let mut v27288: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v27289: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v27290: u32 = v27289 as u32;
    let mut v27291: u32 = (v27290 as u64
        & 87 as u64 as u64) as u32;
    let mut v27292: u32 = ((v27290 as u64) << 1 as u64)
        as u32;
    let mut v27293: u32 = (v27292 as u64
        & 10 as u64 as u64) as u32;
    let mut v27294: u32 = v27288 as u32;
    let mut v27295: u32 = (v27294 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v27296: u32 = (v27291 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v27297: u32 = (v27296 as u64).wrapping_sub(v27293 as u64)
        as u32;
    let mut v27298: u64 = v27295 as i32 as u64;
    let mut v27299: u32 = (v27297 as u64 >> 1 as u64)
        as u32;
    let mut v27300: u32 = (v27299 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v27301: u32 = ((v27300 as u64) << 1 as u64)
        as u32;
    let mut v27302: u32 = (v27301 as u64
        & 96 as u64 as u64) as u32;
    let mut v27303: u32 = (v27300 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v27304: u32 = (v27303 as u64).wrapping_sub(v27302 as u64)
        as u32;
    let mut v27305: u32 = (v27304 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v27306: u32 = ((v27305 as u64) << 1 as u64)
        as u32;
    let mut v27307: u32 = (v27306 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v27308: u32 = (v27305 as u64).wrapping_sub(v27307 as u64)
        as u32;
    let mut v27309: u32 = (v27308 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v27310: u32 = (v27309 as u64
        ^ 428247098 as u64 as u64) as u32;
    let mut v27311: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v27312: u32 = v27311 as u32;
    let mut v27313: u32 = (v27310 as u64 & v27312 as u64) as u32;
    let mut v27314: u32 = ((v27313 as u64) << 1 as u64)
        as u32;
    let mut v27315: u32 = (v27314 as u64
        & 206 as u64 as u64) as u32;
    let mut v27316: u32 = (v27313 as u64).wrapping_sub(v27315 as u64)
        as u32;
    let mut v27317: u8 = v27316 as u8;
    let mut v27318: u8 = (v27317 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v27319: u8 = (v27318 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v27320: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v27321: u8 = v27320 as u8;
    let mut v27322: u8 = (v27321 as u64
        & 31 as u64 as u64) as u8;
    let mut v27323: u8 = (v27319 as u64 >> v27322 as i32)
        as u8;
    let mut v27324: u64 = v27298 << 3 as u64;
    let mut v27325: u64 = v27324.wrapping_add((*s).v84);
    let mut v27326: u64 = profile_read((*s).ctx, v27325, 8 as u64);
    let mut v27327: u8 = ((v27323 as u64) << 1 as u64)
        as u8;
    let mut v27328: u8 = v27309 as u8;
    let mut v27329: u8 = (v27328 as u64
        ^ 58 as u64 as u64) as u8;
    let mut v27330: u8 = (v27327 as u64
        & 20 as u64 as u64) as u8;
    let mut v27331: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v27332: u8 = v27331 as u8;
    let mut v27333: u8 = (v27332 as u64
        & 31 as u64 as u64) as u8;
    let mut v27334: u8 = ((v27329 as u64) << v27333 as i32)
        as u8;
    let mut v27335: u8 = ((v27334 as u64) << 1 as u64)
        as u8;
    let mut v27336: u8 = (v27335 as u64
        & 100 as u64 as u64) as u8;
    let mut v27337: u64 = v27326
        .wrapping_add(18446744072017982442 as u64 as u64);
    let mut v27338: u64 = profile_read((*s).ctx, v27337, 4 as u64);
    let mut v27339: u32 = v27338 as u32;
    let mut v27340: u32 = (v27339 as u64
        ^ 2885863652 as u64 as u64) as u32;
    let mut v27341: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v27342: u32 = v27341 as u32;
    let mut v27343: u32 = (v27340 as u64 & v27342 as u64) as u32;
    let mut v27344: u32 = ((v27343 as u64) << 1 as u64)
        as u32;
    let mut v27345: u32 = (v27344 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v27346: u32 = (v27343 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v27347: u32 = (v27346 as u64).wrapping_sub(v27345 as u64)
        as u32;
    let mut v27348: u8 = (v27323 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v27349: u8 = (v27348 as u64).wrapping_sub(v27330 as u64)
        as u8;
    let mut v27350: u8 = (v27334 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v27351: u8 = (v27350 as u64).wrapping_sub(v27336 as u64)
        as u8;
    let mut v27352: u32 = (v27347 as u64 >> 1 as u64)
        as u32;
    let mut v27353: u8 = (v27351 as u64 ^ v27349 as u64) as u8;
    let mut v27354: u8 = (v27353 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v27355: u8 = (v27354 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v27356: u32 = v27355 as u32;
    let mut v27357: u64 = v27355 as u64;
    let mut v27358: u32 = (v27356 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v27359: u32 = ((v27356 as u64) << 1 as u64)
        as u32;
    let mut v27360: u32 = (v27359 as u64
        & 500 as u64 as u64) as u32;
    let mut v27361: u32 = (v27358 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v27362: u32 = (v27361 as u64).wrapping_add(v27360 as u64)
        as u32;
    let mut v27363: u64 = v27362 as u64;
    let mut v27364: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27365: u32 = (v27352 as u64 ^ v27339 as u64) as u32;
    let mut v27366: u32 = (v27365 as u64
        ^ 2724497036 as u64 as u64) as u32;
    let mut v27367: u64 = v27357 << 2 as u64;
    let mut v27368: u64 = v27367.wrapping_add(v27364);
    profile_write((*s).ctx, v27368, 4 as u64, v27363);
    let mut v27370: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v27371: u32 = v27370 as u32;
    let mut v27372: u32 = (v27366 as u64 & v27371 as u64) as u32;
    let mut v27373: u32 = ((v27372 as u64) << 1 as u64)
        as u32;
    let mut v27374: u32 = (v27373 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v27375: u32 = (v27372 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v27376: u32 = (v27375 as u64).wrapping_sub(v27374 as u64)
        as u32;
    let mut v27377: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v27378: u32 = v27377 as u32;
    let mut v27379: u32 = (v27366 as u64 & v27378 as u64) as u32;
    let mut v27380: u32 = ((v27379 as u64) << 1 as u64)
        as u32;
    let mut v27381: u32 = (v27380 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v27382: u32 = (v27379 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v27383: u32 = (v27382 as u64).wrapping_sub(v27381 as u64)
        as u32;
    let mut v27384: u32 = (v27376 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v27385: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v27386: u32 = v27385 as u32;
    let mut v27387: u32 = (v27386 as u64
        & 31 as u64 as u64) as u32;
    let mut v27388: u32 = ((v27384 as u64) << v27387) as u32;
    let mut v27389: u32 = ((v27388 as u64) << 1 as u64)
        as u32;
    let mut v27390: u32 = (v27389 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v27391: u32 = (v27383 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v27392: u32 = (v27388 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v27393: u32 = (v27392 as u64).wrapping_sub(v27390 as u64)
        as u32;
    let mut v27394: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v27395: u32 = v27394 as u32;
    let mut v27396: u32 = (v27395 as u64
        & 31 as u64 as u64) as u32;
    let mut v27397: u32 = (v27391 as u64 >> v27396) as u32;
    let mut v27398: u32 = ((v27397 as u64) << 1 as u64)
        as u32;
    let mut v27399: u32 = (v27398 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v27400: u32 = (v27397 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v27401: u32 = (v27400 as u64).wrapping_sub(v27399 as u64)
        as u32;
    let mut v27402: u32 = (v27401 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v27403: u32 = (v27393 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v27404: u32 = (v27403 as u64 | v27402 as u64) as u32;
    let mut v27405: u32 = ((v27404 as u64) << 1 as u64)
        as u32;
    let mut v27406: u32 = (v27405 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v27407: u32 = (v27404 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v27408: u32 = (v27407 as u64).wrapping_sub(v27406 as u64)
        as u32;
    let mut v27409: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v27410: u64 = v27409 ^ (*s).v14059;
    let mut v27411: u32 = v27410 as u32;
    let mut v27412: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27413: u64 = v27367.wrapping_add(v27412);
    let mut v27414: u64 = profile_read((*s).ctx, v27413, 1 as u64);
    let mut v27415: u32 = (v27408 as u64 ^ v27411 as u64) as u32;
    let mut v27416: u32 = (v27415 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v27417: u64 = v27416 as u64;
    let mut v27418: u64 = v27414 << 2 as u64;
    let mut v27419: u64 = v27418 & 1020 as u64 as u64;
    let mut v27420: u64 = v27419.wrapping_add(v27412);
    profile_write((*s).ctx, v27420, 4 as u64, v27417);
    let mut v27422: u64 = (*s)
        .v14058
        .wrapping_add(580 as u64 as u64);
    let mut v27423: u64 = profile_read((*s).ctx, v27422, 4 as u64);
    let mut v27424: u64 = v27423 ^ (*s).v14157;
    let mut v27425: u32 = v27424 as u32;
    let mut v27426: u32 = (v27425 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v27427: u64 = v27426 as u64;
    let mut v27428: u64 = v27288
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v27428);
    let mut v27430: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v27431: u32 = (v27294 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v27432: u64 = v27367.wrapping_add(v27430);
    profile_write((*s).ctx, v27432, 4 as u64, v27427);
    let mut v27434: u64 = v27431 as i32 as u64;
    let mut v27435: u64 = v27434 << 2 as u64;
    let mut v27436: u64 = v27435.wrapping_add((*s).v61);
    let mut v27437: u64 = profile_read((*s).ctx, v27436, 4 as u64);
    let mut v27438: u64 = v27437
        & 4294967295 as u64 as u64;
    let mut v27439: u8 = ((v27438 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v27439 != 0 {
        return 108 as u32
    } else {
        (*s).v68 = 187666 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_108(mut s: *mut forward_state) -> u32 {
    let mut v27441: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v27442: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v27443: u32 = v27442 as u32;
    let mut v27444: u32 = (v27443 as u64
        & 88 as u64 as u64) as u32;
    let mut v27445: u32 = ((v27443 as u64) << 1 as u64)
        as u32;
    let mut v27446: u32 = (v27445 as u64
        & 16 as u64 as u64) as u32;
    let mut v27447: u32 = v27441 as u32;
    let mut v27448: u32 = (v27447 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v27449: u32 = (v27444 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v27450: u32 = (v27449 as u64).wrapping_sub(v27446 as u64)
        as u32;
    let mut v27451: u64 = v27448 as i32 as u64;
    let mut v27452: u32 = (v27450 as u64 >> 1 as u64)
        as u32;
    let mut v27453: u32 = (v27452 as u64
        & 126 as u64 as u64) as u32;
    let mut v27454: u32 = (v27453 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v27455: u32 = ((v27454 as u64) << 1 as u64)
        as u32;
    let mut v27456: u32 = (v27455 as u64
        & 96 as u64 as u64) as u32;
    let mut v27457: u32 = (v27454 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v27458: u32 = (v27457 as u64).wrapping_sub(v27456 as u64)
        as u32;
    let mut v27459: u32 = (v27458 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v27460: u32 = ((v27459 as u64) << 1 as u64)
        as u32;
    let mut v27461: u32 = (v27460 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v27462: u32 = (v27459 as u64).wrapping_sub(v27461 as u64)
        as u32;
    let mut v27463: u32 = (v27462 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v27464: u32 = (v27463 as u64
        ^ 428247093 as u64 as u64) as u32;
    let mut v27465: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v27466: u32 = v27465 as u32;
    let mut v27467: u32 = (v27464 as u64 & v27466 as u64) as u32;
    let mut v27468: u32 = ((v27467 as u64) << 1 as u64)
        as u32;
    let mut v27469: u32 = (v27468 as u64
        & 206 as u64 as u64) as u32;
    let mut v27470: u32 = (v27467 as u64).wrapping_sub(v27469 as u64)
        as u32;
    let mut v27471: u8 = v27470 as u8;
    let mut v27472: u8 = (v27471 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v27473: u8 = (v27472 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v27474: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v27475: u8 = v27474 as u8;
    let mut v27476: u8 = (v27475 as u64
        & 31 as u64 as u64) as u8;
    let mut v27477: u8 = (v27473 as u64 >> v27476 as i32)
        as u8;
    let mut v27478: u64 = v27451 << 3 as u64;
    let mut v27479: u64 = v27478.wrapping_add((*s).v84);
    let mut v27480: u64 = profile_read((*s).ctx, v27479, 8 as u64);
    let mut v27481: u8 = ((v27477 as u64) << 1 as u64)
        as u8;
    let mut v27482: u8 = v27463 as u8;
    let mut v27483: u8 = (v27482 as u64
        ^ 53 as u64 as u64) as u8;
    let mut v27484: u8 = (v27481 as u64
        & 20 as u64 as u64) as u8;
    let mut v27485: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v27486: u8 = v27485 as u8;
    let mut v27487: u8 = (v27486 as u64
        & 31 as u64 as u64) as u8;
    let mut v27488: u8 = ((v27483 as u64) << v27487 as i32)
        as u8;
    let mut v27489: u8 = ((v27488 as u64) << 1 as u64)
        as u8;
    let mut v27490: u8 = (v27489 as u64
        & 100 as u64 as u64) as u8;
    let mut v27491: u64 = v27480
        .wrapping_add(18446744072017982438 as u64 as u64);
    let mut v27492: u64 = profile_read((*s).ctx, v27491, 4 as u64);
    let mut v27493: u32 = v27492 as u32;
    let mut v27494: u32 = (v27493 as u64
        ^ 2885863659 as u64 as u64) as u32;
    let mut v27495: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v27496: u32 = v27495 as u32;
    let mut v27497: u32 = (v27494 as u64 & v27496 as u64) as u32;
    let mut v27498: u32 = ((v27497 as u64) << 1 as u64)
        as u32;
    let mut v27499: u32 = (v27498 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v27500: u32 = (v27497 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v27501: u32 = (v27500 as u64).wrapping_sub(v27499 as u64)
        as u32;
    let mut v27502: u8 = (v27477 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v27503: u8 = (v27502 as u64).wrapping_sub(v27484 as u64)
        as u8;
    let mut v27504: u8 = (v27488 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v27505: u8 = (v27504 as u64).wrapping_sub(v27490 as u64)
        as u8;
    let mut v27506: u32 = (v27501 as u64 >> 1 as u64)
        as u32;
    let mut v27507: u8 = (v27505 as u64 ^ v27503 as u64) as u8;
    let mut v27508: u8 = (v27507 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v27509: u8 = (v27508 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v27510: u32 = v27509 as u32;
    let mut v27511: u64 = v27509 as u64;
    let mut v27512: u32 = (v27510 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v27513: u32 = ((v27510 as u64) << 1 as u64)
        as u32;
    let mut v27514: u32 = (v27513 as u64
        & 500 as u64 as u64) as u32;
    let mut v27515: u32 = (v27512 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v27516: u32 = (v27515 as u64).wrapping_add(v27514 as u64)
        as u32;
    let mut v27517: u64 = v27516 as u64;
    let mut v27518: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27519: u32 = (v27506 as u64 ^ v27493 as u64) as u32;
    let mut v27520: u32 = (v27519 as u64
        ^ 2724497027 as u64 as u64) as u32;
    let mut v27521: u64 = v27511 << 2 as u64;
    let mut v27522: u64 = v27521.wrapping_add(v27518);
    profile_write((*s).ctx, v27522, 4 as u64, v27517);
    let mut v27524: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v27525: u32 = v27524 as u32;
    let mut v27526: u32 = (v27520 as u64 & v27525 as u64) as u32;
    let mut v27527: u32 = ((v27526 as u64) << 1 as u64)
        as u32;
    let mut v27528: u32 = (v27527 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v27529: u32 = (v27526 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v27530: u32 = (v27529 as u64).wrapping_sub(v27528 as u64)
        as u32;
    let mut v27531: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v27532: u32 = v27531 as u32;
    let mut v27533: u32 = (v27520 as u64 & v27532 as u64) as u32;
    let mut v27534: u32 = ((v27533 as u64) << 1 as u64)
        as u32;
    let mut v27535: u32 = (v27534 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v27536: u32 = (v27533 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v27537: u32 = (v27536 as u64).wrapping_sub(v27535 as u64)
        as u32;
    let mut v27538: u32 = (v27530 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v27539: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v27540: u32 = v27539 as u32;
    let mut v27541: u32 = (v27540 as u64
        & 31 as u64 as u64) as u32;
    let mut v27542: u32 = ((v27538 as u64) << v27541) as u32;
    let mut v27543: u32 = ((v27542 as u64) << 1 as u64)
        as u32;
    let mut v27544: u32 = (v27543 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v27545: u32 = (v27537 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v27546: u32 = (v27542 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v27547: u32 = (v27546 as u64).wrapping_sub(v27544 as u64)
        as u32;
    let mut v27548: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v27549: u32 = v27548 as u32;
    let mut v27550: u32 = (v27549 as u64
        & 31 as u64 as u64) as u32;
    let mut v27551: u32 = (v27545 as u64 >> v27550) as u32;
    let mut v27552: u32 = ((v27551 as u64) << 1 as u64)
        as u32;
    let mut v27553: u32 = (v27552 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v27554: u32 = (v27551 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v27555: u32 = (v27554 as u64).wrapping_sub(v27553 as u64)
        as u32;
    let mut v27556: u32 = (v27555 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v27557: u32 = (v27547 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v27558: u32 = (v27557 as u64 | v27556 as u64) as u32;
    let mut v27559: u32 = ((v27558 as u64) << 1 as u64)
        as u32;
    let mut v27560: u32 = (v27559 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v27561: u32 = (v27558 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v27562: u32 = (v27561 as u64).wrapping_sub(v27560 as u64)
        as u32;
    let mut v27563: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v27564: u64 = v27563 ^ (*s).v14059;
    let mut v27565: u32 = v27564 as u32;
    let mut v27566: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27567: u64 = v27521.wrapping_add(v27566);
    let mut v27568: u64 = profile_read((*s).ctx, v27567, 1 as u64);
    let mut v27569: u32 = (v27562 as u64 ^ v27565 as u64) as u32;
    let mut v27570: u32 = (v27569 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v27571: u64 = v27570 as u64;
    let mut v27572: u64 = v27568 << 2 as u64;
    let mut v27573: u64 = v27572 & 1020 as u64 as u64;
    let mut v27574: u64 = v27573.wrapping_add(v27566);
    profile_write((*s).ctx, v27574, 4 as u64, v27571);
    let mut v27576: u64 = (*s)
        .v14058
        .wrapping_add(632 as u64 as u64);
    let mut v27577: u64 = profile_read((*s).ctx, v27576, 4 as u64);
    let mut v27578: u64 = v27577 ^ (*s).v14157;
    let mut v27579: u32 = v27578 as u32;
    let mut v27580: u32 = (v27579 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v27581: u64 = v27580 as u64;
    let mut v27582: u64 = v27441
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v27582);
    let mut v27584: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v27585: u32 = (v27447 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v27586: u64 = v27521.wrapping_add(v27584);
    profile_write((*s).ctx, v27586, 4 as u64, v27581);
    let mut v27588: u64 = v27585 as i32 as u64;
    let mut v27589: u64 = v27588 << 2 as u64;
    let mut v27590: u64 = v27589.wrapping_add((*s).v61);
    let mut v27591: u64 = profile_read((*s).ctx, v27590, 4 as u64);
    let mut v27592: u64 = v27591
        & 4294967295 as u64 as u64;
    let mut v27593: u8 = ((v27592 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v27593 != 0 {
        return 109 as u32
    } else {
        (*s).v68 = 187818 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_109(mut s: *mut forward_state) -> u32 {
    let mut v27595: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v27596: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v27597: u32 = v27596 as u32;
    let mut v27598: u32 = (v27597 as u64
        & 89 as u64 as u64) as u32;
    let mut v27599: u32 = ((v27597 as u64) << 1 as u64)
        as u32;
    let mut v27600: u32 = (v27599 as u64
        & 18 as u64 as u64) as u32;
    let mut v27601: u32 = v27595 as u32;
    let mut v27602: u32 = (v27601 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v27603: u32 = (v27598 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v27604: u32 = (v27603 as u64).wrapping_sub(v27600 as u64)
        as u32;
    let mut v27605: u64 = v27602 as i32 as u64;
    let mut v27606: u32 = (v27604 as u64 >> 1 as u64)
        as u32;
    let mut v27607: u32 = (v27606 as u64
        & 127 as u64 as u64) as u32;
    let mut v27608: u32 = (v27607 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v27609: u32 = ((v27608 as u64) << 1 as u64)
        as u32;
    let mut v27610: u32 = (v27609 as u64
        & 96 as u64 as u64) as u32;
    let mut v27611: u32 = (v27608 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v27612: u32 = (v27611 as u64).wrapping_sub(v27610 as u64)
        as u32;
    let mut v27613: u32 = (v27612 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v27614: u32 = ((v27613 as u64) << 1 as u64)
        as u32;
    let mut v27615: u32 = (v27614 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v27616: u32 = (v27613 as u64).wrapping_sub(v27615 as u64)
        as u32;
    let mut v27617: u32 = (v27616 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v27618: u32 = (v27617 as u64
        ^ 428247092 as u64 as u64) as u32;
    let mut v27619: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v27620: u32 = v27619 as u32;
    let mut v27621: u32 = (v27618 as u64 & v27620 as u64) as u32;
    let mut v27622: u32 = ((v27621 as u64) << 1 as u64)
        as u32;
    let mut v27623: u32 = (v27622 as u64
        & 206 as u64 as u64) as u32;
    let mut v27624: u32 = (v27621 as u64).wrapping_sub(v27623 as u64)
        as u32;
    let mut v27625: u8 = v27624 as u8;
    let mut v27626: u8 = (v27625 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v27627: u8 = (v27626 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v27628: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v27629: u8 = v27628 as u8;
    let mut v27630: u8 = (v27629 as u64
        & 31 as u64 as u64) as u8;
    let mut v27631: u8 = (v27627 as u64 >> v27630 as i32)
        as u8;
    let mut v27632: u64 = v27605 << 3 as u64;
    let mut v27633: u64 = v27632.wrapping_add((*s).v84);
    let mut v27634: u64 = profile_read((*s).ctx, v27633, 8 as u64);
    let mut v27635: u8 = ((v27631 as u64) << 1 as u64)
        as u8;
    let mut v27636: u8 = v27617 as u8;
    let mut v27637: u8 = (v27636 as u64
        ^ 52 as u64 as u64) as u8;
    let mut v27638: u8 = (v27635 as u64
        & 20 as u64 as u64) as u8;
    let mut v27639: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v27640: u8 = v27639 as u8;
    let mut v27641: u8 = (v27640 as u64
        & 31 as u64 as u64) as u8;
    let mut v27642: u8 = ((v27637 as u64) << v27641 as i32)
        as u8;
    let mut v27643: u8 = ((v27642 as u64) << 1 as u64)
        as u8;
    let mut v27644: u8 = (v27643 as u64
        & 100 as u64 as u64) as u8;
    let mut v27645: u64 = v27634
        .wrapping_add(18446744072017982434 as u64 as u64);
    let mut v27646: u64 = profile_read((*s).ctx, v27645, 4 as u64);
    let mut v27647: u32 = v27646 as u32;
    let mut v27648: u32 = (v27647 as u64
        ^ 2885863658 as u64 as u64) as u32;
    let mut v27649: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v27650: u32 = v27649 as u32;
    let mut v27651: u32 = (v27648 as u64 & v27650 as u64) as u32;
    let mut v27652: u32 = ((v27651 as u64) << 1 as u64)
        as u32;
    let mut v27653: u32 = (v27652 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v27654: u32 = (v27651 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v27655: u32 = (v27654 as u64).wrapping_sub(v27653 as u64)
        as u32;
    let mut v27656: u8 = (v27631 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v27657: u8 = (v27656 as u64).wrapping_sub(v27638 as u64)
        as u8;
    let mut v27658: u8 = (v27642 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v27659: u8 = (v27658 as u64).wrapping_sub(v27644 as u64)
        as u8;
    let mut v27660: u32 = (v27655 as u64 >> 1 as u64)
        as u32;
    let mut v27661: u8 = (v27659 as u64 ^ v27657 as u64) as u8;
    let mut v27662: u8 = (v27661 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v27663: u8 = (v27662 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v27664: u32 = v27663 as u32;
    let mut v27665: u64 = v27663 as u64;
    let mut v27666: u32 = (v27664 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v27667: u32 = ((v27664 as u64) << 1 as u64)
        as u32;
    let mut v27668: u32 = (v27667 as u64
        & 500 as u64 as u64) as u32;
    let mut v27669: u32 = (v27666 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v27670: u32 = (v27669 as u64).wrapping_add(v27668 as u64)
        as u32;
    let mut v27671: u64 = v27670 as u64;
    let mut v27672: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27673: u32 = (v27660 as u64 ^ v27647 as u64) as u32;
    let mut v27674: u32 = (v27673 as u64
        ^ 2724497026 as u64 as u64) as u32;
    let mut v27675: u64 = v27665 << 2 as u64;
    let mut v27676: u64 = v27675.wrapping_add(v27672);
    profile_write((*s).ctx, v27676, 4 as u64, v27671);
    let mut v27678: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v27679: u32 = v27678 as u32;
    let mut v27680: u32 = (v27674 as u64 & v27679 as u64) as u32;
    let mut v27681: u32 = ((v27680 as u64) << 1 as u64)
        as u32;
    let mut v27682: u32 = (v27681 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v27683: u32 = (v27680 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v27684: u32 = (v27683 as u64).wrapping_sub(v27682 as u64)
        as u32;
    let mut v27685: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v27686: u32 = v27685 as u32;
    let mut v27687: u32 = (v27674 as u64 & v27686 as u64) as u32;
    let mut v27688: u32 = ((v27687 as u64) << 1 as u64)
        as u32;
    let mut v27689: u32 = (v27688 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v27690: u32 = (v27687 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v27691: u32 = (v27690 as u64).wrapping_sub(v27689 as u64)
        as u32;
    let mut v27692: u32 = (v27684 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v27693: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v27694: u32 = v27693 as u32;
    let mut v27695: u32 = (v27694 as u64
        & 31 as u64 as u64) as u32;
    let mut v27696: u32 = ((v27692 as u64) << v27695) as u32;
    let mut v27697: u32 = ((v27696 as u64) << 1 as u64)
        as u32;
    let mut v27698: u32 = (v27697 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v27699: u32 = (v27691 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v27700: u32 = (v27696 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v27701: u32 = (v27700 as u64).wrapping_sub(v27698 as u64)
        as u32;
    let mut v27702: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v27703: u32 = v27702 as u32;
    let mut v27704: u32 = (v27703 as u64
        & 31 as u64 as u64) as u32;
    let mut v27705: u32 = (v27699 as u64 >> v27704) as u32;
    let mut v27706: u32 = ((v27705 as u64) << 1 as u64)
        as u32;
    let mut v27707: u32 = (v27706 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v27708: u32 = (v27705 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v27709: u32 = (v27708 as u64).wrapping_sub(v27707 as u64)
        as u32;
    let mut v27710: u32 = (v27709 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v27711: u32 = (v27701 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v27712: u32 = (v27711 as u64 | v27710 as u64) as u32;
    let mut v27713: u32 = ((v27712 as u64) << 1 as u64)
        as u32;
    let mut v27714: u32 = (v27713 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v27715: u32 = (v27712 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v27716: u32 = (v27715 as u64).wrapping_sub(v27714 as u64)
        as u32;
    let mut v27717: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v27718: u64 = v27717 ^ (*s).v14059;
    let mut v27719: u32 = v27718 as u32;
    let mut v27720: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27721: u64 = v27675.wrapping_add(v27720);
    let mut v27722: u64 = profile_read((*s).ctx, v27721, 1 as u64);
    let mut v27723: u32 = (v27716 as u64 ^ v27719 as u64) as u32;
    let mut v27724: u32 = (v27723 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v27725: u64 = v27724 as u64;
    let mut v27726: u64 = v27722 << 2 as u64;
    let mut v27727: u64 = v27726 & 1020 as u64 as u64;
    let mut v27728: u64 = v27727.wrapping_add(v27720);
    profile_write((*s).ctx, v27728, 4 as u64, v27725);
    let mut v27730: u64 = (*s)
        .v14058
        .wrapping_add(636 as u64 as u64);
    let mut v27731: u64 = profile_read((*s).ctx, v27730, 4 as u64);
    let mut v27732: u64 = v27731 ^ (*s).v14157;
    let mut v27733: u32 = v27732 as u32;
    let mut v27734: u32 = (v27733 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v27735: u64 = v27734 as u64;
    let mut v27736: u64 = v27595
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v27736);
    let mut v27738: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v27739: u32 = (v27601 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v27740: u64 = v27675.wrapping_add(v27738);
    profile_write((*s).ctx, v27740, 4 as u64, v27735);
    let mut v27742: u64 = v27739 as i32 as u64;
    let mut v27743: u64 = v27742 << 2 as u64;
    let mut v27744: u64 = v27743.wrapping_add((*s).v61);
    let mut v27745: u64 = profile_read((*s).ctx, v27744, 4 as u64);
    let mut v27746: u64 = v27745
        & 4294967295 as u64 as u64;
    let mut v27747: u8 = ((v27746 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v27747 != 0 {
        return 110 as u32
    } else {
        (*s).v68 = 187970 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_110(mut s: *mut forward_state) -> u32 {
    let mut v27749: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v27750: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v27751: u32 = v27750 as u32;
    let mut v27752: u32 = (v27751 as u64
        & 90 as u64 as u64) as u32;
    let mut v27753: u32 = ((v27751 as u64) << 1 as u64)
        as u32;
    let mut v27754: u32 = (v27753 as u64
        & 16 as u64 as u64) as u32;
    let mut v27755: u32 = v27749 as u32;
    let mut v27756: u32 = (v27755 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v27757: u32 = (v27752 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v27758: u32 = (v27757 as u64).wrapping_sub(v27754 as u64)
        as u32;
    let mut v27759: u64 = v27756 as i32 as u64;
    let mut v27760: u32 = (v27758 as u64 >> 1 as u64)
        as u32;
    let mut v27761: u32 = (v27760 as u64
        & 127 as u64 as u64) as u32;
    let mut v27762: u32 = (v27761 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v27763: u32 = ((v27762 as u64) << 1 as u64)
        as u32;
    let mut v27764: u32 = (v27763 as u64
        & 96 as u64 as u64) as u32;
    let mut v27765: u32 = (v27762 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v27766: u32 = (v27765 as u64).wrapping_sub(v27764 as u64)
        as u32;
    let mut v27767: u32 = (v27766 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v27768: u32 = ((v27767 as u64) << 1 as u64)
        as u32;
    let mut v27769: u32 = (v27768 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v27770: u32 = (v27767 as u64).wrapping_sub(v27769 as u64)
        as u32;
    let mut v27771: u32 = (v27770 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v27772: u32 = (v27771 as u64
        ^ 428247095 as u64 as u64) as u32;
    let mut v27773: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v27774: u32 = v27773 as u32;
    let mut v27775: u32 = (v27772 as u64 & v27774 as u64) as u32;
    let mut v27776: u32 = ((v27775 as u64) << 1 as u64)
        as u32;
    let mut v27777: u32 = (v27776 as u64
        & 206 as u64 as u64) as u32;
    let mut v27778: u32 = (v27775 as u64).wrapping_sub(v27777 as u64)
        as u32;
    let mut v27779: u8 = v27778 as u8;
    let mut v27780: u8 = (v27779 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v27781: u8 = (v27780 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v27782: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v27783: u8 = v27782 as u8;
    let mut v27784: u8 = (v27783 as u64
        & 31 as u64 as u64) as u8;
    let mut v27785: u8 = (v27781 as u64 >> v27784 as i32)
        as u8;
    let mut v27786: u64 = v27759 << 3 as u64;
    let mut v27787: u64 = v27786.wrapping_add((*s).v84);
    let mut v27788: u64 = profile_read((*s).ctx, v27787, 8 as u64);
    let mut v27789: u8 = ((v27785 as u64) << 1 as u64)
        as u8;
    let mut v27790: u8 = v27771 as u8;
    let mut v27791: u8 = (v27790 as u64
        ^ 55 as u64 as u64) as u8;
    let mut v27792: u8 = (v27789 as u64
        & 20 as u64 as u64) as u8;
    let mut v27793: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v27794: u8 = v27793 as u8;
    let mut v27795: u8 = (v27794 as u64
        & 31 as u64 as u64) as u8;
    let mut v27796: u8 = ((v27791 as u64) << v27795 as i32)
        as u8;
    let mut v27797: u8 = ((v27796 as u64) << 1 as u64)
        as u8;
    let mut v27798: u8 = (v27797 as u64
        & 100 as u64 as u64) as u8;
    let mut v27799: u64 = v27788
        .wrapping_add(18446744072017982430 as u64 as u64);
    let mut v27800: u64 = profile_read((*s).ctx, v27799, 4 as u64);
    let mut v27801: u32 = v27800 as u32;
    let mut v27802: u32 = (v27801 as u64
        ^ 2885863657 as u64 as u64) as u32;
    let mut v27803: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v27804: u32 = v27803 as u32;
    let mut v27805: u32 = (v27802 as u64 & v27804 as u64) as u32;
    let mut v27806: u32 = ((v27805 as u64) << 1 as u64)
        as u32;
    let mut v27807: u32 = (v27806 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v27808: u32 = (v27805 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v27809: u32 = (v27808 as u64).wrapping_sub(v27807 as u64)
        as u32;
    let mut v27810: u8 = (v27785 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v27811: u8 = (v27810 as u64).wrapping_sub(v27792 as u64)
        as u8;
    let mut v27812: u8 = (v27796 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v27813: u8 = (v27812 as u64).wrapping_sub(v27798 as u64)
        as u8;
    let mut v27814: u32 = (v27809 as u64 >> 1 as u64)
        as u32;
    let mut v27815: u8 = (v27813 as u64 ^ v27811 as u64) as u8;
    let mut v27816: u8 = (v27815 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v27817: u8 = (v27816 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v27818: u32 = v27817 as u32;
    let mut v27819: u64 = v27817 as u64;
    let mut v27820: u32 = (v27818 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v27821: u32 = ((v27818 as u64) << 1 as u64)
        as u32;
    let mut v27822: u32 = (v27821 as u64
        & 500 as u64 as u64) as u32;
    let mut v27823: u32 = (v27820 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v27824: u32 = (v27823 as u64).wrapping_add(v27822 as u64)
        as u32;
    let mut v27825: u64 = v27824 as u64;
    let mut v27826: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27827: u32 = (v27814 as u64 ^ v27801 as u64) as u32;
    let mut v27828: u32 = (v27827 as u64
        ^ 2724497025 as u64 as u64) as u32;
    let mut v27829: u64 = v27819 << 2 as u64;
    let mut v27830: u64 = v27829.wrapping_add(v27826);
    profile_write((*s).ctx, v27830, 4 as u64, v27825);
    let mut v27832: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v27833: u32 = v27832 as u32;
    let mut v27834: u32 = (v27828 as u64 & v27833 as u64) as u32;
    let mut v27835: u32 = ((v27834 as u64) << 1 as u64)
        as u32;
    let mut v27836: u32 = (v27835 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v27837: u32 = (v27834 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v27838: u32 = (v27837 as u64).wrapping_sub(v27836 as u64)
        as u32;
    let mut v27839: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v27840: u32 = v27839 as u32;
    let mut v27841: u32 = (v27828 as u64 & v27840 as u64) as u32;
    let mut v27842: u32 = ((v27841 as u64) << 1 as u64)
        as u32;
    let mut v27843: u32 = (v27842 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v27844: u32 = (v27841 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v27845: u32 = (v27844 as u64).wrapping_sub(v27843 as u64)
        as u32;
    let mut v27846: u32 = (v27838 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v27847: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v27848: u32 = v27847 as u32;
    let mut v27849: u32 = (v27848 as u64
        & 31 as u64 as u64) as u32;
    let mut v27850: u32 = ((v27846 as u64) << v27849) as u32;
    let mut v27851: u32 = ((v27850 as u64) << 1 as u64)
        as u32;
    let mut v27852: u32 = (v27851 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v27853: u32 = (v27845 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v27854: u32 = (v27850 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v27855: u32 = (v27854 as u64).wrapping_sub(v27852 as u64)
        as u32;
    let mut v27856: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v27857: u32 = v27856 as u32;
    let mut v27858: u32 = (v27857 as u64
        & 31 as u64 as u64) as u32;
    let mut v27859: u32 = (v27853 as u64 >> v27858) as u32;
    let mut v27860: u32 = ((v27859 as u64) << 1 as u64)
        as u32;
    let mut v27861: u32 = (v27860 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v27862: u32 = (v27859 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v27863: u32 = (v27862 as u64).wrapping_sub(v27861 as u64)
        as u32;
    let mut v27864: u32 = (v27863 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v27865: u32 = (v27855 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v27866: u32 = (v27865 as u64 | v27864 as u64) as u32;
    let mut v27867: u32 = ((v27866 as u64) << 1 as u64)
        as u32;
    let mut v27868: u32 = (v27867 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v27869: u32 = (v27866 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v27870: u32 = (v27869 as u64).wrapping_sub(v27868 as u64)
        as u32;
    let mut v27871: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v27872: u64 = v27871 ^ (*s).v14059;
    let mut v27873: u32 = v27872 as u32;
    let mut v27874: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27875: u64 = v27829.wrapping_add(v27874);
    let mut v27876: u64 = profile_read((*s).ctx, v27875, 1 as u64);
    let mut v27877: u32 = (v27870 as u64 ^ v27873 as u64) as u32;
    let mut v27878: u32 = (v27877 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v27879: u64 = v27878 as u64;
    let mut v27880: u64 = v27876 << 2 as u64;
    let mut v27881: u64 = v27880 & 1020 as u64 as u64;
    let mut v27882: u64 = v27881.wrapping_add(v27874);
    profile_write((*s).ctx, v27882, 4 as u64, v27879);
    let mut v27884: u64 = (*s)
        .v14058
        .wrapping_add(624 as u64 as u64);
    let mut v27885: u64 = profile_read((*s).ctx, v27884, 4 as u64);
    let mut v27886: u64 = v27885 ^ (*s).v14157;
    let mut v27887: u32 = v27886 as u32;
    let mut v27888: u32 = (v27887 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v27889: u64 = v27888 as u64;
    let mut v27890: u64 = v27749
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v27890);
    let mut v27892: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v27893: u32 = (v27755 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v27894: u64 = v27829.wrapping_add(v27892);
    profile_write((*s).ctx, v27894, 4 as u64, v27889);
    let mut v27896: u64 = v27893 as i32 as u64;
    let mut v27897: u64 = v27896 << 2 as u64;
    let mut v27898: u64 = v27897.wrapping_add((*s).v61);
    let mut v27899: u64 = profile_read((*s).ctx, v27898, 4 as u64);
    let mut v27900: u64 = v27899
        & 4294967295 as u64 as u64;
    let mut v27901: u8 = ((v27900 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v27901 != 0 {
        return 111 as u32
    } else {
        (*s).v68 = 188122 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_111(mut s: *mut forward_state) -> u32 {
    let mut v27903: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v27904: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v27905: u32 = v27904 as u32;
    let mut v27906: u32 = (v27905 as u64
        & 91 as u64 as u64) as u32;
    let mut v27907: u32 = ((v27905 as u64) << 1 as u64)
        as u32;
    let mut v27908: u32 = (v27907 as u64
        & 18 as u64 as u64) as u32;
    let mut v27909: u32 = v27903 as u32;
    let mut v27910: u32 = (v27909 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v27911: u32 = (v27906 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v27912: u32 = (v27911 as u64).wrapping_sub(v27908 as u64)
        as u32;
    let mut v27913: u64 = v27910 as i32 as u64;
    let mut v27914: u32 = (v27912 as u64 >> 1 as u64)
        as u32;
    let mut v27915: u32 = (v27914 as u64
        & 127 as u64 as u64) as u32;
    let mut v27916: u32 = (v27915 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v27917: u32 = ((v27916 as u64) << 1 as u64)
        as u32;
    let mut v27918: u32 = (v27917 as u64
        & 96 as u64 as u64) as u32;
    let mut v27919: u32 = (v27916 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v27920: u32 = (v27919 as u64).wrapping_sub(v27918 as u64)
        as u32;
    let mut v27921: u32 = (v27920 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v27922: u32 = ((v27921 as u64) << 1 as u64)
        as u32;
    let mut v27923: u32 = (v27922 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v27924: u32 = (v27921 as u64).wrapping_sub(v27923 as u64)
        as u32;
    let mut v27925: u32 = (v27924 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v27926: u32 = (v27925 as u64
        ^ 428247094 as u64 as u64) as u32;
    let mut v27927: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v27928: u32 = v27927 as u32;
    let mut v27929: u32 = (v27926 as u64 & v27928 as u64) as u32;
    let mut v27930: u32 = ((v27929 as u64) << 1 as u64)
        as u32;
    let mut v27931: u32 = (v27930 as u64
        & 206 as u64 as u64) as u32;
    let mut v27932: u32 = (v27929 as u64).wrapping_sub(v27931 as u64)
        as u32;
    let mut v27933: u8 = v27932 as u8;
    let mut v27934: u8 = (v27933 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v27935: u8 = (v27934 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v27936: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v27937: u8 = v27936 as u8;
    let mut v27938: u8 = (v27937 as u64
        & 31 as u64 as u64) as u8;
    let mut v27939: u8 = (v27935 as u64 >> v27938 as i32)
        as u8;
    let mut v27940: u64 = v27913 << 3 as u64;
    let mut v27941: u64 = v27940.wrapping_add((*s).v84);
    let mut v27942: u64 = profile_read((*s).ctx, v27941, 8 as u64);
    let mut v27943: u8 = ((v27939 as u64) << 1 as u64)
        as u8;
    let mut v27944: u8 = v27925 as u8;
    let mut v27945: u8 = (v27944 as u64
        ^ 54 as u64 as u64) as u8;
    let mut v27946: u8 = (v27943 as u64
        & 20 as u64 as u64) as u8;
    let mut v27947: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v27948: u8 = v27947 as u8;
    let mut v27949: u8 = (v27948 as u64
        & 31 as u64 as u64) as u8;
    let mut v27950: u8 = ((v27945 as u64) << v27949 as i32)
        as u8;
    let mut v27951: u8 = ((v27950 as u64) << 1 as u64)
        as u8;
    let mut v27952: u8 = (v27951 as u64
        & 100 as u64 as u64) as u8;
    let mut v27953: u64 = v27942
        .wrapping_add(18446744072017982426 as u64 as u64);
    let mut v27954: u64 = profile_read((*s).ctx, v27953, 4 as u64);
    let mut v27955: u32 = v27954 as u32;
    let mut v27956: u32 = (v27955 as u64
        ^ 2885863656 as u64 as u64) as u32;
    let mut v27957: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v27958: u32 = v27957 as u32;
    let mut v27959: u32 = (v27956 as u64 & v27958 as u64) as u32;
    let mut v27960: u32 = ((v27959 as u64) << 1 as u64)
        as u32;
    let mut v27961: u32 = (v27960 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v27962: u32 = (v27959 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v27963: u32 = (v27962 as u64).wrapping_sub(v27961 as u64)
        as u32;
    let mut v27964: u8 = (v27939 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v27965: u8 = (v27964 as u64).wrapping_sub(v27946 as u64)
        as u8;
    let mut v27966: u8 = (v27950 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v27967: u8 = (v27966 as u64).wrapping_sub(v27952 as u64)
        as u8;
    let mut v27968: u32 = (v27963 as u64 >> 1 as u64)
        as u32;
    let mut v27969: u8 = (v27967 as u64 ^ v27965 as u64) as u8;
    let mut v27970: u8 = (v27969 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v27971: u8 = (v27970 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v27972: u32 = v27971 as u32;
    let mut v27973: u64 = v27971 as u64;
    let mut v27974: u32 = (v27972 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v27975: u32 = ((v27972 as u64) << 1 as u64)
        as u32;
    let mut v27976: u32 = (v27975 as u64
        & 500 as u64 as u64) as u32;
    let mut v27977: u32 = (v27974 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v27978: u32 = (v27977 as u64).wrapping_add(v27976 as u64)
        as u32;
    let mut v27979: u64 = v27978 as u64;
    let mut v27980: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27981: u32 = (v27968 as u64 ^ v27955 as u64) as u32;
    let mut v27982: u32 = (v27981 as u64
        ^ 2724497024 as u64 as u64) as u32;
    let mut v27983: u64 = v27973 << 2 as u64;
    let mut v27984: u64 = v27983.wrapping_add(v27980);
    profile_write((*s).ctx, v27984, 4 as u64, v27979);
    let mut v27986: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v27987: u32 = v27986 as u32;
    let mut v27988: u32 = (v27982 as u64 & v27987 as u64) as u32;
    let mut v27989: u32 = ((v27988 as u64) << 1 as u64)
        as u32;
    let mut v27990: u32 = (v27989 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v27991: u32 = (v27988 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v27992: u32 = (v27991 as u64).wrapping_sub(v27990 as u64)
        as u32;
    let mut v27993: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v27994: u32 = v27993 as u32;
    let mut v27995: u32 = (v27982 as u64 & v27994 as u64) as u32;
    let mut v27996: u32 = ((v27995 as u64) << 1 as u64)
        as u32;
    let mut v27997: u32 = (v27996 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v27998: u32 = (v27995 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v27999: u32 = (v27998 as u64).wrapping_sub(v27997 as u64)
        as u32;
    let mut v28000: u32 = (v27992 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v28001: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v28002: u32 = v28001 as u32;
    let mut v28003: u32 = (v28002 as u64
        & 31 as u64 as u64) as u32;
    let mut v28004: u32 = ((v28000 as u64) << v28003) as u32;
    let mut v28005: u32 = ((v28004 as u64) << 1 as u64)
        as u32;
    let mut v28006: u32 = (v28005 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v28007: u32 = (v27999 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v28008: u32 = (v28004 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v28009: u32 = (v28008 as u64).wrapping_sub(v28006 as u64)
        as u32;
    let mut v28010: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v28011: u32 = v28010 as u32;
    let mut v28012: u32 = (v28011 as u64
        & 31 as u64 as u64) as u32;
    let mut v28013: u32 = (v28007 as u64 >> v28012) as u32;
    let mut v28014: u32 = ((v28013 as u64) << 1 as u64)
        as u32;
    let mut v28015: u32 = (v28014 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v28016: u32 = (v28013 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v28017: u32 = (v28016 as u64).wrapping_sub(v28015 as u64)
        as u32;
    let mut v28018: u32 = (v28017 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v28019: u32 = (v28009 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v28020: u32 = (v28019 as u64 | v28018 as u64) as u32;
    let mut v28021: u32 = ((v28020 as u64) << 1 as u64)
        as u32;
    let mut v28022: u32 = (v28021 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v28023: u32 = (v28020 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v28024: u32 = (v28023 as u64).wrapping_sub(v28022 as u64)
        as u32;
    let mut v28025: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v28026: u64 = v28025 ^ (*s).v14059;
    let mut v28027: u32 = v28026 as u32;
    let mut v28028: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28029: u64 = v27983.wrapping_add(v28028);
    let mut v28030: u64 = profile_read((*s).ctx, v28029, 1 as u64);
    let mut v28031: u32 = (v28024 as u64 ^ v28027 as u64) as u32;
    let mut v28032: u32 = (v28031 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v28033: u64 = v28032 as u64;
    let mut v28034: u64 = v28030 << 2 as u64;
    let mut v28035: u64 = v28034 & 1020 as u64 as u64;
    let mut v28036: u64 = v28035.wrapping_add(v28028);
    profile_write((*s).ctx, v28036, 4 as u64, v28033);
    let mut v28038: u64 = (*s)
        .v14058
        .wrapping_add(628 as u64 as u64);
    let mut v28039: u64 = profile_read((*s).ctx, v28038, 4 as u64);
    let mut v28040: u64 = v28039 ^ (*s).v14157;
    let mut v28041: u32 = v28040 as u32;
    let mut v28042: u32 = (v28041 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v28043: u64 = v28042 as u64;
    let mut v28044: u64 = v27903
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v28044);
    let mut v28046: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v28047: u32 = (v27909 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v28048: u64 = v27983.wrapping_add(v28046);
    profile_write((*s).ctx, v28048, 4 as u64, v28043);
    let mut v28050: u64 = v28047 as i32 as u64;
    let mut v28051: u64 = v28050 << 2 as u64;
    let mut v28052: u64 = v28051.wrapping_add((*s).v61);
    let mut v28053: u64 = profile_read((*s).ctx, v28052, 4 as u64);
    let mut v28054: u64 = v28053
        & 4294967295 as u64 as u64;
    let mut v28055: u8 = ((v28054 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v28055 != 0 {
        return 112 as u32
    } else {
        (*s).v68 = 188274 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_112(mut s: *mut forward_state) -> u32 {
    let mut v28057: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v28058: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v28059: u32 = v28058 as u32;
    let mut v28060: u32 = (v28059 as u64
        & 92 as u64 as u64) as u32;
    let mut v28061: u32 = ((v28059 as u64) << 1 as u64)
        as u32;
    let mut v28062: u32 = (v28061 as u64
        & 24 as u64 as u64) as u32;
    let mut v28063: u32 = v28057 as u32;
    let mut v28064: u32 = (v28063 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v28065: u32 = (v28060 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v28066: u32 = (v28065 as u64).wrapping_sub(v28062 as u64)
        as u32;
    let mut v28067: u64 = v28064 as i32 as u64;
    let mut v28068: u32 = (v28066 as u64 >> 1 as u64)
        as u32;
    let mut v28069: u32 = (v28068 as u64
        & 126 as u64 as u64) as u32;
    let mut v28070: u32 = (v28069 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v28071: u32 = ((v28070 as u64) << 1 as u64)
        as u32;
    let mut v28072: u32 = (v28071 as u64
        & 96 as u64 as u64) as u32;
    let mut v28073: u32 = (v28070 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v28074: u32 = (v28073 as u64).wrapping_sub(v28072 as u64)
        as u32;
    let mut v28075: u32 = (v28074 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v28076: u32 = ((v28075 as u64) << 1 as u64)
        as u32;
    let mut v28077: u32 = (v28076 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v28078: u32 = (v28075 as u64).wrapping_sub(v28077 as u64)
        as u32;
    let mut v28079: u32 = (v28078 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v28080: u32 = (v28079 as u64
        ^ 428247089 as u64 as u64) as u32;
    let mut v28081: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v28082: u32 = v28081 as u32;
    let mut v28083: u32 = (v28080 as u64 & v28082 as u64) as u32;
    let mut v28084: u32 = ((v28083 as u64) << 1 as u64)
        as u32;
    let mut v28085: u32 = (v28084 as u64
        & 206 as u64 as u64) as u32;
    let mut v28086: u32 = (v28083 as u64).wrapping_sub(v28085 as u64)
        as u32;
    let mut v28087: u8 = v28086 as u8;
    let mut v28088: u8 = (v28087 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v28089: u8 = (v28088 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v28090: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v28091: u8 = v28090 as u8;
    let mut v28092: u8 = (v28091 as u64
        & 31 as u64 as u64) as u8;
    let mut v28093: u8 = (v28089 as u64 >> v28092 as i32)
        as u8;
    let mut v28094: u64 = v28067 << 3 as u64;
    let mut v28095: u64 = v28094.wrapping_add((*s).v84);
    let mut v28096: u64 = profile_read((*s).ctx, v28095, 8 as u64);
    let mut v28097: u8 = ((v28093 as u64) << 1 as u64)
        as u8;
    let mut v28098: u8 = v28079 as u8;
    let mut v28099: u8 = (v28098 as u64
        ^ 49 as u64 as u64) as u8;
    let mut v28100: u8 = (v28097 as u64
        & 20 as u64 as u64) as u8;
    let mut v28101: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v28102: u8 = v28101 as u8;
    let mut v28103: u8 = (v28102 as u64
        & 31 as u64 as u64) as u8;
    let mut v28104: u8 = ((v28099 as u64) << v28103 as i32)
        as u8;
    let mut v28105: u8 = ((v28104 as u64) << 1 as u64)
        as u8;
    let mut v28106: u8 = (v28105 as u64
        & 100 as u64 as u64) as u8;
    let mut v28107: u64 = v28096
        .wrapping_add(18446744072017982422 as u64 as u64);
    let mut v28108: u64 = profile_read((*s).ctx, v28107, 4 as u64);
    let mut v28109: u32 = v28108 as u32;
    let mut v28110: u32 = (v28109 as u64
        ^ 2885863663 as u64 as u64) as u32;
    let mut v28111: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v28112: u32 = v28111 as u32;
    let mut v28113: u32 = (v28110 as u64 & v28112 as u64) as u32;
    let mut v28114: u32 = ((v28113 as u64) << 1 as u64)
        as u32;
    let mut v28115: u32 = (v28114 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v28116: u32 = (v28113 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v28117: u32 = (v28116 as u64).wrapping_sub(v28115 as u64)
        as u32;
    let mut v28118: u8 = (v28093 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v28119: u8 = (v28118 as u64).wrapping_sub(v28100 as u64)
        as u8;
    let mut v28120: u8 = (v28104 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v28121: u8 = (v28120 as u64).wrapping_sub(v28106 as u64)
        as u8;
    let mut v28122: u32 = (v28117 as u64 >> 1 as u64)
        as u32;
    let mut v28123: u8 = (v28121 as u64 ^ v28119 as u64) as u8;
    let mut v28124: u8 = (v28123 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v28125: u8 = (v28124 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v28126: u32 = v28125 as u32;
    let mut v28127: u64 = v28125 as u64;
    let mut v28128: u32 = (v28126 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v28129: u32 = ((v28126 as u64) << 1 as u64)
        as u32;
    let mut v28130: u32 = (v28129 as u64
        & 500 as u64 as u64) as u32;
    let mut v28131: u32 = (v28128 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v28132: u32 = (v28131 as u64).wrapping_add(v28130 as u64)
        as u32;
    let mut v28133: u64 = v28132 as u64;
    let mut v28134: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28135: u32 = (v28122 as u64 ^ v28109 as u64) as u32;
    let mut v28136: u32 = (v28135 as u64
        ^ 2724497031 as u64 as u64) as u32;
    let mut v28137: u64 = v28127 << 2 as u64;
    let mut v28138: u64 = v28137.wrapping_add(v28134);
    profile_write((*s).ctx, v28138, 4 as u64, v28133);
    let mut v28140: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v28141: u32 = v28140 as u32;
    let mut v28142: u32 = (v28136 as u64 & v28141 as u64) as u32;
    let mut v28143: u32 = ((v28142 as u64) << 1 as u64)
        as u32;
    let mut v28144: u32 = (v28143 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v28145: u32 = (v28142 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v28146: u32 = (v28145 as u64).wrapping_sub(v28144 as u64)
        as u32;
    let mut v28147: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v28148: u32 = v28147 as u32;
    let mut v28149: u32 = (v28136 as u64 & v28148 as u64) as u32;
    let mut v28150: u32 = ((v28149 as u64) << 1 as u64)
        as u32;
    let mut v28151: u32 = (v28150 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v28152: u32 = (v28149 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v28153: u32 = (v28152 as u64).wrapping_sub(v28151 as u64)
        as u32;
    let mut v28154: u32 = (v28146 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v28155: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v28156: u32 = v28155 as u32;
    let mut v28157: u32 = (v28156 as u64
        & 31 as u64 as u64) as u32;
    let mut v28158: u32 = ((v28154 as u64) << v28157) as u32;
    let mut v28159: u32 = ((v28158 as u64) << 1 as u64)
        as u32;
    let mut v28160: u32 = (v28159 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v28161: u32 = (v28153 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v28162: u32 = (v28158 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v28163: u32 = (v28162 as u64).wrapping_sub(v28160 as u64)
        as u32;
    let mut v28164: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v28165: u32 = v28164 as u32;
    let mut v28166: u32 = (v28165 as u64
        & 31 as u64 as u64) as u32;
    let mut v28167: u32 = (v28161 as u64 >> v28166) as u32;
    let mut v28168: u32 = ((v28167 as u64) << 1 as u64)
        as u32;
    let mut v28169: u32 = (v28168 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v28170: u32 = (v28167 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v28171: u32 = (v28170 as u64).wrapping_sub(v28169 as u64)
        as u32;
    let mut v28172: u32 = (v28171 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v28173: u32 = (v28163 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v28174: u32 = (v28173 as u64 | v28172 as u64) as u32;
    let mut v28175: u32 = ((v28174 as u64) << 1 as u64)
        as u32;
    let mut v28176: u32 = (v28175 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v28177: u32 = (v28174 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v28178: u32 = (v28177 as u64).wrapping_sub(v28176 as u64)
        as u32;
    let mut v28179: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v28180: u64 = v28179 ^ (*s).v14059;
    let mut v28181: u32 = v28180 as u32;
    let mut v28182: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28183: u64 = v28137.wrapping_add(v28182);
    let mut v28184: u64 = profile_read((*s).ctx, v28183, 1 as u64);
    let mut v28185: u32 = (v28178 as u64 ^ v28181 as u64) as u32;
    let mut v28186: u32 = (v28185 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v28187: u64 = v28186 as u64;
    let mut v28188: u64 = v28184 << 2 as u64;
    let mut v28189: u64 = v28188 & 1020 as u64 as u64;
    let mut v28190: u64 = v28189.wrapping_add(v28182);
    profile_write((*s).ctx, v28190, 4 as u64, v28187);
    let mut v28192: u64 = (*s)
        .v14058
        .wrapping_add(616 as u64 as u64);
    let mut v28193: u64 = profile_read((*s).ctx, v28192, 4 as u64);
    let mut v28194: u64 = v28193 ^ (*s).v14157;
    let mut v28195: u32 = v28194 as u32;
    let mut v28196: u32 = (v28195 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v28197: u64 = v28196 as u64;
    let mut v28198: u64 = v28057
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v28198);
    let mut v28200: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v28201: u32 = (v28063 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v28202: u64 = v28137.wrapping_add(v28200);
    profile_write((*s).ctx, v28202, 4 as u64, v28197);
    let mut v28204: u64 = v28201 as i32 as u64;
    let mut v28205: u64 = v28204 << 2 as u64;
    let mut v28206: u64 = v28205.wrapping_add((*s).v61);
    let mut v28207: u64 = profile_read((*s).ctx, v28206, 4 as u64);
    let mut v28208: u64 = v28207
        & 4294967295 as u64 as u64;
    let mut v28209: u8 = ((v28208 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v28209 != 0 {
        return 113 as u32
    } else {
        (*s).v68 = 188426 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_113(mut s: *mut forward_state) -> u32 {
    let mut v28211: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v28212: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v28213: u32 = v28212 as u32;
    let mut v28214: u32 = (v28213 as u64
        & 93 as u64 as u64) as u32;
    let mut v28215: u32 = ((v28213 as u64) << 1 as u64)
        as u32;
    let mut v28216: u32 = (v28215 as u64
        & 26 as u64 as u64) as u32;
    let mut v28217: u32 = v28211 as u32;
    let mut v28218: u32 = (v28217 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v28219: u32 = (v28214 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v28220: u32 = (v28219 as u64).wrapping_sub(v28216 as u64)
        as u32;
    let mut v28221: u64 = v28218 as i32 as u64;
    let mut v28222: u32 = (v28220 as u64 >> 1 as u64)
        as u32;
    let mut v28223: u32 = (v28222 as u64
        & 127 as u64 as u64) as u32;
    let mut v28224: u32 = (v28223 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v28225: u32 = ((v28224 as u64) << 1 as u64)
        as u32;
    let mut v28226: u32 = (v28225 as u64
        & 96 as u64 as u64) as u32;
    let mut v28227: u32 = (v28224 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v28228: u32 = (v28227 as u64).wrapping_sub(v28226 as u64)
        as u32;
    let mut v28229: u32 = (v28228 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v28230: u32 = ((v28229 as u64) << 1 as u64)
        as u32;
    let mut v28231: u32 = (v28230 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v28232: u32 = (v28229 as u64).wrapping_sub(v28231 as u64)
        as u32;
    let mut v28233: u32 = (v28232 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v28234: u32 = (v28233 as u64
        ^ 428247088 as u64 as u64) as u32;
    let mut v28235: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v28236: u32 = v28235 as u32;
    let mut v28237: u32 = (v28234 as u64 & v28236 as u64) as u32;
    let mut v28238: u32 = ((v28237 as u64) << 1 as u64)
        as u32;
    let mut v28239: u32 = (v28238 as u64
        & 206 as u64 as u64) as u32;
    let mut v28240: u32 = (v28237 as u64).wrapping_sub(v28239 as u64)
        as u32;
    let mut v28241: u8 = v28240 as u8;
    let mut v28242: u8 = (v28241 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v28243: u8 = (v28242 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v28244: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v28245: u8 = v28244 as u8;
    let mut v28246: u8 = (v28245 as u64
        & 31 as u64 as u64) as u8;
    let mut v28247: u8 = (v28243 as u64 >> v28246 as i32)
        as u8;
    let mut v28248: u64 = v28221 << 3 as u64;
    let mut v28249: u64 = v28248.wrapping_add((*s).v84);
    let mut v28250: u64 = profile_read((*s).ctx, v28249, 8 as u64);
    let mut v28251: u8 = ((v28247 as u64) << 1 as u64)
        as u8;
    let mut v28252: u8 = v28233 as u8;
    let mut v28253: u8 = (v28252 as u64
        ^ 48 as u64 as u64) as u8;
    let mut v28254: u8 = (v28251 as u64
        & 20 as u64 as u64) as u8;
    let mut v28255: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v28256: u8 = v28255 as u8;
    let mut v28257: u8 = (v28256 as u64
        & 31 as u64 as u64) as u8;
    let mut v28258: u8 = ((v28253 as u64) << v28257 as i32)
        as u8;
    let mut v28259: u8 = ((v28258 as u64) << 1 as u64)
        as u8;
    let mut v28260: u8 = (v28259 as u64
        & 100 as u64 as u64) as u8;
    let mut v28261: u64 = v28250
        .wrapping_add(18446744072017982418 as u64 as u64);
    let mut v28262: u64 = profile_read((*s).ctx, v28261, 4 as u64);
    let mut v28263: u32 = v28262 as u32;
    let mut v28264: u32 = (v28263 as u64
        ^ 2885863662 as u64 as u64) as u32;
    let mut v28265: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v28266: u32 = v28265 as u32;
    let mut v28267: u32 = (v28264 as u64 & v28266 as u64) as u32;
    let mut v28268: u32 = ((v28267 as u64) << 1 as u64)
        as u32;
    let mut v28269: u32 = (v28268 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v28270: u32 = (v28267 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v28271: u32 = (v28270 as u64).wrapping_sub(v28269 as u64)
        as u32;
    let mut v28272: u8 = (v28247 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v28273: u8 = (v28272 as u64).wrapping_sub(v28254 as u64)
        as u8;
    let mut v28274: u8 = (v28258 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v28275: u8 = (v28274 as u64).wrapping_sub(v28260 as u64)
        as u8;
    let mut v28276: u32 = (v28271 as u64 >> 1 as u64)
        as u32;
    let mut v28277: u8 = (v28275 as u64 ^ v28273 as u64) as u8;
    let mut v28278: u8 = (v28277 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v28279: u8 = (v28278 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v28280: u32 = v28279 as u32;
    let mut v28281: u64 = v28279 as u64;
    let mut v28282: u32 = (v28280 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v28283: u32 = ((v28280 as u64) << 1 as u64)
        as u32;
    let mut v28284: u32 = (v28283 as u64
        & 500 as u64 as u64) as u32;
    let mut v28285: u32 = (v28282 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v28286: u32 = (v28285 as u64).wrapping_add(v28284 as u64)
        as u32;
    let mut v28287: u64 = v28286 as u64;
    let mut v28288: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28289: u32 = (v28276 as u64 ^ v28263 as u64) as u32;
    let mut v28290: u32 = (v28289 as u64
        ^ 2724497030 as u64 as u64) as u32;
    let mut v28291: u64 = v28281 << 2 as u64;
    let mut v28292: u64 = v28291.wrapping_add(v28288);
    profile_write((*s).ctx, v28292, 4 as u64, v28287);
    let mut v28294: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v28295: u32 = v28294 as u32;
    let mut v28296: u32 = (v28290 as u64 & v28295 as u64) as u32;
    let mut v28297: u32 = ((v28296 as u64) << 1 as u64)
        as u32;
    let mut v28298: u32 = (v28297 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v28299: u32 = (v28296 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v28300: u32 = (v28299 as u64).wrapping_sub(v28298 as u64)
        as u32;
    let mut v28301: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v28302: u32 = v28301 as u32;
    let mut v28303: u32 = (v28290 as u64 & v28302 as u64) as u32;
    let mut v28304: u32 = ((v28303 as u64) << 1 as u64)
        as u32;
    let mut v28305: u32 = (v28304 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v28306: u32 = (v28303 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v28307: u32 = (v28306 as u64).wrapping_sub(v28305 as u64)
        as u32;
    let mut v28308: u32 = (v28300 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v28309: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v28310: u32 = v28309 as u32;
    let mut v28311: u32 = (v28310 as u64
        & 31 as u64 as u64) as u32;
    let mut v28312: u32 = ((v28308 as u64) << v28311) as u32;
    let mut v28313: u32 = ((v28312 as u64) << 1 as u64)
        as u32;
    let mut v28314: u32 = (v28313 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v28315: u32 = (v28307 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v28316: u32 = (v28312 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v28317: u32 = (v28316 as u64).wrapping_sub(v28314 as u64)
        as u32;
    let mut v28318: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v28319: u32 = v28318 as u32;
    let mut v28320: u32 = (v28319 as u64
        & 31 as u64 as u64) as u32;
    let mut v28321: u32 = (v28315 as u64 >> v28320) as u32;
    let mut v28322: u32 = ((v28321 as u64) << 1 as u64)
        as u32;
    let mut v28323: u32 = (v28322 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v28324: u32 = (v28321 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v28325: u32 = (v28324 as u64).wrapping_sub(v28323 as u64)
        as u32;
    let mut v28326: u32 = (v28325 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v28327: u32 = (v28317 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v28328: u32 = (v28327 as u64 | v28326 as u64) as u32;
    let mut v28329: u32 = ((v28328 as u64) << 1 as u64)
        as u32;
    let mut v28330: u32 = (v28329 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v28331: u32 = (v28328 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v28332: u32 = (v28331 as u64).wrapping_sub(v28330 as u64)
        as u32;
    let mut v28333: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v28334: u64 = v28333 ^ (*s).v14059;
    let mut v28335: u32 = v28334 as u32;
    let mut v28336: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28337: u64 = v28291.wrapping_add(v28336);
    let mut v28338: u64 = profile_read((*s).ctx, v28337, 1 as u64);
    let mut v28339: u32 = (v28332 as u64 ^ v28335 as u64) as u32;
    let mut v28340: u32 = (v28339 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v28341: u64 = v28340 as u64;
    let mut v28342: u64 = v28338 << 2 as u64;
    let mut v28343: u64 = v28342 & 1020 as u64 as u64;
    let mut v28344: u64 = v28343.wrapping_add(v28336);
    profile_write((*s).ctx, v28344, 4 as u64, v28341);
    let mut v28346: u64 = (*s)
        .v14058
        .wrapping_add(620 as u64 as u64);
    let mut v28347: u64 = profile_read((*s).ctx, v28346, 4 as u64);
    let mut v28348: u64 = v28347 ^ (*s).v14157;
    let mut v28349: u32 = v28348 as u32;
    let mut v28350: u32 = (v28349 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v28351: u64 = v28350 as u64;
    let mut v28352: u64 = v28211
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v28352);
    let mut v28354: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v28355: u32 = (v28217 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v28356: u64 = v28291.wrapping_add(v28354);
    profile_write((*s).ctx, v28356, 4 as u64, v28351);
    let mut v28358: u64 = v28355 as i32 as u64;
    let mut v28359: u64 = v28358 << 2 as u64;
    let mut v28360: u64 = v28359.wrapping_add((*s).v61);
    let mut v28361: u64 = profile_read((*s).ctx, v28360, 4 as u64);
    let mut v28362: u64 = v28361
        & 4294967295 as u64 as u64;
    let mut v28363: u8 = ((v28362 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v28363 != 0 {
        return 114 as u32
    } else {
        (*s).v68 = 188578 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_114(mut s: *mut forward_state) -> u32 {
    let mut v28365: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v28366: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v28367: u32 = v28366 as u32;
    let mut v28368: u32 = (v28367 as u64
        & 94 as u64 as u64) as u32;
    let mut v28369: u32 = ((v28367 as u64) << 1 as u64)
        as u32;
    let mut v28370: u32 = (v28369 as u64
        & 24 as u64 as u64) as u32;
    let mut v28371: u32 = v28365 as u32;
    let mut v28372: u32 = (v28371 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v28373: u32 = (v28368 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v28374: u32 = (v28373 as u64).wrapping_sub(v28370 as u64)
        as u32;
    let mut v28375: u64 = v28372 as i32 as u64;
    let mut v28376: u32 = (v28374 as u64 >> 1 as u64)
        as u32;
    let mut v28377: u32 = (v28376 as u64
        & 127 as u64 as u64) as u32;
    let mut v28378: u32 = (v28377 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v28379: u32 = ((v28378 as u64) << 1 as u64)
        as u32;
    let mut v28380: u32 = (v28379 as u64
        & 96 as u64 as u64) as u32;
    let mut v28381: u32 = (v28378 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v28382: u32 = (v28381 as u64).wrapping_sub(v28380 as u64)
        as u32;
    let mut v28383: u32 = (v28382 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v28384: u32 = ((v28383 as u64) << 1 as u64)
        as u32;
    let mut v28385: u32 = (v28384 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v28386: u32 = (v28383 as u64).wrapping_sub(v28385 as u64)
        as u32;
    let mut v28387: u32 = (v28386 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v28388: u32 = (v28387 as u64
        ^ 428247091 as u64 as u64) as u32;
    let mut v28389: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v28390: u32 = v28389 as u32;
    let mut v28391: u32 = (v28388 as u64 & v28390 as u64) as u32;
    let mut v28392: u32 = ((v28391 as u64) << 1 as u64)
        as u32;
    let mut v28393: u32 = (v28392 as u64
        & 206 as u64 as u64) as u32;
    let mut v28394: u32 = (v28391 as u64).wrapping_sub(v28393 as u64)
        as u32;
    let mut v28395: u8 = v28394 as u8;
    let mut v28396: u8 = (v28395 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v28397: u8 = (v28396 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v28398: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v28399: u8 = v28398 as u8;
    let mut v28400: u8 = (v28399 as u64
        & 31 as u64 as u64) as u8;
    let mut v28401: u8 = (v28397 as u64 >> v28400 as i32)
        as u8;
    let mut v28402: u64 = v28375 << 3 as u64;
    let mut v28403: u64 = v28402.wrapping_add((*s).v84);
    let mut v28404: u64 = profile_read((*s).ctx, v28403, 8 as u64);
    let mut v28405: u8 = ((v28401 as u64) << 1 as u64)
        as u8;
    let mut v28406: u8 = v28387 as u8;
    let mut v28407: u8 = (v28406 as u64
        ^ 51 as u64 as u64) as u8;
    let mut v28408: u8 = (v28405 as u64
        & 20 as u64 as u64) as u8;
    let mut v28409: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v28410: u8 = v28409 as u8;
    let mut v28411: u8 = (v28410 as u64
        & 31 as u64 as u64) as u8;
    let mut v28412: u8 = ((v28407 as u64) << v28411 as i32)
        as u8;
    let mut v28413: u8 = ((v28412 as u64) << 1 as u64)
        as u8;
    let mut v28414: u8 = (v28413 as u64
        & 100 as u64 as u64) as u8;
    let mut v28415: u64 = v28404
        .wrapping_add(18446744072017982414 as u64 as u64);
    let mut v28416: u64 = profile_read((*s).ctx, v28415, 4 as u64);
    let mut v28417: u32 = v28416 as u32;
    let mut v28418: u32 = (v28417 as u64
        ^ 2885863661 as u64 as u64) as u32;
    let mut v28419: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v28420: u32 = v28419 as u32;
    let mut v28421: u32 = (v28418 as u64 & v28420 as u64) as u32;
    let mut v28422: u32 = ((v28421 as u64) << 1 as u64)
        as u32;
    let mut v28423: u32 = (v28422 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v28424: u32 = (v28421 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v28425: u32 = (v28424 as u64).wrapping_sub(v28423 as u64)
        as u32;
    let mut v28426: u8 = (v28401 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v28427: u8 = (v28426 as u64).wrapping_sub(v28408 as u64)
        as u8;
    let mut v28428: u8 = (v28412 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v28429: u8 = (v28428 as u64).wrapping_sub(v28414 as u64)
        as u8;
    let mut v28430: u32 = (v28425 as u64 >> 1 as u64)
        as u32;
    let mut v28431: u8 = (v28429 as u64 ^ v28427 as u64) as u8;
    let mut v28432: u8 = (v28431 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v28433: u8 = (v28432 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v28434: u32 = v28433 as u32;
    let mut v28435: u64 = v28433 as u64;
    let mut v28436: u32 = (v28434 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v28437: u32 = ((v28434 as u64) << 1 as u64)
        as u32;
    let mut v28438: u32 = (v28437 as u64
        & 500 as u64 as u64) as u32;
    let mut v28439: u32 = (v28436 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v28440: u32 = (v28439 as u64).wrapping_add(v28438 as u64)
        as u32;
    let mut v28441: u64 = v28440 as u64;
    let mut v28442: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28443: u32 = (v28430 as u64 ^ v28417 as u64) as u32;
    let mut v28444: u32 = (v28443 as u64
        ^ 2724497029 as u64 as u64) as u32;
    let mut v28445: u64 = v28435 << 2 as u64;
    let mut v28446: u64 = v28445.wrapping_add(v28442);
    profile_write((*s).ctx, v28446, 4 as u64, v28441);
    let mut v28448: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v28449: u32 = v28448 as u32;
    let mut v28450: u32 = (v28444 as u64 & v28449 as u64) as u32;
    let mut v28451: u32 = ((v28450 as u64) << 1 as u64)
        as u32;
    let mut v28452: u32 = (v28451 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v28453: u32 = (v28450 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v28454: u32 = (v28453 as u64).wrapping_sub(v28452 as u64)
        as u32;
    let mut v28455: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v28456: u32 = v28455 as u32;
    let mut v28457: u32 = (v28444 as u64 & v28456 as u64) as u32;
    let mut v28458: u32 = ((v28457 as u64) << 1 as u64)
        as u32;
    let mut v28459: u32 = (v28458 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v28460: u32 = (v28457 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v28461: u32 = (v28460 as u64).wrapping_sub(v28459 as u64)
        as u32;
    let mut v28462: u32 = (v28454 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v28463: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v28464: u32 = v28463 as u32;
    let mut v28465: u32 = (v28464 as u64
        & 31 as u64 as u64) as u32;
    let mut v28466: u32 = ((v28462 as u64) << v28465) as u32;
    let mut v28467: u32 = ((v28466 as u64) << 1 as u64)
        as u32;
    let mut v28468: u32 = (v28467 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v28469: u32 = (v28461 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v28470: u32 = (v28466 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v28471: u32 = (v28470 as u64).wrapping_sub(v28468 as u64)
        as u32;
    let mut v28472: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v28473: u32 = v28472 as u32;
    let mut v28474: u32 = (v28473 as u64
        & 31 as u64 as u64) as u32;
    let mut v28475: u32 = (v28469 as u64 >> v28474) as u32;
    let mut v28476: u32 = ((v28475 as u64) << 1 as u64)
        as u32;
    let mut v28477: u32 = (v28476 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v28478: u32 = (v28475 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v28479: u32 = (v28478 as u64).wrapping_sub(v28477 as u64)
        as u32;
    let mut v28480: u32 = (v28479 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v28481: u32 = (v28471 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v28482: u32 = (v28481 as u64 | v28480 as u64) as u32;
    let mut v28483: u32 = ((v28482 as u64) << 1 as u64)
        as u32;
    let mut v28484: u32 = (v28483 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v28485: u32 = (v28482 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v28486: u32 = (v28485 as u64).wrapping_sub(v28484 as u64)
        as u32;
    let mut v28487: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v28488: u64 = v28487 ^ (*s).v14059;
    let mut v28489: u32 = v28488 as u32;
    let mut v28490: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28491: u64 = v28445.wrapping_add(v28490);
    let mut v28492: u64 = profile_read((*s).ctx, v28491, 1 as u64);
    let mut v28493: u32 = (v28486 as u64 ^ v28489 as u64) as u32;
    let mut v28494: u32 = (v28493 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v28495: u64 = v28494 as u64;
    let mut v28496: u64 = v28492 << 2 as u64;
    let mut v28497: u64 = v28496 & 1020 as u64 as u64;
    let mut v28498: u64 = v28497.wrapping_add(v28490);
    profile_write((*s).ctx, v28498, 4 as u64, v28495);
    let mut v28500: u64 = (*s)
        .v14058
        .wrapping_add(608 as u64 as u64);
    let mut v28501: u64 = profile_read((*s).ctx, v28500, 4 as u64);
    let mut v28502: u64 = v28501 ^ (*s).v14157;
    let mut v28503: u32 = v28502 as u32;
    let mut v28504: u32 = (v28503 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v28505: u64 = v28504 as u64;
    let mut v28506: u64 = v28365
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v28506);
    let mut v28508: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v28509: u32 = (v28371 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v28510: u64 = v28445.wrapping_add(v28508);
    profile_write((*s).ctx, v28510, 4 as u64, v28505);
    let mut v28512: u64 = v28509 as i32 as u64;
    let mut v28513: u64 = v28512 << 2 as u64;
    let mut v28514: u64 = v28513.wrapping_add((*s).v61);
    let mut v28515: u64 = profile_read((*s).ctx, v28514, 4 as u64);
    let mut v28516: u64 = v28515
        & 4294967295 as u64 as u64;
    let mut v28517: u8 = ((v28516 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v28517 != 0 {
        return 115 as u32
    } else {
        (*s).v68 = 188730 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_115(mut s: *mut forward_state) -> u32 {
    let mut v28519: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v28520: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v28521: u32 = v28520 as u32;
    let mut v28522: u32 = (v28521 as u64
        & 95 as u64 as u64) as u32;
    let mut v28523: u32 = ((v28521 as u64) << 1 as u64)
        as u32;
    let mut v28524: u32 = (v28523 as u64
        & 26 as u64 as u64) as u32;
    let mut v28525: u32 = v28519 as u32;
    let mut v28526: u32 = (v28525 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v28527: u32 = (v28522 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v28528: u32 = (v28527 as u64).wrapping_sub(v28524 as u64)
        as u32;
    let mut v28529: u64 = v28526 as i32 as u64;
    let mut v28530: u32 = (v28528 as u64 >> 1 as u64)
        as u32;
    let mut v28531: u32 = (v28530 as u64
        & 127 as u64 as u64) as u32;
    let mut v28532: u32 = (v28531 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v28533: u32 = ((v28532 as u64) << 1 as u64)
        as u32;
    let mut v28534: u32 = (v28533 as u64
        & 96 as u64 as u64) as u32;
    let mut v28535: u32 = (v28532 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v28536: u32 = (v28535 as u64).wrapping_sub(v28534 as u64)
        as u32;
    let mut v28537: u32 = (v28536 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v28538: u32 = ((v28537 as u64) << 1 as u64)
        as u32;
    let mut v28539: u32 = (v28538 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v28540: u32 = (v28537 as u64).wrapping_sub(v28539 as u64)
        as u32;
    let mut v28541: u32 = (v28540 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v28542: u32 = (v28541 as u64
        ^ 428247090 as u64 as u64) as u32;
    let mut v28543: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v28544: u32 = v28543 as u32;
    let mut v28545: u32 = (v28542 as u64 & v28544 as u64) as u32;
    let mut v28546: u32 = ((v28545 as u64) << 1 as u64)
        as u32;
    let mut v28547: u32 = (v28546 as u64
        & 206 as u64 as u64) as u32;
    let mut v28548: u32 = (v28545 as u64).wrapping_sub(v28547 as u64)
        as u32;
    let mut v28549: u8 = v28548 as u8;
    let mut v28550: u8 = (v28549 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v28551: u8 = (v28550 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v28552: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v28553: u8 = v28552 as u8;
    let mut v28554: u8 = (v28553 as u64
        & 31 as u64 as u64) as u8;
    let mut v28555: u8 = (v28551 as u64 >> v28554 as i32)
        as u8;
    let mut v28556: u64 = v28529 << 3 as u64;
    let mut v28557: u64 = v28556.wrapping_add((*s).v84);
    let mut v28558: u64 = profile_read((*s).ctx, v28557, 8 as u64);
    let mut v28559: u8 = ((v28555 as u64) << 1 as u64)
        as u8;
    let mut v28560: u8 = v28541 as u8;
    let mut v28561: u8 = (v28560 as u64
        ^ 50 as u64 as u64) as u8;
    let mut v28562: u8 = (v28559 as u64
        & 20 as u64 as u64) as u8;
    let mut v28563: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v28564: u8 = v28563 as u8;
    let mut v28565: u8 = (v28564 as u64
        & 31 as u64 as u64) as u8;
    let mut v28566: u8 = ((v28561 as u64) << v28565 as i32)
        as u8;
    let mut v28567: u8 = ((v28566 as u64) << 1 as u64)
        as u8;
    let mut v28568: u8 = (v28567 as u64
        & 100 as u64 as u64) as u8;
    let mut v28569: u64 = v28558
        .wrapping_add(18446744072017982410 as u64 as u64);
    let mut v28570: u64 = profile_read((*s).ctx, v28569, 4 as u64);
    let mut v28571: u32 = v28570 as u32;
    let mut v28572: u32 = (v28571 as u64
        ^ 2885863660 as u64 as u64) as u32;
    let mut v28573: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v28574: u32 = v28573 as u32;
    let mut v28575: u32 = (v28572 as u64 & v28574 as u64) as u32;
    let mut v28576: u32 = ((v28575 as u64) << 1 as u64)
        as u32;
    let mut v28577: u32 = (v28576 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v28578: u32 = (v28575 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v28579: u32 = (v28578 as u64).wrapping_sub(v28577 as u64)
        as u32;
    let mut v28580: u8 = (v28555 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v28581: u8 = (v28580 as u64).wrapping_sub(v28562 as u64)
        as u8;
    let mut v28582: u8 = (v28566 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v28583: u8 = (v28582 as u64).wrapping_sub(v28568 as u64)
        as u8;
    let mut v28584: u32 = (v28579 as u64 >> 1 as u64)
        as u32;
    let mut v28585: u8 = (v28583 as u64 ^ v28581 as u64) as u8;
    let mut v28586: u8 = (v28585 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v28587: u8 = (v28586 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v28588: u32 = v28587 as u32;
    let mut v28589: u64 = v28587 as u64;
    let mut v28590: u32 = (v28588 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v28591: u32 = ((v28588 as u64) << 1 as u64)
        as u32;
    let mut v28592: u32 = (v28591 as u64
        & 500 as u64 as u64) as u32;
    let mut v28593: u32 = (v28590 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v28594: u32 = (v28593 as u64).wrapping_add(v28592 as u64)
        as u32;
    let mut v28595: u64 = v28594 as u64;
    let mut v28596: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28597: u32 = (v28584 as u64 ^ v28571 as u64) as u32;
    let mut v28598: u32 = (v28597 as u64
        ^ 2724497028 as u64 as u64) as u32;
    let mut v28599: u64 = v28589 << 2 as u64;
    let mut v28600: u64 = v28599.wrapping_add(v28596);
    profile_write((*s).ctx, v28600, 4 as u64, v28595);
    let mut v28602: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v28603: u32 = v28602 as u32;
    let mut v28604: u32 = (v28598 as u64 & v28603 as u64) as u32;
    let mut v28605: u32 = ((v28604 as u64) << 1 as u64)
        as u32;
    let mut v28606: u32 = (v28605 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v28607: u32 = (v28604 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v28608: u32 = (v28607 as u64).wrapping_sub(v28606 as u64)
        as u32;
    let mut v28609: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v28610: u32 = v28609 as u32;
    let mut v28611: u32 = (v28598 as u64 & v28610 as u64) as u32;
    let mut v28612: u32 = ((v28611 as u64) << 1 as u64)
        as u32;
    let mut v28613: u32 = (v28612 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v28614: u32 = (v28611 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v28615: u32 = (v28614 as u64).wrapping_sub(v28613 as u64)
        as u32;
    let mut v28616: u32 = (v28608 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v28617: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v28618: u32 = v28617 as u32;
    let mut v28619: u32 = (v28618 as u64
        & 31 as u64 as u64) as u32;
    let mut v28620: u32 = ((v28616 as u64) << v28619) as u32;
    let mut v28621: u32 = ((v28620 as u64) << 1 as u64)
        as u32;
    let mut v28622: u32 = (v28621 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v28623: u32 = (v28615 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v28624: u32 = (v28620 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v28625: u32 = (v28624 as u64).wrapping_sub(v28622 as u64)
        as u32;
    let mut v28626: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v28627: u32 = v28626 as u32;
    let mut v28628: u32 = (v28627 as u64
        & 31 as u64 as u64) as u32;
    let mut v28629: u32 = (v28623 as u64 >> v28628) as u32;
    let mut v28630: u32 = ((v28629 as u64) << 1 as u64)
        as u32;
    let mut v28631: u32 = (v28630 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v28632: u32 = (v28629 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v28633: u32 = (v28632 as u64).wrapping_sub(v28631 as u64)
        as u32;
    let mut v28634: u32 = (v28633 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v28635: u32 = (v28625 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v28636: u32 = (v28635 as u64 | v28634 as u64) as u32;
    let mut v28637: u32 = ((v28636 as u64) << 1 as u64)
        as u32;
    let mut v28638: u32 = (v28637 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v28639: u32 = (v28636 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v28640: u32 = (v28639 as u64).wrapping_sub(v28638 as u64)
        as u32;
    let mut v28641: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v28642: u64 = v28641 ^ (*s).v14059;
    let mut v28643: u32 = v28642 as u32;
    let mut v28644: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28645: u64 = v28599.wrapping_add(v28644);
    let mut v28646: u64 = profile_read((*s).ctx, v28645, 1 as u64);
    let mut v28647: u32 = (v28640 as u64 ^ v28643 as u64) as u32;
    let mut v28648: u32 = (v28647 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v28649: u64 = v28648 as u64;
    let mut v28650: u64 = v28646 << 2 as u64;
    let mut v28651: u64 = v28650 & 1020 as u64 as u64;
    let mut v28652: u64 = v28651.wrapping_add(v28644);
    profile_write((*s).ctx, v28652, 4 as u64, v28649);
    let mut v28654: u64 = (*s)
        .v14058
        .wrapping_add(612 as u64 as u64);
    let mut v28655: u64 = profile_read((*s).ctx, v28654, 4 as u64);
    let mut v28656: u64 = v28655 ^ (*s).v14157;
    let mut v28657: u32 = v28656 as u32;
    let mut v28658: u32 = (v28657 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v28659: u64 = v28658 as u64;
    let mut v28660: u64 = v28519
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v28660);
    let mut v28662: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v28663: u32 = (v28525 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v28664: u64 = v28599.wrapping_add(v28662);
    profile_write((*s).ctx, v28664, 4 as u64, v28659);
    let mut v28666: u64 = v28663 as i32 as u64;
    let mut v28667: u64 = v28666 << 2 as u64;
    let mut v28668: u64 = v28667.wrapping_add((*s).v61);
    let mut v28669: u64 = profile_read((*s).ctx, v28668, 4 as u64);
    let mut v28670: u64 = v28669
        & 4294967295 as u64 as u64;
    let mut v28671: u8 = ((v28670 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v28671 != 0 {
        return 116 as u32
    } else {
        (*s).v68 = 188882 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_116(mut s: *mut forward_state) -> u32 {
    let mut v28673: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v28674: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v28675: u32 = v28674 as u32;
    let mut v28676: u32 = v28673 as u32;
    let mut v28677: u32 = (v28676 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v28678: u64 = v28677 as i32 as u64;
    let mut v28679: u32 = (v28675 as u64 >> 1 as u64)
        as u32;
    let mut v28680: u32 = (v28679 as u64
        & 48 as u64 as u64) as u32;
    let mut v28681: u32 = (v28680 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v28682: u32 = ((v28681 as u64) << 1 as u64)
        as u32;
    let mut v28683: u32 = (v28682 as u64
        & 96 as u64 as u64) as u32;
    let mut v28684: u32 = (v28681 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v28685: u32 = (v28684 as u64).wrapping_sub(v28683 as u64)
        as u32;
    let mut v28686: u32 = (v28685 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v28687: u32 = ((v28686 as u64) << 1 as u64)
        as u32;
    let mut v28688: u32 = (v28687 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v28689: u32 = (v28686 as u64).wrapping_sub(v28688 as u64)
        as u32;
    let mut v28690: u32 = (v28689 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v28691: u32 = (v28690 as u64
        ^ 428247053 as u64 as u64) as u32;
    let mut v28692: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v28693: u32 = v28692 as u32;
    let mut v28694: u32 = (v28691 as u64 & v28693 as u64) as u32;
    let mut v28695: u32 = ((v28694 as u64) << 1 as u64)
        as u32;
    let mut v28696: u32 = (v28695 as u64
        & 206 as u64 as u64) as u32;
    let mut v28697: u32 = (v28694 as u64).wrapping_sub(v28696 as u64)
        as u32;
    let mut v28698: u8 = v28697 as u8;
    let mut v28699: u8 = (v28698 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v28700: u8 = (v28699 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v28701: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v28702: u8 = v28701 as u8;
    let mut v28703: u8 = (v28702 as u64
        & 31 as u64 as u64) as u8;
    let mut v28704: u8 = (v28700 as u64 >> v28703 as i32)
        as u8;
    let mut v28705: u64 = v28678 << 3 as u64;
    let mut v28706: u64 = v28705.wrapping_add((*s).v84);
    let mut v28707: u64 = profile_read((*s).ctx, v28706, 8 as u64);
    let mut v28708: u8 = ((v28704 as u64) << 1 as u64)
        as u8;
    let mut v28709: u8 = v28690 as u8;
    let mut v28710: u8 = (v28709 as u64
        ^ 13 as u64 as u64) as u8;
    let mut v28711: u8 = (v28708 as u64
        & 20 as u64 as u64) as u8;
    let mut v28712: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v28713: u8 = v28712 as u8;
    let mut v28714: u8 = (v28713 as u64
        & 31 as u64 as u64) as u8;
    let mut v28715: u8 = ((v28710 as u64) << v28714 as i32)
        as u8;
    let mut v28716: u8 = ((v28715 as u64) << 1 as u64)
        as u8;
    let mut v28717: u8 = (v28716 as u64
        & 100 as u64 as u64) as u8;
    let mut v28718: u64 = v28707
        .wrapping_add(18446744072017982534 as u64 as u64);
    let mut v28719: u64 = profile_read((*s).ctx, v28718, 4 as u64);
    let mut v28720: u32 = v28719 as u32;
    let mut v28721: u32 = (v28720 as u64
        ^ 2885863635 as u64 as u64) as u32;
    let mut v28722: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v28723: u32 = v28722 as u32;
    let mut v28724: u32 = (v28721 as u64 & v28723 as u64) as u32;
    let mut v28725: u32 = ((v28724 as u64) << 1 as u64)
        as u32;
    let mut v28726: u32 = (v28725 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v28727: u32 = (v28724 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v28728: u32 = (v28727 as u64).wrapping_sub(v28726 as u64)
        as u32;
    let mut v28729: u8 = (v28704 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v28730: u8 = (v28729 as u64).wrapping_sub(v28711 as u64)
        as u8;
    let mut v28731: u8 = (v28715 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v28732: u8 = (v28731 as u64).wrapping_sub(v28717 as u64)
        as u8;
    let mut v28733: u32 = (v28728 as u64 >> 1 as u64)
        as u32;
    let mut v28734: u8 = (v28732 as u64 ^ v28730 as u64) as u8;
    let mut v28735: u8 = (v28734 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v28736: u8 = (v28735 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v28737: u32 = v28736 as u32;
    let mut v28738: u64 = v28736 as u64;
    let mut v28739: u32 = (v28737 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v28740: u32 = ((v28737 as u64) << 1 as u64)
        as u32;
    let mut v28741: u32 = (v28740 as u64
        & 500 as u64 as u64) as u32;
    let mut v28742: u32 = (v28739 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v28743: u32 = (v28742 as u64).wrapping_add(v28741 as u64)
        as u32;
    let mut v28744: u64 = v28743 as u64;
    let mut v28745: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28746: u32 = (v28733 as u64 ^ v28720 as u64) as u32;
    let mut v28747: u32 = (v28746 as u64
        ^ 2724497083 as u64 as u64) as u32;
    let mut v28748: u64 = v28738 << 2 as u64;
    let mut v28749: u64 = v28748.wrapping_add(v28745);
    profile_write((*s).ctx, v28749, 4 as u64, v28744);
    let mut v28751: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v28752: u32 = v28751 as u32;
    let mut v28753: u32 = (v28747 as u64 & v28752 as u64) as u32;
    let mut v28754: u32 = ((v28753 as u64) << 1 as u64)
        as u32;
    let mut v28755: u32 = (v28754 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v28756: u32 = (v28753 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v28757: u32 = (v28756 as u64).wrapping_sub(v28755 as u64)
        as u32;
    let mut v28758: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v28759: u32 = v28758 as u32;
    let mut v28760: u32 = (v28747 as u64 & v28759 as u64) as u32;
    let mut v28761: u32 = ((v28760 as u64) << 1 as u64)
        as u32;
    let mut v28762: u32 = (v28761 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v28763: u32 = (v28760 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v28764: u32 = (v28763 as u64).wrapping_sub(v28762 as u64)
        as u32;
    let mut v28765: u32 = (v28757 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v28766: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v28767: u32 = v28766 as u32;
    let mut v28768: u32 = (v28767 as u64
        & 31 as u64 as u64) as u32;
    let mut v28769: u32 = ((v28765 as u64) << v28768) as u32;
    let mut v28770: u32 = ((v28769 as u64) << 1 as u64)
        as u32;
    let mut v28771: u32 = (v28770 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v28772: u32 = (v28764 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v28773: u32 = (v28769 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v28774: u32 = (v28773 as u64).wrapping_sub(v28771 as u64)
        as u32;
    let mut v28775: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v28776: u32 = v28775 as u32;
    let mut v28777: u32 = (v28776 as u64
        & 31 as u64 as u64) as u32;
    let mut v28778: u32 = (v28772 as u64 >> v28777) as u32;
    let mut v28779: u32 = ((v28778 as u64) << 1 as u64)
        as u32;
    let mut v28780: u32 = (v28779 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v28781: u32 = (v28778 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v28782: u32 = (v28781 as u64).wrapping_sub(v28780 as u64)
        as u32;
    let mut v28783: u32 = (v28782 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v28784: u32 = (v28774 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v28785: u32 = (v28784 as u64 | v28783 as u64) as u32;
    let mut v28786: u32 = ((v28785 as u64) << 1 as u64)
        as u32;
    let mut v28787: u32 = (v28786 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v28788: u32 = (v28785 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v28789: u32 = (v28788 as u64).wrapping_sub(v28787 as u64)
        as u32;
    let mut v28790: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v28791: u64 = v28790 ^ (*s).v14059;
    let mut v28792: u32 = v28791 as u32;
    let mut v28793: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28794: u64 = v28748.wrapping_add(v28793);
    let mut v28795: u64 = profile_read((*s).ctx, v28794, 1 as u64);
    let mut v28796: u32 = (v28789 as u64 ^ v28792 as u64) as u32;
    let mut v28797: u32 = (v28796 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v28798: u64 = v28797 as u64;
    let mut v28799: u64 = v28795 << 2 as u64;
    let mut v28800: u64 = v28799 & 1020 as u64 as u64;
    let mut v28801: u64 = v28800.wrapping_add(v28793);
    profile_write((*s).ctx, v28801, 4 as u64, v28798);
    let mut v28803: u64 = (*s)
        .v14058
        .wrapping_add(664 as u64 as u64);
    let mut v28804: u64 = profile_read((*s).ctx, v28803, 4 as u64);
    let mut v28805: u64 = v28804 ^ (*s).v14157;
    let mut v28806: u32 = v28805 as u32;
    let mut v28807: u32 = (v28806 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v28808: u64 = v28807 as u64;
    let mut v28809: u64 = v28673
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v28809);
    let mut v28811: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v28812: u32 = (v28676 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v28813: u64 = v28748.wrapping_add(v28811);
    profile_write((*s).ctx, v28813, 4 as u64, v28808);
    let mut v28815: u64 = v28812 as i32 as u64;
    let mut v28816: u64 = v28815 << 2 as u64;
    let mut v28817: u64 = v28816.wrapping_add((*s).v61);
    let mut v28818: u64 = profile_read((*s).ctx, v28817, 4 as u64);
    let mut v28819: u64 = v28818
        & 4294967295 as u64 as u64;
    let mut v28820: u8 = ((v28819 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v28820 != 0 {
        return 117 as u32
    } else {
        (*s).v68 = 189034 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_117(mut s: *mut forward_state) -> u32 {
    let mut v28822: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v28823: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v28824: u32 = v28823 as u32;
    let mut v28825: u32 = (v28824 as u64
        & 97 as u64 as u64) as u32;
    let mut v28826: u32 = ((v28824 as u64) << 1 as u64)
        as u32;
    let mut v28827: u32 = (v28826 as u64
        & 2 as u64 as u64) as u32;
    let mut v28828: u32 = v28822 as u32;
    let mut v28829: u32 = (v28828 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v28830: u32 = (v28825 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v28831: u32 = (v28830 as u64).wrapping_sub(v28827 as u64)
        as u32;
    let mut v28832: u64 = v28829 as i32 as u64;
    let mut v28833: u32 = (v28831 as u64 >> 1 as u64)
        as u32;
    let mut v28834: u32 = (v28833 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v28835: u32 = ((v28834 as u64) << 1 as u64)
        as u32;
    let mut v28836: u32 = (v28835 as u64
        & 96 as u64 as u64) as u32;
    let mut v28837: u32 = (v28834 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v28838: u32 = (v28837 as u64).wrapping_sub(v28836 as u64)
        as u32;
    let mut v28839: u32 = (v28838 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v28840: u32 = ((v28839 as u64) << 1 as u64)
        as u32;
    let mut v28841: u32 = (v28840 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v28842: u32 = (v28839 as u64).wrapping_sub(v28841 as u64)
        as u32;
    let mut v28843: u32 = (v28842 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v28844: u32 = (v28843 as u64
        ^ 428247052 as u64 as u64) as u32;
    let mut v28845: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v28846: u32 = v28845 as u32;
    let mut v28847: u32 = (v28844 as u64 & v28846 as u64) as u32;
    let mut v28848: u32 = ((v28847 as u64) << 1 as u64)
        as u32;
    let mut v28849: u32 = (v28848 as u64
        & 206 as u64 as u64) as u32;
    let mut v28850: u32 = (v28847 as u64).wrapping_sub(v28849 as u64)
        as u32;
    let mut v28851: u8 = v28850 as u8;
    let mut v28852: u8 = (v28851 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v28853: u8 = (v28852 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v28854: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v28855: u8 = v28854 as u8;
    let mut v28856: u8 = (v28855 as u64
        & 31 as u64 as u64) as u8;
    let mut v28857: u8 = (v28853 as u64 >> v28856 as i32)
        as u8;
    let mut v28858: u64 = v28832 << 3 as u64;
    let mut v28859: u64 = v28858.wrapping_add((*s).v84);
    let mut v28860: u64 = profile_read((*s).ctx, v28859, 8 as u64);
    let mut v28861: u8 = ((v28857 as u64) << 1 as u64)
        as u8;
    let mut v28862: u8 = v28843 as u8;
    let mut v28863: u8 = (v28862 as u64
        ^ 12 as u64 as u64) as u8;
    let mut v28864: u8 = (v28861 as u64
        & 20 as u64 as u64) as u8;
    let mut v28865: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v28866: u8 = v28865 as u8;
    let mut v28867: u8 = (v28866 as u64
        & 31 as u64 as u64) as u8;
    let mut v28868: u8 = ((v28863 as u64) << v28867 as i32)
        as u8;
    let mut v28869: u8 = ((v28868 as u64) << 1 as u64)
        as u8;
    let mut v28870: u8 = (v28869 as u64
        & 100 as u64 as u64) as u8;
    let mut v28871: u64 = v28860
        .wrapping_add(18446744072017982530 as u64 as u64);
    let mut v28872: u64 = profile_read((*s).ctx, v28871, 4 as u64);
    let mut v28873: u32 = v28872 as u32;
    let mut v28874: u32 = (v28873 as u64
        ^ 2885863634 as u64 as u64) as u32;
    let mut v28875: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v28876: u32 = v28875 as u32;
    let mut v28877: u32 = (v28874 as u64 & v28876 as u64) as u32;
    let mut v28878: u32 = ((v28877 as u64) << 1 as u64)
        as u32;
    let mut v28879: u32 = (v28878 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v28880: u32 = (v28877 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v28881: u32 = (v28880 as u64).wrapping_sub(v28879 as u64)
        as u32;
    let mut v28882: u8 = (v28857 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v28883: u8 = (v28882 as u64).wrapping_sub(v28864 as u64)
        as u8;
    let mut v28884: u8 = (v28868 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v28885: u8 = (v28884 as u64).wrapping_sub(v28870 as u64)
        as u8;
    let mut v28886: u32 = (v28881 as u64 >> 1 as u64)
        as u32;
    let mut v28887: u8 = (v28885 as u64 ^ v28883 as u64) as u8;
    let mut v28888: u8 = (v28887 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v28889: u8 = (v28888 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v28890: u32 = v28889 as u32;
    let mut v28891: u64 = v28889 as u64;
    let mut v28892: u32 = (v28890 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v28893: u32 = ((v28890 as u64) << 1 as u64)
        as u32;
    let mut v28894: u32 = (v28893 as u64
        & 500 as u64 as u64) as u32;
    let mut v28895: u32 = (v28892 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v28896: u32 = (v28895 as u64).wrapping_add(v28894 as u64)
        as u32;
    let mut v28897: u64 = v28896 as u64;
    let mut v28898: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28899: u32 = (v28886 as u64 ^ v28873 as u64) as u32;
    let mut v28900: u32 = (v28899 as u64
        ^ 2724497082 as u64 as u64) as u32;
    let mut v28901: u64 = v28891 << 2 as u64;
    let mut v28902: u64 = v28901.wrapping_add(v28898);
    profile_write((*s).ctx, v28902, 4 as u64, v28897);
    let mut v28904: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v28905: u32 = v28904 as u32;
    let mut v28906: u32 = (v28900 as u64 & v28905 as u64) as u32;
    let mut v28907: u32 = ((v28906 as u64) << 1 as u64)
        as u32;
    let mut v28908: u32 = (v28907 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v28909: u32 = (v28906 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v28910: u32 = (v28909 as u64).wrapping_sub(v28908 as u64)
        as u32;
    let mut v28911: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v28912: u32 = v28911 as u32;
    let mut v28913: u32 = (v28900 as u64 & v28912 as u64) as u32;
    let mut v28914: u32 = ((v28913 as u64) << 1 as u64)
        as u32;
    let mut v28915: u32 = (v28914 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v28916: u32 = (v28913 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v28917: u32 = (v28916 as u64).wrapping_sub(v28915 as u64)
        as u32;
    let mut v28918: u32 = (v28910 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v28919: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v28920: u32 = v28919 as u32;
    let mut v28921: u32 = (v28920 as u64
        & 31 as u64 as u64) as u32;
    let mut v28922: u32 = ((v28918 as u64) << v28921) as u32;
    let mut v28923: u32 = ((v28922 as u64) << 1 as u64)
        as u32;
    let mut v28924: u32 = (v28923 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v28925: u32 = (v28917 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v28926: u32 = (v28922 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v28927: u32 = (v28926 as u64).wrapping_sub(v28924 as u64)
        as u32;
    let mut v28928: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v28929: u32 = v28928 as u32;
    let mut v28930: u32 = (v28929 as u64
        & 31 as u64 as u64) as u32;
    let mut v28931: u32 = (v28925 as u64 >> v28930) as u32;
    let mut v28932: u32 = ((v28931 as u64) << 1 as u64)
        as u32;
    let mut v28933: u32 = (v28932 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v28934: u32 = (v28931 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v28935: u32 = (v28934 as u64).wrapping_sub(v28933 as u64)
        as u32;
    let mut v28936: u32 = (v28935 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v28937: u32 = (v28927 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v28938: u32 = (v28937 as u64 | v28936 as u64) as u32;
    let mut v28939: u32 = ((v28938 as u64) << 1 as u64)
        as u32;
    let mut v28940: u32 = (v28939 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v28941: u32 = (v28938 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v28942: u32 = (v28941 as u64).wrapping_sub(v28940 as u64)
        as u32;
    let mut v28943: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v28944: u64 = v28943 ^ (*s).v14059;
    let mut v28945: u32 = v28944 as u32;
    let mut v28946: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v28947: u64 = v28901.wrapping_add(v28946);
    let mut v28948: u64 = profile_read((*s).ctx, v28947, 1 as u64);
    let mut v28949: u32 = (v28942 as u64 ^ v28945 as u64) as u32;
    let mut v28950: u32 = (v28949 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v28951: u64 = v28950 as u64;
    let mut v28952: u64 = v28948 << 2 as u64;
    let mut v28953: u64 = v28952 & 1020 as u64 as u64;
    let mut v28954: u64 = v28953.wrapping_add(v28946);
    profile_write((*s).ctx, v28954, 4 as u64, v28951);
    let mut v28956: u64 = (*s)
        .v14058
        .wrapping_add(668 as u64 as u64);
    let mut v28957: u64 = profile_read((*s).ctx, v28956, 4 as u64);
    let mut v28958: u64 = v28957 ^ (*s).v14157;
    let mut v28959: u32 = v28958 as u32;
    let mut v28960: u32 = (v28959 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v28961: u64 = v28960 as u64;
    let mut v28962: u64 = v28822
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v28962);
    let mut v28964: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v28965: u32 = (v28828 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v28966: u64 = v28901.wrapping_add(v28964);
    profile_write((*s).ctx, v28966, 4 as u64, v28961);
    let mut v28968: u64 = v28965 as i32 as u64;
    let mut v28969: u64 = v28968 << 2 as u64;
    let mut v28970: u64 = v28969.wrapping_add((*s).v61);
    let mut v28971: u64 = profile_read((*s).ctx, v28970, 4 as u64);
    let mut v28972: u64 = v28971
        & 4294967295 as u64 as u64;
    let mut v28973: u8 = ((v28972 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v28973 != 0 {
        return 118 as u32
    } else {
        (*s).v68 = 189186 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_118(mut s: *mut forward_state) -> u32 {
    let mut v28975: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v28976: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v28977: u32 = v28976 as u32;
    let mut v28978: u32 = v28975 as u32;
    let mut v28979: u32 = (v28978 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v28980: u64 = v28979 as i32 as u64;
    let mut v28981: u32 = (v28977 as u64 >> 1 as u64)
        as u32;
    let mut v28982: u32 = (v28981 as u64
        & 49 as u64 as u64) as u32;
    let mut v28983: u32 = (v28982 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v28984: u32 = ((v28983 as u64) << 1 as u64)
        as u32;
    let mut v28985: u32 = (v28984 as u64
        & 96 as u64 as u64) as u32;
    let mut v28986: u32 = (v28983 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v28987: u32 = (v28986 as u64).wrapping_sub(v28985 as u64)
        as u32;
    let mut v28988: u32 = (v28987 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v28989: u32 = ((v28988 as u64) << 1 as u64)
        as u32;
    let mut v28990: u32 = (v28989 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v28991: u32 = (v28988 as u64).wrapping_sub(v28990 as u64)
        as u32;
    let mut v28992: u32 = (v28991 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v28993: u32 = (v28992 as u64
        ^ 428247055 as u64 as u64) as u32;
    let mut v28994: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v28995: u32 = v28994 as u32;
    let mut v28996: u32 = (v28993 as u64 & v28995 as u64) as u32;
    let mut v28997: u32 = ((v28996 as u64) << 1 as u64)
        as u32;
    let mut v28998: u32 = (v28997 as u64
        & 206 as u64 as u64) as u32;
    let mut v28999: u32 = (v28996 as u64).wrapping_sub(v28998 as u64)
        as u32;
    let mut v29000: u8 = v28999 as u8;
    let mut v29001: u8 = (v29000 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v29002: u8 = (v29001 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v29003: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v29004: u8 = v29003 as u8;
    let mut v29005: u8 = (v29004 as u64
        & 31 as u64 as u64) as u8;
    let mut v29006: u8 = (v29002 as u64 >> v29005 as i32)
        as u8;
    let mut v29007: u64 = v28980 << 3 as u64;
    let mut v29008: u64 = v29007.wrapping_add((*s).v84);
    let mut v29009: u64 = profile_read((*s).ctx, v29008, 8 as u64);
    let mut v29010: u8 = ((v29006 as u64) << 1 as u64)
        as u8;
    let mut v29011: u8 = v28992 as u8;
    let mut v29012: u8 = (v29011 as u64
        ^ 15 as u64 as u64) as u8;
    let mut v29013: u8 = (v29010 as u64
        & 20 as u64 as u64) as u8;
    let mut v29014: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v29015: u8 = v29014 as u8;
    let mut v29016: u8 = (v29015 as u64
        & 31 as u64 as u64) as u8;
    let mut v29017: u8 = ((v29012 as u64) << v29016 as i32)
        as u8;
    let mut v29018: u8 = ((v29017 as u64) << 1 as u64)
        as u8;
    let mut v29019: u8 = (v29018 as u64
        & 100 as u64 as u64) as u8;
    let mut v29020: u64 = v29009
        .wrapping_add(18446744072017982526 as u64 as u64);
    let mut v29021: u64 = profile_read((*s).ctx, v29020, 4 as u64);
    let mut v29022: u32 = v29021 as u32;
    let mut v29023: u32 = (v29022 as u64
        ^ 2885863633 as u64 as u64) as u32;
    let mut v29024: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v29025: u32 = v29024 as u32;
    let mut v29026: u32 = (v29023 as u64 & v29025 as u64) as u32;
    let mut v29027: u32 = ((v29026 as u64) << 1 as u64)
        as u32;
    let mut v29028: u32 = (v29027 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v29029: u32 = (v29026 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v29030: u32 = (v29029 as u64).wrapping_sub(v29028 as u64)
        as u32;
    let mut v29031: u8 = (v29006 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v29032: u8 = (v29031 as u64).wrapping_sub(v29013 as u64)
        as u8;
    let mut v29033: u8 = (v29017 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v29034: u8 = (v29033 as u64).wrapping_sub(v29019 as u64)
        as u8;
    let mut v29035: u32 = (v29030 as u64 >> 1 as u64)
        as u32;
    let mut v29036: u8 = (v29034 as u64 ^ v29032 as u64) as u8;
    let mut v29037: u8 = (v29036 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v29038: u8 = (v29037 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v29039: u32 = v29038 as u32;
    let mut v29040: u64 = v29038 as u64;
    let mut v29041: u32 = (v29039 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v29042: u32 = ((v29039 as u64) << 1 as u64)
        as u32;
    let mut v29043: u32 = (v29042 as u64
        & 500 as u64 as u64) as u32;
    let mut v29044: u32 = (v29041 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v29045: u32 = (v29044 as u64).wrapping_add(v29043 as u64)
        as u32;
    let mut v29046: u64 = v29045 as u64;
    let mut v29047: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29048: u32 = (v29035 as u64 ^ v29022 as u64) as u32;
    let mut v29049: u32 = (v29048 as u64
        ^ 2724497081 as u64 as u64) as u32;
    let mut v29050: u64 = v29040 << 2 as u64;
    let mut v29051: u64 = v29050.wrapping_add(v29047);
    profile_write((*s).ctx, v29051, 4 as u64, v29046);
    let mut v29053: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v29054: u32 = v29053 as u32;
    let mut v29055: u32 = (v29049 as u64 & v29054 as u64) as u32;
    let mut v29056: u32 = ((v29055 as u64) << 1 as u64)
        as u32;
    let mut v29057: u32 = (v29056 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v29058: u32 = (v29055 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v29059: u32 = (v29058 as u64).wrapping_sub(v29057 as u64)
        as u32;
    let mut v29060: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v29061: u32 = v29060 as u32;
    let mut v29062: u32 = (v29049 as u64 & v29061 as u64) as u32;
    let mut v29063: u32 = ((v29062 as u64) << 1 as u64)
        as u32;
    let mut v29064: u32 = (v29063 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v29065: u32 = (v29062 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v29066: u32 = (v29065 as u64).wrapping_sub(v29064 as u64)
        as u32;
    let mut v29067: u32 = (v29059 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v29068: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v29069: u32 = v29068 as u32;
    let mut v29070: u32 = (v29069 as u64
        & 31 as u64 as u64) as u32;
    let mut v29071: u32 = ((v29067 as u64) << v29070) as u32;
    let mut v29072: u32 = ((v29071 as u64) << 1 as u64)
        as u32;
    let mut v29073: u32 = (v29072 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v29074: u32 = (v29066 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v29075: u32 = (v29071 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v29076: u32 = (v29075 as u64).wrapping_sub(v29073 as u64)
        as u32;
    let mut v29077: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v29078: u32 = v29077 as u32;
    let mut v29079: u32 = (v29078 as u64
        & 31 as u64 as u64) as u32;
    let mut v29080: u32 = (v29074 as u64 >> v29079) as u32;
    let mut v29081: u32 = ((v29080 as u64) << 1 as u64)
        as u32;
    let mut v29082: u32 = (v29081 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v29083: u32 = (v29080 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v29084: u32 = (v29083 as u64).wrapping_sub(v29082 as u64)
        as u32;
    let mut v29085: u32 = (v29084 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v29086: u32 = (v29076 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v29087: u32 = (v29086 as u64 | v29085 as u64) as u32;
    let mut v29088: u32 = ((v29087 as u64) << 1 as u64)
        as u32;
    let mut v29089: u32 = (v29088 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v29090: u32 = (v29087 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v29091: u32 = (v29090 as u64).wrapping_sub(v29089 as u64)
        as u32;
    let mut v29092: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v29093: u64 = v29092 ^ (*s).v14059;
    let mut v29094: u32 = v29093 as u32;
    let mut v29095: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29096: u64 = v29050.wrapping_add(v29095);
    let mut v29097: u64 = profile_read((*s).ctx, v29096, 1 as u64);
    let mut v29098: u32 = (v29091 as u64 ^ v29094 as u64) as u32;
    let mut v29099: u32 = (v29098 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v29100: u64 = v29099 as u64;
    let mut v29101: u64 = v29097 << 2 as u64;
    let mut v29102: u64 = v29101 & 1020 as u64 as u64;
    let mut v29103: u64 = v29102.wrapping_add(v29095);
    profile_write((*s).ctx, v29103, 4 as u64, v29100);
    let mut v29105: u64 = (*s)
        .v14058
        .wrapping_add(656 as u64 as u64);
    let mut v29106: u64 = profile_read((*s).ctx, v29105, 4 as u64);
    let mut v29107: u64 = v29106 ^ (*s).v14157;
    let mut v29108: u32 = v29107 as u32;
    let mut v29109: u32 = (v29108 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v29110: u64 = v29109 as u64;
    let mut v29111: u64 = v28975
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v29111);
    let mut v29113: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v29114: u32 = (v28978 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v29115: u64 = v29050.wrapping_add(v29113);
    profile_write((*s).ctx, v29115, 4 as u64, v29110);
    let mut v29117: u64 = v29114 as i32 as u64;
    let mut v29118: u64 = v29117 << 2 as u64;
    let mut v29119: u64 = v29118.wrapping_add((*s).v61);
    let mut v29120: u64 = profile_read((*s).ctx, v29119, 4 as u64);
    let mut v29121: u64 = v29120
        & 4294967295 as u64 as u64;
    let mut v29122: u8 = ((v29121 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v29122 != 0 {
        return 119 as u32
    } else {
        (*s).v68 = 189338 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_119(mut s: *mut forward_state) -> u32 {
    let mut v29124: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v29125: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v29126: u32 = v29125 as u32;
    let mut v29127: u32 = (v29126 as u64
        & 99 as u64 as u64) as u32;
    let mut v29128: u32 = ((v29126 as u64) << 1 as u64)
        as u32;
    let mut v29129: u32 = (v29128 as u64
        & 2 as u64 as u64) as u32;
    let mut v29130: u32 = v29124 as u32;
    let mut v29131: u32 = (v29130 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v29132: u32 = (v29127 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v29133: u32 = (v29132 as u64).wrapping_sub(v29129 as u64)
        as u32;
    let mut v29134: u64 = v29131 as i32 as u64;
    let mut v29135: u32 = (v29133 as u64 >> 1 as u64)
        as u32;
    let mut v29136: u32 = (v29135 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v29137: u32 = ((v29136 as u64) << 1 as u64)
        as u32;
    let mut v29138: u32 = (v29137 as u64
        & 96 as u64 as u64) as u32;
    let mut v29139: u32 = (v29136 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v29140: u32 = (v29139 as u64).wrapping_sub(v29138 as u64)
        as u32;
    let mut v29141: u32 = (v29140 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v29142: u32 = ((v29141 as u64) << 1 as u64)
        as u32;
    let mut v29143: u32 = (v29142 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v29144: u32 = (v29141 as u64).wrapping_sub(v29143 as u64)
        as u32;
    let mut v29145: u32 = (v29144 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v29146: u32 = (v29145 as u64
        ^ 428247054 as u64 as u64) as u32;
    let mut v29147: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v29148: u32 = v29147 as u32;
    let mut v29149: u32 = (v29146 as u64 & v29148 as u64) as u32;
    let mut v29150: u32 = ((v29149 as u64) << 1 as u64)
        as u32;
    let mut v29151: u32 = (v29150 as u64
        & 206 as u64 as u64) as u32;
    let mut v29152: u32 = (v29149 as u64).wrapping_sub(v29151 as u64)
        as u32;
    let mut v29153: u8 = v29152 as u8;
    let mut v29154: u8 = (v29153 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v29155: u8 = (v29154 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v29156: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v29157: u8 = v29156 as u8;
    let mut v29158: u8 = (v29157 as u64
        & 31 as u64 as u64) as u8;
    let mut v29159: u8 = (v29155 as u64 >> v29158 as i32)
        as u8;
    let mut v29160: u64 = v29134 << 3 as u64;
    let mut v29161: u64 = v29160.wrapping_add((*s).v84);
    let mut v29162: u64 = profile_read((*s).ctx, v29161, 8 as u64);
    let mut v29163: u8 = ((v29159 as u64) << 1 as u64)
        as u8;
    let mut v29164: u8 = v29145 as u8;
    let mut v29165: u8 = (v29164 as u64
        ^ 14 as u64 as u64) as u8;
    let mut v29166: u8 = (v29163 as u64
        & 20 as u64 as u64) as u8;
    let mut v29167: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v29168: u8 = v29167 as u8;
    let mut v29169: u8 = (v29168 as u64
        & 31 as u64 as u64) as u8;
    let mut v29170: u8 = ((v29165 as u64) << v29169 as i32)
        as u8;
    let mut v29171: u8 = ((v29170 as u64) << 1 as u64)
        as u8;
    let mut v29172: u8 = (v29171 as u64
        & 100 as u64 as u64) as u8;
    let mut v29173: u64 = v29162
        .wrapping_add(18446744072017982522 as u64 as u64);
    let mut v29174: u64 = profile_read((*s).ctx, v29173, 4 as u64);
    let mut v29175: u32 = v29174 as u32;
    let mut v29176: u32 = (v29175 as u64
        ^ 2885863632 as u64 as u64) as u32;
    let mut v29177: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v29178: u32 = v29177 as u32;
    let mut v29179: u32 = (v29176 as u64 & v29178 as u64) as u32;
    let mut v29180: u32 = ((v29179 as u64) << 1 as u64)
        as u32;
    let mut v29181: u32 = (v29180 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v29182: u32 = (v29179 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v29183: u32 = (v29182 as u64).wrapping_sub(v29181 as u64)
        as u32;
    let mut v29184: u8 = (v29159 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v29185: u8 = (v29184 as u64).wrapping_sub(v29166 as u64)
        as u8;
    let mut v29186: u8 = (v29170 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v29187: u8 = (v29186 as u64).wrapping_sub(v29172 as u64)
        as u8;
    let mut v29188: u32 = (v29183 as u64 >> 1 as u64)
        as u32;
    let mut v29189: u8 = (v29187 as u64 ^ v29185 as u64) as u8;
    let mut v29190: u8 = (v29189 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v29191: u8 = (v29190 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v29192: u32 = v29191 as u32;
    let mut v29193: u64 = v29191 as u64;
    let mut v29194: u32 = (v29192 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v29195: u32 = ((v29192 as u64) << 1 as u64)
        as u32;
    let mut v29196: u32 = (v29195 as u64
        & 500 as u64 as u64) as u32;
    let mut v29197: u32 = (v29194 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v29198: u32 = (v29197 as u64).wrapping_add(v29196 as u64)
        as u32;
    let mut v29199: u64 = v29198 as u64;
    let mut v29200: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29201: u32 = (v29188 as u64 ^ v29175 as u64) as u32;
    let mut v29202: u32 = (v29201 as u64
        ^ 2724497080 as u64 as u64) as u32;
    let mut v29203: u64 = v29193 << 2 as u64;
    let mut v29204: u64 = v29203.wrapping_add(v29200);
    profile_write((*s).ctx, v29204, 4 as u64, v29199);
    let mut v29206: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v29207: u32 = v29206 as u32;
    let mut v29208: u32 = (v29202 as u64 & v29207 as u64) as u32;
    let mut v29209: u32 = ((v29208 as u64) << 1 as u64)
        as u32;
    let mut v29210: u32 = (v29209 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v29211: u32 = (v29208 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v29212: u32 = (v29211 as u64).wrapping_sub(v29210 as u64)
        as u32;
    let mut v29213: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v29214: u32 = v29213 as u32;
    let mut v29215: u32 = (v29202 as u64 & v29214 as u64) as u32;
    let mut v29216: u32 = ((v29215 as u64) << 1 as u64)
        as u32;
    let mut v29217: u32 = (v29216 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v29218: u32 = (v29215 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v29219: u32 = (v29218 as u64).wrapping_sub(v29217 as u64)
        as u32;
    let mut v29220: u32 = (v29212 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v29221: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v29222: u32 = v29221 as u32;
    let mut v29223: u32 = (v29222 as u64
        & 31 as u64 as u64) as u32;
    let mut v29224: u32 = ((v29220 as u64) << v29223) as u32;
    let mut v29225: u32 = ((v29224 as u64) << 1 as u64)
        as u32;
    let mut v29226: u32 = (v29225 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v29227: u32 = (v29219 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v29228: u32 = (v29224 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v29229: u32 = (v29228 as u64).wrapping_sub(v29226 as u64)
        as u32;
    let mut v29230: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v29231: u32 = v29230 as u32;
    let mut v29232: u32 = (v29231 as u64
        & 31 as u64 as u64) as u32;
    let mut v29233: u32 = (v29227 as u64 >> v29232) as u32;
    let mut v29234: u32 = ((v29233 as u64) << 1 as u64)
        as u32;
    let mut v29235: u32 = (v29234 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v29236: u32 = (v29233 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v29237: u32 = (v29236 as u64).wrapping_sub(v29235 as u64)
        as u32;
    let mut v29238: u32 = (v29237 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v29239: u32 = (v29229 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v29240: u32 = (v29239 as u64 | v29238 as u64) as u32;
    let mut v29241: u32 = ((v29240 as u64) << 1 as u64)
        as u32;
    let mut v29242: u32 = (v29241 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v29243: u32 = (v29240 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v29244: u32 = (v29243 as u64).wrapping_sub(v29242 as u64)
        as u32;
    let mut v29245: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v29246: u64 = v29245 ^ (*s).v14059;
    let mut v29247: u32 = v29246 as u32;
    let mut v29248: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29249: u64 = v29203.wrapping_add(v29248);
    let mut v29250: u64 = profile_read((*s).ctx, v29249, 1 as u64);
    let mut v29251: u32 = (v29244 as u64 ^ v29247 as u64) as u32;
    let mut v29252: u32 = (v29251 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v29253: u64 = v29252 as u64;
    let mut v29254: u64 = v29250 << 2 as u64;
    let mut v29255: u64 = v29254 & 1020 as u64 as u64;
    let mut v29256: u64 = v29255.wrapping_add(v29248);
    profile_write((*s).ctx, v29256, 4 as u64, v29253);
    let mut v29258: u64 = (*s)
        .v14058
        .wrapping_add(660 as u64 as u64);
    let mut v29259: u64 = profile_read((*s).ctx, v29258, 4 as u64);
    let mut v29260: u64 = v29259 ^ (*s).v14157;
    let mut v29261: u32 = v29260 as u32;
    let mut v29262: u32 = (v29261 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v29263: u64 = v29262 as u64;
    let mut v29264: u64 = v29124
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v29264);
    let mut v29266: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v29267: u32 = (v29130 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v29268: u64 = v29203.wrapping_add(v29266);
    profile_write((*s).ctx, v29268, 4 as u64, v29263);
    let mut v29270: u64 = v29267 as i32 as u64;
    let mut v29271: u64 = v29270 << 2 as u64;
    let mut v29272: u64 = v29271.wrapping_add((*s).v61);
    let mut v29273: u64 = profile_read((*s).ctx, v29272, 4 as u64);
    let mut v29274: u64 = v29273
        & 4294967295 as u64 as u64;
    let mut v29275: u8 = ((v29274 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v29275 != 0 {
        return 120 as u32
    } else {
        (*s).v68 = 189490 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_120(mut s: *mut forward_state) -> u32 {
    let mut v29277: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v29278: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v29279: u32 = v29278 as u32;
    let mut v29280: u32 = (v29279 as u64
        & 100 as u64 as u64) as u32;
    let mut v29281: u32 = ((v29279 as u64) << 1 as u64)
        as u32;
    let mut v29282: u32 = (v29281 as u64
        & 8 as u64 as u64) as u32;
    let mut v29283: u32 = v29277 as u32;
    let mut v29284: u32 = (v29283 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v29285: u32 = (v29280 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v29286: u32 = (v29285 as u64).wrapping_sub(v29282 as u64)
        as u32;
    let mut v29287: u64 = v29284 as i32 as u64;
    let mut v29288: u32 = (v29286 as u64 >> 1 as u64)
        as u32;
    let mut v29289: u32 = (v29288 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v29290: u32 = ((v29289 as u64) << 1 as u64)
        as u32;
    let mut v29291: u32 = (v29290 as u64
        & 96 as u64 as u64) as u32;
    let mut v29292: u32 = (v29289 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v29293: u32 = (v29292 as u64).wrapping_sub(v29291 as u64)
        as u32;
    let mut v29294: u32 = (v29293 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v29295: u32 = ((v29294 as u64) << 1 as u64)
        as u32;
    let mut v29296: u32 = (v29295 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v29297: u32 = (v29294 as u64).wrapping_sub(v29296 as u64)
        as u32;
    let mut v29298: u32 = (v29297 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v29299: u32 = (v29298 as u64
        ^ 428247049 as u64 as u64) as u32;
    let mut v29300: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v29301: u32 = v29300 as u32;
    let mut v29302: u32 = (v29299 as u64 & v29301 as u64) as u32;
    let mut v29303: u32 = ((v29302 as u64) << 1 as u64)
        as u32;
    let mut v29304: u32 = (v29303 as u64
        & 206 as u64 as u64) as u32;
    let mut v29305: u32 = (v29302 as u64).wrapping_sub(v29304 as u64)
        as u32;
    let mut v29306: u8 = v29305 as u8;
    let mut v29307: u8 = (v29306 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v29308: u8 = (v29307 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v29309: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v29310: u8 = v29309 as u8;
    let mut v29311: u8 = (v29310 as u64
        & 31 as u64 as u64) as u8;
    let mut v29312: u8 = (v29308 as u64 >> v29311 as i32)
        as u8;
    let mut v29313: u64 = v29287 << 3 as u64;
    let mut v29314: u64 = v29313.wrapping_add((*s).v84);
    let mut v29315: u64 = profile_read((*s).ctx, v29314, 8 as u64);
    let mut v29316: u8 = ((v29312 as u64) << 1 as u64)
        as u8;
    let mut v29317: u8 = v29298 as u8;
    let mut v29318: u8 = (v29317 as u64
        ^ 9 as u64 as u64) as u8;
    let mut v29319: u8 = (v29316 as u64
        & 20 as u64 as u64) as u8;
    let mut v29320: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v29321: u8 = v29320 as u8;
    let mut v29322: u8 = (v29321 as u64
        & 31 as u64 as u64) as u8;
    let mut v29323: u8 = ((v29318 as u64) << v29322 as i32)
        as u8;
    let mut v29324: u8 = ((v29323 as u64) << 1 as u64)
        as u8;
    let mut v29325: u8 = (v29324 as u64
        & 100 as u64 as u64) as u8;
    let mut v29326: u64 = v29315
        .wrapping_add(18446744072017982518 as u64 as u64);
    let mut v29327: u64 = profile_read((*s).ctx, v29326, 4 as u64);
    let mut v29328: u32 = v29327 as u32;
    let mut v29329: u32 = (v29328 as u64
        ^ 2885863639 as u64 as u64) as u32;
    let mut v29330: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v29331: u32 = v29330 as u32;
    let mut v29332: u32 = (v29329 as u64 & v29331 as u64) as u32;
    let mut v29333: u32 = ((v29332 as u64) << 1 as u64)
        as u32;
    let mut v29334: u32 = (v29333 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v29335: u32 = (v29332 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v29336: u32 = (v29335 as u64).wrapping_sub(v29334 as u64)
        as u32;
    let mut v29337: u8 = (v29312 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v29338: u8 = (v29337 as u64).wrapping_sub(v29319 as u64)
        as u8;
    let mut v29339: u8 = (v29323 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v29340: u8 = (v29339 as u64).wrapping_sub(v29325 as u64)
        as u8;
    let mut v29341: u32 = (v29336 as u64 >> 1 as u64)
        as u32;
    let mut v29342: u8 = (v29340 as u64 ^ v29338 as u64) as u8;
    let mut v29343: u8 = (v29342 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v29344: u8 = (v29343 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v29345: u32 = v29344 as u32;
    let mut v29346: u64 = v29344 as u64;
    let mut v29347: u32 = (v29345 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v29348: u32 = ((v29345 as u64) << 1 as u64)
        as u32;
    let mut v29349: u32 = (v29348 as u64
        & 500 as u64 as u64) as u32;
    let mut v29350: u32 = (v29347 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v29351: u32 = (v29350 as u64).wrapping_add(v29349 as u64)
        as u32;
    let mut v29352: u64 = v29351 as u64;
    let mut v29353: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29354: u32 = (v29341 as u64 ^ v29328 as u64) as u32;
    let mut v29355: u32 = (v29354 as u64
        ^ 2724497087 as u64 as u64) as u32;
    let mut v29356: u64 = v29346 << 2 as u64;
    let mut v29357: u64 = v29356.wrapping_add(v29353);
    profile_write((*s).ctx, v29357, 4 as u64, v29352);
    let mut v29359: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v29360: u32 = v29359 as u32;
    let mut v29361: u32 = (v29355 as u64 & v29360 as u64) as u32;
    let mut v29362: u32 = ((v29361 as u64) << 1 as u64)
        as u32;
    let mut v29363: u32 = (v29362 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v29364: u32 = (v29361 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v29365: u32 = (v29364 as u64).wrapping_sub(v29363 as u64)
        as u32;
    let mut v29366: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v29367: u32 = v29366 as u32;
    let mut v29368: u32 = (v29355 as u64 & v29367 as u64) as u32;
    let mut v29369: u32 = ((v29368 as u64) << 1 as u64)
        as u32;
    let mut v29370: u32 = (v29369 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v29371: u32 = (v29368 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v29372: u32 = (v29371 as u64).wrapping_sub(v29370 as u64)
        as u32;
    let mut v29373: u32 = (v29365 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v29374: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v29375: u32 = v29374 as u32;
    let mut v29376: u32 = (v29375 as u64
        & 31 as u64 as u64) as u32;
    let mut v29377: u32 = ((v29373 as u64) << v29376) as u32;
    let mut v29378: u32 = ((v29377 as u64) << 1 as u64)
        as u32;
    let mut v29379: u32 = (v29378 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v29380: u32 = (v29372 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v29381: u32 = (v29377 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v29382: u32 = (v29381 as u64).wrapping_sub(v29379 as u64)
        as u32;
    let mut v29383: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v29384: u32 = v29383 as u32;
    let mut v29385: u32 = (v29384 as u64
        & 31 as u64 as u64) as u32;
    let mut v29386: u32 = (v29380 as u64 >> v29385) as u32;
    let mut v29387: u32 = ((v29386 as u64) << 1 as u64)
        as u32;
    let mut v29388: u32 = (v29387 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v29389: u32 = (v29386 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v29390: u32 = (v29389 as u64).wrapping_sub(v29388 as u64)
        as u32;
    let mut v29391: u32 = (v29390 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v29392: u32 = (v29382 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v29393: u32 = (v29392 as u64 | v29391 as u64) as u32;
    let mut v29394: u32 = ((v29393 as u64) << 1 as u64)
        as u32;
    let mut v29395: u32 = (v29394 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v29396: u32 = (v29393 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v29397: u32 = (v29396 as u64).wrapping_sub(v29395 as u64)
        as u32;
    let mut v29398: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v29399: u64 = v29398 ^ (*s).v14059;
    let mut v29400: u32 = v29399 as u32;
    let mut v29401: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29402: u64 = v29356.wrapping_add(v29401);
    let mut v29403: u64 = profile_read((*s).ctx, v29402, 1 as u64);
    let mut v29404: u32 = (v29397 as u64 ^ v29400 as u64) as u32;
    let mut v29405: u32 = (v29404 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v29406: u64 = v29405 as u64;
    let mut v29407: u64 = v29403 << 2 as u64;
    let mut v29408: u64 = v29407 & 1020 as u64 as u64;
    let mut v29409: u64 = v29408.wrapping_add(v29401);
    profile_write((*s).ctx, v29409, 4 as u64, v29406);
    let mut v29411: u64 = (*s)
        .v14058
        .wrapping_add(648 as u64 as u64);
    let mut v29412: u64 = profile_read((*s).ctx, v29411, 4 as u64);
    let mut v29413: u64 = v29412 ^ (*s).v14157;
    let mut v29414: u32 = v29413 as u32;
    let mut v29415: u32 = (v29414 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v29416: u64 = v29415 as u64;
    let mut v29417: u64 = v29277
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v29417);
    let mut v29419: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v29420: u32 = (v29283 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v29421: u64 = v29356.wrapping_add(v29419);
    profile_write((*s).ctx, v29421, 4 as u64, v29416);
    let mut v29423: u64 = v29420 as i32 as u64;
    let mut v29424: u64 = v29423 << 2 as u64;
    let mut v29425: u64 = v29424.wrapping_add((*s).v61);
    let mut v29426: u64 = profile_read((*s).ctx, v29425, 4 as u64);
    let mut v29427: u64 = v29426
        & 4294967295 as u64 as u64;
    let mut v29428: u8 = ((v29427 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v29428 != 0 {
        return 121 as u32
    } else {
        (*s).v68 = 189642 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_121(mut s: *mut forward_state) -> u32 {
    let mut v29430: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v29431: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v29432: u32 = v29431 as u32;
    let mut v29433: u32 = (v29432 as u64
        & 101 as u64 as u64) as u32;
    let mut v29434: u32 = ((v29432 as u64) << 1 as u64)
        as u32;
    let mut v29435: u32 = (v29434 as u64
        & 10 as u64 as u64) as u32;
    let mut v29436: u32 = v29430 as u32;
    let mut v29437: u32 = (v29436 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v29438: u32 = (v29433 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v29439: u32 = (v29438 as u64).wrapping_sub(v29435 as u64)
        as u32;
    let mut v29440: u64 = v29437 as i32 as u64;
    let mut v29441: u32 = (v29439 as u64 >> 1 as u64)
        as u32;
    let mut v29442: u32 = (v29441 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v29443: u32 = ((v29442 as u64) << 1 as u64)
        as u32;
    let mut v29444: u32 = (v29443 as u64
        & 96 as u64 as u64) as u32;
    let mut v29445: u32 = (v29442 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v29446: u32 = (v29445 as u64).wrapping_sub(v29444 as u64)
        as u32;
    let mut v29447: u32 = (v29446 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v29448: u32 = ((v29447 as u64) << 1 as u64)
        as u32;
    let mut v29449: u32 = (v29448 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v29450: u32 = (v29447 as u64).wrapping_sub(v29449 as u64)
        as u32;
    let mut v29451: u32 = (v29450 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v29452: u32 = (v29451 as u64
        ^ 428247048 as u64 as u64) as u32;
    let mut v29453: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v29454: u32 = v29453 as u32;
    let mut v29455: u32 = (v29452 as u64 & v29454 as u64) as u32;
    let mut v29456: u32 = ((v29455 as u64) << 1 as u64)
        as u32;
    let mut v29457: u32 = (v29456 as u64
        & 206 as u64 as u64) as u32;
    let mut v29458: u32 = (v29455 as u64).wrapping_sub(v29457 as u64)
        as u32;
    let mut v29459: u8 = v29458 as u8;
    let mut v29460: u8 = (v29459 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v29461: u8 = (v29460 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v29462: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v29463: u8 = v29462 as u8;
    let mut v29464: u8 = (v29463 as u64
        & 31 as u64 as u64) as u8;
    let mut v29465: u8 = (v29461 as u64 >> v29464 as i32)
        as u8;
    let mut v29466: u64 = v29440 << 3 as u64;
    let mut v29467: u64 = v29466.wrapping_add((*s).v84);
    let mut v29468: u64 = profile_read((*s).ctx, v29467, 8 as u64);
    let mut v29469: u8 = ((v29465 as u64) << 1 as u64)
        as u8;
    let mut v29470: u8 = v29451 as u8;
    let mut v29471: u8 = (v29470 as u64
        ^ 8 as u64 as u64) as u8;
    let mut v29472: u8 = (v29469 as u64
        & 20 as u64 as u64) as u8;
    let mut v29473: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v29474: u8 = v29473 as u8;
    let mut v29475: u8 = (v29474 as u64
        & 31 as u64 as u64) as u8;
    let mut v29476: u8 = ((v29471 as u64) << v29475 as i32)
        as u8;
    let mut v29477: u8 = ((v29476 as u64) << 1 as u64)
        as u8;
    let mut v29478: u8 = (v29477 as u64
        & 100 as u64 as u64) as u8;
    let mut v29479: u64 = v29468
        .wrapping_add(18446744072017982514 as u64 as u64);
    let mut v29480: u64 = profile_read((*s).ctx, v29479, 4 as u64);
    let mut v29481: u32 = v29480 as u32;
    let mut v29482: u32 = (v29481 as u64
        ^ 2885863638 as u64 as u64) as u32;
    let mut v29483: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v29484: u32 = v29483 as u32;
    let mut v29485: u32 = (v29482 as u64 & v29484 as u64) as u32;
    let mut v29486: u32 = ((v29485 as u64) << 1 as u64)
        as u32;
    let mut v29487: u32 = (v29486 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v29488: u32 = (v29485 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v29489: u32 = (v29488 as u64).wrapping_sub(v29487 as u64)
        as u32;
    let mut v29490: u8 = (v29465 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v29491: u8 = (v29490 as u64).wrapping_sub(v29472 as u64)
        as u8;
    let mut v29492: u8 = (v29476 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v29493: u8 = (v29492 as u64).wrapping_sub(v29478 as u64)
        as u8;
    let mut v29494: u32 = (v29489 as u64 >> 1 as u64)
        as u32;
    let mut v29495: u8 = (v29493 as u64 ^ v29491 as u64) as u8;
    let mut v29496: u8 = (v29495 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v29497: u8 = (v29496 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v29498: u32 = v29497 as u32;
    let mut v29499: u64 = v29497 as u64;
    let mut v29500: u32 = (v29498 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v29501: u32 = ((v29498 as u64) << 1 as u64)
        as u32;
    let mut v29502: u32 = (v29501 as u64
        & 500 as u64 as u64) as u32;
    let mut v29503: u32 = (v29500 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v29504: u32 = (v29503 as u64).wrapping_add(v29502 as u64)
        as u32;
    let mut v29505: u64 = v29504 as u64;
    let mut v29506: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29507: u32 = (v29494 as u64 ^ v29481 as u64) as u32;
    let mut v29508: u32 = (v29507 as u64
        ^ 2724497086 as u64 as u64) as u32;
    let mut v29509: u64 = v29499 << 2 as u64;
    let mut v29510: u64 = v29509.wrapping_add(v29506);
    profile_write((*s).ctx, v29510, 4 as u64, v29505);
    let mut v29512: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v29513: u32 = v29512 as u32;
    let mut v29514: u32 = (v29508 as u64 & v29513 as u64) as u32;
    let mut v29515: u32 = ((v29514 as u64) << 1 as u64)
        as u32;
    let mut v29516: u32 = (v29515 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v29517: u32 = (v29514 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v29518: u32 = (v29517 as u64).wrapping_sub(v29516 as u64)
        as u32;
    let mut v29519: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v29520: u32 = v29519 as u32;
    let mut v29521: u32 = (v29508 as u64 & v29520 as u64) as u32;
    let mut v29522: u32 = ((v29521 as u64) << 1 as u64)
        as u32;
    let mut v29523: u32 = (v29522 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v29524: u32 = (v29521 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v29525: u32 = (v29524 as u64).wrapping_sub(v29523 as u64)
        as u32;
    let mut v29526: u32 = (v29518 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v29527: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v29528: u32 = v29527 as u32;
    let mut v29529: u32 = (v29528 as u64
        & 31 as u64 as u64) as u32;
    let mut v29530: u32 = ((v29526 as u64) << v29529) as u32;
    let mut v29531: u32 = ((v29530 as u64) << 1 as u64)
        as u32;
    let mut v29532: u32 = (v29531 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v29533: u32 = (v29525 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v29534: u32 = (v29530 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v29535: u32 = (v29534 as u64).wrapping_sub(v29532 as u64)
        as u32;
    let mut v29536: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v29537: u32 = v29536 as u32;
    let mut v29538: u32 = (v29537 as u64
        & 31 as u64 as u64) as u32;
    let mut v29539: u32 = (v29533 as u64 >> v29538) as u32;
    let mut v29540: u32 = ((v29539 as u64) << 1 as u64)
        as u32;
    let mut v29541: u32 = (v29540 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v29542: u32 = (v29539 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v29543: u32 = (v29542 as u64).wrapping_sub(v29541 as u64)
        as u32;
    let mut v29544: u32 = (v29543 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v29545: u32 = (v29535 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v29546: u32 = (v29545 as u64 | v29544 as u64) as u32;
    let mut v29547: u32 = ((v29546 as u64) << 1 as u64)
        as u32;
    let mut v29548: u32 = (v29547 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v29549: u32 = (v29546 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v29550: u32 = (v29549 as u64).wrapping_sub(v29548 as u64)
        as u32;
    let mut v29551: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v29552: u64 = v29551 ^ (*s).v14059;
    let mut v29553: u32 = v29552 as u32;
    let mut v29554: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29555: u64 = v29509.wrapping_add(v29554);
    let mut v29556: u64 = profile_read((*s).ctx, v29555, 1 as u64);
    let mut v29557: u32 = (v29550 as u64 ^ v29553 as u64) as u32;
    let mut v29558: u32 = (v29557 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v29559: u64 = v29558 as u64;
    let mut v29560: u64 = v29556 << 2 as u64;
    let mut v29561: u64 = v29560 & 1020 as u64 as u64;
    let mut v29562: u64 = v29561.wrapping_add(v29554);
    profile_write((*s).ctx, v29562, 4 as u64, v29559);
    let mut v29564: u64 = (*s)
        .v14058
        .wrapping_add(652 as u64 as u64);
    let mut v29565: u64 = profile_read((*s).ctx, v29564, 4 as u64);
    let mut v29566: u64 = v29565 ^ (*s).v14157;
    let mut v29567: u32 = v29566 as u32;
    let mut v29568: u32 = (v29567 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v29569: u64 = v29568 as u64;
    let mut v29570: u64 = v29430
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v29570);
    let mut v29572: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v29573: u32 = (v29436 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v29574: u64 = v29509.wrapping_add(v29572);
    profile_write((*s).ctx, v29574, 4 as u64, v29569);
    let mut v29576: u64 = v29573 as i32 as u64;
    let mut v29577: u64 = v29576 << 2 as u64;
    let mut v29578: u64 = v29577.wrapping_add((*s).v61);
    let mut v29579: u64 = profile_read((*s).ctx, v29578, 4 as u64);
    let mut v29580: u64 = v29579
        & 4294967295 as u64 as u64;
    let mut v29581: u8 = ((v29580 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v29581 != 0 {
        return 122 as u32
    } else {
        (*s).v68 = 189794 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_122(mut s: *mut forward_state) -> u32 {
    let mut v29583: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v29584: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v29585: u32 = v29584 as u32;
    let mut v29586: u32 = (v29585 as u64
        & 102 as u64 as u64) as u32;
    let mut v29587: u32 = ((v29585 as u64) << 1 as u64)
        as u32;
    let mut v29588: u32 = (v29587 as u64
        & 8 as u64 as u64) as u32;
    let mut v29589: u32 = v29583 as u32;
    let mut v29590: u32 = (v29589 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v29591: u32 = (v29586 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v29592: u32 = (v29591 as u64).wrapping_sub(v29588 as u64)
        as u32;
    let mut v29593: u64 = v29590 as i32 as u64;
    let mut v29594: u32 = (v29592 as u64 >> 1 as u64)
        as u32;
    let mut v29595: u32 = (v29594 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v29596: u32 = ((v29595 as u64) << 1 as u64)
        as u32;
    let mut v29597: u32 = (v29596 as u64
        & 96 as u64 as u64) as u32;
    let mut v29598: u32 = (v29595 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v29599: u32 = (v29598 as u64).wrapping_sub(v29597 as u64)
        as u32;
    let mut v29600: u32 = (v29599 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v29601: u32 = ((v29600 as u64) << 1 as u64)
        as u32;
    let mut v29602: u32 = (v29601 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v29603: u32 = (v29600 as u64).wrapping_sub(v29602 as u64)
        as u32;
    let mut v29604: u32 = (v29603 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v29605: u32 = (v29604 as u64
        ^ 428247051 as u64 as u64) as u32;
    let mut v29606: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v29607: u32 = v29606 as u32;
    let mut v29608: u32 = (v29605 as u64 & v29607 as u64) as u32;
    let mut v29609: u32 = ((v29608 as u64) << 1 as u64)
        as u32;
    let mut v29610: u32 = (v29609 as u64
        & 206 as u64 as u64) as u32;
    let mut v29611: u32 = (v29608 as u64).wrapping_sub(v29610 as u64)
        as u32;
    let mut v29612: u8 = v29611 as u8;
    let mut v29613: u8 = (v29612 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v29614: u8 = (v29613 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v29615: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v29616: u8 = v29615 as u8;
    let mut v29617: u8 = (v29616 as u64
        & 31 as u64 as u64) as u8;
    let mut v29618: u8 = (v29614 as u64 >> v29617 as i32)
        as u8;
    let mut v29619: u64 = v29593 << 3 as u64;
    let mut v29620: u64 = v29619.wrapping_add((*s).v84);
    let mut v29621: u64 = profile_read((*s).ctx, v29620, 8 as u64);
    let mut v29622: u8 = ((v29618 as u64) << 1 as u64)
        as u8;
    let mut v29623: u8 = v29604 as u8;
    let mut v29624: u8 = (v29623 as u64
        ^ 11 as u64 as u64) as u8;
    let mut v29625: u8 = (v29622 as u64
        & 20 as u64 as u64) as u8;
    let mut v29626: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v29627: u8 = v29626 as u8;
    let mut v29628: u8 = (v29627 as u64
        & 31 as u64 as u64) as u8;
    let mut v29629: u8 = ((v29624 as u64) << v29628 as i32)
        as u8;
    let mut v29630: u8 = ((v29629 as u64) << 1 as u64)
        as u8;
    let mut v29631: u8 = (v29630 as u64
        & 100 as u64 as u64) as u8;
    let mut v29632: u64 = v29621
        .wrapping_add(18446744072017982510 as u64 as u64);
    let mut v29633: u64 = profile_read((*s).ctx, v29632, 4 as u64);
    let mut v29634: u32 = v29633 as u32;
    let mut v29635: u32 = (v29634 as u64
        ^ 2885863637 as u64 as u64) as u32;
    let mut v29636: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v29637: u32 = v29636 as u32;
    let mut v29638: u32 = (v29635 as u64 & v29637 as u64) as u32;
    let mut v29639: u32 = ((v29638 as u64) << 1 as u64)
        as u32;
    let mut v29640: u32 = (v29639 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v29641: u32 = (v29638 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v29642: u32 = (v29641 as u64).wrapping_sub(v29640 as u64)
        as u32;
    let mut v29643: u8 = (v29618 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v29644: u8 = (v29643 as u64).wrapping_sub(v29625 as u64)
        as u8;
    let mut v29645: u8 = (v29629 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v29646: u8 = (v29645 as u64).wrapping_sub(v29631 as u64)
        as u8;
    let mut v29647: u32 = (v29642 as u64 >> 1 as u64)
        as u32;
    let mut v29648: u8 = (v29646 as u64 ^ v29644 as u64) as u8;
    let mut v29649: u8 = (v29648 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v29650: u8 = (v29649 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v29651: u32 = v29650 as u32;
    let mut v29652: u64 = v29650 as u64;
    let mut v29653: u32 = (v29651 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v29654: u32 = ((v29651 as u64) << 1 as u64)
        as u32;
    let mut v29655: u32 = (v29654 as u64
        & 500 as u64 as u64) as u32;
    let mut v29656: u32 = (v29653 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v29657: u32 = (v29656 as u64).wrapping_add(v29655 as u64)
        as u32;
    let mut v29658: u64 = v29657 as u64;
    let mut v29659: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29660: u32 = (v29647 as u64 ^ v29634 as u64) as u32;
    let mut v29661: u32 = (v29660 as u64
        ^ 2724497085 as u64 as u64) as u32;
    let mut v29662: u64 = v29652 << 2 as u64;
    let mut v29663: u64 = v29662.wrapping_add(v29659);
    profile_write((*s).ctx, v29663, 4 as u64, v29658);
    let mut v29665: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v29666: u32 = v29665 as u32;
    let mut v29667: u32 = (v29661 as u64 & v29666 as u64) as u32;
    let mut v29668: u32 = ((v29667 as u64) << 1 as u64)
        as u32;
    let mut v29669: u32 = (v29668 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v29670: u32 = (v29667 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v29671: u32 = (v29670 as u64).wrapping_sub(v29669 as u64)
        as u32;
    let mut v29672: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v29673: u32 = v29672 as u32;
    let mut v29674: u32 = (v29661 as u64 & v29673 as u64) as u32;
    let mut v29675: u32 = ((v29674 as u64) << 1 as u64)
        as u32;
    let mut v29676: u32 = (v29675 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v29677: u32 = (v29674 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v29678: u32 = (v29677 as u64).wrapping_sub(v29676 as u64)
        as u32;
    let mut v29679: u32 = (v29671 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v29680: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v29681: u32 = v29680 as u32;
    let mut v29682: u32 = (v29681 as u64
        & 31 as u64 as u64) as u32;
    let mut v29683: u32 = ((v29679 as u64) << v29682) as u32;
    let mut v29684: u32 = ((v29683 as u64) << 1 as u64)
        as u32;
    let mut v29685: u32 = (v29684 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v29686: u32 = (v29678 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v29687: u32 = (v29683 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v29688: u32 = (v29687 as u64).wrapping_sub(v29685 as u64)
        as u32;
    let mut v29689: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v29690: u32 = v29689 as u32;
    let mut v29691: u32 = (v29690 as u64
        & 31 as u64 as u64) as u32;
    let mut v29692: u32 = (v29686 as u64 >> v29691) as u32;
    let mut v29693: u32 = ((v29692 as u64) << 1 as u64)
        as u32;
    let mut v29694: u32 = (v29693 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v29695: u32 = (v29692 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v29696: u32 = (v29695 as u64).wrapping_sub(v29694 as u64)
        as u32;
    let mut v29697: u32 = (v29696 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v29698: u32 = (v29688 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v29699: u32 = (v29698 as u64 | v29697 as u64) as u32;
    let mut v29700: u32 = ((v29699 as u64) << 1 as u64)
        as u32;
    let mut v29701: u32 = (v29700 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v29702: u32 = (v29699 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v29703: u32 = (v29702 as u64).wrapping_sub(v29701 as u64)
        as u32;
    let mut v29704: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v29705: u64 = v29704 ^ (*s).v14059;
    let mut v29706: u32 = v29705 as u32;
    let mut v29707: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29708: u64 = v29662.wrapping_add(v29707);
    let mut v29709: u64 = profile_read((*s).ctx, v29708, 1 as u64);
    let mut v29710: u32 = (v29703 as u64 ^ v29706 as u64) as u32;
    let mut v29711: u32 = (v29710 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v29712: u64 = v29711 as u64;
    let mut v29713: u64 = v29709 << 2 as u64;
    let mut v29714: u64 = v29713 & 1020 as u64 as u64;
    let mut v29715: u64 = v29714.wrapping_add(v29707);
    profile_write((*s).ctx, v29715, 4 as u64, v29712);
    let mut v29717: u64 = (*s)
        .v14058
        .wrapping_add(640 as u64 as u64);
    let mut v29718: u64 = profile_read((*s).ctx, v29717, 4 as u64);
    let mut v29719: u64 = v29718 ^ (*s).v14157;
    let mut v29720: u32 = v29719 as u32;
    let mut v29721: u32 = (v29720 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v29722: u64 = v29721 as u64;
    let mut v29723: u64 = v29583
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v29723);
    let mut v29725: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v29726: u32 = (v29589 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v29727: u64 = v29662.wrapping_add(v29725);
    profile_write((*s).ctx, v29727, 4 as u64, v29722);
    let mut v29729: u64 = v29726 as i32 as u64;
    let mut v29730: u64 = v29729 << 2 as u64;
    let mut v29731: u64 = v29730.wrapping_add((*s).v61);
    let mut v29732: u64 = profile_read((*s).ctx, v29731, 4 as u64);
    let mut v29733: u64 = v29732
        & 4294967295 as u64 as u64;
    let mut v29734: u8 = ((v29733 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v29734 != 0 {
        return 123 as u32
    } else {
        (*s).v68 = 189946 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_123(mut s: *mut forward_state) -> u32 {
    let mut v29736: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v29737: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v29738: u32 = v29737 as u32;
    let mut v29739: u32 = (v29738 as u64
        & 103 as u64 as u64) as u32;
    let mut v29740: u32 = ((v29738 as u64) << 1 as u64)
        as u32;
    let mut v29741: u32 = (v29740 as u64
        & 10 as u64 as u64) as u32;
    let mut v29742: u32 = v29736 as u32;
    let mut v29743: u32 = (v29742 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v29744: u32 = (v29739 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v29745: u32 = (v29744 as u64).wrapping_sub(v29741 as u64)
        as u32;
    let mut v29746: u64 = v29743 as i32 as u64;
    let mut v29747: u32 = (v29745 as u64 >> 1 as u64)
        as u32;
    let mut v29748: u32 = (v29747 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v29749: u32 = ((v29748 as u64) << 1 as u64)
        as u32;
    let mut v29750: u32 = (v29749 as u64
        & 96 as u64 as u64) as u32;
    let mut v29751: u32 = (v29748 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v29752: u32 = (v29751 as u64).wrapping_sub(v29750 as u64)
        as u32;
    let mut v29753: u32 = (v29752 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v29754: u32 = ((v29753 as u64) << 1 as u64)
        as u32;
    let mut v29755: u32 = (v29754 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v29756: u32 = (v29753 as u64).wrapping_sub(v29755 as u64)
        as u32;
    let mut v29757: u32 = (v29756 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v29758: u32 = (v29757 as u64
        ^ 428247050 as u64 as u64) as u32;
    let mut v29759: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v29760: u32 = v29759 as u32;
    let mut v29761: u32 = (v29758 as u64 & v29760 as u64) as u32;
    let mut v29762: u32 = ((v29761 as u64) << 1 as u64)
        as u32;
    let mut v29763: u32 = (v29762 as u64
        & 206 as u64 as u64) as u32;
    let mut v29764: u32 = (v29761 as u64).wrapping_sub(v29763 as u64)
        as u32;
    let mut v29765: u8 = v29764 as u8;
    let mut v29766: u8 = (v29765 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v29767: u8 = (v29766 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v29768: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v29769: u8 = v29768 as u8;
    let mut v29770: u8 = (v29769 as u64
        & 31 as u64 as u64) as u8;
    let mut v29771: u8 = (v29767 as u64 >> v29770 as i32)
        as u8;
    let mut v29772: u64 = v29746 << 3 as u64;
    let mut v29773: u64 = v29772.wrapping_add((*s).v84);
    let mut v29774: u64 = profile_read((*s).ctx, v29773, 8 as u64);
    let mut v29775: u8 = ((v29771 as u64) << 1 as u64)
        as u8;
    let mut v29776: u8 = v29757 as u8;
    let mut v29777: u8 = (v29776 as u64
        ^ 10 as u64 as u64) as u8;
    let mut v29778: u8 = (v29775 as u64
        & 20 as u64 as u64) as u8;
    let mut v29779: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v29780: u8 = v29779 as u8;
    let mut v29781: u8 = (v29780 as u64
        & 31 as u64 as u64) as u8;
    let mut v29782: u8 = ((v29777 as u64) << v29781 as i32)
        as u8;
    let mut v29783: u8 = ((v29782 as u64) << 1 as u64)
        as u8;
    let mut v29784: u8 = (v29783 as u64
        & 100 as u64 as u64) as u8;
    let mut v29785: u64 = v29774
        .wrapping_add(18446744072017982506 as u64 as u64);
    let mut v29786: u64 = profile_read((*s).ctx, v29785, 4 as u64);
    let mut v29787: u32 = v29786 as u32;
    let mut v29788: u32 = (v29787 as u64
        ^ 2885863636 as u64 as u64) as u32;
    let mut v29789: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v29790: u32 = v29789 as u32;
    let mut v29791: u32 = (v29788 as u64 & v29790 as u64) as u32;
    let mut v29792: u32 = ((v29791 as u64) << 1 as u64)
        as u32;
    let mut v29793: u32 = (v29792 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v29794: u32 = (v29791 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v29795: u32 = (v29794 as u64).wrapping_sub(v29793 as u64)
        as u32;
    let mut v29796: u8 = (v29771 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v29797: u8 = (v29796 as u64).wrapping_sub(v29778 as u64)
        as u8;
    let mut v29798: u8 = (v29782 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v29799: u8 = (v29798 as u64).wrapping_sub(v29784 as u64)
        as u8;
    let mut v29800: u32 = (v29795 as u64 >> 1 as u64)
        as u32;
    let mut v29801: u8 = (v29799 as u64 ^ v29797 as u64) as u8;
    let mut v29802: u8 = (v29801 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v29803: u8 = (v29802 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v29804: u32 = v29803 as u32;
    let mut v29805: u64 = v29803 as u64;
    let mut v29806: u32 = (v29804 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v29807: u32 = ((v29804 as u64) << 1 as u64)
        as u32;
    let mut v29808: u32 = (v29807 as u64
        & 500 as u64 as u64) as u32;
    let mut v29809: u32 = (v29806 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v29810: u32 = (v29809 as u64).wrapping_add(v29808 as u64)
        as u32;
    let mut v29811: u64 = v29810 as u64;
    let mut v29812: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29813: u32 = (v29800 as u64 ^ v29787 as u64) as u32;
    let mut v29814: u32 = (v29813 as u64
        ^ 2724497084 as u64 as u64) as u32;
    let mut v29815: u64 = v29805 << 2 as u64;
    let mut v29816: u64 = v29815.wrapping_add(v29812);
    profile_write((*s).ctx, v29816, 4 as u64, v29811);
    let mut v29818: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v29819: u32 = v29818 as u32;
    let mut v29820: u32 = (v29814 as u64 & v29819 as u64) as u32;
    let mut v29821: u32 = ((v29820 as u64) << 1 as u64)
        as u32;
    let mut v29822: u32 = (v29821 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v29823: u32 = (v29820 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v29824: u32 = (v29823 as u64).wrapping_sub(v29822 as u64)
        as u32;
    let mut v29825: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v29826: u32 = v29825 as u32;
    let mut v29827: u32 = (v29814 as u64 & v29826 as u64) as u32;
    let mut v29828: u32 = ((v29827 as u64) << 1 as u64)
        as u32;
    let mut v29829: u32 = (v29828 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v29830: u32 = (v29827 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v29831: u32 = (v29830 as u64).wrapping_sub(v29829 as u64)
        as u32;
    let mut v29832: u32 = (v29824 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v29833: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v29834: u32 = v29833 as u32;
    let mut v29835: u32 = (v29834 as u64
        & 31 as u64 as u64) as u32;
    let mut v29836: u32 = ((v29832 as u64) << v29835) as u32;
    let mut v29837: u32 = ((v29836 as u64) << 1 as u64)
        as u32;
    let mut v29838: u32 = (v29837 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v29839: u32 = (v29831 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v29840: u32 = (v29836 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v29841: u32 = (v29840 as u64).wrapping_sub(v29838 as u64)
        as u32;
    let mut v29842: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v29843: u32 = v29842 as u32;
    let mut v29844: u32 = (v29843 as u64
        & 31 as u64 as u64) as u32;
    let mut v29845: u32 = (v29839 as u64 >> v29844) as u32;
    let mut v29846: u32 = ((v29845 as u64) << 1 as u64)
        as u32;
    let mut v29847: u32 = (v29846 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v29848: u32 = (v29845 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v29849: u32 = (v29848 as u64).wrapping_sub(v29847 as u64)
        as u32;
    let mut v29850: u32 = (v29849 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v29851: u32 = (v29841 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v29852: u32 = (v29851 as u64 | v29850 as u64) as u32;
    let mut v29853: u32 = ((v29852 as u64) << 1 as u64)
        as u32;
    let mut v29854: u32 = (v29853 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v29855: u32 = (v29852 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v29856: u32 = (v29855 as u64).wrapping_sub(v29854 as u64)
        as u32;
    let mut v29857: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v29858: u64 = v29857 ^ (*s).v14059;
    let mut v29859: u32 = v29858 as u32;
    let mut v29860: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29861: u64 = v29815.wrapping_add(v29860);
    let mut v29862: u64 = profile_read((*s).ctx, v29861, 1 as u64);
    let mut v29863: u32 = (v29856 as u64 ^ v29859 as u64) as u32;
    let mut v29864: u32 = (v29863 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v29865: u64 = v29864 as u64;
    let mut v29866: u64 = v29862 << 2 as u64;
    let mut v29867: u64 = v29866 & 1020 as u64 as u64;
    let mut v29868: u64 = v29867.wrapping_add(v29860);
    profile_write((*s).ctx, v29868, 4 as u64, v29865);
    let mut v29870: u64 = (*s)
        .v14058
        .wrapping_add(644 as u64 as u64);
    let mut v29871: u64 = profile_read((*s).ctx, v29870, 4 as u64);
    let mut v29872: u64 = v29871 ^ (*s).v14157;
    let mut v29873: u32 = v29872 as u32;
    let mut v29874: u32 = (v29873 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v29875: u64 = v29874 as u64;
    let mut v29876: u64 = v29736
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v29876);
    let mut v29878: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v29879: u32 = (v29742 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v29880: u64 = v29815.wrapping_add(v29878);
    profile_write((*s).ctx, v29880, 4 as u64, v29875);
    let mut v29882: u64 = v29879 as i32 as u64;
    let mut v29883: u64 = v29882 << 2 as u64;
    let mut v29884: u64 = v29883.wrapping_add((*s).v61);
    let mut v29885: u64 = profile_read((*s).ctx, v29884, 4 as u64);
    let mut v29886: u64 = v29885
        & 4294967295 as u64 as u64;
    let mut v29887: u8 = ((v29886 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v29887 != 0 {
        return 124 as u32
    } else {
        (*s).v68 = 190098 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_124(mut s: *mut forward_state) -> u32 {
    let mut v29889: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v29890: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v29891: u32 = v29890 as u32;
    let mut v29892: u32 = (v29891 as u64
        & 104 as u64 as u64) as u32;
    let mut v29893: u32 = ((v29891 as u64) << 1 as u64)
        as u32;
    let mut v29894: u32 = (v29893 as u64
        & 16 as u64 as u64) as u32;
    let mut v29895: u32 = v29889 as u32;
    let mut v29896: u32 = (v29895 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v29897: u32 = (v29892 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v29898: u32 = (v29897 as u64).wrapping_sub(v29894 as u64)
        as u32;
    let mut v29899: u64 = v29896 as i32 as u64;
    let mut v29900: u32 = (v29898 as u64 >> 1 as u64)
        as u32;
    let mut v29901: u32 = (v29900 as u64
        & 126 as u64 as u64) as u32;
    let mut v29902: u32 = (v29901 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v29903: u32 = ((v29902 as u64) << 1 as u64)
        as u32;
    let mut v29904: u32 = (v29903 as u64
        & 96 as u64 as u64) as u32;
    let mut v29905: u32 = (v29902 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v29906: u32 = (v29905 as u64).wrapping_sub(v29904 as u64)
        as u32;
    let mut v29907: u32 = (v29906 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v29908: u32 = ((v29907 as u64) << 1 as u64)
        as u32;
    let mut v29909: u32 = (v29908 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v29910: u32 = (v29907 as u64).wrapping_sub(v29909 as u64)
        as u32;
    let mut v29911: u32 = (v29910 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v29912: u32 = (v29911 as u64
        ^ 428247045 as u64 as u64) as u32;
    let mut v29913: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v29914: u32 = v29913 as u32;
    let mut v29915: u32 = (v29912 as u64 & v29914 as u64) as u32;
    let mut v29916: u32 = ((v29915 as u64) << 1 as u64)
        as u32;
    let mut v29917: u32 = (v29916 as u64
        & 206 as u64 as u64) as u32;
    let mut v29918: u32 = (v29915 as u64).wrapping_sub(v29917 as u64)
        as u32;
    let mut v29919: u8 = v29918 as u8;
    let mut v29920: u8 = (v29919 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v29921: u8 = (v29920 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v29922: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v29923: u8 = v29922 as u8;
    let mut v29924: u8 = (v29923 as u64
        & 31 as u64 as u64) as u8;
    let mut v29925: u8 = (v29921 as u64 >> v29924 as i32)
        as u8;
    let mut v29926: u64 = v29899 << 3 as u64;
    let mut v29927: u64 = v29926.wrapping_add((*s).v84);
    let mut v29928: u64 = profile_read((*s).ctx, v29927, 8 as u64);
    let mut v29929: u8 = ((v29925 as u64) << 1 as u64)
        as u8;
    let mut v29930: u8 = v29911 as u8;
    let mut v29931: u8 = (v29930 as u64
        ^ 5 as u64 as u64) as u8;
    let mut v29932: u8 = (v29929 as u64
        & 20 as u64 as u64) as u8;
    let mut v29933: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v29934: u8 = v29933 as u8;
    let mut v29935: u8 = (v29934 as u64
        & 31 as u64 as u64) as u8;
    let mut v29936: u8 = ((v29931 as u64) << v29935 as i32)
        as u8;
    let mut v29937: u8 = ((v29936 as u64) << 1 as u64)
        as u8;
    let mut v29938: u8 = (v29937 as u64
        & 100 as u64 as u64) as u8;
    let mut v29939: u64 = v29928
        .wrapping_add(18446744072017982502 as u64 as u64);
    let mut v29940: u64 = profile_read((*s).ctx, v29939, 4 as u64);
    let mut v29941: u32 = v29940 as u32;
    let mut v29942: u32 = (v29941 as u64
        ^ 2885863643 as u64 as u64) as u32;
    let mut v29943: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v29944: u32 = v29943 as u32;
    let mut v29945: u32 = (v29942 as u64 & v29944 as u64) as u32;
    let mut v29946: u32 = ((v29945 as u64) << 1 as u64)
        as u32;
    let mut v29947: u32 = (v29946 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v29948: u32 = (v29945 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v29949: u32 = (v29948 as u64).wrapping_sub(v29947 as u64)
        as u32;
    let mut v29950: u8 = (v29925 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v29951: u8 = (v29950 as u64).wrapping_sub(v29932 as u64)
        as u8;
    let mut v29952: u8 = (v29936 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v29953: u8 = (v29952 as u64).wrapping_sub(v29938 as u64)
        as u8;
    let mut v29954: u32 = (v29949 as u64 >> 1 as u64)
        as u32;
    let mut v29955: u8 = (v29953 as u64 ^ v29951 as u64) as u8;
    let mut v29956: u8 = (v29955 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v29957: u8 = (v29956 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v29958: u32 = v29957 as u32;
    let mut v29959: u64 = v29957 as u64;
    let mut v29960: u32 = (v29958 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v29961: u32 = ((v29958 as u64) << 1 as u64)
        as u32;
    let mut v29962: u32 = (v29961 as u64
        & 500 as u64 as u64) as u32;
    let mut v29963: u32 = (v29960 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v29964: u32 = (v29963 as u64).wrapping_add(v29962 as u64)
        as u32;
    let mut v29965: u64 = v29964 as u64;
    let mut v29966: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v29967: u32 = (v29954 as u64 ^ v29941 as u64) as u32;
    let mut v29968: u32 = (v29967 as u64
        ^ 2724497075 as u64 as u64) as u32;
    let mut v29969: u64 = v29959 << 2 as u64;
    let mut v29970: u64 = v29969.wrapping_add(v29966);
    profile_write((*s).ctx, v29970, 4 as u64, v29965);
    let mut v29972: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v29973: u32 = v29972 as u32;
    let mut v29974: u32 = (v29968 as u64 & v29973 as u64) as u32;
    let mut v29975: u32 = ((v29974 as u64) << 1 as u64)
        as u32;
    let mut v29976: u32 = (v29975 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v29977: u32 = (v29974 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v29978: u32 = (v29977 as u64).wrapping_sub(v29976 as u64)
        as u32;
    let mut v29979: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v29980: u32 = v29979 as u32;
    let mut v29981: u32 = (v29968 as u64 & v29980 as u64) as u32;
    let mut v29982: u32 = ((v29981 as u64) << 1 as u64)
        as u32;
    let mut v29983: u32 = (v29982 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v29984: u32 = (v29981 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v29985: u32 = (v29984 as u64).wrapping_sub(v29983 as u64)
        as u32;
    let mut v29986: u32 = (v29978 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v29987: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v29988: u32 = v29987 as u32;
    let mut v29989: u32 = (v29988 as u64
        & 31 as u64 as u64) as u32;
    let mut v29990: u32 = ((v29986 as u64) << v29989) as u32;
    let mut v29991: u32 = ((v29990 as u64) << 1 as u64)
        as u32;
    let mut v29992: u32 = (v29991 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v29993: u32 = (v29985 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v29994: u32 = (v29990 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v29995: u32 = (v29994 as u64).wrapping_sub(v29992 as u64)
        as u32;
    let mut v29996: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v29997: u32 = v29996 as u32;
    let mut v29998: u32 = (v29997 as u64
        & 31 as u64 as u64) as u32;
    let mut v29999: u32 = (v29993 as u64 >> v29998) as u32;
    let mut v30000: u32 = ((v29999 as u64) << 1 as u64)
        as u32;
    let mut v30001: u32 = (v30000 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v30002: u32 = (v29999 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v30003: u32 = (v30002 as u64).wrapping_sub(v30001 as u64)
        as u32;
    let mut v30004: u32 = (v30003 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v30005: u32 = (v29995 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v30006: u32 = (v30005 as u64 | v30004 as u64) as u32;
    let mut v30007: u32 = ((v30006 as u64) << 1 as u64)
        as u32;
    let mut v30008: u32 = (v30007 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v30009: u32 = (v30006 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v30010: u32 = (v30009 as u64).wrapping_sub(v30008 as u64)
        as u32;
    let mut v30011: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v30012: u64 = v30011 ^ (*s).v14059;
    let mut v30013: u32 = v30012 as u32;
    let mut v30014: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30015: u64 = v29969.wrapping_add(v30014);
    let mut v30016: u64 = profile_read((*s).ctx, v30015, 1 as u64);
    let mut v30017: u32 = (v30010 as u64 ^ v30013 as u64) as u32;
    let mut v30018: u32 = (v30017 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v30019: u64 = v30018 as u64;
    let mut v30020: u64 = v30016 << 2 as u64;
    let mut v30021: u64 = v30020 & 1020 as u64 as u64;
    let mut v30022: u64 = v30021.wrapping_add(v30014);
    profile_write((*s).ctx, v30022, 4 as u64, v30019);
    let mut v30024: u64 = (*s)
        .v14058
        .wrapping_add(696 as u64 as u64);
    let mut v30025: u64 = profile_read((*s).ctx, v30024, 4 as u64);
    let mut v30026: u64 = v30025 ^ (*s).v14157;
    let mut v30027: u32 = v30026 as u32;
    let mut v30028: u32 = (v30027 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v30029: u64 = v30028 as u64;
    let mut v30030: u64 = v29889
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v30030);
    let mut v30032: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v30033: u32 = (v29895 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v30034: u64 = v29969.wrapping_add(v30032);
    profile_write((*s).ctx, v30034, 4 as u64, v30029);
    let mut v30036: u64 = v30033 as i32 as u64;
    let mut v30037: u64 = v30036 << 2 as u64;
    let mut v30038: u64 = v30037.wrapping_add((*s).v61);
    let mut v30039: u64 = profile_read((*s).ctx, v30038, 4 as u64);
    let mut v30040: u64 = v30039
        & 4294967295 as u64 as u64;
    let mut v30041: u8 = ((v30040 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v30041 != 0 {
        return 125 as u32
    } else {
        (*s).v68 = 190250 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_125(mut s: *mut forward_state) -> u32 {
    let mut v30043: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v30044: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v30045: u32 = v30044 as u32;
    let mut v30046: u32 = (v30045 as u64
        & 105 as u64 as u64) as u32;
    let mut v30047: u32 = ((v30045 as u64) << 1 as u64)
        as u32;
    let mut v30048: u32 = (v30047 as u64
        & 18 as u64 as u64) as u32;
    let mut v30049: u32 = v30043 as u32;
    let mut v30050: u32 = (v30049 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v30051: u32 = (v30046 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v30052: u32 = (v30051 as u64).wrapping_sub(v30048 as u64)
        as u32;
    let mut v30053: u64 = v30050 as i32 as u64;
    let mut v30054: u32 = (v30052 as u64 >> 1 as u64)
        as u32;
    let mut v30055: u32 = (v30054 as u64
        & 127 as u64 as u64) as u32;
    let mut v30056: u32 = (v30055 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v30057: u32 = ((v30056 as u64) << 1 as u64)
        as u32;
    let mut v30058: u32 = (v30057 as u64
        & 96 as u64 as u64) as u32;
    let mut v30059: u32 = (v30056 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v30060: u32 = (v30059 as u64).wrapping_sub(v30058 as u64)
        as u32;
    let mut v30061: u32 = (v30060 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v30062: u32 = ((v30061 as u64) << 1 as u64)
        as u32;
    let mut v30063: u32 = (v30062 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v30064: u32 = (v30061 as u64).wrapping_sub(v30063 as u64)
        as u32;
    let mut v30065: u32 = (v30064 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v30066: u32 = (v30065 as u64
        ^ 428247044 as u64 as u64) as u32;
    let mut v30067: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v30068: u32 = v30067 as u32;
    let mut v30069: u32 = (v30066 as u64 & v30068 as u64) as u32;
    let mut v30070: u32 = ((v30069 as u64) << 1 as u64)
        as u32;
    let mut v30071: u32 = (v30070 as u64
        & 206 as u64 as u64) as u32;
    let mut v30072: u32 = (v30069 as u64).wrapping_sub(v30071 as u64)
        as u32;
    let mut v30073: u8 = v30072 as u8;
    let mut v30074: u8 = (v30073 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v30075: u8 = (v30074 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v30076: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v30077: u8 = v30076 as u8;
    let mut v30078: u8 = (v30077 as u64
        & 31 as u64 as u64) as u8;
    let mut v30079: u8 = (v30075 as u64 >> v30078 as i32)
        as u8;
    let mut v30080: u64 = v30053 << 3 as u64;
    let mut v30081: u64 = v30080.wrapping_add((*s).v84);
    let mut v30082: u64 = profile_read((*s).ctx, v30081, 8 as u64);
    let mut v30083: u8 = ((v30079 as u64) << 1 as u64)
        as u8;
    let mut v30084: u8 = v30065 as u8;
    let mut v30085: u8 = (v30084 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v30086: u8 = (v30083 as u64
        & 20 as u64 as u64) as u8;
    let mut v30087: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v30088: u8 = v30087 as u8;
    let mut v30089: u8 = (v30088 as u64
        & 31 as u64 as u64) as u8;
    let mut v30090: u8 = ((v30085 as u64) << v30089 as i32)
        as u8;
    let mut v30091: u8 = ((v30090 as u64) << 1 as u64)
        as u8;
    let mut v30092: u8 = (v30091 as u64
        & 100 as u64 as u64) as u8;
    let mut v30093: u64 = v30082
        .wrapping_add(18446744072017982498 as u64 as u64);
    let mut v30094: u64 = profile_read((*s).ctx, v30093, 4 as u64);
    let mut v30095: u32 = v30094 as u32;
    let mut v30096: u32 = (v30095 as u64
        ^ 2885863642 as u64 as u64) as u32;
    let mut v30097: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v30098: u32 = v30097 as u32;
    let mut v30099: u32 = (v30096 as u64 & v30098 as u64) as u32;
    let mut v30100: u32 = ((v30099 as u64) << 1 as u64)
        as u32;
    let mut v30101: u32 = (v30100 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v30102: u32 = (v30099 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v30103: u32 = (v30102 as u64).wrapping_sub(v30101 as u64)
        as u32;
    let mut v30104: u8 = (v30079 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v30105: u8 = (v30104 as u64).wrapping_sub(v30086 as u64)
        as u8;
    let mut v30106: u8 = (v30090 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v30107: u8 = (v30106 as u64).wrapping_sub(v30092 as u64)
        as u8;
    let mut v30108: u32 = (v30103 as u64 >> 1 as u64)
        as u32;
    let mut v30109: u8 = (v30107 as u64 ^ v30105 as u64) as u8;
    let mut v30110: u8 = (v30109 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v30111: u8 = (v30110 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v30112: u32 = v30111 as u32;
    let mut v30113: u64 = v30111 as u64;
    let mut v30114: u32 = (v30112 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v30115: u32 = ((v30112 as u64) << 1 as u64)
        as u32;
    let mut v30116: u32 = (v30115 as u64
        & 500 as u64 as u64) as u32;
    let mut v30117: u32 = (v30114 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v30118: u32 = (v30117 as u64).wrapping_add(v30116 as u64)
        as u32;
    let mut v30119: u64 = v30118 as u64;
    let mut v30120: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30121: u32 = (v30108 as u64 ^ v30095 as u64) as u32;
    let mut v30122: u32 = (v30121 as u64
        ^ 2724497074 as u64 as u64) as u32;
    let mut v30123: u64 = v30113 << 2 as u64;
    let mut v30124: u64 = v30123.wrapping_add(v30120);
    profile_write((*s).ctx, v30124, 4 as u64, v30119);
    let mut v30126: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v30127: u32 = v30126 as u32;
    let mut v30128: u32 = (v30122 as u64 & v30127 as u64) as u32;
    let mut v30129: u32 = ((v30128 as u64) << 1 as u64)
        as u32;
    let mut v30130: u32 = (v30129 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v30131: u32 = (v30128 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v30132: u32 = (v30131 as u64).wrapping_sub(v30130 as u64)
        as u32;
    let mut v30133: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v30134: u32 = v30133 as u32;
    let mut v30135: u32 = (v30122 as u64 & v30134 as u64) as u32;
    let mut v30136: u32 = ((v30135 as u64) << 1 as u64)
        as u32;
    let mut v30137: u32 = (v30136 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v30138: u32 = (v30135 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v30139: u32 = (v30138 as u64).wrapping_sub(v30137 as u64)
        as u32;
    let mut v30140: u32 = (v30132 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v30141: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v30142: u32 = v30141 as u32;
    let mut v30143: u32 = (v30142 as u64
        & 31 as u64 as u64) as u32;
    let mut v30144: u32 = ((v30140 as u64) << v30143) as u32;
    let mut v30145: u32 = ((v30144 as u64) << 1 as u64)
        as u32;
    let mut v30146: u32 = (v30145 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v30147: u32 = (v30139 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v30148: u32 = (v30144 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v30149: u32 = (v30148 as u64).wrapping_sub(v30146 as u64)
        as u32;
    let mut v30150: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v30151: u32 = v30150 as u32;
    let mut v30152: u32 = (v30151 as u64
        & 31 as u64 as u64) as u32;
    let mut v30153: u32 = (v30147 as u64 >> v30152) as u32;
    let mut v30154: u32 = ((v30153 as u64) << 1 as u64)
        as u32;
    let mut v30155: u32 = (v30154 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v30156: u32 = (v30153 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v30157: u32 = (v30156 as u64).wrapping_sub(v30155 as u64)
        as u32;
    let mut v30158: u32 = (v30157 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v30159: u32 = (v30149 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v30160: u32 = (v30159 as u64 | v30158 as u64) as u32;
    let mut v30161: u32 = ((v30160 as u64) << 1 as u64)
        as u32;
    let mut v30162: u32 = (v30161 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v30163: u32 = (v30160 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v30164: u32 = (v30163 as u64).wrapping_sub(v30162 as u64)
        as u32;
    let mut v30165: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v30166: u64 = v30165 ^ (*s).v14059;
    let mut v30167: u32 = v30166 as u32;
    let mut v30168: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30169: u64 = v30123.wrapping_add(v30168);
    let mut v30170: u64 = profile_read((*s).ctx, v30169, 1 as u64);
    let mut v30171: u32 = (v30164 as u64 ^ v30167 as u64) as u32;
    let mut v30172: u32 = (v30171 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v30173: u64 = v30172 as u64;
    let mut v30174: u64 = v30170 << 2 as u64;
    let mut v30175: u64 = v30174 & 1020 as u64 as u64;
    let mut v30176: u64 = v30175.wrapping_add(v30168);
    profile_write((*s).ctx, v30176, 4 as u64, v30173);
    let mut v30178: u64 = (*s)
        .v14058
        .wrapping_add(700 as u64 as u64);
    let mut v30179: u64 = profile_read((*s).ctx, v30178, 4 as u64);
    let mut v30180: u64 = v30179 ^ (*s).v14157;
    let mut v30181: u32 = v30180 as u32;
    let mut v30182: u32 = (v30181 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v30183: u64 = v30182 as u64;
    let mut v30184: u64 = v30043
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v30184);
    let mut v30186: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v30187: u32 = (v30049 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v30188: u64 = v30123.wrapping_add(v30186);
    profile_write((*s).ctx, v30188, 4 as u64, v30183);
    let mut v30190: u64 = v30187 as i32 as u64;
    let mut v30191: u64 = v30190 << 2 as u64;
    let mut v30192: u64 = v30191.wrapping_add((*s).v61);
    let mut v30193: u64 = profile_read((*s).ctx, v30192, 4 as u64);
    let mut v30194: u64 = v30193
        & 4294967295 as u64 as u64;
    let mut v30195: u8 = ((v30194 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v30195 != 0 {
        return 126 as u32
    } else {
        (*s).v68 = 190402 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_126(mut s: *mut forward_state) -> u32 {
    let mut v30197: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v30198: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v30199: u32 = v30198 as u32;
    let mut v30200: u32 = (v30199 as u64
        & 106 as u64 as u64) as u32;
    let mut v30201: u32 = ((v30199 as u64) << 1 as u64)
        as u32;
    let mut v30202: u32 = (v30201 as u64
        & 16 as u64 as u64) as u32;
    let mut v30203: u32 = v30197 as u32;
    let mut v30204: u32 = (v30203 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v30205: u32 = (v30200 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v30206: u32 = (v30205 as u64).wrapping_sub(v30202 as u64)
        as u32;
    let mut v30207: u64 = v30204 as i32 as u64;
    let mut v30208: u32 = (v30206 as u64 >> 1 as u64)
        as u32;
    let mut v30209: u32 = (v30208 as u64
        & 127 as u64 as u64) as u32;
    let mut v30210: u32 = (v30209 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v30211: u32 = ((v30210 as u64) << 1 as u64)
        as u32;
    let mut v30212: u32 = (v30211 as u64
        & 96 as u64 as u64) as u32;
    let mut v30213: u32 = (v30210 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v30214: u32 = (v30213 as u64).wrapping_sub(v30212 as u64)
        as u32;
    let mut v30215: u32 = (v30214 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v30216: u32 = ((v30215 as u64) << 1 as u64)
        as u32;
    let mut v30217: u32 = (v30216 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v30218: u32 = (v30215 as u64).wrapping_sub(v30217 as u64)
        as u32;
    let mut v30219: u32 = (v30218 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v30220: u32 = (v30219 as u64
        ^ 428247047 as u64 as u64) as u32;
    let mut v30221: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v30222: u32 = v30221 as u32;
    let mut v30223: u32 = (v30220 as u64 & v30222 as u64) as u32;
    let mut v30224: u32 = ((v30223 as u64) << 1 as u64)
        as u32;
    let mut v30225: u32 = (v30224 as u64
        & 206 as u64 as u64) as u32;
    let mut v30226: u32 = (v30223 as u64).wrapping_sub(v30225 as u64)
        as u32;
    let mut v30227: u8 = v30226 as u8;
    let mut v30228: u8 = (v30227 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v30229: u8 = (v30228 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v30230: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v30231: u8 = v30230 as u8;
    let mut v30232: u8 = (v30231 as u64
        & 31 as u64 as u64) as u8;
    let mut v30233: u8 = (v30229 as u64 >> v30232 as i32)
        as u8;
    let mut v30234: u64 = v30207 << 3 as u64;
    let mut v30235: u64 = v30234.wrapping_add((*s).v84);
    let mut v30236: u64 = profile_read((*s).ctx, v30235, 8 as u64);
    let mut v30237: u8 = ((v30233 as u64) << 1 as u64)
        as u8;
    let mut v30238: u8 = v30219 as u8;
    let mut v30239: u8 = (v30238 as u64
        ^ 7 as u64 as u64) as u8;
    let mut v30240: u8 = (v30237 as u64
        & 20 as u64 as u64) as u8;
    let mut v30241: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v30242: u8 = v30241 as u8;
    let mut v30243: u8 = (v30242 as u64
        & 31 as u64 as u64) as u8;
    let mut v30244: u8 = ((v30239 as u64) << v30243 as i32)
        as u8;
    let mut v30245: u8 = ((v30244 as u64) << 1 as u64)
        as u8;
    let mut v30246: u8 = (v30245 as u64
        & 100 as u64 as u64) as u8;
    let mut v30247: u64 = v30236
        .wrapping_add(18446744072017982494 as u64 as u64);
    let mut v30248: u64 = profile_read((*s).ctx, v30247, 4 as u64);
    let mut v30249: u32 = v30248 as u32;
    let mut v30250: u32 = (v30249 as u64
        ^ 2885863641 as u64 as u64) as u32;
    let mut v30251: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v30252: u32 = v30251 as u32;
    let mut v30253: u32 = (v30250 as u64 & v30252 as u64) as u32;
    let mut v30254: u32 = ((v30253 as u64) << 1 as u64)
        as u32;
    let mut v30255: u32 = (v30254 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v30256: u32 = (v30253 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v30257: u32 = (v30256 as u64).wrapping_sub(v30255 as u64)
        as u32;
    let mut v30258: u8 = (v30233 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v30259: u8 = (v30258 as u64).wrapping_sub(v30240 as u64)
        as u8;
    let mut v30260: u8 = (v30244 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v30261: u8 = (v30260 as u64).wrapping_sub(v30246 as u64)
        as u8;
    let mut v30262: u32 = (v30257 as u64 >> 1 as u64)
        as u32;
    let mut v30263: u8 = (v30261 as u64 ^ v30259 as u64) as u8;
    let mut v30264: u8 = (v30263 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v30265: u8 = (v30264 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v30266: u32 = v30265 as u32;
    let mut v30267: u64 = v30265 as u64;
    let mut v30268: u32 = (v30266 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v30269: u32 = ((v30266 as u64) << 1 as u64)
        as u32;
    let mut v30270: u32 = (v30269 as u64
        & 500 as u64 as u64) as u32;
    let mut v30271: u32 = (v30268 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v30272: u32 = (v30271 as u64).wrapping_add(v30270 as u64)
        as u32;
    let mut v30273: u64 = v30272 as u64;
    let mut v30274: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30275: u32 = (v30262 as u64 ^ v30249 as u64) as u32;
    let mut v30276: u32 = (v30275 as u64
        ^ 2724497073 as u64 as u64) as u32;
    let mut v30277: u64 = v30267 << 2 as u64;
    let mut v30278: u64 = v30277.wrapping_add(v30274);
    profile_write((*s).ctx, v30278, 4 as u64, v30273);
    let mut v30280: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v30281: u32 = v30280 as u32;
    let mut v30282: u32 = (v30276 as u64 & v30281 as u64) as u32;
    let mut v30283: u32 = ((v30282 as u64) << 1 as u64)
        as u32;
    let mut v30284: u32 = (v30283 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v30285: u32 = (v30282 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v30286: u32 = (v30285 as u64).wrapping_sub(v30284 as u64)
        as u32;
    let mut v30287: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v30288: u32 = v30287 as u32;
    let mut v30289: u32 = (v30276 as u64 & v30288 as u64) as u32;
    let mut v30290: u32 = ((v30289 as u64) << 1 as u64)
        as u32;
    let mut v30291: u32 = (v30290 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v30292: u32 = (v30289 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v30293: u32 = (v30292 as u64).wrapping_sub(v30291 as u64)
        as u32;
    let mut v30294: u32 = (v30286 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v30295: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v30296: u32 = v30295 as u32;
    let mut v30297: u32 = (v30296 as u64
        & 31 as u64 as u64) as u32;
    let mut v30298: u32 = ((v30294 as u64) << v30297) as u32;
    let mut v30299: u32 = ((v30298 as u64) << 1 as u64)
        as u32;
    let mut v30300: u32 = (v30299 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v30301: u32 = (v30293 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v30302: u32 = (v30298 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v30303: u32 = (v30302 as u64).wrapping_sub(v30300 as u64)
        as u32;
    let mut v30304: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v30305: u32 = v30304 as u32;
    let mut v30306: u32 = (v30305 as u64
        & 31 as u64 as u64) as u32;
    let mut v30307: u32 = (v30301 as u64 >> v30306) as u32;
    let mut v30308: u32 = ((v30307 as u64) << 1 as u64)
        as u32;
    let mut v30309: u32 = (v30308 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v30310: u32 = (v30307 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v30311: u32 = (v30310 as u64).wrapping_sub(v30309 as u64)
        as u32;
    let mut v30312: u32 = (v30311 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v30313: u32 = (v30303 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v30314: u32 = (v30313 as u64 | v30312 as u64) as u32;
    let mut v30315: u32 = ((v30314 as u64) << 1 as u64)
        as u32;
    let mut v30316: u32 = (v30315 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v30317: u32 = (v30314 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v30318: u32 = (v30317 as u64).wrapping_sub(v30316 as u64)
        as u32;
    let mut v30319: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v30320: u64 = v30319 ^ (*s).v14059;
    let mut v30321: u32 = v30320 as u32;
    let mut v30322: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30323: u64 = v30277.wrapping_add(v30322);
    let mut v30324: u64 = profile_read((*s).ctx, v30323, 1 as u64);
    let mut v30325: u32 = (v30318 as u64 ^ v30321 as u64) as u32;
    let mut v30326: u32 = (v30325 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v30327: u64 = v30326 as u64;
    let mut v30328: u64 = v30324 << 2 as u64;
    let mut v30329: u64 = v30328 & 1020 as u64 as u64;
    let mut v30330: u64 = v30329.wrapping_add(v30322);
    profile_write((*s).ctx, v30330, 4 as u64, v30327);
    let mut v30332: u64 = (*s)
        .v14058
        .wrapping_add(688 as u64 as u64);
    let mut v30333: u64 = profile_read((*s).ctx, v30332, 4 as u64);
    let mut v30334: u64 = v30333 ^ (*s).v14157;
    let mut v30335: u32 = v30334 as u32;
    let mut v30336: u32 = (v30335 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v30337: u64 = v30336 as u64;
    let mut v30338: u64 = v30197
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v30338);
    let mut v30340: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v30341: u32 = (v30203 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v30342: u64 = v30277.wrapping_add(v30340);
    profile_write((*s).ctx, v30342, 4 as u64, v30337);
    let mut v30344: u64 = v30341 as i32 as u64;
    let mut v30345: u64 = v30344 << 2 as u64;
    let mut v30346: u64 = v30345.wrapping_add((*s).v61);
    let mut v30347: u64 = profile_read((*s).ctx, v30346, 4 as u64);
    let mut v30348: u64 = v30347
        & 4294967295 as u64 as u64;
    let mut v30349: u8 = ((v30348 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v30349 != 0 {
        return 127 as u32
    } else {
        (*s).v68 = 190554 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_127(mut s: *mut forward_state) -> u32 {
    let mut v30351: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v30352: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v30353: u32 = v30352 as u32;
    let mut v30354: u32 = (v30353 as u64
        & 107 as u64 as u64) as u32;
    let mut v30355: u32 = ((v30353 as u64) << 1 as u64)
        as u32;
    let mut v30356: u32 = (v30355 as u64
        & 18 as u64 as u64) as u32;
    let mut v30357: u32 = v30351 as u32;
    let mut v30358: u32 = (v30357 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v30359: u32 = (v30354 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v30360: u32 = (v30359 as u64).wrapping_sub(v30356 as u64)
        as u32;
    let mut v30361: u64 = v30358 as i32 as u64;
    let mut v30362: u32 = (v30360 as u64 >> 1 as u64)
        as u32;
    let mut v30363: u32 = (v30362 as u64
        & 127 as u64 as u64) as u32;
    let mut v30364: u32 = (v30363 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v30365: u32 = ((v30364 as u64) << 1 as u64)
        as u32;
    let mut v30366: u32 = (v30365 as u64
        & 96 as u64 as u64) as u32;
    let mut v30367: u32 = (v30364 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v30368: u32 = (v30367 as u64).wrapping_sub(v30366 as u64)
        as u32;
    let mut v30369: u32 = (v30368 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v30370: u32 = ((v30369 as u64) << 1 as u64)
        as u32;
    let mut v30371: u32 = (v30370 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v30372: u32 = (v30369 as u64).wrapping_sub(v30371 as u64)
        as u32;
    let mut v30373: u32 = (v30372 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v30374: u32 = (v30373 as u64
        ^ 428247046 as u64 as u64) as u32;
    let mut v30375: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v30376: u32 = v30375 as u32;
    let mut v30377: u32 = (v30374 as u64 & v30376 as u64) as u32;
    let mut v30378: u32 = ((v30377 as u64) << 1 as u64)
        as u32;
    let mut v30379: u32 = (v30378 as u64
        & 206 as u64 as u64) as u32;
    let mut v30380: u32 = (v30377 as u64).wrapping_sub(v30379 as u64)
        as u32;
    let mut v30381: u8 = v30380 as u8;
    let mut v30382: u8 = (v30381 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v30383: u8 = (v30382 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v30384: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v30385: u8 = v30384 as u8;
    let mut v30386: u8 = (v30385 as u64
        & 31 as u64 as u64) as u8;
    let mut v30387: u8 = (v30383 as u64 >> v30386 as i32)
        as u8;
    let mut v30388: u64 = v30361 << 3 as u64;
    let mut v30389: u64 = v30388.wrapping_add((*s).v84);
    let mut v30390: u64 = profile_read((*s).ctx, v30389, 8 as u64);
    let mut v30391: u8 = ((v30387 as u64) << 1 as u64)
        as u8;
    let mut v30392: u8 = v30373 as u8;
    let mut v30393: u8 = (v30392 as u64
        ^ 6 as u64 as u64) as u8;
    let mut v30394: u8 = (v30391 as u64
        & 20 as u64 as u64) as u8;
    let mut v30395: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v30396: u8 = v30395 as u8;
    let mut v30397: u8 = (v30396 as u64
        & 31 as u64 as u64) as u8;
    let mut v30398: u8 = ((v30393 as u64) << v30397 as i32)
        as u8;
    let mut v30399: u8 = ((v30398 as u64) << 1 as u64)
        as u8;
    let mut v30400: u8 = (v30399 as u64
        & 100 as u64 as u64) as u8;
    let mut v30401: u64 = v30390
        .wrapping_add(18446744072017982490 as u64 as u64);
    let mut v30402: u64 = profile_read((*s).ctx, v30401, 4 as u64);
    let mut v30403: u32 = v30402 as u32;
    let mut v30404: u32 = (v30403 as u64
        ^ 2885863640 as u64 as u64) as u32;
    let mut v30405: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v30406: u32 = v30405 as u32;
    let mut v30407: u32 = (v30404 as u64 & v30406 as u64) as u32;
    let mut v30408: u32 = ((v30407 as u64) << 1 as u64)
        as u32;
    let mut v30409: u32 = (v30408 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v30410: u32 = (v30407 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v30411: u32 = (v30410 as u64).wrapping_sub(v30409 as u64)
        as u32;
    let mut v30412: u8 = (v30387 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v30413: u8 = (v30412 as u64).wrapping_sub(v30394 as u64)
        as u8;
    let mut v30414: u8 = (v30398 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v30415: u8 = (v30414 as u64).wrapping_sub(v30400 as u64)
        as u8;
    let mut v30416: u32 = (v30411 as u64 >> 1 as u64)
        as u32;
    let mut v30417: u8 = (v30415 as u64 ^ v30413 as u64) as u8;
    let mut v30418: u8 = (v30417 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v30419: u8 = (v30418 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v30420: u32 = v30419 as u32;
    let mut v30421: u64 = v30419 as u64;
    let mut v30422: u32 = (v30420 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v30423: u32 = ((v30420 as u64) << 1 as u64)
        as u32;
    let mut v30424: u32 = (v30423 as u64
        & 500 as u64 as u64) as u32;
    let mut v30425: u32 = (v30422 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v30426: u32 = (v30425 as u64).wrapping_add(v30424 as u64)
        as u32;
    let mut v30427: u64 = v30426 as u64;
    let mut v30428: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30429: u32 = (v30416 as u64 ^ v30403 as u64) as u32;
    let mut v30430: u32 = (v30429 as u64
        ^ 2724497072 as u64 as u64) as u32;
    let mut v30431: u64 = v30421 << 2 as u64;
    let mut v30432: u64 = v30431.wrapping_add(v30428);
    profile_write((*s).ctx, v30432, 4 as u64, v30427);
    let mut v30434: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v30435: u32 = v30434 as u32;
    let mut v30436: u32 = (v30430 as u64 & v30435 as u64) as u32;
    let mut v30437: u32 = ((v30436 as u64) << 1 as u64)
        as u32;
    let mut v30438: u32 = (v30437 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v30439: u32 = (v30436 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v30440: u32 = (v30439 as u64).wrapping_sub(v30438 as u64)
        as u32;
    let mut v30441: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v30442: u32 = v30441 as u32;
    let mut v30443: u32 = (v30430 as u64 & v30442 as u64) as u32;
    let mut v30444: u32 = ((v30443 as u64) << 1 as u64)
        as u32;
    let mut v30445: u32 = (v30444 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v30446: u32 = (v30443 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v30447: u32 = (v30446 as u64).wrapping_sub(v30445 as u64)
        as u32;
    let mut v30448: u32 = (v30440 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v30449: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v30450: u32 = v30449 as u32;
    let mut v30451: u32 = (v30450 as u64
        & 31 as u64 as u64) as u32;
    let mut v30452: u32 = ((v30448 as u64) << v30451) as u32;
    let mut v30453: u32 = ((v30452 as u64) << 1 as u64)
        as u32;
    let mut v30454: u32 = (v30453 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v30455: u32 = (v30447 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v30456: u32 = (v30452 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v30457: u32 = (v30456 as u64).wrapping_sub(v30454 as u64)
        as u32;
    let mut v30458: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v30459: u32 = v30458 as u32;
    let mut v30460: u32 = (v30459 as u64
        & 31 as u64 as u64) as u32;
    let mut v30461: u32 = (v30455 as u64 >> v30460) as u32;
    let mut v30462: u32 = ((v30461 as u64) << 1 as u64)
        as u32;
    let mut v30463: u32 = (v30462 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v30464: u32 = (v30461 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v30465: u32 = (v30464 as u64).wrapping_sub(v30463 as u64)
        as u32;
    let mut v30466: u32 = (v30465 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v30467: u32 = (v30457 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v30468: u32 = (v30467 as u64 | v30466 as u64) as u32;
    let mut v30469: u32 = ((v30468 as u64) << 1 as u64)
        as u32;
    let mut v30470: u32 = (v30469 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v30471: u32 = (v30468 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v30472: u32 = (v30471 as u64).wrapping_sub(v30470 as u64)
        as u32;
    let mut v30473: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v30474: u64 = v30473 ^ (*s).v14059;
    let mut v30475: u32 = v30474 as u32;
    let mut v30476: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30477: u64 = v30431.wrapping_add(v30476);
    let mut v30478: u64 = profile_read((*s).ctx, v30477, 1 as u64);
    let mut v30479: u32 = (v30472 as u64 ^ v30475 as u64) as u32;
    let mut v30480: u32 = (v30479 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v30481: u64 = v30480 as u64;
    let mut v30482: u64 = v30478 << 2 as u64;
    let mut v30483: u64 = v30482 & 1020 as u64 as u64;
    let mut v30484: u64 = v30483.wrapping_add(v30476);
    profile_write((*s).ctx, v30484, 4 as u64, v30481);
    let mut v30486: u64 = (*s)
        .v14058
        .wrapping_add(692 as u64 as u64);
    let mut v30487: u64 = profile_read((*s).ctx, v30486, 4 as u64);
    let mut v30488: u64 = v30487 ^ (*s).v14157;
    let mut v30489: u32 = v30488 as u32;
    let mut v30490: u32 = (v30489 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v30491: u64 = v30490 as u64;
    let mut v30492: u64 = v30351
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v30492);
    let mut v30494: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v30495: u32 = (v30357 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v30496: u64 = v30431.wrapping_add(v30494);
    profile_write((*s).ctx, v30496, 4 as u64, v30491);
    let mut v30498: u64 = v30495 as i32 as u64;
    let mut v30499: u64 = v30498 << 2 as u64;
    let mut v30500: u64 = v30499.wrapping_add((*s).v61);
    let mut v30501: u64 = profile_read((*s).ctx, v30500, 4 as u64);
    let mut v30502: u64 = v30501
        & 4294967295 as u64 as u64;
    let mut v30503: u8 = ((v30502 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v30503 != 0 {
        return 128 as u32
    } else {
        (*s).v68 = 190706 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_128(mut s: *mut forward_state) -> u32 {
    let mut v30505: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v30506: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v30507: u32 = v30506 as u32;
    let mut v30508: u32 = (v30507 as u64
        & 108 as u64 as u64) as u32;
    let mut v30509: u32 = ((v30507 as u64) << 1 as u64)
        as u32;
    let mut v30510: u32 = (v30509 as u64
        & 24 as u64 as u64) as u32;
    let mut v30511: u32 = v30505 as u32;
    let mut v30512: u32 = (v30511 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v30513: u32 = (v30508 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v30514: u32 = (v30513 as u64).wrapping_sub(v30510 as u64)
        as u32;
    let mut v30515: u64 = v30512 as i32 as u64;
    let mut v30516: u32 = (v30514 as u64 >> 1 as u64)
        as u32;
    let mut v30517: u32 = (v30516 as u64
        & 126 as u64 as u64) as u32;
    let mut v30518: u32 = (v30517 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v30519: u32 = ((v30518 as u64) << 1 as u64)
        as u32;
    let mut v30520: u32 = (v30519 as u64
        & 96 as u64 as u64) as u32;
    let mut v30521: u32 = (v30518 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v30522: u32 = (v30521 as u64).wrapping_sub(v30520 as u64)
        as u32;
    let mut v30523: u32 = (v30522 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v30524: u32 = ((v30523 as u64) << 1 as u64)
        as u32;
    let mut v30525: u32 = (v30524 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v30526: u32 = (v30523 as u64).wrapping_sub(v30525 as u64)
        as u32;
    let mut v30527: u32 = (v30526 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v30528: u32 = (v30527 as u64
        ^ 428247041 as u64 as u64) as u32;
    let mut v30529: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v30530: u32 = v30529 as u32;
    let mut v30531: u32 = (v30528 as u64 & v30530 as u64) as u32;
    let mut v30532: u32 = ((v30531 as u64) << 1 as u64)
        as u32;
    let mut v30533: u32 = (v30532 as u64
        & 206 as u64 as u64) as u32;
    let mut v30534: u32 = (v30531 as u64).wrapping_sub(v30533 as u64)
        as u32;
    let mut v30535: u8 = v30534 as u8;
    let mut v30536: u8 = (v30535 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v30537: u8 = (v30536 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v30538: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v30539: u8 = v30538 as u8;
    let mut v30540: u8 = (v30539 as u64
        & 31 as u64 as u64) as u8;
    let mut v30541: u8 = (v30537 as u64 >> v30540 as i32)
        as u8;
    let mut v30542: u64 = v30515 << 3 as u64;
    let mut v30543: u64 = v30542.wrapping_add((*s).v84);
    let mut v30544: u64 = profile_read((*s).ctx, v30543, 8 as u64);
    let mut v30545: u8 = ((v30541 as u64) << 1 as u64)
        as u8;
    let mut v30546: u8 = v30527 as u8;
    let mut v30547: u8 = (v30546 as u64
        ^ 1 as u64 as u64) as u8;
    let mut v30548: u8 = (v30545 as u64
        & 20 as u64 as u64) as u8;
    let mut v30549: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v30550: u8 = v30549 as u8;
    let mut v30551: u8 = (v30550 as u64
        & 31 as u64 as u64) as u8;
    let mut v30552: u8 = ((v30547 as u64) << v30551 as i32)
        as u8;
    let mut v30553: u8 = ((v30552 as u64) << 1 as u64)
        as u8;
    let mut v30554: u8 = (v30553 as u64
        & 100 as u64 as u64) as u8;
    let mut v30555: u64 = v30544
        .wrapping_add(18446744072017982486 as u64 as u64);
    let mut v30556: u64 = profile_read((*s).ctx, v30555, 4 as u64);
    let mut v30557: u32 = v30556 as u32;
    let mut v30558: u32 = (v30557 as u64
        ^ 2885863647 as u64 as u64) as u32;
    let mut v30559: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v30560: u32 = v30559 as u32;
    let mut v30561: u32 = (v30558 as u64 & v30560 as u64) as u32;
    let mut v30562: u32 = ((v30561 as u64) << 1 as u64)
        as u32;
    let mut v30563: u32 = (v30562 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v30564: u32 = (v30561 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v30565: u32 = (v30564 as u64).wrapping_sub(v30563 as u64)
        as u32;
    let mut v30566: u8 = (v30541 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v30567: u8 = (v30566 as u64).wrapping_sub(v30548 as u64)
        as u8;
    let mut v30568: u8 = (v30552 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v30569: u8 = (v30568 as u64).wrapping_sub(v30554 as u64)
        as u8;
    let mut v30570: u32 = (v30565 as u64 >> 1 as u64)
        as u32;
    let mut v30571: u8 = (v30569 as u64 ^ v30567 as u64) as u8;
    let mut v30572: u8 = (v30571 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v30573: u8 = (v30572 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v30574: u32 = v30573 as u32;
    let mut v30575: u64 = v30573 as u64;
    let mut v30576: u32 = (v30574 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v30577: u32 = ((v30574 as u64) << 1 as u64)
        as u32;
    let mut v30578: u32 = (v30577 as u64
        & 500 as u64 as u64) as u32;
    let mut v30579: u32 = (v30576 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v30580: u32 = (v30579 as u64).wrapping_add(v30578 as u64)
        as u32;
    let mut v30581: u64 = v30580 as u64;
    let mut v30582: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30583: u32 = (v30570 as u64 ^ v30557 as u64) as u32;
    let mut v30584: u32 = (v30583 as u64
        ^ 2724497079 as u64 as u64) as u32;
    let mut v30585: u64 = v30575 << 2 as u64;
    let mut v30586: u64 = v30585.wrapping_add(v30582);
    profile_write((*s).ctx, v30586, 4 as u64, v30581);
    let mut v30588: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v30589: u32 = v30588 as u32;
    let mut v30590: u32 = (v30584 as u64 & v30589 as u64) as u32;
    let mut v30591: u32 = ((v30590 as u64) << 1 as u64)
        as u32;
    let mut v30592: u32 = (v30591 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v30593: u32 = (v30590 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v30594: u32 = (v30593 as u64).wrapping_sub(v30592 as u64)
        as u32;
    let mut v30595: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v30596: u32 = v30595 as u32;
    let mut v30597: u32 = (v30584 as u64 & v30596 as u64) as u32;
    let mut v30598: u32 = ((v30597 as u64) << 1 as u64)
        as u32;
    let mut v30599: u32 = (v30598 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v30600: u32 = (v30597 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v30601: u32 = (v30600 as u64).wrapping_sub(v30599 as u64)
        as u32;
    let mut v30602: u32 = (v30594 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v30603: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v30604: u32 = v30603 as u32;
    let mut v30605: u32 = (v30604 as u64
        & 31 as u64 as u64) as u32;
    let mut v30606: u32 = ((v30602 as u64) << v30605) as u32;
    let mut v30607: u32 = ((v30606 as u64) << 1 as u64)
        as u32;
    let mut v30608: u32 = (v30607 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v30609: u32 = (v30601 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v30610: u32 = (v30606 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v30611: u32 = (v30610 as u64).wrapping_sub(v30608 as u64)
        as u32;
    let mut v30612: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v30613: u32 = v30612 as u32;
    let mut v30614: u32 = (v30613 as u64
        & 31 as u64 as u64) as u32;
    let mut v30615: u32 = (v30609 as u64 >> v30614) as u32;
    let mut v30616: u32 = ((v30615 as u64) << 1 as u64)
        as u32;
    let mut v30617: u32 = (v30616 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v30618: u32 = (v30615 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v30619: u32 = (v30618 as u64).wrapping_sub(v30617 as u64)
        as u32;
    let mut v30620: u32 = (v30619 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v30621: u32 = (v30611 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v30622: u32 = (v30621 as u64 | v30620 as u64) as u32;
    let mut v30623: u32 = ((v30622 as u64) << 1 as u64)
        as u32;
    let mut v30624: u32 = (v30623 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v30625: u32 = (v30622 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v30626: u32 = (v30625 as u64).wrapping_sub(v30624 as u64)
        as u32;
    let mut v30627: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v30628: u64 = v30627 ^ (*s).v14059;
    let mut v30629: u32 = v30628 as u32;
    let mut v30630: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30631: u64 = v30585.wrapping_add(v30630);
    let mut v30632: u64 = profile_read((*s).ctx, v30631, 1 as u64);
    let mut v30633: u32 = (v30626 as u64 ^ v30629 as u64) as u32;
    let mut v30634: u32 = (v30633 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v30635: u64 = v30634 as u64;
    let mut v30636: u64 = v30632 << 2 as u64;
    let mut v30637: u64 = v30636 & 1020 as u64 as u64;
    let mut v30638: u64 = v30637.wrapping_add(v30630);
    profile_write((*s).ctx, v30638, 4 as u64, v30635);
    let mut v30640: u64 = (*s)
        .v14058
        .wrapping_add(680 as u64 as u64);
    let mut v30641: u64 = profile_read((*s).ctx, v30640, 4 as u64);
    let mut v30642: u64 = v30641 ^ (*s).v14157;
    let mut v30643: u32 = v30642 as u32;
    let mut v30644: u32 = (v30643 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v30645: u64 = v30644 as u64;
    let mut v30646: u64 = v30505
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v30646);
    let mut v30648: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v30649: u32 = (v30511 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v30650: u64 = v30585.wrapping_add(v30648);
    profile_write((*s).ctx, v30650, 4 as u64, v30645);
    let mut v30652: u64 = v30649 as i32 as u64;
    let mut v30653: u64 = v30652 << 2 as u64;
    let mut v30654: u64 = v30653.wrapping_add((*s).v61);
    let mut v30655: u64 = profile_read((*s).ctx, v30654, 4 as u64);
    let mut v30656: u64 = v30655
        & 4294967295 as u64 as u64;
    let mut v30657: u8 = ((v30656 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v30657 != 0 {
        return 129 as u32
    } else {
        (*s).v68 = 190858 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_129(mut s: *mut forward_state) -> u32 {
    let mut v30659: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v30660: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v30661: u32 = v30660 as u32;
    let mut v30662: u32 = (v30661 as u64
        & 109 as u64 as u64) as u32;
    let mut v30663: u32 = ((v30661 as u64) << 1 as u64)
        as u32;
    let mut v30664: u32 = (v30663 as u64
        & 26 as u64 as u64) as u32;
    let mut v30665: u32 = v30659 as u32;
    let mut v30666: u32 = (v30665 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v30667: u32 = (v30662 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v30668: u32 = (v30667 as u64).wrapping_sub(v30664 as u64)
        as u32;
    let mut v30669: u64 = v30666 as i32 as u64;
    let mut v30670: u32 = (v30668 as u64 >> 1 as u64)
        as u32;
    let mut v30671: u32 = (v30670 as u64
        & 127 as u64 as u64) as u32;
    let mut v30672: u32 = (v30671 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v30673: u32 = ((v30672 as u64) << 1 as u64)
        as u32;
    let mut v30674: u32 = (v30673 as u64
        & 96 as u64 as u64) as u32;
    let mut v30675: u32 = (v30672 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v30676: u32 = (v30675 as u64).wrapping_sub(v30674 as u64)
        as u32;
    let mut v30677: u32 = (v30676 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v30678: u32 = ((v30677 as u64) << 1 as u64)
        as u32;
    let mut v30679: u32 = (v30678 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v30680: u32 = (v30677 as u64).wrapping_sub(v30679 as u64)
        as u32;
    let mut v30681: u32 = (v30680 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v30682: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v30683: u32 = v30682 as u32;
    let mut v30684: u32 = (v30681 as u64 & v30683 as u64) as u32;
    let mut v30685: u32 = ((v30684 as u64) << 1 as u64)
        as u32;
    let mut v30686: u32 = (v30685 as u64
        & 206 as u64 as u64) as u32;
    let mut v30687: u32 = (v30684 as u64).wrapping_sub(v30686 as u64)
        as u32;
    let mut v30688: u8 = v30687 as u8;
    let mut v30689: u8 = (v30688 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v30690: u8 = (v30689 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v30691: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v30692: u8 = v30691 as u8;
    let mut v30693: u8 = (v30692 as u64
        & 31 as u64 as u64) as u8;
    let mut v30694: u8 = (v30690 as u64 >> v30693 as i32)
        as u8;
    let mut v30695: u64 = v30669 << 3 as u64;
    let mut v30696: u64 = v30695.wrapping_add((*s).v84);
    let mut v30697: u64 = profile_read((*s).ctx, v30696, 8 as u64);
    let mut v30698: u8 = ((v30694 as u64) << 1 as u64)
        as u8;
    let mut v30699: u8 = v30681 as u8;
    let mut v30700: u8 = (v30698 as u64
        & 20 as u64 as u64) as u8;
    let mut v30701: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v30702: u8 = v30701 as u8;
    let mut v30703: u8 = (v30702 as u64
        & 31 as u64 as u64) as u8;
    let mut v30704: u8 = ((v30699 as u64) << v30703 as i32)
        as u8;
    let mut v30705: u8 = ((v30704 as u64) << 1 as u64)
        as u8;
    let mut v30706: u8 = (v30705 as u64
        & 100 as u64 as u64) as u8;
    let mut v30707: u64 = v30697
        .wrapping_add(18446744072017982482 as u64 as u64);
    let mut v30708: u64 = profile_read((*s).ctx, v30707, 4 as u64);
    let mut v30709: u32 = v30708 as u32;
    let mut v30710: u32 = (v30709 as u64
        ^ 2885863646 as u64 as u64) as u32;
    let mut v30711: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v30712: u32 = v30711 as u32;
    let mut v30713: u32 = (v30710 as u64 & v30712 as u64) as u32;
    let mut v30714: u32 = ((v30713 as u64) << 1 as u64)
        as u32;
    let mut v30715: u32 = (v30714 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v30716: u32 = (v30713 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v30717: u32 = (v30716 as u64).wrapping_sub(v30715 as u64)
        as u32;
    let mut v30718: u8 = (v30694 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v30719: u8 = (v30718 as u64).wrapping_sub(v30700 as u64)
        as u8;
    let mut v30720: u8 = (v30704 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v30721: u8 = (v30720 as u64).wrapping_sub(v30706 as u64)
        as u8;
    let mut v30722: u32 = (v30717 as u64 >> 1 as u64)
        as u32;
    let mut v30723: u8 = (v30721 as u64 ^ v30719 as u64) as u8;
    let mut v30724: u8 = (v30723 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v30725: u8 = (v30724 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v30726: u32 = v30725 as u32;
    let mut v30727: u64 = v30725 as u64;
    let mut v30728: u32 = (v30726 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v30729: u32 = ((v30726 as u64) << 1 as u64)
        as u32;
    let mut v30730: u32 = (v30729 as u64
        & 500 as u64 as u64) as u32;
    let mut v30731: u32 = (v30728 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v30732: u32 = (v30731 as u64).wrapping_add(v30730 as u64)
        as u32;
    let mut v30733: u64 = v30732 as u64;
    let mut v30734: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30735: u32 = (v30722 as u64 ^ v30709 as u64) as u32;
    let mut v30736: u32 = (v30735 as u64
        ^ 2724497078 as u64 as u64) as u32;
    let mut v30737: u64 = v30727 << 2 as u64;
    let mut v30738: u64 = v30737.wrapping_add(v30734);
    profile_write((*s).ctx, v30738, 4 as u64, v30733);
    let mut v30740: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v30741: u32 = v30740 as u32;
    let mut v30742: u32 = (v30736 as u64 & v30741 as u64) as u32;
    let mut v30743: u32 = ((v30742 as u64) << 1 as u64)
        as u32;
    let mut v30744: u32 = (v30743 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v30745: u32 = (v30742 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v30746: u32 = (v30745 as u64).wrapping_sub(v30744 as u64)
        as u32;
    let mut v30747: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v30748: u32 = v30747 as u32;
    let mut v30749: u32 = (v30736 as u64 & v30748 as u64) as u32;
    let mut v30750: u32 = ((v30749 as u64) << 1 as u64)
        as u32;
    let mut v30751: u32 = (v30750 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v30752: u32 = (v30749 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v30753: u32 = (v30752 as u64).wrapping_sub(v30751 as u64)
        as u32;
    let mut v30754: u32 = (v30746 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v30755: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v30756: u32 = v30755 as u32;
    let mut v30757: u32 = (v30756 as u64
        & 31 as u64 as u64) as u32;
    let mut v30758: u32 = ((v30754 as u64) << v30757) as u32;
    let mut v30759: u32 = ((v30758 as u64) << 1 as u64)
        as u32;
    let mut v30760: u32 = (v30759 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v30761: u32 = (v30753 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v30762: u32 = (v30758 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v30763: u32 = (v30762 as u64).wrapping_sub(v30760 as u64)
        as u32;
    let mut v30764: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v30765: u32 = v30764 as u32;
    let mut v30766: u32 = (v30765 as u64
        & 31 as u64 as u64) as u32;
    let mut v30767: u32 = (v30761 as u64 >> v30766) as u32;
    let mut v30768: u32 = ((v30767 as u64) << 1 as u64)
        as u32;
    let mut v30769: u32 = (v30768 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v30770: u32 = (v30767 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v30771: u32 = (v30770 as u64).wrapping_sub(v30769 as u64)
        as u32;
    let mut v30772: u32 = (v30771 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v30773: u32 = (v30763 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v30774: u32 = (v30773 as u64 | v30772 as u64) as u32;
    let mut v30775: u32 = ((v30774 as u64) << 1 as u64)
        as u32;
    let mut v30776: u32 = (v30775 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v30777: u32 = (v30774 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v30778: u32 = (v30777 as u64).wrapping_sub(v30776 as u64)
        as u32;
    let mut v30779: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v30780: u64 = v30779 ^ (*s).v14059;
    let mut v30781: u32 = v30780 as u32;
    let mut v30782: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30783: u64 = v30737.wrapping_add(v30782);
    let mut v30784: u64 = profile_read((*s).ctx, v30783, 1 as u64);
    let mut v30785: u32 = (v30778 as u64 ^ v30781 as u64) as u32;
    let mut v30786: u32 = (v30785 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v30787: u64 = v30786 as u64;
    let mut v30788: u64 = v30784 << 2 as u64;
    let mut v30789: u64 = v30788 & 1020 as u64 as u64;
    let mut v30790: u64 = v30789.wrapping_add(v30782);
    profile_write((*s).ctx, v30790, 4 as u64, v30787);
    let mut v30792: u64 = (*s)
        .v14058
        .wrapping_add(684 as u64 as u64);
    let mut v30793: u64 = profile_read((*s).ctx, v30792, 4 as u64);
    let mut v30794: u64 = v30793 ^ (*s).v14157;
    let mut v30795: u32 = v30794 as u32;
    let mut v30796: u32 = (v30795 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v30797: u64 = v30796 as u64;
    let mut v30798: u64 = v30659
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v30798);
    let mut v30800: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v30801: u32 = (v30665 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v30802: u64 = v30737.wrapping_add(v30800);
    profile_write((*s).ctx, v30802, 4 as u64, v30797);
    let mut v30804: u64 = v30801 as i32 as u64;
    let mut v30805: u64 = v30804 << 2 as u64;
    let mut v30806: u64 = v30805.wrapping_add((*s).v61);
    let mut v30807: u64 = profile_read((*s).ctx, v30806, 4 as u64);
    let mut v30808: u64 = v30807
        & 4294967295 as u64 as u64;
    let mut v30809: u8 = ((v30808 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v30809 != 0 {
        return 130 as u32
    } else {
        (*s).v68 = 191010 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_130(mut s: *mut forward_state) -> u32 {
    let mut v30811: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v30812: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v30813: u32 = v30812 as u32;
    let mut v30814: u32 = (v30813 as u64
        & 110 as u64 as u64) as u32;
    let mut v30815: u32 = ((v30813 as u64) << 1 as u64)
        as u32;
    let mut v30816: u32 = (v30815 as u64
        & 24 as u64 as u64) as u32;
    let mut v30817: u32 = v30811 as u32;
    let mut v30818: u32 = (v30817 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v30819: u32 = (v30814 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v30820: u32 = (v30819 as u64).wrapping_sub(v30816 as u64)
        as u32;
    let mut v30821: u64 = v30818 as i32 as u64;
    let mut v30822: u32 = (v30820 as u64 >> 1 as u64)
        as u32;
    let mut v30823: u32 = (v30822 as u64
        & 127 as u64 as u64) as u32;
    let mut v30824: u32 = (v30823 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v30825: u32 = ((v30824 as u64) << 1 as u64)
        as u32;
    let mut v30826: u32 = (v30825 as u64
        & 96 as u64 as u64) as u32;
    let mut v30827: u32 = (v30824 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v30828: u32 = (v30827 as u64).wrapping_sub(v30826 as u64)
        as u32;
    let mut v30829: u32 = (v30828 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v30830: u32 = ((v30829 as u64) << 1 as u64)
        as u32;
    let mut v30831: u32 = (v30830 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v30832: u32 = (v30829 as u64).wrapping_sub(v30831 as u64)
        as u32;
    let mut v30833: u32 = (v30832 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v30834: u32 = (v30833 as u64
        ^ 428247043 as u64 as u64) as u32;
    let mut v30835: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v30836: u32 = v30835 as u32;
    let mut v30837: u32 = (v30834 as u64 & v30836 as u64) as u32;
    let mut v30838: u32 = ((v30837 as u64) << 1 as u64)
        as u32;
    let mut v30839: u32 = (v30838 as u64
        & 206 as u64 as u64) as u32;
    let mut v30840: u32 = (v30837 as u64).wrapping_sub(v30839 as u64)
        as u32;
    let mut v30841: u8 = v30840 as u8;
    let mut v30842: u8 = (v30841 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v30843: u8 = (v30842 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v30844: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v30845: u8 = v30844 as u8;
    let mut v30846: u8 = (v30845 as u64
        & 31 as u64 as u64) as u8;
    let mut v30847: u8 = (v30843 as u64 >> v30846 as i32)
        as u8;
    let mut v30848: u64 = v30821 << 3 as u64;
    let mut v30849: u64 = v30848.wrapping_add((*s).v84);
    let mut v30850: u64 = profile_read((*s).ctx, v30849, 8 as u64);
    let mut v30851: u8 = ((v30847 as u64) << 1 as u64)
        as u8;
    let mut v30852: u8 = v30833 as u8;
    let mut v30853: u8 = (v30852 as u64
        ^ 3 as u64 as u64) as u8;
    let mut v30854: u8 = (v30851 as u64
        & 20 as u64 as u64) as u8;
    let mut v30855: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v30856: u8 = v30855 as u8;
    let mut v30857: u8 = (v30856 as u64
        & 31 as u64 as u64) as u8;
    let mut v30858: u8 = ((v30853 as u64) << v30857 as i32)
        as u8;
    let mut v30859: u8 = ((v30858 as u64) << 1 as u64)
        as u8;
    let mut v30860: u8 = (v30859 as u64
        & 100 as u64 as u64) as u8;
    let mut v30861: u64 = v30850
        .wrapping_add(18446744072017982478 as u64 as u64);
    let mut v30862: u64 = profile_read((*s).ctx, v30861, 4 as u64);
    let mut v30863: u32 = v30862 as u32;
    let mut v30864: u32 = (v30863 as u64
        ^ 2885863645 as u64 as u64) as u32;
    let mut v30865: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v30866: u32 = v30865 as u32;
    let mut v30867: u32 = (v30864 as u64 & v30866 as u64) as u32;
    let mut v30868: u32 = ((v30867 as u64) << 1 as u64)
        as u32;
    let mut v30869: u32 = (v30868 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v30870: u32 = (v30867 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v30871: u32 = (v30870 as u64).wrapping_sub(v30869 as u64)
        as u32;
    let mut v30872: u8 = (v30847 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v30873: u8 = (v30872 as u64).wrapping_sub(v30854 as u64)
        as u8;
    let mut v30874: u8 = (v30858 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v30875: u8 = (v30874 as u64).wrapping_sub(v30860 as u64)
        as u8;
    let mut v30876: u32 = (v30871 as u64 >> 1 as u64)
        as u32;
    let mut v30877: u8 = (v30875 as u64 ^ v30873 as u64) as u8;
    let mut v30878: u8 = (v30877 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v30879: u8 = (v30878 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v30880: u32 = v30879 as u32;
    let mut v30881: u64 = v30879 as u64;
    let mut v30882: u32 = (v30880 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v30883: u32 = ((v30880 as u64) << 1 as u64)
        as u32;
    let mut v30884: u32 = (v30883 as u64
        & 500 as u64 as u64) as u32;
    let mut v30885: u32 = (v30882 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v30886: u32 = (v30885 as u64).wrapping_add(v30884 as u64)
        as u32;
    let mut v30887: u64 = v30886 as u64;
    let mut v30888: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30889: u32 = (v30876 as u64 ^ v30863 as u64) as u32;
    let mut v30890: u32 = (v30889 as u64
        ^ 2724497077 as u64 as u64) as u32;
    let mut v30891: u64 = v30881 << 2 as u64;
    let mut v30892: u64 = v30891.wrapping_add(v30888);
    profile_write((*s).ctx, v30892, 4 as u64, v30887);
    let mut v30894: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v30895: u32 = v30894 as u32;
    let mut v30896: u32 = (v30890 as u64 & v30895 as u64) as u32;
    let mut v30897: u32 = ((v30896 as u64) << 1 as u64)
        as u32;
    let mut v30898: u32 = (v30897 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v30899: u32 = (v30896 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v30900: u32 = (v30899 as u64).wrapping_sub(v30898 as u64)
        as u32;
    let mut v30901: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v30902: u32 = v30901 as u32;
    let mut v30903: u32 = (v30890 as u64 & v30902 as u64) as u32;
    let mut v30904: u32 = ((v30903 as u64) << 1 as u64)
        as u32;
    let mut v30905: u32 = (v30904 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v30906: u32 = (v30903 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v30907: u32 = (v30906 as u64).wrapping_sub(v30905 as u64)
        as u32;
    let mut v30908: u32 = (v30900 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v30909: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v30910: u32 = v30909 as u32;
    let mut v30911: u32 = (v30910 as u64
        & 31 as u64 as u64) as u32;
    let mut v30912: u32 = ((v30908 as u64) << v30911) as u32;
    let mut v30913: u32 = ((v30912 as u64) << 1 as u64)
        as u32;
    let mut v30914: u32 = (v30913 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v30915: u32 = (v30907 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v30916: u32 = (v30912 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v30917: u32 = (v30916 as u64).wrapping_sub(v30914 as u64)
        as u32;
    let mut v30918: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v30919: u32 = v30918 as u32;
    let mut v30920: u32 = (v30919 as u64
        & 31 as u64 as u64) as u32;
    let mut v30921: u32 = (v30915 as u64 >> v30920) as u32;
    let mut v30922: u32 = ((v30921 as u64) << 1 as u64)
        as u32;
    let mut v30923: u32 = (v30922 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v30924: u32 = (v30921 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v30925: u32 = (v30924 as u64).wrapping_sub(v30923 as u64)
        as u32;
    let mut v30926: u32 = (v30925 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v30927: u32 = (v30917 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v30928: u32 = (v30927 as u64 | v30926 as u64) as u32;
    let mut v30929: u32 = ((v30928 as u64) << 1 as u64)
        as u32;
    let mut v30930: u32 = (v30929 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v30931: u32 = (v30928 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v30932: u32 = (v30931 as u64).wrapping_sub(v30930 as u64)
        as u32;
    let mut v30933: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v30934: u64 = v30933 ^ (*s).v14059;
    let mut v30935: u32 = v30934 as u32;
    let mut v30936: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v30937: u64 = v30891.wrapping_add(v30936);
    let mut v30938: u64 = profile_read((*s).ctx, v30937, 1 as u64);
    let mut v30939: u32 = (v30932 as u64 ^ v30935 as u64) as u32;
    let mut v30940: u32 = (v30939 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v30941: u64 = v30940 as u64;
    let mut v30942: u64 = v30938 << 2 as u64;
    let mut v30943: u64 = v30942 & 1020 as u64 as u64;
    let mut v30944: u64 = v30943.wrapping_add(v30936);
    profile_write((*s).ctx, v30944, 4 as u64, v30941);
    let mut v30946: u64 = (*s)
        .v14058
        .wrapping_add(672 as u64 as u64);
    let mut v30947: u64 = profile_read((*s).ctx, v30946, 4 as u64);
    let mut v30948: u64 = v30947 ^ (*s).v14157;
    let mut v30949: u32 = v30948 as u32;
    let mut v30950: u32 = (v30949 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v30951: u64 = v30950 as u64;
    let mut v30952: u64 = v30811
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v30952);
    let mut v30954: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v30955: u32 = (v30817 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v30956: u64 = v30891.wrapping_add(v30954);
    profile_write((*s).ctx, v30956, 4 as u64, v30951);
    let mut v30958: u64 = v30955 as i32 as u64;
    let mut v30959: u64 = v30958 << 2 as u64;
    let mut v30960: u64 = v30959.wrapping_add((*s).v61);
    let mut v30961: u64 = profile_read((*s).ctx, v30960, 4 as u64);
    let mut v30962: u64 = v30961
        & 4294967295 as u64 as u64;
    let mut v30963: u8 = ((v30962 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v30963 != 0 {
        return 131 as u32
    } else {
        (*s).v68 = 191162 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_131(mut s: *mut forward_state) -> u32 {
    let mut v30965: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v30966: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v30967: u32 = v30966 as u32;
    let mut v30968: u32 = (v30967 as u64
        & 111 as u64 as u64) as u32;
    let mut v30969: u32 = ((v30967 as u64) << 1 as u64)
        as u32;
    let mut v30970: u32 = (v30969 as u64
        & 26 as u64 as u64) as u32;
    let mut v30971: u32 = v30965 as u32;
    let mut v30972: u32 = (v30971 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v30973: u32 = (v30968 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v30974: u32 = (v30973 as u64).wrapping_sub(v30970 as u64)
        as u32;
    let mut v30975: u64 = v30972 as i32 as u64;
    let mut v30976: u32 = (v30974 as u64 >> 1 as u64)
        as u32;
    let mut v30977: u32 = (v30976 as u64
        & 127 as u64 as u64) as u32;
    let mut v30978: u32 = (v30977 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v30979: u32 = ((v30978 as u64) << 1 as u64)
        as u32;
    let mut v30980: u32 = (v30979 as u64
        & 96 as u64 as u64) as u32;
    let mut v30981: u32 = (v30978 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v30982: u32 = (v30981 as u64).wrapping_sub(v30980 as u64)
        as u32;
    let mut v30983: u32 = (v30982 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v30984: u32 = ((v30983 as u64) << 1 as u64)
        as u32;
    let mut v30985: u32 = (v30984 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v30986: u32 = (v30983 as u64).wrapping_sub(v30985 as u64)
        as u32;
    let mut v30987: u32 = (v30986 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v30988: u32 = (v30987 as u64
        ^ 428247042 as u64 as u64) as u32;
    let mut v30989: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v30990: u32 = v30989 as u32;
    let mut v30991: u32 = (v30988 as u64 & v30990 as u64) as u32;
    let mut v30992: u32 = ((v30991 as u64) << 1 as u64)
        as u32;
    let mut v30993: u32 = (v30992 as u64
        & 206 as u64 as u64) as u32;
    let mut v30994: u32 = (v30991 as u64).wrapping_sub(v30993 as u64)
        as u32;
    let mut v30995: u8 = v30994 as u8;
    let mut v30996: u8 = (v30995 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v30997: u8 = (v30996 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v30998: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v30999: u8 = v30998 as u8;
    let mut v31000: u8 = (v30999 as u64
        & 31 as u64 as u64) as u8;
    let mut v31001: u8 = (v30997 as u64 >> v31000 as i32)
        as u8;
    let mut v31002: u64 = v30975 << 3 as u64;
    let mut v31003: u64 = v31002.wrapping_add((*s).v84);
    let mut v31004: u64 = profile_read((*s).ctx, v31003, 8 as u64);
    let mut v31005: u8 = ((v31001 as u64) << 1 as u64)
        as u8;
    let mut v31006: u8 = v30987 as u8;
    let mut v31007: u8 = (v31006 as u64
        ^ 2 as u64 as u64) as u8;
    let mut v31008: u8 = (v31005 as u64
        & 20 as u64 as u64) as u8;
    let mut v31009: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v31010: u8 = v31009 as u8;
    let mut v31011: u8 = (v31010 as u64
        & 31 as u64 as u64) as u8;
    let mut v31012: u8 = ((v31007 as u64) << v31011 as i32)
        as u8;
    let mut v31013: u8 = ((v31012 as u64) << 1 as u64)
        as u8;
    let mut v31014: u8 = (v31013 as u64
        & 100 as u64 as u64) as u8;
    let mut v31015: u64 = v31004
        .wrapping_add(18446744072017982474 as u64 as u64);
    let mut v31016: u64 = profile_read((*s).ctx, v31015, 4 as u64);
    let mut v31017: u32 = v31016 as u32;
    let mut v31018: u32 = (v31017 as u64
        ^ 2885863644 as u64 as u64) as u32;
    let mut v31019: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v31020: u32 = v31019 as u32;
    let mut v31021: u32 = (v31018 as u64 & v31020 as u64) as u32;
    let mut v31022: u32 = ((v31021 as u64) << 1 as u64)
        as u32;
    let mut v31023: u32 = (v31022 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v31024: u32 = (v31021 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v31025: u32 = (v31024 as u64).wrapping_sub(v31023 as u64)
        as u32;
    let mut v31026: u8 = (v31001 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v31027: u8 = (v31026 as u64).wrapping_sub(v31008 as u64)
        as u8;
    let mut v31028: u8 = (v31012 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v31029: u8 = (v31028 as u64).wrapping_sub(v31014 as u64)
        as u8;
    let mut v31030: u32 = (v31025 as u64 >> 1 as u64)
        as u32;
    let mut v31031: u8 = (v31029 as u64 ^ v31027 as u64) as u8;
    let mut v31032: u8 = (v31031 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v31033: u8 = (v31032 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v31034: u32 = v31033 as u32;
    let mut v31035: u64 = v31033 as u64;
    let mut v31036: u32 = (v31034 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v31037: u32 = ((v31034 as u64) << 1 as u64)
        as u32;
    let mut v31038: u32 = (v31037 as u64
        & 500 as u64 as u64) as u32;
    let mut v31039: u32 = (v31036 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v31040: u32 = (v31039 as u64).wrapping_add(v31038 as u64)
        as u32;
    let mut v31041: u64 = v31040 as u64;
    let mut v31042: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31043: u32 = (v31030 as u64 ^ v31017 as u64) as u32;
    let mut v31044: u32 = (v31043 as u64
        ^ 2724497076 as u64 as u64) as u32;
    let mut v31045: u64 = v31035 << 2 as u64;
    let mut v31046: u64 = v31045.wrapping_add(v31042);
    profile_write((*s).ctx, v31046, 4 as u64, v31041);
    let mut v31048: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v31049: u32 = v31048 as u32;
    let mut v31050: u32 = (v31044 as u64 & v31049 as u64) as u32;
    let mut v31051: u32 = ((v31050 as u64) << 1 as u64)
        as u32;
    let mut v31052: u32 = (v31051 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v31053: u32 = (v31050 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v31054: u32 = (v31053 as u64).wrapping_sub(v31052 as u64)
        as u32;
    let mut v31055: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v31056: u32 = v31055 as u32;
    let mut v31057: u32 = (v31044 as u64 & v31056 as u64) as u32;
    let mut v31058: u32 = ((v31057 as u64) << 1 as u64)
        as u32;
    let mut v31059: u32 = (v31058 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v31060: u32 = (v31057 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v31061: u32 = (v31060 as u64).wrapping_sub(v31059 as u64)
        as u32;
    let mut v31062: u32 = (v31054 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v31063: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v31064: u32 = v31063 as u32;
    let mut v31065: u32 = (v31064 as u64
        & 31 as u64 as u64) as u32;
    let mut v31066: u32 = ((v31062 as u64) << v31065) as u32;
    let mut v31067: u32 = ((v31066 as u64) << 1 as u64)
        as u32;
    let mut v31068: u32 = (v31067 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v31069: u32 = (v31061 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v31070: u32 = (v31066 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v31071: u32 = (v31070 as u64).wrapping_sub(v31068 as u64)
        as u32;
    let mut v31072: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v31073: u32 = v31072 as u32;
    let mut v31074: u32 = (v31073 as u64
        & 31 as u64 as u64) as u32;
    let mut v31075: u32 = (v31069 as u64 >> v31074) as u32;
    let mut v31076: u32 = ((v31075 as u64) << 1 as u64)
        as u32;
    let mut v31077: u32 = (v31076 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v31078: u32 = (v31075 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v31079: u32 = (v31078 as u64).wrapping_sub(v31077 as u64)
        as u32;
    let mut v31080: u32 = (v31079 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v31081: u32 = (v31071 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v31082: u32 = (v31081 as u64 | v31080 as u64) as u32;
    let mut v31083: u32 = ((v31082 as u64) << 1 as u64)
        as u32;
    let mut v31084: u32 = (v31083 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v31085: u32 = (v31082 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v31086: u32 = (v31085 as u64).wrapping_sub(v31084 as u64)
        as u32;
    let mut v31087: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v31088: u64 = v31087 ^ (*s).v14059;
    let mut v31089: u32 = v31088 as u32;
    let mut v31090: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31091: u64 = v31045.wrapping_add(v31090);
    let mut v31092: u64 = profile_read((*s).ctx, v31091, 1 as u64);
    let mut v31093: u32 = (v31086 as u64 ^ v31089 as u64) as u32;
    let mut v31094: u32 = (v31093 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v31095: u64 = v31094 as u64;
    let mut v31096: u64 = v31092 << 2 as u64;
    let mut v31097: u64 = v31096 & 1020 as u64 as u64;
    let mut v31098: u64 = v31097.wrapping_add(v31090);
    profile_write((*s).ctx, v31098, 4 as u64, v31095);
    let mut v31100: u64 = (*s)
        .v14058
        .wrapping_add(676 as u64 as u64);
    let mut v31101: u64 = profile_read((*s).ctx, v31100, 4 as u64);
    let mut v31102: u64 = v31101 ^ (*s).v14157;
    let mut v31103: u32 = v31102 as u32;
    let mut v31104: u32 = (v31103 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v31105: u64 = v31104 as u64;
    let mut v31106: u64 = v30965
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v31106);
    let mut v31108: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v31109: u32 = (v30971 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v31110: u64 = v31045.wrapping_add(v31108);
    profile_write((*s).ctx, v31110, 4 as u64, v31105);
    let mut v31112: u64 = v31109 as i32 as u64;
    let mut v31113: u64 = v31112 << 2 as u64;
    let mut v31114: u64 = v31113.wrapping_add((*s).v61);
    let mut v31115: u64 = profile_read((*s).ctx, v31114, 4 as u64);
    let mut v31116: u64 = v31115
        & 4294967295 as u64 as u64;
    let mut v31117: u8 = ((v31116 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v31117 != 0 {
        return 132 as u32
    } else {
        (*s).v68 = 191314 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_132(mut s: *mut forward_state) -> u32 {
    let mut v31119: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v31120: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v31121: u32 = v31120 as u32;
    let mut v31122: u32 = v31119 as u32;
    let mut v31123: u32 = (v31122 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v31124: u64 = v31123 as i32 as u64;
    let mut v31125: u32 = (v31121 as u64 >> 1 as u64)
        as u32;
    let mut v31126: u32 = (v31125 as u64
        & 56 as u64 as u64) as u32;
    let mut v31127: u32 = (v31126 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v31128: u32 = ((v31127 as u64) << 1 as u64)
        as u32;
    let mut v31129: u32 = (v31128 as u64
        & 96 as u64 as u64) as u32;
    let mut v31130: u32 = (v31127 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v31131: u32 = (v31130 as u64).wrapping_sub(v31129 as u64)
        as u32;
    let mut v31132: u32 = (v31131 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v31133: u32 = ((v31132 as u64) << 1 as u64)
        as u32;
    let mut v31134: u32 = (v31133 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v31135: u32 = (v31132 as u64).wrapping_sub(v31134 as u64)
        as u32;
    let mut v31136: u32 = (v31135 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v31137: u32 = (v31136 as u64
        ^ 428247069 as u64 as u64) as u32;
    let mut v31138: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v31139: u32 = v31138 as u32;
    let mut v31140: u32 = (v31137 as u64 & v31139 as u64) as u32;
    let mut v31141: u32 = ((v31140 as u64) << 1 as u64)
        as u32;
    let mut v31142: u32 = (v31141 as u64
        & 206 as u64 as u64) as u32;
    let mut v31143: u32 = (v31140 as u64).wrapping_sub(v31142 as u64)
        as u32;
    let mut v31144: u8 = v31143 as u8;
    let mut v31145: u8 = (v31144 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v31146: u8 = (v31145 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v31147: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v31148: u8 = v31147 as u8;
    let mut v31149: u8 = (v31148 as u64
        & 31 as u64 as u64) as u8;
    let mut v31150: u8 = (v31146 as u64 >> v31149 as i32)
        as u8;
    let mut v31151: u64 = v31124 << 3 as u64;
    let mut v31152: u64 = v31151.wrapping_add((*s).v84);
    let mut v31153: u64 = profile_read((*s).ctx, v31152, 8 as u64);
    let mut v31154: u8 = ((v31150 as u64) << 1 as u64)
        as u8;
    let mut v31155: u8 = v31136 as u8;
    let mut v31156: u8 = (v31155 as u64
        ^ 29 as u64 as u64) as u8;
    let mut v31157: u8 = (v31154 as u64
        & 20 as u64 as u64) as u8;
    let mut v31158: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v31159: u8 = v31158 as u8;
    let mut v31160: u8 = (v31159 as u64
        & 31 as u64 as u64) as u8;
    let mut v31161: u8 = ((v31156 as u64) << v31160 as i32)
        as u8;
    let mut v31162: u8 = ((v31161 as u64) << 1 as u64)
        as u8;
    let mut v31163: u8 = (v31162 as u64
        & 100 as u64 as u64) as u8;
    let mut v31164: u64 = v31153
        .wrapping_add(18446744072017982598 as u64 as u64);
    let mut v31165: u64 = profile_read((*s).ctx, v31164, 4 as u64);
    let mut v31166: u32 = v31165 as u32;
    let mut v31167: u32 = (v31166 as u64
        ^ 2885863619 as u64 as u64) as u32;
    let mut v31168: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v31169: u32 = v31168 as u32;
    let mut v31170: u32 = (v31167 as u64 & v31169 as u64) as u32;
    let mut v31171: u32 = ((v31170 as u64) << 1 as u64)
        as u32;
    let mut v31172: u32 = (v31171 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v31173: u32 = (v31170 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v31174: u32 = (v31173 as u64).wrapping_sub(v31172 as u64)
        as u32;
    let mut v31175: u8 = (v31150 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v31176: u8 = (v31175 as u64).wrapping_sub(v31157 as u64)
        as u8;
    let mut v31177: u8 = (v31161 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v31178: u8 = (v31177 as u64).wrapping_sub(v31163 as u64)
        as u8;
    let mut v31179: u32 = (v31174 as u64 >> 1 as u64)
        as u32;
    let mut v31180: u8 = (v31178 as u64 ^ v31176 as u64) as u8;
    let mut v31181: u8 = (v31180 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v31182: u8 = (v31181 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v31183: u32 = v31182 as u32;
    let mut v31184: u64 = v31182 as u64;
    let mut v31185: u32 = (v31183 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v31186: u32 = ((v31183 as u64) << 1 as u64)
        as u32;
    let mut v31187: u32 = (v31186 as u64
        & 500 as u64 as u64) as u32;
    let mut v31188: u32 = (v31185 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v31189: u32 = (v31188 as u64).wrapping_add(v31187 as u64)
        as u32;
    let mut v31190: u64 = v31189 as u64;
    let mut v31191: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31192: u32 = (v31179 as u64 ^ v31166 as u64) as u32;
    let mut v31193: u32 = (v31192 as u64
        ^ 2724497067 as u64 as u64) as u32;
    let mut v31194: u64 = v31184 << 2 as u64;
    let mut v31195: u64 = v31194.wrapping_add(v31191);
    profile_write((*s).ctx, v31195, 4 as u64, v31190);
    let mut v31197: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v31198: u32 = v31197 as u32;
    let mut v31199: u32 = (v31193 as u64 & v31198 as u64) as u32;
    let mut v31200: u32 = ((v31199 as u64) << 1 as u64)
        as u32;
    let mut v31201: u32 = (v31200 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v31202: u32 = (v31199 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v31203: u32 = (v31202 as u64).wrapping_sub(v31201 as u64)
        as u32;
    let mut v31204: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v31205: u32 = v31204 as u32;
    let mut v31206: u32 = (v31193 as u64 & v31205 as u64) as u32;
    let mut v31207: u32 = ((v31206 as u64) << 1 as u64)
        as u32;
    let mut v31208: u32 = (v31207 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v31209: u32 = (v31206 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v31210: u32 = (v31209 as u64).wrapping_sub(v31208 as u64)
        as u32;
    let mut v31211: u32 = (v31203 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v31212: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v31213: u32 = v31212 as u32;
    let mut v31214: u32 = (v31213 as u64
        & 31 as u64 as u64) as u32;
    let mut v31215: u32 = ((v31211 as u64) << v31214) as u32;
    let mut v31216: u32 = ((v31215 as u64) << 1 as u64)
        as u32;
    let mut v31217: u32 = (v31216 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v31218: u32 = (v31210 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v31219: u32 = (v31215 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v31220: u32 = (v31219 as u64).wrapping_sub(v31217 as u64)
        as u32;
    let mut v31221: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v31222: u32 = v31221 as u32;
    let mut v31223: u32 = (v31222 as u64
        & 31 as u64 as u64) as u32;
    let mut v31224: u32 = (v31218 as u64 >> v31223) as u32;
    let mut v31225: u32 = ((v31224 as u64) << 1 as u64)
        as u32;
    let mut v31226: u32 = (v31225 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v31227: u32 = (v31224 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v31228: u32 = (v31227 as u64).wrapping_sub(v31226 as u64)
        as u32;
    let mut v31229: u32 = (v31228 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v31230: u32 = (v31220 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v31231: u32 = (v31230 as u64 | v31229 as u64) as u32;
    let mut v31232: u32 = ((v31231 as u64) << 1 as u64)
        as u32;
    let mut v31233: u32 = (v31232 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v31234: u32 = (v31231 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v31235: u32 = (v31234 as u64).wrapping_sub(v31233 as u64)
        as u32;
    let mut v31236: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v31237: u64 = v31236 ^ (*s).v14059;
    let mut v31238: u32 = v31237 as u32;
    let mut v31239: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31240: u64 = v31194.wrapping_add(v31239);
    let mut v31241: u64 = profile_read((*s).ctx, v31240, 1 as u64);
    let mut v31242: u32 = (v31235 as u64 ^ v31238 as u64) as u32;
    let mut v31243: u32 = (v31242 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v31244: u64 = v31243 as u64;
    let mut v31245: u64 = v31241 << 2 as u64;
    let mut v31246: u64 = v31245 & 1020 as u64 as u64;
    let mut v31247: u64 = v31246.wrapping_add(v31239);
    profile_write((*s).ctx, v31247, 4 as u64, v31244);
    let mut v31249: u64 = (*s)
        .v14058
        .wrapping_add(728 as u64 as u64);
    let mut v31250: u64 = profile_read((*s).ctx, v31249, 4 as u64);
    let mut v31251: u64 = v31250 ^ (*s).v14157;
    let mut v31252: u32 = v31251 as u32;
    let mut v31253: u32 = (v31252 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v31254: u64 = v31253 as u64;
    let mut v31255: u64 = v31119
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v31255);
    let mut v31257: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v31258: u32 = (v31122 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v31259: u64 = v31194.wrapping_add(v31257);
    profile_write((*s).ctx, v31259, 4 as u64, v31254);
    let mut v31261: u64 = v31258 as i32 as u64;
    let mut v31262: u64 = v31261 << 2 as u64;
    let mut v31263: u64 = v31262.wrapping_add((*s).v61);
    let mut v31264: u64 = profile_read((*s).ctx, v31263, 4 as u64);
    let mut v31265: u64 = v31264
        & 4294967295 as u64 as u64;
    let mut v31266: u8 = ((v31265 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v31266 != 0 {
        return 133 as u32
    } else {
        (*s).v68 = 191466 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_133(mut s: *mut forward_state) -> u32 {
    let mut v31268: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v31269: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v31270: u32 = v31269 as u32;
    let mut v31271: u32 = (v31270 as u64
        & 113 as u64 as u64) as u32;
    let mut v31272: u32 = ((v31270 as u64) << 1 as u64)
        as u32;
    let mut v31273: u32 = (v31272 as u64
        & 2 as u64 as u64) as u32;
    let mut v31274: u32 = v31268 as u32;
    let mut v31275: u32 = (v31274 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v31276: u32 = (v31271 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v31277: u32 = (v31276 as u64).wrapping_sub(v31273 as u64)
        as u32;
    let mut v31278: u64 = v31275 as i32 as u64;
    let mut v31279: u32 = (v31277 as u64 >> 1 as u64)
        as u32;
    let mut v31280: u32 = (v31279 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v31281: u32 = ((v31280 as u64) << 1 as u64)
        as u32;
    let mut v31282: u32 = (v31281 as u64
        & 96 as u64 as u64) as u32;
    let mut v31283: u32 = (v31280 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v31284: u32 = (v31283 as u64).wrapping_sub(v31282 as u64)
        as u32;
    let mut v31285: u32 = (v31284 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v31286: u32 = ((v31285 as u64) << 1 as u64)
        as u32;
    let mut v31287: u32 = (v31286 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v31288: u32 = (v31285 as u64).wrapping_sub(v31287 as u64)
        as u32;
    let mut v31289: u32 = (v31288 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v31290: u32 = (v31289 as u64
        ^ 428247068 as u64 as u64) as u32;
    let mut v31291: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v31292: u32 = v31291 as u32;
    let mut v31293: u32 = (v31290 as u64 & v31292 as u64) as u32;
    let mut v31294: u32 = ((v31293 as u64) << 1 as u64)
        as u32;
    let mut v31295: u32 = (v31294 as u64
        & 206 as u64 as u64) as u32;
    let mut v31296: u32 = (v31293 as u64).wrapping_sub(v31295 as u64)
        as u32;
    let mut v31297: u8 = v31296 as u8;
    let mut v31298: u8 = (v31297 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v31299: u8 = (v31298 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v31300: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v31301: u8 = v31300 as u8;
    let mut v31302: u8 = (v31301 as u64
        & 31 as u64 as u64) as u8;
    let mut v31303: u8 = (v31299 as u64 >> v31302 as i32)
        as u8;
    let mut v31304: u64 = v31278 << 3 as u64;
    let mut v31305: u64 = v31304.wrapping_add((*s).v84);
    let mut v31306: u64 = profile_read((*s).ctx, v31305, 8 as u64);
    let mut v31307: u8 = ((v31303 as u64) << 1 as u64)
        as u8;
    let mut v31308: u8 = v31289 as u8;
    let mut v31309: u8 = (v31308 as u64
        ^ 28 as u64 as u64) as u8;
    let mut v31310: u8 = (v31307 as u64
        & 20 as u64 as u64) as u8;
    let mut v31311: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v31312: u8 = v31311 as u8;
    let mut v31313: u8 = (v31312 as u64
        & 31 as u64 as u64) as u8;
    let mut v31314: u8 = ((v31309 as u64) << v31313 as i32)
        as u8;
    let mut v31315: u8 = ((v31314 as u64) << 1 as u64)
        as u8;
    let mut v31316: u8 = (v31315 as u64
        & 100 as u64 as u64) as u8;
    let mut v31317: u64 = v31306
        .wrapping_add(18446744072017982594 as u64 as u64);
    let mut v31318: u64 = profile_read((*s).ctx, v31317, 4 as u64);
    let mut v31319: u32 = v31318 as u32;
    let mut v31320: u32 = (v31319 as u64
        ^ 2885863618 as u64 as u64) as u32;
    let mut v31321: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v31322: u32 = v31321 as u32;
    let mut v31323: u32 = (v31320 as u64 & v31322 as u64) as u32;
    let mut v31324: u32 = ((v31323 as u64) << 1 as u64)
        as u32;
    let mut v31325: u32 = (v31324 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v31326: u32 = (v31323 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v31327: u32 = (v31326 as u64).wrapping_sub(v31325 as u64)
        as u32;
    let mut v31328: u8 = (v31303 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v31329: u8 = (v31328 as u64).wrapping_sub(v31310 as u64)
        as u8;
    let mut v31330: u8 = (v31314 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v31331: u8 = (v31330 as u64).wrapping_sub(v31316 as u64)
        as u8;
    let mut v31332: u32 = (v31327 as u64 >> 1 as u64)
        as u32;
    let mut v31333: u8 = (v31331 as u64 ^ v31329 as u64) as u8;
    let mut v31334: u8 = (v31333 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v31335: u8 = (v31334 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v31336: u32 = v31335 as u32;
    let mut v31337: u64 = v31335 as u64;
    let mut v31338: u32 = (v31336 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v31339: u32 = ((v31336 as u64) << 1 as u64)
        as u32;
    let mut v31340: u32 = (v31339 as u64
        & 500 as u64 as u64) as u32;
    let mut v31341: u32 = (v31338 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v31342: u32 = (v31341 as u64).wrapping_add(v31340 as u64)
        as u32;
    let mut v31343: u64 = v31342 as u64;
    let mut v31344: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31345: u32 = (v31332 as u64 ^ v31319 as u64) as u32;
    let mut v31346: u32 = (v31345 as u64
        ^ 2724497066 as u64 as u64) as u32;
    let mut v31347: u64 = v31337 << 2 as u64;
    let mut v31348: u64 = v31347.wrapping_add(v31344);
    profile_write((*s).ctx, v31348, 4 as u64, v31343);
    let mut v31350: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v31351: u32 = v31350 as u32;
    let mut v31352: u32 = (v31346 as u64 & v31351 as u64) as u32;
    let mut v31353: u32 = ((v31352 as u64) << 1 as u64)
        as u32;
    let mut v31354: u32 = (v31353 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v31355: u32 = (v31352 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v31356: u32 = (v31355 as u64).wrapping_sub(v31354 as u64)
        as u32;
    let mut v31357: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v31358: u32 = v31357 as u32;
    let mut v31359: u32 = (v31346 as u64 & v31358 as u64) as u32;
    let mut v31360: u32 = ((v31359 as u64) << 1 as u64)
        as u32;
    let mut v31361: u32 = (v31360 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v31362: u32 = (v31359 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v31363: u32 = (v31362 as u64).wrapping_sub(v31361 as u64)
        as u32;
    let mut v31364: u32 = (v31356 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v31365: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v31366: u32 = v31365 as u32;
    let mut v31367: u32 = (v31366 as u64
        & 31 as u64 as u64) as u32;
    let mut v31368: u32 = ((v31364 as u64) << v31367) as u32;
    let mut v31369: u32 = ((v31368 as u64) << 1 as u64)
        as u32;
    let mut v31370: u32 = (v31369 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v31371: u32 = (v31363 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v31372: u32 = (v31368 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v31373: u32 = (v31372 as u64).wrapping_sub(v31370 as u64)
        as u32;
    let mut v31374: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v31375: u32 = v31374 as u32;
    let mut v31376: u32 = (v31375 as u64
        & 31 as u64 as u64) as u32;
    let mut v31377: u32 = (v31371 as u64 >> v31376) as u32;
    let mut v31378: u32 = ((v31377 as u64) << 1 as u64)
        as u32;
    let mut v31379: u32 = (v31378 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v31380: u32 = (v31377 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v31381: u32 = (v31380 as u64).wrapping_sub(v31379 as u64)
        as u32;
    let mut v31382: u32 = (v31381 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v31383: u32 = (v31373 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v31384: u32 = (v31383 as u64 | v31382 as u64) as u32;
    let mut v31385: u32 = ((v31384 as u64) << 1 as u64)
        as u32;
    let mut v31386: u32 = (v31385 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v31387: u32 = (v31384 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v31388: u32 = (v31387 as u64).wrapping_sub(v31386 as u64)
        as u32;
    let mut v31389: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v31390: u64 = v31389 ^ (*s).v14059;
    let mut v31391: u32 = v31390 as u32;
    let mut v31392: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31393: u64 = v31347.wrapping_add(v31392);
    let mut v31394: u64 = profile_read((*s).ctx, v31393, 1 as u64);
    let mut v31395: u32 = (v31388 as u64 ^ v31391 as u64) as u32;
    let mut v31396: u32 = (v31395 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v31397: u64 = v31396 as u64;
    let mut v31398: u64 = v31394 << 2 as u64;
    let mut v31399: u64 = v31398 & 1020 as u64 as u64;
    let mut v31400: u64 = v31399.wrapping_add(v31392);
    profile_write((*s).ctx, v31400, 4 as u64, v31397);
    let mut v31402: u64 = (*s)
        .v14058
        .wrapping_add(732 as u64 as u64);
    let mut v31403: u64 = profile_read((*s).ctx, v31402, 4 as u64);
    let mut v31404: u64 = v31403 ^ (*s).v14157;
    let mut v31405: u32 = v31404 as u32;
    let mut v31406: u32 = (v31405 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v31407: u64 = v31406 as u64;
    let mut v31408: u64 = v31268
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v31408);
    let mut v31410: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v31411: u32 = (v31274 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v31412: u64 = v31347.wrapping_add(v31410);
    profile_write((*s).ctx, v31412, 4 as u64, v31407);
    let mut v31414: u64 = v31411 as i32 as u64;
    let mut v31415: u64 = v31414 << 2 as u64;
    let mut v31416: u64 = v31415.wrapping_add((*s).v61);
    let mut v31417: u64 = profile_read((*s).ctx, v31416, 4 as u64);
    let mut v31418: u64 = v31417
        & 4294967295 as u64 as u64;
    let mut v31419: u8 = ((v31418 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v31419 != 0 {
        return 134 as u32
    } else {
        (*s).v68 = 191618 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_134(mut s: *mut forward_state) -> u32 {
    let mut v31421: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v31422: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v31423: u32 = v31422 as u32;
    let mut v31424: u32 = v31421 as u32;
    let mut v31425: u32 = (v31424 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v31426: u64 = v31425 as i32 as u64;
    let mut v31427: u32 = (v31423 as u64 >> 1 as u64)
        as u32;
    let mut v31428: u32 = (v31427 as u64
        & 57 as u64 as u64) as u32;
    let mut v31429: u32 = (v31428 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v31430: u32 = ((v31429 as u64) << 1 as u64)
        as u32;
    let mut v31431: u32 = (v31430 as u64
        & 96 as u64 as u64) as u32;
    let mut v31432: u32 = (v31429 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v31433: u32 = (v31432 as u64).wrapping_sub(v31431 as u64)
        as u32;
    let mut v31434: u32 = (v31433 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v31435: u32 = ((v31434 as u64) << 1 as u64)
        as u32;
    let mut v31436: u32 = (v31435 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v31437: u32 = (v31434 as u64).wrapping_sub(v31436 as u64)
        as u32;
    let mut v31438: u32 = (v31437 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v31439: u32 = (v31438 as u64
        ^ 428247071 as u64 as u64) as u32;
    let mut v31440: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v31441: u32 = v31440 as u32;
    let mut v31442: u32 = (v31439 as u64 & v31441 as u64) as u32;
    let mut v31443: u32 = ((v31442 as u64) << 1 as u64)
        as u32;
    let mut v31444: u32 = (v31443 as u64
        & 206 as u64 as u64) as u32;
    let mut v31445: u32 = (v31442 as u64).wrapping_sub(v31444 as u64)
        as u32;
    let mut v31446: u8 = v31445 as u8;
    let mut v31447: u8 = (v31446 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v31448: u8 = (v31447 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v31449: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v31450: u8 = v31449 as u8;
    let mut v31451: u8 = (v31450 as u64
        & 31 as u64 as u64) as u8;
    let mut v31452: u8 = (v31448 as u64 >> v31451 as i32)
        as u8;
    let mut v31453: u64 = v31426 << 3 as u64;
    let mut v31454: u64 = v31453.wrapping_add((*s).v84);
    let mut v31455: u64 = profile_read((*s).ctx, v31454, 8 as u64);
    let mut v31456: u8 = ((v31452 as u64) << 1 as u64)
        as u8;
    let mut v31457: u8 = v31438 as u8;
    let mut v31458: u8 = (v31457 as u64
        ^ 31 as u64 as u64) as u8;
    let mut v31459: u8 = (v31456 as u64
        & 20 as u64 as u64) as u8;
    let mut v31460: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v31461: u8 = v31460 as u8;
    let mut v31462: u8 = (v31461 as u64
        & 31 as u64 as u64) as u8;
    let mut v31463: u8 = ((v31458 as u64) << v31462 as i32)
        as u8;
    let mut v31464: u8 = ((v31463 as u64) << 1 as u64)
        as u8;
    let mut v31465: u8 = (v31464 as u64
        & 100 as u64 as u64) as u8;
    let mut v31466: u64 = v31455
        .wrapping_add(18446744072017982590 as u64 as u64);
    let mut v31467: u64 = profile_read((*s).ctx, v31466, 4 as u64);
    let mut v31468: u32 = v31467 as u32;
    let mut v31469: u32 = (v31468 as u64
        ^ 2885863617 as u64 as u64) as u32;
    let mut v31470: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v31471: u32 = v31470 as u32;
    let mut v31472: u32 = (v31469 as u64 & v31471 as u64) as u32;
    let mut v31473: u32 = ((v31472 as u64) << 1 as u64)
        as u32;
    let mut v31474: u32 = (v31473 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v31475: u32 = (v31472 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v31476: u32 = (v31475 as u64).wrapping_sub(v31474 as u64)
        as u32;
    let mut v31477: u8 = (v31452 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v31478: u8 = (v31477 as u64).wrapping_sub(v31459 as u64)
        as u8;
    let mut v31479: u8 = (v31463 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v31480: u8 = (v31479 as u64).wrapping_sub(v31465 as u64)
        as u8;
    let mut v31481: u32 = (v31476 as u64 >> 1 as u64)
        as u32;
    let mut v31482: u8 = (v31480 as u64 ^ v31478 as u64) as u8;
    let mut v31483: u8 = (v31482 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v31484: u8 = (v31483 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v31485: u32 = v31484 as u32;
    let mut v31486: u64 = v31484 as u64;
    let mut v31487: u32 = (v31485 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v31488: u32 = ((v31485 as u64) << 1 as u64)
        as u32;
    let mut v31489: u32 = (v31488 as u64
        & 500 as u64 as u64) as u32;
    let mut v31490: u32 = (v31487 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v31491: u32 = (v31490 as u64).wrapping_add(v31489 as u64)
        as u32;
    let mut v31492: u64 = v31491 as u64;
    let mut v31493: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31494: u32 = (v31481 as u64 ^ v31468 as u64) as u32;
    let mut v31495: u32 = (v31494 as u64
        ^ 2724497065 as u64 as u64) as u32;
    let mut v31496: u64 = v31486 << 2 as u64;
    let mut v31497: u64 = v31496.wrapping_add(v31493);
    profile_write((*s).ctx, v31497, 4 as u64, v31492);
    let mut v31499: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v31500: u32 = v31499 as u32;
    let mut v31501: u32 = (v31495 as u64 & v31500 as u64) as u32;
    let mut v31502: u32 = ((v31501 as u64) << 1 as u64)
        as u32;
    let mut v31503: u32 = (v31502 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v31504: u32 = (v31501 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v31505: u32 = (v31504 as u64).wrapping_sub(v31503 as u64)
        as u32;
    let mut v31506: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v31507: u32 = v31506 as u32;
    let mut v31508: u32 = (v31495 as u64 & v31507 as u64) as u32;
    let mut v31509: u32 = ((v31508 as u64) << 1 as u64)
        as u32;
    let mut v31510: u32 = (v31509 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v31511: u32 = (v31508 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v31512: u32 = (v31511 as u64).wrapping_sub(v31510 as u64)
        as u32;
    let mut v31513: u32 = (v31505 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v31514: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v31515: u32 = v31514 as u32;
    let mut v31516: u32 = (v31515 as u64
        & 31 as u64 as u64) as u32;
    let mut v31517: u32 = ((v31513 as u64) << v31516) as u32;
    let mut v31518: u32 = ((v31517 as u64) << 1 as u64)
        as u32;
    let mut v31519: u32 = (v31518 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v31520: u32 = (v31512 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v31521: u32 = (v31517 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v31522: u32 = (v31521 as u64).wrapping_sub(v31519 as u64)
        as u32;
    let mut v31523: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v31524: u32 = v31523 as u32;
    let mut v31525: u32 = (v31524 as u64
        & 31 as u64 as u64) as u32;
    let mut v31526: u32 = (v31520 as u64 >> v31525) as u32;
    let mut v31527: u32 = ((v31526 as u64) << 1 as u64)
        as u32;
    let mut v31528: u32 = (v31527 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v31529: u32 = (v31526 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v31530: u32 = (v31529 as u64).wrapping_sub(v31528 as u64)
        as u32;
    let mut v31531: u32 = (v31530 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v31532: u32 = (v31522 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v31533: u32 = (v31532 as u64 | v31531 as u64) as u32;
    let mut v31534: u32 = ((v31533 as u64) << 1 as u64)
        as u32;
    let mut v31535: u32 = (v31534 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v31536: u32 = (v31533 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v31537: u32 = (v31536 as u64).wrapping_sub(v31535 as u64)
        as u32;
    let mut v31538: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v31539: u64 = v31538 ^ (*s).v14059;
    let mut v31540: u32 = v31539 as u32;
    let mut v31541: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31542: u64 = v31496.wrapping_add(v31541);
    let mut v31543: u64 = profile_read((*s).ctx, v31542, 1 as u64);
    let mut v31544: u32 = (v31537 as u64 ^ v31540 as u64) as u32;
    let mut v31545: u32 = (v31544 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v31546: u64 = v31545 as u64;
    let mut v31547: u64 = v31543 << 2 as u64;
    let mut v31548: u64 = v31547 & 1020 as u64 as u64;
    let mut v31549: u64 = v31548.wrapping_add(v31541);
    profile_write((*s).ctx, v31549, 4 as u64, v31546);
    let mut v31551: u64 = (*s)
        .v14058
        .wrapping_add(720 as u64 as u64);
    let mut v31552: u64 = profile_read((*s).ctx, v31551, 4 as u64);
    let mut v31553: u64 = v31552 ^ (*s).v14157;
    let mut v31554: u32 = v31553 as u32;
    let mut v31555: u32 = (v31554 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v31556: u64 = v31555 as u64;
    let mut v31557: u64 = v31421
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v31557);
    let mut v31559: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v31560: u32 = (v31424 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v31561: u64 = v31496.wrapping_add(v31559);
    profile_write((*s).ctx, v31561, 4 as u64, v31556);
    let mut v31563: u64 = v31560 as i32 as u64;
    let mut v31564: u64 = v31563 << 2 as u64;
    let mut v31565: u64 = v31564.wrapping_add((*s).v61);
    let mut v31566: u64 = profile_read((*s).ctx, v31565, 4 as u64);
    let mut v31567: u64 = v31566
        & 4294967295 as u64 as u64;
    let mut v31568: u8 = ((v31567 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v31568 != 0 {
        return 135 as u32
    } else {
        (*s).v68 = 191770 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_135(mut s: *mut forward_state) -> u32 {
    let mut v31570: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v31571: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v31572: u32 = v31571 as u32;
    let mut v31573: u32 = (v31572 as u64
        & 115 as u64 as u64) as u32;
    let mut v31574: u32 = ((v31572 as u64) << 1 as u64)
        as u32;
    let mut v31575: u32 = (v31574 as u64
        & 2 as u64 as u64) as u32;
    let mut v31576: u32 = v31570 as u32;
    let mut v31577: u32 = (v31576 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v31578: u32 = (v31573 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v31579: u32 = (v31578 as u64).wrapping_sub(v31575 as u64)
        as u32;
    let mut v31580: u64 = v31577 as i32 as u64;
    let mut v31581: u32 = (v31579 as u64 >> 1 as u64)
        as u32;
    let mut v31582: u32 = (v31581 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v31583: u32 = ((v31582 as u64) << 1 as u64)
        as u32;
    let mut v31584: u32 = (v31583 as u64
        & 96 as u64 as u64) as u32;
    let mut v31585: u32 = (v31582 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v31586: u32 = (v31585 as u64).wrapping_sub(v31584 as u64)
        as u32;
    let mut v31587: u32 = (v31586 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v31588: u32 = ((v31587 as u64) << 1 as u64)
        as u32;
    let mut v31589: u32 = (v31588 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v31590: u32 = (v31587 as u64).wrapping_sub(v31589 as u64)
        as u32;
    let mut v31591: u32 = (v31590 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v31592: u32 = (v31591 as u64
        ^ 428247070 as u64 as u64) as u32;
    let mut v31593: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v31594: u32 = v31593 as u32;
    let mut v31595: u32 = (v31592 as u64 & v31594 as u64) as u32;
    let mut v31596: u32 = ((v31595 as u64) << 1 as u64)
        as u32;
    let mut v31597: u32 = (v31596 as u64
        & 206 as u64 as u64) as u32;
    let mut v31598: u32 = (v31595 as u64).wrapping_sub(v31597 as u64)
        as u32;
    let mut v31599: u8 = v31598 as u8;
    let mut v31600: u8 = (v31599 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v31601: u8 = (v31600 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v31602: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v31603: u8 = v31602 as u8;
    let mut v31604: u8 = (v31603 as u64
        & 31 as u64 as u64) as u8;
    let mut v31605: u8 = (v31601 as u64 >> v31604 as i32)
        as u8;
    let mut v31606: u64 = v31580 << 3 as u64;
    let mut v31607: u64 = v31606.wrapping_add((*s).v84);
    let mut v31608: u64 = profile_read((*s).ctx, v31607, 8 as u64);
    let mut v31609: u8 = ((v31605 as u64) << 1 as u64)
        as u8;
    let mut v31610: u8 = v31591 as u8;
    let mut v31611: u8 = (v31610 as u64
        ^ 30 as u64 as u64) as u8;
    let mut v31612: u8 = (v31609 as u64
        & 20 as u64 as u64) as u8;
    let mut v31613: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v31614: u8 = v31613 as u8;
    let mut v31615: u8 = (v31614 as u64
        & 31 as u64 as u64) as u8;
    let mut v31616: u8 = ((v31611 as u64) << v31615 as i32)
        as u8;
    let mut v31617: u8 = ((v31616 as u64) << 1 as u64)
        as u8;
    let mut v31618: u8 = (v31617 as u64
        & 100 as u64 as u64) as u8;
    let mut v31619: u64 = v31608
        .wrapping_add(18446744072017982586 as u64 as u64);
    let mut v31620: u64 = profile_read((*s).ctx, v31619, 4 as u64);
    let mut v31621: u32 = v31620 as u32;
    let mut v31622: u32 = (v31621 as u64
        ^ 2885863616 as u64 as u64) as u32;
    let mut v31623: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v31624: u32 = v31623 as u32;
    let mut v31625: u32 = (v31622 as u64 & v31624 as u64) as u32;
    let mut v31626: u32 = ((v31625 as u64) << 1 as u64)
        as u32;
    let mut v31627: u32 = (v31626 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v31628: u32 = (v31625 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v31629: u32 = (v31628 as u64).wrapping_sub(v31627 as u64)
        as u32;
    let mut v31630: u8 = (v31605 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v31631: u8 = (v31630 as u64).wrapping_sub(v31612 as u64)
        as u8;
    let mut v31632: u8 = (v31616 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v31633: u8 = (v31632 as u64).wrapping_sub(v31618 as u64)
        as u8;
    let mut v31634: u32 = (v31629 as u64 >> 1 as u64)
        as u32;
    let mut v31635: u8 = (v31633 as u64 ^ v31631 as u64) as u8;
    let mut v31636: u8 = (v31635 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v31637: u8 = (v31636 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v31638: u32 = v31637 as u32;
    let mut v31639: u64 = v31637 as u64;
    let mut v31640: u32 = (v31638 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v31641: u32 = ((v31638 as u64) << 1 as u64)
        as u32;
    let mut v31642: u32 = (v31641 as u64
        & 500 as u64 as u64) as u32;
    let mut v31643: u32 = (v31640 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v31644: u32 = (v31643 as u64).wrapping_add(v31642 as u64)
        as u32;
    let mut v31645: u64 = v31644 as u64;
    let mut v31646: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31647: u32 = (v31634 as u64 ^ v31621 as u64) as u32;
    let mut v31648: u32 = (v31647 as u64
        ^ 2724497064 as u64 as u64) as u32;
    let mut v31649: u64 = v31639 << 2 as u64;
    let mut v31650: u64 = v31649.wrapping_add(v31646);
    profile_write((*s).ctx, v31650, 4 as u64, v31645);
    let mut v31652: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v31653: u32 = v31652 as u32;
    let mut v31654: u32 = (v31648 as u64 & v31653 as u64) as u32;
    let mut v31655: u32 = ((v31654 as u64) << 1 as u64)
        as u32;
    let mut v31656: u32 = (v31655 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v31657: u32 = (v31654 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v31658: u32 = (v31657 as u64).wrapping_sub(v31656 as u64)
        as u32;
    let mut v31659: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v31660: u32 = v31659 as u32;
    let mut v31661: u32 = (v31648 as u64 & v31660 as u64) as u32;
    let mut v31662: u32 = ((v31661 as u64) << 1 as u64)
        as u32;
    let mut v31663: u32 = (v31662 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v31664: u32 = (v31661 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v31665: u32 = (v31664 as u64).wrapping_sub(v31663 as u64)
        as u32;
    let mut v31666: u32 = (v31658 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v31667: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v31668: u32 = v31667 as u32;
    let mut v31669: u32 = (v31668 as u64
        & 31 as u64 as u64) as u32;
    let mut v31670: u32 = ((v31666 as u64) << v31669) as u32;
    let mut v31671: u32 = ((v31670 as u64) << 1 as u64)
        as u32;
    let mut v31672: u32 = (v31671 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v31673: u32 = (v31665 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v31674: u32 = (v31670 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v31675: u32 = (v31674 as u64).wrapping_sub(v31672 as u64)
        as u32;
    let mut v31676: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v31677: u32 = v31676 as u32;
    let mut v31678: u32 = (v31677 as u64
        & 31 as u64 as u64) as u32;
    let mut v31679: u32 = (v31673 as u64 >> v31678) as u32;
    let mut v31680: u32 = ((v31679 as u64) << 1 as u64)
        as u32;
    let mut v31681: u32 = (v31680 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v31682: u32 = (v31679 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v31683: u32 = (v31682 as u64).wrapping_sub(v31681 as u64)
        as u32;
    let mut v31684: u32 = (v31683 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v31685: u32 = (v31675 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v31686: u32 = (v31685 as u64 | v31684 as u64) as u32;
    let mut v31687: u32 = ((v31686 as u64) << 1 as u64)
        as u32;
    let mut v31688: u32 = (v31687 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v31689: u32 = (v31686 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v31690: u32 = (v31689 as u64).wrapping_sub(v31688 as u64)
        as u32;
    let mut v31691: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v31692: u64 = v31691 ^ (*s).v14059;
    let mut v31693: u32 = v31692 as u32;
    let mut v31694: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31695: u64 = v31649.wrapping_add(v31694);
    let mut v31696: u64 = profile_read((*s).ctx, v31695, 1 as u64);
    let mut v31697: u32 = (v31690 as u64 ^ v31693 as u64) as u32;
    let mut v31698: u32 = (v31697 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v31699: u64 = v31698 as u64;
    let mut v31700: u64 = v31696 << 2 as u64;
    let mut v31701: u64 = v31700 & 1020 as u64 as u64;
    let mut v31702: u64 = v31701.wrapping_add(v31694);
    profile_write((*s).ctx, v31702, 4 as u64, v31699);
    let mut v31704: u64 = (*s)
        .v14058
        .wrapping_add(724 as u64 as u64);
    let mut v31705: u64 = profile_read((*s).ctx, v31704, 4 as u64);
    let mut v31706: u64 = v31705 ^ (*s).v14157;
    let mut v31707: u32 = v31706 as u32;
    let mut v31708: u32 = (v31707 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v31709: u64 = v31708 as u64;
    let mut v31710: u64 = v31570
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v31710);
    let mut v31712: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v31713: u32 = (v31576 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v31714: u64 = v31649.wrapping_add(v31712);
    profile_write((*s).ctx, v31714, 4 as u64, v31709);
    let mut v31716: u64 = v31713 as i32 as u64;
    let mut v31717: u64 = v31716 << 2 as u64;
    let mut v31718: u64 = v31717.wrapping_add((*s).v61);
    let mut v31719: u64 = profile_read((*s).ctx, v31718, 4 as u64);
    let mut v31720: u64 = v31719
        & 4294967295 as u64 as u64;
    let mut v31721: u8 = ((v31720 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v31721 != 0 {
        return 136 as u32
    } else {
        (*s).v68 = 191922 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_136(mut s: *mut forward_state) -> u32 {
    let mut v31723: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v31724: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v31725: u32 = v31724 as u32;
    let mut v31726: u32 = (v31725 as u64
        & 116 as u64 as u64) as u32;
    let mut v31727: u32 = ((v31725 as u64) << 1 as u64)
        as u32;
    let mut v31728: u32 = (v31727 as u64
        & 8 as u64 as u64) as u32;
    let mut v31729: u32 = v31723 as u32;
    let mut v31730: u32 = (v31729 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v31731: u32 = (v31726 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v31732: u32 = (v31731 as u64).wrapping_sub(v31728 as u64)
        as u32;
    let mut v31733: u64 = v31730 as i32 as u64;
    let mut v31734: u32 = (v31732 as u64 >> 1 as u64)
        as u32;
    let mut v31735: u32 = (v31734 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v31736: u32 = ((v31735 as u64) << 1 as u64)
        as u32;
    let mut v31737: u32 = (v31736 as u64
        & 96 as u64 as u64) as u32;
    let mut v31738: u32 = (v31735 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v31739: u32 = (v31738 as u64).wrapping_sub(v31737 as u64)
        as u32;
    let mut v31740: u32 = (v31739 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v31741: u32 = ((v31740 as u64) << 1 as u64)
        as u32;
    let mut v31742: u32 = (v31741 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v31743: u32 = (v31740 as u64).wrapping_sub(v31742 as u64)
        as u32;
    let mut v31744: u32 = (v31743 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v31745: u32 = (v31744 as u64
        ^ 428247065 as u64 as u64) as u32;
    let mut v31746: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v31747: u32 = v31746 as u32;
    let mut v31748: u32 = (v31745 as u64 & v31747 as u64) as u32;
    let mut v31749: u32 = ((v31748 as u64) << 1 as u64)
        as u32;
    let mut v31750: u32 = (v31749 as u64
        & 206 as u64 as u64) as u32;
    let mut v31751: u32 = (v31748 as u64).wrapping_sub(v31750 as u64)
        as u32;
    let mut v31752: u8 = v31751 as u8;
    let mut v31753: u8 = (v31752 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v31754: u8 = (v31753 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v31755: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v31756: u8 = v31755 as u8;
    let mut v31757: u8 = (v31756 as u64
        & 31 as u64 as u64) as u8;
    let mut v31758: u8 = (v31754 as u64 >> v31757 as i32)
        as u8;
    let mut v31759: u64 = v31733 << 3 as u64;
    let mut v31760: u64 = v31759.wrapping_add((*s).v84);
    let mut v31761: u64 = profile_read((*s).ctx, v31760, 8 as u64);
    let mut v31762: u8 = ((v31758 as u64) << 1 as u64)
        as u8;
    let mut v31763: u8 = v31744 as u8;
    let mut v31764: u8 = (v31763 as u64
        ^ 25 as u64 as u64) as u8;
    let mut v31765: u8 = (v31762 as u64
        & 20 as u64 as u64) as u8;
    let mut v31766: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v31767: u8 = v31766 as u8;
    let mut v31768: u8 = (v31767 as u64
        & 31 as u64 as u64) as u8;
    let mut v31769: u8 = ((v31764 as u64) << v31768 as i32)
        as u8;
    let mut v31770: u8 = ((v31769 as u64) << 1 as u64)
        as u8;
    let mut v31771: u8 = (v31770 as u64
        & 100 as u64 as u64) as u8;
    let mut v31772: u64 = v31761
        .wrapping_add(18446744072017982582 as u64 as u64);
    let mut v31773: u64 = profile_read((*s).ctx, v31772, 4 as u64);
    let mut v31774: u32 = v31773 as u32;
    let mut v31775: u32 = (v31774 as u64
        ^ 2885863623 as u64 as u64) as u32;
    let mut v31776: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v31777: u32 = v31776 as u32;
    let mut v31778: u32 = (v31775 as u64 & v31777 as u64) as u32;
    let mut v31779: u32 = ((v31778 as u64) << 1 as u64)
        as u32;
    let mut v31780: u32 = (v31779 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v31781: u32 = (v31778 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v31782: u32 = (v31781 as u64).wrapping_sub(v31780 as u64)
        as u32;
    let mut v31783: u8 = (v31758 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v31784: u8 = (v31783 as u64).wrapping_sub(v31765 as u64)
        as u8;
    let mut v31785: u8 = (v31769 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v31786: u8 = (v31785 as u64).wrapping_sub(v31771 as u64)
        as u8;
    let mut v31787: u32 = (v31782 as u64 >> 1 as u64)
        as u32;
    let mut v31788: u8 = (v31786 as u64 ^ v31784 as u64) as u8;
    let mut v31789: u8 = (v31788 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v31790: u8 = (v31789 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v31791: u32 = v31790 as u32;
    let mut v31792: u64 = v31790 as u64;
    let mut v31793: u32 = (v31791 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v31794: u32 = ((v31791 as u64) << 1 as u64)
        as u32;
    let mut v31795: u32 = (v31794 as u64
        & 500 as u64 as u64) as u32;
    let mut v31796: u32 = (v31793 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v31797: u32 = (v31796 as u64).wrapping_add(v31795 as u64)
        as u32;
    let mut v31798: u64 = v31797 as u64;
    let mut v31799: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31800: u32 = (v31787 as u64 ^ v31774 as u64) as u32;
    let mut v31801: u32 = (v31800 as u64
        ^ 2724497071 as u64 as u64) as u32;
    let mut v31802: u64 = v31792 << 2 as u64;
    let mut v31803: u64 = v31802.wrapping_add(v31799);
    profile_write((*s).ctx, v31803, 4 as u64, v31798);
    let mut v31805: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v31806: u32 = v31805 as u32;
    let mut v31807: u32 = (v31801 as u64 & v31806 as u64) as u32;
    let mut v31808: u32 = ((v31807 as u64) << 1 as u64)
        as u32;
    let mut v31809: u32 = (v31808 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v31810: u32 = (v31807 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v31811: u32 = (v31810 as u64).wrapping_sub(v31809 as u64)
        as u32;
    let mut v31812: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v31813: u32 = v31812 as u32;
    let mut v31814: u32 = (v31801 as u64 & v31813 as u64) as u32;
    let mut v31815: u32 = ((v31814 as u64) << 1 as u64)
        as u32;
    let mut v31816: u32 = (v31815 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v31817: u32 = (v31814 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v31818: u32 = (v31817 as u64).wrapping_sub(v31816 as u64)
        as u32;
    let mut v31819: u32 = (v31811 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v31820: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v31821: u32 = v31820 as u32;
    let mut v31822: u32 = (v31821 as u64
        & 31 as u64 as u64) as u32;
    let mut v31823: u32 = ((v31819 as u64) << v31822) as u32;
    let mut v31824: u32 = ((v31823 as u64) << 1 as u64)
        as u32;
    let mut v31825: u32 = (v31824 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v31826: u32 = (v31818 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v31827: u32 = (v31823 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v31828: u32 = (v31827 as u64).wrapping_sub(v31825 as u64)
        as u32;
    let mut v31829: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v31830: u32 = v31829 as u32;
    let mut v31831: u32 = (v31830 as u64
        & 31 as u64 as u64) as u32;
    let mut v31832: u32 = (v31826 as u64 >> v31831) as u32;
    let mut v31833: u32 = ((v31832 as u64) << 1 as u64)
        as u32;
    let mut v31834: u32 = (v31833 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v31835: u32 = (v31832 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v31836: u32 = (v31835 as u64).wrapping_sub(v31834 as u64)
        as u32;
    let mut v31837: u32 = (v31836 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v31838: u32 = (v31828 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v31839: u32 = (v31838 as u64 | v31837 as u64) as u32;
    let mut v31840: u32 = ((v31839 as u64) << 1 as u64)
        as u32;
    let mut v31841: u32 = (v31840 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v31842: u32 = (v31839 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v31843: u32 = (v31842 as u64).wrapping_sub(v31841 as u64)
        as u32;
    let mut v31844: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v31845: u64 = v31844 ^ (*s).v14059;
    let mut v31846: u32 = v31845 as u32;
    let mut v31847: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31848: u64 = v31802.wrapping_add(v31847);
    let mut v31849: u64 = profile_read((*s).ctx, v31848, 1 as u64);
    let mut v31850: u32 = (v31843 as u64 ^ v31846 as u64) as u32;
    let mut v31851: u32 = (v31850 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v31852: u64 = v31851 as u64;
    let mut v31853: u64 = v31849 << 2 as u64;
    let mut v31854: u64 = v31853 & 1020 as u64 as u64;
    let mut v31855: u64 = v31854.wrapping_add(v31847);
    profile_write((*s).ctx, v31855, 4 as u64, v31852);
    let mut v31857: u64 = (*s)
        .v14058
        .wrapping_add(712 as u64 as u64);
    let mut v31858: u64 = profile_read((*s).ctx, v31857, 4 as u64);
    let mut v31859: u64 = v31858 ^ (*s).v14157;
    let mut v31860: u32 = v31859 as u32;
    let mut v31861: u32 = (v31860 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v31862: u64 = v31861 as u64;
    let mut v31863: u64 = v31723
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v31863);
    let mut v31865: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v31866: u32 = (v31729 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v31867: u64 = v31802.wrapping_add(v31865);
    profile_write((*s).ctx, v31867, 4 as u64, v31862);
    let mut v31869: u64 = v31866 as i32 as u64;
    let mut v31870: u64 = v31869 << 2 as u64;
    let mut v31871: u64 = v31870.wrapping_add((*s).v61);
    let mut v31872: u64 = profile_read((*s).ctx, v31871, 4 as u64);
    let mut v31873: u64 = v31872
        & 4294967295 as u64 as u64;
    let mut v31874: u8 = ((v31873 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v31874 != 0 {
        return 137 as u32
    } else {
        (*s).v68 = 192074 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_137(mut s: *mut forward_state) -> u32 {
    let mut v31876: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v31877: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v31878: u32 = v31877 as u32;
    let mut v31879: u32 = (v31878 as u64
        & 117 as u64 as u64) as u32;
    let mut v31880: u32 = ((v31878 as u64) << 1 as u64)
        as u32;
    let mut v31881: u32 = (v31880 as u64
        & 10 as u64 as u64) as u32;
    let mut v31882: u32 = v31876 as u32;
    let mut v31883: u32 = (v31882 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v31884: u32 = (v31879 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v31885: u32 = (v31884 as u64).wrapping_sub(v31881 as u64)
        as u32;
    let mut v31886: u64 = v31883 as i32 as u64;
    let mut v31887: u32 = (v31885 as u64 >> 1 as u64)
        as u32;
    let mut v31888: u32 = (v31887 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v31889: u32 = ((v31888 as u64) << 1 as u64)
        as u32;
    let mut v31890: u32 = (v31889 as u64
        & 96 as u64 as u64) as u32;
    let mut v31891: u32 = (v31888 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v31892: u32 = (v31891 as u64).wrapping_sub(v31890 as u64)
        as u32;
    let mut v31893: u32 = (v31892 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v31894: u32 = ((v31893 as u64) << 1 as u64)
        as u32;
    let mut v31895: u32 = (v31894 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v31896: u32 = (v31893 as u64).wrapping_sub(v31895 as u64)
        as u32;
    let mut v31897: u32 = (v31896 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v31898: u32 = (v31897 as u64
        ^ 428247064 as u64 as u64) as u32;
    let mut v31899: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v31900: u32 = v31899 as u32;
    let mut v31901: u32 = (v31898 as u64 & v31900 as u64) as u32;
    let mut v31902: u32 = ((v31901 as u64) << 1 as u64)
        as u32;
    let mut v31903: u32 = (v31902 as u64
        & 206 as u64 as u64) as u32;
    let mut v31904: u32 = (v31901 as u64).wrapping_sub(v31903 as u64)
        as u32;
    let mut v31905: u8 = v31904 as u8;
    let mut v31906: u8 = (v31905 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v31907: u8 = (v31906 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v31908: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v31909: u8 = v31908 as u8;
    let mut v31910: u8 = (v31909 as u64
        & 31 as u64 as u64) as u8;
    let mut v31911: u8 = (v31907 as u64 >> v31910 as i32)
        as u8;
    let mut v31912: u64 = v31886 << 3 as u64;
    let mut v31913: u64 = v31912.wrapping_add((*s).v84);
    let mut v31914: u64 = profile_read((*s).ctx, v31913, 8 as u64);
    let mut v31915: u8 = ((v31911 as u64) << 1 as u64)
        as u8;
    let mut v31916: u8 = v31897 as u8;
    let mut v31917: u8 = (v31916 as u64
        ^ 24 as u64 as u64) as u8;
    let mut v31918: u8 = (v31915 as u64
        & 20 as u64 as u64) as u8;
    let mut v31919: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v31920: u8 = v31919 as u8;
    let mut v31921: u8 = (v31920 as u64
        & 31 as u64 as u64) as u8;
    let mut v31922: u8 = ((v31917 as u64) << v31921 as i32)
        as u8;
    let mut v31923: u8 = ((v31922 as u64) << 1 as u64)
        as u8;
    let mut v31924: u8 = (v31923 as u64
        & 100 as u64 as u64) as u8;
    let mut v31925: u64 = v31914
        .wrapping_add(18446744072017982578 as u64 as u64);
    let mut v31926: u64 = profile_read((*s).ctx, v31925, 4 as u64);
    let mut v31927: u32 = v31926 as u32;
    let mut v31928: u32 = (v31927 as u64
        ^ 2885863622 as u64 as u64) as u32;
    let mut v31929: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v31930: u32 = v31929 as u32;
    let mut v31931: u32 = (v31928 as u64 & v31930 as u64) as u32;
    let mut v31932: u32 = ((v31931 as u64) << 1 as u64)
        as u32;
    let mut v31933: u32 = (v31932 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v31934: u32 = (v31931 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v31935: u32 = (v31934 as u64).wrapping_sub(v31933 as u64)
        as u32;
    let mut v31936: u8 = (v31911 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v31937: u8 = (v31936 as u64).wrapping_sub(v31918 as u64)
        as u8;
    let mut v31938: u8 = (v31922 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v31939: u8 = (v31938 as u64).wrapping_sub(v31924 as u64)
        as u8;
    let mut v31940: u32 = (v31935 as u64 >> 1 as u64)
        as u32;
    let mut v31941: u8 = (v31939 as u64 ^ v31937 as u64) as u8;
    let mut v31942: u8 = (v31941 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v31943: u8 = (v31942 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v31944: u32 = v31943 as u32;
    let mut v31945: u64 = v31943 as u64;
    let mut v31946: u32 = (v31944 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v31947: u32 = ((v31944 as u64) << 1 as u64)
        as u32;
    let mut v31948: u32 = (v31947 as u64
        & 500 as u64 as u64) as u32;
    let mut v31949: u32 = (v31946 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v31950: u32 = (v31949 as u64).wrapping_add(v31948 as u64)
        as u32;
    let mut v31951: u64 = v31950 as u64;
    let mut v31952: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v31953: u32 = (v31940 as u64 ^ v31927 as u64) as u32;
    let mut v31954: u32 = (v31953 as u64
        ^ 2724497070 as u64 as u64) as u32;
    let mut v31955: u64 = v31945 << 2 as u64;
    let mut v31956: u64 = v31955.wrapping_add(v31952);
    profile_write((*s).ctx, v31956, 4 as u64, v31951);
    let mut v31958: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v31959: u32 = v31958 as u32;
    let mut v31960: u32 = (v31954 as u64 & v31959 as u64) as u32;
    let mut v31961: u32 = ((v31960 as u64) << 1 as u64)
        as u32;
    let mut v31962: u32 = (v31961 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v31963: u32 = (v31960 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v31964: u32 = (v31963 as u64).wrapping_sub(v31962 as u64)
        as u32;
    let mut v31965: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v31966: u32 = v31965 as u32;
    let mut v31967: u32 = (v31954 as u64 & v31966 as u64) as u32;
    let mut v31968: u32 = ((v31967 as u64) << 1 as u64)
        as u32;
    let mut v31969: u32 = (v31968 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v31970: u32 = (v31967 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v31971: u32 = (v31970 as u64).wrapping_sub(v31969 as u64)
        as u32;
    let mut v31972: u32 = (v31964 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v31973: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v31974: u32 = v31973 as u32;
    let mut v31975: u32 = (v31974 as u64
        & 31 as u64 as u64) as u32;
    let mut v31976: u32 = ((v31972 as u64) << v31975) as u32;
    let mut v31977: u32 = ((v31976 as u64) << 1 as u64)
        as u32;
    let mut v31978: u32 = (v31977 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v31979: u32 = (v31971 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v31980: u32 = (v31976 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v31981: u32 = (v31980 as u64).wrapping_sub(v31978 as u64)
        as u32;
    let mut v31982: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v31983: u32 = v31982 as u32;
    let mut v31984: u32 = (v31983 as u64
        & 31 as u64 as u64) as u32;
    let mut v31985: u32 = (v31979 as u64 >> v31984) as u32;
    let mut v31986: u32 = ((v31985 as u64) << 1 as u64)
        as u32;
    let mut v31987: u32 = (v31986 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v31988: u32 = (v31985 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v31989: u32 = (v31988 as u64).wrapping_sub(v31987 as u64)
        as u32;
    let mut v31990: u32 = (v31989 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v31991: u32 = (v31981 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v31992: u32 = (v31991 as u64 | v31990 as u64) as u32;
    let mut v31993: u32 = ((v31992 as u64) << 1 as u64)
        as u32;
    let mut v31994: u32 = (v31993 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v31995: u32 = (v31992 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v31996: u32 = (v31995 as u64).wrapping_sub(v31994 as u64)
        as u32;
    let mut v31997: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v31998: u64 = v31997 ^ (*s).v14059;
    let mut v31999: u32 = v31998 as u32;
    let mut v32000: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32001: u64 = v31955.wrapping_add(v32000);
    let mut v32002: u64 = profile_read((*s).ctx, v32001, 1 as u64);
    let mut v32003: u32 = (v31996 as u64 ^ v31999 as u64) as u32;
    let mut v32004: u32 = (v32003 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v32005: u64 = v32004 as u64;
    let mut v32006: u64 = v32002 << 2 as u64;
    let mut v32007: u64 = v32006 & 1020 as u64 as u64;
    let mut v32008: u64 = v32007.wrapping_add(v32000);
    profile_write((*s).ctx, v32008, 4 as u64, v32005);
    let mut v32010: u64 = (*s)
        .v14058
        .wrapping_add(716 as u64 as u64);
    let mut v32011: u64 = profile_read((*s).ctx, v32010, 4 as u64);
    let mut v32012: u64 = v32011 ^ (*s).v14157;
    let mut v32013: u32 = v32012 as u32;
    let mut v32014: u32 = (v32013 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v32015: u64 = v32014 as u64;
    let mut v32016: u64 = v31876
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v32016);
    let mut v32018: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v32019: u32 = (v31882 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v32020: u64 = v31955.wrapping_add(v32018);
    profile_write((*s).ctx, v32020, 4 as u64, v32015);
    let mut v32022: u64 = v32019 as i32 as u64;
    let mut v32023: u64 = v32022 << 2 as u64;
    let mut v32024: u64 = v32023.wrapping_add((*s).v61);
    let mut v32025: u64 = profile_read((*s).ctx, v32024, 4 as u64);
    let mut v32026: u64 = v32025
        & 4294967295 as u64 as u64;
    let mut v32027: u8 = ((v32026 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v32027 != 0 {
        return 138 as u32
    } else {
        (*s).v68 = 192226 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_138(mut s: *mut forward_state) -> u32 {
    let mut v32029: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v32030: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v32031: u32 = v32030 as u32;
    let mut v32032: u32 = (v32031 as u64
        & 118 as u64 as u64) as u32;
    let mut v32033: u32 = ((v32031 as u64) << 1 as u64)
        as u32;
    let mut v32034: u32 = (v32033 as u64
        & 8 as u64 as u64) as u32;
    let mut v32035: u32 = v32029 as u32;
    let mut v32036: u32 = (v32035 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v32037: u32 = (v32032 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v32038: u32 = (v32037 as u64).wrapping_sub(v32034 as u64)
        as u32;
    let mut v32039: u64 = v32036 as i32 as u64;
    let mut v32040: u32 = (v32038 as u64 >> 1 as u64)
        as u32;
    let mut v32041: u32 = (v32040 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v32042: u32 = ((v32041 as u64) << 1 as u64)
        as u32;
    let mut v32043: u32 = (v32042 as u64
        & 96 as u64 as u64) as u32;
    let mut v32044: u32 = (v32041 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v32045: u32 = (v32044 as u64).wrapping_sub(v32043 as u64)
        as u32;
    let mut v32046: u32 = (v32045 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v32047: u32 = ((v32046 as u64) << 1 as u64)
        as u32;
    let mut v32048: u32 = (v32047 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v32049: u32 = (v32046 as u64).wrapping_sub(v32048 as u64)
        as u32;
    let mut v32050: u32 = (v32049 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v32051: u32 = (v32050 as u64
        ^ 428247067 as u64 as u64) as u32;
    let mut v32052: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v32053: u32 = v32052 as u32;
    let mut v32054: u32 = (v32051 as u64 & v32053 as u64) as u32;
    let mut v32055: u32 = ((v32054 as u64) << 1 as u64)
        as u32;
    let mut v32056: u32 = (v32055 as u64
        & 206 as u64 as u64) as u32;
    let mut v32057: u32 = (v32054 as u64).wrapping_sub(v32056 as u64)
        as u32;
    let mut v32058: u8 = v32057 as u8;
    let mut v32059: u8 = (v32058 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v32060: u8 = (v32059 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v32061: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v32062: u8 = v32061 as u8;
    let mut v32063: u8 = (v32062 as u64
        & 31 as u64 as u64) as u8;
    let mut v32064: u8 = (v32060 as u64 >> v32063 as i32)
        as u8;
    let mut v32065: u64 = v32039 << 3 as u64;
    let mut v32066: u64 = v32065.wrapping_add((*s).v84);
    let mut v32067: u64 = profile_read((*s).ctx, v32066, 8 as u64);
    let mut v32068: u8 = ((v32064 as u64) << 1 as u64)
        as u8;
    let mut v32069: u8 = v32050 as u8;
    let mut v32070: u8 = (v32069 as u64
        ^ 27 as u64 as u64) as u8;
    let mut v32071: u8 = (v32068 as u64
        & 20 as u64 as u64) as u8;
    let mut v32072: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v32073: u8 = v32072 as u8;
    let mut v32074: u8 = (v32073 as u64
        & 31 as u64 as u64) as u8;
    let mut v32075: u8 = ((v32070 as u64) << v32074 as i32)
        as u8;
    let mut v32076: u8 = ((v32075 as u64) << 1 as u64)
        as u8;
    let mut v32077: u8 = (v32076 as u64
        & 100 as u64 as u64) as u8;
    let mut v32078: u64 = v32067
        .wrapping_add(18446744072017982574 as u64 as u64);
    let mut v32079: u64 = profile_read((*s).ctx, v32078, 4 as u64);
    let mut v32080: u32 = v32079 as u32;
    let mut v32081: u32 = (v32080 as u64
        ^ 2885863621 as u64 as u64) as u32;
    let mut v32082: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v32083: u32 = v32082 as u32;
    let mut v32084: u32 = (v32081 as u64 & v32083 as u64) as u32;
    let mut v32085: u32 = ((v32084 as u64) << 1 as u64)
        as u32;
    let mut v32086: u32 = (v32085 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v32087: u32 = (v32084 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v32088: u32 = (v32087 as u64).wrapping_sub(v32086 as u64)
        as u32;
    let mut v32089: u8 = (v32064 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v32090: u8 = (v32089 as u64).wrapping_sub(v32071 as u64)
        as u8;
    let mut v32091: u8 = (v32075 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v32092: u8 = (v32091 as u64).wrapping_sub(v32077 as u64)
        as u8;
    let mut v32093: u32 = (v32088 as u64 >> 1 as u64)
        as u32;
    let mut v32094: u8 = (v32092 as u64 ^ v32090 as u64) as u8;
    let mut v32095: u8 = (v32094 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v32096: u8 = (v32095 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v32097: u32 = v32096 as u32;
    let mut v32098: u64 = v32096 as u64;
    let mut v32099: u32 = (v32097 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v32100: u32 = ((v32097 as u64) << 1 as u64)
        as u32;
    let mut v32101: u32 = (v32100 as u64
        & 500 as u64 as u64) as u32;
    let mut v32102: u32 = (v32099 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v32103: u32 = (v32102 as u64).wrapping_add(v32101 as u64)
        as u32;
    let mut v32104: u64 = v32103 as u64;
    let mut v32105: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32106: u32 = (v32093 as u64 ^ v32080 as u64) as u32;
    let mut v32107: u32 = (v32106 as u64
        ^ 2724497069 as u64 as u64) as u32;
    let mut v32108: u64 = v32098 << 2 as u64;
    let mut v32109: u64 = v32108.wrapping_add(v32105);
    profile_write((*s).ctx, v32109, 4 as u64, v32104);
    let mut v32111: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v32112: u32 = v32111 as u32;
    let mut v32113: u32 = (v32107 as u64 & v32112 as u64) as u32;
    let mut v32114: u32 = ((v32113 as u64) << 1 as u64)
        as u32;
    let mut v32115: u32 = (v32114 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v32116: u32 = (v32113 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v32117: u32 = (v32116 as u64).wrapping_sub(v32115 as u64)
        as u32;
    let mut v32118: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v32119: u32 = v32118 as u32;
    let mut v32120: u32 = (v32107 as u64 & v32119 as u64) as u32;
    let mut v32121: u32 = ((v32120 as u64) << 1 as u64)
        as u32;
    let mut v32122: u32 = (v32121 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v32123: u32 = (v32120 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v32124: u32 = (v32123 as u64).wrapping_sub(v32122 as u64)
        as u32;
    let mut v32125: u32 = (v32117 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v32126: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v32127: u32 = v32126 as u32;
    let mut v32128: u32 = (v32127 as u64
        & 31 as u64 as u64) as u32;
    let mut v32129: u32 = ((v32125 as u64) << v32128) as u32;
    let mut v32130: u32 = ((v32129 as u64) << 1 as u64)
        as u32;
    let mut v32131: u32 = (v32130 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v32132: u32 = (v32124 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v32133: u32 = (v32129 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v32134: u32 = (v32133 as u64).wrapping_sub(v32131 as u64)
        as u32;
    let mut v32135: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v32136: u32 = v32135 as u32;
    let mut v32137: u32 = (v32136 as u64
        & 31 as u64 as u64) as u32;
    let mut v32138: u32 = (v32132 as u64 >> v32137) as u32;
    let mut v32139: u32 = ((v32138 as u64) << 1 as u64)
        as u32;
    let mut v32140: u32 = (v32139 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v32141: u32 = (v32138 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v32142: u32 = (v32141 as u64).wrapping_sub(v32140 as u64)
        as u32;
    let mut v32143: u32 = (v32142 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v32144: u32 = (v32134 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v32145: u32 = (v32144 as u64 | v32143 as u64) as u32;
    let mut v32146: u32 = ((v32145 as u64) << 1 as u64)
        as u32;
    let mut v32147: u32 = (v32146 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v32148: u32 = (v32145 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v32149: u32 = (v32148 as u64).wrapping_sub(v32147 as u64)
        as u32;
    let mut v32150: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v32151: u64 = v32150 ^ (*s).v14059;
    let mut v32152: u32 = v32151 as u32;
    let mut v32153: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32154: u64 = v32108.wrapping_add(v32153);
    let mut v32155: u64 = profile_read((*s).ctx, v32154, 1 as u64);
    let mut v32156: u32 = (v32149 as u64 ^ v32152 as u64) as u32;
    let mut v32157: u32 = (v32156 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v32158: u64 = v32157 as u64;
    let mut v32159: u64 = v32155 << 2 as u64;
    let mut v32160: u64 = v32159 & 1020 as u64 as u64;
    let mut v32161: u64 = v32160.wrapping_add(v32153);
    profile_write((*s).ctx, v32161, 4 as u64, v32158);
    let mut v32163: u64 = (*s)
        .v14058
        .wrapping_add(704 as u64 as u64);
    let mut v32164: u64 = profile_read((*s).ctx, v32163, 4 as u64);
    let mut v32165: u64 = v32164 ^ (*s).v14157;
    let mut v32166: u32 = v32165 as u32;
    let mut v32167: u32 = (v32166 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v32168: u64 = v32167 as u64;
    let mut v32169: u64 = v32029
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v32169);
    let mut v32171: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v32172: u32 = (v32035 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v32173: u64 = v32108.wrapping_add(v32171);
    profile_write((*s).ctx, v32173, 4 as u64, v32168);
    let mut v32175: u64 = v32172 as i32 as u64;
    let mut v32176: u64 = v32175 << 2 as u64;
    let mut v32177: u64 = v32176.wrapping_add((*s).v61);
    let mut v32178: u64 = profile_read((*s).ctx, v32177, 4 as u64);
    let mut v32179: u64 = v32178
        & 4294967295 as u64 as u64;
    let mut v32180: u8 = ((v32179 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v32180 != 0 {
        return 139 as u32
    } else {
        (*s).v68 = 192378 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_139(mut s: *mut forward_state) -> u32 {
    let mut v32182: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v32183: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v32184: u32 = v32183 as u32;
    let mut v32185: u32 = (v32184 as u64
        & 119 as u64 as u64) as u32;
    let mut v32186: u32 = ((v32184 as u64) << 1 as u64)
        as u32;
    let mut v32187: u32 = (v32186 as u64
        & 10 as u64 as u64) as u32;
    let mut v32188: u32 = v32182 as u32;
    let mut v32189: u32 = (v32188 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v32190: u32 = (v32185 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v32191: u32 = (v32190 as u64).wrapping_sub(v32187 as u64)
        as u32;
    let mut v32192: u64 = v32189 as i32 as u64;
    let mut v32193: u32 = (v32191 as u64 >> 1 as u64)
        as u32;
    let mut v32194: u32 = (v32193 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v32195: u32 = ((v32194 as u64) << 1 as u64)
        as u32;
    let mut v32196: u32 = (v32195 as u64
        & 96 as u64 as u64) as u32;
    let mut v32197: u32 = (v32194 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v32198: u32 = (v32197 as u64).wrapping_sub(v32196 as u64)
        as u32;
    let mut v32199: u32 = (v32198 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v32200: u32 = ((v32199 as u64) << 1 as u64)
        as u32;
    let mut v32201: u32 = (v32200 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v32202: u32 = (v32199 as u64).wrapping_sub(v32201 as u64)
        as u32;
    let mut v32203: u32 = (v32202 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v32204: u32 = (v32203 as u64
        ^ 428247066 as u64 as u64) as u32;
    let mut v32205: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v32206: u32 = v32205 as u32;
    let mut v32207: u32 = (v32204 as u64 & v32206 as u64) as u32;
    let mut v32208: u32 = ((v32207 as u64) << 1 as u64)
        as u32;
    let mut v32209: u32 = (v32208 as u64
        & 206 as u64 as u64) as u32;
    let mut v32210: u32 = (v32207 as u64).wrapping_sub(v32209 as u64)
        as u32;
    let mut v32211: u8 = v32210 as u8;
    let mut v32212: u8 = (v32211 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v32213: u8 = (v32212 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v32214: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v32215: u8 = v32214 as u8;
    let mut v32216: u8 = (v32215 as u64
        & 31 as u64 as u64) as u8;
    let mut v32217: u8 = (v32213 as u64 >> v32216 as i32)
        as u8;
    let mut v32218: u64 = v32192 << 3 as u64;
    let mut v32219: u64 = v32218.wrapping_add((*s).v84);
    let mut v32220: u64 = profile_read((*s).ctx, v32219, 8 as u64);
    let mut v32221: u8 = ((v32217 as u64) << 1 as u64)
        as u8;
    let mut v32222: u8 = v32203 as u8;
    let mut v32223: u8 = (v32222 as u64
        ^ 26 as u64 as u64) as u8;
    let mut v32224: u8 = (v32221 as u64
        & 20 as u64 as u64) as u8;
    let mut v32225: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v32226: u8 = v32225 as u8;
    let mut v32227: u8 = (v32226 as u64
        & 31 as u64 as u64) as u8;
    let mut v32228: u8 = ((v32223 as u64) << v32227 as i32)
        as u8;
    let mut v32229: u8 = ((v32228 as u64) << 1 as u64)
        as u8;
    let mut v32230: u8 = (v32229 as u64
        & 100 as u64 as u64) as u8;
    let mut v32231: u64 = v32220
        .wrapping_add(18446744072017982570 as u64 as u64);
    let mut v32232: u64 = profile_read((*s).ctx, v32231, 4 as u64);
    let mut v32233: u32 = v32232 as u32;
    let mut v32234: u32 = (v32233 as u64
        ^ 2885863620 as u64 as u64) as u32;
    let mut v32235: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v32236: u32 = v32235 as u32;
    let mut v32237: u32 = (v32234 as u64 & v32236 as u64) as u32;
    let mut v32238: u32 = ((v32237 as u64) << 1 as u64)
        as u32;
    let mut v32239: u32 = (v32238 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v32240: u32 = (v32237 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v32241: u32 = (v32240 as u64).wrapping_sub(v32239 as u64)
        as u32;
    let mut v32242: u8 = (v32217 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v32243: u8 = (v32242 as u64).wrapping_sub(v32224 as u64)
        as u8;
    let mut v32244: u8 = (v32228 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v32245: u8 = (v32244 as u64).wrapping_sub(v32230 as u64)
        as u8;
    let mut v32246: u32 = (v32241 as u64 >> 1 as u64)
        as u32;
    let mut v32247: u8 = (v32245 as u64 ^ v32243 as u64) as u8;
    let mut v32248: u8 = (v32247 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v32249: u8 = (v32248 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v32250: u32 = v32249 as u32;
    let mut v32251: u64 = v32249 as u64;
    let mut v32252: u32 = (v32250 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v32253: u32 = ((v32250 as u64) << 1 as u64)
        as u32;
    let mut v32254: u32 = (v32253 as u64
        & 500 as u64 as u64) as u32;
    let mut v32255: u32 = (v32252 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v32256: u32 = (v32255 as u64).wrapping_add(v32254 as u64)
        as u32;
    let mut v32257: u64 = v32256 as u64;
    let mut v32258: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32259: u32 = (v32246 as u64 ^ v32233 as u64) as u32;
    let mut v32260: u32 = (v32259 as u64
        ^ 2724497068 as u64 as u64) as u32;
    let mut v32261: u64 = v32251 << 2 as u64;
    let mut v32262: u64 = v32261.wrapping_add(v32258);
    profile_write((*s).ctx, v32262, 4 as u64, v32257);
    let mut v32264: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v32265: u32 = v32264 as u32;
    let mut v32266: u32 = (v32260 as u64 & v32265 as u64) as u32;
    let mut v32267: u32 = ((v32266 as u64) << 1 as u64)
        as u32;
    let mut v32268: u32 = (v32267 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v32269: u32 = (v32266 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v32270: u32 = (v32269 as u64).wrapping_sub(v32268 as u64)
        as u32;
    let mut v32271: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v32272: u32 = v32271 as u32;
    let mut v32273: u32 = (v32260 as u64 & v32272 as u64) as u32;
    let mut v32274: u32 = ((v32273 as u64) << 1 as u64)
        as u32;
    let mut v32275: u32 = (v32274 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v32276: u32 = (v32273 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v32277: u32 = (v32276 as u64).wrapping_sub(v32275 as u64)
        as u32;
    let mut v32278: u32 = (v32270 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v32279: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v32280: u32 = v32279 as u32;
    let mut v32281: u32 = (v32280 as u64
        & 31 as u64 as u64) as u32;
    let mut v32282: u32 = ((v32278 as u64) << v32281) as u32;
    let mut v32283: u32 = ((v32282 as u64) << 1 as u64)
        as u32;
    let mut v32284: u32 = (v32283 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v32285: u32 = (v32277 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v32286: u32 = (v32282 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v32287: u32 = (v32286 as u64).wrapping_sub(v32284 as u64)
        as u32;
    let mut v32288: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v32289: u32 = v32288 as u32;
    let mut v32290: u32 = (v32289 as u64
        & 31 as u64 as u64) as u32;
    let mut v32291: u32 = (v32285 as u64 >> v32290) as u32;
    let mut v32292: u32 = ((v32291 as u64) << 1 as u64)
        as u32;
    let mut v32293: u32 = (v32292 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v32294: u32 = (v32291 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v32295: u32 = (v32294 as u64).wrapping_sub(v32293 as u64)
        as u32;
    let mut v32296: u32 = (v32295 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v32297: u32 = (v32287 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v32298: u32 = (v32297 as u64 | v32296 as u64) as u32;
    let mut v32299: u32 = ((v32298 as u64) << 1 as u64)
        as u32;
    let mut v32300: u32 = (v32299 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v32301: u32 = (v32298 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v32302: u32 = (v32301 as u64).wrapping_sub(v32300 as u64)
        as u32;
    let mut v32303: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v32304: u64 = v32303 ^ (*s).v14059;
    let mut v32305: u32 = v32304 as u32;
    let mut v32306: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32307: u64 = v32261.wrapping_add(v32306);
    let mut v32308: u64 = profile_read((*s).ctx, v32307, 1 as u64);
    let mut v32309: u32 = (v32302 as u64 ^ v32305 as u64) as u32;
    let mut v32310: u32 = (v32309 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v32311: u64 = v32310 as u64;
    let mut v32312: u64 = v32308 << 2 as u64;
    let mut v32313: u64 = v32312 & 1020 as u64 as u64;
    let mut v32314: u64 = v32313.wrapping_add(v32306);
    profile_write((*s).ctx, v32314, 4 as u64, v32311);
    let mut v32316: u64 = (*s)
        .v14058
        .wrapping_add(708 as u64 as u64);
    let mut v32317: u64 = profile_read((*s).ctx, v32316, 4 as u64);
    let mut v32318: u64 = v32317 ^ (*s).v14157;
    let mut v32319: u32 = v32318 as u32;
    let mut v32320: u32 = (v32319 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v32321: u64 = v32320 as u64;
    let mut v32322: u64 = v32182
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v32322);
    let mut v32324: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v32325: u32 = (v32188 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v32326: u64 = v32261.wrapping_add(v32324);
    profile_write((*s).ctx, v32326, 4 as u64, v32321);
    let mut v32328: u64 = v32325 as i32 as u64;
    let mut v32329: u64 = v32328 << 2 as u64;
    let mut v32330: u64 = v32329.wrapping_add((*s).v61);
    let mut v32331: u64 = profile_read((*s).ctx, v32330, 4 as u64);
    let mut v32332: u64 = v32331
        & 4294967295 as u64 as u64;
    let mut v32333: u8 = ((v32332 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v32333 != 0 {
        return 140 as u32
    } else {
        (*s).v68 = 192530 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_140(mut s: *mut forward_state) -> u32 {
    let mut v32335: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v32336: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v32337: u32 = v32336 as u32;
    let mut v32338: u32 = (v32337 as u64
        & 120 as u64 as u64) as u32;
    let mut v32339: u32 = ((v32337 as u64) << 1 as u64)
        as u32;
    let mut v32340: u32 = (v32339 as u64
        & 16 as u64 as u64) as u32;
    let mut v32341: u32 = v32335 as u32;
    let mut v32342: u32 = (v32341 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v32343: u32 = (v32338 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v32344: u32 = (v32343 as u64).wrapping_sub(v32340 as u64)
        as u32;
    let mut v32345: u64 = v32342 as i32 as u64;
    let mut v32346: u32 = (v32344 as u64 >> 1 as u64)
        as u32;
    let mut v32347: u32 = (v32346 as u64
        & 126 as u64 as u64) as u32;
    let mut v32348: u32 = (v32347 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v32349: u32 = ((v32348 as u64) << 1 as u64)
        as u32;
    let mut v32350: u32 = (v32349 as u64
        & 96 as u64 as u64) as u32;
    let mut v32351: u32 = (v32348 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v32352: u32 = (v32351 as u64).wrapping_sub(v32350 as u64)
        as u32;
    let mut v32353: u32 = (v32352 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v32354: u32 = ((v32353 as u64) << 1 as u64)
        as u32;
    let mut v32355: u32 = (v32354 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v32356: u32 = (v32353 as u64).wrapping_sub(v32355 as u64)
        as u32;
    let mut v32357: u32 = (v32356 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v32358: u32 = (v32357 as u64
        ^ 428247061 as u64 as u64) as u32;
    let mut v32359: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v32360: u32 = v32359 as u32;
    let mut v32361: u32 = (v32358 as u64 & v32360 as u64) as u32;
    let mut v32362: u32 = ((v32361 as u64) << 1 as u64)
        as u32;
    let mut v32363: u32 = (v32362 as u64
        & 206 as u64 as u64) as u32;
    let mut v32364: u32 = (v32361 as u64).wrapping_sub(v32363 as u64)
        as u32;
    let mut v32365: u8 = v32364 as u8;
    let mut v32366: u8 = (v32365 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v32367: u8 = (v32366 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v32368: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v32369: u8 = v32368 as u8;
    let mut v32370: u8 = (v32369 as u64
        & 31 as u64 as u64) as u8;
    let mut v32371: u8 = (v32367 as u64 >> v32370 as i32)
        as u8;
    let mut v32372: u64 = v32345 << 3 as u64;
    let mut v32373: u64 = v32372.wrapping_add((*s).v84);
    let mut v32374: u64 = profile_read((*s).ctx, v32373, 8 as u64);
    let mut v32375: u8 = ((v32371 as u64) << 1 as u64)
        as u8;
    let mut v32376: u8 = v32357 as u8;
    let mut v32377: u8 = (v32376 as u64
        ^ 21 as u64 as u64) as u8;
    let mut v32378: u8 = (v32375 as u64
        & 20 as u64 as u64) as u8;
    let mut v32379: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v32380: u8 = v32379 as u8;
    let mut v32381: u8 = (v32380 as u64
        & 31 as u64 as u64) as u8;
    let mut v32382: u8 = ((v32377 as u64) << v32381 as i32)
        as u8;
    let mut v32383: u8 = ((v32382 as u64) << 1 as u64)
        as u8;
    let mut v32384: u8 = (v32383 as u64
        & 100 as u64 as u64) as u8;
    let mut v32385: u64 = v32374
        .wrapping_add(18446744072017982566 as u64 as u64);
    let mut v32386: u64 = profile_read((*s).ctx, v32385, 4 as u64);
    let mut v32387: u32 = v32386 as u32;
    let mut v32388: u32 = (v32387 as u64
        ^ 2885863627 as u64 as u64) as u32;
    let mut v32389: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v32390: u32 = v32389 as u32;
    let mut v32391: u32 = (v32388 as u64 & v32390 as u64) as u32;
    let mut v32392: u32 = ((v32391 as u64) << 1 as u64)
        as u32;
    let mut v32393: u32 = (v32392 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v32394: u32 = (v32391 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v32395: u32 = (v32394 as u64).wrapping_sub(v32393 as u64)
        as u32;
    let mut v32396: u8 = (v32371 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v32397: u8 = (v32396 as u64).wrapping_sub(v32378 as u64)
        as u8;
    let mut v32398: u8 = (v32382 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v32399: u8 = (v32398 as u64).wrapping_sub(v32384 as u64)
        as u8;
    let mut v32400: u32 = (v32395 as u64 >> 1 as u64)
        as u32;
    let mut v32401: u8 = (v32399 as u64 ^ v32397 as u64) as u8;
    let mut v32402: u8 = (v32401 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v32403: u8 = (v32402 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v32404: u32 = v32403 as u32;
    let mut v32405: u64 = v32403 as u64;
    let mut v32406: u32 = (v32404 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v32407: u32 = ((v32404 as u64) << 1 as u64)
        as u32;
    let mut v32408: u32 = (v32407 as u64
        & 500 as u64 as u64) as u32;
    let mut v32409: u32 = (v32406 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v32410: u32 = (v32409 as u64).wrapping_add(v32408 as u64)
        as u32;
    let mut v32411: u64 = v32410 as u64;
    let mut v32412: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32413: u32 = (v32400 as u64 ^ v32387 as u64) as u32;
    let mut v32414: u32 = (v32413 as u64
        ^ 2724497059 as u64 as u64) as u32;
    let mut v32415: u64 = v32405 << 2 as u64;
    let mut v32416: u64 = v32415.wrapping_add(v32412);
    profile_write((*s).ctx, v32416, 4 as u64, v32411);
    let mut v32418: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v32419: u32 = v32418 as u32;
    let mut v32420: u32 = (v32414 as u64 & v32419 as u64) as u32;
    let mut v32421: u32 = ((v32420 as u64) << 1 as u64)
        as u32;
    let mut v32422: u32 = (v32421 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v32423: u32 = (v32420 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v32424: u32 = (v32423 as u64).wrapping_sub(v32422 as u64)
        as u32;
    let mut v32425: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v32426: u32 = v32425 as u32;
    let mut v32427: u32 = (v32414 as u64 & v32426 as u64) as u32;
    let mut v32428: u32 = ((v32427 as u64) << 1 as u64)
        as u32;
    let mut v32429: u32 = (v32428 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v32430: u32 = (v32427 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v32431: u32 = (v32430 as u64).wrapping_sub(v32429 as u64)
        as u32;
    let mut v32432: u32 = (v32424 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v32433: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v32434: u32 = v32433 as u32;
    let mut v32435: u32 = (v32434 as u64
        & 31 as u64 as u64) as u32;
    let mut v32436: u32 = ((v32432 as u64) << v32435) as u32;
    let mut v32437: u32 = ((v32436 as u64) << 1 as u64)
        as u32;
    let mut v32438: u32 = (v32437 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v32439: u32 = (v32431 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v32440: u32 = (v32436 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v32441: u32 = (v32440 as u64).wrapping_sub(v32438 as u64)
        as u32;
    let mut v32442: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v32443: u32 = v32442 as u32;
    let mut v32444: u32 = (v32443 as u64
        & 31 as u64 as u64) as u32;
    let mut v32445: u32 = (v32439 as u64 >> v32444) as u32;
    let mut v32446: u32 = ((v32445 as u64) << 1 as u64)
        as u32;
    let mut v32447: u32 = (v32446 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v32448: u32 = (v32445 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v32449: u32 = (v32448 as u64).wrapping_sub(v32447 as u64)
        as u32;
    let mut v32450: u32 = (v32449 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v32451: u32 = (v32441 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v32452: u32 = (v32451 as u64 | v32450 as u64) as u32;
    let mut v32453: u32 = ((v32452 as u64) << 1 as u64)
        as u32;
    let mut v32454: u32 = (v32453 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v32455: u32 = (v32452 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v32456: u32 = (v32455 as u64).wrapping_sub(v32454 as u64)
        as u32;
    let mut v32457: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v32458: u64 = v32457 ^ (*s).v14059;
    let mut v32459: u32 = v32458 as u32;
    let mut v32460: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32461: u64 = v32415.wrapping_add(v32460);
    let mut v32462: u64 = profile_read((*s).ctx, v32461, 1 as u64);
    let mut v32463: u32 = (v32456 as u64 ^ v32459 as u64) as u32;
    let mut v32464: u32 = (v32463 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v32465: u64 = v32464 as u64;
    let mut v32466: u64 = v32462 << 2 as u64;
    let mut v32467: u64 = v32466 & 1020 as u64 as u64;
    let mut v32468: u64 = v32467.wrapping_add(v32460);
    profile_write((*s).ctx, v32468, 4 as u64, v32465);
    let mut v32470: u64 = (*s)
        .v14058
        .wrapping_add(760 as u64 as u64);
    let mut v32471: u64 = profile_read((*s).ctx, v32470, 4 as u64);
    let mut v32472: u64 = v32471 ^ (*s).v14157;
    let mut v32473: u32 = v32472 as u32;
    let mut v32474: u32 = (v32473 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v32475: u64 = v32474 as u64;
    let mut v32476: u64 = v32335
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v32476);
    let mut v32478: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v32479: u32 = (v32341 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v32480: u64 = v32415.wrapping_add(v32478);
    profile_write((*s).ctx, v32480, 4 as u64, v32475);
    let mut v32482: u64 = v32479 as i32 as u64;
    let mut v32483: u64 = v32482 << 2 as u64;
    let mut v32484: u64 = v32483.wrapping_add((*s).v61);
    let mut v32485: u64 = profile_read((*s).ctx, v32484, 4 as u64);
    let mut v32486: u64 = v32485
        & 4294967295 as u64 as u64;
    let mut v32487: u8 = ((v32486 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v32487 != 0 {
        return 141 as u32
    } else {
        (*s).v68 = 192682 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_141(mut s: *mut forward_state) -> u32 {
    let mut v32489: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v32490: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v32491: u32 = v32490 as u32;
    let mut v32492: u32 = (v32491 as u64
        & 121 as u64 as u64) as u32;
    let mut v32493: u32 = ((v32491 as u64) << 1 as u64)
        as u32;
    let mut v32494: u32 = (v32493 as u64
        & 18 as u64 as u64) as u32;
    let mut v32495: u32 = v32489 as u32;
    let mut v32496: u32 = (v32495 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v32497: u32 = (v32492 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v32498: u32 = (v32497 as u64).wrapping_sub(v32494 as u64)
        as u32;
    let mut v32499: u64 = v32496 as i32 as u64;
    let mut v32500: u32 = (v32498 as u64 >> 1 as u64)
        as u32;
    let mut v32501: u32 = (v32500 as u64
        & 127 as u64 as u64) as u32;
    let mut v32502: u32 = (v32501 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v32503: u32 = ((v32502 as u64) << 1 as u64)
        as u32;
    let mut v32504: u32 = (v32503 as u64
        & 96 as u64 as u64) as u32;
    let mut v32505: u32 = (v32502 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v32506: u32 = (v32505 as u64).wrapping_sub(v32504 as u64)
        as u32;
    let mut v32507: u32 = (v32506 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v32508: u32 = ((v32507 as u64) << 1 as u64)
        as u32;
    let mut v32509: u32 = (v32508 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v32510: u32 = (v32507 as u64).wrapping_sub(v32509 as u64)
        as u32;
    let mut v32511: u32 = (v32510 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v32512: u32 = (v32511 as u64
        ^ 428247060 as u64 as u64) as u32;
    let mut v32513: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v32514: u32 = v32513 as u32;
    let mut v32515: u32 = (v32512 as u64 & v32514 as u64) as u32;
    let mut v32516: u32 = ((v32515 as u64) << 1 as u64)
        as u32;
    let mut v32517: u32 = (v32516 as u64
        & 206 as u64 as u64) as u32;
    let mut v32518: u32 = (v32515 as u64).wrapping_sub(v32517 as u64)
        as u32;
    let mut v32519: u8 = v32518 as u8;
    let mut v32520: u8 = (v32519 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v32521: u8 = (v32520 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v32522: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v32523: u8 = v32522 as u8;
    let mut v32524: u8 = (v32523 as u64
        & 31 as u64 as u64) as u8;
    let mut v32525: u8 = (v32521 as u64 >> v32524 as i32)
        as u8;
    let mut v32526: u64 = v32499 << 3 as u64;
    let mut v32527: u64 = v32526.wrapping_add((*s).v84);
    let mut v32528: u64 = profile_read((*s).ctx, v32527, 8 as u64);
    let mut v32529: u8 = ((v32525 as u64) << 1 as u64)
        as u8;
    let mut v32530: u8 = v32511 as u8;
    let mut v32531: u8 = (v32530 as u64
        ^ 20 as u64 as u64) as u8;
    let mut v32532: u8 = (v32529 as u64
        & 20 as u64 as u64) as u8;
    let mut v32533: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v32534: u8 = v32533 as u8;
    let mut v32535: u8 = (v32534 as u64
        & 31 as u64 as u64) as u8;
    let mut v32536: u8 = ((v32531 as u64) << v32535 as i32)
        as u8;
    let mut v32537: u8 = ((v32536 as u64) << 1 as u64)
        as u8;
    let mut v32538: u8 = (v32537 as u64
        & 100 as u64 as u64) as u8;
    let mut v32539: u64 = v32528
        .wrapping_add(18446744072017982562 as u64 as u64);
    let mut v32540: u64 = profile_read((*s).ctx, v32539, 4 as u64);
    let mut v32541: u32 = v32540 as u32;
    let mut v32542: u32 = (v32541 as u64
        ^ 2885863626 as u64 as u64) as u32;
    let mut v32543: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v32544: u32 = v32543 as u32;
    let mut v32545: u32 = (v32542 as u64 & v32544 as u64) as u32;
    let mut v32546: u32 = ((v32545 as u64) << 1 as u64)
        as u32;
    let mut v32547: u32 = (v32546 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v32548: u32 = (v32545 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v32549: u32 = (v32548 as u64).wrapping_sub(v32547 as u64)
        as u32;
    let mut v32550: u8 = (v32525 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v32551: u8 = (v32550 as u64).wrapping_sub(v32532 as u64)
        as u8;
    let mut v32552: u8 = (v32536 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v32553: u8 = (v32552 as u64).wrapping_sub(v32538 as u64)
        as u8;
    let mut v32554: u32 = (v32549 as u64 >> 1 as u64)
        as u32;
    let mut v32555: u8 = (v32553 as u64 ^ v32551 as u64) as u8;
    let mut v32556: u8 = (v32555 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v32557: u8 = (v32556 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v32558: u32 = v32557 as u32;
    let mut v32559: u64 = v32557 as u64;
    let mut v32560: u32 = (v32558 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v32561: u32 = ((v32558 as u64) << 1 as u64)
        as u32;
    let mut v32562: u32 = (v32561 as u64
        & 500 as u64 as u64) as u32;
    let mut v32563: u32 = (v32560 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v32564: u32 = (v32563 as u64).wrapping_add(v32562 as u64)
        as u32;
    let mut v32565: u64 = v32564 as u64;
    let mut v32566: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32567: u32 = (v32554 as u64 ^ v32541 as u64) as u32;
    let mut v32568: u32 = (v32567 as u64
        ^ 2724497058 as u64 as u64) as u32;
    let mut v32569: u64 = v32559 << 2 as u64;
    let mut v32570: u64 = v32569.wrapping_add(v32566);
    profile_write((*s).ctx, v32570, 4 as u64, v32565);
    let mut v32572: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v32573: u32 = v32572 as u32;
    let mut v32574: u32 = (v32568 as u64 & v32573 as u64) as u32;
    let mut v32575: u32 = ((v32574 as u64) << 1 as u64)
        as u32;
    let mut v32576: u32 = (v32575 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v32577: u32 = (v32574 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v32578: u32 = (v32577 as u64).wrapping_sub(v32576 as u64)
        as u32;
    let mut v32579: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v32580: u32 = v32579 as u32;
    let mut v32581: u32 = (v32568 as u64 & v32580 as u64) as u32;
    let mut v32582: u32 = ((v32581 as u64) << 1 as u64)
        as u32;
    let mut v32583: u32 = (v32582 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v32584: u32 = (v32581 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v32585: u32 = (v32584 as u64).wrapping_sub(v32583 as u64)
        as u32;
    let mut v32586: u32 = (v32578 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v32587: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v32588: u32 = v32587 as u32;
    let mut v32589: u32 = (v32588 as u64
        & 31 as u64 as u64) as u32;
    let mut v32590: u32 = ((v32586 as u64) << v32589) as u32;
    let mut v32591: u32 = ((v32590 as u64) << 1 as u64)
        as u32;
    let mut v32592: u32 = (v32591 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v32593: u32 = (v32585 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v32594: u32 = (v32590 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v32595: u32 = (v32594 as u64).wrapping_sub(v32592 as u64)
        as u32;
    let mut v32596: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v32597: u32 = v32596 as u32;
    let mut v32598: u32 = (v32597 as u64
        & 31 as u64 as u64) as u32;
    let mut v32599: u32 = (v32593 as u64 >> v32598) as u32;
    let mut v32600: u32 = ((v32599 as u64) << 1 as u64)
        as u32;
    let mut v32601: u32 = (v32600 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v32602: u32 = (v32599 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v32603: u32 = (v32602 as u64).wrapping_sub(v32601 as u64)
        as u32;
    let mut v32604: u32 = (v32603 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v32605: u32 = (v32595 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v32606: u32 = (v32605 as u64 | v32604 as u64) as u32;
    let mut v32607: u32 = ((v32606 as u64) << 1 as u64)
        as u32;
    let mut v32608: u32 = (v32607 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v32609: u32 = (v32606 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v32610: u32 = (v32609 as u64).wrapping_sub(v32608 as u64)
        as u32;
    let mut v32611: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v32612: u64 = v32611 ^ (*s).v14059;
    let mut v32613: u32 = v32612 as u32;
    let mut v32614: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32615: u64 = v32569.wrapping_add(v32614);
    let mut v32616: u64 = profile_read((*s).ctx, v32615, 1 as u64);
    let mut v32617: u32 = (v32610 as u64 ^ v32613 as u64) as u32;
    let mut v32618: u32 = (v32617 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v32619: u64 = v32618 as u64;
    let mut v32620: u64 = v32616 << 2 as u64;
    let mut v32621: u64 = v32620 & 1020 as u64 as u64;
    let mut v32622: u64 = v32621.wrapping_add(v32614);
    profile_write((*s).ctx, v32622, 4 as u64, v32619);
    let mut v32624: u64 = (*s)
        .v14058
        .wrapping_add(764 as u64 as u64);
    let mut v32625: u64 = profile_read((*s).ctx, v32624, 4 as u64);
    let mut v32626: u64 = v32625 ^ (*s).v14157;
    let mut v32627: u32 = v32626 as u32;
    let mut v32628: u32 = (v32627 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v32629: u64 = v32628 as u64;
    let mut v32630: u64 = v32489
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v32630);
    let mut v32632: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v32633: u32 = (v32495 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v32634: u64 = v32569.wrapping_add(v32632);
    profile_write((*s).ctx, v32634, 4 as u64, v32629);
    let mut v32636: u64 = v32633 as i32 as u64;
    let mut v32637: u64 = v32636 << 2 as u64;
    let mut v32638: u64 = v32637.wrapping_add((*s).v61);
    let mut v32639: u64 = profile_read((*s).ctx, v32638, 4 as u64);
    let mut v32640: u64 = v32639
        & 4294967295 as u64 as u64;
    let mut v32641: u8 = ((v32640 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v32641 != 0 {
        return 142 as u32
    } else {
        (*s).v68 = 192834 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_142(mut s: *mut forward_state) -> u32 {
    let mut v32643: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v32644: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v32645: u32 = v32644 as u32;
    let mut v32646: u32 = (v32645 as u64
        & 122 as u64 as u64) as u32;
    let mut v32647: u32 = ((v32645 as u64) << 1 as u64)
        as u32;
    let mut v32648: u32 = (v32647 as u64
        & 16 as u64 as u64) as u32;
    let mut v32649: u32 = v32643 as u32;
    let mut v32650: u32 = (v32649 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v32651: u32 = (v32646 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v32652: u32 = (v32651 as u64).wrapping_sub(v32648 as u64)
        as u32;
    let mut v32653: u64 = v32650 as i32 as u64;
    let mut v32654: u32 = (v32652 as u64 >> 1 as u64)
        as u32;
    let mut v32655: u32 = (v32654 as u64
        & 127 as u64 as u64) as u32;
    let mut v32656: u32 = (v32655 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v32657: u32 = ((v32656 as u64) << 1 as u64)
        as u32;
    let mut v32658: u32 = (v32657 as u64
        & 96 as u64 as u64) as u32;
    let mut v32659: u32 = (v32656 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v32660: u32 = (v32659 as u64).wrapping_sub(v32658 as u64)
        as u32;
    let mut v32661: u32 = (v32660 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v32662: u32 = ((v32661 as u64) << 1 as u64)
        as u32;
    let mut v32663: u32 = (v32662 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v32664: u32 = (v32661 as u64).wrapping_sub(v32663 as u64)
        as u32;
    let mut v32665: u32 = (v32664 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v32666: u32 = (v32665 as u64
        ^ 428247063 as u64 as u64) as u32;
    let mut v32667: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v32668: u32 = v32667 as u32;
    let mut v32669: u32 = (v32666 as u64 & v32668 as u64) as u32;
    let mut v32670: u32 = ((v32669 as u64) << 1 as u64)
        as u32;
    let mut v32671: u32 = (v32670 as u64
        & 206 as u64 as u64) as u32;
    let mut v32672: u32 = (v32669 as u64).wrapping_sub(v32671 as u64)
        as u32;
    let mut v32673: u8 = v32672 as u8;
    let mut v32674: u8 = (v32673 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v32675: u8 = (v32674 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v32676: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v32677: u8 = v32676 as u8;
    let mut v32678: u8 = (v32677 as u64
        & 31 as u64 as u64) as u8;
    let mut v32679: u8 = (v32675 as u64 >> v32678 as i32)
        as u8;
    let mut v32680: u64 = v32653 << 3 as u64;
    let mut v32681: u64 = v32680.wrapping_add((*s).v84);
    let mut v32682: u64 = profile_read((*s).ctx, v32681, 8 as u64);
    let mut v32683: u8 = ((v32679 as u64) << 1 as u64)
        as u8;
    let mut v32684: u8 = v32665 as u8;
    let mut v32685: u8 = (v32684 as u64
        ^ 23 as u64 as u64) as u8;
    let mut v32686: u8 = (v32683 as u64
        & 20 as u64 as u64) as u8;
    let mut v32687: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v32688: u8 = v32687 as u8;
    let mut v32689: u8 = (v32688 as u64
        & 31 as u64 as u64) as u8;
    let mut v32690: u8 = ((v32685 as u64) << v32689 as i32)
        as u8;
    let mut v32691: u8 = ((v32690 as u64) << 1 as u64)
        as u8;
    let mut v32692: u8 = (v32691 as u64
        & 100 as u64 as u64) as u8;
    let mut v32693: u64 = v32682
        .wrapping_add(18446744072017982558 as u64 as u64);
    let mut v32694: u64 = profile_read((*s).ctx, v32693, 4 as u64);
    let mut v32695: u32 = v32694 as u32;
    let mut v32696: u32 = (v32695 as u64
        ^ 2885863625 as u64 as u64) as u32;
    let mut v32697: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v32698: u32 = v32697 as u32;
    let mut v32699: u32 = (v32696 as u64 & v32698 as u64) as u32;
    let mut v32700: u32 = ((v32699 as u64) << 1 as u64)
        as u32;
    let mut v32701: u32 = (v32700 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v32702: u32 = (v32699 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v32703: u32 = (v32702 as u64).wrapping_sub(v32701 as u64)
        as u32;
    let mut v32704: u8 = (v32679 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v32705: u8 = (v32704 as u64).wrapping_sub(v32686 as u64)
        as u8;
    let mut v32706: u8 = (v32690 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v32707: u8 = (v32706 as u64).wrapping_sub(v32692 as u64)
        as u8;
    let mut v32708: u32 = (v32703 as u64 >> 1 as u64)
        as u32;
    let mut v32709: u8 = (v32707 as u64 ^ v32705 as u64) as u8;
    let mut v32710: u8 = (v32709 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v32711: u8 = (v32710 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v32712: u32 = v32711 as u32;
    let mut v32713: u64 = v32711 as u64;
    let mut v32714: u32 = (v32712 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v32715: u32 = ((v32712 as u64) << 1 as u64)
        as u32;
    let mut v32716: u32 = (v32715 as u64
        & 500 as u64 as u64) as u32;
    let mut v32717: u32 = (v32714 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v32718: u32 = (v32717 as u64).wrapping_add(v32716 as u64)
        as u32;
    let mut v32719: u64 = v32718 as u64;
    let mut v32720: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32721: u32 = (v32708 as u64 ^ v32695 as u64) as u32;
    let mut v32722: u32 = (v32721 as u64
        ^ 2724497057 as u64 as u64) as u32;
    let mut v32723: u64 = v32713 << 2 as u64;
    let mut v32724: u64 = v32723.wrapping_add(v32720);
    profile_write((*s).ctx, v32724, 4 as u64, v32719);
    let mut v32726: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v32727: u32 = v32726 as u32;
    let mut v32728: u32 = (v32722 as u64 & v32727 as u64) as u32;
    let mut v32729: u32 = ((v32728 as u64) << 1 as u64)
        as u32;
    let mut v32730: u32 = (v32729 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v32731: u32 = (v32728 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v32732: u32 = (v32731 as u64).wrapping_sub(v32730 as u64)
        as u32;
    let mut v32733: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v32734: u32 = v32733 as u32;
    let mut v32735: u32 = (v32722 as u64 & v32734 as u64) as u32;
    let mut v32736: u32 = ((v32735 as u64) << 1 as u64)
        as u32;
    let mut v32737: u32 = (v32736 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v32738: u32 = (v32735 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v32739: u32 = (v32738 as u64).wrapping_sub(v32737 as u64)
        as u32;
    let mut v32740: u32 = (v32732 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v32741: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v32742: u32 = v32741 as u32;
    let mut v32743: u32 = (v32742 as u64
        & 31 as u64 as u64) as u32;
    let mut v32744: u32 = ((v32740 as u64) << v32743) as u32;
    let mut v32745: u32 = ((v32744 as u64) << 1 as u64)
        as u32;
    let mut v32746: u32 = (v32745 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v32747: u32 = (v32739 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v32748: u32 = (v32744 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v32749: u32 = (v32748 as u64).wrapping_sub(v32746 as u64)
        as u32;
    let mut v32750: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v32751: u32 = v32750 as u32;
    let mut v32752: u32 = (v32751 as u64
        & 31 as u64 as u64) as u32;
    let mut v32753: u32 = (v32747 as u64 >> v32752) as u32;
    let mut v32754: u32 = ((v32753 as u64) << 1 as u64)
        as u32;
    let mut v32755: u32 = (v32754 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v32756: u32 = (v32753 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v32757: u32 = (v32756 as u64).wrapping_sub(v32755 as u64)
        as u32;
    let mut v32758: u32 = (v32757 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v32759: u32 = (v32749 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v32760: u32 = (v32759 as u64 | v32758 as u64) as u32;
    let mut v32761: u32 = ((v32760 as u64) << 1 as u64)
        as u32;
    let mut v32762: u32 = (v32761 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v32763: u32 = (v32760 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v32764: u32 = (v32763 as u64).wrapping_sub(v32762 as u64)
        as u32;
    let mut v32765: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v32766: u64 = v32765 ^ (*s).v14059;
    let mut v32767: u32 = v32766 as u32;
    let mut v32768: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32769: u64 = v32723.wrapping_add(v32768);
    let mut v32770: u64 = profile_read((*s).ctx, v32769, 1 as u64);
    let mut v32771: u32 = (v32764 as u64 ^ v32767 as u64) as u32;
    let mut v32772: u32 = (v32771 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v32773: u64 = v32772 as u64;
    let mut v32774: u64 = v32770 << 2 as u64;
    let mut v32775: u64 = v32774 & 1020 as u64 as u64;
    let mut v32776: u64 = v32775.wrapping_add(v32768);
    profile_write((*s).ctx, v32776, 4 as u64, v32773);
    let mut v32778: u64 = (*s)
        .v14058
        .wrapping_add(752 as u64 as u64);
    let mut v32779: u64 = profile_read((*s).ctx, v32778, 4 as u64);
    let mut v32780: u64 = v32779 ^ (*s).v14157;
    let mut v32781: u32 = v32780 as u32;
    let mut v32782: u32 = (v32781 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v32783: u64 = v32782 as u64;
    let mut v32784: u64 = v32643
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v32784);
    let mut v32786: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v32787: u32 = (v32649 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v32788: u64 = v32723.wrapping_add(v32786);
    profile_write((*s).ctx, v32788, 4 as u64, v32783);
    let mut v32790: u64 = v32787 as i32 as u64;
    let mut v32791: u64 = v32790 << 2 as u64;
    let mut v32792: u64 = v32791.wrapping_add((*s).v61);
    let mut v32793: u64 = profile_read((*s).ctx, v32792, 4 as u64);
    let mut v32794: u64 = v32793
        & 4294967295 as u64 as u64;
    let mut v32795: u8 = ((v32794 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v32795 != 0 {
        return 143 as u32
    } else {
        (*s).v68 = 192986 as u64 as u64;
        return 2 as u32;
    };
}
