#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_skr1_cipher_30cff0_state};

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
pub(crate) unsafe fn temari_spc_skr1_cipher_30cff0_chunk_3(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_skr1_cipher_30cff0_state,
) -> u32 {
    let mut v4205: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v4206: u64 = v4205
        .wrapping_add(6017 as u64);
    prefix_write_sized::<1>(ctx, v4206, 231 as u64);
    let mut v4208: u32 = (*s).v4163 as u32;
    let mut v4209: u32 = (v4208 as u64 >> 8 as u64)
        as u32;
    let mut v4210: u32 = v4209 & 255u32;
    let mut v4211: u32 = v4210 ^ 11u32;
    let mut v4212: u32 = v4211 << 1 as u64;
    let mut v4213: u32 = v4212 & 406u32;
    let mut v4214: u32 = v4211.wrapping_add(2133116619u32);
    let mut v4215: u32 = v4214.wrapping_sub(v4213);
    let mut v4216: u32 = v4215 ^ 253774315u32;
    let mut v4217: u32 = v4216 << 1 as u64;
    let mut v4218: u32 = v4217 & 595710u32;
    let mut v4219: u32 = v4216.wrapping_add(73775999u32);
    let mut v4220: u32 = v4219.wrapping_sub(v4218);
    let mut v4221: u64 = prefix_read_sized::<4>(ctx, (*s).v226);
    let mut v4222: u32 = v4221 as u32;
    let mut v4223: u32 = (v4222 as u64 >> 16 as u64)
        as u32;
    let mut v4224: u32 = v4223 & 255u32;
    let mut v4225: u32 = v4224 ^ 98u32;
    let mut v4226: u32 = v4225 << 1 as u64;
    let mut v4227: u32 = v4226 & 440u32;
    let mut v4228: u32 = v4225.wrapping_add(494213596u32);
    let mut v4229: u32 = v4228.wrapping_sub(v4227);
    let mut v4230: u32 = v4229 ^ 1102264572u32;
    let mut v4231: u32 = v4230 << 1 as u64;
    let mut v4232: u32 = v4231 & 2290112806u32;
    let mut v4233: u32 = v4230.wrapping_add(1685646483u32);
    let mut v4234: u32 = v4233.wrapping_sub(v4232);
    let mut v4235: u32 = (v4222 as u64 >> 24 as u64)
        as u32;
    let mut v4236: u32 = v4235 ^ 90u32;
    let mut v4237: u32 = v4236.wrapping_mul(6419u32);
    let mut v4238: u32 = v4237 ^ 2146417599u32;
    let mut v4239: u32 = v4236.wrapping_mul(12838u32);
    let mut v4240: u32 = v4239 & 2062206u32;
    let mut v4241: u32 = v4238.wrapping_add(2168281703u32);
    let mut v4242: u32 = v4241.wrapping_add(v4240);
    let mut v4243: u64 = v4242 as u64;
    let mut v4244: u64 = v4243
        .wrapping_mul(125400505 as u64);
    let mut v4245: u64 = v4244 >> 40 as u64;
    let mut v4246: u32 = v4245 as u32;
    let mut v4247: u32 = v4246.wrapping_mul(4294958528u32);
    let mut v4248: u32 = v4247.wrapping_add(v4242);
    let mut v4249: u64 = v4248 as u64;
    let mut v4250: u32 = (*s).v3994 as u32;
    let mut v4251: u32 = v4250 & 255u32;
    let mut v4252: u32 = v4251 ^ 109u32;
    let mut v4253: u32 = v4252 << 1 as u64;
    let mut v4254: u32 = v4253 & 340u32;
    let mut v4255: u32 = v4252.wrapping_add(3233179818u32);
    let mut v4256: u32 = v4255.wrapping_sub(v4254);
    let mut v4257: u32 = v4256 ^ 1185836987u32;
    let mut v4258: u32 = v4257 << 1 as u64;
    let mut v4259: u32 = v4258 & 204473736u32;
    let mut v4260: u32 = v4257.wrapping_add(805155524u32);
    let mut v4261: u32 = v4260.wrapping_sub(v4259);
    let mut v4262: u32 = (*s).v4202 as u32;
    let mut v4263: u32 = (v4262 as u64 >> 16 as u64)
        as u32;
    let mut v4264: u32 = v4263 & 255u32;
    let mut v4265: u32 = v4264 ^ 241u32;
    let mut v4266: u32 = v4265 << 1 as u64;
    let mut v4267: u32 = v4266 & 356u32;
    let mut v4268: u32 = v4265.wrapping_add(2123130290u32);
    let mut v4269: u32 = v4268.wrapping_sub(v4267);
    let mut v4270: u32 = v4269 ^ 2676843939u32;
    let mut v4271: u32 = v4270 << 1 as u64;
    let mut v4272: u32 = v4271 & 1073873990u32;
    let mut v4273: u32 = v4270.wrapping_add(3020927523u32);
    let mut v4274: u32 = v4273.wrapping_sub(v4272);
    let mut v4275: u32 = v4220 ^ 1952527486u32;
    let mut v4276: u32 = v4275.wrapping_mul(6419u32);
    let mut v4277: u32 = v4276 ^ 4259282940u32;
    let mut v4278: u32 = v4275.wrapping_mul(12838u32);
    let mut v4279: u32 = v4278 & 2076114936u32;
    let mut v4280: u32 = v4277.wrapping_add(68607407u32);
    let mut v4281: u32 = v4280.wrapping_add(v4279);
    let mut v4282: u64 = v4281 as u64;
    let mut v4283: u64 = v4282
        .wrapping_mul(125400505 as u64);
    let mut v4284: u64 = v4283 >> 40 as u64;
    let mut v4285: u32 = v4284 as u32;
    let mut v4286: u32 = v4285.wrapping_mul(4294958528u32);
    let mut v4287: u32 = v4286.wrapping_add(v4281);
    let mut v4288: u64 = v4287 as u64;
    let mut v4289: u32 = v4274 ^ 1427026593u32;
    let mut v4290: u32 = v4289.wrapping_mul(6419u32);
    let mut v4291: u32 = v4290 ^ 333698847u32;
    let mut v4292: u32 = v4289.wrapping_mul(12838u32);
    let mut v4293: u32 = v4292 & 667397694u32;
    let mut v4294: u32 = v4291.wrapping_add(3979357191u32);
    let mut v4295: u32 = v4294.wrapping_add(v4293);
    let mut v4296: u64 = v4295 as u64;
    let mut v4297: u64 = v4296
        .wrapping_mul(125400505 as u64);
    let mut v4298: u64 = v4297 >> 40 as u64;
    let mut v4299: u32 = v4298 as u32;
    let mut v4300: u32 = v4299.wrapping_mul(4294958528u32);
    let mut v4301: u32 = v4300.wrapping_add(v4295);
    let mut v4302: u64 = v4301 as u64;
    prefix_write_sized::<4>(ctx, (*s).v239, (*s).v4164);
    let mut v4304: u32 = v4208 & 255u32;
    let mut v4305: u64 = (*s)
        .v4157
        .wrapping_add(5553 as u64);
    prefix_write_sized::<1>(ctx, v4305, 229 as u64);
    let mut v4307: u64 = v4249 << 2 as u64;
    let mut v4308: u64 = v4307.wrapping_add((*s).v4198);
    let mut v4309: u64 = prefix_read_sized::<4>(ctx, v4308);
    let mut v4310: u64 = (*s).v3995 >> 24 as u64;
    let mut v4311: u64 = v4310 ^ (58 as u64);
    let mut v4312: u64 = v4311
        .wrapping_mul(6419 as u64);
    let mut v4313: u64 = v4312 ^ (1467408351 as u64);
    let mut v4314: u64 = v4311
        .wrapping_mul(12838 as u64);
    let mut v4315: u64 = v4314 & (2998206 as u64);
    let mut v4316: u64 = v4315.wrapping_add(v4313);
    let mut v4317: u32 = v4316 as u32;
    let mut v4318: u32 = v4317.wrapping_add(2847290951u32);
    let mut v4319: u64 = v4318 as u64;
    let mut v4320: u64 = v4319
        .wrapping_mul(125400505 as u64);
    let mut v4321: u64 = v4320 >> 40 as u64;
    let mut v4322: u32 = v4321 as u32;
    let mut v4323: u32 = v4322.wrapping_mul(4294958528u32);
    let mut v4324: u32 = v4323.wrapping_add(v4318);
    let mut v4325: u64 = v4324 as u64;
    let mut v4326: u32 = v4261 ^ 2850403776u32;
    let mut v4327: u32 = v4326.wrapping_mul(6419u32);
    let mut v4328: u32 = v4327 ^ 3178192359u32;
    let mut v4329: u32 = v4326.wrapping_mul(12838u32);
    let mut v4330: u32 = v4329 & 2061417422u32;
    let mut v4331: u32 = v4330.wrapping_add(1141449573u32);
    let mut v4332: u32 = v4331.wrapping_add(v4328);
    let mut v4333: u64 = v4332 as u64;
    let mut v4334: u64 = v4333
        .wrapping_mul(125400505 as u64);
    let mut v4335: u64 = v4334 >> 40 as u64;
    let mut v4336: u32 = v4335 as u32;
    let mut v4337: u32 = v4336.wrapping_mul(4294958528u32);
    let mut v4338: u32 = v4337.wrapping_add(v4332);
    let mut v4339: u64 = v4338 as u64;
    let mut v4340: u64 = prefix_read_sized::<4>(ctx, (*s).v289);
    let mut v4341: u32 = v4340 as u32;
    let mut v4342: u32 = (v4341 as u64 >> 8 as u64)
        as u32;
    let mut v4343: u32 = v4342 & 255u32;
    let mut v4344: u32 = v4343 ^ 187u32;
    let mut v4345: u32 = v4344 << 1 as u64;
    let mut v4346: u32 = v4345 & 148u32;
    let mut v4347: u32 = v4344.wrapping_add(441473610u32);
    let mut v4348: u32 = v4347.wrapping_sub(v4346);
    let mut v4349: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550064 as u64);
    let mut v4350: u64 = prefix_read_sized::<4>(ctx, v4349);
    let mut v4351: u64 = v4350 ^ v4309;
    let mut v4352: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v4353: u64 = v4288 << 2 as u64;
    let mut v4354: u64 = v4353.wrapping_add(v4352);
    let mut v4355: u64 = prefix_read_sized::<4>(ctx, v4354);
    let mut v4356: u64 = v4351 ^ v4355;
    let mut v4357: u64 = v4302 << 2 as u64;
    let mut v4358: u64 = v4357.wrapping_add(v4352);
    let mut v4359: u64 = prefix_read_sized::<4>(ctx, v4358);
    let mut v4360: u64 = v4356 ^ v4359;
    let mut v4361: u64 = v4339 << 2 as u64;
    let mut v4362: u64 = v4352.wrapping_add(v4361);
    let mut v4363: u64 = prefix_read_sized::<4>(ctx, v4362);
    let mut v4364: u64 = v4360 ^ v4363;
    let mut v4365: u64 = v4364 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, (*s).v142, v4365);
    let mut v4367: u32 = v4348 ^ 2790544148u32;
    let mut v4368: u32 = v4367 << 1 as u64;
    let mut v4369: u32 = v4368 & 2013795272u32;
    let mut v4370: u32 = v4367.wrapping_add(4266130916u32);
    let mut v4371: u32 = v4370.wrapping_sub(v4369);
    let mut v4372: u32 = v4304 ^ 92u32;
    let mut v4373: u32 = v4372 << 1 as u64;
    let mut v4374: u32 = v4373 & 308u32;
    let mut v4375: u32 = v4372.wrapping_add(991710362u32);
    let mut v4376: u32 = v4375.wrapping_sub(v4374);
    let mut v4377: u32 = v4376 ^ 326651096u32;
    let mut v4378: u32 = v4377 << 1 as u64;
    let mut v4379: u32 = v4378 & 277348512u32;
    let mut v4380: u32 = v4377.wrapping_add(1330114640u32);
    let mut v4381: u32 = v4380.wrapping_sub(v4379);
    let mut v4382: u32 = v4371 ^ 1111749861u32;
    let mut v4383: u32 = v4382.wrapping_mul(6419u32);
    let mut v4384: u32 = v4383 ^ 3210467398u32;
    let mut v4385: u32 = v4382.wrapping_mul(12838u32);
    let mut v4386: u32 = v4385 & 2125967500u32;
    let mut v4387: u32 = v4384.wrapping_add(1117422949u32);
    let mut v4388: u32 = v4387.wrapping_add(v4386);
    let mut v4389: u64 = v4388 as u64;
    let mut v4390: u64 = v4389
        .wrapping_mul(125400505 as u64);
    let mut v4391: u64 = v4390 >> 40 as u64;
    let mut v4392: u32 = v4391 as u32;
    let mut v4393: u32 = v4392.wrapping_mul(4294958528u32);
    let mut v4394: u32 = v4393.wrapping_add(v4388);
    let mut v4395: u64 = v4394 as u64;
    let mut v4396: u32 = (v4250 as u64 >> 16 as u64)
        as u32;
    let mut v4397: u32 = v4396 & 255u32;
    let mut v4398: u32 = v4397 ^ 90u32;
    let mut v4399: u32 = v4398 << 1 as u64;
    let mut v4400: u32 = v4399 & 40u32;
    let mut v4401: u32 = v4398.wrapping_add(685702164u32);
    let mut v4402: u32 = v4401.wrapping_sub(v4400);
    let mut v4403: u32 = v4402 ^ 408743224u32;
    let mut v4404: u32 = v4403 << 1 as u64;
    let mut v4405: u32 = v4404 & 16788878u32;
    let mut v4406: u32 = v4403.wrapping_add(1207506631u32);
    let mut v4407: u32 = v4406.wrapping_sub(v4405);
    let mut v4408: u32 = v4234 ^ 952028614u32;
    let mut v4409: u32 = v4408.wrapping_mul(6419u32);
    let mut v4410: u32 = v4409 ^ 245723135u32;
    let mut v4411: u32 = v4408.wrapping_mul(12838u32);
    let mut v4412: u32 = v4411 & 491446270u32;
    let mut v4413: u32 = v4410.wrapping_add(4067332903u32);
    let mut v4414: u32 = v4413.wrapping_add(v4412);
    let mut v4415: u64 = v4414 as u64;
    let mut v4416: u64 = v4415
        .wrapping_mul(125400505 as u64);
    let mut v4417: u64 = v4416 >> 40 as u64;
    let mut v4418: u32 = v4417 as u32;
    let mut v4419: u32 = v4418.wrapping_mul(4294958528u32);
    let mut v4420: u32 = v4419.wrapping_add(v4414);
    let mut v4421: u64 = v4420 as u64;
    let mut v4422: u32 = v4381 ^ 1730408560u32;
    let mut v4423: u32 = v4422.wrapping_mul(6419u32);
    let mut v4424: u32 = v4423 ^ 1246493551u32;
    let mut v4425: u32 = v4422.wrapping_mul(12838u32);
    let mut v4426: u32 = v4425 & 345503454u32;
    let mut v4427: u32 = v4424.wrapping_add(3073148381u32);
    let mut v4428: u32 = v4427.wrapping_add(v4426);
    let mut v4429: u64 = v4428 as u64;
    let mut v4430: u64 = v4429
        .wrapping_mul(125400505 as u64);
    let mut v4431: u64 = v4430 >> 40 as u64;
    let mut v4432: u32 = v4431 as u32;
    let mut v4433: u32 = v4432.wrapping_mul(4294958528u32);
    let mut v4434: u32 = v4433.wrapping_add(v4428);
    let mut v4435: u64 = v4434 as u64;
    let mut v4436: u64 = prefix_read_sized::<4>(ctx, (*s).v289);
    let mut v4437: u64 = v4325 << 2 as u64;
    let mut v4438: u64 = v4352.wrapping_add(v4437);
    let mut v4439: u64 = prefix_read_sized::<4>(ctx, v4438);
    (*s).v4440 = (*s)
        .v8
        .wrapping_add(18446744073709551456 as u64);
    let mut v4441: u64 = prefix_read_sized::<8>(ctx, (*s).v4440);
    let mut v4442: u64 = v4441
        .wrapping_add(577 as u64);
    prefix_write_sized::<1>(ctx, v4442, 31 as u64);
    let mut v4444: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v4445: u64 = v4435 << 2 as u64;
    let mut v4446: u64 = v4444.wrapping_add(v4445);
    let mut v4447: u64 = prefix_read_sized::<4>(ctx, v4446);
    let mut v4448: u64 = v4395 << 2 as u64;
    let mut v4449: u64 = v4448.wrapping_add(v4352);
    let mut v4450: u64 = prefix_read_sized::<4>(ctx, v4449);
    let mut v4451: u64 = v4421 << 2 as u64;
    let mut v4452: u64 = v4451.wrapping_add(v4352);
    let mut v4453: u64 = prefix_read_sized::<4>(ctx, v4452);
    let mut v4454: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550120 as u64);
    let mut v4455: u64 = prefix_read_sized::<4>(ctx, v4454);
    let mut v4456: u32 = v4407 ^ 2004551639u32;
    let mut v4457: u32 = v4456.wrapping_mul(6419u32);
    let mut v4458: u32 = v4457 ^ 1063976957u32;
    let mut v4459: u32 = v4456.wrapping_mul(12838u32);
    let mut v4460: u32 = v4459 & 2127953914u32;
    let mut v4461: u32 = v4460.wrapping_add(3249079081u32);
    let mut v4462: u32 = v4461.wrapping_add(v4458);
    let mut v4463: u64 = v4462 as u64;
    let mut v4464: u64 = v4463
        .wrapping_mul(125400505 as u64);
    let mut v4465: u64 = v4464 >> 40 as u64;
    let mut v4466: u32 = v4465 as u32;
    let mut v4467: u32 = v4466.wrapping_mul(4294958528u32);
    let mut v4468: u32 = v4467.wrapping_add(v4462);
    let mut v4469: u64 = v4468 as u64;
    let mut v4470: u64 = prefix_read_sized::<4>(ctx, (*s).v226);
    let mut v4471: u64 = v4469 << 2 as u64;
    let mut v4472: u64 = v4444.wrapping_add(v4471);
    let mut v4473: u64 = prefix_read_sized::<4>(ctx, v4472);
    let mut v4474: u64 = v4473 & (4294967040 as u64);
    let mut v4475: u32 = v4470 as u32;
    let mut v4476: u32 = (v4475 as u64 >> 8 as u64)
        as u32;
    let mut v4477: u32 = v4476 & 255u32;
    let mut v4478: u32 = v4477 ^ 244u32;
    let mut v4479: u32 = v4478 << 1 as u64;
    let mut v4480: u32 = v4479 & 296u32;
    let mut v4481: u32 = v4478.wrapping_add(670214548u32);
    let mut v4482: u32 = v4481.wrapping_sub(v4480);
    let mut v4483: u32 = v4482 ^ 104578308u32;
    let mut v4484: u32 = v4483 << 1 as u64;
    let mut v4485: u32 = v4484 & 1083312716u32;
    let mut v4486: u32 = v4483.wrapping_add(543147302u32);
    let mut v4487: u32 = v4486.wrapping_sub(v4485);
    let mut v4488: u32 = v4453 as u32;
    let mut v4489: u32 = v4488 ^ 1307565876u32;
    let mut v4490: u64 = v4455 ^ v4439;
    let mut v4491: u32 = v4490 as u32;
    let mut v4492: u32 = v4491 ^ 1004912220u32;
    let mut v4493: u32 = v4492 & v4489;
    let mut v4494: u32 = v4493 << 1 as u64;
    let mut v4495: u32 = v4494 & 1240572136u32;
    let mut v4496: u32 = v4493.wrapping_sub(v4495);
    let mut v4497: u32 = v4496 << 1 as u64;
    let mut v4498: u32 = v4497.wrapping_add(3388055784u32);
    let mut v4499: u32 = v4498 ^ 906911510u32;
    let mut v4500: u32 = v4499.wrapping_add(2u32);
    let mut v4501: u32 = v4500 << 1 as u64;
    let mut v4502: u32 = v4501 & 3170729236u32;
    let mut v4503: u32 = v4492.wrapping_add(v4489);
    let mut v4504: u32 = v4503 << 1 as u64;
    let mut v4505: u32 = v4504 & 4261249022u32;
    let mut v4506: u32 = v4503 ^ 2130624511u32;
    let mut v4507: u32 = v4505.wrapping_add(v4506);
    let mut v4508: u32 = v4500 ^ 1585364619u32;
    let mut v4509: u32 = v4507.wrapping_add(v4508);
    let mut v4510: u32 = v4509.wrapping_add(v4502);
    let mut v4511: u32 = v4510 << 1 as u64;
    let mut v4512: u32 = v4511.wrapping_add(1157956332u32);
    let mut v4513: u32 = v4512 & 2118700514u32;
    let mut v4514: u64 = v4450 ^ v4447;
    let mut v4515: u32 = v4514 as u32;
    let mut v4516: u32 = v4436 as u32;
    let mut v4517: u32 = v4516 & 255u32;
    let mut v4518: u64 = (*s).v4164 >> 24 as u64;
    let mut v4519: u64 = v4518 ^ (125 as u64);
    let mut v4520: u64 = v4519
        .wrapping_mul(12838 as u64);
    let mut v4521: u64 = v4520 & (4191806 as u64);
    let mut v4522: u64 = v4519
        .wrapping_mul(6419 as u64);
    let mut v4523: u64 = v4522 ^ (3019897631 as u64);
    let mut v4524: u64 = v4521.wrapping_add(v4523);
    let mut v4525: u32 = v4524 as u32;
    let mut v4526: u32 = v4525.wrapping_add(1294801671u32);
    let mut v4527: u64 = v4526 as u64;
    let mut v4528: u64 = v4527
        .wrapping_mul(125400505 as u64);
    let mut v4529: u64 = v4528 >> 40 as u64;
    let mut v4530: u32 = v4529 as u32;
    let mut v4531: u32 = v4530.wrapping_mul(4294958528u32);
    let mut v4532: u32 = v4531.wrapping_add(v4526);
    let mut v4533: u64 = v4532 as u64;
    let mut v4534: u64 = v4473 << 32 as u64;
    let mut v4535: u64 = v4534 | v4474;
    let mut v4536: u64 = v4535 >> 8 as u64;
    let mut v4537: u32 = v4536 as u32;
    let mut v4538: u32 = v4537 ^ 877522911u32;
    let mut v4539: u32 = v4510.wrapping_add(1638328423u32);
    let mut v4540: u32 = v4539.wrapping_sub(v4513);
    let mut v4541: u32 = v4540 ^ v4515;
    let mut v4542: u32 = v4517 ^ 7u32;
    let mut v4543: u32 = v4542 << 1 as u64;
    let mut v4544: u32 = v4543 & 328u32;
    let mut v4545: u32 = v4542.wrapping_add(486412452u32);
    let mut v4546: u32 = v4545.wrapping_sub(v4544);
    let mut v4547: u32 = v4546 ^ 149816964u32;
    let mut v4548: u32 = v4547 << 1 as u64;
    let mut v4549: u32 = v4548 & 536874556u32;
    let mut v4550: u32 = v4547.wrapping_add(327296798u32);
    let mut v4551: u32 = v4550.wrapping_sub(v4549);
    let mut v4552: u64 = prefix_read_sized::<1>(ctx, (*s).v226);
    let mut v4553: u32 = v4552 as u32;
    let mut v4554: u32 = v4553 & 255u32;
    let mut v4555: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4538 as u64
    } else {
        (v4538 as u64)
            << (8 as u64 & 31 as u64)
            | v4538 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4556: u64 = v4533 << 2 as u64;
    let mut v4557: u64 = v4444.wrapping_add(v4556);
    let mut v4558: u64 = prefix_read_sized::<4>(ctx, v4557);
    let mut v4559: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550552 as u64);
    let mut v4560: u64 = prefix_read_sized::<4>(ctx, v4559);
    let mut v4561: u64 = v4560 ^ v4558;
    let mut v4562: u32 = v4561 as u32;
    let mut v4563: u32 = v4555 ^ v4562;
    let mut v4564: u32 = v4551 ^ 127021340u32;
    let mut v4565: u32 = v4564.wrapping_mul(6419u32);
    let mut v4566: u32 = v4565 ^ 4251901950u32;
    let mut v4567: u32 = v4564.wrapping_mul(12838u32);
    let mut v4568: u32 = v4567 & 2061352956u32;
    let mut v4569: u32 = v4568.wrapping_add(67739982u32);
    let mut v4570: u32 = v4569.wrapping_add(v4566);
    let mut v4571: u64 = v4570 as u64;
    let mut v4572: u64 = v4571
        .wrapping_mul(125400505 as u64);
    let mut v4573: u64 = v4572 >> 40 as u64;
    let mut v4574: u32 = v4573 as u32;
    let mut v4575: u32 = v4574.wrapping_mul(4294958528u32);
    let mut v4576: u32 = v4575.wrapping_add(v4570);
    let mut v4577: u64 = v4576 as u64;
    let mut v4578: u32 = v4487 ^ 26661166u32;
    let mut v4579: u32 = v4578.wrapping_mul(6419u32);
    let mut v4580: u32 = v4579 ^ 4261277625u32;
    let mut v4581: u32 = v4578.wrapping_mul(12838u32);
    let mut v4582: u32 = v4581 & 2080104306u32;
    let mut v4583: u32 = v4582.wrapping_add(66612722u32);
    let mut v4584: u32 = v4583.wrapping_add(v4580);
    let mut v4585: u64 = v4584 as u64;
    let mut v4586: u64 = v4585
        .wrapping_mul(125400505 as u64);
    let mut v4587: u64 = v4586 >> 40 as u64;
    let mut v4588: u32 = v4587 as u32;
    let mut v4589: u32 = v4588.wrapping_mul(4294958528u32);
    let mut v4590: u32 = v4589.wrapping_add(v4584);
    let mut v4591: u64 = v4590 as u64;
    let mut v4592: u64 = v4436 >> 24 as u64;
    let mut v4593: u64 = v4592 & (255 as u64);
    let mut v4594: u64 = v4593 ^ (38 as u64);
    let mut v4595: u64 = v4594
        .wrapping_mul(6419 as u64);
    let mut v4596: u64 = v4595 ^ (4156243838 as u64);
    let mut v4597: u64 = v4594
        .wrapping_mul(12838 as u64);
    let mut v4598: u64 = v4597 & (3571452 as u64);
    let mut v4599: u64 = v4598.wrapping_add(v4596);
    let mut v4600: u32 = v4599 as u32;
    let mut v4601: u32 = v4600.wrapping_add(158455464u32);
    let mut v4602: u64 = v4601 as u64;
    let mut v4603: u64 = v4602
        .wrapping_mul(125400505 as u64);
    let mut v4604: u64 = v4603 >> 40 as u64;
    let mut v4605: u32 = v4604 as u32;
    let mut v4606: u32 = v4605.wrapping_mul(4294958528u32);
    let mut v4607: u32 = v4606.wrapping_add(v4601);
    let mut v4608: u64 = v4607 as u64;
    let mut v4609: u64 = prefix_read_sized::<4>(ctx, (*s).v239);
    let mut v4610: u32 = v4609 as u32;
    let mut v4611: u32 = (v4610 as u64 >> 16 as u64)
        as u32;
    let mut v4612: u32 = v4611 & 255u32;
    let mut v4613: u32 = v4612 ^ 126u32;
    let mut v4614: u32 = v4613 << 1 as u64;
    let mut v4615: u32 = v4614 & 324u32;
    let mut v4616: u32 = v4613.wrapping_add(471138978u32);
    let mut v4617: u32 = v4616.wrapping_sub(v4615);
    let mut v4618: u32 = v4617 ^ 76874347u32;
    let mut v4619: u32 = v4618 << 1 as u64;
    let mut v4620: u32 = v4619 & 822083968u32;
    let mut v4621: u32 = v4618.wrapping_add(428616896u32);
    let mut v4622: u32 = v4621.wrapping_sub(v4620);
    let mut v4623: u64 = (*s).v3995 >> 8 as u64;
    let mut v4624: u32 = v4623 as u32;
    let mut v4625: u32 = v4624 & 255u32;
    let mut v4626: u32 = v4625 ^ 218u32;
    let mut v4627: u32 = v4626 << 1 as u64;
    let mut v4628: u32 = v4627 & 412u32;
    let mut v4629: u32 = v4626.wrapping_add(334351310u32);
    let mut v4630: u32 = v4629.wrapping_sub(v4628);
    let mut v4631: u32 = v4630 ^ 57499493u32;
    let mut v4632: u32 = v4631 << 1 as u64;
    let mut v4633: u32 = v4632 & 536937694u32;
    let mut v4634: u32 = v4631.wrapping_add(1414316655u32);
    let mut v4635: u32 = v4634.wrapping_sub(v4633);
    let mut v4636: u64 = prefix_read_sized::<8>(ctx, (*s).v151);
    let mut v4637: u64 = v4636
        .wrapping_add(3505 as u64);
    prefix_write_sized::<1>(ctx, v4637, 105 as u64);
    let mut v4639: u64 = v4577 << 2 as u64;
    let mut v4640: u64 = v4639.wrapping_add(v4444);
    let mut v4641: u64 = prefix_read_sized::<4>(ctx, v4640);
    let mut v4642: u32 = v4641 as u32;
    let mut v4643: u32 = v4563 ^ v4642;
    let mut v4644: u32 = v4622 ^ 17575120u32;
    let mut v4645: u32 = v4644.wrapping_mul(6419u32);
    let mut v4646: u32 = v4645 ^ 3621518907u32;
    let mut v4647: u32 = v4644.wrapping_mul(12838u32);
    let mut v4648: u32 = v4647 & 800586870u32;
    let mut v4649: u32 = v4646.wrapping_add(691537131u32);
    let mut v4650: u32 = v4649.wrapping_add(v4648);
    let mut v4651: u64 = v4650 as u64;
    let mut v4652: u64 = v4651
        .wrapping_mul(125400505 as u64);
    let mut v4653: u64 = v4652 >> 40 as u64;
    let mut v4654: u32 = v4653 as u32;
    let mut v4655: u32 = v4654.wrapping_mul(4294958528u32);
    let mut v4656: u32 = v4655.wrapping_add(v4650);
    let mut v4657: u64 = v4656 as u64;
    let mut v4658: u64 = v4591 << 2 as u64;
    let mut v4659: u64 = v4658.wrapping_add(v4444);
    let mut v4660: u64 = prefix_read_sized::<4>(ctx, v4659);
    let mut v4661: u32 = v4660 as u32;
    let mut v4662: u32 = v4643 ^ v4661;
    let mut v4663: u64 = v4662 as u64;
    prefix_write_sized::<4>(ctx, (*s).v226, v4663);
    let mut v4665: u64 = prefix_read_sized::<4>(ctx, (*s).v142);
    let mut v4666: u64 = v4665 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, (*s).v289, v4666);
    let mut v4668: u64 = v4665 >> 8 as u64;
    let mut v4669: u64 = v4668 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v239, v4669);
    let mut v4671: u32 = v4665 as u32;
    let mut v4672: u32 = v4671 & 255u32;
    let mut v4673: u64 = v4608 << 2 as u64;
    let mut v4674: u64 = v4673.wrapping_add(v4444);
    let mut v4675: u64 = prefix_read_sized::<4>(ctx, v4674);
    let mut v4676: u32 = v4554 ^ 229u32;
    let mut v4677: u32 = v4676 << 1 as u64;
    let mut v4678: u32 = v4677 & 418u32;
    let mut v4679: u32 = v4676.wrapping_add(541097937u32);
    let mut v4680: u32 = v4679.wrapping_sub(v4678);
    let mut v4681: u32 = v4680 ^ 147161063u32;
    let mut v4682: u32 = v4681 << 1 as u64;
    let mut v4683: u32 = v4682 & 1361934444u32;
    let mut v4684: u32 = v4681.wrapping_add(1754709046u32);
    let mut v4685: u32 = v4684.wrapping_sub(v4683);
    let mut v4686: u32 = v4624 << 1 as u64;
    let mut v4687: u32 = v4686 ^ 2u32;
    let mut v4688: u32 = v4624 << 2 as u64;
    let mut v4689: u32 = v4688 & 8u32;
    let mut v4690: u32 = v4687.wrapping_sub(v4689);
    let mut v4691: u32 = v4690.wrapping_add(4u32);
    let mut v4692: u32 = v4691 & 18u32;
    let mut v4693: u32 = v4692 ^ 1724884471u32;
    let mut v4694: u32 = v4692 << 1 as u64;
    let mut v4695: u32 = v4635 ^ 1154237046u32;
    let mut v4696: u32 = v4694 | 2570082825u32;
    let mut v4697: u32 = v4696.wrapping_add(v4693);
    let mut v4698: u32 = v4697.wrapping_add(v4695);
    let mut v4699: u32 = v4698 ^ 4001365439u32;
    let mut v4700: u32 = v4698 << 1 as u64;
    let mut v4701: u32 = v4700 & 3707763582u32;
    let mut v4702: u32 = v4701.wrapping_add(v4699);
    let mut v4703: u32 = v4685 ^ 1075035198u32;
    let mut v4704: u32 = v4703.wrapping_mul(6419u32);
    let mut v4705: u32 = v4704 ^ 1585413114u32;
    let mut v4706: u32 = v4703.wrapping_mul(12838u32);
    let mut v4707: u32 = v4706 & 3170826228u32;
    let mut v4708: u32 = v4705.wrapping_add(2734228818u32);
    let mut v4709: u32 = v4708.wrapping_add(v4707);
    let mut v4710: u64 = v4709 as u64;
    let mut v4711: u64 = v4710
        .wrapping_mul(125400505 as u64);
    let mut v4712: u64 = v4711 >> 40 as u64;
    let mut v4713: u32 = v4712 as u32;
    let mut v4714: u32 = v4713.wrapping_mul(4294958528u32);
    let mut v4715: u32 = v4714.wrapping_add(v4709);
    let mut v4716: u64 = v4715 as u64;
    let mut v4717: u32 = v4702.wrapping_mul(6419u32);
    let mut v4718: u32 = v4717.wrapping_add(3434644435u32);
    let mut v4719: u64 = v4718 as u64;
    let mut v4720: u64 = v4719
        .wrapping_mul(125400505 as u64);
    let mut v4721: u64 = v4720 >> 40 as u64;
    let mut v4722: u32 = v4721 as u32;
    let mut v4723: u32 = v4722.wrapping_mul(4294958528u32);
    let mut v4724: u32 = v4723.wrapping_add(v4718);
    let mut v4725: u64 = v4724 as u64;
    let mut v4726: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550816 as u64);
    let mut v4727: u64 = prefix_read_sized::<4>(ctx, v4726);
    let mut v4728: u64 = v4727 ^ v4675;
    let mut v4729: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v4730: u64 = v4729
        .wrapping_add(1974 as u64);
    prefix_write_sized::<1>(ctx, v4730, 240 as u64);
    let mut v4732: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v4733: u64 = v4657 << 2 as u64;
    let mut v4734: u64 = v4733.wrapping_add(v4732);
    let mut v4735: u64 = prefix_read_sized::<4>(ctx, v4734);
    let mut v4736: u64 = v4728 ^ v4735;
    let mut v4737: u64 = v4716 << 2 as u64;
    let mut v4738: u64 = v4737.wrapping_add(v4732);
    let mut v4739: u64 = prefix_read_sized::<4>(ctx, v4738);
    let mut v4740: u64 = v4736 ^ v4739;
    let mut v4741: u64 = v4725 << 2 as u64;
    let mut v4742: u64 = v4732.wrapping_add(v4741);
    let mut v4743: u64 = prefix_read_sized::<4>(ctx, v4742);
    let mut v4744: u64 = v4740 ^ v4743;
    let mut v4745: u64 = v4744 & (4294967295 as u64);
    (*s).v4746 = (*s)
        .v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v4747: u64 = prefix_read_sized::<8>(ctx, (*s).v4746);
    let mut v4748: u64 = v4747
        .wrapping_add(1988 as u64);
    prefix_write_sized::<1>(ctx, v4748, 97 as u64);
    let mut v4750: u64 = v4729
        .wrapping_add(3696 as u64);
    prefix_write_sized::<1>(ctx, v4750, 77 as u64);
    let mut v4752: u64 = v4729
        .wrapping_add(5213 as u64);
    prefix_write_sized::<1>(ctx, v4752, 25 as u64);
    let mut v4754: u64 = v4666 >> 24 as u64;
    let mut v4755: u32 = v4754 as u32;
    let mut v4756: u32 = v4755 ^ 96u32;
    let mut v4757: u32 = v4756.wrapping_mul(6419u32);
    let mut v4758: u32 = v4757 ^ 4143669215u32;
    let mut v4759: u32 = v4756.wrapping_mul(12838u32);
    let mut v4760: u32 = v4759 & 3588030u32;
    let mut v4761: u32 = v4760.wrapping_add(172679770u32);
    let mut v4762: u32 = v4761.wrapping_add(v4758);
    let mut v4763: u64 = v4762 as u64;
    let mut v4764: u64 = v4763
        .wrapping_mul(125400505 as u64);
    let mut v4765: u64 = v4764 >> 40 as u64;
    let mut v4766: u32 = v4765 as u32;
    let mut v4767: u32 = v4766.wrapping_mul(4294958528u32);
    let mut v4768: u32 = v4767.wrapping_add(v4762);
    let mut v4769: u64 = v4768 as u64;
    let mut v4770: u64 = v4745 >> 16 as u64;
    let mut v4771: u32 = v4770 as u32;
    let mut v4772: u32 = v4771 & 255u32;
    let mut v4773: u32 = v4772 ^ 198u32;
    let mut v4774: u32 = v4773 << 1 as u64;
    let mut v4775: u32 = v4774 & 130u32;
    let mut v4776: u32 = v4773.wrapping_add(528705u32);
    let mut v4777: u32 = v4776.wrapping_sub(v4775);
    let mut v4778: u32 = v4777 ^ 61507u32;
    let mut v4779: u32 = v4778 << 1 as u64;
    let mut v4780: u32 = v4779 & 1123282u32;
    let mut v4781: u32 = v4778.wrapping_add(1541050857u32);
    let mut v4782: u32 = v4781.wrapping_sub(v4780);
    let mut v4783: u32 = v4771 << 1 as u64;
    let mut v4784: u32 = v4783 ^ 8u32;
    let mut v4785: u32 = v4744 as u32;
    let mut v4786: u32 = (v4785 as u64 >> 14 as u64)
        as u32;
    let mut v4787: u32 = v4786 & 4u32;
    let mut v4788: u32 = v4784.wrapping_sub(v4787);
    let mut v4789: u32 = v4788.wrapping_mul(6u32);
    let mut v4790: u32 = v4788.wrapping_add(3u32);
    let mut v4791: u32 = v4790 & 14u32;
    let mut v4792: u32 = v4789 & 4u32;
    let mut v4793: u64 = prefix_read_sized::<4>(ctx, (*s).v226);
    let mut v4794: u32 = v4793 as u32;
    let mut v4795: u32 = (v4794 as u64 >> 8 as u64)
        as u32;
    let mut v4796: u32 = v4795 & 255u32;
    let mut v4797: u32 = v4796 ^ 47u32;
    let mut v4798: u32 = v4797 << 1 as u64;
    let mut v4799: u32 = v4798 & 12u32;
    let mut v4800: u32 = v4797.wrapping_add(125441286u32);
    let mut v4801: u32 = v4800.wrapping_sub(v4799);
    let mut v4802: u32 = v4801 ^ 56513870u32;
    let mut v4803: u32 = v4802 << 1 as u64;
    let mut v4804: u32 = v4803 & 4195526u32;
    let mut v4805: u32 = v4802.wrapping_add(1790052963u32);
    let mut v4806: u32 = v4805.wrapping_sub(v4804);
    let mut v4807: u32 = (v4541 as u64 >> 24 as u64)
        as u32;
    let mut v4808: u32 = (v4541 as u64 >> 23 as u64)
        as u32;
    let mut v4809: u32 = v4808 & 6u32;
    let mut v4810: u32 = v4807 ^ 3388u32;
    let mut v4811: u32 = v4809 << 1 as u64;
    let mut v4812: u32 = v4811 ^ 12u32;
    let mut v4813: u32 = v4809.wrapping_add(4294967290u32);
    let mut v4814: u32 = v4813.wrapping_add(v4810);
    let mut v4815: u32 = v4814.wrapping_add(v4812);
    let mut v4816: u32 = v4815 ^ 1038942103u32;
    let mut v4817: u32 = v4815 << 1 as u64;
    let mut v4818: u32 = v4817 & 16174u32;
    let mut v4819: u32 = v4818.wrapping_add(v4816);
    let mut v4820: u32 = v4782 ^ 1540514790u32;
    let mut v4821: u32 = v4791.wrapping_add(4294967294u32);
    let mut v4822: u32 = v4821.wrapping_add(v4792);
    let mut v4823: u32 = v4822.wrapping_add(v4820);
    let mut v4824: u32 = v4823 ^ 1924904942u32;
    let mut v4825: u32 = v4823 << 1 as u64;
    let mut v4826: u32 = v4825 & 3849809884u32;
    let mut v4827: u32 = v4826.wrapping_add(v4824);
    let mut v4828: u32 = v4541 & 255u32;
    let mut v4829: u32 = v4828 ^ 169u32;
    let mut v4830: u32 = v4829 << 1 as u64;
    let mut v4831: u32 = v4830 & 406u32;
    let mut v4832: u32 = v4829.wrapping_add(4083363787u32);
    let mut v4833: u32 = v4832.wrapping_sub(v4831);
    let mut v4834: u32 = v4833 ^ 1902359507u32;
    let mut v4835: u32 = v4834 << 1 as u64;
    let mut v4836: u32 = v4835 & 67139374u32;
    let mut v4837: u32 = v4834.wrapping_add(4286806935u32);
    let mut v4838: u32 = v4837.wrapping_sub(v4836);
    let mut v4839: u32 = v4827.wrapping_mul(6419u32);
    let mut v4840: u32 = v4839.wrapping_add(656087894u32);
    let mut v4841: u64 = v4840 as u64;
    let mut v4842: u64 = v4841
        .wrapping_mul(125400505 as u64);
    let mut v4843: u64 = v4842 >> 40 as u64;
    let mut v4844: u32 = v4843 as u32;
    let mut v4845: u32 = v4844.wrapping_mul(4294958528u32);
    let mut v4846: u32 = v4845.wrapping_add(v4840);
    let mut v4847: u64 = v4846 as u64;
    let mut v4848: u32 = (v4785 as u64 >> 8 as u64)
        as u32;
    let mut v4849: u32 = v4848 & 255u32;
    let mut v4850: u32 = v4849 ^ 242u32;
    let mut v4851: u32 = v4850 << 1 as u64;
    let mut v4852: u32 = v4851 & 334u32;
    let mut v4853: u32 = v4850.wrapping_add(491627687u32);
    let mut v4854: u32 = v4853.wrapping_sub(v4852);
    let mut v4855: u32 = v4854 ^ 2151987430u32;
    let mut v4856: u32 = v4855 << 1 as u64;
    let mut v4857: u32 = v4856 & 840053118u32;
    let mut v4858: u32 = v4855.wrapping_add(3140450495u32);
    let mut v4859: u32 = v4858.wrapping_sub(v4857);
    let mut v4860: u32 = (v4541 as u64 >> 8 as u64)
        as u32;
    let mut v4861: u32 = v4860 & 255u32;
    let mut v4862: u64 = v4861 as u64;
    prefix_write_sized::<8>(ctx, (*s).v142, v4862);
    let mut v4864: u64 = v4769 << 2 as u64;
    let mut v4865: u64 = v4864.wrapping_add(v4732);
    let mut v4866: u64 = prefix_read_sized::<4>(ctx, v4865);
    let mut v4867: u32 = v4838 ^ 2105796567u32;
    let mut v4868: u32 = v4867.wrapping_mul(6419u32);
    let mut v4869: u32 = v4868 ^ 1308619763u32;
    let mut v4870: u32 = v4867.wrapping_mul(12838u32);
    let mut v4871: u32 = v4870 & 2617239526u32;
    let mut v4872: u32 = v4869.wrapping_add(2992933427u32);
    let mut v4873: u32 = v4872.wrapping_add(v4871);
    let mut v4874: u64 = v4873 as u64;
    let mut v4875: u64 = v4874
        .wrapping_mul(125400505 as u64);
    let mut v4876: u64 = v4875 >> 40 as u64;
    let mut v4877: u32 = v4876 as u32;
    let mut v4878: u32 = v4877.wrapping_mul(4294958528u32);
    let mut v4879: u32 = v4878.wrapping_add(v4873);
    let mut v4880: u64 = v4879 as u64;
    let mut v4881: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550808 as u64);
    let mut v4882: u64 = prefix_read_sized::<4>(ctx, v4881);
    let mut v4883: u64 = v4882 ^ v4866;
    let mut v4884: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v4885: u64 = v4847 << 2 as u64;
    let mut v4886: u64 = v4885.wrapping_add(v4884);
    let mut v4887: u64 = prefix_read_sized::<4>(ctx, v4886);
    let mut v4888: u64 = v4883 ^ v4887;
    let mut v4889: u32 = v4806 ^ 1855343219u32;
    let mut v4890: u32 = v4889.wrapping_mul(6419u32);
    let mut v4891: u32 = v4890 ^ 4240286715u32;
    let mut v4892: u32 = v4889.wrapping_mul(12838u32);
    let mut v4893: u32 = v4892 & 2038122486u32;
    let mut v4894: u32 = v4891.wrapping_add(82641745u32);
    let mut v4895: u32 = v4894.wrapping_add(v4893);
    let mut v4896: u64 = v4895 as u64;
    let mut v4897: u64 = v4896
        .wrapping_mul(125400505 as u64);
    let mut v4898: u64 = v4897 >> 40 as u64;
    let mut v4899: u32 = v4898 as u32;
    let mut v4900: u32 = v4899.wrapping_mul(4294958528u32);
    let mut v4901: u32 = v4900.wrapping_add(v4895);
    let mut v4902: u64 = v4901 as u64;
    let mut v4903: u32 = v4819.wrapping_mul(6419u32);
    let mut v4904: u32 = v4903.wrapping_add(1114851531u32);
    let mut v4905: u64 = v4904 as u64;
    let mut v4906: u64 = v4905
        .wrapping_mul(125400505 as u64);
    let mut v4907: u64 = v4906 >> 40 as u64;
    let mut v4908: u32 = v4907 as u32;
    let mut v4909: u32 = v4908.wrapping_mul(4294958528u32);
    let mut v4910: u32 = v4909.wrapping_add(v4904);
    let mut v4911: u64 = v4910 as u64;
    let mut v4912: u64 = prefix_read_sized::<4>(ctx, (*s).v289);
    let mut v4913: u32 = v4912 as u32;
    let mut v4914: u32 = (v4913 as u64 >> 16 as u64)
        as u32;
    let mut v4915: u32 = v4914 & 255u32;
    let mut v4916: u32 = v4915 ^ 211u32;
    let mut v4917: u32 = v4916 << 1 as u64;
    let mut v4918: u32 = v4917 & 216u32;
    let mut v4919: u32 = v4916.wrapping_add(437301100u32);
    let mut v4920: u32 = v4919.wrapping_sub(v4918);
    let mut v4921: u32 = v4920 ^ 200535764u32;
    let mut v4922: u32 = v4921 << 1 as u64;
    let mut v4923: u32 = v4922 & 25588900u32;
    let mut v4924: u32 = v4921.wrapping_add(1792490066u32);
    let mut v4925: u32 = v4924.wrapping_sub(v4923);
    let mut v4926: u32 = v4859 ^ 640050359u32;
    let mut v4927: u32 = v4926.wrapping_mul(6419u32);
    let mut v4928: u32 = v4927 ^ 1606155099u32;
    let mut v4929: u32 = v4926.wrapping_mul(12838u32);
    let mut v4930: u32 = v4929 & 1064826550u32;
    let mut v4931: u32 = v4928.wrapping_add(2716773361u32);
    let mut v4932: u32 = v4931.wrapping_add(v4930);
    let mut v4933: u64 = v4932 as u64;
    let mut v4934: u64 = v4933
        .wrapping_mul(125400505 as u64);
    let mut v4935: u64 = v4934 >> 40 as u64;
    let mut v4936: u32 = v4935 as u32;
    let mut v4937: u32 = v4936.wrapping_mul(4294958528u32);
    let mut v4938: u32 = v4937.wrapping_add(v4932);
    let mut v4939: u64 = v4938 as u64;
    let mut v4940: u64 = prefix_read_sized::<1>(ctx, (*s).v226);
    let mut v4941: u32 = v4940 as u32;
    let mut v4942: u32 = v4941 & 255u32;
    let mut v4943: u32 = v4942 ^ 171u32;
    let mut v4944: u32 = v4943 << 1 as u64;
    let mut v4945: u32 = v4944 & 392u32;
    let mut v4946: u32 = v4943.wrapping_add(216228292u32);
    let mut v4947: u32 = v4946.wrapping_sub(v4945);
    let mut v4948: u32 = v4947 ^ 114377036u32;
    let mut v4949: u32 = v4948 << 1 as u64;
    let mut v4950: u32 = v4949 & 335564580u32;
    let mut v4951: u32 = v4948.wrapping_add(978184082u32);
    let mut v4952: u32 = v4951.wrapping_sub(v4950);
    let mut v4953: u32 = (v4541 as u64 >> 16 as u64)
        as u32;
    let mut v4954: u32 = v4953 & 255u32;
    let mut v4955: u32 = v4954 ^ 167u32;
    let mut v4956: u32 = v4955 << 1 as u64;
    let mut v4957: u32 = v4956 & 130u32;
    let mut v4958: u32 = v4955.wrapping_add(372000577u32);
    let mut v4959: u32 = v4958.wrapping_sub(v4957);
    let mut v4960: u32 = v4959 ^ 623411009u32;
    let mut v4961: u32 = v4960 << 1 as u64;
    let mut v4962: u32 = v4961 & 1174981654u32;
    let mut v4963: u32 = v4960.wrapping_add(601875979u32);
    let mut v4964: u32 = v4963.wrapping_sub(v4962);
    let mut v4965: u32 = v4952 ^ 813680532u32;
    let mut v4966: u32 = v4965.wrapping_mul(6419u32);
    let mut v4967: u32 = v4966 ^ 2614842350u32;
    let mut v4968: u32 = v4965.wrapping_mul(12838u32);
    let mut v4969: u32 = v4968 & 934717404u32;
    let mut v4970: u32 = v4967.wrapping_add(1686710840u32);
    let mut v4971: u32 = v4970.wrapping_add(v4969);
    let mut v4972: u64 = v4971 as u64;
    let mut v4973: u64 = v4972
        .wrapping_mul(125400505 as u64);
    let mut v4974: u64 = v4973 >> 40 as u64;
    let mut v4975: u32 = v4974 as u32;
    let mut v4976: u32 = v4975.wrapping_mul(4294958528u32);
    let mut v4977: u32 = v4976.wrapping_add(v4971);
    let mut v4978: u64 = v4977 as u64;
    let mut v4979: u32 = v4925 ^ 2067037008u32;
    let mut v4980: u32 = v4979.wrapping_mul(6419u32);
    let mut v4981: u32 = v4980 ^ 1874853311u32;
    let mut v4982: u32 = v4979.wrapping_mul(12838u32);
    let mut v4983: u32 = v4982 & 1602222974u32;
    let mut v4984: u32 = v4981.wrapping_add(2451380934u32);
    let mut v4985: u32 = v4984.wrapping_add(v4983);
    let mut v4986: u64 = v4985 as u64;
    let mut v4987: u64 = v4986
        .wrapping_mul(125400505 as u64);
    let mut v4988: u64 = v4987 >> 40 as u64;
    let mut v4989: u32 = v4988 as u32;
    let mut v4990: u32 = v4989.wrapping_mul(4294958528u32);
    let mut v4991: u32 = v4990.wrapping_add(v4985);
    let mut v4992: u64 = v4991 as u64;
    let mut v4993: u64 = v4902 << 2 as u64;
    let mut v4994: u64 = v4993.wrapping_add(v4884);
    let mut v4995: u64 = prefix_read_sized::<4>(ctx, v4994);
    let mut v4996: u64 = v4888 ^ v4995;
    let mut v4997: u64 = v4880 << 2 as u64;
    let mut v4998: u64 = v4997.wrapping_add(v4884);
    let mut v4999: u64 = prefix_read_sized::<4>(ctx, v4998);
    let mut v5000: u64 = v4996 ^ v4999;
    let mut v5001: u64 = prefix_read_sized::<4>(ctx, (*s).v226);
    let mut v5002: u64 = v4911 << 2 as u64;
    let mut v5003: u64 = v5002.wrapping_add(v4884);
    let mut v5004: u64 = prefix_read_sized::<4>(ctx, v5003);
    let mut v5005: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550448 as u64);
    let mut v5006: u64 = prefix_read_sized::<4>(ctx, v5005);
    let mut v5007: u64 = v5006 ^ v5004;
    let mut v5008: u64 = v4978 << 2 as u64;
    let mut v5009: u64 = v5008.wrapping_add(v4884);
    let mut v5010: u64 = prefix_read_sized::<4>(ctx, v5009);
    let mut v5011: u64 = v5007 ^ v5010;
    let mut v5012: u64 = v4939 << 2 as u64;
    let mut v5013: u64 = v5012.wrapping_add(v4884);
    let mut v5014: u64 = prefix_read_sized::<4>(ctx, v5013);
    let mut v5015: u64 = v5011 ^ v5014;
    let mut v5016: u32 = v5001 as u32;
    let mut v5017: u32 = (v5016 as u64 >> 24 as u64)
        as u32;
    let mut v5018: u32 = v5017 ^ 64u32;
    let mut v5019: u32 = v5018.wrapping_mul(6419u32);
    let mut v5020: u32 = v5019 ^ 4210931582u32;
    let mut v5021: u32 = v5018.wrapping_mul(12838u32);
    let mut v5022: u32 = v5021 & 3895036u32;
    let mut v5023: u32 = v5020.wrapping_add(105417403u32);
    let mut v5024: u32 = v5023.wrapping_add(v5022);
    let mut v5025: u64 = v5024 as u64;
    let mut v5026: u64 = v5025
        .wrapping_mul(125400505 as u64);
    let mut v5027: u64 = v5026 >> 40 as u64;
    let mut v5028: u32 = v5027 as u32;
    let mut v5029: u32 = v5028.wrapping_mul(4294958528u32);
    let mut v5030: u32 = v5029.wrapping_add(v5024);
    let mut v5031: u64 = v5030 as u64;
    let mut v5032: u64 = v4992 << 2 as u64;
    let mut v5033: u64 = v5032.wrapping_add(v4884);
    let mut v5034: u64 = prefix_read_sized::<4>(ctx, v5033);
    let mut v5035: u64 = v5015 ^ v5034;
    let mut v5036: u64 = v5035 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, (*s).v226, v5036);
    let mut v5038: u32 = v4785 & 255u32;
    let mut v5039: u64 = v5031 << 2 as u64;
    let mut v5040: u64 = v5039.wrapping_add(v4884);
    let mut v5041: u64 = prefix_read_sized::<4>(ctx, v5040);
    let mut v5042: u64 = prefix_read_sized::<8>(ctx, (*s).v239);
    let mut v5043: u32 = v5042 as u32;
    let mut v5044: u32 = v5043 ^ 123u32;
    let mut v5045: u32 = v5044 << 1 as u64;
    let mut v5046: u32 = v5045 & 276u32;
    let mut v5047: u32 = v5044.wrapping_add(492936074u32);
    let mut v5048: u32 = v5047.wrapping_sub(v5046);
    let mut v5049: u32 = v5048 ^ 6658819u32;
    let mut v5050: u32 = v5049 << 1 as u64;
    let mut v5051: u32 = v5050 & 34086792u32;
    let mut v5052: u32 = v5049.wrapping_add(554098628u32);
    let mut v5053: u32 = v5052.wrapping_sub(v5051);
    let mut v5054: u32 = v4964 ^ 282844808u32;
    let mut v5055: u32 = v5054.wrapping_mul(6419u32);
    let mut v5056: u32 = v5055 ^ 2137455999u32;
    let mut v5057: u32 = v5054.wrapping_mul(12838u32);
    let mut v5058: u32 = v5057 & 2127428350u32;
    let mut v5059: u32 = v5058.wrapping_add(2188778246u32);
    let mut v5060: u32 = v5059.wrapping_add(v5056);
    let mut v5061: u64 = v5060 as u64;
    let mut v5062: u64 = v5061
        .wrapping_mul(125400505 as u64);
    let mut v5063: u64 = v5062 >> 40 as u64;
    let mut v5064: u32 = v5063 as u32;
    let mut v5065: u32 = v5064.wrapping_mul(4294958528u32);
    let mut v5066: u32 = v5065.wrapping_add(v5060);
    let mut v5067: u64 = v5066 as u64;
    let mut v5068: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550872 as u64);
    let mut v5069: u64 = prefix_read_sized::<4>(ctx, v5068);
    let mut v5070: u64 = v5069 ^ v5041;
    (*s).v5071 = (*s)
        .v8
        .wrapping_add(18446744073709551384 as u64);
    let mut v5072: u64 = prefix_read_sized::<8>(ctx, (*s).v5071);
    let mut v5073: u64 = v5072
        .wrapping_add(4734 as u64);
    prefix_write_sized::<1>(ctx, v5073, 95 as u64);
    let mut v5075: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v5076: u64 = v5067 << 2 as u64;
    let mut v5077: u64 = v5075.wrapping_add(v5076);
    let mut v5078: u64 = prefix_read_sized::<4>(ctx, v5077);
    let mut v5079: u64 = v5070 ^ v5078;
    let mut v5080: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v5081: u64 = v5080
        .wrapping_add(4022 as u64);
    prefix_write_sized::<1>(ctx, v5081, 10 as u64);
    let mut v5083: u32 = v5053 ^ 1006821316u32;
    let mut v5084: u32 = v5083.wrapping_mul(6419u32);
    let mut v5085: u32 = v5084 ^ 804514117u32;
    let mut v5086: u32 = v5083.wrapping_mul(12838u32);
    let mut v5087: u32 = v5086 & 1609028234u32;
    let mut v5088: u32 = v5085.wrapping_add(3518414343u32);
    let mut v5089: u32 = v5088.wrapping_add(v5087);
    let mut v5090: u64 = v5089 as u64;
    let mut v5091: u64 = v5090
        .wrapping_mul(125400505 as u64);
    let mut v5092: u64 = v5091 >> 40 as u64;
    let mut v5093: u32 = v5092 as u32;
    let mut v5094: u32 = v5093.wrapping_mul(4294958528u32);
    let mut v5095: u32 = v5094.wrapping_add(v5089);
    let mut v5096: u64 = v5095 as u64;
    let mut v5097: u32 = v5038 ^ 89u32;
    let mut v5098: u32 = v5097 << 1 as u64;
    let mut v5099: u32 = v5098 & 114u32;
    let mut v5100: u32 = v5097.wrapping_add(1615164729u32);
    let mut v5101: u32 = v5100.wrapping_sub(v5099);
    let mut v5102: u32 = v5101 ^ 910523705u32;
    let mut v5103: u32 = v5102 << 1 as u64;
    let mut v5104: u32 = v5103 & 2885688024u32;
    let mut v5105: u32 = v5102.wrapping_add(2116099436u32);
    let mut v5106: u32 = v5105.wrapping_sub(v5104);
    let mut v5107: u32 = v5106 ^ 673256955u32;
    let mut v5108: u32 = v5107.wrapping_mul(6419u32);
    let mut v5109: u32 = v5108 ^ 1031208958u32;
    let mut v5110: u32 = v5107.wrapping_mul(12838u32);
    let mut v5111: u32 = v5110 & 2062417916u32;
    let mut v5112: u32 = v5111.wrapping_add(3270344232u32);
    let mut v5113: u32 = v5112.wrapping_add(v5109);
    let mut v5114: u64 = v5113 as u64;
    let mut v5115: u64 = v5114
        .wrapping_mul(125400505 as u64);
    let mut v5116: u64 = v5115 >> 40 as u64;
    let mut v5117: u32 = v5116 as u32;
    let mut v5118: u32 = v5117.wrapping_mul(4294958528u32);
    let mut v5119: u32 = v5118.wrapping_add(v5113);
    let mut v5120: u64 = v5119 as u64;
    let mut v5121: u64 = v5096 << 2 as u64;
    let mut v5122: u64 = v5121.wrapping_add(v5075);
    let mut v5123: u64 = prefix_read_sized::<4>(ctx, v5122);
    let mut v5124: u64 = v5079 ^ v5123;
    let mut v5125: u64 = v5120 << 2 as u64;
    let mut v5126: u64 = v5075.wrapping_add(v5125);
    let mut v5127: u64 = prefix_read_sized::<4>(ctx, v5126);
    let mut v5128: u64 = v5124 ^ v5127;
    let mut v5129: u32 = (v5016 as u64 >> 16 as u64)
        as u32;
    let mut v5130: u32 = v5129 & 255u32;
    let mut v5131: u32 = v5130 ^ 76u32;
    let mut v5132: u32 = v5131 << 1 as u64;
    let mut v5133: u32 = v5132 & 86u32;
    let mut v5134: u32 = v5131.wrapping_add(7173163u32);
    let mut v5135: u32 = v5134.wrapping_sub(v5133);
    let mut v5136: u32 = v5135 ^ 1896478888u32;
    let mut v5137: u32 = v5136 << 1 as u64;
    let mut v5138: u32 = v5137 & 1623725540u32;
    let mut v5139: u32 = v5136.wrapping_add(980359922u32);
    let mut v5140: u32 = v5139.wrapping_sub(v5138);
    let mut v5141: u32 = v4672 ^ 51u32;
    let mut v5142: u32 = v5141 << 1 as u64;
    let mut v5143: u32 = v5142 & 170u32;
    let mut v5144: u32 = v5141.wrapping_add(386671701u32);
    let mut v5145: u32 = v5144.wrapping_sub(v5143);
    let mut v5146: u32 = v5145 ^ 117964869u32;
    let mut v5147: u32 = v5146 << 1 as u64;
    let mut v5148: u32 = v5147 & 536888126u32;
    let mut v5149: u32 = v5146.wrapping_add(962636191u32);
    let mut v5150: u32 = v5149.wrapping_sub(v5148);
    let mut v5151: u64 = prefix_read_sized::<8>(ctx, (*s).v142);
    let mut v5152: u32 = v5151 as u32;
    let mut v5153: u32 = v5152 ^ 230u32;
    let mut v5154: u32 = v5153 << 1 as u64;
    let mut v5155: u32 = v5154 & 138u32;
    let mut v5156: u32 = v5153.wrapping_add(23393093u32);
    let mut v5157: u32 = v5156.wrapping_sub(v5155);
    let mut v5158: u32 = v5157 ^ 73727941u32;
    let mut v5159: u32 = v5158 << 1 as u64;
    let mut v5160: u32 = v5159 & 167772408u32;
    let mut v5161: u32 = v5158.wrapping_add(1037770876u32);
    let mut v5162: u32 = v5161.wrapping_sub(v5160);
    let mut v5163: u64 = v4745 >> 24 as u64;
    let mut v5164: u64 = v5163 ^ (62 as u64);
    let mut v5165: u64 = v5164
        .wrapping_mul(6419 as u64);
    let mut v5166: u64 = v5165 ^ (2053094301 as u64);
    let mut v5167: u64 = v5164
        .wrapping_mul(12838 as u64);
    let mut v5168: u64 = v5167 & (4159290 as u64);
    let mut v5169: u64 = v5168.wrapping_add(v5166);
    let mut v5170: u32 = v5169 as u32;
    let mut v5171: u32 = v5170.wrapping_add(2263254684u32);
    let mut v5172: u64 = v5171 as u64;
    let mut v5173: u64 = v5172
        .wrapping_mul(125400505 as u64);
    let mut v5174: u64 = v5173 >> 40 as u64;
    let mut v5175: u32 = v5174 as u32;
    let mut v5176: u32 = v5175.wrapping_mul(4294958528u32);
    let mut v5177: u32 = v5176.wrapping_add(v5171);
    let mut v5178: u64 = v5177 as u64;
    let mut v5179: u32 = v5162 ^ 953887868u32;
    let mut v5180: u32 = v5179.wrapping_mul(6419u32);
    let mut v5181: u32 = v5180 ^ 2098875263u32;
    let mut v5182: u32 = v5179.wrapping_mul(12838u32);
    let mut v5183: u32 = v5182 & 4197750526u32;
    let mut v5184: u32 = v5181.wrapping_add(2224053197u32);
    let mut v5185: u32 = v5184.wrapping_add(v5183);
    let mut v5186: u64 = v5185 as u64;
    let mut v5187: u64 = v5186
        .wrapping_mul(125400505 as u64);
    let mut v5188: u64 = v5187 >> 40 as u64;
    let mut v5189: u32 = v5188 as u32;
    let mut v5190: u32 = v5189.wrapping_mul(4294958528u32);
    let mut v5191: u32 = v5190.wrapping_add(v5185);
    let mut v5192: u64 = v5191 as u64;
    let mut v5193: u32 = v5150 ^ 694455582u32;
    let mut v5194: u32 = v5193.wrapping_mul(6419u32);
    let mut v5195: u32 = v5194 ^ 4093066751u32;
    let mut v5196: u32 = v5193.wrapping_mul(12838u32);
    let mut v5197: u32 = v5196 & 1743682558u32;
    let mut v5198: u32 = v5195.wrapping_add(208486439u32);
    let mut v5199: u32 = v5198.wrapping_add(v5197);
    let mut v5200: u64 = v5199 as u64;
    let mut v5201: u64 = v5200
        .wrapping_mul(125400505 as u64);
    let mut v5202: u64 = v5201 >> 40 as u64;
    let mut v5203: u32 = v5202 as u32;
    let mut v5204: u32 = v5203.wrapping_mul(4294958528u32);
    let mut v5205: u32 = v5204.wrapping_add(v5199);
    let mut v5206: u64 = v5205 as u64;
    let mut v5207: u32 = v5140 ^ 1259050674u32;
    let mut v5208: u32 = v5207.wrapping_mul(6419u32);
    let mut v5209: u32 = v5208 ^ 1739578575u32;
    let mut v5210: u32 = v5207.wrapping_mul(12838u32);
    let mut v5211: u32 = v5210 & 1331673502u32;
    let mut v5212: u32 = v5209.wrapping_add(2586655670u32);
    let mut v5213: u32 = v5212.wrapping_add(v5211);
    let mut v5214: u64 = v5213 as u64;
    let mut v5215: u64 = v5214
        .wrapping_mul(125400505 as u64);
    let mut v5216: u64 = v5215 >> 40 as u64;
    let mut v5217: u32 = v5216 as u32;
    let mut v5218: u32 = v5217.wrapping_mul(4294958528u32);
    let mut v5219: u32 = v5218.wrapping_add(v5213);
    let mut v5220: u64 = v5219 as u64;
    let mut v5221: u64 = v5128 & (255 as u64);
    let mut v5222: u64 = v5221 ^ (160 as u64);
    let mut v5223: u32 = v5128 as u32;
    let mut v5224: u32 = (v5223 as u64 >> 8 as u64)
        as u32;
    let mut v5225: u32 = v5224 & 255u32;
    let mut v5226: u64 = v5128 << 1 as u64;
    let mut v5227: u64 = v5226 & (144 as u64);
    let mut v5228: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v5229: u64 = v5178 << 2 as u64;
    let mut v5230: u64 = v5228.wrapping_add(v5229);
    let mut v5231: u64 = prefix_read_sized::<4>(ctx, v5230);
    let mut v5232: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550080 as u64);
    let mut v5233: u64 = prefix_read_sized::<4>(ctx, v5232);
    let mut v5234: u64 = v5233 ^ v5231;
    let mut v5235: u64 = v5192 << 2 as u64;
    let mut v5236: u64 = v5235.wrapping_add(v5228);
    let mut v5237: u64 = prefix_read_sized::<4>(ctx, v5236);
    let mut v5238: u64 = v5234 ^ v5237;
    let mut v5239: u64 = v5206 << 2 as u64;
    let mut v5240: u64 = v5228.wrapping_add(v5239);
    let mut v5241: u64 = prefix_read_sized::<4>(ctx, v5240);
    let mut v5242: u64 = v5238 ^ v5241;
    let mut v5243: u64 = v5220 << 2 as u64;
    let mut v5244: u64 = v5243.wrapping_add(v5228);
    let mut v5245: u64 = prefix_read_sized::<4>(ctx, v5244);
    let mut v5246: u64 = v5242 ^ v5245;
    let mut v5247: u32 = v5246 as u32;
    let mut v5248: u32 = (v5247 as u64 >> 16 as u64)
        as u32;
    let mut v5249: u32 = v5248 & 255u32;
    let mut v5250: u32 = v5249 ^ 18u32;
    let mut v5251: u32 = v5250 << 1 as u64;
    let mut v5252: u32 = v5251 & 106u32;
    let mut v5253: u32 = v5250.wrapping_add(168779829u32);
    let mut v5254: u32 = v5253.wrapping_sub(v5252);
    let mut v5255: u32 = v5254 ^ 56363319u32;
    let mut v5256: u32 = v5255 << 1 as u64;
    let mut v5257: u32 = v5256 & 2491144u32;
    let mut v5258: u32 = v5255.wrapping_add(46072196u32);
    let mut v5259: u32 = v5258.wrapping_sub(v5257);
    let mut v5260: u64 = prefix_read_sized::<8>(ctx, (*s).v226);
    let mut v5261: u32 = v5260 as u32;
    let mut v5262: u32 = v5261 & 255u32;
    let mut v5263: u32 = v5262 ^ 248u32;
    let mut v5264: u32 = v5263 << 1 as u64;
    let mut v5265: u32 = v5264 & 92u32;
    let mut v5266: u32 = v5263.wrapping_add(3753603374u32);
    let mut v5267: u32 = v5266.wrapping_sub(v5265);
    let mut v5268: u32 = v5267 ^ 1335521320u32;
    let mut v5269: u32 = v5268 << 1 as u64;
    let mut v5270: u32 = v5269 & 541204558u32;
    let mut v5271: u32 = v5268.wrapping_add(2586513447u32);
    let mut v5272: u32 = v5271.wrapping_sub(v5270);
    let mut v5273: u64 = v5246 >> 24 as u64;
    let mut v5274: u64 = v5273 & (255 as u64);
    let mut v5275: u64 = v5274 ^ (75 as u64);
    let mut v5276: u64 = v5275
        .wrapping_mul(5621 as u64);
    let mut v5277: u64 = v5276 ^ (1593523391 as u64);
    let mut v5278: u64 = v5275
        .wrapping_mul(11242 as u64);
    let mut v5279: u64 = v5278 & (3570046 as u64);
    let mut v5280: u64 = v5279.wrapping_add(v5277);
    let mut v5281: u32 = v5280 as u32;
    let mut v5282: u32 = v5281.wrapping_add(2717435650u32);
    let mut v5283: u64 = v5282 as u64;
    let mut v5284: u64 = v5283
        .wrapping_mul(2859588109 as u64);
    let mut v5285: u64 = v5284 >> 44 as u64;
    let mut v5286: u32 = v5285 as u32;
    let mut v5287: u32 = v5286.wrapping_mul(4294961144u32);
    let mut v5288: u32 = v5287.wrapping_add(v5282);
    let mut v5289: u64 = v5288 as u64;
    let mut v5290: u32 = v5259 ^ 200042633u32;
    let mut v5291: u32 = v5290.wrapping_mul(5621u32);
    let mut v5292: u32 = v5291 ^ 3077524180u32;
    let mut v5293: u32 = v5290.wrapping_mul(11242u32);
    let mut v5294: u32 = v5293 & 1860081064u32;
    let mut v5295: u32 = v5292.wrapping_add(1221782528u32);
    let mut v5296: u32 = v5295.wrapping_add(v5294);
    let mut v5297: u64 = v5296 as u64;
    let mut v5298: u64 = v5297
        .wrapping_mul(2859588109 as u64);
    let mut v5299: u64 = v5298 >> 44 as u64;
    let mut v5300: u32 = v5299 as u32;
    let mut v5301: u32 = v5300.wrapping_mul(4294961144u32);
    let mut v5302: u32 = v5301.wrapping_add(v5296);
    let mut v5303: u64 = v5302 as u64;
    let mut v5304: u32 = v5261 << 1 as u64;
    let mut v5305: u32 = v5304 ^ 3174630140u32;
    let mut v5306: u32 = v5305 << 1 as u64;
    let mut v5307: u32 = v5306 & 12u32;
    let mut v5308: u32 = v5305.wrapping_sub(v5307);
    let mut v5309: u32 = v5308.wrapping_add(38u32);
    let mut v5310: u32 = v5309 & 58u32;
    let mut v5311: u32 = v5310 ^ 4277665657u32;
    let mut v5312: u32 = v5308 << 1 as u64;
    let mut v5313: u32 = v5312.wrapping_add(12u32);
    let mut v5314: u32 = v5313 & 52u32;
    let mut v5315: u32 = v5314 ^ 4u32;
    let mut v5316: u32 = v5272 ^ 168435130u32;
    let mut v5317: u32 = v5311.wrapping_add(17301669u32);
    let mut v5318: u32 = v5317.wrapping_add(v5315);
    let mut v5319: u32 = v5318.wrapping_add(v5316);
    let mut v5320: u32 = v5319 ^ 4289368575u32;
    let mut v5321: u32 = v5319 << 1 as u64;
    let mut v5322: u32 = v5321 & 4283769854u32;
    let mut v5323: u32 = v5322.wrapping_add(v5320);
    let mut v5324: u32 = v5323.wrapping_mul(5621u32);
    let mut v5325: u32 = v5324.wrapping_add(1405639669u32);
    let mut v5326: u64 = v5325 as u64;
    let mut v5327: u64 = v5326
        .wrapping_mul(2859588109 as u64);
    let mut v5328: u64 = v5327 >> 44 as u64;
    let mut v5329: u32 = v5328 as u32;
    let mut v5330: u32 = v5329.wrapping_mul(4294961144u32);
    let mut v5331: u32 = v5330.wrapping_add(v5325);
    let mut v5332: u64 = v5331 as u64;
    let mut v5333: u32 = (v5223 as u64 >> 24 as u64)
        as u32;
    let mut v5334: u32 = v5333 ^ 63u32;
    let mut v5335: u32 = v5334.wrapping_mul(5621u32);
    let mut v5336: u32 = v5335 ^ 3719278395u32;
    let mut v5337: u32 = v5334.wrapping_mul(11242u32);
    let mut v5338: u32 = v5337 & 2055798u32;
    let mut v5339: u32 = v5338.wrapping_add(591680646u32);
    let mut v5340: u32 = v5339.wrapping_add(v5336);
    let mut v5341: u64 = v5340 as u64;
    let mut v5342: u64 = v5341
        .wrapping_mul(2859588109 as u64);
    let mut v5343: u64 = v5342 >> 44 as u64;
    let mut v5344: u32 = v5343 as u32;
    let mut v5345: u32 = v5344.wrapping_mul(4294961144u32);
    let mut v5346: u32 = v5345.wrapping_add(v5340);
    let mut v5347: u64 = v5346 as u64;
    (*s).v5348 = (*s)
        .v8
        .wrapping_add(18446744073709551368 as u64);
    let mut v5349: u64 = prefix_read_sized::<8>(ctx, (*s).v5348);
    let mut v5350: u64 = v5349
        .wrapping_add(2405 as u64);
    prefix_write_sized::<1>(ctx, v5350, 231 as u64);
    let mut v5352: u64 = prefix_read_sized::<8>(ctx, (*s).v151);
    let mut v5353: u64 = v5352
        .wrapping_add(1783 as u64);
    prefix_write_sized::<1>(ctx, v5353, 225 as u64);
    let mut v5355: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v5356: u64 = v5355.wrapping_add(v5289);
    let mut v5357: u64 = prefix_read_sized::<1>(ctx, v5356);
    let mut v5358: u64 = v5357 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v239, v5358);
    let mut v5360: u64 = v5355.wrapping_add(v5303);
    let mut v5361: u64 = prefix_read_sized::<1>(ctx, v5360);
    let mut v5362: u64 = v5361 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v289, v5362);
    let mut v5364: u64 = v5355
        .wrapping_add(3840 as u64);
    prefix_write_sized::<1>(ctx, v5364, 177 as u64);
    let mut v5366: u64 = v5355.wrapping_add(v5332);
    let mut v5367: u64 = prefix_read_sized::<1>(ctx, v5366);
    let mut v5368: u64 = v5367 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1079, v5368);
    let mut v5370: u64 = v5355.wrapping_add(v5347);
    let mut v5371: u64 = prefix_read_sized::<1>(ctx, v5370);
    let mut v5372: u64 = v5371 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v142, v5372);
    let mut v5374: u32 = v5225 ^ 155u32;
    let mut v5375: u32 = v5374 << 1 as u64;
    let mut v5376: u32 = v5375 & 28u32;
    let mut v5377: u32 = v5374.wrapping_add(1571347470u32);
    let mut v5378: u32 = v5377.wrapping_sub(v5376);
    let mut v5379: u32 = v5378 ^ 220371478u32;
    let mut v5380: u32 = v5379 << 1 as u64;
    let mut v5381: u32 = v5380 & 537954686u32;
    let mut v5382: u32 = v5379.wrapping_add(981257407u32);
    let mut v5383: u32 = v5382.wrapping_sub(v5381);
    let mut v5384: u32 = (v5223 as u64 >> 16 as u64)
        as u32;
    let mut v5385: u32 = v5384 & 255u32;
    let mut v5386: u32 = v5385 ^ 160u32;
    let mut v5387: u32 = (v5223 as u64 >> 15 as u64)
        as u32;
    let mut v5388: u32 = v5387 & 136u32;
    let mut v5389: u32 = v5386.wrapping_sub(v5388);
    let mut v5390: u32 = v5389.wrapping_add(716194628u32);
    let mut v5391: u32 = v5390 ^ 171461990u32;
    let mut v5392: u32 = v5389 << 1 as u64;
    let mut v5393: u32 = v5392.wrapping_add(23103112u32);
    let mut v5394: u32 = v5393 & 16801842u32;
    let mut v5395: u32 = v5391.wrapping_add(109326361u32);
    let mut v5396: u32 = v5395.wrapping_sub(v5394);
    let mut v5397: u32 = v5396 ^ 638336593u32;
    let mut v5398: u32 = v5397.wrapping_mul(5621u32);
    let mut v5399: u32 = v5398 ^ 2129639295u32;
    let mut v5400: u32 = v5397.wrapping_mul(11242u32);
    let mut v5401: u32 = v5400 & 2111794942u32;
    let mut v5402: u32 = v5399.wrapping_add(2169667413u32);
    let mut v5403: u32 = v5402.wrapping_add(v5401);
    let mut v5404: u64 = v5403 as u64;
    let mut v5405: u64 = v5404
        .wrapping_mul(2859588109 as u64);
    let mut v5406: u64 = v5405 >> 44 as u64;
    let mut v5407: u32 = v5406 as u32;
    let mut v5408: u32 = v5407.wrapping_mul(4294961144u32);
    let mut v5409: u32 = v5408.wrapping_add(v5403);
    let mut v5410: u64 = v5409 as u64;
    (*s).v5411 = v5000 as u32;
    let mut v5412: u32 = ((*s).v5411 as u64 >> 16 as u64)
        as u32;
    let mut v5413: u32 = v5412 & 255u32;
    let mut v5414: u32 = v5413 ^ 2u32;
    let mut v5415: u32 = ((*s).v5411 as u64 >> 15 as u64)
        as u32;
    let mut v5416: u32 = v5415 & 488u32;
    let mut v5417: u32 = v5414.wrapping_sub(v5416);
    let mut v5418: u32 = v5417.wrapping_add(232900852u32);
    let mut v5419: u32 = v5418 ^ 57753854u32;
    let mut v5420: u32 = v5419 << 1 as u64;
    let mut v5421: u32 = v5420 & 287309856u32;
    let mut v5422: u32 = v5419.wrapping_add(431632400u32);
    let mut v5423: u32 = v5422.wrapping_sub(v5421);
    let mut v5424: u32 = v5423 ^ 388675664u32;
    let mut v5425: u32 = v5424.wrapping_mul(5621u32);
    let mut v5426: u32 = v5425 ^ 2147482551u32;
    let mut v5427: u32 = v5424.wrapping_mul(11242u32);
    let mut v5428: u32 = v5427 & 2147481454u32;
    let mut v5429: u32 = v5426.wrapping_add(2151824157u32);
    let mut v5430: u32 = v5429.wrapping_add(v5428);
    let mut v5431: u64 = v5430 as u64;
    let mut v5432: u64 = v5431
        .wrapping_mul(2859588109 as u64);
    let mut v5433: u64 = v5432 >> 44 as u64;
    let mut v5434: u32 = v5433 as u32;
    let mut v5435: u32 = v5434.wrapping_mul(4294961144u32);
    let mut v5436: u32 = v5435.wrapping_add(v5430);
    let mut v5437: u64 = v5436 as u64;
    let mut v5438: u32 = v5383 ^ 1794542271u32;
    let mut v5439: u32 = v5438.wrapping_mul(5621u32);
    let mut v5440: u32 = v5439 ^ 3220439038u32;
    let mut v5441: u32 = v5438.wrapping_mul(11242u32);
    let mut v5442: u32 = v5441 & 2145910780u32;
    let mut v5443: u32 = v5440.wrapping_add(1081761954u32);
    let mut v5444: u32 = v5443.wrapping_add(v5442);
    let mut v5445: u64 = v5444 as u64;
    let mut v5446: u64 = v5445
        .wrapping_mul(2859588109 as u64);
    let mut v5447: u64 = v5446 >> 44 as u64;
    let mut v5448: u32 = v5447 as u32;
    let mut v5449: u32 = v5448.wrapping_mul(4294961144u32);
    let mut v5450: u32 = v5449.wrapping_add(v5444);
    let mut v5451: u64 = v5450 as u64;
    let mut v5452: u64 = v5222.wrapping_sub(v5227);
    let mut v5453: u64 = v5452
        .wrapping_add(1356900680 as u64);
    let mut v5454: u64 = v5453 ^ (2422393164 as u64);
    let mut v5455: u64 = v5454 << 1 as u64;
    let mut v5456: u64 = v5455 & (17042254 as u64);
    let mut v5457: u64 = v5454.wrapping_sub(v5456);
    let mut v5458: u32 = v5247 & 255u32;
    let mut v5459: u32 = v5458 ^ 20u32;
    let mut v5460: u32 = v5247 << 1 as u64;
    let mut v5461: u32 = v5460 & 4u32;
    let mut v5462: u32 = v5459.wrapping_sub(v5461);
    let mut v5463: u32 = v5462 << 1 as u64;
    let mut v5464: u32 = v5463.wrapping_add(4u32);
    let mut v5465: u32 = v5464 & 3045129048u32;
    let mut v5466: u32 = v5462.wrapping_add(1522564526u32);
    let mut v5467: u32 = v5466.wrapping_sub(v5465);
    let mut v5468: u32 = v5467 ^ 1522564540u32;
    let mut v5469: u32 = v5468.wrapping_mul(5621u32);
    let mut v5470: u32 = v5469 ^ 2071949311u32;
    let mut v5471: u32 = v5468.wrapping_mul(11242u32);
    let mut v5472: u32 = v5471 & 4143898622u32;
    let mut v5473: u32 = v5472.wrapping_add(2240448706u32);
    let mut v5474: u32 = v5473.wrapping_add(v5470);
    let mut v5475: u64 = v5474 as u64;
    let mut v5476: u64 = v5475
        .wrapping_mul(2859588109 as u64);
    let mut v5477: u64 = v5476 >> 44 as u64;
    let mut v5478: u32 = v5477 as u32;
    let mut v5479: u32 = v5478.wrapping_mul(4294961144u32);
    let mut v5480: u32 = v5479.wrapping_add(v5474);
    let mut v5481: u64 = v5480 as u64;
    (*s).v5482 = prefix_read_sized::<8>(ctx, (*s).v226);
    (*s).v5483 = (*s).v5482 as u32;
    let mut v5484: u32 = ((*s).v5483 as u64 >> 16 as u64)
        as u32;
    let mut v5485: u32 = v5484 & 255u32;
    let mut v5486: u32 = v5485 ^ 228u32;
    let mut v5487: u32 = v5486 << 1 as u64;
    let mut v5488: u32 = v5487 & 144u32;
    let mut v5489: u32 = v5486.wrapping_add(60488u32);
    let mut v5490: u32 = v5489.wrapping_sub(v5488);
    let mut v5491: u32 = v5490 ^ 32040u32;
    let mut v5492: u32 = v5491 << 1 as u64;
    let mut v5493: u32 = v5492 & 10700u32;
    let mut v5494: u32 = v5491.wrapping_add(961828070u32);
    let mut v5495: u32 = v5494.wrapping_sub(v5493);
    let mut v5496: u32 = v5457 as u32;
    let mut v5497: u32 = v5496.wrapping_add(2310145447u32);
    let mut v5498: u32 = v5497 ^ 1227908535u32;
    let mut v5499: u32 = v5498.wrapping_mul(5621u32);
    let mut v5500: u32 = v5499 ^ 4191280113u32;
    let mut v5501: u32 = v5498.wrapping_mul(11242u32);
    let mut v5502: u32 = v5501 & 1940109282u32;
    let mut v5503: u32 = v5502.wrapping_add(121117904u32);
    let mut v5504: u32 = v5503.wrapping_add(v5500);
    let mut v5505: u64 = v5504 as u64;
    let mut v5506: u64 = v5505
        .wrapping_mul(2859588109 as u64);
    let mut v5507: u64 = v5506 >> 44 as u64;
    let mut v5508: u32 = v5507 as u32;
    let mut v5509: u32 = v5508.wrapping_mul(4294961144u32);
    let mut v5510: u32 = v5509.wrapping_add(v5504);
    let mut v5511: u64 = v5510 as u64;
    let mut v5512: u32 = v5495 ^ 961857022u32;
    let mut v5513: u32 = v5512.wrapping_mul(5621u32);
    let mut v5514: u32 = v5513 ^ 4156268453u32;
    let mut v5515: u32 = v5512.wrapping_mul(11242u32);
    let mut v5516: u32 = v5515 & 1870085962u32;
    let mut v5517: u32 = v5514.wrapping_add(143038255u32);
    let mut v5518: u32 = v5517.wrapping_add(v5516);
    let mut v5519: u64 = v5518 as u64;
    let mut v5520: u64 = v5519
        .wrapping_mul(2859588109 as u64);
    let mut v5521: u64 = v5520 >> 44 as u64;
    let mut v5522: u32 = v5521 as u32;
    let mut v5523: u32 = v5522.wrapping_mul(4294961144u32);
    let mut v5524: u32 = v5523.wrapping_add(v5518);
    let mut v5525: u64 = v5524 as u64;
    let mut v5526: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550232 as u64);
    let mut v5527: u64 = prefix_read_sized::<8>(ctx, v5526);
    let mut v5528: u64 = v5527
        .wrapping_add(4969 as u64);
    prefix_write_sized::<1>(ctx, v5528, 53 as u64);
    (*s).v5530 = prefix_read_sized::<8>(ctx, (*s).v2987);
    let mut v5531: u64 = (*s)
        .v5530
        .wrapping_add(706 as u64);
    prefix_write_sized::<1>(ctx, v5531, 228 as u64);
    let mut v5533: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v5534: u64 = v5533.wrapping_add(v5437);
    (*s).v5535 = prefix_read_sized::<1>(ctx, v5534);
    (*s).v5536 = (*s).v5535 & (255 as u64);
    let mut v5537: u64 = v5533.wrapping_add(v5410);
    let mut v5538: u64 = prefix_read_sized::<1>(ctx, v5537);
    (*s).v5539 = v5538 as u32;
    (*s).v5540 = ((*s).v5539 as u64 & (255 as u64))
        as u32;
    let mut v5541: u64 = v5533.wrapping_add(v5451);
    let mut v5542: u64 = prefix_read_sized::<1>(ctx, v5541);
    let mut v5543: u64 = v5542 & (255 as u64);
    (*s).v5544 = (*s)
        .v8
        .wrapping_add(18446744073709551312 as u64);
    prefix_write_sized::<8>(ctx, (*s).v5544, v5543);
    let mut v5546: u64 = v5533.wrapping_add(v5481);
    let mut v5547: u64 = prefix_read_sized::<1>(ctx, v5546);
    let mut v5548: u64 = v5547 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1316, v5548);
    let mut v5550: u64 = v5533
        .wrapping_add(2596 as u64);
    prefix_write_sized::<1>(ctx, v5550, 87 as u64);
    let mut v5552: u64 = v5533.wrapping_add(v5525);
    let mut v5553: u64 = prefix_read_sized::<1>(ctx, v5552);
    let mut v5554: u64 = v5553 & (255 as u64);
    (*s).v5555 = (*s)
        .v8
        .wrapping_add(18446744073709550528 as u64);
    prefix_write_sized::<8>(ctx, (*s).v5555, v5554);
    let mut v5557: u64 = v5533.wrapping_add(v5511);
    let mut v5558: u64 = prefix_read_sized::<1>(ctx, v5557);
    let mut v5559: u64 = v5558 & (255 as u64);
    (*s).v5560 = (*s)
        .v8
        .wrapping_add(18446744073709551032 as u64);
    prefix_write_sized::<8>(ctx, (*s).v5560, v5559);
    let mut v5562: u32 = (v5247 as u64 >> 8 as u64)
        as u32;
    let mut v5563: u32 = v5562 & 255u32;
    let mut v5564: u32 = v5563 ^ 231u32;
    let mut v5565: u32 = v5564 << 1 as u64;
    let mut v5566: u32 = v5565 & 252u32;
    let mut v5567: u32 = v5564.wrapping_add(55201662u32);
    let mut v5568: u32 = v5567.wrapping_sub(v5566);
    let mut v5569: u32 = v5568 ^ 140009325u32;
    let mut v5570: u32 = v5569 << 1 as u64;
    let mut v5571: u32 = v5570 & 304399772u32;
    let mut v5572: u32 = v5569.wrapping_add(161211086u32);
    (*s).v5573 = v5572.wrapping_sub(v5571);
    let mut v5574: u32 = ((*s).v5411 as u64
        & (255 as u64)) as u32;
    let mut v5575: u32 = v5574 ^ 178u32;
    let mut v5576: u32 = v5575 << 1 as u64;
    let mut v5577: u32 = v5576 & 410u32;
    let mut v5578: u32 = v5575.wrapping_add(1692274893u32);
    let mut v5579: u32 = v5578.wrapping_sub(v5577);
    let mut v5580: u32 = v5579 ^ 885668197u32;
    let mut v5581: u32 = v5580 << 1 as u64;
    let mut v5582: u32 = v5581 & 538985194u32;
    let mut v5583: u32 = v5580.wrapping_add(320561525u32);
    (*s).v5584 = v5583.wrapping_sub(v5582);
    let mut v5585: u64 = v5000 >> 24 as u64;
    let mut v5586: u64 = v5585 & (255 as u64);
    let mut v5587: u64 = v5586 ^ (62 as u64);
    let mut v5588: u64 = v5587
        .wrapping_mul(5621 as u64);
    let mut v5589: u64 = v5588 ^ (4194012216 as u64);
    let mut v5590: u64 = v5587
        .wrapping_mul(11242 as u64);
    let mut v5591: u64 = v5590 & (3610736 as u64);
    let mut v5592: u64 = v5591.wrapping_add(v5589);
    let mut v5593: u32 = v5592 as u32;
    (*s).v5594 = v5593.wrapping_add(116946825u32);
    let mut v5595: u64 = (*s).v5594 as u64;
    let mut v5596: u64 = v5595
        .wrapping_mul(2859588109 as u64);
    let mut v5597: u64 = v5596 >> 44 as u64;
    (*s).v5598 = v5597 as u32;
    return 4 as u32;
}
