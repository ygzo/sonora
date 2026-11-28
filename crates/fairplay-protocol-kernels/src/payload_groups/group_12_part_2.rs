#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_40cd43_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_40cd43_chunk_2(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_40cd43_state,
) -> u32 {
    let mut v2942: u32 = (*s).v2941 as u32;
    let mut v2943: u32 = (*s).v2940 & v2942;
    let mut v2944: u32 = v2943 << 1 as u64;
    let mut v2945: u32 = v2944 & 1633756358u32;
    let mut v2946: u32 = v2943.wrapping_add(816878179u32);
    let mut v2947: u32 = v2946.wrapping_sub(v2945);
    let mut v2948: u32 = (v2947 as u64 >> 1 as u64)
        as u32;
    let mut v2949: u32 = (*s).v2939 ^ v2948;
    let mut v2950: u32 = v2949 ^ 374906294u32;
    let mut v2951: u32 = v2950 & (*s).v454;
    let mut v2952: u32 = v2951 << 1 as u64;
    let mut v2953: u32 = v2952 & 4080550232u32;
    let mut v2954: u32 = v2951.wrapping_add(2040275116u32);
    let mut v2955: u32 = v2954.wrapping_sub(v2953);
    let mut v2956: u32 = v2955 ^ 2040275116u32;
    let mut v2957: u64 = v2956 as u64;
    let mut v2958: u64 = temari_payload_read_sized::<4>(ctx, (*s).v127);
    let mut v2959: u64 = v2958 & (31 as u64);
    let mut v2960: u64 = v2957 << v2959;
    let mut v2961: u64 = v2960 & (4294967295 as u64);
    (*s).v2962 = (*s)
        .v6
        .wrapping_add(18446744073709546992 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2962, v2961);
    let mut v2964: u64 = temari_payload_read_sized::<8>(ctx, (*s).v101);
    let mut v2965: u32 = v2964 as u32;
    let mut v2966: u32 = v2950 & v2965;
    let mut v2967: u32 = v2966 << 1 as u64;
    let mut v2968: u32 = v2967 & 3161091148u32;
    let mut v2969: u32 = v2966.wrapping_add(1580545574u32);
    let mut v2970: u32 = v2969.wrapping_sub(v2968);
    let mut v2971: u32 = v2970 ^ 1580545574u32;
    let mut v2972: u64 = v2971 as u64;
    let mut v2973: u64 = temari_payload_read_sized::<8>(ctx, (*s).v111);
    let mut v2974: u64 = v2973 & (31 as u64);
    let mut v2975: u64 = v2972 >> v2974;
    (*s).v2976 = (*s)
        .v6
        .wrapping_add(18446744073709547000 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2976, v2975);
    let mut v2978: u64 = (*s)
        .v2686
        .wrapping_add(8 as u64);
    let mut v2979: u64 = temari_payload_read_sized::<1>(ctx, v2978);
    let mut v2980: u64 = v2979 & (255 as u64);
    let mut v2981: u64 = v2980 ^ (46 as u64);
    let mut v2982: u64 = v2981.wrapping_add((*s).v2692);
    let mut v2983: u64 = temari_payload_read_sized::<1>(ctx, v2982);
    let mut v2984: u64 = v2983 ^ v2979;
    let mut v2985: u32 = v2984 as u32;
    let mut v2986: u32 = v2985 & 255u32;
    let mut v2987: u32 = v2986 ^ 140u32;
    let mut v2988: u32 = v2987 << 1 as u64;
    let mut v2989: u32 = v2988 & 94u32;
    let mut v2990: u32 = v2987.wrapping_sub(v2989);
    let mut v2991: u32 = v2990 << 24 as u64;
    let mut v2992: u32 = v2991.wrapping_add(2936012800u32);
    let mut v2993: u32 = v2992 ^ 2936012800u32;
    let mut v2994: u32 = v2993 << 1 as u64;
    let mut v2995: u32 = v2994 & 603979776u32;
    let mut v2996: u32 = v2993.wrapping_add(304028768u32);
    let mut v2997: u32 = v2996.wrapping_sub(v2995);
    let mut v2998: u64 = (*s)
        .v2686
        .wrapping_add(11 as u64);
    let mut v2999: u64 = temari_payload_read_sized::<1>(ctx, v2998);
    let mut v3000: u64 = v2999 & (255 as u64);
    let mut v3001: u64 = v3000 ^ (30 as u64);
    (*s).v3002 = (*s)
        .v6
        .wrapping_add(18446744073709550264 as u64);
    let mut v3003: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3002);
    let mut v3004: u64 = v3001.wrapping_add(v3003);
    let mut v3005: u64 = temari_payload_read_sized::<1>(ctx, v3004);
    let mut v3006: u8 = v3005 as u8;
    let mut v3007: u8 = (v3006 as u64 >> 3 as u64)
        as u8;
    let mut v3008: u8 = v3007 | 247u8;
    let mut v3009: u8 = (v3006 as u64 >> 4 as u64)
        as u8;
    let mut v3010: u8 = v3009 & 4u8;
    let mut v3011: u8 = v3010 ^ 164u8;
    let mut v3012: u8 = v3008.wrapping_add(141u8);
    let mut v3013: u8 = v3012.wrapping_add(v3011);
    let mut v3014: u8 = v3013 ^ v3006;
    let mut v3015: u8 = v3014 ^ 120u8;
    let mut v3016: u32 = v3015 as u32;
    let mut v3017: u32 = v3016 << 1 as u64;
    let mut v3018: u32 = v3017 & 62u32;
    let mut v3019: u32 = v3016.wrapping_add(208676895u32);
    let mut v3020: u32 = v3019.wrapping_sub(v3018);
    let mut v3021: u32 = v2997 ^ 304028768u32;
    let mut v3022: u32 = v3020 ^ 208676895u32;
    let mut v3023: u32 = v3022 | v3021;
    let mut v3024: u32 = v3023 << 1 as u64;
    let mut v3025: u32 = v3024 & 2144643368u32;
    let mut v3026: u32 = v3023.wrapping_add(1072321684u32);
    let mut v3027: u32 = v3026.wrapping_sub(v3025);
    let mut v3028: u64 = (*s)
        .v2686
        .wrapping_add(10 as u64);
    let mut v3029: u64 = temari_payload_read_sized::<1>(ctx, v3028);
    let mut v3030: u64 = v3029 & (255 as u64);
    let mut v3031: u64 = v3030 ^ (88 as u64);
    let mut v3032: u64 = v3031.wrapping_add((*s).v2692);
    let mut v3033: u64 = temari_payload_read_sized::<1>(ctx, v3032);
    let mut v3034: u64 = v3033 ^ v3029;
    let mut v3035: u32 = v3034 as u32;
    let mut v3036: u32 = v3035 & 255u32;
    let mut v3037: u32 = v3036 ^ 224u32;
    let mut v3038: u32 = v3037 << 1 as u64;
    let mut v3039: u32 = v3038 & 496u32;
    let mut v3040: u32 = v3037.wrapping_sub(v3039);
    let mut v3041: u32 = v3040 << 8 as u64;
    let mut v3042: u32 = v3041.wrapping_add(2843146240u32);
    let mut v3043: u32 = v3042 ^ 2843146240u32;
    let mut v3044: u32 = v3043 << 1 as u64;
    let mut v3045: u32 = v3044 & 165661184u32;
    let mut v3046: u32 = v3043.wrapping_add(82830753u32);
    let mut v3047: u32 = v3046.wrapping_sub(v3045);
    let mut v3048: u32 = v3047 ^ 82830753u32;
    let mut v3049: u32 = v3027 ^ 1072321684u32;
    let mut v3050: u32 = v3049 | v3048;
    let mut v3051: u32 = v3050 << 1 as u64;
    let mut v3052: u32 = v3051 & 1445277396u32;
    let mut v3053: u32 = v3050.wrapping_add(722638698u32);
    let mut v3054: u32 = v3053.wrapping_sub(v3052);
    let mut v3055: u64 = (*s)
        .v2686
        .wrapping_add(9 as u64);
    let mut v3056: u64 = temari_payload_read_sized::<1>(ctx, v3055);
    let mut v3057: u64 = v3056 & (255 as u64);
    let mut v3058: u64 = v3057 ^ (107 as u64);
    let mut v3059: u64 = v3058.wrapping_add((*s).v2692);
    let mut v3060: u64 = temari_payload_read_sized::<1>(ctx, v3059);
    let mut v3061: u64 = v3060 ^ v3056;
    let mut v3062: u32 = v3061 as u32;
    let mut v3063: u32 = v3062 & 255u32;
    let mut v3064: u32 = v3063 ^ 60u32;
    let mut v3065: u32 = v3064 << 1 as u64;
    let mut v3066: u32 = v3065 & 318u32;
    let mut v3067: u32 = v3064.wrapping_sub(v3066);
    let mut v3068: u32 = v3067 << 16 as u64;
    let mut v3069: u32 = v3068.wrapping_add(1520369664u32);
    let mut v3070: u32 = v3069 ^ 1520369664u32;
    let mut v3071: u32 = v3070 << 1 as u64;
    let mut v3072: u32 = v3071 & 1635647488u32;
    let mut v3073: u32 = v3070.wrapping_add(817862519u32);
    let mut v3074: u32 = v3073.wrapping_sub(v3072);
    let mut v3075: u32 = v3054 ^ 722638698u32;
    let mut v3076: u32 = v3074 ^ 817862519u32;
    let mut v3077: u32 = v3075 | v3076;
    let mut v3078: u32 = v3077 << 1 as u64;
    let mut v3079: u32 = v3078 & 3610452536u32;
    let mut v3080: u32 = v3077.wrapping_sub(v3079);
    let mut v3081: u32 = v3080.wrapping_add(1805226268u32);
    let mut v3082: u32 = v3081 ^ 1805226244u32;
    let mut v3083: u32 = v3082 & v2942;
    let mut v3084: u32 = v3083 << 1 as u64;
    let mut v3085: u32 = v3084 & 4255316462u32;
    let mut v3086: u32 = v3083.wrapping_add(2127658231u32);
    let mut v3087: u32 = v3086.wrapping_sub(v3085);
    let mut v3088: u32 = (v3087 as u64 >> 1 as u64)
        as u32;
    let mut v3089: u32 = v3081 ^ v3088;
    let mut v3090: u32 = v3089 ^ 1425092479u32;
    let mut v3091: u32 = v3090 & (*s).v1670;
    let mut v3092: u32 = v3091 << 1 as u64;
    let mut v3093: u32 = v3092 & 4181997664u32;
    let mut v3094: u32 = v3091.wrapping_add(2090998832u32);
    let mut v3095: u32 = v3094.wrapping_sub(v3093);
    let mut v3096: u32 = v3095 ^ 2090998832u32;
    let mut v3097: u64 = v3096 as u64;
    let mut v3098: u64 = v3097 << v2959;
    let mut v3099: u64 = v3098 & (4294967295 as u64);
    (*s).v3100 = (*s)
        .v6
        .wrapping_add(18446744073709547008 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3100, v3099);
    let mut v3102: u32 = v3090 & (*s).v1371;
    let mut v3103: u32 = v3102 << 1 as u64;
    let mut v3104: u32 = v3103 & 1519504026u32;
    let mut v3105: u32 = v3102.wrapping_add(759752013u32);
    let mut v3106: u32 = v3105.wrapping_sub(v3104);
    let mut v3107: u32 = v3106 ^ 759752013u32;
    let mut v3108: u64 = v3107 as u64;
    let mut v3109: u64 = temari_payload_read_sized::<4>(ctx, (*s).v245);
    let mut v3110: u64 = v3109 & (31 as u64);
    let mut v3111: u64 = v3108 >> v3110;
    (*s).v3112 = (*s)
        .v6
        .wrapping_add(18446744073709547016 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3112, v3111);
    let mut v3114: u64 = (*s)
        .v2686
        .wrapping_add(15 as u64);
    let mut v3115: u64 = temari_payload_read_sized::<1>(ctx, v3114);
    let mut v3116: u64 = v3115 & (255 as u64);
    let mut v3117: u64 = v3116 ^ (255 as u64);
    let mut v3118: u64 = v3117.wrapping_add(v3003);
    let mut v3119: u64 = temari_payload_read_sized::<1>(ctx, v3118);
    let mut v3120: u64 = (*s)
        .v2686
        .wrapping_add(14 as u64);
    let mut v3121: u64 = temari_payload_read_sized::<1>(ctx, v3120);
    let mut v3122: u64 = v3121 & (255 as u64);
    let mut v3123: u64 = v3122 ^ (34 as u64);
    let mut v3124: u64 = v3123.wrapping_add((*s).v2692);
    let mut v3125: u64 = temari_payload_read_sized::<1>(ctx, v3124);
    let mut v3126: u64 = (*s)
        .v2686
        .wrapping_add(12 as u64);
    let mut v3127: u64 = temari_payload_read_sized::<1>(ctx, v3126);
    let mut v3128: u64 = v3127 & (255 as u64);
    let mut v3129: u64 = v3128 ^ (83 as u64);
    let mut v3130: u64 = v3129.wrapping_add((*s).v2692);
    let mut v3131: u64 = temari_payload_read_sized::<1>(ctx, v3130);
    let mut v3132: u64 = v3125 ^ v3121;
    let mut v3133: u32 = v3132 as u32;
    let mut v3134: u32 = v3133 & 255u32;
    let mut v3135: u32 = v3134 ^ 193u32;
    let mut v3136: u32 = v3135 << 1 as u64;
    let mut v3137: u32 = v3136 & 254u32;
    let mut v3138: u32 = v3135.wrapping_sub(v3137);
    let mut v3139: u32 = v3138 << 8 as u64;
    let mut v3140: u32 = v3139.wrapping_add(1500544768u32);
    let mut v3141: u32 = v3140 ^ 1500544768u32;
    let mut v3142: u32 = v3141 << 1 as u64;
    let mut v3143: u32 = v3142 & 1638723584u32;
    let mut v3144: u32 = v3141.wrapping_add(1893103862u32);
    let mut v3145: u32 = v3144.wrapping_sub(v3143);
    let mut v3146: u64 = v3119 >> 4 as u64;
    let mut v3147: u64 = v3146 & (4 as u64);
    let mut v3148: u64 = v3147 ^ (44 as u64);
    let mut v3149: u64 = v3148
        .wrapping_add(75 as u64);
    let mut v3150: u64 = v3149 ^ v3119;
    let mut v3151: u32 = v3150 as u32;
    let mut v3152: u32 = v3151 & 255u32;
    let mut v3153: u32 = v3152 ^ 39u32;
    let mut v3154: u32 = v3153 << 1 as u64;
    let mut v3155: u32 = v3154 & 148u32;
    let mut v3156: u32 = v3153.wrapping_add(1769851210u32);
    let mut v3157: u32 = v3156.wrapping_sub(v3155);
    let mut v3158: u32 = v3145 ^ 1893103862u32;
    let mut v3159: u32 = v3157 ^ 1769851210u32;
    let mut v3160: u32 = v3158 | v3159;
    let mut v3161: u32 = v3160 << 1 as u64;
    let mut v3162: u32 = v3161 & 1120385600u32;
    let mut v3163: u32 = v3160.wrapping_add(560192800u32);
    let mut v3164: u32 = v3163.wrapping_sub(v3162);
    let mut v3165: u64 = v3131 ^ v3127;
    let mut v3166: u32 = v3165 as u32;
    let mut v3167: u32 = v3166 & 255u32;
    let mut v3168: u32 = v3167 ^ 39u32;
    let mut v3169: u32 = v3168 << 1 as u64;
    let mut v3170: u32 = v3169 & 18u32;
    let mut v3171: u32 = v3168.wrapping_sub(v3170);
    let mut v3172: u32 = v3171 << 24 as u64;
    let mut v3173: u32 = v3172.wrapping_add(2298478592u32);
    let mut v3174: u32 = v3173 ^ 2298478592u32;
    let mut v3175: u32 = v3174 << 1 as u64;
    let mut v3176: u32 = v3175 & 3690987520u32;
    let mut v3177: u32 = v3174.wrapping_add(1858140701u32);
    let mut v3178: u32 = v3177.wrapping_sub(v3176);
    let mut v3179: u32 = v3164 ^ 560192800u32;
    let mut v3180: u32 = v3178 ^ 1858140701u32;
    let mut v3181: u32 = v3179 | v3180;
    let mut v3182: u32 = v3181 << 1 as u64;
    let mut v3183: u32 = v3182 & 4005776700u32;
    let mut v3184: u32 = v3181.wrapping_add(2002888350u32);
    let mut v3185: u32 = v3184.wrapping_sub(v3183);
    let mut v3186: u64 = (*s)
        .v2686
        .wrapping_add(13 as u64);
    let mut v3187: u64 = temari_payload_read_sized::<1>(ctx, v3186);
    let mut v3188: u64 = v3187 & (255 as u64);
    let mut v3189: u64 = v3188 ^ (4 as u64);
    let mut v3190: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2712);
    let mut v3191: u64 = v3189.wrapping_add(v3190);
    let mut v3192: u64 = temari_payload_read_sized::<1>(ctx, v3191);
    let mut v3193: u64 = v3192 << 1 as u64;
    let mut v3194: u64 = v3193
        .wrapping_add(2 as u64);
    let mut v3195: u64 = v3194 & (248 as u64);
    let mut v3196: u64 = v3192.wrapping_sub(v3195);
    let mut v3197: u32 = v3196 as u32;
    let mut v3198: u32 = v3197.wrapping_add(253u32);
    let mut v3199: u32 = v3198 & 255u32;
    let mut v3200: u32 = v3199 ^ 125u32;
    let mut v3201: u32 = v3200 << 1 as u64;
    let mut v3202: u32 = v3201 & 350u32;
    let mut v3203: u32 = v3200.wrapping_sub(v3202);
    let mut v3204: u32 = v3203 << 16 as u64;
    let mut v3205: u32 = v3204.wrapping_add(3098476544u32);
    let mut v3206: u32 = v3205 ^ 3098476544u32;
    let mut v3207: u32 = v3206 << 1 as u64;
    let mut v3208: u32 = v3207 & 804126720u32;
    let mut v3209: u32 = v3206.wrapping_add(402100360u32);
    let mut v3210: u32 = v3209.wrapping_sub(v3208);
    let mut v3211: u32 = v3185 ^ 2002888350u32;
    let mut v3212: u32 = v3210 ^ 402100360u32;
    let mut v3213: u32 = v3211 | v3212;
    let mut v3214: u32 = v3213 << 1 as u64;
    let mut v3215: u32 = v3214 & 2944402062u32;
    let mut v3216: u32 = v3213.wrapping_sub(v3215);
    let mut v3217: u32 = v3216.wrapping_add(1472201031u32);
    let mut v3218: u32 = v3217 ^ 1472201120u32;
    let mut v3219: u64 = temari_payload_read_sized::<4>(ctx, (*s).v90);
    let mut v3220: u32 = v3219 as u32;
    let mut v3221: u32 = v3218 & v3220;
    let mut v3222: u32 = v3221 << 1 as u64;
    let mut v3223: u32 = v3222 & 1758160306u32;
    let mut v3224: u32 = v3221.wrapping_add(879080153u32);
    let mut v3225: u32 = v3224.wrapping_sub(v3223);
    let mut v3226: u32 = (v3225 as u64 >> 1 as u64)
        as u32;
    let mut v3227: u32 = v3217 ^ v3226;
    let mut v3228: u32 = v3227 ^ 1307760844u32;
    let mut v3229: u32 = v3228 & (*s).v454;
    let mut v3230: u32 = v3229 << 1 as u64;
    let mut v3231: u32 = v3230 & 3194196532u32;
    let mut v3232: u32 = v3229.wrapping_add(1597098266u32);
    let mut v3233: u32 = v3232.wrapping_sub(v3231);
    let mut v3234: u32 = v3233 ^ 1597098266u32;
    let mut v3235: u64 = v3234 as u64;
    let mut v3236: u64 = temari_payload_read_sized::<8>(ctx, (*s).v280);
    let mut v3237: u64 = v3236 & (31 as u64);
    let mut v3238: u64 = v3235 << v3237;
    let mut v3239: u64 = v3238 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3002, v3239);
    let mut v3241: u32 = v3228 & v2965;
    let mut v3242: u32 = v3241 << 1 as u64;
    let mut v3243: u32 = v3242 & 2952873086u32;
    let mut v3244: u32 = v3241.wrapping_add(1476436543u32);
    let mut v3245: u32 = v3244.wrapping_sub(v3243);
    let mut v3246: u32 = v3245 ^ 1476436543u32;
    let mut v3247: u64 = v3246 as u64;
    let mut v3248: u64 = v3247 >> v2974;
    (*s).v3249 = (*s)
        .v6
        .wrapping_add(18446744073709547024 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3249, v3248);
    (*s).v3251 = (*s)
        .v6
        .wrapping_add(18446744073709551392 as u64);
    let mut v3252: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3251);
    let mut v3253: u32 = v3252 as u32;
    let mut v3254: u32 = v3253 & 238347914u32;
    let mut v3255: u32 = v3254 ^ 237265026u32;
    let mut v3256: u32 = v3255 << 1 as u64;
    let mut v3257: u32 = v3256 & 2638852u32;
    let mut v3258: u32 = v3255.wrapping_add(1977138u32);
    let mut v3259: u32 = v3258.wrapping_sub(v3257);
    let mut v3260: u32 = v3259 ^ 199474u32;
    let mut v3261: u32 = v3260 << 1 as u64;
    let mut v3262: u32 = v3261 & 718120968u32;
    let mut v3263: u32 = v3260.wrapping_add(359060581u32);
    let mut v3264: u32 = v3263.wrapping_sub(v3262);
    let mut v3265: u32 = v3264 ^ 52828529u32;
    let mut v3266: u32 = v3265 & v2965;
    let mut v3267: u32 = v3265 & (*s).v454;
    let mut v3268: u32 = v3267 << 1 as u64;
    let mut v3269: u32 = v3268 & 3588883324u32;
    let mut v3270: u32 = v3267.wrapping_add(1794441662u32);
    let mut v3271: u32 = v3270.wrapping_sub(v3269);
    let mut v3272: u32 = v3271 ^ 1794441662u32;
    let mut v3273: u64 = v3272 as u64;
    let mut v3274: u64 = v3273 << v3237;
    let mut v3275: u64 = v3274 & (4294967295 as u64);
    (*s).v3276 = (*s)
        .v6
        .wrapping_add(18446744073709547032 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3276, v3275);
    let mut v3278: u32 = v3266 << 1 as u64;
    let mut v3279: u32 = v3278 & 378374006u32;
    let mut v3280: u32 = v3266.wrapping_add(189187003u32);
    let mut v3281: u32 = v3280.wrapping_sub(v3279);
    let mut v3282: u32 = v3281 ^ 189187003u32;
    let mut v3283: u64 = v3282 as u64;
    let mut v3284: u64 = v3283 >> v3110;
    (*s).v3285 = (*s)
        .v6
        .wrapping_add(18446744073709547040 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3285, v3284);
    (*s).v3287 = (*s)
        .v6
        .wrapping_add(18446744073709551224 as u64);
    let mut v3288: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3287);
    let mut v3289: u32 = v3288 as u32;
    let mut v3290: u32 = v3289 & 892562265u32;
    let mut v3291: u32 = v3290 ^ 2312529u32;
    let mut v3292: u32 = v3291 << 1 as u64;
    let mut v3293: u32 = v3292 & 1610908674u32;
    let mut v3294: u32 = v3291.wrapping_add(973525505u32);
    let mut v3295: u32 = v3294.wrapping_sub(v3293);
    let mut v3296: u32 = v3295 ^ 450920960u32;
    let mut v3297: u32 = v3296 << 1 as u64;
    let mut v3298: u32 = v3297 & 1718214598u32;
    let mut v3299: u32 = v3296.wrapping_add(993325027u32);
    let mut v3300: u32 = v3299.wrapping_sub(v3298);
    let mut v3301: u32 = v3300 ^ 1100415064u32;
    let mut v3302: u32 = v3301 & (*s).v1670;
    let mut v3303: u32 = v3302 << 1 as u64;
    let mut v3304: u32 = v3303 & 4229892034u32;
    let mut v3305: u32 = v3302.wrapping_add(2114946017u32);
    let mut v3306: u32 = v3305.wrapping_sub(v3304);
    let mut v3307: u32 = v3306 ^ 2114946017u32;
    let mut v3308: u64 = v3307 as u64;
    let mut v3309: u64 = v3308 << v2959;
    let mut v3310: u64 = v3309 & (4294967295 as u64);
    (*s).v3311 = (*s)
        .v6
        .wrapping_add(18446744073709547056 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3311, v3310);
    let mut v3313: u32 = v3301 & (*s).v1371;
    let mut v3314: u32 = v3313 << 1 as u64;
    let mut v3315: u32 = v3314 & 3623161950u32;
    let mut v3316: u32 = v3313.wrapping_add(1811580975u32);
    let mut v3317: u32 = v3316.wrapping_sub(v3315);
    let mut v3318: u32 = v3317 ^ 1811580975u32;
    let mut v3319: u64 = v3318 as u64;
    let mut v3320: u64 = v3319 >> v2974;
    (*s).v3321 = (*s)
        .v6
        .wrapping_add(18446744073709547064 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3321, v3320);
    let mut v3323: u32 = v3289 & 2044136674u32;
    let mut v3324: u32 = v3323 ^ 2014316546u32;
    let mut v3325: u32 = v3324 << 1 as u64;
    let mut v3326: u32 = v3325 & 9048324u32;
    let mut v3327: u32 = v3324.wrapping_add(5056915u32);
    let mut v3328: u32 = v3327.wrapping_sub(v3326);
    let mut v3329: u32 = v3328 ^ 9776539u32;
    let mut v3330: u32 = v3329 << 1 as u64;
    let mut v3331: u32 = v3330 & 2271749476u32;
    let mut v3332: u32 = v3329.wrapping_add(1135907506u32);
    let mut v3333: u32 = v3332.wrapping_sub(v3331);
    let mut v3334: u32 = v3333 ^ 4028007230u32;
    let mut v3335: u32 = v3334 & (*s).v454;
    let mut v3336: u64 = temari_payload_read_sized::<4>(ctx, (*s).v101);
    let mut v3337: u32 = v3336 as u32;
    let mut v3338: u32 = v3334 & v3337;
    let mut v3339: u32 = v3338 << 1 as u64;
    let mut v3340: u32 = v3339 & 1774058818u32;
    let mut v3341: u32 = v3338.wrapping_add(887029409u32);
    let mut v3342: u32 = v3341.wrapping_sub(v3340);
    let mut v3343: u32 = v3342 ^ 887029409u32;
    let mut v3344: u64 = v3343 as u64;
    let mut v3345: u64 = v3344 >> v2974;
    (*s).v3346 = (*s)
        .v6
        .wrapping_add(18446744073709547072 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3346, v3345);
    let mut v3348: u32 = v3335 << 1 as u64;
    let mut v3349: u32 = v3348 & 3786805846u32;
    let mut v3350: u32 = v3335.wrapping_add(1893402923u32);
    let mut v3351: u32 = v3350.wrapping_sub(v3349);
    let mut v3352: u32 = v3351 ^ 1893402923u32;
    let mut v3353: u64 = v3352 as u64;
    let mut v3354: u64 = v3353 << v2959;
    let mut v3355: u64 = v3354 & (4294967295 as u64);
    (*s).v3356 = (*s)
        .v6
        .wrapping_add(18446744073709547080 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3356, v3355);
    let mut v3358: u32 = v3253 & 203865766u32;
    let mut v3359: u32 = v3358 ^ 163972u32;
    let mut v3360: u32 = v3359 << 1 as u64;
    let mut v3361: u32 = v3360 & 138699840u32;
    let mut v3362: u32 = v3359.wrapping_add(78787424u32);
    let mut v3363: u32 = v3362.wrapping_sub(v3361);
    let mut v3364: u32 = v3363 ^ 44086123u32;
    let mut v3365: u32 = v3364 << 1 as u64;
    let mut v3366: u32 = v3365 & 1553320582u32;
    let mut v3367: u32 = v3364.wrapping_add(776660291u32);
    let mut v3368: u32 = v3367.wrapping_sub(v3366);
    let mut v3369: u32 = v3368 ^ 873961479u32;
    let mut v3370: u32 = v3369 & (*s).v1670;
    let mut v3371: u32 = v3369 & (*s).v1371;
    let mut v3372: u32 = v3371 << 1 as u64;
    let mut v3373: u32 = v3372 & 378708552u32;
    let mut v3374: u32 = v3371.wrapping_add(189354276u32);
    let mut v3375: u32 = v3374.wrapping_sub(v3373);
    let mut v3376: u32 = v3375 ^ 189354276u32;
    let mut v3377: u64 = v3376 as u64;
    let mut v3378: u64 = v3377 >> v3110;
    (*s).v3379 = (*s)
        .v6
        .wrapping_add(18446744073709547088 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3379, v3378);
    let mut v3381: u32 = v3370 << 1 as u64;
    let mut v3382: u32 = v3381 & 4082309698u32;
    let mut v3383: u32 = v3370.wrapping_add(2041154849u32);
    let mut v3384: u32 = v3383.wrapping_sub(v3382);
    let mut v3385: u32 = v3384 ^ 2041154849u32;
    let mut v3386: u64 = v3385 as u64;
    let mut v3387: u64 = v3386 << v3237;
    let mut v3388: u64 = v3387 & (4294967295 as u64);
    (*s).v3389 = (*s)
        .v6
        .wrapping_add(18446744073709547048 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3389, v3388);
    let mut v3391: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549008 as u64);
    let mut v3392: u64 = temari_payload_read_sized::<4>(ctx, v3391);
    let mut v3393: u64 = v3392 & (3633161410 as u64);
    (*s).v3394 = (*s)
        .v6
        .wrapping_add(18446744073709550840 as u64);
    let mut v3395: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3394);
    let mut v3396: u64 = v3395.wrapping_sub(v3393);
    let mut v3397: u64 = v3396 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3394, v3397);
    let mut v3399: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549056 as u64);
    let mut v3400: u64 = temari_payload_read_sized::<4>(ctx, v3399);
    let mut v3401: u64 = v3400 & (2098601728 as u64);
    (*s).v3402 = (*s)
        .v6
        .wrapping_add(18446744073709551248 as u64);
    let mut v3403: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3402);
    let mut v3404: u64 = v3403.wrapping_sub(v3401);
    let mut v3405: u64 = v3404 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3402, v3405);
    let mut v3407: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549112 as u64);
    let mut v3408: u64 = temari_payload_read_sized::<4>(ctx, v3407);
    let mut v3409: u64 = v3408 & (1970248878 as u64);
    (*s).v3410 = (*s)
        .v6
        .wrapping_add(18446744073709551072 as u64);
    let mut v3411: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3410);
    let mut v3412: u64 = v3411.wrapping_sub(v3409);
    let mut v3413: u64 = v3412 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3410, v3413);
    let mut v3415: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549120 as u64);
    let mut v3416: u64 = temari_payload_read_sized::<4>(ctx, v3415);
    let mut v3417: u64 = v3416 & (865201948 as u64);
    (*s).v3418 = (*s)
        .v6
        .wrapping_add(18446744073709550312 as u64);
    let mut v3419: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3418);
    let mut v3420: u64 = v3419.wrapping_sub(v3417);
    let mut v3421: u64 = v3420 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3418, v3421);
    let mut v3423: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549136 as u64);
    let mut v3424: u64 = temari_payload_read_sized::<4>(ctx, v3423);
    let mut v3425: u64 = v3424 & (3861904824 as u64);
    (*s).v3426 = (*s)
        .v6
        .wrapping_add(18446744073709550856 as u64);
    let mut v3427: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3426);
    let mut v3428: u64 = v3427.wrapping_sub(v3425);
    let mut v3429: u64 = v3428 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3426, v3429);
    let mut v3431: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549096 as u64);
    let mut v3432: u64 = temari_payload_read_sized::<4>(ctx, v3431);
    let mut v3433: u64 = v3432 & (3490025650 as u64);
    (*s).v3434 = (*s)
        .v6
        .wrapping_add(18446744073709550688 as u64);
    let mut v3435: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3434);
    let mut v3436: u64 = v3435.wrapping_sub(v3433);
    let mut v3437: u64 = v3436 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3434, v3437);
    let mut v3439: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549128 as u64);
    let mut v3440: u64 = temari_payload_read_sized::<4>(ctx, v3439);
    let mut v3441: u64 = v3440 & (200608962 as u64);
    (*s).v3442 = (*s)
        .v6
        .wrapping_add(18446744073709551272 as u64);
    let mut v3443: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3442);
    let mut v3444: u64 = v3443.wrapping_sub(v3441);
    let mut v3445: u64 = v3444 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3442, v3445);
    let mut v3447: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549280 as u64);
    let mut v3448: u64 = temari_payload_read_sized::<4>(ctx, v3447);
    let mut v3449: u64 = v3448 & (1057306956 as u64);
    (*s).v3450 = (*s)
        .v6
        .wrapping_add(18446744073709551536 as u64);
    let mut v3451: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3450);
    let mut v3452: u64 = v3451.wrapping_sub(v3449);
    let mut v3453: u64 = v3452 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3450, v3453);
    let mut v3455: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549240 as u64);
    let mut v3456: u64 = temari_payload_read_sized::<4>(ctx, v3455);
    let mut v3457: u64 = v3456 & (1668920356 as u64);
    (*s).v3458 = (*s)
        .v6
        .wrapping_add(18446744073709551192 as u64);
    let mut v3459: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3458);
    let mut v3460: u64 = v3459.wrapping_sub(v3457);
    let mut v3461: u64 = v3460 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3458, v3461);
    let mut v3463: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549384 as u64);
    let mut v3464: u64 = temari_payload_read_sized::<4>(ctx, v3463);
    let mut v3465: u64 = v3464 & (3485458504 as u64);
    (*s).v3466 = (*s)
        .v6
        .wrapping_add(18446744073709551520 as u64);
    let mut v3467: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3466);
    let mut v3468: u64 = v3467.wrapping_sub(v3465);
    let mut v3469: u64 = v3468 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3466, v3469);
    let mut v3471: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549440 as u64);
    let mut v3472: u64 = temari_payload_read_sized::<4>(ctx, v3471);
    let mut v3473: u64 = v3472 & (1252115952 as u64);
    (*s).v3474 = (*s)
        .v6
        .wrapping_add(18446744073709550680 as u64);
    let mut v3475: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3474);
    let mut v3476: u64 = v3475.wrapping_sub(v3473);
    let mut v3477: u64 = v3476 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3474, v3477);
    let mut v3479: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549456 as u64);
    let mut v3480: u64 = temari_payload_read_sized::<4>(ctx, v3479);
    let mut v3481: u64 = v3480 & (2017009350 as u64);
    (*s).v3482 = (*s)
        .v6
        .wrapping_add(18446744073709550656 as u64);
    let mut v3483: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3482);
    let mut v3484: u64 = v3483.wrapping_sub(v3481);
    let mut v3485: u64 = v3484 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3482, v3485);
    let mut v3487: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549264 as u64);
    let mut v3488: u64 = temari_payload_read_sized::<4>(ctx, v3487);
    let mut v3489: u64 = v3488 & (629441028 as u64);
    (*s).v3490 = (*s)
        .v6
        .wrapping_add(18446744073709550888 as u64);
    let mut v3491: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3490);
    let mut v3492: u64 = v3491.wrapping_sub(v3489);
    let mut v3493: u64 = v3492 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3490, v3493);
    let mut v3495: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549432 as u64);
    let mut v3496: u64 = temari_payload_read_sized::<4>(ctx, v3495);
    let mut v3497: u64 = v3496 & (186261338 as u64);
    (*s).v3498 = (*s)
        .v6
        .wrapping_add(18446744073709550776 as u64);
    let mut v3499: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3498);
    let mut v3500: u64 = v3499.wrapping_sub(v3497);
    let mut v3501: u64 = v3500 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3498, v3501);
    let mut v3503: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549424 as u64);
    let mut v3504: u64 = temari_payload_read_sized::<4>(ctx, v3503);
    let mut v3505: u64 = v3504 & (3189653418 as u64);
    (*s).v3506 = (*s)
        .v6
        .wrapping_add(18446744073709550792 as u64);
    let mut v3507: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3506);
    let mut v3508: u64 = v3507.wrapping_sub(v3505);
    let mut v3509: u64 = v3508 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3506, v3509);
    let mut v3511: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549368 as u64);
    let mut v3512: u64 = temari_payload_read_sized::<4>(ctx, v3511);
    let mut v3513: u64 = v3512 & (2664863990 as u64);
    (*s).v3514 = (*s)
        .v6
        .wrapping_add(18446744073709550800 as u64);
    let mut v3515: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3514);
    let mut v3516: u64 = v3515.wrapping_sub(v3513);
    let mut v3517: u64 = v3516 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3514, v3517);
    let mut v3519: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549360 as u64);
    let mut v3520: u64 = temari_payload_read_sized::<4>(ctx, v3519);
    let mut v3521: u64 = v3520 & (489798954 as u64);
    (*s).v3522 = (*s)
        .v6
        .wrapping_add(18446744073709551528 as u64);
    let mut v3523: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3522);
    let mut v3524: u64 = v3523.wrapping_sub(v3521);
    let mut v3525: u64 = v3524 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3522, v3525);
    let mut v3527: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549416 as u64);
    let mut v3528: u64 = temari_payload_read_sized::<4>(ctx, v3527);
    let mut v3529: u64 = v3528 & (1333092964 as u64);
    (*s).v3530 = (*s)
        .v6
        .wrapping_add(18446744073709550744 as u64);
    let mut v3531: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3530);
    let mut v3532: u64 = v3531.wrapping_sub(v3529);
    let mut v3533: u64 = v3532 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3530, v3533);
    let mut v3535: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549528 as u64);
    let mut v3536: u64 = temari_payload_read_sized::<4>(ctx, v3535);
    let mut v3537: u64 = v3536 & (1667099956 as u64);
    (*s).v3538 = (*s)
        .v6
        .wrapping_add(18446744073709550336 as u64);
    let mut v3539: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3538);
    let mut v3540: u64 = v3539.wrapping_sub(v3537);
    let mut v3541: u64 = v3540 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3538, v3541);
    let mut v3543: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549552 as u64);
    let mut v3544: u64 = temari_payload_read_sized::<4>(ctx, v3543);
    let mut v3545: u64 = v3544 & (2018217740 as u64);
    (*s).v3546 = (*s)
        .v6
        .wrapping_add(18446744073709550864 as u64);
    let mut v3547: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3546);
    let mut v3548: u64 = v3547.wrapping_sub(v3545);
    let mut v3549: u64 = v3548 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3546, v3549);
    let mut v3551: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549544 as u64);
    let mut v3552: u64 = temari_payload_read_sized::<4>(ctx, v3551);
    let mut v3553: u64 = v3552 & (373284078 as u64);
    (*s).v3554 = (*s)
        .v6
        .wrapping_add(18446744073709550952 as u64);
    let mut v3555: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3554);
    let mut v3556: u64 = v3555.wrapping_sub(v3553);
    let mut v3557: u64 = v3556 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3554, v3557);
    let mut v3559: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549520 as u64);
    let mut v3560: u64 = temari_payload_read_sized::<4>(ctx, v3559);
    let mut v3561: u64 = v3560 & (2327761794 as u64);
    (*s).v3562 = (*s)
        .v6
        .wrapping_add(18446744073709550512 as u64);
    let mut v3563: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3562);
    (*s).v3564 = (*s)
        .v6
        .wrapping_add(18446744073709549728 as u64);
    let mut v3565: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3564);
    let mut v3566: u64 = v3565 & (361054296 as u64);
    (*s).v3567 = (*s)
        .v6
        .wrapping_add(18446744073709550168 as u64);
    let mut v3568: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3567);
    let mut v3569: u64 = v3568.wrapping_sub(v3566);
    let mut v3570: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549352 as u64);
    let mut v3571: u64 = temari_payload_read_sized::<4>(ctx, v3570);
    let mut v3572: u64 = v3571 & (1934248770 as u64);
    (*s).v3573 = (*s)
        .v6
        .wrapping_add(18446744073709550992 as u64);
    let mut v3574: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3573);
    let mut v3575: u64 = v3574.wrapping_sub(v3572);
    let mut v3576: u64 = v3575 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3573, v3576);
    let mut v3578: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549344 as u64);
    let mut v3579: u64 = temari_payload_read_sized::<4>(ctx, v3578);
    let mut v3580: u64 = v3579 & (837512958 as u64);
    (*s).v3581 = (*s)
        .v6
        .wrapping_add(18446744073709551368 as u64);
    let mut v3582: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3581);
    let mut v3583: u64 = v3582.wrapping_sub(v3580);
    let mut v3584: u64 = v3583 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3581, v3584);
    let mut v3586: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549336 as u64);
    let mut v3587: u64 = temari_payload_read_sized::<4>(ctx, v3586);
    let mut v3588: u64 = v3587 & (1319532374 as u64);
    (*s).v3589 = (*s)
        .v6
        .wrapping_add(18446744073709550304 as u64);
    let mut v3590: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3589);
    let mut v3591: u64 = v3590.wrapping_sub(v3588);
    let mut v3592: u64 = v3591 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3589, v3592);
    let mut v3594: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549312 as u64);
    let mut v3595: u64 = temari_payload_read_sized::<4>(ctx, v3594);
    let mut v3596: u64 = v3595 & (2385395764 as u64);
    (*s).v3597 = (*s)
        .v6
        .wrapping_add(18446744073709550968 as u64);
    let mut v3598: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3597);
    let mut v3599: u64 = v3598.wrapping_sub(v3596);
    let mut v3600: u64 = v3599 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3597, v3600);
    let mut v3602: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549304 as u64);
    let mut v3603: u64 = temari_payload_read_sized::<4>(ctx, v3602);
    let mut v3604: u64 = v3603 & (774625414 as u64);
    (*s).v3605 = (*s)
        .v6
        .wrapping_add(18446744073709551256 as u64);
    let mut v3606: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3605);
    let mut v3607: u64 = v3606.wrapping_sub(v3604);
    let mut v3608: u64 = v3607 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3605, v3608);
    let mut v3610: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549296 as u64);
    let mut v3611: u64 = temari_payload_read_sized::<4>(ctx, v3610);
    let mut v3612: u64 = v3611 & (1458325276 as u64);
    (*s).v3613 = (*s)
        .v6
        .wrapping_add(18446744073709550672 as u64);
    let mut v3614: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3613);
    let mut v3615: u64 = v3614.wrapping_sub(v3612);
    let mut v3616: u64 = v3615 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3613, v3616);
    let mut v3618: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549408 as u64);
    let mut v3619: u64 = temari_payload_read_sized::<4>(ctx, v3618);
    let mut v3620: u64 = v3619 & (4051183334 as u64);
    (*s).v3621 = (*s)
        .v6
        .wrapping_add(18446744073709550328 as u64);
    let mut v3622: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3621);
    let mut v3623: u64 = v3622.wrapping_sub(v3620);
    let mut v3624: u64 = v3623 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3621, v3624);
    let mut v3626: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549288 as u64);
    let mut v3627: u64 = temari_payload_read_sized::<4>(ctx, v3626);
    let mut v3628: u64 = v3627 & (83770508 as u64);
    (*s).v3629 = (*s)
        .v6
        .wrapping_add(18446744073709550488 as u64);
    let mut v3630: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3629);
    let mut v3631: u64 = v3630.wrapping_sub(v3628);
    let mut v3632: u64 = v3631 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3629, v3632);
    let mut v3634: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549400 as u64);
    let mut v3635: u64 = temari_payload_read_sized::<4>(ctx, v3634);
    let mut v3636: u64 = v3635 & (3515308618 as u64);
    (*s).v3637 = (*s)
        .v6
        .wrapping_add(18446744073709550376 as u64);
    let mut v3638: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3637);
    let mut v3639: u64 = v3638.wrapping_sub(v3636);
    let mut v3640: u64 = v3639 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3637, v3640);
    let mut v3642: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549472 as u64);
    let mut v3643: u64 = temari_payload_read_sized::<4>(ctx, v3642);
    let mut v3644: u64 = v3643 & (3434399702 as u64);
    (*s).v3645 = (*s)
        .v6
        .wrapping_add(18446744073709550824 as u64);
    let mut v3646: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3645);
    let mut v3647: u64 = v3646.wrapping_sub(v3644);
    let mut v3648: u64 = v3647 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3645, v3648);
    let mut v3650: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549392 as u64);
    let mut v3651: u64 = temari_payload_read_sized::<4>(ctx, v3650);
    let mut v3652: u64 = v3651 & (3430213374 as u64);
    (*s).v3653 = (*s)
        .v6
        .wrapping_add(18446744073709550704 as u64);
    let mut v3654: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3653);
    let mut v3655: u64 = v3654.wrapping_sub(v3652);
    let mut v3656: u64 = v3655 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3653, v3656);
    let mut v3658: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549448 as u64);
    let mut v3659: u64 = temari_payload_read_sized::<4>(ctx, v3658);
    let mut v3660: u64 = v3659 & (989630370 as u64);
    (*s).v3661 = (*s)
        .v6
        .wrapping_add(18446744073709550664 as u64);
    let mut v3662: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3661);
    let mut v3663: u64 = v3662.wrapping_sub(v3660);
    let mut v3664: u64 = v3663 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3661, v3664);
    let mut v3666: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549496 as u64);
    let mut v3667: u64 = temari_payload_read_sized::<4>(ctx, v3666);
    let mut v3668: u64 = v3667 & (174755316 as u64);
    (*s).v3669 = (*s)
        .v6
        .wrapping_add(18446744073709550600 as u64);
    let mut v3670: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3669);
    let mut v3671: u64 = v3670.wrapping_sub(v3668);
    let mut v3672: u64 = v3671 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3669, v3672);
    (*s).v3674 = (*s)
        .v6
        .wrapping_add(18446744073709549576 as u64);
    let mut v3675: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3674);
    let mut v3676: u64 = v3675 & (3008225446 as u64);
    (*s).v3677 = (*s)
        .v6
        .wrapping_add(18446744073709550544 as u64);
    let mut v3678: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3677);
    let mut v3679: u64 = v3678.wrapping_sub(v3676);
    let mut v3680: u64 = v3679 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3677, v3680);
    (*s).v3682 = (*s)
        .v6
        .wrapping_add(18446744073709549584 as u64);
    let mut v3683: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3682);
    let mut v3684: u64 = v3683 & (62044420 as u64);
    (*s).v3685 = (*s)
        .v6
        .wrapping_add(18446744073709550896 as u64);
    let mut v3686: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3685);
    let mut v3687: u64 = v3686.wrapping_sub(v3684);
    let mut v3688: u64 = v3687 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3685, v3688);
    (*s).v3690 = (*s)
        .v6
        .wrapping_add(18446744073709549632 as u64);
    let mut v3691: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3690);
    let mut v3692: u64 = v3691 & (3114952266 as u64);
    (*s).v3693 = (*s)
        .v6
        .wrapping_add(18446744073709550976 as u64);
    let mut v3694: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3693);
    let mut v3695: u64 = v3694.wrapping_sub(v3692);
    let mut v3696: u64 = v3695 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3693, v3696);
    (*s).v3698 = (*s)
        .v6
        .wrapping_add(18446744073709549616 as u64);
    let mut v3699: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3698);
    let mut v3700: u64 = v3699 & (49301522 as u64);
    (*s).v3701 = (*s)
        .v6
        .wrapping_add(18446744073709551000 as u64);
    let mut v3702: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3701);
    let mut v3703: u64 = v3702.wrapping_sub(v3700);
    let mut v3704: u64 = v3703 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3701, v3704);
    (*s).v3706 = (*s)
        .v6
        .wrapping_add(18446744073709549648 as u64);
    let mut v3707: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3706);
    let mut v3708: u64 = v3707 & (2027722852 as u64);
    (*s).v3709 = (*s)
        .v6
        .wrapping_add(18446744073709550936 as u64);
    let mut v3710: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3709);
    let mut v3711: u64 = v3710.wrapping_sub(v3708);
    let mut v3712: u64 = v3711 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3709, v3712);
    (*s).v3714 = (*s)
        .v6
        .wrapping_add(18446744073709549656 as u64);
    let mut v3715: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3714);
    let mut v3716: u64 = v3715 & (2039599778 as u64);
    (*s).v3717 = (*s)
        .v6
        .wrapping_add(18446744073709550616 as u64);
    let mut v3718: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3717);
    let mut v3719: u64 = v3718.wrapping_sub(v3716);
    let mut v3720: u64 = v3719 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3717, v3720);
    (*s).v3722 = (*s)
        .v6
        .wrapping_add(18446744073709549672 as u64);
    let mut v3723: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3722);
    let mut v3724: u64 = v3723 & (497393952 as u64);
    (*s).v3725 = (*s)
        .v6
        .wrapping_add(18446744073709550960 as u64);
    let mut v3726: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3725);
    let mut v3727: u64 = v3726.wrapping_sub(v3724);
    let mut v3728: u64 = v3727 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3725, v3728);
    (*s).v3730 = (*s)
        .v6
        .wrapping_add(18446744073709549664 as u64);
    let mut v3731: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3730);
    let mut v3732: u64 = v3731 & (2284404814 as u64);
    (*s).v3733 = (*s)
        .v6
        .wrapping_add(18446744073709550368 as u64);
    let mut v3734: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3733);
    (*s).v3735 = (*s)
        .v6
        .wrapping_add(18446744073709549824 as u64);
    let mut v3736: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3735);
    let mut v3737: u64 = v3736 & (3622488734 as u64);
    (*s).v3738 = (*s)
        .v6
        .wrapping_add(18446744073709550040 as u64);
    let mut v3739: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3738);
    let mut v3740: u64 = v3739.wrapping_sub(v3737);
    (*s).v3741 = (*s)
        .v6
        .wrapping_add(18446744073709549688 as u64);
    let mut v3742: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3741);
    let mut v3743: u64 = v3742 & (4206671378 as u64);
    (*s).v3744 = (*s)
        .v6
        .wrapping_add(18446744073709551024 as u64);
    let mut v3745: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3744);
    let mut v3746: u64 = v3745.wrapping_sub(v3743);
    let mut v3747: u64 = v3746 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3744, v3747);
    (*s).v3749 = (*s)
        .v6
        .wrapping_add(18446744073709549720 as u64);
    let mut v3750: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3749);
    let mut v3751: u64 = v3750 & (4191523474 as u64);
    (*s).v3752 = (*s)
        .v6
        .wrapping_add(18446744073709551056 as u64);
    let mut v3753: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3752);
    let mut v3754: u64 = v3753.wrapping_sub(v3751);
    let mut v3755: u64 = v3754 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3752, v3755);
    (*s).v3757 = (*s)
        .v6
        .wrapping_add(18446744073709549704 as u64);
    let mut v3758: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3757);
    let mut v3759: u64 = v3758 & (2376635632 as u64);
    (*s).v3760 = (*s)
        .v6
        .wrapping_add(18446744073709551280 as u64);
    let mut v3761: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3760);
    let mut v3762: u64 = v3761.wrapping_sub(v3759);
    let mut v3763: u64 = v3762 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3760, v3763);
    (*s).v3765 = (*s)
        .v6
        .wrapping_add(18446744073709549760 as u64);
    let mut v3766: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3765);
    let mut v3767: u64 = v3766 & (2534432284 as u64);
    (*s).v3768 = (*s)
        .v6
        .wrapping_add(18446744073709551080 as u64);
    let mut v3769: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3768);
    let mut v3770: u64 = v3769.wrapping_sub(v3767);
    let mut v3771: u64 = v3770 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3768, v3771);
    (*s).v3773 = (*s)
        .v6
        .wrapping_add(18446744073709549696 as u64);
    let mut v3774: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3773);
    let mut v3775: u64 = v3774 & (105304264 as u64);
    (*s).v3776 = (*s)
        .v6
        .wrapping_add(18446744073709550696 as u64);
    let mut v3777: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3776);
    let mut v3778: u64 = v3777.wrapping_sub(v3775);
    let mut v3779: u64 = v3778 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3776, v3779);
    (*s).v3781 = (*s)
        .v6
        .wrapping_add(18446744073709549840 as u64);
    let mut v3782: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3781);
    let mut v3783: u64 = v3782 & (700446144 as u64);
    (*s).v3784 = (*s)
        .v6
        .wrapping_add(18446744073709550648 as u64);
    let mut v3785: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3784);
    let mut v3786: u64 = v3785.wrapping_sub(v3783);
    let mut v3787: u64 = v3786 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3784, v3787);
    (*s).v3789 = (*s)
        .v6
        .wrapping_add(18446744073709549712 as u64);
    let mut v3790: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3789);
    let mut v3791: u64 = v3790 & (2740420888 as u64);
    (*s).v3792 = (*s)
        .v6
        .wrapping_add(18446744073709551016 as u64);
    let mut v3793: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3792);
    let mut v3794: u64 = v3793.wrapping_sub(v3791);
    let mut v3795: u64 = v3794 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3792, v3795);
    (*s).v3797 = (*s)
        .v6
        .wrapping_add(18446744073709551352 as u64);
    let mut v3798: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3797);
    let mut v3799: u64 = v3798 & (3337369196 as u64);
    (*s).v3800 = (*s)
        .v6
        .wrapping_add(18446744073709550296 as u64);
    let mut v3801: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3800);
    let mut v3802: u64 = v3801.wrapping_sub(v3799);
    (*s).v3803 = (*s)
        .v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v3804: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3803);
    let mut v3805: u64 = v3802 ^ v3804;
    let mut v3806: u64 = v3805 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3800, v3806);
    let mut v3808: u64 = v3563.wrapping_sub(v3561);
    let mut v3809: u64 = v3808
        .wrapping_add(1163880897 as u64);
    let mut v3810: u64 = v3569 ^ v3809;
    let mut v3811: u64 = v3810 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3562, v3811);
    let mut v3813: u64 = v3734.wrapping_sub(v3732);
    let mut v3814: u64 = v3813
        .wrapping_add(1142202407 as u64);
    let mut v3815: u64 = v3740 ^ v3814;
    let mut v3816: u64 = v3815 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3733, v3816);
    let mut v3818: u64 = temari_payload_read_sized::<8>(ctx, (*s).v115);
    let mut v3819: u64 = v3818 ^ (1006598909 as u64);
    let mut v3820: u64 = temari_payload_read_sized::<8>(ctx, (*s).v132);
    let mut v3821: u64 = v3820 ^ (4147628479 as u64);
    let mut v3822: u64 = v3821.wrapping_add(v3819);
    let mut v3823: u64 = temari_payload_read_sized::<8>(ctx, (*s).v140);
    let mut v3824: u64 = v3823 << 1 as u64;
    let mut v3825: u64 = v3824 & (3311545630 as u64);
    let mut v3826: u64 = v3823
        .wrapping_add(1655772815 as u64);
    let mut v3827: u64 = v3826.wrapping_sub(v3825);
    let mut v3828: u64 = v3820 << 1 as u64;
    let mut v3829: u64 = v3828 & (4000289662 as u64);
    let mut v3830: u64 = v3818 << 1 as u64;
    let mut v3831: u64 = v3830 & (2013197818 as u64);
    let mut v3832: u64 = v3822.wrapping_add(v3831);
    let mut v3833: u64 = v3832.wrapping_add(v3829);
    let mut v3834: u64 = v3833 << 1 as u64;
    let mut v3835: u64 = v3834
        .wrapping_add(2576447112 as u64);
    let mut v3836: u64 = v3835 & (3032466014 as u64);
    let mut v3837: u64 = v3833.wrapping_sub(v3836);
    let mut v3838: u64 = v3837 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2076, v3838);
    let mut v3840: u64 = temari_payload_read_sized::<8>(ctx, (*s).v134);
    let mut v3841: u32 = v3840 as u32;
    let mut v3842: u32 = v3841 << 1 as u64;
    let mut v3843: u32 = v3842 & 2705183806u32;
    let mut v3844: u32 = v3841.wrapping_add(1352591903u32);
    (*s).v3845 = v3844.wrapping_sub(v3843);
    let mut v3846: u64 = temari_payload_read_sized::<8>(ctx, (*s).v285);
    let mut v3847: u64 = v3846 << 1 as u64;
    let mut v3848: u64 = v3847 & (3170570348 as u64);
    let mut v3849: u64 = v3846
        .wrapping_add(1585285174 as u64);
    let mut v3850: u64 = v3849.wrapping_sub(v3848);
    let mut v3851: u64 = v3850 ^ (1585285174 as u64);
    let mut v3852: u64 = v3827 ^ (1655772815 as u64);
    let mut v3853: u64 = v3851 | v3852;
    let mut v3854: u64 = v3853 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v63, v3854);
    let mut v3856: u64 = temari_payload_read_sized::<8>(ctx, (*s).v294);
    let mut v3857: u32 = v3856 as u32;
    let mut v3858: u32 = v3857 << 1 as u64;
    let mut v3859: u32 = v3858 & 2998250562u32;
    let mut v3860: u32 = v3857.wrapping_add(1499125281u32);
    (*s).v3861 = v3860.wrapping_sub(v3859);
    (*s).v3862 = (*s)
        .v6
        .wrapping_add(18446744073709551312 as u64);
    let mut v3863: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3862);
    (*s).v3864 = v3863 as u32;
    let mut v3865: u64 = temari_payload_read_sized::<8>(ctx, (*s).v169);
    let mut v3866: u64 = v3865 << 1 as u64;
    let mut v3867: u64 = v3866 & (2356602728 as u64);
    let mut v3868: u64 = v3865
        .wrapping_add(1178301364 as u64);
    let mut v3869: u64 = v3868.wrapping_sub(v3867);
    let mut v3870: u64 = temari_payload_read_sized::<8>(ctx, (*s).v364);
    let mut v3871: u64 = v3870 << 1 as u64;
    let mut v3872: u64 = v3871 & (1006323138 as u64);
    let mut v3873: u64 = v3870
        .wrapping_add(503161569 as u64);
    let mut v3874: u64 = v3873.wrapping_sub(v3872);
    (*s).v3875 = (*s)
        .v6
        .wrapping_add(18446744073709549992 as u64);
    let mut v3876: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3875);
    (*s).v3877 = v3876 as u32;
    let mut v3878: u64 = v3869 ^ v3874;
    let mut v3879: u64 = v3878 ^ v3876;
    let mut v3880: u64 = v3879 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v432, v3880);
    let mut v3882: u64 = temari_payload_read_sized::<8>(ctx, (*s).v57);
    let mut v3883: u32 = v3882 as u32;
    let mut v3884: u32 = v3883 << 1 as u64;
    let mut v3885: u32 = v3884 & 658612366u32;
    let mut v3886: u32 = v3883.wrapping_add(329306183u32);
    let mut v3887: u32 = v3886.wrapping_sub(v3885);
    let mut v3888: u64 = temari_payload_read_sized::<8>(ctx, (*s).v395);
    let mut v3889: u32 = v3888 as u32;
    let mut v3890: u32 = v3889 << 1 as u64;
    let mut v3891: u32 = v3890 & 1654494322u32;
    let mut v3892: u32 = v3889.wrapping_add(827247161u32);
    let mut v3893: u32 = v3892.wrapping_sub(v3891);
    let mut v3894: u32 = v3893 ^ 827247161u32;
    let mut v3895: u32 = v3887 ^ 329306183u32;
    let mut v3896: u32 = v3894 | v3895;
    let mut v3897: u32 = v3896 << 1 as u64;
    let mut v3898: u32 = v3897 & 854019798u32;
    let mut v3899: u32 = v3896.wrapping_add(427009899u32);
    let mut v3900: u32 = v3899.wrapping_sub(v3898);
    let mut v3901: u64 = v3900 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v172, v3901);
    let mut v3903: u64 = temari_payload_read_sized::<8>(ctx, (*s).v26);
    let mut v3904: u64 = v3903 << 1 as u64;
    let mut v3905: u64 = v3904 & (2283278446 as u64);
    let mut v3906: u64 = v3903
        .wrapping_add(1141639223 as u64);
    let mut v3907: u64 = v3906.wrapping_sub(v3905);
    let mut v3908: u64 = temari_payload_read_sized::<8>(ctx, (*s).v430);
    let mut v3909: u64 = v3908 << 1 as u64;
    let mut v3910: u64 = v3909 & (1266825650 as u64);
    let mut v3911: u64 = v3908
        .wrapping_add(633412825 as u64);
    let mut v3912: u64 = v3911.wrapping_sub(v3910);
    let mut v3913: u64 = v3912 ^ (633412825 as u64);
    let mut v3914: u64 = v3907 ^ (1141639223 as u64);
    let mut v3915: u64 = v3913 | v3914;
    let mut v3916: u64 = v3915 << 1 as u64;
    let mut v3917: u64 = v3916 & (83792928 as u64);
    let mut v3918: u64 = v3915.wrapping_sub(v3917);
    let mut v3919: u32 = v3918 as u32;
    (*s).v3920 = v3919.wrapping_add(41896464u32);
    let mut v3921: u64 = temari_payload_read_sized::<8>(ctx, (*s).v50);
    let mut v3922: u32 = v3921 as u32;
    let mut v3923: u32 = v3922 << 1 as u64;
    let mut v3924: u32 = v3923 & 212734298u32;
    let mut v3925: u32 = v3922.wrapping_add(106367149u32);
    let mut v3926: u32 = v3925.wrapping_sub(v3924);
    let mut v3927: u64 = temari_payload_read_sized::<8>(ctx, (*s).v136);
    let mut v3928: u32 = v3927 as u32;
    let mut v3929: u32 = v3928 << 1 as u64;
    let mut v3930: u32 = v3929 & 1944744454u32;
    let mut v3931: u32 = v3928.wrapping_add(972372227u32);
    let mut v3932: u32 = v3931.wrapping_sub(v3930);
    let mut v3933: u32 = v3932 ^ 972372227u32;
    let mut v3934: u32 = v3926 ^ 106367149u32;
    let mut v3935: u32 = v3933 | v3934;
    let mut v3936: u32 = v3935 << 1 as u64;
    let mut v3937: u32 = v3936 & 3060542876u32;
    let mut v3938: u32 = v3935.wrapping_add(1530271438u32);
    let mut v3939: u32 = v3938.wrapping_sub(v3937);
    let mut v3940: u64 = v3939 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v26, v3940);
    let mut v3942: u64 = temari_payload_read_sized::<8>(ctx, (*s).v142);
    let mut v3943: u32 = v3942 as u32;
    let mut v3944: u32 = v3943 << 1 as u64;
    let mut v3945: u32 = v3944 & 3621988206u32;
    let mut v3946: u32 = v3943.wrapping_add(1810994103u32);
    let mut v3947: u32 = v3946.wrapping_sub(v3945);
    let mut v3948: u64 = temari_payload_read_sized::<8>(ctx, (*s).v149);
    let mut v3949: u32 = v3948 as u32;
    let mut v3950: u32 = v3949 << 1 as u64;
    let mut v3951: u32 = v3950 & 103046346u32;
    let mut v3952: u32 = v3949.wrapping_add(51523173u32);
    let mut v3953: u32 = v3952.wrapping_sub(v3951);
    let mut v3954: u32 = v3953 ^ 51523173u32;
    let mut v3955: u32 = v3947 ^ 1810994103u32;
    let mut v3956: u32 = v3954 | v3955;
    let mut v3957: u32 = v3956 << 1 as u64;
    let mut v3958: u32 = v3957 & 3117315262u32;
    let mut v3959: u32 = v3956.wrapping_add(1558657631u32);
    let mut v3960: u32 = v3959.wrapping_sub(v3958);
    let mut v3961: u64 = v3960 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v40, v3961);
    let mut v3963: u64 = temari_payload_read_sized::<8>(ctx, (*s).v188);
    let mut v3964: u64 = v3963 << 1 as u64;
    let mut v3965: u64 = v3964 & (381525998 as u64);
    let mut v3966: u64 = v3963
        .wrapping_add(190762999 as u64);
    let mut v3967: u64 = v3966.wrapping_sub(v3965);
    let mut v3968: u64 = temari_payload_read_sized::<8>(ctx, (*s).v157);
    let mut v3969: u64 = v3968 << 1 as u64;
    let mut v3970: u64 = v3969 & (2943609680 as u64);
    let mut v3971: u64 = v3968
        .wrapping_add(1471804840 as u64);
    let mut v3972: u64 = v3971.wrapping_sub(v3970);
    let mut v3973: u64 = v3972 ^ v3967;
    let mut v3974: u64 = v3973 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v59, v3974);
    let mut v3976: u64 = temari_payload_read_sized::<8>(ctx, (*s).v61);
    let mut v3977: u32 = v3976 as u32;
    let mut v3978: u32 = v3977 << 1 as u64;
    let mut v3979: u32 = v3978 & 4134089146u32;
    let mut v3980: u32 = v3977.wrapping_add(2067044573u32);
    let mut v3981: u32 = v3980.wrapping_sub(v3979);
    let mut v3982: u64 = temari_payload_read_sized::<8>(ctx, (*s).v21);
    let mut v3983: u32 = v3982 as u32;
    let mut v3984: u32 = v3983 << 1 as u64;
    let mut v3985: u32 = v3984 & 644682188u32;
    let mut v3986: u32 = v3983.wrapping_add(322341094u32);
    let mut v3987: u32 = v3986.wrapping_sub(v3985);
    let mut v3988: u32 = v3987 ^ 322341094u32;
    let mut v3989: u32 = v3981 ^ 2067044573u32;
    let mut v3990: u32 = v3988 | v3989;
    let mut v3991: u32 = v3990 << 1 as u64;
    let mut v3992: u32 = v3991 & 3117315262u32;
    let mut v3993: u32 = v3990.wrapping_add(1558657631u32);
    let mut v3994: u32 = v3993.wrapping_sub(v3992);
    let mut v3995: u64 = v3994 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1594, v3995);
    let mut v3997: u64 = temari_payload_read_sized::<8>(ctx, (*s).v202);
    let mut v3998: u32 = v3997 as u32;
    let mut v3999: u32 = v3998 << 1 as u64;
    let mut v4000: u32 = v3999 & 533480630u32;
    let mut v4001: u32 = v3998.wrapping_add(266740315u32);
    let mut v4002: u32 = v4001.wrapping_sub(v4000);
    let mut v4003: u64 = temari_payload_read_sized::<8>(ctx, (*s).v588);
    let mut v4004: u32 = v4003 as u32;
    let mut v4005: u32 = v4004 << 1 as u64;
    let mut v4006: u32 = v4005 & 4274834358u32;
    let mut v4007: u32 = v4004.wrapping_add(2137417179u32);
    let mut v4008: u32 = v4007.wrapping_sub(v4006);
    let mut v4009: u32 = v4008 ^ 2137417179u32;
    let mut v4010: u32 = v4002 ^ 266740315u32;
    let mut v4011: u32 = v4009 | v4010;
    let mut v4012: u32 = v4011 << 1 as u64;
    let mut v4013: u32 = v4012 & 3117315262u32;
    let mut v4014: u32 = v4011.wrapping_add(1558657631u32);
    let mut v4015: u32 = v4014.wrapping_sub(v4013);
    let mut v4016: u64 = v4015 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v180, v4016);
    let mut v4018: u64 = temari_payload_read_sized::<8>(ctx, (*s).v30);
    let mut v4019: u64 = v4018 << 1 as u64;
    let mut v4020: u64 = v4019 & (2315039294 as u64);
    let mut v4021: u64 = v4018
        .wrapping_add(1157519647 as u64);
    let mut v4022: u64 = v4021.wrapping_sub(v4020);
    let mut v4023: u64 = temari_payload_read_sized::<8>(ctx, (*s).v619);
    let mut v4024: u64 = v4023 << 1 as u64;
    let mut v4025: u64 = v4024 & (1889037868 as u64);
    let mut v4026: u64 = v4023
        .wrapping_add(944518934 as u64);
    let mut v4027: u64 = v4026.wrapping_sub(v4025);
    let mut v4028: u64 = v4027 ^ v4022;
    let mut v4029: u64 = v4028 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v38, v4029);
    let mut v4031: u64 = temari_payload_read_sized::<8>(ctx, (*s).v653);
    let mut v4032: u64 = v4031 ^ (2644443005 as u64);
    let mut v4033: u64 = v4031 << 1 as u64;
    let mut v4034: u64 = v4033 & (993918714 as u64);
    let mut v4035: u64 = v4034.wrapping_add(v4032);
    let mut v4036: u64 = temari_payload_read_sized::<8>(ctx, (*s).v641);
    let mut v4037: u64 = v4036 ^ (4288445308 as u64);
    let mut v4038: u64 = v4035.wrapping_add(v4037);
    let mut v4039: u64 = v4036 << 1 as u64;
    let mut v4040: u64 = v4039 & (4281923320 as u64);
    let mut v4041: u64 = v4038.wrapping_add(v4040);
    let mut v4042: u64 = v4041 << 1 as u64;
    let mut v4043: u64 = v4042
        .wrapping_add(1166608910 as u64);
    let mut v4044: u64 = v4043 & (2080134522 as u64);
    let mut v4045: u64 = v4041.wrapping_sub(v4044);
    let mut v4046: u64 = v4045 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1627, v4046);
    let mut v4048: u64 = temari_payload_read_sized::<8>(ctx, (*s).v184);
    let mut v4049: u64 = v4048 << 1 as u64;
    let mut v4050: u64 = v4049 & (4272618264 as u64);
    let mut v4051: u64 = v4048
        .wrapping_add(2136309132 as u64);
    let mut v4052: u64 = v4051.wrapping_sub(v4050);
    let mut v4053: u64 = temari_payload_read_sized::<8>(ctx, (*s).v684);
    let mut v4054: u64 = v4053 << 1 as u64;
    let mut v4055: u64 = v4054 & (2237050466 as u64);
    let mut v4056: u64 = v4053
        .wrapping_add(1118525233 as u64);
    let mut v4057: u64 = v4056.wrapping_sub(v4055);
    let mut v4058: u64 = v4057 ^ v4052;
    let mut v4059: u64 = v4058 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2691, v4059);
    let mut v4061: u64 = temari_payload_read_sized::<8>(ctx, (*s).v715);
    let mut v4062: u64 = v4061 ^ (2142805437 as u64);
    let mut v4063: u64 = v4061 << 1 as u64;
    let mut v4064: u64 = v4063 & (4285610874 as u64);
    let mut v4065: u64 = v4064.wrapping_add(v4062);
    let mut v4066: u64 = temari_payload_read_sized::<8>(ctx, (*s).v28);
    let mut v4067: u64 = v4066 ^ (3220172706 as u64);
    let mut v4068: u64 = v4065.wrapping_add(v4067);
    let mut v4069: u64 = v4066 << 1 as u64;
    let mut v4070: u64 = v4069 & (2145378116 as u64);
    let mut v4071: u64 = v4068.wrapping_add(v4070);
    let mut v4072: u64 = v4071 << 1 as u64;
    let mut v4073: u64 = v4072
        .wrapping_add(11461954 as u64);
    let mut v4074: u64 = v4073 & (2080134522 as u64);
    let mut v4075: u64 = v4071.wrapping_sub(v4074);
    let mut v4076: u64 = v4075 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v19, v4076);
    let mut v4078: u64 = temari_payload_read_sized::<8>(ctx, (*s).v174);
    let mut v4079: u32 = v4078 as u32;
    let mut v4080: u32 = v4079 << 1 as u64;
    let mut v4081: u32 = v4080 & 2535365274u32;
    let mut v4082: u32 = v4079.wrapping_add(1267682637u32);
    let mut v4083: u32 = v4082.wrapping_sub(v4081);
    let mut v4084: u64 = temari_payload_read_sized::<8>(ctx, (*s).v746);
    let mut v4085: u32 = v4084 as u32;
    let mut v4086: u32 = v4085 << 1 as u64;
    let mut v4087: u32 = v4086 & 1671182710u32;
    let mut v4088: u32 = v4085.wrapping_add(835591355u32);
    let mut v4089: u32 = v4088.wrapping_sub(v4087);
    let mut v4090: u32 = v4089 ^ 835591355u32;
    let mut v4091: u32 = v4083 ^ 1267682637u32;
    let mut v4092: u32 = v4090 | v4091;
    let mut v4093: u32 = v4092 << 1 as u64;
    let mut v4094: u32 = v4093 & 2829839330u32;
    let mut v4095: u32 = v4092.wrapping_add(1414919665u32);
    let mut v4096: u32 = v4095.wrapping_sub(v4094);
    let mut v4097: u64 = v4096 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v182, v4097);
    let mut v4099: u64 = temari_payload_read_sized::<8>(ctx, (*s).v66);
    let mut v4100: u32 = v4099 as u32;
    let mut v4101: u32 = v4100 << 1 as u64;
    let mut v4102: u32 = v4101 & 796316856u32;
    let mut v4103: u32 = v4100.wrapping_add(398158428u32);
    let mut v4104: u32 = v4103.wrapping_sub(v4102);
    let mut v4105: u64 = temari_payload_read_sized::<8>(ctx, (*s).v777);
    let mut v4106: u32 = v4105 as u32;
    let mut v4107: u32 = v4106 << 1 as u64;
    let mut v4108: u32 = v4107 & 3252611580u32;
    let mut v4109: u32 = v4106.wrapping_add(1626305790u32);
    let mut v4110: u32 = v4109.wrapping_sub(v4108);
    let mut v4111: u32 = v4110 ^ 1626305790u32;
    let mut v4112: u32 = v4104 ^ 398158428u32;
    let mut v4113: u32 = v4111 | v4112;
    let mut v4114: u32 = v4113 << 1 as u64;
    let mut v4115: u32 = v4114 & 2829839330u32;
    let mut v4116: u32 = v4113.wrapping_add(1414919665u32);
    let mut v4117: u32 = v4116.wrapping_sub(v4115);
    let mut v4118: u64 = v4117 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v176, v4118);
    let mut v4120: u64 = temari_payload_read_sized::<8>(ctx, (*s).v32);
    let mut v4121: u32 = v4120 as u32;
    let mut v4122: u32 = v4121 << 1 as u64;
    let mut v4123: u32 = v4122 & 3233743962u32;
    let mut v4124: u32 = v4121.wrapping_add(1616871981u32);
    let mut v4125: u32 = v4124.wrapping_sub(v4123);
    let mut v4126: u64 = temari_payload_read_sized::<8>(ctx, (*s).v808);
    let mut v4127: u32 = v4126 as u32;
    let mut v4128: u32 = v4127 << 1 as u64;
    let mut v4129: u32 = v4128 & 2755439678u32;
    let mut v4130: u32 = v4127.wrapping_add(1377719839u32);
    let mut v4131: u32 = v4130.wrapping_sub(v4129);
    let mut v4132: u32 = v4131 ^ 1377719839u32;
    let mut v4133: u32 = v4125 ^ 1616871981u32;
    let mut v4134: u32 = v4132 | v4133;
    let mut v4135: u32 = v4134 << 1 as u64;
    let mut v4136: u32 = v4135 & 2829839330u32;
    let mut v4137: u32 = v4134.wrapping_add(1414919665u32);
    let mut v4138: u32 = v4137.wrapping_sub(v4136);
    let mut v4139: u64 = v4138 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v2754, v4139);
    let mut v4141: u64 = temari_payload_read_sized::<8>(ctx, (*s).v200);
    let mut v4142: u64 = v4141 << 1 as u64;
    let mut v4143: u64 = v4142 & (668490636 as u64);
    let mut v4144: u64 = v4141
        .wrapping_add(334245318 as u64);
    let mut v4145: u64 = v4144.wrapping_sub(v4143);
    let mut v4146: u64 = temari_payload_read_sized::<8>(ctx, (*s).v839);
    let mut v4147: u64 = v4146 << 1 as u64;
    let mut v4148: u64 = v4147 & (2406723694 as u64);
    let mut v4149: u64 = v4146
        .wrapping_add(1203361847 as u64);
    let mut v4150: u64 = v4149.wrapping_sub(v4148);
    let mut v4151: u64 = v4150 ^ v4145;
    let mut v4152: u64 = v4151 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v967, v4152);
    let mut v4154: u64 = temari_payload_read_sized::<8>(ctx, (*s).v46);
    let mut v4155: u32 = v4154 as u32;
    let mut v4156: u32 = v4155 << 1 as u64;
    let mut v4157: u32 = v4156 & 813425746u32;
    let mut v4158: u32 = v4155.wrapping_add(406712873u32);
    let mut v4159: u32 = v4158.wrapping_sub(v4157);
    let mut v4160: u64 = temari_payload_read_sized::<8>(ctx, (*s).v870);
    let mut v4161: u32 = v4160 as u32;
    let mut v4162: u32 = v4161 << 1 as u64;
    let mut v4163: u32 = v4162 & 3652034742u32;
    let mut v4164: u32 = v4161.wrapping_add(1826017371u32);
    let mut v4165: u32 = v4164.wrapping_sub(v4163);
    let mut v4166: u32 = v4159 ^ 406712873u32;
    let mut v4167: u32 = v4165 ^ 1826017371u32;
    let mut v4168: u32 = v4167 | v4166;
    let mut v4169: u32 = v4168 << 1 as u64;
    let mut v4170: u32 = v4169 & 3946561072u32;
    let mut v4171: u32 = v4168.wrapping_add(1973280536u32);
    let mut v4172: u32 = v4171.wrapping_sub(v4170);
    let mut v4173: u64 = v4172 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v285, v4173);
    let mut v4175: u64 = temari_payload_read_sized::<8>(ctx, (*s).v192);
    let mut v4176: u64 = v4175 << 1 as u64;
    let mut v4177: u64 = v4176 & (2342909770 as u64);
    let mut v4178: u64 = v4175
        .wrapping_add(1171454885 as u64);
    let mut v4179: u64 = v4178.wrapping_sub(v4177);
    let mut v4180: u64 = temari_payload_read_sized::<8>(ctx, (*s).v903);
    let mut v4181: u64 = v4180 << 1 as u64;
    let mut v4182: u64 = v4181 & (851086586 as u64);
    let mut v4183: u64 = v4180
        .wrapping_add(425543293 as u64);
    let mut v4184: u64 = v4183.wrapping_sub(v4182);
    let mut v4185: u64 = v4184 ^ v4179;
    let mut v4186: u64 = v4185 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1491, v4186);
    let mut v4188: u64 = temari_payload_read_sized::<8>(ctx, (*s).v186);
    let mut v4189: u64 = v4188 << 1 as u64;
    let mut v4190: u64 = v4189 & (4038230816 as u64);
    let mut v4191: u64 = v4188
        .wrapping_add(2019115408 as u64);
    let mut v4192: u64 = v4191.wrapping_sub(v4190);
    let mut v4193: u64 = temari_payload_read_sized::<8>(ctx, (*s).v934);
    let mut v4194: u64 = v4193 << 1 as u64;
    let mut v4195: u64 = v4194 & (3660272414 as u64);
    let mut v4196: u64 = v4193
        .wrapping_add(1830136207 as u64);
    let mut v4197: u64 = v4196.wrapping_sub(v4195);
    let mut v4198: u64 = v4197 ^ v4192;
    let mut v4199: u64 = v4198 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v34, v4199);
    let mut v4201: u64 = temari_payload_read_sized::<8>(ctx, (*s).v44);
    let mut v4202: u64 = v4201 ^ (1275059116 as u64);
    let mut v4203: u64 = v4201 << 1 as u64;
    let mut v4204: u64 = v4203 & (2550118232 as u64);
    let mut v4205: u64 = v4204.wrapping_add(v4202);
    let mut v4206: u64 = temari_payload_read_sized::<8>(ctx, (*s).v965);
    let mut v4207: u64 = v4206 ^ (3380556671 as u64);
    let mut v4208: u64 = v4205.wrapping_add(v4207);
    let mut v4209: u64 = v4206 << 1 as u64;
    let mut v4210: u64 = v4209 & (2466146046 as u64);
    let mut v4211: u64 = v4208.wrapping_add(v4210);
    let mut v4212: u64 = v4211 << 1 as u64;
    let mut v4213: u64 = v4212
        .wrapping_add(3573670314 as u64);
    let mut v4214: u64 = v4213 & (3946561072 as u64);
    let mut v4215: u64 = v4211.wrapping_sub(v4214);
    let mut v4216: u64 = v4215 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v146, v4216);
    let mut v4218: u64 = temari_payload_read_sized::<8>(ctx, (*s).v990);
    let mut v4219: u64 = v4218 << 1 as u64;
    let mut v4220: u64 = v4219 & (2340442338 as u64);
    let mut v4221: u64 = v4218
        .wrapping_add(1170221169 as u64);
    let mut v4222: u64 = v4221.wrapping_sub(v4220);
    let mut v4223: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1001);
    let mut v4224: u64 = v4223 << 1 as u64;
    let mut v4225: u64 = v4224 & (4133924168 as u64);
    let mut v4226: u64 = v4223
        .wrapping_add(2066962084 as u64);
    let mut v4227: u64 = v4226.wrapping_sub(v4225);
    let mut v4228: u64 = v4227 ^ v4222;
    let mut v4229: u64 = v4228 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v294, v4229);
    let mut v4231: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1034);
    let mut v4232: u64 = v4231 ^ (2952673779 as u64);
    let mut v4233: u64 = v4231 << 1 as u64;
    let mut v4234: u64 = v4233 & (1610380262 as u64);
    let mut v4235: u64 = v4234.wrapping_add(v4232);
    let mut v4236: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1003);
    let mut v4237: u64 = v4236 ^ (1593831423 as u64);
    let mut v4238: u64 = v4235.wrapping_add(v4237);
    let mut v4239: u64 = v4236 << 1 as u64;
    let mut v4240: u64 = v4239 & (3187662846 as u64);
    let mut v4241: u64 = v4238.wrapping_add(v4240);
    let mut v4242: u32 = v4241 as u32;
    let mut v4243: u32 = v4242 << 1 as u64;
    let mut v4244: u32 = v4243.wrapping_add(3791891484u32);
    let mut v4245: u32 = v4244 & 3064936342u32;
    (*s).v4246 = v4242.wrapping_sub(v4245);
    let mut v4247: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1066);
    let mut v4248: u64 = v4247 ^ (2600467945 as u64);
    let mut v4249: u64 = v4247 << 1 as u64;
    let mut v4250: u64 = v4249 & (905968594 as u64);
    let mut v4251: u64 = v4250.wrapping_add(v4248);
    let mut v4252: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1056);
    let mut v4253: u64 = v4252 ^ (1357144943 as u64);
    let mut v4254: u64 = v4251.wrapping_add(v4253);
    let mut v4255: u64 = v4252 << 1 as u64;
    let mut v4256: u64 = v4255 & (2714289886 as u64);
    let mut v4257: u64 = v4254.wrapping_add(v4256);
    let mut v4258: u64 = v4257 << 1 as u64;
    let mut v4259: u64 = v4258
        .wrapping_add(674708816 as u64);
    let mut v4260: u64 = v4259 & (3064936342 as u64);
    let mut v4261: u64 = v4257.wrapping_sub(v4260);
    let mut v4262: u64 = v4261 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2413, v4262);
    let mut v4264: u64 = temari_payload_read_sized::<8>(ctx, (*s).v53);
    let mut v4265: u64 = v4264 << 1 as u64;
    let mut v4266: u64 = v4265 & (2748669836 as u64);
    let mut v4267: u64 = v4264
        .wrapping_add(1374334918 as u64);
    let mut v4268: u64 = v4267.wrapping_sub(v4266);
    let mut v4269: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1097);
    let mut v4270: u64 = v4269 << 1 as u64;
    let mut v4271: u64 = v4270 & (2305621958 as u64);
    let mut v4272: u64 = v4269
        .wrapping_add(1152810979 as u64);
    let mut v4273: u64 = v4272.wrapping_sub(v4271);
    let mut v4274: u64 = v4273 ^ v4268;
    let mut v4275: u64 = v4274 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v140, v4275);
    let mut v4277: u64 = temari_payload_read_sized::<8>(ctx, (*s).v198);
    let mut v4278: u32 = v4277 as u32;
    let mut v4279: u32 = v4278 << 1 as u64;
    let mut v4280: u32 = v4279 & 3808719790u32;
    let mut v4281: u32 = v4278.wrapping_add(1904359895u32);
    let mut v4282: u32 = v4281.wrapping_sub(v4280);
    let mut v4283: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1128);
    let mut v4284: u32 = v4283 as u32;
    let mut v4285: u32 = v4284 << 1 as u64;
    let mut v4286: u32 = v4285 & 3372000146u32;
    let mut v4287: u32 = v4284.wrapping_add(1686000073u32);
    let mut v4288: u32 = v4287.wrapping_sub(v4286);
    let mut v4289: u32 = v4282 ^ 1904359895u32;
    let mut v4290: u32 = v4288 ^ 1686000073u32;
    let mut v4291: u32 = v4290 | v4289;
    let mut v4292: u32 = v4291 << 1 as u64;
    let mut v4293: u32 = v4292 & 3064936342u32;
    let mut v4294: u32 = v4291.wrapping_add(1532468171u32);
    let mut v4295: u32 = v4294.wrapping_sub(v4293);
    let mut v4296: u64 = v4295 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v30, v4296);
    let mut v4298: u64 = temari_payload_read_sized::<8>(ctx, (*s).v161);
    let mut v4299: u64 = v4298 ^ (3734893807 as u64);
    let mut v4300: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1163);
    let mut v4301: u64 = v4300 ^ (3957323390 as u64);
    let mut v4302: u64 = v4301.wrapping_add(v4299);
    let mut v4303: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1165);
    let mut v4304: u32 = v4303 as u32;
    let mut v4305: u32 = v4304 << 1 as u64;
    let mut v4306: u32 = v4305 & 4085112004u32;
    let mut v4307: u32 = v4304.wrapping_add(2042556002u32);
    let mut v4308: u32 = v4307.wrapping_sub(v4306);
    let mut v4309: u64 = v4300 << 1 as u64;
    let mut v4310: u64 = v4309 & (3619679484 as u64);
    let mut v4311: u64 = v4298 << 1 as u64;
    let mut v4312: u64 = v4311 & (3174820318 as u64);
    let mut v4313: u64 = v4302.wrapping_add(v4312);
    let mut v4314: u64 = v4313.wrapping_add(v4310);
    let mut v4315: u64 = v4314 << 1 as u64;
    let mut v4316: u64 = v4315
        .wrapping_add(184822054 as u64);
    let mut v4317: u64 = v4316 & (161100014 as u64);
    let mut v4318: u64 = v4314.wrapping_sub(v4317);
    let mut v4319: u64 = v4318 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3797, v4319);
    let mut v4321: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1195);
    let mut v4322: u32 = v4321 as u32;
    let mut v4323: u32 = v4322 << 1 as u64;
    let mut v4324: u32 = v4323 & 51591172u32;
    let mut v4325: u32 = v4322.wrapping_add(25795586u32);
    let mut v4326: u32 = v4325.wrapping_sub(v4324);
    let mut v4327: u32 = v4326 ^ 25795586u32;
    let mut v4328: u32 = v4308 ^ 2042556002u32;
    let mut v4329: u32 = v4327 | v4328;
    let mut v4330: u32 = v4329 << 1 as u64;
    let mut v4331: u32 = v4330 & 3053036042u32;
    let mut v4332: u32 = v4329.wrapping_add(1526518021u32);
    let mut v4333: u32 = v4332.wrapping_sub(v4331);
    let mut v4334: u64 = v4333 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v57, v4334);
    let mut v4336: u64 = temari_payload_read_sized::<8>(ctx, (*s).v194);
    let mut v4337: u32 = v4336 as u32;
    let mut v4338: u32 = v4337 << 1 as u64;
    let mut v4339: u32 = v4338 & 3291549678u32;
    let mut v4340: u32 = v4337.wrapping_add(1645774839u32);
    let mut v4341: u32 = v4340.wrapping_sub(v4339);
    let mut v4342: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1226);
    let mut v4343: u32 = v4342 as u32;
    let mut v4344: u32 = v4343 << 1 as u64;
    let mut v4345: u32 = v4344 & 2166352492u32;
    let mut v4346: u32 = v4343.wrapping_add(1083176246u32);
    let mut v4347: u32 = v4346.wrapping_sub(v4345);
    let mut v4348: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1228);
    let mut v4349: u32 = v4348 as u32;
    let mut v4350: u32 = v4349 << 1 as u64;
    let mut v4351: u32 = v4350 & 1013643590u32;
    let mut v4352: u32 = v4349.wrapping_add(506821795u32);
    (*s).v4353 = v4352.wrapping_sub(v4351);
    let mut v4354: u32 = v4347 ^ 1083176246u32;
    let mut v4355: u32 = v4341 ^ 1645774839u32;
    let mut v4356: u32 = v4354 | v4355;
    let mut v4357: u32 = v4356 << 1 as u64;
    let mut v4358: u32 = v4357 & 161100014u32;
    let mut v4359: u32 = v4356.wrapping_add(80550007u32);
    let mut v4360: u32 = v4359.wrapping_sub(v4358);
    let mut v4361: u64 = v4360 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v55, v4361);
    return 3 as u32;
}

