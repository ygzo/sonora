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
pub(crate) unsafe fn temari_payload_block_423036_chunk_2(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_423036_state,
) -> u32 {
    let mut v2877: u32 = (*s).v2876 ^ (*s).v2874;
    let mut v2878: u32 = ((*s).v2695 as u64 >> 22 as u64)
        as u32;
    let mut v2879: u32 = v2878 & 1020u32;
    let mut v2880: u32 = v2879 ^ 496u32;
    let mut v2881: u64 = v2880 as u64;
    let mut v2882: u64 = (*s).v2847.wrapping_add(v2881);
    let mut v2883: u64 = temari_payload_read_sized::<4>(ctx, v2882);
    let mut v2884: u32 = v2877 & 255u32;
    let mut v2885: u32 = v2884 ^ 110u32;
    let mut v2886: u32 = v2885 << 1 as u64;
    let mut v2887: u32 = v2886 & 222u32;
    let mut v2888: u32 = v2885.wrapping_add(860648815u32);
    let mut v2889: u32 = v2888.wrapping_sub(v2887);
    let mut v2890: u32 = v2889 ^ 55344459u32;
    let mut v2891: u32 = v2890 << 1 as u64;
    let mut v2892: u32 = v2891 & 536873760u32;
    let mut v2893: u32 = v2890.wrapping_add(363718032u32);
    let mut v2894: u32 = v2893.wrapping_sub(v2892);
    let mut v2895: u32 = (v2877 as u64 >> 22 as u64)
        as u32;
    let mut v2896: u32 = v2895 & 1020u32;
    let mut v2897: u32 = v2896 ^ 32u32;
    let mut v2898: u64 = v2897 as u64;
    let mut v2899: u64 = (*s).v2847.wrapping_add(v2898);
    let mut v2900: u64 = temari_payload_read_sized::<4>(ctx, v2899);
    let mut v2901: u32 = v2894 ^ 632155616u32;
    let mut v2902: u64 = v2901 as u64;
    let mut v2903: u64 = temari_payload_read_sized::<8>(ctx, (*s).v306);
    let mut v2904: u64 = v2903
        .wrapping_add(18446744072390823650 as u64);
    let mut v2905: u64 = v2902 << 2 as u64;
    let mut v2906: u64 = v2904.wrapping_add(v2905);
    let mut v2907: u64 = temari_payload_read_sized::<4>(ctx, v2906);
    let mut v2908: u32 = v2900 as u32;
    let mut v2909: u32 = v2908.wrapping_mul(2467934559u32);
    let mut v2910: u32 = v2908.wrapping_mul(640901822u32);
    let mut v2911: u32 = v2910.wrapping_add(4187601614u32);
    let mut v2912: u32 = v2911 & 2320126146u32;
    let mut v2913: u32 = v2909.wrapping_add(1106380232u32);
    let mut v2914: u32 = v2913.wrapping_sub(v2912);
    let mut v2915: u32 = v2914 ^ 4049981825u32;
    let mut v2916: u32 = (if 6 as u64
        & 31 as u64 == 0 as u64
    {
        v2915 as u64
    } else {
        (v2915 as u64)
            << (6 as u64 & 31 as u64)
            | v2915 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        6 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2917: u64 = v2916 as u64;
    let mut v2918: u32 = v2877 << 1 as u64;
    let mut v2919: u32 = v2918 & 254u32;
    let mut v2920: u32 = v2919 ^ 216u32;
    let mut v2921: u32 = v2884 ^ 3623345683u32;
    let mut v2922: u32 = v2920.wrapping_add(v2921);
    let mut v2923: u32 = v2922 << 1 as u64;
    let mut v2924: u32 = v2923.wrapping_add(2328u32);
    let mut v2925: u32 = v2924 & 3006u32;
    let mut v2926: u32 = v2925 ^ 3334389759u32;
    let mut v2927: u32 = v2922.wrapping_add(2711466604u32);
    let mut v2928: u32 = v2927.wrapping_add(v2926);
    let mut v2929: u32 = v2907 as u32;
    let mut v2930: u32 = v2883 as u32;
    let mut v2931: u32 = v2930.wrapping_mul(2467934559u32);
    let mut v2932: u32 = v2930.wrapping_mul(640901822u32);
    let mut v2933: u32 = v2932.wrapping_add(4187601614u32);
    let mut v2934: u32 = v2933 & 4261117222u32;
    let mut v2935: u64 = v2917 << 34 as u64;
    let mut v2936: u64 = v2900
        .wrapping_mul(13315956480 as u64);
    let mut v2937: u64 = v2936
        .wrapping_add(3437061888 as u64);
    let mut v2938: u64 = v2937
        & (12884901888 as u64);
    let mut v2939: u64 = v2935 | v2938;
    let mut v2940: u64 = v2939 >> 32 as u64;
    let mut v2941: u32 = v2940 as u32;
    let mut v2942: u32 = v2931.wrapping_add(2076875770u32);
    let mut v2943: u32 = v2942.wrapping_sub(v2934);
    let mut v2944: u32 = v2943 ^ 3401402227u32;
    let mut v2945: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2944 as u64
    } else {
        (v2944 as u64)
            << (8 as u64 & 31 as u64)
            | v2944 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2946: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1476);
    let mut v2947: u32 = v2946 as u32;
    let mut v2948: u32 = v2947 ^ 3723426565u32;
    let mut v2949: u32 = ((*s).v2611 as u64 >> 7 as u64)
        as u32;
    let mut v2950: u32 = v2949 & 410u32;
    let mut v2951: u32 = v2950 ^ 400u32;
    let mut v2952: u32 = v2948.wrapping_add(v2951);
    let mut v2953: u32 = v2928 ^ v2929;
    let mut v2954: u32 = v2953 ^ 1320930934u32;
    let mut v2955: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2954 as u64
    } else {
        (v2954 as u64)
            << (16 as u64 & 31 as u64)
            | v2954 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2956: u32 = v2952 << 1 as u64;
    let mut v2957: u32 = v2956.wrapping_add(7804u32);
    let mut v2958: u32 = v2957 & 6106u32;
    let mut v2959: u32 = v2958 ^ 3623862271u32;
    let mut v2960: u32 = v2952.wrapping_add(2500795180u32);
    let mut v2961: u32 = v2960.wrapping_add(v2959);
    let mut v2962: u32 = v2947 ^ 126u32;
    let mut v2963: u32 = v2962 << 1 as u64;
    let mut v2964: u32 = v2963 & 208u32;
    let mut v2965: u32 = v2962.wrapping_add(2419929192u32);
    let mut v2966: u32 = v2965.wrapping_sub(v2964);
    let mut v2967: u32 = v2966 ^ 410724554u32;
    let mut v2968: u32 = v2967 << 1 as u64;
    let mut v2969: u32 = v2968 & 8389884u32;
    let mut v2970: u32 = v2967.wrapping_add(1665229438u32);
    let mut v2971: u32 = v2970.wrapping_sub(v2969);
    let mut v2972: u64 = v2971 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v728, v2972);
    let mut v2974: u32 = ((*s).v2611 as u64 >> 24 as u64)
        as u32;
    let mut v2975: u32 = v2974 << 2 as u64;
    let mut v2976: u32 = v2975 ^ 368u32;
    let mut v2977: u64 = v2976 as u64;
    let mut v2978: u64 = (*s).v2757.wrapping_add(v2977);
    let mut v2979: u64 = temari_payload_read_sized::<4>(ctx, v2978);
    let mut v2980: u32 = v2979 as u32;
    let mut v2981: u32 = ((*s).v2809 as u64 >> 16 as u64)
        as u32;
    let mut v2982: u32 = v2981 & 255u32;
    let mut v2983: u32 = v2982 ^ 223u32;
    let mut v2984: u32 = v2983 << 1 as u64;
    let mut v2985: u32 = v2984 & 424u32;
    let mut v2986: u32 = v2983.wrapping_add(2958407636u32);
    let mut v2987: u32 = v2986.wrapping_sub(v2985);
    let mut v2988: u32 = v2987 ^ 5553622u32;
    let mut v2989: u32 = v2988 << 1 as u64;
    let mut v2990: u32 = v2989 & 536875720u32;
    let mut v2991: u32 = v2988.wrapping_add(2460756324u32);
    let mut v2992: u32 = v2991.wrapping_sub(v2990);
    let mut v2993: u32 = v2982 ^ 68u32;
    let mut v2994: u32 = v2993 << 1 as u64;
    let mut v2995: u32 = v2994 & 200u32;
    let mut v2996: u32 = v2993.wrapping_add(2878344548u32);
    let mut v2997: u32 = v2996.wrapping_sub(v2995);
    let mut v2998: u32 = (v2877 as u64 >> 8 as u64)
        as u32;
    let mut v2999: u32 = v2998 & 255u32;
    let mut v3000: u32 = v2999 ^ 60u32;
    let mut v3001: u32 = v3000 << 1 as u64;
    let mut v3002: u32 = v3001 & 478u32;
    let mut v3003: u32 = v3000.wrapping_add(830552303u32);
    let mut v3004: u32 = v3003.wrapping_sub(v3002);
    let mut v3005: u32 = v3004 ^ 293877997u32;
    let mut v3006: u32 = v3005 << 1 as u64;
    let mut v3007: u32 = v3006 & 137874u32;
    let mut v3008: u32 = v3005.wrapping_add(146349385u32);
    let mut v3009: u32 = v3008.wrapping_sub(v3007);
    let mut v3010: u32 = v2999 ^ 129u32;
    let mut v3011: u32 = v3010 << 1 as u64;
    let mut v3012: u32 = v3011 & 194u32;
    let mut v3013: u32 = v3010.wrapping_add(448857441u32);
    let mut v3014: u32 = v3013.wrapping_sub(v3012);
    let mut v3015: u32 = v3014 ^ 173754289u32;
    let mut v3016: u32 = v3015 << 1 as u64;
    let mut v3017: u32 = v3016 & 36262u32;
    let mut v3018: u32 = v3015.wrapping_add(52778707u32);
    let mut v3019: u32 = v3018.wrapping_sub(v3017);
    let mut v3020: u32 = v3019 ^ 331289630u32;
    let mut v3021: u64 = v3020 as u64;
    let mut v3022: u64 = v3021 << 2 as u64;
    let mut v3023: u64 = v3022.wrapping_add((*s).v2757);
    let mut v3024: u64 = temari_payload_read_sized::<4>(ctx, v3023);
    let mut v3025: u32 = v3024 as u32;
    let mut v3026: u32 = v2997 ^ 767444245u32;
    let mut v3027: u32 = v3026 << 1 as u64;
    let mut v3028: u32 = v3027 & 201629558u32;
    let mut v3029: u32 = v3026.wrapping_add(1469276091u32);
    let mut v3030: u32 = v3029.wrapping_sub(v3028);
    let mut v3031: u32 = v3009 ^ v3025;
    let mut v3032: u32 = v3031 ^ 3242974270u32;
    let mut v3033: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3032 as u64
    } else {
        (v3032 as u64)
            << (24 as u64 & 31 as u64)
            | v3032 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3034: u64 = temari_payload_read_sized::<8>(ctx, (*s).v677);
    let mut v3035: u64 = v3034
        .wrapping_add(18446744071968301753 as u64);
    let mut v3036: u32 = (*s).v2695 << 2 as u64;
    let mut v3037: u32 = v3036 & 1020u32;
    let mut v3038: u32 = v3037 ^ 652u32;
    let mut v3039: u64 = v3038 as u64;
    let mut v3040: u64 = v3035.wrapping_add(v3039);
    let mut v3041: u64 = temari_payload_read_sized::<4>(ctx, v3040);
    let mut v3042: u32 = v3041 as u32;
    let mut v3043: u32 = v3042 ^ 3905393802u32;
    let mut v3044: u32 = v3043 << 1 as u64;
    let mut v3045: u32 = v3044.wrapping_add(2u32);
    let mut v3046: u32 = v3045 & 3615385718u32;
    let mut v3047: u32 = v3043.wrapping_add(1807692860u32);
    let mut v3048: u32 = v3047.wrapping_sub(v3046);
    let mut v3049: u32 = v3042 ^ 424001129u32;
    let mut v3050: u32 = v3049 << 1 as u64;
    let mut v3051: u32 = v3050.wrapping_add(50615752u32);
    let mut v3052: u32 = v3051 & 209244568u32;
    let mut v3053: u32 = v3049.wrapping_add(4156462000u32);
    let mut v3054: u32 = v3053.wrapping_sub(v3052);
    let mut v3055: u32 = v3030 ^ 3518830421u32;
    let mut v3056: u64 = v3055 as u64;
    let mut v3057: u32 = v3054 ^ v3048;
    let mut v3058: u32 = v3057 ^ v3042;
    let mut v3059: u32 = v3058 ^ 2059089794u32;
    let mut v3060: u32 = v3059.wrapping_add(4051839715u32);
    let mut v3061: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3060 as u64
    } else {
        (v3060 as u64)
            << (16 as u64 & 31 as u64)
            | v3060 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3062: u64 = v3056 << 2 as u64;
    let mut v3063: u64 = v3062.wrapping_add((*s).v2757);
    let mut v3064: u64 = temari_payload_read_sized::<4>(ctx, v3063);
    let mut v3065: u32 = v3064 as u32;
    let mut v3066: u32 = v2974 ^ v2980;
    let mut v3067: u32 = v3066 ^ 3925328265u32;
    let mut v3068: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3067 as u64
    } else {
        (v3067 as u64)
            << (8 as u64 & 31 as u64)
            | v3067 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3069: u32 = v3068 ^ v2992;
    let mut v3070: u32 = v3069 ^ v3065;
    let mut v3071: u32 = v3070 ^ v3033;
    let mut v3072: u32 = v3071 ^ v3061;
    let mut v3073: u64 = temari_payload_read_sized::<4>(ctx, (*s).v868);
    let mut v3074: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2068);
    let mut v3075: u32 = (v3072 as u64 >> 8 as u64)
        as u32;
    let mut v3076: u32 = v3075 & 255u32;
    let mut v3077: u64 = v3076 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v793, v3077);
    let mut v3079: u32 = v3072 & 255u32;
    let mut v3080: u64 = v3079 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v868, v3080);
    let mut v3082: u64 = v3074 << 2 as u64;
    let mut v3083: u64 = v3082
        & (17179869180 as u64);
    let mut v3084: u64 = v3083 ^ (140 as u64);
    let mut v3085: u64 = v3084.wrapping_add(v3035);
    let mut v3086: u64 = temari_payload_read_sized::<4>(ctx, v3085);
    let mut v3087: u32 = v3086 as u32;
    let mut v3088: u32 = v3087 ^ 3870966166u32;
    let mut v3089: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3088 as u64
    } else {
        (v3088 as u64)
            << (24 as u64 & 31 as u64)
            | v3088 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3090: u64 = v3073 >> 14 as u64;
    let mut v3091: u64 = v3090 & (1020 as u64);
    let mut v3092: u64 = v3091 ^ (412 as u64);
    let mut v3093: u64 = v3092.wrapping_add(v3035);
    let mut v3094: u64 = temari_payload_read_sized::<4>(ctx, v3093);
    let mut v3095: u32 = v3094 as u32;
    let mut v3096: u32 = v2955 ^ v2945;
    let mut v3097: u32 = v3096 ^ v3095;
    let mut v3098: u32 = v3097 ^ v3089;
    let mut v3099: u64 = v3098 as u64;
    let mut v3100: u64 = temari_payload_read_sized::<4>(ctx, (*s).v795);
    let mut v3101: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    let mut v3102: u64 = v3101
        .wrapping_add(18446744072676855669 as u64);
    let mut v3103: u64 = v3100 >> 14 as u64;
    let mut v3104: u64 = v3103 & (1020 as u64);
    let mut v3105: u64 = v3104 ^ (732 as u64);
    let mut v3106: u64 = v3105.wrapping_add(v3102);
    let mut v3107: u64 = temari_payload_read_sized::<4>(ctx, v3106);
    let mut v3108: u32 = v3107 as u32;
    let mut v3109: u32 = v3108.wrapping_mul(2467934559u32);
    let mut v3110: u32 = v3108.wrapping_mul(104030910u32);
    let mut v3111: u32 = v3110.wrapping_add(429505230u32);
    let mut v3112: u32 = v3111 & 312708212u32;
    let mut v3113: u32 = v3109.wrapping_add(102671265u32);
    let mut v3114: u32 = v3113.wrapping_sub(v3112);
    let mut v3115: u32 = v3114 ^ v2941;
    let mut v3116: u64 = temari_payload_read_sized::<8>(ctx, (*s).v889);
    let mut v3117: u32 = v3116 as u32;
    let mut v3118: u32 = (v3117 as u64 >> 24 as u64)
        as u32;
    let mut v3119: u32 = v3118 ^ 144u32;
    let mut v3120: u32 = v3119 << 1 as u64;
    let mut v3121: u32 = v3120.wrapping_add(1558u32);
    let mut v3122: u32 = v3121 & 2038u32;
    let mut v3123: u32 = v3119.wrapping_add(12330758u32);
    let mut v3124: u32 = v3123.wrapping_sub(v3122);
    let mut v3125: u64 = temari_payload_read_sized::<8>(ctx, (*s).v728);
    let mut v3126: u64 = temari_payload_read_sized::<8>(ctx, (*s).v306);
    let mut v3127: u64 = v3126
        .wrapping_add(18446744072390823650 as u64);
    let mut v3128: u64 = v3125 << 2 as u64;
    let mut v3129: u64 = v3128
        & (17179869180 as u64);
    let mut v3130: u64 = v3129
        ^ (15772543216 as u64);
    let mut v3131: u64 = v3130.wrapping_add(v3127);
    let mut v3132: u64 = temari_payload_read_sized::<4>(ctx, v3131);
    let mut v3133: u32 = v3132 as u32;
    let mut v3134: u64 = temari_payload_read_sized::<8>(ctx, (*s).v884);
    let mut v3135: u32 = v3134 as u32;
    let mut v3136: u32 = v3135 ^ 158u32;
    let mut v3137: u32 = v3136 << 1 as u64;
    let mut v3138: u32 = v3137 & 160u32;
    let mut v3139: u32 = v3136.wrapping_add(1310519376u32);
    let mut v3140: u32 = v3139.wrapping_sub(v3138);
    let mut v3141: u32 = v3135 ^ 115u32;
    let mut v3142: u32 = v3141 << 1 as u64;
    let mut v3143: u32 = v3142 & 4294967232u32;
    let mut v3144: u32 = v3141.wrapping_add(1484781792u32);
    let mut v3145: u32 = v3144.wrapping_sub(v3143);
    let mut v3146: u32 = v3145 ^ 410677556u32;
    let mut v3147: u32 = v3146 << 1 as u64;
    let mut v3148: u32 = v3147 & 203978u32;
    let mut v3149: u32 = v3146.wrapping_add(314834533u32);
    let mut v3150: u32 = v3149.wrapping_sub(v3148);
    let mut v3151: u32 = v3118 << 2 as u64;
    let mut v3152: u32 = v3151 ^ 792u32;
    let mut v3153: u64 = v3152 as u64;
    let mut v3154: u64 = v3127.wrapping_add(v3153);
    let mut v3155: u64 = temari_payload_read_sized::<4>(ctx, v3154);
    let mut v3156: u32 = v3155 as u32;
    let mut v3157: u64 = temari_payload_read_sized::<8>(ctx, (*s).v679);
    let mut v3158: u32 = v3157 as u32;
    let mut v3159: u32 = v3158 ^ 4091518549u32;
    let mut v3160: u64 = temari_payload_read_sized::<8>(ctx, (*s).v875);
    let mut v3161: u32 = v3160 as u32;
    let mut v3162: u32 = (v3161 as u64 >> 7 as u64)
        as u32;
    let mut v3163: u32 = v3162 & 472u32;
    let mut v3164: u32 = v3163 ^ 336u32;
    let mut v3165: u32 = v3164.wrapping_add(v3159);
    let mut v3166: u32 = v3140 ^ 370995536u32;
    let mut v3167: u32 = v3166 << 1 as u64;
    let mut v3168: u32 = v3167 & 536879600u32;
    let mut v3169: u32 = v3150 ^ 1388738477u32;
    let mut v3170: u64 = v3169 as u64;
    let mut v3171: u32 = v3166.wrapping_add(298463480u32);
    let mut v3172: u32 = v3171.wrapping_sub(v3168);
    let mut v3173: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    let mut v3174: u64 = v3173
        .wrapping_add(18446744072407133202 as u64);
    let mut v3175: u64 = v3170 << 2 as u64;
    let mut v3176: u64 = v3174.wrapping_add(v3175);
    let mut v3177: u64 = temari_payload_read_sized::<4>(ctx, v3176);
    let mut v3178: u32 = v3177 as u32;
    let mut v3179: u32 = v3165 << 1 as u64;
    let mut v3180: u32 = v3179.wrapping_add(170046u32);
    let mut v3181: u32 = v3180 & 243602u32;
    let mut v3182: u32 = v3181 ^ 4022337535u32;
    let mut v3183: u32 = v3165.wrapping_add(2431592425u32);
    let mut v3184: u32 = v3183.wrapping_add(v3182);
    let mut v3185: u64 = temari_payload_read_sized::<8>(ctx, (*s).v679);
    let mut v3186: u32 = v3185 as u32;
    let mut v3187: u32 = v3186 ^ 86u32;
    let mut v3188: u32 = v3187 << 1 as u64;
    let mut v3189: u32 = v3188 & 4294967272u32;
    let mut v3190: u32 = v3187.wrapping_add(201901300u32);
    let mut v3191: u32 = v3190.wrapping_sub(v3189);
    let mut v3192: u32 = v3191 ^ 38323292u32;
    let mut v3193: u32 = v3192 << 1 as u64;
    let mut v3194: u32 = v3193 & 3348u32;
    let mut v3195: u32 = v3192.wrapping_add(18740874u32);
    let mut v3196: u32 = v3195.wrapping_sub(v3194);
    let mut v3197: u32 = v3196 ^ 257816219u32;
    let mut v3198: u64 = v3197 as u64;
    let mut v3199: u64 = v3198 << 2 as u64;
    let mut v3200: u64 = v3199.wrapping_add(v3127);
    let mut v3201: u64 = temari_payload_read_sized::<4>(ctx, v3200);
    let mut v3202: u32 = v3201 as u32;
    let mut v3203: u32 = v3172 ^ v3178;
    let mut v3204: u32 = v3203 ^ 2688413916u32;
    let mut v3205: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3204 as u64
    } else {
        (v3204 as u64)
            << (16 as u64 & 31 as u64)
            | v3204 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3206: u32 = (v2877 as u64 >> 14 as u64)
        as u32;
    let mut v3207: u32 = v3206 & 1020u32;
    let mut v3208: u32 = v3207 ^ 36u32;
    let mut v3209: u64 = v3208 as u64;
    let mut v3210: u64 = v3102.wrapping_add(v3209);
    let mut v3211: u64 = temari_payload_read_sized::<4>(ctx, v3210);
    let mut v3212: u32 = v3211 as u32;
    let mut v3213: u32 = v3212.wrapping_mul(2467934559u32);
    let mut v3214: u32 = v3212.wrapping_mul(640901822u32);
    let mut v3215: u32 = v3214.wrapping_add(2040117966u32);
    let mut v3216: u32 = v3215 & 1312721078u32;
    let mut v3217: u32 = v3124 ^ v3156;
    let mut v3218: u32 = v3217 ^ 240361554u32;
    let mut v3219: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3218 as u64
    } else {
        (v3218 as u64)
            << (8 as u64 & 31 as u64)
            | v3218 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3220: u32 = v3213.wrapping_add(602677698u32);
    let mut v3221: u32 = v3220.wrapping_sub(v3216);
    let mut v3222: u32 = v3221 ^ v3219;
    let mut v3223: u64 = temari_payload_read_sized::<8>(ctx, (*s).v799);
    let mut v3224: u32 = v3223 as u32;
    let mut v3225: u32 = v3224 ^ 219u32;
    let mut v3226: u32 = v3225 << 1 as u64;
    let mut v3227: u32 = v3226 & 4294967206u32;
    let mut v3228: u32 = v3225.wrapping_add(848784595u32);
    let mut v3229: u32 = v3228.wrapping_sub(v3227);
    let mut v3230: u32 = v3229 ^ 446129618u32;
    let mut v3231: u32 = v3230 << 1 as u64;
    let mut v3232: u32 = v3231 & 1073749526u32;
    let mut v3233: u32 = v3230.wrapping_add(658992907u32);
    let mut v3234: u32 = v3233.wrapping_sub(v3232);
    let mut v3235: u32 = v2961 ^ v3133;
    let mut v3236: u32 = v3235 ^ 1142046788u32;
    let mut v3237: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3236 as u64
    } else {
        (v3236 as u64)
            << (24 as u64 & 31 as u64)
            | v3236 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3238: u32 = v3115 ^ v3237;
    let mut v3239: u32 = v3238 ^ v3205;
    let mut v3240: u32 = v3234 ^ 256337650u32;
    let mut v3241: u64 = v3240 as u64;
    let mut v3242: u64 = temari_payload_read_sized::<4>(ctx, (*s).v870);
    let mut v3243: u64 = v3241 << 2 as u64;
    let mut v3244: u64 = v3243.wrapping_add(v3127);
    let mut v3245: u64 = temari_payload_read_sized::<4>(ctx, v3244);
    let mut v3246: u64 = v3245 ^ v3242;
    let mut v3247: u32 = v3246 as u32;
    let mut v3248: u32 = v3184 ^ v3202;
    let mut v3249: u32 = v3248 ^ 2053288032u32;
    let mut v3250: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3249 as u64
    } else {
        (v3249 as u64)
            << (24 as u64 & 31 as u64)
            | v3249 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3251: u32 = v3250.wrapping_mul(2147483646u32);
    let mut v3252: u32 = v3251 & 1338694684u32;
    let mut v3253: u32 = v3250.wrapping_add(v3252);
    let mut v3254: u32 = 669347342u32.wrapping_sub(v3253);
    let mut v3255: u32 = v3222 ^ 656360539u32;
    let mut v3256: u32 = v3222 ^ v3250;
    let mut v3257: u32 = v3256 ^ 3638606756u32;
    let mut v3258: u32 = v3257.wrapping_add(v3255);
    let mut v3259: u32 = v3258 << 1 as u64;
    let mut v3260: u32 = v3259.wrapping_add(2u32);
    let mut v3261: u32 = v3260 & 1125047860u32;
    let mut v3262: u32 = v3258.wrapping_add(562523931u32);
    let mut v3263: u32 = v3262.wrapping_sub(v3261);
    let mut v3264: u32 = v3254 ^ v3263;
    let mut v3265: u32 = v3264 ^ v3250;
    let mut v3266: u32 = v3265 ^ 107086100u32;
    let mut v3267: u32 = v3266.wrapping_add(v3255);
    let mut v3268: u32 = v3267 << 1 as u64;
    let mut v3269: u32 = v3268 & 3119361172u32;
    let mut v3270: u32 = v3247 ^ 1107374394u32;
    let mut v3271: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3270 as u64
    } else {
        (v3270 as u64)
            << (16 as u64 & 31 as u64)
            | v3270 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3272: u32 = v3267.wrapping_add(1559680586u32);
    let mut v3273: u32 = v3272.wrapping_sub(v3269);
    let mut v3274: u32 = v3273 ^ v3271;
    temari_payload_write_sized::<4>(ctx, (*s).v1476, v3099);
    let mut v3276: u32 = (v3098 as u64 >> 16 as u64)
        as u32;
    let mut v3277: u64 = v3276 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v870, v3277);
    let mut v3279: u32 = (v3274 as u64 >> 24 as u64)
        as u32;
    let mut v3280: u32 = v3279 ^ 171u32;
    let mut v3281: u64 = v3280 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v799, v3281);
    let mut v3283: u32 = (v3239 as u64 >> 16 as u64)
        as u32;
    let mut v3284: u64 = v3283 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v728, v3284);
    let mut v3286: u32 = (v3274 as u64 >> 16 as u64)
        as u32;
    let mut v3287: u64 = v3286 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v679, v3287);
    let mut v3289: u64 = temari_payload_read_sized::<8>(ctx, (*s).v669);
    let mut v3290: u64 = temari_payload_read_sized::<4>(ctx, (*s).v881);
    let mut v3291: u64 = v3290 & (4294967295 as u64);
    let mut v3292: u8 = ((v3291 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v3293: u8 = v3289 as u8;
    let mut v3294: u8 = v3293 ^ 101u8;
    let mut v3295: u32 = (v3098 as u64 >> 24 as u64)
        as u32;
    let mut v3296: u32 = v3295 ^ 208u32;
    let mut v3297: u32 = v3296 << 1 as u64;
    let mut v3298: u32 = v3297.wrapping_add(1558u32);
    let mut v3299: u32 = v3298 & 2206u32;
    let mut v3300: u32 = v3299 ^ 3338027007u32;
    let mut v3301: u32 = (v3072 as u64 >> 16 as u64)
        as u32;
    let mut v3302: u32 = v3072 ^ 1613862901u32;
    let mut v3303: u64 = v3302 as u64;
    let mut v3304: u32 = v3302 << 1 as u64;
    let mut v3305: u32 = v3304 & 376064102u32;
    let mut v3306: u64 = v3305 as u64;
    let mut v3307: u64 = v3303
        .wrapping_add(7965621539065635891 as u64);
    let mut v3308: u64 = v3307.wrapping_sub(v3306);
    let mut v3309: u32 = (v3239 as u64 >> 24 as u64)
        as u32;
    let mut v3310: u8 = (if v3292 as i32 != 0 {
        24 as u64
    } else {
        v3294 as u64
    }) as u8;
    let mut v3311: u8 = v3293 ^ 130u8;
    let mut v3312: u8 = v3310 & v3311;
    let mut v3313: u8 = v3312 << 1 as u64;
    let mut v3314: u8 = v3313 & 252u8;
    let mut v3315: u8 = v3312.wrapping_sub(v3314);
    let mut v3316: u8 = v3315.wrapping_add(254u8);
    let mut v3317: u64 = v3308
        ^ (7965621539065635891 as u64);
    let mut v3318: u8 = v3316 & 63u8;
    let mut v3319: u8 = v3318 ^ 62u8;
    let mut v3320: u64 = v3319 as u64;
    let mut v3321: u64 = v3317 >> v3320;
    let mut v3322: u64 = v3321 << 1 as u64;
    let mut v3323: u64 = v3322 & (439531706 as u64);
    let mut v3324: u64 = v3321
        .wrapping_add(219765853 as u64);
    let mut v3325: u64 = v3324.wrapping_sub(v3323);
    let mut v3326: u64 = v3325 & (4294967295 as u64);
    let mut v3327: u64 = v3326 ^ (811207987 as u64);
    let mut v3328: u64 = v3327 << 1 as u64;
    let mut v3329: u64 = v3328 & (7102921922 as u64);
    let mut v3330: u64 = v3327
        .wrapping_add(3981813898195959393 as u64);
    let mut v3331: u64 = v3330.wrapping_sub(v3329);
    let mut v3332: u64 = v3331
        ^ (1675933711464377893 as u64);
    let mut v3333: u64 = v3332 << 1 as u64;
    let mut v3334: u64 = v3333
        & (5393705094562 as u64);
    let mut v3335: u64 = v3332
        .wrapping_add(6041665743969330897 as u64);
    let mut v3336: u64 = v3335.wrapping_sub(v3334);
    let mut v3337: u8 = v3316 ^ 124u8;
    let mut v3338: u8 = v3337 << 1 as u64;
    let mut v3339: u8 = v3338 & 188u8;
    let mut v3340: u8 = v3337.wrapping_add(94u8);
    let mut v3341: u8 = v3340.wrapping_sub(v3339);
    let mut v3342: u8 = v3341 ^ 220u8;
    let mut v3343: u8 = v3342 << 1 as u64;
    let mut v3344: u8 = v3343 & 16u8;
    let mut v3345: u64 = v3336
        ^ (8347541256891672571 as u64);
    let mut v3346: u8 = v3342.wrapping_add(8u8);
    let mut v3347: u8 = v3346.wrapping_sub(v3344);
    let mut v3348: u8 = v3347 & 63u8;
    let mut v3349: u8 = v3348 ^ 16u8;
    let mut v3350: u64 = v3349 as u64;
    let mut v3351: u64 = v3345 >> v3350;
    let mut v3352: u32 = v3239 & 255u32;
    let mut v3353: u32 = v3239 << 1 as u64;
    let mut v3354: u32 = (v3239 as u64 >> 8 as u64)
        as u32;
    let mut v3355: u32 = v3354 & 255u32;
    let mut v3356: u64 = v3355 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v669, v3356);
    let mut v3358: u32 = v3296.wrapping_add(1534709595u32);
    let mut v3359: u32 = v3358.wrapping_add(v3300);
    let mut v3360: u32 = v3301 & 255u32;
    let mut v3361: u32 = v3360 ^ 58u32;
    let mut v3362: u32 = v3361 << 1 as u64;
    let mut v3363: u32 = v3362 & 442u32;
    let mut v3364: u32 = v3361.wrapping_add(716757981u32);
    let mut v3365: u32 = v3364.wrapping_sub(v3363);
    let mut v3366: u32 = v3365 ^ 1490615263u32;
    let mut v3367: u32 = v3366 << 1 as u64;
    let mut v3368: u32 = v3367 & 3296727364u32;
    let mut v3369: u32 = v3366.wrapping_add(1866700962u32);
    let mut v3370: u32 = v3369.wrapping_sub(v3368);
    let mut v3371: u64 = v3370 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v875, v3371);
    let mut v3373: u32 = v3360 ^ 201u32;
    let mut v3374: u32 = v3373 << 1 as u64;
    let mut v3375: u32 = v3374 & 350u32;
    let mut v3376: u32 = v3373.wrapping_add(698415535u32);
    let mut v3377: u32 = v3376.wrapping_sub(v3375);
    let mut v3378: u32 = v3377 ^ 421712007u32;
    let mut v3379: u32 = v3378 << 1 as u64;
    let mut v3380: u32 = v3379 & 553665692u32;
    let mut v3381: u32 = v3378.wrapping_add(1572909646u32);
    let mut v3382: u32 = v3381.wrapping_sub(v3380);
    let mut v3383: u64 = v3382 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v795, v3383);
    let mut v3385: u64 = temari_payload_read_sized::<8>(ctx, (*s).v306);
    let mut v3386: u64 = v3385
        .wrapping_add(18446744072390823650 as u64);
    let mut v3387: u32 = v3295 << 2 as u64;
    let mut v3388: u32 = v3387 ^ 536u32;
    let mut v3389: u64 = v3388 as u64;
    let mut v3390: u64 = v3386.wrapping_add(v3389);
    let mut v3391: u64 = temari_payload_read_sized::<4>(ctx, v3390);
    let mut v3392: u32 = v3391 as u32;
    let mut v3393: u32 = (v3274 as u64 >> 8 as u64)
        as u32;
    let mut v3394: u32 = v3393 & 255u32;
    let mut v3395: u32 = v3394 ^ 91u32;
    let mut v3396: u32 = v3395 << 1 as u64;
    let mut v3397: u32 = v3396 & 466u32;
    let mut v3398: u32 = v3395.wrapping_add(158814697u32);
    let mut v3399: u32 = v3398.wrapping_sub(v3397);
    let mut v3400: u32 = v3399 ^ 17068512u32;
    let mut v3401: u32 = v3400 << 1 as u64;
    let mut v3402: u32 = v3401 & 158082u32;
    let mut v3403: u32 = v3400.wrapping_add(126432449u32);
    let mut v3404: u32 = v3403.wrapping_sub(v3402);
    let mut v3405: u64 = v3351 << 1 as u64;
    let mut v3406: u64 = v3405
        & (3607866071068862606 as u64);
    let mut v3407: u64 = v3351.wrapping_sub(v3406);
    let mut v3408: u64 = v3407
        .wrapping_add(1803933035534431303 as u64);
    let mut v3409: u32 = v3394 ^ 174u32;
    let mut v3410: u32 = v3409 << 1 as u64;
    let mut v3411: u32 = v3410 & 350u32;
    let mut v3412: u32 = v3409.wrapping_add(2117895343u32);
    let mut v3413: u32 = v3412.wrapping_sub(v3411);
    let mut v3414: u32 = v3413 ^ 901743871u32;
    let mut v3415: u32 = v3414 << 1 as u64;
    let mut v3416: u32 = v3415 & 2231372982u32;
    let mut v3417: u32 = v3414.wrapping_add(1652569691u32);
    let mut v3418: u32 = v3417.wrapping_sub(v3416);
    let mut v3419: u32 = v3393 << 1 as u64;
    let mut v3420: u32 = v3419 ^ 12185004u32;
    let mut v3421: u32 = v3420 << 1 as u64;
    let mut v3422: u32 = v3421 & 8u32;
    let mut v3423: u32 = v3420.wrapping_sub(v3422);
    let mut v3424: u32 = v3423.wrapping_add(4u32);
    let mut v3425: u32 = v3424 & 22u32;
    let mut v3426: u32 = v3425 ^ 4292861675u32;
    let mut v3427: u32 = v3423 << 1 as u64;
    let mut v3428: u32 = v3427 & 12u32;
    let mut v3429: u32 = v3426.wrapping_add(v3428);
    let mut v3430: u32 = v3404 ^ 324992846u32;
    let mut v3431: u32 = v3429.wrapping_add(v3430);
    let mut v3432: u32 = v3431 << 1 as u64;
    let mut v3433: u32 = v3432.wrapping_add(4211234u32);
    let mut v3434: u32 = v3433 & 2050373428u32;
    let mut v3435: u32 = v3418 ^ 688076325u32;
    let mut v3436: u64 = v3435 as u64;
    let mut v3437: u32 = v3431.wrapping_add(1027292331u32);
    let mut v3438: u32 = v3437.wrapping_sub(v3434);
    let mut v3439: u64 = v3436 << 2 as u64;
    let mut v3440: u64 = v3439.wrapping_add(v3386);
    let mut v3441: u64 = temari_payload_read_sized::<4>(ctx, v3440);
    let mut v3442: u32 = v3441 as u32;
    let mut v3443: u32 = v3352 ^ 1863839237u32;
    let mut v3444: u32 = v3353 & 508u32;
    let mut v3445: u32 = v3444 ^ 500u32;
    let mut v3446: u32 = v3445.wrapping_add(v3443);
    let mut v3447: u32 = v3446 << 1 as u64;
    let mut v3448: u32 = v3447.wrapping_add(30746u32);
    let mut v3449: u32 = v3448 & 23312u32;
    let mut v3450: u32 = v3449 ^ 3623845887u32;
    let mut v3451: u32 = v3446.wrapping_add(3303434646u32);
    let mut v3452: u32 = v3451.wrapping_add(v3450);
    let mut v3453: u32 = v3352 ^ 25u32;
    let mut v3454: u32 = v3453 << 1 as u64;
    let mut v3455: u32 = v3454 & 336u32;
    let mut v3456: u32 = v3453.wrapping_add(3330034856u32);
    let mut v3457: u32 = v3456.wrapping_sub(v3455);
    let mut v3458: u32 = v3457 ^ 1148983464u32;
    let mut v3459: u32 = v3458 << 1 as u64;
    let mut v3460: u32 = v3459 & 1530u32;
    let mut v3461: u32 = v3458.wrapping_add(2620752637u32);
    let mut v3462: u32 = v3461.wrapping_sub(v3460);
    let mut v3463: u32 = v3462 ^ 506844745u32;
    let mut v3464: u64 = v3463 as u64;
    let mut v3465: u64 = v3464 << 2 as u64;
    let mut v3466: u64 = v3465.wrapping_add(v3386);
    let mut v3467: u64 = temari_payload_read_sized::<4>(ctx, v3466);
    let mut v3468: u32 = v3467 as u32;
    let mut v3469: u32 = v3309 ^ 96u32;
    let mut v3470: u32 = v3469 << 1 as u64;
    let mut v3471: u32 = v3470.wrapping_add(1558u32);
    let mut v3472: u32 = v3471 & 2512u32;
    let mut v3473: u32 = v3472 ^ 3602841599u32;
    let mut v3474: u32 = v3469.wrapping_add(860844020u32);
    let mut v3475: u32 = v3474.wrapping_add(v3473);
    let mut v3476: u64 = temari_payload_read_sized::<1>(ctx, (*s).v870);
    let mut v3477: u32 = v3476 as u32;
    let mut v3478: u32 = v3477 & 255u32;
    let mut v3479: u32 = v3478 ^ 536730470u32;
    let mut v3480: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1476);
    let mut v3481: u32 = v3480 as u32;
    let mut v3482: u32 = (v3481 as u64 >> 15 as u64)
        as u32;
    let mut v3483: u32 = v3482 & 496u32;
    let mut v3484: u32 = v3483 ^ 304u32;
    let mut v3485: u32 = v3484.wrapping_add(v3479);
    let mut v3486: u32 = v3478 ^ 202u32;
    let mut v3487: u32 = v3486 << 1 as u64;
    let mut v3488: u32 = v3487 & 80u32;
    let mut v3489: u32 = v3486.wrapping_add(126669608u32);
    let mut v3490: u32 = v3489.wrapping_sub(v3488);
    let mut v3491: u32 = v3490 ^ 27695928u32;
    let mut v3492: u32 = v3491 << 1 as u64;
    let mut v3493: u32 = v3492 & 205789292u32;
    let mut v3494: u32 = v3491.wrapping_add(388377654u32);
    let mut v3495: u32 = v3494.wrapping_sub(v3493);
    let mut v3496: u32 = v3309 << 2 as u64;
    let mut v3497: u32 = v3496 ^ 216u32;
    let mut v3498: u64 = v3497 as u64;
    let mut v3499: u64 = v3386.wrapping_add(v3498);
    let mut v3500: u64 = temari_payload_read_sized::<4>(ctx, v3499);
    let mut v3501: u32 = v3500 as u32;
    let mut v3502: u32 = v3485 << 1 as u64;
    let mut v3503: u32 = v3502.wrapping_add(7718u32);
    let mut v3504: u32 = v3503 & 5320u32;
    let mut v3505: u32 = v3504 ^ 4143890431u32;
    let mut v3506: u32 = v3485.wrapping_add(590989688u32);
    let mut v3507: u32 = v3506.wrapping_add(v3505);
    let mut v3508: u64 = temari_payload_read_sized::<8>(ctx, (*s).v793);
    let mut v3509: u32 = v3508 as u32;
    let mut v3510: u32 = v3509 ^ 155u32;
    let mut v3511: u32 = v3510 << 1 as u64;
    let mut v3512: u32 = v3511 & 4294967264u32;
    let mut v3513: u32 = v3510.wrapping_add(891376u32);
    let mut v3514: u32 = v3513.wrapping_sub(v3512);
    let mut v3515: u32 = v3514 ^ 301556u32;
    let mut v3516: u32 = v3515 << 1 as u64;
    let mut v3517: u32 = v3516 & 138608u32;
    let mut v3518: u32 = v3515.wrapping_add(543268536u32);
    let mut v3519: u32 = v3518.wrapping_sub(v3517);
    let mut v3520: u32 = v3509 ^ 112u32;
    let mut v3521: u32 = v3520 << 1 as u64;
    let mut v3522: u32 = v3521 & 120u32;
    let mut v3523: u32 = v3520.wrapping_add(40002108u32);
    let mut v3524: u32 = v3523.wrapping_sub(v3522);
    let mut v3525: u64 = temari_payload_read_sized::<8>(ctx, (*s).v795);
    let mut v3526: u32 = v3359 ^ v3392;
    let mut v3527: u32 = v3526 ^ 748654566u32;
    let mut v3528: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3527 as u64
    } else {
        (v3527 as u64)
            << (8 as u64 & 31 as u64)
            | v3527 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3529: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    let mut v3530: u64 = v3529
        .wrapping_add(18446744072407133202 as u64);
    let mut v3531: u64 = v3525 << 2 as u64;
    let mut v3532: u64 = v3531
        & (17179869180 as u64);
    let mut v3533: u64 = v3532 ^ (7332326880 as u64);
    let mut v3534: u64 = v3533.wrapping_add(v3530);
    let mut v3535: u64 = temari_payload_read_sized::<4>(ctx, v3534);
    let mut v3536: u32 = v3535 as u32;
    let mut v3537: u32 = v3524 ^ 2241054u32;
    let mut v3538: u32 = v3537 << 1 as u64;
    let mut v3539: u32 = v3538 & 41298u32;
    let mut v3540: u32 = v3537.wrapping_add(227376297u32);
    let mut v3541: u32 = v3540.wrapping_sub(v3539);
    let mut v3542: u32 = v3541 ^ 265104522u32;
    let mut v3543: u64 = v3542 as u64;
    let mut v3544: u64 = v3543 << 2 as u64;
    let mut v3545: u64 = v3544.wrapping_add(v3530);
    let mut v3546: u64 = temari_payload_read_sized::<4>(ctx, v3545);
    let mut v3547: u32 = v3546 as u32;
    let mut v3548: u64 = temari_payload_read_sized::<4>(ctx, (*s).v875);
    let mut v3549: u32 = v3548 as u32;
    let mut v3550: u32 = v3452 ^ v3468;
    let mut v3551: u32 = v3550 ^ 85067297u32;
    let mut v3552: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3551 as u64
    } else {
        (v3551 as u64)
            << (16 as u64 & 31 as u64)
            | v3551 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3553: u32 = v3438 ^ v3442;
    let mut v3554: u32 = v3553 ^ 793800755u32;
    let mut v3555: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3554 as u64
    } else {
        (v3554 as u64)
            << (24 as u64 & 31 as u64)
            | v3554 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3556: u32 = v3552 ^ v3528;
    let mut v3557: u32 = v3556 ^ v3536;
    let mut v3558: u32 = v3557 ^ v3549;
    let mut v3559: u32 = v3558 ^ v3555;
    let mut v3560: u64 = v3559 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v870, v3560);
    let mut v3562: u32 = v3519 ^ v3547;
    let mut v3563: u32 = v3562 ^ 3382665091u32;
    let mut v3564: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3563 as u64
    } else {
        (v3563 as u64)
            << (24 as u64 & 31 as u64)
            | v3563 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3565: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    let mut v3566: u64 = temari_payload_read_sized::<8>(ctx, (*s).v799);
    let mut v3567: u64 = v3565
        .wrapping_add(18446744072676855669 as u64);
    let mut v3568: u64 = v3566 << 2 as u64;
    let mut v3569: u64 = v3568.wrapping_add(v3567);
    let mut v3570: u64 = temari_payload_read_sized::<4>(ctx, v3569);
    let mut v3571: u32 = v3570 as u32;
    let mut v3572: u32 = v3571.wrapping_mul(2467934559u32);
    let mut v3573: u32 = v3571.wrapping_mul(640901822u32);
    let mut v3574: u32 = v3573.wrapping_add(4187601614u32);
    let mut v3575: u32 = v3574 & 4157500058u32;
    let mut v3576: u32 = v3495 ^ 286024740u32;
    let mut v3577: u64 = v3576 as u64;
    let mut v3578: u64 = temari_payload_read_sized::<8>(ctx, (*s).v677);
    let mut v3579: u64 = v3578
        .wrapping_add(18446744071968301753 as u64);
    let mut v3580: u32 = v3274 << 2 as u64;
    let mut v3581: u32 = v3580 & 1020u32;
    let mut v3582: u32 = v3581 ^ 560u32;
    let mut v3583: u64 = v3582 as u64;
    let mut v3584: u64 = v3579.wrapping_add(v3583);
    let mut v3585: u64 = temari_payload_read_sized::<4>(ctx, v3584);
    let mut v3586: u32 = v3585 as u32;
    let mut v3587: u32 = v3586 ^ 3870966166u32;
    let mut v3588: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3587 as u64
    } else {
        (v3587 as u64)
            << (16 as u64 & 31 as u64)
            | v3587 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3589: u64 = temari_payload_read_sized::<8>(ctx, (*s).v306);
    let mut v3590: u64 = v3589
        .wrapping_add(18446744072390823650 as u64);
    let mut v3591: u64 = v3577 << 2 as u64;
    let mut v3592: u64 = v3590.wrapping_add(v3591);
    let mut v3593: u64 = temari_payload_read_sized::<4>(ctx, v3592);
    let mut v3594: u32 = v3593 as u32;
    let mut v3595: u32 = v3475 ^ v3501;
    let mut v3596: u32 = v3595 ^ 81915713u32;
    let mut v3597: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3596 as u64
    } else {
        (v3596 as u64)
            << (8 as u64 & 31 as u64)
            | v3596 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3598: u32 = v3507 ^ v3597;
    let mut v3599: u32 = v3598 ^ v3564;
    let mut v3600: u32 = v3599 ^ v3594;
    let mut v3601: u32 = v3600 ^ v3588;
    let mut v3602: u64 = v3601 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v799, v3602);
    let mut v3604: u64 = temari_payload_read_sized::<1>(ctx, (*s).v728);
    let mut v3605: u32 = v3604 as u32;
    let mut v3606: u32 = v3605 & 255u32;
    let mut v3607: u32 = v3606 ^ 173u32;
    let mut v3608: u32 = v3607 << 1 as u64;
    let mut v3609: u32 = v3608 & 220u32;
    let mut v3610: u32 = v3607.wrapping_add(39549806u32);
    let mut v3611: u32 = v3610.wrapping_sub(v3609);
    let mut v3612: u32 = v3611 ^ 3497482862u32;
    let mut v3613: u32 = v3612 << 1 as u64;
    let mut v3614: u32 = v3613 & 2148014934u32;
    let mut v3615: u32 = v3612.wrapping_add(1153715627u32);
    let mut v3616: u32 = v3615.wrapping_sub(v3614);
    let mut v3617: u32 = v3616 ^ 2531814582u32;
    let mut v3618: u64 = v3617 as u64;
    let mut v3619: u64 = v3618 << 2 as u64;
    let mut v3620: u64 = v3619.wrapping_add(v3567);
    let mut v3621: u64 = temari_payload_read_sized::<4>(ctx, v3620);
    let mut v3622: u32 = v3621 as u32;
    let mut v3623: u32 = v3622.wrapping_mul(2467934559u32);
    let mut v3624: u32 = v3622.wrapping_mul(640901822u32);
    let mut v3625: u32 = v3624.wrapping_add(4187601614u32);
    let mut v3626: u32 = v3625 & 3227215470u32;
    let mut v3627: u32 = v3572.wrapping_add(2025067188u32);
    let mut v3628: u32 = v3627.wrapping_sub(v3575);
    let mut v3629: u64 = v3480 >> 6 as u64;
    let mut v3630: u64 = v3629 & (1020 as u64);
    let mut v3631: u64 = v3630 ^ (1012 as u64);
    let mut v3632: u64 = v3579.wrapping_add(v3631);
    let mut v3633: u64 = temari_payload_read_sized::<4>(ctx, v3632);
    let mut v3634: u32 = v3633 as u32;
    let mut v3635: u32 = v3634 ^ 3870966166u32;
    let mut v3636: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3635 as u64
    } else {
        (v3635 as u64)
            << (24 as u64 & 31 as u64)
            | v3635 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3637: u32 = v3628 ^ 3483880621u32;
    let mut v3638: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3637 as u64
    } else {
        (v3637 as u64)
            << (8 as u64 & 31 as u64)
            | v3637 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3639: u32 = v3636 ^ v3638;
    let mut v3640: u64 = temari_payload_read_sized::<8>(ctx, (*s).v868);
    let mut v3641: u32 = v3640 as u32;
    let mut v3642: u32 = v3641 ^ 199u32;
    let mut v3643: u32 = v3642 << 1 as u64;
    let mut v3644: u32 = v3643 & 340u32;
    let mut v3645: u32 = v3642.wrapping_add(3028441002u32);
    let mut v3646: u32 = v3645.wrapping_sub(v3644);
    let mut v3647: u32 = v3646 ^ 830690986u32;
    let mut v3648: u32 = v3647 << 1 as u64;
    let mut v3649: u32 = v3648 & 145380u32;
    let mut v3650: u32 = v3647.wrapping_add(3501284338u32);
    let mut v3651: u32 = v3650.wrapping_sub(v3649);
    let mut v3652: u64 = v3408 & (255 as u64);
    let mut v3653: u64 = v3652 ^ (4026486570 as u64);
    let mut v3654: u64 = v3408 << 1 as u64;
    let mut v3655: u64 = v3654 & (218 as u64);
    let mut v3656: u64 = v3655 ^ (138 as u64);
    let mut v3657: u64 = v3656.wrapping_add(v3653);
    let mut v3658: u64 = v3657 << 1 as u64;
    let mut v3659: u64 = v3658
        .wrapping_add(14140 as u64);
    let mut v3660: u64 = v3659 & (28918 as u64);
    let mut v3661: u64 = v3660 ^ (3607068671 as u64);
    let mut v3662: u64 = v3661.wrapping_add(v3657);
    let mut v3663: u32 = v3662 as u32;
    let mut v3664: u32 = v3663.wrapping_add(1681986586u32);
    let mut v3665: u32 = v3641 ^ 208u32;
    let mut v3666: u32 = v3665 << 1 as u64;
    let mut v3667: u32 = v3666 & 354u32;
    let mut v3668: u32 = v3665.wrapping_add(3867524017u32);
    let mut v3669: u32 = v3668.wrapping_sub(v3667);
    let mut v3670: u32 = v3669 ^ 2072624114u32;
    let mut v3671: u32 = v3670 << 1 as u64;
    let mut v3672: u32 = v3671 & 135268524u32;
    let mut v3673: u32 = v3670.wrapping_add(3304588374u32);
    let mut v3674: u32 = v3673.wrapping_sub(v3672);
    let mut v3675: u64 = v3652 ^ (248 as u64);
    let mut v3676: u64 = v3675 << 1 as u64;
    let mut v3677: u64 = v3676 & (154 as u64);
    let mut v3678: u64 = v3675
        .wrapping_add(6419445753091918669 as u64);
    let mut v3679: u64 = v3678.wrapping_sub(v3677);
    let mut v3680: u64 = v3679
        ^ (1807656363390349652 as u64);
    let mut v3681: u64 = v3680 << 1 as u64;
    let mut v3682: u64 = v3681
        & (70368751004302 as u64);
    let mut v3683: u64 = v3680.wrapping_sub(v3682);
    let mut v3684: u64 = v3683 << 2 as u64;
    let mut v3685: u64 = v3684
        .wrapping_add(9595664217782703388 as u64);
    let mut v3686: u64 = v3685
        ^ (9595831412255997660 as u64);
    let mut v3687: u64 = v3686.wrapping_add(v3590);
    let mut v3688: u64 = temari_payload_read_sized::<4>(ctx, v3687);
    let mut v3689: u32 = v3688 as u32;
    let mut v3690: u32 = v3674 ^ 1509164246u32;
    let mut v3691: u64 = v3690 as u64;
    let mut v3692: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    let mut v3693: u64 = v3692
        .wrapping_add(18446744072407133202 as u64);
    let mut v3694: u64 = v3691 << 2 as u64;
    let mut v3695: u64 = v3693.wrapping_add(v3694);
    let mut v3696: u64 = temari_payload_read_sized::<4>(ctx, v3695);
    let mut v3697: u32 = v3696 as u32;
    let mut v3698: u32 = v3651 ^ v3697;
    let mut v3699: u32 = v3698 ^ 3158809587u32;
    let mut v3700: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3699 as u64
    } else {
        (v3699 as u64)
            << (16 as u64 & 31 as u64)
            | v3699 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3701: u32 = v3623.wrapping_add(1559924894u32);
    let mut v3702: u32 = v3701.wrapping_sub(v3626);
    let mut v3703: u32 = v3639 ^ v3702;
    let mut v3704: u32 = v3703 ^ v3700;
    let mut v3705: u64 = temari_payload_read_sized::<8>(ctx, (*s).v669);
    let mut v3706: u64 = v3705 << 2 as u64;
    let mut v3707: u64 = v3706
        & (17179869180 as u64);
    let mut v3708: u64 = v3707 ^ (928 as u64);
    let mut v3709: u64 = v3708.wrapping_add(v3579);
    let mut v3710: u64 = temari_payload_read_sized::<4>(ctx, v3709);
    let mut v3711: u32 = v3710 as u32;
    let mut v3712: u32 = v3711 ^ 3870966166u32;
    let mut v3713: u64 = v3480 << 2 as u64;
    let mut v3714: u64 = v3713 & (1020 as u64);
    let mut v3715: u64 = v3714 ^ (648 as u64);
    let mut v3716: u64 = v3567.wrapping_add(v3715);
    let mut v3717: u64 = temari_payload_read_sized::<4>(ctx, v3716);
    let mut v3718: u32 = v3717 as u32;
    let mut v3719: u32 = v3718.wrapping_mul(2467934559u32);
    let mut v3720: u32 = v3718.wrapping_mul(640901822u32);
    let mut v3721: u32 = v3720.wrapping_add(4187601614u32);
    let mut v3722: u32 = v3721 & 2357865354u32;
    let mut v3723: u32 = v3704 ^ 2681359560u32;
    let mut v3724: u32 = v3723 << 1 as u64;
    let mut v3725: u32 = v3724.wrapping_add(2u32);
    let mut v3726: u32 = v3725 & 4095551142u32;
    let mut v3727: u32 = v3723.wrapping_add(2047775572u32);
    let mut v3728: u32 = v3727.wrapping_sub(v3726);
    let mut v3729: u32 = v3704 ^ 3951349748u32;
    let mut v3730: u32 = v3729 << 1 as u64;
    let mut v3731: u32 = v3730.wrapping_add(3903653498u32);
    let mut v3732: u32 = v3731 & 2644080298u32;
    let mut v3733: u32 = v3729.wrapping_add(3273866898u32);
    let mut v3734: u32 = v3733.wrapping_sub(v3732);
    let mut v3735: u64 = temari_payload_read_sized::<1>(ctx, (*s).v679);
    let mut v3736: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3712 as u64
    } else {
        (v3712 as u64)
            << (24 as u64 & 31 as u64)
            | v3712 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3737: u64 = v3735 << 2 as u64;
    let mut v3738: u64 = v3737 & (1020 as u64);
    let mut v3739: u64 = v3738 ^ (212 as u64);
    let mut v3740: u64 = v3739.wrapping_add(v3579);
    let mut v3741: u64 = temari_payload_read_sized::<4>(ctx, v3740);
    let mut v3742: u32 = v3741 as u32;
    let mut v3743: u32 = v3736 ^ v3742;
    let mut v3744: u32 = v3664 ^ v3689;
    let mut v3745: u32 = v3744 ^ 634393554u32;
    let mut v3746: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3745 as u64
    } else {
        (v3745 as u64)
            << (8 as u64 & 31 as u64)
            | v3745 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3747: u32 = v3719.wrapping_add(1125249836u32);
    let mut v3748: u32 = v3747.wrapping_sub(v3722);
    let mut v3749: u32 = v3748 ^ 4060474405u32;
    let mut v3750: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3749 as u64
    } else {
        (v3749 as u64)
            << (16 as u64 & 31 as u64)
            | v3749 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3751: u32 = v3743 ^ v3750;
    let mut v3752: u32 = v3751 ^ v3746;
    let mut v3753: u64 = v3752 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v728, v3753);
    let mut v3755: u32 = v3752 & 255u32;
    let mut v3756: u64 = v3755 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v795, v3756);
    let mut v3758: u32 = v3755 ^ 2952723617u32;
    let mut v3759: u32 = (v3752 as u64 >> 8 as u64)
        as u32;
    let mut v3760: u32 = v3759 & 255u32;
    let mut v3761: u32 = v3752 << 1 as u64;
    let mut v3762: u32 = v3761 & 478u32;
    let mut v3763: u32 = v3762 ^ 156u32;
    let mut v3764: u32 = v3763.wrapping_add(v3758);
    let mut v3765: u32 = v3764 << 1 as u64;
    let mut v3766: u32 = v3765.wrapping_add(1080u32);
    let mut v3767: u32 = v3766 & 1632u32;
    let mut v3768: u32 = v3767 ^ 3607015423u32;
    let mut v3769: u32 = v3764.wrapping_add(3828328781u32);
    let mut v3770: u32 = v3769.wrapping_add(v3768);
    let mut v3771: u64 = v3770 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v669, v3771);
    let mut v3773: u32 = v3734 ^ v3728;
    let mut v3774: u32 = v3773 ^ v3704;
    let mut v3775: u32 = v3774 ^ 1424988977u32;
    let mut v3776: u32 = v3775 << 1 as u64;
    let mut v3777: u32 = v3776.wrapping_add(1756169848u32);
    let mut v3778: u32 = v3777 & 1412417938u32;
    let mut v3779: u32 = v3775.wrapping_sub(v3778);
    let mut v3780: u32 = v3779.wrapping_add(2658035717u32);
    let mut v3781: u64 = v3780 as u64;
    let mut v3782: u64 = temari_payload_read_sized::<4>(ctx, (*s).v870);
    let mut v3783: u64 = v3782 >> 22 as u64;
    let mut v3784: u64 = v3783 & (1020 as u64);
    let mut v3785: u64 = v3784 ^ (424 as u64);
    let mut v3786: u64 = v3785.wrapping_add(v3567);
    let mut v3787: u64 = temari_payload_read_sized::<4>(ctx, v3786);
    let mut v3788: u32 = v3787 as u32;
    let mut v3789: u32 = v3788.wrapping_mul(2467934559u32);
    let mut v3790: u32 = v3788.wrapping_mul(640901822u32);
    let mut v3791: u32 = v3790.wrapping_add(2040117966u32);
    let mut v3792: u32 = v3791 & 1261745092u32;
    let mut v3793: u32 = (v3752 as u64 >> 16 as u64)
        as u32;
    let mut v3794: u32 = v3793 & 255u32;
    let mut v3795: u32 = v3794 ^ 166u32;
    let mut v3796: u32 = v3795 << 1 as u64;
    let mut v3797: u32 = v3796 & 132u32;
    let mut v3798: u32 = v3795.wrapping_add(1606888770u32);
    let mut v3799: u32 = v3798.wrapping_sub(v3797);
    let mut v3800: u32 = v3799 ^ 1005424530u32;
    let mut v3801: u32 = v3800 << 1 as u64;
    let mut v3802: u32 = v3801 & 4540404u32;
    let mut v3803: u32 = v3800.wrapping_add(27517946u32);
    let mut v3804: u32 = v3803.wrapping_sub(v3802);
    let mut v3805: u32 = v3804 ^ 1703493901u32;
    let mut v3806: u64 = v3805 as u64;
    let mut v3807: u64 = v3806 << 2 as u64;
    let mut v3808: u64 = v3807.wrapping_add(v3567);
    let mut v3809: u64 = temari_payload_read_sized::<4>(ctx, v3808);
    let mut v3810: u32 = v3809 as u32;
    let mut v3811: u32 = v3810.wrapping_mul(2467934559u32);
    let mut v3812: u32 = v3810.wrapping_mul(640901822u32);
    let mut v3813: u32 = v3812.wrapping_add(2040117966u32);
    let mut v3814: u32 = v3813 & 1898362304u32;
    let mut v3815: u32 = (v3780 as u64 >> 8 as u64)
        as u32;
    let mut v3816: u32 = v3815 & 255u32;
    let mut v3817: u32 = v3816 ^ 2424881378u32;
    let mut v3818: u32 = (v3780 as u64 >> 7 as u64)
        as u32;
    let mut v3819: u32 = v3818 & 498u32;
    let mut v3820: u32 = v3819 ^ 4294966847u32;
    let mut v3821: u32 = v3817.wrapping_add(1870086394u32);
    let mut v3822: u32 = v3821.wrapping_add(v3820);
    let mut v3823: u64 = v3822 as u64;
    let mut v3824: u64 = v3823 << 2 as u64;
    let mut v3825: u64 = v3824.wrapping_add(v3567);
    let mut v3826: u64 = temari_payload_read_sized::<4>(ctx, v3825);
    let mut v3827: u32 = v3826 as u32;
    let mut v3828: u32 = v3827.wrapping_mul(2467934559u32);
    let mut v3829: u32 = v3827.wrapping_mul(640901822u32);
    let mut v3830: u32 = v3829.wrapping_add(4187601614u32);
    let mut v3831: u32 = v3830 & 3118367816u32;
    let mut v3832: u64 = temari_payload_read_sized::<8>(ctx, (*s).v799);
    let mut v3833: u32 = v3832 as u32;
    let mut v3834: u32 = v3833 & 255u32;
    let mut v3835: u32 = v3834 ^ 208u32;
    let mut v3836: u32 = v3835 << 1 as u64;
    let mut v3837: u32 = v3836 & 244u32;
    let mut v3838: u32 = v3835.wrapping_add(3229550202u32);
    let mut v3839: u32 = v3838.wrapping_sub(v3837);
    temari_payload_write_sized::<4>(ctx, (*s).v875, v3781);
    let mut v3841: u32 = v3780 & 255u32;
    let mut v3842: u32 = v3789.wrapping_add(577189705u32);
    let mut v3843: u32 = v3842.wrapping_sub(v3792);
    let mut v3844: u32 = v3843 ^ 2447024130u32;
    let mut v3845: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3844 as u64
    } else {
        (v3844 as u64)
            << (8 as u64 & 31 as u64)
            | v3844 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3846: u32 = v3828.wrapping_add(1505501067u32);
    let mut v3847: u32 = v3846.wrapping_sub(v3831);
    let mut v3848: u32 = v3847 ^ 3903830980u32;
    let mut v3849: u32 = v3839 ^ 1346152178u32;
    let mut v3850: u32 = v3849 << 1 as u64;
    let mut v3851: u32 = v3850 & 196790u32;
    let mut v3852: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3848 as u64
    } else {
        (v3848 as u64)
            << (24 as u64 & 31 as u64)
            | v3848 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3853: u32 = v3849.wrapping_add(2730349659u32);
    let mut v3854: u32 = v3853.wrapping_sub(v3851);
    let mut v3855: u32 = v3834 ^ 87u32;
    let mut v3856: u32 = v3855 << 1 as u64;
    let mut v3857: u32 = v3856 & 26u32;
    let mut v3858: u32 = v3855.wrapping_add(119413005u32);
    let mut v3859: u32 = v3858.wrapping_sub(v3857);
    let mut v3860: u32 = v3859 ^ 1393261481u32;
    let mut v3861: u32 = v3860 << 1 as u64;
    let mut v3862: u32 = v3861 & 134256992u32;
    let mut v3863: u32 = v3860.wrapping_add(642403504u32);
    let mut v3864: u32 = v3863.wrapping_sub(v3862);
    let mut v3865: u32 = v3864 ^ 1918840559u32;
    let mut v3866: u64 = v3865 as u64;
    let mut v3867: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    let mut v3868: u64 = v3867
        .wrapping_add(18446744072407133202 as u64);
    let mut v3869: u64 = v3866 << 2 as u64;
    let mut v3870: u64 = v3869.wrapping_add(v3868);
    let mut v3871: u64 = temari_payload_read_sized::<4>(ctx, v3870);
    let mut v3872: u32 = v3871 as u32;
    let mut v3873: u32 = v3854 ^ v3872;
    let mut v3874: u32 = v3873 ^ 3674846586u32;
    let mut v3875: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3874 as u64
    } else {
        (v3874 as u64)
            << (16 as u64 & 31 as u64)
            | v3874 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3876: u32 = v3760 ^ 3069947444u32;
    let mut v3877: u32 = (v3752 as u64 >> 7 as u64)
        as u32;
    let mut v3878: u32 = v3877 & 318u32;
    let mut v3879: u32 = v3878 ^ 278u32;
    let mut v3880: u32 = v3879.wrapping_add(v3876);
    let mut v3881: u32 = v3880 << 1 as u64;
    let mut v3882: u32 = v3881.wrapping_add(30936u32);
    let mut v3883: u32 = v3882 & 19240u32;
    let mut v3884: u32 = v3883 ^ 3891724287u32;
    let mut v3885: u32 = v3880.wrapping_add(1925571073u32);
    let mut v3886: u32 = v3885.wrapping_add(v3884);
    let mut v3887: u64 = v3832 >> 24 as u64;
    let mut v3888: u64 = v3887 & (255 as u64);
    let mut v3889: u64 = v3888 << 2 as u64;
    let mut v3890: u64 = v3889 ^ (936 as u64);
    let mut v3891: u64 = v3890.wrapping_add(v3868);
    let mut v3892: u64 = temari_payload_read_sized::<4>(ctx, v3891);
    let mut v3893: u64 = v3892 ^ v3888;
    let mut v3894: u32 = v3893 as u32;
    let mut v3895: u32 = v3811.wrapping_add(895498311u32);
    let mut v3896: u32 = v3895.wrapping_sub(v3814);
    let mut v3897: u32 = v3845 ^ v3896;
    let mut v3898: u32 = v3897 ^ v3852;
    let mut v3899: u32 = v3898 ^ v3875;
    let mut v3900: u64 = v3899 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v679, v3900);
    let mut v3902: u64 = v3782 >> 14 as u64;
    let mut v3903: u64 = v3902 & (1020 as u64);
    let mut v3904: u64 = v3903 ^ (948 as u64);
    let mut v3905: u64 = v3904.wrapping_add(v3567);
    let mut v3906: u64 = temari_payload_read_sized::<4>(ctx, v3905);
    let mut v3907: u32 = v3906 as u32;
    let mut v3908: u32 = v3907.wrapping_mul(2467934559u32);
    let mut v3909: u32 = v3907.wrapping_mul(640901822u32);
    let mut v3910: u32 = v3909.wrapping_add(4187601614u32);
    let mut v3911: u32 = v3910 & 2722445908u32;
    let mut v3912: u32 = v3894 ^ 3925328191u32;
    let mut v3913: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3912 as u64
    } else {
        (v3912 as u64)
            << (8 as u64 & 31 as u64)
            | v3912 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3914: u32 = v3908.wrapping_add(1307540113u32);
    let mut v3915: u32 = v3914.wrapping_sub(v3911);
    let mut v3916: u32 = v3915 ^ v3913;
    let mut v3917: u32 = v3916 & 672913640u32;
    let mut v3918: u32 = v3917 ^ 672727080u32;
    let mut v3919: u32 = v3918 << 1 as u64;
    let mut v3920: u32 = v3919 & 2601424u32;
    let mut v3921: u32 = v3918.wrapping_add(3490971375u32);
    let mut v3922: u32 = v3921.wrapping_sub(v3920);
    let mut v3923: u32 = v3922 ^ 1427470076u32;
    let mut v3924: u32 = v3923 << 1 as u64;
    let mut v3925: u32 = v3924 & 2022859396u32;
    let mut v3926: u32 = v3923.wrapping_add(3158914374u32);
    let mut v3927: u32 = v3926.wrapping_sub(v3925);
    let mut v3928: u32 = v3760 ^ 118u32;
    let mut v3929: u32 = v3928 << 1 as u64;
    let mut v3930: u32 = v3929 & 210u32;
    let mut v3931: u32 = v3928.wrapping_add(511604329u32);
    let mut v3932: u32 = v3931.wrapping_sub(v3930);
    let mut v3933: u32 = v3932 ^ 242628397u32;
    let mut v3934: u32 = v3933 << 1 as u64;
    let mut v3935: u32 = v3934 & 1048942u32;
    let mut v3936: u32 = v3933.wrapping_add(1150978231u32);
    let mut v3937: u32 = v3936.wrapping_sub(v3935);
    let mut v3938: u32 = v3916 & 3622053655u32;
    let mut v3939: u32 = v3938 ^ 293609478u32;
    let mut v3940: u32 = v3939 << 1 as u64;
    let mut v3941: u32 = v3940 & 264257576u32;
    let mut v3942: u32 = v3939.wrapping_add(267956404u32);
    let mut v3943: u32 = v3942.wrapping_sub(v3941);
    let mut v3944: u32 = v3943 ^ 1206485236u32;
    let mut v3945: u32 = v3944 << 1 as u64;
    let mut v3946: u32 = v3945 & 750790946u32;
    let mut v3947: u32 = v3944.wrapping_add(375921809u32);
    let mut v3948: u32 = v3947.wrapping_sub(v3946);
    let mut v3949: u32 = v3841 ^ 247u32;
    let mut v3950: u32 = v3949 << 1 as u64;
    let mut v3951: u32 = v3950 & 300u32;
    let mut v3952: u32 = v3949.wrapping_add(1928909974u32);
    let mut v3953: u32 = v3952.wrapping_sub(v3951);
    let mut v3954: u32 = v3953 ^ 989459646u32;
    let mut v3955: u32 = v3954 << 1 as u64;
    let mut v3956: u32 = v3955 & 132274u32;
    let mut v3957: u32 = v3954.wrapping_add(934005337u32);
    let mut v3958: u32 = v3957.wrapping_sub(v3956);
    let mut v3959: u32 = v3841 ^ 58u32;
    let mut v3960: u32 = v3959 << 1 as u64;
    let mut v3961: u32 = v3960 & 216u32;
    let mut v3962: u32 = v3959.wrapping_add(3053306732u32);
    let mut v3963: u32 = v3962.wrapping_sub(v3961);
    let mut v3964: u32 = v3963 ^ 98419662u32;
    let mut v3965: u32 = v3964 << 1 as u64;
    let mut v3966: u32 = v3965 & 4227192u32;
    let mut v3967: u32 = v3964.wrapping_add(11255868u32);
    let mut v3968: u32 = v3967.wrapping_sub(v3966);
    let mut v3969: u32 = v3937 ^ 1418905976u32;
    let mut v3970: u64 = v3969 as u64;
    let mut v3971: u64 = temari_payload_read_sized::<8>(ctx, (*s).v306);
    (*s).v3972 = v3971
        .wrapping_add(18446744072390823650 as u64);
    let mut v3973: u64 = v3970 << 2 as u64;
    let mut v3974: u64 = v3973.wrapping_add((*s).v3972);
    let mut v3975: u64 = temari_payload_read_sized::<4>(ctx, v3974);
    let mut v3976: u32 = v3975 as u32;
    let mut v3977: u32 = v3968 ^ 2961948811u32;
    let mut v3978: u64 = v3977 as u64;
    let mut v3979: u64 = v3978 << 2 as u64;
    let mut v3980: u64 = v3979.wrapping_add(v3868);
    let mut v3981: u64 = temari_payload_read_sized::<4>(ctx, v3980);
    let mut v3982: u32 = v3981 as u32;
    let mut v3983: u32 = v3948 ^ 517540309u32;
    let mut v3984: u32 = v3927 ^ 290727253u32;
    let mut v3985: u32 = v3984 | v3983;
    let mut v3986: u32 = v3985 << 1 as u64;
    let mut v3987: u32 = v3986 & 3196443292u32;
    let mut v3988: u32 = v3985.wrapping_add(1598221646u32);
    let mut v3989: u32 = v3988.wrapping_sub(v3987);
    let mut v3990: u32 = (v3833 as u64 >> 16 as u64)
        as u32;
    let mut v3991: u32 = v3990 & 255u32;
    let mut v3992: u32 = v3991 ^ 4118280239u32;
    let mut v3993: u32 = (v3833 as u64 >> 15 as u64)
        as u32;
    let mut v3994: u32 = v3993 & 462u32;
    let mut v3995: u32 = v3994 ^ 384u32;
    let mut v3996: u32 = v3995.wrapping_add(v3992);
    let mut v3997: u32 = v3991 ^ 223u32;
    let mut v3998: u32 = v3997 << 1 as u64;
    let mut v3999: u32 = v3998 & 366u32;
    let mut v4000: u32 = v3997.wrapping_add(9548983u32);
    let mut v4001: u32 = v4000.wrapping_sub(v3999);
    let mut v4002: u32 = v3886 ^ v3976;
    let mut v4003: u32 = v4002 ^ 525848125u32;
    let mut v4004: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4003 as u64
    } else {
        (v4003 as u64)
            << (24 as u64 & 31 as u64)
            | v4003 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4005: u32 = v4001 ^ 37063861u32;
    let mut v4006: u32 = v4005 << 1 as u64;
    let mut v4007: u32 = v4006 & 28094u32;
    let mut v4008: u32 = v4005.wrapping_add(608958175u32);
    let mut v4009: u32 = v4008.wrapping_sub(v4007);
    let mut v4010: u32 = v3958 ^ v3982;
    let mut v4011: u32 = v4010 ^ 2522688380u32;
    let mut v4012: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4011 as u64
    } else {
        (v4011 as u64)
            << (16 as u64 & 31 as u64)
            | v4011 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4013: u32 = v4012 ^ v4004;
    let mut v4014: u32 = v4013 ^ v3989;
    let mut v4015: u64 = v4014 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v884, v4015);
    let mut v4017: u32 = (v3780 as u64 >> 24 as u64)
        as u32;
    let mut v4018: u32 = v4017 << 2 as u64;
    let mut v4019: u32 = v4018 ^ 816u32;
    let mut v4020: u64 = v4019 as u64;
    let mut v4021: u64 = v3868.wrapping_add(v4020);
    let mut v4022: u64 = temari_payload_read_sized::<4>(ctx, v4021);
    let mut v4023: u32 = v4022 as u32;
    let mut v4024: u32 = v3782 as u32;
    let mut v4025: u32 = v4024 & 255u32;
    let mut v4026: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    let mut v4027: u64 = v4026
        .wrapping_add(18446744072676855669 as u64);
    let mut v4028: u64 = v3782 >> 6 as u64;
    let mut v4029: u64 = v4028 & (1020 as u64);
    let mut v4030: u64 = v4029 ^ (96 as u64);
    let mut v4031: u64 = v4027.wrapping_add(v4030);
    let mut v4032: u64 = temari_payload_read_sized::<4>(ctx, v4031);
    let mut v4033: u32 = v4032 as u32;
    let mut v4034: u32 = v4033.wrapping_mul(2467934559u32);
    let mut v4035: u32 = v4033.wrapping_mul(640901822u32);
    let mut v4036: u32 = v4035.wrapping_add(2040117966u32);
    let mut v4037: u32 = v4036 & 1724052986u32;
    let mut v4038: u64 = temari_payload_read_sized::<8>(ctx, (*s).v795);
    let mut v4039: u32 = v4038 as u32;
    let mut v4040: u32 = v4039 ^ 40u32;
    let mut v4041: u32 = v4040 << 1 as u64;
    let mut v4042: u32 = v4041 & 248u32;
    let mut v4043: u32 = v4040.wrapping_add(2395571836u32);
    let mut v4044: u32 = v4043.wrapping_sub(v4042);
    let mut v4045: u32 = v4044 ^ 1590237049u32;
    let mut v4046: u32 = v4045 << 1 as u64;
    let mut v4047: u32 = v4046 & 2147493512u32;
    let mut v4048: u32 = v4045.wrapping_add(3427956548u32);
    let mut v4049: u32 = v4048.wrapping_sub(v4047);
    let mut v4050: u32 = v3996 << 1 as u64;
    let mut v4051: u32 = v4050.wrapping_add(72u32);
    let mut v4052: u32 = v4051 & 980u32;
    let mut v4053: u64 = temari_payload_read_sized::<8>(ctx, (*s).v728);
    let mut v4054: u64 = v4053 >> 22 as u64;
    let mut v4055: u64 = v4054 & (1020 as u64);
    let mut v4056: u64 = v4055 ^ (264 as u64);
    let mut v4057: u64 = v4056.wrapping_add(v4027);
    let mut v4058: u64 = temari_payload_read_sized::<4>(ctx, v4057);
    let mut v4059: u32 = v4058 as u32;
    let mut v4060: u32 = v4059.wrapping_mul(2467934559u32);
    let mut v4061: u32 = v4059.wrapping_mul(3367614u32);
    let mut v4062: u32 = v4061.wrapping_add(26852046u32);
    let mut v4063: u32 = v4062 & 28208174u32;
    let mut v4064: u32 = v4049 ^ 475194993u32;
    let mut v4065: u64 = v4064 as u64;
    let mut v4066: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v4067: u64 = v4065 << 2 as u64;
    let mut v4068: u64 = v4067.wrapping_add((*s).v3972);
    let mut v4069: u64 = temari_payload_read_sized::<4>(ctx, v4068);
    let mut v4070: u64 = v4069 ^ v4066;
    let mut v4071: u64 = v4070 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v669, v4071);
    let mut v4073: u32 = (v3833 as u64 >> 8 as u64)
        as u32;
    let mut v4074: u32 = v4073 & 255u32;
    let mut v4075: u32 = v4074 ^ 3622567713u32;
    let mut v4076: u32 = (v3833 as u64 >> 7 as u64)
        as u32;
    let mut v4077: u32 = v4076 & 508u32;
    let mut v4078: u32 = v4077 ^ 444u32;
    let mut v4079: u32 = v4078.wrapping_add(v4075);
    let mut v4080: u64 = temari_payload_read_sized::<4>(ctx, (*s).v875);
    let mut v4081: u32 = v4080 as u32;
    let mut v4082: u32 = (v4081 as u64 >> 16 as u64)
        as u32;
    let mut v4083: u32 = v4082 & 255u32;
    let mut v4084: u32 = v4083 ^ 192u32;
    let mut v4085: u32 = v4084 << 1 as u64;
    let mut v4086: u32 = v4085 & 334u32;
    let mut v4087: u32 = v4084.wrapping_add(250546599u32);
    let mut v4088: u32 = v4087.wrapping_sub(v4086);
    let mut v4089: u32 = v4088 ^ 116340850u32;
    let mut v4090: u32 = v4089 << 1 as u64;
    let mut v4091: u32 = v4090 & 6690u32;
    let mut v4092: u32 = v4089.wrapping_add(35589393u32);
    let mut v4093: u32 = v4092.wrapping_sub(v4091);
    let mut v4094: u32 = v4074 ^ 186u32;
    let mut v4095: u32 = v4094 << 1 as u64;
    let mut v4096: u32 = v4095 & 232u32;
    let mut v4097: u32 = v4094.wrapping_add(3863525748u32);
    let mut v4098: u32 = v4097.wrapping_sub(v4096);
    let mut v4099: u32 = v4098 ^ 669288725u32;
    let mut v4100: u32 = v4099 << 1 as u64;
    let mut v4101: u32 = v4100 & 2152218658u32;
    let mut v4102: u32 = v4099.wrapping_add(4167426065u32);
    let mut v4103: u32 = v4102.wrapping_sub(v4101);
    let mut v4104: u32 = v4025 ^ 243u32;
    let mut v4105: u32 = v4104 << 1 as u64;
    let mut v4106: u32 = v4105 & 230u32;
    let mut v4107: u32 = v4104.wrapping_add(1370599283u32);
    let mut v4108: u32 = v4107.wrapping_sub(v4106);
    let mut v4109: u32 = v4108 ^ 293712747u32;
    let mut v4110: u32 = v4109 << 1 as u64;
    let mut v4111: u32 = v4110 & 2119148u32;
    let mut v4112: u32 = v4109.wrapping_add(597027574u32);
    let mut v4113: u32 = v4112.wrapping_sub(v4111);
    let mut v4114: u32 = v4009 ^ 653250204u32;
    let mut v4115: u64 = v4114 as u64;
    let mut v4116: u32 = v4034.wrapping_add(808343652u32);
    let mut v4117: u32 = v4116.wrapping_sub(v4037);
    let mut v4118: u32 = v4117 ^ 2267120413u32;
    let mut v4119: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4118 as u64
    } else {
        (v4118 as u64)
            << (24 as u64 & 31 as u64)
            | v4118 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4120: u64 = v4115 << 2 as u64;
    let mut v4121: u64 = v4120.wrapping_add((*s).v3972);
    let mut v4122: u64 = temari_payload_read_sized::<4>(ctx, v4121);
    let mut v4123: u32 = v4122 as u32;
    let mut v4124: u32 = v4017 ^ v4023;
    let mut v4125: u32 = v4124 ^ 3925328153u32;
    let mut v4126: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4125 as u64
    } else {
        (v4125 as u64)
            << (8 as u64 & 31 as u64)
            | v4125 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4127: u32 = v3996.wrapping_add(621067278u32);
    let mut v4128: u32 = v4127.wrapping_sub(v4052);
    let mut v4129: u32 = v4025 ^ 111u32;
    let mut v4130: u32 = v4129 << 1 as u64;
    let mut v4131: u32 = v4130 & 450u32;
    let mut v4132: u32 = v4129.wrapping_add(2060513u32);
    let mut v4133: u32 = v4132.wrapping_sub(v4131);
    let mut v4134: u32 = v4133 ^ 940160u32;
    let mut v4135: u32 = v4134 << 1 as u64;
    let mut v4136: u32 = v4135 & 2112032u32;
    let mut v4137: u32 = v4134.wrapping_add(1716821264u32);
    let mut v4138: u32 = v4137.wrapping_sub(v4136);
    let mut v4139: u32 = v4079 << 1 as u64;
    let mut v4140: u32 = v4139.wrapping_add(1344798724u32);
    let mut v4141: u32 = v4140 ^ 996278255u32;
    let mut v4142: u32 = v4140 << 1 as u64;
    let mut v4143: u32 = v4142 & 918814684u32;
    let mut v4144: u32 = v4143.wrapping_add(v4141);
    let mut v4145: u32 = v4144.wrapping_add(1038603815u32);
    let mut v4146: u32 = v4144 << 1 as u64;
    let mut v4147: u32 = v4146.wrapping_add(2077207630u32);
    let mut v4148: u32 = v4147 & 1074827384u32;
    let mut v4149: u32 = v4145 & 554191484u32;
    let mut v4150: u32 = v4149 ^ 153092801u32;
    let mut v4151: u32 = v4079.wrapping_add(1848450442u32);
    let mut v4152: u32 = v4151.wrapping_sub(v4148);
    let mut v4153: u32 = v4152.wrapping_add(v4150);
    let mut v4154: u32 = v4153 << 1 as u64;
    let mut v4155: u32 = v4154 & 973972182u32;
    let mut v4156: u32 = v4103 ^ 969527363u32;
    let mut v4157: u64 = v4156 as u64;
    let mut v4158: u32 = v4153.wrapping_add(486986091u32);
    let mut v4159: u32 = v4158.wrapping_sub(v4155);
    let mut v4160: u64 = v4157 << 2 as u64;
    let mut v4161: u64 = v4160.wrapping_add((*s).v3972);
    let mut v4162: u64 = temari_payload_read_sized::<4>(ctx, v4161);
    let mut v4163: u32 = v4162 as u32;
    let mut v4164: u32 = v4093 ^ 169819372u32;
    let mut v4165: u64 = v4164 as u64;
    let mut v4166: u64 = v4165 << 2 as u64;
    let mut v4167: u64 = v4166.wrapping_add(v4027);
    let mut v4168: u64 = temari_payload_read_sized::<4>(ctx, v4167);
    let mut v4169: u32 = v4168 as u32;
    let mut v4170: u32 = v4169.wrapping_mul(2467934559u32);
    let mut v4171: u32 = v4169.wrapping_mul(640901822u32);
    let mut v4172: u32 = v4171.wrapping_add(4187601614u32);
    let mut v4173: u32 = v4172 & 2466239428u32;
    let mut v4174: u32 = v4138 ^ 1715844500u32;
    let mut v4175: u64 = v4174 as u64;
    let mut v4176: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    (*s).v4177 = v4176
        .wrapping_add(18446744072407133202 as u64);
    let mut v4178: u64 = v4175 << 2 as u64;
    let mut v4179: u64 = (*s).v4177.wrapping_add(v4178);
    let mut v4180: u64 = temari_payload_read_sized::<4>(ctx, v4179);
    let mut v4181: u32 = v4180 as u32;
    let mut v4182: u32 = v4159 ^ v4163;
    let mut v4183: u32 = v4182 ^ 1037668348u32;
    let mut v4184: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4183 as u64
    } else {
        (v4183 as u64)
            << (24 as u64 & 31 as u64)
            | v4183 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4185: u32 = v4184 << 1 as u64;
    let mut v4186: u32 = v4185 & 438208050u32;
    let mut v4187: u32 = v4184.wrapping_add(219104025u32);
    let mut v4188: u32 = v4187.wrapping_sub(v4186);
    let mut v4189: u32 = v4060.wrapping_add(4255388542u32);
    let mut v4190: u32 = v4189.wrapping_sub(v4063);
    let mut v4191: u32 = v4190 ^ 3029848055u32;
    let mut v4192: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4191 as u64
    } else {
        (v4191 as u64)
            << (8 as u64 & 31 as u64)
            | v4191 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4193: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v4194: u32 = v4193 as u32;
    let mut v4195: u32 = v4194 ^ 1707266201u32;
    let mut v4196: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4195 as u64
    } else {
        (v4195 as u64)
            << (16 as u64 & 31 as u64)
            | v4195 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4197: u32 = v4170.wrapping_add(1179436873u32);
    let mut v4198: u32 = v4197.wrapping_sub(v4173);
    let mut v4199: u32 = v4113 ^ v4181;
    let mut v4200: u32 = v4199 ^ 2320643906u32;
    let mut v4201: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v4200 as u64
    } else {
        (v4200 as u64)
            << (30 as u64 & 31 as u64)
            | v4200 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4202: u32 = v4192 ^ v4188;
    let mut v4203: u32 = v4202 ^ v4198;
    let mut v4204: u32 = v4203 ^ 1148234491u32;
    (*s).v4205 = temari_payload_read_sized::<8>(ctx, (*s).v884);
    (*s).v4206 = (*s).v4205 as u32;
    (*s).v4207 = (*s).v4205 & (4294967295 as u64);
    let mut v4208: u64 = (*s).v4207 >> 24 as u64;
    let mut v4209: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v4204 as u64
    } else {
        (v4204 as u64)
            << (14 as u64 & 31 as u64)
            | v4204 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4210: u32 = v4201 ^ v4209;
    let mut v4211: u32 = v4210 ^ 223559515u32;
    (*s).v4212 = (if 18 as u64 & 31 as u64
        == 0 as u64
    {
        v4211 as u64
    } else {
        (v4211 as u64)
            << (18 as u64 & 31 as u64)
            | v4211 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4213: u64 = v4208 ^ (171 as u64);
    let mut v4214: u64 = v4213 << 1 as u64;
    let mut v4215: u64 = v4214
        .wrapping_add(1558 as u64);
    let mut v4216: u64 = v4215 & (2928 as u64);
    let mut v4217: u64 = v4216 ^ (3606982655 as u64);
    let mut v4218: u64 = v4217.wrapping_add(v4213);
    let mut v4219: u32 = v4218 as u32;
    (*s).v4220 = v4219.wrapping_add(880208068u32);
    let mut v4221: u64 = v4208 << 2 as u64;
    let mut v4222: u64 = v4221 ^ (1012 as u64);
    let mut v4223: u64 = v4222.wrapping_add((*s).v3972);
    let mut v4224: u64 = temari_payload_read_sized::<4>(ctx, v4223);
    (*s).v4225 = v4224 as u32;
    let mut v4226: u32 = v4126 ^ v4128;
    let mut v4227: u32 = v4226 ^ v4119;
    let mut v4228: u32 = v4227 ^ v4123;
    (*s).v4229 = v4228 ^ v4196;
    let mut v4230: u32 = ((*s).v4212 as u64 >> 8 as u64)
        as u32;
    let mut v4231: u32 = v4230 & 255u32;
    let mut v4232: u32 = v4231 ^ 2142205730u32;
    let mut v4233: u32 = ((*s).v4212 as u64 >> 7 as u64)
        as u32;
    let mut v4234: u32 = v4233 & 438u32;
    let mut v4235: u32 = v4234 ^ 434u32;
    let mut v4236: u32 = v4235.wrapping_add(v4232);
    let mut v4237: u32 = v4236 << 1 as u64;
    let mut v4238: u32 = v4237.wrapping_add(1632u32);
    let mut v4239: u32 = v4238 & 2358u32;
    let mut v4240: u32 = v4239 ^ 3489087487u32;
    let mut v4241: u32 = v4236.wrapping_add(3053246412u32);
    (*s).v4242 = v4241.wrapping_add(v4240);
    let mut v4243: u32 = v4231 ^ 166u32;
    let mut v4244: u32 = v4243 << 1 as u64;
    let mut v4245: u32 = v4244 & 382u32;
    let mut v4246: u32 = v4243.wrapping_add(985208511u32);
    let mut v4247: u32 = v4246.wrapping_sub(v4245);
    let mut v4248: u32 = v4247 ^ 448377777u32;
    let mut v4249: u32 = v4248 << 1 as u64;
    let mut v4250: u32 = v4249 & 1348u32;
    let mut v4251: u32 = v4248.wrapping_add(1409368738u32);
    (*s).v4252 = v4251.wrapping_sub(v4250);
    let mut v4253: u64 = temari_payload_read_sized::<8>(ctx, (*s).v679);
    let mut v4254: u32 = v4253 as u32;
    let mut v4255: u32 = (v4254 as u64 >> 16 as u64)
        as u32;
    let mut v4256: u32 = v4255 & 255u32;
    let mut v4257: u32 = v4256 ^ 217u32;
    let mut v4258: u32 = v4257 << 1 as u64;
    let mut v4259: u32 = v4258 & 30u32;
    let mut v4260: u32 = v4257.wrapping_add(3309071u32);
    let mut v4261: u32 = v4260.wrapping_sub(v4259);
    let mut v4262: u32 = v4261 ^ 1726735u32;
    let mut v4263: u32 = v4262 << 1 as u64;
    let mut v4264: u32 = v4263 & 4198208u32;
    let mut v4265: u32 = v4262.wrapping_add(882907040u32);
    (*s).v4266 = v4265.wrapping_sub(v4264);
    let mut v4267: u32 = v4256 ^ 42u32;
    let mut v4268: u32 = (v4254 as u64 >> 15 as u64)
        as u32;
    let mut v4269: u32 = v4268 & 2u32;
    let mut v4270: u32 = v4267.wrapping_sub(v4269);
    let mut v4271: u32 = v4270.wrapping_add(912461569u32);
    let mut v4272: u32 = v4271 ^ 511249653u32;
    let mut v4273: u32 = v4272 << 1 as u64;
    (*s).v4274 = v4273 & 1345467894u32;
    (*s).v4275 = v4272.wrapping_add(1763252987u32);
    return 3 as u32;
}

