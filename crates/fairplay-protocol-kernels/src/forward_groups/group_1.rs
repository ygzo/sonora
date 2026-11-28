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
pub(super) unsafe fn forward_block_5(mut s: *mut forward_state) -> u32 {
    let mut v5435: u32 = (*s).v5391 as u32;
    let mut v5436: u32 = ((v5435 as u64) << 1 as u64)
        as u32;
    let mut v5437: u32 = (v5436 as u64)
        .wrapping_add(30147872 as u64 as u64) as u32;
    let mut v5438: u32 = (v5437 as u64
        & 1681346736 as u64 as u64) as u32;
    let mut v5439: u32 = (v5435 as u64)
        .wrapping_add(3003230952 as u64 as u64) as u32;
    let mut v5440: u32 = (v5439 as u64).wrapping_sub(v5438 as u64)
        as u32;
    let mut v5441: u32 = (*s).v5347 as u32;
    let mut v5442: u32 = ((v5441 as u64) << 1 as u64)
        as u32;
    let mut v5443: u32 = (v5442 as u64)
        .wrapping_add(3875240230 as u64 as u64) as u32;
    let mut v5444: u32 = (v5443 as u64
        & 2313426178 as u64 as u64) as u32;
    let mut v5445: u32 = (v5441 as u64)
        .wrapping_add(3094333204 as u64 as u64) as u32;
    let mut v5446: u32 = (v5445 as u64).wrapping_sub(v5444 as u64)
        as u32;
    let mut v5447: u32 = (v5446 as u64
        ^ 1156713089 as u64 as u64) as u32;
    let mut v5448: u32 = (*s).v5301 as u32;
    let mut v5449: u32 = ((v5448 as u64) << 1 as u64)
        as u32;
    let mut v5450: u32 = (v5449 as u64)
        .wrapping_add(230483558 as u64 as u64) as u32;
    let mut v5451: u32 = (v5450 as u64
        & 254716072 as u64 as u64) as u32;
    let mut v5452: u32 = (v5448 as u64)
        .wrapping_add(3598043015 as u64 as u64) as u32;
    let mut v5453: u32 = (v5452 as u64).wrapping_sub(v5451 as u64)
        as u32;
    let mut v5454: u32 = ((*s).v5177 as u64 ^ v5453 as u64) as u32;
    let mut v5455: u32 = (v5454 as u64
        ^ 820863499 as u64 as u64) as u32;
    let mut v5456: u32 = (v5447 as u64 & v5455 as u64) as u32;
    let mut v5457: u32 = ((v5456 as u64) << 1 as u64)
        as u32;
    let mut v5458: u32 = (v5457 as u64
        & 1577894124 as u64 as u64) as u32;
    let mut v5459: u32 = (v5456 as u64).wrapping_sub(v5458 as u64)
        as u32;
    let mut v5460: u32 = ((v5459 as u64) << 1 as u64)
        as u32;
    let mut v5461: u32 = (v5460 as u64)
        .wrapping_add(3725377772 as u64 as u64) as u32;
    let mut v5462: u32 = (v5461 as u64
        ^ 569589522 as u64 as u64) as u32;
    let mut v5463: u32 = (v5462 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v5464: u32 = ((v5463 as u64) << 1 as u64)
        as u32;
    let mut v5465: u32 = (v5464 as u64
        & 2650106868 as u64 as u64) as u32;
    let mut v5466: u32 = (v5447 as u64).wrapping_add(v5455 as u64)
        as u32;
    let mut v5467: u32 = ((v5466 as u64) << 1 as u64)
        as u32;
    let mut v5468: u32 = (v5467 as u64
        & 4152338094 as u64 as u64) as u32;
    let mut v5469: u32 = (v5466 as u64
        ^ 2076169047 as u64 as u64) as u32;
    let mut v5470: u32 = (v5468 as u64).wrapping_add(v5469 as u64)
        as u32;
    let mut v5471: u32 = (v5463 as u64
        ^ 3472537083 as u64 as u64) as u32;
    let mut v5472: u32 = (v5470 as u64).wrapping_add(v5471 as u64)
        as u32;
    let mut v5473: u32 = (v5472 as u64).wrapping_add(v5465 as u64)
        as u32;
    let mut v5474: u32 = ((v5473 as u64) << 1 as u64)
        as u32;
    let mut v5475: u32 = (v5474 as u64)
        .wrapping_add(1787489628 as u64 as u64) as u32;
    let mut v5476: u32 = (v5475 as u64
        & 1945057682 as u64 as u64) as u32;
    let mut v5477: u32 = (v5473 as u64)
        .wrapping_add(4013757303 as u64 as u64) as u32;
    let mut v5478: u32 = (v5477 as u64).wrapping_sub(v5476 as u64)
        as u32;
    let mut v5479: u32 = (v5478 as u64 ^ v5440 as u64) as u32;
    let mut v5480: u32 = (v5479 as u64
        ^ 1215202622 as u64 as u64) as u32;
    let mut v5481: u64 = v5480 as u64;
    let mut v5482: u64 = profile_read((*s).ctx, (*s).v1756, 4 as u64);
    let mut v5483: u64 = profile_read((*s).ctx, (*s).v4009, 4 as u64);
    let mut v5484: u64 = v5483 ^ v5482;
    let mut v5485: u32 = v5484 as u32;
    let mut v5486: u64 = profile_read((*s).ctx, (*s).v1844, 4 as u64);
    let mut v5487: u64 = v5486 ^ v5483;
    let mut v5488: u64 = v5487 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1844, 4 as u64, v5488);
    let mut v5490: u64 = profile_read((*s).ctx, (*s).v2764, 4 as u64);
    let mut v5491: u64 = profile_read((*s).ctx, (*s).v3279, 4 as u64);
    let mut v5492: u64 = v5491 ^ v5490;
    let mut v5493: u64 = v5492 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3279, 4 as u64, v5493);
    let mut v5495: u64 = profile_read((*s).ctx, (*s).v3264, 4 as u64);
    let mut v5496: u64 = v5495 ^ v5490;
    let mut v5497: u64 = v5496 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3264, 4 as u64, v5497);
    let mut v5499: u64 = profile_read((*s).ctx, (*s).v5257, 4 as u64);
    let mut v5500: u32 = v5499 as u32;
    let mut v5501: u32 = (v5500 as u64
        & 4274379496 as u64 as u64) as u32;
    let mut v5502: u64 = profile_read((*s).ctx, (*s).v2644, 8 as u64);
    let mut v5503: u32 = v5502 as u32;
    let mut v5504: u32 = (v5503 as u64).wrapping_sub(v5501 as u64)
        as u32;
    let mut v5505: u64 = v5504 as u64;
    profile_write((*s).ctx, (*s).v2644, 8 as u64, v5505);
    let mut v5507: u64 = profile_read((*s).ctx, (*s).v5236, 4 as u64);
    let mut v5508: u32 = v5507 as u32;
    let mut v5509: u32 = (v5508 as u64
        & 842158924 as u64 as u64) as u32;
    let mut v5510: u64 = profile_read((*s).ctx, (*s).v5081, 4 as u64);
    let mut v5511: u32 = v5510 as u32;
    let mut v5512: u32 = (v5511 as u64).wrapping_sub(v5509 as u64)
        as u32;
    let mut v5513: u64 = v5512 as u64;
    profile_write((*s).ctx, (*s).v5081, 4 as u64, v5513);
    let mut v5515: u64 = profile_read((*s).ctx, (*s).v1384, 4 as u64);
    let mut v5516: u64 = profile_read((*s).ctx, (*s).v4115, 4 as u64);
    let mut v5517: u64 = v5516 ^ v5515;
    let mut v5518: u32 = v5517 as u32;
    let mut v5519: u64 = profile_read((*s).ctx, (*s).v1499, 4 as u64);
    let mut v5520: u64 = v5519 ^ v5516;
    let mut v5521: u32 = v5520 as u32;
    let mut v5522: u64 = profile_read((*s).ctx, (*s).v3562, 4 as u64);
    let mut v5523: u64 = v5522 ^ v5516;
    let mut v5524: u32 = v5523 as u32;
    let mut v5525: u64 = profile_read((*s).ctx, (*s).v1389, 4 as u64);
    let mut v5526: u64 = v5525 ^ v5516;
    let mut v5527: u32 = v5526 as u32;
    let mut v5528: u64 = profile_read((*s).ctx, (*s).v955, 8 as u64);
    let mut v5529: u32 = v5528 as u32;
    let mut v5530: u32 = (v5529 as u64
        ^ 4003956230 as u64 as u64) as u32;
    let mut v5531: u32 = (v5518 as u64
        ^ 1550079604 as u64 as u64) as u32;
    let mut v5532: u64 = v5531 as u64;
    let mut v5533: u32 = (v5485 as u64
        ^ 933834182 as u64 as u64) as u32;
    let mut v5534: u64 = v5533 as u64;
    profile_write((*s).ctx, (*s).v1756, 4 as u64, v5534);
    let mut v5536: u64 = profile_read((*s).ctx, (*s).v687, 8 as u64);
    let mut v5537: u64 = profile_read((*s).ctx, (*s).v1075, 4 as u64);
    let mut v5538: u64 = profile_read((*s).ctx, (*s).v4054, 4 as u64);
    let mut v5539: u64 = v5537 ^ v5536;
    let mut v5540: u64 = v5539 ^ v5538;
    let mut v5541: u32 = v5540 as u32;
    let mut v5542: u32 = (v5541 as u64
        ^ 814569674 as u64 as u64) as u32;
    profile_write((*s).ctx, (*s).v2764, 8 as u64, 549811390 as u64);
    let mut v5544: u64 = profile_read((*s).ctx, (*s).v671, 4 as u64);
    let mut v5545: u64 = v5537 ^ v5544;
    let mut v5546: u64 = v5545 ^ v5538;
    let mut v5547: u32 = v5546 as u32;
    let mut v5548: u32 = (v5547 as u64
        ^ 2183918539 as u64 as u64) as u32;
    let mut v5549: u64 = profile_read((*s).ctx, (*s).v677, 8 as u64);
    let mut v5550: u64 = v5537 ^ v5549;
    let mut v5551: u64 = v5550 ^ v5538;
    let mut v5552: u32 = v5551 as u32;
    let mut v5553: u32 = (v5552 as u64
        ^ 1846924037 as u64 as u64) as u32;
    let mut v5554: u32 = (v5521 as u64
        ^ 2786964562 as u64 as u64) as u32;
    let mut v5555: u64 = profile_read((*s).ctx, (*s).v1844, 4 as u64);
    let mut v5556: u32 = v5555 as u32;
    let mut v5557: u32 = (v5556 as u64
        ^ 882443499 as u64 as u64) as u32;
    let mut v5558: u64 = v5557 as u64;
    profile_write((*s).ctx, (*s).v1844, 4 as u64, v5558);
    let mut v5560: u64 = profile_read((*s).ctx, (*s).v3690, 8 as u64);
    let mut v5561: u64 = v5560 & 3067084718 as u64 as u64;
    profile_write((*s).ctx, (*s).v3690, 8 as u64, v5561);
    let mut v5563: u64 = profile_read((*s).ctx, (*s).v3279, 4 as u64);
    let mut v5564: u32 = v5563 as u32;
    let mut v5565: u32 = (v5564 as u64
        ^ 4053963215 as u64 as u64) as u32;
    let mut v5566: u64 = v5565 as u64;
    profile_write((*s).ctx, (*s).v3279, 4 as u64, v5566);
    let mut v5568: u64 = profile_read((*s).ctx, (*s).v3264, 4 as u64);
    let mut v5569: u32 = v5568 as u32;
    let mut v5570: u32 = (v5569 as u64
        ^ 2025170257 as u64 as u64) as u32;
    let mut v5571: u64 = v5570 as u64;
    profile_write((*s).ctx, (*s).v3264, 4 as u64, v5571);
    let mut v5573: u32 = (v5524 as u64
        ^ 173490263 as u64 as u64) as u32;
    let mut v5574: u64 = v5573 as u64;
    profile_write((*s).ctx, (*s).v3562, 4 as u64, v5574);
    let mut v5576: u64 = profile_read((*s).ctx, (*s).v1860, 4 as u64);
    let mut v5577: u64 = profile_read((*s).ctx, (*s).v772, 4 as u64);
    let mut v5578: u64 = v5577 ^ v5576;
    let mut v5579: u32 = v5578 as u32;
    let mut v5580: u32 = (v5579 as u64
        ^ 602853599 as u64 as u64) as u32;
    let mut v5581: u64 = v5580 as u64;
    profile_write((*s).ctx, (*s).v1860, 4 as u64, v5581);
    let mut v5583: u64 = profile_read((*s).ctx, (*s).v503, 4 as u64);
    let mut v5584: u64 = v5583 ^ v5577;
    let mut v5585: u32 = v5584 as u32;
    let mut v5586: u32 = (v5585 as u64
        ^ 2980772042 as u64 as u64) as u32;
    let mut v5587: u64 = v5586 as u64;
    profile_write((*s).ctx, (*s).v503, 4 as u64, v5587);
    let mut v5589: u32 = (v5527 as u64
        ^ 3339903217 as u64 as u64) as u32;
    let mut v5590: u64 = v5589 as u64;
    let mut v5591: u64 = profile_read((*s).ctx, (*s).v1571, 4 as u64);
    let mut v5592: u32 = v5591 as u32;
    let mut v5593: u8 = ((v5592
        == 3131649206 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v5594: u64 = profile_read((*s).ctx, (*s).v691, 4 as u64);
    let mut v5595: u64 = profile_read((*s).ctx, (*s).v685, 4 as u64);
    let mut v5596: u64 = if v5593 as i32 != 0 {
        v5595
    } else {
        v5594
    };
    let mut v5597: u64 = v5596 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v691, 4 as u64, v5597);
    let mut v5599: u64 = profile_read((*s).ctx, (*s).v945, 4 as u64);
    let mut v5600: u64 = profile_read((*s).ctx, (*s).v883, 4 as u64);
    let mut v5601: u64 = if v5593 as i32 != 0 {
        v5600
    } else {
        v5599
    };
    let mut v5602: u64 = v5601 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v945, 4 as u64, v5602);
    let mut v5604: u64 = profile_read((*s).ctx, (*s).v1578, 8 as u64);
    let mut v5605: u64 = profile_read((*s).ctx, (*s).v1720, 4 as u64);
    let mut v5606: u64 = if v5593 as i32 != 0 {
        v5605
    } else {
        v5604
    };
    let mut v5607: u64 = v5606 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1578, 8 as u64, v5607);
    let mut v5609: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v5610: u64 = profile_read((*s).ctx, (*s).v219, 4 as u64);
    let mut v5611: u64 = if v5593 as i32 != 0 {
        v5610
    } else {
        v5609
    };
    let mut v5612: u64 = v5611 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1398, 4 as u64, v5612);
    let mut v5614: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v5615: u64 = profile_read((*s).ctx, (*s).v745, 4 as u64);
    let mut v5616: u64 = if v5593 as i32 != 0 {
        v5615
    } else {
        v5614
    };
    let mut v5617: u64 = v5616 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v466, 4 as u64, v5617);
    let mut v5619: u32 = if v5593 as i32 != 0 {
        v5548
    } else {
        v5542
    };
    let mut v5620: u64 = v5619 as u64;
    profile_write((*s).ctx, (*s).v498, 4 as u64, v5620);
    let mut v5622: u32 = if v5593 as i32 != 0 {
        v5553
    } else {
        v5548
    };
    let mut v5623: u64 = v5622 as u64;
    let mut v5624: u64 = profile_read((*s).ctx, (*s).v392, 4 as u64);
    let mut v5625: u32 = v5624 as u32;
    let mut v5626: u32 = if v5593 as i32 != 0 {
        v5625
    } else {
        v5553
    };
    let mut v5627: u32 = if v5593 as i32 != 0 {
        v5542
    } else {
        v5625
    };
    let mut v5628: u64 = v5627 as u64;
    let mut v5629: u64 = profile_read((*s).ctx, (*s).v4727, 4 as u64);
    let mut v5630: u32 = v5629 as u32;
    let mut v5631: u32 = if v5593 as i32 != 0 {
        v5530
    } else {
        v5630
    };
    let mut v5632: u64 = profile_read((*s).ctx, (*s).v949, 4 as u64);
    let mut v5633: u32 = v5632 as u32;
    let mut v5634: u32 = if v5593 as i32 != 0 {
        v5633
    } else {
        v5530
    };
    let mut v5635: u64 = profile_read((*s).ctx, (*s).v1756, 4 as u64);
    let mut v5636: u32 = v5635 as u32;
    let mut v5637: u64 = profile_read((*s).ctx, (*s).v527, 4 as u64);
    let mut v5638: u32 = v5637 as u32;
    let mut v5639: u32 = if v5593 as i32 != 0 {
        v5636
    } else {
        v5638
    };
    let mut v5640: u64 = v5639 as u64;
    profile_write((*s).ctx, (*s).v527, 4 as u64, v5640);
    let mut v5642: u64 = profile_read((*s).ctx, (*s).v1844, 4 as u64);
    let mut v5643: u32 = v5642 as u32;
    let mut v5644: u32 = if v5593 as i32 != 0 {
        v5643
    } else {
        v5636
    };
    let mut v5645: u64 = profile_read((*s).ctx, (*s).v1832, 4 as u64);
    let mut v5646: u32 = v5645 as u32;
    let mut v5647: u32 = if v5593 as i32 != 0 {
        v5646
    } else {
        v5643
    };
    let mut v5648: u64 = v5647 as u64;
    profile_write((*s).ctx, (*s).v1844, 4 as u64, v5648);
    let mut v5650: u64 = profile_read((*s).ctx, (*s).v1848, 4 as u64);
    let mut v5651: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v5652: u64 = if v5593 as i32 != 0 {
        v5651
    } else {
        v5650
    };
    let mut v5653: u64 = v5652 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1848, 4 as u64, v5653);
    profile_write((*s).ctx, (*s).v1384, 4 as u64, v5532);
    let mut v5656: u32 = if v5593 as i32 != 0 {
        v5554
    } else {
        v5531
    };
    let mut v5657: u64 = v5656 as u64;
    let mut v5658: u64 = profile_read((*s).ctx, (*s).v1394, 8 as u64);
    let mut v5659: u32 = v5658 as u32;
    let mut v5660: u32 = if v5593 as i32 != 0 {
        v5659
    } else {
        v5554
    };
    let mut v5661: u64 = v5660 as u64;
    profile_write((*s).ctx, (*s).v1499, 4 as u64, v5661);
    profile_write((*s).ctx, (*s).v1389, 4 as u64, v5590);
    let mut v5664: u32 = if v5593 as i32 != 0 {
        v5589
    } else {
        v5659
    };
    let mut v5665: u64 = v5664 as u64;
    let mut v5666: u64 = profile_read((*s).ctx, (*s).v1281, 4 as u64);
    let mut v5667: u32 = v5666 as u32;
    let mut v5668: u8 = ((v5667
        == 4294967295 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v5669: u64 = profile_read((*s).ctx, (*s).v814, 4 as u64);
    let mut v5670: u64 = profile_read((*s).ctx, (*s).v1113, 4 as u64);
    let mut v5671: u64 = if v5668 as i32 != 0 {
        v5670
    } else {
        v5669
    };
    let mut v5672: u64 = v5671 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v814, 4 as u64, v5672);
    let mut v5674: u64 = profile_read((*s).ctx, (*s).v818, 8 as u64);
    let mut v5675: u64 = profile_read((*s).ctx, (*s).v1071, 4 as u64);
    let mut v5676: u64 = if v5668 as i32 != 0 {
        v5675
    } else {
        v5674
    };
    let mut v5677: u64 = v5676 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v818, 8 as u64, v5677);
    let mut v5679: u64 = profile_read((*s).ctx, (*s).v1855, 8 as u64);
    let mut v5680: u64 = profile_read((*s).ctx, (*s).v363, 4 as u64);
    let mut v5681: u64 = if v5668 as i32 != 0 {
        v5680
    } else {
        v5679
    };
    let mut v5682: u64 = v5681 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1855, 8 as u64, v5682);
    let mut v5684: u64 = profile_read((*s).ctx, (*s).v498, 4 as u64);
    let mut v5685: u32 = v5684 as u32;
    let mut v5686: u32 = if v5668 as i32 != 0 {
        v5626
    } else {
        v5685
    };
    let mut v5687: u64 = v5686 as u64;
    profile_write((*s).ctx, (*s).v1071, 4 as u64, v5687);
    let mut v5689: u32 = if v5668 as i32 != 0 {
        v5685
    } else {
        v5626
    };
    let mut v5690: u64 = v5689 as u64;
    profile_write((*s).ctx, (*s).v677, 8 as u64, v5690);
    let mut v5692: u64 = profile_read((*s).ctx, (*s).v307, 4 as u64);
    let mut v5693: u32 = v5692 as u32;
    let mut v5694: u32 = if v5668 as i32 != 0 {
        v5634
    } else {
        v5693
    };
    let mut v5695: u64 = v5694 as u64;
    profile_write((*s).ctx, (*s).v883, 4 as u64, v5695);
    let mut v5697: u32 = if v5668 as i32 != 0 {
        v5693
    } else {
        v5634
    };
    let mut v5698: u64 = v5697 as u64;
    profile_write((*s).ctx, (*s).v955, 8 as u64, v5698);
    let mut v5700: u64 = profile_read((*s).ctx, (*s).v4725, 4 as u64);
    let mut v5701: u32 = v5700 as u32;
    let mut v5702: u32 = if v5668 as i32 != 0 {
        v5631
    } else {
        v5701
    };
    let mut v5703: u64 = v5702 as u64;
    (*s).v5704 = (*s)
        .v7
        .wrapping_add(18446744073709550200 as u64 as u64);
    profile_write((*s).ctx, (*s).v5704, 4 as u64, v5703);
    let mut v5706: u32 = if v5668 as i32 != 0 {
        v5701
    } else {
        v5631
    };
    let mut v5707: u64 = v5706 as u64;
    profile_write((*s).ctx, (*s).v4727, 4 as u64, v5707);
    let mut v5709: u64 = profile_read((*s).ctx, (*s).v4747, 4 as u64);
    let mut v5710: u32 = v5709 as u32;
    let mut v5711: u32 = if v5668 as i32 != 0 {
        v5710
    } else {
        v5644
    };
    let mut v5712: u64 = v5711 as u64;
    profile_write((*s).ctx, (*s).v4009, 8 as u64, v5712);
    let mut v5714: u32 = if v5668 as i32 != 0 {
        v5644
    } else {
        v5710
    };
    let mut v5715: u64 = v5714 as u64;
    profile_write((*s).ctx, (*s).v1756, 4 as u64, v5715);
    let mut v5717: u64 = profile_read((*s).ctx, (*s).v1844, 4 as u64);
    let mut v5718: u32 = v5717 as u32;
    let mut v5719: u64 = profile_read((*s).ctx, (*s).v527, 4 as u64);
    let mut v5720: u32 = v5719 as u32;
    let mut v5721: u32 = if v5668 as i32 != 0 {
        v5720
    } else {
        v5718
    };
    let mut v5722: u64 = v5721 as u64;
    (*s).v5723 = (*s)
        .v7
        .wrapping_add(18446744073709550232 as u64 as u64);
    profile_write((*s).ctx, (*s).v5723, 4 as u64, v5722);
    let mut v5725: u32 = if v5668 as i32 != 0 {
        v5718
    } else {
        v5720
    };
    let mut v5726: u64 = v5725 as u64;
    profile_write((*s).ctx, (*s).v1844, 4 as u64, v5726);
    let mut v5728: u64 = profile_read((*s).ctx, (*s).v1840, 8 as u64);
    let mut v5729: u64 = profile_read((*s).ctx, (*s).v4818, 4 as u64);
    let mut v5730: u64 = if v5668 as i32 != 0 {
        v5729
    } else {
        v5728
    };
    let mut v5731: u64 = v5730 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1840, 8 as u64, v5731);
    let mut v5733: u64 = profile_read((*s).ctx, (*s).v681, 4 as u64);
    let mut v5734: u64 = profile_read((*s).ctx, (*s).v691, 4 as u64);
    let mut v5735: u64 = if v5668 as i32 != 0 {
        v5734
    } else {
        v5733
    };
    let mut v5736: u64 = v5735 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1832, 8 as u64, v5736);
    profile_write((*s).ctx, (*s).v671, 4 as u64, v5623);
    profile_write((*s).ctx, (*s).v687, 8 as u64, v5628);
    let mut v5740: u32 = if v5668 as i32 != 0 {
        v5627
    } else {
        v5622
    };
    let mut v5741: u64 = v5740 as u64;
    (*s).v5742 = (*s)
        .v7
        .wrapping_add(18446744073709550256 as u64 as u64);
    profile_write((*s).ctx, (*s).v5742, 4 as u64, v5741);
    let mut v5744: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v5745: u64 = profile_read((*s).ctx, (*s).v945, 4 as u64);
    let mut v5746: u64 = if v5668 as i32 != 0 {
        v5745
    } else {
        v5744
    };
    let mut v5747: u64 = v5746 & 4294967295 as u64 as u64;
    (*s).v5748 = (*s)
        .v7
        .wrapping_add(18446744073709550280 as u64 as u64);
    profile_write((*s).ctx, (*s).v5748, 8 as u64, v5747);
    profile_write((*s).ctx, (*s).v527, 4 as u64, v5657);
    profile_write((*s).ctx, (*s).v1394, 8 as u64, v5665);
    let mut v5752: u32 = if v5668 as i32 != 0 {
        v5664
    } else {
        v5656
    };
    let mut v5753: u64 = v5752 as u64;
    profile_write((*s).ctx, (*s).v1113, 8 as u64, v5753);
    let mut v5755: u64 = profile_read((*s).ctx, (*s).v3285, 8 as u64);
    let mut v5756: u32 = v5755 as u32;
    let mut v5757: u32 = (v5756 as u64
        ^ 3452396848 as u64 as u64) as u32;
    let mut v5758: u64 = profile_read((*s).ctx, (*s).v1285, 8 as u64);
    let mut v5759: u32 = v5758 as u32;
    let mut v5760: u32 = (v5759 as u64
        ^ 3681026007 as u64 as u64) as u32;
    let mut v5761: u64 = v5760 as u64;
    profile_write((*s).ctx, (*s).v1285, 8 as u64, v5761);
    let mut v5763: u64 = profile_read((*s).ctx, (*s).v4866, 8 as u64);
    let mut v5764: u32 = v5763 as u32;
    let mut v5765: u32 = ((v5764 as u64) << 1 as u64)
        as u32;
    let mut v5766: u64 = v5765 as u64;
    profile_write((*s).ctx, (*s).v1720, 8 as u64, v5766);
    let mut v5768: u32 = (v5764 as u64
        ^ 4157992949 as u64 as u64) as u32;
    let mut v5769: u64 = v5768 as u64;
    profile_write((*s).ctx, (*s).v4866, 8 as u64, v5769);
    let mut v5771: u64 = profile_read((*s).ctx, (*s).v2463, 4 as u64);
    let mut v5772: u64 = profile_read((*s).ctx, (*s).v1075, 4 as u64);
    let mut v5773: u64 = profile_read((*s).ctx, (*s).v4054, 4 as u64);
    let mut v5774: u64 = v5772 ^ v5771;
    let mut v5775: u64 = v5774 ^ v5773;
    let mut v5776: u32 = v5775 as u32;
    let mut v5777: u32 = (v5776 as u64
        ^ 1633724688 as u64 as u64) as u32;
    let mut v5778: u64 = profile_read((*s).ctx, (*s).v2453, 4 as u64);
    let mut v5779: u64 = v5772 ^ v5778;
    let mut v5780: u64 = v5779 ^ v5773;
    let mut v5781: u32 = v5780 as u32;
    let mut v5782: u32 = (v5781 as u64
        ^ 3698524757 as u64 as u64) as u32;
    let mut v5783: u64 = profile_read((*s).ctx, (*s).v2468, 4 as u64);
    let mut v5784: u64 = v5772 ^ v5783;
    let mut v5785: u64 = v5784 ^ v5773;
    let mut v5786: u32 = v5785 as u32;
    let mut v5787: u32 = (v5786 as u64
        ^ 1244705552 as u64 as u64) as u32;
    let mut v5788: u64 = v5787 as u64;
    profile_write((*s).ctx, (*s).v2468, 4 as u64, v5788);
    let mut v5790: u64 = profile_read((*s).ctx, (*s).v2644, 8 as u64);
    let mut v5791: u32 = v5790 as u32;
    let mut v5792: u32 = (v5791 as u64)
        .wrapping_add(2137189748 as u64 as u64) as u32;
    let mut v5793: u64 = v5792 as u64;
    profile_write((*s).ctx, (*s).v2644, 8 as u64, v5793);
    let mut v5795: u64 = profile_read((*s).ctx, (*s).v4085, 1 as u64);
    let mut v5796: u64 = v5795 & 1 as u64 as u64;
    let mut v5797: u8 = ((v5796 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    let mut v5798: u64 = profile_read((*s).ctx, (*s).v1862, 4 as u64);
    let mut v5799: u64 = profile_read((*s).ctx, (*s).v3264, 4 as u64);
    let mut v5800: u64 = if v5797 as i32 != 0 {
        v5799
    } else {
        v5798
    };
    let mut v5801: u64 = v5800 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1862, 4 as u64, v5801);
    let mut v5803: u64 = profile_read((*s).ctx, (*s).v3550, 4 as u64);
    let mut v5804: u64 = profile_read((*s).ctx, (*s).v3403, 4 as u64);
    let mut v5805: u64 = if v5797 as i32 != 0 {
        v5804
    } else {
        v5803
    };
    let mut v5806: u64 = v5805 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3550, 4 as u64, v5806);
    let mut v5808: u64 = profile_read((*s).ctx, (*s).v4018, 4 as u64);
    let mut v5809: u64 = profile_read((*s).ctx, (*s).v3698, 4 as u64);
    let mut v5810: u64 = if v5797 as i32 != 0 {
        v5809
    } else {
        v5808
    };
    let mut v5811: u64 = v5810 & 4294967295 as u64 as u64;
    let mut v5812: u64 = profile_read((*s).ctx, (*s).v3986, 4 as u64);
    let mut v5813: u64 = profile_read((*s).ctx, (*s).v3973, 4 as u64);
    let mut v5814: u64 = if v5797 as i32 != 0 {
        v5813
    } else {
        v5812
    };
    let mut v5815: u64 = v5814 & 4294967295 as u64 as u64;
    let mut v5816: u64 = profile_read((*s).ctx, (*s).v3975, 4 as u64);
    let mut v5817: u64 = profile_read((*s).ctx, (*s).v3984, 4 as u64);
    let mut v5818: u64 = if v5797 as i32 != 0 {
        v5817
    } else {
        v5816
    };
    let mut v5819: u64 = v5818 & 4294967295 as u64 as u64;
    let mut v5820: u32 = if v5797 as i32 != 0 {
        v5782
    } else {
        v5777
    };
    let mut v5821: u64 = v5820 as u64;
    profile_write((*s).ctx, (*s).v2453, 4 as u64, v5821);
    let mut v5823: u64 = profile_read((*s).ctx, (*s).v3279, 4 as u64);
    let mut v5824: u32 = v5823 as u32;
    let mut v5825: u32 = if v5797 as i32 != 0 {
        v5757
    } else {
        v5824
    };
    let mut v5826: u64 = v5825 as u64;
    profile_write((*s).ctx, (*s).v3285, 8 as u64, v5826);
    let mut v5828: u64 = profile_read((*s).ctx, (*s).v3399, 4 as u64);
    let mut v5829: u32 = v5828 as u32;
    let mut v5830: u64 = profile_read((*s).ctx, (*s).v3407, 4 as u64);
    let mut v5831: u32 = v5830 as u32;
    let mut v5832: u32 = if v5797 as i32 != 0 {
        v5831
    } else {
        v5829
    };
    let mut v5833: u64 = v5832 as u64;
    let mut v5834: u64 = profile_read((*s).ctx, (*s).v1870, 4 as u64);
    let mut v5835: u32 = v5834 as u32;
    let mut v5836: u64 = profile_read((*s).ctx, (*s).v3562, 4 as u64);
    let mut v5837: u32 = v5836 as u32;
    let mut v5838: u32 = if v5797 as i32 != 0 {
        v5835
    } else {
        v5837
    };
    let mut v5839: u64 = v5838 as u64;
    let mut v5840: u32 = if v5797 as i32 != 0 {
        v5837
    } else {
        v5831
    };
    let mut v5841: u64 = v5840 as u64;
    let mut v5842: u64 = profile_read((*s).ctx, (*s).v3570, 4 as u64);
    let mut v5843: u64 = profile_read((*s).ctx, (*s).v3694, 4 as u64);
    let mut v5844: u64 = if v5797 as i32 != 0 {
        v5843
    } else {
        v5842
    };
    let mut v5845: u64 = v5844 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3570, 4 as u64, v5845);
    let mut v5847: u64 = profile_read((*s).ctx, (*s).v4033, 4 as u64);
    let mut v5848: u64 = profile_read((*s).ctx, (*s).v3566, 4 as u64);
    let mut v5849: u64 = if v5797 as i32 != 0 {
        v5848
    } else {
        v5847
    };
    let mut v5850: u64 = v5849 & 4294967295 as u64 as u64;
    let mut v5851: u64 = profile_read((*s).ctx, (*s).v3958, 4 as u64);
    let mut v5852: u32 = v5851 as u32;
    let mut v5853: u64 = profile_read((*s).ctx, (*s).v1860, 4 as u64);
    let mut v5854: u32 = v5853 as u32;
    let mut v5855: u32 = if v5797 as i32 != 0 {
        v5854
    } else {
        v5852
    };
    let mut v5856: u64 = v5855 as u64;
    let mut v5857: u64 = profile_read((*s).ctx, (*s).v503, 4 as u64);
    let mut v5858: u32 = v5857 as u32;
    let mut v5859: u32 = if v5797 as i32 != 0 {
        v5858
    } else {
        v5854
    };
    let mut v5860: u64 = v5859 as u64;
    profile_write((*s).ctx, (*s).v1860, 4 as u64, v5860);
    let mut v5862: u64 = profile_read((*s).ctx, (*s).v3954, 4 as u64);
    let mut v5863: u32 = v5862 as u32;
    let mut v5864: u32 = if v5797 as i32 != 0 {
        v5863
    } else {
        v5858
    };
    let mut v5865: u64 = v5864 as u64;
    let mut v5866: u32 = if v5797 as i32 != 0 {
        v5852
    } else {
        v5863
    };
    let mut v5867: u64 = v5866 as u64;
    let mut v5868: u64 = profile_read((*s).ctx, (*s).v3950, 4 as u64);
    let mut v5869: u32 = v5868 as u32;
    let mut v5870: u8 = ((v5869
        == 3617452023 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v5871: u64 = profile_read((*s).ctx, (*s).v3979, 4 as u64);
    let mut v5872: u64 = profile_read((*s).ctx, (*s).v3990, 4 as u64);
    let mut v5873: u64 = if v5870 as i32 != 0 {
        v5872
    } else {
        v5871
    };
    let mut v5874: u64 = v5873 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3979, 4 as u64, v5874);
    let mut v5876: u64 = profile_read((*s).ctx, (*s).v4022, 4 as u64);
    let mut v5877: u64 = profile_read((*s).ctx, (*s).v4037, 4 as u64);
    let mut v5878: u64 = if v5870 as i32 != 0 {
        v5877
    } else {
        v5876
    };
    let mut v5879: u64 = v5878 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v4022, 4 as u64, v5879);
    profile_write((*s).ctx, (*s).v1870, 4 as u64, v5839);
    profile_write((*s).ctx, (*s).v3399, 4 as u64, v5833);
    let mut v5883: u32 = if v5870 as i32 != 0 {
        v5832
    } else {
        v5838
    };
    let mut v5884: u64 = v5883 as u64;
    (*s).v5885 = profile_read((*s).ctx, (*s).v2764, 8 as u64);
    (*s).v5886 = (*s)
        .v7
        .wrapping_add(18446744073709549952 as u64 as u64);
    profile_write((*s).ctx, (*s).v5886, 4 as u64, v5884);
    let mut v5888: u64 = profile_read((*s).ctx, (*s).v4073, 4 as u64);
    let mut v5889: u64 = profile_read((*s).ctx, (*s).v4091, 4 as u64);
    let mut v5890: u64 = if v5870 as i32 != 0 {
        v5889
    } else {
        v5888
    };
    let mut v5891: u64 = v5890 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v4073, 4 as u64, v5891);
    profile_write((*s).ctx, (*s).v3986, 4 as u64, v5815);
    profile_write((*s).ctx, (*s).v3975, 4 as u64, v5819);
    let mut v5895: u64 = if v5870 as i32 != 0 {
        v5818
    } else {
        v5814
    };
    let mut v5896: u64 = v5895 & 4294967295 as u64 as u64;
    (*s).v5897 = (*s)
        .v7
        .wrapping_add(18446744073709549904 as u64 as u64);
    profile_write((*s).ctx, (*s).v5897, 4 as u64, v5896);
    profile_write((*s).ctx, (*s).v219, 4 as u64, v5856);
    profile_write((*s).ctx, (*s).v503, 4 as u64, v5865);
    let mut v5901: u32 = if v5870 as i32 != 0 {
        v5864
    } else {
        v5855
    };
    let mut v5902: u64 = v5901 as u64;
    (*s).v5903 = (*s)
        .v7
        .wrapping_add(18446744073709549896 as u64 as u64);
    profile_write((*s).ctx, (*s).v5903, 4 as u64, v5902);
    let mut v5905: u64 = profile_read((*s).ctx, (*s).v4131, 4 as u64);
    let mut v5906: u32 = v5905 as u32;
    profile_write((*s).ctx, (*s).v3562, 4 as u64, v5841);
    let mut v5908: u32 = if v5870 as i32 != 0 {
        v5840
    } else {
        v5906
    };
    let mut v5909: u64 = v5908 as u64;
    (*s).v5910 = (*s)
        .v7
        .wrapping_add(18446744073709549888 as u64 as u64);
    profile_write((*s).ctx, (*s).v5910, 4 as u64, v5909);
    profile_write((*s).ctx, (*s).v4018, 4 as u64, v5811);
    profile_write((*s).ctx, (*s).v4033, 4 as u64, v5850);
    let mut v5914: u64 = if v5870 as i32 != 0 {
        v5849
    } else {
        v5810
    };
    let mut v5915: u64 = v5914 & 4294967295 as u64 as u64;
    (*s).v5916 = (*s)
        .v7
        .wrapping_add(18446744073709549936 as u64 as u64);
    profile_write((*s).ctx, (*s).v5916, 4 as u64, v5915);
    profile_write((*s).ctx, (*s).v3954, 4 as u64, v5867);
    let mut v5919: u64 = profile_read((*s).ctx, (*s).v1860, 4 as u64);
    let mut v5920: u32 = v5919 as u32;
    let mut v5921: u32 = if v5870 as i32 != 0 {
        v5920
    } else {
        v5866
    };
    let mut v5922: u64 = v5921 as u64;
    (*s).v5923 = (*s)
        .v7
        .wrapping_add(18446744073709549912 as u64 as u64);
    profile_write((*s).ctx, (*s).v5923, 4 as u64, v5922);
    let mut v5925: u64 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    let mut v5926: u32 = v5925 as u32;
    let mut v5927: u64 = v5926 as i32 as u64;
    let mut v5928: u64 = v5927 << 2 as u64;
    let mut v5929: u64 = v5928.wrapping_add((*s).v61);
    let mut v5930: u64 = profile_read((*s).ctx, v5929, 4 as u64);
    let mut v5931: u32 = (v5926 as u64)
        .wrapping_add(7 as u64 as u64) as u32;
    let mut v5932: u64 = v5931 as u64;
    profile_write((*s).ctx, (*s).v780, 8 as u64, v5932);
    profile_write((*s).ctx, (*s).v1287, 8 as u64, 16100016301 as u64);
    profile_write((*s).ctx, (*s).v319, 8 as u64, 345245571546846 as u64);
    let mut v5936: u64 = profile_read((*s).ctx, (*s).v32, 8 as u64);
    profile_write((*s).ctx, (*s).v745, 8 as u64, v5936);
    let mut v5938: u64 = profile_read((*s).ctx, (*s).v34, 8 as u64);
    profile_write((*s).ctx, (*s).v307, 8 as u64, v5938);
    profile_write((*s).ctx, (*s).v498, 4 as u64, v5481);
    let mut v5941: u64 = v5930 & 4294967295 as u64 as u64;
    let mut v5942: u8 = ((v5941 == 1641 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v5942 != 0 {
        return 6 as u32
    } else {
        (*s).v68 = 165491 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_6(mut s: *mut forward_state) -> u32 {
    let mut v5944: u32 = (*s).v5885 as u32;
    let mut v5945: u32 = (v5944 as u64)
        .wrapping_add(3745155907 as u64 as u64) as u32;
    let mut v5946: u64 = v5945 as u64;
    let mut v5947: u64 = v5946 << 1 as u64;
    let mut v5948: u64 = v5947 & 7555419730 as u64 as u64;
    let mut v5949: u64 = v5946
        .wrapping_add(1481809994875356969 as u64 as u64);
    let mut v5950: u64 = v5949.wrapping_sub(v5948);
    let mut v5951: u64 = v5950
        ^ 1481809994875356969 as u64 as u64;
    let mut v5952: u64 = profile_read((*s).ctx, (*s).v745, 8 as u64);
    let mut v5953: u64 = v5951 << 3 as u64;
    let mut v5954: u64 = v5952.wrapping_add(v5953);
    let mut v5955: u64 = profile_read((*s).ctx, v5954, 8 as u64);
    let mut v5956: u64 = v5955
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v5957: u64 = v5955
        .wrapping_mul(567144805671546414 as u64 as u64);
    let mut v5958: u64 = v5957
        & 4251971126819743084 as u64 as u64;
    let mut v5959: u64 = v5956.wrapping_sub(v5958);
    let mut v5960: u64 = v5959
        .wrapping_add(2125985563409871542 as u64 as u64);
    let mut v5961: u64 = v5960 ^ (*s).v5409;
    let mut v5962: u64 = v5950 ^ v5961;
    let mut v5963: u64 = v5962
        ^ 515617856332334980 as u64 as u64;
    let mut v5964: u64 = profile_read((*s).ctx, (*s).v1287, 8 as u64);
    let mut v5965: u64 = v5961 ^ v5964;
    let mut v5966: u64 = v5965 & v5951;
    let mut v5967: u64 = v5966 << 1 as u64;
    let mut v5968: u64 = v5967
        & 8348489205462973624 as u64 as u64;
    let mut v5969: u64 = v5966.wrapping_sub(v5968);
    let mut v5970: u64 = v5969 << 1 as u64;
    let mut v5971: u64 = v5970
        .wrapping_add(8348489205462973624 as u64 as u64);
    let mut v5972: u64 = v5971 << 1 as u64;
    let mut v5973: u64 = v5971
        ^ 4341812295207112451 as u64 as u64;
    let mut v5974: u64 = v5972
        & 11472352603403708276 as u64 as u64;
    let mut v5975: u64 = v5974
        ^ 9742853211957715312 as u64 as u64;
    let mut v5976: u64 = v5963
        .wrapping_add(12710567772007697477 as u64 as u64);
    let mut v5977: u64 = v5976.wrapping_add(v5973);
    let mut v5978: u64 = v5977.wrapping_add(v5975);
    let mut v5979: u64 = v5978
        ^ 4314447343474521583 as u64 as u64;
    let mut v5980: u64 = v5978 << 1 as u64;
    let mut v5981: u64 = v5980
        & 8628894686949043166 as u64 as u64;
    let mut v5982: u64 = v5981.wrapping_add(v5979);
    let mut v5983: u64 = v5982
        .wrapping_add(14132296730235030033 as u64 as u64);
    let mut v5984: u64 = v5983 >> 32 as u64;
    let mut v5985: u64 = v5984
        ^ 9588024879900804 as u64 as u64;
    let mut v5986: u64 = v5984 << 1 as u64;
    let mut v5987: u64 = v5986 & 8554229494 as u64 as u64;
    let mut v5988: u64 = v5985.wrapping_add(v5982);
    let mut v5989: u64 = v5988.wrapping_sub(v5987);
    let mut v5990: u64 = v5989
        .wrapping_add(14122708705355129229 as u64 as u64);
    let mut v5991: u64 = v5990 >> 16 as u64;
    let mut v5992: u64 = v5991
        ^ 9300042082711011472 as u64 as u64;
    let mut v5993: u64 = v5992.wrapping_add(v5989);
    let mut v5994: u64 = v5991 << 1 as u64;
    let mut v5995: u64 = profile_read((*s).ctx, (*s).v319, 8 as u64);
    let mut v5996: u64 = v5994 & v5995;
    let mut v5997: u64 = v5993.wrapping_sub(v5996);
    let mut v5998: u64 = v5955
        ^ 12080808863958804391 as u64 as u64;
    let mut v5999: u64 = v5997
        .wrapping_add(4822666622644117757 as u64 as u64);
    let mut v6000: u64 = v5999 >> 8 as u64;
    let mut v6001: u64 = v5999 >> 7 as u64;
    let mut v6002: u64 = v6000
        ^ 9234924335515323912 as u64 as u64;
    let mut v6003: u64 = v6002.wrapping_add(v5997);
    let mut v6004: u64 = v6001
        & 121010590754759662 as u64 as u64;
    (*s).v6005 = v6003.wrapping_sub(v6004);
    let mut v6006: u64 = profile_read((*s).ctx, (*s).v307, 8 as u64);
    let mut v6007: u64 = v6006.wrapping_add(v5953);
    profile_write((*s).ctx, v6007, 8 as u64, v5998);
    let mut v6009: u64 = (*s)
        .v6005
        .wrapping_add(3055739211809529337 as u64 as u64);
    let mut v6010: u32 = v6009 as u32;
    let mut v6011: u32 = ((v6010 as u64) << 1 as u64)
        as u32;
    let mut v6012: u32 = (v6011 as u64)
        .wrapping_add(1902373368 as u64 as u64) as u32;
    let mut v6013: u32 = (v6012 as u64
        & 3823019962 as u64 as u64) as u32;
    let mut v6014: u32 = (v6010 as u64)
        .wrapping_add(2862696665 as u64 as u64) as u32;
    let mut v6015: u32 = (v6014 as u64).wrapping_sub(v6013 as u64)
        as u32;
    let mut v6016: u64 = v6009 << 1 as u64;
    let mut v6017: u64 = v6016
        .wrapping_add(6965808257619129800 as u64 as u64);
    let mut v6018: u64 = v6017
        & 17506634254015218628 as u64 as u64;
    let mut v6019: u64 = v6009.wrapping_sub(v6018);
    let mut v6020: u64 = v6019
        .wrapping_add(12236221255817174214 as u64 as u64);
    let mut v6021: u64 = v5960 ^ v6020;
    let mut v6022: u64 = v6021
        ^ 7276413024175838036 as u64 as u64;
    let mut v6023: u64 = v6022.wrapping_add(v5951);
    let mut v6024: u64 = v6023
        ^ 18409870293412343802 as u64 as u64;
    let mut v6025: u64 = v6023 << 1 as u64;
    let mut v6026: u64 = v6025
        & 18372996513115135988 as u64 as u64;
    let mut v6027: u64 = v6026.wrapping_add(v6024);
    let mut v6028: u64 = v6027
        .wrapping_add(36873780297207814 as u64 as u64);
    let mut v6029: u64 = v6028 >> 32 as u64;
    let mut v6030: u64 = v6029 << 1 as u64;
    let mut v6031: u64 = v6030 & 8455104294 as u64 as u64;
    let mut v6032: u64 = v6029
        ^ 10529435170313120876 as u64 as u64;
    let mut v6033: u64 = v6032.wrapping_add(v6027);
    let mut v6034: u64 = profile_read((*s).ctx, (*s).v498, 4 as u64);
    let mut v6035: u32 = v6034 as u32;
    let mut v6036: u64 = v6033.wrapping_sub(v6031);
    let mut v6037: u64 = v6036
        .wrapping_add(7954182683693638554 as u64 as u64);
    let mut v6038: u64 = v6037 >> 16 as u64;
    let mut v6039: u64 = v6037 >> 15 as u64;
    let mut v6040: u64 = v6038
        ^ 9370594998841786945 as u64 as u64;
    let mut v6041: u64 = v6040.wrapping_add(v6036);
    let mut v6042: u64 = v6039
        & 539851618745212 as u64 as u64;
    let mut v6043: u64 = v6041.wrapping_sub(v6042);
    let mut v6044: u64 = v6043
        .wrapping_add(17030331758561403225 as u64 as u64);
    let mut v6045: u64 = v6044 >> 8 as u64;
    let mut v6046: u64 = v6044 >> 7 as u64;
    let mut v6047: u64 = v6045
        ^ 17510006695186169868 as u64 as u64;
    let mut v6048: u64 = v6047.wrapping_add(v6043);
    let mut v6049: u64 = v6046
        & 144092500136493030 as u64 as u64;
    (*s).v6050 = v6048.wrapping_sub(v6049);
    let mut v6051: u64 = (*s)
        .v6050
        .wrapping_add(3203368325472998066 as u64 as u64);
    let mut v6052: u32 = v6051 as u32;
    let mut v6053: u32 = ((v6052 as u64) << 1 as u64)
        as u32;
    let mut v6054: u32 = (v6053 as u64)
        .wrapping_add(1552457014 as u64 as u64) as u32;
    let mut v6055: u32 = (v6054 as u64
        & 2091418986 as u64 as u64) as u32;
    let mut v6056: u32 = (v6052 as u64)
        .wrapping_add(3969421648 as u64 as u64) as u32;
    let mut v6057: u32 = (v6056 as u64).wrapping_sub(v6055 as u64)
        as u32;
    let mut v6058: u64 = v6051 << 1 as u64;
    let mut v6059: u64 = v6058
        .wrapping_add(5312343545930295558 as u64 as u64);
    let mut v6060: u64 = v6059
        & 8036652547523308960 as u64 as u64;
    let mut v6061: u64 = v6051.wrapping_sub(v6060);
    let mut v6062: u64 = v6061
        .wrapping_add(11286184065154190163 as u64 as u64);
    let mut v6063: u64 = v5960 ^ v6062;
    let mut v6064: u64 = v6063
        ^ 3045263408976479334 as u64 as u64;
    let mut v6065: u64 = v6064.wrapping_add(v5951);
    let mut v6066: u64 = v6065
        ^ 18417395736651548670 as u64 as u64;
    let mut v6067: u64 = v6065 << 1 as u64;
    let mut v6068: u64 = v6067
        & 18388047399593545724 as u64 as u64;
    let mut v6069: u64 = v6068.wrapping_add(v6066);
    let mut v6070: u64 = v6069
        .wrapping_add(29348337058002946 as u64 as u64);
    let mut v6071: u64 = v6070 >> 32 as u64;
    let mut v6072: u64 = v6071 << 1 as u64;
    let mut v6073: u64 = v6072 & 7882423870 as u64 as u64;
    let mut v6074: u64 = v6071
        ^ 6701673454985666784 as u64 as u64;
    let mut v6075: u64 = v6074.wrapping_add(v6069);
    let mut v6076: u64 = v6075.wrapping_sub(v6073);
    let mut v6077: u64 = v6076
        .wrapping_add(11774418955781887778 as u64 as u64);
    let mut v6078: u64 = v6077 >> 16 as u64;
    let mut v6079: u64 = v6077 >> 15 as u64;
    let mut v6080: u64 = v6078
        ^ 12974134474459676704 as u64 as u64;
    let mut v6081: u64 = v6080.wrapping_add(v6076);
    let mut v6082: u64 = v6079
        & 346204082601918 as u64 as u64;
    let mut v6083: u64 = v6081.wrapping_sub(v6082);
    let mut v6084: u64 = v6083
        .wrapping_add(17247028555031762690 as u64 as u64);
    let mut v6085: u64 = v6084 >> 8 as u64;
    let mut v6086: u64 = v6084 >> 7 as u64;
    let mut v6087: u64 = v6085
        ^ 9297740884877939714 as u64 as u64;
    let mut v6088: u64 = v6086
        & 139492680105383930 as u64 as u64;
    let mut v6089: u64 = v6083
        .wrapping_add(12817638938279454966 as u64 as u64);
    let mut v6090: u64 = v6089.wrapping_add(v6087);
    let mut v6091: u64 = v6090.wrapping_sub(v6088);
    let mut v6092: u32 = v6091 as u32;
    let mut v6093: u32 = ((v6092 as u64) << 1 as u64)
        as u32;
    let mut v6094: u32 = (v6093 as u64)
        .wrapping_add(723072020 as u64 as u64) as u32;
    let mut v6095: u32 = (v6094 as u64
        & 591354386 as u64 as u64) as u32;
    let mut v6096: u32 = (v6092 as u64)
        .wrapping_add(3341567763 as u64 as u64) as u32;
    let mut v6097: u32 = (v6096 as u64).wrapping_sub(v6095 as u64)
        as u32;
    let mut v6098: u64 = v6091 << 1 as u64;
    let mut v6099: u64 = v6098
        .wrapping_add(1214198517239036412 as u64 as u64);
    let mut v6100: u64 = v6099
        & 12072671334953655298 as u64 as u64;
    let mut v6101: u64 = v6091.wrapping_sub(v6100);
    (*s).v6102 = v6101
        .wrapping_add(15866806962951121663 as u64 as u64);
    let mut v6103: u32 = (v6015 as u64 ^ v6035 as u64) as u32;
    let mut v6104: u32 = (v6103 as u64 ^ v6057 as u64) as u32;
    let mut v6105: u32 = (v6104 as u64 ^ v6097 as u64) as u32;
    let mut v6106: u32 = (v6105 as u64
        ^ 1579465825 as u64 as u64) as u32;
    let mut v6107: u64 = v6106 as u64;
    profile_write((*s).ctx, (*s).v498, 4 as u64, v6107);
    let mut v6109: u64 = (*s).v5885
        & 4294967294 as u64 as u64;
    let mut v6110: u8 = ((v6109
        == 549811388 as u64 as u64) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v6111: u64 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    let mut v6112: u32 = v6111 as u32;
    let mut v6113: u32 = (if v6110 as i32 != 0 {
        0 as u64
    } else {
        4294967290 as u64
    }) as u32;
    let mut v6114: u64 = (*s).v6102 << 1 as u64;
    let mut v6115: u32 = (v6113 as u64).wrapping_add(v6112 as u64)
        as u32;
    let mut v6116: u64 = v6115 as u64;
    profile_write((*s).ctx, (*s).v780, 8 as u64, v6116);
    let mut v6118: u64 = v6114
        ^ 12072671334953655298 as u64 as u64;
    let mut v6119: u64 = v6118 << 1 as u64;
    let mut v6120: u64 = v6119
        & 17472535612593501484 as u64 as u64;
    let mut v6121: u64 = v6118.wrapping_sub(v6120);
    let mut v6122: u64 = v6121
        .wrapping_add(8736267806296750743 as u64 as u64);
    let mut v6123: u64 = v6122
        & 10950901053490300392 as u64 as u64;
    let mut v6124: u64 = v6123
        ^ 18227914869943909855 as u64 as u64;
    let mut v6125: u64 = (*s).v6102
        ^ 10969056137066106101 as u64 as u64;
    let mut v6126: u64 = v6124.wrapping_add(v6125);
    let mut v6127: u64 = v6122 << 1 as u64;
    let mut v6128: u64 = v6127
        & 833962431529683600 as u64 as u64;
    let mut v6129: u64 = v6128
        ^ 149392846864580608 as u64 as u64;
    let mut v6130: u64 = v6126.wrapping_add(v6129);
    let mut v6131: u64 = profile_read((*s).ctx, (*s).v28, 4 as u64);
    let mut v6132: u64 = v6020 ^ v6131;
    let mut v6133: u64 = v6130 << 1 as u64;
    let mut v6134: u64 = v6133
        .wrapping_add(315287776908444994 as u64 as u64);
    let mut v6135: u64 = v6134
        & 2048367009418929206 as u64 as u64;
    let mut v6136: u64 = v6130
        .wrapping_add(2334748897770534076 as u64 as u64);
    (*s).v6137 = v6136.wrapping_sub(v6135);
    let mut v6138: u64 = v6132 ^ v6062;
    let mut v6139: u32 = v6110 as u32;
    let mut v6140: u32 = (v6112 as u64).wrapping_add(v6139 as u64)
        as u32;
    let mut v6141: u64 = v6138 ^ (*s).v6137;
    let mut v6142: u32 = v6141 as u32;
    let mut v6143: u64 = v6140 as i32 as u64;
    let mut v6144: u64 = v6143 << 2 as u64;
    let mut v6145: u64 = v6144.wrapping_add((*s).v61);
    let mut v6146: u64 = profile_read((*s).ctx, v6145, 4 as u64);
    let mut v6147: u32 = (v6142 as u64
        ^ 3985286441 as u64 as u64) as u32;
    let mut v6148: u64 = v6147 as u64;
    profile_write((*s).ctx, (*s).v28, 4 as u64, v6148);
    let mut v6150: u64 = v6146 & 4294967295 as u64 as u64;
    let mut v6151: u8 = ((v6150 == 1507 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v6151 != 0 {
        return 7 as u32
    } else {
        (*s).v68 = 165795 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_7(mut s: *mut forward_state) -> u32 {
    let mut v6153: u32 = (*s).v6005 as u32;
    let mut v6154: u32 = (v6153 as u64)
        .wrapping_add(3201667829 as u64 as u64) as u32;
    let mut v6155: u32 = ((v6154 as u64) << 1 as u64)
        as u32;
    let mut v6156: u32 = (v6155 as u64
        & 4248189806 as u64 as u64) as u32;
    let mut v6157: u32 = (v6154 as u64
        ^ 4271578551 as u64 as u64) as u32;
    let mut v6158: u32 = (v6156 as u64).wrapping_add(v6157 as u64)
        as u32;
    let mut v6159: u32 = ((v6158 as u64) << 1 as u64)
        as u32;
    let mut v6160: u32 = (v6159 as u64)
        .wrapping_add(1653033594 as u64 as u64) as u32;
    let mut v6161: u32 = (v6160 as u64
        & 1580864144 as u64 as u64) as u32;
    let mut v6162: u32 = (v6158 as u64)
        .wrapping_add(2690690693 as u64 as u64) as u32;
    let mut v6163: u32 = (v6162 as u64).wrapping_sub(v6161 as u64)
        as u32;
    let mut v6164: u32 = (*s).v6050 as u32;
    let mut v6165: u32 = (v6164 as u64)
        .wrapping_add(3268583757 as u64 as u64) as u32;
    let mut v6166: u32 = (v6165 as u64
        ^ 787465927 as u64 as u64) as u32;
    let mut v6167: u32 = ((v6165 as u64) << 1 as u64)
        as u32;
    let mut v6168: u32 = (v6167 as u64
        & 1574931854 as u64 as u64) as u32;
    let mut v6169: u32 = (v6168 as u64).wrapping_add(v6166 as u64)
        as u32;
    let mut v6170: u32 = ((v6169 as u64) << 1 as u64)
        as u32;
    let mut v6171: u32 = (v6170 as u64)
        .wrapping_add(2178807898 as u64 as u64) as u32;
    let mut v6172: u32 = (v6171 as u64
        & 4034201702 as u64 as u64) as u32;
    let mut v6173: u32 = (v6169 as u64)
        .wrapping_add(3106504800 as u64 as u64) as u32;
    let mut v6174: u32 = (v6173 as u64).wrapping_sub(v6172 as u64)
        as u32;
    let mut v6175: u32 = (*s).v6102 as u32;
    let mut v6176: u64 = (*s).v6137
        ^ 1024183504709464603 as u64 as u64;
    let mut v6177: u64 = v6176
        .wrapping_add(8867351449160329629 as u64 as u64);
    let mut v6178: u64 = v6177
        ^ 14699711798160211838 as u64 as u64;
    let mut v6179: u64 = v6177 << 1 as u64;
    let mut v6180: u64 = v6179
        & 10952679522610872060 as u64 as u64;
    let mut v6181: u64 = v6180.wrapping_add(v6178);
    let mut v6182: u64 = v6181
        .wrapping_add(3747032275549339778 as u64 as u64);
    let mut v6183: u64 = v6182 >> 24 as u64;
    let mut v6184: u64 = v6182 >> 23 as u64;
    let mut v6185: u64 = v6183
        ^ 9223367584991116180 as u64 as u64;
    let mut v6186: u64 = v6184
        & 2091388958504 as u64 as u64;
    let mut v6187: u64 = v6185.wrapping_add(v6181);
    let mut v6188: u64 = v6187.wrapping_add(v6186);
    let mut v6189: u64 = v6188
        .wrapping_add(12970408764267775214 as u64 as u64);
    let mut v6190: u64 = v6189 >> 13 as u64;
    let mut v6191: u64 = v6189 >> 12 as u64;
    let mut v6192: u64 = v6190
        ^ 9236973013955051520 as u64 as u64;
    let mut v6193: u64 = v6191
        & 4323243191042046 as u64 as u64;
    let mut v6194: u64 = v6192.wrapping_add(v6188);
    let mut v6195: u64 = v6194.wrapping_sub(v6193);
    let mut v6196: u64 = v6195
        .wrapping_add(3733435750312723694 as u64 as u64);
    let mut v6197: u64 = v6196 >> 5 as u64;
    let mut v6198: u64 = v6196 >> 4 as u64;
    let mut v6199: u64 = v6197
        ^ 3557843153939509022 as u64 as u64;
    let mut v6200: u64 = v6199.wrapping_add(v6195);
    let mut v6201: u64 = v6198
        & 198157280237936188 as u64 as u64;
    let mut v6202: u64 = v6200.wrapping_add(v6201);
    let mut v6203: u64 = v6202
        .wrapping_add(5295317874350351757 as u64 as u64);
    let mut v6204: u64 = v6202
        .wrapping_add(12752161025632589680 as u64 as u64);
    let mut v6205: u64 = v6204 >> 29 as u64;
    let mut v6206: u64 = v6204 >> 28 as u64;
    let mut v6207: u64 = v6205
        ^ 14272259174550210889 as u64 as u64;
    let mut v6208: u64 = v6206
        & 51493465452 as u64 as u64;
    let mut v6209: u64 = v6207.wrapping_add(v6203);
    let mut v6210: u64 = v6209.wrapping_sub(v6208);
    let mut v6211: u64 = v6210
        .wrapping_add(11631328050441578650 as u64 as u64);
    let mut v6212: u64 = v6211 >> 9 as u64;
    let mut v6213: u64 = v6211 >> 8 as u64;
    let mut v6214: u64 = v6212
        ^ 8069038166449565288 as u64 as u64;
    let mut v6215: u64 = v6213
        & 69232862441200848 as u64 as u64;
    let mut v6216: u64 = v6214
        .wrapping_add(11204955507720059384 as u64 as u64);
    let mut v6217: u64 = v6216.wrapping_add(v6215);
    let mut v6218: u64 = v6217.wrapping_add(v6210);
    let mut v6219: u64 = v6217 << 1 as u64;
    let mut v6220: u64 = v6218.wrapping_sub(v6219);
    let mut v6221: u64 = v6220
        .wrapping_add(12458577650901651706 as u64 as u64);
    let mut v6222: u64 = v6221 >> 4 as u64;
    let mut v6223: u64 = v6221 >> 3 as u64;
    let mut v6224: u64 = v6222
        ^ 17820743714226552700 as u64 as u64;
    let mut v6225: u64 = v6223
        & 1053842290247696120 as u64 as u64;
    let mut v6226: u64 = v6220
        .wrapping_add(13092051274071394395 as u64 as u64);
    let mut v6227: u64 = v6226.wrapping_add(v6224);
    let mut v6228: u64 = v6227.wrapping_add(v6225);
    let mut v6229: u64 = v6228 << 1 as u64;
    let mut v6230: u64 = v6229
        .wrapping_add(9208425509481288262 as u64 as u64);
    let mut v6231: u64 = v6230
        & 9203526362698618676 as u64 as u64;
    let mut v6232: u64 = v6228.wrapping_sub(v6231);
    let mut v6233: u64 = v6232
        .wrapping_add(4594289917662565565 as u64 as u64);
    let mut v6234: u64 = v6233 >> 29 as u64;
    let mut v6235: u64 = v6233 >> 28 as u64;
    let mut v6236: u64 = v6234
        ^ 18369909482854976321 as u64 as u64;
    let mut v6237: u64 = v6235
        & 57696844656 as u64 as u64;
    let mut v6238: u64 = v6237
        ^ 53363272048 as u64 as u64;
    let mut v6239: u64 = v6233
        ^ 14905558927595086214 as u64 as u64;
    let mut v6240: u64 = v6239
        .wrapping_add(76834565255070280 as u64 as u64);
    let mut v6241: u64 = v6240.wrapping_add(v6236);
    let mut v6242: u64 = v6241.wrapping_add(v6238);
    let mut v6243: u64 = v6242
        ^ 8354174932021644007 as u64 as u64;
    let mut v6244: u64 = v6242 << 1 as u64;
    let mut v6245: u64 = v6244
        & 16708349864043288014 as u64 as u64;
    let mut v6246: u64 = v6245.wrapping_add(v6243);
    let mut v6247: u64 = v6246
        .wrapping_add(10092569141687907609 as u64 as u64);
    let mut v6248: u64 = v6247 >> 9 as u64;
    let mut v6249: u64 = v6247 >> 8 as u64;
    let mut v6250: u64 = v6248
        ^ 6611278719719825407 as u64 as u64;
    let mut v6251: u64 = v6249
        & 36017730498838526 as u64 as u64;
    let mut v6252: u64 = v6250.wrapping_add(v6246);
    let mut v6253: u64 = v6252.wrapping_add(v6251);
    let mut v6254: u64 = v6253
        .wrapping_add(3481290421968082202 as u64 as u64);
    let mut v6255: u64 = v6254 >> 6 as u64;
    let mut v6256: u64 = v6254 >> 5 as u64;
    let mut v6257: u64 = v6255
        ^ 14141652783958647840 as u64 as u64;
    let mut v6258: u64 = v6256
        & 539732047253878718 as u64 as u64;
    let mut v6259: u64 = v6257.wrapping_add(v6253);
    let mut v6260: u64 = v6259.wrapping_sub(v6258);
    let mut v6261: u64 = v6260
        .wrapping_add(12232601040016791600 as u64 as u64);
    let mut v6262: u64 = v6260
        .wrapping_add(4693100574039644949 as u64 as u64);
    let mut v6263: u64 = v6262 >> 25 as u64;
    let mut v6264: u64 = v6262 >> 24 as u64;
    let mut v6265: u64 = v6263
        ^ 4629735805941845009 as u64 as u64;
    let mut v6266: u64 = v6264
        & 690245855196 as u64 as u64;
    let mut v6267: u32 = v6261 as u32;
    let mut v6268: u32 = ((v6267 as u64) << 1 as u64)
        as u32;
    let mut v6269: u32 = (v6268 as u64)
        .wrapping_add(782938516 as u64 as u64) as u32;
    let mut v6270: u32 = (v6269 as u64
        & 706839684 as u64 as u64) as u32;
    let mut v6271: u32 = (v6267 as u64)
        .wrapping_add(208018188 as u64 as u64) as u32;
    let mut v6272: u32 = (v6271 as u64).wrapping_sub(v6270 as u64)
        as u32;
    let mut v6273: u64 = v6265.wrapping_add(v6261);
    let mut v6274: u64 = v6273.wrapping_sub(v6266);
    let mut v6275: u64 = v6274
        .wrapping_add(6277507801790559956 as u64 as u64);
    let mut v6276: u64 = v6275 >> 14 as u64;
    let mut v6277: u64 = v6275 >> 13 as u64;
    let mut v6278: u64 = v6276
        ^ 14447529462653777366 as u64 as u64;
    let mut v6279: u64 = v6278.wrapping_add(v6274);
    let mut v6280: u64 = v6277
        & 2215515912137644 as u64 as u64;
    let mut v6281: u64 = v6279.wrapping_add(v6280);
    let mut v6282: u64 = v6281
        .wrapping_add(10276722412846334206 as u64 as u64);
    let mut v6283: u64 = v6282 >> 8 as u64;
    let mut v6284: u64 = v6282 >> 7 as u64;
    let mut v6285: u64 = v6283
        ^ 1180000459782882688 as u64 as u64;
    let mut v6286: u64 = v6285.wrapping_add(v6281);
    let mut v6287: u64 = v6284
        & 89957277723784446 as u64 as u64;
    let mut v6288: u64 = v6286.wrapping_sub(v6287);
    let mut v6289: u64 = profile_read((*s).ctx, (*s).v28, 4 as u64);
    let mut v6290: u32 = v6289 as u32;
    let mut v6291: u64 = v6288
        .wrapping_add(10882884728952253638 as u64 as u64);
    let mut v6292: u64 = v6288
        .wrapping_add(1983940674128113186 as u64 as u64);
    let mut v6293: u64 = v6292 >> 31 as u64;
    let mut v6294: u64 = v6293
        ^ 6845461464748128767 as u64 as u64;
    let mut v6295: u64 = v6293 << 1 as u64;
    let mut v6296: u64 = v6295 & 8118072318 as u64 as u64;
    let mut v6297: u64 = v6294.wrapping_add(v6291);
    let mut v6298: u64 = v6297.wrapping_add(v6296);
    let mut v6299: u64 = v6298
        .wrapping_add(2702338554137282397 as u64 as u64);
    let mut v6300: u64 = v6299 >> 13 as u64;
    let mut v6301: u64 = v6299 >> 12 as u64;
    let mut v6302: u64 = v6300
        ^ 16621658791342945783 as u64 as u64;
    let mut v6303: u64 = v6301
        & 2248733064260590 as u64 as u64;
    let mut v6304: u64 = v6302.wrapping_add(v6298);
    let mut v6305: u64 = v6304.wrapping_add(v6303);
    let mut v6306: u64 = v6305
        .wrapping_add(4527423836503888230 as u64 as u64);
    let mut v6307: u64 = v6306
        & 18013230278346014396 as u64 as u64;
    let mut v6308: u64 = v6306 >> 1 as u64;
    let mut v6309: u64 = v6308
        ^ 18229987176027783006 as u64 as u64;
    let mut v6310: u64 = v6307.wrapping_add(v6305);
    let mut v6311: u64 = v6310.wrapping_add(v6309);
    let mut v6312: u64 = v6311
        .wrapping_add(16903980829469830892 as u64 as u64);
    let mut v6313: u64 = v6312 >> 24 as u64;
    let mut v6314: u64 = v6312 >> 23 as u64;
    let mut v6315: u64 = v6313
        ^ 9105708203650318325 as u64 as u64;
    let mut v6316: u64 = v6314
        & 807283982314 as u64 as u64;
    let mut v6317: u64 = v6315.wrapping_add(v6311);
    let mut v6318: u64 = v6317.wrapping_add(v6316);
    let mut v6319: u64 = v6318
        .wrapping_add(7798272625819512567 as u64 as u64);
    let mut v6320: u64 = v6319 >> 12 as u64;
    let mut v6321: u64 = v6319 >> 11 as u64;
    let mut v6322: u64 = v6320
        ^ 9185627999537986991 as u64 as u64;
    let mut v6323: u64 = v6321
        & 5576718659091294 as u64 as u64;
    let mut v6324: u64 = v6322.wrapping_add(v6318);
    let mut v6325: u64 = v6324.wrapping_add(v6323);
    let mut v6326: u64 = v6325
        .wrapping_add(17059388699991077192 as u64 as u64);
    let mut v6327: u64 = v6326 >> 3 as u64;
    let mut v6328: u64 = v6326 >> 2 as u64;
    let mut v6329: u64 = v6327
        ^ 9520752587587584561 as u64 as u64;
    let mut v6330: u64 = v6328
        & 4016924916961770396 as u64 as u64;
    let mut v6331: u64 = v6329.wrapping_add(v6325);
    let mut v6332: u64 = v6331.wrapping_sub(v6330);
    let mut v6333: u64 = v6332
        .wrapping_add(11586589760346054244 as u64 as u64);
    let mut v6334: u32 = v6333 as u32;
    let mut v6335: u32 = ((v6334 as u64) << 1 as u64)
        as u32;
    let mut v6336: u32 = (v6335 as u64)
        .wrapping_add(1447436646 as u64 as u64) as u32;
    let mut v6337: u32 = (v6336 as u64
        & 1452162698 as u64 as u64) as u32;
    let mut v6338: u32 = (v6334 as u64)
        .wrapping_add(3597283320 as u64 as u64) as u32;
    let mut v6339: u32 = (v6338 as u64).wrapping_sub(v6337 as u64)
        as u32;
    let mut v6340: u64 = v6332
        .wrapping_add(15419175990733343338 as u64 as u64);
    let mut v6341: u64 = v6340 >> 29 as u64;
    let mut v6342: u64 = v6340 >> 28 as u64;
    let mut v6343: u64 = v6341
        ^ 1297744864075879440 as u64 as u64;
    let mut v6344: u64 = v6342
        & 34348652510 as u64 as u64;
    let mut v6345: u64 = v6343.wrapping_add(v6333);
    let mut v6346: u64 = v6345.wrapping_sub(v6344);
    let mut v6347: u64 = v6346
        .wrapping_add(2534841366311409654 as u64 as u64);
    let mut v6348: u64 = v6347 >> 12 as u64;
    let mut v6349: u64 = v6347 >> 11 as u64;
    let mut v6350: u64 = v6348
        ^ 10413450583444820005 as u64 as u64;
    let mut v6351: u64 = v6350.wrapping_add(v6346);
    let mut v6352: u64 = v6349
        & 6750709326274484 as u64 as u64;
    let mut v6353: u64 = v6351.wrapping_sub(v6352);
    let mut v6354: u64 = v6353
        .wrapping_add(10568134856576141265 as u64 as u64);
    let mut v6355: u64 = v6354 >> 2 as u64;
    let mut v6356: u64 = v6354 >> 1 as u64;
    let mut v6357: u64 = v6355
        ^ 7842156656359831663 as u64 as u64;
    let mut v6358: u64 = v6356
        & 6460941275864887518 as u64 as u64;
    let mut v6359: u64 = v6353
        .wrapping_add(15320278566460383587 as u64 as u64);
    let mut v6360: u64 = v6359.wrapping_add(v6357);
    let mut v6361: u64 = v6360.wrapping_add(v6358);
    let mut v6362: u64 = v6361 << 1 as u64;
    let mut v6363: u64 = v6362
        .wrapping_add(11704887414930955262 as u64 as u64);
    let mut v6364: u64 = v6363
        & 17489173142805416116 as u64 as u64;
    let mut v6365: u64 = v6361.wrapping_sub(v6364);
    let mut v6366: u64 = v6365
        .wrapping_add(14597030278868185689 as u64 as u64);
    let mut v6367: u64 = v6366 >> 29 as u64;
    let mut v6368: u64 = v6366 >> 28 as u64;
    let mut v6369: u64 = v6367
        ^ 4375210711819567556 as u64 as u64;
    let mut v6370: u64 = v6368
        & 68431067926 as u64 as u64;
    let mut v6371: u64 = v6370
        ^ 15569598486 as u64 as u64;
    let mut v6372: u64 = v6366
        ^ 4180285526858070383 as u64 as u64;
    let mut v6373: u64 = v6372
        .wrapping_add(14071533354106774133 as u64 as u64);
    let mut v6374: u64 = v6373.wrapping_add(v6369);
    let mut v6375: u64 = v6374.wrapping_add(v6371);
    let mut v6376: u64 = v6375
        ^ 4611685742200485810 as u64 as u64;
    let mut v6377: u64 = v6375 << 1 as u64;
    let mut v6378: u64 = v6377
        & 9223371484400971620 as u64 as u64;
    let mut v6379: u64 = v6378.wrapping_add(v6376);
    let mut v6380: u64 = v6379
        .wrapping_add(13835058331509065806 as u64 as u64);
    let mut v6381: u64 = v6380 >> 8 as u64;
    let mut v6382: u64 = v6380 >> 7 as u64;
    let mut v6383: u64 = v6381
        ^ 1173188343484384852 as u64 as u64;
    let mut v6384: u64 = v6382
        & 103581510320780118 as u64 as u64;
    let mut v6385: u64 = v6383.wrapping_add(v6379);
    let mut v6386: u64 = v6385.wrapping_sub(v6384);
    let mut v6387: u64 = v6386
        .wrapping_add(12661869988024680954 as u64 as u64);
    let mut v6388: u64 = v6387
        & 9223160791656134960 as u64 as u64;
    let mut v6389: u64 = v6387 >> 1 as u64;
    let mut v6390: u64 = v6389
        ^ 13835163677881484135 as u64 as u64;
    let mut v6391: u64 = v6386
        .wrapping_add(17273450383852748435 as u64 as u64);
    let mut v6392: u64 = v6391.wrapping_sub(v6388);
    let mut v6393: u64 = v6392.wrapping_add(v6390);
    let mut v6394: u64 = v6393 << 1 as u64;
    let mut v6395: u64 = v6394
        & 4624983917901904470 as u64 as u64;
    let mut v6396: u64 = v6393.wrapping_sub(v6395);
    let mut v6397: u64 = v6396
        .wrapping_add(2312491958950952235 as u64 as u64);
    let mut v6398: u64 = v6397 >> 25 as u64;
    let mut v6399: u64 = v6398
        ^ 612632832624094029 as u64 as u64;
    let mut v6400: u64 = v6398 << 1 as u64;
    let mut v6401: u64 = v6400
        & 1099510181804 as u64 as u64;
    let mut v6402: u64 = v6401
        ^ 18446743380130412919 as u64 as u64;
    let mut v6403: u64 = v6397
        ^ 11636333621146454505 as u64 as u64;
    let mut v6404: u64 = v6403
        .wrapping_add(17834111587874830296 as u64 as u64);
    let mut v6405: u64 = v6404.wrapping_add(v6399);
    let mut v6406: u64 = v6405.wrapping_add(v6402);
    let mut v6407: u64 = v6406
        ^ 8916845623999719423 as u64 as u64;
    let mut v6408: u64 = v6406 << 1 as u64;
    let mut v6409: u64 = v6408
        & 17833691247999438846 as u64 as u64;
    let mut v6410: u64 = v6409.wrapping_add(v6407);
    let mut v6411: u64 = v6410
        .wrapping_add(9529898449709832193 as u64 as u64);
    let mut v6412: u64 = v6411 >> 15 as u64;
    let mut v6413: u64 = v6411 >> 14 as u64;
    let mut v6414: u64 = v6412
        ^ 17851113678694514151 as u64 as u64;
    let mut v6415: u64 = v6413
        & 1067211316263886 as u64 as u64;
    let mut v6416: u64 = v6414.wrapping_add(v6410);
    let mut v6417: u64 = v6416.wrapping_add(v6415);
    let mut v6418: u64 = v6417
        .wrapping_add(10125528844724869658 as u64 as u64);
    let mut v6419: u64 = v6418 >> 7 as u64;
    let mut v6420: u64 = v6418 >> 6 as u64;
    let mut v6421: u32 = v6420 as u32;
    let mut v6422: u32 = (v6421 as u64
        & 3802670612 as u64 as u64) as u32;
    let mut v6423: u32 = v6419 as u32;
    let mut v6424: u32 = (v6423 as u64).wrapping_sub(v6422 as u64)
        as u32;
    let mut v6425: u32 = v6417 as u32;
    let mut v6426: u32 = (v6425 as u64)
        .wrapping_add(1087117850 as u64 as u64) as u32;
    let mut v6427: u32 = (v6426 as u64
        ^ 1048473963 as u64 as u64) as u32;
    let mut v6428: u32 = ((v6426 as u64) << 1 as u64)
        as u32;
    let mut v6429: u32 = (v6428 as u64
        & 2096947926 as u64 as u64) as u32;
    let mut v6430: u32 = (v6429 as u64).wrapping_add(v6427 as u64)
        as u32;
    let mut v6431: u32 = (v6424 as u64)
        .wrapping_add(1901335306 as u64 as u64) as u32;
    let mut v6432: u32 = (v6431 as u64
        ^ 2256260224 as u64 as u64) as u32;
    let mut v6433: u32 = (v6430 as u64).wrapping_add(v6432 as u64)
        as u32;
    let mut v6434: u32 = ((v6431 as u64) << 1 as u64)
        as u32;
    let mut v6435: u32 = (v6434 as u64
        & 3999252244 as u64 as u64) as u32;
    let mut v6436: u32 = (v6435 as u64
        ^ 3792184852 as u64 as u64) as u32;
    let mut v6437: u32 = (v6433 as u64).wrapping_add(v6436 as u64)
        as u32;
    let mut v6438: u32 = ((v6437 as u64) << 1 as u64)
        as u32;
    let mut v6439: u32 = (v6438 as u64)
        .wrapping_add(2493734422 as u64 as u64) as u32;
    let mut v6440: u32 = (v6439 as u64
        & 3655553914 as u64 as u64) as u32;
    let mut v6441: u32 = (v6437 as u64)
        .wrapping_add(927160520 as u64 as u64) as u32;
    let mut v6442: u32 = (v6441 as u64).wrapping_sub(v6440 as u64)
        as u32;
    let mut v6443: u32 = (v6339 as u64 ^ v6272 as u64) as u32;
    let mut v6444: u32 = (v6443 as u64 ^ v6442 as u64) as u32;
    let mut v6445: u32 = (v6444 as u64 ^ v6290 as u64) as u32;
    let mut v6446: u64 = v6445 as u64;
    let mut v6447: u32 = (v6445 as u64
        & 7 as u64 as u64) as u32;
    let mut v6448: u32 = (v6447 as u64
        ^ 1 as u64 as u64) as u32;
    let mut v6449: u32 = ((v6445 as u64) << 1 as u64)
        as u32;
    let mut v6450: u32 = (v6449 as u64
        & 4 as u64 as u64) as u32;
    let mut v6451: u32 = (v6448 as u64).wrapping_sub(v6450 as u64)
        as u32;
    let mut v6452: u32 = (v6451 as u64)
        .wrapping_add(3474109082 as u64 as u64) as u32;
    let mut v6453: u32 = (v6452 as u64
        ^ 1602367930 as u64 as u64) as u32;
    let mut v6454: u32 = ((v6453 as u64) << 1 as u64)
        as u32;
    let mut v6455: u32 = (v6454 as u64
        & 553649726 as u64 as u64) as u32;
    let mut v6456: u32 = (v6453 as u64).wrapping_sub(v6455 as u64)
        as u32;
    let mut v6457: u32 = (v6456 as u64)
        .wrapping_add(4293735199 as u64 as u64) as u32;
    let mut v6458: u64 = v6457 as u64;
    let mut v6459: u32 = (v6445 as u64
        ^ 3565491889 as u64 as u64) as u32;
    let mut v6460: u32 = (v6459 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v6461: u32 = (v6460 as u64
        ^ 5 as u64 as u64) as u32;
    let mut v6462: u32 = ((v6460 as u64) << 1 as u64)
        as u32;
    let mut v6463: u32 = (v6462 as u64
        & 2 as u64 as u64) as u32;
    let mut v6464: u32 = (v6463 as u64).wrapping_add(v6461 as u64)
        as u32;
    let mut v6465: u32 = (v6464 as u64)
        .wrapping_add(3 as u64 as u64) as u32;
    let mut v6466: u32 = (v6465 as u64
        & 7 as u64 as u64) as u32;
    let mut v6467: u32 = (v6464 as u64)
        .wrapping_mul(14 as u64 as u64) as u32;
    let mut v6468: u32 = (v6467 as u64
        & 8 as u64 as u64) as u32;
    let mut v6469: u32 = (v6466 as u64).wrapping_sub(v6468 as u64)
        as u32;
    profile_write((*s).ctx, (*s).v363, 8 as u64, v6458);
    let mut v6471: u32 = (v6457 as u64
        ^ 1347695307 as u64 as u64) as u32;
    let mut v6472: u64 = v6471 as u64;
    let mut v6473: u32 = (v6469 as u64)
        .wrapping_add(793750500 as u64 as u64) as u32;
    let mut v6474: u64 = v6473 as u64;
    let mut v6475: u8 = ((v6457
        == 1870508088 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v6476: u32 = (if v6475 as i32 != 0 {
        0 as u64
    } else {
        255 as u64
    }) as u32;
    profile_write((*s).ctx, (*s).v2764, 4 as u64, v6474);
    let mut v6478: u32 = (v6473 as u64
        ^ 793750500 as u64 as u64) as u32;
    let mut v6479: u64 = v6478 as u64;
    profile_write((*s).ctx, (*s).v1836, 4 as u64, v6479);
    let mut v6481: u32 = (v6478 as u64
        & 31 as u64 as u64) as u32;
    let mut v6482: u32 = ((v6476 as u64) << v6481) as u32;
    let mut v6483: u32 = ((v6482 as u64) << 1 as u64)
        as u32;
    let mut v6484: u32 = (v6483 as u64
        & 154552608 as u64 as u64) as u32;
    let mut v6485: u32 = (v6482 as u64).wrapping_sub(v6484 as u64)
        as u32;
    let mut v6486: u32 = (v6485 as u64)
        .wrapping_add(77276304 as u64 as u64) as u32;
    let mut v6487: u32 = (v6486 as u64
        ^ 4217690991 as u64 as u64) as u32;
    profile_write((*s).ctx, (*s).v3407, 4 as u64, v6472);
    let mut v6489: u32 = (if v6475 as i32 != 0 {
        0 as u64
    } else {
        v6487 as u64
    }) as u32;
    let mut v6490: u64 = profile_read((*s).ctx, (*s).v1571, 4 as u64);
    let mut v6491: u32 = v6490 as u32;
    let mut v6492: u8 = ((v6491
        == 3131649206 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v6493: u64 = profile_read((*s).ctx, (*s).v1389, 4 as u64);
    let mut v6494: u64 = profile_read((*s).ctx, (*s).v1384, 4 as u64);
    let mut v6495: u64 = if v6492 as i32 != 0 {
        v6494
    } else {
        v6493
    };
    let mut v6496: u32 = v6495 as u32;
    let mut v6497: u64 = profile_read((*s).ctx, (*s).v1281, 4 as u64);
    let mut v6498: u32 = v6497 as u32;
    let mut v6499: u8 = ((v6498
        == 4294967295 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v6500: u64 = profile_read((*s).ctx, (*s).v1768, 4 as u64);
    let mut v6501: u64 = profile_read((*s).ctx, (*s).v4774, 4 as u64);
    let mut v6502: u64 = if v6499 as i32 != 0 {
        v6501
    } else {
        v6500
    };
    let mut v6503: u64 = v6502 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1768, 4 as u64, v6503);
    let mut v6505: u64 = profile_read((*s).ctx, (*s).v1189, 8 as u64);
    let mut v6506: u64 = profile_read((*s).ctx, (*s).v2555, 4 as u64);
    let mut v6507: u64 = if v6499 as i32 != 0 {
        v6506
    } else {
        v6505
    };
    let mut v6508: u64 = v6507 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1189, 8 as u64, v6508);
    let mut v6510: u64 = profile_read((*s).ctx, (*s).v1499, 4 as u64);
    let mut v6511: u32 = v6510 as u32;
    let mut v6512: u32 = if v6499 as i32 != 0 {
        v6511
    } else {
        v6496
    };
    let mut v6513: u64 = v6512 as u64;
    (*s).v6514 = (*s)
        .v7
        .wrapping_add(18446744073709550136 as u64 as u64);
    profile_write((*s).ctx, (*s).v6514, 4 as u64, v6513);
    let mut v6516: u32 = if v6499 as i32 != 0 {
        v6496
    } else {
        v6511
    };
    let mut v6517: u64 = v6516 as u64;
    profile_write((*s).ctx, (*s).v1389, 4 as u64, v6517);
    let mut v6519: u64 = profile_read((*s).ctx, (*s).v2716, 4 as u64);
    let mut v6520: u64 = profile_read((*s).ctx, (*s).v4806, 4 as u64);
    let mut v6521: u64 = if v6499 as i32 != 0 {
        v6520
    } else {
        v6519
    };
    let mut v6522: u64 = v6521 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v2716, 4 as u64, v6522);
    let mut v6524: u64 = profile_read((*s).ctx, (*s).v674, 8 as u64);
    let mut v6525: u64 = profile_read((*s).ctx, (*s).v4768, 4 as u64);
    let mut v6526: u64 = if v6499 as i32 != 0 {
        v6525
    } else {
        v6524
    };
    let mut v6527: u64 = v6526 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v674, 8 as u64, v6527);
    let mut v6529: u64 = profile_read((*s).ctx, (*s).v687, 8 as u64);
    let mut v6530: u64 = profile_read((*s).ctx, (*s).v671, 4 as u64);
    let mut v6531: u64 = if v6499 as i32 != 0 {
        v6530
    } else {
        v6529
    };
    let mut v6532: u64 = v6531 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v687, 8 as u64, v6532);
    let mut v6534: u64 = profile_read((*s).ctx, (*s).v691, 4 as u64);
    let mut v6535: u64 = profile_read((*s).ctx, (*s).v681, 4 as u64);
    let mut v6536: u64 = if v6499 as i32 != 0 {
        v6535
    } else {
        v6534
    };
    let mut v6537: u64 = v6536 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v691, 4 as u64, v6537);
    let mut v6539: u64 = profile_read((*s).ctx, (*s).v945, 4 as u64);
    let mut v6540: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v6541: u64 = if v6499 as i32 != 0 {
        v6540
    } else {
        v6539
    };
    let mut v6542: u64 = v6541 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v945, 4 as u64, v6542);
    let mut v6544: u64 = profile_read((*s).ctx, (*s).v1394, 8 as u64);
    let mut v6545: u64 = profile_read((*s).ctx, (*s).v527, 4 as u64);
    let mut v6546: u64 = if v6499 as i32 != 0 {
        v6545
    } else {
        v6544
    };
    let mut v6547: u64 = v6546 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1394, 8 as u64, v6547);
    let mut v6549: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v6550: u32 = v6549 as u32;
    let mut v6551: u64 = profile_read((*s).ctx, (*s).v1578, 8 as u64);
    let mut v6552: u32 = v6551 as u32;
    let mut v6553: u32 = if v6499 as i32 != 0 {
        v6552
    } else {
        v6550
    };
    let mut v6554: u64 = v6553 as u64;
    profile_write((*s).ctx, (*s).v2555, 4 as u64, v6554);
    let mut v6556: u32 = if v6499 as i32 != 0 {
        v6550
    } else {
        v6552
    };
    let mut v6557: u64 = v6556 as u64;
    profile_write((*s).ctx, (*s).v1578, 8 as u64, v6557);
    let mut v6559: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v6560: u32 = v6559 as u32;
    let mut v6561: u64 = profile_read((*s).ctx, (*s).v1848, 4 as u64);
    let mut v6562: u32 = v6561 as u32;
    let mut v6563: u32 = if v6499 as i32 != 0 {
        v6562
    } else {
        v6560
    };
    let mut v6564: u64 = v6563 as u64;
    (*s).v6565 = (*s)
        .v7
        .wrapping_add(18446744073709550152 as u64 as u64);
    profile_write((*s).ctx, (*s).v6565, 4 as u64, v6564);
    let mut v6567: u32 = if v6499 as i32 != 0 {
        v6560
    } else {
        v6562
    };
    let mut v6568: u64 = v6567 as u64;
    profile_write((*s).ctx, (*s).v1848, 4 as u64, v6568);
    let mut v6570: u64 = profile_read((*s).ctx, (*s).v397, 8 as u64);
    let mut v6571: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v6572: u64 = if v6499 as i32 != 0 {
        v6571
    } else {
        v6570
    };
    let mut v6573: u64 = v6572 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v397, 8 as u64, v6573);
    let mut v6575: u64 = profile_read((*s).ctx, (*s).v3690, 8 as u64);
    let mut v6576: u32 = v6575 as u32;
    let mut v6577: u64 = profile_read((*s).ctx, (*s).v1285, 4 as u64);
    let mut v6578: u32 = v6577 as u32;
    let mut v6579: u32 = (v6578 as u64).wrapping_add(v6576 as u64)
        as u32;
    let mut v6580: u64 = v6579 as u64;
    profile_write((*s).ctx, (*s).v3690, 8 as u64, v6580);
    let mut v6582: u64 = profile_read((*s).ctx, (*s).v2455, 4 as u64);
    let mut v6583: u64 = profile_read((*s).ctx, (*s).v1075, 4 as u64);
    let mut v6584: u64 = v6583 ^ v6582;
    let mut v6585: u64 = profile_read((*s).ctx, (*s).v5231, 8 as u64);
    let mut v6586: u32 = v6585 as u32;
    let mut v6587: u32 = (v6586 as u64)
        .wrapping_add(3229509154 as u64 as u64) as u32;
    let mut v6588: u64 = v6587 as u64;
    profile_write((*s).ctx, (*s).v5231, 8 as u64, v6588);
    let mut v6590: u64 = profile_read((*s).ctx, (*s).v1720, 8 as u64);
    let mut v6591: u64 = v6590 & 4021018602 as u64 as u64;
    profile_write((*s).ctx, (*s).v1720, 8 as u64, v6591);
    let mut v6593: u64 = profile_read((*s).ctx, (*s).v4054, 4 as u64);
    let mut v6594: u64 = v6584 ^ v6593;
    let mut v6595: u32 = v6594 as u32;
    let mut v6596: u32 = (v6595 as u64
        ^ 490674282 as u64 as u64) as u32;
    let mut v6597: u64 = profile_read((*s).ctx, (*s).v4085, 1 as u64);
    let mut v6598: u64 = v6597 & 1 as u64 as u64;
    let mut v6599: u8 = ((v6598 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    let mut v6600: u64 = profile_read((*s).ctx, (*s).v2468, 4 as u64);
    let mut v6601: u32 = v6600 as u32;
    let mut v6602: u32 = if v6599 as i32 != 0 {
        v6596
    } else {
        v6601
    };
    let mut v6603: u64 = profile_read((*s).ctx, (*s).v2644, 8 as u64);
    let mut v6604: u64 = profile_read((*s).ctx, (*s).v4091, 4 as u64);
    let mut v6605: u64 = v6604 ^ v6603;
    let mut v6606: u64 = v6605 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v2644, 8 as u64, v6606);
    let mut v6608: u64 = profile_read((*s).ctx, (*s).v3950, 4 as u64);
    let mut v6609: u32 = v6608 as u32;
    let mut v6610: u8 = ((v6609
        == 3617452023 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v6611: u64 = profile_read((*s).ctx, (*s).v3285, 8 as u64);
    let mut v6612: u64 = profile_read((*s).ctx, (*s).v1862, 4 as u64);
    let mut v6613: u64 = if v6610 as i32 != 0 {
        v6612
    } else {
        v6611
    };
    let mut v6614: u64 = v6613 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3285, 8 as u64, v6614);
    let mut v6616: u64 = profile_read((*s).ctx, (*s).v3562, 4 as u64);
    let mut v6617: u64 = profile_read((*s).ctx, (*s).v4131, 4 as u64);
    let mut v6618: u64 = if v6610 as i32 != 0 {
        v6617
    } else {
        v6616
    };
    let mut v6619: u64 = v6618 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3562, 4 as u64, v6619);
    let mut v6621: u64 = profile_read((*s).ctx, (*s).v503, 4 as u64);
    let mut v6622: u64 = profile_read((*s).ctx, (*s).v219, 4 as u64);
    let mut v6623: u64 = if v6610 as i32 != 0 {
        v6622
    } else {
        v6621
    };
    let mut v6624: u64 = v6623 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v503, 4 as u64, v6624);
    let mut v6626: u64 = profile_read((*s).ctx, (*s).v2453, 4 as u64);
    let mut v6627: u32 = v6626 as u32;
    let mut v6628: u32 = if v6610 as i32 != 0 {
        v6602
    } else {
        v6627
    };
    let mut v6629: u64 = v6628 as u64;
    profile_write((*s).ctx, (*s).v2453, 4 as u64, v6629);
    let mut v6631: u64 = profile_read((*s).ctx, (*s).v3399, 4 as u64);
    let mut v6632: u64 = profile_read((*s).ctx, (*s).v1870, 4 as u64);
    let mut v6633: u64 = if v6610 as i32 != 0 {
        v6632
    } else {
        v6631
    };
    let mut v6634: u64 = v6633 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3399, 4 as u64, v6634);
    let mut v6636: u64 = profile_read((*s).ctx, (*s).v3550, 4 as u64);
    let mut v6637: u32 = v6636 as u32;
    let mut v6638: u64 = profile_read((*s).ctx, (*s).v3570, 4 as u64);
    let mut v6639: u32 = v6638 as u32;
    let mut v6640: u32 = if v6610 as i32 != 0 {
        v6639
    } else {
        v6637
    };
    let mut v6641: u64 = v6640 as u64;
    (*s).v6642 = (*s)
        .v7
        .wrapping_add(18446744073709549960 as u64 as u64);
    profile_write((*s).ctx, (*s).v6642, 4 as u64, v6641);
    let mut v6644: u32 = if v6610 as i32 != 0 {
        v6637
    } else {
        v6639
    };
    let mut v6645: u64 = v6644 as u64;
    profile_write((*s).ctx, (*s).v3570, 4 as u64, v6645);
    let mut v6647: u64 = profile_read((*s).ctx, (*s).v4033, 4 as u64);
    let mut v6648: u64 = profile_read((*s).ctx, (*s).v4018, 4 as u64);
    let mut v6649: u64 = if v6610 as i32 != 0 {
        v6648
    } else {
        v6647
    };
    let mut v6650: u64 = v6649 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v4033, 4 as u64, v6650);
    let mut v6652: u64 = profile_read((*s).ctx, (*s).v3975, 4 as u64);
    let mut v6653: u64 = profile_read((*s).ctx, (*s).v3986, 4 as u64);
    let mut v6654: u64 = if v6610 as i32 != 0 {
        v6653
    } else {
        v6652
    };
    let mut v6655: u64 = v6654 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3975, 4 as u64, v6655);
    let mut v6657: u64 = profile_read((*s).ctx, (*s).v1860, 4 as u64);
    let mut v6658: u64 = profile_read((*s).ctx, (*s).v3954, 4 as u64);
    let mut v6659: u64 = if v6610 as i32 != 0 {
        v6658
    } else {
        v6657
    };
    let mut v6660: u64 = v6659 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1860, 4 as u64, v6660);
    let mut v6662: u64 = v6202
        .wrapping_add(1855538707 as u64 as u64);
    let mut v6663: u64 = v6662.wrapping_add(v6203);
    let mut v6664: u32 = v6663 as u32;
    let mut v6665: u32 = (v6664 as u64
        & 2602151520 as u64 as u64) as u32;
    let mut v6666: u32 = v6203 as u32;
    let mut v6667: u32 = (v6666 as u64)
        .wrapping_add(2149746547 as u64 as u64) as u32;
    let mut v6668: u32 = (v6667 as u64).wrapping_sub(v6665 as u64)
        as u32;
    let mut v6669: u64 = profile_read((*s).ctx, (*s).v498, 4 as u64);
    let mut v6670: u32 = v6669 as u32;
    let mut v6671: u32 = v6233 as u32;
    let mut v6672: u32 = v6291 as u32;
    let mut v6673: u32 = ((v6672 as u64) << 1 as u64)
        as u32;
    let mut v6674: u32 = (v6673 as u64)
        .wrapping_add(1883151728 as u64 as u64) as u32;
    let mut v6675: u32 = (v6674 as u64
        & 3787223820 as u64 as u64) as u32;
    let mut v6676: u32 = (v6672 as u64)
        .wrapping_add(2835187774 as u64 as u64) as u32;
    let mut v6677: u32 = (v6676 as u64).wrapping_sub(v6675 as u64)
        as u32;
    let mut v6678: u32 = v6311 as u32;
    let mut v6679: u32 = ((v6678 as u64) << 1 as u64)
        as u32;
    let mut v6680: u32 = (v6679 as u64)
        .wrapping_add(3871777808 as u64 as u64) as u32;
    let mut v6681: u32 = (v6680 as u64
        & 3542588712 as u64 as u64) as u32;
    let mut v6682: u32 = (v6678 as u64)
        .wrapping_add(1559699612 as u64 as u64) as u32;
    let mut v6683: u32 = (v6682 as u64).wrapping_sub(v6681 as u64)
        as u32;
    let mut v6684: u32 = v6366 as u32;
    let mut v6685: u32 = (v6677 as u64 ^ v6668 as u64) as u32;
    let mut v6686: u32 = (v6685 as u64 ^ v6684 as u64) as u32;
    let mut v6687: u32 = (v6686 as u64 ^ v6670 as u64) as u32;
    let mut v6688: u64 = v6687 as u64;
    let mut v6689: u32 = v6397 as u32;
    let mut v6690: u32 = ((*s).v5338 as u64 ^ (*s).v5358 as u64)
        as u32;
    let mut v6691: u32 = (v6690 as u64 ^ (*s).v5402 as u64) as u32;
    let mut v6692: u32 = (v6691 as u64 ^ v6163 as u64) as u32;
    let mut v6693: u32 = (v6692 as u64 ^ v6174 as u64) as u32;
    let mut v6694: u32 = (v6693 as u64 ^ v6175 as u64) as u32;
    let mut v6695: u32 = (v6694 as u64 ^ v6671 as u64) as u32;
    let mut v6696: u32 = (v6695 as u64 ^ v6683 as u64) as u32;
    let mut v6697: u32 = (v6696 as u64 ^ v6689 as u64) as u32;
    let mut v6698: u32 = (v6697 as u64 ^ (*s).v5238 as u64) as u32;
    let mut v6699: u32 = (v6698 as u64
        ^ 4287703300 as u64 as u64) as u32;
    let mut v6700: u64 = v6699 as u64;
    let mut v6701: u32 = (v6687 as u64
        & 254 as u64 as u64) as u32;
    let mut v6702: u32 = (v6701 as u64
        ^ 218 as u64 as u64) as u32;
    let mut v6703: u32 = ((v6702 as u64) << 1 as u64)
        as u32;
    let mut v6704: u32 = (v6703 as u64
        & 468 as u64 as u64) as u32;
    let mut v6705: u32 = (v6702 as u64)
        .wrapping_add(1722569706 as u64 as u64) as u32;
    let mut v6706: u32 = (v6705 as u64).wrapping_sub(v6704 as u64)
        as u32;
    let mut v6707: u32 = (v6706 as u64
        ^ 780493794 as u64 as u64) as u32;
    let mut v6708: u32 = ((v6707 as u64) << 1 as u64)
        as u32;
    let mut v6709: u32 = (v6708 as u64
        & 1204392 as u64 as u64) as u32;
    let mut v6710: u32 = (v6707 as u64)
        .wrapping_add(311275604 as u64 as u64) as u32;
    let mut v6711: u32 = (v6710 as u64).wrapping_sub(v6709 as u64)
        as u32;
    let mut v6712: u32 = (v6711 as u64
        ^ 1520730280 as u64 as u64) as u32;
    let mut v6713: u64 = v6712 as u64;
    let mut v6714: u32 = (v6712 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v6715: u32 = (v6714 as u64
        & 1430323740 as u64 as u64) as u32;
    profile_write((*s).ctx, (*s).v949, 4 as u64, v6713);
    let mut v6717: u32 = (v6712 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v6718: u32 = (v6717 as u64).wrapping_sub(v6715 as u64)
        as u32;
    let mut v6719: u32 = (v6687 as u64
        & 4294967041 as u64 as u64) as u32;
    let mut v6720: u32 = (v6719 as u64
        ^ 3756615425 as u64 as u64) as u32;
    let mut v6721: u32 = ((v6720 as u64) << 1 as u64)
        as u32;
    let mut v6722: u32 = (v6721 as u64
        & 370742274 as u64 as u64) as u32;
    let mut v6723: u32 = (v6720 as u64)
        .wrapping_add(185371179 as u64 as u64) as u32;
    let mut v6724: u32 = (v6723 as u64).wrapping_sub(v6722 as u64)
        as u32;
    let mut v6725: u32 = (v6718 as u64)
        .wrapping_add(715161870 as u64 as u64) as u32;
    let mut v6726: u64 = v6725 as u64;
    let mut v6727: u32 = (v6725 as u64
        & 1849147584 as u64 as u64) as u32;
    let mut v6728: u32 = (v6727 as u64
        ^ 3152592703 as u64 as u64) as u32;
    let mut v6729: u32 = ((v6728 as u64) << 1 as u64)
        as u32;
    let mut v6730: u32 = (v6729 as u64
        & 208502784 as u64 as u64) as u32;
    let mut v6731: u32 = (v6730 as u64
        ^ 4251968429 as u64 as u64) as u32;
    let mut v6732: u32 = (v6728 as u64)
        .wrapping_add(125750826 as u64 as u64) as u32;
    let mut v6733: u32 = (v6732 as u64).wrapping_add(v6731 as u64)
        as u32;
    let mut v6734: u32 = (v6725 as u64 ^ v6733 as u64) as u32;
    let mut v6735: u32 = (v6734 as u64
        ^ 769543975 as u64 as u64) as u32;
    let mut v6736: u32 = (v6733 as u64
        ^ 4169216471 as u64 as u64) as u32;
    let mut v6737: u32 = (v6736 as u64).wrapping_add(v6735 as u64)
        as u32;
    profile_write((*s).ctx, (*s).v3954, 8 as u64, v6446);
    let mut v6739: u32 = (v6445 as u64
        & 4294967288 as u64 as u64) as u32;
    let mut v6740: u32 = (v6739 as u64
        ^ 3805370528 as u64 as u64) as u32;
    let mut v6741: u32 = ((v6740 as u64) << 1 as u64)
        as u32;
    let mut v6742: u32 = (v6741 as u64
        & 1355967712 as u64 as u64) as u32;
    let mut v6743: u32 = (v6740 as u64)
        .wrapping_add(677983862 as u64 as u64) as u32;
    let mut v6744: u32 = (v6743 as u64).wrapping_sub(v6742 as u64)
        as u32;
    let mut v6745: u32 = (v6486 as u64
        & 255 as u64 as u64) as u32;
    let mut v6746: u32 = (v6745 as u64
        ^ 31 as u64 as u64) as u32;
    let mut v6747: u32 = ((v6746 as u64) << 1 as u64)
        as u32;
    let mut v6748: u32 = (v6747 as u64
        & 322 as u64 as u64) as u32;
    let mut v6749: u32 = (v6746 as u64)
        .wrapping_add(526067105 as u64 as u64) as u32;
    let mut v6750: u32 = (v6749 as u64).wrapping_sub(v6748 as u64)
        as u32;
    let mut v6751: u32 = (v6750 as u64
        ^ 188285601 as u64 as u64) as u32;
    let mut v6752: u32 = ((v6751 as u64) << 1 as u64)
        as u32;
    let mut v6753: u32 = (v6752 as u64
        & 549473920 as u64 as u64) as u32;
    let mut v6754: u32 = (v6751 as u64)
        .wrapping_add(284714816 as u64 as u64) as u32;
    let mut v6755: u32 = (v6754 as u64).wrapping_sub(v6753 as u64)
        as u32;
    profile_write((*s).ctx, (*s).v219, 8 as u64, v6726);
    let mut v6757: u32 = (v6725 as u64
        ^ 715161870 as u64 as u64) as u32;
    let mut v6758: u64 = v6757 as u64;
    let mut v6759: u64 = profile_read((*s).ctx, (*s).v818, 8 as u64);
    let mut v6760: u32 = v6759 as u32;
    let mut v6761: u32 = (v6760 as u64
        ^ 1952392757 as u64 as u64) as u32;
    profile_write((*s).ctx, (*s).v1398, 4 as u64, v6758);
    let mut v6763: u32 = (v6757 as u64).wrapping_add(v6761 as u64)
        as u32;
    let mut v6764: u32 = (v6763 as u64
        ^ 4159174647 as u64 as u64) as u32;
    let mut v6765: u32 = ((v6763 as u64) << 1 as u64)
        as u32;
    let mut v6766: u32 = (v6765 as u64
        & 4023381998 as u64 as u64) as u32;
    let mut v6767: u32 = (v6766 as u64).wrapping_add(v6764 as u64)
        as u32;
    let mut v6768: u32 = (v6737 as u64
        ^ 1902439163 as u64 as u64) as u32;
    let mut v6769: u32 = (v6767 as u64).wrapping_add(v6768 as u64)
        as u32;
    let mut v6770: u32 = ((v6737 as u64) << 1 as u64)
        as u32;
    let mut v6771: u32 = (v6770 as u64
        & 3804878326 as u64 as u64) as u32;
    let mut v6772: u32 = (v6769 as u64).wrapping_add(v6771 as u64)
        as u32;
    let mut v6773: u64 = v6772 as u64;
    let mut v6774: u32 = (v6755 as u64
        ^ 77217999 as u64 as u64) as u32;
    let mut v6775: u64 = v6774 as u64;
    let mut v6776: u32 = (v6774 as u64)
        .wrapping_mul(3321888768 as u64 as u64) as u32;
    let mut v6777: u32 = (v6776 as u64
        & 2617245696 as u64 as u64) as u32;
    let mut v6778: u32 = (v6774 as u64)
        .wrapping_mul(1660944384 as u64 as u64) as u32;
    let mut v6779: u32 = (v6778 as u64)
        .wrapping_add(1324746866 as u64 as u64) as u32;
    let mut v6780: u32 = (v6779 as u64).wrapping_sub(v6777 as u64)
        as u32;
    let mut v6781: u32 = (v6698 as u64
        ^ 3817941252 as u64 as u64) as u32;
    let mut v6782: u32 = (v6780 as u64
        ^ 1324746866 as u64 as u64) as u32;
    let mut v6783: u32 = (v6782 as u64 & v6781 as u64) as u32;
    let mut v6784: u32 = (v6687 as u64
        ^ 2529975107 as u64 as u64) as u32;
    let mut v6785: u64 = v6784 as u64;
    profile_write((*s).ctx, (*s).v3698, 4 as u64, v6785);
    let mut v6787: u32 = (v6784 as u64 & v6489 as u64) as u32;
    let mut v6788: u32 = ((v6787 as u64) << 1 as u64)
        as u32;
    let mut v6789: u32 = (v6788 as u64
        & 220 as u64 as u64) as u32;
    let mut v6790: u32 = (v6787 as u64).wrapping_sub(v6789 as u64)
        as u32;
    let mut v6791: u8 = v6790 as u8;
    let mut v6792: u8 = (v6791 as u64)
        .wrapping_add(238 as u64 as u64) as u8;
    let mut v6793: u8 = (v6792 as u64
        ^ 119 as u64 as u64) as u8;
    let mut v6794: u32 = v6793 as u32;
    let mut v6795: u8 = ((v6793 as u64) << 1 as u64)
        as u8;
    let mut v6796: u8 = (v6795 as u64
        & 134 as u64 as u64) as u8;
    let mut v6797: u32 = v6796 as u32;
    let mut v6798: u32 = (v6794 as u64)
        .wrapping_add(2153554499 as u64 as u64) as u32;
    let mut v6799: u32 = (v6798 as u64).wrapping_sub(v6797 as u64)
        as u32;
    let mut v6800: u32 = (v6687 as u64 >> 16 as u64)
        as u32;
    let mut v6801: u32 = (v6687 as u64 >> 8 as u64)
        as u32;
    let mut v6802: u32 = (v6800 as u64 ^ v6801 as u64) as u32;
    let mut v6803: u32 = (v6802 as u64 ^ v6687 as u64) as u32;
    let mut v6804: u32 = (v6803 as u64
        & 255 as u64 as u64) as u32;
    let mut v6805: u32 = ((v6803 as u64) << 1 as u64)
        as u32;
    let mut v6806: u32 = (v6805 as u64
        & 424 as u64 as u64) as u32;
    let mut v6807: u32 = (v6804 as u64)
        .wrapping_add(1215090388 as u64 as u64) as u32;
    let mut v6808: u32 = (v6807 as u64).wrapping_sub(v6806 as u64)
        as u32;
    let mut v6809: u32 = (v6808 as u64
        ^ 3985336 as u64 as u64) as u32;
    let mut v6810: u32 = ((v6809 as u64) << 1 as u64)
        as u32;
    let mut v6811: u32 = (v6810 as u64
        & 2157970202 as u64 as u64) as u32;
    let mut v6812: u32 = (v6809 as u64)
        .wrapping_add(1442518413 as u64 as u64) as u32;
    let mut v6813: u32 = (v6812 as u64).wrapping_sub(v6811 as u64)
        as u32;
    (*s).v6814 = (*s)
        .v7
        .wrapping_add(18446744073709550288 as u64 as u64);
    profile_write((*s).ctx, (*s).v6814, 8 as u64, v6688);
    let mut v6816: u32 = (v6687 as u64 >> 24 as u64)
        as u32;
    let mut v6817: u32 = (v6699 as u64 >> 16 as u64)
        as u32;
    let mut v6818: u32 = (v6699 as u64 >> 8 as u64)
        as u32;
    let mut v6819: u32 = (v6817 as u64 ^ v6818 as u64) as u32;
    let mut v6820: u32 = (v6819 as u64 ^ v6699 as u64) as u32;
    let mut v6821: u32 = (v6820 as u64
        & 255 as u64 as u64) as u32;
    let mut v6822: u32 = (v6821 as u64
        ^ 15 as u64 as u64) as u32;
    let mut v6823: u32 = ((v6822 as u64) << 1 as u64)
        as u32;
    let mut v6824: u32 = (v6823 as u64
        & 414 as u64 as u64) as u32;
    let mut v6825: u32 = (v6822 as u64)
        .wrapping_add(69962447 as u64 as u64) as u32;
    let mut v6826: u32 = (v6825 as u64).wrapping_sub(v6824 as u64)
        as u32;
    let mut v6827: u32 = (v6826 as u64
        ^ 4057695 as u64 as u64) as u32;
    let mut v6828: u32 = ((v6827 as u64) << 1 as u64)
        as u32;
    let mut v6829: u32 = (v6828 as u64
        & 2130626 as u64 as u64) as u32;
    let mut v6830: u32 = (v6827 as u64)
        .wrapping_add(2065193313 as u64 as u64) as u32;
    let mut v6831: u32 = (v6830 as u64).wrapping_sub(v6829 as u64)
        as u32;
    profile_write((*s).ctx, (*s).v671, 8 as u64, v6700);
    let mut v6833: u32 = (v6816 as u64 ^ v6813 as u64) as u32;
    let mut v6834: u32 = (v6833 as u64
        ^ 497751236 as u64 as u64) as u32;
    let mut v6835: u32 = (v6834 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v6836: u32 = (v6834 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v6837: u32 = (v6836 as u64
        & 1240728450 as u64 as u64) as u32;
    let mut v6838: u32 = (v6835 as u64).wrapping_sub(v6837 as u64)
        as u32;
    let mut v6839: u32 = (v6698 as u64 >> 24 as u64)
        as u32;
    let mut v6840: u32 = (v6839 as u64 ^ v6831 as u64) as u32;
    let mut v6841: u32 = (v6840 as u64
        ^ 2131638581 as u64 as u64) as u32;
    let mut v6842: u32 = (v6841 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v6843: u32 = (v6841 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v6844: u32 = (v6843 as u64
        & 1151139502 as u64 as u64) as u32;
    let mut v6845: u32 = (v6842 as u64).wrapping_sub(v6844 as u64)
        as u32;
    let mut v6846: u32 = (v6838 as u64)
        .wrapping_add(620364225 as u64 as u64) as u32;
    let mut v6847: u32 = (v6845 as u64)
        .wrapping_add(575569751 as u64 as u64) as u32;
    let mut v6848: u32 = (v6846 as u64 ^ v6847 as u64) as u32;
    let mut v6849: u64 = v6848 as u64;
    (*s).v6850 = (*s)
        .v7
        .wrapping_add(18446744073709549992 as u64 as u64);
    profile_write((*s).ctx, (*s).v6850, 4 as u64, v6849);
    let mut v6852: u32 = (v6848 as u64
        ^ 3396907610 as u64 as u64) as u32;
    let mut v6853: u32 = (v6852 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v6854: u32 = (v6853 as u64
        ^ 2835346747 as u64 as u64) as u32;
    let mut v6855: u32 = (v6846 as u64
        ^ 399061746 as u64 as u64) as u32;
    let mut v6856: u32 = ((v6853 as u64) << 1 as u64)
        as u32;
    let mut v6857: u32 = (v6856 as u64
        & 1375726198 as u64 as u64) as u32;
    let mut v6858: u32 = (v6855 as u64)
        .wrapping_add(1459620549 as u64 as u64) as u32;
    let mut v6859: u32 = (v6858 as u64).wrapping_add(v6854 as u64)
        as u32;
    let mut v6860: u32 = (v6859 as u64).wrapping_add(v6857 as u64)
        as u32;
    let mut v6861: u32 = ((v6860 as u64) << 1 as u64)
        as u32;
    let mut v6862: u32 = (v6861 as u64
        & 2602236850 as u64 as u64) as u32;
    let mut v6863: u32 = (v6847 as u64
        ^ 3719397544 as u64 as u64) as u32;
    let mut v6864: u32 = ((v6863 as u64) << 1 as u64)
        as u32;
    let mut v6865: u32 = (v6864 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v6866: u32 = (v6865 as u64
        & 1557758848 as u64 as u64) as u32;
    let mut v6867: u32 = (v6863 as u64)
        .wrapping_add(778879425 as u64 as u64) as u32;
    let mut v6868: u32 = (v6867 as u64).wrapping_sub(v6866 as u64)
        as u32;
    let mut v6869: u32 = (v6860 as u64)
        .wrapping_add(1301118425 as u64 as u64) as u32;
    let mut v6870: u32 = (v6869 as u64).wrapping_sub(v6862 as u64)
        as u32;
    let mut v6871: u32 = (v6868 as u64 ^ v6870 as u64) as u32;
    let mut v6872: u32 = (v6871 as u64 ^ v6847 as u64) as u32;
    let mut v6873: u32 = (v6872 as u64
        ^ 1102037838 as u64 as u64) as u32;
    let mut v6874: u32 = (v6873 as u64).wrapping_add(v6855 as u64)
        as u32;
    let mut v6875: u32 = (v6874 as u64)
        .wrapping_add(2088247775 as u64 as u64) as u32;
    let mut v6876: u64 = v6875 as u64;
    profile_write((*s).ctx, (*s).v1285, 8 as u64, v6876);
    let mut v6878: u64 = profile_read((*s).ctx, (*s).v34, 8 as u64);
    let mut v6879: u64 = v6878
        .wrapping_add(8 as u64 as u64);
    let mut v6880: u64 = profile_read((*s).ctx, v6879, 8 as u64);
    let mut v6881: u64 = v6880 << 3 as u64;
    let mut v6882: u64 = v6881 & 8 as u64 as u64;
    let mut v6883: u64 = v6882.wrapping_add(v6878);
    let mut v6884: u64 = profile_read((*s).ctx, v6883, 4 as u64);
    (*s).v6885 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    let mut v6886: u64 = (*s).v6885 << 32 as u64;
    let mut v6887: u64 = (v6886 as i64 >> 30 as u64)
        as u64;
    let mut v6888: u64 = v6887.wrapping_add((*s).v61);
    let mut v6889: u64 = profile_read((*s).ctx, v6888, 4 as u64);
    let mut v6890: u32 = (v6724 as u64
        ^ 36274787 as u64 as u64) as u32;
    let mut v6891: u64 = v6890 as u64;
    let mut v6892: u32 = (v6744 as u64
        ^ 141049334 as u64 as u64) as u32;
    let mut v6893: u64 = v6892 as u64;
    let mut v6894: u32 = ((v6783 as u64) << 1 as u64)
        as u32;
    let mut v6895: u64 = v6894 as u64;
    profile_write((*s).ctx, (*s).v685, 4 as u64, v6895);
    let mut v6897: u32 = (v6783 as u64)
        .wrapping_add(1917459518 as u64 as u64) as u32;
    let mut v6898: u64 = v6897 as u64;
    profile_write((*s).ctx, (*s).v466, 8 as u64, v6898);
    let mut v6900: u32 = (v6799 as u64
        ^ 46965339 as u64 as u64) as u32;
    let mut v6901: u64 = v6900 as u64;
    profile_write((*s).ctx, (*s).v427, 8 as u64, v6901);
    let mut v6903: u32 = ((v6900 as u64) << 1 as u64)
        as u32;
    let mut v6904: u32 = (v6903 as u64
        & 2097220 as u64 as u64) as u32;
    let mut v6905: u64 = v6904 as u64;
    profile_write((*s).ctx, (*s).v527, 4 as u64, v6905);
    let mut v6907: u32 = ((v6874 as u64) << 1 as u64)
        as u32;
    let mut v6908: u64 = v6907 as u64;
    profile_write((*s).ctx, (*s).v681, 4 as u64, v6908);
    let mut v6910: u64 = v6884 << 3 as u64;
    let mut v6911: u64 = v6910 & 8 as u64 as u64;
    let mut v6912: u64 = v6911 ^ 8 as u64 as u64;
    let mut v6913: u64 = v6912.wrapping_add(v6878);
    let mut v6914: u64 = profile_read((*s).ctx, v6913, 4 as u64);
    profile_write((*s).ctx, (*s).v1287, 8 as u64, v6878);
    let mut v6916: u64 = v6914 << 3 as u64;
    let mut v6917: u64 = v6916 & 8 as u64 as u64;
    let mut v6918: u64 = v6917 ^ 8 as u64 as u64;
    let mut v6919: u64 = v6918.wrapping_add(v6878);
    let mut v6920: u64 = profile_read((*s).ctx, v6919, 4 as u64);
    (*s).v6921 = profile_read((*s).ctx, (*s).v23, 8 as u64);
    (*s).v6922 = profile_read((*s).ctx, (*s).v931, 8 as u64);
    let mut v6923: u64 = profile_read((*s).ctx, (*s).v710, 4 as u64);
    let mut v6924: u32 = v6923 as u32;
    let mut v6925: u32 = (v6924 as u64
        ^ 3042467654 as u64 as u64) as u32;
    let mut v6926: u64 = v6925 as u64;
    profile_write((*s).ctx, (*s).v28, 4 as u64, v6926);
    let mut v6928: u64 = v6920 & 1 as u64 as u64;
    let mut v6929: u64 = v6928
        .wrapping_add(2060617513 as u64 as u64);
    profile_write((*s).ctx, (*s).v498, 4 as u64, v6929);
    profile_write((*s).ctx, (*s).v745, 8 as u64, v6891);
    let mut v6932: u32 = ((v6890 as u64) << 1 as u64)
        as u32;
    let mut v6933: u64 = v6932 as u64;
    profile_write((*s).ctx, (*s).v392, 4 as u64, v6933);
    profile_write((*s).ctx, (*s).v307, 8 as u64, v6893);
    let mut v6936: u32 = ((v6892 as u64) << 1 as u64)
        as u32;
    let mut v6937: u64 = v6936 as u64;
    profile_write((*s).ctx, (*s).v818, 4 as u64, v6937);
    profile_write((*s).ctx, (*s).v319, 4 as u64, v6775);
    let mut v6940: u32 = (v6774 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v6941: u64 = v6940 as u64;
    profile_write((*s).ctx, (*s).v822, 4 as u64, v6941);
    profile_write((*s).ctx, (*s).v4131, 8 as u64, v6773);
    let mut v6944: u32 = ((v6772 as u64) << 1 as u64)
        as u32;
    let mut v6945: u32 = (v6944 as u64)
        .wrapping_add(761674268 as u64 as u64) as u32;
    let mut v6946: u64 = v6945 as u64;
    profile_write((*s).ctx, (*s).v1870, 4 as u64, v6946);
    let mut v6948: u64 = v6889 & 4294967295 as u64 as u64;
    let mut v6949: u8 = ((v6948 == 4093 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v6949 != 0 {
        return 8 as u32
    } else {
        (*s).v68 = 166633 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_8(mut s: *mut forward_state) -> u32 {
    let mut v6951: u32 = (*s).v6922 as u32;
    let mut v6952: u32 = (*s).v6921 as u32;
    let mut v6953: u32 = (v6952 as u64
        ^ 159690647 as u64 as u64) as u32;
    let mut v6954: u64 = v6953 as u64;
    let mut v6955: u32 = (*s).v6885 as u32;
    (*s).v6956 = (v6955 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    profile_write((*s).ctx, (*s).v780, 4 as u64, v6954);
    let mut v6958: u64 = profile_read((*s).ctx, (*s).v498, 4 as u64);
    let mut v6959: u32 = v6958 as u32;
    let mut v6960: u8 = ((v6959
        == 2060617512 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v6961: u64 = profile_read((*s).ctx, (*s).v1287, 8 as u64);
    let mut v6962: u64 = profile_read((*s).ctx, v6961, 8 as u64);
    let mut v6963: u64 = v6962
        ^ 12080808863958804391 as u64 as u64;
    let mut v6964: u64 = v6963
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v6965: u64 = v6963
        .wrapping_mul(567144805671546414 as u64 as u64);
    let mut v6966: u64 = v6965
        & 3088835390030296060 as u64 as u64;
    let mut v6967: u64 = v6964.wrapping_sub(v6966);
    let mut v6968: u64 = v6967
        .wrapping_add(1544417695015148030 as u64 as u64);
    let mut v6969: u64 = v6968
        ^ 5142561615801654610 as u64 as u64;
    let mut v6970: u64 = v6968 << 1 as u64;
    let mut v6971: u64 = v6970
        & 12067634757492186366 as u64 as u64;
    let mut v6972: u64 = v6971
        ^ 2396126975126832218 as u64 as u64;
    let mut v6973: u64 = v6972.wrapping_add(v6969);
    let mut v6974: u64 = v6973
        .wrapping_add(12412926694963458433 as u64 as u64);
    let mut v6975: u64 = v6974 >> 32 as u64;
    let mut v6976: u64 = v6975
        ^ 2743277182041856144 as u64 as u64;
    let mut v6977: u64 = v6975 << 1 as u64;
    let mut v6978: u64 = v6977 & 8454393566 as u64 as u64;
    let mut v6979: u64 = v6976.wrapping_add(v6973);
    let mut v6980: u64 = v6979.wrapping_sub(v6978);
    let mut v6981: u64 = v6980
        .wrapping_add(9669649512921602289 as u64 as u64);
    let mut v6982: u64 = v6981 >> 16 as u64;
    let mut v6983: u64 = v6981 >> 15 as u64;
    let mut v6984: u64 = v6982
        ^ 77724768170086917 as u64 as u64;
    let mut v6985: u64 = v6984.wrapping_add(v6980);
    let mut v6986: u64 = v6983
        & 487600757529588 as u64 as u64;
    let mut v6987: u64 = v6985.wrapping_sub(v6986);
    let mut v6988: u64 = v6987
        .wrapping_add(9591924744751515372 as u64 as u64);
    let mut v6989: u64 = v6988 >> 8 as u64;
    let mut v6990: u64 = v6988 >> 7 as u64;
    let mut v6991: u64 = v6989
        ^ 2306997231229658502 as u64 as u64;
    let mut v6992: u64 = v6990
        & 141806744043926770 as u64 as u64;
    let mut v6993: u64 = v6987
        .wrapping_add(7284927513521856870 as u64 as u64);
    let mut v6994: u64 = v6993.wrapping_add(v6991);
    let mut v6995: u64 = v6994.wrapping_sub(v6992);
    let mut v6996: u64 = v6995 << 1 as u64;
    let mut v6997: u64 = v6996
        & 13823426094298778416 as u64 as u64;
    let mut v6998: u64 = v6995.wrapping_sub(v6997);
    let mut v6999: u64 = v6998
        .wrapping_add(6911713047149389208 as u64 as u64);
    let mut v7000: u64 = v6999 << 1 as u64;
    let mut v7001: u64 = v7000
        ^ 13823426094298778416 as u64 as u64;
    let mut v7002: u64 = v7001 << 1 as u64;
    let mut v7003: u64 = v7002
        & 5056516071277054944 as u64 as u64;
    let mut v7004: u64 = v7001.wrapping_sub(v7003);
    let mut v7005: u64 = v7004
        .wrapping_add(2528258035638527472 as u64 as u64);
    let mut v7006: u64 = v7005
        & 10950901053490300392 as u64 as u64;
    let mut v7007: u64 = v7005 << 1 as u64;
    let mut v7008: u64 = v7006
        ^ 4390648410432501469 as u64 as u64;
    let mut v7009: u64 = v7007
        & 3454283424912179792 as u64 as u64;
    let mut v7010: u64 = v7009
        ^ 441370428766749248 as u64 as u64;
    let mut v7011: u64 = v6999
        ^ 10671247826003650412 as u64 as u64;
    let mut v7012: u64 = v7011
        .wrapping_add(13835445909217414339 as u64 as u64);
    let mut v7013: u64 = v7012.wrapping_add(v7008);
    let mut v7014: u64 = v7013.wrapping_add(v7010);
    let mut v7015: u64 = v7014
        ^ 8986877376426564303 as u64 as u64;
    let mut v7016: u64 = v7014 << 1 as u64;
    let mut v7017: u64 = v7016
        & 17973754752853128606 as u64 as u64;
    let mut v7018: u64 = v7017.wrapping_add(v7015);
    let mut v7019: u32 = v7018 as u32;
    let mut v7020: u32 = ((v7019 as u64) << 1 as u64)
        as u32;
    let mut v7021: u32 = (v7020 as u64)
        .wrapping_add(70470242 as u64 as u64) as u32;
    let mut v7022: u32 = (v7021 as u64
        & 921306810 as u64 as u64) as u32;
    let mut v7023: u32 = (v7019 as u64)
        .wrapping_add(495888526 as u64 as u64) as u32;
    let mut v7024: u32 = (v7023 as u64).wrapping_sub(v7022 as u64)
        as u32;
    let mut v7025: u64 = v7018 << 1 as u64;
    let mut v7026: u64 = v7025
        .wrapping_add(11423890374346723402 as u64 as u64);
    let mut v7027: u64 = v7026
        & 14049919269607797618 as u64 as u64;
    let mut v7028: u64 = v7018.wrapping_sub(v7027);
    let mut v7029: u64 = v7028
        .wrapping_add(12736904821977260510 as u64 as u64);
    let mut v7030: u64 = v7029 ^ v6968;
    let mut v7031: u64 = v7030
        ^ 820827042440941944 as u64 as u64;
    let mut v7032: u64 = v7030 << 1 as u64;
    let mut v7033: u64 = v7032
        & 18369826637991535230 as u64 as u64;
    let mut v7034: u64 = v7033
        ^ 16728242922139041806 as u64 as u64;
    let mut v7035: u64 = v7034.wrapping_add(v7031);
    let mut v7036: u64 = v7035
        .wrapping_add(9261830754713784001 as u64 as u64);
    let mut v7037: u64 = v7036 >> 32 as u64;
    let mut v7038: u64 = v7037 << 1 as u64;
    let mut v7039: u64 = v7038 & 8296200888 as u64 as u64;
    let mut v7040: u64 = v7037
        ^ 9585003885278331555 as u64 as u64;
    let mut v7041: u64 = v7040.wrapping_add(v7035);
    let mut v7042: u64 = v7041.wrapping_sub(v7039);
    let mut v7043: u64 = v7042
        .wrapping_add(18123570943145004062 as u64 as u64);
    let mut v7044: u64 = v7043 >> 16 as u64;
    let mut v7045: u64 = v7043 >> 15 as u64;
    let mut v7046: u64 = v7044
        ^ 2344708823821348868 as u64 as u64;
    let mut v7047: u64 = v7046.wrapping_add(v7042);
    let mut v7048: u64 = v7045
        & 518414310252534 as u64 as u64;
    let mut v7049: u64 = v7047.wrapping_sub(v7048);
    let mut v7050: u64 = v7049
        .wrapping_add(15778862119323655194 as u64 as u64);
    let mut v7051: u64 = v7050 >> 8 as u64;
    let mut v7052: u64 = v7050 >> 7 as u64;
    let mut v7053: u64 = v7051
        ^ 11322236932161014808 as u64 as u64;
    let mut v7054: u64 = v7053.wrapping_add(v7049);
    let mut v7055: u64 = v7052
        & 125725851663198158 as u64 as u64;
    let mut v7056: u64 = v7054.wrapping_sub(v7055);
    let mut v7057: u64 = v7056
        .wrapping_add(13566556434814119661 as u64 as u64);
    let mut v7058: u32 = v7057 as u32;
    let mut v7059: u32 = ((v7058 as u64) << 1 as u64)
        as u32;
    let mut v7060: u32 = (v7059 as u64)
        .wrapping_add(1862353450 as u64 as u64) as u32;
    let mut v7061: u32 = (v7024 as u64 ^ v6951 as u64) as u32;
    let mut v7062: u32 = (v7060 as u64
        & 1453163520 as u64 as u64) as u32;
    let mut v7063: u64 = v7057 << 1 as u64;
    let mut v7064: u64 = v7063
        .wrapping_add(3681939611677642234 as u64 as u64);
    let mut v7065: u32 = (v7058 as u64)
        .wrapping_add(584016661 as u64 as u64) as u32;
    let mut v7066: u32 = (v7065 as u64).wrapping_sub(v7062 as u64)
        as u32;
    let mut v7067: u64 = v7064
        & 8336319448886586248 as u64 as u64;
    let mut v7068: u32 = v7056 as u32;
    let mut v7069: u32 = (v7068 as u64)
        .wrapping_add(3655553026 as u64 as u64) as u32;
    let mut v7070: u64 = v7057.wrapping_sub(v7067);
    let mut v7071: u64 = v7070
        .wrapping_add(6009129530282114241 as u64 as u64);
    let mut v7072: u64 = v7071 ^ v6968;
    let mut v7073: u64 = v7072
        ^ 6424727090662411085 as u64 as u64;
    let mut v7074: u64 = v7072 << 1 as u64;
    let mut v7075: u64 = v7074
        & 16951372308356763374 as u64 as u64;
    let mut v7076: u64 = v7075
        ^ 5272889431969859684 as u64 as u64;
    let mut v7077: u64 = v7076.wrapping_add(v7073);
    let mut v7078: u64 = v7077
        .wrapping_add(9971057919531169929 as u64 as u64);
    let mut v7079: u64 = v7078 >> 32 as u64;
    let mut v7080: u64 = v7079 << 1 as u64;
    let mut v7081: u64 = v7080 & 7509893076 as u64 as u64;
    let mut v7082: u64 = v7079
        ^ 13979388782536822805 as u64 as u64;
    let mut v7083: u64 = v7082.wrapping_add(v7077);
    let mut v7084: u32 = (v7069 as u64
        ^ 3721232325 as u64 as u64) as u32;
    let mut v7085: u32 = ((v7069 as u64) << 1 as u64)
        as u32;
    let mut v7086: u32 = (v7085 as u64
        & 3147497354 as u64 as u64) as u32;
    let mut v7087: u32 = (v7086 as u64).wrapping_add(v7084 as u64)
        as u32;
    let mut v7088: u64 = v7083.wrapping_sub(v7081);
    let mut v7089: u32 = ((v7087 as u64) << 1 as u64)
        as u32;
    let mut v7090: u32 = (v7089 as u64)
        .wrapping_add(606242398 as u64 as u64) as u32;
    let mut v7091: u32 = (v7090 as u64
        & 1335644222 as u64 as u64) as u32;
    let mut v7092: u64 = v7088
        .wrapping_add(14438413210703898740 as u64 as u64);
    let mut v7093: u64 = v7092 >> 16 as u64;
    let mut v7094: u64 = v7092 >> 15 as u64;
    let mut v7095: u64 = v7093
        ^ 11593461848594186249 as u64 as u64;
    let mut v7096: u64 = v7095.wrapping_add(v7088);
    let mut v7097: u64 = v7094
        & 421934282047468 as u64 as u64;
    let mut v7098: u64 = v7096.wrapping_sub(v7097);
    let mut v7099: u64 = v7098
        .wrapping_add(2844951362109712491 as u64 as u64);
    let mut v7100: u64 = v7099 >> 8 as u64;
    let mut v7101: u64 = v7099 >> 7 as u64;
    let mut v7102: u64 = v7100
        ^ 6648581344182472722 as u64 as u64;
    let mut v7103: u64 = v7102.wrapping_add(v7098);
    let mut v7104: u64 = v7101
        & 105549802689650650 as u64 as u64;
    let mut v7105: u64 = v7103.wrapping_sub(v7104);
    let mut v7106: u64 = profile_read((*s).ctx, (*s).v28, 4 as u64);
    let mut v7107: u64 = v6999 ^ v7106;
    let mut v7108: u32 = v7107 as u32;
    let mut v7109: u32 = (v7087 as u64)
        .wrapping_add(3118426958 as u64 as u64) as u32;
    let mut v7110: u32 = (v7109 as u64).wrapping_sub(v7091 as u64)
        as u32;
    let mut v7111: u64 = v7105
        .wrapping_add(937169565235809540 as u64 as u64);
    let mut v7112: u32 = v7105 as u32;
    let mut v7113: u32 = (v7112 as u64)
        .wrapping_add(226957401 as u64 as u64) as u32;
    let mut v7114: u32 = (v7061 as u64 ^ v7110 as u64) as u32;
    let mut v7115: u32 = (v7113 as u64
        ^ 484302445 as u64 as u64) as u32;
    let mut v7116: u32 = ((v7113 as u64) << 1 as u64)
        as u32;
    let mut v7117: u32 = (v7116 as u64
        & 968604890 as u64 as u64) as u32;
    let mut v7118: u32 = (v7117 as u64).wrapping_add(v7115 as u64)
        as u32;
    let mut v7119: u32 = v7111 as u32;
    let mut v7120: u32 = ((v7119 as u64) << 1 as u64)
        as u32;
    let mut v7121: u32 = (v7120 as u64)
        .wrapping_add(4004386474 as u64 as u64) as u32;
    let mut v7122: u32 = (v7121 as u64
        & 2845792538 as u64 as u64) as u32;
    let mut v7123: u32 = (v7119 as u64)
        .wrapping_add(1277605858 as u64 as u64) as u32;
    let mut v7124: u32 = (v7123 as u64).wrapping_sub(v7122 as u64)
        as u32;
    let mut v7125: u32 = ((v7118 as u64) << 1 as u64)
        as u32;
    let mut v7126: u32 = (v7125 as u64)
        .wrapping_add(2785134862 as u64 as u64) as u32;
    let mut v7127: u32 = (v7126 as u64
        & 3005788606 as u64 as u64) as u32;
    let mut v7128: u64 = v7111 << 1 as u64;
    let mut v7129: u64 = v7128
        .wrapping_add(890987966294991482 as u64 as u64);
    let mut v7130: u64 = v7129
        & 2216960964317275016 as u64 as u64;
    let mut v7131: u64 = v7111.wrapping_sub(v7130);
    let mut v7132: u32 = (v7118 as u64)
        .wrapping_add(2895461734 as u64 as u64) as u32;
    let mut v7133: u32 = (v7132 as u64).wrapping_sub(v7127 as u64)
        as u32;
    (*s).v7134 = (v7114 as u64 ^ v7133 as u64) as u32;
    let mut v7135: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v7136: u64 = v7029 ^ v7135;
    (*s).v7137 = v7131
        .wrapping_add(7318581988340368129 as u64 as u64);
    let mut v7138: u32 = (v7066 as u64 ^ v7108 as u64) as u32;
    let mut v7139: u32 = (v7138 as u64 ^ v7124 as u64) as u32;
    let mut v7140: u32 = (v7139 as u64
        ^ 4215589653 as u64 as u64) as u32;
    let mut v7141: u64 = v7140 as u64;
    profile_write((*s).ctx, (*s).v28, 4 as u64, v7141);
    let mut v7143: u64 = v7136 ^ v7071;
    let mut v7144: u64 = v7143 ^ (*s).v7137;
    let mut v7145: u32 = v7144 as u32;
    let mut v7146: u32 = (v7145 as u64
        ^ 889003449 as u64 as u64) as u32;
    (*s).v7147 = v7146 as u64;
    let mut v7148: u64 = profile_read((*s).ctx, (*s).v498, 4 as u64);
    let mut v7149: u32 = v7148 as u32;
    let mut v7150: u8 = ((v7149
        > 2060617514 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    (*s).v7151 = ((if v6960 as i32 != 0 {
        1 as u64
    } else {
        v7150 as u64
    }) as u8 as i32 & 1 as i32) as u8;
    let mut v7152: u32 = (*s).v7151 as u32;
    let mut v7153: u32 = ((*s).v6956 as u64).wrapping_add(v7152 as u64)
        as u32;
    let mut v7154: u64 = v7153 as i32 as u64;
    let mut v7155: u64 = v7154 << 2 as u64;
    let mut v7156: u64 = v7155.wrapping_add((*s).v61);
    let mut v7157: u64 = profile_read((*s).ctx, v7156, 4 as u64);
    let mut v7158: u64 = v7157 & 4294967295 as u64 as u64;
    let mut v7159: u8 = ((v7158 == 1545 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v7159 != 0 {
        return 9 as u32
    } else {
        (*s).v68 = 166935 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_9(mut s: *mut forward_state) -> u32 {
    let mut v7161: u32 = (if (*s).v7151 as i32 != 0 {
        0 as u64
    } else {
        4 as u64
    }) as u32;
    let mut v7162: u8 = (((*s).v7151 as u64
        ^ 1 as u64 as u64) as u8 as i32
        & 1 as i32) as u8;
    let mut v7163: u32 = v7162 as u32;
    let mut v7164: u32 = (v7161 as u64 | v7163 as u64) as u32;
    let mut v7165: u32 = ((v7164 as u64) << 1 as u64)
        as u32;
    let mut v7166: u32 = ((*s).v6956 as u64).wrapping_add(v7163 as u64)
        as u32;
    let mut v7167: u32 = (v7166 as u64).wrapping_add(v7165 as u64)
        as u32;
    let mut v7168: u32 = (v7167 as u64)
        .wrapping_add(4294967294 as u64 as u64) as u32;
    let mut v7169: u64 = v7168 as u64;
    profile_write((*s).ctx, (*s).v498, 8 as u64, v7169);
    let mut v7171: u64 = profile_read((*s).ctx, (*s).v392, 4 as u64);
    let mut v7172: u64 = v7171 & 1717919244 as u64 as u64;
    profile_write((*s).ctx, (*s).v392, 4 as u64, v7172);
    let mut v7174: u64 = profile_read((*s).ctx, (*s).v818, 4 as u64);
    let mut v7175: u64 = v7174 & 1931402048 as u64 as u64;
    profile_write((*s).ctx, (*s).v818, 4 as u64, v7175);
    let mut v7177: u64 = profile_read((*s).ctx, (*s).v319, 4 as u64);
    let mut v7178: u32 = v7177 as u32;
    let mut v7179: u32 = (v7178 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v7180: u32 = (v7179 as u64)
        .wrapping_add(1781345007 as u64 as u64) as u32;
    let mut v7181: u64 = v7180 as u64;
    profile_write((*s).ctx, (*s).v1862, 4 as u64, v7181);
    let mut v7183: u64 = profile_read((*s).ctx, (*s).v1870, 4 as u64);
    let mut v7184: u32 = v7183 as u32;
    let mut v7185: u32 = (v7184 as u64
        & 2657370406 as u64 as u64) as u32;
    let mut v7186: u64 = profile_read((*s).ctx, (*s).v4131, 8 as u64);
    let mut v7187: u32 = v7186 as u32;
    let mut v7188: u64 = profile_read((*s).ctx, (*s).v685, 4 as u64);
    let mut v7189: u32 = v7188 as u32;
    let mut v7190: u32 = (v7189 as u64
        & 3834919036 as u64 as u64) as u32;
    let mut v7191: u64 = profile_read((*s).ctx, (*s).v466, 8 as u64);
    let mut v7192: u32 = v7191 as u32;
    let mut v7193: u32 = (v7192 as u64).wrapping_sub(v7190 as u64)
        as u32;
    let mut v7194: u64 = v7193 as u64;
    profile_write((*s).ctx, (*s).v466, 8 as u64, v7194);
    let mut v7196: u64 = profile_read((*s).ctx, (*s).v427, 8 as u64);
    let mut v7197: u32 = v7196 as u32;
    let mut v7198: u64 = profile_read((*s).ctx, (*s).v527, 4 as u64);
    let mut v7199: u32 = v7198 as u32;
    let mut v7200: u32 = (v7197 as u64)
        .wrapping_add(275968034 as u64 as u64) as u32;
    let mut v7201: u32 = (v7200 as u64).wrapping_sub(v7199 as u64)
        as u32;
    let mut v7202: u64 = v7201 as u64;
    profile_write((*s).ctx, (*s).v427, 8 as u64, v7202);
    let mut v7204: u64 = profile_read((*s).ctx, (*s).v681, 4 as u64);
    let mut v7205: u32 = v7204 as u32;
    let mut v7206: u32 = (v7205 as u64
        & 4176495550 as u64 as u64) as u32;
    let mut v7207: u64 = profile_read((*s).ctx, (*s).v1285, 8 as u64);
    let mut v7208: u32 = v7207 as u32;
    let mut v7209: u32 = (v7208 as u64).wrapping_sub(v7206 as u64)
        as u32;
    let mut v7210: u64 = v7209 as u64;
    profile_write((*s).ctx, (*s).v1285, 8 as u64, v7210);
    let mut v7212: u64 = profile_read((*s).ctx, (*s).v6814, 8 as u64);
    let mut v7213: u32 = v7212 as u32;
    let mut v7214: u32 = (v7213 as u64
        ^ 2329918167 as u64 as u64) as u32;
    let mut v7215: u64 = v7214 as u64;
    profile_write((*s).ctx, (*s).v1870, 4 as u64, v7215);
    let mut v7217: u64 = profile_read((*s).ctx, (*s).v745, 8 as u64);
    let mut v7218: u32 = v7217 as u32;
    let mut v7219: u32 = (v7218 as u64)
        .wrapping_add(858959766 as u64 as u64) as u32;
    let mut v7220: u64 = v7219 as u64;
    profile_write((*s).ctx, (*s).v745, 8 as u64, v7220);
    let mut v7222: u64 = profile_read((*s).ctx, (*s).v307, 8 as u64);
    let mut v7223: u32 = v7222 as u32;
    let mut v7224: u32 = (v7223 as u64)
        .wrapping_add(965701031 as u64 as u64) as u32;
    let mut v7225: u64 = v7224 as u64;
    profile_write((*s).ctx, (*s).v307, 8 as u64, v7225);
    let mut v7227: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v7228: u64 = v7227 & 3562690014 as u64 as u64;
    profile_write((*s).ctx, (*s).v822, 4 as u64, v7228);
    let mut v7230: u32 = (v7187 as u64).wrapping_sub(v7185 as u64)
        as u32;
    let mut v7231: u32 = (v7230 as u64)
        .wrapping_add(3857005985 as u64 as u64) as u32;
    let mut v7232: u64 = v7231 as u64;
    profile_write((*s).ctx, (*s).v4131, 8 as u64, v7232);
    let mut v7234: u64 = profile_read((*s).ctx, (*s).v34, 8 as u64);
    profile_write((*s).ctx, (*s).v319, 8 as u64, v7234);
    let mut v7236: u64 = v7167 as i32 as u64;
    let mut v7237: u64 = v7236 << 2 as u64;
    let mut v7238: u64 = v7237.wrapping_add((*s).v61);
    let mut v7239: u64 = profile_read((*s).ctx, v7238, 4 as u64);
    profile_write((*s).ctx, (*s).v1287, 8 as u64, 259450288733502 as u64);
    let mut v7241: u64 = v7239 & 4294967295 as u64 as u64;
    let mut v7242: u8 = ((v7241 == 295 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v7242 != 0 {
        return 10 as u32
    } else {
        (*s).v68 = 166985 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_10(mut s: *mut forward_state) -> u32 {
    profile_write((*s).ctx, (*s).v780, 4 as u64, (*s).v7147);
    let mut v7245: u64 = profile_read((*s).ctx, (*s).v319, 8 as u64);
    let mut v7246: u64 = v7245
        .wrapping_add(8 as u64 as u64);
    let mut v7247: u64 = profile_read((*s).ctx, v7246, 8 as u64);
    let mut v7248: u64 = v7247
        ^ 12080808863958804391 as u64 as u64;
    let mut v7249: u64 = v7248
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v7250: u64 = v7248
        .wrapping_mul(567144805671546414 as u64 as u64);
    let mut v7251: u64 = v7250
        & 6916486968784860532 as u64 as u64;
    let mut v7252: u64 = v7249.wrapping_sub(v7251);
    let mut v7253: u64 = v7252
        .wrapping_add(3458243484392430266 as u64 as u64);
    let mut v7254: u64 = (*s).v7137 ^ v7253;
    let mut v7255: u64 = v7254
        ^ 2349817977865628542 as u64 as u64;
    let mut v7256: u64 = v7255
        .wrapping_add(1 as u64 as u64);
    let mut v7257: u64 = v7256
        ^ 8962138921963612670 as u64 as u64;
    let mut v7258: u64 = v7256 << 1 as u64;
    let mut v7259: u64 = v7258
        & 17924277843927225340 as u64 as u64;
    let mut v7260: u64 = v7259.wrapping_add(v7257);
    let mut v7261: u64 = v7260
        .wrapping_add(9484605151745938946 as u64 as u64);
    let mut v7262: u64 = v7261 >> 32 as u64;
    let mut v7263: u64 = v7261 >> 31 as u64;
    let mut v7264: u64 = v7262
        ^ 9657077157960091656 as u64 as u64;
    let mut v7265: u64 = v7263 & 4269797358 as u64 as u64;
    let mut v7266: u64 = v7264.wrapping_add(v7260);
    let mut v7267: u64 = v7266.wrapping_sub(v7265);
    let mut v7268: u64 = v7267
        .wrapping_add(18274272067495398906 as u64 as u64);
    let mut v7269: u64 = v7268 >> 16 as u64;
    let mut v7270: u64 = v7269
        ^ 12758838481829055038 as u64 as u64;
    let mut v7271: u64 = v7269 << 1 as u64;
    let mut v7272: u64 = v7270.wrapping_add(v7267);
    let mut v7273: u64 = v7271
        & 281474976541570 as u64 as u64;
    let mut v7274: u64 = v7272.wrapping_sub(v7273);
    let mut v7275: u64 = v7274
        .wrapping_add(5515433585666343868 as u64 as u64);
    let mut v7276: u64 = v7275 >> 8 as u64;
    let mut v7277: u64 = v7275 >> 7 as u64;
    let mut v7278: u64 = v7276
        ^ 9804477135983738880 as u64 as u64;
    let mut v7279: u64 = v7277
        & 134826494424776702 as u64 as u64;
    let mut v7280: u64 = v7278.wrapping_add(v7274);
    (*s).v7281 = v7280.wrapping_sub(v7279);
    let mut v7282: u64 = (*s)
        .v7281
        .wrapping_add(17096399700785213287 as u64 as u64);
    let mut v7283: u32 = v7282 as u32;
    let mut v7284: u32 = ((v7283 as u64) << 1 as u64)
        as u32;
    let mut v7285: u32 = (v7284 as u64)
        .wrapping_add(193079466 as u64 as u64) as u32;
    let mut v7286: u32 = (v7285 as u64
        & 1814855988 as u64 as u64) as u32;
    let mut v7287: u64 = v7282 << 1 as u64;
    let mut v7288: u64 = v7287
        .wrapping_add(16024403752194487418 as u64 as u64);
    let mut v7289: u32 = (v7283 as u64)
        .wrapping_add(1003967727 as u64 as u64) as u32;
    let mut v7290: u32 = (v7289 as u64).wrapping_sub(v7286 as u64)
        as u32;
    let mut v7291: u64 = v7288
        & 9381397824984803148 as u64 as u64;
    let mut v7292: u64 = v7282.wrapping_sub(v7291);
    (*s).v7293 = v7292
        .wrapping_add(12702900788589645283 as u64 as u64);
    let mut v7294: u64 = v7253 ^ (*s).v7293;
    let mut v7295: u64 = v7294
        ^ 7991237241801189660 as u64 as u64;
    let mut v7296: u64 = v7295
        .wrapping_add(1 as u64 as u64);
    let mut v7297: u64 = v7296
        ^ 9133276623843478974 as u64 as u64;
    let mut v7298: u64 = v7296 << 1 as u64;
    let mut v7299: u64 = v7298
        & 18266553247686957948 as u64 as u64;
    let mut v7300: u64 = v7299.wrapping_add(v7297);
    let mut v7301: u64 = v7300
        .wrapping_add(9313467449866072642 as u64 as u64);
    let mut v7302: u64 = v7301 >> 32 as u64;
    let mut v7303: u64 = v7301 >> 31 as u64;
    let mut v7304: u64 = v7302
        ^ 11533896820301582368 as u64 as u64;
    let mut v7305: u64 = v7303 & 4225064894 as u64 as u64;
    let mut v7306: u64 = v7304.wrapping_add(v7300);
    let mut v7307: u64 = v7306.wrapping_sub(v7305);
    let mut v7308: u64 = v7307
        .wrapping_add(16226314703274041890 as u64 as u64);
    let mut v7309: u64 = v7308 >> 16 as u64;
    let mut v7310: u64 = v7308 >> 15 as u64;
    let mut v7311: u64 = v7309
        ^ 12997391451913486345 as u64 as u64;
    let mut v7312: u64 = v7311.wrapping_add(v7307);
    let mut v7313: u64 = v7310
        & 557095308951532 as u64 as u64;
    let mut v7314: u64 = v7312.wrapping_sub(v7313);
    let mut v7315: u64 = v7314
        .wrapping_add(3228923251360555545 as u64 as u64);
    let mut v7316: u64 = v7315 >> 8 as u64;
    let mut v7317: u64 = v7315 >> 7 as u64;
    let mut v7318: u64 = v7316
        ^ 5192968782130335761 as u64 as u64;
    let mut v7319: u64 = v7318.wrapping_add(v7314);
    let mut v7320: u64 = v7317
        & 134471165276807132 as u64 as u64;
    (*s).v7321 = v7319.wrapping_sub(v7320);
    let mut v7322: u64 = (*s)
        .v7321
        .wrapping_add(17303058175779014774 as u64 as u64);
    let mut v7323: u64 = (*s)
        .v7321
        .wrapping_add(273816474 as u64 as u64);
    let mut v7324: u64 = v7323.wrapping_add(v7322);
    let mut v7325: u32 = v7324 as u32;
    let mut v7326: u64 = profile_read((*s).ctx, (*s).v28, 4 as u64);
    let mut v7327: u32 = v7326 as u32;
    let mut v7328: u32 = (v7325 as u64
        & 1000651092 as u64 as u64) as u32;
    let mut v7329: u32 = v7322 as u32;
    let mut v7330: u32 = (v7329 as u64)
        .wrapping_add(3328075324 as u64 as u64) as u32;
    let mut v7331: u32 = (v7330 as u64).wrapping_sub(v7328 as u64)
        as u32;
    let mut v7332: u64 = v7322 << 1 as u64;
    let mut v7333: u64 = v7332
        .wrapping_add(661417262985715444 as u64 as u64);
    let mut v7334: u64 = v7333
        & 885671930522277026 as u64 as u64;
    let mut v7335: u64 = v7322.wrapping_sub(v7334);
    (*s).v7336 = v7335
        .wrapping_add(10573377385912195531 as u64 as u64);
    let mut v7337: u64 = v7253 ^ (*s).v7336;
    let mut v7338: u64 = v7337
        ^ 3016113049689739499 as u64 as u64;
    let mut v7339: u64 = v7338
        .wrapping_add(1 as u64 as u64);
    let mut v7340: u64 = v7339
        ^ 1422007651825218543 as u64 as u64;
    let mut v7341: u64 = v7339 << 1 as u64;
    let mut v7342: u64 = v7341
        & 2844015303650437086 as u64 as u64;
    let mut v7343: u64 = v7342.wrapping_add(v7340);
    let mut v7344: u64 = v7343
        .wrapping_add(17024736421884333073 as u64 as u64);
    let mut v7345: u64 = v7344 >> 32 as u64;
    let mut v7346: u64 = v7345 << 1 as u64;
    let mut v7347: u64 = v7346 & 8053030614 as u64 as u64;
    let mut v7348: u64 = v7345
        ^ 12394486716931522708 as u64 as u64;
    let mut v7349: u64 = v7348.wrapping_add(v7343);
    let mut v7350: u64 = v7349.wrapping_sub(v7347);
    let mut v7351: u64 = v7350
        .wrapping_add(4630249704952810365 as u64 as u64);
    let mut v7352: u64 = v7351 >> 16 as u64;
    let mut v7353: u64 = v7352
        ^ 145955787768463712 as u64 as u64;
    let mut v7354: u64 = v7352 << 1 as u64;
    let mut v7355: u64 = v7353.wrapping_add(v7350);
    let mut v7356: u64 = profile_read((*s).ctx, (*s).v1287, 8 as u64);
    let mut v7357: u64 = v7354 & v7356;
    let mut v7358: u64 = v7355.wrapping_sub(v7357);
    let mut v7359: u64 = v7358
        .wrapping_add(4484293917184346653 as u64 as u64);
    let mut v7360: u64 = v7359 >> 8 as u64;
    let mut v7361: u64 = v7359 >> 7 as u64;
    let mut v7362: u64 = v7360
        ^ 9369185976846713283 as u64 as u64;
    let mut v7363: u64 = v7362.wrapping_add(v7358);
    let mut v7364: u64 = v7361
        & 140717684243692664 as u64 as u64;
    (*s).v7365 = v7363.wrapping_sub(v7364);
    (*s).v7366 = (*s)
        .v7365
        .wrapping_add(1815169871951725659 as u64 as u64);
    let mut v7367: u32 = (*s).v7366 as u32;
    let mut v7368: u32 = ((v7367 as u64) << 1 as u64)
        as u32;
    let mut v7369: u32 = (v7368 as u64)
        .wrapping_add(1644988414 as u64 as u64) as u32;
    let mut v7370: u32 = (v7369 as u64
        & 1495914440 as u64 as u64) as u32;
    let mut v7371: u32 = (v7367 as u64)
        .wrapping_add(496709603 as u64 as u64) as u32;
    let mut v7372: u32 = (v7371 as u64).wrapping_sub(v7370 as u64)
        as u32;
    let mut v7373: u32 = (v7290 as u64 ^ v7327 as u64) as u32;
    let mut v7374: u32 = (v7373 as u64 ^ v7331 as u64) as u32;
    let mut v7375: u32 = (v7374 as u64 ^ v7372 as u64) as u32;
    let mut v7376: u32 = (v7375 as u64
        ^ 122746836 as u64 as u64) as u32;
    let mut v7377: u64 = v7376 as u64;
    profile_write((*s).ctx, (*s).v28, 4 as u64, v7377);
    (*s).v7379 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v7380: u64 = profile_read((*s).ctx, (*s).v498, 8 as u64);
    let mut v7381: u32 = v7380 as u32;
    let mut v7382: u32 = (v7381 as u64)
        .wrapping_add(5 as u64 as u64) as u32;
    let mut v7383: u64 = v7382 as u64;
    profile_write((*s).ctx, (*s).v498, 8 as u64, v7383);
    let mut v7385: u64 = v7381 as i32 as u64;
    let mut v7386: u64 = v7385 << 2 as u64;
    let mut v7387: u64 = v7386.wrapping_add((*s).v61);
    let mut v7388: u64 = profile_read((*s).ctx, v7387, 4 as u64);
    let mut v7389: u64 = v7388 & 4294967295 as u64 as u64;
    let mut v7390: u8 = ((v7389 == 1311 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v7390 != 0 {
        return 11 as u32
    } else {
        (*s).v68 = 167247 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_11(mut s: *mut forward_state) -> u32 {
    let mut v7392: u32 = (*s).v7281 as u32;
    let mut v7393: u32 = (v7392 as u64)
        .wrapping_add(2233910204 as u64 as u64) as u32;
    let mut v7394: u32 = (v7393 as u64
        ^ 3203973071 as u64 as u64) as u32;
    let mut v7395: u32 = ((v7393 as u64) << 1 as u64)
        as u32;
    let mut v7396: u32 = (v7395 as u64
        & 2112978846 as u64 as u64) as u32;
    let mut v7397: u32 = (v7396 as u64).wrapping_add(v7394 as u64)
        as u32;
    let mut v7398: u32 = ((v7397 as u64) << 1 as u64)
        as u32;
    let mut v7399: u32 = (v7398 as u64)
        .wrapping_add(567019082 as u64 as u64) as u32;
    let mut v7400: u32 = (v7399 as u64
        & 951238736 as u64 as u64) as u32;
    let mut v7401: u32 = (v7397 as u64)
        .wrapping_add(3443483469 as u64 as u64) as u32;
    let mut v7402: u32 = (v7401 as u64).wrapping_sub(v7400 as u64)
        as u32;
    let mut v7403: u32 = ((*s).v7134 as u64 ^ v7402 as u64) as u32;
    let mut v7404: u32 = (*s).v7321 as u32;
    let mut v7405: u32 = (v7404 as u64)
        .wrapping_add(3888517640 as u64 as u64) as u32;
    let mut v7406: u32 = ((v7405 as u64) << 1 as u64)
        as u32;
    let mut v7407: u32 = (v7406 as u64
        & 3748544374 as u64 as u64) as u32;
    let mut v7408: u32 = (v7405 as u64
        ^ 1874272187 as u64 as u64) as u32;
    let mut v7409: u32 = (v7407 as u64).wrapping_add(v7408 as u64)
        as u32;
    let mut v7410: u32 = ((v7409 as u64) << 1 as u64)
        as u32;
    let mut v7411: u32 = (v7410 as u64)
        .wrapping_add(5195378 as u64 as u64) as u32;
    let mut v7412: u32 = (v7411 as u64
        & 3637084918 as u64 as u64) as u32;
    let mut v7413: u32 = (v7409 as u64)
        .wrapping_add(1821140148 as u64 as u64) as u32;
    let mut v7414: u32 = (v7413 as u64).wrapping_sub(v7412 as u64)
        as u32;
    let mut v7415: u32 = (v7403 as u64 ^ v7414 as u64) as u32;
    let mut v7416: u32 = (*s).v7365 as u32;
    let mut v7417: u32 = (v7416 as u64)
        .wrapping_add(2444413018 as u64 as u64) as u32;
    let mut v7418: u32 = ((v7417 as u64) << 1 as u64)
        as u32;
    let mut v7419: u32 = (v7418 as u64
        & 4292738974 as u64 as u64) as u32;
    let mut v7420: u32 = (v7417 as u64
        ^ 4293853135 as u64 as u64) as u32;
    let mut v7421: u32 = (v7419 as u64).wrapping_add(v7420 as u64)
        as u32;
    let mut v7422: u32 = ((v7421 as u64) << 1 as u64)
        as u32;
    let mut v7423: u32 = (v7422 as u64)
        .wrapping_add(534742602 as u64 as u64) as u32;
    let mut v7424: u32 = (v7423 as u64
        & 608547330 as u64 as u64) as u32;
    let mut v7425: u32 = (v7421 as u64)
        .wrapping_add(2182257702 as u64 as u64) as u32;
    let mut v7426: u32 = (v7425 as u64).wrapping_sub(v7424 as u64)
        as u32;
    let mut v7427: u32 = (v7415 as u64 ^ v7426 as u64) as u32;
    let mut v7428: u64 = (*s).v7366 << 1 as u64;
    let mut v7429: u64 = v7428
        .wrapping_add(562533326 as u64 as u64);
    let mut v7430: u64 = v7429 & 1191830408 as u64 as u64;
    let mut v7431: u64 = (*s).v7366.wrapping_sub(v7430);
    let mut v7432: u32 = v7431 as u32;
    let mut v7433: u32 = (v7432 as u64)
        .wrapping_add(4098407339 as u64 as u64) as u32;
    let mut v7434: u64 = (*s).v7293 ^ (*s).v7379;
    let mut v7435: u64 = v7434 ^ (*s).v7336;
    let mut v7436: u32 = v7435 as u32;
    let mut v7437: u32 = (v7433 as u64 ^ v7436 as u64) as u32;
    let mut v7438: u64 = (*s)
        .v7365
        .wrapping_add(14933360442988263391 as u64 as u64);
    let mut v7439: u64 = v7438 >> 24 as u64;
    let mut v7440: u64 = v7438 >> 23 as u64;
    let mut v7441: u64 = v7439
        ^ 6917475116674174967 as u64 as u64;
    let mut v7442: u64 = v7440
        & 2129228963822 as u64 as u64;
    let mut v7443: u64 = v7441.wrapping_add((*s).v7366);
    let mut v7444: u64 = v7443.wrapping_add(v7442);
    let mut v7445: u64 = v7444
        .wrapping_add(6200715454362362765 as u64 as u64);
    let mut v7446: u64 = v7445 >> 13 as u64;
    let mut v7447: u64 = v7445 >> 12 as u64;
    let mut v7448: u64 = v7446
        ^ 14569461462503260199 as u64 as u64;
    let mut v7449: u64 = v7447
        & 3870263707959216 as u64 as u64;
    let mut v7450: u64 = v7444
        .wrapping_add(10077998065568654182 as u64 as u64);
    let mut v7451: u64 = v7450.wrapping_add(v7448);
    let mut v7452: u64 = v7451.wrapping_sub(v7449);
    let mut v7453: u64 = v7452 << 1 as u64;
    let mut v7454: u64 = v7453
        & 11438892528921633766 as u64 as u64;
    let mut v7455: u64 = v7452.wrapping_sub(v7454);
    let mut v7456: u64 = v7455
        .wrapping_add(5719446264460816883 as u64 as u64);
    let mut v7457: u64 = v7456
        ^ 531299493730005491 as u64 as u64;
    let mut v7458: u64 = v7456 >> 5 as u64;
    let mut v7459: u64 = v7458
        ^ 178732695764400527 as u64 as u64;
    let mut v7460: u64 = v7459 & v7457;
    let mut v7461: u64 = v7460 << 1 as u64;
    let mut v7462: u64 = v7461
        & 525459393724527026 as u64 as u64;
    let mut v7463: u64 = v7460.wrapping_sub(v7462);
    let mut v7464: u64 = v7463 << 1 as u64;
    let mut v7465: u64 = v7464
        .wrapping_add(17819281962827231666 as u64 as u64);
    let mut v7466: u64 = v7465
        ^ 1454790142435854917 as u64 as u64;
    let mut v7467: u64 = v7465 << 1 as u64;
    let mut v7468: u64 = v7467
        & 14336500004471797740 as u64 as u64;
    let mut v7469: u64 = v7468
        ^ 14309369785772499812 as u64 as u64;
    let mut v7470: u64 = v7456 ^ v7458;
    let mut v7471: u64 = v7470
        ^ 5558975086764476540 as u64 as u64;
    let mut v7472: u64 = v7471
        .wrapping_add(2055122034618876937 as u64 as u64);
    let mut v7473: u64 = v7472.wrapping_add(v7466);
    let mut v7474: u64 = v7473.wrapping_add(v7469);
    let mut v7475: u64 = v7474
        ^ 9213238929094522870 as u64 as u64;
    let mut v7476: u64 = v7474 << 1 as u64;
    let mut v7477: u64 = v7476
        & 18426477858189045740 as u64 as u64;
    let mut v7478: u64 = v7477.wrapping_add(v7475);
    let mut v7479: u64 = v7478
        .wrapping_add(3363329500164852138 as u64 as u64);
    profile_write((*s).ctx, (*s).v780, 8 as u64, v7478);
    let mut v7481: u64 = v7479 >> 29 as u64;
    let mut v7482: u64 = v7481
        ^ 9533069424635946257 as u64 as u64;
    let mut v7483: u64 = v7481 << 1 as u64;
    let mut v7484: u64 = v7483
        & 50379863516 as u64 as u64;
    let mut v7485: u64 = v7482.wrapping_add(v7478);
    let mut v7486: u64 = v7485.wrapping_sub(v7484);
    let mut v7487: u64 = v7486
        .wrapping_add(12277004149238457497 as u64 as u64);
    let mut v7488: u64 = v7487 >> 9 as u64;
    let mut v7489: u64 = v7487 >> 8 as u64;
    let mut v7490: u64 = v7488
        ^ 2343143443248709636 as u64 as u64;
    let mut v7491: u64 = v7490.wrapping_add(v7486);
    let mut v7492: u64 = v7489
        & 69514320005824502 as u64 as u64;
    let mut v7493: u64 = v7491.wrapping_sub(v7492);
    let mut v7494: u64 = v7493
        .wrapping_add(9933860705989747861 as u64 as u64);
    let mut v7495: u64 = v7494 >> 4 as u64;
    let mut v7496: u64 = v7494 >> 3 as u64;
    let mut v7497: u64 = v7495
        ^ 16014219580921604280 as u64 as u64;
    let mut v7498: u64 = v7496
        & 2052480042065187184 as u64 as u64;
    let mut v7499: u64 = v7493
        .wrapping_add(18166472479769347486 as u64 as u64);
    let mut v7500: u64 = v7499.wrapping_add(v7497);
    let mut v7501: u64 = v7500.wrapping_add(v7498);
    let mut v7502: u64 = v7501 << 1 as u64;
    let mut v7503: u64 = v7502
        .wrapping_add(6846569511726247038 as u64 as u64);
    let mut v7504: u64 = v7503
        & 7732697106096954310 as u64 as u64;
    let mut v7505: u64 = v7501.wrapping_sub(v7504);
    let mut v7506: u64 = v7505
        .wrapping_add(16513005345766376482 as u64 as u64);
    let mut v7507: u64 = v7506 >> 29 as u64;
    let mut v7508: u64 = v7506 >> 28 as u64;
    let mut v7509: u64 = v7507
        ^ 18291122212065384924 as u64 as u64;
    let mut v7510: u64 = v7508
        & 33691620766 as u64 as u64;
    let mut v7511: u64 = v7510
        ^ 18390533126 as u64 as u64;
    let mut v7512: u64 = v7506
        ^ 14172711901744982015 as u64 as u64;
    let mut v7513: u64 = v7512
        .wrapping_add(155621869652366641 as u64 as u64);
    let mut v7514: u64 = v7513.wrapping_add(v7509);
    let mut v7515: u64 = v7514.wrapping_add(v7511);
    let mut v7516: u64 = v7515
        ^ 16536936023865032581 as u64 as u64;
    let mut v7517: u64 = v7515 << 1 as u64;
    let mut v7518: u64 = v7517
        & 14627127974020513546 as u64 as u64;
    let mut v7519: u64 = v7518.wrapping_add(v7516);
    let mut v7520: u64 = v7519
        .wrapping_add(1909808049844519035 as u64 as u64);
    let mut v7521: u64 = v7520 >> 9 as u64;
    let mut v7522: u64 = v7520 >> 8 as u64;
    let mut v7523: u64 = v7521
        ^ 7196189219989478629 as u64 as u64;
    let mut v7524: u64 = v7522
        & 52917226431297994 as u64 as u64;
    let mut v7525: u64 = v7523.wrapping_add(v7519);
    let mut v7526: u64 = v7525.wrapping_add(v7524);
    let mut v7527: u64 = v7526
        .wrapping_add(13160362903564592022 as u64 as u64);
    let mut v7528: u64 = v7527 >> 6 as u64;
    let mut v7529: u64 = v7527 >> 5 as u64;
    let mut v7530: u64 = v7528
        ^ 10457934483176628240 as u64 as u64;
    let mut v7531: u64 = v7529
        & 413178868873412574 as u64 as u64;
    let mut v7532: u64 = v7530.wrapping_add(v7526);
    let mut v7533: u64 = v7532.wrapping_sub(v7531);
    let mut v7534: u64 = v7533
        .wrapping_add(10626673915901269147 as u64 as u64);
    let mut v7535: u64 = v7533
        .wrapping_add(18055891356418174369 as u64 as u64);
    let mut v7536: u64 = v7535 >> 25 as u64;
    let mut v7537: u64 = v7535 >> 24 as u64;
    let mut v7538: u64 = v7536
        ^ 14231503225909988608 as u64 as u64;
    let mut v7539: u64 = v7537
        & 478882457086 as u64 as u64;
    let mut v7540: u64 = v7538.wrapping_add(v7534);
    let mut v7541: u64 = v7540.wrapping_sub(v7539);
    let mut v7542: u64 = v7541
        .wrapping_add(11644458288316468230 as u64 as u64);
    let mut v7543: u64 = v7542 >> 14 as u64;
    let mut v7544: u64 = v7542 >> 13 as u64;
    let mut v7545: u64 = v7543
        ^ 4539346872083857019 as u64 as u64;
    let mut v7546: u64 = v7545.wrapping_add(v7541);
    let mut v7547: u64 = v7544
        & 1688695202479350 as u64 as u64;
    let mut v7548: u64 = v7546.wrapping_add(v7547);
    let mut v7549: u32 = v7534 as u32;
    let mut v7550: u32 = ((v7549 as u64) << 1 as u64)
        as u32;
    let mut v7551: u32 = (v7550 as u64)
        .wrapping_add(2648792534 as u64 as u64) as u32;
    let mut v7552: u32 = (v7551 as u64
        & 2199245248 as u64 as u64) as u32;
    let mut v7553: u32 = (v7549 as u64)
        .wrapping_add(276535243 as u64 as u64) as u32;
    let mut v7554: u32 = (v7553 as u64).wrapping_sub(v7552 as u64)
        as u32;
    let mut v7555: u32 = (v7437 as u64 ^ v7554 as u64) as u32;
    let mut v7556: u64 = v7548
        .wrapping_add(7105111416232611211 as u64 as u64);
    let mut v7557: u64 = v7556 >> 8 as u64;
    let mut v7558: u64 = v7556 >> 7 as u64;
    let mut v7559: u64 = v7557
        ^ 5080113982015015608 as u64 as u64;
    let mut v7560: u64 = v7559.wrapping_add(v7548);
    let mut v7561: u64 = v7558
        & 71950389355735694 as u64 as u64;
    let mut v7562: u64 = v7560.wrapping_sub(v7561);
    let mut v7563: u64 = v7562
        .wrapping_add(8199460408134084409 as u64 as u64);
    let mut v7564: u64 = v7562
        .wrapping_add(13358960228991808887 as u64 as u64);
    let mut v7565: u64 = v7564 >> 31 as u64;
    let mut v7566: u64 = v7565
        ^ 18302255874566958975 as u64 as u64;
    let mut v7567: u64 = v7565 << 1 as u64;
    let mut v7568: u64 = v7567
        & 13685841662 as u64 as u64;
    let mut v7569: u64 = v7566.wrapping_add(v7563);
    let mut v7570: u64 = v7569.wrapping_add(v7568);
    let mut v7571: u64 = v7570
        .wrapping_add(5303988020000317119 as u64 as u64);
    let mut v7572: u64 = v7571 >> 13 as u64;
    let mut v7573: u64 = v7571 >> 12 as u64;
    let mut v7574: u64 = v7572
        ^ 15707974904381693631 as u64 as u64;
    let mut v7575: u64 = v7573
        & 3342407854177662 as u64 as u64;
    let mut v7576: u64 = v7574.wrapping_add(v7570);
    let mut v7577: u64 = v7576.wrapping_add(v7575);
    let mut v7578: u64 = v7577
        .wrapping_add(8042757189328175104 as u64 as u64);
    let mut v7579: u64 = v7578
        & 8699960210111831806 as u64 as u64;
    let mut v7580: u64 = v7578 >> 1 as u64;
    let mut v7581: u64 = v7580
        ^ 13573352141910691711 as u64 as u64;
    let mut v7582: u64 = v7579.wrapping_add(v7577);
    let mut v7583: u64 = v7582.wrapping_add(v7581);
    let mut v7584: u64 = v7583
        .wrapping_add(6629205142701657445 as u64 as u64);
    let mut v7585: u64 = v7584 >> 24 as u64;
    let mut v7586: u64 = v7584 >> 23 as u64;
    let mut v7587: u64 = v7585
        ^ 3884354162656279807 as u64 as u64;
    let mut v7588: u64 = v7586
        & 1167121709566 as u64 as u64;
    let mut v7589: u64 = v7587.wrapping_add(v7583);
    let mut v7590: u64 = v7589.wrapping_add(v7588);
    let mut v7591: u64 = v7590
        .wrapping_add(2744850980045377638 as u64 as u64);
    let mut v7592: u64 = v7591 >> 12 as u64;
    let mut v7593: u64 = v7591 >> 11 as u64;
    let mut v7594: u64 = v7592
        ^ 18443647805479178211 as u64 as u64;
    let mut v7595: u64 = v7593
        & 2814662793994182 as u64 as u64;
    let mut v7596: u64 = v7594.wrapping_add(v7590);
    let mut v7597: u64 = v7596.wrapping_add(v7595);
    let mut v7598: u64 = v7597
        .wrapping_add(2747947248275751043 as u64 as u64);
    let mut v7599: u64 = v7598 >> 3 as u64;
    let mut v7600: u64 = v7598 >> 2 as u64;
    let mut v7601: u64 = v7599
        ^ 4613948002959107075 as u64 as u64;
    let mut v7602: u64 = v7600
        & 4607162049363949560 as u64 as u64;
    let mut v7603: u64 = v7601.wrapping_add(v7597);
    let mut v7604: u64 = v7603.wrapping_sub(v7602);
    let mut v7605: u64 = v7604
        .wrapping_add(18201157477978802696 as u64 as u64);
    let mut v7606: u64 = v7604
        .wrapping_add(6014539123646494675 as u64 as u64);
    let mut v7607: u64 = v7606 >> 29 as u64;
    let mut v7608: u64 = v7607
        ^ 72550511060582420 as u64 as u64;
    let mut v7609: u64 = v7607 << 1 as u64;
    let mut v7610: u64 = v7609
        & 15567945686 as u64 as u64;
    let mut v7611: u32 = v7605 as u32;
    let mut v7612: u32 = ((v7611 as u64) << 1 as u64)
        as u32;
    let mut v7613: u32 = (v7612 as u64)
        .wrapping_add(1161536752 as u64 as u64) as u32;
    let mut v7614: u32 = (v7613 as u64
        & 1786415342 as u64 as u64) as u32;
    let mut v7615: u32 = (v7611 as u64)
        .wrapping_add(2547717871 as u64 as u64) as u32;
    let mut v7616: u32 = (v7615 as u64).wrapping_sub(v7614 as u64)
        as u32;
    let mut v7617: u32 = (v7555 as u64 ^ v7616 as u64) as u32;
    let mut v7618: u64 = v7608.wrapping_add(v7605);
    let mut v7619: u64 = v7618.wrapping_sub(v7610);
    let mut v7620: u64 = v7619
        .wrapping_add(6187575208316661175 as u64 as u64);
    let mut v7621: u64 = v7620 >> 12 as u64;
    let mut v7622: u64 = v7620 >> 11 as u64;
    let mut v7623: u64 = v7621
        ^ 3463409415676264784 as u64 as u64;
    let mut v7624: u64 = v7623.wrapping_add(v7619);
    let mut v7625: u64 = v7622
        & 8724594798034270 as u64 as u64;
    let mut v7626: u64 = v7624.wrapping_sub(v7625);
    let mut v7627: u64 = v7626
        .wrapping_add(2724165792640396391 as u64 as u64);
    let mut v7628: u64 = v7627 >> 2 as u64;
    let mut v7629: u64 = v7627 >> 1 as u64;
    let mut v7630: u64 = v7628
        ^ 6259927598008827007 as u64 as u64;
    let mut v7631: u64 = v7629
        & 3296483159162878206 as u64 as u64;
    let mut v7632: u64 = v7626
        .wrapping_add(11131520015945291694 as u64 as u64);
    let mut v7633: u64 = v7632.wrapping_add(v7630);
    let mut v7634: u64 = v7633.wrapping_add(v7631);
    let mut v7635: u64 = v7634 << 1 as u64;
    let mut v7636: u64 = v7635
        .wrapping_add(7558924504791658612 as u64 as u64);
    let mut v7637: u64 = v7636
        & 15582883967519101698 as u64 as u64;
    let mut v7638: u64 = v7634.wrapping_sub(v7637);
    let mut v7639: u64 = v7638
        .wrapping_add(11570904236155380155 as u64 as u64);
    let mut v7640: u64 = v7639 >> 29 as u64;
    let mut v7641: u64 = v7639 >> 28 as u64;
    let mut v7642: u64 = v7640
        ^ 17869930269308167727 as u64 as u64;
    let mut v7643: u64 = v7641
        & 67540088318 as u64 as u64;
    let mut v7644: u64 = v7643
        ^ 11568001440 as u64 as u64;
    let mut v7645: u64 = v7639
        ^ 3420655003151725748 as u64 as u64;
    let mut v7646: u64 = v7645
        .wrapping_add(576813799204848897 as u64 as u64);
    let mut v7647: u64 = v7646.wrapping_add(v7642);
    let mut v7648: u64 = v7647.wrapping_add(v7644);
    let mut v7649: u64 = v7648
        ^ 18425835449205366269 as u64 as u64;
    let mut v7650: u64 = v7648 << 1 as u64;
    let mut v7651: u64 = v7650
        & 18404926824701180922 as u64 as u64;
    let mut v7652: u64 = v7651.wrapping_add(v7649);
    let mut v7653: u64 = v7652
        .wrapping_add(20908624504185347 as u64 as u64);
    let mut v7654: u64 = v7653 >> 8 as u64;
    let mut v7655: u64 = v7653 >> 7 as u64;
    let mut v7656: u64 = v7654
        ^ 108596620339188384 as u64 as u64;
    let mut v7657: u64 = v7655
        & 71037135473334974 as u64 as u64;
    let mut v7658: u64 = v7656.wrapping_add(v7652);
    let mut v7659: u64 = v7658.wrapping_sub(v7657);
    let mut v7660: u64 = v7659
        .wrapping_add(18359056077874548579 as u64 as u64);
    let mut v7661: u64 = v7660
        & 16121722141426536262 as u64 as u64;
    let mut v7662: u64 = v7660 >> 1 as u64;
    let mut v7663: u64 = v7662
        ^ 10385883002996283484 as u64 as u64;
    let mut v7664: u64 = v7659
        .wrapping_add(7973173074878265095 as u64 as u64);
    let mut v7665: u64 = v7664.wrapping_sub(v7661);
    let mut v7666: u64 = v7665.wrapping_add(v7663);
    let mut v7667: u64 = v7666 << 1 as u64;
    let mut v7668: u64 = v7667
        & 2993572577361132456 as u64 as u64;
    let mut v7669: u64 = v7666.wrapping_sub(v7668);
    let mut v7670: u64 = v7669
        .wrapping_add(1496786288680566228 as u64 as u64);
    let mut v7671: u64 = v7670 >> 25 as u64;
    let mut v7672: u64 = v7670 >> 24 as u64;
    let mut v7673: u64 = v7671
        ^ 576743628902098859 as u64 as u64;
    let mut v7674: u64 = v7672
        & 992121973342 as u64 as u64;
    let mut v7675: u64 = v7674
        ^ 18446743503853335977 as u64 as u64;
    let mut v7676: u64 = v7670
        ^ 10785760308658145558 as u64 as u64;
    let mut v7677: u64 = v7676
        .wrapping_add(17870000693222962481 as u64 as u64);
    let mut v7678: u64 = v7677.wrapping_add(v7673);
    let mut v7679: u64 = v7678.wrapping_add(v7675);
    let mut v7680: u64 = v7679
        ^ 2007466545580507103 as u64 as u64;
    let mut v7681: u64 = v7679 << 1 as u64;
    let mut v7682: u64 = v7681
        & 4014933091161014206 as u64 as u64;
    let mut v7683: u64 = v7682.wrapping_add(v7680);
    let mut v7684: u64 = v7683
        .wrapping_add(16439277528129044513 as u64 as u64);
    let mut v7685: u64 = v7684 >> 15 as u64;
    let mut v7686: u64 = v7684 >> 14 as u64;
    let mut v7687: u64 = v7685
        ^ 12482823807837401343 as u64 as u64;
    let mut v7688: u64 = v7686
        & 1068981253300734 as u64 as u64;
    let mut v7689: u64 = v7687.wrapping_add(v7683);
    let mut v7690: u64 = v7689.wrapping_add(v7688);
    let mut v7691: u64 = v7690
        .wrapping_add(3956453720291643170 as u64 as u64);
    let mut v7692: u64 = v7691 >> 7 as u64;
    let mut v7693: u64 = v7691 >> 6 as u64;
    let mut v7694: u32 = v7692 as u32;
    let mut v7695: u32 = (v7694 as u64
        ^ 3086921118 as u64 as u64) as u32;
    let mut v7696: u32 = v7690 as u32;
    let mut v7697: u32 = (v7695 as u64).wrapping_add(v7696 as u64)
        as u32;
    let mut v7698: u32 = v7693 as u32;
    let mut v7699: u32 = (v7698 as u64
        & 1878874940 as u64 as u64) as u32;
    let mut v7700: u32 = (v7697 as u64).wrapping_add(v7699 as u64)
        as u32;
    let mut v7701: u32 = ((v7700 as u64) << 1 as u64)
        as u32;
    let mut v7702: u32 = (v7701 as u64)
        .wrapping_add(8766216 as u64 as u64) as u32;
    let mut v7703: u32 = (v7702 as u64
        & 512451582 as u64 as u64) as u32;
    let mut v7704: u32 = (v7700 as u64)
        .wrapping_add(2676528003 as u64 as u64) as u32;
    let mut v7705: u32 = (v7704 as u64).wrapping_sub(v7703 as u64)
        as u32;
    let mut v7706: u32 = (v7617 as u64 ^ v7705 as u64) as u32;
    let mut v7707: u32 = (v7706 as u64
        ^ 197593139 as u64 as u64) as u32;
    let mut v7708: u64 = v7707 as u64;
    let mut v7709: u32 = (v7707 as u64
        & 7 as u64 as u64) as u32;
    let mut v7710: u32 = (v7709 as u64
        ^ 4294967290 as u64 as u64) as u32;
    let mut v7711: u32 = (v7710 as u64)
        .wrapping_add(153682136 as u64 as u64) as u32;
    let mut v7712: u32 = (v7711 as u64
        ^ 2703426679 as u64 as u64) as u32;
    let mut v7713: u32 = ((v7712 as u64) << 1 as u64)
        as u32;
    let mut v7714: u32 = (v7713 as u64
        & 2314 as u64 as u64) as u32;
    let mut v7715: u32 = (v7712 as u64).wrapping_sub(v7714 as u64)
        as u32;
    let mut v7716: u32 = (v7715 as u64)
        .wrapping_add(3547676101 as u64 as u64) as u32;
    let mut v7717: u64 = v7716 as u64;
    let mut v7718: u32 = (v7706 as u64
        ^ 2202669134 as u64 as u64) as u32;
    let mut v7719: u32 = (v7718 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v7720: u32 = (v7719 as u64
        ^ 3 as u64 as u64) as u32;
    let mut v7721: u32 = ((v7718 as u64) << 1 as u64)
        as u32;
    let mut v7722: u32 = (v7721 as u64)
        .wrapping_add(7 as u64 as u64) as u32;
    let mut v7723: u32 = (v7722 as u64).wrapping_add(v7720 as u64)
        as u32;
    profile_write((*s).ctx, (*s).v527, 8 as u64, v7717);
    let mut v7725: u32 = (v7716 as u64
        ^ 1595147486 as u64 as u64) as u32;
    let mut v7726: u64 = v7725 as u64;
    let mut v7727: u32 = (v7723 as u64
        & 7 as u64 as u64) as u32;
    let mut v7728: u64 = v7727 as u64;
    profile_write((*s).ctx, (*s).v681, 8 as u64, v7728);
    let mut v7730: u8 = ((v7716
        == 2071935330 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v7731: u32 = (if v7730 as i32 != 0 {
        0 as u64
    } else {
        255 as u64
    }) as u32;
    let mut v7732: u32 = ((v7731 as u64) << v7727) as u32;
    let mut v7733: u32 = ((v7732 as u64) << 1 as u64)
        as u32;
    let mut v7734: u32 = (v7733 as u64
        & 46992 as u64 as u64) as u32;
    let mut v7735: u32 = (v7732 as u64).wrapping_sub(v7734 as u64)
        as u32;
    let mut v7736: u32 = (v7735 as u64)
        .wrapping_add(1854921672 as u64 as u64) as u32;
    let mut v7737: u32 = (v7736 as u64
        ^ 2440045623 as u64 as u64) as u32;
    profile_write((*s).ctx, (*s).v1075, 4 as u64, v7726);
    let mut v7739: u32 = (if v7730 as i32 != 0 {
        0 as u64
    } else {
        v7737 as u64
    }) as u32;
    let mut v7740: u64 = profile_read((*s).ctx, (*s).v745, 8 as u64);
    let mut v7741: u32 = v7740 as u32;
    let mut v7742: u64 = profile_read((*s).ctx, (*s).v392, 4 as u64);
    let mut v7743: u32 = v7742 as u32;
    let mut v7744: u32 = (v7741 as u64).wrapping_sub(v7743 as u64)
        as u32;
    let mut v7745: u64 = v7744 as u64;
    profile_write((*s).ctx, (*s).v745, 8 as u64, v7745);
    let mut v7747: u64 = profile_read((*s).ctx, (*s).v307, 8 as u64);
    let mut v7748: u32 = v7747 as u32;
    let mut v7749: u64 = profile_read((*s).ctx, (*s).v818, 4 as u64);
    let mut v7750: u32 = v7749 as u32;
    let mut v7751: u32 = (v7748 as u64).wrapping_sub(v7750 as u64)
        as u32;
    let mut v7752: u64 = v7751 as u64;
    profile_write((*s).ctx, (*s).v307, 8 as u64, v7752);
    let mut v7754: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v7755: u32 = v7754 as u32;
    let mut v7756: u64 = profile_read((*s).ctx, (*s).v1862, 4 as u64);
    let mut v7757: u32 = v7756 as u32;
    let mut v7758: u32 = (v7757 as u64).wrapping_sub(v7755 as u64)
        as u32;
    let mut v7759: u64 = v7758 as u64;
    profile_write((*s).ctx, (*s).v1862, 4 as u64, v7759);
    let mut v7761: u64 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    let mut v7762: u32 = v7761 as u32;
    let mut v7763: u32 = ((v7762 as u64) << 1 as u64)
        as u32;
    let mut v7764: u32 = (v7763 as u64)
        .wrapping_add(17469460 as u64 as u64) as u32;
    let mut v7765: u32 = (v7764 as u64
        & 1375295884 as u64 as u64) as u32;
    let mut v7766: u32 = (v7762 as u64)
        .wrapping_add(696382672 as u64 as u64) as u32;
    let mut v7767: u32 = (v7766 as u64).wrapping_sub(v7765 as u64)
        as u32;
    let mut v7768: u64 = profile_read((*s).ctx, (*s).v28, 4 as u64);
    let mut v7769: u32 = v7768 as u32;
    let mut v7770: u32 = v7506 as u32;
    let mut v7771: u32 = (v7427 as u64 ^ v7770 as u64) as u32;
    let mut v7772: u32 = v7563 as u32;
    let mut v7773: u32 = ((v7772 as u64) << 1 as u64)
        as u32;
    let mut v7774: u32 = (v7773 as u64)
        .wrapping_add(30390068 as u64 as u64) as u32;
    let mut v7775: u32 = (v7774 as u64
        & 191891588 as u64 as u64) as u32;
    let mut v7776: u32 = (v7772 as u64)
        .wrapping_add(2527059932 as u64 as u64) as u32;
    let mut v7777: u32 = (v7776 as u64).wrapping_sub(v7775 as u64)
        as u32;
    let mut v7778: u32 = v7583 as u32;
    let mut v7779: u32 = ((v7778 as u64) << 1 as u64)
        as u32;
    let mut v7780: u32 = (v7779 as u64)
        .wrapping_add(1300259074 as u64 as u64) as u32;
    let mut v7781: u32 = (v7780 as u64
        & 1232780926 as u64 as u64) as u32;
    let mut v7782: u32 = (v7778 as u64)
        .wrapping_add(2340261824 as u64 as u64) as u32;
    let mut v7783: u32 = (v7782 as u64).wrapping_sub(v7781 as u64)
        as u32;
    let mut v7784: u32 = (v7771 as u64 ^ v7783 as u64) as u32;
    let mut v7785: u32 = v7639 as u32;
    let mut v7786: u32 = (v7777 as u64 ^ v7785 as u64) as u32;
    let mut v7787: u32 = (v7786 as u64 ^ v7769 as u64) as u32;
    let mut v7788: u32 = (v7787 as u64 ^ v7767 as u64) as u32;
    let mut v7789: u64 = v7788 as u64;
    let mut v7790: u32 = v7670 as u32;
    let mut v7791: u32 = (v7784 as u64 ^ v7790 as u64) as u32;
    let mut v7792: u32 = (v7791 as u64
        ^ 3586075734 as u64 as u64) as u32;
    let mut v7793: u64 = v7792 as u64;
    let mut v7794: u32 = (v7788 as u64
        & 254 as u64 as u64) as u32;
    let mut v7795: u32 = (v7794 as u64
        ^ 154 as u64 as u64) as u32;
    let mut v7796: u32 = ((v7795 as u64) << 1 as u64)
        as u32;
    let mut v7797: u32 = (v7796 as u64
        & 300 as u64 as u64) as u32;
    let mut v7798: u32 = (v7795 as u64)
        .wrapping_add(385280151 as u64 as u64) as u32;
    let mut v7799: u32 = (v7798 as u64).wrapping_sub(v7797 as u64)
        as u32;
    let mut v7800: u32 = (v7799 as u64
        ^ 182909337 as u64 as u64) as u32;
    let mut v7801: u32 = ((v7800 as u64) << 1 as u64)
        as u32;
    let mut v7802: u32 = (v7801 as u64
        & 2111860 as u64 as u64) as u32;
    let mut v7803: u32 = (v7800 as u64)
        .wrapping_add(596753595 as u64 as u64) as u32;
    let mut v7804: u32 = (v7803 as u64).wrapping_sub(v7802 as u64)
        as u32;
    let mut v7805: u32 = (v7804 as u64
        ^ 1065463135 as u64 as u64) as u32;
    let mut v7806: u32 = (v7805 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v7807: u32 = (v7806 as u64
        & 3943879016 as u64 as u64) as u32;
    let mut v7808: u32 = (v7805 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v7809: u32 = (v7808 as u64).wrapping_sub(v7807 as u64)
        as u32;
    let mut v7810: u32 = (v7788 as u64
        & 4294967041 as u64 as u64) as u32;
    let mut v7811: u32 = (v7810 as u64
        ^ 785731072 as u64 as u64) as u32;
    let mut v7812: u32 = ((v7811 as u64) << 1 as u64)
        as u32;
    let mut v7813: u32 = (v7812 as u64
        & 48522754 as u64 as u64) as u32;
    let mut v7814: u32 = (v7811 as u64)
        .wrapping_add(24261473 as u64 as u64) as u32;
    let mut v7815: u32 = (v7814 as u64).wrapping_sub(v7813 as u64)
        as u32;
    let mut v7816: u32 = (v7815 as u64
        ^ 72022851 as u64 as u64) as u32;
    let mut v7817: u32 = ((v7816 as u64) << 1 as u64)
        as u32;
    let mut v7818: u32 = (v7817 as u64
        & 4082595350 as u64 as u64) as u32;
    let mut v7819: u32 = (v7816 as u64)
        .wrapping_add(2041297803 as u64 as u64) as u32;
    let mut v7820: u32 = (v7819 as u64).wrapping_sub(v7818 as u64)
        as u32;
    let mut v7821: u64 = v7820 as u64;
    profile_write((*s).ctx, (*s).v780, 4 as u64, v7821);
    let mut v7823: u32 = (v7736 as u64
        & 255 as u64 as u64) as u32;
    let mut v7824: u32 = (v7823 as u64
        ^ 219 as u64 as u64) as u32;
    let mut v7825: u32 = ((v7824 as u64) << 1 as u64)
        as u32;
    let mut v7826: u32 = (v7825 as u64
        & 128 as u64 as u64) as u32;
    let mut v7827: u32 = (v7824 as u64)
        .wrapping_add(519646272 as u64 as u64) as u32;
    let mut v7828: u32 = (v7827 as u64).wrapping_sub(v7826 as u64)
        as u32;
    let mut v7829: u32 = (v7828 as u64
        ^ 1254696785 as u64 as u64) as u32;
    let mut v7830: u32 = ((v7829 as u64) << 1 as u64)
        as u32;
    let mut v7831: u32 = (v7830 as u64
        & 2281704382 as u64 as u64) as u32;
    let mut v7832: u32 = (v7829 as u64)
        .wrapping_add(1833600479 as u64 as u64) as u32;
    let mut v7833: u32 = (v7832 as u64).wrapping_sub(v7831 as u64)
        as u32;
    let mut v7834: u32 = (v7833 as u64
        ^ 964333277 as u64 as u64) as u32;
    let mut v7835: u64 = v7834 as u64;
    profile_write((*s).ctx, (*s).v3550, 4 as u64, v7835);
    let mut v7837: u32 = (v7834 as u64)
        .wrapping_mul(1107296256 as u64 as u64) as u32;
    let mut v7838: u32 = (v7837 as u64
        & 3925868544 as u64 as u64) as u32;
    let mut v7839: u32 = (v7834 as u64)
        .wrapping_mul(553648128 as u64 as u64) as u32;
    let mut v7840: u32 = (v7839 as u64)
        .wrapping_add(1969385055 as u64 as u64) as u32;
    let mut v7841: u32 = (v7840 as u64).wrapping_sub(v7838 as u64)
        as u32;
    let mut v7842: u32 = (v7841 as u64
        ^ 1969385055 as u64 as u64) as u32;
    let mut v7843: u32 = (v7791 as u64
        ^ 2264924160 as u64 as u64) as u32;
    let mut v7844: u32 = (v7842 as u64 & v7843 as u64) as u32;
    let mut v7845: u64 = v7844 as u64;
    profile_write((*s).ctx, (*s).v685, 8 as u64, v7845);
    let mut v7847: u32 = (v7707 as u64
        & 4294967288 as u64 as u64) as u32;
    let mut v7848: u32 = (v7847 as u64
        ^ 1933291832 as u64 as u64) as u32;
    let mut v7849: u32 = ((v7848 as u64) << 1 as u64)
        as u32;
    let mut v7850: u32 = (v7849 as u64
        & 221288880 as u64 as u64) as u32;
    let mut v7851: u32 = (v7848 as u64)
        .wrapping_add(110644442 as u64 as u64) as u32;
    let mut v7852: u32 = (v7851 as u64).wrapping_sub(v7850 as u64)
        as u32;
    let mut v7853: u32 = (v7852 as u64
        ^ 43014874 as u64 as u64) as u32;
    let mut v7854: u32 = ((v7853 as u64) << 1 as u64)
        as u32;
    let mut v7855: u32 = (v7854 as u64
        & 1797449920 as u64 as u64) as u32;
    let mut v7856: u32 = (v7853 as u64)
        .wrapping_add(898724960 as u64 as u64) as u32;
    let mut v7857: u32 = (v7856 as u64).wrapping_sub(v7855 as u64)
        as u32;
    let mut v7858: u64 = v7857 as u64;
    profile_write((*s).ctx, (*s).v3566, 8 as u64, v7858);
    let mut v7860: u32 = (v7788 as u64
        ^ 732800389 as u64 as u64) as u32;
    let mut v7861: u32 = (v7860 as u64 & v7739 as u64) as u32;
    let mut v7862: u32 = ((v7861 as u64) << 1 as u64)
        as u32;
    let mut v7863: u32 = (v7862 as u64
        & 132 as u64 as u64) as u32;
    let mut v7864: u32 = (v7861 as u64).wrapping_sub(v7863 as u64)
        as u32;
    let mut v7865: u8 = v7864 as u8;
    let mut v7866: u8 = (v7865 as u64)
        .wrapping_add(194 as u64 as u64) as u8;
    let mut v7867: u8 = (v7866 as u64
        ^ 189 as u64 as u64) as u8;
    let mut v7868: u32 = v7867 as u32;
    let mut v7869: u32 = ((v7868 as u64) << 1 as u64)
        as u32;
    let mut v7870: u32 = (v7869 as u64
        & 434 as u64 as u64) as u32;
    let mut v7871: u32 = (v7868 as u64)
        .wrapping_add(79009497 as u64 as u64) as u32;
    let mut v7872: u32 = (v7871 as u64).wrapping_sub(v7870 as u64)
        as u32;
    let mut v7873: u64 = v7872 as u64;
    profile_write((*s).ctx, (*s).v4115, 8 as u64, v7873);
    let mut v7875: u32 = (v7788 as u64 >> 8 as u64)
        as u32;
    let mut v7876: u32 = (v7788 as u64 >> 16 as u64)
        as u32;
    let mut v7877: u32 = (v7875 as u64 ^ v7876 as u64) as u32;
    let mut v7878: u32 = (v7877 as u64 ^ v7788 as u64) as u32;
    let mut v7879: u32 = (v7878 as u64
        & 255 as u64 as u64) as u32;
    let mut v7880: u32 = (v7879 as u64
        ^ 79 as u64 as u64) as u32;
    let mut v7881: u32 = ((v7880 as u64) << 1 as u64)
        as u32;
    let mut v7882: u32 = (v7881 as u64
        & 58 as u64 as u64) as u32;
    let mut v7883: u32 = (v7880 as u64)
        .wrapping_add(3799946525 as u64 as u64) as u32;
    let mut v7884: u32 = (v7883 as u64).wrapping_sub(v7882 as u64)
        as u32;
    let mut v7885: u32 = (v7884 as u64
        ^ 1644465549 as u64 as u64) as u32;
    let mut v7886: u32 = ((v7885 as u64) << 1 as u64)
        as u32;
    let mut v7887: u32 = (v7886 as u64
        & 6296700 as u64 as u64) as u32;
    let mut v7888: u32 = (v7885 as u64)
        .wrapping_add(2964638270 as u64 as u64) as u32;
    let mut v7889: u32 = (v7888 as u64).wrapping_sub(v7887 as u64)
        as u32;
    let mut v7890: u32 = (v7788 as u64 >> 24 as u64)
        as u32;
    let mut v7891: u32 = (v7890 as u64 ^ v7889 as u64) as u32;
    let mut v7892: u32 = (v7891 as u64
        ^ 818860639 as u64 as u64) as u32;
    let mut v7893: u32 = (v7892 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v7894: u32 = (v7892 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v7895: u32 = (v7894 as u64
        & 2827126782 as u64 as u64) as u32;
    let mut v7896: u32 = (v7893 as u64).wrapping_sub(v7895 as u64)
        as u32;
    let mut v7897: u32 = (v7792 as u64 >> 8 as u64)
        as u32;
    let mut v7898: u32 = (v7792 as u64 >> 16 as u64)
        as u32;
    (*s).v7899 = (*s)
        .v7
        .wrapping_add(18446744073709549984 as u64 as u64);
    profile_write((*s).ctx, (*s).v7899, 8 as u64, v7793);
    let mut v7901: u32 = (v7898 as u64 ^ v7897 as u64) as u32;
    let mut v7902: u32 = (v7901 as u64 ^ v7792 as u64) as u32;
    let mut v7903: u32 = (v7902 as u64
        & 255 as u64 as u64) as u32;
    let mut v7904: u32 = (v7903 as u64
        ^ 129 as u64 as u64) as u32;
    let mut v7905: u32 = ((v7904 as u64) << 1 as u64)
        as u32;
    let mut v7906: u32 = (v7905 as u64
        & 490 as u64 as u64) as u32;
    let mut v7907: u32 = (v7904 as u64)
        .wrapping_add(3878167541 as u64 as u64) as u32;
    let mut v7908: u32 = (v7907 as u64).wrapping_sub(v7906 as u64)
        as u32;
    let mut v7909: u32 = (v7908 as u64
        ^ 1864369621 as u64 as u64) as u32;
    let mut v7910: u32 = ((v7909 as u64) << 1 as u64)
        as u32;
    let mut v7911: u32 = (v7910 as u64
        & 1059446 as u64 as u64) as u32;
    let mut v7912: u32 = (v7909 as u64)
        .wrapping_add(3062437179 as u64 as u64) as u32;
    let mut v7913: u32 = (v7912 as u64).wrapping_sub(v7911 as u64)
        as u32;
    let mut v7914: u32 = (v7791 as u64 >> 24 as u64)
        as u32;
    let mut v7915: u32 = (v7914 as u64 ^ v7913 as u64) as u32;
    let mut v7916: u32 = (v7915 as u64
        ^ 1048654830 as u64 as u64) as u32;
    let mut v7917: u32 = (v7916 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v7918: u32 = (v7916 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v7919: u32 = (v7918 as u64
        & 3777692888 as u64 as u64) as u32;
    let mut v7920: u32 = (v7917 as u64).wrapping_sub(v7919 as u64)
        as u32;
    let mut v7921: u32 = ((v7716 as u64) << 2 as u64)
        as u32;
    let mut v7922: u32 = (v7921 as u64
        ^ 3992774024 as u64 as u64) as u32;
    let mut v7923: u32 = ((v7922 as u64) << 1 as u64)
        as u32;
    let mut v7924: u32 = (v7923 as u64
        & 1938560864 as u64 as u64) as u32;
    let mut v7925: u32 = (v7922 as u64)
        .wrapping_add(2043022259 as u64 as u64) as u32;
    let mut v7926: u32 = (v7925 as u64).wrapping_sub(v7924 as u64)
        as u32;
    let mut v7927: u64 = v7926 as u64;
    profile_write((*s).ctx, (*s).v1281, 4 as u64, v7927);
    let mut v7929: u32 = (v7805 as u64)
        .wrapping_mul(2155905152 as u64 as u64) as u32;
    let mut v7930: u32 = (v7805 as u64)
        .wrapping_mul(16843008 as u64 as u64) as u32;
    let mut v7931: u32 = (v7930 as u64
        & 2337104896 as u64 as u64) as u32;
    let mut v7932: u64 = profile_read((*s).ctx, (*s).v1285, 8 as u64);
    let mut v7933: u32 = v7932 as u32;
    let mut v7934: u32 = (v7933 as u64
        ^ 2088247775 as u64 as u64) as u32;
    let mut v7935: u32 = (v7934 as u64)
        .wrapping_mul(1741139723 as u64 as u64) as u32;
    let mut v7936: u32 = (v7935 as u64
        ^ 3988651256 as u64 as u64) as u32;
    let mut v7937: u32 = (v7934 as u64)
        .wrapping_mul(3482279446 as u64 as u64) as u32;
    let mut v7938: u32 = (v7937 as u64
        & 3682335216 as u64 as u64) as u32;
    let mut v7939: u32 = (v7938 as u64).wrapping_add(v7936 as u64)
        as u32;
    let mut v7940: u32 = (v7896 as u64)
        .wrapping_add(1413563391 as u64 as u64) as u32;
    let mut v7941: u64 = v7940 as u64;
    let mut v7942: u32 = (v7920 as u64)
        .wrapping_add(1888846444 as u64 as u64) as u32;
    let mut v7943: u64 = v7942 as u64;
    profile_write((*s).ctx, (*s).v392, 4 as u64, v7943);
    profile_write((*s).ctx, (*s).v1571, 4 as u64, v7941);
    let mut v7946: u32 = (v7940 as u64 ^ v7942 as u64) as u32;
    let mut v7947: u64 = v7946 as u64;
    (*s).v7948 = (*s)
        .v7
        .wrapping_add(18446744073709549832 as u64 as u64);
    profile_write((*s).ctx, (*s).v7948, 4 as u64, v7947);
    let mut v7950: u32 = (v7946 as u64
        ^ 2624354603 as u64 as u64) as u32;
    let mut v7951: u32 = (v7950 as u64)
        .wrapping_mul(812687850 as u64 as u64) as u32;
    let mut v7952: u32 = (v7951 as u64
        & 4022329214 as u64 as u64) as u32;
    let mut v7953: u64 = profile_read((*s).ctx, (*s).v4793, 8 as u64);
    let mut v7954: u32 = v7953 as u32;
    let mut v7955: u32 = (v7954 as u64
        ^ 1952392757 as u64 as u64) as u32;
    let mut v7956: u32 = (v7950 as u64)
        .wrapping_mul(2553827573 as u64 as u64) as u32;
    let mut v7957: u32 = (v7956 as u64
        ^ 4158648255 as u64 as u64) as u32;
    let mut v7958: u32 = (v7955 as u64)
        .wrapping_add(136319041 as u64 as u64) as u32;
    let mut v7959: u32 = (v7958 as u64).wrapping_add(v7952 as u64)
        as u32;
    let mut v7960: u32 = (v7959 as u64).wrapping_add(v7957 as u64)
        as u32;
    let mut v7961: u64 = profile_read((*s).ctx, (*s).v949, 4 as u64);
    let mut v7962: u32 = v7961 as u32;
    let mut v7963: u32 = (v7962 as u64)
        .wrapping_mul(2155905152 as u64 as u64) as u32;
    let mut v7964: u32 = (v7962 as u64)
        .wrapping_mul(16843008 as u64 as u64) as u32;
    let mut v7965: u32 = (v7964 as u64
        & 1457305856 as u64 as u64) as u32;
    let mut v7966: u64 = v7934 as u64;
    let mut v7967: u64 = v7966
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v7968: u64 = v7967 >> 40 as u64;
    let mut v7969: u32 = v7968 as u32;
    let mut v7970: u32 = (v7969 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    profile_write((*s).ctx, (*s).v3958, 8 as u64, v7966);
    let mut v7972: u32 = (v7970 as u64).wrapping_add(v7934 as u64)
        as u32;
    let mut v7973: u64 = profile_read((*s).ctx, (*s).v2764, 4 as u64);
    let mut v7974: u32 = v7973 as u32;
    let mut v7975: u32 = ((v7974 as u64) << 5 as u64)
        as u32;
    let mut v7976: u32 = (v7975 as u64
        ^ 3925179520 as u64 as u64) as u32;
    let mut v7977: u32 = ((v7976 as u64) << 1 as u64)
        as u32;
    let mut v7978: u32 = (v7977 as u64
        & 3219133376 as u64 as u64) as u32;
    let mut v7979: u32 = (v7976 as u64)
        .wrapping_add(1609566709 as u64 as u64) as u32;
    let mut v7980: u32 = (v7979 as u64).wrapping_sub(v7978 as u64)
        as u32;
    let mut v7981: u64 = v7980 as u64;
    profile_write((*s).ctx, (*s).v319, 4 as u64, v7981);
    let mut v7983: u32 = (v7972 as u64
        ^ 4015959500 as u64 as u64) as u32;
    let mut v7984: u32 = ((v7972 as u64) << 1 as u64)
        as u32;
    let mut v7985: u32 = (v7984 as u64
        & 920 as u64 as u64) as u32;
    let mut v7986: u32 = (v7983 as u64)
        .wrapping_add(279007796 as u64 as u64) as u32;
    let mut v7987: u32 = (v7986 as u64).wrapping_add(v7985 as u64)
        as u32;
    let mut v7988: u64 = v7987 as u64;
    profile_write((*s).ctx, (*s).v1499, 8 as u64, v7988);
    let mut v7990: u64 = v7950 as u64;
    let mut v7991: u64 = v7990
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v7992: u64 = v7991 >> 40 as u64;
    let mut v7993: u32 = v7992 as u32;
    let mut v7994: u32 = (v7993 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v7995: u32 = (v7994 as u64).wrapping_add(v7950 as u64)
        as u32;
    let mut v7996: u32 = (v7963 as u64)
        .wrapping_add(728652995 as u64 as u64) as u32;
    let mut v7997: u32 = (v7996 as u64).wrapping_sub(v7965 as u64)
        as u32;
    let mut v7998: u64 = profile_read((*s).ctx, (*s).v4787, 4 as u64);
    let mut v7999: u32 = v7998 as u32;
    let mut v8000: u32 = (v7997 as u64 ^ v7999 as u64) as u32;
    let mut v8001: u32 = (v7929 as u64)
        .wrapping_add(1168552540 as u64 as u64) as u32;
    let mut v8002: u32 = (v8001 as u64).wrapping_sub(v7931 as u64)
        as u32;
    let mut v8003: u32 = (v8000 as u64 ^ v8002 as u64) as u32;
    let mut v8004: u64 = v8003 as u64;
    (*s).v8005 = (*s)
        .v7
        .wrapping_add(18446744073709550160 as u64 as u64);
    profile_write((*s).ctx, (*s).v8005, 4 as u64, v8004);
    let mut v8007: u32 = (v7995 as u64
        ^ 3137068991 as u64 as u64) as u32;
    let mut v8008: u32 = ((v7995 as u64) << 1 as u64)
        as u32;
    let mut v8009: u32 = (v8008 as u64
        & 894 as u64 as u64) as u32;
    let mut v8010: u32 = (v8007 as u64)
        .wrapping_add(1157898305 as u64 as u64) as u32;
    let mut v8011: u32 = (v8010 as u64).wrapping_add(v8009 as u64)
        as u32;
    let mut v8012: u64 = v8011 as u64;
    profile_write((*s).ctx, (*s).v2468, 8 as u64, v8012);
    let mut v8014: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v8015: u32 = v8014 as u32;
    let mut v8016: u32 = ((v8015 as u64) << 2 as u64)
        as u32;
    let mut v8017: u64 = v8016 as u64;
    profile_write((*s).ctx, (*s).v949, 8 as u64, v8017);
    let mut v8019: u32 = (v8015 as u64
        ^ 1870508088 as u64 as u64) as u32;
    let mut v8020: u64 = v8019 as u64;
    profile_write((*s).ctx, (*s).v363, 8 as u64, v8020);
    let mut v8022: u32 = (v8019 as u64)
        .wrapping_mul(2199680026 as u64 as u64) as u32;
    let mut v8023: u32 = (v8022 as u64
        & 4182507518 as u64 as u64) as u32;
    let mut v8024: u32 = (v7939 as u64).wrapping_add(v8023 as u64)
        as u32;
    let mut v8025: u32 = (v8019 as u64)
        .wrapping_mul(3247323661 as u64 as u64) as u32;
    let mut v8026: u32 = (v8025 as u64
        ^ 4238737407 as u64 as u64) as u32;
    let mut v8027: u32 = (v8024 as u64).wrapping_add(v8026 as u64)
        as u32;
    let mut v8028: u32 = (v7960 as u64
        ^ 1876948087 as u64 as u64) as u32;
    let mut v8029: u32 = (v8027 as u64).wrapping_add(v8028 as u64)
        as u32;
    let mut v8030: u32 = (v7809 as u64)
        .wrapping_add(1971939508 as u64 as u64) as u32;
    let mut v8031: u64 = v8030 as u64;
    profile_write((*s).ctx, (*s).v5236, 4 as u64, v8031);
    let mut v8033: u64 = profile_read((*s).ctx, (*s).v4009, 8 as u64);
    let mut v8034: u32 = v8033 as u32;
    let mut v8035: u32 = (v8034 as u64
        ^ 1403213315 as u64 as u64) as u32;
    let mut v8036: u32 = (v8030 as u64
        ^ 1971939508 as u64 as u64) as u32;
    let mut v8037: u64 = v8036 as u64;
    profile_write((*s).ctx, (*s).v822, 4 as u64, v8037);
    let mut v8039: u32 = (v8035 as u64).wrapping_add(v8036 as u64)
        as u32;
    let mut v8040: u32 = (v8039 as u64
        ^ 4267948927 as u64 as u64) as u32;
    let mut v8041: u64 = profile_read((*s).ctx, (*s).v219, 8 as u64);
    let mut v8042: u32 = v8041 as u32;
    let mut v8043: u32 = (v8042 as u64
        ^ 3579805425 as u64 as u64) as u32;
    let mut v8044: u32 = (v8043 as u64).wrapping_add(v8040 as u64)
        as u32;
    let mut v8045: u32 = ((v8039 as u64) << 1 as u64)
        as u32;
    let mut v8046: u32 = (v8045 as u64
        & 4240930558 as u64 as u64) as u32;
    let mut v8047: u32 = (v8044 as u64).wrapping_add(v8046 as u64)
        as u32;
    let mut v8048: u64 = v8047 as u64;
    profile_write((*s).ctx, (*s).v1287, 8 as u64, v8048);
    let mut v8050: u32 = (v8047 as u64)
        .wrapping_add(91191319 as u64 as u64) as u32;
    let mut v8051: u64 = v8050 as u64;
    profile_write((*s).ctx, (*s).v4787, 4 as u64, v8051);
    let mut v8053: u64 = profile_read((*s).ctx, (*s).v498, 8 as u64);
    let mut v8054: u32 = v8053 as u32;
    let mut v8055: u32 = (v8054 as u64)
        .wrapping_add(4294957022 as u64 as u64) as u32;
    let mut v8056: u64 = v8055 as i32 as u64;
    let mut v8057: u64 = v8056 << 3 as u64;
    let mut v8058: u64 = v8057.wrapping_add((*s).v84);
    let mut v8059: u64 = profile_read((*s).ctx, v8058, 8 as u64);
    let mut v8060: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v8061: u64 = v8059
        .wrapping_add(18446744073082316333 as u64 as u64);
    let mut v8062: u64 = v8060 << 2 as u64;
    let mut v8063: u64 = v8062
        & 17179869180 as u64 as u64;
    let mut v8064: u64 = v8063.wrapping_add(v8061);
    let mut v8065: u64 = profile_read((*s).ctx, v8064, 4 as u64);
    let mut v8066: u32 = v8065 as u32;
    let mut v8067: u32 = (v8066 as u64)
        .wrapping_mul(3130124831 as u64 as u64) as u32;
    let mut v8068: u32 = (v8066 as u64)
        .wrapping_mul(1965282366 as u64 as u64) as u32;
    let mut v8069: u32 = (v8068 as u64)
        .wrapping_add(2002899272 as u64 as u64) as u32;
    let mut v8070: u32 = (v8069 as u64
        & 2948798404 as u64 as u64) as u32;
    let mut v8071: u64 = v7988 << 2 as u64;
    let mut v8072: u64 = v8061.wrapping_add(v8071);
    let mut v8073: u64 = profile_read((*s).ctx, v8072, 4 as u64);
    profile_write((*s).ctx, (*s).v3279, 8 as u64, v8059);
    let mut v8075: u32 = v8073 as u32;
    let mut v8076: u32 = (v8075 as u64)
        .wrapping_mul(3130124831 as u64 as u64) as u32;
    let mut v8077: u32 = (v8075 as u64)
        .wrapping_mul(354669630 as u64 as u64) as u32;
    let mut v8078: u32 = (v8077 as u64)
        .wrapping_add(392286536 as u64 as u64) as u32;
    let mut v8079: u32 = (v8078 as u64
        & 483350988 as u64 as u64) as u32;
    let mut v8080: u32 = (v8054 as u64)
        .wrapping_add(4294957883 as u64 as u64) as u32;
    let mut v8081: u64 = v8080 as i32 as u64;
    let mut v8082: u64 = v8081 << 3 as u64;
    let mut v8083: u64 = v8082.wrapping_add((*s).v84);
    let mut v8084: u64 = profile_read((*s).ctx, v8083, 8 as u64);
    profile_write((*s).ctx, (*s).v28, 8 as u64, v8084);
    let mut v8086: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v8087: u64 = v8084
        .wrapping_add(18446744072492188818 as u64 as u64);
    let mut v8088: u64 = v8086 << 2 as u64;
    let mut v8089: u64 = v8087.wrapping_add(v8088);
    let mut v8090: u64 = profile_read((*s).ctx, v8089, 4 as u64);
    let mut v8091: u32 = v8090 as u32;
    let mut v8092: u32 = ((v8091 as u64) << 1 as u64)
        as u32;
    let mut v8093: u32 = (v8091 as u64
        ^ 1245377279 as u64 as u64) as u32;
    let mut v8094: u64 = profile_read((*s).ctx, (*s).v1832, 8 as u64);
    let mut v8095: u32 = v8094 as u32;
    let mut v8096: u32 = (v8095 as u64
        ^ 1308763680 as u64 as u64) as u32;
    let mut v8097: u32 = (v8096 as u64).wrapping_add(v8093 as u64)
        as u32;
    let mut v8098: u32 = ((v7960 as u64) << 1 as u64)
        as u32;
    let mut v8099: u32 = (v8098 as u64
        & 3753896174 as u64 as u64) as u32;
    let mut v8100: u32 = (v8029 as u64).wrapping_add(v8099 as u64)
        as u32;
    let mut v8101: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v8102: u32 = v8101 as u32;
    let mut v8103: u32 = (v8102 as u64
        ^ 2071935330 as u64 as u64) as u32;
    let mut v8104: u32 = (v8103 as u64)
        .wrapping_mul(2095287270 as u64 as u64) as u32;
    let mut v8105: u32 = (v8104 as u64
        & 4143918926 as u64 as u64) as u32;
    let mut v8106: u32 = (v8100 as u64).wrapping_add(v8105 as u64)
        as u32;
    let mut v8107: u32 = (v8103 as u64)
        .wrapping_mul(1047643635 as u64 as u64) as u32;
    let mut v8108: u32 = (v8107 as u64
        ^ 4219443111 as u64 as u64) as u32;
    let mut v8109: u32 = (v8106 as u64).wrapping_add(v8108 as u64)
        as u32;
    let mut v8110: u64 = v8109 as u64;
    profile_write((*s).ctx, (*s).v3403, 8 as u64, v8110);
    let mut v8112: u32 = (v8067 as u64)
        .wrapping_add(2475848838 as u64 as u64) as u32;
    let mut v8113: u32 = (v8112 as u64).wrapping_sub(v8070 as u64)
        as u32;
    let mut v8114: u32 = (v8097 as u64
        ^ 4159565823 as u64 as u64) as u32;
    let mut v8115: u32 = (v8113 as u64
        ^ 3010539164 as u64 as u64) as u32;
    let mut v8116: u32 = ((v8097 as u64) << 1 as u64)
        as u32;
    let mut v8117: u32 = (v8116 as u64
        & 4024164350 as u64 as u64) as u32;
    let mut v8118: u32 = (v8092 as u64
        ^ 1804212736 as u64 as u64) as u32;
    let mut v8119: u32 = (v8118 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v8120: u32 = (v8119 as u64
        ^ 2877259071 as u64 as u64) as u32;
    let mut v8121: u32 = ((v8119 as u64) << 1 as u64)
        as u32;
    let mut v8122: u32 = (v8121 as u64
        & 1459550844 as u64 as u64) as u32;
    let mut v8123: u32 = (v8115 as u64)
        .wrapping_add(1553109698 as u64 as u64) as u32;
    let mut v8124: u32 = (v8123 as u64).wrapping_add(v8114 as u64)
        as u32;
    let mut v8125: u32 = (v8124 as u64).wrapping_add(v8120 as u64)
        as u32;
    let mut v8126: u32 = (v8125 as u64).wrapping_add(v8117 as u64)
        as u32;
    let mut v8127: u32 = (v8126 as u64).wrapping_add(v8122 as u64)
        as u32;
    let mut v8128: u64 = v8127 as u64;
    profile_write((*s).ctx, (*s).v1384, 8 as u64, v8128);
    profile_write((*s).ctx, (*s).v4085, 8 as u64, v7708);
    let mut v8131: u32 = (v7706 as u64
        ^ 3262875713 as u64 as u64) as u32;
    let mut v8132: u64 = v8131 as u64;
    profile_write((*s).ctx, (*s).v4018, 8 as u64, v8132);
    let mut v8134: u64 = v8132
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v8135: u64 = v8134 >> 40 as u64;
    let mut v8136: u64 = v8103 as u64;
    let mut v8137: u32 = v8135 as u32;
    let mut v8138: u32 = (v8137 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v8139: u32 = (v8138 as u64).wrapping_add(v8131 as u64)
        as u32;
    let mut v8140: u64 = v8139 as u64;
    profile_write((*s).ctx, (*s).v1832, 8 as u64, v8140);
    let mut v8142: u64 = v8012 << 2 as u64;
    let mut v8143: u64 = v8142.wrapping_add(v8061);
    let mut v8144: u64 = profile_read((*s).ctx, v8143, 4 as u64);
    let mut v8145: u64 = profile_read((*s).ctx, (*s).v1066, 8 as u64);
    let mut v8146: u64 = profile_read((*s).ctx, (*s).v3566, 8 as u64);
    let mut v8147: u32 = v8146 as u32;
    let mut v8148: u32 = (v8147 as u64
        ^ 2334020392 as u64 as u64) as u32;
    profile_write((*s).ctx, (*s).v818, 4 as u64, v8136);
    let mut v8150: u32 = (v8148 as u64 | v8103 as u64) as u32;
    let mut v8151: u32 = ((v8150 as u64) << 1 as u64)
        as u32;
    let mut v8152: u32 = (v8151 as u64
        & 2352760198 as u64 as u64) as u32;
    let mut v8153: u32 = (v8150 as u64)
        .wrapping_add(1176380099 as u64 as u64) as u32;
    let mut v8154: u32 = (v8153 as u64).wrapping_sub(v8152 as u64)
        as u32;
    let mut v8155: u64 = v8154 as u64;
    profile_write((*s).ctx, (*s).v4091, 4 as u64, v8155);
    let mut v8157: u32 = (v8150 as u64
        ^ 792099325 as u64 as u64) as u32;
    let mut v8158: u32 = (v8151 as u64
        & 1584198650 as u64 as u64) as u32;
    let mut v8159: u32 = (v8158 as u64).wrapping_add(v8157 as u64)
        as u32;
    let mut v8160: u64 = v8159 as u64;
    profile_write((*s).ctx, (*s).v1066, 4 as u64, v8160);
    let mut v8162: u32 = (v8159 as u64)
        .wrapping_add(3502867971 as u64 as u64) as u32;
    let mut v8163: u64 = v8162 as u64;
    let mut v8164: u64 = v8163
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v8165: u64 = v8164 >> 40 as u64;
    let mut v8166: u32 = v8144 as u32;
    let mut v8167: u32 = (v8166 as u64)
        .wrapping_mul(3130124831 as u64 as u64) as u32;
    let mut v8168: u32 = (v8166 as u64)
        .wrapping_mul(1965282366 as u64 as u64) as u32;
    let mut v8169: u32 = (v8168 as u64)
        .wrapping_add(2002899272 as u64 as u64) as u32;
    let mut v8170: u32 = (v8169 as u64
        & 3614896678 as u64 as u64) as u32;
    let mut v8171: u32 = (v8167 as u64)
        .wrapping_add(2808897975 as u64 as u64) as u32;
    let mut v8172: u32 = (v8171 as u64).wrapping_sub(v8170 as u64)
        as u32;
    let mut v8173: u32 = (v8172 as u64
        ^ 1892950930 as u64 as u64) as u32;
    let mut v8174: u32 = (v8173 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v8175: u32 = (v8174 as u64
        ^ 268418879 as u64 as u64) as u32;
    let mut v8176: u32 = v8145 as u32;
    let mut v8177: u32 = ((v8174 as u64) << 1 as u64)
        as u32;
    let mut v8178: u32 = (v8177 as u64
        & 536837758 as u64 as u64) as u32;
    let mut v8179: u32 = (v8176 as u64)
        .wrapping_add(4026548417 as u64 as u64) as u32;
    let mut v8180: u32 = (v8179 as u64).wrapping_add(v8175 as u64)
        as u32;
    let mut v8181: u32 = (v8180 as u64).wrapping_add(v8178 as u64)
        as u32;
    let mut v8182: u32 = v8165 as u32;
    let mut v8183: u32 = (v8182 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v8184: u32 = (v8183 as u64).wrapping_add(v8162 as u64)
        as u32;
    let mut v8185: u64 = v8184 as u64;
    profile_write((*s).ctx, (*s).v3986, 8 as u64, v8185);
    let mut v8187: u64 = profile_read((*s).ctx, (*s).v5236, 4 as u64);
    let mut v8188: u32 = v8187 as u32;
    let mut v8189: u32 = (v8188 as u64
        & 254 as u64 as u64) as u32;
    let mut v8190: u32 = (v8189 as u64
        ^ 246 as u64 as u64) as u32;
    let mut v8191: u32 = ((v8190 as u64) << 1 as u64)
        as u32;
    let mut v8192: u32 = (v8191 as u64
        & 316 as u64 as u64) as u32;
    let mut v8193: u32 = (v8190 as u64)
        .wrapping_add(6647199 as u64 as u64) as u32;
    let mut v8194: u32 = (v8193 as u64).wrapping_sub(v8192 as u64)
        as u32;
    let mut v8195: u32 = (v8194 as u64
        ^ 3631517 as u64 as u64) as u32;
    let mut v8196: u32 = ((v8195 as u64) << 1 as u64)
        as u32;
    let mut v8197: u32 = (v8196 as u64
        & 2361460 as u64 as u64) as u32;
    let mut v8198: u32 = (v8195 as u64)
        .wrapping_add(817781818 as u64 as u64) as u32;
    let mut v8199: u32 = (v8198 as u64).wrapping_sub(v8197 as u64)
        as u32;
    let mut v8200: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v8201: u32 = v8200 as u32;
    let mut v8202: u32 = (v8201 as u64
        ^ 3341156264 as u64 as u64) as u32;
    let mut v8203: u32 = (v8199 as u64
        ^ 820795514 as u64 as u64) as u32;
    let mut v8204: u32 = (v8203 as u64 | v8202 as u64) as u32;
    let mut v8205: u32 = (v8076 as u64)
        .wrapping_add(1243125130 as u64 as u64) as u32;
    let mut v8206: u32 = (v8205 as u64).wrapping_sub(v8079 as u64)
        as u32;
    let mut v8207: u32 = (v8181 as u64
        ^ 3715825087 as u64 as u64) as u32;
    let mut v8208: u32 = (v8206 as u64
        ^ 3942058392 as u64 as u64) as u32;
    let mut v8209: u32 = (v8207 as u64).wrapping_add(v8208 as u64)
        as u32;
    let mut v8210: u32 = ((v8181 as u64) << 1 as u64)
        as u32;
    let mut v8211: u32 = (v8210 as u64
        & 3136682878 as u64 as u64) as u32;
    let mut v8212: u32 = (v8209 as u64).wrapping_add(v8211 as u64)
        as u32;
    let mut v8213: u64 = v8212 as u64;
    profile_write((*s).ctx, (*s).v3990, 8 as u64, v8213);
    let mut v8215: u32 = (v8212 as u64)
        .wrapping_add(579142209 as u64 as u64) as u32;
    let mut v8216: u64 = v8215 as u64;
    (*s).v8217 = (*s)
        .v7
        .wrapping_add(18446744073709550216 as u64 as u64);
    profile_write((*s).ctx, (*s).v8217, 4 as u64, v8216);
    (*s).v8219 = (*s)
        .v7
        .wrapping_add(18446744073709550048 as u64 as u64);
    profile_write((*s).ctx, (*s).v8219, 8 as u64, v7789);
    let mut v8221: u32 = (v7788 as u64
        ^ 2506343025 as u64 as u64) as u32;
    let mut v8222: u32 = (v8221 as u64)
        .wrapping_mul(1755702974 as u64 as u64) as u32;
    let mut v8223: u32 = (v8222 as u64
        & 4160561140 as u64 as u64) as u32;
    let mut v8224: u64 = profile_read((*s).ctx, (*s).v1189, 8 as u64);
    let mut v8225: u32 = v8224 as u32;
    let mut v8226: u32 = (v8225 as u64
        ^ 1379680259 as u64 as u64) as u32;
    let mut v8227: u32 = (v8221 as u64)
        .wrapping_mul(877851487 as u64 as u64) as u32;
    let mut v8228: u32 = (v8227 as u64
        ^ 2080280570 as u64 as u64) as u32;
    let mut v8229: u32 = (v8223 as u64)
        .wrapping_add(2214686726 as u64 as u64) as u32;
    let mut v8230: u32 = (v8229 as u64).wrapping_add(v8228 as u64)
        as u32;
    let mut v8231: u32 = (v8230 as u64).wrapping_add(v8226 as u64)
        as u32;
    let mut v8232: u32 = (v8231 as u64
        ^ 4292861887 as u64 as u64) as u32;
    let mut v8233: u32 = ((v8231 as u64) << 1 as u64)
        as u32;
    let mut v8234: u32 = (v8233 as u64
        & 4290756478 as u64 as u64) as u32;
    let mut v8235: u32 = (v8234 as u64).wrapping_add(v8232 as u64)
        as u32;
    let mut v8236: u32 = ((v8204 as u64) << 1 as u64)
        as u32;
    let mut v8237: u64 = v8236 as u64;
    profile_write((*s).ctx, (*s).v780, 8 as u64, v8237);
    let mut v8239: u32 = (v8236 as u64
        & 4210023514 as u64 as u64) as u32;
    let mut v8240: u32 = (v8204 as u64)
        .wrapping_add(2105011757 as u64 as u64) as u32;
    let mut v8241: u32 = (v8240 as u64).wrapping_sub(v8239 as u64)
        as u32;
    let mut v8242: u32 = (v8241 as u64
        ^ 2105011757 as u64 as u64) as u32;
    let mut v8243: u32 = (v8242 as u64)
        .wrapping_mul(391780674 as u64 as u64) as u32;
    let mut v8244: u32 = (v8243 as u64
        & 1056660904 as u64 as u64) as u32;
    let mut v8245: u32 = (v8235 as u64).wrapping_add(v8244 as u64)
        as u32;
    let mut v8246: u32 = (v8242 as u64)
        .wrapping_mul(3417115809 as u64 as u64) as u32;
    let mut v8247: u32 = (v8246 as u64
        ^ 2675814100 as u64 as u64) as u32;
    let mut v8248: u32 = (v8245 as u64).wrapping_add(v8247 as u64)
        as u32;
    let mut v8249: u64 = v8248 as u64;
    profile_write((*s).ctx, (*s).v3566, 8 as u64, v8249);
    let mut v8251: u64 = profile_read((*s).ctx, (*s).v219, 8 as u64);
    let mut v8252: u32 = v8251 as u32;
    let mut v8253: u32 = (v8252 as u64
        & 254 as u64 as u64) as u32;
    let mut v8254: u32 = (v8253 as u64
        ^ 38 as u64 as u64) as u32;
    let mut v8255: u32 = ((v8254 as u64) << 1 as u64)
        as u32;
    let mut v8256: u32 = (v8255 as u64
        & 200 as u64 as u64) as u32;
    let mut v8257: u32 = (v8254 as u64)
        .wrapping_add(725605 as u64 as u64) as u32;
    let mut v8258: u32 = (v8257 as u64).wrapping_sub(v8256 as u64)
        as u32;
    let mut v8259: u32 = (v8258 as u64
        ^ 118893 as u64 as u64) as u32;
    let mut v8260: u32 = ((v8259 as u64) << 1 as u64)
        as u32;
    let mut v8261: u32 = (v8260 as u64
        & 1148244 as u64 as u64) as u32;
    let mut v8262: u32 = (v8259 as u64)
        .wrapping_add(25807531 as u64 as u64) as u32;
    let mut v8263: u32 = (v8262 as u64).wrapping_sub(v8261 as u64)
        as u32;
    let mut v8264: u64 = profile_read((*s).ctx, (*s).v745, 8 as u64);
    let mut v8265: u32 = v8264 as u32;
    let mut v8266: u32 = (v8265 as u64
        ^ 1530532319 as u64 as u64) as u32;
    let mut v8267: u64 = v8266 as u64;
    profile_write((*s).ctx, (*s).v745, 8 as u64, v8267);
    let mut v8269: u32 = (v8263 as u64
        ^ 25364619 as u64 as u64) as u32;
    let mut v8270: u32 = (v8269 as u64 | v8266 as u64) as u32;
    let mut v8271: u32 = ((v8270 as u64) << 1 as u64)
        as u32;
    let mut v8272: u32 = (v8271 as u64
        & 3615593520 as u64 as u64) as u32;
    let mut v8273: u32 = (v8270 as u64).wrapping_sub(v8272 as u64)
        as u32;
    let mut v8274: u32 = (v8273 as u64)
        .wrapping_add(1807796760 as u64 as u64) as u32;
    let mut v8275: u64 = v8274 as u64;
    profile_write((*s).ctx, (*s).v3264, 8 as u64, v8275);
    let mut v8277: u64 = profile_read((*s).ctx, (*s).v883, 4 as u64);
    let mut v8278: u32 = v8277 as u32;
    let mut v8279: u32 = (v8278 as u64
        ^ 1501969631 as u64 as u64) as u32;
    let mut v8280: u32 = (v8274 as u64
        ^ 1807796760 as u64 as u64) as u32;
    let mut v8281: u32 = (v8280 as u64).wrapping_add(v8279 as u64)
        as u32;
    let mut v8282: u32 = (v8281 as u64
        ^ 1207205473 as u64 as u64) as u32;
    let mut v8283: u64 = profile_read((*s).ctx, (*s).v6814, 8 as u64);
    let mut v8284: u32 = v8283 as u32;
    let mut v8285: u32 = (v8284 as u64
        ^ 1094397649 as u64 as u64) as u32;
    let mut v8286: u32 = (v8282 as u64).wrapping_add(v8285 as u64)
        as u32;
    let mut v8287: u32 = ((v8281 as u64) << 1 as u64)
        as u32;
    let mut v8288: u32 = (v8287 as u64
        & 2414410946 as u64 as u64) as u32;
    let mut v8289: u32 = (v8286 as u64).wrapping_add(v8288 as u64)
        as u32;
    let mut v8290: u64 = v8289 as u64;
    profile_write((*s).ctx, (*s).v1189, 8 as u64, v8290);
    let mut v8292: u32 = ((v8284 as u64) << 1 as u64)
        as u32;
    let mut v8293: u32 = (v8292 as u64
        ^ 2106171996 as u64 as u64) as u32;
    let mut v8294: u32 = ((v8293 as u64) << 1 as u64)
        as u32;
    let mut v8295: u32 = (v8294 as u64
        & 646525676 as u64 as u64) as u32;
    let mut v8296: u32 = (v8293 as u64)
        .wrapping_add(323262839 as u64 as u64) as u32;
    let mut v8297: u32 = (v8296 as u64).wrapping_sub(v8295 as u64)
        as u32;
    let mut v8298: u32 = (v8284 as u64
        ^ 2366850328 as u64 as u64) as u32;
    let mut v8299: u64 = profile_read((*s).ctx, (*s).v814, 4 as u64);
    let mut v8300: u32 = v8299 as u32;
    let mut v8301: u32 = (v8297 as u64 ^ v8300 as u64) as u32;
    let mut v8302: u32 = (v8301 as u64 ^ v8298 as u64) as u32;
    let mut v8303: u64 = v8302 as u64;
    (*s).v8304 = (*s)
        .v7
        .wrapping_add(18446744073709550352 as u64 as u64);
    profile_write((*s).ctx, (*s).v8304, 4 as u64, v8303);
    let mut v8306: u64 = profile_read((*s).ctx, (*s).v3954, 8 as u64);
    let mut v8307: u32 = v8306 as u32;
    let mut v8308: u64 = profile_read((*s).ctx, (*s).v307, 8 as u64);
    let mut v8309: u64 = profile_read((*s).ctx, (*s).v363, 4 as u64);
    let mut v8310: u32 = v8308 as u32;
    let mut v8311: u32 = (v8310 as u64
        ^ 4163722663 as u64 as u64) as u32;
    let mut v8312: u32 = v8309 as u32;
    let mut v8313: u32 = (v8311 as u64 | v8312 as u64) as u32;
    let mut v8314: u32 = (v8313 as u64
        ^ 2146430871 as u64 as u64) as u32;
    let mut v8315: u32 = ((v8313 as u64) << 1 as u64)
        as u32;
    let mut v8316: u32 = (v8315 as u64
        & 4292861742 as u64 as u64) as u32;
    let mut v8317: u32 = (v8314 as u64)
        .wrapping_add(2148536425 as u64 as u64) as u32;
    let mut v8318: u32 = (v8317 as u64).wrapping_add(v8316 as u64)
        as u32;
    let mut v8319: u64 = v8318 as u64;
    let mut v8320: u64 = v8319
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v8321: u64 = v8320 >> 40 as u64;
    let mut v8322: u32 = (v8315 as u64
        & 422427404 as u64 as u64) as u32;
    let mut v8323: u32 = (v8313 as u64).wrapping_sub(v8322 as u64)
        as u32;
    let mut v8324: u32 = (v8323 as u64)
        .wrapping_add(211213702 as u64 as u64) as u32;
    let mut v8325: u32 = (v8307 as u64
        ^ 57828134 as u64 as u64) as u32;
    let mut v8326: u64 = v8325 as u64;
    let mut v8327: u64 = v8326
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v8328: u64 = v8327 >> 40 as u64;
    let mut v8329: u32 = v8328 as u32;
    let mut v8330: u32 = (v8329 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v8331: u32 = (v8330 as u64).wrapping_add(v8325 as u64)
        as u32;
    let mut v8332: u32 = ((v8331 as u64) << 1 as u64)
        as u32;
    let mut v8333: u32 = (v8332 as u64
        & 710 as u64 as u64) as u32;
    let mut v8334: u32 = (v8331 as u64).wrapping_sub(v8333 as u64)
        as u32;
    let mut v8335: u32 = v8321 as u32;
    let mut v8336: u32 = (v8335 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v8337: u32 = (v8336 as u64).wrapping_add(v8318 as u64)
        as u32;
    let mut v8338: u64 = v8337 as u64;
    let mut v8339: u64 = profile_read((*s).ctx, (*s).v2555, 4 as u64);
    let mut v8340: u64 = profile_read((*s).ctx, (*s).v2764, 4 as u64);
    let mut v8341: u64 = profile_read((*s).ctx, (*s).v319, 4 as u64);
    let mut v8342: u64 = v8339 ^ v8340;
    let mut v8343: u64 = v8342 ^ v8341;
    let mut v8344: u64 = v8343 ^ v8306;
    let mut v8345: u32 = v8344 as u32;
    let mut v8346: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v8347: u64 = v8346
        .wrapping_add(18446744072492188818 as u64 as u64);
    let mut v8348: u64 = v8338 << 2 as u64;
    let mut v8349: u64 = v8347.wrapping_add(v8348);
    let mut v8350: u64 = profile_read((*s).ctx, v8349, 4 as u64);
    let mut v8351: u32 = v8350 as u32;
    let mut v8352: u32 = (v8351 as u64
        ^ 3049590016 as u64 as u64) as u32;
    let mut v8353: u32 = (v8352 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v8354: u32 = (v8353 as u64
        ^ 1069530684 as u64 as u64) as u32;
    let mut v8355: u64 = profile_read((*s).ctx, (*s).v955, 8 as u64);
    let mut v8356: u32 = v8355 as u32;
    let mut v8357: u32 = (v8356 as u64
        ^ 1501969631 as u64 as u64) as u32;
    let mut v8358: u32 = ((v8353 as u64) << 1 as u64)
        as u32;
    let mut v8359: u32 = (v8358 as u64
        & 2139061368 as u64 as u64) as u32;
    let mut v8360: u32 = (v8357 as u64)
        .wrapping_add(3225436612 as u64 as u64) as u32;
    let mut v8361: u32 = (v8360 as u64).wrapping_add(v8354 as u64)
        as u32;
    let mut v8362: u32 = (v8361 as u64).wrapping_add(v8359 as u64)
        as u32;
    let mut v8363: u32 = (v8221 as u64)
        .wrapping_mul(1186563978 as u64 as u64) as u32;
    let mut v8364: u32 = (v8363 as u64
        & 4202692514 as u64 as u64) as u32;
    let mut v8365: u64 = profile_read((*s).ctx, (*s).v674, 8 as u64);
    let mut v8366: u32 = v8365 as u32;
    let mut v8367: u32 = (v8366 as u64
        ^ 1308763680 as u64 as u64) as u32;
    let mut v8368: u32 = (v8221 as u64)
        .wrapping_mul(2740765637 as u64 as u64) as u32;
    let mut v8369: u32 = (v8368 as u64
        ^ 2101346257 as u64 as u64) as u32;
    let mut v8370: u32 = (v8364 as u64)
        .wrapping_add(2193621039 as u64 as u64) as u32;
    let mut v8371: u32 = (v8370 as u64).wrapping_add(v8369 as u64)
        as u32;
    let mut v8372: u32 = (v8371 as u64).wrapping_add(v8367 as u64)
        as u32;
    let mut v8373: u32 = (v8372 as u64
        ^ 493805471 as u64 as u64) as u32;
    let mut v8374: u32 = ((v8372 as u64) << 1 as u64)
        as u32;
    let mut v8375: u32 = (v8374 as u64
        & 987610942 as u64 as u64) as u32;
    let mut v8376: u32 = (v8375 as u64).wrapping_add(v8373 as u64)
        as u32;
    let mut v8377: u64 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    let mut v8378: u32 = v8377 as u32;
    let mut v8379: u32 = (v8378 as u64
        & 488974408 as u64 as u64) as u32;
    let mut v8380: u32 = (v8204 as u64)
        .wrapping_add(244487204 as u64 as u64) as u32;
    let mut v8381: u32 = (v8380 as u64).wrapping_sub(v8379 as u64)
        as u32;
    let mut v8382: u32 = (v8381 as u64
        ^ 244487204 as u64 as u64) as u32;
    let mut v8383: u32 = (v8382 as u64)
        .wrapping_mul(3108403318 as u64 as u64) as u32;
    let mut v8384: u32 = (v8383 as u64
        & 4292705782 as u64 as u64) as u32;
    let mut v8385: u32 = (v8376 as u64).wrapping_add(v8384 as u64)
        as u32;
    let mut v8386: u32 = (v8382 as u64)
        .wrapping_mul(1554201659 as u64 as u64) as u32;
    let mut v8387: u32 = (v8386 as u64
        ^ 4293836539 as u64 as u64) as u32;
    let mut v8388: u32 = (v8385 as u64).wrapping_add(v8387 as u64)
        as u32;
    let mut v8389: u64 = v8388 as u64;
    profile_write((*s).ctx, (*s).v883, 8 as u64, v8389);
    let mut v8391: u64 = profile_read((*s).ctx, (*s).v1768, 4 as u64);
    let mut v8392: u32 = (v8334 as u64)
        .wrapping_add(117517667 as u64 as u64) as u32;
    let mut v8393: u32 = (v8392 as u64
        ^ 117517667 as u64 as u64) as u32;
    let mut v8394: u64 = v8393 as u64;
    let mut v8395: u64 = profile_read((*s).ctx, (*s).v498, 8 as u64);
    let mut v8396: u32 = v8395 as u32;
    let mut v8397: u32 = (v8396 as u64)
        .wrapping_add(4294957519 as u64 as u64) as u32;
    let mut v8398: u64 = v8397 as i32 as u64;
    let mut v8399: u64 = v8398 << 3 as u64;
    let mut v8400: u64 = v8399.wrapping_add((*s).v84);
    let mut v8401: u64 = profile_read((*s).ctx, v8400, 8 as u64);
    profile_write((*s).ctx, (*s).v307, 8 as u64, v8401);
    let mut v8403: u32 = (v8362 as u64
        ^ 4284478455 as u64 as u64) as u32;
    let mut v8404: u64 = v8401
        .wrapping_add(18446744073387664638 as u64 as u64);
    let mut v8405: u64 = v8394 << 2 as u64;
    let mut v8406: u64 = v8404.wrapping_add(v8405);
    let mut v8407: u64 = profile_read((*s).ctx, v8406, 4 as u64);
    let mut v8408: u32 = v8407 as u32;
    let mut v8409: u32 = (v8392 as u64 ^ v8408 as u64) as u32;
    let mut v8410: u32 = (v8409 as u64
        ^ 4104347814 as u64 as u64) as u32;
    let mut v8411: u32 = ((v8362 as u64) << 1 as u64)
        as u32;
    let mut v8412: u32 = (v8411 as u64
        & 4273989614 as u64 as u64) as u32;
    let mut v8413: u32 = (v8412 as u64).wrapping_add(v8403 as u64)
        as u32;
    let mut v8414: u32 = (v8413 as u64).wrapping_add(v8410 as u64)
        as u32;
    let mut v8415: u64 = v8414 as u64;
    profile_write((*s).ctx, (*s).v319, 8 as u64, v8415);
    let mut v8417: u32 = (v8414 as u64)
        .wrapping_add(10488841 as u64 as u64) as u32;
    let mut v8418: u64 = v8417 as u64;
    (*s).v8419 = (*s)
        .v7
        .wrapping_add(18446744073709550320 as u64 as u64);
    profile_write((*s).ctx, (*s).v8419, 4 as u64, v8418);
    let mut v8421: u64 = profile_read((*s).ctx, (*s).v745, 4 as u64);
    let mut v8422: u64 = profile_read((*s).ctx, (*s).v4018, 8 as u64);
    let mut v8423: u32 = v8422 as u32;
    let mut v8424: u32 = (v8423 as u64)
        .wrapping_mul(108538202 as u64 as u64) as u32;
    let mut v8425: u32 = (v8424 as u64
        & 4093580950 as u64 as u64) as u32;
    let mut v8426: u64 = profile_read((*s).ctx, (*s).v1113, 8 as u64);
    let mut v8427: u32 = v8426 as u32;
    let mut v8428: u32 = (v8427 as u64
        ^ 1378982781 as u64 as u64) as u32;
    let mut v8429: u32 = (v8423 as u64)
        .wrapping_mul(2201752749 as u64 as u64) as u32;
    let mut v8430: u32 = (v8429 as u64
        ^ 2046790475 as u64 as u64) as u32;
    let mut v8431: u32 = (v8425 as u64)
        .wrapping_add(2248176821 as u64 as u64) as u32;
    let mut v8432: u32 = (v8431 as u64).wrapping_add(v8428 as u64)
        as u32;
    let mut v8433: u32 = (v8432 as u64).wrapping_add(v8430 as u64)
        as u32;
    let mut v8434: u32 = (v8433 as u64
        ^ 230554367 as u64 as u64) as u32;
    let mut v8435: u32 = ((v8433 as u64) << 1 as u64)
        as u32;
    let mut v8436: u32 = (v8435 as u64
        & 461108734 as u64 as u64) as u32;
    let mut v8437: u64 = profile_read((*s).ctx, (*s).v4091, 4 as u64);
    let mut v8438: u32 = v8437 as u32;
    let mut v8439: u32 = (v8438 as u64
        ^ 1176380099 as u64 as u64) as u32;
    let mut v8440: u32 = (v8439 as u64)
        .wrapping_mul(428332710 as u64 as u64) as u32;
    let mut v8441: u32 = (v8440 as u64
        & 369007598 as u64 as u64) as u32;
    let mut v8442: u32 = (v8439 as u64)
        .wrapping_mul(2093214547 as u64 as u64) as u32;
    let mut v8443: u32 = (v8442 as u64
        ^ 184503799 as u64 as u64) as u32;
    let mut v8444: u32 = (v8443 as u64).wrapping_add(v8441 as u64)
        as u32;
    let mut v8445: u32 = (v8444 as u64).wrapping_add(v8434 as u64)
        as u32;
    let mut v8446: u32 = (v8445 as u64).wrapping_add(v8436 as u64)
        as u32;
    let mut v8447: u64 = v8446 as u64;
    let mut v8448: u32 = (v8396 as u64)
        .wrapping_add(4294957817 as u64 as u64) as u32;
    let mut v8449: u64 = v8448 as i32 as u64;
    let mut v8450: u64 = v8449 << 3 as u64;
    let mut v8451: u64 = v8450.wrapping_add((*s).v84);
    let mut v8452: u64 = profile_read((*s).ctx, v8451, 8 as u64);
    let mut v8453: u64 = profile_read((*s).ctx, (*s).v1499, 8 as u64);
    let mut v8454: u64 = v8452
        .wrapping_add(18446744072170781522 as u64 as u64);
    let mut v8455: u64 = v8453 << 2 as u64;
    let mut v8456: u64 = v8455.wrapping_add(v8454);
    let mut v8457: u64 = profile_read((*s).ctx, v8456, 4 as u64);
    let mut v8458: u32 = v8457 as u32;
    let mut v8459: u64 = v8454.wrapping_add(v8405);
    let mut v8460: u64 = profile_read((*s).ctx, v8459, 4 as u64);
    let mut v8461: u32 = v8460 as u32;
    let mut v8462: u32 = (v8324 as u64 ^ v8345 as u64) as u32;
    let mut v8463: u32 = (v8324 as u64
        ^ 211213702 as u64 as u64) as u32;
    let mut v8464: u64 = v8463 as u64;
    let mut v8465: u64 = v8464
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v8466: u64 = v8465 >> 40 as u64;
    let mut v8467: u32 = (v8253 as u64
        ^ 180 as u64 as u64) as u32;
    let mut v8468: u32 = ((v8467 as u64) << 1 as u64)
        as u32;
    let mut v8469: u32 = (v8468 as u64
        & 276 as u64 as u64) as u32;
    let mut v8470: u32 = (v8467 as u64)
        .wrapping_add(6027 as u64 as u64) as u32;
    let mut v8471: u32 = (v8470 as u64).wrapping_sub(v8469 as u64)
        as u32;
    let mut v8472: u32 = (v8471 as u64
        ^ 1329 as u64 as u64) as u32;
    let mut v8473: u32 = ((v8472 as u64) << 1 as u64)
        as u32;
    let mut v8474: u32 = (v8473 as u64
        & 1752 as u64 as u64) as u32;
    let mut v8475: u32 = (v8472 as u64)
        .wrapping_add(658400108 as u64 as u64) as u32;
    let mut v8476: u32 = (v8475 as u64).wrapping_sub(v8474 as u64)
        as u32;
    let mut v8477: u32 = (v8476 as u64
        ^ 658403692 as u64 as u64) as u32;
    let mut v8478: u32 = v8421 as u32;
    let mut v8479: u32 = (v8477 as u64 | v8478 as u64) as u32;
    let mut v8480: u32 = ((v8479 as u64) << 1 as u64)
        as u32;
    let mut v8481: u32 = (v8480 as u64
        & 3769088746 as u64 as u64) as u32;
    let mut v8482: u32 = (v8479 as u64).wrapping_sub(v8481 as u64)
        as u32;
    let mut v8483: u32 = (v8482 as u64)
        .wrapping_add(1884544373 as u64 as u64) as u32;
    let mut v8484: u32 = v8391 as u32;
    let mut v8485: u32 = v8466 as u32;
    let mut v8486: u32 = (v8485 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v8487: u32 = (v8486 as u64).wrapping_add(v8463 as u64)
        as u32;
    let mut v8488: u64 = v8487 as u64;
    let mut v8489: u64 = profile_read((*s).ctx, (*s).v3279, 8 as u64);
    let mut v8490: u64 = profile_read((*s).ctx, (*s).v1832, 8 as u64);
    let mut v8491: u64 = v8489
        .wrapping_add(18446744073082316333 as u64 as u64);
    let mut v8492: u64 = v8490 << 2 as u64;
    let mut v8493: u64 = v8492.wrapping_add(v8491);
    let mut v8494: u64 = profile_read((*s).ctx, v8493, 4 as u64);
    let mut v8495: u64 = v8488 << 2 as u64;
    let mut v8496: u64 = v8491.wrapping_add(v8495);
    let mut v8497: u64 = profile_read((*s).ctx, v8496, 4 as u64);
    let mut v8498: u64 = v8497 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v955, 4 as u64, v8498);
    let mut v8500: u32 = (v8483 as u64 ^ v8284 as u64) as u32;
    let mut v8501: u32 = (v8500 as u64 >> 2 as u64)
        as u32;
    let mut v8502: u32 = (v8501 as u64 ^ v8484 as u64) as u32;
    let mut v8503: u32 = (v8502 as u64 ^ v8298 as u64) as u32;
    let mut v8504: u32 = (v8503 as u64 ^ v8483 as u64) as u32;
    let mut v8505: u64 = v8504 as u64;
    (*s).v8506 = (*s)
        .v7
        .wrapping_add(18446744073709550056 as u64 as u64);
    profile_write((*s).ctx, (*s).v8506, 4 as u64, v8505);
    let mut v8508: u64 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    let mut v8509: u32 = v8508 as u32;
    let mut v8510: u32 = (v8509 as u64
        & 4159363892 as u64 as u64) as u32;
    let mut v8511: u32 = (v8204 as u64
        ^ 2079681946 as u64 as u64) as u32;
    let mut v8512: u32 = (v8511 as u64)
        .wrapping_add(2215285350 as u64 as u64) as u32;
    let mut v8513: u32 = (v8512 as u64).wrapping_add(v8510 as u64)
        as u32;
    let mut v8514: u64 = v8513 as u64;
    let mut v8515: u64 = v8514
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v8516: u64 = v8515 >> 40 as u64;
    let mut v8517: u64 = v8221 as u64;
    let mut v8518: u64 = v8517
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v8519: u64 = v8518 >> 40 as u64;
    let mut v8520: u32 = v8519 as u32;
    let mut v8521: u32 = (v8520 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v8522: u32 = (v8521 as u64).wrapping_add(v8221 as u64)
        as u32;
    let mut v8523: u32 = ((v8522 as u64) << 1 as u64)
        as u32;
    let mut v8524: u32 = (v8523 as u64
        & 390 as u64 as u64) as u32;
    let mut v8525: u32 = (v8522 as u64).wrapping_sub(v8524 as u64)
        as u32;
    let mut v8526: u32 = v8516 as u32;
    let mut v8527: u32 = (v8526 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v8528: u32 = (v8527 as u64).wrapping_add(v8513 as u64)
        as u32;
    let mut v8529: u64 = v8528 as u64;
    let mut v8530: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v8531: u64 = profile_read((*s).ctx, (*s).v2468, 8 as u64);
    let mut v8532: u64 = v8530
        .wrapping_add(18446744072492188818 as u64 as u64);
    let mut v8533: u64 = v8531 << 2 as u64;
    let mut v8534: u64 = v8533.wrapping_add(v8532);
    let mut v8535: u64 = profile_read((*s).ctx, v8534, 4 as u64);
    let mut v8536: u64 = v8535 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v4009, 4 as u64, v8536);
    let mut v8538: u64 = profile_read((*s).ctx, (*s).v3986, 8 as u64);
    let mut v8539: u64 = v8538 << 2 as u64;
    let mut v8540: u64 = v8539.wrapping_add(v8532);
    let mut v8541: u64 = profile_read((*s).ctx, v8540, 4 as u64);
    let mut v8542: u64 = v8541 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v2455, 4 as u64, v8542);
    let mut v8544: u64 = v8529 << 2 as u64;
    let mut v8545: u64 = v8544.wrapping_add(v8532);
    let mut v8546: u64 = profile_read((*s).ctx, v8545, 4 as u64);
    let mut v8547: u64 = v8546 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v4091, 4 as u64, v8547);
    let mut v8549: u32 = (v8525 as u64)
        .wrapping_add(1640764611 as u64 as u64) as u32;
    let mut v8550: u64 = v8549 as u64;
    profile_write((*s).ctx, (*s).v3986, 8 as u64, v8550);
    let mut v8552: u32 = (v8549 as u64
        ^ 1640764611 as u64 as u64) as u32;
    let mut v8553: u64 = v8552 as u64;
    let mut v8554: u64 = profile_read((*s).ctx, (*s).v307, 8 as u64);
    let mut v8555: u64 = v8553 << 2 as u64;
    let mut v8556: u64 = v8555
        .wrapping_add(18446744073387664638 as u64 as u64);
    let mut v8557: u64 = v8556.wrapping_add(v8554);
    let mut v8558: u64 = profile_read((*s).ctx, v8557, 4 as u64);
    let mut v8559: u64 = v8558 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3694, 4 as u64, v8559);
    let mut v8561: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v8461 as u64
    } else {
        (v8461 as u64)
            << (13 as u64 & 31 as u64)
            | v8461 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8562: u32 = (v8561 as u64)
        .wrapping_mul(2600177326 as u64 as u64) as u32;
    let mut v8563: u32 = (v8561 as u64)
        .wrapping_mul(905387356 as u64 as u64) as u32;
    let mut v8564: u64 = v8563 as u64;
    profile_write((*s).ctx, (*s).v4037, 4 as u64, v8564);
    let mut v8566: u64 = profile_read((*s).ctx, (*s).v2625, 4 as u64);
    let mut v8567: u32 = v8566 as u32;
    let mut v8568: u32 = (v8561 as u64 ^ v8567 as u64) as u32;
    let mut v8569: u64 = v8568 as u64;
    profile_write((*s).ctx, (*s).v3950, 4 as u64, v8569);
    let mut v8571: u32 = (v8423 as u64)
        .wrapping_mul(1044544890 as u64 as u64) as u32;
    let mut v8572: u32 = (v8571 as u64
        & 1878503406 as u64 as u64) as u32;
    let mut v8573: u64 = profile_read((*s).ctx, (*s).v677, 8 as u64);
    let mut v8574: u32 = v8573 as u32;
    let mut v8575: u32 = (v8574 as u64
        ^ 1246544170 as u64 as u64) as u32;
    let mut v8576: u32 = (v8423 as u64)
        .wrapping_mul(3743497917 as u64 as u64) as u32;
    let mut v8577: u32 = (v8576 as u64
        ^ 939251703 as u64 as u64) as u32;
    let mut v8578: u32 = (v8572 as u64)
        .wrapping_add(3355715593 as u64 as u64) as u32;
    let mut v8579: u32 = (v8578 as u64).wrapping_add(v8577 as u64)
        as u32;
    let mut v8580: u32 = (v8579 as u64).wrapping_add(v8575 as u64)
        as u32;
    let mut v8581: u32 = (v8580 as u64
        ^ 4277129118 as u64 as u64) as u32;
    let mut v8582: u32 = ((v8580 as u64) << 1 as u64)
        as u32;
    let mut v8583: u32 = (v8582 as u64
        & 4259290940 as u64 as u64) as u32;
    let mut v8584: u32 = (v8583 as u64).wrapping_add(v8581 as u64)
        as u32;
    let mut v8585: u64 = profile_read((*s).ctx, (*s).v7899, 8 as u64);
    let mut v8586: u32 = v8585 as u32;
    let mut v8587: u32 = (v8586 as u64
        ^ 3296479209 as u64 as u64) as u32;
    let mut v8588: u32 = (v8587 as u64)
        .wrapping_mul(2265364813 as u64 as u64) as u32;
    let mut v8589: u32 = (v8587 as u64)
        .wrapping_mul(235762330 as u64 as u64) as u32;
    let mut v8590: u32 = (v8589 as u64
        & 1633305744 as u64 as u64) as u32;
    let mut v8591: u64 = profile_read((*s).ctx, (*s).v671, 8 as u64);
    let mut v8592: u32 = v8591 as u32;
    let mut v8593: u32 = (v8592 as u64
        ^ 479356089 as u64 as u64) as u32;
    let mut v8594: u32 = (v8593 as u64)
        .wrapping_mul(2265364813 as u64 as u64) as u32;
    let mut v8595: u32 = (v8593 as u64)
        .wrapping_mul(235762330 as u64 as u64) as u32;
    let mut v8596: u32 = (v8595 as u64
        & 1552462446 as u64 as u64) as u32;
    let mut v8597: u32 = (v8594 as u64)
        .wrapping_add(776231223 as u64 as u64) as u32;
    let mut v8598: u32 = (v8597 as u64).wrapping_sub(v8596 as u64)
        as u32;
    let mut v8599: u64 = profile_read((*s).ctx, (*s).v1071, 4 as u64);
    let mut v8600: u32 = v8599 as u32;
    let mut v8601: u32 = (v8588 as u64)
        .wrapping_add(816652872 as u64 as u64) as u32;
    let mut v8602: u32 = (v8601 as u64).wrapping_sub(v8590 as u64)
        as u32;
    let mut v8603: u32 = (v8602 as u64 ^ v8600 as u64) as u32;
    let mut v8604: u32 = (v8603 as u64 ^ v8598 as u64) as u32;
    let mut v8605: u64 = v8604 as u64;
    (*s).v8606 = (*s)
        .v7
        .wrapping_add(18446744073709549816 as u64 as u64);
    profile_write((*s).ctx, (*s).v8606, 4 as u64, v8605);
    let mut v8608: u64 = profile_read((*s).ctx, (*s).v1066, 4 as u64);
    let mut v8609: u32 = v8608 as u32;
    let mut v8610: u32 = (v8609 as u64)
        .wrapping_mul(551469379 as u64 as u64) as u32;
    let mut v8611: u32 = (v8584 as u64).wrapping_add(v8610 as u64)
        as u32;
    let mut v8612: u64 = v8611 as u64;
    (*s).v8613 = profile_read((*s).ctx, (*s).v498, 8 as u64);
    let mut v8614: u64 = (*s).v8613 << 32 as u64;
    let mut v8615: u64 = (v8614 as i64 >> 30 as u64)
        as u64;
    let mut v8616: u64 = v8615.wrapping_add((*s).v61);
    let mut v8617: u64 = profile_read((*s).ctx, v8616, 4 as u64);
    let mut v8618: u32 = (v8592 as u64
        ^ 768395060 as u64 as u64) as u32;
    let mut v8619: u64 = v8618 as u64;
    profile_write((*s).ctx, (*s).v674, 4 as u64, v8619);
    let mut v8621: u64 = profile_read((*s).ctx, (*s).v4115, 8 as u64);
    let mut v8622: u32 = v8621 as u32;
    let mut v8623: u32 = (v8622 as u64
        ^ 32969934 as u64 as u64) as u32;
    let mut v8624: u64 = v8623 as u64;
    profile_write((*s).ctx, (*s).v4115, 8 as u64, v8624);
    let mut v8626: u32 = ((v8623 as u64) << 1 as u64)
        as u32;
    let mut v8627: u32 = (v8626 as u64
        & 176227014 as u64 as u64) as u32;
    let mut v8628: u64 = v8627 as u64;
    profile_write((*s).ctx, (*s).v3973, 4 as u64, v8628);
    let mut v8630: u64 = profile_read((*s).ctx, (*s).v949, 8 as u64);
    let mut v8631: u32 = v8630 as u32;
    let mut v8632: u32 = (v8631 as u64
        ^ 3187065056 as u64 as u64) as u32;
    let mut v8633: u32 = ((v8632 as u64) << 1 as u64)
        as u32;
    let mut v8634: u64 = v8633 as u64;
    profile_write((*s).ctx, (*s).v4774, 4 as u64, v8634);
    let mut v8636: u32 = (v8632 as u64)
        .wrapping_add(1606356691 as u64 as u64) as u32;
    let mut v8637: u64 = v8636 as u64;
    profile_write((*s).ctx, (*s).v949, 8 as u64, v8637);
    let mut v8639: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v8640: u32 = v8639 as u32;
    let mut v8641: u32 = (v8640 as u64)
        .wrapping_mul(4294967264 as u64 as u64) as u32;
    let mut v8642: u64 = v8641 as u64;
    profile_write((*s).ctx, (*s).v4806, 4 as u64, v8642);
    let mut v8644: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v8458 as u64
    } else {
        (v8458 as u64)
            << (13 as u64 & 31 as u64)
            | v8458 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v8645: u64 = v8644 as u64;
    let mut v8646: u64 = profile_read((*s).ctx, (*s).v1287, 8 as u64);
    let mut v8647: u32 = v8646 as u32;
    let mut v8648: u32 = ((v8647 as u64) << 1 as u64)
        as u32;
    let mut v8649: u32 = (v8648 as u64)
        .wrapping_add(54036740 as u64 as u64) as u32;
    let mut v8650: u64 = v8649 as u64;
    profile_write((*s).ctx, (*s).v4768, 4 as u64, v8650);
    let mut v8652: u64 = profile_read((*s).ctx, (*s).v3990, 8 as u64);
    let mut v8653: u32 = v8652 as u32;
    let mut v8654: u32 = ((v8653 as u64) << 1 as u64)
        as u32;
    let mut v8655: u32 = (v8654 as u64)
        .wrapping_add(1158284418 as u64 as u64) as u32;
    let mut v8656: u64 = v8655 as u64;
    profile_write((*s).ctx, (*s).v671, 4 as u64, v8656);
    let mut v8658: u32 = v8494 as u32;
    let mut v8659: u32 = (v8658 as u64)
        .wrapping_mul(3130124831 as u64 as u64) as u32;
    let mut v8660: u32 = (v8658 as u64)
        .wrapping_mul(1965282366 as u64 as u64) as u32;
    let mut v8661: u32 = (v8660 as u64)
        .wrapping_add(2002899272 as u64 as u64) as u32;
    let mut v8662: u64 = v8661 as u64;
    profile_write((*s).ctx, (*s).v2463, 4 as u64, v8662);
    let mut v8664: u32 = (v8659 as u64)
        .wrapping_add(1585483994 as u64 as u64) as u32;
    let mut v8665: u64 = v8664 as u64;
    profile_write((*s).ctx, (*s).v5257, 4 as u64, v8665);
    let mut v8667: u64 = profile_read((*s).ctx, (*s).v3264, 8 as u64);
    let mut v8668: u32 = v8667 as u32;
    let mut v8669: u32 = ((v8668 as u64) << 1 as u64)
        as u32;
    let mut v8670: u32 = (v8669 as u64
        ^ 3615593520 as u64 as u64) as u32;
    let mut v8671: u64 = v8670 as u64;
    let mut v8672: u32 = (v8640 as u64)
        .wrapping_add(772484448 as u64 as u64) as u32;
    let mut v8673: u64 = v8672 as u64;
    profile_write((*s).ctx, (*s).v1768, 4 as u64, v8673);
    let mut v8675: u32 = (v8462 as u64 ^ v8672 as u64) as u32;
    let mut v8676: u64 = v8675 as u64;
    profile_write((*s).ctx, (*s).v2555, 4 as u64, v8676);
    let mut v8678: u64 = profile_read((*s).ctx, (*s).v319, 8 as u64);
    let mut v8679: u32 = v8678 as u32;
    let mut v8680: u32 = ((v8679 as u64) << 1 as u64)
        as u32;
    let mut v8681: u32 = (v8680 as u64)
        .wrapping_add(20977682 as u64 as u64) as u32;
    let mut v8682: u64 = v8681 as u64;
    profile_write((*s).ctx, (*s).v677, 4 as u64, v8682);
    let mut v8684: u32 = (v8562 as u64)
        .wrapping_add(920166531 as u64 as u64) as u32;
    let mut v8685: u64 = v8684 as u64;
    profile_write((*s).ctx, (*s).v3990, 4 as u64, v8685);
    let mut v8687: u64 = profile_read((*s).ctx, (*s).v955, 4 as u64);
    let mut v8688: u32 = v8687 as u32;
    let mut v8689: u32 = (v8688 as u64)
        .wrapping_mul(1965282366 as u64 as u64) as u32;
    let mut v8690: u32 = (v8689 as u64)
        .wrapping_add(2002899272 as u64 as u64) as u32;
    let mut v8691: u64 = v8690 as u64;
    profile_write((*s).ctx, (*s).v4793, 4 as u64, v8691);
    (*s).v8693 = profile_read((*s).ctx, (*s).v931, 8 as u64);
    (*s).v8694 = profile_read((*s).ctx, (*s).v710, 4 as u64);
    let mut v8695: u64 = profile_read((*s).ctx, (*s).v23, 8 as u64);
    let mut v8696: u32 = v8695 as u32;
    let mut v8697: u32 = (v8696 as u64
        ^ 1550976496 as u64 as u64) as u32;
    let mut v8698: u64 = v8697 as u64;
    profile_write((*s).ctx, (*s).v28, 4 as u64, v8698);
    profile_write((*s).ctx, (*s).v1287, 8 as u64, 9221102507113840636 as u64);
    let mut v8701: u64 = profile_read((*s).ctx, (*s).v3550, 4 as u64);
    let mut v8702: u32 = v8701 as u32;
    let mut v8703: u32 = (v8702 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v8704: u64 = v8703 as u64;
    profile_write((*s).ctx, (*s).v4747, 4 as u64, v8704);
    let mut v8706: u64 = profile_read((*s).ctx, (*s).v685, 8 as u64);
    let mut v8707: u32 = v8706 as u32;
    let mut v8708: u32 = ((v8707 as u64) << 1 as u64)
        as u32;
    let mut v8709: u64 = v8708 as u64;
    profile_write((*s).ctx, (*s).v4018, 4 as u64, v8709);
    profile_write((*s).ctx, (*s).v4818, 4 as u64, v8645);
    let mut v8712: u32 = (v8644 as u64)
        .wrapping_mul(905387356 as u64 as u64) as u32;
    let mut v8713: u64 = v8712 as u64;
    profile_write((*s).ctx, (*s).v3984, 4 as u64, v8713);
    let mut v8715: u64 = profile_read((*s).ctx, (*s).v3403, 8 as u64);
    let mut v8716: u32 = v8715 as u32;
    let mut v8717: u32 = ((v8716 as u64) << 1 as u64)
        as u32;
    let mut v8718: u32 = (v8717 as u64)
        .wrapping_add(1417211350 as u64 as u64) as u32;
    let mut v8719: u64 = v8718 as u64;
    profile_write((*s).ctx, (*s).v3279, 4 as u64, v8719);
    let mut v8721: u64 = profile_read((*s).ctx, (*s).v1384, 8 as u64);
    let mut v8722: u32 = v8721 as u32;
    let mut v8723: u32 = ((v8722 as u64) << 1 as u64)
        as u32;
    let mut v8724: u64 = v8723 as u64;
    profile_write((*s).ctx, (*s).v1066, 4 as u64, v8724);
    let mut v8726: u64 = profile_read((*s).ctx, (*s).v3566, 8 as u64);
    let mut v8727: u32 = v8726 as u32;
    let mut v8728: u32 = ((v8727 as u64) << 1 as u64)
        as u32;
    let mut v8729: u32 = (v8728 as u64)
        .wrapping_add(3242517210 as u64 as u64) as u32;
    let mut v8730: u64 = v8729 as u64;
    profile_write((*s).ctx, (*s).v2468, 4 as u64, v8730);
    let mut v8732: u64 = profile_read((*s).ctx, (*s).v1189, 8 as u64);
    let mut v8733: u32 = v8732 as u32;
    let mut v8734: u32 = ((v8733 as u64) << 1 as u64)
        as u32;
    let mut v8735: u32 = (v8734 as u64)
        .wrapping_add(1880556352 as u64 as u64) as u32;
    let mut v8736: u64 = v8735 as u64;
    profile_write((*s).ctx, (*s).v1832, 4 as u64, v8736);
    profile_write((*s).ctx, (*s).v307, 8 as u64, v8671);
    let mut v8739: u32 = ((v8670 as u64) << 1 as u64)
        as u32;
    let mut v8740: u64 = v8739 as u64;
    profile_write((*s).ctx, (*s).v814, 4 as u64, v8740);
    let mut v8742: u64 = profile_read((*s).ctx, (*s).v883, 8 as u64);
    let mut v8743: u32 = v8742 as u32;
    let mut v8744: u32 = ((v8743 as u64) << 1 as u64)
        as u32;
    let mut v8745: u32 = (v8744 as u64)
        .wrapping_add(3309617868 as u64 as u64) as u32;
    let mut v8746: u64 = v8745 as u64;
    profile_write((*s).ctx, (*s).v1113, 4 as u64, v8746);
    profile_write((*s).ctx, (*s).v2625, 8 as u64, v8447);
    let mut v8749: u32 = ((v8446 as u64) << 1 as u64)
        as u32;
    let mut v8750: u32 = (v8749 as u64)
        .wrapping_add(3464850964 as u64 as u64) as u32;
    let mut v8751: u64 = v8750 as u64;
    profile_write((*s).ctx, (*s).v1071, 4 as u64, v8751);
    profile_write((*s).ctx, (*s).v745, 8 as u64, v8612);
    let mut v8754: u32 = ((v8611 as u64) << 1 as u64)
        as u32;
    let mut v8755: u32 = (v8754 as u64)
        .wrapping_add(1424034902 as u64 as u64) as u32;
    let mut v8756: u64 = v8755 as u64;
    profile_write((*s).ctx, (*s).v1499, 4 as u64, v8756);
    let mut v8758: u64 = profile_read((*s).ctx, (*s).v34, 8 as u64);
    profile_write((*s).ctx, (*s).v319, 8 as u64, v8758);
    let mut v8760: u64 = v8617 & 4294967295 as u64 as u64;
    let mut v8761: u8 = ((v8760 == 6337 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v8761 != 0 {
        return 12 as u32
    } else {
        (*s).v68 = 168574 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_12(mut s: *mut forward_state) -> u32 {
    (*s).v8763 = (*s).v8694 as u32;
    let mut v8764: u32 = (*s).v8693 as u32;
    let mut v8765: u32 = (*s).v8613 as u32;
    let mut v8766: u32 = (v8765 as u64)
        .wrapping_add(4294967289 as u64 as u64) as u32;
    let mut v8767: u64 = v8766 as u64;
    profile_write((*s).ctx, (*s).v780, 8 as u64, v8767);
    let mut v8769: u64 = profile_read((*s).ctx, (*s).v319, 8 as u64);
    let mut v8770: u64 = profile_read((*s).ctx, v8769, 8 as u64);
    let mut v8771: u64 = v8770
        ^ 12080808863958804391 as u64 as u64;
    let mut v8772: u64 = v8771
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v8773: u64 = v8771
        .wrapping_mul(9790516842526322222 as u64 as u64);
    let mut v8774: u64 = v8773
        & 12606939811791625756 as u64 as u64;
    let mut v8775: u64 = v8772.wrapping_sub(v8774);
    let mut v8776: u64 = v8775
        .wrapping_add(6303469905895812878 as u64 as u64);
    let mut v8777: u64 = v8776
        ^ 4416506840439607851 as u64 as u64;
    let mut v8778: u64 = v8776 << 1 as u64;
    let mut v8779: u64 = v8778
        & 15526314161304760300 as u64 as u64;
    let mut v8780: u64 = v8779
        ^ 9613078896757394344 as u64 as u64;
    let mut v8781: u64 = v8780.wrapping_add(v8777);
    let mut v8782: u64 = v8781
        .wrapping_add(10683586993057171466 as u64 as u64);
    let mut v8783: u64 = v8782 >> 32 as u64;
    let mut v8784: u64 = v8783
        ^ 9367795368435449920 as u64 as u64;
    let mut v8785: u64 = v8783 << 1 as u64;
    let mut v8786: u64 = v8785 & 6437601150 as u64 as u64;
    let mut v8787: u64 = v8784.wrapping_add(v8781);
    let mut v8788: u64 = v8787.wrapping_sub(v8786);
    let mut v8789: u64 = v8788
        .wrapping_add(1315791624621721546 as u64 as u64);
    let mut v8790: u64 = v8789 >> 16 as u64;
    let mut v8791: u64 = v8789 >> 15 as u64;
    let mut v8792: u64 = v8790
        ^ 11674137550563836160 as u64 as u64;
    let mut v8793: u64 = v8791
        & 74217021242878 as u64 as u64;
    let mut v8794: u64 = v8792.wrapping_add(v8788);
    let mut v8795: u64 = v8794.wrapping_sub(v8793);
    let mut v8796: u64 = v8795
        .wrapping_add(8088398147767437002 as u64 as u64);
    let mut v8797: u64 = v8796 >> 8 as u64;
    let mut v8798: u64 = v8796 >> 7 as u64;
    let mut v8799: u64 = v8797
        ^ 2316187283383329552 as u64 as u64;
    let mut v8800: u64 = v8799.wrapping_add(v8795);
    let mut v8801: u64 = v8798
        & 123426639736584670 as u64 as u64;
    let mut v8802: u64 = v8800.wrapping_sub(v8801);
    let mut v8803: u64 = v8802
        .wrapping_add(10231747547544756306 as u64 as u64);
    let mut v8804: u32 = v8803 as u32;
    let mut v8805: u32 = ((v8804 as u64) << 1 as u64)
        as u32;
    let mut v8806: u32 = (v8805 as u64)
        .wrapping_add(42142904 as u64 as u64) as u32;
    let mut v8807: u32 = (v8806 as u64
        & 159630636 as u64 as u64) as u32;
    let mut v8808: u32 = ((v8804 as u64) << 2 as u64)
        as u32;
    (*s).v8809 = (v8804 as u64).wrapping_sub(v8807 as u64) as u32;
    let mut v8810: u32 = ((*s).v8809 as u64)
        .wrapping_add(503539954 as u64 as u64) as u32;
    let mut v8811: u32 = ((v8804 as u64) << 3 as u64)
        as u32;
    let mut v8812: u32 = (v8811 as u64)
        .wrapping_add(1259739968 as u64 as u64) as u32;
    let mut v8813: u32 = (v8812 as u64
        & 2114142496 as u64 as u64) as u32;
    let mut v8814: u32 = (v8810 as u64 ^ v8764 as u64) as u32;
    let mut v8815: u32 = (v8814 as u64
        ^ 2378214979 as u64 as u64) as u32;
    let mut v8816: u64 = v8815 as u64;
    profile_write((*s).ctx, (*s).v498, 4 as u64, v8816);
    let mut v8818: u32 = (v8808 as u64)
        .wrapping_add(1686941234 as u64 as u64) as u32;
    let mut v8819: u32 = (v8818 as u64).wrapping_sub(v8813 as u64)
        as u32;
    let mut v8820: u32 = (v8819 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v8821: u32 = (v8820 as u64
        ^ 2357276224 as u64 as u64) as u32;
    let mut v8822: u32 = ((v8821 as u64) << 1 as u64)
        as u32;
    let mut v8823: u32 = (v8822 as u64
        & 243291424 as u64 as u64) as u32;
    let mut v8824: u32 = v8802 as u32;
    let mut v8825: u32 = (v8824 as u64)
        .wrapping_add(3695436730 as u64 as u64) as u32;
    let mut v8826: u64 = v8803 << 1 as u64;
    let mut v8827: u64 = v8826
        .wrapping_add(12982728740659303072 as u64 as u64);
    let mut v8828: u64 = v8827
        & 13729781793848801548 as u64 as u64;
    let mut v8829: u32 = (v8821 as u64)
        .wrapping_add(3345246897 as u64 as u64) as u32;
    let mut v8830: u32 = (v8829 as u64).wrapping_sub(v8823 as u64)
        as u32;
    let mut v8831: u64 = v8803.wrapping_sub(v8828);
    let mut v8832: u64 = v8831
        .wrapping_add(13356255267254052310 as u64 as u64);
    let mut v8833: u32 = (v8830 as u64
        ^ 3336841840 as u64 as u64) as u32;
    let mut v8834: u32 = ((v8833 as u64) << 1 as u64)
        as u32;
    let mut v8835: u32 = (v8834 as u64
        & 419870080 as u64 as u64) as u32;
    let mut v8836: u32 = (v8833 as u64)
        .wrapping_add(212032194 as u64 as u64) as u32;
    let mut v8837: u32 = (v8836 as u64).wrapping_sub(v8835 as u64)
        as u32;
    let mut v8838: u32 = v8832 as u32;
    let mut v8839: u32 = ((v8838 as u64) << 2 as u64)
        as u32;
    let mut v8840: u32 = (v8839 as u64
        ^ 2482467352 as u64 as u64) as u32;
    let mut v8841: u32 = ((v8840 as u64) << 1 as u64)
        as u32;
    let mut v8842: u32 = (v8841 as u64
        & 3448666816 as u64 as u64) as u32;
    let mut v8843: u32 = (v8840 as u64)
        .wrapping_add(3871817056 as u64 as u64) as u32;
    let mut v8844: u32 = (v8843 as u64).wrapping_sub(v8842 as u64)
        as u32;
    let mut v8845: u32 = (v8844 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v8846: u32 = (v8825 as u64 ^ v8837 as u64) as u32;
    let mut v8847: u32 = (v8846 as u64
        ^ 782439635 as u64 as u64) as u32;
    let mut v8848: u32 = (v8845 as u64
        ^ 2189493376 as u64 as u64) as u32;
    let mut v8849: u32 = ((v8848 as u64) << 1 as u64)
        as u32;
    let mut v8850: u32 = (v8849 as u64
        & 1602231552 as u64 as u64) as u32;
    let mut v8851: u64 = profile_read((*s).ctx, (*s).v28, 4 as u64);
    let mut v8852: u64 = v8832 ^ v8851;
    let mut v8853: u64 = v8852 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 4 as u64, v8853);
    let mut v8855: u64 = v8832 ^ v8776;
    let mut v8856: u64 = v8855
        ^ 13242102921904573558 as u64 as u64;
    let mut v8857: u64 = v8855 << 1 as u64;
    let mut v8858: u64 = v8857
        ^ 1188144611586631440 as u64 as u64;
    let mut v8859: u64 = profile_read((*s).ctx, (*s).v1287, 8 as u64);
    let mut v8860: u64 = v8858 & v8859;
    let mut v8861: u64 = v8860.wrapping_add(v8856);
    let mut v8862: u32 = ((v8847 as u64) << 1 as u64)
        as u32;
    let mut v8863: u64 = v8861
        .wrapping_add(4612820783297855490 as u64 as u64);
    let mut v8864: u64 = v8863 >> 32 as u64;
    let mut v8865: u64 = v8864 << 1 as u64;
    let mut v8866: u32 = (v8848 as u64)
        .wrapping_add(4292087468 as u64 as u64) as u32;
    let mut v8867: u32 = (v8866 as u64).wrapping_sub(v8850 as u64)
        as u32;
    let mut v8868: u64 = v8865 & 5831856100 as u64 as u64;
    let mut v8869: u32 = (v8862 as u64
        & 2638410552 as u64 as u64) as u32;
    let mut v8870: u64 = v8864
        ^ 148672549187909645 as u64 as u64;
    let mut v8871: u32 = (v8867 as u64
        ^ 4021429836 as u64 as u64) as u32;
    let mut v8872: u64 = v8870.wrapping_add(v8861);
    let mut v8873: u64 = v8872.wrapping_sub(v8868);
    let mut v8874: u64 = v8873
        .wrapping_add(4464148234109945845 as u64 as u64);
    let mut v8875: u64 = v8874 >> 16 as u64;
    let mut v8876: u64 = v8874 >> 15 as u64;
    let mut v8877: u64 = v8875
        ^ 1116946037324775440 as u64 as u64;
    let mut v8878: u64 = v8877.wrapping_add(v8873);
    let mut v8879: u64 = v8876
        & 456290479636446 as u64 as u64;
    let mut v8880: u64 = v8878.wrapping_sub(v8879);
    let mut v8881: u64 = v8880
        .wrapping_add(3347202196785170405 as u64 as u64);
    let mut v8882: u64 = v8881 >> 8 as u64;
    let mut v8883: u64 = v8881 >> 7 as u64;
    let mut v8884: u64 = v8882
        ^ 12396164761462093064 as u64 as u64;
    let mut v8885: u64 = v8884.wrapping_add(v8880);
    let mut v8886: u64 = v8883
        & 139598014198879726 as u64 as u64;
    let mut v8887: u64 = v8885.wrapping_sub(v8886);
    let mut v8888: u64 = v8887 << 1 as u64;
    let mut v8889: u64 = v8888
        .wrapping_add(348818944355706298 as u64 as u64);
    let mut v8890: u64 = v8889
        & 2419565915391797910 as u64 as u64;
    let mut v8891: u64 = v8887
        .wrapping_add(10607564466728527912 as u64 as u64);
    let mut v8892: u32 = ((v8871 as u64) << 1 as u64)
        as u32;
    let mut v8893: u64 = v8891.wrapping_sub(v8890);
    (*s).v8894 = v8893 as u32;
    let mut v8895: u32 = (((*s).v8894 as u64) << 2 as u64)
        as u32;
    let mut v8896: u32 = (v8895 as u64
        ^ 3810809132 as u64 as u64) as u32;
    let mut v8897: u32 = (v8847 as u64)
        .wrapping_add(1319205276 as u64 as u64) as u32;
    (*s).v8898 = (v8897 as u64).wrapping_sub(v8869 as u64) as u32;
    let mut v8899: u32 = ((v8896 as u64) << 1 as u64)
        as u32;
    let mut v8900: u32 = (v8899 as u64
        & 2925356200 as u64 as u64) as u32;
    let mut v8901: u32 = (v8896 as u64)
        .wrapping_add(3610161749 as u64 as u64) as u32;
    let mut v8902: u32 = (v8901 as u64).wrapping_sub(v8900 as u64)
        as u32;
    let mut v8903: u32 = (v8902 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v8904: u32 = (v8892 as u64
        & 3519370496 as u64 as u64) as u32;
    let mut v8905: u32 = (v8903 as u64
        ^ 41954832 as u64 as u64) as u32;
    let mut v8906: u32 = ((v8905 as u64) << 1 as u64)
        as u32;
    let mut v8907: u32 = (v8906 as u64
        & 1484918016 as u64 as u64) as u32;
    let mut v8908: u32 = (v8905 as u64)
        .wrapping_add(2893141899 as u64 as u64) as u32;
    let mut v8909: u32 = (v8908 as u64).wrapping_sub(v8907 as u64)
        as u32;
    (*s).v8910 = profile_read((*s).ctx, (*s).v498, 4 as u64);
    let mut v8911: u32 = (v8909 as u64
        ^ 3103120331 as u64 as u64) as u32;
    let mut v8912: u32 = ((v8911 as u64) << 1 as u64)
        as u32;
    let mut v8913: u32 = (v8912 as u64
        & 990768640 as u64 as u64) as u32;
    let mut v8914: u32 = (v8911 as u64)
        .wrapping_add(497481472 as u64 as u64) as u32;
    (*s).v8915 = (v8914 as u64).wrapping_sub(v8913 as u64) as u32;
    (*s).v8916 = v8893 ^ 1209782957695898955 as u64 as u64;
    let mut v8917: u64 = (*s).v8916 << 1 as u64;
    let mut v8918: u64 = v8917
        .wrapping_add(1149215024057355216 as u64 as u64);
    let mut v8919: u64 = v8918
        & 1725296634275693698 as u64 as u64;
    let mut v8920: u64 = (*s).v8916.wrapping_sub(v8919);
    let mut v8921: u64 = v8920
        .wrapping_add(11813549370628147241 as u64 as u64);
    let mut v8922: u32 = v8921 as u32;
    let mut v8923: u32 = ((v8922 as u64) << 2 as u64)
        as u32;
    let mut v8924: u32 = (v8923 as u64
        ^ 3025930500 as u64 as u64) as u32;
    let mut v8925: u32 = ((v8924 as u64) << 1 as u64)
        as u32;
    let mut v8926: u32 = (v8925 as u64
        & 360474936 as u64 as u64) as u32;
    let mut v8927: u32 = (v8924 as u64)
        .wrapping_add(2327721118 as u64 as u64) as u32;
    let mut v8928: u32 = (v8927 as u64).wrapping_sub(v8926 as u64)
        as u32;
    let mut v8929: u32 = (v8928 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v8930: u32 = (v8929 as u64
        ^ 2269318144 as u64 as u64) as u32;
    let mut v8931: u32 = ((v8930 as u64) << 1 as u64)
        as u32;
    let mut v8932: u32 = (v8931 as u64
        & 142757280 as u64 as u64) as u32;
    let mut v8933: u32 = (v8930 as u64)
        .wrapping_add(2219157245 as u64 as u64) as u32;
    let mut v8934: u32 = (v8933 as u64).wrapping_sub(v8932 as u64)
        as u32;
    let mut v8935: u32 = (v8934 as u64
        ^ 2362306430 as u64 as u64) as u32;
    let mut v8936: u32 = ((v8935 as u64) << 1 as u64)
        as u32;
    let mut v8937: u32 = (v8936 as u64
        & 2234921796 as u64 as u64) as u32;
    let mut v8938: u32 = (v8935 as u64)
        .wrapping_add(1117460902 as u64 as u64) as u32;
    let mut v8939: u32 = (v8938 as u64).wrapping_sub(v8937 as u64)
        as u32;
    let mut v8940: u64 = v8921 ^ v8776;
    let mut v8941: u64 = v8940
        ^ 17968295533390868658 as u64 as u64;
    let mut v8942: u64 = v8940 << 1 as u64;
    let mut v8943: u64 = v8942
        & 5457747021706279930 as u64 as u64;
    let mut v8944: u64 = v8943
        ^ 650071763815733914 as u64 as u64;
    let mut v8945: u64 = v8944.wrapping_add(v8941);
    let mut v8946: u64 = v8945
        .wrapping_add(6494498526001635843 as u64 as u64);
    let mut v8947: u64 = v8946 >> 32 as u64;
    let mut v8948: u64 = v8947 << 1 as u64;
    let mut v8949: u64 = v8948 & 8466954696 as u64 as u64;
    let mut v8950: u64 = v8947
        ^ 9805766853474796315 as u64 as u64;
    let mut v8951: u64 = v8950.wrapping_add(v8945);
    let mut v8952: u64 = v8951.wrapping_sub(v8949);
    let mut v8953: u64 = v8952
        .wrapping_add(15135475746236391144 as u64 as u64);
    let mut v8954: u64 = v8953 >> 16 as u64;
    let mut v8955: u64 = v8953 >> 15 as u64;
    let mut v8956: u64 = v8954
        ^ 13929761763923861648 as u64 as u64;
    let mut v8957: u64 = v8956.wrapping_add(v8952);
    let mut v8958: u64 = v8955
        & 306717019586270 as u64 as u64;
    let mut v8959: u64 = v8957.wrapping_sub(v8958);
    let mut v8960: u64 = v8959
        .wrapping_add(1205713982312529496 as u64 as u64);
    let mut v8961: u64 = v8960 >> 8 as u64;
    let mut v8962: u64 = v8960 >> 7 as u64;
    let mut v8963: u64 = v8961
        ^ 14416312682982473862 as u64 as u64;
    let mut v8964: u64 = v8963.wrapping_add(v8959);
    let mut v8965: u64 = v8962
        & 134527437282082546 as u64 as u64;
    let mut v8966: u64 = v8964.wrapping_sub(v8965);
    let mut v8967: u64 = v8966
        .wrapping_add(9584357246866257396 as u64 as u64);
    (*s).v8968 = v8967 as u32;
    let mut v8969: u32 = (((*s).v8968 as u64) << 3 as u64)
        as u32;
    let mut v8970: u32 = (v8969 as u64)
        .wrapping_add(23740144 as u64 as u64) as u32;
    let mut v8971: u32 = (v8970 as u64
        & 24719512 as u64 as u64) as u32;
    let mut v8972: u32 = (((*s).v8968 as u64) << 2 as u64)
        as u32;
    let mut v8973: u32 = (v8972 as u64)
        .wrapping_add(2993797062 as u64 as u64) as u32;
    let mut v8974: u32 = (v8973 as u64).wrapping_sub(v8971 as u64)
        as u32;
    let mut v8975: u32 = (v8974 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v8976: u32 = (v8975 as u64
        ^ 767633040 as u64 as u64) as u32;
    let mut v8977: u32 = ((v8976 as u64) << 1 as u64)
        as u32;
    let mut v8978: u32 = (v8977 as u64
        & 1225151648 as u64 as u64) as u32;
    let mut v8979: u32 = (v8976 as u64)
        .wrapping_add(3029052283 as u64 as u64) as u32;
    let mut v8980: u32 = (v8979 as u64).wrapping_sub(v8978 as u64)
        as u32;
    let mut v8981: u32 = (v8980 as u64
        ^ 2580531053 as u64 as u64) as u32;
    let mut v8982: u32 = ((v8981 as u64) << 1 as u64)
        as u32;
    let mut v8983: u32 = (v8982 as u64
        & 3055360332 as u64 as u64) as u32;
    let mut v8984: u32 = (v8981 as u64)
        .wrapping_add(3677260975 as u64 as u64) as u32;
    let mut v8985: u32 = (v8984 as u64).wrapping_sub(v8983 as u64)
        as u32;
    let mut v8986: u32 = v8966 as u32;
    let mut v8987: u32 = (v8986 as u64)
        .wrapping_add(2018819538 as u64 as u64) as u32;
    let mut v8988: u64 = v8967 << 1 as u64;
    let mut v8989: u64 = v8988
        .wrapping_add(13205378359327300492 as u64 as u64);
    let mut v8990: u64 = v8989
        & 12536675563935926762 as u64 as u64;
    let mut v8991: u32 = (v8987 as u64 ^ v8985 as u64) as u32;
    let mut v8992: u32 = (v8991 as u64
        ^ 3677081193 as u64 as u64) as u32;
    let mut v8993: u64 = v8967.wrapping_sub(v8990);
    let mut v8994: u32 = ((v8992 as u64) << 1 as u64)
        as u32;
    (*s).v8995 = v8993
        .wrapping_add(12871026961631613627 as u64 as u64);
    let mut v8996: u32 = (v8994 as u64
        & 7683158 as u64 as u64) as u32;
    let mut v8997: u32 = (v8992 as u64)
        .wrapping_add(3841579 as u64 as u64) as u32;
    (*s).v8998 = (v8997 as u64).wrapping_sub(v8996 as u64) as u32;
    let mut v8999: u32 = (*s).v8995 as u32;
    let mut v9000: u32 = ((v8999 as u64) << 2 as u64)
        as u32;
    let mut v9001: u32 = (v9000 as u64
        ^ 2842760148 as u64 as u64) as u32;
    let mut v9002: u32 = ((v9001 as u64) << 1 as u64)
        as u32;
    let mut v9003: u32 = (v9002 as u64
        & 2314111208 as u64 as u64) as u32;
    let mut v9004: u32 = (v9001 as u64)
        .wrapping_add(3304539254 as u64 as u64) as u32;
    let mut v9005: u32 = (v9004 as u64).wrapping_sub(v9003 as u64)
        as u32;
    let mut v9006: u32 = (v9005 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9007: u64 = profile_read((*s).ctx, (*s).v28, 4 as u64);
    let mut v9008: u32 = v9007 as u32;
    let mut v9009: u32 = (v9006 as u64
        ^ 2789224064 as u64 as u64) as u32;
    let mut v9010: u32 = ((v9009 as u64) << 1 as u64)
        as u32;
    let mut v9011: u32 = (v9010 as u64
        & 134235520 as u64 as u64) as u32;
    let mut v9012: u32 = (v9009 as u64)
        .wrapping_add(68957131 as u64 as u64) as u32;
    let mut v9013: u32 = (v9012 as u64).wrapping_sub(v9011 as u64)
        as u32;
    let mut v9014: u32 = (v9013 as u64
        ^ 71276871 as u64 as u64) as u32;
    let mut v9015: u32 = ((v9014 as u64) << 1 as u64)
        as u32;
    let mut v9016: u32 = (v9015 as u64
        & 4110823960 as u64 as u64) as u32;
    let mut v9017: u32 = (v9014 as u64)
        .wrapping_add(2056984876 as u64 as u64) as u32;
    let mut v9018: u32 = (v9017 as u64).wrapping_sub(v9016 as u64)
        as u32;
    let mut v9019: u32 = (v8871 as u64)
        .wrapping_add(3907693186 as u64 as u64) as u32;
    let mut v9020: u32 = (v9019 as u64).wrapping_sub(v8904 as u64)
        as u32;
    (*s).v9021 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    let mut v9022: u64 = (*s).v9021 << 32 as u64;
    let mut v9023: u64 = (v9022 as i64 >> 30 as u64)
        as u64;
    let mut v9024: u64 = v9023.wrapping_add((*s).v61);
    let mut v9025: u64 = profile_read((*s).ctx, v9024, 4 as u64);
    let mut v9026: u32 = (v9020 as u64 ^ v9008 as u64) as u32;
    let mut v9027: u32 = (v9026 as u64 ^ v8939 as u64) as u32;
    let mut v9028: u32 = (v9027 as u64 ^ v9018 as u64) as u32;
    let mut v9029: u32 = (v9028 as u64 ^ v8922 as u64) as u32;
    let mut v9030: u32 = (v9029 as u64 ^ v8999 as u64) as u32;
    let mut v9031: u32 = (v9030 as u64
        ^ 1620169045 as u64 as u64) as u32;
    let mut v9032: u64 = v9031 as u64;
    profile_write((*s).ctx, (*s).v28, 4 as u64, v9032);
    let mut v9034: u64 = v9025 & 4294967295 as u64 as u64;
    let mut v9035: u8 = ((v9034 == 2180 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v9035 != 0 {
        return 13 as u32
    } else {
        (*s).v68 = 169015 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_13(mut s: *mut forward_state) -> u32 {
    let mut v9037: u32 = (*s).v8916 as u32;
    let mut v9038: u32 = ((v9037 as u64) << 1 as u64)
        as u32;
    let mut v9039: u32 = (v9038 as u64)
        .wrapping_add(532514280 as u64 as u64) as u32;
    let mut v9040: u32 = (v9039 as u64
        & 319587820 as u64 as u64) as u32;
    let mut v9041: u32 = (v9037 as u64).wrapping_sub(v9040 as u64)
        as u32;
    let mut v9042: u32 = (v9041 as u64)
        .wrapping_add(2036663786 as u64 as u64) as u32;
    let mut v9043: u32 = ((v9042 as u64) << 2 as u64)
        as u32;
    let mut v9044: u32 = (v9043 as u64
        ^ 639175640 as u64 as u64) as u32;
    let mut v9045: u32 = ((v9044 as u64) << 1 as u64)
        as u32;
    let mut v9046: u32 = (v9045 as u64
        & 498504376 as u64 as u64) as u32;
    let mut v9047: u32 = (v9044 as u64)
        .wrapping_add(249252188 as u64 as u64) as u32;
    let mut v9048: u32 = (v9047 as u64).wrapping_sub(v9046 as u64)
        as u32;
    let mut v9049: u32 = (v9048 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9050: u32 = (v9049 as u64
        ^ 662841472 as u64 as u64) as u32;
    let mut v9051: u32 = ((v9050 as u64) << 1 as u64)
        as u32;
    let mut v9052: u32 = (v9051 as u64
        & 218235936 as u64 as u64) as u32;
    let mut v9053: u32 = (v9050 as u64)
        .wrapping_add(3333505818 as u64 as u64) as u32;
    let mut v9054: u32 = (v9053 as u64).wrapping_sub(v9052 as u64)
        as u32;
    let mut v9055: u32 = (v9054 as u64
        ^ 2796635096 as u64 as u64) as u32;
    let mut v9056: u32 = ((v9055 as u64) << 1 as u64)
        as u32;
    let mut v9057: u32 = (v9056 as u64
        & 556444384 as u64 as u64) as u32;
    let mut v9058: u32 = (v9055 as u64)
        .wrapping_add(2427802993 as u64 as u64) as u32;
    let mut v9059: u32 = (v9058 as u64).wrapping_sub(v9057 as u64)
        as u32;
    let mut v9060: u32 = (((*s).v8809 as u64) << 2 as u64)
        as u32;
    let mut v9061: u32 = (v9060 as u64)
        .wrapping_add(2014159816 as u64 as u64) as u32;
    let mut v9062: u32 = (v9061 as u64
        ^ 319261272 as u64 as u64) as u32;
    let mut v9063: u32 = ((v9062 as u64) << 1 as u64)
        as u32;
    let mut v9064: u32 = (v9063 as u64
        & 1292817032 as u64 as u64) as u32;
    let mut v9065: u32 = (v9062 as u64)
        .wrapping_add(2793892166 as u64 as u64) as u32;
    let mut v9066: u32 = (v9065 as u64).wrapping_sub(v9064 as u64)
        as u32;
    let mut v9067: u32 = (v9066 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9068: u32 = (v9067 as u64
        ^ 2780824656 as u64 as u64) as u32;
    let mut v9069: u32 = ((v9068 as u64) << 1 as u64)
        as u32;
    let mut v9070: u32 = (v9069 as u64
        & 1560674560 as u64 as u64) as u32;
    let mut v9071: u32 = (v9068 as u64)
        .wrapping_add(4005515690 as u64 as u64) as u32;
    let mut v9072: u32 = (v9071 as u64).wrapping_sub(v9070 as u64)
        as u32;
    let mut v9073: u32 = (v9072 as u64
        ^ 4004281771 as u64 as u64) as u32;
    let mut v9074: u32 = ((v9073 as u64) << 1 as u64)
        as u32;
    let mut v9075: u32 = (v9074 as u64
        & 283915938 as u64 as u64) as u32;
    let mut v9076: u32 = (v9073 as u64)
        .wrapping_add(2289441617 as u64 as u64) as u32;
    let mut v9077: u32 = (v9076 as u64).wrapping_sub(v9075 as u64)
        as u32;
    let mut v9078: u32 = (*s).v8910 as u32;
    let mut v9079: u32 = (((*s).v8968 as u64) << 1 as u64)
        as u32;
    let mut v9080: u32 = (v9079 as u64)
        .wrapping_add(949491108 as u64 as u64) as u32;
    let mut v9081: u32 = (v9080 as u64
        & 1872481742 as u64 as u64) as u32;
    let mut v9082: u32 = ((*s).v8968 as u64).wrapping_sub(v9081 as u64)
        as u32;
    let mut v9083: u32 = (v9082 as u64)
        .wrapping_add(3558470073 as u64 as u64) as u32;
    let mut v9084: u32 = ((v9083 as u64) << 2 as u64)
        as u32;
    let mut v9085: u32 = (v9084 as u64
        ^ 3744963484 as u64 as u64) as u32;
    let mut v9086: u32 = ((v9085 as u64) << 1 as u64)
        as u32;
    let mut v9087: u32 = (v9086 as u64
        & 2645826400 as u64 as u64) as u32;
    let mut v9088: u32 = (v9085 as u64)
        .wrapping_add(1322913200 as u64 as u64) as u32;
    let mut v9089: u32 = (v9088 as u64).wrapping_sub(v9087 as u64)
        as u32;
    let mut v9090: u32 = (v9089 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9091: u32 = (v9090 as u64
        ^ 746594384 as u64 as u64) as u32;
    let mut v9092: u32 = ((v9091 as u64) << 1 as u64)
        as u32;
    let mut v9093: u32 = (v9092 as u64
        & 117702944 as u64 as u64) as u32;
    let mut v9094: u32 = (v9091 as u64)
        .wrapping_add(59392447 as u64 as u64) as u32;
    let mut v9095: u32 = (v9094 as u64).wrapping_sub(v9093 as u64)
        as u32;
    let mut v9096: u32 = (v9095 as u64
        ^ 1100631479 as u64 as u64) as u32;
    let mut v9097: u32 = ((v9096 as u64) << 1 as u64)
        as u32;
    let mut v9098: u32 = (v9097 as u64
        & 2299281104 as u64 as u64) as u32;
    let mut v9099: u32 = (v9096 as u64)
        .wrapping_add(1151737709 as u64 as u64) as u32;
    let mut v9100: u32 = (v9099 as u64).wrapping_sub(v9098 as u64)
        as u32;
    let mut v9101: u32 = (v9077 as u64 ^ v9078 as u64) as u32;
    let mut v9102: u32 = (v9101 as u64 ^ v9059 as u64) as u32;
    let mut v9103: u32 = (v9102 as u64 ^ v9100 as u64) as u32;
    let mut v9104: u32 = (v9103 as u64 ^ v9042 as u64) as u32;
    let mut v9105: u32 = (v9104 as u64 ^ v9083 as u64) as u32;
    let mut v9106: u32 = (v9105 as u64
        ^ 3433830145 as u64 as u64) as u32;
    let mut v9107: u64 = v9106 as u64;
    let mut v9108: u32 = (*s).v9021 as u32;
    let mut v9109: u32 = (v9108 as u64)
        .wrapping_add(8 as u64 as u64) as u32;
    let mut v9110: u64 = profile_read((*s).ctx, (*s).v3550, 4 as u64);
    let mut v9111: u32 = v9110 as u32;
    let mut v9112: u32 = (v9111 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v9113: u64 = profile_read((*s).ctx, (*s).v4747, 4 as u64);
    let mut v9114: u32 = v9113 as u32;
    let mut v9115: u32 = (v9114 as u64
        & 661816430 as u64 as u64) as u32;
    let mut v9116: u32 = (v9112 as u64).wrapping_sub(v9115 as u64)
        as u32;
    let mut v9117: u64 = profile_read((*s).ctx, (*s).v4115, 8 as u64);
    let mut v9118: u32 = v9117 as u32;
    let mut v9119: u64 = profile_read((*s).ctx, (*s).v3973, 4 as u64);
    let mut v9120: u32 = v9119 as u32;
    let mut v9121: u64 = profile_read((*s).ctx, (*s).v4774, 4 as u64);
    let mut v9122: u32 = v9121 as u32;
    let mut v9123: u32 = (v9122 as u64
        & 3212713376 as u64 as u64) as u32;
    let mut v9124: u64 = profile_read((*s).ctx, (*s).v949, 8 as u64);
    let mut v9125: u32 = v9124 as u32;
    let mut v9126: u32 = (v9125 as u64).wrapping_sub(v9123 as u64)
        as u32;
    let mut v9127: u64 = v9126 as u64;
    profile_write((*s).ctx, (*s).v949, 8 as u64, v9127);
    let mut v9129: u64 = profile_read((*s).ctx, (*s).v4806, 4 as u64);
    let mut v9130: u32 = v9129 as u32;
    let mut v9131: u32 = (v9130 as u64)
        .wrapping_add(962446569 as u64 as u64) as u32;
    let mut v9132: u64 = profile_read((*s).ctx, (*s).v2555, 4 as u64);
    let mut v9133: u32 = v9132 as u32;
    let mut v9134: u32 = (v9131 as u64 ^ v9133 as u64) as u32;
    let mut v9135: u64 = v9134 as u64;
    let mut v9136: u64 = profile_read((*s).ctx, (*s).v3984, 4 as u64);
    let mut v9137: u32 = v9136 as u32;
    let mut v9138: u32 = (v9137 as u64
        & 2752579120 as u64 as u64) as u32;
    let mut v9139: u64 = profile_read((*s).ctx, (*s).v4818, 4 as u64);
    let mut v9140: u32 = v9139 as u32;
    let mut v9141: u32 = (v9140 as u64)
        .wrapping_mul(2600177326 as u64 as u64) as u32;
    let mut v9142: u64 = profile_read((*s).ctx, (*s).v4768, 4 as u64);
    let mut v9143: u32 = v9142 as u32;
    let mut v9144: u32 = (v9143 as u64
        & 128345898 as u64 as u64) as u32;
    let mut v9145: u64 = profile_read((*s).ctx, (*s).v4787, 4 as u64);
    let mut v9146: u32 = v9145 as u32;
    let mut v9147: u32 = (v9146 as u64).wrapping_sub(v9144 as u64)
        as u32;
    let mut v9148: u64 = profile_read((*s).ctx, (*s).v2455, 4 as u64);
    let mut v9149: u32 = v9148 as u32;
    let mut v9150: u32 = (v9147 as u64 ^ v9149 as u64) as u32;
    let mut v9151: u64 = profile_read((*s).ctx, (*s).v2463, 4 as u64);
    let mut v9152: u32 = v9151 as u32;
    let mut v9153: u32 = (v9152 as u64
        & 1168068716 as u64 as u64) as u32;
    let mut v9154: u64 = profile_read((*s).ctx, (*s).v5257, 4 as u64);
    let mut v9155: u32 = v9154 as u32;
    let mut v9156: u32 = (v9155 as u64).wrapping_sub(v9153 as u64)
        as u32;
    let mut v9157: u32 = (v9150 as u64 ^ v9156 as u64) as u32;
    let mut v9158: u64 = v9157 as u64;
    profile_write((*s).ctx, (*s).v5257, 4 as u64, v9158);
    let mut v9160: u32 = (v9108 as u64)
        .wrapping_add(5 as u64 as u64) as u32;
    let mut v9161: u64 = v9160 as u64;
    profile_write((*s).ctx, (*s).v780, 8 as u64, v9161);
    let mut v9163: u64 = profile_read((*s).ctx, (*s).v685, 8 as u64);
    let mut v9164: u32 = v9163 as u32;
    let mut v9165: u32 = (v9164 as u64)
        .wrapping_add(566534900 as u64 as u64) as u32;
    let mut v9166: u64 = v9165 as u64;
    profile_write((*s).ctx, (*s).v685, 8 as u64, v9166);
    let mut v9168: u32 = (v9118 as u64)
        .wrapping_add(2101379427 as u64 as u64) as u32;
    let mut v9169: u32 = (v9168 as u64).wrapping_sub(v9120 as u64)
        as u32;
    let mut v9170: u64 = profile_read((*s).ctx, (*s).v3264, 8 as u64);
    let mut v9171: u64 = profile_read((*s).ctx, (*s).v8304, 4 as u64);
    let mut v9172: u64 = v9171 ^ v9170;
    let mut v9173: u64 = v9172 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v8304, 4 as u64, v9173);
    let mut v9175: u64 = profile_read((*s).ctx, (*s).v5236, 4 as u64);
    let mut v9176: u64 = profile_read((*s).ctx, (*s).v219, 4 as u64);
    let mut v9177: u64 = v9176 ^ v9175;
    let mut v9178: u64 = v9177 & 4294967295 as u64 as u64;
    (*s).v9179 = (*s)
        .v7
        .wrapping_add(18446744073709550192 as u64 as u64);
    profile_write((*s).ctx, (*s).v9179, 4 as u64, v9178);
    let mut v9181: u64 = profile_read((*s).ctx, (*s).v8005, 4 as u64);
    let mut v9182: u64 = v9181 ^ v9177;
    let mut v9183: u64 = v9182 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v8005, 4 as u64, v9183);
    let mut v9185: u64 = profile_read((*s).ctx, (*s).v3403, 8 as u64);
    let mut v9186: u32 = v9185 as u32;
    let mut v9187: u32 = (v9186 as u64)
        .wrapping_add(3865290784 as u64 as u64) as u32;
    let mut v9188: u64 = v9187 as u64;
    profile_write((*s).ctx, (*s).v3403, 8 as u64, v9188);
    let mut v9190: u64 = profile_read((*s).ctx, (*s).v1384, 8 as u64);
    let mut v9191: u32 = v9190 as u32;
    let mut v9192: u32 = (v9191 as u64)
        .wrapping_add(523271865 as u64 as u64) as u32;
    let mut v9193: u64 = v9192 as u64;
    profile_write((*s).ctx, (*s).v1384, 8 as u64, v9193);
    let mut v9195: u64 = profile_read((*s).ctx, (*s).v8217, 4 as u64);
    let mut v9196: u32 = v9195 as u32;
    let mut v9197: u32 = (v9196 as u64)
        .wrapping_add(1528527326 as u64 as u64) as u32;
    let mut v9198: u64 = v9197 as u64;
    profile_write((*s).ctx, (*s).v8217, 4 as u64, v9198);
    let mut v9200: u64 = profile_read((*s).ctx, (*s).v3566, 8 as u64);
    let mut v9201: u32 = v9200 as u32;
    let mut v9202: u32 = (v9201 as u64)
        .wrapping_add(3053445966 as u64 as u64) as u32;
    let mut v9203: u64 = v9202 as u64;
    profile_write((*s).ctx, (*s).v3566, 8 as u64, v9203);
    let mut v9205: u64 = profile_read((*s).ctx, (*s).v1189, 8 as u64);
    let mut v9206: u32 = v9205 as u32;
    let mut v9207: u32 = (v9206 as u64)
        .wrapping_add(3808683353 as u64 as u64) as u32;
    let mut v9208: u64 = v9207 as u64;
    profile_write((*s).ctx, (*s).v1189, 8 as u64, v9208);
    let mut v9210: u64 = profile_read((*s).ctx, (*s).v307, 8 as u64);
    let mut v9211: u32 = v9210 as u32;
    let mut v9212: u32 = (v9211 as u64)
        .wrapping_add(890657919 as u64 as u64) as u32;
    let mut v9213: u64 = v9212 as u64;
    profile_write((*s).ctx, (*s).v307, 8 as u64, v9213);
    let mut v9215: u64 = profile_read((*s).ctx, (*s).v883, 8 as u64);
    let mut v9216: u32 = v9215 as u32;
    let mut v9217: u32 = (v9216 as u64)
        .wrapping_add(1096335198 as u64 as u64) as u32;
    let mut v9218: u64 = v9217 as u64;
    profile_write((*s).ctx, (*s).v883, 8 as u64, v9218);
    let mut v9220: u64 = profile_read((*s).ctx, (*s).v8419, 4 as u64);
    let mut v9221: u32 = v9220 as u32;
    let mut v9222: u32 = (v9221 as u64)
        .wrapping_add(1917152440 as u64 as u64) as u32;
    let mut v9223: u64 = v9222 as u64;
    profile_write((*s).ctx, (*s).v8419, 4 as u64, v9223);
    let mut v9225: u64 = profile_read((*s).ctx, (*s).v2625, 8 as u64);
    let mut v9226: u32 = v9225 as u32;
    let mut v9227: u32 = (v9226 as u64)
        .wrapping_add(963765509 as u64 as u64) as u32;
    let mut v9228: u64 = v9227 as u64;
    profile_write((*s).ctx, (*s).v2625, 8 as u64, v9228);
    let mut v9230: u64 = profile_read((*s).ctx, (*s).v4037, 4 as u64);
    let mut v9231: u32 = v9230 as u32;
    let mut v9232: u32 = (v9231 as u64
        & 1840333060 as u64 as u64) as u32;
    let mut v9233: u64 = profile_read((*s).ctx, (*s).v3990, 4 as u64);
    let mut v9234: u32 = v9233 as u32;
    let mut v9235: u32 = (v9234 as u64).wrapping_sub(v9232 as u64)
        as u32;
    let mut v9236: u64 = profile_read((*s).ctx, (*s).v3950, 4 as u64);
    let mut v9237: u32 = v9236 as u32;
    let mut v9238: u32 = (v9235 as u64 ^ v9237 as u64) as u32;
    let mut v9239: u64 = profile_read((*s).ctx, (*s).v955, 4 as u64);
    let mut v9240: u32 = v9239 as u32;
    let mut v9241: u32 = (v9240 as u64)
        .wrapping_mul(3130124831 as u64 as u64) as u32;
    let mut v9242: u64 = profile_read((*s).ctx, (*s).v4793, 4 as u64);
    let mut v9243: u32 = v9242 as u32;
    let mut v9244: u32 = (v9243 as u64
        & 3360007598 as u64 as u64) as u32;
    let mut v9245: u64 = profile_read((*s).ctx, (*s).v745, 8 as u64);
    let mut v9246: u32 = v9245 as u32;
    let mut v9247: u32 = (v9246 as u64)
        .wrapping_add(2628881344 as u64 as u64) as u32;
    let mut v9248: u64 = v9247 as u64;
    profile_write((*s).ctx, (*s).v745, 8 as u64, v9248);
    let mut v9250: u64 = profile_read((*s).ctx, (*s).v4131, 8 as u64);
    let mut v9251: u64 = profile_read((*s).ctx, (*s).v1870, 4 as u64);
    let mut v9252: u64 = v9251 ^ v9250;
    let mut v9253: u64 = profile_read((*s).ctx, (*s).v1571, 4 as u64);
    let mut v9254: u32 = v9253 as u32;
    let mut v9255: u32 = (v9254 as u64
        ^ 2045079272 as u64 as u64) as u32;
    let mut v9256: u64 = v9255 as u64;
    profile_write((*s).ctx, (*s).v1571, 4 as u64, v9256);
    let mut v9258: u64 = profile_read((*s).ctx, (*s).v392, 4 as u64);
    let mut v9259: u32 = v9258 as u32;
    let mut v9260: u32 = (v9259 as u64
        ^ 2560451792 as u64 as u64) as u32;
    let mut v9261: u64 = v9260 as u64;
    profile_write((*s).ctx, (*s).v392, 4 as u64, v9261);
    let mut v9263: u32 = (v9116 as u64)
        .wrapping_add(330908215 as u64 as u64) as u32;
    let mut v9264: u64 = v9263 as u64;
    let mut v9265: u64 = profile_read((*s).ctx, (*s).v4018, 4 as u64);
    let mut v9266: u64 = v9265 & 1133069800 as u64 as u64;
    profile_write((*s).ctx, (*s).v4018, 4 as u64, v9266);
    profile_write((*s).ctx, (*s).v955, 4 as u64, v9264);
    let mut v9269: u32 = (v9169 as u64 ^ v9263 as u64) as u32;
    let mut v9270: u64 = v9269 as u64;
    profile_write((*s).ctx, (*s).v4115, 8 as u64, v9270);
    let mut v9272: u64 = profile_read((*s).ctx, (*s).v1768, 4 as u64);
    let mut v9273: u32 = v9272 as u32;
    let mut v9274: u32 = (v9273 as u64 >> 1 as u64)
        as u32;
    let mut v9275: u64 = v9274 as u64;
    profile_write((*s).ctx, (*s).v3550, 4 as u64, v9275);
    let mut v9277: u64 = profile_read((*s).ctx, (*s).v1394, 8 as u64);
    let mut v9278: u64 = profile_read((*s).ctx, (*s).v3407, 4 as u64);
    let mut v9279: u64 = v9278 ^ v9277;
    let mut v9280: u64 = v9279 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1394, 8 as u64, v9280);
    let mut v9282: u32 = (v9141 as u64).wrapping_sub(v9138 as u64)
        as u32;
    let mut v9283: u32 = (v9282 as u64)
        .wrapping_add(1376289560 as u64 as u64) as u32;
    let mut v9284: u64 = v9283 as u64;
    profile_write((*s).ctx, (*s).v3264, 4 as u64, v9284);
    let mut v9286: u64 = profile_read((*s).ctx, (*s).v3279, 4 as u64);
    let mut v9287: u64 = v9286 & 2018402922 as u64 as u64;
    profile_write((*s).ctx, (*s).v3279, 4 as u64, v9287);
    let mut v9289: u64 = profile_read((*s).ctx, (*s).v1066, 4 as u64);
    let mut v9290: u64 = v9289 & 1046543730 as u64 as u64;
    profile_write((*s).ctx, (*s).v1066, 4 as u64, v9290);
    let mut v9292: u64 = profile_read((*s).ctx, (*s).v671, 4 as u64);
    let mut v9293: u64 = v9292 & 3057054652 as u64 as u64;
    profile_write((*s).ctx, (*s).v671, 4 as u64, v9293);
    let mut v9295: u64 = profile_read((*s).ctx, (*s).v2468, 4 as u64);
    let mut v9296: u64 = v9295 & 2864374722 as u64 as u64;
    profile_write((*s).ctx, (*s).v2468, 4 as u64, v9296);
    let mut v9298: u64 = profile_read((*s).ctx, (*s).v1832, 4 as u64);
    let mut v9299: u64 = v9298 & 1441843058 as u64 as u64;
    profile_write((*s).ctx, (*s).v1832, 4 as u64, v9299);
    let mut v9301: u64 = profile_read((*s).ctx, (*s).v814, 4 as u64);
    let mut v9302: u64 = v9301 & 1781315836 as u64 as u64;
    profile_write((*s).ctx, (*s).v814, 4 as u64, v9302);
    profile_write((*s).ctx, (*s).v2555, 4 as u64, v9135);
    let mut v9305: u32 = (v9134 as u64
        ^ 132116361 as u64 as u64) as u32;
    let mut v9306: u64 = v9305 as u64;
    (*s).v9307 = (*s)
        .v7
        .wrapping_add(18446744073709550080 as u64 as u64);
    profile_write((*s).ctx, (*s).v9307, 4 as u64, v9306);
    let mut v9309: u64 = profile_read((*s).ctx, (*s).v1113, 4 as u64);
    let mut v9310: u64 = v9309 & 3178019824 as u64 as u64;
    profile_write((*s).ctx, (*s).v1113, 4 as u64, v9310);
    let mut v9312: u64 = profile_read((*s).ctx, (*s).v677, 4 as u64);
    let mut v9313: u64 = v9312 & 3834304880 as u64 as u64;
    profile_write((*s).ctx, (*s).v677, 4 as u64, v9313);
    let mut v9315: u64 = profile_read((*s).ctx, (*s).v1071, 4 as u64);
    let mut v9316: u64 = v9315 & 2757647350 as u64 as u64;
    profile_write((*s).ctx, (*s).v1071, 4 as u64, v9316);
    let mut v9318: u32 = (v9241 as u64)
        .wrapping_add(2681453435 as u64 as u64) as u32;
    let mut v9319: u32 = (v9318 as u64).wrapping_sub(v9244 as u64)
        as u32;
    let mut v9320: u32 = (v9238 as u64 ^ v9319 as u64) as u32;
    let mut v9321: u64 = v9320 as u64;
    (*s).v9322 = (*s)
        .v7
        .wrapping_add(18446744073709550024 as u64 as u64);
    profile_write((*s).ctx, (*s).v9322, 4 as u64, v9321);
    let mut v9324: u64 = profile_read((*s).ctx, (*s).v1499, 4 as u64);
    let mut v9325: u64 = v9324 & 3833727786 as u64 as u64;
    profile_write((*s).ctx, (*s).v1499, 4 as u64, v9325);
    let mut v9327: u64 = profile_read((*s).ctx, (*s).v8219, 4 as u64);
    let mut v9328: u64 = v9252 ^ v9327;
    let mut v9329: u64 = v9328 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v4131, 8 as u64, v9329);
    let mut v9331: u64 = profile_read((*s).ctx, (*s).v34, 8 as u64);
    profile_write((*s).ctx, (*s).v319, 8 as u64, v9331);
    let mut v9333: u64 = v9109 as i32 as u64;
    let mut v9334: u64 = v9333 << 2 as u64;
    let mut v9335: u64 = v9334.wrapping_add((*s).v61);
    let mut v9336: u64 = profile_read((*s).ctx, v9335, 4 as u64);
    profile_write((*s).ctx, (*s).v498, 4 as u64, v9107);
    let mut v9338: u64 = v9336 & 4294967295 as u64 as u64;
    let mut v9339: u8 = ((v9338 == 780 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v9339 != 0 {
        return 14 as u32
    } else {
        (*s).v68 = 169140 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_14(mut s: *mut forward_state) -> u32 {
    let mut v9341: u64 = profile_read((*s).ctx, (*s).v319, 8 as u64);
    let mut v9342: u64 = v9341
        .wrapping_add(8 as u64 as u64);
    let mut v9343: u64 = profile_read((*s).ctx, v9342, 8 as u64);
    let mut v9344: u64 = v9343
        ^ 12080808863958804391 as u64 as u64;
    let mut v9345: u64 = v9344
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v9346: u64 = v9344
        .wrapping_mul(9790516842526322222 as u64 as u64);
    let mut v9347: u64 = v9346
        & 11719176592340111972 as u64 as u64;
    let mut v9348: u64 = v9345.wrapping_sub(v9347);
    let mut v9349: u64 = v9348
        .wrapping_add(5859588296170055986 as u64 as u64);
    let mut v9350: u64 = (*s).v8995 ^ v9349;
    let mut v9351: u64 = v9350
        ^ 553076901126401479 as u64 as u64;
    let mut v9352: u64 = v9351
        .wrapping_add(1 as u64 as u64);
    let mut v9353: u64 = v9352
        ^ 18300940016427660138 as u64 as u64;
    let mut v9354: u64 = v9352 << 1 as u64;
    let mut v9355: u64 = v9354
        & 18155135959145768660 as u64 as u64;
    let mut v9356: u64 = v9355.wrapping_add(v9353);
    let mut v9357: u64 = v9356
        .wrapping_add(145804057281891478 as u64 as u64);
    let mut v9358: u64 = v9357 >> 32 as u64;
    let mut v9359: u64 = v9358
        ^ 5803451765655668042 as u64 as u64;
    let mut v9360: u64 = v9358 << 1 as u64;
    let mut v9361: u64 = v9360 & 8488613226 as u64 as u64;
    let mut v9362: u64 = v9359.wrapping_add(v9356);
    let mut v9363: u64 = v9362.wrapping_sub(v9361);
    let mut v9364: u64 = v9363
        .wrapping_add(12789096365335775052 as u64 as u64);
    let mut v9365: u64 = v9364 >> 16 as u64;
    let mut v9366: u64 = v9364 >> 15 as u64;
    let mut v9367: u64 = v9365
        ^ 5368090651009203 as u64 as u64;
    let mut v9368: u64 = v9366
        & 522817766407832 as u64 as u64;
    let mut v9369: u64 = v9367.wrapping_add(v9363);
    let mut v9370: u64 = v9369.wrapping_sub(v9368);
    let mut v9371: u64 = v9370
        .wrapping_add(12783728274684765849 as u64 as u64);
    let mut v9372: u64 = v9371 >> 8 as u64;
    let mut v9373: u64 = v9371 >> 7 as u64;
    let mut v9374: u64 = v9372
        ^ 12594457800509229264 as u64 as u64;
    let mut v9375: u64 = v9374.wrapping_add(v9370);
    let mut v9376: u64 = v9373
        & 31242312256319070 as u64 as u64;
    (*s).v9377 = v9375.wrapping_sub(v9376);
    let mut v9378: u64 = (*s)
        .v9377
        .wrapping_add(1931188990544959929 as u64 as u64);
    (*s).v9379 = v9378 as u32;
    let mut v9380: u32 = (((*s).v9379 as u64) << 1 as u64)
        as u32;
    let mut v9381: u32 = (v9380 as u64)
        .wrapping_add(670928392 as u64 as u64) as u32;
    let mut v9382: u32 = (v9381 as u64
        & 1851893950 as u64 as u64) as u32;
    let mut v9383: u32 = ((*s).v9379 as u64).wrapping_sub(v9382 as u64)
        as u32;
    let mut v9384: u32 = (v9383 as u64)
        .wrapping_add(3408894819 as u64 as u64) as u32;
    let mut v9385: u32 = ((v9384 as u64) << 2 as u64)
        as u32;
    let mut v9386: u32 = (v9385 as u64
        ^ 3703787900 as u64 as u64) as u32;
    let mut v9387: u32 = ((v9386 as u64) << 1 as u64)
        as u32;
    let mut v9388: u32 = (v9387 as u64
        & 4294465448 as u64 as u64) as u32;
    let mut v9389: u32 = (v9386 as u64)
        .wrapping_add(4294716374 as u64 as u64) as u32;
    let mut v9390: u32 = (v9389 as u64).wrapping_sub(v9388 as u64)
        as u32;
    let mut v9391: u32 = (v9390 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9392: u32 = (v9391 as u64
        ^ 2374052432 as u64 as u64) as u32;
    let mut v9393: u64 = v9378 << 1 as u64;
    let mut v9394: u64 = v9393
        .wrapping_add(9194593037386978288 as u64 as u64);
    let mut v9395: u32 = ((v9392 as u64) << 1 as u64)
        as u32;
    let mut v9396: u64 = v9394
        & 4963715466024781526 as u64 as u64;
    let mut v9397: u64 = v9378.wrapping_sub(v9396);
    let mut v9398: u64 = v9397
        .wrapping_add(11690840270133267811 as u64 as u64);
    let mut v9399: u32 = v9398 as u32;
    let mut v9400: u32 = ((v9399 as u64) << 2 as u64)
        as u32;
    let mut v9401: u32 = (v9400 as u64
        ^ 3171552684 as u64 as u64) as u32;
    let mut v9402: u32 = ((v9401 as u64) << 1 as u64)
        as u32;
    let mut v9403: u32 = (v9395 as u64
        & 528768256 as u64 as u64) as u32;
    let mut v9404: u32 = (v9402 as u64
        & 2050680152 as u64 as u64) as u32;
    let mut v9405: u32 = (v9401 as u64)
        .wrapping_add(1025340078 as u64 as u64) as u32;
    let mut v9406: u32 = (v9405 as u64).wrapping_sub(v9404 as u64)
        as u32;
    let mut v9407: u32 = (v9406 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9408: u32 = (v9407 as u64
        ^ 2848138240 as u64 as u64) as u32;
    let mut v9409: u32 = ((v9408 as u64) << 1 as u64)
        as u32;
    let mut v9410: u32 = (v9409 as u64
        & 1216351616 as u64 as u64) as u32;
    let mut v9411: u32 = (v9392 as u64)
        .wrapping_add(1339174572 as u64 as u64) as u32;
    let mut v9412: u32 = (v9411 as u64).wrapping_sub(v9403 as u64)
        as u32;
    let mut v9413: u64 = v9349 ^ v9398;
    let mut v9414: u64 = v9413
        ^ 8295671160717322841 as u64 as u64;
    let mut v9415: u64 = v9414
        .wrapping_add(1 as u64 as u64);
    let mut v9416: u64 = v9415
        ^ 8970844727091822463 as u64 as u64;
    let mut v9417: u64 = v9415 << 1 as u64;
    let mut v9418: u64 = v9417
        & 17941689454183644926 as u64 as u64;
    let mut v9419: u64 = v9418.wrapping_add(v9416);
    let mut v9420: u64 = v9419
        .wrapping_add(9475899346617729153 as u64 as u64);
    let mut v9421: u32 = (v9408 as u64)
        .wrapping_add(1683806148 as u64 as u64) as u32;
    let mut v9422: u32 = (v9421 as u64).wrapping_sub(v9410 as u64)
        as u32;
    let mut v9423: u64 = v9420 >> 32 as u64;
    let mut v9424: u64 = v9423 << 1 as u64;
    let mut v9425: u64 = v9424 & 8052765022 as u64 as u64;
    let mut v9426: u64 = v9423
        ^ 4620429476893968208 as u64 as u64;
    let mut v9427: u64 = v9426.wrapping_add(v9419);
    let mut v9428: u64 = v9427.wrapping_sub(v9425);
    let mut v9429: u64 = v9428
        .wrapping_add(4855469869723760945 as u64 as u64);
    let mut v9430: u32 = (v9412 as u64
        ^ 765099813 as u64 as u64) as u32;
    let mut v9431: u64 = v9429 >> 16 as u64;
    let mut v9432: u64 = v9429 >> 15 as u64;
    let mut v9433: u64 = v9431
        ^ 5584516335979126785 as u64 as u64;
    let mut v9434: u64 = v9433.wrapping_add(v9428);
    let mut v9435: u64 = v9432
        & 457353873997820 as u64 as u64;
    let mut v9436: u64 = v9434.wrapping_sub(v9435);
    let mut v9437: u64 = v9436
        .wrapping_add(17717697607454185776 as u64 as u64);
    let mut v9438: u64 = v9437 >> 8 as u64;
    let mut v9439: u64 = v9437 >> 7 as u64;
    let mut v9440: u64 = v9438
        ^ 4620810527467389121 as u64 as u64;
    let mut v9441: u64 = v9440.wrapping_add(v9436);
    let mut v9442: u32 = ((v9430 as u64) << 1 as u64)
        as u32;
    let mut v9443: u32 = (v9422 as u64
        ^ 3835466220 as u64 as u64) as u32;
    let mut v9444: u64 = v9439
        & 125866169995853436 as u64 as u64;
    let mut v9445: u64 = v9441.wrapping_sub(v9444);
    let mut v9446: u64 = v9445 << 1 as u64;
    let mut v9447: u64 = v9446
        .wrapping_add(7747030086264041694 as u64 as u64);
    let mut v9448: u64 = v9447
        & 9088629715907072700 as u64 as u64;
    let mut v9449: u64 = v9445
        .wrapping_add(17641201937940333005 as u64 as u64);
    (*s).v9450 = v9449.wrapping_sub(v9448);
    let mut v9451: u32 = (v9442 as u64
        & 3996556704 as u64 as u64) as u32;
    let mut v9452: u32 = ((v9443 as u64) << 1 as u64)
        as u32;
    let mut v9453: u32 = (v9452 as u64
        & 2077042176 as u64 as u64) as u32;
    let mut v9454: u32 = (v9430 as u64)
        .wrapping_add(2000375542 as u64 as u64) as u32;
    let mut v9455: u32 = (v9454 as u64).wrapping_sub(v9451 as u64)
        as u32;
    let mut v9456: u64 = v9455 as u64;
    profile_write((*s).ctx, (*s).v1287, 4 as u64, v9456);
    let mut v9458: u64 = (*s).v9450
        ^ 4544314857953536350 as u64 as u64;
    let mut v9459: u32 = v9458 as u32;
    let mut v9460: u32 = ((v9459 as u64) << 1 as u64)
        as u32;
    let mut v9461: u32 = (v9460 as u64)
        .wrapping_add(3753739752 as u64 as u64) as u32;
    let mut v9462: u32 = (v9461 as u64
        & 2658313072 as u64 as u64) as u32;
    let mut v9463: u32 = (v9459 as u64).wrapping_sub(v9462 as u64)
        as u32;
    let mut v9464: u32 = (v9463 as u64)
        .wrapping_add(1058542764 as u64 as u64) as u32;
    let mut v9465: u32 = ((v9464 as u64) << 2 as u64)
        as u32;
    let mut v9466: u32 = (v9465 as u64
        ^ 1021658848 as u64 as u64) as u32;
    let mut v9467: u32 = ((v9466 as u64) << 1 as u64)
        as u32;
    let mut v9468: u32 = (v9467 as u64
        & 3570822976 as u64 as u64) as u32;
    let mut v9469: u32 = (v9466 as u64)
        .wrapping_add(3932895136 as u64 as u64) as u32;
    let mut v9470: u32 = (v9469 as u64).wrapping_sub(v9468 as u64)
        as u32;
    let mut v9471: u64 = v9458 << 1 as u64;
    let mut v9472: u64 = v9471
        .wrapping_add(3455058033271049168 as u64 as u64);
    let mut v9473: u64 = v9472
        & 3897510058392577600 as u64 as u64;
    let mut v9474: u32 = (v9470 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9475: u64 = v9458.wrapping_sub(v9473);
    let mut v9476: u64 = v9475
        .wrapping_add(12899656082686589192 as u64 as u64);
    let mut v9477: u32 = v9476 as u32;
    let mut v9478: u32 = ((v9477 as u64) << 2 as u64)
        as u32;
    let mut v9479: u32 = (v9474 as u64
        ^ 2218789056 as u64 as u64) as u32;
    let mut v9480: u32 = (v9478 as u64
        ^ 369151104 as u64 as u64) as u32;
    let mut v9481: u32 = ((v9480 as u64) << 1 as u64)
        as u32;
    let mut v9482: u32 = (v9481 as u64
        & 3472204136 as u64 as u64) as u32;
    let mut v9483: u32 = (v9480 as u64)
        .wrapping_add(1736102068 as u64 as u64) as u32;
    let mut v9484: u32 = (v9483 as u64).wrapping_sub(v9482 as u64)
        as u32;
    let mut v9485: u32 = ((v9479 as u64) << 1 as u64)
        as u32;
    let mut v9486: u32 = (v9485 as u64
        & 1300514944 as u64 as u64) as u32;
    let mut v9487: u32 = (v9484 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9488: u32 = (v9487 as u64
        ^ 591594128 as u64 as u64) as u32;
    let mut v9489: u32 = (v9479 as u64)
        .wrapping_add(3875202406 as u64 as u64) as u32;
    let mut v9490: u32 = (v9489 as u64).wrapping_sub(v9486 as u64)
        as u32;
    let mut v9491: u32 = ((v9488 as u64) << 1 as u64)
        as u32;
    let mut v9492: u32 = (v9491 as u64
        & 1401161984 as u64 as u64) as u32;
    let mut v9493: u32 = (v9490 as u64
        ^ 3271290698 as u64 as u64) as u32;
    let mut v9494: u32 = (v9488 as u64)
        .wrapping_add(1775682690 as u64 as u64) as u32;
    let mut v9495: u32 = (v9494 as u64).wrapping_sub(v9492 as u64)
        as u32;
    let mut v9496: u32 = ((v9493 as u64) << 1 as u64)
        as u32;
    let mut v9497: u32 = (v9496 as u64
        & 3566084728 as u64 as u64) as u32;
    let mut v9498: u64 = v9349 ^ v9476;
    let mut v9499: u64 = v9498
        ^ 5357646234754521618 as u64 as u64;
    let mut v9500: u64 = v9499
        .wrapping_add(1 as u64 as u64);
    let mut v9501: u64 = v9500
        ^ 1071152886163952380 as u64 as u64;
    let mut v9502: u64 = v9500 << 1 as u64;
    let mut v9503: u64 = v9502
        & 2142305772327904760 as u64 as u64;
    let mut v9504: u64 = v9503.wrapping_add(v9501);
    let mut v9505: u64 = v9504
        .wrapping_add(17375591187545599236 as u64 as u64);
    let mut v9506: u64 = v9505 >> 32 as u64;
    let mut v9507: u64 = v9505 >> 31 as u64;
    let mut v9508: u64 = v9506
        ^ 4774981368675476515 as u64 as u64;
    let mut v9509: u64 = v9508.wrapping_add(v9504);
    let mut v9510: u32 = (v9495 as u64
        ^ 701449866 as u64 as u64) as u32;
    let mut v9511: u32 = ((v9510 as u64) << 1 as u64)
        as u32;
    let mut v9512: u32 = (v9511 as u64
        & 3197113136 as u64 as u64) as u32;
    let mut v9513: u32 = (v9510 as u64)
        .wrapping_add(1598556602 as u64 as u64) as u32;
    let mut v9514: u32 = (v9513 as u64).wrapping_sub(v9512 as u64)
        as u32;
    let mut v9515: u64 = v9507 & 4261066680 as u64 as u64;
    let mut v9516: u64 = v9509.wrapping_sub(v9515);
    let mut v9517: u64 = v9516
        .wrapping_add(12600609818870122721 as u64 as u64);
    let mut v9518: u64 = v9517 >> 16 as u64;
    let mut v9519: u64 = v9517 >> 15 as u64;
    let mut v9520: u64 = v9518
        ^ 10412322819617607760 as u64 as u64;
    let mut v9521: u64 = v9520.wrapping_add(v9516);
    let mut v9522: u32 = (v9493 as u64)
        .wrapping_add(3932623167 as u64 as u64) as u32;
    let mut v9523: u32 = (v9522 as u64).wrapping_sub(v9497 as u64)
        as u32;
    let mut v9524: u64 = v9519
        & 561987679379294 as u64 as u64;
    let mut v9525: u64 = v9521.wrapping_sub(v9524);
    let mut v9526: u64 = v9525
        .wrapping_add(2188286999252514961 as u64 as u64);
    let mut v9527: u64 = v9526 >> 8 as u64;
    let mut v9528: u64 = v9526 >> 7 as u64;
    let mut v9529: u64 = v9527
        ^ 9525311744621412352 as u64 as u64;
    let mut v9530: u64 = v9529.wrapping_add(v9525);
    let mut v9531: u64 = v9528
        & 116696524846006270 as u64 as u64;
    (*s).v9532 = v9530.wrapping_sub(v9531);
    (*s).v9533 = (*s)
        .v9532
        .wrapping_add(1441869304597181896 as u64 as u64);
    (*s).v9534 = (*s).v9533 as u32;
    let mut v9535: u32 = (((*s).v9534 as u64) << 1 as u64)
        as u32;
    let mut v9536: u32 = (v9535 as u64)
        .wrapping_add(766774138 as u64 as u64) as u32;
    let mut v9537: u32 = (v9536 as u64
        & 666757712 as u64 as u64) as u32;
    let mut v9538: u32 = ((*s).v9534 as u64).wrapping_sub(v9537 as u64)
        as u32;
    let mut v9539: u32 = (v9538 as u64)
        .wrapping_add(3401120485 as u64 as u64) as u32;
    let mut v9540: u32 = ((v9539 as u64) << 2 as u64)
        as u32;
    let mut v9541: u32 = (v9540 as u64
        ^ 1333515424 as u64 as u64) as u32;
    let mut v9542: u32 = ((v9541 as u64) << 1 as u64)
        as u32;
    let mut v9543: u32 = (v9542 as u64
        & 2363083384 as u64 as u64) as u32;
    let mut v9544: u32 = (v9541 as u64)
        .wrapping_add(3329025342 as u64 as u64) as u32;
    let mut v9545: u32 = (v9544 as u64).wrapping_sub(v9543 as u64)
        as u32;
    let mut v9546: u32 = (v9545 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9547: u32 = (v9546 as u64
        ^ 92472512 as u64 as u64) as u32;
    let mut v9548: u32 = ((v9547 as u64) << 1 as u64)
        as u32;
    let mut v9549: u32 = (v9548 as u64
        & 1325421952 as u64 as u64) as u32;
    let mut v9550: u32 = (v9547 as u64)
        .wrapping_add(4153949158 as u64 as u64) as u32;
    let mut v9551: u32 = (v9550 as u64).wrapping_sub(v9549 as u64)
        as u32;
    let mut v9552: u32 = (v9551 as u64
        ^ 4141857554 as u64 as u64) as u32;
    let mut v9553: u32 = ((v9552 as u64) << 1 as u64)
        as u32;
    let mut v9554: u32 = (v9553 as u64
        & 3164461672 as u64 as u64) as u32;
    let mut v9555: u64 = (*s).v9533 << 1 as u64;
    let mut v9556: u64 = v9555
        .wrapping_add(1299288418 as u64 as u64);
    let mut v9557: u64 = v9556 & 3568863722 as u64 as u64;
    let mut v9558: u64 = (*s).v9533.wrapping_sub(v9557);
    let mut v9559: u64 = profile_read((*s).ctx, (*s).v498, 4 as u64);
    let mut v9560: u64 = profile_read((*s).ctx, (*s).v1287, 4 as u64);
    let mut v9561: u64 = v9560 ^ v9559;
    let mut v9562: u32 = v9561 as u32;
    let mut v9563: u32 = (v9552 as u64)
        .wrapping_add(3729714493 as u64 as u64) as u32;
    let mut v9564: u32 = (v9563 as u64).wrapping_sub(v9554 as u64)
        as u32;
    let mut v9565: u32 = v9558 as u32;
    let mut v9566: u32 = (v9565 as u64)
        .wrapping_add(286592422 as u64 as u64) as u32;
    let mut v9567: u32 = ((v9566 as u64) << 2 as u64)
        as u32;
    let mut v9568: u32 = (v9567 as u64
        ^ 2842760148 as u64 as u64) as u32;
    let mut v9569: u32 = ((v9568 as u64) << 1 as u64)
        as u32;
    let mut v9570: u32 = (v9569 as u64
        & 2032261800 as u64 as u64) as u32;
    let mut v9571: u32 = (v9568 as u64)
        .wrapping_add(1016130903 as u64 as u64) as u32;
    let mut v9572: u32 = (v9571 as u64).wrapping_sub(v9570 as u64)
        as u32;
    let mut v9573: u32 = (v9572 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9574: u32 = (v9573 as u64
        ^ 796987024 as u64 as u64) as u32;
    let mut v9575: u32 = ((v9574 as u64) << 1 as u64)
        as u32;
    let mut v9576: u32 = (v9575 as u64
        & 402801024 as u64 as u64) as u32;
    let mut v9577: u32 = (v9574 as u64)
        .wrapping_add(1276453348 as u64 as u64) as u32;
    let mut v9578: u32 = (v9577 as u64).wrapping_sub(v9576 as u64)
        as u32;
    let mut v9579: u32 = (v9578 as u64
        ^ 488489508 as u64 as u64) as u32;
    let mut v9580: u32 = ((v9579 as u64) << 1 as u64)
        as u32;
    let mut v9581: u32 = (v9580 as u64
        & 4236902944 as u64 as u64) as u32;
    let mut v9582: u64 = profile_read((*s).ctx, (*s).v28, 4 as u64);
    let mut v9583: u64 = v9398 ^ v9582;
    let mut v9584: u32 = v9583 as u32;
    let mut v9585: u32 = (v9443 as u64)
        .wrapping_add(3186004739 as u64 as u64) as u32;
    let mut v9586: u32 = (v9585 as u64).wrapping_sub(v9453 as u64)
        as u32;
    let mut v9587: u64 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    let mut v9588: u32 = (v9579 as u64)
        .wrapping_add(4268032309 as u64 as u64) as u32;
    let mut v9589: u32 = (v9588 as u64).wrapping_sub(v9581 as u64)
        as u32;
    let mut v9590: u32 = v9587 as u32;
    let mut v9591: u64 = v9590 as i32 as u64;
    let mut v9592: u32 = (v9590 as u64)
        .wrapping_add(12 as u64 as u64) as u32;
    let mut v9593: u64 = v9592 as u64;
    profile_write((*s).ctx, (*s).v780, 8 as u64, v9593);
    let mut v9595: u32 = (v9586 as u64 ^ v9584 as u64) as u32;
    let mut v9596: u32 = (v9595 as u64 ^ v9514 as u64) as u32;
    let mut v9597: u32 = (v9596 as u64 ^ v9589 as u64) as u32;
    let mut v9598: u32 = (v9597 as u64 ^ v9477 as u64) as u32;
    let mut v9599: u32 = (v9598 as u64 ^ v9566 as u64) as u32;
    let mut v9600: u32 = (v9599 as u64
        ^ 3460722322 as u64 as u64) as u32;
    let mut v9601: u64 = v9600 as u64;
    profile_write((*s).ctx, (*s).v28, 4 as u64, v9601);
    let mut v9603: u64 = v9591 << 2 as u64;
    let mut v9604: u64 = v9603.wrapping_add((*s).v61);
    let mut v9605: u64 = profile_read((*s).ctx, v9604, 4 as u64);
    let mut v9606: u32 = (v9523 as u64 ^ v9562 as u64) as u32;
    let mut v9607: u32 = (v9606 as u64 ^ v9564 as u64) as u32;
    let mut v9608: u32 = (v9607 as u64 ^ v9384 as u64) as u32;
    let mut v9609: u32 = (v9608 as u64 ^ v9464 as u64) as u32;
    let mut v9610: u32 = (v9609 as u64 ^ v9539 as u64) as u32;
    let mut v9611: u32 = (v9610 as u64
        ^ 1615468410 as u64 as u64) as u32;
    let mut v9612: u64 = v9611 as u64;
    profile_write((*s).ctx, (*s).v498, 4 as u64, v9612);
    let mut v9614: u64 = v9605 & 4294967295 as u64 as u64;
    let mut v9615: u8 = ((v9614 == 2095 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v9615 != 0 {
        return 15 as u32
    } else {
        (*s).v68 = 169579 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_15(mut s: *mut forward_state) -> u32 {
    let mut v9617: u32 = (*s).v9377 as u32;
    let mut v9618: u32 = (v9617 as u64)
        .wrapping_add(1404296649 as u64 as u64) as u32;
    let mut v9619: u32 = (((*s).v9379 as u64) << 2 as u64)
        as u32;
    let mut v9620: u32 = (((*s).v9379 as u64) << 3 as u64)
        as u32;
    let mut v9621: u32 = (v9620 as u64)
        .wrapping_add(553656448 as u64 as u64) as u32;
    let mut v9622: u32 = (v9621 as u64
        & 3985975136 as u64 as u64) as u32;
    let mut v9623: u32 = (v9619 as u64)
        .wrapping_add(2269815794 as u64 as u64) as u32;
    let mut v9624: u32 = (v9623 as u64).wrapping_sub(v9622 as u64)
        as u32;
    let mut v9625: u32 = (v9624 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9626: u32 = (v9625 as u64
        ^ 2378370240 as u64 as u64) as u32;
    let mut v9627: u32 = ((v9626 as u64) << 1 as u64)
        as u32;
    let mut v9628: u32 = (v9627 as u64
        & 25189504 as u64 as u64) as u32;
    let mut v9629: u32 = (v9626 as u64)
        .wrapping_add(3234393925 as u64 as u64) as u32;
    let mut v9630: u32 = (v9629 as u64).wrapping_sub(v9628 as u64)
        as u32;
    let mut v9631: u32 = (v9630 as u64
        ^ 2883103061 as u64 as u64) as u32;
    let mut v9632: u32 = ((v9631 as u64) << 1 as u64)
        as u32;
    let mut v9633: u32 = (v9632 as u64
        & 3014353440 as u64 as u64) as u32;
    let mut v9634: u32 = (v9631 as u64)
        .wrapping_add(3656757559 as u64 as u64) as u32;
    let mut v9635: u32 = (v9634 as u64).wrapping_sub(v9633 as u64)
        as u32;
    let mut v9636: u32 = (v9618 as u64 ^ v9635 as u64) as u32;
    let mut v9637: u32 = (v9636 as u64
        ^ 2581920119 as u64 as u64) as u32;
    let mut v9638: u32 = ((v9637 as u64) << 1 as u64)
        as u32;
    let mut v9639: u32 = (v9638 as u64
        & 4219805960 as u64 as u64) as u32;
    let mut v9640: u32 = (v9637 as u64)
        .wrapping_add(2109902980 as u64 as u64) as u32;
    let mut v9641: u32 = (v9640 as u64).wrapping_sub(v9639 as u64)
        as u32;
    let mut v9642: u32 = (*s).v9450 as u32;
    let mut v9643: u32 = ((v9642 as u64) << 2 as u64)
        as u32;
    let mut v9644: u32 = (v9643 as u64
        ^ 1600562552 as u64 as u64) as u32;
    let mut v9645: u32 = ((v9644 as u64) << 1 as u64)
        as u32;
    let mut v9646: u32 = (v9645 as u64
        & 2401463520 as u64 as u64) as u32;
    let mut v9647: u32 = (v9644 as u64)
        .wrapping_add(1200731760 as u64 as u64) as u32;
    let mut v9648: u32 = (v9647 as u64).wrapping_sub(v9646 as u64)
        as u32;
    let mut v9649: u32 = (v9648 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9650: u32 = (v9649 as u64
        ^ 21039120 as u64 as u64) as u32;
    let mut v9651: u32 = ((v9650 as u64) << 1 as u64)
        as u32;
    let mut v9652: u32 = (v9651 as u64
        & 1367605536 as u64 as u64) as u32;
    let mut v9653: u32 = (v9650 as u64)
        .wrapping_add(4174041524 as u64 as u64) as u32;
    let mut v9654: u32 = (v9653 as u64).wrapping_sub(v9652 as u64)
        as u32;
    let mut v9655: u32 = (v9654 as u64
        ^ 3129658550 as u64 as u64) as u32;
    let mut v9656: u32 = ((v9655 as u64) << 1 as u64)
        as u32;
    let mut v9657: u32 = (v9656 as u64
        & 3339833220 as u64 as u64) as u32;
    let mut v9658: u32 = (v9655 as u64)
        .wrapping_add(1669916623 as u64 as u64) as u32;
    let mut v9659: u32 = (v9658 as u64).wrapping_sub(v9657 as u64)
        as u32;
    let mut v9660: u32 = (*s).v9532 as u32;
    let mut v9661: u32 = (v9660 as u64)
        .wrapping_add(134822033 as u64 as u64) as u32;
    let mut v9662: u32 = (((*s).v9534 as u64) << 2 as u64)
        as u32;
    let mut v9663: u32 = (((*s).v9534 as u64) << 3 as u64)
        as u32;
    let mut v9664: u32 = (v9663 as u64)
        .wrapping_add(400168520 as u64 as u64) as u32;
    let mut v9665: u32 = (v9664 as u64
        & 307384112 as u64 as u64) as u32;
    let mut v9666: u32 = (v9662 as u64)
        .wrapping_add(622211775 as u64 as u64) as u32;
    let mut v9667: u32 = (v9666 as u64).wrapping_sub(v9665 as u64)
        as u32;
    let mut v9668: u32 = (v9667 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9669: u32 = (v9668 as u64
        ^ 2713912848 as u64 as u64) as u32;
    let mut v9670: u32 = ((v9669 as u64) << 1 as u64)
        as u32;
    let mut v9671: u32 = (v9670 as u64
        & 1526877216 as u64 as u64) as u32;
    let mut v9672: u32 = (v9669 as u64)
        .wrapping_add(4255737621 as u64 as u64) as u32;
    let mut v9673: u32 = (v9672 as u64).wrapping_sub(v9671 as u64)
        as u32;
    let mut v9674: u32 = (v9673 as u64
        ^ 1571637009 as u64 as u64) as u32;
    let mut v9675: u32 = ((v9674 as u64) << 1 as u64)
        as u32;
    let mut v9676: u32 = (v9675 as u64
        & 746758792 as u64 as u64) as u32;
    let mut v9677: u32 = (v9674 as u64)
        .wrapping_add(374427975 as u64 as u64) as u32;
    let mut v9678: u32 = (v9677 as u64).wrapping_sub(v9676 as u64)
        as u32;
    let mut v9679: u32 = (v9661 as u64 ^ v9678 as u64) as u32;
    let mut v9680: u32 = (v9679 as u64
        ^ 513233347 as u64 as u64) as u32;
    let mut v9681: u32 = ((v9680 as u64) << 1 as u64)
        as u32;
    let mut v9682: u32 = (v9681 as u64
        & 2981932456 as u64 as u64) as u32;
    let mut v9683: u32 = (v9680 as u64)
        .wrapping_add(1490966228 as u64 as u64) as u32;
    let mut v9684: u32 = (v9683 as u64).wrapping_sub(v9682 as u64)
        as u32;
    let mut v9685: u64 = profile_read((*s).ctx, (*s).v685, 8 as u64);
    let mut v9686: u32 = v9685 as u32;
    let mut v9687: u64 = profile_read((*s).ctx, (*s).v4018, 4 as u64);
    let mut v9688: u32 = v9687 as u32;
    let mut v9689: u32 = (v9686 as u64).wrapping_sub(v9688 as u64)
        as u32;
    let mut v9690: u64 = v9689 as u64;
    profile_write((*s).ctx, (*s).v685, 8 as u64, v9690);
    let mut v9692: u64 = profile_read((*s).ctx, (*s).v1844, 4 as u64);
    let mut v9693: u64 = profile_read((*s).ctx, (*s).v9179, 4 as u64);
    let mut v9694: u64 = v9693 ^ v9692;
    let mut v9695: u64 = v9694 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v9179, 4 as u64, v9695);
    let mut v9697: u64 = profile_read((*s).ctx, (*s).v4824, 4 as u64);
    let mut v9698: u64 = profile_read((*s).ctx, (*s).v3407, 4 as u64);
    let mut v9699: u64 = v9698 ^ v9697;
    let mut v9700: u64 = profile_read((*s).ctx, (*s).v949, 4 as u64);
    let mut v9701: u64 = v9699 ^ v9700;
    let mut v9702: u64 = profile_read((*s).ctx, (*s).v527, 4 as u64);
    let mut v9703: u64 = v9701 ^ v9702;
    let mut v9704: u64 = profile_read((*s).ctx, (*s).v1281, 4 as u64);
    let mut v9705: u64 = v9703 ^ v9704;
    let mut v9706: u32 = v9705 as u32;
    let mut v9707: u64 = profile_read((*s).ctx, (*s).v1394, 8 as u64);
    let mut v9708: u64 = profile_read((*s).ctx, (*s).v1075, 4 as u64);
    let mut v9709: u64 = v9708 ^ v9707;
    let mut v9710: u32 = v9709 as u32;
    let mut v9711: u64 = v9709 & 4294967295 as u64 as u64;
    let mut v9712: u64 = profile_read((*s).ctx, (*s).v4818, 4 as u64);
    let mut v9713: u64 = profile_read((*s).ctx, (*s).v2716, 4 as u64);
    let mut v9714: u64 = v9713 ^ v9712;
    let mut v9715: u64 = profile_read((*s).ctx, (*s).v4009, 4 as u64);
    let mut v9716: u64 = v9714 ^ v9715;
    let mut v9717: u64 = profile_read((*s).ctx, (*s).v3264, 4 as u64);
    let mut v9718: u64 = v9716 ^ v9717;
    let mut v9719: u64 = v9718 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v4818, 4 as u64, v9719);
    let mut v9721: u64 = profile_read((*s).ctx, (*s).v3403, 8 as u64);
    let mut v9722: u32 = v9721 as u32;
    let mut v9723: u64 = profile_read((*s).ctx, (*s).v3279, 4 as u64);
    let mut v9724: u32 = v9723 as u32;
    let mut v9725: u32 = (v9722 as u64).wrapping_sub(v9724 as u64)
        as u32;
    let mut v9726: u64 = v9725 as u64;
    profile_write((*s).ctx, (*s).v3403, 8 as u64, v9726);
    let mut v9728: u64 = profile_read((*s).ctx, (*s).v1384, 8 as u64);
    let mut v9729: u32 = v9728 as u32;
    let mut v9730: u64 = profile_read((*s).ctx, (*s).v1066, 4 as u64);
    let mut v9731: u32 = v9730 as u32;
    let mut v9732: u32 = (v9729 as u64).wrapping_sub(v9731 as u64)
        as u32;
    let mut v9733: u64 = v9732 as u64;
    profile_write((*s).ctx, (*s).v1384, 8 as u64, v9733);
    let mut v9735: u64 = profile_read((*s).ctx, (*s).v671, 4 as u64);
    let mut v9736: u32 = v9735 as u32;
    let mut v9737: u64 = profile_read((*s).ctx, (*s).v8217, 4 as u64);
    let mut v9738: u32 = v9737 as u32;
    let mut v9739: u32 = (v9738 as u64).wrapping_sub(v9736 as u64)
        as u32;
    let mut v9740: u64 = v9739 as u64;
    profile_write((*s).ctx, (*s).v8217, 4 as u64, v9740);
    let mut v9742: u64 = profile_read((*s).ctx, (*s).v3566, 8 as u64);
    let mut v9743: u32 = v9742 as u32;
    let mut v9744: u64 = profile_read((*s).ctx, (*s).v2468, 4 as u64);
    let mut v9745: u32 = v9744 as u32;
    let mut v9746: u32 = (v9743 as u64).wrapping_sub(v9745 as u64)
        as u32;
    let mut v9747: u64 = v9746 as u64;
    profile_write((*s).ctx, (*s).v3566, 8 as u64, v9747);
    let mut v9749: u64 = profile_read((*s).ctx, (*s).v1189, 8 as u64);
    let mut v9750: u32 = v9749 as u32;
    let mut v9751: u64 = profile_read((*s).ctx, (*s).v1832, 4 as u64);
    let mut v9752: u32 = v9751 as u32;
    let mut v9753: u32 = (v9750 as u64).wrapping_sub(v9752 as u64)
        as u32;
    let mut v9754: u64 = v9753 as u64;
    profile_write((*s).ctx, (*s).v1189, 8 as u64, v9754);
    let mut v9756: u64 = profile_read((*s).ctx, (*s).v307, 8 as u64);
    let mut v9757: u32 = v9756 as u32;
    let mut v9758: u64 = profile_read((*s).ctx, (*s).v814, 4 as u64);
    let mut v9759: u32 = v9758 as u32;
    let mut v9760: u32 = (v9757 as u64).wrapping_sub(v9759 as u64)
        as u32;
    let mut v9761: u64 = profile_read((*s).ctx, (*s).v8304, 4 as u64);
    let mut v9762: u32 = v9761 as u32;
    let mut v9763: u32 = (v9760 as u64 ^ v9762 as u64) as u32;
    let mut v9764: u64 = v9763 as u64;
    profile_write((*s).ctx, (*s).v8304, 4 as u64, v9764);
    let mut v9766: u64 = profile_read((*s).ctx, (*s).v883, 8 as u64);
    let mut v9767: u32 = v9766 as u32;
    let mut v9768: u64 = profile_read((*s).ctx, (*s).v1113, 4 as u64);
    let mut v9769: u32 = v9768 as u32;
    let mut v9770: u32 = (v9767 as u64).wrapping_sub(v9769 as u64)
        as u32;
    let mut v9771: u64 = v9770 as u64;
    profile_write((*s).ctx, (*s).v883, 8 as u64, v9771);
    let mut v9773: u64 = profile_read((*s).ctx, (*s).v677, 4 as u64);
    let mut v9774: u32 = v9773 as u32;
    let mut v9775: u64 = profile_read((*s).ctx, (*s).v8419, 4 as u64);
    let mut v9776: u32 = v9775 as u32;
    let mut v9777: u32 = (v9776 as u64).wrapping_sub(v9774 as u64)
        as u32;
    let mut v9778: u64 = v9777 as u64;
    profile_write((*s).ctx, (*s).v8419, 4 as u64, v9778);
    let mut v9780: u64 = profile_read((*s).ctx, (*s).v2625, 8 as u64);
    let mut v9781: u32 = v9780 as u32;
    let mut v9782: u64 = profile_read((*s).ctx, (*s).v1071, 4 as u64);
    let mut v9783: u32 = v9782 as u32;
    let mut v9784: u32 = (v9781 as u64).wrapping_sub(v9783 as u64)
        as u32;
    let mut v9785: u64 = v9784 as u64;
    profile_write((*s).ctx, (*s).v2625, 8 as u64, v9785);
    let mut v9787: u64 = profile_read((*s).ctx, (*s).v745, 8 as u64);
    let mut v9788: u32 = v9787 as u32;
    let mut v9789: u64 = profile_read((*s).ctx, (*s).v1499, 4 as u64);
    let mut v9790: u32 = v9789 as u32;
    let mut v9791: u32 = (v9788 as u64).wrapping_sub(v9790 as u64)
        as u32;
    let mut v9792: u64 = v9791 as u64;
    profile_write((*s).ctx, (*s).v745, 8 as u64, v9792);
    let mut v9794: u64 = profile_read((*s).ctx, (*s).v4811, 4 as u64);
    let mut v9795: u64 = profile_read((*s).ctx, (*s).v3954, 4 as u64);
    let mut v9796: u64 = v9795 ^ v9794;
    let mut v9797: u64 = profile_read((*s).ctx, (*s).v4085, 4 as u64);
    let mut v9798: u64 = v9796 ^ v9797;
    let mut v9799: u64 = v9798 & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v4811, 4 as u64, v9799);
    let mut v9801: u64 = (*s)
        .v9532
        .wrapping_add(12481227757281732630 as u64 as u64);
    let mut v9802: u64 = v9801 >> 24 as u64;
    let mut v9803: u64 = v9801 >> 23 as u64;
    let mut v9804: u64 = v9802
        ^ 8646721609121118207 as u64 as u64;
    let mut v9805: u64 = v9804.wrapping_add((*s).v9533);
    let mut v9806: u64 = v9803
        & 1080162742270 as u64 as u64;
    let mut v9807: u64 = v9805.wrapping_add(v9806);
    let mut v9808: u64 = v9807
        .wrapping_add(2392636843563432527 as u64 as u64);
    let mut v9809: u64 = v9808 >> 13 as u64;
    let mut v9810: u64 = v9808 >> 12 as u64;
    let mut v9811: u64 = v9809
        ^ 14062617087815352866 as u64 as u64;
    let mut v9812: u64 = v9810
        & 4249096925412282 as u64 as u64;
    let mut v9813: u64 = v9811.wrapping_add(v9807);
    let mut v9814: u64 = v9813.wrapping_sub(v9812);
    let mut v9815: u64 = v9814
        .wrapping_add(6776763829457631277 as u64 as u64);
    let mut v9816: u64 = v9815 >> 5 as u64;
    let mut v9817: u64 = v9815 >> 4 as u64;
    let mut v9818: u64 = v9816
        ^ 18439313020072405987 as u64 as u64;
    let mut v9819: u64 = v9818.wrapping_add(v9814);
    let mut v9820: u64 = v9817
        & 1138059397332555718 as u64 as u64;
    let mut v9821: u64 = v9819.wrapping_add(v9820);
    let mut v9822: u64 = v9821
        .wrapping_add(14347179705025007116 as u64 as u64);
    let mut v9823: u64 = v9821
        .wrapping_add(914019238644600298 as u64 as u64);
    let mut v9824: u32 = v9822 as u32;
    let mut v9825: u32 = ((v9824 as u64) << 1 as u64)
        as u32;
    let mut v9826: u32 = (v9825 as u64)
        .wrapping_add(240843900 as u64 as u64) as u32;
    let mut v9827: u32 = (v9826 as u64
        & 436963748 as u64 as u64) as u32;
    let mut v9828: u32 = (v9825 as u64)
        .wrapping_add(3998940284 as u64 as u64) as u32;
    let mut v9829: u32 = (v9828 as u64
        & 2247724616 as u64 as u64) as u32;
    let mut v9830: u32 = (v9824 as u64)
        .wrapping_add(975848802 as u64 as u64) as u32;
    let mut v9831: u32 = (v9830 as u64).wrapping_sub(v9829 as u64)
        as u32;
    let mut v9832: u64 = v9831 as u64;
    profile_write((*s).ctx, (*s).v1287, 4 as u64, v9832);
    let mut v9834: u64 = v9823 >> 29 as u64;
    let mut v9835: u64 = v9834
        ^ 901357122527167117 as u64 as u64;
    let mut v9836: u64 = v9835.wrapping_add(v9822);
    let mut v9837: u32 = (v9824 as u64).wrapping_sub(v9827 as u64)
        as u32;
    let mut v9838: u32 = ((v9837 as u64) << 2 as u64)
        as u32;
    let mut v9839: u32 = (v9838 as u64)
        .wrapping_add(281873472 as u64 as u64) as u32;
    let mut v9840: u32 = (v9839 as u64
        ^ 873927496 as u64 as u64) as u32;
    let mut v9841: u32 = ((v9840 as u64) << 1 as u64)
        as u32;
    let mut v9842: u32 = (v9841 as u64
        & 3164223568 as u64 as u64) as u32;
    let mut v9843: u32 = (v9840 as u64)
        .wrapping_add(1582111785 as u64 as u64) as u32;
    let mut v9844: u32 = (v9843 as u64).wrapping_sub(v9842 as u64)
        as u32;
    let mut v9845: u32 = (v9844 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9846: u32 = (v9845 as u64
        ^ 2898470416 as u64 as u64) as u32;
    let mut v9847: u32 = ((v9846 as u64) << 1 as u64)
        as u32;
    let mut v9848: u32 = (v9847 as u64
        & 402784256 as u64 as u64) as u32;
    let mut v9849: u32 = (v9846 as u64)
        .wrapping_add(2350731311 as u64 as u64) as u32;
    let mut v9850: u32 = (v9849 as u64).wrapping_sub(v9848 as u64)
        as u32;
    let mut v9851: u32 = (v9850 as u64
        ^ 235891213 as u64 as u64) as u32;
    let mut v9852: u32 = ((v9851 as u64) << 1 as u64)
        as u32;
    let mut v9853: u32 = (v9852 as u64
        & 566779360 as u64 as u64) as u32;
    let mut v9854: u32 = (v9851 as u64)
        .wrapping_add(283438845 as u64 as u64) as u32;
    let mut v9855: u32 = (v9854 as u64).wrapping_sub(v9853 as u64)
        as u32;
    let mut v9856: u64 = v9855 as u64;
    profile_write((*s).ctx, (*s).v319, 4 as u64, v9856);
    let mut v9858: u64 = v9834 << 1 as u64;
    let mut v9859: u64 = v9858 & 8589933284 as u64 as u64;
    let mut v9860: u64 = v9836.wrapping_sub(v9859);
    let mut v9861: u64 = v9860
        .wrapping_add(4112226484801977681 as u64 as u64);
    let mut v9862: u64 = v9861 >> 9 as u64;
    let mut v9863: u64 = v9861 >> 8 as u64;
    let mut v9864: u64 = v9862
        ^ 33933402777321972 as u64 as u64;
    let mut v9865: u64 = v9864.wrapping_add(v9860);
    let mut v9866: u64 = v9863
        & 4190788483283990 as u64 as u64;
    let mut v9867: u64 = v9865.wrapping_sub(v9866);
    let mut v9868: u64 = v9867
        .wrapping_add(4078293082024655709 as u64 as u64);
    let mut v9869: u64 = v9868 >> 4 as u64;
    let mut v9870: u64 = v9868 >> 3 as u64;
    let mut v9871: u64 = v9869
        ^ 17726132360547336183 as u64 as u64;
    let mut v9872: u64 = v9870
        & 864619582889263086 as u64 as u64;
    let mut v9873: u64 = v9867
        .wrapping_add(7087599474493260326 as u64 as u64);
    let mut v9874: u64 = v9873.wrapping_add(v9871);
    let mut v9875: u64 = v9874.wrapping_add(v9872);
    let mut v9876: u64 = v9875 << 1 as u64;
    let mut v9877: u64 = v9876
        .wrapping_add(34296659814609536 as u64 as u64);
    let mut v9878: u64 = v9877
        & 122001205968354564 as u64 as u64;
    let mut v9879: u64 = v9875.wrapping_sub(v9878);
    let mut v9880: u64 = v9879
        .wrapping_add(16219049997387339714 as u64 as u64);
    let mut v9881: u32 = v9880 as u32;
    let mut v9882: u32 = ((v9881 as u64) << 2 as u64)
        as u32;
    profile_write((*s).ctx, (*s).v1844, 8 as u64, v9880);
    let mut v9884: u32 = (v9882 as u64
        ^ 2681436680 as u64 as u64) as u32;
    let mut v9885: u32 = ((v9884 as u64) << 1 as u64)
        as u32;
    let mut v9886: u32 = (v9885 as u64
        & 4197904888 as u64 as u64) as u32;
    let mut v9887: u32 = (v9884 as u64)
        .wrapping_add(2098952447 as u64 as u64) as u32;
    let mut v9888: u32 = (v9887 as u64).wrapping_sub(v9886 as u64)
        as u32;
    let mut v9889: u32 = (v9888 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9890: u32 = (v9889 as u64
        ^ 75632192 as u64 as u64) as u32;
    let mut v9891: u32 = ((v9890 as u64) << 1 as u64)
        as u32;
    let mut v9892: u32 = (v9891 as u64
        & 176440576 as u64 as u64) as u32;
    let mut v9893: u32 = (v9890 as u64)
        .wrapping_add(1162015630 as u64 as u64) as u32;
    let mut v9894: u32 = (v9893 as u64).wrapping_sub(v9892 as u64)
        as u32;
    let mut v9895: u32 = (v9894 as u64
        ^ 231372040 as u64 as u64) as u32;
    let mut v9896: u32 = ((v9895 as u64) << 1 as u64)
        as u32;
    let mut v9897: u32 = (v9896 as u64
        & 3021072392 as u64 as u64) as u32;
    let mut v9898: u32 = (v9895 as u64)
        .wrapping_add(1510536237 as u64 as u64) as u32;
    let mut v9899: u32 = (v9898 as u64).wrapping_sub(v9897 as u64)
        as u32;
    let mut v9900: u64 = v9899 as u64;
    profile_write((*s).ctx, (*s).v307, 4 as u64, v9900);
    let mut v9902: u64 = v9880 >> 29 as u64;
    let mut v9903: u64 = v9902
        ^ 5042146729565277505 as u64 as u64;
    let mut v9904: u64 = v9902 << 1 as u64;
    let mut v9905: u64 = v9904
        & 34355019612 as u64 as u64;
    let mut v9906: u64 = v9905
        ^ 30563001692 as u64 as u64;
    let mut v9907: u64 = v9880
        ^ 17428691267894506654 as u64 as u64;
    let mut v9908: u64 = v9907
        .wrapping_add(13404597346044739666 as u64 as u64);
    let mut v9909: u64 = v9908.wrapping_add(v9903);
    let mut v9910: u64 = v9909.wrapping_add(v9906);
    let mut v9911: u64 = v9910
        ^ 6850238364106073838 as u64 as u64;
    let mut v9912: u64 = v9910 << 1 as u64;
    let mut v9913: u64 = v9912
        & 13700476728212147676 as u64 as u64;
    let mut v9914: u64 = v9913.wrapping_add(v9911);
    let mut v9915: u64 = v9914
        .wrapping_add(11596505709603477778 as u64 as u64);
    let mut v9916: u64 = v9915 >> 9 as u64;
    let mut v9917: u64 = v9915 >> 8 as u64;
    let mut v9918: u64 = v9916
        ^ 17996101342135179250 as u64 as u64;
    let mut v9919: u64 = v9917
        & 35463259344318436 as u64 as u64;
    let mut v9920: u64 = v9918.wrapping_add(v9914);
    let mut v9921: u64 = v9920.wrapping_add(v9919);
    let mut v9922: u64 = v9921
        .wrapping_add(12047148441177850144 as u64 as u64);
    let mut v9923: u64 = v9922 >> 6 as u64;
    let mut v9924: u64 = v9922 >> 5 as u64;
    let mut v9925: u64 = v9923
        ^ 1063412496680879136 as u64 as u64;
    let mut v9926: u64 = v9924
        & 179018015851935678 as u64 as u64;
    let mut v9927: u64 = v9921
        .wrapping_add(10983735944496971008 as u64 as u64);
    let mut v9928: u64 = v9927.wrapping_add(v9925);
    let mut v9929: u64 = v9928.wrapping_sub(v9926);
    let mut v9930: u64 = v9929 << 1 as u64;
    let mut v9931: u64 = v9930
        & 116744109996919114 as u64 as u64;
    let mut v9932: u64 = v9929.wrapping_sub(v9931);
    let mut v9933: u64 = v9932
        .wrapping_add(58372054998459557 as u64 as u64);
    let mut v9934: u32 = v9933 as u32;
    let mut v9935: u32 = ((v9934 as u64) << 2 as u64)
        as u32;
    let mut v9936: u32 = (v9935 as u64
        ^ 2348323476 as u64 as u64) as u32;
    let mut v9937: u32 = ((v9936 as u64) << 1 as u64)
        as u32;
    let mut v9938: u32 = (v9937 as u64
        & 1272695128 as u64 as u64) as u32;
    let mut v9939: u32 = (v9936 as u64)
        .wrapping_add(636347564 as u64 as u64) as u32;
    let mut v9940: u32 = (v9939 as u64).wrapping_sub(v9938 as u64)
        as u32;
    let mut v9941: u32 = (v9940 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9942: u32 = (v9941 as u64
        ^ 2755800592 as u64 as u64) as u32;
    let mut v9943: u32 = ((v9942 as u64) << 1 as u64)
        as u32;
    let mut v9944: u32 = (v9943 as u64
        & 1325549984 as u64 as u64) as u32;
    let mut v9945: u32 = (v9942 as u64)
        .wrapping_add(3886134744 as u64 as u64) as u32;
    let mut v9946: u32 = (v9945 as u64).wrapping_sub(v9944 as u64)
        as u32;
    let mut v9947: u32 = (v9946 as u64
        ^ 1731295226 as u64 as u64) as u32;
    let mut v9948: u32 = ((v9947 as u64) << 1 as u64)
        as u32;
    let mut v9949: u32 = (v9948 as u64
        & 1179920292 as u64 as u64) as u32;
    let mut v9950: u32 = (v9947 as u64)
        .wrapping_add(589960150 as u64 as u64) as u32;
    let mut v9951: u32 = (v9950 as u64).wrapping_sub(v9949 as u64)
        as u32;
    let mut v9952: u32 = (v9951 as u64 ^ v9934 as u64) as u32;
    let mut v9953: u64 = v9952 as u64;
    profile_write((*s).ctx, (*s).v671, 4 as u64, v9953);
    let mut v9955: u64 = v9933
        ^ 58372054998459557 as u64 as u64;
    let mut v9956: u64 = v9955
        .wrapping_add(15353462936030210587 as u64 as u64);
    let mut v9957: u64 = v9956
        ^ 9185055085195902807 as u64 as u64;
    let mut v9958: u64 = v9956 << 1 as u64;
    let mut v9959: u64 = v9958
        & 18370110170391805614 as u64 as u64;
    let mut v9960: u64 = v9959.wrapping_add(v9957);
    let mut v9961: u64 = v9960
        .wrapping_add(9261688988513648809 as u64 as u64);
    let mut v9962: u64 = v9961 >> 25 as u64;
    let mut v9963: u64 = v9961 >> 24 as u64;
    let mut v9964: u64 = v9962
        ^ 2462062179973665124 as u64 as u64;
    let mut v9965: u64 = v9963
        & 1081652141366 as u64 as u64;
    let mut v9966: u64 = v9964.wrapping_add(v9960);
    let mut v9967: u64 = v9966.wrapping_sub(v9965);
    let mut v9968: u64 = v9967
        .wrapping_add(6799626808539983685 as u64 as u64);
    let mut v9969: u64 = v9968 >> 14 as u64;
    let mut v9970: u64 = v9968 >> 13 as u64;
    let mut v9971: u64 = v9969
        ^ 9207851323200877535 as u64 as u64;
    let mut v9972: u64 = v9971.wrapping_add(v9967);
    let mut v9973: u64 = v9970
        & 483770083796926 as u64 as u64;
    let mut v9974: u64 = v9972.wrapping_add(v9973);
    let mut v9975: u64 = v9974
        .wrapping_add(16038519559048657766 as u64 as u64);
    let mut v9976: u64 = v9975 >> 8 as u64;
    let mut v9977: u64 = v9975 >> 7 as u64;
    let mut v9978: u64 = v9976
        ^ 72624143075328 as u64 as u64;
    let mut v9979: u64 = v9977
        & 143969939789705214 as u64 as u64;
    let mut v9980: u64 = v9974
        .wrapping_add(16038446934905582438 as u64 as u64);
    let mut v9981: u64 = v9980.wrapping_add(v9978);
    let mut v9982: u64 = v9981.wrapping_sub(v9979);
    let mut v9983: u64 = v9982 << 1 as u64;
    let mut v9984: u64 = v9983
        & 16423487806717084242 as u64 as u64;
    let mut v9985: u64 = v9982.wrapping_sub(v9984);
    let mut v9986: u64 = v9985
        .wrapping_add(8211743903358542121 as u64 as u64);
    let mut v9987: u32 = v9986 as u32;
    let mut v9988: u32 = ((v9987 as u64) << 2 as u64)
        as u32;
    let mut v9989: u32 = (v9988 as u64
        ^ 682198180 as u64 as u64) as u32;
    let mut v9990: u32 = ((v9989 as u64) << 1 as u64)
        as u32;
    let mut v9991: u32 = (v9990 as u64
        & 583828176 as u64 as u64) as u32;
    let mut v9992: u32 = (v9989 as u64)
        .wrapping_add(2439397736 as u64 as u64) as u32;
    let mut v9993: u32 = (v9992 as u64).wrapping_sub(v9991 as u64)
        as u32;
    let mut v9994: u32 = (v9993 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v9995: u32 = (v9994 as u64
        ^ 2697004112 as u64 as u64) as u32;
    let mut v9996: u64 = v9995 as u64;
    let mut v9997: u32 = ((v9995 as u64) << 1 as u64)
        as u32;
    let mut v9998: u32 = (v9997 as u64
        & 252051872 as u64 as u64) as u32;
    let mut v9999: u64 = v9998 as u64;
    let mut v10000: u64 = v9996
        .wrapping_add(6821328715232510204 as u64 as u64);
    let mut v10001: u64 = v10000.wrapping_sub(v9999);
    let mut v10002: u64 = v10001
        ^ 4083127485053158877 as u64 as u64;
    let mut v10003: u64 = v10002 << 1 as u64;
    let mut v10004: u64 = v10003
        & 2433167746 as u64 as u64;
    let mut v10005: u64 = v10002
        .wrapping_add(3365116099 as u64 as u64);
    let mut v10006: u64 = v10005.wrapping_sub(v10004);
    let mut v10007: u64 = v10006 ^ v9986;
    profile_write((*s).ctx, (*s).v949, 8 as u64, v10007);
    let mut v10009: u64 = v9986
        ^ 8211743903358542121 as u64 as u64;
    let mut v10010: u64 = v10009
        .wrapping_add(11333962794774213284 as u64 as u64);
    let mut v10011: u64 = v10010
        ^ 17653969682769083807 as u64 as u64;
    let mut v10012: u64 = v10010 << 1 as u64;
    let mut v10013: u64 = v10012
        & 16861195291828615998 as u64 as u64;
    let mut v10014: u64 = v10013.wrapping_add(v10011);
    let mut v10015: u64 = v10014
        .wrapping_add(792774390940467809 as u64 as u64);
    let mut v10016: u64 = v10015 >> 31 as u64;
    let mut v10017: u64 = v10016
        ^ 13825728611811588826 as u64 as u64;
    let mut v10018: u64 = v10016 << 1 as u64;
    let mut v10019: u64 = v10018
        & 14360769972 as u64 as u64;
    let mut v10020: u64 = v10017.wrapping_add(v10014);
    let mut v10021: u64 = v10020.wrapping_add(v10019);
    let mut v10022: u64 = v10021
        .wrapping_add(5413789852838430599 as u64 as u64);
    let mut v10023: u64 = v10022 >> 13 as u64;
    let mut v10024: u64 = v10022 >> 12 as u64;
    let mut v10025: u64 = v10023
        ^ 13802969681372294894 as u64 as u64;
    let mut v10026: u64 = v10024
        & 3377246590819804 as u64 as u64;
    let mut v10027: u64 = v10025.wrapping_add(v10021);
    let mut v10028: u64 = v10027.wrapping_add(v10026);
    let mut v10029: u64 = v10028
        .wrapping_add(10057564245175687321 as u64 as u64);
    let mut v10030: u64 = v10029
        & 12101135292072718318 as u64 as u64;
    let mut v10031: u64 = v10029 >> 1 as u64;
    let mut v10032: u64 = v10031
        ^ 6050567646036359159 as u64 as u64;
    let mut v10033: u64 = v10030.wrapping_add(v10028);
    let mut v10034: u64 = v10033.wrapping_add(v10032);
    let mut v10035: u64 = v10034
        .wrapping_add(16166796694423502214 as u64 as u64);
    let mut v10036: u64 = v10035 >> 24 as u64;
    let mut v10037: u64 = v10035 >> 23 as u64;
    let mut v10038: u64 = v10036
        ^ 18432382965248861311 as u64 as u64;
    let mut v10039: u64 = v10037
        & 1424842639614 as u64 as u64;
    let mut v10040: u64 = v10038.wrapping_add(v10034);
    let mut v10041: u64 = v10040.wrapping_add(v10039);
    let mut v10042: u32 = v10034 as u32;
    let mut v10043: u32 = ((v10042 as u64) << 1 as u64)
        as u32;
    let mut v10044: u32 = (v10043 as u64)
        .wrapping_add(399229252 as u64 as u64) as u32;
    let mut v10045: u32 = (v10044 as u64
        & 569380516 as u64 as u64) as u32;
    let mut v10046: u32 = (v10042 as u64)
        .wrapping_add(1558046708 as u64 as u64) as u32;
    let mut v10047: u32 = (v10046 as u64).wrapping_sub(v10045 as u64)
        as u32;
    let mut v10048: u64 = v10047 as u64;
    profile_write((*s).ctx, (*s).v1394, 4 as u64, v10048);
    let mut v10050: u32 = (v10044 as u64
        & 403888104 as u64 as u64) as u32;
    let mut v10051: u32 = (v10042 as u64).wrapping_sub(v10050 as u64)
        as u32;
    let mut v10052: u32 = ((v10051 as u64) << 2 as u64)
        as u32;
    let mut v10053: u32 = (v10052 as u64)
        .wrapping_add(1606234712 as u64 as u64) as u32;
    let mut v10054: u32 = (v10053 as u64
        ^ 807776208 as u64 as u64) as u32;
    let mut v10055: u32 = ((v10054 as u64) << 1 as u64)
        as u32;
    let mut v10056: u32 = (v10055 as u64
        & 1074694496 as u64 as u64) as u32;
    let mut v10057: u32 = (v10054 as u64)
        .wrapping_add(537347248 as u64 as u64) as u32;
    let mut v10058: u32 = (v10057 as u64).wrapping_sub(v10056 as u64)
        as u32;
    let mut v10059: u32 = (v10058 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v10060: u32 = (v10059 as u64
        ^ 2340497616 as u64 as u64) as u32;
    let mut v10061: u32 = ((v10060 as u64) << 1 as u64)
        as u32;
    let mut v10062: u32 = (v10061 as u64
        & 42096000 as u64 as u64) as u32;
    let mut v10063: u32 = (v10060 as u64)
        .wrapping_add(23198414 as u64 as u64) as u32;
    let mut v10064: u32 = (v10063 as u64).wrapping_sub(v10062 as u64)
        as u32;
    let mut v10065: u64 = v10041
        .wrapping_add(16181157802884192519 as u64 as u64);
    let mut v10066: u64 = v10065 >> 12 as u64;
    let mut v10067: u64 = v10065 >> 11 as u64;
    let mut v10068: u64 = v10066
        ^ 6184002832601930958 as u64 as u64;
    let mut v10069: u64 = v10067
        & 1121088444479900 as u64 as u64;
    let mut v10070: u64 = v10068.wrapping_add(v10041);
    let mut v10071: u64 = v10070.wrapping_add(v10069);
    let mut v10072: u64 = v10071
        .wrapping_add(9997154970282261561 as u64 as u64);
    let mut v10073: u64 = v10072 >> 3 as u64;
    let mut v10074: u64 = v10072 >> 2 as u64;
    let mut v10075: u64 = v10073
        ^ 9297699439610143745 as u64 as u64;
    let mut v10076: u64 = v10074
        & 4463031212916652028 as u64 as u64;
    let mut v10077: u64 = v10071
        .wrapping_add(699455530672117816 as u64 as u64);
    let mut v10078: u64 = v10077.wrapping_add(v10075);
    let mut v10079: u64 = v10078.wrapping_sub(v10076);
    let mut v10080: u64 = v10079 << 1 as u64;
    let mut v10081: u64 = v10080
        & 1187545439098693304 as u64 as u64;
    let mut v10082: u64 = v10079.wrapping_sub(v10081);
    let mut v10083: u8 = ((v10079 == v10081) as i32 as u8
        as i32 & 1 as i32) as u8;
    let mut v10084: u64 = profile_read((*s).ctx, (*s).v2764, 4 as u64);
    let mut v10085: u32 = v10084 as u32;
    let mut v10086: u32 = (v10085 as u64 >> 1 as u64)
        as u32;
    let mut v10087: u64 = v10086 as u64;
    profile_write((*s).ctx, (*s).v814, 4 as u64, v10087);
    let mut v10089: u32 = (v9706 as u64
        ^ 1647296241 as u64 as u64) as u32;
    let mut v10090: u64 = v10089 as u64;
    profile_write((*s).ctx, (*s).v4824, 4 as u64, v10090);
    let mut v10092: u32 = (v10064 as u64
        ^ 6422212 as u64 as u64) as u32;
    let mut v10093: u64 = v10092 as u64;
    profile_write((*s).ctx, (*s).v3407, 8 as u64, v10093);
    let mut v10095: u32 = ((v10092 as u64) << 1 as u64)
        as u32;
    let mut v10096: u32 = (v10095 as u64
        & 976726324 as u64 as u64) as u32;
    let mut v10097: u64 = v10096 as u64;
    profile_write((*s).ctx, (*s).v2716, 4 as u64, v10097);
    let mut v10099: u64 = v10082
        .wrapping_add(593772719549346652 as u64 as u64);
    let mut v10100: u64 = v10099
        ^ 593772719549346652 as u64 as u64;
    let mut v10101: u64 = v10099
        ^ 593772719347156759 as u64 as u64;
    let mut v10102: u64 = if v10083 as i32 != 0 {
        737201076 as u64
    } else {
        v10101
    };
    let mut v10103: u64 = v10102 & v10100;
    let mut v10104: u64 = v10103 << 1 as u64;
    let mut v10105: u64 = v10104
        & 1548356816364515406 as u64 as u64;
    let mut v10106: u64 = v10103.wrapping_sub(v10105);
    let mut v10107: u64 = v10106 << 2 as u64;
    let mut v10108: u64 = v10107
        .wrapping_add(3096713632729030812 as u64 as u64);
    let mut v10109: u64 = v10108
        ^ 3096713632729030812 as u64 as u64;
    let mut v10110: u64 = v10109 << 1 as u64;
    let mut v10111: u64 = v10110
        & 3567987456 as u64 as u64;
    let mut v10112: u64 = v10109
        .wrapping_add(1783993728 as u64 as u64);
    let mut v10113: u64 = v10112.wrapping_sub(v10111);
    let mut v10114: u64 = v10113 ^ v10099;
    profile_write((*s).ctx, (*s).v1499, 8 as u64, v10114);
    let mut v10116: u64 = v10100
        .wrapping_add(7880539878329850707 as u64 as u64);
    let mut v10117: u64 = v10116
        ^ 12520002494101126911 as u64 as u64;
    let mut v10118: u64 = v10116 << 1 as u64;
    let mut v10119: u64 = v10118
        & 6593260914492702206 as u64 as u64;
    let mut v10120: u64 = v10119.wrapping_add(v10117);
    let mut v10121: u64 = v10120
        .wrapping_add(5926741579608424705 as u64 as u64);
    let mut v10122: u64 = v10121 >> 29 as u64;
    let mut v10123: u64 = v10121 >> 28 as u64;
    let mut v10124: u64 = v10122
        ^ 17301225963989861384 as u64 as u64;
    let mut v10125: u64 = v10123
        & 58439038958 as u64 as u64;
    let mut v10126: u64 = v10124.wrapping_add(v10120);
    let mut v10127: u64 = v10126.wrapping_sub(v10125);
    let mut v10128: u64 = v10127
        .wrapping_add(7072259689328114937 as u64 as u64);
    let mut v10129: u64 = v10128 >> 12 as u64;
    let mut v10130: u64 = v10128 >> 11 as u64;
    let mut v10131: u64 = v10129
        ^ 369810621934735392 as u64 as u64;
    let mut v10132: u64 = v10131.wrapping_add(v10127);
    let mut v10133: u64 = v10130
        & 7976294274031550 as u64 as u64;
    let mut v10134: u64 = v10132.wrapping_sub(v10133);
    let mut v10135: u64 = v10134
        .wrapping_add(6702449067393379545 as u64 as u64);
    let mut v10136: u64 = v10135 >> 2 as u64;
    let mut v10137: u64 = v10135 >> 1 as u64;
    let mut v10138: u64 = v10136
        ^ 13829837505134002042 as u64 as u64;
    let mut v10139: u64 = v10137
        & 9212930936558452468 as u64 as u64;
    let mut v10140: u64 = v10134
        .wrapping_add(7437862593304602114 as u64 as u64);
    let mut v10141: u64 = v10140.wrapping_add(v10138);
    let mut v10142: u64 = v10141.wrapping_add(v10139);
    let mut v10143: u64 = v10142 << 1 as u64;
    let mut v10144: u64 = v10143
        .wrapping_add(7762986085328654010 as u64 as u64);
    let mut v10145: u64 = v10144
        & 13270767876111013350 as u64 as u64;
    let mut v10146: u64 = v10142.wrapping_sub(v10145);
    let mut v10147: u64 = v10146
        .wrapping_add(10516876980719833680 as u64 as u64);
    let mut v10148: u32 = v10147 as u32;
    let mut v10149: u32 = ((v10148 as u64) << 2 as u64)
        as u32;
    let mut v10150: u32 = (v10149 as u64
        ^ 3230018508 as u64 as u64) as u32;
    let mut v10151: u32 = ((v10150 as u64) << 1 as u64)
        as u32;
    let mut v10152: u32 = (v10151 as u64
        & 2779652464 as u64 as u64) as u32;
    let mut v10153: u32 = (v10150 as u64)
        .wrapping_add(3537309882 as u64 as u64) as u32;
    let mut v10154: u32 = (v10153 as u64).wrapping_sub(v10152 as u64)
        as u32;
    let mut v10155: u32 = (v10154 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v10156: u32 = (v10155 as u64
        ^ 2789418176 as u64 as u64) as u32;
    let mut v10157: u64 = v10156 as u64;
    let mut v10158: u32 = ((v10156 as u64) << 1 as u64)
        as u32;
    let mut v10159: u32 = (v10158 as u64
        & 1116084480 as u64 as u64) as u32;
    let mut v10160: u64 = v10159 as u64;
    let mut v10161: u64 = v10157
        .wrapping_add(6435263391146941603 as u64 as u64);
    let mut v10162: u64 = v10161.wrapping_sub(v10160);
    let mut v10163: u64 = v10162
        ^ 2053269749816821939 as u64 as u64;
    let mut v10164: u64 = v10163
        .wrapping_add(4294967296 as u64 as u64);
    let mut v10165: u64 = v10163 << 1 as u64;
    let mut v10166: u64 = v10165
        & 3644968608 as u64 as u64;
    let mut v10167: u64 = v10164.wrapping_sub(v10166);
    profile_write((*s).ctx, (*s).v677, 8 as u64, v10167);
    let mut v10169: u64 = v10147 >> 29 as u64;
    let mut v10170: u64 = v10147 >> 28 as u64;
    let mut v10171: u64 = v10169
        ^ 6480327864669556419 as u64 as u64;
    let mut v10172: u64 = v10170
        & 27242004468 as u64 as u64;
    profile_write((*s).ctx, (*s).v1071, 8 as u64, v10147);
    let mut v10174: u64 = v10147
        ^ 2255676860130752454 as u64 as u64;
    let mut v10175: u64 = v10172
        ^ 1419534960 as u64 as u64;
    let mut v10176: u64 = v10174
        .wrapping_add(11966416211821985798 as u64 as u64);
    let mut v10177: u64 = v10176.wrapping_add(v10171);
    let mut v10178: u64 = v10177.wrapping_add(v10175);
    let mut v10179: u64 = v10178
        ^ 18012655756623903611 as u64 as u64;
    let mut v10180: u64 = v10178 << 1 as u64;
    let mut v10181: u64 = v10180
        & 17578567439538255606 as u64 as u64;
    let mut v10182: u64 = v10181.wrapping_add(v10179);
    let mut v10183: u64 = v10182
        .wrapping_add(434088317085648005 as u64 as u64);
    let mut v10184: u64 = v10183 >> 8 as u64;
    let mut v10185: u64 = v10183 >> 7 as u64;
    let mut v10186: u64 = v10184
        ^ 216192306234020386 as u64 as u64;
    let mut v10187: u64 = v10185
        & 144076139835382714 as u64 as u64;
    let mut v10188: u64 = v10186.wrapping_add(v10182);
    let mut v10189: u64 = v10188.wrapping_sub(v10187);
    let mut v10190: u64 = v10189
        .wrapping_add(217896010851627619 as u64 as u64);
    let mut v10191: u64 = v10190
        & 4034380823674965968 as u64 as u64;
    let mut v10192: u64 = v10190 >> 1 as u64;
    let mut v10193: u64 = v10192
        ^ 16429553661872068631 as u64 as u64;
    let mut v10194: u64 = v10189
        .wrapping_add(2235086422689110604 as u64 as u64);
    let mut v10195: u64 = v10194.wrapping_sub(v10191);
    let mut v10196: u64 = v10195.wrapping_add(v10193);
    let mut v10197: u64 = v10196 << 1 as u64;
    let mut v10198: u64 = v10197
        & 796544016253143008 as u64 as u64;
    let mut v10199: u64 = v10196.wrapping_sub(v10198);
    let mut v10200: u64 = v10199
        .wrapping_add(398272008126571504 as u64 as u64);
    let mut v10201: u32 = v10200 as u32;
    let mut v10202: u32 = ((v10201 as u64) << 2 as u64)
        as u32;
    let mut v10203: u32 = (v10202 as u64
        ^ 24547264 as u64 as u64) as u32;
    let mut v10204: u32 = ((v10203 as u64) << 1 as u64)
        as u32;
    let mut v10205: u32 = (v10204 as u64
        & 2589580432 as u64 as u64) as u32;
    let mut v10206: u32 = (v10203 as u64)
        .wrapping_add(1294790216 as u64 as u64) as u32;
    let mut v10207: u32 = (v10206 as u64).wrapping_sub(v10205 as u64)
        as u32;
    let mut v10208: u32 = (v10207 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v10209: u32 = (v10208 as u64
        ^ 658647616 as u64 as u64) as u32;
    let mut v10210: u64 = v10209 as u64;
    let mut v10211: u32 = ((v10209 as u64) << 1 as u64)
        as u32;
    let mut v10212: u32 = (v10211 as u64
        & 1317277824 as u64 as u64) as u32;
    let mut v10213: u64 = v10212 as u64;
    let mut v10214: u64 = v10210
        .wrapping_add(3386080936462446 as u64 as u64);
    let mut v10215: u64 = v10214.wrapping_sub(v10213);
    let mut v10216: u64 = v10215
        ^ 1202571098639456 as u64 as u64;
    let mut v10217: u64 = v10216 << 1 as u64;
    let mut v10218: u64 = v10217
        & 3687303460 as u64 as u64;
    let mut v10219: u64 = v10216
        .wrapping_add(1843651731 as u64 as u64);
    let mut v10220: u64 = v10219.wrapping_sub(v10218);
    (*s).v10221 = (*s)
        .v7
        .wrapping_add(18446744073709550088 as u64 as u64);
    profile_write((*s).ctx, (*s).v10221, 8 as u64, v10220);
    let mut v10223: u64 = v10200 >> 25 as u64;
    let mut v10224: u64 = v10200 >> 24 as u64;
    let mut v10225: u64 = v10223
        ^ 18764636827652863 as u64 as u64;
    let mut v10226: u64 = v10224
        & 927226035190 as u64 as u64;
    let mut v10227: u64 = v10226
        ^ 18446743503000952329 as u64 as u64;
    profile_write((*s).ctx, (*s).v1113, 8 as u64, v10200);
    let mut v10229: u64 = v10200
        ^ 9578561167751960370 as u64 as u64;
    let mut v10230: u64 = v10229
        .wrapping_add(18427979722127130109 as u64 as u64);
    let mut v10231: u64 = v10230.wrapping_add(v10225);
    let mut v10232: u64 = v10231.wrapping_add(v10227);
    let mut v10233: u64 = v10232
        ^ 9223103755950480671 as u64 as u64;
    let mut v10234: u64 = v10232 << 1 as u64;
    let mut v10235: u64 = v10234
        & 18446207511900961342 as u64 as u64;
    let mut v10236: u64 = v10235.wrapping_add(v10233);
    let mut v10237: u64 = v10236
        .wrapping_add(9223640317759070945 as u64 as u64);
    let mut v10238: u64 = v10237 >> 15 as u64;
    let mut v10239: u64 = v10237 >> 14 as u64;
    let mut v10240: u64 = v10238
        ^ 13670675554171149732 as u64 as u64;
    let mut v10241: u64 = v10239
        & 1123670482860872 as u64 as u64;
    let mut v10242: u64 = v10240.wrapping_add(v10236);
    let mut v10243: u64 = v10242.wrapping_add(v10241);
    let mut v10244: u64 = v10243
        .wrapping_add(13999708837297472829 as u64 as u64);
    let mut v10245: u64 = v10244 >> 7 as u64;
    let mut v10246: u64 = v10244 >> 6 as u64;
    let mut v10247: u64 = v10245
        ^ 9040694639484320607 as u64 as u64;
    let mut v10248: u64 = v10246
        & 211105957562513086 as u64 as u64;
    let mut v10249: u64 = v10247.wrapping_add(v10243);
    let mut v10250: u64 = v10249.wrapping_add(v10248);
    let mut v10251: u64 = v10250
        .wrapping_add(4959014197813152222 as u64 as u64);
    let mut v10252: u32 = v10250 as u32;
    let mut v10253: u32 = (v10252 as u64)
        .wrapping_add(12945886 as u64 as u64) as u32;
    let mut v10254: u128 = v10251 as u128;
    let mut v10255: u128 = v10253 as u128;
    let mut v10256: u128 = v10255
        << ((0 as u64 as u128) << 64 as i32
            | 64 as u128);
    let mut v10257: u128 = v10256 | v10254;
    let mut v10258: u128 = v10257
        >> ((0 as u64 as u128) << 64 as i32
            | 27 as u128);
    let mut v10259: u64 = v10258 as u64;
    let mut v10260: u32 = (v10252 as u64)
        .wrapping_add(2428864990 as u64 as u64) as u32;
    let mut v10261: u32 = (v10260 as u64
        & 2884684724 as u64 as u64) as u32;
    let mut v10262: u64 = v10261 as u64;
    let mut v10263: u64 = if 39 as u64
        & 63 as u64 == 0 as u64
    {
        v10262
    } else {
        v10262 << (39 as u64 & 63 as u64)
            | v10262
                >> (64 as u64)
                    .wrapping_sub(
                        39 as u64 & 63 as u64,
                    )
    };
    let mut v10264: u64 = v10263 ^ v10259;
    (*s).v10265 = profile_read((*s).ctx, (*s).v710, 4 as u64);
    let mut v10266: u32 = (*s).v10265 as u32;
    let mut v10267: u64 = profile_read((*s).ctx, (*s).v5748, 8 as u64);
    let mut v10268: u64 = profile_read((*s).ctx, (*s).v1870, 4 as u64);
    let mut v10269: u64 = (*s).v10265 ^ v10268;
    let mut v10270: u64 = v10269 ^ v10267;
    let mut v10271: u32 = v10270 as u32;
    let mut v10272: u32 = v10264 as u32;
    let mut v10273: u32 = ((v10272 as u64) << 27 as u64)
        as u32;
    let mut v10274: u32 = (v10273 as u64
        ^ 939524096 as u64 as u64) as u32;
    let mut v10275: u32 = ((v10274 as u64) << 1 as u64)
        as u32;
    let mut v10276: u32 = (v10275 as u64
        & 3489660928 as u64 as u64) as u32;
    let mut v10277: u32 = (v10274 as u64)
        .wrapping_add(1856181519 as u64 as u64) as u32;
    let mut v10278: u32 = (v10277 as u64).wrapping_sub(v10276 as u64)
        as u32;
    let mut v10279: u64 = v10264 >> 37 as u64;
    let mut v10280: u32 = (v10278 as u64
        ^ 1856181519 as u64 as u64) as u32;
    let mut v10281: u32 = v10279 as u32;
    let mut v10282: u32 = (v10280 as u64 | v10281 as u64) as u32;
    let mut v10283: u32 = (v10282 as u64
        ^ 32538713 as u64 as u64) as u32;
    let mut v10284: u64 = v10283 as u64;
    let mut v10285: u32 = ((v10271 as u64) << 2 as u64)
        as u32;
    let mut v10286: u32 = (v10285 as u64
        ^ 3882509196 as u64 as u64) as u32;
    let mut v10287: u32 = ((v10286 as u64) << 1 as u64)
        as u32;
    let mut v10288: u32 = (v10287 as u64
        & 1864052832 as u64 as u64) as u32;
    let mut v10289: u32 = (v10286 as u64)
        .wrapping_add(932026419 as u64 as u64) as u32;
    let mut v10290: u32 = (v10289 as u64).wrapping_sub(v10288 as u64)
        as u32;
    let mut v10291: u32 = (v10290 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v10292: u32 = (v10291 as u64
        ^ 33688064 as u64 as u64) as u32;
    let mut v10293: u32 = ((v10292 as u64) << 1 as u64)
        as u32;
    let mut v10294: u32 = (v10293 as u64
        & 25562240 as u64 as u64) as u32;
    let mut v10295: u32 = (v10292 as u64)
        .wrapping_add(12818251 as u64 as u64) as u32;
    let mut v10296: u32 = (v10295 as u64).wrapping_sub(v10294 as u64)
        as u32;
    let mut v10297: u32 = (v10296 as u64
        ^ 21206859 as u64 as u64) as u32;
    let mut v10298: u32 = ((v10297 as u64) << 1 as u64)
        as u32;
    let mut v10299: u32 = (v10298 as u64
        & 1334750624 as u64 as u64) as u32;
    let mut v10300: u32 = (v10297 as u64)
        .wrapping_add(667375350 as u64 as u64) as u32;
    let mut v10301: u32 = (v10300 as u64).wrapping_sub(v10299 as u64)
        as u32;
    let mut v10302: u32 = v10267 as u32;
    let mut v10303: u32 = ((v10302 as u64) << 2 as u64)
        as u32;
    let mut v10304: u32 = (v10303 as u64
        ^ 723006776 as u64 as u64) as u32;
    let mut v10305: u32 = ((v10304 as u64) << 1 as u64)
        as u32;
    let mut v10306: u32 = (v10305 as u64
        & 575070688 as u64 as u64) as u32;
    let mut v10307: u32 = (v10304 as u64)
        .wrapping_add(287535347 as u64 as u64) as u32;
    let mut v10308: u32 = (v10307 as u64).wrapping_sub(v10306 as u64)
        as u32;
    let mut v10309: u32 = (v10308 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v10310: u32 = (v10309 as u64
        ^ 671154368 as u64 as u64) as u32;
    let mut v10311: u32 = ((v10310 as u64) << 1 as u64)
        as u32;
    let mut v10312: u32 = (v10311 as u64
        & 1442859040 as u64 as u64) as u32;
    let mut v10313: u32 = (v10310 as u64)
        .wrapping_add(725153042 as u64 as u64) as u32;
    let mut v10314: u32 = (v10313 as u64).wrapping_sub(v10312 as u64)
        as u32;
    let mut v10315: u32 = (v10314 as u64
        ^ 171496450 as u64 as u64) as u32;
    let mut v10316: u32 = ((v10315 as u64) << 1 as u64)
        as u32;
    let mut v10317: u32 = (v10316 as u64
        & 3196613536 as u64 as u64) as u32;
    let mut v10318: u32 = (v10315 as u64)
        .wrapping_add(1600403933 as u64 as u64) as u32;
    let mut v10319: u32 = (v10318 as u64).wrapping_sub(v10317 as u64)
        as u32;
    let mut v10320: u32 = ((v9710 as u64) << 2 as u64)
        as u32;
    let mut v10321: u32 = (v10320 as u64
        ^ 634163400 as u64 as u64) as u32;
    let mut v10322: u32 = ((v10321 as u64) << 1 as u64)
        as u32;
    let mut v10323: u32 = (v10322 as u64
        & 2141717032 as u64 as u64) as u32;
    let mut v10324: u32 = (v10321 as u64)
        .wrapping_add(1070858518 as u64 as u64) as u32;
    let mut v10325: u32 = (v10324 as u64).wrapping_sub(v10323 as u64)
        as u32;
    let mut v10326: u32 = (v10325 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v10327: u32 = (v10326 as u64
        ^ 2923569792 as u64 as u64) as u32;
    let mut v10328: u32 = ((v10327 as u64) << 1 as u64)
        as u32;
    let mut v10329: u32 = (v10328 as u64
        & 251939200 as u64 as u64) as u32;
    let mut v10330: u32 = (v10327 as u64)
        .wrapping_add(1469461728 as u64 as u64) as u32;
    let mut v10331: u32 = (v10330 as u64).wrapping_sub(v10329 as u64)
        as u32;
    let mut v10332: u32 = (v10331 as u64
        ^ 2533651832 as u64 as u64) as u32;
    let mut v10333: u32 = ((v10332 as u64) << 1 as u64)
        as u32;
    let mut v10334: u32 = (v10333 as u64
        & 1396123152 as u64 as u64) as u32;
    let mut v10335: u32 = (v10332 as u64)
        .wrapping_add(698061613 as u64 as u64) as u32;
    let mut v10336: u32 = (v10335 as u64).wrapping_sub(v10334 as u64)
        as u32;
    let mut v10337: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    (*s).v10338 = profile_read((*s).ctx, (*s).v931, 8 as u64);
    let mut v10339: u64 = (*s).v10338 ^ v10337;
    let mut v10340: u64 = v10339
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v3990, 8 as u64, v10340);
    let mut v10342: u64 = v10339 ^ v9709;
    let mut v10343: u32 = v10342 as u32;
    let mut v10344: u32 = ((v10343 as u64) << 2 as u64)
        as u32;
    let mut v10345: u32 = (v10344 as u64
        ^ 71385836 as u64 as u64) as u32;
    let mut v10346: u32 = ((v10345 as u64) << 1 as u64)
        as u32;
    let mut v10347: u32 = (v10346 as u64
        & 2763258800 as u64 as u64) as u32;
    let mut v10348: u32 = (v10345 as u64)
        .wrapping_add(1381629401 as u64 as u64) as u32;
    let mut v10349: u32 = (v10348 as u64).wrapping_sub(v10347 as u64)
        as u32;
    let mut v10350: u32 = (v10349 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v10351: u32 = (v10350 as u64
        ^ 2852204224 as u64 as u64) as u32;
    let mut v10352: u32 = ((v10351 as u64) << 1 as u64)
        as u32;
    let mut v10353: u32 = (v10352 as u64
        & 1376147488 as u64 as u64) as u32;
    let mut v10354: u32 = (v10351 as u64)
        .wrapping_add(690433299 as u64 as u64) as u32;
    let mut v10355: u32 = (v10354 as u64).wrapping_sub(v10353 as u64)
        as u32;
    let mut v10356: u32 = (v10355 as u64
        ^ 426192640 as u64 as u64) as u32;
    let mut v10357: u32 = ((v10356 as u64) << 1 as u64)
        as u32;
    let mut v10358: u32 = (v10357 as u64
        & 3719244036 as u64 as u64) as u32;
    let mut v10359: u32 = (v10356 as u64)
        .wrapping_add(4007105674 as u64 as u64) as u32;
    let mut v10360: u32 = (v10359 as u64).wrapping_sub(v10358 as u64)
        as u32;
    let mut v10361: u64 = profile_read((*s).ctx, (*s).v397, 8 as u64);
    let mut v10362: u64 = v10361 ^ v10267;
    let mut v10363: u32 = v10362 as u32;
    let mut v10364: u64 = profile_read((*s).ctx, (*s).v2764, 4 as u64);
    let mut v10365: u32 = v10364 as u32;
    let mut v10366: u64 = profile_read((*s).ctx, (*s).v814, 4 as u64);
    let mut v10367: u32 = v10366 as u32;
    let mut v10368: u64 = profile_read((*s).ctx, (*s).v3986, 4 as u64);
    let mut v10369: u32 = v10368 as u32;
    let mut v10370: u64 = profile_read((*s).ctx, (*s).v1768, 4 as u64);
    let mut v10371: u32 = v10370 as u32;
    let mut v10372: u64 = profile_read((*s).ctx, (*s).v3550, 4 as u64);
    let mut v10373: u32 = v10372 as u32;
    let mut v10374: u64 = profile_read((*s).ctx, (*s).v4091, 4 as u64);
    let mut v10375: u32 = v10374 as u32;
    let mut v10376: u64 = profile_read((*s).ctx, (*s).v3694, 4 as u64);
    let mut v10377: u32 = v10376 as u32;
    let mut v10378: u64 = profile_read((*s).ctx, (*s).v1287, 4 as u64);
    let mut v10379: u32 = v10378 as u32;
    let mut v10380: u64 = profile_read((*s).ctx, (*s).v319, 4 as u64);
    let mut v10381: u32 = v10380 as u32;
    let mut v10382: u32 = ((*s).v8898 as u64 ^ (*s).v8763 as u64)
        as u32;
    let mut v10383: u32 = (v10382 as u64 ^ (*s).v8915 as u64) as u32;
    let mut v10384: u32 = (v10383 as u64 ^ (*s).v8998 as u64) as u32;
    let mut v10385: u32 = (v10384 as u64 ^ v9641 as u64) as u32;
    let mut v10386: u32 = (v10385 as u64 ^ v9659 as u64) as u32;
    let mut v10387: u32 = (v10386 as u64 ^ v9684 as u64) as u32;
    let mut v10388: u32 = (v10387 as u64 ^ v10266 as u64) as u32;
    let mut v10389: u32 = (v10388 as u64 ^ v10363 as u64) as u32;
    let mut v10390: u32 = (v10389 as u64 ^ v10365 as u64) as u32;
    let mut v10391: u32 = (v10390 as u64 ^ v10367 as u64) as u32;
    let mut v10392: u32 = (v10391 as u64 ^ v10369 as u64) as u32;
    let mut v10393: u32 = (v10392 as u64 ^ v10371 as u64) as u32;
    let mut v10394: u32 = (v10393 as u64 ^ v10373 as u64) as u32;
    let mut v10395: u32 = (v10394 as u64 ^ v10375 as u64) as u32;
    let mut v10396: u32 = (v10395 as u64 ^ v10377 as u64) as u32;
    let mut v10397: u32 = (v10396 as u64 ^ v10379 as u64) as u32;
    let mut v10398: u32 = (v10397 as u64 ^ v10319 as u64) as u32;
    let mut v10399: u32 = (v10398 as u64 ^ v10381 as u64) as u32;
    let mut v10400: u32 = (v10399 as u64 ^ v10301 as u64) as u32;
    let mut v10401: u32 = (v10400 as u64 ^ (*s).v8894 as u64) as u32;
    let mut v10402: u32 = (v10401 as u64 ^ v9642 as u64) as u32;
    let mut v10403: u32 = (v10402 as u64 ^ v10271 as u64) as u32;
    let mut v10404: u32 = (v10403 as u64
        ^ 1661426038 as u64 as u64) as u32;
    let mut v10405: u64 = v10404 as u64;
    profile_write((*s).ctx, (*s).v397, 8 as u64, v10405);
    let mut v10407: u64 = profile_read((*s).ctx, (*s).v745, 4 as u64);
    let mut v10408: u32 = (v10336 as u64 ^ v9710 as u64) as u32;
    let mut v10409: u32 = (v10408 as u64
        ^ 1426147731 as u64 as u64) as u32;
    let mut v10410: u64 = profile_read((*s).ctx, (*s).v498, 4 as u64);
    let mut v10411: u64 = profile_read((*s).ctx, (*s).v1844, 4 as u64);
    let mut v10412: u64 = profile_read((*s).ctx, (*s).v307, 4 as u64);
    let mut v10413: u32 = v10412 as u32;
    let mut v10414: u64 = profile_read((*s).ctx, (*s).v1394, 4 as u64);
    let mut v10415: u32 = v10414 as u32;
    let mut v10416: u64 = v10407 ^ v10410;
    let mut v10417: u64 = v10416 ^ v10411;
    let mut v10418: u64 = v10417 ^ v9709;
    let mut v10419: u64 = v10418 ^ v10337;
    let mut v10420: u32 = v10419 as u32;
    let mut v10421: u32 = (v10360 as u64 ^ v10420 as u64) as u32;
    let mut v10422: u32 = (v10421 as u64 ^ v10413 as u64) as u32;
    let mut v10423: u32 = (v10422 as u64 ^ v10415 as u64) as u32;
    let mut v10424: u32 = (v10423 as u64 ^ v10409 as u64) as u32;
    let mut v10425: u64 = v10424 as u64;
    profile_write((*s).ctx, (*s).v1768, 4 as u64, v10425);
    let mut v10427: u64 = profile_read((*s).ctx, (*s).v3954, 8 as u64);
    (*s).v10428 = profile_read((*s).ctx, (*s).v23, 8 as u64);
    let mut v10429: u64 = (*s).v10428 ^ v10427;
    let mut v10430: u64 = v10429
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1394, 8 as u64, v9711);
    profile_write((*s).ctx, (*s).v4009, 8 as u64, v10430);
    let mut v10433: u64 = v10429 ^ v9709;
    let mut v10434: u32 = v10433 as u32;
    let mut v10435: u32 = ((v10434 as u64) << 2 as u64)
        as u32;
    let mut v10436: u32 = (v10435 as u64
        ^ 1736146904 as u64 as u64) as u32;
    let mut v10437: u32 = ((v10436 as u64) << 1 as u64)
        as u32;
    let mut v10438: u32 = (v10437 as u64
        & 1953203216 as u64 as u64) as u32;
    let mut v10439: u32 = (v10436 as u64)
        .wrapping_add(976601609 as u64 as u64) as u32;
    let mut v10440: u32 = (v10439 as u64).wrapping_sub(v10438 as u64)
        as u32;
    let mut v10441: u32 = (v10440 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v10442: u32 = (v10441 as u64
        ^ 536940224 as u64 as u64) as u32;
    let mut v10443: u32 = ((v10442 as u64) << 1 as u64)
        as u32;
    let mut v10444: u32 = (v10443 as u64
        & 67257600 as u64 as u64) as u32;
    let mut v10445: u32 = (v10442 as u64)
        .wrapping_add(36791173 as u64 as u64) as u32;
    let mut v10446: u32 = (v10445 as u64).wrapping_sub(v10444 as u64)
        as u32;
    let mut v10447: u32 = (v10446 as u64
        ^ 3276357 as u64 as u64) as u32;
    let mut v10448: u32 = ((v10447 as u64) << 1 as u64)
        as u32;
    let mut v10449: u32 = (v10448 as u64
        & 1930823168 as u64 as u64) as u32;
    let mut v10450: u32 = (v10447 as u64)
        .wrapping_add(967508749 as u64 as u64) as u32;
    let mut v10451: u32 = (v10450 as u64).wrapping_sub(v10449 as u64)
        as u32;
    let mut v10452: u64 = profile_read((*s).ctx, (*s).v1189, 8 as u64);
    let mut v10453: u64 = profile_read((*s).ctx, (*s).v28, 4 as u64);
    let mut v10454: u64 = profile_read((*s).ctx, (*s).v671, 4 as u64);
    let mut v10455: u64 = v10452 ^ v10453;
    let mut v10456: u64 = v10455 ^ v10454;
    let mut v10457: u64 = v10456 ^ v9709;
    let mut v10458: u64 = v10457 ^ v10427;
    let mut v10459: u32 = v10458 as u32;
    let mut v10460: u32 = (v10451 as u64 ^ v10459 as u64) as u32;
    let mut v10461: u32 = (v10460 as u64 ^ v10409 as u64) as u32;
    let mut v10462: u64 = v10461 as u64;
    profile_write((*s).ctx, (*s).v1189, 8 as u64, v10462);
    let mut v10464: u64 = profile_read((*s).ctx, (*s).v34, 8 as u64);
    let mut v10465: u64 = v10464
        .wrapping_add(8 as u64 as u64);
    let mut v10466: u64 = profile_read((*s).ctx, v10465, 4 as u64);
    let mut v10467: u64 = v10466 << 3 as u64;
    let mut v10468: u64 = v10467 & 8 as u64 as u64;
    let mut v10469: u64 = v10468 ^ 8 as u64 as u64;
    let mut v10470: u64 = v10469.wrapping_add(v10464);
    let mut v10471: u64 = profile_read((*s).ctx, v10470, 4 as u64);
    let mut v10472: u64 = v10471 << 3 as u64;
    let mut v10473: u64 = v10472 & 8 as u64 as u64;
    let mut v10474: u64 = v10473 ^ 8 as u64 as u64;
    let mut v10475: u64 = v10474.wrapping_add(v10464);
    let mut v10476: u64 = profile_read((*s).ctx, v10475, 8 as u64);
    profile_write((*s).ctx, (*s).v1844, 8 as u64, v10464);
    let mut v10478: u64 = v10476 << 3 as u64;
    let mut v10479: u64 = v10478 & 8 as u64 as u64;
    let mut v10480: u64 = v10479.wrapping_add(v10464);
    let mut v10481: u64 = profile_read((*s).ctx, v10480, 4 as u64);
    let mut v10482: u32 = v10481 as u32;
    let mut v10483: u32 = (v10482 as u64
        & 1 as u64 as u64) as u32;
    let mut v10484: u32 = ((v10482 as u64) << 1 as u64)
        as u32;
    let mut v10485: u32 = (v10484 as u64
        & 2 as u64 as u64) as u32;
    let mut v10486: u32 = (v10483 as u64).wrapping_sub(v10485 as u64)
        as u32;
    let mut v10487: u32 = (v10486 as u64)
        .wrapping_add(1397415805 as u64 as u64) as u32;
    let mut v10488: u32 = (v10487 as u64
        ^ 754401922 as u64 as u64) as u32;
    let mut v10489: u32 = ((v10487 as u64) << 1 as u64)
        as u32;
    let mut v10490: u32 = (v10489 as u64
        & 4286266366 as u64 as u64) as u32;
    let mut v10491: u32 = (v10490 as u64
        ^ 2786147066 as u64 as u64) as u32;
    let mut v10492: u32 = (v10488 as u64)
        .wrapping_add(2366213797 as u64 as u64) as u32;
    let mut v10493: u32 = (v10492 as u64).wrapping_add(v10491 as u64)
        as u32;
    let mut v10494: u64 = v10493 as u64;
    profile_write((*s).ctx, (*s).v28, 4 as u64, v10494);
    (*s).v10496 = profile_read((*s).ctx, (*s).v780, 8 as u64);
    let mut v10497: u64 = (*s).v10496 << 32 as u64;
    let mut v10498: u64 = (v10497 as i64 >> 30 as u64)
        as u64;
    let mut v10499: u64 = v10498.wrapping_add((*s).v61);
    let mut v10500: u64 = profile_read((*s).ctx, v10499, 4 as u64);
    let mut v10501: u64 = profile_read((*s).ctx, (*s).v677, 8 as u64);
    let mut v10502: u64 = v10501
        .wrapping_add(18446744073384552316 as u64 as u64);
    profile_write((*s).ctx, (*s).v677, 8 as u64, v10502);
    profile_write((*s).ctx, (*s).v671, 8 as u64, v10284);
    let mut v10505: u32 = ((v10283 as u64) << 1 as u64)
        as u32;
    let mut v10506: u64 = v10505 as u64;
    profile_write((*s).ctx, (*s).v1870, 4 as u64, v10506);
    let mut v10508: u64 = v10500
        & 4294967295 as u64 as u64;
    let mut v10509: u8 = ((v10508 == 4353 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v10509 != 0 {
        return 16 as u32
    } else {
        (*s).v68 = 170457 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_16(mut s: *mut forward_state) -> u32 {
    let mut v10511: u32 = (*s).v10428 as u32;
    let mut v10512: u32 = (v10511 as u64
        ^ 3698270447 as u64 as u64) as u32;
    let mut v10513: u64 = v10512 as u64;
    let mut v10514: u32 = (*s).v10338 as u32;
    let mut v10515: u32 = (v10514 as u64
        ^ 1872344351 as u64 as u64) as u32;
    let mut v10516: u64 = v10515 as u64;
    let mut v10517: u32 = (*s).v10496 as u32;
    let mut v10518: u32 = (v10517 as u64)
        .wrapping_add(4294967289 as u64 as u64) as u32;
    let mut v10519: u64 = v10518 as u64;
    profile_write((*s).ctx, (*s).v931, 8 as u64, v10516);
    profile_write((*s).ctx, (*s).v319, 8 as u64, v10519);
    profile_write((*s).ctx, (*s).v23, 8 as u64, v10513);
    profile_write((*s).ctx, (*s).v498, 8 as u64, 1346030322 as u64);
    let mut v10524: u64 = profile_read((*s).ctx, (*s).v28, 4 as u64);
    let mut v10525: u32 = v10524 as u32;
    let mut v10526: u8 = ((v10525
        < 214379684 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v10527: u64 = v10526 as u64;
    profile_write((*s).ctx, (*s).v780, 4 as u64, v10527);
    let mut v10529: u64 = profile_read((*s).ctx, (*s).v1844, 8 as u64);
    let mut v10530: u64 = profile_read((*s).ctx, v10529, 8 as u64);
    let mut v10531: u64 = v10530
        ^ 12080808863958804391 as u64 as u64;
    let mut v10532: u64 = v10531
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v10533: u64 = v10531
        .wrapping_mul(567144805671546414 as u64 as u64);
    let mut v10534: u64 = v10533
        & 4684755221212598798 as u64 as u64;
    let mut v10535: u64 = v10532.wrapping_sub(v10534);
    let mut v10536: u64 = v10535
        .wrapping_add(2342377610606299399 as u64 as u64);
    let mut v10537: u64 = v10536
        ^ 6697437790890663080 as u64 as u64;
    let mut v10538: u64 = v10536 << 1 as u64;
    let mut v10539: u64 = v10538
        & 18158179408432545528 as u64 as u64;
    let mut v10540: u64 = v10539
        ^ 4763339046465177256 as u64 as u64;
    let mut v10541: u64 = v10540.wrapping_add(v10537);
    let mut v10542: u64 = v10541
        .wrapping_add(9367654369493278852 as u64 as u64);
    let mut v10543: u64 = v10542 >> 32 as u64;
    let mut v10544: u64 = v10543
        ^ 9954046716967718981 as u64 as u64;
    let mut v10545: u64 = v10543 << 1 as u64;
    let mut v10546: u64 = v10545
        & 7969038196 as u64 as u64;
    let mut v10547: u64 = v10544.wrapping_add(v10541);
    let mut v10548: u64 = v10547.wrapping_sub(v10546);
    let mut v10549: u64 = v10548
        .wrapping_add(17860351726235111487 as u64 as u64);
    let mut v10550: u64 = v10549 >> 16 as u64;
    let mut v10551: u64 = v10549 >> 15 as u64;
    let mut v10552: u64 = v10550
        ^ 11530065037561479268 as u64 as u64;
    let mut v10553: u64 = v10552.wrapping_add(v10548);
    let mut v10554: u64 = v10551
        & 551816827666230 as u64 as u64;
    let mut v10555: u64 = v10553.wrapping_sub(v10554);
    let mut v10556: u64 = v10555
        .wrapping_add(6330286688673632219 as u64 as u64);
    let mut v10557: u64 = v10556 >> 8 as u64;
    let mut v10558: u64 = v10556 >> 7 as u64;
    let mut v10559: u64 = v10557
        ^ 17474415156116586752 as u64 as u64;
    let mut v10560: u64 = v10559.wrapping_add(v10555);
    let mut v10561: u64 = v10558
        & 71160390199803390 as u64 as u64;
    let mut v10562: u64 = v10560.wrapping_sub(v10561);
    let mut v10563: u64 = v10562 << 1 as u64;
    let mut v10564: u64 = v10563
        .wrapping_add(14605231212533194166 as u64 as u64);
    let mut v10565: u64 = v10564
        & 11969698761737754014 as u64 as u64;
    let mut v10566: u64 = v10562
        .wrapping_add(13287464987135474090 as u64 as u64);
    let mut v10567: u64 = v10566.wrapping_sub(v10565);
    let mut v10568: u32 = v10567 as u32;
    let mut v10569: u32 = (v10568 as u64 >> 1 as u64)
        as u32;
    let mut v10570: u32 = (v10569 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v10571: u32 = (v10570 as u64
        ^ 1077978144 as u64 as u64) as u32;
    let mut v10572: u32 = ((v10571 as u64) << 1 as u64)
        as u32;
    let mut v10573: u32 = (v10572 as u64
        & 109330516 as u64 as u64) as u32;
    let mut v10574: u32 = (v10571 as u64)
        .wrapping_add(56239023 as u64 as u64) as u32;
    let mut v10575: u32 = (v10574 as u64).wrapping_sub(v10573 as u64)
        as u32;
    let mut v10576: u32 = (v10575 as u64
        ^ 57827759 as u64 as u64) as u32;
    (*s).v10577 = v10567 ^ 5984849380868877007 as u64 as u64;
    let mut v10578: u32 = ((v10576 as u64) << 1 as u64)
        as u32;
    let mut v10579: u32 = (v10578 as u64
        & 1741966460 as u64 as u64) as u32;
    let mut v10580: u64 = (*s).v10577 << 1 as u64;
    let mut v10581: u64 = v10580
        .wrapping_add(3455058033271049168 as u64 as u64);
    let mut v10582: u64 = v10581
        & 12681183672035516200 as u64 as u64;
    let mut v10583: u64 = (*s).v10577.wrapping_sub(v10582);
    let mut v10584: u64 = v10583
        .wrapping_add(17291492889508058492 as u64 as u64);
    let mut v10585: u32 = v10584 as u32;
    profile_write((*s).ctx, (*s).v1287, 8 as u64, v10584);
    let mut v10587: u32 = (v10585 as u64 >> 1 as u64)
        as u32;
    let mut v10588: u32 = (v10576 as u64)
        .wrapping_add(872032062 as u64 as u64) as u32;
    let mut v10589: u32 = (v10588 as u64).wrapping_sub(v10579 as u64)
        as u32;
    let mut v10590: u64 = v10589 as u64;
    profile_write((*s).ctx, (*s).v307, 4 as u64, v10590);
    let mut v10592: u32 = (v10587 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v10593: u32 = (v10592 as u64
        ^ 268615688 as u64 as u64) as u32;
    let mut v10594: u32 = ((v10593 as u64) << 1 as u64)
        as u32;
    let mut v10595: u32 = (v10594 as u64
        & 646201344 as u64 as u64) as u32;
    let mut v10596: u32 = (v10593 as u64)
        .wrapping_add(872032405 as u64 as u64) as u32;
    let mut v10597: u32 = (v10596 as u64).wrapping_sub(v10595 as u64)
        as u32;
    let mut v10598: u64 = v10597 as u64;
    profile_write((*s).ctx, (*s).v745, 8 as u64, v10598);
    let mut v10600: u64 = v10584 ^ v10536;
    let mut v10601: u64 = v10600
        ^ 10124759768783493496 as u64 as u64;
    let mut v10602: u64 = v10600 << 1 as u64;
    let mut v10603: u64 = v10602
        & 17869082563409264598 as u64 as u64;
    let mut v10604: u64 = v10603
        ^ 16643898222839893254 as u64 as u64;
    let mut v10605: u64 = v10604.wrapping_add(v10601);
    let mut v10606: u64 = v10605
        .wrapping_add(288830755150143509 as u64 as u64);
    let mut v10607: u64 = v10606 >> 32 as u64;
    let mut v10608: u64 = v10607 << 1 as u64;
    let mut v10609: u64 = v10608
        & 7427823614 as u64 as u64;
    let mut v10610: u64 = v10607
        ^ 13874060567978849280 as u64 as u64;
    let mut v10611: u64 = v10610.wrapping_add(v10605);
    let mut v10612: u64 = v10611.wrapping_sub(v10609);
    let mut v10613: u64 = v10612
        .wrapping_add(4861514260880845845 as u64 as u64);
    let mut v10614: u64 = v10613 >> 16 as u64;
    let mut v10615: u64 = v10613 >> 15 as u64;
    let mut v10616: u64 = v10614
        ^ 13898961673102050930 as u64 as u64;
    let mut v10617: u64 = v10616.wrapping_add(v10612);
    let mut v10618: u64 = v10615
        & 545353740284698 as u64 as u64;
    let mut v10619: u64 = v10617.wrapping_sub(v10618);
    let mut v10620: u64 = v10619
        .wrapping_add(9409296661488346531 as u64 as u64);
    let mut v10621: u64 = v10620 >> 8 as u64;
    let mut v10622: u64 = v10620 >> 7 as u64;
    let mut v10623: u64 = v10621
        ^ 3499314640094046529 as u64 as u64;
    let mut v10624: u64 = v10623.wrapping_add(v10619);
    let mut v10625: u64 = v10622
        & 63014935528844668 as u64 as u64;
    let mut v10626: u64 = v10624.wrapping_sub(v10625);
    (*s).v10627 = v10626
        .wrapping_add(6609140973833097546 as u64 as u64);
    (*s).v10628 = v10626 as u32;
    let mut v10629: u32 = ((*s).v10628 as u64)
        .wrapping_add(103218274 as u64 as u64) as u32;
    let mut v10630: u32 = (v10629 as u64
        & 2037483434 as u64 as u64) as u32;
    let mut v10631: u32 = (v10629 as u64 >> 1 as u64)
        as u32;
    let mut v10632: u32 = (v10631 as u64).wrapping_sub(v10630 as u64)
        as u32;
    let mut v10633: u32 = (v10632 as u64)
        .wrapping_add(2092483541 as u64 as u64) as u32;
    let mut v10634: u32 = (v10633 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v10635: u32 = (v10634 as u64
        ^ 21028904 as u64 as u64) as u32;
    let mut v10636: u32 = ((v10635 as u64) << 1 as u64)
        as u32;
    let mut v10637: u32 = (v10636 as u64
        & 2491416580 as u64 as u64) as u32;
    let mut v10638: u32 = (v10635 as u64)
        .wrapping_add(1783892306 as u64 as u64) as u32;
    let mut v10639: u32 = (v10638 as u64).wrapping_sub(v10637 as u64)
        as u32;
    let mut v10640: u32 = (v10639 as u64
        ^ 3939772734 as u64 as u64) as u32;
    let mut v10641: u32 = ((v10640 as u64) << 1 as u64)
        as u32;
    let mut v10642: u32 = (v10641 as u64
        & 3607169196 as u64 as u64) as u32;
    let mut v10643: u32 = (v10640 as u64)
        .wrapping_add(1803918935 as u64 as u64) as u32;
    let mut v10644: u32 = (v10643 as u64).wrapping_sub(v10642 as u64)
        as u32;
    let mut v10645: u64 = (*s).v10627 << 1 as u64;
    let mut v10646: u64 = v10645
        .wrapping_add(2056740128393454080 as u64 as u64);
    let mut v10647: u64 = v10646
        & 7497554586421812180 as u64 as u64;
    let mut v10648: u64 = (*s).v10627.wrapping_sub(v10647);
    (*s).v10649 = v10648
        .wrapping_add(14000519394262408938 as u64 as u64);
    let mut v10650: u64 = (*s).v10649 ^ v10536;
    let mut v10651: u64 = v10650
        ^ 7780012265579829398 as u64 as u64;
    let mut v10652: u64 = v10650 << 1 as u64;
    let mut v10653: u64 = v10652
        & 18374543540877261046 as u64 as u64;
    let mut v10654: u64 = v10653
        ^ 2886578805060487378 as u64 as u64;
    let mut v10655: u64 = v10654.wrapping_add(v10651);
    let mut v10656: u64 = v10655
        .wrapping_add(9259472303270921093 as u64 as u64);
    let mut v10657: u64 = v10656 >> 32 as u64;
    let mut v10658: u64 = v10657 << 1 as u64;
    let mut v10659: u64 = v10658
        & 6693054358 as u64 as u64;
    let mut v10660: u32 = (v10629 as u64 ^ v10644 as u64) as u32;
    let mut v10661: u32 = (v10660 as u64
        ^ 2990906899 as u64 as u64) as u32;
    let mut v10662: u32 = ((v10661 as u64) << 1 as u64)
        as u32;
    let mut v10663: u32 = (v10662 as u64
        & 2691066180 as u64 as u64) as u32;
    let mut v10664: u32 = (v10661 as u64)
        .wrapping_add(1345533090 as u64 as u64) as u32;
    (*s).v10665 = (v10664 as u64).wrapping_sub(v10663 as u64) as u32;
    let mut v10666: u64 = v10657
        ^ 13836187873147620404 as u64 as u64;
    let mut v10667: u64 = v10666.wrapping_add(v10655);
    let mut v10668: u64 = v10667.wrapping_sub(v10659);
    let mut v10669: u64 = v10668
        .wrapping_add(13870028503832852305 as u64 as u64);
    let mut v10670: u64 = v10669 >> 16 as u64;
    let mut v10671: u64 = v10669 >> 15 as u64;
    let mut v10672: u64 = v10670
        ^ 649818008546576451 as u64 as u64;
    let mut v10673: u64 = v10672.wrapping_add(v10668);
    let mut v10674: u64 = v10671
        & 215425356656504 as u64 as u64;
    let mut v10675: u64 = v10673.wrapping_sub(v10674);
    let mut v10676: u64 = v10675
        .wrapping_add(13220210495286275854 as u64 as u64);
    let mut v10677: u64 = v10676 >> 8 as u64;
    let mut v10678: u64 = v10676 >> 7 as u64;
    let mut v10679: u64 = v10677
        ^ 2000011684642952 as u64 as u64;
    let mut v10680: u64 = v10679.wrapping_add(v10675);
    let mut v10681: u64 = v10678
        & 140115164706569966 as u64 as u64;
    let mut v10682: u64 = v10680.wrapping_sub(v10681);
    (*s).v10683 = v10682
        .wrapping_add(14046673965487157764 as u64 as u64);
    let mut v10684: u32 = v10682 as u32;
    let mut v10685: u32 = (v10684 as u64)
        .wrapping_add(3647696518 as u64 as u64) as u32;
    let mut v10686: u32 = (v10685 as u64
        & 745977132 as u64 as u64) as u32;
    let mut v10687: u32 = (v10685 as u64 >> 1 as u64)
        as u32;
    let mut v10688: u32 = (v10687 as u64).wrapping_sub(v10686 as u64)
        as u32;
    let mut v10689: u32 = (v10688 as u64)
        .wrapping_add(1446730390 as u64 as u64) as u32;
    let mut v10690: u32 = (v10689 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v10691: u32 = (v10690 as u64
        ^ 1346502658 as u64 as u64) as u32;
    let mut v10692: u32 = ((v10691 as u64) << 1 as u64)
        as u32;
    let mut v10693: u32 = (v10692 as u64
        & 2483027968 as u64 as u64) as u32;
    let mut v10694: u32 = (v10691 as u64)
        .wrapping_add(3389591681 as u64 as u64) as u32;
    let mut v10695: u32 = (v10694 as u64).wrapping_sub(v10693 as u64)
        as u32;
    let mut v10696: u32 = (v10695 as u64
        ^ 3389589520 as u64 as u64) as u32;
    let mut v10697: u32 = ((v10696 as u64) << 1 as u64)
        as u32;
    let mut v10698: u32 = (v10697 as u64
        & 2919520624 as u64 as u64) as u32;
    let mut v10699: u32 = (v10696 as u64)
        .wrapping_add(3618057720 as u64 as u64) as u32;
    let mut v10700: u32 = (v10699 as u64).wrapping_sub(v10698 as u64)
        as u32;
    let mut v10701: u64 = profile_read((*s).ctx, (*s).v307, 4 as u64);
    let mut v10702: u64 = v10701 ^ (*s).v10265;
    let mut v10703: u64 = v10702 ^ v10567;
    (*s).v10704 = v10703 as u32;
    let mut v10705: u64 = (*s).v10683 << 1 as u64;
    let mut v10706: u64 = v10705
        .wrapping_add(1798131069499999444 as u64 as u64);
    let mut v10707: u64 = v10706
        & 16099382555531475042 as u64 as u64;
    let mut v10708: u64 = (*s).v10683.wrapping_sub(v10707);
    let mut v10709: u32 = (v10685 as u64 ^ v10700 as u64) as u32;
    let mut v10710: u32 = (v10709 as u64
        ^ 3588715881 as u64 as u64) as u32;
    let mut v10711: u32 = ((v10710 as u64) << 1 as u64)
        as u32;
    let mut v10712: u32 = (v10711 as u64
        & 1630090720 as u64 as u64) as u32;
    (*s).v10713 = profile_read((*s).ctx, (*s).v931, 4 as u64);
    (*s).v10714 = profile_read((*s).ctx, (*s).v745, 8 as u64);
    (*s).v10715 = profile_read((*s).ctx, (*s).v23, 8 as u64);
    let mut v10716: u32 = (v10710 as u64)
        .wrapping_add(815045360 as u64 as u64) as u32;
    (*s).v10717 = (v10716 as u64).wrapping_sub(v10712 as u64) as u32;
    (*s).v10718 = v10708
        .wrapping_add(18172128849370513051 as u64 as u64);
    let mut v10719: u64 = profile_read((*s).ctx, (*s).v498, 8 as u64);
    (*s).v10720 = v10719 as u32;
    (*s).v10721 = ((*s).v10720 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    (*s).v10722 = (*s).v10721 as u64;
    let mut v10723: u32 = ((*s).v10720 as u64)
        .wrapping_add(3163316659 as u64 as u64) as u32;
    let mut v10724: u8 = ((v10723
        < 214379684 as u64 as u32) as i32
        as u8 as i32 & 1 as i32) as u8;
    let mut v10725: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v10726: u32 = v10725 as u32;
    let mut v10727: u8 = v10724;
    let mut v10728: u8 = v10725 as u8;
    let mut v10729: u64 = profile_read((*s).ctx, (*s).v28, 4 as u64);
    let mut v10730: u32 = v10729 as u32;
    let mut v10731: u8 = ((v10723 < v10730) as i32 as u8
        as i32 & 1 as i32) as u8;
    let mut v10732: u8 = ((v10727 as i32
        == v10728 as i32) as i32 as u8
        as i32 & 1 as i32) as u8;
    (*s).v10733 = profile_read((*s).ctx, (*s).v319, 8 as u64);
    let mut v10734: u32 = v10731 as u32;
    (*s).v10735 = if v10732 as i32 != 0 { v10734 } else { v10726 };
    let mut v10736: u32 = ((*s).v10735 as u64
        & 255 as u64 as u64) as u32;
    let mut v10737: u32 = (*s).v10733 as u32;
    let mut v10738: u32 = (v10736 as u64).wrapping_add(v10737 as u64)
        as u32;
    (*s).v10739 = profile_read((*s).ctx, (*s).v1287, 4 as u64);
    let mut v10740: u64 = v10738 as i32 as u64;
    let mut v10741: u64 = v10740 << 2 as u64;
    let mut v10742: u64 = v10741.wrapping_add((*s).v61);
    let mut v10743: u64 = profile_read((*s).ctx, v10742, 4 as u64);
    let mut v10744: u64 = v10743
        & 4294967295 as u64 as u64;
    let mut v10745: u8 = ((v10744 == 2056 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v10745 != 0 {
        return 17 as u32
    } else {
        (*s).v68 = 170896 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_17(mut s: *mut forward_state) -> u32 {
    let mut v10747: u32 = (*s).v10714 as u32;
    let mut v10748: u32 = (v10747 as u64
        ^ 580857028 as u64 as u64) as u32;
    let mut v10749: u32 = (v10748 as u64)
        .wrapping_add(1743390490 as u64 as u64) as u32;
    let mut v10750: u32 = ((v10748 as u64) << 1 as u64)
        as u32;
    let mut v10751: u32 = (v10750 as u64
        & 3486779444 as u64 as u64) as u32;
    let mut v10752: u32 = (v10749 as u64).wrapping_sub(v10751 as u64)
        as u32;
    let mut v10753: u64 = (*s).v10739 ^ (*s).v10715;
    let mut v10754: u32 = v10753 as u32;
    let mut v10755: u32 = (438009269 as u64 as u64)
        .wrapping_sub((*s).v10628 as u64) as u32;
    let mut v10756: u32 = (v10755 as u64 >> 1 as u64)
        as u32;
    let mut v10757: u32 = (v10755 as u64
        & 919855746 as u64 as u64) as u32;
    let mut v10758: u32 = (v10756 as u64).wrapping_sub(v10757 as u64)
        as u32;
    let mut v10759: u32 = (v10758 as u64)
        .wrapping_add(1533669697 as u64 as u64) as u32;
    let mut v10760: u32 = (v10759 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v10761: u32 = (v10760 as u64
        ^ 50520066 as u64 as u64) as u32;
    let mut v10762: u32 = ((v10761 as u64) << 1 as u64)
        as u32;
    let mut v10763: u32 = (v10762 as u64
        & 2751498260 as u64 as u64) as u32;
    let mut v10764: u32 = (v10761 as u64)
        .wrapping_add(1924423630 as u64 as u64) as u32;
    let mut v10765: u32 = (v10764 as u64).wrapping_sub(v10763 as u64)
        as u32;
    let mut v10766: u32 = (v10765 as u64
        ^ 4072693710 as u64 as u64) as u32;
    let mut v10767: u32 = ((v10766 as u64) << 1 as u64)
        as u32;
    let mut v10768: u32 = (v10767 as u64
        & 1521352772 as u64 as u64) as u32;
    let mut v10769: u32 = (v10766 as u64)
        .wrapping_add(769589411 as u64 as u64) as u32;
    let mut v10770: u32 = (v10769 as u64).wrapping_sub(v10768 as u64)
        as u32;
    let mut v10771: u32 = (*s).v10649 as u32;
    let mut v10772: u32 = (*s).v10718 as u32;
    let mut v10773: u32 = (v10772 as u64 >> 1 as u64)
        as u32;
    let mut v10774: u32 = (v10773 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v10775: u32 = (v10774 as u64
        ^ 16819210 as u64 as u64) as u32;
    let mut v10776: u32 = ((v10775 as u64) << 1 as u64)
        as u32;
    let mut v10777: u32 = (v10776 as u64
        & 33884180 as u64 as u64) as u32;
    let mut v10778: u32 = (v10775 as u64)
        .wrapping_add(2234748638 as u64 as u64) as u32;
    let mut v10779: u32 = (v10778 as u64).wrapping_sub(v10777 as u64)
        as u32;
    let mut v10780: u32 = (v10779 as u64
        ^ 360679390 as u64 as u64) as u32;
    let mut v10781: u32 = ((v10780 as u64) << 1 as u64)
        as u32;
    let mut v10782: u32 = (v10781 as u64
        & 1882451044 as u64 as u64) as u32;
    let mut v10783: u32 = (v10780 as u64)
        .wrapping_add(949614131 as u64 as u64) as u32;
    let mut v10784: u32 = (v10783 as u64).wrapping_sub(v10782 as u64)
        as u32;
    let mut v10785: u32 = (v10752 as u64 ^ v10754 as u64) as u32;
    let mut v10786: u32 = (v10785 as u64 ^ v10771 as u64) as u32;
    let mut v10787: u32 = (v10786 as u64 ^ v10770 as u64) as u32;
    let mut v10788: u32 = (v10787 as u64 ^ v10784 as u64) as u32;
    let mut v10789: u32 = (v10788 as u64 ^ v10772 as u64) as u32;
    let mut v10790: u32 = (v10789 as u64
        ^ 1464763068 as u64 as u64) as u32;
    let mut v10791: u64 = v10790 as u64;
    let mut v10792: u8 = (*s).v10735 as u8;
    let mut v10793: u8 = (v10792 as u64
        ^ 1 as u64 as u64) as u8;
    let mut v10794: u64 = v10793 as u64;
    let mut v10795: u64 = v10794 << 1 as u64;
    let mut v10796: u64 = v10795.wrapping_add((*s).v10733);
    let mut v10797: u32 = (*s).v10577 as u32;
    let mut v10798: u32 = ((v10797 as u64) << 1 as u64)
        as u32;
    let mut v10799: u32 = (v10798 as u64)
        .wrapping_add(532514280 as u64 as u64) as u32;
    let mut v10800: u32 = (v10799 as u64
        & 1069728142 as u64 as u64) as u32;
    let mut v10801: u32 = (v10797 as u64).wrapping_sub(v10800 as u64)
        as u32;
    let mut v10802: u32 = (v10801 as u64)
        .wrapping_add(264250299 as u64 as u64) as u32;
    let mut v10803: u32 = (v10802 as u64 >> 1 as u64)
        as u32;
    let mut v10804: u32 = (v10803 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v10805: u32 = (v10804 as u64
        ^ 436346882 as u64 as u64) as u32;
    let mut v10806: u32 = ((v10805 as u64) << 1 as u64)
        as u32;
    let mut v10807: u32 = (v10806 as u64
        & 2248493140 as u64 as u64) as u32;
    let mut v10808: u32 = (v10805 as u64)
        .wrapping_add(1201841326 as u64 as u64) as u32;
    let mut v10809: u32 = (v10808 as u64).wrapping_sub(v10807 as u64)
        as u32;
    let mut v10810: u32 = (v10809 as u64
        ^ 913974719 as u64 as u64) as u32;
    let mut v10811: u32 = ((v10810 as u64) << 1 as u64)
        as u32;
    let mut v10812: u32 = (v10811 as u64
        & 4064551246 as u64 as u64) as u32;
    let mut v10813: u32 = (v10810 as u64)
        .wrapping_add(4179759783 as u64 as u64) as u32;
    let mut v10814: u32 = (v10813 as u64).wrapping_sub(v10812 as u64)
        as u32;
    let mut v10815: u32 = (*s).v10713 as u32;
    let mut v10816: u32 = (*s).v10627 as u32;
    let mut v10817: u32 = ((v10816 as u64) << 1 as u64)
        as u32;
    let mut v10818: u32 = (v10817 as u64)
        .wrapping_add(208755736 as u64 as u64) as u32;
    let mut v10819: u32 = (v10818 as u64
        & 3093544476 as u64 as u64) as u32;
    let mut v10820: u32 = (v10816 as u64).wrapping_sub(v10819 as u64)
        as u32;
    let mut v10821: u32 = (v10820 as u64)
        .wrapping_add(3798633754 as u64 as u64) as u32;
    let mut v10822: u32 = (v10821 as u64 >> 1 as u64)
        as u32;
    let mut v10823: u32 = (v10822 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v10824: u32 = (v10823 as u64
        ^ 1359119402 as u64 as u64) as u32;
    let mut v10825: u32 = ((v10824 as u64) << 1 as u64)
        as u32;
    let mut v10826: u32 = (v10825 as u64
        & 646234112 as u64 as u64) as u32;
    let mut v10827: u32 = (v10824 as u64)
        .wrapping_add(334456833 as u64 as u64) as u32;
    let mut v10828: u32 = (v10827 as u64).wrapping_sub(v10826 as u64)
        as u32;
    let mut v10829: u32 = (v10828 as u64
        ^ 1358260265 as u64 as u64) as u32;
    let mut v10830: u32 = ((v10829 as u64) << 1 as u64)
        as u32;
    let mut v10831: u32 = (v10830 as u64
        & 500418640 as u64 as u64) as u32;
    let mut v10832: u32 = (v10829 as u64)
        .wrapping_add(2397700013 as u64 as u64) as u32;
    let mut v10833: u32 = (v10832 as u64).wrapping_sub(v10831 as u64)
        as u32;
    let mut v10834: u32 = (*s).v10683 as u32;
    let mut v10835: u32 = ((v10834 as u64) << 1 as u64)
        as u32;
    let mut v10836: u32 = (v10835 as u64)
        .wrapping_add(1768324844 as u64 as u64) as u32;
    let mut v10837: u32 = (v10836 as u64
        & 1931437326 as u64 as u64) as u32;
    let mut v10838: u32 = (v10834 as u64).wrapping_sub(v10837 as u64)
        as u32;
    let mut v10839: u32 = (v10838 as u64)
        .wrapping_add(3997364733 as u64 as u64) as u32;
    let mut v10840: u32 = (v10839 as u64 >> 1 as u64)
        as u32;
    let mut v10841: u32 = (v10840 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v10842: u32 = (v10841 as u64
        ^ 1392681992 as u64 as u64) as u32;
    let mut v10843: u32 = ((v10842 as u64) << 1 as u64)
        as u32;
    let mut v10844: u32 = (v10843 as u64
        & 2961195028 as u64 as u64) as u32;
    let mut v10845: u32 = (v10842 as u64)
        .wrapping_add(1556097358 as u64 as u64) as u32;
    let mut v10846: u32 = (v10845 as u64).wrapping_sub(v10844 as u64)
        as u32;
    let mut v10847: u32 = (v10846 as u64
        ^ 3575644609 as u64 as u64) as u32;
    let mut v10848: u32 = ((v10847 as u64) << 1 as u64)
        as u32;
    let mut v10849: u32 = (v10848 as u64
        & 474388812 as u64 as u64) as u32;
    let mut v10850: u32 = (v10847 as u64)
        .wrapping_add(2384678822 as u64 as u64) as u32;
    let mut v10851: u32 = (v10850 as u64).wrapping_sub(v10849 as u64)
        as u32;
    let mut v10852: u32 = (v10814 as u64 ^ v10815 as u64) as u32;
    let mut v10853: u32 = (v10852 as u64 ^ v10833 as u64) as u32;
    let mut v10854: u32 = (v10853 as u64 ^ v10851 as u64) as u32;
    let mut v10855: u32 = (v10854 as u64 ^ v10802 as u64) as u32;
    let mut v10856: u32 = (v10855 as u64 ^ v10821 as u64) as u32;
    let mut v10857: u32 = (v10856 as u64 ^ v10839 as u64) as u32;
    let mut v10858: u32 = (v10857 as u64
        ^ 4187325014 as u64 as u64) as u32;
    let mut v10859: u64 = v10858 as u64;
    let mut v10860: u64 = profile_read((*s).ctx, (*s).v3407, 8 as u64);
    let mut v10861: u32 = v10860 as u32;
    let mut v10862: u64 = profile_read((*s).ctx, (*s).v2716, 4 as u64);
    let mut v10863: u32 = v10862 as u32;
    let mut v10864: u32 = v10796 as u32;
    let mut v10865: u32 = (v10864 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v10866: u64 = v10865 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v10866);
    let mut v10868: u32 = (v10861 as u64)
        .wrapping_add(2635846843 as u64 as u64) as u32;
    let mut v10869: u32 = (v10868 as u64).wrapping_sub(v10863 as u64)
        as u32;
    let mut v10870: u64 = profile_read((*s).ctx, (*s).v1768, 4 as u64);
    let mut v10871: u32 = v10870 as u32;
    let mut v10872: u32 = (v10869 as u64 ^ v10871 as u64) as u32;
    let mut v10873: u64 = profile_read((*s).ctx, (*s).v1071, 8 as u64);
    let mut v10874: u64 = profile_read((*s).ctx, (*s).v677, 8 as u64);
    let mut v10875: u64 = v10874 ^ v10873;
    profile_write((*s).ctx, (*s).v677, 8 as u64, v10875);
    let mut v10877: u64 = profile_read((*s).ctx, (*s).v10221, 8 as u64);
    let mut v10878: u64 = profile_read((*s).ctx, (*s).v1113, 4 as u64);
    let mut v10879: u64 = v10878 ^ v10877;
    let mut v10880: u32 = v10879 as u32;
    let mut v10881: u32 = (v10872 as u64 ^ v10880 as u64) as u32;
    let mut v10882: u64 = v10881 as u64;
    profile_write((*s).ctx, (*s).v10221, 8 as u64, v10882);
    let mut v10884: u64 = profile_read((*s).ctx, (*s).v1870, 4 as u64);
    let mut v10885: u32 = v10884 as u32;
    let mut v10886: u32 = (v10885 as u64
        & 3165053718 as u64 as u64) as u32;
    let mut v10887: u64 = profile_read((*s).ctx, (*s).v671, 8 as u64);
    let mut v10888: u32 = v10887 as u32;
    let mut v10889: u64 = profile_read((*s).ctx, (*s).v397, 8 as u64);
    let mut v10890: u64 = profile_read((*s).ctx, (*s).v949, 4 as u64);
    let mut v10891: u64 = v10890 ^ v10889;
    let mut v10892: u64 = v10891
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v397, 8 as u64, v10892);
    let mut v10894: u64 = profile_read((*s).ctx, (*s).v1189, 8 as u64);
    let mut v10895: u64 = profile_read((*s).ctx, (*s).v1499, 4 as u64);
    let mut v10896: u64 = v10895 ^ v10894;
    let mut v10897: u64 = v10896
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v1189, 8 as u64, v10897);
    let mut v10899: u32 = (v10888 as u64).wrapping_sub(v10886 as u64)
        as u32;
    let mut v10900: u32 = (v10899 as u64)
        .wrapping_add(1582526859 as u64 as u64) as u32;
    let mut v10901: u64 = v10900 as u64;
    profile_write((*s).ctx, (*s).v671, 8 as u64, v10901);
    let mut v10903: u64 = profile_read((*s).ctx, (*s).v34, 8 as u64);
    profile_write((*s).ctx, (*s).v307, 8 as u64, v10903);
    let mut v10905: u64 = v10796 << 32 as u64;
    let mut v10906: u64 = (v10905 as i64 >> 30 as u64)
        as u64;
    let mut v10907: u64 = v10906.wrapping_add((*s).v61);
    let mut v10908: u64 = profile_read((*s).ctx, v10907, 4 as u64);
    let mut v10909: u32 = ((*s).v10720 as u64)
        .wrapping_add(2948936976 as u64 as u64) as u32;
    let mut v10910: u64 = v10909 as u64;
    profile_write((*s).ctx, (*s).v780, 4 as u64, v10910);
    profile_write((*s).ctx, (*s).v23, 8 as u64, v10791);
    profile_write((*s).ctx, (*s).v931, 8 as u64, v10859);
    let mut v10914: u64 = v10908
        & 4294967295 as u64 as u64;
    let mut v10915: u8 = ((v10914 == 216 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v10915 != 0 {
        return 18 as u32
    } else {
        (*s).v68 = 170935 as u64 as u64;
        return 2 as u32;
    };
}
