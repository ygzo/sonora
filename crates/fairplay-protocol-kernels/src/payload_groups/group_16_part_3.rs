#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_43ad19_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_43ad19_chunk_3(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_43ad19_state,
) -> u32 {
    let mut v4249: u32 = (*s).v4248.wrapping_add(918703810u32);
    let mut v4250: u64 = (*s).v4203 << 32 as u64;
    let mut v4251: u64 = v4250 | (*s).v4204;
    let mut v4252: u64 = v4251 >> 14 as u64;
    let mut v4253: u32 = v4252 as u32;
    let mut v4254: u32 = v4253 ^ 3072118376u32;
    let mut v4255: u32 = v4254 << 3 as u64;
    let mut v4256: u32 = v4255 & 3771362664u32;
    let mut v4257: u32 = v4254 << 2 as u64;
    let mut v4258: u32 = (*s).v4235 ^ (*s).v4231;
    let mut v4259: u32 = v4258 ^ (*s).v4225;
    let mut v4260: u32 = v4259 ^ 292074632u32;
    let mut v4261: u32 = v4260 << 1 as u64;
    let mut v4262: u32 = v4261.wrapping_add(1746907242u32);
    let mut v4263: u32 = v4262 & 3632287450u32;
    let mut v4264: u32 = v4260.wrapping_add(542113698u32);
    let mut v4265: u32 = v4264.wrapping_sub(v4263);
    let mut v4266: u64 = (*s).v4001 << 2 as u64;
    let mut v4267: u64 = v4266
        .wrapping_add(6309867644 as u64);
    let mut v4268: u64 = v4267
        & (17179869180 as u64);
    let mut v4269: u64 = v4268 ^ (6309867924 as u64);
    let mut v4270: u64 = v4269.wrapping_add((*s).v3956);
    let mut v4271: u64 = temari_payload_read_sized::<4>(ctx, v4270);
    let mut v4272: u32 = v4271 as u32;
    let mut v4273: u32 = v4257.wrapping_add(1885681333u32);
    let mut v4274: u32 = v4273.wrapping_sub(v4256);
    let mut v4275: u32 = v4272 << 1 as u64;
    let mut v4276: u32 = v4275.wrapping_add(3691995686u32);
    let mut v4277: u32 = v4276 & 3680179070u32;
    let mut v4278: u32 = v4272.wrapping_add(1538603730u32);
    let mut v4279: u32 = v4278.wrapping_sub(v4277);
    let mut v4280: u32 = v4274 ^ v4253;
    let mut v4281: u32 = v4280 ^ 1347189019u32;
    let mut v4282: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4281 as u64
    } else {
        (v4281 as u64)
            << (24 as u64 & 31 as u64)
            | v4281 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4283: u32 = v4279 ^ 483800163u32;
    let mut v4284: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4283 as u64
    } else {
        (v4283 as u64)
            << (16 as u64 & 31 as u64)
            | v4283 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4285: u32 = v4282 ^ v4284;
    let mut v4286: u32 = (*s).v4185 << 3 as u64;
    let mut v4287: u32 = v4286 & 226581576u32;
    let mut v4288: u32 = (*s).v4246 ^ v4249;
    let mut v4289: u32 = v4288 ^ (*s).v4240;
    let mut v4290: u32 = v4289 ^ 2690120351u32;
    let mut v4291: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4290 as u64
    } else {
        (v4290 as u64)
            << (8 as u64 & 31 as u64)
            | v4290 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4292: u32 = v4285 ^ v4291;
    let mut v4293: u32 = v4292 ^ v4265;
    let mut v4294: u64 = v4293 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v849, v4294);
    let mut v4296: u32 = (v4293 as u64 >> 8 as u64)
        as u32;
    let mut v4297: u32 = v4296 & 255u32;
    let mut v4298: u64 = v4297 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v38, v4298);
    let mut v4300: u32 = v4293 & 255u32;
    let mut v4301: u64 = v4300 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v933, v4301);
    let mut v4303: u32 = (*s).v4185 << 2 as u64;
    let mut v4304: u32 = v4303.wrapping_add(113290789u32);
    let mut v4305: u32 = v4304.wrapping_sub(v4287);
    let mut v4306: u32 = v4305 ^ (*s).v4184;
    let mut v4307: u32 = v4306 ^ 652861835u32;
    let mut v4308: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4307 as u64
    } else {
        (v4307 as u64)
            << (16 as u64 & 31 as u64)
            | v4307 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4309: u64 = temari_payload_read_sized::<4>(ctx, (*s).v796);
    let mut v4310: u32 = v4309 as u32;
    let mut v4311: u32 = v4308 ^ v4310;
    let mut v4312: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        (*s).v4162 as u64
    } else {
        ((*s).v4162 as u64)
            << (24 as u64 & 31 as u64)
            | (*s).v4162 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4313: u32 = v4311 ^ v4312;
    let mut v4314: u64 = v4313 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v796, v4314);
    let mut v4316: u64 = temari_payload_read_sized::<4>(ctx, (*s).v683);
    let mut v4317: u64 = v4316 >> 22 as u64;
    let mut v4318: u64 = v4317 & (1020 as u64);
    let mut v4319: u64 = v4318 ^ (528 as u64);
    let mut v4320: u64 = v4319.wrapping_add((*s).v3743);
    let mut v4321: u64 = temari_payload_read_sized::<4>(ctx, v4320);
    let mut v4322: u64 = v4321 & (4294950912 as u64);
    let mut v4323: u64 = v4321 << 32 as u64;
    let mut v4324: u64 = v4323 | v4322;
    let mut v4325: u64 = v4324 >> 14 as u64;
    let mut v4326: u32 = v4325 as u32;
    let mut v4327: u32 = v4326 ^ 3072118376u32;
    let mut v4328: u32 = v4327 << 3 as u64;
    let mut v4329: u32 = v4328 & 3018775912u32;
    let mut v4330: u32 = v4327 << 2 as u64;
    let mut v4331: u32 = v4330.wrapping_add(1509387959u32);
    let mut v4332: u32 = v4331.wrapping_sub(v4329);
    let mut v4333: u32 = v4332 ^ v4326;
    let mut v4334: u32 = v4333 ^ 2044600601u32;
    let mut v4335: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4334 as u64
    } else {
        (v4334 as u64)
            << (8 as u64 & 31 as u64)
            | v4334 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4336: u64 = temari_payload_read_sized::<8>(ctx, (*s).v775);
    let mut v4337: u32 = v4336 as u32;
    let mut v4338: u32 = v4335 ^ v4337;
    let mut v4339: u32 = (*s).v3991 << 2 as u64;
    let mut v4340: u32 = v4339 & 1020u32;
    let mut v4341: u32 = v4340 ^ 80u32;
    let mut v4342: u64 = v4341 as u64;
    let mut v4343: u64 = (*s).v3743.wrapping_add(v4342);
    let mut v4344: u64 = temari_payload_read_sized::<4>(ctx, v4343);
    let mut v4345: u32 = (v4293 as u64 >> 24 as u64)
        as u32;
    let mut v4346: u64 = temari_payload_read_sized::<4>(ctx, (*s).v693);
    let mut v4347: u64 = v4346 >> 16 as u64;
    let mut v4348: u64 = v4347 & (65535 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v900, v4348);
    let mut v4350: u64 = v4344 << 32 as u64;
    let mut v4351: u64 = v4344 & (4294950912 as u64);
    let mut v4352: u64 = v4350 | v4351;
    let mut v4353: u64 = v4352 >> 14 as u64;
    let mut v4354: u32 = v4353 as u32;
    let mut v4355: u32 = v4354 ^ 3072118376u32;
    let mut v4356: u32 = v4355 << 2 as u64;
    let mut v4357: u32 = v4355 << 3 as u64;
    let mut v4358: u32 = v4357 & 738360032u32;
    let mut v4359: u32 = v4356.wrapping_add(369180019u32);
    let mut v4360: u32 = v4359.wrapping_sub(v4358);
    let mut v4361: u32 = v4360 ^ v4354;
    let mut v4362: u32 = v4361 ^ 908620509u32;
    let mut v4363: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4362 as u64
    } else {
        (v4362 as u64)
            << (16 as u64 & 31 as u64)
            | v4362 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4364: u32 = v4363 & 134217728u32;
    let mut v4365: u32 = v4364 | 842487039u32;
    let mut v4366: u32 = v4338 ^ 4294967295u32;
    let mut v4367: u32 = v4364 & v4366;
    let mut v4368: u8 = ((v4367 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v4369: u32 = 842487039u32.wrapping_sub(v4364);
    let mut v4370: u32 = if v4368 as i32 != 0 {
        v4365
    } else {
        v4369
    };
    let mut v4371: u32 = v4338 ^ 2298889249u32;
    let mut v4372: u32 = v4370.wrapping_add(v4371);
    let mut v4373: u32 = v4372 << 1 as u64;
    let mut v4374: u32 = v4373.wrapping_add(462509570u32);
    let mut v4375: u32 = v4374 & 401791146u32;
    let mut v4376: u32 = v4363 ^ 472760169u32;
    let mut v4377: u32 = v4376 & 3879101615u32;
    let mut v4378: u32 = v4376 << 1 as u64;
    let mut v4379: u32 = v4378 & 235702528u32;
    let mut v4380: u32 = v4377.wrapping_add(126831808u32);
    let mut v4381: u32 = v4380.wrapping_sub(v4379);
    let mut v4382: u32 = v4376 & 281647952u32;
    let mut v4383: u32 = v4372.wrapping_add(3653375830u32);
    let mut v4384: u32 = v4383.wrapping_sub(v4375);
    let mut v4385: u32 = v4382 ^ v4381;
    let mut v4386: u32 = v4385 ^ 61565161u32;
    let mut v4387: u32 = v4386 << 1 as u64;
    let mut v4388: u32 = v4387 & 3162099538u32;
    let mut v4389: u32 = v4386.wrapping_add(1581049769u32);
    let mut v4390: u32 = v4389.wrapping_sub(v4388);
    let mut v4391: u32 = v4384 ^ v4390;
    let mut v4392: u64 = v4391 as u64;
    let mut v4393: u32 = (v4391 as u64 >> 8 as u64)
        as u32;
    let mut v4394: u32 = v4393 & 255u32;
    let mut v4395: u64 = v4394 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v687, v4395);
    temari_payload_write_sized::<8>(ctx, (*s).v761, v4392);
    let mut v4398: u64 = temari_payload_read_sized::<8>(ctx, (*s).v790);
    let mut v4399: u64 = v4398 << 32 as u64;
    let mut v4400: u64 = v4399
        .wrapping_add(18446700183438753792 as u64);
    let mut v4401: u64 = (v4400 as i64 >> 29 as u64)
        as u64;
    let mut v4402: u64 = v4401.wrapping_add((*s).v34);
    let mut v4403: u64 = temari_payload_read_sized::<8>(ctx, v4402);
    temari_payload_write_sized::<8>(ctx, (*s).v27, v4403);
    let mut v4405: u64 = v4346 >> 23 as u64;
    let mut v4406: u64 = v4405 & (510 as u64);
    let mut v4407: u64 = v4406 ^ (168 as u64);
    let mut v4408: u64 = v4407
        .wrapping_add(18446744072321576466 as u64);
    let mut v4409: u64 = v4408.wrapping_add(v4403);
    let mut v4410: u64 = temari_payload_read_sized::<2>(ctx, v4409);
    let mut v4411: u32 = v4410 as u32;
    let mut v4412: u32 = v4411 << 1 as u64;
    let mut v4413: u32 = v4412.wrapping_add(3692u32);
    let mut v4414: u32 = v4413 & 22408u32;
    let mut v4415: u32 = v4411.wrapping_sub(v4414);
    let mut v4416: u32 = v4415.wrapping_add(4294963962u32);
    let mut v4417: u32 = (v4416 as u64 >> 2 as u64)
        as u32;
    let mut v4418: u32 = v4417 & 2940u32;
    let mut v4419: u32 = v4418 ^ 336u32;
    let mut v4420: u32 = v4419 << 1 as u64;
    let mut v4421: u32 = v4420 & 5240u32;
    let mut v4422: u32 = v4419.wrapping_add(6844u32);
    let mut v4423: u32 = v4422.wrapping_sub(v4421);
    let mut v4424: u32 = v4423 ^ 10172u32;
    let mut v4425: u32 = v4424 << 1 as u64;
    let mut v4426: u32 = v4425 & 648u32;
    let mut v4427: u32 = v4424.wrapping_add(326u32);
    let mut v4428: u32 = v4427.wrapping_sub(v4426);
    let mut v4429: u32 = v4428 ^ v4416;
    let mut v4430: u32 = v4429 & 65535u32;
    let mut v4431: u32 = v4430 ^ 12535u32;
    let mut v4432: u32 = v4431 << 1 as u64;
    let mut v4433: u32 = v4432 & 50304u32;
    let mut v4434: u32 = v4431.wrapping_sub(v4433);
    let mut v4435: u32 = v4434 << 16 as u64;
    let mut v4436: u32 = v4435.wrapping_add(1648361472u32);
    let mut v4437: u32 = v4436 ^ 1648361472u32;
    let mut v4438: u64 = v4437 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v775, v4438);
    let mut v4440: u32 = v4437 & 1118765056u32;
    let mut v4441: u32 = v4435 & 2883584u32;
    let mut v4442: u32 = v4440 ^ v4441;
    let mut v4443: u64 = temari_payload_read_sized::<4>(ctx, (*s).v796);
    let mut v4444: u64 = v4443 & (4294967295 as u64);
    let mut v4445: u32 = (v4391 as u64 >> 24 as u64)
        as u32;
    let mut v4446: u32 = v4445 ^ 4219453302u32;
    let mut v4447: u64 = v4446 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v923, v4447);
    let mut v4449: u32 = (v4391 as u64 >> 23 as u64)
        as u32;
    let mut v4450: u32 = v4449 & 382u32;
    let mut v4451: u32 = v4450 ^ 274u32;
    let mut v4452: u64 = v4451 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v928, v4452);
    let mut v4454: u64 = v4444 >> 16 as u64;
    (*s).v4455 = (*s)
        .v6
        .wrapping_add(18446744073709551384 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v4455, v4454);
    let mut v4457: u64 = temari_payload_read_sized::<4>(ctx, (*s).v849);
    let mut v4458: u64 = v4457 >> 16 as u64;
    let mut v4459: u64 = v4458 & (65535 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v849, v4459);
    let mut v4461: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v4462: u64 = v4461 & (4294967295 as u64);
    let mut v4463: u64 = v4462 ^ (228 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v38, v4463);
    let mut v4465: u32 = (v4391 as u64 >> 16 as u64)
        as u32;
    let mut v4466: u32 = v4465 & 255u32;
    let mut v4467: u32 = v4466 ^ 244u32;
    let mut v4468: u32 = v4467 << 1 as u64;
    let mut v4469: u32 = v4468 & 462u32;
    let mut v4470: u32 = v4467.wrapping_add(729537255u32);
    let mut v4471: u32 = v4470.wrapping_sub(v4469);
    let mut v4472: u32 = v4471 ^ 1526118887u32;
    let mut v4473: u32 = v4472 << 1 as u64;
    let mut v4474: u32 = v4473 & 1075315150u32;
    let mut v4475: u32 = v4472.wrapping_add(571217127u32);
    let mut v4476: u32 = v4475.wrapping_sub(v4474);
    let mut v4477: u32 = v4476 ^ 1400993568u32;
    let mut v4478: u64 = v4477 as u64;
    let mut v4479: u64 = v4444 >> 24 as u64;
    let mut v4480: u16 = v4479 as u16;
    let mut v4481: u16 = v4480 ^ 214u16;
    let mut v4482: u16 = v4480 ^ 23109u16;
    let mut v4483: u16 = v4482.wrapping_add(v4481);
    let mut v4484: u32 = v4345 ^ 141u32;
    let mut v4485: u32 = v4345 ^ 23070u32;
    let mut v4486: u32 = v4485.wrapping_add(v4484);
    let mut v4487: u64 = v4399
        .wrapping_add(18446702318037499904 as u64);
    let mut v4488: u64 = (v4487 as i64 >> 29 as u64)
        as u64;
    let mut v4489: u64 = v4488.wrapping_add((*s).v34);
    let mut v4490: u64 = temari_payload_read_sized::<8>(ctx, v4489);
    let mut v4491: u64 = v4490
        .wrapping_add(18446744072626924769 as u64);
    let mut v4492: u64 = v4478 << 1 as u64;
    let mut v4493: u64 = v4492.wrapping_add(v4491);
    let mut v4494: u64 = temari_payload_read_sized::<2>(ctx, v4493);
    let mut v4495: u16 = v4483 ^ 65495u16;
    let mut v4496: u16 = v4483 << 1 as u64;
    let mut v4497: u16 = v4496 & 47022u16;
    let mut v4498: u16 = v4497.wrapping_add(v4495);
    let mut v4499: u16 = v4498.wrapping_add(41u16);
    let mut v4500: u16 = v4498 << 1 as u64;
    let mut v4501: u16 = v4500.wrapping_add(82u16);
    let mut v4502: u16 = v4501 & 20574u16;
    let mut v4503: u16 = v4498.wrapping_sub(v4502);
    let mut v4504: u64 = v4399
        .wrapping_add(18446701192756068352 as u64);
    let mut v4505: u64 = (v4504 as i64 >> 29 as u64)
        as u64;
    let mut v4506: u64 = v4505.wrapping_add((*s).v34);
    let mut v4507: u64 = temari_payload_read_sized::<8>(ctx, v4506);
    let mut v4508: u16 = v4499 ^ 64178u16;
    let mut v4509: u64 = v4507
        .wrapping_add(18446744072457314665 as u64);
    let mut v4510: u64 = v4479 << 1 as u64;
    let mut v4511: u64 = v4510 ^ (418 as u64);
    let mut v4512: u64 = v4509.wrapping_add(v4511);
    let mut v4513: u64 = temari_payload_read_sized::<2>(ctx, v4512);
    let mut v4514: u16 = v4499 << 1 as u64;
    let mut v4515: u16 = v4514 & 62820u16;
    let mut v4516: u16 = v4513 as u16;
    let mut v4517: u16 = v4503 << 1 as u64;
    let mut v4518: u16 = v4517.wrapping_add(20656u16);
    let mut v4519: u16 = v4518 ^ 44960u16;
    let mut v4520: u16 = v4519.wrapping_add(2u16);
    let mut v4521: u16 = v4520 ^ 25392u16;
    let mut v4522: u16 = v4520 << 1 as u64;
    let mut v4523: u16 = v4522 & 50784u16;
    let mut v4524: u16 = v4515.wrapping_add(v4508);
    let mut v4525: u16 = v4524.wrapping_add(v4516);
    let mut v4526: u16 = v4525.wrapping_add(v4521);
    let mut v4527: u16 = v4526.wrapping_add(v4523);
    let mut v4528: u16 = v4527 << 1 as u64;
    let mut v4529: u16 = v4528.wrapping_add(6260u16);
    let mut v4530: u16 = v4529 & 5406u16;
    let mut v4531: u64 = temari_payload_read_sized::<1>(ctx, (*s).v796);
    let mut v4532: u64 = v4531 << 1 as u64;
    let mut v4533: u64 = v4532 & (510 as u64);
    let mut v4534: u64 = v4533 ^ (350 as u64);
    let mut v4535: u64 = v4534.wrapping_add(v4491);
    let mut v4536: u64 = temari_payload_read_sized::<2>(ctx, v4535);
    let mut v4537: u32 = v4536 as u32;
    let mut v4538: u32 = v4537 & 65535u32;
    let mut v4539: u32 = (v4537 as u64 >> 8 as u64)
        as u32;
    let mut v4540: u32 = v4539 & 255u32;
    let mut v4541: u32 = v4540 ^ 58u32;
    let mut v4542: u32 = v4541 << 1 as u64;
    let mut v4543: u32 = v4542 & 54u32;
    let mut v4544: u32 = v4541.wrapping_add(980199195u32);
    let mut v4545: u32 = v4544.wrapping_sub(v4543);
    let mut v4546: u32 = v4538 ^ 15101u32;
    let mut v4547: u32 = v4546 << 1 as u64;
    let mut v4548: u32 = v4547 & 78u32;
    let mut v4549: u32 = v4546.wrapping_sub(v4548);
    let mut v4550: u32 = v4549 << 24 as u64;
    let mut v4551: u32 = v4550.wrapping_add(2801795072u32);
    let mut v4552: u32 = v4551 ^ 2801795072u32;
    let mut v4553: u32 = v4552 << 1 as u64;
    let mut v4554: u32 = v4553 & 3925868544u32;
    let mut v4555: u32 = v4552.wrapping_add(1976145614u32);
    let mut v4556: u32 = v4555.wrapping_sub(v4554);
    let mut v4557: u16 = v4527.wrapping_add(14025u16);
    let mut v4558: u16 = v4557.wrapping_sub(v4530);
    let mut v4559: u16 = v4558 ^ 41364u16;
    let mut v4560: u32 = v4559 as u32;
    let mut v4561: u32 = v4560 << 1 as u64;
    let mut v4562: u32 = v4561 & 39396u32;
    let mut v4563: u32 = v4560.wrapping_sub(v4562);
    let mut v4564: u32 = v4563 << 16 as u64;
    let mut v4565: u32 = v4564.wrapping_add(3438411776u32);
    let mut v4566: u32 = v4565 ^ 3438411776u32;
    let mut v4567: u32 = v4566 << 1 as u64;
    let mut v4568: u32 = v4567 & 1084096512u32;
    let mut v4569: u32 = v4566.wrapping_add(542087996u32);
    let mut v4570: u32 = v4569.wrapping_sub(v4568);
    let mut v4571: u64 = v4570 as u64;
    (*s).v4572 = (*s)
        .v6
        .wrapping_add(18446744073709551368 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v4572, v4571);
    let mut v4574: u32 = v4556 ^ 1976145614u32;
    let mut v4575: u32 = v4545 ^ 980199195u32;
    let mut v4576: u32 = v4574 | v4575;
    let mut v4577: u64 = v4576 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v897, v4577);
    let mut v4579: u64 = temari_payload_read_sized::<1>(ctx, (*s).v900);
    let mut v4580: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v4581: u64 = v4580
        .wrapping_add(18446744072321576466 as u64);
    let mut v4582: u64 = v4579 << 1 as u64;
    let mut v4583: u64 = v4582 & (510 as u64);
    let mut v4584: u64 = v4583 ^ (48 as u64);
    let mut v4585: u64 = v4581.wrapping_add(v4584);
    let mut v4586: u64 = temari_payload_read_sized::<2>(ctx, v4585);
    let mut v4587: u32 = v4586 as u32;
    let mut v4588: u32 = v4587 << 1 as u64;
    let mut v4589: u32 = v4588.wrapping_add(3692u32);
    let mut v4590: u32 = v4589 & 32302u32;
    let mut v4591: u32 = v4587.wrapping_sub(v4590);
    let mut v4592: u32 = v4591.wrapping_add(1613u32);
    let mut v4593: u32 = (v4592 as u64 >> 2 as u64)
        as u32;
    let mut v4594: u32 = v4593 & 2940u32;
    let mut v4595: u32 = v4594 ^ 540u32;
    let mut v4596: u32 = v4595 << 1 as u64;
    let mut v4597: u32 = v4596 & 40u32;
    let mut v4598: u32 = v4595.wrapping_add(1047u32);
    let mut v4599: u32 = v4598.wrapping_sub(v4597);
    let mut v4600: u32 = v4599 ^ 335u32;
    let mut v4601: u32 = v4600 << 1 as u64;
    let mut v4602: u32 = v4601 & 1328u32;
    let mut v4603: u32 = v4600.wrapping_add(17048u32);
    let mut v4604: u32 = v4603.wrapping_sub(v4602);
    let mut v4605: u32 = v4604 ^ 20120u32;
    let mut v4606: u32 = v4605 << 1 as u64;
    let mut v4607: u32 = v4606 & 2438u32;
    let mut v4608: u32 = v4605.wrapping_sub(v4607);
    let mut v4609: u32 = v4608 << 20 as u64;
    let mut v4610: u32 = v4609.wrapping_add(3425697792u32);
    let mut v4611: u32 = v4610 ^ 3425697792u32;
    let mut v4612: u32 = v4611 << 1 as u64;
    let mut v4613: u32 = v4612 & 1954545664u32;
    let mut v4614: u32 = v4611.wrapping_add(977897138u32);
    let mut v4615: u32 = v4614.wrapping_sub(v4613);
    let mut v4616: u32 = v4592 & 65535u32;
    let mut v4617: u32 = v4616 ^ 4930u32;
    let mut v4618: u32 = (if 20 as u64
        & 31 as u64 == 0 as u64
    {
        v4617 as u64
    } else {
        (v4617 as u64)
            << (20 as u64 & 31 as u64)
            | v4617 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        20 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4619: u64 = temari_payload_read_sized::<8>(ctx, (*s).v687);
    let mut v4620: u32 = v4619 as u32;
    let mut v4621: u32 = v4620 ^ 129u32;
    let mut v4622: u32 = v4621 << 1 as u64;
    let mut v4623: u32 = v4622 & 4294967246u32;
    let mut v4624: u32 = v4621.wrapping_add(975110119u32);
    let mut v4625: u32 = v4624.wrapping_sub(v4623);
    let mut v4626: u32 = v4625 ^ 1516081014u32;
    let mut v4627: u32 = v4626 << 1 as u64;
    let mut v4628: u32 = v4627 & 426734u32;
    let mut v4629: u32 = v4626.wrapping_add(419643767u32);
    let mut v4630: u32 = v4629.wrapping_sub(v4628);
    let mut v4631: u32 = v4630 ^ 2034250080u32;
    let mut v4632: u64 = v4631 as u64;
    let mut v4633: u64 = v4632 << 1 as u64;
    let mut v4634: u64 = v4633.wrapping_add(v4491);
    let mut v4635: u64 = temari_payload_read_sized::<2>(ctx, v4634);
    let mut v4636: u32 = v4635 as u32;
    let mut v4637: u32 = v4636 & 65535u32;
    (*s).v4638 = (*s)
        .v6
        .wrapping_add(18446744073709551424 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v4638, v4490);
    let mut v4640: u32 = v4637 ^ 17310u32;
    let mut v4641: u32 = v4640 << 1 as u64;
    let mut v4642: u32 = v4641 & 86740u32;
    let mut v4643: u32 = v4640.wrapping_sub(v4642);
    let mut v4644: u32 = v4643.wrapping_add(1428531562u32);
    let mut v4645: u64 = temari_payload_read_sized::<4>(ctx, (*s).v933);
    let mut v4646: u32 = v4645 as u32;
    let mut v4647: u32 = v4646 ^ 242u32;
    let mut v4648: u32 = v4647 << 1 as u64;
    let mut v4649: u32 = v4648 & 4294967188u32;
    let mut v4650: u32 = v4647.wrapping_add(2323871946u32);
    let mut v4651: u32 = v4650.wrapping_sub(v4649);
    let mut v4652: u32 = v4651 ^ 260534356u32;
    let mut v4653: u32 = v4652 << 1 as u64;
    let mut v4654: u32 = v4653 & 922u32;
    let mut v4655: u32 = v4652.wrapping_add(2684576205u32);
    let mut v4656: u32 = v4655.wrapping_sub(v4654);
    let mut v4657: u32 = v4644 ^ 2866435733u32;
    let mut v4658: u32 = v4657 << 1 as u64;
    let mut v4659: u32 = v4658.wrapping_add(2u32);
    let mut v4660: u32 = v4659 & 2303289760u32;
    let mut v4661: u32 = v4657.wrapping_add(1151644881u32);
    let mut v4662: u32 = v4661.wrapping_sub(v4660);
    let mut v4663: u32 = v4644 ^ 2866459090u32;
    let mut v4664: u32 = v4663 << 1 as u64;
    let mut v4665: u32 = v4664.wrapping_add(118416u32);
    let mut v4666: u32 = v4665 & 1087160846u32;
    let mut v4667: u32 = v4663.wrapping_add(543639631u32);
    let mut v4668: u32 = v4667.wrapping_sub(v4666);
    let mut v4669: u32 = v4668 ^ v4662;
    let mut v4670: u32 = v4669 ^ v4644;
    let mut v4671: u32 = v4670 ^ 837254333u32;
    let mut v4672: u32 = v4671 << 1 as u64;
    let mut v4673: u32 = v4672.wrapping_add(118414u32);
    let mut v4674: u32 = v4673 & 1890736830u32;
    let mut v4675: u32 = v4671.wrapping_add(945427622u32);
    let mut v4676: u32 = v4675.wrapping_sub(v4674);
    let mut v4677: u32 = v4656 ^ 621242708u32;
    let mut v4678: u64 = v4677 as u64;
    let mut v4679: u64 = v4399
        .wrapping_add(18446702343807303680 as u64);
    let mut v4680: u64 = (v4679 as i64 >> 29 as u64)
        as u64;
    let mut v4681: u64 = v4680.wrapping_add((*s).v34);
    let mut v4682: u64 = temari_payload_read_sized::<8>(ctx, v4681);
    temari_payload_write_sized::<8>(ctx, (*s).v3364, v4682);
    let mut v4684: u64 = v4682
        .wrapping_add(18446744071680014685 as u64);
    let mut v4685: u64 = v4678 << 1 as u64;
    let mut v4686: u64 = v4684.wrapping_add(v4685);
    let mut v4687: u64 = temari_payload_read_sized::<2>(ctx, v4686);
    let mut v4688: u32 = v4687 as u32;
    let mut v4689: u32 = v4688 & 65535u32;
    let mut v4690: u32 = (v4688 as u64 >> 8 as u64)
        as u32;
    let mut v4691: u32 = v4690 & 255u32;
    let mut v4692: u32 = v4691 ^ 219u32;
    let mut v4693: u32 = v4692 << 1 as u64;
    let mut v4694: u32 = v4693 & 352u32;
    let mut v4695: u32 = v4692.wrapping_add(740590000u32);
    let mut v4696: u32 = v4695.wrapping_sub(v4694);
    let mut v4697: u32 = v4689 ^ 56191u32;
    let mut v4698: u32 = v4697 << 1 as u64;
    let mut v4699: u32 = v4698 & 122u32;
    let mut v4700: u32 = v4697.wrapping_sub(v4699);
    let mut v4701: u32 = v4700 << 24 as u64;
    let mut v4702: u32 = v4701.wrapping_add(3170893824u32);
    let mut v4703: u32 = v4702 ^ 3170893824u32;
    let mut v4704: u32 = v4703 << 1 as u64;
    let mut v4705: u32 = v4704 & 268435456u32;
    let mut v4706: u32 = v4703.wrapping_add(147328384u32);
    let mut v4707: u32 = v4706.wrapping_sub(v4705);
    let mut v4708: u32 = v4486 ^ 61438u32;
    let mut v4709: u32 = v4486 << 1 as u64;
    let mut v4710: u32 = v4709 & 38908u32;
    let mut v4711: u32 = v4710.wrapping_add(v4708);
    (*s).v4712 = (*s)
        .v6
        .wrapping_add(18446744073709551376 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v4712, v4507);
    let mut v4714: u32 = v4711.wrapping_add(4098u32);
    let mut v4715: u32 = v4714 ^ 64848u32;
    let mut v4716: u32 = v4345 << 1 as u64;
    let mut v4717: u32 = v4716 ^ 276u32;
    let mut v4718: u64 = v4717 as u64;
    let mut v4719: u64 = v4509.wrapping_add(v4718);
    let mut v4720: u64 = temari_payload_read_sized::<2>(ctx, v4719);
    let mut v4721: u32 = v4711 << 1 as u64;
    let mut v4722: u32 = v4721.wrapping_add(4u32);
    let mut v4723: u32 = v4722 & 1374u32;
    let mut v4724: u32 = v4720 as u32;
    let mut v4725: u32 = v4715.wrapping_add(v4724);
    let mut v4726: u32 = v4725.wrapping_sub(v4723);
    let mut v4727: u32 = v4726.wrapping_add(36044u32);
    let mut v4728: u32 = (v4727 as u64 >> 1 as u64)
        as u32;
    let mut v4729: u32 = v4728 & 32767u32;
    let mut v4730: u32 = v4727 & 42692u32;
    let mut v4731: u32 = v4729.wrapping_sub(v4730);
    let mut v4732: u32 = v4731.wrapping_add(21346u32);
    let mut v4733: u32 = v4732 & 65535u32;
    let mut v4734: u32 = v4733 ^ 21346u32;
    let mut v4735: u32 = v4734 << 1 as u64;
    let mut v4736: u32 = v4735 & 23120u32;
    let mut v4737: u32 = v4734.wrapping_add(2083990824u32);
    let mut v4738: u32 = v4737.wrapping_sub(v4736);
    let mut v4739: u32 = v4725 << 31 as u64;
    let mut v4740: u32 = v4738 | v4739;
    let mut v4741: u32 = v4740 ^ 2083990824u32;
    let mut v4742: u32 = v4741 << 1 as u64;
    let mut v4743: u32 = v4742 & 93050808u32;
    let mut v4744: u32 = v4741.wrapping_add(583396316u32);
    let mut v4745: u32 = v4744.wrapping_sub(v4743);
    let mut v4746: u32 = v4707 ^ 147328384u32;
    let mut v4747: u32 = v4696 ^ 740590000u32;
    let mut v4748: u32 = v4746 | v4747;
    let mut v4749: u32 = v4748 << 1 as u64;
    let mut v4750: u32 = v4749 & 3086349900u32;
    let mut v4751: u32 = v4748.wrapping_sub(v4750);
    let mut v4752: u32 = v4751.wrapping_add(1543174950u32);
    let mut v4753: u64 = v4752 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v687, v4753);
    let mut v4755: u64 = temari_payload_read_sized::<4>(ctx, (*s).v4572);
    let mut v4756: u32 = v4755 as u32;
    let mut v4757: u32 = v4676 ^ v4756;
    let mut v4758: u32 = v4618 ^ v4615;
    let mut v4759: u32 = v4758 ^ 2664524294u32;
    let mut v4760: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v4759 as u64
    } else {
        (v4759 as u64)
            << (12 as u64 & 31 as u64)
            | v4759 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4761: u32 = v4760 ^ 2395687497u32;
    let mut v4762: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4761 as u64
    } else {
        (v4761 as u64)
            << (8 as u64 & 31 as u64)
            | v4761 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4763: u32 = v4757 ^ v4762;
    let mut v4764: u32 = v4763 ^ v4752;
    let mut v4765: u64 = v4764 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v900, v4765);
    let mut v4767: u32 = v4745 ^ 2730868305u32;
    let mut v4768: u32 = (if 1 as u64
        & 31 as u64 == 0 as u64
    {
        v4767 as u64
    } else {
        (v4767 as u64)
            << (1 as u64 & 31 as u64)
            | v4767 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        1 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4769: u32 = v4768 << 6 as u64;
    let mut v4770: u32 = v4768 << 7 as u64;
    let mut v4771: u32 = v4770 & 4147262848u32;
    let mut v4772: u64 = temari_payload_read_sized::<1>(ctx, (*s).v4455);
    let mut v4773: u32 = v4772 as u32;
    let mut v4774: u32 = v4773 & 255u32;
    let mut v4775: u32 = v4774 ^ 95u32;
    let mut v4776: u32 = v4775 << 1 as u64;
    let mut v4777: u32 = v4776 & 506u32;
    let mut v4778: u32 = v4775.wrapping_add(136025853u32);
    let mut v4779: u32 = v4778.wrapping_sub(v4777);
    let mut v4780: u32 = v4779 ^ 279676669u32;
    let mut v4781: u32 = v4780 << 1 as u64;
    let mut v4782: u32 = v4781 & 557844460u32;
    let mut v4783: u32 = v4780.wrapping_add(1944118262u32);
    let mut v4784: u32 = v4783.wrapping_sub(v4782);
    let mut v4785: u32 = v4784 ^ 1800467248u32;
    let mut v4786: u64 = v4785 as u64;
    let mut v4787: u64 = v4786 << 1 as u64;
    let mut v4788: u64 = v4787.wrapping_add(v4509);
    let mut v4789: u64 = temari_payload_read_sized::<2>(ctx, v4788);
    let mut v4790: u64 = temari_payload_read_sized::<8>(ctx, (*s).v761);
    let mut v4791: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v4792: u64 = v4791 << 1 as u64;
    let mut v4793: u64 = v4792.wrapping_add(v4491);
    let mut v4794: u64 = temari_payload_read_sized::<2>(ctx, v4793);
    let mut v4795: u64 = v4794 & (65535 as u64);
    let mut v4796: u64 = temari_payload_read_sized::<8>(ctx, (*s).v897);
    let mut v4797: u64 = v4795 ^ (17310 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v761, v4797);
    let mut v4799: u32 = v4769.wrapping_add(2073631454u32);
    let mut v4800: u32 = v4799.wrapping_sub(v4771);
    let mut v4801: u32 = v4800 ^ 674220226u32;
    let mut v4802: u64 = temari_payload_read_sized::<4>(ctx, (*s).v693);
    let mut v4803: u64 = v4802 >> 8 as u64;
    let mut v4804: u64 = v4803 & (255 as u64);
    let mut v4805: u64 = v4804 ^ (72 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v4455, v4805);
    let mut v4807: u32 = (if 10 as u64
        & 31 as u64 == 0 as u64
    {
        v4801 as u64
    } else {
        (v4801 as u64)
            << (10 as u64 & 31 as u64)
            | v4801 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        10 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4808: u64 = v4807 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v38, v4808);
    let mut v4810: u32 = v4391 ^ 3384773618u32;
    let mut v4811: u64 = v4810 as u64;
    let mut v4812: u64 = v4811
        .wrapping_mul(3384436641 as u64);
    let mut v4813: u64 = v4812 >> 62 as u64;
    let mut v4814: u32 = v4813 as u32;
    let mut v4815: u32 = v4814.wrapping_mul(2932351739u32);
    let mut v4816: u32 = v4815.wrapping_add(v4810);
    let mut v4817: u32 = v4816 << 1 as u64;
    let mut v4818: u32 = v4817 & 1195884324u32;
    let mut v4819: u32 = v4816 ^ 2745425810u32;
    let mut v4820: u32 = v4818.wrapping_add(v4819);
    let mut v4821: u8 = ((v4820
        == 2745425810 as u64 as u32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v4822: u32 = v4816 ^ 3922721782u32;
    let mut v4823: u32 = v4822.wrapping_add(372245514u32);
    let mut v4824: u32 = v4817 & 3550476268u32;
    let mut v4825: u32 = v4823.wrapping_add(v4824);
    let mut v4826: u32 = (if v4821 as i32 != 0 {
        v4825 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v4827: u32 = v4810.wrapping_sub(v4826);
    let mut v4828: u32 = v4827 << 1 as u64;
    let mut v4829: u32 = v4827 ^ 127u32;
    let mut v4830: u32 = v4828.wrapping_add(v4829);
    let mut v4831: u32 = v4830.wrapping_add(129u32);
    let mut v4832: u32 = v4831 & 255u32;
    let mut v4833: u32 = v4830 << 1 as u64;
    let mut v4834: u32 = v4833.wrapping_add(258u32);
    let mut v4835: u32 = v4834 & 440u32;
    let mut v4836: u32 = v4832.wrapping_add(1391156188u32);
    let mut v4837: u32 = v4836.wrapping_sub(v4835);
    let mut v4838: u32 = v4774 ^ 119u32;
    let mut v4839: u32 = v4838 << 1 as u64;
    let mut v4840: u32 = v4839 & 286u32;
    let mut v4841: u32 = v4838.wrapping_add(3936143u32);
    let mut v4842: u32 = v4841.wrapping_sub(v4840);
    let mut v4843: u32 = v4842 ^ 1892614u32;
    let mut v4844: u32 = v4843 << 1 as u64;
    let mut v4845: u32 = v4844 & 4800470u32;
    let mut v4846: u32 = v4843.wrapping_sub(v4845);
    let mut v4847: u32 = v4846.wrapping_add(1845272555u32);
    let mut v4848: u32 = v4847 ^ 1843163531u32;
    let mut v4849: u32 = v4847 ^ 1843145496u32;
    let mut v4850: u32 = v4848.wrapping_add(v4849);
    let mut v4851: u32 = v4850 ^ 57343u32;
    let mut v4852: u32 = v4850 << 1 as u64;
    let mut v4853: u32 = v4852 & 49150u32;
    let mut v4854: u32 = v4853.wrapping_add(v4851);
    let mut v4855: u32 = v4854.wrapping_add(8193u32);
    let mut v4856: u32 = v4855 ^ 8233u32;
    let mut v4857: u32 = v4789 as u32;
    let mut v4858: u32 = v4856.wrapping_add(v4857);
    let mut v4859: u32 = v4858 & 65535u32;
    let mut v4860: u32 = v4855 & 4294901760u32;
    let mut v4861: u32 = v4859 | v4860;
    let mut v4862: u32 = v4854 << 1 as u64;
    let mut v4863: u32 = v4862.wrapping_add(16386u32);
    let mut v4864: u32 = v4863 & 2147467180u32;
    let mut v4865: u32 = v4861.wrapping_sub(v4864);
    let mut v4866: u32 = v4865 << 1 as u64;
    let mut v4867: u32 = v4866.wrapping_add(54246u32);
    let mut v4868: u32 = v4867 & 39326u32;
    let mut v4869: u32 = v4865.wrapping_add(46786u32);
    let mut v4870: u32 = v4869.wrapping_sub(v4868);
    let mut v4871: u32 = v4870 & 65535u32;
    let mut v4872: u32 = v4871 ^ 59348u32;
    let mut v4873: u32 = v4872 << 1 as u64;
    let mut v4874: u32 = v4873 & 63830u32;
    let mut v4875: u32 = v4872.wrapping_sub(v4874);
    let mut v4876: u32 = v4875 << 8 as u64;
    let mut v4877: u32 = v4876.wrapping_add(1367124736u32);
    let mut v4878: u32 = v4877 ^ 1367124736u32;
    let mut v4879: u32 = v4878 << 1 as u64;
    let mut v4880: u32 = v4879 & 649765376u32;
    let mut v4881: u64 = temari_payload_read_sized::<1>(ctx, (*s).v849);
    let mut v4882: u32 = v4881 as u32;
    let mut v4883: u32 = v4882 & 255u32;
    let mut v4884: u32 = v4883 ^ 61u32;
    let mut v4885: u32 = v4884 << 1 as u64;
    let mut v4886: u32 = v4885 & 112u32;
    let mut v4887: u32 = v4884.wrapping_add(26758456u32);
    let mut v4888: u32 = v4887.wrapping_sub(v4886);
    let mut v4889: u32 = v4888 ^ 8703353u32;
    let mut v4890: u32 = v4889 << 1 as u64;
    let mut v4891: u32 = v4890 & 37228494u32;
    let mut v4892: u32 = v4889.wrapping_add(635330535u32);
    let mut v4893: u32 = v4892.wrapping_sub(v4891);
    let mut v4894: u32 = v4893 ^ 616750944u32;
    let mut v4895: u64 = v4894 as u64;
    let mut v4896: u64 = temari_payload_read_sized::<8>(ctx, (*s).v4712);
    let mut v4897: u64 = v4896
        .wrapping_add(18446744072457314665 as u64);
    let mut v4898: u64 = v4895 << 1 as u64;
    let mut v4899: u64 = v4897.wrapping_add(v4898);
    let mut v4900: u64 = temari_payload_read_sized::<2>(ctx, v4899);
    let mut v4901: u64 = temari_payload_read_sized::<8>(ctx, (*s).v775);
    let mut v4902: u32 = v4901 as u32;
    let mut v4903: u32 = v4442 << 1 as u64;
    let mut v4904: u32 = v4902.wrapping_sub(v4903);
    let mut v4905: u32 = v4904.wrapping_add(1115894280u32);
    let mut v4906: u64 = v4905 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v849, v4906);
    let mut v4908: u64 = temari_payload_read_sized::<8>(ctx, (*s).v897);
    let mut v4909: u64 = temari_payload_read_sized::<8>(ctx, (*s).v761);
    let mut v4910: u32 = v4878.wrapping_add(324882885u32);
    let mut v4911: u32 = v4910.wrapping_sub(v4880);
    let mut v4912: u64 = temari_payload_read_sized::<8>(ctx, (*s).v928);
    let mut v4913: u32 = v4912 as u32;
    let mut v4914: u64 = temari_payload_read_sized::<4>(ctx, (*s).v923);
    let mut v4915: u32 = v4914 as u32;
    let mut v4916: u32 = v4790 as u32;
    let mut v4917: u32 = (v4916 as u64 >> 23 as u64)
        as u32;
    let mut v4918: u32 = v4917 & 16u32;
    let mut v4919: u32 = v4918.wrapping_add(v4913);
    let mut v4920: u32 = v4919.wrapping_add(v4915);
    let mut v4921: u32 = v4920 << 1 as u64;
    let mut v4922: u32 = v4921.wrapping_add(151027826u32);
    let mut v4923: u32 = v4922 & 3488287288u32;
    let mut v4924: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3364);
    let mut v4925: u64 = temari_payload_read_sized::<8>(ctx, (*s).v4455);
    let mut v4926: u64 = v4924
        .wrapping_add(18446744071680014685 as u64);
    let mut v4927: u64 = v4925 << 1 as u64;
    let mut v4928: u64 = v4927.wrapping_add(v4926);
    let mut v4929: u64 = temari_payload_read_sized::<2>(ctx, v4928);
    let mut v4930: u64 = v4929 & (65535 as u64);
    let mut v4931: u64 = v4930 ^ (31896 as u64);
    let mut v4932: u64 = v4931 << 1 as u64;
    let mut v4933: u64 = v4932 & (79860 as u64);
    let mut v4934: u64 = v4931.wrapping_sub(v4933);
    let mut v4935: u32 = v4934 as u32;
    let mut v4936: u32 = v4935.wrapping_add(333356026u32);
    let mut v4937: u32 = v4837 << 1 as u64;
    let mut v4938: u32 = v4937 ^ 2782311976u32;
    let mut v4939: u64 = v4938 as u64;
    let mut v4940: u64 = v4926.wrapping_add(v4939);
    let mut v4941: u64 = temari_payload_read_sized::<2>(ctx, v4940);
    let mut v4942: u32 = v4941 as u32;
    let mut v4943: u32 = v4942 & 65535u32;
    let mut v4944: u32 = v4943 ^ 56191u32;
    let mut v4945: u32 = v4944 << 1 as u64;
    let mut v4946: u32 = v4945 & 126u32;
    let mut v4947: u32 = v4944.wrapping_sub(v4946);
    let mut v4948: u32 = v4947 << 24 as u64;
    let mut v4949: u32 = v4948.wrapping_add(1056964608u32);
    let mut v4950: u32 = v4949 ^ 1056964608u32;
    let mut v4951: u32 = v4950 << 1 as u64;
    let mut v4952: u32 = v4951 & 3590324224u32;
    let mut v4953: u32 = v4950.wrapping_add(1798977372u32);
    let mut v4954: u32 = v4953.wrapping_sub(v4952);
    let mut v4955: u32 = (v4942 as u64 >> 8 as u64)
        as u32;
    let mut v4956: u32 = v4955 & 255u32;
    let mut v4957: u32 = v4956 ^ 219u32;
    let mut v4958: u32 = v4957 << 1 as u64;
    let mut v4959: u32 = v4958 & 106u32;
    let mut v4960: u32 = v4957.wrapping_add(118588981u32);
    let mut v4961: u32 = v4960.wrapping_sub(v4959);
    let mut v4962: u32 = v4920.wrapping_add(1819657557u32);
    let mut v4963: u32 = v4962.wrapping_sub(v4923);
    let mut v4964: u32 = v4963 ^ 1744143836u32;
    let mut v4965: u64 = v4964 as u64;
    let mut v4966: u64 = v4965 << 1 as u64;
    let mut v4967: u64 = v4966.wrapping_add(v4926);
    let mut v4968: u64 = temari_payload_read_sized::<2>(ctx, v4967);
    let mut v4969: u32 = v4954 ^ 1798977372u32;
    let mut v4970: u32 = v4961 ^ 118588981u32;
    let mut v4971: u32 = v4969 | v4970;
    let mut v4972: u32 = v4971 << 1 as u64;
    let mut v4973: u32 = v4972 & 525609764u32;
    let mut v4974: u32 = v4971.wrapping_add(262804882u32);
    let mut v4975: u32 = v4974.wrapping_sub(v4973);
    let mut v4976: u64 = temari_payload_read_sized::<4>(ctx, (*s).v796);
    let mut v4977: u64 = temari_payload_read_sized::<1>(ctx, (*s).v693);
    let mut v4978: u64 = temari_payload_read_sized::<4>(ctx, (*s).v687);
    let mut v4979: u32 = v4909 as u32;
    let mut v4980: u32 = v4797 as u32;
    let mut v4981: u32 = v4980 << 1 as u64;
    let mut v4982: u32 = v4981 & 78470u32;
    let mut v4983: u32 = v4979.wrapping_sub(v4982);
    let mut v4984: u32 = v4983.wrapping_add(1809488195u32);
    let mut v4985: u64 = v4796 << 1 as u64;
    let mut v4986: u64 = v4985 & (2969513380 as u64);
    let mut v4987: u64 = v4908.wrapping_sub(v4986);
    let mut v4988: u32 = v4987 as u32;
    let mut v4989: u32 = v4988.wrapping_add(1484756690u32);
    let mut v4990: u32 = v4494 as u32;
    let mut v4991: u32 = v4990 & 65535u32;
    let mut v4992: u32 = v4991 ^ 15101u32;
    let mut v4993: u32 = v4992 << 1 as u64;
    let mut v4994: u32 = v4993 & 104678u32;
    let mut v4995: u32 = v4992.wrapping_sub(v4994);
    let mut v4996: u32 = v4995 << 8 as u64;
    let mut v4997: u32 = v4996.wrapping_add(3503059712u32);
    let mut v4998: u32 = v4997 ^ 3503059712u32;
    let mut v4999: u32 = v4998.wrapping_add(1181378716u32);
    let mut v5000: u32 = v4998 << 1 as u64;
    let mut v5001: u32 = v5000 & 215273472u32;
    let mut v5002: u32 = v4999.wrapping_sub(v5001);
    let mut v5003: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v5004: u64 = v5003
        .wrapping_add(18446744072321576466 as u64);
    let mut v5005: u64 = v4977 << 1 as u64;
    let mut v5006: u64 = v5005 & (510 as u64);
    let mut v5007: u64 = v5006 ^ (502 as u64);
    let mut v5008: u64 = v5004.wrapping_add(v5007);
    let mut v5009: u64 = temari_payload_read_sized::<2>(ctx, v5008);
    let mut v5010: u32 = v5009 as u32;
    let mut v5011: u32 = v5010.wrapping_add(50998u32);
    let mut v5012: u32 = v5011 & 65535u32;
    let mut v5013: u32 = v5012 << 1 as u64;
    let mut v5014: u32 = v5013 & 66570u32;
    let mut v5015: u32 = v5012.wrapping_add(837648901u32);
    let mut v5016: u32 = v5015.wrapping_sub(v5014);
    let mut v5017: u64 = temari_payload_read_sized::<8>(ctx, (*s).v4638);
    let mut v5018: u64 = v4976 >> 7 as u64;
    let mut v5019: u64 = v5018 & (510 as u64);
    let mut v5020: u64 = v5019 ^ (482 as u64);
    let mut v5021: u64 = v5020
        .wrapping_add(18446744072626924769 as u64);
    let mut v5022: u64 = v5021.wrapping_add(v5017);
    let mut v5023: u64 = temari_payload_read_sized::<2>(ctx, v5022);
    let mut v5024: u32 = v5010.wrapping_add(1846u32);
    let mut v5025: u32 = v5024 & 11762u32;
    let mut v5026: u32 = v5010 << 1 as u64;
    let mut v5027: u32 = v5026.wrapping_add(3692u32);
    let mut v5028: u32 = v5027 & 21220u32;
    let mut v5029: u32 = v5025.wrapping_add(26995u32);
    let mut v5030: u32 = v5029.wrapping_sub(v5028);
    let mut v5031: u32 = v5030 & 65534u32;
    let mut v5032: u32 = v5031 ^ 26994u32;
    let mut v5033: u32 = v5032 << 1 as u64;
    let mut v5034: u32 = v5033 & 74396u32;
    let mut v5035: u32 = v5032.wrapping_add(1146130767u32);
    let mut v5036: u32 = v5035.wrapping_sub(v5034);
    let mut v5037: u32 = v5036 ^ 1146130767u32;
    let mut v5038: u64 = v5037 as u64;
    let mut v5039: u64 = temari_payload_read_sized::<4>(ctx, (*s).v933);
    let mut v5040: u64 = v5039 & (2 as u64);
    let mut v5041: u64 = v5038 >> v5040;
    let mut v5042: u64 = v5041 << 1 as u64;
    let mut v5043: u64 = v5042 & (3779276154 as u64);
    let mut v5044: u64 = v5041
        .wrapping_add(1889638077 as u64);
    let mut v5045: u64 = v5044.wrapping_sub(v5043);
    let mut v5046: u64 = v5045 ^ (1889638077 as u64);
    let mut v5047: u64 = v5040 ^ (2 as u64);
    let mut v5048: u64 = v5046 >> v5047;
    let mut v5049: u32 = v5048 as u32;
    let mut v5050: u32 = v5049 << 1 as u64;
    let mut v5051: u32 = v5050 & 2056619690u32;
    let mut v5052: u32 = v5049.wrapping_add(2102051669u32);
    let mut v5053: u32 = v5052.wrapping_sub(v5051);
    let mut v5054: u64 = temari_payload_read_sized::<4>(ctx, (*s).v849);
    let mut v5055: u32 = v5054 as u32;
    let mut v5056: u32 = v4989 ^ v5002;
    let mut v5057: u32 = v5056 ^ v4984;
    let mut v5058: u32 = v5057 ^ v5055;
    let mut v5059: u32 = v5016 ^ v5053;
    let mut v5060: u32 = v5059 ^ 1286040837u32;
    let mut v5061: u64 = temari_payload_read_sized::<4>(ctx, (*s).v900);
    let mut v5062: u32 = v5061 as u32;
    let mut v5063: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5060 as u64
    } else {
        (v5060 as u64)
            << (24 as u64 & 31 as u64)
            | v5060 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5064: u64 = v5063 as u64;
    (*s).v5065 = (*s)
        .v6
        .wrapping_add(18446744073709550768 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5065, v5064);
    let mut v5067: u64 = temari_payload_read_sized::<4>(ctx, (*s).v38);
    let mut v5068: u64 = v5023 & (65535 as u64);
    let mut v5069: u64 = v5068 ^ (17310 as u64);
    let mut v5070: u64 = v5069 << 1 as u64;
    let mut v5071: u64 = v5070 & (123770 as u64);
    let mut v5072: u64 = v5069.wrapping_sub(v5071);
    let mut v5073: u32 = v5072 as u32;
    let mut v5074: u32 = v5073.wrapping_add(671019453u32);
    let mut v5075: u32 = v4968 as u32;
    let mut v5076: u32 = v5075 & 65535u32;
    let mut v5077: u32 = v5076 ^ 56191u32;
    let mut v5078: u32 = v5077 << 1 as u64;
    let mut v5079: u32 = v5078 & 4080u32;
    let mut v5080: u32 = v5077.wrapping_sub(v5079);
    let mut v5081: u32 = v5080 << 16 as u64;
    let mut v5082: u32 = v5081.wrapping_add(133693440u32);
    let mut v5083: u32 = v5082 ^ 133693440u32;
    let mut v5084: u32 = v5083 << 1 as u64;
    let mut v5085: u32 = v5084 & 1041367040u32;
    let mut v5086: u32 = v5083.wrapping_sub(v5085);
    let mut v5087: u32 = v5086.wrapping_add(520689760u32);
    let mut v5088: u32 = v5087 ^ 520689760u32;
    let mut v5089: u32 = v4883 ^ 217u32;
    let mut v5090: u32 = v5089 << 1 as u64;
    let mut v5091: u32 = v5090 & 142u32;
    let mut v5092: u32 = v5089.wrapping_add(27108679u32);
    let mut v5093: u32 = v5092.wrapping_sub(v5091);
    let mut v5094: u32 = v5093 ^ 14546243u32;
    let mut v5095: u32 = v5094 << 1 as u64;
    let mut v5096: u32 = v5095 & 8399478u32;
    let mut v5097: u32 = v5094.wrapping_sub(v5096);
    let mut v5098: u32 = v5097.wrapping_add(880186683u32);
    let mut v5099: u32 = v5098 ^ 892772233u32;
    let mut v5100: u32 = v5098 ^ 892781850u32;
    let mut v5101: u32 = v5099.wrapping_add(v5100);
    let mut v5102: u32 = v5101 ^ 32733u32;
    let mut v5103: u32 = v5101 << 1 as u64;
    let mut v5104: u32 = v5103 & 65466u32;
    let mut v5105: u32 = v5104.wrapping_add(v5102);
    let mut v5106: u64 = v5105 as u64;
    let mut v5107: u64 = v5106
        .wrapping_add(32803 as u64);
    let mut v5108: u64 = v5107 ^ (54329 as u64);
    let mut v5109: u64 = v5108.wrapping_add(v4900);
    let mut v5110: u32 = v5109 as u32;
    let mut v5111: u32 = v5110 & 65535u32;
    let mut v5112: u32 = v5105 << 1 as u64;
    let mut v5113: u32 = v5112.wrapping_add(70u32);
    let mut v5114: u32 = v5113 & 22412u32;
    let mut v5115: u32 = v5111.wrapping_sub(v5114);
    let mut v5116: u32 = v5115 << 1 as u64;
    let mut v5117: u32 = v5116.wrapping_add(966u32);
    let mut v5118: u32 = v5117 & 1854u32;
    let mut v5119: u32 = v5115.wrapping_add(47490u32);
    let mut v5120: u32 = v5119.wrapping_sub(v5118);
    let mut v5121: u32 = v5120 & 65535u32;
    let mut v5122: u32 = v5121 ^ 43140u32;
    let mut v5123: u32 = v5122 << 1 as u64;
    let mut v5124: u32 = v5123 & 65074u32;
    let mut v5125: u32 = v5122.wrapping_sub(v5124);
    let mut v5126: u32 = v5125 << 8 as u64;
    let mut v5127: u32 = v5126.wrapping_add(4085192960u32);
    let mut v5128: u32 = v5127 ^ 4085192960u32;
    let mut v5129: u32 = v5128 << 1 as u64;
    let mut v5130: u32 = v5129 & 677940224u32;
    let mut v5131: u32 = v5128.wrapping_sub(v5130);
    let mut v5132: u32 = v5131.wrapping_add(1412712012u32);
    let mut v5133: u32 = v5132 ^ 1412712012u32;
    let mut v5134: u32 = v5133 | v5088;
    let mut v5135: u32 = v5134 << 1 as u64;
    let mut v5136: u32 = v5135 & 341973998u32;
    let mut v5137: u32 = v5134.wrapping_add(170986999u32);
    let mut v5138: u32 = v5137.wrapping_sub(v5136);
    let mut v5139: u64 = v4978 & (4294967295 as u64);
    let mut v5140: u8 = ((v5139
        == (1543174950 as u64)) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v5141: u32 = v5087 ^ v5132;
    let mut v5142: u32 = v5141 ^ 2882255283u32;
    let mut v5143: u32 = if v5140 as i32 != 0 {
        v5087
    } else {
        v5142
    };
    let mut v5144: u32 = v5143 ^ 520689760u32;
    let mut v5145: u32 = v5144 & v5133;
    let mut v5146: u32 = v5145 << 1 as u64;
    let mut v5147: u32 = v5146 & 537836612u32;
    let mut v5148: u32 = v5145.wrapping_add(1342660130u32);
    let mut v5149: u32 = v5148.wrapping_sub(v5147);
    let mut v5150: u32 = v5074 ^ v5138;
    let mut v5151: u32 = v5150 ^ v5149;
    let mut v5152: u32 = v5151 ^ v5058;
    let mut v5153: u32 = v5152 ^ v5063;
    let mut v5154: u32 = v5153 ^ v5062;
    let mut v5155: u32 = v5154 ^ 1036624322u32;
    let mut v5156: u32 = v5155.wrapping_add(1u32);
    let mut v5157: u32 = v5156 << 1 as u64;
    let mut v5158: u32 = v5157 & 4255610718u32;
    let mut v5159: u32 = v5156 ^ 4275289007u32;
    let mut v5160: u32 = v5153 ^ 882417750u32;
    let mut v5161: u32 = v5159.wrapping_add(v5160);
    let mut v5162: u32 = v5161.wrapping_add(v5158);
    let mut v5163: u32 = v5162 << 1 as u64;
    let mut v5164: u32 = v5163.wrapping_add(39356578u32);
    let mut v5165: u32 = v5164 & 3377297484u32;
    let mut v5166: u32 = v5162.wrapping_add(1708327031u32);
    let mut v5167: u32 = v5166.wrapping_sub(v5165);
    let mut v5168: u64 = v5061 & (4294967295 as u64);
    let mut v5169: u64 = v5168 ^ (156303764 as u64);
    let mut v5170: u64 = v5169 << 1 as u64;
    let mut v5171: u64 = v5170
        .wrapping_add(2 as u64);
    let mut v5172: u64 = v5171 & (2545183164 as u64);
    let mut v5173: u64 = v5169.wrapping_sub(v5172);
    let mut v5174: u32 = v5173 as u32;
    let mut v5175: u32 = v5174.wrapping_add(1272591583u32);
    let mut v5176: u32 = v5175 ^ v5167;
    let mut v5177: u32 = v5176 ^ 796690680u32;
    let mut v5178: u32 = (if 4 as u64
        & 31 as u64 == 0 as u64
    {
        v5177 as u64
    } else {
        (v5177 as u64)
            << (4 as u64 & 31 as u64)
            | v5177 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        4 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5179: u64 = v5061 << 32 as u64;
    let mut v5180: u64 = v5061 & (4026531840 as u64);
    let mut v5181: u64 = v5179 | v5180;
    let mut v5182: u64 = v5181 >> 28 as u64;
    let mut v5183: u32 = v5182 as u32;
    let mut v5184: u32 = v5178 ^ v5183;
    let mut v5185: u32 = v5184 ^ 865517402u32;
    let mut v5186: u32 = (if 28 as u64
        & 31 as u64 == 0 as u64
    {
        v5185 as u64
    } else {
        (v5185 as u64)
            << (28 as u64 & 31 as u64)
            | v5185 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        28 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5187: u32 = v5186 ^ 1435997598u32;
    let mut v5188: u32 = v5187.wrapping_add(v5160);
    let mut v5189: u32 = v5188 << 1 as u64;
    let mut v5190: u32 = v5189 & 1449200024u32;
    let mut v5191: u32 = v5188.wrapping_sub(v5190);
    let mut v5192: u32 = v5191.wrapping_add(724600012u32);
    let mut v5193: u32 = v5067 as u32;
    let mut v5194: u32 = v4936 ^ v5193;
    let mut v5195: u32 = v5194 ^ v4911;
    let mut v5196: u32 = v5195 ^ v4975;
    let mut v5197: u32 = v5196 ^ v5192;
    let mut v5198: u32 = v5192 ^ 724600012u32;
    let mut v5199: u32 = v5192 << 1 as u64;
    let mut v5200: u32 = v5199 & 16u32;
    let mut v5201: u32 = v5200.wrapping_add(v5198);
    let mut v5202: u32 = v5201.wrapping_add(4294967288u32);
    let mut v5203: u32 = v5201 << 1 as u64;
    let mut v5204: u32 = v5203.wrapping_add(2147483632u32);
    let mut v5205: u32 = v5204 & 1915712692u32;
    let mut v5206: u32 = v5202.wrapping_sub(v5205);
    let mut v5207: u32 = v5206.wrapping_add(957856346u32);
    let mut v5208: u64 = v5207 as u64;
    let mut v5209: u32 = v5058 ^ v5197;
    let mut v5210: u32 = v5209 ^ 2790432230u32;
    let mut v5211: u64 = v5210 as u64;
    let mut v5212: u32 = v5210 ^ v5062;
    let mut v5213: u32 = v5212 ^ v5207;
    let mut v5214: u32 = v5213 ^ 4285638157u32;
    let mut v5215: u64 = v5214 as u64;
    (*s).v5216 = (*s)
        .v6
        .wrapping_add(18446744073709551088 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5216, v5215);
    let mut v5218: u32 = v5213 ^ 1844164313u32;
    let mut v5219: u32 = v5218 << 1 as u64;
    let mut v5220: u32 = v5219.wrapping_add(2u32);
    let mut v5221: u32 = v5220 & 340338468u32;
    let mut v5222: u32 = v5218.wrapping_add(170169235u32);
    let mut v5223: u32 = v5222.wrapping_sub(v5221);
    let mut v5224: u32 = v5197 ^ 2224635036u32;
    let mut v5225: u32 = v5197 ^ v5214;
    let mut v5226: u32 = v5225 ^ 369306696u32;
    let mut v5227: u32 = v5226.wrapping_add(v5224);
    let mut v5228: u32 = v5227 << 1 as u64;
    let mut v5229: u32 = v5228.wrapping_add(2u32);
    let mut v5230: u32 = v5229 & 2176917038u32;
    let mut v5231: u32 = v5227.wrapping_add(1088458520u32);
    let mut v5232: u32 = v5231.wrapping_sub(v5230);
    let mut v5233: u32 = (v5207 as u64 >> 24 as u64)
        as u32;
    let mut v5234: u64 = v5233 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v38, v5234);
    let mut v5236: u32 = v5223 ^ v5232;
    let mut v5237: u32 = v5236 ^ v5213;
    let mut v5238: u32 = v5237 ^ 3637532067u32;
    let mut v5239: u32 = v5238.wrapping_add(v5224);
    let mut v5240: u32 = v5239 << 1 as u64;
    let mut v5241: u32 = v5240 & 744780596u32;
    let mut v5242: u32 = v5239.wrapping_sub(v5241);
    let mut v5243: u64 = temari_payload_read_sized::<8>(ctx, (*s).v790);
    let mut v5244: u64 = v5243 << 32 as u64;
    let mut v5245: u64 = v5244
        .wrapping_add(18446699968690388992 as u64);
    let mut v5246: u64 = (v5245 as i64 >> 29 as u64)
        as u64;
    let mut v5247: u64 = v5246.wrapping_add((*s).v34);
    let mut v5248: u64 = temari_payload_read_sized::<8>(ctx, v5247);
    temari_payload_write_sized::<8>(ctx, (*s).v897, v5248);
    let mut v5250: u64 = v5248
        .wrapping_add(18446744072338387142 as u64);
    let mut v5251: u32 = v5233 << 2 as u64;
    let mut v5252: u32 = v5251 ^ 124u32;
    let mut v5253: u64 = v5252 as u64;
    let mut v5254: u64 = v5250.wrapping_add(v5253);
    let mut v5255: u64 = temari_payload_read_sized::<4>(ctx, v5254);
    let mut v5256: u32 = v5255 as u32;
    let mut v5257: u64 = v5255 << 32 as u64;
    let mut v5258: u64 = (v5257 as i64 >> 32 as u64)
        as u64;
    let mut v5259: u64 = v5258 ^ (1058325080 as u64);
    let mut v5260: u64 = v5259.wrapping_mul(v5259);
    let mut v5261: u64 = v5260 << 1 as u64;
    let mut v5262: u64 = v5261 & (61604400 as u64);
    let mut v5263: u64 = v5260.wrapping_sub(v5262);
    let mut v5264: u32 = v5207 & 255u32;
    let mut v5265: u64 = v5264 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v27, v5265);
    (*s).v5267 = (*s)
        .v6
        .wrapping_add(18446744073709550528 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5267, v5208);
    let mut v5269: u32 = v5264 ^ 72u32;
    let mut v5270: u32 = v5269 << 1 as u64;
    let mut v5271: u32 = v5270 & 214u32;
    let mut v5272: u32 = v5269.wrapping_add(291657579u32);
    let mut v5273: u32 = v5272.wrapping_sub(v5271);
    let mut v5274: u64 = v5263 << 4 as u64;
    let mut v5275: u64 = v5274
        .wrapping_add(492835200 as u64);
    let mut v5276: u64 = v5275 & (4294967280 as u64);
    let mut v5277: u64 = v5276 ^ (492835200 as u64);
    let mut v5278: u64 = v5277 << 1 as u64;
    let mut v5279: u64 = v5278 & (2375867584 as u64);
    let mut v5280: u64 = v5277.wrapping_sub(v5279);
    let mut v5281: u32 = v5280 as u32;
    let mut v5282: u32 = v5281.wrapping_add(1187933798u32);
    let mut v5283: u32 = (v5207 as u64 >> 16 as u64)
        as u32;
    let mut v5284: u32 = v5283 & 255u32;
    let mut v5285: u64 = v5284 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v849, v5285);
    let mut v5287: u32 = v5284 ^ 3036379939u32;
    let mut v5288: u32 = v5283 << 1 as u64;
    let mut v5289: u32 = v5288 & 508u32;
    let mut v5290: u32 = v5289 ^ 440u32;
    let mut v5291: u32 = v5206 << 1 as u64;
    let mut v5292: u32 = v5291.wrapping_add(1915712692u32);
    let mut v5293: u32 = v5292 ^ 1606118346u32;
    let mut v5294: u32 = v5293 << 1 as u64;
    let mut v5295: u32 = v5294 & 80u32;
    let mut v5296: u32 = v5293.wrapping_sub(v5295);
    let mut v5297: u32 = v5296.wrapping_add(40u32);
    let mut v5298: u32 = v5297 & 156u32;
    let mut v5299: u32 = v5296 << 1 as u64;
    let mut v5300: u32 = v5299.wrapping_add(80u32);
    let mut v5301: u32 = v5300 & 296u32;
    let mut v5302: u32 = v5298.wrapping_sub(v5301);
    let mut v5303: u32 = v5273 ^ 1080317642u32;
    let mut v5304: u32 = v5303 << 1 as u64;
    let mut v5305: u32 = v5304 & 570440126u32;
    let mut v5306: u32 = v5303.wrapping_sub(v5305);
    let mut v5307: u32 = v5306.wrapping_add(522829023u32);
    let mut v5308: u64 = v5307 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v796, v5308);
    let mut v5310: u32 = v5307 ^ 1311751635u32;
    let mut v5311: u32 = v5310.wrapping_add(78u32);
    let mut v5312: u32 = v5311 ^ 463108751u32;
    let mut v5313: u32 = v5302.wrapping_add(v5312);
    let mut v5314: u32 = v5311 << 1 as u64;
    let mut v5315: u32 = v5314 & 926217502u32;
    let mut v5316: u32 = v5313.wrapping_add(v5315);
    let mut v5317: u32 = v5316 << 1 as u64;
    let mut v5318: u32 = v5317.wrapping_add(3368749778u32);
    let mut v5319: u32 = v5318 & 3879749830u32;
    let mut v5320: u32 = v5288 ^ 90042u32;
    let mut v5321: u32 = v5320 << 1 as u64;
    let mut v5322: u32 = v5321 & 116u32;
    let mut v5323: u32 = v5320.wrapping_sub(v5322);
    let mut v5324: u32 = v5323.wrapping_add(123u32);
    let mut v5325: u32 = v5324 & 110u32;
    let mut v5326: u32 = v5325 ^ 578869307u32;
    let mut v5327: u32 = v5323 << 1 as u64;
    let mut v5328: u32 = v5327.wrapping_add(118u32);
    let mut v5329: u32 = v5328 & 92u32;
    let mut v5330: u32 = v5329 ^ 4294967211u32;
    let mut v5331: u32 = v5287.wrapping_add(679717865u32);
    let mut v5332: u32 = v5331.wrapping_add(v5290);
    let mut v5333: u32 = v5332.wrapping_add(v5326);
    let mut v5334: u32 = v5333.wrapping_add(v5330);
    let mut v5335: u64 = v5334 as u64;
    let mut v5336: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5267);
    let mut v5337: u32 = v5336 as u32;
    let mut v5338: u32 = (v5337 as u64 >> 8 as u64)
        as u32;
    let mut v5339: u32 = v5338 & 255u32;
    let mut v5340: u64 = v5339 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v923, v5340);
    let mut v5342: u32 = v5339 ^ 202u32;
    let mut v5343: u32 = v5342 << 1 as u64;
    let mut v5344: u32 = v5343 & 344u32;
    let mut v5345: u32 = v5342.wrapping_add(1865855660u32);
    let mut v5346: u32 = v5345.wrapping_sub(v5344);
    let mut v5347: u32 = v5346 ^ 728150158u32;
    let mut v5348: u32 = v5347 << 1 as u64;
    let mut v5349: u32 = v5348 & 136315052u32;
    let mut v5350: u32 = v5347.wrapping_add(263213142u32);
    let mut v5351: u32 = v5350.wrapping_sub(v5349);
    let mut v5352: u64 = v5244
        .wrapping_add(18446701347374891008 as u64);
    let mut v5353: u64 = (v5352 as i64 >> 29 as u64)
        as u64;
    let mut v5354: u64 = v5353.wrapping_add((*s).v34);
    (*s).v5355 = temari_payload_read_sized::<8>(ctx, v5354);
    (*s).v5356 = (*s)
        .v5355
        .wrapping_add(18446744073218305093 as u64);
    let mut v5357: u64 = v5335 << 2 as u64;
    let mut v5358: u64 = v5357.wrapping_add((*s).v5356);
    let mut v5359: u64 = temari_payload_read_sized::<4>(ctx, v5358);
    let mut v5360: u32 = v5359 as u32;
    let mut v5361: u32 = v5360 << 1 as u64;
    let mut v5362: u32 = v5361 ^ 2946973482u32;
    let mut v5363: u32 = v5362 & 1331230838u32;
    let mut v5364: u32 = v5361 & 4u32;
    let mut v5365: u32 = v5363 ^ v5364;
    let mut v5366: u32 = v5362.wrapping_add(1331230835u32);
    let mut v5367: u32 = v5365 << 1 as u64;
    let mut v5368: u32 = v5366.wrapping_sub(v5367);
    let mut v5369: u32 = v5282 ^ v5256;
    let mut v5370: u32 = v5369 ^ 311711922u32;
    let mut v5371: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5370 as u64
    } else {
        (v5370 as u64)
            << (24 as u64 & 31 as u64)
            | v5370 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5372: u32 = v5351 ^ 1272992316u32;
    let mut v5373: u64 = v5372 as u64;
    let mut v5374: u64 = v5373 << 2 as u64;
    let mut v5375: u64 = v5374.wrapping_add((*s).v5356);
    let mut v5376: u64 = temari_payload_read_sized::<4>(ctx, v5375);
    let mut v5377: u32 = v5376 as u32;
    let mut v5378: u32 = v5377 << 1 as u64;
    let mut v5379: u32 = v5378 ^ 2946973482u32;
    let mut v5380: u32 = v5379 << 1 as u64;
    let mut v5381: u32 = v5380 & 2109501184u32;
    let mut v5382: u32 = v5379.wrapping_add(1054750592u32);
    let mut v5383: u32 = v5382.wrapping_sub(v5381);
    let mut v5384: u32 = v5383 ^ v5377;
    let mut v5385: u32 = v5384 ^ 2396751727u32;
    let mut v5386: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5385 as u64
    } else {
        (v5385 as u64)
            << (8 as u64 & 31 as u64)
            | v5385 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5387: u32 = v5242.wrapping_add(372390298u32);
    let mut v5388: u64 = v5387 as u64;
    (*s).v5389 = (*s)
        .v6
        .wrapping_add(18446744073709551216 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5389, v5388);
    let mut v5391: u32 = v5316.wrapping_add(1476766156u32);
    let mut v5392: u32 = v5391.wrapping_sub(v5319);
    let mut v5393: u32 = v5392 ^ 1939874905u32;
    let mut v5394: u64 = v5393 as u64;
    let mut v5395: u64 = v5244
        .wrapping_add(18446701257180577792 as u64);
    let mut v5396: u64 = (v5395 as i64 >> 29 as u64)
        as u64;
    let mut v5397: u64 = v5396.wrapping_add((*s).v34);
    let mut v5398: u64 = temari_payload_read_sized::<8>(ctx, v5397);
    let mut v5399: u32 = v5368 ^ v5360;
    let mut v5400: u32 = v5399 ^ 4284303516u32;
    let mut v5401: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5400 as u64
    } else {
        (v5400 as u64)
            << (16 as u64 & 31 as u64)
            | v5400 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5402: u64 = v5398
        .wrapping_add(18446744072237523098 as u64);
    let mut v5403: u64 = v5394 << 2 as u64;
    let mut v5404: u64 = v5403.wrapping_add(v5402);
    let mut v5405: u64 = temari_payload_read_sized::<4>(ctx, v5404);
    let mut v5406: u32 = v5405 as u32;
    let mut v5407: u32 = v5401 ^ v5406;
    let mut v5408: u32 = v5407 ^ v5386;
    let mut v5409: u32 = v5408 ^ v5371;
    let mut v5410: u32 = v5409 ^ v5387;
    let mut v5411: u32 = v5410 ^ v5392;
    let mut v5412: u64 = v5411 as u64;
    let mut v5413: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5267);
    let mut v5414: u32 = v5413 as u32;
    let mut v5415: u32 = v5414 ^ 2982456204u32;
    let mut v5416: u64 = v5415 as u64;
    (*s).v5417 = (*s)
        .v6
        .wrapping_add(18446744073709551064 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5417, v5416);
    temari_payload_write_sized::<8>(ctx, (*s).v3364, v5412);
    let mut v5420: u32 = v5213 ^ v5411;
    let mut v5421: u32 = v5420 ^ 2965516053u32;
    let mut v5422: u64 = v5421 as u64;
    (*s).v5423 = (*s)
        .v6
        .wrapping_add(18446744073709550992 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5423, v5422);
    let mut v5425: u32 = v5421 ^ v5210;
    let mut v5426: u64 = v5425 as u64;
    (*s).v5427 = (*s)
        .v6
        .wrapping_add(18446744073709550920 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5427, v5211);
    temari_payload_write_sized::<4>(ctx, (*s).v928, v5426);
    temari_payload_write_sized::<8>(ctx, (*s).v4638, v5426);
    temari_payload_write_sized::<4>(ctx, (*s).v761, v5426);
    let mut v5432: u32 = v5425 & 255u32;
    let mut v5433: u64 = v5432 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v4712, v5433);
    let mut v5435: u32 = (v5425 as u64 >> 8 as u64)
        as u32;
    let mut v5436: u32 = v5435 & 255u32;
    let mut v5437: u64 = v5436 as u64;
    (*s).v5438 = (*s)
        .v6
        .wrapping_add(18446744073709551360 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5438, v5437);
    (*s).v5440 = v5425 ^ v5415;
    let mut v5441: u64 = (*s).v5440 as u64;
    let mut v5442: u32 = ((*s).v5440 as u64 >> 8 as u64)
        as u32;
    let mut v5443: u32 = v5442 & 255u32;
    let mut v5444: u64 = v5443 as u64;
    (*s).v5445 = (*s)
        .v6
        .wrapping_add(18446744073709550560 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5445, v5444);
    let mut v5447: u32 = v5443 ^ 242u32;
    let mut v5448: u32 = v5447 << 1 as u64;
    let mut v5449: u32 = v5448 & 194u32;
    let mut v5450: u32 = v5447.wrapping_add(431937377u32);
    let mut v5451: u32 = v5450.wrapping_sub(v5449);
    let mut v5452: u32 = v5451 ^ 12245873u32;
    let mut v5453: u32 = v5452 << 1 as u64;
    let mut v5454: u32 = v5453 & 33562554u32;
    let mut v5455: u32 = v5452.wrapping_add(1740640221u32);
    let mut v5456: u32 = v5455.wrapping_sub(v5454);
    let mut v5457: u32 = ((*s).v5440 as u64 >> 24 as u64)
        as u32;
    let mut v5458: u64 = v5457 as u64;
    let mut v5459: u32 = v5457 << 1 as u64;
    (*s).v5460 = (*s)
        .v6
        .wrapping_add(18446744073709550648 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5460, v5458);
    let mut v5462: u32 = v5459 ^ 506u32;
    let mut v5463: u32 = v5462 << 1 as u64;
    let mut v5464: u32 = v5463 & 212u32;
    let mut v5465: u32 = v5462.wrapping_sub(v5464);
    let mut v5466: u32 = v5465.wrapping_add(234u32);
    let mut v5467: u32 = v5456 ^ 2126775272u32;
    let mut v5468: u64 = v5467 as u64;
    let mut v5469: u64 = v5468 << 2 as u64;
    let mut v5470: u64 = v5469.wrapping_add((*s).v5356);
    let mut v5471: u64 = temari_payload_read_sized::<4>(ctx, v5470);
    let mut v5472: u32 = v5471 as u32;
    let mut v5473: u64 = v5471 << 1 as u64;
    let mut v5474: u64 = v5473 & (4294967294 as u64);
    let mut v5475: u64 = v5474 ^ (2946973482 as u64);
    let mut v5476: u64 = v5475 << 1 as u64;
    let mut v5477: u64 = v5476 & (3172327992 as u64);
    let mut v5478: u64 = v5475.wrapping_sub(v5477);
    let mut v5479: u32 = v5478 as u32;
    let mut v5480: u32 = v5479.wrapping_add(1586163996u32);
    let mut v5481: u32 = v5457 ^ 253u32;
    let mut v5482: u32 = v5481.wrapping_add(78u32);
    let mut v5483: u32 = v5482 ^ 2139078366u32;
    let mut v5484: u32 = v5482 << 1 as u64;
    let mut v5485: u32 = v5484 & 444u32;
    let mut v5486: u32 = v5485.wrapping_add(v5483);
    let mut v5487: u32 = v5465 << 1 as u64;
    let mut v5488: u32 = v5487.wrapping_add(20u32);
    let mut v5489: u32 = v5488 & 40u32;
    let mut v5490: u32 = v5466 & 156u32;
    let mut v5491: u32 = v5486.wrapping_add(v5490);
    let mut v5492: u32 = v5491.wrapping_sub(v5489);
    let mut v5493: u32 = v5492 << 1 as u64;
    let mut v5494: u32 = v5493.wrapping_add(16810292u32);
    let mut v5495: u32 = v5494 & 2238767918u32;
    let mut v5496: u32 = v5492.wrapping_add(3275272753u32);
    let mut v5497: u32 = v5496.wrapping_sub(v5495);
    let mut v5498: u32 = v5497 ^ 1119383981u32;
    let mut v5499: u64 = v5498 as u64;
    let mut v5500: u64 = v5499 << 2 as u64;
    let mut v5501: u64 = v5500.wrapping_add(v5402);
    let mut v5502: u64 = temari_payload_read_sized::<4>(ctx, v5501);
    let mut v5503: u32 = v5502 as u32;
    let mut v5504: u32 = ((*s).v5440 as u64 >> 16 as u64)
        as u32;
    let mut v5505: u32 = v5504 & 255u32;
    let mut v5506: u64 = v5505 as u64;
    (*s).v5507 = (*s)
        .v6
        .wrapping_add(18446744073709550760 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5507, v5506);
    let mut v5509: u32 = v5505 ^ 175u32;
    let mut v5510: u32 = v5509 << 1 as u64;
    let mut v5511: u32 = v5510 & 136u32;
    let mut v5512: u32 = v5509.wrapping_add(32184644u32);
    let mut v5513: u32 = v5512.wrapping_sub(v5511);
    let mut v5514: u32 = v5513 ^ 14916929u32;
    let mut v5515: u32 = v5514 << 1 as u64;
    let mut v5516: u32 = v5515 & 34668556u32;
    let mut v5517: u32 = v5514.wrapping_add(227123206u32);
    let mut v5518: u32 = v5517.wrapping_sub(v5516);
    let mut v5519: u32 = v5518 ^ 209790137u32;
    let mut v5520: u64 = v5519 as u64;
    let mut v5521: u64 = v5520 << 2 as u64;
    let mut v5522: u64 = v5521.wrapping_add((*s).v5356);
    let mut v5523: u64 = temari_payload_read_sized::<4>(ctx, v5522);
    let mut v5524: u32 = v5523 as u32;
    let mut v5525: u32 = v5524 << 1 as u64;
    let mut v5526: u32 = v5525 ^ 2946973482u32;
    let mut v5527: u32 = v5526 << 1 as u64;
    let mut v5528: u32 = v5527 & 2488402252u32;
    let mut v5529: u32 = v5526.wrapping_add(1244201127u32);
    let mut v5530: u32 = v5529.wrapping_sub(v5528);
    let mut v5531: u32 = (*s).v5440 & 255u32;
    let mut v5532: u64 = v5531 as u64;
    (*s).v5533 = (*s)
        .v6
        .wrapping_add(18446744073709550696 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5533, v5532);
    (*s).v5535 = (*s)
        .v6
        .wrapping_add(18446744073709550616 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5535, v5441);
    let mut v5537: u32 = v5531 ^ 86u32;
    let mut v5538: u32 = v5537 << 1 as u64;
    let mut v5539: u32 = v5538 & 146u32;
    let mut v5540: u32 = v5537.wrapping_add(183455049u32);
    let mut v5541: u32 = v5540.wrapping_sub(v5539);
    let mut v5542: u32 = v5541 ^ 133137785u32;
    let mut v5543: u32 = v5542 << 1 as u64;
    let mut v5544: u32 = v5543 & 134284534u32;
    let mut v5545: u32 = v5542.wrapping_add(1988665979u32);
    let mut v5546: u32 = v5545.wrapping_sub(v5544);
    let mut v5547: u32 = v5546 ^ 2072537645u32;
    let mut v5548: u64 = v5547 as u64;
    let mut v5549: u64 = v5548 << 2 as u64;
    let mut v5550: u64 = v5549.wrapping_add((*s).v5356);
    let mut v5551: u64 = temari_payload_read_sized::<4>(ctx, v5550);
    let mut v5552: u32 = v5551 as u32;
    let mut v5553: u32 = v5552 << 1 as u64;
    let mut v5554: u32 = v5553 ^ 2946973482u32;
    let mut v5555: u32 = v5554 << 1 as u64;
    let mut v5556: u32 = v5555 & 1175665768u32;
    let mut v5557: u32 = v5554.wrapping_add(587832885u32);
    let mut v5558: u32 = v5557.wrapping_sub(v5556);
    let mut v5559: u32 = v5480 ^ v5472;
    let mut v5560: u32 = v5559 ^ 4002365939u32;
    let mut v5561: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5560 as u64
    } else {
        (v5560 as u64)
            << (8 as u64 & 31 as u64)
            | v5560 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5562: u32 = v5530 ^ v5524;
    let mut v5563: u32 = v5562 ^ 4197232712u32;
    let mut v5564: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5563 as u64
    } else {
        (v5563 as u64)
            << (16 as u64 & 31 as u64)
            | v5563 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5565: u32 = v5497 ^ v5503;
    let mut v5566: u32 = v5565 ^ 3249742781u32;
    let mut v5567: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5566 as u64
    } else {
        (v5566 as u64)
            << (24 as u64 & 31 as u64)
            | v5566 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5568: u32 = v5561 ^ v5564;
    let mut v5569: u32 = v5568 ^ v5558;
    let mut v5570: u32 = v5569 ^ v5567;
    let mut v5571: u32 = v5570 ^ v5552;
    (*s).v5572 = v5571 ^ v5411;
    let mut v5573: u64 = (*s).v5572 as u64;
    (*s).v5574 = (*s)
        .v6
        .wrapping_add(18446744073709551328 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5574, v5573);
    (*s).v5576 = (*s).v5572 ^ 2751802166u32;
    let mut v5577: u32 = (*s).v5576 ^ v5210;
    let mut v5578: u64 = v5577 as u64;
    (*s).v5579 = (*s)
        .v6
        .wrapping_add(18446744073709551392 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5579, v5578);
    (*s).v5581 = (*s)
        .v6
        .wrapping_add(18446744073709551264 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5581, v5578);
    let mut v5583: u32 = v5577 & 255u32;
    let mut v5584: u64 = v5583 as u64;
    (*s).v5585 = (*s)
        .v6
        .wrapping_add(18446744073709551032 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5585, v5584);
    let mut v5587: u32 = (v5577 as u64 >> 8 as u64)
        as u32;
    let mut v5588: u32 = v5587 & 255u32;
    let mut v5589: u64 = v5588 as u64;
    (*s).v5590 = (*s)
        .v6
        .wrapping_add(18446744073709551072 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5590, v5589);
    (*s).v5592 = v5577 ^ 2062932600u32;
    let mut v5593: u32 = (*s).v5592 ^ (*s).v5440;
    let mut v5594: u64 = v5593 as u64;
    let mut v5595: u32 = (v5593 as u64 >> 8 as u64)
        as u32;
    let mut v5596: u32 = v5595 & 255u32;
    let mut v5597: u64 = v5596 as u64;
    (*s).v5598 = (*s)
        .v6
        .wrapping_add(18446744073709550856 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5598, v5594);
    (*s).v5600 = (*s)
        .v6
        .wrapping_add(18446744073709550864 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5600, v5597);
    let mut v5602: u32 = v5596 ^ 249u32;
    let mut v5603: u32 = v5602 << 1 as u64;
    let mut v5604: u32 = v5603 & 312u32;
    let mut v5605: u32 = v5602.wrapping_add(2148525468u32);
    let mut v5606: u32 = v5605.wrapping_sub(v5604);
    let mut v5607: u32 = v5606 ^ 605841163u32;
    let mut v5608: u32 = v5607 << 1 as u64;
    let mut v5609: u32 = v5608 & 1074204526u32;
    let mut v5610: u32 = v5607.wrapping_add(3804989367u32);
    let mut v5611: u32 = v5610.wrapping_sub(v5609);
    let mut v5612: u32 = v5611 ^ 1188562199u32;
    let mut v5613: u64 = v5612 as u64;
    let mut v5614: u64 = temari_payload_read_sized::<8>(ctx, (*s).v790);
    let mut v5615: u64 = v5614 << 32 as u64;
    let mut v5616: u64 = v5615
        .wrapping_add(18446700127604178944 as u64);
    let mut v5617: u64 = (v5616 as i64 >> 29 as u64)
        as u64;
    let mut v5618: u64 = v5617.wrapping_add((*s).v34);
    (*s).v5619 = temari_payload_read_sized::<8>(ctx, v5618);
    (*s).v5620 = (*s)
        .v5619
        .wrapping_add(18446744073657387105 as u64);
    let mut v5621: u64 = v5613 << 2 as u64;
    let mut v5622: u64 = v5621.wrapping_add((*s).v5620);
    let mut v5623: u64 = temari_payload_read_sized::<4>(ctx, v5622);
    let mut v5624: u32 = v5623 as u32;
    let mut v5625: u32 = v5624 << 1 as u64;
    let mut v5626: u32 = v5625.wrapping_add(348540114u32);
    let mut v5627: u32 = v5626 & 3988512366u32;
    let mut v5628: u32 = v5624.wrapping_add(21042592u32);
    (*s).v5629 = v5628.wrapping_sub(v5627);
    let mut v5630: u32 = (v5593 as u64 >> 16 as u64)
        as u32;
    let mut v5631: u32 = v5630 & 255u32;
    let mut v5632: u64 = v5631 as u64;
    (*s).v5633 = (*s)
        .v6
        .wrapping_add(18446744073709551256 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5633, v5632);
    let mut v5635: u32 = v5631 ^ 67u32;
    let mut v5636: u32 = v5635 << 1 as u64;
    let mut v5637: u32 = v5636 & 282u32;
    let mut v5638: u32 = v5635.wrapping_add(892162957u32);
    let mut v5639: u32 = v5638.wrapping_sub(v5637);
    let mut v5640: u32 = v5639 ^ 362910605u32;
    let mut v5641: u32 = v5640 << 1 as u64;
    let mut v5642: u32 = v5641 & 1613900u32;
    let mut v5643: u32 = v5640.wrapping_add(1477398566u32);
    let mut v5644: u32 = v5643.wrapping_sub(v5642);
    let mut v5645: u32 = v5593 & 255u32;
    let mut v5646: u64 = v5645 as u64;
    (*s).v5647 = (*s)
        .v6
        .wrapping_add(18446744073709551168 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5647, v5646);
    let mut v5649: u32 = v5645 ^ 191u32;
    let mut v5650: u32 = v5649 << 1 as u64;
    let mut v5651: u32 = v5650 & 452u32;
    let mut v5652: u32 = v5649.wrapping_add(2057400802u32);
    let mut v5653: u32 = v5652.wrapping_sub(v5651);
    let mut v5654: u32 = v5653 ^ 1050956227u32;
    let mut v5655: u32 = v5654 << 1 as u64;
    let mut v5656: u32 = v5655 & 2282248556u32;
    let mut v5657: u32 = v5654.wrapping_add(1445784758u32);
    (*s).v5658 = v5657.wrapping_sub(v5656);
    let mut v5659: u32 = v5644 ^ 2021888175u32;
    let mut v5660: u64 = v5659 as u64;
    let mut v5661: u64 = v5660 << 2 as u64;
    let mut v5662: u64 = v5661.wrapping_add((*s).v5356);
    let mut v5663: u64 = temari_payload_read_sized::<4>(ctx, v5662);
    (*s).v5664 = v5663 as u32;
    let mut v5665: u32 = (*s).v5664 << 1 as u64;
    let mut v5666: u32 = v5665 ^ 2946973482u32;
    let mut v5667: u32 = v5666 << 1 as u64;
    let mut v5668: u32 = v5667 & 2866838536u32;
    let mut v5669: u32 = v5666.wrapping_add(1433419268u32);
    (*s).v5670 = v5669.wrapping_sub(v5668);
    (*s).v5671 = (v5593 as u64 >> 24 as u64) as u32;
    let mut v5672: u64 = (*s).v5671 as u64;
    (*s).v5673 = (*s)
        .v6
        .wrapping_add(18446744073709550968 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5673, v5672);
    temari_payload_write_sized::<8>(ctx, (*s).v693, v5398);
    let mut v5676: u32 = (*s).v5671 << 2 as u64;
    let mut v5677: u32 = v5676 ^ 492u32;
    let mut v5678: u64 = v5677 as u64;
    let mut v5679: u64 = v5402.wrapping_add(v5678);
    let mut v5680: u64 = temari_payload_read_sized::<4>(ctx, v5679);
    (*s).v5681 = v5680 as u32;
    return 4 as u32;
}

