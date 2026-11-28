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
pub(crate) unsafe fn temari_payload_block_3ddd70_chunk_2(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_3ddd70_state,
) -> u32 {
    let mut v2925: u64 = (*s).v2924.wrapping_add((*s).v2922);
    let mut v2926: u32 = v2925 as u32;
    let mut v2927: u64 = v2925 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1811, v2927);
    let mut v2929: u32 = (*s).v2884.wrapping_add(2166358081u32);
    let mut v2930: u32 = v2929.wrapping_add(v2926);
    let mut v2931: u32 = v2930 ^ 1872010354u32;
    let mut v2932: u32 = v2930 << 1 as u64;
    let mut v2933: u32 = v2932 & 3744020708u32;
    let mut v2934: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1795);
    let mut v2935: u32 = v2934 as u32;
    let mut v2936: u32 = v2935 ^ 3656311603u32;
    let mut v2937: u64 = v2936 as u64;
    let mut v2938: u32 = v2931.wrapping_add(v2936);
    let mut v2939: u32 = v2938.wrapping_add(v2933);
    temari_payload_write_sized::<8>(ctx, (*s).v969, v2937);
    let mut v2941: u32 = v2939 << 1 as u64;
    let mut v2942: u32 = v2941.wrapping_add(550946590u32);
    let mut v2943: u32 = v2942 & 2771451386u32;
    let mut v2944: u32 = v2939.wrapping_add(3808682636u32);
    let mut v2945: u32 = v2944.wrapping_sub(v2943);
    let mut v2946: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550104 as u64);
    let mut v2947: u64 = temari_payload_read_sized::<4>(ctx, v2946);
    let mut v2948: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1707);
    let mut v2949: u64 = v2948 ^ v2947;
    let mut v2950: u32 = v2949 as u32;
    let mut v2951: u32 = v2945 ^ v2950;
    let mut v2952: u32 = v2951 ^ 1920113165u32;
    let mut v2953: u64 = v2952 as u64;
    let mut v2954: u64 = v2953
        .wrapping_mul(1528383985 as u64);
    let mut v2955: u64 = v2954 >> 61 as u64;
    let mut v2956: u32 = v2955 as u32;
    let mut v2957: u32 = v2956.wrapping_mul(2786286865u32);
    let mut v2958: u32 = v2957.wrapping_add(v2952);
    let mut v2959: u32 = v2958 << 1 as u64;
    let mut v2960: u32 = v2958 ^ 1413482528u32;
    let mut v2961: u32 = v2959 & 1468002238u32;
    let mut v2962: u32 = v2952.wrapping_add(2881484768u32);
    let mut v2963: u32 = v2962.wrapping_add(v2960);
    let mut v2964: u32 = v2963.wrapping_sub(v2961);
    let mut v2965: u32 = v2964 ^ 190u32;
    let mut v2966: u32 = v2965.wrapping_add(v2958);
    let mut v2967: u64 = v2966 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2161, v2967);
    let mut v2969: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v2970: u32 = v2969 as u32;
    let mut v2971: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2970 as u64
    } else {
        (v2970 as u64)
            << (24 as u64 & 31 as u64)
            | v2970 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2972: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549856 as u64);
    let mut v2973: u64 = temari_payload_read_sized::<4>(ctx, v2972);
    let mut v2974: u32 = v2973 as u32;
    let mut v2975: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2906);
    let mut v2976: u32 = v2975 as u32;
    let mut v2977: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        (*s).v2904 as u64
    } else {
        ((*s).v2904 as u64)
            << (16 as u64 & 31 as u64)
            | (*s).v2904 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2978: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2976 as u64
    } else {
        (v2976 as u64)
            << (8 as u64 & 31 as u64)
            | v2976 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2979: u32 = (*s).v2849 ^ (*s).v2826;
    let mut v2980: u32 = v2979 ^ (*s).v2756;
    let mut v2981: u32 = v2980 ^ 1065568445u32;
    let mut v2982: u32 = v2981.wrapping_add(1u32);
    let mut v2983: u32 = v2982.wrapping_add(v2936);
    let mut v2984: u32 = v2983 ^ 3084877297u32;
    let mut v2985: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1091);
    let mut v2986: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1289);
    let mut v2987: u64 = v2986 << 1 as u64;
    let mut v2988: u64 = v2987.wrapping_add(v2985);
    let mut v2989: u32 = v2988 as u32;
    let mut v2990: u64 = v2988 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1823, v2990);
    let mut v2992: u32 = (v2951 as u64 >> 8 as u64)
        as u32;
    let mut v2993: u32 = v2992 & 255u32;
    let mut v2994: u64 = v2993 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1010, v2994);
    let mut v2996: u32 = v2983 << 1 as u64;
    let mut v2997: u32 = v2996 & 1874787298u32;
    let mut v2998: u32 = v2997.wrapping_add(v2984);
    let mut v2999: u32 = v2998.wrapping_add(v2989);
    let mut v3000: u32 = v2999 << 1 as u64;
    let mut v3001: u32 = v3000.wrapping_add(10618040u32);
    let mut v3002: u32 = v3001 & 87741166u32;
    let mut v3003: u32 = (*s).v2921 ^ 1764497153u32;
    let mut v3004: u64 = v3003 as u64;
    let mut v3005: u64 = (*s).v2902.wrapping_add(v3004);
    let mut v3006: u64 = v3005 << 2 as u64;
    let mut v3007: u64 = v3004
        ^ (145246613479264324 as u64);
    let mut v3008: u32 = v3003 << 1 as u64;
    let mut v3009: u32 = v3008 & 2105204598u32;
    let mut v3010: u64 = v3009 as u64;
    let mut v3011: u64 = v3007.wrapping_sub(v3010);
    let mut v3012: u64 = (*s)
        .v2906
        .wrapping_add(18347097172039130992 as u64);
    let mut v3013: u64 = v3012.wrapping_add(v3006);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3013);
    let mut v3015: u32 = (v2951 as u64 >> 16 as u64)
        as u32;
    let mut v3016: u32 = v3015 & 255u32;
    let mut v3017: u32 = v3016 ^ 106u32;
    let mut v3018: u32 = v3017 << 1 as u64;
    let mut v3019: u32 = v3018 & 394u32;
    let mut v3020: u32 = v3017.wrapping_add(2309306309u32);
    let mut v3021: u32 = v3020.wrapping_sub(v3019);
    let mut v3022: u32 = v3021 ^ 461462981u32;
    let mut v3023: u32 = v3022 << 1 as u64;
    let mut v3024: u32 = v3023 & 4238220u32;
    let mut v3025: u32 = v3022.wrapping_add(3438335430u32);
    let mut v3026: u32 = v3025.wrapping_sub(v3024);
    let mut v3027: u64 = temari_payload_read_sized::<4>(ctx, v3013);
    let mut v3028: u32 = v3027 as u32;
    let mut v3029: u32 = v3026 ^ 1591001054u32;
    let mut v3030: u64 = v3029 as u64;
    let mut v3031: u64 = v3011.wrapping_add(v3030);
    let mut v3032: u64 = v3031 << 2 as u64;
    let mut v3033: u64 = v3030
        ^ (21546478710888520 as u64);
    let mut v3034: u32 = v3029 << 1 as u64;
    let mut v3035: u32 = v3034 & 2089668462u32;
    let mut v3036: u64 = v3035 as u64;
    let mut v3037: u64 = v3033.wrapping_sub(v3036);
    let mut v3038: u64 = v3013
        .wrapping_add(17865757619792494320 as u64);
    let mut v3039: u64 = v3038.wrapping_add(v3032);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3039);
    let mut v3041: u64 = v3037 << 2 as u64;
    let mut v3042: u32 = v2999.wrapping_add(2263772115u32);
    let mut v3043: u32 = v3042.wrapping_sub(v3002);
    let mut v3044: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550048 as u64);
    let mut v3045: u64 = temari_payload_read_sized::<4>(ctx, v3044);
    let mut v3046: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1496);
    let mut v3047: u64 = v3046 ^ v3045;
    let mut v3048: u32 = v3047 as u32;
    let mut v3049: u32 = v3043 ^ v3048;
    let mut v3050: u64 = v3049 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1411, v3050);
    let mut v3052: u32 = v3049 & 255u32;
    let mut v3053: u32 = v3052 ^ 94u32;
    let mut v3054: u32 = v3053 << 1 as u64;
    let mut v3055: u32 = v3054 & 366u32;
    let mut v3056: u32 = v3053.wrapping_add(486909111u32);
    let mut v3057: u32 = v3056.wrapping_sub(v3055);
    let mut v3058: u32 = v3057 ^ 1867855039u32;
    let mut v3059: u32 = v3058 << 1 as u64;
    let mut v3060: u32 = v3059 & 1151404296u32;
    let mut v3061: u32 = v3058.wrapping_add(727510148u32);
    let mut v3062: u32 = v3061.wrapping_sub(v3060);
    let mut v3063: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v3064: u64 = temari_payload_read_sized::<4>(ctx, (*s).v878);
    let mut v3065: u64 = v3064 ^ v3063;
    let mut v3066: u64 = v3065 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v920, v3066);
    let mut v3068: u32 = v3065 as u32;
    let mut v3069: u32 = v3068 & 255u32;
    let mut v3070: u32 = v3069 ^ 167u32;
    let mut v3071: u32 = v3070 << 1 as u64;
    let mut v3072: u32 = v3071 & 508u32;
    let mut v3073: u32 = v3070.wrapping_add(763395070u32);
    let mut v3074: u32 = v3073.wrapping_sub(v3072);
    let mut v3075: u32 = v3074 ^ 219184125u32;
    let mut v3076: u32 = v3075 << 1 as u64;
    let mut v3077: u32 = v3076 & 1090526368u32;
    let mut v3078: u32 = v3075.wrapping_add(816483920u32);
    let mut v3079: u32 = v3078.wrapping_sub(v3077);
    let mut v3080: u64 = v3039
        .wrapping_add(18360558158865997536 as u64);
    let mut v3081: u64 = v3080.wrapping_add(v3041);
    let mut v3082: u64 = temari_payload_read_sized::<4>(ctx, v3039);
    let mut v3083: u64 = v3082 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v871, v3083);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3081);
    let mut v3086: u32 = (v2951 as u64 >> 22 as u64)
        as u32;
    let mut v3087: u32 = v3086 & 1020u32;
    let mut v3088: u32 = v3087 ^ 456u32;
    let mut v3089: u64 = v3088 as u64;
    let mut v3090: u64 = v3081.wrapping_add(v3089);
    let mut v3091: u64 = temari_payload_read_sized::<4>(ctx, v3090);
    let mut v3092: u32 = v3091 as u32;
    let mut v3093: u32 = v3062 ^ 1493990560u32;
    let mut v3094: u64 = v3093 as u64;
    let mut v3095: u64 = v3037.wrapping_add(v3094);
    let mut v3096: u64 = v3095 << 2 as u64;
    let mut v3097: u64 = v3096.wrapping_add(v3080);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3097);
    let mut v3099: u64 = temari_payload_read_sized::<4>(ctx, v3097);
    let mut v3100: u64 = v3094 << 1 as u64;
    let mut v3101: u64 = v3100 & (4160609790 as u64);
    let mut v3102: u64 = v3094
        ^ (614741374973055232 as u64);
    let mut v3103: u32 = v3079 ^ 272273108u32;
    let mut v3104: u64 = v3103 as u64;
    let mut v3105: u64 = v3104.wrapping_add(v3094);
    let mut v3106: u64 = v3105.wrapping_add(v3102);
    let mut v3107: u64 = v3106.wrapping_sub(v3101);
    let mut v3108: u64 = v3107 << 2 as u64;
    let mut v3109: u64 = v3104
        ^ (1198559086215508002 as u64);
    let mut v3110: u32 = v3103 << 1 as u64;
    let mut v3111: u32 = v3110 & 2141036474u32;
    let mut v3112: u64 = v3111 as u64;
    let mut v3113: u64 = v3109.wrapping_sub(v3112);
    let mut v3114: u64 = v3081
        .wrapping_add(15987778573817330688 as u64);
    let mut v3115: u64 = v3114.wrapping_add(v3108);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3115);
    let mut v3117: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1010);
    let mut v3118: u32 = v3117 as u32;
    let mut v3119: u32 = v3118 ^ 25u32;
    let mut v3120: u32 = v3119 << 1 as u64;
    let mut v3121: u32 = v3120 & 164u32;
    let mut v3122: u32 = v3119.wrapping_add(145406546u32);
    let mut v3123: u32 = v3122.wrapping_sub(v3121);
    let mut v3124: u32 = v3123 ^ 48536274u32;
    let mut v3125: u32 = v3124 << 1 as u64;
    let mut v3126: u32 = v3125 & 336070382u32;
    let mut v3127: u32 = v3124.wrapping_add(237280119u32);
    let mut v3128: u32 = v3127.wrapping_sub(v3126);
    let mut v3129: u32 = v3128 ^ 74103668u32;
    let mut v3130: u64 = v3129 as u64;
    let mut v3131: u64 = v3113.wrapping_add(v3130);
    let mut v3132: u64 = v3131 << 2 as u64;
    let mut v3133: u64 = v3130 << 1 as u64;
    let mut v3134: u64 = v3133 & (5326631902 as u64);
    let mut v3135: u64 = v3130
        ^ (649380386564015632 as u64);
    let mut v3136: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1411);
    let mut v3137: u64 = v3136 >> 24 as u64;
    let mut v3138: u64 = v3115
        .wrapping_add(13652507728847519608 as u64);
    let mut v3139: u64 = v3138.wrapping_add(v3132);
    let mut v3140: u64 = temari_payload_read_sized::<4>(ctx, v3115);
    let mut v3141: u64 = v3140 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1010, v3141);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3139);
    let mut v3144: u64 = v3137 & (255 as u64);
    let mut v3145: u64 = v3144 ^ (48 as u64);
    let mut v3146: u64 = v3135.wrapping_add(v3145);
    let mut v3147: u64 = v3146.wrapping_sub(v3134);
    let mut v3148: u64 = v3147 << 2 as u64;
    let mut v3149: u64 = temari_payload_read_sized::<4>(ctx, v3139);
    let mut v3150: u64 = v3149 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v710, v3150);
    let mut v3152: u64 = v3145 << 2 as u64;
    let mut v3153: u64 = v3139
        .wrapping_add(15849222527453489088 as u64);
    let mut v3154: u64 = v3153.wrapping_add(v3148);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3154);
    let mut v3156: u64 = v3154.wrapping_sub(v3152);
    let mut v3157: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2124);
    let mut v3158: u32 = v3157 as u32;
    let mut v3159: u32 = v2977 ^ v2974;
    let mut v3160: u32 = v3159 ^ v2971;
    let mut v3161: u32 = v3160 ^ v2978;
    let mut v3162: u32 = v3161 ^ v3028;
    let mut v3163: u32 = v3162 ^ v3158;
    let mut v3164: u32 = (v3163 as u64 >> 8 as u64)
        as u32;
    let mut v3165: u32 = v3164 & 255u32;
    let mut v3166: u32 = v3165 ^ 222u32;
    let mut v3167: u32 = v3166 << 1 as u64;
    let mut v3168: u32 = v3167 & 250u32;
    let mut v3169: u32 = v3166.wrapping_add(3882746237u32);
    let mut v3170: u32 = v3169.wrapping_sub(v3168);
    let mut v3171: u32 = v3170 ^ 1633616383u32;
    let mut v3172: u32 = v3171 << 1 as u64;
    let mut v3173: u32 = v3172 & 136739394u32;
    let mut v3174: u32 = v3171.wrapping_add(3709549857u32);
    let mut v3175: u32 = v3174.wrapping_sub(v3173);
    let mut v3176: u64 = temari_payload_read_sized::<4>(ctx, v3154);
    let mut v3177: u64 = v3176 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1281, v3177);
    let mut v3179: u32 = v3175 ^ 1529494788u32;
    let mut v3180: u64 = v3179 as u64;
    let mut v3181: u64 = v3180 << 2 as u64;
    let mut v3182: u64 = v3181.wrapping_add(v3156);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3182);
    let mut v3184: u64 = temari_payload_read_sized::<4>(ctx, v3182);
    let mut v3185: u64 = v3184 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v925, v3185);
    let mut v3187: u64 = v3180 << 1 as u64;
    let mut v3188: u64 = v3187 & (2919087004 as u64);
    let mut v3189: u64 = v3180
        ^ (1846764229193966129 as u64);
    let mut v3190: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1411);
    let mut v3191: u32 = v3190 as u32;
    let mut v3192: u32 = (v3191 as u64 >> 8 as u64)
        as u32;
    let mut v3193: u32 = v3192 & 255u32;
    let mut v3194: u32 = v3193 ^ 154u32;
    let mut v3195: u32 = v3194 << 1 as u64;
    let mut v3196: u32 = v3195 & 388u32;
    let mut v3197: u32 = v3194.wrapping_add(3143914434u32);
    let mut v3198: u32 = v3197.wrapping_sub(v3196);
    let mut v3199: u32 = v3198 ^ 929495266u32;
    let mut v3200: u32 = v3199 << 1 as u64;
    let mut v3201: u32 = v3200 & 134222542u32;
    let mut v3202: u32 = v3199.wrapping_add(1202800999u32);
    let mut v3203: u32 = v3202.wrapping_sub(v3201);
    let mut v3204: u32 = v3203 ^ 3417563759u32;
    let mut v3205: u64 = v3204 as u64;
    let mut v3206: u64 = v3189.wrapping_add(v3180);
    let mut v3207: u64 = v3206.wrapping_sub(v3188);
    let mut v3208: u64 = v3207.wrapping_add(v3205);
    let mut v3209: u64 = v3208 << 2 as u64;
    let mut v3210: u64 = v3209.wrapping_add(v3156);
    temari_payload_write_sized::<8>(ctx, (*s).v2129, v3210);
    let mut v3212: u64 = v3205 << 1 as u64;
    let mut v3213: u64 = v3212 & (2146400250 as u64);
    let mut v3214: u64 = v3205
        ^ (36602829062292482 as u64);
    let mut v3215: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2161);
    let mut v3216: u32 = v2964 << 1 as u64;
    let mut v3217: u32 = v3216 & 124u32;
    let mut v3218: u32 = v3215 as u32;
    let mut v3219: u32 = v3217.wrapping_add(66u32);
    let mut v3220: u32 = v3219.wrapping_add(v3218);
    let mut v3221: u32 = v3220 & 255u32;
    let mut v3222: u32 = v3220 << 1 as u64;
    let mut v3223: u32 = v3222 & 188u32;
    let mut v3224: u32 = v3163 & 255u32;
    let mut v3225: u32 = v3224 ^ 194u32;
    let mut v3226: u32 = v3225 << 1 as u64;
    let mut v3227: u32 = v3226 & 256u32;
    let mut v3228: u32 = v3225.wrapping_add(1009435264u32);
    let mut v3229: u32 = v3228.wrapping_sub(v3227);
    let mut v3230: u32 = v3229 ^ 254795649u32;
    let mut v3231: u32 = v3230 << 1 as u64;
    let mut v3232: u32 = v3231 & 1611276898u32;
    let mut v3233: u32 = v3230.wrapping_add(2016882993u32);
    let mut v3234: u32 = v3233.wrapping_sub(v3232);
    let mut v3235: u64 = v3210
        .wrapping_add(11059687156933687100 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2161, v3235);
    let mut v3237: u32 = v3221.wrapping_add(640400734u32);
    let mut v3238: u32 = v3237.wrapping_sub(v3223);
    let mut v3239: u32 = v3238 ^ 640400734u32;
    let mut v3240: u64 = v3239 as u64;
    let mut v3241: u64 = v3214.wrapping_add(v3240);
    let mut v3242: u64 = v3241.wrapping_sub(v3213);
    let mut v3243: u64 = v3242 << 2 as u64;
    let mut v3244: u64 = v3240
        ^ (71212106248 as u64);
    let mut v3245: u32 = v3239 << 1 as u64;
    let mut v3246: u32 = v3245 & 3054u32;
    let mut v3247: u64 = v3246 as u64;
    let mut v3248: u32 = v3234 ^ 1261579305u32;
    let mut v3249: u64 = v3248 as u64;
    let mut v3250: u64 = v3210
        .wrapping_add(10913275840684517172 as u64);
    let mut v3251: u64 = v3250.wrapping_add(v3243);
    let mut v3252: u64 = v3249 << 1 as u64;
    let mut v3253: u64 = v3252 & (3757951422 as u64);
    let mut v3254: u64 = v3249
        ^ (4215817882296195872 as u64);
    let mut v3255: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v3256: u32 = v3255 as u32;
    let mut v3257: u32 = (v3256 as u64 >> 24 as u64)
        as u32;
    let mut v3258: u64 = v3249
        .wrapping_add(4611685947215281656 as u64);
    let mut v3259: u64 = v3258.wrapping_add(v3244);
    let mut v3260: u64 = v3259.wrapping_sub(v3247);
    let mut v3261: u64 = v3242.wrapping_add(v3260);
    let mut v3262: u64 = v3261 << 2 as u64;
    let mut v3263: u64 = v3262.wrapping_add(v3250);
    let mut v3264: u32 = v3257 ^ 39u32;
    let mut v3265: u64 = v3264 as u64;
    let mut v3266: u64 = v3254.wrapping_add(v3265);
    let mut v3267: u64 = v3266.wrapping_sub(v3253);
    let mut v3268: u64 = v3267.wrapping_add(v3260);
    let mut v3269: u64 = v3242.wrapping_add(v3268);
    let mut v3270: u64 = v3269 << 2 as u64;
    let mut v3271: u64 = v3270.wrapping_add(v3250);
    temari_payload_write_sized::<8>(ctx, (*s).v2090, v3271);
    let mut v3273: u64 = v3265
        ^ (2378719117744341010 as u64);
    let mut v3274: u32 = v3264 << 1 as u64;
    let mut v3275: u32 = v3274 & 474u32;
    let mut v3276: u64 = v3275 as u64;
    let mut v3277: u32 = (v3163 as u64 >> 16 as u64)
        as u32;
    let mut v3278: u32 = v3277 & 255u32;
    let mut v3279: u32 = v3278 ^ 16u32;
    let mut v3280: u32 = v3279 << 1 as u64;
    let mut v3281: u32 = v3280 & 294u32;
    let mut v3282: u32 = v3279.wrapping_add(434667155u32);
    let mut v3283: u32 = v3282.wrapping_sub(v3281);
    let mut v3284: u32 = v3283 ^ 157817811u32;
    let mut v3285: u32 = v3284 << 1 as u64;
    let mut v3286: u32 = v3285 & 34568u32;
    let mut v3287: u32 = v3284.wrapping_add(157664132u32);
    let mut v3288: u32 = v3287.wrapping_sub(v3286);
    let mut v3289: u64 = v3271
        .wrapping_add(1583472544524768128 as u64);
    let mut v3290: u32 = v3288 ^ 434480808u32;
    let mut v3291: u64 = v3290 as u64;
    let mut v3292: u64 = v3273.wrapping_add(v3291);
    let mut v3293: u64 = v3292.wrapping_sub(v3276);
    let mut v3294: u64 = v3293 << 2 as u64;
    let mut v3295: u64 = v3289.wrapping_add(v3294);
    temari_payload_write_sized::<8>(ctx, (*s).v2070, v3295);
    let mut v3297: u64 = v3291 << 1 as u64;
    let mut v3298: u64 = v3297 & (4009742046 as u64);
    let mut v3299: u64 = v3291
        ^ (1306466173264599184 as u64);
    let mut v3300: u32 = (v3163 as u64 >> 24 as u64)
        as u32;
    let mut v3301: u64 = v3300 as u64;
    let mut v3302: u64 = v3295
        .wrapping_add(8931867602732187576 as u64);
    let mut v3303: u64 = v3299.wrapping_add(v3301);
    let mut v3304: u64 = v3303.wrapping_sub(v3298);
    let mut v3305: u64 = v3304 << 2 as u64;
    let mut v3306: u64 = v3302.wrapping_add(v3305);
    temari_payload_write_sized::<8>(ctx, (*s).v2101, v3306);
    let mut v3308: u64 = v3301
        ^ (87824802351436803 as u64);
    let mut v3309: u32 = (v3163 as u64 >> 23 as u64)
        as u32;
    let mut v3310: u32 = v3309 & 504u32;
    let mut v3311: u64 = v3310 as u64;
    let mut v3312: u64 = v3308.wrapping_sub(v3311);
    let mut v3313: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549304 as u64);
    let mut v3314: u64 = temari_payload_read_sized::<4>(ctx, v3313);
    let mut v3315: u64 = temari_payload_read_sized::<4>(ctx, (*s).v710);
    let mut v3316: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2161);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3316);
    let mut v3318: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2129);
    let mut v3319: u64 = v3318
        .wrapping_add(11059687156933687100 as u64);
    let mut v3320: u64 = temari_payload_read_sized::<4>(ctx, v3319);
    let mut v3321: u64 = v3320 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v710, v3321);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3251);
    let mut v3324: u64 = temari_payload_read_sized::<4>(ctx, v3251);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3263);
    let mut v3326: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1411);
    let mut v3327: u64 = temari_payload_read_sized::<4>(ctx, v3263);
    let mut v3328: u32 = v3327 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3289);
    let mut v3330: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3092 as u64
    } else {
        (v3092 as u64)
            << (8 as u64 & 31 as u64)
            | v3092 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3331: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3328 as u64
    } else {
        (v3328 as u64)
            << (16 as u64 & 31 as u64)
            | v3328 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3332: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549312 as u64);
    let mut v3333: u64 = temari_payload_read_sized::<4>(ctx, v3332);
    let mut v3334: u32 = v3333 as u32;
    let mut v3335: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v3336: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2090);
    let mut v3337: u64 = v3336
        .wrapping_add(1583472544524768128 as u64);
    let mut v3338: u64 = temari_payload_read_sized::<4>(ctx, v3337);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3302);
    let mut v3340: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2070);
    let mut v3341: u64 = v3340
        .wrapping_add(8931867602732187576 as u64);
    let mut v3342: u64 = temari_payload_read_sized::<4>(ctx, v3341);
    let mut v3343: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2101);
    let mut v3344: u64 = v3343
        .wrapping_add(13220879380651154880 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3344);
    let mut v3346: u32 = v3326 as u32;
    let mut v3347: u32 = (v3346 as u64 >> 16 as u64)
        as u32;
    let mut v3348: u32 = v3347 & 255u32;
    let mut v3349: u32 = v3348 ^ 115u32;
    let mut v3350: u32 = v3349 << 1 as u64;
    let mut v3351: u32 = v3350 & 164u32;
    let mut v3352: u32 = v3349.wrapping_add(254894930u32);
    let mut v3353: u32 = v3352.wrapping_sub(v3351);
    let mut v3354: u32 = v3353 ^ 87156498u32;
    let mut v3355: u32 = v3354 << 1 as u64;
    let mut v3356: u32 = v3355 & 268462018u32;
    let mut v3357: u32 = v3354.wrapping_add(1301558241u32);
    let mut v3358: u32 = v3357.wrapping_sub(v3356);
    let mut v3359: u32 = v3358 ^ 1200928745u32;
    let mut v3360: u64 = v3359 as u64;
    let mut v3361: u64 = v3312.wrapping_add(v3360);
    let mut v3362: u64 = v3361 << 2 as u64;
    let mut v3363: u64 = v3360 << 1 as u64;
    let mut v3364: u64 = v3363 & (2940076030 as u64);
    let mut v3365: u64 = v3360
        ^ (1382651454747115520 as u64);
    let mut v3366: u64 = v3365.wrapping_sub(v3364);
    let mut v3367: u64 = temari_payload_read_sized::<4>(ctx, v3344);
    let mut v3368: u64 = v3343
        .wrapping_add(12869580171245407668 as u64);
    let mut v3369: u64 = v3368.wrapping_add(v3362);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3369);
    let mut v3371: u32 = v3335 as u32;
    let mut v3372: u32 = (v3371 as u64 >> 16 as u64)
        as u32;
    let mut v3373: u32 = v3372 & 255u32;
    let mut v3374: u32 = v3373 ^ 49u32;
    let mut v3375: u32 = (v3371 as u64 >> 15 as u64)
        as u32;
    let mut v3376: u32 = v3375 & 28u32;
    let mut v3377: u32 = v3374.wrapping_sub(v3376);
    let mut v3378: u32 = v3377.wrapping_add(1825626382u32);
    let mut v3379: u32 = v3378 ^ 802224478u32;
    let mut v3380: u32 = v3379 << 1 as u64;
    let mut v3381: u32 = v3380 & 33561772u32;
    let mut v3382: u32 = v3379.wrapping_add(289250902u32);
    let mut v3383: u32 = v3382.wrapping_sub(v3381);
    let mut v3384: u64 = temari_payload_read_sized::<4>(ctx, v3369);
    let mut v3385: u32 = v3384 as u32;
    let mut v3386: u32 = v3331 ^ v3330;
    let mut v3387: u32 = v3386 ^ v3334;
    let mut v3388: u32 = v3387 ^ v3385;
    let mut v3389: u64 = v3388 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v920, v3389);
    let mut v3391: u32 = v3383 ^ 1379778143u32;
    let mut v3392: u64 = v3391 as u64;
    let mut v3393: u64 = v3366.wrapping_add(v3392);
    let mut v3394: u64 = v3393 << 2 as u64;
    let mut v3395: u64 = v3369
        .wrapping_add(12916138254721089536 as u64);
    let mut v3396: u64 = v3395.wrapping_add(v3394);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3396);
    let mut v3398: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1281);
    let mut v3399: u64 = temari_payload_read_sized::<4>(ctx, (*s).v925);
    let mut v3400: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549296 as u64);
    let mut v3401: u64 = temari_payload_read_sized::<4>(ctx, v3400);
    let mut v3402: u64 = temari_payload_read_sized::<4>(ctx, v3396);
    let mut v3403: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v3404: u64 = temari_payload_read_sized::<4>(ctx, (*s).v710);
    let mut v3405: u32 = v3404 as u32;
    let mut v3406: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3405 as u64
    } else {
        (v3405 as u64)
            << (24 as u64 & 31 as u64)
            | v3405 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3407: u64 = v3406 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v710, v3407);
    let mut v3409: u64 = temari_payload_read_sized::<4>(ctx, (*s).v871);
    let mut v3410: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549288 as u64);
    let mut v3411: u64 = temari_payload_read_sized::<4>(ctx, v3410);
    let mut v3412: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1807);
    let mut v3413: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550224 as u64);
    let mut v3414: u64 = temari_payload_read_sized::<4>(ctx, v3413);
    let mut v3415: u8 = ((v3412
        == (1602751330330010478 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v3416: u32 = v3367 as u32;
    let mut v3417: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3416 as u64
    } else {
        (v3416 as u64)
            << (8 as u64 & 31 as u64)
            | v3416 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3418: u64 = v3411 ^ v3409;
    let mut v3419: u32 = v3418 as u32;
    let mut v3420: u32 = v3403 as u32;
    let mut v3421: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3420 as u64
    } else {
        (v3420 as u64)
            << (16 as u64 & 31 as u64)
            | v3420 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3422: u32 = (v3371 as u64 >> 8 as u64)
        as u32;
    let mut v3423: u32 = v3422 & 255u32;
    let mut v3424: u32 = v3423 ^ 214u32;
    let mut v3425: u32 = v3424 << 1 as u64;
    let mut v3426: u32 = v3425 & 292u32;
    let mut v3427: u32 = v3424.wrapping_add(20865682u32);
    let mut v3428: u32 = v3427.wrapping_sub(v3426);
    let mut v3429: u32 = v3428 ^ 573563793u32;
    let mut v3430: u32 = v3429 << 1 as u64;
    let mut v3431: u32 = v3430 & 102957824u32;
    let mut v3432: u32 = v3429.wrapping_add(1463412096u32);
    let mut v3433: u32 = v3432.wrapping_sub(v3431);
    let mut v3434: u32 = v3433 ^ 1948804224u32;
    let mut v3435: u64 = v3434 as u64;
    let mut v3436: u64 = v3435
        ^ (1157425655101670547 as u64);
    let mut v3437: u64 = v3435 << 1 as u64;
    let mut v3438: u64 = v3437 & (2071688920 as u64);
    let mut v3439: u64 = v3436.wrapping_sub(v3438);
    let mut v3440: u64 = v3392
        ^ (2305852363669504129 as u64);
    let mut v3441: u64 = v3392 << 1 as u64;
    let mut v3442: u64 = v3441 & (4260888316 as u64);
    let mut v3443: u64 = v3440.wrapping_sub(v3442);
    let mut v3444: u64 = v3443.wrapping_add(v3435);
    let mut v3445: u64 = v3444 << 2 as u64;
    let mut v3446: u32 = v3398 as u32;
    let mut v3447: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3446 as u64
    } else {
        (v3446 as u64)
            << (8 as u64 & 31 as u64)
            | v3446 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3448: u32 = v3401 as u32;
    let mut v3449: u32 = v3399 as u32;
    let mut v3450: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3449 as u64
    } else {
        (v3449 as u64)
            << (24 as u64 & 31 as u64)
            | v3449 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3451: u32 = v3324 as u32;
    let mut v3452: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3451 as u64
    } else {
        (v3451 as u64)
            << (16 as u64 & 31 as u64)
            | v3451 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3453: u32 = v3402 as u32;
    let mut v3454: u32 = v3338 as u32;
    let mut v3455: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3454 as u64
    } else {
        (v3454 as u64)
            << (8 as u64 & 31 as u64)
            | v3454 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3456: u32 = v3315 as u32;
    let mut v3457: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3456 as u64
    } else {
        (v3456 as u64)
            << (24 as u64 & 31 as u64)
            | v3456 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3458: u32 = v3099 as u32;
    let mut v3459: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3458 as u64
    } else {
        (v3458 as u64)
            << (16 as u64 & 31 as u64)
            | v3458 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3460: u32 = v3314 as u32;
    let mut v3461: u32 = v3459 ^ v3460;
    let mut v3462: u32 = v3461 ^ v3457;
    let mut v3463: u32 = v3462 ^ v3455;
    let mut v3464: u32 = v3342 as u32;
    let mut v3465: u32 = v3463 ^ v3464;
    let mut v3466: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549448 as u64);
    let mut v3467: u64 = temari_payload_read_sized::<4>(ctx, v3466);
    let mut v3468: u64 = if v3415 as i32 != 0 {
        v3467
    } else {
        v3414
    };
    let mut v3469: u64 = v3468 ^ (679555218 as u64);
    let mut v3470: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549408 as u64);
    let mut v3471: u64 = temari_payload_read_sized::<4>(ctx, v3470);
    let mut v3472: u64 = v3469 & v3471;
    let mut v3473: u64 = v3472 << 1 as u64;
    let mut v3474: u64 = v3473 & (2520092372 as u64);
    let mut v3475: u64 = v3472
        .wrapping_add(1260046186 as u64);
    let mut v3476: u64 = v3475.wrapping_sub(v3474);
    let mut v3477: u64 = v3476 & (4294967295 as u64);
    let mut v3478: u64 = v3477 ^ (1260046186 as u64);
    let mut v3479: u64 = temari_payload_read_sized::<4>(ctx, (*s).v680);
    let mut v3480: u64 = v3479 & (31 as u64);
    let mut v3481: u64 = v3478 >> v3480;
    let mut v3482: u32 = v3481 as u32;
    let mut v3483: u64 = v3396
        .wrapping_add(9223334619031535100 as u64);
    let mut v3484: u64 = v3483.wrapping_add(v3445);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3484);
    let mut v3486: u32 = v3482 << 1 as u64;
    let mut v3487: u32 = v3486 & 3091074486u32;
    let mut v3488: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1157);
    let mut v3489: u32 = v3488 as u32;
    let mut v3490: u32 = v3465 ^ v3489;
    let mut v3491: u32 = v3490 & 255u32;
    let mut v3492: u32 = (v3490 as u64 >> 8 as u64)
        as u32;
    let mut v3493: u32 = v3492 & 255u32;
    let mut v3494: u64 = v3493 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1807, v3494);
    let mut v3496: u32 = v3482.wrapping_add(1545537243u32);
    let mut v3497: u32 = v3496.wrapping_sub(v3487);
    let mut v3498: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1427);
    let mut v3499: u32 = v3498 as u32;
    let mut v3500: u32 = v3447 ^ v3452;
    let mut v3501: u32 = v3500 ^ v3448;
    let mut v3502: u32 = v3501 ^ v3450;
    let mut v3503: u32 = v3502 ^ v3453;
    let mut v3504: u32 = v3503 ^ v3499;
    let mut v3505: u32 = v3504 ^ v3497;
    let mut v3506: u64 = v3505 as u64;
    let mut v3507: u32 = (v3505 as u64 >> 8 as u64)
        as u32;
    let mut v3508: u32 = v3507 & 255u32;
    let mut v3509: u32 = v3508 ^ 91u32;
    let mut v3510: u32 = v3509 << 1 as u64;
    let mut v3511: u32 = v3510 & 484u32;
    let mut v3512: u32 = v3509.wrapping_add(381316850u32);
    let mut v3513: u32 = v3512.wrapping_sub(v3511);
    let mut v3514: u32 = v3513 ^ 127872746u32;
    let mut v3515: u32 = v3514 << 1 as u64;
    let mut v3516: u32 = v3515 & 4753324u32;
    let mut v3517: u32 = v3514.wrapping_add(1277477846u32);
    let mut v3518: u32 = v3517.wrapping_sub(v3516);
    let mut v3519: u64 = temari_payload_read_sized::<4>(ctx, (*s).v710);
    let mut v3520: u32 = v3519 as u32;
    let mut v3521: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2106);
    let mut v3522: u32 = v3521 as u32;
    let mut v3523: u32 = v3421 ^ v3417;
    let mut v3524: u32 = v3523 ^ v3419;
    let mut v3525: u32 = v3524 ^ v3520;
    let mut v3526: u32 = v3525 ^ v3522;
    let mut v3527: u64 = v3526 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1010, v3527);
    let mut v3529: u64 = temari_payload_read_sized::<4>(ctx, v3484);
    let mut v3530: u32 = v3529 as u32;
    let mut v3531: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3530 as u64
    } else {
        (v3530 as u64)
            << (24 as u64 & 31 as u64)
            | v3530 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3532: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v3533: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2108);
    let mut v3534: u64 = v3533 ^ v3532;
    let mut v3535: u32 = v3534 as u32;
    let mut v3536: u32 = v3531 ^ v3535;
    let mut v3537: u64 = v3536 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v920, v3537);
    let mut v3539: u32 = v3518 ^ 1560380374u32;
    let mut v3540: u64 = v3539 as u64;
    let mut v3541: u64 = v3439.wrapping_add(v3540);
    let mut v3542: u64 = v3541 << 2 as u64;
    let mut v3543: u64 = v3540 << 1 as u64;
    let mut v3544: u64 = v3543 & (2091900382 as u64);
    let mut v3545: u64 = v3540
        ^ (303585496142096 as u64);
    let mut v3546: u64 = v3484
        .wrapping_add(13817041453302869428 as u64);
    let mut v3547: u64 = v3546.wrapping_add(v3542);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3547);
    let mut v3549: u32 = (v3536 as u64 >> 24 as u64)
        as u32;
    let mut v3550: u32 = v3549 ^ 106u32;
    let mut v3551: u64 = v3550 as u64;
    let mut v3552: u64 = v3545.wrapping_add(v3551);
    let mut v3553: u64 = v3552.wrapping_sub(v3544);
    let mut v3554: u64 = v3553 << 2 as u64;
    let mut v3555: u64 = v3551
        ^ (9077879392445785 as u64);
    let mut v3556: u32 = v3550 << 1 as u64;
    let mut v3557: u32 = v3556 & 332u32;
    let mut v3558: u64 = v3557 as u64;
    let mut v3559: u64 = temari_payload_read_sized::<4>(ctx, v3547);
    let mut v3560: u32 = v3559 as u32;
    let mut v3561: u64 = v3547
        .wrapping_add(18445529731724983232 as u64);
    let mut v3562: u64 = v3561.wrapping_add(v3554);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3562);
    let mut v3564: u32 = v3491 ^ 113u32;
    let mut v3565: u32 = v3564 << 1 as u64;
    let mut v3566: u32 = v3565 & 430u32;
    let mut v3567: u32 = v3564.wrapping_add(318823639u32);
    let mut v3568: u32 = v3567.wrapping_sub(v3566);
    let mut v3569: u32 = v3568 ^ 16946391u32;
    let mut v3570: u32 = v3569 << 1 as u64;
    let mut v3571: u32 = v3570 & 604019512u32;
    let mut v3572: u32 = v3569.wrapping_add(436301212u32);
    let mut v3573: u32 = v3572.wrapping_sub(v3571);
    let mut v3574: u32 = v3505 & 255u32;
    temari_payload_write_sized::<4>(ctx, (*s).v1411, v3506);
    let mut v3576: u32 = v3574 ^ 62u32;
    let mut v3577: u32 = v3576 << 1 as u64;
    let mut v3578: u32 = v3577 & 490u32;
    let mut v3579: u32 = v3576.wrapping_add(250943477u32);
    let mut v3580: u32 = v3579.wrapping_sub(v3578);
    let mut v3581: u32 = v3580 ^ 7739311u32;
    let mut v3582: u32 = v3581 << 1 as u64;
    let mut v3583: u32 = v3582 & 84156736u32;
    let mut v3584: u32 = v3581.wrapping_add(1402122400u32);
    let mut v3585: u32 = v3584.wrapping_sub(v3583);
    let mut v3586: u32 = v3573 ^ 134424043u32;
    let mut v3587: u64 = v3586 as u64;
    let mut v3588: u64 = v3555.wrapping_add(v3587);
    let mut v3589: u64 = v3588.wrapping_sub(v3558);
    let mut v3590: u64 = v3589 << 2 as u64;
    let mut v3591: u64 = v3587
        ^ (146444514197078296 as u64);
    let mut v3592: u32 = v3586 << 1 as u64;
    let mut v3593: u32 = v3592 & 2146762190u32;
    let mut v3594: u64 = v3593 as u64;
    let mut v3595: u64 = v3591.wrapping_sub(v3594);
    let mut v3596: u64 = temari_payload_read_sized::<4>(ctx, v3562);
    let mut v3597: u32 = v3596 as u32;
    let mut v3598: u64 = v3590
        .wrapping_add(18410432556139768476 as u64);
    let mut v3599: u64 = v3598.wrapping_add(v3562);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3599);
    let mut v3601: u32 = v3585 ^ 1561440420u32;
    let mut v3602: u64 = v3601 as u64;
    let mut v3603: u64 = v3595.wrapping_add(v3602);
    let mut v3604: u64 = v3603 << 2 as u64;
    let mut v3605: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v3606: u32 = v3605 as u32;
    let mut v3607: u32 = (v3606 as u64 >> 8 as u64)
        as u32;
    let mut v3608: u32 = v3607 & 255u32;
    let mut v3609: u32 = v3608 ^ 234u32;
    let mut v3610: u32 = v3609 << 1 as u64;
    let mut v3611: u32 = v3610 & 312u32;
    let mut v3612: u32 = v3609.wrapping_add(459932u32);
    let mut v3613: u32 = v3612.wrapping_sub(v3611);
    let mut v3614: u32 = v3613 ^ 240702u32;
    let mut v3615: u32 = v3614 << 1 as u64;
    let mut v3616: u32 = v3615 & 548234u32;
    let mut v3617: u32 = v3614.wrapping_add(683032261u32);
    let mut v3618: u32 = v3617.wrapping_sub(v3616);
    let mut v3619: u64 = temari_payload_read_sized::<4>(ctx, v3599);
    let mut v3620: u32 = v3619 as u32;
    let mut v3621: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3560 as u64
    } else {
        (v3560 as u64)
            << (24 as u64 & 31 as u64)
            | v3560 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3622: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549976 as u64);
    let mut v3623: u64 = temari_payload_read_sized::<4>(ctx, v3622);
    let mut v3624: u32 = v3623 as u32;
    let mut v3625: u32 = v3621 ^ v3624;
    let mut v3626: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3620 as u64
    } else {
        (v3620 as u64)
            << (16 as u64 & 31 as u64)
            | v3620 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3627: u32 = v3625 ^ v3626;
    let mut v3628: u64 = v3602 << 1 as u64;
    let mut v3629: u64 = v3628 & (1336744388 as u64);
    let mut v3630: u64 = v3602
        ^ (4576717555987229 as u64);
    let mut v3631: u64 = v3630.wrapping_sub(v3629);
    let mut v3632: u64 = v3604
        .wrapping_add(17860966016921238432 as u64);
    let mut v3633: u64 = v3632.wrapping_add(v3599);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3633);
    let mut v3635: u32 = v3618 ^ 682792644u32;
    let mut v3636: u64 = v3635 as u64;
    let mut v3637: u64 = v3631.wrapping_add(v3636);
    let mut v3638: u64 = v3637 << 2 as u64;
    let mut v3639: u64 = v3636 << 1 as u64;
    let mut v3640: u64 = v3639 & (880771046 as u64);
    let mut v3641: u64 = v3636
        ^ (144291249082351628 as u64);
    let mut v3642: u64 = temari_payload_read_sized::<4>(ctx, v3633);
    let mut v3643: u32 = v3642 as u32;
    let mut v3644: u64 = v3633
        .wrapping_add(18428437203485602700 as u64);
    let mut v3645: u64 = v3644.wrapping_add(v3638);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3645);
    let mut v3647: u32 = (v3505 as u64 >> 16 as u64)
        as u32;
    let mut v3648: u32 = v3647 & 255u32;
    let mut v3649: u32 = v3648 ^ 56u32;
    let mut v3650: u32 = v3649 << 1 as u64;
    let mut v3651: u32 = v3650 & 376u32;
    let mut v3652: u32 = v3649.wrapping_add(19900u32);
    let mut v3653: u32 = v3652.wrapping_sub(v3651);
    let mut v3654: u32 = v3653 ^ 14486u32;
    let mut v3655: u32 = v3654 << 1 as u64;
    let mut v3656: u32 = v3655 & 19576u32;
    let mut v3657: u32 = v3654.wrapping_add(319106620u32);
    let mut v3658: u32 = v3657.wrapping_sub(v3656);
    let mut v3659: u32 = v3658 ^ 319118188u32;
    let mut v3660: u64 = v3659 as u64;
    let mut v3661: u64 = v3641.wrapping_add(v3660);
    let mut v3662: u64 = v3661.wrapping_sub(v3640);
    let mut v3663: u64 = v3662 << 2 as u64;
    let mut v3664: u64 = v3660 << 1 as u64;
    let mut v3665: u64 = v3664 & (1974401500 as u64);
    let mut v3666: u64 = v3660
        ^ (9034791284933393 as u64);
    let mut v3667: u64 = temari_payload_read_sized::<4>(ctx, v3645);
    let mut v3668: u32 = v3667 as u32;
    let mut v3669: u64 = v3645
        .wrapping_add(17869579077380145104 as u64);
    let mut v3670: u64 = v3669.wrapping_add(v3663);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3670);
    let mut v3672: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3597 as u64
    } else {
        (v3597 as u64)
            << (8 as u64 & 31 as u64)
            | v3597 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3673: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549984 as u64);
    let mut v3674: u64 = temari_payload_read_sized::<4>(ctx, v3673);
    let mut v3675: u32 = v3674 as u32;
    let mut v3676: u64 = temari_payload_read_sized::<4>(ctx, v3670);
    let mut v3677: u32 = v3676 as u32;
    let mut v3678: u64 = temari_payload_read_sized::<1>(ctx, (*s).v1010);
    let mut v3679: u32 = v3678 as u32;
    let mut v3680: u32 = v3679 & 255u32;
    let mut v3681: u32 = v3680 ^ 184u32;
    let mut v3682: u32 = v3681 << 1 as u64;
    let mut v3683: u32 = v3682 & 366u32;
    let mut v3684: u32 = v3681.wrapping_add(2146063799u32);
    let mut v3685: u32 = v3684.wrapping_sub(v3683);
    let mut v3686: u32 = v3685 ^ 988923047u32;
    let mut v3687: u32 = v3686 << 1 as u64;
    let mut v3688: u32 = v3687 & 2316435844u32;
    let mut v3689: u32 = v3686.wrapping_add(2106147010u32);
    let mut v3690: u32 = v3689.wrapping_sub(v3688);
    let mut v3691: u32 = (v3490 as u64 >> 24 as u64)
        as u32;
    let mut v3692: u32 = v3691 ^ 25u32;
    let mut v3693: u64 = v3692 as u64;
    let mut v3694: u64 = v3666.wrapping_add(v3693);
    let mut v3695: u64 = v3694.wrapping_sub(v3665);
    let mut v3696: u64 = v3695 << 2 as u64;
    let mut v3697: u64 = v3693
        ^ (201817704616706308 as u64);
    let mut v3698: u32 = v3692 << 1 as u64;
    let mut v3699: u32 = v3698 & 502u32;
    let mut v3700: u64 = v3699 as u64;
    let mut v3701: u64 = v3697.wrapping_sub(v3700);
    let mut v3702: u64 = v3696
        .wrapping_add(18410604908569818044 as u64);
    let mut v3703: u64 = v3702.wrapping_add(v3670);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3703);
    let mut v3705: u32 = v3690 ^ 949146058u32;
    let mut v3706: u64 = v3705 as u64;
    let mut v3707: u64 = v3701.wrapping_add(v3706);
    let mut v3708: u64 = v3707 << 2 as u64;
    let mut v3709: u64 = v3706 << 1 as u64;
    let mut v3710: u64 = v3709 & (3545132858 as u64);
    let mut v3711: u64 = v3706
        ^ (1586430489950472290 as u64);
    let mut v3712: u64 = temari_payload_read_sized::<4>(ctx, v3703);
    let mut v3713: u32 = v3712 as u32;
    let mut v3714: u64 = v3703
        .wrapping_add(17639473255242726384 as u64);
    let mut v3715: u64 = v3714.wrapping_add(v3708);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3715);
    let mut v3717: u32 = (v3490 as u64 >> 16 as u64)
        as u32;
    let mut v3718: u32 = v3643 ^ 1763734666u32;
    let mut v3719: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v3718 as u64
    } else {
        (v3718 as u64)
            << (18 as u64 & 31 as u64)
            | v3718 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3720: u32 = v3717 & 255u32;
    let mut v3721: u32 = v3720 ^ 186u32;
    let mut v3722: u32 = v3721 << 1 as u64;
    let mut v3723: u32 = v3722 & 250u32;
    let mut v3724: u32 = v3721.wrapping_add(2679138173u32);
    let mut v3725: u32 = v3724.wrapping_sub(v3723);
    let mut v3726: u32 = v3719 ^ 3525944449u32;
    let mut v3727: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v3726 as u64
    } else {
        (v3726 as u64)
            << (30 as u64 & 31 as u64)
            | v3726 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3728: u32 = v3725 ^ 397976552u32;
    let mut v3729: u32 = v3728 << 1 as u64;
    let mut v3730: u32 = v3729 & 269529206u32;
    let mut v3731: u32 = v3728.wrapping_add(2284410939u32);
    let mut v3732: u32 = v3731.wrapping_sub(v3730);
    let mut v3733: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550024 as u64);
    let mut v3734: u64 = temari_payload_read_sized::<4>(ctx, v3733);
    let mut v3735: u32 = v3734 as u32;
    let mut v3736: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3713 as u64
    } else {
        (v3713 as u64)
            << (8 as u64 & 31 as u64)
            | v3713 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3737: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1807);
    let mut v3738: u32 = v3737 as u32;
    let mut v3739: u32 = v3738 ^ 50u32;
    let mut v3740: u32 = v3739 << 1 as u64;
    let mut v3741: u32 = v3740 & 142u32;
    let mut v3742: u32 = v3739.wrapping_add(1962251335u32);
    let mut v3743: u32 = v3742.wrapping_sub(v3741);
    let mut v3744: u32 = v3743 ^ 880120711u32;
    let mut v3745: u32 = v3744 << 1 as u64;
    let mut v3746: u32 = v3745 & 2147486844u32;
    let mut v3747: u32 = v3744.wrapping_add(1232873022u32);
    let mut v3748: u32 = v3747.wrapping_sub(v3746);
    let mut v3749: u32 = v3732 ^ 2202643u32;
    let mut v3750: u64 = v3749 as u64;
    let mut v3751: u64 = v3711.wrapping_add(v3750);
    let mut v3752: u64 = v3751.wrapping_sub(v3710);
    let mut v3753: u64 = v3752 << 2 as u64;
    let mut v3754: u64 = v3750 << 1 as u64;
    let mut v3755: u64 = v3754 & (515897078 as u64);
    let mut v3756: u64 = v3750
        ^ (145855927325557892 as u64);
    let mut v3757: u64 = v3756.wrapping_sub(v3755);
    let mut v3758: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3668 as u64
    } else {
        (v3668 as u64)
            << (24 as u64 & 31 as u64)
            | v3668 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3759: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549912 as u64);
    let mut v3760: u64 = temari_payload_read_sized::<4>(ctx, v3759);
    let mut v3761: u32 = v3760 as u32;
    let mut v3762: u32 = v3758 ^ v3761;
    let mut v3763: u64 = temari_payload_read_sized::<4>(ctx, v3715);
    let mut v3764: u32 = v3763 as u32;
    let mut v3765: u64 = v3715
        .wrapping_add(12101022113907662456 as u64);
    let mut v3766: u64 = v3765.wrapping_add(v3753);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3766);
    let mut v3768: u64 = temari_payload_read_sized::<4>(ctx, v3766);
    let mut v3769: u32 = v3768 as u32;
    let mut v3770: u32 = v3762 ^ v3769;
    let mut v3771: u32 = v3748 ^ 167518490u32;
    let mut v3772: u64 = v3771 as u64;
    let mut v3773: u64 = v3757.wrapping_add(v3772);
    let mut v3774: u64 = v3773 << 2 as u64;
    let mut v3775: u64 = v3766
        .wrapping_add(17863320364407320048 as u64);
    let mut v3776: u64 = v3775.wrapping_add(v3774);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3776);
    let mut v3778: u64 = temari_payload_read_sized::<4>(ctx, v3776);
    let mut v3779: u32 = v3778 as u32;
    let mut v3780: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3764 as u64
    } else {
        (v3764 as u64)
            << (16 as u64 & 31 as u64)
            | v3764 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3781: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3779 as u64
    } else {
        (v3779 as u64)
            << (24 as u64 & 31 as u64)
            | v3779 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3782: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v3783: u32 = v3782 as u32;
    let mut v3784: u32 = (v3783 as u64 >> 16 as u64)
        as u32;
    let mut v3785: u32 = v3784 & 255u32;
    let mut v3786: u32 = v3785 ^ 123u32;
    let mut v3787: u32 = v3786 << 1 as u64;
    let mut v3788: u32 = v3787 & 332u32;
    let mut v3789: u32 = v3786.wrapping_add(4246326694u32);
    let mut v3790: u32 = v3789.wrapping_sub(v3788);
    let mut v3791: u32 = v3790 ^ 2094654914u32;
    let mut v3792: u32 = v3791 << 1 as u64;
    let mut v3793: u32 = v3792 & 16799590u32;
    let mut v3794: u32 = v3791.wrapping_add(917076915u32);
    let mut v3795: u32 = v3794.wrapping_sub(v3793);
    let mut v3796: u64 = v3772 << 1 as u64;
    let mut v3797: u64 = v3796 & (6172901150 as u64);
    let mut v3798: u64 = v3772
        ^ (171136787048595568 as u64);
    let mut v3799: u64 = v3798.wrapping_sub(v3797);
    let mut v3800: u32 = v3795 ^ 3077133115u32;
    let mut v3801: u64 = v3800 as u64;
    let mut v3802: u64 = v3799.wrapping_add(v3801);
    let mut v3803: u64 = v3802 << 2 as u64;
    let mut v3804: u64 = v3801
        ^ (4109116882074416176 as u64);
    let mut v3805: u32 = v3800 << 1 as u64;
    let mut v3806: u32 = v3805 & 2127140766u32;
    let mut v3807: u64 = v3806 as u64;
    let mut v3808: u64 = v3776
        .wrapping_add(17762196925515169344 as u64);
    let mut v3809: u64 = v3808.wrapping_add(v3803);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3809);
    let mut v3811: u64 = temari_payload_read_sized::<4>(ctx, v3809);
    let mut v3812: u32 = v3811 as u32;
    let mut v3813: u32 = v3627 ^ v3812;
    let mut v3814: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v3815: u32 = v3814 as u32;
    let mut v3816: u32 = (v3815 as u64 >> 24 as u64)
        as u32;
    let mut v3817: u32 = v3816 ^ 68u32;
    let mut v3818: u64 = v3817 as u64;
    let mut v3819: u64 = v3804.wrapping_add(v3818);
    let mut v3820: u64 = v3819.wrapping_sub(v3807);
    let mut v3821: u64 = v3820 << 2 as u64;
    let mut v3822: u64 = v3818
        ^ (288446705475667121 as u64);
    let mut v3823: u32 = v3817 << 1 as u64;
    let mut v3824: u32 = v3823 & 156u32;
    let mut v3825: u64 = v3824 as u64;
    let mut v3826: u64 = v3822.wrapping_sub(v3825);
    let mut v3827: u64 = v3809
        .wrapping_add(2010276545411886912 as u64);
    let mut v3828: u64 = v3827.wrapping_add(v3821);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3828);
    let mut v3830: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1411);
    let mut v3831: u64 = temari_payload_read_sized::<4>(ctx, v3828);
    let mut v3832: u32 = v3831 as u32;
    let mut v3833: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3832 as u64
    } else {
        (v3832 as u64)
            << (8 as u64 & 31 as u64)
            | v3832 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3834: u32 = v3813 ^ v3833;
    let mut v3835: u32 = v3830 as u32;
    let mut v3836: u32 = (v3835 as u64 >> 24 as u64)
        as u32;
    let mut v3837: u32 = v3836 ^ 66u32;
    let mut v3838: u64 = v3837 as u64;
    let mut v3839: u64 = v3826.wrapping_add(v3838);
    let mut v3840: u64 = v3839 << 2 as u64;
    let mut v3841: u64 = v3838
        ^ (39708965617141256 as u64);
    let mut v3842: u32 = v3837 << 1 as u64;
    let mut v3843: u32 = v3842 & 494u32;
    let mut v3844: u64 = v3843 as u64;
    let mut v3845: u64 = v3841.wrapping_sub(v3844);
    let mut v3846: u64 = v3840
        .wrapping_add(17292957251806883132 as u64);
    let mut v3847: u64 = v3846.wrapping_add(v3828);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3847);
    let mut v3849: u32 = (v3783 as u64 >> 8 as u64)
        as u32;
    let mut v3850: u32 = v3849 & 255u32;
    let mut v3851: u32 = v3850 ^ 175u32;
    let mut v3852: u32 = v3851 << 1 as u64;
    let mut v3853: u32 = v3852 & 340u32;
    let mut v3854: u32 = v3851.wrapping_add(3711195050u32);
    let mut v3855: u32 = v3854.wrapping_sub(v3853);
    let mut v3856: u64 = temari_payload_read_sized::<4>(ctx, v3847);
    let mut v3857: u32 = v3856 as u32;
    let mut v3858: u32 = v3855 ^ 1974492610u32;
    let mut v3859: u32 = v3858 << 1 as u64;
    let mut v3860: u32 = v3859 & 314u32;
    let mut v3861: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3857 as u64
    } else {
        (v3857 as u64)
            << (8 as u64 & 31 as u64)
            | v3857 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3862: u32 = v3858.wrapping_add(3596779677u32);
    let mut v3863: u32 = v3862.wrapping_sub(v3860);
    let mut v3864: u32 = v3770 ^ v3861;
    let mut v3865: u32 = (v3815 as u64 >> 16 as u64)
        as u32;
    let mut v3866: u32 = v3865 & 255u32;
    let mut v3867: u32 = v3866 ^ 63u32;
    let mut v3868: u32 = v3867 << 1 as u64;
    let mut v3869: u32 = v3868 & 314u32;
    let mut v3870: u32 = v3867.wrapping_add(948330397u32);
    let mut v3871: u32 = v3870.wrapping_sub(v3869);
    let mut v3872: u32 = v3871 ^ 147210143u32;
    let mut v3873: u32 = v3872 << 1 as u64;
    let mut v3874: u32 = v3873 & 8422782u32;
    let mut v3875: u32 = v3872.wrapping_add(22594239u32);
    let mut v3876: u32 = v3875.wrapping_sub(v3874);
    let mut v3877: u32 = v3863 ^ 2129037980u32;
    let mut v3878: u64 = v3877 as u64;
    let mut v3879: u64 = v3845.wrapping_add(v3878);
    let mut v3880: u64 = v3879 << 2 as u64;
    let mut v3881: u64 = v3878 << 1 as u64;
    let mut v3882: u64 = v3881 & (2885609342 as u64);
    let mut v3883: u64 = v3878
        ^ (576821676289854528 as u64);
    let mut v3884: u64 = v3883.wrapping_sub(v3882);
    let mut v3885: u64 = v3880
        .wrapping_add(18287908211240986592 as u64);
    let mut v3886: u64 = v3885.wrapping_add(v3847);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3886);
    let mut v3888: u64 = temari_payload_read_sized::<4>(ctx, v3886);
    let mut v3889: u32 = v3888 as u32;
    let mut v3890: u32 = v3876 ^ 823697982u32;
    let mut v3891: u64 = v3890 as u64;
    let mut v3892: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3889 as u64
    } else {
        (v3889 as u64)
            << (24 as u64 & 31 as u64)
            | v3889 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3893: u64 = v3884.wrapping_add(v3891);
    let mut v3894: u64 = v3893 << 2 as u64;
    let mut v3895: u32 = v3783 & 255u32;
    let mut v3896: u32 = v3895 ^ 62u32;
    let mut v3897: u32 = v3896 << 1 as u64;
    let mut v3898: u32 = v3897 & 508u32;
    let mut v3899: u32 = v3896.wrapping_add(107745278u32);
    let mut v3900: u32 = v3899.wrapping_sub(v3898);
    let mut v3901: u32 = v3900 ^ 38477806u32;
    let mut v3902: u32 = v3901 << 1 as u64;
    let mut v3903: u32 = v3902 & 5041558u32;
    let mut v3904: u32 = v3901.wrapping_add(272529099u32);
    let mut v3905: u32 = v3904.wrapping_sub(v3903);
    let mut v3906: u64 = v3891
        ^ (72929320881045600 as u64);
    let mut v3907: u32 = v3890 << 1 as u64;
    let mut v3908: u32 = v3907 & 240746302u32;
    let mut v3909: u64 = v3908 as u64;
    let mut v3910: u64 = v3894
        .wrapping_add(16139457368550133504 as u64);
    let mut v3911: u64 = v3910.wrapping_add(v3886);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3911);
    let mut v3913: u32 = v3905 ^ 337209063u32;
    let mut v3914: u64 = v3913 as u64;
    let mut v3915: u64 = v3906.wrapping_add(v3914);
    let mut v3916: u64 = v3915.wrapping_sub(v3909);
    let mut v3917: u64 = v3916 << 2 as u64;
    let mut v3918: u64 = temari_payload_read_sized::<4>(ctx, v3911);
    let mut v3919: u32 = v3918 as u32;
    let mut v3920: u64 = v3914 << 1 as u64;
    let mut v3921: u64 = v3920 & (3206469598 as u64);
    let mut v3922: u64 = v3914
        ^ (1307311388870349840 as u64);
    let mut v3923: u64 = v3922.wrapping_sub(v3921);
    let mut v3924: u64 = v3917
        .wrapping_add(18155026790185369216 as u64);
    let mut v3925: u64 = v3924.wrapping_add(v3911);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v3925);
    let mut v3927: u64 = temari_payload_read_sized::<4>(ctx, v3925);
    let mut v3928: u32 = v3927 as u32;
    let mut v3929: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3928 as u64
    } else {
        (v3928 as u64)
            << (16 as u64 & 31 as u64)
            | v3928 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3930: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2084);
    let mut v3931: u32 = v3930 as u32;
    let mut v3932: u32 = v3864 ^ v3931;
    let mut v3933: u32 = v3932 ^ v3929;
    let mut v3934: u64 = v3933 as u64;
    let mut v3935: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550056 as u64);
    let mut v3936: u64 = temari_payload_read_sized::<8>(ctx, v3935);
    let mut v3937: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549352 as u64);
    let mut v3938: u64 = temari_payload_read_sized::<8>(ctx, v3937);
    let mut v3939: u64 = v3936 << 2 as u64;
    let mut v3940: u64 = v3938.wrapping_add(v3939);
    let mut v3941: u64 = temari_payload_read_sized::<4>(ctx, v3940);
    let mut v3942: u32 = v3941 as u32;
    let mut v3943: u32 = v3942.wrapping_mul(73334310u32);
    let mut v3944: u32 = v3943.wrapping_add(256218854u32);
    let mut v3945: u32 = v3944 & 231890880u32;
    let mut v3946: u32 = v3942.wrapping_mul(2855239443u32);
    let mut v3947: u32 = v3946.wrapping_sub(v3945);
    let mut v3948: u32 = v3942.wrapping_mul(146668620u32);
    let mut v3949: u32 = v3942.wrapping_mul(293337240u32);
    let mut v3950: u32 = v3949.wrapping_add(488004504u32);
    let mut v3951: u32 = v3950 & 535167000u32;
    let mut v3952: u32 = v3947.wrapping_add(3733715795u32);
    let mut v3953: u32 = v3948.wrapping_add(243150298u32);
    let mut v3954: u32 = v3953.wrapping_sub(v3951);
    let mut v3955: u32 = v3952 ^ v3954;
    let mut v3956: u32 = v3955 << 3 as u64;
    let mut v3957: u32 = v3956 ^ 1221689200u32;
    let mut v3958: u32 = v3957 << 1 as u64;
    let mut v3959: u32 = v3958 & 3620613264u32;
    let mut v3960: u32 = v3957.wrapping_add(1810306632u32);
    let mut v3961: u32 = v3960.wrapping_sub(v3959);
    let mut v3962: u32 = v3952 ^ v3961;
    let mut v3963: u32 = v3962 ^ 3743309415u32;
    let mut v3964: u32 = v3672 ^ v3675;
    let mut v3965: u32 = v3964 ^ v3677;
    let mut v3966: u32 = v3965 ^ v3780;
    let mut v3967: u32 = v3966 ^ v3781;
    let mut v3968: u32 = v3967 ^ 766492999u32;
    let mut v3969: u32 = v3963.wrapping_add(v3968);
    let mut v3970: u32 = v3969 ^ 2577821302u32;
    let mut v3971: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549520 as u64);
    let mut v3972: u64 = temari_payload_read_sized::<4>(ctx, v3971);
    let mut v3973: u32 = v3972 as u32;
    let mut v3974: u32 = v3970.wrapping_add(v3973);
    let mut v3975: u32 = v3969 << 1 as u64;
    let mut v3976: u32 = v3975 & 860675308u32;
    let mut v3977: u32 = v3974.wrapping_add(v3976);
    let mut v3978: u32 = v3977 << 1 as u64;
    let mut v3979: u32 = v3978.wrapping_add(22275110u32);
    let mut v3980: u32 = v3979 & 186342604u32;
    let mut v3981: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2086);
    let mut v3982: u32 = v3981 as u32;
    let mut v3983: u32 = v3736 ^ v3727;
    let mut v3984: u32 = v3983 ^ v3735;
    let mut v3985: u32 = v3984 ^ v3892;
    let mut v3986: u32 = v3985 ^ v3919;
    let mut v3987: u32 = v3986 ^ v3982;
    let mut v3988: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549832 as u64);
    let mut v3989: u64 = temari_payload_read_sized::<4>(ctx, v3988);
    let mut v3990: u32 = v3989 as u32;
    let mut v3991: u32 = v3987 ^ v3990;
    let mut v3992: u32 = v3991 ^ 2277330625u32;
    let mut v3993: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549080 as u64);
    let mut v3994: u64 = temari_payload_read_sized::<4>(ctx, v3993);
    let mut v3995: u32 = v3994 as u32;
    let mut v3996: u32 = v3992.wrapping_add(v3995);
    let mut v3997: u32 = v3996 << 1 as u64;
    let mut v3998: u32 = v3997 & 1876438842u32;
    let mut v3999: u32 = v3987 ^ 3411095439u32;
    let mut v4000: u32 = v3999 << 1 as u64;
    let mut v4001: u32 = v4000.wrapping_add(2u32);
    let mut v4002: u32 = v4001 & 5678702u32;
    let mut v4003: u32 = v3999.wrapping_add(2839352u32);
    let mut v4004: u32 = v4003.wrapping_sub(v4002);
    let mut v4005: u32 = v3996.wrapping_add(938219421u32);
    let mut v4006: u32 = v4005.wrapping_sub(v3998);
    let mut v4007: u32 = v4004 ^ v4006;
    let mut v4008: u32 = v4007 ^ v3987;
    let mut v4009: u32 = v4008 ^ 57251034u32;
    let mut v4010: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549152 as u64);
    let mut v4011: u64 = temari_payload_read_sized::<4>(ctx, v4010);
    let mut v4012: u32 = v4011 as u32;
    let mut v4013: u32 = v4009.wrapping_add(v4012);
    let mut v4014: u32 = v4013 << 1 as u64;
    let mut v4015: u32 = v4014 & 3099053494u32;
    let mut v4016: u32 = v4013.wrapping_sub(v4015);
    let mut v4017: u32 = v3977.wrapping_add(775397497u32);
    let mut v4018: u32 = v4017.wrapping_sub(v3980);
    let mut v4019: u32 = v4016.wrapping_add(1549526747u32);
    let mut v4020: u64 = v4019 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v710, v4020);
    let mut v4022: u32 = v4019 & 255u32;
    let mut v4023: u32 = (v4019 as u64 >> 8 as u64)
        as u32;
    let mut v4024: u32 = v4023 & 255u32;
    let mut v4025: u64 = v4024 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v871, v4025);
    let mut v4027: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550016 as u64);
    let mut v4028: u64 = temari_payload_read_sized::<4>(ctx, v4027);
    let mut v4029: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2097);
    let mut v4030: u64 = v4029 ^ v4028;
    let mut v4031: u32 = v4030 as u32;
    let mut v4032: u32 = v4018 ^ v4031;
    let mut v4033: u64 = v4032 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1010, v4033);
    temari_payload_write_sized::<4>(ctx, (*s).v920, v3934);
    let mut v4036: u32 = (v3933 as u64 >> 16 as u64)
        as u32;
    let mut v4037: u32 = v4036 & 255u32;
    let mut v4038: u32 = v4037 ^ 254u32;
    let mut v4039: u32 = v4038 << 1 as u64;
    let mut v4040: u32 = v4039 & 112u32;
    let mut v4041: u32 = v4038.wrapping_add(5773368u32);
    let mut v4042: u32 = v4041.wrapping_sub(v4040);
    let mut v4043: u32 = v4042 ^ 19470720u32;
    let mut v4044: u32 = v4043 << 1 as u64;
    let mut v4045: u32 = v4044 & 8391650u32;
    let mut v4046: u32 = v4043.wrapping_add(709408241u32);
    let mut v4047: u32 = v4046.wrapping_sub(v4045);
    let mut v4048: u32 = (v3933 as u64 >> 24 as u64)
        as u32;
    let mut v4049: u32 = v4048 ^ 35u32;
    let mut v4050: u64 = v4049 as u64;
    let mut v4051: u64 = v3923.wrapping_add(v4050);
    let mut v4052: u64 = v4051 << 2 as u64;
    let mut v4053: u64 = v4050
        ^ (3473840280354 as u64);
    let mut v4054: u32 = v4049 << 1 as u64;
    let mut v4055: u32 = v4054 & 442u32;
    let mut v4056: u64 = v4055 as u64;
    let mut v4057: u64 = v4053.wrapping_sub(v4056);
    let mut v4058: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549392 as u64);
    let mut v4059: u64 = temari_payload_read_sized::<8>(ctx, v4058);
    let mut v4060: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549344 as u64);
    let mut v4061: u64 = temari_payload_read_sized::<8>(ctx, v4060);
    let mut v4062: u64 = v4061 << 2 as u64;
    let mut v4063: u64 = v4062.wrapping_add(v4059);
    let mut v4064: u64 = temari_payload_read_sized::<4>(ctx, v4063);
    let mut v4065: u32 = v4064 as u32;
    let mut v4066: u32 = v3834 ^ v4065;
    let mut v4067: u64 = v3925
        .wrapping_add(13217498518228152256 as u64);
    let mut v4068: u64 = v4067.wrapping_add(v4052);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4068);
    let mut v4070: u32 = v4047 ^ 725202161u32;
    let mut v4071: u64 = v4070 as u64;
    let mut v4072: u64 = v4057.wrapping_add(v4071);
    let mut v4073: u64 = v4072 << 2 as u64;
    let mut v4074: u64 = v4071 << 1 as u64;
    let mut v4075: u64 = v4074 & (4131387854 as u64);
    let mut v4076: u64 = v4071
        ^ (147812089847612184 as u64);
    let mut v4077: u64 = v4076.wrapping_sub(v4075);
    let mut v4078: u64 = temari_payload_read_sized::<4>(ctx, v4068);
    let mut v4079: u32 = v4078 as u32;
    let mut v4080: u64 = v4068
        .wrapping_add(18446730178348430200 as u64);
    let mut v4081: u64 = v4080.wrapping_add(v4073);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4081);
    let mut v4083: u64 = v4077 << 2 as u64;
    let mut v4084: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v4085: u32 = v4084 as u32;
    let mut v4086: u32 = (v4085 as u64 >> 8 as u64)
        as u32;
    let mut v4087: u32 = v4086 & 255u32;
    let mut v4088: u32 = v4087 ^ 28u32;
    let mut v4089: u32 = v4088 << 1 as u64;
    let mut v4090: u32 = v4089 & 336u32;
    let mut v4091: u32 = v4088.wrapping_add(179401640u32);
    let mut v4092: u32 = v4091.wrapping_sub(v4090);
    let mut v4093: u32 = v4092 ^ 43725192u32;
    let mut v4094: u32 = v4093 << 1 as u64;
    let mut v4095: u32 = v4094 & 5288332u32;
    let mut v4096: u32 = v4093.wrapping_add(812472518u32);
    let mut v4097: u32 = v4096.wrapping_sub(v4095);
    let mut v4098: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2092);
    let mut v4099: u32 = v4098 as u32;
    let mut v4100: u32 = v4066 ^ v4099;
    let mut v4101: u32 = (v4100 as u64 >> 16 as u64)
        as u32;
    let mut v4102: u32 = v4101 & 255u32;
    let mut v4103: u32 = v4102 ^ 227u32;
    let mut v4104: u32 = v4103 << 1 as u64;
    let mut v4105: u32 = v4104 & 302u32;
    let mut v4106: u32 = v4103.wrapping_add(2189333399u32);
    let mut v4107: u32 = v4106.wrapping_sub(v4105);
    let mut v4108: u32 = v4107 ^ 322863646u32;
    let mut v4109: u32 = v4108 << 1 as u64;
    let mut v4110: u32 = v4109 & 12662u32;
    let mut v4111: u32 = v4108.wrapping_add(2150799547u32);
    let mut v4112: u32 = v4111.wrapping_sub(v4110);
    let mut v4113: u64 = v4081
        .wrapping_add(17855495714319102880 as u64);
    let mut v4114: u64 = v4113.wrapping_add(v4083);
    let mut v4115: u64 = temari_payload_read_sized::<4>(ctx, v4081);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4114);
    let mut v4117: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v4118: u64 = v4117 >> 6 as u64;
    let mut v4119: u64 = v4118 & (1020 as u64);
    let mut v4120: u64 = v4119 ^ (816 as u64);
    let mut v4121: u64 = v4120.wrapping_add(v4114);
    let mut v4122: u64 = temari_payload_read_sized::<4>(ctx, v4121);
    let mut v4123: u32 = v4122 as u32;
    let mut v4124: u32 = v4097 ^ 944183889u32;
    let mut v4125: u64 = v4124 as u64;
    let mut v4126: u64 = v4077.wrapping_add(v4125);
    let mut v4127: u64 = v4126 << 2 as u64;
    let mut v4128: u64 = v4127.wrapping_add(v4113);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4128);
    let mut v4130: u64 = temari_payload_read_sized::<4>(ctx, v4128);
    let mut v4131: u32 = v4130 as u32;
    let mut v4132: u64 = v4125 << 1 as u64;
    let mut v4133: u64 = v4132 & (3462070270 as u64);
    let mut v4134: u64 = v4125
        ^ (1075735105273856 as u64);
    let mut v4135: u32 = v4112 ^ 292719101u32;
    let mut v4136: u64 = v4135 as u64;
    let mut v4137: u64 = v4134.wrapping_add(v4125);
    let mut v4138: u64 = v4137.wrapping_add(v4136);
    let mut v4139: u64 = v4138.wrapping_sub(v4133);
    let mut v4140: u64 = v4139 << 2 as u64;
    let mut v4141: u64 = v4136 << 1 as u64;
    let mut v4142: u64 = v4141 & (4294913950 as u64);
    let mut v4143: u64 = v4136
        ^ (72063091596093488 as u64);
    let mut v4144: u64 = v4114
        .wrapping_add(18442441133288456192 as u64);
    let mut v4145: u64 = v4144.wrapping_add(v4140);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4145);
    let mut v4147: u32 = (v4019 as u64 >> 16 as u64)
        as u32;
    let mut v4148: u32 = v4147 & 255u32;
    let mut v4149: u32 = v4148 ^ 30u32;
    let mut v4150: u32 = v4149 << 1 as u64;
    let mut v4151: u32 = v4150 & 366u32;
    let mut v4152: u32 = v4149.wrapping_add(3362048695u32);
    let mut v4153: u32 = v4152.wrapping_sub(v4151);
    let mut v4154: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4131 as u64
    } else {
        (v4131 as u64)
            << (24 as u64 & 31 as u64)
            | v4131 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4155: u64 = temari_payload_read_sized::<4>(ctx, v4145);
    let mut v4156: u32 = v4155 as u32;
    let mut v4157: u32 = v4154 ^ v4156;
    let mut v4158: u64 = v4157 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1807, v4158);
    let mut v4160: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4079 as u64
    } else {
        (v4079 as u64)
            << (8 as u64 & 31 as u64)
            | v4079 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4161: u32 = v4153 ^ 16112310u32;
    let mut v4162: u32 = v4161 << 1 as u64;
    let mut v4163: u32 = v4162 & 16916598u32;
    let mut v4164: u32 = v4161.wrapping_add(2747895867u32);
    let mut v4165: u32 = v4164.wrapping_sub(v4163);
    let mut v4166: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549880 as u64);
    let mut v4167: u64 = temari_payload_read_sized::<4>(ctx, v4166);
    let mut v4168: u32 = v4167 as u32;
    let mut v4169: u32 = v4160 ^ v4168;
    let mut v4170: u32 = v4165 ^ 1800962175u32;
    let mut v4171: u64 = v4170 as u64;
    let mut v4172: u64 = v4143.wrapping_add(v4171);
    let mut v4173: u64 = v4172.wrapping_sub(v4142);
    let mut v4174: u64 = v4173 << 2 as u64;
    let mut v4175: u64 = v4145
        .wrapping_add(18158491707325177664 as u64);
    let mut v4176: u64 = v4175.wrapping_add(v4174);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4176);
    let mut v4178: u64 = temari_payload_read_sized::<4>(ctx, v4176);
    let mut v4179: u32 = v4178 as u32;
    (*s).v4180 = v4169 ^ v4179;
    let mut v4181: u64 = temari_payload_read_sized::<8>(ctx, (*s).v973);
    let mut v4182: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1276);
    let mut v4183: u64 = v4182 << 1 as u64;
    let mut v4184: u64 = v4181
        .wrapping_add(2166358081 as u64);
    let mut v4185: u64 = v4184.wrapping_add(v4183);
    let mut v4186: u64 = v4185 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1411, v4186);
    let mut v4188: u64 = v4171
        ^ (58297872880792 as u64);
    let mut v4189: u32 = v4170 << 1 as u64;
    let mut v4190: u32 = v4189 & 1878906574u32;
    let mut v4191: u64 = v4190 as u64;
    let mut v4192: u64 = v4188.wrapping_sub(v4191);
    let mut v4193: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v4194: u32 = v4193 as u32;
    let mut v4195: u32 = (v4194 as u64 >> 24 as u64)
        as u32;
    let mut v4196: u32 = v4195 ^ 98u32;
    let mut v4197: u64 = v4196 as u64;
    let mut v4198: u64 = v4192.wrapping_add(v4197);
    let mut v4199: u64 = v4198 << 2 as u64;
    let mut v4200: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549840 as u64);
    let mut v4201: u64 = temari_payload_read_sized::<4>(ctx, v4200);
    let mut v4202: u64 = v4201 ^ v4115;
    let mut v4203: u32 = v4202 as u32;
    let mut v4204: u64 = v4176
        .wrapping_add(18446510882218028448 as u64);
    let mut v4205: u64 = v4204.wrapping_add(v4199);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4205);
    let mut v4207: u64 = temari_payload_read_sized::<4>(ctx, v4205);
    let mut v4208: u32 = v4207 as u32;
    let mut v4209: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4208 as u64
    } else {
        (v4208 as u64)
            << (8 as u64 & 31 as u64)
            | v4208 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v4210 = v4209 ^ v4203;
    let mut v4211: u64 = v4197
        ^ (3706603239681640672 as u64);
    let mut v4212: u32 = v4196 << 1 as u64;
    let mut v4213: u32 = v4212 & 62u32;
    let mut v4214: u64 = v4213 as u64;
    let mut v4215: u64 = v4211.wrapping_sub(v4214);
    let mut v4216: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v4217: u32 = v4216 as u32;
    let mut v4218: u32 = (v4217 as u64 >> 16 as u64)
        as u32;
    let mut v4219: u32 = v4218 & 255u32;
    let mut v4220: u32 = v4219 ^ 102u32;
    let mut v4221: u32 = v4220 << 1 as u64;
    let mut v4222: u32 = v4221 & 252u32;
    let mut v4223: u32 = v4220.wrapping_add(1007997566u32);
    let mut v4224: u32 = v4223.wrapping_sub(v4222);
    let mut v4225: u32 = v4224 ^ 1545389628u32;
    let mut v4226: u32 = v4225 << 1 as u64;
    let mut v4227: u32 = v4226 & 1057852u32;
    let mut v4228: u32 = v4225.wrapping_add(403190302u32);
    let mut v4229: u32 = v4228.wrapping_sub(v4227);
    let mut v4230: u32 = v4229 ^ 2013275666u32;
    let mut v4231: u64 = v4230 as u64;
    let mut v4232: u64 = v4215.wrapping_add(v4231);
    let mut v4233: u64 = v4232 << 2 as u64;
    let mut v4234: u64 = v4231 << 1 as u64;
    let mut v4235: u64 = v4234 & (804488186 as u64);
    let mut v4236: u64 = v4231
        ^ (2384656627208175106 as u64);
    let mut v4237: u32 = (v4100 as u64 >> 24 as u64)
        as u32;
    let mut v4238: u64 = v4205
        .wrapping_add(3620331114982988928 as u64);
    let mut v4239: u64 = v4238.wrapping_add(v4233);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4239);
    let mut v4241: u32 = v4237 ^ 32u32;
    let mut v4242: u64 = v4241 as u64;
    let mut v4243: u64 = v4236.wrapping_add(v4242);
    let mut v4244: u64 = v4243.wrapping_sub(v4235);
    let mut v4245: u64 = v4244 << 2 as u64;
    let mut v4246: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4123 as u64
    } else {
        (v4123 as u64)
            << (24 as u64 & 31 as u64)
            | v4123 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4247: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549920 as u64);
    let mut v4248: u64 = temari_payload_read_sized::<4>(ctx, v4247);
    let mut v4249: u32 = v4248 as u32;
    let mut v4250: u32 = v4246 ^ v4249;
    let mut v4251: u64 = temari_payload_read_sized::<4>(ctx, v4239);
    let mut v4252: u32 = v4251 as u32;
    let mut v4253: u32 = v4250 ^ v4252;
    let mut v4254: u64 = v4242
        ^ (3314652101118039492 as u64);
    let mut v4255: u32 = v4241 << 1 as u64;
    let mut v4256: u32 = v4255 & 118u32;
    let mut v4257: u64 = v4256 as u64;
    let mut v4258: u64 = v4254.wrapping_sub(v4257);
    let mut v4259: u64 = v4239
        .wrapping_add(8908117564876851192 as u64);
    let mut v4260: u64 = v4259.wrapping_add(v4245);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4260);
    let mut v4262: u32 = v4022 ^ 68u32;
    let mut v4263: u32 = v4262 << 1 as u64;
    let mut v4264: u32 = v4263 & 328u32;
    let mut v4265: u32 = v4262.wrapping_add(31082660u32);
    let mut v4266: u32 = v4265.wrapping_sub(v4264);
    let mut v4267: u32 = v4266 ^ 13787197u32;
    let mut v4268: u32 = v4267 << 1 as u64;
    let mut v4269: u32 = v4268 & 1055848u32;
    let mut v4270: u32 = v4267.wrapping_add(1980452404u32);
    let mut v4271: u32 = v4270.wrapping_sub(v4269);
    let mut v4272: u64 = temari_payload_read_sized::<1>(ctx, (*s).v920);
    let mut v4273: u64 = v4272 & (255 as u64);
    let mut v4274: u64 = temari_payload_read_sized::<4>(ctx, v4260);
    let mut v4275: u32 = v4274 as u32;
    let mut v4276: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4275 as u64
    } else {
        (v4275 as u64)
            << (8 as u64 & 31 as u64)
            | v4275 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4277: u32 = v4253 ^ v4276;
    let mut v4278: u64 = v4277 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v920, v4278);
    let mut v4280: u32 = v4271 ^ 1996711474u32;
    let mut v4281: u64 = v4280 as u64;
    let mut v4282: u64 = v4258.wrapping_add(v4281);
    let mut v4283: u64 = v4282 << 2 as u64;
    let mut v4284: u64 = v4281 << 1 as u64;
    let mut v4285: u64 = v4284 & (484046462 as u64);
    let mut v4286: u64 = v4281
        ^ (3062454687573935296 as u64);
    let mut v4287: u64 = v4286.wrapping_sub(v4285);
    let mut v4288: u64 = v4283
        .wrapping_add(5188135669237393648 as u64);
    let mut v4289: u64 = v4288.wrapping_add(v4260);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4289);
    let mut v4291: u64 = temari_payload_read_sized::<8>(ctx, (*s).v871);
    let mut v4292: u32 = v4291 as u32;
    let mut v4293: u32 = v4292 ^ 168u32;
    let mut v4294: u32 = v4293 << 1 as u64;
    let mut v4295: u32 = v4294 & 336u32;
    let mut v4296: u32 = v4293.wrapping_add(2895338408u32);
    let mut v4297: u32 = v4296.wrapping_sub(v4295);
    let mut v4298: u32 = v4297 ^ 681044718u32;
    let mut v4299: u32 = v4298 << 1 as u64;
    let mut v4300: u32 = v4299 & 66786u32;
    let mut v4301: u32 = v4298.wrapping_add(3543368305u32);
    let mut v4302: u32 = v4301.wrapping_sub(v4300);
    let mut v4303: u32 = v4302 ^ 1463235449u32;
    let mut v4304: u64 = v4303 as u64;
    let mut v4305: u64 = v4287.wrapping_add(v4304);
    let mut v4306: u64 = v4305 << 2 as u64;
    let mut v4307: u64 = v4304 << 1 as u64;
    let mut v4308: u64 = v4307 & (8585730030 as u64);
    let mut v4309: u64 = v4304
        ^ (3541102563055113224 as u64);
    let mut v4310: u64 = temari_payload_read_sized::<4>(ctx, v4289);
    let mut v4311: u64 = v4310 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v973, v4311);
    let mut v4313: u64 = v4289
        .wrapping_add(6196925323413810432 as u64);
    let mut v4314: u64 = v4313.wrapping_add(v4306);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4314);
    let mut v4316: u64 = temari_payload_read_sized::<8>(ctx, (*s).v710);
    let mut v4317: u32 = v4316 as u32;
    let mut v4318: u32 = (v4317 as u64 >> 24 as u64)
        as u32;
    let mut v4319: u32 = v4318 ^ 92u32;
    let mut v4320: u64 = v4319 as u64;
    let mut v4321: u64 = v4309.wrapping_add(v4320);
    let mut v4322: u64 = v4321.wrapping_sub(v4308);
    let mut v4323: u64 = v4322 << 2 as u64;
    let mut v4324: u64 = v4320
        ^ (910325260132548624 as u64);
    let mut v4325: u32 = v4319 << 1 as u64;
    let mut v4326: u32 = v4325 & 478u32;
    let mut v4327: u64 = v4326 as u64;
    let mut v4328: u32 = v4100 & 255u32;
    let mut v4329: u32 = (v4100 as u64 >> 8 as u64)
        as u32;
    (*s).v4330 = v4329 & 255u32;
    let mut v4331: u64 = temari_payload_read_sized::<4>(ctx, v4314);
    (*s).v4332 = v4331 as u32;
    let mut v4333: u64 = v4314
        .wrapping_add(4282333821489098720 as u64);
    let mut v4334: u64 = v4333.wrapping_add(v4323);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v4334);
    let mut v4336: u64 = v4273 ^ (169 as u64);
    let mut v4337: u64 = v4336 << 1 as u64;
    let mut v4338: u64 = v4337 & (34 as u64);
    let mut v4339: u64 = v4336.wrapping_sub(v4338);
    let mut v4340: u32 = v4339 as u32;
    let mut v4341: u32 = v4340.wrapping_add(335037457u32);
    let mut v4342: u32 = v4341 ^ 83381427u32;
    let mut v4343: u32 = v4342 << 1 as u64;
    let mut v4344: u32 = v4343 & 704649864u32;
    let mut v4345: u32 = v4342.wrapping_add(364399940u32);
    let mut v4346: u32 = v4345.wrapping_sub(v4344);
    (*s).v4347 = temari_payload_read_sized::<4>(ctx, v4334);
    (*s).v4348 = (*s).v4347 as u32;
    (*s).v4349 = (*s).v4348 << 8 as u64;
    let mut v4350: u32 = (*s).v4348 << 9 as u64;
    (*s).v4351 = v4350 & 2031250944u32;
    let mut v4352: u32 = v4346 ^ 45630788u32;
    let mut v4353: u64 = v4352 as u64;
    let mut v4354: u64 = v4324.wrapping_add(v4353);
    let mut v4355: u64 = v4354.wrapping_sub(v4327);
    let mut v4356: u64 = v4355 << 2 as u64;
    (*s).v4357 = v4353 ^ (2324000630936543234 as u64);
    let mut v4358: u32 = v4352 << 1 as u64;
    let mut v4359: u32 = v4358 & 2122104826u32;
    (*s).v4360 = v4359 as u64;
    let mut v4361: u64 = v4356
        .wrapping_add(14805443033179357120 as u64);
    (*s).v4362 = v4361.wrapping_add(v4334);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, (*s).v4362);
    let mut v4364: u32 = v4328 ^ 128u32;
    let mut v4365: u32 = v4364 << 1 as u64;
    let mut v4366: u32 = v4365 & 496u32;
    let mut v4367: u32 = v4364.wrapping_add(248183800u32);
    let mut v4368: u32 = v4367.wrapping_sub(v4366);
    (*s).v4369 = v4368 ^ 80407482u32;
    (*s).v4370 = (*s).v4369 << 1 as u64;
    return 3 as u32;
}

