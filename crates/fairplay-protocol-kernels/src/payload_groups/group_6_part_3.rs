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
pub(crate) unsafe fn temari_payload_block_3ddd70_chunk_3(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_3ddd70_state,
) -> u32 {
    let mut v4371: u32 = (*s).v4370 & 268442422u32;
    let mut v4372: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        (*s).v4332 as u64
    } else {
        ((*s).v4332 as u64)
            << (24 as u64 & 31 as u64)
            | (*s).v4332 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4373: u32 = (*s).v4369.wrapping_add(166055323u32);
    let mut v4374: u32 = v4373.wrapping_sub(v4371);
    let mut v4375: u32 = (*s).v4210 ^ v4372;
    let mut v4376: u64 = (*s).v4347 >> 24 as u64;
    let mut v4377: u64 = v4376 & (255 as u64);
    let mut v4378: u32 = v4377 as u32;
    let mut v4379: u32 = v4378 ^ 197785563u32;
    let mut v4380: u32 = ((*s).v4348 as u64 >> 23 as u64)
        as u32;
    let mut v4381: u32 = v4380 & 438u32;
    let mut v4382: u32 = v4381.wrapping_add(4097181733u32);
    let mut v4383: u32 = v4382.wrapping_add(v4379);
    let mut v4384: u64 = v4383 as u64;
    let mut v4385: u64 = v4384
        .wrapping_mul(527452125 as u64);
    let mut v4386: u64 = v4385 >> 32 as u64;
    let mut v4387: u32 = v4386 as u32;
    let mut v4388: u32 = v4383.wrapping_sub(v4387);
    let mut v4389: u32 = (v4388 as u64 >> 1 as u64)
        as u32;
    let mut v4390: u32 = v4389.wrapping_add(v4387);
    let mut v4391: u32 = (v4390 as u64 >> 5 as u64)
        as u32;
    let mut v4392: u32 = v4391.wrapping_mul(4294967239u32);
    let mut v4393: u32 = v4392.wrapping_add(v4383);
    let mut v4394: u64 = v4377
        .wrapping_mul(75350304 as u64);
    let mut v4395: u64 = v4394 >> 32 as u64;
    let mut v4396: u32 = v4395 as u32;
    let mut v4397: u32 = v4396.wrapping_mul(57u32);
    let mut v4398: u32 = v4396 << 1 as u64;
    let mut v4399: u32 = v4398 & 10u32;
    let mut v4400: u32 = v4397.wrapping_sub(v4399);
    let mut v4401: u32 = v4393 ^ 1538783141u32;
    let mut v4402: u32 = v4400.wrapping_add(133u32);
    let mut v4403: u32 = v4402 & 255u32;
    let mut v4404: u32 = v4403 ^ 3722182426u32;
    let mut v4405: u32 = v4393 << 1 as u64;
    let mut v4406: u32 = v4405 & 74u32;
    let mut v4407: u32 = v4400 << 1 as u64;
    let mut v4408: u32 = v4407.wrapping_add(266u32);
    let mut v4409: u32 = v4408 & 318u32;
    let mut v4410: u32 = v4409 ^ 266u32;
    let mut v4411: u32 = v4404.wrapping_add(3328968892u32);
    let mut v4412: u32 = v4411.wrapping_add(v4410);
    let mut v4413: u32 = v4412.wrapping_add(v4401);
    let mut v4414: u32 = v4413.wrapping_add(v4406);
    let mut v4415: u32 = (*s).v4349.wrapping_add(1015625710u32);
    let mut v4416: u32 = v4415.wrapping_sub((*s).v4351);
    let mut v4417: u32 = v4416 ^ 1015625710u32;
    let mut v4418: u32 = v4414 | v4417;
    let mut v4419: u32 = v4418 << 1 as u64;
    let mut v4420: u32 = v4419 & 2566138568u32;
    let mut v4421: u32 = v4418.wrapping_add(1283069284u32);
    let mut v4422: u32 = v4421.wrapping_sub(v4420);
    let mut v4423: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1807);
    let mut v4424: u32 = v4423 as u32;
    let mut v4425: u64 = temari_payload_read_sized::<4>(ctx, (*s).v4362);
    let mut v4426: u32 = v4425 as u32;
    let mut v4427: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4426 as u64
    } else {
        (v4426 as u64)
            << (16 as u64 & 31 as u64)
            | v4426 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4428: u32 = v4422 ^ v4424;
    let mut v4429: u32 = v4428 ^ 1283069284u32;
    let mut v4430: u32 = v4429.wrapping_add(v4427);
    let mut v4431: u32 = v4429 & v4427;
    let mut v4432: u32 = v4431 ^ 572006716u32;
    let mut v4433: u32 = v4432 << 1 as u64;
    let mut v4434: u32 = v4433 & 657099022u32;
    let mut v4435: u32 = v4432.wrapping_sub(v4434);
    let mut v4436: u32 = v4374 ^ 65396135u32;
    let mut v4437: u64 = v4436 as u64;
    let mut v4438: u64 = (*s).v4357.wrapping_add(v4437);
    let mut v4439: u64 = v4438.wrapping_sub((*s).v4360);
    let mut v4440: u64 = v4439 << 2 as u64;
    let mut v4441: u64 = v4437 << 1 as u64;
    let mut v4442: u64 = v4441 & (2008796984 as u64);
    let mut v4443: u64 = v4437
        ^ (378587834843535459 as u64);
    let mut v4444: u64 = v4440
        .wrapping_add(9150741549963378680 as u64);
    let mut v4445: u64 = v4444.wrapping_add((*s).v4362);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4445);
    let mut v4447: u32 = (*s).v4330 ^ 162u32;
    let mut v4448: u32 = v4447 << 1 as u64;
    let mut v4449: u32 = v4448 & 222u32;
    let mut v4450: u32 = v4447.wrapping_add(1601619055u32);
    let mut v4451: u32 = v4450.wrapping_sub(v4449);
    let mut v4452: u32 = v4451 ^ 366396527u32;
    let mut v4453: u32 = v4452 << 1 as u64;
    let mut v4454: u32 = v4453 & 289411026u32;
    let mut v4455: u32 = v4452.wrapping_add(146051049u32);
    let mut v4456: u32 = v4455.wrapping_sub(v4454);
    let mut v4457: u32 = v4430 ^ 3027230311u32;
    let mut v4458: u32 = v4430 << 1 as u64;
    let mut v4459: u32 = v4458 & 1759493326u32;
    let mut v4460: u32 = v4459.wrapping_add(v4457);
    let mut v4461: u32 = v4435 << 1 as u64;
    let mut v4462: u32 = v4461.wrapping_add(657099022u32);
    let mut v4463: u32 = v4462 ^ 2632266888u32;
    let mut v4464: u32 = v4463.wrapping_add(2u32);
    let mut v4465: u32 = v4464 ^ 2683157455u32;
    let mut v4466: u32 = v4460.wrapping_add(v4465);
    let mut v4467: u32 = v4464 << 1 as u64;
    let mut v4468: u32 = v4467 & 1071347612u32;
    let mut v4469: u32 = v4466.wrapping_add(v4468);
    let mut v4470: u32 = v4469 << 1 as u64;
    let mut v4471: u32 = v4470.wrapping_add(1464126356u32);
    let mut v4472: u32 = v4471 & 2474639544u32;
    let mut v4473: u64 = temari_payload_read_sized::<1>(ctx, (*s).v1010);
    let mut v4474: u32 = v4473 as u32;
    let mut v4475: u32 = v4474 & 255u32;
    let mut v4476: u32 = v4475 ^ 122u32;
    let mut v4477: u32 = v4476 << 1 as u64;
    let mut v4478: u32 = v4477 & 18u32;
    let mut v4479: u32 = v4476.wrapping_add(4105u32);
    let mut v4480: u32 = v4479.wrapping_sub(v4478);
    let mut v4481: u32 = v4480 ^ 8525u32;
    let mut v4482: u32 = v4481 << 1 as u64;
    let mut v4483: u32 = v4482 & 31790u32;
    let mut v4484: u32 = v4481.wrapping_add(40467991u32);
    let mut v4485: u32 = v4484.wrapping_sub(v4483);
    let mut v4486: u32 = v4456 ^ 1108643709u32;
    let mut v4487: u64 = v4486 as u64;
    let mut v4488: u64 = v4443.wrapping_add(v4487);
    let mut v4489: u64 = v4488.wrapping_sub(v4442);
    let mut v4490: u64 = v4489 << 2 as u64;
    let mut v4491: u64 = v4487
        ^ (2598579942698942464 as u64);
    let mut v4492: u32 = v4486 << 1 as u64;
    let mut v4493: u32 = v4492 & 905117694u32;
    let mut v4494: u64 = v4493 as u64;
    let mut v4495: u64 = v4491.wrapping_sub(v4494);
    let mut v4496: u64 = temari_payload_read_sized::<4>(ctx, v4445);
    let mut v4497: u32 = v4496 as u32;
    let mut v4498: u64 = v4490
        .wrapping_add(16932392734335409780 as u64);
    let mut v4499: u64 = v4498.wrapping_add(v4445);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4499);
    let mut v4501: u64 = temari_payload_read_sized::<4>(ctx, v4499);
    let mut v4502: u32 = v4501 as u32;
    let mut v4503: u32 = v4485 ^ 40455959u32;
    let mut v4504: u64 = v4503 as u64;
    let mut v4505: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4502 as u64
    } else {
        (v4502 as u64)
            << (24 as u64 & 31 as u64)
            | v4502 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4506: u64 = v4495.wrapping_add(v4504);
    let mut v4507: u64 = v4506 << 2 as u64;
    let mut v4508: u32 = (*s).v4180 ^ v4505;
    let mut v4509: u64 = v4504 << 1 as u64;
    let mut v4510: u64 = v4509 & (4242005710 as u64);
    let mut v4511: u64 = v4504
        ^ (786161813297565848 as u64);
    let mut v4512: u64 = v4511.wrapping_sub(v4510);
    let mut v4513: u64 = v4499
        .wrapping_add(8052424302913781760 as u64);
    let mut v4514: u64 = v4513.wrapping_add(v4507);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4514);
    let mut v4516: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4497 as u64
    } else {
        (v4497 as u64)
            << (16 as u64 & 31 as u64)
            | v4497 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4517: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2076);
    let mut v4518: u32 = v4517 as u32;
    let mut v4519: u32 = v4375 ^ v4516;
    let mut v4520: u32 = v4519 ^ v4518;
    let mut v4521: u32 = (v4520 as u64 >> 16 as u64)
        as u32;
    let mut v4522: u32 = v4521 & 255u32;
    let mut v4523: u32 = v4522 ^ 217u32;
    let mut v4524: u32 = v4523 << 1 as u64;
    let mut v4525: u32 = v4524 & 158u32;
    let mut v4526: u32 = v4523.wrapping_add(462709327u32);
    let mut v4527: u32 = v4526.wrapping_sub(v4525);
    let mut v4528: u32 = v4527 ^ 1216440077u32;
    let mut v4529: u32 = v4528 << 1 as u64;
    let mut v4530: u32 = v4529 & 2181169618u32;
    let mut v4531: u32 = v4528.wrapping_add(1101594857u32);
    let mut v4532: u32 = v4531.wrapping_sub(v4530);
    let mut v4533: u32 = v4520 & 255u32;
    let mut v4534: u32 = v4520 << 1 as u64;
    let mut v4535: u32 = (v4520 as u64 >> 8 as u64)
        as u32;
    let mut v4536: u32 = v4535 & 255u32;
    let mut v4537: u32 = v4469.wrapping_add(4116866598u32);
    let mut v4538: u32 = v4537.wrapping_sub(v4472);
    let mut v4539: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549816 as u64);
    let mut v4540: u64 = temari_payload_read_sized::<4>(ctx, v4539);
    let mut v4541: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2066);
    let mut v4542: u64 = v4541 ^ v4540;
    let mut v4543: u32 = v4542 as u32;
    let mut v4544: u32 = v4538 ^ v4543;
    let mut v4545: u64 = v4544 as u64;
    let mut v4546: u64 = temari_payload_read_sized::<4>(ctx, (*s).v973);
    let mut v4547: u32 = v4546 as u32;
    let mut v4548: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4547 as u64
    } else {
        (v4547 as u64)
            << (16 as u64 & 31 as u64)
            | v4547 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4549: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v4550: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1468);
    let mut v4551: u64 = v4550 ^ v4549;
    let mut v4552: u32 = v4551 as u32;
    let mut v4553: u32 = v4548 ^ v4552;
    let mut v4554: u64 = v4553 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v920, v4554);
    let mut v4556: u64 = temari_payload_read_sized::<4>(ctx, v4514);
    let mut v4557: u32 = v4556 as u32;
    let mut v4558: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4557 as u64
    } else {
        (v4557 as u64)
            << (16 as u64 & 31 as u64)
            | v4557 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4559: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2064);
    let mut v4560: u32 = v4559 as u32;
    let mut v4561: u32 = v4508 ^ v4560;
    let mut v4562: u32 = v4561 ^ v4558;
    let mut v4563: u32 = v4532 ^ 314312185u32;
    let mut v4564: u64 = v4563 as u64;
    let mut v4565: u64 = v4512.wrapping_add(v4564);
    let mut v4566: u64 = v4565 << 2 as u64;
    let mut v4567: u64 = v4564 << 1 as u64;
    let mut v4568: u64 = v4567 & (1045561148 as u64);
    let mut v4569: u64 = v4564
        ^ (1802055583379423329 as u64);
    let mut v4570: u64 = v4569.wrapping_sub(v4568);
    let mut v4571: u64 = v4514
        .wrapping_add(15302096820519288224 as u64);
    let mut v4572: u64 = v4571.wrapping_add(v4566);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4572);
    let mut v4574: u64 = v4570 << 2 as u64;
    let mut v4575: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550232 as u64);
    let mut v4576: u64 = temari_payload_read_sized::<8>(ctx, v4575);
    let mut v4577: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549400 as u64);
    let mut v4578: u64 = temari_payload_read_sized::<4>(ctx, v4577);
    let mut v4579: u64 = temari_payload_read_sized::<4>(ctx, v4572);
    let mut v4580: u64 = v4572
        .wrapping_add(11238521740191858300 as u64);
    let mut v4581: u64 = v4580.wrapping_add(v4574);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4581);
    let mut v4583: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549928 as u64);
    let mut v4584: u64 = temari_payload_read_sized::<4>(ctx, v4583);
    let mut v4585: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2056);
    let mut v4586: u32 = (v4553 as u64 >> 14 as u64)
        as u32;
    let mut v4587: u32 = v4586 & 1020u32;
    let mut v4588: u32 = v4587 ^ 920u32;
    let mut v4589: u64 = v4588 as u64;
    let mut v4590: u64 = v4581.wrapping_add(v4589);
    let mut v4591: u64 = temari_payload_read_sized::<4>(ctx, v4590);
    let mut v4592: u32 = v4533 ^ 8u32;
    let mut v4593: u32 = v4534 & 366u32;
    let mut v4594: u32 = v4592.wrapping_sub(v4593);
    let mut v4595: u32 = v4594.wrapping_add(865600951u32);
    let mut v4596: u32 = v4595 ^ 324810926u32;
    let mut v4597: u32 = v4596 << 1 as u64;
    let mut v4598: u32 = v4597 & 528038u32;
    let mut v4599: u32 = v4596.wrapping_add(69551955u32);
    let mut v4600: u32 = v4599.wrapping_sub(v4598);
    let mut v4601: u32 = (v4553 as u64 >> 24 as u64)
        as u32;
    let mut v4602: u32 = v4601 ^ 14u32;
    let mut v4603: u64 = v4602 as u64;
    let mut v4604: u64 = v4570.wrapping_add(v4603);
    let mut v4605: u64 = v4604 << 2 as u64;
    let mut v4606: u64 = v4605.wrapping_add(v4580);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4606);
    let mut v4608: u64 = temari_payload_read_sized::<4>(ctx, v4606);
    let mut v4609: u64 = v4603
        ^ (12525654198725440 as u64);
    let mut v4610: u32 = v4602 << 1 as u64;
    let mut v4611: u32 = v4610 & 382u32;
    let mut v4612: u64 = v4611 as u64;
    let mut v4613: u32 = v4600 ^ 618756727u32;
    let mut v4614: u64 = v4613 as u64;
    let mut v4615: u64 = v4609.wrapping_add(v4603);
    let mut v4616: u64 = v4615.wrapping_add(v4614);
    let mut v4617: u64 = v4616.wrapping_sub(v4612);
    let mut v4618: u64 = v4617 << 2 as u64;
    let mut v4619: u64 = v4614
        ^ (1198098515406881896 as u64);
    let mut v4620: u32 = v4613 << 1 as u64;
    let mut v4621: u32 = v4620 & 2122315566u32;
    let mut v4622: u64 = v4621 as u64;
    let mut v4623: u64 = v4619.wrapping_sub(v4622);
    let mut v4624: u64 = v4618
        .wrapping_add(18396641456914649856 as u64);
    let mut v4625: u64 = v4624.wrapping_add(v4581);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4625);
    let mut v4627: u32 = (v4562 as u64 >> 16 as u64)
        as u32;
    let mut v4628: u32 = v4627 & 255u32;
    let mut v4629: u32 = v4628 ^ 147u32;
    let mut v4630: u32 = v4629 << 1 as u64;
    let mut v4631: u32 = v4630 & 182u32;
    let mut v4632: u32 = v4629.wrapping_add(278955099u32);
    let mut v4633: u32 = v4632.wrapping_sub(v4631);
    let mut v4634: u32 = v4633 ^ 1156099162u32;
    let mut v4635: u32 = v4634 << 1 as u64;
    let mut v4636: u32 = v4635 & 546326026u32;
    let mut v4637: u32 = v4634.wrapping_add(466166533u32);
    let mut v4638: u32 = v4637.wrapping_sub(v4636);
    let mut v4639: u32 = v4638 ^ 1333857141u32;
    let mut v4640: u64 = v4639 as u64;
    let mut v4641: u64 = v4623.wrapping_add(v4640);
    let mut v4642: u64 = v4641 << 2 as u64;
    let mut v4643: u64 = v4640
        ^ (576578200593897472 as u64);
    let mut v4644: u32 = v4639 << 1 as u64;
    let mut v4645: u32 = v4644 & 1622921214u32;
    let mut v4646: u64 = v4645 as u64;
    let mut v4647: u64 = v4643.wrapping_sub(v4646);
    let mut v4648: u64 = temari_payload_read_sized::<4>(ctx, v4625);
    let mut v4649: u32 = v4648 as u32;
    let mut v4650: u64 = v4625
        .wrapping_add(13654350012082024032 as u64);
    let mut v4651: u64 = v4650.wrapping_add(v4642);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4651);
    let mut v4653: u64 = v4647 << 2 as u64;
    let mut v4654: u32 = v4536 ^ 217u32;
    let mut v4655: u32 = v4654 << 1 as u64;
    let mut v4656: u32 = v4655 & 24u32;
    let mut v4657: u32 = v4654.wrapping_add(160296972u32);
    let mut v4658: u32 = v4657.wrapping_sub(v4656);
    let mut v4659: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4649 as u64
    } else {
        (v4649 as u64)
            << (16 as u64 & 31 as u64)
            | v4649 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4660: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550072 as u64);
    let mut v4661: u64 = temari_payload_read_sized::<8>(ctx, v4660);
    let mut v4662: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2050);
    let mut v4663: u64 = v4662 ^ v4661;
    let mut v4664: u32 = v4663 as u32;
    let mut v4665: u32 = v4659 ^ v4664;
    temari_payload_write_sized::<4>(ctx, (*s).v1276, v4545);
    let mut v4667: u64 = temari_payload_read_sized::<4>(ctx, v4651);
    let mut v4668: u32 = v4667 as u32;
    let mut v4669: u64 = v4651
        .wrapping_add(16140431271333961728 as u64);
    let mut v4670: u64 = v4669.wrapping_add(v4653);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4670);
    let mut v4672: u32 = (v4544 as u64 >> 14 as u64)
        as u32;
    let mut v4673: u32 = v4672 & 1020u32;
    let mut v4674: u32 = v4673 ^ 436u32;
    let mut v4675: u64 = v4674 as u64;
    let mut v4676: u64 = v4670.wrapping_add(v4675);
    let mut v4677: u64 = temari_payload_read_sized::<4>(ctx, v4676);
    let mut v4678: u32 = v4677 as u32;
    let mut v4679: u32 = v4665 ^ v4678;
    let mut v4680: u32 = v4658 ^ 95203596u32;
    let mut v4681: u32 = v4680 << 1 as u64;
    let mut v4682: u32 = v4681 & 138548774u32;
    let mut v4683: u32 = v4680.wrapping_add(73771795u32);
    let mut v4684: u32 = v4683.wrapping_sub(v4682);
    let mut v4685: u32 = v4684 ^ 138734103u32;
    let mut v4686: u64 = v4685 as u64;
    let mut v4687: u64 = v4647.wrapping_add(v4686);
    let mut v4688: u64 = v4687 << 2 as u64;
    let mut v4689: u64 = v4688.wrapping_add(v4669);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4689);
    let mut v4691: u64 = temari_payload_read_sized::<4>(ctx, v4689);
    let mut v4692: u64 = v4686
        ^ (869214040504150536 as u64);
    let mut v4693: u32 = v4685 << 1 as u64;
    let mut v4694: u32 = v4693 & 1945086958u32;
    let mut v4695: u64 = v4694 as u64;
    let mut v4696: u32 = (v4520 as u64 >> 24 as u64)
        as u32;
    let mut v4697: u32 = v4696 ^ 29u32;
    let mut v4698: u64 = v4697 as u64;
    let mut v4699: u64 = v4686.wrapping_add(v4698);
    let mut v4700: u64 = v4699.wrapping_add(v4692);
    let mut v4701: u64 = v4700.wrapping_sub(v4695);
    let mut v4702: u64 = v4701 << 2 as u64;
    let mut v4703: u64 = v4698
        ^ (586845948915746437 as u64);
    let mut v4704: u32 = v4697 << 1 as u64;
    let mut v4705: u32 = v4704 & 244u32;
    let mut v4706: u64 = v4705 as u64;
    let mut v4707: u64 = v4703.wrapping_sub(v4706);
    let mut v4708: u64 = v4702
        .wrapping_add(14969887911692949472 as u64);
    let mut v4709: u64 = v4708.wrapping_add(v4670);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4709);
    let mut v4711: u32 = (v4544 as u64 >> 8 as u64)
        as u32;
    let mut v4712: u32 = v4711 & 255u32;
    let mut v4713: u32 = v4712 ^ 122u32;
    let mut v4714: u32 = v4713 << 1 as u64;
    let mut v4715: u32 = v4714 & 220u32;
    let mut v4716: u32 = v4713.wrapping_add(4289913966u32);
    let mut v4717: u32 = v4716.wrapping_sub(v4715);
    let mut v4718: u32 = v4717 ^ 1605545156u32;
    let mut v4719: u32 = v4718 << 1 as u64;
    let mut v4720: u32 = v4719 & 1073782370u32;
    let mut v4721: u32 = v4718.wrapping_add(3873341233u32);
    let mut v4722: u32 = v4721.wrapping_sub(v4720);
    let mut v4723: u32 = v4722 ^ 1188968245u32;
    let mut v4724: u64 = v4723 as u64;
    let mut v4725: u64 = v4707.wrapping_add(v4724);
    let mut v4726: u64 = v4725 << 2 as u64;
    let mut v4727: u64 = v4724
        ^ (19651212798338597 as u64);
    let mut v4728: u32 = v4723 << 1 as u64;
    let mut v4729: u32 = v4728 & 1937748916u32;
    let mut v4730: u64 = v4729 as u64;
    let mut v4731: u32 = (v4562 as u64 >> 24 as u64)
        as u32;
    let mut v4732: u64 = temari_payload_read_sized::<4>(ctx, v4709);
    let mut v4733: u32 = v4732 as u32;
    let mut v4734: u64 = v4709
        .wrapping_add(16099360278046565868 as u64);
    let mut v4735: u64 = v4734.wrapping_add(v4726);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4735);
    let mut v4737: u32 = v4731 ^ 2u32;
    let mut v4738: u64 = v4737 as u64;
    let mut v4739: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4733 as u64
    } else {
        (v4733 as u64)
            << (8 as u64 & 31 as u64)
            | v4733 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4740: u64 = v4727.wrapping_add(v4738);
    let mut v4741: u64 = v4740.wrapping_sub(v4730);
    let mut v4742: u64 = v4741 << 2 as u64;
    let mut v4743: u32 = v4739 ^ v4668;
    let mut v4744: u64 = temari_payload_read_sized::<4>(ctx, v4735);
    let mut v4745: u32 = v4744 as u32;
    let mut v4746: u64 = v4735
        .wrapping_add(18368139222516197228 as u64);
    let mut v4747: u64 = v4746.wrapping_add(v4742);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4747);
    let mut v4749: u64 = temari_payload_read_sized::<4>(ctx, v4747);
    let mut v4750: u32 = v4749 as u32;
    let mut v4751: u32 = (v4750 as u64 >> 24 as u64)
        as u32;
    let mut v4752: u32 = (v4750 as u64 >> 23 as u64)
        as u32;
    let mut v4753: u32 = v4752 & 10u32;
    let mut v4754: u64 = v4738
        ^ (3046280541729980942 as u64);
    let mut v4755: u32 = v4731 << 1 as u64;
    let mut v4756: u32 = v4755 & 482u32;
    let mut v4757: u64 = v4756 as u64;
    let mut v4758: u64 = v4754.wrapping_sub(v4757);
    let mut v4759: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v4760: u32 = v4759 as u32;
    let mut v4761: u32 = (v4760 as u64 >> 8 as u64)
        as u32;
    let mut v4762: u32 = v4761 & 255u32;
    let mut v4763: u32 = v4762 ^ 120u32;
    let mut v4764: u32 = v4763 << 1 as u64;
    let mut v4765: u32 = v4764 & 56u32;
    let mut v4766: u32 = v4763.wrapping_add(5906716u32);
    let mut v4767: u32 = v4766.wrapping_sub(v4765);
    let mut v4768: u32 = v4767 ^ 794896u32;
    let mut v4769: u32 = v4768 << 1 as u64;
    let mut v4770: u32 = v4769 & 2910012u32;
    let mut v4771: u32 = v4768.wrapping_add(801108894u32);
    let mut v4772: u32 = v4771.wrapping_sub(v4770);
    let mut v4773: u32 = v4750 << 8 as u64;
    let mut v4774: u32 = v4750 << 9 as u64;
    let mut v4775: u32 = v4774 & 1923854336u32;
    let mut v4776: u32 = v4773.wrapping_add(961927285u32);
    let mut v4777: u32 = v4776.wrapping_sub(v4775);
    let mut v4778: u32 = v4679 ^ v4777;
    let mut v4779: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4745 as u64
    } else {
        (v4745 as u64)
            << (24 as u64 & 31 as u64)
            | v4745 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4780: u32 = v4743 ^ v4779;
    let mut v4781: u32 = (v4562 as u64 >> 8 as u64)
        as u32;
    let mut v4782: u32 = v4781 & 255u32;
    let mut v4783: u32 = v4562 & 255u32;
    let mut v4784: u32 = v4772 ^ 803861404u32;
    let mut v4785: u64 = v4784 as u64;
    let mut v4786: u64 = v4758.wrapping_add(v4785);
    let mut v4787: u64 = v4786 << 2 as u64;
    let mut v4788: u64 = v4747
        .wrapping_add(6261621906789627848 as u64);
    let mut v4789: u64 = v4788.wrapping_add(v4787);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4789);
    let mut v4791: u64 = temari_payload_read_sized::<4>(ctx, v4789);
    let mut v4792: u32 = v4791 as u32;
    let mut v4793: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4792 as u64
    } else {
        (v4792 as u64)
            << (24 as u64 & 31 as u64)
            | v4792 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4794: u32 = v4778 ^ v4793;
    let mut v4795: u64 = v4794 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1010, v4795);
    let mut v4797: u32 = v4782 ^ 3u32;
    let mut v4798: u32 = v4797 << 1 as u64;
    let mut v4799: u32 = v4798 & 446u32;
    let mut v4800: u32 = v4797.wrapping_add(178593247u32);
    let mut v4801: u32 = v4800.wrapping_sub(v4799);
    let mut v4802: u32 = v4801 ^ 44316122u32;
    let mut v4803: u32 = v4802 << 1 as u64;
    let mut v4804: u32 = v4803 & 268590102u32;
    let mut v4805: u32 = v4802.wrapping_add(1752690187u32);
    let mut v4806: u32 = v4805.wrapping_sub(v4804);
    let mut v4807: u64 = v4785 << 1 as u64;
    let mut v4808: u64 = v4807 & (3218566520 as u64);
    let mut v4809: u64 = v4785
        ^ (182958769759865155 as u64);
    let mut v4810: u32 = v4806 ^ 1618396771u32;
    let mut v4811: u64 = v4810 as u64;
    let mut v4812: u64 = v4809.wrapping_add(v4811);
    let mut v4813: u64 = v4812.wrapping_sub(v4808);
    let mut v4814: u64 = v4813 << 2 as u64;
    let mut v4815: u64 = v4811 << 1 as u64;
    let mut v4816: u64 = v4815 & (2138820572 as u64);
    let mut v4817: u64 = v4811
        ^ (75436960210098193 as u64);
    let mut v4818: u64 = v4817.wrapping_sub(v4816);
    let mut v4819: u64 = v4789
        .wrapping_add(17714908994670090996 as u64);
    let mut v4820: u64 = v4819.wrapping_add(v4814);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4820);
    let mut v4822: u32 = v4783 ^ 192u32;
    let mut v4823: u32 = v4822 << 1 as u64;
    let mut v4824: u32 = v4823 & 230u32;
    let mut v4825: u32 = v4822.wrapping_add(1279246451u32);
    let mut v4826: u32 = v4825.wrapping_sub(v4824);
    let mut v4827: u32 = v4826 ^ 203757691u32;
    let mut v4828: u32 = v4827 << 1 as u64;
    let mut v4829: u32 = v4828 & 2148898704u32;
    let mut v4830: u32 = v4827.wrapping_add(1839975368u32);
    let mut v4831: u32 = v4830.wrapping_sub(v4829);
    let mut v4832: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1276);
    let mut v4833: u32 = v4832 as u32;
    let mut v4834: u32 = (v4833 as u64 >> 24 as u64)
        as u32;
    let mut v4835: u32 = v4834 ^ 11u32;
    let mut v4836: u64 = v4835 as u64;
    let mut v4837: u64 = v4818.wrapping_add(v4836);
    let mut v4838: u64 = v4837 << 2 as u64;
    let mut v4839: u64 = v4836
        ^ (2599000040783621424 as u64);
    let mut v4840: u32 = v4835 << 1 as u64;
    let mut v4841: u32 = v4840 & 414u32;
    let mut v4842: u64 = v4841 as u64;
    let mut v4843: u64 = temari_payload_read_sized::<4>(ctx, v4820);
    let mut v4844: u64 = v4838
        .wrapping_add(18144996232869158844 as u64);
    let mut v4845: u64 = v4844.wrapping_add(v4820);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4845);
    let mut v4847: u32 = v4831 ^ 766579704u32;
    let mut v4848: u64 = v4847 as u64;
    let mut v4849: u64 = v4839.wrapping_add(v4848);
    let mut v4850: u64 = v4849.wrapping_sub(v4842);
    let mut v4851: u64 = v4850 << 2 as u64;
    let mut v4852: u32 = v4833 & 255u32;
    let mut v4853: u32 = v4852 ^ 81u32;
    let mut v4854: u32 = v4833 << 1 as u64;
    let mut v4855: u32 = v4854 & 80u32;
    let mut v4856: u32 = v4853.wrapping_sub(v4855);
    let mut v4857: u32 = v4856.wrapping_add(3683516712u32);
    let mut v4858: u32 = v4857 ^ 1266966776u32;
    let mut v4859: u32 = v4858 << 1 as u64;
    let mut v4860: u32 = v4859 & 538041368u32;
    let mut v4861: u32 = v4858.wrapping_add(3674795532u32);
    let mut v4862: u32 = v4861.wrapping_sub(v4860);
    let mut v4863: u64 = temari_payload_read_sized::<4>(ctx, v4845);
    let mut v4864: u64 = v4848 << 1 as u64;
    let mut v4865: u64 = v4864 & (805256826 as u64);
    let mut v4866: u64 = v4848
        ^ (2305940730054467778 as u64);
    let mut v4867: u64 = v4866.wrapping_sub(v4865);
    let mut v4868: u64 = v4851
        .wrapping_add(8050743910575065920 as u64);
    let mut v4869: u64 = v4868.wrapping_add(v4845);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4869);
    let mut v4871: u32 = v4862 ^ 1258458890u32;
    let mut v4872: u64 = v4871 as u64;
    let mut v4873: u64 = v4867.wrapping_add(v4872);
    let mut v4874: u64 = v4873 << 2 as u64;
    let mut v4875: u64 = temari_payload_read_sized::<1>(ctx, (*s).v920);
    let mut v4876: u32 = v4875 as u32;
    let mut v4877: u32 = v4876 & 255u32;
    let mut v4878: u32 = v4877 ^ 47u32;
    let mut v4879: u32 = v4878 << 1 as u64;
    let mut v4880: u32 = v4879 & 344u32;
    let mut v4881: u32 = v4878.wrapping_add(600664236u32);
    let mut v4882: u32 = v4881.wrapping_sub(v4880);
    let mut v4883: u32 = v4882 ^ 63785164u32;
    let mut v4884: u32 = v4883 << 1 as u64;
    let mut v4885: u32 = v4884 & 5900u32;
    let mut v4886: u32 = v4883.wrapping_add(315710342u32);
    let mut v4887: u32 = v4886.wrapping_sub(v4885);
    let mut v4888: u64 = v4872
        ^ (1155456036384023574 as u64);
    let mut v4889: u32 = v4871 << 1 as u64;
    let mut v4890: u32 = v4889 & 729790418u32;
    let mut v4891: u64 = v4890 as u64;
    let mut v4892: u64 = v4888.wrapping_sub(v4891);
    let mut v4893: u64 = temari_payload_read_sized::<4>(ctx, v4869);
    let mut v4894: u64 = v4874
        .wrapping_add(9222981153491680504 as u64);
    let mut v4895: u64 = v4894.wrapping_add(v4869);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4895);
    let mut v4897: u32 = v4887 ^ 852589334u32;
    let mut v4898: u64 = v4897 as u64;
    let mut v4899: u64 = v4892.wrapping_add(v4898);
    let mut v4900: u64 = v4899 << 2 as u64;
    let mut v4901: u64 = temari_payload_read_sized::<4>(ctx, v4895);
    let mut v4902: u64 = v4895
        .wrapping_add(13824919928173457320 as u64);
    let mut v4903: u64 = v4902.wrapping_add(v4900);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4903);
    let mut v4905: u64 = temari_payload_read_sized::<4>(ctx, v4903);
    let mut v4906: u32 = v4905 as u32;
    let mut v4907: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4906 as u64
    } else {
        (v4906 as u64)
            << (16 as u64 & 31 as u64)
            | v4906 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4908: u32 = v4780 ^ v4907;
    let mut v4909: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549544 as u64);
    let mut v4910: u64 = temari_payload_read_sized::<4>(ctx, v4909);
    let mut v4911: u32 = v4910 as u32;
    let mut v4912: u32 = v4908.wrapping_add(v4911);
    let mut v4913: u32 = v4912 ^ 2798648059u32;
    let mut v4914: u32 = v4912 << 1 as u64;
    let mut v4915: u32 = v4914 & 1302328822u32;
    let mut v4916: u32 = v4915.wrapping_add(v4913);
    let mut v4917: u32 = v4916 << 1 as u64;
    let mut v4918: u32 = v4917.wrapping_add(2138761532u32);
    let mut v4919: u32 = v4918 & 3740910674u32;
    let mut v4920: u32 = v4916.wrapping_add(2939836103u32);
    let mut v4921: u32 = v4920.wrapping_sub(v4919);
    let mut v4922: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549824 as u64);
    let mut v4923: u64 = temari_payload_read_sized::<4>(ctx, v4922);
    let mut v4924: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2044);
    let mut v4925: u64 = v4924 ^ v4923;
    let mut v4926: u32 = v4925 as u32;
    let mut v4927: u32 = v4921 ^ v4926;
    let mut v4928: u64 = v4927 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v920, v4928);
    let mut v4930: u32 = v4751.wrapping_add(999261701u32);
    let mut v4931: u32 = v4930.wrapping_sub(v4753);
    let mut v4932: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v4933: u32 = v4932 as u32;
    let mut v4934: u32 = v4931 ^ v4933;
    let mut v4935: u32 = (v4934 as u64 >> 8 as u64)
        as u32;
    let mut v4936: u32 = v4935 & 255u32;
    let mut v4937: u64 = v4936 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1010, v4937);
    let mut v4939: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1572);
    let mut v4940: u64 = v4939 & (4293918720 as u64);
    let mut v4941: u32 = v4934 & 255u32;
    let mut v4942: u32 = v4941 ^ 52u32;
    let mut v4943: u32 = v4934 << 1 as u64;
    let mut v4944: u32 = v4943 & 256u32;
    let mut v4945: u32 = v4927 & 255u32;
    let mut v4946: u32 = v4945 ^ 109u32;
    let mut v4947: u32 = v4946 << 1 as u64;
    let mut v4948: u32 = v4947 & 296u32;
    let mut v4949: u32 = v4946.wrapping_add(306507668u32);
    let mut v4950: u32 = v4949.wrapping_sub(v4948);
    let mut v4951: u32 = v4950 ^ 222408607u32;
    let mut v4952: u32 = v4951 << 1 as u64;
    let mut v4953: u32 = v4952 & 872435120u32;
    let mut v4954: u32 = v4951.wrapping_add(1523099352u32);
    let mut v4955: u32 = v4954.wrapping_sub(v4953);
    let mut v4956: u64 = v4898
        ^ (6764618592555156 as u64);
    let mut v4957: u32 = v4897 << 1 as u64;
    let mut v4958: u32 = v4957 & 2139086550u32;
    let mut v4959: u64 = v4958 as u64;
    let mut v4960: u64 = v4956.wrapping_sub(v4959);
    let mut v4961: u32 = v4901 as u32;
    let mut v4962: u32 = v4893 as u32;
    let mut v4963: u32 = v4863 as u32;
    let mut v4964: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4963 as u64
    } else {
        (v4963 as u64)
            << (8 as u64 & 31 as u64)
            | v4963 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4965: u32 = v4691 as u32;
    let mut v4966: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4965 as u64
    } else {
        (v4965 as u64)
            << (24 as u64 & 31 as u64)
            | v4965 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4967: u64 = v4585 ^ v4584;
    let mut v4968: u64 = v4967 ^ v4591;
    let mut v4969: u32 = v4968 as u32;
    let mut v4970: u32 = v4966 ^ v4969;
    let mut v4971: u32 = v4970 ^ v4964;
    let mut v4972: u32 = v4843 as u32;
    let mut v4973: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4972 as u64
    } else {
        (v4972 as u64)
            << (24 as u64 & 31 as u64)
            | v4972 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4974: u32 = v4608 as u32;
    let mut v4975: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4974 as u64
    } else {
        (v4974 as u64)
            << (8 as u64 & 31 as u64)
            | v4974 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4976: u64 = v4578 ^ v4576;
    let mut v4977: u64 = v4976 ^ v4579;
    let mut v4978: u32 = v4977 as u32;
    let mut v4979: u64 = v4939 << 32 as u64;
    let mut v4980: u64 = v4979 | v4940;
    let mut v4981: u64 = v4980 >> 20 as u64;
    let mut v4982: u32 = v4981 as u32;
    let mut v4983: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4962 as u64
    } else {
        (v4962 as u64)
            << (16 as u64 & 31 as u64)
            | v4962 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4984: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4961 as u64
    } else {
        (v4961 as u64)
            << (16 as u64 & 31 as u64)
            | v4961 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4985: u32 = v4975 ^ v4978;
    let mut v4986: u32 = v4985 ^ v4973;
    let mut v4987: u32 = v4986 ^ v4984;
    let mut v4988: u32 = v4987 ^ 744749720u32;
    let mut v4989: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v4988 as u64
    } else {
        (v4988 as u64)
            << (12 as u64 & 31 as u64)
            | v4988 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4990: u32 = v4971 ^ v4983;
    let mut v4991: u64 = v4990 as u64;
    let mut v4992: u32 = v4955 ^ 1171121804u32;
    let mut v4993: u64 = v4992 as u64;
    let mut v4994: u64 = v4960.wrapping_add(v4993);
    let mut v4995: u64 = v4994 << 2 as u64;
    let mut v4996: u64 = v4993 << 1 as u64;
    let mut v4997: u64 = v4996 & (4286545914 as u64);
    let mut v4998: u64 = v4993
        ^ (1045923325034498 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v973, v4991);
    let mut v5000: u32 = (v4990 as u64 >> 24 as u64)
        as u32;
    let mut v5001: u64 = v4903
        .wrapping_add(18419685599339330992 as u64);
    let mut v5002: u64 = v5001.wrapping_add(v4995);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5002);
    let mut v5004: u32 = v5000 ^ 63u32;
    let mut v5005: u64 = v5004 as u64;
    let mut v5006: u64 = v4998.wrapping_add(v5005);
    let mut v5007: u64 = v5006.wrapping_sub(v4997);
    let mut v5008: u64 = v5007 << 2 as u64;
    let mut v5009: u64 = v5005
        ^ (2960351505057644548 as u64);
    let mut v5010: u32 = v5004 << 1 as u64;
    let mut v5011: u32 = v5010 & 502u32;
    let mut v5012: u64 = v5011 as u64;
    let mut v5013: u64 = v5009.wrapping_sub(v5012);
    let mut v5014: u64 = temari_payload_read_sized::<4>(ctx, v5002);
    let mut v5015: u32 = v5014 as u32;
    let mut v5016: u64 = v5002
        .wrapping_add(18442560380409413624 as u64);
    let mut v5017: u64 = v5016.wrapping_add(v5008);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5017);
    let mut v5019: u32 = v4989 ^ v4982;
    let mut v5020: u32 = v5019 ^ 2245507055u32;
    let mut v5021: u32 = (if 20 as u64
        & 31 as u64 == 0 as u64
    {
        v5020 as u64
    } else {
        (v5020 as u64)
            << (20 as u64 & 31 as u64)
            | v5020 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        20 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5022: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549728 as u64);
    let mut v5023: u64 = temari_payload_read_sized::<4>(ctx, v5022);
    let mut v5024: u32 = v5023 as u32;
    let mut v5025: u32 = v5021 ^ v5024;
    let mut v5026: u32 = (v5025 as u64 >> 8 as u64)
        as u32;
    let mut v5027: u32 = v5026 & 255u32;
    let mut v5028: u32 = v5027 ^ 151u32;
    let mut v5029: u32 = v5028 << 1 as u64;
    let mut v5030: u32 = v5029 & 300u32;
    let mut v5031: u32 = v5028.wrapping_add(59858838u32);
    let mut v5032: u32 = v5031.wrapping_sub(v5030);
    let mut v5033: u32 = v5032 ^ 25522076u32;
    let mut v5034: u32 = v5033 << 1 as u64;
    let mut v5035: u32 = v5034 & 69790238u32;
    let mut v5036: u32 = v5033.wrapping_add(240612623u32);
    let mut v5037: u32 = v5036.wrapping_sub(v5035);
    let mut v5038: u32 = (v4990 as u64 >> 8 as u64)
        as u32;
    let mut v5039: u32 = v5038 & 255u32;
    let mut v5040: u32 = v5039 ^ 183u32;
    let mut v5041: u32 = v5040 << 1 as u64;
    let mut v5042: u32 = v5041 & 78u32;
    let mut v5043: u32 = v5040.wrapping_add(38489383u32);
    let mut v5044: u32 = v5043.wrapping_sub(v5042);
    let mut v5045: u32 = v5044 ^ 4869287u32;
    let mut v5046: u32 = v5045 << 1 as u64;
    let mut v5047: u32 = v5046 & 67111952u32;
    let mut v5048: u32 = v5045.wrapping_add(50511368u32);
    let mut v5049: u32 = v5048.wrapping_sub(v5047);
    let mut v5050: u64 = temari_payload_read_sized::<4>(ctx, v5017);
    let mut v5051: u32 = v5050 as u32;
    let mut v5052: u32 = v5037 ^ 205735290u32;
    let mut v5053: u64 = v5052 as u64;
    let mut v5054: u64 = v5013.wrapping_add(v5053);
    let mut v5055: u64 = v5054 << 2 as u64;
    let mut v5056: u64 = v5055
        .wrapping_add(6605338053478973424 as u64);
    let mut v5057: u64 = v5056.wrapping_add(v5017);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5057);
    let mut v5059: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5015 as u64
    } else {
        (v5015 as u64)
            << (16 as u64 & 31 as u64)
            | v5015 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5060: u64 = temari_payload_read_sized::<4>(ctx, v5057);
    let mut v5061: u32 = v5060 as u32;
    let mut v5062: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5061 as u64
    } else {
        (v5061 as u64)
            << (24 as u64 & 31 as u64)
            | v5061 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5063: u32 = v5062 ^ v5059;
    let mut v5064: u64 = v5053 << 1 as u64;
    let mut v5065: u64 = v5064 & (1874830830 as u64);
    let mut v5066: u64 = v5053
        ^ (1585311192243514632 as u64);
    let mut v5067: u32 = v5049 ^ 17022745u32;
    let mut v5068: u64 = v5067 as u64;
    let mut v5069: u64 = v5066.wrapping_add(v5068);
    let mut v5070: u64 = v5069.wrapping_sub(v5065);
    let mut v5071: u64 = v5070 << 2 as u64;
    let mut v5072: u64 = v5068 << 1 as u64;
    let mut v5073: u64 = v5072 & (2814902230 as u64);
    let mut v5074: u64 = v5068
        ^ (2958872102748028948 as u64);
    let mut v5075: u64 = v5074.wrapping_sub(v5073);
    let mut v5076: u64 = v5057
        .wrapping_add(12105499304735493088 as u64);
    let mut v5077: u64 = v5076.wrapping_add(v5071);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5077);
    let mut v5079: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1010);
    let mut v5080: u32 = v5079 as u32;
    let mut v5081: u32 = v5080 ^ 135u32;
    let mut v5082: u32 = v5081 << 1 as u64;
    let mut v5083: u32 = v5082 & 140u32;
    let mut v5084: u32 = v5081.wrapping_add(1545216326u32);
    let mut v5085: u32 = v5084.wrapping_sub(v5083);
    let mut v5086: u32 = v5085 ^ 953819501u32;
    let mut v5087: u32 = v5086 << 1 as u64;
    let mut v5088: u32 = v5087 & 20996u32;
    let mut v5089: u32 = v5086.wrapping_add(1304834u32);
    let mut v5090: u32 = v5089.wrapping_sub(v5088);
    let mut v5091: u32 = v5090 ^ 1691609474u32;
    let mut v5092: u64 = v5091 as u64;
    let mut v5093: u64 = v5075.wrapping_add(v5092);
    let mut v5094: u64 = v5093 << 2 as u64;
    let mut v5095: u64 = v5092 << 1 as u64;
    let mut v5096: u64 = v5095 & (8303533438 as u64);
    let mut v5097: u64 = v5092
        ^ (2600974470240342336 as u64);
    let mut v5098: u64 = temari_payload_read_sized::<4>(ctx, v5077);
    let mut v5099: u32 = v5098 as u32;
    let mut v5100: u64 = v5094
        .wrapping_add(6611255662717435824 as u64);
    let mut v5101: u64 = v5100.wrapping_add(v5077);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5101);
    let mut v5103: u32 = v5025 & 255u32;
    let mut v5104: u32 = v5103 ^ 121u32;
    let mut v5105: u32 = v5104 << 1 as u64;
    let mut v5106: u32 = v5105 & 188u32;
    let mut v5107: u32 = v5104.wrapping_add(38548574u32);
    let mut v5108: u32 = v5107.wrapping_sub(v5106);
    let mut v5109: u32 = v5108 ^ 9500542u32;
    let mut v5110: u32 = v5109 << 1 as u64;
    let mut v5111: u32 = v5110 & 3769894u32;
    let mut v5112: u32 = v5109.wrapping_add(673047315u32);
    let mut v5113: u32 = v5112.wrapping_sub(v5111);
    let mut v5114: u32 = v4942.wrapping_sub(v4944);
    let mut v5115: u32 = v5114.wrapping_add(204166016u32);
    let mut v5116: u32 = v5115 ^ 117982081u32;
    let mut v5117: u32 = v5116 << 1 as u64;
    let mut v5118: u32 = v5117 & 302259246u32;
    let mut v5119: u32 = v5116.wrapping_add(1306185239u32);
    let mut v5120: u32 = v5119.wrapping_sub(v5118);
    let mut v5121: u32 = v5113 ^ 717299857u32;
    let mut v5122: u64 = v5121 as u64;
    let mut v5123: u64 = v5097.wrapping_add(v5122);
    let mut v5124: u64 = v5123.wrapping_sub(v5096);
    let mut v5125: u64 = v5124 << 2 as u64;
    let mut v5126: u64 = v5122 << 1 as u64;
    let mut v5127: u64 = v5126 & (4135285998 as u64);
    let mut v5128: u64 = v5122
        ^ (1345591263684085128 as u64);
    let mut v5129: u64 = temari_payload_read_sized::<4>(ctx, v5101);
    let mut v5130: u64 = v5129 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1010, v5130);
    let mut v5132: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5099 as u64
    } else {
        (v5099 as u64)
            << (24 as u64 & 31 as u64)
            | v5099 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5133: u64 = v5101
        .wrapping_add(8042846192748182272 as u64);
    let mut v5134: u64 = v5133.wrapping_add(v5125);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5134);
    let mut v5136: u32 = v5120 ^ 1190780607u32;
    let mut v5137: u64 = v5136 as u64;
    let mut v5138: u64 = v5128.wrapping_add(v5137);
    let mut v5139: u64 = v5138.wrapping_sub(v5127);
    let mut v5140: u64 = v5139 << 2 as u64;
    let mut v5141: u64 = temari_payload_read_sized::<4>(ctx, v5134);
    let mut v5142: u32 = v5141 as u32;
    let mut v5143: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5142 as u64
    } else {
        (v5142 as u64)
            << (16 as u64 & 31 as u64)
            | v5142 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5144: u32 = v5143 ^ v5132;
    let mut v5145: u64 = v5137 << 1 as u64;
    let mut v5146: u64 = v5145 & (4151237086 as u64);
    let mut v5147: u64 = v5137
        ^ (162147264742593296 as u64);
    let mut v5148: u64 = v5140
        .wrapping_add(13064379018973211104 as u64);
    let mut v5149: u64 = v5148.wrapping_add(v5134);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5149);
    let mut v5151: u32 = (v4934 as u64 >> 24 as u64)
        as u32;
    let mut v5152: u32 = v5151 ^ 215u32;
    let mut v5153: u64 = v5152 as u64;
    let mut v5154: u64 = v5147.wrapping_add(v5153);
    let mut v5155: u64 = v5154.wrapping_sub(v5146);
    let mut v5156: u64 = v5155 << 2 as u64;
    let mut v5157: u64 = v5153
        ^ (414401534731243971 as u64);
    let mut v5158: u32 = v5152 << 1 as u64;
    let mut v5159: u32 = v5158 & 120u32;
    let mut v5160: u64 = v5159 as u64;
    let mut v5161: u64 = v5157.wrapping_sub(v5160);
    let mut v5162: u64 = temari_payload_read_sized::<4>(ctx, v5149);
    let mut v5163: u32 = v5162 as u32;
    let mut v5164: u64 = v5156
        .wrapping_add(17798155014739178432 as u64);
    let mut v5165: u64 = v5164.wrapping_add(v5149);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5165);
    let mut v5167: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5051 as u64
    } else {
        (v5051 as u64)
            << (8 as u64 & 31 as u64)
            | v5051 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5168: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5163 as u64
    } else {
        (v5163 as u64)
            << (16 as u64 & 31 as u64)
            | v5163 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5169: u32 = v5168 ^ v5167;
    let mut v5170: u32 = (v5025 as u64 >> 24 as u64)
        as u32;
    let mut v5171: u32 = v5170 ^ 49u32;
    let mut v5172: u64 = v5171 as u64;
    let mut v5173: u64 = v5161.wrapping_add(v5172);
    let mut v5174: u64 = v5173 << 2 as u64;
    let mut v5175: u64 = v5172
        ^ (712483543254048 as u64);
    let mut v5176: u32 = v5171 << 1 as u64;
    let mut v5177: u32 = v5176 & 446u32;
    let mut v5178: u64 = v5177 as u64;
    let mut v5179: u64 = v5175.wrapping_sub(v5178);
    let mut v5180: u64 = temari_payload_read_sized::<4>(ctx, v5165);
    let mut v5181: u32 = v5180 as u32;
    let mut v5182: u64 = v5174
        .wrapping_add(16789137934784575732 as u64);
    let mut v5183: u64 = v5182.wrapping_add(v5165);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5183);
    let mut v5185: u32 = (v4934 as u64 >> 16 as u64)
        as u32;
    let mut v5186: u32 = v5185 & 255u32;
    let mut v5187: u32 = v5186 ^ 201u32;
    let mut v5188: u32 = v5187 << 1 as u64;
    let mut v5189: u32 = v5188 & 280u32;
    let mut v5190: u32 = v5187.wrapping_add(2000780u32);
    let mut v5191: u32 = v5190.wrapping_sub(v5189);
    let mut v5192: u32 = v5191 ^ 427688u32;
    let mut v5193: u32 = v5192 << 1 as u64;
    let mut v5194: u32 = v5193 & 3187358u32;
    let mut v5195: u32 = v5192.wrapping_add(69095759u32);
    let mut v5196: u32 = v5195.wrapping_sub(v5194);
    let mut v5197: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5181 as u64
    } else {
        (v5181 as u64)
            << (8 as u64 & 31 as u64)
            | v5181 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5198: u32 = v5063 ^ v5197;
    let mut v5199: u64 = temari_payload_read_sized::<4>(ctx, (*s).v973);
    let mut v5200: u32 = v5199 as u32;
    let mut v5201: u32 = (v5200 as u64 >> 16 as u64)
        as u32;
    let mut v5202: u32 = v5201 & 255u32;
    let mut v5203: u32 = v5202 ^ 239u32;
    let mut v5204: u32 = v5203 << 1 as u64;
    let mut v5205: u32 = v5204 & 274u32;
    let mut v5206: u32 = v5203.wrapping_add(25218697u32);
    let mut v5207: u32 = v5206.wrapping_sub(v5205);
    let mut v5208: u32 = v5207 ^ 81943561u32;
    let mut v5209: u32 = v5208 << 1 as u64;
    let mut v5210: u32 = v5209 & 171967292u32;
    let mut v5211: u32 = v5208.wrapping_add(221317534u32);
    let mut v5212: u32 = v5211.wrapping_sub(v5210);
    let mut v5213: u32 = v5196 ^ 67522645u32;
    let mut v5214: u64 = v5213 as u64;
    let mut v5215: u64 = v5179.wrapping_add(v5214);
    let mut v5216: u64 = v5215 << 2 as u64;
    let mut v5217: u64 = v5214
        ^ (37159174706298944 as u64);
    let mut v5218: u32 = v5213 << 1 as u64;
    let mut v5219: u32 = v5218 & 1593311102u32;
    let mut v5220: u64 = v5219 as u64;
    let mut v5221: u64 = v5217.wrapping_sub(v5220);
    let mut v5222: u64 = temari_payload_read_sized::<4>(ctx, v5183);
    let mut v5223: u32 = v5222 as u32;
    let mut v5224: u64 = v5216
        .wrapping_add(18443894139536535424 as u64);
    let mut v5225: u64 = v5224.wrapping_add(v5183);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5225);
    let mut v5227: u64 = temari_payload_read_sized::<4>(ctx, v5225);
    let mut v5228: u32 = v5227 as u32;
    let mut v5229: u32 = v5144 ^ v5228;
    let mut v5230: u32 = v5212 ^ 139697098u32;
    let mut v5231: u64 = v5230 as u64;
    let mut v5232: u64 = v5221.wrapping_add(v5231);
    let mut v5233: u64 = v5232 << 2 as u64;
    let mut v5234: u64 = v5231 << 1 as u64;
    let mut v5235: u64 = v5234 & (3212277758 as u64);
    let mut v5236: u64 = v5231
        ^ (217334966445687808 as u64);
    let mut v5237: u64 = v5236.wrapping_sub(v5235);
    let mut v5238: u64 = v5225
        .wrapping_add(18298107374884355840 as u64);
    let mut v5239: u64 = v5238.wrapping_add(v5233);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5239);
    let mut v5241: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v5242: u32 = v5241 as u32;
    let mut v5243: u32 = (v5242 as u64 >> 8 as u64)
        as u32;
    let mut v5244: u32 = v5243 & 255u32;
    let mut v5245: u32 = v5244 ^ 225u32;
    let mut v5246: u32 = v5245 << 1 as u64;
    let mut v5247: u32 = v5246 & 166u32;
    let mut v5248: u32 = v5245.wrapping_add(20322131u32);
    let mut v5249: u32 = v5248.wrapping_sub(v5247);
    let mut v5250: u32 = v5249 ^ 10355283u32;
    let mut v5251: u32 = v5250 << 1 as u64;
    let mut v5252: u32 = v5251 & 11182u32;
    let mut v5253: u32 = v5250.wrapping_add(538252759u32);
    let mut v5254: u32 = v5253.wrapping_sub(v5252);
    let mut v5255: u64 = temari_payload_read_sized::<4>(ctx, v5239);
    let mut v5256: u32 = v5255 as u32;
    let mut v5257: u32 = v5198 ^ v5256;
    let mut v5258: u32 = v5254 ^ 566034630u32;
    let mut v5259: u64 = v5258 as u64;
    let mut v5260: u64 = v5237.wrapping_add(v5259);
    let mut v5261: u64 = v5260 << 2 as u64;
    let mut v5262: u64 = v5259
        ^ (108089430854107152 as u64);
    let mut v5263: u32 = v5258 << 1 as u64;
    let mut v5264: u32 = v5263 & 2079260638u32;
    let mut v5265: u64 = v5264 as u64;
    let mut v5266: u64 = v5239
        .wrapping_add(17577404207926800384 as u64);
    let mut v5267: u64 = v5266.wrapping_add(v5261);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5267);
    let mut v5269: u32 = v5200 & 255u32;
    let mut v5270: u32 = v5269 ^ 173u32;
    let mut v5271: u32 = v5270 << 1 as u64;
    let mut v5272: u32 = v5271 & 196u32;
    let mut v5273: u32 = v5270.wrapping_add(2977874530u32);
    let mut v5274: u32 = v5273.wrapping_sub(v5272);
    let mut v5275: u64 = temari_payload_read_sized::<4>(ctx, v5267);
    let mut v5276: u32 = v5275 as u32;
    let mut v5277: u32 = v5274 ^ 1849610950u32;
    let mut v5278: u32 = v5277 << 1 as u64;
    let mut v5279: u32 = v5278 & 1040197612u32;
    let mut v5280: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5276 as u64
    } else {
        (v5276 as u64)
            << (24 as u64 & 31 as u64)
            | v5276 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5281: u32 = v5277.wrapping_add(3214137334u32);
    let mut v5282: u32 = v5281.wrapping_sub(v5279);
    let mut v5283: u32 = v5169 ^ v5280;
    let mut v5284: u32 = v5282 ^ 1624492012u32;
    let mut v5285: u64 = v5284 as u64;
    let mut v5286: u64 = v5262.wrapping_add(v5285);
    let mut v5287: u64 = v5286.wrapping_sub(v5265);
    let mut v5288: u64 = v5287 << 2 as u64;
    let mut v5289: u64 = v5285
        ^ (288958359571284484 as u64);
    let mut v5290: u32 = v5284 << 1 as u64;
    let mut v5291: u32 = v5290 & 1304394742u32;
    let mut v5292: u64 = v5291 as u64;
    let mut v5293: u32 = (v5242 as u64 >> 24 as u64)
        as u32;
    let mut v5294: u64 = v5267
        .wrapping_add(18014386350293123008 as u64);
    let mut v5295: u64 = v5294.wrapping_add(v5288);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5295);
    let mut v5297: u32 = v5293 ^ 69u32;
    let mut v5298: u64 = v5297 as u64;
    let mut v5299: u64 = v5289.wrapping_add(v5298);
    let mut v5300: u64 = v5299.wrapping_sub(v5292);
    let mut v5301: u64 = v5300 << 2 as u64;
    let mut v5302: u64 = v5298
        ^ (1299851734574694433 as u64);
    let mut v5303: u32 = v5297 << 1 as u64;
    let mut v5304: u32 = v5303 & 444u32;
    let mut v5305: u64 = v5304 as u64;
    let mut v5306: u64 = v5302.wrapping_sub(v5305);
    let mut v5307: u64 = temari_payload_read_sized::<4>(ctx, v5295);
    let mut v5308: u32 = v5307 as u32;
    let mut v5309: u64 = v5301
        .wrapping_add(17290910635424413680 as u64);
    let mut v5310: u64 = v5309.wrapping_add(v5295);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5310);
    let mut v5312: u32 = (v5242 as u64 >> 16 as u64)
        as u32;
    let mut v5313: u32 = v5312 & 255u32;
    let mut v5314: u32 = v5313 ^ 168u32;
    let mut v5315: u32 = v5314 << 1 as u64;
    let mut v5316: u32 = v5315 & 324u32;
    let mut v5317: u32 = v5314.wrapping_add(35869858u32);
    let mut v5318: u32 = v5317.wrapping_sub(v5316);
    let mut v5319: u64 = temari_payload_read_sized::<4>(ctx, v5310);
    let mut v5320: u32 = v5319 as u32;
    let mut v5321: u32 = v5318 ^ 74954464u32;
    let mut v5322: u32 = v5321 << 1 as u64;
    let mut v5323: u32 = v5322 & 10536448u32;
    let mut v5324: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5320 as u64
    } else {
        (v5320 as u64)
            << (8 as u64 & 31 as u64)
            | v5320 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5325: u32 = v5321.wrapping_add(1500674816u32);
    let mut v5326: u32 = v5325.wrapping_sub(v5323);
    let mut v5327: u32 = v5229 ^ v5324;
    let mut v5328: u64 = v5327 as u64;
    let mut v5329: u32 = v5326 ^ 1596365229u32;
    let mut v5330: u64 = v5329 as u64;
    let mut v5331: u64 = v5306.wrapping_add(v5330);
    let mut v5332: u64 = v5331 << 2 as u64;
    let mut v5333: u64 = v5330 << 1 as u64;
    let mut v5334: u64 = v5333 & (1070727152 as u64);
    let mut v5335: u64 = v5330
        ^ (1299570315903827975 as u64);
    let mut v5336: u64 = v5332
        .wrapping_add(13247337135410773884 as u64);
    let mut v5337: u64 = v5336.wrapping_add(v5310);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5337);
    let mut v5339: u32 = (v5025 as u64 >> 16 as u64)
        as u32;
    let mut v5340: u32 = v5339 & 255u32;
    let mut v5341: u32 = v5340 ^ 43u32;
    let mut v5342: u32 = v5341 << 1 as u64;
    let mut v5343: u32 = v5342 & 124u32;
    let mut v5344: u32 = v5341.wrapping_add(2867006u32);
    let mut v5345: u32 = v5344.wrapping_sub(v5343);
    let mut v5346: u32 = v5345 ^ 768797u32;
    let mut v5347: u32 = v5346 << 1 as u64;
    let mut v5348: u32 = v5347 & 4196874u32;
    let mut v5349: u32 = v5346.wrapping_add(1852179717u32);
    let mut v5350: u32 = v5349.wrapping_sub(v5348);
    let mut v5351: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v5352: u32 = v5351 as u32;
    let mut v5353: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5352 as u64
    } else {
        (v5352 as u64)
            << (24 as u64 & 31 as u64)
            | v5352 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5354: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1411);
    let mut v5355: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1795);
    let mut v5356: u64 = v5355 ^ v5354;
    let mut v5357: u32 = v5356 as u32;
    let mut v5358: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5223 as u64
    } else {
        (v5223 as u64)
            << (8 as u64 & 31 as u64)
            | v5223 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5359: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5308 as u64
    } else {
        (v5308 as u64)
            << (16 as u64 & 31 as u64)
            | v5308 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5360: u64 = temari_payload_read_sized::<4>(ctx, v5337);
    let mut v5361: u32 = v5360 as u32;
    let mut v5362: u32 = v5350 ^ 1850081669u32;
    let mut v5363: u64 = v5362 as u64;
    let mut v5364: u64 = v5335.wrapping_add(v5363);
    let mut v5365: u64 = v5364.wrapping_sub(v5334);
    let mut v5366: u64 = v5365 << 2 as u64;
    let mut v5367: u64 = v5366
        .wrapping_add(13248462810094239716 as u64);
    let mut v5368: u64 = v5367.wrapping_add(v5337);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5368);
    let mut v5370: u64 = temari_payload_read_sized::<4>(ctx, v5368);
    let mut v5371: u32 = v5370 as u32;
    let mut v5372: u32 = v5283 ^ v5371;
    let mut v5373: u64 = v5372 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v973, v5373);
    let mut v5375: u64 = v5363 << 1 as u64;
    let mut v5376: u64 = v5375 & (805303794 as u64);
    let mut v5377: u64 = v5363
        ^ (870938555268990214 as u64);
    let mut v5378: u64 = v5377.wrapping_sub(v5376);
    let mut v5379: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2002);
    let mut v5380: u32 = v5379 as u32;
    let mut v5381: u32 = v5380 ^ 1889807918u32;
    temari_payload_write_sized::<4>(ctx, (*s).v1276, v5328);
    let mut v5383: u32 = v5381 & v5327;
    let mut v5384: u32 = v5383 << 1 as u64;
    let mut v5385: u32 = v5384 & 1974879700u32;
    let mut v5386: u32 = v5383.wrapping_sub(v5385);
    let mut v5387: u32 = v5381.wrapping_add(v5327);
    let mut v5388: u32 = v5387 ^ 1392962012u32;
    let mut v5389: u32 = v5387 << 1 as u64;
    let mut v5390: u32 = v5389 & 2785924024u32;
    let mut v5391: u32 = v5390.wrapping_add(v5388);
    let mut v5392: u32 = v5386 << 1 as u64;
    let mut v5393: u32 = v5392.wrapping_add(4122363348u32);
    let mut v5394: u32 = v5393 ^ 172603946u32;
    let mut v5395: u32 = v5394.wrapping_add(2u32);
    let mut v5396: u32 = v5395 ^ 3216932691u32;
    let mut v5397: u32 = v5391.wrapping_add(v5396);
    let mut v5398: u32 = v5395 << 1 as u64;
    let mut v5399: u32 = v5398 & 2138898084u32;
    let mut v5400: u32 = v5397.wrapping_add(v5399);
    let mut v5401: u32 = v5400 << 1 as u64;
    let mut v5402: u32 = v5401.wrapping_add(3665112482u32);
    let mut v5403: u32 = v5402 & 3284464776u32;
    let mut v5404: u32 = v5400.wrapping_add(1327304981u32);
    let mut v5405: u32 = v5404.wrapping_sub(v5403);
    let mut v5406: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549760 as u64);
    let mut v5407: u64 = temari_payload_read_sized::<4>(ctx, v5406);
    let mut v5408: u32 = v5407 as u32;
    let mut v5409: u32 = v5405 ^ v5408;
    let mut v5410: u64 = v5409 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v920, v5410);
    let mut v5412: u32 = (v5409 as u64 >> 16 as u64)
        as u32;
    let mut v5413: u32 = v5412 & 255u32;
    let mut v5414: u32 = v5413 ^ 158u32;
    let mut v5415: u32 = v5414 << 1 as u64;
    let mut v5416: u32 = v5415 & 428u32;
    let mut v5417: u32 = v5414.wrapping_add(472875478u32);
    let mut v5418: u32 = v5417.wrapping_sub(v5416);
    let mut v5419: u32 = v5418 ^ 208306406u32;
    let mut v5420: u32 = v5419 << 1 as u64;
    let mut v5421: u32 = v5420 & 8505066u32;
    let mut v5422: u32 = v5419.wrapping_add(239264629u32);
    let mut v5423: u32 = v5422.wrapping_sub(v5421);
    let mut v5424: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1823);
    let mut v5425: u32 = v5424 as u32;
    let mut v5426: u32 = v5257.wrapping_add(1009811533u32);
    let mut v5427: u32 = v5426.wrapping_add(v5425);
    let mut v5428: u32 = v5427 ^ 1974334694u32;
    let mut v5429: u64 = temari_payload_read_sized::<4>(ctx, (*s).v969);
    let mut v5430: u32 = v5429 as u32;
    let mut v5431: u32 = v5428.wrapping_add(v5430);
    let mut v5432: u32 = v5427 << 1 as u64;
    let mut v5433: u32 = v5432 & 3948669388u32;
    let mut v5434: u32 = v5431.wrapping_add(v5433);
    let mut v5435: u32 = v5434 << 1 as u64;
    let mut v5436: u32 = v5435.wrapping_add(346297910u32);
    let mut v5437: u32 = v5436 & 3821423712u32;
    let mut v5438: u32 = v5434.wrapping_sub(v5437);
    let mut v5439: u32 = v5358 ^ v5359;
    let mut v5440: u32 = v5439 ^ v5353;
    let mut v5441: u32 = v5440 ^ v5357;
    let mut v5442: u32 = v5441 ^ v5361;
    let mut v5443: u32 = v5442 ^ 638655692u32;
    let mut v5444: u32 = v5443 << 1 as u64;
    let mut v5445: u32 = v5444 & 2506164378u32;
    let mut v5446: u32 = v5443.wrapping_sub(v5445);
    let mut v5447: u32 = v5446.wrapping_add(1253082189u32);
    let mut v5448: u64 = v5447 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v710, v5448);
    let mut v5450: u32 = v5423 ^ 503833207u32;
    let mut v5451: u64 = v5450 as u64;
    let mut v5452: u64 = v5378.wrapping_add(v5451);
    let mut v5453: u64 = v5452 << 2 as u64;
    let mut v5454: u64 = v5451 << 1 as u64;
    let mut v5455: u64 = v5454 & (1862266620 as u64);
    let mut v5456: u64 = v5451
        ^ (950281031787743361 as u64);
    let mut v5457: u64 = v5456.wrapping_sub(v5455);
    let mut v5458: u64 = v5368
        .wrapping_add(14962989852633590760 as u64);
    let mut v5459: u64 = v5458.wrapping_add(v5453);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5459);
    let mut v5461: u64 = v5457 << 2 as u64;
    let mut v5462: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549528 as u64);
    let mut v5463: u64 = temari_payload_read_sized::<4>(ctx, v5462);
    let mut v5464: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1964);
    let mut v5465: u64 = v5464 ^ v5463;
    let mut v5466: u64 = temari_payload_read_sized::<4>(ctx, v5459);
    let mut v5467: u64 = v5465 ^ v5466;
    let mut v5468: u32 = v5467 as u32;
    let mut v5469: u32 = v5438.wrapping_add(4231344459u32);
    let mut v5470: u64 = v5469 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1010, v5470);
    let mut v5472: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549696 as u64);
    let mut v5473: u64 = temari_payload_read_sized::<4>(ctx, v5472);
    let mut v5474: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2013);
    let mut v5475: u64 = v5474 ^ v5473;
    let mut v5476: u32 = v5475 as u32;
    let mut v5477: u32 = v5447 ^ v5476;
    let mut v5478: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549864 as u64);
    let mut v5479: u64 = temari_payload_read_sized::<8>(ctx, v5478);
    let mut v5480: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1013);
    let mut v5481: u64 = v5480 ^ v5479;
    let mut v5482: u32 = v5481 as u32;
    let mut v5483: u32 = v5469 ^ v5482;
    let mut v5484: u32 = (v5477 as u64 >> 24 as u64)
        as u32;
    let mut v5485: u64 = v5459
        .wrapping_add(14645619946558578172 as u64);
    let mut v5486: u64 = v5485.wrapping_add(v5461);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5486);
    let mut v5488: u32 = (v5483 as u64 >> 22 as u64)
        as u32;
    let mut v5489: u32 = v5488 & 1020u32;
    let mut v5490: u32 = v5489 ^ 384u32;
    let mut v5491: u64 = v5490 as u64;
    let mut v5492: u64 = v5486.wrapping_add(v5491);
    let mut v5493: u64 = temari_payload_read_sized::<4>(ctx, v5492);
    let mut v5494: u32 = v5493 as u32;
    let mut v5495: u32 = v5484 ^ 119u32;
    let mut v5496: u64 = v5495 as u64;
    let mut v5497: u64 = v5457.wrapping_add(v5496);
    let mut v5498: u64 = v5497 << 2 as u64;
    let mut v5499: u64 = v5498.wrapping_add(v5485);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5499);
    let mut v5501: u64 = temari_payload_read_sized::<4>(ctx, v5499);
    let mut v5502: u32 = v5501 as u32;
    let mut v5503: u64 = v5496
        ^ (1742898082179320512 as u64);
    let mut v5504: u32 = v5495 << 1 as u64;
    let mut v5505: u32 = v5504 & 126u32;
    let mut v5506: u64 = v5505 as u64;
    let mut v5507: u64 = temari_payload_read_sized::<8>(ctx, (*s).v920);
    let mut v5508: u32 = v5507 as u32;
    let mut v5509: u32 = (v5508 as u64 >> 24 as u64)
        as u32;
    let mut v5510: u32 = v5509 ^ 101u32;
    let mut v5511: u64 = v5510 as u64;
    let mut v5512: u64 = v5503.wrapping_add(v5496);
    let mut v5513: u64 = v5512.wrapping_sub(v5506);
    let mut v5514: u64 = v5513.wrapping_add(v5511);
    let mut v5515: u64 = v5514 << 2 as u64;
    let mut v5516: u32 = (v5483 as u64 >> 8 as u64)
        as u32;
    let mut v5517: u32 = v5516 & 255u32;
    let mut v5518: u32 = v5517 ^ 31u32;
    let mut v5519: u32 = v5518 << 1 as u64;
    let mut v5520: u32 = v5519 & 388u32;
    let mut v5521: u32 = v5518.wrapping_add(4291295682u32);
    let mut v5522: u32 = v5521.wrapping_sub(v5520);
    let mut v5523: u32 = v5522 ^ 1573220542u32;
    let mut v5524: u32 = v5523 << 1 as u64;
    let mut v5525: u32 = v5524 & 67854u32;
    let mut v5526: u32 = v5523.wrapping_add(1436607623u32);
    let mut v5527: u32 = v5526.wrapping_sub(v5525);
    let mut v5528: u64 = v5511
        ^ (1274520623390994549 as u64);
    let mut v5529: u32 = v5509 << 1 as u64;
    let mut v5530: u32 = v5529 & 276u32;
    let mut v5531: u64 = v5530 as u64;
    let mut v5532: u64 = v5528.wrapping_sub(v5531);
    let mut v5533: u64 = v5515
        .wrapping_add(11475151744992269568 as u64);
    let mut v5534: u64 = v5533.wrapping_add(v5486);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5534);
    let mut v5536: u32 = v5527 ^ 4154617222u32;
    let mut v5537: u64 = v5536 as u64;
    let mut v5538: u64 = v5532.wrapping_add(v5537);
    let mut v5539: u64 = v5538 << 2 as u64;
    let mut v5540: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5502 as u64
    } else {
        (v5502 as u64)
            << (8 as u64 & 31 as u64)
            | v5502 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5541: u32 = v5540 ^ v5468;
    let mut v5542: u64 = v5537 << 1 as u64;
    let mut v5543: u64 = v5542 & (2004854622 as u64);
    let mut v5544: u64 = v5537
        ^ (2342175288693107792 as u64);
    let mut v5545: u64 = v5544.wrapping_sub(v5543);
    let mut v5546: u64 = temari_payload_read_sized::<4>(ctx, v5534);
    let mut v5547: u64 = v5546 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1807, v5547);
    let mut v5549: u64 = v5539
        .wrapping_add(13348661580145573420 as u64);
    let mut v5550: u64 = v5549.wrapping_add(v5534);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5550);
    let mut v5552: u32 = v5483 & 255u32;
    let mut v5553: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550152 as u64);
    let mut v5554: u64 = temari_payload_read_sized::<4>(ctx, v5553);
    let mut v5555: u32 = v5554 as u32;
    let mut v5556: u32 = v5372 ^ v5555;
    let mut v5557: u32 = v5556 ^ 1185630652u32;
    let mut v5558: u64 = v5557 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1411, v5558);
    let mut v5560: u32 = (v5477 as u64 >> 8 as u64)
        as u32;
    let mut v5561: u32 = v5560 & 255u32;
    let mut v5562: u32 = v5477 & 255u32;
    let mut v5563: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549968 as u64);
    let mut v5564: u64 = temari_payload_read_sized::<4>(ctx, v5563);
    let mut v5565: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1725);
    let mut v5566: u64 = v5565 ^ v5564;
    let mut v5567: u32 = v5566 as u32;
    let mut v5568: u32 = v5557 ^ v5567;
    let mut v5569: u64 = v5568 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v871, v5569);
    let mut v5571: u32 = (v5568 as u64 >> 16 as u64)
        as u32;
    let mut v5572: u32 = v5571 & 255u32;
    let mut v5573: u32 = v5572 ^ 145u32;
    let mut v5574: u32 = v5573 << 1 as u64;
    let mut v5575: u32 = v5574 & 370u32;
    let mut v5576: u32 = v5573.wrapping_add(1621910201u32);
    let mut v5577: u32 = v5576.wrapping_sub(v5575);
    let mut v5578: u32 = v5577 ^ 837700304u32;
    let mut v5579: u32 = v5578 << 1 as u64;
    let mut v5580: u32 = v5579 & 545265422u32;
    let mut v5581: u32 = v5578.wrapping_add(483920775u32);
    let mut v5582: u32 = v5581.wrapping_sub(v5580);
    let mut v5583: u32 = v5561 ^ 106u32;
    let mut v5584: u32 = v5583 << 1 as u64;
    let mut v5585: u32 = v5584 & 110u32;
    let mut v5586: u32 = v5583.wrapping_add(2643680311u32);
    let mut v5587: u32 = v5586.wrapping_sub(v5585);
    let mut v5588: u32 = v5587 ^ 425411728u32;
    let mut v5589: u32 = v5588 << 1 as u64;
    let mut v5590: u32 = v5589 & 9450402u32;
    let mut v5591: u32 = v5588.wrapping_add(3950852561u32);
    let mut v5592: u32 = v5591.wrapping_sub(v5590);
    let mut v5593: u32 = v5582 ^ 1301947141u32;
    let mut v5594: u64 = v5593 as u64;
    let mut v5595: u64 = v5545.wrapping_add(v5594);
    let mut v5596: u64 = v5595 << 2 as u64;
    let mut v5597: u64 = v5594
        ^ (576619221597881792 as u64);
    let mut v5598: u32 = v5593 << 1 as u64;
    let mut v5599: u32 = v5598 & 2080240766u32;
    let mut v5600: u64 = v5599 as u64;
    let mut v5601: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5494 as u64
    } else {
        (v5494 as u64)
            << (8 as u64 & 31 as u64)
            | v5494 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5602: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549720 as u64);
    let mut v5603: u64 = temari_payload_read_sized::<4>(ctx, v5602);
    let mut v5604: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1972);
    let mut v5605: u64 = v5604 ^ v5603;
    let mut v5606: u32 = v5605 as u32;
    let mut v5607: u32 = v5601 ^ v5606;
    let mut v5608: u64 = temari_payload_read_sized::<4>(ctx, v5550);
    let mut v5609: u32 = v5608 as u32;
    let mut v5610: u64 = v5550
        .wrapping_add(9078042918937120448 as u64);
    let mut v5611: u64 = v5610.wrapping_add(v5596);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5611);
    let mut v5613: u64 = temari_payload_read_sized::<4>(ctx, v5611);
    let mut v5614: u32 = v5613 as u32;
    (*s).v5615 = v5607 ^ v5614;
    let mut v5616: u32 = v5592 ^ 1874141585u32;
    let mut v5617: u64 = v5616 as u64;
    let mut v5618: u64 = v5597.wrapping_add(v5617);
    let mut v5619: u64 = v5618.wrapping_sub(v5600);
    let mut v5620: u64 = v5619 << 2 as u64;
    let mut v5621: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5609 as u64
    } else {
        (v5609 as u64)
            << (24 as u64 & 31 as u64)
            | v5609 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v5622 = v5541 ^ v5621;
    let mut v5623: u64 = v5617 << 1 as u64;
    let mut v5624: u64 = v5623 & (4293918174 as u64);
    let mut v5625: u64 = v5617
        ^ (1802729105641701648 as u64);
    let mut v5626: u64 = v5625.wrapping_sub(v5624);
    let mut v5627: u64 = v5611
        .wrapping_add(16140267187318024448 as u64);
    let mut v5628: u64 = v5627.wrapping_add(v5620);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5628);
    let mut v5630: u64 = temari_payload_read_sized::<8>(ctx, (*s).v920);
    let mut v5631: u32 = v5630 as u32;
    let mut v5632: u32 = (v5631 as u64 >> 8 as u64)
        as u32;
    let mut v5633: u32 = v5632 & 255u32;
    let mut v5634: u32 = v5633 ^ 201u32;
    let mut v5635: u32 = v5634 << 1 as u64;
    let mut v5636: u32 = v5635 & 284u32;
    let mut v5637: u32 = v5634.wrapping_add(2058644366u32);
    let mut v5638: u32 = v5637.wrapping_sub(v5636);
    let mut v5639: u32 = v5638 ^ 989217679u32;
    let mut v5640: u32 = v5639 << 1 as u64;
    let mut v5641: u32 = v5640 & 3426u32;
    let mut v5642: u32 = v5639.wrapping_add(136435377u32);
    let mut v5643: u32 = v5642.wrapping_sub(v5641);
    let mut v5644: u32 = v5562 ^ 6u32;
    let mut v5645: u32 = v5644 << 1 as u64;
    let mut v5646: u32 = v5645 & 268u32;
    let mut v5647: u32 = v5644.wrapping_add(223579526u32);
    let mut v5648: u32 = v5647.wrapping_sub(v5646);
    let mut v5649: u32 = v5648 ^ 3086192078u32;
    let mut v5650: u32 = v5649 << 1 as u64;
    let mut v5651: u32 = v5650 & 1698693278u32;
    let mut v5652: u32 = v5649.wrapping_add(4155127887u32);
    let mut v5653: u32 = v5652.wrapping_sub(v5651);
    let mut v5654: u32 = v5643 ^ 1214512687u32;
    let mut v5655: u64 = v5654 as u64;
    let mut v5656: u64 = v5626.wrapping_add(v5655);
    let mut v5657: u64 = v5656 << 2 as u64;
    let mut v5658: u64 = v5655 << 1 as u64;
    let mut v5659: u64 = v5658 & (2264859518 as u64);
    let mut v5660: u64 = v5655
        ^ (1573402154401344 as u64);
    let mut v5661: u64 = temari_payload_read_sized::<4>(ctx, v5628);
    let mut v5662: u64 = v5661 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v969, v5662);
    let mut v5664: u64 = v5628
        .wrapping_add(11235827651142745024 as u64);
    let mut v5665: u64 = v5664.wrapping_add(v5657);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5665);
    let mut v5667: u32 = v5653 ^ 1292515423u32;
    let mut v5668: u64 = v5667 as u64;
    let mut v5669: u64 = v5660.wrapping_add(v5668);
    let mut v5670: u64 = v5669.wrapping_sub(v5659);
    let mut v5671: u64 = v5670 << 2 as u64;
    let mut v5672: u32 = v5552 ^ 169u32;
    let mut v5673: u32 = v5672 << 1 as u64;
    let mut v5674: u32 = v5673 & 334u32;
    let mut v5675: u32 = v5672.wrapping_add(1385291687u32);
    let mut v5676: u32 = v5675.wrapping_sub(v5674);
    let mut v5677: u32 = v5676 ^ 286389446u32;
    let mut v5678: u32 = v5677 << 1 as u64;
    let mut v5679: u32 = v5678 & 2147502730u32;
    let mut v5680: u32 = v5677.wrapping_add(1616127301u32);
    let mut v5681: u32 = v5680.wrapping_sub(v5679);
    let mut v5682: u64 = v5668 << 1 as u64;
    let mut v5683: u64 = v5682 & (4152360378 as u64);
    let mut v5684: u64 = v5668
        ^ (874013982107631906 as u64);
    let mut v5685: u64 = v5684.wrapping_sub(v5683);
    let mut v5686: u64 = temari_payload_read_sized::<4>(ctx, v5665);
    let mut v5687: u32 = v5686 as u32;
    let mut v5688: u64 = v5665
        .wrapping_add(18440450465091946240 as u64);
    let mut v5689: u64 = v5688.wrapping_add(v5671);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5689);
    let mut v5691: u32 = v5681 ^ 601099847u32;
    let mut v5692: u64 = v5691 as u64;
    let mut v5693: u64 = v5685.wrapping_add(v5692);
    let mut v5694: u64 = v5693 << 2 as u64;
    let mut v5695: u32 = (v5483 as u64 >> 16 as u64)
        as u32;
    let mut v5696: u32 = v5695 & 255u32;
    let mut v5697: u32 = v5696 ^ 19u32;
    let mut v5698: u32 = v5697 << 1 as u64;
    let mut v5699: u32 = v5698 & 478u32;
    let mut v5700: u32 = v5697.wrapping_add(1064705519u32);
    let mut v5701: u32 = v5700.wrapping_sub(v5699);
    let mut v5702: u32 = v5701 ^ 525730275u32;
    let mut v5703: u32 = v5702 << 1 as u64;
    let mut v5704: u32 = v5703 & 4199580u32;
    let mut v5705: u32 = v5702.wrapping_add(200485454u32);
    let mut v5706: u32 = v5705.wrapping_sub(v5704);
    let mut v5707: u64 = v5692 << 1 as u64;
    let mut v5708: u64 = v5707 & (401975294 as u64);
    let mut v5709: u64 = v5692
        ^ (297310205249924096 as u64);
    let mut v5710: u64 = temari_payload_read_sized::<4>(ctx, v5689);
    let mut v5711: u32 = v5710 as u32;
    let mut v5712: u64 = v5694
        .wrapping_add(14950688145279023992 as u64);
    let mut v5713: u64 = v5712.wrapping_add(v5689);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5713);
    let mut v5715: u32 = v5706 ^ 735262348u32;
    let mut v5716: u64 = v5715 as u64;
    let mut v5717: u64 = v5709.wrapping_add(v5716);
    let mut v5718: u64 = v5717.wrapping_sub(v5708);
    let mut v5719: u64 = v5718 << 2 as u64;
    let mut v5720: u32 = (v5477 as u64 >> 16 as u64)
        as u32;
    let mut v5721: u32 = v5720 & 255u32;
    let mut v5722: u32 = v5721 ^ 154u32;
    let mut v5723: u32 = v5722 << 1 as u64;
    let mut v5724: u32 = v5723 & 228u32;
    let mut v5725: u32 = v5722.wrapping_add(2602201202u32);
    let mut v5726: u32 = v5725.wrapping_sub(v5724);
    let mut v5727: u32 = v5726 ^ 186265820u32;
    let mut v5728: u32 = v5727 << 1 as u64;
    let mut v5729: u32 = v5728 & 13484u32;
    let mut v5730: u32 = v5727.wrapping_add(1208490582u32);
    let mut v5731: u32 = v5730.wrapping_sub(v5729);
    let mut v5732: u64 = v5716
        ^ (3495077276108875041 as u64);
    let mut v5733: u32 = v5715 << 1 as u64;
    let mut v5734: u32 = v5733 & 1576744380u32;
    let mut v5735: u64 = v5734 as u64;
    let mut v5736: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1807);
    let mut v5737: u32 = v5736 as u32;
    (*s).v5738 = (if 8 as u64 & 31 as u64
        == 0 as u64
    {
        v5737 as u64
    } else {
        (v5737 as u64)
            << (8 as u64 & 31 as u64)
            | v5737 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5739: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1966);
    let mut v5740: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549904 as u64);
    let mut v5741: u64 = temari_payload_read_sized::<8>(ctx, v5740);
    let mut v5742: u64 = v5741 ^ v5739;
    (*s).v5743 = v5742 as u32;
    (*s).v5744 = (if 16 as u64 & 31 as u64
        == 0 as u64
    {
        v5711 as u64
    } else {
        (v5711 as u64)
            << (16 as u64 & 31 as u64)
            | v5711 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5745: u64 = temari_payload_read_sized::<4>(ctx, v5713);
    let mut v5746: u32 = v5745 as u32;
    let mut v5747: u64 = v5719
        .wrapping_add(17257503252709855232 as u64);
    let mut v5748: u64 = v5747.wrapping_add(v5713);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5748);
    let mut v5750: u64 = temari_payload_read_sized::<4>(ctx, v5748);
    (*s).v5751 = v5750 as u32;
    let mut v5752: u32 = v5731 ^ 3624426070u32;
    let mut v5753: u64 = v5752 as u64;
    let mut v5754: u64 = v5732.wrapping_add(v5753);
    let mut v5755: u64 = v5754.wrapping_sub(v5735);
    let mut v5756: u64 = v5755 << 2 as u64;
    let mut v5757: u64 = v5753 << 1 as u64;
    let mut v5758: u64 = v5757 & (2143084286 as u64);
    (*s).v5759 = (if 24 as u64 & 31 as u64
        == 0 as u64
    {
        v5687 as u64
    } else {
        (v5687 as u64)
            << (24 as u64 & 31 as u64)
            | v5687 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5760: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1975);
    let mut v5761: u64 = v5760 ^ v5741;
    (*s).v5762 = v5761 as u32;
    (*s).v5763 = (if 16 as u64 & 31 as u64
        == 0 as u64
    {
        v5746 as u64
    } else {
        (v5746 as u64)
            << (16 as u64 & 31 as u64)
            | v5746 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5764: u64 = v5756
        .wrapping_add(4466434969274051452 as u64);
    let mut v5765: u64 = v5764.wrapping_add(v5748);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5765);
    let mut v5767: u64 = temari_payload_read_sized::<4>(ctx, v5765);
    (*s).v5768 = v5767 as u32;
    let mut v5769: u64 = v5753
        ^ (2488554903717384320 as u64);
    let mut v5770: u64 = v5769.wrapping_sub(v5758);
    let mut v5771: u64 = temari_payload_read_sized::<4>(ctx, (*s).v871);
    let mut v5772: u64 = v5771 >> 24 as u64;
    let mut v5773: u64 = v5772 & (255 as u64);
    let mut v5774: u64 = v5773 ^ (48 as u64);
    let mut v5775: u64 = v5770.wrapping_add(v5774);
    let mut v5776: u64 = v5775 << 2 as u64;
    let mut v5777: u64 = v5774 << 2 as u64;
    let mut v5778: u64 = v5765
        .wrapping_add(8492524458840014336 as u64);
    (*s).v5779 = v5778.wrapping_add(v5776);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, (*s).v5779);
    (*s).v5781 = (*s).v5779.wrapping_sub(v5777);
    let mut v5782: u64 = temari_payload_read_sized::<1>(ctx, (*s).v920);
    let mut v5783: u32 = v5782 as u32;
    let mut v5784: u32 = v5783 & 255u32;
    let mut v5785: u32 = v5784 ^ 105u32;
    let mut v5786: u32 = v5785 << 1 as u64;
    let mut v5787: u32 = v5786 & 392u32;
    let mut v5788: u32 = v5785.wrapping_add(3736710596u32);
    let mut v5789: u32 = v5788.wrapping_sub(v5787);
    let mut v5790: u32 = v5789 ^ 2050849768u32;
    let mut v5791: u32 = v5790 << 1 as u64;
    let mut v5792: u32 = v5791 & 151530158u32;
    let mut v5793: u32 = v5790.wrapping_add(2277971287u32);
    (*s).v5794 = v5793.wrapping_sub(v5792);
    (*s).v5795 = v5771 as u32;
    let mut v5796: u32 = ((*s).v5795 as u64 >> 8 as u64)
        as u32;
    let mut v5797: u32 = v5796 & 255u32;
    let mut v5798: u32 = v5797 ^ 249u32;
    let mut v5799: u32 = v5798 << 1 as u64;
    let mut v5800: u32 = v5799 & 148u32;
    let mut v5801: u32 = v5798.wrapping_add(268143690u32);
    let mut v5802: u32 = v5801.wrapping_sub(v5800);
    (*s).v5803 = v5802 ^ 98797838u32;
    (*s).v5804 = (*s).v5803 << 1 as u64;
    return 4 as u32;
}

