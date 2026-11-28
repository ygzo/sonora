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
pub(super) unsafe fn forward_block_35(mut s: *mut forward_state) -> u32 {
    let mut v16295: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v16296: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v16297: u32 = v16296 as u32;
    let mut v16298: u32 = (v16297 as u64
        & 15 as u64 as u64) as u32;
    let mut v16299: u32 = ((v16297 as u64) << 1 as u64)
        as u32;
    let mut v16300: u32 = (v16299 as u64
        & 26 as u64 as u64) as u32;
    let mut v16301: u32 = v16295 as u32;
    let mut v16302: u32 = (v16301 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v16303: u32 = (v16298 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v16304: u32 = (v16303 as u64).wrapping_sub(v16300 as u64)
        as u32;
    let mut v16305: u64 = v16302 as i32 as u64;
    let mut v16306: u32 = (v16304 as u64 >> 1 as u64)
        as u32;
    let mut v16307: u32 = (v16306 as u64
        & 127 as u64 as u64) as u32;
    let mut v16308: u32 = (v16307 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v16309: u32 = ((v16308 as u64) << 1 as u64)
        as u32;
    let mut v16310: u32 = (v16309 as u64
        & 96 as u64 as u64) as u32;
    let mut v16311: u32 = (v16308 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v16312: u32 = (v16311 as u64).wrapping_sub(v16310 as u64)
        as u32;
    let mut v16313: u32 = (v16312 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v16314: u32 = ((v16313 as u64) << 1 as u64)
        as u32;
    let mut v16315: u32 = (v16314 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v16316: u32 = (v16313 as u64).wrapping_sub(v16315 as u64)
        as u32;
    let mut v16317: u32 = (v16316 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v16318: u32 = (v16317 as u64
        ^ 428247138 as u64 as u64) as u32;
    let mut v16319: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v16320: u32 = v16319 as u32;
    let mut v16321: u32 = (v16318 as u64 & v16320 as u64) as u32;
    let mut v16322: u32 = ((v16321 as u64) << 1 as u64)
        as u32;
    let mut v16323: u32 = (v16322 as u64
        & 206 as u64 as u64) as u32;
    let mut v16324: u32 = (v16321 as u64).wrapping_sub(v16323 as u64)
        as u32;
    let mut v16325: u8 = v16324 as u8;
    let mut v16326: u8 = (v16325 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v16327: u8 = (v16326 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v16328: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v16329: u8 = v16328 as u8;
    let mut v16330: u8 = (v16329 as u64
        & 31 as u64 as u64) as u8;
    let mut v16331: u8 = (v16327 as u64 >> v16330 as i32)
        as u8;
    let mut v16332: u64 = v16305 << 3 as u64;
    let mut v16333: u64 = v16332.wrapping_add((*s).v84);
    let mut v16334: u64 = profile_read((*s).ctx, v16333, 8 as u64);
    let mut v16335: u8 = ((v16331 as u64) << 1 as u64)
        as u8;
    let mut v16336: u8 = v16317 as u8;
    let mut v16337: u8 = (v16336 as u64
        ^ 98 as u64 as u64) as u8;
    let mut v16338: u8 = (v16335 as u64
        & 20 as u64 as u64) as u8;
    let mut v16339: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v16340: u8 = v16339 as u8;
    let mut v16341: u8 = (v16340 as u64
        & 31 as u64 as u64) as u8;
    let mut v16342: u8 = ((v16337 as u64) << v16341 as i32)
        as u8;
    let mut v16343: u8 = ((v16342 as u64) << 1 as u64)
        as u8;
    let mut v16344: u8 = (v16343 as u64
        & 100 as u64 as u64) as u8;
    let mut v16345: u64 = v16334
        .wrapping_add(18446744072017982090 as u64 as u64);
    let mut v16346: u64 = profile_read((*s).ctx, v16345, 4 as u64);
    let mut v16347: u32 = v16346 as u32;
    let mut v16348: u32 = (v16347 as u64
        ^ 2885863612 as u64 as u64) as u32;
    let mut v16349: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v16350: u32 = v16349 as u32;
    let mut v16351: u32 = (v16348 as u64 & v16350 as u64) as u32;
    let mut v16352: u32 = ((v16351 as u64) << 1 as u64)
        as u32;
    let mut v16353: u32 = (v16352 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v16354: u32 = (v16351 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v16355: u32 = (v16354 as u64).wrapping_sub(v16353 as u64)
        as u32;
    let mut v16356: u8 = (v16331 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v16357: u8 = (v16356 as u64).wrapping_sub(v16338 as u64)
        as u8;
    let mut v16358: u8 = (v16342 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v16359: u8 = (v16358 as u64).wrapping_sub(v16344 as u64)
        as u8;
    let mut v16360: u32 = (v16355 as u64 >> 1 as u64)
        as u32;
    let mut v16361: u8 = (v16359 as u64 ^ v16357 as u64) as u8;
    let mut v16362: u8 = (v16361 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v16363: u8 = (v16362 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v16364: u32 = v16363 as u32;
    let mut v16365: u64 = v16363 as u64;
    let mut v16366: u32 = (v16364 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v16367: u32 = ((v16364 as u64) << 1 as u64)
        as u32;
    let mut v16368: u32 = (v16367 as u64
        & 500 as u64 as u64) as u32;
    let mut v16369: u32 = (v16366 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v16370: u32 = (v16369 as u64).wrapping_add(v16368 as u64)
        as u32;
    let mut v16371: u64 = v16370 as u64;
    let mut v16372: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v16373: u32 = (v16360 as u64 ^ v16347 as u64) as u32;
    let mut v16374: u32 = (v16373 as u64
        ^ 2724497108 as u64 as u64) as u32;
    let mut v16375: u64 = v16365 << 2 as u64;
    let mut v16376: u64 = v16375.wrapping_add(v16372);
    profile_write((*s).ctx, v16376, 4 as u64, v16371);
    let mut v16378: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v16379: u32 = v16378 as u32;
    let mut v16380: u32 = (v16374 as u64 & v16379 as u64) as u32;
    let mut v16381: u32 = ((v16380 as u64) << 1 as u64)
        as u32;
    let mut v16382: u32 = (v16381 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v16383: u32 = (v16380 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v16384: u32 = (v16383 as u64).wrapping_sub(v16382 as u64)
        as u32;
    let mut v16385: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v16386: u32 = v16385 as u32;
    let mut v16387: u32 = (v16374 as u64 & v16386 as u64) as u32;
    let mut v16388: u32 = ((v16387 as u64) << 1 as u64)
        as u32;
    let mut v16389: u32 = (v16388 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v16390: u32 = (v16387 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v16391: u32 = (v16390 as u64).wrapping_sub(v16389 as u64)
        as u32;
    let mut v16392: u32 = (v16384 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v16393: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v16394: u32 = v16393 as u32;
    let mut v16395: u32 = (v16394 as u64
        & 31 as u64 as u64) as u32;
    let mut v16396: u32 = ((v16392 as u64) << v16395) as u32;
    let mut v16397: u32 = ((v16396 as u64) << 1 as u64)
        as u32;
    let mut v16398: u32 = (v16397 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v16399: u32 = (v16391 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v16400: u32 = (v16396 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v16401: u32 = (v16400 as u64).wrapping_sub(v16398 as u64)
        as u32;
    let mut v16402: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v16403: u32 = v16402 as u32;
    let mut v16404: u32 = (v16403 as u64
        & 31 as u64 as u64) as u32;
    let mut v16405: u32 = (v16399 as u64 >> v16404) as u32;
    let mut v16406: u32 = ((v16405 as u64) << 1 as u64)
        as u32;
    let mut v16407: u32 = (v16406 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v16408: u32 = (v16405 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v16409: u32 = (v16408 as u64).wrapping_sub(v16407 as u64)
        as u32;
    let mut v16410: u32 = (v16409 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v16411: u32 = (v16401 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v16412: u32 = (v16411 as u64 | v16410 as u64) as u32;
    let mut v16413: u32 = ((v16412 as u64) << 1 as u64)
        as u32;
    let mut v16414: u32 = (v16413 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v16415: u32 = (v16412 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v16416: u32 = (v16415 as u64).wrapping_sub(v16414 as u64)
        as u32;
    let mut v16417: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v16418: u64 = v16417 ^ (*s).v14059;
    let mut v16419: u32 = v16418 as u32;
    let mut v16420: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v16421: u64 = v16375.wrapping_add(v16420);
    let mut v16422: u64 = profile_read((*s).ctx, v16421, 1 as u64);
    let mut v16423: u32 = (v16416 as u64 ^ v16419 as u64) as u32;
    let mut v16424: u32 = (v16423 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v16425: u64 = v16424 as u64;
    let mut v16426: u64 = v16422 << 2 as u64;
    let mut v16427: u64 = v16426 & 1020 as u64 as u64;
    let mut v16428: u64 = v16427.wrapping_add(v16420);
    profile_write((*s).ctx, v16428, 4 as u64, v16425);
    let mut v16430: u64 = (*s)
        .v14058
        .wrapping_add(804 as u64 as u64);
    let mut v16431: u64 = profile_read((*s).ctx, v16430, 4 as u64);
    let mut v16432: u64 = v16431 ^ (*s).v14157;
    let mut v16433: u32 = v16432 as u32;
    let mut v16434: u32 = (v16433 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v16435: u64 = v16434 as u64;
    let mut v16436: u64 = v16295
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v16436);
    let mut v16438: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v16439: u32 = (v16301 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v16440: u64 = v16375.wrapping_add(v16438);
    profile_write((*s).ctx, v16440, 4 as u64, v16435);
    let mut v16442: u64 = v16439 as i32 as u64;
    let mut v16443: u64 = v16442 << 2 as u64;
    let mut v16444: u64 = v16443.wrapping_add((*s).v61);
    let mut v16445: u64 = profile_read((*s).ctx, v16444, 4 as u64);
    let mut v16446: u64 = v16445
        & 4294967295 as u64 as u64;
    let mut v16447: u8 = ((v16446 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v16447 != 0 {
        return 36 as u32
    } else {
        (*s).v68 = 176722 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_36(mut s: *mut forward_state) -> u32 {
    let mut v16449: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v16450: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v16451: u32 = v16450 as u32;
    let mut v16452: u32 = v16449 as u32;
    let mut v16453: u32 = (v16452 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v16454: u64 = v16453 as i32 as u64;
    let mut v16455: u32 = (v16451 as u64 >> 1 as u64)
        as u32;
    let mut v16456: u32 = (v16455 as u64
        & 8 as u64 as u64) as u32;
    let mut v16457: u32 = (v16456 as u64
        ^ 4294967279 as u64 as u64) as u32;
    let mut v16458: u32 = (v16457 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v16459: u32 = (v16458 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v16460: u32 = ((v16459 as u64) << 1 as u64)
        as u32;
    let mut v16461: u32 = (v16460 as u64
        & 1073744400 as u64 as u64) as u32;
    let mut v16462: u32 = (v16459 as u64).wrapping_sub(v16461 as u64)
        as u32;
    let mut v16463: u32 = (v16462 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v16464: u32 = (v16463 as u64
        ^ 428247165 as u64 as u64) as u32;
    let mut v16465: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v16466: u32 = v16465 as u32;
    let mut v16467: u32 = (v16464 as u64 & v16466 as u64) as u32;
    let mut v16468: u32 = ((v16467 as u64) << 1 as u64)
        as u32;
    let mut v16469: u32 = (v16468 as u64
        & 206 as u64 as u64) as u32;
    let mut v16470: u32 = (v16467 as u64).wrapping_sub(v16469 as u64)
        as u32;
    let mut v16471: u8 = v16470 as u8;
    let mut v16472: u8 = (v16471 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v16473: u8 = (v16472 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v16474: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v16475: u8 = v16474 as u8;
    let mut v16476: u8 = (v16475 as u64
        & 31 as u64 as u64) as u8;
    let mut v16477: u8 = (v16473 as u64 >> v16476 as i32)
        as u8;
    let mut v16478: u64 = v16454 << 3 as u64;
    let mut v16479: u64 = v16478.wrapping_add((*s).v84);
    let mut v16480: u64 = profile_read((*s).ctx, v16479, 8 as u64);
    let mut v16481: u8 = ((v16477 as u64) << 1 as u64)
        as u8;
    let mut v16482: u8 = v16463 as u8;
    let mut v16483: u8 = (v16482 as u64
        ^ 125 as u64 as u64) as u8;
    let mut v16484: u8 = (v16481 as u64
        & 20 as u64 as u64) as u8;
    let mut v16485: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v16486: u8 = v16485 as u8;
    let mut v16487: u8 = (v16486 as u64
        & 31 as u64 as u64) as u8;
    let mut v16488: u8 = ((v16483 as u64) << v16487 as i32)
        as u8;
    let mut v16489: u8 = ((v16488 as u64) << 1 as u64)
        as u8;
    let mut v16490: u8 = (v16489 as u64
        & 100 as u64 as u64) as u8;
    let mut v16491: u64 = v16480
        .wrapping_add(18446744072017982214 as u64 as u64);
    let mut v16492: u64 = profile_read((*s).ctx, v16491, 4 as u64);
    let mut v16493: u32 = v16492 as u32;
    let mut v16494: u32 = (v16493 as u64
        ^ 2885863587 as u64 as u64) as u32;
    let mut v16495: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v16496: u32 = v16495 as u32;
    let mut v16497: u32 = (v16494 as u64 & v16496 as u64) as u32;
    let mut v16498: u32 = ((v16497 as u64) << 1 as u64)
        as u32;
    let mut v16499: u32 = (v16498 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v16500: u32 = (v16497 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v16501: u32 = (v16500 as u64).wrapping_sub(v16499 as u64)
        as u32;
    let mut v16502: u8 = (v16477 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v16503: u8 = (v16502 as u64).wrapping_sub(v16484 as u64)
        as u8;
    let mut v16504: u8 = (v16488 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v16505: u8 = (v16504 as u64).wrapping_sub(v16490 as u64)
        as u8;
    let mut v16506: u32 = (v16501 as u64 >> 1 as u64)
        as u32;
    let mut v16507: u8 = (v16505 as u64 ^ v16503 as u64) as u8;
    let mut v16508: u8 = (v16507 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v16509: u8 = (v16508 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v16510: u32 = v16509 as u32;
    let mut v16511: u64 = v16509 as u64;
    let mut v16512: u32 = (v16510 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v16513: u32 = ((v16510 as u64) << 1 as u64)
        as u32;
    let mut v16514: u32 = (v16513 as u64
        & 500 as u64 as u64) as u32;
    let mut v16515: u32 = (v16512 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v16516: u32 = (v16515 as u64).wrapping_add(v16514 as u64)
        as u32;
    let mut v16517: u64 = v16516 as u64;
    let mut v16518: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v16519: u32 = (v16506 as u64 ^ v16493 as u64) as u32;
    let mut v16520: u32 = (v16519 as u64
        ^ 2724497099 as u64 as u64) as u32;
    let mut v16521: u64 = v16511 << 2 as u64;
    let mut v16522: u64 = v16521.wrapping_add(v16518);
    profile_write((*s).ctx, v16522, 4 as u64, v16517);
    let mut v16524: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v16525: u32 = v16524 as u32;
    let mut v16526: u32 = (v16520 as u64 & v16525 as u64) as u32;
    let mut v16527: u32 = ((v16526 as u64) << 1 as u64)
        as u32;
    let mut v16528: u32 = (v16527 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v16529: u32 = (v16526 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v16530: u32 = (v16529 as u64).wrapping_sub(v16528 as u64)
        as u32;
    let mut v16531: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v16532: u32 = v16531 as u32;
    let mut v16533: u32 = (v16520 as u64 & v16532 as u64) as u32;
    let mut v16534: u32 = ((v16533 as u64) << 1 as u64)
        as u32;
    let mut v16535: u32 = (v16534 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v16536: u32 = (v16533 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v16537: u32 = (v16536 as u64).wrapping_sub(v16535 as u64)
        as u32;
    let mut v16538: u32 = (v16530 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v16539: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v16540: u32 = v16539 as u32;
    let mut v16541: u32 = (v16540 as u64
        & 31 as u64 as u64) as u32;
    let mut v16542: u32 = ((v16538 as u64) << v16541) as u32;
    let mut v16543: u32 = ((v16542 as u64) << 1 as u64)
        as u32;
    let mut v16544: u32 = (v16543 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v16545: u32 = (v16537 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v16546: u32 = (v16542 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v16547: u32 = (v16546 as u64).wrapping_sub(v16544 as u64)
        as u32;
    let mut v16548: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v16549: u32 = v16548 as u32;
    let mut v16550: u32 = (v16549 as u64
        & 31 as u64 as u64) as u32;
    let mut v16551: u32 = (v16545 as u64 >> v16550) as u32;
    let mut v16552: u32 = ((v16551 as u64) << 1 as u64)
        as u32;
    let mut v16553: u32 = (v16552 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v16554: u32 = (v16551 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v16555: u32 = (v16554 as u64).wrapping_sub(v16553 as u64)
        as u32;
    let mut v16556: u32 = (v16555 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v16557: u32 = (v16547 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v16558: u32 = (v16557 as u64 | v16556 as u64) as u32;
    let mut v16559: u32 = ((v16558 as u64) << 1 as u64)
        as u32;
    let mut v16560: u32 = (v16559 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v16561: u32 = (v16558 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v16562: u32 = (v16561 as u64).wrapping_sub(v16560 as u64)
        as u32;
    let mut v16563: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v16564: u64 = v16563 ^ (*s).v14059;
    let mut v16565: u32 = v16564 as u32;
    let mut v16566: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v16567: u64 = v16521.wrapping_add(v16566);
    let mut v16568: u64 = profile_read((*s).ctx, v16567, 1 as u64);
    let mut v16569: u32 = (v16562 as u64 ^ v16565 as u64) as u32;
    let mut v16570: u32 = (v16569 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v16571: u64 = v16570 as u64;
    let mut v16572: u64 = v16568 << 2 as u64;
    let mut v16573: u64 = v16572 & 1020 as u64 as u64;
    let mut v16574: u64 = v16573.wrapping_add(v16566);
    profile_write((*s).ctx, v16574, 4 as u64, v16571);
    let mut v16576: u64 = (*s)
        .v14058
        .wrapping_add(856 as u64 as u64);
    let mut v16577: u64 = profile_read((*s).ctx, v16576, 4 as u64);
    let mut v16578: u64 = v16577 ^ (*s).v14157;
    let mut v16579: u32 = v16578 as u32;
    let mut v16580: u32 = (v16579 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v16581: u64 = v16580 as u64;
    let mut v16582: u64 = v16449
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v16582);
    let mut v16584: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v16585: u32 = (v16452 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v16586: u64 = v16521.wrapping_add(v16584);
    profile_write((*s).ctx, v16586, 4 as u64, v16581);
    let mut v16588: u64 = v16585 as i32 as u64;
    let mut v16589: u64 = v16588 << 2 as u64;
    let mut v16590: u64 = v16589.wrapping_add((*s).v61);
    let mut v16591: u64 = profile_read((*s).ctx, v16590, 4 as u64);
    let mut v16592: u64 = v16591
        & 4294967295 as u64 as u64;
    let mut v16593: u8 = ((v16592 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v16593 != 0 {
        return 37 as u32
    } else {
        (*s).v68 = 176874 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_37(mut s: *mut forward_state) -> u32 {
    let mut v16595: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v16596: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v16597: u32 = v16596 as u32;
    let mut v16598: u32 = (v16597 as u64
        & 17 as u64 as u64) as u32;
    let mut v16599: u32 = ((v16597 as u64) << 1 as u64)
        as u32;
    let mut v16600: u32 = (v16599 as u64
        & 2 as u64 as u64) as u32;
    let mut v16601: u32 = v16595 as u32;
    let mut v16602: u32 = (v16601 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v16603: u32 = (v16598 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v16604: u32 = (v16603 as u64).wrapping_sub(v16600 as u64)
        as u32;
    let mut v16605: u64 = v16602 as i32 as u64;
    let mut v16606: u32 = (v16604 as u64 >> 1 as u64)
        as u32;
    let mut v16607: u32 = (v16606 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v16608: u32 = (v16607 as u64)
        .wrapping_add(139225072 as u64 as u64) as u32;
    let mut v16609: u32 = (v16608 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v16610: u32 = ((v16609 as u64) << 1 as u64)
        as u32;
    let mut v16611: u32 = (v16610 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v16612: u32 = (v16609 as u64).wrapping_sub(v16611 as u64)
        as u32;
    let mut v16613: u32 = (v16612 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v16614: u32 = (v16613 as u64
        ^ 428247164 as u64 as u64) as u32;
    let mut v16615: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v16616: u32 = v16615 as u32;
    let mut v16617: u32 = (v16614 as u64 & v16616 as u64) as u32;
    let mut v16618: u32 = ((v16617 as u64) << 1 as u64)
        as u32;
    let mut v16619: u32 = (v16618 as u64
        & 206 as u64 as u64) as u32;
    let mut v16620: u32 = (v16617 as u64).wrapping_sub(v16619 as u64)
        as u32;
    let mut v16621: u8 = v16620 as u8;
    let mut v16622: u8 = (v16621 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v16623: u8 = (v16622 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v16624: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v16625: u8 = v16624 as u8;
    let mut v16626: u8 = (v16625 as u64
        & 31 as u64 as u64) as u8;
    let mut v16627: u8 = (v16623 as u64 >> v16626 as i32)
        as u8;
    let mut v16628: u64 = v16605 << 3 as u64;
    let mut v16629: u64 = v16628.wrapping_add((*s).v84);
    let mut v16630: u64 = profile_read((*s).ctx, v16629, 8 as u64);
    let mut v16631: u8 = ((v16627 as u64) << 1 as u64)
        as u8;
    let mut v16632: u8 = v16613 as u8;
    let mut v16633: u8 = (v16632 as u64
        ^ 124 as u64 as u64) as u8;
    let mut v16634: u8 = (v16631 as u64
        & 20 as u64 as u64) as u8;
    let mut v16635: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v16636: u8 = v16635 as u8;
    let mut v16637: u8 = (v16636 as u64
        & 31 as u64 as u64) as u8;
    let mut v16638: u8 = ((v16633 as u64) << v16637 as i32)
        as u8;
    let mut v16639: u8 = ((v16638 as u64) << 1 as u64)
        as u8;
    let mut v16640: u8 = (v16639 as u64
        & 100 as u64 as u64) as u8;
    let mut v16641: u64 = v16630
        .wrapping_add(18446744072017982210 as u64 as u64);
    let mut v16642: u64 = profile_read((*s).ctx, v16641, 4 as u64);
    let mut v16643: u32 = v16642 as u32;
    let mut v16644: u32 = (v16643 as u64
        ^ 2885863586 as u64 as u64) as u32;
    let mut v16645: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v16646: u32 = v16645 as u32;
    let mut v16647: u32 = (v16644 as u64 & v16646 as u64) as u32;
    let mut v16648: u32 = ((v16647 as u64) << 1 as u64)
        as u32;
    let mut v16649: u32 = (v16648 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v16650: u32 = (v16647 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v16651: u32 = (v16650 as u64).wrapping_sub(v16649 as u64)
        as u32;
    let mut v16652: u8 = (v16627 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v16653: u8 = (v16652 as u64).wrapping_sub(v16634 as u64)
        as u8;
    let mut v16654: u8 = (v16638 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v16655: u8 = (v16654 as u64).wrapping_sub(v16640 as u64)
        as u8;
    let mut v16656: u32 = (v16651 as u64 >> 1 as u64)
        as u32;
    let mut v16657: u8 = (v16655 as u64 ^ v16653 as u64) as u8;
    let mut v16658: u8 = (v16657 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v16659: u8 = (v16658 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v16660: u32 = v16659 as u32;
    let mut v16661: u64 = v16659 as u64;
    let mut v16662: u32 = (v16660 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v16663: u32 = ((v16660 as u64) << 1 as u64)
        as u32;
    let mut v16664: u32 = (v16663 as u64
        & 500 as u64 as u64) as u32;
    let mut v16665: u32 = (v16662 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v16666: u32 = (v16665 as u64).wrapping_add(v16664 as u64)
        as u32;
    let mut v16667: u64 = v16666 as u64;
    let mut v16668: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v16669: u32 = (v16656 as u64 ^ v16643 as u64) as u32;
    let mut v16670: u32 = (v16669 as u64
        ^ 2724497098 as u64 as u64) as u32;
    let mut v16671: u64 = v16661 << 2 as u64;
    let mut v16672: u64 = v16671.wrapping_add(v16668);
    profile_write((*s).ctx, v16672, 4 as u64, v16667);
    let mut v16674: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v16675: u32 = v16674 as u32;
    let mut v16676: u32 = (v16670 as u64 & v16675 as u64) as u32;
    let mut v16677: u32 = ((v16676 as u64) << 1 as u64)
        as u32;
    let mut v16678: u32 = (v16677 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v16679: u32 = (v16676 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v16680: u32 = (v16679 as u64).wrapping_sub(v16678 as u64)
        as u32;
    let mut v16681: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v16682: u32 = v16681 as u32;
    let mut v16683: u32 = (v16670 as u64 & v16682 as u64) as u32;
    let mut v16684: u32 = ((v16683 as u64) << 1 as u64)
        as u32;
    let mut v16685: u32 = (v16684 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v16686: u32 = (v16683 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v16687: u32 = (v16686 as u64).wrapping_sub(v16685 as u64)
        as u32;
    let mut v16688: u32 = (v16680 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v16689: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v16690: u32 = v16689 as u32;
    let mut v16691: u32 = (v16690 as u64
        & 31 as u64 as u64) as u32;
    let mut v16692: u32 = ((v16688 as u64) << v16691) as u32;
    let mut v16693: u32 = ((v16692 as u64) << 1 as u64)
        as u32;
    let mut v16694: u32 = (v16693 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v16695: u32 = (v16687 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v16696: u32 = (v16692 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v16697: u32 = (v16696 as u64).wrapping_sub(v16694 as u64)
        as u32;
    let mut v16698: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v16699: u32 = v16698 as u32;
    let mut v16700: u32 = (v16699 as u64
        & 31 as u64 as u64) as u32;
    let mut v16701: u32 = (v16695 as u64 >> v16700) as u32;
    let mut v16702: u32 = ((v16701 as u64) << 1 as u64)
        as u32;
    let mut v16703: u32 = (v16702 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v16704: u32 = (v16701 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v16705: u32 = (v16704 as u64).wrapping_sub(v16703 as u64)
        as u32;
    let mut v16706: u32 = (v16705 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v16707: u32 = (v16697 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v16708: u32 = (v16707 as u64 | v16706 as u64) as u32;
    let mut v16709: u32 = ((v16708 as u64) << 1 as u64)
        as u32;
    let mut v16710: u32 = (v16709 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v16711: u32 = (v16708 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v16712: u32 = (v16711 as u64).wrapping_sub(v16710 as u64)
        as u32;
    let mut v16713: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v16714: u64 = v16713 ^ (*s).v14059;
    let mut v16715: u32 = v16714 as u32;
    let mut v16716: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v16717: u64 = v16671.wrapping_add(v16716);
    let mut v16718: u64 = profile_read((*s).ctx, v16717, 1 as u64);
    let mut v16719: u32 = (v16712 as u64 ^ v16715 as u64) as u32;
    let mut v16720: u32 = (v16719 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v16721: u64 = v16720 as u64;
    let mut v16722: u64 = v16718 << 2 as u64;
    let mut v16723: u64 = v16722 & 1020 as u64 as u64;
    let mut v16724: u64 = v16723.wrapping_add(v16716);
    profile_write((*s).ctx, v16724, 4 as u64, v16721);
    let mut v16726: u64 = (*s)
        .v14058
        .wrapping_add(860 as u64 as u64);
    let mut v16727: u64 = profile_read((*s).ctx, v16726, 4 as u64);
    let mut v16728: u64 = v16727 ^ (*s).v14157;
    let mut v16729: u32 = v16728 as u32;
    let mut v16730: u32 = (v16729 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v16731: u64 = v16730 as u64;
    let mut v16732: u64 = v16595
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v16732);
    let mut v16734: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v16735: u32 = (v16601 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v16736: u64 = v16671.wrapping_add(v16734);
    profile_write((*s).ctx, v16736, 4 as u64, v16731);
    let mut v16738: u64 = v16735 as i32 as u64;
    let mut v16739: u64 = v16738 << 2 as u64;
    let mut v16740: u64 = v16739.wrapping_add((*s).v61);
    let mut v16741: u64 = profile_read((*s).ctx, v16740, 4 as u64);
    let mut v16742: u64 = v16741
        & 4294967295 as u64 as u64;
    let mut v16743: u8 = ((v16742 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v16743 != 0 {
        return 38 as u32
    } else {
        (*s).v68 = 177026 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_38(mut s: *mut forward_state) -> u32 {
    let mut v16745: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v16746: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v16747: u32 = v16746 as u32;
    let mut v16748: u32 = v16745 as u32;
    let mut v16749: u32 = (v16748 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v16750: u64 = v16749 as i32 as u64;
    let mut v16751: u32 = (v16747 as u64 >> 1 as u64)
        as u32;
    let mut v16752: u32 = (v16751 as u64
        & 9 as u64 as u64) as u32;
    let mut v16753: u32 = (v16752 as u64
        ^ 4294967279 as u64 as u64) as u32;
    let mut v16754: u32 = (v16753 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v16755: u32 = (v16754 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v16756: u32 = ((v16755 as u64) << 1 as u64)
        as u32;
    let mut v16757: u32 = (v16756 as u64
        & 1073744400 as u64 as u64) as u32;
    let mut v16758: u32 = (v16755 as u64).wrapping_sub(v16757 as u64)
        as u32;
    let mut v16759: u32 = (v16758 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v16760: u32 = (v16759 as u64
        ^ 428247167 as u64 as u64) as u32;
    let mut v16761: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v16762: u32 = v16761 as u32;
    let mut v16763: u32 = (v16760 as u64 & v16762 as u64) as u32;
    let mut v16764: u32 = ((v16763 as u64) << 1 as u64)
        as u32;
    let mut v16765: u32 = (v16764 as u64
        & 206 as u64 as u64) as u32;
    let mut v16766: u32 = (v16763 as u64).wrapping_sub(v16765 as u64)
        as u32;
    let mut v16767: u8 = v16766 as u8;
    let mut v16768: u8 = (v16767 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v16769: u8 = (v16768 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v16770: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v16771: u8 = v16770 as u8;
    let mut v16772: u8 = (v16771 as u64
        & 31 as u64 as u64) as u8;
    let mut v16773: u8 = (v16769 as u64 >> v16772 as i32)
        as u8;
    let mut v16774: u64 = v16750 << 3 as u64;
    let mut v16775: u64 = v16774.wrapping_add((*s).v84);
    let mut v16776: u64 = profile_read((*s).ctx, v16775, 8 as u64);
    let mut v16777: u8 = ((v16773 as u64) << 1 as u64)
        as u8;
    let mut v16778: u8 = v16759 as u8;
    let mut v16779: u8 = (v16778 as u64
        ^ 127 as u64 as u64) as u8;
    let mut v16780: u8 = (v16777 as u64
        & 20 as u64 as u64) as u8;
    let mut v16781: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v16782: u8 = v16781 as u8;
    let mut v16783: u8 = (v16782 as u64
        & 31 as u64 as u64) as u8;
    let mut v16784: u8 = ((v16779 as u64) << v16783 as i32)
        as u8;
    let mut v16785: u8 = ((v16784 as u64) << 1 as u64)
        as u8;
    let mut v16786: u8 = (v16785 as u64
        & 100 as u64 as u64) as u8;
    let mut v16787: u64 = v16776
        .wrapping_add(18446744072017982206 as u64 as u64);
    let mut v16788: u64 = profile_read((*s).ctx, v16787, 4 as u64);
    let mut v16789: u32 = v16788 as u32;
    let mut v16790: u32 = (v16789 as u64
        ^ 2885863585 as u64 as u64) as u32;
    let mut v16791: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v16792: u32 = v16791 as u32;
    let mut v16793: u32 = (v16790 as u64 & v16792 as u64) as u32;
    let mut v16794: u32 = ((v16793 as u64) << 1 as u64)
        as u32;
    let mut v16795: u32 = (v16794 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v16796: u32 = (v16793 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v16797: u32 = (v16796 as u64).wrapping_sub(v16795 as u64)
        as u32;
    let mut v16798: u8 = (v16773 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v16799: u8 = (v16798 as u64).wrapping_sub(v16780 as u64)
        as u8;
    let mut v16800: u8 = (v16784 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v16801: u8 = (v16800 as u64).wrapping_sub(v16786 as u64)
        as u8;
    let mut v16802: u32 = (v16797 as u64 >> 1 as u64)
        as u32;
    let mut v16803: u8 = (v16801 as u64 ^ v16799 as u64) as u8;
    let mut v16804: u8 = (v16803 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v16805: u8 = (v16804 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v16806: u32 = v16805 as u32;
    let mut v16807: u64 = v16805 as u64;
    let mut v16808: u32 = (v16806 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v16809: u32 = ((v16806 as u64) << 1 as u64)
        as u32;
    let mut v16810: u32 = (v16809 as u64
        & 500 as u64 as u64) as u32;
    let mut v16811: u32 = (v16808 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v16812: u32 = (v16811 as u64).wrapping_add(v16810 as u64)
        as u32;
    let mut v16813: u64 = v16812 as u64;
    let mut v16814: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v16815: u32 = (v16802 as u64 ^ v16789 as u64) as u32;
    let mut v16816: u32 = (v16815 as u64
        ^ 2724497097 as u64 as u64) as u32;
    let mut v16817: u64 = v16807 << 2 as u64;
    let mut v16818: u64 = v16817.wrapping_add(v16814);
    profile_write((*s).ctx, v16818, 4 as u64, v16813);
    let mut v16820: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v16821: u32 = v16820 as u32;
    let mut v16822: u32 = (v16816 as u64 & v16821 as u64) as u32;
    let mut v16823: u32 = ((v16822 as u64) << 1 as u64)
        as u32;
    let mut v16824: u32 = (v16823 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v16825: u32 = (v16822 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v16826: u32 = (v16825 as u64).wrapping_sub(v16824 as u64)
        as u32;
    let mut v16827: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v16828: u32 = v16827 as u32;
    let mut v16829: u32 = (v16816 as u64 & v16828 as u64) as u32;
    let mut v16830: u32 = ((v16829 as u64) << 1 as u64)
        as u32;
    let mut v16831: u32 = (v16830 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v16832: u32 = (v16829 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v16833: u32 = (v16832 as u64).wrapping_sub(v16831 as u64)
        as u32;
    let mut v16834: u32 = (v16826 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v16835: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v16836: u32 = v16835 as u32;
    let mut v16837: u32 = (v16836 as u64
        & 31 as u64 as u64) as u32;
    let mut v16838: u32 = ((v16834 as u64) << v16837) as u32;
    let mut v16839: u32 = ((v16838 as u64) << 1 as u64)
        as u32;
    let mut v16840: u32 = (v16839 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v16841: u32 = (v16833 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v16842: u32 = (v16838 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v16843: u32 = (v16842 as u64).wrapping_sub(v16840 as u64)
        as u32;
    let mut v16844: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v16845: u32 = v16844 as u32;
    let mut v16846: u32 = (v16845 as u64
        & 31 as u64 as u64) as u32;
    let mut v16847: u32 = (v16841 as u64 >> v16846) as u32;
    let mut v16848: u32 = ((v16847 as u64) << 1 as u64)
        as u32;
    let mut v16849: u32 = (v16848 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v16850: u32 = (v16847 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v16851: u32 = (v16850 as u64).wrapping_sub(v16849 as u64)
        as u32;
    let mut v16852: u32 = (v16851 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v16853: u32 = (v16843 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v16854: u32 = (v16853 as u64 | v16852 as u64) as u32;
    let mut v16855: u32 = ((v16854 as u64) << 1 as u64)
        as u32;
    let mut v16856: u32 = (v16855 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v16857: u32 = (v16854 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v16858: u32 = (v16857 as u64).wrapping_sub(v16856 as u64)
        as u32;
    let mut v16859: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v16860: u64 = v16859 ^ (*s).v14059;
    let mut v16861: u32 = v16860 as u32;
    let mut v16862: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v16863: u64 = v16817.wrapping_add(v16862);
    let mut v16864: u64 = profile_read((*s).ctx, v16863, 1 as u64);
    let mut v16865: u32 = (v16858 as u64 ^ v16861 as u64) as u32;
    let mut v16866: u32 = (v16865 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v16867: u64 = v16866 as u64;
    let mut v16868: u64 = v16864 << 2 as u64;
    let mut v16869: u64 = v16868 & 1020 as u64 as u64;
    let mut v16870: u64 = v16869.wrapping_add(v16862);
    profile_write((*s).ctx, v16870, 4 as u64, v16867);
    let mut v16872: u64 = (*s)
        .v14058
        .wrapping_add(848 as u64 as u64);
    let mut v16873: u64 = profile_read((*s).ctx, v16872, 4 as u64);
    let mut v16874: u64 = v16873 ^ (*s).v14157;
    let mut v16875: u32 = v16874 as u32;
    let mut v16876: u32 = (v16875 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v16877: u64 = v16876 as u64;
    let mut v16878: u64 = v16745
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v16878);
    let mut v16880: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v16881: u32 = (v16748 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v16882: u64 = v16817.wrapping_add(v16880);
    profile_write((*s).ctx, v16882, 4 as u64, v16877);
    let mut v16884: u64 = v16881 as i32 as u64;
    let mut v16885: u64 = v16884 << 2 as u64;
    let mut v16886: u64 = v16885.wrapping_add((*s).v61);
    let mut v16887: u64 = profile_read((*s).ctx, v16886, 4 as u64);
    let mut v16888: u64 = v16887
        & 4294967295 as u64 as u64;
    let mut v16889: u8 = ((v16888 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v16889 != 0 {
        return 39 as u32
    } else {
        (*s).v68 = 177178 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_39(mut s: *mut forward_state) -> u32 {
    let mut v16891: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v16892: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v16893: u32 = v16892 as u32;
    let mut v16894: u32 = (v16893 as u64
        & 19 as u64 as u64) as u32;
    let mut v16895: u32 = ((v16893 as u64) << 1 as u64)
        as u32;
    let mut v16896: u32 = (v16895 as u64
        & 2 as u64 as u64) as u32;
    let mut v16897: u32 = v16891 as u32;
    let mut v16898: u32 = (v16897 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v16899: u32 = (v16894 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v16900: u32 = (v16899 as u64).wrapping_sub(v16896 as u64)
        as u32;
    let mut v16901: u64 = v16898 as i32 as u64;
    let mut v16902: u32 = (v16900 as u64 >> 1 as u64)
        as u32;
    let mut v16903: u32 = (v16902 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v16904: u32 = ((v16903 as u64) << 1 as u64)
        as u32;
    let mut v16905: u32 = (v16904 as u64
        & 96 as u64 as u64) as u32;
    let mut v16906: u32 = (v16903 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v16907: u32 = (v16906 as u64).wrapping_sub(v16905 as u64)
        as u32;
    let mut v16908: u32 = (v16907 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v16909: u32 = ((v16908 as u64) << 1 as u64)
        as u32;
    let mut v16910: u32 = (v16909 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v16911: u32 = (v16908 as u64).wrapping_sub(v16910 as u64)
        as u32;
    let mut v16912: u32 = (v16911 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v16913: u32 = (v16912 as u64
        ^ 428247166 as u64 as u64) as u32;
    let mut v16914: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v16915: u32 = v16914 as u32;
    let mut v16916: u32 = (v16913 as u64 & v16915 as u64) as u32;
    let mut v16917: u32 = ((v16916 as u64) << 1 as u64)
        as u32;
    let mut v16918: u32 = (v16917 as u64
        & 206 as u64 as u64) as u32;
    let mut v16919: u32 = (v16916 as u64).wrapping_sub(v16918 as u64)
        as u32;
    let mut v16920: u8 = v16919 as u8;
    let mut v16921: u8 = (v16920 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v16922: u8 = (v16921 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v16923: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v16924: u8 = v16923 as u8;
    let mut v16925: u8 = (v16924 as u64
        & 31 as u64 as u64) as u8;
    let mut v16926: u8 = (v16922 as u64 >> v16925 as i32)
        as u8;
    let mut v16927: u64 = v16901 << 3 as u64;
    let mut v16928: u64 = v16927.wrapping_add((*s).v84);
    let mut v16929: u64 = profile_read((*s).ctx, v16928, 8 as u64);
    let mut v16930: u8 = ((v16926 as u64) << 1 as u64)
        as u8;
    let mut v16931: u8 = v16912 as u8;
    let mut v16932: u8 = (v16931 as u64
        ^ 126 as u64 as u64) as u8;
    let mut v16933: u8 = (v16930 as u64
        & 20 as u64 as u64) as u8;
    let mut v16934: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v16935: u8 = v16934 as u8;
    let mut v16936: u8 = (v16935 as u64
        & 31 as u64 as u64) as u8;
    let mut v16937: u8 = ((v16932 as u64) << v16936 as i32)
        as u8;
    let mut v16938: u8 = ((v16937 as u64) << 1 as u64)
        as u8;
    let mut v16939: u8 = (v16938 as u64
        & 100 as u64 as u64) as u8;
    let mut v16940: u64 = v16929
        .wrapping_add(18446744072017982202 as u64 as u64);
    let mut v16941: u64 = profile_read((*s).ctx, v16940, 4 as u64);
    let mut v16942: u32 = v16941 as u32;
    let mut v16943: u32 = (v16942 as u64
        ^ 2885863584 as u64 as u64) as u32;
    let mut v16944: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v16945: u32 = v16944 as u32;
    let mut v16946: u32 = (v16943 as u64 & v16945 as u64) as u32;
    let mut v16947: u32 = ((v16946 as u64) << 1 as u64)
        as u32;
    let mut v16948: u32 = (v16947 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v16949: u32 = (v16946 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v16950: u32 = (v16949 as u64).wrapping_sub(v16948 as u64)
        as u32;
    let mut v16951: u8 = (v16926 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v16952: u8 = (v16951 as u64).wrapping_sub(v16933 as u64)
        as u8;
    let mut v16953: u8 = (v16937 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v16954: u8 = (v16953 as u64).wrapping_sub(v16939 as u64)
        as u8;
    let mut v16955: u32 = (v16950 as u64 >> 1 as u64)
        as u32;
    let mut v16956: u8 = (v16954 as u64 ^ v16952 as u64) as u8;
    let mut v16957: u8 = (v16956 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v16958: u8 = (v16957 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v16959: u32 = v16958 as u32;
    let mut v16960: u64 = v16958 as u64;
    let mut v16961: u32 = (v16959 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v16962: u32 = ((v16959 as u64) << 1 as u64)
        as u32;
    let mut v16963: u32 = (v16962 as u64
        & 500 as u64 as u64) as u32;
    let mut v16964: u32 = (v16961 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v16965: u32 = (v16964 as u64).wrapping_add(v16963 as u64)
        as u32;
    let mut v16966: u64 = v16965 as u64;
    let mut v16967: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v16968: u32 = (v16955 as u64 ^ v16942 as u64) as u32;
    let mut v16969: u32 = (v16968 as u64
        ^ 2724497096 as u64 as u64) as u32;
    let mut v16970: u64 = v16960 << 2 as u64;
    let mut v16971: u64 = v16970.wrapping_add(v16967);
    profile_write((*s).ctx, v16971, 4 as u64, v16966);
    let mut v16973: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v16974: u32 = v16973 as u32;
    let mut v16975: u32 = (v16969 as u64 & v16974 as u64) as u32;
    let mut v16976: u32 = ((v16975 as u64) << 1 as u64)
        as u32;
    let mut v16977: u32 = (v16976 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v16978: u32 = (v16975 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v16979: u32 = (v16978 as u64).wrapping_sub(v16977 as u64)
        as u32;
    let mut v16980: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v16981: u32 = v16980 as u32;
    let mut v16982: u32 = (v16969 as u64 & v16981 as u64) as u32;
    let mut v16983: u32 = ((v16982 as u64) << 1 as u64)
        as u32;
    let mut v16984: u32 = (v16983 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v16985: u32 = (v16982 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v16986: u32 = (v16985 as u64).wrapping_sub(v16984 as u64)
        as u32;
    let mut v16987: u32 = (v16979 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v16988: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v16989: u32 = v16988 as u32;
    let mut v16990: u32 = (v16989 as u64
        & 31 as u64 as u64) as u32;
    let mut v16991: u32 = ((v16987 as u64) << v16990) as u32;
    let mut v16992: u32 = ((v16991 as u64) << 1 as u64)
        as u32;
    let mut v16993: u32 = (v16992 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v16994: u32 = (v16986 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v16995: u32 = (v16991 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v16996: u32 = (v16995 as u64).wrapping_sub(v16993 as u64)
        as u32;
    let mut v16997: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v16998: u32 = v16997 as u32;
    let mut v16999: u32 = (v16998 as u64
        & 31 as u64 as u64) as u32;
    let mut v17000: u32 = (v16994 as u64 >> v16999) as u32;
    let mut v17001: u32 = ((v17000 as u64) << 1 as u64)
        as u32;
    let mut v17002: u32 = (v17001 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v17003: u32 = (v17000 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v17004: u32 = (v17003 as u64).wrapping_sub(v17002 as u64)
        as u32;
    let mut v17005: u32 = (v17004 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v17006: u32 = (v16996 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v17007: u32 = (v17006 as u64 | v17005 as u64) as u32;
    let mut v17008: u32 = ((v17007 as u64) << 1 as u64)
        as u32;
    let mut v17009: u32 = (v17008 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v17010: u32 = (v17007 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v17011: u32 = (v17010 as u64).wrapping_sub(v17009 as u64)
        as u32;
    let mut v17012: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v17013: u64 = v17012 ^ (*s).v14059;
    let mut v17014: u32 = v17013 as u32;
    let mut v17015: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17016: u64 = v16970.wrapping_add(v17015);
    let mut v17017: u64 = profile_read((*s).ctx, v17016, 1 as u64);
    let mut v17018: u32 = (v17011 as u64 ^ v17014 as u64) as u32;
    let mut v17019: u32 = (v17018 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v17020: u64 = v17019 as u64;
    let mut v17021: u64 = v17017 << 2 as u64;
    let mut v17022: u64 = v17021 & 1020 as u64 as u64;
    let mut v17023: u64 = v17022.wrapping_add(v17015);
    profile_write((*s).ctx, v17023, 4 as u64, v17020);
    let mut v17025: u64 = (*s)
        .v14058
        .wrapping_add(852 as u64 as u64);
    let mut v17026: u64 = profile_read((*s).ctx, v17025, 4 as u64);
    let mut v17027: u64 = v17026 ^ (*s).v14157;
    let mut v17028: u32 = v17027 as u32;
    let mut v17029: u32 = (v17028 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v17030: u64 = v17029 as u64;
    let mut v17031: u64 = v16891
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v17031);
    let mut v17033: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v17034: u32 = (v16897 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v17035: u64 = v16970.wrapping_add(v17033);
    profile_write((*s).ctx, v17035, 4 as u64, v17030);
    let mut v17037: u64 = v17034 as i32 as u64;
    let mut v17038: u64 = v17037 << 2 as u64;
    let mut v17039: u64 = v17038.wrapping_add((*s).v61);
    let mut v17040: u64 = profile_read((*s).ctx, v17039, 4 as u64);
    let mut v17041: u64 = v17040
        & 4294967295 as u64 as u64;
    let mut v17042: u8 = ((v17041 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v17042 != 0 {
        return 40 as u32
    } else {
        (*s).v68 = 177330 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_40(mut s: *mut forward_state) -> u32 {
    let mut v17044: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v17045: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v17046: u32 = v17045 as u32;
    let mut v17047: u32 = (v17046 as u64
        & 20 as u64 as u64) as u32;
    let mut v17048: u32 = ((v17046 as u64) << 1 as u64)
        as u32;
    let mut v17049: u32 = (v17048 as u64
        & 8 as u64 as u64) as u32;
    let mut v17050: u32 = v17044 as u32;
    let mut v17051: u32 = (v17050 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v17052: u32 = (v17047 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v17053: u32 = (v17052 as u64).wrapping_sub(v17049 as u64)
        as u32;
    let mut v17054: u64 = v17051 as i32 as u64;
    let mut v17055: u32 = (v17053 as u64 >> 1 as u64)
        as u32;
    let mut v17056: u32 = (v17055 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v17057: u32 = ((v17056 as u64) << 1 as u64)
        as u32;
    let mut v17058: u32 = (v17057 as u64
        & 96 as u64 as u64) as u32;
    let mut v17059: u32 = (v17056 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v17060: u32 = (v17059 as u64).wrapping_sub(v17058 as u64)
        as u32;
    let mut v17061: u32 = (v17060 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v17062: u32 = ((v17061 as u64) << 1 as u64)
        as u32;
    let mut v17063: u32 = (v17062 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v17064: u32 = (v17061 as u64).wrapping_sub(v17063 as u64)
        as u32;
    let mut v17065: u32 = (v17064 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v17066: u32 = (v17065 as u64
        ^ 428247161 as u64 as u64) as u32;
    let mut v17067: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v17068: u32 = v17067 as u32;
    let mut v17069: u32 = (v17066 as u64 & v17068 as u64) as u32;
    let mut v17070: u32 = ((v17069 as u64) << 1 as u64)
        as u32;
    let mut v17071: u32 = (v17070 as u64
        & 206 as u64 as u64) as u32;
    let mut v17072: u32 = (v17069 as u64).wrapping_sub(v17071 as u64)
        as u32;
    let mut v17073: u8 = v17072 as u8;
    let mut v17074: u8 = (v17073 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v17075: u8 = (v17074 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v17076: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v17077: u8 = v17076 as u8;
    let mut v17078: u8 = (v17077 as u64
        & 31 as u64 as u64) as u8;
    let mut v17079: u8 = (v17075 as u64 >> v17078 as i32)
        as u8;
    let mut v17080: u64 = v17054 << 3 as u64;
    let mut v17081: u64 = v17080.wrapping_add((*s).v84);
    let mut v17082: u64 = profile_read((*s).ctx, v17081, 8 as u64);
    let mut v17083: u8 = ((v17079 as u64) << 1 as u64)
        as u8;
    let mut v17084: u8 = v17065 as u8;
    let mut v17085: u8 = (v17084 as u64
        ^ 121 as u64 as u64) as u8;
    let mut v17086: u8 = (v17083 as u64
        & 20 as u64 as u64) as u8;
    let mut v17087: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v17088: u8 = v17087 as u8;
    let mut v17089: u8 = (v17088 as u64
        & 31 as u64 as u64) as u8;
    let mut v17090: u8 = ((v17085 as u64) << v17089 as i32)
        as u8;
    let mut v17091: u8 = ((v17090 as u64) << 1 as u64)
        as u8;
    let mut v17092: u8 = (v17091 as u64
        & 100 as u64 as u64) as u8;
    let mut v17093: u64 = v17082
        .wrapping_add(18446744072017982198 as u64 as u64);
    let mut v17094: u64 = profile_read((*s).ctx, v17093, 4 as u64);
    let mut v17095: u32 = v17094 as u32;
    let mut v17096: u32 = (v17095 as u64
        ^ 2885863591 as u64 as u64) as u32;
    let mut v17097: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v17098: u32 = v17097 as u32;
    let mut v17099: u32 = (v17096 as u64 & v17098 as u64) as u32;
    let mut v17100: u32 = ((v17099 as u64) << 1 as u64)
        as u32;
    let mut v17101: u32 = (v17100 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v17102: u32 = (v17099 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v17103: u32 = (v17102 as u64).wrapping_sub(v17101 as u64)
        as u32;
    let mut v17104: u8 = (v17079 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v17105: u8 = (v17104 as u64).wrapping_sub(v17086 as u64)
        as u8;
    let mut v17106: u8 = (v17090 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v17107: u8 = (v17106 as u64).wrapping_sub(v17092 as u64)
        as u8;
    let mut v17108: u32 = (v17103 as u64 >> 1 as u64)
        as u32;
    let mut v17109: u8 = (v17107 as u64 ^ v17105 as u64) as u8;
    let mut v17110: u8 = (v17109 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v17111: u8 = (v17110 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v17112: u32 = v17111 as u32;
    let mut v17113: u64 = v17111 as u64;
    let mut v17114: u32 = (v17112 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v17115: u32 = ((v17112 as u64) << 1 as u64)
        as u32;
    let mut v17116: u32 = (v17115 as u64
        & 500 as u64 as u64) as u32;
    let mut v17117: u32 = (v17114 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v17118: u32 = (v17117 as u64).wrapping_add(v17116 as u64)
        as u32;
    let mut v17119: u64 = v17118 as u64;
    let mut v17120: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17121: u32 = (v17108 as u64 ^ v17095 as u64) as u32;
    let mut v17122: u32 = (v17121 as u64
        ^ 2724497103 as u64 as u64) as u32;
    let mut v17123: u64 = v17113 << 2 as u64;
    let mut v17124: u64 = v17123.wrapping_add(v17120);
    profile_write((*s).ctx, v17124, 4 as u64, v17119);
    let mut v17126: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v17127: u32 = v17126 as u32;
    let mut v17128: u32 = (v17122 as u64 & v17127 as u64) as u32;
    let mut v17129: u32 = ((v17128 as u64) << 1 as u64)
        as u32;
    let mut v17130: u32 = (v17129 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v17131: u32 = (v17128 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v17132: u32 = (v17131 as u64).wrapping_sub(v17130 as u64)
        as u32;
    let mut v17133: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v17134: u32 = v17133 as u32;
    let mut v17135: u32 = (v17122 as u64 & v17134 as u64) as u32;
    let mut v17136: u32 = ((v17135 as u64) << 1 as u64)
        as u32;
    let mut v17137: u32 = (v17136 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v17138: u32 = (v17135 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v17139: u32 = (v17138 as u64).wrapping_sub(v17137 as u64)
        as u32;
    let mut v17140: u32 = (v17132 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v17141: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v17142: u32 = v17141 as u32;
    let mut v17143: u32 = (v17142 as u64
        & 31 as u64 as u64) as u32;
    let mut v17144: u32 = ((v17140 as u64) << v17143) as u32;
    let mut v17145: u32 = ((v17144 as u64) << 1 as u64)
        as u32;
    let mut v17146: u32 = (v17145 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v17147: u32 = (v17139 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v17148: u32 = (v17144 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v17149: u32 = (v17148 as u64).wrapping_sub(v17146 as u64)
        as u32;
    let mut v17150: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v17151: u32 = v17150 as u32;
    let mut v17152: u32 = (v17151 as u64
        & 31 as u64 as u64) as u32;
    let mut v17153: u32 = (v17147 as u64 >> v17152) as u32;
    let mut v17154: u32 = ((v17153 as u64) << 1 as u64)
        as u32;
    let mut v17155: u32 = (v17154 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v17156: u32 = (v17153 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v17157: u32 = (v17156 as u64).wrapping_sub(v17155 as u64)
        as u32;
    let mut v17158: u32 = (v17157 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v17159: u32 = (v17149 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v17160: u32 = (v17159 as u64 | v17158 as u64) as u32;
    let mut v17161: u32 = ((v17160 as u64) << 1 as u64)
        as u32;
    let mut v17162: u32 = (v17161 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v17163: u32 = (v17160 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v17164: u32 = (v17163 as u64).wrapping_sub(v17162 as u64)
        as u32;
    let mut v17165: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v17166: u64 = v17165 ^ (*s).v14059;
    let mut v17167: u32 = v17166 as u32;
    let mut v17168: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17169: u64 = v17123.wrapping_add(v17168);
    let mut v17170: u64 = profile_read((*s).ctx, v17169, 1 as u64);
    let mut v17171: u32 = (v17164 as u64 ^ v17167 as u64) as u32;
    let mut v17172: u32 = (v17171 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v17173: u64 = v17172 as u64;
    let mut v17174: u64 = v17170 << 2 as u64;
    let mut v17175: u64 = v17174 & 1020 as u64 as u64;
    let mut v17176: u64 = v17175.wrapping_add(v17168);
    profile_write((*s).ctx, v17176, 4 as u64, v17173);
    let mut v17178: u64 = (*s)
        .v14058
        .wrapping_add(840 as u64 as u64);
    let mut v17179: u64 = profile_read((*s).ctx, v17178, 4 as u64);
    let mut v17180: u64 = v17179 ^ (*s).v14157;
    let mut v17181: u32 = v17180 as u32;
    let mut v17182: u32 = (v17181 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v17183: u64 = v17182 as u64;
    let mut v17184: u64 = v17044
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v17184);
    let mut v17186: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v17187: u32 = (v17050 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v17188: u64 = v17123.wrapping_add(v17186);
    profile_write((*s).ctx, v17188, 4 as u64, v17183);
    let mut v17190: u64 = v17187 as i32 as u64;
    let mut v17191: u64 = v17190 << 2 as u64;
    let mut v17192: u64 = v17191.wrapping_add((*s).v61);
    let mut v17193: u64 = profile_read((*s).ctx, v17192, 4 as u64);
    let mut v17194: u64 = v17193
        & 4294967295 as u64 as u64;
    let mut v17195: u8 = ((v17194 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v17195 != 0 {
        return 41 as u32
    } else {
        (*s).v68 = 177482 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_41(mut s: *mut forward_state) -> u32 {
    let mut v17197: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v17198: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v17199: u32 = v17198 as u32;
    let mut v17200: u32 = (v17199 as u64
        & 21 as u64 as u64) as u32;
    let mut v17201: u32 = ((v17199 as u64) << 1 as u64)
        as u32;
    let mut v17202: u32 = (v17201 as u64
        & 10 as u64 as u64) as u32;
    let mut v17203: u32 = v17197 as u32;
    let mut v17204: u32 = (v17203 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v17205: u32 = (v17200 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v17206: u32 = (v17205 as u64).wrapping_sub(v17202 as u64)
        as u32;
    let mut v17207: u64 = v17204 as i32 as u64;
    let mut v17208: u32 = (v17206 as u64 >> 1 as u64)
        as u32;
    let mut v17209: u32 = (v17208 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v17210: u32 = ((v17209 as u64) << 1 as u64)
        as u32;
    let mut v17211: u32 = (v17210 as u64
        & 96 as u64 as u64) as u32;
    let mut v17212: u32 = (v17209 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v17213: u32 = (v17212 as u64).wrapping_sub(v17211 as u64)
        as u32;
    let mut v17214: u32 = (v17213 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v17215: u32 = ((v17214 as u64) << 1 as u64)
        as u32;
    let mut v17216: u32 = (v17215 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v17217: u32 = (v17214 as u64).wrapping_sub(v17216 as u64)
        as u32;
    let mut v17218: u32 = (v17217 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v17219: u32 = (v17218 as u64
        ^ 428247160 as u64 as u64) as u32;
    let mut v17220: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v17221: u32 = v17220 as u32;
    let mut v17222: u32 = (v17219 as u64 & v17221 as u64) as u32;
    let mut v17223: u32 = ((v17222 as u64) << 1 as u64)
        as u32;
    let mut v17224: u32 = (v17223 as u64
        & 206 as u64 as u64) as u32;
    let mut v17225: u32 = (v17222 as u64).wrapping_sub(v17224 as u64)
        as u32;
    let mut v17226: u8 = v17225 as u8;
    let mut v17227: u8 = (v17226 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v17228: u8 = (v17227 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v17229: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v17230: u8 = v17229 as u8;
    let mut v17231: u8 = (v17230 as u64
        & 31 as u64 as u64) as u8;
    let mut v17232: u8 = (v17228 as u64 >> v17231 as i32)
        as u8;
    let mut v17233: u64 = v17207 << 3 as u64;
    let mut v17234: u64 = v17233.wrapping_add((*s).v84);
    let mut v17235: u64 = profile_read((*s).ctx, v17234, 8 as u64);
    let mut v17236: u8 = ((v17232 as u64) << 1 as u64)
        as u8;
    let mut v17237: u8 = v17218 as u8;
    let mut v17238: u8 = (v17237 as u64
        ^ 120 as u64 as u64) as u8;
    let mut v17239: u8 = (v17236 as u64
        & 20 as u64 as u64) as u8;
    let mut v17240: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v17241: u8 = v17240 as u8;
    let mut v17242: u8 = (v17241 as u64
        & 31 as u64 as u64) as u8;
    let mut v17243: u8 = ((v17238 as u64) << v17242 as i32)
        as u8;
    let mut v17244: u8 = ((v17243 as u64) << 1 as u64)
        as u8;
    let mut v17245: u8 = (v17244 as u64
        & 100 as u64 as u64) as u8;
    let mut v17246: u64 = v17235
        .wrapping_add(18446744072017982194 as u64 as u64);
    let mut v17247: u64 = profile_read((*s).ctx, v17246, 4 as u64);
    let mut v17248: u32 = v17247 as u32;
    let mut v17249: u32 = (v17248 as u64
        ^ 2885863590 as u64 as u64) as u32;
    let mut v17250: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v17251: u32 = v17250 as u32;
    let mut v17252: u32 = (v17249 as u64 & v17251 as u64) as u32;
    let mut v17253: u32 = ((v17252 as u64) << 1 as u64)
        as u32;
    let mut v17254: u32 = (v17253 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v17255: u32 = (v17252 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v17256: u32 = (v17255 as u64).wrapping_sub(v17254 as u64)
        as u32;
    let mut v17257: u8 = (v17232 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v17258: u8 = (v17257 as u64).wrapping_sub(v17239 as u64)
        as u8;
    let mut v17259: u8 = (v17243 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v17260: u8 = (v17259 as u64).wrapping_sub(v17245 as u64)
        as u8;
    let mut v17261: u32 = (v17256 as u64 >> 1 as u64)
        as u32;
    let mut v17262: u8 = (v17260 as u64 ^ v17258 as u64) as u8;
    let mut v17263: u8 = (v17262 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v17264: u8 = (v17263 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v17265: u32 = v17264 as u32;
    let mut v17266: u64 = v17264 as u64;
    let mut v17267: u32 = (v17265 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v17268: u32 = ((v17265 as u64) << 1 as u64)
        as u32;
    let mut v17269: u32 = (v17268 as u64
        & 500 as u64 as u64) as u32;
    let mut v17270: u32 = (v17267 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v17271: u32 = (v17270 as u64).wrapping_add(v17269 as u64)
        as u32;
    let mut v17272: u64 = v17271 as u64;
    let mut v17273: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17274: u32 = (v17261 as u64 ^ v17248 as u64) as u32;
    let mut v17275: u32 = (v17274 as u64
        ^ 2724497102 as u64 as u64) as u32;
    let mut v17276: u64 = v17266 << 2 as u64;
    let mut v17277: u64 = v17276.wrapping_add(v17273);
    profile_write((*s).ctx, v17277, 4 as u64, v17272);
    let mut v17279: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v17280: u32 = v17279 as u32;
    let mut v17281: u32 = (v17275 as u64 & v17280 as u64) as u32;
    let mut v17282: u32 = ((v17281 as u64) << 1 as u64)
        as u32;
    let mut v17283: u32 = (v17282 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v17284: u32 = (v17281 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v17285: u32 = (v17284 as u64).wrapping_sub(v17283 as u64)
        as u32;
    let mut v17286: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v17287: u32 = v17286 as u32;
    let mut v17288: u32 = (v17275 as u64 & v17287 as u64) as u32;
    let mut v17289: u32 = ((v17288 as u64) << 1 as u64)
        as u32;
    let mut v17290: u32 = (v17289 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v17291: u32 = (v17288 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v17292: u32 = (v17291 as u64).wrapping_sub(v17290 as u64)
        as u32;
    let mut v17293: u32 = (v17285 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v17294: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v17295: u32 = v17294 as u32;
    let mut v17296: u32 = (v17295 as u64
        & 31 as u64 as u64) as u32;
    let mut v17297: u32 = ((v17293 as u64) << v17296) as u32;
    let mut v17298: u32 = ((v17297 as u64) << 1 as u64)
        as u32;
    let mut v17299: u32 = (v17298 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v17300: u32 = (v17292 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v17301: u32 = (v17297 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v17302: u32 = (v17301 as u64).wrapping_sub(v17299 as u64)
        as u32;
    let mut v17303: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v17304: u32 = v17303 as u32;
    let mut v17305: u32 = (v17304 as u64
        & 31 as u64 as u64) as u32;
    let mut v17306: u32 = (v17300 as u64 >> v17305) as u32;
    let mut v17307: u32 = ((v17306 as u64) << 1 as u64)
        as u32;
    let mut v17308: u32 = (v17307 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v17309: u32 = (v17306 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v17310: u32 = (v17309 as u64).wrapping_sub(v17308 as u64)
        as u32;
    let mut v17311: u32 = (v17310 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v17312: u32 = (v17302 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v17313: u32 = (v17312 as u64 | v17311 as u64) as u32;
    let mut v17314: u32 = ((v17313 as u64) << 1 as u64)
        as u32;
    let mut v17315: u32 = (v17314 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v17316: u32 = (v17313 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v17317: u32 = (v17316 as u64).wrapping_sub(v17315 as u64)
        as u32;
    let mut v17318: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v17319: u64 = v17318 ^ (*s).v14059;
    let mut v17320: u32 = v17319 as u32;
    let mut v17321: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17322: u64 = v17276.wrapping_add(v17321);
    let mut v17323: u64 = profile_read((*s).ctx, v17322, 1 as u64);
    let mut v17324: u32 = (v17317 as u64 ^ v17320 as u64) as u32;
    let mut v17325: u32 = (v17324 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v17326: u64 = v17325 as u64;
    let mut v17327: u64 = v17323 << 2 as u64;
    let mut v17328: u64 = v17327 & 1020 as u64 as u64;
    let mut v17329: u64 = v17328.wrapping_add(v17321);
    profile_write((*s).ctx, v17329, 4 as u64, v17326);
    let mut v17331: u64 = (*s)
        .v14058
        .wrapping_add(844 as u64 as u64);
    let mut v17332: u64 = profile_read((*s).ctx, v17331, 4 as u64);
    let mut v17333: u64 = v17332 ^ (*s).v14157;
    let mut v17334: u32 = v17333 as u32;
    let mut v17335: u32 = (v17334 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v17336: u64 = v17335 as u64;
    let mut v17337: u64 = v17197
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v17337);
    let mut v17339: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v17340: u32 = (v17203 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v17341: u64 = v17276.wrapping_add(v17339);
    profile_write((*s).ctx, v17341, 4 as u64, v17336);
    let mut v17343: u64 = v17340 as i32 as u64;
    let mut v17344: u64 = v17343 << 2 as u64;
    let mut v17345: u64 = v17344.wrapping_add((*s).v61);
    let mut v17346: u64 = profile_read((*s).ctx, v17345, 4 as u64);
    let mut v17347: u64 = v17346
        & 4294967295 as u64 as u64;
    let mut v17348: u8 = ((v17347 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v17348 != 0 {
        return 42 as u32
    } else {
        (*s).v68 = 177634 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_42(mut s: *mut forward_state) -> u32 {
    let mut v17350: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v17351: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v17352: u32 = v17351 as u32;
    let mut v17353: u32 = (v17352 as u64
        & 22 as u64 as u64) as u32;
    let mut v17354: u32 = ((v17352 as u64) << 1 as u64)
        as u32;
    let mut v17355: u32 = (v17354 as u64
        & 8 as u64 as u64) as u32;
    let mut v17356: u32 = v17350 as u32;
    let mut v17357: u32 = (v17356 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v17358: u32 = (v17353 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v17359: u32 = (v17358 as u64).wrapping_sub(v17355 as u64)
        as u32;
    let mut v17360: u64 = v17357 as i32 as u64;
    let mut v17361: u32 = (v17359 as u64 >> 1 as u64)
        as u32;
    let mut v17362: u32 = (v17361 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v17363: u32 = ((v17362 as u64) << 1 as u64)
        as u32;
    let mut v17364: u32 = (v17363 as u64
        & 96 as u64 as u64) as u32;
    let mut v17365: u32 = (v17362 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v17366: u32 = (v17365 as u64).wrapping_sub(v17364 as u64)
        as u32;
    let mut v17367: u32 = (v17366 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v17368: u32 = ((v17367 as u64) << 1 as u64)
        as u32;
    let mut v17369: u32 = (v17368 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v17370: u32 = (v17367 as u64).wrapping_sub(v17369 as u64)
        as u32;
    let mut v17371: u32 = (v17370 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v17372: u32 = (v17371 as u64
        ^ 428247163 as u64 as u64) as u32;
    let mut v17373: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v17374: u32 = v17373 as u32;
    let mut v17375: u32 = (v17372 as u64 & v17374 as u64) as u32;
    let mut v17376: u32 = ((v17375 as u64) << 1 as u64)
        as u32;
    let mut v17377: u32 = (v17376 as u64
        & 206 as u64 as u64) as u32;
    let mut v17378: u32 = (v17375 as u64).wrapping_sub(v17377 as u64)
        as u32;
    let mut v17379: u8 = v17378 as u8;
    let mut v17380: u8 = (v17379 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v17381: u8 = (v17380 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v17382: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v17383: u8 = v17382 as u8;
    let mut v17384: u8 = (v17383 as u64
        & 31 as u64 as u64) as u8;
    let mut v17385: u8 = (v17381 as u64 >> v17384 as i32)
        as u8;
    let mut v17386: u64 = v17360 << 3 as u64;
    let mut v17387: u64 = v17386.wrapping_add((*s).v84);
    let mut v17388: u64 = profile_read((*s).ctx, v17387, 8 as u64);
    let mut v17389: u8 = ((v17385 as u64) << 1 as u64)
        as u8;
    let mut v17390: u8 = v17371 as u8;
    let mut v17391: u8 = (v17390 as u64
        ^ 123 as u64 as u64) as u8;
    let mut v17392: u8 = (v17389 as u64
        & 20 as u64 as u64) as u8;
    let mut v17393: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v17394: u8 = v17393 as u8;
    let mut v17395: u8 = (v17394 as u64
        & 31 as u64 as u64) as u8;
    let mut v17396: u8 = ((v17391 as u64) << v17395 as i32)
        as u8;
    let mut v17397: u8 = ((v17396 as u64) << 1 as u64)
        as u8;
    let mut v17398: u8 = (v17397 as u64
        & 100 as u64 as u64) as u8;
    let mut v17399: u64 = v17388
        .wrapping_add(18446744072017982190 as u64 as u64);
    let mut v17400: u64 = profile_read((*s).ctx, v17399, 4 as u64);
    let mut v17401: u32 = v17400 as u32;
    let mut v17402: u32 = (v17401 as u64
        ^ 2885863589 as u64 as u64) as u32;
    let mut v17403: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v17404: u32 = v17403 as u32;
    let mut v17405: u32 = (v17402 as u64 & v17404 as u64) as u32;
    let mut v17406: u32 = ((v17405 as u64) << 1 as u64)
        as u32;
    let mut v17407: u32 = (v17406 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v17408: u32 = (v17405 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v17409: u32 = (v17408 as u64).wrapping_sub(v17407 as u64)
        as u32;
    let mut v17410: u8 = (v17385 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v17411: u8 = (v17410 as u64).wrapping_sub(v17392 as u64)
        as u8;
    let mut v17412: u8 = (v17396 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v17413: u8 = (v17412 as u64).wrapping_sub(v17398 as u64)
        as u8;
    let mut v17414: u32 = (v17409 as u64 >> 1 as u64)
        as u32;
    let mut v17415: u8 = (v17413 as u64 ^ v17411 as u64) as u8;
    let mut v17416: u8 = (v17415 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v17417: u8 = (v17416 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v17418: u32 = v17417 as u32;
    let mut v17419: u64 = v17417 as u64;
    let mut v17420: u32 = (v17418 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v17421: u32 = ((v17418 as u64) << 1 as u64)
        as u32;
    let mut v17422: u32 = (v17421 as u64
        & 500 as u64 as u64) as u32;
    let mut v17423: u32 = (v17420 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v17424: u32 = (v17423 as u64).wrapping_add(v17422 as u64)
        as u32;
    let mut v17425: u64 = v17424 as u64;
    let mut v17426: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17427: u32 = (v17414 as u64 ^ v17401 as u64) as u32;
    let mut v17428: u32 = (v17427 as u64
        ^ 2724497101 as u64 as u64) as u32;
    let mut v17429: u64 = v17419 << 2 as u64;
    let mut v17430: u64 = v17429.wrapping_add(v17426);
    profile_write((*s).ctx, v17430, 4 as u64, v17425);
    let mut v17432: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v17433: u32 = v17432 as u32;
    let mut v17434: u32 = (v17428 as u64 & v17433 as u64) as u32;
    let mut v17435: u32 = ((v17434 as u64) << 1 as u64)
        as u32;
    let mut v17436: u32 = (v17435 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v17437: u32 = (v17434 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v17438: u32 = (v17437 as u64).wrapping_sub(v17436 as u64)
        as u32;
    let mut v17439: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v17440: u32 = v17439 as u32;
    let mut v17441: u32 = (v17428 as u64 & v17440 as u64) as u32;
    let mut v17442: u32 = ((v17441 as u64) << 1 as u64)
        as u32;
    let mut v17443: u32 = (v17442 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v17444: u32 = (v17441 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v17445: u32 = (v17444 as u64).wrapping_sub(v17443 as u64)
        as u32;
    let mut v17446: u32 = (v17438 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v17447: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v17448: u32 = v17447 as u32;
    let mut v17449: u32 = (v17448 as u64
        & 31 as u64 as u64) as u32;
    let mut v17450: u32 = ((v17446 as u64) << v17449) as u32;
    let mut v17451: u32 = ((v17450 as u64) << 1 as u64)
        as u32;
    let mut v17452: u32 = (v17451 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v17453: u32 = (v17445 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v17454: u32 = (v17450 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v17455: u32 = (v17454 as u64).wrapping_sub(v17452 as u64)
        as u32;
    let mut v17456: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v17457: u32 = v17456 as u32;
    let mut v17458: u32 = (v17457 as u64
        & 31 as u64 as u64) as u32;
    let mut v17459: u32 = (v17453 as u64 >> v17458) as u32;
    let mut v17460: u32 = ((v17459 as u64) << 1 as u64)
        as u32;
    let mut v17461: u32 = (v17460 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v17462: u32 = (v17459 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v17463: u32 = (v17462 as u64).wrapping_sub(v17461 as u64)
        as u32;
    let mut v17464: u32 = (v17463 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v17465: u32 = (v17455 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v17466: u32 = (v17465 as u64 | v17464 as u64) as u32;
    let mut v17467: u32 = ((v17466 as u64) << 1 as u64)
        as u32;
    let mut v17468: u32 = (v17467 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v17469: u32 = (v17466 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v17470: u32 = (v17469 as u64).wrapping_sub(v17468 as u64)
        as u32;
    let mut v17471: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v17472: u64 = v17471 ^ (*s).v14059;
    let mut v17473: u32 = v17472 as u32;
    let mut v17474: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17475: u64 = v17429.wrapping_add(v17474);
    let mut v17476: u64 = profile_read((*s).ctx, v17475, 1 as u64);
    let mut v17477: u32 = (v17470 as u64 ^ v17473 as u64) as u32;
    let mut v17478: u32 = (v17477 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v17479: u64 = v17478 as u64;
    let mut v17480: u64 = v17476 << 2 as u64;
    let mut v17481: u64 = v17480 & 1020 as u64 as u64;
    let mut v17482: u64 = v17481.wrapping_add(v17474);
    profile_write((*s).ctx, v17482, 4 as u64, v17479);
    let mut v17484: u64 = (*s)
        .v14058
        .wrapping_add(832 as u64 as u64);
    let mut v17485: u64 = profile_read((*s).ctx, v17484, 4 as u64);
    let mut v17486: u64 = v17485 ^ (*s).v14157;
    let mut v17487: u32 = v17486 as u32;
    let mut v17488: u32 = (v17487 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v17489: u64 = v17488 as u64;
    let mut v17490: u64 = v17350
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v17490);
    let mut v17492: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v17493: u32 = (v17356 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v17494: u64 = v17429.wrapping_add(v17492);
    profile_write((*s).ctx, v17494, 4 as u64, v17489);
    let mut v17496: u64 = v17493 as i32 as u64;
    let mut v17497: u64 = v17496 << 2 as u64;
    let mut v17498: u64 = v17497.wrapping_add((*s).v61);
    let mut v17499: u64 = profile_read((*s).ctx, v17498, 4 as u64);
    let mut v17500: u64 = v17499
        & 4294967295 as u64 as u64;
    let mut v17501: u8 = ((v17500 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v17501 != 0 {
        return 43 as u32
    } else {
        (*s).v68 = 177786 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_43(mut s: *mut forward_state) -> u32 {
    let mut v17503: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v17504: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v17505: u32 = v17504 as u32;
    let mut v17506: u32 = (v17505 as u64
        & 23 as u64 as u64) as u32;
    let mut v17507: u32 = ((v17505 as u64) << 1 as u64)
        as u32;
    let mut v17508: u32 = (v17507 as u64
        & 10 as u64 as u64) as u32;
    let mut v17509: u32 = v17503 as u32;
    let mut v17510: u32 = (v17509 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v17511: u32 = (v17506 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v17512: u32 = (v17511 as u64).wrapping_sub(v17508 as u64)
        as u32;
    let mut v17513: u64 = v17510 as i32 as u64;
    let mut v17514: u32 = (v17512 as u64 >> 1 as u64)
        as u32;
    let mut v17515: u32 = (v17514 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v17516: u32 = ((v17515 as u64) << 1 as u64)
        as u32;
    let mut v17517: u32 = (v17516 as u64
        & 96 as u64 as u64) as u32;
    let mut v17518: u32 = (v17515 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v17519: u32 = (v17518 as u64).wrapping_sub(v17517 as u64)
        as u32;
    let mut v17520: u32 = (v17519 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v17521: u32 = ((v17520 as u64) << 1 as u64)
        as u32;
    let mut v17522: u32 = (v17521 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v17523: u32 = (v17520 as u64).wrapping_sub(v17522 as u64)
        as u32;
    let mut v17524: u32 = (v17523 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v17525: u32 = (v17524 as u64
        ^ 428247162 as u64 as u64) as u32;
    let mut v17526: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v17527: u32 = v17526 as u32;
    let mut v17528: u32 = (v17525 as u64 & v17527 as u64) as u32;
    let mut v17529: u32 = ((v17528 as u64) << 1 as u64)
        as u32;
    let mut v17530: u32 = (v17529 as u64
        & 206 as u64 as u64) as u32;
    let mut v17531: u32 = (v17528 as u64).wrapping_sub(v17530 as u64)
        as u32;
    let mut v17532: u8 = v17531 as u8;
    let mut v17533: u8 = (v17532 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v17534: u8 = (v17533 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v17535: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v17536: u8 = v17535 as u8;
    let mut v17537: u8 = (v17536 as u64
        & 31 as u64 as u64) as u8;
    let mut v17538: u8 = (v17534 as u64 >> v17537 as i32)
        as u8;
    let mut v17539: u64 = v17513 << 3 as u64;
    let mut v17540: u64 = v17539.wrapping_add((*s).v84);
    let mut v17541: u64 = profile_read((*s).ctx, v17540, 8 as u64);
    let mut v17542: u8 = ((v17538 as u64) << 1 as u64)
        as u8;
    let mut v17543: u8 = v17524 as u8;
    let mut v17544: u8 = (v17543 as u64
        ^ 122 as u64 as u64) as u8;
    let mut v17545: u8 = (v17542 as u64
        & 20 as u64 as u64) as u8;
    let mut v17546: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v17547: u8 = v17546 as u8;
    let mut v17548: u8 = (v17547 as u64
        & 31 as u64 as u64) as u8;
    let mut v17549: u8 = ((v17544 as u64) << v17548 as i32)
        as u8;
    let mut v17550: u8 = ((v17549 as u64) << 1 as u64)
        as u8;
    let mut v17551: u8 = (v17550 as u64
        & 100 as u64 as u64) as u8;
    let mut v17552: u64 = v17541
        .wrapping_add(18446744072017982186 as u64 as u64);
    let mut v17553: u64 = profile_read((*s).ctx, v17552, 4 as u64);
    let mut v17554: u32 = v17553 as u32;
    let mut v17555: u32 = (v17554 as u64
        ^ 2885863588 as u64 as u64) as u32;
    let mut v17556: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v17557: u32 = v17556 as u32;
    let mut v17558: u32 = (v17555 as u64 & v17557 as u64) as u32;
    let mut v17559: u32 = ((v17558 as u64) << 1 as u64)
        as u32;
    let mut v17560: u32 = (v17559 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v17561: u32 = (v17558 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v17562: u32 = (v17561 as u64).wrapping_sub(v17560 as u64)
        as u32;
    let mut v17563: u8 = (v17538 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v17564: u8 = (v17563 as u64).wrapping_sub(v17545 as u64)
        as u8;
    let mut v17565: u8 = (v17549 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v17566: u8 = (v17565 as u64).wrapping_sub(v17551 as u64)
        as u8;
    let mut v17567: u32 = (v17562 as u64 >> 1 as u64)
        as u32;
    let mut v17568: u8 = (v17566 as u64 ^ v17564 as u64) as u8;
    let mut v17569: u8 = (v17568 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v17570: u8 = (v17569 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v17571: u32 = v17570 as u32;
    let mut v17572: u64 = v17570 as u64;
    let mut v17573: u32 = (v17571 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v17574: u32 = ((v17571 as u64) << 1 as u64)
        as u32;
    let mut v17575: u32 = (v17574 as u64
        & 500 as u64 as u64) as u32;
    let mut v17576: u32 = (v17573 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v17577: u32 = (v17576 as u64).wrapping_add(v17575 as u64)
        as u32;
    let mut v17578: u64 = v17577 as u64;
    let mut v17579: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17580: u32 = (v17567 as u64 ^ v17554 as u64) as u32;
    let mut v17581: u32 = (v17580 as u64
        ^ 2724497100 as u64 as u64) as u32;
    let mut v17582: u64 = v17572 << 2 as u64;
    let mut v17583: u64 = v17582.wrapping_add(v17579);
    profile_write((*s).ctx, v17583, 4 as u64, v17578);
    let mut v17585: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v17586: u32 = v17585 as u32;
    let mut v17587: u32 = (v17581 as u64 & v17586 as u64) as u32;
    let mut v17588: u32 = ((v17587 as u64) << 1 as u64)
        as u32;
    let mut v17589: u32 = (v17588 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v17590: u32 = (v17587 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v17591: u32 = (v17590 as u64).wrapping_sub(v17589 as u64)
        as u32;
    let mut v17592: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v17593: u32 = v17592 as u32;
    let mut v17594: u32 = (v17581 as u64 & v17593 as u64) as u32;
    let mut v17595: u32 = ((v17594 as u64) << 1 as u64)
        as u32;
    let mut v17596: u32 = (v17595 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v17597: u32 = (v17594 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v17598: u32 = (v17597 as u64).wrapping_sub(v17596 as u64)
        as u32;
    let mut v17599: u32 = (v17591 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v17600: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v17601: u32 = v17600 as u32;
    let mut v17602: u32 = (v17601 as u64
        & 31 as u64 as u64) as u32;
    let mut v17603: u32 = ((v17599 as u64) << v17602) as u32;
    let mut v17604: u32 = ((v17603 as u64) << 1 as u64)
        as u32;
    let mut v17605: u32 = (v17604 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v17606: u32 = (v17598 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v17607: u32 = (v17603 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v17608: u32 = (v17607 as u64).wrapping_sub(v17605 as u64)
        as u32;
    let mut v17609: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v17610: u32 = v17609 as u32;
    let mut v17611: u32 = (v17610 as u64
        & 31 as u64 as u64) as u32;
    let mut v17612: u32 = (v17606 as u64 >> v17611) as u32;
    let mut v17613: u32 = ((v17612 as u64) << 1 as u64)
        as u32;
    let mut v17614: u32 = (v17613 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v17615: u32 = (v17612 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v17616: u32 = (v17615 as u64).wrapping_sub(v17614 as u64)
        as u32;
    let mut v17617: u32 = (v17616 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v17618: u32 = (v17608 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v17619: u32 = (v17618 as u64 | v17617 as u64) as u32;
    let mut v17620: u32 = ((v17619 as u64) << 1 as u64)
        as u32;
    let mut v17621: u32 = (v17620 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v17622: u32 = (v17619 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v17623: u32 = (v17622 as u64).wrapping_sub(v17621 as u64)
        as u32;
    let mut v17624: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v17625: u64 = v17624 ^ (*s).v14059;
    let mut v17626: u32 = v17625 as u32;
    let mut v17627: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17628: u64 = v17582.wrapping_add(v17627);
    let mut v17629: u64 = profile_read((*s).ctx, v17628, 1 as u64);
    let mut v17630: u32 = (v17623 as u64 ^ v17626 as u64) as u32;
    let mut v17631: u32 = (v17630 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v17632: u64 = v17631 as u64;
    let mut v17633: u64 = v17629 << 2 as u64;
    let mut v17634: u64 = v17633 & 1020 as u64 as u64;
    let mut v17635: u64 = v17634.wrapping_add(v17627);
    profile_write((*s).ctx, v17635, 4 as u64, v17632);
    let mut v17637: u64 = (*s)
        .v14058
        .wrapping_add(836 as u64 as u64);
    let mut v17638: u64 = profile_read((*s).ctx, v17637, 4 as u64);
    let mut v17639: u64 = v17638 ^ (*s).v14157;
    let mut v17640: u32 = v17639 as u32;
    let mut v17641: u32 = (v17640 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v17642: u64 = v17641 as u64;
    let mut v17643: u64 = v17503
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v17643);
    let mut v17645: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v17646: u32 = (v17509 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v17647: u64 = v17582.wrapping_add(v17645);
    profile_write((*s).ctx, v17647, 4 as u64, v17642);
    let mut v17649: u64 = v17646 as i32 as u64;
    let mut v17650: u64 = v17649 << 2 as u64;
    let mut v17651: u64 = v17650.wrapping_add((*s).v61);
    let mut v17652: u64 = profile_read((*s).ctx, v17651, 4 as u64);
    let mut v17653: u64 = v17652
        & 4294967295 as u64 as u64;
    let mut v17654: u8 = ((v17653 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v17654 != 0 {
        return 44 as u32
    } else {
        (*s).v68 = 177938 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_44(mut s: *mut forward_state) -> u32 {
    let mut v17656: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v17657: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v17658: u32 = v17657 as u32;
    let mut v17659: u32 = (v17658 as u64
        & 24 as u64 as u64) as u32;
    let mut v17660: u32 = ((v17658 as u64) << 1 as u64)
        as u32;
    let mut v17661: u32 = (v17660 as u64
        & 16 as u64 as u64) as u32;
    let mut v17662: u32 = v17656 as u32;
    let mut v17663: u32 = (v17662 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v17664: u32 = (v17659 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v17665: u32 = (v17664 as u64).wrapping_sub(v17661 as u64)
        as u32;
    let mut v17666: u64 = v17663 as i32 as u64;
    let mut v17667: u32 = (v17665 as u64 >> 1 as u64)
        as u32;
    let mut v17668: u32 = (v17667 as u64
        & 126 as u64 as u64) as u32;
    let mut v17669: u32 = (v17668 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v17670: u32 = ((v17669 as u64) << 1 as u64)
        as u32;
    let mut v17671: u32 = (v17670 as u64
        & 96 as u64 as u64) as u32;
    let mut v17672: u32 = (v17669 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v17673: u32 = (v17672 as u64).wrapping_sub(v17671 as u64)
        as u32;
    let mut v17674: u32 = (v17673 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v17675: u32 = ((v17674 as u64) << 1 as u64)
        as u32;
    let mut v17676: u32 = (v17675 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v17677: u32 = (v17674 as u64).wrapping_sub(v17676 as u64)
        as u32;
    let mut v17678: u32 = (v17677 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v17679: u32 = (v17678 as u64
        ^ 428247157 as u64 as u64) as u32;
    let mut v17680: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v17681: u32 = v17680 as u32;
    let mut v17682: u32 = (v17679 as u64 & v17681 as u64) as u32;
    let mut v17683: u32 = ((v17682 as u64) << 1 as u64)
        as u32;
    let mut v17684: u32 = (v17683 as u64
        & 206 as u64 as u64) as u32;
    let mut v17685: u32 = (v17682 as u64).wrapping_sub(v17684 as u64)
        as u32;
    let mut v17686: u8 = v17685 as u8;
    let mut v17687: u8 = (v17686 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v17688: u8 = (v17687 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v17689: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v17690: u8 = v17689 as u8;
    let mut v17691: u8 = (v17690 as u64
        & 31 as u64 as u64) as u8;
    let mut v17692: u8 = (v17688 as u64 >> v17691 as i32)
        as u8;
    let mut v17693: u64 = v17666 << 3 as u64;
    let mut v17694: u64 = v17693.wrapping_add((*s).v84);
    let mut v17695: u64 = profile_read((*s).ctx, v17694, 8 as u64);
    let mut v17696: u8 = ((v17692 as u64) << 1 as u64)
        as u8;
    let mut v17697: u8 = v17678 as u8;
    let mut v17698: u8 = (v17697 as u64
        ^ 117 as u64 as u64) as u8;
    let mut v17699: u8 = (v17696 as u64
        & 20 as u64 as u64) as u8;
    let mut v17700: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v17701: u8 = v17700 as u8;
    let mut v17702: u8 = (v17701 as u64
        & 31 as u64 as u64) as u8;
    let mut v17703: u8 = ((v17698 as u64) << v17702 as i32)
        as u8;
    let mut v17704: u8 = ((v17703 as u64) << 1 as u64)
        as u8;
    let mut v17705: u8 = (v17704 as u64
        & 100 as u64 as u64) as u8;
    let mut v17706: u64 = v17695
        .wrapping_add(18446744072017982182 as u64 as u64);
    let mut v17707: u64 = profile_read((*s).ctx, v17706, 4 as u64);
    let mut v17708: u32 = v17707 as u32;
    let mut v17709: u32 = (v17708 as u64
        ^ 2885863595 as u64 as u64) as u32;
    let mut v17710: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v17711: u32 = v17710 as u32;
    let mut v17712: u32 = (v17709 as u64 & v17711 as u64) as u32;
    let mut v17713: u32 = ((v17712 as u64) << 1 as u64)
        as u32;
    let mut v17714: u32 = (v17713 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v17715: u32 = (v17712 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v17716: u32 = (v17715 as u64).wrapping_sub(v17714 as u64)
        as u32;
    let mut v17717: u8 = (v17692 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v17718: u8 = (v17717 as u64).wrapping_sub(v17699 as u64)
        as u8;
    let mut v17719: u8 = (v17703 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v17720: u8 = (v17719 as u64).wrapping_sub(v17705 as u64)
        as u8;
    let mut v17721: u32 = (v17716 as u64 >> 1 as u64)
        as u32;
    let mut v17722: u8 = (v17720 as u64 ^ v17718 as u64) as u8;
    let mut v17723: u8 = (v17722 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v17724: u8 = (v17723 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v17725: u32 = v17724 as u32;
    let mut v17726: u64 = v17724 as u64;
    let mut v17727: u32 = (v17725 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v17728: u32 = ((v17725 as u64) << 1 as u64)
        as u32;
    let mut v17729: u32 = (v17728 as u64
        & 500 as u64 as u64) as u32;
    let mut v17730: u32 = (v17727 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v17731: u32 = (v17730 as u64).wrapping_add(v17729 as u64)
        as u32;
    let mut v17732: u64 = v17731 as u64;
    let mut v17733: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17734: u32 = (v17721 as u64 ^ v17708 as u64) as u32;
    let mut v17735: u32 = (v17734 as u64
        ^ 2724497091 as u64 as u64) as u32;
    let mut v17736: u64 = v17726 << 2 as u64;
    let mut v17737: u64 = v17736.wrapping_add(v17733);
    profile_write((*s).ctx, v17737, 4 as u64, v17732);
    let mut v17739: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v17740: u32 = v17739 as u32;
    let mut v17741: u32 = (v17735 as u64 & v17740 as u64) as u32;
    let mut v17742: u32 = ((v17741 as u64) << 1 as u64)
        as u32;
    let mut v17743: u32 = (v17742 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v17744: u32 = (v17741 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v17745: u32 = (v17744 as u64).wrapping_sub(v17743 as u64)
        as u32;
    let mut v17746: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v17747: u32 = v17746 as u32;
    let mut v17748: u32 = (v17735 as u64 & v17747 as u64) as u32;
    let mut v17749: u32 = ((v17748 as u64) << 1 as u64)
        as u32;
    let mut v17750: u32 = (v17749 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v17751: u32 = (v17748 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v17752: u32 = (v17751 as u64).wrapping_sub(v17750 as u64)
        as u32;
    let mut v17753: u32 = (v17745 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v17754: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v17755: u32 = v17754 as u32;
    let mut v17756: u32 = (v17755 as u64
        & 31 as u64 as u64) as u32;
    let mut v17757: u32 = ((v17753 as u64) << v17756) as u32;
    let mut v17758: u32 = ((v17757 as u64) << 1 as u64)
        as u32;
    let mut v17759: u32 = (v17758 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v17760: u32 = (v17752 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v17761: u32 = (v17757 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v17762: u32 = (v17761 as u64).wrapping_sub(v17759 as u64)
        as u32;
    let mut v17763: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v17764: u32 = v17763 as u32;
    let mut v17765: u32 = (v17764 as u64
        & 31 as u64 as u64) as u32;
    let mut v17766: u32 = (v17760 as u64 >> v17765) as u32;
    let mut v17767: u32 = ((v17766 as u64) << 1 as u64)
        as u32;
    let mut v17768: u32 = (v17767 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v17769: u32 = (v17766 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v17770: u32 = (v17769 as u64).wrapping_sub(v17768 as u64)
        as u32;
    let mut v17771: u32 = (v17770 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v17772: u32 = (v17762 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v17773: u32 = (v17772 as u64 | v17771 as u64) as u32;
    let mut v17774: u32 = ((v17773 as u64) << 1 as u64)
        as u32;
    let mut v17775: u32 = (v17774 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v17776: u32 = (v17773 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v17777: u32 = (v17776 as u64).wrapping_sub(v17775 as u64)
        as u32;
    let mut v17778: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v17779: u64 = v17778 ^ (*s).v14059;
    let mut v17780: u32 = v17779 as u32;
    let mut v17781: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17782: u64 = v17736.wrapping_add(v17781);
    let mut v17783: u64 = profile_read((*s).ctx, v17782, 1 as u64);
    let mut v17784: u32 = (v17777 as u64 ^ v17780 as u64) as u32;
    let mut v17785: u32 = (v17784 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v17786: u64 = v17785 as u64;
    let mut v17787: u64 = v17783 << 2 as u64;
    let mut v17788: u64 = v17787 & 1020 as u64 as u64;
    let mut v17789: u64 = v17788.wrapping_add(v17781);
    profile_write((*s).ctx, v17789, 4 as u64, v17786);
    let mut v17791: u64 = (*s)
        .v14058
        .wrapping_add(888 as u64 as u64);
    let mut v17792: u64 = profile_read((*s).ctx, v17791, 4 as u64);
    let mut v17793: u64 = v17792 ^ (*s).v14157;
    let mut v17794: u32 = v17793 as u32;
    let mut v17795: u32 = (v17794 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v17796: u64 = v17795 as u64;
    let mut v17797: u64 = v17656
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v17797);
    let mut v17799: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v17800: u32 = (v17662 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v17801: u64 = v17736.wrapping_add(v17799);
    profile_write((*s).ctx, v17801, 4 as u64, v17796);
    let mut v17803: u64 = v17800 as i32 as u64;
    let mut v17804: u64 = v17803 << 2 as u64;
    let mut v17805: u64 = v17804.wrapping_add((*s).v61);
    let mut v17806: u64 = profile_read((*s).ctx, v17805, 4 as u64);
    let mut v17807: u64 = v17806
        & 4294967295 as u64 as u64;
    let mut v17808: u8 = ((v17807 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v17808 != 0 {
        return 45 as u32
    } else {
        (*s).v68 = 178090 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_45(mut s: *mut forward_state) -> u32 {
    let mut v17810: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v17811: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v17812: u32 = v17811 as u32;
    let mut v17813: u32 = (v17812 as u64
        & 25 as u64 as u64) as u32;
    let mut v17814: u32 = ((v17812 as u64) << 1 as u64)
        as u32;
    let mut v17815: u32 = (v17814 as u64
        & 18 as u64 as u64) as u32;
    let mut v17816: u32 = v17810 as u32;
    let mut v17817: u32 = (v17816 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v17818: u32 = (v17813 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v17819: u32 = (v17818 as u64).wrapping_sub(v17815 as u64)
        as u32;
    let mut v17820: u64 = v17817 as i32 as u64;
    let mut v17821: u32 = (v17819 as u64 >> 1 as u64)
        as u32;
    let mut v17822: u32 = (v17821 as u64
        & 127 as u64 as u64) as u32;
    let mut v17823: u32 = (v17822 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v17824: u32 = ((v17823 as u64) << 1 as u64)
        as u32;
    let mut v17825: u32 = (v17824 as u64
        & 96 as u64 as u64) as u32;
    let mut v17826: u32 = (v17823 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v17827: u32 = (v17826 as u64).wrapping_sub(v17825 as u64)
        as u32;
    let mut v17828: u32 = (v17827 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v17829: u32 = ((v17828 as u64) << 1 as u64)
        as u32;
    let mut v17830: u32 = (v17829 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v17831: u32 = (v17828 as u64).wrapping_sub(v17830 as u64)
        as u32;
    let mut v17832: u32 = (v17831 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v17833: u32 = (v17832 as u64
        ^ 428247156 as u64 as u64) as u32;
    let mut v17834: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v17835: u32 = v17834 as u32;
    let mut v17836: u32 = (v17833 as u64 & v17835 as u64) as u32;
    let mut v17837: u32 = ((v17836 as u64) << 1 as u64)
        as u32;
    let mut v17838: u32 = (v17837 as u64
        & 206 as u64 as u64) as u32;
    let mut v17839: u32 = (v17836 as u64).wrapping_sub(v17838 as u64)
        as u32;
    let mut v17840: u8 = v17839 as u8;
    let mut v17841: u8 = (v17840 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v17842: u8 = (v17841 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v17843: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v17844: u8 = v17843 as u8;
    let mut v17845: u8 = (v17844 as u64
        & 31 as u64 as u64) as u8;
    let mut v17846: u8 = (v17842 as u64 >> v17845 as i32)
        as u8;
    let mut v17847: u64 = v17820 << 3 as u64;
    let mut v17848: u64 = v17847.wrapping_add((*s).v84);
    let mut v17849: u64 = profile_read((*s).ctx, v17848, 8 as u64);
    let mut v17850: u8 = ((v17846 as u64) << 1 as u64)
        as u8;
    let mut v17851: u8 = v17832 as u8;
    let mut v17852: u8 = (v17851 as u64
        ^ 116 as u64 as u64) as u8;
    let mut v17853: u8 = (v17850 as u64
        & 20 as u64 as u64) as u8;
    let mut v17854: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v17855: u8 = v17854 as u8;
    let mut v17856: u8 = (v17855 as u64
        & 31 as u64 as u64) as u8;
    let mut v17857: u8 = ((v17852 as u64) << v17856 as i32)
        as u8;
    let mut v17858: u8 = ((v17857 as u64) << 1 as u64)
        as u8;
    let mut v17859: u8 = (v17858 as u64
        & 100 as u64 as u64) as u8;
    let mut v17860: u64 = v17849
        .wrapping_add(18446744072017982178 as u64 as u64);
    let mut v17861: u64 = profile_read((*s).ctx, v17860, 4 as u64);
    let mut v17862: u32 = v17861 as u32;
    let mut v17863: u32 = (v17862 as u64
        ^ 2885863594 as u64 as u64) as u32;
    let mut v17864: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v17865: u32 = v17864 as u32;
    let mut v17866: u32 = (v17863 as u64 & v17865 as u64) as u32;
    let mut v17867: u32 = ((v17866 as u64) << 1 as u64)
        as u32;
    let mut v17868: u32 = (v17867 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v17869: u32 = (v17866 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v17870: u32 = (v17869 as u64).wrapping_sub(v17868 as u64)
        as u32;
    let mut v17871: u8 = (v17846 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v17872: u8 = (v17871 as u64).wrapping_sub(v17853 as u64)
        as u8;
    let mut v17873: u8 = (v17857 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v17874: u8 = (v17873 as u64).wrapping_sub(v17859 as u64)
        as u8;
    let mut v17875: u32 = (v17870 as u64 >> 1 as u64)
        as u32;
    let mut v17876: u8 = (v17874 as u64 ^ v17872 as u64) as u8;
    let mut v17877: u8 = (v17876 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v17878: u8 = (v17877 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v17879: u32 = v17878 as u32;
    let mut v17880: u64 = v17878 as u64;
    let mut v17881: u32 = (v17879 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v17882: u32 = ((v17879 as u64) << 1 as u64)
        as u32;
    let mut v17883: u32 = (v17882 as u64
        & 500 as u64 as u64) as u32;
    let mut v17884: u32 = (v17881 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v17885: u32 = (v17884 as u64).wrapping_add(v17883 as u64)
        as u32;
    let mut v17886: u64 = v17885 as u64;
    let mut v17887: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17888: u32 = (v17875 as u64 ^ v17862 as u64) as u32;
    let mut v17889: u32 = (v17888 as u64
        ^ 2724497090 as u64 as u64) as u32;
    let mut v17890: u64 = v17880 << 2 as u64;
    let mut v17891: u64 = v17890.wrapping_add(v17887);
    profile_write((*s).ctx, v17891, 4 as u64, v17886);
    let mut v17893: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v17894: u32 = v17893 as u32;
    let mut v17895: u32 = (v17889 as u64 & v17894 as u64) as u32;
    let mut v17896: u32 = ((v17895 as u64) << 1 as u64)
        as u32;
    let mut v17897: u32 = (v17896 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v17898: u32 = (v17895 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v17899: u32 = (v17898 as u64).wrapping_sub(v17897 as u64)
        as u32;
    let mut v17900: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v17901: u32 = v17900 as u32;
    let mut v17902: u32 = (v17889 as u64 & v17901 as u64) as u32;
    let mut v17903: u32 = ((v17902 as u64) << 1 as u64)
        as u32;
    let mut v17904: u32 = (v17903 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v17905: u32 = (v17902 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v17906: u32 = (v17905 as u64).wrapping_sub(v17904 as u64)
        as u32;
    let mut v17907: u32 = (v17899 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v17908: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v17909: u32 = v17908 as u32;
    let mut v17910: u32 = (v17909 as u64
        & 31 as u64 as u64) as u32;
    let mut v17911: u32 = ((v17907 as u64) << v17910) as u32;
    let mut v17912: u32 = ((v17911 as u64) << 1 as u64)
        as u32;
    let mut v17913: u32 = (v17912 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v17914: u32 = (v17906 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v17915: u32 = (v17911 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v17916: u32 = (v17915 as u64).wrapping_sub(v17913 as u64)
        as u32;
    let mut v17917: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v17918: u32 = v17917 as u32;
    let mut v17919: u32 = (v17918 as u64
        & 31 as u64 as u64) as u32;
    let mut v17920: u32 = (v17914 as u64 >> v17919) as u32;
    let mut v17921: u32 = ((v17920 as u64) << 1 as u64)
        as u32;
    let mut v17922: u32 = (v17921 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v17923: u32 = (v17920 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v17924: u32 = (v17923 as u64).wrapping_sub(v17922 as u64)
        as u32;
    let mut v17925: u32 = (v17924 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v17926: u32 = (v17916 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v17927: u32 = (v17926 as u64 | v17925 as u64) as u32;
    let mut v17928: u32 = ((v17927 as u64) << 1 as u64)
        as u32;
    let mut v17929: u32 = (v17928 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v17930: u32 = (v17927 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v17931: u32 = (v17930 as u64).wrapping_sub(v17929 as u64)
        as u32;
    let mut v17932: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v17933: u64 = v17932 ^ (*s).v14059;
    let mut v17934: u32 = v17933 as u32;
    let mut v17935: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v17936: u64 = v17890.wrapping_add(v17935);
    let mut v17937: u64 = profile_read((*s).ctx, v17936, 1 as u64);
    let mut v17938: u32 = (v17931 as u64 ^ v17934 as u64) as u32;
    let mut v17939: u32 = (v17938 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v17940: u64 = v17939 as u64;
    let mut v17941: u64 = v17937 << 2 as u64;
    let mut v17942: u64 = v17941 & 1020 as u64 as u64;
    let mut v17943: u64 = v17942.wrapping_add(v17935);
    profile_write((*s).ctx, v17943, 4 as u64, v17940);
    let mut v17945: u64 = (*s)
        .v14058
        .wrapping_add(892 as u64 as u64);
    let mut v17946: u64 = profile_read((*s).ctx, v17945, 4 as u64);
    let mut v17947: u64 = v17946 ^ (*s).v14157;
    let mut v17948: u32 = v17947 as u32;
    let mut v17949: u32 = (v17948 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v17950: u64 = v17949 as u64;
    let mut v17951: u64 = v17810
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v17951);
    let mut v17953: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v17954: u32 = (v17816 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v17955: u64 = v17890.wrapping_add(v17953);
    profile_write((*s).ctx, v17955, 4 as u64, v17950);
    let mut v17957: u64 = v17954 as i32 as u64;
    let mut v17958: u64 = v17957 << 2 as u64;
    let mut v17959: u64 = v17958.wrapping_add((*s).v61);
    let mut v17960: u64 = profile_read((*s).ctx, v17959, 4 as u64);
    let mut v17961: u64 = v17960
        & 4294967295 as u64 as u64;
    let mut v17962: u8 = ((v17961 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v17962 != 0 {
        return 46 as u32
    } else {
        (*s).v68 = 178242 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_46(mut s: *mut forward_state) -> u32 {
    let mut v17964: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v17965: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v17966: u32 = v17965 as u32;
    let mut v17967: u32 = (v17966 as u64
        & 26 as u64 as u64) as u32;
    let mut v17968: u32 = ((v17966 as u64) << 1 as u64)
        as u32;
    let mut v17969: u32 = (v17968 as u64
        & 16 as u64 as u64) as u32;
    let mut v17970: u32 = v17964 as u32;
    let mut v17971: u32 = (v17970 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v17972: u32 = (v17967 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v17973: u32 = (v17972 as u64).wrapping_sub(v17969 as u64)
        as u32;
    let mut v17974: u64 = v17971 as i32 as u64;
    let mut v17975: u32 = (v17973 as u64 >> 1 as u64)
        as u32;
    let mut v17976: u32 = (v17975 as u64
        & 127 as u64 as u64) as u32;
    let mut v17977: u32 = (v17976 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v17978: u32 = ((v17977 as u64) << 1 as u64)
        as u32;
    let mut v17979: u32 = (v17978 as u64
        & 96 as u64 as u64) as u32;
    let mut v17980: u32 = (v17977 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v17981: u32 = (v17980 as u64).wrapping_sub(v17979 as u64)
        as u32;
    let mut v17982: u32 = (v17981 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v17983: u32 = ((v17982 as u64) << 1 as u64)
        as u32;
    let mut v17984: u32 = (v17983 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v17985: u32 = (v17982 as u64).wrapping_sub(v17984 as u64)
        as u32;
    let mut v17986: u32 = (v17985 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v17987: u32 = (v17986 as u64
        ^ 428247159 as u64 as u64) as u32;
    let mut v17988: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v17989: u32 = v17988 as u32;
    let mut v17990: u32 = (v17987 as u64 & v17989 as u64) as u32;
    let mut v17991: u32 = ((v17990 as u64) << 1 as u64)
        as u32;
    let mut v17992: u32 = (v17991 as u64
        & 206 as u64 as u64) as u32;
    let mut v17993: u32 = (v17990 as u64).wrapping_sub(v17992 as u64)
        as u32;
    let mut v17994: u8 = v17993 as u8;
    let mut v17995: u8 = (v17994 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v17996: u8 = (v17995 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v17997: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v17998: u8 = v17997 as u8;
    let mut v17999: u8 = (v17998 as u64
        & 31 as u64 as u64) as u8;
    let mut v18000: u8 = (v17996 as u64 >> v17999 as i32)
        as u8;
    let mut v18001: u64 = v17974 << 3 as u64;
    let mut v18002: u64 = v18001.wrapping_add((*s).v84);
    let mut v18003: u64 = profile_read((*s).ctx, v18002, 8 as u64);
    let mut v18004: u8 = ((v18000 as u64) << 1 as u64)
        as u8;
    let mut v18005: u8 = v17986 as u8;
    let mut v18006: u8 = (v18005 as u64
        ^ 119 as u64 as u64) as u8;
    let mut v18007: u8 = (v18004 as u64
        & 20 as u64 as u64) as u8;
    let mut v18008: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v18009: u8 = v18008 as u8;
    let mut v18010: u8 = (v18009 as u64
        & 31 as u64 as u64) as u8;
    let mut v18011: u8 = ((v18006 as u64) << v18010 as i32)
        as u8;
    let mut v18012: u8 = ((v18011 as u64) << 1 as u64)
        as u8;
    let mut v18013: u8 = (v18012 as u64
        & 100 as u64 as u64) as u8;
    let mut v18014: u64 = v18003
        .wrapping_add(18446744072017982174 as u64 as u64);
    let mut v18015: u64 = profile_read((*s).ctx, v18014, 4 as u64);
    let mut v18016: u32 = v18015 as u32;
    let mut v18017: u32 = (v18016 as u64
        ^ 2885863593 as u64 as u64) as u32;
    let mut v18018: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v18019: u32 = v18018 as u32;
    let mut v18020: u32 = (v18017 as u64 & v18019 as u64) as u32;
    let mut v18021: u32 = ((v18020 as u64) << 1 as u64)
        as u32;
    let mut v18022: u32 = (v18021 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v18023: u32 = (v18020 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v18024: u32 = (v18023 as u64).wrapping_sub(v18022 as u64)
        as u32;
    let mut v18025: u8 = (v18000 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v18026: u8 = (v18025 as u64).wrapping_sub(v18007 as u64)
        as u8;
    let mut v18027: u8 = (v18011 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v18028: u8 = (v18027 as u64).wrapping_sub(v18013 as u64)
        as u8;
    let mut v18029: u32 = (v18024 as u64 >> 1 as u64)
        as u32;
    let mut v18030: u8 = (v18028 as u64 ^ v18026 as u64) as u8;
    let mut v18031: u8 = (v18030 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v18032: u8 = (v18031 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v18033: u32 = v18032 as u32;
    let mut v18034: u64 = v18032 as u64;
    let mut v18035: u32 = (v18033 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v18036: u32 = ((v18033 as u64) << 1 as u64)
        as u32;
    let mut v18037: u32 = (v18036 as u64
        & 500 as u64 as u64) as u32;
    let mut v18038: u32 = (v18035 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v18039: u32 = (v18038 as u64).wrapping_add(v18037 as u64)
        as u32;
    let mut v18040: u64 = v18039 as u64;
    let mut v18041: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18042: u32 = (v18029 as u64 ^ v18016 as u64) as u32;
    let mut v18043: u32 = (v18042 as u64
        ^ 2724497089 as u64 as u64) as u32;
    let mut v18044: u64 = v18034 << 2 as u64;
    let mut v18045: u64 = v18044.wrapping_add(v18041);
    profile_write((*s).ctx, v18045, 4 as u64, v18040);
    let mut v18047: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v18048: u32 = v18047 as u32;
    let mut v18049: u32 = (v18043 as u64 & v18048 as u64) as u32;
    let mut v18050: u32 = ((v18049 as u64) << 1 as u64)
        as u32;
    let mut v18051: u32 = (v18050 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v18052: u32 = (v18049 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v18053: u32 = (v18052 as u64).wrapping_sub(v18051 as u64)
        as u32;
    let mut v18054: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v18055: u32 = v18054 as u32;
    let mut v18056: u32 = (v18043 as u64 & v18055 as u64) as u32;
    let mut v18057: u32 = ((v18056 as u64) << 1 as u64)
        as u32;
    let mut v18058: u32 = (v18057 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v18059: u32 = (v18056 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v18060: u32 = (v18059 as u64).wrapping_sub(v18058 as u64)
        as u32;
    let mut v18061: u32 = (v18053 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v18062: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v18063: u32 = v18062 as u32;
    let mut v18064: u32 = (v18063 as u64
        & 31 as u64 as u64) as u32;
    let mut v18065: u32 = ((v18061 as u64) << v18064) as u32;
    let mut v18066: u32 = ((v18065 as u64) << 1 as u64)
        as u32;
    let mut v18067: u32 = (v18066 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v18068: u32 = (v18060 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v18069: u32 = (v18065 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v18070: u32 = (v18069 as u64).wrapping_sub(v18067 as u64)
        as u32;
    let mut v18071: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v18072: u32 = v18071 as u32;
    let mut v18073: u32 = (v18072 as u64
        & 31 as u64 as u64) as u32;
    let mut v18074: u32 = (v18068 as u64 >> v18073) as u32;
    let mut v18075: u32 = ((v18074 as u64) << 1 as u64)
        as u32;
    let mut v18076: u32 = (v18075 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v18077: u32 = (v18074 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v18078: u32 = (v18077 as u64).wrapping_sub(v18076 as u64)
        as u32;
    let mut v18079: u32 = (v18078 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v18080: u32 = (v18070 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v18081: u32 = (v18080 as u64 | v18079 as u64) as u32;
    let mut v18082: u32 = ((v18081 as u64) << 1 as u64)
        as u32;
    let mut v18083: u32 = (v18082 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v18084: u32 = (v18081 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v18085: u32 = (v18084 as u64).wrapping_sub(v18083 as u64)
        as u32;
    let mut v18086: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v18087: u64 = v18086 ^ (*s).v14059;
    let mut v18088: u32 = v18087 as u32;
    let mut v18089: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18090: u64 = v18044.wrapping_add(v18089);
    let mut v18091: u64 = profile_read((*s).ctx, v18090, 1 as u64);
    let mut v18092: u32 = (v18085 as u64 ^ v18088 as u64) as u32;
    let mut v18093: u32 = (v18092 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v18094: u64 = v18093 as u64;
    let mut v18095: u64 = v18091 << 2 as u64;
    let mut v18096: u64 = v18095 & 1020 as u64 as u64;
    let mut v18097: u64 = v18096.wrapping_add(v18089);
    profile_write((*s).ctx, v18097, 4 as u64, v18094);
    let mut v18099: u64 = (*s)
        .v14058
        .wrapping_add(880 as u64 as u64);
    let mut v18100: u64 = profile_read((*s).ctx, v18099, 4 as u64);
    let mut v18101: u64 = v18100 ^ (*s).v14157;
    let mut v18102: u32 = v18101 as u32;
    let mut v18103: u32 = (v18102 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v18104: u64 = v18103 as u64;
    let mut v18105: u64 = v17964
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v18105);
    let mut v18107: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v18108: u32 = (v17970 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v18109: u64 = v18044.wrapping_add(v18107);
    profile_write((*s).ctx, v18109, 4 as u64, v18104);
    let mut v18111: u64 = v18108 as i32 as u64;
    let mut v18112: u64 = v18111 << 2 as u64;
    let mut v18113: u64 = v18112.wrapping_add((*s).v61);
    let mut v18114: u64 = profile_read((*s).ctx, v18113, 4 as u64);
    let mut v18115: u64 = v18114
        & 4294967295 as u64 as u64;
    let mut v18116: u8 = ((v18115 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v18116 != 0 {
        return 47 as u32
    } else {
        (*s).v68 = 178394 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_47(mut s: *mut forward_state) -> u32 {
    let mut v18118: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v18119: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v18120: u32 = v18119 as u32;
    let mut v18121: u32 = (v18120 as u64
        & 27 as u64 as u64) as u32;
    let mut v18122: u32 = ((v18120 as u64) << 1 as u64)
        as u32;
    let mut v18123: u32 = (v18122 as u64
        & 18 as u64 as u64) as u32;
    let mut v18124: u32 = v18118 as u32;
    let mut v18125: u32 = (v18124 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v18126: u32 = (v18121 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v18127: u32 = (v18126 as u64).wrapping_sub(v18123 as u64)
        as u32;
    let mut v18128: u64 = v18125 as i32 as u64;
    let mut v18129: u32 = (v18127 as u64 >> 1 as u64)
        as u32;
    let mut v18130: u32 = (v18129 as u64
        & 127 as u64 as u64) as u32;
    let mut v18131: u32 = (v18130 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v18132: u32 = ((v18131 as u64) << 1 as u64)
        as u32;
    let mut v18133: u32 = (v18132 as u64
        & 96 as u64 as u64) as u32;
    let mut v18134: u32 = (v18131 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v18135: u32 = (v18134 as u64).wrapping_sub(v18133 as u64)
        as u32;
    let mut v18136: u32 = (v18135 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v18137: u32 = ((v18136 as u64) << 1 as u64)
        as u32;
    let mut v18138: u32 = (v18137 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v18139: u32 = (v18136 as u64).wrapping_sub(v18138 as u64)
        as u32;
    let mut v18140: u32 = (v18139 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v18141: u32 = (v18140 as u64
        ^ 428247158 as u64 as u64) as u32;
    let mut v18142: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v18143: u32 = v18142 as u32;
    let mut v18144: u32 = (v18141 as u64 & v18143 as u64) as u32;
    let mut v18145: u32 = ((v18144 as u64) << 1 as u64)
        as u32;
    let mut v18146: u32 = (v18145 as u64
        & 206 as u64 as u64) as u32;
    let mut v18147: u32 = (v18144 as u64).wrapping_sub(v18146 as u64)
        as u32;
    let mut v18148: u8 = v18147 as u8;
    let mut v18149: u8 = (v18148 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v18150: u8 = (v18149 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v18151: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v18152: u8 = v18151 as u8;
    let mut v18153: u8 = (v18152 as u64
        & 31 as u64 as u64) as u8;
    let mut v18154: u8 = (v18150 as u64 >> v18153 as i32)
        as u8;
    let mut v18155: u64 = v18128 << 3 as u64;
    let mut v18156: u64 = v18155.wrapping_add((*s).v84);
    let mut v18157: u64 = profile_read((*s).ctx, v18156, 8 as u64);
    let mut v18158: u8 = ((v18154 as u64) << 1 as u64)
        as u8;
    let mut v18159: u8 = v18140 as u8;
    let mut v18160: u8 = (v18159 as u64
        ^ 118 as u64 as u64) as u8;
    let mut v18161: u8 = (v18158 as u64
        & 20 as u64 as u64) as u8;
    let mut v18162: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v18163: u8 = v18162 as u8;
    let mut v18164: u8 = (v18163 as u64
        & 31 as u64 as u64) as u8;
    let mut v18165: u8 = ((v18160 as u64) << v18164 as i32)
        as u8;
    let mut v18166: u8 = ((v18165 as u64) << 1 as u64)
        as u8;
    let mut v18167: u8 = (v18166 as u64
        & 100 as u64 as u64) as u8;
    let mut v18168: u64 = v18157
        .wrapping_add(18446744072017982170 as u64 as u64);
    let mut v18169: u64 = profile_read((*s).ctx, v18168, 4 as u64);
    let mut v18170: u32 = v18169 as u32;
    let mut v18171: u32 = (v18170 as u64
        ^ 2885863592 as u64 as u64) as u32;
    let mut v18172: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v18173: u32 = v18172 as u32;
    let mut v18174: u32 = (v18171 as u64 & v18173 as u64) as u32;
    let mut v18175: u32 = ((v18174 as u64) << 1 as u64)
        as u32;
    let mut v18176: u32 = (v18175 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v18177: u32 = (v18174 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v18178: u32 = (v18177 as u64).wrapping_sub(v18176 as u64)
        as u32;
    let mut v18179: u8 = (v18154 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v18180: u8 = (v18179 as u64).wrapping_sub(v18161 as u64)
        as u8;
    let mut v18181: u8 = (v18165 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v18182: u8 = (v18181 as u64).wrapping_sub(v18167 as u64)
        as u8;
    let mut v18183: u32 = (v18178 as u64 >> 1 as u64)
        as u32;
    let mut v18184: u8 = (v18182 as u64 ^ v18180 as u64) as u8;
    let mut v18185: u8 = (v18184 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v18186: u8 = (v18185 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v18187: u32 = v18186 as u32;
    let mut v18188: u64 = v18186 as u64;
    let mut v18189: u32 = (v18187 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v18190: u32 = ((v18187 as u64) << 1 as u64)
        as u32;
    let mut v18191: u32 = (v18190 as u64
        & 500 as u64 as u64) as u32;
    let mut v18192: u32 = (v18189 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v18193: u32 = (v18192 as u64).wrapping_add(v18191 as u64)
        as u32;
    let mut v18194: u64 = v18193 as u64;
    let mut v18195: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18196: u32 = (v18183 as u64 ^ v18170 as u64) as u32;
    let mut v18197: u32 = (v18196 as u64
        ^ 2724497088 as u64 as u64) as u32;
    let mut v18198: u64 = v18188 << 2 as u64;
    let mut v18199: u64 = v18198.wrapping_add(v18195);
    profile_write((*s).ctx, v18199, 4 as u64, v18194);
    let mut v18201: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v18202: u32 = v18201 as u32;
    let mut v18203: u32 = (v18197 as u64 & v18202 as u64) as u32;
    let mut v18204: u32 = ((v18203 as u64) << 1 as u64)
        as u32;
    let mut v18205: u32 = (v18204 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v18206: u32 = (v18203 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v18207: u32 = (v18206 as u64).wrapping_sub(v18205 as u64)
        as u32;
    let mut v18208: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v18209: u32 = v18208 as u32;
    let mut v18210: u32 = (v18197 as u64 & v18209 as u64) as u32;
    let mut v18211: u32 = ((v18210 as u64) << 1 as u64)
        as u32;
    let mut v18212: u32 = (v18211 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v18213: u32 = (v18210 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v18214: u32 = (v18213 as u64).wrapping_sub(v18212 as u64)
        as u32;
    let mut v18215: u32 = (v18207 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v18216: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v18217: u32 = v18216 as u32;
    let mut v18218: u32 = (v18217 as u64
        & 31 as u64 as u64) as u32;
    let mut v18219: u32 = ((v18215 as u64) << v18218) as u32;
    let mut v18220: u32 = ((v18219 as u64) << 1 as u64)
        as u32;
    let mut v18221: u32 = (v18220 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v18222: u32 = (v18214 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v18223: u32 = (v18219 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v18224: u32 = (v18223 as u64).wrapping_sub(v18221 as u64)
        as u32;
    let mut v18225: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v18226: u32 = v18225 as u32;
    let mut v18227: u32 = (v18226 as u64
        & 31 as u64 as u64) as u32;
    let mut v18228: u32 = (v18222 as u64 >> v18227) as u32;
    let mut v18229: u32 = ((v18228 as u64) << 1 as u64)
        as u32;
    let mut v18230: u32 = (v18229 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v18231: u32 = (v18228 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v18232: u32 = (v18231 as u64).wrapping_sub(v18230 as u64)
        as u32;
    let mut v18233: u32 = (v18232 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v18234: u32 = (v18224 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v18235: u32 = (v18234 as u64 | v18233 as u64) as u32;
    let mut v18236: u32 = ((v18235 as u64) << 1 as u64)
        as u32;
    let mut v18237: u32 = (v18236 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v18238: u32 = (v18235 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v18239: u32 = (v18238 as u64).wrapping_sub(v18237 as u64)
        as u32;
    let mut v18240: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v18241: u64 = v18240 ^ (*s).v14059;
    let mut v18242: u32 = v18241 as u32;
    let mut v18243: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18244: u64 = v18198.wrapping_add(v18243);
    let mut v18245: u64 = profile_read((*s).ctx, v18244, 1 as u64);
    let mut v18246: u32 = (v18239 as u64 ^ v18242 as u64) as u32;
    let mut v18247: u32 = (v18246 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v18248: u64 = v18247 as u64;
    let mut v18249: u64 = v18245 << 2 as u64;
    let mut v18250: u64 = v18249 & 1020 as u64 as u64;
    let mut v18251: u64 = v18250.wrapping_add(v18243);
    profile_write((*s).ctx, v18251, 4 as u64, v18248);
    let mut v18253: u64 = (*s)
        .v14058
        .wrapping_add(884 as u64 as u64);
    let mut v18254: u64 = profile_read((*s).ctx, v18253, 4 as u64);
    let mut v18255: u64 = v18254 ^ (*s).v14157;
    let mut v18256: u32 = v18255 as u32;
    let mut v18257: u32 = (v18256 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v18258: u64 = v18257 as u64;
    let mut v18259: u64 = v18118
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v18259);
    let mut v18261: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v18262: u32 = (v18124 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v18263: u64 = v18198.wrapping_add(v18261);
    profile_write((*s).ctx, v18263, 4 as u64, v18258);
    let mut v18265: u64 = v18262 as i32 as u64;
    let mut v18266: u64 = v18265 << 2 as u64;
    let mut v18267: u64 = v18266.wrapping_add((*s).v61);
    let mut v18268: u64 = profile_read((*s).ctx, v18267, 4 as u64);
    let mut v18269: u64 = v18268
        & 4294967295 as u64 as u64;
    let mut v18270: u8 = ((v18269 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v18270 != 0 {
        return 48 as u32
    } else {
        (*s).v68 = 178546 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_48(mut s: *mut forward_state) -> u32 {
    let mut v18272: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v18273: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v18274: u32 = v18273 as u32;
    let mut v18275: u32 = (v18274 as u64
        & 28 as u64 as u64) as u32;
    let mut v18276: u32 = ((v18274 as u64) << 1 as u64)
        as u32;
    let mut v18277: u32 = (v18276 as u64
        & 24 as u64 as u64) as u32;
    let mut v18278: u32 = v18272 as u32;
    let mut v18279: u32 = (v18278 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v18280: u32 = (v18275 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v18281: u32 = (v18280 as u64).wrapping_sub(v18277 as u64)
        as u32;
    let mut v18282: u64 = v18279 as i32 as u64;
    let mut v18283: u32 = (v18281 as u64 >> 1 as u64)
        as u32;
    let mut v18284: u32 = (v18283 as u64
        & 126 as u64 as u64) as u32;
    let mut v18285: u32 = (v18284 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v18286: u32 = ((v18285 as u64) << 1 as u64)
        as u32;
    let mut v18287: u32 = (v18286 as u64
        & 96 as u64 as u64) as u32;
    let mut v18288: u32 = (v18285 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v18289: u32 = (v18288 as u64).wrapping_sub(v18287 as u64)
        as u32;
    let mut v18290: u32 = (v18289 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v18291: u32 = ((v18290 as u64) << 1 as u64)
        as u32;
    let mut v18292: u32 = (v18291 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v18293: u32 = (v18290 as u64).wrapping_sub(v18292 as u64)
        as u32;
    let mut v18294: u32 = (v18293 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v18295: u32 = (v18294 as u64
        ^ 428247153 as u64 as u64) as u32;
    let mut v18296: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v18297: u32 = v18296 as u32;
    let mut v18298: u32 = (v18295 as u64 & v18297 as u64) as u32;
    let mut v18299: u32 = ((v18298 as u64) << 1 as u64)
        as u32;
    let mut v18300: u32 = (v18299 as u64
        & 206 as u64 as u64) as u32;
    let mut v18301: u32 = (v18298 as u64).wrapping_sub(v18300 as u64)
        as u32;
    let mut v18302: u8 = v18301 as u8;
    let mut v18303: u8 = (v18302 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v18304: u8 = (v18303 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v18305: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v18306: u8 = v18305 as u8;
    let mut v18307: u8 = (v18306 as u64
        & 31 as u64 as u64) as u8;
    let mut v18308: u8 = (v18304 as u64 >> v18307 as i32)
        as u8;
    let mut v18309: u64 = v18282 << 3 as u64;
    let mut v18310: u64 = v18309.wrapping_add((*s).v84);
    let mut v18311: u64 = profile_read((*s).ctx, v18310, 8 as u64);
    let mut v18312: u8 = ((v18308 as u64) << 1 as u64)
        as u8;
    let mut v18313: u8 = v18294 as u8;
    let mut v18314: u8 = (v18313 as u64
        ^ 113 as u64 as u64) as u8;
    let mut v18315: u8 = (v18312 as u64
        & 20 as u64 as u64) as u8;
    let mut v18316: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v18317: u8 = v18316 as u8;
    let mut v18318: u8 = (v18317 as u64
        & 31 as u64 as u64) as u8;
    let mut v18319: u8 = ((v18314 as u64) << v18318 as i32)
        as u8;
    let mut v18320: u8 = ((v18319 as u64) << 1 as u64)
        as u8;
    let mut v18321: u8 = (v18320 as u64
        & 100 as u64 as u64) as u8;
    let mut v18322: u64 = v18311
        .wrapping_add(18446744072017982166 as u64 as u64);
    let mut v18323: u64 = profile_read((*s).ctx, v18322, 4 as u64);
    let mut v18324: u32 = v18323 as u32;
    let mut v18325: u32 = (v18324 as u64
        ^ 2885863599 as u64 as u64) as u32;
    let mut v18326: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v18327: u32 = v18326 as u32;
    let mut v18328: u32 = (v18325 as u64 & v18327 as u64) as u32;
    let mut v18329: u32 = ((v18328 as u64) << 1 as u64)
        as u32;
    let mut v18330: u32 = (v18329 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v18331: u32 = (v18328 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v18332: u32 = (v18331 as u64).wrapping_sub(v18330 as u64)
        as u32;
    let mut v18333: u8 = (v18308 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v18334: u8 = (v18333 as u64).wrapping_sub(v18315 as u64)
        as u8;
    let mut v18335: u8 = (v18319 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v18336: u8 = (v18335 as u64).wrapping_sub(v18321 as u64)
        as u8;
    let mut v18337: u32 = (v18332 as u64 >> 1 as u64)
        as u32;
    let mut v18338: u8 = (v18336 as u64 ^ v18334 as u64) as u8;
    let mut v18339: u8 = (v18338 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v18340: u8 = (v18339 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v18341: u32 = v18340 as u32;
    let mut v18342: u64 = v18340 as u64;
    let mut v18343: u32 = (v18341 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v18344: u32 = ((v18341 as u64) << 1 as u64)
        as u32;
    let mut v18345: u32 = (v18344 as u64
        & 500 as u64 as u64) as u32;
    let mut v18346: u32 = (v18343 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v18347: u32 = (v18346 as u64).wrapping_add(v18345 as u64)
        as u32;
    let mut v18348: u64 = v18347 as u64;
    let mut v18349: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18350: u32 = (v18337 as u64 ^ v18324 as u64) as u32;
    let mut v18351: u32 = (v18350 as u64
        ^ 2724497095 as u64 as u64) as u32;
    let mut v18352: u64 = v18342 << 2 as u64;
    let mut v18353: u64 = v18352.wrapping_add(v18349);
    profile_write((*s).ctx, v18353, 4 as u64, v18348);
    let mut v18355: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v18356: u32 = v18355 as u32;
    let mut v18357: u32 = (v18351 as u64 & v18356 as u64) as u32;
    let mut v18358: u32 = ((v18357 as u64) << 1 as u64)
        as u32;
    let mut v18359: u32 = (v18358 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v18360: u32 = (v18357 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v18361: u32 = (v18360 as u64).wrapping_sub(v18359 as u64)
        as u32;
    let mut v18362: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v18363: u32 = v18362 as u32;
    let mut v18364: u32 = (v18351 as u64 & v18363 as u64) as u32;
    let mut v18365: u32 = ((v18364 as u64) << 1 as u64)
        as u32;
    let mut v18366: u32 = (v18365 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v18367: u32 = (v18364 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v18368: u32 = (v18367 as u64).wrapping_sub(v18366 as u64)
        as u32;
    let mut v18369: u32 = (v18361 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v18370: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v18371: u32 = v18370 as u32;
    let mut v18372: u32 = (v18371 as u64
        & 31 as u64 as u64) as u32;
    let mut v18373: u32 = ((v18369 as u64) << v18372) as u32;
    let mut v18374: u32 = ((v18373 as u64) << 1 as u64)
        as u32;
    let mut v18375: u32 = (v18374 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v18376: u32 = (v18368 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v18377: u32 = (v18373 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v18378: u32 = (v18377 as u64).wrapping_sub(v18375 as u64)
        as u32;
    let mut v18379: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v18380: u32 = v18379 as u32;
    let mut v18381: u32 = (v18380 as u64
        & 31 as u64 as u64) as u32;
    let mut v18382: u32 = (v18376 as u64 >> v18381) as u32;
    let mut v18383: u32 = ((v18382 as u64) << 1 as u64)
        as u32;
    let mut v18384: u32 = (v18383 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v18385: u32 = (v18382 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v18386: u32 = (v18385 as u64).wrapping_sub(v18384 as u64)
        as u32;
    let mut v18387: u32 = (v18386 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v18388: u32 = (v18378 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v18389: u32 = (v18388 as u64 | v18387 as u64) as u32;
    let mut v18390: u32 = ((v18389 as u64) << 1 as u64)
        as u32;
    let mut v18391: u32 = (v18390 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v18392: u32 = (v18389 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v18393: u32 = (v18392 as u64).wrapping_sub(v18391 as u64)
        as u32;
    let mut v18394: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v18395: u64 = v18394 ^ (*s).v14059;
    let mut v18396: u32 = v18395 as u32;
    let mut v18397: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18398: u64 = v18352.wrapping_add(v18397);
    let mut v18399: u64 = profile_read((*s).ctx, v18398, 1 as u64);
    let mut v18400: u32 = (v18393 as u64 ^ v18396 as u64) as u32;
    let mut v18401: u32 = (v18400 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v18402: u64 = v18401 as u64;
    let mut v18403: u64 = v18399 << 2 as u64;
    let mut v18404: u64 = v18403 & 1020 as u64 as u64;
    let mut v18405: u64 = v18404.wrapping_add(v18397);
    profile_write((*s).ctx, v18405, 4 as u64, v18402);
    let mut v18407: u64 = (*s)
        .v14058
        .wrapping_add(872 as u64 as u64);
    let mut v18408: u64 = profile_read((*s).ctx, v18407, 4 as u64);
    let mut v18409: u64 = v18408 ^ (*s).v14157;
    let mut v18410: u32 = v18409 as u32;
    let mut v18411: u32 = (v18410 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v18412: u64 = v18411 as u64;
    let mut v18413: u64 = v18272
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v18413);
    let mut v18415: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v18416: u32 = (v18278 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v18417: u64 = v18352.wrapping_add(v18415);
    profile_write((*s).ctx, v18417, 4 as u64, v18412);
    let mut v18419: u64 = v18416 as i32 as u64;
    let mut v18420: u64 = v18419 << 2 as u64;
    let mut v18421: u64 = v18420.wrapping_add((*s).v61);
    let mut v18422: u64 = profile_read((*s).ctx, v18421, 4 as u64);
    let mut v18423: u64 = v18422
        & 4294967295 as u64 as u64;
    let mut v18424: u8 = ((v18423 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v18424 != 0 {
        return 49 as u32
    } else {
        (*s).v68 = 178698 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_49(mut s: *mut forward_state) -> u32 {
    let mut v18426: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v18427: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v18428: u32 = v18427 as u32;
    let mut v18429: u32 = (v18428 as u64
        & 29 as u64 as u64) as u32;
    let mut v18430: u32 = ((v18428 as u64) << 1 as u64)
        as u32;
    let mut v18431: u32 = (v18430 as u64
        & 26 as u64 as u64) as u32;
    let mut v18432: u32 = v18426 as u32;
    let mut v18433: u32 = (v18432 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v18434: u32 = (v18429 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v18435: u32 = (v18434 as u64).wrapping_sub(v18431 as u64)
        as u32;
    let mut v18436: u64 = v18433 as i32 as u64;
    let mut v18437: u32 = (v18435 as u64 >> 1 as u64)
        as u32;
    let mut v18438: u32 = (v18437 as u64
        & 127 as u64 as u64) as u32;
    let mut v18439: u32 = (v18438 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v18440: u32 = ((v18439 as u64) << 1 as u64)
        as u32;
    let mut v18441: u32 = (v18440 as u64
        & 96 as u64 as u64) as u32;
    let mut v18442: u32 = (v18439 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v18443: u32 = (v18442 as u64).wrapping_sub(v18441 as u64)
        as u32;
    let mut v18444: u32 = (v18443 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v18445: u32 = ((v18444 as u64) << 1 as u64)
        as u32;
    let mut v18446: u32 = (v18445 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v18447: u32 = (v18444 as u64).wrapping_sub(v18446 as u64)
        as u32;
    let mut v18448: u32 = (v18447 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v18449: u32 = (v18448 as u64
        ^ 428247152 as u64 as u64) as u32;
    let mut v18450: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v18451: u32 = v18450 as u32;
    let mut v18452: u32 = (v18449 as u64 & v18451 as u64) as u32;
    let mut v18453: u32 = ((v18452 as u64) << 1 as u64)
        as u32;
    let mut v18454: u32 = (v18453 as u64
        & 206 as u64 as u64) as u32;
    let mut v18455: u32 = (v18452 as u64).wrapping_sub(v18454 as u64)
        as u32;
    let mut v18456: u8 = v18455 as u8;
    let mut v18457: u8 = (v18456 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v18458: u8 = (v18457 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v18459: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v18460: u8 = v18459 as u8;
    let mut v18461: u8 = (v18460 as u64
        & 31 as u64 as u64) as u8;
    let mut v18462: u8 = (v18458 as u64 >> v18461 as i32)
        as u8;
    let mut v18463: u64 = v18436 << 3 as u64;
    let mut v18464: u64 = v18463.wrapping_add((*s).v84);
    let mut v18465: u64 = profile_read((*s).ctx, v18464, 8 as u64);
    let mut v18466: u8 = ((v18462 as u64) << 1 as u64)
        as u8;
    let mut v18467: u8 = v18448 as u8;
    let mut v18468: u8 = (v18467 as u64
        ^ 112 as u64 as u64) as u8;
    let mut v18469: u8 = (v18466 as u64
        & 20 as u64 as u64) as u8;
    let mut v18470: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v18471: u8 = v18470 as u8;
    let mut v18472: u8 = (v18471 as u64
        & 31 as u64 as u64) as u8;
    let mut v18473: u8 = ((v18468 as u64) << v18472 as i32)
        as u8;
    let mut v18474: u8 = ((v18473 as u64) << 1 as u64)
        as u8;
    let mut v18475: u8 = (v18474 as u64
        & 100 as u64 as u64) as u8;
    let mut v18476: u64 = v18465
        .wrapping_add(18446744072017982162 as u64 as u64);
    let mut v18477: u64 = profile_read((*s).ctx, v18476, 4 as u64);
    let mut v18478: u32 = v18477 as u32;
    let mut v18479: u32 = (v18478 as u64
        ^ 2885863598 as u64 as u64) as u32;
    let mut v18480: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v18481: u32 = v18480 as u32;
    let mut v18482: u32 = (v18479 as u64 & v18481 as u64) as u32;
    let mut v18483: u32 = ((v18482 as u64) << 1 as u64)
        as u32;
    let mut v18484: u32 = (v18483 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v18485: u32 = (v18482 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v18486: u32 = (v18485 as u64).wrapping_sub(v18484 as u64)
        as u32;
    let mut v18487: u8 = (v18462 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v18488: u8 = (v18487 as u64).wrapping_sub(v18469 as u64)
        as u8;
    let mut v18489: u8 = (v18473 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v18490: u8 = (v18489 as u64).wrapping_sub(v18475 as u64)
        as u8;
    let mut v18491: u32 = (v18486 as u64 >> 1 as u64)
        as u32;
    let mut v18492: u8 = (v18490 as u64 ^ v18488 as u64) as u8;
    let mut v18493: u8 = (v18492 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v18494: u8 = (v18493 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v18495: u32 = v18494 as u32;
    let mut v18496: u64 = v18494 as u64;
    let mut v18497: u32 = (v18495 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v18498: u32 = ((v18495 as u64) << 1 as u64)
        as u32;
    let mut v18499: u32 = (v18498 as u64
        & 500 as u64 as u64) as u32;
    let mut v18500: u32 = (v18497 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v18501: u32 = (v18500 as u64).wrapping_add(v18499 as u64)
        as u32;
    let mut v18502: u64 = v18501 as u64;
    let mut v18503: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18504: u32 = (v18491 as u64 ^ v18478 as u64) as u32;
    let mut v18505: u32 = (v18504 as u64
        ^ 2724497094 as u64 as u64) as u32;
    let mut v18506: u64 = v18496 << 2 as u64;
    let mut v18507: u64 = v18506.wrapping_add(v18503);
    profile_write((*s).ctx, v18507, 4 as u64, v18502);
    let mut v18509: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v18510: u32 = v18509 as u32;
    let mut v18511: u32 = (v18505 as u64 & v18510 as u64) as u32;
    let mut v18512: u32 = ((v18511 as u64) << 1 as u64)
        as u32;
    let mut v18513: u32 = (v18512 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v18514: u32 = (v18511 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v18515: u32 = (v18514 as u64).wrapping_sub(v18513 as u64)
        as u32;
    let mut v18516: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v18517: u32 = v18516 as u32;
    let mut v18518: u32 = (v18505 as u64 & v18517 as u64) as u32;
    let mut v18519: u32 = ((v18518 as u64) << 1 as u64)
        as u32;
    let mut v18520: u32 = (v18519 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v18521: u32 = (v18518 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v18522: u32 = (v18521 as u64).wrapping_sub(v18520 as u64)
        as u32;
    let mut v18523: u32 = (v18515 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v18524: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v18525: u32 = v18524 as u32;
    let mut v18526: u32 = (v18525 as u64
        & 31 as u64 as u64) as u32;
    let mut v18527: u32 = ((v18523 as u64) << v18526) as u32;
    let mut v18528: u32 = ((v18527 as u64) << 1 as u64)
        as u32;
    let mut v18529: u32 = (v18528 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v18530: u32 = (v18522 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v18531: u32 = (v18527 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v18532: u32 = (v18531 as u64).wrapping_sub(v18529 as u64)
        as u32;
    let mut v18533: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v18534: u32 = v18533 as u32;
    let mut v18535: u32 = (v18534 as u64
        & 31 as u64 as u64) as u32;
    let mut v18536: u32 = (v18530 as u64 >> v18535) as u32;
    let mut v18537: u32 = ((v18536 as u64) << 1 as u64)
        as u32;
    let mut v18538: u32 = (v18537 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v18539: u32 = (v18536 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v18540: u32 = (v18539 as u64).wrapping_sub(v18538 as u64)
        as u32;
    let mut v18541: u32 = (v18540 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v18542: u32 = (v18532 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v18543: u32 = (v18542 as u64 | v18541 as u64) as u32;
    let mut v18544: u32 = ((v18543 as u64) << 1 as u64)
        as u32;
    let mut v18545: u32 = (v18544 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v18546: u32 = (v18543 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v18547: u32 = (v18546 as u64).wrapping_sub(v18545 as u64)
        as u32;
    let mut v18548: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v18549: u64 = v18548 ^ (*s).v14059;
    let mut v18550: u32 = v18549 as u32;
    let mut v18551: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18552: u64 = v18506.wrapping_add(v18551);
    let mut v18553: u64 = profile_read((*s).ctx, v18552, 1 as u64);
    let mut v18554: u32 = (v18547 as u64 ^ v18550 as u64) as u32;
    let mut v18555: u32 = (v18554 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v18556: u64 = v18555 as u64;
    let mut v18557: u64 = v18553 << 2 as u64;
    let mut v18558: u64 = v18557 & 1020 as u64 as u64;
    let mut v18559: u64 = v18558.wrapping_add(v18551);
    profile_write((*s).ctx, v18559, 4 as u64, v18556);
    let mut v18561: u64 = (*s)
        .v14058
        .wrapping_add(876 as u64 as u64);
    let mut v18562: u64 = profile_read((*s).ctx, v18561, 4 as u64);
    let mut v18563: u64 = v18562 ^ (*s).v14157;
    let mut v18564: u32 = v18563 as u32;
    let mut v18565: u32 = (v18564 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v18566: u64 = v18565 as u64;
    let mut v18567: u64 = v18426
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v18567);
    let mut v18569: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v18570: u32 = (v18432 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v18571: u64 = v18506.wrapping_add(v18569);
    profile_write((*s).ctx, v18571, 4 as u64, v18566);
    let mut v18573: u64 = v18570 as i32 as u64;
    let mut v18574: u64 = v18573 << 2 as u64;
    let mut v18575: u64 = v18574.wrapping_add((*s).v61);
    let mut v18576: u64 = profile_read((*s).ctx, v18575, 4 as u64);
    let mut v18577: u64 = v18576
        & 4294967295 as u64 as u64;
    let mut v18578: u8 = ((v18577 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v18578 != 0 {
        return 50 as u32
    } else {
        (*s).v68 = 178850 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_50(mut s: *mut forward_state) -> u32 {
    let mut v18580: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v18581: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v18582: u32 = v18581 as u32;
    let mut v18583: u32 = (v18582 as u64
        & 30 as u64 as u64) as u32;
    let mut v18584: u32 = ((v18582 as u64) << 1 as u64)
        as u32;
    let mut v18585: u32 = (v18584 as u64
        & 24 as u64 as u64) as u32;
    let mut v18586: u32 = v18580 as u32;
    let mut v18587: u32 = (v18586 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v18588: u32 = (v18583 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v18589: u32 = (v18588 as u64).wrapping_sub(v18585 as u64)
        as u32;
    let mut v18590: u64 = v18587 as i32 as u64;
    let mut v18591: u32 = (v18589 as u64 >> 1 as u64)
        as u32;
    let mut v18592: u32 = (v18591 as u64
        & 127 as u64 as u64) as u32;
    let mut v18593: u32 = (v18592 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v18594: u32 = ((v18593 as u64) << 1 as u64)
        as u32;
    let mut v18595: u32 = (v18594 as u64
        & 96 as u64 as u64) as u32;
    let mut v18596: u32 = (v18593 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v18597: u32 = (v18596 as u64).wrapping_sub(v18595 as u64)
        as u32;
    let mut v18598: u32 = (v18597 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v18599: u32 = ((v18598 as u64) << 1 as u64)
        as u32;
    let mut v18600: u32 = (v18599 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v18601: u32 = (v18598 as u64).wrapping_sub(v18600 as u64)
        as u32;
    let mut v18602: u32 = (v18601 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v18603: u32 = (v18602 as u64
        ^ 428247155 as u64 as u64) as u32;
    let mut v18604: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v18605: u32 = v18604 as u32;
    let mut v18606: u32 = (v18603 as u64 & v18605 as u64) as u32;
    let mut v18607: u32 = ((v18606 as u64) << 1 as u64)
        as u32;
    let mut v18608: u32 = (v18607 as u64
        & 206 as u64 as u64) as u32;
    let mut v18609: u32 = (v18606 as u64).wrapping_sub(v18608 as u64)
        as u32;
    let mut v18610: u8 = v18609 as u8;
    let mut v18611: u8 = (v18610 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v18612: u8 = (v18611 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v18613: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v18614: u8 = v18613 as u8;
    let mut v18615: u8 = (v18614 as u64
        & 31 as u64 as u64) as u8;
    let mut v18616: u8 = (v18612 as u64 >> v18615 as i32)
        as u8;
    let mut v18617: u64 = v18590 << 3 as u64;
    let mut v18618: u64 = v18617.wrapping_add((*s).v84);
    let mut v18619: u64 = profile_read((*s).ctx, v18618, 8 as u64);
    let mut v18620: u8 = ((v18616 as u64) << 1 as u64)
        as u8;
    let mut v18621: u8 = v18602 as u8;
    let mut v18622: u8 = (v18621 as u64
        ^ 115 as u64 as u64) as u8;
    let mut v18623: u8 = (v18620 as u64
        & 20 as u64 as u64) as u8;
    let mut v18624: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v18625: u8 = v18624 as u8;
    let mut v18626: u8 = (v18625 as u64
        & 31 as u64 as u64) as u8;
    let mut v18627: u8 = ((v18622 as u64) << v18626 as i32)
        as u8;
    let mut v18628: u8 = ((v18627 as u64) << 1 as u64)
        as u8;
    let mut v18629: u8 = (v18628 as u64
        & 100 as u64 as u64) as u8;
    let mut v18630: u64 = v18619
        .wrapping_add(18446744072017982158 as u64 as u64);
    let mut v18631: u64 = profile_read((*s).ctx, v18630, 4 as u64);
    let mut v18632: u32 = v18631 as u32;
    let mut v18633: u32 = (v18632 as u64
        ^ 2885863597 as u64 as u64) as u32;
    let mut v18634: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v18635: u32 = v18634 as u32;
    let mut v18636: u32 = (v18633 as u64 & v18635 as u64) as u32;
    let mut v18637: u32 = ((v18636 as u64) << 1 as u64)
        as u32;
    let mut v18638: u32 = (v18637 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v18639: u32 = (v18636 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v18640: u32 = (v18639 as u64).wrapping_sub(v18638 as u64)
        as u32;
    let mut v18641: u8 = (v18616 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v18642: u8 = (v18641 as u64).wrapping_sub(v18623 as u64)
        as u8;
    let mut v18643: u8 = (v18627 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v18644: u8 = (v18643 as u64).wrapping_sub(v18629 as u64)
        as u8;
    let mut v18645: u32 = (v18640 as u64 >> 1 as u64)
        as u32;
    let mut v18646: u8 = (v18644 as u64 ^ v18642 as u64) as u8;
    let mut v18647: u8 = (v18646 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v18648: u8 = (v18647 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v18649: u32 = v18648 as u32;
    let mut v18650: u64 = v18648 as u64;
    let mut v18651: u32 = (v18649 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v18652: u32 = ((v18649 as u64) << 1 as u64)
        as u32;
    let mut v18653: u32 = (v18652 as u64
        & 500 as u64 as u64) as u32;
    let mut v18654: u32 = (v18651 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v18655: u32 = (v18654 as u64).wrapping_add(v18653 as u64)
        as u32;
    let mut v18656: u64 = v18655 as u64;
    let mut v18657: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18658: u32 = (v18645 as u64 ^ v18632 as u64) as u32;
    let mut v18659: u32 = (v18658 as u64
        ^ 2724497093 as u64 as u64) as u32;
    let mut v18660: u64 = v18650 << 2 as u64;
    let mut v18661: u64 = v18660.wrapping_add(v18657);
    profile_write((*s).ctx, v18661, 4 as u64, v18656);
    let mut v18663: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v18664: u32 = v18663 as u32;
    let mut v18665: u32 = (v18659 as u64 & v18664 as u64) as u32;
    let mut v18666: u32 = ((v18665 as u64) << 1 as u64)
        as u32;
    let mut v18667: u32 = (v18666 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v18668: u32 = (v18665 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v18669: u32 = (v18668 as u64).wrapping_sub(v18667 as u64)
        as u32;
    let mut v18670: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v18671: u32 = v18670 as u32;
    let mut v18672: u32 = (v18659 as u64 & v18671 as u64) as u32;
    let mut v18673: u32 = ((v18672 as u64) << 1 as u64)
        as u32;
    let mut v18674: u32 = (v18673 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v18675: u32 = (v18672 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v18676: u32 = (v18675 as u64).wrapping_sub(v18674 as u64)
        as u32;
    let mut v18677: u32 = (v18669 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v18678: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v18679: u32 = v18678 as u32;
    let mut v18680: u32 = (v18679 as u64
        & 31 as u64 as u64) as u32;
    let mut v18681: u32 = ((v18677 as u64) << v18680) as u32;
    let mut v18682: u32 = ((v18681 as u64) << 1 as u64)
        as u32;
    let mut v18683: u32 = (v18682 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v18684: u32 = (v18676 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v18685: u32 = (v18681 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v18686: u32 = (v18685 as u64).wrapping_sub(v18683 as u64)
        as u32;
    let mut v18687: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v18688: u32 = v18687 as u32;
    let mut v18689: u32 = (v18688 as u64
        & 31 as u64 as u64) as u32;
    let mut v18690: u32 = (v18684 as u64 >> v18689) as u32;
    let mut v18691: u32 = ((v18690 as u64) << 1 as u64)
        as u32;
    let mut v18692: u32 = (v18691 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v18693: u32 = (v18690 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v18694: u32 = (v18693 as u64).wrapping_sub(v18692 as u64)
        as u32;
    let mut v18695: u32 = (v18694 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v18696: u32 = (v18686 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v18697: u32 = (v18696 as u64 | v18695 as u64) as u32;
    let mut v18698: u32 = ((v18697 as u64) << 1 as u64)
        as u32;
    let mut v18699: u32 = (v18698 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v18700: u32 = (v18697 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v18701: u32 = (v18700 as u64).wrapping_sub(v18699 as u64)
        as u32;
    let mut v18702: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v18703: u64 = v18702 ^ (*s).v14059;
    let mut v18704: u32 = v18703 as u32;
    let mut v18705: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18706: u64 = v18660.wrapping_add(v18705);
    let mut v18707: u64 = profile_read((*s).ctx, v18706, 1 as u64);
    let mut v18708: u32 = (v18701 as u64 ^ v18704 as u64) as u32;
    let mut v18709: u32 = (v18708 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v18710: u64 = v18709 as u64;
    let mut v18711: u64 = v18707 << 2 as u64;
    let mut v18712: u64 = v18711 & 1020 as u64 as u64;
    let mut v18713: u64 = v18712.wrapping_add(v18705);
    profile_write((*s).ctx, v18713, 4 as u64, v18710);
    let mut v18715: u64 = (*s)
        .v14058
        .wrapping_add(864 as u64 as u64);
    let mut v18716: u64 = profile_read((*s).ctx, v18715, 4 as u64);
    let mut v18717: u64 = v18716 ^ (*s).v14157;
    let mut v18718: u32 = v18717 as u32;
    let mut v18719: u32 = (v18718 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v18720: u64 = v18719 as u64;
    let mut v18721: u64 = v18580
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v18721);
    let mut v18723: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v18724: u32 = (v18586 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v18725: u64 = v18660.wrapping_add(v18723);
    profile_write((*s).ctx, v18725, 4 as u64, v18720);
    let mut v18727: u64 = v18724 as i32 as u64;
    let mut v18728: u64 = v18727 << 2 as u64;
    let mut v18729: u64 = v18728.wrapping_add((*s).v61);
    let mut v18730: u64 = profile_read((*s).ctx, v18729, 4 as u64);
    let mut v18731: u64 = v18730
        & 4294967295 as u64 as u64;
    let mut v18732: u8 = ((v18731 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v18732 != 0 {
        return 51 as u32
    } else {
        (*s).v68 = 179002 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_51(mut s: *mut forward_state) -> u32 {
    let mut v18734: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v18735: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v18736: u32 = v18735 as u32;
    let mut v18737: u32 = (v18736 as u64
        & 31 as u64 as u64) as u32;
    let mut v18738: u32 = ((v18736 as u64) << 1 as u64)
        as u32;
    let mut v18739: u32 = (v18738 as u64
        & 26 as u64 as u64) as u32;
    let mut v18740: u32 = v18734 as u32;
    let mut v18741: u32 = (v18740 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v18742: u32 = (v18737 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v18743: u32 = (v18742 as u64).wrapping_sub(v18739 as u64)
        as u32;
    let mut v18744: u64 = v18741 as i32 as u64;
    let mut v18745: u32 = (v18743 as u64 >> 1 as u64)
        as u32;
    let mut v18746: u32 = (v18745 as u64
        & 127 as u64 as u64) as u32;
    let mut v18747: u32 = (v18746 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v18748: u32 = ((v18747 as u64) << 1 as u64)
        as u32;
    let mut v18749: u32 = (v18748 as u64
        & 96 as u64 as u64) as u32;
    let mut v18750: u32 = (v18747 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v18751: u32 = (v18750 as u64).wrapping_sub(v18749 as u64)
        as u32;
    let mut v18752: u32 = (v18751 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v18753: u32 = ((v18752 as u64) << 1 as u64)
        as u32;
    let mut v18754: u32 = (v18753 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v18755: u32 = (v18752 as u64).wrapping_sub(v18754 as u64)
        as u32;
    let mut v18756: u32 = (v18755 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v18757: u32 = (v18756 as u64
        ^ 428247154 as u64 as u64) as u32;
    let mut v18758: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v18759: u32 = v18758 as u32;
    let mut v18760: u32 = (v18757 as u64 & v18759 as u64) as u32;
    let mut v18761: u32 = ((v18760 as u64) << 1 as u64)
        as u32;
    let mut v18762: u32 = (v18761 as u64
        & 206 as u64 as u64) as u32;
    let mut v18763: u32 = (v18760 as u64).wrapping_sub(v18762 as u64)
        as u32;
    let mut v18764: u8 = v18763 as u8;
    let mut v18765: u8 = (v18764 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v18766: u8 = (v18765 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v18767: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v18768: u8 = v18767 as u8;
    let mut v18769: u8 = (v18768 as u64
        & 31 as u64 as u64) as u8;
    let mut v18770: u8 = (v18766 as u64 >> v18769 as i32)
        as u8;
    let mut v18771: u64 = v18744 << 3 as u64;
    let mut v18772: u64 = v18771.wrapping_add((*s).v84);
    let mut v18773: u64 = profile_read((*s).ctx, v18772, 8 as u64);
    let mut v18774: u8 = ((v18770 as u64) << 1 as u64)
        as u8;
    let mut v18775: u8 = v18756 as u8;
    let mut v18776: u8 = (v18775 as u64
        ^ 114 as u64 as u64) as u8;
    let mut v18777: u8 = (v18774 as u64
        & 20 as u64 as u64) as u8;
    let mut v18778: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v18779: u8 = v18778 as u8;
    let mut v18780: u8 = (v18779 as u64
        & 31 as u64 as u64) as u8;
    let mut v18781: u8 = ((v18776 as u64) << v18780 as i32)
        as u8;
    let mut v18782: u8 = ((v18781 as u64) << 1 as u64)
        as u8;
    let mut v18783: u8 = (v18782 as u64
        & 100 as u64 as u64) as u8;
    let mut v18784: u64 = v18773
        .wrapping_add(18446744072017982154 as u64 as u64);
    let mut v18785: u64 = profile_read((*s).ctx, v18784, 4 as u64);
    let mut v18786: u32 = v18785 as u32;
    let mut v18787: u32 = (v18786 as u64
        ^ 2885863596 as u64 as u64) as u32;
    let mut v18788: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v18789: u32 = v18788 as u32;
    let mut v18790: u32 = (v18787 as u64 & v18789 as u64) as u32;
    let mut v18791: u32 = ((v18790 as u64) << 1 as u64)
        as u32;
    let mut v18792: u32 = (v18791 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v18793: u32 = (v18790 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v18794: u32 = (v18793 as u64).wrapping_sub(v18792 as u64)
        as u32;
    let mut v18795: u8 = (v18770 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v18796: u8 = (v18795 as u64).wrapping_sub(v18777 as u64)
        as u8;
    let mut v18797: u8 = (v18781 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v18798: u8 = (v18797 as u64).wrapping_sub(v18783 as u64)
        as u8;
    let mut v18799: u32 = (v18794 as u64 >> 1 as u64)
        as u32;
    let mut v18800: u8 = (v18798 as u64 ^ v18796 as u64) as u8;
    let mut v18801: u8 = (v18800 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v18802: u8 = (v18801 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v18803: u32 = v18802 as u32;
    let mut v18804: u64 = v18802 as u64;
    let mut v18805: u32 = (v18803 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v18806: u32 = ((v18803 as u64) << 1 as u64)
        as u32;
    let mut v18807: u32 = (v18806 as u64
        & 500 as u64 as u64) as u32;
    let mut v18808: u32 = (v18805 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v18809: u32 = (v18808 as u64).wrapping_add(v18807 as u64)
        as u32;
    let mut v18810: u64 = v18809 as u64;
    let mut v18811: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18812: u32 = (v18799 as u64 ^ v18786 as u64) as u32;
    let mut v18813: u32 = (v18812 as u64
        ^ 2724497092 as u64 as u64) as u32;
    let mut v18814: u64 = v18804 << 2 as u64;
    let mut v18815: u64 = v18814.wrapping_add(v18811);
    profile_write((*s).ctx, v18815, 4 as u64, v18810);
    let mut v18817: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v18818: u32 = v18817 as u32;
    let mut v18819: u32 = (v18813 as u64 & v18818 as u64) as u32;
    let mut v18820: u32 = ((v18819 as u64) << 1 as u64)
        as u32;
    let mut v18821: u32 = (v18820 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v18822: u32 = (v18819 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v18823: u32 = (v18822 as u64).wrapping_sub(v18821 as u64)
        as u32;
    let mut v18824: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v18825: u32 = v18824 as u32;
    let mut v18826: u32 = (v18813 as u64 & v18825 as u64) as u32;
    let mut v18827: u32 = ((v18826 as u64) << 1 as u64)
        as u32;
    let mut v18828: u32 = (v18827 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v18829: u32 = (v18826 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v18830: u32 = (v18829 as u64).wrapping_sub(v18828 as u64)
        as u32;
    let mut v18831: u32 = (v18823 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v18832: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v18833: u32 = v18832 as u32;
    let mut v18834: u32 = (v18833 as u64
        & 31 as u64 as u64) as u32;
    let mut v18835: u32 = ((v18831 as u64) << v18834) as u32;
    let mut v18836: u32 = ((v18835 as u64) << 1 as u64)
        as u32;
    let mut v18837: u32 = (v18836 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v18838: u32 = (v18830 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v18839: u32 = (v18835 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v18840: u32 = (v18839 as u64).wrapping_sub(v18837 as u64)
        as u32;
    let mut v18841: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v18842: u32 = v18841 as u32;
    let mut v18843: u32 = (v18842 as u64
        & 31 as u64 as u64) as u32;
    let mut v18844: u32 = (v18838 as u64 >> v18843) as u32;
    let mut v18845: u32 = ((v18844 as u64) << 1 as u64)
        as u32;
    let mut v18846: u32 = (v18845 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v18847: u32 = (v18844 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v18848: u32 = (v18847 as u64).wrapping_sub(v18846 as u64)
        as u32;
    let mut v18849: u32 = (v18848 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v18850: u32 = (v18840 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v18851: u32 = (v18850 as u64 | v18849 as u64) as u32;
    let mut v18852: u32 = ((v18851 as u64) << 1 as u64)
        as u32;
    let mut v18853: u32 = (v18852 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v18854: u32 = (v18851 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v18855: u32 = (v18854 as u64).wrapping_sub(v18853 as u64)
        as u32;
    let mut v18856: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v18857: u64 = v18856 ^ (*s).v14059;
    let mut v18858: u32 = v18857 as u32;
    let mut v18859: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18860: u64 = v18814.wrapping_add(v18859);
    let mut v18861: u64 = profile_read((*s).ctx, v18860, 1 as u64);
    let mut v18862: u32 = (v18855 as u64 ^ v18858 as u64) as u32;
    let mut v18863: u32 = (v18862 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v18864: u64 = v18863 as u64;
    let mut v18865: u64 = v18861 << 2 as u64;
    let mut v18866: u64 = v18865 & 1020 as u64 as u64;
    let mut v18867: u64 = v18866.wrapping_add(v18859);
    profile_write((*s).ctx, v18867, 4 as u64, v18864);
    let mut v18869: u64 = (*s)
        .v14058
        .wrapping_add(868 as u64 as u64);
    let mut v18870: u64 = profile_read((*s).ctx, v18869, 4 as u64);
    let mut v18871: u64 = v18870 ^ (*s).v14157;
    let mut v18872: u32 = v18871 as u32;
    let mut v18873: u32 = (v18872 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v18874: u64 = v18873 as u64;
    let mut v18875: u64 = v18734
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v18875);
    let mut v18877: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v18878: u32 = (v18740 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v18879: u64 = v18814.wrapping_add(v18877);
    profile_write((*s).ctx, v18879, 4 as u64, v18874);
    let mut v18881: u64 = v18878 as i32 as u64;
    let mut v18882: u64 = v18881 << 2 as u64;
    let mut v18883: u64 = v18882.wrapping_add((*s).v61);
    let mut v18884: u64 = profile_read((*s).ctx, v18883, 4 as u64);
    let mut v18885: u64 = v18884
        & 4294967295 as u64 as u64;
    let mut v18886: u8 = ((v18885 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v18886 != 0 {
        return 52 as u32
    } else {
        (*s).v68 = 179154 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_52(mut s: *mut forward_state) -> u32 {
    let mut v18888: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v18889: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v18890: u32 = v18889 as u32;
    let mut v18891: u32 = v18888 as u32;
    let mut v18892: u32 = (v18891 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v18893: u64 = v18892 as i32 as u64;
    let mut v18894: u32 = (v18890 as u64 >> 1 as u64)
        as u32;
    let mut v18895: u32 = (v18894 as u64
        & 16 as u64 as u64) as u32;
    let mut v18896: u32 = (139225119 as u64 as u64)
        .wrapping_sub(v18895 as u64) as u32;
    let mut v18897: u32 = (v18896 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v18898: u32 = (v18897 as u64)
        .wrapping_add(4043473768 as u64 as u64) as u32;
    let mut v18899: u32 = (v18898 as u64
        & 48 as u64 as u64) as u32;
    let mut v18900: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v18901: u32 = v18900 as u32;
    let mut v18902: u32 = (v18899 as u64 & v18901 as u64) as u32;
    let mut v18903: u32 = ((v18902 as u64) << 1 as u64)
        as u32;
    let mut v18904: u32 = (v18903 as u64
        & 64 as u64 as u64) as u32;
    let mut v18905: u32 = (v18902 as u64).wrapping_sub(v18904 as u64)
        as u32;
    let mut v18906: u8 = v18905 as u8;
    let mut v18907: u8 = (v18906 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v18908: u8 = (v18907 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v18909: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v18910: u8 = v18909 as u8;
    let mut v18911: u8 = (v18910 as u64
        & 31 as u64 as u64) as u8;
    let mut v18912: u8 = (v18908 as u64 >> v18911 as i32)
        as u8;
    let mut v18913: u64 = v18893 << 3 as u64;
    let mut v18914: u64 = v18913.wrapping_add((*s).v84);
    let mut v18915: u64 = profile_read((*s).ctx, v18914, 8 as u64);
    let mut v18916: u8 = ((v18912 as u64) << 1 as u64)
        as u8;
    let mut v18917: u8 = v18898 as u8;
    let mut v18918: u8 = (v18917 as u64
        & 48 as u64 as u64) as u8;
    let mut v18919: u8 = (v18916 as u64
        & 20 as u64 as u64) as u8;
    let mut v18920: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v18921: u8 = v18920 as u8;
    let mut v18922: u8 = (v18921 as u64
        & 31 as u64 as u64) as u8;
    let mut v18923: u8 = ((v18918 as u64) << v18922 as i32)
        as u8;
    let mut v18924: u8 = ((v18923 as u64) << 1 as u64)
        as u8;
    let mut v18925: u8 = (v18924 as u64
        & 96 as u64 as u64) as u8;
    let mut v18926: u64 = v18915
        .wrapping_add(18446744072017982278 as u64 as u64);
    let mut v18927: u64 = profile_read((*s).ctx, v18926, 4 as u64);
    let mut v18928: u32 = v18927 as u32;
    let mut v18929: u32 = (v18928 as u64
        ^ 2885863571 as u64 as u64) as u32;
    let mut v18930: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v18931: u32 = v18930 as u32;
    let mut v18932: u32 = (v18929 as u64 & v18931 as u64) as u32;
    let mut v18933: u32 = ((v18932 as u64) << 1 as u64)
        as u32;
    let mut v18934: u32 = (v18933 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v18935: u32 = (v18932 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v18936: u32 = (v18935 as u64).wrapping_sub(v18934 as u64)
        as u32;
    let mut v18937: u8 = (v18912 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v18938: u8 = (v18937 as u64).wrapping_sub(v18919 as u64)
        as u8;
    let mut v18939: u8 = (v18923 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v18940: u8 = (v18939 as u64).wrapping_sub(v18925 as u64)
        as u8;
    let mut v18941: u32 = (v18936 as u64 >> 1 as u64)
        as u32;
    let mut v18942: u8 = (v18940 as u64 ^ v18938 as u64) as u8;
    let mut v18943: u8 = (v18942 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v18944: u8 = (v18943 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v18945: u32 = v18944 as u32;
    let mut v18946: u64 = v18944 as u64;
    let mut v18947: u32 = (v18945 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v18948: u32 = ((v18945 as u64) << 1 as u64)
        as u32;
    let mut v18949: u32 = (v18948 as u64
        & 500 as u64 as u64) as u32;
    let mut v18950: u32 = (v18947 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v18951: u32 = (v18950 as u64).wrapping_add(v18949 as u64)
        as u32;
    let mut v18952: u64 = v18951 as u64;
    let mut v18953: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v18954: u32 = (v18941 as u64 ^ v18928 as u64) as u32;
    let mut v18955: u32 = (v18954 as u64
        ^ 2724497147 as u64 as u64) as u32;
    let mut v18956: u64 = v18946 << 2 as u64;
    let mut v18957: u64 = v18956.wrapping_add(v18953);
    profile_write((*s).ctx, v18957, 4 as u64, v18952);
    let mut v18959: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v18960: u32 = v18959 as u32;
    let mut v18961: u32 = (v18955 as u64 & v18960 as u64) as u32;
    let mut v18962: u32 = ((v18961 as u64) << 1 as u64)
        as u32;
    let mut v18963: u32 = (v18962 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v18964: u32 = (v18961 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v18965: u32 = (v18964 as u64).wrapping_sub(v18963 as u64)
        as u32;
    let mut v18966: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v18967: u32 = v18966 as u32;
    let mut v18968: u32 = (v18955 as u64 & v18967 as u64) as u32;
    let mut v18969: u32 = ((v18968 as u64) << 1 as u64)
        as u32;
    let mut v18970: u32 = (v18969 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v18971: u32 = (v18968 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v18972: u32 = (v18971 as u64).wrapping_sub(v18970 as u64)
        as u32;
    let mut v18973: u32 = (v18965 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v18974: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v18975: u32 = v18974 as u32;
    let mut v18976: u32 = (v18975 as u64
        & 31 as u64 as u64) as u32;
    let mut v18977: u32 = ((v18973 as u64) << v18976) as u32;
    let mut v18978: u32 = ((v18977 as u64) << 1 as u64)
        as u32;
    let mut v18979: u32 = (v18978 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v18980: u32 = (v18972 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v18981: u32 = (v18977 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v18982: u32 = (v18981 as u64).wrapping_sub(v18979 as u64)
        as u32;
    let mut v18983: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v18984: u32 = v18983 as u32;
    let mut v18985: u32 = (v18984 as u64
        & 31 as u64 as u64) as u32;
    let mut v18986: u32 = (v18980 as u64 >> v18985) as u32;
    let mut v18987: u32 = ((v18986 as u64) << 1 as u64)
        as u32;
    let mut v18988: u32 = (v18987 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v18989: u32 = (v18986 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v18990: u32 = (v18989 as u64).wrapping_sub(v18988 as u64)
        as u32;
    let mut v18991: u32 = (v18990 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v18992: u32 = (v18982 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v18993: u32 = (v18992 as u64 | v18991 as u64) as u32;
    let mut v18994: u32 = ((v18993 as u64) << 1 as u64)
        as u32;
    let mut v18995: u32 = (v18994 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v18996: u32 = (v18993 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v18997: u32 = (v18996 as u64).wrapping_sub(v18995 as u64)
        as u32;
    let mut v18998: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v18999: u64 = v18998 ^ (*s).v14059;
    let mut v19000: u32 = v18999 as u32;
    let mut v19001: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19002: u64 = v18956.wrapping_add(v19001);
    let mut v19003: u64 = profile_read((*s).ctx, v19002, 1 as u64);
    let mut v19004: u32 = (v18997 as u64 ^ v19000 as u64) as u32;
    let mut v19005: u32 = (v19004 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v19006: u64 = v19005 as u64;
    let mut v19007: u64 = v19003 << 2 as u64;
    let mut v19008: u64 = v19007 & 1020 as u64 as u64;
    let mut v19009: u64 = v19008.wrapping_add(v19001);
    profile_write((*s).ctx, v19009, 4 as u64, v19006);
    let mut v19011: u64 = (*s)
        .v14058
        .wrapping_add(920 as u64 as u64);
    let mut v19012: u64 = profile_read((*s).ctx, v19011, 4 as u64);
    let mut v19013: u64 = v19012 ^ (*s).v14157;
    let mut v19014: u32 = v19013 as u32;
    let mut v19015: u32 = (v19014 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v19016: u64 = v19015 as u64;
    let mut v19017: u64 = v18888
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v19017);
    let mut v19019: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v19020: u32 = (v18891 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v19021: u64 = v18956.wrapping_add(v19019);
    profile_write((*s).ctx, v19021, 4 as u64, v19016);
    let mut v19023: u64 = v19020 as i32 as u64;
    let mut v19024: u64 = v19023 << 2 as u64;
    let mut v19025: u64 = v19024.wrapping_add((*s).v61);
    let mut v19026: u64 = profile_read((*s).ctx, v19025, 4 as u64);
    let mut v19027: u64 = v19026
        & 4294967295 as u64 as u64;
    let mut v19028: u8 = ((v19027 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v19028 != 0 {
        return 53 as u32
    } else {
        (*s).v68 = 179306 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_53(mut s: *mut forward_state) -> u32 {
    let mut v19030: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v19031: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v19032: u32 = v19031 as u32;
    let mut v19033: u32 = (v19032 as u64
        & 33 as u64 as u64) as u32;
    let mut v19034: u32 = ((v19032 as u64) << 1 as u64)
        as u32;
    let mut v19035: u32 = (v19034 as u64
        & 2 as u64 as u64) as u32;
    let mut v19036: u32 = v19030 as u32;
    let mut v19037: u32 = (v19036 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v19038: u32 = (v19033 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v19039: u32 = (v19038 as u64).wrapping_sub(v19035 as u64)
        as u32;
    let mut v19040: u64 = v19037 as i32 as u64;
    let mut v19041: u32 = (v19039 as u64 >> 1 as u64)
        as u32;
    let mut v19042: u32 = (v19041 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v19043: u32 = ((v19042 as u64) << 1 as u64)
        as u32;
    let mut v19044: u32 = (v19043 as u64
        & 96 as u64 as u64) as u32;
    let mut v19045: u32 = (v19042 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v19046: u32 = (v19045 as u64).wrapping_sub(v19044 as u64)
        as u32;
    let mut v19047: u32 = (v19046 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v19048: u32 = ((v19047 as u64) << 1 as u64)
        as u32;
    let mut v19049: u32 = (v19048 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v19050: u32 = (v19047 as u64).wrapping_sub(v19049 as u64)
        as u32;
    let mut v19051: u32 = (v19050 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v19052: u32 = (v19051 as u64
        ^ 428247116 as u64 as u64) as u32;
    let mut v19053: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v19054: u32 = v19053 as u32;
    let mut v19055: u32 = (v19052 as u64 & v19054 as u64) as u32;
    let mut v19056: u32 = ((v19055 as u64) << 1 as u64)
        as u32;
    let mut v19057: u32 = (v19056 as u64
        & 206 as u64 as u64) as u32;
    let mut v19058: u32 = (v19055 as u64).wrapping_sub(v19057 as u64)
        as u32;
    let mut v19059: u8 = v19058 as u8;
    let mut v19060: u8 = (v19059 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v19061: u8 = (v19060 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v19062: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v19063: u8 = v19062 as u8;
    let mut v19064: u8 = (v19063 as u64
        & 31 as u64 as u64) as u8;
    let mut v19065: u8 = (v19061 as u64 >> v19064 as i32)
        as u8;
    let mut v19066: u64 = v19040 << 3 as u64;
    let mut v19067: u64 = v19066.wrapping_add((*s).v84);
    let mut v19068: u64 = profile_read((*s).ctx, v19067, 8 as u64);
    let mut v19069: u8 = ((v19065 as u64) << 1 as u64)
        as u8;
    let mut v19070: u8 = v19051 as u8;
    let mut v19071: u8 = (v19070 as u64
        ^ 76 as u64 as u64) as u8;
    let mut v19072: u8 = (v19069 as u64
        & 20 as u64 as u64) as u8;
    let mut v19073: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v19074: u8 = v19073 as u8;
    let mut v19075: u8 = (v19074 as u64
        & 31 as u64 as u64) as u8;
    let mut v19076: u8 = ((v19071 as u64) << v19075 as i32)
        as u8;
    let mut v19077: u8 = ((v19076 as u64) << 1 as u64)
        as u8;
    let mut v19078: u8 = (v19077 as u64
        & 100 as u64 as u64) as u8;
    let mut v19079: u64 = v19068
        .wrapping_add(18446744072017982274 as u64 as u64);
    let mut v19080: u64 = profile_read((*s).ctx, v19079, 4 as u64);
    let mut v19081: u32 = v19080 as u32;
    let mut v19082: u32 = (v19081 as u64
        ^ 2885863570 as u64 as u64) as u32;
    let mut v19083: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v19084: u32 = v19083 as u32;
    let mut v19085: u32 = (v19082 as u64 & v19084 as u64) as u32;
    let mut v19086: u32 = ((v19085 as u64) << 1 as u64)
        as u32;
    let mut v19087: u32 = (v19086 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v19088: u32 = (v19085 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v19089: u32 = (v19088 as u64).wrapping_sub(v19087 as u64)
        as u32;
    let mut v19090: u8 = (v19065 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v19091: u8 = (v19090 as u64).wrapping_sub(v19072 as u64)
        as u8;
    let mut v19092: u8 = (v19076 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v19093: u8 = (v19092 as u64).wrapping_sub(v19078 as u64)
        as u8;
    let mut v19094: u32 = (v19089 as u64 >> 1 as u64)
        as u32;
    let mut v19095: u8 = (v19093 as u64 ^ v19091 as u64) as u8;
    let mut v19096: u8 = (v19095 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v19097: u8 = (v19096 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v19098: u32 = v19097 as u32;
    let mut v19099: u64 = v19097 as u64;
    let mut v19100: u32 = (v19098 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v19101: u32 = ((v19098 as u64) << 1 as u64)
        as u32;
    let mut v19102: u32 = (v19101 as u64
        & 500 as u64 as u64) as u32;
    let mut v19103: u32 = (v19100 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v19104: u32 = (v19103 as u64).wrapping_add(v19102 as u64)
        as u32;
    let mut v19105: u64 = v19104 as u64;
    let mut v19106: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19107: u32 = (v19094 as u64 ^ v19081 as u64) as u32;
    let mut v19108: u32 = (v19107 as u64
        ^ 2724497146 as u64 as u64) as u32;
    let mut v19109: u64 = v19099 << 2 as u64;
    let mut v19110: u64 = v19109.wrapping_add(v19106);
    profile_write((*s).ctx, v19110, 4 as u64, v19105);
    let mut v19112: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v19113: u32 = v19112 as u32;
    let mut v19114: u32 = (v19108 as u64 & v19113 as u64) as u32;
    let mut v19115: u32 = ((v19114 as u64) << 1 as u64)
        as u32;
    let mut v19116: u32 = (v19115 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v19117: u32 = (v19114 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v19118: u32 = (v19117 as u64).wrapping_sub(v19116 as u64)
        as u32;
    let mut v19119: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v19120: u32 = v19119 as u32;
    let mut v19121: u32 = (v19108 as u64 & v19120 as u64) as u32;
    let mut v19122: u32 = ((v19121 as u64) << 1 as u64)
        as u32;
    let mut v19123: u32 = (v19122 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v19124: u32 = (v19121 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v19125: u32 = (v19124 as u64).wrapping_sub(v19123 as u64)
        as u32;
    let mut v19126: u32 = (v19118 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v19127: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v19128: u32 = v19127 as u32;
    let mut v19129: u32 = (v19128 as u64
        & 31 as u64 as u64) as u32;
    let mut v19130: u32 = ((v19126 as u64) << v19129) as u32;
    let mut v19131: u32 = ((v19130 as u64) << 1 as u64)
        as u32;
    let mut v19132: u32 = (v19131 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v19133: u32 = (v19125 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v19134: u32 = (v19130 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v19135: u32 = (v19134 as u64).wrapping_sub(v19132 as u64)
        as u32;
    let mut v19136: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v19137: u32 = v19136 as u32;
    let mut v19138: u32 = (v19137 as u64
        & 31 as u64 as u64) as u32;
    let mut v19139: u32 = (v19133 as u64 >> v19138) as u32;
    let mut v19140: u32 = ((v19139 as u64) << 1 as u64)
        as u32;
    let mut v19141: u32 = (v19140 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v19142: u32 = (v19139 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v19143: u32 = (v19142 as u64).wrapping_sub(v19141 as u64)
        as u32;
    let mut v19144: u32 = (v19143 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v19145: u32 = (v19135 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v19146: u32 = (v19145 as u64 | v19144 as u64) as u32;
    let mut v19147: u32 = ((v19146 as u64) << 1 as u64)
        as u32;
    let mut v19148: u32 = (v19147 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v19149: u32 = (v19146 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v19150: u32 = (v19149 as u64).wrapping_sub(v19148 as u64)
        as u32;
    let mut v19151: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v19152: u64 = v19151 ^ (*s).v14059;
    let mut v19153: u32 = v19152 as u32;
    let mut v19154: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19155: u64 = v19109.wrapping_add(v19154);
    let mut v19156: u64 = profile_read((*s).ctx, v19155, 1 as u64);
    let mut v19157: u32 = (v19150 as u64 ^ v19153 as u64) as u32;
    let mut v19158: u32 = (v19157 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v19159: u64 = v19158 as u64;
    let mut v19160: u64 = v19156 << 2 as u64;
    let mut v19161: u64 = v19160 & 1020 as u64 as u64;
    let mut v19162: u64 = v19161.wrapping_add(v19154);
    profile_write((*s).ctx, v19162, 4 as u64, v19159);
    let mut v19164: u64 = (*s)
        .v14058
        .wrapping_add(924 as u64 as u64);
    let mut v19165: u64 = profile_read((*s).ctx, v19164, 4 as u64);
    let mut v19166: u64 = v19165 ^ (*s).v14157;
    let mut v19167: u32 = v19166 as u32;
    let mut v19168: u32 = (v19167 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v19169: u64 = v19168 as u64;
    let mut v19170: u64 = v19030
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v19170);
    let mut v19172: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v19173: u32 = (v19036 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v19174: u64 = v19109.wrapping_add(v19172);
    profile_write((*s).ctx, v19174, 4 as u64, v19169);
    let mut v19176: u64 = v19173 as i32 as u64;
    let mut v19177: u64 = v19176 << 2 as u64;
    let mut v19178: u64 = v19177.wrapping_add((*s).v61);
    let mut v19179: u64 = profile_read((*s).ctx, v19178, 4 as u64);
    let mut v19180: u64 = v19179
        & 4294967295 as u64 as u64;
    let mut v19181: u8 = ((v19180 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v19181 != 0 {
        return 54 as u32
    } else {
        (*s).v68 = 179458 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_54(mut s: *mut forward_state) -> u32 {
    let mut v19183: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v19184: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v19185: u32 = v19184 as u32;
    let mut v19186: u32 = v19183 as u32;
    let mut v19187: u32 = (v19186 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v19188: u64 = v19187 as i32 as u64;
    let mut v19189: u32 = (v19185 as u64 >> 1 as u64)
        as u32;
    let mut v19190: u32 = (v19189 as u64
        & 17 as u64 as u64) as u32;
    let mut v19191: u32 = (v19190 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v19192: u32 = ((v19191 as u64) << 1 as u64)
        as u32;
    let mut v19193: u32 = (v19192 as u64
        & 96 as u64 as u64) as u32;
    let mut v19194: u32 = (v19191 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v19195: u32 = (v19194 as u64).wrapping_sub(v19193 as u64)
        as u32;
    let mut v19196: u32 = (v19195 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v19197: u32 = ((v19196 as u64) << 1 as u64)
        as u32;
    let mut v19198: u32 = (v19197 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v19199: u32 = (v19196 as u64).wrapping_sub(v19198 as u64)
        as u32;
    let mut v19200: u32 = (v19199 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v19201: u32 = (v19200 as u64
        ^ 428247119 as u64 as u64) as u32;
    let mut v19202: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v19203: u32 = v19202 as u32;
    let mut v19204: u32 = (v19201 as u64 & v19203 as u64) as u32;
    let mut v19205: u32 = ((v19204 as u64) << 1 as u64)
        as u32;
    let mut v19206: u32 = (v19205 as u64
        & 206 as u64 as u64) as u32;
    let mut v19207: u32 = (v19204 as u64).wrapping_sub(v19206 as u64)
        as u32;
    let mut v19208: u8 = v19207 as u8;
    let mut v19209: u8 = (v19208 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v19210: u8 = (v19209 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v19211: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v19212: u8 = v19211 as u8;
    let mut v19213: u8 = (v19212 as u64
        & 31 as u64 as u64) as u8;
    let mut v19214: u8 = (v19210 as u64 >> v19213 as i32)
        as u8;
    let mut v19215: u64 = v19188 << 3 as u64;
    let mut v19216: u64 = v19215.wrapping_add((*s).v84);
    let mut v19217: u64 = profile_read((*s).ctx, v19216, 8 as u64);
    let mut v19218: u8 = ((v19214 as u64) << 1 as u64)
        as u8;
    let mut v19219: u8 = v19200 as u8;
    let mut v19220: u8 = (v19219 as u64
        ^ 79 as u64 as u64) as u8;
    let mut v19221: u8 = (v19218 as u64
        & 20 as u64 as u64) as u8;
    let mut v19222: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v19223: u8 = v19222 as u8;
    let mut v19224: u8 = (v19223 as u64
        & 31 as u64 as u64) as u8;
    let mut v19225: u8 = ((v19220 as u64) << v19224 as i32)
        as u8;
    let mut v19226: u8 = ((v19225 as u64) << 1 as u64)
        as u8;
    let mut v19227: u8 = (v19226 as u64
        & 100 as u64 as u64) as u8;
    let mut v19228: u64 = v19217
        .wrapping_add(18446744072017982270 as u64 as u64);
    let mut v19229: u64 = profile_read((*s).ctx, v19228, 4 as u64);
    let mut v19230: u32 = v19229 as u32;
    let mut v19231: u32 = (v19230 as u64
        ^ 2885863569 as u64 as u64) as u32;
    let mut v19232: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v19233: u32 = v19232 as u32;
    let mut v19234: u32 = (v19231 as u64 & v19233 as u64) as u32;
    let mut v19235: u32 = ((v19234 as u64) << 1 as u64)
        as u32;
    let mut v19236: u32 = (v19235 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v19237: u32 = (v19234 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v19238: u32 = (v19237 as u64).wrapping_sub(v19236 as u64)
        as u32;
    let mut v19239: u8 = (v19214 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v19240: u8 = (v19239 as u64).wrapping_sub(v19221 as u64)
        as u8;
    let mut v19241: u8 = (v19225 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v19242: u8 = (v19241 as u64).wrapping_sub(v19227 as u64)
        as u8;
    let mut v19243: u32 = (v19238 as u64 >> 1 as u64)
        as u32;
    let mut v19244: u8 = (v19242 as u64 ^ v19240 as u64) as u8;
    let mut v19245: u8 = (v19244 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v19246: u8 = (v19245 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v19247: u32 = v19246 as u32;
    let mut v19248: u64 = v19246 as u64;
    let mut v19249: u32 = (v19247 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v19250: u32 = ((v19247 as u64) << 1 as u64)
        as u32;
    let mut v19251: u32 = (v19250 as u64
        & 500 as u64 as u64) as u32;
    let mut v19252: u32 = (v19249 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v19253: u32 = (v19252 as u64).wrapping_add(v19251 as u64)
        as u32;
    let mut v19254: u64 = v19253 as u64;
    let mut v19255: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19256: u32 = (v19243 as u64 ^ v19230 as u64) as u32;
    let mut v19257: u32 = (v19256 as u64
        ^ 2724497145 as u64 as u64) as u32;
    let mut v19258: u64 = v19248 << 2 as u64;
    let mut v19259: u64 = v19258.wrapping_add(v19255);
    profile_write((*s).ctx, v19259, 4 as u64, v19254);
    let mut v19261: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v19262: u32 = v19261 as u32;
    let mut v19263: u32 = (v19257 as u64 & v19262 as u64) as u32;
    let mut v19264: u32 = ((v19263 as u64) << 1 as u64)
        as u32;
    let mut v19265: u32 = (v19264 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v19266: u32 = (v19263 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v19267: u32 = (v19266 as u64).wrapping_sub(v19265 as u64)
        as u32;
    let mut v19268: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v19269: u32 = v19268 as u32;
    let mut v19270: u32 = (v19257 as u64 & v19269 as u64) as u32;
    let mut v19271: u32 = ((v19270 as u64) << 1 as u64)
        as u32;
    let mut v19272: u32 = (v19271 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v19273: u32 = (v19270 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v19274: u32 = (v19273 as u64).wrapping_sub(v19272 as u64)
        as u32;
    let mut v19275: u32 = (v19267 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v19276: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v19277: u32 = v19276 as u32;
    let mut v19278: u32 = (v19277 as u64
        & 31 as u64 as u64) as u32;
    let mut v19279: u32 = ((v19275 as u64) << v19278) as u32;
    let mut v19280: u32 = ((v19279 as u64) << 1 as u64)
        as u32;
    let mut v19281: u32 = (v19280 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v19282: u32 = (v19274 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v19283: u32 = (v19279 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v19284: u32 = (v19283 as u64).wrapping_sub(v19281 as u64)
        as u32;
    let mut v19285: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v19286: u32 = v19285 as u32;
    let mut v19287: u32 = (v19286 as u64
        & 31 as u64 as u64) as u32;
    let mut v19288: u32 = (v19282 as u64 >> v19287) as u32;
    let mut v19289: u32 = ((v19288 as u64) << 1 as u64)
        as u32;
    let mut v19290: u32 = (v19289 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v19291: u32 = (v19288 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v19292: u32 = (v19291 as u64).wrapping_sub(v19290 as u64)
        as u32;
    let mut v19293: u32 = (v19292 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v19294: u32 = (v19284 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v19295: u32 = (v19294 as u64 | v19293 as u64) as u32;
    let mut v19296: u32 = ((v19295 as u64) << 1 as u64)
        as u32;
    let mut v19297: u32 = (v19296 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v19298: u32 = (v19295 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v19299: u32 = (v19298 as u64).wrapping_sub(v19297 as u64)
        as u32;
    let mut v19300: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v19301: u64 = v19300 ^ (*s).v14059;
    let mut v19302: u32 = v19301 as u32;
    let mut v19303: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19304: u64 = v19258.wrapping_add(v19303);
    let mut v19305: u64 = profile_read((*s).ctx, v19304, 1 as u64);
    let mut v19306: u32 = (v19299 as u64 ^ v19302 as u64) as u32;
    let mut v19307: u32 = (v19306 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v19308: u64 = v19307 as u64;
    let mut v19309: u64 = v19305 << 2 as u64;
    let mut v19310: u64 = v19309 & 1020 as u64 as u64;
    let mut v19311: u64 = v19310.wrapping_add(v19303);
    profile_write((*s).ctx, v19311, 4 as u64, v19308);
    let mut v19313: u64 = (*s)
        .v14058
        .wrapping_add(912 as u64 as u64);
    let mut v19314: u64 = profile_read((*s).ctx, v19313, 4 as u64);
    let mut v19315: u64 = v19314 ^ (*s).v14157;
    let mut v19316: u32 = v19315 as u32;
    let mut v19317: u32 = (v19316 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v19318: u64 = v19317 as u64;
    let mut v19319: u64 = v19183
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v19319);
    let mut v19321: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v19322: u32 = (v19186 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v19323: u64 = v19258.wrapping_add(v19321);
    profile_write((*s).ctx, v19323, 4 as u64, v19318);
    let mut v19325: u64 = v19322 as i32 as u64;
    let mut v19326: u64 = v19325 << 2 as u64;
    let mut v19327: u64 = v19326.wrapping_add((*s).v61);
    let mut v19328: u64 = profile_read((*s).ctx, v19327, 4 as u64);
    let mut v19329: u64 = v19328
        & 4294967295 as u64 as u64;
    let mut v19330: u8 = ((v19329 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v19330 != 0 {
        return 55 as u32
    } else {
        (*s).v68 = 179610 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_55(mut s: *mut forward_state) -> u32 {
    let mut v19332: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v19333: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v19334: u32 = v19333 as u32;
    let mut v19335: u32 = (v19334 as u64
        & 35 as u64 as u64) as u32;
    let mut v19336: u32 = ((v19334 as u64) << 1 as u64)
        as u32;
    let mut v19337: u32 = (v19336 as u64
        & 2 as u64 as u64) as u32;
    let mut v19338: u32 = v19332 as u32;
    let mut v19339: u32 = (v19338 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v19340: u32 = (v19335 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v19341: u32 = (v19340 as u64).wrapping_sub(v19337 as u64)
        as u32;
    let mut v19342: u64 = v19339 as i32 as u64;
    let mut v19343: u32 = (v19341 as u64 >> 1 as u64)
        as u32;
    let mut v19344: u32 = (v19343 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v19345: u32 = ((v19344 as u64) << 1 as u64)
        as u32;
    let mut v19346: u32 = (v19345 as u64
        & 96 as u64 as u64) as u32;
    let mut v19347: u32 = (v19344 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v19348: u32 = (v19347 as u64).wrapping_sub(v19346 as u64)
        as u32;
    let mut v19349: u32 = (v19348 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v19350: u32 = ((v19349 as u64) << 1 as u64)
        as u32;
    let mut v19351: u32 = (v19350 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v19352: u32 = (v19349 as u64).wrapping_sub(v19351 as u64)
        as u32;
    let mut v19353: u32 = (v19352 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v19354: u32 = (v19353 as u64
        ^ 428247118 as u64 as u64) as u32;
    let mut v19355: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v19356: u32 = v19355 as u32;
    let mut v19357: u32 = (v19354 as u64 & v19356 as u64) as u32;
    let mut v19358: u32 = ((v19357 as u64) << 1 as u64)
        as u32;
    let mut v19359: u32 = (v19358 as u64
        & 206 as u64 as u64) as u32;
    let mut v19360: u32 = (v19357 as u64).wrapping_sub(v19359 as u64)
        as u32;
    let mut v19361: u8 = v19360 as u8;
    let mut v19362: u8 = (v19361 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v19363: u8 = (v19362 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v19364: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v19365: u8 = v19364 as u8;
    let mut v19366: u8 = (v19365 as u64
        & 31 as u64 as u64) as u8;
    let mut v19367: u8 = (v19363 as u64 >> v19366 as i32)
        as u8;
    let mut v19368: u64 = v19342 << 3 as u64;
    let mut v19369: u64 = v19368.wrapping_add((*s).v84);
    let mut v19370: u64 = profile_read((*s).ctx, v19369, 8 as u64);
    let mut v19371: u8 = ((v19367 as u64) << 1 as u64)
        as u8;
    let mut v19372: u8 = v19353 as u8;
    let mut v19373: u8 = (v19372 as u64
        ^ 78 as u64 as u64) as u8;
    let mut v19374: u8 = (v19371 as u64
        & 20 as u64 as u64) as u8;
    let mut v19375: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v19376: u8 = v19375 as u8;
    let mut v19377: u8 = (v19376 as u64
        & 31 as u64 as u64) as u8;
    let mut v19378: u8 = ((v19373 as u64) << v19377 as i32)
        as u8;
    let mut v19379: u8 = ((v19378 as u64) << 1 as u64)
        as u8;
    let mut v19380: u8 = (v19379 as u64
        & 100 as u64 as u64) as u8;
    let mut v19381: u64 = v19370
        .wrapping_add(18446744072017982266 as u64 as u64);
    let mut v19382: u64 = profile_read((*s).ctx, v19381, 4 as u64);
    let mut v19383: u32 = v19382 as u32;
    let mut v19384: u32 = (v19383 as u64
        ^ 2885863568 as u64 as u64) as u32;
    let mut v19385: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v19386: u32 = v19385 as u32;
    let mut v19387: u32 = (v19384 as u64 & v19386 as u64) as u32;
    let mut v19388: u32 = ((v19387 as u64) << 1 as u64)
        as u32;
    let mut v19389: u32 = (v19388 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v19390: u32 = (v19387 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v19391: u32 = (v19390 as u64).wrapping_sub(v19389 as u64)
        as u32;
    let mut v19392: u8 = (v19367 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v19393: u8 = (v19392 as u64).wrapping_sub(v19374 as u64)
        as u8;
    let mut v19394: u8 = (v19378 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v19395: u8 = (v19394 as u64).wrapping_sub(v19380 as u64)
        as u8;
    let mut v19396: u32 = (v19391 as u64 >> 1 as u64)
        as u32;
    let mut v19397: u8 = (v19395 as u64 ^ v19393 as u64) as u8;
    let mut v19398: u8 = (v19397 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v19399: u8 = (v19398 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v19400: u32 = v19399 as u32;
    let mut v19401: u64 = v19399 as u64;
    let mut v19402: u32 = (v19400 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v19403: u32 = ((v19400 as u64) << 1 as u64)
        as u32;
    let mut v19404: u32 = (v19403 as u64
        & 500 as u64 as u64) as u32;
    let mut v19405: u32 = (v19402 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v19406: u32 = (v19405 as u64).wrapping_add(v19404 as u64)
        as u32;
    let mut v19407: u64 = v19406 as u64;
    let mut v19408: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19409: u32 = (v19396 as u64 ^ v19383 as u64) as u32;
    let mut v19410: u32 = (v19409 as u64
        ^ 2724497144 as u64 as u64) as u32;
    let mut v19411: u64 = v19401 << 2 as u64;
    let mut v19412: u64 = v19411.wrapping_add(v19408);
    profile_write((*s).ctx, v19412, 4 as u64, v19407);
    let mut v19414: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v19415: u32 = v19414 as u32;
    let mut v19416: u32 = (v19410 as u64 & v19415 as u64) as u32;
    let mut v19417: u32 = ((v19416 as u64) << 1 as u64)
        as u32;
    let mut v19418: u32 = (v19417 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v19419: u32 = (v19416 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v19420: u32 = (v19419 as u64).wrapping_sub(v19418 as u64)
        as u32;
    let mut v19421: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v19422: u32 = v19421 as u32;
    let mut v19423: u32 = (v19410 as u64 & v19422 as u64) as u32;
    let mut v19424: u32 = ((v19423 as u64) << 1 as u64)
        as u32;
    let mut v19425: u32 = (v19424 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v19426: u32 = (v19423 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v19427: u32 = (v19426 as u64).wrapping_sub(v19425 as u64)
        as u32;
    let mut v19428: u32 = (v19420 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v19429: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v19430: u32 = v19429 as u32;
    let mut v19431: u32 = (v19430 as u64
        & 31 as u64 as u64) as u32;
    let mut v19432: u32 = ((v19428 as u64) << v19431) as u32;
    let mut v19433: u32 = ((v19432 as u64) << 1 as u64)
        as u32;
    let mut v19434: u32 = (v19433 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v19435: u32 = (v19427 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v19436: u32 = (v19432 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v19437: u32 = (v19436 as u64).wrapping_sub(v19434 as u64)
        as u32;
    let mut v19438: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v19439: u32 = v19438 as u32;
    let mut v19440: u32 = (v19439 as u64
        & 31 as u64 as u64) as u32;
    let mut v19441: u32 = (v19435 as u64 >> v19440) as u32;
    let mut v19442: u32 = ((v19441 as u64) << 1 as u64)
        as u32;
    let mut v19443: u32 = (v19442 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v19444: u32 = (v19441 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v19445: u32 = (v19444 as u64).wrapping_sub(v19443 as u64)
        as u32;
    let mut v19446: u32 = (v19445 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v19447: u32 = (v19437 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v19448: u32 = (v19447 as u64 | v19446 as u64) as u32;
    let mut v19449: u32 = ((v19448 as u64) << 1 as u64)
        as u32;
    let mut v19450: u32 = (v19449 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v19451: u32 = (v19448 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v19452: u32 = (v19451 as u64).wrapping_sub(v19450 as u64)
        as u32;
    let mut v19453: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v19454: u64 = v19453 ^ (*s).v14059;
    let mut v19455: u32 = v19454 as u32;
    let mut v19456: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19457: u64 = v19411.wrapping_add(v19456);
    let mut v19458: u64 = profile_read((*s).ctx, v19457, 1 as u64);
    let mut v19459: u32 = (v19452 as u64 ^ v19455 as u64) as u32;
    let mut v19460: u32 = (v19459 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v19461: u64 = v19460 as u64;
    let mut v19462: u64 = v19458 << 2 as u64;
    let mut v19463: u64 = v19462 & 1020 as u64 as u64;
    let mut v19464: u64 = v19463.wrapping_add(v19456);
    profile_write((*s).ctx, v19464, 4 as u64, v19461);
    let mut v19466: u64 = (*s)
        .v14058
        .wrapping_add(916 as u64 as u64);
    let mut v19467: u64 = profile_read((*s).ctx, v19466, 4 as u64);
    let mut v19468: u64 = v19467 ^ (*s).v14157;
    let mut v19469: u32 = v19468 as u32;
    let mut v19470: u32 = (v19469 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v19471: u64 = v19470 as u64;
    let mut v19472: u64 = v19332
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v19472);
    let mut v19474: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v19475: u32 = (v19338 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v19476: u64 = v19411.wrapping_add(v19474);
    profile_write((*s).ctx, v19476, 4 as u64, v19471);
    let mut v19478: u64 = v19475 as i32 as u64;
    let mut v19479: u64 = v19478 << 2 as u64;
    let mut v19480: u64 = v19479.wrapping_add((*s).v61);
    let mut v19481: u64 = profile_read((*s).ctx, v19480, 4 as u64);
    let mut v19482: u64 = v19481
        & 4294967295 as u64 as u64;
    let mut v19483: u8 = ((v19482 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v19483 != 0 {
        return 56 as u32
    } else {
        (*s).v68 = 179762 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_56(mut s: *mut forward_state) -> u32 {
    let mut v19485: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v19486: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v19487: u32 = v19486 as u32;
    let mut v19488: u32 = (v19487 as u64
        & 36 as u64 as u64) as u32;
    let mut v19489: u32 = ((v19487 as u64) << 1 as u64)
        as u32;
    let mut v19490: u32 = (v19489 as u64
        & 8 as u64 as u64) as u32;
    let mut v19491: u32 = v19485 as u32;
    let mut v19492: u32 = (v19491 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v19493: u32 = (v19488 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v19494: u32 = (v19493 as u64).wrapping_sub(v19490 as u64)
        as u32;
    let mut v19495: u64 = v19492 as i32 as u64;
    let mut v19496: u32 = (v19494 as u64 >> 1 as u64)
        as u32;
    let mut v19497: u32 = (v19496 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v19498: u32 = ((v19497 as u64) << 1 as u64)
        as u32;
    let mut v19499: u32 = (v19498 as u64
        & 96 as u64 as u64) as u32;
    let mut v19500: u32 = (v19497 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v19501: u32 = (v19500 as u64).wrapping_sub(v19499 as u64)
        as u32;
    let mut v19502: u32 = (v19501 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v19503: u32 = ((v19502 as u64) << 1 as u64)
        as u32;
    let mut v19504: u32 = (v19503 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v19505: u32 = (v19502 as u64).wrapping_sub(v19504 as u64)
        as u32;
    let mut v19506: u32 = (v19505 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v19507: u32 = (v19506 as u64
        ^ 428247113 as u64 as u64) as u32;
    let mut v19508: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v19509: u32 = v19508 as u32;
    let mut v19510: u32 = (v19507 as u64 & v19509 as u64) as u32;
    let mut v19511: u32 = ((v19510 as u64) << 1 as u64)
        as u32;
    let mut v19512: u32 = (v19511 as u64
        & 206 as u64 as u64) as u32;
    let mut v19513: u32 = (v19510 as u64).wrapping_sub(v19512 as u64)
        as u32;
    let mut v19514: u8 = v19513 as u8;
    let mut v19515: u8 = (v19514 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v19516: u8 = (v19515 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v19517: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v19518: u8 = v19517 as u8;
    let mut v19519: u8 = (v19518 as u64
        & 31 as u64 as u64) as u8;
    let mut v19520: u8 = (v19516 as u64 >> v19519 as i32)
        as u8;
    let mut v19521: u64 = v19495 << 3 as u64;
    let mut v19522: u64 = v19521.wrapping_add((*s).v84);
    let mut v19523: u64 = profile_read((*s).ctx, v19522, 8 as u64);
    let mut v19524: u8 = ((v19520 as u64) << 1 as u64)
        as u8;
    let mut v19525: u8 = v19506 as u8;
    let mut v19526: u8 = (v19525 as u64
        ^ 73 as u64 as u64) as u8;
    let mut v19527: u8 = (v19524 as u64
        & 20 as u64 as u64) as u8;
    let mut v19528: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v19529: u8 = v19528 as u8;
    let mut v19530: u8 = (v19529 as u64
        & 31 as u64 as u64) as u8;
    let mut v19531: u8 = ((v19526 as u64) << v19530 as i32)
        as u8;
    let mut v19532: u8 = ((v19531 as u64) << 1 as u64)
        as u8;
    let mut v19533: u8 = (v19532 as u64
        & 100 as u64 as u64) as u8;
    let mut v19534: u64 = v19523
        .wrapping_add(18446744072017982262 as u64 as u64);
    let mut v19535: u64 = profile_read((*s).ctx, v19534, 4 as u64);
    let mut v19536: u32 = v19535 as u32;
    let mut v19537: u32 = (v19536 as u64
        ^ 2885863575 as u64 as u64) as u32;
    let mut v19538: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v19539: u32 = v19538 as u32;
    let mut v19540: u32 = (v19537 as u64 & v19539 as u64) as u32;
    let mut v19541: u32 = ((v19540 as u64) << 1 as u64)
        as u32;
    let mut v19542: u32 = (v19541 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v19543: u32 = (v19540 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v19544: u32 = (v19543 as u64).wrapping_sub(v19542 as u64)
        as u32;
    let mut v19545: u8 = (v19520 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v19546: u8 = (v19545 as u64).wrapping_sub(v19527 as u64)
        as u8;
    let mut v19547: u8 = (v19531 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v19548: u8 = (v19547 as u64).wrapping_sub(v19533 as u64)
        as u8;
    let mut v19549: u32 = (v19544 as u64 >> 1 as u64)
        as u32;
    let mut v19550: u8 = (v19548 as u64 ^ v19546 as u64) as u8;
    let mut v19551: u8 = (v19550 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v19552: u8 = (v19551 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v19553: u32 = v19552 as u32;
    let mut v19554: u64 = v19552 as u64;
    let mut v19555: u32 = (v19553 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v19556: u32 = ((v19553 as u64) << 1 as u64)
        as u32;
    let mut v19557: u32 = (v19556 as u64
        & 500 as u64 as u64) as u32;
    let mut v19558: u32 = (v19555 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v19559: u32 = (v19558 as u64).wrapping_add(v19557 as u64)
        as u32;
    let mut v19560: u64 = v19559 as u64;
    let mut v19561: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19562: u32 = (v19549 as u64 ^ v19536 as u64) as u32;
    let mut v19563: u32 = (v19562 as u64
        ^ 2724497151 as u64 as u64) as u32;
    let mut v19564: u64 = v19554 << 2 as u64;
    let mut v19565: u64 = v19564.wrapping_add(v19561);
    profile_write((*s).ctx, v19565, 4 as u64, v19560);
    let mut v19567: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v19568: u32 = v19567 as u32;
    let mut v19569: u32 = (v19563 as u64 & v19568 as u64) as u32;
    let mut v19570: u32 = ((v19569 as u64) << 1 as u64)
        as u32;
    let mut v19571: u32 = (v19570 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v19572: u32 = (v19569 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v19573: u32 = (v19572 as u64).wrapping_sub(v19571 as u64)
        as u32;
    let mut v19574: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v19575: u32 = v19574 as u32;
    let mut v19576: u32 = (v19563 as u64 & v19575 as u64) as u32;
    let mut v19577: u32 = ((v19576 as u64) << 1 as u64)
        as u32;
    let mut v19578: u32 = (v19577 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v19579: u32 = (v19576 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v19580: u32 = (v19579 as u64).wrapping_sub(v19578 as u64)
        as u32;
    let mut v19581: u32 = (v19573 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v19582: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v19583: u32 = v19582 as u32;
    let mut v19584: u32 = (v19583 as u64
        & 31 as u64 as u64) as u32;
    let mut v19585: u32 = ((v19581 as u64) << v19584) as u32;
    let mut v19586: u32 = ((v19585 as u64) << 1 as u64)
        as u32;
    let mut v19587: u32 = (v19586 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v19588: u32 = (v19580 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v19589: u32 = (v19585 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v19590: u32 = (v19589 as u64).wrapping_sub(v19587 as u64)
        as u32;
    let mut v19591: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v19592: u32 = v19591 as u32;
    let mut v19593: u32 = (v19592 as u64
        & 31 as u64 as u64) as u32;
    let mut v19594: u32 = (v19588 as u64 >> v19593) as u32;
    let mut v19595: u32 = ((v19594 as u64) << 1 as u64)
        as u32;
    let mut v19596: u32 = (v19595 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v19597: u32 = (v19594 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v19598: u32 = (v19597 as u64).wrapping_sub(v19596 as u64)
        as u32;
    let mut v19599: u32 = (v19598 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v19600: u32 = (v19590 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v19601: u32 = (v19600 as u64 | v19599 as u64) as u32;
    let mut v19602: u32 = ((v19601 as u64) << 1 as u64)
        as u32;
    let mut v19603: u32 = (v19602 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v19604: u32 = (v19601 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v19605: u32 = (v19604 as u64).wrapping_sub(v19603 as u64)
        as u32;
    let mut v19606: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v19607: u64 = v19606 ^ (*s).v14059;
    let mut v19608: u32 = v19607 as u32;
    let mut v19609: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19610: u64 = v19564.wrapping_add(v19609);
    let mut v19611: u64 = profile_read((*s).ctx, v19610, 1 as u64);
    let mut v19612: u32 = (v19605 as u64 ^ v19608 as u64) as u32;
    let mut v19613: u32 = (v19612 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v19614: u64 = v19613 as u64;
    let mut v19615: u64 = v19611 << 2 as u64;
    let mut v19616: u64 = v19615 & 1020 as u64 as u64;
    let mut v19617: u64 = v19616.wrapping_add(v19609);
    profile_write((*s).ctx, v19617, 4 as u64, v19614);
    let mut v19619: u64 = (*s)
        .v14058
        .wrapping_add(904 as u64 as u64);
    let mut v19620: u64 = profile_read((*s).ctx, v19619, 4 as u64);
    let mut v19621: u64 = v19620 ^ (*s).v14157;
    let mut v19622: u32 = v19621 as u32;
    let mut v19623: u32 = (v19622 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v19624: u64 = v19623 as u64;
    let mut v19625: u64 = v19485
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v19625);
    let mut v19627: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v19628: u32 = (v19491 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v19629: u64 = v19564.wrapping_add(v19627);
    profile_write((*s).ctx, v19629, 4 as u64, v19624);
    let mut v19631: u64 = v19628 as i32 as u64;
    let mut v19632: u64 = v19631 << 2 as u64;
    let mut v19633: u64 = v19632.wrapping_add((*s).v61);
    let mut v19634: u64 = profile_read((*s).ctx, v19633, 4 as u64);
    let mut v19635: u64 = v19634
        & 4294967295 as u64 as u64;
    let mut v19636: u8 = ((v19635 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v19636 != 0 {
        return 57 as u32
    } else {
        (*s).v68 = 179914 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_57(mut s: *mut forward_state) -> u32 {
    let mut v19638: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v19639: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v19640: u32 = v19639 as u32;
    let mut v19641: u32 = (v19640 as u64
        & 37 as u64 as u64) as u32;
    let mut v19642: u32 = ((v19640 as u64) << 1 as u64)
        as u32;
    let mut v19643: u32 = (v19642 as u64
        & 10 as u64 as u64) as u32;
    let mut v19644: u32 = v19638 as u32;
    let mut v19645: u32 = (v19644 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v19646: u32 = (v19641 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v19647: u32 = (v19646 as u64).wrapping_sub(v19643 as u64)
        as u32;
    let mut v19648: u64 = v19645 as i32 as u64;
    let mut v19649: u32 = (v19647 as u64 >> 1 as u64)
        as u32;
    let mut v19650: u32 = (v19649 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v19651: u32 = ((v19650 as u64) << 1 as u64)
        as u32;
    let mut v19652: u32 = (v19651 as u64
        & 96 as u64 as u64) as u32;
    let mut v19653: u32 = (v19650 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v19654: u32 = (v19653 as u64).wrapping_sub(v19652 as u64)
        as u32;
    let mut v19655: u32 = (v19654 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v19656: u32 = ((v19655 as u64) << 1 as u64)
        as u32;
    let mut v19657: u32 = (v19656 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v19658: u32 = (v19655 as u64).wrapping_sub(v19657 as u64)
        as u32;
    let mut v19659: u32 = (v19658 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v19660: u32 = (v19659 as u64
        ^ 428247112 as u64 as u64) as u32;
    let mut v19661: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v19662: u32 = v19661 as u32;
    let mut v19663: u32 = (v19660 as u64 & v19662 as u64) as u32;
    let mut v19664: u32 = ((v19663 as u64) << 1 as u64)
        as u32;
    let mut v19665: u32 = (v19664 as u64
        & 206 as u64 as u64) as u32;
    let mut v19666: u32 = (v19663 as u64).wrapping_sub(v19665 as u64)
        as u32;
    let mut v19667: u8 = v19666 as u8;
    let mut v19668: u8 = (v19667 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v19669: u8 = (v19668 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v19670: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v19671: u8 = v19670 as u8;
    let mut v19672: u8 = (v19671 as u64
        & 31 as u64 as u64) as u8;
    let mut v19673: u8 = (v19669 as u64 >> v19672 as i32)
        as u8;
    let mut v19674: u64 = v19648 << 3 as u64;
    let mut v19675: u64 = v19674.wrapping_add((*s).v84);
    let mut v19676: u64 = profile_read((*s).ctx, v19675, 8 as u64);
    let mut v19677: u8 = ((v19673 as u64) << 1 as u64)
        as u8;
    let mut v19678: u8 = v19659 as u8;
    let mut v19679: u8 = (v19678 as u64
        ^ 72 as u64 as u64) as u8;
    let mut v19680: u8 = (v19677 as u64
        & 20 as u64 as u64) as u8;
    let mut v19681: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v19682: u8 = v19681 as u8;
    let mut v19683: u8 = (v19682 as u64
        & 31 as u64 as u64) as u8;
    let mut v19684: u8 = ((v19679 as u64) << v19683 as i32)
        as u8;
    let mut v19685: u8 = ((v19684 as u64) << 1 as u64)
        as u8;
    let mut v19686: u8 = (v19685 as u64
        & 100 as u64 as u64) as u8;
    let mut v19687: u64 = v19676
        .wrapping_add(18446744072017982258 as u64 as u64);
    let mut v19688: u64 = profile_read((*s).ctx, v19687, 4 as u64);
    let mut v19689: u32 = v19688 as u32;
    let mut v19690: u32 = (v19689 as u64
        ^ 2885863574 as u64 as u64) as u32;
    let mut v19691: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v19692: u32 = v19691 as u32;
    let mut v19693: u32 = (v19690 as u64 & v19692 as u64) as u32;
    let mut v19694: u32 = ((v19693 as u64) << 1 as u64)
        as u32;
    let mut v19695: u32 = (v19694 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v19696: u32 = (v19693 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v19697: u32 = (v19696 as u64).wrapping_sub(v19695 as u64)
        as u32;
    let mut v19698: u8 = (v19673 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v19699: u8 = (v19698 as u64).wrapping_sub(v19680 as u64)
        as u8;
    let mut v19700: u8 = (v19684 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v19701: u8 = (v19700 as u64).wrapping_sub(v19686 as u64)
        as u8;
    let mut v19702: u32 = (v19697 as u64 >> 1 as u64)
        as u32;
    let mut v19703: u8 = (v19701 as u64 ^ v19699 as u64) as u8;
    let mut v19704: u8 = (v19703 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v19705: u8 = (v19704 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v19706: u32 = v19705 as u32;
    let mut v19707: u64 = v19705 as u64;
    let mut v19708: u32 = (v19706 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v19709: u32 = ((v19706 as u64) << 1 as u64)
        as u32;
    let mut v19710: u32 = (v19709 as u64
        & 500 as u64 as u64) as u32;
    let mut v19711: u32 = (v19708 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v19712: u32 = (v19711 as u64).wrapping_add(v19710 as u64)
        as u32;
    let mut v19713: u64 = v19712 as u64;
    let mut v19714: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19715: u32 = (v19702 as u64 ^ v19689 as u64) as u32;
    let mut v19716: u32 = (v19715 as u64
        ^ 2724497150 as u64 as u64) as u32;
    let mut v19717: u64 = v19707 << 2 as u64;
    let mut v19718: u64 = v19717.wrapping_add(v19714);
    profile_write((*s).ctx, v19718, 4 as u64, v19713);
    let mut v19720: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v19721: u32 = v19720 as u32;
    let mut v19722: u32 = (v19716 as u64 & v19721 as u64) as u32;
    let mut v19723: u32 = ((v19722 as u64) << 1 as u64)
        as u32;
    let mut v19724: u32 = (v19723 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v19725: u32 = (v19722 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v19726: u32 = (v19725 as u64).wrapping_sub(v19724 as u64)
        as u32;
    let mut v19727: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v19728: u32 = v19727 as u32;
    let mut v19729: u32 = (v19716 as u64 & v19728 as u64) as u32;
    let mut v19730: u32 = ((v19729 as u64) << 1 as u64)
        as u32;
    let mut v19731: u32 = (v19730 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v19732: u32 = (v19729 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v19733: u32 = (v19732 as u64).wrapping_sub(v19731 as u64)
        as u32;
    let mut v19734: u32 = (v19726 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v19735: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v19736: u32 = v19735 as u32;
    let mut v19737: u32 = (v19736 as u64
        & 31 as u64 as u64) as u32;
    let mut v19738: u32 = ((v19734 as u64) << v19737) as u32;
    let mut v19739: u32 = ((v19738 as u64) << 1 as u64)
        as u32;
    let mut v19740: u32 = (v19739 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v19741: u32 = (v19733 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v19742: u32 = (v19738 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v19743: u32 = (v19742 as u64).wrapping_sub(v19740 as u64)
        as u32;
    let mut v19744: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v19745: u32 = v19744 as u32;
    let mut v19746: u32 = (v19745 as u64
        & 31 as u64 as u64) as u32;
    let mut v19747: u32 = (v19741 as u64 >> v19746) as u32;
    let mut v19748: u32 = ((v19747 as u64) << 1 as u64)
        as u32;
    let mut v19749: u32 = (v19748 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v19750: u32 = (v19747 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v19751: u32 = (v19750 as u64).wrapping_sub(v19749 as u64)
        as u32;
    let mut v19752: u32 = (v19751 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v19753: u32 = (v19743 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v19754: u32 = (v19753 as u64 | v19752 as u64) as u32;
    let mut v19755: u32 = ((v19754 as u64) << 1 as u64)
        as u32;
    let mut v19756: u32 = (v19755 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v19757: u32 = (v19754 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v19758: u32 = (v19757 as u64).wrapping_sub(v19756 as u64)
        as u32;
    let mut v19759: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v19760: u64 = v19759 ^ (*s).v14059;
    let mut v19761: u32 = v19760 as u32;
    let mut v19762: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19763: u64 = v19717.wrapping_add(v19762);
    let mut v19764: u64 = profile_read((*s).ctx, v19763, 1 as u64);
    let mut v19765: u32 = (v19758 as u64 ^ v19761 as u64) as u32;
    let mut v19766: u32 = (v19765 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v19767: u64 = v19766 as u64;
    let mut v19768: u64 = v19764 << 2 as u64;
    let mut v19769: u64 = v19768 & 1020 as u64 as u64;
    let mut v19770: u64 = v19769.wrapping_add(v19762);
    profile_write((*s).ctx, v19770, 4 as u64, v19767);
    let mut v19772: u64 = (*s)
        .v14058
        .wrapping_add(908 as u64 as u64);
    let mut v19773: u64 = profile_read((*s).ctx, v19772, 4 as u64);
    let mut v19774: u64 = v19773 ^ (*s).v14157;
    let mut v19775: u32 = v19774 as u32;
    let mut v19776: u32 = (v19775 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v19777: u64 = v19776 as u64;
    let mut v19778: u64 = v19638
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v19778);
    let mut v19780: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v19781: u32 = (v19644 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v19782: u64 = v19717.wrapping_add(v19780);
    profile_write((*s).ctx, v19782, 4 as u64, v19777);
    let mut v19784: u64 = v19781 as i32 as u64;
    let mut v19785: u64 = v19784 << 2 as u64;
    let mut v19786: u64 = v19785.wrapping_add((*s).v61);
    let mut v19787: u64 = profile_read((*s).ctx, v19786, 4 as u64);
    let mut v19788: u64 = v19787
        & 4294967295 as u64 as u64;
    let mut v19789: u8 = ((v19788 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v19789 != 0 {
        return 58 as u32
    } else {
        (*s).v68 = 180066 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_58(mut s: *mut forward_state) -> u32 {
    let mut v19791: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v19792: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v19793: u32 = v19792 as u32;
    let mut v19794: u32 = (v19793 as u64
        & 38 as u64 as u64) as u32;
    let mut v19795: u32 = ((v19793 as u64) << 1 as u64)
        as u32;
    let mut v19796: u32 = (v19795 as u64
        & 8 as u64 as u64) as u32;
    let mut v19797: u32 = v19791 as u32;
    let mut v19798: u32 = (v19797 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v19799: u32 = (v19794 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v19800: u32 = (v19799 as u64).wrapping_sub(v19796 as u64)
        as u32;
    let mut v19801: u64 = v19798 as i32 as u64;
    let mut v19802: u32 = (v19800 as u64 >> 1 as u64)
        as u32;
    let mut v19803: u32 = (v19802 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v19804: u32 = ((v19803 as u64) << 1 as u64)
        as u32;
    let mut v19805: u32 = (v19804 as u64
        & 96 as u64 as u64) as u32;
    let mut v19806: u32 = (v19803 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v19807: u32 = (v19806 as u64).wrapping_sub(v19805 as u64)
        as u32;
    let mut v19808: u32 = (v19807 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v19809: u32 = ((v19808 as u64) << 1 as u64)
        as u32;
    let mut v19810: u32 = (v19809 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v19811: u32 = (v19808 as u64).wrapping_sub(v19810 as u64)
        as u32;
    let mut v19812: u32 = (v19811 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v19813: u32 = (v19812 as u64
        ^ 428247115 as u64 as u64) as u32;
    let mut v19814: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v19815: u32 = v19814 as u32;
    let mut v19816: u32 = (v19813 as u64 & v19815 as u64) as u32;
    let mut v19817: u32 = ((v19816 as u64) << 1 as u64)
        as u32;
    let mut v19818: u32 = (v19817 as u64
        & 206 as u64 as u64) as u32;
    let mut v19819: u32 = (v19816 as u64).wrapping_sub(v19818 as u64)
        as u32;
    let mut v19820: u8 = v19819 as u8;
    let mut v19821: u8 = (v19820 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v19822: u8 = (v19821 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v19823: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v19824: u8 = v19823 as u8;
    let mut v19825: u8 = (v19824 as u64
        & 31 as u64 as u64) as u8;
    let mut v19826: u8 = (v19822 as u64 >> v19825 as i32)
        as u8;
    let mut v19827: u64 = v19801 << 3 as u64;
    let mut v19828: u64 = v19827.wrapping_add((*s).v84);
    let mut v19829: u64 = profile_read((*s).ctx, v19828, 8 as u64);
    let mut v19830: u8 = ((v19826 as u64) << 1 as u64)
        as u8;
    let mut v19831: u8 = v19812 as u8;
    let mut v19832: u8 = (v19831 as u64
        ^ 75 as u64 as u64) as u8;
    let mut v19833: u8 = (v19830 as u64
        & 20 as u64 as u64) as u8;
    let mut v19834: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v19835: u8 = v19834 as u8;
    let mut v19836: u8 = (v19835 as u64
        & 31 as u64 as u64) as u8;
    let mut v19837: u8 = ((v19832 as u64) << v19836 as i32)
        as u8;
    let mut v19838: u8 = ((v19837 as u64) << 1 as u64)
        as u8;
    let mut v19839: u8 = (v19838 as u64
        & 100 as u64 as u64) as u8;
    let mut v19840: u64 = v19829
        .wrapping_add(18446744072017982254 as u64 as u64);
    let mut v19841: u64 = profile_read((*s).ctx, v19840, 4 as u64);
    let mut v19842: u32 = v19841 as u32;
    let mut v19843: u32 = (v19842 as u64
        ^ 2885863573 as u64 as u64) as u32;
    let mut v19844: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v19845: u32 = v19844 as u32;
    let mut v19846: u32 = (v19843 as u64 & v19845 as u64) as u32;
    let mut v19847: u32 = ((v19846 as u64) << 1 as u64)
        as u32;
    let mut v19848: u32 = (v19847 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v19849: u32 = (v19846 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v19850: u32 = (v19849 as u64).wrapping_sub(v19848 as u64)
        as u32;
    let mut v19851: u8 = (v19826 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v19852: u8 = (v19851 as u64).wrapping_sub(v19833 as u64)
        as u8;
    let mut v19853: u8 = (v19837 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v19854: u8 = (v19853 as u64).wrapping_sub(v19839 as u64)
        as u8;
    let mut v19855: u32 = (v19850 as u64 >> 1 as u64)
        as u32;
    let mut v19856: u8 = (v19854 as u64 ^ v19852 as u64) as u8;
    let mut v19857: u8 = (v19856 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v19858: u8 = (v19857 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v19859: u32 = v19858 as u32;
    let mut v19860: u64 = v19858 as u64;
    let mut v19861: u32 = (v19859 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v19862: u32 = ((v19859 as u64) << 1 as u64)
        as u32;
    let mut v19863: u32 = (v19862 as u64
        & 500 as u64 as u64) as u32;
    let mut v19864: u32 = (v19861 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v19865: u32 = (v19864 as u64).wrapping_add(v19863 as u64)
        as u32;
    let mut v19866: u64 = v19865 as u64;
    let mut v19867: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19868: u32 = (v19855 as u64 ^ v19842 as u64) as u32;
    let mut v19869: u32 = (v19868 as u64
        ^ 2724497149 as u64 as u64) as u32;
    let mut v19870: u64 = v19860 << 2 as u64;
    let mut v19871: u64 = v19870.wrapping_add(v19867);
    profile_write((*s).ctx, v19871, 4 as u64, v19866);
    let mut v19873: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v19874: u32 = v19873 as u32;
    let mut v19875: u32 = (v19869 as u64 & v19874 as u64) as u32;
    let mut v19876: u32 = ((v19875 as u64) << 1 as u64)
        as u32;
    let mut v19877: u32 = (v19876 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v19878: u32 = (v19875 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v19879: u32 = (v19878 as u64).wrapping_sub(v19877 as u64)
        as u32;
    let mut v19880: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v19881: u32 = v19880 as u32;
    let mut v19882: u32 = (v19869 as u64 & v19881 as u64) as u32;
    let mut v19883: u32 = ((v19882 as u64) << 1 as u64)
        as u32;
    let mut v19884: u32 = (v19883 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v19885: u32 = (v19882 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v19886: u32 = (v19885 as u64).wrapping_sub(v19884 as u64)
        as u32;
    let mut v19887: u32 = (v19879 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v19888: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v19889: u32 = v19888 as u32;
    let mut v19890: u32 = (v19889 as u64
        & 31 as u64 as u64) as u32;
    let mut v19891: u32 = ((v19887 as u64) << v19890) as u32;
    let mut v19892: u32 = ((v19891 as u64) << 1 as u64)
        as u32;
    let mut v19893: u32 = (v19892 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v19894: u32 = (v19886 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v19895: u32 = (v19891 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v19896: u32 = (v19895 as u64).wrapping_sub(v19893 as u64)
        as u32;
    let mut v19897: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v19898: u32 = v19897 as u32;
    let mut v19899: u32 = (v19898 as u64
        & 31 as u64 as u64) as u32;
    let mut v19900: u32 = (v19894 as u64 >> v19899) as u32;
    let mut v19901: u32 = ((v19900 as u64) << 1 as u64)
        as u32;
    let mut v19902: u32 = (v19901 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v19903: u32 = (v19900 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v19904: u32 = (v19903 as u64).wrapping_sub(v19902 as u64)
        as u32;
    let mut v19905: u32 = (v19904 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v19906: u32 = (v19896 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v19907: u32 = (v19906 as u64 | v19905 as u64) as u32;
    let mut v19908: u32 = ((v19907 as u64) << 1 as u64)
        as u32;
    let mut v19909: u32 = (v19908 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v19910: u32 = (v19907 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v19911: u32 = (v19910 as u64).wrapping_sub(v19909 as u64)
        as u32;
    let mut v19912: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v19913: u64 = v19912 ^ (*s).v14059;
    let mut v19914: u32 = v19913 as u32;
    let mut v19915: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v19916: u64 = v19870.wrapping_add(v19915);
    let mut v19917: u64 = profile_read((*s).ctx, v19916, 1 as u64);
    let mut v19918: u32 = (v19911 as u64 ^ v19914 as u64) as u32;
    let mut v19919: u32 = (v19918 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v19920: u64 = v19919 as u64;
    let mut v19921: u64 = v19917 << 2 as u64;
    let mut v19922: u64 = v19921 & 1020 as u64 as u64;
    let mut v19923: u64 = v19922.wrapping_add(v19915);
    profile_write((*s).ctx, v19923, 4 as u64, v19920);
    let mut v19925: u64 = (*s)
        .v14058
        .wrapping_add(896 as u64 as u64);
    let mut v19926: u64 = profile_read((*s).ctx, v19925, 4 as u64);
    let mut v19927: u64 = v19926 ^ (*s).v14157;
    let mut v19928: u32 = v19927 as u32;
    let mut v19929: u32 = (v19928 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v19930: u64 = v19929 as u64;
    let mut v19931: u64 = v19791
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v19931);
    let mut v19933: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v19934: u32 = (v19797 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v19935: u64 = v19870.wrapping_add(v19933);
    profile_write((*s).ctx, v19935, 4 as u64, v19930);
    let mut v19937: u64 = v19934 as i32 as u64;
    let mut v19938: u64 = v19937 << 2 as u64;
    let mut v19939: u64 = v19938.wrapping_add((*s).v61);
    let mut v19940: u64 = profile_read((*s).ctx, v19939, 4 as u64);
    let mut v19941: u64 = v19940
        & 4294967295 as u64 as u64;
    let mut v19942: u8 = ((v19941 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v19942 != 0 {
        return 59 as u32
    } else {
        (*s).v68 = 180218 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_59(mut s: *mut forward_state) -> u32 {
    let mut v19944: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v19945: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v19946: u32 = v19945 as u32;
    let mut v19947: u32 = (v19946 as u64
        & 39 as u64 as u64) as u32;
    let mut v19948: u32 = ((v19946 as u64) << 1 as u64)
        as u32;
    let mut v19949: u32 = (v19948 as u64
        & 10 as u64 as u64) as u32;
    let mut v19950: u32 = v19944 as u32;
    let mut v19951: u32 = (v19950 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v19952: u32 = (v19947 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v19953: u32 = (v19952 as u64).wrapping_sub(v19949 as u64)
        as u32;
    let mut v19954: u64 = v19951 as i32 as u64;
    let mut v19955: u32 = (v19953 as u64 >> 1 as u64)
        as u32;
    let mut v19956: u32 = (v19955 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v19957: u32 = ((v19956 as u64) << 1 as u64)
        as u32;
    let mut v19958: u32 = (v19957 as u64
        & 96 as u64 as u64) as u32;
    let mut v19959: u32 = (v19956 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v19960: u32 = (v19959 as u64).wrapping_sub(v19958 as u64)
        as u32;
    let mut v19961: u32 = (v19960 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v19962: u32 = ((v19961 as u64) << 1 as u64)
        as u32;
    let mut v19963: u32 = (v19962 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v19964: u32 = (v19961 as u64).wrapping_sub(v19963 as u64)
        as u32;
    let mut v19965: u32 = (v19964 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v19966: u32 = (v19965 as u64
        ^ 428247114 as u64 as u64) as u32;
    let mut v19967: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v19968: u32 = v19967 as u32;
    let mut v19969: u32 = (v19966 as u64 & v19968 as u64) as u32;
    let mut v19970: u32 = ((v19969 as u64) << 1 as u64)
        as u32;
    let mut v19971: u32 = (v19970 as u64
        & 206 as u64 as u64) as u32;
    let mut v19972: u32 = (v19969 as u64).wrapping_sub(v19971 as u64)
        as u32;
    let mut v19973: u8 = v19972 as u8;
    let mut v19974: u8 = (v19973 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v19975: u8 = (v19974 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v19976: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v19977: u8 = v19976 as u8;
    let mut v19978: u8 = (v19977 as u64
        & 31 as u64 as u64) as u8;
    let mut v19979: u8 = (v19975 as u64 >> v19978 as i32)
        as u8;
    let mut v19980: u64 = v19954 << 3 as u64;
    let mut v19981: u64 = v19980.wrapping_add((*s).v84);
    let mut v19982: u64 = profile_read((*s).ctx, v19981, 8 as u64);
    let mut v19983: u8 = ((v19979 as u64) << 1 as u64)
        as u8;
    let mut v19984: u8 = v19965 as u8;
    let mut v19985: u8 = (v19984 as u64
        ^ 74 as u64 as u64) as u8;
    let mut v19986: u8 = (v19983 as u64
        & 20 as u64 as u64) as u8;
    let mut v19987: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v19988: u8 = v19987 as u8;
    let mut v19989: u8 = (v19988 as u64
        & 31 as u64 as u64) as u8;
    let mut v19990: u8 = ((v19985 as u64) << v19989 as i32)
        as u8;
    let mut v19991: u8 = ((v19990 as u64) << 1 as u64)
        as u8;
    let mut v19992: u8 = (v19991 as u64
        & 100 as u64 as u64) as u8;
    let mut v19993: u64 = v19982
        .wrapping_add(18446744072017982250 as u64 as u64);
    let mut v19994: u64 = profile_read((*s).ctx, v19993, 4 as u64);
    let mut v19995: u32 = v19994 as u32;
    let mut v19996: u32 = (v19995 as u64
        ^ 2885863572 as u64 as u64) as u32;
    let mut v19997: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v19998: u32 = v19997 as u32;
    let mut v19999: u32 = (v19996 as u64 & v19998 as u64) as u32;
    let mut v20000: u32 = ((v19999 as u64) << 1 as u64)
        as u32;
    let mut v20001: u32 = (v20000 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v20002: u32 = (v19999 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v20003: u32 = (v20002 as u64).wrapping_sub(v20001 as u64)
        as u32;
    let mut v20004: u8 = (v19979 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v20005: u8 = (v20004 as u64).wrapping_sub(v19986 as u64)
        as u8;
    let mut v20006: u8 = (v19990 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v20007: u8 = (v20006 as u64).wrapping_sub(v19992 as u64)
        as u8;
    let mut v20008: u32 = (v20003 as u64 >> 1 as u64)
        as u32;
    let mut v20009: u8 = (v20007 as u64 ^ v20005 as u64) as u8;
    let mut v20010: u8 = (v20009 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v20011: u8 = (v20010 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v20012: u32 = v20011 as u32;
    let mut v20013: u64 = v20011 as u64;
    let mut v20014: u32 = (v20012 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v20015: u32 = ((v20012 as u64) << 1 as u64)
        as u32;
    let mut v20016: u32 = (v20015 as u64
        & 500 as u64 as u64) as u32;
    let mut v20017: u32 = (v20014 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v20018: u32 = (v20017 as u64).wrapping_add(v20016 as u64)
        as u32;
    let mut v20019: u64 = v20018 as u64;
    let mut v20020: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20021: u32 = (v20008 as u64 ^ v19995 as u64) as u32;
    let mut v20022: u32 = (v20021 as u64
        ^ 2724497148 as u64 as u64) as u32;
    let mut v20023: u64 = v20013 << 2 as u64;
    let mut v20024: u64 = v20023.wrapping_add(v20020);
    profile_write((*s).ctx, v20024, 4 as u64, v20019);
    let mut v20026: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v20027: u32 = v20026 as u32;
    let mut v20028: u32 = (v20022 as u64 & v20027 as u64) as u32;
    let mut v20029: u32 = ((v20028 as u64) << 1 as u64)
        as u32;
    let mut v20030: u32 = (v20029 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v20031: u32 = (v20028 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v20032: u32 = (v20031 as u64).wrapping_sub(v20030 as u64)
        as u32;
    let mut v20033: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v20034: u32 = v20033 as u32;
    let mut v20035: u32 = (v20022 as u64 & v20034 as u64) as u32;
    let mut v20036: u32 = ((v20035 as u64) << 1 as u64)
        as u32;
    let mut v20037: u32 = (v20036 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v20038: u32 = (v20035 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v20039: u32 = (v20038 as u64).wrapping_sub(v20037 as u64)
        as u32;
    let mut v20040: u32 = (v20032 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v20041: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v20042: u32 = v20041 as u32;
    let mut v20043: u32 = (v20042 as u64
        & 31 as u64 as u64) as u32;
    let mut v20044: u32 = ((v20040 as u64) << v20043) as u32;
    let mut v20045: u32 = ((v20044 as u64) << 1 as u64)
        as u32;
    let mut v20046: u32 = (v20045 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v20047: u32 = (v20039 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v20048: u32 = (v20044 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v20049: u32 = (v20048 as u64).wrapping_sub(v20046 as u64)
        as u32;
    let mut v20050: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v20051: u32 = v20050 as u32;
    let mut v20052: u32 = (v20051 as u64
        & 31 as u64 as u64) as u32;
    let mut v20053: u32 = (v20047 as u64 >> v20052) as u32;
    let mut v20054: u32 = ((v20053 as u64) << 1 as u64)
        as u32;
    let mut v20055: u32 = (v20054 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v20056: u32 = (v20053 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v20057: u32 = (v20056 as u64).wrapping_sub(v20055 as u64)
        as u32;
    let mut v20058: u32 = (v20057 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v20059: u32 = (v20049 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v20060: u32 = (v20059 as u64 | v20058 as u64) as u32;
    let mut v20061: u32 = ((v20060 as u64) << 1 as u64)
        as u32;
    let mut v20062: u32 = (v20061 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v20063: u32 = (v20060 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v20064: u32 = (v20063 as u64).wrapping_sub(v20062 as u64)
        as u32;
    let mut v20065: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v20066: u64 = v20065 ^ (*s).v14059;
    let mut v20067: u32 = v20066 as u32;
    let mut v20068: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20069: u64 = v20023.wrapping_add(v20068);
    let mut v20070: u64 = profile_read((*s).ctx, v20069, 1 as u64);
    let mut v20071: u32 = (v20064 as u64 ^ v20067 as u64) as u32;
    let mut v20072: u32 = (v20071 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v20073: u64 = v20072 as u64;
    let mut v20074: u64 = v20070 << 2 as u64;
    let mut v20075: u64 = v20074 & 1020 as u64 as u64;
    let mut v20076: u64 = v20075.wrapping_add(v20068);
    profile_write((*s).ctx, v20076, 4 as u64, v20073);
    let mut v20078: u64 = (*s)
        .v14058
        .wrapping_add(900 as u64 as u64);
    let mut v20079: u64 = profile_read((*s).ctx, v20078, 4 as u64);
    let mut v20080: u64 = v20079 ^ (*s).v14157;
    let mut v20081: u32 = v20080 as u32;
    let mut v20082: u32 = (v20081 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v20083: u64 = v20082 as u64;
    let mut v20084: u64 = v19944
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v20084);
    let mut v20086: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v20087: u32 = (v19950 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v20088: u64 = v20023.wrapping_add(v20086);
    profile_write((*s).ctx, v20088, 4 as u64, v20083);
    let mut v20090: u64 = v20087 as i32 as u64;
    let mut v20091: u64 = v20090 << 2 as u64;
    let mut v20092: u64 = v20091.wrapping_add((*s).v61);
    let mut v20093: u64 = profile_read((*s).ctx, v20092, 4 as u64);
    let mut v20094: u64 = v20093
        & 4294967295 as u64 as u64;
    let mut v20095: u8 = ((v20094 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v20095 != 0 {
        return 60 as u32
    } else {
        (*s).v68 = 180370 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_60(mut s: *mut forward_state) -> u32 {
    let mut v20097: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v20098: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v20099: u32 = v20098 as u32;
    let mut v20100: u32 = (v20099 as u64
        & 40 as u64 as u64) as u32;
    let mut v20101: u32 = ((v20099 as u64) << 1 as u64)
        as u32;
    let mut v20102: u32 = (v20101 as u64
        & 16 as u64 as u64) as u32;
    let mut v20103: u32 = v20097 as u32;
    let mut v20104: u32 = (v20103 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v20105: u32 = (v20100 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v20106: u32 = (v20105 as u64).wrapping_sub(v20102 as u64)
        as u32;
    let mut v20107: u64 = v20104 as i32 as u64;
    let mut v20108: u32 = (v20106 as u64 >> 1 as u64)
        as u32;
    let mut v20109: u32 = (v20108 as u64
        & 126 as u64 as u64) as u32;
    let mut v20110: u32 = (v20109 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v20111: u32 = ((v20110 as u64) << 1 as u64)
        as u32;
    let mut v20112: u32 = (v20111 as u64
        & 96 as u64 as u64) as u32;
    let mut v20113: u32 = (v20110 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v20114: u32 = (v20113 as u64).wrapping_sub(v20112 as u64)
        as u32;
    let mut v20115: u32 = (v20114 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v20116: u32 = ((v20115 as u64) << 1 as u64)
        as u32;
    let mut v20117: u32 = (v20116 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v20118: u32 = (v20115 as u64).wrapping_sub(v20117 as u64)
        as u32;
    let mut v20119: u32 = (v20118 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v20120: u32 = (v20119 as u64
        ^ 428247109 as u64 as u64) as u32;
    let mut v20121: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v20122: u32 = v20121 as u32;
    let mut v20123: u32 = (v20120 as u64 & v20122 as u64) as u32;
    let mut v20124: u32 = ((v20123 as u64) << 1 as u64)
        as u32;
    let mut v20125: u32 = (v20124 as u64
        & 206 as u64 as u64) as u32;
    let mut v20126: u32 = (v20123 as u64).wrapping_sub(v20125 as u64)
        as u32;
    let mut v20127: u8 = v20126 as u8;
    let mut v20128: u8 = (v20127 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v20129: u8 = (v20128 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v20130: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v20131: u8 = v20130 as u8;
    let mut v20132: u8 = (v20131 as u64
        & 31 as u64 as u64) as u8;
    let mut v20133: u8 = (v20129 as u64 >> v20132 as i32)
        as u8;
    let mut v20134: u64 = v20107 << 3 as u64;
    let mut v20135: u64 = v20134.wrapping_add((*s).v84);
    let mut v20136: u64 = profile_read((*s).ctx, v20135, 8 as u64);
    let mut v20137: u8 = ((v20133 as u64) << 1 as u64)
        as u8;
    let mut v20138: u8 = v20119 as u8;
    let mut v20139: u8 = (v20138 as u64
        ^ 69 as u64 as u64) as u8;
    let mut v20140: u8 = (v20137 as u64
        & 20 as u64 as u64) as u8;
    let mut v20141: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v20142: u8 = v20141 as u8;
    let mut v20143: u8 = (v20142 as u64
        & 31 as u64 as u64) as u8;
    let mut v20144: u8 = ((v20139 as u64) << v20143 as i32)
        as u8;
    let mut v20145: u8 = ((v20144 as u64) << 1 as u64)
        as u8;
    let mut v20146: u8 = (v20145 as u64
        & 100 as u64 as u64) as u8;
    let mut v20147: u64 = v20136
        .wrapping_add(18446744072017982246 as u64 as u64);
    let mut v20148: u64 = profile_read((*s).ctx, v20147, 4 as u64);
    let mut v20149: u32 = v20148 as u32;
    let mut v20150: u32 = (v20149 as u64
        ^ 2885863579 as u64 as u64) as u32;
    let mut v20151: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v20152: u32 = v20151 as u32;
    let mut v20153: u32 = (v20150 as u64 & v20152 as u64) as u32;
    let mut v20154: u32 = ((v20153 as u64) << 1 as u64)
        as u32;
    let mut v20155: u32 = (v20154 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v20156: u32 = (v20153 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v20157: u32 = (v20156 as u64).wrapping_sub(v20155 as u64)
        as u32;
    let mut v20158: u8 = (v20133 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v20159: u8 = (v20158 as u64).wrapping_sub(v20140 as u64)
        as u8;
    let mut v20160: u8 = (v20144 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v20161: u8 = (v20160 as u64).wrapping_sub(v20146 as u64)
        as u8;
    let mut v20162: u32 = (v20157 as u64 >> 1 as u64)
        as u32;
    let mut v20163: u8 = (v20161 as u64 ^ v20159 as u64) as u8;
    let mut v20164: u8 = (v20163 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v20165: u8 = (v20164 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v20166: u32 = v20165 as u32;
    let mut v20167: u64 = v20165 as u64;
    let mut v20168: u32 = (v20166 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v20169: u32 = ((v20166 as u64) << 1 as u64)
        as u32;
    let mut v20170: u32 = (v20169 as u64
        & 500 as u64 as u64) as u32;
    let mut v20171: u32 = (v20168 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v20172: u32 = (v20171 as u64).wrapping_add(v20170 as u64)
        as u32;
    let mut v20173: u64 = v20172 as u64;
    let mut v20174: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20175: u32 = (v20162 as u64 ^ v20149 as u64) as u32;
    let mut v20176: u32 = (v20175 as u64
        ^ 2724497139 as u64 as u64) as u32;
    let mut v20177: u64 = v20167 << 2 as u64;
    let mut v20178: u64 = v20177.wrapping_add(v20174);
    profile_write((*s).ctx, v20178, 4 as u64, v20173);
    let mut v20180: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v20181: u32 = v20180 as u32;
    let mut v20182: u32 = (v20176 as u64 & v20181 as u64) as u32;
    let mut v20183: u32 = ((v20182 as u64) << 1 as u64)
        as u32;
    let mut v20184: u32 = (v20183 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v20185: u32 = (v20182 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v20186: u32 = (v20185 as u64).wrapping_sub(v20184 as u64)
        as u32;
    let mut v20187: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v20188: u32 = v20187 as u32;
    let mut v20189: u32 = (v20176 as u64 & v20188 as u64) as u32;
    let mut v20190: u32 = ((v20189 as u64) << 1 as u64)
        as u32;
    let mut v20191: u32 = (v20190 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v20192: u32 = (v20189 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v20193: u32 = (v20192 as u64).wrapping_sub(v20191 as u64)
        as u32;
    let mut v20194: u32 = (v20186 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v20195: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v20196: u32 = v20195 as u32;
    let mut v20197: u32 = (v20196 as u64
        & 31 as u64 as u64) as u32;
    let mut v20198: u32 = ((v20194 as u64) << v20197) as u32;
    let mut v20199: u32 = ((v20198 as u64) << 1 as u64)
        as u32;
    let mut v20200: u32 = (v20199 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v20201: u32 = (v20193 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v20202: u32 = (v20198 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v20203: u32 = (v20202 as u64).wrapping_sub(v20200 as u64)
        as u32;
    let mut v20204: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v20205: u32 = v20204 as u32;
    let mut v20206: u32 = (v20205 as u64
        & 31 as u64 as u64) as u32;
    let mut v20207: u32 = (v20201 as u64 >> v20206) as u32;
    let mut v20208: u32 = ((v20207 as u64) << 1 as u64)
        as u32;
    let mut v20209: u32 = (v20208 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v20210: u32 = (v20207 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v20211: u32 = (v20210 as u64).wrapping_sub(v20209 as u64)
        as u32;
    let mut v20212: u32 = (v20211 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v20213: u32 = (v20203 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v20214: u32 = (v20213 as u64 | v20212 as u64) as u32;
    let mut v20215: u32 = ((v20214 as u64) << 1 as u64)
        as u32;
    let mut v20216: u32 = (v20215 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v20217: u32 = (v20214 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v20218: u32 = (v20217 as u64).wrapping_sub(v20216 as u64)
        as u32;
    let mut v20219: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v20220: u64 = v20219 ^ (*s).v14059;
    let mut v20221: u32 = v20220 as u32;
    let mut v20222: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20223: u64 = v20177.wrapping_add(v20222);
    let mut v20224: u64 = profile_read((*s).ctx, v20223, 1 as u64);
    let mut v20225: u32 = (v20218 as u64 ^ v20221 as u64) as u32;
    let mut v20226: u32 = (v20225 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v20227: u64 = v20226 as u64;
    let mut v20228: u64 = v20224 << 2 as u64;
    let mut v20229: u64 = v20228 & 1020 as u64 as u64;
    let mut v20230: u64 = v20229.wrapping_add(v20222);
    profile_write((*s).ctx, v20230, 4 as u64, v20227);
    let mut v20232: u64 = (*s)
        .v14058
        .wrapping_add(952 as u64 as u64);
    let mut v20233: u64 = profile_read((*s).ctx, v20232, 4 as u64);
    let mut v20234: u64 = v20233 ^ (*s).v14157;
    let mut v20235: u32 = v20234 as u32;
    let mut v20236: u32 = (v20235 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v20237: u64 = v20236 as u64;
    let mut v20238: u64 = v20097
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v20238);
    let mut v20240: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v20241: u32 = (v20103 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v20242: u64 = v20177.wrapping_add(v20240);
    profile_write((*s).ctx, v20242, 4 as u64, v20237);
    let mut v20244: u64 = v20241 as i32 as u64;
    let mut v20245: u64 = v20244 << 2 as u64;
    let mut v20246: u64 = v20245.wrapping_add((*s).v61);
    let mut v20247: u64 = profile_read((*s).ctx, v20246, 4 as u64);
    let mut v20248: u64 = v20247
        & 4294967295 as u64 as u64;
    let mut v20249: u8 = ((v20248 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v20249 != 0 {
        return 61 as u32
    } else {
        (*s).v68 = 180522 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_61(mut s: *mut forward_state) -> u32 {
    let mut v20251: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v20252: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v20253: u32 = v20252 as u32;
    let mut v20254: u32 = (v20253 as u64
        & 41 as u64 as u64) as u32;
    let mut v20255: u32 = ((v20253 as u64) << 1 as u64)
        as u32;
    let mut v20256: u32 = (v20255 as u64
        & 18 as u64 as u64) as u32;
    let mut v20257: u32 = v20251 as u32;
    let mut v20258: u32 = (v20257 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v20259: u32 = (v20254 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v20260: u32 = (v20259 as u64).wrapping_sub(v20256 as u64)
        as u32;
    let mut v20261: u64 = v20258 as i32 as u64;
    let mut v20262: u32 = (v20260 as u64 >> 1 as u64)
        as u32;
    let mut v20263: u32 = (v20262 as u64
        & 127 as u64 as u64) as u32;
    let mut v20264: u32 = (v20263 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v20265: u32 = ((v20264 as u64) << 1 as u64)
        as u32;
    let mut v20266: u32 = (v20265 as u64
        & 96 as u64 as u64) as u32;
    let mut v20267: u32 = (v20264 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v20268: u32 = (v20267 as u64).wrapping_sub(v20266 as u64)
        as u32;
    let mut v20269: u32 = (v20268 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v20270: u32 = ((v20269 as u64) << 1 as u64)
        as u32;
    let mut v20271: u32 = (v20270 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v20272: u32 = (v20269 as u64).wrapping_sub(v20271 as u64)
        as u32;
    let mut v20273: u32 = (v20272 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v20274: u32 = (v20273 as u64
        ^ 428247108 as u64 as u64) as u32;
    let mut v20275: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v20276: u32 = v20275 as u32;
    let mut v20277: u32 = (v20274 as u64 & v20276 as u64) as u32;
    let mut v20278: u32 = ((v20277 as u64) << 1 as u64)
        as u32;
    let mut v20279: u32 = (v20278 as u64
        & 206 as u64 as u64) as u32;
    let mut v20280: u32 = (v20277 as u64).wrapping_sub(v20279 as u64)
        as u32;
    let mut v20281: u8 = v20280 as u8;
    let mut v20282: u8 = (v20281 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v20283: u8 = (v20282 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v20284: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v20285: u8 = v20284 as u8;
    let mut v20286: u8 = (v20285 as u64
        & 31 as u64 as u64) as u8;
    let mut v20287: u8 = (v20283 as u64 >> v20286 as i32)
        as u8;
    let mut v20288: u64 = v20261 << 3 as u64;
    let mut v20289: u64 = v20288.wrapping_add((*s).v84);
    let mut v20290: u64 = profile_read((*s).ctx, v20289, 8 as u64);
    let mut v20291: u8 = ((v20287 as u64) << 1 as u64)
        as u8;
    let mut v20292: u8 = v20273 as u8;
    let mut v20293: u8 = (v20292 as u64
        ^ 68 as u64 as u64) as u8;
    let mut v20294: u8 = (v20291 as u64
        & 20 as u64 as u64) as u8;
    let mut v20295: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v20296: u8 = v20295 as u8;
    let mut v20297: u8 = (v20296 as u64
        & 31 as u64 as u64) as u8;
    let mut v20298: u8 = ((v20293 as u64) << v20297 as i32)
        as u8;
    let mut v20299: u8 = ((v20298 as u64) << 1 as u64)
        as u8;
    let mut v20300: u8 = (v20299 as u64
        & 100 as u64 as u64) as u8;
    let mut v20301: u64 = v20290
        .wrapping_add(18446744072017982242 as u64 as u64);
    let mut v20302: u64 = profile_read((*s).ctx, v20301, 4 as u64);
    let mut v20303: u32 = v20302 as u32;
    let mut v20304: u32 = (v20303 as u64
        ^ 2885863578 as u64 as u64) as u32;
    let mut v20305: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v20306: u32 = v20305 as u32;
    let mut v20307: u32 = (v20304 as u64 & v20306 as u64) as u32;
    let mut v20308: u32 = ((v20307 as u64) << 1 as u64)
        as u32;
    let mut v20309: u32 = (v20308 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v20310: u32 = (v20307 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v20311: u32 = (v20310 as u64).wrapping_sub(v20309 as u64)
        as u32;
    let mut v20312: u8 = (v20287 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v20313: u8 = (v20312 as u64).wrapping_sub(v20294 as u64)
        as u8;
    let mut v20314: u8 = (v20298 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v20315: u8 = (v20314 as u64).wrapping_sub(v20300 as u64)
        as u8;
    let mut v20316: u32 = (v20311 as u64 >> 1 as u64)
        as u32;
    let mut v20317: u8 = (v20315 as u64 ^ v20313 as u64) as u8;
    let mut v20318: u8 = (v20317 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v20319: u8 = (v20318 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v20320: u32 = v20319 as u32;
    let mut v20321: u64 = v20319 as u64;
    let mut v20322: u32 = (v20320 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v20323: u32 = ((v20320 as u64) << 1 as u64)
        as u32;
    let mut v20324: u32 = (v20323 as u64
        & 500 as u64 as u64) as u32;
    let mut v20325: u32 = (v20322 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v20326: u32 = (v20325 as u64).wrapping_add(v20324 as u64)
        as u32;
    let mut v20327: u64 = v20326 as u64;
    let mut v20328: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20329: u32 = (v20316 as u64 ^ v20303 as u64) as u32;
    let mut v20330: u32 = (v20329 as u64
        ^ 2724497138 as u64 as u64) as u32;
    let mut v20331: u64 = v20321 << 2 as u64;
    let mut v20332: u64 = v20331.wrapping_add(v20328);
    profile_write((*s).ctx, v20332, 4 as u64, v20327);
    let mut v20334: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v20335: u32 = v20334 as u32;
    let mut v20336: u32 = (v20330 as u64 & v20335 as u64) as u32;
    let mut v20337: u32 = ((v20336 as u64) << 1 as u64)
        as u32;
    let mut v20338: u32 = (v20337 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v20339: u32 = (v20336 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v20340: u32 = (v20339 as u64).wrapping_sub(v20338 as u64)
        as u32;
    let mut v20341: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v20342: u32 = v20341 as u32;
    let mut v20343: u32 = (v20330 as u64 & v20342 as u64) as u32;
    let mut v20344: u32 = ((v20343 as u64) << 1 as u64)
        as u32;
    let mut v20345: u32 = (v20344 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v20346: u32 = (v20343 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v20347: u32 = (v20346 as u64).wrapping_sub(v20345 as u64)
        as u32;
    let mut v20348: u32 = (v20340 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v20349: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v20350: u32 = v20349 as u32;
    let mut v20351: u32 = (v20350 as u64
        & 31 as u64 as u64) as u32;
    let mut v20352: u32 = ((v20348 as u64) << v20351) as u32;
    let mut v20353: u32 = ((v20352 as u64) << 1 as u64)
        as u32;
    let mut v20354: u32 = (v20353 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v20355: u32 = (v20347 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v20356: u32 = (v20352 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v20357: u32 = (v20356 as u64).wrapping_sub(v20354 as u64)
        as u32;
    let mut v20358: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v20359: u32 = v20358 as u32;
    let mut v20360: u32 = (v20359 as u64
        & 31 as u64 as u64) as u32;
    let mut v20361: u32 = (v20355 as u64 >> v20360) as u32;
    let mut v20362: u32 = ((v20361 as u64) << 1 as u64)
        as u32;
    let mut v20363: u32 = (v20362 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v20364: u32 = (v20361 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v20365: u32 = (v20364 as u64).wrapping_sub(v20363 as u64)
        as u32;
    let mut v20366: u32 = (v20365 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v20367: u32 = (v20357 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v20368: u32 = (v20367 as u64 | v20366 as u64) as u32;
    let mut v20369: u32 = ((v20368 as u64) << 1 as u64)
        as u32;
    let mut v20370: u32 = (v20369 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v20371: u32 = (v20368 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v20372: u32 = (v20371 as u64).wrapping_sub(v20370 as u64)
        as u32;
    let mut v20373: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v20374: u64 = v20373 ^ (*s).v14059;
    let mut v20375: u32 = v20374 as u32;
    let mut v20376: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20377: u64 = v20331.wrapping_add(v20376);
    let mut v20378: u64 = profile_read((*s).ctx, v20377, 1 as u64);
    let mut v20379: u32 = (v20372 as u64 ^ v20375 as u64) as u32;
    let mut v20380: u32 = (v20379 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v20381: u64 = v20380 as u64;
    let mut v20382: u64 = v20378 << 2 as u64;
    let mut v20383: u64 = v20382 & 1020 as u64 as u64;
    let mut v20384: u64 = v20383.wrapping_add(v20376);
    profile_write((*s).ctx, v20384, 4 as u64, v20381);
    let mut v20386: u64 = (*s)
        .v14058
        .wrapping_add(956 as u64 as u64);
    let mut v20387: u64 = profile_read((*s).ctx, v20386, 4 as u64);
    let mut v20388: u64 = v20387 ^ (*s).v14157;
    let mut v20389: u32 = v20388 as u32;
    let mut v20390: u32 = (v20389 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v20391: u64 = v20390 as u64;
    let mut v20392: u64 = v20251
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v20392);
    let mut v20394: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v20395: u32 = (v20257 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v20396: u64 = v20331.wrapping_add(v20394);
    profile_write((*s).ctx, v20396, 4 as u64, v20391);
    let mut v20398: u64 = v20395 as i32 as u64;
    let mut v20399: u64 = v20398 << 2 as u64;
    let mut v20400: u64 = v20399.wrapping_add((*s).v61);
    let mut v20401: u64 = profile_read((*s).ctx, v20400, 4 as u64);
    let mut v20402: u64 = v20401
        & 4294967295 as u64 as u64;
    let mut v20403: u8 = ((v20402 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v20403 != 0 {
        return 62 as u32
    } else {
        (*s).v68 = 180674 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_62(mut s: *mut forward_state) -> u32 {
    let mut v20405: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v20406: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v20407: u32 = v20406 as u32;
    let mut v20408: u32 = (v20407 as u64
        & 42 as u64 as u64) as u32;
    let mut v20409: u32 = ((v20407 as u64) << 1 as u64)
        as u32;
    let mut v20410: u32 = (v20409 as u64
        & 16 as u64 as u64) as u32;
    let mut v20411: u32 = v20405 as u32;
    let mut v20412: u32 = (v20411 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v20413: u32 = (v20408 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v20414: u32 = (v20413 as u64).wrapping_sub(v20410 as u64)
        as u32;
    let mut v20415: u64 = v20412 as i32 as u64;
    let mut v20416: u32 = (v20414 as u64 >> 1 as u64)
        as u32;
    let mut v20417: u32 = (v20416 as u64
        & 127 as u64 as u64) as u32;
    let mut v20418: u32 = (v20417 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v20419: u32 = ((v20418 as u64) << 1 as u64)
        as u32;
    let mut v20420: u32 = (v20419 as u64
        & 96 as u64 as u64) as u32;
    let mut v20421: u32 = (v20418 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v20422: u32 = (v20421 as u64).wrapping_sub(v20420 as u64)
        as u32;
    let mut v20423: u32 = (v20422 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v20424: u32 = ((v20423 as u64) << 1 as u64)
        as u32;
    let mut v20425: u32 = (v20424 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v20426: u32 = (v20423 as u64).wrapping_sub(v20425 as u64)
        as u32;
    let mut v20427: u32 = (v20426 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v20428: u32 = (v20427 as u64
        ^ 428247111 as u64 as u64) as u32;
    let mut v20429: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v20430: u32 = v20429 as u32;
    let mut v20431: u32 = (v20428 as u64 & v20430 as u64) as u32;
    let mut v20432: u32 = ((v20431 as u64) << 1 as u64)
        as u32;
    let mut v20433: u32 = (v20432 as u64
        & 206 as u64 as u64) as u32;
    let mut v20434: u32 = (v20431 as u64).wrapping_sub(v20433 as u64)
        as u32;
    let mut v20435: u8 = v20434 as u8;
    let mut v20436: u8 = (v20435 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v20437: u8 = (v20436 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v20438: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v20439: u8 = v20438 as u8;
    let mut v20440: u8 = (v20439 as u64
        & 31 as u64 as u64) as u8;
    let mut v20441: u8 = (v20437 as u64 >> v20440 as i32)
        as u8;
    let mut v20442: u64 = v20415 << 3 as u64;
    let mut v20443: u64 = v20442.wrapping_add((*s).v84);
    let mut v20444: u64 = profile_read((*s).ctx, v20443, 8 as u64);
    let mut v20445: u8 = ((v20441 as u64) << 1 as u64)
        as u8;
    let mut v20446: u8 = v20427 as u8;
    let mut v20447: u8 = (v20446 as u64
        ^ 71 as u64 as u64) as u8;
    let mut v20448: u8 = (v20445 as u64
        & 20 as u64 as u64) as u8;
    let mut v20449: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v20450: u8 = v20449 as u8;
    let mut v20451: u8 = (v20450 as u64
        & 31 as u64 as u64) as u8;
    let mut v20452: u8 = ((v20447 as u64) << v20451 as i32)
        as u8;
    let mut v20453: u8 = ((v20452 as u64) << 1 as u64)
        as u8;
    let mut v20454: u8 = (v20453 as u64
        & 100 as u64 as u64) as u8;
    let mut v20455: u64 = v20444
        .wrapping_add(18446744072017982238 as u64 as u64);
    let mut v20456: u64 = profile_read((*s).ctx, v20455, 4 as u64);
    let mut v20457: u32 = v20456 as u32;
    let mut v20458: u32 = (v20457 as u64
        ^ 2885863577 as u64 as u64) as u32;
    let mut v20459: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v20460: u32 = v20459 as u32;
    let mut v20461: u32 = (v20458 as u64 & v20460 as u64) as u32;
    let mut v20462: u32 = ((v20461 as u64) << 1 as u64)
        as u32;
    let mut v20463: u32 = (v20462 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v20464: u32 = (v20461 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v20465: u32 = (v20464 as u64).wrapping_sub(v20463 as u64)
        as u32;
    let mut v20466: u8 = (v20441 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v20467: u8 = (v20466 as u64).wrapping_sub(v20448 as u64)
        as u8;
    let mut v20468: u8 = (v20452 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v20469: u8 = (v20468 as u64).wrapping_sub(v20454 as u64)
        as u8;
    let mut v20470: u32 = (v20465 as u64 >> 1 as u64)
        as u32;
    let mut v20471: u8 = (v20469 as u64 ^ v20467 as u64) as u8;
    let mut v20472: u8 = (v20471 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v20473: u8 = (v20472 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v20474: u32 = v20473 as u32;
    let mut v20475: u64 = v20473 as u64;
    let mut v20476: u32 = (v20474 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v20477: u32 = ((v20474 as u64) << 1 as u64)
        as u32;
    let mut v20478: u32 = (v20477 as u64
        & 500 as u64 as u64) as u32;
    let mut v20479: u32 = (v20476 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v20480: u32 = (v20479 as u64).wrapping_add(v20478 as u64)
        as u32;
    let mut v20481: u64 = v20480 as u64;
    let mut v20482: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20483: u32 = (v20470 as u64 ^ v20457 as u64) as u32;
    let mut v20484: u32 = (v20483 as u64
        ^ 2724497137 as u64 as u64) as u32;
    let mut v20485: u64 = v20475 << 2 as u64;
    let mut v20486: u64 = v20485.wrapping_add(v20482);
    profile_write((*s).ctx, v20486, 4 as u64, v20481);
    let mut v20488: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v20489: u32 = v20488 as u32;
    let mut v20490: u32 = (v20484 as u64 & v20489 as u64) as u32;
    let mut v20491: u32 = ((v20490 as u64) << 1 as u64)
        as u32;
    let mut v20492: u32 = (v20491 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v20493: u32 = (v20490 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v20494: u32 = (v20493 as u64).wrapping_sub(v20492 as u64)
        as u32;
    let mut v20495: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v20496: u32 = v20495 as u32;
    let mut v20497: u32 = (v20484 as u64 & v20496 as u64) as u32;
    let mut v20498: u32 = ((v20497 as u64) << 1 as u64)
        as u32;
    let mut v20499: u32 = (v20498 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v20500: u32 = (v20497 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v20501: u32 = (v20500 as u64).wrapping_sub(v20499 as u64)
        as u32;
    let mut v20502: u32 = (v20494 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v20503: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v20504: u32 = v20503 as u32;
    let mut v20505: u32 = (v20504 as u64
        & 31 as u64 as u64) as u32;
    let mut v20506: u32 = ((v20502 as u64) << v20505) as u32;
    let mut v20507: u32 = ((v20506 as u64) << 1 as u64)
        as u32;
    let mut v20508: u32 = (v20507 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v20509: u32 = (v20501 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v20510: u32 = (v20506 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v20511: u32 = (v20510 as u64).wrapping_sub(v20508 as u64)
        as u32;
    let mut v20512: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v20513: u32 = v20512 as u32;
    let mut v20514: u32 = (v20513 as u64
        & 31 as u64 as u64) as u32;
    let mut v20515: u32 = (v20509 as u64 >> v20514) as u32;
    let mut v20516: u32 = ((v20515 as u64) << 1 as u64)
        as u32;
    let mut v20517: u32 = (v20516 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v20518: u32 = (v20515 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v20519: u32 = (v20518 as u64).wrapping_sub(v20517 as u64)
        as u32;
    let mut v20520: u32 = (v20519 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v20521: u32 = (v20511 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v20522: u32 = (v20521 as u64 | v20520 as u64) as u32;
    let mut v20523: u32 = ((v20522 as u64) << 1 as u64)
        as u32;
    let mut v20524: u32 = (v20523 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v20525: u32 = (v20522 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v20526: u32 = (v20525 as u64).wrapping_sub(v20524 as u64)
        as u32;
    let mut v20527: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v20528: u64 = v20527 ^ (*s).v14059;
    let mut v20529: u32 = v20528 as u32;
    let mut v20530: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20531: u64 = v20485.wrapping_add(v20530);
    let mut v20532: u64 = profile_read((*s).ctx, v20531, 1 as u64);
    let mut v20533: u32 = (v20526 as u64 ^ v20529 as u64) as u32;
    let mut v20534: u32 = (v20533 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v20535: u64 = v20534 as u64;
    let mut v20536: u64 = v20532 << 2 as u64;
    let mut v20537: u64 = v20536 & 1020 as u64 as u64;
    let mut v20538: u64 = v20537.wrapping_add(v20530);
    profile_write((*s).ctx, v20538, 4 as u64, v20535);
    let mut v20540: u64 = (*s)
        .v14058
        .wrapping_add(944 as u64 as u64);
    let mut v20541: u64 = profile_read((*s).ctx, v20540, 4 as u64);
    let mut v20542: u64 = v20541 ^ (*s).v14157;
    let mut v20543: u32 = v20542 as u32;
    let mut v20544: u32 = (v20543 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v20545: u64 = v20544 as u64;
    let mut v20546: u64 = v20405
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v20546);
    let mut v20548: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v20549: u32 = (v20411 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v20550: u64 = v20485.wrapping_add(v20548);
    profile_write((*s).ctx, v20550, 4 as u64, v20545);
    let mut v20552: u64 = v20549 as i32 as u64;
    let mut v20553: u64 = v20552 << 2 as u64;
    let mut v20554: u64 = v20553.wrapping_add((*s).v61);
    let mut v20555: u64 = profile_read((*s).ctx, v20554, 4 as u64);
    let mut v20556: u64 = v20555
        & 4294967295 as u64 as u64;
    let mut v20557: u8 = ((v20556 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v20557 != 0 {
        return 63 as u32
    } else {
        (*s).v68 = 180826 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_63(mut s: *mut forward_state) -> u32 {
    let mut v20559: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v20560: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v20561: u32 = v20560 as u32;
    let mut v20562: u32 = (v20561 as u64
        & 43 as u64 as u64) as u32;
    let mut v20563: u32 = ((v20561 as u64) << 1 as u64)
        as u32;
    let mut v20564: u32 = (v20563 as u64
        & 18 as u64 as u64) as u32;
    let mut v20565: u32 = v20559 as u32;
    let mut v20566: u32 = (v20565 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v20567: u32 = (v20562 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v20568: u32 = (v20567 as u64).wrapping_sub(v20564 as u64)
        as u32;
    let mut v20569: u64 = v20566 as i32 as u64;
    let mut v20570: u32 = (v20568 as u64 >> 1 as u64)
        as u32;
    let mut v20571: u32 = (v20570 as u64
        & 127 as u64 as u64) as u32;
    let mut v20572: u32 = (v20571 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v20573: u32 = ((v20572 as u64) << 1 as u64)
        as u32;
    let mut v20574: u32 = (v20573 as u64
        & 96 as u64 as u64) as u32;
    let mut v20575: u32 = (v20572 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v20576: u32 = (v20575 as u64).wrapping_sub(v20574 as u64)
        as u32;
    let mut v20577: u32 = (v20576 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v20578: u32 = ((v20577 as u64) << 1 as u64)
        as u32;
    let mut v20579: u32 = (v20578 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v20580: u32 = (v20577 as u64).wrapping_sub(v20579 as u64)
        as u32;
    let mut v20581: u32 = (v20580 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v20582: u32 = (v20581 as u64
        ^ 428247110 as u64 as u64) as u32;
    let mut v20583: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v20584: u32 = v20583 as u32;
    let mut v20585: u32 = (v20582 as u64 & v20584 as u64) as u32;
    let mut v20586: u32 = ((v20585 as u64) << 1 as u64)
        as u32;
    let mut v20587: u32 = (v20586 as u64
        & 206 as u64 as u64) as u32;
    let mut v20588: u32 = (v20585 as u64).wrapping_sub(v20587 as u64)
        as u32;
    let mut v20589: u8 = v20588 as u8;
    let mut v20590: u8 = (v20589 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v20591: u8 = (v20590 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v20592: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v20593: u8 = v20592 as u8;
    let mut v20594: u8 = (v20593 as u64
        & 31 as u64 as u64) as u8;
    let mut v20595: u8 = (v20591 as u64 >> v20594 as i32)
        as u8;
    let mut v20596: u64 = v20569 << 3 as u64;
    let mut v20597: u64 = v20596.wrapping_add((*s).v84);
    let mut v20598: u64 = profile_read((*s).ctx, v20597, 8 as u64);
    let mut v20599: u8 = ((v20595 as u64) << 1 as u64)
        as u8;
    let mut v20600: u8 = v20581 as u8;
    let mut v20601: u8 = (v20600 as u64
        ^ 70 as u64 as u64) as u8;
    let mut v20602: u8 = (v20599 as u64
        & 20 as u64 as u64) as u8;
    let mut v20603: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v20604: u8 = v20603 as u8;
    let mut v20605: u8 = (v20604 as u64
        & 31 as u64 as u64) as u8;
    let mut v20606: u8 = ((v20601 as u64) << v20605 as i32)
        as u8;
    let mut v20607: u8 = ((v20606 as u64) << 1 as u64)
        as u8;
    let mut v20608: u8 = (v20607 as u64
        & 100 as u64 as u64) as u8;
    let mut v20609: u64 = v20598
        .wrapping_add(18446744072017982234 as u64 as u64);
    let mut v20610: u64 = profile_read((*s).ctx, v20609, 4 as u64);
    let mut v20611: u32 = v20610 as u32;
    let mut v20612: u32 = (v20611 as u64
        ^ 2885863576 as u64 as u64) as u32;
    let mut v20613: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v20614: u32 = v20613 as u32;
    let mut v20615: u32 = (v20612 as u64 & v20614 as u64) as u32;
    let mut v20616: u32 = ((v20615 as u64) << 1 as u64)
        as u32;
    let mut v20617: u32 = (v20616 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v20618: u32 = (v20615 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v20619: u32 = (v20618 as u64).wrapping_sub(v20617 as u64)
        as u32;
    let mut v20620: u8 = (v20595 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v20621: u8 = (v20620 as u64).wrapping_sub(v20602 as u64)
        as u8;
    let mut v20622: u8 = (v20606 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v20623: u8 = (v20622 as u64).wrapping_sub(v20608 as u64)
        as u8;
    let mut v20624: u32 = (v20619 as u64 >> 1 as u64)
        as u32;
    let mut v20625: u8 = (v20623 as u64 ^ v20621 as u64) as u8;
    let mut v20626: u8 = (v20625 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v20627: u8 = (v20626 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v20628: u32 = v20627 as u32;
    let mut v20629: u64 = v20627 as u64;
    let mut v20630: u32 = (v20628 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v20631: u32 = ((v20628 as u64) << 1 as u64)
        as u32;
    let mut v20632: u32 = (v20631 as u64
        & 500 as u64 as u64) as u32;
    let mut v20633: u32 = (v20630 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v20634: u32 = (v20633 as u64).wrapping_add(v20632 as u64)
        as u32;
    let mut v20635: u64 = v20634 as u64;
    let mut v20636: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20637: u32 = (v20624 as u64 ^ v20611 as u64) as u32;
    let mut v20638: u32 = (v20637 as u64
        ^ 2724497136 as u64 as u64) as u32;
    let mut v20639: u64 = v20629 << 2 as u64;
    let mut v20640: u64 = v20639.wrapping_add(v20636);
    profile_write((*s).ctx, v20640, 4 as u64, v20635);
    let mut v20642: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v20643: u32 = v20642 as u32;
    let mut v20644: u32 = (v20638 as u64 & v20643 as u64) as u32;
    let mut v20645: u32 = ((v20644 as u64) << 1 as u64)
        as u32;
    let mut v20646: u32 = (v20645 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v20647: u32 = (v20644 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v20648: u32 = (v20647 as u64).wrapping_sub(v20646 as u64)
        as u32;
    let mut v20649: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v20650: u32 = v20649 as u32;
    let mut v20651: u32 = (v20638 as u64 & v20650 as u64) as u32;
    let mut v20652: u32 = ((v20651 as u64) << 1 as u64)
        as u32;
    let mut v20653: u32 = (v20652 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v20654: u32 = (v20651 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v20655: u32 = (v20654 as u64).wrapping_sub(v20653 as u64)
        as u32;
    let mut v20656: u32 = (v20648 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v20657: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v20658: u32 = v20657 as u32;
    let mut v20659: u32 = (v20658 as u64
        & 31 as u64 as u64) as u32;
    let mut v20660: u32 = ((v20656 as u64) << v20659) as u32;
    let mut v20661: u32 = ((v20660 as u64) << 1 as u64)
        as u32;
    let mut v20662: u32 = (v20661 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v20663: u32 = (v20655 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v20664: u32 = (v20660 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v20665: u32 = (v20664 as u64).wrapping_sub(v20662 as u64)
        as u32;
    let mut v20666: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v20667: u32 = v20666 as u32;
    let mut v20668: u32 = (v20667 as u64
        & 31 as u64 as u64) as u32;
    let mut v20669: u32 = (v20663 as u64 >> v20668) as u32;
    let mut v20670: u32 = ((v20669 as u64) << 1 as u64)
        as u32;
    let mut v20671: u32 = (v20670 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v20672: u32 = (v20669 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v20673: u32 = (v20672 as u64).wrapping_sub(v20671 as u64)
        as u32;
    let mut v20674: u32 = (v20673 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v20675: u32 = (v20665 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v20676: u32 = (v20675 as u64 | v20674 as u64) as u32;
    let mut v20677: u32 = ((v20676 as u64) << 1 as u64)
        as u32;
    let mut v20678: u32 = (v20677 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v20679: u32 = (v20676 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v20680: u32 = (v20679 as u64).wrapping_sub(v20678 as u64)
        as u32;
    let mut v20681: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v20682: u64 = v20681 ^ (*s).v14059;
    let mut v20683: u32 = v20682 as u32;
    let mut v20684: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20685: u64 = v20639.wrapping_add(v20684);
    let mut v20686: u64 = profile_read((*s).ctx, v20685, 1 as u64);
    let mut v20687: u32 = (v20680 as u64 ^ v20683 as u64) as u32;
    let mut v20688: u32 = (v20687 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v20689: u64 = v20688 as u64;
    let mut v20690: u64 = v20686 << 2 as u64;
    let mut v20691: u64 = v20690 & 1020 as u64 as u64;
    let mut v20692: u64 = v20691.wrapping_add(v20684);
    profile_write((*s).ctx, v20692, 4 as u64, v20689);
    let mut v20694: u64 = (*s)
        .v14058
        .wrapping_add(948 as u64 as u64);
    let mut v20695: u64 = profile_read((*s).ctx, v20694, 4 as u64);
    let mut v20696: u64 = v20695 ^ (*s).v14157;
    let mut v20697: u32 = v20696 as u32;
    let mut v20698: u32 = (v20697 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v20699: u64 = v20698 as u64;
    let mut v20700: u64 = v20559
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v20700);
    let mut v20702: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v20703: u32 = (v20565 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v20704: u64 = v20639.wrapping_add(v20702);
    profile_write((*s).ctx, v20704, 4 as u64, v20699);
    let mut v20706: u64 = v20703 as i32 as u64;
    let mut v20707: u64 = v20706 << 2 as u64;
    let mut v20708: u64 = v20707.wrapping_add((*s).v61);
    let mut v20709: u64 = profile_read((*s).ctx, v20708, 4 as u64);
    let mut v20710: u64 = v20709
        & 4294967295 as u64 as u64;
    let mut v20711: u8 = ((v20710 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v20711 != 0 {
        return 64 as u32
    } else {
        (*s).v68 = 180978 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_64(mut s: *mut forward_state) -> u32 {
    let mut v20713: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v20714: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v20715: u32 = v20714 as u32;
    let mut v20716: u32 = (v20715 as u64
        & 44 as u64 as u64) as u32;
    let mut v20717: u32 = ((v20715 as u64) << 1 as u64)
        as u32;
    let mut v20718: u32 = (v20717 as u64
        & 24 as u64 as u64) as u32;
    let mut v20719: u32 = v20713 as u32;
    let mut v20720: u32 = (v20719 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v20721: u32 = (v20716 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v20722: u32 = (v20721 as u64).wrapping_sub(v20718 as u64)
        as u32;
    let mut v20723: u64 = v20720 as i32 as u64;
    let mut v20724: u32 = (v20722 as u64 >> 1 as u64)
        as u32;
    let mut v20725: u32 = (v20724 as u64
        & 126 as u64 as u64) as u32;
    let mut v20726: u32 = (v20725 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v20727: u32 = ((v20726 as u64) << 1 as u64)
        as u32;
    let mut v20728: u32 = (v20727 as u64
        & 96 as u64 as u64) as u32;
    let mut v20729: u32 = (v20726 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v20730: u32 = (v20729 as u64).wrapping_sub(v20728 as u64)
        as u32;
    let mut v20731: u32 = (v20730 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v20732: u32 = ((v20731 as u64) << 1 as u64)
        as u32;
    let mut v20733: u32 = (v20732 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v20734: u32 = (v20731 as u64).wrapping_sub(v20733 as u64)
        as u32;
    let mut v20735: u32 = (v20734 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v20736: u32 = (v20735 as u64
        ^ 428247105 as u64 as u64) as u32;
    let mut v20737: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v20738: u32 = v20737 as u32;
    let mut v20739: u32 = (v20736 as u64 & v20738 as u64) as u32;
    let mut v20740: u32 = ((v20739 as u64) << 1 as u64)
        as u32;
    let mut v20741: u32 = (v20740 as u64
        & 206 as u64 as u64) as u32;
    let mut v20742: u32 = (v20739 as u64).wrapping_sub(v20741 as u64)
        as u32;
    let mut v20743: u8 = v20742 as u8;
    let mut v20744: u8 = (v20743 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v20745: u8 = (v20744 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v20746: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v20747: u8 = v20746 as u8;
    let mut v20748: u8 = (v20747 as u64
        & 31 as u64 as u64) as u8;
    let mut v20749: u8 = (v20745 as u64 >> v20748 as i32)
        as u8;
    let mut v20750: u64 = v20723 << 3 as u64;
    let mut v20751: u64 = v20750.wrapping_add((*s).v84);
    let mut v20752: u64 = profile_read((*s).ctx, v20751, 8 as u64);
    let mut v20753: u8 = ((v20749 as u64) << 1 as u64)
        as u8;
    let mut v20754: u8 = v20735 as u8;
    let mut v20755: u8 = (v20754 as u64
        ^ 65 as u64 as u64) as u8;
    let mut v20756: u8 = (v20753 as u64
        & 20 as u64 as u64) as u8;
    let mut v20757: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v20758: u8 = v20757 as u8;
    let mut v20759: u8 = (v20758 as u64
        & 31 as u64 as u64) as u8;
    let mut v20760: u8 = ((v20755 as u64) << v20759 as i32)
        as u8;
    let mut v20761: u8 = ((v20760 as u64) << 1 as u64)
        as u8;
    let mut v20762: u8 = (v20761 as u64
        & 100 as u64 as u64) as u8;
    let mut v20763: u64 = v20752
        .wrapping_add(18446744072017982230 as u64 as u64);
    let mut v20764: u64 = profile_read((*s).ctx, v20763, 4 as u64);
    let mut v20765: u32 = v20764 as u32;
    let mut v20766: u32 = (v20765 as u64
        ^ 2885863583 as u64 as u64) as u32;
    let mut v20767: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v20768: u32 = v20767 as u32;
    let mut v20769: u32 = (v20766 as u64 & v20768 as u64) as u32;
    let mut v20770: u32 = ((v20769 as u64) << 1 as u64)
        as u32;
    let mut v20771: u32 = (v20770 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v20772: u32 = (v20769 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v20773: u32 = (v20772 as u64).wrapping_sub(v20771 as u64)
        as u32;
    let mut v20774: u8 = (v20749 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v20775: u8 = (v20774 as u64).wrapping_sub(v20756 as u64)
        as u8;
    let mut v20776: u8 = (v20760 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v20777: u8 = (v20776 as u64).wrapping_sub(v20762 as u64)
        as u8;
    let mut v20778: u32 = (v20773 as u64 >> 1 as u64)
        as u32;
    let mut v20779: u8 = (v20777 as u64 ^ v20775 as u64) as u8;
    let mut v20780: u8 = (v20779 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v20781: u8 = (v20780 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v20782: u32 = v20781 as u32;
    let mut v20783: u64 = v20781 as u64;
    let mut v20784: u32 = (v20782 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v20785: u32 = ((v20782 as u64) << 1 as u64)
        as u32;
    let mut v20786: u32 = (v20785 as u64
        & 500 as u64 as u64) as u32;
    let mut v20787: u32 = (v20784 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v20788: u32 = (v20787 as u64).wrapping_add(v20786 as u64)
        as u32;
    let mut v20789: u64 = v20788 as u64;
    let mut v20790: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20791: u32 = (v20778 as u64 ^ v20765 as u64) as u32;
    let mut v20792: u32 = (v20791 as u64
        ^ 2724497143 as u64 as u64) as u32;
    let mut v20793: u64 = v20783 << 2 as u64;
    let mut v20794: u64 = v20793.wrapping_add(v20790);
    profile_write((*s).ctx, v20794, 4 as u64, v20789);
    let mut v20796: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v20797: u32 = v20796 as u32;
    let mut v20798: u32 = (v20792 as u64 & v20797 as u64) as u32;
    let mut v20799: u32 = ((v20798 as u64) << 1 as u64)
        as u32;
    let mut v20800: u32 = (v20799 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v20801: u32 = (v20798 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v20802: u32 = (v20801 as u64).wrapping_sub(v20800 as u64)
        as u32;
    let mut v20803: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v20804: u32 = v20803 as u32;
    let mut v20805: u32 = (v20792 as u64 & v20804 as u64) as u32;
    let mut v20806: u32 = ((v20805 as u64) << 1 as u64)
        as u32;
    let mut v20807: u32 = (v20806 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v20808: u32 = (v20805 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v20809: u32 = (v20808 as u64).wrapping_sub(v20807 as u64)
        as u32;
    let mut v20810: u32 = (v20802 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v20811: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v20812: u32 = v20811 as u32;
    let mut v20813: u32 = (v20812 as u64
        & 31 as u64 as u64) as u32;
    let mut v20814: u32 = ((v20810 as u64) << v20813) as u32;
    let mut v20815: u32 = ((v20814 as u64) << 1 as u64)
        as u32;
    let mut v20816: u32 = (v20815 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v20817: u32 = (v20809 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v20818: u32 = (v20814 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v20819: u32 = (v20818 as u64).wrapping_sub(v20816 as u64)
        as u32;
    let mut v20820: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v20821: u32 = v20820 as u32;
    let mut v20822: u32 = (v20821 as u64
        & 31 as u64 as u64) as u32;
    let mut v20823: u32 = (v20817 as u64 >> v20822) as u32;
    let mut v20824: u32 = ((v20823 as u64) << 1 as u64)
        as u32;
    let mut v20825: u32 = (v20824 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v20826: u32 = (v20823 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v20827: u32 = (v20826 as u64).wrapping_sub(v20825 as u64)
        as u32;
    let mut v20828: u32 = (v20827 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v20829: u32 = (v20819 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v20830: u32 = (v20829 as u64 | v20828 as u64) as u32;
    let mut v20831: u32 = ((v20830 as u64) << 1 as u64)
        as u32;
    let mut v20832: u32 = (v20831 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v20833: u32 = (v20830 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v20834: u32 = (v20833 as u64).wrapping_sub(v20832 as u64)
        as u32;
    let mut v20835: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v20836: u64 = v20835 ^ (*s).v14059;
    let mut v20837: u32 = v20836 as u32;
    let mut v20838: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20839: u64 = v20793.wrapping_add(v20838);
    let mut v20840: u64 = profile_read((*s).ctx, v20839, 1 as u64);
    let mut v20841: u32 = (v20834 as u64 ^ v20837 as u64) as u32;
    let mut v20842: u32 = (v20841 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v20843: u64 = v20842 as u64;
    let mut v20844: u64 = v20840 << 2 as u64;
    let mut v20845: u64 = v20844 & 1020 as u64 as u64;
    let mut v20846: u64 = v20845.wrapping_add(v20838);
    profile_write((*s).ctx, v20846, 4 as u64, v20843);
    let mut v20848: u64 = (*s)
        .v14058
        .wrapping_add(936 as u64 as u64);
    let mut v20849: u64 = profile_read((*s).ctx, v20848, 4 as u64);
    let mut v20850: u64 = v20849 ^ (*s).v14157;
    let mut v20851: u32 = v20850 as u32;
    let mut v20852: u32 = (v20851 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v20853: u64 = v20852 as u64;
    let mut v20854: u64 = v20713
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v20854);
    let mut v20856: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v20857: u32 = (v20719 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v20858: u64 = v20793.wrapping_add(v20856);
    profile_write((*s).ctx, v20858, 4 as u64, v20853);
    let mut v20860: u64 = v20857 as i32 as u64;
    let mut v20861: u64 = v20860 << 2 as u64;
    let mut v20862: u64 = v20861.wrapping_add((*s).v61);
    let mut v20863: u64 = profile_read((*s).ctx, v20862, 4 as u64);
    let mut v20864: u64 = v20863
        & 4294967295 as u64 as u64;
    let mut v20865: u8 = ((v20864 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v20865 != 0 {
        return 65 as u32
    } else {
        (*s).v68 = 181130 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_65(mut s: *mut forward_state) -> u32 {
    let mut v20867: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v20868: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v20869: u32 = v20868 as u32;
    let mut v20870: u32 = (v20869 as u64
        & 45 as u64 as u64) as u32;
    let mut v20871: u32 = ((v20869 as u64) << 1 as u64)
        as u32;
    let mut v20872: u32 = (v20871 as u64
        & 26 as u64 as u64) as u32;
    let mut v20873: u32 = v20867 as u32;
    let mut v20874: u32 = (v20873 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v20875: u32 = (v20870 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v20876: u32 = (v20875 as u64).wrapping_sub(v20872 as u64)
        as u32;
    let mut v20877: u64 = v20874 as i32 as u64;
    let mut v20878: u32 = (v20876 as u64 >> 1 as u64)
        as u32;
    let mut v20879: u32 = (v20878 as u64
        & 127 as u64 as u64) as u32;
    let mut v20880: u32 = (v20879 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v20881: u32 = ((v20880 as u64) << 1 as u64)
        as u32;
    let mut v20882: u32 = (v20881 as u64
        & 96 as u64 as u64) as u32;
    let mut v20883: u32 = (v20880 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v20884: u32 = (v20883 as u64).wrapping_sub(v20882 as u64)
        as u32;
    let mut v20885: u32 = (v20884 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v20886: u32 = ((v20885 as u64) << 1 as u64)
        as u32;
    let mut v20887: u32 = (v20886 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v20888: u32 = (v20885 as u64).wrapping_sub(v20887 as u64)
        as u32;
    let mut v20889: u32 = (v20888 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v20890: u32 = (v20889 as u64
        ^ 428247104 as u64 as u64) as u32;
    let mut v20891: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v20892: u32 = v20891 as u32;
    let mut v20893: u32 = (v20890 as u64 & v20892 as u64) as u32;
    let mut v20894: u32 = ((v20893 as u64) << 1 as u64)
        as u32;
    let mut v20895: u32 = (v20894 as u64
        & 206 as u64 as u64) as u32;
    let mut v20896: u32 = (v20893 as u64).wrapping_sub(v20895 as u64)
        as u32;
    let mut v20897: u8 = v20896 as u8;
    let mut v20898: u8 = (v20897 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v20899: u8 = (v20898 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v20900: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v20901: u8 = v20900 as u8;
    let mut v20902: u8 = (v20901 as u64
        & 31 as u64 as u64) as u8;
    let mut v20903: u8 = (v20899 as u64 >> v20902 as i32)
        as u8;
    let mut v20904: u64 = v20877 << 3 as u64;
    let mut v20905: u64 = v20904.wrapping_add((*s).v84);
    let mut v20906: u64 = profile_read((*s).ctx, v20905, 8 as u64);
    let mut v20907: u8 = ((v20903 as u64) << 1 as u64)
        as u8;
    let mut v20908: u8 = v20889 as u8;
    let mut v20909: u8 = (v20908 as u64
        ^ 64 as u64 as u64) as u8;
    let mut v20910: u8 = (v20907 as u64
        & 20 as u64 as u64) as u8;
    let mut v20911: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v20912: u8 = v20911 as u8;
    let mut v20913: u8 = (v20912 as u64
        & 31 as u64 as u64) as u8;
    let mut v20914: u8 = ((v20909 as u64) << v20913 as i32)
        as u8;
    let mut v20915: u8 = ((v20914 as u64) << 1 as u64)
        as u8;
    let mut v20916: u8 = (v20915 as u64
        & 100 as u64 as u64) as u8;
    let mut v20917: u64 = v20906
        .wrapping_add(18446744072017982226 as u64 as u64);
    let mut v20918: u64 = profile_read((*s).ctx, v20917, 4 as u64);
    let mut v20919: u32 = v20918 as u32;
    let mut v20920: u32 = (v20919 as u64
        ^ 2885863582 as u64 as u64) as u32;
    let mut v20921: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v20922: u32 = v20921 as u32;
    let mut v20923: u32 = (v20920 as u64 & v20922 as u64) as u32;
    let mut v20924: u32 = ((v20923 as u64) << 1 as u64)
        as u32;
    let mut v20925: u32 = (v20924 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v20926: u32 = (v20923 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v20927: u32 = (v20926 as u64).wrapping_sub(v20925 as u64)
        as u32;
    let mut v20928: u8 = (v20903 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v20929: u8 = (v20928 as u64).wrapping_sub(v20910 as u64)
        as u8;
    let mut v20930: u8 = (v20914 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v20931: u8 = (v20930 as u64).wrapping_sub(v20916 as u64)
        as u8;
    let mut v20932: u32 = (v20927 as u64 >> 1 as u64)
        as u32;
    let mut v20933: u8 = (v20931 as u64 ^ v20929 as u64) as u8;
    let mut v20934: u8 = (v20933 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v20935: u8 = (v20934 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v20936: u32 = v20935 as u32;
    let mut v20937: u64 = v20935 as u64;
    let mut v20938: u32 = (v20936 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v20939: u32 = ((v20936 as u64) << 1 as u64)
        as u32;
    let mut v20940: u32 = (v20939 as u64
        & 500 as u64 as u64) as u32;
    let mut v20941: u32 = (v20938 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v20942: u32 = (v20941 as u64).wrapping_add(v20940 as u64)
        as u32;
    let mut v20943: u64 = v20942 as u64;
    let mut v20944: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20945: u32 = (v20932 as u64 ^ v20919 as u64) as u32;
    let mut v20946: u32 = (v20945 as u64
        ^ 2724497142 as u64 as u64) as u32;
    let mut v20947: u64 = v20937 << 2 as u64;
    let mut v20948: u64 = v20947.wrapping_add(v20944);
    profile_write((*s).ctx, v20948, 4 as u64, v20943);
    let mut v20950: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v20951: u32 = v20950 as u32;
    let mut v20952: u32 = (v20946 as u64 & v20951 as u64) as u32;
    let mut v20953: u32 = ((v20952 as u64) << 1 as u64)
        as u32;
    let mut v20954: u32 = (v20953 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v20955: u32 = (v20952 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v20956: u32 = (v20955 as u64).wrapping_sub(v20954 as u64)
        as u32;
    let mut v20957: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v20958: u32 = v20957 as u32;
    let mut v20959: u32 = (v20946 as u64 & v20958 as u64) as u32;
    let mut v20960: u32 = ((v20959 as u64) << 1 as u64)
        as u32;
    let mut v20961: u32 = (v20960 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v20962: u32 = (v20959 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v20963: u32 = (v20962 as u64).wrapping_sub(v20961 as u64)
        as u32;
    let mut v20964: u32 = (v20956 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v20965: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v20966: u32 = v20965 as u32;
    let mut v20967: u32 = (v20966 as u64
        & 31 as u64 as u64) as u32;
    let mut v20968: u32 = ((v20964 as u64) << v20967) as u32;
    let mut v20969: u32 = ((v20968 as u64) << 1 as u64)
        as u32;
    let mut v20970: u32 = (v20969 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v20971: u32 = (v20963 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v20972: u32 = (v20968 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v20973: u32 = (v20972 as u64).wrapping_sub(v20970 as u64)
        as u32;
    let mut v20974: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v20975: u32 = v20974 as u32;
    let mut v20976: u32 = (v20975 as u64
        & 31 as u64 as u64) as u32;
    let mut v20977: u32 = (v20971 as u64 >> v20976) as u32;
    let mut v20978: u32 = ((v20977 as u64) << 1 as u64)
        as u32;
    let mut v20979: u32 = (v20978 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v20980: u32 = (v20977 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v20981: u32 = (v20980 as u64).wrapping_sub(v20979 as u64)
        as u32;
    let mut v20982: u32 = (v20981 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v20983: u32 = (v20973 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v20984: u32 = (v20983 as u64 | v20982 as u64) as u32;
    let mut v20985: u32 = ((v20984 as u64) << 1 as u64)
        as u32;
    let mut v20986: u32 = (v20985 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v20987: u32 = (v20984 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v20988: u32 = (v20987 as u64).wrapping_sub(v20986 as u64)
        as u32;
    let mut v20989: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v20990: u64 = v20989 ^ (*s).v14059;
    let mut v20991: u32 = v20990 as u32;
    let mut v20992: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v20993: u64 = v20947.wrapping_add(v20992);
    let mut v20994: u64 = profile_read((*s).ctx, v20993, 1 as u64);
    let mut v20995: u32 = (v20988 as u64 ^ v20991 as u64) as u32;
    let mut v20996: u32 = (v20995 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v20997: u64 = v20996 as u64;
    let mut v20998: u64 = v20994 << 2 as u64;
    let mut v20999: u64 = v20998 & 1020 as u64 as u64;
    let mut v21000: u64 = v20999.wrapping_add(v20992);
    profile_write((*s).ctx, v21000, 4 as u64, v20997);
    let mut v21002: u64 = (*s)
        .v14058
        .wrapping_add(940 as u64 as u64);
    let mut v21003: u64 = profile_read((*s).ctx, v21002, 4 as u64);
    let mut v21004: u64 = v21003 ^ (*s).v14157;
    let mut v21005: u32 = v21004 as u32;
    let mut v21006: u32 = (v21005 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v21007: u64 = v21006 as u64;
    let mut v21008: u64 = v20867
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v21008);
    let mut v21010: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v21011: u32 = (v20873 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v21012: u64 = v20947.wrapping_add(v21010);
    profile_write((*s).ctx, v21012, 4 as u64, v21007);
    let mut v21014: u64 = v21011 as i32 as u64;
    let mut v21015: u64 = v21014 << 2 as u64;
    let mut v21016: u64 = v21015.wrapping_add((*s).v61);
    let mut v21017: u64 = profile_read((*s).ctx, v21016, 4 as u64);
    let mut v21018: u64 = v21017
        & 4294967295 as u64 as u64;
    let mut v21019: u8 = ((v21018 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v21019 != 0 {
        return 66 as u32
    } else {
        (*s).v68 = 181282 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_66(mut s: *mut forward_state) -> u32 {
    let mut v21021: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v21022: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v21023: u32 = v21022 as u32;
    let mut v21024: u32 = (v21023 as u64
        & 46 as u64 as u64) as u32;
    let mut v21025: u32 = ((v21023 as u64) << 1 as u64)
        as u32;
    let mut v21026: u32 = (v21025 as u64
        & 24 as u64 as u64) as u32;
    let mut v21027: u32 = v21021 as u32;
    let mut v21028: u32 = (v21027 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v21029: u32 = (v21024 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v21030: u32 = (v21029 as u64).wrapping_sub(v21026 as u64)
        as u32;
    let mut v21031: u64 = v21028 as i32 as u64;
    let mut v21032: u32 = (v21030 as u64 >> 1 as u64)
        as u32;
    let mut v21033: u32 = (v21032 as u64
        & 127 as u64 as u64) as u32;
    let mut v21034: u32 = (v21033 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v21035: u32 = ((v21034 as u64) << 1 as u64)
        as u32;
    let mut v21036: u32 = (v21035 as u64
        & 96 as u64 as u64) as u32;
    let mut v21037: u32 = (v21034 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v21038: u32 = (v21037 as u64).wrapping_sub(v21036 as u64)
        as u32;
    let mut v21039: u32 = (v21038 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v21040: u32 = ((v21039 as u64) << 1 as u64)
        as u32;
    let mut v21041: u32 = (v21040 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v21042: u32 = (v21039 as u64).wrapping_sub(v21041 as u64)
        as u32;
    let mut v21043: u32 = (v21042 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v21044: u32 = (v21043 as u64
        ^ 428247107 as u64 as u64) as u32;
    let mut v21045: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v21046: u32 = v21045 as u32;
    let mut v21047: u32 = (v21044 as u64 & v21046 as u64) as u32;
    let mut v21048: u32 = ((v21047 as u64) << 1 as u64)
        as u32;
    let mut v21049: u32 = (v21048 as u64
        & 206 as u64 as u64) as u32;
    let mut v21050: u32 = (v21047 as u64).wrapping_sub(v21049 as u64)
        as u32;
    let mut v21051: u8 = v21050 as u8;
    let mut v21052: u8 = (v21051 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v21053: u8 = (v21052 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v21054: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v21055: u8 = v21054 as u8;
    let mut v21056: u8 = (v21055 as u64
        & 31 as u64 as u64) as u8;
    let mut v21057: u8 = (v21053 as u64 >> v21056 as i32)
        as u8;
    let mut v21058: u64 = v21031 << 3 as u64;
    let mut v21059: u64 = v21058.wrapping_add((*s).v84);
    let mut v21060: u64 = profile_read((*s).ctx, v21059, 8 as u64);
    let mut v21061: u8 = ((v21057 as u64) << 1 as u64)
        as u8;
    let mut v21062: u8 = v21043 as u8;
    let mut v21063: u8 = (v21062 as u64
        ^ 67 as u64 as u64) as u8;
    let mut v21064: u8 = (v21061 as u64
        & 20 as u64 as u64) as u8;
    let mut v21065: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v21066: u8 = v21065 as u8;
    let mut v21067: u8 = (v21066 as u64
        & 31 as u64 as u64) as u8;
    let mut v21068: u8 = ((v21063 as u64) << v21067 as i32)
        as u8;
    let mut v21069: u8 = ((v21068 as u64) << 1 as u64)
        as u8;
    let mut v21070: u8 = (v21069 as u64
        & 100 as u64 as u64) as u8;
    let mut v21071: u64 = v21060
        .wrapping_add(18446744072017982222 as u64 as u64);
    let mut v21072: u64 = profile_read((*s).ctx, v21071, 4 as u64);
    let mut v21073: u32 = v21072 as u32;
    let mut v21074: u32 = (v21073 as u64
        ^ 2885863581 as u64 as u64) as u32;
    let mut v21075: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v21076: u32 = v21075 as u32;
    let mut v21077: u32 = (v21074 as u64 & v21076 as u64) as u32;
    let mut v21078: u32 = ((v21077 as u64) << 1 as u64)
        as u32;
    let mut v21079: u32 = (v21078 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v21080: u32 = (v21077 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v21081: u32 = (v21080 as u64).wrapping_sub(v21079 as u64)
        as u32;
    let mut v21082: u8 = (v21057 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v21083: u8 = (v21082 as u64).wrapping_sub(v21064 as u64)
        as u8;
    let mut v21084: u8 = (v21068 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v21085: u8 = (v21084 as u64).wrapping_sub(v21070 as u64)
        as u8;
    let mut v21086: u32 = (v21081 as u64 >> 1 as u64)
        as u32;
    let mut v21087: u8 = (v21085 as u64 ^ v21083 as u64) as u8;
    let mut v21088: u8 = (v21087 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v21089: u8 = (v21088 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v21090: u32 = v21089 as u32;
    let mut v21091: u64 = v21089 as u64;
    let mut v21092: u32 = (v21090 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v21093: u32 = ((v21090 as u64) << 1 as u64)
        as u32;
    let mut v21094: u32 = (v21093 as u64
        & 500 as u64 as u64) as u32;
    let mut v21095: u32 = (v21092 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v21096: u32 = (v21095 as u64).wrapping_add(v21094 as u64)
        as u32;
    let mut v21097: u64 = v21096 as u64;
    let mut v21098: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21099: u32 = (v21086 as u64 ^ v21073 as u64) as u32;
    let mut v21100: u32 = (v21099 as u64
        ^ 2724497141 as u64 as u64) as u32;
    let mut v21101: u64 = v21091 << 2 as u64;
    let mut v21102: u64 = v21101.wrapping_add(v21098);
    profile_write((*s).ctx, v21102, 4 as u64, v21097);
    let mut v21104: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v21105: u32 = v21104 as u32;
    let mut v21106: u32 = (v21100 as u64 & v21105 as u64) as u32;
    let mut v21107: u32 = ((v21106 as u64) << 1 as u64)
        as u32;
    let mut v21108: u32 = (v21107 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v21109: u32 = (v21106 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v21110: u32 = (v21109 as u64).wrapping_sub(v21108 as u64)
        as u32;
    let mut v21111: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v21112: u32 = v21111 as u32;
    let mut v21113: u32 = (v21100 as u64 & v21112 as u64) as u32;
    let mut v21114: u32 = ((v21113 as u64) << 1 as u64)
        as u32;
    let mut v21115: u32 = (v21114 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v21116: u32 = (v21113 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v21117: u32 = (v21116 as u64).wrapping_sub(v21115 as u64)
        as u32;
    let mut v21118: u32 = (v21110 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v21119: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v21120: u32 = v21119 as u32;
    let mut v21121: u32 = (v21120 as u64
        & 31 as u64 as u64) as u32;
    let mut v21122: u32 = ((v21118 as u64) << v21121) as u32;
    let mut v21123: u32 = ((v21122 as u64) << 1 as u64)
        as u32;
    let mut v21124: u32 = (v21123 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v21125: u32 = (v21117 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v21126: u32 = (v21122 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v21127: u32 = (v21126 as u64).wrapping_sub(v21124 as u64)
        as u32;
    let mut v21128: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v21129: u32 = v21128 as u32;
    let mut v21130: u32 = (v21129 as u64
        & 31 as u64 as u64) as u32;
    let mut v21131: u32 = (v21125 as u64 >> v21130) as u32;
    let mut v21132: u32 = ((v21131 as u64) << 1 as u64)
        as u32;
    let mut v21133: u32 = (v21132 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v21134: u32 = (v21131 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v21135: u32 = (v21134 as u64).wrapping_sub(v21133 as u64)
        as u32;
    let mut v21136: u32 = (v21135 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v21137: u32 = (v21127 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v21138: u32 = (v21137 as u64 | v21136 as u64) as u32;
    let mut v21139: u32 = ((v21138 as u64) << 1 as u64)
        as u32;
    let mut v21140: u32 = (v21139 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v21141: u32 = (v21138 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v21142: u32 = (v21141 as u64).wrapping_sub(v21140 as u64)
        as u32;
    let mut v21143: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v21144: u64 = v21143 ^ (*s).v14059;
    let mut v21145: u32 = v21144 as u32;
    let mut v21146: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21147: u64 = v21101.wrapping_add(v21146);
    let mut v21148: u64 = profile_read((*s).ctx, v21147, 1 as u64);
    let mut v21149: u32 = (v21142 as u64 ^ v21145 as u64) as u32;
    let mut v21150: u32 = (v21149 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v21151: u64 = v21150 as u64;
    let mut v21152: u64 = v21148 << 2 as u64;
    let mut v21153: u64 = v21152 & 1020 as u64 as u64;
    let mut v21154: u64 = v21153.wrapping_add(v21146);
    profile_write((*s).ctx, v21154, 4 as u64, v21151);
    let mut v21156: u64 = (*s)
        .v14058
        .wrapping_add(928 as u64 as u64);
    let mut v21157: u64 = profile_read((*s).ctx, v21156, 4 as u64);
    let mut v21158: u64 = v21157 ^ (*s).v14157;
    let mut v21159: u32 = v21158 as u32;
    let mut v21160: u32 = (v21159 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v21161: u64 = v21160 as u64;
    let mut v21162: u64 = v21021
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v21162);
    let mut v21164: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v21165: u32 = (v21027 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v21166: u64 = v21101.wrapping_add(v21164);
    profile_write((*s).ctx, v21166, 4 as u64, v21161);
    let mut v21168: u64 = v21165 as i32 as u64;
    let mut v21169: u64 = v21168 << 2 as u64;
    let mut v21170: u64 = v21169.wrapping_add((*s).v61);
    let mut v21171: u64 = profile_read((*s).ctx, v21170, 4 as u64);
    let mut v21172: u64 = v21171
        & 4294967295 as u64 as u64;
    let mut v21173: u8 = ((v21172 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v21173 != 0 {
        return 67 as u32
    } else {
        (*s).v68 = 181434 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_67(mut s: *mut forward_state) -> u32 {
    let mut v21175: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v21176: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v21177: u32 = v21176 as u32;
    let mut v21178: u32 = (v21177 as u64
        & 47 as u64 as u64) as u32;
    let mut v21179: u32 = ((v21177 as u64) << 1 as u64)
        as u32;
    let mut v21180: u32 = (v21179 as u64
        & 26 as u64 as u64) as u32;
    let mut v21181: u32 = v21175 as u32;
    let mut v21182: u32 = (v21181 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v21183: u32 = (v21178 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v21184: u32 = (v21183 as u64).wrapping_sub(v21180 as u64)
        as u32;
    let mut v21185: u64 = v21182 as i32 as u64;
    let mut v21186: u32 = (v21184 as u64 >> 1 as u64)
        as u32;
    let mut v21187: u32 = (v21186 as u64
        & 127 as u64 as u64) as u32;
    let mut v21188: u32 = (v21187 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v21189: u32 = ((v21188 as u64) << 1 as u64)
        as u32;
    let mut v21190: u32 = (v21189 as u64
        & 96 as u64 as u64) as u32;
    let mut v21191: u32 = (v21188 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v21192: u32 = (v21191 as u64).wrapping_sub(v21190 as u64)
        as u32;
    let mut v21193: u32 = (v21192 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v21194: u32 = ((v21193 as u64) << 1 as u64)
        as u32;
    let mut v21195: u32 = (v21194 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v21196: u32 = (v21193 as u64).wrapping_sub(v21195 as u64)
        as u32;
    let mut v21197: u32 = (v21196 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v21198: u32 = (v21197 as u64
        ^ 428247106 as u64 as u64) as u32;
    let mut v21199: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v21200: u32 = v21199 as u32;
    let mut v21201: u32 = (v21198 as u64 & v21200 as u64) as u32;
    let mut v21202: u32 = ((v21201 as u64) << 1 as u64)
        as u32;
    let mut v21203: u32 = (v21202 as u64
        & 206 as u64 as u64) as u32;
    let mut v21204: u32 = (v21201 as u64).wrapping_sub(v21203 as u64)
        as u32;
    let mut v21205: u8 = v21204 as u8;
    let mut v21206: u8 = (v21205 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v21207: u8 = (v21206 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v21208: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v21209: u8 = v21208 as u8;
    let mut v21210: u8 = (v21209 as u64
        & 31 as u64 as u64) as u8;
    let mut v21211: u8 = (v21207 as u64 >> v21210 as i32)
        as u8;
    let mut v21212: u64 = v21185 << 3 as u64;
    let mut v21213: u64 = v21212.wrapping_add((*s).v84);
    let mut v21214: u64 = profile_read((*s).ctx, v21213, 8 as u64);
    let mut v21215: u8 = ((v21211 as u64) << 1 as u64)
        as u8;
    let mut v21216: u8 = v21197 as u8;
    let mut v21217: u8 = (v21216 as u64
        ^ 66 as u64 as u64) as u8;
    let mut v21218: u8 = (v21215 as u64
        & 20 as u64 as u64) as u8;
    let mut v21219: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v21220: u8 = v21219 as u8;
    let mut v21221: u8 = (v21220 as u64
        & 31 as u64 as u64) as u8;
    let mut v21222: u8 = ((v21217 as u64) << v21221 as i32)
        as u8;
    let mut v21223: u8 = ((v21222 as u64) << 1 as u64)
        as u8;
    let mut v21224: u8 = (v21223 as u64
        & 100 as u64 as u64) as u8;
    let mut v21225: u64 = v21214
        .wrapping_add(18446744072017982218 as u64 as u64);
    let mut v21226: u64 = profile_read((*s).ctx, v21225, 4 as u64);
    let mut v21227: u32 = v21226 as u32;
    let mut v21228: u32 = (v21227 as u64
        ^ 2885863580 as u64 as u64) as u32;
    let mut v21229: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v21230: u32 = v21229 as u32;
    let mut v21231: u32 = (v21228 as u64 & v21230 as u64) as u32;
    let mut v21232: u32 = ((v21231 as u64) << 1 as u64)
        as u32;
    let mut v21233: u32 = (v21232 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v21234: u32 = (v21231 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v21235: u32 = (v21234 as u64).wrapping_sub(v21233 as u64)
        as u32;
    let mut v21236: u8 = (v21211 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v21237: u8 = (v21236 as u64).wrapping_sub(v21218 as u64)
        as u8;
    let mut v21238: u8 = (v21222 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v21239: u8 = (v21238 as u64).wrapping_sub(v21224 as u64)
        as u8;
    let mut v21240: u32 = (v21235 as u64 >> 1 as u64)
        as u32;
    let mut v21241: u8 = (v21239 as u64 ^ v21237 as u64) as u8;
    let mut v21242: u8 = (v21241 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v21243: u8 = (v21242 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v21244: u32 = v21243 as u32;
    let mut v21245: u64 = v21243 as u64;
    let mut v21246: u32 = (v21244 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v21247: u32 = ((v21244 as u64) << 1 as u64)
        as u32;
    let mut v21248: u32 = (v21247 as u64
        & 500 as u64 as u64) as u32;
    let mut v21249: u32 = (v21246 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v21250: u32 = (v21249 as u64).wrapping_add(v21248 as u64)
        as u32;
    let mut v21251: u64 = v21250 as u64;
    let mut v21252: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21253: u32 = (v21240 as u64 ^ v21227 as u64) as u32;
    let mut v21254: u32 = (v21253 as u64
        ^ 2724497140 as u64 as u64) as u32;
    let mut v21255: u64 = v21245 << 2 as u64;
    let mut v21256: u64 = v21255.wrapping_add(v21252);
    profile_write((*s).ctx, v21256, 4 as u64, v21251);
    let mut v21258: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v21259: u32 = v21258 as u32;
    let mut v21260: u32 = (v21254 as u64 & v21259 as u64) as u32;
    let mut v21261: u32 = ((v21260 as u64) << 1 as u64)
        as u32;
    let mut v21262: u32 = (v21261 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v21263: u32 = (v21260 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v21264: u32 = (v21263 as u64).wrapping_sub(v21262 as u64)
        as u32;
    let mut v21265: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v21266: u32 = v21265 as u32;
    let mut v21267: u32 = (v21254 as u64 & v21266 as u64) as u32;
    let mut v21268: u32 = ((v21267 as u64) << 1 as u64)
        as u32;
    let mut v21269: u32 = (v21268 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v21270: u32 = (v21267 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v21271: u32 = (v21270 as u64).wrapping_sub(v21269 as u64)
        as u32;
    let mut v21272: u32 = (v21264 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v21273: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v21274: u32 = v21273 as u32;
    let mut v21275: u32 = (v21274 as u64
        & 31 as u64 as u64) as u32;
    let mut v21276: u32 = ((v21272 as u64) << v21275) as u32;
    let mut v21277: u32 = ((v21276 as u64) << 1 as u64)
        as u32;
    let mut v21278: u32 = (v21277 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v21279: u32 = (v21271 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v21280: u32 = (v21276 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v21281: u32 = (v21280 as u64).wrapping_sub(v21278 as u64)
        as u32;
    let mut v21282: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v21283: u32 = v21282 as u32;
    let mut v21284: u32 = (v21283 as u64
        & 31 as u64 as u64) as u32;
    let mut v21285: u32 = (v21279 as u64 >> v21284) as u32;
    let mut v21286: u32 = ((v21285 as u64) << 1 as u64)
        as u32;
    let mut v21287: u32 = (v21286 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v21288: u32 = (v21285 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v21289: u32 = (v21288 as u64).wrapping_sub(v21287 as u64)
        as u32;
    let mut v21290: u32 = (v21289 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v21291: u32 = (v21281 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v21292: u32 = (v21291 as u64 | v21290 as u64) as u32;
    let mut v21293: u32 = ((v21292 as u64) << 1 as u64)
        as u32;
    let mut v21294: u32 = (v21293 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v21295: u32 = (v21292 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v21296: u32 = (v21295 as u64).wrapping_sub(v21294 as u64)
        as u32;
    let mut v21297: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v21298: u64 = v21297 ^ (*s).v14059;
    let mut v21299: u32 = v21298 as u32;
    let mut v21300: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21301: u64 = v21255.wrapping_add(v21300);
    let mut v21302: u64 = profile_read((*s).ctx, v21301, 1 as u64);
    let mut v21303: u32 = (v21296 as u64 ^ v21299 as u64) as u32;
    let mut v21304: u32 = (v21303 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v21305: u64 = v21304 as u64;
    let mut v21306: u64 = v21302 << 2 as u64;
    let mut v21307: u64 = v21306 & 1020 as u64 as u64;
    let mut v21308: u64 = v21307.wrapping_add(v21300);
    profile_write((*s).ctx, v21308, 4 as u64, v21305);
    let mut v21310: u64 = (*s)
        .v14058
        .wrapping_add(932 as u64 as u64);
    let mut v21311: u64 = profile_read((*s).ctx, v21310, 4 as u64);
    let mut v21312: u64 = v21311 ^ (*s).v14157;
    let mut v21313: u32 = v21312 as u32;
    let mut v21314: u32 = (v21313 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v21315: u64 = v21314 as u64;
    let mut v21316: u64 = v21175
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v21316);
    let mut v21318: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v21319: u32 = (v21181 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v21320: u64 = v21255.wrapping_add(v21318);
    profile_write((*s).ctx, v21320, 4 as u64, v21315);
    let mut v21322: u64 = v21319 as i32 as u64;
    let mut v21323: u64 = v21322 << 2 as u64;
    let mut v21324: u64 = v21323.wrapping_add((*s).v61);
    let mut v21325: u64 = profile_read((*s).ctx, v21324, 4 as u64);
    let mut v21326: u64 = v21325
        & 4294967295 as u64 as u64;
    let mut v21327: u8 = ((v21326 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v21327 != 0 {
        return 68 as u32
    } else {
        (*s).v68 = 181586 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_68(mut s: *mut forward_state) -> u32 {
    let mut v21329: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v21330: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v21331: u32 = v21330 as u32;
    let mut v21332: u32 = v21329 as u32;
    let mut v21333: u32 = (v21332 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v21334: u64 = v21333 as i32 as u64;
    let mut v21335: u32 = (v21331 as u64 >> 1 as u64)
        as u32;
    let mut v21336: u32 = (v21335 as u64
        & 24 as u64 as u64) as u32;
    let mut v21337: u32 = (v21336 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v21338: u32 = ((v21337 as u64) << 1 as u64)
        as u32;
    let mut v21339: u32 = (v21338 as u64
        & 96 as u64 as u64) as u32;
    let mut v21340: u32 = (v21337 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v21341: u32 = (v21340 as u64).wrapping_sub(v21339 as u64)
        as u32;
    let mut v21342: u32 = (v21341 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v21343: u32 = ((v21342 as u64) << 1 as u64)
        as u32;
    let mut v21344: u32 = (v21343 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v21345: u32 = (v21342 as u64).wrapping_sub(v21344 as u64)
        as u32;
    let mut v21346: u32 = (v21345 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v21347: u32 = (v21346 as u64
        ^ 428247133 as u64 as u64) as u32;
    let mut v21348: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v21349: u32 = v21348 as u32;
    let mut v21350: u32 = (v21347 as u64 & v21349 as u64) as u32;
    let mut v21351: u32 = ((v21350 as u64) << 1 as u64)
        as u32;
    let mut v21352: u32 = (v21351 as u64
        & 206 as u64 as u64) as u32;
    let mut v21353: u32 = (v21350 as u64).wrapping_sub(v21352 as u64)
        as u32;
    let mut v21354: u8 = v21353 as u8;
    let mut v21355: u8 = (v21354 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v21356: u8 = (v21355 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v21357: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v21358: u8 = v21357 as u8;
    let mut v21359: u8 = (v21358 as u64
        & 31 as u64 as u64) as u8;
    let mut v21360: u8 = (v21356 as u64 >> v21359 as i32)
        as u8;
    let mut v21361: u64 = v21334 << 3 as u64;
    let mut v21362: u64 = v21361.wrapping_add((*s).v84);
    let mut v21363: u64 = profile_read((*s).ctx, v21362, 8 as u64);
    let mut v21364: u8 = ((v21360 as u64) << 1 as u64)
        as u8;
    let mut v21365: u8 = v21346 as u8;
    let mut v21366: u8 = (v21365 as u64
        ^ 93 as u64 as u64) as u8;
    let mut v21367: u8 = (v21364 as u64
        & 20 as u64 as u64) as u8;
    let mut v21368: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v21369: u8 = v21368 as u8;
    let mut v21370: u8 = (v21369 as u64
        & 31 as u64 as u64) as u8;
    let mut v21371: u8 = ((v21366 as u64) << v21370 as i32)
        as u8;
    let mut v21372: u8 = ((v21371 as u64) << 1 as u64)
        as u8;
    let mut v21373: u8 = (v21372 as u64
        & 100 as u64 as u64) as u8;
    let mut v21374: u64 = v21363
        .wrapping_add(18446744072017982342 as u64 as u64);
    let mut v21375: u64 = profile_read((*s).ctx, v21374, 4 as u64);
    let mut v21376: u32 = v21375 as u32;
    let mut v21377: u32 = (v21376 as u64
        ^ 2885863555 as u64 as u64) as u32;
    let mut v21378: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v21379: u32 = v21378 as u32;
    let mut v21380: u32 = (v21377 as u64 & v21379 as u64) as u32;
    let mut v21381: u32 = ((v21380 as u64) << 1 as u64)
        as u32;
    let mut v21382: u32 = (v21381 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v21383: u32 = (v21380 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v21384: u32 = (v21383 as u64).wrapping_sub(v21382 as u64)
        as u32;
    let mut v21385: u8 = (v21360 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v21386: u8 = (v21385 as u64).wrapping_sub(v21367 as u64)
        as u8;
    let mut v21387: u8 = (v21371 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v21388: u8 = (v21387 as u64).wrapping_sub(v21373 as u64)
        as u8;
    let mut v21389: u32 = (v21384 as u64 >> 1 as u64)
        as u32;
    let mut v21390: u8 = (v21388 as u64 ^ v21386 as u64) as u8;
    let mut v21391: u8 = (v21390 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v21392: u8 = (v21391 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v21393: u32 = v21392 as u32;
    let mut v21394: u64 = v21392 as u64;
    let mut v21395: u32 = (v21393 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v21396: u32 = ((v21393 as u64) << 1 as u64)
        as u32;
    let mut v21397: u32 = (v21396 as u64
        & 500 as u64 as u64) as u32;
    let mut v21398: u32 = (v21395 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v21399: u32 = (v21398 as u64).wrapping_add(v21397 as u64)
        as u32;
    let mut v21400: u64 = v21399 as u64;
    let mut v21401: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21402: u32 = (v21389 as u64 ^ v21376 as u64) as u32;
    let mut v21403: u32 = (v21402 as u64
        ^ 2724497131 as u64 as u64) as u32;
    let mut v21404: u64 = v21394 << 2 as u64;
    let mut v21405: u64 = v21404.wrapping_add(v21401);
    profile_write((*s).ctx, v21405, 4 as u64, v21400);
    let mut v21407: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v21408: u32 = v21407 as u32;
    let mut v21409: u32 = (v21403 as u64 & v21408 as u64) as u32;
    let mut v21410: u32 = ((v21409 as u64) << 1 as u64)
        as u32;
    let mut v21411: u32 = (v21410 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v21412: u32 = (v21409 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v21413: u32 = (v21412 as u64).wrapping_sub(v21411 as u64)
        as u32;
    let mut v21414: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v21415: u32 = v21414 as u32;
    let mut v21416: u32 = (v21403 as u64 & v21415 as u64) as u32;
    let mut v21417: u32 = ((v21416 as u64) << 1 as u64)
        as u32;
    let mut v21418: u32 = (v21417 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v21419: u32 = (v21416 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v21420: u32 = (v21419 as u64).wrapping_sub(v21418 as u64)
        as u32;
    let mut v21421: u32 = (v21413 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v21422: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v21423: u32 = v21422 as u32;
    let mut v21424: u32 = (v21423 as u64
        & 31 as u64 as u64) as u32;
    let mut v21425: u32 = ((v21421 as u64) << v21424) as u32;
    let mut v21426: u32 = ((v21425 as u64) << 1 as u64)
        as u32;
    let mut v21427: u32 = (v21426 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v21428: u32 = (v21420 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v21429: u32 = (v21425 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v21430: u32 = (v21429 as u64).wrapping_sub(v21427 as u64)
        as u32;
    let mut v21431: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v21432: u32 = v21431 as u32;
    let mut v21433: u32 = (v21432 as u64
        & 31 as u64 as u64) as u32;
    let mut v21434: u32 = (v21428 as u64 >> v21433) as u32;
    let mut v21435: u32 = ((v21434 as u64) << 1 as u64)
        as u32;
    let mut v21436: u32 = (v21435 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v21437: u32 = (v21434 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v21438: u32 = (v21437 as u64).wrapping_sub(v21436 as u64)
        as u32;
    let mut v21439: u32 = (v21438 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v21440: u32 = (v21430 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v21441: u32 = (v21440 as u64 | v21439 as u64) as u32;
    let mut v21442: u32 = ((v21441 as u64) << 1 as u64)
        as u32;
    let mut v21443: u32 = (v21442 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v21444: u32 = (v21441 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v21445: u32 = (v21444 as u64).wrapping_sub(v21443 as u64)
        as u32;
    let mut v21446: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v21447: u64 = v21446 ^ (*s).v14059;
    let mut v21448: u32 = v21447 as u32;
    let mut v21449: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21450: u64 = v21404.wrapping_add(v21449);
    let mut v21451: u64 = profile_read((*s).ctx, v21450, 1 as u64);
    let mut v21452: u32 = (v21445 as u64 ^ v21448 as u64) as u32;
    let mut v21453: u32 = (v21452 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v21454: u64 = v21453 as u64;
    let mut v21455: u64 = v21451 << 2 as u64;
    let mut v21456: u64 = v21455 & 1020 as u64 as u64;
    let mut v21457: u64 = v21456.wrapping_add(v21449);
    profile_write((*s).ctx, v21457, 4 as u64, v21454);
    let mut v21459: u64 = (*s)
        .v14058
        .wrapping_add(984 as u64 as u64);
    let mut v21460: u64 = profile_read((*s).ctx, v21459, 4 as u64);
    let mut v21461: u64 = v21460 ^ (*s).v14157;
    let mut v21462: u32 = v21461 as u32;
    let mut v21463: u32 = (v21462 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v21464: u64 = v21463 as u64;
    let mut v21465: u64 = v21329
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v21465);
    let mut v21467: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v21468: u32 = (v21332 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v21469: u64 = v21404.wrapping_add(v21467);
    profile_write((*s).ctx, v21469, 4 as u64, v21464);
    let mut v21471: u64 = v21468 as i32 as u64;
    let mut v21472: u64 = v21471 << 2 as u64;
    let mut v21473: u64 = v21472.wrapping_add((*s).v61);
    let mut v21474: u64 = profile_read((*s).ctx, v21473, 4 as u64);
    let mut v21475: u64 = v21474
        & 4294967295 as u64 as u64;
    let mut v21476: u8 = ((v21475 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v21476 != 0 {
        return 69 as u32
    } else {
        (*s).v68 = 181738 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_69(mut s: *mut forward_state) -> u32 {
    let mut v21478: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v21479: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v21480: u32 = v21479 as u32;
    let mut v21481: u32 = (v21480 as u64
        & 49 as u64 as u64) as u32;
    let mut v21482: u32 = ((v21480 as u64) << 1 as u64)
        as u32;
    let mut v21483: u32 = (v21482 as u64
        & 2 as u64 as u64) as u32;
    let mut v21484: u32 = v21478 as u32;
    let mut v21485: u32 = (v21484 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v21486: u32 = (v21481 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v21487: u32 = (v21486 as u64).wrapping_sub(v21483 as u64)
        as u32;
    let mut v21488: u64 = v21485 as i32 as u64;
    let mut v21489: u32 = (v21487 as u64 >> 1 as u64)
        as u32;
    let mut v21490: u32 = (v21489 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v21491: u32 = ((v21490 as u64) << 1 as u64)
        as u32;
    let mut v21492: u32 = (v21491 as u64
        & 96 as u64 as u64) as u32;
    let mut v21493: u32 = (v21490 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v21494: u32 = (v21493 as u64).wrapping_sub(v21492 as u64)
        as u32;
    let mut v21495: u32 = (v21494 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v21496: u32 = ((v21495 as u64) << 1 as u64)
        as u32;
    let mut v21497: u32 = (v21496 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v21498: u32 = (v21495 as u64).wrapping_sub(v21497 as u64)
        as u32;
    let mut v21499: u32 = (v21498 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v21500: u32 = (v21499 as u64
        ^ 428247132 as u64 as u64) as u32;
    let mut v21501: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v21502: u32 = v21501 as u32;
    let mut v21503: u32 = (v21500 as u64 & v21502 as u64) as u32;
    let mut v21504: u32 = ((v21503 as u64) << 1 as u64)
        as u32;
    let mut v21505: u32 = (v21504 as u64
        & 206 as u64 as u64) as u32;
    let mut v21506: u32 = (v21503 as u64).wrapping_sub(v21505 as u64)
        as u32;
    let mut v21507: u8 = v21506 as u8;
    let mut v21508: u8 = (v21507 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v21509: u8 = (v21508 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v21510: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v21511: u8 = v21510 as u8;
    let mut v21512: u8 = (v21511 as u64
        & 31 as u64 as u64) as u8;
    let mut v21513: u8 = (v21509 as u64 >> v21512 as i32)
        as u8;
    let mut v21514: u64 = v21488 << 3 as u64;
    let mut v21515: u64 = v21514.wrapping_add((*s).v84);
    let mut v21516: u64 = profile_read((*s).ctx, v21515, 8 as u64);
    let mut v21517: u8 = ((v21513 as u64) << 1 as u64)
        as u8;
    let mut v21518: u8 = v21499 as u8;
    let mut v21519: u8 = (v21518 as u64
        ^ 92 as u64 as u64) as u8;
    let mut v21520: u8 = (v21517 as u64
        & 20 as u64 as u64) as u8;
    let mut v21521: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v21522: u8 = v21521 as u8;
    let mut v21523: u8 = (v21522 as u64
        & 31 as u64 as u64) as u8;
    let mut v21524: u8 = ((v21519 as u64) << v21523 as i32)
        as u8;
    let mut v21525: u8 = ((v21524 as u64) << 1 as u64)
        as u8;
    let mut v21526: u8 = (v21525 as u64
        & 100 as u64 as u64) as u8;
    let mut v21527: u64 = v21516
        .wrapping_add(18446744072017982338 as u64 as u64);
    let mut v21528: u64 = profile_read((*s).ctx, v21527, 4 as u64);
    let mut v21529: u32 = v21528 as u32;
    let mut v21530: u32 = (v21529 as u64
        ^ 2885863554 as u64 as u64) as u32;
    let mut v21531: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v21532: u32 = v21531 as u32;
    let mut v21533: u32 = (v21530 as u64 & v21532 as u64) as u32;
    let mut v21534: u32 = ((v21533 as u64) << 1 as u64)
        as u32;
    let mut v21535: u32 = (v21534 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v21536: u32 = (v21533 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v21537: u32 = (v21536 as u64).wrapping_sub(v21535 as u64)
        as u32;
    let mut v21538: u8 = (v21513 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v21539: u8 = (v21538 as u64).wrapping_sub(v21520 as u64)
        as u8;
    let mut v21540: u8 = (v21524 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v21541: u8 = (v21540 as u64).wrapping_sub(v21526 as u64)
        as u8;
    let mut v21542: u32 = (v21537 as u64 >> 1 as u64)
        as u32;
    let mut v21543: u8 = (v21541 as u64 ^ v21539 as u64) as u8;
    let mut v21544: u8 = (v21543 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v21545: u8 = (v21544 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v21546: u32 = v21545 as u32;
    let mut v21547: u64 = v21545 as u64;
    let mut v21548: u32 = (v21546 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v21549: u32 = ((v21546 as u64) << 1 as u64)
        as u32;
    let mut v21550: u32 = (v21549 as u64
        & 500 as u64 as u64) as u32;
    let mut v21551: u32 = (v21548 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v21552: u32 = (v21551 as u64).wrapping_add(v21550 as u64)
        as u32;
    let mut v21553: u64 = v21552 as u64;
    let mut v21554: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21555: u32 = (v21542 as u64 ^ v21529 as u64) as u32;
    let mut v21556: u32 = (v21555 as u64
        ^ 2724497130 as u64 as u64) as u32;
    let mut v21557: u64 = v21547 << 2 as u64;
    let mut v21558: u64 = v21557.wrapping_add(v21554);
    profile_write((*s).ctx, v21558, 4 as u64, v21553);
    let mut v21560: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v21561: u32 = v21560 as u32;
    let mut v21562: u32 = (v21556 as u64 & v21561 as u64) as u32;
    let mut v21563: u32 = ((v21562 as u64) << 1 as u64)
        as u32;
    let mut v21564: u32 = (v21563 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v21565: u32 = (v21562 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v21566: u32 = (v21565 as u64).wrapping_sub(v21564 as u64)
        as u32;
    let mut v21567: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v21568: u32 = v21567 as u32;
    let mut v21569: u32 = (v21556 as u64 & v21568 as u64) as u32;
    let mut v21570: u32 = ((v21569 as u64) << 1 as u64)
        as u32;
    let mut v21571: u32 = (v21570 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v21572: u32 = (v21569 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v21573: u32 = (v21572 as u64).wrapping_sub(v21571 as u64)
        as u32;
    let mut v21574: u32 = (v21566 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v21575: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v21576: u32 = v21575 as u32;
    let mut v21577: u32 = (v21576 as u64
        & 31 as u64 as u64) as u32;
    let mut v21578: u32 = ((v21574 as u64) << v21577) as u32;
    let mut v21579: u32 = ((v21578 as u64) << 1 as u64)
        as u32;
    let mut v21580: u32 = (v21579 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v21581: u32 = (v21573 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v21582: u32 = (v21578 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v21583: u32 = (v21582 as u64).wrapping_sub(v21580 as u64)
        as u32;
    let mut v21584: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v21585: u32 = v21584 as u32;
    let mut v21586: u32 = (v21585 as u64
        & 31 as u64 as u64) as u32;
    let mut v21587: u32 = (v21581 as u64 >> v21586) as u32;
    let mut v21588: u32 = ((v21587 as u64) << 1 as u64)
        as u32;
    let mut v21589: u32 = (v21588 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v21590: u32 = (v21587 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v21591: u32 = (v21590 as u64).wrapping_sub(v21589 as u64)
        as u32;
    let mut v21592: u32 = (v21591 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v21593: u32 = (v21583 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v21594: u32 = (v21593 as u64 | v21592 as u64) as u32;
    let mut v21595: u32 = ((v21594 as u64) << 1 as u64)
        as u32;
    let mut v21596: u32 = (v21595 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v21597: u32 = (v21594 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v21598: u32 = (v21597 as u64).wrapping_sub(v21596 as u64)
        as u32;
    let mut v21599: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v21600: u64 = v21599 ^ (*s).v14059;
    let mut v21601: u32 = v21600 as u32;
    let mut v21602: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21603: u64 = v21557.wrapping_add(v21602);
    let mut v21604: u64 = profile_read((*s).ctx, v21603, 1 as u64);
    let mut v21605: u32 = (v21598 as u64 ^ v21601 as u64) as u32;
    let mut v21606: u32 = (v21605 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v21607: u64 = v21606 as u64;
    let mut v21608: u64 = v21604 << 2 as u64;
    let mut v21609: u64 = v21608 & 1020 as u64 as u64;
    let mut v21610: u64 = v21609.wrapping_add(v21602);
    profile_write((*s).ctx, v21610, 4 as u64, v21607);
    let mut v21612: u64 = (*s)
        .v14058
        .wrapping_add(988 as u64 as u64);
    let mut v21613: u64 = profile_read((*s).ctx, v21612, 4 as u64);
    let mut v21614: u64 = v21613 ^ (*s).v14157;
    let mut v21615: u32 = v21614 as u32;
    let mut v21616: u32 = (v21615 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v21617: u64 = v21616 as u64;
    let mut v21618: u64 = v21478
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v21618);
    let mut v21620: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v21621: u32 = (v21484 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v21622: u64 = v21557.wrapping_add(v21620);
    profile_write((*s).ctx, v21622, 4 as u64, v21617);
    let mut v21624: u64 = v21621 as i32 as u64;
    let mut v21625: u64 = v21624 << 2 as u64;
    let mut v21626: u64 = v21625.wrapping_add((*s).v61);
    let mut v21627: u64 = profile_read((*s).ctx, v21626, 4 as u64);
    let mut v21628: u64 = v21627
        & 4294967295 as u64 as u64;
    let mut v21629: u8 = ((v21628 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v21629 != 0 {
        return 70 as u32
    } else {
        (*s).v68 = 181890 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_70(mut s: *mut forward_state) -> u32 {
    let mut v21631: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v21632: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v21633: u32 = v21632 as u32;
    let mut v21634: u32 = v21631 as u32;
    let mut v21635: u32 = (v21634 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v21636: u64 = v21635 as i32 as u64;
    let mut v21637: u32 = (v21633 as u64 >> 1 as u64)
        as u32;
    let mut v21638: u32 = (v21637 as u64
        & 25 as u64 as u64) as u32;
    let mut v21639: u32 = (v21638 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v21640: u32 = ((v21639 as u64) << 1 as u64)
        as u32;
    let mut v21641: u32 = (v21640 as u64
        & 96 as u64 as u64) as u32;
    let mut v21642: u32 = (v21639 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v21643: u32 = (v21642 as u64).wrapping_sub(v21641 as u64)
        as u32;
    let mut v21644: u32 = (v21643 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v21645: u32 = ((v21644 as u64) << 1 as u64)
        as u32;
    let mut v21646: u32 = (v21645 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v21647: u32 = (v21644 as u64).wrapping_sub(v21646 as u64)
        as u32;
    let mut v21648: u32 = (v21647 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v21649: u32 = (v21648 as u64
        ^ 428247135 as u64 as u64) as u32;
    let mut v21650: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v21651: u32 = v21650 as u32;
    let mut v21652: u32 = (v21649 as u64 & v21651 as u64) as u32;
    let mut v21653: u32 = ((v21652 as u64) << 1 as u64)
        as u32;
    let mut v21654: u32 = (v21653 as u64
        & 206 as u64 as u64) as u32;
    let mut v21655: u32 = (v21652 as u64).wrapping_sub(v21654 as u64)
        as u32;
    let mut v21656: u8 = v21655 as u8;
    let mut v21657: u8 = (v21656 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v21658: u8 = (v21657 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v21659: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v21660: u8 = v21659 as u8;
    let mut v21661: u8 = (v21660 as u64
        & 31 as u64 as u64) as u8;
    let mut v21662: u8 = (v21658 as u64 >> v21661 as i32)
        as u8;
    let mut v21663: u64 = v21636 << 3 as u64;
    let mut v21664: u64 = v21663.wrapping_add((*s).v84);
    let mut v21665: u64 = profile_read((*s).ctx, v21664, 8 as u64);
    let mut v21666: u8 = ((v21662 as u64) << 1 as u64)
        as u8;
    let mut v21667: u8 = v21648 as u8;
    let mut v21668: u8 = (v21667 as u64
        ^ 95 as u64 as u64) as u8;
    let mut v21669: u8 = (v21666 as u64
        & 20 as u64 as u64) as u8;
    let mut v21670: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v21671: u8 = v21670 as u8;
    let mut v21672: u8 = (v21671 as u64
        & 31 as u64 as u64) as u8;
    let mut v21673: u8 = ((v21668 as u64) << v21672 as i32)
        as u8;
    let mut v21674: u8 = ((v21673 as u64) << 1 as u64)
        as u8;
    let mut v21675: u8 = (v21674 as u64
        & 100 as u64 as u64) as u8;
    let mut v21676: u64 = v21665
        .wrapping_add(18446744072017982334 as u64 as u64);
    let mut v21677: u64 = profile_read((*s).ctx, v21676, 4 as u64);
    let mut v21678: u32 = v21677 as u32;
    let mut v21679: u32 = (v21678 as u64
        ^ 2885863553 as u64 as u64) as u32;
    let mut v21680: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v21681: u32 = v21680 as u32;
    let mut v21682: u32 = (v21679 as u64 & v21681 as u64) as u32;
    let mut v21683: u32 = ((v21682 as u64) << 1 as u64)
        as u32;
    let mut v21684: u32 = (v21683 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v21685: u32 = (v21682 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v21686: u32 = (v21685 as u64).wrapping_sub(v21684 as u64)
        as u32;
    let mut v21687: u8 = (v21662 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v21688: u8 = (v21687 as u64).wrapping_sub(v21669 as u64)
        as u8;
    let mut v21689: u8 = (v21673 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v21690: u8 = (v21689 as u64).wrapping_sub(v21675 as u64)
        as u8;
    let mut v21691: u32 = (v21686 as u64 >> 1 as u64)
        as u32;
    let mut v21692: u8 = (v21690 as u64 ^ v21688 as u64) as u8;
    let mut v21693: u8 = (v21692 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v21694: u8 = (v21693 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v21695: u32 = v21694 as u32;
    let mut v21696: u64 = v21694 as u64;
    let mut v21697: u32 = (v21695 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v21698: u32 = ((v21695 as u64) << 1 as u64)
        as u32;
    let mut v21699: u32 = (v21698 as u64
        & 500 as u64 as u64) as u32;
    let mut v21700: u32 = (v21697 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v21701: u32 = (v21700 as u64).wrapping_add(v21699 as u64)
        as u32;
    let mut v21702: u64 = v21701 as u64;
    let mut v21703: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21704: u32 = (v21691 as u64 ^ v21678 as u64) as u32;
    let mut v21705: u32 = (v21704 as u64
        ^ 2724497129 as u64 as u64) as u32;
    let mut v21706: u64 = v21696 << 2 as u64;
    let mut v21707: u64 = v21706.wrapping_add(v21703);
    profile_write((*s).ctx, v21707, 4 as u64, v21702);
    let mut v21709: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v21710: u32 = v21709 as u32;
    let mut v21711: u32 = (v21705 as u64 & v21710 as u64) as u32;
    let mut v21712: u32 = ((v21711 as u64) << 1 as u64)
        as u32;
    let mut v21713: u32 = (v21712 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v21714: u32 = (v21711 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v21715: u32 = (v21714 as u64).wrapping_sub(v21713 as u64)
        as u32;
    let mut v21716: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v21717: u32 = v21716 as u32;
    let mut v21718: u32 = (v21705 as u64 & v21717 as u64) as u32;
    let mut v21719: u32 = ((v21718 as u64) << 1 as u64)
        as u32;
    let mut v21720: u32 = (v21719 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v21721: u32 = (v21718 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v21722: u32 = (v21721 as u64).wrapping_sub(v21720 as u64)
        as u32;
    let mut v21723: u32 = (v21715 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v21724: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v21725: u32 = v21724 as u32;
    let mut v21726: u32 = (v21725 as u64
        & 31 as u64 as u64) as u32;
    let mut v21727: u32 = ((v21723 as u64) << v21726) as u32;
    let mut v21728: u32 = ((v21727 as u64) << 1 as u64)
        as u32;
    let mut v21729: u32 = (v21728 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v21730: u32 = (v21722 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v21731: u32 = (v21727 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v21732: u32 = (v21731 as u64).wrapping_sub(v21729 as u64)
        as u32;
    let mut v21733: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v21734: u32 = v21733 as u32;
    let mut v21735: u32 = (v21734 as u64
        & 31 as u64 as u64) as u32;
    let mut v21736: u32 = (v21730 as u64 >> v21735) as u32;
    let mut v21737: u32 = ((v21736 as u64) << 1 as u64)
        as u32;
    let mut v21738: u32 = (v21737 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v21739: u32 = (v21736 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v21740: u32 = (v21739 as u64).wrapping_sub(v21738 as u64)
        as u32;
    let mut v21741: u32 = (v21740 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v21742: u32 = (v21732 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v21743: u32 = (v21742 as u64 | v21741 as u64) as u32;
    let mut v21744: u32 = ((v21743 as u64) << 1 as u64)
        as u32;
    let mut v21745: u32 = (v21744 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v21746: u32 = (v21743 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v21747: u32 = (v21746 as u64).wrapping_sub(v21745 as u64)
        as u32;
    let mut v21748: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v21749: u64 = v21748 ^ (*s).v14059;
    let mut v21750: u32 = v21749 as u32;
    let mut v21751: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21752: u64 = v21706.wrapping_add(v21751);
    let mut v21753: u64 = profile_read((*s).ctx, v21752, 1 as u64);
    let mut v21754: u32 = (v21747 as u64 ^ v21750 as u64) as u32;
    let mut v21755: u32 = (v21754 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v21756: u64 = v21755 as u64;
    let mut v21757: u64 = v21753 << 2 as u64;
    let mut v21758: u64 = v21757 & 1020 as u64 as u64;
    let mut v21759: u64 = v21758.wrapping_add(v21751);
    profile_write((*s).ctx, v21759, 4 as u64, v21756);
    let mut v21761: u64 = (*s)
        .v14058
        .wrapping_add(976 as u64 as u64);
    let mut v21762: u64 = profile_read((*s).ctx, v21761, 4 as u64);
    let mut v21763: u64 = v21762 ^ (*s).v14157;
    let mut v21764: u32 = v21763 as u32;
    let mut v21765: u32 = (v21764 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v21766: u64 = v21765 as u64;
    let mut v21767: u64 = v21631
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v21767);
    let mut v21769: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v21770: u32 = (v21634 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v21771: u64 = v21706.wrapping_add(v21769);
    profile_write((*s).ctx, v21771, 4 as u64, v21766);
    let mut v21773: u64 = v21770 as i32 as u64;
    let mut v21774: u64 = v21773 << 2 as u64;
    let mut v21775: u64 = v21774.wrapping_add((*s).v61);
    let mut v21776: u64 = profile_read((*s).ctx, v21775, 4 as u64);
    let mut v21777: u64 = v21776
        & 4294967295 as u64 as u64;
    let mut v21778: u8 = ((v21777 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v21778 != 0 {
        return 71 as u32
    } else {
        (*s).v68 = 182042 as u64 as u64;
        return 2 as u32;
    };
}
