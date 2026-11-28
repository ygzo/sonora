#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_3ddd70_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_3ddd70_chunk_5(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_3ddd70_state,
) -> u32 {
    let mut v7252: u32 = (*s).v7251 as u32;
    let mut v7253: u32 = (*s).v7250 ^ v7252;
    let mut v7254: u32 = v7253 ^ 2112439737u32;
    let mut v7255: u32 = v7254.wrapping_add(2275558079u32);
    let mut v7256: u32 = v7255 ^ 4022292409u32;
    let mut v7257: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549712 as u64);
    let mut v7258: u64 = temari_payload_read_sized::<4>(ctx, v7257);
    let mut v7259: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2021);
    let mut v7260: u64 = v7259 ^ v7258;
    let mut v7261: u64 = temari_payload_read_sized::<4>(ctx, (*s).v710);
    let mut v7262: u32 = v7261 as u32;
    let mut v7263: u64 = v7260 ^ v7261;
    let mut v7264: u64 = v7263 & (4294967295 as u64);
    let mut v7265: u32 = v7262 ^ 3041885106u32;
    let mut v7266: u32 = v7255 << 1 as u64;
    let mut v7267: u32 = v7266 & 3749617522u32;
    let mut v7268: u32 = v7265.wrapping_add(272674888u32);
    let mut v7269: u32 = v7268.wrapping_add(v7256);
    let mut v7270: u32 = v7269.wrapping_add(v7267);
    let mut v7271: u32 = v7270 ^ 2075655030u32;
    let mut v7272: u32 = v7270 << 1 as u64;
    let mut v7273: u32 = v7272 & 4151310060u32;
    let mut v7274: u32 = v7273.wrapping_add(v7271);
    let mut v7275: u32 = v7274 << 1 as u64;
    let mut v7276: u32 = v7275.wrapping_add(1743808052u32);
    let mut v7277: u32 = v7276 & 3175995512u32;
    let mut v7278: u32 = v7274.wrapping_sub(v7277);
    let mut v7279: u64 = v7278 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v920, v7279);
    let mut v7281: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549944 as u64);
    let mut v7282: u64 = temari_payload_read_sized::<4>(ctx, v7281);
    let mut v7283: u64 = v7282 ^ (*s).v7237;
    let mut v7284: u32 = v7283 as u32;
    let mut v7285: u32 = (*s).v7238 ^ 119909773u32;
    let mut v7286: u32 = v7284 ^ 3009252224u32;
    let mut v7287: u32 = v7286.wrapping_add(v7285);
    let mut v7288: u32 = v7287 << 1 as u64;
    let mut v7289: u32 = v7288.wrapping_add(2u32);
    let mut v7290: u32 = v7289 & 2459146558u32;
    let mut v7291: u32 = v7287.wrapping_add(1229573280u32);
    let mut v7292: u32 = v7291.wrapping_sub(v7290);
    let mut v7293: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549960 as u64);
    let mut v7294: u64 = temari_payload_read_sized::<4>(ctx, v7293);
    let mut v7295: u32 = v7294 as u32;
    let mut v7296: u32 = v7292 ^ v7295;
    let mut v7297: u32 = v7296 ^ 341076289u32;
    let mut v7298: u32 = v7297.wrapping_add(v7285);
    let mut v7299: u32 = v7298 << 1 as u64;
    let mut v7300: u32 = v7299 & 1947454118u32;
    let mut v7301: u32 = v7298.wrapping_sub(v7300);
    temari_payload_write_sized::<4>(ctx, (*s).v1010, v7264);
    let mut v7303: u32 = v7263 as u32;
    let mut v7304: u32 = (v7303 as u64 >> 16 as u64)
        as u32;
    let mut v7305: u32 = v7304 & 255u32;
    let mut v7306: u32 = v7305 ^ 251u32;
    let mut v7307: u32 = v7306 << 1 as u64;
    let mut v7308: u32 = v7307 & 244u32;
    let mut v7309: u32 = v7306.wrapping_add(226523258u32);
    let mut v7310: u32 = v7309.wrapping_sub(v7308);
    let mut v7311: u32 = v7310 ^ 2239929450u32;
    let mut v7312: u32 = v7311 << 1 as u64;
    let mut v7313: u32 = v7312 & 89426u32;
    let mut v7314: u32 = v7311.wrapping_add(348176041u32);
    let mut v7315: u32 = v7314.wrapping_sub(v7313);
    let mut v7316: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549432 as u64);
    let mut v7317: u64 = temari_payload_read_sized::<8>(ctx, v7316);
    let mut v7318: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2023);
    let mut v7319: u64 = v7317 ^ v7318;
    let mut v7320: u64 = v7319 ^ (*s).v7251;
    let mut v7321: u32 = v7315 ^ 2629982953u32;
    let mut v7322: u64 = v7321 as u64;
    let mut v7323: u64 = v7322 << 1 as u64;
    let mut v7324: u64 = v7323 & (3472873422 as u64);
    let mut v7325: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1271);
    let mut v7326: u64 = v7322 << 2 as u64;
    let mut v7327: u64 = v7326.wrapping_add(v7325);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7327);
    let mut v7329: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549456 as u64);
    let mut v7330: u64 = temari_payload_read_sized::<4>(ctx, v7329);
    let mut v7331: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1994);
    let mut v7332: u64 = v7331 ^ v7330;
    let mut v7333: u64 = temari_payload_read_sized::<4>(ctx, v7327);
    let mut v7334: u64 = v7332 ^ v7333;
    let mut v7335: u32 = v7334 as u32;
    let mut v7336: u64 = v7322
        ^ (226592038177477656 as u64);
    let mut v7337: u64 = v7336.wrapping_add(v7322);
    let mut v7338: u64 = v7337.wrapping_sub(v7324);
    let mut v7339: u64 = v7338 << 2 as u64;
    let mut v7340: u32 = v7301.wrapping_add(973727059u32);
    let mut v7341: u32 = v7340 & 255u32;
    let mut v7342: u32 = v7341 ^ 34u32;
    let mut v7343: u32 = v7342 << 1 as u64;
    let mut v7344: u32 = v7343 & 422u32;
    let mut v7345: u32 = v7342.wrapping_add(3956677075u32);
    let mut v7346: u32 = v7345.wrapping_sub(v7344);
    let mut v7347: u32 = v7346 ^ 1234590179u32;
    let mut v7348: u32 = v7347 << 1 as u64;
    let mut v7349: u32 = v7348 & 1073745970u32;
    let mut v7350: u32 = v7347.wrapping_add(1705019417u32);
    let mut v7351: u32 = v7350.wrapping_sub(v7349);
    let mut v7352: u64 = v7325
        .wrapping_add(17540375920999640992 as u64);
    let mut v7353: u64 = v7352.wrapping_add(v7339);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7353);
    let mut v7355: u32 = (v7340 as u64 >> 22 as u64)
        as u32;
    let mut v7356: u32 = v7355 & 1020u32;
    let mut v7357: u32 = v7356 ^ 232u32;
    let mut v7358: u64 = v7357 as u64;
    let mut v7359: u64 = v7353.wrapping_add(v7358);
    let mut v7360: u64 = temari_payload_read_sized::<4>(ctx, v7359);
    let mut v7361: u64 = v7360 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1276, v7361);
    let mut v7363: u32 = v7351 ^ 3353397336u32;
    let mut v7364: u64 = v7363 as u64;
    let mut v7365: u64 = v7338.wrapping_add(v7364);
    let mut v7366: u64 = v7365 << 2 as u64;
    let mut v7367: u64 = v7366.wrapping_add(v7352);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7367);
    let mut v7369: u64 = temari_payload_read_sized::<4>(ctx, v7367);
    let mut v7370: u64 = v7364 << 1 as u64;
    let mut v7371: u64 = v7370 & (1451212734 as u64);
    let mut v7372: u64 = v7364
        ^ (891714935254425632 as u64);
    let mut v7373: u32 = v7303 & 255u32;
    let mut v7374: u32 = v7373 ^ 164u32;
    let mut v7375: u32 = v7374 << 1 as u64;
    let mut v7376: u32 = v7375 & 500u32;
    let mut v7377: u32 = v7374.wrapping_add(4270812666u32);
    let mut v7378: u32 = v7377.wrapping_sub(v7376);
    let mut v7379: u32 = v7378 ^ 1577548466u32;
    let mut v7380: u32 = v7379 << 1 as u64;
    let mut v7381: u32 = v7380 & 16786250u32;
    let mut v7382: u32 = v7379.wrapping_add(2616594853u32);
    let mut v7383: u32 = v7382.wrapping_sub(v7381);
    let mut v7384: u32 = v7369 as u32;
    let mut v7385: u32 = (v7384 as u64 >> 16 as u64)
        as u32;
    let mut v7386: u32 = (v7384 as u64 >> 15 as u64)
        as u32;
    let mut v7387: u32 = v7386 & 28860u32;
    let mut v7388: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1411);
    let mut v7389: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549424 as u64);
    let mut v7390: u64 = temari_payload_read_sized::<4>(ctx, v7389);
    let mut v7391: u64 = v7390 ^ v7388;
    let mut v7392: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2035);
    let mut v7393: u64 = v7391 ^ v7392;
    let mut v7394: u64 = v7393 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1411, v7394);
    let mut v7396: u32 = v7393 as u32;
    let mut v7397: u32 = v7396 & 255u32;
    let mut v7398: u32 = v7397 ^ 118u32;
    let mut v7399: u32 = v7398 << 1 as u64;
    let mut v7400: u32 = v7399 & 186u32;
    let mut v7401: u32 = v7398.wrapping_add(2503150429u32);
    let mut v7402: u32 = v7401.wrapping_sub(v7400);
    let mut v7403: u32 = v7402 ^ 892563405u32;
    let mut v7404: u32 = v7403 << 1 as u64;
    let mut v7405: u32 = v7404 & 1073762530u32;
    let mut v7406: u32 = v7403.wrapping_add(936097905u32);
    let mut v7407: u32 = v7406.wrapping_sub(v7405);
    let mut v7408: u32 = v7383 ^ 998114947u32;
    let mut v7409: u64 = v7408 as u64;
    let mut v7410: u64 = v7364.wrapping_add(v7409);
    let mut v7411: u64 = v7410.wrapping_add(v7372);
    let mut v7412: u64 = v7411.wrapping_sub(v7371);
    let mut v7413: u64 = v7412 << 2 as u64;
    let mut v7414: u64 = v7409 << 1 as u64;
    let mut v7415: u64 = v7414 & (4288544764 as u64);
    let mut v7416: u64 = v7409
        ^ (3532629704977743873 as u64);
    let mut v7417: u64 = v7416.wrapping_sub(v7415);
    let mut v7418: u64 = v7353
        .wrapping_add(14879884332691849088 as u64);
    let mut v7419: u64 = v7418.wrapping_add(v7413);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7419);
    let mut v7421: u32 = v7407 ^ 2546719773u32;
    let mut v7422: u64 = v7421 as u64;
    let mut v7423: u64 = v7417.wrapping_add(v7422);
    let mut v7424: u64 = v7423 << 2 as u64;
    let mut v7425: u32 = v7384 << 16 as u64;
    let mut v7426: u32 = v7384 << 17 as u64;
    let mut v7427: u32 = v7426 & 1181483008u32;
    let mut v7428: u32 = v7425.wrapping_add(590747758u32);
    let mut v7429: u32 = v7428.wrapping_sub(v7427);
    let mut v7430: u32 = v7429 ^ v7335;
    let mut v7431: u32 = v7385.wrapping_add(1038235742u32);
    let mut v7432: u32 = v7431.wrapping_sub(v7387);
    let mut v7433: u32 = v7430 ^ v7432;
    let mut v7434: u32 = (v7340 as u64 >> 8 as u64)
        as u32;
    let mut v7435: u32 = v7434 & 255u32;
    let mut v7436: u64 = v7320 ^ (970214034 as u64);
    let mut v7437: u32 = v7436 as u32;
    let mut v7438: u32 = v7437 & 255u32;
    let mut v7439: u32 = v7438 ^ 165u32;
    let mut v7440: u32 = v7439 << 1 as u64;
    let mut v7441: u32 = v7440 & 236u32;
    let mut v7442: u32 = v7439.wrapping_add(728598902u32);
    let mut v7443: u32 = v7442.wrapping_sub(v7441);
    let mut v7444: u32 = v7443 ^ 259381366u32;
    let mut v7445: u32 = v7444 << 1 as u64;
    let mut v7446: u32 = v7445 & 1075840542u32;
    let mut v7447: u32 = v7444.wrapping_add(2062811919u32);
    let mut v7448: u32 = v7447.wrapping_sub(v7446);
    let mut v7449: u64 = v7422
        ^ (90283101200861217 as u64);
    let mut v7450: u32 = v7421 << 1 as u64;
    let mut v7451: u32 = v7450 & 1600614332u32;
    let mut v7452: u64 = v7451 as u64;
    let mut v7453: u64 = temari_payload_read_sized::<4>(ctx, v7419);
    let mut v7454: u32 = v7453 as u32;
    let mut v7455: u64 = v7419
        .wrapping_add(4316225253798576124 as u64);
    let mut v7456: u64 = v7455.wrapping_add(v7424);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7456);
    let mut v7458: u32 = v7448 ^ 1592545899u32;
    let mut v7459: u64 = v7458 as u64;
    let mut v7460: u64 = v7449.wrapping_add(v7459);
    let mut v7461: u64 = v7460.wrapping_sub(v7452);
    let mut v7462: u64 = v7461 << 2 as u64;
    let mut v7463: u32 = (v7340 as u64 >> 16 as u64)
        as u32;
    let mut v7464: u32 = v7463 & 255u32;
    let mut v7465: u32 = v7464 ^ 10u32;
    let mut v7466: u32 = v7465 << 1 as u64;
    let mut v7467: u32 = v7466 & 492u32;
    let mut v7468: u32 = v7465.wrapping_add(2053235702u32);
    let mut v7469: u32 = v7468.wrapping_sub(v7467);
    let mut v7470: u32 = v7469 ^ 707012343u32;
    let mut v7471: u32 = v7470 << 1 as u64;
    let mut v7472: u32 = v7471 & 537507406u32;
    let mut v7473: u32 = v7470.wrapping_add(974969639u32);
    let mut v7474: u32 = v7473.wrapping_sub(v7472);
    let mut v7475: u64 = v7459
        ^ (4683956656020580 as u64);
    let mut v7476: u32 = v7458 << 1 as u64;
    let mut v7477: u32 = v7476 & 918538038u32;
    let mut v7478: u64 = v7477 as u64;
    let mut v7479: u64 = v7475.wrapping_sub(v7478);
    let mut v7480: u64 = temari_payload_read_sized::<4>(ctx, v7456);
    let mut v7481: u32 = v7480 as u32;
    let mut v7482: u64 = v7456
        .wrapping_add(18085611668906106748 as u64);
    let mut v7483: u64 = v7482.wrapping_add(v7462);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7483);
    let mut v7485: u32 = v7474 ^ 1784225317u32;
    let mut v7486: u64 = v7485 as u64;
    let mut v7487: u64 = v7479.wrapping_add(v7486);
    let mut v7488: u64 = v7487 << 2 as u64;
    let mut v7489: u32 = v7435 ^ 137u32;
    let mut v7490: u32 = v7489 << 1 as u64;
    let mut v7491: u32 = v7490 & 454u32;
    let mut v7492: u32 = v7489.wrapping_add(338757859u32);
    let mut v7493: u32 = v7492.wrapping_sub(v7491);
    let mut v7494: u32 = v7493 ^ 74287331u32;
    let mut v7495: u32 = v7494 << 1 as u64;
    let mut v7496: u32 = v7495 & 3217420u32;
    let mut v7497: u32 = v7494.wrapping_add(26848262u32);
    let mut v7498: u32 = v7497.wrapping_sub(v7496);
    let mut v7499: u64 = v7486 << 1 as u64;
    let mut v7500: u64 = v7499 & (1744695534 as u64);
    let mut v7501: u64 = v7486
        ^ (146507799667476360 as u64);
    let mut v7502: u64 = temari_payload_read_sized::<4>(ctx, v7483);
    let mut v7503: u32 = v7502 as u32;
    let mut v7504: u64 = v7488
        .wrapping_add(18428008247085469296 as u64);
    let mut v7505: u64 = v7504.wrapping_add(v7483);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7505);
    let mut v7507: u32 = v7498 ^ 298134634u32;
    let mut v7508: u64 = v7507 as u64;
    let mut v7509: u64 = v7501.wrapping_add(v7508);
    let mut v7510: u64 = v7509.wrapping_sub(v7500);
    let mut v7511: u64 = v7510 << 2 as u64;
    let mut v7512: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7454 as u64
    } else {
        (v7454 as u64)
            << (16 as u64 & 31 as u64)
            | v7454 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7513: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549552 as u64);
    let mut v7514: u64 = temari_payload_read_sized::<4>(ctx, v7513);
    let mut v7515: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1985);
    let mut v7516: u64 = v7515 ^ v7514;
    let mut v7517: u32 = v7516 as u32;
    let mut v7518: u32 = v7512 ^ v7517;
    let mut v7519: u64 = temari_payload_read_sized::<4>(ctx, v7505);
    let mut v7520: u32 = v7519 as u32;
    let mut v7521: u32 = v7518 ^ v7520;
    let mut v7522: u64 = v7508 << 1 as u64;
    let mut v7523: u64 = v7522 & (1928329542 as u64);
    let mut v7524: u64 = v7508
        ^ (576624030963467100 as u64);
    let mut v7525: u64 = v7511
        .wrapping_add(17860712875039646176 as u64);
    let mut v7526: u64 = v7525.wrapping_add(v7505);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7526);
    let mut v7528: u32 = (v7437 as u64 >> 8 as u64)
        as u32;
    let mut v7529: u32 = v7528 & 255u32;
    let mut v7530: u32 = v7529 ^ 182u32;
    let mut v7531: u32 = v7530 << 1 as u64;
    let mut v7532: u32 = v7531 & 222u32;
    let mut v7533: u32 = v7530.wrapping_add(1754896495u32);
    let mut v7534: u32 = v7533.wrapping_sub(v7532);
    let mut v7535: u32 = v7534 ^ 676712559u32;
    let mut v7536: u32 = v7535 << 1 as u64;
    let mut v7537: u32 = v7536 & 16811680u32;
    let mut v7538: u32 = v7535.wrapping_add(76772176u32);
    let mut v7539: u32 = v7538.wrapping_sub(v7537);
    let mut v7540: u32 = v7539 ^ 1147091958u32;
    let mut v7541: u64 = v7540 as u64;
    let mut v7542: u64 = v7524.wrapping_add(v7541);
    let mut v7543: u64 = v7542.wrapping_sub(v7523);
    let mut v7544: u64 = v7543 << 2 as u64;
    let mut v7545: u64 = v7541
        ^ (76570816607683079 as u64);
    let mut v7546: u32 = v7540 << 1 as u64;
    let mut v7547: u32 = v7546 & 2011167728u32;
    let mut v7548: u64 = v7547 as u64;
    let mut v7549: u64 = temari_payload_read_sized::<4>(ctx, v7526);
    let mut v7550: u32 = v7549 as u32;
    let mut v7551: u64 = v7544
        .wrapping_add(16140247949855683216 as u64);
    let mut v7552: u64 = v7551.wrapping_add(v7526);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7552);
    let mut v7554: u64 = v7436 >> 16 as u64;
    let mut v7555: u64 = v7554 & (255 as u64);
    let mut v7556: u64 = v7555 ^ (40 as u64);
    let mut v7557: u64 = v7436 >> 15 as u64;
    let mut v7558: u64 = v7557 & (288 as u64);
    let mut v7559: u64 = v7556.wrapping_sub(v7558);
    let mut v7560: u64 = v7559
        .wrapping_add(182672 as u64);
    let mut v7561: u64 = v7560 ^ (5360049 as u64);
    let mut v7562: u64 = v7561 << 1 as u64;
    let mut v7563: u64 = v7562 & (8391926 as u64);
    let mut v7564: u64 = v7561.wrapping_sub(v7563);
    let mut v7565: u64 = v7564
        .wrapping_add(910182011 as u64);
    let mut v7566: u64 = temari_payload_read_sized::<4>(ctx, v7552);
    let mut v7567: u32 = v7566 as u32;
    let mut v7568: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7567 as u64
    } else {
        (v7567 as u64)
            << (24 as u64 & 31 as u64)
            | v7567 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7569: u32 = v7433 ^ v7568;
    let mut v7570: u64 = v7569 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v710, v7570);
    let mut v7572: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v7573: u32 = v7572 as u32;
    let mut v7574: u32 = (v7573 as u64 >> 8 as u64)
        as u32;
    let mut v7575: u32 = v7574 & 255u32;
    let mut v7576: u32 = v7575 ^ 72u32;
    let mut v7577: u32 = v7576 << 1 as u64;
    let mut v7578: u32 = v7577 & 204u32;
    let mut v7579: u32 = v7576.wrapping_add(1479114598u32);
    let mut v7580: u32 = v7579.wrapping_sub(v7578);
    let mut v7581: u32 = v7580 ^ 275382022u32;
    let mut v7582: u32 = v7581 << 1 as u64;
    let mut v7583: u32 = v7582 & 2155921904u32;
    let mut v7584: u32 = v7581.wrapping_add(1406951672u32);
    let mut v7585: u32 = v7584.wrapping_sub(v7583);
    let mut v7586: u64 = v7565 ^ (907232817 as u64);
    let mut v7587: u64 = v7545.wrapping_add(v7586);
    let mut v7588: u64 = v7587.wrapping_sub(v7548);
    let mut v7589: u64 = v7588 << 2 as u64;
    let mut v7590: u64 = v7586 << 1 as u64;
    let mut v7591: u64 = v7590 & (7779367902 as u64);
    let mut v7592: u64 = v7565
        ^ (1163214033730102305 as u64);
    let mut v7593: u64 = v7592.wrapping_sub(v7591);
    let mut v7594: u64 = v7589
        .wrapping_add(18140460807278819300 as u64);
    let mut v7595: u64 = v7594.wrapping_add(v7552);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7595);
    let mut v7597: u32 = v7585 ^ 463266042u32;
    let mut v7598: u64 = v7597 as u64;
    let mut v7599: u64 = v7593.wrapping_add(v7598);
    let mut v7600: u64 = v7599 << 2 as u64;
    let mut v7601: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7481 as u64
    } else {
        (v7481 as u64)
            << (16 as u64 & 31 as u64)
            | v7481 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7602: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549264 as u64);
    let mut v7603: u64 = temari_payload_read_sized::<4>(ctx, v7602);
    let mut v7604: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1983);
    let mut v7605: u64 = v7604 ^ v7603;
    let mut v7606: u32 = v7605 as u32;
    let mut v7607: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7550 as u64
    } else {
        (v7550 as u64)
            << (24 as u64 & 31 as u64)
            | v7550 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7608: u64 = temari_payload_read_sized::<4>(ctx, v7595);
    let mut v7609: u32 = v7608 as u32;
    let mut v7610: u64 = v7598 << 1 as u64;
    let mut v7611: u64 = v7610 & (3757019118 as u64);
    let mut v7612: u64 = v7598
        ^ (10629116613638152 as u64);
    let mut v7613: u64 = v7595
        .wrapping_add(13793887940270585792 as u64);
    let mut v7614: u64 = v7613.wrapping_add(v7600);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7614);
    let mut v7616: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1411);
    let mut v7617: u32 = v7616 as u32;
    let mut v7618: u32 = (v7617 as u64 >> 16 as u64)
        as u32;
    let mut v7619: u32 = v7618 & 255u32;
    let mut v7620: u32 = v7619 ^ 243u32;
    let mut v7621: u32 = v7620 << 1 as u64;
    let mut v7622: u32 = v7621 & 162u32;
    let mut v7623: u32 = v7620.wrapping_add(12112465u32);
    let mut v7624: u32 = v7623.wrapping_sub(v7622);
    let mut v7625: u32 = v7624 ^ 7910003u32;
    let mut v7626: u32 = v7625 << 1 as u64;
    let mut v7627: u32 = v7626 & 25166396u32;
    let mut v7628: u32 = v7625.wrapping_add(601752862u32);
    let mut v7629: u32 = v7628.wrapping_sub(v7627);
    let mut v7630: u32 = (v7617 as u64 >> 24 as u64)
        as u32;
    let mut v7631: u32 = v7630 ^ 70u32;
    let mut v7632: u64 = v7631 as u64;
    let mut v7633: u64 = v7612.wrapping_add(v7632);
    let mut v7634: u64 = v7633.wrapping_sub(v7611);
    let mut v7635: u64 = v7634 << 2 as u64;
    let mut v7636: u64 = v7632
        ^ (1306044175501788260 as u64);
    let mut v7637: u32 = v7631 << 1 as u64;
    let mut v7638: u32 = v7637 & 310u32;
    let mut v7639: u64 = v7638 as u64;
    let mut v7640: u64 = v7636.wrapping_sub(v7639);
    let mut v7641: u64 = temari_payload_read_sized::<4>(ctx, v7614);
    let mut v7642: u32 = v7641 as u32;
    let mut v7643: u64 = v7614
        .wrapping_add(18404227607254999008 as u64);
    let mut v7644: u64 = v7643.wrapping_add(v7635);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7644);
    let mut v7646: u32 = v7629 ^ 589194654u32;
    let mut v7647: u64 = v7646 as u64;
    let mut v7648: u64 = v7640.wrapping_add(v7647);
    let mut v7649: u64 = v7648 << 2 as u64;
    let mut v7650: u64 = v7647 << 1 as u64;
    let mut v7651: u64 = v7650 & (3355139644 as u64);
    let mut v7652: u64 = v7647
        ^ (292874713737351393 as u64);
    let mut v7653: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1276);
    let mut v7654: u32 = v7653 as u32;
    let mut v7655: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7654 as u64
    } else {
        (v7654 as u64)
            << (8 as u64 & 31 as u64)
            | v7654 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7656: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549704 as u64);
    let mut v7657: u64 = temari_payload_read_sized::<4>(ctx, v7656);
    let mut v7658: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1991);
    let mut v7659: u64 = v7658 ^ v7657;
    let mut v7660: u32 = v7659 as u32;
    let mut v7661: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7503 as u64
    } else {
        (v7503 as u64)
            << (16 as u64 & 31 as u64)
            | v7503 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7662: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7642 as u64
    } else {
        (v7642 as u64)
            << (24 as u64 & 31 as u64)
            | v7642 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7663: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v7664: u64 = temari_payload_read_sized::<4>(ctx, v7644);
    let mut v7665: u32 = v7664 as u32;
    let mut v7666: u64 = v7644
        .wrapping_add(13222567371702398576 as u64);
    let mut v7667: u64 = v7666.wrapping_add(v7649);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7667);
    let mut v7669: u64 = temari_payload_read_sized::<4>(ctx, v7667);
    let mut v7670: u32 = v7669 as u32;
    let mut v7671: u32 = v7662 ^ v7661;
    let mut v7672: u32 = v7671 ^ v7655;
    let mut v7673: u32 = v7672 ^ v7660;
    let mut v7674: u32 = v7673 ^ v7670;
    let mut v7675: u64 = v7674 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1010, v7675);
    let mut v7677: u32 = v7663 as u32;
    let mut v7678: u32 = (v7677 as u64 >> 24 as u64)
        as u32;
    let mut v7679: u32 = v7678 ^ 119u32;
    let mut v7680: u64 = v7679 as u64;
    let mut v7681: u64 = v7652.wrapping_add(v7680);
    let mut v7682: u64 = v7681.wrapping_sub(v7651);
    let mut v7683: u64 = v7682 << 2 as u64;
    let mut v7684: u64 = v7680
        ^ (2067506409198858250 as u64);
    let mut v7685: u32 = v7679 << 1 as u64;
    let mut v7686: u32 = v7685 & 490u32;
    let mut v7687: u64 = v7686 as u64;
    let mut v7688: u64 = v7684.wrapping_sub(v7687);
    let mut v7689: u64 = v7667
        .wrapping_add(17275245218760146044 as u64);
    let mut v7690: u64 = v7689.wrapping_add(v7683);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7690);
    let mut v7692: u32 = (v7617 as u64 >> 8 as u64)
        as u32;
    let mut v7693: u32 = v7692 & 255u32;
    let mut v7694: u32 = v7693 ^ 57u32;
    let mut v7695: u32 = v7694 << 1 as u64;
    let mut v7696: u32 = v7695 & 414u32;
    let mut v7697: u32 = v7694.wrapping_add(1821755599u32);
    let mut v7698: u32 = v7697.wrapping_sub(v7696);
    let mut v7699: u32 = v7698 ^ 746982095u32;
    let mut v7700: u32 = v7699 << 1 as u64;
    let mut v7701: u32 = v7700 & 231052u32;
    let mut v7702: u32 = v7699.wrapping_add(659149638u32);
    let mut v7703: u32 = v7702.wrapping_sub(v7701);
    let mut v7704: u32 = v7703 ^ 1733955935u32;
    let mut v7705: u64 = v7704 as u64;
    let mut v7706: u64 = v7688.wrapping_add(v7705);
    let mut v7707: u64 = v7706 << 2 as u64;
    let mut v7708: u64 = v7705 << 1 as u64;
    let mut v7709: u64 = v7708 & (1811415036 as u64);
    let mut v7710: u64 = v7705
        ^ (1153074449634033665 as u64);
    let mut v7711: u64 = temari_payload_read_sized::<4>(ctx, v7690);
    let mut v7712: u32 = v7711 as u32;
    let mut v7713: u64 = v7707
        .wrapping_add(10176718436914118616 as u64);
    let mut v7714: u64 = v7713.wrapping_add(v7690);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7714);
    let mut v7716: u32 = v7320 as u32;
    let mut v7717: u32 = (v7716 as u64 >> 24 as u64)
        as u32;
    let mut v7718: u32 = v7717 ^ 69u32;
    let mut v7719: u64 = v7718 as u64;
    let mut v7720: u64 = v7710.wrapping_add(v7719);
    let mut v7721: u64 = v7720.wrapping_sub(v7709);
    let mut v7722: u64 = v7721 << 2 as u64;
    let mut v7723: u64 = temari_payload_read_sized::<4>(ctx, v7714);
    let mut v7724: u32 = v7723 as u32;
    let mut v7725: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7724 as u64
    } else {
        (v7724 as u64)
            << (24 as u64 & 31 as u64)
            | v7724 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7726: u32 = v7521 ^ v7725;
    let mut v7727: u64 = v7719
        ^ (48169632503436608 as u64);
    let mut v7728: u32 = v7718 << 1 as u64;
    let mut v7729: u32 = v7728 & 382u32;
    let mut v7730: u64 = v7729 as u64;
    let mut v7731: u64 = v7727.wrapping_sub(v7730);
    let mut v7732: u64 = v7722
        .wrapping_add(13834446275173416956 as u64);
    let mut v7733: u64 = v7732.wrapping_add(v7714);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7733);
    let mut v7735: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v7736: u32 = v7735 as u32;
    let mut v7737: u32 = (v7736 as u64 >> 16 as u64)
        as u32;
    let mut v7738: u32 = v7737 & 255u32;
    let mut v7739: u32 = v7738 ^ 159u32;
    let mut v7740: u32 = v7739 << 1 as u64;
    let mut v7741: u32 = v7740 & 404u32;
    let mut v7742: u32 = v7739.wrapping_add(2272101834u32);
    let mut v7743: u32 = v7742.wrapping_sub(v7741);
    let mut v7744: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7665 as u64
    } else {
        (v7665 as u64)
            << (8 as u64 & 31 as u64)
            | v7665 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7745: u32 = v7743 ^ 1173982540u32;
    let mut v7746: u32 = v7745 << 1 as u64;
    let mut v7747: u32 = v7746 & 2214600278u32;
    let mut v7748: u32 = v7745.wrapping_add(3808562987u32);
    let mut v7749: u32 = v7748.wrapping_sub(v7747);
    let mut v7750: u64 = temari_payload_read_sized::<4>(ctx, (*s).v710);
    let mut v7751: u32 = v7750 as u32;
    let mut v7752: u32 = v7744 ^ v7751;
    let mut v7753: u64 = v7752 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v710, v7753);
    let mut v7755: u32 = (v7752 as u64 >> 8 as u64)
        as u32;
    let mut v7756: u32 = v7755 & 255u32;
    let mut v7757: u32 = v7752 & 255u32;
    let mut v7758: u64 = temari_payload_read_sized::<4>(ctx, v7733);
    let mut v7759: u32 = v7758 as u32;
    let mut v7760: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7759 as u64
    } else {
        (v7759 as u64)
            << (8 as u64 & 31 as u64)
            | v7759 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7761: u32 = v7726 ^ v7760;
    let mut v7762: u64 = v7761 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1411, v7762);
    let mut v7764: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7712 as u64
    } else {
        (v7712 as u64)
            << (8 as u64 & 31 as u64)
            | v7712 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7765: u32 = v7607 ^ v7601;
    let mut v7766: u32 = v7765 ^ v7606;
    let mut v7767: u32 = v7766 ^ v7609;
    let mut v7768: u32 = v7767 ^ v7764;
    let mut v7769: u64 = v7768 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v925, v7769);
    let mut v7771: u32 = v7749 ^ 563480443u32;
    let mut v7772: u64 = v7771 as u64;
    let mut v7773: u64 = v7731.wrapping_add(v7772);
    let mut v7774: u64 = v7773 << 2 as u64;
    let mut v7775: u64 = v7772 << 1 as u64;
    let mut v7776: u64 = v7775 & (4139515358 as u64);
    let mut v7777: u64 = v7772
        ^ (23821851501396240 as u64);
    let mut v7778: u64 = v7777.wrapping_sub(v7776);
    let mut v7779: u64 = v7733
        .wrapping_add(18254065543695805184 as u64);
    let mut v7780: u64 = v7779.wrapping_add(v7774);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7780);
    let mut v7782: u64 = v7778 << 2 as u64;
    let mut v7783: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549848 as u64);
    let mut v7784: u64 = temari_payload_read_sized::<4>(ctx, v7783);
    let mut v7785: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1944);
    let mut v7786: u64 = v7785 ^ v7784;
    let mut v7787: u64 = temari_payload_read_sized::<4>(ctx, v7780);
    let mut v7788: u64 = v7786 ^ v7787;
    let mut v7789: u32 = v7788 as u32;
    let mut v7790: u32 = (v7768 as u64 >> 8 as u64)
        as u32;
    let mut v7791: u32 = v7790 & 255u32;
    let mut v7792: u32 = v7791 ^ 139u32;
    let mut v7793: u32 = v7792 << 1 as u64;
    let mut v7794: u32 = v7793 & 402u32;
    let mut v7795: u32 = v7792.wrapping_add(4656841u32);
    let mut v7796: u32 = v7795.wrapping_sub(v7794);
    let mut v7797: u32 = v7796 ^ 1813569u32;
    let mut v7798: u32 = v7797 << 1 as u64;
    let mut v7799: u32 = v7798 & 1573108u32;
    let mut v7800: u32 = v7797.wrapping_add(1378819194u32);
    let mut v7801: u32 = v7800.wrapping_sub(v7799);
    let mut v7802: u32 = v7756 ^ 185u32;
    let mut v7803: u32 = v7802 << 1 as u64;
    let mut v7804: u32 = v7803 & 112u32;
    let mut v7805: u32 = v7802.wrapping_add(1687109432u32);
    let mut v7806: u32 = v7805.wrapping_sub(v7804);
    let mut v7807: u32 = v7806 ^ 3178184024u32;
    let mut v7808: u32 = v7807 << 1 as u64;
    let mut v7809: u32 = v7808 & 813705860u32;
    let mut v7810: u32 = v7807.wrapping_add(2554991938u32);
    let mut v7811: u32 = v7810.wrapping_sub(v7809);
    let mut v7812: u64 = v7780
        .wrapping_add(18351456667703966656 as u64);
    let mut v7813: u64 = v7812.wrapping_add(v7782);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7813);
    let mut v7815: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v7816: u64 = v7815 >> 6 as u64;
    let mut v7817: u64 = v7816 & (1020 as u64);
    let mut v7818: u64 = v7817 ^ (752 as u64);
    let mut v7819: u64 = v7813.wrapping_add(v7818);
    let mut v7820: u64 = temari_payload_read_sized::<4>(ctx, v7819);
    let mut v7821: u32 = v7820 as u32;
    let mut v7822: u32 = v7801 ^ 1383317000u32;
    let mut v7823: u64 = v7822 as u64;
    let mut v7824: u64 = v7778.wrapping_add(v7823);
    let mut v7825: u64 = v7824 << 2 as u64;
    let mut v7826: u64 = v7825.wrapping_add(v7812);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7826);
    let mut v7828: u64 = temari_payload_read_sized::<4>(ctx, v7826);
    let mut v7829: u32 = v7828 as u32;
    let mut v7830: u64 = v7823
        ^ (784801167110320389 as u64);
    let mut v7831: u32 = v7822 << 1 as u64;
    let mut v7832: u32 = v7831 & 1042783732u32;
    let mut v7833: u64 = v7832 as u64;
    let mut v7834: u32 = v7811 ^ 1101666250u32;
    let mut v7835: u64 = v7834 as u64;
    let mut v7836: u64 = v7830.wrapping_add(v7823);
    let mut v7837: u64 = v7836.wrapping_sub(v7833);
    let mut v7838: u64 = v7837.wrapping_add(v7835);
    let mut v7839: u64 = v7838 << 2 as u64;
    let mut v7840: u64 = v7835 << 1 as u64;
    let mut v7841: u64 = v7840 & (1610575732 as u64);
    let mut v7842: u64 = v7835
        ^ (2327272578080589893 as u64);
    let mut v7843: u64 = v7842.wrapping_sub(v7841);
    let mut v7844: u64 = v7839
        .wrapping_add(15307539405268270060 as u64);
    let mut v7845: u64 = v7844.wrapping_add(v7813);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7845);
    let mut v7847: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1411);
    let mut v7848: u32 = v7847 as u32;
    let mut v7849: u32 = (v7848 as u64 >> 16 as u64)
        as u32;
    let mut v7850: u32 = v7849 & 255u32;
    let mut v7851: u32 = v7850 ^ 215u32;
    let mut v7852: u32 = v7851 << 1 as u64;
    let mut v7853: u32 = v7852 & 182u32;
    let mut v7854: u32 = v7851.wrapping_add(526624091u32);
    let mut v7855: u32 = v7854.wrapping_sub(v7853);
    let mut v7856: u32 = v7855 ^ 745122179u32;
    let mut v7857: u32 = v7856 << 1 as u64;
    let mut v7858: u32 = v7857 & 538181640u32;
    let mut v7859: u32 = v7856.wrapping_add(417013764u32);
    let mut v7860: u32 = v7859.wrapping_sub(v7858);
    let mut v7861: u64 = temari_payload_read_sized::<4>(ctx, v7845);
    let mut v7862: u32 = v7861 as u32;
    let mut v7863: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7862 as u64
    } else {
        (v7862 as u64)
            << (24 as u64 & 31 as u64)
            | v7862 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7864: u32 = v7863 ^ v7789;
    let mut v7865: u32 = v7860 ^ 735128580u32;
    let mut v7866: u64 = v7865 as u64;
    let mut v7867: u64 = v7843.wrapping_add(v7866);
    let mut v7868: u64 = v7867 << 2 as u64;
    let mut v7869: u64 = v7866 << 1 as u64;
    let mut v7870: u64 = v7869 & (4292853726 as u64);
    let mut v7871: u64 = v7866
        ^ (443754371756335120 as u64);
    let mut v7872: u64 = v7845
        .wrapping_add(9137653761387192044 as u64);
    let mut v7873: u64 = v7872.wrapping_add(v7868);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7873);
    let mut v7875: u32 = v7757 ^ 38u32;
    let mut v7876: u32 = v7875 << 1 as u64;
    let mut v7877: u32 = v7876 & 74u32;
    let mut v7878: u32 = v7875.wrapping_add(71053861u32);
    let mut v7879: u32 = v7878.wrapping_sub(v7877);
    let mut v7880: u32 = v7879 ^ 196375081u32;
    let mut v7881: u32 = v7880 << 1 as u64;
    let mut v7882: u32 = v7881 & 118489488u32;
    let mut v7883: u32 = v7880.wrapping_add(63518920u32);
    let mut v7884: u32 = v7883.wrapping_sub(v7882);
    let mut v7885: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7821 as u64
    } else {
        (v7821 as u64)
            << (24 as u64 & 31 as u64)
            | v7821 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7886: u64 = temari_payload_read_sized::<4>(ctx, v7873);
    let mut v7887: u32 = v7886 as u32;
    let mut v7888: u32 = v7885 & v7887;
    let mut v7889: u32 = v7888 << 1 as u64;
    let mut v7890: u32 = v7889 & 1537911328u32;
    let mut v7891: u32 = v7888.wrapping_sub(v7890);
    let mut v7892: u32 = v7885.wrapping_add(v7887);
    let mut v7893: u32 = v7891 << 1 as u64;
    let mut v7894: u32 = v7893.wrapping_add(3685394976u32);
    let mut v7895: u32 = v7894 ^ 609572318u32;
    let mut v7896: u32 = v7895.wrapping_add(2u32);
    let mut v7897: u32 = v7896 ^ 3824922367u32;
    let mut v7898: u32 = v7892.wrapping_add(v7897);
    let mut v7899: u32 = v7896 << 1 as u64;
    let mut v7900: u32 = v7899 & 3354877436u32;
    let mut v7901: u32 = v7898.wrapping_add(v7900);
    let mut v7902: u32 = v7901 << 1 as u64;
    let mut v7903: u32 = v7902.wrapping_add(940089858u32);
    let mut v7904: u32 = v7903 & 3499738618u32;
    let mut v7905: u64 = temari_payload_read_sized::<1>(ctx, (*s).v1411);
    let mut v7906: u32 = v7905 as u32;
    let mut v7907: u32 = v7906 & 255u32;
    let mut v7908: u32 = v7907 ^ 53u32;
    let mut v7909: u32 = v7908 << 1 as u64;
    let mut v7910: u32 = v7909 & 252u32;
    let mut v7911: u32 = v7908.wrapping_add(2072746878u32);
    let mut v7912: u32 = v7911.wrapping_sub(v7910);
    let mut v7913: u32 = v7912 ^ 430377820u32;
    let mut v7914: u32 = v7913 << 1 as u64;
    let mut v7915: u32 = v7914 & 72356630u32;
    let mut v7916: u32 = v7913.wrapping_add(527067531u32);
    let mut v7917: u32 = v7916.wrapping_sub(v7915);
    let mut v7918: u32 = v7884 ^ 205617353u32;
    let mut v7919: u64 = v7918 as u64;
    let mut v7920: u64 = v7871.wrapping_add(v7919);
    let mut v7921: u64 = v7920.wrapping_sub(v7870);
    let mut v7922: u64 = v7921 << 2 as u64;
    let mut v7923: u64 = v7919 << 1 as u64;
    let mut v7924: u64 = v7923 & (4260292282 as u64);
    let mut v7925: u64 = v7919
        ^ (32691366929140898 as u64);
    let mut v7926: u64 = v7925.wrapping_sub(v7924);
    let mut v7927: u64 = v7873
        .wrapping_add(16671726586684211136 as u64);
    let mut v7928: u64 = v7927.wrapping_add(v7922);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7928);
    let mut v7930: u32 = v7917 ^ 2101803266u32;
    let mut v7931: u64 = v7930 as u64;
    let mut v7932: u64 = v7926.wrapping_add(v7931);
    let mut v7933: u64 = v7932 << 2 as u64;
    let mut v7934: u64 = temari_payload_read_sized::<1>(ctx, (*s).v1010);
    let mut v7935: u32 = v7934 as u32;
    let mut v7936: u32 = v7935 & 255u32;
    let mut v7937: u32 = v7936 ^ 149u32;
    let mut v7938: u32 = v7937 << 1 as u64;
    let mut v7939: u32 = v7938 & 178u32;
    let mut v7940: u32 = v7937.wrapping_add(1560061017u32);
    let mut v7941: u32 = v7940.wrapping_sub(v7939);
    let mut v7942: u32 = v7941 ^ 1018467865u32;
    let mut v7943: u32 = v7942 << 1 as u64;
    let mut v7944: u32 = v7943 & 1060392u32;
    let mut v7945: u32 = v7942.wrapping_add(128704276u32);
    let mut v7946: u32 = v7945.wrapping_sub(v7944);
    let mut v7947: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v7829 as u64
    } else {
        (v7829 as u64)
            << (24 as u64 & 31 as u64)
            | v7829 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7948: u64 = temari_payload_read_sized::<4>(ctx, v7928);
    let mut v7949: u64 = v7948 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1276, v7949);
    let mut v7951: u64 = v7933
        .wrapping_add(18315978605992988024 as u64);
    let mut v7952: u64 = v7951.wrapping_add(v7928);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7952);
    let mut v7954: u64 = temari_payload_read_sized::<4>(ctx, v7952);
    let mut v7955: u32 = v7954 as u32;
    let mut v7956: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7955 as u64
    } else {
        (v7955 as u64)
            << (16 as u64 & 31 as u64)
            | v7955 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7957: u32 = v7956 ^ v7947;
    let mut v7958: u64 = v7931 << 1 as u64;
    let mut v7959: u64 = v7958 & (3682596724 as u64);
    let mut v7960: u64 = v7931
        ^ (2377918230103589957 as u64);
    let mut v7961: u64 = v7960.wrapping_sub(v7959);
    let mut v7962: u32 = v7946 ^ 1742990740u32;
    let mut v7963: u64 = v7962 as u64;
    let mut v7964: u64 = v7961.wrapping_add(v7963);
    let mut v7965: u64 = v7964 << 2 as u64;
    let mut v7966: u64 = v7963 << 1 as u64;
    let mut v7967: u64 = v7966 & (2008023038 as u64);
    let mut v7968: u64 = v7963
        ^ (2613253726905303040 as u64);
    let mut v7969: u64 = v7952
        .wrapping_add(8935071153295191788 as u64);
    let mut v7970: u64 = v7969.wrapping_add(v7965);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7970);
    let mut v7972: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1411);
    let mut v7973: u32 = v7972 as u32;
    let mut v7974: u32 = (v7973 as u64 >> 24 as u64)
        as u32;
    let mut v7975: u32 = v7974 ^ 111u32;
    let mut v7976: u64 = v7975 as u64;
    let mut v7977: u64 = v7968.wrapping_add(v7976);
    let mut v7978: u64 = v7977.wrapping_sub(v7967);
    let mut v7979: u64 = v7978 << 2 as u64;
    let mut v7980: u64 = v7976
        ^ (1155182376469414160 as u64);
    let mut v7981: u32 = v7975 << 1 as u64;
    let mut v7982: u32 = v7981 & 478u32;
    let mut v7983: u64 = v7982 as u64;
    let mut v7984: u64 = v7980.wrapping_sub(v7983);
    let mut v7985: u64 = temari_payload_read_sized::<4>(ctx, v7970);
    let mut v7986: u32 = v7985 as u32;
    let mut v7987: u64 = v7970
        .wrapping_add(7993729166088339456 as u64);
    let mut v7988: u64 = v7987.wrapping_add(v7979);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v7988);
    let mut v7990: u64 = temari_payload_read_sized::<4>(ctx, (*s).v710);
    let mut v7991: u32 = v7990 as u32;
    let mut v7992: u32 = (v7991 as u64 >> 16 as u64)
        as u32;
    let mut v7993: u32 = v7992 & 255u32;
    let mut v7994: u32 = v7993 ^ 76u32;
    let mut v7995: u32 = v7994 << 1 as u64;
    let mut v7996: u32 = v7995 & 314u32;
    let mut v7997: u32 = v7994.wrapping_add(2198899101u32);
    let mut v7998: u32 = v7997.wrapping_sub(v7996);
    let mut v7999: u32 = v7998 ^ 36823549u32;
    let mut v8000: u32 = v7999 << 1 as u64;
    let mut v8001: u32 = v8000 & 33607320u32;
    let mut v8002: u32 = v7999.wrapping_add(2869589836u32);
    let mut v8003: u32 = v8002.wrapping_sub(v8001);
    let mut v8004: u32 = v8003 ^ 707469260u32;
    let mut v8005: u64 = v8004 as u64;
    let mut v8006: u64 = v7984.wrapping_add(v8005);
    let mut v8007: u64 = v8006 << 2 as u64;
    let mut v8008: u64 = v8005 << 1 as u64;
    let mut v8009: u64 = v8008 & (4293360108 as u64);
    let mut v8010: u64 = v8005
        ^ (3233668228480516873 as u64);
    let mut v8011: u64 = temari_payload_read_sized::<4>(ctx, v7988);
    let mut v8012: u32 = v8011 as u32;
    let mut v8013: u64 = v7988
        .wrapping_add(13826014567831894976 as u64);
    let mut v8014: u64 = v8013.wrapping_add(v8007);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8014);
    let mut v8016: u64 = temari_payload_read_sized::<4>(ctx, v8014);
    let mut v8017: u32 = v8016 as u32;
    let mut v8018: u32 = v7957 ^ v8017;
    let mut v8019: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8012 as u64
    } else {
        (v8012 as u64)
            << (8 as u64 & 31 as u64)
            | v8012 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8020: u32 = v7864 ^ v8019;
    let mut v8021: u32 = (v7752 as u64 >> 24 as u64)
        as u32;
    let mut v8022: u32 = v8021 ^ 34u32;
    let mut v8023: u64 = v8022 as u64;
    let mut v8024: u64 = v8010.wrapping_add(v8023);
    let mut v8025: u64 = v8024.wrapping_sub(v8009);
    let mut v8026: u64 = v8025 << 2 as u64;
    let mut v8027: u64 = v8023
        ^ (3541663311854569244 as u64);
    let mut v8028: u32 = v8022 << 1 as u64;
    let mut v8029: u32 = v8028 & 454u32;
    let mut v8030: u64 = v8029 as u64;
    let mut v8031: u64 = v8027.wrapping_sub(v8030);
    let mut v8032: u64 = v8014
        .wrapping_add(5512071159787484124 as u64);
    let mut v8033: u64 = v8032.wrapping_add(v8026);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8033);
    let mut v8035: u64 = temari_payload_read_sized::<4>(ctx, (*s).v925);
    let mut v8036: u32 = v8035 as u32;
    let mut v8037: u32 = v8036 & 255u32;
    let mut v8038: u32 = v8037 ^ 76u32;
    let mut v8039: u32 = v8038 << 1 as u64;
    let mut v8040: u32 = v8039 & 350u32;
    let mut v8041: u32 = v8038.wrapping_add(947143855u32);
    let mut v8042: u32 = v8041.wrapping_sub(v8040);
    let mut v8043: u32 = v8042 ^ 208945806u32;
    let mut v8044: u32 = v8043 << 1 as u64;
    let mut v8045: u32 = v8044 & 536874994u32;
    let mut v8046: u32 = v8043.wrapping_add(421048313u32);
    let mut v8047: u32 = v8046.wrapping_sub(v8045);
    let mut v8048: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1411);
    let mut v8049: u32 = v8048 as u32;
    let mut v8050: u32 = (v8049 as u64 >> 8 as u64)
        as u32;
    let mut v8051: u32 = v8050 & 255u32;
    let mut v8052: u32 = v8051 ^ 175u32;
    let mut v8053: u32 = v8052 << 1 as u64;
    let mut v8054: u32 = v8053 & 178u32;
    let mut v8055: u32 = v8052.wrapping_add(20010329u32);
    let mut v8056: u32 = v8055.wrapping_sub(v8054);
    let mut v8057: u32 = v8056 ^ 36952924u32;
    let mut v8058: u32 = v8057 << 1 as u64;
    let mut v8059: u32 = v8058 & 267216u32;
    let mut v8060: u32 = v8057.wrapping_add(7473640u32);
    let mut v8061: u32 = v8060.wrapping_sub(v8059);
    let mut v8062: u32 = v8047 ^ 756591097u32;
    let mut v8063: u64 = v8062 as u64;
    let mut v8064: u64 = v8031.wrapping_add(v8063);
    let mut v8065: u64 = v8064 << 2 as u64;
    let mut v8066: u64 = v8063
        ^ (324858203340810241 as u64);
    let mut v8067: u32 = v8062 << 1 as u64;
    let mut v8068: u32 = v8067 & 1459597308u32;
    let mut v8069: u64 = v8068 as u64;
    let mut v8070: u64 = v8066.wrapping_sub(v8069);
    let mut v8071: u64 = temari_payload_read_sized::<4>(ctx, v8033);
    let mut v8072: u32 = v8071 as u32;
    let mut v8073: u64 = v8033
        .wrapping_add(4280090826291274640 as u64);
    let mut v8074: u64 = v8073.wrapping_add(v8065);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8074);
    let mut v8076: u32 = v8061 ^ 57706464u32;
    let mut v8077: u64 = v8076 as u64;
    let mut v8078: u64 = v8070.wrapping_add(v8077);
    let mut v8079: u64 = v8078 << 2 as u64;
    let mut v8080: u64 = v8077 << 1 as u64;
    let mut v8081: u64 = v8080 & (4133485478 as u64);
    let mut v8082: u64 = v8077
        ^ (2389265267186205228 as u64);
    let mut v8083: u32 = (v8036 as u64 >> 24 as u64)
        as u32;
    let mut v8084: u64 = temari_payload_read_sized::<4>(ctx, v8074);
    let mut v8085: u32 = v8084 as u32;
    let mut v8086: u64 = v8074
        .wrapping_add(17147311260346310652 as u64);
    let mut v8087: u64 = v8086.wrapping_add(v8079);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8087);
    let mut v8089: u32 = v8083 ^ 25u32;
    let mut v8090: u64 = v8089 as u64;
    let mut v8091: u64 = v8082.wrapping_add(v8090);
    let mut v8092: u64 = v8091.wrapping_sub(v8081);
    let mut v8093: u64 = v8092 << 2 as u64;
    let mut v8094: u32 = (v8036 as u64 >> 16 as u64)
        as u32;
    let mut v8095: u32 = v8094 & 255u32;
    let mut v8096: u32 = v8095 ^ 110u32;
    let mut v8097: u32 = v8096 << 1 as u64;
    let mut v8098: u32 = v8097 & 132u32;
    let mut v8099: u32 = v8096.wrapping_add(12202306u32);
    let mut v8100: u32 = v8099.wrapping_sub(v8098);
    let mut v8101: u32 = v8100 ^ 3289379u32;
    let mut v8102: u32 = v8101 << 1 as u64;
    let mut v8103: u32 = v8102 & 17840552u32;
    let mut v8104: u32 = v8101.wrapping_add(899333332u32);
    let mut v8105: u32 = v8104.wrapping_sub(v8103);
    let mut v8106: u64 = v8090
        ^ (408575774605533320 as u64);
    let mut v8107: u32 = v8089 << 1 as u64;
    let mut v8108: u32 = v8107 & 238u32;
    let mut v8109: u64 = v8108 as u64;
    let mut v8110: u64 = v8106.wrapping_sub(v8109);
    let mut v8111: u64 = temari_payload_read_sized::<4>(ctx, v8087);
    let mut v8112: u32 = v8111 as u32;
    let mut v8113: u64 = v8087
        .wrapping_add(8889683004964730704 as u64);
    let mut v8114: u64 = v8113.wrapping_add(v8093);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8114);
    let mut v8116: u32 = v8105 ^ 890420420u32;
    let mut v8117: u64 = v8116 as u64;
    let mut v8118: u64 = v8110.wrapping_add(v8117);
    let mut v8119: u64 = v8118 << 2 as u64;
    let mut v8120: u64 = v8117 << 1 as u64;
    let mut v8121: u64 = v8120 & (1541406622 as u64);
    let mut v8122: u64 = v8117
        ^ (1531227190397501488 as u64);
    let mut v8123: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v8124: u32 = v8123 as u32;
    let mut v8125: u32 = (v8124 as u64 >> 24 as u64)
        as u32;
    let mut v8126: u64 = temari_payload_read_sized::<4>(ctx, v8114);
    let mut v8127: u32 = v8126 as u32;
    let mut v8128: u64 = v8119
        .wrapping_add(16812440975287418336 as u64);
    let mut v8129: u64 = v8128.wrapping_add(v8114);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8129);
    let mut v8131: u32 = v8125 ^ 102u32;
    let mut v8132: u64 = v8131 as u64;
    let mut v8133: u64 = v8122.wrapping_add(v8132);
    let mut v8134: u64 = v8133.wrapping_sub(v8121);
    let mut v8135: u64 = v8134 << 2 as u64;
    let mut v8136: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7986 as u64
    } else {
        (v7986 as u64)
            << (16 as u64 & 31 as u64)
            | v7986 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8137: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549496 as u64);
    let mut v8138: u64 = temari_payload_read_sized::<4>(ctx, v8137);
    let mut v8139: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1952);
    let mut v8140: u64 = v8139 ^ v8138;
    let mut v8141: u32 = v8140 as u32;
    let mut v8142: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8072 as u64
    } else {
        (v8072 as u64)
            << (8 as u64 & 31 as u64)
            | v8072 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8143: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8112 as u64
    } else {
        (v8112 as u64)
            << (24 as u64 & 31 as u64)
            | v8112 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8144: u64 = temari_payload_read_sized::<4>(ctx, v8129);
    let mut v8145: u32 = v8144 as u32;
    let mut v8146: u32 = v8142 ^ v8136;
    let mut v8147: u32 = v8146 ^ v8143;
    let mut v8148: u32 = v8147 ^ v8141;
    let mut v8149: u32 = v8148 ^ v8145;
    let mut v8150: u64 = v8149 as u64;
    let mut v8151: u64 = v8132
        ^ (1130439970408706 as u64);
    let mut v8152: u32 = v8131 << 1 as u64;
    let mut v8153: u32 = v8152 & 506u32;
    let mut v8154: u64 = v8153 as u64;
    let mut v8155: u64 = v8151.wrapping_sub(v8154);
    let mut v8156: u64 = v8135
        .wrapping_add(12321835312119545664 as u64);
    let mut v8157: u64 = v8156.wrapping_add(v8129);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8157);
    let mut v8159: u32 = (v8149 as u64 >> 16 as u64)
        as u32;
    let mut v8160: u32 = v8159 & 255u32;
    let mut v8161: u32 = v8160 ^ 235u32;
    let mut v8162: u32 = v8161 << 1 as u64;
    let mut v8163: u32 = v8162 & 384u32;
    let mut v8164: u32 = v8161.wrapping_add(1343575744u32);
    let mut v8165: u32 = v8164.wrapping_sub(v8163);
    let mut v8166: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v8085 as u64
    } else {
        (v8085 as u64)
            << (16 as u64 & 31 as u64)
            | v8085 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8167: u32 = v8165 ^ 337245842u32;
    let mut v8168: u32 = v8167 << 1 as u64;
    let mut v8169: u32 = v8168 & 135284538u32;
    let mut v8170: u32 = v8167.wrapping_add(1046035357u32);
    let mut v8171: u32 = v8170.wrapping_sub(v8169);
    let mut v8172: u64 = temari_payload_read_sized::<4>(ctx, v8157);
    let mut v8173: u32 = v8172 as u32;
    let mut v8174: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8173 as u64
    } else {
        (v8173 as u64)
            << (8 as u64 & 31 as u64)
            | v8173 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8175: u32 = v8018 ^ v8174;
    let mut v8176: u32 = v8020 ^ v8166;
    let mut v8177: u64 = v8176 as u64;
    let mut v8178: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1276);
    let mut v8179: u32 = v8178 as u32;
    let mut v8180: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v8179 as u64
    } else {
        (v8179 as u64)
            << (16 as u64 & 31 as u64)
            | v8179 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8181: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549672 as u64);
    let mut v8182: u64 = temari_payload_read_sized::<4>(ctx, v8181);
    let mut v8183: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1955);
    let mut v8184: u64 = v8183 ^ v8182;
    let mut v8185: u32 = v8184 as u32;
    let mut v8186: u32 = v7901.wrapping_add(2219914238u32);
    let mut v8187: u32 = v8186.wrapping_sub(v7904);
    let mut v8188: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8127 as u64
    } else {
        (v8127 as u64)
            << (8 as u64 & 31 as u64)
            | v8127 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8189: u32 = v8188 ^ v8187;
    let mut v8190: u32 = v8189 ^ v8180;
    let mut v8191: u32 = v8190 ^ v8185;
    let mut v8192: u64 = v8191 as u64;
    let mut v8193: u32 = v8175 & 2147483648u32;
    let mut v8194: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1946);
    let mut v8195: u32 = v8194 as u32;
    let mut v8196: u32 = v8195 ^ 824144228u32;
    let mut v8197: u32 = v8196 << 1 as u64;
    let mut v8198: u32 = v8197 & 2998243972u32;
    let mut v8199: u32 = v8175 & 2147483647u32;
    let mut v8200: u32 = v8199 ^ 955717063u32;
    let mut v8201: u32 = v8200 << 1 as u64;
    let mut v8202: u32 = v8201 & 434623732u32;
    let mut v8203: u32 = v8200.wrapping_add(217311866u32);
    let mut v8204: u32 = v8203.wrapping_sub(v8202);
    let mut v8205: u32 = v8204 ^ 2222127929u32;
    let mut v8206: u32 = v8205 << 1 as u64;
    let mut v8207: u32 = v8206 & 1022222994u32;
    let mut v8208: u32 = v8205.wrapping_add(511111497u32);
    let mut v8209: u32 = v8208.wrapping_sub(v8207);
    temari_payload_write_sized::<8>(ctx, (*s).v1010, v8150);
    let mut v8211: u32 = (v8149 as u64 >> 8 as u64)
        as u32;
    let mut v8212: u32 = v8211 & 255u32;
    let mut v8213: u64 = v8212 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v925, v8213);
    let mut v8215: u32 = v8193 | 1499121986u32;
    let mut v8216: u32 = v8215.wrapping_add(v8196);
    let mut v8217: u32 = v8216.wrapping_sub(v8198);
    let mut v8218: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549648 as u64);
    let mut v8219: u64 = temari_payload_read_sized::<4>(ctx, v8218);
    let mut v8220: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549416 as u64);
    let mut v8221: u64 = temari_payload_read_sized::<4>(ctx, v8220);
    let mut v8222: u64 = v8221 ^ v8219;
    let mut v8223: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6162);
    let mut v8224: u64 = v8222 ^ v8223;
    let mut v8225: u32 = v8224 as u32;
    let mut v8226: u32 = v8217 ^ v8225;
    let mut v8227: u32 = v8226 ^ v8209;
    let mut v8228: u32 = v8171 ^ 2052430617u32;
    let mut v8229: u64 = v8228 as u64;
    let mut v8230: u64 = v8155.wrapping_add(v8229);
    let mut v8231: u64 = v8230 << 2 as u64;
    let mut v8232: u64 = v8229 << 1 as u64;
    let mut v8233: u64 = v8232 & (1608656378 as u64);
    let mut v8234: u64 = v8229
        ^ (4503704049741058 as u64);
    let mut v8235: u64 = v8234.wrapping_sub(v8233);
    let mut v8236: u64 = v8157
        .wrapping_add(18442222313827916792 as u64);
    let mut v8237: u64 = v8236.wrapping_add(v8231);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8237);
    let mut v8239: u64 = v8235 << 2 as u64;
    let mut v8240: u64 = temari_payload_read_sized::<4>(ctx, v8237);
    let mut v8241: u64 = v8240 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1411, v8241);
    let mut v8243: u64 = v8237
        .wrapping_add(18428729257510587384 as u64);
    let mut v8244: u64 = v8243.wrapping_add(v8239);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8244);
    let mut v8246: u32 = (v8191 as u64 >> 24 as u64)
        as u32;
    let mut v8247: u32 = v8149 << 2 as u64;
    let mut v8248: u32 = v8247 & 1020u32;
    let mut v8249: u32 = v8248 ^ 44u32;
    let mut v8250: u64 = v8249 as u64;
    let mut v8251: u64 = v8244.wrapping_add(v8250);
    let mut v8252: u64 = temari_payload_read_sized::<4>(ctx, v8251);
    let mut v8253: u32 = v8252 as u32;
    let mut v8254: u32 = v8246 ^ 58u32;
    let mut v8255: u64 = v8254 as u64;
    let mut v8256: u64 = v8235.wrapping_add(v8255);
    let mut v8257: u64 = v8256 << 2 as u64;
    let mut v8258: u64 = v8257.wrapping_add(v8243);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8258);
    let mut v8260: u64 = temari_payload_read_sized::<4>(ctx, v8258);
    let mut v8261: u32 = v8260 as u32;
    let mut v8262: u64 = v8255
        ^ (1155252772059217933 as u64);
    let mut v8263: u32 = v8254 << 1 as u64;
    let mut v8264: u32 = v8263 & 484u32;
    let mut v8265: u64 = v8264 as u64;
    let mut v8266: u32 = (v8176 as u64 >> 24 as u64)
        as u32;
    let mut v8267: u32 = v8266 ^ 124u32;
    let mut v8268: u64 = v8267 as u64;
    let mut v8269: u64 = v8255.wrapping_add(v8268);
    let mut v8270: u64 = v8269.wrapping_add(v8262);
    let mut v8271: u64 = v8270.wrapping_sub(v8265);
    let mut v8272: u64 = v8271 << 2 as u64;
    let mut v8273: u64 = v8268
        ^ (82481824423019778 as u64);
    let mut v8274: u32 = v8267 << 1 as u64;
    let mut v8275: u32 = v8274 & 506u32;
    let mut v8276: u64 = v8275 as u64;
    let mut v8277: u64 = v8273.wrapping_sub(v8276);
    let mut v8278: u64 = v8272
        .wrapping_add(13825732985472679884 as u64);
    let mut v8279: u64 = v8278.wrapping_add(v8244);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8279);
    let mut v8281: u32 = (v8191 as u64 >> 16 as u64)
        as u32;
    let mut v8282: u32 = v8281 & 255u32;
    let mut v8283: u32 = v8282 ^ 207u32;
    let mut v8284: u32 = v8283 << 1 as u64;
    let mut v8285: u32 = v8284 & 104u32;
    let mut v8286: u32 = v8283.wrapping_add(4285316148u32);
    let mut v8287: u32 = v8286.wrapping_sub(v8285);
    let mut v8288: u32 = v8287 ^ 2137046260u32;
    let mut v8289: u32 = v8288 << 1 as u64;
    let mut v8290: u32 = v8289 & 1052268u32;
    let mut v8291: u32 = v8288.wrapping_add(3623405366u32);
    let mut v8292: u32 = v8291.wrapping_sub(v8290);
    let mut v8293: u32 = v8292 ^ 1475659578u32;
    let mut v8294: u64 = v8293 as u64;
    let mut v8295: u64 = v8277.wrapping_add(v8294);
    let mut v8296: u64 = v8295 << 2 as u64;
    let mut v8297: u64 = v8294 << 1 as u64;
    let mut v8298: u64 = v8297 & (2885054414 as u64);
    let mut v8299: u64 = v8294
        ^ (602655938935310360 as u64);
    let mut v8300: u64 = v8299.wrapping_sub(v8298);
    let mut v8301: u64 = temari_payload_read_sized::<4>(ctx, v8279);
    let mut v8302: u32 = v8301 as u32;
    let mut v8303: u64 = v8279
        .wrapping_add(18116816776017472504 as u64);
    let mut v8304: u64 = v8303.wrapping_add(v8296);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8304);
    let mut v8306: u64 = v8300 << 2 as u64;
    let mut v8307: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549280 as u64);
    let mut v8308: u64 = temari_payload_read_sized::<4>(ctx, v8307);
    let mut v8309: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1913);
    let mut v8310: u64 = v8309 ^ v8308;
    let mut v8311: u64 = temari_payload_read_sized::<4>(ctx, v8304);
    let mut v8312: u64 = v8310 ^ v8311;
    let mut v8313: u32 = v8312 as u32;
    let mut v8314: u32 = (v8176 as u64 >> 16 as u64)
        as u32;
    let mut v8315: u32 = v8314 & 255u32;
    let mut v8316: u32 = v8315 ^ 84u32;
    temari_payload_write_sized::<4>(ctx, (*s).v710, v8177);
    let mut v8318: u32 = (v8176 as u64 >> 15 as u64)
        as u32;
    let mut v8319: u32 = v8318 & 66u32;
    let mut v8320: u32 = v8316.wrapping_sub(v8319);
    let mut v8321: u32 = v8320.wrapping_add(1510945u32);
    let mut v8322: u32 = v8321 ^ 5193927u32;
    let mut v8323: u32 = v8322 << 1 as u64;
    let mut v8324: u32 = v8323 & 11535874u32;
    let mut v8325: u32 = v8322.wrapping_add(349766401u32);
    let mut v8326: u32 = v8325.wrapping_sub(v8324);
    let mut v8327: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1010);
    let mut v8328: u64 = v8304
        .wrapping_add(16036120317968310176 as u64);
    let mut v8329: u64 = v8328.wrapping_add(v8306);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8329);
    let mut v8331: u64 = v8327 >> 22 as u64;
    let mut v8332: u64 = v8331 & (1020 as u64);
    let mut v8333: u64 = v8332 ^ (164 as u64);
    let mut v8334: u64 = v8333.wrapping_add(v8329);
    let mut v8335: u64 = temari_payload_read_sized::<4>(ctx, v8334);
    let mut v8336: u32 = v8335 as u32;
    let mut v8337: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8336 as u64
    } else {
        (v8336 as u64)
            << (8 as u64 & 31 as u64)
            | v8336 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8338: u32 = v8337 ^ v8313;
    let mut v8339: u32 = (v8176 as u64 >> 8 as u64)
        as u32;
    let mut v8340: u32 = v8339 & 255u32;
    let mut v8341: u32 = v8340 ^ 111u32;
    let mut v8342: u32 = v8341 << 1 as u64;
    let mut v8343: u32 = v8342 & 336u32;
    let mut v8344: u32 = v8341.wrapping_add(386562472u32);
    let mut v8345: u32 = v8344.wrapping_sub(v8343);
    let mut v8346: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v8253 as u64
    } else {
        (v8253 as u64)
            << (16 as u64 & 31 as u64)
            | v8253 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8347: u32 = v8345 ^ 2405497224u32;
    let mut v8348: u32 = v8347 << 1 as u64;
    let mut v8349: u32 = v8348 & 806355010u32;
    let mut v8350: u32 = v8347.wrapping_add(3197968417u32);
    let mut v8351: u32 = v8350.wrapping_sub(v8349);
    let mut v8352: u32 = v8326 ^ 344018201u32;
    let mut v8353: u64 = v8352 as u64;
    let mut v8354: u64 = v8353 << 1 as u64;
    let mut v8355: u64 = v8354 & (1509351402 as u64);
    let mut v8356: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549440 as u64);
    let mut v8357: u64 = temari_payload_read_sized::<4>(ctx, v8356);
    let mut v8358: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549360 as u64);
    let mut v8359: u64 = temari_payload_read_sized::<4>(ctx, v8358);
    let mut v8360: u64 = v8359 ^ v8357;
    let mut v8361: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550488 as u64);
    let mut v8362: u64 = temari_payload_read_sized::<4>(ctx, v8361);
    let mut v8363: u64 = v8360 ^ v8362;
    let mut v8364: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1918);
    let mut v8365: u64 = v8363 ^ v8364;
    let mut v8366: u32 = v8365 as u32;
    let mut v8367: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8261 as u64
    } else {
        (v8261 as u64)
            << (8 as u64 & 31 as u64)
            | v8261 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8368: u64 = v8300.wrapping_add(v8353);
    let mut v8369: u64 = v8368 << 2 as u64;
    let mut v8370: u64 = v8369.wrapping_add(v8328);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8370);
    let mut v8372: u64 = temari_payload_read_sized::<4>(ctx, v8370);
    let mut v8373: u32 = v8372 as u32;
    let mut v8374: u64 = v8353
        ^ (334032870861737994 as u64);
    let mut v8375: u32 = v8351 ^ 653762593u32;
    let mut v8376: u64 = v8375 as u64;
    let mut v8377: u64 = v8374.wrapping_add(v8353);
    let mut v8378: u64 = v8377.wrapping_add(v8376);
    let mut v8379: u64 = v8378.wrapping_sub(v8355);
    let mut v8380: u64 = v8379 << 2 as u64;
    let mut v8381: u64 = v8376
        ^ (1315069235437771297 as u64);
    let mut v8382: u32 = v8375 << 1 as u64;
    let mut v8383: u32 = v8382 & 1834994620u32;
    let mut v8384: u64 = v8383 as u64;
    let mut v8385: u64 = v8381.wrapping_sub(v8384);
    let mut v8386: u64 = v8380
        .wrapping_add(17110612590262599640 as u64);
    let mut v8387: u64 = v8386.wrapping_add(v8329);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8387);
    temari_payload_write_sized::<4>(ctx, (*s).v1276, v8192);
    let mut v8390: u32 = (v8191 as u64 >> 8 as u64)
        as u32;
    let mut v8391: u32 = v8390 & 255u32;
    let mut v8392: u32 = v8391 ^ 152u32;
    let mut v8393: u32 = (v8191 as u64 >> 7 as u64)
        as u32;
    let mut v8394: u32 = v8393 & 142u32;
    let mut v8395: u32 = v8392.wrapping_sub(v8394);
    let mut v8396: u32 = v8395.wrapping_add(175621191u32);
    let mut v8397: u32 = v8396 ^ 40330446u32;
    let mut v8398: u32 = v8397 << 1 as u64;
    let mut v8399: u32 = v8398 & 268453802u32;
    let mut v8400: u32 = v8397.wrapping_add(1038562261u32);
    let mut v8401: u32 = v8400.wrapping_sub(v8399);
    let mut v8402: u64 = temari_payload_read_sized::<4>(ctx, v8387);
    let mut v8403: u32 = v8402 as u32;
    let mut v8404: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8403 as u64
    } else {
        (v8403 as u64)
            << (24 as u64 & 31 as u64)
            | v8403 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8405: u32 = v8338 ^ v8404;
    let mut v8406: u32 = v8401 ^ 905417713u32;
    let mut v8407: u64 = v8406 as u64;
    let mut v8408: u64 = v8385.wrapping_add(v8407);
    let mut v8409: u64 = v8408 << 2 as u64;
    let mut v8410: u64 = v8407 << 1 as u64;
    let mut v8411: u64 = v8410 & (410247102 as u64);
    let mut v8412: u64 = v8407
        ^ (34094259791859744 as u64);
    let mut v8413: u64 = v8409
        .wrapping_add(13186467131958466428 as u64);
    let mut v8414: u64 = v8413.wrapping_add(v8387);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8414);
    let mut v8416: u32 = (v8227 as u64 >> 24 as u64)
        as u32;
    let mut v8417: u32 = v8416 ^ 208u32;
    let mut v8418: u64 = v8417 as u64;
    let mut v8419: u64 = v8412.wrapping_add(v8418);
    let mut v8420: u64 = v8419.wrapping_sub(v8411);
    let mut v8421: u64 = v8420 << 2 as u64;
    let mut v8422: u64 = v8418
        ^ (1166733569818406962 as u64);
    let mut v8423: u32 = v8417 << 1 as u64;
    let mut v8424: u32 = v8423 & 410u32;
    let mut v8425: u64 = v8424 as u64;
    let mut v8426: u64 = v8422.wrapping_sub(v8425);
    let mut v8427: u64 = temari_payload_read_sized::<4>(ctx, v8414);
    let mut v8428: u32 = v8427 as u32;
    let mut v8429: u64 = v8421
        .wrapping_add(18310367034542112640 as u64);
    let mut v8430: u64 = v8429.wrapping_add(v8414);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8430);
    let mut v8432: u64 = temari_payload_read_sized::<8>(ctx, (*s).v925);
    let mut v8433: u32 = v8432 as u32;
    let mut v8434: u32 = v8433 ^ 37u32;
    let mut v8435: u32 = v8434 << 1 as u64;
    let mut v8436: u32 = v8435 & 4294967194u32;
    let mut v8437: u32 = v8434.wrapping_add(1427490253u32);
    let mut v8438: u32 = v8437.wrapping_sub(v8436);
    let mut v8439: u32 = v8438 ^ 354244056u32;
    let mut v8440: u32 = v8439 << 1 as u64;
    let mut v8441: u32 = v8440 & 2147559196u32;
    let mut v8442: u32 = v8439.wrapping_add(1927410574u32);
    let mut v8443: u32 = v8442.wrapping_sub(v8441);
    let mut v8444: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8428 as u64
    } else {
        (v8428 as u64)
            << (24 as u64 & 31 as u64)
            | v8428 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8445: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1411);
    let mut v8446: u32 = v8445 as u32;
    let mut v8447: u32 = v8444 & v8446;
    let mut v8448: u32 = v8447 << 1 as u64;
    let mut v8449: u32 = v8448 & 654752920u32;
    let mut v8450: u32 = v8447.wrapping_sub(v8449);
    let mut v8451: u32 = v8450 << 1 as u64;
    let mut v8452: u32 = v8451.wrapping_add(2802236568u32);
    let mut v8453: u32 = v8452 ^ 1492730726u32;
    let mut v8454: u32 = v8453.wrapping_add(2u32);
    let mut v8455: u32 = v8454 ^ 2142039678u32;
    let mut v8456: u32 = v8454 << 1 as u64;
    let mut v8457: u32 = v8456 & 4284079356u32;
    let mut v8458: u32 = v8444.wrapping_add(2152927618u32);
    let mut v8459: u32 = v8458.wrapping_add(v8446);
    let mut v8460: u32 = v8459.wrapping_add(v8455);
    let mut v8461: u32 = v8460.wrapping_add(v8457);
    let mut v8462: u32 = v8461 << 1 as u64;
    let mut v8463: u32 = v8462 & 3797389466u32;
    let mut v8464: u32 = v8443 ^ 854156206u32;
    let mut v8465: u64 = v8464 as u64;
    let mut v8466: u64 = v8426.wrapping_add(v8465);
    let mut v8467: u64 = v8466 << 2 as u64;
    let mut v8468: u64 = v8465 << 1 as u64;
    let mut v8469: u64 = v8468 & (7951214558 as u64);
    let mut v8470: u64 = v8465
        ^ (298504818711399440 as u64);
    let mut v8471: u64 = temari_payload_read_sized::<4>(ctx, v8430);
    let mut v8472: u32 = v8471 as u32;
    let mut v8473: u64 = v8430
        .wrapping_add(13779809794435923768 as u64);
    let mut v8474: u64 = v8473.wrapping_add(v8467);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8474);
    let mut v8476: u32 = v8227 & 255u32;
    let mut v8477: u32 = v8476 ^ 20u32;
    let mut v8478: u32 = v8227 << 1 as u64;
    let mut v8479: u32 = v8478 & 400u32;
    let mut v8480: u32 = v8477.wrapping_sub(v8479);
    let mut v8481: u32 = v8480.wrapping_add(151789768u32);
    let mut v8482: u32 = v8481 ^ 60664264u32;
    let mut v8483: u32 = v8482 << 1 as u64;
    let mut v8484: u32 = v8483 & 16933726u32;
    let mut v8485: u32 = v8482.wrapping_add(95236527u32);
    let mut v8486: u32 = v8485.wrapping_sub(v8484);
    let mut v8487: u32 = v8486 ^ 255637546u32;
    let mut v8488: u64 = v8487 as u64;
    let mut v8489: u64 = v8470.wrapping_add(v8488);
    let mut v8490: u64 = v8489.wrapping_sub(v8469);
    let mut v8491: u64 = v8490 << 2 as u64;
    let mut v8492: u64 = v8488 << 1 as u64;
    let mut v8493: u64 = v8492 & (4224908982 as u64);
    let mut v8494: u64 = v8488
        ^ (2329492439210295460 as u64);
    let mut v8495: u64 = v8494.wrapping_sub(v8493);
    let mut v8496: u64 = temari_payload_read_sized::<4>(ctx, v8474);
    let mut v8497: u32 = v8496 as u32;
    let mut v8498: u64 = v8474
        .wrapping_add(17252724798863953856 as u64);
    let mut v8499: u64 = v8498.wrapping_add(v8491);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8499);
    let mut v8501: u32 = (v8227 as u64 >> 16 as u64)
        as u32;
    let mut v8502: u32 = v8501 & 255u32;
    let mut v8503: u32 = v8502 ^ 31u32;
    let mut v8504: u32 = v8503 << 1 as u64;
    let mut v8505: u32 = v8504 & 220u32;
    let mut v8506: u32 = v8503.wrapping_add(1148857198u32);
    let mut v8507: u32 = v8506.wrapping_sub(v8505);
    let mut v8508: u32 = v8507 ^ 242746350u32;
    let mut v8509: u32 = v8508 << 1 as u64;
    let mut v8510: u32 = v8509 & 2147746758u32;
    let mut v8511: u32 = v8508.wrapping_add(1158300131u32);
    let mut v8512: u32 = v8511.wrapping_sub(v8510);
    let mut v8513: u32 = v8512 ^ 252209570u32;
    let mut v8514: u64 = v8513 as u64;
    let mut v8515: u64 = v8495.wrapping_add(v8514);
    let mut v8516: u64 = v8515 << 2 as u64;
    let mut v8517: u64 = v8514
        ^ (52539117455026592 as u64);
    let mut v8518: u32 = v8513 << 1 as u64;
    let mut v8519: u32 = v8518 & 1854909630u32;
    let mut v8520: u64 = v8519 as u64;
    let mut v8521: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8302 as u64
    } else {
        (v8302 as u64)
            << (8 as u64 & 31 as u64)
            | v8302 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8522: u32 = (v8227 as u64 >> 8 as u64)
        as u32;
    let mut v8523: u32 = v8522 & 255u32;
    let mut v8524: u32 = v8523 ^ 42u32;
    let mut v8525: u32 = (v8227 as u64 >> 7 as u64)
        as u32;
    let mut v8526: u32 = v8525 & 266u32;
    let mut v8527: u64 = temari_payload_read_sized::<4>(ctx, v8499);
    let mut v8528: u64 = v8527 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1411, v8528);
    let mut v8530: u64 = v8516
        .wrapping_add(9128774316868369776 as u64);
    let mut v8531: u64 = v8530.wrapping_add(v8499);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8531);
    let mut v8533: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8497 as u64
    } else {
        (v8497 as u64)
            << (24 as u64 & 31 as u64)
            | v8497 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8534: u32 = v8524.wrapping_sub(v8526);
    let mut v8535: u32 = v8534.wrapping_add(490313605u32);
    let mut v8536: u32 = v8535 ^ 759775061u32;
    let mut v8537: u32 = v8536 << 1 as u64;
    let mut v8538: u32 = v8537 & 547439208u32;
    let mut v8539: u32 = v8536.wrapping_add(450732340u32);
    let mut v8540: u32 = v8539.wrapping_sub(v8538);
    let mut v8541: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549368 as u64);
    let mut v8542: u64 = temari_payload_read_sized::<4>(ctx, v8541);
    let mut v8543: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549384 as u64);
    let mut v8544: u64 = temari_payload_read_sized::<4>(ctx, v8543);
    let mut v8545: u64 = v8544 ^ v8542;
    let mut v8546: u64 = temari_payload_read_sized::<4>(ctx, v8361);
    let mut v8547: u64 = v8545 ^ v8546;
    let mut v8548: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1906);
    let mut v8549: u64 = v8547 ^ v8548;
    let mut v8550: u32 = v8549 as u32;
    let mut v8551: u64 = temari_payload_read_sized::<4>(ctx, v8531);
    let mut v8552: u32 = v8551 as u32;
    let mut v8553: u64 = temari_payload_read_sized::<1>(ctx, (*s).v710);
    let mut v8554: u32 = v8553 as u32;
    let mut v8555: u32 = v8554 & 255u32;
    let mut v8556: u32 = v8555 ^ 170u32;
    let mut v8557: u32 = v8556 << 1 as u64;
    let mut v8558: u32 = v8557 & 36u32;
    let mut v8559: u32 = v8556.wrapping_add(59543058u32);
    let mut v8560: u32 = v8559.wrapping_sub(v8558);
    let mut v8561: u32 = v8560 ^ 25855621u32;
    let mut v8562: u32 = v8561 << 1 as u64;
    let mut v8563: u32 = v8562 & 67108886u32;
    let mut v8564: u32 = v8561.wrapping_add(979391499u32);
    let mut v8565: u32 = v8564.wrapping_sub(v8563);
    let mut v8566: u32 = v8540 ^ 715983129u32;
    let mut v8567: u64 = v8566 as u64;
    let mut v8568: u64 = v8517.wrapping_add(v8567);
    let mut v8569: u64 = v8568.wrapping_sub(v8520);
    let mut v8570: u64 = v8569 << 2 as u64;
    let mut v8571: u64 = v8567
        ^ (579557538750595872 as u64);
    let mut v8572: u32 = v8566 << 1 as u64;
    let mut v8573: u32 = v8572 & 1874721214u32;
    let mut v8574: u64 = v8573 as u64;
    let mut v8575: u64 = v8571.wrapping_sub(v8574);
    let mut v8576: u64 = v8570
        .wrapping_add(18236587603889445248 as u64);
    let mut v8577: u64 = v8576.wrapping_add(v8531);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8577);
    let mut v8579: u32 = v8565 ^ 946232323u32;
    let mut v8580: u64 = v8579 as u64;
    let mut v8581: u64 = v8575.wrapping_add(v8580);
    let mut v8582: u64 = v8581 << 2 as u64;
    let mut v8583: u64 = v8580 << 1 as u64;
    let mut v8584: u64 = v8583 & (4278116062 as u64);
    let mut v8585: u64 = v8580
        ^ (748662020026437776 as u64);
    let mut v8586: u64 = v8585.wrapping_sub(v8584);
    let mut v8587: u64 = temari_payload_read_sized::<4>(ctx, v8577);
    let mut v8588: u32 = v8587 as u32;
    let mut v8589: u64 = v8577
        .wrapping_add(16128513918707168128 as u64);
    let mut v8590: u64 = v8589.wrapping_add(v8582);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8590);
    let mut v8592: u64 = temari_payload_read_sized::<1>(ctx, (*s).v1276);
    let mut v8593: u32 = v8592 as u32;
    let mut v8594: u32 = v8593 & 255u32;
    let mut v8595: u32 = v8594 ^ 159u32;
    let mut v8596: u32 = v8595 << 1 as u64;
    let mut v8597: u32 = v8596 & 34u32;
    let mut v8598: u32 = v8595.wrapping_add(612150033u32);
    let mut v8599: u32 = v8598.wrapping_sub(v8597);
    let mut v8600: u32 = v8599 ^ 339143505u32;
    let mut v8601: u32 = v8600 << 1 as u64;
    let mut v8602: u32 = v8601 & 537140564u32;
    let mut v8603: u32 = v8600.wrapping_add(532098730u32);
    let mut v8604: u32 = v8603.wrapping_sub(v8602);
    let mut v8605: u32 = v8604 ^ 805138052u32;
    let mut v8606: u64 = v8605 as u64;
    let mut v8607: u64 = v8586.wrapping_add(v8606);
    let mut v8608: u64 = v8607 << 2 as u64;
    let mut v8609: u64 = v8606 << 1 as u64;
    let mut v8610: u64 = v8609 & (4021272062 as u64);
    let mut v8611: u64 = v8606
        ^ (146639666910077184 as u64);
    let mut v8612: u64 = v8611.wrapping_sub(v8610);
    let mut v8613: u64 = temari_payload_read_sized::<4>(ctx, v8590);
    let mut v8614: u32 = v8613 as u32;
    let mut v8615: u64 = v8590
        .wrapping_add(15452095993603800512 as u64);
    let mut v8616: u64 = v8615.wrapping_add(v8608);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8616);
    let mut v8618: u64 = v8612 << 2 as u64;
    let mut v8619: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v8472 as u64
    } else {
        (v8472 as u64)
            << (8 as u64 & 31 as u64)
            | v8472 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8620: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549240 as u64);
    let mut v8621: u64 = temari_payload_read_sized::<4>(ctx, v8620);
    let mut v8622: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1040);
    let mut v8623: u64 = v8622 ^ v8621;
    let mut v8624: u32 = v8623 as u32;
    let mut v8625: u32 = v8461.wrapping_add(1898694733u32);
    let mut v8626: u32 = v8625.wrapping_sub(v8463);
    let mut v8627: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v8614 as u64
    } else {
        (v8614 as u64)
            << (16 as u64 & 31 as u64)
            | v8614 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8628: u32 = v8626 ^ v8619;
    let mut v8629: u32 = v8628 ^ v8627;
    (*s).v8630 = v8629 ^ v8624;
    let mut v8631: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v8588 as u64
    } else {
        (v8588 as u64)
            << (24 as u64 & 31 as u64)
            | v8588 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8632: u32 = ((*s).v8630 as u64 >> 8 as u64)
        as u32;
    let mut v8633: u32 = v8632 & 255u32;
    (*s).v8634 = (*s).v8630 & 255u32;
    let mut v8635: u64 = temari_payload_read_sized::<4>(ctx, v8616);
    let mut v8636: u32 = v8635 as u32;
    let mut v8637: u64 = v8616
        .wrapping_add(17860185406069242880 as u64);
    let mut v8638: u64 = v8637.wrapping_add(v8618);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v8638);
    let mut v8640: u32 = v8367 ^ v8346;
    let mut v8641: u32 = v8640 ^ v8366;
    let mut v8642: u32 = v8641 ^ v8373;
    (*s).v8643 = v8642 ^ v8631;
    (*s).v8644 = (*s).v8643 as u64;
    let mut v8645: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v8636 as u64
    } else {
        (v8636 as u64)
            << (16 as u64 & 31 as u64)
            | v8636 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8646: u32 = v8533 ^ v8521;
    let mut v8647: u32 = v8646 ^ v8550;
    let mut v8648: u32 = v8647 ^ v8552;
    (*s).v8649 = v8648 ^ v8645;
    let mut v8650: u32 = v8633 ^ 23u32;
    let mut v8651: u32 = v8650 << 1 as u64;
    let mut v8652: u32 = v8651 & 286u32;
    let mut v8653: u32 = v8650.wrapping_add(2474258831u32);
    let mut v8654: u32 = v8653.wrapping_sub(v8652);
    let mut v8655: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1411);
    let mut v8656: u32 = v8655 as u32;
    let mut v8657: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v8656 as u64
    } else {
        (v8656 as u64)
            << (16 as u64 & 31 as u64)
            | v8656 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8658: u32 = v8654 ^ 309997983u32;
    let mut v8659: u32 = v8658 << 1 as u64;
    let mut v8660: u32 = v8659 & 33566992u32;
    let mut v8661: u32 = v8658.wrapping_add(2747947144u32);
    let mut v8662: u32 = v8661.wrapping_sub(v8660);
    (*s).v8663 = v8405 ^ v8657;
    let mut v8664: u64 = (*s).v8663 as u64;
    let mut v8665: u32 = v8662 ^ 583686312u32;
    let mut v8666: u64 = v8665 as u64;
    let mut v8667: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6796);
    let mut v8668: u64 = v8666 << 2 as u64;
    let mut v8669: u64 = v8668.wrapping_add(v8667);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v8669);
    (*s).v8671 = temari_payload_read_sized::<4>(ctx, v8669);
    let mut v8672: u64 = v8666
        ^ (579003143447127553 as u64);
    let mut v8673: u32 = v8665 << 1 as u64;
    let mut v8674: u32 = v8673 & 1577038844u32;
    let mut v8675: u64 = v8674 as u64;
    let mut v8676: u64 = v8672.wrapping_add(v8666);
    (*s).v8677 = v8676.wrapping_sub(v8675);
    let mut v8678: u64 = (*s).v8677 << 2 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1411, v8664);
    (*s).v8680 = v8667
        .wrapping_add(16130731499921041404 as u64);
    (*s).v8681 = (*s).v8680.wrapping_add(v8678);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, (*s).v8681);
    let mut v8683: u32 = ((*s).v8649 as u64 >> 14 as u64)
        as u32;
    let mut v8684: u32 = v8683 & 1020u32;
    (*s).v8685 = v8684 ^ 260u32;
    return 6 as u32;
}

