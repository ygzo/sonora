#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::forward_state;
use super::super::forward_runtime::{profile_read,profile_write};
#[inline]
pub(super) unsafe fn forward_block_215(mut s: *mut forward_state) -> u32 {
    let mut v43795: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v43796: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v43797: u32 = v43796 as u32;
    let mut v43798: u32 = (v43797 as u64
        & 195 as u64 as u64) as u32;
    let mut v43799: u32 = ((v43797 as u64) << 1 as u64)
        as u32;
    let mut v43800: u32 = (v43799 as u64
        & 2 as u64 as u64) as u32;
    let mut v43801: u32 = v43795 as u32;
    let mut v43802: u32 = (v43801 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v43803: u32 = (v43798 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v43804: u32 = (v43803 as u64).wrapping_sub(v43800 as u64)
        as u32;
    let mut v43805: u64 = v43802 as i32 as u64;
    let mut v43806: u32 = (v43804 as u64 >> 1 as u64)
        as u32;
    let mut v43807: u32 = (v43806 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v43808: u32 = ((v43807 as u64) << 1 as u64)
        as u32;
    let mut v43809: u32 = (v43808 as u64
        & 96 as u64 as u64) as u32;
    let mut v43810: u32 = (v43807 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v43811: u32 = (v43810 as u64).wrapping_sub(v43809 as u64)
        as u32;
    let mut v43812: u32 = (v43811 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v43813: u32 = ((v43812 as u64) << 1 as u64)
        as u32;
    let mut v43814: u32 = (v43813 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v43815: u32 = (v43812 as u64).wrapping_sub(v43814 as u64)
        as u32;
    let mut v43816: u32 = (v43815 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v43817: u32 = (v43816 as u64
        ^ 428247214 as u64 as u64) as u32;
    let mut v43818: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v43819: u32 = v43818 as u32;
    let mut v43820: u32 = (v43817 as u64 & v43819 as u64) as u32;
    let mut v43821: u32 = ((v43820 as u64) << 1 as u64)
        as u32;
    let mut v43822: u32 = (v43821 as u64
        & 206 as u64 as u64) as u32;
    let mut v43823: u32 = (v43820 as u64).wrapping_sub(v43822 as u64)
        as u32;
    let mut v43824: u8 = v43823 as u8;
    let mut v43825: u8 = (v43824 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v43826: u8 = (v43825 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v43827: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v43828: u8 = v43827 as u8;
    let mut v43829: u8 = (v43828 as u64
        & 31 as u64 as u64) as u8;
    let mut v43830: u8 = (v43826 as u64 >> v43829 as i32)
        as u8;
    let mut v43831: u64 = v43805 << 3 as u64;
    let mut v43832: u64 = v43831.wrapping_add((*s).v84);
    let mut v43833: u64 = profile_read((*s).ctx, v43832, 8 as u64);
    let mut v43834: u8 = ((v43830 as u64) << 1 as u64)
        as u8;
    let mut v43835: u8 = v43816 as u8;
    let mut v43836: u8 = (v43835 as u64
        ^ 174 as u64 as u64) as u8;
    let mut v43837: u8 = (v43834 as u64
        & 20 as u64 as u64) as u8;
    let mut v43838: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v43839: u8 = v43838 as u8;
    let mut v43840: u8 = (v43839 as u64
        & 31 as u64 as u64) as u8;
    let mut v43841: u8 = ((v43836 as u64) << v43840 as i32)
        as u8;
    let mut v43842: u8 = ((v43841 as u64) << 1 as u64)
        as u8;
    let mut v43843: u8 = (v43842 as u64
        & 100 as u64 as u64) as u8;
    let mut v43844: u64 = v43833
        .wrapping_add(18446744072017982906 as u64 as u64);
    let mut v43845: u64 = profile_read((*s).ctx, v43844, 4 as u64);
    let mut v43846: u32 = v43845 as u32;
    let mut v43847: u32 = (v43846 as u64
        ^ 2885863536 as u64 as u64) as u32;
    let mut v43848: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v43849: u32 = v43848 as u32;
    let mut v43850: u32 = (v43847 as u64 & v43849 as u64) as u32;
    let mut v43851: u32 = ((v43850 as u64) << 1 as u64)
        as u32;
    let mut v43852: u32 = (v43851 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v43853: u32 = (v43850 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v43854: u32 = (v43853 as u64).wrapping_sub(v43852 as u64)
        as u32;
    let mut v43855: u8 = (v43830 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v43856: u8 = (v43855 as u64).wrapping_sub(v43837 as u64)
        as u8;
    let mut v43857: u8 = (v43841 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v43858: u8 = (v43857 as u64).wrapping_sub(v43843 as u64)
        as u8;
    let mut v43859: u32 = (v43854 as u64 >> 1 as u64)
        as u32;
    let mut v43860: u8 = (v43858 as u64 ^ v43856 as u64) as u8;
    let mut v43861: u8 = (v43860 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v43862: u8 = (v43861 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v43863: u32 = v43862 as u32;
    let mut v43864: u64 = v43862 as u64;
    let mut v43865: u32 = (v43863 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v43866: u32 = ((v43863 as u64) << 1 as u64)
        as u32;
    let mut v43867: u32 = (v43866 as u64
        & 500 as u64 as u64) as u32;
    let mut v43868: u32 = (v43865 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v43869: u32 = (v43868 as u64).wrapping_add(v43867 as u64)
        as u32;
    let mut v43870: u64 = v43869 as u64;
    let mut v43871: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43872: u32 = (v43859 as u64 ^ v43846 as u64) as u32;
    let mut v43873: u32 = (v43872 as u64
        ^ 2724496920 as u64 as u64) as u32;
    let mut v43874: u64 = v43864 << 2 as u64;
    let mut v43875: u64 = v43874.wrapping_add(v43871);
    profile_write((*s).ctx, v43875, 4 as u64, v43870);
    let mut v43877: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v43878: u32 = v43877 as u32;
    let mut v43879: u32 = (v43873 as u64 & v43878 as u64) as u32;
    let mut v43880: u32 = ((v43879 as u64) << 1 as u64)
        as u32;
    let mut v43881: u32 = (v43880 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v43882: u32 = (v43879 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v43883: u32 = (v43882 as u64).wrapping_sub(v43881 as u64)
        as u32;
    let mut v43884: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v43885: u32 = v43884 as u32;
    let mut v43886: u32 = (v43873 as u64 & v43885 as u64) as u32;
    let mut v43887: u32 = ((v43886 as u64) << 1 as u64)
        as u32;
    let mut v43888: u32 = (v43887 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v43889: u32 = (v43886 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v43890: u32 = (v43889 as u64).wrapping_sub(v43888 as u64)
        as u32;
    let mut v43891: u32 = (v43883 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v43892: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v43893: u32 = v43892 as u32;
    let mut v43894: u32 = (v43893 as u64
        & 31 as u64 as u64) as u32;
    let mut v43895: u32 = ((v43891 as u64) << v43894) as u32;
    let mut v43896: u32 = ((v43895 as u64) << 1 as u64)
        as u32;
    let mut v43897: u32 = (v43896 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v43898: u32 = (v43890 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v43899: u32 = (v43895 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v43900: u32 = (v43899 as u64).wrapping_sub(v43897 as u64)
        as u32;
    let mut v43901: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v43902: u32 = v43901 as u32;
    let mut v43903: u32 = (v43902 as u64
        & 31 as u64 as u64) as u32;
    let mut v43904: u32 = (v43898 as u64 >> v43903) as u32;
    let mut v43905: u32 = ((v43904 as u64) << 1 as u64)
        as u32;
    let mut v43906: u32 = (v43905 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v43907: u32 = (v43904 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v43908: u32 = (v43907 as u64).wrapping_sub(v43906 as u64)
        as u32;
    let mut v43909: u32 = (v43908 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v43910: u32 = (v43900 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v43911: u32 = (v43910 as u64 | v43909 as u64) as u32;
    let mut v43912: u32 = ((v43911 as u64) << 1 as u64)
        as u32;
    let mut v43913: u32 = (v43912 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v43914: u32 = (v43911 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v43915: u32 = (v43914 as u64).wrapping_sub(v43913 as u64)
        as u32;
    let mut v43916: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v43917: u64 = v43916 ^ (*s).v14059;
    let mut v43918: u32 = v43917 as u32;
    let mut v43919: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v43920: u64 = v43874.wrapping_add(v43919);
    let mut v43921: u64 = profile_read((*s).ctx, v43920, 1 as u64);
    let mut v43922: u32 = (v43915 as u64 ^ v43918 as u64) as u32;
    let mut v43923: u32 = (v43922 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v43924: u64 = v43923 as u64;
    let mut v43925: u64 = v43921 << 2 as u64;
    let mut v43926: u64 = v43925 & 1020 as u64 as u64;
    let mut v43927: u64 = v43926.wrapping_add(v43919);
    profile_write((*s).ctx, v43927, 4 as u64, v43924);
    let mut v43929: u64 = (*s)
        .v14058
        .wrapping_add(20 as u64 as u64);
    let mut v43930: u64 = profile_read((*s).ctx, v43929, 4 as u64);
    let mut v43931: u64 = v43930 ^ (*s).v14157;
    let mut v43932: u32 = v43931 as u32;
    let mut v43933: u32 = (v43932 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v43934: u64 = v43933 as u64;
    let mut v43935: u64 = v43795
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v43935);
    let mut v43937: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v43938: u32 = (v43801 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v43939: u64 = v43874.wrapping_add(v43937);
    profile_write((*s).ctx, v43939, 4 as u64, v43934);
    let mut v43941: u64 = v43938 as i32 as u64;
    let mut v43942: u64 = v43941 << 2 as u64;
    let mut v43943: u64 = v43942.wrapping_add((*s).v61);
    let mut v43944: u64 = profile_read((*s).ctx, v43943, 4 as u64);
    let mut v43945: u64 = v43944
        & 4294967295 as u64 as u64;
    let mut v43946: u8 = ((v43945 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v43946 != 0 {
        return 216 as u32
    } else {
        (*s).v68 = 204082 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_216(mut s: *mut forward_state) -> u32 {
    let mut v43948: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v43949: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v43950: u32 = v43949 as u32;
    let mut v43951: u32 = (v43950 as u64
        & 196 as u64 as u64) as u32;
    let mut v43952: u32 = ((v43950 as u64) << 1 as u64)
        as u32;
    let mut v43953: u32 = (v43952 as u64
        & 8 as u64 as u64) as u32;
    let mut v43954: u32 = v43948 as u32;
    let mut v43955: u32 = (v43954 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v43956: u32 = (v43951 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v43957: u32 = (v43956 as u64).wrapping_sub(v43953 as u64)
        as u32;
    let mut v43958: u64 = v43955 as i32 as u64;
    let mut v43959: u32 = (v43957 as u64 >> 1 as u64)
        as u32;
    let mut v43960: u32 = (v43959 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v43961: u32 = ((v43960 as u64) << 1 as u64)
        as u32;
    let mut v43962: u32 = (v43961 as u64
        & 96 as u64 as u64) as u32;
    let mut v43963: u32 = (v43960 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v43964: u32 = (v43963 as u64).wrapping_sub(v43962 as u64)
        as u32;
    let mut v43965: u32 = (v43964 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v43966: u32 = ((v43965 as u64) << 1 as u64)
        as u32;
    let mut v43967: u32 = (v43966 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v43968: u32 = (v43965 as u64).wrapping_sub(v43967 as u64)
        as u32;
    let mut v43969: u32 = (v43968 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v43970: u32 = (v43969 as u64
        ^ 428247209 as u64 as u64) as u32;
    let mut v43971: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v43972: u32 = v43971 as u32;
    let mut v43973: u32 = (v43970 as u64 & v43972 as u64) as u32;
    let mut v43974: u32 = ((v43973 as u64) << 1 as u64)
        as u32;
    let mut v43975: u32 = (v43974 as u64
        & 206 as u64 as u64) as u32;
    let mut v43976: u32 = (v43973 as u64).wrapping_sub(v43975 as u64)
        as u32;
    let mut v43977: u8 = v43976 as u8;
    let mut v43978: u8 = (v43977 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v43979: u8 = (v43978 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v43980: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v43981: u8 = v43980 as u8;
    let mut v43982: u8 = (v43981 as u64
        & 31 as u64 as u64) as u8;
    let mut v43983: u8 = (v43979 as u64 >> v43982 as i32)
        as u8;
    let mut v43984: u64 = v43958 << 3 as u64;
    let mut v43985: u64 = v43984.wrapping_add((*s).v84);
    let mut v43986: u64 = profile_read((*s).ctx, v43985, 8 as u64);
    let mut v43987: u8 = ((v43983 as u64) << 1 as u64)
        as u8;
    let mut v43988: u8 = v43969 as u8;
    let mut v43989: u8 = (v43988 as u64
        ^ 169 as u64 as u64) as u8;
    let mut v43990: u8 = (v43987 as u64
        & 20 as u64 as u64) as u8;
    let mut v43991: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v43992: u8 = v43991 as u8;
    let mut v43993: u8 = (v43992 as u64
        & 31 as u64 as u64) as u8;
    let mut v43994: u8 = ((v43989 as u64) << v43993 as i32)
        as u8;
    let mut v43995: u8 = ((v43994 as u64) << 1 as u64)
        as u8;
    let mut v43996: u8 = (v43995 as u64
        & 100 as u64 as u64) as u8;
    let mut v43997: u64 = v43986
        .wrapping_add(18446744072017982902 as u64 as u64);
    let mut v43998: u64 = profile_read((*s).ctx, v43997, 4 as u64);
    let mut v43999: u32 = v43998 as u32;
    let mut v44000: u32 = (v43999 as u64
        ^ 2885863543 as u64 as u64) as u32;
    let mut v44001: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v44002: u32 = v44001 as u32;
    let mut v44003: u32 = (v44000 as u64 & v44002 as u64) as u32;
    let mut v44004: u32 = ((v44003 as u64) << 1 as u64)
        as u32;
    let mut v44005: u32 = (v44004 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v44006: u32 = (v44003 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v44007: u32 = (v44006 as u64).wrapping_sub(v44005 as u64)
        as u32;
    let mut v44008: u8 = (v43983 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v44009: u8 = (v44008 as u64).wrapping_sub(v43990 as u64)
        as u8;
    let mut v44010: u8 = (v43994 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v44011: u8 = (v44010 as u64).wrapping_sub(v43996 as u64)
        as u8;
    let mut v44012: u32 = (v44007 as u64 >> 1 as u64)
        as u32;
    let mut v44013: u8 = (v44011 as u64 ^ v44009 as u64) as u8;
    let mut v44014: u8 = (v44013 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v44015: u8 = (v44014 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v44016: u32 = v44015 as u32;
    let mut v44017: u64 = v44015 as u64;
    let mut v44018: u32 = (v44016 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v44019: u32 = ((v44016 as u64) << 1 as u64)
        as u32;
    let mut v44020: u32 = (v44019 as u64
        & 500 as u64 as u64) as u32;
    let mut v44021: u32 = (v44018 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v44022: u32 = (v44021 as u64).wrapping_add(v44020 as u64)
        as u32;
    let mut v44023: u64 = v44022 as u64;
    let mut v44024: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44025: u32 = (v44012 as u64 ^ v43999 as u64) as u32;
    let mut v44026: u32 = (v44025 as u64
        ^ 2724496927 as u64 as u64) as u32;
    let mut v44027: u64 = v44017 << 2 as u64;
    let mut v44028: u64 = v44027.wrapping_add(v44024);
    profile_write((*s).ctx, v44028, 4 as u64, v44023);
    let mut v44030: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v44031: u32 = v44030 as u32;
    let mut v44032: u32 = (v44026 as u64 & v44031 as u64) as u32;
    let mut v44033: u32 = ((v44032 as u64) << 1 as u64)
        as u32;
    let mut v44034: u32 = (v44033 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v44035: u32 = (v44032 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v44036: u32 = (v44035 as u64).wrapping_sub(v44034 as u64)
        as u32;
    let mut v44037: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v44038: u32 = v44037 as u32;
    let mut v44039: u32 = (v44026 as u64 & v44038 as u64) as u32;
    let mut v44040: u32 = ((v44039 as u64) << 1 as u64)
        as u32;
    let mut v44041: u32 = (v44040 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v44042: u32 = (v44039 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v44043: u32 = (v44042 as u64).wrapping_sub(v44041 as u64)
        as u32;
    let mut v44044: u32 = (v44036 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v44045: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v44046: u32 = v44045 as u32;
    let mut v44047: u32 = (v44046 as u64
        & 31 as u64 as u64) as u32;
    let mut v44048: u32 = ((v44044 as u64) << v44047) as u32;
    let mut v44049: u32 = ((v44048 as u64) << 1 as u64)
        as u32;
    let mut v44050: u32 = (v44049 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v44051: u32 = (v44043 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v44052: u32 = (v44048 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v44053: u32 = (v44052 as u64).wrapping_sub(v44050 as u64)
        as u32;
    let mut v44054: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v44055: u32 = v44054 as u32;
    let mut v44056: u32 = (v44055 as u64
        & 31 as u64 as u64) as u32;
    let mut v44057: u32 = (v44051 as u64 >> v44056) as u32;
    let mut v44058: u32 = ((v44057 as u64) << 1 as u64)
        as u32;
    let mut v44059: u32 = (v44058 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v44060: u32 = (v44057 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v44061: u32 = (v44060 as u64).wrapping_sub(v44059 as u64)
        as u32;
    let mut v44062: u32 = (v44061 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v44063: u32 = (v44053 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v44064: u32 = (v44063 as u64 | v44062 as u64) as u32;
    let mut v44065: u32 = ((v44064 as u64) << 1 as u64)
        as u32;
    let mut v44066: u32 = (v44065 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v44067: u32 = (v44064 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v44068: u32 = (v44067 as u64).wrapping_sub(v44066 as u64)
        as u32;
    let mut v44069: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v44070: u64 = v44069 ^ (*s).v14059;
    let mut v44071: u32 = v44070 as u32;
    let mut v44072: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44073: u64 = v44027.wrapping_add(v44072);
    let mut v44074: u64 = profile_read((*s).ctx, v44073, 1 as u64);
    let mut v44075: u32 = (v44068 as u64 ^ v44071 as u64) as u32;
    let mut v44076: u32 = (v44075 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v44077: u64 = v44076 as u64;
    let mut v44078: u64 = v44074 << 2 as u64;
    let mut v44079: u64 = v44078 & 1020 as u64 as u64;
    let mut v44080: u64 = v44079.wrapping_add(v44072);
    profile_write((*s).ctx, v44080, 4 as u64, v44077);
    let mut v44082: u64 = (*s)
        .v14058
        .wrapping_add(8 as u64 as u64);
    let mut v44083: u64 = profile_read((*s).ctx, v44082, 4 as u64);
    let mut v44084: u64 = v44083 ^ (*s).v14157;
    let mut v44085: u32 = v44084 as u32;
    let mut v44086: u32 = (v44085 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v44087: u64 = v44086 as u64;
    let mut v44088: u64 = v43948
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v44088);
    let mut v44090: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v44091: u32 = (v43954 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v44092: u64 = v44027.wrapping_add(v44090);
    profile_write((*s).ctx, v44092, 4 as u64, v44087);
    let mut v44094: u64 = v44091 as i32 as u64;
    let mut v44095: u64 = v44094 << 2 as u64;
    let mut v44096: u64 = v44095.wrapping_add((*s).v61);
    let mut v44097: u64 = profile_read((*s).ctx, v44096, 4 as u64);
    let mut v44098: u64 = v44097
        & 4294967295 as u64 as u64;
    let mut v44099: u8 = ((v44098 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v44099 != 0 {
        return 217 as u32
    } else {
        (*s).v68 = 204234 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_217(mut s: *mut forward_state) -> u32 {
    let mut v44101: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v44102: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v44103: u32 = v44102 as u32;
    let mut v44104: u32 = (v44103 as u64
        & 197 as u64 as u64) as u32;
    let mut v44105: u32 = ((v44103 as u64) << 1 as u64)
        as u32;
    let mut v44106: u32 = (v44105 as u64
        & 10 as u64 as u64) as u32;
    let mut v44107: u32 = v44101 as u32;
    let mut v44108: u32 = (v44107 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v44109: u32 = (v44104 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v44110: u32 = (v44109 as u64).wrapping_sub(v44106 as u64)
        as u32;
    let mut v44111: u64 = v44108 as i32 as u64;
    let mut v44112: u32 = (v44110 as u64 >> 1 as u64)
        as u32;
    let mut v44113: u32 = (v44112 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v44114: u32 = ((v44113 as u64) << 1 as u64)
        as u32;
    let mut v44115: u32 = (v44114 as u64
        & 96 as u64 as u64) as u32;
    let mut v44116: u32 = (v44113 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v44117: u32 = (v44116 as u64).wrapping_sub(v44115 as u64)
        as u32;
    let mut v44118: u32 = (v44117 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v44119: u32 = ((v44118 as u64) << 1 as u64)
        as u32;
    let mut v44120: u32 = (v44119 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v44121: u32 = (v44118 as u64).wrapping_sub(v44120 as u64)
        as u32;
    let mut v44122: u32 = (v44121 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v44123: u32 = (v44122 as u64
        ^ 428247208 as u64 as u64) as u32;
    let mut v44124: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v44125: u32 = v44124 as u32;
    let mut v44126: u32 = (v44123 as u64 & v44125 as u64) as u32;
    let mut v44127: u32 = ((v44126 as u64) << 1 as u64)
        as u32;
    let mut v44128: u32 = (v44127 as u64
        & 206 as u64 as u64) as u32;
    let mut v44129: u32 = (v44126 as u64).wrapping_sub(v44128 as u64)
        as u32;
    let mut v44130: u8 = v44129 as u8;
    let mut v44131: u8 = (v44130 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v44132: u8 = (v44131 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v44133: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v44134: u8 = v44133 as u8;
    let mut v44135: u8 = (v44134 as u64
        & 31 as u64 as u64) as u8;
    let mut v44136: u8 = (v44132 as u64 >> v44135 as i32)
        as u8;
    let mut v44137: u64 = v44111 << 3 as u64;
    let mut v44138: u64 = v44137.wrapping_add((*s).v84);
    let mut v44139: u64 = profile_read((*s).ctx, v44138, 8 as u64);
    let mut v44140: u8 = ((v44136 as u64) << 1 as u64)
        as u8;
    let mut v44141: u8 = v44122 as u8;
    let mut v44142: u8 = (v44141 as u64
        ^ 168 as u64 as u64) as u8;
    let mut v44143: u8 = (v44140 as u64
        & 20 as u64 as u64) as u8;
    let mut v44144: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v44145: u8 = v44144 as u8;
    let mut v44146: u8 = (v44145 as u64
        & 31 as u64 as u64) as u8;
    let mut v44147: u8 = ((v44142 as u64) << v44146 as i32)
        as u8;
    let mut v44148: u8 = ((v44147 as u64) << 1 as u64)
        as u8;
    let mut v44149: u8 = (v44148 as u64
        & 100 as u64 as u64) as u8;
    let mut v44150: u64 = v44139
        .wrapping_add(18446744072017982898 as u64 as u64);
    let mut v44151: u64 = profile_read((*s).ctx, v44150, 4 as u64);
    let mut v44152: u32 = v44151 as u32;
    let mut v44153: u32 = (v44152 as u64
        ^ 2885863542 as u64 as u64) as u32;
    let mut v44154: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v44155: u32 = v44154 as u32;
    let mut v44156: u32 = (v44153 as u64 & v44155 as u64) as u32;
    let mut v44157: u32 = ((v44156 as u64) << 1 as u64)
        as u32;
    let mut v44158: u32 = (v44157 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v44159: u32 = (v44156 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v44160: u32 = (v44159 as u64).wrapping_sub(v44158 as u64)
        as u32;
    let mut v44161: u8 = (v44136 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v44162: u8 = (v44161 as u64).wrapping_sub(v44143 as u64)
        as u8;
    let mut v44163: u8 = (v44147 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v44164: u8 = (v44163 as u64).wrapping_sub(v44149 as u64)
        as u8;
    let mut v44165: u32 = (v44160 as u64 >> 1 as u64)
        as u32;
    let mut v44166: u8 = (v44164 as u64 ^ v44162 as u64) as u8;
    let mut v44167: u8 = (v44166 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v44168: u8 = (v44167 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v44169: u32 = v44168 as u32;
    let mut v44170: u64 = v44168 as u64;
    let mut v44171: u32 = (v44169 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v44172: u32 = ((v44169 as u64) << 1 as u64)
        as u32;
    let mut v44173: u32 = (v44172 as u64
        & 500 as u64 as u64) as u32;
    let mut v44174: u32 = (v44171 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v44175: u32 = (v44174 as u64).wrapping_add(v44173 as u64)
        as u32;
    let mut v44176: u64 = v44175 as u64;
    let mut v44177: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44178: u32 = (v44165 as u64 ^ v44152 as u64) as u32;
    let mut v44179: u32 = (v44178 as u64
        ^ 2724496926 as u64 as u64) as u32;
    let mut v44180: u64 = v44170 << 2 as u64;
    let mut v44181: u64 = v44180.wrapping_add(v44177);
    profile_write((*s).ctx, v44181, 4 as u64, v44176);
    let mut v44183: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v44184: u32 = v44183 as u32;
    let mut v44185: u32 = (v44179 as u64 & v44184 as u64) as u32;
    let mut v44186: u32 = ((v44185 as u64) << 1 as u64)
        as u32;
    let mut v44187: u32 = (v44186 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v44188: u32 = (v44185 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v44189: u32 = (v44188 as u64).wrapping_sub(v44187 as u64)
        as u32;
    let mut v44190: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v44191: u32 = v44190 as u32;
    let mut v44192: u32 = (v44179 as u64 & v44191 as u64) as u32;
    let mut v44193: u32 = ((v44192 as u64) << 1 as u64)
        as u32;
    let mut v44194: u32 = (v44193 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v44195: u32 = (v44192 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v44196: u32 = (v44195 as u64).wrapping_sub(v44194 as u64)
        as u32;
    let mut v44197: u32 = (v44189 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v44198: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v44199: u32 = v44198 as u32;
    let mut v44200: u32 = (v44199 as u64
        & 31 as u64 as u64) as u32;
    let mut v44201: u32 = ((v44197 as u64) << v44200) as u32;
    let mut v44202: u32 = ((v44201 as u64) << 1 as u64)
        as u32;
    let mut v44203: u32 = (v44202 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v44204: u32 = (v44196 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v44205: u32 = (v44201 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v44206: u32 = (v44205 as u64).wrapping_sub(v44203 as u64)
        as u32;
    let mut v44207: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v44208: u32 = v44207 as u32;
    let mut v44209: u32 = (v44208 as u64
        & 31 as u64 as u64) as u32;
    let mut v44210: u32 = (v44204 as u64 >> v44209) as u32;
    let mut v44211: u32 = ((v44210 as u64) << 1 as u64)
        as u32;
    let mut v44212: u32 = (v44211 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v44213: u32 = (v44210 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v44214: u32 = (v44213 as u64).wrapping_sub(v44212 as u64)
        as u32;
    let mut v44215: u32 = (v44214 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v44216: u32 = (v44206 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v44217: u32 = (v44216 as u64 | v44215 as u64) as u32;
    let mut v44218: u32 = ((v44217 as u64) << 1 as u64)
        as u32;
    let mut v44219: u32 = (v44218 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v44220: u32 = (v44217 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v44221: u32 = (v44220 as u64).wrapping_sub(v44219 as u64)
        as u32;
    let mut v44222: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v44223: u64 = v44222 ^ (*s).v14059;
    let mut v44224: u32 = v44223 as u32;
    let mut v44225: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44226: u64 = v44180.wrapping_add(v44225);
    let mut v44227: u64 = profile_read((*s).ctx, v44226, 1 as u64);
    let mut v44228: u32 = (v44221 as u64 ^ v44224 as u64) as u32;
    let mut v44229: u32 = (v44228 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v44230: u64 = v44229 as u64;
    let mut v44231: u64 = v44227 << 2 as u64;
    let mut v44232: u64 = v44231 & 1020 as u64 as u64;
    let mut v44233: u64 = v44232.wrapping_add(v44225);
    profile_write((*s).ctx, v44233, 4 as u64, v44230);
    let mut v44235: u64 = (*s)
        .v14058
        .wrapping_add(12 as u64 as u64);
    let mut v44236: u64 = profile_read((*s).ctx, v44235, 4 as u64);
    let mut v44237: u64 = v44236 ^ (*s).v14157;
    let mut v44238: u32 = v44237 as u32;
    let mut v44239: u32 = (v44238 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v44240: u64 = v44239 as u64;
    let mut v44241: u64 = v44101
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v44241);
    let mut v44243: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v44244: u32 = (v44107 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v44245: u64 = v44180.wrapping_add(v44243);
    profile_write((*s).ctx, v44245, 4 as u64, v44240);
    let mut v44247: u64 = v44244 as i32 as u64;
    let mut v44248: u64 = v44247 << 2 as u64;
    let mut v44249: u64 = v44248.wrapping_add((*s).v61);
    let mut v44250: u64 = profile_read((*s).ctx, v44249, 4 as u64);
    let mut v44251: u64 = v44250
        & 4294967295 as u64 as u64;
    let mut v44252: u8 = ((v44251 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v44252 != 0 {
        return 218 as u32
    } else {
        (*s).v68 = 204386 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_218(mut s: *mut forward_state) -> u32 {
    let mut v44254: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v44255: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v44256: u32 = v44255 as u32;
    let mut v44257: u32 = (v44256 as u64
        & 198 as u64 as u64) as u32;
    let mut v44258: u32 = ((v44256 as u64) << 1 as u64)
        as u32;
    let mut v44259: u32 = (v44258 as u64
        & 8 as u64 as u64) as u32;
    let mut v44260: u32 = v44254 as u32;
    let mut v44261: u32 = (v44260 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v44262: u32 = (v44257 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v44263: u32 = (v44262 as u64).wrapping_sub(v44259 as u64)
        as u32;
    let mut v44264: u64 = v44261 as i32 as u64;
    let mut v44265: u32 = (v44263 as u64 >> 1 as u64)
        as u32;
    let mut v44266: u32 = (v44265 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v44267: u32 = ((v44266 as u64) << 1 as u64)
        as u32;
    let mut v44268: u32 = (v44267 as u64
        & 96 as u64 as u64) as u32;
    let mut v44269: u32 = (v44266 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v44270: u32 = (v44269 as u64).wrapping_sub(v44268 as u64)
        as u32;
    let mut v44271: u32 = (v44270 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v44272: u32 = ((v44271 as u64) << 1 as u64)
        as u32;
    let mut v44273: u32 = (v44272 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v44274: u32 = (v44271 as u64).wrapping_sub(v44273 as u64)
        as u32;
    let mut v44275: u32 = (v44274 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v44276: u32 = (v44275 as u64
        ^ 428247211 as u64 as u64) as u32;
    let mut v44277: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v44278: u32 = v44277 as u32;
    let mut v44279: u32 = (v44276 as u64 & v44278 as u64) as u32;
    let mut v44280: u32 = ((v44279 as u64) << 1 as u64)
        as u32;
    let mut v44281: u32 = (v44280 as u64
        & 206 as u64 as u64) as u32;
    let mut v44282: u32 = (v44279 as u64).wrapping_sub(v44281 as u64)
        as u32;
    let mut v44283: u8 = v44282 as u8;
    let mut v44284: u8 = (v44283 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v44285: u8 = (v44284 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v44286: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v44287: u8 = v44286 as u8;
    let mut v44288: u8 = (v44287 as u64
        & 31 as u64 as u64) as u8;
    let mut v44289: u8 = (v44285 as u64 >> v44288 as i32)
        as u8;
    let mut v44290: u64 = v44264 << 3 as u64;
    let mut v44291: u64 = v44290.wrapping_add((*s).v84);
    let mut v44292: u64 = profile_read((*s).ctx, v44291, 8 as u64);
    let mut v44293: u8 = ((v44289 as u64) << 1 as u64)
        as u8;
    let mut v44294: u8 = v44275 as u8;
    let mut v44295: u8 = (v44294 as u64
        ^ 171 as u64 as u64) as u8;
    let mut v44296: u8 = (v44293 as u64
        & 20 as u64 as u64) as u8;
    let mut v44297: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v44298: u8 = v44297 as u8;
    let mut v44299: u8 = (v44298 as u64
        & 31 as u64 as u64) as u8;
    let mut v44300: u8 = ((v44295 as u64) << v44299 as i32)
        as u8;
    let mut v44301: u8 = ((v44300 as u64) << 1 as u64)
        as u8;
    let mut v44302: u8 = (v44301 as u64
        & 100 as u64 as u64) as u8;
    let mut v44303: u64 = v44292
        .wrapping_add(18446744072017982894 as u64 as u64);
    let mut v44304: u64 = profile_read((*s).ctx, v44303, 4 as u64);
    let mut v44305: u32 = v44304 as u32;
    let mut v44306: u32 = (v44305 as u64
        ^ 2885863541 as u64 as u64) as u32;
    let mut v44307: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v44308: u32 = v44307 as u32;
    let mut v44309: u32 = (v44306 as u64 & v44308 as u64) as u32;
    let mut v44310: u32 = ((v44309 as u64) << 1 as u64)
        as u32;
    let mut v44311: u32 = (v44310 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v44312: u32 = (v44309 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v44313: u32 = (v44312 as u64).wrapping_sub(v44311 as u64)
        as u32;
    let mut v44314: u8 = (v44289 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v44315: u8 = (v44314 as u64).wrapping_sub(v44296 as u64)
        as u8;
    let mut v44316: u8 = (v44300 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v44317: u8 = (v44316 as u64).wrapping_sub(v44302 as u64)
        as u8;
    let mut v44318: u32 = (v44313 as u64 >> 1 as u64)
        as u32;
    let mut v44319: u8 = (v44317 as u64 ^ v44315 as u64) as u8;
    let mut v44320: u8 = (v44319 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v44321: u8 = (v44320 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v44322: u32 = v44321 as u32;
    let mut v44323: u64 = v44321 as u64;
    let mut v44324: u32 = (v44322 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v44325: u32 = ((v44322 as u64) << 1 as u64)
        as u32;
    let mut v44326: u32 = (v44325 as u64
        & 500 as u64 as u64) as u32;
    let mut v44327: u32 = (v44324 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v44328: u32 = (v44327 as u64).wrapping_add(v44326 as u64)
        as u32;
    let mut v44329: u64 = v44328 as u64;
    let mut v44330: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44331: u32 = (v44318 as u64 ^ v44305 as u64) as u32;
    let mut v44332: u32 = (v44331 as u64
        ^ 2724496925 as u64 as u64) as u32;
    let mut v44333: u64 = v44323 << 2 as u64;
    let mut v44334: u64 = v44333.wrapping_add(v44330);
    profile_write((*s).ctx, v44334, 4 as u64, v44329);
    let mut v44336: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v44337: u32 = v44336 as u32;
    let mut v44338: u32 = (v44332 as u64 & v44337 as u64) as u32;
    let mut v44339: u32 = ((v44338 as u64) << 1 as u64)
        as u32;
    let mut v44340: u32 = (v44339 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v44341: u32 = (v44338 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v44342: u32 = (v44341 as u64).wrapping_sub(v44340 as u64)
        as u32;
    let mut v44343: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v44344: u32 = v44343 as u32;
    let mut v44345: u32 = (v44332 as u64 & v44344 as u64) as u32;
    let mut v44346: u32 = ((v44345 as u64) << 1 as u64)
        as u32;
    let mut v44347: u32 = (v44346 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v44348: u32 = (v44345 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v44349: u32 = (v44348 as u64).wrapping_sub(v44347 as u64)
        as u32;
    let mut v44350: u32 = (v44342 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v44351: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v44352: u32 = v44351 as u32;
    let mut v44353: u32 = (v44352 as u64
        & 31 as u64 as u64) as u32;
    let mut v44354: u32 = ((v44350 as u64) << v44353) as u32;
    let mut v44355: u32 = ((v44354 as u64) << 1 as u64)
        as u32;
    let mut v44356: u32 = (v44355 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v44357: u32 = (v44349 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v44358: u32 = (v44354 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v44359: u32 = (v44358 as u64).wrapping_sub(v44356 as u64)
        as u32;
    let mut v44360: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v44361: u32 = v44360 as u32;
    let mut v44362: u32 = (v44361 as u64
        & 31 as u64 as u64) as u32;
    let mut v44363: u32 = (v44357 as u64 >> v44362) as u32;
    let mut v44364: u32 = ((v44363 as u64) << 1 as u64)
        as u32;
    let mut v44365: u32 = (v44364 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v44366: u32 = (v44363 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v44367: u32 = (v44366 as u64).wrapping_sub(v44365 as u64)
        as u32;
    let mut v44368: u32 = (v44367 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v44369: u32 = (v44359 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v44370: u32 = (v44369 as u64 | v44368 as u64) as u32;
    let mut v44371: u32 = ((v44370 as u64) << 1 as u64)
        as u32;
    let mut v44372: u32 = (v44371 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v44373: u32 = (v44370 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v44374: u32 = (v44373 as u64).wrapping_sub(v44372 as u64)
        as u32;
    let mut v44375: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v44376: u64 = v44375 ^ (*s).v14059;
    let mut v44377: u32 = v44376 as u32;
    let mut v44378: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44379: u64 = v44333.wrapping_add(v44378);
    let mut v44380: u64 = profile_read((*s).ctx, v44379, 1 as u64);
    let mut v44381: u32 = (v44374 as u64 ^ v44377 as u64) as u32;
    let mut v44382: u32 = (v44381 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v44383: u64 = v44382 as u64;
    let mut v44384: u64 = v44380 << 2 as u64;
    let mut v44385: u64 = v44384 & 1020 as u64 as u64;
    let mut v44386: u64 = v44385.wrapping_add(v44378);
    profile_write((*s).ctx, v44386, 4 as u64, v44383);
    let mut v44388: u64 = profile_read((*s).ctx, (*s).v14058, 4 as u64);
    let mut v44389: u64 = v44388 ^ (*s).v14157;
    let mut v44390: u32 = v44389 as u32;
    let mut v44391: u32 = (v44390 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v44392: u64 = v44391 as u64;
    let mut v44393: u64 = v44254
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v44393);
    let mut v44395: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v44396: u32 = (v44260 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v44397: u64 = v44333.wrapping_add(v44395);
    profile_write((*s).ctx, v44397, 4 as u64, v44392);
    let mut v44399: u64 = v44396 as i32 as u64;
    let mut v44400: u64 = v44399 << 2 as u64;
    let mut v44401: u64 = v44400.wrapping_add((*s).v61);
    let mut v44402: u64 = profile_read((*s).ctx, v44401, 4 as u64);
    let mut v44403: u64 = v44402
        & 4294967295 as u64 as u64;
    let mut v44404: u8 = ((v44403 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v44404 != 0 {
        return 219 as u32
    } else {
        (*s).v68 = 204538 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_219(mut s: *mut forward_state) -> u32 {
    let mut v44406: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v44407: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v44408: u32 = v44407 as u32;
    let mut v44409: u32 = (v44408 as u64
        & 199 as u64 as u64) as u32;
    let mut v44410: u32 = ((v44408 as u64) << 1 as u64)
        as u32;
    let mut v44411: u32 = (v44410 as u64
        & 10 as u64 as u64) as u32;
    let mut v44412: u32 = v44406 as u32;
    let mut v44413: u32 = (v44412 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v44414: u32 = (v44409 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v44415: u32 = (v44414 as u64).wrapping_sub(v44411 as u64)
        as u32;
    let mut v44416: u64 = v44413 as i32 as u64;
    let mut v44417: u32 = (v44415 as u64 >> 1 as u64)
        as u32;
    let mut v44418: u32 = (v44417 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v44419: u32 = ((v44418 as u64) << 1 as u64)
        as u32;
    let mut v44420: u32 = (v44419 as u64
        & 96 as u64 as u64) as u32;
    let mut v44421: u32 = (v44418 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v44422: u32 = (v44421 as u64).wrapping_sub(v44420 as u64)
        as u32;
    let mut v44423: u32 = (v44422 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v44424: u32 = ((v44423 as u64) << 1 as u64)
        as u32;
    let mut v44425: u32 = (v44424 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v44426: u32 = (v44423 as u64).wrapping_sub(v44425 as u64)
        as u32;
    let mut v44427: u32 = (v44426 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v44428: u32 = (v44427 as u64
        ^ 428247210 as u64 as u64) as u32;
    let mut v44429: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v44430: u32 = v44429 as u32;
    let mut v44431: u32 = (v44428 as u64 & v44430 as u64) as u32;
    let mut v44432: u32 = ((v44431 as u64) << 1 as u64)
        as u32;
    let mut v44433: u32 = (v44432 as u64
        & 206 as u64 as u64) as u32;
    let mut v44434: u32 = (v44431 as u64).wrapping_sub(v44433 as u64)
        as u32;
    let mut v44435: u8 = v44434 as u8;
    let mut v44436: u8 = (v44435 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v44437: u8 = (v44436 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v44438: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v44439: u8 = v44438 as u8;
    let mut v44440: u8 = (v44439 as u64
        & 31 as u64 as u64) as u8;
    let mut v44441: u8 = (v44437 as u64 >> v44440 as i32)
        as u8;
    let mut v44442: u64 = v44416 << 3 as u64;
    let mut v44443: u64 = v44442.wrapping_add((*s).v84);
    let mut v44444: u64 = profile_read((*s).ctx, v44443, 8 as u64);
    let mut v44445: u8 = ((v44441 as u64) << 1 as u64)
        as u8;
    let mut v44446: u8 = v44427 as u8;
    let mut v44447: u8 = (v44446 as u64
        ^ 170 as u64 as u64) as u8;
    let mut v44448: u8 = (v44445 as u64
        & 20 as u64 as u64) as u8;
    let mut v44449: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v44450: u8 = v44449 as u8;
    let mut v44451: u8 = (v44450 as u64
        & 31 as u64 as u64) as u8;
    let mut v44452: u8 = ((v44447 as u64) << v44451 as i32)
        as u8;
    let mut v44453: u8 = ((v44452 as u64) << 1 as u64)
        as u8;
    let mut v44454: u8 = (v44453 as u64
        & 100 as u64 as u64) as u8;
    let mut v44455: u64 = v44444
        .wrapping_add(18446744072017982890 as u64 as u64);
    let mut v44456: u64 = profile_read((*s).ctx, v44455, 4 as u64);
    let mut v44457: u32 = v44456 as u32;
    let mut v44458: u32 = (v44457 as u64
        ^ 2885863540 as u64 as u64) as u32;
    let mut v44459: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v44460: u32 = v44459 as u32;
    let mut v44461: u32 = (v44458 as u64 & v44460 as u64) as u32;
    let mut v44462: u32 = ((v44461 as u64) << 1 as u64)
        as u32;
    let mut v44463: u32 = (v44462 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v44464: u32 = (v44461 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v44465: u32 = (v44464 as u64).wrapping_sub(v44463 as u64)
        as u32;
    let mut v44466: u8 = (v44441 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v44467: u8 = (v44466 as u64).wrapping_sub(v44448 as u64)
        as u8;
    let mut v44468: u8 = (v44452 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v44469: u8 = (v44468 as u64).wrapping_sub(v44454 as u64)
        as u8;
    let mut v44470: u32 = (v44465 as u64 >> 1 as u64)
        as u32;
    let mut v44471: u8 = (v44469 as u64 ^ v44467 as u64) as u8;
    let mut v44472: u8 = (v44471 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v44473: u8 = (v44472 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v44474: u32 = v44473 as u32;
    let mut v44475: u64 = v44473 as u64;
    let mut v44476: u32 = (v44474 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v44477: u32 = ((v44474 as u64) << 1 as u64)
        as u32;
    let mut v44478: u32 = (v44477 as u64
        & 500 as u64 as u64) as u32;
    let mut v44479: u32 = (v44476 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v44480: u32 = (v44479 as u64).wrapping_add(v44478 as u64)
        as u32;
    let mut v44481: u64 = v44480 as u64;
    let mut v44482: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44483: u32 = (v44470 as u64 ^ v44457 as u64) as u32;
    let mut v44484: u32 = (v44483 as u64
        ^ 2724496924 as u64 as u64) as u32;
    let mut v44485: u64 = v44475 << 2 as u64;
    let mut v44486: u64 = v44485.wrapping_add(v44482);
    profile_write((*s).ctx, v44486, 4 as u64, v44481);
    let mut v44488: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v44489: u32 = v44488 as u32;
    let mut v44490: u32 = (v44484 as u64 & v44489 as u64) as u32;
    let mut v44491: u32 = ((v44490 as u64) << 1 as u64)
        as u32;
    let mut v44492: u32 = (v44491 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v44493: u32 = (v44490 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v44494: u32 = (v44493 as u64).wrapping_sub(v44492 as u64)
        as u32;
    let mut v44495: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v44496: u32 = v44495 as u32;
    let mut v44497: u32 = (v44484 as u64 & v44496 as u64) as u32;
    let mut v44498: u32 = ((v44497 as u64) << 1 as u64)
        as u32;
    let mut v44499: u32 = (v44498 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v44500: u32 = (v44497 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v44501: u32 = (v44500 as u64).wrapping_sub(v44499 as u64)
        as u32;
    let mut v44502: u32 = (v44494 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v44503: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v44504: u32 = v44503 as u32;
    let mut v44505: u32 = (v44504 as u64
        & 31 as u64 as u64) as u32;
    let mut v44506: u32 = ((v44502 as u64) << v44505) as u32;
    let mut v44507: u32 = ((v44506 as u64) << 1 as u64)
        as u32;
    let mut v44508: u32 = (v44507 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v44509: u32 = (v44501 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v44510: u32 = (v44506 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v44511: u32 = (v44510 as u64).wrapping_sub(v44508 as u64)
        as u32;
    let mut v44512: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v44513: u32 = v44512 as u32;
    let mut v44514: u32 = (v44513 as u64
        & 31 as u64 as u64) as u32;
    let mut v44515: u32 = (v44509 as u64 >> v44514) as u32;
    let mut v44516: u32 = ((v44515 as u64) << 1 as u64)
        as u32;
    let mut v44517: u32 = (v44516 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v44518: u32 = (v44515 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v44519: u32 = (v44518 as u64).wrapping_sub(v44517 as u64)
        as u32;
    let mut v44520: u32 = (v44519 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v44521: u32 = (v44511 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v44522: u32 = (v44521 as u64 | v44520 as u64) as u32;
    let mut v44523: u32 = ((v44522 as u64) << 1 as u64)
        as u32;
    let mut v44524: u32 = (v44523 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v44525: u32 = (v44522 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v44526: u32 = (v44525 as u64).wrapping_sub(v44524 as u64)
        as u32;
    let mut v44527: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v44528: u64 = v44527 ^ (*s).v14059;
    let mut v44529: u32 = v44528 as u32;
    let mut v44530: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44531: u64 = v44485.wrapping_add(v44530);
    let mut v44532: u64 = profile_read((*s).ctx, v44531, 1 as u64);
    let mut v44533: u32 = (v44526 as u64 ^ v44529 as u64) as u32;
    let mut v44534: u32 = (v44533 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v44535: u64 = v44534 as u64;
    let mut v44536: u64 = v44532 << 2 as u64;
    let mut v44537: u64 = v44536 & 1020 as u64 as u64;
    let mut v44538: u64 = v44537.wrapping_add(v44530);
    profile_write((*s).ctx, v44538, 4 as u64, v44535);
    let mut v44540: u64 = (*s)
        .v14058
        .wrapping_add(4 as u64 as u64);
    let mut v44541: u64 = profile_read((*s).ctx, v44540, 4 as u64);
    let mut v44542: u64 = v44541 ^ (*s).v14157;
    let mut v44543: u32 = v44542 as u32;
    let mut v44544: u32 = (v44543 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v44545: u64 = v44544 as u64;
    let mut v44546: u64 = v44406
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v44546);
    let mut v44548: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v44549: u32 = (v44412 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v44550: u64 = v44485.wrapping_add(v44548);
    profile_write((*s).ctx, v44550, 4 as u64, v44545);
    let mut v44552: u64 = v44549 as i32 as u64;
    let mut v44553: u64 = v44552 << 2 as u64;
    let mut v44554: u64 = v44553.wrapping_add((*s).v61);
    let mut v44555: u64 = profile_read((*s).ctx, v44554, 4 as u64);
    let mut v44556: u64 = v44555
        & 4294967295 as u64 as u64;
    let mut v44557: u8 = ((v44556 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v44557 != 0 {
        return 220 as u32
    } else {
        (*s).v68 = 204690 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_220(mut s: *mut forward_state) -> u32 {
    let mut v44559: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v44560: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v44561: u32 = v44560 as u32;
    let mut v44562: u32 = (v44561 as u64
        & 200 as u64 as u64) as u32;
    let mut v44563: u32 = ((v44561 as u64) << 1 as u64)
        as u32;
    let mut v44564: u32 = (v44563 as u64
        & 16 as u64 as u64) as u32;
    let mut v44565: u32 = v44559 as u32;
    let mut v44566: u32 = (v44565 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v44567: u32 = (v44562 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v44568: u32 = (v44567 as u64).wrapping_sub(v44564 as u64)
        as u32;
    let mut v44569: u64 = v44566 as i32 as u64;
    let mut v44570: u32 = (v44568 as u64 >> 1 as u64)
        as u32;
    let mut v44571: u32 = (v44570 as u64
        & 126 as u64 as u64) as u32;
    let mut v44572: u32 = (v44571 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v44573: u32 = ((v44572 as u64) << 1 as u64)
        as u32;
    let mut v44574: u32 = (v44573 as u64
        & 96 as u64 as u64) as u32;
    let mut v44575: u32 = (v44572 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v44576: u32 = (v44575 as u64).wrapping_sub(v44574 as u64)
        as u32;
    let mut v44577: u32 = (v44576 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v44578: u32 = ((v44577 as u64) << 1 as u64)
        as u32;
    let mut v44579: u32 = (v44578 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v44580: u32 = (v44577 as u64).wrapping_sub(v44579 as u64)
        as u32;
    let mut v44581: u32 = (v44580 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v44582: u32 = (v44581 as u64
        ^ 428247205 as u64 as u64) as u32;
    let mut v44583: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v44584: u32 = v44583 as u32;
    let mut v44585: u32 = (v44582 as u64 & v44584 as u64) as u32;
    let mut v44586: u32 = ((v44585 as u64) << 1 as u64)
        as u32;
    let mut v44587: u32 = (v44586 as u64
        & 206 as u64 as u64) as u32;
    let mut v44588: u32 = (v44585 as u64).wrapping_sub(v44587 as u64)
        as u32;
    let mut v44589: u8 = v44588 as u8;
    let mut v44590: u8 = (v44589 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v44591: u8 = (v44590 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v44592: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v44593: u8 = v44592 as u8;
    let mut v44594: u8 = (v44593 as u64
        & 31 as u64 as u64) as u8;
    let mut v44595: u8 = (v44591 as u64 >> v44594 as i32)
        as u8;
    let mut v44596: u64 = v44569 << 3 as u64;
    let mut v44597: u64 = v44596.wrapping_add((*s).v84);
    let mut v44598: u64 = profile_read((*s).ctx, v44597, 8 as u64);
    let mut v44599: u8 = ((v44595 as u64) << 1 as u64)
        as u8;
    let mut v44600: u8 = v44581 as u8;
    let mut v44601: u8 = (v44600 as u64
        ^ 165 as u64 as u64) as u8;
    let mut v44602: u8 = (v44599 as u64
        & 20 as u64 as u64) as u8;
    let mut v44603: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v44604: u8 = v44603 as u8;
    let mut v44605: u8 = (v44604 as u64
        & 31 as u64 as u64) as u8;
    let mut v44606: u8 = ((v44601 as u64) << v44605 as i32)
        as u8;
    let mut v44607: u8 = ((v44606 as u64) << 1 as u64)
        as u8;
    let mut v44608: u8 = (v44607 as u64
        & 100 as u64 as u64) as u8;
    let mut v44609: u64 = v44598
        .wrapping_add(18446744072017982886 as u64 as u64);
    let mut v44610: u64 = profile_read((*s).ctx, v44609, 4 as u64);
    let mut v44611: u32 = v44610 as u32;
    let mut v44612: u32 = (v44611 as u64
        ^ 2885863547 as u64 as u64) as u32;
    let mut v44613: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v44614: u32 = v44613 as u32;
    let mut v44615: u32 = (v44612 as u64 & v44614 as u64) as u32;
    let mut v44616: u32 = ((v44615 as u64) << 1 as u64)
        as u32;
    let mut v44617: u32 = (v44616 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v44618: u32 = (v44615 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v44619: u32 = (v44618 as u64).wrapping_sub(v44617 as u64)
        as u32;
    let mut v44620: u8 = (v44595 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v44621: u8 = (v44620 as u64).wrapping_sub(v44602 as u64)
        as u8;
    let mut v44622: u8 = (v44606 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v44623: u8 = (v44622 as u64).wrapping_sub(v44608 as u64)
        as u8;
    let mut v44624: u32 = (v44619 as u64 >> 1 as u64)
        as u32;
    let mut v44625: u8 = (v44623 as u64 ^ v44621 as u64) as u8;
    let mut v44626: u8 = (v44625 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v44627: u8 = (v44626 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v44628: u32 = v44627 as u32;
    let mut v44629: u64 = v44627 as u64;
    let mut v44630: u32 = (v44628 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v44631: u32 = ((v44628 as u64) << 1 as u64)
        as u32;
    let mut v44632: u32 = (v44631 as u64
        & 500 as u64 as u64) as u32;
    let mut v44633: u32 = (v44630 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v44634: u32 = (v44633 as u64).wrapping_add(v44632 as u64)
        as u32;
    let mut v44635: u64 = v44634 as u64;
    let mut v44636: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44637: u32 = (v44624 as u64 ^ v44611 as u64) as u32;
    let mut v44638: u32 = (v44637 as u64
        ^ 2724496915 as u64 as u64) as u32;
    let mut v44639: u64 = v44629 << 2 as u64;
    let mut v44640: u64 = v44639.wrapping_add(v44636);
    profile_write((*s).ctx, v44640, 4 as u64, v44635);
    let mut v44642: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v44643: u32 = v44642 as u32;
    let mut v44644: u32 = (v44638 as u64 & v44643 as u64) as u32;
    let mut v44645: u32 = ((v44644 as u64) << 1 as u64)
        as u32;
    let mut v44646: u32 = (v44645 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v44647: u32 = (v44644 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v44648: u32 = (v44647 as u64).wrapping_sub(v44646 as u64)
        as u32;
    let mut v44649: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v44650: u32 = v44649 as u32;
    let mut v44651: u32 = (v44638 as u64 & v44650 as u64) as u32;
    let mut v44652: u32 = ((v44651 as u64) << 1 as u64)
        as u32;
    let mut v44653: u32 = (v44652 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v44654: u32 = (v44651 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v44655: u32 = (v44654 as u64).wrapping_sub(v44653 as u64)
        as u32;
    let mut v44656: u32 = (v44648 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v44657: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v44658: u32 = v44657 as u32;
    let mut v44659: u32 = (v44658 as u64
        & 31 as u64 as u64) as u32;
    let mut v44660: u32 = ((v44656 as u64) << v44659) as u32;
    let mut v44661: u32 = ((v44660 as u64) << 1 as u64)
        as u32;
    let mut v44662: u32 = (v44661 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v44663: u32 = (v44655 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v44664: u32 = (v44660 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v44665: u32 = (v44664 as u64).wrapping_sub(v44662 as u64)
        as u32;
    let mut v44666: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v44667: u32 = v44666 as u32;
    let mut v44668: u32 = (v44667 as u64
        & 31 as u64 as u64) as u32;
    let mut v44669: u32 = (v44663 as u64 >> v44668) as u32;
    let mut v44670: u32 = ((v44669 as u64) << 1 as u64)
        as u32;
    let mut v44671: u32 = (v44670 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v44672: u32 = (v44669 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v44673: u32 = (v44672 as u64).wrapping_sub(v44671 as u64)
        as u32;
    let mut v44674: u32 = (v44673 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v44675: u32 = (v44665 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v44676: u32 = (v44675 as u64 | v44674 as u64) as u32;
    let mut v44677: u32 = ((v44676 as u64) << 1 as u64)
        as u32;
    let mut v44678: u32 = (v44677 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v44679: u32 = (v44676 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v44680: u32 = (v44679 as u64).wrapping_sub(v44678 as u64)
        as u32;
    let mut v44681: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v44682: u64 = v44681 ^ (*s).v14059;
    let mut v44683: u32 = v44682 as u32;
    let mut v44684: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44685: u64 = v44639.wrapping_add(v44684);
    let mut v44686: u64 = profile_read((*s).ctx, v44685, 1 as u64);
    let mut v44687: u32 = (v44680 as u64 ^ v44683 as u64) as u32;
    let mut v44688: u32 = (v44687 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v44689: u64 = v44688 as u64;
    let mut v44690: u64 = v44686 << 2 as u64;
    let mut v44691: u64 = v44690 & 1020 as u64 as u64;
    let mut v44692: u64 = v44691.wrapping_add(v44684);
    profile_write((*s).ctx, v44692, 4 as u64, v44689);
    let mut v44694: u64 = (*s)
        .v14058
        .wrapping_add(56 as u64 as u64);
    let mut v44695: u64 = profile_read((*s).ctx, v44694, 4 as u64);
    let mut v44696: u64 = v44695 ^ (*s).v14157;
    let mut v44697: u32 = v44696 as u32;
    let mut v44698: u32 = (v44697 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v44699: u64 = v44698 as u64;
    let mut v44700: u64 = v44559
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v44700);
    let mut v44702: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v44703: u32 = (v44565 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v44704: u64 = v44639.wrapping_add(v44702);
    profile_write((*s).ctx, v44704, 4 as u64, v44699);
    let mut v44706: u64 = v44703 as i32 as u64;
    let mut v44707: u64 = v44706 << 2 as u64;
    let mut v44708: u64 = v44707.wrapping_add((*s).v61);
    let mut v44709: u64 = profile_read((*s).ctx, v44708, 4 as u64);
    let mut v44710: u64 = v44709
        & 4294967295 as u64 as u64;
    let mut v44711: u8 = ((v44710 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v44711 != 0 {
        return 221 as u32
    } else {
        (*s).v68 = 204842 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_221(mut s: *mut forward_state) -> u32 {
    let mut v44713: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v44714: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v44715: u32 = v44714 as u32;
    let mut v44716: u32 = (v44715 as u64
        & 201 as u64 as u64) as u32;
    let mut v44717: u32 = ((v44715 as u64) << 1 as u64)
        as u32;
    let mut v44718: u32 = (v44717 as u64
        & 18 as u64 as u64) as u32;
    let mut v44719: u32 = v44713 as u32;
    let mut v44720: u32 = (v44719 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v44721: u32 = (v44716 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v44722: u32 = (v44721 as u64).wrapping_sub(v44718 as u64)
        as u32;
    let mut v44723: u64 = v44720 as i32 as u64;
    let mut v44724: u32 = (v44722 as u64 >> 1 as u64)
        as u32;
    let mut v44725: u32 = (v44724 as u64
        & 127 as u64 as u64) as u32;
    let mut v44726: u32 = (v44725 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v44727: u32 = ((v44726 as u64) << 1 as u64)
        as u32;
    let mut v44728: u32 = (v44727 as u64
        & 96 as u64 as u64) as u32;
    let mut v44729: u32 = (v44726 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v44730: u32 = (v44729 as u64).wrapping_sub(v44728 as u64)
        as u32;
    let mut v44731: u32 = (v44730 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v44732: u32 = ((v44731 as u64) << 1 as u64)
        as u32;
    let mut v44733: u32 = (v44732 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v44734: u32 = (v44731 as u64).wrapping_sub(v44733 as u64)
        as u32;
    let mut v44735: u32 = (v44734 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v44736: u32 = (v44735 as u64
        ^ 428247204 as u64 as u64) as u32;
    let mut v44737: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v44738: u32 = v44737 as u32;
    let mut v44739: u32 = (v44736 as u64 & v44738 as u64) as u32;
    let mut v44740: u32 = ((v44739 as u64) << 1 as u64)
        as u32;
    let mut v44741: u32 = (v44740 as u64
        & 206 as u64 as u64) as u32;
    let mut v44742: u32 = (v44739 as u64).wrapping_sub(v44741 as u64)
        as u32;
    let mut v44743: u8 = v44742 as u8;
    let mut v44744: u8 = (v44743 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v44745: u8 = (v44744 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v44746: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v44747: u8 = v44746 as u8;
    let mut v44748: u8 = (v44747 as u64
        & 31 as u64 as u64) as u8;
    let mut v44749: u8 = (v44745 as u64 >> v44748 as i32)
        as u8;
    let mut v44750: u64 = v44723 << 3 as u64;
    let mut v44751: u64 = v44750.wrapping_add((*s).v84);
    let mut v44752: u64 = profile_read((*s).ctx, v44751, 8 as u64);
    let mut v44753: u8 = ((v44749 as u64) << 1 as u64)
        as u8;
    let mut v44754: u8 = v44735 as u8;
    let mut v44755: u8 = (v44754 as u64
        ^ 164 as u64 as u64) as u8;
    let mut v44756: u8 = (v44753 as u64
        & 20 as u64 as u64) as u8;
    let mut v44757: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v44758: u8 = v44757 as u8;
    let mut v44759: u8 = (v44758 as u64
        & 31 as u64 as u64) as u8;
    let mut v44760: u8 = ((v44755 as u64) << v44759 as i32)
        as u8;
    let mut v44761: u8 = ((v44760 as u64) << 1 as u64)
        as u8;
    let mut v44762: u8 = (v44761 as u64
        & 100 as u64 as u64) as u8;
    let mut v44763: u64 = v44752
        .wrapping_add(18446744072017982882 as u64 as u64);
    let mut v44764: u64 = profile_read((*s).ctx, v44763, 4 as u64);
    let mut v44765: u32 = v44764 as u32;
    let mut v44766: u32 = (v44765 as u64
        ^ 2885863546 as u64 as u64) as u32;
    let mut v44767: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v44768: u32 = v44767 as u32;
    let mut v44769: u32 = (v44766 as u64 & v44768 as u64) as u32;
    let mut v44770: u32 = ((v44769 as u64) << 1 as u64)
        as u32;
    let mut v44771: u32 = (v44770 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v44772: u32 = (v44769 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v44773: u32 = (v44772 as u64).wrapping_sub(v44771 as u64)
        as u32;
    let mut v44774: u8 = (v44749 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v44775: u8 = (v44774 as u64).wrapping_sub(v44756 as u64)
        as u8;
    let mut v44776: u8 = (v44760 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v44777: u8 = (v44776 as u64).wrapping_sub(v44762 as u64)
        as u8;
    let mut v44778: u32 = (v44773 as u64 >> 1 as u64)
        as u32;
    let mut v44779: u8 = (v44777 as u64 ^ v44775 as u64) as u8;
    let mut v44780: u8 = (v44779 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v44781: u8 = (v44780 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v44782: u32 = v44781 as u32;
    let mut v44783: u64 = v44781 as u64;
    let mut v44784: u32 = (v44782 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v44785: u32 = ((v44782 as u64) << 1 as u64)
        as u32;
    let mut v44786: u32 = (v44785 as u64
        & 500 as u64 as u64) as u32;
    let mut v44787: u32 = (v44784 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v44788: u32 = (v44787 as u64).wrapping_add(v44786 as u64)
        as u32;
    let mut v44789: u64 = v44788 as u64;
    let mut v44790: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44791: u32 = (v44778 as u64 ^ v44765 as u64) as u32;
    let mut v44792: u32 = (v44791 as u64
        ^ 2724496914 as u64 as u64) as u32;
    let mut v44793: u64 = v44783 << 2 as u64;
    let mut v44794: u64 = v44793.wrapping_add(v44790);
    profile_write((*s).ctx, v44794, 4 as u64, v44789);
    let mut v44796: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v44797: u32 = v44796 as u32;
    let mut v44798: u32 = (v44792 as u64 & v44797 as u64) as u32;
    let mut v44799: u32 = ((v44798 as u64) << 1 as u64)
        as u32;
    let mut v44800: u32 = (v44799 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v44801: u32 = (v44798 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v44802: u32 = (v44801 as u64).wrapping_sub(v44800 as u64)
        as u32;
    let mut v44803: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v44804: u32 = v44803 as u32;
    let mut v44805: u32 = (v44792 as u64 & v44804 as u64) as u32;
    let mut v44806: u32 = ((v44805 as u64) << 1 as u64)
        as u32;
    let mut v44807: u32 = (v44806 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v44808: u32 = (v44805 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v44809: u32 = (v44808 as u64).wrapping_sub(v44807 as u64)
        as u32;
    let mut v44810: u32 = (v44802 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v44811: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v44812: u32 = v44811 as u32;
    let mut v44813: u32 = (v44812 as u64
        & 31 as u64 as u64) as u32;
    let mut v44814: u32 = ((v44810 as u64) << v44813) as u32;
    let mut v44815: u32 = ((v44814 as u64) << 1 as u64)
        as u32;
    let mut v44816: u32 = (v44815 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v44817: u32 = (v44809 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v44818: u32 = (v44814 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v44819: u32 = (v44818 as u64).wrapping_sub(v44816 as u64)
        as u32;
    let mut v44820: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v44821: u32 = v44820 as u32;
    let mut v44822: u32 = (v44821 as u64
        & 31 as u64 as u64) as u32;
    let mut v44823: u32 = (v44817 as u64 >> v44822) as u32;
    let mut v44824: u32 = ((v44823 as u64) << 1 as u64)
        as u32;
    let mut v44825: u32 = (v44824 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v44826: u32 = (v44823 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v44827: u32 = (v44826 as u64).wrapping_sub(v44825 as u64)
        as u32;
    let mut v44828: u32 = (v44827 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v44829: u32 = (v44819 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v44830: u32 = (v44829 as u64 | v44828 as u64) as u32;
    let mut v44831: u32 = ((v44830 as u64) << 1 as u64)
        as u32;
    let mut v44832: u32 = (v44831 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v44833: u32 = (v44830 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v44834: u32 = (v44833 as u64).wrapping_sub(v44832 as u64)
        as u32;
    let mut v44835: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v44836: u64 = v44835 ^ (*s).v14059;
    let mut v44837: u32 = v44836 as u32;
    let mut v44838: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44839: u64 = v44793.wrapping_add(v44838);
    let mut v44840: u64 = profile_read((*s).ctx, v44839, 1 as u64);
    let mut v44841: u32 = (v44834 as u64 ^ v44837 as u64) as u32;
    let mut v44842: u32 = (v44841 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v44843: u64 = v44842 as u64;
    let mut v44844: u64 = v44840 << 2 as u64;
    let mut v44845: u64 = v44844 & 1020 as u64 as u64;
    let mut v44846: u64 = v44845.wrapping_add(v44838);
    profile_write((*s).ctx, v44846, 4 as u64, v44843);
    let mut v44848: u64 = (*s)
        .v14058
        .wrapping_add(60 as u64 as u64);
    let mut v44849: u64 = profile_read((*s).ctx, v44848, 4 as u64);
    let mut v44850: u64 = v44849 ^ (*s).v14157;
    let mut v44851: u32 = v44850 as u32;
    let mut v44852: u32 = (v44851 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v44853: u64 = v44852 as u64;
    let mut v44854: u64 = v44713
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v44854);
    let mut v44856: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v44857: u32 = (v44719 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v44858: u64 = v44793.wrapping_add(v44856);
    profile_write((*s).ctx, v44858, 4 as u64, v44853);
    let mut v44860: u64 = v44857 as i32 as u64;
    let mut v44861: u64 = v44860 << 2 as u64;
    let mut v44862: u64 = v44861.wrapping_add((*s).v61);
    let mut v44863: u64 = profile_read((*s).ctx, v44862, 4 as u64);
    let mut v44864: u64 = v44863
        & 4294967295 as u64 as u64;
    let mut v44865: u8 = ((v44864 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v44865 != 0 {
        return 222 as u32
    } else {
        (*s).v68 = 204994 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_222(mut s: *mut forward_state) -> u32 {
    let mut v44867: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v44868: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v44869: u32 = v44868 as u32;
    let mut v44870: u32 = (v44869 as u64
        & 202 as u64 as u64) as u32;
    let mut v44871: u32 = ((v44869 as u64) << 1 as u64)
        as u32;
    let mut v44872: u32 = (v44871 as u64
        & 16 as u64 as u64) as u32;
    let mut v44873: u32 = v44867 as u32;
    let mut v44874: u32 = (v44873 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v44875: u32 = (v44870 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v44876: u32 = (v44875 as u64).wrapping_sub(v44872 as u64)
        as u32;
    let mut v44877: u64 = v44874 as i32 as u64;
    let mut v44878: u32 = (v44876 as u64 >> 1 as u64)
        as u32;
    let mut v44879: u32 = (v44878 as u64
        & 127 as u64 as u64) as u32;
    let mut v44880: u32 = (v44879 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v44881: u32 = ((v44880 as u64) << 1 as u64)
        as u32;
    let mut v44882: u32 = (v44881 as u64
        & 96 as u64 as u64) as u32;
    let mut v44883: u32 = (v44880 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v44884: u32 = (v44883 as u64).wrapping_sub(v44882 as u64)
        as u32;
    let mut v44885: u32 = (v44884 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v44886: u32 = ((v44885 as u64) << 1 as u64)
        as u32;
    let mut v44887: u32 = (v44886 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v44888: u32 = (v44885 as u64).wrapping_sub(v44887 as u64)
        as u32;
    let mut v44889: u32 = (v44888 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v44890: u32 = (v44889 as u64
        ^ 428247207 as u64 as u64) as u32;
    let mut v44891: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v44892: u32 = v44891 as u32;
    let mut v44893: u32 = (v44890 as u64 & v44892 as u64) as u32;
    let mut v44894: u32 = ((v44893 as u64) << 1 as u64)
        as u32;
    let mut v44895: u32 = (v44894 as u64
        & 206 as u64 as u64) as u32;
    let mut v44896: u32 = (v44893 as u64).wrapping_sub(v44895 as u64)
        as u32;
    let mut v44897: u8 = v44896 as u8;
    let mut v44898: u8 = (v44897 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v44899: u8 = (v44898 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v44900: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v44901: u8 = v44900 as u8;
    let mut v44902: u8 = (v44901 as u64
        & 31 as u64 as u64) as u8;
    let mut v44903: u8 = (v44899 as u64 >> v44902 as i32)
        as u8;
    let mut v44904: u64 = v44877 << 3 as u64;
    let mut v44905: u64 = v44904.wrapping_add((*s).v84);
    let mut v44906: u64 = profile_read((*s).ctx, v44905, 8 as u64);
    let mut v44907: u8 = ((v44903 as u64) << 1 as u64)
        as u8;
    let mut v44908: u8 = v44889 as u8;
    let mut v44909: u8 = (v44908 as u64
        ^ 167 as u64 as u64) as u8;
    let mut v44910: u8 = (v44907 as u64
        & 20 as u64 as u64) as u8;
    let mut v44911: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v44912: u8 = v44911 as u8;
    let mut v44913: u8 = (v44912 as u64
        & 31 as u64 as u64) as u8;
    let mut v44914: u8 = ((v44909 as u64) << v44913 as i32)
        as u8;
    let mut v44915: u8 = ((v44914 as u64) << 1 as u64)
        as u8;
    let mut v44916: u8 = (v44915 as u64
        & 100 as u64 as u64) as u8;
    let mut v44917: u64 = v44906
        .wrapping_add(18446744072017982878 as u64 as u64);
    let mut v44918: u64 = profile_read((*s).ctx, v44917, 4 as u64);
    let mut v44919: u32 = v44918 as u32;
    let mut v44920: u32 = (v44919 as u64
        ^ 2885863545 as u64 as u64) as u32;
    let mut v44921: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v44922: u32 = v44921 as u32;
    let mut v44923: u32 = (v44920 as u64 & v44922 as u64) as u32;
    let mut v44924: u32 = ((v44923 as u64) << 1 as u64)
        as u32;
    let mut v44925: u32 = (v44924 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v44926: u32 = (v44923 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v44927: u32 = (v44926 as u64).wrapping_sub(v44925 as u64)
        as u32;
    let mut v44928: u8 = (v44903 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v44929: u8 = (v44928 as u64).wrapping_sub(v44910 as u64)
        as u8;
    let mut v44930: u8 = (v44914 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v44931: u8 = (v44930 as u64).wrapping_sub(v44916 as u64)
        as u8;
    let mut v44932: u32 = (v44927 as u64 >> 1 as u64)
        as u32;
    let mut v44933: u8 = (v44931 as u64 ^ v44929 as u64) as u8;
    let mut v44934: u8 = (v44933 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v44935: u8 = (v44934 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v44936: u32 = v44935 as u32;
    let mut v44937: u64 = v44935 as u64;
    let mut v44938: u32 = (v44936 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v44939: u32 = ((v44936 as u64) << 1 as u64)
        as u32;
    let mut v44940: u32 = (v44939 as u64
        & 500 as u64 as u64) as u32;
    let mut v44941: u32 = (v44938 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v44942: u32 = (v44941 as u64).wrapping_add(v44940 as u64)
        as u32;
    let mut v44943: u64 = v44942 as u64;
    let mut v44944: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44945: u32 = (v44932 as u64 ^ v44919 as u64) as u32;
    let mut v44946: u32 = (v44945 as u64
        ^ 2724496913 as u64 as u64) as u32;
    let mut v44947: u64 = v44937 << 2 as u64;
    let mut v44948: u64 = v44947.wrapping_add(v44944);
    profile_write((*s).ctx, v44948, 4 as u64, v44943);
    let mut v44950: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v44951: u32 = v44950 as u32;
    let mut v44952: u32 = (v44946 as u64 & v44951 as u64) as u32;
    let mut v44953: u32 = ((v44952 as u64) << 1 as u64)
        as u32;
    let mut v44954: u32 = (v44953 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v44955: u32 = (v44952 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v44956: u32 = (v44955 as u64).wrapping_sub(v44954 as u64)
        as u32;
    let mut v44957: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v44958: u32 = v44957 as u32;
    let mut v44959: u32 = (v44946 as u64 & v44958 as u64) as u32;
    let mut v44960: u32 = ((v44959 as u64) << 1 as u64)
        as u32;
    let mut v44961: u32 = (v44960 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v44962: u32 = (v44959 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v44963: u32 = (v44962 as u64).wrapping_sub(v44961 as u64)
        as u32;
    let mut v44964: u32 = (v44956 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v44965: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v44966: u32 = v44965 as u32;
    let mut v44967: u32 = (v44966 as u64
        & 31 as u64 as u64) as u32;
    let mut v44968: u32 = ((v44964 as u64) << v44967) as u32;
    let mut v44969: u32 = ((v44968 as u64) << 1 as u64)
        as u32;
    let mut v44970: u32 = (v44969 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v44971: u32 = (v44963 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v44972: u32 = (v44968 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v44973: u32 = (v44972 as u64).wrapping_sub(v44970 as u64)
        as u32;
    let mut v44974: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v44975: u32 = v44974 as u32;
    let mut v44976: u32 = (v44975 as u64
        & 31 as u64 as u64) as u32;
    let mut v44977: u32 = (v44971 as u64 >> v44976) as u32;
    let mut v44978: u32 = ((v44977 as u64) << 1 as u64)
        as u32;
    let mut v44979: u32 = (v44978 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v44980: u32 = (v44977 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v44981: u32 = (v44980 as u64).wrapping_sub(v44979 as u64)
        as u32;
    let mut v44982: u32 = (v44981 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v44983: u32 = (v44973 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v44984: u32 = (v44983 as u64 | v44982 as u64) as u32;
    let mut v44985: u32 = ((v44984 as u64) << 1 as u64)
        as u32;
    let mut v44986: u32 = (v44985 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v44987: u32 = (v44984 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v44988: u32 = (v44987 as u64).wrapping_sub(v44986 as u64)
        as u32;
    let mut v44989: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v44990: u64 = v44989 ^ (*s).v14059;
    let mut v44991: u32 = v44990 as u32;
    let mut v44992: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v44993: u64 = v44947.wrapping_add(v44992);
    let mut v44994: u64 = profile_read((*s).ctx, v44993, 1 as u64);
    let mut v44995: u32 = (v44988 as u64 ^ v44991 as u64) as u32;
    let mut v44996: u32 = (v44995 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v44997: u64 = v44996 as u64;
    let mut v44998: u64 = v44994 << 2 as u64;
    let mut v44999: u64 = v44998 & 1020 as u64 as u64;
    let mut v45000: u64 = v44999.wrapping_add(v44992);
    profile_write((*s).ctx, v45000, 4 as u64, v44997);
    let mut v45002: u64 = (*s)
        .v14058
        .wrapping_add(48 as u64 as u64);
    let mut v45003: u64 = profile_read((*s).ctx, v45002, 4 as u64);
    let mut v45004: u64 = v45003 ^ (*s).v14157;
    let mut v45005: u32 = v45004 as u32;
    let mut v45006: u32 = (v45005 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v45007: u64 = v45006 as u64;
    let mut v45008: u64 = v44867
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v45008);
    let mut v45010: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v45011: u32 = (v44873 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v45012: u64 = v44947.wrapping_add(v45010);
    profile_write((*s).ctx, v45012, 4 as u64, v45007);
    let mut v45014: u64 = v45011 as i32 as u64;
    let mut v45015: u64 = v45014 << 2 as u64;
    let mut v45016: u64 = v45015.wrapping_add((*s).v61);
    let mut v45017: u64 = profile_read((*s).ctx, v45016, 4 as u64);
    let mut v45018: u64 = v45017
        & 4294967295 as u64 as u64;
    let mut v45019: u8 = ((v45018 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v45019 != 0 {
        return 223 as u32
    } else {
        (*s).v68 = 205146 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_223(mut s: *mut forward_state) -> u32 {
    let mut v45021: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v45022: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v45023: u32 = v45022 as u32;
    let mut v45024: u32 = (v45023 as u64
        & 203 as u64 as u64) as u32;
    let mut v45025: u32 = ((v45023 as u64) << 1 as u64)
        as u32;
    let mut v45026: u32 = (v45025 as u64
        & 18 as u64 as u64) as u32;
    let mut v45027: u32 = v45021 as u32;
    let mut v45028: u32 = (v45027 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v45029: u32 = (v45024 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v45030: u32 = (v45029 as u64).wrapping_sub(v45026 as u64)
        as u32;
    let mut v45031: u64 = v45028 as i32 as u64;
    let mut v45032: u32 = (v45030 as u64 >> 1 as u64)
        as u32;
    let mut v45033: u32 = (v45032 as u64
        & 127 as u64 as u64) as u32;
    let mut v45034: u32 = (v45033 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v45035: u32 = ((v45034 as u64) << 1 as u64)
        as u32;
    let mut v45036: u32 = (v45035 as u64
        & 96 as u64 as u64) as u32;
    let mut v45037: u32 = (v45034 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v45038: u32 = (v45037 as u64).wrapping_sub(v45036 as u64)
        as u32;
    let mut v45039: u32 = (v45038 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v45040: u32 = ((v45039 as u64) << 1 as u64)
        as u32;
    let mut v45041: u32 = (v45040 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v45042: u32 = (v45039 as u64).wrapping_sub(v45041 as u64)
        as u32;
    let mut v45043: u32 = (v45042 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v45044: u32 = (v45043 as u64
        ^ 428247206 as u64 as u64) as u32;
    let mut v45045: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v45046: u32 = v45045 as u32;
    let mut v45047: u32 = (v45044 as u64 & v45046 as u64) as u32;
    let mut v45048: u32 = ((v45047 as u64) << 1 as u64)
        as u32;
    let mut v45049: u32 = (v45048 as u64
        & 206 as u64 as u64) as u32;
    let mut v45050: u32 = (v45047 as u64).wrapping_sub(v45049 as u64)
        as u32;
    let mut v45051: u8 = v45050 as u8;
    let mut v45052: u8 = (v45051 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v45053: u8 = (v45052 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v45054: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v45055: u8 = v45054 as u8;
    let mut v45056: u8 = (v45055 as u64
        & 31 as u64 as u64) as u8;
    let mut v45057: u8 = (v45053 as u64 >> v45056 as i32)
        as u8;
    let mut v45058: u64 = v45031 << 3 as u64;
    let mut v45059: u64 = v45058.wrapping_add((*s).v84);
    let mut v45060: u64 = profile_read((*s).ctx, v45059, 8 as u64);
    let mut v45061: u8 = ((v45057 as u64) << 1 as u64)
        as u8;
    let mut v45062: u8 = v45043 as u8;
    let mut v45063: u8 = (v45062 as u64
        ^ 166 as u64 as u64) as u8;
    let mut v45064: u8 = (v45061 as u64
        & 20 as u64 as u64) as u8;
    let mut v45065: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v45066: u8 = v45065 as u8;
    let mut v45067: u8 = (v45066 as u64
        & 31 as u64 as u64) as u8;
    let mut v45068: u8 = ((v45063 as u64) << v45067 as i32)
        as u8;
    let mut v45069: u8 = ((v45068 as u64) << 1 as u64)
        as u8;
    let mut v45070: u8 = (v45069 as u64
        & 100 as u64 as u64) as u8;
    let mut v45071: u64 = v45060
        .wrapping_add(18446744072017982874 as u64 as u64);
    let mut v45072: u64 = profile_read((*s).ctx, v45071, 4 as u64);
    let mut v45073: u32 = v45072 as u32;
    let mut v45074: u32 = (v45073 as u64
        ^ 2885863544 as u64 as u64) as u32;
    let mut v45075: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v45076: u32 = v45075 as u32;
    let mut v45077: u32 = (v45074 as u64 & v45076 as u64) as u32;
    let mut v45078: u32 = ((v45077 as u64) << 1 as u64)
        as u32;
    let mut v45079: u32 = (v45078 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v45080: u32 = (v45077 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v45081: u32 = (v45080 as u64).wrapping_sub(v45079 as u64)
        as u32;
    let mut v45082: u8 = (v45057 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v45083: u8 = (v45082 as u64).wrapping_sub(v45064 as u64)
        as u8;
    let mut v45084: u8 = (v45068 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v45085: u8 = (v45084 as u64).wrapping_sub(v45070 as u64)
        as u8;
    let mut v45086: u32 = (v45081 as u64 >> 1 as u64)
        as u32;
    let mut v45087: u8 = (v45085 as u64 ^ v45083 as u64) as u8;
    let mut v45088: u8 = (v45087 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v45089: u8 = (v45088 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v45090: u32 = v45089 as u32;
    let mut v45091: u64 = v45089 as u64;
    let mut v45092: u32 = (v45090 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v45093: u32 = ((v45090 as u64) << 1 as u64)
        as u32;
    let mut v45094: u32 = (v45093 as u64
        & 500 as u64 as u64) as u32;
    let mut v45095: u32 = (v45092 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v45096: u32 = (v45095 as u64).wrapping_add(v45094 as u64)
        as u32;
    let mut v45097: u64 = v45096 as u64;
    let mut v45098: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45099: u32 = (v45086 as u64 ^ v45073 as u64) as u32;
    let mut v45100: u32 = (v45099 as u64
        ^ 2724496912 as u64 as u64) as u32;
    let mut v45101: u64 = v45091 << 2 as u64;
    let mut v45102: u64 = v45101.wrapping_add(v45098);
    profile_write((*s).ctx, v45102, 4 as u64, v45097);
    let mut v45104: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v45105: u32 = v45104 as u32;
    let mut v45106: u32 = (v45100 as u64 & v45105 as u64) as u32;
    let mut v45107: u32 = ((v45106 as u64) << 1 as u64)
        as u32;
    let mut v45108: u32 = (v45107 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v45109: u32 = (v45106 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v45110: u32 = (v45109 as u64).wrapping_sub(v45108 as u64)
        as u32;
    let mut v45111: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v45112: u32 = v45111 as u32;
    let mut v45113: u32 = (v45100 as u64 & v45112 as u64) as u32;
    let mut v45114: u32 = ((v45113 as u64) << 1 as u64)
        as u32;
    let mut v45115: u32 = (v45114 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v45116: u32 = (v45113 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v45117: u32 = (v45116 as u64).wrapping_sub(v45115 as u64)
        as u32;
    let mut v45118: u32 = (v45110 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v45119: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v45120: u32 = v45119 as u32;
    let mut v45121: u32 = (v45120 as u64
        & 31 as u64 as u64) as u32;
    let mut v45122: u32 = ((v45118 as u64) << v45121) as u32;
    let mut v45123: u32 = ((v45122 as u64) << 1 as u64)
        as u32;
    let mut v45124: u32 = (v45123 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v45125: u32 = (v45117 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v45126: u32 = (v45122 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v45127: u32 = (v45126 as u64).wrapping_sub(v45124 as u64)
        as u32;
    let mut v45128: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v45129: u32 = v45128 as u32;
    let mut v45130: u32 = (v45129 as u64
        & 31 as u64 as u64) as u32;
    let mut v45131: u32 = (v45125 as u64 >> v45130) as u32;
    let mut v45132: u32 = ((v45131 as u64) << 1 as u64)
        as u32;
    let mut v45133: u32 = (v45132 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v45134: u32 = (v45131 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v45135: u32 = (v45134 as u64).wrapping_sub(v45133 as u64)
        as u32;
    let mut v45136: u32 = (v45135 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v45137: u32 = (v45127 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v45138: u32 = (v45137 as u64 | v45136 as u64) as u32;
    let mut v45139: u32 = ((v45138 as u64) << 1 as u64)
        as u32;
    let mut v45140: u32 = (v45139 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v45141: u32 = (v45138 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v45142: u32 = (v45141 as u64).wrapping_sub(v45140 as u64)
        as u32;
    let mut v45143: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v45144: u64 = v45143 ^ (*s).v14059;
    let mut v45145: u32 = v45144 as u32;
    let mut v45146: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45147: u64 = v45101.wrapping_add(v45146);
    let mut v45148: u64 = profile_read((*s).ctx, v45147, 1 as u64);
    let mut v45149: u32 = (v45142 as u64 ^ v45145 as u64) as u32;
    let mut v45150: u32 = (v45149 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v45151: u64 = v45150 as u64;
    let mut v45152: u64 = v45148 << 2 as u64;
    let mut v45153: u64 = v45152 & 1020 as u64 as u64;
    let mut v45154: u64 = v45153.wrapping_add(v45146);
    profile_write((*s).ctx, v45154, 4 as u64, v45151);
    let mut v45156: u64 = (*s)
        .v14058
        .wrapping_add(52 as u64 as u64);
    let mut v45157: u64 = profile_read((*s).ctx, v45156, 4 as u64);
    let mut v45158: u64 = v45157 ^ (*s).v14157;
    let mut v45159: u32 = v45158 as u32;
    let mut v45160: u32 = (v45159 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v45161: u64 = v45160 as u64;
    let mut v45162: u64 = v45021
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v45162);
    let mut v45164: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v45165: u32 = (v45027 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v45166: u64 = v45101.wrapping_add(v45164);
    profile_write((*s).ctx, v45166, 4 as u64, v45161);
    let mut v45168: u64 = v45165 as i32 as u64;
    let mut v45169: u64 = v45168 << 2 as u64;
    let mut v45170: u64 = v45169.wrapping_add((*s).v61);
    let mut v45171: u64 = profile_read((*s).ctx, v45170, 4 as u64);
    let mut v45172: u64 = v45171
        & 4294967295 as u64 as u64;
    let mut v45173: u8 = ((v45172 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v45173 != 0 {
        return 224 as u32
    } else {
        (*s).v68 = 205298 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_224(mut s: *mut forward_state) -> u32 {
    let mut v45175: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v45176: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v45177: u32 = v45176 as u32;
    let mut v45178: u32 = (v45177 as u64
        & 204 as u64 as u64) as u32;
    let mut v45179: u32 = ((v45177 as u64) << 1 as u64)
        as u32;
    let mut v45180: u32 = (v45179 as u64
        & 24 as u64 as u64) as u32;
    let mut v45181: u32 = v45175 as u32;
    let mut v45182: u32 = (v45181 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v45183: u32 = (v45178 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v45184: u32 = (v45183 as u64).wrapping_sub(v45180 as u64)
        as u32;
    let mut v45185: u64 = v45182 as i32 as u64;
    let mut v45186: u32 = (v45184 as u64 >> 1 as u64)
        as u32;
    let mut v45187: u32 = (v45186 as u64
        & 126 as u64 as u64) as u32;
    let mut v45188: u32 = (v45187 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v45189: u32 = ((v45188 as u64) << 1 as u64)
        as u32;
    let mut v45190: u32 = (v45189 as u64
        & 96 as u64 as u64) as u32;
    let mut v45191: u32 = (v45188 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v45192: u32 = (v45191 as u64).wrapping_sub(v45190 as u64)
        as u32;
    let mut v45193: u32 = (v45192 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v45194: u32 = ((v45193 as u64) << 1 as u64)
        as u32;
    let mut v45195: u32 = (v45194 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v45196: u32 = (v45193 as u64).wrapping_sub(v45195 as u64)
        as u32;
    let mut v45197: u32 = (v45196 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v45198: u32 = (v45197 as u64
        ^ 428247201 as u64 as u64) as u32;
    let mut v45199: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v45200: u32 = v45199 as u32;
    let mut v45201: u32 = (v45198 as u64 & v45200 as u64) as u32;
    let mut v45202: u32 = ((v45201 as u64) << 1 as u64)
        as u32;
    let mut v45203: u32 = (v45202 as u64
        & 206 as u64 as u64) as u32;
    let mut v45204: u32 = (v45201 as u64).wrapping_sub(v45203 as u64)
        as u32;
    let mut v45205: u8 = v45204 as u8;
    let mut v45206: u8 = (v45205 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v45207: u8 = (v45206 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v45208: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v45209: u8 = v45208 as u8;
    let mut v45210: u8 = (v45209 as u64
        & 31 as u64 as u64) as u8;
    let mut v45211: u8 = (v45207 as u64 >> v45210 as i32)
        as u8;
    let mut v45212: u64 = v45185 << 3 as u64;
    let mut v45213: u64 = v45212.wrapping_add((*s).v84);
    let mut v45214: u64 = profile_read((*s).ctx, v45213, 8 as u64);
    let mut v45215: u8 = ((v45211 as u64) << 1 as u64)
        as u8;
    let mut v45216: u8 = v45197 as u8;
    let mut v45217: u8 = (v45216 as u64
        ^ 161 as u64 as u64) as u8;
    let mut v45218: u8 = (v45215 as u64
        & 20 as u64 as u64) as u8;
    let mut v45219: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v45220: u8 = v45219 as u8;
    let mut v45221: u8 = (v45220 as u64
        & 31 as u64 as u64) as u8;
    let mut v45222: u8 = ((v45217 as u64) << v45221 as i32)
        as u8;
    let mut v45223: u8 = ((v45222 as u64) << 1 as u64)
        as u8;
    let mut v45224: u8 = (v45223 as u64
        & 100 as u64 as u64) as u8;
    let mut v45225: u64 = v45214
        .wrapping_add(18446744072017982870 as u64 as u64);
    let mut v45226: u64 = profile_read((*s).ctx, v45225, 4 as u64);
    let mut v45227: u32 = v45226 as u32;
    let mut v45228: u32 = (v45227 as u64
        ^ 2885863551 as u64 as u64) as u32;
    let mut v45229: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v45230: u32 = v45229 as u32;
    let mut v45231: u32 = (v45228 as u64 & v45230 as u64) as u32;
    let mut v45232: u32 = ((v45231 as u64) << 1 as u64)
        as u32;
    let mut v45233: u32 = (v45232 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v45234: u32 = (v45231 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v45235: u32 = (v45234 as u64).wrapping_sub(v45233 as u64)
        as u32;
    let mut v45236: u8 = (v45211 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v45237: u8 = (v45236 as u64).wrapping_sub(v45218 as u64)
        as u8;
    let mut v45238: u8 = (v45222 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v45239: u8 = (v45238 as u64).wrapping_sub(v45224 as u64)
        as u8;
    let mut v45240: u32 = (v45235 as u64 >> 1 as u64)
        as u32;
    let mut v45241: u8 = (v45239 as u64 ^ v45237 as u64) as u8;
    let mut v45242: u8 = (v45241 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v45243: u8 = (v45242 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v45244: u32 = v45243 as u32;
    let mut v45245: u64 = v45243 as u64;
    let mut v45246: u32 = (v45244 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v45247: u32 = ((v45244 as u64) << 1 as u64)
        as u32;
    let mut v45248: u32 = (v45247 as u64
        & 500 as u64 as u64) as u32;
    let mut v45249: u32 = (v45246 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v45250: u32 = (v45249 as u64).wrapping_add(v45248 as u64)
        as u32;
    let mut v45251: u64 = v45250 as u64;
    let mut v45252: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45253: u32 = (v45240 as u64 ^ v45227 as u64) as u32;
    let mut v45254: u32 = (v45253 as u64
        ^ 2724496919 as u64 as u64) as u32;
    let mut v45255: u64 = v45245 << 2 as u64;
    let mut v45256: u64 = v45255.wrapping_add(v45252);
    profile_write((*s).ctx, v45256, 4 as u64, v45251);
    let mut v45258: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v45259: u32 = v45258 as u32;
    let mut v45260: u32 = (v45254 as u64 & v45259 as u64) as u32;
    let mut v45261: u32 = ((v45260 as u64) << 1 as u64)
        as u32;
    let mut v45262: u32 = (v45261 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v45263: u32 = (v45260 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v45264: u32 = (v45263 as u64).wrapping_sub(v45262 as u64)
        as u32;
    let mut v45265: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v45266: u32 = v45265 as u32;
    let mut v45267: u32 = (v45254 as u64 & v45266 as u64) as u32;
    let mut v45268: u32 = ((v45267 as u64) << 1 as u64)
        as u32;
    let mut v45269: u32 = (v45268 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v45270: u32 = (v45267 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v45271: u32 = (v45270 as u64).wrapping_sub(v45269 as u64)
        as u32;
    let mut v45272: u32 = (v45264 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v45273: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v45274: u32 = v45273 as u32;
    let mut v45275: u32 = (v45274 as u64
        & 31 as u64 as u64) as u32;
    let mut v45276: u32 = ((v45272 as u64) << v45275) as u32;
    let mut v45277: u32 = ((v45276 as u64) << 1 as u64)
        as u32;
    let mut v45278: u32 = (v45277 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v45279: u32 = (v45271 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v45280: u32 = (v45276 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v45281: u32 = (v45280 as u64).wrapping_sub(v45278 as u64)
        as u32;
    let mut v45282: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v45283: u32 = v45282 as u32;
    let mut v45284: u32 = (v45283 as u64
        & 31 as u64 as u64) as u32;
    let mut v45285: u32 = (v45279 as u64 >> v45284) as u32;
    let mut v45286: u32 = ((v45285 as u64) << 1 as u64)
        as u32;
    let mut v45287: u32 = (v45286 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v45288: u32 = (v45285 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v45289: u32 = (v45288 as u64).wrapping_sub(v45287 as u64)
        as u32;
    let mut v45290: u32 = (v45289 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v45291: u32 = (v45281 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v45292: u32 = (v45291 as u64 | v45290 as u64) as u32;
    let mut v45293: u32 = ((v45292 as u64) << 1 as u64)
        as u32;
    let mut v45294: u32 = (v45293 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v45295: u32 = (v45292 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v45296: u32 = (v45295 as u64).wrapping_sub(v45294 as u64)
        as u32;
    let mut v45297: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v45298: u64 = v45297 ^ (*s).v14059;
    let mut v45299: u32 = v45298 as u32;
    let mut v45300: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45301: u64 = v45255.wrapping_add(v45300);
    let mut v45302: u64 = profile_read((*s).ctx, v45301, 1 as u64);
    let mut v45303: u32 = (v45296 as u64 ^ v45299 as u64) as u32;
    let mut v45304: u32 = (v45303 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v45305: u64 = v45304 as u64;
    let mut v45306: u64 = v45302 << 2 as u64;
    let mut v45307: u64 = v45306 & 1020 as u64 as u64;
    let mut v45308: u64 = v45307.wrapping_add(v45300);
    profile_write((*s).ctx, v45308, 4 as u64, v45305);
    let mut v45310: u64 = (*s)
        .v14058
        .wrapping_add(40 as u64 as u64);
    let mut v45311: u64 = profile_read((*s).ctx, v45310, 4 as u64);
    let mut v45312: u64 = v45311 ^ (*s).v14157;
    let mut v45313: u32 = v45312 as u32;
    let mut v45314: u32 = (v45313 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v45315: u64 = v45314 as u64;
    let mut v45316: u64 = v45175
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v45316);
    let mut v45318: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v45319: u32 = (v45181 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v45320: u64 = v45255.wrapping_add(v45318);
    profile_write((*s).ctx, v45320, 4 as u64, v45315);
    let mut v45322: u64 = v45319 as i32 as u64;
    let mut v45323: u64 = v45322 << 2 as u64;
    let mut v45324: u64 = v45323.wrapping_add((*s).v61);
    let mut v45325: u64 = profile_read((*s).ctx, v45324, 4 as u64);
    let mut v45326: u64 = v45325
        & 4294967295 as u64 as u64;
    let mut v45327: u8 = ((v45326 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v45327 != 0 {
        return 225 as u32
    } else {
        (*s).v68 = 205450 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_225(mut s: *mut forward_state) -> u32 {
    let mut v45329: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v45330: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v45331: u32 = v45330 as u32;
    let mut v45332: u32 = (v45331 as u64
        & 205 as u64 as u64) as u32;
    let mut v45333: u32 = ((v45331 as u64) << 1 as u64)
        as u32;
    let mut v45334: u32 = (v45333 as u64
        & 26 as u64 as u64) as u32;
    let mut v45335: u32 = v45329 as u32;
    let mut v45336: u32 = (v45335 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v45337: u32 = (v45332 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v45338: u32 = (v45337 as u64).wrapping_sub(v45334 as u64)
        as u32;
    let mut v45339: u64 = v45336 as i32 as u64;
    let mut v45340: u32 = (v45338 as u64 >> 1 as u64)
        as u32;
    let mut v45341: u32 = (v45340 as u64
        & 127 as u64 as u64) as u32;
    let mut v45342: u32 = (v45341 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v45343: u32 = ((v45342 as u64) << 1 as u64)
        as u32;
    let mut v45344: u32 = (v45343 as u64
        & 96 as u64 as u64) as u32;
    let mut v45345: u32 = (v45342 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v45346: u32 = (v45345 as u64).wrapping_sub(v45344 as u64)
        as u32;
    let mut v45347: u32 = (v45346 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v45348: u32 = ((v45347 as u64) << 1 as u64)
        as u32;
    let mut v45349: u32 = (v45348 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v45350: u32 = (v45347 as u64).wrapping_sub(v45349 as u64)
        as u32;
    let mut v45351: u32 = (v45350 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v45352: u32 = (v45351 as u64
        ^ 428247200 as u64 as u64) as u32;
    let mut v45353: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v45354: u32 = v45353 as u32;
    let mut v45355: u32 = (v45352 as u64 & v45354 as u64) as u32;
    let mut v45356: u32 = ((v45355 as u64) << 1 as u64)
        as u32;
    let mut v45357: u32 = (v45356 as u64
        & 206 as u64 as u64) as u32;
    let mut v45358: u32 = (v45355 as u64).wrapping_sub(v45357 as u64)
        as u32;
    let mut v45359: u8 = v45358 as u8;
    let mut v45360: u8 = (v45359 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v45361: u8 = (v45360 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v45362: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v45363: u8 = v45362 as u8;
    let mut v45364: u8 = (v45363 as u64
        & 31 as u64 as u64) as u8;
    let mut v45365: u8 = (v45361 as u64 >> v45364 as i32)
        as u8;
    let mut v45366: u64 = v45339 << 3 as u64;
    let mut v45367: u64 = v45366.wrapping_add((*s).v84);
    let mut v45368: u64 = profile_read((*s).ctx, v45367, 8 as u64);
    let mut v45369: u8 = ((v45365 as u64) << 1 as u64)
        as u8;
    let mut v45370: u8 = v45351 as u8;
    let mut v45371: u8 = (v45370 as u64
        ^ 160 as u64 as u64) as u8;
    let mut v45372: u8 = (v45369 as u64
        & 20 as u64 as u64) as u8;
    let mut v45373: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v45374: u8 = v45373 as u8;
    let mut v45375: u8 = (v45374 as u64
        & 31 as u64 as u64) as u8;
    let mut v45376: u8 = ((v45371 as u64) << v45375 as i32)
        as u8;
    let mut v45377: u8 = ((v45376 as u64) << 1 as u64)
        as u8;
    let mut v45378: u8 = (v45377 as u64
        & 100 as u64 as u64) as u8;
    let mut v45379: u64 = v45368
        .wrapping_add(18446744072017982866 as u64 as u64);
    let mut v45380: u64 = profile_read((*s).ctx, v45379, 4 as u64);
    let mut v45381: u32 = v45380 as u32;
    let mut v45382: u32 = (v45381 as u64
        ^ 2885863550 as u64 as u64) as u32;
    let mut v45383: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v45384: u32 = v45383 as u32;
    let mut v45385: u32 = (v45382 as u64 & v45384 as u64) as u32;
    let mut v45386: u32 = ((v45385 as u64) << 1 as u64)
        as u32;
    let mut v45387: u32 = (v45386 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v45388: u32 = (v45385 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v45389: u32 = (v45388 as u64).wrapping_sub(v45387 as u64)
        as u32;
    let mut v45390: u8 = (v45365 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v45391: u8 = (v45390 as u64).wrapping_sub(v45372 as u64)
        as u8;
    let mut v45392: u8 = (v45376 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v45393: u8 = (v45392 as u64).wrapping_sub(v45378 as u64)
        as u8;
    let mut v45394: u32 = (v45389 as u64 >> 1 as u64)
        as u32;
    let mut v45395: u8 = (v45393 as u64 ^ v45391 as u64) as u8;
    let mut v45396: u8 = (v45395 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v45397: u8 = (v45396 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v45398: u32 = v45397 as u32;
    let mut v45399: u64 = v45397 as u64;
    let mut v45400: u32 = (v45398 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v45401: u32 = ((v45398 as u64) << 1 as u64)
        as u32;
    let mut v45402: u32 = (v45401 as u64
        & 500 as u64 as u64) as u32;
    let mut v45403: u32 = (v45400 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v45404: u32 = (v45403 as u64).wrapping_add(v45402 as u64)
        as u32;
    let mut v45405: u64 = v45404 as u64;
    let mut v45406: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45407: u32 = (v45394 as u64 ^ v45381 as u64) as u32;
    let mut v45408: u32 = (v45407 as u64
        ^ 2724496918 as u64 as u64) as u32;
    let mut v45409: u64 = v45399 << 2 as u64;
    let mut v45410: u64 = v45409.wrapping_add(v45406);
    profile_write((*s).ctx, v45410, 4 as u64, v45405);
    let mut v45412: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v45413: u32 = v45412 as u32;
    let mut v45414: u32 = (v45408 as u64 & v45413 as u64) as u32;
    let mut v45415: u32 = ((v45414 as u64) << 1 as u64)
        as u32;
    let mut v45416: u32 = (v45415 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v45417: u32 = (v45414 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v45418: u32 = (v45417 as u64).wrapping_sub(v45416 as u64)
        as u32;
    let mut v45419: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v45420: u32 = v45419 as u32;
    let mut v45421: u32 = (v45408 as u64 & v45420 as u64) as u32;
    let mut v45422: u32 = ((v45421 as u64) << 1 as u64)
        as u32;
    let mut v45423: u32 = (v45422 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v45424: u32 = (v45421 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v45425: u32 = (v45424 as u64).wrapping_sub(v45423 as u64)
        as u32;
    let mut v45426: u32 = (v45418 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v45427: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v45428: u32 = v45427 as u32;
    let mut v45429: u32 = (v45428 as u64
        & 31 as u64 as u64) as u32;
    let mut v45430: u32 = ((v45426 as u64) << v45429) as u32;
    let mut v45431: u32 = ((v45430 as u64) << 1 as u64)
        as u32;
    let mut v45432: u32 = (v45431 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v45433: u32 = (v45425 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v45434: u32 = (v45430 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v45435: u32 = (v45434 as u64).wrapping_sub(v45432 as u64)
        as u32;
    let mut v45436: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v45437: u32 = v45436 as u32;
    let mut v45438: u32 = (v45437 as u64
        & 31 as u64 as u64) as u32;
    let mut v45439: u32 = (v45433 as u64 >> v45438) as u32;
    let mut v45440: u32 = ((v45439 as u64) << 1 as u64)
        as u32;
    let mut v45441: u32 = (v45440 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v45442: u32 = (v45439 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v45443: u32 = (v45442 as u64).wrapping_sub(v45441 as u64)
        as u32;
    let mut v45444: u32 = (v45443 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v45445: u32 = (v45435 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v45446: u32 = (v45445 as u64 | v45444 as u64) as u32;
    let mut v45447: u32 = ((v45446 as u64) << 1 as u64)
        as u32;
    let mut v45448: u32 = (v45447 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v45449: u32 = (v45446 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v45450: u32 = (v45449 as u64).wrapping_sub(v45448 as u64)
        as u32;
    let mut v45451: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v45452: u64 = v45451 ^ (*s).v14059;
    let mut v45453: u32 = v45452 as u32;
    let mut v45454: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45455: u64 = v45409.wrapping_add(v45454);
    let mut v45456: u64 = profile_read((*s).ctx, v45455, 1 as u64);
    let mut v45457: u32 = (v45450 as u64 ^ v45453 as u64) as u32;
    let mut v45458: u32 = (v45457 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v45459: u64 = v45458 as u64;
    let mut v45460: u64 = v45456 << 2 as u64;
    let mut v45461: u64 = v45460 & 1020 as u64 as u64;
    let mut v45462: u64 = v45461.wrapping_add(v45454);
    profile_write((*s).ctx, v45462, 4 as u64, v45459);
    let mut v45464: u64 = (*s)
        .v14058
        .wrapping_add(44 as u64 as u64);
    let mut v45465: u64 = profile_read((*s).ctx, v45464, 4 as u64);
    let mut v45466: u64 = v45465 ^ (*s).v14157;
    let mut v45467: u32 = v45466 as u32;
    let mut v45468: u32 = (v45467 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v45469: u64 = v45468 as u64;
    let mut v45470: u64 = v45329
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v45470);
    let mut v45472: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v45473: u32 = (v45335 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v45474: u64 = v45409.wrapping_add(v45472);
    profile_write((*s).ctx, v45474, 4 as u64, v45469);
    let mut v45476: u64 = v45473 as i32 as u64;
    let mut v45477: u64 = v45476 << 2 as u64;
    let mut v45478: u64 = v45477.wrapping_add((*s).v61);
    let mut v45479: u64 = profile_read((*s).ctx, v45478, 4 as u64);
    let mut v45480: u64 = v45479
        & 4294967295 as u64 as u64;
    let mut v45481: u8 = ((v45480 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v45481 != 0 {
        return 226 as u32
    } else {
        (*s).v68 = 205602 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_226(mut s: *mut forward_state) -> u32 {
    let mut v45483: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v45484: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v45485: u32 = v45484 as u32;
    let mut v45486: u32 = (v45485 as u64
        & 206 as u64 as u64) as u32;
    let mut v45487: u32 = ((v45485 as u64) << 1 as u64)
        as u32;
    let mut v45488: u32 = (v45487 as u64
        & 24 as u64 as u64) as u32;
    let mut v45489: u32 = v45483 as u32;
    let mut v45490: u32 = (v45489 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v45491: u32 = (v45486 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v45492: u32 = (v45491 as u64).wrapping_sub(v45488 as u64)
        as u32;
    let mut v45493: u64 = v45490 as i32 as u64;
    let mut v45494: u32 = (v45492 as u64 >> 1 as u64)
        as u32;
    let mut v45495: u32 = (v45494 as u64
        & 127 as u64 as u64) as u32;
    let mut v45496: u32 = (v45495 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v45497: u32 = ((v45496 as u64) << 1 as u64)
        as u32;
    let mut v45498: u32 = (v45497 as u64
        & 96 as u64 as u64) as u32;
    let mut v45499: u32 = (v45496 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v45500: u32 = (v45499 as u64).wrapping_sub(v45498 as u64)
        as u32;
    let mut v45501: u32 = (v45500 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v45502: u32 = ((v45501 as u64) << 1 as u64)
        as u32;
    let mut v45503: u32 = (v45502 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v45504: u32 = (v45501 as u64).wrapping_sub(v45503 as u64)
        as u32;
    let mut v45505: u32 = (v45504 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v45506: u32 = (v45505 as u64
        ^ 428247203 as u64 as u64) as u32;
    let mut v45507: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v45508: u32 = v45507 as u32;
    let mut v45509: u32 = (v45506 as u64 & v45508 as u64) as u32;
    let mut v45510: u32 = ((v45509 as u64) << 1 as u64)
        as u32;
    let mut v45511: u32 = (v45510 as u64
        & 206 as u64 as u64) as u32;
    let mut v45512: u32 = (v45509 as u64).wrapping_sub(v45511 as u64)
        as u32;
    let mut v45513: u8 = v45512 as u8;
    let mut v45514: u8 = (v45513 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v45515: u8 = (v45514 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v45516: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v45517: u8 = v45516 as u8;
    let mut v45518: u8 = (v45517 as u64
        & 31 as u64 as u64) as u8;
    let mut v45519: u8 = (v45515 as u64 >> v45518 as i32)
        as u8;
    let mut v45520: u64 = v45493 << 3 as u64;
    let mut v45521: u64 = v45520.wrapping_add((*s).v84);
    let mut v45522: u64 = profile_read((*s).ctx, v45521, 8 as u64);
    let mut v45523: u8 = ((v45519 as u64) << 1 as u64)
        as u8;
    let mut v45524: u8 = v45505 as u8;
    let mut v45525: u8 = (v45524 as u64
        ^ 163 as u64 as u64) as u8;
    let mut v45526: u8 = (v45523 as u64
        & 20 as u64 as u64) as u8;
    let mut v45527: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v45528: u8 = v45527 as u8;
    let mut v45529: u8 = (v45528 as u64
        & 31 as u64 as u64) as u8;
    let mut v45530: u8 = ((v45525 as u64) << v45529 as i32)
        as u8;
    let mut v45531: u8 = ((v45530 as u64) << 1 as u64)
        as u8;
    let mut v45532: u8 = (v45531 as u64
        & 100 as u64 as u64) as u8;
    let mut v45533: u64 = v45522
        .wrapping_add(18446744072017982862 as u64 as u64);
    let mut v45534: u64 = profile_read((*s).ctx, v45533, 4 as u64);
    let mut v45535: u32 = v45534 as u32;
    let mut v45536: u32 = (v45535 as u64
        ^ 2885863549 as u64 as u64) as u32;
    let mut v45537: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v45538: u32 = v45537 as u32;
    let mut v45539: u32 = (v45536 as u64 & v45538 as u64) as u32;
    let mut v45540: u32 = ((v45539 as u64) << 1 as u64)
        as u32;
    let mut v45541: u32 = (v45540 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v45542: u32 = (v45539 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v45543: u32 = (v45542 as u64).wrapping_sub(v45541 as u64)
        as u32;
    let mut v45544: u8 = (v45519 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v45545: u8 = (v45544 as u64).wrapping_sub(v45526 as u64)
        as u8;
    let mut v45546: u8 = (v45530 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v45547: u8 = (v45546 as u64).wrapping_sub(v45532 as u64)
        as u8;
    let mut v45548: u32 = (v45543 as u64 >> 1 as u64)
        as u32;
    let mut v45549: u8 = (v45547 as u64 ^ v45545 as u64) as u8;
    let mut v45550: u8 = (v45549 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v45551: u8 = (v45550 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v45552: u32 = v45551 as u32;
    let mut v45553: u64 = v45551 as u64;
    let mut v45554: u32 = (v45552 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v45555: u32 = ((v45552 as u64) << 1 as u64)
        as u32;
    let mut v45556: u32 = (v45555 as u64
        & 500 as u64 as u64) as u32;
    let mut v45557: u32 = (v45554 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v45558: u32 = (v45557 as u64).wrapping_add(v45556 as u64)
        as u32;
    let mut v45559: u64 = v45558 as u64;
    let mut v45560: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45561: u32 = (v45548 as u64 ^ v45535 as u64) as u32;
    let mut v45562: u32 = (v45561 as u64
        ^ 2724496917 as u64 as u64) as u32;
    let mut v45563: u64 = v45553 << 2 as u64;
    let mut v45564: u64 = v45563.wrapping_add(v45560);
    profile_write((*s).ctx, v45564, 4 as u64, v45559);
    let mut v45566: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v45567: u32 = v45566 as u32;
    let mut v45568: u32 = (v45562 as u64 & v45567 as u64) as u32;
    let mut v45569: u32 = ((v45568 as u64) << 1 as u64)
        as u32;
    let mut v45570: u32 = (v45569 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v45571: u32 = (v45568 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v45572: u32 = (v45571 as u64).wrapping_sub(v45570 as u64)
        as u32;
    let mut v45573: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v45574: u32 = v45573 as u32;
    let mut v45575: u32 = (v45562 as u64 & v45574 as u64) as u32;
    let mut v45576: u32 = ((v45575 as u64) << 1 as u64)
        as u32;
    let mut v45577: u32 = (v45576 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v45578: u32 = (v45575 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v45579: u32 = (v45578 as u64).wrapping_sub(v45577 as u64)
        as u32;
    let mut v45580: u32 = (v45572 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v45581: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v45582: u32 = v45581 as u32;
    let mut v45583: u32 = (v45582 as u64
        & 31 as u64 as u64) as u32;
    let mut v45584: u32 = ((v45580 as u64) << v45583) as u32;
    let mut v45585: u32 = ((v45584 as u64) << 1 as u64)
        as u32;
    let mut v45586: u32 = (v45585 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v45587: u32 = (v45579 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v45588: u32 = (v45584 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v45589: u32 = (v45588 as u64).wrapping_sub(v45586 as u64)
        as u32;
    let mut v45590: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v45591: u32 = v45590 as u32;
    let mut v45592: u32 = (v45591 as u64
        & 31 as u64 as u64) as u32;
    let mut v45593: u32 = (v45587 as u64 >> v45592) as u32;
    let mut v45594: u32 = ((v45593 as u64) << 1 as u64)
        as u32;
    let mut v45595: u32 = (v45594 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v45596: u32 = (v45593 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v45597: u32 = (v45596 as u64).wrapping_sub(v45595 as u64)
        as u32;
    let mut v45598: u32 = (v45597 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v45599: u32 = (v45589 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v45600: u32 = (v45599 as u64 | v45598 as u64) as u32;
    let mut v45601: u32 = ((v45600 as u64) << 1 as u64)
        as u32;
    let mut v45602: u32 = (v45601 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v45603: u32 = (v45600 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v45604: u32 = (v45603 as u64).wrapping_sub(v45602 as u64)
        as u32;
    let mut v45605: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v45606: u64 = v45605 ^ (*s).v14059;
    let mut v45607: u32 = v45606 as u32;
    let mut v45608: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45609: u64 = v45563.wrapping_add(v45608);
    let mut v45610: u64 = profile_read((*s).ctx, v45609, 1 as u64);
    let mut v45611: u32 = (v45604 as u64 ^ v45607 as u64) as u32;
    let mut v45612: u32 = (v45611 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v45613: u64 = v45612 as u64;
    let mut v45614: u64 = v45610 << 2 as u64;
    let mut v45615: u64 = v45614 & 1020 as u64 as u64;
    let mut v45616: u64 = v45615.wrapping_add(v45608);
    profile_write((*s).ctx, v45616, 4 as u64, v45613);
    let mut v45618: u64 = (*s)
        .v14058
        .wrapping_add(32 as u64 as u64);
    let mut v45619: u64 = profile_read((*s).ctx, v45618, 4 as u64);
    let mut v45620: u64 = v45619 ^ (*s).v14157;
    let mut v45621: u32 = v45620 as u32;
    let mut v45622: u32 = (v45621 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v45623: u64 = v45622 as u64;
    let mut v45624: u64 = v45483
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v45624);
    let mut v45626: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v45627: u32 = (v45489 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v45628: u64 = v45563.wrapping_add(v45626);
    profile_write((*s).ctx, v45628, 4 as u64, v45623);
    let mut v45630: u64 = v45627 as i32 as u64;
    let mut v45631: u64 = v45630 << 2 as u64;
    let mut v45632: u64 = v45631.wrapping_add((*s).v61);
    let mut v45633: u64 = profile_read((*s).ctx, v45632, 4 as u64);
    let mut v45634: u64 = v45633
        & 4294967295 as u64 as u64;
    let mut v45635: u8 = ((v45634 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v45635 != 0 {
        return 227 as u32
    } else {
        (*s).v68 = 205754 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_227(mut s: *mut forward_state) -> u32 {
    let mut v45637: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v45638: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v45639: u32 = v45638 as u32;
    let mut v45640: u32 = (v45639 as u64
        & 207 as u64 as u64) as u32;
    let mut v45641: u32 = ((v45639 as u64) << 1 as u64)
        as u32;
    let mut v45642: u32 = (v45641 as u64
        & 26 as u64 as u64) as u32;
    let mut v45643: u32 = v45637 as u32;
    let mut v45644: u32 = (v45643 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v45645: u32 = (v45640 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v45646: u32 = (v45645 as u64).wrapping_sub(v45642 as u64)
        as u32;
    let mut v45647: u64 = v45644 as i32 as u64;
    let mut v45648: u32 = (v45646 as u64 >> 1 as u64)
        as u32;
    let mut v45649: u32 = (v45648 as u64
        & 127 as u64 as u64) as u32;
    let mut v45650: u32 = (v45649 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v45651: u32 = ((v45650 as u64) << 1 as u64)
        as u32;
    let mut v45652: u32 = (v45651 as u64
        & 96 as u64 as u64) as u32;
    let mut v45653: u32 = (v45650 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v45654: u32 = (v45653 as u64).wrapping_sub(v45652 as u64)
        as u32;
    let mut v45655: u32 = (v45654 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v45656: u32 = ((v45655 as u64) << 1 as u64)
        as u32;
    let mut v45657: u32 = (v45656 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v45658: u32 = (v45655 as u64).wrapping_sub(v45657 as u64)
        as u32;
    let mut v45659: u32 = (v45658 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v45660: u32 = (v45659 as u64
        ^ 428247202 as u64 as u64) as u32;
    let mut v45661: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v45662: u32 = v45661 as u32;
    let mut v45663: u32 = (v45660 as u64 & v45662 as u64) as u32;
    let mut v45664: u32 = ((v45663 as u64) << 1 as u64)
        as u32;
    let mut v45665: u32 = (v45664 as u64
        & 206 as u64 as u64) as u32;
    let mut v45666: u32 = (v45663 as u64).wrapping_sub(v45665 as u64)
        as u32;
    let mut v45667: u8 = v45666 as u8;
    let mut v45668: u8 = (v45667 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v45669: u8 = (v45668 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v45670: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v45671: u8 = v45670 as u8;
    let mut v45672: u8 = (v45671 as u64
        & 31 as u64 as u64) as u8;
    let mut v45673: u8 = (v45669 as u64 >> v45672 as i32)
        as u8;
    let mut v45674: u64 = v45647 << 3 as u64;
    let mut v45675: u64 = v45674.wrapping_add((*s).v84);
    let mut v45676: u64 = profile_read((*s).ctx, v45675, 8 as u64);
    let mut v45677: u8 = ((v45673 as u64) << 1 as u64)
        as u8;
    let mut v45678: u8 = v45659 as u8;
    let mut v45679: u8 = (v45678 as u64
        ^ 162 as u64 as u64) as u8;
    let mut v45680: u8 = (v45677 as u64
        & 20 as u64 as u64) as u8;
    let mut v45681: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v45682: u8 = v45681 as u8;
    let mut v45683: u8 = (v45682 as u64
        & 31 as u64 as u64) as u8;
    let mut v45684: u8 = ((v45679 as u64) << v45683 as i32)
        as u8;
    let mut v45685: u8 = ((v45684 as u64) << 1 as u64)
        as u8;
    let mut v45686: u8 = (v45685 as u64
        & 100 as u64 as u64) as u8;
    let mut v45687: u64 = v45676
        .wrapping_add(18446744072017982858 as u64 as u64);
    let mut v45688: u64 = profile_read((*s).ctx, v45687, 4 as u64);
    let mut v45689: u32 = v45688 as u32;
    let mut v45690: u32 = (v45689 as u64
        ^ 2885863548 as u64 as u64) as u32;
    let mut v45691: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v45692: u32 = v45691 as u32;
    let mut v45693: u32 = (v45690 as u64 & v45692 as u64) as u32;
    let mut v45694: u32 = ((v45693 as u64) << 1 as u64)
        as u32;
    let mut v45695: u32 = (v45694 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v45696: u32 = (v45693 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v45697: u32 = (v45696 as u64).wrapping_sub(v45695 as u64)
        as u32;
    let mut v45698: u8 = (v45673 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v45699: u8 = (v45698 as u64).wrapping_sub(v45680 as u64)
        as u8;
    let mut v45700: u8 = (v45684 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v45701: u8 = (v45700 as u64).wrapping_sub(v45686 as u64)
        as u8;
    let mut v45702: u32 = (v45697 as u64 >> 1 as u64)
        as u32;
    let mut v45703: u8 = (v45701 as u64 ^ v45699 as u64) as u8;
    let mut v45704: u8 = (v45703 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v45705: u8 = (v45704 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v45706: u32 = v45705 as u32;
    let mut v45707: u64 = v45705 as u64;
    let mut v45708: u32 = (v45706 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v45709: u32 = ((v45706 as u64) << 1 as u64)
        as u32;
    let mut v45710: u32 = (v45709 as u64
        & 500 as u64 as u64) as u32;
    let mut v45711: u32 = (v45708 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v45712: u32 = (v45711 as u64).wrapping_add(v45710 as u64)
        as u32;
    let mut v45713: u64 = v45712 as u64;
    let mut v45714: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45715: u32 = (v45702 as u64 ^ v45689 as u64) as u32;
    let mut v45716: u32 = (v45715 as u64
        ^ 2724496916 as u64 as u64) as u32;
    let mut v45717: u64 = v45707 << 2 as u64;
    let mut v45718: u64 = v45717.wrapping_add(v45714);
    profile_write((*s).ctx, v45718, 4 as u64, v45713);
    let mut v45720: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v45721: u32 = v45720 as u32;
    let mut v45722: u32 = (v45716 as u64 & v45721 as u64) as u32;
    let mut v45723: u32 = ((v45722 as u64) << 1 as u64)
        as u32;
    let mut v45724: u32 = (v45723 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v45725: u32 = (v45722 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v45726: u32 = (v45725 as u64).wrapping_sub(v45724 as u64)
        as u32;
    let mut v45727: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v45728: u32 = v45727 as u32;
    let mut v45729: u32 = (v45716 as u64 & v45728 as u64) as u32;
    let mut v45730: u32 = ((v45729 as u64) << 1 as u64)
        as u32;
    let mut v45731: u32 = (v45730 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v45732: u32 = (v45729 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v45733: u32 = (v45732 as u64).wrapping_sub(v45731 as u64)
        as u32;
    let mut v45734: u32 = (v45726 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v45735: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v45736: u32 = v45735 as u32;
    let mut v45737: u32 = (v45736 as u64
        & 31 as u64 as u64) as u32;
    let mut v45738: u32 = ((v45734 as u64) << v45737) as u32;
    let mut v45739: u32 = ((v45738 as u64) << 1 as u64)
        as u32;
    let mut v45740: u32 = (v45739 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v45741: u32 = (v45733 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v45742: u32 = (v45738 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v45743: u32 = (v45742 as u64).wrapping_sub(v45740 as u64)
        as u32;
    let mut v45744: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v45745: u32 = v45744 as u32;
    let mut v45746: u32 = (v45745 as u64
        & 31 as u64 as u64) as u32;
    let mut v45747: u32 = (v45741 as u64 >> v45746) as u32;
    let mut v45748: u32 = ((v45747 as u64) << 1 as u64)
        as u32;
    let mut v45749: u32 = (v45748 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v45750: u32 = (v45747 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v45751: u32 = (v45750 as u64).wrapping_sub(v45749 as u64)
        as u32;
    let mut v45752: u32 = (v45751 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v45753: u32 = (v45743 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v45754: u32 = (v45753 as u64 | v45752 as u64) as u32;
    let mut v45755: u32 = ((v45754 as u64) << 1 as u64)
        as u32;
    let mut v45756: u32 = (v45755 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v45757: u32 = (v45754 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v45758: u32 = (v45757 as u64).wrapping_sub(v45756 as u64)
        as u32;
    let mut v45759: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v45760: u64 = v45759 ^ (*s).v14059;
    let mut v45761: u32 = v45760 as u32;
    let mut v45762: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45763: u64 = v45717.wrapping_add(v45762);
    let mut v45764: u64 = profile_read((*s).ctx, v45763, 1 as u64);
    let mut v45765: u32 = (v45758 as u64 ^ v45761 as u64) as u32;
    let mut v45766: u32 = (v45765 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v45767: u64 = v45766 as u64;
    let mut v45768: u64 = v45764 << 2 as u64;
    let mut v45769: u64 = v45768 & 1020 as u64 as u64;
    let mut v45770: u64 = v45769.wrapping_add(v45762);
    profile_write((*s).ctx, v45770, 4 as u64, v45767);
    let mut v45772: u64 = (*s)
        .v14058
        .wrapping_add(36 as u64 as u64);
    let mut v45773: u64 = profile_read((*s).ctx, v45772, 4 as u64);
    let mut v45774: u64 = v45773 ^ (*s).v14157;
    let mut v45775: u32 = v45774 as u32;
    let mut v45776: u32 = (v45775 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v45777: u64 = v45776 as u64;
    let mut v45778: u64 = v45637
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v45778);
    let mut v45780: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v45781: u32 = (v45643 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v45782: u64 = v45717.wrapping_add(v45780);
    profile_write((*s).ctx, v45782, 4 as u64, v45777);
    let mut v45784: u64 = v45781 as i32 as u64;
    let mut v45785: u64 = v45784 << 2 as u64;
    let mut v45786: u64 = v45785.wrapping_add((*s).v61);
    let mut v45787: u64 = profile_read((*s).ctx, v45786, 4 as u64);
    let mut v45788: u64 = v45787
        & 4294967295 as u64 as u64;
    let mut v45789: u8 = ((v45788 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v45789 != 0 {
        return 228 as u32
    } else {
        (*s).v68 = 205906 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_228(mut s: *mut forward_state) -> u32 {
    let mut v45791: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v45792: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v45793: u32 = v45792 as u32;
    let mut v45794: u32 = v45791 as u32;
    let mut v45795: u32 = (v45794 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v45796: u64 = v45795 as i32 as u64;
    let mut v45797: u32 = (v45793 as u64 >> 1 as u64)
        as u32;
    let mut v45798: u32 = (v45797 as u64
        & 104 as u64 as u64) as u32;
    let mut v45799: u32 = (v45798 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v45800: u32 = ((v45799 as u64) << 1 as u64)
        as u32;
    let mut v45801: u32 = (v45800 as u64
        & 64 as u64 as u64) as u32;
    let mut v45802: u32 = (v45799 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v45803: u32 = (v45802 as u64).wrapping_sub(v45801 as u64)
        as u32;
    let mut v45804: u32 = (v45803 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v45805: u32 = ((v45804 as u64) << 1 as u64)
        as u32;
    let mut v45806: u32 = (v45805 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v45807: u32 = (v45804 as u64).wrapping_sub(v45806 as u64)
        as u32;
    let mut v45808: u32 = (v45807 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v45809: u32 = (v45808 as u64
        ^ 428247229 as u64 as u64) as u32;
    let mut v45810: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v45811: u32 = v45810 as u32;
    let mut v45812: u32 = (v45809 as u64 & v45811 as u64) as u32;
    let mut v45813: u32 = ((v45812 as u64) << 1 as u64)
        as u32;
    let mut v45814: u32 = (v45813 as u64
        & 206 as u64 as u64) as u32;
    let mut v45815: u32 = (v45812 as u64).wrapping_sub(v45814 as u64)
        as u32;
    let mut v45816: u8 = v45815 as u8;
    let mut v45817: u8 = (v45816 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v45818: u8 = (v45817 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v45819: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v45820: u8 = v45819 as u8;
    let mut v45821: u8 = (v45820 as u64
        & 31 as u64 as u64) as u8;
    let mut v45822: u8 = (v45818 as u64 >> v45821 as i32)
        as u8;
    let mut v45823: u64 = v45796 << 3 as u64;
    let mut v45824: u64 = v45823.wrapping_add((*s).v84);
    let mut v45825: u64 = profile_read((*s).ctx, v45824, 8 as u64);
    let mut v45826: u8 = ((v45822 as u64) << 1 as u64)
        as u8;
    let mut v45827: u8 = v45808 as u8;
    let mut v45828: u8 = (v45827 as u64
        ^ 189 as u64 as u64) as u8;
    let mut v45829: u8 = (v45826 as u64
        & 20 as u64 as u64) as u8;
    let mut v45830: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v45831: u8 = v45830 as u8;
    let mut v45832: u8 = (v45831 as u64
        & 31 as u64 as u64) as u8;
    let mut v45833: u8 = ((v45828 as u64) << v45832 as i32)
        as u8;
    let mut v45834: u8 = ((v45833 as u64) << 1 as u64)
        as u8;
    let mut v45835: u8 = (v45834 as u64
        & 100 as u64 as u64) as u8;
    let mut v45836: u64 = v45825
        .wrapping_add(18446744072017982982 as u64 as u64);
    let mut v45837: u64 = profile_read((*s).ctx, v45836, 4 as u64);
    let mut v45838: u32 = v45837 as u32;
    let mut v45839: u32 = (v45838 as u64
        ^ 2885863523 as u64 as u64) as u32;
    let mut v45840: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v45841: u32 = v45840 as u32;
    let mut v45842: u32 = (v45839 as u64 & v45841 as u64) as u32;
    let mut v45843: u32 = ((v45842 as u64) << 1 as u64)
        as u32;
    let mut v45844: u32 = (v45843 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v45845: u32 = (v45842 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v45846: u32 = (v45845 as u64).wrapping_sub(v45844 as u64)
        as u32;
    let mut v45847: u8 = (v45822 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v45848: u8 = (v45847 as u64).wrapping_sub(v45829 as u64)
        as u8;
    let mut v45849: u8 = (v45833 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v45850: u8 = (v45849 as u64).wrapping_sub(v45835 as u64)
        as u8;
    let mut v45851: u32 = (v45846 as u64 >> 1 as u64)
        as u32;
    let mut v45852: u8 = (v45850 as u64 ^ v45848 as u64) as u8;
    let mut v45853: u8 = (v45852 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v45854: u8 = (v45853 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v45855: u32 = v45854 as u32;
    let mut v45856: u64 = v45854 as u64;
    let mut v45857: u32 = (v45855 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v45858: u32 = ((v45855 as u64) << 1 as u64)
        as u32;
    let mut v45859: u32 = (v45858 as u64
        & 500 as u64 as u64) as u32;
    let mut v45860: u32 = (v45857 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v45861: u32 = (v45860 as u64).wrapping_add(v45859 as u64)
        as u32;
    let mut v45862: u64 = v45861 as u64;
    let mut v45863: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45864: u32 = (v45851 as u64 ^ v45838 as u64) as u32;
    let mut v45865: u32 = (v45864 as u64
        ^ 2724496907 as u64 as u64) as u32;
    let mut v45866: u64 = v45856 << 2 as u64;
    let mut v45867: u64 = v45866.wrapping_add(v45863);
    profile_write((*s).ctx, v45867, 4 as u64, v45862);
    let mut v45869: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v45870: u32 = v45869 as u32;
    let mut v45871: u32 = (v45865 as u64 & v45870 as u64) as u32;
    let mut v45872: u32 = ((v45871 as u64) << 1 as u64)
        as u32;
    let mut v45873: u32 = (v45872 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v45874: u32 = (v45871 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v45875: u32 = (v45874 as u64).wrapping_sub(v45873 as u64)
        as u32;
    let mut v45876: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v45877: u32 = v45876 as u32;
    let mut v45878: u32 = (v45865 as u64 & v45877 as u64) as u32;
    let mut v45879: u32 = ((v45878 as u64) << 1 as u64)
        as u32;
    let mut v45880: u32 = (v45879 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v45881: u32 = (v45878 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v45882: u32 = (v45881 as u64).wrapping_sub(v45880 as u64)
        as u32;
    let mut v45883: u32 = (v45875 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v45884: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v45885: u32 = v45884 as u32;
    let mut v45886: u32 = (v45885 as u64
        & 31 as u64 as u64) as u32;
    let mut v45887: u32 = ((v45883 as u64) << v45886) as u32;
    let mut v45888: u32 = ((v45887 as u64) << 1 as u64)
        as u32;
    let mut v45889: u32 = (v45888 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v45890: u32 = (v45882 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v45891: u32 = (v45887 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v45892: u32 = (v45891 as u64).wrapping_sub(v45889 as u64)
        as u32;
    let mut v45893: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v45894: u32 = v45893 as u32;
    let mut v45895: u32 = (v45894 as u64
        & 31 as u64 as u64) as u32;
    let mut v45896: u32 = (v45890 as u64 >> v45895) as u32;
    let mut v45897: u32 = ((v45896 as u64) << 1 as u64)
        as u32;
    let mut v45898: u32 = (v45897 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v45899: u32 = (v45896 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v45900: u32 = (v45899 as u64).wrapping_sub(v45898 as u64)
        as u32;
    let mut v45901: u32 = (v45900 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v45902: u32 = (v45892 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v45903: u32 = (v45902 as u64 | v45901 as u64) as u32;
    let mut v45904: u32 = ((v45903 as u64) << 1 as u64)
        as u32;
    let mut v45905: u32 = (v45904 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v45906: u32 = (v45903 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v45907: u32 = (v45906 as u64).wrapping_sub(v45905 as u64)
        as u32;
    let mut v45908: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v45909: u64 = v45908 ^ (*s).v14059;
    let mut v45910: u32 = v45909 as u32;
    let mut v45911: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v45912: u64 = v45866.wrapping_add(v45911);
    let mut v45913: u64 = profile_read((*s).ctx, v45912, 1 as u64);
    let mut v45914: u32 = (v45907 as u64 ^ v45910 as u64) as u32;
    let mut v45915: u32 = (v45914 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v45916: u64 = v45915 as u64;
    let mut v45917: u64 = v45913 << 2 as u64;
    let mut v45918: u64 = v45917 & 1020 as u64 as u64;
    let mut v45919: u64 = v45918.wrapping_add(v45911);
    profile_write((*s).ctx, v45919, 4 as u64, v45916);
    let mut v45921: u64 = (*s)
        .v14058
        .wrapping_add(88 as u64 as u64);
    let mut v45922: u64 = profile_read((*s).ctx, v45921, 4 as u64);
    let mut v45923: u64 = v45922 ^ (*s).v14157;
    let mut v45924: u32 = v45923 as u32;
    let mut v45925: u32 = (v45924 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v45926: u64 = v45925 as u64;
    let mut v45927: u64 = v45791
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v45927);
    let mut v45929: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v45930: u32 = (v45794 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v45931: u64 = v45866.wrapping_add(v45929);
    profile_write((*s).ctx, v45931, 4 as u64, v45926);
    let mut v45933: u64 = v45930 as i32 as u64;
    let mut v45934: u64 = v45933 << 2 as u64;
    let mut v45935: u64 = v45934.wrapping_add((*s).v61);
    let mut v45936: u64 = profile_read((*s).ctx, v45935, 4 as u64);
    let mut v45937: u64 = v45936
        & 4294967295 as u64 as u64;
    let mut v45938: u8 = ((v45937 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v45938 != 0 {
        return 229 as u32
    } else {
        (*s).v68 = 206058 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_229(mut s: *mut forward_state) -> u32 {
    let mut v45940: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v45941: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v45942: u32 = v45941 as u32;
    let mut v45943: u32 = (v45942 as u64
        & 209 as u64 as u64) as u32;
    let mut v45944: u32 = ((v45942 as u64) << 1 as u64)
        as u32;
    let mut v45945: u32 = (v45944 as u64
        & 2 as u64 as u64) as u32;
    let mut v45946: u32 = v45940 as u32;
    let mut v45947: u32 = (v45946 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v45948: u32 = (v45943 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v45949: u32 = (v45948 as u64).wrapping_sub(v45945 as u64)
        as u32;
    let mut v45950: u64 = v45947 as i32 as u64;
    let mut v45951: u32 = (v45949 as u64 >> 1 as u64)
        as u32;
    let mut v45952: u32 = (v45951 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v45953: u32 = ((v45952 as u64) << 1 as u64)
        as u32;
    let mut v45954: u32 = (v45953 as u64
        & 96 as u64 as u64) as u32;
    let mut v45955: u32 = (v45952 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v45956: u32 = (v45955 as u64).wrapping_sub(v45954 as u64)
        as u32;
    let mut v45957: u32 = (v45956 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v45958: u32 = ((v45957 as u64) << 1 as u64)
        as u32;
    let mut v45959: u32 = (v45958 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v45960: u32 = (v45957 as u64).wrapping_sub(v45959 as u64)
        as u32;
    let mut v45961: u32 = (v45960 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v45962: u32 = (v45961 as u64
        ^ 428247228 as u64 as u64) as u32;
    let mut v45963: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v45964: u32 = v45963 as u32;
    let mut v45965: u32 = (v45962 as u64 & v45964 as u64) as u32;
    let mut v45966: u32 = ((v45965 as u64) << 1 as u64)
        as u32;
    let mut v45967: u32 = (v45966 as u64
        & 206 as u64 as u64) as u32;
    let mut v45968: u32 = (v45965 as u64).wrapping_sub(v45967 as u64)
        as u32;
    let mut v45969: u8 = v45968 as u8;
    let mut v45970: u8 = (v45969 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v45971: u8 = (v45970 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v45972: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v45973: u8 = v45972 as u8;
    let mut v45974: u8 = (v45973 as u64
        & 31 as u64 as u64) as u8;
    let mut v45975: u8 = (v45971 as u64 >> v45974 as i32)
        as u8;
    let mut v45976: u64 = v45950 << 3 as u64;
    let mut v45977: u64 = v45976.wrapping_add((*s).v84);
    let mut v45978: u64 = profile_read((*s).ctx, v45977, 8 as u64);
    let mut v45979: u8 = ((v45975 as u64) << 1 as u64)
        as u8;
    let mut v45980: u8 = v45961 as u8;
    let mut v45981: u8 = (v45980 as u64
        ^ 188 as u64 as u64) as u8;
    let mut v45982: u8 = (v45979 as u64
        & 20 as u64 as u64) as u8;
    let mut v45983: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v45984: u8 = v45983 as u8;
    let mut v45985: u8 = (v45984 as u64
        & 31 as u64 as u64) as u8;
    let mut v45986: u8 = ((v45981 as u64) << v45985 as i32)
        as u8;
    let mut v45987: u8 = ((v45986 as u64) << 1 as u64)
        as u8;
    let mut v45988: u8 = (v45987 as u64
        & 100 as u64 as u64) as u8;
    let mut v45989: u64 = v45978
        .wrapping_add(18446744072017982978 as u64 as u64);
    let mut v45990: u64 = profile_read((*s).ctx, v45989, 4 as u64);
    let mut v45991: u32 = v45990 as u32;
    let mut v45992: u32 = (v45991 as u64
        ^ 2885863522 as u64 as u64) as u32;
    let mut v45993: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v45994: u32 = v45993 as u32;
    let mut v45995: u32 = (v45992 as u64 & v45994 as u64) as u32;
    let mut v45996: u32 = ((v45995 as u64) << 1 as u64)
        as u32;
    let mut v45997: u32 = (v45996 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v45998: u32 = (v45995 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v45999: u32 = (v45998 as u64).wrapping_sub(v45997 as u64)
        as u32;
    let mut v46000: u8 = (v45975 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v46001: u8 = (v46000 as u64).wrapping_sub(v45982 as u64)
        as u8;
    let mut v46002: u8 = (v45986 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v46003: u8 = (v46002 as u64).wrapping_sub(v45988 as u64)
        as u8;
    let mut v46004: u32 = (v45999 as u64 >> 1 as u64)
        as u32;
    let mut v46005: u8 = (v46003 as u64 ^ v46001 as u64) as u8;
    let mut v46006: u8 = (v46005 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v46007: u8 = (v46006 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v46008: u32 = v46007 as u32;
    let mut v46009: u64 = v46007 as u64;
    let mut v46010: u32 = (v46008 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v46011: u32 = ((v46008 as u64) << 1 as u64)
        as u32;
    let mut v46012: u32 = (v46011 as u64
        & 500 as u64 as u64) as u32;
    let mut v46013: u32 = (v46010 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v46014: u32 = (v46013 as u64).wrapping_add(v46012 as u64)
        as u32;
    let mut v46015: u64 = v46014 as u64;
    let mut v46016: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46017: u32 = (v46004 as u64 ^ v45991 as u64) as u32;
    let mut v46018: u32 = (v46017 as u64
        ^ 2724496906 as u64 as u64) as u32;
    let mut v46019: u64 = v46009 << 2 as u64;
    let mut v46020: u64 = v46019.wrapping_add(v46016);
    profile_write((*s).ctx, v46020, 4 as u64, v46015);
    let mut v46022: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v46023: u32 = v46022 as u32;
    let mut v46024: u32 = (v46018 as u64 & v46023 as u64) as u32;
    let mut v46025: u32 = ((v46024 as u64) << 1 as u64)
        as u32;
    let mut v46026: u32 = (v46025 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v46027: u32 = (v46024 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v46028: u32 = (v46027 as u64).wrapping_sub(v46026 as u64)
        as u32;
    let mut v46029: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v46030: u32 = v46029 as u32;
    let mut v46031: u32 = (v46018 as u64 & v46030 as u64) as u32;
    let mut v46032: u32 = ((v46031 as u64) << 1 as u64)
        as u32;
    let mut v46033: u32 = (v46032 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v46034: u32 = (v46031 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v46035: u32 = (v46034 as u64).wrapping_sub(v46033 as u64)
        as u32;
    let mut v46036: u32 = (v46028 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v46037: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v46038: u32 = v46037 as u32;
    let mut v46039: u32 = (v46038 as u64
        & 31 as u64 as u64) as u32;
    let mut v46040: u32 = ((v46036 as u64) << v46039) as u32;
    let mut v46041: u32 = ((v46040 as u64) << 1 as u64)
        as u32;
    let mut v46042: u32 = (v46041 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v46043: u32 = (v46035 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v46044: u32 = (v46040 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v46045: u32 = (v46044 as u64).wrapping_sub(v46042 as u64)
        as u32;
    let mut v46046: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v46047: u32 = v46046 as u32;
    let mut v46048: u32 = (v46047 as u64
        & 31 as u64 as u64) as u32;
    let mut v46049: u32 = (v46043 as u64 >> v46048) as u32;
    let mut v46050: u32 = ((v46049 as u64) << 1 as u64)
        as u32;
    let mut v46051: u32 = (v46050 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v46052: u32 = (v46049 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v46053: u32 = (v46052 as u64).wrapping_sub(v46051 as u64)
        as u32;
    let mut v46054: u32 = (v46053 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v46055: u32 = (v46045 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v46056: u32 = (v46055 as u64 | v46054 as u64) as u32;
    let mut v46057: u32 = ((v46056 as u64) << 1 as u64)
        as u32;
    let mut v46058: u32 = (v46057 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v46059: u32 = (v46056 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v46060: u32 = (v46059 as u64).wrapping_sub(v46058 as u64)
        as u32;
    let mut v46061: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v46062: u64 = v46061 ^ (*s).v14059;
    let mut v46063: u32 = v46062 as u32;
    let mut v46064: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46065: u64 = v46019.wrapping_add(v46064);
    let mut v46066: u64 = profile_read((*s).ctx, v46065, 1 as u64);
    let mut v46067: u32 = (v46060 as u64 ^ v46063 as u64) as u32;
    let mut v46068: u32 = (v46067 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v46069: u64 = v46068 as u64;
    let mut v46070: u64 = v46066 << 2 as u64;
    let mut v46071: u64 = v46070 & 1020 as u64 as u64;
    let mut v46072: u64 = v46071.wrapping_add(v46064);
    profile_write((*s).ctx, v46072, 4 as u64, v46069);
    let mut v46074: u64 = (*s)
        .v14058
        .wrapping_add(92 as u64 as u64);
    let mut v46075: u64 = profile_read((*s).ctx, v46074, 4 as u64);
    let mut v46076: u64 = v46075 ^ (*s).v14157;
    let mut v46077: u32 = v46076 as u32;
    let mut v46078: u32 = (v46077 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v46079: u64 = v46078 as u64;
    let mut v46080: u64 = v45940
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v46080);
    let mut v46082: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v46083: u32 = (v45946 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v46084: u64 = v46019.wrapping_add(v46082);
    profile_write((*s).ctx, v46084, 4 as u64, v46079);
    let mut v46086: u64 = v46083 as i32 as u64;
    let mut v46087: u64 = v46086 << 2 as u64;
    let mut v46088: u64 = v46087.wrapping_add((*s).v61);
    let mut v46089: u64 = profile_read((*s).ctx, v46088, 4 as u64);
    let mut v46090: u64 = v46089
        & 4294967295 as u64 as u64;
    let mut v46091: u8 = ((v46090 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v46091 != 0 {
        return 230 as u32
    } else {
        (*s).v68 = 206210 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_230(mut s: *mut forward_state) -> u32 {
    let mut v46093: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v46094: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v46095: u32 = v46094 as u32;
    let mut v46096: u32 = v46093 as u32;
    let mut v46097: u32 = (v46096 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v46098: u64 = v46097 as i32 as u64;
    let mut v46099: u32 = (v46095 as u64 >> 1 as u64)
        as u32;
    let mut v46100: u32 = (v46099 as u64
        & 105 as u64 as u64) as u32;
    let mut v46101: u32 = (v46100 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v46102: u32 = ((v46101 as u64) << 1 as u64)
        as u32;
    let mut v46103: u32 = (v46102 as u64
        & 64 as u64 as u64) as u32;
    let mut v46104: u32 = (v46101 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v46105: u32 = (v46104 as u64).wrapping_sub(v46103 as u64)
        as u32;
    let mut v46106: u32 = (v46105 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v46107: u32 = ((v46106 as u64) << 1 as u64)
        as u32;
    let mut v46108: u32 = (v46107 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v46109: u32 = (v46106 as u64).wrapping_sub(v46108 as u64)
        as u32;
    let mut v46110: u32 = (v46109 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v46111: u32 = (v46110 as u64
        ^ 428247231 as u64 as u64) as u32;
    let mut v46112: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v46113: u32 = v46112 as u32;
    let mut v46114: u32 = (v46111 as u64 & v46113 as u64) as u32;
    let mut v46115: u32 = ((v46114 as u64) << 1 as u64)
        as u32;
    let mut v46116: u32 = (v46115 as u64
        & 206 as u64 as u64) as u32;
    let mut v46117: u32 = (v46114 as u64).wrapping_sub(v46116 as u64)
        as u32;
    let mut v46118: u8 = v46117 as u8;
    let mut v46119: u8 = (v46118 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v46120: u8 = (v46119 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v46121: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v46122: u8 = v46121 as u8;
    let mut v46123: u8 = (v46122 as u64
        & 31 as u64 as u64) as u8;
    let mut v46124: u8 = (v46120 as u64 >> v46123 as i32)
        as u8;
    let mut v46125: u64 = v46098 << 3 as u64;
    let mut v46126: u64 = v46125.wrapping_add((*s).v84);
    let mut v46127: u64 = profile_read((*s).ctx, v46126, 8 as u64);
    let mut v46128: u8 = ((v46124 as u64) << 1 as u64)
        as u8;
    let mut v46129: u8 = v46110 as u8;
    let mut v46130: u8 = (v46129 as u64
        ^ 191 as u64 as u64) as u8;
    let mut v46131: u8 = (v46128 as u64
        & 20 as u64 as u64) as u8;
    let mut v46132: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v46133: u8 = v46132 as u8;
    let mut v46134: u8 = (v46133 as u64
        & 31 as u64 as u64) as u8;
    let mut v46135: u8 = ((v46130 as u64) << v46134 as i32)
        as u8;
    let mut v46136: u8 = ((v46135 as u64) << 1 as u64)
        as u8;
    let mut v46137: u8 = (v46136 as u64
        & 100 as u64 as u64) as u8;
    let mut v46138: u64 = v46127
        .wrapping_add(18446744072017982974 as u64 as u64);
    let mut v46139: u64 = profile_read((*s).ctx, v46138, 4 as u64);
    let mut v46140: u32 = v46139 as u32;
    let mut v46141: u32 = (v46140 as u64
        ^ 2885863521 as u64 as u64) as u32;
    let mut v46142: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v46143: u32 = v46142 as u32;
    let mut v46144: u32 = (v46141 as u64 & v46143 as u64) as u32;
    let mut v46145: u32 = ((v46144 as u64) << 1 as u64)
        as u32;
    let mut v46146: u32 = (v46145 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v46147: u32 = (v46144 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v46148: u32 = (v46147 as u64).wrapping_sub(v46146 as u64)
        as u32;
    let mut v46149: u8 = (v46124 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v46150: u8 = (v46149 as u64).wrapping_sub(v46131 as u64)
        as u8;
    let mut v46151: u8 = (v46135 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v46152: u8 = (v46151 as u64).wrapping_sub(v46137 as u64)
        as u8;
    let mut v46153: u32 = (v46148 as u64 >> 1 as u64)
        as u32;
    let mut v46154: u8 = (v46152 as u64 ^ v46150 as u64) as u8;
    let mut v46155: u8 = (v46154 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v46156: u8 = (v46155 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v46157: u32 = v46156 as u32;
    let mut v46158: u64 = v46156 as u64;
    let mut v46159: u32 = (v46157 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v46160: u32 = ((v46157 as u64) << 1 as u64)
        as u32;
    let mut v46161: u32 = (v46160 as u64
        & 500 as u64 as u64) as u32;
    let mut v46162: u32 = (v46159 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v46163: u32 = (v46162 as u64).wrapping_add(v46161 as u64)
        as u32;
    let mut v46164: u64 = v46163 as u64;
    let mut v46165: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46166: u32 = (v46153 as u64 ^ v46140 as u64) as u32;
    let mut v46167: u32 = (v46166 as u64
        ^ 2724496905 as u64 as u64) as u32;
    let mut v46168: u64 = v46158 << 2 as u64;
    let mut v46169: u64 = v46168.wrapping_add(v46165);
    profile_write((*s).ctx, v46169, 4 as u64, v46164);
    let mut v46171: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v46172: u32 = v46171 as u32;
    let mut v46173: u32 = (v46167 as u64 & v46172 as u64) as u32;
    let mut v46174: u32 = ((v46173 as u64) << 1 as u64)
        as u32;
    let mut v46175: u32 = (v46174 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v46176: u32 = (v46173 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v46177: u32 = (v46176 as u64).wrapping_sub(v46175 as u64)
        as u32;
    let mut v46178: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v46179: u32 = v46178 as u32;
    let mut v46180: u32 = (v46167 as u64 & v46179 as u64) as u32;
    let mut v46181: u32 = ((v46180 as u64) << 1 as u64)
        as u32;
    let mut v46182: u32 = (v46181 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v46183: u32 = (v46180 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v46184: u32 = (v46183 as u64).wrapping_sub(v46182 as u64)
        as u32;
    let mut v46185: u32 = (v46177 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v46186: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v46187: u32 = v46186 as u32;
    let mut v46188: u32 = (v46187 as u64
        & 31 as u64 as u64) as u32;
    let mut v46189: u32 = ((v46185 as u64) << v46188) as u32;
    let mut v46190: u32 = ((v46189 as u64) << 1 as u64)
        as u32;
    let mut v46191: u32 = (v46190 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v46192: u32 = (v46184 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v46193: u32 = (v46189 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v46194: u32 = (v46193 as u64).wrapping_sub(v46191 as u64)
        as u32;
    let mut v46195: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v46196: u32 = v46195 as u32;
    let mut v46197: u32 = (v46196 as u64
        & 31 as u64 as u64) as u32;
    let mut v46198: u32 = (v46192 as u64 >> v46197) as u32;
    let mut v46199: u32 = ((v46198 as u64) << 1 as u64)
        as u32;
    let mut v46200: u32 = (v46199 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v46201: u32 = (v46198 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v46202: u32 = (v46201 as u64).wrapping_sub(v46200 as u64)
        as u32;
    let mut v46203: u32 = (v46202 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v46204: u32 = (v46194 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v46205: u32 = (v46204 as u64 | v46203 as u64) as u32;
    let mut v46206: u32 = ((v46205 as u64) << 1 as u64)
        as u32;
    let mut v46207: u32 = (v46206 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v46208: u32 = (v46205 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v46209: u32 = (v46208 as u64).wrapping_sub(v46207 as u64)
        as u32;
    let mut v46210: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v46211: u64 = v46210 ^ (*s).v14059;
    let mut v46212: u32 = v46211 as u32;
    let mut v46213: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46214: u64 = v46168.wrapping_add(v46213);
    let mut v46215: u64 = profile_read((*s).ctx, v46214, 1 as u64);
    let mut v46216: u32 = (v46209 as u64 ^ v46212 as u64) as u32;
    let mut v46217: u32 = (v46216 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v46218: u64 = v46217 as u64;
    let mut v46219: u64 = v46215 << 2 as u64;
    let mut v46220: u64 = v46219 & 1020 as u64 as u64;
    let mut v46221: u64 = v46220.wrapping_add(v46213);
    profile_write((*s).ctx, v46221, 4 as u64, v46218);
    let mut v46223: u64 = (*s)
        .v14058
        .wrapping_add(80 as u64 as u64);
    let mut v46224: u64 = profile_read((*s).ctx, v46223, 4 as u64);
    let mut v46225: u64 = v46224 ^ (*s).v14157;
    let mut v46226: u32 = v46225 as u32;
    let mut v46227: u32 = (v46226 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v46228: u64 = v46227 as u64;
    let mut v46229: u64 = v46093
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v46229);
    let mut v46231: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v46232: u32 = (v46096 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v46233: u64 = v46168.wrapping_add(v46231);
    profile_write((*s).ctx, v46233, 4 as u64, v46228);
    let mut v46235: u64 = v46232 as i32 as u64;
    let mut v46236: u64 = v46235 << 2 as u64;
    let mut v46237: u64 = v46236.wrapping_add((*s).v61);
    let mut v46238: u64 = profile_read((*s).ctx, v46237, 4 as u64);
    let mut v46239: u64 = v46238
        & 4294967295 as u64 as u64;
    let mut v46240: u8 = ((v46239 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v46240 != 0 {
        return 231 as u32
    } else {
        (*s).v68 = 206362 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_231(mut s: *mut forward_state) -> u32 {
    let mut v46242: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v46243: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v46244: u32 = v46243 as u32;
    let mut v46245: u32 = (v46244 as u64
        & 211 as u64 as u64) as u32;
    let mut v46246: u32 = ((v46244 as u64) << 1 as u64)
        as u32;
    let mut v46247: u32 = (v46246 as u64
        & 2 as u64 as u64) as u32;
    let mut v46248: u32 = v46242 as u32;
    let mut v46249: u32 = (v46248 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v46250: u32 = (v46245 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v46251: u32 = (v46250 as u64).wrapping_sub(v46247 as u64)
        as u32;
    let mut v46252: u64 = v46249 as i32 as u64;
    let mut v46253: u32 = (v46251 as u64 >> 1 as u64)
        as u32;
    let mut v46254: u32 = (v46253 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v46255: u32 = ((v46254 as u64) << 1 as u64)
        as u32;
    let mut v46256: u32 = (v46255 as u64
        & 96 as u64 as u64) as u32;
    let mut v46257: u32 = (v46254 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v46258: u32 = (v46257 as u64).wrapping_sub(v46256 as u64)
        as u32;
    let mut v46259: u32 = (v46258 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v46260: u32 = ((v46259 as u64) << 1 as u64)
        as u32;
    let mut v46261: u32 = (v46260 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v46262: u32 = (v46259 as u64).wrapping_sub(v46261 as u64)
        as u32;
    let mut v46263: u32 = (v46262 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v46264: u32 = (v46263 as u64
        ^ 428247230 as u64 as u64) as u32;
    let mut v46265: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v46266: u32 = v46265 as u32;
    let mut v46267: u32 = (v46264 as u64 & v46266 as u64) as u32;
    let mut v46268: u32 = ((v46267 as u64) << 1 as u64)
        as u32;
    let mut v46269: u32 = (v46268 as u64
        & 206 as u64 as u64) as u32;
    let mut v46270: u32 = (v46267 as u64).wrapping_sub(v46269 as u64)
        as u32;
    let mut v46271: u8 = v46270 as u8;
    let mut v46272: u8 = (v46271 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v46273: u8 = (v46272 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v46274: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v46275: u8 = v46274 as u8;
    let mut v46276: u8 = (v46275 as u64
        & 31 as u64 as u64) as u8;
    let mut v46277: u8 = (v46273 as u64 >> v46276 as i32)
        as u8;
    let mut v46278: u64 = v46252 << 3 as u64;
    let mut v46279: u64 = v46278.wrapping_add((*s).v84);
    let mut v46280: u64 = profile_read((*s).ctx, v46279, 8 as u64);
    let mut v46281: u8 = ((v46277 as u64) << 1 as u64)
        as u8;
    let mut v46282: u8 = v46263 as u8;
    let mut v46283: u8 = (v46282 as u64
        ^ 190 as u64 as u64) as u8;
    let mut v46284: u8 = (v46281 as u64
        & 20 as u64 as u64) as u8;
    let mut v46285: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v46286: u8 = v46285 as u8;
    let mut v46287: u8 = (v46286 as u64
        & 31 as u64 as u64) as u8;
    let mut v46288: u8 = ((v46283 as u64) << v46287 as i32)
        as u8;
    let mut v46289: u8 = ((v46288 as u64) << 1 as u64)
        as u8;
    let mut v46290: u8 = (v46289 as u64
        & 100 as u64 as u64) as u8;
    let mut v46291: u64 = v46280
        .wrapping_add(18446744072017982970 as u64 as u64);
    let mut v46292: u64 = profile_read((*s).ctx, v46291, 4 as u64);
    let mut v46293: u32 = v46292 as u32;
    let mut v46294: u32 = (v46293 as u64
        ^ 2885863520 as u64 as u64) as u32;
    let mut v46295: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v46296: u32 = v46295 as u32;
    let mut v46297: u32 = (v46294 as u64 & v46296 as u64) as u32;
    let mut v46298: u32 = ((v46297 as u64) << 1 as u64)
        as u32;
    let mut v46299: u32 = (v46298 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v46300: u32 = (v46297 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v46301: u32 = (v46300 as u64).wrapping_sub(v46299 as u64)
        as u32;
    let mut v46302: u8 = (v46277 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v46303: u8 = (v46302 as u64).wrapping_sub(v46284 as u64)
        as u8;
    let mut v46304: u8 = (v46288 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v46305: u8 = (v46304 as u64).wrapping_sub(v46290 as u64)
        as u8;
    let mut v46306: u32 = (v46301 as u64 >> 1 as u64)
        as u32;
    let mut v46307: u8 = (v46305 as u64 ^ v46303 as u64) as u8;
    let mut v46308: u8 = (v46307 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v46309: u8 = (v46308 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v46310: u32 = v46309 as u32;
    let mut v46311: u64 = v46309 as u64;
    let mut v46312: u32 = (v46310 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v46313: u32 = ((v46310 as u64) << 1 as u64)
        as u32;
    let mut v46314: u32 = (v46313 as u64
        & 500 as u64 as u64) as u32;
    let mut v46315: u32 = (v46312 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v46316: u32 = (v46315 as u64).wrapping_add(v46314 as u64)
        as u32;
    let mut v46317: u64 = v46316 as u64;
    let mut v46318: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46319: u32 = (v46306 as u64 ^ v46293 as u64) as u32;
    let mut v46320: u32 = (v46319 as u64
        ^ 2724496904 as u64 as u64) as u32;
    let mut v46321: u64 = v46311 << 2 as u64;
    let mut v46322: u64 = v46321.wrapping_add(v46318);
    profile_write((*s).ctx, v46322, 4 as u64, v46317);
    let mut v46324: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v46325: u32 = v46324 as u32;
    let mut v46326: u32 = (v46320 as u64 & v46325 as u64) as u32;
    let mut v46327: u32 = ((v46326 as u64) << 1 as u64)
        as u32;
    let mut v46328: u32 = (v46327 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v46329: u32 = (v46326 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v46330: u32 = (v46329 as u64).wrapping_sub(v46328 as u64)
        as u32;
    let mut v46331: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v46332: u32 = v46331 as u32;
    let mut v46333: u32 = (v46320 as u64 & v46332 as u64) as u32;
    let mut v46334: u32 = ((v46333 as u64) << 1 as u64)
        as u32;
    let mut v46335: u32 = (v46334 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v46336: u32 = (v46333 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v46337: u32 = (v46336 as u64).wrapping_sub(v46335 as u64)
        as u32;
    let mut v46338: u32 = (v46330 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v46339: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v46340: u32 = v46339 as u32;
    let mut v46341: u32 = (v46340 as u64
        & 31 as u64 as u64) as u32;
    let mut v46342: u32 = ((v46338 as u64) << v46341) as u32;
    let mut v46343: u32 = ((v46342 as u64) << 1 as u64)
        as u32;
    let mut v46344: u32 = (v46343 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v46345: u32 = (v46337 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v46346: u32 = (v46342 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v46347: u32 = (v46346 as u64).wrapping_sub(v46344 as u64)
        as u32;
    let mut v46348: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v46349: u32 = v46348 as u32;
    let mut v46350: u32 = (v46349 as u64
        & 31 as u64 as u64) as u32;
    let mut v46351: u32 = (v46345 as u64 >> v46350) as u32;
    let mut v46352: u32 = ((v46351 as u64) << 1 as u64)
        as u32;
    let mut v46353: u32 = (v46352 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v46354: u32 = (v46351 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v46355: u32 = (v46354 as u64).wrapping_sub(v46353 as u64)
        as u32;
    let mut v46356: u32 = (v46355 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v46357: u32 = (v46347 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v46358: u32 = (v46357 as u64 | v46356 as u64) as u32;
    let mut v46359: u32 = ((v46358 as u64) << 1 as u64)
        as u32;
    let mut v46360: u32 = (v46359 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v46361: u32 = (v46358 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v46362: u32 = (v46361 as u64).wrapping_sub(v46360 as u64)
        as u32;
    let mut v46363: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v46364: u64 = v46363 ^ (*s).v14059;
    let mut v46365: u32 = v46364 as u32;
    let mut v46366: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46367: u64 = v46321.wrapping_add(v46366);
    let mut v46368: u64 = profile_read((*s).ctx, v46367, 1 as u64);
    let mut v46369: u32 = (v46362 as u64 ^ v46365 as u64) as u32;
    let mut v46370: u32 = (v46369 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v46371: u64 = v46370 as u64;
    let mut v46372: u64 = v46368 << 2 as u64;
    let mut v46373: u64 = v46372 & 1020 as u64 as u64;
    let mut v46374: u64 = v46373.wrapping_add(v46366);
    profile_write((*s).ctx, v46374, 4 as u64, v46371);
    let mut v46376: u64 = (*s)
        .v14058
        .wrapping_add(84 as u64 as u64);
    let mut v46377: u64 = profile_read((*s).ctx, v46376, 4 as u64);
    let mut v46378: u64 = v46377 ^ (*s).v14157;
    let mut v46379: u32 = v46378 as u32;
    let mut v46380: u32 = (v46379 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v46381: u64 = v46380 as u64;
    let mut v46382: u64 = v46242
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v46382);
    let mut v46384: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v46385: u32 = (v46248 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v46386: u64 = v46321.wrapping_add(v46384);
    profile_write((*s).ctx, v46386, 4 as u64, v46381);
    let mut v46388: u64 = v46385 as i32 as u64;
    let mut v46389: u64 = v46388 << 2 as u64;
    let mut v46390: u64 = v46389.wrapping_add((*s).v61);
    let mut v46391: u64 = profile_read((*s).ctx, v46390, 4 as u64);
    let mut v46392: u64 = v46391
        & 4294967295 as u64 as u64;
    let mut v46393: u8 = ((v46392 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v46393 != 0 {
        return 232 as u32
    } else {
        (*s).v68 = 206514 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_232(mut s: *mut forward_state) -> u32 {
    let mut v46395: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v46396: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v46397: u32 = v46396 as u32;
    let mut v46398: u32 = (v46397 as u64
        & 212 as u64 as u64) as u32;
    let mut v46399: u32 = ((v46397 as u64) << 1 as u64)
        as u32;
    let mut v46400: u32 = (v46399 as u64
        & 8 as u64 as u64) as u32;
    let mut v46401: u32 = v46395 as u32;
    let mut v46402: u32 = (v46401 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v46403: u32 = (v46398 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v46404: u32 = (v46403 as u64).wrapping_sub(v46400 as u64)
        as u32;
    let mut v46405: u64 = v46402 as i32 as u64;
    let mut v46406: u32 = (v46404 as u64 >> 1 as u64)
        as u32;
    let mut v46407: u32 = (v46406 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v46408: u32 = ((v46407 as u64) << 1 as u64)
        as u32;
    let mut v46409: u32 = (v46408 as u64
        & 96 as u64 as u64) as u32;
    let mut v46410: u32 = (v46407 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v46411: u32 = (v46410 as u64).wrapping_sub(v46409 as u64)
        as u32;
    let mut v46412: u32 = (v46411 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v46413: u32 = ((v46412 as u64) << 1 as u64)
        as u32;
    let mut v46414: u32 = (v46413 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v46415: u32 = (v46412 as u64).wrapping_sub(v46414 as u64)
        as u32;
    let mut v46416: u32 = (v46415 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v46417: u32 = (v46416 as u64
        ^ 428247225 as u64 as u64) as u32;
    let mut v46418: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v46419: u32 = v46418 as u32;
    let mut v46420: u32 = (v46417 as u64 & v46419 as u64) as u32;
    let mut v46421: u32 = ((v46420 as u64) << 1 as u64)
        as u32;
    let mut v46422: u32 = (v46421 as u64
        & 206 as u64 as u64) as u32;
    let mut v46423: u32 = (v46420 as u64).wrapping_sub(v46422 as u64)
        as u32;
    let mut v46424: u8 = v46423 as u8;
    let mut v46425: u8 = (v46424 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v46426: u8 = (v46425 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v46427: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v46428: u8 = v46427 as u8;
    let mut v46429: u8 = (v46428 as u64
        & 31 as u64 as u64) as u8;
    let mut v46430: u8 = (v46426 as u64 >> v46429 as i32)
        as u8;
    let mut v46431: u64 = v46405 << 3 as u64;
    let mut v46432: u64 = v46431.wrapping_add((*s).v84);
    let mut v46433: u64 = profile_read((*s).ctx, v46432, 8 as u64);
    let mut v46434: u8 = ((v46430 as u64) << 1 as u64)
        as u8;
    let mut v46435: u8 = v46416 as u8;
    let mut v46436: u8 = (v46435 as u64
        ^ 185 as u64 as u64) as u8;
    let mut v46437: u8 = (v46434 as u64
        & 20 as u64 as u64) as u8;
    let mut v46438: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v46439: u8 = v46438 as u8;
    let mut v46440: u8 = (v46439 as u64
        & 31 as u64 as u64) as u8;
    let mut v46441: u8 = ((v46436 as u64) << v46440 as i32)
        as u8;
    let mut v46442: u8 = ((v46441 as u64) << 1 as u64)
        as u8;
    let mut v46443: u8 = (v46442 as u64
        & 100 as u64 as u64) as u8;
    let mut v46444: u64 = v46433
        .wrapping_add(18446744072017982966 as u64 as u64);
    let mut v46445: u64 = profile_read((*s).ctx, v46444, 4 as u64);
    let mut v46446: u32 = v46445 as u32;
    let mut v46447: u32 = (v46446 as u64
        ^ 2885863527 as u64 as u64) as u32;
    let mut v46448: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v46449: u32 = v46448 as u32;
    let mut v46450: u32 = (v46447 as u64 & v46449 as u64) as u32;
    let mut v46451: u32 = ((v46450 as u64) << 1 as u64)
        as u32;
    let mut v46452: u32 = (v46451 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v46453: u32 = (v46450 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v46454: u32 = (v46453 as u64).wrapping_sub(v46452 as u64)
        as u32;
    let mut v46455: u8 = (v46430 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v46456: u8 = (v46455 as u64).wrapping_sub(v46437 as u64)
        as u8;
    let mut v46457: u8 = (v46441 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v46458: u8 = (v46457 as u64).wrapping_sub(v46443 as u64)
        as u8;
    let mut v46459: u32 = (v46454 as u64 >> 1 as u64)
        as u32;
    let mut v46460: u8 = (v46458 as u64 ^ v46456 as u64) as u8;
    let mut v46461: u8 = (v46460 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v46462: u8 = (v46461 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v46463: u32 = v46462 as u32;
    let mut v46464: u64 = v46462 as u64;
    let mut v46465: u32 = (v46463 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v46466: u32 = ((v46463 as u64) << 1 as u64)
        as u32;
    let mut v46467: u32 = (v46466 as u64
        & 500 as u64 as u64) as u32;
    let mut v46468: u32 = (v46465 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v46469: u32 = (v46468 as u64).wrapping_add(v46467 as u64)
        as u32;
    let mut v46470: u64 = v46469 as u64;
    let mut v46471: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46472: u32 = (v46459 as u64 ^ v46446 as u64) as u32;
    let mut v46473: u32 = (v46472 as u64
        ^ 2724496911 as u64 as u64) as u32;
    let mut v46474: u64 = v46464 << 2 as u64;
    let mut v46475: u64 = v46474.wrapping_add(v46471);
    profile_write((*s).ctx, v46475, 4 as u64, v46470);
    let mut v46477: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v46478: u32 = v46477 as u32;
    let mut v46479: u32 = (v46473 as u64 & v46478 as u64) as u32;
    let mut v46480: u32 = ((v46479 as u64) << 1 as u64)
        as u32;
    let mut v46481: u32 = (v46480 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v46482: u32 = (v46479 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v46483: u32 = (v46482 as u64).wrapping_sub(v46481 as u64)
        as u32;
    let mut v46484: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v46485: u32 = v46484 as u32;
    let mut v46486: u32 = (v46473 as u64 & v46485 as u64) as u32;
    let mut v46487: u32 = ((v46486 as u64) << 1 as u64)
        as u32;
    let mut v46488: u32 = (v46487 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v46489: u32 = (v46486 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v46490: u32 = (v46489 as u64).wrapping_sub(v46488 as u64)
        as u32;
    let mut v46491: u32 = (v46483 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v46492: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v46493: u32 = v46492 as u32;
    let mut v46494: u32 = (v46493 as u64
        & 31 as u64 as u64) as u32;
    let mut v46495: u32 = ((v46491 as u64) << v46494) as u32;
    let mut v46496: u32 = ((v46495 as u64) << 1 as u64)
        as u32;
    let mut v46497: u32 = (v46496 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v46498: u32 = (v46490 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v46499: u32 = (v46495 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v46500: u32 = (v46499 as u64).wrapping_sub(v46497 as u64)
        as u32;
    let mut v46501: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v46502: u32 = v46501 as u32;
    let mut v46503: u32 = (v46502 as u64
        & 31 as u64 as u64) as u32;
    let mut v46504: u32 = (v46498 as u64 >> v46503) as u32;
    let mut v46505: u32 = ((v46504 as u64) << 1 as u64)
        as u32;
    let mut v46506: u32 = (v46505 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v46507: u32 = (v46504 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v46508: u32 = (v46507 as u64).wrapping_sub(v46506 as u64)
        as u32;
    let mut v46509: u32 = (v46508 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v46510: u32 = (v46500 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v46511: u32 = (v46510 as u64 | v46509 as u64) as u32;
    let mut v46512: u32 = ((v46511 as u64) << 1 as u64)
        as u32;
    let mut v46513: u32 = (v46512 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v46514: u32 = (v46511 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v46515: u32 = (v46514 as u64).wrapping_sub(v46513 as u64)
        as u32;
    let mut v46516: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v46517: u64 = v46516 ^ (*s).v14059;
    let mut v46518: u32 = v46517 as u32;
    let mut v46519: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46520: u64 = v46474.wrapping_add(v46519);
    let mut v46521: u64 = profile_read((*s).ctx, v46520, 1 as u64);
    let mut v46522: u32 = (v46515 as u64 ^ v46518 as u64) as u32;
    let mut v46523: u32 = (v46522 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v46524: u64 = v46523 as u64;
    let mut v46525: u64 = v46521 << 2 as u64;
    let mut v46526: u64 = v46525 & 1020 as u64 as u64;
    let mut v46527: u64 = v46526.wrapping_add(v46519);
    profile_write((*s).ctx, v46527, 4 as u64, v46524);
    let mut v46529: u64 = (*s)
        .v14058
        .wrapping_add(72 as u64 as u64);
    let mut v46530: u64 = profile_read((*s).ctx, v46529, 4 as u64);
    let mut v46531: u64 = v46530 ^ (*s).v14157;
    let mut v46532: u32 = v46531 as u32;
    let mut v46533: u32 = (v46532 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v46534: u64 = v46533 as u64;
    let mut v46535: u64 = v46395
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v46535);
    let mut v46537: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v46538: u32 = (v46401 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v46539: u64 = v46474.wrapping_add(v46537);
    profile_write((*s).ctx, v46539, 4 as u64, v46534);
    let mut v46541: u64 = v46538 as i32 as u64;
    let mut v46542: u64 = v46541 << 2 as u64;
    let mut v46543: u64 = v46542.wrapping_add((*s).v61);
    let mut v46544: u64 = profile_read((*s).ctx, v46543, 4 as u64);
    let mut v46545: u64 = v46544
        & 4294967295 as u64 as u64;
    let mut v46546: u8 = ((v46545 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v46546 != 0 {
        return 233 as u32
    } else {
        (*s).v68 = 206666 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_233(mut s: *mut forward_state) -> u32 {
    let mut v46548: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v46549: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v46550: u32 = v46549 as u32;
    let mut v46551: u32 = (v46550 as u64
        & 213 as u64 as u64) as u32;
    let mut v46552: u32 = ((v46550 as u64) << 1 as u64)
        as u32;
    let mut v46553: u32 = (v46552 as u64
        & 10 as u64 as u64) as u32;
    let mut v46554: u32 = v46548 as u32;
    let mut v46555: u32 = (v46554 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v46556: u32 = (v46551 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v46557: u32 = (v46556 as u64).wrapping_sub(v46553 as u64)
        as u32;
    let mut v46558: u64 = v46555 as i32 as u64;
    let mut v46559: u32 = (v46557 as u64 >> 1 as u64)
        as u32;
    let mut v46560: u32 = (v46559 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v46561: u32 = ((v46560 as u64) << 1 as u64)
        as u32;
    let mut v46562: u32 = (v46561 as u64
        & 96 as u64 as u64) as u32;
    let mut v46563: u32 = (v46560 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v46564: u32 = (v46563 as u64).wrapping_sub(v46562 as u64)
        as u32;
    let mut v46565: u32 = (v46564 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v46566: u32 = ((v46565 as u64) << 1 as u64)
        as u32;
    let mut v46567: u32 = (v46566 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v46568: u32 = (v46565 as u64).wrapping_sub(v46567 as u64)
        as u32;
    let mut v46569: u32 = (v46568 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v46570: u32 = (v46569 as u64
        ^ 428247224 as u64 as u64) as u32;
    let mut v46571: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v46572: u32 = v46571 as u32;
    let mut v46573: u32 = (v46570 as u64 & v46572 as u64) as u32;
    let mut v46574: u32 = ((v46573 as u64) << 1 as u64)
        as u32;
    let mut v46575: u32 = (v46574 as u64
        & 206 as u64 as u64) as u32;
    let mut v46576: u32 = (v46573 as u64).wrapping_sub(v46575 as u64)
        as u32;
    let mut v46577: u8 = v46576 as u8;
    let mut v46578: u8 = (v46577 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v46579: u8 = (v46578 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v46580: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v46581: u8 = v46580 as u8;
    let mut v46582: u8 = (v46581 as u64
        & 31 as u64 as u64) as u8;
    let mut v46583: u8 = (v46579 as u64 >> v46582 as i32)
        as u8;
    let mut v46584: u64 = v46558 << 3 as u64;
    let mut v46585: u64 = v46584.wrapping_add((*s).v84);
    let mut v46586: u64 = profile_read((*s).ctx, v46585, 8 as u64);
    let mut v46587: u8 = ((v46583 as u64) << 1 as u64)
        as u8;
    let mut v46588: u8 = v46569 as u8;
    let mut v46589: u8 = (v46588 as u64
        ^ 184 as u64 as u64) as u8;
    let mut v46590: u8 = (v46587 as u64
        & 20 as u64 as u64) as u8;
    let mut v46591: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v46592: u8 = v46591 as u8;
    let mut v46593: u8 = (v46592 as u64
        & 31 as u64 as u64) as u8;
    let mut v46594: u8 = ((v46589 as u64) << v46593 as i32)
        as u8;
    let mut v46595: u8 = ((v46594 as u64) << 1 as u64)
        as u8;
    let mut v46596: u8 = (v46595 as u64
        & 100 as u64 as u64) as u8;
    let mut v46597: u64 = v46586
        .wrapping_add(18446744072017982962 as u64 as u64);
    let mut v46598: u64 = profile_read((*s).ctx, v46597, 4 as u64);
    let mut v46599: u32 = v46598 as u32;
    let mut v46600: u32 = (v46599 as u64
        ^ 2885863526 as u64 as u64) as u32;
    let mut v46601: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v46602: u32 = v46601 as u32;
    let mut v46603: u32 = (v46600 as u64 & v46602 as u64) as u32;
    let mut v46604: u32 = ((v46603 as u64) << 1 as u64)
        as u32;
    let mut v46605: u32 = (v46604 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v46606: u32 = (v46603 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v46607: u32 = (v46606 as u64).wrapping_sub(v46605 as u64)
        as u32;
    let mut v46608: u8 = (v46583 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v46609: u8 = (v46608 as u64).wrapping_sub(v46590 as u64)
        as u8;
    let mut v46610: u8 = (v46594 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v46611: u8 = (v46610 as u64).wrapping_sub(v46596 as u64)
        as u8;
    let mut v46612: u32 = (v46607 as u64 >> 1 as u64)
        as u32;
    let mut v46613: u8 = (v46611 as u64 ^ v46609 as u64) as u8;
    let mut v46614: u8 = (v46613 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v46615: u8 = (v46614 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v46616: u32 = v46615 as u32;
    let mut v46617: u64 = v46615 as u64;
    let mut v46618: u32 = (v46616 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v46619: u32 = ((v46616 as u64) << 1 as u64)
        as u32;
    let mut v46620: u32 = (v46619 as u64
        & 500 as u64 as u64) as u32;
    let mut v46621: u32 = (v46618 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v46622: u32 = (v46621 as u64).wrapping_add(v46620 as u64)
        as u32;
    let mut v46623: u64 = v46622 as u64;
    let mut v46624: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46625: u32 = (v46612 as u64 ^ v46599 as u64) as u32;
    let mut v46626: u32 = (v46625 as u64
        ^ 2724496910 as u64 as u64) as u32;
    let mut v46627: u64 = v46617 << 2 as u64;
    let mut v46628: u64 = v46627.wrapping_add(v46624);
    profile_write((*s).ctx, v46628, 4 as u64, v46623);
    let mut v46630: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v46631: u32 = v46630 as u32;
    let mut v46632: u32 = (v46626 as u64 & v46631 as u64) as u32;
    let mut v46633: u32 = ((v46632 as u64) << 1 as u64)
        as u32;
    let mut v46634: u32 = (v46633 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v46635: u32 = (v46632 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v46636: u32 = (v46635 as u64).wrapping_sub(v46634 as u64)
        as u32;
    let mut v46637: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v46638: u32 = v46637 as u32;
    let mut v46639: u32 = (v46626 as u64 & v46638 as u64) as u32;
    let mut v46640: u32 = ((v46639 as u64) << 1 as u64)
        as u32;
    let mut v46641: u32 = (v46640 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v46642: u32 = (v46639 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v46643: u32 = (v46642 as u64).wrapping_sub(v46641 as u64)
        as u32;
    let mut v46644: u32 = (v46636 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v46645: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v46646: u32 = v46645 as u32;
    let mut v46647: u32 = (v46646 as u64
        & 31 as u64 as u64) as u32;
    let mut v46648: u32 = ((v46644 as u64) << v46647) as u32;
    let mut v46649: u32 = ((v46648 as u64) << 1 as u64)
        as u32;
    let mut v46650: u32 = (v46649 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v46651: u32 = (v46643 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v46652: u32 = (v46648 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v46653: u32 = (v46652 as u64).wrapping_sub(v46650 as u64)
        as u32;
    let mut v46654: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v46655: u32 = v46654 as u32;
    let mut v46656: u32 = (v46655 as u64
        & 31 as u64 as u64) as u32;
    let mut v46657: u32 = (v46651 as u64 >> v46656) as u32;
    let mut v46658: u32 = ((v46657 as u64) << 1 as u64)
        as u32;
    let mut v46659: u32 = (v46658 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v46660: u32 = (v46657 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v46661: u32 = (v46660 as u64).wrapping_sub(v46659 as u64)
        as u32;
    let mut v46662: u32 = (v46661 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v46663: u32 = (v46653 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v46664: u32 = (v46663 as u64 | v46662 as u64) as u32;
    let mut v46665: u32 = ((v46664 as u64) << 1 as u64)
        as u32;
    let mut v46666: u32 = (v46665 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v46667: u32 = (v46664 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v46668: u32 = (v46667 as u64).wrapping_sub(v46666 as u64)
        as u32;
    let mut v46669: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v46670: u64 = v46669 ^ (*s).v14059;
    let mut v46671: u32 = v46670 as u32;
    let mut v46672: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46673: u64 = v46627.wrapping_add(v46672);
    let mut v46674: u64 = profile_read((*s).ctx, v46673, 1 as u64);
    let mut v46675: u32 = (v46668 as u64 ^ v46671 as u64) as u32;
    let mut v46676: u32 = (v46675 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v46677: u64 = v46676 as u64;
    let mut v46678: u64 = v46674 << 2 as u64;
    let mut v46679: u64 = v46678 & 1020 as u64 as u64;
    let mut v46680: u64 = v46679.wrapping_add(v46672);
    profile_write((*s).ctx, v46680, 4 as u64, v46677);
    let mut v46682: u64 = (*s)
        .v14058
        .wrapping_add(76 as u64 as u64);
    let mut v46683: u64 = profile_read((*s).ctx, v46682, 4 as u64);
    let mut v46684: u64 = v46683 ^ (*s).v14157;
    let mut v46685: u32 = v46684 as u32;
    let mut v46686: u32 = (v46685 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v46687: u64 = v46686 as u64;
    let mut v46688: u64 = v46548
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v46688);
    let mut v46690: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v46691: u32 = (v46554 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v46692: u64 = v46627.wrapping_add(v46690);
    profile_write((*s).ctx, v46692, 4 as u64, v46687);
    let mut v46694: u64 = v46691 as i32 as u64;
    let mut v46695: u64 = v46694 << 2 as u64;
    let mut v46696: u64 = v46695.wrapping_add((*s).v61);
    let mut v46697: u64 = profile_read((*s).ctx, v46696, 4 as u64);
    let mut v46698: u64 = v46697
        & 4294967295 as u64 as u64;
    let mut v46699: u8 = ((v46698 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v46699 != 0 {
        return 234 as u32
    } else {
        (*s).v68 = 206818 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_234(mut s: *mut forward_state) -> u32 {
    let mut v46701: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v46702: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v46703: u32 = v46702 as u32;
    let mut v46704: u32 = (v46703 as u64
        & 214 as u64 as u64) as u32;
    let mut v46705: u32 = ((v46703 as u64) << 1 as u64)
        as u32;
    let mut v46706: u32 = (v46705 as u64
        & 8 as u64 as u64) as u32;
    let mut v46707: u32 = v46701 as u32;
    let mut v46708: u32 = (v46707 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v46709: u32 = (v46704 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v46710: u32 = (v46709 as u64).wrapping_sub(v46706 as u64)
        as u32;
    let mut v46711: u64 = v46708 as i32 as u64;
    let mut v46712: u32 = (v46710 as u64 >> 1 as u64)
        as u32;
    let mut v46713: u32 = (v46712 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v46714: u32 = ((v46713 as u64) << 1 as u64)
        as u32;
    let mut v46715: u32 = (v46714 as u64
        & 96 as u64 as u64) as u32;
    let mut v46716: u32 = (v46713 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v46717: u32 = (v46716 as u64).wrapping_sub(v46715 as u64)
        as u32;
    let mut v46718: u32 = (v46717 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v46719: u32 = ((v46718 as u64) << 1 as u64)
        as u32;
    let mut v46720: u32 = (v46719 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v46721: u32 = (v46718 as u64).wrapping_sub(v46720 as u64)
        as u32;
    let mut v46722: u32 = (v46721 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v46723: u32 = (v46722 as u64
        ^ 428247227 as u64 as u64) as u32;
    let mut v46724: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v46725: u32 = v46724 as u32;
    let mut v46726: u32 = (v46723 as u64 & v46725 as u64) as u32;
    let mut v46727: u32 = ((v46726 as u64) << 1 as u64)
        as u32;
    let mut v46728: u32 = (v46727 as u64
        & 206 as u64 as u64) as u32;
    let mut v46729: u32 = (v46726 as u64).wrapping_sub(v46728 as u64)
        as u32;
    let mut v46730: u8 = v46729 as u8;
    let mut v46731: u8 = (v46730 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v46732: u8 = (v46731 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v46733: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v46734: u8 = v46733 as u8;
    let mut v46735: u8 = (v46734 as u64
        & 31 as u64 as u64) as u8;
    let mut v46736: u8 = (v46732 as u64 >> v46735 as i32)
        as u8;
    let mut v46737: u64 = v46711 << 3 as u64;
    let mut v46738: u64 = v46737.wrapping_add((*s).v84);
    let mut v46739: u64 = profile_read((*s).ctx, v46738, 8 as u64);
    let mut v46740: u8 = ((v46736 as u64) << 1 as u64)
        as u8;
    let mut v46741: u8 = v46722 as u8;
    let mut v46742: u8 = (v46741 as u64
        ^ 187 as u64 as u64) as u8;
    let mut v46743: u8 = (v46740 as u64
        & 20 as u64 as u64) as u8;
    let mut v46744: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v46745: u8 = v46744 as u8;
    let mut v46746: u8 = (v46745 as u64
        & 31 as u64 as u64) as u8;
    let mut v46747: u8 = ((v46742 as u64) << v46746 as i32)
        as u8;
    let mut v46748: u8 = ((v46747 as u64) << 1 as u64)
        as u8;
    let mut v46749: u8 = (v46748 as u64
        & 100 as u64 as u64) as u8;
    let mut v46750: u64 = v46739
        .wrapping_add(18446744072017982958 as u64 as u64);
    let mut v46751: u64 = profile_read((*s).ctx, v46750, 4 as u64);
    let mut v46752: u32 = v46751 as u32;
    let mut v46753: u32 = (v46752 as u64
        ^ 2885863525 as u64 as u64) as u32;
    let mut v46754: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v46755: u32 = v46754 as u32;
    let mut v46756: u32 = (v46753 as u64 & v46755 as u64) as u32;
    let mut v46757: u32 = ((v46756 as u64) << 1 as u64)
        as u32;
    let mut v46758: u32 = (v46757 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v46759: u32 = (v46756 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v46760: u32 = (v46759 as u64).wrapping_sub(v46758 as u64)
        as u32;
    let mut v46761: u8 = (v46736 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v46762: u8 = (v46761 as u64).wrapping_sub(v46743 as u64)
        as u8;
    let mut v46763: u8 = (v46747 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v46764: u8 = (v46763 as u64).wrapping_sub(v46749 as u64)
        as u8;
    let mut v46765: u32 = (v46760 as u64 >> 1 as u64)
        as u32;
    let mut v46766: u8 = (v46764 as u64 ^ v46762 as u64) as u8;
    let mut v46767: u8 = (v46766 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v46768: u8 = (v46767 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v46769: u32 = v46768 as u32;
    let mut v46770: u64 = v46768 as u64;
    let mut v46771: u32 = (v46769 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v46772: u32 = ((v46769 as u64) << 1 as u64)
        as u32;
    let mut v46773: u32 = (v46772 as u64
        & 500 as u64 as u64) as u32;
    let mut v46774: u32 = (v46771 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v46775: u32 = (v46774 as u64).wrapping_add(v46773 as u64)
        as u32;
    let mut v46776: u64 = v46775 as u64;
    let mut v46777: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46778: u32 = (v46765 as u64 ^ v46752 as u64) as u32;
    let mut v46779: u32 = (v46778 as u64
        ^ 2724496909 as u64 as u64) as u32;
    let mut v46780: u64 = v46770 << 2 as u64;
    let mut v46781: u64 = v46780.wrapping_add(v46777);
    profile_write((*s).ctx, v46781, 4 as u64, v46776);
    let mut v46783: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v46784: u32 = v46783 as u32;
    let mut v46785: u32 = (v46779 as u64 & v46784 as u64) as u32;
    let mut v46786: u32 = ((v46785 as u64) << 1 as u64)
        as u32;
    let mut v46787: u32 = (v46786 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v46788: u32 = (v46785 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v46789: u32 = (v46788 as u64).wrapping_sub(v46787 as u64)
        as u32;
    let mut v46790: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v46791: u32 = v46790 as u32;
    let mut v46792: u32 = (v46779 as u64 & v46791 as u64) as u32;
    let mut v46793: u32 = ((v46792 as u64) << 1 as u64)
        as u32;
    let mut v46794: u32 = (v46793 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v46795: u32 = (v46792 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v46796: u32 = (v46795 as u64).wrapping_sub(v46794 as u64)
        as u32;
    let mut v46797: u32 = (v46789 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v46798: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v46799: u32 = v46798 as u32;
    let mut v46800: u32 = (v46799 as u64
        & 31 as u64 as u64) as u32;
    let mut v46801: u32 = ((v46797 as u64) << v46800) as u32;
    let mut v46802: u32 = ((v46801 as u64) << 1 as u64)
        as u32;
    let mut v46803: u32 = (v46802 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v46804: u32 = (v46796 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v46805: u32 = (v46801 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v46806: u32 = (v46805 as u64).wrapping_sub(v46803 as u64)
        as u32;
    let mut v46807: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v46808: u32 = v46807 as u32;
    let mut v46809: u32 = (v46808 as u64
        & 31 as u64 as u64) as u32;
    let mut v46810: u32 = (v46804 as u64 >> v46809) as u32;
    let mut v46811: u32 = ((v46810 as u64) << 1 as u64)
        as u32;
    let mut v46812: u32 = (v46811 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v46813: u32 = (v46810 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v46814: u32 = (v46813 as u64).wrapping_sub(v46812 as u64)
        as u32;
    let mut v46815: u32 = (v46814 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v46816: u32 = (v46806 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v46817: u32 = (v46816 as u64 | v46815 as u64) as u32;
    let mut v46818: u32 = ((v46817 as u64) << 1 as u64)
        as u32;
    let mut v46819: u32 = (v46818 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v46820: u32 = (v46817 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v46821: u32 = (v46820 as u64).wrapping_sub(v46819 as u64)
        as u32;
    let mut v46822: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v46823: u64 = v46822 ^ (*s).v14059;
    let mut v46824: u32 = v46823 as u32;
    let mut v46825: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46826: u64 = v46780.wrapping_add(v46825);
    let mut v46827: u64 = profile_read((*s).ctx, v46826, 1 as u64);
    let mut v46828: u32 = (v46821 as u64 ^ v46824 as u64) as u32;
    let mut v46829: u32 = (v46828 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v46830: u64 = v46829 as u64;
    let mut v46831: u64 = v46827 << 2 as u64;
    let mut v46832: u64 = v46831 & 1020 as u64 as u64;
    let mut v46833: u64 = v46832.wrapping_add(v46825);
    profile_write((*s).ctx, v46833, 4 as u64, v46830);
    let mut v46835: u64 = (*s)
        .v14058
        .wrapping_add(64 as u64 as u64);
    let mut v46836: u64 = profile_read((*s).ctx, v46835, 4 as u64);
    let mut v46837: u64 = v46836 ^ (*s).v14157;
    let mut v46838: u32 = v46837 as u32;
    let mut v46839: u32 = (v46838 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v46840: u64 = v46839 as u64;
    let mut v46841: u64 = v46701
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v46841);
    let mut v46843: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v46844: u32 = (v46707 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v46845: u64 = v46780.wrapping_add(v46843);
    profile_write((*s).ctx, v46845, 4 as u64, v46840);
    let mut v46847: u64 = v46844 as i32 as u64;
    let mut v46848: u64 = v46847 << 2 as u64;
    let mut v46849: u64 = v46848.wrapping_add((*s).v61);
    let mut v46850: u64 = profile_read((*s).ctx, v46849, 4 as u64);
    let mut v46851: u64 = v46850
        & 4294967295 as u64 as u64;
    let mut v46852: u8 = ((v46851 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v46852 != 0 {
        return 235 as u32
    } else {
        (*s).v68 = 206970 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_235(mut s: *mut forward_state) -> u32 {
    let mut v46854: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v46855: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v46856: u32 = v46855 as u32;
    let mut v46857: u32 = (v46856 as u64
        & 215 as u64 as u64) as u32;
    let mut v46858: u32 = ((v46856 as u64) << 1 as u64)
        as u32;
    let mut v46859: u32 = (v46858 as u64
        & 10 as u64 as u64) as u32;
    let mut v46860: u32 = v46854 as u32;
    let mut v46861: u32 = (v46860 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v46862: u32 = (v46857 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v46863: u32 = (v46862 as u64).wrapping_sub(v46859 as u64)
        as u32;
    let mut v46864: u64 = v46861 as i32 as u64;
    let mut v46865: u32 = (v46863 as u64 >> 1 as u64)
        as u32;
    let mut v46866: u32 = (v46865 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v46867: u32 = ((v46866 as u64) << 1 as u64)
        as u32;
    let mut v46868: u32 = (v46867 as u64
        & 96 as u64 as u64) as u32;
    let mut v46869: u32 = (v46866 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v46870: u32 = (v46869 as u64).wrapping_sub(v46868 as u64)
        as u32;
    let mut v46871: u32 = (v46870 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v46872: u32 = ((v46871 as u64) << 1 as u64)
        as u32;
    let mut v46873: u32 = (v46872 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v46874: u32 = (v46871 as u64).wrapping_sub(v46873 as u64)
        as u32;
    let mut v46875: u32 = (v46874 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v46876: u32 = (v46875 as u64
        ^ 428247226 as u64 as u64) as u32;
    let mut v46877: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v46878: u32 = v46877 as u32;
    let mut v46879: u32 = (v46876 as u64 & v46878 as u64) as u32;
    let mut v46880: u32 = ((v46879 as u64) << 1 as u64)
        as u32;
    let mut v46881: u32 = (v46880 as u64
        & 206 as u64 as u64) as u32;
    let mut v46882: u32 = (v46879 as u64).wrapping_sub(v46881 as u64)
        as u32;
    let mut v46883: u8 = v46882 as u8;
    let mut v46884: u8 = (v46883 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v46885: u8 = (v46884 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v46886: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v46887: u8 = v46886 as u8;
    let mut v46888: u8 = (v46887 as u64
        & 31 as u64 as u64) as u8;
    let mut v46889: u8 = (v46885 as u64 >> v46888 as i32)
        as u8;
    let mut v46890: u64 = v46864 << 3 as u64;
    let mut v46891: u64 = v46890.wrapping_add((*s).v84);
    let mut v46892: u64 = profile_read((*s).ctx, v46891, 8 as u64);
    let mut v46893: u8 = ((v46889 as u64) << 1 as u64)
        as u8;
    let mut v46894: u8 = v46875 as u8;
    let mut v46895: u8 = (v46894 as u64
        ^ 186 as u64 as u64) as u8;
    let mut v46896: u8 = (v46893 as u64
        & 20 as u64 as u64) as u8;
    let mut v46897: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v46898: u8 = v46897 as u8;
    let mut v46899: u8 = (v46898 as u64
        & 31 as u64 as u64) as u8;
    let mut v46900: u8 = ((v46895 as u64) << v46899 as i32)
        as u8;
    let mut v46901: u8 = ((v46900 as u64) << 1 as u64)
        as u8;
    let mut v46902: u8 = (v46901 as u64
        & 100 as u64 as u64) as u8;
    let mut v46903: u64 = v46892
        .wrapping_add(18446744072017982954 as u64 as u64);
    let mut v46904: u64 = profile_read((*s).ctx, v46903, 4 as u64);
    let mut v46905: u32 = v46904 as u32;
    let mut v46906: u32 = (v46905 as u64
        ^ 2885863524 as u64 as u64) as u32;
    let mut v46907: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v46908: u32 = v46907 as u32;
    let mut v46909: u32 = (v46906 as u64 & v46908 as u64) as u32;
    let mut v46910: u32 = ((v46909 as u64) << 1 as u64)
        as u32;
    let mut v46911: u32 = (v46910 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v46912: u32 = (v46909 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v46913: u32 = (v46912 as u64).wrapping_sub(v46911 as u64)
        as u32;
    let mut v46914: u8 = (v46889 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v46915: u8 = (v46914 as u64).wrapping_sub(v46896 as u64)
        as u8;
    let mut v46916: u8 = (v46900 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v46917: u8 = (v46916 as u64).wrapping_sub(v46902 as u64)
        as u8;
    let mut v46918: u32 = (v46913 as u64 >> 1 as u64)
        as u32;
    let mut v46919: u8 = (v46917 as u64 ^ v46915 as u64) as u8;
    let mut v46920: u8 = (v46919 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v46921: u8 = (v46920 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v46922: u32 = v46921 as u32;
    let mut v46923: u64 = v46921 as u64;
    let mut v46924: u32 = (v46922 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v46925: u32 = ((v46922 as u64) << 1 as u64)
        as u32;
    let mut v46926: u32 = (v46925 as u64
        & 500 as u64 as u64) as u32;
    let mut v46927: u32 = (v46924 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v46928: u32 = (v46927 as u64).wrapping_add(v46926 as u64)
        as u32;
    let mut v46929: u64 = v46928 as u64;
    let mut v46930: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46931: u32 = (v46918 as u64 ^ v46905 as u64) as u32;
    let mut v46932: u32 = (v46931 as u64
        ^ 2724496908 as u64 as u64) as u32;
    let mut v46933: u64 = v46923 << 2 as u64;
    let mut v46934: u64 = v46933.wrapping_add(v46930);
    profile_write((*s).ctx, v46934, 4 as u64, v46929);
    let mut v46936: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v46937: u32 = v46936 as u32;
    let mut v46938: u32 = (v46932 as u64 & v46937 as u64) as u32;
    let mut v46939: u32 = ((v46938 as u64) << 1 as u64)
        as u32;
    let mut v46940: u32 = (v46939 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v46941: u32 = (v46938 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v46942: u32 = (v46941 as u64).wrapping_sub(v46940 as u64)
        as u32;
    let mut v46943: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v46944: u32 = v46943 as u32;
    let mut v46945: u32 = (v46932 as u64 & v46944 as u64) as u32;
    let mut v46946: u32 = ((v46945 as u64) << 1 as u64)
        as u32;
    let mut v46947: u32 = (v46946 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v46948: u32 = (v46945 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v46949: u32 = (v46948 as u64).wrapping_sub(v46947 as u64)
        as u32;
    let mut v46950: u32 = (v46942 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v46951: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v46952: u32 = v46951 as u32;
    let mut v46953: u32 = (v46952 as u64
        & 31 as u64 as u64) as u32;
    let mut v46954: u32 = ((v46950 as u64) << v46953) as u32;
    let mut v46955: u32 = ((v46954 as u64) << 1 as u64)
        as u32;
    let mut v46956: u32 = (v46955 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v46957: u32 = (v46949 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v46958: u32 = (v46954 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v46959: u32 = (v46958 as u64).wrapping_sub(v46956 as u64)
        as u32;
    let mut v46960: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v46961: u32 = v46960 as u32;
    let mut v46962: u32 = (v46961 as u64
        & 31 as u64 as u64) as u32;
    let mut v46963: u32 = (v46957 as u64 >> v46962) as u32;
    let mut v46964: u32 = ((v46963 as u64) << 1 as u64)
        as u32;
    let mut v46965: u32 = (v46964 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v46966: u32 = (v46963 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v46967: u32 = (v46966 as u64).wrapping_sub(v46965 as u64)
        as u32;
    let mut v46968: u32 = (v46967 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v46969: u32 = (v46959 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v46970: u32 = (v46969 as u64 | v46968 as u64) as u32;
    let mut v46971: u32 = ((v46970 as u64) << 1 as u64)
        as u32;
    let mut v46972: u32 = (v46971 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v46973: u32 = (v46970 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v46974: u32 = (v46973 as u64).wrapping_sub(v46972 as u64)
        as u32;
    let mut v46975: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v46976: u64 = v46975 ^ (*s).v14059;
    let mut v46977: u32 = v46976 as u32;
    let mut v46978: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v46979: u64 = v46933.wrapping_add(v46978);
    let mut v46980: u64 = profile_read((*s).ctx, v46979, 1 as u64);
    let mut v46981: u32 = (v46974 as u64 ^ v46977 as u64) as u32;
    let mut v46982: u32 = (v46981 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v46983: u64 = v46982 as u64;
    let mut v46984: u64 = v46980 << 2 as u64;
    let mut v46985: u64 = v46984 & 1020 as u64 as u64;
    let mut v46986: u64 = v46985.wrapping_add(v46978);
    profile_write((*s).ctx, v46986, 4 as u64, v46983);
    let mut v46988: u64 = (*s)
        .v14058
        .wrapping_add(68 as u64 as u64);
    let mut v46989: u64 = profile_read((*s).ctx, v46988, 4 as u64);
    let mut v46990: u64 = v46989 ^ (*s).v14157;
    let mut v46991: u32 = v46990 as u32;
    let mut v46992: u32 = (v46991 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v46993: u64 = v46992 as u64;
    let mut v46994: u64 = v46854
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v46994);
    let mut v46996: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v46997: u32 = (v46860 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v46998: u64 = v46933.wrapping_add(v46996);
    profile_write((*s).ctx, v46998, 4 as u64, v46993);
    let mut v47000: u64 = v46997 as i32 as u64;
    let mut v47001: u64 = v47000 << 2 as u64;
    let mut v47002: u64 = v47001.wrapping_add((*s).v61);
    let mut v47003: u64 = profile_read((*s).ctx, v47002, 4 as u64);
    let mut v47004: u64 = v47003
        & 4294967295 as u64 as u64;
    let mut v47005: u8 = ((v47004 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v47005 != 0 {
        return 236 as u32
    } else {
        (*s).v68 = 207122 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_236(mut s: *mut forward_state) -> u32 {
    let mut v47007: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v47008: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v47009: u32 = v47008 as u32;
    let mut v47010: u32 = (v47009 as u64
        & 216 as u64 as u64) as u32;
    let mut v47011: u32 = ((v47009 as u64) << 1 as u64)
        as u32;
    let mut v47012: u32 = (v47011 as u64
        & 16 as u64 as u64) as u32;
    let mut v47013: u32 = v47007 as u32;
    let mut v47014: u32 = (v47013 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v47015: u32 = (v47010 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v47016: u32 = (v47015 as u64).wrapping_sub(v47012 as u64)
        as u32;
    let mut v47017: u64 = v47014 as i32 as u64;
    let mut v47018: u32 = (v47016 as u64 >> 1 as u64)
        as u32;
    let mut v47019: u32 = (v47018 as u64
        & 126 as u64 as u64) as u32;
    let mut v47020: u32 = (v47019 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v47021: u32 = ((v47020 as u64) << 1 as u64)
        as u32;
    let mut v47022: u32 = (v47021 as u64
        & 96 as u64 as u64) as u32;
    let mut v47023: u32 = (v47020 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v47024: u32 = (v47023 as u64).wrapping_sub(v47022 as u64)
        as u32;
    let mut v47025: u32 = (v47024 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v47026: u32 = ((v47025 as u64) << 1 as u64)
        as u32;
    let mut v47027: u32 = (v47026 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v47028: u32 = (v47025 as u64).wrapping_sub(v47027 as u64)
        as u32;
    let mut v47029: u32 = (v47028 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v47030: u32 = (v47029 as u64
        ^ 428247221 as u64 as u64) as u32;
    let mut v47031: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v47032: u32 = v47031 as u32;
    let mut v47033: u32 = (v47030 as u64 & v47032 as u64) as u32;
    let mut v47034: u32 = ((v47033 as u64) << 1 as u64)
        as u32;
    let mut v47035: u32 = (v47034 as u64
        & 206 as u64 as u64) as u32;
    let mut v47036: u32 = (v47033 as u64).wrapping_sub(v47035 as u64)
        as u32;
    let mut v47037: u8 = v47036 as u8;
    let mut v47038: u8 = (v47037 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v47039: u8 = (v47038 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v47040: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v47041: u8 = v47040 as u8;
    let mut v47042: u8 = (v47041 as u64
        & 31 as u64 as u64) as u8;
    let mut v47043: u8 = (v47039 as u64 >> v47042 as i32)
        as u8;
    let mut v47044: u64 = v47017 << 3 as u64;
    let mut v47045: u64 = v47044.wrapping_add((*s).v84);
    let mut v47046: u64 = profile_read((*s).ctx, v47045, 8 as u64);
    let mut v47047: u8 = ((v47043 as u64) << 1 as u64)
        as u8;
    let mut v47048: u8 = v47029 as u8;
    let mut v47049: u8 = (v47048 as u64
        ^ 181 as u64 as u64) as u8;
    let mut v47050: u8 = (v47047 as u64
        & 20 as u64 as u64) as u8;
    let mut v47051: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v47052: u8 = v47051 as u8;
    let mut v47053: u8 = (v47052 as u64
        & 31 as u64 as u64) as u8;
    let mut v47054: u8 = ((v47049 as u64) << v47053 as i32)
        as u8;
    let mut v47055: u8 = ((v47054 as u64) << 1 as u64)
        as u8;
    let mut v47056: u8 = (v47055 as u64
        & 100 as u64 as u64) as u8;
    let mut v47057: u64 = v47046
        .wrapping_add(18446744072017982950 as u64 as u64);
    let mut v47058: u64 = profile_read((*s).ctx, v47057, 4 as u64);
    let mut v47059: u32 = v47058 as u32;
    let mut v47060: u32 = (v47059 as u64
        ^ 2885863531 as u64 as u64) as u32;
    let mut v47061: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v47062: u32 = v47061 as u32;
    let mut v47063: u32 = (v47060 as u64 & v47062 as u64) as u32;
    let mut v47064: u32 = ((v47063 as u64) << 1 as u64)
        as u32;
    let mut v47065: u32 = (v47064 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v47066: u32 = (v47063 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v47067: u32 = (v47066 as u64).wrapping_sub(v47065 as u64)
        as u32;
    let mut v47068: u8 = (v47043 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v47069: u8 = (v47068 as u64).wrapping_sub(v47050 as u64)
        as u8;
    let mut v47070: u8 = (v47054 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v47071: u8 = (v47070 as u64).wrapping_sub(v47056 as u64)
        as u8;
    let mut v47072: u32 = (v47067 as u64 >> 1 as u64)
        as u32;
    let mut v47073: u8 = (v47071 as u64 ^ v47069 as u64) as u8;
    let mut v47074: u8 = (v47073 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v47075: u8 = (v47074 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v47076: u32 = v47075 as u32;
    let mut v47077: u64 = v47075 as u64;
    let mut v47078: u32 = (v47076 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v47079: u32 = ((v47076 as u64) << 1 as u64)
        as u32;
    let mut v47080: u32 = (v47079 as u64
        & 500 as u64 as u64) as u32;
    let mut v47081: u32 = (v47078 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v47082: u32 = (v47081 as u64).wrapping_add(v47080 as u64)
        as u32;
    let mut v47083: u64 = v47082 as u64;
    let mut v47084: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47085: u32 = (v47072 as u64 ^ v47059 as u64) as u32;
    let mut v47086: u32 = (v47085 as u64
        ^ 2724496899 as u64 as u64) as u32;
    let mut v47087: u64 = v47077 << 2 as u64;
    let mut v47088: u64 = v47087.wrapping_add(v47084);
    profile_write((*s).ctx, v47088, 4 as u64, v47083);
    let mut v47090: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v47091: u32 = v47090 as u32;
    let mut v47092: u32 = (v47086 as u64 & v47091 as u64) as u32;
    let mut v47093: u32 = ((v47092 as u64) << 1 as u64)
        as u32;
    let mut v47094: u32 = (v47093 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v47095: u32 = (v47092 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v47096: u32 = (v47095 as u64).wrapping_sub(v47094 as u64)
        as u32;
    let mut v47097: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v47098: u32 = v47097 as u32;
    let mut v47099: u32 = (v47086 as u64 & v47098 as u64) as u32;
    let mut v47100: u32 = ((v47099 as u64) << 1 as u64)
        as u32;
    let mut v47101: u32 = (v47100 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v47102: u32 = (v47099 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v47103: u32 = (v47102 as u64).wrapping_sub(v47101 as u64)
        as u32;
    let mut v47104: u32 = (v47096 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v47105: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v47106: u32 = v47105 as u32;
    let mut v47107: u32 = (v47106 as u64
        & 31 as u64 as u64) as u32;
    let mut v47108: u32 = ((v47104 as u64) << v47107) as u32;
    let mut v47109: u32 = ((v47108 as u64) << 1 as u64)
        as u32;
    let mut v47110: u32 = (v47109 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v47111: u32 = (v47103 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v47112: u32 = (v47108 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v47113: u32 = (v47112 as u64).wrapping_sub(v47110 as u64)
        as u32;
    let mut v47114: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v47115: u32 = v47114 as u32;
    let mut v47116: u32 = (v47115 as u64
        & 31 as u64 as u64) as u32;
    let mut v47117: u32 = (v47111 as u64 >> v47116) as u32;
    let mut v47118: u32 = ((v47117 as u64) << 1 as u64)
        as u32;
    let mut v47119: u32 = (v47118 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v47120: u32 = (v47117 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v47121: u32 = (v47120 as u64).wrapping_sub(v47119 as u64)
        as u32;
    let mut v47122: u32 = (v47121 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v47123: u32 = (v47113 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v47124: u32 = (v47123 as u64 | v47122 as u64) as u32;
    let mut v47125: u32 = ((v47124 as u64) << 1 as u64)
        as u32;
    let mut v47126: u32 = (v47125 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v47127: u32 = (v47124 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v47128: u32 = (v47127 as u64).wrapping_sub(v47126 as u64)
        as u32;
    let mut v47129: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v47130: u64 = v47129 ^ (*s).v14059;
    let mut v47131: u32 = v47130 as u32;
    let mut v47132: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47133: u64 = v47087.wrapping_add(v47132);
    let mut v47134: u64 = profile_read((*s).ctx, v47133, 1 as u64);
    let mut v47135: u32 = (v47128 as u64 ^ v47131 as u64) as u32;
    let mut v47136: u32 = (v47135 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v47137: u64 = v47136 as u64;
    let mut v47138: u64 = v47134 << 2 as u64;
    let mut v47139: u64 = v47138 & 1020 as u64 as u64;
    let mut v47140: u64 = v47139.wrapping_add(v47132);
    profile_write((*s).ctx, v47140, 4 as u64, v47137);
    let mut v47142: u64 = (*s)
        .v14058
        .wrapping_add(120 as u64 as u64);
    let mut v47143: u64 = profile_read((*s).ctx, v47142, 4 as u64);
    let mut v47144: u64 = v47143 ^ (*s).v14157;
    let mut v47145: u32 = v47144 as u32;
    let mut v47146: u32 = (v47145 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v47147: u64 = v47146 as u64;
    let mut v47148: u64 = v47007
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v47148);
    let mut v47150: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v47151: u32 = (v47013 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v47152: u64 = v47087.wrapping_add(v47150);
    profile_write((*s).ctx, v47152, 4 as u64, v47147);
    let mut v47154: u64 = v47151 as i32 as u64;
    let mut v47155: u64 = v47154 << 2 as u64;
    let mut v47156: u64 = v47155.wrapping_add((*s).v61);
    let mut v47157: u64 = profile_read((*s).ctx, v47156, 4 as u64);
    let mut v47158: u64 = v47157
        & 4294967295 as u64 as u64;
    let mut v47159: u8 = ((v47158 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v47159 != 0 {
        return 237 as u32
    } else {
        (*s).v68 = 207274 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_237(mut s: *mut forward_state) -> u32 {
    let mut v47161: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v47162: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v47163: u32 = v47162 as u32;
    let mut v47164: u32 = (v47163 as u64
        & 217 as u64 as u64) as u32;
    let mut v47165: u32 = ((v47163 as u64) << 1 as u64)
        as u32;
    let mut v47166: u32 = (v47165 as u64
        & 18 as u64 as u64) as u32;
    let mut v47167: u32 = v47161 as u32;
    let mut v47168: u32 = (v47167 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v47169: u32 = (v47164 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v47170: u32 = (v47169 as u64).wrapping_sub(v47166 as u64)
        as u32;
    let mut v47171: u64 = v47168 as i32 as u64;
    let mut v47172: u32 = (v47170 as u64 >> 1 as u64)
        as u32;
    let mut v47173: u32 = (v47172 as u64
        & 127 as u64 as u64) as u32;
    let mut v47174: u32 = (v47173 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v47175: u32 = ((v47174 as u64) << 1 as u64)
        as u32;
    let mut v47176: u32 = (v47175 as u64
        & 96 as u64 as u64) as u32;
    let mut v47177: u32 = (v47174 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v47178: u32 = (v47177 as u64).wrapping_sub(v47176 as u64)
        as u32;
    let mut v47179: u32 = (v47178 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v47180: u32 = ((v47179 as u64) << 1 as u64)
        as u32;
    let mut v47181: u32 = (v47180 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v47182: u32 = (v47179 as u64).wrapping_sub(v47181 as u64)
        as u32;
    let mut v47183: u32 = (v47182 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v47184: u32 = (v47183 as u64
        ^ 428247220 as u64 as u64) as u32;
    let mut v47185: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v47186: u32 = v47185 as u32;
    let mut v47187: u32 = (v47184 as u64 & v47186 as u64) as u32;
    let mut v47188: u32 = ((v47187 as u64) << 1 as u64)
        as u32;
    let mut v47189: u32 = (v47188 as u64
        & 206 as u64 as u64) as u32;
    let mut v47190: u32 = (v47187 as u64).wrapping_sub(v47189 as u64)
        as u32;
    let mut v47191: u8 = v47190 as u8;
    let mut v47192: u8 = (v47191 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v47193: u8 = (v47192 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v47194: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v47195: u8 = v47194 as u8;
    let mut v47196: u8 = (v47195 as u64
        & 31 as u64 as u64) as u8;
    let mut v47197: u8 = (v47193 as u64 >> v47196 as i32)
        as u8;
    let mut v47198: u64 = v47171 << 3 as u64;
    let mut v47199: u64 = v47198.wrapping_add((*s).v84);
    let mut v47200: u64 = profile_read((*s).ctx, v47199, 8 as u64);
    let mut v47201: u8 = ((v47197 as u64) << 1 as u64)
        as u8;
    let mut v47202: u8 = v47183 as u8;
    let mut v47203: u8 = (v47202 as u64
        ^ 180 as u64 as u64) as u8;
    let mut v47204: u8 = (v47201 as u64
        & 20 as u64 as u64) as u8;
    let mut v47205: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v47206: u8 = v47205 as u8;
    let mut v47207: u8 = (v47206 as u64
        & 31 as u64 as u64) as u8;
    let mut v47208: u8 = ((v47203 as u64) << v47207 as i32)
        as u8;
    let mut v47209: u8 = ((v47208 as u64) << 1 as u64)
        as u8;
    let mut v47210: u8 = (v47209 as u64
        & 100 as u64 as u64) as u8;
    let mut v47211: u64 = v47200
        .wrapping_add(18446744072017982946 as u64 as u64);
    let mut v47212: u64 = profile_read((*s).ctx, v47211, 4 as u64);
    let mut v47213: u32 = v47212 as u32;
    let mut v47214: u32 = (v47213 as u64
        ^ 2885863530 as u64 as u64) as u32;
    let mut v47215: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v47216: u32 = v47215 as u32;
    let mut v47217: u32 = (v47214 as u64 & v47216 as u64) as u32;
    let mut v47218: u32 = ((v47217 as u64) << 1 as u64)
        as u32;
    let mut v47219: u32 = (v47218 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v47220: u32 = (v47217 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v47221: u32 = (v47220 as u64).wrapping_sub(v47219 as u64)
        as u32;
    let mut v47222: u8 = (v47197 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v47223: u8 = (v47222 as u64).wrapping_sub(v47204 as u64)
        as u8;
    let mut v47224: u8 = (v47208 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v47225: u8 = (v47224 as u64).wrapping_sub(v47210 as u64)
        as u8;
    let mut v47226: u32 = (v47221 as u64 >> 1 as u64)
        as u32;
    let mut v47227: u8 = (v47225 as u64 ^ v47223 as u64) as u8;
    let mut v47228: u8 = (v47227 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v47229: u8 = (v47228 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v47230: u32 = v47229 as u32;
    let mut v47231: u64 = v47229 as u64;
    let mut v47232: u32 = (v47230 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v47233: u32 = ((v47230 as u64) << 1 as u64)
        as u32;
    let mut v47234: u32 = (v47233 as u64
        & 500 as u64 as u64) as u32;
    let mut v47235: u32 = (v47232 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v47236: u32 = (v47235 as u64).wrapping_add(v47234 as u64)
        as u32;
    let mut v47237: u64 = v47236 as u64;
    let mut v47238: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47239: u32 = (v47226 as u64 ^ v47213 as u64) as u32;
    let mut v47240: u32 = (v47239 as u64
        ^ 2724496898 as u64 as u64) as u32;
    let mut v47241: u64 = v47231 << 2 as u64;
    let mut v47242: u64 = v47241.wrapping_add(v47238);
    profile_write((*s).ctx, v47242, 4 as u64, v47237);
    let mut v47244: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v47245: u32 = v47244 as u32;
    let mut v47246: u32 = (v47240 as u64 & v47245 as u64) as u32;
    let mut v47247: u32 = ((v47246 as u64) << 1 as u64)
        as u32;
    let mut v47248: u32 = (v47247 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v47249: u32 = (v47246 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v47250: u32 = (v47249 as u64).wrapping_sub(v47248 as u64)
        as u32;
    let mut v47251: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v47252: u32 = v47251 as u32;
    let mut v47253: u32 = (v47240 as u64 & v47252 as u64) as u32;
    let mut v47254: u32 = ((v47253 as u64) << 1 as u64)
        as u32;
    let mut v47255: u32 = (v47254 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v47256: u32 = (v47253 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v47257: u32 = (v47256 as u64).wrapping_sub(v47255 as u64)
        as u32;
    let mut v47258: u32 = (v47250 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v47259: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v47260: u32 = v47259 as u32;
    let mut v47261: u32 = (v47260 as u64
        & 31 as u64 as u64) as u32;
    let mut v47262: u32 = ((v47258 as u64) << v47261) as u32;
    let mut v47263: u32 = ((v47262 as u64) << 1 as u64)
        as u32;
    let mut v47264: u32 = (v47263 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v47265: u32 = (v47257 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v47266: u32 = (v47262 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v47267: u32 = (v47266 as u64).wrapping_sub(v47264 as u64)
        as u32;
    let mut v47268: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v47269: u32 = v47268 as u32;
    let mut v47270: u32 = (v47269 as u64
        & 31 as u64 as u64) as u32;
    let mut v47271: u32 = (v47265 as u64 >> v47270) as u32;
    let mut v47272: u32 = ((v47271 as u64) << 1 as u64)
        as u32;
    let mut v47273: u32 = (v47272 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v47274: u32 = (v47271 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v47275: u32 = (v47274 as u64).wrapping_sub(v47273 as u64)
        as u32;
    let mut v47276: u32 = (v47275 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v47277: u32 = (v47267 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v47278: u32 = (v47277 as u64 | v47276 as u64) as u32;
    let mut v47279: u32 = ((v47278 as u64) << 1 as u64)
        as u32;
    let mut v47280: u32 = (v47279 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v47281: u32 = (v47278 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v47282: u32 = (v47281 as u64).wrapping_sub(v47280 as u64)
        as u32;
    let mut v47283: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v47284: u64 = v47283 ^ (*s).v14059;
    let mut v47285: u32 = v47284 as u32;
    let mut v47286: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47287: u64 = v47241.wrapping_add(v47286);
    let mut v47288: u64 = profile_read((*s).ctx, v47287, 1 as u64);
    let mut v47289: u32 = (v47282 as u64 ^ v47285 as u64) as u32;
    let mut v47290: u32 = (v47289 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v47291: u64 = v47290 as u64;
    let mut v47292: u64 = v47288 << 2 as u64;
    let mut v47293: u64 = v47292 & 1020 as u64 as u64;
    let mut v47294: u64 = v47293.wrapping_add(v47286);
    profile_write((*s).ctx, v47294, 4 as u64, v47291);
    let mut v47296: u64 = (*s)
        .v14058
        .wrapping_add(124 as u64 as u64);
    let mut v47297: u64 = profile_read((*s).ctx, v47296, 4 as u64);
    let mut v47298: u64 = v47297 ^ (*s).v14157;
    let mut v47299: u32 = v47298 as u32;
    let mut v47300: u32 = (v47299 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v47301: u64 = v47300 as u64;
    let mut v47302: u64 = v47161
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v47302);
    let mut v47304: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v47305: u32 = (v47167 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v47306: u64 = v47241.wrapping_add(v47304);
    profile_write((*s).ctx, v47306, 4 as u64, v47301);
    let mut v47308: u64 = v47305 as i32 as u64;
    let mut v47309: u64 = v47308 << 2 as u64;
    let mut v47310: u64 = v47309.wrapping_add((*s).v61);
    let mut v47311: u64 = profile_read((*s).ctx, v47310, 4 as u64);
    let mut v47312: u64 = v47311
        & 4294967295 as u64 as u64;
    let mut v47313: u8 = ((v47312 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v47313 != 0 {
        return 238 as u32
    } else {
        (*s).v68 = 207426 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_238(mut s: *mut forward_state) -> u32 {
    let mut v47315: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v47316: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v47317: u32 = v47316 as u32;
    let mut v47318: u32 = (v47317 as u64
        & 218 as u64 as u64) as u32;
    let mut v47319: u32 = ((v47317 as u64) << 1 as u64)
        as u32;
    let mut v47320: u32 = (v47319 as u64
        & 16 as u64 as u64) as u32;
    let mut v47321: u32 = v47315 as u32;
    let mut v47322: u32 = (v47321 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v47323: u32 = (v47318 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v47324: u32 = (v47323 as u64).wrapping_sub(v47320 as u64)
        as u32;
    let mut v47325: u64 = v47322 as i32 as u64;
    let mut v47326: u32 = (v47324 as u64 >> 1 as u64)
        as u32;
    let mut v47327: u32 = (v47326 as u64
        & 127 as u64 as u64) as u32;
    let mut v47328: u32 = (v47327 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v47329: u32 = ((v47328 as u64) << 1 as u64)
        as u32;
    let mut v47330: u32 = (v47329 as u64
        & 96 as u64 as u64) as u32;
    let mut v47331: u32 = (v47328 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v47332: u32 = (v47331 as u64).wrapping_sub(v47330 as u64)
        as u32;
    let mut v47333: u32 = (v47332 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v47334: u32 = ((v47333 as u64) << 1 as u64)
        as u32;
    let mut v47335: u32 = (v47334 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v47336: u32 = (v47333 as u64).wrapping_sub(v47335 as u64)
        as u32;
    let mut v47337: u32 = (v47336 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v47338: u32 = (v47337 as u64
        ^ 428247223 as u64 as u64) as u32;
    let mut v47339: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v47340: u32 = v47339 as u32;
    let mut v47341: u32 = (v47338 as u64 & v47340 as u64) as u32;
    let mut v47342: u32 = ((v47341 as u64) << 1 as u64)
        as u32;
    let mut v47343: u32 = (v47342 as u64
        & 206 as u64 as u64) as u32;
    let mut v47344: u32 = (v47341 as u64).wrapping_sub(v47343 as u64)
        as u32;
    let mut v47345: u8 = v47344 as u8;
    let mut v47346: u8 = (v47345 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v47347: u8 = (v47346 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v47348: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v47349: u8 = v47348 as u8;
    let mut v47350: u8 = (v47349 as u64
        & 31 as u64 as u64) as u8;
    let mut v47351: u8 = (v47347 as u64 >> v47350 as i32)
        as u8;
    let mut v47352: u64 = v47325 << 3 as u64;
    let mut v47353: u64 = v47352.wrapping_add((*s).v84);
    let mut v47354: u64 = profile_read((*s).ctx, v47353, 8 as u64);
    let mut v47355: u8 = ((v47351 as u64) << 1 as u64)
        as u8;
    let mut v47356: u8 = v47337 as u8;
    let mut v47357: u8 = (v47356 as u64
        ^ 183 as u64 as u64) as u8;
    let mut v47358: u8 = (v47355 as u64
        & 20 as u64 as u64) as u8;
    let mut v47359: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v47360: u8 = v47359 as u8;
    let mut v47361: u8 = (v47360 as u64
        & 31 as u64 as u64) as u8;
    let mut v47362: u8 = ((v47357 as u64) << v47361 as i32)
        as u8;
    let mut v47363: u8 = ((v47362 as u64) << 1 as u64)
        as u8;
    let mut v47364: u8 = (v47363 as u64
        & 100 as u64 as u64) as u8;
    let mut v47365: u64 = v47354
        .wrapping_add(18446744072017982942 as u64 as u64);
    let mut v47366: u64 = profile_read((*s).ctx, v47365, 4 as u64);
    let mut v47367: u32 = v47366 as u32;
    let mut v47368: u32 = (v47367 as u64
        ^ 2885863529 as u64 as u64) as u32;
    let mut v47369: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v47370: u32 = v47369 as u32;
    let mut v47371: u32 = (v47368 as u64 & v47370 as u64) as u32;
    let mut v47372: u32 = ((v47371 as u64) << 1 as u64)
        as u32;
    let mut v47373: u32 = (v47372 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v47374: u32 = (v47371 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v47375: u32 = (v47374 as u64).wrapping_sub(v47373 as u64)
        as u32;
    let mut v47376: u8 = (v47351 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v47377: u8 = (v47376 as u64).wrapping_sub(v47358 as u64)
        as u8;
    let mut v47378: u8 = (v47362 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v47379: u8 = (v47378 as u64).wrapping_sub(v47364 as u64)
        as u8;
    let mut v47380: u32 = (v47375 as u64 >> 1 as u64)
        as u32;
    let mut v47381: u8 = (v47379 as u64 ^ v47377 as u64) as u8;
    let mut v47382: u8 = (v47381 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v47383: u8 = (v47382 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v47384: u32 = v47383 as u32;
    let mut v47385: u64 = v47383 as u64;
    let mut v47386: u32 = (v47384 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v47387: u32 = ((v47384 as u64) << 1 as u64)
        as u32;
    let mut v47388: u32 = (v47387 as u64
        & 500 as u64 as u64) as u32;
    let mut v47389: u32 = (v47386 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v47390: u32 = (v47389 as u64).wrapping_add(v47388 as u64)
        as u32;
    let mut v47391: u64 = v47390 as u64;
    let mut v47392: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47393: u32 = (v47380 as u64 ^ v47367 as u64) as u32;
    let mut v47394: u32 = (v47393 as u64
        ^ 2724496897 as u64 as u64) as u32;
    let mut v47395: u64 = v47385 << 2 as u64;
    let mut v47396: u64 = v47395.wrapping_add(v47392);
    profile_write((*s).ctx, v47396, 4 as u64, v47391);
    let mut v47398: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v47399: u32 = v47398 as u32;
    let mut v47400: u32 = (v47394 as u64 & v47399 as u64) as u32;
    let mut v47401: u32 = ((v47400 as u64) << 1 as u64)
        as u32;
    let mut v47402: u32 = (v47401 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v47403: u32 = (v47400 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v47404: u32 = (v47403 as u64).wrapping_sub(v47402 as u64)
        as u32;
    let mut v47405: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v47406: u32 = v47405 as u32;
    let mut v47407: u32 = (v47394 as u64 & v47406 as u64) as u32;
    let mut v47408: u32 = ((v47407 as u64) << 1 as u64)
        as u32;
    let mut v47409: u32 = (v47408 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v47410: u32 = (v47407 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v47411: u32 = (v47410 as u64).wrapping_sub(v47409 as u64)
        as u32;
    let mut v47412: u32 = (v47404 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v47413: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v47414: u32 = v47413 as u32;
    let mut v47415: u32 = (v47414 as u64
        & 31 as u64 as u64) as u32;
    let mut v47416: u32 = ((v47412 as u64) << v47415) as u32;
    let mut v47417: u32 = ((v47416 as u64) << 1 as u64)
        as u32;
    let mut v47418: u32 = (v47417 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v47419: u32 = (v47411 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v47420: u32 = (v47416 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v47421: u32 = (v47420 as u64).wrapping_sub(v47418 as u64)
        as u32;
    let mut v47422: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v47423: u32 = v47422 as u32;
    let mut v47424: u32 = (v47423 as u64
        & 31 as u64 as u64) as u32;
    let mut v47425: u32 = (v47419 as u64 >> v47424) as u32;
    let mut v47426: u32 = ((v47425 as u64) << 1 as u64)
        as u32;
    let mut v47427: u32 = (v47426 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v47428: u32 = (v47425 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v47429: u32 = (v47428 as u64).wrapping_sub(v47427 as u64)
        as u32;
    let mut v47430: u32 = (v47429 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v47431: u32 = (v47421 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v47432: u32 = (v47431 as u64 | v47430 as u64) as u32;
    let mut v47433: u32 = ((v47432 as u64) << 1 as u64)
        as u32;
    let mut v47434: u32 = (v47433 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v47435: u32 = (v47432 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v47436: u32 = (v47435 as u64).wrapping_sub(v47434 as u64)
        as u32;
    let mut v47437: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v47438: u64 = v47437 ^ (*s).v14059;
    let mut v47439: u32 = v47438 as u32;
    let mut v47440: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47441: u64 = v47395.wrapping_add(v47440);
    let mut v47442: u64 = profile_read((*s).ctx, v47441, 1 as u64);
    let mut v47443: u32 = (v47436 as u64 ^ v47439 as u64) as u32;
    let mut v47444: u32 = (v47443 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v47445: u64 = v47444 as u64;
    let mut v47446: u64 = v47442 << 2 as u64;
    let mut v47447: u64 = v47446 & 1020 as u64 as u64;
    let mut v47448: u64 = v47447.wrapping_add(v47440);
    profile_write((*s).ctx, v47448, 4 as u64, v47445);
    let mut v47450: u64 = (*s)
        .v14058
        .wrapping_add(112 as u64 as u64);
    let mut v47451: u64 = profile_read((*s).ctx, v47450, 4 as u64);
    let mut v47452: u64 = v47451 ^ (*s).v14157;
    let mut v47453: u32 = v47452 as u32;
    let mut v47454: u32 = (v47453 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v47455: u64 = v47454 as u64;
    let mut v47456: u64 = v47315
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v47456);
    let mut v47458: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v47459: u32 = (v47321 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v47460: u64 = v47395.wrapping_add(v47458);
    profile_write((*s).ctx, v47460, 4 as u64, v47455);
    let mut v47462: u64 = v47459 as i32 as u64;
    let mut v47463: u64 = v47462 << 2 as u64;
    let mut v47464: u64 = v47463.wrapping_add((*s).v61);
    let mut v47465: u64 = profile_read((*s).ctx, v47464, 4 as u64);
    let mut v47466: u64 = v47465
        & 4294967295 as u64 as u64;
    let mut v47467: u8 = ((v47466 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v47467 != 0 {
        return 239 as u32
    } else {
        (*s).v68 = 207578 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_239(mut s: *mut forward_state) -> u32 {
    let mut v47469: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v47470: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v47471: u32 = v47470 as u32;
    let mut v47472: u32 = (v47471 as u64
        & 219 as u64 as u64) as u32;
    let mut v47473: u32 = ((v47471 as u64) << 1 as u64)
        as u32;
    let mut v47474: u32 = (v47473 as u64
        & 18 as u64 as u64) as u32;
    let mut v47475: u32 = v47469 as u32;
    let mut v47476: u32 = (v47475 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v47477: u32 = (v47472 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v47478: u32 = (v47477 as u64).wrapping_sub(v47474 as u64)
        as u32;
    let mut v47479: u64 = v47476 as i32 as u64;
    let mut v47480: u32 = (v47478 as u64 >> 1 as u64)
        as u32;
    let mut v47481: u32 = (v47480 as u64
        & 127 as u64 as u64) as u32;
    let mut v47482: u32 = (v47481 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v47483: u32 = ((v47482 as u64) << 1 as u64)
        as u32;
    let mut v47484: u32 = (v47483 as u64
        & 96 as u64 as u64) as u32;
    let mut v47485: u32 = (v47482 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v47486: u32 = (v47485 as u64).wrapping_sub(v47484 as u64)
        as u32;
    let mut v47487: u32 = (v47486 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v47488: u32 = ((v47487 as u64) << 1 as u64)
        as u32;
    let mut v47489: u32 = (v47488 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v47490: u32 = (v47487 as u64).wrapping_sub(v47489 as u64)
        as u32;
    let mut v47491: u32 = (v47490 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v47492: u32 = (v47491 as u64
        ^ 428247222 as u64 as u64) as u32;
    let mut v47493: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v47494: u32 = v47493 as u32;
    let mut v47495: u32 = (v47492 as u64 & v47494 as u64) as u32;
    let mut v47496: u32 = ((v47495 as u64) << 1 as u64)
        as u32;
    let mut v47497: u32 = (v47496 as u64
        & 206 as u64 as u64) as u32;
    let mut v47498: u32 = (v47495 as u64).wrapping_sub(v47497 as u64)
        as u32;
    let mut v47499: u8 = v47498 as u8;
    let mut v47500: u8 = (v47499 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v47501: u8 = (v47500 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v47502: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v47503: u8 = v47502 as u8;
    let mut v47504: u8 = (v47503 as u64
        & 31 as u64 as u64) as u8;
    let mut v47505: u8 = (v47501 as u64 >> v47504 as i32)
        as u8;
    let mut v47506: u64 = v47479 << 3 as u64;
    let mut v47507: u64 = v47506.wrapping_add((*s).v84);
    let mut v47508: u64 = profile_read((*s).ctx, v47507, 8 as u64);
    let mut v47509: u8 = ((v47505 as u64) << 1 as u64)
        as u8;
    let mut v47510: u8 = v47491 as u8;
    let mut v47511: u8 = (v47510 as u64
        ^ 182 as u64 as u64) as u8;
    let mut v47512: u8 = (v47509 as u64
        & 20 as u64 as u64) as u8;
    let mut v47513: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v47514: u8 = v47513 as u8;
    let mut v47515: u8 = (v47514 as u64
        & 31 as u64 as u64) as u8;
    let mut v47516: u8 = ((v47511 as u64) << v47515 as i32)
        as u8;
    let mut v47517: u8 = ((v47516 as u64) << 1 as u64)
        as u8;
    let mut v47518: u8 = (v47517 as u64
        & 100 as u64 as u64) as u8;
    let mut v47519: u64 = v47508
        .wrapping_add(18446744072017982938 as u64 as u64);
    let mut v47520: u64 = profile_read((*s).ctx, v47519, 4 as u64);
    let mut v47521: u32 = v47520 as u32;
    let mut v47522: u32 = (v47521 as u64
        ^ 2885863528 as u64 as u64) as u32;
    let mut v47523: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v47524: u32 = v47523 as u32;
    let mut v47525: u32 = (v47522 as u64 & v47524 as u64) as u32;
    let mut v47526: u32 = ((v47525 as u64) << 1 as u64)
        as u32;
    let mut v47527: u32 = (v47526 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v47528: u32 = (v47525 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v47529: u32 = (v47528 as u64).wrapping_sub(v47527 as u64)
        as u32;
    let mut v47530: u8 = (v47505 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v47531: u8 = (v47530 as u64).wrapping_sub(v47512 as u64)
        as u8;
    let mut v47532: u8 = (v47516 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v47533: u8 = (v47532 as u64).wrapping_sub(v47518 as u64)
        as u8;
    let mut v47534: u32 = (v47529 as u64 >> 1 as u64)
        as u32;
    let mut v47535: u8 = (v47533 as u64 ^ v47531 as u64) as u8;
    let mut v47536: u8 = (v47535 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v47537: u8 = (v47536 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v47538: u32 = v47537 as u32;
    let mut v47539: u64 = v47537 as u64;
    let mut v47540: u32 = (v47538 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v47541: u32 = ((v47538 as u64) << 1 as u64)
        as u32;
    let mut v47542: u32 = (v47541 as u64
        & 500 as u64 as u64) as u32;
    let mut v47543: u32 = (v47540 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v47544: u32 = (v47543 as u64).wrapping_add(v47542 as u64)
        as u32;
    let mut v47545: u64 = v47544 as u64;
    let mut v47546: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47547: u32 = (v47534 as u64 ^ v47521 as u64) as u32;
    let mut v47548: u32 = (v47547 as u64
        ^ 2724496896 as u64 as u64) as u32;
    let mut v47549: u64 = v47539 << 2 as u64;
    let mut v47550: u64 = v47549.wrapping_add(v47546);
    profile_write((*s).ctx, v47550, 4 as u64, v47545);
    let mut v47552: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v47553: u32 = v47552 as u32;
    let mut v47554: u32 = (v47548 as u64 & v47553 as u64) as u32;
    let mut v47555: u32 = ((v47554 as u64) << 1 as u64)
        as u32;
    let mut v47556: u32 = (v47555 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v47557: u32 = (v47554 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v47558: u32 = (v47557 as u64).wrapping_sub(v47556 as u64)
        as u32;
    let mut v47559: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v47560: u32 = v47559 as u32;
    let mut v47561: u32 = (v47548 as u64 & v47560 as u64) as u32;
    let mut v47562: u32 = ((v47561 as u64) << 1 as u64)
        as u32;
    let mut v47563: u32 = (v47562 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v47564: u32 = (v47561 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v47565: u32 = (v47564 as u64).wrapping_sub(v47563 as u64)
        as u32;
    let mut v47566: u32 = (v47558 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v47567: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v47568: u32 = v47567 as u32;
    let mut v47569: u32 = (v47568 as u64
        & 31 as u64 as u64) as u32;
    let mut v47570: u32 = ((v47566 as u64) << v47569) as u32;
    let mut v47571: u32 = ((v47570 as u64) << 1 as u64)
        as u32;
    let mut v47572: u32 = (v47571 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v47573: u32 = (v47565 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v47574: u32 = (v47570 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v47575: u32 = (v47574 as u64).wrapping_sub(v47572 as u64)
        as u32;
    let mut v47576: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v47577: u32 = v47576 as u32;
    let mut v47578: u32 = (v47577 as u64
        & 31 as u64 as u64) as u32;
    let mut v47579: u32 = (v47573 as u64 >> v47578) as u32;
    let mut v47580: u32 = ((v47579 as u64) << 1 as u64)
        as u32;
    let mut v47581: u32 = (v47580 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v47582: u32 = (v47579 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v47583: u32 = (v47582 as u64).wrapping_sub(v47581 as u64)
        as u32;
    let mut v47584: u32 = (v47583 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v47585: u32 = (v47575 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v47586: u32 = (v47585 as u64 | v47584 as u64) as u32;
    let mut v47587: u32 = ((v47586 as u64) << 1 as u64)
        as u32;
    let mut v47588: u32 = (v47587 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v47589: u32 = (v47586 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v47590: u32 = (v47589 as u64).wrapping_sub(v47588 as u64)
        as u32;
    let mut v47591: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v47592: u64 = v47591 ^ (*s).v14059;
    let mut v47593: u32 = v47592 as u32;
    let mut v47594: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47595: u64 = v47549.wrapping_add(v47594);
    let mut v47596: u64 = profile_read((*s).ctx, v47595, 1 as u64);
    let mut v47597: u32 = (v47590 as u64 ^ v47593 as u64) as u32;
    let mut v47598: u32 = (v47597 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v47599: u64 = v47598 as u64;
    let mut v47600: u64 = v47596 << 2 as u64;
    let mut v47601: u64 = v47600 & 1020 as u64 as u64;
    let mut v47602: u64 = v47601.wrapping_add(v47594);
    profile_write((*s).ctx, v47602, 4 as u64, v47599);
    let mut v47604: u64 = (*s)
        .v14058
        .wrapping_add(116 as u64 as u64);
    let mut v47605: u64 = profile_read((*s).ctx, v47604, 4 as u64);
    let mut v47606: u64 = v47605 ^ (*s).v14157;
    let mut v47607: u32 = v47606 as u32;
    let mut v47608: u32 = (v47607 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v47609: u64 = v47608 as u64;
    let mut v47610: u64 = v47469
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v47610);
    let mut v47612: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v47613: u32 = (v47475 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v47614: u64 = v47549.wrapping_add(v47612);
    profile_write((*s).ctx, v47614, 4 as u64, v47609);
    let mut v47616: u64 = v47613 as i32 as u64;
    let mut v47617: u64 = v47616 << 2 as u64;
    let mut v47618: u64 = v47617.wrapping_add((*s).v61);
    let mut v47619: u64 = profile_read((*s).ctx, v47618, 4 as u64);
    let mut v47620: u64 = v47619
        & 4294967295 as u64 as u64;
    let mut v47621: u8 = ((v47620 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v47621 != 0 {
        return 240 as u32
    } else {
        (*s).v68 = 207730 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_240(mut s: *mut forward_state) -> u32 {
    let mut v47623: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v47624: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v47625: u32 = v47624 as u32;
    let mut v47626: u32 = (v47625 as u64
        & 220 as u64 as u64) as u32;
    let mut v47627: u32 = ((v47625 as u64) << 1 as u64)
        as u32;
    let mut v47628: u32 = (v47627 as u64
        & 24 as u64 as u64) as u32;
    let mut v47629: u32 = v47623 as u32;
    let mut v47630: u32 = (v47629 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v47631: u32 = (v47626 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v47632: u32 = (v47631 as u64).wrapping_sub(v47628 as u64)
        as u32;
    let mut v47633: u64 = v47630 as i32 as u64;
    let mut v47634: u32 = (v47632 as u64 >> 1 as u64)
        as u32;
    let mut v47635: u32 = (v47634 as u64
        & 126 as u64 as u64) as u32;
    let mut v47636: u32 = (v47635 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v47637: u32 = ((v47636 as u64) << 1 as u64)
        as u32;
    let mut v47638: u32 = (v47637 as u64
        & 96 as u64 as u64) as u32;
    let mut v47639: u32 = (v47636 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v47640: u32 = (v47639 as u64).wrapping_sub(v47638 as u64)
        as u32;
    let mut v47641: u32 = (v47640 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v47642: u32 = ((v47641 as u64) << 1 as u64)
        as u32;
    let mut v47643: u32 = (v47642 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v47644: u32 = (v47641 as u64).wrapping_sub(v47643 as u64)
        as u32;
    let mut v47645: u32 = (v47644 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v47646: u32 = (v47645 as u64
        ^ 428247217 as u64 as u64) as u32;
    let mut v47647: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v47648: u32 = v47647 as u32;
    let mut v47649: u32 = (v47646 as u64 & v47648 as u64) as u32;
    let mut v47650: u32 = ((v47649 as u64) << 1 as u64)
        as u32;
    let mut v47651: u32 = (v47650 as u64
        & 206 as u64 as u64) as u32;
    let mut v47652: u32 = (v47649 as u64).wrapping_sub(v47651 as u64)
        as u32;
    let mut v47653: u8 = v47652 as u8;
    let mut v47654: u8 = (v47653 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v47655: u8 = (v47654 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v47656: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v47657: u8 = v47656 as u8;
    let mut v47658: u8 = (v47657 as u64
        & 31 as u64 as u64) as u8;
    let mut v47659: u8 = (v47655 as u64 >> v47658 as i32)
        as u8;
    let mut v47660: u64 = v47633 << 3 as u64;
    let mut v47661: u64 = v47660.wrapping_add((*s).v84);
    let mut v47662: u64 = profile_read((*s).ctx, v47661, 8 as u64);
    let mut v47663: u8 = ((v47659 as u64) << 1 as u64)
        as u8;
    let mut v47664: u8 = v47645 as u8;
    let mut v47665: u8 = (v47664 as u64
        ^ 177 as u64 as u64) as u8;
    let mut v47666: u8 = (v47663 as u64
        & 20 as u64 as u64) as u8;
    let mut v47667: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v47668: u8 = v47667 as u8;
    let mut v47669: u8 = (v47668 as u64
        & 31 as u64 as u64) as u8;
    let mut v47670: u8 = ((v47665 as u64) << v47669 as i32)
        as u8;
    let mut v47671: u8 = ((v47670 as u64) << 1 as u64)
        as u8;
    let mut v47672: u8 = (v47671 as u64
        & 100 as u64 as u64) as u8;
    let mut v47673: u64 = v47662
        .wrapping_add(18446744072017982934 as u64 as u64);
    let mut v47674: u64 = profile_read((*s).ctx, v47673, 4 as u64);
    let mut v47675: u32 = v47674 as u32;
    let mut v47676: u32 = (v47675 as u64
        ^ 2885863535 as u64 as u64) as u32;
    let mut v47677: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v47678: u32 = v47677 as u32;
    let mut v47679: u32 = (v47676 as u64 & v47678 as u64) as u32;
    let mut v47680: u32 = ((v47679 as u64) << 1 as u64)
        as u32;
    let mut v47681: u32 = (v47680 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v47682: u32 = (v47679 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v47683: u32 = (v47682 as u64).wrapping_sub(v47681 as u64)
        as u32;
    let mut v47684: u8 = (v47659 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v47685: u8 = (v47684 as u64).wrapping_sub(v47666 as u64)
        as u8;
    let mut v47686: u8 = (v47670 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v47687: u8 = (v47686 as u64).wrapping_sub(v47672 as u64)
        as u8;
    let mut v47688: u32 = (v47683 as u64 >> 1 as u64)
        as u32;
    let mut v47689: u8 = (v47687 as u64 ^ v47685 as u64) as u8;
    let mut v47690: u8 = (v47689 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v47691: u8 = (v47690 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v47692: u32 = v47691 as u32;
    let mut v47693: u64 = v47691 as u64;
    let mut v47694: u32 = (v47692 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v47695: u32 = ((v47692 as u64) << 1 as u64)
        as u32;
    let mut v47696: u32 = (v47695 as u64
        & 500 as u64 as u64) as u32;
    let mut v47697: u32 = (v47694 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v47698: u32 = (v47697 as u64).wrapping_add(v47696 as u64)
        as u32;
    let mut v47699: u64 = v47698 as u64;
    let mut v47700: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47701: u32 = (v47688 as u64 ^ v47675 as u64) as u32;
    let mut v47702: u32 = (v47701 as u64
        ^ 2724496903 as u64 as u64) as u32;
    let mut v47703: u64 = v47693 << 2 as u64;
    let mut v47704: u64 = v47703.wrapping_add(v47700);
    profile_write((*s).ctx, v47704, 4 as u64, v47699);
    let mut v47706: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v47707: u32 = v47706 as u32;
    let mut v47708: u32 = (v47702 as u64 & v47707 as u64) as u32;
    let mut v47709: u32 = ((v47708 as u64) << 1 as u64)
        as u32;
    let mut v47710: u32 = (v47709 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v47711: u32 = (v47708 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v47712: u32 = (v47711 as u64).wrapping_sub(v47710 as u64)
        as u32;
    let mut v47713: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v47714: u32 = v47713 as u32;
    let mut v47715: u32 = (v47702 as u64 & v47714 as u64) as u32;
    let mut v47716: u32 = ((v47715 as u64) << 1 as u64)
        as u32;
    let mut v47717: u32 = (v47716 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v47718: u32 = (v47715 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v47719: u32 = (v47718 as u64).wrapping_sub(v47717 as u64)
        as u32;
    let mut v47720: u32 = (v47712 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v47721: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v47722: u32 = v47721 as u32;
    let mut v47723: u32 = (v47722 as u64
        & 31 as u64 as u64) as u32;
    let mut v47724: u32 = ((v47720 as u64) << v47723) as u32;
    let mut v47725: u32 = ((v47724 as u64) << 1 as u64)
        as u32;
    let mut v47726: u32 = (v47725 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v47727: u32 = (v47719 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v47728: u32 = (v47724 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v47729: u32 = (v47728 as u64).wrapping_sub(v47726 as u64)
        as u32;
    let mut v47730: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v47731: u32 = v47730 as u32;
    let mut v47732: u32 = (v47731 as u64
        & 31 as u64 as u64) as u32;
    let mut v47733: u32 = (v47727 as u64 >> v47732) as u32;
    let mut v47734: u32 = ((v47733 as u64) << 1 as u64)
        as u32;
    let mut v47735: u32 = (v47734 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v47736: u32 = (v47733 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v47737: u32 = (v47736 as u64).wrapping_sub(v47735 as u64)
        as u32;
    let mut v47738: u32 = (v47737 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v47739: u32 = (v47729 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v47740: u32 = (v47739 as u64 | v47738 as u64) as u32;
    let mut v47741: u32 = ((v47740 as u64) << 1 as u64)
        as u32;
    let mut v47742: u32 = (v47741 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v47743: u32 = (v47740 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v47744: u32 = (v47743 as u64).wrapping_sub(v47742 as u64)
        as u32;
    let mut v47745: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v47746: u64 = v47745 ^ (*s).v14059;
    let mut v47747: u32 = v47746 as u32;
    let mut v47748: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47749: u64 = v47703.wrapping_add(v47748);
    let mut v47750: u64 = profile_read((*s).ctx, v47749, 1 as u64);
    let mut v47751: u32 = (v47744 as u64 ^ v47747 as u64) as u32;
    let mut v47752: u32 = (v47751 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v47753: u64 = v47752 as u64;
    let mut v47754: u64 = v47750 << 2 as u64;
    let mut v47755: u64 = v47754 & 1020 as u64 as u64;
    let mut v47756: u64 = v47755.wrapping_add(v47748);
    profile_write((*s).ctx, v47756, 4 as u64, v47753);
    let mut v47758: u64 = (*s)
        .v14058
        .wrapping_add(104 as u64 as u64);
    let mut v47759: u64 = profile_read((*s).ctx, v47758, 4 as u64);
    let mut v47760: u64 = v47759 ^ (*s).v14157;
    let mut v47761: u32 = v47760 as u32;
    let mut v47762: u32 = (v47761 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v47763: u64 = v47762 as u64;
    let mut v47764: u64 = v47623
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v47764);
    let mut v47766: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v47767: u32 = (v47629 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v47768: u64 = v47703.wrapping_add(v47766);
    profile_write((*s).ctx, v47768, 4 as u64, v47763);
    let mut v47770: u64 = v47767 as i32 as u64;
    let mut v47771: u64 = v47770 << 2 as u64;
    let mut v47772: u64 = v47771.wrapping_add((*s).v61);
    let mut v47773: u64 = profile_read((*s).ctx, v47772, 4 as u64);
    let mut v47774: u64 = v47773
        & 4294967295 as u64 as u64;
    let mut v47775: u8 = ((v47774 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v47775 != 0 {
        return 241 as u32
    } else {
        (*s).v68 = 207882 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_241(mut s: *mut forward_state) -> u32 {
    let mut v47777: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v47778: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v47779: u32 = v47778 as u32;
    let mut v47780: u32 = (v47779 as u64
        & 221 as u64 as u64) as u32;
    let mut v47781: u32 = ((v47779 as u64) << 1 as u64)
        as u32;
    let mut v47782: u32 = (v47781 as u64
        & 26 as u64 as u64) as u32;
    let mut v47783: u32 = v47777 as u32;
    let mut v47784: u32 = (v47783 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v47785: u32 = (v47780 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v47786: u32 = (v47785 as u64).wrapping_sub(v47782 as u64)
        as u32;
    let mut v47787: u64 = v47784 as i32 as u64;
    let mut v47788: u32 = (v47786 as u64 >> 1 as u64)
        as u32;
    let mut v47789: u32 = (v47788 as u64
        & 127 as u64 as u64) as u32;
    let mut v47790: u32 = (v47789 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v47791: u32 = ((v47790 as u64) << 1 as u64)
        as u32;
    let mut v47792: u32 = (v47791 as u64
        & 96 as u64 as u64) as u32;
    let mut v47793: u32 = (v47790 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v47794: u32 = (v47793 as u64).wrapping_sub(v47792 as u64)
        as u32;
    let mut v47795: u32 = (v47794 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v47796: u32 = ((v47795 as u64) << 1 as u64)
        as u32;
    let mut v47797: u32 = (v47796 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v47798: u32 = (v47795 as u64).wrapping_sub(v47797 as u64)
        as u32;
    let mut v47799: u32 = (v47798 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v47800: u32 = (v47799 as u64
        ^ 428247216 as u64 as u64) as u32;
    let mut v47801: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v47802: u32 = v47801 as u32;
    let mut v47803: u32 = (v47800 as u64 & v47802 as u64) as u32;
    let mut v47804: u32 = ((v47803 as u64) << 1 as u64)
        as u32;
    let mut v47805: u32 = (v47804 as u64
        & 206 as u64 as u64) as u32;
    let mut v47806: u32 = (v47803 as u64).wrapping_sub(v47805 as u64)
        as u32;
    let mut v47807: u8 = v47806 as u8;
    let mut v47808: u8 = (v47807 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v47809: u8 = (v47808 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v47810: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v47811: u8 = v47810 as u8;
    let mut v47812: u8 = (v47811 as u64
        & 31 as u64 as u64) as u8;
    let mut v47813: u8 = (v47809 as u64 >> v47812 as i32)
        as u8;
    let mut v47814: u64 = v47787 << 3 as u64;
    let mut v47815: u64 = v47814.wrapping_add((*s).v84);
    let mut v47816: u64 = profile_read((*s).ctx, v47815, 8 as u64);
    let mut v47817: u8 = ((v47813 as u64) << 1 as u64)
        as u8;
    let mut v47818: u8 = v47799 as u8;
    let mut v47819: u8 = (v47818 as u64
        ^ 176 as u64 as u64) as u8;
    let mut v47820: u8 = (v47817 as u64
        & 20 as u64 as u64) as u8;
    let mut v47821: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v47822: u8 = v47821 as u8;
    let mut v47823: u8 = (v47822 as u64
        & 31 as u64 as u64) as u8;
    let mut v47824: u8 = ((v47819 as u64) << v47823 as i32)
        as u8;
    let mut v47825: u8 = ((v47824 as u64) << 1 as u64)
        as u8;
    let mut v47826: u8 = (v47825 as u64
        & 100 as u64 as u64) as u8;
    let mut v47827: u64 = v47816
        .wrapping_add(18446744072017982930 as u64 as u64);
    let mut v47828: u64 = profile_read((*s).ctx, v47827, 4 as u64);
    let mut v47829: u32 = v47828 as u32;
    let mut v47830: u32 = (v47829 as u64
        ^ 2885863534 as u64 as u64) as u32;
    let mut v47831: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v47832: u32 = v47831 as u32;
    let mut v47833: u32 = (v47830 as u64 & v47832 as u64) as u32;
    let mut v47834: u32 = ((v47833 as u64) << 1 as u64)
        as u32;
    let mut v47835: u32 = (v47834 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v47836: u32 = (v47833 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v47837: u32 = (v47836 as u64).wrapping_sub(v47835 as u64)
        as u32;
    let mut v47838: u8 = (v47813 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v47839: u8 = (v47838 as u64).wrapping_sub(v47820 as u64)
        as u8;
    let mut v47840: u8 = (v47824 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v47841: u8 = (v47840 as u64).wrapping_sub(v47826 as u64)
        as u8;
    let mut v47842: u32 = (v47837 as u64 >> 1 as u64)
        as u32;
    let mut v47843: u8 = (v47841 as u64 ^ v47839 as u64) as u8;
    let mut v47844: u8 = (v47843 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v47845: u8 = (v47844 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v47846: u32 = v47845 as u32;
    let mut v47847: u64 = v47845 as u64;
    let mut v47848: u32 = (v47846 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v47849: u32 = ((v47846 as u64) << 1 as u64)
        as u32;
    let mut v47850: u32 = (v47849 as u64
        & 500 as u64 as u64) as u32;
    let mut v47851: u32 = (v47848 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v47852: u32 = (v47851 as u64).wrapping_add(v47850 as u64)
        as u32;
    let mut v47853: u64 = v47852 as u64;
    let mut v47854: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47855: u32 = (v47842 as u64 ^ v47829 as u64) as u32;
    let mut v47856: u32 = (v47855 as u64
        ^ 2724496902 as u64 as u64) as u32;
    let mut v47857: u64 = v47847 << 2 as u64;
    let mut v47858: u64 = v47857.wrapping_add(v47854);
    profile_write((*s).ctx, v47858, 4 as u64, v47853);
    let mut v47860: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v47861: u32 = v47860 as u32;
    let mut v47862: u32 = (v47856 as u64 & v47861 as u64) as u32;
    let mut v47863: u32 = ((v47862 as u64) << 1 as u64)
        as u32;
    let mut v47864: u32 = (v47863 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v47865: u32 = (v47862 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v47866: u32 = (v47865 as u64).wrapping_sub(v47864 as u64)
        as u32;
    let mut v47867: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v47868: u32 = v47867 as u32;
    let mut v47869: u32 = (v47856 as u64 & v47868 as u64) as u32;
    let mut v47870: u32 = ((v47869 as u64) << 1 as u64)
        as u32;
    let mut v47871: u32 = (v47870 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v47872: u32 = (v47869 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v47873: u32 = (v47872 as u64).wrapping_sub(v47871 as u64)
        as u32;
    let mut v47874: u32 = (v47866 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v47875: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v47876: u32 = v47875 as u32;
    let mut v47877: u32 = (v47876 as u64
        & 31 as u64 as u64) as u32;
    let mut v47878: u32 = ((v47874 as u64) << v47877) as u32;
    let mut v47879: u32 = ((v47878 as u64) << 1 as u64)
        as u32;
    let mut v47880: u32 = (v47879 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v47881: u32 = (v47873 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v47882: u32 = (v47878 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v47883: u32 = (v47882 as u64).wrapping_sub(v47880 as u64)
        as u32;
    let mut v47884: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v47885: u32 = v47884 as u32;
    let mut v47886: u32 = (v47885 as u64
        & 31 as u64 as u64) as u32;
    let mut v47887: u32 = (v47881 as u64 >> v47886) as u32;
    let mut v47888: u32 = ((v47887 as u64) << 1 as u64)
        as u32;
    let mut v47889: u32 = (v47888 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v47890: u32 = (v47887 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v47891: u32 = (v47890 as u64).wrapping_sub(v47889 as u64)
        as u32;
    let mut v47892: u32 = (v47891 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v47893: u32 = (v47883 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v47894: u32 = (v47893 as u64 | v47892 as u64) as u32;
    let mut v47895: u32 = ((v47894 as u64) << 1 as u64)
        as u32;
    let mut v47896: u32 = (v47895 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v47897: u32 = (v47894 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v47898: u32 = (v47897 as u64).wrapping_sub(v47896 as u64)
        as u32;
    let mut v47899: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v47900: u64 = v47899 ^ (*s).v14059;
    let mut v47901: u32 = v47900 as u32;
    let mut v47902: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v47903: u64 = v47857.wrapping_add(v47902);
    let mut v47904: u64 = profile_read((*s).ctx, v47903, 1 as u64);
    let mut v47905: u32 = (v47898 as u64 ^ v47901 as u64) as u32;
    let mut v47906: u32 = (v47905 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v47907: u64 = v47906 as u64;
    let mut v47908: u64 = v47904 << 2 as u64;
    let mut v47909: u64 = v47908 & 1020 as u64 as u64;
    let mut v47910: u64 = v47909.wrapping_add(v47902);
    profile_write((*s).ctx, v47910, 4 as u64, v47907);
    let mut v47912: u64 = (*s)
        .v14058
        .wrapping_add(108 as u64 as u64);
    let mut v47913: u64 = profile_read((*s).ctx, v47912, 4 as u64);
    let mut v47914: u64 = v47913 ^ (*s).v14157;
    let mut v47915: u32 = v47914 as u32;
    let mut v47916: u32 = (v47915 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v47917: u64 = v47916 as u64;
    let mut v47918: u64 = v47777
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v47918);
    let mut v47920: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v47921: u32 = (v47783 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v47922: u64 = v47857.wrapping_add(v47920);
    profile_write((*s).ctx, v47922, 4 as u64, v47917);
    let mut v47924: u64 = v47921 as i32 as u64;
    let mut v47925: u64 = v47924 << 2 as u64;
    let mut v47926: u64 = v47925.wrapping_add((*s).v61);
    let mut v47927: u64 = profile_read((*s).ctx, v47926, 4 as u64);
    let mut v47928: u64 = v47927
        & 4294967295 as u64 as u64;
    let mut v47929: u8 = ((v47928 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v47929 != 0 {
        return 242 as u32
    } else {
        (*s).v68 = 208034 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_242(mut s: *mut forward_state) -> u32 {
    let mut v47931: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v47932: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v47933: u32 = v47932 as u32;
    let mut v47934: u32 = (v47933 as u64
        & 222 as u64 as u64) as u32;
    let mut v47935: u32 = ((v47933 as u64) << 1 as u64)
        as u32;
    let mut v47936: u32 = (v47935 as u64
        & 24 as u64 as u64) as u32;
    let mut v47937: u32 = v47931 as u32;
    let mut v47938: u32 = (v47937 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v47939: u32 = (v47934 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v47940: u32 = (v47939 as u64).wrapping_sub(v47936 as u64)
        as u32;
    let mut v47941: u64 = v47938 as i32 as u64;
    let mut v47942: u32 = (v47940 as u64 >> 1 as u64)
        as u32;
    let mut v47943: u32 = (v47942 as u64
        & 127 as u64 as u64) as u32;
    let mut v47944: u32 = (v47943 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v47945: u32 = ((v47944 as u64) << 1 as u64)
        as u32;
    let mut v47946: u32 = (v47945 as u64
        & 96 as u64 as u64) as u32;
    let mut v47947: u32 = (v47944 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v47948: u32 = (v47947 as u64).wrapping_sub(v47946 as u64)
        as u32;
    let mut v47949: u32 = (v47948 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v47950: u32 = ((v47949 as u64) << 1 as u64)
        as u32;
    let mut v47951: u32 = (v47950 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v47952: u32 = (v47949 as u64).wrapping_sub(v47951 as u64)
        as u32;
    let mut v47953: u32 = (v47952 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v47954: u32 = (v47953 as u64
        ^ 428247219 as u64 as u64) as u32;
    let mut v47955: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v47956: u32 = v47955 as u32;
    let mut v47957: u32 = (v47954 as u64 & v47956 as u64) as u32;
    let mut v47958: u32 = ((v47957 as u64) << 1 as u64)
        as u32;
    let mut v47959: u32 = (v47958 as u64
        & 206 as u64 as u64) as u32;
    let mut v47960: u32 = (v47957 as u64).wrapping_sub(v47959 as u64)
        as u32;
    let mut v47961: u8 = v47960 as u8;
    let mut v47962: u8 = (v47961 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v47963: u8 = (v47962 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v47964: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v47965: u8 = v47964 as u8;
    let mut v47966: u8 = (v47965 as u64
        & 31 as u64 as u64) as u8;
    let mut v47967: u8 = (v47963 as u64 >> v47966 as i32)
        as u8;
    let mut v47968: u64 = v47941 << 3 as u64;
    let mut v47969: u64 = v47968.wrapping_add((*s).v84);
    let mut v47970: u64 = profile_read((*s).ctx, v47969, 8 as u64);
    let mut v47971: u8 = ((v47967 as u64) << 1 as u64)
        as u8;
    let mut v47972: u8 = v47953 as u8;
    let mut v47973: u8 = (v47972 as u64
        ^ 179 as u64 as u64) as u8;
    let mut v47974: u8 = (v47971 as u64
        & 20 as u64 as u64) as u8;
    let mut v47975: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v47976: u8 = v47975 as u8;
    let mut v47977: u8 = (v47976 as u64
        & 31 as u64 as u64) as u8;
    let mut v47978: u8 = ((v47973 as u64) << v47977 as i32)
        as u8;
    let mut v47979: u8 = ((v47978 as u64) << 1 as u64)
        as u8;
    let mut v47980: u8 = (v47979 as u64
        & 100 as u64 as u64) as u8;
    let mut v47981: u64 = v47970
        .wrapping_add(18446744072017982926 as u64 as u64);
    let mut v47982: u64 = profile_read((*s).ctx, v47981, 4 as u64);
    let mut v47983: u32 = v47982 as u32;
    let mut v47984: u32 = (v47983 as u64
        ^ 2885863533 as u64 as u64) as u32;
    let mut v47985: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v47986: u32 = v47985 as u32;
    let mut v47987: u32 = (v47984 as u64 & v47986 as u64) as u32;
    let mut v47988: u32 = ((v47987 as u64) << 1 as u64)
        as u32;
    let mut v47989: u32 = (v47988 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v47990: u32 = (v47987 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v47991: u32 = (v47990 as u64).wrapping_sub(v47989 as u64)
        as u32;
    let mut v47992: u8 = (v47967 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v47993: u8 = (v47992 as u64).wrapping_sub(v47974 as u64)
        as u8;
    let mut v47994: u8 = (v47978 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v47995: u8 = (v47994 as u64).wrapping_sub(v47980 as u64)
        as u8;
    let mut v47996: u32 = (v47991 as u64 >> 1 as u64)
        as u32;
    let mut v47997: u8 = (v47995 as u64 ^ v47993 as u64) as u8;
    let mut v47998: u8 = (v47997 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v47999: u8 = (v47998 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v48000: u32 = v47999 as u32;
    let mut v48001: u64 = v47999 as u64;
    let mut v48002: u32 = (v48000 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v48003: u32 = ((v48000 as u64) << 1 as u64)
        as u32;
    let mut v48004: u32 = (v48003 as u64
        & 500 as u64 as u64) as u32;
    let mut v48005: u32 = (v48002 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v48006: u32 = (v48005 as u64).wrapping_add(v48004 as u64)
        as u32;
    let mut v48007: u64 = v48006 as u64;
    let mut v48008: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48009: u32 = (v47996 as u64 ^ v47983 as u64) as u32;
    let mut v48010: u32 = (v48009 as u64
        ^ 2724496901 as u64 as u64) as u32;
    let mut v48011: u64 = v48001 << 2 as u64;
    let mut v48012: u64 = v48011.wrapping_add(v48008);
    profile_write((*s).ctx, v48012, 4 as u64, v48007);
    let mut v48014: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v48015: u32 = v48014 as u32;
    let mut v48016: u32 = (v48010 as u64 & v48015 as u64) as u32;
    let mut v48017: u32 = ((v48016 as u64) << 1 as u64)
        as u32;
    let mut v48018: u32 = (v48017 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v48019: u32 = (v48016 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v48020: u32 = (v48019 as u64).wrapping_sub(v48018 as u64)
        as u32;
    let mut v48021: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v48022: u32 = v48021 as u32;
    let mut v48023: u32 = (v48010 as u64 & v48022 as u64) as u32;
    let mut v48024: u32 = ((v48023 as u64) << 1 as u64)
        as u32;
    let mut v48025: u32 = (v48024 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v48026: u32 = (v48023 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v48027: u32 = (v48026 as u64).wrapping_sub(v48025 as u64)
        as u32;
    let mut v48028: u32 = (v48020 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v48029: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v48030: u32 = v48029 as u32;
    let mut v48031: u32 = (v48030 as u64
        & 31 as u64 as u64) as u32;
    let mut v48032: u32 = ((v48028 as u64) << v48031) as u32;
    let mut v48033: u32 = ((v48032 as u64) << 1 as u64)
        as u32;
    let mut v48034: u32 = (v48033 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v48035: u32 = (v48027 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v48036: u32 = (v48032 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v48037: u32 = (v48036 as u64).wrapping_sub(v48034 as u64)
        as u32;
    let mut v48038: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v48039: u32 = v48038 as u32;
    let mut v48040: u32 = (v48039 as u64
        & 31 as u64 as u64) as u32;
    let mut v48041: u32 = (v48035 as u64 >> v48040) as u32;
    let mut v48042: u32 = ((v48041 as u64) << 1 as u64)
        as u32;
    let mut v48043: u32 = (v48042 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v48044: u32 = (v48041 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v48045: u32 = (v48044 as u64).wrapping_sub(v48043 as u64)
        as u32;
    let mut v48046: u32 = (v48045 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v48047: u32 = (v48037 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v48048: u32 = (v48047 as u64 | v48046 as u64) as u32;
    let mut v48049: u32 = ((v48048 as u64) << 1 as u64)
        as u32;
    let mut v48050: u32 = (v48049 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v48051: u32 = (v48048 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v48052: u32 = (v48051 as u64).wrapping_sub(v48050 as u64)
        as u32;
    let mut v48053: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v48054: u64 = v48053 ^ (*s).v14059;
    let mut v48055: u32 = v48054 as u32;
    let mut v48056: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48057: u64 = v48011.wrapping_add(v48056);
    let mut v48058: u64 = profile_read((*s).ctx, v48057, 1 as u64);
    let mut v48059: u32 = (v48052 as u64 ^ v48055 as u64) as u32;
    let mut v48060: u32 = (v48059 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v48061: u64 = v48060 as u64;
    let mut v48062: u64 = v48058 << 2 as u64;
    let mut v48063: u64 = v48062 & 1020 as u64 as u64;
    let mut v48064: u64 = v48063.wrapping_add(v48056);
    profile_write((*s).ctx, v48064, 4 as u64, v48061);
    let mut v48066: u64 = (*s)
        .v14058
        .wrapping_add(96 as u64 as u64);
    let mut v48067: u64 = profile_read((*s).ctx, v48066, 4 as u64);
    let mut v48068: u64 = v48067 ^ (*s).v14157;
    let mut v48069: u32 = v48068 as u32;
    let mut v48070: u32 = (v48069 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v48071: u64 = v48070 as u64;
    let mut v48072: u64 = v47931
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v48072);
    let mut v48074: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v48075: u32 = (v47937 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v48076: u64 = v48011.wrapping_add(v48074);
    profile_write((*s).ctx, v48076, 4 as u64, v48071);
    let mut v48078: u64 = v48075 as i32 as u64;
    let mut v48079: u64 = v48078 << 2 as u64;
    let mut v48080: u64 = v48079.wrapping_add((*s).v61);
    let mut v48081: u64 = profile_read((*s).ctx, v48080, 4 as u64);
    let mut v48082: u64 = v48081
        & 4294967295 as u64 as u64;
    let mut v48083: u8 = ((v48082 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v48083 != 0 {
        return 243 as u32
    } else {
        (*s).v68 = 208186 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_243(mut s: *mut forward_state) -> u32 {
    let mut v48085: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v48086: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v48087: u32 = v48086 as u32;
    let mut v48088: u32 = (v48087 as u64
        & 223 as u64 as u64) as u32;
    let mut v48089: u32 = ((v48087 as u64) << 1 as u64)
        as u32;
    let mut v48090: u32 = (v48089 as u64
        & 26 as u64 as u64) as u32;
    let mut v48091: u32 = v48085 as u32;
    let mut v48092: u32 = (v48091 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v48093: u32 = (v48088 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v48094: u32 = (v48093 as u64).wrapping_sub(v48090 as u64)
        as u32;
    let mut v48095: u64 = v48092 as i32 as u64;
    let mut v48096: u32 = (v48094 as u64 >> 1 as u64)
        as u32;
    let mut v48097: u32 = (v48096 as u64
        & 127 as u64 as u64) as u32;
    let mut v48098: u32 = (v48097 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v48099: u32 = ((v48098 as u64) << 1 as u64)
        as u32;
    let mut v48100: u32 = (v48099 as u64
        & 96 as u64 as u64) as u32;
    let mut v48101: u32 = (v48098 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v48102: u32 = (v48101 as u64).wrapping_sub(v48100 as u64)
        as u32;
    let mut v48103: u32 = (v48102 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v48104: u32 = ((v48103 as u64) << 1 as u64)
        as u32;
    let mut v48105: u32 = (v48104 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v48106: u32 = (v48103 as u64).wrapping_sub(v48105 as u64)
        as u32;
    let mut v48107: u32 = (v48106 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v48108: u32 = (v48107 as u64
        ^ 428247218 as u64 as u64) as u32;
    let mut v48109: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v48110: u32 = v48109 as u32;
    let mut v48111: u32 = (v48108 as u64 & v48110 as u64) as u32;
    let mut v48112: u32 = ((v48111 as u64) << 1 as u64)
        as u32;
    let mut v48113: u32 = (v48112 as u64
        & 206 as u64 as u64) as u32;
    let mut v48114: u32 = (v48111 as u64).wrapping_sub(v48113 as u64)
        as u32;
    let mut v48115: u8 = v48114 as u8;
    let mut v48116: u8 = (v48115 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v48117: u8 = (v48116 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v48118: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v48119: u8 = v48118 as u8;
    let mut v48120: u8 = (v48119 as u64
        & 31 as u64 as u64) as u8;
    let mut v48121: u8 = (v48117 as u64 >> v48120 as i32)
        as u8;
    let mut v48122: u64 = v48095 << 3 as u64;
    let mut v48123: u64 = v48122.wrapping_add((*s).v84);
    let mut v48124: u64 = profile_read((*s).ctx, v48123, 8 as u64);
    let mut v48125: u8 = ((v48121 as u64) << 1 as u64)
        as u8;
    let mut v48126: u8 = v48107 as u8;
    let mut v48127: u8 = (v48126 as u64
        ^ 178 as u64 as u64) as u8;
    let mut v48128: u8 = (v48125 as u64
        & 20 as u64 as u64) as u8;
    let mut v48129: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v48130: u8 = v48129 as u8;
    let mut v48131: u8 = (v48130 as u64
        & 31 as u64 as u64) as u8;
    let mut v48132: u8 = ((v48127 as u64) << v48131 as i32)
        as u8;
    let mut v48133: u8 = ((v48132 as u64) << 1 as u64)
        as u8;
    let mut v48134: u8 = (v48133 as u64
        & 100 as u64 as u64) as u8;
    let mut v48135: u64 = v48124
        .wrapping_add(18446744072017982922 as u64 as u64);
    let mut v48136: u64 = profile_read((*s).ctx, v48135, 4 as u64);
    let mut v48137: u32 = v48136 as u32;
    let mut v48138: u32 = (v48137 as u64
        ^ 2885863532 as u64 as u64) as u32;
    let mut v48139: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v48140: u32 = v48139 as u32;
    let mut v48141: u32 = (v48138 as u64 & v48140 as u64) as u32;
    let mut v48142: u32 = ((v48141 as u64) << 1 as u64)
        as u32;
    let mut v48143: u32 = (v48142 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v48144: u32 = (v48141 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v48145: u32 = (v48144 as u64).wrapping_sub(v48143 as u64)
        as u32;
    let mut v48146: u8 = (v48121 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v48147: u8 = (v48146 as u64).wrapping_sub(v48128 as u64)
        as u8;
    let mut v48148: u8 = (v48132 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v48149: u8 = (v48148 as u64).wrapping_sub(v48134 as u64)
        as u8;
    let mut v48150: u32 = (v48145 as u64 >> 1 as u64)
        as u32;
    let mut v48151: u8 = (v48149 as u64 ^ v48147 as u64) as u8;
    let mut v48152: u8 = (v48151 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v48153: u8 = (v48152 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v48154: u32 = v48153 as u32;
    let mut v48155: u64 = v48153 as u64;
    let mut v48156: u32 = (v48154 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v48157: u32 = ((v48154 as u64) << 1 as u64)
        as u32;
    let mut v48158: u32 = (v48157 as u64
        & 500 as u64 as u64) as u32;
    let mut v48159: u32 = (v48156 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v48160: u32 = (v48159 as u64).wrapping_add(v48158 as u64)
        as u32;
    let mut v48161: u64 = v48160 as u64;
    let mut v48162: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48163: u32 = (v48150 as u64 ^ v48137 as u64) as u32;
    let mut v48164: u32 = (v48163 as u64
        ^ 2724496900 as u64 as u64) as u32;
    let mut v48165: u64 = v48155 << 2 as u64;
    let mut v48166: u64 = v48165.wrapping_add(v48162);
    profile_write((*s).ctx, v48166, 4 as u64, v48161);
    let mut v48168: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v48169: u32 = v48168 as u32;
    let mut v48170: u32 = (v48164 as u64 & v48169 as u64) as u32;
    let mut v48171: u32 = ((v48170 as u64) << 1 as u64)
        as u32;
    let mut v48172: u32 = (v48171 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v48173: u32 = (v48170 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v48174: u32 = (v48173 as u64).wrapping_sub(v48172 as u64)
        as u32;
    let mut v48175: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v48176: u32 = v48175 as u32;
    let mut v48177: u32 = (v48164 as u64 & v48176 as u64) as u32;
    let mut v48178: u32 = ((v48177 as u64) << 1 as u64)
        as u32;
    let mut v48179: u32 = (v48178 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v48180: u32 = (v48177 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v48181: u32 = (v48180 as u64).wrapping_sub(v48179 as u64)
        as u32;
    let mut v48182: u32 = (v48174 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v48183: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v48184: u32 = v48183 as u32;
    let mut v48185: u32 = (v48184 as u64
        & 31 as u64 as u64) as u32;
    let mut v48186: u32 = ((v48182 as u64) << v48185) as u32;
    let mut v48187: u32 = ((v48186 as u64) << 1 as u64)
        as u32;
    let mut v48188: u32 = (v48187 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v48189: u32 = (v48181 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v48190: u32 = (v48186 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v48191: u32 = (v48190 as u64).wrapping_sub(v48188 as u64)
        as u32;
    let mut v48192: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v48193: u32 = v48192 as u32;
    let mut v48194: u32 = (v48193 as u64
        & 31 as u64 as u64) as u32;
    let mut v48195: u32 = (v48189 as u64 >> v48194) as u32;
    let mut v48196: u32 = ((v48195 as u64) << 1 as u64)
        as u32;
    let mut v48197: u32 = (v48196 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v48198: u32 = (v48195 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v48199: u32 = (v48198 as u64).wrapping_sub(v48197 as u64)
        as u32;
    let mut v48200: u32 = (v48199 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v48201: u32 = (v48191 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v48202: u32 = (v48201 as u64 | v48200 as u64) as u32;
    let mut v48203: u32 = ((v48202 as u64) << 1 as u64)
        as u32;
    let mut v48204: u32 = (v48203 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v48205: u32 = (v48202 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v48206: u32 = (v48205 as u64).wrapping_sub(v48204 as u64)
        as u32;
    let mut v48207: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v48208: u64 = v48207 ^ (*s).v14059;
    let mut v48209: u32 = v48208 as u32;
    let mut v48210: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48211: u64 = v48165.wrapping_add(v48210);
    let mut v48212: u64 = profile_read((*s).ctx, v48211, 1 as u64);
    let mut v48213: u32 = (v48206 as u64 ^ v48209 as u64) as u32;
    let mut v48214: u32 = (v48213 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v48215: u64 = v48214 as u64;
    let mut v48216: u64 = v48212 << 2 as u64;
    let mut v48217: u64 = v48216 & 1020 as u64 as u64;
    let mut v48218: u64 = v48217.wrapping_add(v48210);
    profile_write((*s).ctx, v48218, 4 as u64, v48215);
    let mut v48220: u64 = (*s)
        .v14058
        .wrapping_add(100 as u64 as u64);
    let mut v48221: u64 = profile_read((*s).ctx, v48220, 4 as u64);
    let mut v48222: u64 = v48221 ^ (*s).v14157;
    let mut v48223: u32 = v48222 as u32;
    let mut v48224: u32 = (v48223 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v48225: u64 = v48224 as u64;
    let mut v48226: u64 = v48085
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v48226);
    let mut v48228: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v48229: u32 = (v48091 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v48230: u64 = v48165.wrapping_add(v48228);
    profile_write((*s).ctx, v48230, 4 as u64, v48225);
    let mut v48232: u64 = v48229 as i32 as u64;
    let mut v48233: u64 = v48232 << 2 as u64;
    let mut v48234: u64 = v48233.wrapping_add((*s).v61);
    let mut v48235: u64 = profile_read((*s).ctx, v48234, 4 as u64);
    let mut v48236: u64 = v48235
        & 4294967295 as u64 as u64;
    let mut v48237: u8 = ((v48236 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v48237 != 0 {
        return 244 as u32
    } else {
        (*s).v68 = 208338 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_244(mut s: *mut forward_state) -> u32 {
    let mut v48239: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v48240: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v48241: u32 = v48240 as u32;
    let mut v48242: u32 = v48239 as u32;
    let mut v48243: u32 = (v48242 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v48244: u64 = v48243 as i32 as u64;
    let mut v48245: u32 = (v48241 as u64 >> 1 as u64)
        as u32;
    let mut v48246: u32 = (v48245 as u64
        & 112 as u64 as u64) as u32;
    let mut v48247: u32 = (v48246 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v48248: u32 = ((v48247 as u64) << 1 as u64)
        as u32;
    let mut v48249: u32 = (v48248 as u64
        & 96 as u64 as u64) as u32;
    let mut v48250: u32 = (v48247 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v48251: u32 = (v48250 as u64).wrapping_sub(v48249 as u64)
        as u32;
    let mut v48252: u32 = (v48251 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v48253: u32 = ((v48252 as u64) << 1 as u64)
        as u32;
    let mut v48254: u32 = (v48253 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v48255: u32 = (v48252 as u64).wrapping_sub(v48254 as u64)
        as u32;
    let mut v48256: u32 = (v48255 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v48257: u32 = (v48256 as u64
        ^ 428247181 as u64 as u64) as u32;
    let mut v48258: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v48259: u32 = v48258 as u32;
    let mut v48260: u32 = (v48257 as u64 & v48259 as u64) as u32;
    let mut v48261: u32 = ((v48260 as u64) << 1 as u64)
        as u32;
    let mut v48262: u32 = (v48261 as u64
        & 206 as u64 as u64) as u32;
    let mut v48263: u32 = (v48260 as u64).wrapping_sub(v48262 as u64)
        as u32;
    let mut v48264: u8 = v48263 as u8;
    let mut v48265: u8 = (v48264 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v48266: u8 = (v48265 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v48267: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v48268: u8 = v48267 as u8;
    let mut v48269: u8 = (v48268 as u64
        & 31 as u64 as u64) as u8;
    let mut v48270: u8 = (v48266 as u64 >> v48269 as i32)
        as u8;
    let mut v48271: u64 = v48244 << 3 as u64;
    let mut v48272: u64 = v48271.wrapping_add((*s).v84);
    let mut v48273: u64 = profile_read((*s).ctx, v48272, 8 as u64);
    let mut v48274: u8 = ((v48270 as u64) << 1 as u64)
        as u8;
    let mut v48275: u8 = v48256 as u8;
    let mut v48276: u8 = (v48275 as u64
        ^ 141 as u64 as u64) as u8;
    let mut v48277: u8 = (v48274 as u64
        & 20 as u64 as u64) as u8;
    let mut v48278: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v48279: u8 = v48278 as u8;
    let mut v48280: u8 = (v48279 as u64
        & 31 as u64 as u64) as u8;
    let mut v48281: u8 = ((v48276 as u64) << v48280 as i32)
        as u8;
    let mut v48282: u8 = ((v48281 as u64) << 1 as u64)
        as u8;
    let mut v48283: u8 = (v48282 as u64
        & 100 as u64 as u64) as u8;
    let mut v48284: u64 = v48273
        .wrapping_add(18446744072017983046 as u64 as u64);
    let mut v48285: u64 = profile_read((*s).ctx, v48284, 4 as u64);
    let mut v48286: u32 = v48285 as u32;
    let mut v48287: u32 = (v48286 as u64
        ^ 2885863507 as u64 as u64) as u32;
    let mut v48288: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v48289: u32 = v48288 as u32;
    let mut v48290: u32 = (v48287 as u64 & v48289 as u64) as u32;
    let mut v48291: u32 = ((v48290 as u64) << 1 as u64)
        as u32;
    let mut v48292: u32 = (v48291 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v48293: u32 = (v48290 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v48294: u32 = (v48293 as u64).wrapping_sub(v48292 as u64)
        as u32;
    let mut v48295: u8 = (v48270 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v48296: u8 = (v48295 as u64).wrapping_sub(v48277 as u64)
        as u8;
    let mut v48297: u8 = (v48281 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v48298: u8 = (v48297 as u64).wrapping_sub(v48283 as u64)
        as u8;
    let mut v48299: u32 = (v48294 as u64 >> 1 as u64)
        as u32;
    let mut v48300: u8 = (v48298 as u64 ^ v48296 as u64) as u8;
    let mut v48301: u8 = (v48300 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v48302: u8 = (v48301 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v48303: u32 = v48302 as u32;
    let mut v48304: u64 = v48302 as u64;
    let mut v48305: u32 = (v48303 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v48306: u32 = ((v48303 as u64) << 1 as u64)
        as u32;
    let mut v48307: u32 = (v48306 as u64
        & 500 as u64 as u64) as u32;
    let mut v48308: u32 = (v48305 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v48309: u32 = (v48308 as u64).wrapping_add(v48307 as u64)
        as u32;
    let mut v48310: u64 = v48309 as u64;
    let mut v48311: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48312: u32 = (v48299 as u64 ^ v48286 as u64) as u32;
    let mut v48313: u32 = (v48312 as u64
        ^ 2724496955 as u64 as u64) as u32;
    let mut v48314: u64 = v48304 << 2 as u64;
    let mut v48315: u64 = v48314.wrapping_add(v48311);
    profile_write((*s).ctx, v48315, 4 as u64, v48310);
    let mut v48317: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v48318: u32 = v48317 as u32;
    let mut v48319: u32 = (v48313 as u64 & v48318 as u64) as u32;
    let mut v48320: u32 = ((v48319 as u64) << 1 as u64)
        as u32;
    let mut v48321: u32 = (v48320 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v48322: u32 = (v48319 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v48323: u32 = (v48322 as u64).wrapping_sub(v48321 as u64)
        as u32;
    let mut v48324: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v48325: u32 = v48324 as u32;
    let mut v48326: u32 = (v48313 as u64 & v48325 as u64) as u32;
    let mut v48327: u32 = ((v48326 as u64) << 1 as u64)
        as u32;
    let mut v48328: u32 = (v48327 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v48329: u32 = (v48326 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v48330: u32 = (v48329 as u64).wrapping_sub(v48328 as u64)
        as u32;
    let mut v48331: u32 = (v48323 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v48332: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v48333: u32 = v48332 as u32;
    let mut v48334: u32 = (v48333 as u64
        & 31 as u64 as u64) as u32;
    let mut v48335: u32 = ((v48331 as u64) << v48334) as u32;
    let mut v48336: u32 = ((v48335 as u64) << 1 as u64)
        as u32;
    let mut v48337: u32 = (v48336 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v48338: u32 = (v48330 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v48339: u32 = (v48335 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v48340: u32 = (v48339 as u64).wrapping_sub(v48337 as u64)
        as u32;
    let mut v48341: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v48342: u32 = v48341 as u32;
    let mut v48343: u32 = (v48342 as u64
        & 31 as u64 as u64) as u32;
    let mut v48344: u32 = (v48338 as u64 >> v48343) as u32;
    let mut v48345: u32 = ((v48344 as u64) << 1 as u64)
        as u32;
    let mut v48346: u32 = (v48345 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v48347: u32 = (v48344 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v48348: u32 = (v48347 as u64).wrapping_sub(v48346 as u64)
        as u32;
    let mut v48349: u32 = (v48348 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v48350: u32 = (v48340 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v48351: u32 = (v48350 as u64 | v48349 as u64) as u32;
    let mut v48352: u32 = ((v48351 as u64) << 1 as u64)
        as u32;
    let mut v48353: u32 = (v48352 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v48354: u32 = (v48351 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v48355: u32 = (v48354 as u64).wrapping_sub(v48353 as u64)
        as u32;
    let mut v48356: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v48357: u64 = v48356 ^ (*s).v14059;
    let mut v48358: u32 = v48357 as u32;
    let mut v48359: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48360: u64 = v48314.wrapping_add(v48359);
    let mut v48361: u64 = profile_read((*s).ctx, v48360, 1 as u64);
    let mut v48362: u32 = (v48355 as u64 ^ v48358 as u64) as u32;
    let mut v48363: u32 = (v48362 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v48364: u64 = v48363 as u64;
    let mut v48365: u64 = v48361 << 2 as u64;
    let mut v48366: u64 = v48365 & 1020 as u64 as u64;
    let mut v48367: u64 = v48366.wrapping_add(v48359);
    profile_write((*s).ctx, v48367, 4 as u64, v48364);
    let mut v48369: u64 = (*s)
        .v14058
        .wrapping_add(152 as u64 as u64);
    let mut v48370: u64 = profile_read((*s).ctx, v48369, 4 as u64);
    let mut v48371: u64 = v48370 ^ (*s).v14157;
    let mut v48372: u32 = v48371 as u32;
    let mut v48373: u32 = (v48372 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v48374: u64 = v48373 as u64;
    let mut v48375: u64 = v48239
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v48375);
    let mut v48377: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v48378: u32 = (v48242 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v48379: u64 = v48314.wrapping_add(v48377);
    profile_write((*s).ctx, v48379, 4 as u64, v48374);
    let mut v48381: u64 = v48378 as i32 as u64;
    let mut v48382: u64 = v48381 << 2 as u64;
    let mut v48383: u64 = v48382.wrapping_add((*s).v61);
    let mut v48384: u64 = profile_read((*s).ctx, v48383, 4 as u64);
    let mut v48385: u64 = v48384
        & 4294967295 as u64 as u64;
    let mut v48386: u8 = ((v48385 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v48386 != 0 {
        return 245 as u32
    } else {
        (*s).v68 = 208490 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_245(mut s: *mut forward_state) -> u32 {
    let mut v48388: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v48389: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v48390: u32 = v48389 as u32;
    let mut v48391: u32 = (v48390 as u64
        & 225 as u64 as u64) as u32;
    let mut v48392: u32 = ((v48390 as u64) << 1 as u64)
        as u32;
    let mut v48393: u32 = (v48392 as u64
        & 2 as u64 as u64) as u32;
    let mut v48394: u32 = v48388 as u32;
    let mut v48395: u32 = (v48394 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v48396: u32 = (v48391 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v48397: u32 = (v48396 as u64).wrapping_sub(v48393 as u64)
        as u32;
    let mut v48398: u64 = v48395 as i32 as u64;
    let mut v48399: u32 = (v48397 as u64 >> 1 as u64)
        as u32;
    let mut v48400: u32 = (v48399 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v48401: u32 = ((v48400 as u64) << 1 as u64)
        as u32;
    let mut v48402: u32 = (v48401 as u64
        & 96 as u64 as u64) as u32;
    let mut v48403: u32 = (v48400 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v48404: u32 = (v48403 as u64).wrapping_sub(v48402 as u64)
        as u32;
    let mut v48405: u32 = (v48404 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v48406: u32 = ((v48405 as u64) << 1 as u64)
        as u32;
    let mut v48407: u32 = (v48406 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v48408: u32 = (v48405 as u64).wrapping_sub(v48407 as u64)
        as u32;
    let mut v48409: u32 = (v48408 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v48410: u32 = (v48409 as u64
        ^ 428247180 as u64 as u64) as u32;
    let mut v48411: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v48412: u32 = v48411 as u32;
    let mut v48413: u32 = (v48410 as u64 & v48412 as u64) as u32;
    let mut v48414: u32 = ((v48413 as u64) << 1 as u64)
        as u32;
    let mut v48415: u32 = (v48414 as u64
        & 206 as u64 as u64) as u32;
    let mut v48416: u32 = (v48413 as u64).wrapping_sub(v48415 as u64)
        as u32;
    let mut v48417: u8 = v48416 as u8;
    let mut v48418: u8 = (v48417 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v48419: u8 = (v48418 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v48420: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v48421: u8 = v48420 as u8;
    let mut v48422: u8 = (v48421 as u64
        & 31 as u64 as u64) as u8;
    let mut v48423: u8 = (v48419 as u64 >> v48422 as i32)
        as u8;
    let mut v48424: u64 = v48398 << 3 as u64;
    let mut v48425: u64 = v48424.wrapping_add((*s).v84);
    let mut v48426: u64 = profile_read((*s).ctx, v48425, 8 as u64);
    let mut v48427: u8 = ((v48423 as u64) << 1 as u64)
        as u8;
    let mut v48428: u8 = v48409 as u8;
    let mut v48429: u8 = (v48428 as u64
        ^ 140 as u64 as u64) as u8;
    let mut v48430: u8 = (v48427 as u64
        & 20 as u64 as u64) as u8;
    let mut v48431: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v48432: u8 = v48431 as u8;
    let mut v48433: u8 = (v48432 as u64
        & 31 as u64 as u64) as u8;
    let mut v48434: u8 = ((v48429 as u64) << v48433 as i32)
        as u8;
    let mut v48435: u8 = ((v48434 as u64) << 1 as u64)
        as u8;
    let mut v48436: u8 = (v48435 as u64
        & 100 as u64 as u64) as u8;
    let mut v48437: u64 = v48426
        .wrapping_add(18446744072017983042 as u64 as u64);
    let mut v48438: u64 = profile_read((*s).ctx, v48437, 4 as u64);
    let mut v48439: u32 = v48438 as u32;
    let mut v48440: u32 = (v48439 as u64
        ^ 2885863506 as u64 as u64) as u32;
    let mut v48441: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v48442: u32 = v48441 as u32;
    let mut v48443: u32 = (v48440 as u64 & v48442 as u64) as u32;
    let mut v48444: u32 = ((v48443 as u64) << 1 as u64)
        as u32;
    let mut v48445: u32 = (v48444 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v48446: u32 = (v48443 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v48447: u32 = (v48446 as u64).wrapping_sub(v48445 as u64)
        as u32;
    let mut v48448: u8 = (v48423 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v48449: u8 = (v48448 as u64).wrapping_sub(v48430 as u64)
        as u8;
    let mut v48450: u8 = (v48434 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v48451: u8 = (v48450 as u64).wrapping_sub(v48436 as u64)
        as u8;
    let mut v48452: u32 = (v48447 as u64 >> 1 as u64)
        as u32;
    let mut v48453: u8 = (v48451 as u64 ^ v48449 as u64) as u8;
    let mut v48454: u8 = (v48453 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v48455: u8 = (v48454 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v48456: u32 = v48455 as u32;
    let mut v48457: u64 = v48455 as u64;
    let mut v48458: u32 = (v48456 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v48459: u32 = ((v48456 as u64) << 1 as u64)
        as u32;
    let mut v48460: u32 = (v48459 as u64
        & 500 as u64 as u64) as u32;
    let mut v48461: u32 = (v48458 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v48462: u32 = (v48461 as u64).wrapping_add(v48460 as u64)
        as u32;
    let mut v48463: u64 = v48462 as u64;
    let mut v48464: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48465: u32 = (v48452 as u64 ^ v48439 as u64) as u32;
    let mut v48466: u32 = (v48465 as u64
        ^ 2724496954 as u64 as u64) as u32;
    let mut v48467: u64 = v48457 << 2 as u64;
    let mut v48468: u64 = v48467.wrapping_add(v48464);
    profile_write((*s).ctx, v48468, 4 as u64, v48463);
    let mut v48470: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v48471: u32 = v48470 as u32;
    let mut v48472: u32 = (v48466 as u64 & v48471 as u64) as u32;
    let mut v48473: u32 = ((v48472 as u64) << 1 as u64)
        as u32;
    let mut v48474: u32 = (v48473 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v48475: u32 = (v48472 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v48476: u32 = (v48475 as u64).wrapping_sub(v48474 as u64)
        as u32;
    let mut v48477: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v48478: u32 = v48477 as u32;
    let mut v48479: u32 = (v48466 as u64 & v48478 as u64) as u32;
    let mut v48480: u32 = ((v48479 as u64) << 1 as u64)
        as u32;
    let mut v48481: u32 = (v48480 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v48482: u32 = (v48479 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v48483: u32 = (v48482 as u64).wrapping_sub(v48481 as u64)
        as u32;
    let mut v48484: u32 = (v48476 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v48485: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v48486: u32 = v48485 as u32;
    let mut v48487: u32 = (v48486 as u64
        & 31 as u64 as u64) as u32;
    let mut v48488: u32 = ((v48484 as u64) << v48487) as u32;
    let mut v48489: u32 = ((v48488 as u64) << 1 as u64)
        as u32;
    let mut v48490: u32 = (v48489 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v48491: u32 = (v48483 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v48492: u32 = (v48488 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v48493: u32 = (v48492 as u64).wrapping_sub(v48490 as u64)
        as u32;
    let mut v48494: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v48495: u32 = v48494 as u32;
    let mut v48496: u32 = (v48495 as u64
        & 31 as u64 as u64) as u32;
    let mut v48497: u32 = (v48491 as u64 >> v48496) as u32;
    let mut v48498: u32 = ((v48497 as u64) << 1 as u64)
        as u32;
    let mut v48499: u32 = (v48498 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v48500: u32 = (v48497 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v48501: u32 = (v48500 as u64).wrapping_sub(v48499 as u64)
        as u32;
    let mut v48502: u32 = (v48501 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v48503: u32 = (v48493 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v48504: u32 = (v48503 as u64 | v48502 as u64) as u32;
    let mut v48505: u32 = ((v48504 as u64) << 1 as u64)
        as u32;
    let mut v48506: u32 = (v48505 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v48507: u32 = (v48504 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v48508: u32 = (v48507 as u64).wrapping_sub(v48506 as u64)
        as u32;
    let mut v48509: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v48510: u64 = v48509 ^ (*s).v14059;
    let mut v48511: u32 = v48510 as u32;
    let mut v48512: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48513: u64 = v48467.wrapping_add(v48512);
    let mut v48514: u64 = profile_read((*s).ctx, v48513, 1 as u64);
    let mut v48515: u32 = (v48508 as u64 ^ v48511 as u64) as u32;
    let mut v48516: u32 = (v48515 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v48517: u64 = v48516 as u64;
    let mut v48518: u64 = v48514 << 2 as u64;
    let mut v48519: u64 = v48518 & 1020 as u64 as u64;
    let mut v48520: u64 = v48519.wrapping_add(v48512);
    profile_write((*s).ctx, v48520, 4 as u64, v48517);
    let mut v48522: u64 = (*s)
        .v14058
        .wrapping_add(156 as u64 as u64);
    let mut v48523: u64 = profile_read((*s).ctx, v48522, 4 as u64);
    let mut v48524: u64 = v48523 ^ (*s).v14157;
    let mut v48525: u32 = v48524 as u32;
    let mut v48526: u32 = (v48525 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v48527: u64 = v48526 as u64;
    let mut v48528: u64 = v48388
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v48528);
    let mut v48530: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v48531: u32 = (v48394 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v48532: u64 = v48467.wrapping_add(v48530);
    profile_write((*s).ctx, v48532, 4 as u64, v48527);
    let mut v48534: u64 = v48531 as i32 as u64;
    let mut v48535: u64 = v48534 << 2 as u64;
    let mut v48536: u64 = v48535.wrapping_add((*s).v61);
    let mut v48537: u64 = profile_read((*s).ctx, v48536, 4 as u64);
    let mut v48538: u64 = v48537
        & 4294967295 as u64 as u64;
    let mut v48539: u8 = ((v48538 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v48539 != 0 {
        return 246 as u32
    } else {
        (*s).v68 = 208642 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_246(mut s: *mut forward_state) -> u32 {
    let mut v48541: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v48542: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v48543: u32 = v48542 as u32;
    let mut v48544: u32 = v48541 as u32;
    let mut v48545: u32 = (v48544 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v48546: u64 = v48545 as i32 as u64;
    let mut v48547: u32 = (v48543 as u64 >> 1 as u64)
        as u32;
    let mut v48548: u32 = (v48547 as u64
        & 113 as u64 as u64) as u32;
    let mut v48549: u32 = (v48548 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v48550: u32 = ((v48549 as u64) << 1 as u64)
        as u32;
    let mut v48551: u32 = (v48550 as u64
        & 96 as u64 as u64) as u32;
    let mut v48552: u32 = (v48549 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v48553: u32 = (v48552 as u64).wrapping_sub(v48551 as u64)
        as u32;
    let mut v48554: u32 = (v48553 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v48555: u32 = ((v48554 as u64) << 1 as u64)
        as u32;
    let mut v48556: u32 = (v48555 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v48557: u32 = (v48554 as u64).wrapping_sub(v48556 as u64)
        as u32;
    let mut v48558: u32 = (v48557 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v48559: u32 = (v48558 as u64
        ^ 428247183 as u64 as u64) as u32;
    let mut v48560: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v48561: u32 = v48560 as u32;
    let mut v48562: u32 = (v48559 as u64 & v48561 as u64) as u32;
    let mut v48563: u32 = ((v48562 as u64) << 1 as u64)
        as u32;
    let mut v48564: u32 = (v48563 as u64
        & 206 as u64 as u64) as u32;
    let mut v48565: u32 = (v48562 as u64).wrapping_sub(v48564 as u64)
        as u32;
    let mut v48566: u8 = v48565 as u8;
    let mut v48567: u8 = (v48566 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v48568: u8 = (v48567 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v48569: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v48570: u8 = v48569 as u8;
    let mut v48571: u8 = (v48570 as u64
        & 31 as u64 as u64) as u8;
    let mut v48572: u8 = (v48568 as u64 >> v48571 as i32)
        as u8;
    let mut v48573: u64 = v48546 << 3 as u64;
    let mut v48574: u64 = v48573.wrapping_add((*s).v84);
    let mut v48575: u64 = profile_read((*s).ctx, v48574, 8 as u64);
    let mut v48576: u8 = ((v48572 as u64) << 1 as u64)
        as u8;
    let mut v48577: u8 = v48558 as u8;
    let mut v48578: u8 = (v48577 as u64
        ^ 143 as u64 as u64) as u8;
    let mut v48579: u8 = (v48576 as u64
        & 20 as u64 as u64) as u8;
    let mut v48580: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v48581: u8 = v48580 as u8;
    let mut v48582: u8 = (v48581 as u64
        & 31 as u64 as u64) as u8;
    let mut v48583: u8 = ((v48578 as u64) << v48582 as i32)
        as u8;
    let mut v48584: u8 = ((v48583 as u64) << 1 as u64)
        as u8;
    let mut v48585: u8 = (v48584 as u64
        & 100 as u64 as u64) as u8;
    let mut v48586: u64 = v48575
        .wrapping_add(18446744072017983038 as u64 as u64);
    let mut v48587: u64 = profile_read((*s).ctx, v48586, 4 as u64);
    let mut v48588: u32 = v48587 as u32;
    let mut v48589: u32 = (v48588 as u64
        ^ 2885863505 as u64 as u64) as u32;
    let mut v48590: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v48591: u32 = v48590 as u32;
    let mut v48592: u32 = (v48589 as u64 & v48591 as u64) as u32;
    let mut v48593: u32 = ((v48592 as u64) << 1 as u64)
        as u32;
    let mut v48594: u32 = (v48593 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v48595: u32 = (v48592 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v48596: u32 = (v48595 as u64).wrapping_sub(v48594 as u64)
        as u32;
    let mut v48597: u8 = (v48572 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v48598: u8 = (v48597 as u64).wrapping_sub(v48579 as u64)
        as u8;
    let mut v48599: u8 = (v48583 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v48600: u8 = (v48599 as u64).wrapping_sub(v48585 as u64)
        as u8;
    let mut v48601: u32 = (v48596 as u64 >> 1 as u64)
        as u32;
    let mut v48602: u8 = (v48600 as u64 ^ v48598 as u64) as u8;
    let mut v48603: u8 = (v48602 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v48604: u8 = (v48603 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v48605: u32 = v48604 as u32;
    let mut v48606: u64 = v48604 as u64;
    let mut v48607: u32 = (v48605 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v48608: u32 = ((v48605 as u64) << 1 as u64)
        as u32;
    let mut v48609: u32 = (v48608 as u64
        & 500 as u64 as u64) as u32;
    let mut v48610: u32 = (v48607 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v48611: u32 = (v48610 as u64).wrapping_add(v48609 as u64)
        as u32;
    let mut v48612: u64 = v48611 as u64;
    let mut v48613: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48614: u32 = (v48601 as u64 ^ v48588 as u64) as u32;
    let mut v48615: u32 = (v48614 as u64
        ^ 2724496953 as u64 as u64) as u32;
    let mut v48616: u64 = v48606 << 2 as u64;
    let mut v48617: u64 = v48616.wrapping_add(v48613);
    profile_write((*s).ctx, v48617, 4 as u64, v48612);
    let mut v48619: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v48620: u32 = v48619 as u32;
    let mut v48621: u32 = (v48615 as u64 & v48620 as u64) as u32;
    let mut v48622: u32 = ((v48621 as u64) << 1 as u64)
        as u32;
    let mut v48623: u32 = (v48622 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v48624: u32 = (v48621 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v48625: u32 = (v48624 as u64).wrapping_sub(v48623 as u64)
        as u32;
    let mut v48626: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v48627: u32 = v48626 as u32;
    let mut v48628: u32 = (v48615 as u64 & v48627 as u64) as u32;
    let mut v48629: u32 = ((v48628 as u64) << 1 as u64)
        as u32;
    let mut v48630: u32 = (v48629 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v48631: u32 = (v48628 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v48632: u32 = (v48631 as u64).wrapping_sub(v48630 as u64)
        as u32;
    let mut v48633: u32 = (v48625 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v48634: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v48635: u32 = v48634 as u32;
    let mut v48636: u32 = (v48635 as u64
        & 31 as u64 as u64) as u32;
    let mut v48637: u32 = ((v48633 as u64) << v48636) as u32;
    let mut v48638: u32 = ((v48637 as u64) << 1 as u64)
        as u32;
    let mut v48639: u32 = (v48638 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v48640: u32 = (v48632 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v48641: u32 = (v48637 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v48642: u32 = (v48641 as u64).wrapping_sub(v48639 as u64)
        as u32;
    let mut v48643: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v48644: u32 = v48643 as u32;
    let mut v48645: u32 = (v48644 as u64
        & 31 as u64 as u64) as u32;
    let mut v48646: u32 = (v48640 as u64 >> v48645) as u32;
    let mut v48647: u32 = ((v48646 as u64) << 1 as u64)
        as u32;
    let mut v48648: u32 = (v48647 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v48649: u32 = (v48646 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v48650: u32 = (v48649 as u64).wrapping_sub(v48648 as u64)
        as u32;
    let mut v48651: u32 = (v48650 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v48652: u32 = (v48642 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v48653: u32 = (v48652 as u64 | v48651 as u64) as u32;
    let mut v48654: u32 = ((v48653 as u64) << 1 as u64)
        as u32;
    let mut v48655: u32 = (v48654 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v48656: u32 = (v48653 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v48657: u32 = (v48656 as u64).wrapping_sub(v48655 as u64)
        as u32;
    let mut v48658: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v48659: u64 = v48658 ^ (*s).v14059;
    let mut v48660: u32 = v48659 as u32;
    let mut v48661: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48662: u64 = v48616.wrapping_add(v48661);
    let mut v48663: u64 = profile_read((*s).ctx, v48662, 1 as u64);
    let mut v48664: u32 = (v48657 as u64 ^ v48660 as u64) as u32;
    let mut v48665: u32 = (v48664 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v48666: u64 = v48665 as u64;
    let mut v48667: u64 = v48663 << 2 as u64;
    let mut v48668: u64 = v48667 & 1020 as u64 as u64;
    let mut v48669: u64 = v48668.wrapping_add(v48661);
    profile_write((*s).ctx, v48669, 4 as u64, v48666);
    let mut v48671: u64 = (*s)
        .v14058
        .wrapping_add(144 as u64 as u64);
    let mut v48672: u64 = profile_read((*s).ctx, v48671, 4 as u64);
    let mut v48673: u64 = v48672 ^ (*s).v14157;
    let mut v48674: u32 = v48673 as u32;
    let mut v48675: u32 = (v48674 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v48676: u64 = v48675 as u64;
    let mut v48677: u64 = v48541
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v48677);
    let mut v48679: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v48680: u32 = (v48544 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v48681: u64 = v48616.wrapping_add(v48679);
    profile_write((*s).ctx, v48681, 4 as u64, v48676);
    let mut v48683: u64 = v48680 as i32 as u64;
    let mut v48684: u64 = v48683 << 2 as u64;
    let mut v48685: u64 = v48684.wrapping_add((*s).v61);
    let mut v48686: u64 = profile_read((*s).ctx, v48685, 4 as u64);
    let mut v48687: u64 = v48686
        & 4294967295 as u64 as u64;
    let mut v48688: u8 = ((v48687 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v48688 != 0 {
        return 247 as u32
    } else {
        (*s).v68 = 208794 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_247(mut s: *mut forward_state) -> u32 {
    let mut v48690: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v48691: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v48692: u32 = v48691 as u32;
    let mut v48693: u32 = (v48692 as u64
        & 227 as u64 as u64) as u32;
    let mut v48694: u32 = ((v48692 as u64) << 1 as u64)
        as u32;
    let mut v48695: u32 = (v48694 as u64
        & 2 as u64 as u64) as u32;
    let mut v48696: u32 = v48690 as u32;
    let mut v48697: u32 = (v48696 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v48698: u32 = (v48693 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v48699: u32 = (v48698 as u64).wrapping_sub(v48695 as u64)
        as u32;
    let mut v48700: u64 = v48697 as i32 as u64;
    let mut v48701: u32 = (v48699 as u64 >> 1 as u64)
        as u32;
    let mut v48702: u32 = (v48701 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v48703: u32 = ((v48702 as u64) << 1 as u64)
        as u32;
    let mut v48704: u32 = (v48703 as u64
        & 96 as u64 as u64) as u32;
    let mut v48705: u32 = (v48702 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v48706: u32 = (v48705 as u64).wrapping_sub(v48704 as u64)
        as u32;
    let mut v48707: u32 = (v48706 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v48708: u32 = ((v48707 as u64) << 1 as u64)
        as u32;
    let mut v48709: u32 = (v48708 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v48710: u32 = (v48707 as u64).wrapping_sub(v48709 as u64)
        as u32;
    let mut v48711: u32 = (v48710 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v48712: u32 = (v48711 as u64
        ^ 428247182 as u64 as u64) as u32;
    let mut v48713: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v48714: u32 = v48713 as u32;
    let mut v48715: u32 = (v48712 as u64 & v48714 as u64) as u32;
    let mut v48716: u32 = ((v48715 as u64) << 1 as u64)
        as u32;
    let mut v48717: u32 = (v48716 as u64
        & 206 as u64 as u64) as u32;
    let mut v48718: u32 = (v48715 as u64).wrapping_sub(v48717 as u64)
        as u32;
    let mut v48719: u8 = v48718 as u8;
    let mut v48720: u8 = (v48719 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v48721: u8 = (v48720 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v48722: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v48723: u8 = v48722 as u8;
    let mut v48724: u8 = (v48723 as u64
        & 31 as u64 as u64) as u8;
    let mut v48725: u8 = (v48721 as u64 >> v48724 as i32)
        as u8;
    let mut v48726: u64 = v48700 << 3 as u64;
    let mut v48727: u64 = v48726.wrapping_add((*s).v84);
    let mut v48728: u64 = profile_read((*s).ctx, v48727, 8 as u64);
    let mut v48729: u8 = ((v48725 as u64) << 1 as u64)
        as u8;
    let mut v48730: u8 = v48711 as u8;
    let mut v48731: u8 = (v48730 as u64
        ^ 142 as u64 as u64) as u8;
    let mut v48732: u8 = (v48729 as u64
        & 20 as u64 as u64) as u8;
    let mut v48733: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v48734: u8 = v48733 as u8;
    let mut v48735: u8 = (v48734 as u64
        & 31 as u64 as u64) as u8;
    let mut v48736: u8 = ((v48731 as u64) << v48735 as i32)
        as u8;
    let mut v48737: u8 = ((v48736 as u64) << 1 as u64)
        as u8;
    let mut v48738: u8 = (v48737 as u64
        & 100 as u64 as u64) as u8;
    let mut v48739: u64 = v48728
        .wrapping_add(18446744072017983034 as u64 as u64);
    let mut v48740: u64 = profile_read((*s).ctx, v48739, 4 as u64);
    let mut v48741: u32 = v48740 as u32;
    let mut v48742: u32 = (v48741 as u64
        ^ 2885863504 as u64 as u64) as u32;
    let mut v48743: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v48744: u32 = v48743 as u32;
    let mut v48745: u32 = (v48742 as u64 & v48744 as u64) as u32;
    let mut v48746: u32 = ((v48745 as u64) << 1 as u64)
        as u32;
    let mut v48747: u32 = (v48746 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v48748: u32 = (v48745 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v48749: u32 = (v48748 as u64).wrapping_sub(v48747 as u64)
        as u32;
    let mut v48750: u8 = (v48725 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v48751: u8 = (v48750 as u64).wrapping_sub(v48732 as u64)
        as u8;
    let mut v48752: u8 = (v48736 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v48753: u8 = (v48752 as u64).wrapping_sub(v48738 as u64)
        as u8;
    let mut v48754: u32 = (v48749 as u64 >> 1 as u64)
        as u32;
    let mut v48755: u8 = (v48753 as u64 ^ v48751 as u64) as u8;
    let mut v48756: u8 = (v48755 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v48757: u8 = (v48756 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v48758: u32 = v48757 as u32;
    let mut v48759: u64 = v48757 as u64;
    let mut v48760: u32 = (v48758 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v48761: u32 = ((v48758 as u64) << 1 as u64)
        as u32;
    let mut v48762: u32 = (v48761 as u64
        & 500 as u64 as u64) as u32;
    let mut v48763: u32 = (v48760 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v48764: u32 = (v48763 as u64).wrapping_add(v48762 as u64)
        as u32;
    let mut v48765: u64 = v48764 as u64;
    let mut v48766: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48767: u32 = (v48754 as u64 ^ v48741 as u64) as u32;
    let mut v48768: u32 = (v48767 as u64
        ^ 2724496952 as u64 as u64) as u32;
    let mut v48769: u64 = v48759 << 2 as u64;
    let mut v48770: u64 = v48769.wrapping_add(v48766);
    profile_write((*s).ctx, v48770, 4 as u64, v48765);
    let mut v48772: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v48773: u32 = v48772 as u32;
    let mut v48774: u32 = (v48768 as u64 & v48773 as u64) as u32;
    let mut v48775: u32 = ((v48774 as u64) << 1 as u64)
        as u32;
    let mut v48776: u32 = (v48775 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v48777: u32 = (v48774 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v48778: u32 = (v48777 as u64).wrapping_sub(v48776 as u64)
        as u32;
    let mut v48779: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v48780: u32 = v48779 as u32;
    let mut v48781: u32 = (v48768 as u64 & v48780 as u64) as u32;
    let mut v48782: u32 = ((v48781 as u64) << 1 as u64)
        as u32;
    let mut v48783: u32 = (v48782 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v48784: u32 = (v48781 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v48785: u32 = (v48784 as u64).wrapping_sub(v48783 as u64)
        as u32;
    let mut v48786: u32 = (v48778 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v48787: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v48788: u32 = v48787 as u32;
    let mut v48789: u32 = (v48788 as u64
        & 31 as u64 as u64) as u32;
    let mut v48790: u32 = ((v48786 as u64) << v48789) as u32;
    let mut v48791: u32 = ((v48790 as u64) << 1 as u64)
        as u32;
    let mut v48792: u32 = (v48791 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v48793: u32 = (v48785 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v48794: u32 = (v48790 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v48795: u32 = (v48794 as u64).wrapping_sub(v48792 as u64)
        as u32;
    let mut v48796: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v48797: u32 = v48796 as u32;
    let mut v48798: u32 = (v48797 as u64
        & 31 as u64 as u64) as u32;
    let mut v48799: u32 = (v48793 as u64 >> v48798) as u32;
    let mut v48800: u32 = ((v48799 as u64) << 1 as u64)
        as u32;
    let mut v48801: u32 = (v48800 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v48802: u32 = (v48799 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v48803: u32 = (v48802 as u64).wrapping_sub(v48801 as u64)
        as u32;
    let mut v48804: u32 = (v48803 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v48805: u32 = (v48795 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v48806: u32 = (v48805 as u64 | v48804 as u64) as u32;
    let mut v48807: u32 = ((v48806 as u64) << 1 as u64)
        as u32;
    let mut v48808: u32 = (v48807 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v48809: u32 = (v48806 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v48810: u32 = (v48809 as u64).wrapping_sub(v48808 as u64)
        as u32;
    let mut v48811: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v48812: u64 = v48811 ^ (*s).v14059;
    let mut v48813: u32 = v48812 as u32;
    let mut v48814: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48815: u64 = v48769.wrapping_add(v48814);
    let mut v48816: u64 = profile_read((*s).ctx, v48815, 1 as u64);
    let mut v48817: u32 = (v48810 as u64 ^ v48813 as u64) as u32;
    let mut v48818: u32 = (v48817 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v48819: u64 = v48818 as u64;
    let mut v48820: u64 = v48816 << 2 as u64;
    let mut v48821: u64 = v48820 & 1020 as u64 as u64;
    let mut v48822: u64 = v48821.wrapping_add(v48814);
    profile_write((*s).ctx, v48822, 4 as u64, v48819);
    let mut v48824: u64 = (*s)
        .v14058
        .wrapping_add(148 as u64 as u64);
    let mut v48825: u64 = profile_read((*s).ctx, v48824, 4 as u64);
    let mut v48826: u64 = v48825 ^ (*s).v14157;
    let mut v48827: u32 = v48826 as u32;
    let mut v48828: u32 = (v48827 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v48829: u64 = v48828 as u64;
    let mut v48830: u64 = v48690
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v48830);
    let mut v48832: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v48833: u32 = (v48696 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v48834: u64 = v48769.wrapping_add(v48832);
    profile_write((*s).ctx, v48834, 4 as u64, v48829);
    let mut v48836: u64 = v48833 as i32 as u64;
    let mut v48837: u64 = v48836 << 2 as u64;
    let mut v48838: u64 = v48837.wrapping_add((*s).v61);
    let mut v48839: u64 = profile_read((*s).ctx, v48838, 4 as u64);
    let mut v48840: u64 = v48839
        & 4294967295 as u64 as u64;
    let mut v48841: u8 = ((v48840 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v48841 != 0 {
        return 248 as u32
    } else {
        (*s).v68 = 208946 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_248(mut s: *mut forward_state) -> u32 {
    let mut v48843: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v48844: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v48845: u32 = v48844 as u32;
    let mut v48846: u32 = (v48845 as u64
        & 228 as u64 as u64) as u32;
    let mut v48847: u32 = ((v48845 as u64) << 1 as u64)
        as u32;
    let mut v48848: u32 = (v48847 as u64
        & 8 as u64 as u64) as u32;
    let mut v48849: u32 = v48843 as u32;
    let mut v48850: u32 = (v48849 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v48851: u32 = (v48846 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v48852: u32 = (v48851 as u64).wrapping_sub(v48848 as u64)
        as u32;
    let mut v48853: u64 = v48850 as i32 as u64;
    let mut v48854: u32 = (v48852 as u64 >> 1 as u64)
        as u32;
    let mut v48855: u32 = (v48854 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v48856: u32 = ((v48855 as u64) << 1 as u64)
        as u32;
    let mut v48857: u32 = (v48856 as u64
        & 96 as u64 as u64) as u32;
    let mut v48858: u32 = (v48855 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v48859: u32 = (v48858 as u64).wrapping_sub(v48857 as u64)
        as u32;
    let mut v48860: u32 = (v48859 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v48861: u32 = ((v48860 as u64) << 1 as u64)
        as u32;
    let mut v48862: u32 = (v48861 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v48863: u32 = (v48860 as u64).wrapping_sub(v48862 as u64)
        as u32;
    let mut v48864: u32 = (v48863 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v48865: u32 = (v48864 as u64
        ^ 428247177 as u64 as u64) as u32;
    let mut v48866: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v48867: u32 = v48866 as u32;
    let mut v48868: u32 = (v48865 as u64 & v48867 as u64) as u32;
    let mut v48869: u32 = ((v48868 as u64) << 1 as u64)
        as u32;
    let mut v48870: u32 = (v48869 as u64
        & 206 as u64 as u64) as u32;
    let mut v48871: u32 = (v48868 as u64).wrapping_sub(v48870 as u64)
        as u32;
    let mut v48872: u8 = v48871 as u8;
    let mut v48873: u8 = (v48872 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v48874: u8 = (v48873 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v48875: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v48876: u8 = v48875 as u8;
    let mut v48877: u8 = (v48876 as u64
        & 31 as u64 as u64) as u8;
    let mut v48878: u8 = (v48874 as u64 >> v48877 as i32)
        as u8;
    let mut v48879: u64 = v48853 << 3 as u64;
    let mut v48880: u64 = v48879.wrapping_add((*s).v84);
    let mut v48881: u64 = profile_read((*s).ctx, v48880, 8 as u64);
    let mut v48882: u8 = ((v48878 as u64) << 1 as u64)
        as u8;
    let mut v48883: u8 = v48864 as u8;
    let mut v48884: u8 = (v48883 as u64
        ^ 137 as u64 as u64) as u8;
    let mut v48885: u8 = (v48882 as u64
        & 20 as u64 as u64) as u8;
    let mut v48886: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v48887: u8 = v48886 as u8;
    let mut v48888: u8 = (v48887 as u64
        & 31 as u64 as u64) as u8;
    let mut v48889: u8 = ((v48884 as u64) << v48888 as i32)
        as u8;
    let mut v48890: u8 = ((v48889 as u64) << 1 as u64)
        as u8;
    let mut v48891: u8 = (v48890 as u64
        & 100 as u64 as u64) as u8;
    let mut v48892: u64 = v48881
        .wrapping_add(18446744072017983030 as u64 as u64);
    let mut v48893: u64 = profile_read((*s).ctx, v48892, 4 as u64);
    let mut v48894: u32 = v48893 as u32;
    let mut v48895: u32 = (v48894 as u64
        ^ 2885863511 as u64 as u64) as u32;
    let mut v48896: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v48897: u32 = v48896 as u32;
    let mut v48898: u32 = (v48895 as u64 & v48897 as u64) as u32;
    let mut v48899: u32 = ((v48898 as u64) << 1 as u64)
        as u32;
    let mut v48900: u32 = (v48899 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v48901: u32 = (v48898 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v48902: u32 = (v48901 as u64).wrapping_sub(v48900 as u64)
        as u32;
    let mut v48903: u8 = (v48878 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v48904: u8 = (v48903 as u64).wrapping_sub(v48885 as u64)
        as u8;
    let mut v48905: u8 = (v48889 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v48906: u8 = (v48905 as u64).wrapping_sub(v48891 as u64)
        as u8;
    let mut v48907: u32 = (v48902 as u64 >> 1 as u64)
        as u32;
    let mut v48908: u8 = (v48906 as u64 ^ v48904 as u64) as u8;
    let mut v48909: u8 = (v48908 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v48910: u8 = (v48909 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v48911: u32 = v48910 as u32;
    let mut v48912: u64 = v48910 as u64;
    let mut v48913: u32 = (v48911 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v48914: u32 = ((v48911 as u64) << 1 as u64)
        as u32;
    let mut v48915: u32 = (v48914 as u64
        & 500 as u64 as u64) as u32;
    let mut v48916: u32 = (v48913 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v48917: u32 = (v48916 as u64).wrapping_add(v48915 as u64)
        as u32;
    let mut v48918: u64 = v48917 as u64;
    let mut v48919: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48920: u32 = (v48907 as u64 ^ v48894 as u64) as u32;
    let mut v48921: u32 = (v48920 as u64
        ^ 2724496959 as u64 as u64) as u32;
    let mut v48922: u64 = v48912 << 2 as u64;
    let mut v48923: u64 = v48922.wrapping_add(v48919);
    profile_write((*s).ctx, v48923, 4 as u64, v48918);
    let mut v48925: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v48926: u32 = v48925 as u32;
    let mut v48927: u32 = (v48921 as u64 & v48926 as u64) as u32;
    let mut v48928: u32 = ((v48927 as u64) << 1 as u64)
        as u32;
    let mut v48929: u32 = (v48928 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v48930: u32 = (v48927 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v48931: u32 = (v48930 as u64).wrapping_sub(v48929 as u64)
        as u32;
    let mut v48932: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v48933: u32 = v48932 as u32;
    let mut v48934: u32 = (v48921 as u64 & v48933 as u64) as u32;
    let mut v48935: u32 = ((v48934 as u64) << 1 as u64)
        as u32;
    let mut v48936: u32 = (v48935 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v48937: u32 = (v48934 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v48938: u32 = (v48937 as u64).wrapping_sub(v48936 as u64)
        as u32;
    let mut v48939: u32 = (v48931 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v48940: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v48941: u32 = v48940 as u32;
    let mut v48942: u32 = (v48941 as u64
        & 31 as u64 as u64) as u32;
    let mut v48943: u32 = ((v48939 as u64) << v48942) as u32;
    let mut v48944: u32 = ((v48943 as u64) << 1 as u64)
        as u32;
    let mut v48945: u32 = (v48944 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v48946: u32 = (v48938 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v48947: u32 = (v48943 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v48948: u32 = (v48947 as u64).wrapping_sub(v48945 as u64)
        as u32;
    let mut v48949: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v48950: u32 = v48949 as u32;
    let mut v48951: u32 = (v48950 as u64
        & 31 as u64 as u64) as u32;
    let mut v48952: u32 = (v48946 as u64 >> v48951) as u32;
    let mut v48953: u32 = ((v48952 as u64) << 1 as u64)
        as u32;
    let mut v48954: u32 = (v48953 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v48955: u32 = (v48952 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v48956: u32 = (v48955 as u64).wrapping_sub(v48954 as u64)
        as u32;
    let mut v48957: u32 = (v48956 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v48958: u32 = (v48948 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v48959: u32 = (v48958 as u64 | v48957 as u64) as u32;
    let mut v48960: u32 = ((v48959 as u64) << 1 as u64)
        as u32;
    let mut v48961: u32 = (v48960 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v48962: u32 = (v48959 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v48963: u32 = (v48962 as u64).wrapping_sub(v48961 as u64)
        as u32;
    let mut v48964: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v48965: u64 = v48964 ^ (*s).v14059;
    let mut v48966: u32 = v48965 as u32;
    let mut v48967: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v48968: u64 = v48922.wrapping_add(v48967);
    let mut v48969: u64 = profile_read((*s).ctx, v48968, 1 as u64);
    let mut v48970: u32 = (v48963 as u64 ^ v48966 as u64) as u32;
    let mut v48971: u32 = (v48970 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v48972: u64 = v48971 as u64;
    let mut v48973: u64 = v48969 << 2 as u64;
    let mut v48974: u64 = v48973 & 1020 as u64 as u64;
    let mut v48975: u64 = v48974.wrapping_add(v48967);
    profile_write((*s).ctx, v48975, 4 as u64, v48972);
    let mut v48977: u64 = (*s)
        .v14058
        .wrapping_add(136 as u64 as u64);
    let mut v48978: u64 = profile_read((*s).ctx, v48977, 4 as u64);
    let mut v48979: u64 = v48978 ^ (*s).v14157;
    let mut v48980: u32 = v48979 as u32;
    let mut v48981: u32 = (v48980 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v48982: u64 = v48981 as u64;
    let mut v48983: u64 = v48843
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v48983);
    let mut v48985: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v48986: u32 = (v48849 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v48987: u64 = v48922.wrapping_add(v48985);
    profile_write((*s).ctx, v48987, 4 as u64, v48982);
    let mut v48989: u64 = v48986 as i32 as u64;
    let mut v48990: u64 = v48989 << 2 as u64;
    let mut v48991: u64 = v48990.wrapping_add((*s).v61);
    let mut v48992: u64 = profile_read((*s).ctx, v48991, 4 as u64);
    let mut v48993: u64 = v48992
        & 4294967295 as u64 as u64;
    let mut v48994: u8 = ((v48993 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v48994 != 0 {
        return 249 as u32
    } else {
        (*s).v68 = 209098 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_249(mut s: *mut forward_state) -> u32 {
    let mut v48996: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v48997: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v48998: u32 = v48997 as u32;
    let mut v48999: u32 = (v48998 as u64
        & 229 as u64 as u64) as u32;
    let mut v49000: u32 = ((v48998 as u64) << 1 as u64)
        as u32;
    let mut v49001: u32 = (v49000 as u64
        & 10 as u64 as u64) as u32;
    let mut v49002: u32 = v48996 as u32;
    let mut v49003: u32 = (v49002 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v49004: u32 = (v48999 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v49005: u32 = (v49004 as u64).wrapping_sub(v49001 as u64)
        as u32;
    let mut v49006: u64 = v49003 as i32 as u64;
    let mut v49007: u32 = (v49005 as u64 >> 1 as u64)
        as u32;
    let mut v49008: u32 = (v49007 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v49009: u32 = ((v49008 as u64) << 1 as u64)
        as u32;
    let mut v49010: u32 = (v49009 as u64
        & 96 as u64 as u64) as u32;
    let mut v49011: u32 = (v49008 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v49012: u32 = (v49011 as u64).wrapping_sub(v49010 as u64)
        as u32;
    let mut v49013: u32 = (v49012 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v49014: u32 = ((v49013 as u64) << 1 as u64)
        as u32;
    let mut v49015: u32 = (v49014 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v49016: u32 = (v49013 as u64).wrapping_sub(v49015 as u64)
        as u32;
    let mut v49017: u32 = (v49016 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v49018: u32 = (v49017 as u64
        ^ 428247176 as u64 as u64) as u32;
    let mut v49019: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v49020: u32 = v49019 as u32;
    let mut v49021: u32 = (v49018 as u64 & v49020 as u64) as u32;
    let mut v49022: u32 = ((v49021 as u64) << 1 as u64)
        as u32;
    let mut v49023: u32 = (v49022 as u64
        & 206 as u64 as u64) as u32;
    let mut v49024: u32 = (v49021 as u64).wrapping_sub(v49023 as u64)
        as u32;
    let mut v49025: u8 = v49024 as u8;
    let mut v49026: u8 = (v49025 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v49027: u8 = (v49026 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v49028: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v49029: u8 = v49028 as u8;
    let mut v49030: u8 = (v49029 as u64
        & 31 as u64 as u64) as u8;
    let mut v49031: u8 = (v49027 as u64 >> v49030 as i32)
        as u8;
    let mut v49032: u64 = v49006 << 3 as u64;
    let mut v49033: u64 = v49032.wrapping_add((*s).v84);
    let mut v49034: u64 = profile_read((*s).ctx, v49033, 8 as u64);
    let mut v49035: u8 = ((v49031 as u64) << 1 as u64)
        as u8;
    let mut v49036: u8 = v49017 as u8;
    let mut v49037: u8 = (v49036 as u64
        ^ 136 as u64 as u64) as u8;
    let mut v49038: u8 = (v49035 as u64
        & 20 as u64 as u64) as u8;
    let mut v49039: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v49040: u8 = v49039 as u8;
    let mut v49041: u8 = (v49040 as u64
        & 31 as u64 as u64) as u8;
    let mut v49042: u8 = ((v49037 as u64) << v49041 as i32)
        as u8;
    let mut v49043: u8 = ((v49042 as u64) << 1 as u64)
        as u8;
    let mut v49044: u8 = (v49043 as u64
        & 100 as u64 as u64) as u8;
    let mut v49045: u64 = v49034
        .wrapping_add(18446744072017983026 as u64 as u64);
    let mut v49046: u64 = profile_read((*s).ctx, v49045, 4 as u64);
    let mut v49047: u32 = v49046 as u32;
    let mut v49048: u32 = (v49047 as u64
        ^ 2885863510 as u64 as u64) as u32;
    let mut v49049: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v49050: u32 = v49049 as u32;
    let mut v49051: u32 = (v49048 as u64 & v49050 as u64) as u32;
    let mut v49052: u32 = ((v49051 as u64) << 1 as u64)
        as u32;
    let mut v49053: u32 = (v49052 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v49054: u32 = (v49051 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v49055: u32 = (v49054 as u64).wrapping_sub(v49053 as u64)
        as u32;
    let mut v49056: u8 = (v49031 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v49057: u8 = (v49056 as u64).wrapping_sub(v49038 as u64)
        as u8;
    let mut v49058: u8 = (v49042 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v49059: u8 = (v49058 as u64).wrapping_sub(v49044 as u64)
        as u8;
    let mut v49060: u32 = (v49055 as u64 >> 1 as u64)
        as u32;
    let mut v49061: u8 = (v49059 as u64 ^ v49057 as u64) as u8;
    let mut v49062: u8 = (v49061 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v49063: u8 = (v49062 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v49064: u32 = v49063 as u32;
    let mut v49065: u64 = v49063 as u64;
    let mut v49066: u32 = (v49064 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v49067: u32 = ((v49064 as u64) << 1 as u64)
        as u32;
    let mut v49068: u32 = (v49067 as u64
        & 500 as u64 as u64) as u32;
    let mut v49069: u32 = (v49066 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v49070: u32 = (v49069 as u64).wrapping_add(v49068 as u64)
        as u32;
    let mut v49071: u64 = v49070 as u64;
    let mut v49072: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49073: u32 = (v49060 as u64 ^ v49047 as u64) as u32;
    let mut v49074: u32 = (v49073 as u64
        ^ 2724496958 as u64 as u64) as u32;
    let mut v49075: u64 = v49065 << 2 as u64;
    let mut v49076: u64 = v49075.wrapping_add(v49072);
    profile_write((*s).ctx, v49076, 4 as u64, v49071);
    let mut v49078: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v49079: u32 = v49078 as u32;
    let mut v49080: u32 = (v49074 as u64 & v49079 as u64) as u32;
    let mut v49081: u32 = ((v49080 as u64) << 1 as u64)
        as u32;
    let mut v49082: u32 = (v49081 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v49083: u32 = (v49080 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v49084: u32 = (v49083 as u64).wrapping_sub(v49082 as u64)
        as u32;
    let mut v49085: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v49086: u32 = v49085 as u32;
    let mut v49087: u32 = (v49074 as u64 & v49086 as u64) as u32;
    let mut v49088: u32 = ((v49087 as u64) << 1 as u64)
        as u32;
    let mut v49089: u32 = (v49088 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v49090: u32 = (v49087 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v49091: u32 = (v49090 as u64).wrapping_sub(v49089 as u64)
        as u32;
    let mut v49092: u32 = (v49084 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v49093: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v49094: u32 = v49093 as u32;
    let mut v49095: u32 = (v49094 as u64
        & 31 as u64 as u64) as u32;
    let mut v49096: u32 = ((v49092 as u64) << v49095) as u32;
    let mut v49097: u32 = ((v49096 as u64) << 1 as u64)
        as u32;
    let mut v49098: u32 = (v49097 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v49099: u32 = (v49091 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v49100: u32 = (v49096 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v49101: u32 = (v49100 as u64).wrapping_sub(v49098 as u64)
        as u32;
    let mut v49102: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v49103: u32 = v49102 as u32;
    let mut v49104: u32 = (v49103 as u64
        & 31 as u64 as u64) as u32;
    let mut v49105: u32 = (v49099 as u64 >> v49104) as u32;
    let mut v49106: u32 = ((v49105 as u64) << 1 as u64)
        as u32;
    let mut v49107: u32 = (v49106 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v49108: u32 = (v49105 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v49109: u32 = (v49108 as u64).wrapping_sub(v49107 as u64)
        as u32;
    let mut v49110: u32 = (v49109 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v49111: u32 = (v49101 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v49112: u32 = (v49111 as u64 | v49110 as u64) as u32;
    let mut v49113: u32 = ((v49112 as u64) << 1 as u64)
        as u32;
    let mut v49114: u32 = (v49113 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v49115: u32 = (v49112 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v49116: u32 = (v49115 as u64).wrapping_sub(v49114 as u64)
        as u32;
    let mut v49117: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v49118: u64 = v49117 ^ (*s).v14059;
    let mut v49119: u32 = v49118 as u32;
    let mut v49120: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49121: u64 = v49075.wrapping_add(v49120);
    let mut v49122: u64 = profile_read((*s).ctx, v49121, 1 as u64);
    let mut v49123: u32 = (v49116 as u64 ^ v49119 as u64) as u32;
    let mut v49124: u32 = (v49123 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v49125: u64 = v49124 as u64;
    let mut v49126: u64 = v49122 << 2 as u64;
    let mut v49127: u64 = v49126 & 1020 as u64 as u64;
    let mut v49128: u64 = v49127.wrapping_add(v49120);
    profile_write((*s).ctx, v49128, 4 as u64, v49125);
    let mut v49130: u64 = (*s)
        .v14058
        .wrapping_add(140 as u64 as u64);
    let mut v49131: u64 = profile_read((*s).ctx, v49130, 4 as u64);
    let mut v49132: u64 = v49131 ^ (*s).v14157;
    let mut v49133: u32 = v49132 as u32;
    let mut v49134: u32 = (v49133 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v49135: u64 = v49134 as u64;
    let mut v49136: u64 = v48996
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v49136);
    let mut v49138: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v49139: u32 = (v49002 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v49140: u64 = v49075.wrapping_add(v49138);
    profile_write((*s).ctx, v49140, 4 as u64, v49135);
    let mut v49142: u64 = v49139 as i32 as u64;
    let mut v49143: u64 = v49142 << 2 as u64;
    let mut v49144: u64 = v49143.wrapping_add((*s).v61);
    let mut v49145: u64 = profile_read((*s).ctx, v49144, 4 as u64);
    let mut v49146: u64 = v49145
        & 4294967295 as u64 as u64;
    let mut v49147: u8 = ((v49146 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v49147 != 0 {
        return 250 as u32
    } else {
        (*s).v68 = 209250 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_250(mut s: *mut forward_state) -> u32 {
    let mut v49149: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v49150: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v49151: u32 = v49150 as u32;
    let mut v49152: u32 = (v49151 as u64
        & 230 as u64 as u64) as u32;
    let mut v49153: u32 = ((v49151 as u64) << 1 as u64)
        as u32;
    let mut v49154: u32 = (v49153 as u64
        & 8 as u64 as u64) as u32;
    let mut v49155: u32 = v49149 as u32;
    let mut v49156: u32 = (v49155 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v49157: u32 = (v49152 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v49158: u32 = (v49157 as u64).wrapping_sub(v49154 as u64)
        as u32;
    let mut v49159: u64 = v49156 as i32 as u64;
    let mut v49160: u32 = (v49158 as u64 >> 1 as u64)
        as u32;
    let mut v49161: u32 = (v49160 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v49162: u32 = ((v49161 as u64) << 1 as u64)
        as u32;
    let mut v49163: u32 = (v49162 as u64
        & 96 as u64 as u64) as u32;
    let mut v49164: u32 = (v49161 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v49165: u32 = (v49164 as u64).wrapping_sub(v49163 as u64)
        as u32;
    let mut v49166: u32 = (v49165 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v49167: u32 = ((v49166 as u64) << 1 as u64)
        as u32;
    let mut v49168: u32 = (v49167 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v49169: u32 = (v49166 as u64).wrapping_sub(v49168 as u64)
        as u32;
    let mut v49170: u32 = (v49169 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v49171: u32 = (v49170 as u64
        ^ 428247179 as u64 as u64) as u32;
    let mut v49172: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v49173: u32 = v49172 as u32;
    let mut v49174: u32 = (v49171 as u64 & v49173 as u64) as u32;
    let mut v49175: u32 = ((v49174 as u64) << 1 as u64)
        as u32;
    let mut v49176: u32 = (v49175 as u64
        & 206 as u64 as u64) as u32;
    let mut v49177: u32 = (v49174 as u64).wrapping_sub(v49176 as u64)
        as u32;
    let mut v49178: u8 = v49177 as u8;
    let mut v49179: u8 = (v49178 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v49180: u8 = (v49179 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v49181: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v49182: u8 = v49181 as u8;
    let mut v49183: u8 = (v49182 as u64
        & 31 as u64 as u64) as u8;
    let mut v49184: u8 = (v49180 as u64 >> v49183 as i32)
        as u8;
    let mut v49185: u64 = v49159 << 3 as u64;
    let mut v49186: u64 = v49185.wrapping_add((*s).v84);
    let mut v49187: u64 = profile_read((*s).ctx, v49186, 8 as u64);
    let mut v49188: u8 = ((v49184 as u64) << 1 as u64)
        as u8;
    let mut v49189: u8 = v49170 as u8;
    let mut v49190: u8 = (v49189 as u64
        ^ 139 as u64 as u64) as u8;
    let mut v49191: u8 = (v49188 as u64
        & 20 as u64 as u64) as u8;
    let mut v49192: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v49193: u8 = v49192 as u8;
    let mut v49194: u8 = (v49193 as u64
        & 31 as u64 as u64) as u8;
    let mut v49195: u8 = ((v49190 as u64) << v49194 as i32)
        as u8;
    let mut v49196: u8 = ((v49195 as u64) << 1 as u64)
        as u8;
    let mut v49197: u8 = (v49196 as u64
        & 100 as u64 as u64) as u8;
    let mut v49198: u64 = v49187
        .wrapping_add(18446744072017983022 as u64 as u64);
    let mut v49199: u64 = profile_read((*s).ctx, v49198, 4 as u64);
    let mut v49200: u32 = v49199 as u32;
    let mut v49201: u32 = (v49200 as u64
        ^ 2885863509 as u64 as u64) as u32;
    let mut v49202: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v49203: u32 = v49202 as u32;
    let mut v49204: u32 = (v49201 as u64 & v49203 as u64) as u32;
    let mut v49205: u32 = ((v49204 as u64) << 1 as u64)
        as u32;
    let mut v49206: u32 = (v49205 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v49207: u32 = (v49204 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v49208: u32 = (v49207 as u64).wrapping_sub(v49206 as u64)
        as u32;
    let mut v49209: u8 = (v49184 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v49210: u8 = (v49209 as u64).wrapping_sub(v49191 as u64)
        as u8;
    let mut v49211: u8 = (v49195 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v49212: u8 = (v49211 as u64).wrapping_sub(v49197 as u64)
        as u8;
    let mut v49213: u32 = (v49208 as u64 >> 1 as u64)
        as u32;
    let mut v49214: u8 = (v49212 as u64 ^ v49210 as u64) as u8;
    let mut v49215: u8 = (v49214 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v49216: u8 = (v49215 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v49217: u32 = v49216 as u32;
    let mut v49218: u64 = v49216 as u64;
    let mut v49219: u32 = (v49217 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v49220: u32 = ((v49217 as u64) << 1 as u64)
        as u32;
    let mut v49221: u32 = (v49220 as u64
        & 500 as u64 as u64) as u32;
    let mut v49222: u32 = (v49219 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v49223: u32 = (v49222 as u64).wrapping_add(v49221 as u64)
        as u32;
    let mut v49224: u64 = v49223 as u64;
    let mut v49225: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49226: u32 = (v49213 as u64 ^ v49200 as u64) as u32;
    let mut v49227: u32 = (v49226 as u64
        ^ 2724496957 as u64 as u64) as u32;
    let mut v49228: u64 = v49218 << 2 as u64;
    let mut v49229: u64 = v49228.wrapping_add(v49225);
    profile_write((*s).ctx, v49229, 4 as u64, v49224);
    let mut v49231: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v49232: u32 = v49231 as u32;
    let mut v49233: u32 = (v49227 as u64 & v49232 as u64) as u32;
    let mut v49234: u32 = ((v49233 as u64) << 1 as u64)
        as u32;
    let mut v49235: u32 = (v49234 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v49236: u32 = (v49233 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v49237: u32 = (v49236 as u64).wrapping_sub(v49235 as u64)
        as u32;
    let mut v49238: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v49239: u32 = v49238 as u32;
    let mut v49240: u32 = (v49227 as u64 & v49239 as u64) as u32;
    let mut v49241: u32 = ((v49240 as u64) << 1 as u64)
        as u32;
    let mut v49242: u32 = (v49241 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v49243: u32 = (v49240 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v49244: u32 = (v49243 as u64).wrapping_sub(v49242 as u64)
        as u32;
    let mut v49245: u32 = (v49237 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v49246: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v49247: u32 = v49246 as u32;
    let mut v49248: u32 = (v49247 as u64
        & 31 as u64 as u64) as u32;
    let mut v49249: u32 = ((v49245 as u64) << v49248) as u32;
    let mut v49250: u32 = ((v49249 as u64) << 1 as u64)
        as u32;
    let mut v49251: u32 = (v49250 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v49252: u32 = (v49244 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v49253: u32 = (v49249 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v49254: u32 = (v49253 as u64).wrapping_sub(v49251 as u64)
        as u32;
    let mut v49255: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v49256: u32 = v49255 as u32;
    let mut v49257: u32 = (v49256 as u64
        & 31 as u64 as u64) as u32;
    let mut v49258: u32 = (v49252 as u64 >> v49257) as u32;
    let mut v49259: u32 = ((v49258 as u64) << 1 as u64)
        as u32;
    let mut v49260: u32 = (v49259 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v49261: u32 = (v49258 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v49262: u32 = (v49261 as u64).wrapping_sub(v49260 as u64)
        as u32;
    let mut v49263: u32 = (v49262 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v49264: u32 = (v49254 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v49265: u32 = (v49264 as u64 | v49263 as u64) as u32;
    let mut v49266: u32 = ((v49265 as u64) << 1 as u64)
        as u32;
    let mut v49267: u32 = (v49266 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v49268: u32 = (v49265 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v49269: u32 = (v49268 as u64).wrapping_sub(v49267 as u64)
        as u32;
    let mut v49270: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v49271: u64 = v49270 ^ (*s).v14059;
    let mut v49272: u32 = v49271 as u32;
    let mut v49273: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v49274: u64 = v49228.wrapping_add(v49273);
    let mut v49275: u64 = profile_read((*s).ctx, v49274, 1 as u64);
    let mut v49276: u32 = (v49269 as u64 ^ v49272 as u64) as u32;
    let mut v49277: u32 = (v49276 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v49278: u64 = v49277 as u64;
    let mut v49279: u64 = v49275 << 2 as u64;
    let mut v49280: u64 = v49279 & 1020 as u64 as u64;
    let mut v49281: u64 = v49280.wrapping_add(v49273);
    profile_write((*s).ctx, v49281, 4 as u64, v49278);
    let mut v49283: u64 = (*s)
        .v14058
        .wrapping_add(128 as u64 as u64);
    let mut v49284: u64 = profile_read((*s).ctx, v49283, 4 as u64);
    let mut v49285: u64 = v49284 ^ (*s).v14157;
    let mut v49286: u32 = v49285 as u32;
    let mut v49287: u32 = (v49286 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v49288: u64 = v49287 as u64;
    let mut v49289: u64 = v49149
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v49289);
    let mut v49291: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v49292: u32 = (v49155 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v49293: u64 = v49228.wrapping_add(v49291);
    profile_write((*s).ctx, v49293, 4 as u64, v49288);
    let mut v49295: u64 = v49292 as i32 as u64;
    let mut v49296: u64 = v49295 << 2 as u64;
    let mut v49297: u64 = v49296.wrapping_add((*s).v61);
    let mut v49298: u64 = profile_read((*s).ctx, v49297, 4 as u64);
    let mut v49299: u64 = v49298
        & 4294967295 as u64 as u64;
    let mut v49300: u8 = ((v49299 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v49300 != 0 {
        return 251 as u32
    } else {
        (*s).v68 = 209402 as u64 as u64;
        return 2 as u32;
    };
}
