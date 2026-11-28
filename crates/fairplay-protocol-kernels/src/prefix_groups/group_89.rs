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
pub(crate) unsafe fn temari_spc_skr1_cipher_30cff0_chunk_16(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_skr1_cipher_30cff0_state,
) -> u32 {
    let mut v22144: u32 = ((*s).v22141 as u64)
        .wrapping_add(2797532254 as u64) as u32;
    let mut v22145: u32 = (v22144 as u64).wrapping_sub((*s).v22143 as u64)
        as u32;
    let mut v22146: u32 = v22145 ^ 177075293u32;
    let mut v22147: u32 = v22146.wrapping_mul(5621u32);
    let mut v22148: u32 = v22147 ^ 2134891965u32;
    let mut v22149: u32 = v22146.wrapping_mul(11242u32);
    let mut v22150: u32 = v22149 & 2122300282u32;
    let mut v22151: u32 = v22148.wrapping_add(2190653571u32);
    let mut v22152: u32 = v22151.wrapping_add(v22150);
    let mut v22153: u64 = v22152 as u64;
    let mut v22154: u64 = v22153
        .wrapping_mul(2859588109 as u64);
    let mut v22155: u64 = v22154 >> 44 as u64;
    let mut v22156: u32 = v22155 as u32;
    let mut v22157: u32 = v22156.wrapping_mul(4294961144u32);
    let mut v22158: u32 = v22157.wrapping_add(v22152);
    let mut v22159: u64 = v22158 as u64;
    let mut v22160: u64 = prefix_read_sized::<8>(ctx, (*s).v23);
    let mut v22161: u64 = v22160 << 1 as u64;
    let mut v22162: u64 = v22161
        & (5297391572 as u64);
    let mut v22163: u64 = v22160
        ^ (18248163338554958826 as u64);
    let mut v22164: u64 = (*s)
        .v22123
        .wrapping_add(1792 as u64);
    prefix_write_sized::<1>(ctx, v22164, 233 as u64);
    let mut v22166: u64 = (*s)
        .v22123
        .wrapping_add(3203 as u64);
    prefix_write_sized::<1>(ctx, v22166, 178 as u64);
    let mut v22168: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v22169: u64 = prefix_read_sized::<8>(ctx, v22168);
    let mut v22170: u64 = v22169
        .wrapping_add(4294 as u64);
    prefix_write_sized::<1>(ctx, v22170, 72 as u64);
    let mut v22172: u64 = prefix_read_sized::<8>(ctx, (*s).v1290);
    let mut v22173: u64 = v22172
        .wrapping_add(152 as u64);
    prefix_write_sized::<1>(ctx, v22173, 109 as u64);
    let mut v22175: u64 = (*s)
        .v22123
        .wrapping_add(2505 as u64);
    prefix_write_sized::<1>(ctx, v22175, 132 as u64);
    let mut v22177: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549256 as u64);
    let mut v22178: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22179: u64 = (*s).v22123.wrapping_add(v22159);
    let mut v22180: u64 = prefix_read_sized::<1>(ctx, v22179);
    let mut v22181: u64 = v22163
        .wrapping_add(11700470460342558457 as u64);
    let mut v22182: u64 = v22181.wrapping_add(v22162);
    let mut v22183: u64 = v22182.wrapping_add(v22178);
    let mut v22184: u64 = v22180 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22183, v22184);
    let mut v22186: u32 = (*s).v22133 as u32;
    let mut v22187: u32 = (v22186 as u64 >> 8 as u64)
        as u32;
    let mut v22188: u32 = v22187 & 255u32;
    let mut v22189: u32 = v22188 ^ 49u32;
    let mut v22190: u32 = v22189 << 1 as u64;
    let mut v22191: u32 = v22190 & 356u32;
    let mut v22192: u32 = v22189.wrapping_add(1551846322u32);
    let mut v22193: u32 = v22192.wrapping_sub(v22191);
    let mut v22194: u32 = v22193 ^ 405261014u32;
    let mut v22195: u32 = v22194 << 1 as u64;
    let mut v22196: u32 = v22195 & 2292257840u32;
    let mut v22197: u32 = v22194.wrapping_add(1165478424u32);
    let mut v22198: u32 = v22197.wrapping_sub(v22196);
    let mut v22199: u32 = v22198 ^ 19876610u32;
    let mut v22200: u32 = v22199.wrapping_mul(5621u32);
    let mut v22201: u32 = v22200 ^ 2013134819u32;
    let mut v22202: u32 = v22199.wrapping_mul(11242u32);
    let mut v22203: u32 = v22202 & 1878785990u32;
    let mut v22204: u32 = v22201.wrapping_add(2294929407u32);
    let mut v22205: u32 = v22204.wrapping_add(v22203);
    let mut v22206: u64 = v22205 as u64;
    let mut v22207: u64 = v22206
        .wrapping_mul(2859588109 as u64);
    let mut v22208: u64 = v22207 >> 44 as u64;
    let mut v22209: u32 = v22208 as u32;
    let mut v22210: u32 = v22209.wrapping_mul(4294961144u32);
    let mut v22211: u32 = v22210.wrapping_add(v22205);
    let mut v22212: u64 = v22211 as u64;
    let mut v22213: u64 = prefix_read_sized::<8>(ctx, (*s).v7321);
    let mut v22214: u64 = v22213 << 1 as u64;
    let mut v22215: u64 = v22214
        & (6361249466 as u64);
    let mut v22216: u64 = v22213
        ^ (17867947957594389341 as u64);
    let mut v22217: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v22218: u64 = v22217
        .wrapping_add(3567 as u64);
    prefix_write_sized::<1>(ctx, v22218, 251 as u64);
    let mut v22220: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22221: u64 = v22217.wrapping_add(v22212);
    let mut v22222: u64 = prefix_read_sized::<1>(ctx, v22221);
    let mut v22223: u64 = v22216
        .wrapping_add(12080685841303127942 as u64);
    let mut v22224: u64 = v22223.wrapping_add(v22215);
    let mut v22225: u64 = v22224.wrapping_add(v22220);
    let mut v22226: u64 = v22222 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22225, v22226);
    let mut v22228: u32 = (*s).v22015 as u32;
    let mut v22229: u32 = (v22228 as u64 >> 24 as u64)
        as u32;
    let mut v22230: u32 = v22229 ^ 76u32;
    let mut v22231: u32 = v22230.wrapping_mul(5621u32);
    let mut v22232: u32 = v22231 ^ 4191551471u32;
    let mut v22233: u32 = v22230.wrapping_mul(11242u32);
    let mut v22234: u32 = v22233 & 2883550u32;
    let mut v22235: u32 = v22232.wrapping_add(131076766u32);
    let mut v22236: u32 = v22235.wrapping_add(v22234);
    let mut v22237: u64 = v22236 as u64;
    let mut v22238: u64 = v22237
        .wrapping_mul(2859588109 as u64);
    let mut v22239: u64 = v22238 >> 44 as u64;
    let mut v22240: u32 = v22239 as u32;
    let mut v22241: u32 = v22240.wrapping_mul(4294961144u32);
    let mut v22242: u32 = v22241.wrapping_add(v22236);
    let mut v22243: u64 = v22242 as u64;
    let mut v22244: u64 = prefix_read_sized::<8>(ctx, (*s).v7182);
    let mut v22245: u64 = v22244
        ^ (13834969936594557895 as u64);
    let mut v22246: u64 = v22244 << 1 as u64;
    let mut v22247: u64 = v22246
        & (2312812430 as u64);
    let mut v22248: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v22249: u64 = v22248
        .wrapping_add(707 as u64);
    prefix_write_sized::<1>(ctx, v22249, 17 as u64);
    let mut v22251: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22252: u64 = v22248.wrapping_add(v22243);
    let mut v22253: u64 = prefix_read_sized::<1>(ctx, v22252);
    let mut v22254: u64 = v22245
        .wrapping_add(16113663862302959388 as u64);
    let mut v22255: u64 = v22254.wrapping_add(v22247);
    let mut v22256: u64 = v22255.wrapping_add(v22251);
    let mut v22257: u64 = v22253 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22256, v22257);
    let mut v22259: u64 = prefix_read_sized::<8>(ctx, (*s).v289);
    let mut v22260: u32 = v22259 as u32;
    let mut v22261: u32 = (v22260 as u64 >> 24 as u64)
        as u32;
    let mut v22262: u32 = v22261 ^ 72u32;
    let mut v22263: u32 = v22262.wrapping_mul(5621u32);
    let mut v22264: u32 = v22263 ^ 3208312153u32;
    let mut v22265: u32 = v22262.wrapping_mul(11242u32);
    let mut v22266: u32 = v22265 & 3533490u32;
    let mut v22267: u32 = v22264.wrapping_add(1114316084u32);
    let mut v22268: u32 = v22267.wrapping_add(v22266);
    let mut v22269: u64 = v22268 as u64;
    let mut v22270: u64 = v22269
        .wrapping_mul(2859588109 as u64);
    let mut v22271: u64 = v22270 >> 44 as u64;
    let mut v22272: u32 = v22271 as u32;
    let mut v22273: u32 = v22272.wrapping_mul(4294961144u32);
    let mut v22274: u32 = v22273.wrapping_add(v22268);
    let mut v22275: u64 = v22274 as u64;
    let mut v22276: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v22277: u64 = v22276.wrapping_add(v22275);
    let mut v22278: u64 = prefix_read_sized::<1>(ctx, v22277);
    let mut v22279: u64 = (*s).v21846 << 1 as u64;
    let mut v22280: u64 = v22279
        & (8452358262 as u64);
    let mut v22281: u64 = (*s).v21846
        ^ (6908363494348185659 as u64);
    let mut v22282: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22283: u64 = v22281
        .wrapping_add(4593526230839780008 as u64);
    let mut v22284: u64 = v22283.wrapping_add(v22280);
    let mut v22285: u64 = v22284.wrapping_add(v22282);
    let mut v22286: u64 = v22278 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22285, v22286);
    let mut v22288: u32 = (v22186 as u64 >> 16 as u64)
        as u32;
    let mut v22289: u32 = v22288 & 255u32;
    let mut v22290: u32 = v22289 ^ 228u32;
    let mut v22291: u32 = (v22186 as u64 >> 15 as u64)
        as u32;
    let mut v22292: u32 = v22291 & 50u32;
    let mut v22293: u32 = v22290.wrapping_sub(v22292);
    let mut v22294: u32 = v22293.wrapping_add(1941253145u32);
    let mut v22295: u32 = v22294 ^ 595569706u32;
    let mut v22296: u32 = v22295 << 1 as u64;
    let mut v22297: u32 = v22296 & 8717822u32;
    let mut v22298: u32 = v22295.wrapping_add(208907007u32);
    let mut v22299: u32 = v22298.wrapping_sub(v22297);
    let mut v22300: u32 = v22299 ^ 1555639039u32;
    let mut v22301: u32 = v22300.wrapping_mul(5621u32);
    let mut v22302: u32 = v22301 ^ 4159831778u32;
    let mut v22303: u32 = v22300.wrapping_mul(11242u32);
    let mut v22304: u32 = v22303 & 1877212612u32;
    let mut v22305: u32 = v22302.wrapping_add(136580115u32);
    let mut v22306: u32 = v22305.wrapping_add(v22304);
    let mut v22307: u64 = v22306 as u64;
    let mut v22308: u64 = v22307
        .wrapping_mul(2859588109 as u64);
    let mut v22309: u64 = v22308 >> 44 as u64;
    let mut v22310: u32 = v22309 as u32;
    let mut v22311: u32 = v22310.wrapping_mul(4294961144u32);
    let mut v22312: u32 = v22311.wrapping_add(v22306);
    let mut v22313: u64 = v22312 as u64;
    let mut v22314: u64 = prefix_read_sized::<8>(ctx, (*s).v1897);
    let mut v22315: u64 = v22314
        .wrapping_add(228 as u64);
    prefix_write_sized::<1>(ctx, v22315, 136 as u64);
    let mut v22317: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v22318: u64 = v22317.wrapping_add(v22313);
    let mut v22319: u64 = prefix_read_sized::<1>(ctx, v22318);
    let mut v22320: u64 = prefix_read_sized::<8>(ctx, (*s).v7457);
    let mut v22321: u64 = v22320 << 1 as u64;
    let mut v22322: u64 = v22321
        & (8480372570 as u64);
    let mut v22323: u64 = v22320
        ^ (8934360857068706733 as u64);
    let mut v22324: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22325: u64 = v22323
        .wrapping_add(2567528868119258934 as u64);
    let mut v22326: u64 = v22325.wrapping_add(v22324);
    let mut v22327: u64 = v22326.wrapping_add(v22322);
    let mut v22328: u64 = v22319 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22327, v22328);
    let mut v22330: u64 = prefix_read_sized::<8>(ctx, (*s).v6857);
    let mut v22331: u64 = v22330
        & (1664444342 as u64);
    let mut v22332: u64 = prefix_read_sized::<8>(ctx, (*s).v7024);
    let mut v22333: u64 = v22332.wrapping_sub(v22331);
    let mut v22334: u64 = v22333
        .wrapping_add(832222171 as u64);
    let mut v22335: u64 = (*s).v21903 >> 24 as u64;
    let mut v22336: u32 = v22335 as u32;
    let mut v22337: u32 = v22336 ^ 14u32;
    let mut v22338: u32 = v22337.wrapping_mul(5621u32);
    let mut v22339: u32 = v22338 ^ 629143935u32;
    let mut v22340: u32 = v22337.wrapping_mul(11242u32);
    let mut v22341: u32 = v22340 & 4190974u32;
    let mut v22342: u32 = v22339.wrapping_add(3693484302u32);
    let mut v22343: u32 = v22342.wrapping_add(v22341);
    let mut v22344: u64 = v22343 as u64;
    let mut v22345: u64 = v22344
        .wrapping_mul(2859588109 as u64);
    let mut v22346: u64 = v22345 >> 44 as u64;
    let mut v22347: u32 = v22346 as u32;
    let mut v22348: u32 = v22347.wrapping_mul(4294961144u32);
    let mut v22349: u32 = v22348.wrapping_add(v22343);
    let mut v22350: u64 = v22349 as u64;
    let mut v22351: u64 = v22334
        & (4294967295 as u64);
    let mut v22352: u64 = v22351 << 1 as u64;
    let mut v22353: u64 = v22352
        & (8455388890 as u64);
    let mut v22354: u64 = v22353
        ^ (1664116370 as u64);
    let mut v22355: u64 = v22351
        ^ (8700320112511012022 as u64);
    let mut v22356: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v22357: u64 = v22356
        .wrapping_add(3165 as u64);
    prefix_write_sized::<1>(ctx, v22357, 129 as u64);
    let mut v22359: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22360: u64 = v22356.wrapping_add(v22350);
    let mut v22361: u64 = prefix_read_sized::<1>(ctx, v22360);
    let mut v22362: u64 = v22359
        .wrapping_add(2801569611845059446 as u64);
    let mut v22363: u64 = v22362.wrapping_add(v22355);
    let mut v22364: u64 = v22363.wrapping_add(v22354);
    let mut v22365: u64 = v22361 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22364, v22365);
    let mut v22367: u32 = (v22228 as u64 >> 16 as u64)
        as u32;
    let mut v22368: u32 = v22367 & 255u32;
    let mut v22369: u32 = v22368 ^ 225u32;
    let mut v22370: u32 = v22369 << 1 as u64;
    let mut v22371: u32 = v22370 & 452u32;
    let mut v22372: u32 = v22369.wrapping_add(5359330u32);
    let mut v22373: u32 = v22372.wrapping_sub(v22371);
    let mut v22374: u32 = v22373 ^ 1246755u32;
    let mut v22375: u32 = v22374 << 1 as u64;
    let mut v22376: u32 = v22375 & 8685056u32;
    let mut v22377: u32 = v22374.wrapping_add(180843264u32);
    let mut v22378: u32 = v22377.wrapping_sub(v22376);
    let mut v22379: u32 = v22378 ^ 176534272u32;
    let mut v22380: u32 = v22379.wrapping_mul(5621u32);
    let mut v22381: u32 = v22380 ^ 1071644595u32;
    let mut v22382: u32 = v22379.wrapping_mul(11242u32);
    let mut v22383: u32 = v22382 & 2143289190u32;
    let mut v22384: u32 = v22381.wrapping_add(3224767298u32);
    let mut v22385: u32 = v22384.wrapping_add(v22383);
    let mut v22386: u64 = v22385 as u64;
    let mut v22387: u64 = v22386
        .wrapping_mul(2859588109 as u64);
    let mut v22388: u64 = v22387 >> 44 as u64;
    let mut v22389: u32 = v22388 as u32;
    let mut v22390: u32 = v22389.wrapping_mul(4294961144u32);
    let mut v22391: u32 = v22390.wrapping_add(v22385);
    let mut v22392: u64 = v22391 as u64;
    let mut v22393: u64 = prefix_read_sized::<8>(ctx, (*s).v6847);
    let mut v22394: u64 = v22393 << 1 as u64;
    let mut v22395: u64 = v22394
        & (7236205544 as u64);
    let mut v22396: u64 = v22393
        ^ (8358605986313264628 as u64);
    let mut v22397: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22398: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v22399: u64 = v22398.wrapping_add(v22392);
    let mut v22400: u64 = prefix_read_sized::<1>(ctx, v22399);
    let mut v22401: u64 = v22396
        .wrapping_add(3143283738874701039 as u64);
    let mut v22402: u64 = v22401.wrapping_add(v22397);
    let mut v22403: u64 = v22402.wrapping_add(v22395);
    let mut v22404: u64 = v22400 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22403, v22404);
    let mut v22406: u32 = (v22228 as u64 >> 8 as u64)
        as u32;
    let mut v22407: u32 = v22406 & 255u32;
    let mut v22408: u32 = v22407 ^ 153u32;
    let mut v22409: u32 = v22408 << 1 as u64;
    let mut v22410: u32 = v22409 & 368u32;
    let mut v22411: u32 = v22408.wrapping_add(4168021176u32);
    let mut v22412: u32 = v22411.wrapping_sub(v22410);
    let mut v22413: u32 = v22412 ^ 1786687508u32;
    let mut v22414: u32 = v22413 << 1 as u64;
    let mut v22415: u32 = v22414 & 67109864u32;
    let mut v22416: u32 = v22413.wrapping_add(3263539700u32);
    let mut v22417: u32 = v22416.wrapping_sub(v22415);
    let mut v22418: u64 = prefix_read_sized::<8>(ctx, (*s).v7068);
    let mut v22419: u64 = v22418
        & (1982245472 as u64);
    let mut v22420: u64 = v22419
        ^ (4294967291 as u64);
    let mut v22421: u64 = prefix_read_sized::<8>(ctx, (*s).v7451);
    let mut v22422: u64 = v22421
        .wrapping_add(991122739 as u64);
    let mut v22423: u64 = v22422.wrapping_add(v22420);
    let mut v22424: u32 = v22417 ^ 1352002983u32;
    let mut v22425: u32 = v22424.wrapping_mul(5621u32);
    let mut v22426: u32 = v22425 ^ 2067766201u32;
    let mut v22427: u32 = v22424.wrapping_mul(11242u32);
    let mut v22428: u32 = v22427 & 1988048754u32;
    let mut v22429: u32 = v22426.wrapping_add(2240298025u32);
    let mut v22430: u32 = v22429.wrapping_add(v22428);
    let mut v22431: u64 = v22430 as u64;
    let mut v22432: u64 = v22431
        .wrapping_mul(2859588109 as u64);
    let mut v22433: u64 = v22432 >> 44 as u64;
    let mut v22434: u32 = v22433 as u32;
    let mut v22435: u32 = v22434.wrapping_mul(4294961144u32);
    let mut v22436: u32 = v22435.wrapping_add(v22430);
    let mut v22437: u64 = v22436 as u64;
    let mut v22438: u64 = v22423
        & (4294967295 as u64);
    let mut v22439: u64 = v22438 << 1 as u64;
    let mut v22440: u64 = v22439
        & (8041070488 as u64);
    let mut v22441: u64 = v22440
        ^ (1442884096 as u64);
    let mut v22442: u64 = v22438
        ^ (8532552728687618814 as u64);
    let mut v22443: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v22444: u64 = v22443
        .wrapping_add(2338 as u64);
    prefix_write_sized::<1>(ctx, v22444, 81 as u64);
    let mut v22446: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22447: u64 = v22443.wrapping_add(v22437);
    let mut v22448: u64 = prefix_read_sized::<1>(ctx, v22447);
    let mut v22449: u64 = v22446
        .wrapping_add(2969336996048585495 as u64);
    let mut v22450: u64 = v22449.wrapping_add(v22442);
    let mut v22451: u64 = v22450.wrapping_add(v22441);
    let mut v22452: u64 = v22448 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22451, v22452);
    let mut v22454: u32 = ((*s).v22134 as u64
        >> 16 as u64) as u32;
    let mut v22455: u32 = v22454 & 255u32;
    let mut v22456: u32 = v22455 ^ 59u32;
    let mut v22457: u32 = v22456 << 1 as u64;
    let mut v22458: u32 = v22457 & 14u32;
    let mut v22459: u32 = v22456.wrapping_add(62710023u32);
    let mut v22460: u32 = v22459.wrapping_sub(v22458);
    let mut v22461: u32 = v22460 ^ 31257030u32;
    let mut v22462: u32 = v22461 << 1 as u64;
    let mut v22463: u32 = v22462 & 12591662u32;
    let mut v22464: u32 = v22461.wrapping_add(1426051351u32);
    let mut v22465: u32 = v22464.wrapping_sub(v22463);
    let mut v22466: u32 = v22465 ^ 1453310235u32;
    let mut v22467: u32 = v22466.wrapping_mul(5621u32);
    let mut v22468: u32 = v22467 ^ 1609476595u32;
    let mut v22469: u32 = v22466.wrapping_mul(11242u32);
    let mut v22470: u32 = v22469 & 1071469542u32;
    let mut v22471: u32 = v22468.wrapping_add(2686935298u32);
    let mut v22472: u32 = v22471.wrapping_add(v22470);
    let mut v22473: u64 = v22472 as u64;
    let mut v22474: u64 = v22473
        .wrapping_mul(2859588109 as u64);
    let mut v22475: u64 = v22474 >> 44 as u64;
    let mut v22476: u32 = v22475 as u32;
    let mut v22477: u32 = v22476.wrapping_mul(4294961144u32);
    let mut v22478: u32 = v22477.wrapping_add(v22472);
    let mut v22479: u64 = v22478 as u64;
    let mut v22480: u64 = prefix_read_sized::<8>(ctx, (*s).v16429);
    let mut v22481: u64 = v22480 << 1 as u64;
    let mut v22482: u64 = v22481
        & (7499278918 as u64);
    let mut v22483: u64 = v22480
        ^ (13816665407047529763 as u64);
    let mut v22484: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22485: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v22486: u64 = v22485.wrapping_add(v22479);
    let mut v22487: u64 = prefix_read_sized::<1>(ctx, v22486);
    let mut v22488: u64 = v22483
        .wrapping_add(16131968391849987520 as u64);
    let mut v22489: u64 = v22488.wrapping_add(v22484);
    let mut v22490: u64 = v22489.wrapping_add(v22482);
    let mut v22491: u64 = v22487 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22490, v22491);
    let mut v22493: u32 = (v22260 as u64 >> 16 as u64)
        as u32;
    let mut v22494: u32 = v22493 & 255u32;
    let mut v22495: u32 = v22494 ^ 38u32;
    let mut v22496: u32 = v22495 << 1 as u64;
    let mut v22497: u32 = v22496 & 54u32;
    let mut v22498: u32 = v22495.wrapping_add(1018822939u32);
    let mut v22499: u32 = v22498.wrapping_sub(v22497);
    let mut v22500: u32 = v22499 ^ 1455103899u32;
    let mut v22501: u32 = v22500 << 1 as u64;
    let mut v22502: u32 = v22501 & 335601510u32;
    let mut v22503: u32 = v22500.wrapping_add(261910451u32);
    let mut v22504: u32 = v22503.wrapping_sub(v22502);
    let mut v22505: u32 = v22504 ^ 1704817067u32;
    let mut v22506: u32 = v22505.wrapping_mul(5621u32);
    let mut v22507: u32 = v22506 ^ 4277391353u32;
    let mut v22508: u32 = v22505.wrapping_mul(11242u32);
    let mut v22509: u32 = v22508 & 2112331762u32;
    let mut v22510: u32 = v22507.wrapping_add(19020540u32);
    let mut v22511: u32 = v22510.wrapping_add(v22509);
    let mut v22512: u64 = v22511 as u64;
    let mut v22513: u64 = v22512
        .wrapping_mul(2859588109 as u64);
    let mut v22514: u64 = v22513 >> 44 as u64;
    let mut v22515: u32 = v22514 as u32;
    let mut v22516: u32 = v22515.wrapping_mul(4294961144u32);
    let mut v22517: u32 = v22516.wrapping_add(v22511);
    let mut v22518: u64 = v22517 as u64;
    let mut v22519: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v22520: u64 = v22519
        .wrapping_add(783 as u64);
    prefix_write_sized::<1>(ctx, v22520, 243 as u64);
    let mut v22522: u64 = v22519.wrapping_add(v22518);
    let mut v22523: u64 = prefix_read_sized::<1>(ctx, v22522);
    let mut v22524: u64 = prefix_read_sized::<8>(ctx, (*s).v7142);
    let mut v22525: u64 = v22524 << 1 as u64;
    let mut v22526: u64 = v22525
        & (8296051676 as u64);
    let mut v22527: u64 = v22524
        ^ (18368412563097377262 as u64);
    let mut v22528: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22529: u64 = v22527
        .wrapping_add(11580221235800140021 as u64);
    let mut v22530: u64 = v22529.wrapping_add(v22528);
    let mut v22531: u64 = v22530.wrapping_add(v22526);
    let mut v22532: u64 = v22523 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22531, v22532);
    let mut v22534: u32 = v22228 & 255u32;
    let mut v22535: u32 = v22534 ^ 210u32;
    let mut v22536: u32 = v22535 << 1 as u64;
    let mut v22537: u32 = v22536 & 374u32;
    let mut v22538: u32 = v22535.wrapping_add(667711675u32);
    let mut v22539: u32 = v22538.wrapping_sub(v22537);
    let mut v22540: u32 = v22539 ^ 46948251u32;
    let mut v22541: u32 = v22540 << 1 as u64;
    let mut v22542: u32 = v22541 & 1207978074u32;
    let mut v22543: u32 = v22540.wrapping_add(1856402477u32);
    let mut v22544: u32 = v22543.wrapping_sub(v22542);
    let mut v22545: u32 = v22544 ^ 1269191661u32;
    let mut v22546: u32 = v22545.wrapping_mul(5621u32);
    let mut v22547: u32 = v22546 ^ 4288675758u32;
    let mut v22548: u32 = v22545.wrapping_mul(11242u32);
    let mut v22549: u32 = v22548 & 2134900572u32;
    let mut v22550: u32 = v22547.wrapping_add(36869778u32);
    let mut v22551: u32 = v22550.wrapping_add(v22549);
    let mut v22552: u64 = v22551 as u64;
    let mut v22553: u64 = v22552
        .wrapping_mul(2859588109 as u64);
    let mut v22554: u64 = v22553 >> 44 as u64;
    let mut v22555: u32 = v22554 as u32;
    let mut v22556: u32 = v22555.wrapping_mul(4294961144u32);
    let mut v22557: u32 = v22556.wrapping_add(v22551);
    let mut v22558: u64 = v22557 as u64;
    let mut v22559: u64 = prefix_read_sized::<8>(ctx, (*s).v2758);
    let mut v22560: u64 = v22559
        .wrapping_add(4567 as u64);
    prefix_write_sized::<1>(ctx, v22560, 33 as u64);
    let mut v22562: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v22563: u64 = v22562.wrapping_add(v22558);
    let mut v22564: u64 = prefix_read_sized::<1>(ctx, v22563);
    let mut v22565: u64 = prefix_read_sized::<8>(ctx, (*s).v16179);
    let mut v22566: u64 = v22565 << 1 as u64;
    let mut v22567: u64 = v22566
        & (7423915682 as u64);
    let mut v22568: u64 = v22565
        ^ (10790549862496598865 as u64);
    let mut v22569: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22570: u64 = v22568
        .wrapping_add(711339862691366802 as u64);
    let mut v22571: u64 = v22570.wrapping_add(v22569);
    let mut v22572: u64 = v22571.wrapping_add(v22567);
    let mut v22573: u64 = v22564 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22572, v22573);
    let mut v22575: u32 = v22186 & 255u32;
    let mut v22576: u32 = v22575 ^ 87u32;
    let mut v22577: u32 = v22576 << 1 as u64;
    let mut v22578: u32 = v22577 & 308u32;
    let mut v22579: u32 = v22576.wrapping_add(19781018u32);
    let mut v22580: u32 = v22579.wrapping_sub(v22578);
    let mut v22581: u32 = v22580 ^ 38720922u32;
    let mut v22582: u32 = v22581 << 1 as u64;
    let mut v22583: u32 = v22582 & 67111964u32;
    let mut v22584: u32 = v22581.wrapping_add(43034126u32);
    let mut v22585: u32 = v22584.wrapping_sub(v22583);
    let mut v22586: u32 = v22585 ^ 32745199u32;
    let mut v22587: u32 = v22586.wrapping_mul(5621u32);
    let mut v22588: u32 = v22587 ^ 2146284543u32;
    let mut v22589: u32 = v22586.wrapping_mul(11242u32);
    let mut v22590: u32 = v22589 & 2145085438u32;
    let mut v22591: u32 = v22588.wrapping_add(2179260993u32);
    let mut v22592: u32 = v22591.wrapping_add(v22590);
    let mut v22593: u64 = v22592 as u64;
    let mut v22594: u64 = v22593
        .wrapping_mul(2859588109 as u64);
    let mut v22595: u64 = v22594 >> 44 as u64;
    let mut v22596: u32 = v22595 as u32;
    let mut v22597: u32 = v22596.wrapping_mul(4294961144u32);
    let mut v22598: u32 = v22597.wrapping_add(v22592);
    let mut v22599: u64 = v22598 as u64;
    let mut v22600: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v22601: u64 = v22600.wrapping_add(v22599);
    let mut v22602: u64 = prefix_read_sized::<1>(ctx, v22601);
    let mut v22603: u64 = prefix_read_sized::<8>(ctx, (*s).v16589);
    let mut v22604: u32 = v22603 as u32;
    let mut v22605: u32 = v22604 ^ 1692279264u32;
    let mut v22606: u32 = v22605 << 1 as u64;
    let mut v22607: u32 = v22606 & 799054720u32;
    let mut v22608: u32 = v22607 ^ 4294967285u32;
    let mut v22609: u32 = v22605.wrapping_add(399527366u32);
    let mut v22610: u32 = v22609.wrapping_add(v22608);
    let mut v22611: u32 = v22610 ^ 399527365u32;
    let mut v22612: u64 = v22611 as u64;
    let mut v22613: u64 = v22612 << 1 as u64;
    let mut v22614: u64 = v22613
        & (8522727034 as u64);
    let mut v22615: u64 = v22612
        ^ (2008296264847802173 as u64);
    let mut v22616: u64 = prefix_read_sized::<8>(ctx, v22177);
    let mut v22617: u64 = v22616
        .wrapping_add(9493593460340163494 as u64);
    let mut v22618: u64 = v22617.wrapping_add(v22615);
    let mut v22619: u64 = v22618.wrapping_add(v22614);
    let mut v22620: u64 = v22602 & (255 as u64);
    prefix_write_sized::<1>(ctx, v22619, v22620);
    let mut v22622: u32 = (v22260 as u64 >> 8 as u64)
        as u32;
    let mut v22623: u32 = v22622 & 255u32;
    let mut v22624: u32 = v22623 ^ 62u32;
    let mut v22625: u32 = v22624 << 1 as u64;
    let mut v22626: u32 = v22625 & 424u32;
    let mut v22627: u32 = v22624.wrapping_add(44039892u32);
    let mut v22628: u32 = v22627.wrapping_sub(v22626);
    let mut v22629: u64 = prefix_read_sized::<8>(ctx, (*s).v16349);
    let mut v22630: u64 = v22629
        & (552100424 as u64);
    let mut v22631: u64 = v22630
        ^ (4294967289 as u64);
    let mut v22632: u64 = prefix_read_sized::<8>(ctx, (*s).v7371);
    let mut v22633: u64 = v22632
        .wrapping_add(276050216 as u64);
    let mut v22634: u64 = v22633.wrapping_add(v22631);
    let mut v22635: u64 = v22634
        & (4294967295 as u64);
    let mut v22636: u32 = v22260 << 1 as u64;
    let mut v22637: u32 = v22636 & 212u32;
    let mut v22638: u32 = v22260 & 255u32;
    let mut v22639: u32 = v22638.wrapping_add(1251254378u32);
    let mut v22640: u32 = v22639.wrapping_sub(v22637);
    let mut v22641: u32 = v22640 ^ 187084910u32;
    let mut v22642: u32 = v22641 << 1 as u64;
    let mut v22643: u32 = v22642 & 40121038u32;
    let mut v22644: u32 = v22641.wrapping_add(25139559u32);
    let mut v22645: u32 = v22644.wrapping_sub(v22643);
    let mut v22646: u32 = v22260 << 2 as u64;
    let mut v22647: u32 = v22646 & 32u32;
    let mut v22648: u32 = v22636.wrapping_sub(v22647);
    let mut v22649: u32 = v22648.wrapping_add(17u32);
    let mut v22650: u32 = v22649 & 128u32;
    let mut v22651: u32 = v22650.wrapping_mul(3u32);
    let mut v22652: u32 = v22651 ^ 2146825973u32;
    let mut v22653: u32 = v22645 ^ 1087216807u32;
    let mut v22654: u32 = v22652.wrapping_add(2148141323u32);
    let mut v22655: u32 = v22654.wrapping_add(v22653);
    let mut v22656: u32 = v22655 ^ 4277131118u32;
    let mut v22657: u32 = v22655 << 1 as u64;
    let mut v22658: u32 = v22657 & 4259294940u32;
    let mut v22659: u32 = v22658.wrapping_add(v22656);
    let mut v22660: u32 = v22659.wrapping_mul(5621u32);
    let mut v22661: u32 = v22660.wrapping_add(1472908730u32);
    let mut v22662: u64 = v22661 as u64;
    let mut v22663: u64 = v22662
        .wrapping_mul(2859588109 as u64);
    let mut v22664: u64 = v22663 >> 44 as u64;
    let mut v22665: u32 = v22664 as u32;
    let mut v22666: u32 = v22665.wrapping_mul(4294961144u32);
    let mut v22667: u32 = v22666.wrapping_add(v22661);
    let mut v22668: u64 = v22667 as u64;
    let mut v22669: u32 = v22628 ^ 12173012u32;
    let mut v22670: u32 = v22669 << 1 as u64;
    let mut v22671: u32 = v22670 & 4719956u32;
    let mut v22672: u32 = v22669.wrapping_add(158670506u32);
    let mut v22673: u32 = v22672.wrapping_sub(v22671);
    let mut v22674: u64 = v22259
        & (4294967295 as u64);
    let mut v22675: u64 = v22674 ^ (28416549 as u64);
    prefix_write_sized::<4>(ctx, (*s).v16179, v22675);
    let mut v22677: u64 = (*s).v21903
        ^ (1793320992 as u64);
    prefix_write_sized::<4>(ctx, (*s).v16429, v22677);
    let mut v22679: u64 = (*s).v22015
        & (4294967295 as u64);
    let mut v22680: u64 = v22679
        ^ (1099910231 as u64);
    prefix_write_sized::<4>(ctx, (*s).v16589, v22680);
    let mut v22682: u64 = (*s).v22133
        & (4294967295 as u64);
    let mut v22683: u64 = v22682
        ^ (1729450041 as u64);
    prefix_write_sized::<4>(ctx, (*s).v16349, v22683);
    let mut v22685: u64 = (*s).v21903 >> 8 as u64;
    let mut v22686: u64 = (*s).v22133 >> 24 as u64;
    let mut v22687: u64 = v22686 & (255 as u64);
    let mut v22688: u64 = prefix_read_sized::<8>(ctx, (*s).v6982);
    let mut v22689: u64 = v22688
        .wrapping_add(1616 as u64);
    prefix_write_sized::<1>(ctx, v22689, 237 as u64);
    let mut v22691: u32 = v22673 ^ 190013075u32;
    let mut v22692: u64 = v22691 as u64;
    let mut v22693: u64 = prefix_read_sized::<8>(ctx, (*s).v25);
    let mut v22694: u64 = v22693
        .wrapping_add(2 as u64);
    let mut v22695: u64 = v22694
        & (4294967295 as u64);
    let mut v22696: u64 = v22693 << 32 as u64;
    let mut v22697: u64 = (v22696 as i64 >> 30 as u64)
        as u64;
    let mut v22698: u64 = v22697.wrapping_add((*s).v21864);
    let mut v22699: u64 = prefix_read_sized::<4>(ctx, v22698);
    let mut v22700: u64 = v22699 << 32 as u64;
    let mut v22701: u64 = (v22700 as i64 >> 32 as u64)
        as u64;
    let mut v22702: u64 = (*s)
        .p1
        .wrapping_add(3198960 as u64);
    let mut v22703: u64 = v22702.wrapping_add(v22701);
    let mut v22704: u32 = v22691.wrapping_mul(5621u32);
    let mut v22705: u64 = v22704 as u64;
    *(*s).p0 = v22705;
    *(*s).v0 = v22668;
    *(*s).v1 = v22703;
    *(*s).v2 = v22683;
    *(*s).v3 = v22615;
    *(*s).v5 = v22692;
    *(*s).v7 = (*s).v8;
    *(*s).v9 = (*s).v10;
    *(*s).v11 = v22687;
    *(*s).v13 = v22695;
    *(*s).v15 = v22635;
    *(*s).v16 = (*s).v21864;
    *(*s).v17 = v22259;
    *(*s).v18 = (*s).v21903;
    *(*s).v19 = (*s).v21903;
    *(*s).v20 = v22685;
    *(*s).v21 = 0 as u64;
    *(*s).v22 = 2049 as u64;
    let mut v22724: u64 = v22703.wrapping_sub((*s).p1);
    (*s).result = v22724;
    return 0xffffffff as u32;
}
