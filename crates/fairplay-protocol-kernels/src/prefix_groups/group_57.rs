#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_key_setup_2f9f1d_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2f9f1d_chunk_3(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_key_setup_2f9f1d_state,
) -> u32 {
    let mut v4237: u64 = (*s).v4236 as u64;
    let mut v4238: u32 = ((*s).v4232 as u64)
        .wrapping_add(665015786 as u64) as u32;
    let mut v4239: u32 = (v4238 as u64).wrapping_add((*s).v4236 as u64)
        as u32;
    let mut v4240: u32 = ((*s).v4229 as u64
        ^ (588314257 as u64)) as u32;
    let mut v4241: u32 = v4239 ^ 665015786u32;
    let mut v4242: u32 = v4240 | v4241;
    let mut v4243: u32 = v4242 << 1 as u64;
    let mut v4244: u32 = v4243 & 3276092382u32;
    let mut v4245: u32 = v4242.wrapping_add(1638046191u32);
    let mut v4246: u32 = v4245.wrapping_sub(v4244);
    let mut v4247: u64 = prefix_read_sized::<8>(ctx, (*s).v2017);
    let mut v4248: u32 = v4247 as u32;
    let mut v4249: u32 = v4248 ^ 50u32;
    let mut v4250: u32 = v4249 << 1 as u64;
    let mut v4251: u32 = v4250 & 358u32;
    let mut v4252: u32 = v4249.wrapping_add(1173798835u32);
    let mut v4253: u32 = v4252.wrapping_sub(v4251);
    let mut v4254: u32 = v4246 ^ 1638046191u32;
    let mut v4255: u32 = v4253 ^ 1173798835u32;
    let mut v4256: u32 = v4254 | v4255;
    let mut v4257: u32 = v4256 << 1 as u64;
    let mut v4258: u32 = v4257 & 15107878u32;
    let mut v4259: u32 = v4256.wrapping_sub(v4258);
    let mut v4260: u32 = v4259 << 8 as u64;
    let mut v4261: u32 = v4260.wrapping_add(1933808384u32);
    let mut v4262: u32 = v4261 ^ 1933808384u32;
    let mut v4263: u32 = v4262 << 1 as u64;
    let mut v4264: u32 = v4263 & 37953024u32;
    let mut v4265: u32 = v4262.wrapping_add(18976730u32);
    let mut v4266: u32 = v4265.wrapping_sub(v4264);
    let mut v4267: u64 = prefix_read_sized::<8>(ctx, (*s).v2002);
    let mut v4268: u64 = v4267 ^ (50 as u64);
    let mut v4269: u64 = v4267 << 1 as u64;
    let mut v4270: u64 = v4269 & (4294967194 as u64);
    let mut v4271: u64 = v4268.wrapping_sub(v4270);
    let mut v4272: u32 = v4271 as u32;
    let mut v4273: u32 = v4272.wrapping_add(969354957u32);
    let mut v4274: u32 = v4266 ^ 18976730u32;
    let mut v4275: u32 = v4273 ^ 969354957u32;
    let mut v4276: u32 = v4274 | v4275;
    let mut v4277: u64 = v4276 as u64;
    let mut v4278: u64 = prefix_read_sized::<8>(ctx, (*s).v2153);
    let mut v4279: u32 = v4278 as u32;
    let mut v4280: u32 = v4279 ^ 50u32;
    let mut v4281: u32 = v4280 << 1 as u64;
    let mut v4282: u32 = v4281 & 65526u32;
    let mut v4283: u32 = v4280.wrapping_sub(v4282);
    let mut v4284: u64 = prefix_read_sized::<8>(ctx, (*s).v2147);
    let mut v4285: u32 = v4284 as u32;
    let mut v4286: u32 = v4285 ^ 50u32;
    let mut v4287: u32 = v4286 << 1 as u64;
    let mut v4288: u32 = v4287 & 230u32;
    let mut v4289: u32 = v4286.wrapping_add(616408179u32);
    let mut v4290: u32 = v4289.wrapping_sub(v4288);
    let mut v4291: u64 = prefix_read_sized::<8>(ctx, (*s).v2163);
    let mut v4292: u64 = v4291 ^ (50 as u64);
    let mut v4293: u64 = v4291 << 1 as u64;
    let mut v4294: u64 = v4293 & (2 as u64);
    let mut v4295: u64 = v4292.wrapping_sub(v4294);
    let mut v4296: u32 = v4283 << 16 as u64;
    let mut v4297: u32 = v4296.wrapping_add(2298150912u32);
    let mut v4298: u32 = v4297 ^ 2298150912u32;
    let mut v4299: u32 = v4298 << 1 as u64;
    let mut v4300: u32 = v4299 & 665583616u32;
    let mut v4301: u32 = v4298.wrapping_add(332837152u32);
    let mut v4302: u32 = v4301.wrapping_sub(v4300);
    let mut v4303: u32 = v4295 as u32;
    let mut v4304: u32 = v4303 << 8 as u64;
    let mut v4305: u32 = v4304.wrapping_add(366412032u32);
    let mut v4306: u32 = v4305 ^ 366412032u32;
    let mut v4307: u64 = v4306 as u64;
    let mut v4308: u32 = v4305 & 561152u32;
    let mut v4309: u32 = v4306 & 1601084672u32;
    let mut v4310: u32 = v4309 ^ v4308;
    let mut v4311: u32 = v4306.wrapping_add(1432751387u32);
    let mut v4312: u32 = v4310 << 1 as u64;
    let mut v4313: u32 = v4311.wrapping_sub(v4312);
    let mut v4314: u32 = v4302 ^ 332837152u32;
    let mut v4315: u32 = v4313 ^ 1432751387u32;
    let mut v4316: u32 = v4315 | v4314;
    let mut v4317: u32 = v4316 << 1 as u64;
    let mut v4318: u32 = v4317 & 299130132u32;
    let mut v4319: u32 = v4316.wrapping_add(149565066u32);
    let mut v4320: u32 = v4319.wrapping_sub(v4318);
    let mut v4321: u32 = v4320 ^ 149565066u32;
    let mut v4322: u32 = v4290 ^ 616408179u32;
    let mut v4323: u32 = v4321 | v4322;
    let mut v4324: u32 = v4323 << 1 as u64;
    let mut v4325: u32 = v4324 & 13960582u32;
    let mut v4326: u32 = v4323.wrapping_sub(v4325);
    let mut v4327: u32 = v4326 << 8 as u64;
    let mut v4328: u32 = v4327.wrapping_add(3934438144u32);
    let mut v4329: u32 = v4328 ^ 3934438144u32;
    let mut v4330: u32 = v4329 << 1 as u64;
    let mut v4331: u32 = v4330 & 234456576u32;
    let mut v4332: u32 = v4329.wrapping_add(117228397u32);
    let mut v4333: u32 = v4332.wrapping_sub(v4331);
    let mut v4334: u64 = prefix_read_sized::<8>(ctx, (*s).v2158);
    let mut v4335: u64 = v4334 & (4294967295 as u64);
    let mut v4336: u64 = v4335 ^ (50 as u64);
    let mut v4337: u64 = v4336 << 1 as u64;
    let mut v4338: u64 = v4337 & (6 as u64);
    let mut v4339: u64 = v4336.wrapping_sub(v4338);
    let mut v4340: u32 = v4339 as u32;
    let mut v4341: u32 = v4340.wrapping_add(464320003u32);
    let mut v4342: u32 = v4333 ^ 117228397u32;
    let mut v4343: u32 = v4341 ^ 464320003u32;
    let mut v4344: u32 = v4342 | v4343;
    let mut v4345: u64 = v4344 as u64;
    let mut v4346: u32 = ((*s).v2293 as u64
        ^ (50 as u64)) as u32;
    let mut v4347: u32 = v4346 << 1 as u64;
    let mut v4348: u32 = v4347 & 158u32;
    let mut v4349: u32 = v4346.wrapping_sub(v4348);
    let mut v4350: u64 = prefix_read_sized::<8>(ctx, (*s).v2301);
    let mut v4351: u32 = v4350 as u32;
    let mut v4352: u32 = v4351 ^ 50u32;
    let mut v4353: u32 = v4352 << 1 as u64;
    let mut v4354: u32 = v4353 & 318u32;
    let mut v4355: u32 = v4352.wrapping_sub(v4354);
    let mut v4356: u32 = v4349 << 16 as u64;
    let mut v4357: u32 = v4356.wrapping_add(4233035776u32);
    let mut v4358: u32 = v4357 ^ 4233035776u32;
    let mut v4359: u32 = v4358 << 1 as u64;
    let mut v4360: u32 = v4359 & 1710751744u32;
    let mut v4361: u32 = v4358.wrapping_add(1929137203u32);
    let mut v4362: u32 = v4361.wrapping_sub(v4360);
    let mut v4363: u32 = v4355 << 8 as u64;
    let mut v4364: u32 = v4363.wrapping_add(19701504u32);
    let mut v4365: u32 = v4364 ^ 19701504u32;
    let mut v4366: u32 = v4365 << 1 as u64;
    let mut v4367: u32 = v4366 & 3559137792u32;
    let mut v4368: u32 = v4365.wrapping_add(1779569126u32);
    let mut v4369: u32 = v4368.wrapping_sub(v4367);
    let mut v4370: u32 = v4362 ^ 1929137203u32;
    let mut v4371: u32 = v4369 ^ 1779569126u32;
    let mut v4372: u32 = v4371 | v4370;
    let mut v4373: u32 = v4372 << 1 as u64;
    let mut v4374: u32 = v4373 & 2230901308u32;
    let mut v4375: u32 = v4372.wrapping_add(1115450654u32);
    let mut v4376: u32 = v4375.wrapping_sub(v4374);
    let mut v4377: u32 = ((*s).v2296 as u64
        ^ (50 as u64)) as u32;
    let mut v4378: u32 = v4377 << 1 as u64;
    let mut v4379: u32 = v4378 & 156u32;
    let mut v4380: u32 = v4377.wrapping_add(1736725838u32);
    let mut v4381: u32 = v4380.wrapping_sub(v4379);
    let mut v4382: u32 = v4376 ^ 1115450654u32;
    let mut v4383: u32 = v4381 ^ 1736725838u32;
    let mut v4384: u32 = v4382 | v4383;
    let mut v4385: u32 = v4384 << 1 as u64;
    let mut v4386: u32 = v4385 & 12419762u32;
    let mut v4387: u32 = v4384.wrapping_sub(v4386);
    let mut v4388: u32 = v4387 << 8 as u64;
    let mut v4389: u32 = v4388.wrapping_add(3737213184u32);
    let mut v4390: u32 = v4389 ^ 3737213184u32;
    let mut v4391: u32 = v4390 << 1 as u64;
    let mut v4392: u32 = v4391 & 3651601920u32;
    let mut v4393: u32 = v4390.wrapping_add(1825801048u32);
    let mut v4394: u32 = v4393.wrapping_sub(v4392);
    let mut v4395: u64 = prefix_read_sized::<8>(ctx, (*s).v2288);
    let mut v4396: u64 = v4395 & (4294967295 as u64);
    let mut v4397: u64 = v4396 ^ (50 as u64);
    let mut v4398: u64 = v4397 << 1 as u64;
    let mut v4399: u64 = v4398 & (4294967196 as u64);
    let mut v4400: u64 = v4397.wrapping_sub(v4399);
    let mut v4401: u32 = v4400 as u32;
    let mut v4402: u32 = v4401.wrapping_add(656603342u32);
    let mut v4403: u32 = v4394 ^ 1825801048u32;
    let mut v4404: u32 = v4402 ^ 656603342u32;
    let mut v4405: u32 = v4403 | v4404;
    let mut v4406: u64 = v4405 as u64;
    let mut v4407: u64 = prefix_read_sized::<8>(ctx, (*s).v402);
    let mut v4408: u64 = v4407
        .wrapping_add(1988 as u64);
    let mut v4409: u64 = prefix_read_sized::<1>(ctx, v4408);
    let mut v4410: u64 = v4407 & (4294967040 as u64);
    let mut v4411: u8 = v4409 as u8;
    let mut v4412: u8 = (if 5 as u64
        & 7 as u64 == 0 as u64
    {
        v4411 as u64
    } else {
        (v4411 as u64)
            << (5 as u64 & 7 as u64)
            | v4411 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        5 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v4413: u8 = v4412 ^ 70u8;
    let mut v4414: u8 = (if 3 as u64
        & 7 as u64 == 0 as u64
    {
        v4413 as u64
    } else {
        (v4413 as u64)
            << (3 as u64 & 7 as u64)
            | v4413 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        3 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v4415: u8 = v4414 << 1 as u64;
    let mut v4416: u8 = v4415 & 100u8;
    let mut v4417: u8 = v4414.wrapping_sub(v4416);
    let mut v4418: u64 = (*s).v7 << 32 as u64;
    let mut v4419: u64 = (*s)
        .p1
        .wrapping_add(29520 as u64);
    let mut v4420: u64 = (v4418 as i64 >> 30 as u64)
        as u64;
    let mut v4421: u64 = v4419.wrapping_add(v4420);
    let mut v4422: u64 = prefix_read_sized::<4>(ctx, v4421);
    let mut v4423: u64 = v4422 << 32 as u64;
    let mut v4424: u64 = (v4423 as i64 >> 32 as u64)
        as u64;
    let mut v4425: u64 = (*s)
        .p1
        .wrapping_add(3120925 as u64);
    let mut v4426: u64 = v4425.wrapping_add(v4424);
    let mut v4427: u64 = (*s)
        .v7
        .wrapping_add(1 as u64);
    let mut v4428: u64 = v4427 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1018, v4428);
    let mut v4430: u32 = (((*s).v3593 as u64) << 8 as u64)
        as u32;
    let mut v4431: u32 = v4430.wrapping_add(624623616u32);
    let mut v4432: u32 = v4431 ^ 624623616u32;
    let mut v4433: u64 = v4432 as u64;
    prefix_write_sized::<8>(ctx, (*s).v1394, v4433);
    let mut v4435: u64 = prefix_read_sized::<8>(ctx, (*s).v1682);
    let mut v4436: u64 = v4435 & (4294967295 as u64);
    let mut v4437: u64 = v4436 ^ (50 as u64);
    let mut v4438: u8 = v4417.wrapping_add(50u8);
    let mut v4439: u8 = ((v4417 as i32
        > 205 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v4440: u8 = v4417 ^ 255u8;
    let mut v4441: u8 = v4438 & v4440;
    let mut v4442: u8 = ((v4438 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v4443: u8 = (v4438 as u64 >> 4 as u64)
        as u8;
    let mut v4444: u8 = v4443 ^ v4438;
    let mut v4445: u8 = (v4444 as u64 >> 2 as u64)
        as u8;
    let mut v4446: u8 = v4445 ^ v4444;
    let mut v4447: u8 = (v4446 as u64 >> 1 as u64)
        as u8;
    let mut v4448: u8 = v4447 ^ v4446;
    let mut v4449: u64 = v4438 as u64;
    let mut v4450: u64 = v4410 | v4449;
    let mut v4451: u64 = prefix_read_sized::<8>(ctx, (*s).v72);
    let mut v4452: u64 = v4451
        .wrapping_add(683 as u64);
    let mut v4453: u64 = prefix_read_sized::<1>(ctx, v4452);
    let mut v4454: u64 = v4453 & (255 as u64);
    prefix_write_sized::<1>(ctx, (*s).v967, v4454);
    let mut v4456: u64 = prefix_read_sized::<8>(ctx, (*s).v95);
    let mut v4457: u64 = v4456
        .wrapping_add(2261 as u64);
    let mut v4458: u64 = prefix_read_sized::<1>(ctx, v4457);
    let mut v4459: u64 = v4458 & (255 as u64);
    prefix_write_sized::<1>(ctx, (*s).v957, v4459);
    let mut v4461: u64 = prefix_read_sized::<8>(ctx, (*s).v1020);
    let mut v4462: u64 = v4461
        .wrapping_add(5265 as u64);
    let mut v4463: u64 = prefix_read_sized::<1>(ctx, v4462);
    let mut v4464: u64 = v4463 & (255 as u64);
    prefix_write_sized::<1>(ctx, (*s).v972, v4464);
    let mut v4466: u64 = prefix_read_sized::<8>(ctx, (*s).v979);
    let mut v4467: u64 = v4466
        .wrapping_add(3376 as u64);
    let mut v4468: u64 = prefix_read_sized::<1>(ctx, v4467);
    let mut v4469: u64 = v4334 & (4294967040 as u64);
    let mut v4470: u64 = v4468 & (255 as u64);
    let mut v4471: u64 = v4470 | v4469;
    let mut v4472: u64 = prefix_read_sized::<8>(ctx, (*s).v566);
    let mut v4473: u64 = v4472
        .wrapping_add(5773 as u64);
    let mut v4474: u64 = prefix_read_sized::<1>(ctx, v4473);
    let mut v4475: u64 = v4474 & (255 as u64);
    prefix_write_sized::<1>(ctx, (*s).v1035, v4475);
    let mut v4477: u64 = prefix_read_sized::<8>(ctx, (*s).v1343);
    let mut v4478: u64 = v4477
        .wrapping_add(4840 as u64);
    let mut v4479: u64 = prefix_read_sized::<1>(ctx, v4478);
    let mut v4480: u64 = v4479 & (255 as u64);
    prefix_write_sized::<1>(ctx, (*s).v1030, v4480);
    let mut v4482: u64 = (*s)
        .v1
        .wrapping_add(18446744073709551384 as u64);
    let mut v4483: u64 = prefix_read_sized::<8>(ctx, v4482);
    let mut v4484: u64 = v4483
        .wrapping_add(4734 as u64);
    let mut v4485: u64 = prefix_read_sized::<1>(ctx, v4484);
    let mut v4486: u64 = v4485 & (255 as u64);
    let mut v4487: u64 = v4486 | (*s).v4047;
    let mut v4488: u64 = prefix_read_sized::<8>(ctx, (*s).v643);
    let mut v4489: u64 = v4488
        .wrapping_add(5978 as u64);
    let mut v4490: u64 = prefix_read_sized::<1>(ctx, v4489);
    let mut v4491: u64 = v4490 & (255 as u64);
    let mut v4492: u64 = v4491 | v4433;
    let mut v4493: u64 = v4456
        .wrapping_add(5811 as u64);
    let mut v4494: u64 = prefix_read_sized::<1>(ctx, v4493);
    let mut v4495: u64 = v4494 & (255 as u64);
    let mut v4496: u64 = v4495 | v4237;
    let mut v4497: u64 = v4456
        .wrapping_add(4112 as u64);
    let mut v4498: u64 = prefix_read_sized::<1>(ctx, v4497);
    let mut v4499: u64 = v4498 & (255 as u64);
    let mut v4500: u64 = v4499 | v4307;
    let mut v4501: u64 = (*s)
        .v1
        .wrapping_add(18446744073709551368 as u64);
    let mut v4502: u64 = prefix_read_sized::<8>(ctx, v4501);
    let mut v4503: u64 = v4502
        .wrapping_add(2223 as u64);
    let mut v4504: u64 = prefix_read_sized::<1>(ctx, v4503);
    let mut v4505: u64 = v4504 & (255 as u64);
    prefix_write_sized::<1>(ctx, (*s).v1040, v4505);
    let mut v4507: u64 = v4456
        .wrapping_add(4643 as u64);
    let mut v4508: u64 = prefix_read_sized::<1>(ctx, v4507);
    let mut v4509: u64 = (*s).v7
        & (18446744073709551360 as u64);
    let mut v4510: u64 = v4508 & (255 as u64);
    let mut v4511: u64 = v4510 | v4509;
    let mut v4512: u64 = prefix_read_sized::<8>(ctx, (*s).v171);
    let mut v4513: u64 = v4512 << 1 as u64;
    let mut v4514: u64 = v4513 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1652, v4514);
    let mut v4516: u64 = prefix_read_sized::<8>(ctx, (*s).v480);
    let mut v4517: u64 = v4516 << 1 as u64;
    let mut v4518: u64 = v4517 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1646, v4518);
    let mut v4520: u64 = prefix_read_sized::<8>(ctx, (*s).v558);
    let mut v4521: u64 = v4520 << 1 as u64;
    let mut v4522: u64 = v4521 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1663, v4522);
    let mut v4524: u64 = prefix_read_sized::<8>(ctx, (*s).v638);
    let mut v4525: u64 = v4524 << 1 as u64;
    let mut v4526: u64 = v4525 & (4294967294 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1348, v4526);
    let mut v4528: u64 = prefix_read_sized::<8>(ctx, (*s).v716);
    let mut v4529: u64 = v4528 << 1 as u64;
    let mut v4530: u64 = v4529 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1658, v4530);
    let mut v4532: u64 = prefix_read_sized::<8>(ctx, (*s).v2501);
    let mut v4533: u64 = v4532 << 1 as u64;
    let mut v4534: u64 = v4533 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1667, v4534);
    let mut v4536: u64 = prefix_read_sized::<8>(ctx, (*s).v2561);
    let mut v4537: u64 = v4536 << 1 as u64;
    let mut v4538: u64 = v4537 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1677, v4538);
    let mut v4540: u64 = prefix_read_sized::<8>(ctx, (*s).v2629);
    let mut v4541: u64 = v4540 << 1 as u64;
    let mut v4542: u64 = v4541 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1672, v4542);
    let mut v4544: u64 = prefix_read_sized::<8>(ctx, (*s).v2695);
    let mut v4545: u64 = v4544 << 1 as u64;
    let mut v4546: u64 = v4545 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1687, v4546);
    let mut v4548: u64 = prefix_read_sized::<8>(ctx, (*s).v2767);
    let mut v4549: u64 = v4548 << 1 as u64;
    let mut v4550: u64 = v4549 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1693, v4550);
    let mut v4552: u64 = prefix_read_sized::<8>(ctx, (*s).v2827);
    let mut v4553: u64 = v4552 << 1 as u64;
    let mut v4554: u64 = v4553 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1698, v4554);
    let mut v4556: u64 = prefix_read_sized::<8>(ctx, (*s).v1202);
    let mut v4557: u64 = v4556 << 1 as u64;
    let mut v4558: u64 = v4557 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1722, v4558);
    let mut v4560: u64 = prefix_read_sized::<8>(ctx, (*s).v1186);
    let mut v4561: u64 = v4560 << 1 as u64;
    let mut v4562: u64 = v4561 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1716, v4562);
    let mut v4564: u64 = prefix_read_sized::<8>(ctx, (*s).v1388);
    let mut v4565: u64 = v4564 << 1 as u64;
    let mut v4566: u64 = v4565 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1703, v4566);
    let mut v4568: u64 = prefix_read_sized::<8>(ctx, (*s).v1421);
    let mut v4569: u64 = v4568 << 1 as u64;
    let mut v4570: u64 = v4569 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1709, v4570);
    let mut v4572: u64 = prefix_read_sized::<8>(ctx, (*s).v1411);
    let mut v4573: u64 = v4572 << 1 as u64;
    let mut v4574: u64 = v4573 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1733, v4574);
    let mut v4576: u64 = prefix_read_sized::<8>(ctx, (*s).v1191);
    let mut v4577: u64 = v4576 << 1 as u64;
    let mut v4578: u64 = v4577 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1743, v4578);
    let mut v4580: u64 = prefix_read_sized::<8>(ctx, (*s).v1416);
    let mut v4581: u64 = v4580 << 1 as u64;
    let mut v4582: u64 = v4581 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1738, v4582);
    let mut v4584: u64 = prefix_read_sized::<8>(ctx, (*s).v1448);
    let mut v4585: u64 = v4584 << 1 as u64;
    let mut v4586: u64 = v4585 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1727, v4586);
    let mut v4588: u64 = prefix_read_sized::<8>(ctx, (*s).v1443);
    let mut v4589: u64 = v4588 << 1 as u64;
    let mut v4590: u64 = v4589 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1753, v4590);
    let mut v4592: u64 = prefix_read_sized::<8>(ctx, (*s).v1180);
    let mut v4593: u64 = v4592 << 1 as u64;
    let mut v4594: u64 = v4593 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1760, v4594);
    let mut v4596: u64 = prefix_read_sized::<8>(ctx, (*s).v1453);
    let mut v4597: u64 = v4596 << 1 as u64;
    let mut v4598: u64 = v4597 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1748, v4598);
    let mut v4600: u64 = prefix_read_sized::<8>(ctx, (*s).v1394);
    let mut v4601: u64 = v4600 << 1 as u64;
    let mut v4602: u64 = v4601 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1767, v4602);
    prefix_write_sized::<8>(ctx, (*s).v1682, v4437);
    let mut v4605: u64 = v4437 << 1 as u64;
    let mut v4606: u64 = v4605 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1782, v4606);
    let mut v4608: u64 = prefix_read_sized::<8>(ctx, (*s).v1495);
    let mut v4609: u64 = v4608 << 1 as u64;
    let mut v4610: u64 = v4609 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1778, v4610);
    let mut v4612: u64 = prefix_read_sized::<8>(ctx, (*s).v1426);
    let mut v4613: u64 = v4612 << 1 as u64;
    let mut v4614: u64 = v4613 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1773, v4614);
    let mut v4616: u64 = prefix_read_sized::<8>(ctx, (*s).v1197);
    let mut v4617: u64 = v4616 << 1 as u64;
    let mut v4618: u64 = v4617 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1794, v4618);
    let mut v4620: u64 = prefix_read_sized::<8>(ctx, (*s).v1500);
    let mut v4621: u64 = v4620 << 1 as u64;
    let mut v4622: u64 = v4621 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1799, v4622);
    let mut v4624: u64 = prefix_read_sized::<8>(ctx, (*s).v1169);
    let mut v4625: u64 = v4624 << 1 as u64;
    let mut v4626: u64 = v4625 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1789, v4626);
    let mut v4628: u64 = prefix_read_sized::<8>(ctx, (*s).v1175);
    let mut v4629: u64 = v4628 << 1 as u64;
    let mut v4630: u64 = v4629 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1336, v4630);
    let mut v4632: u64 = prefix_read_sized::<8>(ctx, (*s).v1164);
    let mut v4633: u64 = v4632 << 1 as u64;
    let mut v4634: u64 = v4633 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1341, v4634);
    let mut v4636: u64 = prefix_read_sized::<8>(ctx, (*s).v1401);
    let mut v4637: u64 = v4636 << 1 as u64;
    let mut v4638: u64 = v4637 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1327, v4638);
    let mut v4640: u64 = prefix_read_sized::<8>(ctx, (*s).v1432);
    let mut v4641: u64 = v4640 << 1 as u64;
    let mut v4642: u64 = v4641 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1364, v4642);
    let mut v4644: u64 = prefix_read_sized::<8>(ctx, (*s).v1438);
    let mut v4645: u64 = v4644 << 1 as u64;
    let mut v4646: u64 = v4645 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1332, v4646);
    prefix_write_sized::<8>(ctx, (*s).v1405, v4277);
    let mut v4649: u32 = v4276 << 1 as u64;
    let mut v4650: u64 = v4649 as u64;
    prefix_write_sized::<4>(ctx, (*s).v1353, v4650);
    prefix_write_sized::<8>(ctx, (*s).v1374, v4345);
    let mut v4653: u32 = v4344 << 1 as u64;
    let mut v4654: u64 = v4653 as u64;
    prefix_write_sized::<4>(ctx, (*s).v1358, v4654);
    prefix_write_sized::<8>(ctx, (*s).v1369, v4406);
    let mut v4657: u32 = v4405 << 1 as u64;
    let mut v4658: u64 = v4657 as u64;
    prefix_write_sized::<4>(ctx, (*s).v1381, v4658);
    let mut v4660: u64 = prefix_read_sized::<8>(ctx, (*s).v8);
    prefix_write_sized::<8>(ctx, (*s).v984, v4660);
    let mut v4662: u64 = prefix_read_sized::<8>(ctx, (*s).v26);
    prefix_write_sized::<8>(ctx, (*s).v962, 524981588 as u64);
    let mut v4664: u64 = v4456
        .wrapping_add(706 as u64);
    let mut v4665: u64 = prefix_read_sized::<1>(ctx, v4664);
    let mut v4666: u64 = v4345 & (4294967040 as u64);
    let mut v4667: u64 = v4665 & (255 as u64);
    let mut v4668: u64 = v4667 | v4666;
    let mut v4669: u64 = prefix_read_sized::<8>(ctx, (*s).v1007);
    let mut v4670: u64 = v4669
        .wrapping_add(2132 as u64);
    let mut v4671: u64 = prefix_read_sized::<1>(ctx, v4670);
    let mut v4672: u64 = v4669
        & (18446744073709551360 as u64);
    let mut v4673: u64 = v4671 & (255 as u64);
    let mut v4674: u64 = v4673 | v4672;
    let mut v4675: u64 = prefix_read_sized::<8>(ctx, (*s).v490);
    let mut v4676: u64 = v4675
        .wrapping_add(941 as u64);
    let mut v4677: u64 = prefix_read_sized::<1>(ctx, v4676);
    let mut v4678: u64 = v4675
        & (18446744073709551360 as u64);
    let mut v4679: u64 = v4677 & (255 as u64);
    let mut v4680: u64 = v4679 | v4678;
    prefix_write_sized::<1>(ctx, (*s).v1025, v4679);
    *(*s).p0 = v4680;
    *(*s).v821 = v4500;
    *(*s).v820 = v4674;
    *(*s).v819 = v4471;
    *(*s).v818 = v4406;
    *(*s).v817 = v4668;
    *(*s).v0 = (*s).v1;
    *(*s).v2 = (*s).v3;
    *(*s).v816 = v4456;
    *(*s).v815 = v4487;
    *(*s).v814 = v4662;
    *(*s).v813 = v4426;
    *(*s).v4 = v4496;
    *(*s).v6 = v4511;
    *(*s).v812 = v4450;
    *(*s).v811 = v4492;
    let mut v4698: u8 = v4448 << 2 as u64;
    let mut v4699: u8 = v4698 & 4u8;
    let mut v4700: u8 = v4439;
    let mut v4701: u8 = v4699 | v4700;
    let mut v4702: u8 = v4701 ^ 4u8;
    let mut v4703: u64 = v4702 as u64;
    let mut v4704: u64 = (if v4442 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v4705: u8 = v4438 & 128u8;
    let mut v4706: u64 = v4705 as u64;
    let mut v4707: u8 = (v4441 as u64 >> 7 as u64)
        as u8;
    let mut v4708: u64 = v4707 as u64;
    let mut v4709: u64 = v4708 << 11 as u64;
    let mut v4710: u64 = v4704 | v4706;
    let mut v4711: u64 = v4710 | v4709;
    let mut v4712: u64 = v4711 | v4703;
    *(*s).v810 = v4712;
    *(*s).v809 = 2245 as u64;
    let mut v4715: u64 = v4426.wrapping_sub((*s).p1);
    (*s).result = v4715;
    return 0xffffffff as u32;
}
