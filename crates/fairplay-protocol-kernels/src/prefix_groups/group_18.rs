#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_prefix_continuation_2bdf2a_state};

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
pub(crate) unsafe fn temari_spc_prefix_continuation_2bdf2a_chunk_3(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_prefix_continuation_2bdf2a_state,
) -> u32 {
    let mut v4420: u64 = prefix_read_sized::<4>(ctx, (*s).v4419);
    let mut v4421: u64 = v4420 ^ (*s).v4413;
    let mut v4422: u32 = v4421 as u32;
    let mut v4423: u32 = v4422 & 2147483647u32;
    let mut v4424: u32 = v4423.wrapping_mul(2776553895u32);
    let mut v4425: u32 = (v4424 as u64 >> 16 as u64)
        as u32;
    let mut v4426: u32 = v4425 ^ v4424;
    let mut v4427: u32 = v4426.wrapping_mul(2776553895u32);
    let mut v4428: u32 = (v4427 as u64 >> 24 as u64)
        as u32;
    let mut v4429: u64 = v4428 as u64;
    let mut v4430: u64 = (*s).v4375.wrapping_add(v4429);
    let mut v4431: u64 = prefix_read_sized::<1>(ctx, v4430);
    let mut v4432: u64 = (*s)
        .v4361
        .wrapping_add(10967788065450451837 as u64);
    let mut v4433: u64 = prefix_read_sized::<1>(ctx, v4432);
    let mut v4434: u64 = v4433 ^ v4431;
    let mut v4435: u64 = (*s).v4381.wrapping_add(v4429);
    let mut v4436: u64 = prefix_read_sized::<1>(ctx, v4435);
    let mut v4437: u64 = v4434 ^ v4436;
    let mut v4438: u64 = (*s).v4385.wrapping_add(v4429);
    let mut v4439: u64 = prefix_read_sized::<1>(ctx, v4438);
    let mut v4440: u64 = v4437 ^ v4439;
    let mut v4441: u64 = v4429
        .wrapping_mul(123 as u64);
    let mut v4442: u64 = v4427 as u64;
    let mut v4443: u64 = v4440 ^ v4442;
    let mut v4444: u64 = v4443 ^ v4441;
    let mut v4445: u32 = v4444 as u32;
    let mut v4446: u32 = v4445 & 255u32;
    let mut v4447: u32 = v4446 ^ 4024286911u32;
    let mut v4448: u32 = v4445 << 1 as u64;
    let mut v4449: u32 = v4448 & 382u32;
    let mut v4450: u32 = v4449.wrapping_add(v4447);
    let mut v4451: u32 = v4450.wrapping_mul(5621u32);
    let mut v4452: u32 = v4451.wrapping_add(1108049759u32);
    let mut v4453: u64 = v4452 as u64;
    let mut v4454: u64 = v4453
        .wrapping_mul(2859588109 as u64);
    let mut v4455: u64 = v4454 >> 44 as u64;
    let mut v4456: u32 = v4455 as u32;
    let mut v4457: u32 = v4456.wrapping_mul(4294961144u32);
    let mut v4458: u32 = v4457.wrapping_add(v4452);
    let mut v4459: u64 = v4458 as u64;
    let mut v4460: u64 = (*s).v4407.wrapping_add(v4459);
    let mut v4461: u64 = prefix_read_sized::<1>(ctx, v4460);
    let mut v4462: u64 = (*s)
        .v4407
        .wrapping_add(3975 as u64);
    let mut v4463: u64 = v4461 & (255 as u64);
    prefix_write_sized::<1>(ctx, v4462, v4463);
    let mut v4465: u64 = (*s)
        .v4361
        .wrapping_add(43 as u64);
    let mut v4466: u64 = prefix_read_sized::<4>(ctx, (*s).v4419);
    let mut v4467: u64 = v4466 ^ v4465;
    let mut v4468: u32 = v4467 as u32;
    let mut v4469: u32 = v4468 & 2147483647u32;
    let mut v4470: u32 = v4469.wrapping_mul(2776553895u32);
    let mut v4471: u32 = (v4470 as u64 >> 16 as u64)
        as u32;
    let mut v4472: u32 = v4471 ^ v4470;
    let mut v4473: u32 = v4472.wrapping_mul(2776553895u32);
    let mut v4474: u32 = (v4473 as u64 >> 24 as u64)
        as u32;
    let mut v4475: u64 = v4474 as u64;
    let mut v4476: u64 = (*s).v4375.wrapping_add(v4475);
    let mut v4477: u64 = prefix_read_sized::<1>(ctx, v4476);
    let mut v4478: u64 = (*s)
        .v4361
        .wrapping_add(10967788065450451845 as u64);
    let mut v4479: u64 = prefix_read_sized::<1>(ctx, v4478);
    let mut v4480: u64 = prefix_read_sized::<1>(ctx, (*s).v633);
    let mut v4481: u64 = prefix_read_sized::<1>(ctx, (*s).v350);
    let mut v4482: u64 = v4481 ^ v4480;
    let mut v4483: u64 = v4475
        .wrapping_mul(123 as u64);
    let mut v4484: u64 = (*s).v4381.wrapping_add(v4475);
    let mut v4485: u64 = prefix_read_sized::<1>(ctx, v4484);
    let mut v4486: u64 = (*s).v4385.wrapping_add(v4475);
    let mut v4487: u64 = prefix_read_sized::<1>(ctx, v4486);
    let mut v4488: u64 = v4473 as u64;
    let mut v4489: u64 = v4479 ^ v4477;
    let mut v4490: u64 = v4489 ^ v4485;
    let mut v4491: u64 = v4490 ^ v4487;
    let mut v4492: u64 = v4491 ^ v4488;
    let mut v4493: u64 = v4492 ^ v4483;
    let mut v4494: u64 = v4493 & (255 as u64);
    let mut v4495: u64 = v4494 ^ (2129655362 as u64);
    let mut v4496: u64 = v4493 << 1 as u64;
    let mut v4497: u64 = v4496 & (132 as u64);
    let mut v4498: u64 = v4497.wrapping_add(v4495);
    let mut v4499: u32 = v4498 as u32;
    let mut v4500: u32 = v4499.wrapping_mul(5621u32);
    let mut v4501: u32 = v4500.wrapping_add(3608059904u32);
    let mut v4502: u64 = v4501 as u64;
    let mut v4503: u64 = v4502
        .wrapping_mul(2859588109 as u64);
    let mut v4504: u64 = v4503 >> 44 as u64;
    let mut v4505: u32 = v4504 as u32;
    let mut v4506: u32 = v4505.wrapping_mul(4294961144u32);
    let mut v4507: u32 = v4506.wrapping_add(v4501);
    let mut v4508: u64 = v4507 as u64;
    let mut v4509: u64 = (*s).v4407.wrapping_add(v4508);
    let mut v4510: u64 = prefix_read_sized::<1>(ctx, v4509);
    let mut v4511: u64 = (*s)
        .v4407
        .wrapping_add(2071 as u64);
    let mut v4512: u64 = v4510 & (255 as u64);
    prefix_write_sized::<1>(ctx, v4511, v4512);
    let mut v4514: u64 = prefix_read_sized::<8>(ctx, (*s).v179);
    let mut v4515: u64 = v4514
        .wrapping_add(8 as u64);
    let mut v4516: u64 = prefix_read_sized::<4>(ctx, (*s).v4419);
    let mut v4517: u64 = v4515 ^ v4516;
    let mut v4518: u32 = v4517 as u32;
    let mut v4519: u32 = v4518 & 2147483647u32;
    let mut v4520: u32 = v4519.wrapping_mul(2776553895u32);
    let mut v4521: u32 = (v4520 as u64 >> 16 as u64)
        as u32;
    let mut v4522: u32 = v4521 ^ v4520;
    let mut v4523: u32 = v4522.wrapping_mul(2776553895u32);
    let mut v4524: u32 = (v4523 as u64 >> 24 as u64)
        as u32;
    let mut v4525: u64 = v4524 as u64;
    let mut v4526: u64 = (*s).v4375.wrapping_add(v4525);
    let mut v4527: u64 = prefix_read_sized::<1>(ctx, v4526);
    let mut v4528: u64 = v4514
        .wrapping_add(10967788065450451810 as u64);
    let mut v4529: u64 = prefix_read_sized::<1>(ctx, v4528);
    let mut v4530: u64 = v4529 ^ v4527;
    let mut v4531: u64 = (*s).v4381.wrapping_add(v4525);
    let mut v4532: u64 = prefix_read_sized::<1>(ctx, v4531);
    let mut v4533: u64 = v4530 ^ v4532;
    let mut v4534: u64 = v4525
        .wrapping_mul(123 as u64);
    let mut v4535: u64 = (*s).v4385.wrapping_add(v4525);
    let mut v4536: u64 = prefix_read_sized::<1>(ctx, v4535);
    let mut v4537: u64 = v4533 ^ v4536;
    let mut v4538: u64 = v4523 as u64;
    let mut v4539: u64 = v4537 ^ v4538;
    let mut v4540: u64 = v4539 ^ v4534;
    let mut v4541: u64 = v4540 & (255 as u64);
    let mut v4542: u64 = v4541 ^ (1004396412 as u64);
    let mut v4543: u64 = v4540 << 1 as u64;
    let mut v4544: u64 = v4543 & (248 as u64);
    let mut v4545: u64 = v4544.wrapping_add(v4542);
    let mut v4546: u32 = v4545 as u32;
    let mut v4547: u32 = v4546.wrapping_mul(5621u32);
    let mut v4548: u32 = v4547.wrapping_add(2201790846u32);
    let mut v4549: u64 = v4548 as u64;
    let mut v4550: u64 = v4549
        .wrapping_mul(2859588109 as u64);
    let mut v4551: u64 = v4550 >> 44 as u64;
    let mut v4552: u32 = v4551 as u32;
    let mut v4553: u32 = v4552.wrapping_mul(4294961144u32);
    let mut v4554: u32 = v4553.wrapping_add(v4548);
    let mut v4555: u64 = v4554 as u64;
    let mut v4556: u64 = prefix_read_sized::<8>(ctx, (*s).v65);
    let mut v4557: u64 = v4556.wrapping_add(v4555);
    let mut v4558: u64 = prefix_read_sized::<1>(ctx, v4557);
    let mut v4559: u64 = v4556
        .wrapping_add(4104 as u64);
    let mut v4560: u64 = v4558 & (255 as u64);
    prefix_write_sized::<1>(ctx, v4559, v4560);
    let mut v4562: u64 = v4556
        .wrapping_add(5295 as u64);
    let mut v4563: u64 = v4482 & (255 as u64);
    let mut v4564: u64 = v4563 ^ (22 as u64);
    prefix_write_sized::<1>(ctx, v4562, v4564);
    let mut v4566: u64 = prefix_read_sized::<8>(ctx, (*s).v20);
    let mut v4567: u64 = v4566
        .wrapping_add(7 as u64);
    let mut v4568: u32 = v4567 as u32;
    let mut v4569: u32 = v4568.wrapping_mul(2776553895u32);
    let mut v4570: u32 = (v4569 as u64 >> 16 as u64)
        as u32;
    let mut v4571: u32 = v4570 ^ v4569;
    let mut v4572: u32 = v4571.wrapping_mul(2776553895u32);
    let mut v4573: u32 = (v4572 as u64 >> 24 as u64)
        as u32;
    let mut v4574: u64 = v4573 as u64;
    let mut v4575: u64 = prefix_read_sized::<8>(ctx, (*s).v30);
    let mut v4576: u64 = v4575.wrapping_add(v4574);
    let mut v4577: u64 = prefix_read_sized::<1>(ctx, v4576);
    let mut v4578: u64 = prefix_read_sized::<1>(ctx, v4567);
    let mut v4579: u64 = v4578 ^ v4577;
    let mut v4580: u64 = prefix_read_sized::<8>(ctx, (*s).v36);
    let mut v4581: u64 = v4580.wrapping_add(v4574);
    let mut v4582: u64 = prefix_read_sized::<1>(ctx, v4581);
    let mut v4583: u64 = v4579 ^ v4582;
    let mut v4584: u64 = v4574
        .wrapping_mul(3 as u64);
    let mut v4585: u64 = prefix_read_sized::<8>(ctx, (*s).v41);
    let mut v4586: u64 = v4585
        .wrapping_add(6 as u64);
    let mut v4587: u64 = v4586.wrapping_add(v4574);
    let mut v4588: u64 = prefix_read_sized::<1>(ctx, v4587);
    let mut v4589: u64 = v4583 ^ v4588;
    let mut v4590: u64 = v4572 as u64;
    let mut v4591: u64 = v4589 ^ v4590;
    let mut v4592: u64 = v4591 ^ v4584;
    let mut v4593: u64 = v4592 & (255 as u64);
    let mut v4594: u64 = v4593 ^ (2011159293 as u64);
    let mut v4595: u64 = v4592 << 1 as u64;
    let mut v4596: u64 = v4595 & (506 as u64);
    let mut v4597: u64 = v4596.wrapping_add(v4594);
    let mut v4598: u32 = v4597 as u32;
    let mut v4599: u32 = v4598.wrapping_mul(5621u32);
    let mut v4600: u32 = v4599.wrapping_add(3954532873u32);
    let mut v4601: u64 = v4600 as u64;
    let mut v4602: u64 = v4601
        .wrapping_mul(2859588109 as u64);
    let mut v4603: u64 = v4602 >> 44 as u64;
    let mut v4604: u32 = v4603 as u32;
    let mut v4605: u32 = v4604.wrapping_mul(4294961144u32);
    let mut v4606: u32 = v4605.wrapping_add(v4600);
    let mut v4607: u64 = v4606 as u64;
    let mut v4608: u64 = v4556.wrapping_add(v4607);
    let mut v4609: u64 = prefix_read_sized::<1>(ctx, v4608);
    let mut v4610: u64 = v4556
        .wrapping_add(4855 as u64);
    let mut v4611: u64 = v4609 & (255 as u64);
    prefix_write_sized::<1>(ctx, v4610, v4611);
    let mut v4613: u64 = prefix_read_sized::<8>(ctx, (*s).v114);
    let mut v4614: u64 = v4613
        .wrapping_add(8 as u64);
    let mut v4615: u64 = prefix_read_sized::<8>(ctx, (*s).v116);
    let mut v4616: u64 = prefix_read_sized::<4>(ctx, v4615);
    let mut v4617: u64 = v4616 << 32 as u64;
    let mut v4618: u64 = (v4617 as i64 >> 32 as u64)
        as u64;
    let mut v4619: u64 = prefix_read_sized::<8>(ctx, (*s).v4312);
    let mut v4620: u64 = v4618
        & (18446744072878375108 as u64);
    let mut v4621: u64 = v4620.wrapping_add(v4619);
    let mut v4622: u64 = prefix_read_sized::<4>(ctx, v4621);
    let mut v4623: u64 = v4622 ^ v4614;
    let mut v4624: u32 = v4623 as u32;
    let mut v4625: u32 = v4624 & 2147483647u32;
    let mut v4626: u32 = v4625.wrapping_mul(2776553895u32);
    let mut v4627: u32 = (v4626 as u64 >> 16 as u64)
        as u32;
    let mut v4628: u32 = v4627 ^ v4626;
    let mut v4629: u32 = v4628.wrapping_mul(2776553895u32);
    let mut v4630: u32 = (v4629 as u64 >> 24 as u64)
        as u32;
    let mut v4631: u64 = v4630 as u64;
    let mut v4632: u64 = (*s)
        .v6
        .wrapping_add(18446744073709540496 as u64);
    let mut v4633: u64 = prefix_read_sized::<8>(ctx, v4632);
    let mut v4634: u64 = v4633.wrapping_add(v4631);
    let mut v4635: u64 = prefix_read_sized::<1>(ctx, v4634);
    let mut v4636: u64 = v4631
        .wrapping_mul(239 as u64);
    let mut v4637: u64 = prefix_read_sized::<1>(ctx, v4614);
    let mut v4638: u64 = v4637 ^ v4635;
    let mut v4639: u64 = (*s)
        .v6
        .wrapping_add(18446744073709540480 as u64);
    let mut v4640: u64 = prefix_read_sized::<8>(ctx, v4639);
    let mut v4641: u64 = v4640.wrapping_add(v4631);
    let mut v4642: u64 = prefix_read_sized::<1>(ctx, v4641);
    let mut v4643: u64 = v4638 ^ v4642;
    let mut v4644: u64 = (*s)
        .v6
        .wrapping_add(18446744073709540488 as u64);
    let mut v4645: u64 = prefix_read_sized::<8>(ctx, v4644);
    let mut v4646: u64 = v4645
        .wrapping_add(3 as u64);
    let mut v4647: u64 = v4646.wrapping_add(v4631);
    let mut v4648: u64 = prefix_read_sized::<1>(ctx, v4647);
    let mut v4649: u64 = v4643 ^ v4648;
    let mut v4650: u64 = v4629 as u64;
    let mut v4651: u64 = v4649 ^ v4650;
    let mut v4652: u64 = v4651 ^ v4636;
    let mut v4653: u64 = v4652 & (255 as u64);
    let mut v4654: u64 = v4653 ^ (2147339695 as u64);
    let mut v4655: u64 = v4652 << 1 as u64;
    let mut v4656: u64 = v4655 & (350 as u64);
    let mut v4657: u64 = v4656.wrapping_add(v4654);
    let mut v4658: u32 = v4657 as u32;
    let mut v4659: u32 = v4658.wrapping_mul(5621u32);
    let mut v4660: u32 = v4659.wrapping_add(2988671919u32);
    let mut v4661: u64 = v4660 as u64;
    let mut v4662: u64 = v4661
        .wrapping_mul(2859588109 as u64);
    let mut v4663: u64 = v4662 >> 44 as u64;
    let mut v4664: u32 = v4663 as u32;
    let mut v4665: u32 = v4664.wrapping_mul(4294961144u32);
    let mut v4666: u32 = v4665.wrapping_add(v4660);
    let mut v4667: u64 = v4666 as u64;
    let mut v4668: u64 = v4556.wrapping_add(v4667);
    let mut v4669: u64 = prefix_read_sized::<1>(ctx, v4668);
    let mut v4670: u64 = v4556
        .wrapping_add(5348 as u64);
    let mut v4671: u64 = v4669 & (255 as u64);
    prefix_write_sized::<1>(ctx, v4670, v4671);
    let mut v4673: u64 = prefix_read_sized::<8>(ctx, (*s).v179);
    let mut v4674: u64 = v4673
        .wrapping_add(13 as u64);
    let mut v4675: u64 = v4618
        & (18446744072172073052 as u64);
    let mut v4676: u64 = v4675.wrapping_add(v4619);
    let mut v4677: u64 = prefix_read_sized::<4>(ctx, v4676);
    let mut v4678: u64 = v4674 ^ v4677;
    let mut v4679: u32 = v4678 as u32;
    let mut v4680: u32 = v4679 & 2147483647u32;
    let mut v4681: u32 = v4680.wrapping_mul(2776553895u32);
    let mut v4682: u32 = (v4681 as u64 >> 16 as u64)
        as u32;
    let mut v4683: u32 = v4682 ^ v4681;
    let mut v4684: u32 = v4683.wrapping_mul(2776553895u32);
    let mut v4685: u32 = (v4684 as u64 >> 24 as u64)
        as u32;
    let mut v4686: u64 = v4685 as u64;
    let mut v4687: u64 = prefix_read_sized::<8>(ctx, (*s).v3559);
    let mut v4688: u64 = v4687.wrapping_add(v4686);
    let mut v4689: u64 = prefix_read_sized::<1>(ctx, v4688);
    let mut v4690: u64 = v4645
        & (18446744073709551360 as u64);
    let mut v4691: u64 = v4686
        .wrapping_mul(123 as u64);
    let mut v4692: u64 = v4673
        .wrapping_add(10967788065450451815 as u64);
    let mut v4693: u64 = prefix_read_sized::<1>(ctx, v4692);
    let mut v4694: u64 = prefix_read_sized::<8>(ctx, (*s).v3566);
    let mut v4695: u64 = v4694.wrapping_add(v4686);
    let mut v4696: u64 = prefix_read_sized::<1>(ctx, v4695);
    let mut v4697: u64 = prefix_read_sized::<8>(ctx, (*s).v3571);
    let mut v4698: u64 = v4697.wrapping_add(v4686);
    let mut v4699: u64 = prefix_read_sized::<1>(ctx, v4698);
    let mut v4700: u64 = v4684 as u64;
    let mut v4701: u64 = v4693 ^ v4689;
    let mut v4702: u64 = v4701 ^ v4696;
    let mut v4703: u64 = v4702 ^ v4699;
    let mut v4704: u64 = v4703 ^ v4700;
    let mut v4705: u64 = v4704 ^ v4691;
    let mut v4706: u32 = v4705 as u32;
    let mut v4707: u32 = v4706 & 255u32;
    let mut v4708: u32 = v4707 ^ 4207804015u32;
    let mut v4709: u32 = v4706 << 1 as u64;
    let mut v4710: u32 = v4709 & 222u32;
    let mut v4711: u32 = v4710.wrapping_add(v4708);
    let mut v4712: u32 = v4711.wrapping_mul(5621u32);
    let mut v4713: u32 = v4712.wrapping_add(350559215u32);
    let mut v4714: u64 = v4713 as u64;
    let mut v4715: u64 = v4714
        .wrapping_mul(2859588109 as u64);
    let mut v4716: u64 = v4715 >> 44 as u64;
    let mut v4717: u32 = v4716 as u32;
    let mut v4718: u32 = v4717.wrapping_mul(4294961144u32);
    let mut v4719: u32 = v4718.wrapping_add(v4713);
    let mut v4720: u64 = v4719 as u64;
    let mut v4721: u64 = prefix_read_sized::<8>(ctx, (*s).v65);
    let mut v4722: u64 = v4721.wrapping_add(v4720);
    let mut v4723: u64 = prefix_read_sized::<1>(ctx, v4722);
    let mut v4724: u64 = v4721
        .wrapping_add(3353 as u64);
    let mut v4725: u64 = v4723 & (255 as u64);
    prefix_write_sized::<1>(ctx, v4724, v4725);
    let mut v4727: u64 = prefix_read_sized::<8>(ctx, (*s).v20);
    let mut v4728: u64 = v4727
        .wrapping_add(16 as u64);
    let mut v4729: u32 = v4728 as u32;
    let mut v4730: u32 = v4729.wrapping_mul(2776553895u32);
    let mut v4731: u32 = (v4730 as u64 >> 16 as u64)
        as u32;
    let mut v4732: u32 = v4731 ^ v4730;
    let mut v4733: u32 = v4732.wrapping_mul(2776553895u32);
    let mut v4734: u32 = (v4733 as u64 >> 24 as u64)
        as u32;
    let mut v4735: u64 = v4734 as u64;
    let mut v4736: u64 = prefix_read_sized::<8>(ctx, (*s).v30);
    let mut v4737: u64 = v4736.wrapping_add(v4735);
    let mut v4738: u64 = prefix_read_sized::<1>(ctx, v4737);
    let mut v4739: u64 = v4735
        .wrapping_mul(3 as u64);
    let mut v4740: u64 = prefix_read_sized::<1>(ctx, v4728);
    let mut v4741: u64 = prefix_read_sized::<8>(ctx, (*s).v36);
    let mut v4742: u64 = v4741.wrapping_add(v4735);
    let mut v4743: u64 = prefix_read_sized::<1>(ctx, v4742);
    let mut v4744: u64 = v4586.wrapping_add(v4735);
    let mut v4745: u64 = prefix_read_sized::<1>(ctx, v4744);
    let mut v4746: u64 = v4733 as u64;
    let mut v4747: u64 = v4740 ^ v4738;
    let mut v4748: u64 = v4747 ^ v4743;
    let mut v4749: u64 = v4748 ^ v4745;
    let mut v4750: u64 = v4749 ^ v4746;
    let mut v4751: u64 = v4750 ^ v4739;
    let mut v4752: u64 = v4751 & (255 as u64);
    let mut v4753: u64 = v4752 ^ (1467416308 as u64);
    let mut v4754: u64 = v4751 << 1 as u64;
    let mut v4755: u64 = v4754 & (488 as u64);
    let mut v4756: u64 = v4755.wrapping_add(v4753);
    let mut v4757: u32 = v4756 as u32;
    let mut v4758: u32 = v4757.wrapping_mul(5621u32);
    let mut v4759: u32 = v4758.wrapping_add(2317136806u32);
    let mut v4760: u64 = v4759 as u64;
    let mut v4761: u64 = v4760
        .wrapping_mul(2859588109 as u64);
    let mut v4762: u64 = v4761 >> 44 as u64;
    let mut v4763: u32 = v4762 as u32;
    let mut v4764: u32 = v4763.wrapping_mul(4294961144u32);
    let mut v4765: u32 = v4764.wrapping_add(v4759);
    let mut v4766: u64 = v4765 as u64;
    let mut v4767: u64 = v4721.wrapping_add(v4766);
    let mut v4768: u64 = prefix_read_sized::<1>(ctx, v4767);
    let mut v4769: u64 = v4721
        .wrapping_add(4324 as u64);
    let mut v4770: u64 = v4768 & (255 as u64);
    prefix_write_sized::<1>(ctx, v4769, v4770);
    let mut v4772: u64 = v4673
        .wrapping_add(39 as u64);
    let mut v4773: u64 = prefix_read_sized::<4>(ctx, v4615);
    let mut v4774: u64 = v4773 << 32 as u64;
    let mut v4775: u64 = (v4774 as i64 >> 32 as u64)
        as u64;
    let mut v4776: u64 = prefix_read_sized::<8>(ctx, (*s).v123);
    let mut v4777: u64 = prefix_read_sized::<8>(ctx, v4776);
    let mut v4778: u64 = v4775
        & (18446744072172073052 as u64);
    let mut v4779: u64 = v4778.wrapping_add(v4777);
    let mut v4780: u64 = prefix_read_sized::<4>(ctx, v4779);
    let mut v4781: u64 = v4780 ^ v4772;
    let mut v4782: u32 = v4781 as u32;
    let mut v4783: u32 = v4782 & 2147483647u32;
    let mut v4784: u32 = v4783.wrapping_mul(2776553895u32);
    let mut v4785: u32 = (v4784 as u64 >> 16 as u64)
        as u32;
    let mut v4786: u32 = v4785 ^ v4784;
    let mut v4787: u32 = v4786.wrapping_mul(2776553895u32);
    let mut v4788: u32 = (v4787 as u64 >> 24 as u64)
        as u32;
    let mut v4789: u64 = v4788 as u64;
    let mut v4790: u64 = v4687.wrapping_add(v4789);
    let mut v4791: u64 = prefix_read_sized::<1>(ctx, v4790);
    let mut v4792: u64 = v4673
        .wrapping_add(10967788065450451841 as u64);
    let mut v4793: u64 = prefix_read_sized::<1>(ctx, v4792);
    let mut v4794: u64 = v4694.wrapping_add(v4789);
    let mut v4795: u64 = prefix_read_sized::<1>(ctx, v4794);
    let mut v4796: u64 = v4697.wrapping_add(v4789);
    let mut v4797: u64 = prefix_read_sized::<1>(ctx, v4796);
    let mut v4798: u64 = v4789
        .wrapping_mul(123 as u64);
    let mut v4799: u64 = v4787 as u64;
    let mut v4800: u64 = v4793 ^ v4791;
    let mut v4801: u64 = v4800 ^ v4795;
    let mut v4802: u64 = v4801 ^ v4797;
    let mut v4803: u64 = v4802 ^ v4799;
    let mut v4804: u64 = v4803 ^ v4798;
    let mut v4805: u64 = v4804 & (255 as u64);
    let mut v4806: u64 = v4805 ^ (1609785198 as u64);
    let mut v4807: u64 = v4804 << 1 as u64;
    let mut v4808: u64 = v4807 & (220 as u64);
    let mut v4809: u64 = v4808.wrapping_add(v4806);
    let mut v4810: u32 = v4809 as u32;
    let mut v4811: u32 = v4810.wrapping_mul(5621u32);
    let mut v4812: u32 = v4811.wrapping_add(925523172u32);
    let mut v4813: u64 = v4812 as u64;
    let mut v4814: u64 = v4813
        .wrapping_mul(2859588109 as u64);
    let mut v4815: u64 = v4814 >> 44 as u64;
    let mut v4816: u32 = v4815 as u32;
    let mut v4817: u32 = v4816.wrapping_mul(4294961144u32);
    let mut v4818: u32 = v4817.wrapping_add(v4812);
    let mut v4819: u64 = v4818 as u64;
    let mut v4820: u64 = v4721.wrapping_add(v4819);
    let mut v4821: u64 = prefix_read_sized::<1>(ctx, v4820);
    let mut v4822: u64 = v4721
        .wrapping_add(4195 as u64);
    let mut v4823: u64 = v4821 & (255 as u64);
    prefix_write_sized::<1>(ctx, v4822, v4823);
    let mut v4825: u64 = prefix_read_sized::<8>(ctx, (*s).v114);
    let mut v4826: u64 = v4825
        .wrapping_add(1 as u64);
    let mut v4827: u64 = v4775
        & (18446744072878375108 as u64);
    let mut v4828: u64 = v4827.wrapping_add(v4777);
    let mut v4829: u64 = prefix_read_sized::<4>(ctx, v4828);
    let mut v4830: u64 = v4826 ^ v4829;
    let mut v4831: u64 = prefix_read_sized::<1>(ctx, (*s).v584);
    let mut v4832: u64 = prefix_read_sized::<1>(ctx, (*s).v507);
    let mut v4833: u64 = v4832 ^ v4831;
    let mut v4834: u32 = v4830 as u32;
    let mut v4835: u32 = v4834 & 2147483647u32;
    let mut v4836: u32 = v4835.wrapping_mul(2776553895u32);
    let mut v4837: u32 = (v4836 as u64 >> 16 as u64)
        as u32;
    let mut v4838: u32 = v4837 ^ v4836;
    let mut v4839: u32 = v4838.wrapping_mul(2776553895u32);
    let mut v4840: u32 = (v4839 as u64 >> 24 as u64)
        as u32;
    let mut v4841: u64 = v4840 as u64;
    let mut v4842: u64 = prefix_read_sized::<8>(ctx, v4632);
    let mut v4843: u64 = v4842.wrapping_add(v4841);
    let mut v4844: u64 = prefix_read_sized::<1>(ctx, v4843);
    let mut v4845: u64 = v4841
        .wrapping_mul(239 as u64);
    let mut v4846: u64 = prefix_read_sized::<1>(ctx, v4826);
    let mut v4847: u64 = prefix_read_sized::<8>(ctx, v4639);
    let mut v4848: u64 = v4847.wrapping_add(v4841);
    let mut v4849: u64 = prefix_read_sized::<1>(ctx, v4848);
    let mut v4850: u64 = prefix_read_sized::<8>(ctx, v4644);
    let mut v4851: u64 = v4850
        .wrapping_add(3 as u64);
    let mut v4852: u64 = v4851.wrapping_add(v4841);
    let mut v4853: u64 = prefix_read_sized::<1>(ctx, v4852);
    let mut v4854: u64 = v4839 as u64;
    let mut v4855: u64 = v4846 ^ v4844;
    let mut v4856: u64 = v4855 ^ v4849;
    let mut v4857: u64 = v4856 ^ v4854;
    let mut v4858: u64 = v4857 ^ v4853;
    let mut v4859: u64 = v4858 ^ v4845;
    let mut v4860: u32 = v4859 as u32;
    let mut v4861: u32 = v4860 & 255u32;
    let mut v4862: u32 = v4861 ^ 3934191608u32;
    let mut v4863: u32 = v4860 << 1 as u64;
    let mut v4864: u32 = v4863 & 496u32;
    let mut v4865: u32 = v4864.wrapping_add(v4862);
    let mut v4866: u32 = v4865.wrapping_mul(5621u32);
    let mut v4867: u32 = v4866.wrapping_add(727606994u32);
    let mut v4868: u64 = v4867 as u64;
    let mut v4869: u64 = v4868
        .wrapping_mul(2859588109 as u64);
    let mut v4870: u64 = v4869 >> 44 as u64;
    let mut v4871: u32 = v4870 as u32;
    let mut v4872: u32 = v4871.wrapping_mul(4294961144u32);
    let mut v4873: u32 = v4872.wrapping_add(v4867);
    let mut v4874: u64 = v4873 as u64;
    let mut v4875: u64 = prefix_read_sized::<8>(ctx, (*s).v65);
    let mut v4876: u64 = v4875.wrapping_add(v4874);
    let mut v4877: u64 = prefix_read_sized::<1>(ctx, v4876);
    let mut v4878: u64 = v4875
        .wrapping_add(4817 as u64);
    let mut v4879: u64 = v4877 & (255 as u64);
    prefix_write_sized::<1>(ctx, v4878, v4879);
    let mut v4881: u64 = v4825
        .wrapping_add(11 as u64);
    let mut v4882: u64 = prefix_read_sized::<4>(ctx, v4828);
    let mut v4883: u64 = v4882 ^ v4881;
    let mut v4884: u32 = v4883 as u32;
    let mut v4885: u32 = v4884 & 2147483647u32;
    let mut v4886: u32 = v4885.wrapping_mul(2776553895u32);
    let mut v4887: u32 = (v4886 as u64 >> 16 as u64)
        as u32;
    let mut v4888: u32 = v4887 ^ v4886;
    let mut v4889: u32 = v4888.wrapping_mul(2776553895u32);
    let mut v4890: u32 = (v4889 as u64 >> 24 as u64)
        as u32;
    let mut v4891: u64 = v4890 as u64;
    let mut v4892: u64 = v4842.wrapping_add(v4891);
    let mut v4893: u64 = prefix_read_sized::<1>(ctx, v4892);
    let mut v4894: u64 = v4891
        .wrapping_mul(239 as u64);
    let mut v4895: u64 = prefix_read_sized::<1>(ctx, v4881);
    let mut v4896: u64 = v4847.wrapping_add(v4891);
    let mut v4897: u64 = prefix_read_sized::<1>(ctx, v4896);
    let mut v4898: u64 = v4851.wrapping_add(v4891);
    let mut v4899: u64 = prefix_read_sized::<1>(ctx, v4898);
    let mut v4900: u64 = v4889 as u64;
    let mut v4901: u64 = v4895 ^ v4893;
    let mut v4902: u64 = v4901 ^ v4897;
    let mut v4903: u64 = v4902 ^ v4899;
    let mut v4904: u64 = v4903 ^ v4900;
    let mut v4905: u64 = v4904 ^ v4894;
    let mut v4906: u64 = v4905 & (255 as u64);
    let mut v4907: u64 = v4906 ^ (1005879006 as u64);
    let mut v4908: u64 = v4905 << 1 as u64;
    let mut v4909: u64 = v4908 & (444 as u64);
    let mut v4910: u64 = v4909.wrapping_add(v4907);
    let mut v4911: u32 = v4910 as u32;
    let mut v4912: u32 = v4911.wrapping_mul(5621u32);
    let mut v4913: u32 = v4912.wrapping_add(2458064564u32);
    let mut v4914: u64 = v4913 as u64;
    let mut v4915: u64 = v4914
        .wrapping_mul(2859588109 as u64);
    let mut v4916: u64 = v4915 >> 44 as u64;
    let mut v4917: u32 = v4916 as u32;
    let mut v4918: u32 = v4917.wrapping_mul(4294961144u32);
    let mut v4919: u32 = v4918.wrapping_add(v4913);
    let mut v4920: u64 = v4919 as u64;
    let mut v4921: u64 = v4875.wrapping_add(v4920);
    let mut v4922: u64 = prefix_read_sized::<1>(ctx, v4921);
    let mut v4923: u64 = v4875
        .wrapping_add(1851 as u64);
    let mut v4924: u64 = v4922 & (255 as u64);
    prefix_write_sized::<1>(ctx, v4923, v4924);
    let mut v4926: u64 = v4875
        .wrapping_add(1578 as u64);
    let mut v4927: u64 = v4833 & (255 as u64);
    let mut v4928: u64 = v4927 ^ (51 as u64);
    prefix_write_sized::<1>(ctx, v4926, v4928);
    let mut v4930: u64 = prefix_read_sized::<8>(ctx, (*s).v179);
    let mut v4931: u64 = v4930
        .wrapping_add(6 as u64);
    let mut v4932: u64 = prefix_read_sized::<8>(ctx, (*s).v116);
    let mut v4933: u64 = prefix_read_sized::<4>(ctx, v4932);
    let mut v4934: u64 = v4933 << 32 as u64;
    let mut v4935: u64 = (v4934 as i64 >> 32 as u64)
        as u64;
    let mut v4936: u64 = prefix_read_sized::<8>(ctx, (*s).v123);
    let mut v4937: u64 = prefix_read_sized::<8>(ctx, v4936);
    let mut v4938: u64 = v4935
        & (18446744072172073052 as u64);
    let mut v4939: u64 = v4938.wrapping_add(v4937);
    let mut v4940: u64 = prefix_read_sized::<4>(ctx, v4939);
    let mut v4941: u64 = v4940 ^ v4931;
    let mut v4942: u32 = v4941 as u32;
    let mut v4943: u32 = v4942 & 2147483647u32;
    let mut v4944: u32 = v4943.wrapping_mul(2776553895u32);
    let mut v4945: u32 = (v4944 as u64 >> 16 as u64)
        as u32;
    let mut v4946: u32 = v4945 ^ v4944;
    let mut v4947: u32 = v4946.wrapping_mul(2776553895u32);
    let mut v4948: u32 = (v4947 as u64 >> 24 as u64)
        as u32;
    let mut v4949: u64 = v4948 as u64;
    let mut v4950: u64 = prefix_read_sized::<8>(ctx, (*s).v3559);
    let mut v4951: u64 = v4950.wrapping_add(v4949);
    let mut v4952: u64 = prefix_read_sized::<1>(ctx, v4951);
    let mut v4953: u64 = v4930
        .wrapping_add(10967788065450451808 as u64);
    let mut v4954: u64 = prefix_read_sized::<1>(ctx, v4953);
    let mut v4955: u64 = prefix_read_sized::<8>(ctx, (*s).v3566);
    let mut v4956: u64 = v4955.wrapping_add(v4949);
    let mut v4957: u64 = prefix_read_sized::<1>(ctx, v4956);
    let mut v4958: u64 = v4697.wrapping_add(v4949);
    let mut v4959: u64 = prefix_read_sized::<1>(ctx, v4958);
    let mut v4960: u64 = v4949
        .wrapping_mul(123 as u64);
    let mut v4961: u64 = v4947 as u64;
    let mut v4962: u64 = v4954 ^ v4952;
    let mut v4963: u64 = v4962 ^ v4957;
    let mut v4964: u64 = v4963 ^ v4959;
    let mut v4965: u64 = v4964 ^ v4961;
    let mut v4966: u64 = v4965 ^ v4960;
    let mut v4967: u64 = v4966 & (255 as u64);
    let mut v4968: u64 = v4967 ^ (1992130167 as u64);
    let mut v4969: u64 = v4966 << 1 as u64;
    let mut v4970: u64 = v4969 & (238 as u64);
    let mut v4971: u64 = v4970.wrapping_add(v4968);
    let mut v4972: u32 = v4971 as u32;
    let mut v4973: u32 = v4972.wrapping_mul(5621u32);
    let mut v4974: u32 = v4973.wrapping_add(3543067719u32);
    let mut v4975: u64 = v4974 as u64;
    let mut v4976: u64 = v4975
        .wrapping_mul(2859588109 as u64);
    let mut v4977: u64 = v4976 >> 44 as u64;
    let mut v4978: u32 = v4977 as u32;
    let mut v4979: u32 = v4978.wrapping_mul(4294961144u32);
    let mut v4980: u32 = v4979.wrapping_add(v4974);
    let mut v4981: u64 = v4980 as u64;
    let mut v4982: u64 = v4875.wrapping_add(v4981);
    let mut v4983: u64 = prefix_read_sized::<1>(ctx, v4982);
    let mut v4984: u64 = v4875
        .wrapping_add(5166 as u64);
    let mut v4985: u64 = v4983 & (255 as u64);
    prefix_write_sized::<1>(ctx, v4984, v4985);
    let mut v4987: u64 = v4930
        .wrapping_add(24 as u64);
    let mut v4988: u64 = prefix_read_sized::<4>(ctx, v4939);
    let mut v4989: u64 = v4988 ^ v4987;
    let mut v4990: u32 = v4989 as u32;
    let mut v4991: u32 = v4990 & 2147483647u32;
    let mut v4992: u32 = v4991.wrapping_mul(2776553895u32);
    let mut v4993: u32 = (v4992 as u64 >> 16 as u64)
        as u32;
    let mut v4994: u32 = v4993 ^ v4992;
    let mut v4995: u32 = v4994.wrapping_mul(2776553895u32);
    let mut v4996: u32 = (v4995 as u64 >> 24 as u64)
        as u32;
    let mut v4997: u64 = v4996 as u64;
    let mut v4998: u64 = v4950.wrapping_add(v4997);
    let mut v4999: u64 = prefix_read_sized::<1>(ctx, v4998);
    let mut v5000: u64 = v4930
        .wrapping_add(10967788065450451826 as u64);
    let mut v5001: u64 = prefix_read_sized::<1>(ctx, v5000);
    let mut v5002: u64 = v4955.wrapping_add(v4997);
    let mut v5003: u64 = prefix_read_sized::<1>(ctx, v5002);
    let mut v5004: u64 = v4697.wrapping_add(v4997);
    let mut v5005: u64 = prefix_read_sized::<1>(ctx, v5004);
    let mut v5006: u64 = v4997
        .wrapping_mul(123 as u64);
    let mut v5007: u64 = v4995 as u64;
    let mut v5008: u64 = v5001 ^ v4999;
    let mut v5009: u64 = v5008 ^ v5003;
    let mut v5010: u64 = v5009 ^ v5005;
    let mut v5011: u64 = v5010 ^ v5007;
    let mut v5012: u64 = v5011 ^ v5006;
    let mut v5013: u64 = v5012 & (255 as u64);
    let mut v5014: u64 = v5013 ^ (2113649917 as u64);
    let mut v5015: u64 = v5012 << 1 as u64;
    let mut v5016: u64 = v5015 & (506 as u64);
    let mut v5017: u64 = v5016.wrapping_add(v5014);
    let mut v5018: u32 = v5017 as u32;
    let mut v5019: u32 = v5018.wrapping_mul(5621u32);
    let mut v5020: u32 = v5019.wrapping_add(3380353033u32);
    let mut v5021: u64 = v5020 as u64;
    let mut v5022: u64 = v5021
        .wrapping_mul(2859588109 as u64);
    let mut v5023: u64 = v5022 >> 44 as u64;
    let mut v5024: u32 = v5023 as u32;
    let mut v5025: u32 = v5024.wrapping_mul(4294961144u32);
    let mut v5026: u32 = v5025.wrapping_add(v5020);
    let mut v5027: u64 = v5026 as u64;
    let mut v5028: u64 = prefix_read_sized::<8>(ctx, (*s).v65);
    let mut v5029: u64 = v5028.wrapping_add(v5027);
    let mut v5030: u64 = prefix_read_sized::<1>(ctx, v5029);
    let mut v5031: u64 = v5028
        .wrapping_add(1760 as u64);
    let mut v5032: u64 = v5030 & (255 as u64);
    prefix_write_sized::<1>(ctx, v5031, v5032);
    let mut v5034: u64 = v4930
        .wrapping_add(31 as u64);
    let mut v5035: u64 = prefix_read_sized::<4>(ctx, v4939);
    let mut v5036: u64 = v5035 ^ v5034;
    let mut v5037: u32 = v5036 as u32;
    let mut v5038: u32 = v5037 & 2147483647u32;
    let mut v5039: u32 = v5038.wrapping_mul(2776553895u32);
    let mut v5040: u32 = (v5039 as u64 >> 16 as u64)
        as u32;
    let mut v5041: u32 = v5040 ^ v5039;
    let mut v5042: u32 = v5041.wrapping_mul(2776553895u32);
    let mut v5043: u32 = (v5042 as u64 >> 24 as u64)
        as u32;
    let mut v5044: u64 = v5043 as u64;
    let mut v5045: u64 = v4950.wrapping_add(v5044);
    let mut v5046: u64 = prefix_read_sized::<1>(ctx, v5045);
    let mut v5047: u64 = v4930
        .wrapping_add(10967788065450451833 as u64);
    let mut v5048: u64 = prefix_read_sized::<1>(ctx, v5047);
    let mut v5049: u64 = v4955.wrapping_add(v5044);
    let mut v5050: u64 = prefix_read_sized::<1>(ctx, v5049);
    let mut v5051: u64 = v5044
        .wrapping_mul(123 as u64);
    let mut v5052: u64 = v4697.wrapping_add(v5044);
    let mut v5053: u64 = prefix_read_sized::<1>(ctx, v5052);
    let mut v5054: u64 = v5042 as u64;
    let mut v5055: u64 = v5048 ^ v5046;
    let mut v5056: u64 = v5055 ^ v5050;
    let mut v5057: u64 = v5056 ^ v5053;
    let mut v5058: u64 = v5057 ^ v5054;
    let mut v5059: u64 = v5058 ^ v5051;
    let mut v5060: u32 = v5059 as u32;
    let mut v5061: u32 = v5060 & 255u32;
    let mut v5062: u32 = v5061 ^ 4267507583u32;
    let mut v5063: u32 = v5060 << 1 as u64;
    let mut v5064: u32 = v5063 & 254u32;
    let mut v5065: u32 = v5064.wrapping_add(v5062);
    let mut v5066: u32 = v5065.wrapping_mul(5621u32);
    let mut v5067: u32 = v5066.wrapping_add(4059219871u32);
    let mut v5068: u64 = v5067 as u64;
    let mut v5069: u64 = v5068
        .wrapping_mul(2859588109 as u64);
    let mut v5070: u64 = v5069 >> 44 as u64;
    let mut v5071: u32 = v5070 as u32;
    let mut v5072: u32 = v5071.wrapping_mul(4294961144u32);
    let mut v5073: u32 = v5072.wrapping_add(v5067);
    let mut v5074: u64 = v5073 as u64;
    let mut v5075: u64 = v5028.wrapping_add(v5074);
    let mut v5076: u64 = prefix_read_sized::<1>(ctx, v5075);
    let mut v5077: u64 = v5028
        .wrapping_add(6099 as u64);
    let mut v5078: u64 = v5076 & (255 as u64);
    prefix_write_sized::<1>(ctx, v5077, v5078);
    let mut v5080: u64 = prefix_read_sized::<8>(ctx, (*s).v179);
    let mut v5081: u64 = v5080
        .wrapping_add(40 as u64);
    let mut v5082: u64 = prefix_read_sized::<4>(ctx, v4932);
    let mut v5083: u64 = v5082 << 32 as u64;
    let mut v5084: u64 = (v5083 as i64 >> 32 as u64)
        as u64;
    let mut v5085: u64 = prefix_read_sized::<8>(ctx, v4936);
    let mut v5086: u64 = v5084
        & (18446744072172073052 as u64);
    let mut v5087: u64 = v5086.wrapping_add(v5085);
    let mut v5088: u64 = prefix_read_sized::<4>(ctx, v5087);
    let mut v5089: u64 = v5088 ^ v5081;
    let mut v5090: u32 = v5089 as u32;
    let mut v5091: u32 = v5090 & 2147483647u32;
    let mut v5092: u32 = v5091.wrapping_mul(2776553895u32);
    let mut v5093: u32 = (v5092 as u64 >> 16 as u64)
        as u32;
    let mut v5094: u32 = v5093 ^ v5092;
    let mut v5095: u32 = v5094.wrapping_mul(2776553895u32);
    let mut v5096: u32 = (v5095 as u64 >> 24 as u64)
        as u32;
    let mut v5097: u64 = v5096 as u64;
    let mut v5098: u64 = v4950.wrapping_add(v5097);
    let mut v5099: u64 = prefix_read_sized::<1>(ctx, v5098);
    let mut v5100: u64 = v5080
        .wrapping_add(10967788065450451842 as u64);
    let mut v5101: u64 = prefix_read_sized::<1>(ctx, v5100);
    let mut v5102: u64 = v5101 ^ v5099;
    let mut v5103: u64 = v4955.wrapping_add(v5097);
    let mut v5104: u64 = prefix_read_sized::<1>(ctx, v5103);
    let mut v5105: u64 = v5102 ^ v5104;
    let mut v5106: u64 = v4697.wrapping_add(v5097);
    let mut v5107: u64 = prefix_read_sized::<1>(ctx, v5106);
    let mut v5108: u64 = v5105 ^ v5107;
    let mut v5109: u64 = v5108 & (255 as u64);
    let mut v5110: u64 = v5109 | v4690;
    let mut v5111: u64 = v5097 << 1 as u64;
    let mut v5112: u64 = v5111 & (256 as u64);
    let mut v5113: u32 = v5096.wrapping_mul(123u32);
    let mut v5114: u32 = v5113 ^ v5095;
    let mut v5115: u64 = v5114 as u64;
    let mut v5116: u64 = v5108 ^ v5115;
    let mut v5117: u64 = v5116 & (255 as u64);
    let mut v5118: u64 = v5117 | v5112;
    let mut v5119: u32 = v5116 as u32;
    let mut v5120: u32 = v5119 & 255u32;
    let mut v5121: u32 = v5120 ^ 4194303870u32;
    let mut v5122: u32 = v5119 << 1 as u64;
    let mut v5123: u32 = v5122 & 252u32;
    let mut v5124: u32 = v5123.wrapping_add(v5121);
    let mut v5125: u32 = v5124.wrapping_mul(5621u32);
    let mut v5126: u32 = v5125.wrapping_add(3220430228u32);
    let mut v5127: u64 = v5126 as u64;
    let mut v5128: u64 = v5127
        .wrapping_mul(2859588109 as u64);
    let mut v5129: u64 = v5128 >> 44 as u64;
    let mut v5130: u32 = v5129 as u32;
    let mut v5131: u32 = v5130.wrapping_mul(6152u32);
    let mut v5132: u64 = v5131 as u64;
    let mut v5133: u32 = v5126.wrapping_sub(v5131);
    let mut v5134: u8 = ((v5126 < v5131) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v5135: u8 = ((v5126 == v5131) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v5136: u8 = v5133 as u8;
    let mut v5137: u8 = (v5136 as u64 >> 4 as u64)
        as u8;
    let mut v5138: u8 = v5137 ^ v5136;
    let mut v5139: u8 = (v5138 as u64 >> 2 as u64)
        as u8;
    let mut v5140: u8 = v5139 ^ v5138;
    let mut v5141: u8 = (v5140 as u64 >> 1 as u64)
        as u8;
    let mut v5142: u8 = v5141 ^ v5140;
    let mut v5143: u64 = v5133 as u64;
    let mut v5144: u64 = v5028.wrapping_add(v5143);
    let mut v5145: u64 = prefix_read_sized::<1>(ctx, v5144);
    let mut v5146: u64 = v5143 & (4294967040 as u64);
    let mut v5147: u64 = v5028
        .wrapping_add(5568 as u64);
    let mut v5148: u64 = v5145 & (255 as u64);
    prefix_write_sized::<1>(ctx, v5147, v5148);
    let mut v5150: u64 = prefix_read_sized::<1>(ctx, (*s).v254);
    let mut v5151: u64 = v5150 & (255 as u64);
    let mut v5152: u64 = v5146 | v5151;
    let mut v5153: u64 = v5028
        .wrapping_add(2860 as u64);
    prefix_write_sized::<1>(ctx, v5153, v5151);
    *(*s).p0 = v5152;
    *(*s).v0 = v5110;
    *(*s).v1 = v5132;
    *(*s).v2 = v5028;
    *(*s).v3 = v5118;
    *(*s).v4 = 10967788065450451842 as u64;
    *(*s).v5 = (*s).v6;
    *(*s).v7 = (*s).v8;
    *(*s).v9 = v4937;
    *(*s).v10 = 2859588109 as u64;
    *(*s).v11 = v4932;
    *(*s).v12 = v4955;
    *(*s).v13 = v4936;
    *(*s).v14 = (*s).v15;
    *(*s).v16 = v4950;
    *(*s).v17 = v4697;
    let mut v5171: u8 = v5142 << 2 as u64;
    let mut v5172: u8 = v5171 & 4u8;
    let mut v5173: u8 = v5134;
    let mut v5174: u8 = v5172 | v5173;
    let mut v5175: u8 = v5174 ^ 4u8;
    let mut v5176: u64 = v5175 as u64;
    let mut v5177: u64 = (if v5135 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v5178: u32 = (v5133 as u64 >> 24 as u64)
        as u32;
    let mut v5179: u32 = v5178 & 128u32;
    let mut v5180: u64 = v5179 as u64;
    let mut v5181: u64 = v5177 | v5180;
    let mut v5182: u64 = v5181 | v5176;
    *(*s).v18 = v5182;
    *(*s).v19 = 2245 as u64;
    (*s).result = 2890779 as u64;
    return 0xffffffff as u32;
}
