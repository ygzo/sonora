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
pub(crate) unsafe fn temari_payload_block_43ad19_chunk_2(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_43ad19_state,
) -> u32 {
    let mut v2839: u64 = (*s)
        .v2664
        .wrapping_add(1880635689 as u64);
    let mut v2840: u64 = v2839.wrapping_sub((*s).v2838);
    let mut v2841: u32 = ((*s).v2737 as u64 >> 8 as u64)
        as u32;
    let mut v2842: u32 = v2841 & 255u32;
    let mut v2843: u64 = v2842 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v775, v2843);
    let mut v2845: u64 = v2840 & (4294967295 as u64);
    let mut v2846: u64 = v2845 ^ (1880635689 as u64);
    let mut v2847: u64 = temari_payload_read_sized::<4>(ctx, (*s).v687);
    let mut v2848: u64 = v2847 & (31 as u64);
    let mut v2849: u64 = v2848 ^ (16 as u64);
    let mut v2850: u64 = v2846 >> v2849;
    let mut v2851: u32 = v2850 as u32;
    let mut v2852: u32 = ((*s).v2825 as u64 >> 14 as u64)
        as u32;
    let mut v2853: u32 = v2852 & 1020u32;
    let mut v2854: u32 = v2853 ^ 832u32;
    let mut v2855: u64 = v2854 as u64;
    let mut v2856: u64 = (*s).v2141.wrapping_add(v2855);
    let mut v2857: u64 = temari_payload_read_sized::<4>(ctx, v2856);
    let mut v2858: u64 = v2857 & (4294959104 as u64);
    let mut v2859: u64 = v2857 << 32 as u64;
    let mut v2860: u64 = v2859 | v2858;
    let mut v2861: u64 = v2860 >> 13 as u64;
    let mut v2862: u32 = v2861 as u32;
    let mut v2863: u32 = v2862 ^ 3141651579u32;
    let mut v2864: u64 = temari_payload_read_sized::<4>(ctx, (*s).v693);
    let mut v2865: u64 = v2864 >> 6 as u64;
    let mut v2866: u64 = v2865 & (1020 as u64);
    let mut v2867: u64 = v2866 ^ (908 as u64);
    let mut v2868: u64 = v2867.wrapping_add((*s).v2141);
    let mut v2869: u64 = temari_payload_read_sized::<4>(ctx, v2868);
    let mut v2870: u32 = (v2863 as u64 >> 2 as u64)
        as u32;
    let mut v2871: u32 = (v2863 as u64 >> 1 as u64)
        as u32;
    let mut v2872: u32 = v2863 & 3573283440u32;
    let mut v2873: u32 = v2871.wrapping_sub(v2872);
    let mut v2874: u32 = v2873.wrapping_add(1786641720u32);
    let mut v2875: u32 = v2871 & 1239316572u32;
    let mut v2876: u32 = (*s).v2737 << 2 as u64;
    let mut v2877: u32 = v2876 & 1020u32;
    let mut v2878: u32 = v2877 ^ 1016u32;
    let mut v2879: u64 = v2878 as u64;
    let mut v2880: u64 = (*s).v2141.wrapping_add(v2879);
    let mut v2881: u64 = temari_payload_read_sized::<4>(ctx, v2880);
    let mut v2882: u32 = ((*s).v2737 as u64 >> 22 as u64)
        as u32;
    let mut v2883: u32 = v2882 & 1020u32;
    let mut v2884: u32 = v2883 ^ 820u32;
    let mut v2885: u64 = v2884 as u64;
    let mut v2886: u64 = (*s).v2141.wrapping_add(v2885);
    let mut v2887: u64 = temari_payload_read_sized::<4>(ctx, v2886);
    let mut v2888: u64 = v2887 & (4294959104 as u64);
    let mut v2889: u64 = v2881 << 32 as u64;
    let mut v2890: u64 = v2881 & (4294959104 as u64);
    let mut v2891: u64 = v2889 | v2890;
    let mut v2892: u64 = v2891 >> 13 as u64;
    let mut v2893: u32 = v2892 as u32;
    let mut v2894: u32 = v2893 ^ 3141651579u32;
    let mut v2895: u32 = (v2894 as u64 >> 2 as u64)
        as u32;
    let mut v2896: u32 = (v2894 as u64 >> 1 as u64)
        as u32;
    let mut v2897: u32 = v2896 & 1330614228u32;
    let mut v2898: u32 = v2894 & 2012620216u32;
    let mut v2899: u32 = v2896.wrapping_sub(v2898);
    let mut v2900: u32 = v2899.wrapping_add(1006310108u32);
    let mut v2901: u64 = v2869 << 32 as u64;
    let mut v2902: u64 = v2869 & (4294959104 as u64);
    let mut v2903: u64 = v2901 | v2902;
    let mut v2904: u64 = v2903 >> 13 as u64;
    let mut v2905: u32 = v2904 as u32;
    let mut v2906: u32 = v2905 ^ 3141651579u32;
    let mut v2907: u32 = (v2906 as u64 >> 2 as u64)
        as u32;
    let mut v2908: u32 = (v2906 as u64 >> 1 as u64)
        as u32;
    let mut v2909: u32 = v2908 & 413949476u32;
    let mut v2910: u32 = v2907.wrapping_add(206974738u32);
    let mut v2911: u32 = v2910.wrapping_sub(v2909);
    let mut v2912: u32 = v2906 & 1412096642u32;
    let mut v2913: u32 = v2908.wrapping_sub(v2912);
    let mut v2914: u32 = v2913.wrapping_add(706048321u32);
    let mut v2915: u64 = v2887 << 32 as u64;
    let mut v2916: u64 = v2915 | v2888;
    let mut v2917: u64 = v2916 >> 13 as u64;
    let mut v2918: u32 = v2917 as u32;
    let mut v2919: u32 = v2918 ^ 3141651579u32;
    let mut v2920: u32 = (*s).v2836 ^ 1869769061u32;
    let mut v2921: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2920 as u64
    } else {
        (v2920 as u64)
            << (8 as u64 & 31 as u64)
            | v2920 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2922: u32 = v2895.wrapping_add(665307114u32);
    let mut v2923: u32 = v2922.wrapping_sub(v2897);
    let mut v2924: u32 = (v2919 as u64 >> 1 as u64)
        as u32;
    let mut v2925: u32 = v2919 & 1434766430u32;
    let mut v2926: u32 = v2924.wrapping_sub(v2925);
    let mut v2927: u32 = v2926.wrapping_add(717383215u32);
    let mut v2928: u32 = (v2919 as u64 >> 2 as u64)
        as u32;
    let mut v2929: u32 = v2924 & 1775530522u32;
    let mut v2930: u32 = v2870.wrapping_add(1693400110u32);
    let mut v2931: u32 = v2930.wrapping_sub(v2875);
    let mut v2932: u32 = v2911 ^ v2914;
    let mut v2933: u32 = v2932 ^ v2905;
    let mut v2934: u32 = v2933 ^ 2679275994u32;
    let mut v2935: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2934 as u64
    } else {
        (v2934 as u64)
            << (24 as u64 & 31 as u64)
            | v2934 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2936: u32 = v2923 ^ v2900;
    let mut v2937: u32 = v2936 ^ v2893;
    let mut v2938: u32 = v2937 ^ 2779581119u32;
    let mut v2939: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2938 as u64
    } else {
        (v2938 as u64)
            << (16 as u64 & 31 as u64)
            | v2938 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2940: u32 = v2921 ^ v2874;
    let mut v2941: u32 = v2940 ^ v2931;
    let mut v2942: u32 = v2941 ^ v2935;
    let mut v2943: u32 = v2942 ^ v2939;
    let mut v2944: u32 = v2943 ^ v2863;
    let mut v2945: u64 = v2944 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v683, v2945);
    let mut v2947: u32 = v2928.wrapping_add(1961507085u32);
    let mut v2948: u32 = v2947.wrapping_sub(v2929);
    let mut v2949: u64 = temari_payload_read_sized::<4>(ctx, (*s).v923);
    let mut v2950: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v2951: u64 = v2950
        .wrapping_add(18446744072932022513 as u64);
    let mut v2952: u64 = v2949 >> 14 as u64;
    let mut v2953: u64 = v2952 & (1020 as u64);
    let mut v2954: u64 = v2953 ^ (520 as u64);
    let mut v2955: u64 = v2954.wrapping_add(v2951);
    let mut v2956: u64 = temari_payload_read_sized::<4>(ctx, v2955);
    let mut v2957: u32 = ((*s).v2825 as u64 >> 6 as u64)
        as u32;
    let mut v2958: u32 = v2957 & 1020u32;
    let mut v2959: u32 = v2958 ^ 52u32;
    let mut v2960: u64 = v2959 as u64;
    let mut v2961: u64 = v2951.wrapping_add(v2960);
    let mut v2962: u64 = temari_payload_read_sized::<4>(ctx, v2961);
    let mut v2963: u64 = temari_payload_read_sized::<8>(ctx, (*s).v897);
    let mut v2964: u64 = temari_payload_read_sized::<4>(ctx, (*s).v693);
    let mut v2965: u64 = v2964 >> 22 as u64;
    let mut v2966: u64 = v2965 & (1020 as u64);
    let mut v2967: u64 = v2966 ^ (684 as u64);
    let mut v2968: u64 = v2967.wrapping_add((*s).v2141);
    let mut v2969: u64 = temari_payload_read_sized::<4>(ctx, v2968);
    let mut v2970: u32 = v2851 << 1 as u64;
    let mut v2971: u32 = v2970 & 3878239612u32;
    let mut v2972: u32 = v2851.wrapping_add(1939119806u32);
    let mut v2973: u32 = v2972.wrapping_sub(v2971);
    let mut v2974: u32 = v2973 ^ 1939119806u32;
    let mut v2975: u32 = v2963 as u32;
    let mut v2976: u32 = v2975 << 19 as u64;
    let mut v2977: u32 = v2976 ^ 3141533696u32;
    let mut v2978: u32 = v2977 << 1 as u64;
    let mut v2979: u32 = v2978 & 37748736u32;
    let mut v2980: u32 = v2977.wrapping_add(18969477u32);
    let mut v2981: u32 = v2980.wrapping_sub(v2979);
    let mut v2982: u32 = v2981 ^ 18969477u32;
    let mut v2983: u32 = v2982 | v2974;
    let mut v2984: u32 = v2983 << 1 as u64;
    let mut v2985: u32 = v2984 & 799701688u32;
    let mut v2986: u32 = v2983.wrapping_sub(v2985);
    let mut v2987: u32 = v2986.wrapping_add(399850844u32);
    let mut v2988: u32 = (v2987 as u64 >> 2 as u64)
        as u32;
    let mut v2989: u32 = (v2987 as u64 >> 1 as u64)
        as u32;
    let mut v2990: u32 = v2948 ^ v2927;
    let mut v2991: u32 = v2990 ^ v2918;
    let mut v2992: u32 = v2991 ^ 3889791147u32;
    let mut v2993: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2992 as u64
    } else {
        (v2992 as u64)
            << (8 as u64 & 31 as u64)
            | v2992 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2994: u64 = v2956 << 32 as u64;
    let mut v2995: u64 = v2956 & (4294950912 as u64);
    let mut v2996: u64 = v2994 | v2995;
    let mut v2997: u64 = v2996 >> 14 as u64;
    let mut v2998: u32 = v2997 as u32;
    let mut v2999: u32 = v2998 ^ 3072118376u32;
    let mut v3000: u32 = v2999 << 2 as u64;
    let mut v3001: u32 = v2999 << 3 as u64;
    let mut v3002: u32 = v3001 & 2770930080u32;
    let mut v3003: u32 = v3000.wrapping_add(1385465041u32);
    let mut v3004: u32 = v3003.wrapping_sub(v3002);
    let mut v3005: u64 = v2962 << 32 as u64;
    let mut v3006: u64 = v2962 & (4294950912 as u64);
    let mut v3007: u64 = v3005 | v3006;
    let mut v3008: u64 = v3007 >> 14 as u64;
    let mut v3009: u32 = v3008 as u32;
    let mut v3010: u32 = v3009 ^ 3072118376u32;
    let mut v3011: u32 = v3010 << 2 as u64;
    let mut v3012: u32 = v3010 << 3 as u64;
    let mut v3013: u32 = v3012 & 1993024640u32;
    let mut v3014: u32 = v3011.wrapping_add(996512320u32);
    let mut v3015: u32 = v3014.wrapping_sub(v3013);
    let mut v3016: u32 = v3015 ^ v3009;
    let mut v3017: u32 = v3016 ^ 458022382u32;
    let mut v3018: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3017 as u64
    } else {
        (v3017 as u64)
            << (24 as u64 & 31 as u64)
            | v3017 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3019: u32 = v2988 ^ v2989;
    let mut v3020: u32 = v3019 ^ v2987;
    let mut v3021: u32 = v3020 ^ 461045591u32;
    let mut v3022: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3021 as u64
    } else {
        (v3021 as u64)
            << (16 as u64 & 31 as u64)
            | v3021 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3023: u32 = v3004 ^ v2993;
    let mut v3024: u32 = v3023 ^ v3018;
    let mut v3025: u32 = v3024 ^ v3022;
    let mut v3026: u32 = v3025 ^ v2999;
    let mut v3027: u64 = v3026 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v928, v3027);
    let mut v3029: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v3030: u32 = ((*s).v2737 as u64 >> 14 as u64)
        as u32;
    let mut v3031: u32 = v3030 & 1020u32;
    let mut v3032: u32 = v3031 ^ 16u32;
    let mut v3033: u64 = v3032 as u64;
    let mut v3034: u64 = v3033
        .wrapping_add(18446744072930769706 as u64);
    let mut v3035: u64 = v3034.wrapping_add(v3029);
    let mut v3036: u64 = temari_payload_read_sized::<4>(ctx, v3035);
    let mut v3037: u64 = temari_payload_read_sized::<8>(ctx, (*s).v900);
    let mut v3038: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v3039: u64 = v3038
        .wrapping_add(18446744072458567470 as u64);
    let mut v3040: u64 = v3037 << 2 as u64;
    let mut v3041: u64 = v3040
        & (17179869180 as u64);
    let mut v3042: u64 = v3041 ^ (712 as u64);
    let mut v3043: u64 = v3039.wrapping_add(v3042);
    let mut v3044: u64 = temari_payload_read_sized::<4>(ctx, v3043);
    let mut v3045: u32 = (*s).v2825 << 2 as u64;
    let mut v3046: u32 = v3045 & 1020u32;
    let mut v3047: u32 = v3046 ^ 156u32;
    let mut v3048: u64 = v3047 as u64;
    let mut v3049: u64 = v2951.wrapping_add(v3048);
    let mut v3050: u64 = temari_payload_read_sized::<4>(ctx, v3049);
    let mut v3051: u64 = temari_payload_read_sized::<4>(ctx, (*s).v693);
    let mut v3052: u32 = ((*s).v2825 as u64 >> 22 as u64)
        as u32;
    let mut v3053: u32 = v3052 & 1020u32;
    let mut v3054: u32 = v3053 ^ 244u32;
    let mut v3055: u64 = v3054 as u64;
    let mut v3056: u64 = v2951.wrapping_add(v3055);
    let mut v3057: u64 = temari_payload_read_sized::<4>(ctx, v3056);
    let mut v3058: u64 = v3050 << 32 as u64;
    let mut v3059: u64 = v3050 & (4294950912 as u64);
    let mut v3060: u64 = v3058 | v3059;
    let mut v3061: u64 = v3060 >> 14 as u64;
    let mut v3062: u32 = v3061 as u32;
    let mut v3063: u32 = v3062 ^ 3072118376u32;
    let mut v3064: u32 = v3063 << 2 as u64;
    let mut v3065: u32 = v3063 << 3 as u64;
    let mut v3066: u32 = v3065 & 679573712u32;
    let mut v3067: u32 = v3064.wrapping_add(339786859u32);
    let mut v3068: u32 = v3067.wrapping_sub(v3066);
    let mut v3069: u32 = v3051 as u32;
    let mut v3070: u32 = (v3069 as u64 >> 16 as u64)
        as u32;
    let mut v3071: u32 = v3070 & 255u32;
    let mut v3072: u32 = v3044 as u32;
    let mut v3073: u32 = v3072 ^ 488623530u32;
    let mut v3074: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3073 as u64
    } else {
        (v3073 as u64)
            << (24 as u64 & 31 as u64)
            | v3073 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3075: u64 = v2969 << 32 as u64;
    let mut v3076: u64 = v2969 & (4294959104 as u64);
    let mut v3077: u64 = v3075 | v3076;
    let mut v3078: u64 = v3077 >> 13 as u64;
    let mut v3079: u32 = v3078 as u32;
    let mut v3080: u32 = v3079 ^ 3141651579u32;
    let mut v3081: u32 = (v3080 as u64 >> 1 as u64)
        as u32;
    let mut v3082: u32 = v3080 & 2037402696u32;
    let mut v3083: u32 = v3081.wrapping_sub(v3082);
    let mut v3084: u32 = v3083.wrapping_add(1018701348u32);
    let mut v3085: u32 = (v3080 as u64 >> 2 as u64)
        as u32;
    let mut v3086: u32 = v3081 & 260268796u32;
    let mut v3087: u32 = v3085.wrapping_add(130134398u32);
    let mut v3088: u32 = v3087.wrapping_sub(v3086);
    let mut v3089: u32 = v3088 ^ v3084;
    let mut v3090: u32 = v3089 ^ v3079;
    let mut v3091: u32 = v3090 ^ 2189969619u32;
    let mut v3092: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3091 as u64
    } else {
        (v3091 as u64)
            << (8 as u64 & 31 as u64)
            | v3091 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3093: u32 = v3036 as u32;
    let mut v3094: u32 = v3093 << 1 as u64;
    let mut v3095: u32 = v3094.wrapping_add(3691995686u32);
    let mut v3096: u32 = v3095 & 2920431462u32;
    let mut v3097: u32 = v3093.wrapping_add(1158729926u32);
    let mut v3098: u32 = v3097.wrapping_sub(v3096);
    let mut v3099: u32 = v3071 ^ 160u32;
    let mut v3100: u32 = v3099 << 1 as u64;
    let mut v3101: u32 = v3100 & 450u32;
    let mut v3102: u32 = v3099.wrapping_add(404718817u32);
    let mut v3103: u32 = v3102.wrapping_sub(v3101);
    let mut v3104: u32 = v3068 ^ v3062;
    let mut v3105: u32 = v3104 ^ 879358917u32;
    let mut v3106: u32 = v3103 ^ 152814821u32;
    let mut v3107: u32 = v3106 << 1 as u64;
    let mut v3108: u32 = v3107 & 536906450u32;
    let mut v3109: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3105 as u64
    } else {
        (v3105 as u64)
            << (16 as u64 & 31 as u64)
            | v3105 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3110: u32 = v3106.wrapping_add(988470633u32);
    let mut v3111: u32 = v3110.wrapping_sub(v3108);
    let mut v3112: u32 = v3074 ^ v3098;
    let mut v3113: u32 = v3112 ^ v3092;
    let mut v3114: u32 = v3113 ^ v3109;
    let mut v3115: u64 = v3114 as u64;
    let mut v3116: u32 = v3111 ^ 737058271u32;
    let mut v3117: u64 = v3116 as u64;
    let mut v3118: u64 = v3117 << 2 as u64;
    let mut v3119: u64 = v3118.wrapping_add(v2951);
    let mut v3120: u64 = temari_payload_read_sized::<4>(ctx, v3119);
    let mut v3121: u64 = v3120 & (4294950912 as u64);
    let mut v3122: u64 = v3057 << 32 as u64;
    let mut v3123: u64 = v3057 & (4294950912 as u64);
    let mut v3124: u64 = v3122 | v3123;
    let mut v3125: u64 = v3124 >> 14 as u64;
    let mut v3126: u32 = v3125 as u32;
    let mut v3127: u32 = v3126 ^ 3072118376u32;
    let mut v3128: u32 = v3127 << 2 as u64;
    let mut v3129: u32 = v3127 << 3 as u64;
    let mut v3130: u32 = v3129 & 1723448960u32;
    let mut v3131: u32 = v3128.wrapping_add(861724482u32);
    let mut v3132: u32 = v3131.wrapping_sub(v3130);
    let mut v3133: u32 = v3132 ^ v3127;
    let mut v3134: u32 = v3133 << 8 as u64;
    let mut v3135: u32 = v3134 ^ 1767801856u32;
    let mut v3136: u32 = v3135 << 1 as u64;
    let mut v3137: u32 = v3136 & 2815753728u32;
    let mut v3138: u32 = v3135.wrapping_add(1407876973u32);
    let mut v3139: u32 = v3138.wrapping_sub(v3137);
    let mut v3140: u64 = v3120 << 32 as u64;
    let mut v3141: u64 = v3140 | v3121;
    let mut v3142: u64 = v3141 >> 14 as u64;
    let mut v3143: u32 = v3142 as u32;
    let mut v3144: u32 = v3143 ^ 3072118376u32;
    let mut v3145: u32 = v3144 << 3 as u64;
    let mut v3146: u32 = v3145 & 2201766408u32;
    let mut v3147: u32 = v3144 << 2 as u64;
    let mut v3148: u32 = (v3133 as u64 >> 24 as u64)
        as u32;
    let mut v3149: u32 = v3148 ^ 4017420111u32;
    let mut v3150: u32 = (v3133 as u64 >> 23 as u64)
        as u32;
    let mut v3151: u32 = v3150 & 470u32;
    let mut v3152: u32 = v3151 ^ 320u32;
    let mut v3153: u32 = v3139 ^ 3555360621u32;
    let mut v3154: u32 = v3149.wrapping_add(2425030677u32);
    let mut v3155: u32 = v3154.wrapping_add(v3152);
    let mut v3156: u32 = v3155.wrapping_add(v3153);
    let mut v3157: u32 = v3156 << 1 as u64;
    let mut v3158: u32 = v3157 & 87828040u32;
    let mut v3159: u32 = v3147.wrapping_add(1100883206u32);
    let mut v3160: u32 = v3159.wrapping_sub(v3146);
    let mut v3161: u64 = temari_payload_read_sized::<8>(ctx, (*s).v775);
    let mut v3162: u64 = v3161 << 2 as u64;
    let mut v3163: u64 = v3162
        & (17179869180 as u64);
    let mut v3164: u64 = v3163 ^ (728 as u64);
    let mut v3165: u64 = v3164.wrapping_add(v2951);
    let mut v3166: u64 = temari_payload_read_sized::<4>(ctx, v3165);
    let mut v3167: u64 = temari_payload_read_sized::<8>(ctx, (*s).v761);
    let mut v3168: u64 = v3167 << 2 as u64;
    let mut v3169: u64 = v3168
        & (17179869180 as u64);
    let mut v3170: u64 = v3169 ^ (736 as u64);
    let mut v3171: u64 = v3170.wrapping_add((*s).v2141);
    let mut v3172: u64 = temari_payload_read_sized::<4>(ctx, v3171);
    let mut v3173: u64 = v3172 & (4294959104 as u64);
    let mut v3174: u64 = v3166 << 32 as u64;
    let mut v3175: u64 = v3166 & (4294950912 as u64);
    let mut v3176: u64 = v3174 | v3175;
    let mut v3177: u64 = v3176 >> 14 as u64;
    let mut v3178: u32 = v3177 as u32;
    let mut v3179: u32 = v3178 ^ 3072118376u32;
    let mut v3180: u32 = v3179 << 2 as u64;
    let mut v3181: u32 = v3179 << 3 as u64;
    let mut v3182: u32 = v3181 & 2061633024u32;
    let mut v3183: u32 = v3180.wrapping_add(1030816513u32);
    let mut v3184: u32 = v3183.wrapping_sub(v3182);
    let mut v3185: u64 = v3172 << 32 as u64;
    let mut v3186: u64 = v3185 | v3173;
    let mut v3187: u64 = v3186 >> 13 as u64;
    let mut v3188: u32 = v3187 as u32;
    let mut v3189: u32 = v3188 ^ 3141651579u32;
    let mut v3190: u32 = (v3189 as u64 >> 1 as u64)
        as u32;
    let mut v3191: u32 = v3189 & 393948858u32;
    temari_payload_write_sized::<4>(ctx, (*s).v923, v3115);
    let mut v3193: u32 = v3190.wrapping_sub(v3191);
    let mut v3194: u32 = v3193.wrapping_add(196974429u32);
    let mut v3195: u32 = (v3189 as u64 >> 2 as u64)
        as u32;
    let mut v3196: u32 = v3190 & 117533382u32;
    let mut v3197: u32 = v3195.wrapping_add(1132508515u32);
    let mut v3198: u32 = v3197.wrapping_sub(v3196);
    let mut v3199: u32 = v3198 ^ v3194;
    let mut v3200: u32 = v3199 ^ v3188;
    let mut v3201: u32 = v3200 ^ 4056743351u32;
    let mut v3202: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3201 as u64
    } else {
        (v3201 as u64)
            << (16 as u64 & 31 as u64)
            | v3201 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3203: u32 = v3184 ^ v3178;
    let mut v3204: u32 = v3203 ^ 492326063u32;
    let mut v3205: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3204 as u64
    } else {
        (v3204 as u64)
            << (24 as u64 & 31 as u64)
            | v3204 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3206: u32 = v3156.wrapping_add(43914020u32);
    let mut v3207: u32 = v3206.wrapping_sub(v3158);
    let mut v3208: u32 = v3160 ^ v3205;
    let mut v3209: u32 = v3208 ^ v3202;
    let mut v3210: u32 = v3209 ^ v3207;
    let mut v3211: u32 = v3210 ^ v3144;
    let mut v3212: u64 = temari_payload_read_sized::<4>(ctx, (*s).v683);
    let mut v3213: u64 = v3212 >> 22 as u64;
    let mut v3214: u64 = v3213 & (1020 as u64);
    let mut v3215: u64 = v3214 ^ (476 as u64);
    let mut v3216: u64 = v3215.wrapping_add(v2951);
    let mut v3217: u64 = temari_payload_read_sized::<4>(ctx, v3216);
    let mut v3218: u64 = v3217 & (4294950912 as u64);
    let mut v3219: u64 = v3217 << 32 as u64;
    let mut v3220: u64 = v3219 | v3218;
    let mut v3221: u64 = v3220 >> 14 as u64;
    let mut v3222: u32 = v3221 as u32;
    let mut v3223: u32 = v3222 ^ 3072118376u32;
    let mut v3224: u32 = v3223 << 3 as u64;
    let mut v3225: u32 = v3224 & 2397794768u32;
    let mut v3226: u32 = v3223 << 2 as u64;
    let mut v3227: u32 = v3226.wrapping_add(1198897387u32);
    let mut v3228: u32 = v3227.wrapping_sub(v3225);
    let mut v3229: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v3230: u64 = v3229
        .wrapping_add(18446744072458567470 as u64);
    let mut v3231: u32 = (v3211 as u64 >> 14 as u64)
        as u32;
    let mut v3232: u32 = v3231 & 1020u32;
    let mut v3233: u32 = v3232 ^ 220u32;
    let mut v3234: u64 = v3233 as u64;
    let mut v3235: u64 = v3230.wrapping_add(v3234);
    let mut v3236: u64 = temari_payload_read_sized::<4>(ctx, v3235);
    let mut v3237: u32 = v3236 as u32;
    let mut v3238: u32 = v3237 ^ 2298889249u32;
    let mut v3239: u32 = v3228 ^ v3222;
    let mut v3240: u32 = v3239 ^ 1734145861u32;
    let mut v3241: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3240 as u64
    } else {
        (v3240 as u64)
            << (8 as u64 & 31 as u64)
            | v3240 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3242: u32 = v3241 & v3238;
    let mut v3243: u32 = v3242 ^ 1613758720u32;
    let mut v3244: u32 = v3243 << 1 as u64;
    let mut v3245: u32 = v3244 & 247927098u32;
    let mut v3246: u32 = v3243.wrapping_sub(v3245);
    let mut v3247: u32 = v3241.wrapping_add(v3238);
    let mut v3248: u32 = v3247 ^ 4025470687u32;
    let mut v3249: u32 = v3247 << 1 as u64;
    let mut v3250: u32 = v3249 & 3755974078u32;
    let mut v3251: u32 = v3250.wrapping_add(v3248);
    let mut v3252: u32 = v3246 << 1 as u64;
    let mut v3253: u32 = v3252.wrapping_add(2395410746u32);
    let mut v3254: u32 = v3253 ^ 2975395012u32;
    let mut v3255: u32 = v3254.wrapping_add(2u32);
    let mut v3256: u32 = v3255 ^ 3882442101u32;
    let mut v3257: u32 = v3251.wrapping_add(v3256);
    let mut v3258: u32 = v3255 << 1 as u64;
    let mut v3259: u32 = v3258 & 3469916904u32;
    let mut v3260: u32 = v3257.wrapping_add(v3259);
    let mut v3261: u32 = v3260 << 1 as u64;
    let mut v3262: u32 = v3261.wrapping_add(1364043608u32);
    let mut v3263: u32 = v3262 & 1828131828u32;
    let mut v3264: u32 = (v3114 as u64 >> 6 as u64)
        as u32;
    let mut v3265: u32 = v3264 & 1020u32;
    let mut v3266: u32 = v3265 ^ 164u32;
    let mut v3267: u64 = v3266 as u64;
    let mut v3268: u64 = v3230.wrapping_add(v3267);
    let mut v3269: u64 = temari_payload_read_sized::<4>(ctx, v3268);
    let mut v3270: u32 = v3269 as u32;
    let mut v3271: u32 = v3270 ^ 488623530u32;
    let mut v3272: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3271 as u64
    } else {
        (v3271 as u64)
            << (24 as u64 & 31 as u64)
            | v3271 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3273: u32 = v3260.wrapping_add(1596087718u32);
    let mut v3274: u32 = v3273.wrapping_sub(v3263);
    let mut v3275: u32 = v3274 ^ v3272;
    let mut v3276: u64 = v3275 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v693, v3276);
    let mut v3278: u64 = temari_payload_read_sized::<4>(ctx, (*s).v928);
    let mut v3279: u32 = v3278 as u32;
    let mut v3280: u32 = v3279 & 255u32;
    let mut v3281: u32 = v3280 ^ 142u32;
    let mut v3282: u32 = v3281 << 1 as u64;
    let mut v3283: u32 = v3282 & 356u32;
    let mut v3284: u32 = v3281.wrapping_add(3231076530u32);
    let mut v3285: u32 = v3284.wrapping_sub(v3283);
    let mut v3286: u64 = v3285 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v897, v3286);
    let mut v3288: u32 = (v3211 as u64 >> 6 as u64)
        as u32;
    let mut v3289: u32 = v3288 & 1020u32;
    let mut v3290: u32 = v3289 ^ 660u32;
    let mut v3291: u64 = v3290 as u64;
    let mut v3292: u64 = v2951.wrapping_add(v3291);
    let mut v3293: u64 = temari_payload_read_sized::<4>(ctx, v3292);
    let mut v3294: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v3295: u64 = v3294
        .wrapping_add(18446744072930769706 as u64);
    let mut v3296: u64 = v3278 >> 22 as u64;
    let mut v3297: u64 = v3296 & (1020 as u64);
    let mut v3298: u64 = v3297 ^ (240 as u64);
    let mut v3299: u64 = v3295.wrapping_add(v3298);
    let mut v3300: u64 = temari_payload_read_sized::<4>(ctx, v3299);
    let mut v3301: u64 = v3300 << 1 as u64;
    let mut v3302: u64 = v3301
        .wrapping_add(1544512038 as u64);
    let mut v3303: u64 = v3302 & (1783583430 as u64);
    let mut v3304: u64 = v3300
        .wrapping_add(590305910 as u64);
    let mut v3305: u64 = v3304.wrapping_sub(v3303);
    let mut v3306: u64 = v3305 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v775, v3306);
    let mut v3308: u64 = temari_payload_read_sized::<4>(ctx, (*s).v683);
    let mut v3309: u64 = v3308 >> 14 as u64;
    let mut v3310: u64 = v3309 & (1020 as u64);
    let mut v3311: u64 = v3310 ^ (116 as u64);
    let mut v3312: u64 = v3311.wrapping_add(v3295);
    let mut v3313: u64 = temari_payload_read_sized::<4>(ctx, v3312);
    let mut v3314: u32 = v3114 << 2 as u64;
    let mut v3315: u32 = v3314 & 1020u32;
    let mut v3316: u32 = v3315 ^ 592u32;
    let mut v3317: u64 = v3316 as u64;
    let mut v3318: u64 = v2951.wrapping_add(v3317);
    let mut v3319: u64 = temari_payload_read_sized::<4>(ctx, v3318);
    let mut v3320: u64 = v3319 & (4294950912 as u64);
    let mut v3321: u64 = v3293 << 32 as u64;
    let mut v3322: u64 = v3293 & (4294950912 as u64);
    let mut v3323: u64 = v3321 | v3322;
    let mut v3324: u64 = v3323 >> 14 as u64;
    let mut v3325: u32 = v3324 as u32;
    let mut v3326: u32 = v3325 ^ 3072118376u32;
    let mut v3327: u32 = v3326 << 2 as u64;
    let mut v3328: u32 = v3326 << 3 as u64;
    let mut v3329: u32 = v3328 & 3023741640u32;
    let mut v3330: u32 = v3313 as u32;
    let mut v3331: u32 = v3330 << 1 as u64;
    let mut v3332: u32 = v3331.wrapping_add(3691995686u32);
    let mut v3333: u32 = v3332 & 2465755936u32;
    let mut v3334: u32 = v3330.wrapping_add(931392163u32);
    let mut v3335: u32 = v3334.wrapping_sub(v3333);
    let mut v3336: u64 = v3319 << 32 as u64;
    let mut v3337: u64 = v3336 | v3320;
    let mut v3338: u64 = v3337 >> 14 as u64;
    let mut v3339: u32 = v3338 as u32;
    let mut v3340: u32 = v3339 ^ 3072118376u32;
    let mut v3341: u32 = v3327.wrapping_add(1511870820u32);
    let mut v3342: u32 = v3341.wrapping_sub(v3329);
    let mut v3343: u32 = v3342 ^ v3325;
    let mut v3344: u32 = v3343 ^ 2050236106u32;
    let mut v3345: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3344 as u64
    } else {
        (v3344 as u64)
            << (24 as u64 & 31 as u64)
            | v3344 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3346: u32 = v3345 ^ v3335;
    let mut v3347: u32 = (v3114 as u64 >> 22 as u64)
        as u32;
    let mut v3348: u32 = v3347 & 1020u32;
    let mut v3349: u32 = v3348 ^ 60u32;
    let mut v3350: u64 = v3349 as u64;
    let mut v3351: u64 = v2951.wrapping_add(v3350);
    let mut v3352: u64 = temari_payload_read_sized::<4>(ctx, v3351);
    let mut v3353: u64 = v3352 & (4294950912 as u64);
    let mut v3354: u64 = v3352 << 32 as u64;
    let mut v3355: u64 = v3354 | v3353;
    let mut v3356: u64 = v3355 >> 14 as u64;
    let mut v3357: u32 = v3356 as u32;
    let mut v3358: u32 = v3357 ^ 3072118376u32;
    let mut v3359: u32 = v3340 << 3 as u64;
    let mut v3360: u32 = v3359 & 2064603936u32;
    let mut v3361: u32 = v3340 << 2 as u64;
    let mut v3362: u32 = v3361.wrapping_sub(v3360);
    let mut v3363: u64 = v3362 as u64;
    (*s).v3364 = (*s)
        .v6
        .wrapping_add(18446744073709551416 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3364, v3363);
    let mut v3366: u32 = (v3279 as u64 >> 16 as u64)
        as u32;
    let mut v3367: u32 = v3366 & 255u32;
    let mut v3368: u32 = v3367 ^ 36u32;
    let mut v3369: u32 = v3368 << 1 as u64;
    let mut v3370: u32 = v3369 & 118u32;
    let mut v3371: u32 = v3368.wrapping_add(90342971u32);
    let mut v3372: u32 = v3371.wrapping_sub(v3370);
    let mut v3373: u32 = v3372 ^ 24249867u32;
    let mut v3374: u32 = v3373 << 1 as u64;
    let mut v3375: u32 = v3374 & 2098190u32;
    let mut v3376: u32 = v3373.wrapping_add(1343769095u32);
    let mut v3377: u32 = v3376.wrapping_sub(v3375);
    let mut v3378: u32 = v3358 << 3 as u64;
    let mut v3379: u32 = v3378 & 2300472688u32;
    let mut v3380: u32 = v3358 << 2 as u64;
    let mut v3381: u32 = v3380.wrapping_add(1150236344u32);
    let mut v3382: u32 = v3381.wrapping_sub(v3379);
    let mut v3383: u64 = temari_payload_read_sized::<4>(ctx, (*s).v683);
    let mut v3384: u64 = v3383 >> 6 as u64;
    let mut v3385: u64 = v3384 & (1020 as u64);
    let mut v3386: u64 = v3385 ^ (408 as u64);
    let mut v3387: u64 = v3386.wrapping_add(v3295);
    let mut v3388: u64 = temari_payload_read_sized::<4>(ctx, v3387);
    let mut v3389: u32 = v3388 as u32;
    let mut v3390: u32 = v3389 << 1 as u64;
    let mut v3391: u32 = v3390.wrapping_add(3691995686u32);
    let mut v3392: u32 = v3391 & 2423788442u32;
    let mut v3393: u32 = v3389.wrapping_add(910408416u32);
    let mut v3394: u32 = v3393.wrapping_sub(v3392);
    let mut v3395: u32 = v3377 ^ 1409862160u32;
    let mut v3396: u64 = v3395 as u64;
    let mut v3397: u32 = v3382 ^ v3357;
    let mut v3398: u32 = v3397 ^ 1688631574u32;
    let mut v3399: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3398 as u64
    } else {
        (v3398 as u64)
            << (8 as u64 & 31 as u64)
            | v3398 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3400: u64 = v3396 << 2 as u64;
    let mut v3401: u64 = v3400.wrapping_add(v3230);
    let mut v3402: u64 = temari_payload_read_sized::<4>(ctx, v3401);
    let mut v3403: u32 = v3402 as u32;
    let mut v3404: u32 = v3394 ^ 961000465u32;
    let mut v3405: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3404 as u64
    } else {
        (v3404 as u64)
            << (24 as u64 & 31 as u64)
            | v3404 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3406: u32 = v3399 ^ v3403;
    let mut v3407: u32 = v3406 ^ 2298889249u32;
    let mut v3408: u32 = v3407.wrapping_add(v3405);
    let mut v3409: u32 = v3407 & v3405;
    let mut v3410: u32 = v3409 ^ 105185488u32;
    let mut v3411: u32 = v3410 << 1 as u64;
    let mut v3412: u32 = v3411 & 986091272u32;
    let mut v3413: u32 = v3410.wrapping_sub(v3412);
    let mut v3414: u32 = v3408 ^ 3079494655u32;
    let mut v3415: u32 = v3408 << 1 as u64;
    let mut v3416: u32 = v3415 & 1864022014u32;
    let mut v3417: u32 = v3416.wrapping_add(v3414);
    let mut v3418: u32 = v3413 << 1 as u64;
    let mut v3419: u32 = v3418.wrapping_add(986091272u32);
    let mut v3420: u32 = v3419 ^ 3383980374u32;
    let mut v3421: u32 = v3420.wrapping_add(2u32);
    let mut v3422: u32 = v3421 ^ 2147478527u32;
    let mut v3423: u32 = v3417.wrapping_add(v3422);
    let mut v3424: u32 = v3421 << 1 as u64;
    let mut v3425: u32 = v3424 & 4294957052u32;
    let mut v3426: u32 = v3423.wrapping_add(v3425);
    let mut v3427: u32 = v3426 << 1 as u64;
    let mut v3428: u32 = v3427.wrapping_add(2430955524u32);
    let mut v3429: u32 = v3428 & 3634301106u32;
    let mut v3430: u64 = temari_payload_read_sized::<4>(ctx, (*s).v923);
    let mut v3431: u64 = v3430 >> 14 as u64;
    let mut v3432: u64 = v3431 & (1020 as u64);
    let mut v3433: u64 = v3432 ^ (64 as u64);
    let mut v3434: u64 = v3433.wrapping_add(v3295);
    let mut v3435: u64 = temari_payload_read_sized::<4>(ctx, v3434);
    let mut v3436: u32 = (v3211 as u64 >> 22 as u64)
        as u32;
    let mut v3437: u32 = v3436 & 1020u32;
    let mut v3438: u32 = v3437 ^ 1012u32;
    let mut v3439: u64 = v3438 as u64;
    let mut v3440: u64 = v3230.wrapping_add(v3439);
    let mut v3441: u64 = temari_payload_read_sized::<4>(ctx, v3440);
    let mut v3442: u32 = v3211 << 2 as u64;
    let mut v3443: u32 = v3442 & 1020u32;
    let mut v3444: u32 = v3443 ^ 972u32;
    let mut v3445: u64 = v3444 as u64;
    let mut v3446: u64 = v3230.wrapping_add(v3445);
    let mut v3447: u64 = temari_payload_read_sized::<4>(ctx, v3446);
    let mut v3448: u32 = v3447 as u32;
    let mut v3449: u32 = v3448 ^ 488623530u32;
    let mut v3450: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3449 as u64
    } else {
        (v3449 as u64)
            << (16 as u64 & 31 as u64)
            | v3449 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3451: u32 = v3426.wrapping_add(885144667u32);
    let mut v3452: u32 = v3451.wrapping_sub(v3429);
    let mut v3453: u32 = v3452 ^ v3450;
    let mut v3454: u64 = temari_payload_read_sized::<1>(ctx, (*s).v683);
    let mut v3455: u64 = v3454 << 2 as u64;
    let mut v3456: u64 = v3455 & (1020 as u64);
    let mut v3457: u64 = v3456 ^ (376 as u64);
    let mut v3458: u64 = v3457.wrapping_add(v2951);
    let mut v3459: u64 = temari_payload_read_sized::<4>(ctx, v3458);
    let mut v3460: u64 = v3459 & (4294950912 as u64);
    let mut v3461: u32 = (v3279 as u64 >> 8 as u64)
        as u32;
    let mut v3462: u32 = v3461 & 255u32;
    let mut v3463: u32 = v3462 ^ 2u32;
    let mut v3464: u32 = v3463 << 1 as u64;
    let mut v3465: u32 = v3464 & 68u32;
    let mut v3466: u32 = v3463.wrapping_add(84043042u32);
    let mut v3467: u32 = v3466.wrapping_sub(v3465);
    let mut v3468: u32 = v3467 ^ 25257890u32;
    let mut v3469: u32 = v3468 << 1 as u64;
    let mut v3470: u32 = v3469 & 151257448u32;
    let mut v3471: u32 = v3468.wrapping_add(112902324u32);
    let mut v3472: u32 = v3471.wrapping_sub(v3470);
    let mut v3473: u64 = v3435 << 1 as u64;
    let mut v3474: u64 = v3473
        .wrapping_add(3691995686 as u64);
    let mut v3475: u64 = v3474 & (4278078752 as u64);
    let mut v3476: u64 = v3435.wrapping_sub(v3475);
    let mut v3477: u32 = v3476 as u32;
    let mut v3478: u32 = v3477.wrapping_add(1837553571u32);
    let mut v3479: u32 = v3441 as u32;
    let mut v3480: u32 = v3479 ^ 488623530u32;
    let mut v3481: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3480 as u64
    } else {
        (v3480 as u64)
            << (8 as u64 & 31 as u64)
            | v3480 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3482: u32 = v3478 ^ v3481;
    let mut v3483: u64 = v3459 << 32 as u64;
    let mut v3484: u64 = v3483 | v3460;
    let mut v3485: u64 = v3484 >> 14 as u64;
    let mut v3486: u32 = v3485 as u32;
    let mut v3487: u32 = v3486 ^ 3072118376u32;
    let mut v3488: u32 = v3487 << 3 as u64;
    let mut v3489: u32 = v3488 & 396392704u32;
    let mut v3490: u32 = v3487 << 2 as u64;
    let mut v3491: u32 = v3490.wrapping_add(198196354u32);
    let mut v3492: u32 = v3491.wrapping_sub(v3489);
    let mut v3493: u32 = v3492 ^ v3486;
    let mut v3494: u32 = v3493 ^ 737768236u32;
    let mut v3495: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3494 as u64
    } else {
        (v3494 as u64)
            << (16 as u64 & 31 as u64)
            | v3494 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3496: u32 = v3472 ^ 37339869u32;
    let mut v3497: u64 = v3496 as u64;
    let mut v3498: u64 = v3497 << 2 as u64;
    let mut v3499: u64 = v3498.wrapping_add(v3230);
    let mut v3500: u64 = temari_payload_read_sized::<4>(ctx, v3499);
    let mut v3501: u32 = v3500 as u32;
    let mut v3502: u32 = v3501 ^ 488623530u32;
    let mut v3503: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3502 as u64
    } else {
        (v3502 as u64)
            << (24 as u64 & 31 as u64)
            | v3502 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3504: u32 = v3482 ^ v3503;
    let mut v3505: u32 = v3504 ^ v3495;
    let mut v3506: u64 = v3505 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v761, v3506);
    let mut v3508: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v3509: u64 = v3508
        .wrapping_add(18446744072981201730 as u64);
    let mut v3510: u32 = (v3505 as u64 >> 6 as u64)
        as u32;
    let mut v3511: u32 = v3510 & 1020u32;
    let mut v3512: u32 = v3511 ^ 964u32;
    let mut v3513: u64 = v3512 as u64;
    let mut v3514: u64 = v3509.wrapping_add(v3513);
    let mut v3515: u64 = temari_payload_read_sized::<4>(ctx, v3514);
    let mut v3516: u64 = v3515 & (4294959104 as u64);
    let mut v3517: u64 = v3515 << 32 as u64;
    let mut v3518: u64 = v3517 | v3516;
    let mut v3519: u64 = v3518 >> 13 as u64;
    let mut v3520: u32 = v3519 as u32;
    let mut v3521: u32 = v3520 ^ 3141651579u32;
    let mut v3522: u64 = temari_payload_read_sized::<8>(ctx, (*s).v933);
    let mut v3523: u32 = v3522 as u32;
    let mut v3524: u32 = v3523 & 24u32;
    let mut v3525: u32 = v3524 ^ 8u32;
    let mut v3526: u32 = v3523 << 1 as u64;
    let mut v3527: u32 = v3526 & 32u32;
    let mut v3528: u32 = v3525.wrapping_sub(v3527);
    let mut v3529: u32 = v3528.wrapping_add(943548592u32);
    let mut v3530: u32 = v3529 ^ 137972433u32;
    let mut v3531: u32 = v3530 << 1 as u64;
    let mut v3532: u32 = v3531 & 176u32;
    let mut v3533: u32 = v3530.wrapping_sub(v3532);
    let mut v3534: u32 = (v3453 as u64 >> 8 as u64)
        as u32;
    let mut v3535: u32 = v3534 & 255u32;
    let mut v3536: u64 = v3535 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v933, v3536);
    let mut v3538: u32 = v3453 & 255u32;
    let mut v3539: u64 = v3538 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v900, v3539);
    let mut v3541: u32 = (v3453 as u64 >> 22 as u64)
        as u32;
    let mut v3542: u32 = v3541 & 1020u32;
    let mut v3543: u32 = v3542 ^ 632u32;
    let mut v3544: u64 = v3543 as u64;
    let mut v3545: u64 = v3230.wrapping_add(v3544);
    let mut v3546: u64 = temari_payload_read_sized::<4>(ctx, v3545);
    let mut v3547: u64 = v3546 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v687, v3547);
    let mut v3549: u64 = v3547 ^ (488623530 as u64);
    let mut v3550: u32 = 1u32.wrapping_sub(v3533);
    let mut v3551: u32 = v3550 & 31u32;
    let mut v3552: u64 = v3551 as u64;
    let mut v3553: u64 = v3549 >> v3552;
    let mut v3554: u32 = (v3453 as u64 >> 14 as u64)
        as u32;
    let mut v3555: u32 = v3554 & 1020u32;
    let mut v3556: u32 = v3555 ^ 824u32;
    let mut v3557: u64 = v3556 as u64;
    let mut v3558: u64 = v3509.wrapping_add(v3557);
    let mut v3559: u64 = temari_payload_read_sized::<4>(ctx, v3558);
    let mut v3560: u64 = v3559 & (4294959104 as u64);
    let mut v3561: u64 = v3559 << 32 as u64;
    let mut v3562: u64 = v3561 | v3560;
    let mut v3563: u64 = v3562 >> 13 as u64;
    let mut v3564: u32 = v3563 as u32;
    let mut v3565: u32 = v3564 ^ 3141651579u32;
    let mut v3566: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3364);
    let mut v3567: u32 = v3566 as u32;
    let mut v3568: u32 = v3567.wrapping_add(1032301971u32);
    let mut v3569: u32 = v3568 ^ v3339;
    let mut v3570: u32 = v3569 ^ 498000445u32;
    let mut v3571: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3570 as u64
    } else {
        (v3570 as u64)
            << (16 as u64 & 31 as u64)
            | v3570 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3572: u32 = v3346 ^ v3571;
    let mut v3573: u64 = temari_payload_read_sized::<4>(ctx, (*s).v775);
    let mut v3574: u32 = v3573 as u32;
    let mut v3575: u32 = v3574 ^ 1146885311u32;
    let mut v3576: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3575 as u64
    } else {
        (v3575 as u64)
            << (8 as u64 & 31 as u64)
            | v3575 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3577: u32 = v3572 ^ v3576;
    let mut v3578: u32 = (v3577 as u64 >> 6 as u64)
        as u32;
    let mut v3579: u32 = v3578 & 1020u32;
    let mut v3580: u32 = v3579 ^ 272u32;
    let mut v3581: u64 = v3580 as u64;
    let mut v3582: u64 = v2951.wrapping_add(v3581);
    let mut v3583: u64 = temari_payload_read_sized::<4>(ctx, v3582);
    let mut v3584: u64 = temari_payload_read_sized::<8>(ctx, (*s).v897);
    let mut v3585: u32 = v3584 as u32;
    let mut v3586: u32 = v3585 ^ 1384542645u32;
    let mut v3587: u32 = v3586 << 1 as u64;
    let mut v3588: u32 = v3587 & 536893796u32;
    let mut v3589: u32 = v3586.wrapping_add(3641699506u32);
    let mut v3590: u32 = v3589.wrapping_sub(v3588);
    let mut v3591: u64 = v3553 << 1 as u64;
    let mut v3592: u64 = v3591 & (207123164 as u64);
    let mut v3593: u64 = v3553
        .wrapping_add(103561582 as u64);
    let mut v3594: u64 = v3593.wrapping_sub(v3592);
    let mut v3595: u32 = v3590 ^ 1260375374u32;
    let mut v3596: u64 = v3595 as u64;
    let mut v3597: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v3598: u64 = v3597
        .wrapping_add(18446744072930769706 as u64);
    let mut v3599: u64 = v3596 << 2 as u64;
    let mut v3600: u64 = v3598.wrapping_add(v3599);
    let mut v3601: u64 = temari_payload_read_sized::<4>(ctx, v3600);
    let mut v3602: u64 = v3601 << 1 as u64;
    let mut v3603: u64 = v3602
        .wrapping_add(470770214 as u64);
    let mut v3604: u64 = v3603 & (384826772 as u64);
    let mut v3605: u32 = v3577 & 255u32;
    let mut v3606: u64 = v3605 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v897, v3606);
    let mut v3608: u64 = v3594 & (4294967295 as u64);
    let mut v3609: u64 = v3608 ^ (103561582 as u64);
    let mut v3610: u32 = v3533.wrapping_add(30u32);
    let mut v3611: u32 = v3610 & 31u32;
    let mut v3612: u32 = v3611 ^ 7u32;
    let mut v3613: u64 = v3612 as u64;
    let mut v3614: u64 = v3609 >> v3613;
    let mut v3615: u32 = v3614 as u32;
    let mut v3616: u64 = v3601.wrapping_sub(v3604);
    let mut v3617: u32 = v3616 as u32;
    let mut v3618: u32 = v3617.wrapping_add(4185894877u32);
    let mut v3619: u32 = v3618 ^ 2047623958u32;
    let mut v3620: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3619 as u64
    } else {
        (v3619 as u64)
            << (16 as u64 & 31 as u64)
            | v3619 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3621: u64 = temari_payload_read_sized::<4>(ctx, (*s).v693);
    let mut v3622: u32 = v3621 as u32;
    let mut v3623: u32 = v3620 ^ v3622;
    let mut v3624: u32 = v3623 << 2 as u64;
    let mut v3625: u32 = v3624 & 1020u32;
    let mut v3626: u32 = v3625 ^ 68u32;
    let mut v3627: u64 = v3626 as u64;
    let mut v3628: u64 = v2951.wrapping_add(v3627);
    let mut v3629: u64 = temari_payload_read_sized::<4>(ctx, v3628);
    let mut v3630: u64 = v3629 & (4294950912 as u64);
    let mut v3631: u64 = v3583 << 32 as u64;
    let mut v3632: u64 = v3583 & (4294950912 as u64);
    let mut v3633: u64 = v3631 | v3632;
    let mut v3634: u64 = v3633 >> 14 as u64;
    let mut v3635: u32 = v3634 as u32;
    let mut v3636: u32 = v3635 ^ 3072118376u32;
    let mut v3637: u32 = v3636 << 2 as u64;
    let mut v3638: u32 = v3636 << 3 as u64;
    let mut v3639: u32 = v3638 & 2469380304u32;
    let mut v3640: u32 = v3637.wrapping_add(1234690153u32);
    let mut v3641: u32 = v3640.wrapping_sub(v3639);
    let mut v3642: u64 = v3629 << 32 as u64;
    let mut v3643: u64 = v3642 | v3630;
    let mut v3644: u64 = v3643 >> 14 as u64;
    let mut v3645: u32 = v3644 as u32;
    let mut v3646: u32 = v3645 ^ 3072118376u32;
    let mut v3647: u32 = v3646 << 3 as u64;
    let mut v3648: u32 = v3647 & 2205873416u32;
    let mut v3649: u32 = v3646 << 2 as u64;
    let mut v3650: u32 = v3649.wrapping_add(1102936709u32);
    let mut v3651: u32 = v3650.wrapping_sub(v3648);
    let mut v3652: u32 = (v3565 as u64 >> 2 as u64)
        as u32;
    let mut v3653: u32 = (v3565 as u64 >> 1 as u64)
        as u32;
    let mut v3654: u32 = v3565 & 267298808u32;
    let mut v3655: u32 = v3653.wrapping_sub(v3654);
    let mut v3656: u32 = v3655.wrapping_add(133649404u32);
    let mut v3657: u32 = v3641 ^ v3635;
    let mut v3658: u32 = v3657 ^ 1774104519u32;
    let mut v3659: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3658 as u64
    } else {
        (v3658 as u64)
            << (24 as u64 & 31 as u64)
            | v3658 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3660: u32 = v3653 & 1577665068u32;
    let mut v3661: u32 = v3651 ^ v3645;
    let mut v3662: u32 = v3661 ^ 1637102891u32;
    let mut v3663: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3662 as u64
    } else {
        (v3662 as u64)
            << (16 as u64 & 31 as u64)
            | v3662 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3664: u64 = temari_payload_read_sized::<4>(ctx, (*s).v761);
    let mut v3665: u64 = v3664 >> 22 as u64;
    let mut v3666: u64 = v3665 & (1020 as u64);
    let mut v3667: u64 = v3666 ^ (964 as u64);
    let mut v3668: u64 = v3667.wrapping_add(v3230);
    let mut v3669: u64 = temari_payload_read_sized::<4>(ctx, v3668);
    let mut v3670: u32 = v3669 as u32;
    let mut v3671: u32 = v3670 ^ 488623530u32;
    let mut v3672: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3671 as u64
    } else {
        (v3671 as u64)
            << (8 as u64 & 31 as u64)
            | v3671 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3673: u32 = v3652.wrapping_add(1862574358u32);
    let mut v3674: u32 = v3673.wrapping_sub(v3660);
    let mut v3675: u32 = v3656 ^ v3674;
    let mut v3676: u32 = v3675 ^ v3659;
    let mut v3677: u32 = v3676 ^ v3672;
    let mut v3678: u32 = v3677 ^ v3663;
    let mut v3679: u32 = v3678 ^ v3565;
    let mut v3680: u64 = v3679 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v683, v3680);
    let mut v3682: u32 = v3679 & 247u32;
    let mut v3683: u32 = v3682 ^ 99u32;
    let mut v3684: u32 = v3683 << 1 as u64;
    let mut v3685: u32 = v3684 & 300u32;
    let mut v3686: u32 = v3683.wrapping_add(1296355230u32);
    let mut v3687: u32 = v3686.wrapping_sub(v3685);
    let mut v3688: u32 = v3687 ^ 138865309u32;
    let mut v3689: u32 = v3688 << 1 as u64;
    let mut v3690: u32 = v3689 & 2181086940u32;
    let mut v3691: u32 = v3688.wrapping_add(1269096302u32);
    let mut v3692: u32 = v3691.wrapping_sub(v3690);
    let mut v3693: u32 = v3679 & 8u32;
    let mut v3694: u32 = v3693 ^ 14u32;
    let mut v3695: u32 = v3694.wrapping_add(11u32);
    let mut v3696: u32 = v3695 & 8u32;
    let mut v3697: u32 = v3692 ^ 245824094u32;
    let mut v3698: u32 = v3697 | v3696;
    let mut v3699: u64 = v3698 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v923, v3699);
    let mut v3701: u32 = v3698 & 2145320863u32;
    let mut v3702: u32 = v3697 & 567853952u32;
    let mut v3703: u32 = v3701 ^ v3702;
    let mut v3704: u64 = v3703 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v928, v3704);
    let mut v3706: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v3707: u64 = v3706
        .wrapping_add(18446744072930769706 as u64);
    let mut v3708: u32 = (v3623 as u64 >> 14 as u64)
        as u32;
    let mut v3709: u32 = v3708 & 1020u32;
    let mut v3710: u32 = v3709 ^ 152u32;
    let mut v3711: u64 = v3710 as u64;
    let mut v3712: u64 = v3707.wrapping_add(v3711);
    let mut v3713: u64 = temari_payload_read_sized::<4>(ctx, v3712);
    let mut v3714: u32 = v3713 as u32;
    let mut v3715: u32 = v3714 << 1 as u64;
    let mut v3716: u32 = v3715.wrapping_add(3691995686u32);
    let mut v3717: u32 = v3716 & 2181787152u32;
    let mut v3718: u32 = v3714.wrapping_add(789407771u32);
    let mut v3719: u32 = v3718.wrapping_sub(v3717);
    let mut v3720: u32 = (v3521 as u64 >> 1 as u64)
        as u32;
    let mut v3721: u32 = v3521 & 3674490842u32;
    let mut v3722: u32 = v3720.wrapping_sub(v3721);
    let mut v3723: u32 = v3722.wrapping_add(1837245421u32);
    let mut v3724: u32 = (v3521 as u64 >> 2 as u64)
        as u32;
    let mut v3725: u32 = v3720 & 2006574100u32;
    let mut v3726: u32 = (v3577 as u64 >> 22 as u64)
        as u32;
    let mut v3727: u32 = v3726 & 1020u32;
    let mut v3728: u32 = v3727 ^ 684u32;
    let mut v3729: u64 = v3728 as u64;
    let mut v3730: u64 = v3230.wrapping_add(v3729);
    let mut v3731: u64 = temari_payload_read_sized::<4>(ctx, v3730);
    let mut v3732: u32 = v3731 as u32;
    let mut v3733: u32 = v3732 ^ 488623530u32;
    let mut v3734: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3733 as u64
    } else {
        (v3733 as u64)
            << (8 as u64 & 31 as u64)
            | v3733 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3735: u32 = v3724.wrapping_add(2077028874u32);
    let mut v3736: u32 = v3735.wrapping_sub(v3725);
    let mut v3737: u32 = v3736 ^ v3723;
    let mut v3738: u32 = v3737 ^ v3520;
    let mut v3739: u32 = v3738 ^ 2948533870u32;
    let mut v3740: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3739 as u64
    } else {
        (v3739 as u64)
            << (24 as u64 & 31 as u64)
            | v3739 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3741: u64 = temari_payload_read_sized::<8>(ctx, (*s).v900);
    let mut v3742: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    (*s).v3743 = v3742
        .wrapping_add(18446744072932022513 as u64);
    let mut v3744: u64 = v3741 << 2 as u64;
    let mut v3745: u64 = v3744
        & (17179869180 as u64);
    let mut v3746: u64 = v3745 ^ (592 as u64);
    let mut v3747: u64 = v3746.wrapping_add((*s).v3743);
    let mut v3748: u64 = temari_payload_read_sized::<4>(ctx, v3747);
    let mut v3749: u64 = v3748 & (4294950912 as u64);
    let mut v3750: u64 = v3748 << 32 as u64;
    let mut v3751: u64 = v3750 | v3749;
    let mut v3752: u64 = v3751 >> 14 as u64;
    let mut v3753: u32 = v3752 as u32;
    let mut v3754: u32 = v3753 ^ 3072118376u32;
    let mut v3755: u64 = temari_payload_read_sized::<8>(ctx, (*s).v687);
    let mut v3756: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v3757: u32 = (v3577 as u64 >> 14 as u64)
        as u32;
    let mut v3758: u32 = v3757 & 1020u32;
    let mut v3759: u32 = v3758 ^ 620u32;
    let mut v3760: u64 = v3759 as u64;
    let mut v3761: u64 = v3760
        .wrapping_add(18446744072981201730 as u64);
    let mut v3762: u64 = v3761.wrapping_add(v3756);
    let mut v3763: u64 = temari_payload_read_sized::<4>(ctx, v3762);
    let mut v3764: u32 = (v3623 as u64 >> 6 as u64)
        as u32;
    let mut v3765: u32 = v3764 & 1020u32;
    let mut v3766: u32 = v3765 ^ 468u32;
    let mut v3767: u64 = v3766 as u64;
    let mut v3768: u64 = (*s).v3743.wrapping_add(v3767);
    let mut v3769: u64 = temari_payload_read_sized::<4>(ctx, v3768);
    let mut v3770: u64 = v3769 & (4294950912 as u64);
    let mut v3771: u32 = v3615 << 1 as u64;
    let mut v3772: u32 = v3771 & 42u32;
    let mut v3773: u32 = v3615.wrapping_add(149u32);
    let mut v3774: u32 = v3773.wrapping_sub(v3772);
    let mut v3775: u32 = v3774 & 255u32;
    let mut v3776: u32 = v3775 ^ 120u32;
    let mut v3777: u32 = v3776 << 1 as u64;
    let mut v3778: u32 = v3777 & 18u32;
    let mut v3779: u32 = v3776.wrapping_add(2350064393u32);
    let mut v3780: u32 = v3779.wrapping_sub(v3778);
    let mut v3781: u32 = v3780 ^ 202597037u32;
    let mut v3782: u32 = v3781 << 1 as u64;
    let mut v3783: u32 = v3782 & 61304u32;
    let mut v3784: u32 = v3781.wrapping_add(2761127868u32);
    let mut v3785: u32 = v3784.wrapping_sub(v3783);
    let mut v3786: u32 = v3785 ^ 613627637u32;
    let mut v3787: u32 = v3755 as u32;
    let mut v3788: u32 = v3787 << 8 as u64;
    let mut v3789: u32 = v3788 ^ 533572096u32;
    let mut v3790: u32 = v3789 << 1 as u64;
    let mut v3791: u32 = v3790 & 1393945600u32;
    let mut v3792: u32 = v3789.wrapping_add(696972841u32);
    let mut v3793: u32 = v3792.wrapping_sub(v3791);
    let mut v3794: u32 = v3793 ^ 696972841u32;
    let mut v3795: u32 = v3786 | v3794;
    let mut v3796: u32 = v3795 << 1 as u64;
    let mut v3797: u32 = v3796 & 687918190u32;
    let mut v3798: u32 = v3795.wrapping_add(343959095u32);
    let mut v3799: u32 = v3798.wrapping_sub(v3797);
    let mut v3800: u64 = v3763 << 32 as u64;
    let mut v3801: u64 = v3763 & (4294959104 as u64);
    let mut v3802: u64 = v3800 | v3801;
    let mut v3803: u64 = v3802 >> 13 as u64;
    let mut v3804: u32 = v3803 as u32;
    let mut v3805: u32 = v3804 ^ 3141651579u32;
    let mut v3806: u64 = v3769 << 32 as u64;
    let mut v3807: u64 = v3806 | v3770;
    let mut v3808: u64 = v3807 >> 14 as u64;
    let mut v3809: u32 = v3808 as u32;
    let mut v3810: u32 = v3809 ^ 3072118376u32;
    let mut v3811: u32 = (v3805 as u64 >> 1 as u64)
        as u32;
    let mut v3812: u32 = v3805 & 433473220u32;
    let mut v3813: u32 = v3811.wrapping_sub(v3812);
    let mut v3814: u32 = v3813.wrapping_add(216736610u32);
    let mut v3815: u32 = (v3805 as u64 >> 2 as u64)
        as u32;
    let mut v3816: u32 = v3811 & 454166040u32;
    let mut v3817: u32 = v3810 << 3 as u64;
    let mut v3818: u32 = v3817 & 3522441752u32;
    let mut v3819: u32 = v3810 << 2 as u64;
    let mut v3820: u32 = v3819.wrapping_add(1761220878u32);
    let mut v3821: u32 = v3820.wrapping_sub(v3818);
    let mut v3822: u64 = v3664 << 2 as u64;
    let mut v3823: u64 = v3822 & (1020 as u64);
    let mut v3824: u64 = v3823 ^ (928 as u64);
    let mut v3825: u64 = v3707.wrapping_add(v3824);
    let mut v3826: u64 = temari_payload_read_sized::<4>(ctx, v3825);
    let mut v3827: u32 = v3826 as u32;
    let mut v3828: u32 = v3827 << 1 as u64;
    let mut v3829: u32 = v3828.wrapping_add(3691995686u32);
    let mut v3830: u32 = v3829 & 3647537334u32;
    let mut v3831: u32 = v3827.wrapping_add(1522282862u32);
    let mut v3832: u32 = v3831.wrapping_sub(v3830);
    let mut v3833: u32 = v3815.wrapping_add(227083020u32);
    let mut v3834: u32 = v3833.wrapping_sub(v3816);
    let mut v3835: u32 = v3821 ^ v3809;
    let mut v3836: u32 = v3835 ^ 1221809824u32;
    let mut v3837: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3836 as u64
    } else {
        (v3836 as u64)
            << (24 as u64 & 31 as u64)
            | v3836 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3838: u32 = v3832 ^ 500120967u32;
    let mut v3839: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3838 as u64
    } else {
        (v3838 as u64)
            << (16 as u64 & 31 as u64)
            | v3838 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3840: u32 = v3834 ^ v3814;
    let mut v3841: u32 = v3840 ^ v3839;
    let mut v3842: u32 = v3841 ^ v3799;
    let mut v3843: u32 = v3842 ^ v3837;
    let mut v3844: u32 = v3843 ^ v3805;
    let mut v3845: u64 = v3844 as u64;
    let mut v3846: u32 = v3754 << 3 as u64;
    let mut v3847: u32 = v3846 & 751927296u32;
    let mut v3848: u32 = (v3844 as u64 >> 8 as u64)
        as u32;
    let mut v3849: u32 = v3848 & 255u32;
    let mut v3850: u64 = v3849 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v900, v3850);
    let mut v3852: u32 = v3844 & 255u32;
    let mut v3853: u64 = v3852 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v687, v3853);
    temari_payload_write_sized::<8>(ctx, (*s).v3364, v3845);
    let mut v3856: u32 = (v3844 as u64 >> 16 as u64)
        as u32;
    let mut v3857: u32 = v3856 & 255u32;
    let mut v3858: u32 = v3754 << 2 as u64;
    let mut v3859: u32 = v3858.wrapping_add(375963649u32);
    let mut v3860: u32 = v3859.wrapping_sub(v3847);
    let mut v3861: u32 = v3860 ^ v3753;
    let mut v3862: u32 = v3861 ^ 910266287u32;
    let mut v3863: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3862 as u64
    } else {
        (v3862 as u64)
            << (16 as u64 & 31 as u64)
            | v3862 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3864: u32 = v3734 ^ v3740;
    let mut v3865: u32 = v3864 ^ v3719;
    let mut v3866: u32 = v3865 ^ v3863;
    let mut v3867: u32 = v3857 ^ 25u32;
    let mut v3868: u32 = v3867 << 1 as u64;
    let mut v3869: u32 = v3868 & 106u32;
    let mut v3870: u32 = v3867.wrapping_add(852624437u32);
    let mut v3871: u32 = v3870.wrapping_sub(v3869);
    let mut v3872: u32 = v3871 ^ 317917910u32;
    let mut v3873: u32 = v3872 << 1 as u64;
    let mut v3874: u32 = v3873 & 1078073346u32;
    let mut v3875: u32 = v3872.wrapping_add(1952562177u32);
    let mut v3876: u32 = v3875.wrapping_sub(v3874);
    let mut v3877: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v3878: u64 = v3877
        .wrapping_add(18446744072458567470 as u64);
    let mut v3879: u32 = v3866 << 2 as u64;
    let mut v3880: u32 = v3879 & 1020u32;
    let mut v3881: u32 = v3880 ^ 192u32;
    let mut v3882: u64 = v3881 as u64;
    let mut v3883: u64 = v3878.wrapping_add(v3882);
    let mut v3884: u64 = temari_payload_read_sized::<4>(ctx, v3883);
    let mut v3885: u64 = v3884 & (4294967295 as u64);
    let mut v3886: u64 = v3885 ^ (488623530 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v693, v3886);
    let mut v3888: u32 = (v3866 as u64 >> 6 as u64)
        as u32;
    let mut v3889: u32 = v3888 & 1020u32;
    let mut v3890: u32 = v3889 ^ 388u32;
    let mut v3891: u64 = v3890 as u64;
    let mut v3892: u64 = v3878.wrapping_add(v3891);
    let mut v3893: u64 = temari_payload_read_sized::<4>(ctx, v3892);
    let mut v3894: u32 = v3893 as u32;
    let mut v3895: u32 = v3894 ^ 488623530u32;
    let mut v3896: u32 = v3876 ^ 1413526263u32;
    let mut v3897: u64 = v3896 as u64;
    let mut v3898: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3895 as u64
    } else {
        (v3895 as u64)
            << (24 as u64 & 31 as u64)
            | v3895 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3899: u64 = v3897 << 2 as u64;
    let mut v3900: u64 = v3899.wrapping_add(v3878);
    let mut v3901: u64 = temari_payload_read_sized::<4>(ctx, v3900);
    let mut v3902: u32 = v3901 as u32;
    let mut v3903: u32 = v3898 ^ v3902;
    let mut v3904: u64 = v3903 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v775, v3904);
    let mut v3906: u32 = (v3623 as u64 >> 22 as u64)
        as u32;
    let mut v3907: u32 = v3906 & 1020u32;
    let mut v3908: u32 = v3907 ^ 316u32;
    let mut v3909: u64 = v3908 as u64;
    let mut v3910: u64 = (*s).v3743.wrapping_add(v3909);
    let mut v3911: u64 = temari_payload_read_sized::<4>(ctx, v3910);
    let mut v3912: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v3913: u64 = v3912
        .wrapping_add(18446744072981201730 as u64);
    let mut v3914: u64 = v3664 >> 14 as u64;
    let mut v3915: u64 = v3914 & (1020 as u64);
    let mut v3916: u64 = v3915 ^ (508 as u64);
    let mut v3917: u64 = v3913.wrapping_add(v3916);
    let mut v3918: u64 = temari_payload_read_sized::<4>(ctx, v3917);
    let mut v3919: u64 = temari_payload_read_sized::<8>(ctx, (*s).v897);
    let mut v3920: u64 = v3919 << 2 as u64;
    let mut v3921: u64 = v3920
        & (17179869180 as u64);
    let mut v3922: u64 = v3921 ^ (220 as u64);
    let mut v3923: u64 = v3922.wrapping_add(v3913);
    let mut v3924: u64 = temari_payload_read_sized::<4>(ctx, v3923);
    let mut v3925: u64 = v3924 & (4294959104 as u64);
    let mut v3926: u64 = v3918 << 32 as u64;
    let mut v3927: u64 = v3918 & (4294959104 as u64);
    let mut v3928: u64 = v3926 | v3927;
    let mut v3929: u64 = v3928 >> 13 as u64;
    let mut v3930: u32 = v3929 as u32;
    let mut v3931: u32 = v3930 ^ 3141651579u32;
    let mut v3932: u32 = (v3931 as u64 >> 2 as u64)
        as u32;
    let mut v3933: u32 = (v3931 as u64 >> 1 as u64)
        as u32;
    let mut v3934: u32 = v3933 & 1330626740u32;
    let mut v3935: u32 = v3931 & 3240797212u32;
    let mut v3936: u32 = v3933.wrapping_sub(v3935);
    let mut v3937: u32 = v3936.wrapping_add(1620398606u32);
    let mut v3938: u64 = v3911 << 32 as u64;
    let mut v3939: u64 = v3911 & (4294950912 as u64);
    let mut v3940: u64 = v3938 | v3939;
    let mut v3941: u64 = v3940 >> 14 as u64;
    let mut v3942: u32 = v3941 as u32;
    let mut v3943: u32 = v3942 ^ 3072118376u32;
    let mut v3944: u32 = v3943 << 2 as u64;
    let mut v3945: u32 = v3943 << 3 as u64;
    let mut v3946: u32 = v3945 & 1566375440u32;
    let mut v3947: u32 = v3944.wrapping_add(783187721u32);
    let mut v3948: u32 = v3947.wrapping_sub(v3946);
    let mut v3949: u64 = v3924 << 32 as u64;
    let mut v3950: u64 = v3949 | v3925;
    let mut v3951: u64 = v3950 >> 13 as u64;
    let mut v3952: u32 = v3951 as u32;
    let mut v3953: u32 = v3952 ^ 3141651579u32;
    let mut v3954: u64 = temari_payload_read_sized::<8>(ctx, (*s).v933);
    let mut v3955: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    (*s).v3956 = v3955
        .wrapping_add(18446744072930769706 as u64);
    let mut v3957: u64 = v3954 << 2 as u64;
    let mut v3958: u64 = v3957
        & (17179869180 as u64);
    let mut v3959: u64 = v3958 ^ (884 as u64);
    let mut v3960: u64 = v3959.wrapping_add((*s).v3956);
    let mut v3961: u64 = temari_payload_read_sized::<4>(ctx, v3960);
    let mut v3962: u32 = v3961 as u32;
    let mut v3963: u32 = v3962 << 1 as u64;
    let mut v3964: u32 = v3963.wrapping_add(3691995686u32);
    let mut v3965: u32 = v3964 & 4222876848u32;
    let mut v3966: u32 = v3962.wrapping_add(1809952619u32);
    let mut v3967: u32 = v3966.wrapping_sub(v3965);
    let mut v3968: u32 = (v3953 as u64 >> 1 as u64)
        as u32;
    let mut v3969: u32 = v3953 & 521757822u32;
    let mut v3970: u32 = v3968.wrapping_sub(v3969);
    let mut v3971: u32 = v3970.wrapping_add(260878911u32);
    let mut v3972: u32 = (v3953 as u64 >> 2 as u64)
        as u32;
    let mut v3973: u32 = v3968 & 583263330u32;
    let mut v3974: u32 = v3972.wrapping_add(291631665u32);
    let mut v3975: u32 = v3974.wrapping_sub(v3973);
    let mut v3976: u32 = v3932.wrapping_add(1739055194u32);
    let mut v3977: u32 = v3976.wrapping_sub(v3934);
    let mut v3978: u32 = v3948 ^ v3942;
    let mut v3979: u32 = v3978 ^ 243740839u32;
    let mut v3980: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3979 as u64
    } else {
        (v3979 as u64)
            << (8 as u64 & 31 as u64)
            | v3979 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3981: u32 = v3975 ^ v3971;
    let mut v3982: u32 = v3981 ^ v3952;
    let mut v3983: u32 = v3982 ^ 2803670919u32;
    let mut v3984: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3983 as u64
    } else {
        (v3983 as u64)
            << (16 as u64 & 31 as u64)
            | v3983 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3985: u32 = v3967 ^ 211960708u32;
    let mut v3986: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3985 as u64
    } else {
        (v3985 as u64)
            << (24 as u64 & 31 as u64)
            | v3985 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3987: u32 = v3977 ^ v3937;
    let mut v3988: u32 = v3987 ^ v3980;
    let mut v3989: u32 = v3988 ^ v3986;
    let mut v3990: u32 = v3989 ^ v3984;
    (*s).v3991 = v3990 ^ v3931;
    let mut v3992: u32 = ((*s).v3991 as u64 >> 22 as u64)
        as u32;
    let mut v3993: u32 = v3992 & 1020u32;
    let mut v3994: u32 = v3993 ^ 644u32;
    let mut v3995: u64 = v3994 as u64;
    let mut v3996: u64 = (*s).v3743.wrapping_add(v3995);
    let mut v3997: u64 = temari_payload_read_sized::<4>(ctx, v3996);
    let mut v3998: u64 = temari_payload_read_sized::<8>(ctx, (*s).v928);
    let mut v3999: u64 = v3998
        .wrapping_mul(4294967294 as u64);
    let mut v4000: u64 = temari_payload_read_sized::<8>(ctx, (*s).v923);
    (*s).v4001 = v4000.wrapping_add(v3999);
    let mut v4002: u64 = temari_payload_read_sized::<8>(ctx, (*s).v900);
    let mut v4003: u32 = v4002 as u32;
    let mut v4004: u32 = v4003 ^ 148u32;
    let mut v4005: u32 = v4004 << 1 as u64;
    let mut v4006: u32 = v4005 & 4294967218u32;
    let mut v4007: u32 = v4004.wrapping_add(307845337u32);
    let mut v4008: u32 = v4007.wrapping_sub(v4006);
    let mut v4009: u32 = v4008 ^ 55261577u32;
    let mut v4010: u32 = v4009 << 1 as u64;
    let mut v4011: u32 = v4010 & 572525214u32;
    let mut v4012: u32 = v4009.wrapping_add(2008028495u32);
    let mut v4013: u32 = v4012.wrapping_sub(v4011);
    let mut v4014: u32 = v4013 ^ 1721922649u32;
    let mut v4015: u64 = v4014 as u64;
    let mut v4016: u64 = v4015 << 2 as u64;
    let mut v4017: u64 = v4016.wrapping_add((*s).v3743);
    let mut v4018: u64 = temari_payload_read_sized::<4>(ctx, v4017);
    let mut v4019: u64 = temari_payload_read_sized::<4>(ctx, (*s).v683);
    let mut v4020: u64 = v4019 >> 14 as u64;
    let mut v4021: u64 = v4020 & (1020 as u64);
    let mut v4022: u64 = v4021 ^ (976 as u64);
    let mut v4023: u64 = v4022.wrapping_add((*s).v3956);
    let mut v4024: u64 = temari_payload_read_sized::<4>(ctx, v4023);
    let mut v4025: u32 = (v3866 as u64 >> 22 as u64)
        as u32;
    let mut v4026: u32 = v4025 & 1020u32;
    let mut v4027: u32 = v4026 ^ 940u32;
    let mut v4028: u64 = v4027 as u64;
    let mut v4029: u64 = (*s).v3743.wrapping_add(v4028);
    let mut v4030: u64 = temari_payload_read_sized::<4>(ctx, v4029);
    let mut v4031: u64 = v4030 & (4294950912 as u64);
    let mut v4032: u64 = v4018 << 32 as u64;
    let mut v4033: u64 = v4018 & (4294950912 as u64);
    let mut v4034: u64 = v4032 | v4033;
    let mut v4035: u64 = v4034 >> 14 as u64;
    let mut v4036: u32 = v4035 as u32;
    let mut v4037: u32 = v4036 ^ 3072118376u32;
    let mut v4038: u32 = v4037 << 2 as u64;
    let mut v4039: u32 = v4037 << 3 as u64;
    let mut v4040: u32 = v4039 & 3341577424u32;
    let mut v4041: u32 = v4038.wrapping_add(1670788715u32);
    let mut v4042: u32 = v4041.wrapping_sub(v4040);
    let mut v4043: u32 = v4024 as u32;
    let mut v4044: u32 = v4043 << 1 as u64;
    let mut v4045: u32 = v4044.wrapping_add(3691995686u32);
    let mut v4046: u32 = v4045 & 3178057320u32;
    let mut v4047: u32 = v4043.wrapping_add(1287542855u32);
    let mut v4048: u32 = v4047.wrapping_sub(v4046);
    let mut v4049: u64 = v3997 << 32 as u64;
    let mut v4050: u64 = v3997 & (4294950912 as u64);
    let mut v4051: u64 = v4049 | v4050;
    let mut v4052: u64 = v4051 >> 14 as u64;
    let mut v4053: u32 = v4052 as u32;
    let mut v4054: u32 = v4053 ^ 3072118376u32;
    let mut v4055: u32 = v4054 << 2 as u64;
    let mut v4056: u32 = v4054 << 3 as u64;
    let mut v4057: u32 = v4056 & 3510051496u32;
    let mut v4058: u32 = v4055.wrapping_add(1755025749u32);
    let mut v4059: u32 = v4058.wrapping_sub(v4057);
    let mut v4060: u64 = v4030 << 32 as u64;
    let mut v4061: u64 = v4060 | v4031;
    let mut v4062: u64 = v4061 >> 14 as u64;
    let mut v4063: u32 = v4062 as u32;
    let mut v4064: u32 = v4063 ^ 3072118376u32;
    let mut v4065: u64 = temari_payload_read_sized::<4>(ctx, (*s).v693);
    let mut v4066: u32 = v4065 as u32;
    let mut v4067: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4066 as u64
    } else {
        (v4066 as u64)
            << (16 as u64 & 31 as u64)
            | v4066 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4068: u32 = v4059 ^ v4053;
    let mut v4069: u32 = v4068 ^ 1219682043u32;
    let mut v4070: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4069 as u64
    } else {
        (v4069 as u64)
            << (8 as u64 & 31 as u64)
            | v4069 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4071: u32 = v4064 << 3 as u64;
    let mut v4072: u32 = v4071 & 1756697056u32;
    let mut v4073: u32 = v4064 << 2 as u64;
    let mut v4074: u32 = v4073.wrapping_add(878348528u32);
    let mut v4075: u32 = v4074.wrapping_sub(v4072);
    let mut v4076: u32 = v4042 ^ v4036;
    let mut v4077: u32 = v4076 ^ 1136622021u32;
    let mut v4078: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4077 as u64
    } else {
        (v4077 as u64)
            << (24 as u64 & 31 as u64)
            | v4077 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4079: u32 = v4070 ^ v4067;
    let mut v4080: u32 = v4079 ^ v4048;
    let mut v4081: u32 = v4080 ^ v4078;
    let mut v4082: u64 = v4081 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v693, v4082);
    let mut v4084: u32 = ((*s).v3991 as u64 >> 14 as u64)
        as u32;
    let mut v4085: u32 = v4084 & 1020u32;
    let mut v4086: u32 = v4085 ^ 820u32;
    let mut v4087: u64 = v4086 as u64;
    let mut v4088: u64 = (*s).v3956.wrapping_add(v4087);
    let mut v4089: u64 = temari_payload_read_sized::<4>(ctx, v4088);
    let mut v4090: u32 = v4089 as u32;
    let mut v4091: u32 = v4090 << 1 as u64;
    let mut v4092: u32 = v4091.wrapping_add(3691995686u32);
    let mut v4093: u32 = v4092 & 3894511460u32;
    let mut v4094: u32 = v4090.wrapping_add(1645769925u32);
    let mut v4095: u32 = v4094.wrapping_sub(v4093);
    let mut v4096: u32 = v4075 ^ v4063;
    let mut v4097: u32 = v4096 ^ 343131998u32;
    let mut v4098: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4097 as u64
    } else {
        (v4097 as u64)
            << (8 as u64 & 31 as u64)
            | v4097 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4099: u32 = v4098 ^ v4095;
    let mut v4100: u64 = v4099 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v796, v4100);
    let mut v4102: u64 = temari_payload_read_sized::<4>(ctx, (*s).v683);
    let mut v4103: u64 = v4102 >> 6 as u64;
    let mut v4104: u64 = v4103 & (1020 as u64);
    let mut v4105: u64 = v4104 ^ (508 as u64);
    let mut v4106: u64 = v4105.wrapping_add(v3913);
    let mut v4107: u64 = temari_payload_read_sized::<4>(ctx, v4106);
    let mut v4108: u64 = v4107 & (4294959104 as u64);
    let mut v4109: u64 = v4107 << 32 as u64;
    let mut v4110: u64 = v4109 | v4108;
    let mut v4111: u64 = v4110 >> 13 as u64;
    let mut v4112: u32 = v4111 as u32;
    let mut v4113: u32 = v4112 ^ 3141651579u32;
    let mut v4114: u32 = (v4113 as u64 >> 1 as u64)
        as u32;
    let mut v4115: u32 = v4113 & 3260986582u32;
    let mut v4116: u32 = v4114.wrapping_sub(v4115);
    let mut v4117: u32 = v4116.wrapping_add(1630493291u32);
    let mut v4118: u32 = v4117 ^ v4113;
    let mut v4119: u32 = v4118 << 12 as u64;
    let mut v4120: u32 = v4119 ^ 4121341952u32;
    let mut v4121: u32 = v4120 << 1 as u64;
    let mut v4122: u32 = v4121 & 316063744u32;
    let mut v4123: u32 = v4120.wrapping_add(158035139u32);
    let mut v4124: u32 = v4123.wrapping_sub(v4122);
    let mut v4125: u32 = v4124 & 4294959104u32;
    let mut v4126: u32 = v4125 ^ 509353984u32;
    let mut v4127: u32 = v4126 << 1 as u64;
    let mut v4128: u32 = v4127 & 78233600u32;
    let mut v4129: u32 = v4126.wrapping_add(39120806u32);
    let mut v4130: u32 = v4129.wrapping_sub(v4128);
    let mut v4131: u32 = v4130 ^ 22261358u32;
    let mut v4132: u32 = v4131 << 1 as u64;
    let mut v4133: u32 = v4132 & 2505261696u32;
    let mut v4134: u32 = v4131.wrapping_add(1252633974u32);
    let mut v4135: u32 = v4134.wrapping_sub(v4133);
    let mut v4136: u32 = (v4118 as u64 >> 20 as u64)
        as u32;
    let mut v4137: u32 = v4136 ^ 1554u32;
    let mut v4138: u32 = v4135 ^ 1587129534u32;
    let mut v4139: u32 = v4138 | v4137;
    let mut v4140: u32 = v4139 << 1 as u64;
    let mut v4141: u32 = v4140 & 3646588008u32;
    let mut v4142: u32 = v4139.wrapping_add(1823294004u32);
    let mut v4143: u32 = v4142.wrapping_sub(v4141);
    let mut v4144: u32 = v4112 ^ 3119636361u32;
    let mut v4145: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v4144 as u64
    } else {
        (v4144 as u64)
            << (13 as u64 & 31 as u64)
            | v4144 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4146: u32 = v4145 ^ v4143;
    let mut v4147: u32 = v4146 ^ 2676038784u32;
    let mut v4148: u32 = (if 19 as u64
        & 31 as u64 == 0 as u64
    {
        v4147 as u64
    } else {
        (v4147 as u64)
            << (19 as u64 & 31 as u64)
            | v4147 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        19 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4149: u32 = v4148 ^ 173565597u32;
    let mut v4150: u32 = v4149.wrapping_add(1u32);
    let mut v4151: u32 = v4150 ^ 4160707575u32;
    let mut v4152: u32 = v4151.wrapping_add(v4148);
    let mut v4153: u32 = v4150 << 1 as u64;
    let mut v4154: u32 = v4153 & 4026447854u32;
    let mut v4155: u32 = v4152.wrapping_add(v4154);
    let mut v4156: u32 = v4155 << 1 as u64;
    let mut v4157: u32 = v4156.wrapping_add(268519442u32);
    let mut v4158: u32 = v4157 & 438552568u32;
    let mut v4159: u32 = v4155.wrapping_add(353536005u32);
    let mut v4160: u32 = v4159.wrapping_sub(v4158);
    let mut v4161: u32 = v4160 ^ 4075691008u32;
    (*s).v4162 = v4161.wrapping_add(v4148);
    let mut v4163: u64 = temari_payload_read_sized::<8>(ctx, (*s).v687);
    let mut v4164: u32 = v4163 as u32;
    let mut v4165: u32 = v4164 ^ 83u32;
    let mut v4166: u32 = v4165 << 1 as u64;
    let mut v4167: u32 = v4166 & 4294967286u32;
    let mut v4168: u32 = v4165.wrapping_add(9581307u32);
    let mut v4169: u32 = v4168.wrapping_sub(v4167);
    let mut v4170: u32 = v4169 ^ 34813171u32;
    let mut v4171: u32 = v4170 << 1 as u64;
    let mut v4172: u32 = v4171 & 67243622u32;
    let mut v4173: u32 = v4170.wrapping_add(238389043u32);
    let mut v4174: u32 = v4173.wrapping_sub(v4172);
    let mut v4175: u32 = v4174 ^ 213156178u32;
    let mut v4176: u64 = v4175 as u64;
    let mut v4177: u64 = v4176 << 2 as u64;
    let mut v4178: u64 = v4177.wrapping_add((*s).v3743);
    let mut v4179: u64 = temari_payload_read_sized::<4>(ctx, v4178);
    let mut v4180: u64 = v4179 & (4294950912 as u64);
    let mut v4181: u64 = v4179 << 32 as u64;
    let mut v4182: u64 = v4181 | v4180;
    let mut v4183: u64 = v4182 >> 14 as u64;
    (*s).v4184 = v4183 as u32;
    (*s).v4185 = (*s).v4184 ^ 3072118376u32;
    let mut v4186: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3364);
    let mut v4187: u64 = v4186 >> 22 as u64;
    let mut v4188: u64 = v4187 & (1020 as u64);
    let mut v4189: u64 = v4188 ^ (864 as u64);
    let mut v4190: u64 = v4189.wrapping_add(v3913);
    let mut v4191: u64 = temari_payload_read_sized::<4>(ctx, v4190);
    let mut v4192: u32 = (v3866 as u64 >> 14 as u64)
        as u32;
    let mut v4193: u32 = v4192 & 1020u32;
    let mut v4194: u32 = v4193 ^ 164u32;
    let mut v4195: u64 = v4194 as u64;
    let mut v4196: u64 = (*s).v3743.wrapping_add(v4195);
    let mut v4197: u64 = temari_payload_read_sized::<4>(ctx, v4196);
    let mut v4198: u32 = ((*s).v3991 as u64 >> 6 as u64)
        as u32;
    let mut v4199: u32 = v4198 & 1020u32;
    let mut v4200: u32 = v4199 ^ 420u32;
    let mut v4201: u64 = v4200 as u64;
    let mut v4202: u64 = (*s).v3743.wrapping_add(v4201);
    (*s).v4203 = temari_payload_read_sized::<4>(ctx, v4202);
    (*s).v4204 = (*s).v4203 & (4294950912 as u64);
    let mut v4205: u64 = v4197 << 32 as u64;
    let mut v4206: u64 = v4197 & (4294950912 as u64);
    let mut v4207: u64 = v4205 | v4206;
    let mut v4208: u64 = v4207 >> 14 as u64;
    let mut v4209: u32 = v4208 as u32;
    let mut v4210: u32 = v4209 ^ 3072118376u32;
    let mut v4211: u32 = (v4210 as u64 >> 28 as u64)
        as u32;
    let mut v4212: u32 = v4211 & 3u32;
    let mut v4213: u32 = v4212 ^ 2417494017u32;
    let mut v4214: u32 = v4213.wrapping_add(299677560u32);
    let mut v4215: u32 = (if 2 as u64
        & 31 as u64 == 0 as u64
    {
        v4210 as u64
    } else {
        (v4210 as u64)
            << (2 as u64 & 31 as u64)
            | v4210 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        2 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4216: u32 = v4210 << 4 as u64;
    let mut v4217: u32 = v4216 ^ 3727946240u32;
    let mut v4218: u32 = v4217 << 1 as u64;
    let mut v4219: u32 = v4218 & 1803316320u32;
    let mut v4220: u32 = v4217.wrapping_add(901658168u32);
    let mut v4221: u32 = v4220.wrapping_sub(v4219);
    let mut v4222: u32 = v4215 ^ v4214;
    let mut v4223: u32 = v4222 ^ v4221;
    let mut v4224: u32 = v4223 ^ 1148578198u32;
    (*s).v4225 = (if 30 as u64 & 31 as u64
        == 0 as u64
    {
        v4224 as u64
    } else {
        (v4224 as u64)
            << (30 as u64 & 31 as u64)
            | v4224 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4226: u32 = (*s).v4225 ^ 1274030026u32;
    let mut v4227: u32 = v4226 << 1 as u64;
    let mut v4228: u32 = v4227.wrapping_add(673165420u32);
    let mut v4229: u32 = v4228 & 863567996u32;
    let mut v4230: u32 = v4226.wrapping_add(3452721268u32);
    (*s).v4231 = v4230.wrapping_sub(v4229);
    let mut v4232: u32 = (*s).v4225.wrapping_mul(536870910u32);
    let mut v4233: u32 = v4232 & 296249708u32;
    let mut v4234: u32 = (*s).v4225.wrapping_add(v4233);
    (*s).v4235 = 148124854u32.wrapping_sub(v4234);
    let mut v4236: u64 = v4191 << 32 as u64;
    let mut v4237: u64 = v4191 & (4294959104 as u64);
    let mut v4238: u64 = v4236 | v4237;
    let mut v4239: u64 = v4238 >> 13 as u64;
    (*s).v4240 = v4239 as u32;
    let mut v4241: u32 = (*s).v4240 ^ 3141651579u32;
    let mut v4242: u32 = (v4241 as u64 >> 2 as u64)
        as u32;
    let mut v4243: u32 = (v4241 as u64 >> 1 as u64)
        as u32;
    let mut v4244: u32 = v4243 & 1590220712u32;
    let mut v4245: u32 = v4242.wrapping_add(795110356u32);
    (*s).v4246 = v4245.wrapping_sub(v4244);
    let mut v4247: u32 = v4241 & 1837407620u32;
    (*s).v4248 = v4243.wrapping_sub(v4247);
    return 3 as u32;
}

