#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_prefix_material_4b8c23_state};

pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
#[inline]
unsafe fn _OSSwapInt16(mut _data: u16) -> u16 {
    return ((_data as i32) << 8 as i32
        | _data as i32 >> 8 as i32) as u16;
}
#[inline]
unsafe fn _OSSwapInt32(mut _data: u32) -> u32 {
    _data = _data.swap_bytes() as u32;
    return _data;
}
#[inline]
unsafe fn _OSSwapInt64(mut _data: u64) -> u64 {
    return _data.swap_bytes();
}
pub(crate) unsafe fn temari_spc_prefix_material_4b8c23_chunk_3(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_prefix_material_4b8c23_state,
) -> u32 {
    let mut v4418: u64 = (*s).v4417 >> 2 as u64;
    let mut v4419: u32 = v4418 as u32;
    let mut v4420: u64 = v4418 & (4294967295 as u64);
    let mut v4421: u32 = ((*s).v4370 as u64
        ^ (286738332 as u64)) as u32;
    let mut v4422: u64 = v4421 as u64;
    let mut v4423: u64 = (*s).v4371 << 32 as u64;
    let mut v4424: u64 = v4423 | v4422;
    let mut v4425: u64 = v4424 >> 2 as u64;
    let mut v4426: u32 = v4425 as u32;
    let mut v4427: u32 = ((*s).v4370 as u64
        ^ (268435456 as u64)) as u32;
    let mut v4428: u64 = v4427 as u64;
    let mut v4429: u32 = ((*s).v4370 as u64
        ^ (18302876 as u64)) as u32;
    let mut v4430: u64 = v4429 as u64;
    let mut v4431: u64 = v4430 << 32 as u64;
    let mut v4432: u64 = v4431 | v4428;
    let mut v4433: u64 = v4432 >> 27 as u64;
    let mut v4434: u32 = ((*s).v4411 as u64)
        .wrapping_add((*s).v4238 as u64) as u32;
    let mut v4435: u32 = (((*s).v4410 as u64) << 1 as u64)
        as u32;
    let mut v4436: u32 = v4435 & 3975804766u32;
    let mut v4437: u32 = v4434.wrapping_add(v4436);
    let mut v4438: u32 = v4433 as u32;
    let mut v4439: u32 = v4437.wrapping_add(v4438);
    let mut v4440: u32 = v4439.wrapping_add(3555051047u32);
    let mut v4441: u32 = v4439 << 1 as u64;
    let mut v4442: u32 = v4441.wrapping_add(2815134798u32);
    let mut v4443: u32 = v4442 & 3308839662u32;
    let mut v4444: u32 = v4440.wrapping_sub(v4443);
    let mut v4445: u64 = prefix_read_sized::<8>(ctx, (*s).v22);
    let mut v4446: u64 = v4445
        .wrapping_add(16 as u64);
    let mut v4447: u64 = prefix_read_sized::<4>(ctx, v4446);
    let mut v4448: u64 = v4445
        .wrapping_add(48 as u64);
    let mut v4449: u64 = prefix_read_sized::<4>(ctx, v4448);
    let mut v4450: u64 = v4445
        .wrapping_add(36 as u64);
    let mut v4451: u64 = prefix_read_sized::<4>(ctx, v4450);
    let mut v4452: u32 = v4444.wrapping_add(1654419831u32);
    let mut v4453: u64 = v4445
        .wrapping_add(56 as u64);
    let mut v4454: u64 = prefix_read_sized::<4>(ctx, v4453);
    let mut v4455: u32 = v4449 as u32;
    let mut v4456: u32 = v4455 << 1 as u64;
    let mut v4457: u32 = v4456 & 4033418362u32;
    let mut v4458: u32 = v4455.wrapping_add(2016709181u32);
    let mut v4459: u32 = v4458.wrapping_sub(v4457);
    let mut v4460: u64 = v4451 ^ v4447;
    let mut v4461: u64 = v4460 ^ v4454;
    let mut v4462: u32 = v4461 as u32;
    let mut v4463: u32 = v4459 ^ v4462;
    let mut v4464: u32 = v4463 ^ 2016709181u32;
    let mut v4465: u64 = v4464 as u64;
    let mut v4466: u64 = v4463 as u64;
    let mut v4467: u64 = v4465 << 33 as u64;
    let mut v4468: u64 = v4466 << 1 as u64;
    let mut v4469: u64 = v4467 | v4468;
    let mut v4470: u64 = v4469 >> 32 as u64;
    prefix_write_sized::<4>(ctx, v4448, v4470);
    let mut v4472: u32 = v4452 ^ 1610612736u32;
    let mut v4473: u64 = v4472 as u64;
    let mut v4474: u32 = v4452 ^ 43807095u32;
    let mut v4475: u64 = v4474 as u64;
    let mut v4476: u32 = ((*s).v4370 as u64 ^ (*s).v4379 as u64)
        as u32;
    let mut v4477: u32 = v4476 ^ v4419;
    let mut v4478: u32 = v4477 ^ 286738332u32;
    let mut v4479: u32 = v4470 as u32;
    let mut v4480: u32 = v4478.wrapping_add(v4479);
    let mut v4481: u32 = v4480 ^ 369090559u32;
    let mut v4482: u64 = v4475 << 32 as u64;
    let mut v4483: u64 = v4482 | v4473;
    let mut v4484: u64 = v4483 >> 27 as u64;
    let mut v4485: u32 = v4480 << 1 as u64;
    let mut v4486: u32 = v4485 & 738181118u32;
    let mut v4487: u32 = v4484 as u32;
    let mut v4488: u32 = ((*s).v4320 as u64)
        .wrapping_add(3026379223 as u64) as u32;
    let mut v4489: u32 = v4488.wrapping_add(v4481);
    let mut v4490: u32 = v4489.wrapping_add(v4486);
    let mut v4491: u32 = v4490.wrapping_add(v4487);
    let mut v4492: u32 = v4491 << 1 as u64;
    let mut v4493: u32 = v4492 & 1269771280u32;
    let mut v4494: u32 = v4491.wrapping_sub(v4493);
    let mut v4495: u32 = v4494.wrapping_add(634885640u32);
    let mut v4496: u64 = v4494 as u64;
    let mut v4497: u64 = prefix_read_sized::<8>(ctx, (*s).v22);
    let mut v4498: u64 = v4497
        .wrapping_add(20 as u64);
    let mut v4499: u64 = prefix_read_sized::<4>(ctx, v4498);
    let mut v4500: u64 = v4497
        .wrapping_add(52 as u64);
    let mut v4501: u64 = prefix_read_sized::<4>(ctx, v4500);
    let mut v4502: u64 = v4497
        .wrapping_add(40 as u64);
    let mut v4503: u64 = prefix_read_sized::<4>(ctx, v4502);
    let mut v4504: u64 = v4497
        .wrapping_add(60 as u64);
    let mut v4505: u64 = prefix_read_sized::<4>(ctx, v4504);
    let mut v4506: u32 = v4501 as u32;
    let mut v4507: u32 = v4506 << 1 as u64;
    let mut v4508: u32 = v4507 & 950150996u32;
    let mut v4509: u32 = v4506.wrapping_add(475075498u32);
    let mut v4510: u32 = v4509.wrapping_sub(v4508);
    let mut v4511: u64 = v4503 ^ v4499;
    let mut v4512: u64 = v4511 ^ v4505;
    let mut v4513: u32 = v4512 as u32;
    let mut v4514: u32 = v4510 ^ v4513;
    let mut v4515: u32 = v4514 ^ 475075498u32;
    let mut v4516: u64 = v4515 as u64;
    let mut v4517: u64 = v4514 as u64;
    let mut v4518: u64 = v4516 << 33 as u64;
    let mut v4519: u64 = v4517 << 1 as u64;
    let mut v4520: u64 = v4518 | v4519;
    let mut v4521: u64 = v4520 >> 32 as u64;
    let mut v4522: u32 = v4521 as u32;
    prefix_write_sized::<4>(ctx, v4500, v4521);
    let mut v4524: u32 = v4419 ^ v4426;
    let mut v4525: u32 = v4524 ^ v4452;
    let mut v4526: u32 = v4525 ^ 1654419831u32;
    let mut v4527: u32 = v4526.wrapping_add(v4522);
    let mut v4528: u32 = v4527 ^ 4160323007u32;
    let mut v4529: u32 = v4452 ^ 1654419828u32;
    let mut v4530: u64 = v4529 as u64;
    let mut v4531: u32 = 0u32.wrapping_sub(v4444);
    let mut v4532: u64 = v4531 as u64;
    let mut v4533: u64 = v4532 << 32 as u64;
    let mut v4534: u64 = v4533 | v4530;
    let mut v4535: u64 = v4534 >> 2 as u64;
    let mut v4536: u64 = v4535 ^ v4425;
    let mut v4537: u32 = v4536 as u32;
    let mut v4538: u32 = v4495 ^ 634885640u32;
    let mut v4539: u64 = v4538 as u64;
    let mut v4540: u64 = v4496 << 32 as u64;
    let mut v4541: u64 = v4540 | v4539;
    let mut v4542: u64 = v4541 >> 2 as u64;
    let mut v4543: u32 = v4495 ^ 536870912u32;
    let mut v4544: u64 = v4543 as u64;
    let mut v4545: u32 = v4495 ^ 98014728u32;
    let mut v4546: u64 = v4545 as u64;
    let mut v4547: u64 = v4546 << 32 as u64;
    let mut v4548: u64 = v4547 | v4544;
    let mut v4549: u64 = v4548 >> 27 as u64;
    let mut v4550: u32 = v4549 as u32;
    let mut v4551: u32 = (v4528 as u64).wrapping_add((*s).v4379 as u64)
        as u32;
    let mut v4552: u32 = v4527 << 1 as u64;
    let mut v4553: u32 = v4552 & 4025678718u32;
    let mut v4554: u32 = v4551.wrapping_add(v4553);
    let mut v4555: u32 = v4554.wrapping_add(v4550);
    let mut v4556: u32 = v4555 << 1 as u64;
    let mut v4557: u32 = v4556.wrapping_add(617777198u32);
    let mut v4558: u32 = v4557 & 1986605596u32;
    let mut v4559: u64 = prefix_read_sized::<8>(ctx, (*s).v22);
    let mut v4560: u64 = v4559
        .wrapping_add(56 as u64);
    let mut v4561: u64 = prefix_read_sized::<4>(ctx, v4560);
    let mut v4562: u64 = v4559
        .wrapping_add(24 as u64);
    let mut v4563: u64 = prefix_read_sized::<4>(ctx, v4562);
    let mut v4564: u64 = v4559
        .wrapping_add(44 as u64);
    let mut v4565: u64 = prefix_read_sized::<4>(ctx, v4564);
    let mut v4566: u64 = prefix_read_sized::<4>(ctx, v4559);
    let mut v4567: u32 = v4555.wrapping_add(228449573u32);
    let mut v4568: u32 = v4567.wrapping_sub(v4558);
    let mut v4569: u32 = v4561 as u32;
    let mut v4570: u32 = v4569 << 1 as u64;
    let mut v4571: u32 = v4570 & 1749329450u32;
    let mut v4572: u32 = v4569.wrapping_add(1948406549u32);
    let mut v4573: u32 = v4572.wrapping_sub(v4571);
    let mut v4574: u64 = v4565 ^ v4563;
    let mut v4575: u64 = v4574 ^ v4566;
    let mut v4576: u32 = v4575 as u32;
    let mut v4577: u32 = v4573 ^ v4576;
    let mut v4578: u32 = v4577 ^ 1948406549u32;
    let mut v4579: u64 = v4578 as u64;
    let mut v4580: u32 = v4570 & 3156823858u32;
    let mut v4581: u32 = v4569.wrapping_add(1578411929u32);
    let mut v4582: u32 = v4581.wrapping_sub(v4580);
    let mut v4583: u32 = v4582 ^ v4576;
    let mut v4584: u64 = v4583 as u64;
    let mut v4585: u64 = v4579 << 32 as u64;
    let mut v4586: u64 = v4585 | v4584;
    let mut v4587: u64 = v4586 >> 31 as u64;
    let mut v4588: u64 = v4587 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v4560, v4588);
    let mut v4590: u32 = v4495 ^ v4537;
    let mut v4591: u32 = v4590 ^ 634885640u32;
    let mut v4592: u32 = v4587 as u32;
    let mut v4593: u32 = v4591.wrapping_add(v4592);
    let mut v4594: u32 = v4593 ^ 1612445390u32;
    let mut v4595: u32 = v4594.wrapping_add(v4419);
    let mut v4596: u32 = v4593 << 1 as u64;
    let mut v4597: u32 = v4596 & 3224890780u32;
    let mut v4598: u32 = v4595.wrapping_add(v4597);
    let mut v4599: u64 = v4598 as u64;
    let mut v4600: u64 = prefix_read_sized::<8>(ctx, (*s).v22);
    let mut v4601: u64 = v4600
        .wrapping_add(60 as u64);
    let mut v4602: u64 = prefix_read_sized::<4>(ctx, v4601);
    let mut v4603: u64 = v4600
        .wrapping_add(28 as u64);
    let mut v4604: u64 = prefix_read_sized::<4>(ctx, v4603);
    let mut v4605: u64 = v4600
        .wrapping_add(48 as u64);
    let mut v4606: u64 = prefix_read_sized::<4>(ctx, v4605);
    let mut v4607: u64 = v4600
        .wrapping_add(4 as u64);
    let mut v4608: u64 = prefix_read_sized::<4>(ctx, v4607);
    let mut v4609: u64 = v4602 << 1 as u64;
    let mut v4610: u64 = v4609 & (3593676086 as u64);
    let mut v4611: u64 = v4602.wrapping_sub(v4610);
    let mut v4612: u32 = v4611 as u32;
    let mut v4613: u32 = v4612.wrapping_add(1796838043u32);
    let mut v4614: u64 = v4606 ^ v4604;
    let mut v4615: u64 = v4614 ^ v4608;
    let mut v4616: u32 = v4615 as u32;
    let mut v4617: u32 = v4613 ^ v4616;
    let mut v4618: u32 = v4617 ^ 1796838043u32;
    let mut v4619: u64 = v4618 as u64;
    let mut v4620: u64 = v4617 as u64;
    let mut v4621: u32 = v4568 ^ 53778702u32;
    let mut v4622: u64 = v4621 as u64;
    let mut v4623: u64 = v4622 << 32 as u64;
    let mut v4624: u32 = v4568 ^ 939524096u32;
    let mut v4625: u64 = v4624 as u64;
    let mut v4626: u64 = v4623 | v4625;
    let mut v4627: u64 = v4626 >> 27 as u64;
    let mut v4628: u64 = v4619 << 33 as u64;
    let mut v4629: u64 = v4620 << 1 as u64;
    let mut v4630: u64 = v4628 | v4629;
    let mut v4631: u64 = v4630 >> 32 as u64;
    prefix_write_sized::<4>(ctx, v4601, v4631);
    let mut v4633: u32 = v4627 as u32;
    let mut v4634: u32 = v4598.wrapping_add(v4633);
    let mut v4635: u32 = v4634.wrapping_add(38193928u32);
    let mut v4636: u64 = v4635 as u64;
    let mut v4637: u32 = v4634.wrapping_add(1783024392u32);
    let mut v4638: u64 = v4637 as u64;
    let mut v4639: u64 = prefix_read_sized::<8>(ctx, (*s).v92);
    let mut v4640: u64 = v4639
        .wrapping_add(8 as u64);
    let mut v4641: u64 = prefix_read_sized::<4>(ctx, v4640);
    let mut v4642: u32 = v4641 as u32;
    let mut v4643: u32 = v4426.wrapping_add(v4642);
    let mut v4644: u64 = v4542 ^ v4535;
    let mut v4645: u32 = v4644 as u32;
    let mut v4646: u32 = v4568 ^ v4645;
    let mut v4647: u32 = v4646 ^ 993302798u32;
    let mut v4648: u32 = v4631 as u32;
    let mut v4649: u32 = v4647.wrapping_add(v4648);
    let mut v4650: u32 = v4649 ^ 3992042879u32;
    let mut v4651: u32 = v4643.wrapping_add(v4650);
    let mut v4652: u64 = v4651 as u64;
    let mut v4653: u32 = v4649 << 1 as u64;
    let mut v4654: u32 = v4653 & 3689118462u32;
    let mut v4655: u32 = v4568 ^ 2u32;
    let mut v4656: u64 = v4655 as u64;
    let mut v4657: u64 = v4656 << 32 as u64;
    let mut v4658: u32 = v4568 ^ 993302796u32;
    let mut v4659: u64 = v4658 as u64;
    let mut v4660: u64 = v4657 | v4659;
    let mut v4661: u64 = v4660 >> 2 as u64;
    let mut v4662: u64 = v4636 << 37 as u64;
    let mut v4663: u64 = v4638 << 5 as u64;
    let mut v4664: u64 = v4662 | v4663;
    let mut v4665: u64 = v4664 >> 32 as u64;
    let mut v4666: u32 = v4665 as u32;
    let mut v4667: u32 = v4651.wrapping_add(3698394199u32);
    let mut v4668: u32 = v4667.wrapping_add(v4654);
    let mut v4669: u32 = v4668.wrapping_add(v4666);
    let mut v4670: u64 = v4669 as u64;
    prefix_write_sized::<4>(ctx, v4640, v4670);
    let mut v4672: u64 = v4639
        .wrapping_add(12 as u64);
    let mut v4673: u64 = prefix_read_sized::<4>(ctx, v4672);
    let mut v4674: u32 = v4673 as u32;
    let mut v4675: u32 = v4637.wrapping_add(v4674);
    let mut v4676: u64 = v4675 as u64;
    prefix_write_sized::<4>(ctx, v4672, v4676);
    let mut v4678: u64 = v4639
        .wrapping_add(16 as u64);
    let mut v4679: u64 = prefix_read_sized::<4>(ctx, v4678);
    let mut v4680: u64 = v4661.wrapping_add(v4679);
    let mut v4681: u64 = v4680 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v4678, v4681);
    let mut v4683: u64 = v4639
        .wrapping_add(20 as u64);
    let mut v4684: u64 = prefix_read_sized::<4>(ctx, v4683);
    let mut v4685: u64 = v4542.wrapping_add(v4684);
    let mut v4686: u64 = v4685 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v4683, v4686);
    let mut v4688: u64 = (*s)
        .v6
        .wrapping_add(18446744073709551432 as u64);
    let mut v4689: u64 = prefix_read_sized::<8>(ctx, v4688);
    let mut v4690: u64 = v4639
        .wrapping_add(24 as u64);
    let mut v4691: u64 = prefix_read_sized::<4>(ctx, v4690);
    let mut v4692: u64 = v4535.wrapping_add(v4691);
    let mut v4693: u64 = v4692 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v4690, v4693);
    let mut v4695: u64 = v4689
        .wrapping_add(4040 as u64);
    let mut v4696: u64 = v4695 & (4294967295 as u64);
    let mut v4697: u64 = (*s)
        .v6
        .wrapping_add(18446744073709537896 as u64);
    let mut v4698: u64 = prefix_read_sized::<4>(ctx, v4697);
    let mut v4699: u64 = v4698 & (4294967295 as u64);
    let mut v4700: u64 = prefix_read_sized::<8>(ctx, (*s).v19);
    let mut v4701: u64 = (*s)
        .v6
        .wrapping_add(18446744073709537396 as u64);
    let mut v4702: u64 = prefix_read_sized::<4>(ctx, v4701);
    let mut v4703: u64 = v4702 & (4294967295 as u64);
    let mut v4704: u64 = (*s)
        .v6
        .wrapping_add(18446744073709530536 as u64);
    let mut v4705: u64 = prefix_read_sized::<8>(ctx, v4704);
    let mut v4706: u64 = v4689 << 32 as u64;
    let mut v4707: u64 = v4706
        .wrapping_add(33578054320128 as u64);
    let mut v4708: u64 = (*s)
        .p1
        .wrapping_add(29520 as u64);
    let mut v4709: u64 = (v4707 as i64 >> 30 as u64)
        as u64;
    let mut v4710: u64 = v4708.wrapping_add(v4709);
    let mut v4711: u64 = prefix_read_sized::<4>(ctx, v4710);
    let mut v4712: u64 = v4711 << 32 as u64;
    let mut v4713: u64 = (v4712 as i64 >> 32 as u64)
        as u64;
    let mut v4714: u64 = (*s)
        .p1
        .wrapping_add(4951075 as u64);
    let mut v4715: u64 = v4714.wrapping_add(v4713);
    *(*s).p0 = 4294967296 as u64;
    *(*s).v0 = v4639;
    *(*s).v1 = v4699;
    *(*s).v2 = v4713;
    *(*s).v3 = v4715;
    *(*s).v4 = 8125550417163194164 as u64;
    *(*s).v5 = (*s).v6;
    *(*s).v7 = (*s).v8;
    *(*s).v9 = v4652;
    *(*s).v10 = v4599;
    *(*s).v11 = v4420;
    *(*s).v12 = v4703;
    *(*s).v13 = v4689;
    *(*s).v14 = v4705;
    *(*s).v15 = v4696;
    *(*s).v16 = v4700;
    *(*s).v17 = 0 as u64;
    *(*s).v18 = 2245 as u64;
    let mut v4734: u64 = v4715.wrapping_sub((*s).p1);
    (*s).result = v4734;
    return 0xffffffff as u32;
}
