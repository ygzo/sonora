#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_423036_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_423036_chunk_3(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_423036_state,
) -> u32 {
    let mut v4276: u32 = (*s).v4275.wrapping_sub((*s).v4274);
    let mut v4277: u32 = v4276 ^ 1090722077u32;
    let mut v4278: u64 = v4277 as u64;
    let mut v4279: u64 = v4278 << 2 as u64;
    let mut v4280: u64 = v4279.wrapping_add((*s).v4177);
    let mut v4281: u64 = temari_payload_read_sized::<4>(ctx, v4280);
    let mut v4282: u32 = v4281 as u32;
    let mut v4283: u32 = (*s).v4229 & 255u32;
    let mut v4284: u32 = v4283 ^ 1498406838u32;
    let mut v4285: u32 = (*s).v4229 << 1 as u64;
    let mut v4286: u32 = v4285 & 378u32;
    let mut v4287: u32 = v4286 ^ 18u32;
    let mut v4288: u32 = v4287.wrapping_add(v4284);
    let mut v4289: u32 = v4283 ^ 108u32;
    let mut v4290: u32 = v4289 << 1 as u64;
    let mut v4291: u32 = v4290 & 448u32;
    let mut v4292: u32 = v4289.wrapping_add(1320696288u32);
    let mut v4293: u32 = v4292.wrapping_sub(v4291);
    let mut v4294: u32 = (*s).v4252 ^ 1946281893u32;
    let mut v4295: u64 = v4294 as u64;
    let mut v4296: u64 = v4295 << 2 as u64;
    let mut v4297: u64 = v4296.wrapping_add((*s).v3972);
    let mut v4298: u64 = temari_payload_read_sized::<4>(ctx, v4297);
    let mut v4299: u32 = v4298 as u32;
    let mut v4300: u32 = v4293 ^ 163068401u32;
    let mut v4301: u32 = v4300 << 1 as u64;
    let mut v4302: u32 = v4301 & 2214598844u32;
    let mut v4303: u32 = v4300.wrapping_add(1380605022u32);
    let mut v4304: u32 = v4303.wrapping_sub(v4302);
    let mut v4305: u32 = v4304 ^ 357194878u32;
    let mut v4306: u64 = v4305 as u64;
    let mut v4307: u32 = v4288 << 1 as u64;
    let mut v4308: u32 = v4307.wrapping_add(5788u32);
    let mut v4309: u32 = v4308 & 19032u32;
    let mut v4310: u32 = v4309 ^ 4294443007u32;
    let mut v4311: u32 = v4288.wrapping_add(649146491u32);
    let mut v4312: u32 = v4311.wrapping_add(v4310);
    let mut v4313: u64 = v4306 << 2 as u64;
    let mut v4314: u64 = v4313.wrapping_add((*s).v3972);
    let mut v4315: u64 = temari_payload_read_sized::<4>(ctx, v4314);
    let mut v4316: u32 = v4315 as u32;
    let mut v4317: u32 = (*s).v4212 ^ 1000727684u32;
    let mut v4318: u32 = v4317 & 1807157550u32;
    let mut v4319: u32 = v4317 << 1 as u64;
    let mut v4320: u32 = v4319 & 1392513100u32;
    let mut v4321: u32 = v4318.wrapping_add(1031842486u32);
    let mut v4322: u32 = v4321.wrapping_sub(v4320);
    let mut v4323: u32 = v4317 & 1807157713u32;
    let mut v4324: u32 = (*s).v4220 ^ (*s).v4225;
    let mut v4325: u32 = v4324 ^ 94017041u32;
    let mut v4326: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4325 as u64
    } else {
        (v4325 as u64)
            << (8 as u64 & 31 as u64)
            | v4325 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4327: u32 = v4323 ^ v4322;
    let mut v4328: u32 = v4327 ^ 371567282u32;
    let mut v4329: u32 = v4328 << 1 as u64;
    let mut v4330: u32 = v4329 & 761414444u32;
    let mut v4331: u32 = v4328.wrapping_add(385460118u32);
    let mut v4332: u32 = v4331.wrapping_sub(v4330);
    let mut v4333: u32 = (*s).v4242 ^ v4299;
    let mut v4334: u32 = v4333 ^ 189534002u32;
    let mut v4335: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4334 as u64
    } else {
        (v4334 as u64)
            << (24 as u64 & 31 as u64)
            | v4334 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4336: u32 = v4312 ^ v4316;
    let mut v4337: u32 = v4336 ^ 1897352837u32;
    let mut v4338: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4337 as u64
    } else {
        (v4337 as u64)
            << (16 as u64 & 31 as u64)
            | v4337 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4339: u32 = v4326 ^ v4282;
    let mut v4340: u32 = v4339 ^ (*s).v4266;
    let mut v4341: u32 = v4340 ^ v4338;
    let mut v4342: u32 = v4341 ^ v4335;
    let mut v4343: u64 = v4342 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v799, v4343);
    let mut v4345: u32 = ((*s).v4229 as u64 >> 16 as u64)
        as u32;
    let mut v4346: u32 = v4345 & 255u32;
    let mut v4347: u64 = v4346 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v728, v4347);
    let mut v4349: u32 = v4346 ^ 35u32;
    let mut v4350: u32 = ((*s).v4229 as u64 >> 15 as u64)
        as u32;
    let mut v4351: u32 = v4350 & 184u32;
    let mut v4352: u32 = (v4342 as u64 >> 24 as u64)
        as u32;
    let mut v4353: u64 = v4352 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v870, v4353);
    let mut v4355: u32 = v4352 ^ 15906u32;
    let mut v4356: u32 = v4355.wrapping_add(1u32);
    let mut v4357: u64 = v4356 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v793, v4357);
    let mut v4359: u32 = v4356 ^ 1878914751u32;
    let mut v4360: u32 = v4352 ^ 125u32;
    let mut v4361: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    let mut v4362: u64 = v4361
        .wrapping_add(18446744072676855669 as u64);
    let mut v4363: u32 = ((*s).v4229 as u64 >> 6 as u64)
        as u32;
    let mut v4364: u32 = v4363 & 1020u32;
    let mut v4365: u32 = v4364 ^ 384u32;
    let mut v4366: u64 = v4365 as u64;
    let mut v4367: u64 = v4362.wrapping_add(v4366);
    let mut v4368: u64 = temari_payload_read_sized::<4>(ctx, v4367);
    let mut v4369: u32 = v4368 as u32;
    let mut v4370: u32 = v4369.wrapping_mul(2467934559u32);
    let mut v4371: u32 = v4369.wrapping_mul(640901822u32);
    let mut v4372: u32 = v4371.wrapping_add(4187601614u32);
    let mut v4373: u32 = v4372 & 3588727882u32;
    let mut v4374: u32 = v4370.wrapping_add(1740681100u32);
    let mut v4375: u32 = v4374.wrapping_sub(v4373);
    let mut v4376: u32 = v4375 ^ 3736284101u32;
    let mut v4377: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4376 as u64
    } else {
        (v4376 as u64)
            << (24 as u64 & 31 as u64)
            | v4376 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4378: u64 = temari_payload_read_sized::<8>(ctx, (*s).v677);
    let mut v4379: u64 = v4378
        .wrapping_add(18446744071968301753 as u64);
    let mut v4380: u32 = ((*s).v4212 as u64 >> 14 as u64)
        as u32;
    let mut v4381: u32 = v4380 & 1020u32;
    let mut v4382: u32 = v4381 ^ 588u32;
    let mut v4383: u64 = v4382 as u64;
    let mut v4384: u64 = v4379.wrapping_add(v4383);
    let mut v4385: u64 = temari_payload_read_sized::<4>(ctx, v4384);
    let mut v4386: u32 = v4385 as u32;
    let mut v4387: u32 = v4377 ^ v4386;
    let mut v4388: u64 = v4387 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v669, v4388);
    let mut v4390: u32 = ((*s).v4229 as u64 >> 22 as u64)
        as u32;
    let mut v4391: u32 = v4390 & 1020u32;
    let mut v4392: u32 = v4391 ^ 348u32;
    let mut v4393: u64 = v4392 as u64;
    let mut v4394: u64 = v4362.wrapping_add(v4393);
    let mut v4395: u64 = temari_payload_read_sized::<4>(ctx, v4394);
    let mut v4396: u32 = v4395 as u32;
    let mut v4397: u32 = v4396.wrapping_mul(2467934559u32);
    let mut v4398: u32 = v4396.wrapping_mul(640901822u32);
    let mut v4399: u32 = v4398.wrapping_add(4187601614u32);
    let mut v4400: u32 = v4399 & 3378130498u32;
    let mut v4401: u32 = v4397.wrapping_add(1635382408u32);
    let mut v4402: u32 = v4401.wrapping_sub(v4400);
    let mut v4403: u32 = v4402 ^ 3505254081u32;
    let mut v4404: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4403 as u64
    } else {
        (v4403 as u64)
            << (8 as u64 & 31 as u64)
            | v4403 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4405: u64 = (*s).v4205 >> 14 as u64;
    let mut v4406: u64 = v4405 & (1020 as u64);
    let mut v4407: u64 = v4406 ^ (68 as u64);
    let mut v4408: u64 = v4379.wrapping_add(v4407);
    let mut v4409: u64 = temari_payload_read_sized::<4>(ctx, v4408);
    let mut v4410: u32 = v4409 as u32;
    let mut v4411: u32 = v4404 ^ v4410;
    let mut v4412: u64 = temari_payload_read_sized::<8>(ctx, (*s).v679);
    let mut v4413: u32 = v4412 as u32;
    let mut v4414: u32 = (v4413 as u64 >> 8 as u64)
        as u32;
    let mut v4415: u32 = v4414 & 255u32;
    let mut v4416: u32 = v4415 ^ 105u32;
    let mut v4417: u32 = v4416 << 1 as u64;
    let mut v4418: u32 = v4417 & 164u32;
    let mut v4419: u32 = v4416.wrapping_add(3570514u32);
    let mut v4420: u32 = v4419.wrapping_sub(v4418);
    let mut v4421: u32 = v4415 ^ 245u32;
    let mut v4422: u32 = v4421 << 1 as u64;
    let mut v4423: u32 = v4422 & 442u32;
    let mut v4424: u32 = v4421.wrapping_add(273346013u32);
    let mut v4425: u32 = v4424.wrapping_sub(v4423);
    let mut v4426: u32 = v4425 ^ 101441998u32;
    let mut v4427: u32 = v4426 << 1 as u64;
    let mut v4428: u32 = v4427 & 142738068u32;
    let mut v4429: u32 = v4426.wrapping_add(743530826u32);
    let mut v4430: u32 = v4429.wrapping_sub(v4428);
    let mut v4431: u32 = (*s).v4212 ^ 162836992u32;
    let mut v4432: u32 = v4431 & 2441689517u32;
    let mut v4433: u32 = v4431 << 1 as u64;
    let mut v4434: u32 = v4433 & 34620240u32;
    let mut v4435: u32 = v4432.wrapping_add(19850152u32);
    let mut v4436: u32 = v4435.wrapping_sub(v4434);
    let mut v4437: u32 = v4431 & 2441689426u32;
    let mut v4438: u32 = v4420 ^ 152492819u32;
    let mut v4439: u32 = v4438 << 1 as u64;
    let mut v4440: u32 = v4439 & 89444u32;
    let mut v4441: u32 = v4430 ^ 974155232u32;
    let mut v4442: u64 = v4441 as u64;
    let mut v4443: u32 = v4438.wrapping_add(1918021298u32);
    let mut v4444: u32 = v4443.wrapping_sub(v4440);
    let mut v4445: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    let mut v4446: u64 = v4445
        .wrapping_add(18446744072407133202 as u64);
    let mut v4447: u64 = v4442 << 2 as u64;
    let mut v4448: u64 = v4447.wrapping_add(v4446);
    let mut v4449: u64 = temari_payload_read_sized::<4>(ctx, v4448);
    let mut v4450: u32 = v4449 as u32;
    let mut v4451: u32 = v4437 ^ v4436;
    let mut v4452: u32 = v4451 ^ 11457448u32;
    let mut v4453: u32 = v4452 << 1 as u64;
    let mut v4454: u32 = v4453 & 1014014070u32;
    let mut v4455: u32 = v4452.wrapping_add(507007035u32);
    let mut v4456: u32 = v4455.wrapping_sub(v4454);
    let mut v4457: u32 = v4332 ^ 1029482267u32;
    let mut v4458: u64 = v4457 as u64;
    let mut v4459: u64 = v4458 << 2 as u64;
    let mut v4460: u64 = v4446.wrapping_add(v4459);
    let mut v4461: u64 = temari_payload_read_sized::<4>(ctx, v4460);
    let mut v4462: u32 = v4461 as u32;
    let mut v4463: u32 = v4444 ^ v4450;
    let mut v4464: u32 = v4463 ^ 2458242819u32;
    let mut v4465: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4464 as u64
    } else {
        (v4464 as u64)
            << (24 as u64 & 31 as u64)
            | v4464 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4466: u32 = v4456 ^ v4462;
    let mut v4467: u32 = v4466 ^ 4132413923u32;
    let mut v4468: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4467 as u64
    } else {
        (v4467 as u64)
            << (16 as u64 & 31 as u64)
            | v4467 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4469: u32 = v4411 ^ v4468;
    let mut v4470: u32 = v4469 ^ v4465;
    let mut v4471: u64 = v4470 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v41, v4471);
    let mut v4473: u32 = (v4470 as u64 >> 8 as u64)
        as u32;
    let mut v4474: u32 = v4473 & 255u32;
    let mut v4475: u64 = v4474 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v677, v4475);
    let mut v4477: u32 = v4470 & 255u32;
    let mut v4478: u64 = v4477 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v875, v4478);
    let mut v4480: u32 = (v4470 as u64 >> 24 as u64)
        as u32;
    let mut v4481: u64 = v4480 as u64;
    let mut v4482: u32 = v4480 ^ 213u32;
    let mut v4483: u32 = v4482 << 1 as u64;
    let mut v4484: u32 = v4483.wrapping_add(132u32);
    let mut v4485: u32 = v4484 & 942u32;
    let mut v4486: u32 = v4485 ^ 49151u32;
    let mut v4487: u32 = v4482.wrapping_add(22554u32);
    let mut v4488: u32 = v4487.wrapping_add(v4486);
    let mut v4489: u32 = v4488 ^ v4480;
    let mut v4490: u64 = v4489 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v795, v4490);
    temari_payload_write_sized::<8>(ctx, (*s).v881, v4481);
    let mut v4493: u32 = (*s).v4206 & 255u32;
    let mut v4494: u32 = v4493 ^ 3656904619u32;
    let mut v4495: u32 = (*s).v4206 << 1 as u64;
    let mut v4496: u32 = v4495 & 446u32;
    let mut v4497: u32 = v4496 ^ 168u32;
    let mut v4498: u32 = v4497.wrapping_add(v4494);
    let mut v4499: u32 = v4498 << 1 as u64;
    let mut v4500: u32 = v4499.wrapping_add(30296u32);
    let mut v4501: u32 = v4500 & 22794u32;
    let mut v4502: u32 = v4501 ^ 3468656639u32;
    let mut v4503: u32 = v4498.wrapping_add(1537042354u32);
    let mut v4504: u32 = v4503.wrapping_add(v4502);
    let mut v4505: u32 = v4493 ^ 140u32;
    let mut v4506: u32 = v4505 << 1 as u64;
    let mut v4507: u32 = v4506 & 78u32;
    let mut v4508: u32 = v4505.wrapping_add(268063015u32);
    let mut v4509: u32 = v4508.wrapping_sub(v4507);
    let mut v4510: u32 = v4509 ^ 363467175u32;
    let mut v4511: u32 = v4510 << 1 as u64;
    let mut v4512: u32 = v4511 & 2101858u32;
    let mut v4513: u32 = v4510.wrapping_add(27068721u32);
    let mut v4514: u32 = v4513.wrapping_sub(v4512);
    let mut v4515: u32 = v4514 ^ 466438431u32;
    let mut v4516: u64 = v4515 as u64;
    let mut v4517: u64 = temari_payload_read_sized::<8>(ctx, (*s).v306);
    let mut v4518: u64 = v4517
        .wrapping_add(18446744072390823650 as u64);
    let mut v4519: u64 = v4516 << 2 as u64;
    let mut v4520: u64 = v4518.wrapping_add(v4519);
    let mut v4521: u64 = temari_payload_read_sized::<4>(ctx, v4520);
    let mut v4522: u32 = v4521 as u32;
    let mut v4523: u32 = ((*s).v4212 as u64 >> 24 as u64)
        as u32;
    let mut v4524: u32 = v4523 ^ 228u32;
    let mut v4525: u32 = v4524 << 1 as u64;
    let mut v4526: u32 = v4525.wrapping_add(1558u32);
    let mut v4527: u32 = v4526 & 1438u32;
    let mut v4528: u32 = v4527 ^ 3472769023u32;
    let mut v4529: u32 = v4524.wrapping_add(1446567387u32);
    let mut v4530: u32 = v4529.wrapping_add(v4528);
    let mut v4531: u64 = (*s).v4207 >> 8 as u64;
    let mut v4532: u32 = v4531 as u32;
    let mut v4533: u32 = v4532 & 255u32;
    let mut v4534: u32 = v4533 ^ 2751460807u32;
    let mut v4535: u32 = v4532 << 1 as u64;
    let mut v4536: u32 = v4535 & 502u32;
    let mut v4537: u32 = v4536 ^ 112u32;
    let mut v4538: u32 = v4537.wrapping_add(v4534);
    let mut v4539: u32 = v4533 ^ 143u32;
    let mut v4540: u32 = v4535 & 192u32;
    let mut v4541: u32 = v4523 << 2 as u64;
    let mut v4542: u32 = v4541 ^ 712u32;
    let mut v4543: u64 = v4542 as u64;
    let mut v4544: u64 = v4518.wrapping_add(v4543);
    let mut v4545: u64 = temari_payload_read_sized::<4>(ctx, v4544);
    let mut v4546: u32 = v4545 as u32;
    let mut v4547: u32 = v4539.wrapping_sub(v4540);
    let mut v4548: u32 = v4547.wrapping_add(180576u32);
    let mut v4549: u32 = v4548 ^ 54640u32;
    let mut v4550: u32 = v4549 << 1 as u64;
    let mut v4551: u32 = v4550 & 295560u32;
    let mut v4552: u32 = v4549.wrapping_add(1601945924u32);
    let mut v4553: u32 = v4552.wrapping_sub(v4551);
    let mut v4554: u32 = v4538 << 1 as u64;
    let mut v4555: u32 = v4554.wrapping_add(2592u32);
    let mut v4556: u32 = v4555 & 3562u32;
    let mut v4557: u32 = v4553 ^ 1601820081u32;
    let mut v4558: u64 = v4557 as u64;
    let mut v4559: u32 = v4538.wrapping_add(1769016325u32);
    let mut v4560: u32 = v4559.wrapping_sub(v4556);
    let mut v4561: u64 = v4558 << 2 as u64;
    let mut v4562: u64 = v4518.wrapping_add(v4561);
    let mut v4563: u64 = temari_payload_read_sized::<4>(ctx, v4562);
    let mut v4564: u32 = v4563 as u32;
    let mut v4565: u64 = temari_payload_read_sized::<8>(ctx, (*s).v679);
    let mut v4566: u32 = v4565 as u32;
    let mut v4567: u32 = v4566 & 255u32;
    let mut v4568: u32 = v4567 ^ 2021129700u32;
    let mut v4569: u32 = v4566 << 1 as u64;
    let mut v4570: u32 = v4569 & 214u32;
    let mut v4571: u32 = v4570 ^ 22u32;
    let mut v4572: u32 = v4571.wrapping_add(v4568);
    let mut v4573: u32 = v4572 << 1 as u64;
    let mut v4574: u32 = v4573.wrapping_add(832u32);
    let mut v4575: u32 = v4574 & 1250u32;
    let mut v4576: u32 = v4575 ^ 4143448063u32;
    let mut v4577: u32 = v4572.wrapping_add(3419009042u32);
    let mut v4578: u32 = v4577.wrapping_add(v4576);
    let mut v4579: u32 = v4567 ^ 177u32;
    let mut v4580: u32 = v4579 << 1 as u64;
    let mut v4581: u32 = v4580 & 446u32;
    let mut v4582: u32 = v4579.wrapping_add(40779743u32);
    let mut v4583: u32 = v4582.wrapping_sub(v4581);
    let mut v4584: u32 = v4583 ^ 545669022u32;
    let mut v4585: u32 = v4584 << 1 as u64;
    let mut v4586: u32 = v4585 & 1096182500u32;
    let mut v4587: u32 = v4584.wrapping_add(683357554u32);
    let mut v4588: u32 = v4587.wrapping_sub(v4586);
    let mut v4589: u32 = v4588 ^ 173225307u32;
    let mut v4590: u64 = v4589 as u64;
    let mut v4591: u64 = v4590 << 2 as u64;
    let mut v4592: u64 = v4591.wrapping_add(v4518);
    let mut v4593: u64 = temari_payload_read_sized::<4>(ctx, v4592);
    let mut v4594: u32 = v4593 as u32;
    let mut v4595: u32 = (v4566 as u64 >> 24 as u64)
        as u32;
    let mut v4596: u32 = v4595 << 2 as u64;
    let mut v4597: u32 = v4596 ^ 268u32;
    let mut v4598: u64 = v4597 as u64;
    let mut v4599: u64 = v4446.wrapping_add(v4598);
    let mut v4600: u64 = temari_payload_read_sized::<4>(ctx, v4599);
    let mut v4601: u32 = v4600 as u32;
    let mut v4602: u32 = v4349.wrapping_sub(v4351);
    let mut v4603: u32 = v4602.wrapping_add(523527772u32);
    let mut v4604: u32 = v4603 ^ 253061476u32;
    let mut v4605: u32 = v4604 << 1 as u64;
    let mut v4606: u32 = v4605 & 541201600u32;
    let mut v4607: u32 = v4604.wrapping_add(305347168u32);
    let mut v4608: u32 = v4607.wrapping_sub(v4606);
    let mut v4609: u32 = v4578 ^ v4594;
    let mut v4610: u32 = v4609 ^ 903244248u32;
    let mut v4611: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4610 as u64
    } else {
        (v4610 as u64)
            << (16 as u64 & 31 as u64)
            | v4610 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4612: u32 = v4608 ^ 34747719u32;
    let mut v4613: u64 = v4612 as u64;
    let mut v4614: u64 = v4613 << 2 as u64;
    let mut v4615: u64 = v4446.wrapping_add(v4614);
    let mut v4616: u64 = temari_payload_read_sized::<4>(ctx, v4615);
    let mut v4617: u32 = v4616 as u32;
    let mut v4618: u64 = temari_payload_read_sized::<8>(ctx, (*s).v728);
    let mut v4619: u32 = v4618 as u32;
    let mut v4620: u32 = v4619 ^ 41u32;
    let mut v4621: u32 = v4620 << 1 as u64;
    let mut v4622: u32 = v4621 & 74u32;
    let mut v4623: u32 = v4620.wrapping_add(1193795109u32);
    let mut v4624: u32 = v4623.wrapping_sub(v4622);
    let mut v4625: u32 = v4624 ^ 803659367u32;
    let mut v4626: u32 = v4625 << 1 as u64;
    let mut v4627: u32 = v4626 & 2147615636u32;
    let mut v4628: u32 = v4625.wrapping_add(1446903242u32);
    let mut v4629: u32 = v4628.wrapping_sub(v4627);
    let mut v4630: u32 = v4530 ^ v4546;
    let mut v4631: u32 = v4630 ^ 735615334u32;
    let mut v4632: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4631 as u64
    } else {
        (v4631 as u64)
            << (8 as u64 & 31 as u64)
            | v4631 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4633: u32 = v4560 ^ v4564;
    let mut v4634: u32 = v4633 ^ 60783964u32;
    let mut v4635: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4634 as u64
    } else {
        (v4634 as u64)
            << (24 as u64 & 31 as u64)
            | v4634 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4636: u32 = v4635 ^ v4632;
    let mut v4637: u32 = v4636 ^ v4617;
    let mut v4638: u32 = v4637 ^ v4611;
    let mut v4639: u32 = v4638 ^ v4629;
    let mut v4640: u32 = (v4639 as u64 >> 24 as u64)
        as u32;
    let mut v4641: u64 = v4640 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v679, v4641);
    let mut v4643: u32 = v4640 ^ 121u32;
    let mut v4644: u32 = (v4639 as u64 >> 8 as u64)
        as u32;
    let mut v4645: u32 = v4644 & 255u32;
    let mut v4646: u64 = v4645 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v728, v4646);
    let mut v4648: u32 = v4639 & 255u32;
    let mut v4649: u64 = v4648 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v306, v4649);
    let mut v4651: u32 = (v4639 as u64 >> 23 as u64)
        as u32;
    let mut v4652: u32 = v4651 | 57339u32;
    let mut v4653: u32 = v4652.wrapping_add(51269u32);
    let mut v4654: u32 = v4653.wrapping_add(v4643);
    let mut v4655: u32 = v4595 ^ v4601;
    let mut v4656: u32 = v4655 ^ 3925328278u32;
    let mut v4657: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4656 as u64
    } else {
        (v4656 as u64)
            << (8 as u64 & 31 as u64)
            | v4656 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4658: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v4659: u32 = v4658 as u32;
    let mut v4660: u32 = v4504 ^ v4522;
    let mut v4661: u32 = v4660 ^ 180029228u32;
    let mut v4662: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4661 as u64
    } else {
        (v4661 as u64)
            << (16 as u64 & 31 as u64)
            | v4661 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4663: u32 = v4657 ^ v4662;
    let mut v4664: u32 = v4663 ^ v4659;
    let mut v4665: u64 = v4664 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v669, v4665);
    let mut v4667: u32 = (v4639 as u64 >> 16 as u64)
        as u32;
    let mut v4668: u32 = v4667 & 255u32;
    let mut v4669: u32 = v4668 ^ 70u32;
    let mut v4670: u32 = v4669 << 1 as u64;
    let mut v4671: u32 = v4670 & 156u32;
    let mut v4672: u32 = v4669.wrapping_add(2847429454u32);
    let mut v4673: u32 = v4672.wrapping_sub(v4671);
    let mut v4674: u32 = v4673 ^ 136861127u32;
    let mut v4675: u32 = v4674 << 1 as u64;
    let mut v4676: u32 = v4675 & 18886284u32;
    let mut v4677: u32 = v4674.wrapping_sub(v4676);
    let mut v4678: u32 = v4677.wrapping_add(2528958278u32);
    let mut v4679: u32 = v4678 ^ 925684038u32;
    let mut v4680: u32 = v4679 << 1 as u64;
    let mut v4681: u32 = v4680.wrapping_add(90244u32);
    let mut v4682: u32 = v4681 & 13758068u32;
    let mut v4683: u32 = v4679.wrapping_add(15312764u32);
    let mut v4684: u32 = v4683.wrapping_sub(v4682);
    let mut v4685: u64 = temari_payload_read_sized::<8>(ctx, (*s).v92);
    let mut v4686: u64 = v4685 << 32 as u64;
    let mut v4687: u64 = v4686
        .wrapping_add(18446704242182848512 as u64);
    let mut v4688: u64 = (v4687 as i64 >> 29 as u64)
        as u64;
    let mut v4689: u64 = v4688.wrapping_add((*s).v35);
    let mut v4690: u64 = temari_payload_read_sized::<8>(ctx, v4689);
    temari_payload_write_sized::<8>(ctx, (*s).v707, v4690);
    let mut v4692: u64 = v4690
        .wrapping_add(18446744072695420270 as u64);
    let mut v4693: u32 = (v4664 as u64 >> 23 as u64)
        as u32;
    let mut v4694: u32 = v4693 & 510u32;
    let mut v4695: u32 = v4694 ^ 28u32;
    let mut v4696: u64 = v4695 as u64;
    let mut v4697: u64 = v4692.wrapping_add(v4696);
    let mut v4698: u64 = temari_payload_read_sized::<2>(ctx, v4697);
    let mut v4699: u16 = v4698 as u16;
    let mut v4700: u16 = v4699 << 1 as u64;
    let mut v4701: u16 = v4700.wrapping_add(7528u16);
    let mut v4702: u16 = v4701 & 7142u16;
    let mut v4703: u16 = v4699.wrapping_sub(v4702);
    let mut v4704: u16 = v4703.wrapping_add(36007u16);
    let mut v4705: u16 = v4703 << 3 as u64;
    let mut v4706: u16 = v4705.wrapping_add(25912u16);
    let mut v4707: u16 = v4706 ^ 28568u16;
    let mut v4708: u16 = v4707 & 15992u16;
    let mut v4709: u16 = v4706 & 64u16;
    let mut v4710: u16 = v4708 ^ v4709;
    let mut v4711: u16 = v4707.wrapping_add(15930u16);
    let mut v4712: u16 = v4710 << 1 as u64;
    let mut v4713: u16 = v4711.wrapping_sub(v4712);
    let mut v4714: u16 = v4703 << 2 as u64;
    let mut v4715: u16 = v4714.wrapping_add(12956u16);
    let mut v4716: u16 = v4715 ^ 14284u16;
    let mut v4717: u16 = v4716 << 1 as u64;
    let mut v4718: u16 = v4717 & 33984u16;
    let mut v4719: u16 = v4716.wrapping_add(16995u16);
    let mut v4720: u16 = v4719.wrapping_sub(v4718);
    let mut v4721: u32 = v4668 ^ 136u32;
    let mut v4722: u32 = v4721 << 1 as u64;
    let mut v4723: u32 = v4722 & 176u32;
    let mut v4724: u32 = v4721.wrapping_add(57464408u32);
    let mut v4725: u32 = v4724.wrapping_sub(v4723);
    let mut v4726: u32 = v4725 ^ 19681373u32;
    let mut v4727: u32 = v4726 << 1 as u64;
    let mut v4728: u32 = v4727 & 8456118u32;
    let mut v4729: u32 = v4726.wrapping_add(1364503515u32);
    let mut v4730: u32 = v4729.wrapping_sub(v4728);
    let mut v4731: u16 = v4704 ^ v4720;
    let mut v4732: u16 = v4731 ^ v4713;
    let mut v4733: u16 = v4732 ^ 36490u16;
    let mut v4734: u32 = v4733 as u32;
    let mut v4735: u32 = v4734 << 1 as u64;
    let mut v4736: u32 = v4735 & 11868u32;
    let mut v4737: u32 = v4734.wrapping_sub(v4736);
    let mut v4738: u32 = v4737 << 16 as u64;
    let mut v4739: u32 = v4738.wrapping_add(388890624u32);
    let mut v4740: u32 = v4739 ^ 388890624u32;
    let mut v4741: u32 = v4740 << 1 as u64;
    let mut v4742: u32 = v4741 & 645791744u32;
    let mut v4743: u32 = v4740.wrapping_add(322928203u32);
    let mut v4744: u32 = v4743.wrapping_sub(v4742);
    let mut v4745: u64 = temari_payload_read_sized::<8>(ctx, (*s).v677);
    let mut v4746: u32 = v4745 as u32;
    let mut v4747: u32 = v4746 ^ 44u32;
    let mut v4748: u32 = v4747 << 1 as u64;
    let mut v4749: u32 = v4748 & 26u32;
    let mut v4750: u32 = v4747.wrapping_add(273438221u32);
    let mut v4751: u32 = v4750.wrapping_sub(v4749);
    let mut v4752: u32 = v4751 ^ 136698920u32;
    let mut v4753: u32 = v4752 << 1 as u64;
    let mut v4754: u32 = v4753 & 272697002u32;
    let mut v4755: u32 = v4752.wrapping_sub(v4754);
    let mut v4756: u32 = v4755.wrapping_add(715310933u32);
    let mut v4757: u32 = v4730 ^ 1393831397u32;
    let mut v4758: u64 = v4757 as u64;
    let mut v4759: u64 = v4686
        .wrapping_add(18446700870633521152 as u64);
    let mut v4760: u64 = (v4759 as i64 >> 29 as u64)
        as u64;
    let mut v4761: u64 = v4760.wrapping_add((*s).v35);
    let mut v4762: u64 = temari_payload_read_sized::<8>(ctx, v4761);
    let mut v4763: u64 = v4762
        .wrapping_add(18446744072744599489 as u64);
    let mut v4764: u64 = v4758 << 1 as u64;
    let mut v4765: u64 = v4764.wrapping_add(v4763);
    let mut v4766: u64 = temari_payload_read_sized::<2>(ctx, v4765);
    let mut v4767: u32 = v4766 as u32;
    let mut v4768: u32 = v4767 & 65535u32;
    let mut v4769: u32 = v4768 ^ 28690u32;
    let mut v4770: u32 = v4769 << 1 as u64;
    let mut v4771: u32 = v4770 & 18178u32;
    let mut v4772: u32 = v4769.wrapping_add(14689153u32);
    let mut v4773: u32 = v4772.wrapping_sub(v4771);
    let mut v4774: u32 = v4773 ^ v4684;
    let mut v4775: u32 = v4774 ^ v4678;
    let mut v4776: u32 = v4746 ^ 152u32;
    let mut v4777: u32 = v4776 << 1 as u64;
    let mut v4778: u32 = v4777 & 84u32;
    let mut v4779: u32 = v4776.wrapping_add(1210599978u32);
    let mut v4780: u32 = v4779.wrapping_sub(v4778);
    let mut v4781: u32 = v4780 ^ 218386875u32;
    let mut v4782: u32 = v4781 << 1 as u64;
    let mut v4783: u32 = v4782 & 2315268574u32;
    let mut v4784: u32 = v4781.wrapping_add(1469208815u32);
    let mut v4785: u32 = v4784.wrapping_sub(v4783);
    let mut v4786: u64 = temari_payload_read_sized::<1>(ctx, (*s).v799);
    let mut v4787: u32 = v4786 as u32;
    let mut v4788: u32 = v4787 & 255u32;
    let mut v4789: u32 = v4788 ^ 237u32;
    let mut v4790: u32 = v4789 << 1 as u64;
    let mut v4791: u32 = v4790 & 396u32;
    let mut v4792: u32 = v4789.wrapping_add(850964422u32);
    let mut v4793: u32 = v4792.wrapping_sub(v4791);
    let mut v4794: u32 = v4793 ^ 2533125700u32;
    let mut v4795: u32 = v4794 << 1 as u64;
    let mut v4796: u32 = v4795 & 8389330u32;
    let mut v4797: u32 = v4794.wrapping_sub(v4796);
    let mut v4798: u32 = v4797.wrapping_add(410124649u32);
    let mut v4799: u32 = v4798 ^ 3157704793u32;
    let mut v4800: u32 = v4799 << 1 as u64;
    let mut v4801: u32 = v4800.wrapping_add(90244u32);
    let mut v4802: u32 = v4801 & 1620182768u32;
    let mut v4803: u32 = v4799.wrapping_add(1883878330u32);
    let mut v4804: u32 = v4803.wrapping_sub(v4802);
    let mut v4805: u32 = v4775 << 8 as u64;
    let mut v4806: u32 = v4805 ^ 604372224u32;
    let mut v4807: u32 = v4806 << 1 as u64;
    let mut v4808: u32 = v4807 & 57203200u32;
    let mut v4809: u32 = v4806.wrapping_add(28601838u32);
    let mut v4810: u32 = v4809.wrapping_sub(v4808);
    let mut v4811: u32 = v4756 ^ 852194056u32;
    let mut v4812: u32 = v4811.wrapping_add(1u32);
    let mut v4813: u32 = v4812 ^ 2128574463u32;
    let mut v4814: u32 = v4756 ^ 852184407u32;
    let mut v4815: u32 = v4812 << 1 as u64;
    let mut v4816: u32 = v4815 & 4257148926u32;
    let mut v4817: u32 = v4814.wrapping_add(2166392833u32);
    let mut v4818: u32 = v4817.wrapping_add(v4813);
    let mut v4819: u32 = v4818.wrapping_add(v4816);
    let mut v4820: u32 = v4819 << 1 as u64;
    let mut v4821: u32 = v4820 & 1797899958u32;
    let mut v4822: u32 = v4788 ^ 247u32;
    let mut v4823: u32 = v4822 << 1 as u64;
    let mut v4824: u32 = v4823 & 290u32;
    let mut v4825: u32 = v4822.wrapping_add(89648017u32);
    let mut v4826: u32 = v4825.wrapping_sub(v4824);
    let mut v4827: u32 = v4826 ^ 63271649u32;
    let mut v4828: u32 = v4827 << 1 as u64;
    let mut v4829: u32 = v4828 & 18948092u32;
    let mut v4830: u32 = v4827.wrapping_add(12111870u32);
    let mut v4831: u32 = v4830.wrapping_sub(v4829);
    let mut v4832: u64 = temari_payload_read_sized::<8>(ctx, (*s).v793);
    let mut v4833: u32 = v4832 as u32;
    let mut v4834: u32 = v4833 << 1 as u64;
    let mut v4835: u32 = v4834 & 28030u32;
    let mut v4836: u32 = v4360.wrapping_add(2416052545u32);
    let mut v4837: u32 = v4836.wrapping_add(v4359);
    let mut v4838: u32 = v4837.wrapping_add(v4835);
    let mut v4839: u32 = v4838 << 1 as u64;
    let mut v4840: u32 = v4839 & 17712u32;
    let mut v4841: u32 = v4785 ^ 314458883u32;
    let mut v4842: u64 = v4841 as u64;
    let mut v4843: u64 = v4686
        .wrapping_add(18446702464066387968 as u64);
    let mut v4844: u64 = (v4843 as i64 >> 29 as u64)
        as u64;
    let mut v4845: u64 = v4844.wrapping_add((*s).v35);
    let mut v4846: u64 = temari_payload_read_sized::<8>(ctx, v4845);
    let mut v4847: u64 = v4846
        .wrapping_add(18446744073607706766 as u64);
    let mut v4848: u64 = v4842 << 1 as u64;
    let mut v4849: u64 = v4848.wrapping_add(v4847);
    let mut v4850: u64 = temari_payload_read_sized::<2>(ctx, v4849);
    let mut v4851: u32 = v4850 as u32;
    let mut v4852: u32 = v4851.wrapping_add(50532u32);
    let mut v4853: u32 = v4852 & 65535u32;
    let mut v4854: u32 = v4853 << 1 as u64;
    let mut v4855: u32 = v4854 & 9928u32;
    let mut v4856: u32 = v4853.wrapping_add(782046052u32);
    let mut v4857: u32 = v4856.wrapping_sub(v4855);
    let mut v4858: u32 = v4819.wrapping_add(898949979u32);
    let mut v4859: u32 = v4858.wrapping_sub(v4821);
    let mut v4860: u32 = v4859 ^ v4857;
    let mut v4861: u32 = v4860 ^ v4744;
    let mut v4862: u32 = v4831 ^ 103437914u32;
    let mut v4863: u64 = v4862 as u64;
    let mut v4864: u64 = v4863 << 1 as u64;
    let mut v4865: u64 = v4864.wrapping_add(v4763);
    let mut v4866: u64 = temari_payload_read_sized::<2>(ctx, v4865);
    let mut v4867: u64 = v4866 & (65535 as u64);
    let mut v4868: u64 = v4867 ^ (28690 as u64);
    let mut v4869: u64 = v4868 << 1 as u64;
    let mut v4870: u64 = v4869 & (39334 as u64);
    let mut v4871: u64 = v4868.wrapping_sub(v4870);
    let mut v4872: u32 = v4871 as u32;
    let mut v4873: u32 = v4872.wrapping_add(2030193875u32);
    let mut v4874: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v4875: u32 = v4874 as u32;
    let mut v4876: u32 = (v4875 as u64 >> 16 as u64)
        as u32;
    let mut v4877: u32 = v4876 & 255u32;
    let mut v4878: u32 = v4877 ^ 240u32;
    let mut v4879: u32 = v4878 << 1 as u64;
    let mut v4880: u32 = v4879 & 192u32;
    let mut v4881: u32 = v4878.wrapping_add(8585056u32);
    let mut v4882: u32 = v4881.wrapping_sub(v4880);
    let mut v4883: u32 = v4882 ^ 130633u32;
    let mut v4884: u32 = v4883 << 1 as u64;
    let mut v4885: u32 = v4884 & 17017876u32;
    let mut v4886: u32 = v4883.wrapping_sub(v4885);
    let mut v4887: u32 = v4886.wrapping_add(502126090u32);
    let mut v4888: u32 = v4877 ^ 166u32;
    let mut v4889: u32 = v4888 << 1 as u64;
    let mut v4890: u32 = v4889 & 356u32;
    let mut v4891: u32 = v4888.wrapping_add(47409842u32);
    let mut v4892: u32 = v4891.wrapping_sub(v4890);
    let mut v4893: u32 = v4892 ^ 13978296u32;
    let mut v4894: u32 = v4893 << 1 as u64;
    let mut v4895: u32 = v4894 & 67125502u32;
    let mut v4896: u32 = v4893.wrapping_add(246951039u32);
    let mut v4897: u32 = v4896.wrapping_sub(v4895);
    let mut v4898: u32 = v4887 ^ 493807877u32;
    let mut v4899: u32 = v4898.wrapping_add(1u32);
    let mut v4900: u32 = v4899 ^ 1541887998u32;
    let mut v4901: u32 = v4887 ^ 493803354u32;
    let mut v4902: u32 = v4899 << 1 as u64;
    let mut v4903: u32 = v4902 & 936292348u32;
    let mut v4904: u32 = v4901.wrapping_add(2753079298u32);
    let mut v4905: u32 = v4904.wrapping_add(v4900);
    let mut v4906: u32 = v4905.wrapping_add(v4903);
    let mut v4907: u32 = v4906 << 1 as u64;
    let mut v4908: u32 = v4907 & 7263934u32;
    let mut v4909: u32 = v4873 ^ v4804;
    let mut v4910: u32 = v4909 ^ v4798;
    let mut v4911: u32 = v4910 ^ 3044890975u32;
    let mut v4912: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4911 as u64
    } else {
        (v4911 as u64)
            << (24 as u64 & 31 as u64)
            | v4911 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4913: u32 = v4861 ^ v4912;
    let mut v4914: u32 = v4913 ^ v4810;
    let mut v4915: u64 = v4914 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v793, v4915);
    let mut v4917: u64 = temari_payload_read_sized::<8>(ctx, (*s).v870);
    let mut v4918: u32 = v4897 ^ 213781684u32;
    let mut v4919: u64 = v4918 as u64;
    let mut v4920: u64 = v4917 << 1 as u64;
    let mut v4921: u64 = v4920 & (8589934590 as u64);
    let mut v4922: u64 = v4921 ^ (294 as u64);
    let mut v4923: u64 = v4922.wrapping_add(v4847);
    let mut v4924: u64 = temari_payload_read_sized::<2>(ctx, v4923);
    let mut v4925: u32 = v4924 as u32;
    let mut v4926: u64 = v4919 << 1 as u64;
    let mut v4927: u64 = v4926.wrapping_add(v4847);
    let mut v4928: u64 = temari_payload_read_sized::<2>(ctx, v4927);
    let mut v4929: u32 = v4928 as u32;
    let mut v4930: u32 = v4929.wrapping_add(50532u32);
    let mut v4931: u32 = v4930 & 65535u32;
    let mut v4932: u32 = v4931 << 1 as u64;
    let mut v4933: u32 = v4932 & 108446u32;
    let mut v4934: u32 = v4931.wrapping_add(9688015u32);
    let mut v4935: u32 = v4934.wrapping_sub(v4933);
    let mut v4936: u32 = v4906.wrapping_add(12020575u32);
    let mut v4937: u32 = v4936.wrapping_sub(v4908);
    let mut v4938: u32 = v4937 ^ v4935;
    let mut v4939: u32 = v4925 << 1 as u64;
    let mut v4940: u32 = v4939.wrapping_add(2760u32);
    let mut v4941: u32 = v4940 & 10806u32;
    let mut v4942: u32 = v4925.wrapping_add(55935u32);
    let mut v4943: u32 = v4942.wrapping_sub(v4941);
    let mut v4944: u32 = v4838.wrapping_add(41624u32);
    let mut v4945: u32 = v4944.wrapping_sub(v4840);
    let mut v4946: u32 = v4943 ^ v4945;
    let mut v4947: u64 = temari_payload_read_sized::<8>(ctx, (*s).v875);
    let mut v4948: u32 = v4947 as u32;
    let mut v4949: u32 = v4948 ^ 104u32;
    let mut v4950: u32 = v4949 << 1 as u64;
    let mut v4951: u32 = v4950 & 254u32;
    let mut v4952: u32 = v4949.wrapping_add(678566783u32);
    let mut v4953: u32 = v4952.wrapping_sub(v4951);
    let mut v4954: u32 = v4953 ^ 171052104u32;
    let mut v4955: u32 = v4954 << 1 as u64;
    let mut v4956: u32 = v4955 & 8391784u32;
    let mut v4957: u32 = v4954.wrapping_sub(v4956);
    let mut v4958: u32 = v4957.wrapping_add(166741556u32);
    let mut v4959: u32 = v4946 << 16 as u64;
    let mut v4960: u32 = v4959 ^ 3078815744u32;
    let mut v4961: u32 = v4960 << 1 as u64;
    let mut v4962: u32 = v4961 & 729153536u32;
    let mut v4963: u32 = v4960.wrapping_add(364608975u32);
    let mut v4964: u32 = v4963.wrapping_sub(v4962);
    let mut v4965: u32 = v4948 ^ 251u32;
    let mut v4966: u32 = v4965 << 1 as u64;
    let mut v4967: u32 = v4966 & 4294967250u32;
    let mut v4968: u32 = v4965.wrapping_add(1828112873u32);
    let mut v4969: u32 = v4968.wrapping_sub(v4967);
    let mut v4970: u32 = v4969 ^ 686796267u32;
    let mut v4971: u32 = v4970 << 1 as u64;
    let mut v4972: u32 = v4971 & 136500652u32;
    let mut v4973: u32 = v4970.wrapping_add(800586454u32);
    let mut v4974: u32 = v4973.wrapping_sub(v4972);
    let mut v4975: u32 = v4938 << 8 as u64;
    let mut v4976: u32 = v4975 ^ 616075264u32;
    let mut v4977: u32 = v4976 << 1 as u64;
    let mut v4978: u32 = v4977 & 1085895168u32;
    let mut v4979: u32 = v4976.wrapping_add(542947749u32);
    let mut v4980: u32 = v4979.wrapping_sub(v4978);
    let mut v4981: u32 = v4958 ^ 732975412u32;
    let mut v4982: u32 = v4981 << 1 as u64;
    let mut v4983: u32 = v4982.wrapping_add(90244u32);
    let mut v4984: u32 = v4983 & 4128064422u32;
    let mut v4985: u64 = temari_payload_read_sized::<4>(ctx, (*s).v679);
    let mut v4986: u32 = v4985 as u32;
    let mut v4987: u32 = v4654 ^ v4986;
    let mut v4988: u32 = v4981.wrapping_add(2064077333u32);
    let mut v4989: u32 = v4988.wrapping_sub(v4984);
    let mut v4990: u64 = temari_payload_read_sized::<8>(ctx, (*s).v728);
    let mut v4991: u64 = v4686
        .wrapping_add(18446703915765334016 as u64);
    let mut v4992: u64 = (v4991 as i64 >> 29 as u64)
        as u64;
    let mut v4993: u64 = v4992.wrapping_add((*s).v35);
    let mut v4994: u64 = temari_payload_read_sized::<8>(ctx, v4993);
    let mut v4995: u64 = v4994
        .wrapping_add(18446744073236368570 as u64);
    let mut v4996: u64 = v4990 << 1 as u64;
    let mut v4997: u64 = v4996 & (8589934590 as u64);
    let mut v4998: u64 = v4997 ^ (226 as u64);
    let mut v4999: u64 = v4998.wrapping_add(v4995);
    let mut v5000: u64 = temari_payload_read_sized::<2>(ctx, v4999);
    let mut v5001: u32 = v5000 as u32;
    let mut v5002: u32 = v5001 & 65535u32;
    let mut v5003: u32 = v5002 ^ 25741u32;
    let mut v5004: u32 = v5003 << 1 as u64;
    let mut v5005: u32 = v5004 & 123632u32;
    let mut v5006: u32 = v5003.wrapping_add(1223553400u32);
    let mut v5007: u32 = v5006.wrapping_sub(v5005);
    let mut v5008: u32 = v4974 ^ 1806605836u32;
    let mut v5009: u64 = v5008 as u64;
    let mut v5010: u64 = v5009 << 1 as u64;
    let mut v5011: u64 = v5010.wrapping_add(v4763);
    let mut v5012: u64 = temari_payload_read_sized::<2>(ctx, v5011);
    let mut v5013: u32 = v5012 as u32;
    let mut v5014: u32 = v5013 & 65535u32;
    let mut v5015: u32 = v5014 ^ 28690u32;
    let mut v5016: u32 = v5015 << 1 as u64;
    let mut v5017: u32 = v5016 & 58914u32;
    let mut v5018: u32 = v5015.wrapping_add(1220768529u32);
    let mut v5019: u32 = v5018.wrapping_sub(v5017);
    let mut v5020: u32 = v4964 ^ 364608975u32;
    let mut v5021: u32 = v5007 ^ 1223553400u32;
    let mut v5022: u32 = v5021 | v5020;
    let mut v5023: u32 = v5022 << 1 as u64;
    let mut v5024: u32 = v5023 & 1867687224u32;
    let mut v5025: u32 = v5019 ^ v4989;
    let mut v5026: u32 = v5025 ^ v4958;
    let mut v5027: u32 = v5026 ^ 410342747u32;
    let mut v5028: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5027 as u64
    } else {
        (v5027 as u64)
            << (24 as u64 & 31 as u64)
            | v5027 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5029: u32 = v5022.wrapping_add(933843612u32);
    let mut v5030: u32 = v5029.wrapping_sub(v5024);
    let mut v5031: u32 = v5028 ^ v5030;
    let mut v5032: u32 = v5031 ^ v4980;
    let mut v5033: u64 = v5032 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v728, v5033);
    let mut v5035: u64 = temari_payload_read_sized::<8>(ctx, (*s).v881);
    let mut v5036: u64 = v5035 << 1 as u64;
    let mut v5037: u64 = v5036 & (8589934590 as u64);
    let mut v5038: u64 = v5037 ^ (338 as u64);
    let mut v5039: u64 = v5038.wrapping_add(v4763);
    let mut v5040: u64 = temari_payload_read_sized::<2>(ctx, v5039);
    let mut v5041: u32 = v5040 as u32;
    let mut v5042: u32 = v5041 & 65535u32;
    let mut v5043: u32 = v5042 ^ 28690u32;
    let mut v5044: u32 = v5043 << 1 as u64;
    let mut v5045: u32 = v5044 & 60028u32;
    let mut v5046: u32 = v5043.wrapping_add(30014u32);
    let mut v5047: u32 = v5046.wrapping_sub(v5045);
    let mut v5048: u64 = temari_payload_read_sized::<8>(ctx, (*s).v795);
    let mut v5049: u32 = v5048 as u32;
    let mut v5050: u32 = v5047 ^ v5049;
    let mut v5051: u32 = v5050 << 16 as u64;
    let mut v5052: u32 = v5051 ^ 3527147520u32;
    let mut v5053: u32 = v5052 << 1 as u64;
    let mut v5054: u32 = v5053 & 2377252864u32;
    let mut v5055: u32 = v5052.wrapping_add(1188632332u32);
    let mut v5056: u32 = v5055.wrapping_sub(v5054);
    let mut v5057: u64 = temari_payload_read_sized::<4>(ctx, (*s).v799);
    let mut v5058: u64 = v5057 >> 15 as u64;
    let mut v5059: u64 = v5058 & (510 as u64);
    let mut v5060: u64 = v5059 ^ (104 as u64);
    let mut v5061: u64 = v5060.wrapping_add(v4995);
    let mut v5062: u64 = temari_payload_read_sized::<2>(ctx, v5061);
    let mut v5063: u32 = v5062 as u32;
    let mut v5064: u32 = v5063 & 65535u32;
    let mut v5065: u32 = v5064 ^ 49022u32;
    let mut v5066: u32 = v5065 << 1 as u64;
    let mut v5067: u32 = v5066 & 47772u32;
    let mut v5068: u32 = v5065.wrapping_sub(v5067);
    let mut v5069: u32 = v5068 << 8 as u64;
    let mut v5070: u32 = v5069.wrapping_add(1583173120u32);
    let mut v5071: u32 = v5070 ^ 1583173120u32;
    let mut v5072: u32 = v5071 << 1 as u64;
    let mut v5073: u32 = v5072 & 1769890816u32;
    let mut v5074: u32 = v5071.wrapping_add(1958687290u32);
    let mut v5075: u32 = v5074.wrapping_sub(v5073);
    let mut v5076: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v5077: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    let mut v5078: u64 = v5077
        .wrapping_add(18446744072695420270 as u64);
    let mut v5079: u64 = v5076 >> 7 as u64;
    let mut v5080: u64 = v5079 & (510 as u64);
    let mut v5081: u64 = v5080 ^ (430 as u64);
    let mut v5082: u64 = v5081.wrapping_add(v5078);
    let mut v5083: u64 = temari_payload_read_sized::<2>(ctx, v5082);
    let mut v5084: u64 = v5083
        .wrapping_add(32436 as u64);
    let mut v5085: u64 = v5084 & (65535 as u64);
    let mut v5086: u64 = v5085 << 1 as u64;
    let mut v5087: u64 = v5086 & (61460 as u64);
    let mut v5088: u64 = v5085.wrapping_sub(v5087);
    let mut v5089: u32 = v5088 as u32;
    let mut v5090: u32 = v5089.wrapping_add(1195145226u32);
    let mut v5091: u64 = temari_payload_read_sized::<8>(ctx, (*s).v306);
    let mut v5092: u64 = v5091 << 1 as u64;
    let mut v5093: u64 = v5092 & (8589934590 as u64);
    let mut v5094: u64 = v5093 ^ (492 as u64);
    let mut v5095: u64 = v5094.wrapping_add(v4995);
    let mut v5096: u64 = temari_payload_read_sized::<2>(ctx, v5095);
    let mut v5097: u32 = v5096 as u32;
    let mut v5098: u32 = v5097 & 65535u32;
    let mut v5099: u32 = (v5097 as u64 >> 8 as u64)
        as u32;
    let mut v5100: u32 = v5099 & 255u32;
    let mut v5101: u32 = v5100 ^ 191u32;
    let mut v5102: u32 = v5101 << 1 as u64;
    let mut v5103: u32 = v5102 & 112u32;
    let mut v5104: u32 = v5101.wrapping_add(1156782648u32);
    let mut v5105: u32 = v5104.wrapping_sub(v5103);
    let mut v5106: u32 = v5098 ^ 49022u32;
    let mut v5107: u32 = v5106 << 1 as u64;
    let mut v5108: u32 = v5107 & 100u32;
    let mut v5109: u32 = v5106.wrapping_sub(v5108);
    let mut v5110: u32 = v5109 << 24 as u64;
    let mut v5111: u32 = v5110.wrapping_add(838860800u32);
    let mut v5112: u32 = v5111 ^ 3456106495u32;
    let mut v5113: u32 = v5112.wrapping_add(2139463654u32);
    let mut v5114: u32 = v5083 as u32;
    let mut v5115: u32 = v5114 << 4 as u64;
    let mut v5116: u32 = v5115.wrapping_add(60224u32);
    let mut v5117: u32 = v5116 & 52432u32;
    let mut v5118: u32 = v5114 << 3 as u64;
    let mut v5119: u32 = v5118.wrapping_add(30112u32);
    let mut v5120: u32 = v5114 << 2 as u64;
    let mut v5121: u32 = v5119 & 31560u32;
    let mut v5122: u32 = v5118.wrapping_add(23562u32);
    let mut v5123: u32 = v5122.wrapping_sub(v5117);
    let mut v5124: u32 = v5120.wrapping_add(14455u32);
    let mut v5125: u32 = v5124.wrapping_sub(v5121);
    let mut v5126: u32 = v5125 ^ v5123;
    let mut v5127: u32 = v5126 & 65532u32;
    let mut v5128: u32 = v5127 ^ 23500u32;
    let mut v5129: u32 = v5128 << 1 as u64;
    let mut v5130: u32 = v5129 & 96816u32;
    let mut v5131: u32 = v5128.wrapping_add(2112797976u32);
    let mut v5132: u32 = v5131.wrapping_sub(v5130);
    let mut v5133: u64 = v4985 << 1 as u64;
    let mut v5134: u64 = v5133 & (8589934590 as u64);
    let mut v5135: u64 = v5134 ^ (10 as u64);
    let mut v5136: u64 = v5135.wrapping_add(v4763);
    let mut v5137: u64 = temari_payload_read_sized::<2>(ctx, v5136);
    let mut v5138: u32 = v5137 as u32;
    let mut v5139: u32 = v4987 ^ v5138;
    let mut v5140: u32 = v5139 & 65535u32;
    let mut v5141: u32 = v5140 ^ 48836u32;
    let mut v5142: u32 = v5141 << 1 as u64;
    let mut v5143: u32 = v5142 & 63224u32;
    let mut v5144: u32 = v5141.wrapping_sub(v5143);
    let mut v5145: u32 = v5144 << 16 as u64;
    let mut v5146: u32 = v5145.wrapping_add(2071724032u32);
    let mut v5147: u32 = v5146 ^ 2071724032u32;
    let mut v5148: u32 = v5147 << 1 as u64;
    let mut v5149: u32 = v5148 & 2364145664u32;
    let mut v5150: u32 = v5147.wrapping_add(1182121107u32);
    let mut v5151: u32 = v5150.wrapping_sub(v5149);
    let mut v5152: u32 = v5113 ^ 2139463653u32;
    let mut v5153: u32 = v5105 ^ 1156782648u32;
    let mut v5154: u32 = v5152 | v5153;
    let mut v5155: u32 = v5154 << 1 as u64;
    let mut v5156: u32 = v5155 & 3449564696u32;
    let mut v5157: u32 = v5154.wrapping_add(1724782348u32);
    let mut v5158: u32 = v5157.wrapping_sub(v5156);
    let mut v5159: u32 = v5057 as u32;
    let mut v5160: u32 = (v5159 as u64 >> 8 as u64)
        as u32;
    let mut v5161: u32 = v5160 & 255u32;
    let mut v5162: u64 = temari_payload_read_sized::<1>(ctx, (*s).v669);
    let mut v5163: u32 = v5162 as u32;
    let mut v5164: u32 = v5163 & 255u32;
    let mut v5165: u64 = temari_payload_read_sized::<4>(ctx, (*s).v41);
    let mut v5166: u32 = v5161 ^ 148u32;
    let mut v5167: u32 = v5166 << 1 as u64;
    let mut v5168: u32 = v5167 & 262u32;
    let mut v5169: u32 = v5166.wrapping_add(2906091907u32);
    let mut v5170: u32 = v5169.wrapping_sub(v5168);
    let mut v5171: u32 = v5170 ^ 697554381u32;
    let mut v5172: u32 = v5171 << 1 as u64;
    let mut v5173: u32 = v5172 & 16780536u32;
    let mut v5174: u32 = v5171.wrapping_add(144328316u32);
    let mut v5175: u32 = v5174.wrapping_sub(v5173);
    let mut v5176: u64 = v5165 >> 15 as u64;
    let mut v5177: u64 = v5176 & (510 as u64);
    let mut v5178: u64 = v5177 ^ (460 as u64);
    let mut v5179: u64 = v5178.wrapping_add(v4995);
    let mut v5180: u64 = temari_payload_read_sized::<2>(ctx, v5179);
    let mut v5181: u32 = v5180 as u32;
    let mut v5182: u32 = v5181 & 65535u32;
    let mut v5183: u32 = v5164 ^ 201u32;
    let mut v5184: u32 = v5183 << 1 as u64;
    let mut v5185: u32 = v5184 & 328u32;
    let mut v5186: u32 = v5183.wrapping_add(730297764u32);
    let mut v5187: u32 = v5186.wrapping_sub(v5185);
    let mut v5188: u32 = v5187 ^ 176270341u32;
    let mut v5189: u32 = v5188 << 1 as u64;
    let mut v5190: u32 = v5189 & 1074345226u32;
    let mut v5191: u32 = v5188.wrapping_sub(v5190);
    let mut v5192: u32 = v5191.wrapping_add(643144325u32);
    let mut v5193: u32 = v5192 ^ 122897365u32;
    let mut v5194: u32 = v5193 << 1 as u64;
    let mut v5195: u32 = v5194.wrapping_add(90244u32);
    let mut v5196: u32 = v5195 & 253156892u32;
    let mut v5197: u32 = v5193.wrapping_add(126623568u32);
    let mut v5198: u32 = v5197.wrapping_sub(v5196);
    let mut v5199: u32 = v5182 ^ 49022u32;
    let mut v5200: u32 = v5199 << 1 as u64;
    let mut v5201: u32 = v5200 & 108592u32;
    let mut v5202: u32 = v5199.wrapping_sub(v5201);
    let mut v5203: u32 = v5202 << 8 as u64;
    let mut v5204: u32 = v5203.wrapping_add(1356077056u32);
    let mut v5205: u32 = v5204 ^ 1356077056u32;
    let mut v5206: u32 = v5205 << 1 as u64;
    let mut v5207: u32 = v5206 & 2120304128u32;
    let mut v5208: u32 = v5205.wrapping_add(2133893916u32);
    let mut v5209: u32 = v5208.wrapping_sub(v5207);
    let mut v5210: u32 = v5175 << 1 as u64;
    let mut v5211: u32 = v5210 ^ 410895844u32;
    let mut v5212: u64 = v5211 as u64;
    let mut v5213: u64 = v5078.wrapping_add(v5212);
    let mut v5214: u64 = temari_payload_read_sized::<2>(ctx, v5213);
    let mut v5215: u16 = v5214 as u16;
    let mut v5216: u16 = v5215 << 1 as u64;
    let mut v5217: u16 = v5216.wrapping_add(64872u16);
    let mut v5218: u16 = v5217 & 46276u16;
    let mut v5219: u16 = v5215.wrapping_sub(v5218);
    let mut v5220: u16 = v5219.wrapping_add(55574u16);
    let mut v5221: u32 = v5164 ^ 45u32;
    let mut v5222: u32 = v5221 << 1 as u64;
    let mut v5223: u32 = v5222 & 170u32;
    let mut v5224: u32 = v5221.wrapping_add(23922517u32);
    let mut v5225: u32 = v5224.wrapping_sub(v5223);
    let mut v5226: u32 = v5225 ^ 7157573u32;
    let mut v5227: u32 = v5226 << 1 as u64;
    let mut v5228: u32 = v5227 & 23312u32;
    let mut v5229: u32 = v5226.wrapping_add(1714433416u32);
    let mut v5230: u32 = v5229.wrapping_sub(v5228);
    let mut v5231: u64 = temari_payload_read_sized::<4>(ctx, (*s).v793);
    let mut v5232: u32 = v5231 as u32;
    let mut v5233: u32 = v5232 ^ 302971497u32;
    let mut v5234: u32 = v5230 ^ 1731206641u32;
    let mut v5235: u64 = v5234 as u64;
    let mut v5236: u64 = v5235 << 1 as u64;
    let mut v5237: u64 = v5236.wrapping_add(v4763);
    let mut v5238: u64 = temari_payload_read_sized::<2>(ctx, v5237);
    let mut v5239: u32 = v5238 as u32;
    let mut v5240: u32 = v5239 & 65535u32;
    let mut v5241: u32 = v5240 ^ 28690u32;
    let mut v5242: u32 = v5241 << 1 as u64;
    let mut v5243: u32 = v5242 & 53074u32;
    let mut v5244: u32 = v5241.wrapping_add(176711593u32);
    let mut v5245: u32 = v5244.wrapping_sub(v5243);
    let mut v5246: u32 = v5245 ^ v5198;
    let mut v5247: u32 = v5246 ^ v5192;
    let mut v5248: u32 = v5247 ^ 173055455u32;
    let mut v5249: u16 = v5219 << 3 as u64;
    let mut v5250: u16 = v5249.wrapping_add(51376u16);
    let mut v5251: u16 = v5250 ^ 54032u16;
    let mut v5252: u16 = v5251 << 1 as u64;
    let mut v5253: u16 = v5252 & 6048u16;
    let mut v5254: u16 = v5251.wrapping_add(3031u16);
    let mut v5255: u16 = v5254.wrapping_sub(v5253);
    let mut v5256: u16 = v5219 << 2 as u64;
    let mut v5257: u16 = v5256.wrapping_add(25688u16);
    let mut v5258: u16 = v5257 ^ 27016u16;
    let mut v5259: u16 = v5258 << 1 as u64;
    let mut v5260: u16 = v5259 & 62152u16;
    let mut v5261: u16 = v5258.wrapping_add(31079u16);
    let mut v5262: u16 = v5261.wrapping_sub(v5260);
    let mut v5263: u16 = v5220 ^ v5262;
    let mut v5264: u16 = v5263 ^ v5255;
    let mut v5265: u16 = v5264 ^ 10450u16;
    let mut v5266: u32 = v5265 as u32;
    let mut v5267: u32 = v5266 << 1 as u64;
    let mut v5268: u32 = v5267 & 114000u32;
    let mut v5269: u32 = v5266.wrapping_add(265281192u32);
    let mut v5270: u32 = v5269.wrapping_sub(v5268);
    let mut v5271: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5248 as u64
    } else {
        (v5248 as u64)
            << (24 as u64 & 31 as u64)
            | v5248 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5272: u32 = v5151 ^ v5209;
    let mut v5273: u32 = v5272 ^ v5271;
    let mut v5274: u32 = v5273 ^ v5270;
    let mut v5275: u32 = v5274 ^ v5232;
    let mut v5276: u32 = v5275 ^ 14530725u32;
    let mut v5277: u64 = temari_payload_read_sized::<4>(ctx, (*s).v728);
    let mut v5278: u32 = v5277 as u32;
    let mut v5279: u32 = v5276 ^ v5278;
    let mut v5280: u64 = v5279 as u64;
    let mut v5281: u32 = v5090 ^ v5056;
    let mut v5282: u32 = v5281 ^ v5075;
    let mut v5283: u32 = v5282 ^ v5132;
    let mut v5284: u32 = v5283 ^ v5158;
    let mut v5285: u32 = v5284 ^ v5233;
    let mut v5286: u32 = v5285 ^ v5279;
    let mut v5287: u64 = v5286 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v889, v5287);
    let mut v5289: u32 = v5286 ^ 2113617048u32;
    let mut v5290: u32 = v5289 & 3436342570u32;
    let mut v5291: u32 = v5290 ^ 8408096u32;
    let mut v5292: u32 = v5291 << 1 as u64;
    let mut v5293: u32 = v5292 & 2558808128u32;
    let mut v5294: u32 = v5291.wrapping_add(1279735973u32);
    let mut v5295: u32 = v5294.wrapping_sub(v5293);
    let mut v5296: u32 = v5295 ^ 207878311u32;
    let mut v5297: u32 = v5296 << 1 as u64;
    let mut v5298: u32 = v5297 & 23286144u32;
    let mut v5299: u32 = v5296.wrapping_add(11643584u32);
    let mut v5300: u32 = v5299.wrapping_sub(v5298);
    let mut v5301: u32 = v5289 & 858624725u32;
    let mut v5302: u32 = v5301 ^ 286064661u32;
    let mut v5303: u32 = v5302 << 1 as u64;
    let mut v5304: u32 = v5303 & 1616061578u32;
    let mut v5305: u32 = v5302.wrapping_add(4172930895u32);
    let mut v5306: u32 = v5305.wrapping_sub(v5304);
    let mut v5307: u32 = v5306 ^ 1958239691u32;
    let mut v5308: u32 = v5307 << 1 as u64;
    let mut v5309: u32 = v5308 & 2043798562u32;
    let mut v5310: u32 = v5307.wrapping_add(3169382929u32);
    let mut v5311: u32 = v5310.wrapping_sub(v5309);
    let mut v5312: u32 = v5279 & 255u32;
    let mut v5313: u64 = v5312 as u64;
    (*s).v5314 = (*s)
        .v7
        .wrapping_add(18446744073709550528 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5314, v5313);
    let mut v5316: u32 = v5312 ^ 253u32;
    let mut v5317: u32 = v5316 << 1 as u64;
    let mut v5318: u32 = v5317 & 316u32;
    let mut v5319: u32 = v5316.wrapping_add(224815262u32);
    let mut v5320: u32 = v5319.wrapping_sub(v5318);
    let mut v5321: u32 = v5320 ^ 356698138u32;
    let mut v5322: u32 = v5321 << 1 as u64;
    let mut v5323: u32 = v5322 & 805834126u32;
    let mut v5324: u32 = v5321.wrapping_add(478566087u32);
    let mut v5325: u32 = v5324.wrapping_sub(v5323);
    let mut v5326: u32 = (v5279 as u64 >> 8 as u64)
        as u32;
    let mut v5327: u32 = v5326 & 255u32;
    let mut v5328: u64 = v5327 as u64;
    (*s).v5329 = (*s)
        .v7
        .wrapping_add(18446744073709550920 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5329, v5328);
    let mut v5331: u32 = v5327 ^ 20u32;
    let mut v5332: u32 = (v5279 as u64 >> 7 as u64)
        as u32;
    let mut v5333: u32 = v5332 & 384u32;
    let mut v5334: u32 = (v5279 as u64 >> 16 as u64)
        as u32;
    let mut v5335: u32 = v5334 & 255u32;
    let mut v5336: u64 = v5335 as u64;
    (*s).v5337 = (*s)
        .v7
        .wrapping_add(18446744073709551184 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5337, v5336);
    let mut v5339: u32 = v5335 ^ 197u32;
    let mut v5340: u32 = v5339 << 1 as u64;
    let mut v5341: u32 = v5340 & 108u32;
    let mut v5342: u32 = v5339.wrapping_add(3562202934u32);
    let mut v5343: u32 = v5342.wrapping_sub(v5341);
    let mut v5344: u32 = v5343 ^ 1446772534u32;
    let mut v5345: u32 = v5344 << 1 as u64;
    let mut v5346: u32 = v5345 & 4356326u32;
    let mut v5347: u32 = v5344.wrapping_add(3038870643u32);
    let mut v5348: u32 = v5347.wrapping_sub(v5346);
    let mut v5349: u32 = v5335 ^ 32u32;
    let mut v5350: u32 = v5349 << 1 as u64;
    let mut v5351: u32 = v5350 & 116u32;
    let mut v5352: u32 = v5349.wrapping_add(34874u32);
    let mut v5353: u32 = v5352.wrapping_sub(v5351);
    let mut v5354: u32 = v5353 ^ 22619u32;
    let mut v5355: u32 = v5354 << 1 as u64;
    let mut v5356: u32 = v5355 & 42336u32;
    let mut v5357: u32 = v5354.wrapping_add(1024545456u32);
    let mut v5358: u32 = v5357.wrapping_sub(v5356);
    let mut v5359: u32 = v5358 ^ 1024557703u32;
    let mut v5360: u64 = v5359 as u64;
    let mut v5361: u64 = temari_payload_read_sized::<8>(ctx, (*s).v92);
    let mut v5362: u64 = v5361 << 32 as u64;
    let mut v5363: u64 = v5362
        .wrapping_add(18446703632297492480 as u64);
    let mut v5364: u64 = (v5363 as i64 >> 29 as u64)
        as u64;
    let mut v5365: u64 = v5364.wrapping_add((*s).v35);
    let mut v5366: u64 = temari_payload_read_sized::<8>(ctx, v5365);
    temari_payload_write_sized::<8>(ctx, (*s).v707, v5366);
    let mut v5368: u64 = v5366
        .wrapping_add(18446744072914961278 as u64);
    let mut v5369: u64 = v5360 << 2 as u64;
    let mut v5370: u64 = v5368.wrapping_add(v5369);
    let mut v5371: u64 = temari_payload_read_sized::<4>(ctx, v5370);
    let mut v5372: u32 = v5371 as u32;
    let mut v5373: u32 = v5331.wrapping_sub(v5333);
    let mut v5374: u32 = v5373.wrapping_add(123702976u32);
    let mut v5375: u32 = v5374 ^ 194677481u32;
    let mut v5376: u32 = v5375 << 1 as u64;
    let mut v5377: u32 = v5376 & 151651882u32;
    let mut v5378: u32 = v5375.wrapping_add(1166381845u32);
    let mut v5379: u32 = v5378.wrapping_sub(v5377);
    let mut v5380: u32 = v5325 ^ 77788753u32;
    let mut v5381: u64 = v5380 as u64;
    let mut v5382: u64 = v5362
        .wrapping_add(18446701927195475968 as u64);
    let mut v5383: u64 = (v5382 as i64 >> 29 as u64)
        as u64;
    let mut v5384: u64 = v5383.wrapping_add((*s).v35);
    let mut v5385: u64 = temari_payload_read_sized::<8>(ctx, v5384);
    let mut v5386: u32 = v5379 ^ 1228969812u32;
    let mut v5387: u64 = v5386 as u64;
    let mut v5388: u64 = v5362
        .wrapping_add(18446700488381431808 as u64);
    let mut v5389: u64 = (v5388 as i64 >> 29 as u64)
        as u64;
    let mut v5390: u64 = v5389.wrapping_add((*s).v35);
    let mut v5391: u64 = temari_payload_read_sized::<8>(ctx, v5390);
    temari_payload_write_sized::<8>(ctx, (*s).v677, v5391);
    let mut v5393: u64 = v5391
        .wrapping_add(18446744072473874778 as u64);
    let mut v5394: u64 = v5387 << 2 as u64;
    let mut v5395: u64 = v5393.wrapping_add(v5394);
    let mut v5396: u64 = temari_payload_read_sized::<4>(ctx, v5395);
    let mut v5397: u32 = v5396 as u32;
    let mut v5398: u32 = v5397 ^ 92954447u32;
    let mut v5399: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5398 as u64
    } else {
        (v5398 as u64)
            << (8 as u64 & 31 as u64)
            | v5398 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5400: u64 = v5385
        .wrapping_add(18446744072575991625 as u64);
    let mut v5401: u64 = v5381 << 2 as u64;
    let mut v5402: u64 = v5401.wrapping_add(v5400);
    let mut v5403: u64 = temari_payload_read_sized::<4>(ctx, v5402);
    let mut v5404: u32 = v5403 as u32;
    let mut v5405: u32 = v5399 ^ v5404;
    let mut v5406: u32 = v5311 ^ v5300;
    let mut v5407: u32 = v5406 ^ v5276;
    let mut v5408: u64 = v5407 as u64;
    let mut v5409: u32 = v5286 ^ 1756113892u32;
    let mut v5410: u64 = v5409 as u64;
    let mut v5411: u32 = v5409 ^ v5233;
    temari_payload_write_sized::<8>(ctx, (*s).v1811, v5410);
    let mut v5413: u32 = v5411 ^ v5407;
    let mut v5414: u64 = v5413 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2068, v5408);
    temari_payload_write_sized::<4>(ctx, (*s).v793, v5414);
    let mut v5417: u32 = v5413 ^ 4159106090u32;
    let mut v5418: u64 = v5417 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2078, v5418);
    let mut v5420: u32 = v5348 ^ v5372;
    let mut v5421: u32 = v5420 ^ 1676236057u32;
    temari_payload_write_sized::<4>(ctx, (*s).v728, v5280);
    let mut v5423: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5421 as u64
    } else {
        (v5421 as u64)
            << (16 as u64 & 31 as u64)
            | v5421 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5424: u32 = (v5279 as u64 >> 22 as u64)
        as u32;
    let mut v5425: u32 = v5424 & 1020u32;
    let mut v5426: u32 = v5425 ^ 388u32;
    let mut v5427: u64 = v5426 as u64;
    let mut v5428: u64 = v5400.wrapping_add(v5427);
    let mut v5429: u64 = temari_payload_read_sized::<4>(ctx, v5428);
    let mut v5430: u32 = v5429 as u32;
    let mut v5431: u32 = v5430 ^ 2656530292u32;
    let mut v5432: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5431 as u64
    } else {
        (v5431 as u64)
            << (24 as u64 & 31 as u64)
            | v5431 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5433: u64 = v5432 as u64;
    (*s).v5434 = (*s)
        .v7
        .wrapping_add(18446744073709551208 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5434, v5433);
    let mut v5436: u32 = v5405 ^ v5423;
    let mut v5437: u32 = v5436 ^ v5432;
    let mut v5438: u32 = v5437 ^ v5417;
    let mut v5439: u64 = v5438 as u64;
    let mut v5440: u32 = v5279 ^ 2567493562u32;
    let mut v5441: u64 = v5440 as u64;
    (*s).v5442 = (*s)
        .v7
        .wrapping_add(18446744073709549968 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5442, v5441);
    let mut v5444: u32 = v5407 ^ 247982292u32;
    let mut v5445: u64 = v5444 as u64;
    (*s).v5446 = (*s)
        .v7
        .wrapping_add(18446744073709550960 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5446, v5445);
    (*s).v5448 = (*s)
        .v7
        .wrapping_add(18446744073709551040 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5448, v5439);
    let mut v5450: u32 = v5438 ^ v5444;
    let mut v5451: u64 = v5450 as u64;
    (*s).v5452 = (*s)
        .v7
        .wrapping_add(18446744073709550976 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5452, v5451);
    let mut v5454: u32 = v5450 ^ 728505212u32;
    let mut v5455: u32 = v5454 ^ v5409;
    let mut v5456: u64 = v5455 as u64;
    (*s).v5457 = (*s)
        .v7
        .wrapping_add(18446744073709551088 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5457, v5456);
    let mut v5459: u32 = v5455 ^ v5440;
    let mut v5460: u32 = (v5459 as u64 >> 8 as u64)
        as u32;
    let mut v5461: u32 = v5460 & 255u32;
    let mut v5462: u64 = v5461 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v795, v5462);
    let mut v5464: u32 = v5461 ^ 194u32;
    let mut v5465: u32 = v5464 << 1 as u64;
    let mut v5466: u32 = v5465 & 320u32;
    let mut v5467: u32 = v5464.wrapping_add(9186976u32);
    let mut v5468: u32 = v5467.wrapping_sub(v5466);
    let mut v5469: u32 = v5468 ^ 156080610u32;
    let mut v5470: u32 = v5469 << 1 as u64;
    let mut v5471: u32 = v5470 & 58919300u32;
    let mut v5472: u32 = v5469.wrapping_add(570002626u32);
    let mut v5473: u32 = v5472.wrapping_sub(v5471);
    let mut v5474: u32 = v5473 ^ 674773836u32;
    let mut v5475: u64 = v5474 as u64;
    let mut v5476: u64 = v5362
        .wrapping_add(18446701364554760192 as u64);
    let mut v5477: u64 = (v5476 as i64 >> 29 as u64)
        as u64;
    let mut v5478: u64 = v5477.wrapping_add((*s).v35);
    let mut v5479: u64 = temari_payload_read_sized::<8>(ctx, v5478);
    temari_payload_write_sized::<8>(ctx, (*s).v870, v5479);
    let mut v5481: u64 = v5479
        .wrapping_add(18446744072491186574 as u64);
    let mut v5482: u64 = v5475 << 2 as u64;
    let mut v5483: u64 = v5481.wrapping_add(v5482);
    let mut v5484: u64 = temari_payload_read_sized::<4>(ctx, v5483);
    let mut v5485: u32 = v5484 as u32;
    let mut v5486: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v5485 as u64
    } else {
        (v5485 as u64)
            << (18 as u64 & 31 as u64)
            | v5485 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5487: u32 = (v5486 as u64 >> 2 as u64)
        as u32;
    let mut v5488: u32 = (v5486 as u64 >> 1 as u64)
        as u32;
    let mut v5489: u32 = v5488 & 411839656u32;
    let mut v5490: u32 = v5487.wrapping_add(742790740u32);
    let mut v5491: u32 = v5490.wrapping_sub(v5489);
    let mut v5492: u32 = v5491 & 801342987u32;
    let mut v5493: u32 = v5492 ^ 184550400u32;
    let mut v5494: u32 = v5493 << 1 as u64;
    let mut v5495: u32 = v5494 & 101123076u32;
    let mut v5496: u32 = v5493.wrapping_add(52685538u32);
    let mut v5497: u32 = v5496.wrapping_sub(v5495);
    let mut v5498: u32 = v5497 ^ 3779186u32;
    let mut v5499: u32 = v5498 << 1 as u64;
    let mut v5500: u32 = v5499 & 885747988u32;
    let mut v5501: u32 = v5498.wrapping_add(442874058u32);
    let mut v5502: u32 = v5501.wrapping_sub(v5500);
    let mut v5503: u32 = v5502 ^ v5486;
    let mut v5504: u32 = v5503 << 8 as u64;
    let mut v5505: u32 = v5504 ^ 1505912064u32;
    let mut v5506: u32 = v5505 << 1 as u64;
    let mut v5507: u32 = v5506 & 510398464u32;
    let mut v5508: u32 = v5505.wrapping_add(255199448u32);
    let mut v5509: u32 = v5508.wrapping_sub(v5507);
    let mut v5510: u32 = (v5503 as u64 >> 24 as u64)
        as u32;
    let mut v5511: u32 = v5510 & 16u32;
    let mut v5512: u32 = 1832020478u32.wrapping_sub(v5511);
    let mut v5513: u32 = (v5459 as u64 >> 16 as u64)
        as u32;
    let mut v5514: u32 = v5513 & 255u32;
    let mut v5515: u64 = v5514 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v679, v5515);
    let mut v5517: u32 = v5514 ^ 165u32;
    let mut v5518: u32 = v5517 << 1 as u64;
    let mut v5519: u32 = v5518 & 250u32;
    let mut v5520: u32 = v5517.wrapping_add(6250877u32);
    let mut v5521: u32 = v5520.wrapping_sub(v5519);
    let mut v5522: u32 = v5521 ^ 4092013u32;
    let mut v5523: u32 = v5522 << 1 as u64;
    let mut v5524: u32 = v5523 & 12734130u32;
    let mut v5525: u32 = v5522.wrapping_add(1400448857u32);
    let mut v5526: u32 = v5525.wrapping_sub(v5524);
    let mut v5527: u32 = v5509 ^ 255199448u32;
    let mut v5528: u32 = v5512 ^ 1832020478u32;
    let mut v5529: u32 = v5527 | v5528;
    let mut v5530: u32 = v5529 << 1 as u64;
    let mut v5531: u32 = v5530 & 3157055716u32;
    let mut v5532: u32 = v5529.wrapping_add(1578527858u32);
    let mut v5533: u32 = v5532.wrapping_sub(v5531);
    let mut v5534: u32 = v5510 & 239u32;
    let mut v5535: u32 = v5534 ^ 65u32;
    let mut v5536: u32 = (v5503 as u64 >> 23 as u64)
        as u32;
    let mut v5537: u32 = v5536 & 92u32;
    let mut v5538: u32 = v5535.wrapping_sub(v5537);
    let mut v5539: u32 = v5538.wrapping_add(400287294u32);
    let mut v5540: u32 = v5539 ^ 48186684u32;
    let mut v5541: u32 = v5540 << 1 as u64;
    let mut v5542: u32 = v5541 & 536937526u32;
    let mut v5543: u32 = v5540.wrapping_add(1917945371u32);
    let mut v5544: u32 = v5543.wrapping_sub(v5542);
    let mut v5545: u32 = v5533 ^ 1578527858u32;
    let mut v5546: u32 = v5544 ^ 1733633307u32;
    let mut v5547: u32 = v5545 | v5546;
    let mut v5548: u32 = v5547 << 1 as u64;
    let mut v5549: u32 = v5548 & 3622757794u32;
    let mut v5550: u32 = v5547.wrapping_add(1811378897u32);
    let mut v5551: u32 = v5550.wrapping_sub(v5549);
    let mut v5552: u32 = v5459 & 255u32;
    let mut v5553: u64 = v5552 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v881, v5553);
    let mut v5555: u32 = v5552 ^ 14u32;
    let mut v5556: u32 = v5555 << 1 as u64;
    let mut v5557: u32 = v5556 & 146u32;
    let mut v5558: u32 = v5555.wrapping_add(523404617u32);
    let mut v5559: u32 = v5558.wrapping_sub(v5557);
    let mut v5560: u32 = v5559 ^ 649757714u32;
    let mut v5561: u32 = v5560 << 1 as u64;
    let mut v5562: u32 = v5561 & 1107296396u32;
    let mut v5563: u32 = v5560.wrapping_add(558264390u32);
    let mut v5564: u32 = v5563.wrapping_sub(v5562);
    let mut v5565: u32 = (v5459 as u64 >> 24 as u64)
        as u32;
    let mut v5566: u64 = v5565 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2114, v5566);
    let mut v5568: u64 = temari_payload_read_sized::<8>(ctx, (*s).v677);
    (*s).v5569 = v5568
        .wrapping_add(18446744072473874778 as u64);
    let mut v5570: u32 = v5565 << 2 as u64;
    let mut v5571: u32 = v5570 ^ 836u32;
    let mut v5572: u64 = v5571 as u64;
    let mut v5573: u64 = (*s).v5569.wrapping_add(v5572);
    let mut v5574: u64 = temari_payload_read_sized::<4>(ctx, v5573);
    let mut v5575: u32 = v5574 as u32;
    let mut v5576: u32 = v5575 ^ 92954447u32;
    let mut v5577: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5576 as u64
    } else {
        (v5576 as u64)
            << (24 as u64 & 31 as u64)
            | v5576 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5578: u32 = v5564 ^ 416182729u32;
    let mut v5579: u64 = v5578 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v41, v5385);
    let mut v5581: u64 = v5579 << 2 as u64;
    let mut v5582: u64 = v5581.wrapping_add(v5400);
    let mut v5583: u64 = temari_payload_read_sized::<4>(ctx, v5582);
    let mut v5584: u32 = v5583 as u32;
    let mut v5585: u32 = v5526 ^ 1394095668u32;
    let mut v5586: u64 = v5585 as u64;
    let mut v5587: u64 = v5586 << 2 as u64;
    let mut v5588: u64 = v5587.wrapping_add((*s).v5569);
    let mut v5589: u64 = temari_payload_read_sized::<4>(ctx, v5588);
    let mut v5590: u32 = v5589 as u32;
    let mut v5591: u32 = v5590 ^ 92954447u32;
    let mut v5592: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5591 as u64
    } else {
        (v5591 as u64)
            << (16 as u64 & 31 as u64)
            | v5591 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5593: u32 = v5577 ^ v5584;
    let mut v5594: u32 = v5593 ^ v5592;
    let mut v5595: u32 = v5594 ^ v5551;
    let mut v5596: u32 = v5595 ^ v5438;
    let mut v5597: u64 = v5596 as u64;
    (*s).v5598 = (*s)
        .v7
        .wrapping_add(18446744073709551080 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5598, v5597);
    (*s).v5600 = v5596 ^ 2053003789u32;
    let mut v5601: u32 = (*s).v5600 ^ v5454;
    let mut v5602: u64 = v5601 as u64;
    (*s).v5603 = (*s)
        .v7
        .wrapping_add(18446744073709551024 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5603, v5602);
    (*s).v5605 = v5455 ^ 3592342922u32;
    (*s).v5606 = v5601 ^ 600731858u32;
    let mut v5607: u32 = (*s).v5606 ^ (*s).v5605;
    let mut v5608: u64 = v5607 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v2229, v5608);
    (*s).v5610 = v5607 ^ v5459;
    let mut v5611: u32 = (*s).v5610 & 255u32;
    let mut v5612: u64 = v5611 as u64;
    (*s).v5613 = (*s)
        .v7
        .wrapping_add(18446744073709550944 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5613, v5612);
    let mut v5615: u32 = v5611 ^ 98u32;
    let mut v5616: u32 = v5615 << 1 as u64;
    let mut v5617: u32 = v5616 & 118u32;
    let mut v5618: u32 = v5615.wrapping_add(471764027u32);
    let mut v5619: u32 = v5618.wrapping_sub(v5617);
    let mut v5620: u32 = v5619 ^ 73305487u32;
    let mut v5621: u32 = v5620 << 1 as u64;
    let mut v5622: u32 = v5621 & 268439544u32;
    let mut v5623: u32 = v5620.wrapping_add(706541564u32);
    let mut v5624: u32 = v5623.wrapping_sub(v5622);
    let mut v5625: u32 = ((*s).v5610 as u64 >> 16 as u64)
        as u32;
    let mut v5626: u32 = v5625 & 255u32;
    let mut v5627: u64 = v5626 as u64;
    (*s).v5628 = (*s)
        .v7
        .wrapping_add(18446744073709551008 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5628, v5627);
    let mut v5630: u32 = v5626 ^ 204u32;
    let mut v5631: u32 = v5630 << 1 as u64;
    let mut v5632: u32 = v5631 & 170u32;
    let mut v5633: u32 = v5630.wrapping_add(24736341u32);
    let mut v5634: u32 = v5633.wrapping_sub(v5632);
    let mut v5635: u32 = v5634 ^ 1414168u32;
    let mut v5636: u32 = v5635 << 1 as u64;
    let mut v5637: u32 = v5636 & 9555280u32;
    let mut v5638: u32 = v5635.wrapping_add(1356588712u32);
    let mut v5639: u32 = v5638.wrapping_sub(v5637);
    let mut v5640: u32 = v5624 ^ 844953088u32;
    let mut v5641: u64 = v5640 as u64;
    let mut v5642: u32 = v5639 ^ 1370947673u32;
    let mut v5643: u64 = v5642 as u64;
    let mut v5644: u64 = v5643 << 2 as u64;
    let mut v5645: u64 = v5644.wrapping_add((*s).v5569);
    let mut v5646: u64 = temari_payload_read_sized::<4>(ctx, v5645);
    let mut v5647: u32 = v5646 as u32;
    let mut v5648: u32 = v5647 ^ 92954447u32;
    let mut v5649: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5648 as u64
    } else {
        (v5648 as u64)
            << (16 as u64 & 31 as u64)
            | v5648 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5650: u64 = v5641 << 2 as u64;
    let mut v5651: u64 = v5650.wrapping_add(v5400);
    let mut v5652: u64 = temari_payload_read_sized::<4>(ctx, v5651);
    let mut v5653: u32 = v5652 as u32;
    (*s).v5654 = v5649 ^ v5653;
    let mut v5655: u32 = ((*s).v5610 as u64 >> 8 as u64)
        as u32;
    let mut v5656: u32 = v5655 & 255u32;
    let mut v5657: u64 = v5656 as u64;
    (*s).v5658 = (*s)
        .v7
        .wrapping_add(18446744073709551056 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5658, v5657);
    let mut v5660: u32 = v5656 ^ 138u32;
    let mut v5661: u32 = v5660 << 1 as u64;
    let mut v5662: u32 = v5661 & 438u32;
    let mut v5663: u32 = v5660.wrapping_add(4511451u32);
    let mut v5664: u32 = v5663.wrapping_sub(v5662);
    let mut v5665: u32 = v5664 ^ 8705659u32;
    let mut v5666: u32 = v5665 << 1 as u64;
    let mut v5667: u32 = v5666 & 25166028u32;
    let mut v5668: u32 = v5665.wrapping_add(1036890214u32);
    let mut v5669: u32 = v5668.wrapping_sub(v5667);
    let mut v5670: u32 = v5669 ^ 1024307259u32;
    let mut v5671: u64 = v5670 as u64;
    let mut v5672: u64 = v5671 << 2 as u64;
    let mut v5673: u64 = v5672.wrapping_add((*s).v5569);
    let mut v5674: u64 = temari_payload_read_sized::<4>(ctx, v5673);
    let mut v5675: u32 = v5674 as u32;
    let mut v5676: u32 = v5675 << 1 as u64;
    let mut v5677: u32 = v5676 ^ 1942215390u32;
    let mut v5678: u32 = v5677 << 1 as u64;
    let mut v5679: u32 = v5678 & 1316357760u32;
    let mut v5680: u32 = v5677.wrapping_sub(v5679);
    let mut v5681: u32 = v5680.wrapping_add(658178880u32);
    let mut v5682: u32 = v5675 ^ 971107695u32;
    let mut v5683: u32 = v5682.wrapping_add(1013690912u32);
    (*s).v5684 = v5683 ^ 3144922938u32;
    let mut v5685: u32 = v5683 << 1 as u64;
    (*s).v5686 = v5685 & 1994878580u32;
    let mut v5687: u32 = v5681 & 2027381824u32;
    (*s).v5688 = v5687 ^ 2685535331u32;
    let mut v5689: u32 = ((*s).v5610 as u64 >> 24 as u64)
        as u32;
    let mut v5690: u64 = v5689 as u64;
    (*s).v5691 = (*s)
        .v7
        .wrapping_add(18446744073709551016 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5691, v5690);
    let mut v5693: u32 = v5680 << 1 as u64;
    let mut v5694: u32 = v5693.wrapping_add(1316357760u32);
    let mut v5695: u32 = v5694 & 4054630528u32;
    (*s).v5696 = v5695 ^ 3218866047u32;
    let mut v5697: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    (*s).v5698 = v5697
        .wrapping_add(18446744072914961278 as u64);
    let mut v5699: u32 = v5689 << 2 as u64;
    let mut v5700: u32 = v5699 ^ 944u32;
    let mut v5701: u64 = v5700 as u64;
    let mut v5702: u64 = (*s).v5698.wrapping_add(v5701);
    let mut v5703: u64 = temari_payload_read_sized::<4>(ctx, v5702);
    let mut v5704: u32 = v5703 as u32;
    let mut v5705: u32 = v5689 ^ v5704;
    let mut v5706: u32 = v5705 ^ 1419850037u32;
    (*s).v5707 = (if 24 as u64 & 31 as u64
        == 0 as u64
    {
        v5706 as u64
    } else {
        (v5706 as u64)
            << (24 as u64 & 31 as u64)
            | v5706 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    return 4 as u32;
}

