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
pub(super) unsafe fn forward_block_179(mut s: *mut forward_state) -> u32 {
    let mut v38295: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v38296: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v38297: u32 = v38296 as u32;
    let mut v38298: u32 = (v38297 as u64
        & 159 as u64 as u64) as u32;
    let mut v38299: u32 = ((v38297 as u64) << 1 as u64)
        as u32;
    let mut v38300: u32 = (v38299 as u64
        & 26 as u64 as u64) as u32;
    let mut v38301: u32 = v38295 as u32;
    let mut v38302: u32 = (v38301 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v38303: u32 = (v38298 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v38304: u32 = (v38303 as u64).wrapping_sub(v38300 as u64)
        as u32;
    let mut v38305: u64 = v38302 as i32 as u64;
    let mut v38306: u32 = (v38304 as u64 >> 1 as u64)
        as u32;
    let mut v38307: u32 = (v38306 as u64
        & 127 as u64 as u64) as u32;
    let mut v38308: u32 = (v38307 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v38309: u32 = ((v38308 as u64) << 1 as u64)
        as u32;
    let mut v38310: u32 = (v38309 as u64
        & 96 as u64 as u64) as u32;
    let mut v38311: u32 = (v38308 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v38312: u32 = (v38311 as u64).wrapping_sub(v38310 as u64)
        as u32;
    let mut v38313: u32 = (v38312 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v38314: u32 = ((v38313 as u64) << 1 as u64)
        as u32;
    let mut v38315: u32 = (v38314 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v38316: u32 = (v38313 as u64).wrapping_sub(v38315 as u64)
        as u32;
    let mut v38317: u32 = (v38316 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v38318: u32 = (v38317 as u64
        ^ 428247282 as u64 as u64) as u32;
    let mut v38319: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v38320: u32 = v38319 as u32;
    let mut v38321: u32 = (v38318 as u64 & v38320 as u64) as u32;
    let mut v38322: u32 = ((v38321 as u64) << 1 as u64)
        as u32;
    let mut v38323: u32 = (v38322 as u64
        & 206 as u64 as u64) as u32;
    let mut v38324: u32 = (v38321 as u64).wrapping_sub(v38323 as u64)
        as u32;
    let mut v38325: u8 = v38324 as u8;
    let mut v38326: u8 = (v38325 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v38327: u8 = (v38326 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v38328: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v38329: u8 = v38328 as u8;
    let mut v38330: u8 = (v38329 as u64
        & 31 as u64 as u64) as u8;
    let mut v38331: u8 = (v38327 as u64 >> v38330 as i32)
        as u8;
    let mut v38332: u64 = v38305 << 3 as u64;
    let mut v38333: u64 = v38332.wrapping_add((*s).v84);
    let mut v38334: u64 = profile_read((*s).ctx, v38333, 8 as u64);
    let mut v38335: u8 = ((v38331 as u64) << 1 as u64)
        as u8;
    let mut v38336: u8 = v38317 as u8;
    let mut v38337: u8 = (v38336 as u64
        ^ 242 as u64 as u64) as u8;
    let mut v38338: u8 = (v38335 as u64
        & 20 as u64 as u64) as u8;
    let mut v38339: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v38340: u8 = v38339 as u8;
    let mut v38341: u8 = (v38340 as u64
        & 31 as u64 as u64) as u8;
    let mut v38342: u8 = ((v38337 as u64) << v38341 as i32)
        as u8;
    let mut v38343: u8 = ((v38342 as u64) << 1 as u64)
        as u8;
    let mut v38344: u8 = (v38343 as u64
        & 100 as u64 as u64) as u8;
    let mut v38345: u64 = v38334
        .wrapping_add(18446744072017982666 as u64 as u64);
    let mut v38346: u64 = profile_read((*s).ctx, v38345, 4 as u64);
    let mut v38347: u32 = v38346 as u32;
    let mut v38348: u32 = (v38347 as u64
        ^ 2885863468 as u64 as u64) as u32;
    let mut v38349: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v38350: u32 = v38349 as u32;
    let mut v38351: u32 = (v38348 as u64 & v38350 as u64) as u32;
    let mut v38352: u32 = ((v38351 as u64) << 1 as u64)
        as u32;
    let mut v38353: u32 = (v38352 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v38354: u32 = (v38351 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v38355: u32 = (v38354 as u64).wrapping_sub(v38353 as u64)
        as u32;
    let mut v38356: u8 = (v38331 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v38357: u8 = (v38356 as u64).wrapping_sub(v38338 as u64)
        as u8;
    let mut v38358: u8 = (v38342 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v38359: u8 = (v38358 as u64).wrapping_sub(v38344 as u64)
        as u8;
    let mut v38360: u32 = (v38355 as u64 >> 1 as u64)
        as u32;
    let mut v38361: u8 = (v38359 as u64 ^ v38357 as u64) as u8;
    let mut v38362: u8 = (v38361 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v38363: u8 = (v38362 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v38364: u32 = v38363 as u32;
    let mut v38365: u64 = v38363 as u64;
    let mut v38366: u32 = (v38364 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v38367: u32 = ((v38364 as u64) << 1 as u64)
        as u32;
    let mut v38368: u32 = (v38367 as u64
        & 500 as u64 as u64) as u32;
    let mut v38369: u32 = (v38366 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v38370: u32 = (v38369 as u64).wrapping_add(v38368 as u64)
        as u32;
    let mut v38371: u64 = v38370 as u64;
    let mut v38372: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38373: u32 = (v38360 as u64 ^ v38347 as u64) as u32;
    let mut v38374: u32 = (v38373 as u64
        ^ 2724496964 as u64 as u64) as u32;
    let mut v38375: u64 = v38365 << 2 as u64;
    let mut v38376: u64 = v38375.wrapping_add(v38372);
    profile_write((*s).ctx, v38376, 4 as u64, v38371);
    let mut v38378: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v38379: u32 = v38378 as u32;
    let mut v38380: u32 = (v38374 as u64 & v38379 as u64) as u32;
    let mut v38381: u32 = ((v38380 as u64) << 1 as u64)
        as u32;
    let mut v38382: u32 = (v38381 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v38383: u32 = (v38380 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v38384: u32 = (v38383 as u64).wrapping_sub(v38382 as u64)
        as u32;
    let mut v38385: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v38386: u32 = v38385 as u32;
    let mut v38387: u32 = (v38374 as u64 & v38386 as u64) as u32;
    let mut v38388: u32 = ((v38387 as u64) << 1 as u64)
        as u32;
    let mut v38389: u32 = (v38388 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v38390: u32 = (v38387 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v38391: u32 = (v38390 as u64).wrapping_sub(v38389 as u64)
        as u32;
    let mut v38392: u32 = (v38384 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v38393: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v38394: u32 = v38393 as u32;
    let mut v38395: u32 = (v38394 as u64
        & 31 as u64 as u64) as u32;
    let mut v38396: u32 = ((v38392 as u64) << v38395) as u32;
    let mut v38397: u32 = ((v38396 as u64) << 1 as u64)
        as u32;
    let mut v38398: u32 = (v38397 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v38399: u32 = (v38391 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v38400: u32 = (v38396 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v38401: u32 = (v38400 as u64).wrapping_sub(v38398 as u64)
        as u32;
    let mut v38402: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v38403: u32 = v38402 as u32;
    let mut v38404: u32 = (v38403 as u64
        & 31 as u64 as u64) as u32;
    let mut v38405: u32 = (v38399 as u64 >> v38404) as u32;
    let mut v38406: u32 = ((v38405 as u64) << 1 as u64)
        as u32;
    let mut v38407: u32 = (v38406 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v38408: u32 = (v38405 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v38409: u32 = (v38408 as u64).wrapping_sub(v38407 as u64)
        as u32;
    let mut v38410: u32 = (v38409 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v38411: u32 = (v38401 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v38412: u32 = (v38411 as u64 | v38410 as u64) as u32;
    let mut v38413: u32 = ((v38412 as u64) << 1 as u64)
        as u32;
    let mut v38414: u32 = (v38413 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v38415: u32 = (v38412 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v38416: u32 = (v38415 as u64).wrapping_sub(v38414 as u64)
        as u32;
    let mut v38417: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v38418: u64 = v38417 ^ (*s).v14059;
    let mut v38419: u32 = v38418 as u32;
    let mut v38420: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38421: u64 = v38375.wrapping_add(v38420);
    let mut v38422: u64 = profile_read((*s).ctx, v38421, 1 as u64);
    let mut v38423: u32 = (v38416 as u64 ^ v38419 as u64) as u32;
    let mut v38424: u32 = (v38423 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v38425: u64 = v38424 as u64;
    let mut v38426: u64 = v38422 << 2 as u64;
    let mut v38427: u64 = v38426 & 1020 as u64 as u64;
    let mut v38428: u64 = v38427.wrapping_add(v38420);
    profile_write((*s).ctx, v38428, 4 as u64, v38425);
    let mut v38430: u64 = (*s)
        .v14058
        .wrapping_add(356 as u64 as u64);
    let mut v38431: u64 = profile_read((*s).ctx, v38430, 4 as u64);
    let mut v38432: u64 = v38431 ^ (*s).v14157;
    let mut v38433: u32 = v38432 as u32;
    let mut v38434: u32 = (v38433 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v38435: u64 = v38434 as u64;
    let mut v38436: u64 = v38295
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v38436);
    let mut v38438: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v38439: u32 = (v38301 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v38440: u64 = v38375.wrapping_add(v38438);
    profile_write((*s).ctx, v38440, 4 as u64, v38435);
    let mut v38442: u64 = v38439 as i32 as u64;
    let mut v38443: u64 = v38442 << 2 as u64;
    let mut v38444: u64 = v38443.wrapping_add((*s).v61);
    let mut v38445: u64 = profile_read((*s).ctx, v38444, 4 as u64);
    let mut v38446: u64 = v38445
        & 4294967295 as u64 as u64;
    let mut v38447: u8 = ((v38446 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v38447 != 0 {
        return 180 as u32
    } else {
        (*s).v68 = 198610 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_180(mut s: *mut forward_state) -> u32 {
    let mut v38449: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v38450: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v38451: u32 = v38450 as u32;
    let mut v38452: u32 = v38449 as u32;
    let mut v38453: u32 = (v38452 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v38454: u64 = v38453 as i32 as u64;
    let mut v38455: u32 = (v38451 as u64 >> 1 as u64)
        as u32;
    let mut v38456: u32 = (v38455 as u64
        & 80 as u64 as u64) as u32;
    let mut v38457: u32 = ((v38456 as u64) << 1 as u64)
        as u32;
    let mut v38458: u32 = (v38457 as u64
        & 32 as u64 as u64) as u32;
    let mut v38459: u32 = (v38456 as u64).wrapping_sub(v38458 as u64)
        as u32;
    let mut v38460: u32 = (v38459 as u64)
        .wrapping_add(139225119 as u64 as u64) as u32;
    let mut v38461: u32 = (v38460 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v38462: u32 = ((v38461 as u64) << 1 as u64)
        as u32;
    let mut v38463: u32 = (v38462 as u64
        & 1073748672 as u64 as u64) as u32;
    let mut v38464: u32 = (v38461 as u64).wrapping_sub(v38463 as u64)
        as u32;
    let mut v38465: u32 = (v38464 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v38466: u32 = (v38465 as u64
        ^ 428247245 as u64 as u64) as u32;
    let mut v38467: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v38468: u32 = v38467 as u32;
    let mut v38469: u32 = (v38466 as u64 & v38468 as u64) as u32;
    let mut v38470: u32 = ((v38469 as u64) << 1 as u64)
        as u32;
    let mut v38471: u32 = (v38470 as u64
        & 206 as u64 as u64) as u32;
    let mut v38472: u32 = (v38469 as u64).wrapping_sub(v38471 as u64)
        as u32;
    let mut v38473: u8 = v38472 as u8;
    let mut v38474: u8 = (v38473 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v38475: u8 = (v38474 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v38476: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v38477: u8 = v38476 as u8;
    let mut v38478: u8 = (v38477 as u64
        & 31 as u64 as u64) as u8;
    let mut v38479: u8 = (v38475 as u64 >> v38478 as i32)
        as u8;
    let mut v38480: u64 = v38454 << 3 as u64;
    let mut v38481: u64 = v38480.wrapping_add((*s).v84);
    let mut v38482: u64 = profile_read((*s).ctx, v38481, 8 as u64);
    let mut v38483: u8 = ((v38479 as u64) << 1 as u64)
        as u8;
    let mut v38484: u8 = v38465 as u8;
    let mut v38485: u8 = (v38484 as u64
        ^ 205 as u64 as u64) as u8;
    let mut v38486: u8 = (v38483 as u64
        & 20 as u64 as u64) as u8;
    let mut v38487: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v38488: u8 = v38487 as u8;
    let mut v38489: u8 = (v38488 as u64
        & 31 as u64 as u64) as u8;
    let mut v38490: u8 = ((v38485 as u64) << v38489 as i32)
        as u8;
    let mut v38491: u8 = ((v38490 as u64) << 1 as u64)
        as u8;
    let mut v38492: u8 = (v38491 as u64
        & 100 as u64 as u64) as u8;
    let mut v38493: u64 = v38482
        .wrapping_add(18446744072017982790 as u64 as u64);
    let mut v38494: u64 = profile_read((*s).ctx, v38493, 4 as u64);
    let mut v38495: u32 = v38494 as u32;
    let mut v38496: u32 = (v38495 as u64
        ^ 2885863443 as u64 as u64) as u32;
    let mut v38497: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v38498: u32 = v38497 as u32;
    let mut v38499: u32 = (v38496 as u64 & v38498 as u64) as u32;
    let mut v38500: u32 = ((v38499 as u64) << 1 as u64)
        as u32;
    let mut v38501: u32 = (v38500 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v38502: u32 = (v38499 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v38503: u32 = (v38502 as u64).wrapping_sub(v38501 as u64)
        as u32;
    let mut v38504: u8 = (v38479 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v38505: u8 = (v38504 as u64).wrapping_sub(v38486 as u64)
        as u8;
    let mut v38506: u8 = (v38490 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v38507: u8 = (v38506 as u64).wrapping_sub(v38492 as u64)
        as u8;
    let mut v38508: u32 = (v38503 as u64 >> 1 as u64)
        as u32;
    let mut v38509: u8 = (v38507 as u64 ^ v38505 as u64) as u8;
    let mut v38510: u8 = (v38509 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v38511: u8 = (v38510 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v38512: u32 = v38511 as u32;
    let mut v38513: u64 = v38511 as u64;
    let mut v38514: u32 = (v38512 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v38515: u32 = ((v38512 as u64) << 1 as u64)
        as u32;
    let mut v38516: u32 = (v38515 as u64
        & 500 as u64 as u64) as u32;
    let mut v38517: u32 = (v38514 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v38518: u32 = (v38517 as u64).wrapping_add(v38516 as u64)
        as u32;
    let mut v38519: u64 = v38518 as u64;
    let mut v38520: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38521: u32 = (v38508 as u64 ^ v38495 as u64) as u32;
    let mut v38522: u32 = (v38521 as u64
        ^ 2724497019 as u64 as u64) as u32;
    let mut v38523: u64 = v38513 << 2 as u64;
    let mut v38524: u64 = v38523.wrapping_add(v38520);
    profile_write((*s).ctx, v38524, 4 as u64, v38519);
    let mut v38526: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v38527: u32 = v38526 as u32;
    let mut v38528: u32 = (v38522 as u64 & v38527 as u64) as u32;
    let mut v38529: u32 = ((v38528 as u64) << 1 as u64)
        as u32;
    let mut v38530: u32 = (v38529 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v38531: u32 = (v38528 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v38532: u32 = (v38531 as u64).wrapping_sub(v38530 as u64)
        as u32;
    let mut v38533: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v38534: u32 = v38533 as u32;
    let mut v38535: u32 = (v38522 as u64 & v38534 as u64) as u32;
    let mut v38536: u32 = ((v38535 as u64) << 1 as u64)
        as u32;
    let mut v38537: u32 = (v38536 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v38538: u32 = (v38535 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v38539: u32 = (v38538 as u64).wrapping_sub(v38537 as u64)
        as u32;
    let mut v38540: u32 = (v38532 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v38541: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v38542: u32 = v38541 as u32;
    let mut v38543: u32 = (v38542 as u64
        & 31 as u64 as u64) as u32;
    let mut v38544: u32 = ((v38540 as u64) << v38543) as u32;
    let mut v38545: u32 = ((v38544 as u64) << 1 as u64)
        as u32;
    let mut v38546: u32 = (v38545 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v38547: u32 = (v38539 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v38548: u32 = (v38544 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v38549: u32 = (v38548 as u64).wrapping_sub(v38546 as u64)
        as u32;
    let mut v38550: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v38551: u32 = v38550 as u32;
    let mut v38552: u32 = (v38551 as u64
        & 31 as u64 as u64) as u32;
    let mut v38553: u32 = (v38547 as u64 >> v38552) as u32;
    let mut v38554: u32 = ((v38553 as u64) << 1 as u64)
        as u32;
    let mut v38555: u32 = (v38554 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v38556: u32 = (v38553 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v38557: u32 = (v38556 as u64).wrapping_sub(v38555 as u64)
        as u32;
    let mut v38558: u32 = (v38557 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v38559: u32 = (v38549 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v38560: u32 = (v38559 as u64 | v38558 as u64) as u32;
    let mut v38561: u32 = ((v38560 as u64) << 1 as u64)
        as u32;
    let mut v38562: u32 = (v38561 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v38563: u32 = (v38560 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v38564: u32 = (v38563 as u64).wrapping_sub(v38562 as u64)
        as u32;
    let mut v38565: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v38566: u64 = v38565 ^ (*s).v14059;
    let mut v38567: u32 = v38566 as u32;
    let mut v38568: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38569: u64 = v38523.wrapping_add(v38568);
    let mut v38570: u64 = profile_read((*s).ctx, v38569, 1 as u64);
    let mut v38571: u32 = (v38564 as u64 ^ v38567 as u64) as u32;
    let mut v38572: u32 = (v38571 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v38573: u64 = v38572 as u64;
    let mut v38574: u64 = v38570 << 2 as u64;
    let mut v38575: u64 = v38574 & 1020 as u64 as u64;
    let mut v38576: u64 = v38575.wrapping_add(v38568);
    profile_write((*s).ctx, v38576, 4 as u64, v38573);
    let mut v38578: u64 = (*s)
        .v14058
        .wrapping_add(408 as u64 as u64);
    let mut v38579: u64 = profile_read((*s).ctx, v38578, 4 as u64);
    let mut v38580: u64 = v38579 ^ (*s).v14157;
    let mut v38581: u32 = v38580 as u32;
    let mut v38582: u32 = (v38581 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v38583: u64 = v38582 as u64;
    let mut v38584: u64 = v38449
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v38584);
    let mut v38586: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v38587: u32 = (v38452 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v38588: u64 = v38523.wrapping_add(v38586);
    profile_write((*s).ctx, v38588, 4 as u64, v38583);
    let mut v38590: u64 = v38587 as i32 as u64;
    let mut v38591: u64 = v38590 << 2 as u64;
    let mut v38592: u64 = v38591.wrapping_add((*s).v61);
    let mut v38593: u64 = profile_read((*s).ctx, v38592, 4 as u64);
    let mut v38594: u64 = v38593
        & 4294967295 as u64 as u64;
    let mut v38595: u8 = ((v38594 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v38595 != 0 {
        return 181 as u32
    } else {
        (*s).v68 = 198762 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_181(mut s: *mut forward_state) -> u32 {
    let mut v38597: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v38598: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v38599: u32 = v38598 as u32;
    let mut v38600: u32 = (v38599 as u64
        & 161 as u64 as u64) as u32;
    let mut v38601: u32 = ((v38599 as u64) << 1 as u64)
        as u32;
    let mut v38602: u32 = (v38601 as u64
        & 2 as u64 as u64) as u32;
    let mut v38603: u32 = v38597 as u32;
    let mut v38604: u32 = (v38603 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v38605: u32 = (v38600 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v38606: u32 = (v38605 as u64).wrapping_sub(v38602 as u64)
        as u32;
    let mut v38607: u64 = v38604 as i32 as u64;
    let mut v38608: u32 = (v38606 as u64 >> 1 as u64)
        as u32;
    let mut v38609: u32 = (v38608 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v38610: u32 = ((v38609 as u64) << 1 as u64)
        as u32;
    let mut v38611: u32 = (v38610 as u64
        & 96 as u64 as u64) as u32;
    let mut v38612: u32 = (v38609 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v38613: u32 = (v38612 as u64).wrapping_sub(v38611 as u64)
        as u32;
    let mut v38614: u32 = (v38613 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v38615: u32 = ((v38614 as u64) << 1 as u64)
        as u32;
    let mut v38616: u32 = (v38615 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v38617: u32 = (v38614 as u64).wrapping_sub(v38616 as u64)
        as u32;
    let mut v38618: u32 = (v38617 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v38619: u32 = (v38618 as u64
        ^ 428247244 as u64 as u64) as u32;
    let mut v38620: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v38621: u32 = v38620 as u32;
    let mut v38622: u32 = (v38619 as u64 & v38621 as u64) as u32;
    let mut v38623: u32 = ((v38622 as u64) << 1 as u64)
        as u32;
    let mut v38624: u32 = (v38623 as u64
        & 206 as u64 as u64) as u32;
    let mut v38625: u32 = (v38622 as u64).wrapping_sub(v38624 as u64)
        as u32;
    let mut v38626: u8 = v38625 as u8;
    let mut v38627: u8 = (v38626 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v38628: u8 = (v38627 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v38629: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v38630: u8 = v38629 as u8;
    let mut v38631: u8 = (v38630 as u64
        & 31 as u64 as u64) as u8;
    let mut v38632: u8 = (v38628 as u64 >> v38631 as i32)
        as u8;
    let mut v38633: u64 = v38607 << 3 as u64;
    let mut v38634: u64 = v38633.wrapping_add((*s).v84);
    let mut v38635: u64 = profile_read((*s).ctx, v38634, 8 as u64);
    let mut v38636: u8 = ((v38632 as u64) << 1 as u64)
        as u8;
    let mut v38637: u8 = v38618 as u8;
    let mut v38638: u8 = (v38637 as u64
        ^ 204 as u64 as u64) as u8;
    let mut v38639: u8 = (v38636 as u64
        & 20 as u64 as u64) as u8;
    let mut v38640: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v38641: u8 = v38640 as u8;
    let mut v38642: u8 = (v38641 as u64
        & 31 as u64 as u64) as u8;
    let mut v38643: u8 = ((v38638 as u64) << v38642 as i32)
        as u8;
    let mut v38644: u8 = ((v38643 as u64) << 1 as u64)
        as u8;
    let mut v38645: u8 = (v38644 as u64
        & 100 as u64 as u64) as u8;
    let mut v38646: u64 = v38635
        .wrapping_add(18446744072017982786 as u64 as u64);
    let mut v38647: u64 = profile_read((*s).ctx, v38646, 4 as u64);
    let mut v38648: u32 = v38647 as u32;
    let mut v38649: u32 = (v38648 as u64
        ^ 2885863442 as u64 as u64) as u32;
    let mut v38650: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v38651: u32 = v38650 as u32;
    let mut v38652: u32 = (v38649 as u64 & v38651 as u64) as u32;
    let mut v38653: u32 = ((v38652 as u64) << 1 as u64)
        as u32;
    let mut v38654: u32 = (v38653 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v38655: u32 = (v38652 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v38656: u32 = (v38655 as u64).wrapping_sub(v38654 as u64)
        as u32;
    let mut v38657: u8 = (v38632 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v38658: u8 = (v38657 as u64).wrapping_sub(v38639 as u64)
        as u8;
    let mut v38659: u8 = (v38643 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v38660: u8 = (v38659 as u64).wrapping_sub(v38645 as u64)
        as u8;
    let mut v38661: u32 = (v38656 as u64 >> 1 as u64)
        as u32;
    let mut v38662: u8 = (v38660 as u64 ^ v38658 as u64) as u8;
    let mut v38663: u8 = (v38662 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v38664: u8 = (v38663 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v38665: u32 = v38664 as u32;
    let mut v38666: u64 = v38664 as u64;
    let mut v38667: u32 = (v38665 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v38668: u32 = ((v38665 as u64) << 1 as u64)
        as u32;
    let mut v38669: u32 = (v38668 as u64
        & 500 as u64 as u64) as u32;
    let mut v38670: u32 = (v38667 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v38671: u32 = (v38670 as u64).wrapping_add(v38669 as u64)
        as u32;
    let mut v38672: u64 = v38671 as u64;
    let mut v38673: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38674: u32 = (v38661 as u64 ^ v38648 as u64) as u32;
    let mut v38675: u32 = (v38674 as u64
        ^ 2724497018 as u64 as u64) as u32;
    let mut v38676: u64 = v38666 << 2 as u64;
    let mut v38677: u64 = v38676.wrapping_add(v38673);
    profile_write((*s).ctx, v38677, 4 as u64, v38672);
    let mut v38679: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v38680: u32 = v38679 as u32;
    let mut v38681: u32 = (v38675 as u64 & v38680 as u64) as u32;
    let mut v38682: u32 = ((v38681 as u64) << 1 as u64)
        as u32;
    let mut v38683: u32 = (v38682 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v38684: u32 = (v38681 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v38685: u32 = (v38684 as u64).wrapping_sub(v38683 as u64)
        as u32;
    let mut v38686: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v38687: u32 = v38686 as u32;
    let mut v38688: u32 = (v38675 as u64 & v38687 as u64) as u32;
    let mut v38689: u32 = ((v38688 as u64) << 1 as u64)
        as u32;
    let mut v38690: u32 = (v38689 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v38691: u32 = (v38688 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v38692: u32 = (v38691 as u64).wrapping_sub(v38690 as u64)
        as u32;
    let mut v38693: u32 = (v38685 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v38694: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v38695: u32 = v38694 as u32;
    let mut v38696: u32 = (v38695 as u64
        & 31 as u64 as u64) as u32;
    let mut v38697: u32 = ((v38693 as u64) << v38696) as u32;
    let mut v38698: u32 = ((v38697 as u64) << 1 as u64)
        as u32;
    let mut v38699: u32 = (v38698 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v38700: u32 = (v38692 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v38701: u32 = (v38697 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v38702: u32 = (v38701 as u64).wrapping_sub(v38699 as u64)
        as u32;
    let mut v38703: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v38704: u32 = v38703 as u32;
    let mut v38705: u32 = (v38704 as u64
        & 31 as u64 as u64) as u32;
    let mut v38706: u32 = (v38700 as u64 >> v38705) as u32;
    let mut v38707: u32 = ((v38706 as u64) << 1 as u64)
        as u32;
    let mut v38708: u32 = (v38707 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v38709: u32 = (v38706 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v38710: u32 = (v38709 as u64).wrapping_sub(v38708 as u64)
        as u32;
    let mut v38711: u32 = (v38710 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v38712: u32 = (v38702 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v38713: u32 = (v38712 as u64 | v38711 as u64) as u32;
    let mut v38714: u32 = ((v38713 as u64) << 1 as u64)
        as u32;
    let mut v38715: u32 = (v38714 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v38716: u32 = (v38713 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v38717: u32 = (v38716 as u64).wrapping_sub(v38715 as u64)
        as u32;
    let mut v38718: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v38719: u64 = v38718 ^ (*s).v14059;
    let mut v38720: u32 = v38719 as u32;
    let mut v38721: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38722: u64 = v38676.wrapping_add(v38721);
    let mut v38723: u64 = profile_read((*s).ctx, v38722, 1 as u64);
    let mut v38724: u32 = (v38717 as u64 ^ v38720 as u64) as u32;
    let mut v38725: u32 = (v38724 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v38726: u64 = v38725 as u64;
    let mut v38727: u64 = v38723 << 2 as u64;
    let mut v38728: u64 = v38727 & 1020 as u64 as u64;
    let mut v38729: u64 = v38728.wrapping_add(v38721);
    profile_write((*s).ctx, v38729, 4 as u64, v38726);
    let mut v38731: u64 = (*s)
        .v14058
        .wrapping_add(412 as u64 as u64);
    let mut v38732: u64 = profile_read((*s).ctx, v38731, 4 as u64);
    let mut v38733: u64 = v38732 ^ (*s).v14157;
    let mut v38734: u32 = v38733 as u32;
    let mut v38735: u32 = (v38734 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v38736: u64 = v38735 as u64;
    let mut v38737: u64 = v38597
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v38737);
    let mut v38739: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v38740: u32 = (v38603 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v38741: u64 = v38676.wrapping_add(v38739);
    profile_write((*s).ctx, v38741, 4 as u64, v38736);
    let mut v38743: u64 = v38740 as i32 as u64;
    let mut v38744: u64 = v38743 << 2 as u64;
    let mut v38745: u64 = v38744.wrapping_add((*s).v61);
    let mut v38746: u64 = profile_read((*s).ctx, v38745, 4 as u64);
    let mut v38747: u64 = v38746
        & 4294967295 as u64 as u64;
    let mut v38748: u8 = ((v38747 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v38748 != 0 {
        return 182 as u32
    } else {
        (*s).v68 = 198914 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_182(mut s: *mut forward_state) -> u32 {
    let mut v38750: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v38751: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v38752: u32 = v38751 as u32;
    let mut v38753: u32 = v38750 as u32;
    let mut v38754: u32 = (v38753 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v38755: u64 = v38754 as i32 as u64;
    let mut v38756: u32 = (v38752 as u64 >> 1 as u64)
        as u32;
    let mut v38757: u32 = (v38756 as u64
        & 81 as u64 as u64) as u32;
    let mut v38758: u32 = (v38757 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v38759: u32 = ((v38758 as u64) << 1 as u64)
        as u32;
    let mut v38760: u32 = (v38759 as u64
        & 96 as u64 as u64) as u32;
    let mut v38761: u32 = (v38758 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v38762: u32 = (v38761 as u64).wrapping_sub(v38760 as u64)
        as u32;
    let mut v38763: u32 = (v38762 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v38764: u32 = ((v38763 as u64) << 1 as u64)
        as u32;
    let mut v38765: u32 = (v38764 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v38766: u32 = (v38763 as u64).wrapping_sub(v38765 as u64)
        as u32;
    let mut v38767: u32 = (v38766 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v38768: u32 = (v38767 as u64
        ^ 428247247 as u64 as u64) as u32;
    let mut v38769: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v38770: u32 = v38769 as u32;
    let mut v38771: u32 = (v38768 as u64 & v38770 as u64) as u32;
    let mut v38772: u32 = ((v38771 as u64) << 1 as u64)
        as u32;
    let mut v38773: u32 = (v38772 as u64
        & 206 as u64 as u64) as u32;
    let mut v38774: u32 = (v38771 as u64).wrapping_sub(v38773 as u64)
        as u32;
    let mut v38775: u8 = v38774 as u8;
    let mut v38776: u8 = (v38775 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v38777: u8 = (v38776 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v38778: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v38779: u8 = v38778 as u8;
    let mut v38780: u8 = (v38779 as u64
        & 31 as u64 as u64) as u8;
    let mut v38781: u8 = (v38777 as u64 >> v38780 as i32)
        as u8;
    let mut v38782: u64 = v38755 << 3 as u64;
    let mut v38783: u64 = v38782.wrapping_add((*s).v84);
    let mut v38784: u64 = profile_read((*s).ctx, v38783, 8 as u64);
    let mut v38785: u8 = ((v38781 as u64) << 1 as u64)
        as u8;
    let mut v38786: u8 = v38767 as u8;
    let mut v38787: u8 = (v38786 as u64
        ^ 207 as u64 as u64) as u8;
    let mut v38788: u8 = (v38785 as u64
        & 20 as u64 as u64) as u8;
    let mut v38789: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v38790: u8 = v38789 as u8;
    let mut v38791: u8 = (v38790 as u64
        & 31 as u64 as u64) as u8;
    let mut v38792: u8 = ((v38787 as u64) << v38791 as i32)
        as u8;
    let mut v38793: u8 = ((v38792 as u64) << 1 as u64)
        as u8;
    let mut v38794: u8 = (v38793 as u64
        & 100 as u64 as u64) as u8;
    let mut v38795: u64 = v38784
        .wrapping_add(18446744072017982782 as u64 as u64);
    let mut v38796: u64 = profile_read((*s).ctx, v38795, 4 as u64);
    let mut v38797: u32 = v38796 as u32;
    let mut v38798: u32 = (v38797 as u64
        ^ 2885863441 as u64 as u64) as u32;
    let mut v38799: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v38800: u32 = v38799 as u32;
    let mut v38801: u32 = (v38798 as u64 & v38800 as u64) as u32;
    let mut v38802: u32 = ((v38801 as u64) << 1 as u64)
        as u32;
    let mut v38803: u32 = (v38802 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v38804: u32 = (v38801 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v38805: u32 = (v38804 as u64).wrapping_sub(v38803 as u64)
        as u32;
    let mut v38806: u8 = (v38781 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v38807: u8 = (v38806 as u64).wrapping_sub(v38788 as u64)
        as u8;
    let mut v38808: u8 = (v38792 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v38809: u8 = (v38808 as u64).wrapping_sub(v38794 as u64)
        as u8;
    let mut v38810: u32 = (v38805 as u64 >> 1 as u64)
        as u32;
    let mut v38811: u8 = (v38809 as u64 ^ v38807 as u64) as u8;
    let mut v38812: u8 = (v38811 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v38813: u8 = (v38812 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v38814: u32 = v38813 as u32;
    let mut v38815: u64 = v38813 as u64;
    let mut v38816: u32 = (v38814 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v38817: u32 = ((v38814 as u64) << 1 as u64)
        as u32;
    let mut v38818: u32 = (v38817 as u64
        & 500 as u64 as u64) as u32;
    let mut v38819: u32 = (v38816 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v38820: u32 = (v38819 as u64).wrapping_add(v38818 as u64)
        as u32;
    let mut v38821: u64 = v38820 as u64;
    let mut v38822: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38823: u32 = (v38810 as u64 ^ v38797 as u64) as u32;
    let mut v38824: u32 = (v38823 as u64
        ^ 2724497017 as u64 as u64) as u32;
    let mut v38825: u64 = v38815 << 2 as u64;
    let mut v38826: u64 = v38825.wrapping_add(v38822);
    profile_write((*s).ctx, v38826, 4 as u64, v38821);
    let mut v38828: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v38829: u32 = v38828 as u32;
    let mut v38830: u32 = (v38824 as u64 & v38829 as u64) as u32;
    let mut v38831: u32 = ((v38830 as u64) << 1 as u64)
        as u32;
    let mut v38832: u32 = (v38831 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v38833: u32 = (v38830 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v38834: u32 = (v38833 as u64).wrapping_sub(v38832 as u64)
        as u32;
    let mut v38835: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v38836: u32 = v38835 as u32;
    let mut v38837: u32 = (v38824 as u64 & v38836 as u64) as u32;
    let mut v38838: u32 = ((v38837 as u64) << 1 as u64)
        as u32;
    let mut v38839: u32 = (v38838 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v38840: u32 = (v38837 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v38841: u32 = (v38840 as u64).wrapping_sub(v38839 as u64)
        as u32;
    let mut v38842: u32 = (v38834 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v38843: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v38844: u32 = v38843 as u32;
    let mut v38845: u32 = (v38844 as u64
        & 31 as u64 as u64) as u32;
    let mut v38846: u32 = ((v38842 as u64) << v38845) as u32;
    let mut v38847: u32 = ((v38846 as u64) << 1 as u64)
        as u32;
    let mut v38848: u32 = (v38847 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v38849: u32 = (v38841 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v38850: u32 = (v38846 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v38851: u32 = (v38850 as u64).wrapping_sub(v38848 as u64)
        as u32;
    let mut v38852: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v38853: u32 = v38852 as u32;
    let mut v38854: u32 = (v38853 as u64
        & 31 as u64 as u64) as u32;
    let mut v38855: u32 = (v38849 as u64 >> v38854) as u32;
    let mut v38856: u32 = ((v38855 as u64) << 1 as u64)
        as u32;
    let mut v38857: u32 = (v38856 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v38858: u32 = (v38855 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v38859: u32 = (v38858 as u64).wrapping_sub(v38857 as u64)
        as u32;
    let mut v38860: u32 = (v38859 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v38861: u32 = (v38851 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v38862: u32 = (v38861 as u64 | v38860 as u64) as u32;
    let mut v38863: u32 = ((v38862 as u64) << 1 as u64)
        as u32;
    let mut v38864: u32 = (v38863 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v38865: u32 = (v38862 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v38866: u32 = (v38865 as u64).wrapping_sub(v38864 as u64)
        as u32;
    let mut v38867: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v38868: u64 = v38867 ^ (*s).v14059;
    let mut v38869: u32 = v38868 as u32;
    let mut v38870: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38871: u64 = v38825.wrapping_add(v38870);
    let mut v38872: u64 = profile_read((*s).ctx, v38871, 1 as u64);
    let mut v38873: u32 = (v38866 as u64 ^ v38869 as u64) as u32;
    let mut v38874: u32 = (v38873 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v38875: u64 = v38874 as u64;
    let mut v38876: u64 = v38872 << 2 as u64;
    let mut v38877: u64 = v38876 & 1020 as u64 as u64;
    let mut v38878: u64 = v38877.wrapping_add(v38870);
    profile_write((*s).ctx, v38878, 4 as u64, v38875);
    let mut v38880: u64 = (*s)
        .v14058
        .wrapping_add(400 as u64 as u64);
    let mut v38881: u64 = profile_read((*s).ctx, v38880, 4 as u64);
    let mut v38882: u64 = v38881 ^ (*s).v14157;
    let mut v38883: u32 = v38882 as u32;
    let mut v38884: u32 = (v38883 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v38885: u64 = v38884 as u64;
    let mut v38886: u64 = v38750
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v38886);
    let mut v38888: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v38889: u32 = (v38753 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v38890: u64 = v38825.wrapping_add(v38888);
    profile_write((*s).ctx, v38890, 4 as u64, v38885);
    let mut v38892: u64 = v38889 as i32 as u64;
    let mut v38893: u64 = v38892 << 2 as u64;
    let mut v38894: u64 = v38893.wrapping_add((*s).v61);
    let mut v38895: u64 = profile_read((*s).ctx, v38894, 4 as u64);
    let mut v38896: u64 = v38895
        & 4294967295 as u64 as u64;
    let mut v38897: u8 = ((v38896 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v38897 != 0 {
        return 183 as u32
    } else {
        (*s).v68 = 199066 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_183(mut s: *mut forward_state) -> u32 {
    let mut v38899: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v38900: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v38901: u32 = v38900 as u32;
    let mut v38902: u32 = (v38901 as u64
        & 163 as u64 as u64) as u32;
    let mut v38903: u32 = ((v38901 as u64) << 1 as u64)
        as u32;
    let mut v38904: u32 = (v38903 as u64
        & 2 as u64 as u64) as u32;
    let mut v38905: u32 = v38899 as u32;
    let mut v38906: u32 = (v38905 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v38907: u32 = (v38902 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v38908: u32 = (v38907 as u64).wrapping_sub(v38904 as u64)
        as u32;
    let mut v38909: u64 = v38906 as i32 as u64;
    let mut v38910: u32 = (v38908 as u64 >> 1 as u64)
        as u32;
    let mut v38911: u32 = (v38910 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v38912: u32 = ((v38911 as u64) << 1 as u64)
        as u32;
    let mut v38913: u32 = (v38912 as u64
        & 96 as u64 as u64) as u32;
    let mut v38914: u32 = (v38911 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v38915: u32 = (v38914 as u64).wrapping_sub(v38913 as u64)
        as u32;
    let mut v38916: u32 = (v38915 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v38917: u32 = ((v38916 as u64) << 1 as u64)
        as u32;
    let mut v38918: u32 = (v38917 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v38919: u32 = (v38916 as u64).wrapping_sub(v38918 as u64)
        as u32;
    let mut v38920: u32 = (v38919 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v38921: u32 = (v38920 as u64
        ^ 428247246 as u64 as u64) as u32;
    let mut v38922: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v38923: u32 = v38922 as u32;
    let mut v38924: u32 = (v38921 as u64 & v38923 as u64) as u32;
    let mut v38925: u32 = ((v38924 as u64) << 1 as u64)
        as u32;
    let mut v38926: u32 = (v38925 as u64
        & 206 as u64 as u64) as u32;
    let mut v38927: u32 = (v38924 as u64).wrapping_sub(v38926 as u64)
        as u32;
    let mut v38928: u8 = v38927 as u8;
    let mut v38929: u8 = (v38928 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v38930: u8 = (v38929 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v38931: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v38932: u8 = v38931 as u8;
    let mut v38933: u8 = (v38932 as u64
        & 31 as u64 as u64) as u8;
    let mut v38934: u8 = (v38930 as u64 >> v38933 as i32)
        as u8;
    let mut v38935: u64 = v38909 << 3 as u64;
    let mut v38936: u64 = v38935.wrapping_add((*s).v84);
    let mut v38937: u64 = profile_read((*s).ctx, v38936, 8 as u64);
    let mut v38938: u8 = ((v38934 as u64) << 1 as u64)
        as u8;
    let mut v38939: u8 = v38920 as u8;
    let mut v38940: u8 = (v38939 as u64
        ^ 206 as u64 as u64) as u8;
    let mut v38941: u8 = (v38938 as u64
        & 20 as u64 as u64) as u8;
    let mut v38942: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v38943: u8 = v38942 as u8;
    let mut v38944: u8 = (v38943 as u64
        & 31 as u64 as u64) as u8;
    let mut v38945: u8 = ((v38940 as u64) << v38944 as i32)
        as u8;
    let mut v38946: u8 = ((v38945 as u64) << 1 as u64)
        as u8;
    let mut v38947: u8 = (v38946 as u64
        & 100 as u64 as u64) as u8;
    let mut v38948: u64 = v38937
        .wrapping_add(18446744072017982778 as u64 as u64);
    let mut v38949: u64 = profile_read((*s).ctx, v38948, 4 as u64);
    let mut v38950: u32 = v38949 as u32;
    let mut v38951: u32 = (v38950 as u64
        ^ 2885863440 as u64 as u64) as u32;
    let mut v38952: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v38953: u32 = v38952 as u32;
    let mut v38954: u32 = (v38951 as u64 & v38953 as u64) as u32;
    let mut v38955: u32 = ((v38954 as u64) << 1 as u64)
        as u32;
    let mut v38956: u32 = (v38955 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v38957: u32 = (v38954 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v38958: u32 = (v38957 as u64).wrapping_sub(v38956 as u64)
        as u32;
    let mut v38959: u8 = (v38934 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v38960: u8 = (v38959 as u64).wrapping_sub(v38941 as u64)
        as u8;
    let mut v38961: u8 = (v38945 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v38962: u8 = (v38961 as u64).wrapping_sub(v38947 as u64)
        as u8;
    let mut v38963: u32 = (v38958 as u64 >> 1 as u64)
        as u32;
    let mut v38964: u8 = (v38962 as u64 ^ v38960 as u64) as u8;
    let mut v38965: u8 = (v38964 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v38966: u8 = (v38965 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v38967: u32 = v38966 as u32;
    let mut v38968: u64 = v38966 as u64;
    let mut v38969: u32 = (v38967 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v38970: u32 = ((v38967 as u64) << 1 as u64)
        as u32;
    let mut v38971: u32 = (v38970 as u64
        & 500 as u64 as u64) as u32;
    let mut v38972: u32 = (v38969 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v38973: u32 = (v38972 as u64).wrapping_add(v38971 as u64)
        as u32;
    let mut v38974: u64 = v38973 as u64;
    let mut v38975: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38976: u32 = (v38963 as u64 ^ v38950 as u64) as u32;
    let mut v38977: u32 = (v38976 as u64
        ^ 2724497016 as u64 as u64) as u32;
    let mut v38978: u64 = v38968 << 2 as u64;
    let mut v38979: u64 = v38978.wrapping_add(v38975);
    profile_write((*s).ctx, v38979, 4 as u64, v38974);
    let mut v38981: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v38982: u32 = v38981 as u32;
    let mut v38983: u32 = (v38977 as u64 & v38982 as u64) as u32;
    let mut v38984: u32 = ((v38983 as u64) << 1 as u64)
        as u32;
    let mut v38985: u32 = (v38984 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v38986: u32 = (v38983 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v38987: u32 = (v38986 as u64).wrapping_sub(v38985 as u64)
        as u32;
    let mut v38988: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v38989: u32 = v38988 as u32;
    let mut v38990: u32 = (v38977 as u64 & v38989 as u64) as u32;
    let mut v38991: u32 = ((v38990 as u64) << 1 as u64)
        as u32;
    let mut v38992: u32 = (v38991 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v38993: u32 = (v38990 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v38994: u32 = (v38993 as u64).wrapping_sub(v38992 as u64)
        as u32;
    let mut v38995: u32 = (v38987 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v38996: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v38997: u32 = v38996 as u32;
    let mut v38998: u32 = (v38997 as u64
        & 31 as u64 as u64) as u32;
    let mut v38999: u32 = ((v38995 as u64) << v38998) as u32;
    let mut v39000: u32 = ((v38999 as u64) << 1 as u64)
        as u32;
    let mut v39001: u32 = (v39000 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v39002: u32 = (v38994 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v39003: u32 = (v38999 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v39004: u32 = (v39003 as u64).wrapping_sub(v39001 as u64)
        as u32;
    let mut v39005: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v39006: u32 = v39005 as u32;
    let mut v39007: u32 = (v39006 as u64
        & 31 as u64 as u64) as u32;
    let mut v39008: u32 = (v39002 as u64 >> v39007) as u32;
    let mut v39009: u32 = ((v39008 as u64) << 1 as u64)
        as u32;
    let mut v39010: u32 = (v39009 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v39011: u32 = (v39008 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v39012: u32 = (v39011 as u64).wrapping_sub(v39010 as u64)
        as u32;
    let mut v39013: u32 = (v39012 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v39014: u32 = (v39004 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v39015: u32 = (v39014 as u64 | v39013 as u64) as u32;
    let mut v39016: u32 = ((v39015 as u64) << 1 as u64)
        as u32;
    let mut v39017: u32 = (v39016 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v39018: u32 = (v39015 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v39019: u32 = (v39018 as u64).wrapping_sub(v39017 as u64)
        as u32;
    let mut v39020: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v39021: u64 = v39020 ^ (*s).v14059;
    let mut v39022: u32 = v39021 as u32;
    let mut v39023: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39024: u64 = v38978.wrapping_add(v39023);
    let mut v39025: u64 = profile_read((*s).ctx, v39024, 1 as u64);
    let mut v39026: u32 = (v39019 as u64 ^ v39022 as u64) as u32;
    let mut v39027: u32 = (v39026 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v39028: u64 = v39027 as u64;
    let mut v39029: u64 = v39025 << 2 as u64;
    let mut v39030: u64 = v39029 & 1020 as u64 as u64;
    let mut v39031: u64 = v39030.wrapping_add(v39023);
    profile_write((*s).ctx, v39031, 4 as u64, v39028);
    let mut v39033: u64 = (*s)
        .v14058
        .wrapping_add(404 as u64 as u64);
    let mut v39034: u64 = profile_read((*s).ctx, v39033, 4 as u64);
    let mut v39035: u64 = v39034 ^ (*s).v14157;
    let mut v39036: u32 = v39035 as u32;
    let mut v39037: u32 = (v39036 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v39038: u64 = v39037 as u64;
    let mut v39039: u64 = v38899
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v39039);
    let mut v39041: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v39042: u32 = (v38905 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v39043: u64 = v38978.wrapping_add(v39041);
    profile_write((*s).ctx, v39043, 4 as u64, v39038);
    let mut v39045: u64 = v39042 as i32 as u64;
    let mut v39046: u64 = v39045 << 2 as u64;
    let mut v39047: u64 = v39046.wrapping_add((*s).v61);
    let mut v39048: u64 = profile_read((*s).ctx, v39047, 4 as u64);
    let mut v39049: u64 = v39048
        & 4294967295 as u64 as u64;
    let mut v39050: u8 = ((v39049 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v39050 != 0 {
        return 184 as u32
    } else {
        (*s).v68 = 199218 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_184(mut s: *mut forward_state) -> u32 {
    let mut v39052: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v39053: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v39054: u32 = v39053 as u32;
    let mut v39055: u32 = (v39054 as u64
        & 164 as u64 as u64) as u32;
    let mut v39056: u32 = ((v39054 as u64) << 1 as u64)
        as u32;
    let mut v39057: u32 = (v39056 as u64
        & 8 as u64 as u64) as u32;
    let mut v39058: u32 = v39052 as u32;
    let mut v39059: u32 = (v39058 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v39060: u32 = (v39055 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v39061: u32 = (v39060 as u64).wrapping_sub(v39057 as u64)
        as u32;
    let mut v39062: u64 = v39059 as i32 as u64;
    let mut v39063: u32 = (v39061 as u64 >> 1 as u64)
        as u32;
    let mut v39064: u32 = (v39063 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v39065: u32 = ((v39064 as u64) << 1 as u64)
        as u32;
    let mut v39066: u32 = (v39065 as u64
        & 96 as u64 as u64) as u32;
    let mut v39067: u32 = (v39064 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v39068: u32 = (v39067 as u64).wrapping_sub(v39066 as u64)
        as u32;
    let mut v39069: u32 = (v39068 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v39070: u32 = ((v39069 as u64) << 1 as u64)
        as u32;
    let mut v39071: u32 = (v39070 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v39072: u32 = (v39069 as u64).wrapping_sub(v39071 as u64)
        as u32;
    let mut v39073: u32 = (v39072 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v39074: u32 = (v39073 as u64
        ^ 428247241 as u64 as u64) as u32;
    let mut v39075: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v39076: u32 = v39075 as u32;
    let mut v39077: u32 = (v39074 as u64 & v39076 as u64) as u32;
    let mut v39078: u32 = ((v39077 as u64) << 1 as u64)
        as u32;
    let mut v39079: u32 = (v39078 as u64
        & 206 as u64 as u64) as u32;
    let mut v39080: u32 = (v39077 as u64).wrapping_sub(v39079 as u64)
        as u32;
    let mut v39081: u8 = v39080 as u8;
    let mut v39082: u8 = (v39081 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v39083: u8 = (v39082 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v39084: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v39085: u8 = v39084 as u8;
    let mut v39086: u8 = (v39085 as u64
        & 31 as u64 as u64) as u8;
    let mut v39087: u8 = (v39083 as u64 >> v39086 as i32)
        as u8;
    let mut v39088: u64 = v39062 << 3 as u64;
    let mut v39089: u64 = v39088.wrapping_add((*s).v84);
    let mut v39090: u64 = profile_read((*s).ctx, v39089, 8 as u64);
    let mut v39091: u8 = ((v39087 as u64) << 1 as u64)
        as u8;
    let mut v39092: u8 = v39073 as u8;
    let mut v39093: u8 = (v39092 as u64
        ^ 201 as u64 as u64) as u8;
    let mut v39094: u8 = (v39091 as u64
        & 20 as u64 as u64) as u8;
    let mut v39095: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v39096: u8 = v39095 as u8;
    let mut v39097: u8 = (v39096 as u64
        & 31 as u64 as u64) as u8;
    let mut v39098: u8 = ((v39093 as u64) << v39097 as i32)
        as u8;
    let mut v39099: u8 = ((v39098 as u64) << 1 as u64)
        as u8;
    let mut v39100: u8 = (v39099 as u64
        & 100 as u64 as u64) as u8;
    let mut v39101: u64 = v39090
        .wrapping_add(18446744072017982774 as u64 as u64);
    let mut v39102: u64 = profile_read((*s).ctx, v39101, 4 as u64);
    let mut v39103: u32 = v39102 as u32;
    let mut v39104: u32 = (v39103 as u64
        ^ 2885863447 as u64 as u64) as u32;
    let mut v39105: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v39106: u32 = v39105 as u32;
    let mut v39107: u32 = (v39104 as u64 & v39106 as u64) as u32;
    let mut v39108: u32 = ((v39107 as u64) << 1 as u64)
        as u32;
    let mut v39109: u32 = (v39108 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v39110: u32 = (v39107 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v39111: u32 = (v39110 as u64).wrapping_sub(v39109 as u64)
        as u32;
    let mut v39112: u8 = (v39087 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v39113: u8 = (v39112 as u64).wrapping_sub(v39094 as u64)
        as u8;
    let mut v39114: u8 = (v39098 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v39115: u8 = (v39114 as u64).wrapping_sub(v39100 as u64)
        as u8;
    let mut v39116: u32 = (v39111 as u64 >> 1 as u64)
        as u32;
    let mut v39117: u8 = (v39115 as u64 ^ v39113 as u64) as u8;
    let mut v39118: u8 = (v39117 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v39119: u8 = (v39118 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v39120: u32 = v39119 as u32;
    let mut v39121: u64 = v39119 as u64;
    let mut v39122: u32 = (v39120 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v39123: u32 = ((v39120 as u64) << 1 as u64)
        as u32;
    let mut v39124: u32 = (v39123 as u64
        & 500 as u64 as u64) as u32;
    let mut v39125: u32 = (v39122 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v39126: u32 = (v39125 as u64).wrapping_add(v39124 as u64)
        as u32;
    let mut v39127: u64 = v39126 as u64;
    let mut v39128: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39129: u32 = (v39116 as u64 ^ v39103 as u64) as u32;
    let mut v39130: u32 = (v39129 as u64
        ^ 2724497023 as u64 as u64) as u32;
    let mut v39131: u64 = v39121 << 2 as u64;
    let mut v39132: u64 = v39131.wrapping_add(v39128);
    profile_write((*s).ctx, v39132, 4 as u64, v39127);
    let mut v39134: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v39135: u32 = v39134 as u32;
    let mut v39136: u32 = (v39130 as u64 & v39135 as u64) as u32;
    let mut v39137: u32 = ((v39136 as u64) << 1 as u64)
        as u32;
    let mut v39138: u32 = (v39137 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v39139: u32 = (v39136 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v39140: u32 = (v39139 as u64).wrapping_sub(v39138 as u64)
        as u32;
    let mut v39141: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v39142: u32 = v39141 as u32;
    let mut v39143: u32 = (v39130 as u64 & v39142 as u64) as u32;
    let mut v39144: u32 = ((v39143 as u64) << 1 as u64)
        as u32;
    let mut v39145: u32 = (v39144 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v39146: u32 = (v39143 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v39147: u32 = (v39146 as u64).wrapping_sub(v39145 as u64)
        as u32;
    let mut v39148: u32 = (v39140 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v39149: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v39150: u32 = v39149 as u32;
    let mut v39151: u32 = (v39150 as u64
        & 31 as u64 as u64) as u32;
    let mut v39152: u32 = ((v39148 as u64) << v39151) as u32;
    let mut v39153: u32 = ((v39152 as u64) << 1 as u64)
        as u32;
    let mut v39154: u32 = (v39153 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v39155: u32 = (v39147 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v39156: u32 = (v39152 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v39157: u32 = (v39156 as u64).wrapping_sub(v39154 as u64)
        as u32;
    let mut v39158: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v39159: u32 = v39158 as u32;
    let mut v39160: u32 = (v39159 as u64
        & 31 as u64 as u64) as u32;
    let mut v39161: u32 = (v39155 as u64 >> v39160) as u32;
    let mut v39162: u32 = ((v39161 as u64) << 1 as u64)
        as u32;
    let mut v39163: u32 = (v39162 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v39164: u32 = (v39161 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v39165: u32 = (v39164 as u64).wrapping_sub(v39163 as u64)
        as u32;
    let mut v39166: u32 = (v39165 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v39167: u32 = (v39157 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v39168: u32 = (v39167 as u64 | v39166 as u64) as u32;
    let mut v39169: u32 = ((v39168 as u64) << 1 as u64)
        as u32;
    let mut v39170: u32 = (v39169 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v39171: u32 = (v39168 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v39172: u32 = (v39171 as u64).wrapping_sub(v39170 as u64)
        as u32;
    let mut v39173: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v39174: u64 = v39173 ^ (*s).v14059;
    let mut v39175: u32 = v39174 as u32;
    let mut v39176: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39177: u64 = v39131.wrapping_add(v39176);
    let mut v39178: u64 = profile_read((*s).ctx, v39177, 1 as u64);
    let mut v39179: u32 = (v39172 as u64 ^ v39175 as u64) as u32;
    let mut v39180: u32 = (v39179 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v39181: u64 = v39180 as u64;
    let mut v39182: u64 = v39178 << 2 as u64;
    let mut v39183: u64 = v39182 & 1020 as u64 as u64;
    let mut v39184: u64 = v39183.wrapping_add(v39176);
    profile_write((*s).ctx, v39184, 4 as u64, v39181);
    let mut v39186: u64 = (*s)
        .v14058
        .wrapping_add(392 as u64 as u64);
    let mut v39187: u64 = profile_read((*s).ctx, v39186, 4 as u64);
    let mut v39188: u64 = v39187 ^ (*s).v14157;
    let mut v39189: u32 = v39188 as u32;
    let mut v39190: u32 = (v39189 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v39191: u64 = v39190 as u64;
    let mut v39192: u64 = v39052
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v39192);
    let mut v39194: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v39195: u32 = (v39058 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v39196: u64 = v39131.wrapping_add(v39194);
    profile_write((*s).ctx, v39196, 4 as u64, v39191);
    let mut v39198: u64 = v39195 as i32 as u64;
    let mut v39199: u64 = v39198 << 2 as u64;
    let mut v39200: u64 = v39199.wrapping_add((*s).v61);
    let mut v39201: u64 = profile_read((*s).ctx, v39200, 4 as u64);
    let mut v39202: u64 = v39201
        & 4294967295 as u64 as u64;
    let mut v39203: u8 = ((v39202 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v39203 != 0 {
        return 185 as u32
    } else {
        (*s).v68 = 199370 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_185(mut s: *mut forward_state) -> u32 {
    let mut v39205: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v39206: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v39207: u32 = v39206 as u32;
    let mut v39208: u32 = (v39207 as u64
        & 165 as u64 as u64) as u32;
    let mut v39209: u32 = ((v39207 as u64) << 1 as u64)
        as u32;
    let mut v39210: u32 = (v39209 as u64
        & 10 as u64 as u64) as u32;
    let mut v39211: u32 = v39205 as u32;
    let mut v39212: u32 = (v39211 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v39213: u32 = (v39208 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v39214: u32 = (v39213 as u64).wrapping_sub(v39210 as u64)
        as u32;
    let mut v39215: u64 = v39212 as i32 as u64;
    let mut v39216: u32 = (v39214 as u64 >> 1 as u64)
        as u32;
    let mut v39217: u32 = (v39216 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v39218: u32 = ((v39217 as u64) << 1 as u64)
        as u32;
    let mut v39219: u32 = (v39218 as u64
        & 96 as u64 as u64) as u32;
    let mut v39220: u32 = (v39217 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v39221: u32 = (v39220 as u64).wrapping_sub(v39219 as u64)
        as u32;
    let mut v39222: u32 = (v39221 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v39223: u32 = ((v39222 as u64) << 1 as u64)
        as u32;
    let mut v39224: u32 = (v39223 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v39225: u32 = (v39222 as u64).wrapping_sub(v39224 as u64)
        as u32;
    let mut v39226: u32 = (v39225 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v39227: u32 = (v39226 as u64
        ^ 428247240 as u64 as u64) as u32;
    let mut v39228: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v39229: u32 = v39228 as u32;
    let mut v39230: u32 = (v39227 as u64 & v39229 as u64) as u32;
    let mut v39231: u32 = ((v39230 as u64) << 1 as u64)
        as u32;
    let mut v39232: u32 = (v39231 as u64
        & 206 as u64 as u64) as u32;
    let mut v39233: u32 = (v39230 as u64).wrapping_sub(v39232 as u64)
        as u32;
    let mut v39234: u8 = v39233 as u8;
    let mut v39235: u8 = (v39234 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v39236: u8 = (v39235 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v39237: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v39238: u8 = v39237 as u8;
    let mut v39239: u8 = (v39238 as u64
        & 31 as u64 as u64) as u8;
    let mut v39240: u8 = (v39236 as u64 >> v39239 as i32)
        as u8;
    let mut v39241: u64 = v39215 << 3 as u64;
    let mut v39242: u64 = v39241.wrapping_add((*s).v84);
    let mut v39243: u64 = profile_read((*s).ctx, v39242, 8 as u64);
    let mut v39244: u8 = ((v39240 as u64) << 1 as u64)
        as u8;
    let mut v39245: u8 = v39226 as u8;
    let mut v39246: u8 = (v39245 as u64
        ^ 200 as u64 as u64) as u8;
    let mut v39247: u8 = (v39244 as u64
        & 20 as u64 as u64) as u8;
    let mut v39248: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v39249: u8 = v39248 as u8;
    let mut v39250: u8 = (v39249 as u64
        & 31 as u64 as u64) as u8;
    let mut v39251: u8 = ((v39246 as u64) << v39250 as i32)
        as u8;
    let mut v39252: u8 = ((v39251 as u64) << 1 as u64)
        as u8;
    let mut v39253: u8 = (v39252 as u64
        & 100 as u64 as u64) as u8;
    let mut v39254: u64 = v39243
        .wrapping_add(18446744072017982770 as u64 as u64);
    let mut v39255: u64 = profile_read((*s).ctx, v39254, 4 as u64);
    let mut v39256: u32 = v39255 as u32;
    let mut v39257: u32 = (v39256 as u64
        ^ 2885863446 as u64 as u64) as u32;
    let mut v39258: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v39259: u32 = v39258 as u32;
    let mut v39260: u32 = (v39257 as u64 & v39259 as u64) as u32;
    let mut v39261: u32 = ((v39260 as u64) << 1 as u64)
        as u32;
    let mut v39262: u32 = (v39261 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v39263: u32 = (v39260 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v39264: u32 = (v39263 as u64).wrapping_sub(v39262 as u64)
        as u32;
    let mut v39265: u8 = (v39240 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v39266: u8 = (v39265 as u64).wrapping_sub(v39247 as u64)
        as u8;
    let mut v39267: u8 = (v39251 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v39268: u8 = (v39267 as u64).wrapping_sub(v39253 as u64)
        as u8;
    let mut v39269: u32 = (v39264 as u64 >> 1 as u64)
        as u32;
    let mut v39270: u8 = (v39268 as u64 ^ v39266 as u64) as u8;
    let mut v39271: u8 = (v39270 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v39272: u8 = (v39271 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v39273: u32 = v39272 as u32;
    let mut v39274: u64 = v39272 as u64;
    let mut v39275: u32 = (v39273 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v39276: u32 = ((v39273 as u64) << 1 as u64)
        as u32;
    let mut v39277: u32 = (v39276 as u64
        & 500 as u64 as u64) as u32;
    let mut v39278: u32 = (v39275 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v39279: u32 = (v39278 as u64).wrapping_add(v39277 as u64)
        as u32;
    let mut v39280: u64 = v39279 as u64;
    let mut v39281: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39282: u32 = (v39269 as u64 ^ v39256 as u64) as u32;
    let mut v39283: u32 = (v39282 as u64
        ^ 2724497022 as u64 as u64) as u32;
    let mut v39284: u64 = v39274 << 2 as u64;
    let mut v39285: u64 = v39284.wrapping_add(v39281);
    profile_write((*s).ctx, v39285, 4 as u64, v39280);
    let mut v39287: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v39288: u32 = v39287 as u32;
    let mut v39289: u32 = (v39283 as u64 & v39288 as u64) as u32;
    let mut v39290: u32 = ((v39289 as u64) << 1 as u64)
        as u32;
    let mut v39291: u32 = (v39290 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v39292: u32 = (v39289 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v39293: u32 = (v39292 as u64).wrapping_sub(v39291 as u64)
        as u32;
    let mut v39294: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v39295: u32 = v39294 as u32;
    let mut v39296: u32 = (v39283 as u64 & v39295 as u64) as u32;
    let mut v39297: u32 = ((v39296 as u64) << 1 as u64)
        as u32;
    let mut v39298: u32 = (v39297 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v39299: u32 = (v39296 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v39300: u32 = (v39299 as u64).wrapping_sub(v39298 as u64)
        as u32;
    let mut v39301: u32 = (v39293 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v39302: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v39303: u32 = v39302 as u32;
    let mut v39304: u32 = (v39303 as u64
        & 31 as u64 as u64) as u32;
    let mut v39305: u32 = ((v39301 as u64) << v39304) as u32;
    let mut v39306: u32 = ((v39305 as u64) << 1 as u64)
        as u32;
    let mut v39307: u32 = (v39306 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v39308: u32 = (v39300 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v39309: u32 = (v39305 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v39310: u32 = (v39309 as u64).wrapping_sub(v39307 as u64)
        as u32;
    let mut v39311: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v39312: u32 = v39311 as u32;
    let mut v39313: u32 = (v39312 as u64
        & 31 as u64 as u64) as u32;
    let mut v39314: u32 = (v39308 as u64 >> v39313) as u32;
    let mut v39315: u32 = ((v39314 as u64) << 1 as u64)
        as u32;
    let mut v39316: u32 = (v39315 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v39317: u32 = (v39314 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v39318: u32 = (v39317 as u64).wrapping_sub(v39316 as u64)
        as u32;
    let mut v39319: u32 = (v39318 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v39320: u32 = (v39310 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v39321: u32 = (v39320 as u64 | v39319 as u64) as u32;
    let mut v39322: u32 = ((v39321 as u64) << 1 as u64)
        as u32;
    let mut v39323: u32 = (v39322 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v39324: u32 = (v39321 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v39325: u32 = (v39324 as u64).wrapping_sub(v39323 as u64)
        as u32;
    let mut v39326: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v39327: u64 = v39326 ^ (*s).v14059;
    let mut v39328: u32 = v39327 as u32;
    let mut v39329: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39330: u64 = v39284.wrapping_add(v39329);
    let mut v39331: u64 = profile_read((*s).ctx, v39330, 1 as u64);
    let mut v39332: u32 = (v39325 as u64 ^ v39328 as u64) as u32;
    let mut v39333: u32 = (v39332 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v39334: u64 = v39333 as u64;
    let mut v39335: u64 = v39331 << 2 as u64;
    let mut v39336: u64 = v39335 & 1020 as u64 as u64;
    let mut v39337: u64 = v39336.wrapping_add(v39329);
    profile_write((*s).ctx, v39337, 4 as u64, v39334);
    let mut v39339: u64 = (*s)
        .v14058
        .wrapping_add(396 as u64 as u64);
    let mut v39340: u64 = profile_read((*s).ctx, v39339, 4 as u64);
    let mut v39341: u64 = v39340 ^ (*s).v14157;
    let mut v39342: u32 = v39341 as u32;
    let mut v39343: u32 = (v39342 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v39344: u64 = v39343 as u64;
    let mut v39345: u64 = v39205
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v39345);
    let mut v39347: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v39348: u32 = (v39211 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v39349: u64 = v39284.wrapping_add(v39347);
    profile_write((*s).ctx, v39349, 4 as u64, v39344);
    let mut v39351: u64 = v39348 as i32 as u64;
    let mut v39352: u64 = v39351 << 2 as u64;
    let mut v39353: u64 = v39352.wrapping_add((*s).v61);
    let mut v39354: u64 = profile_read((*s).ctx, v39353, 4 as u64);
    let mut v39355: u64 = v39354
        & 4294967295 as u64 as u64;
    let mut v39356: u8 = ((v39355 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v39356 != 0 {
        return 186 as u32
    } else {
        (*s).v68 = 199522 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_186(mut s: *mut forward_state) -> u32 {
    let mut v39358: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v39359: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v39360: u32 = v39359 as u32;
    let mut v39361: u32 = (v39360 as u64
        & 166 as u64 as u64) as u32;
    let mut v39362: u32 = ((v39360 as u64) << 1 as u64)
        as u32;
    let mut v39363: u32 = (v39362 as u64
        & 8 as u64 as u64) as u32;
    let mut v39364: u32 = v39358 as u32;
    let mut v39365: u32 = (v39364 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v39366: u32 = (v39361 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v39367: u32 = (v39366 as u64).wrapping_sub(v39363 as u64)
        as u32;
    let mut v39368: u64 = v39365 as i32 as u64;
    let mut v39369: u32 = (v39367 as u64 >> 1 as u64)
        as u32;
    let mut v39370: u32 = (v39369 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v39371: u32 = ((v39370 as u64) << 1 as u64)
        as u32;
    let mut v39372: u32 = (v39371 as u64
        & 96 as u64 as u64) as u32;
    let mut v39373: u32 = (v39370 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v39374: u32 = (v39373 as u64).wrapping_sub(v39372 as u64)
        as u32;
    let mut v39375: u32 = (v39374 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v39376: u32 = ((v39375 as u64) << 1 as u64)
        as u32;
    let mut v39377: u32 = (v39376 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v39378: u32 = (v39375 as u64).wrapping_sub(v39377 as u64)
        as u32;
    let mut v39379: u32 = (v39378 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v39380: u32 = (v39379 as u64
        ^ 428247243 as u64 as u64) as u32;
    let mut v39381: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v39382: u32 = v39381 as u32;
    let mut v39383: u32 = (v39380 as u64 & v39382 as u64) as u32;
    let mut v39384: u32 = ((v39383 as u64) << 1 as u64)
        as u32;
    let mut v39385: u32 = (v39384 as u64
        & 206 as u64 as u64) as u32;
    let mut v39386: u32 = (v39383 as u64).wrapping_sub(v39385 as u64)
        as u32;
    let mut v39387: u8 = v39386 as u8;
    let mut v39388: u8 = (v39387 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v39389: u8 = (v39388 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v39390: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v39391: u8 = v39390 as u8;
    let mut v39392: u8 = (v39391 as u64
        & 31 as u64 as u64) as u8;
    let mut v39393: u8 = (v39389 as u64 >> v39392 as i32)
        as u8;
    let mut v39394: u64 = v39368 << 3 as u64;
    let mut v39395: u64 = v39394.wrapping_add((*s).v84);
    let mut v39396: u64 = profile_read((*s).ctx, v39395, 8 as u64);
    let mut v39397: u8 = ((v39393 as u64) << 1 as u64)
        as u8;
    let mut v39398: u8 = v39379 as u8;
    let mut v39399: u8 = (v39398 as u64
        ^ 203 as u64 as u64) as u8;
    let mut v39400: u8 = (v39397 as u64
        & 20 as u64 as u64) as u8;
    let mut v39401: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v39402: u8 = v39401 as u8;
    let mut v39403: u8 = (v39402 as u64
        & 31 as u64 as u64) as u8;
    let mut v39404: u8 = ((v39399 as u64) << v39403 as i32)
        as u8;
    let mut v39405: u8 = ((v39404 as u64) << 1 as u64)
        as u8;
    let mut v39406: u8 = (v39405 as u64
        & 100 as u64 as u64) as u8;
    let mut v39407: u64 = v39396
        .wrapping_add(18446744072017982766 as u64 as u64);
    let mut v39408: u64 = profile_read((*s).ctx, v39407, 4 as u64);
    let mut v39409: u32 = v39408 as u32;
    let mut v39410: u32 = (v39409 as u64
        ^ 2885863445 as u64 as u64) as u32;
    let mut v39411: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v39412: u32 = v39411 as u32;
    let mut v39413: u32 = (v39410 as u64 & v39412 as u64) as u32;
    let mut v39414: u32 = ((v39413 as u64) << 1 as u64)
        as u32;
    let mut v39415: u32 = (v39414 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v39416: u32 = (v39413 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v39417: u32 = (v39416 as u64).wrapping_sub(v39415 as u64)
        as u32;
    let mut v39418: u8 = (v39393 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v39419: u8 = (v39418 as u64).wrapping_sub(v39400 as u64)
        as u8;
    let mut v39420: u8 = (v39404 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v39421: u8 = (v39420 as u64).wrapping_sub(v39406 as u64)
        as u8;
    let mut v39422: u32 = (v39417 as u64 >> 1 as u64)
        as u32;
    let mut v39423: u8 = (v39421 as u64 ^ v39419 as u64) as u8;
    let mut v39424: u8 = (v39423 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v39425: u8 = (v39424 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v39426: u32 = v39425 as u32;
    let mut v39427: u64 = v39425 as u64;
    let mut v39428: u32 = (v39426 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v39429: u32 = ((v39426 as u64) << 1 as u64)
        as u32;
    let mut v39430: u32 = (v39429 as u64
        & 500 as u64 as u64) as u32;
    let mut v39431: u32 = (v39428 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v39432: u32 = (v39431 as u64).wrapping_add(v39430 as u64)
        as u32;
    let mut v39433: u64 = v39432 as u64;
    let mut v39434: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39435: u32 = (v39422 as u64 ^ v39409 as u64) as u32;
    let mut v39436: u32 = (v39435 as u64
        ^ 2724497021 as u64 as u64) as u32;
    let mut v39437: u64 = v39427 << 2 as u64;
    let mut v39438: u64 = v39437.wrapping_add(v39434);
    profile_write((*s).ctx, v39438, 4 as u64, v39433);
    let mut v39440: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v39441: u32 = v39440 as u32;
    let mut v39442: u32 = (v39436 as u64 & v39441 as u64) as u32;
    let mut v39443: u32 = ((v39442 as u64) << 1 as u64)
        as u32;
    let mut v39444: u32 = (v39443 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v39445: u32 = (v39442 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v39446: u32 = (v39445 as u64).wrapping_sub(v39444 as u64)
        as u32;
    let mut v39447: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v39448: u32 = v39447 as u32;
    let mut v39449: u32 = (v39436 as u64 & v39448 as u64) as u32;
    let mut v39450: u32 = ((v39449 as u64) << 1 as u64)
        as u32;
    let mut v39451: u32 = (v39450 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v39452: u32 = (v39449 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v39453: u32 = (v39452 as u64).wrapping_sub(v39451 as u64)
        as u32;
    let mut v39454: u32 = (v39446 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v39455: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v39456: u32 = v39455 as u32;
    let mut v39457: u32 = (v39456 as u64
        & 31 as u64 as u64) as u32;
    let mut v39458: u32 = ((v39454 as u64) << v39457) as u32;
    let mut v39459: u32 = ((v39458 as u64) << 1 as u64)
        as u32;
    let mut v39460: u32 = (v39459 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v39461: u32 = (v39453 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v39462: u32 = (v39458 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v39463: u32 = (v39462 as u64).wrapping_sub(v39460 as u64)
        as u32;
    let mut v39464: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v39465: u32 = v39464 as u32;
    let mut v39466: u32 = (v39465 as u64
        & 31 as u64 as u64) as u32;
    let mut v39467: u32 = (v39461 as u64 >> v39466) as u32;
    let mut v39468: u32 = ((v39467 as u64) << 1 as u64)
        as u32;
    let mut v39469: u32 = (v39468 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v39470: u32 = (v39467 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v39471: u32 = (v39470 as u64).wrapping_sub(v39469 as u64)
        as u32;
    let mut v39472: u32 = (v39471 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v39473: u32 = (v39463 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v39474: u32 = (v39473 as u64 | v39472 as u64) as u32;
    let mut v39475: u32 = ((v39474 as u64) << 1 as u64)
        as u32;
    let mut v39476: u32 = (v39475 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v39477: u32 = (v39474 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v39478: u32 = (v39477 as u64).wrapping_sub(v39476 as u64)
        as u32;
    let mut v39479: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v39480: u64 = v39479 ^ (*s).v14059;
    let mut v39481: u32 = v39480 as u32;
    let mut v39482: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39483: u64 = v39437.wrapping_add(v39482);
    let mut v39484: u64 = profile_read((*s).ctx, v39483, 1 as u64);
    let mut v39485: u32 = (v39478 as u64 ^ v39481 as u64) as u32;
    let mut v39486: u32 = (v39485 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v39487: u64 = v39486 as u64;
    let mut v39488: u64 = v39484 << 2 as u64;
    let mut v39489: u64 = v39488 & 1020 as u64 as u64;
    let mut v39490: u64 = v39489.wrapping_add(v39482);
    profile_write((*s).ctx, v39490, 4 as u64, v39487);
    let mut v39492: u64 = (*s)
        .v14058
        .wrapping_add(384 as u64 as u64);
    let mut v39493: u64 = profile_read((*s).ctx, v39492, 4 as u64);
    let mut v39494: u64 = v39493 ^ (*s).v14157;
    let mut v39495: u32 = v39494 as u32;
    let mut v39496: u32 = (v39495 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v39497: u64 = v39496 as u64;
    let mut v39498: u64 = v39358
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v39498);
    let mut v39500: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v39501: u32 = (v39364 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v39502: u64 = v39437.wrapping_add(v39500);
    profile_write((*s).ctx, v39502, 4 as u64, v39497);
    let mut v39504: u64 = v39501 as i32 as u64;
    let mut v39505: u64 = v39504 << 2 as u64;
    let mut v39506: u64 = v39505.wrapping_add((*s).v61);
    let mut v39507: u64 = profile_read((*s).ctx, v39506, 4 as u64);
    let mut v39508: u64 = v39507
        & 4294967295 as u64 as u64;
    let mut v39509: u8 = ((v39508 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v39509 != 0 {
        return 187 as u32
    } else {
        (*s).v68 = 199674 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_187(mut s: *mut forward_state) -> u32 {
    let mut v39511: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v39512: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v39513: u32 = v39512 as u32;
    let mut v39514: u32 = (v39513 as u64
        & 167 as u64 as u64) as u32;
    let mut v39515: u32 = ((v39513 as u64) << 1 as u64)
        as u32;
    let mut v39516: u32 = (v39515 as u64
        & 10 as u64 as u64) as u32;
    let mut v39517: u32 = v39511 as u32;
    let mut v39518: u32 = (v39517 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v39519: u32 = (v39514 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v39520: u32 = (v39519 as u64).wrapping_sub(v39516 as u64)
        as u32;
    let mut v39521: u64 = v39518 as i32 as u64;
    let mut v39522: u32 = (v39520 as u64 >> 1 as u64)
        as u32;
    let mut v39523: u32 = (v39522 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v39524: u32 = ((v39523 as u64) << 1 as u64)
        as u32;
    let mut v39525: u32 = (v39524 as u64
        & 96 as u64 as u64) as u32;
    let mut v39526: u32 = (v39523 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v39527: u32 = (v39526 as u64).wrapping_sub(v39525 as u64)
        as u32;
    let mut v39528: u32 = (v39527 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v39529: u32 = ((v39528 as u64) << 1 as u64)
        as u32;
    let mut v39530: u32 = (v39529 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v39531: u32 = (v39528 as u64).wrapping_sub(v39530 as u64)
        as u32;
    let mut v39532: u32 = (v39531 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v39533: u32 = (v39532 as u64
        ^ 428247242 as u64 as u64) as u32;
    let mut v39534: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v39535: u32 = v39534 as u32;
    let mut v39536: u32 = (v39533 as u64 & v39535 as u64) as u32;
    let mut v39537: u32 = ((v39536 as u64) << 1 as u64)
        as u32;
    let mut v39538: u32 = (v39537 as u64
        & 206 as u64 as u64) as u32;
    let mut v39539: u32 = (v39536 as u64).wrapping_sub(v39538 as u64)
        as u32;
    let mut v39540: u8 = v39539 as u8;
    let mut v39541: u8 = (v39540 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v39542: u8 = (v39541 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v39543: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v39544: u8 = v39543 as u8;
    let mut v39545: u8 = (v39544 as u64
        & 31 as u64 as u64) as u8;
    let mut v39546: u8 = (v39542 as u64 >> v39545 as i32)
        as u8;
    let mut v39547: u64 = v39521 << 3 as u64;
    let mut v39548: u64 = v39547.wrapping_add((*s).v84);
    let mut v39549: u64 = profile_read((*s).ctx, v39548, 8 as u64);
    let mut v39550: u8 = ((v39546 as u64) << 1 as u64)
        as u8;
    let mut v39551: u8 = v39532 as u8;
    let mut v39552: u8 = (v39551 as u64
        ^ 202 as u64 as u64) as u8;
    let mut v39553: u8 = (v39550 as u64
        & 20 as u64 as u64) as u8;
    let mut v39554: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v39555: u8 = v39554 as u8;
    let mut v39556: u8 = (v39555 as u64
        & 31 as u64 as u64) as u8;
    let mut v39557: u8 = ((v39552 as u64) << v39556 as i32)
        as u8;
    let mut v39558: u8 = ((v39557 as u64) << 1 as u64)
        as u8;
    let mut v39559: u8 = (v39558 as u64
        & 100 as u64 as u64) as u8;
    let mut v39560: u64 = v39549
        .wrapping_add(18446744072017982762 as u64 as u64);
    let mut v39561: u64 = profile_read((*s).ctx, v39560, 4 as u64);
    let mut v39562: u32 = v39561 as u32;
    let mut v39563: u32 = (v39562 as u64
        ^ 2885863444 as u64 as u64) as u32;
    let mut v39564: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v39565: u32 = v39564 as u32;
    let mut v39566: u32 = (v39563 as u64 & v39565 as u64) as u32;
    let mut v39567: u32 = ((v39566 as u64) << 1 as u64)
        as u32;
    let mut v39568: u32 = (v39567 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v39569: u32 = (v39566 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v39570: u32 = (v39569 as u64).wrapping_sub(v39568 as u64)
        as u32;
    let mut v39571: u8 = (v39546 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v39572: u8 = (v39571 as u64).wrapping_sub(v39553 as u64)
        as u8;
    let mut v39573: u8 = (v39557 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v39574: u8 = (v39573 as u64).wrapping_sub(v39559 as u64)
        as u8;
    let mut v39575: u32 = (v39570 as u64 >> 1 as u64)
        as u32;
    let mut v39576: u8 = (v39574 as u64 ^ v39572 as u64) as u8;
    let mut v39577: u8 = (v39576 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v39578: u8 = (v39577 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v39579: u32 = v39578 as u32;
    let mut v39580: u64 = v39578 as u64;
    let mut v39581: u32 = (v39579 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v39582: u32 = ((v39579 as u64) << 1 as u64)
        as u32;
    let mut v39583: u32 = (v39582 as u64
        & 500 as u64 as u64) as u32;
    let mut v39584: u32 = (v39581 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v39585: u32 = (v39584 as u64).wrapping_add(v39583 as u64)
        as u32;
    let mut v39586: u64 = v39585 as u64;
    let mut v39587: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39588: u32 = (v39575 as u64 ^ v39562 as u64) as u32;
    let mut v39589: u32 = (v39588 as u64
        ^ 2724497020 as u64 as u64) as u32;
    let mut v39590: u64 = v39580 << 2 as u64;
    let mut v39591: u64 = v39590.wrapping_add(v39587);
    profile_write((*s).ctx, v39591, 4 as u64, v39586);
    let mut v39593: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v39594: u32 = v39593 as u32;
    let mut v39595: u32 = (v39589 as u64 & v39594 as u64) as u32;
    let mut v39596: u32 = ((v39595 as u64) << 1 as u64)
        as u32;
    let mut v39597: u32 = (v39596 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v39598: u32 = (v39595 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v39599: u32 = (v39598 as u64).wrapping_sub(v39597 as u64)
        as u32;
    let mut v39600: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v39601: u32 = v39600 as u32;
    let mut v39602: u32 = (v39589 as u64 & v39601 as u64) as u32;
    let mut v39603: u32 = ((v39602 as u64) << 1 as u64)
        as u32;
    let mut v39604: u32 = (v39603 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v39605: u32 = (v39602 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v39606: u32 = (v39605 as u64).wrapping_sub(v39604 as u64)
        as u32;
    let mut v39607: u32 = (v39599 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v39608: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v39609: u32 = v39608 as u32;
    let mut v39610: u32 = (v39609 as u64
        & 31 as u64 as u64) as u32;
    let mut v39611: u32 = ((v39607 as u64) << v39610) as u32;
    let mut v39612: u32 = ((v39611 as u64) << 1 as u64)
        as u32;
    let mut v39613: u32 = (v39612 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v39614: u32 = (v39606 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v39615: u32 = (v39611 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v39616: u32 = (v39615 as u64).wrapping_sub(v39613 as u64)
        as u32;
    let mut v39617: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v39618: u32 = v39617 as u32;
    let mut v39619: u32 = (v39618 as u64
        & 31 as u64 as u64) as u32;
    let mut v39620: u32 = (v39614 as u64 >> v39619) as u32;
    let mut v39621: u32 = ((v39620 as u64) << 1 as u64)
        as u32;
    let mut v39622: u32 = (v39621 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v39623: u32 = (v39620 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v39624: u32 = (v39623 as u64).wrapping_sub(v39622 as u64)
        as u32;
    let mut v39625: u32 = (v39624 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v39626: u32 = (v39616 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v39627: u32 = (v39626 as u64 | v39625 as u64) as u32;
    let mut v39628: u32 = ((v39627 as u64) << 1 as u64)
        as u32;
    let mut v39629: u32 = (v39628 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v39630: u32 = (v39627 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v39631: u32 = (v39630 as u64).wrapping_sub(v39629 as u64)
        as u32;
    let mut v39632: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v39633: u64 = v39632 ^ (*s).v14059;
    let mut v39634: u32 = v39633 as u32;
    let mut v39635: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39636: u64 = v39590.wrapping_add(v39635);
    let mut v39637: u64 = profile_read((*s).ctx, v39636, 1 as u64);
    let mut v39638: u32 = (v39631 as u64 ^ v39634 as u64) as u32;
    let mut v39639: u32 = (v39638 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v39640: u64 = v39639 as u64;
    let mut v39641: u64 = v39637 << 2 as u64;
    let mut v39642: u64 = v39641 & 1020 as u64 as u64;
    let mut v39643: u64 = v39642.wrapping_add(v39635);
    profile_write((*s).ctx, v39643, 4 as u64, v39640);
    let mut v39645: u64 = (*s)
        .v14058
        .wrapping_add(388 as u64 as u64);
    let mut v39646: u64 = profile_read((*s).ctx, v39645, 4 as u64);
    let mut v39647: u64 = v39646 ^ (*s).v14157;
    let mut v39648: u32 = v39647 as u32;
    let mut v39649: u32 = (v39648 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v39650: u64 = v39649 as u64;
    let mut v39651: u64 = v39511
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v39651);
    let mut v39653: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v39654: u32 = (v39517 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v39655: u64 = v39590.wrapping_add(v39653);
    profile_write((*s).ctx, v39655, 4 as u64, v39650);
    let mut v39657: u64 = v39654 as i32 as u64;
    let mut v39658: u64 = v39657 << 2 as u64;
    let mut v39659: u64 = v39658.wrapping_add((*s).v61);
    let mut v39660: u64 = profile_read((*s).ctx, v39659, 4 as u64);
    let mut v39661: u64 = v39660
        & 4294967295 as u64 as u64;
    let mut v39662: u8 = ((v39661 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v39662 != 0 {
        return 188 as u32
    } else {
        (*s).v68 = 199826 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_188(mut s: *mut forward_state) -> u32 {
    let mut v39664: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v39665: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v39666: u32 = v39665 as u32;
    let mut v39667: u32 = (v39666 as u64
        & 168 as u64 as u64) as u32;
    let mut v39668: u32 = ((v39666 as u64) << 1 as u64)
        as u32;
    let mut v39669: u32 = (v39668 as u64
        & 16 as u64 as u64) as u32;
    let mut v39670: u32 = v39664 as u32;
    let mut v39671: u32 = (v39670 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v39672: u32 = (v39667 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v39673: u32 = (v39672 as u64).wrapping_sub(v39669 as u64)
        as u32;
    let mut v39674: u64 = v39671 as i32 as u64;
    let mut v39675: u32 = (v39673 as u64 >> 1 as u64)
        as u32;
    let mut v39676: u32 = (v39675 as u64
        & 126 as u64 as u64) as u32;
    let mut v39677: u32 = (v39676 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v39678: u32 = ((v39677 as u64) << 1 as u64)
        as u32;
    let mut v39679: u32 = (v39678 as u64
        & 96 as u64 as u64) as u32;
    let mut v39680: u32 = (v39677 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v39681: u32 = (v39680 as u64).wrapping_sub(v39679 as u64)
        as u32;
    let mut v39682: u32 = (v39681 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v39683: u32 = ((v39682 as u64) << 1 as u64)
        as u32;
    let mut v39684: u32 = (v39683 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v39685: u32 = (v39682 as u64).wrapping_sub(v39684 as u64)
        as u32;
    let mut v39686: u32 = (v39685 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v39687: u32 = (v39686 as u64
        ^ 428247237 as u64 as u64) as u32;
    let mut v39688: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v39689: u32 = v39688 as u32;
    let mut v39690: u32 = (v39687 as u64 & v39689 as u64) as u32;
    let mut v39691: u32 = ((v39690 as u64) << 1 as u64)
        as u32;
    let mut v39692: u32 = (v39691 as u64
        & 206 as u64 as u64) as u32;
    let mut v39693: u32 = (v39690 as u64).wrapping_sub(v39692 as u64)
        as u32;
    let mut v39694: u8 = v39693 as u8;
    let mut v39695: u8 = (v39694 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v39696: u8 = (v39695 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v39697: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v39698: u8 = v39697 as u8;
    let mut v39699: u8 = (v39698 as u64
        & 31 as u64 as u64) as u8;
    let mut v39700: u8 = (v39696 as u64 >> v39699 as i32)
        as u8;
    let mut v39701: u64 = v39674 << 3 as u64;
    let mut v39702: u64 = v39701.wrapping_add((*s).v84);
    let mut v39703: u64 = profile_read((*s).ctx, v39702, 8 as u64);
    let mut v39704: u8 = ((v39700 as u64) << 1 as u64)
        as u8;
    let mut v39705: u8 = v39686 as u8;
    let mut v39706: u8 = (v39705 as u64
        ^ 197 as u64 as u64) as u8;
    let mut v39707: u8 = (v39704 as u64
        & 20 as u64 as u64) as u8;
    let mut v39708: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v39709: u8 = v39708 as u8;
    let mut v39710: u8 = (v39709 as u64
        & 31 as u64 as u64) as u8;
    let mut v39711: u8 = ((v39706 as u64) << v39710 as i32)
        as u8;
    let mut v39712: u8 = ((v39711 as u64) << 1 as u64)
        as u8;
    let mut v39713: u8 = (v39712 as u64
        & 100 as u64 as u64) as u8;
    let mut v39714: u64 = v39703
        .wrapping_add(18446744072017982758 as u64 as u64);
    let mut v39715: u64 = profile_read((*s).ctx, v39714, 4 as u64);
    let mut v39716: u32 = v39715 as u32;
    let mut v39717: u32 = (v39716 as u64
        ^ 2885863451 as u64 as u64) as u32;
    let mut v39718: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v39719: u32 = v39718 as u32;
    let mut v39720: u32 = (v39717 as u64 & v39719 as u64) as u32;
    let mut v39721: u32 = ((v39720 as u64) << 1 as u64)
        as u32;
    let mut v39722: u32 = (v39721 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v39723: u32 = (v39720 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v39724: u32 = (v39723 as u64).wrapping_sub(v39722 as u64)
        as u32;
    let mut v39725: u8 = (v39700 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v39726: u8 = (v39725 as u64).wrapping_sub(v39707 as u64)
        as u8;
    let mut v39727: u8 = (v39711 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v39728: u8 = (v39727 as u64).wrapping_sub(v39713 as u64)
        as u8;
    let mut v39729: u32 = (v39724 as u64 >> 1 as u64)
        as u32;
    let mut v39730: u8 = (v39728 as u64 ^ v39726 as u64) as u8;
    let mut v39731: u8 = (v39730 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v39732: u8 = (v39731 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v39733: u32 = v39732 as u32;
    let mut v39734: u64 = v39732 as u64;
    let mut v39735: u32 = (v39733 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v39736: u32 = ((v39733 as u64) << 1 as u64)
        as u32;
    let mut v39737: u32 = (v39736 as u64
        & 500 as u64 as u64) as u32;
    let mut v39738: u32 = (v39735 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v39739: u32 = (v39738 as u64).wrapping_add(v39737 as u64)
        as u32;
    let mut v39740: u64 = v39739 as u64;
    let mut v39741: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39742: u32 = (v39729 as u64 ^ v39716 as u64) as u32;
    let mut v39743: u32 = (v39742 as u64
        ^ 2724497011 as u64 as u64) as u32;
    let mut v39744: u64 = v39734 << 2 as u64;
    let mut v39745: u64 = v39744.wrapping_add(v39741);
    profile_write((*s).ctx, v39745, 4 as u64, v39740);
    let mut v39747: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v39748: u32 = v39747 as u32;
    let mut v39749: u32 = (v39743 as u64 & v39748 as u64) as u32;
    let mut v39750: u32 = ((v39749 as u64) << 1 as u64)
        as u32;
    let mut v39751: u32 = (v39750 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v39752: u32 = (v39749 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v39753: u32 = (v39752 as u64).wrapping_sub(v39751 as u64)
        as u32;
    let mut v39754: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v39755: u32 = v39754 as u32;
    let mut v39756: u32 = (v39743 as u64 & v39755 as u64) as u32;
    let mut v39757: u32 = ((v39756 as u64) << 1 as u64)
        as u32;
    let mut v39758: u32 = (v39757 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v39759: u32 = (v39756 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v39760: u32 = (v39759 as u64).wrapping_sub(v39758 as u64)
        as u32;
    let mut v39761: u32 = (v39753 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v39762: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v39763: u32 = v39762 as u32;
    let mut v39764: u32 = (v39763 as u64
        & 31 as u64 as u64) as u32;
    let mut v39765: u32 = ((v39761 as u64) << v39764) as u32;
    let mut v39766: u32 = ((v39765 as u64) << 1 as u64)
        as u32;
    let mut v39767: u32 = (v39766 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v39768: u32 = (v39760 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v39769: u32 = (v39765 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v39770: u32 = (v39769 as u64).wrapping_sub(v39767 as u64)
        as u32;
    let mut v39771: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v39772: u32 = v39771 as u32;
    let mut v39773: u32 = (v39772 as u64
        & 31 as u64 as u64) as u32;
    let mut v39774: u32 = (v39768 as u64 >> v39773) as u32;
    let mut v39775: u32 = ((v39774 as u64) << 1 as u64)
        as u32;
    let mut v39776: u32 = (v39775 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v39777: u32 = (v39774 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v39778: u32 = (v39777 as u64).wrapping_sub(v39776 as u64)
        as u32;
    let mut v39779: u32 = (v39778 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v39780: u32 = (v39770 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v39781: u32 = (v39780 as u64 | v39779 as u64) as u32;
    let mut v39782: u32 = ((v39781 as u64) << 1 as u64)
        as u32;
    let mut v39783: u32 = (v39782 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v39784: u32 = (v39781 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v39785: u32 = (v39784 as u64).wrapping_sub(v39783 as u64)
        as u32;
    let mut v39786: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v39787: u64 = v39786 ^ (*s).v14059;
    let mut v39788: u32 = v39787 as u32;
    let mut v39789: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39790: u64 = v39744.wrapping_add(v39789);
    let mut v39791: u64 = profile_read((*s).ctx, v39790, 1 as u64);
    let mut v39792: u32 = (v39785 as u64 ^ v39788 as u64) as u32;
    let mut v39793: u32 = (v39792 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v39794: u64 = v39793 as u64;
    let mut v39795: u64 = v39791 << 2 as u64;
    let mut v39796: u64 = v39795 & 1020 as u64 as u64;
    let mut v39797: u64 = v39796.wrapping_add(v39789);
    profile_write((*s).ctx, v39797, 4 as u64, v39794);
    let mut v39799: u64 = (*s)
        .v14058
        .wrapping_add(440 as u64 as u64);
    let mut v39800: u64 = profile_read((*s).ctx, v39799, 4 as u64);
    let mut v39801: u64 = v39800 ^ (*s).v14157;
    let mut v39802: u32 = v39801 as u32;
    let mut v39803: u32 = (v39802 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v39804: u64 = v39803 as u64;
    let mut v39805: u64 = v39664
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v39805);
    let mut v39807: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v39808: u32 = (v39670 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v39809: u64 = v39744.wrapping_add(v39807);
    profile_write((*s).ctx, v39809, 4 as u64, v39804);
    let mut v39811: u64 = v39808 as i32 as u64;
    let mut v39812: u64 = v39811 << 2 as u64;
    let mut v39813: u64 = v39812.wrapping_add((*s).v61);
    let mut v39814: u64 = profile_read((*s).ctx, v39813, 4 as u64);
    let mut v39815: u64 = v39814
        & 4294967295 as u64 as u64;
    let mut v39816: u8 = ((v39815 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v39816 != 0 {
        return 189 as u32
    } else {
        (*s).v68 = 199978 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_189(mut s: *mut forward_state) -> u32 {
    let mut v39818: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v39819: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v39820: u32 = v39819 as u32;
    let mut v39821: u32 = (v39820 as u64
        & 169 as u64 as u64) as u32;
    let mut v39822: u32 = ((v39820 as u64) << 1 as u64)
        as u32;
    let mut v39823: u32 = (v39822 as u64
        & 18 as u64 as u64) as u32;
    let mut v39824: u32 = v39818 as u32;
    let mut v39825: u32 = (v39824 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v39826: u32 = (v39821 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v39827: u32 = (v39826 as u64).wrapping_sub(v39823 as u64)
        as u32;
    let mut v39828: u64 = v39825 as i32 as u64;
    let mut v39829: u32 = (v39827 as u64 >> 1 as u64)
        as u32;
    let mut v39830: u32 = (v39829 as u64
        & 127 as u64 as u64) as u32;
    let mut v39831: u32 = (v39830 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v39832: u32 = ((v39831 as u64) << 1 as u64)
        as u32;
    let mut v39833: u32 = (v39832 as u64
        & 96 as u64 as u64) as u32;
    let mut v39834: u32 = (v39831 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v39835: u32 = (v39834 as u64).wrapping_sub(v39833 as u64)
        as u32;
    let mut v39836: u32 = (v39835 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v39837: u32 = ((v39836 as u64) << 1 as u64)
        as u32;
    let mut v39838: u32 = (v39837 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v39839: u32 = (v39836 as u64).wrapping_sub(v39838 as u64)
        as u32;
    let mut v39840: u32 = (v39839 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v39841: u32 = (v39840 as u64
        ^ 428247236 as u64 as u64) as u32;
    let mut v39842: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v39843: u32 = v39842 as u32;
    let mut v39844: u32 = (v39841 as u64 & v39843 as u64) as u32;
    let mut v39845: u32 = ((v39844 as u64) << 1 as u64)
        as u32;
    let mut v39846: u32 = (v39845 as u64
        & 206 as u64 as u64) as u32;
    let mut v39847: u32 = (v39844 as u64).wrapping_sub(v39846 as u64)
        as u32;
    let mut v39848: u8 = v39847 as u8;
    let mut v39849: u8 = (v39848 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v39850: u8 = (v39849 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v39851: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v39852: u8 = v39851 as u8;
    let mut v39853: u8 = (v39852 as u64
        & 31 as u64 as u64) as u8;
    let mut v39854: u8 = (v39850 as u64 >> v39853 as i32)
        as u8;
    let mut v39855: u64 = v39828 << 3 as u64;
    let mut v39856: u64 = v39855.wrapping_add((*s).v84);
    let mut v39857: u64 = profile_read((*s).ctx, v39856, 8 as u64);
    let mut v39858: u8 = ((v39854 as u64) << 1 as u64)
        as u8;
    let mut v39859: u8 = v39840 as u8;
    let mut v39860: u8 = (v39859 as u64
        ^ 196 as u64 as u64) as u8;
    let mut v39861: u8 = (v39858 as u64
        & 20 as u64 as u64) as u8;
    let mut v39862: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v39863: u8 = v39862 as u8;
    let mut v39864: u8 = (v39863 as u64
        & 31 as u64 as u64) as u8;
    let mut v39865: u8 = ((v39860 as u64) << v39864 as i32)
        as u8;
    let mut v39866: u8 = ((v39865 as u64) << 1 as u64)
        as u8;
    let mut v39867: u8 = (v39866 as u64
        & 100 as u64 as u64) as u8;
    let mut v39868: u64 = v39857
        .wrapping_add(18446744072017982754 as u64 as u64);
    let mut v39869: u64 = profile_read((*s).ctx, v39868, 4 as u64);
    let mut v39870: u32 = v39869 as u32;
    let mut v39871: u32 = (v39870 as u64
        ^ 2885863450 as u64 as u64) as u32;
    let mut v39872: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v39873: u32 = v39872 as u32;
    let mut v39874: u32 = (v39871 as u64 & v39873 as u64) as u32;
    let mut v39875: u32 = ((v39874 as u64) << 1 as u64)
        as u32;
    let mut v39876: u32 = (v39875 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v39877: u32 = (v39874 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v39878: u32 = (v39877 as u64).wrapping_sub(v39876 as u64)
        as u32;
    let mut v39879: u8 = (v39854 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v39880: u8 = (v39879 as u64).wrapping_sub(v39861 as u64)
        as u8;
    let mut v39881: u8 = (v39865 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v39882: u8 = (v39881 as u64).wrapping_sub(v39867 as u64)
        as u8;
    let mut v39883: u32 = (v39878 as u64 >> 1 as u64)
        as u32;
    let mut v39884: u8 = (v39882 as u64 ^ v39880 as u64) as u8;
    let mut v39885: u8 = (v39884 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v39886: u8 = (v39885 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v39887: u32 = v39886 as u32;
    let mut v39888: u64 = v39886 as u64;
    let mut v39889: u32 = (v39887 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v39890: u32 = ((v39887 as u64) << 1 as u64)
        as u32;
    let mut v39891: u32 = (v39890 as u64
        & 500 as u64 as u64) as u32;
    let mut v39892: u32 = (v39889 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v39893: u32 = (v39892 as u64).wrapping_add(v39891 as u64)
        as u32;
    let mut v39894: u64 = v39893 as u64;
    let mut v39895: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39896: u32 = (v39883 as u64 ^ v39870 as u64) as u32;
    let mut v39897: u32 = (v39896 as u64
        ^ 2724497010 as u64 as u64) as u32;
    let mut v39898: u64 = v39888 << 2 as u64;
    let mut v39899: u64 = v39898.wrapping_add(v39895);
    profile_write((*s).ctx, v39899, 4 as u64, v39894);
    let mut v39901: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v39902: u32 = v39901 as u32;
    let mut v39903: u32 = (v39897 as u64 & v39902 as u64) as u32;
    let mut v39904: u32 = ((v39903 as u64) << 1 as u64)
        as u32;
    let mut v39905: u32 = (v39904 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v39906: u32 = (v39903 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v39907: u32 = (v39906 as u64).wrapping_sub(v39905 as u64)
        as u32;
    let mut v39908: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v39909: u32 = v39908 as u32;
    let mut v39910: u32 = (v39897 as u64 & v39909 as u64) as u32;
    let mut v39911: u32 = ((v39910 as u64) << 1 as u64)
        as u32;
    let mut v39912: u32 = (v39911 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v39913: u32 = (v39910 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v39914: u32 = (v39913 as u64).wrapping_sub(v39912 as u64)
        as u32;
    let mut v39915: u32 = (v39907 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v39916: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v39917: u32 = v39916 as u32;
    let mut v39918: u32 = (v39917 as u64
        & 31 as u64 as u64) as u32;
    let mut v39919: u32 = ((v39915 as u64) << v39918) as u32;
    let mut v39920: u32 = ((v39919 as u64) << 1 as u64)
        as u32;
    let mut v39921: u32 = (v39920 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v39922: u32 = (v39914 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v39923: u32 = (v39919 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v39924: u32 = (v39923 as u64).wrapping_sub(v39921 as u64)
        as u32;
    let mut v39925: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v39926: u32 = v39925 as u32;
    let mut v39927: u32 = (v39926 as u64
        & 31 as u64 as u64) as u32;
    let mut v39928: u32 = (v39922 as u64 >> v39927) as u32;
    let mut v39929: u32 = ((v39928 as u64) << 1 as u64)
        as u32;
    let mut v39930: u32 = (v39929 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v39931: u32 = (v39928 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v39932: u32 = (v39931 as u64).wrapping_sub(v39930 as u64)
        as u32;
    let mut v39933: u32 = (v39932 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v39934: u32 = (v39924 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v39935: u32 = (v39934 as u64 | v39933 as u64) as u32;
    let mut v39936: u32 = ((v39935 as u64) << 1 as u64)
        as u32;
    let mut v39937: u32 = (v39936 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v39938: u32 = (v39935 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v39939: u32 = (v39938 as u64).wrapping_sub(v39937 as u64)
        as u32;
    let mut v39940: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v39941: u64 = v39940 ^ (*s).v14059;
    let mut v39942: u32 = v39941 as u32;
    let mut v39943: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v39944: u64 = v39898.wrapping_add(v39943);
    let mut v39945: u64 = profile_read((*s).ctx, v39944, 1 as u64);
    let mut v39946: u32 = (v39939 as u64 ^ v39942 as u64) as u32;
    let mut v39947: u32 = (v39946 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v39948: u64 = v39947 as u64;
    let mut v39949: u64 = v39945 << 2 as u64;
    let mut v39950: u64 = v39949 & 1020 as u64 as u64;
    let mut v39951: u64 = v39950.wrapping_add(v39943);
    profile_write((*s).ctx, v39951, 4 as u64, v39948);
    let mut v39953: u64 = (*s)
        .v14058
        .wrapping_add(444 as u64 as u64);
    let mut v39954: u64 = profile_read((*s).ctx, v39953, 4 as u64);
    let mut v39955: u64 = v39954 ^ (*s).v14157;
    let mut v39956: u32 = v39955 as u32;
    let mut v39957: u32 = (v39956 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v39958: u64 = v39957 as u64;
    let mut v39959: u64 = v39818
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v39959);
    let mut v39961: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v39962: u32 = (v39824 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v39963: u64 = v39898.wrapping_add(v39961);
    profile_write((*s).ctx, v39963, 4 as u64, v39958);
    let mut v39965: u64 = v39962 as i32 as u64;
    let mut v39966: u64 = v39965 << 2 as u64;
    let mut v39967: u64 = v39966.wrapping_add((*s).v61);
    let mut v39968: u64 = profile_read((*s).ctx, v39967, 4 as u64);
    let mut v39969: u64 = v39968
        & 4294967295 as u64 as u64;
    let mut v39970: u8 = ((v39969 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v39970 != 0 {
        return 190 as u32
    } else {
        (*s).v68 = 200130 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_190(mut s: *mut forward_state) -> u32 {
    let mut v39972: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v39973: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v39974: u32 = v39973 as u32;
    let mut v39975: u32 = (v39974 as u64
        & 170 as u64 as u64) as u32;
    let mut v39976: u32 = ((v39974 as u64) << 1 as u64)
        as u32;
    let mut v39977: u32 = (v39976 as u64
        & 16 as u64 as u64) as u32;
    let mut v39978: u32 = v39972 as u32;
    let mut v39979: u32 = (v39978 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v39980: u32 = (v39975 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v39981: u32 = (v39980 as u64).wrapping_sub(v39977 as u64)
        as u32;
    let mut v39982: u64 = v39979 as i32 as u64;
    let mut v39983: u32 = (v39981 as u64 >> 1 as u64)
        as u32;
    let mut v39984: u32 = (v39983 as u64
        & 127 as u64 as u64) as u32;
    let mut v39985: u32 = (v39984 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v39986: u32 = ((v39985 as u64) << 1 as u64)
        as u32;
    let mut v39987: u32 = (v39986 as u64
        & 96 as u64 as u64) as u32;
    let mut v39988: u32 = (v39985 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v39989: u32 = (v39988 as u64).wrapping_sub(v39987 as u64)
        as u32;
    let mut v39990: u32 = (v39989 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v39991: u32 = ((v39990 as u64) << 1 as u64)
        as u32;
    let mut v39992: u32 = (v39991 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v39993: u32 = (v39990 as u64).wrapping_sub(v39992 as u64)
        as u32;
    let mut v39994: u32 = (v39993 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v39995: u32 = (v39994 as u64
        ^ 428247239 as u64 as u64) as u32;
    let mut v39996: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v39997: u32 = v39996 as u32;
    let mut v39998: u32 = (v39995 as u64 & v39997 as u64) as u32;
    let mut v39999: u32 = ((v39998 as u64) << 1 as u64)
        as u32;
    let mut v40000: u32 = (v39999 as u64
        & 206 as u64 as u64) as u32;
    let mut v40001: u32 = (v39998 as u64).wrapping_sub(v40000 as u64)
        as u32;
    let mut v40002: u8 = v40001 as u8;
    let mut v40003: u8 = (v40002 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v40004: u8 = (v40003 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v40005: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v40006: u8 = v40005 as u8;
    let mut v40007: u8 = (v40006 as u64
        & 31 as u64 as u64) as u8;
    let mut v40008: u8 = (v40004 as u64 >> v40007 as i32)
        as u8;
    let mut v40009: u64 = v39982 << 3 as u64;
    let mut v40010: u64 = v40009.wrapping_add((*s).v84);
    let mut v40011: u64 = profile_read((*s).ctx, v40010, 8 as u64);
    let mut v40012: u8 = ((v40008 as u64) << 1 as u64)
        as u8;
    let mut v40013: u8 = v39994 as u8;
    let mut v40014: u8 = (v40013 as u64
        ^ 199 as u64 as u64) as u8;
    let mut v40015: u8 = (v40012 as u64
        & 20 as u64 as u64) as u8;
    let mut v40016: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v40017: u8 = v40016 as u8;
    let mut v40018: u8 = (v40017 as u64
        & 31 as u64 as u64) as u8;
    let mut v40019: u8 = ((v40014 as u64) << v40018 as i32)
        as u8;
    let mut v40020: u8 = ((v40019 as u64) << 1 as u64)
        as u8;
    let mut v40021: u8 = (v40020 as u64
        & 100 as u64 as u64) as u8;
    let mut v40022: u64 = v40011
        .wrapping_add(18446744072017982750 as u64 as u64);
    let mut v40023: u64 = profile_read((*s).ctx, v40022, 4 as u64);
    let mut v40024: u32 = v40023 as u32;
    let mut v40025: u32 = (v40024 as u64
        ^ 2885863449 as u64 as u64) as u32;
    let mut v40026: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v40027: u32 = v40026 as u32;
    let mut v40028: u32 = (v40025 as u64 & v40027 as u64) as u32;
    let mut v40029: u32 = ((v40028 as u64) << 1 as u64)
        as u32;
    let mut v40030: u32 = (v40029 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v40031: u32 = (v40028 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v40032: u32 = (v40031 as u64).wrapping_sub(v40030 as u64)
        as u32;
    let mut v40033: u8 = (v40008 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v40034: u8 = (v40033 as u64).wrapping_sub(v40015 as u64)
        as u8;
    let mut v40035: u8 = (v40019 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v40036: u8 = (v40035 as u64).wrapping_sub(v40021 as u64)
        as u8;
    let mut v40037: u32 = (v40032 as u64 >> 1 as u64)
        as u32;
    let mut v40038: u8 = (v40036 as u64 ^ v40034 as u64) as u8;
    let mut v40039: u8 = (v40038 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v40040: u8 = (v40039 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v40041: u32 = v40040 as u32;
    let mut v40042: u64 = v40040 as u64;
    let mut v40043: u32 = (v40041 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v40044: u32 = ((v40041 as u64) << 1 as u64)
        as u32;
    let mut v40045: u32 = (v40044 as u64
        & 500 as u64 as u64) as u32;
    let mut v40046: u32 = (v40043 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v40047: u32 = (v40046 as u64).wrapping_add(v40045 as u64)
        as u32;
    let mut v40048: u64 = v40047 as u64;
    let mut v40049: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40050: u32 = (v40037 as u64 ^ v40024 as u64) as u32;
    let mut v40051: u32 = (v40050 as u64
        ^ 2724497009 as u64 as u64) as u32;
    let mut v40052: u64 = v40042 << 2 as u64;
    let mut v40053: u64 = v40052.wrapping_add(v40049);
    profile_write((*s).ctx, v40053, 4 as u64, v40048);
    let mut v40055: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v40056: u32 = v40055 as u32;
    let mut v40057: u32 = (v40051 as u64 & v40056 as u64) as u32;
    let mut v40058: u32 = ((v40057 as u64) << 1 as u64)
        as u32;
    let mut v40059: u32 = (v40058 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v40060: u32 = (v40057 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v40061: u32 = (v40060 as u64).wrapping_sub(v40059 as u64)
        as u32;
    let mut v40062: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v40063: u32 = v40062 as u32;
    let mut v40064: u32 = (v40051 as u64 & v40063 as u64) as u32;
    let mut v40065: u32 = ((v40064 as u64) << 1 as u64)
        as u32;
    let mut v40066: u32 = (v40065 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v40067: u32 = (v40064 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v40068: u32 = (v40067 as u64).wrapping_sub(v40066 as u64)
        as u32;
    let mut v40069: u32 = (v40061 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v40070: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v40071: u32 = v40070 as u32;
    let mut v40072: u32 = (v40071 as u64
        & 31 as u64 as u64) as u32;
    let mut v40073: u32 = ((v40069 as u64) << v40072) as u32;
    let mut v40074: u32 = ((v40073 as u64) << 1 as u64)
        as u32;
    let mut v40075: u32 = (v40074 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v40076: u32 = (v40068 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v40077: u32 = (v40073 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v40078: u32 = (v40077 as u64).wrapping_sub(v40075 as u64)
        as u32;
    let mut v40079: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v40080: u32 = v40079 as u32;
    let mut v40081: u32 = (v40080 as u64
        & 31 as u64 as u64) as u32;
    let mut v40082: u32 = (v40076 as u64 >> v40081) as u32;
    let mut v40083: u32 = ((v40082 as u64) << 1 as u64)
        as u32;
    let mut v40084: u32 = (v40083 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v40085: u32 = (v40082 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v40086: u32 = (v40085 as u64).wrapping_sub(v40084 as u64)
        as u32;
    let mut v40087: u32 = (v40086 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v40088: u32 = (v40078 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v40089: u32 = (v40088 as u64 | v40087 as u64) as u32;
    let mut v40090: u32 = ((v40089 as u64) << 1 as u64)
        as u32;
    let mut v40091: u32 = (v40090 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v40092: u32 = (v40089 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v40093: u32 = (v40092 as u64).wrapping_sub(v40091 as u64)
        as u32;
    let mut v40094: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v40095: u64 = v40094 ^ (*s).v14059;
    let mut v40096: u32 = v40095 as u32;
    let mut v40097: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40098: u64 = v40052.wrapping_add(v40097);
    let mut v40099: u64 = profile_read((*s).ctx, v40098, 1 as u64);
    let mut v40100: u32 = (v40093 as u64 ^ v40096 as u64) as u32;
    let mut v40101: u32 = (v40100 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v40102: u64 = v40101 as u64;
    let mut v40103: u64 = v40099 << 2 as u64;
    let mut v40104: u64 = v40103 & 1020 as u64 as u64;
    let mut v40105: u64 = v40104.wrapping_add(v40097);
    profile_write((*s).ctx, v40105, 4 as u64, v40102);
    let mut v40107: u64 = (*s)
        .v14058
        .wrapping_add(432 as u64 as u64);
    let mut v40108: u64 = profile_read((*s).ctx, v40107, 4 as u64);
    let mut v40109: u64 = v40108 ^ (*s).v14157;
    let mut v40110: u32 = v40109 as u32;
    let mut v40111: u32 = (v40110 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v40112: u64 = v40111 as u64;
    let mut v40113: u64 = v39972
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v40113);
    let mut v40115: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v40116: u32 = (v39978 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v40117: u64 = v40052.wrapping_add(v40115);
    profile_write((*s).ctx, v40117, 4 as u64, v40112);
    let mut v40119: u64 = v40116 as i32 as u64;
    let mut v40120: u64 = v40119 << 2 as u64;
    let mut v40121: u64 = v40120.wrapping_add((*s).v61);
    let mut v40122: u64 = profile_read((*s).ctx, v40121, 4 as u64);
    let mut v40123: u64 = v40122
        & 4294967295 as u64 as u64;
    let mut v40124: u8 = ((v40123 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v40124 != 0 {
        return 191 as u32
    } else {
        (*s).v68 = 200282 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_191(mut s: *mut forward_state) -> u32 {
    let mut v40126: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v40127: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v40128: u32 = v40127 as u32;
    let mut v40129: u32 = (v40128 as u64
        & 171 as u64 as u64) as u32;
    let mut v40130: u32 = ((v40128 as u64) << 1 as u64)
        as u32;
    let mut v40131: u32 = (v40130 as u64
        & 18 as u64 as u64) as u32;
    let mut v40132: u32 = v40126 as u32;
    let mut v40133: u32 = (v40132 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v40134: u32 = (v40129 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v40135: u32 = (v40134 as u64).wrapping_sub(v40131 as u64)
        as u32;
    let mut v40136: u64 = v40133 as i32 as u64;
    let mut v40137: u32 = (v40135 as u64 >> 1 as u64)
        as u32;
    let mut v40138: u32 = (v40137 as u64
        & 127 as u64 as u64) as u32;
    let mut v40139: u32 = (v40138 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v40140: u32 = ((v40139 as u64) << 1 as u64)
        as u32;
    let mut v40141: u32 = (v40140 as u64
        & 96 as u64 as u64) as u32;
    let mut v40142: u32 = (v40139 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v40143: u32 = (v40142 as u64).wrapping_sub(v40141 as u64)
        as u32;
    let mut v40144: u32 = (v40143 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v40145: u32 = ((v40144 as u64) << 1 as u64)
        as u32;
    let mut v40146: u32 = (v40145 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v40147: u32 = (v40144 as u64).wrapping_sub(v40146 as u64)
        as u32;
    let mut v40148: u32 = (v40147 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v40149: u32 = (v40148 as u64
        ^ 428247238 as u64 as u64) as u32;
    let mut v40150: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v40151: u32 = v40150 as u32;
    let mut v40152: u32 = (v40149 as u64 & v40151 as u64) as u32;
    let mut v40153: u32 = ((v40152 as u64) << 1 as u64)
        as u32;
    let mut v40154: u32 = (v40153 as u64
        & 206 as u64 as u64) as u32;
    let mut v40155: u32 = (v40152 as u64).wrapping_sub(v40154 as u64)
        as u32;
    let mut v40156: u8 = v40155 as u8;
    let mut v40157: u8 = (v40156 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v40158: u8 = (v40157 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v40159: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v40160: u8 = v40159 as u8;
    let mut v40161: u8 = (v40160 as u64
        & 31 as u64 as u64) as u8;
    let mut v40162: u8 = (v40158 as u64 >> v40161 as i32)
        as u8;
    let mut v40163: u64 = v40136 << 3 as u64;
    let mut v40164: u64 = v40163.wrapping_add((*s).v84);
    let mut v40165: u64 = profile_read((*s).ctx, v40164, 8 as u64);
    let mut v40166: u8 = ((v40162 as u64) << 1 as u64)
        as u8;
    let mut v40167: u8 = v40148 as u8;
    let mut v40168: u8 = (v40167 as u64
        ^ 198 as u64 as u64) as u8;
    let mut v40169: u8 = (v40166 as u64
        & 20 as u64 as u64) as u8;
    let mut v40170: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v40171: u8 = v40170 as u8;
    let mut v40172: u8 = (v40171 as u64
        & 31 as u64 as u64) as u8;
    let mut v40173: u8 = ((v40168 as u64) << v40172 as i32)
        as u8;
    let mut v40174: u8 = ((v40173 as u64) << 1 as u64)
        as u8;
    let mut v40175: u8 = (v40174 as u64
        & 100 as u64 as u64) as u8;
    let mut v40176: u64 = v40165
        .wrapping_add(18446744072017982746 as u64 as u64);
    let mut v40177: u64 = profile_read((*s).ctx, v40176, 4 as u64);
    let mut v40178: u32 = v40177 as u32;
    let mut v40179: u32 = (v40178 as u64
        ^ 2885863448 as u64 as u64) as u32;
    let mut v40180: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v40181: u32 = v40180 as u32;
    let mut v40182: u32 = (v40179 as u64 & v40181 as u64) as u32;
    let mut v40183: u32 = ((v40182 as u64) << 1 as u64)
        as u32;
    let mut v40184: u32 = (v40183 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v40185: u32 = (v40182 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v40186: u32 = (v40185 as u64).wrapping_sub(v40184 as u64)
        as u32;
    let mut v40187: u8 = (v40162 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v40188: u8 = (v40187 as u64).wrapping_sub(v40169 as u64)
        as u8;
    let mut v40189: u8 = (v40173 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v40190: u8 = (v40189 as u64).wrapping_sub(v40175 as u64)
        as u8;
    let mut v40191: u32 = (v40186 as u64 >> 1 as u64)
        as u32;
    let mut v40192: u8 = (v40190 as u64 ^ v40188 as u64) as u8;
    let mut v40193: u8 = (v40192 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v40194: u8 = (v40193 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v40195: u32 = v40194 as u32;
    let mut v40196: u64 = v40194 as u64;
    let mut v40197: u32 = (v40195 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v40198: u32 = ((v40195 as u64) << 1 as u64)
        as u32;
    let mut v40199: u32 = (v40198 as u64
        & 500 as u64 as u64) as u32;
    let mut v40200: u32 = (v40197 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v40201: u32 = (v40200 as u64).wrapping_add(v40199 as u64)
        as u32;
    let mut v40202: u64 = v40201 as u64;
    let mut v40203: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40204: u32 = (v40191 as u64 ^ v40178 as u64) as u32;
    let mut v40205: u32 = (v40204 as u64
        ^ 2724497008 as u64 as u64) as u32;
    let mut v40206: u64 = v40196 << 2 as u64;
    let mut v40207: u64 = v40206.wrapping_add(v40203);
    profile_write((*s).ctx, v40207, 4 as u64, v40202);
    let mut v40209: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v40210: u32 = v40209 as u32;
    let mut v40211: u32 = (v40205 as u64 & v40210 as u64) as u32;
    let mut v40212: u32 = ((v40211 as u64) << 1 as u64)
        as u32;
    let mut v40213: u32 = (v40212 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v40214: u32 = (v40211 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v40215: u32 = (v40214 as u64).wrapping_sub(v40213 as u64)
        as u32;
    let mut v40216: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v40217: u32 = v40216 as u32;
    let mut v40218: u32 = (v40205 as u64 & v40217 as u64) as u32;
    let mut v40219: u32 = ((v40218 as u64) << 1 as u64)
        as u32;
    let mut v40220: u32 = (v40219 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v40221: u32 = (v40218 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v40222: u32 = (v40221 as u64).wrapping_sub(v40220 as u64)
        as u32;
    let mut v40223: u32 = (v40215 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v40224: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v40225: u32 = v40224 as u32;
    let mut v40226: u32 = (v40225 as u64
        & 31 as u64 as u64) as u32;
    let mut v40227: u32 = ((v40223 as u64) << v40226) as u32;
    let mut v40228: u32 = ((v40227 as u64) << 1 as u64)
        as u32;
    let mut v40229: u32 = (v40228 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v40230: u32 = (v40222 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v40231: u32 = (v40227 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v40232: u32 = (v40231 as u64).wrapping_sub(v40229 as u64)
        as u32;
    let mut v40233: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v40234: u32 = v40233 as u32;
    let mut v40235: u32 = (v40234 as u64
        & 31 as u64 as u64) as u32;
    let mut v40236: u32 = (v40230 as u64 >> v40235) as u32;
    let mut v40237: u32 = ((v40236 as u64) << 1 as u64)
        as u32;
    let mut v40238: u32 = (v40237 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v40239: u32 = (v40236 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v40240: u32 = (v40239 as u64).wrapping_sub(v40238 as u64)
        as u32;
    let mut v40241: u32 = (v40240 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v40242: u32 = (v40232 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v40243: u32 = (v40242 as u64 | v40241 as u64) as u32;
    let mut v40244: u32 = ((v40243 as u64) << 1 as u64)
        as u32;
    let mut v40245: u32 = (v40244 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v40246: u32 = (v40243 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v40247: u32 = (v40246 as u64).wrapping_sub(v40245 as u64)
        as u32;
    let mut v40248: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v40249: u64 = v40248 ^ (*s).v14059;
    let mut v40250: u32 = v40249 as u32;
    let mut v40251: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40252: u64 = v40206.wrapping_add(v40251);
    let mut v40253: u64 = profile_read((*s).ctx, v40252, 1 as u64);
    let mut v40254: u32 = (v40247 as u64 ^ v40250 as u64) as u32;
    let mut v40255: u32 = (v40254 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v40256: u64 = v40255 as u64;
    let mut v40257: u64 = v40253 << 2 as u64;
    let mut v40258: u64 = v40257 & 1020 as u64 as u64;
    let mut v40259: u64 = v40258.wrapping_add(v40251);
    profile_write((*s).ctx, v40259, 4 as u64, v40256);
    let mut v40261: u64 = (*s)
        .v14058
        .wrapping_add(436 as u64 as u64);
    let mut v40262: u64 = profile_read((*s).ctx, v40261, 4 as u64);
    let mut v40263: u64 = v40262 ^ (*s).v14157;
    let mut v40264: u32 = v40263 as u32;
    let mut v40265: u32 = (v40264 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v40266: u64 = v40265 as u64;
    let mut v40267: u64 = v40126
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v40267);
    let mut v40269: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v40270: u32 = (v40132 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v40271: u64 = v40206.wrapping_add(v40269);
    profile_write((*s).ctx, v40271, 4 as u64, v40266);
    let mut v40273: u64 = v40270 as i32 as u64;
    let mut v40274: u64 = v40273 << 2 as u64;
    let mut v40275: u64 = v40274.wrapping_add((*s).v61);
    let mut v40276: u64 = profile_read((*s).ctx, v40275, 4 as u64);
    let mut v40277: u64 = v40276
        & 4294967295 as u64 as u64;
    let mut v40278: u8 = ((v40277 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v40278 != 0 {
        return 192 as u32
    } else {
        (*s).v68 = 200434 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_192(mut s: *mut forward_state) -> u32 {
    let mut v40280: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v40281: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v40282: u32 = v40281 as u32;
    let mut v40283: u32 = (v40282 as u64
        & 172 as u64 as u64) as u32;
    let mut v40284: u32 = ((v40282 as u64) << 1 as u64)
        as u32;
    let mut v40285: u32 = (v40284 as u64
        & 24 as u64 as u64) as u32;
    let mut v40286: u32 = v40280 as u32;
    let mut v40287: u32 = (v40286 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v40288: u32 = (v40283 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v40289: u32 = (v40288 as u64).wrapping_sub(v40285 as u64)
        as u32;
    let mut v40290: u64 = v40287 as i32 as u64;
    let mut v40291: u32 = (v40289 as u64 >> 1 as u64)
        as u32;
    let mut v40292: u32 = (v40291 as u64
        & 126 as u64 as u64) as u32;
    let mut v40293: u32 = (v40292 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v40294: u32 = ((v40293 as u64) << 1 as u64)
        as u32;
    let mut v40295: u32 = (v40294 as u64
        & 96 as u64 as u64) as u32;
    let mut v40296: u32 = (v40293 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v40297: u32 = (v40296 as u64).wrapping_sub(v40295 as u64)
        as u32;
    let mut v40298: u32 = (v40297 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v40299: u32 = ((v40298 as u64) << 1 as u64)
        as u32;
    let mut v40300: u32 = (v40299 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v40301: u32 = (v40298 as u64).wrapping_sub(v40300 as u64)
        as u32;
    let mut v40302: u32 = (v40301 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v40303: u32 = (v40302 as u64
        ^ 428247233 as u64 as u64) as u32;
    let mut v40304: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v40305: u32 = v40304 as u32;
    let mut v40306: u32 = (v40303 as u64 & v40305 as u64) as u32;
    let mut v40307: u32 = ((v40306 as u64) << 1 as u64)
        as u32;
    let mut v40308: u32 = (v40307 as u64
        & 206 as u64 as u64) as u32;
    let mut v40309: u32 = (v40306 as u64).wrapping_sub(v40308 as u64)
        as u32;
    let mut v40310: u8 = v40309 as u8;
    let mut v40311: u8 = (v40310 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v40312: u8 = (v40311 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v40313: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v40314: u8 = v40313 as u8;
    let mut v40315: u8 = (v40314 as u64
        & 31 as u64 as u64) as u8;
    let mut v40316: u8 = (v40312 as u64 >> v40315 as i32)
        as u8;
    let mut v40317: u64 = v40290 << 3 as u64;
    let mut v40318: u64 = v40317.wrapping_add((*s).v84);
    let mut v40319: u64 = profile_read((*s).ctx, v40318, 8 as u64);
    let mut v40320: u8 = ((v40316 as u64) << 1 as u64)
        as u8;
    let mut v40321: u8 = v40302 as u8;
    let mut v40322: u8 = (v40321 as u64
        ^ 193 as u64 as u64) as u8;
    let mut v40323: u8 = (v40320 as u64
        & 20 as u64 as u64) as u8;
    let mut v40324: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v40325: u8 = v40324 as u8;
    let mut v40326: u8 = (v40325 as u64
        & 31 as u64 as u64) as u8;
    let mut v40327: u8 = ((v40322 as u64) << v40326 as i32)
        as u8;
    let mut v40328: u8 = ((v40327 as u64) << 1 as u64)
        as u8;
    let mut v40329: u8 = (v40328 as u64
        & 100 as u64 as u64) as u8;
    let mut v40330: u64 = v40319
        .wrapping_add(18446744072017982742 as u64 as u64);
    let mut v40331: u64 = profile_read((*s).ctx, v40330, 4 as u64);
    let mut v40332: u32 = v40331 as u32;
    let mut v40333: u32 = (v40332 as u64
        ^ 2885863455 as u64 as u64) as u32;
    let mut v40334: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v40335: u32 = v40334 as u32;
    let mut v40336: u32 = (v40333 as u64 & v40335 as u64) as u32;
    let mut v40337: u32 = ((v40336 as u64) << 1 as u64)
        as u32;
    let mut v40338: u32 = (v40337 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v40339: u32 = (v40336 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v40340: u32 = (v40339 as u64).wrapping_sub(v40338 as u64)
        as u32;
    let mut v40341: u8 = (v40316 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v40342: u8 = (v40341 as u64).wrapping_sub(v40323 as u64)
        as u8;
    let mut v40343: u8 = (v40327 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v40344: u8 = (v40343 as u64).wrapping_sub(v40329 as u64)
        as u8;
    let mut v40345: u32 = (v40340 as u64 >> 1 as u64)
        as u32;
    let mut v40346: u8 = (v40344 as u64 ^ v40342 as u64) as u8;
    let mut v40347: u8 = (v40346 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v40348: u8 = (v40347 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v40349: u32 = v40348 as u32;
    let mut v40350: u64 = v40348 as u64;
    let mut v40351: u32 = (v40349 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v40352: u32 = ((v40349 as u64) << 1 as u64)
        as u32;
    let mut v40353: u32 = (v40352 as u64
        & 500 as u64 as u64) as u32;
    let mut v40354: u32 = (v40351 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v40355: u32 = (v40354 as u64).wrapping_add(v40353 as u64)
        as u32;
    let mut v40356: u64 = v40355 as u64;
    let mut v40357: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40358: u32 = (v40345 as u64 ^ v40332 as u64) as u32;
    let mut v40359: u32 = (v40358 as u64
        ^ 2724497015 as u64 as u64) as u32;
    let mut v40360: u64 = v40350 << 2 as u64;
    let mut v40361: u64 = v40360.wrapping_add(v40357);
    profile_write((*s).ctx, v40361, 4 as u64, v40356);
    let mut v40363: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v40364: u32 = v40363 as u32;
    let mut v40365: u32 = (v40359 as u64 & v40364 as u64) as u32;
    let mut v40366: u32 = ((v40365 as u64) << 1 as u64)
        as u32;
    let mut v40367: u32 = (v40366 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v40368: u32 = (v40365 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v40369: u32 = (v40368 as u64).wrapping_sub(v40367 as u64)
        as u32;
    let mut v40370: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v40371: u32 = v40370 as u32;
    let mut v40372: u32 = (v40359 as u64 & v40371 as u64) as u32;
    let mut v40373: u32 = ((v40372 as u64) << 1 as u64)
        as u32;
    let mut v40374: u32 = (v40373 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v40375: u32 = (v40372 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v40376: u32 = (v40375 as u64).wrapping_sub(v40374 as u64)
        as u32;
    let mut v40377: u32 = (v40369 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v40378: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v40379: u32 = v40378 as u32;
    let mut v40380: u32 = (v40379 as u64
        & 31 as u64 as u64) as u32;
    let mut v40381: u32 = ((v40377 as u64) << v40380) as u32;
    let mut v40382: u32 = ((v40381 as u64) << 1 as u64)
        as u32;
    let mut v40383: u32 = (v40382 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v40384: u32 = (v40376 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v40385: u32 = (v40381 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v40386: u32 = (v40385 as u64).wrapping_sub(v40383 as u64)
        as u32;
    let mut v40387: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v40388: u32 = v40387 as u32;
    let mut v40389: u32 = (v40388 as u64
        & 31 as u64 as u64) as u32;
    let mut v40390: u32 = (v40384 as u64 >> v40389) as u32;
    let mut v40391: u32 = ((v40390 as u64) << 1 as u64)
        as u32;
    let mut v40392: u32 = (v40391 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v40393: u32 = (v40390 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v40394: u32 = (v40393 as u64).wrapping_sub(v40392 as u64)
        as u32;
    let mut v40395: u32 = (v40394 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v40396: u32 = (v40386 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v40397: u32 = (v40396 as u64 | v40395 as u64) as u32;
    let mut v40398: u32 = ((v40397 as u64) << 1 as u64)
        as u32;
    let mut v40399: u32 = (v40398 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v40400: u32 = (v40397 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v40401: u32 = (v40400 as u64).wrapping_sub(v40399 as u64)
        as u32;
    let mut v40402: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v40403: u64 = v40402 ^ (*s).v14059;
    let mut v40404: u32 = v40403 as u32;
    let mut v40405: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40406: u64 = v40360.wrapping_add(v40405);
    let mut v40407: u64 = profile_read((*s).ctx, v40406, 1 as u64);
    let mut v40408: u32 = (v40401 as u64 ^ v40404 as u64) as u32;
    let mut v40409: u32 = (v40408 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v40410: u64 = v40409 as u64;
    let mut v40411: u64 = v40407 << 2 as u64;
    let mut v40412: u64 = v40411 & 1020 as u64 as u64;
    let mut v40413: u64 = v40412.wrapping_add(v40405);
    profile_write((*s).ctx, v40413, 4 as u64, v40410);
    let mut v40415: u64 = (*s)
        .v14058
        .wrapping_add(424 as u64 as u64);
    let mut v40416: u64 = profile_read((*s).ctx, v40415, 4 as u64);
    let mut v40417: u64 = v40416 ^ (*s).v14157;
    let mut v40418: u32 = v40417 as u32;
    let mut v40419: u32 = (v40418 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v40420: u64 = v40419 as u64;
    let mut v40421: u64 = v40280
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v40421);
    let mut v40423: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v40424: u32 = (v40286 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v40425: u64 = v40360.wrapping_add(v40423);
    profile_write((*s).ctx, v40425, 4 as u64, v40420);
    let mut v40427: u64 = v40424 as i32 as u64;
    let mut v40428: u64 = v40427 << 2 as u64;
    let mut v40429: u64 = v40428.wrapping_add((*s).v61);
    let mut v40430: u64 = profile_read((*s).ctx, v40429, 4 as u64);
    let mut v40431: u64 = v40430
        & 4294967295 as u64 as u64;
    let mut v40432: u8 = ((v40431 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v40432 != 0 {
        return 193 as u32
    } else {
        (*s).v68 = 200586 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_193(mut s: *mut forward_state) -> u32 {
    let mut v40434: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v40435: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v40436: u32 = v40435 as u32;
    let mut v40437: u32 = (v40436 as u64
        & 173 as u64 as u64) as u32;
    let mut v40438: u32 = ((v40436 as u64) << 1 as u64)
        as u32;
    let mut v40439: u32 = (v40438 as u64
        & 26 as u64 as u64) as u32;
    let mut v40440: u32 = v40434 as u32;
    let mut v40441: u32 = (v40440 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v40442: u32 = (v40437 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v40443: u32 = (v40442 as u64).wrapping_sub(v40439 as u64)
        as u32;
    let mut v40444: u64 = v40441 as i32 as u64;
    let mut v40445: u32 = (v40443 as u64 >> 1 as u64)
        as u32;
    let mut v40446: u32 = (v40445 as u64
        & 127 as u64 as u64) as u32;
    let mut v40447: u32 = (v40446 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v40448: u32 = ((v40447 as u64) << 1 as u64)
        as u32;
    let mut v40449: u32 = (v40448 as u64
        & 96 as u64 as u64) as u32;
    let mut v40450: u32 = (v40447 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v40451: u32 = (v40450 as u64).wrapping_sub(v40449 as u64)
        as u32;
    let mut v40452: u32 = (v40451 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v40453: u32 = ((v40452 as u64) << 1 as u64)
        as u32;
    let mut v40454: u32 = (v40453 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v40455: u32 = (v40452 as u64).wrapping_sub(v40454 as u64)
        as u32;
    let mut v40456: u32 = (v40455 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v40457: u32 = (v40456 as u64
        ^ 428247232 as u64 as u64) as u32;
    let mut v40458: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v40459: u32 = v40458 as u32;
    let mut v40460: u32 = (v40457 as u64 & v40459 as u64) as u32;
    let mut v40461: u32 = ((v40460 as u64) << 1 as u64)
        as u32;
    let mut v40462: u32 = (v40461 as u64
        & 206 as u64 as u64) as u32;
    let mut v40463: u32 = (v40460 as u64).wrapping_sub(v40462 as u64)
        as u32;
    let mut v40464: u8 = v40463 as u8;
    let mut v40465: u8 = (v40464 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v40466: u8 = (v40465 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v40467: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v40468: u8 = v40467 as u8;
    let mut v40469: u8 = (v40468 as u64
        & 31 as u64 as u64) as u8;
    let mut v40470: u8 = (v40466 as u64 >> v40469 as i32)
        as u8;
    let mut v40471: u64 = v40444 << 3 as u64;
    let mut v40472: u64 = v40471.wrapping_add((*s).v84);
    let mut v40473: u64 = profile_read((*s).ctx, v40472, 8 as u64);
    let mut v40474: u8 = ((v40470 as u64) << 1 as u64)
        as u8;
    let mut v40475: u8 = v40456 as u8;
    let mut v40476: u8 = (v40475 as u64
        ^ 192 as u64 as u64) as u8;
    let mut v40477: u8 = (v40474 as u64
        & 20 as u64 as u64) as u8;
    let mut v40478: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v40479: u8 = v40478 as u8;
    let mut v40480: u8 = (v40479 as u64
        & 31 as u64 as u64) as u8;
    let mut v40481: u8 = ((v40476 as u64) << v40480 as i32)
        as u8;
    let mut v40482: u8 = ((v40481 as u64) << 1 as u64)
        as u8;
    let mut v40483: u8 = (v40482 as u64
        & 100 as u64 as u64) as u8;
    let mut v40484: u64 = v40473
        .wrapping_add(18446744072017982738 as u64 as u64);
    let mut v40485: u64 = profile_read((*s).ctx, v40484, 4 as u64);
    let mut v40486: u32 = v40485 as u32;
    let mut v40487: u32 = (v40486 as u64
        ^ 2885863454 as u64 as u64) as u32;
    let mut v40488: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v40489: u32 = v40488 as u32;
    let mut v40490: u32 = (v40487 as u64 & v40489 as u64) as u32;
    let mut v40491: u32 = ((v40490 as u64) << 1 as u64)
        as u32;
    let mut v40492: u32 = (v40491 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v40493: u32 = (v40490 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v40494: u32 = (v40493 as u64).wrapping_sub(v40492 as u64)
        as u32;
    let mut v40495: u8 = (v40470 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v40496: u8 = (v40495 as u64).wrapping_sub(v40477 as u64)
        as u8;
    let mut v40497: u8 = (v40481 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v40498: u8 = (v40497 as u64).wrapping_sub(v40483 as u64)
        as u8;
    let mut v40499: u32 = (v40494 as u64 >> 1 as u64)
        as u32;
    let mut v40500: u8 = (v40498 as u64 ^ v40496 as u64) as u8;
    let mut v40501: u8 = (v40500 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v40502: u8 = (v40501 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v40503: u32 = v40502 as u32;
    let mut v40504: u64 = v40502 as u64;
    let mut v40505: u32 = (v40503 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v40506: u32 = ((v40503 as u64) << 1 as u64)
        as u32;
    let mut v40507: u32 = (v40506 as u64
        & 500 as u64 as u64) as u32;
    let mut v40508: u32 = (v40505 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v40509: u32 = (v40508 as u64).wrapping_add(v40507 as u64)
        as u32;
    let mut v40510: u64 = v40509 as u64;
    let mut v40511: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40512: u32 = (v40499 as u64 ^ v40486 as u64) as u32;
    let mut v40513: u32 = (v40512 as u64
        ^ 2724497014 as u64 as u64) as u32;
    let mut v40514: u64 = v40504 << 2 as u64;
    let mut v40515: u64 = v40514.wrapping_add(v40511);
    profile_write((*s).ctx, v40515, 4 as u64, v40510);
    let mut v40517: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v40518: u32 = v40517 as u32;
    let mut v40519: u32 = (v40513 as u64 & v40518 as u64) as u32;
    let mut v40520: u32 = ((v40519 as u64) << 1 as u64)
        as u32;
    let mut v40521: u32 = (v40520 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v40522: u32 = (v40519 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v40523: u32 = (v40522 as u64).wrapping_sub(v40521 as u64)
        as u32;
    let mut v40524: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v40525: u32 = v40524 as u32;
    let mut v40526: u32 = (v40513 as u64 & v40525 as u64) as u32;
    let mut v40527: u32 = ((v40526 as u64) << 1 as u64)
        as u32;
    let mut v40528: u32 = (v40527 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v40529: u32 = (v40526 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v40530: u32 = (v40529 as u64).wrapping_sub(v40528 as u64)
        as u32;
    let mut v40531: u32 = (v40523 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v40532: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v40533: u32 = v40532 as u32;
    let mut v40534: u32 = (v40533 as u64
        & 31 as u64 as u64) as u32;
    let mut v40535: u32 = ((v40531 as u64) << v40534) as u32;
    let mut v40536: u32 = ((v40535 as u64) << 1 as u64)
        as u32;
    let mut v40537: u32 = (v40536 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v40538: u32 = (v40530 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v40539: u32 = (v40535 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v40540: u32 = (v40539 as u64).wrapping_sub(v40537 as u64)
        as u32;
    let mut v40541: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v40542: u32 = v40541 as u32;
    let mut v40543: u32 = (v40542 as u64
        & 31 as u64 as u64) as u32;
    let mut v40544: u32 = (v40538 as u64 >> v40543) as u32;
    let mut v40545: u32 = ((v40544 as u64) << 1 as u64)
        as u32;
    let mut v40546: u32 = (v40545 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v40547: u32 = (v40544 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v40548: u32 = (v40547 as u64).wrapping_sub(v40546 as u64)
        as u32;
    let mut v40549: u32 = (v40548 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v40550: u32 = (v40540 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v40551: u32 = (v40550 as u64 | v40549 as u64) as u32;
    let mut v40552: u32 = ((v40551 as u64) << 1 as u64)
        as u32;
    let mut v40553: u32 = (v40552 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v40554: u32 = (v40551 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v40555: u32 = (v40554 as u64).wrapping_sub(v40553 as u64)
        as u32;
    let mut v40556: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v40557: u64 = v40556 ^ (*s).v14059;
    let mut v40558: u32 = v40557 as u32;
    let mut v40559: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40560: u64 = v40514.wrapping_add(v40559);
    let mut v40561: u64 = profile_read((*s).ctx, v40560, 1 as u64);
    let mut v40562: u32 = (v40555 as u64 ^ v40558 as u64) as u32;
    let mut v40563: u32 = (v40562 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v40564: u64 = v40563 as u64;
    let mut v40565: u64 = v40561 << 2 as u64;
    let mut v40566: u64 = v40565 & 1020 as u64 as u64;
    let mut v40567: u64 = v40566.wrapping_add(v40559);
    profile_write((*s).ctx, v40567, 4 as u64, v40564);
    let mut v40569: u64 = (*s)
        .v14058
        .wrapping_add(428 as u64 as u64);
    let mut v40570: u64 = profile_read((*s).ctx, v40569, 4 as u64);
    let mut v40571: u64 = v40570 ^ (*s).v14157;
    let mut v40572: u32 = v40571 as u32;
    let mut v40573: u32 = (v40572 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v40574: u64 = v40573 as u64;
    let mut v40575: u64 = v40434
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v40575);
    let mut v40577: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v40578: u32 = (v40440 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v40579: u64 = v40514.wrapping_add(v40577);
    profile_write((*s).ctx, v40579, 4 as u64, v40574);
    let mut v40581: u64 = v40578 as i32 as u64;
    let mut v40582: u64 = v40581 << 2 as u64;
    let mut v40583: u64 = v40582.wrapping_add((*s).v61);
    let mut v40584: u64 = profile_read((*s).ctx, v40583, 4 as u64);
    let mut v40585: u64 = v40584
        & 4294967295 as u64 as u64;
    let mut v40586: u8 = ((v40585 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v40586 != 0 {
        return 194 as u32
    } else {
        (*s).v68 = 200738 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_194(mut s: *mut forward_state) -> u32 {
    let mut v40588: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v40589: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v40590: u32 = v40589 as u32;
    let mut v40591: u32 = (v40590 as u64
        & 174 as u64 as u64) as u32;
    let mut v40592: u32 = ((v40590 as u64) << 1 as u64)
        as u32;
    let mut v40593: u32 = (v40592 as u64
        & 24 as u64 as u64) as u32;
    let mut v40594: u32 = v40588 as u32;
    let mut v40595: u32 = (v40594 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v40596: u32 = (v40591 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v40597: u32 = (v40596 as u64).wrapping_sub(v40593 as u64)
        as u32;
    let mut v40598: u64 = v40595 as i32 as u64;
    let mut v40599: u32 = (v40597 as u64 >> 1 as u64)
        as u32;
    let mut v40600: u32 = (v40599 as u64
        & 127 as u64 as u64) as u32;
    let mut v40601: u32 = (v40600 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v40602: u32 = ((v40601 as u64) << 1 as u64)
        as u32;
    let mut v40603: u32 = (v40602 as u64
        & 96 as u64 as u64) as u32;
    let mut v40604: u32 = (v40601 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v40605: u32 = (v40604 as u64).wrapping_sub(v40603 as u64)
        as u32;
    let mut v40606: u32 = (v40605 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v40607: u32 = ((v40606 as u64) << 1 as u64)
        as u32;
    let mut v40608: u32 = (v40607 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v40609: u32 = (v40606 as u64).wrapping_sub(v40608 as u64)
        as u32;
    let mut v40610: u32 = (v40609 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v40611: u32 = (v40610 as u64
        ^ 428247235 as u64 as u64) as u32;
    let mut v40612: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v40613: u32 = v40612 as u32;
    let mut v40614: u32 = (v40611 as u64 & v40613 as u64) as u32;
    let mut v40615: u32 = ((v40614 as u64) << 1 as u64)
        as u32;
    let mut v40616: u32 = (v40615 as u64
        & 206 as u64 as u64) as u32;
    let mut v40617: u32 = (v40614 as u64).wrapping_sub(v40616 as u64)
        as u32;
    let mut v40618: u8 = v40617 as u8;
    let mut v40619: u8 = (v40618 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v40620: u8 = (v40619 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v40621: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v40622: u8 = v40621 as u8;
    let mut v40623: u8 = (v40622 as u64
        & 31 as u64 as u64) as u8;
    let mut v40624: u8 = (v40620 as u64 >> v40623 as i32)
        as u8;
    let mut v40625: u64 = v40598 << 3 as u64;
    let mut v40626: u64 = v40625.wrapping_add((*s).v84);
    let mut v40627: u64 = profile_read((*s).ctx, v40626, 8 as u64);
    let mut v40628: u8 = ((v40624 as u64) << 1 as u64)
        as u8;
    let mut v40629: u8 = v40610 as u8;
    let mut v40630: u8 = (v40629 as u64
        ^ 195 as u64 as u64) as u8;
    let mut v40631: u8 = (v40628 as u64
        & 20 as u64 as u64) as u8;
    let mut v40632: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v40633: u8 = v40632 as u8;
    let mut v40634: u8 = (v40633 as u64
        & 31 as u64 as u64) as u8;
    let mut v40635: u8 = ((v40630 as u64) << v40634 as i32)
        as u8;
    let mut v40636: u8 = ((v40635 as u64) << 1 as u64)
        as u8;
    let mut v40637: u8 = (v40636 as u64
        & 100 as u64 as u64) as u8;
    let mut v40638: u64 = v40627
        .wrapping_add(18446744072017982734 as u64 as u64);
    let mut v40639: u64 = profile_read((*s).ctx, v40638, 4 as u64);
    let mut v40640: u32 = v40639 as u32;
    let mut v40641: u32 = (v40640 as u64
        ^ 2885863453 as u64 as u64) as u32;
    let mut v40642: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v40643: u32 = v40642 as u32;
    let mut v40644: u32 = (v40641 as u64 & v40643 as u64) as u32;
    let mut v40645: u32 = ((v40644 as u64) << 1 as u64)
        as u32;
    let mut v40646: u32 = (v40645 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v40647: u32 = (v40644 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v40648: u32 = (v40647 as u64).wrapping_sub(v40646 as u64)
        as u32;
    let mut v40649: u8 = (v40624 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v40650: u8 = (v40649 as u64).wrapping_sub(v40631 as u64)
        as u8;
    let mut v40651: u8 = (v40635 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v40652: u8 = (v40651 as u64).wrapping_sub(v40637 as u64)
        as u8;
    let mut v40653: u32 = (v40648 as u64 >> 1 as u64)
        as u32;
    let mut v40654: u8 = (v40652 as u64 ^ v40650 as u64) as u8;
    let mut v40655: u8 = (v40654 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v40656: u8 = (v40655 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v40657: u32 = v40656 as u32;
    let mut v40658: u64 = v40656 as u64;
    let mut v40659: u32 = (v40657 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v40660: u32 = ((v40657 as u64) << 1 as u64)
        as u32;
    let mut v40661: u32 = (v40660 as u64
        & 500 as u64 as u64) as u32;
    let mut v40662: u32 = (v40659 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v40663: u32 = (v40662 as u64).wrapping_add(v40661 as u64)
        as u32;
    let mut v40664: u64 = v40663 as u64;
    let mut v40665: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40666: u32 = (v40653 as u64 ^ v40640 as u64) as u32;
    let mut v40667: u32 = (v40666 as u64
        ^ 2724497013 as u64 as u64) as u32;
    let mut v40668: u64 = v40658 << 2 as u64;
    let mut v40669: u64 = v40668.wrapping_add(v40665);
    profile_write((*s).ctx, v40669, 4 as u64, v40664);
    let mut v40671: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v40672: u32 = v40671 as u32;
    let mut v40673: u32 = (v40667 as u64 & v40672 as u64) as u32;
    let mut v40674: u32 = ((v40673 as u64) << 1 as u64)
        as u32;
    let mut v40675: u32 = (v40674 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v40676: u32 = (v40673 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v40677: u32 = (v40676 as u64).wrapping_sub(v40675 as u64)
        as u32;
    let mut v40678: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v40679: u32 = v40678 as u32;
    let mut v40680: u32 = (v40667 as u64 & v40679 as u64) as u32;
    let mut v40681: u32 = ((v40680 as u64) << 1 as u64)
        as u32;
    let mut v40682: u32 = (v40681 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v40683: u32 = (v40680 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v40684: u32 = (v40683 as u64).wrapping_sub(v40682 as u64)
        as u32;
    let mut v40685: u32 = (v40677 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v40686: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v40687: u32 = v40686 as u32;
    let mut v40688: u32 = (v40687 as u64
        & 31 as u64 as u64) as u32;
    let mut v40689: u32 = ((v40685 as u64) << v40688) as u32;
    let mut v40690: u32 = ((v40689 as u64) << 1 as u64)
        as u32;
    let mut v40691: u32 = (v40690 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v40692: u32 = (v40684 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v40693: u32 = (v40689 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v40694: u32 = (v40693 as u64).wrapping_sub(v40691 as u64)
        as u32;
    let mut v40695: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v40696: u32 = v40695 as u32;
    let mut v40697: u32 = (v40696 as u64
        & 31 as u64 as u64) as u32;
    let mut v40698: u32 = (v40692 as u64 >> v40697) as u32;
    let mut v40699: u32 = ((v40698 as u64) << 1 as u64)
        as u32;
    let mut v40700: u32 = (v40699 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v40701: u32 = (v40698 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v40702: u32 = (v40701 as u64).wrapping_sub(v40700 as u64)
        as u32;
    let mut v40703: u32 = (v40702 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v40704: u32 = (v40694 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v40705: u32 = (v40704 as u64 | v40703 as u64) as u32;
    let mut v40706: u32 = ((v40705 as u64) << 1 as u64)
        as u32;
    let mut v40707: u32 = (v40706 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v40708: u32 = (v40705 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v40709: u32 = (v40708 as u64).wrapping_sub(v40707 as u64)
        as u32;
    let mut v40710: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v40711: u64 = v40710 ^ (*s).v14059;
    let mut v40712: u32 = v40711 as u32;
    let mut v40713: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40714: u64 = v40668.wrapping_add(v40713);
    let mut v40715: u64 = profile_read((*s).ctx, v40714, 1 as u64);
    let mut v40716: u32 = (v40709 as u64 ^ v40712 as u64) as u32;
    let mut v40717: u32 = (v40716 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v40718: u64 = v40717 as u64;
    let mut v40719: u64 = v40715 << 2 as u64;
    let mut v40720: u64 = v40719 & 1020 as u64 as u64;
    let mut v40721: u64 = v40720.wrapping_add(v40713);
    profile_write((*s).ctx, v40721, 4 as u64, v40718);
    let mut v40723: u64 = (*s)
        .v14058
        .wrapping_add(416 as u64 as u64);
    let mut v40724: u64 = profile_read((*s).ctx, v40723, 4 as u64);
    let mut v40725: u64 = v40724 ^ (*s).v14157;
    let mut v40726: u32 = v40725 as u32;
    let mut v40727: u32 = (v40726 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v40728: u64 = v40727 as u64;
    let mut v40729: u64 = v40588
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v40729);
    let mut v40731: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v40732: u32 = (v40594 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v40733: u64 = v40668.wrapping_add(v40731);
    profile_write((*s).ctx, v40733, 4 as u64, v40728);
    let mut v40735: u64 = v40732 as i32 as u64;
    let mut v40736: u64 = v40735 << 2 as u64;
    let mut v40737: u64 = v40736.wrapping_add((*s).v61);
    let mut v40738: u64 = profile_read((*s).ctx, v40737, 4 as u64);
    let mut v40739: u64 = v40738
        & 4294967295 as u64 as u64;
    let mut v40740: u8 = ((v40739 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v40740 != 0 {
        return 195 as u32
    } else {
        (*s).v68 = 200890 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_195(mut s: *mut forward_state) -> u32 {
    let mut v40742: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v40743: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v40744: u32 = v40743 as u32;
    let mut v40745: u32 = (v40744 as u64
        & 175 as u64 as u64) as u32;
    let mut v40746: u32 = ((v40744 as u64) << 1 as u64)
        as u32;
    let mut v40747: u32 = (v40746 as u64
        & 26 as u64 as u64) as u32;
    let mut v40748: u32 = v40742 as u32;
    let mut v40749: u32 = (v40748 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v40750: u32 = (v40745 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v40751: u32 = (v40750 as u64).wrapping_sub(v40747 as u64)
        as u32;
    let mut v40752: u64 = v40749 as i32 as u64;
    let mut v40753: u32 = (v40751 as u64 >> 1 as u64)
        as u32;
    let mut v40754: u32 = (v40753 as u64
        & 127 as u64 as u64) as u32;
    let mut v40755: u32 = (v40754 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v40756: u32 = ((v40755 as u64) << 1 as u64)
        as u32;
    let mut v40757: u32 = (v40756 as u64
        & 96 as u64 as u64) as u32;
    let mut v40758: u32 = (v40755 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v40759: u32 = (v40758 as u64).wrapping_sub(v40757 as u64)
        as u32;
    let mut v40760: u32 = (v40759 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v40761: u32 = ((v40760 as u64) << 1 as u64)
        as u32;
    let mut v40762: u32 = (v40761 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v40763: u32 = (v40760 as u64).wrapping_sub(v40762 as u64)
        as u32;
    let mut v40764: u32 = (v40763 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v40765: u32 = (v40764 as u64
        ^ 428247234 as u64 as u64) as u32;
    let mut v40766: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v40767: u32 = v40766 as u32;
    let mut v40768: u32 = (v40765 as u64 & v40767 as u64) as u32;
    let mut v40769: u32 = ((v40768 as u64) << 1 as u64)
        as u32;
    let mut v40770: u32 = (v40769 as u64
        & 206 as u64 as u64) as u32;
    let mut v40771: u32 = (v40768 as u64).wrapping_sub(v40770 as u64)
        as u32;
    let mut v40772: u8 = v40771 as u8;
    let mut v40773: u8 = (v40772 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v40774: u8 = (v40773 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v40775: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v40776: u8 = v40775 as u8;
    let mut v40777: u8 = (v40776 as u64
        & 31 as u64 as u64) as u8;
    let mut v40778: u8 = (v40774 as u64 >> v40777 as i32)
        as u8;
    let mut v40779: u64 = v40752 << 3 as u64;
    let mut v40780: u64 = v40779.wrapping_add((*s).v84);
    let mut v40781: u64 = profile_read((*s).ctx, v40780, 8 as u64);
    let mut v40782: u8 = ((v40778 as u64) << 1 as u64)
        as u8;
    let mut v40783: u8 = v40764 as u8;
    let mut v40784: u8 = (v40783 as u64
        ^ 194 as u64 as u64) as u8;
    let mut v40785: u8 = (v40782 as u64
        & 20 as u64 as u64) as u8;
    let mut v40786: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v40787: u8 = v40786 as u8;
    let mut v40788: u8 = (v40787 as u64
        & 31 as u64 as u64) as u8;
    let mut v40789: u8 = ((v40784 as u64) << v40788 as i32)
        as u8;
    let mut v40790: u8 = ((v40789 as u64) << 1 as u64)
        as u8;
    let mut v40791: u8 = (v40790 as u64
        & 100 as u64 as u64) as u8;
    let mut v40792: u64 = v40781
        .wrapping_add(18446744072017982730 as u64 as u64);
    let mut v40793: u64 = profile_read((*s).ctx, v40792, 4 as u64);
    let mut v40794: u32 = v40793 as u32;
    let mut v40795: u32 = (v40794 as u64
        ^ 2885863452 as u64 as u64) as u32;
    let mut v40796: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v40797: u32 = v40796 as u32;
    let mut v40798: u32 = (v40795 as u64 & v40797 as u64) as u32;
    let mut v40799: u32 = ((v40798 as u64) << 1 as u64)
        as u32;
    let mut v40800: u32 = (v40799 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v40801: u32 = (v40798 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v40802: u32 = (v40801 as u64).wrapping_sub(v40800 as u64)
        as u32;
    let mut v40803: u8 = (v40778 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v40804: u8 = (v40803 as u64).wrapping_sub(v40785 as u64)
        as u8;
    let mut v40805: u8 = (v40789 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v40806: u8 = (v40805 as u64).wrapping_sub(v40791 as u64)
        as u8;
    let mut v40807: u32 = (v40802 as u64 >> 1 as u64)
        as u32;
    let mut v40808: u8 = (v40806 as u64 ^ v40804 as u64) as u8;
    let mut v40809: u8 = (v40808 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v40810: u8 = (v40809 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v40811: u32 = v40810 as u32;
    let mut v40812: u64 = v40810 as u64;
    let mut v40813: u32 = (v40811 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v40814: u32 = ((v40811 as u64) << 1 as u64)
        as u32;
    let mut v40815: u32 = (v40814 as u64
        & 500 as u64 as u64) as u32;
    let mut v40816: u32 = (v40813 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v40817: u32 = (v40816 as u64).wrapping_add(v40815 as u64)
        as u32;
    let mut v40818: u64 = v40817 as u64;
    let mut v40819: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40820: u32 = (v40807 as u64 ^ v40794 as u64) as u32;
    let mut v40821: u32 = (v40820 as u64
        ^ 2724497012 as u64 as u64) as u32;
    let mut v40822: u64 = v40812 << 2 as u64;
    let mut v40823: u64 = v40822.wrapping_add(v40819);
    profile_write((*s).ctx, v40823, 4 as u64, v40818);
    let mut v40825: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v40826: u32 = v40825 as u32;
    let mut v40827: u32 = (v40821 as u64 & v40826 as u64) as u32;
    let mut v40828: u32 = ((v40827 as u64) << 1 as u64)
        as u32;
    let mut v40829: u32 = (v40828 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v40830: u32 = (v40827 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v40831: u32 = (v40830 as u64).wrapping_sub(v40829 as u64)
        as u32;
    let mut v40832: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v40833: u32 = v40832 as u32;
    let mut v40834: u32 = (v40821 as u64 & v40833 as u64) as u32;
    let mut v40835: u32 = ((v40834 as u64) << 1 as u64)
        as u32;
    let mut v40836: u32 = (v40835 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v40837: u32 = (v40834 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v40838: u32 = (v40837 as u64).wrapping_sub(v40836 as u64)
        as u32;
    let mut v40839: u32 = (v40831 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v40840: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v40841: u32 = v40840 as u32;
    let mut v40842: u32 = (v40841 as u64
        & 31 as u64 as u64) as u32;
    let mut v40843: u32 = ((v40839 as u64) << v40842) as u32;
    let mut v40844: u32 = ((v40843 as u64) << 1 as u64)
        as u32;
    let mut v40845: u32 = (v40844 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v40846: u32 = (v40838 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v40847: u32 = (v40843 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v40848: u32 = (v40847 as u64).wrapping_sub(v40845 as u64)
        as u32;
    let mut v40849: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v40850: u32 = v40849 as u32;
    let mut v40851: u32 = (v40850 as u64
        & 31 as u64 as u64) as u32;
    let mut v40852: u32 = (v40846 as u64 >> v40851) as u32;
    let mut v40853: u32 = ((v40852 as u64) << 1 as u64)
        as u32;
    let mut v40854: u32 = (v40853 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v40855: u32 = (v40852 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v40856: u32 = (v40855 as u64).wrapping_sub(v40854 as u64)
        as u32;
    let mut v40857: u32 = (v40856 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v40858: u32 = (v40848 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v40859: u32 = (v40858 as u64 | v40857 as u64) as u32;
    let mut v40860: u32 = ((v40859 as u64) << 1 as u64)
        as u32;
    let mut v40861: u32 = (v40860 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v40862: u32 = (v40859 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v40863: u32 = (v40862 as u64).wrapping_sub(v40861 as u64)
        as u32;
    let mut v40864: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v40865: u64 = v40864 ^ (*s).v14059;
    let mut v40866: u32 = v40865 as u32;
    let mut v40867: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40868: u64 = v40822.wrapping_add(v40867);
    let mut v40869: u64 = profile_read((*s).ctx, v40868, 1 as u64);
    let mut v40870: u32 = (v40863 as u64 ^ v40866 as u64) as u32;
    let mut v40871: u32 = (v40870 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v40872: u64 = v40871 as u64;
    let mut v40873: u64 = v40869 << 2 as u64;
    let mut v40874: u64 = v40873 & 1020 as u64 as u64;
    let mut v40875: u64 = v40874.wrapping_add(v40867);
    profile_write((*s).ctx, v40875, 4 as u64, v40872);
    let mut v40877: u64 = (*s)
        .v14058
        .wrapping_add(420 as u64 as u64);
    let mut v40878: u64 = profile_read((*s).ctx, v40877, 4 as u64);
    let mut v40879: u64 = v40878 ^ (*s).v14157;
    let mut v40880: u32 = v40879 as u32;
    let mut v40881: u32 = (v40880 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v40882: u64 = v40881 as u64;
    let mut v40883: u64 = v40742
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v40883);
    let mut v40885: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v40886: u32 = (v40748 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v40887: u64 = v40822.wrapping_add(v40885);
    profile_write((*s).ctx, v40887, 4 as u64, v40882);
    let mut v40889: u64 = v40886 as i32 as u64;
    let mut v40890: u64 = v40889 << 2 as u64;
    let mut v40891: u64 = v40890.wrapping_add((*s).v61);
    let mut v40892: u64 = profile_read((*s).ctx, v40891, 4 as u64);
    let mut v40893: u64 = v40892
        & 4294967295 as u64 as u64;
    let mut v40894: u8 = ((v40893 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v40894 != 0 {
        return 196 as u32
    } else {
        (*s).v68 = 201042 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_196(mut s: *mut forward_state) -> u32 {
    let mut v40896: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v40897: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v40898: u32 = v40897 as u32;
    let mut v40899: u32 = v40896 as u32;
    let mut v40900: u32 = (v40899 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v40901: u64 = v40900 as i32 as u64;
    let mut v40902: u32 = (v40898 as u64 >> 1 as u64)
        as u32;
    let mut v40903: u32 = (v40902 as u64
        & 88 as u64 as u64) as u32;
    let mut v40904: u32 = (v40903 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v40905: u32 = ((v40904 as u64) << 1 as u64)
        as u32;
    let mut v40906: u32 = (v40905 as u64
        & 96 as u64 as u64) as u32;
    let mut v40907: u32 = (v40904 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v40908: u32 = (v40907 as u64).wrapping_sub(v40906 as u64)
        as u32;
    let mut v40909: u32 = (v40908 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v40910: u32 = ((v40909 as u64) << 1 as u64)
        as u32;
    let mut v40911: u32 = (v40910 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v40912: u32 = (v40909 as u64).wrapping_sub(v40911 as u64)
        as u32;
    let mut v40913: u32 = (v40912 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v40914: u32 = (v40913 as u64
        ^ 428247261 as u64 as u64) as u32;
    let mut v40915: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v40916: u32 = v40915 as u32;
    let mut v40917: u32 = (v40914 as u64 & v40916 as u64) as u32;
    let mut v40918: u32 = ((v40917 as u64) << 1 as u64)
        as u32;
    let mut v40919: u32 = (v40918 as u64
        & 206 as u64 as u64) as u32;
    let mut v40920: u32 = (v40917 as u64).wrapping_sub(v40919 as u64)
        as u32;
    let mut v40921: u8 = v40920 as u8;
    let mut v40922: u8 = (v40921 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v40923: u8 = (v40922 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v40924: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v40925: u8 = v40924 as u8;
    let mut v40926: u8 = (v40925 as u64
        & 31 as u64 as u64) as u8;
    let mut v40927: u8 = (v40923 as u64 >> v40926 as i32)
        as u8;
    let mut v40928: u64 = v40901 << 3 as u64;
    let mut v40929: u64 = v40928.wrapping_add((*s).v84);
    let mut v40930: u64 = profile_read((*s).ctx, v40929, 8 as u64);
    let mut v40931: u8 = ((v40927 as u64) << 1 as u64)
        as u8;
    let mut v40932: u8 = v40913 as u8;
    let mut v40933: u8 = (v40932 as u64
        ^ 221 as u64 as u64) as u8;
    let mut v40934: u8 = (v40931 as u64
        & 20 as u64 as u64) as u8;
    let mut v40935: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v40936: u8 = v40935 as u8;
    let mut v40937: u8 = (v40936 as u64
        & 31 as u64 as u64) as u8;
    let mut v40938: u8 = ((v40933 as u64) << v40937 as i32)
        as u8;
    let mut v40939: u8 = ((v40938 as u64) << 1 as u64)
        as u8;
    let mut v40940: u8 = (v40939 as u64
        & 100 as u64 as u64) as u8;
    let mut v40941: u64 = v40930
        .wrapping_add(18446744072017982854 as u64 as u64);
    let mut v40942: u64 = profile_read((*s).ctx, v40941, 4 as u64);
    let mut v40943: u32 = v40942 as u32;
    let mut v40944: u32 = (v40943 as u64
        ^ 2885863427 as u64 as u64) as u32;
    let mut v40945: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v40946: u32 = v40945 as u32;
    let mut v40947: u32 = (v40944 as u64 & v40946 as u64) as u32;
    let mut v40948: u32 = ((v40947 as u64) << 1 as u64)
        as u32;
    let mut v40949: u32 = (v40948 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v40950: u32 = (v40947 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v40951: u32 = (v40950 as u64).wrapping_sub(v40949 as u64)
        as u32;
    let mut v40952: u8 = (v40927 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v40953: u8 = (v40952 as u64).wrapping_sub(v40934 as u64)
        as u8;
    let mut v40954: u8 = (v40938 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v40955: u8 = (v40954 as u64).wrapping_sub(v40940 as u64)
        as u8;
    let mut v40956: u32 = (v40951 as u64 >> 1 as u64)
        as u32;
    let mut v40957: u8 = (v40955 as u64 ^ v40953 as u64) as u8;
    let mut v40958: u8 = (v40957 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v40959: u8 = (v40958 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v40960: u32 = v40959 as u32;
    let mut v40961: u64 = v40959 as u64;
    let mut v40962: u32 = (v40960 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v40963: u32 = ((v40960 as u64) << 1 as u64)
        as u32;
    let mut v40964: u32 = (v40963 as u64
        & 500 as u64 as u64) as u32;
    let mut v40965: u32 = (v40962 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v40966: u32 = (v40965 as u64).wrapping_add(v40964 as u64)
        as u32;
    let mut v40967: u64 = v40966 as u64;
    let mut v40968: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v40969: u32 = (v40956 as u64 ^ v40943 as u64) as u32;
    let mut v40970: u32 = (v40969 as u64
        ^ 2724497003 as u64 as u64) as u32;
    let mut v40971: u64 = v40961 << 2 as u64;
    let mut v40972: u64 = v40971.wrapping_add(v40968);
    profile_write((*s).ctx, v40972, 4 as u64, v40967);
    let mut v40974: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v40975: u32 = v40974 as u32;
    let mut v40976: u32 = (v40970 as u64 & v40975 as u64) as u32;
    let mut v40977: u32 = ((v40976 as u64) << 1 as u64)
        as u32;
    let mut v40978: u32 = (v40977 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v40979: u32 = (v40976 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v40980: u32 = (v40979 as u64).wrapping_sub(v40978 as u64)
        as u32;
    let mut v40981: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v40982: u32 = v40981 as u32;
    let mut v40983: u32 = (v40970 as u64 & v40982 as u64) as u32;
    let mut v40984: u32 = ((v40983 as u64) << 1 as u64)
        as u32;
    let mut v40985: u32 = (v40984 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v40986: u32 = (v40983 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v40987: u32 = (v40986 as u64).wrapping_sub(v40985 as u64)
        as u32;
    let mut v40988: u32 = (v40980 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v40989: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v40990: u32 = v40989 as u32;
    let mut v40991: u32 = (v40990 as u64
        & 31 as u64 as u64) as u32;
    let mut v40992: u32 = ((v40988 as u64) << v40991) as u32;
    let mut v40993: u32 = ((v40992 as u64) << 1 as u64)
        as u32;
    let mut v40994: u32 = (v40993 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v40995: u32 = (v40987 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v40996: u32 = (v40992 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v40997: u32 = (v40996 as u64).wrapping_sub(v40994 as u64)
        as u32;
    let mut v40998: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v40999: u32 = v40998 as u32;
    let mut v41000: u32 = (v40999 as u64
        & 31 as u64 as u64) as u32;
    let mut v41001: u32 = (v40995 as u64 >> v41000) as u32;
    let mut v41002: u32 = ((v41001 as u64) << 1 as u64)
        as u32;
    let mut v41003: u32 = (v41002 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v41004: u32 = (v41001 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v41005: u32 = (v41004 as u64).wrapping_sub(v41003 as u64)
        as u32;
    let mut v41006: u32 = (v41005 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v41007: u32 = (v40997 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v41008: u32 = (v41007 as u64 | v41006 as u64) as u32;
    let mut v41009: u32 = ((v41008 as u64) << 1 as u64)
        as u32;
    let mut v41010: u32 = (v41009 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v41011: u32 = (v41008 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v41012: u32 = (v41011 as u64).wrapping_sub(v41010 as u64)
        as u32;
    let mut v41013: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v41014: u64 = v41013 ^ (*s).v14059;
    let mut v41015: u32 = v41014 as u32;
    let mut v41016: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41017: u64 = v40971.wrapping_add(v41016);
    let mut v41018: u64 = profile_read((*s).ctx, v41017, 1 as u64);
    let mut v41019: u32 = (v41012 as u64 ^ v41015 as u64) as u32;
    let mut v41020: u32 = (v41019 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v41021: u64 = v41020 as u64;
    let mut v41022: u64 = v41018 << 2 as u64;
    let mut v41023: u64 = v41022 & 1020 as u64 as u64;
    let mut v41024: u64 = v41023.wrapping_add(v41016);
    profile_write((*s).ctx, v41024, 4 as u64, v41021);
    let mut v41026: u64 = (*s)
        .v14058
        .wrapping_add(472 as u64 as u64);
    let mut v41027: u64 = profile_read((*s).ctx, v41026, 4 as u64);
    let mut v41028: u64 = v41027 ^ (*s).v14157;
    let mut v41029: u32 = v41028 as u32;
    let mut v41030: u32 = (v41029 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v41031: u64 = v41030 as u64;
    let mut v41032: u64 = v40896
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v41032);
    let mut v41034: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v41035: u32 = (v40899 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v41036: u64 = v40971.wrapping_add(v41034);
    profile_write((*s).ctx, v41036, 4 as u64, v41031);
    let mut v41038: u64 = v41035 as i32 as u64;
    let mut v41039: u64 = v41038 << 2 as u64;
    let mut v41040: u64 = v41039.wrapping_add((*s).v61);
    let mut v41041: u64 = profile_read((*s).ctx, v41040, 4 as u64);
    let mut v41042: u64 = v41041
        & 4294967295 as u64 as u64;
    let mut v41043: u8 = ((v41042 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v41043 != 0 {
        return 197 as u32
    } else {
        (*s).v68 = 201194 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_197(mut s: *mut forward_state) -> u32 {
    let mut v41045: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v41046: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v41047: u32 = v41046 as u32;
    let mut v41048: u32 = (v41047 as u64
        & 177 as u64 as u64) as u32;
    let mut v41049: u32 = ((v41047 as u64) << 1 as u64)
        as u32;
    let mut v41050: u32 = (v41049 as u64
        & 2 as u64 as u64) as u32;
    let mut v41051: u32 = v41045 as u32;
    let mut v41052: u32 = (v41051 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v41053: u32 = (v41048 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v41054: u32 = (v41053 as u64).wrapping_sub(v41050 as u64)
        as u32;
    let mut v41055: u64 = v41052 as i32 as u64;
    let mut v41056: u32 = (v41054 as u64 >> 1 as u64)
        as u32;
    let mut v41057: u32 = (v41056 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v41058: u32 = ((v41057 as u64) << 1 as u64)
        as u32;
    let mut v41059: u32 = (v41058 as u64
        & 96 as u64 as u64) as u32;
    let mut v41060: u32 = (v41057 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v41061: u32 = (v41060 as u64).wrapping_sub(v41059 as u64)
        as u32;
    let mut v41062: u32 = (v41061 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v41063: u32 = ((v41062 as u64) << 1 as u64)
        as u32;
    let mut v41064: u32 = (v41063 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v41065: u32 = (v41062 as u64).wrapping_sub(v41064 as u64)
        as u32;
    let mut v41066: u32 = (v41065 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v41067: u32 = (v41066 as u64
        ^ 428247260 as u64 as u64) as u32;
    let mut v41068: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v41069: u32 = v41068 as u32;
    let mut v41070: u32 = (v41067 as u64 & v41069 as u64) as u32;
    let mut v41071: u32 = ((v41070 as u64) << 1 as u64)
        as u32;
    let mut v41072: u32 = (v41071 as u64
        & 206 as u64 as u64) as u32;
    let mut v41073: u32 = (v41070 as u64).wrapping_sub(v41072 as u64)
        as u32;
    let mut v41074: u8 = v41073 as u8;
    let mut v41075: u8 = (v41074 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v41076: u8 = (v41075 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v41077: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v41078: u8 = v41077 as u8;
    let mut v41079: u8 = (v41078 as u64
        & 31 as u64 as u64) as u8;
    let mut v41080: u8 = (v41076 as u64 >> v41079 as i32)
        as u8;
    let mut v41081: u64 = v41055 << 3 as u64;
    let mut v41082: u64 = v41081.wrapping_add((*s).v84);
    let mut v41083: u64 = profile_read((*s).ctx, v41082, 8 as u64);
    let mut v41084: u8 = ((v41080 as u64) << 1 as u64)
        as u8;
    let mut v41085: u8 = v41066 as u8;
    let mut v41086: u8 = (v41085 as u64
        ^ 220 as u64 as u64) as u8;
    let mut v41087: u8 = (v41084 as u64
        & 20 as u64 as u64) as u8;
    let mut v41088: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v41089: u8 = v41088 as u8;
    let mut v41090: u8 = (v41089 as u64
        & 31 as u64 as u64) as u8;
    let mut v41091: u8 = ((v41086 as u64) << v41090 as i32)
        as u8;
    let mut v41092: u8 = ((v41091 as u64) << 1 as u64)
        as u8;
    let mut v41093: u8 = (v41092 as u64
        & 100 as u64 as u64) as u8;
    let mut v41094: u64 = v41083
        .wrapping_add(18446744072017982850 as u64 as u64);
    let mut v41095: u64 = profile_read((*s).ctx, v41094, 4 as u64);
    let mut v41096: u32 = v41095 as u32;
    let mut v41097: u32 = (v41096 as u64
        ^ 2885863426 as u64 as u64) as u32;
    let mut v41098: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v41099: u32 = v41098 as u32;
    let mut v41100: u32 = (v41097 as u64 & v41099 as u64) as u32;
    let mut v41101: u32 = ((v41100 as u64) << 1 as u64)
        as u32;
    let mut v41102: u32 = (v41101 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v41103: u32 = (v41100 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v41104: u32 = (v41103 as u64).wrapping_sub(v41102 as u64)
        as u32;
    let mut v41105: u8 = (v41080 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v41106: u8 = (v41105 as u64).wrapping_sub(v41087 as u64)
        as u8;
    let mut v41107: u8 = (v41091 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v41108: u8 = (v41107 as u64).wrapping_sub(v41093 as u64)
        as u8;
    let mut v41109: u32 = (v41104 as u64 >> 1 as u64)
        as u32;
    let mut v41110: u8 = (v41108 as u64 ^ v41106 as u64) as u8;
    let mut v41111: u8 = (v41110 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v41112: u8 = (v41111 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v41113: u32 = v41112 as u32;
    let mut v41114: u64 = v41112 as u64;
    let mut v41115: u32 = (v41113 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v41116: u32 = ((v41113 as u64) << 1 as u64)
        as u32;
    let mut v41117: u32 = (v41116 as u64
        & 500 as u64 as u64) as u32;
    let mut v41118: u32 = (v41115 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v41119: u32 = (v41118 as u64).wrapping_add(v41117 as u64)
        as u32;
    let mut v41120: u64 = v41119 as u64;
    let mut v41121: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41122: u32 = (v41109 as u64 ^ v41096 as u64) as u32;
    let mut v41123: u32 = (v41122 as u64
        ^ 2724497002 as u64 as u64) as u32;
    let mut v41124: u64 = v41114 << 2 as u64;
    let mut v41125: u64 = v41124.wrapping_add(v41121);
    profile_write((*s).ctx, v41125, 4 as u64, v41120);
    let mut v41127: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v41128: u32 = v41127 as u32;
    let mut v41129: u32 = (v41123 as u64 & v41128 as u64) as u32;
    let mut v41130: u32 = ((v41129 as u64) << 1 as u64)
        as u32;
    let mut v41131: u32 = (v41130 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v41132: u32 = (v41129 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v41133: u32 = (v41132 as u64).wrapping_sub(v41131 as u64)
        as u32;
    let mut v41134: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v41135: u32 = v41134 as u32;
    let mut v41136: u32 = (v41123 as u64 & v41135 as u64) as u32;
    let mut v41137: u32 = ((v41136 as u64) << 1 as u64)
        as u32;
    let mut v41138: u32 = (v41137 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v41139: u32 = (v41136 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v41140: u32 = (v41139 as u64).wrapping_sub(v41138 as u64)
        as u32;
    let mut v41141: u32 = (v41133 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v41142: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v41143: u32 = v41142 as u32;
    let mut v41144: u32 = (v41143 as u64
        & 31 as u64 as u64) as u32;
    let mut v41145: u32 = ((v41141 as u64) << v41144) as u32;
    let mut v41146: u32 = ((v41145 as u64) << 1 as u64)
        as u32;
    let mut v41147: u32 = (v41146 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v41148: u32 = (v41140 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v41149: u32 = (v41145 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v41150: u32 = (v41149 as u64).wrapping_sub(v41147 as u64)
        as u32;
    let mut v41151: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v41152: u32 = v41151 as u32;
    let mut v41153: u32 = (v41152 as u64
        & 31 as u64 as u64) as u32;
    let mut v41154: u32 = (v41148 as u64 >> v41153) as u32;
    let mut v41155: u32 = ((v41154 as u64) << 1 as u64)
        as u32;
    let mut v41156: u32 = (v41155 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v41157: u32 = (v41154 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v41158: u32 = (v41157 as u64).wrapping_sub(v41156 as u64)
        as u32;
    let mut v41159: u32 = (v41158 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v41160: u32 = (v41150 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v41161: u32 = (v41160 as u64 | v41159 as u64) as u32;
    let mut v41162: u32 = ((v41161 as u64) << 1 as u64)
        as u32;
    let mut v41163: u32 = (v41162 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v41164: u32 = (v41161 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v41165: u32 = (v41164 as u64).wrapping_sub(v41163 as u64)
        as u32;
    let mut v41166: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v41167: u64 = v41166 ^ (*s).v14059;
    let mut v41168: u32 = v41167 as u32;
    let mut v41169: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41170: u64 = v41124.wrapping_add(v41169);
    let mut v41171: u64 = profile_read((*s).ctx, v41170, 1 as u64);
    let mut v41172: u32 = (v41165 as u64 ^ v41168 as u64) as u32;
    let mut v41173: u32 = (v41172 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v41174: u64 = v41173 as u64;
    let mut v41175: u64 = v41171 << 2 as u64;
    let mut v41176: u64 = v41175 & 1020 as u64 as u64;
    let mut v41177: u64 = v41176.wrapping_add(v41169);
    profile_write((*s).ctx, v41177, 4 as u64, v41174);
    let mut v41179: u64 = (*s)
        .v14058
        .wrapping_add(476 as u64 as u64);
    let mut v41180: u64 = profile_read((*s).ctx, v41179, 4 as u64);
    let mut v41181: u64 = v41180 ^ (*s).v14157;
    let mut v41182: u32 = v41181 as u32;
    let mut v41183: u32 = (v41182 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v41184: u64 = v41183 as u64;
    let mut v41185: u64 = v41045
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v41185);
    let mut v41187: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v41188: u32 = (v41051 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v41189: u64 = v41124.wrapping_add(v41187);
    profile_write((*s).ctx, v41189, 4 as u64, v41184);
    let mut v41191: u64 = v41188 as i32 as u64;
    let mut v41192: u64 = v41191 << 2 as u64;
    let mut v41193: u64 = v41192.wrapping_add((*s).v61);
    let mut v41194: u64 = profile_read((*s).ctx, v41193, 4 as u64);
    let mut v41195: u64 = v41194
        & 4294967295 as u64 as u64;
    let mut v41196: u8 = ((v41195 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v41196 != 0 {
        return 198 as u32
    } else {
        (*s).v68 = 201346 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_198(mut s: *mut forward_state) -> u32 {
    let mut v41198: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v41199: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v41200: u32 = v41199 as u32;
    let mut v41201: u32 = v41198 as u32;
    let mut v41202: u32 = (v41201 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v41203: u64 = v41202 as i32 as u64;
    let mut v41204: u32 = (v41200 as u64 >> 1 as u64)
        as u32;
    let mut v41205: u32 = (v41204 as u64
        & 89 as u64 as u64) as u32;
    let mut v41206: u32 = (v41205 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v41207: u32 = ((v41206 as u64) << 1 as u64)
        as u32;
    let mut v41208: u32 = (v41207 as u64
        & 96 as u64 as u64) as u32;
    let mut v41209: u32 = (v41206 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v41210: u32 = (v41209 as u64).wrapping_sub(v41208 as u64)
        as u32;
    let mut v41211: u32 = (v41210 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v41212: u32 = ((v41211 as u64) << 1 as u64)
        as u32;
    let mut v41213: u32 = (v41212 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v41214: u32 = (v41211 as u64).wrapping_sub(v41213 as u64)
        as u32;
    let mut v41215: u32 = (v41214 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v41216: u32 = (v41215 as u64
        ^ 428247263 as u64 as u64) as u32;
    let mut v41217: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v41218: u32 = v41217 as u32;
    let mut v41219: u32 = (v41216 as u64 & v41218 as u64) as u32;
    let mut v41220: u32 = ((v41219 as u64) << 1 as u64)
        as u32;
    let mut v41221: u32 = (v41220 as u64
        & 206 as u64 as u64) as u32;
    let mut v41222: u32 = (v41219 as u64).wrapping_sub(v41221 as u64)
        as u32;
    let mut v41223: u8 = v41222 as u8;
    let mut v41224: u8 = (v41223 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v41225: u8 = (v41224 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v41226: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v41227: u8 = v41226 as u8;
    let mut v41228: u8 = (v41227 as u64
        & 31 as u64 as u64) as u8;
    let mut v41229: u8 = (v41225 as u64 >> v41228 as i32)
        as u8;
    let mut v41230: u64 = v41203 << 3 as u64;
    let mut v41231: u64 = v41230.wrapping_add((*s).v84);
    let mut v41232: u64 = profile_read((*s).ctx, v41231, 8 as u64);
    let mut v41233: u8 = ((v41229 as u64) << 1 as u64)
        as u8;
    let mut v41234: u8 = v41215 as u8;
    let mut v41235: u8 = (v41234 as u64
        ^ 223 as u64 as u64) as u8;
    let mut v41236: u8 = (v41233 as u64
        & 20 as u64 as u64) as u8;
    let mut v41237: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v41238: u8 = v41237 as u8;
    let mut v41239: u8 = (v41238 as u64
        & 31 as u64 as u64) as u8;
    let mut v41240: u8 = ((v41235 as u64) << v41239 as i32)
        as u8;
    let mut v41241: u8 = ((v41240 as u64) << 1 as u64)
        as u8;
    let mut v41242: u8 = (v41241 as u64
        & 100 as u64 as u64) as u8;
    let mut v41243: u64 = v41232
        .wrapping_add(18446744072017982846 as u64 as u64);
    let mut v41244: u64 = profile_read((*s).ctx, v41243, 4 as u64);
    let mut v41245: u32 = v41244 as u32;
    let mut v41246: u32 = (v41245 as u64
        ^ 2885863425 as u64 as u64) as u32;
    let mut v41247: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v41248: u32 = v41247 as u32;
    let mut v41249: u32 = (v41246 as u64 & v41248 as u64) as u32;
    let mut v41250: u32 = ((v41249 as u64) << 1 as u64)
        as u32;
    let mut v41251: u32 = (v41250 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v41252: u32 = (v41249 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v41253: u32 = (v41252 as u64).wrapping_sub(v41251 as u64)
        as u32;
    let mut v41254: u8 = (v41229 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v41255: u8 = (v41254 as u64).wrapping_sub(v41236 as u64)
        as u8;
    let mut v41256: u8 = (v41240 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v41257: u8 = (v41256 as u64).wrapping_sub(v41242 as u64)
        as u8;
    let mut v41258: u32 = (v41253 as u64 >> 1 as u64)
        as u32;
    let mut v41259: u8 = (v41257 as u64 ^ v41255 as u64) as u8;
    let mut v41260: u8 = (v41259 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v41261: u8 = (v41260 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v41262: u32 = v41261 as u32;
    let mut v41263: u64 = v41261 as u64;
    let mut v41264: u32 = (v41262 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v41265: u32 = ((v41262 as u64) << 1 as u64)
        as u32;
    let mut v41266: u32 = (v41265 as u64
        & 500 as u64 as u64) as u32;
    let mut v41267: u32 = (v41264 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v41268: u32 = (v41267 as u64).wrapping_add(v41266 as u64)
        as u32;
    let mut v41269: u64 = v41268 as u64;
    let mut v41270: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41271: u32 = (v41258 as u64 ^ v41245 as u64) as u32;
    let mut v41272: u32 = (v41271 as u64
        ^ 2724497001 as u64 as u64) as u32;
    let mut v41273: u64 = v41263 << 2 as u64;
    let mut v41274: u64 = v41273.wrapping_add(v41270);
    profile_write((*s).ctx, v41274, 4 as u64, v41269);
    let mut v41276: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v41277: u32 = v41276 as u32;
    let mut v41278: u32 = (v41272 as u64 & v41277 as u64) as u32;
    let mut v41279: u32 = ((v41278 as u64) << 1 as u64)
        as u32;
    let mut v41280: u32 = (v41279 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v41281: u32 = (v41278 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v41282: u32 = (v41281 as u64).wrapping_sub(v41280 as u64)
        as u32;
    let mut v41283: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v41284: u32 = v41283 as u32;
    let mut v41285: u32 = (v41272 as u64 & v41284 as u64) as u32;
    let mut v41286: u32 = ((v41285 as u64) << 1 as u64)
        as u32;
    let mut v41287: u32 = (v41286 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v41288: u32 = (v41285 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v41289: u32 = (v41288 as u64).wrapping_sub(v41287 as u64)
        as u32;
    let mut v41290: u32 = (v41282 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v41291: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v41292: u32 = v41291 as u32;
    let mut v41293: u32 = (v41292 as u64
        & 31 as u64 as u64) as u32;
    let mut v41294: u32 = ((v41290 as u64) << v41293) as u32;
    let mut v41295: u32 = ((v41294 as u64) << 1 as u64)
        as u32;
    let mut v41296: u32 = (v41295 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v41297: u32 = (v41289 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v41298: u32 = (v41294 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v41299: u32 = (v41298 as u64).wrapping_sub(v41296 as u64)
        as u32;
    let mut v41300: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v41301: u32 = v41300 as u32;
    let mut v41302: u32 = (v41301 as u64
        & 31 as u64 as u64) as u32;
    let mut v41303: u32 = (v41297 as u64 >> v41302) as u32;
    let mut v41304: u32 = ((v41303 as u64) << 1 as u64)
        as u32;
    let mut v41305: u32 = (v41304 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v41306: u32 = (v41303 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v41307: u32 = (v41306 as u64).wrapping_sub(v41305 as u64)
        as u32;
    let mut v41308: u32 = (v41307 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v41309: u32 = (v41299 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v41310: u32 = (v41309 as u64 | v41308 as u64) as u32;
    let mut v41311: u32 = ((v41310 as u64) << 1 as u64)
        as u32;
    let mut v41312: u32 = (v41311 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v41313: u32 = (v41310 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v41314: u32 = (v41313 as u64).wrapping_sub(v41312 as u64)
        as u32;
    let mut v41315: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v41316: u64 = v41315 ^ (*s).v14059;
    let mut v41317: u32 = v41316 as u32;
    let mut v41318: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41319: u64 = v41273.wrapping_add(v41318);
    let mut v41320: u64 = profile_read((*s).ctx, v41319, 1 as u64);
    let mut v41321: u32 = (v41314 as u64 ^ v41317 as u64) as u32;
    let mut v41322: u32 = (v41321 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v41323: u64 = v41322 as u64;
    let mut v41324: u64 = v41320 << 2 as u64;
    let mut v41325: u64 = v41324 & 1020 as u64 as u64;
    let mut v41326: u64 = v41325.wrapping_add(v41318);
    profile_write((*s).ctx, v41326, 4 as u64, v41323);
    let mut v41328: u64 = (*s)
        .v14058
        .wrapping_add(464 as u64 as u64);
    let mut v41329: u64 = profile_read((*s).ctx, v41328, 4 as u64);
    let mut v41330: u64 = v41329 ^ (*s).v14157;
    let mut v41331: u32 = v41330 as u32;
    let mut v41332: u32 = (v41331 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v41333: u64 = v41332 as u64;
    let mut v41334: u64 = v41198
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v41334);
    let mut v41336: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v41337: u32 = (v41201 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v41338: u64 = v41273.wrapping_add(v41336);
    profile_write((*s).ctx, v41338, 4 as u64, v41333);
    let mut v41340: u64 = v41337 as i32 as u64;
    let mut v41341: u64 = v41340 << 2 as u64;
    let mut v41342: u64 = v41341.wrapping_add((*s).v61);
    let mut v41343: u64 = profile_read((*s).ctx, v41342, 4 as u64);
    let mut v41344: u64 = v41343
        & 4294967295 as u64 as u64;
    let mut v41345: u8 = ((v41344 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v41345 != 0 {
        return 199 as u32
    } else {
        (*s).v68 = 201498 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_199(mut s: *mut forward_state) -> u32 {
    let mut v41347: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v41348: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v41349: u32 = v41348 as u32;
    let mut v41350: u32 = (v41349 as u64
        & 179 as u64 as u64) as u32;
    let mut v41351: u32 = ((v41349 as u64) << 1 as u64)
        as u32;
    let mut v41352: u32 = (v41351 as u64
        & 2 as u64 as u64) as u32;
    let mut v41353: u32 = v41347 as u32;
    let mut v41354: u32 = (v41353 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v41355: u32 = (v41350 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v41356: u32 = (v41355 as u64).wrapping_sub(v41352 as u64)
        as u32;
    let mut v41357: u64 = v41354 as i32 as u64;
    let mut v41358: u32 = (v41356 as u64 >> 1 as u64)
        as u32;
    let mut v41359: u32 = (v41358 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v41360: u32 = ((v41359 as u64) << 1 as u64)
        as u32;
    let mut v41361: u32 = (v41360 as u64
        & 96 as u64 as u64) as u32;
    let mut v41362: u32 = (v41359 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v41363: u32 = (v41362 as u64).wrapping_sub(v41361 as u64)
        as u32;
    let mut v41364: u32 = (v41363 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v41365: u32 = ((v41364 as u64) << 1 as u64)
        as u32;
    let mut v41366: u32 = (v41365 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v41367: u32 = (v41364 as u64).wrapping_sub(v41366 as u64)
        as u32;
    let mut v41368: u32 = (v41367 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v41369: u32 = (v41368 as u64
        ^ 428247262 as u64 as u64) as u32;
    let mut v41370: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v41371: u32 = v41370 as u32;
    let mut v41372: u32 = (v41369 as u64 & v41371 as u64) as u32;
    let mut v41373: u32 = ((v41372 as u64) << 1 as u64)
        as u32;
    let mut v41374: u32 = (v41373 as u64
        & 206 as u64 as u64) as u32;
    let mut v41375: u32 = (v41372 as u64).wrapping_sub(v41374 as u64)
        as u32;
    let mut v41376: u8 = v41375 as u8;
    let mut v41377: u8 = (v41376 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v41378: u8 = (v41377 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v41379: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v41380: u8 = v41379 as u8;
    let mut v41381: u8 = (v41380 as u64
        & 31 as u64 as u64) as u8;
    let mut v41382: u8 = (v41378 as u64 >> v41381 as i32)
        as u8;
    let mut v41383: u64 = v41357 << 3 as u64;
    let mut v41384: u64 = v41383.wrapping_add((*s).v84);
    let mut v41385: u64 = profile_read((*s).ctx, v41384, 8 as u64);
    let mut v41386: u8 = ((v41382 as u64) << 1 as u64)
        as u8;
    let mut v41387: u8 = v41368 as u8;
    let mut v41388: u8 = (v41387 as u64
        ^ 222 as u64 as u64) as u8;
    let mut v41389: u8 = (v41386 as u64
        & 20 as u64 as u64) as u8;
    let mut v41390: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v41391: u8 = v41390 as u8;
    let mut v41392: u8 = (v41391 as u64
        & 31 as u64 as u64) as u8;
    let mut v41393: u8 = ((v41388 as u64) << v41392 as i32)
        as u8;
    let mut v41394: u8 = ((v41393 as u64) << 1 as u64)
        as u8;
    let mut v41395: u8 = (v41394 as u64
        & 100 as u64 as u64) as u8;
    let mut v41396: u64 = v41385
        .wrapping_add(18446744072017982842 as u64 as u64);
    let mut v41397: u64 = profile_read((*s).ctx, v41396, 4 as u64);
    let mut v41398: u32 = v41397 as u32;
    let mut v41399: u32 = (v41398 as u64
        ^ 2885863424 as u64 as u64) as u32;
    let mut v41400: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v41401: u32 = v41400 as u32;
    let mut v41402: u32 = (v41399 as u64 & v41401 as u64) as u32;
    let mut v41403: u32 = ((v41402 as u64) << 1 as u64)
        as u32;
    let mut v41404: u32 = (v41403 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v41405: u32 = (v41402 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v41406: u32 = (v41405 as u64).wrapping_sub(v41404 as u64)
        as u32;
    let mut v41407: u8 = (v41382 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v41408: u8 = (v41407 as u64).wrapping_sub(v41389 as u64)
        as u8;
    let mut v41409: u8 = (v41393 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v41410: u8 = (v41409 as u64).wrapping_sub(v41395 as u64)
        as u8;
    let mut v41411: u32 = (v41406 as u64 >> 1 as u64)
        as u32;
    let mut v41412: u8 = (v41410 as u64 ^ v41408 as u64) as u8;
    let mut v41413: u8 = (v41412 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v41414: u8 = (v41413 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v41415: u32 = v41414 as u32;
    let mut v41416: u64 = v41414 as u64;
    let mut v41417: u32 = (v41415 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v41418: u32 = ((v41415 as u64) << 1 as u64)
        as u32;
    let mut v41419: u32 = (v41418 as u64
        & 500 as u64 as u64) as u32;
    let mut v41420: u32 = (v41417 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v41421: u32 = (v41420 as u64).wrapping_add(v41419 as u64)
        as u32;
    let mut v41422: u64 = v41421 as u64;
    let mut v41423: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41424: u32 = (v41411 as u64 ^ v41398 as u64) as u32;
    let mut v41425: u32 = (v41424 as u64
        ^ 2724497000 as u64 as u64) as u32;
    let mut v41426: u64 = v41416 << 2 as u64;
    let mut v41427: u64 = v41426.wrapping_add(v41423);
    profile_write((*s).ctx, v41427, 4 as u64, v41422);
    let mut v41429: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v41430: u32 = v41429 as u32;
    let mut v41431: u32 = (v41425 as u64 & v41430 as u64) as u32;
    let mut v41432: u32 = ((v41431 as u64) << 1 as u64)
        as u32;
    let mut v41433: u32 = (v41432 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v41434: u32 = (v41431 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v41435: u32 = (v41434 as u64).wrapping_sub(v41433 as u64)
        as u32;
    let mut v41436: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v41437: u32 = v41436 as u32;
    let mut v41438: u32 = (v41425 as u64 & v41437 as u64) as u32;
    let mut v41439: u32 = ((v41438 as u64) << 1 as u64)
        as u32;
    let mut v41440: u32 = (v41439 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v41441: u32 = (v41438 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v41442: u32 = (v41441 as u64).wrapping_sub(v41440 as u64)
        as u32;
    let mut v41443: u32 = (v41435 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v41444: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v41445: u32 = v41444 as u32;
    let mut v41446: u32 = (v41445 as u64
        & 31 as u64 as u64) as u32;
    let mut v41447: u32 = ((v41443 as u64) << v41446) as u32;
    let mut v41448: u32 = ((v41447 as u64) << 1 as u64)
        as u32;
    let mut v41449: u32 = (v41448 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v41450: u32 = (v41442 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v41451: u32 = (v41447 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v41452: u32 = (v41451 as u64).wrapping_sub(v41449 as u64)
        as u32;
    let mut v41453: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v41454: u32 = v41453 as u32;
    let mut v41455: u32 = (v41454 as u64
        & 31 as u64 as u64) as u32;
    let mut v41456: u32 = (v41450 as u64 >> v41455) as u32;
    let mut v41457: u32 = ((v41456 as u64) << 1 as u64)
        as u32;
    let mut v41458: u32 = (v41457 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v41459: u32 = (v41456 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v41460: u32 = (v41459 as u64).wrapping_sub(v41458 as u64)
        as u32;
    let mut v41461: u32 = (v41460 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v41462: u32 = (v41452 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v41463: u32 = (v41462 as u64 | v41461 as u64) as u32;
    let mut v41464: u32 = ((v41463 as u64) << 1 as u64)
        as u32;
    let mut v41465: u32 = (v41464 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v41466: u32 = (v41463 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v41467: u32 = (v41466 as u64).wrapping_sub(v41465 as u64)
        as u32;
    let mut v41468: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v41469: u64 = v41468 ^ (*s).v14059;
    let mut v41470: u32 = v41469 as u32;
    let mut v41471: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41472: u64 = v41426.wrapping_add(v41471);
    let mut v41473: u64 = profile_read((*s).ctx, v41472, 1 as u64);
    let mut v41474: u32 = (v41467 as u64 ^ v41470 as u64) as u32;
    let mut v41475: u32 = (v41474 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v41476: u64 = v41475 as u64;
    let mut v41477: u64 = v41473 << 2 as u64;
    let mut v41478: u64 = v41477 & 1020 as u64 as u64;
    let mut v41479: u64 = v41478.wrapping_add(v41471);
    profile_write((*s).ctx, v41479, 4 as u64, v41476);
    let mut v41481: u64 = (*s)
        .v14058
        .wrapping_add(468 as u64 as u64);
    let mut v41482: u64 = profile_read((*s).ctx, v41481, 4 as u64);
    let mut v41483: u64 = v41482 ^ (*s).v14157;
    let mut v41484: u32 = v41483 as u32;
    let mut v41485: u32 = (v41484 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v41486: u64 = v41485 as u64;
    let mut v41487: u64 = v41347
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v41487);
    let mut v41489: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v41490: u32 = (v41353 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v41491: u64 = v41426.wrapping_add(v41489);
    profile_write((*s).ctx, v41491, 4 as u64, v41486);
    let mut v41493: u64 = v41490 as i32 as u64;
    let mut v41494: u64 = v41493 << 2 as u64;
    let mut v41495: u64 = v41494.wrapping_add((*s).v61);
    let mut v41496: u64 = profile_read((*s).ctx, v41495, 4 as u64);
    let mut v41497: u64 = v41496
        & 4294967295 as u64 as u64;
    let mut v41498: u8 = ((v41497 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v41498 != 0 {
        return 200 as u32
    } else {
        (*s).v68 = 201650 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_200(mut s: *mut forward_state) -> u32 {
    let mut v41500: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v41501: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v41502: u32 = v41501 as u32;
    let mut v41503: u32 = (v41502 as u64
        & 180 as u64 as u64) as u32;
    let mut v41504: u32 = ((v41502 as u64) << 1 as u64)
        as u32;
    let mut v41505: u32 = (v41504 as u64
        & 8 as u64 as u64) as u32;
    let mut v41506: u32 = v41500 as u32;
    let mut v41507: u32 = (v41506 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v41508: u32 = (v41503 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v41509: u32 = (v41508 as u64).wrapping_sub(v41505 as u64)
        as u32;
    let mut v41510: u64 = v41507 as i32 as u64;
    let mut v41511: u32 = (v41509 as u64 >> 1 as u64)
        as u32;
    let mut v41512: u32 = (v41511 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v41513: u32 = ((v41512 as u64) << 1 as u64)
        as u32;
    let mut v41514: u32 = (v41513 as u64
        & 96 as u64 as u64) as u32;
    let mut v41515: u32 = (v41512 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v41516: u32 = (v41515 as u64).wrapping_sub(v41514 as u64)
        as u32;
    let mut v41517: u32 = (v41516 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v41518: u32 = ((v41517 as u64) << 1 as u64)
        as u32;
    let mut v41519: u32 = (v41518 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v41520: u32 = (v41517 as u64).wrapping_sub(v41519 as u64)
        as u32;
    let mut v41521: u32 = (v41520 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v41522: u32 = (v41521 as u64
        ^ 428247257 as u64 as u64) as u32;
    let mut v41523: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v41524: u32 = v41523 as u32;
    let mut v41525: u32 = (v41522 as u64 & v41524 as u64) as u32;
    let mut v41526: u32 = ((v41525 as u64) << 1 as u64)
        as u32;
    let mut v41527: u32 = (v41526 as u64
        & 206 as u64 as u64) as u32;
    let mut v41528: u32 = (v41525 as u64).wrapping_sub(v41527 as u64)
        as u32;
    let mut v41529: u8 = v41528 as u8;
    let mut v41530: u8 = (v41529 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v41531: u8 = (v41530 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v41532: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v41533: u8 = v41532 as u8;
    let mut v41534: u8 = (v41533 as u64
        & 31 as u64 as u64) as u8;
    let mut v41535: u8 = (v41531 as u64 >> v41534 as i32)
        as u8;
    let mut v41536: u64 = v41510 << 3 as u64;
    let mut v41537: u64 = v41536.wrapping_add((*s).v84);
    let mut v41538: u64 = profile_read((*s).ctx, v41537, 8 as u64);
    let mut v41539: u8 = ((v41535 as u64) << 1 as u64)
        as u8;
    let mut v41540: u8 = v41521 as u8;
    let mut v41541: u8 = (v41540 as u64
        ^ 217 as u64 as u64) as u8;
    let mut v41542: u8 = (v41539 as u64
        & 20 as u64 as u64) as u8;
    let mut v41543: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v41544: u8 = v41543 as u8;
    let mut v41545: u8 = (v41544 as u64
        & 31 as u64 as u64) as u8;
    let mut v41546: u8 = ((v41541 as u64) << v41545 as i32)
        as u8;
    let mut v41547: u8 = ((v41546 as u64) << 1 as u64)
        as u8;
    let mut v41548: u8 = (v41547 as u64
        & 100 as u64 as u64) as u8;
    let mut v41549: u64 = v41538
        .wrapping_add(18446744072017982838 as u64 as u64);
    let mut v41550: u64 = profile_read((*s).ctx, v41549, 4 as u64);
    let mut v41551: u32 = v41550 as u32;
    let mut v41552: u32 = (v41551 as u64
        ^ 2885863431 as u64 as u64) as u32;
    let mut v41553: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v41554: u32 = v41553 as u32;
    let mut v41555: u32 = (v41552 as u64 & v41554 as u64) as u32;
    let mut v41556: u32 = ((v41555 as u64) << 1 as u64)
        as u32;
    let mut v41557: u32 = (v41556 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v41558: u32 = (v41555 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v41559: u32 = (v41558 as u64).wrapping_sub(v41557 as u64)
        as u32;
    let mut v41560: u8 = (v41535 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v41561: u8 = (v41560 as u64).wrapping_sub(v41542 as u64)
        as u8;
    let mut v41562: u8 = (v41546 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v41563: u8 = (v41562 as u64).wrapping_sub(v41548 as u64)
        as u8;
    let mut v41564: u32 = (v41559 as u64 >> 1 as u64)
        as u32;
    let mut v41565: u8 = (v41563 as u64 ^ v41561 as u64) as u8;
    let mut v41566: u8 = (v41565 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v41567: u8 = (v41566 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v41568: u32 = v41567 as u32;
    let mut v41569: u64 = v41567 as u64;
    let mut v41570: u32 = (v41568 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v41571: u32 = ((v41568 as u64) << 1 as u64)
        as u32;
    let mut v41572: u32 = (v41571 as u64
        & 500 as u64 as u64) as u32;
    let mut v41573: u32 = (v41570 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v41574: u32 = (v41573 as u64).wrapping_add(v41572 as u64)
        as u32;
    let mut v41575: u64 = v41574 as u64;
    let mut v41576: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41577: u32 = (v41564 as u64 ^ v41551 as u64) as u32;
    let mut v41578: u32 = (v41577 as u64
        ^ 2724497007 as u64 as u64) as u32;
    let mut v41579: u64 = v41569 << 2 as u64;
    let mut v41580: u64 = v41579.wrapping_add(v41576);
    profile_write((*s).ctx, v41580, 4 as u64, v41575);
    let mut v41582: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v41583: u32 = v41582 as u32;
    let mut v41584: u32 = (v41578 as u64 & v41583 as u64) as u32;
    let mut v41585: u32 = ((v41584 as u64) << 1 as u64)
        as u32;
    let mut v41586: u32 = (v41585 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v41587: u32 = (v41584 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v41588: u32 = (v41587 as u64).wrapping_sub(v41586 as u64)
        as u32;
    let mut v41589: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v41590: u32 = v41589 as u32;
    let mut v41591: u32 = (v41578 as u64 & v41590 as u64) as u32;
    let mut v41592: u32 = ((v41591 as u64) << 1 as u64)
        as u32;
    let mut v41593: u32 = (v41592 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v41594: u32 = (v41591 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v41595: u32 = (v41594 as u64).wrapping_sub(v41593 as u64)
        as u32;
    let mut v41596: u32 = (v41588 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v41597: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v41598: u32 = v41597 as u32;
    let mut v41599: u32 = (v41598 as u64
        & 31 as u64 as u64) as u32;
    let mut v41600: u32 = ((v41596 as u64) << v41599) as u32;
    let mut v41601: u32 = ((v41600 as u64) << 1 as u64)
        as u32;
    let mut v41602: u32 = (v41601 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v41603: u32 = (v41595 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v41604: u32 = (v41600 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v41605: u32 = (v41604 as u64).wrapping_sub(v41602 as u64)
        as u32;
    let mut v41606: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v41607: u32 = v41606 as u32;
    let mut v41608: u32 = (v41607 as u64
        & 31 as u64 as u64) as u32;
    let mut v41609: u32 = (v41603 as u64 >> v41608) as u32;
    let mut v41610: u32 = ((v41609 as u64) << 1 as u64)
        as u32;
    let mut v41611: u32 = (v41610 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v41612: u32 = (v41609 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v41613: u32 = (v41612 as u64).wrapping_sub(v41611 as u64)
        as u32;
    let mut v41614: u32 = (v41613 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v41615: u32 = (v41605 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v41616: u32 = (v41615 as u64 | v41614 as u64) as u32;
    let mut v41617: u32 = ((v41616 as u64) << 1 as u64)
        as u32;
    let mut v41618: u32 = (v41617 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v41619: u32 = (v41616 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v41620: u32 = (v41619 as u64).wrapping_sub(v41618 as u64)
        as u32;
    let mut v41621: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v41622: u64 = v41621 ^ (*s).v14059;
    let mut v41623: u32 = v41622 as u32;
    let mut v41624: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41625: u64 = v41579.wrapping_add(v41624);
    let mut v41626: u64 = profile_read((*s).ctx, v41625, 1 as u64);
    let mut v41627: u32 = (v41620 as u64 ^ v41623 as u64) as u32;
    let mut v41628: u32 = (v41627 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v41629: u64 = v41628 as u64;
    let mut v41630: u64 = v41626 << 2 as u64;
    let mut v41631: u64 = v41630 & 1020 as u64 as u64;
    let mut v41632: u64 = v41631.wrapping_add(v41624);
    profile_write((*s).ctx, v41632, 4 as u64, v41629);
    let mut v41634: u64 = (*s)
        .v14058
        .wrapping_add(456 as u64 as u64);
    let mut v41635: u64 = profile_read((*s).ctx, v41634, 4 as u64);
    let mut v41636: u64 = v41635 ^ (*s).v14157;
    let mut v41637: u32 = v41636 as u32;
    let mut v41638: u32 = (v41637 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v41639: u64 = v41638 as u64;
    let mut v41640: u64 = v41500
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v41640);
    let mut v41642: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v41643: u32 = (v41506 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v41644: u64 = v41579.wrapping_add(v41642);
    profile_write((*s).ctx, v41644, 4 as u64, v41639);
    let mut v41646: u64 = v41643 as i32 as u64;
    let mut v41647: u64 = v41646 << 2 as u64;
    let mut v41648: u64 = v41647.wrapping_add((*s).v61);
    let mut v41649: u64 = profile_read((*s).ctx, v41648, 4 as u64);
    let mut v41650: u64 = v41649
        & 4294967295 as u64 as u64;
    let mut v41651: u8 = ((v41650 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v41651 != 0 {
        return 201 as u32
    } else {
        (*s).v68 = 201802 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_201(mut s: *mut forward_state) -> u32 {
    let mut v41653: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v41654: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v41655: u32 = v41654 as u32;
    let mut v41656: u32 = (v41655 as u64
        & 181 as u64 as u64) as u32;
    let mut v41657: u32 = ((v41655 as u64) << 1 as u64)
        as u32;
    let mut v41658: u32 = (v41657 as u64
        & 10 as u64 as u64) as u32;
    let mut v41659: u32 = v41653 as u32;
    let mut v41660: u32 = (v41659 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v41661: u32 = (v41656 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v41662: u32 = (v41661 as u64).wrapping_sub(v41658 as u64)
        as u32;
    let mut v41663: u64 = v41660 as i32 as u64;
    let mut v41664: u32 = (v41662 as u64 >> 1 as u64)
        as u32;
    let mut v41665: u32 = (v41664 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v41666: u32 = ((v41665 as u64) << 1 as u64)
        as u32;
    let mut v41667: u32 = (v41666 as u64
        & 96 as u64 as u64) as u32;
    let mut v41668: u32 = (v41665 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v41669: u32 = (v41668 as u64).wrapping_sub(v41667 as u64)
        as u32;
    let mut v41670: u32 = (v41669 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v41671: u32 = ((v41670 as u64) << 1 as u64)
        as u32;
    let mut v41672: u32 = (v41671 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v41673: u32 = (v41670 as u64).wrapping_sub(v41672 as u64)
        as u32;
    let mut v41674: u32 = (v41673 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v41675: u32 = (v41674 as u64
        ^ 428247256 as u64 as u64) as u32;
    let mut v41676: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v41677: u32 = v41676 as u32;
    let mut v41678: u32 = (v41675 as u64 & v41677 as u64) as u32;
    let mut v41679: u32 = ((v41678 as u64) << 1 as u64)
        as u32;
    let mut v41680: u32 = (v41679 as u64
        & 206 as u64 as u64) as u32;
    let mut v41681: u32 = (v41678 as u64).wrapping_sub(v41680 as u64)
        as u32;
    let mut v41682: u8 = v41681 as u8;
    let mut v41683: u8 = (v41682 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v41684: u8 = (v41683 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v41685: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v41686: u8 = v41685 as u8;
    let mut v41687: u8 = (v41686 as u64
        & 31 as u64 as u64) as u8;
    let mut v41688: u8 = (v41684 as u64 >> v41687 as i32)
        as u8;
    let mut v41689: u64 = v41663 << 3 as u64;
    let mut v41690: u64 = v41689.wrapping_add((*s).v84);
    let mut v41691: u64 = profile_read((*s).ctx, v41690, 8 as u64);
    let mut v41692: u8 = ((v41688 as u64) << 1 as u64)
        as u8;
    let mut v41693: u8 = v41674 as u8;
    let mut v41694: u8 = (v41693 as u64
        ^ 216 as u64 as u64) as u8;
    let mut v41695: u8 = (v41692 as u64
        & 20 as u64 as u64) as u8;
    let mut v41696: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v41697: u8 = v41696 as u8;
    let mut v41698: u8 = (v41697 as u64
        & 31 as u64 as u64) as u8;
    let mut v41699: u8 = ((v41694 as u64) << v41698 as i32)
        as u8;
    let mut v41700: u8 = ((v41699 as u64) << 1 as u64)
        as u8;
    let mut v41701: u8 = (v41700 as u64
        & 100 as u64 as u64) as u8;
    let mut v41702: u64 = v41691
        .wrapping_add(18446744072017982834 as u64 as u64);
    let mut v41703: u64 = profile_read((*s).ctx, v41702, 4 as u64);
    let mut v41704: u32 = v41703 as u32;
    let mut v41705: u32 = (v41704 as u64
        ^ 2885863430 as u64 as u64) as u32;
    let mut v41706: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v41707: u32 = v41706 as u32;
    let mut v41708: u32 = (v41705 as u64 & v41707 as u64) as u32;
    let mut v41709: u32 = ((v41708 as u64) << 1 as u64)
        as u32;
    let mut v41710: u32 = (v41709 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v41711: u32 = (v41708 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v41712: u32 = (v41711 as u64).wrapping_sub(v41710 as u64)
        as u32;
    let mut v41713: u8 = (v41688 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v41714: u8 = (v41713 as u64).wrapping_sub(v41695 as u64)
        as u8;
    let mut v41715: u8 = (v41699 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v41716: u8 = (v41715 as u64).wrapping_sub(v41701 as u64)
        as u8;
    let mut v41717: u32 = (v41712 as u64 >> 1 as u64)
        as u32;
    let mut v41718: u8 = (v41716 as u64 ^ v41714 as u64) as u8;
    let mut v41719: u8 = (v41718 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v41720: u8 = (v41719 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v41721: u32 = v41720 as u32;
    let mut v41722: u64 = v41720 as u64;
    let mut v41723: u32 = (v41721 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v41724: u32 = ((v41721 as u64) << 1 as u64)
        as u32;
    let mut v41725: u32 = (v41724 as u64
        & 500 as u64 as u64) as u32;
    let mut v41726: u32 = (v41723 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v41727: u32 = (v41726 as u64).wrapping_add(v41725 as u64)
        as u32;
    let mut v41728: u64 = v41727 as u64;
    let mut v41729: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41730: u32 = (v41717 as u64 ^ v41704 as u64) as u32;
    let mut v41731: u32 = (v41730 as u64
        ^ 2724497006 as u64 as u64) as u32;
    let mut v41732: u64 = v41722 << 2 as u64;
    let mut v41733: u64 = v41732.wrapping_add(v41729);
    profile_write((*s).ctx, v41733, 4 as u64, v41728);
    let mut v41735: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v41736: u32 = v41735 as u32;
    let mut v41737: u32 = (v41731 as u64 & v41736 as u64) as u32;
    let mut v41738: u32 = ((v41737 as u64) << 1 as u64)
        as u32;
    let mut v41739: u32 = (v41738 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v41740: u32 = (v41737 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v41741: u32 = (v41740 as u64).wrapping_sub(v41739 as u64)
        as u32;
    let mut v41742: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v41743: u32 = v41742 as u32;
    let mut v41744: u32 = (v41731 as u64 & v41743 as u64) as u32;
    let mut v41745: u32 = ((v41744 as u64) << 1 as u64)
        as u32;
    let mut v41746: u32 = (v41745 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v41747: u32 = (v41744 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v41748: u32 = (v41747 as u64).wrapping_sub(v41746 as u64)
        as u32;
    let mut v41749: u32 = (v41741 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v41750: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v41751: u32 = v41750 as u32;
    let mut v41752: u32 = (v41751 as u64
        & 31 as u64 as u64) as u32;
    let mut v41753: u32 = ((v41749 as u64) << v41752) as u32;
    let mut v41754: u32 = ((v41753 as u64) << 1 as u64)
        as u32;
    let mut v41755: u32 = (v41754 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v41756: u32 = (v41748 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v41757: u32 = (v41753 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v41758: u32 = (v41757 as u64).wrapping_sub(v41755 as u64)
        as u32;
    let mut v41759: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v41760: u32 = v41759 as u32;
    let mut v41761: u32 = (v41760 as u64
        & 31 as u64 as u64) as u32;
    let mut v41762: u32 = (v41756 as u64 >> v41761) as u32;
    let mut v41763: u32 = ((v41762 as u64) << 1 as u64)
        as u32;
    let mut v41764: u32 = (v41763 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v41765: u32 = (v41762 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v41766: u32 = (v41765 as u64).wrapping_sub(v41764 as u64)
        as u32;
    let mut v41767: u32 = (v41766 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v41768: u32 = (v41758 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v41769: u32 = (v41768 as u64 | v41767 as u64) as u32;
    let mut v41770: u32 = ((v41769 as u64) << 1 as u64)
        as u32;
    let mut v41771: u32 = (v41770 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v41772: u32 = (v41769 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v41773: u32 = (v41772 as u64).wrapping_sub(v41771 as u64)
        as u32;
    let mut v41774: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v41775: u64 = v41774 ^ (*s).v14059;
    let mut v41776: u32 = v41775 as u32;
    let mut v41777: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41778: u64 = v41732.wrapping_add(v41777);
    let mut v41779: u64 = profile_read((*s).ctx, v41778, 1 as u64);
    let mut v41780: u32 = (v41773 as u64 ^ v41776 as u64) as u32;
    let mut v41781: u32 = (v41780 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v41782: u64 = v41781 as u64;
    let mut v41783: u64 = v41779 << 2 as u64;
    let mut v41784: u64 = v41783 & 1020 as u64 as u64;
    let mut v41785: u64 = v41784.wrapping_add(v41777);
    profile_write((*s).ctx, v41785, 4 as u64, v41782);
    let mut v41787: u64 = (*s)
        .v14058
        .wrapping_add(460 as u64 as u64);
    let mut v41788: u64 = profile_read((*s).ctx, v41787, 4 as u64);
    let mut v41789: u64 = v41788 ^ (*s).v14157;
    let mut v41790: u32 = v41789 as u32;
    let mut v41791: u32 = (v41790 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v41792: u64 = v41791 as u64;
    let mut v41793: u64 = v41653
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v41793);
    let mut v41795: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v41796: u32 = (v41659 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v41797: u64 = v41732.wrapping_add(v41795);
    profile_write((*s).ctx, v41797, 4 as u64, v41792);
    let mut v41799: u64 = v41796 as i32 as u64;
    let mut v41800: u64 = v41799 << 2 as u64;
    let mut v41801: u64 = v41800.wrapping_add((*s).v61);
    let mut v41802: u64 = profile_read((*s).ctx, v41801, 4 as u64);
    let mut v41803: u64 = v41802
        & 4294967295 as u64 as u64;
    let mut v41804: u8 = ((v41803 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v41804 != 0 {
        return 202 as u32
    } else {
        (*s).v68 = 201954 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_202(mut s: *mut forward_state) -> u32 {
    let mut v41806: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v41807: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v41808: u32 = v41807 as u32;
    let mut v41809: u32 = (v41808 as u64
        & 182 as u64 as u64) as u32;
    let mut v41810: u32 = ((v41808 as u64) << 1 as u64)
        as u32;
    let mut v41811: u32 = (v41810 as u64
        & 8 as u64 as u64) as u32;
    let mut v41812: u32 = v41806 as u32;
    let mut v41813: u32 = (v41812 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v41814: u32 = (v41809 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v41815: u32 = (v41814 as u64).wrapping_sub(v41811 as u64)
        as u32;
    let mut v41816: u64 = v41813 as i32 as u64;
    let mut v41817: u32 = (v41815 as u64 >> 1 as u64)
        as u32;
    let mut v41818: u32 = (v41817 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v41819: u32 = ((v41818 as u64) << 1 as u64)
        as u32;
    let mut v41820: u32 = (v41819 as u64
        & 96 as u64 as u64) as u32;
    let mut v41821: u32 = (v41818 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v41822: u32 = (v41821 as u64).wrapping_sub(v41820 as u64)
        as u32;
    let mut v41823: u32 = (v41822 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v41824: u32 = ((v41823 as u64) << 1 as u64)
        as u32;
    let mut v41825: u32 = (v41824 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v41826: u32 = (v41823 as u64).wrapping_sub(v41825 as u64)
        as u32;
    let mut v41827: u32 = (v41826 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v41828: u32 = (v41827 as u64
        ^ 428247259 as u64 as u64) as u32;
    let mut v41829: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v41830: u32 = v41829 as u32;
    let mut v41831: u32 = (v41828 as u64 & v41830 as u64) as u32;
    let mut v41832: u32 = ((v41831 as u64) << 1 as u64)
        as u32;
    let mut v41833: u32 = (v41832 as u64
        & 206 as u64 as u64) as u32;
    let mut v41834: u32 = (v41831 as u64).wrapping_sub(v41833 as u64)
        as u32;
    let mut v41835: u8 = v41834 as u8;
    let mut v41836: u8 = (v41835 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v41837: u8 = (v41836 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v41838: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v41839: u8 = v41838 as u8;
    let mut v41840: u8 = (v41839 as u64
        & 31 as u64 as u64) as u8;
    let mut v41841: u8 = (v41837 as u64 >> v41840 as i32)
        as u8;
    let mut v41842: u64 = v41816 << 3 as u64;
    let mut v41843: u64 = v41842.wrapping_add((*s).v84);
    let mut v41844: u64 = profile_read((*s).ctx, v41843, 8 as u64);
    let mut v41845: u8 = ((v41841 as u64) << 1 as u64)
        as u8;
    let mut v41846: u8 = v41827 as u8;
    let mut v41847: u8 = (v41846 as u64
        ^ 219 as u64 as u64) as u8;
    let mut v41848: u8 = (v41845 as u64
        & 20 as u64 as u64) as u8;
    let mut v41849: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v41850: u8 = v41849 as u8;
    let mut v41851: u8 = (v41850 as u64
        & 31 as u64 as u64) as u8;
    let mut v41852: u8 = ((v41847 as u64) << v41851 as i32)
        as u8;
    let mut v41853: u8 = ((v41852 as u64) << 1 as u64)
        as u8;
    let mut v41854: u8 = (v41853 as u64
        & 100 as u64 as u64) as u8;
    let mut v41855: u64 = v41844
        .wrapping_add(18446744072017982830 as u64 as u64);
    let mut v41856: u64 = profile_read((*s).ctx, v41855, 4 as u64);
    let mut v41857: u32 = v41856 as u32;
    let mut v41858: u32 = (v41857 as u64
        ^ 2885863429 as u64 as u64) as u32;
    let mut v41859: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v41860: u32 = v41859 as u32;
    let mut v41861: u32 = (v41858 as u64 & v41860 as u64) as u32;
    let mut v41862: u32 = ((v41861 as u64) << 1 as u64)
        as u32;
    let mut v41863: u32 = (v41862 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v41864: u32 = (v41861 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v41865: u32 = (v41864 as u64).wrapping_sub(v41863 as u64)
        as u32;
    let mut v41866: u8 = (v41841 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v41867: u8 = (v41866 as u64).wrapping_sub(v41848 as u64)
        as u8;
    let mut v41868: u8 = (v41852 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v41869: u8 = (v41868 as u64).wrapping_sub(v41854 as u64)
        as u8;
    let mut v41870: u32 = (v41865 as u64 >> 1 as u64)
        as u32;
    let mut v41871: u8 = (v41869 as u64 ^ v41867 as u64) as u8;
    let mut v41872: u8 = (v41871 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v41873: u8 = (v41872 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v41874: u32 = v41873 as u32;
    let mut v41875: u64 = v41873 as u64;
    let mut v41876: u32 = (v41874 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v41877: u32 = ((v41874 as u64) << 1 as u64)
        as u32;
    let mut v41878: u32 = (v41877 as u64
        & 500 as u64 as u64) as u32;
    let mut v41879: u32 = (v41876 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v41880: u32 = (v41879 as u64).wrapping_add(v41878 as u64)
        as u32;
    let mut v41881: u64 = v41880 as u64;
    let mut v41882: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41883: u32 = (v41870 as u64 ^ v41857 as u64) as u32;
    let mut v41884: u32 = (v41883 as u64
        ^ 2724497005 as u64 as u64) as u32;
    let mut v41885: u64 = v41875 << 2 as u64;
    let mut v41886: u64 = v41885.wrapping_add(v41882);
    profile_write((*s).ctx, v41886, 4 as u64, v41881);
    let mut v41888: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v41889: u32 = v41888 as u32;
    let mut v41890: u32 = (v41884 as u64 & v41889 as u64) as u32;
    let mut v41891: u32 = ((v41890 as u64) << 1 as u64)
        as u32;
    let mut v41892: u32 = (v41891 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v41893: u32 = (v41890 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v41894: u32 = (v41893 as u64).wrapping_sub(v41892 as u64)
        as u32;
    let mut v41895: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v41896: u32 = v41895 as u32;
    let mut v41897: u32 = (v41884 as u64 & v41896 as u64) as u32;
    let mut v41898: u32 = ((v41897 as u64) << 1 as u64)
        as u32;
    let mut v41899: u32 = (v41898 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v41900: u32 = (v41897 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v41901: u32 = (v41900 as u64).wrapping_sub(v41899 as u64)
        as u32;
    let mut v41902: u32 = (v41894 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v41903: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v41904: u32 = v41903 as u32;
    let mut v41905: u32 = (v41904 as u64
        & 31 as u64 as u64) as u32;
    let mut v41906: u32 = ((v41902 as u64) << v41905) as u32;
    let mut v41907: u32 = ((v41906 as u64) << 1 as u64)
        as u32;
    let mut v41908: u32 = (v41907 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v41909: u32 = (v41901 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v41910: u32 = (v41906 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v41911: u32 = (v41910 as u64).wrapping_sub(v41908 as u64)
        as u32;
    let mut v41912: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v41913: u32 = v41912 as u32;
    let mut v41914: u32 = (v41913 as u64
        & 31 as u64 as u64) as u32;
    let mut v41915: u32 = (v41909 as u64 >> v41914) as u32;
    let mut v41916: u32 = ((v41915 as u64) << 1 as u64)
        as u32;
    let mut v41917: u32 = (v41916 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v41918: u32 = (v41915 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v41919: u32 = (v41918 as u64).wrapping_sub(v41917 as u64)
        as u32;
    let mut v41920: u32 = (v41919 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v41921: u32 = (v41911 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v41922: u32 = (v41921 as u64 | v41920 as u64) as u32;
    let mut v41923: u32 = ((v41922 as u64) << 1 as u64)
        as u32;
    let mut v41924: u32 = (v41923 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v41925: u32 = (v41922 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v41926: u32 = (v41925 as u64).wrapping_sub(v41924 as u64)
        as u32;
    let mut v41927: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v41928: u64 = v41927 ^ (*s).v14059;
    let mut v41929: u32 = v41928 as u32;
    let mut v41930: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v41931: u64 = v41885.wrapping_add(v41930);
    let mut v41932: u64 = profile_read((*s).ctx, v41931, 1 as u64);
    let mut v41933: u32 = (v41926 as u64 ^ v41929 as u64) as u32;
    let mut v41934: u32 = (v41933 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v41935: u64 = v41934 as u64;
    let mut v41936: u64 = v41932 << 2 as u64;
    let mut v41937: u64 = v41936 & 1020 as u64 as u64;
    let mut v41938: u64 = v41937.wrapping_add(v41930);
    profile_write((*s).ctx, v41938, 4 as u64, v41935);
    let mut v41940: u64 = (*s)
        .v14058
        .wrapping_add(448 as u64 as u64);
    let mut v41941: u64 = profile_read((*s).ctx, v41940, 4 as u64);
    let mut v41942: u64 = v41941 ^ (*s).v14157;
    let mut v41943: u32 = v41942 as u32;
    let mut v41944: u32 = (v41943 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v41945: u64 = v41944 as u64;
    let mut v41946: u64 = v41806
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v41946);
    let mut v41948: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v41949: u32 = (v41812 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v41950: u64 = v41885.wrapping_add(v41948);
    profile_write((*s).ctx, v41950, 4 as u64, v41945);
    let mut v41952: u64 = v41949 as i32 as u64;
    let mut v41953: u64 = v41952 << 2 as u64;
    let mut v41954: u64 = v41953.wrapping_add((*s).v61);
    let mut v41955: u64 = profile_read((*s).ctx, v41954, 4 as u64);
    let mut v41956: u64 = v41955
        & 4294967295 as u64 as u64;
    let mut v41957: u8 = ((v41956 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v41957 != 0 {
        return 203 as u32
    } else {
        (*s).v68 = 202106 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_203(mut s: *mut forward_state) -> u32 {
    let mut v41959: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v41960: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v41961: u32 = v41960 as u32;
    let mut v41962: u32 = (v41961 as u64
        & 183 as u64 as u64) as u32;
    let mut v41963: u32 = ((v41961 as u64) << 1 as u64)
        as u32;
    let mut v41964: u32 = (v41963 as u64
        & 10 as u64 as u64) as u32;
    let mut v41965: u32 = v41959 as u32;
    let mut v41966: u32 = (v41965 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v41967: u32 = (v41962 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v41968: u32 = (v41967 as u64).wrapping_sub(v41964 as u64)
        as u32;
    let mut v41969: u64 = v41966 as i32 as u64;
    let mut v41970: u32 = (v41968 as u64 >> 1 as u64)
        as u32;
    let mut v41971: u32 = (v41970 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v41972: u32 = ((v41971 as u64) << 1 as u64)
        as u32;
    let mut v41973: u32 = (v41972 as u64
        & 96 as u64 as u64) as u32;
    let mut v41974: u32 = (v41971 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v41975: u32 = (v41974 as u64).wrapping_sub(v41973 as u64)
        as u32;
    let mut v41976: u32 = (v41975 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v41977: u32 = ((v41976 as u64) << 1 as u64)
        as u32;
    let mut v41978: u32 = (v41977 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v41979: u32 = (v41976 as u64).wrapping_sub(v41978 as u64)
        as u32;
    let mut v41980: u32 = (v41979 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v41981: u32 = (v41980 as u64
        ^ 428247258 as u64 as u64) as u32;
    let mut v41982: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v41983: u32 = v41982 as u32;
    let mut v41984: u32 = (v41981 as u64 & v41983 as u64) as u32;
    let mut v41985: u32 = ((v41984 as u64) << 1 as u64)
        as u32;
    let mut v41986: u32 = (v41985 as u64
        & 206 as u64 as u64) as u32;
    let mut v41987: u32 = (v41984 as u64).wrapping_sub(v41986 as u64)
        as u32;
    let mut v41988: u8 = v41987 as u8;
    let mut v41989: u8 = (v41988 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v41990: u8 = (v41989 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v41991: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v41992: u8 = v41991 as u8;
    let mut v41993: u8 = (v41992 as u64
        & 31 as u64 as u64) as u8;
    let mut v41994: u8 = (v41990 as u64 >> v41993 as i32)
        as u8;
    let mut v41995: u64 = v41969 << 3 as u64;
    let mut v41996: u64 = v41995.wrapping_add((*s).v84);
    let mut v41997: u64 = profile_read((*s).ctx, v41996, 8 as u64);
    let mut v41998: u8 = ((v41994 as u64) << 1 as u64)
        as u8;
    let mut v41999: u8 = v41980 as u8;
    let mut v42000: u8 = (v41999 as u64
        ^ 218 as u64 as u64) as u8;
    let mut v42001: u8 = (v41998 as u64
        & 20 as u64 as u64) as u8;
    let mut v42002: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v42003: u8 = v42002 as u8;
    let mut v42004: u8 = (v42003 as u64
        & 31 as u64 as u64) as u8;
    let mut v42005: u8 = ((v42000 as u64) << v42004 as i32)
        as u8;
    let mut v42006: u8 = ((v42005 as u64) << 1 as u64)
        as u8;
    let mut v42007: u8 = (v42006 as u64
        & 100 as u64 as u64) as u8;
    let mut v42008: u64 = v41997
        .wrapping_add(18446744072017982826 as u64 as u64);
    let mut v42009: u64 = profile_read((*s).ctx, v42008, 4 as u64);
    let mut v42010: u32 = v42009 as u32;
    let mut v42011: u32 = (v42010 as u64
        ^ 2885863428 as u64 as u64) as u32;
    let mut v42012: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v42013: u32 = v42012 as u32;
    let mut v42014: u32 = (v42011 as u64 & v42013 as u64) as u32;
    let mut v42015: u32 = ((v42014 as u64) << 1 as u64)
        as u32;
    let mut v42016: u32 = (v42015 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v42017: u32 = (v42014 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v42018: u32 = (v42017 as u64).wrapping_sub(v42016 as u64)
        as u32;
    let mut v42019: u8 = (v41994 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v42020: u8 = (v42019 as u64).wrapping_sub(v42001 as u64)
        as u8;
    let mut v42021: u8 = (v42005 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v42022: u8 = (v42021 as u64).wrapping_sub(v42007 as u64)
        as u8;
    let mut v42023: u32 = (v42018 as u64 >> 1 as u64)
        as u32;
    let mut v42024: u8 = (v42022 as u64 ^ v42020 as u64) as u8;
    let mut v42025: u8 = (v42024 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v42026: u8 = (v42025 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v42027: u32 = v42026 as u32;
    let mut v42028: u64 = v42026 as u64;
    let mut v42029: u32 = (v42027 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v42030: u32 = ((v42027 as u64) << 1 as u64)
        as u32;
    let mut v42031: u32 = (v42030 as u64
        & 500 as u64 as u64) as u32;
    let mut v42032: u32 = (v42029 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v42033: u32 = (v42032 as u64).wrapping_add(v42031 as u64)
        as u32;
    let mut v42034: u64 = v42033 as u64;
    let mut v42035: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42036: u32 = (v42023 as u64 ^ v42010 as u64) as u32;
    let mut v42037: u32 = (v42036 as u64
        ^ 2724497004 as u64 as u64) as u32;
    let mut v42038: u64 = v42028 << 2 as u64;
    let mut v42039: u64 = v42038.wrapping_add(v42035);
    profile_write((*s).ctx, v42039, 4 as u64, v42034);
    let mut v42041: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v42042: u32 = v42041 as u32;
    let mut v42043: u32 = (v42037 as u64 & v42042 as u64) as u32;
    let mut v42044: u32 = ((v42043 as u64) << 1 as u64)
        as u32;
    let mut v42045: u32 = (v42044 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v42046: u32 = (v42043 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v42047: u32 = (v42046 as u64).wrapping_sub(v42045 as u64)
        as u32;
    let mut v42048: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v42049: u32 = v42048 as u32;
    let mut v42050: u32 = (v42037 as u64 & v42049 as u64) as u32;
    let mut v42051: u32 = ((v42050 as u64) << 1 as u64)
        as u32;
    let mut v42052: u32 = (v42051 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v42053: u32 = (v42050 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v42054: u32 = (v42053 as u64).wrapping_sub(v42052 as u64)
        as u32;
    let mut v42055: u32 = (v42047 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v42056: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v42057: u32 = v42056 as u32;
    let mut v42058: u32 = (v42057 as u64
        & 31 as u64 as u64) as u32;
    let mut v42059: u32 = ((v42055 as u64) << v42058) as u32;
    let mut v42060: u32 = ((v42059 as u64) << 1 as u64)
        as u32;
    let mut v42061: u32 = (v42060 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v42062: u32 = (v42054 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v42063: u32 = (v42059 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v42064: u32 = (v42063 as u64).wrapping_sub(v42061 as u64)
        as u32;
    let mut v42065: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v42066: u32 = v42065 as u32;
    let mut v42067: u32 = (v42066 as u64
        & 31 as u64 as u64) as u32;
    let mut v42068: u32 = (v42062 as u64 >> v42067) as u32;
    let mut v42069: u32 = ((v42068 as u64) << 1 as u64)
        as u32;
    let mut v42070: u32 = (v42069 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v42071: u32 = (v42068 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v42072: u32 = (v42071 as u64).wrapping_sub(v42070 as u64)
        as u32;
    let mut v42073: u32 = (v42072 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v42074: u32 = (v42064 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v42075: u32 = (v42074 as u64 | v42073 as u64) as u32;
    let mut v42076: u32 = ((v42075 as u64) << 1 as u64)
        as u32;
    let mut v42077: u32 = (v42076 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v42078: u32 = (v42075 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v42079: u32 = (v42078 as u64).wrapping_sub(v42077 as u64)
        as u32;
    let mut v42080: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v42081: u64 = v42080 ^ (*s).v14059;
    let mut v42082: u32 = v42081 as u32;
    let mut v42083: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42084: u64 = v42038.wrapping_add(v42083);
    let mut v42085: u64 = profile_read((*s).ctx, v42084, 1 as u64);
    let mut v42086: u32 = (v42079 as u64 ^ v42082 as u64) as u32;
    let mut v42087: u32 = (v42086 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v42088: u64 = v42087 as u64;
    let mut v42089: u64 = v42085 << 2 as u64;
    let mut v42090: u64 = v42089 & 1020 as u64 as u64;
    let mut v42091: u64 = v42090.wrapping_add(v42083);
    profile_write((*s).ctx, v42091, 4 as u64, v42088);
    let mut v42093: u64 = (*s)
        .v14058
        .wrapping_add(452 as u64 as u64);
    let mut v42094: u64 = profile_read((*s).ctx, v42093, 4 as u64);
    let mut v42095: u64 = v42094 ^ (*s).v14157;
    let mut v42096: u32 = v42095 as u32;
    let mut v42097: u32 = (v42096 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v42098: u64 = v42097 as u64;
    let mut v42099: u64 = v41959
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v42099);
    let mut v42101: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v42102: u32 = (v41965 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v42103: u64 = v42038.wrapping_add(v42101);
    profile_write((*s).ctx, v42103, 4 as u64, v42098);
    let mut v42105: u64 = v42102 as i32 as u64;
    let mut v42106: u64 = v42105 << 2 as u64;
    let mut v42107: u64 = v42106.wrapping_add((*s).v61);
    let mut v42108: u64 = profile_read((*s).ctx, v42107, 4 as u64);
    let mut v42109: u64 = v42108
        & 4294967295 as u64 as u64;
    let mut v42110: u8 = ((v42109 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v42110 != 0 {
        return 204 as u32
    } else {
        (*s).v68 = 202258 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_204(mut s: *mut forward_state) -> u32 {
    let mut v42112: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v42113: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v42114: u32 = v42113 as u32;
    let mut v42115: u32 = (v42114 as u64
        & 184 as u64 as u64) as u32;
    let mut v42116: u32 = ((v42114 as u64) << 1 as u64)
        as u32;
    let mut v42117: u32 = (v42116 as u64
        & 16 as u64 as u64) as u32;
    let mut v42118: u32 = v42112 as u32;
    let mut v42119: u32 = (v42118 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v42120: u32 = (v42115 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v42121: u32 = (v42120 as u64).wrapping_sub(v42117 as u64)
        as u32;
    let mut v42122: u64 = v42119 as i32 as u64;
    let mut v42123: u32 = (v42121 as u64 >> 1 as u64)
        as u32;
    let mut v42124: u32 = (v42123 as u64
        & 126 as u64 as u64) as u32;
    let mut v42125: u32 = (v42124 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v42126: u32 = ((v42125 as u64) << 1 as u64)
        as u32;
    let mut v42127: u32 = (v42126 as u64
        & 96 as u64 as u64) as u32;
    let mut v42128: u32 = (v42125 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v42129: u32 = (v42128 as u64).wrapping_sub(v42127 as u64)
        as u32;
    let mut v42130: u32 = (v42129 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v42131: u32 = ((v42130 as u64) << 1 as u64)
        as u32;
    let mut v42132: u32 = (v42131 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v42133: u32 = (v42130 as u64).wrapping_sub(v42132 as u64)
        as u32;
    let mut v42134: u32 = (v42133 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v42135: u32 = (v42134 as u64
        ^ 428247253 as u64 as u64) as u32;
    let mut v42136: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v42137: u32 = v42136 as u32;
    let mut v42138: u32 = (v42135 as u64 & v42137 as u64) as u32;
    let mut v42139: u32 = ((v42138 as u64) << 1 as u64)
        as u32;
    let mut v42140: u32 = (v42139 as u64
        & 206 as u64 as u64) as u32;
    let mut v42141: u32 = (v42138 as u64).wrapping_sub(v42140 as u64)
        as u32;
    let mut v42142: u8 = v42141 as u8;
    let mut v42143: u8 = (v42142 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v42144: u8 = (v42143 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v42145: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v42146: u8 = v42145 as u8;
    let mut v42147: u8 = (v42146 as u64
        & 31 as u64 as u64) as u8;
    let mut v42148: u8 = (v42144 as u64 >> v42147 as i32)
        as u8;
    let mut v42149: u64 = v42122 << 3 as u64;
    let mut v42150: u64 = v42149.wrapping_add((*s).v84);
    let mut v42151: u64 = profile_read((*s).ctx, v42150, 8 as u64);
    let mut v42152: u8 = ((v42148 as u64) << 1 as u64)
        as u8;
    let mut v42153: u8 = v42134 as u8;
    let mut v42154: u8 = (v42153 as u64
        ^ 213 as u64 as u64) as u8;
    let mut v42155: u8 = (v42152 as u64
        & 20 as u64 as u64) as u8;
    let mut v42156: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v42157: u8 = v42156 as u8;
    let mut v42158: u8 = (v42157 as u64
        & 31 as u64 as u64) as u8;
    let mut v42159: u8 = ((v42154 as u64) << v42158 as i32)
        as u8;
    let mut v42160: u8 = ((v42159 as u64) << 1 as u64)
        as u8;
    let mut v42161: u8 = (v42160 as u64
        & 100 as u64 as u64) as u8;
    let mut v42162: u64 = v42151
        .wrapping_add(18446744072017982822 as u64 as u64);
    let mut v42163: u64 = profile_read((*s).ctx, v42162, 4 as u64);
    let mut v42164: u32 = v42163 as u32;
    let mut v42165: u32 = (v42164 as u64
        ^ 2885863435 as u64 as u64) as u32;
    let mut v42166: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v42167: u32 = v42166 as u32;
    let mut v42168: u32 = (v42165 as u64 & v42167 as u64) as u32;
    let mut v42169: u32 = ((v42168 as u64) << 1 as u64)
        as u32;
    let mut v42170: u32 = (v42169 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v42171: u32 = (v42168 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v42172: u32 = (v42171 as u64).wrapping_sub(v42170 as u64)
        as u32;
    let mut v42173: u8 = (v42148 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v42174: u8 = (v42173 as u64).wrapping_sub(v42155 as u64)
        as u8;
    let mut v42175: u8 = (v42159 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v42176: u8 = (v42175 as u64).wrapping_sub(v42161 as u64)
        as u8;
    let mut v42177: u32 = (v42172 as u64 >> 1 as u64)
        as u32;
    let mut v42178: u8 = (v42176 as u64 ^ v42174 as u64) as u8;
    let mut v42179: u8 = (v42178 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v42180: u8 = (v42179 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v42181: u32 = v42180 as u32;
    let mut v42182: u64 = v42180 as u64;
    let mut v42183: u32 = (v42181 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v42184: u32 = ((v42181 as u64) << 1 as u64)
        as u32;
    let mut v42185: u32 = (v42184 as u64
        & 500 as u64 as u64) as u32;
    let mut v42186: u32 = (v42183 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v42187: u32 = (v42186 as u64).wrapping_add(v42185 as u64)
        as u32;
    let mut v42188: u64 = v42187 as u64;
    let mut v42189: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42190: u32 = (v42177 as u64 ^ v42164 as u64) as u32;
    let mut v42191: u32 = (v42190 as u64
        ^ 2724496995 as u64 as u64) as u32;
    let mut v42192: u64 = v42182 << 2 as u64;
    let mut v42193: u64 = v42192.wrapping_add(v42189);
    profile_write((*s).ctx, v42193, 4 as u64, v42188);
    let mut v42195: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v42196: u32 = v42195 as u32;
    let mut v42197: u32 = (v42191 as u64 & v42196 as u64) as u32;
    let mut v42198: u32 = ((v42197 as u64) << 1 as u64)
        as u32;
    let mut v42199: u32 = (v42198 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v42200: u32 = (v42197 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v42201: u32 = (v42200 as u64).wrapping_sub(v42199 as u64)
        as u32;
    let mut v42202: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v42203: u32 = v42202 as u32;
    let mut v42204: u32 = (v42191 as u64 & v42203 as u64) as u32;
    let mut v42205: u32 = ((v42204 as u64) << 1 as u64)
        as u32;
    let mut v42206: u32 = (v42205 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v42207: u32 = (v42204 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v42208: u32 = (v42207 as u64).wrapping_sub(v42206 as u64)
        as u32;
    let mut v42209: u32 = (v42201 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v42210: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v42211: u32 = v42210 as u32;
    let mut v42212: u32 = (v42211 as u64
        & 31 as u64 as u64) as u32;
    let mut v42213: u32 = ((v42209 as u64) << v42212) as u32;
    let mut v42214: u32 = ((v42213 as u64) << 1 as u64)
        as u32;
    let mut v42215: u32 = (v42214 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v42216: u32 = (v42208 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v42217: u32 = (v42213 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v42218: u32 = (v42217 as u64).wrapping_sub(v42215 as u64)
        as u32;
    let mut v42219: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v42220: u32 = v42219 as u32;
    let mut v42221: u32 = (v42220 as u64
        & 31 as u64 as u64) as u32;
    let mut v42222: u32 = (v42216 as u64 >> v42221) as u32;
    let mut v42223: u32 = ((v42222 as u64) << 1 as u64)
        as u32;
    let mut v42224: u32 = (v42223 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v42225: u32 = (v42222 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v42226: u32 = (v42225 as u64).wrapping_sub(v42224 as u64)
        as u32;
    let mut v42227: u32 = (v42226 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v42228: u32 = (v42218 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v42229: u32 = (v42228 as u64 | v42227 as u64) as u32;
    let mut v42230: u32 = ((v42229 as u64) << 1 as u64)
        as u32;
    let mut v42231: u32 = (v42230 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v42232: u32 = (v42229 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v42233: u32 = (v42232 as u64).wrapping_sub(v42231 as u64)
        as u32;
    let mut v42234: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v42235: u64 = v42234 ^ (*s).v14059;
    let mut v42236: u32 = v42235 as u32;
    let mut v42237: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42238: u64 = v42192.wrapping_add(v42237);
    let mut v42239: u64 = profile_read((*s).ctx, v42238, 1 as u64);
    let mut v42240: u32 = (v42233 as u64 ^ v42236 as u64) as u32;
    let mut v42241: u32 = (v42240 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v42242: u64 = v42241 as u64;
    let mut v42243: u64 = v42239 << 2 as u64;
    let mut v42244: u64 = v42243 & 1020 as u64 as u64;
    let mut v42245: u64 = v42244.wrapping_add(v42237);
    profile_write((*s).ctx, v42245, 4 as u64, v42242);
    let mut v42247: u64 = (*s)
        .v14058
        .wrapping_add(504 as u64 as u64);
    let mut v42248: u64 = profile_read((*s).ctx, v42247, 4 as u64);
    let mut v42249: u64 = v42248 ^ (*s).v14157;
    let mut v42250: u32 = v42249 as u32;
    let mut v42251: u32 = (v42250 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v42252: u64 = v42251 as u64;
    let mut v42253: u64 = v42112
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v42253);
    let mut v42255: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v42256: u32 = (v42118 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v42257: u64 = v42192.wrapping_add(v42255);
    profile_write((*s).ctx, v42257, 4 as u64, v42252);
    let mut v42259: u64 = v42256 as i32 as u64;
    let mut v42260: u64 = v42259 << 2 as u64;
    let mut v42261: u64 = v42260.wrapping_add((*s).v61);
    let mut v42262: u64 = profile_read((*s).ctx, v42261, 4 as u64);
    let mut v42263: u64 = v42262
        & 4294967295 as u64 as u64;
    let mut v42264: u8 = ((v42263 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v42264 != 0 {
        return 205 as u32
    } else {
        (*s).v68 = 202410 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_205(mut s: *mut forward_state) -> u32 {
    let mut v42266: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v42267: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v42268: u32 = v42267 as u32;
    let mut v42269: u32 = (v42268 as u64
        & 185 as u64 as u64) as u32;
    let mut v42270: u32 = ((v42268 as u64) << 1 as u64)
        as u32;
    let mut v42271: u32 = (v42270 as u64
        & 18 as u64 as u64) as u32;
    let mut v42272: u32 = v42266 as u32;
    let mut v42273: u32 = (v42272 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v42274: u32 = (v42269 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v42275: u32 = (v42274 as u64).wrapping_sub(v42271 as u64)
        as u32;
    let mut v42276: u64 = v42273 as i32 as u64;
    let mut v42277: u32 = (v42275 as u64 >> 1 as u64)
        as u32;
    let mut v42278: u32 = (v42277 as u64
        & 127 as u64 as u64) as u32;
    let mut v42279: u32 = (v42278 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v42280: u32 = ((v42279 as u64) << 1 as u64)
        as u32;
    let mut v42281: u32 = (v42280 as u64
        & 96 as u64 as u64) as u32;
    let mut v42282: u32 = (v42279 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v42283: u32 = (v42282 as u64).wrapping_sub(v42281 as u64)
        as u32;
    let mut v42284: u32 = (v42283 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v42285: u32 = ((v42284 as u64) << 1 as u64)
        as u32;
    let mut v42286: u32 = (v42285 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v42287: u32 = (v42284 as u64).wrapping_sub(v42286 as u64)
        as u32;
    let mut v42288: u32 = (v42287 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v42289: u32 = (v42288 as u64
        ^ 428247252 as u64 as u64) as u32;
    let mut v42290: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v42291: u32 = v42290 as u32;
    let mut v42292: u32 = (v42289 as u64 & v42291 as u64) as u32;
    let mut v42293: u32 = ((v42292 as u64) << 1 as u64)
        as u32;
    let mut v42294: u32 = (v42293 as u64
        & 206 as u64 as u64) as u32;
    let mut v42295: u32 = (v42292 as u64).wrapping_sub(v42294 as u64)
        as u32;
    let mut v42296: u8 = v42295 as u8;
    let mut v42297: u8 = (v42296 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v42298: u8 = (v42297 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v42299: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v42300: u8 = v42299 as u8;
    let mut v42301: u8 = (v42300 as u64
        & 31 as u64 as u64) as u8;
    let mut v42302: u8 = (v42298 as u64 >> v42301 as i32)
        as u8;
    let mut v42303: u64 = v42276 << 3 as u64;
    let mut v42304: u64 = v42303.wrapping_add((*s).v84);
    let mut v42305: u64 = profile_read((*s).ctx, v42304, 8 as u64);
    let mut v42306: u8 = ((v42302 as u64) << 1 as u64)
        as u8;
    let mut v42307: u8 = v42288 as u8;
    let mut v42308: u8 = (v42307 as u64
        ^ 212 as u64 as u64) as u8;
    let mut v42309: u8 = (v42306 as u64
        & 20 as u64 as u64) as u8;
    let mut v42310: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v42311: u8 = v42310 as u8;
    let mut v42312: u8 = (v42311 as u64
        & 31 as u64 as u64) as u8;
    let mut v42313: u8 = ((v42308 as u64) << v42312 as i32)
        as u8;
    let mut v42314: u8 = ((v42313 as u64) << 1 as u64)
        as u8;
    let mut v42315: u8 = (v42314 as u64
        & 100 as u64 as u64) as u8;
    let mut v42316: u64 = v42305
        .wrapping_add(18446744072017982818 as u64 as u64);
    let mut v42317: u64 = profile_read((*s).ctx, v42316, 4 as u64);
    let mut v42318: u32 = v42317 as u32;
    let mut v42319: u32 = (v42318 as u64
        ^ 2885863434 as u64 as u64) as u32;
    let mut v42320: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v42321: u32 = v42320 as u32;
    let mut v42322: u32 = (v42319 as u64 & v42321 as u64) as u32;
    let mut v42323: u32 = ((v42322 as u64) << 1 as u64)
        as u32;
    let mut v42324: u32 = (v42323 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v42325: u32 = (v42322 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v42326: u32 = (v42325 as u64).wrapping_sub(v42324 as u64)
        as u32;
    let mut v42327: u8 = (v42302 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v42328: u8 = (v42327 as u64).wrapping_sub(v42309 as u64)
        as u8;
    let mut v42329: u8 = (v42313 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v42330: u8 = (v42329 as u64).wrapping_sub(v42315 as u64)
        as u8;
    let mut v42331: u32 = (v42326 as u64 >> 1 as u64)
        as u32;
    let mut v42332: u8 = (v42330 as u64 ^ v42328 as u64) as u8;
    let mut v42333: u8 = (v42332 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v42334: u8 = (v42333 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v42335: u32 = v42334 as u32;
    let mut v42336: u64 = v42334 as u64;
    let mut v42337: u32 = (v42335 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v42338: u32 = ((v42335 as u64) << 1 as u64)
        as u32;
    let mut v42339: u32 = (v42338 as u64
        & 500 as u64 as u64) as u32;
    let mut v42340: u32 = (v42337 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v42341: u32 = (v42340 as u64).wrapping_add(v42339 as u64)
        as u32;
    let mut v42342: u64 = v42341 as u64;
    let mut v42343: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42344: u32 = (v42331 as u64 ^ v42318 as u64) as u32;
    let mut v42345: u32 = (v42344 as u64
        ^ 2724496994 as u64 as u64) as u32;
    let mut v42346: u64 = v42336 << 2 as u64;
    let mut v42347: u64 = v42346.wrapping_add(v42343);
    profile_write((*s).ctx, v42347, 4 as u64, v42342);
    let mut v42349: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v42350: u32 = v42349 as u32;
    let mut v42351: u32 = (v42345 as u64 & v42350 as u64) as u32;
    let mut v42352: u32 = ((v42351 as u64) << 1 as u64)
        as u32;
    let mut v42353: u32 = (v42352 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v42354: u32 = (v42351 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v42355: u32 = (v42354 as u64).wrapping_sub(v42353 as u64)
        as u32;
    let mut v42356: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v42357: u32 = v42356 as u32;
    let mut v42358: u32 = (v42345 as u64 & v42357 as u64) as u32;
    let mut v42359: u32 = ((v42358 as u64) << 1 as u64)
        as u32;
    let mut v42360: u32 = (v42359 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v42361: u32 = (v42358 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v42362: u32 = (v42361 as u64).wrapping_sub(v42360 as u64)
        as u32;
    let mut v42363: u32 = (v42355 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v42364: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v42365: u32 = v42364 as u32;
    let mut v42366: u32 = (v42365 as u64
        & 31 as u64 as u64) as u32;
    let mut v42367: u32 = ((v42363 as u64) << v42366) as u32;
    let mut v42368: u32 = ((v42367 as u64) << 1 as u64)
        as u32;
    let mut v42369: u32 = (v42368 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v42370: u32 = (v42362 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v42371: u32 = (v42367 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v42372: u32 = (v42371 as u64).wrapping_sub(v42369 as u64)
        as u32;
    let mut v42373: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v42374: u32 = v42373 as u32;
    let mut v42375: u32 = (v42374 as u64
        & 31 as u64 as u64) as u32;
    let mut v42376: u32 = (v42370 as u64 >> v42375) as u32;
    let mut v42377: u32 = ((v42376 as u64) << 1 as u64)
        as u32;
    let mut v42378: u32 = (v42377 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v42379: u32 = (v42376 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v42380: u32 = (v42379 as u64).wrapping_sub(v42378 as u64)
        as u32;
    let mut v42381: u32 = (v42380 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v42382: u32 = (v42372 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v42383: u32 = (v42382 as u64 | v42381 as u64) as u32;
    let mut v42384: u32 = ((v42383 as u64) << 1 as u64)
        as u32;
    let mut v42385: u32 = (v42384 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v42386: u32 = (v42383 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v42387: u32 = (v42386 as u64).wrapping_sub(v42385 as u64)
        as u32;
    let mut v42388: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v42389: u64 = v42388 ^ (*s).v14059;
    let mut v42390: u32 = v42389 as u32;
    let mut v42391: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42392: u64 = v42346.wrapping_add(v42391);
    let mut v42393: u64 = profile_read((*s).ctx, v42392, 1 as u64);
    let mut v42394: u32 = (v42387 as u64 ^ v42390 as u64) as u32;
    let mut v42395: u32 = (v42394 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v42396: u64 = v42395 as u64;
    let mut v42397: u64 = v42393 << 2 as u64;
    let mut v42398: u64 = v42397 & 1020 as u64 as u64;
    let mut v42399: u64 = v42398.wrapping_add(v42391);
    profile_write((*s).ctx, v42399, 4 as u64, v42396);
    let mut v42401: u64 = (*s)
        .v14058
        .wrapping_add(508 as u64 as u64);
    let mut v42402: u64 = profile_read((*s).ctx, v42401, 4 as u64);
    let mut v42403: u64 = v42402 ^ (*s).v14157;
    let mut v42404: u32 = v42403 as u32;
    let mut v42405: u32 = (v42404 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v42406: u64 = v42405 as u64;
    let mut v42407: u64 = v42266
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v42407);
    let mut v42409: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v42410: u32 = (v42272 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v42411: u64 = v42346.wrapping_add(v42409);
    profile_write((*s).ctx, v42411, 4 as u64, v42406);
    let mut v42413: u64 = v42410 as i32 as u64;
    let mut v42414: u64 = v42413 << 2 as u64;
    let mut v42415: u64 = v42414.wrapping_add((*s).v61);
    let mut v42416: u64 = profile_read((*s).ctx, v42415, 4 as u64);
    let mut v42417: u64 = v42416
        & 4294967295 as u64 as u64;
    let mut v42418: u8 = ((v42417 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v42418 != 0 {
        return 206 as u32
    } else {
        (*s).v68 = 202562 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_206(mut s: *mut forward_state) -> u32 {
    let mut v42420: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v42421: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v42422: u32 = v42421 as u32;
    let mut v42423: u32 = (v42422 as u64
        & 186 as u64 as u64) as u32;
    let mut v42424: u32 = ((v42422 as u64) << 1 as u64)
        as u32;
    let mut v42425: u32 = (v42424 as u64
        & 16 as u64 as u64) as u32;
    let mut v42426: u32 = v42420 as u32;
    let mut v42427: u32 = (v42426 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v42428: u32 = (v42423 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v42429: u32 = (v42428 as u64).wrapping_sub(v42425 as u64)
        as u32;
    let mut v42430: u64 = v42427 as i32 as u64;
    let mut v42431: u32 = (v42429 as u64 >> 1 as u64)
        as u32;
    let mut v42432: u32 = (v42431 as u64
        & 127 as u64 as u64) as u32;
    let mut v42433: u32 = (v42432 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v42434: u32 = ((v42433 as u64) << 1 as u64)
        as u32;
    let mut v42435: u32 = (v42434 as u64
        & 96 as u64 as u64) as u32;
    let mut v42436: u32 = (v42433 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v42437: u32 = (v42436 as u64).wrapping_sub(v42435 as u64)
        as u32;
    let mut v42438: u32 = (v42437 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v42439: u32 = ((v42438 as u64) << 1 as u64)
        as u32;
    let mut v42440: u32 = (v42439 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v42441: u32 = (v42438 as u64).wrapping_sub(v42440 as u64)
        as u32;
    let mut v42442: u32 = (v42441 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v42443: u32 = (v42442 as u64
        ^ 428247255 as u64 as u64) as u32;
    let mut v42444: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v42445: u32 = v42444 as u32;
    let mut v42446: u32 = (v42443 as u64 & v42445 as u64) as u32;
    let mut v42447: u32 = ((v42446 as u64) << 1 as u64)
        as u32;
    let mut v42448: u32 = (v42447 as u64
        & 206 as u64 as u64) as u32;
    let mut v42449: u32 = (v42446 as u64).wrapping_sub(v42448 as u64)
        as u32;
    let mut v42450: u8 = v42449 as u8;
    let mut v42451: u8 = (v42450 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v42452: u8 = (v42451 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v42453: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v42454: u8 = v42453 as u8;
    let mut v42455: u8 = (v42454 as u64
        & 31 as u64 as u64) as u8;
    let mut v42456: u8 = (v42452 as u64 >> v42455 as i32)
        as u8;
    let mut v42457: u64 = v42430 << 3 as u64;
    let mut v42458: u64 = v42457.wrapping_add((*s).v84);
    let mut v42459: u64 = profile_read((*s).ctx, v42458, 8 as u64);
    let mut v42460: u8 = ((v42456 as u64) << 1 as u64)
        as u8;
    let mut v42461: u8 = v42442 as u8;
    let mut v42462: u8 = (v42461 as u64
        ^ 215 as u64 as u64) as u8;
    let mut v42463: u8 = (v42460 as u64
        & 20 as u64 as u64) as u8;
    let mut v42464: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v42465: u8 = v42464 as u8;
    let mut v42466: u8 = (v42465 as u64
        & 31 as u64 as u64) as u8;
    let mut v42467: u8 = ((v42462 as u64) << v42466 as i32)
        as u8;
    let mut v42468: u8 = ((v42467 as u64) << 1 as u64)
        as u8;
    let mut v42469: u8 = (v42468 as u64
        & 100 as u64 as u64) as u8;
    let mut v42470: u64 = v42459
        .wrapping_add(18446744072017982814 as u64 as u64);
    let mut v42471: u64 = profile_read((*s).ctx, v42470, 4 as u64);
    let mut v42472: u32 = v42471 as u32;
    let mut v42473: u32 = (v42472 as u64
        ^ 2885863433 as u64 as u64) as u32;
    let mut v42474: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v42475: u32 = v42474 as u32;
    let mut v42476: u32 = (v42473 as u64 & v42475 as u64) as u32;
    let mut v42477: u32 = ((v42476 as u64) << 1 as u64)
        as u32;
    let mut v42478: u32 = (v42477 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v42479: u32 = (v42476 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v42480: u32 = (v42479 as u64).wrapping_sub(v42478 as u64)
        as u32;
    let mut v42481: u8 = (v42456 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v42482: u8 = (v42481 as u64).wrapping_sub(v42463 as u64)
        as u8;
    let mut v42483: u8 = (v42467 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v42484: u8 = (v42483 as u64).wrapping_sub(v42469 as u64)
        as u8;
    let mut v42485: u32 = (v42480 as u64 >> 1 as u64)
        as u32;
    let mut v42486: u8 = (v42484 as u64 ^ v42482 as u64) as u8;
    let mut v42487: u8 = (v42486 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v42488: u8 = (v42487 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v42489: u32 = v42488 as u32;
    let mut v42490: u64 = v42488 as u64;
    let mut v42491: u32 = (v42489 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v42492: u32 = ((v42489 as u64) << 1 as u64)
        as u32;
    let mut v42493: u32 = (v42492 as u64
        & 500 as u64 as u64) as u32;
    let mut v42494: u32 = (v42491 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v42495: u32 = (v42494 as u64).wrapping_add(v42493 as u64)
        as u32;
    let mut v42496: u64 = v42495 as u64;
    let mut v42497: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42498: u32 = (v42485 as u64 ^ v42472 as u64) as u32;
    let mut v42499: u32 = (v42498 as u64
        ^ 2724496993 as u64 as u64) as u32;
    let mut v42500: u64 = v42490 << 2 as u64;
    let mut v42501: u64 = v42500.wrapping_add(v42497);
    profile_write((*s).ctx, v42501, 4 as u64, v42496);
    let mut v42503: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v42504: u32 = v42503 as u32;
    let mut v42505: u32 = (v42499 as u64 & v42504 as u64) as u32;
    let mut v42506: u32 = ((v42505 as u64) << 1 as u64)
        as u32;
    let mut v42507: u32 = (v42506 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v42508: u32 = (v42505 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v42509: u32 = (v42508 as u64).wrapping_sub(v42507 as u64)
        as u32;
    let mut v42510: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v42511: u32 = v42510 as u32;
    let mut v42512: u32 = (v42499 as u64 & v42511 as u64) as u32;
    let mut v42513: u32 = ((v42512 as u64) << 1 as u64)
        as u32;
    let mut v42514: u32 = (v42513 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v42515: u32 = (v42512 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v42516: u32 = (v42515 as u64).wrapping_sub(v42514 as u64)
        as u32;
    let mut v42517: u32 = (v42509 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v42518: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v42519: u32 = v42518 as u32;
    let mut v42520: u32 = (v42519 as u64
        & 31 as u64 as u64) as u32;
    let mut v42521: u32 = ((v42517 as u64) << v42520) as u32;
    let mut v42522: u32 = ((v42521 as u64) << 1 as u64)
        as u32;
    let mut v42523: u32 = (v42522 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v42524: u32 = (v42516 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v42525: u32 = (v42521 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v42526: u32 = (v42525 as u64).wrapping_sub(v42523 as u64)
        as u32;
    let mut v42527: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v42528: u32 = v42527 as u32;
    let mut v42529: u32 = (v42528 as u64
        & 31 as u64 as u64) as u32;
    let mut v42530: u32 = (v42524 as u64 >> v42529) as u32;
    let mut v42531: u32 = ((v42530 as u64) << 1 as u64)
        as u32;
    let mut v42532: u32 = (v42531 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v42533: u32 = (v42530 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v42534: u32 = (v42533 as u64).wrapping_sub(v42532 as u64)
        as u32;
    let mut v42535: u32 = (v42534 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v42536: u32 = (v42526 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v42537: u32 = (v42536 as u64 | v42535 as u64) as u32;
    let mut v42538: u32 = ((v42537 as u64) << 1 as u64)
        as u32;
    let mut v42539: u32 = (v42538 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v42540: u32 = (v42537 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v42541: u32 = (v42540 as u64).wrapping_sub(v42539 as u64)
        as u32;
    let mut v42542: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v42543: u64 = v42542 ^ (*s).v14059;
    let mut v42544: u32 = v42543 as u32;
    let mut v42545: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42546: u64 = v42500.wrapping_add(v42545);
    let mut v42547: u64 = profile_read((*s).ctx, v42546, 1 as u64);
    let mut v42548: u32 = (v42541 as u64 ^ v42544 as u64) as u32;
    let mut v42549: u32 = (v42548 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v42550: u64 = v42549 as u64;
    let mut v42551: u64 = v42547 << 2 as u64;
    let mut v42552: u64 = v42551 & 1020 as u64 as u64;
    let mut v42553: u64 = v42552.wrapping_add(v42545);
    profile_write((*s).ctx, v42553, 4 as u64, v42550);
    let mut v42555: u64 = (*s)
        .v14058
        .wrapping_add(496 as u64 as u64);
    let mut v42556: u64 = profile_read((*s).ctx, v42555, 4 as u64);
    let mut v42557: u64 = v42556 ^ (*s).v14157;
    let mut v42558: u32 = v42557 as u32;
    let mut v42559: u32 = (v42558 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v42560: u64 = v42559 as u64;
    let mut v42561: u64 = v42420
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v42561);
    let mut v42563: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v42564: u32 = (v42426 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v42565: u64 = v42500.wrapping_add(v42563);
    profile_write((*s).ctx, v42565, 4 as u64, v42560);
    let mut v42567: u64 = v42564 as i32 as u64;
    let mut v42568: u64 = v42567 << 2 as u64;
    let mut v42569: u64 = v42568.wrapping_add((*s).v61);
    let mut v42570: u64 = profile_read((*s).ctx, v42569, 4 as u64);
    let mut v42571: u64 = v42570
        & 4294967295 as u64 as u64;
    let mut v42572: u8 = ((v42571 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v42572 != 0 {
        return 207 as u32
    } else {
        (*s).v68 = 202714 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_207(mut s: *mut forward_state) -> u32 {
    let mut v42574: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v42575: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v42576: u32 = v42575 as u32;
    let mut v42577: u32 = (v42576 as u64
        & 187 as u64 as u64) as u32;
    let mut v42578: u32 = ((v42576 as u64) << 1 as u64)
        as u32;
    let mut v42579: u32 = (v42578 as u64
        & 18 as u64 as u64) as u32;
    let mut v42580: u32 = v42574 as u32;
    let mut v42581: u32 = (v42580 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v42582: u32 = (v42577 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v42583: u32 = (v42582 as u64).wrapping_sub(v42579 as u64)
        as u32;
    let mut v42584: u64 = v42581 as i32 as u64;
    let mut v42585: u32 = (v42583 as u64 >> 1 as u64)
        as u32;
    let mut v42586: u32 = (v42585 as u64
        & 127 as u64 as u64) as u32;
    let mut v42587: u32 = (v42586 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v42588: u32 = ((v42587 as u64) << 1 as u64)
        as u32;
    let mut v42589: u32 = (v42588 as u64
        & 96 as u64 as u64) as u32;
    let mut v42590: u32 = (v42587 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v42591: u32 = (v42590 as u64).wrapping_sub(v42589 as u64)
        as u32;
    let mut v42592: u32 = (v42591 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v42593: u32 = ((v42592 as u64) << 1 as u64)
        as u32;
    let mut v42594: u32 = (v42593 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v42595: u32 = (v42592 as u64).wrapping_sub(v42594 as u64)
        as u32;
    let mut v42596: u32 = (v42595 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v42597: u32 = (v42596 as u64
        ^ 428247254 as u64 as u64) as u32;
    let mut v42598: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v42599: u32 = v42598 as u32;
    let mut v42600: u32 = (v42597 as u64 & v42599 as u64) as u32;
    let mut v42601: u32 = ((v42600 as u64) << 1 as u64)
        as u32;
    let mut v42602: u32 = (v42601 as u64
        & 206 as u64 as u64) as u32;
    let mut v42603: u32 = (v42600 as u64).wrapping_sub(v42602 as u64)
        as u32;
    let mut v42604: u8 = v42603 as u8;
    let mut v42605: u8 = (v42604 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v42606: u8 = (v42605 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v42607: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v42608: u8 = v42607 as u8;
    let mut v42609: u8 = (v42608 as u64
        & 31 as u64 as u64) as u8;
    let mut v42610: u8 = (v42606 as u64 >> v42609 as i32)
        as u8;
    let mut v42611: u64 = v42584 << 3 as u64;
    let mut v42612: u64 = v42611.wrapping_add((*s).v84);
    let mut v42613: u64 = profile_read((*s).ctx, v42612, 8 as u64);
    let mut v42614: u8 = ((v42610 as u64) << 1 as u64)
        as u8;
    let mut v42615: u8 = v42596 as u8;
    let mut v42616: u8 = (v42615 as u64
        ^ 214 as u64 as u64) as u8;
    let mut v42617: u8 = (v42614 as u64
        & 20 as u64 as u64) as u8;
    let mut v42618: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v42619: u8 = v42618 as u8;
    let mut v42620: u8 = (v42619 as u64
        & 31 as u64 as u64) as u8;
    let mut v42621: u8 = ((v42616 as u64) << v42620 as i32)
        as u8;
    let mut v42622: u8 = ((v42621 as u64) << 1 as u64)
        as u8;
    let mut v42623: u8 = (v42622 as u64
        & 100 as u64 as u64) as u8;
    let mut v42624: u64 = v42613
        .wrapping_add(18446744072017982810 as u64 as u64);
    let mut v42625: u64 = profile_read((*s).ctx, v42624, 4 as u64);
    let mut v42626: u32 = v42625 as u32;
    let mut v42627: u32 = (v42626 as u64
        ^ 2885863432 as u64 as u64) as u32;
    let mut v42628: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v42629: u32 = v42628 as u32;
    let mut v42630: u32 = (v42627 as u64 & v42629 as u64) as u32;
    let mut v42631: u32 = ((v42630 as u64) << 1 as u64)
        as u32;
    let mut v42632: u32 = (v42631 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v42633: u32 = (v42630 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v42634: u32 = (v42633 as u64).wrapping_sub(v42632 as u64)
        as u32;
    let mut v42635: u8 = (v42610 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v42636: u8 = (v42635 as u64).wrapping_sub(v42617 as u64)
        as u8;
    let mut v42637: u8 = (v42621 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v42638: u8 = (v42637 as u64).wrapping_sub(v42623 as u64)
        as u8;
    let mut v42639: u32 = (v42634 as u64 >> 1 as u64)
        as u32;
    let mut v42640: u8 = (v42638 as u64 ^ v42636 as u64) as u8;
    let mut v42641: u8 = (v42640 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v42642: u8 = (v42641 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v42643: u32 = v42642 as u32;
    let mut v42644: u64 = v42642 as u64;
    let mut v42645: u32 = (v42643 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v42646: u32 = ((v42643 as u64) << 1 as u64)
        as u32;
    let mut v42647: u32 = (v42646 as u64
        & 500 as u64 as u64) as u32;
    let mut v42648: u32 = (v42645 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v42649: u32 = (v42648 as u64).wrapping_add(v42647 as u64)
        as u32;
    let mut v42650: u64 = v42649 as u64;
    let mut v42651: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42652: u32 = (v42639 as u64 ^ v42626 as u64) as u32;
    let mut v42653: u32 = (v42652 as u64
        ^ 2724496992 as u64 as u64) as u32;
    let mut v42654: u64 = v42644 << 2 as u64;
    let mut v42655: u64 = v42654.wrapping_add(v42651);
    profile_write((*s).ctx, v42655, 4 as u64, v42650);
    let mut v42657: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v42658: u32 = v42657 as u32;
    let mut v42659: u32 = (v42653 as u64 & v42658 as u64) as u32;
    let mut v42660: u32 = ((v42659 as u64) << 1 as u64)
        as u32;
    let mut v42661: u32 = (v42660 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v42662: u32 = (v42659 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v42663: u32 = (v42662 as u64).wrapping_sub(v42661 as u64)
        as u32;
    let mut v42664: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v42665: u32 = v42664 as u32;
    let mut v42666: u32 = (v42653 as u64 & v42665 as u64) as u32;
    let mut v42667: u32 = ((v42666 as u64) << 1 as u64)
        as u32;
    let mut v42668: u32 = (v42667 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v42669: u32 = (v42666 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v42670: u32 = (v42669 as u64).wrapping_sub(v42668 as u64)
        as u32;
    let mut v42671: u32 = (v42663 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v42672: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v42673: u32 = v42672 as u32;
    let mut v42674: u32 = (v42673 as u64
        & 31 as u64 as u64) as u32;
    let mut v42675: u32 = ((v42671 as u64) << v42674) as u32;
    let mut v42676: u32 = ((v42675 as u64) << 1 as u64)
        as u32;
    let mut v42677: u32 = (v42676 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v42678: u32 = (v42670 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v42679: u32 = (v42675 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v42680: u32 = (v42679 as u64).wrapping_sub(v42677 as u64)
        as u32;
    let mut v42681: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v42682: u32 = v42681 as u32;
    let mut v42683: u32 = (v42682 as u64
        & 31 as u64 as u64) as u32;
    let mut v42684: u32 = (v42678 as u64 >> v42683) as u32;
    let mut v42685: u32 = ((v42684 as u64) << 1 as u64)
        as u32;
    let mut v42686: u32 = (v42685 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v42687: u32 = (v42684 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v42688: u32 = (v42687 as u64).wrapping_sub(v42686 as u64)
        as u32;
    let mut v42689: u32 = (v42688 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v42690: u32 = (v42680 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v42691: u32 = (v42690 as u64 | v42689 as u64) as u32;
    let mut v42692: u32 = ((v42691 as u64) << 1 as u64)
        as u32;
    let mut v42693: u32 = (v42692 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v42694: u32 = (v42691 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v42695: u32 = (v42694 as u64).wrapping_sub(v42693 as u64)
        as u32;
    let mut v42696: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v42697: u64 = v42696 ^ (*s).v14059;
    let mut v42698: u32 = v42697 as u32;
    let mut v42699: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42700: u64 = v42654.wrapping_add(v42699);
    let mut v42701: u64 = profile_read((*s).ctx, v42700, 1 as u64);
    let mut v42702: u32 = (v42695 as u64 ^ v42698 as u64) as u32;
    let mut v42703: u32 = (v42702 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v42704: u64 = v42703 as u64;
    let mut v42705: u64 = v42701 << 2 as u64;
    let mut v42706: u64 = v42705 & 1020 as u64 as u64;
    let mut v42707: u64 = v42706.wrapping_add(v42699);
    profile_write((*s).ctx, v42707, 4 as u64, v42704);
    let mut v42709: u64 = (*s)
        .v14058
        .wrapping_add(500 as u64 as u64);
    let mut v42710: u64 = profile_read((*s).ctx, v42709, 4 as u64);
    let mut v42711: u64 = v42710 ^ (*s).v14157;
    let mut v42712: u32 = v42711 as u32;
    let mut v42713: u32 = (v42712 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v42714: u64 = v42713 as u64;
    let mut v42715: u64 = v42574
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v42715);
    let mut v42717: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v42718: u32 = (v42580 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v42719: u64 = v42654.wrapping_add(v42717);
    profile_write((*s).ctx, v42719, 4 as u64, v42714);
    let mut v42721: u64 = v42718 as i32 as u64;
    let mut v42722: u64 = v42721 << 2 as u64;
    let mut v42723: u64 = v42722.wrapping_add((*s).v61);
    let mut v42724: u64 = profile_read((*s).ctx, v42723, 4 as u64);
    let mut v42725: u64 = v42724
        & 4294967295 as u64 as u64;
    let mut v42726: u8 = ((v42725 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v42726 != 0 {
        return 208 as u32
    } else {
        (*s).v68 = 202866 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_208(mut s: *mut forward_state) -> u32 {
    let mut v42728: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v42729: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v42730: u32 = v42729 as u32;
    let mut v42731: u32 = (v42730 as u64
        & 188 as u64 as u64) as u32;
    let mut v42732: u32 = ((v42730 as u64) << 1 as u64)
        as u32;
    let mut v42733: u32 = (v42732 as u64
        & 24 as u64 as u64) as u32;
    let mut v42734: u32 = v42728 as u32;
    let mut v42735: u32 = (v42734 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v42736: u32 = (v42731 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v42737: u32 = (v42736 as u64).wrapping_sub(v42733 as u64)
        as u32;
    let mut v42738: u64 = v42735 as i32 as u64;
    let mut v42739: u32 = (v42737 as u64 >> 1 as u64)
        as u32;
    let mut v42740: u32 = (v42739 as u64
        & 126 as u64 as u64) as u32;
    let mut v42741: u32 = (v42740 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v42742: u32 = ((v42741 as u64) << 1 as u64)
        as u32;
    let mut v42743: u32 = (v42742 as u64
        & 96 as u64 as u64) as u32;
    let mut v42744: u32 = (v42741 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v42745: u32 = (v42744 as u64).wrapping_sub(v42743 as u64)
        as u32;
    let mut v42746: u32 = (v42745 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v42747: u32 = ((v42746 as u64) << 1 as u64)
        as u32;
    let mut v42748: u32 = (v42747 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v42749: u32 = (v42746 as u64).wrapping_sub(v42748 as u64)
        as u32;
    let mut v42750: u32 = (v42749 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v42751: u32 = (v42750 as u64
        ^ 428247249 as u64 as u64) as u32;
    let mut v42752: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v42753: u32 = v42752 as u32;
    let mut v42754: u32 = (v42751 as u64 & v42753 as u64) as u32;
    let mut v42755: u32 = ((v42754 as u64) << 1 as u64)
        as u32;
    let mut v42756: u32 = (v42755 as u64
        & 206 as u64 as u64) as u32;
    let mut v42757: u32 = (v42754 as u64).wrapping_sub(v42756 as u64)
        as u32;
    let mut v42758: u8 = v42757 as u8;
    let mut v42759: u8 = (v42758 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v42760: u8 = (v42759 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v42761: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v42762: u8 = v42761 as u8;
    let mut v42763: u8 = (v42762 as u64
        & 31 as u64 as u64) as u8;
    let mut v42764: u8 = (v42760 as u64 >> v42763 as i32)
        as u8;
    let mut v42765: u64 = v42738 << 3 as u64;
    let mut v42766: u64 = v42765.wrapping_add((*s).v84);
    let mut v42767: u64 = profile_read((*s).ctx, v42766, 8 as u64);
    let mut v42768: u8 = ((v42764 as u64) << 1 as u64)
        as u8;
    let mut v42769: u8 = v42750 as u8;
    let mut v42770: u8 = (v42769 as u64
        ^ 209 as u64 as u64) as u8;
    let mut v42771: u8 = (v42768 as u64
        & 20 as u64 as u64) as u8;
    let mut v42772: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v42773: u8 = v42772 as u8;
    let mut v42774: u8 = (v42773 as u64
        & 31 as u64 as u64) as u8;
    let mut v42775: u8 = ((v42770 as u64) << v42774 as i32)
        as u8;
    let mut v42776: u8 = ((v42775 as u64) << 1 as u64)
        as u8;
    let mut v42777: u8 = (v42776 as u64
        & 100 as u64 as u64) as u8;
    let mut v42778: u64 = v42767
        .wrapping_add(18446744072017982806 as u64 as u64);
    let mut v42779: u64 = profile_read((*s).ctx, v42778, 4 as u64);
    let mut v42780: u32 = v42779 as u32;
    let mut v42781: u32 = (v42780 as u64
        ^ 2885863439 as u64 as u64) as u32;
    let mut v42782: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v42783: u32 = v42782 as u32;
    let mut v42784: u32 = (v42781 as u64 & v42783 as u64) as u32;
    let mut v42785: u32 = ((v42784 as u64) << 1 as u64)
        as u32;
    let mut v42786: u32 = (v42785 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v42787: u32 = (v42784 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v42788: u32 = (v42787 as u64).wrapping_sub(v42786 as u64)
        as u32;
    let mut v42789: u8 = (v42764 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v42790: u8 = (v42789 as u64).wrapping_sub(v42771 as u64)
        as u8;
    let mut v42791: u8 = (v42775 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v42792: u8 = (v42791 as u64).wrapping_sub(v42777 as u64)
        as u8;
    let mut v42793: u32 = (v42788 as u64 >> 1 as u64)
        as u32;
    let mut v42794: u8 = (v42792 as u64 ^ v42790 as u64) as u8;
    let mut v42795: u8 = (v42794 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v42796: u8 = (v42795 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v42797: u32 = v42796 as u32;
    let mut v42798: u64 = v42796 as u64;
    let mut v42799: u32 = (v42797 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v42800: u32 = ((v42797 as u64) << 1 as u64)
        as u32;
    let mut v42801: u32 = (v42800 as u64
        & 500 as u64 as u64) as u32;
    let mut v42802: u32 = (v42799 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v42803: u32 = (v42802 as u64).wrapping_add(v42801 as u64)
        as u32;
    let mut v42804: u64 = v42803 as u64;
    let mut v42805: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42806: u32 = (v42793 as u64 ^ v42780 as u64) as u32;
    let mut v42807: u32 = (v42806 as u64
        ^ 2724496999 as u64 as u64) as u32;
    let mut v42808: u64 = v42798 << 2 as u64;
    let mut v42809: u64 = v42808.wrapping_add(v42805);
    profile_write((*s).ctx, v42809, 4 as u64, v42804);
    let mut v42811: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v42812: u32 = v42811 as u32;
    let mut v42813: u32 = (v42807 as u64 & v42812 as u64) as u32;
    let mut v42814: u32 = ((v42813 as u64) << 1 as u64)
        as u32;
    let mut v42815: u32 = (v42814 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v42816: u32 = (v42813 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v42817: u32 = (v42816 as u64).wrapping_sub(v42815 as u64)
        as u32;
    let mut v42818: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v42819: u32 = v42818 as u32;
    let mut v42820: u32 = (v42807 as u64 & v42819 as u64) as u32;
    let mut v42821: u32 = ((v42820 as u64) << 1 as u64)
        as u32;
    let mut v42822: u32 = (v42821 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v42823: u32 = (v42820 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v42824: u32 = (v42823 as u64).wrapping_sub(v42822 as u64)
        as u32;
    let mut v42825: u32 = (v42817 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v42826: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v42827: u32 = v42826 as u32;
    let mut v42828: u32 = (v42827 as u64
        & 31 as u64 as u64) as u32;
    let mut v42829: u32 = ((v42825 as u64) << v42828) as u32;
    let mut v42830: u32 = ((v42829 as u64) << 1 as u64)
        as u32;
    let mut v42831: u32 = (v42830 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v42832: u32 = (v42824 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v42833: u32 = (v42829 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v42834: u32 = (v42833 as u64).wrapping_sub(v42831 as u64)
        as u32;
    let mut v42835: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v42836: u32 = v42835 as u32;
    let mut v42837: u32 = (v42836 as u64
        & 31 as u64 as u64) as u32;
    let mut v42838: u32 = (v42832 as u64 >> v42837) as u32;
    let mut v42839: u32 = ((v42838 as u64) << 1 as u64)
        as u32;
    let mut v42840: u32 = (v42839 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v42841: u32 = (v42838 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v42842: u32 = (v42841 as u64).wrapping_sub(v42840 as u64)
        as u32;
    let mut v42843: u32 = (v42842 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v42844: u32 = (v42834 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v42845: u32 = (v42844 as u64 | v42843 as u64) as u32;
    let mut v42846: u32 = ((v42845 as u64) << 1 as u64)
        as u32;
    let mut v42847: u32 = (v42846 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v42848: u32 = (v42845 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v42849: u32 = (v42848 as u64).wrapping_sub(v42847 as u64)
        as u32;
    let mut v42850: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v42851: u64 = v42850 ^ (*s).v14059;
    let mut v42852: u32 = v42851 as u32;
    let mut v42853: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42854: u64 = v42808.wrapping_add(v42853);
    let mut v42855: u64 = profile_read((*s).ctx, v42854, 1 as u64);
    let mut v42856: u32 = (v42849 as u64 ^ v42852 as u64) as u32;
    let mut v42857: u32 = (v42856 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v42858: u64 = v42857 as u64;
    let mut v42859: u64 = v42855 << 2 as u64;
    let mut v42860: u64 = v42859 & 1020 as u64 as u64;
    let mut v42861: u64 = v42860.wrapping_add(v42853);
    profile_write((*s).ctx, v42861, 4 as u64, v42858);
    let mut v42863: u64 = (*s)
        .v14058
        .wrapping_add(488 as u64 as u64);
    let mut v42864: u64 = profile_read((*s).ctx, v42863, 4 as u64);
    let mut v42865: u64 = v42864 ^ (*s).v14157;
    let mut v42866: u32 = v42865 as u32;
    let mut v42867: u32 = (v42866 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v42868: u64 = v42867 as u64;
    let mut v42869: u64 = v42728
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v42869);
    let mut v42871: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v42872: u32 = (v42734 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v42873: u64 = v42808.wrapping_add(v42871);
    profile_write((*s).ctx, v42873, 4 as u64, v42868);
    let mut v42875: u64 = v42872 as i32 as u64;
    let mut v42876: u64 = v42875 << 2 as u64;
    let mut v42877: u64 = v42876.wrapping_add((*s).v61);
    let mut v42878: u64 = profile_read((*s).ctx, v42877, 4 as u64);
    let mut v42879: u64 = v42878
        & 4294967295 as u64 as u64;
    let mut v42880: u8 = ((v42879 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v42880 != 0 {
        return 209 as u32
    } else {
        (*s).v68 = 203018 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_209(mut s: *mut forward_state) -> u32 {
    let mut v42882: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v42883: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v42884: u32 = v42883 as u32;
    let mut v42885: u32 = (v42884 as u64
        & 189 as u64 as u64) as u32;
    let mut v42886: u32 = ((v42884 as u64) << 1 as u64)
        as u32;
    let mut v42887: u32 = (v42886 as u64
        & 26 as u64 as u64) as u32;
    let mut v42888: u32 = v42882 as u32;
    let mut v42889: u32 = (v42888 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v42890: u32 = (v42885 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v42891: u32 = (v42890 as u64).wrapping_sub(v42887 as u64)
        as u32;
    let mut v42892: u64 = v42889 as i32 as u64;
    let mut v42893: u32 = (v42891 as u64 >> 1 as u64)
        as u32;
    let mut v42894: u32 = (v42893 as u64
        & 127 as u64 as u64) as u32;
    let mut v42895: u32 = (v42894 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v42896: u32 = ((v42895 as u64) << 1 as u64)
        as u32;
    let mut v42897: u32 = (v42896 as u64
        & 96 as u64 as u64) as u32;
    let mut v42898: u32 = (v42895 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v42899: u32 = (v42898 as u64).wrapping_sub(v42897 as u64)
        as u32;
    let mut v42900: u32 = (v42899 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v42901: u32 = ((v42900 as u64) << 1 as u64)
        as u32;
    let mut v42902: u32 = (v42901 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v42903: u32 = (v42900 as u64).wrapping_sub(v42902 as u64)
        as u32;
    let mut v42904: u32 = (v42903 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v42905: u32 = (v42904 as u64
        ^ 428247248 as u64 as u64) as u32;
    let mut v42906: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v42907: u32 = v42906 as u32;
    let mut v42908: u32 = (v42905 as u64 & v42907 as u64) as u32;
    let mut v42909: u32 = ((v42908 as u64) << 1 as u64)
        as u32;
    let mut v42910: u32 = (v42909 as u64
        & 206 as u64 as u64) as u32;
    let mut v42911: u32 = (v42908 as u64).wrapping_sub(v42910 as u64)
        as u32;
    let mut v42912: u8 = v42911 as u8;
    let mut v42913: u8 = (v42912 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v42914: u8 = (v42913 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v42915: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v42916: u8 = v42915 as u8;
    let mut v42917: u8 = (v42916 as u64
        & 31 as u64 as u64) as u8;
    let mut v42918: u8 = (v42914 as u64 >> v42917 as i32)
        as u8;
    let mut v42919: u64 = v42892 << 3 as u64;
    let mut v42920: u64 = v42919.wrapping_add((*s).v84);
    let mut v42921: u64 = profile_read((*s).ctx, v42920, 8 as u64);
    let mut v42922: u8 = ((v42918 as u64) << 1 as u64)
        as u8;
    let mut v42923: u8 = v42904 as u8;
    let mut v42924: u8 = (v42923 as u64
        ^ 208 as u64 as u64) as u8;
    let mut v42925: u8 = (v42922 as u64
        & 20 as u64 as u64) as u8;
    let mut v42926: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v42927: u8 = v42926 as u8;
    let mut v42928: u8 = (v42927 as u64
        & 31 as u64 as u64) as u8;
    let mut v42929: u8 = ((v42924 as u64) << v42928 as i32)
        as u8;
    let mut v42930: u8 = ((v42929 as u64) << 1 as u64)
        as u8;
    let mut v42931: u8 = (v42930 as u64
        & 100 as u64 as u64) as u8;
    let mut v42932: u64 = v42921
        .wrapping_add(18446744072017982802 as u64 as u64);
    let mut v42933: u64 = profile_read((*s).ctx, v42932, 4 as u64);
    let mut v42934: u32 = v42933 as u32;
    let mut v42935: u32 = (v42934 as u64
        ^ 2885863438 as u64 as u64) as u32;
    let mut v42936: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v42937: u32 = v42936 as u32;
    let mut v42938: u32 = (v42935 as u64 & v42937 as u64) as u32;
    let mut v42939: u32 = ((v42938 as u64) << 1 as u64)
        as u32;
    let mut v42940: u32 = (v42939 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v42941: u32 = (v42938 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v42942: u32 = (v42941 as u64).wrapping_sub(v42940 as u64)
        as u32;
    let mut v42943: u8 = (v42918 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v42944: u8 = (v42943 as u64).wrapping_sub(v42925 as u64)
        as u8;
    let mut v42945: u8 = (v42929 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v42946: u8 = (v42945 as u64).wrapping_sub(v42931 as u64)
        as u8;
    let mut v42947: u32 = (v42942 as u64 >> 1 as u64)
        as u32;
    let mut v42948: u8 = (v42946 as u64 ^ v42944 as u64) as u8;
    let mut v42949: u8 = (v42948 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v42950: u8 = (v42949 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v42951: u32 = v42950 as u32;
    let mut v42952: u64 = v42950 as u64;
    let mut v42953: u32 = (v42951 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v42954: u32 = ((v42951 as u64) << 1 as u64)
        as u32;
    let mut v42955: u32 = (v42954 as u64
        & 500 as u64 as u64) as u32;
    let mut v42956: u32 = (v42953 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v42957: u32 = (v42956 as u64).wrapping_add(v42955 as u64)
        as u32;
    let mut v42958: u64 = v42957 as u64;
    let mut v42959: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v42960: u32 = (v42947 as u64 ^ v42934 as u64) as u32;
    let mut v42961: u32 = (v42960 as u64
        ^ 2724496998 as u64 as u64) as u32;
    let mut v42962: u64 = v42952 << 2 as u64;
    let mut v42963: u64 = v42962.wrapping_add(v42959);
    profile_write((*s).ctx, v42963, 4 as u64, v42958);
    let mut v42965: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v42966: u32 = v42965 as u32;
    let mut v42967: u32 = (v42961 as u64 & v42966 as u64) as u32;
    let mut v42968: u32 = ((v42967 as u64) << 1 as u64)
        as u32;
    let mut v42969: u32 = (v42968 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v42970: u32 = (v42967 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v42971: u32 = (v42970 as u64).wrapping_sub(v42969 as u64)
        as u32;
    let mut v42972: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v42973: u32 = v42972 as u32;
    let mut v42974: u32 = (v42961 as u64 & v42973 as u64) as u32;
    let mut v42975: u32 = ((v42974 as u64) << 1 as u64)
        as u32;
    let mut v42976: u32 = (v42975 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v42977: u32 = (v42974 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v42978: u32 = (v42977 as u64).wrapping_sub(v42976 as u64)
        as u32;
    let mut v42979: u32 = (v42971 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v42980: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v42981: u32 = v42980 as u32;
    let mut v42982: u32 = (v42981 as u64
        & 31 as u64 as u64) as u32;
    let mut v42983: u32 = ((v42979 as u64) << v42982) as u32;
    let mut v42984: u32 = ((v42983 as u64) << 1 as u64)
        as u32;
    let mut v42985: u32 = (v42984 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v42986: u32 = (v42978 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v42987: u32 = (v42983 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v42988: u32 = (v42987 as u64).wrapping_sub(v42985 as u64)
        as u32;
    let mut v42989: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v42990: u32 = v42989 as u32;
    let mut v42991: u32 = (v42990 as u64
        & 31 as u64 as u64) as u32;
    let mut v42992: u32 = (v42986 as u64 >> v42991) as u32;
    let mut v42993: u32 = ((v42992 as u64) << 1 as u64)
        as u32;
    let mut v42994: u32 = (v42993 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v42995: u32 = (v42992 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v42996: u32 = (v42995 as u64).wrapping_sub(v42994 as u64)
        as u32;
    let mut v42997: u32 = (v42996 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v42998: u32 = (v42988 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v42999: u32 = (v42998 as u64 | v42997 as u64) as u32;
    let mut v43000: u32 = ((v42999 as u64) << 1 as u64)
        as u32;
    let mut v43001: u32 = (v43000 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v43002: u32 = (v42999 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v43003: u32 = (v43002 as u64).wrapping_sub(v43001 as u64)
        as u32;
    let mut v43004: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v43005: u64 = v43004 ^ (*s).v14059;
    let mut v43006: u32 = v43005 as u32;
    let mut v43007: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43008: u64 = v42962.wrapping_add(v43007);
    let mut v43009: u64 = profile_read((*s).ctx, v43008, 1 as u64);
    let mut v43010: u32 = (v43003 as u64 ^ v43006 as u64) as u32;
    let mut v43011: u32 = (v43010 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v43012: u64 = v43011 as u64;
    let mut v43013: u64 = v43009 << 2 as u64;
    let mut v43014: u64 = v43013 & 1020 as u64 as u64;
    let mut v43015: u64 = v43014.wrapping_add(v43007);
    profile_write((*s).ctx, v43015, 4 as u64, v43012);
    let mut v43017: u64 = (*s)
        .v14058
        .wrapping_add(492 as u64 as u64);
    let mut v43018: u64 = profile_read((*s).ctx, v43017, 4 as u64);
    let mut v43019: u64 = v43018 ^ (*s).v14157;
    let mut v43020: u32 = v43019 as u32;
    let mut v43021: u32 = (v43020 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v43022: u64 = v43021 as u64;
    let mut v43023: u64 = v42882
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v43023);
    let mut v43025: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v43026: u32 = (v42888 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v43027: u64 = v42962.wrapping_add(v43025);
    profile_write((*s).ctx, v43027, 4 as u64, v43022);
    let mut v43029: u64 = v43026 as i32 as u64;
    let mut v43030: u64 = v43029 << 2 as u64;
    let mut v43031: u64 = v43030.wrapping_add((*s).v61);
    let mut v43032: u64 = profile_read((*s).ctx, v43031, 4 as u64);
    let mut v43033: u64 = v43032
        & 4294967295 as u64 as u64;
    let mut v43034: u8 = ((v43033 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v43034 != 0 {
        return 210 as u32
    } else {
        (*s).v68 = 203170 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_210(mut s: *mut forward_state) -> u32 {
    let mut v43036: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v43037: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v43038: u32 = v43037 as u32;
    let mut v43039: u32 = (v43038 as u64
        & 190 as u64 as u64) as u32;
    let mut v43040: u32 = ((v43038 as u64) << 1 as u64)
        as u32;
    let mut v43041: u32 = (v43040 as u64
        & 24 as u64 as u64) as u32;
    let mut v43042: u32 = v43036 as u32;
    let mut v43043: u32 = (v43042 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v43044: u32 = (v43039 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v43045: u32 = (v43044 as u64).wrapping_sub(v43041 as u64)
        as u32;
    let mut v43046: u64 = v43043 as i32 as u64;
    let mut v43047: u32 = (v43045 as u64 >> 1 as u64)
        as u32;
    let mut v43048: u32 = (v43047 as u64
        & 127 as u64 as u64) as u32;
    let mut v43049: u32 = (v43048 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v43050: u32 = ((v43049 as u64) << 1 as u64)
        as u32;
    let mut v43051: u32 = (v43050 as u64
        & 96 as u64 as u64) as u32;
    let mut v43052: u32 = (v43049 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v43053: u32 = (v43052 as u64).wrapping_sub(v43051 as u64)
        as u32;
    let mut v43054: u32 = (v43053 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v43055: u32 = ((v43054 as u64) << 1 as u64)
        as u32;
    let mut v43056: u32 = (v43055 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v43057: u32 = (v43054 as u64).wrapping_sub(v43056 as u64)
        as u32;
    let mut v43058: u32 = (v43057 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v43059: u32 = (v43058 as u64
        ^ 428247251 as u64 as u64) as u32;
    let mut v43060: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v43061: u32 = v43060 as u32;
    let mut v43062: u32 = (v43059 as u64 & v43061 as u64) as u32;
    let mut v43063: u32 = ((v43062 as u64) << 1 as u64)
        as u32;
    let mut v43064: u32 = (v43063 as u64
        & 206 as u64 as u64) as u32;
    let mut v43065: u32 = (v43062 as u64).wrapping_sub(v43064 as u64)
        as u32;
    let mut v43066: u8 = v43065 as u8;
    let mut v43067: u8 = (v43066 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v43068: u8 = (v43067 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v43069: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v43070: u8 = v43069 as u8;
    let mut v43071: u8 = (v43070 as u64
        & 31 as u64 as u64) as u8;
    let mut v43072: u8 = (v43068 as u64 >> v43071 as i32)
        as u8;
    let mut v43073: u64 = v43046 << 3 as u64;
    let mut v43074: u64 = v43073.wrapping_add((*s).v84);
    let mut v43075: u64 = profile_read((*s).ctx, v43074, 8 as u64);
    let mut v43076: u8 = ((v43072 as u64) << 1 as u64)
        as u8;
    let mut v43077: u8 = v43058 as u8;
    let mut v43078: u8 = (v43077 as u64
        ^ 211 as u64 as u64) as u8;
    let mut v43079: u8 = (v43076 as u64
        & 20 as u64 as u64) as u8;
    let mut v43080: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v43081: u8 = v43080 as u8;
    let mut v43082: u8 = (v43081 as u64
        & 31 as u64 as u64) as u8;
    let mut v43083: u8 = ((v43078 as u64) << v43082 as i32)
        as u8;
    let mut v43084: u8 = ((v43083 as u64) << 1 as u64)
        as u8;
    let mut v43085: u8 = (v43084 as u64
        & 100 as u64 as u64) as u8;
    let mut v43086: u64 = v43075
        .wrapping_add(18446744072017982798 as u64 as u64);
    let mut v43087: u64 = profile_read((*s).ctx, v43086, 4 as u64);
    let mut v43088: u32 = v43087 as u32;
    let mut v43089: u32 = (v43088 as u64
        ^ 2885863437 as u64 as u64) as u32;
    let mut v43090: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v43091: u32 = v43090 as u32;
    let mut v43092: u32 = (v43089 as u64 & v43091 as u64) as u32;
    let mut v43093: u32 = ((v43092 as u64) << 1 as u64)
        as u32;
    let mut v43094: u32 = (v43093 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v43095: u32 = (v43092 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v43096: u32 = (v43095 as u64).wrapping_sub(v43094 as u64)
        as u32;
    let mut v43097: u8 = (v43072 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v43098: u8 = (v43097 as u64).wrapping_sub(v43079 as u64)
        as u8;
    let mut v43099: u8 = (v43083 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v43100: u8 = (v43099 as u64).wrapping_sub(v43085 as u64)
        as u8;
    let mut v43101: u32 = (v43096 as u64 >> 1 as u64)
        as u32;
    let mut v43102: u8 = (v43100 as u64 ^ v43098 as u64) as u8;
    let mut v43103: u8 = (v43102 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v43104: u8 = (v43103 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v43105: u32 = v43104 as u32;
    let mut v43106: u64 = v43104 as u64;
    let mut v43107: u32 = (v43105 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v43108: u32 = ((v43105 as u64) << 1 as u64)
        as u32;
    let mut v43109: u32 = (v43108 as u64
        & 500 as u64 as u64) as u32;
    let mut v43110: u32 = (v43107 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v43111: u32 = (v43110 as u64).wrapping_add(v43109 as u64)
        as u32;
    let mut v43112: u64 = v43111 as u64;
    let mut v43113: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43114: u32 = (v43101 as u64 ^ v43088 as u64) as u32;
    let mut v43115: u32 = (v43114 as u64
        ^ 2724496997 as u64 as u64) as u32;
    let mut v43116: u64 = v43106 << 2 as u64;
    let mut v43117: u64 = v43116.wrapping_add(v43113);
    profile_write((*s).ctx, v43117, 4 as u64, v43112);
    let mut v43119: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v43120: u32 = v43119 as u32;
    let mut v43121: u32 = (v43115 as u64 & v43120 as u64) as u32;
    let mut v43122: u32 = ((v43121 as u64) << 1 as u64)
        as u32;
    let mut v43123: u32 = (v43122 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v43124: u32 = (v43121 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v43125: u32 = (v43124 as u64).wrapping_sub(v43123 as u64)
        as u32;
    let mut v43126: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v43127: u32 = v43126 as u32;
    let mut v43128: u32 = (v43115 as u64 & v43127 as u64) as u32;
    let mut v43129: u32 = ((v43128 as u64) << 1 as u64)
        as u32;
    let mut v43130: u32 = (v43129 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v43131: u32 = (v43128 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v43132: u32 = (v43131 as u64).wrapping_sub(v43130 as u64)
        as u32;
    let mut v43133: u32 = (v43125 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v43134: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v43135: u32 = v43134 as u32;
    let mut v43136: u32 = (v43135 as u64
        & 31 as u64 as u64) as u32;
    let mut v43137: u32 = ((v43133 as u64) << v43136) as u32;
    let mut v43138: u32 = ((v43137 as u64) << 1 as u64)
        as u32;
    let mut v43139: u32 = (v43138 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v43140: u32 = (v43132 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v43141: u32 = (v43137 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v43142: u32 = (v43141 as u64).wrapping_sub(v43139 as u64)
        as u32;
    let mut v43143: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v43144: u32 = v43143 as u32;
    let mut v43145: u32 = (v43144 as u64
        & 31 as u64 as u64) as u32;
    let mut v43146: u32 = (v43140 as u64 >> v43145) as u32;
    let mut v43147: u32 = ((v43146 as u64) << 1 as u64)
        as u32;
    let mut v43148: u32 = (v43147 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v43149: u32 = (v43146 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v43150: u32 = (v43149 as u64).wrapping_sub(v43148 as u64)
        as u32;
    let mut v43151: u32 = (v43150 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v43152: u32 = (v43142 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v43153: u32 = (v43152 as u64 | v43151 as u64) as u32;
    let mut v43154: u32 = ((v43153 as u64) << 1 as u64)
        as u32;
    let mut v43155: u32 = (v43154 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v43156: u32 = (v43153 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v43157: u32 = (v43156 as u64).wrapping_sub(v43155 as u64)
        as u32;
    let mut v43158: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v43159: u64 = v43158 ^ (*s).v14059;
    let mut v43160: u32 = v43159 as u32;
    let mut v43161: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43162: u64 = v43116.wrapping_add(v43161);
    let mut v43163: u64 = profile_read((*s).ctx, v43162, 1 as u64);
    let mut v43164: u32 = (v43157 as u64 ^ v43160 as u64) as u32;
    let mut v43165: u32 = (v43164 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v43166: u64 = v43165 as u64;
    let mut v43167: u64 = v43163 << 2 as u64;
    let mut v43168: u64 = v43167 & 1020 as u64 as u64;
    let mut v43169: u64 = v43168.wrapping_add(v43161);
    profile_write((*s).ctx, v43169, 4 as u64, v43166);
    let mut v43171: u64 = (*s)
        .v14058
        .wrapping_add(480 as u64 as u64);
    let mut v43172: u64 = profile_read((*s).ctx, v43171, 4 as u64);
    let mut v43173: u64 = v43172 ^ (*s).v14157;
    let mut v43174: u32 = v43173 as u32;
    let mut v43175: u32 = (v43174 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v43176: u64 = v43175 as u64;
    let mut v43177: u64 = v43036
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v43177);
    let mut v43179: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v43180: u32 = (v43042 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v43181: u64 = v43116.wrapping_add(v43179);
    profile_write((*s).ctx, v43181, 4 as u64, v43176);
    let mut v43183: u64 = v43180 as i32 as u64;
    let mut v43184: u64 = v43183 << 2 as u64;
    let mut v43185: u64 = v43184.wrapping_add((*s).v61);
    let mut v43186: u64 = profile_read((*s).ctx, v43185, 4 as u64);
    let mut v43187: u64 = v43186
        & 4294967295 as u64 as u64;
    let mut v43188: u8 = ((v43187 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v43188 != 0 {
        return 211 as u32
    } else {
        (*s).v68 = 203322 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_211(mut s: *mut forward_state) -> u32 {
    let mut v43190: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v43191: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v43192: u32 = v43191 as u32;
    let mut v43193: u32 = (v43192 as u64
        & 191 as u64 as u64) as u32;
    let mut v43194: u32 = ((v43192 as u64) << 1 as u64)
        as u32;
    let mut v43195: u32 = (v43194 as u64
        & 26 as u64 as u64) as u32;
    let mut v43196: u32 = v43190 as u32;
    let mut v43197: u32 = (v43196 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v43198: u32 = (v43193 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v43199: u32 = (v43198 as u64).wrapping_sub(v43195 as u64)
        as u32;
    let mut v43200: u64 = v43197 as i32 as u64;
    let mut v43201: u32 = (v43199 as u64 >> 1 as u64)
        as u32;
    let mut v43202: u32 = (v43201 as u64
        & 127 as u64 as u64) as u32;
    let mut v43203: u32 = (v43202 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v43204: u32 = ((v43203 as u64) << 1 as u64)
        as u32;
    let mut v43205: u32 = (v43204 as u64
        & 96 as u64 as u64) as u32;
    let mut v43206: u32 = (v43203 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v43207: u32 = (v43206 as u64).wrapping_sub(v43205 as u64)
        as u32;
    let mut v43208: u32 = (v43207 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v43209: u32 = ((v43208 as u64) << 1 as u64)
        as u32;
    let mut v43210: u32 = (v43209 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v43211: u32 = (v43208 as u64).wrapping_sub(v43210 as u64)
        as u32;
    let mut v43212: u32 = (v43211 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v43213: u32 = (v43212 as u64
        ^ 428247250 as u64 as u64) as u32;
    let mut v43214: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v43215: u32 = v43214 as u32;
    let mut v43216: u32 = (v43213 as u64 & v43215 as u64) as u32;
    let mut v43217: u32 = ((v43216 as u64) << 1 as u64)
        as u32;
    let mut v43218: u32 = (v43217 as u64
        & 206 as u64 as u64) as u32;
    let mut v43219: u32 = (v43216 as u64).wrapping_sub(v43218 as u64)
        as u32;
    let mut v43220: u8 = v43219 as u8;
    let mut v43221: u8 = (v43220 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v43222: u8 = (v43221 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v43223: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v43224: u8 = v43223 as u8;
    let mut v43225: u8 = (v43224 as u64
        & 31 as u64 as u64) as u8;
    let mut v43226: u8 = (v43222 as u64 >> v43225 as i32)
        as u8;
    let mut v43227: u64 = v43200 << 3 as u64;
    let mut v43228: u64 = v43227.wrapping_add((*s).v84);
    let mut v43229: u64 = profile_read((*s).ctx, v43228, 8 as u64);
    let mut v43230: u8 = ((v43226 as u64) << 1 as u64)
        as u8;
    let mut v43231: u8 = v43212 as u8;
    let mut v43232: u8 = (v43231 as u64
        ^ 210 as u64 as u64) as u8;
    let mut v43233: u8 = (v43230 as u64
        & 20 as u64 as u64) as u8;
    let mut v43234: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v43235: u8 = v43234 as u8;
    let mut v43236: u8 = (v43235 as u64
        & 31 as u64 as u64) as u8;
    let mut v43237: u8 = ((v43232 as u64) << v43236 as i32)
        as u8;
    let mut v43238: u8 = ((v43237 as u64) << 1 as u64)
        as u8;
    let mut v43239: u8 = (v43238 as u64
        & 100 as u64 as u64) as u8;
    let mut v43240: u64 = v43229
        .wrapping_add(18446744072017982794 as u64 as u64);
    let mut v43241: u64 = profile_read((*s).ctx, v43240, 4 as u64);
    let mut v43242: u32 = v43241 as u32;
    let mut v43243: u32 = (v43242 as u64
        ^ 2885863436 as u64 as u64) as u32;
    let mut v43244: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v43245: u32 = v43244 as u32;
    let mut v43246: u32 = (v43243 as u64 & v43245 as u64) as u32;
    let mut v43247: u32 = ((v43246 as u64) << 1 as u64)
        as u32;
    let mut v43248: u32 = (v43247 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v43249: u32 = (v43246 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v43250: u32 = (v43249 as u64).wrapping_sub(v43248 as u64)
        as u32;
    let mut v43251: u8 = (v43226 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v43252: u8 = (v43251 as u64).wrapping_sub(v43233 as u64)
        as u8;
    let mut v43253: u8 = (v43237 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v43254: u8 = (v43253 as u64).wrapping_sub(v43239 as u64)
        as u8;
    let mut v43255: u32 = (v43250 as u64 >> 1 as u64)
        as u32;
    let mut v43256: u8 = (v43254 as u64 ^ v43252 as u64) as u8;
    let mut v43257: u8 = (v43256 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v43258: u8 = (v43257 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v43259: u32 = v43258 as u32;
    let mut v43260: u64 = v43258 as u64;
    let mut v43261: u32 = (v43259 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v43262: u32 = ((v43259 as u64) << 1 as u64)
        as u32;
    let mut v43263: u32 = (v43262 as u64
        & 500 as u64 as u64) as u32;
    let mut v43264: u32 = (v43261 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v43265: u32 = (v43264 as u64).wrapping_add(v43263 as u64)
        as u32;
    let mut v43266: u64 = v43265 as u64;
    let mut v43267: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43268: u32 = (v43255 as u64 ^ v43242 as u64) as u32;
    let mut v43269: u32 = (v43268 as u64
        ^ 2724496996 as u64 as u64) as u32;
    let mut v43270: u64 = v43260 << 2 as u64;
    let mut v43271: u64 = v43270.wrapping_add(v43267);
    profile_write((*s).ctx, v43271, 4 as u64, v43266);
    let mut v43273: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v43274: u32 = v43273 as u32;
    let mut v43275: u32 = (v43269 as u64 & v43274 as u64) as u32;
    let mut v43276: u32 = ((v43275 as u64) << 1 as u64)
        as u32;
    let mut v43277: u32 = (v43276 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v43278: u32 = (v43275 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v43279: u32 = (v43278 as u64).wrapping_sub(v43277 as u64)
        as u32;
    let mut v43280: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v43281: u32 = v43280 as u32;
    let mut v43282: u32 = (v43269 as u64 & v43281 as u64) as u32;
    let mut v43283: u32 = ((v43282 as u64) << 1 as u64)
        as u32;
    let mut v43284: u32 = (v43283 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v43285: u32 = (v43282 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v43286: u32 = (v43285 as u64).wrapping_sub(v43284 as u64)
        as u32;
    let mut v43287: u32 = (v43279 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v43288: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v43289: u32 = v43288 as u32;
    let mut v43290: u32 = (v43289 as u64
        & 31 as u64 as u64) as u32;
    let mut v43291: u32 = ((v43287 as u64) << v43290) as u32;
    let mut v43292: u32 = ((v43291 as u64) << 1 as u64)
        as u32;
    let mut v43293: u32 = (v43292 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v43294: u32 = (v43286 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v43295: u32 = (v43291 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v43296: u32 = (v43295 as u64).wrapping_sub(v43293 as u64)
        as u32;
    let mut v43297: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v43298: u32 = v43297 as u32;
    let mut v43299: u32 = (v43298 as u64
        & 31 as u64 as u64) as u32;
    let mut v43300: u32 = (v43294 as u64 >> v43299) as u32;
    let mut v43301: u32 = ((v43300 as u64) << 1 as u64)
        as u32;
    let mut v43302: u32 = (v43301 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v43303: u32 = (v43300 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v43304: u32 = (v43303 as u64).wrapping_sub(v43302 as u64)
        as u32;
    let mut v43305: u32 = (v43304 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v43306: u32 = (v43296 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v43307: u32 = (v43306 as u64 | v43305 as u64) as u32;
    let mut v43308: u32 = ((v43307 as u64) << 1 as u64)
        as u32;
    let mut v43309: u32 = (v43308 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v43310: u32 = (v43307 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v43311: u32 = (v43310 as u64).wrapping_sub(v43309 as u64)
        as u32;
    let mut v43312: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v43313: u64 = v43312 ^ (*s).v14059;
    let mut v43314: u32 = v43313 as u32;
    let mut v43315: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43316: u64 = v43270.wrapping_add(v43315);
    let mut v43317: u64 = profile_read((*s).ctx, v43316, 1 as u64);
    let mut v43318: u32 = (v43311 as u64 ^ v43314 as u64) as u32;
    let mut v43319: u32 = (v43318 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v43320: u64 = v43319 as u64;
    let mut v43321: u64 = v43317 << 2 as u64;
    let mut v43322: u64 = v43321 & 1020 as u64 as u64;
    let mut v43323: u64 = v43322.wrapping_add(v43315);
    profile_write((*s).ctx, v43323, 4 as u64, v43320);
    let mut v43325: u64 = (*s)
        .v14058
        .wrapping_add(484 as u64 as u64);
    let mut v43326: u64 = profile_read((*s).ctx, v43325, 4 as u64);
    let mut v43327: u64 = v43326 ^ (*s).v14157;
    let mut v43328: u32 = v43327 as u32;
    let mut v43329: u32 = (v43328 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v43330: u64 = v43329 as u64;
    let mut v43331: u64 = v43190
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v43331);
    let mut v43333: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v43334: u32 = (v43196 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v43335: u64 = v43270.wrapping_add(v43333);
    profile_write((*s).ctx, v43335, 4 as u64, v43330);
    let mut v43337: u64 = v43334 as i32 as u64;
    let mut v43338: u64 = v43337 << 2 as u64;
    let mut v43339: u64 = v43338.wrapping_add((*s).v61);
    let mut v43340: u64 = profile_read((*s).ctx, v43339, 4 as u64);
    let mut v43341: u64 = v43340
        & 4294967295 as u64 as u64;
    let mut v43342: u8 = ((v43341 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v43342 != 0 {
        return 212 as u32
    } else {
        (*s).v68 = 203474 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_212(mut s: *mut forward_state) -> u32 {
    let mut v43344: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v43345: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v43346: u32 = v43345 as u32;
    let mut v43347: u32 = v43344 as u32;
    let mut v43348: u32 = (v43347 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v43349: u64 = v43348 as i32 as u64;
    let mut v43350: u32 = (v43346 as u64 >> 1 as u64)
        as u32;
    let mut v43351: u32 = (v43350 as u64
        & 96 as u64 as u64) as u32;
    let mut v43352: u32 = (v43351 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v43353: u32 = ((v43352 as u64) << 1 as u64)
        as u32;
    let mut v43354: u32 = (v43353 as u64
        & 64 as u64 as u64) as u32;
    let mut v43355: u32 = (v43352 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v43356: u32 = (v43355 as u64).wrapping_sub(v43354 as u64)
        as u32;
    let mut v43357: u32 = (v43356 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v43358: u32 = ((v43357 as u64) << 1 as u64)
        as u32;
    let mut v43359: u32 = (v43358 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v43360: u32 = (v43357 as u64).wrapping_sub(v43359 as u64)
        as u32;
    let mut v43361: u32 = (v43360 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v43362: u32 = (v43361 as u64
        ^ 428247213 as u64 as u64) as u32;
    let mut v43363: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v43364: u32 = v43363 as u32;
    let mut v43365: u32 = (v43362 as u64 & v43364 as u64) as u32;
    let mut v43366: u32 = ((v43365 as u64) << 1 as u64)
        as u32;
    let mut v43367: u32 = (v43366 as u64
        & 206 as u64 as u64) as u32;
    let mut v43368: u32 = (v43365 as u64).wrapping_sub(v43367 as u64)
        as u32;
    let mut v43369: u8 = v43368 as u8;
    let mut v43370: u8 = (v43369 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v43371: u8 = (v43370 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v43372: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v43373: u8 = v43372 as u8;
    let mut v43374: u8 = (v43373 as u64
        & 31 as u64 as u64) as u8;
    let mut v43375: u8 = (v43371 as u64 >> v43374 as i32)
        as u8;
    let mut v43376: u64 = v43349 << 3 as u64;
    let mut v43377: u64 = v43376.wrapping_add((*s).v84);
    let mut v43378: u64 = profile_read((*s).ctx, v43377, 8 as u64);
    let mut v43379: u8 = ((v43375 as u64) << 1 as u64)
        as u8;
    let mut v43380: u8 = v43361 as u8;
    let mut v43381: u8 = (v43380 as u64
        ^ 173 as u64 as u64) as u8;
    let mut v43382: u8 = (v43379 as u64
        & 20 as u64 as u64) as u8;
    let mut v43383: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v43384: u8 = v43383 as u8;
    let mut v43385: u8 = (v43384 as u64
        & 31 as u64 as u64) as u8;
    let mut v43386: u8 = ((v43381 as u64) << v43385 as i32)
        as u8;
    let mut v43387: u8 = ((v43386 as u64) << 1 as u64)
        as u8;
    let mut v43388: u8 = (v43387 as u64
        & 100 as u64 as u64) as u8;
    let mut v43389: u64 = v43378
        .wrapping_add(18446744072017982918 as u64 as u64);
    let mut v43390: u64 = profile_read((*s).ctx, v43389, 4 as u64);
    let mut v43391: u32 = v43390 as u32;
    let mut v43392: u32 = (v43391 as u64
        ^ 2885863539 as u64 as u64) as u32;
    let mut v43393: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v43394: u32 = v43393 as u32;
    let mut v43395: u32 = (v43392 as u64 & v43394 as u64) as u32;
    let mut v43396: u32 = ((v43395 as u64) << 1 as u64)
        as u32;
    let mut v43397: u32 = (v43396 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v43398: u32 = (v43395 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v43399: u32 = (v43398 as u64).wrapping_sub(v43397 as u64)
        as u32;
    let mut v43400: u8 = (v43375 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v43401: u8 = (v43400 as u64).wrapping_sub(v43382 as u64)
        as u8;
    let mut v43402: u8 = (v43386 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v43403: u8 = (v43402 as u64).wrapping_sub(v43388 as u64)
        as u8;
    let mut v43404: u32 = (v43399 as u64 >> 1 as u64)
        as u32;
    let mut v43405: u8 = (v43403 as u64 ^ v43401 as u64) as u8;
    let mut v43406: u8 = (v43405 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v43407: u8 = (v43406 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v43408: u32 = v43407 as u32;
    let mut v43409: u64 = v43407 as u64;
    let mut v43410: u32 = (v43408 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v43411: u32 = ((v43408 as u64) << 1 as u64)
        as u32;
    let mut v43412: u32 = (v43411 as u64
        & 500 as u64 as u64) as u32;
    let mut v43413: u32 = (v43410 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v43414: u32 = (v43413 as u64).wrapping_add(v43412 as u64)
        as u32;
    let mut v43415: u64 = v43414 as u64;
    let mut v43416: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43417: u32 = (v43404 as u64 ^ v43391 as u64) as u32;
    let mut v43418: u32 = (v43417 as u64
        ^ 2724496923 as u64 as u64) as u32;
    let mut v43419: u64 = v43409 << 2 as u64;
    let mut v43420: u64 = v43419.wrapping_add(v43416);
    profile_write((*s).ctx, v43420, 4 as u64, v43415);
    let mut v43422: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v43423: u32 = v43422 as u32;
    let mut v43424: u32 = (v43418 as u64 & v43423 as u64) as u32;
    let mut v43425: u32 = ((v43424 as u64) << 1 as u64)
        as u32;
    let mut v43426: u32 = (v43425 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v43427: u32 = (v43424 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v43428: u32 = (v43427 as u64).wrapping_sub(v43426 as u64)
        as u32;
    let mut v43429: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v43430: u32 = v43429 as u32;
    let mut v43431: u32 = (v43418 as u64 & v43430 as u64) as u32;
    let mut v43432: u32 = ((v43431 as u64) << 1 as u64)
        as u32;
    let mut v43433: u32 = (v43432 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v43434: u32 = (v43431 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v43435: u32 = (v43434 as u64).wrapping_sub(v43433 as u64)
        as u32;
    let mut v43436: u32 = (v43428 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v43437: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v43438: u32 = v43437 as u32;
    let mut v43439: u32 = (v43438 as u64
        & 31 as u64 as u64) as u32;
    let mut v43440: u32 = ((v43436 as u64) << v43439) as u32;
    let mut v43441: u32 = ((v43440 as u64) << 1 as u64)
        as u32;
    let mut v43442: u32 = (v43441 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v43443: u32 = (v43435 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v43444: u32 = (v43440 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v43445: u32 = (v43444 as u64).wrapping_sub(v43442 as u64)
        as u32;
    let mut v43446: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v43447: u32 = v43446 as u32;
    let mut v43448: u32 = (v43447 as u64
        & 31 as u64 as u64) as u32;
    let mut v43449: u32 = (v43443 as u64 >> v43448) as u32;
    let mut v43450: u32 = ((v43449 as u64) << 1 as u64)
        as u32;
    let mut v43451: u32 = (v43450 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v43452: u32 = (v43449 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v43453: u32 = (v43452 as u64).wrapping_sub(v43451 as u64)
        as u32;
    let mut v43454: u32 = (v43453 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v43455: u32 = (v43445 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v43456: u32 = (v43455 as u64 | v43454 as u64) as u32;
    let mut v43457: u32 = ((v43456 as u64) << 1 as u64)
        as u32;
    let mut v43458: u32 = (v43457 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v43459: u32 = (v43456 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v43460: u32 = (v43459 as u64).wrapping_sub(v43458 as u64)
        as u32;
    let mut v43461: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v43462: u64 = v43461 ^ (*s).v14059;
    let mut v43463: u32 = v43462 as u32;
    let mut v43464: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43465: u64 = v43419.wrapping_add(v43464);
    let mut v43466: u64 = profile_read((*s).ctx, v43465, 1 as u64);
    let mut v43467: u32 = (v43460 as u64 ^ v43463 as u64) as u32;
    let mut v43468: u32 = (v43467 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v43469: u64 = v43468 as u64;
    let mut v43470: u64 = v43466 << 2 as u64;
    let mut v43471: u64 = v43470 & 1020 as u64 as u64;
    let mut v43472: u64 = v43471.wrapping_add(v43464);
    profile_write((*s).ctx, v43472, 4 as u64, v43469);
    let mut v43474: u64 = (*s)
        .v14058
        .wrapping_add(24 as u64 as u64);
    let mut v43475: u64 = profile_read((*s).ctx, v43474, 4 as u64);
    let mut v43476: u64 = v43475 ^ (*s).v14157;
    let mut v43477: u32 = v43476 as u32;
    let mut v43478: u32 = (v43477 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v43479: u64 = v43478 as u64;
    let mut v43480: u64 = v43344
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v43480);
    let mut v43482: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v43483: u32 = (v43347 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v43484: u64 = v43419.wrapping_add(v43482);
    profile_write((*s).ctx, v43484, 4 as u64, v43479);
    let mut v43486: u64 = v43483 as i32 as u64;
    let mut v43487: u64 = v43486 << 2 as u64;
    let mut v43488: u64 = v43487.wrapping_add((*s).v61);
    let mut v43489: u64 = profile_read((*s).ctx, v43488, 4 as u64);
    let mut v43490: u64 = v43489
        & 4294967295 as u64 as u64;
    let mut v43491: u8 = ((v43490 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v43491 != 0 {
        return 213 as u32
    } else {
        (*s).v68 = 203626 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_213(mut s: *mut forward_state) -> u32 {
    let mut v43493: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v43494: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v43495: u32 = v43494 as u32;
    let mut v43496: u32 = (v43495 as u64
        & 193 as u64 as u64) as u32;
    let mut v43497: u32 = ((v43495 as u64) << 1 as u64)
        as u32;
    let mut v43498: u32 = (v43497 as u64
        & 2 as u64 as u64) as u32;
    let mut v43499: u32 = v43493 as u32;
    let mut v43500: u32 = (v43499 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v43501: u32 = (v43496 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v43502: u32 = (v43501 as u64).wrapping_sub(v43498 as u64)
        as u32;
    let mut v43503: u64 = v43500 as i32 as u64;
    let mut v43504: u32 = (v43502 as u64 >> 1 as u64)
        as u32;
    let mut v43505: u32 = (v43504 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v43506: u32 = ((v43505 as u64) << 1 as u64)
        as u32;
    let mut v43507: u32 = (v43506 as u64
        & 96 as u64 as u64) as u32;
    let mut v43508: u32 = (v43505 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v43509: u32 = (v43508 as u64).wrapping_sub(v43507 as u64)
        as u32;
    let mut v43510: u32 = (v43509 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v43511: u32 = ((v43510 as u64) << 1 as u64)
        as u32;
    let mut v43512: u32 = (v43511 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v43513: u32 = (v43510 as u64).wrapping_sub(v43512 as u64)
        as u32;
    let mut v43514: u32 = (v43513 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v43515: u32 = (v43514 as u64
        ^ 428247212 as u64 as u64) as u32;
    let mut v43516: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v43517: u32 = v43516 as u32;
    let mut v43518: u32 = (v43515 as u64 & v43517 as u64) as u32;
    let mut v43519: u32 = ((v43518 as u64) << 1 as u64)
        as u32;
    let mut v43520: u32 = (v43519 as u64
        & 206 as u64 as u64) as u32;
    let mut v43521: u32 = (v43518 as u64).wrapping_sub(v43520 as u64)
        as u32;
    let mut v43522: u8 = v43521 as u8;
    let mut v43523: u8 = (v43522 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v43524: u8 = (v43523 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v43525: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v43526: u8 = v43525 as u8;
    let mut v43527: u8 = (v43526 as u64
        & 31 as u64 as u64) as u8;
    let mut v43528: u8 = (v43524 as u64 >> v43527 as i32)
        as u8;
    let mut v43529: u64 = v43503 << 3 as u64;
    let mut v43530: u64 = v43529.wrapping_add((*s).v84);
    let mut v43531: u64 = profile_read((*s).ctx, v43530, 8 as u64);
    let mut v43532: u8 = ((v43528 as u64) << 1 as u64)
        as u8;
    let mut v43533: u8 = v43514 as u8;
    let mut v43534: u8 = (v43533 as u64
        ^ 172 as u64 as u64) as u8;
    let mut v43535: u8 = (v43532 as u64
        & 20 as u64 as u64) as u8;
    let mut v43536: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v43537: u8 = v43536 as u8;
    let mut v43538: u8 = (v43537 as u64
        & 31 as u64 as u64) as u8;
    let mut v43539: u8 = ((v43534 as u64) << v43538 as i32)
        as u8;
    let mut v43540: u8 = ((v43539 as u64) << 1 as u64)
        as u8;
    let mut v43541: u8 = (v43540 as u64
        & 100 as u64 as u64) as u8;
    let mut v43542: u64 = v43531
        .wrapping_add(18446744072017982914 as u64 as u64);
    let mut v43543: u64 = profile_read((*s).ctx, v43542, 4 as u64);
    let mut v43544: u32 = v43543 as u32;
    let mut v43545: u32 = (v43544 as u64
        ^ 2885863538 as u64 as u64) as u32;
    let mut v43546: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v43547: u32 = v43546 as u32;
    let mut v43548: u32 = (v43545 as u64 & v43547 as u64) as u32;
    let mut v43549: u32 = ((v43548 as u64) << 1 as u64)
        as u32;
    let mut v43550: u32 = (v43549 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v43551: u32 = (v43548 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v43552: u32 = (v43551 as u64).wrapping_sub(v43550 as u64)
        as u32;
    let mut v43553: u8 = (v43528 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v43554: u8 = (v43553 as u64).wrapping_sub(v43535 as u64)
        as u8;
    let mut v43555: u8 = (v43539 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v43556: u8 = (v43555 as u64).wrapping_sub(v43541 as u64)
        as u8;
    let mut v43557: u32 = (v43552 as u64 >> 1 as u64)
        as u32;
    let mut v43558: u8 = (v43556 as u64 ^ v43554 as u64) as u8;
    let mut v43559: u8 = (v43558 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v43560: u8 = (v43559 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v43561: u32 = v43560 as u32;
    let mut v43562: u64 = v43560 as u64;
    let mut v43563: u32 = (v43561 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v43564: u32 = ((v43561 as u64) << 1 as u64)
        as u32;
    let mut v43565: u32 = (v43564 as u64
        & 500 as u64 as u64) as u32;
    let mut v43566: u32 = (v43563 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v43567: u32 = (v43566 as u64).wrapping_add(v43565 as u64)
        as u32;
    let mut v43568: u64 = v43567 as u64;
    let mut v43569: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43570: u32 = (v43557 as u64 ^ v43544 as u64) as u32;
    let mut v43571: u32 = (v43570 as u64
        ^ 2724496922 as u64 as u64) as u32;
    let mut v43572: u64 = v43562 << 2 as u64;
    let mut v43573: u64 = v43572.wrapping_add(v43569);
    profile_write((*s).ctx, v43573, 4 as u64, v43568);
    let mut v43575: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v43576: u32 = v43575 as u32;
    let mut v43577: u32 = (v43571 as u64 & v43576 as u64) as u32;
    let mut v43578: u32 = ((v43577 as u64) << 1 as u64)
        as u32;
    let mut v43579: u32 = (v43578 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v43580: u32 = (v43577 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v43581: u32 = (v43580 as u64).wrapping_sub(v43579 as u64)
        as u32;
    let mut v43582: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v43583: u32 = v43582 as u32;
    let mut v43584: u32 = (v43571 as u64 & v43583 as u64) as u32;
    let mut v43585: u32 = ((v43584 as u64) << 1 as u64)
        as u32;
    let mut v43586: u32 = (v43585 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v43587: u32 = (v43584 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v43588: u32 = (v43587 as u64).wrapping_sub(v43586 as u64)
        as u32;
    let mut v43589: u32 = (v43581 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v43590: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v43591: u32 = v43590 as u32;
    let mut v43592: u32 = (v43591 as u64
        & 31 as u64 as u64) as u32;
    let mut v43593: u32 = ((v43589 as u64) << v43592) as u32;
    let mut v43594: u32 = ((v43593 as u64) << 1 as u64)
        as u32;
    let mut v43595: u32 = (v43594 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v43596: u32 = (v43588 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v43597: u32 = (v43593 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v43598: u32 = (v43597 as u64).wrapping_sub(v43595 as u64)
        as u32;
    let mut v43599: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v43600: u32 = v43599 as u32;
    let mut v43601: u32 = (v43600 as u64
        & 31 as u64 as u64) as u32;
    let mut v43602: u32 = (v43596 as u64 >> v43601) as u32;
    let mut v43603: u32 = ((v43602 as u64) << 1 as u64)
        as u32;
    let mut v43604: u32 = (v43603 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v43605: u32 = (v43602 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v43606: u32 = (v43605 as u64).wrapping_sub(v43604 as u64)
        as u32;
    let mut v43607: u32 = (v43606 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v43608: u32 = (v43598 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v43609: u32 = (v43608 as u64 | v43607 as u64) as u32;
    let mut v43610: u32 = ((v43609 as u64) << 1 as u64)
        as u32;
    let mut v43611: u32 = (v43610 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v43612: u32 = (v43609 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v43613: u32 = (v43612 as u64).wrapping_sub(v43611 as u64)
        as u32;
    let mut v43614: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v43615: u64 = v43614 ^ (*s).v14059;
    let mut v43616: u32 = v43615 as u32;
    let mut v43617: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43618: u64 = v43572.wrapping_add(v43617);
    let mut v43619: u64 = profile_read((*s).ctx, v43618, 1 as u64);
    let mut v43620: u32 = (v43613 as u64 ^ v43616 as u64) as u32;
    let mut v43621: u32 = (v43620 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v43622: u64 = v43621 as u64;
    let mut v43623: u64 = v43619 << 2 as u64;
    let mut v43624: u64 = v43623 & 1020 as u64 as u64;
    let mut v43625: u64 = v43624.wrapping_add(v43617);
    profile_write((*s).ctx, v43625, 4 as u64, v43622);
    let mut v43627: u64 = (*s)
        .v14058
        .wrapping_add(28 as u64 as u64);
    let mut v43628: u64 = profile_read((*s).ctx, v43627, 4 as u64);
    let mut v43629: u64 = v43628 ^ (*s).v14157;
    let mut v43630: u32 = v43629 as u32;
    let mut v43631: u32 = (v43630 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v43632: u64 = v43631 as u64;
    let mut v43633: u64 = v43493
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v43633);
    let mut v43635: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v43636: u32 = (v43499 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v43637: u64 = v43572.wrapping_add(v43635);
    profile_write((*s).ctx, v43637, 4 as u64, v43632);
    let mut v43639: u64 = v43636 as i32 as u64;
    let mut v43640: u64 = v43639 << 2 as u64;
    let mut v43641: u64 = v43640.wrapping_add((*s).v61);
    let mut v43642: u64 = profile_read((*s).ctx, v43641, 4 as u64);
    let mut v43643: u64 = v43642
        & 4294967295 as u64 as u64;
    let mut v43644: u8 = ((v43643 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v43644 != 0 {
        return 214 as u32
    } else {
        (*s).v68 = 203778 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_214(mut s: *mut forward_state) -> u32 {
    let mut v43646: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v43647: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v43648: u32 = v43647 as u32;
    let mut v43649: u32 = v43646 as u32;
    let mut v43650: u32 = (v43649 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v43651: u64 = v43650 as i32 as u64;
    let mut v43652: u32 = (v43648 as u64 >> 1 as u64)
        as u32;
    let mut v43653: u32 = (v43652 as u64
        & 97 as u64 as u64) as u32;
    let mut v43654: u32 = (v43653 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v43655: u32 = ((v43654 as u64) << 1 as u64)
        as u32;
    let mut v43656: u32 = (v43655 as u64
        & 64 as u64 as u64) as u32;
    let mut v43657: u32 = (v43654 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v43658: u32 = (v43657 as u64).wrapping_sub(v43656 as u64)
        as u32;
    let mut v43659: u32 = (v43658 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v43660: u32 = ((v43659 as u64) << 1 as u64)
        as u32;
    let mut v43661: u32 = (v43660 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v43662: u32 = (v43659 as u64).wrapping_sub(v43661 as u64)
        as u32;
    let mut v43663: u32 = (v43662 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v43664: u32 = (v43663 as u64
        ^ 428247215 as u64 as u64) as u32;
    let mut v43665: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v43666: u32 = v43665 as u32;
    let mut v43667: u32 = (v43664 as u64 & v43666 as u64) as u32;
    let mut v43668: u32 = ((v43667 as u64) << 1 as u64)
        as u32;
    let mut v43669: u32 = (v43668 as u64
        & 206 as u64 as u64) as u32;
    let mut v43670: u32 = (v43667 as u64).wrapping_sub(v43669 as u64)
        as u32;
    let mut v43671: u8 = v43670 as u8;
    let mut v43672: u8 = (v43671 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v43673: u8 = (v43672 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v43674: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v43675: u8 = v43674 as u8;
    let mut v43676: u8 = (v43675 as u64
        & 31 as u64 as u64) as u8;
    let mut v43677: u8 = (v43673 as u64 >> v43676 as i32)
        as u8;
    let mut v43678: u64 = v43651 << 3 as u64;
    let mut v43679: u64 = v43678.wrapping_add((*s).v84);
    let mut v43680: u64 = profile_read((*s).ctx, v43679, 8 as u64);
    let mut v43681: u8 = ((v43677 as u64) << 1 as u64)
        as u8;
    let mut v43682: u8 = v43663 as u8;
    let mut v43683: u8 = (v43682 as u64
        ^ 175 as u64 as u64) as u8;
    let mut v43684: u8 = (v43681 as u64
        & 20 as u64 as u64) as u8;
    let mut v43685: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v43686: u8 = v43685 as u8;
    let mut v43687: u8 = (v43686 as u64
        & 31 as u64 as u64) as u8;
    let mut v43688: u8 = ((v43683 as u64) << v43687 as i32)
        as u8;
    let mut v43689: u8 = ((v43688 as u64) << 1 as u64)
        as u8;
    let mut v43690: u8 = (v43689 as u64
        & 100 as u64 as u64) as u8;
    let mut v43691: u64 = v43680
        .wrapping_add(18446744072017982910 as u64 as u64);
    let mut v43692: u64 = profile_read((*s).ctx, v43691, 4 as u64);
    let mut v43693: u32 = v43692 as u32;
    let mut v43694: u32 = (v43693 as u64
        ^ 2885863537 as u64 as u64) as u32;
    let mut v43695: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v43696: u32 = v43695 as u32;
    let mut v43697: u32 = (v43694 as u64 & v43696 as u64) as u32;
    let mut v43698: u32 = ((v43697 as u64) << 1 as u64)
        as u32;
    let mut v43699: u32 = (v43698 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v43700: u32 = (v43697 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v43701: u32 = (v43700 as u64).wrapping_sub(v43699 as u64)
        as u32;
    let mut v43702: u8 = (v43677 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v43703: u8 = (v43702 as u64).wrapping_sub(v43684 as u64)
        as u8;
    let mut v43704: u8 = (v43688 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v43705: u8 = (v43704 as u64).wrapping_sub(v43690 as u64)
        as u8;
    let mut v43706: u32 = (v43701 as u64 >> 1 as u64)
        as u32;
    let mut v43707: u8 = (v43705 as u64 ^ v43703 as u64) as u8;
    let mut v43708: u8 = (v43707 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v43709: u8 = (v43708 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v43710: u32 = v43709 as u32;
    let mut v43711: u64 = v43709 as u64;
    let mut v43712: u32 = (v43710 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v43713: u32 = ((v43710 as u64) << 1 as u64)
        as u32;
    let mut v43714: u32 = (v43713 as u64
        & 500 as u64 as u64) as u32;
    let mut v43715: u32 = (v43712 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v43716: u32 = (v43715 as u64).wrapping_add(v43714 as u64)
        as u32;
    let mut v43717: u64 = v43716 as u64;
    let mut v43718: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43719: u32 = (v43706 as u64 ^ v43693 as u64) as u32;
    let mut v43720: u32 = (v43719 as u64
        ^ 2724496921 as u64 as u64) as u32;
    let mut v43721: u64 = v43711 << 2 as u64;
    let mut v43722: u64 = v43721.wrapping_add(v43718);
    profile_write((*s).ctx, v43722, 4 as u64, v43717);
    let mut v43724: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v43725: u32 = v43724 as u32;
    let mut v43726: u32 = (v43720 as u64 & v43725 as u64) as u32;
    let mut v43727: u32 = ((v43726 as u64) << 1 as u64)
        as u32;
    let mut v43728: u32 = (v43727 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v43729: u32 = (v43726 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v43730: u32 = (v43729 as u64).wrapping_sub(v43728 as u64)
        as u32;
    let mut v43731: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v43732: u32 = v43731 as u32;
    let mut v43733: u32 = (v43720 as u64 & v43732 as u64) as u32;
    let mut v43734: u32 = ((v43733 as u64) << 1 as u64)
        as u32;
    let mut v43735: u32 = (v43734 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v43736: u32 = (v43733 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v43737: u32 = (v43736 as u64).wrapping_sub(v43735 as u64)
        as u32;
    let mut v43738: u32 = (v43730 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v43739: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v43740: u32 = v43739 as u32;
    let mut v43741: u32 = (v43740 as u64
        & 31 as u64 as u64) as u32;
    let mut v43742: u32 = ((v43738 as u64) << v43741) as u32;
    let mut v43743: u32 = ((v43742 as u64) << 1 as u64)
        as u32;
    let mut v43744: u32 = (v43743 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v43745: u32 = (v43737 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v43746: u32 = (v43742 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v43747: u32 = (v43746 as u64).wrapping_sub(v43744 as u64)
        as u32;
    let mut v43748: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v43749: u32 = v43748 as u32;
    let mut v43750: u32 = (v43749 as u64
        & 31 as u64 as u64) as u32;
    let mut v43751: u32 = (v43745 as u64 >> v43750) as u32;
    let mut v43752: u32 = ((v43751 as u64) << 1 as u64)
        as u32;
    let mut v43753: u32 = (v43752 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v43754: u32 = (v43751 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v43755: u32 = (v43754 as u64).wrapping_sub(v43753 as u64)
        as u32;
    let mut v43756: u32 = (v43755 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v43757: u32 = (v43747 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v43758: u32 = (v43757 as u64 | v43756 as u64) as u32;
    let mut v43759: u32 = ((v43758 as u64) << 1 as u64)
        as u32;
    let mut v43760: u32 = (v43759 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v43761: u32 = (v43758 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v43762: u32 = (v43761 as u64).wrapping_sub(v43760 as u64)
        as u32;
    let mut v43763: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v43764: u64 = v43763 ^ (*s).v14059;
    let mut v43765: u32 = v43764 as u32;
    let mut v43766: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43767: u64 = v43721.wrapping_add(v43766);
    let mut v43768: u64 = profile_read((*s).ctx, v43767, 1 as u64);
    let mut v43769: u32 = (v43762 as u64 ^ v43765 as u64) as u32;
    let mut v43770: u32 = (v43769 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v43771: u64 = v43770 as u64;
    let mut v43772: u64 = v43768 << 2 as u64;
    let mut v43773: u64 = v43772 & 1020 as u64 as u64;
    let mut v43774: u64 = v43773.wrapping_add(v43766);
    profile_write((*s).ctx, v43774, 4 as u64, v43771);
    let mut v43776: u64 = (*s)
        .v14058
        .wrapping_add(16 as u64 as u64);
    let mut v43777: u64 = profile_read((*s).ctx, v43776, 4 as u64);
    let mut v43778: u64 = v43777 ^ (*s).v14157;
    let mut v43779: u32 = v43778 as u32;
    let mut v43780: u32 = (v43779 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v43781: u64 = v43780 as u64;
    let mut v43782: u64 = v43646
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v43782);
    let mut v43784: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v43785: u32 = (v43649 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v43786: u64 = v43721.wrapping_add(v43784);
    profile_write((*s).ctx, v43786, 4 as u64, v43781);
    let mut v43788: u64 = v43785 as i32 as u64;
    let mut v43789: u64 = v43788 << 2 as u64;
    let mut v43790: u64 = v43789.wrapping_add((*s).v61);
    let mut v43791: u64 = profile_read((*s).ctx, v43790, 4 as u64);
    let mut v43792: u64 = v43791
        & 4294967295 as u64 as u64;
    let mut v43793: u8 = ((v43792 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v43793 != 0 {
        return 215 as u32
    } else {
        (*s).v68 = 203930 as u64 as u64;
        return 2 as u32;
    };
}
