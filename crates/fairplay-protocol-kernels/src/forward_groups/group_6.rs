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
pub(super) unsafe fn forward_block_143(mut s: *mut forward_state) -> u32 {
    let mut v32797: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v32798: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v32799: u32 = v32798 as u32;
    let mut v32800: u32 = (v32799 as u64
        & 123 as u64 as u64) as u32;
    let mut v32801: u32 = ((v32799 as u64) << 1 as u64)
        as u32;
    let mut v32802: u32 = (v32801 as u64
        & 18 as u64 as u64) as u32;
    let mut v32803: u32 = v32797 as u32;
    let mut v32804: u32 = (v32803 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v32805: u32 = (v32800 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v32806: u32 = (v32805 as u64).wrapping_sub(v32802 as u64)
        as u32;
    let mut v32807: u64 = v32804 as i32 as u64;
    let mut v32808: u32 = (v32806 as u64 >> 1 as u64)
        as u32;
    let mut v32809: u32 = (v32808 as u64
        & 127 as u64 as u64) as u32;
    let mut v32810: u32 = (v32809 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v32811: u32 = ((v32810 as u64) << 1 as u64)
        as u32;
    let mut v32812: u32 = (v32811 as u64
        & 96 as u64 as u64) as u32;
    let mut v32813: u32 = (v32810 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v32814: u32 = (v32813 as u64).wrapping_sub(v32812 as u64)
        as u32;
    let mut v32815: u32 = (v32814 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v32816: u32 = ((v32815 as u64) << 1 as u64)
        as u32;
    let mut v32817: u32 = (v32816 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v32818: u32 = (v32815 as u64).wrapping_sub(v32817 as u64)
        as u32;
    let mut v32819: u32 = (v32818 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v32820: u32 = (v32819 as u64
        ^ 428247062 as u64 as u64) as u32;
    let mut v32821: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v32822: u32 = v32821 as u32;
    let mut v32823: u32 = (v32820 as u64 & v32822 as u64) as u32;
    let mut v32824: u32 = ((v32823 as u64) << 1 as u64)
        as u32;
    let mut v32825: u32 = (v32824 as u64
        & 206 as u64 as u64) as u32;
    let mut v32826: u32 = (v32823 as u64).wrapping_sub(v32825 as u64)
        as u32;
    let mut v32827: u8 = v32826 as u8;
    let mut v32828: u8 = (v32827 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v32829: u8 = (v32828 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v32830: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v32831: u8 = v32830 as u8;
    let mut v32832: u8 = (v32831 as u64
        & 31 as u64 as u64) as u8;
    let mut v32833: u8 = (v32829 as u64 >> v32832 as i32)
        as u8;
    let mut v32834: u64 = v32807 << 3 as u64;
    let mut v32835: u64 = v32834.wrapping_add((*s).v84);
    let mut v32836: u64 = profile_read((*s).ctx, v32835, 8 as u64);
    let mut v32837: u8 = ((v32833 as u64) << 1 as u64)
        as u8;
    let mut v32838: u8 = v32819 as u8;
    let mut v32839: u8 = (v32838 as u64
        ^ 22 as u64 as u64) as u8;
    let mut v32840: u8 = (v32837 as u64
        & 20 as u64 as u64) as u8;
    let mut v32841: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v32842: u8 = v32841 as u8;
    let mut v32843: u8 = (v32842 as u64
        & 31 as u64 as u64) as u8;
    let mut v32844: u8 = ((v32839 as u64) << v32843 as i32)
        as u8;
    let mut v32845: u8 = ((v32844 as u64) << 1 as u64)
        as u8;
    let mut v32846: u8 = (v32845 as u64
        & 100 as u64 as u64) as u8;
    let mut v32847: u64 = v32836
        .wrapping_add(18446744072017982554 as u64 as u64);
    let mut v32848: u64 = profile_read((*s).ctx, v32847, 4 as u64);
    let mut v32849: u32 = v32848 as u32;
    let mut v32850: u32 = (v32849 as u64
        ^ 2885863624 as u64 as u64) as u32;
    let mut v32851: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v32852: u32 = v32851 as u32;
    let mut v32853: u32 = (v32850 as u64 & v32852 as u64) as u32;
    let mut v32854: u32 = ((v32853 as u64) << 1 as u64)
        as u32;
    let mut v32855: u32 = (v32854 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v32856: u32 = (v32853 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v32857: u32 = (v32856 as u64).wrapping_sub(v32855 as u64)
        as u32;
    let mut v32858: u8 = (v32833 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v32859: u8 = (v32858 as u64).wrapping_sub(v32840 as u64)
        as u8;
    let mut v32860: u8 = (v32844 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v32861: u8 = (v32860 as u64).wrapping_sub(v32846 as u64)
        as u8;
    let mut v32862: u32 = (v32857 as u64 >> 1 as u64)
        as u32;
    let mut v32863: u8 = (v32861 as u64 ^ v32859 as u64) as u8;
    let mut v32864: u8 = (v32863 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v32865: u8 = (v32864 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v32866: u32 = v32865 as u32;
    let mut v32867: u64 = v32865 as u64;
    let mut v32868: u32 = (v32866 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v32869: u32 = ((v32866 as u64) << 1 as u64)
        as u32;
    let mut v32870: u32 = (v32869 as u64
        & 500 as u64 as u64) as u32;
    let mut v32871: u32 = (v32868 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v32872: u32 = (v32871 as u64).wrapping_add(v32870 as u64)
        as u32;
    let mut v32873: u64 = v32872 as u64;
    let mut v32874: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32875: u32 = (v32862 as u64 ^ v32849 as u64) as u32;
    let mut v32876: u32 = (v32875 as u64
        ^ 2724497056 as u64 as u64) as u32;
    let mut v32877: u64 = v32867 << 2 as u64;
    let mut v32878: u64 = v32877.wrapping_add(v32874);
    profile_write((*s).ctx, v32878, 4 as u64, v32873);
    let mut v32880: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v32881: u32 = v32880 as u32;
    let mut v32882: u32 = (v32876 as u64 & v32881 as u64) as u32;
    let mut v32883: u32 = ((v32882 as u64) << 1 as u64)
        as u32;
    let mut v32884: u32 = (v32883 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v32885: u32 = (v32882 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v32886: u32 = (v32885 as u64).wrapping_sub(v32884 as u64)
        as u32;
    let mut v32887: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v32888: u32 = v32887 as u32;
    let mut v32889: u32 = (v32876 as u64 & v32888 as u64) as u32;
    let mut v32890: u32 = ((v32889 as u64) << 1 as u64)
        as u32;
    let mut v32891: u32 = (v32890 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v32892: u32 = (v32889 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v32893: u32 = (v32892 as u64).wrapping_sub(v32891 as u64)
        as u32;
    let mut v32894: u32 = (v32886 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v32895: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v32896: u32 = v32895 as u32;
    let mut v32897: u32 = (v32896 as u64
        & 31 as u64 as u64) as u32;
    let mut v32898: u32 = ((v32894 as u64) << v32897) as u32;
    let mut v32899: u32 = ((v32898 as u64) << 1 as u64)
        as u32;
    let mut v32900: u32 = (v32899 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v32901: u32 = (v32893 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v32902: u32 = (v32898 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v32903: u32 = (v32902 as u64).wrapping_sub(v32900 as u64)
        as u32;
    let mut v32904: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v32905: u32 = v32904 as u32;
    let mut v32906: u32 = (v32905 as u64
        & 31 as u64 as u64) as u32;
    let mut v32907: u32 = (v32901 as u64 >> v32906) as u32;
    let mut v32908: u32 = ((v32907 as u64) << 1 as u64)
        as u32;
    let mut v32909: u32 = (v32908 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v32910: u32 = (v32907 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v32911: u32 = (v32910 as u64).wrapping_sub(v32909 as u64)
        as u32;
    let mut v32912: u32 = (v32911 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v32913: u32 = (v32903 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v32914: u32 = (v32913 as u64 | v32912 as u64) as u32;
    let mut v32915: u32 = ((v32914 as u64) << 1 as u64)
        as u32;
    let mut v32916: u32 = (v32915 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v32917: u32 = (v32914 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v32918: u32 = (v32917 as u64).wrapping_sub(v32916 as u64)
        as u32;
    let mut v32919: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v32920: u64 = v32919 ^ (*s).v14059;
    let mut v32921: u32 = v32920 as u32;
    let mut v32922: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v32923: u64 = v32877.wrapping_add(v32922);
    let mut v32924: u64 = profile_read((*s).ctx, v32923, 1 as u64);
    let mut v32925: u32 = (v32918 as u64 ^ v32921 as u64) as u32;
    let mut v32926: u32 = (v32925 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v32927: u64 = v32926 as u64;
    let mut v32928: u64 = v32924 << 2 as u64;
    let mut v32929: u64 = v32928 & 1020 as u64 as u64;
    let mut v32930: u64 = v32929.wrapping_add(v32922);
    profile_write((*s).ctx, v32930, 4 as u64, v32927);
    let mut v32932: u64 = (*s)
        .v14058
        .wrapping_add(756 as u64 as u64);
    let mut v32933: u64 = profile_read((*s).ctx, v32932, 4 as u64);
    let mut v32934: u64 = v32933 ^ (*s).v14157;
    let mut v32935: u32 = v32934 as u32;
    let mut v32936: u32 = (v32935 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v32937: u64 = v32936 as u64;
    let mut v32938: u64 = v32797
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v32938);
    let mut v32940: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v32941: u32 = (v32803 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v32942: u64 = v32877.wrapping_add(v32940);
    profile_write((*s).ctx, v32942, 4 as u64, v32937);
    let mut v32944: u64 = v32941 as i32 as u64;
    let mut v32945: u64 = v32944 << 2 as u64;
    let mut v32946: u64 = v32945.wrapping_add((*s).v61);
    let mut v32947: u64 = profile_read((*s).ctx, v32946, 4 as u64);
    let mut v32948: u64 = v32947
        & 4294967295 as u64 as u64;
    let mut v32949: u8 = ((v32948 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v32949 != 0 {
        return 144 as u32
    } else {
        (*s).v68 = 193138 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_144(mut s: *mut forward_state) -> u32 {
    let mut v32951: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v32952: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v32953: u32 = v32952 as u32;
    let mut v32954: u32 = (v32953 as u64
        & 124 as u64 as u64) as u32;
    let mut v32955: u32 = ((v32953 as u64) << 1 as u64)
        as u32;
    let mut v32956: u32 = (v32955 as u64
        & 24 as u64 as u64) as u32;
    let mut v32957: u32 = v32951 as u32;
    let mut v32958: u32 = (v32957 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v32959: u32 = (v32954 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v32960: u32 = (v32959 as u64).wrapping_sub(v32956 as u64)
        as u32;
    let mut v32961: u64 = v32958 as i32 as u64;
    let mut v32962: u32 = (v32960 as u64 >> 1 as u64)
        as u32;
    let mut v32963: u32 = (v32962 as u64
        & 126 as u64 as u64) as u32;
    let mut v32964: u32 = (v32963 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v32965: u32 = ((v32964 as u64) << 1 as u64)
        as u32;
    let mut v32966: u32 = (v32965 as u64
        & 96 as u64 as u64) as u32;
    let mut v32967: u32 = (v32964 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v32968: u32 = (v32967 as u64).wrapping_sub(v32966 as u64)
        as u32;
    let mut v32969: u32 = (v32968 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v32970: u32 = ((v32969 as u64) << 1 as u64)
        as u32;
    let mut v32971: u32 = (v32970 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v32972: u32 = (v32969 as u64).wrapping_sub(v32971 as u64)
        as u32;
    let mut v32973: u32 = (v32972 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v32974: u32 = (v32973 as u64
        ^ 428247057 as u64 as u64) as u32;
    let mut v32975: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v32976: u32 = v32975 as u32;
    let mut v32977: u32 = (v32974 as u64 & v32976 as u64) as u32;
    let mut v32978: u32 = ((v32977 as u64) << 1 as u64)
        as u32;
    let mut v32979: u32 = (v32978 as u64
        & 206 as u64 as u64) as u32;
    let mut v32980: u32 = (v32977 as u64).wrapping_sub(v32979 as u64)
        as u32;
    let mut v32981: u8 = v32980 as u8;
    let mut v32982: u8 = (v32981 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v32983: u8 = (v32982 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v32984: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v32985: u8 = v32984 as u8;
    let mut v32986: u8 = (v32985 as u64
        & 31 as u64 as u64) as u8;
    let mut v32987: u8 = (v32983 as u64 >> v32986 as i32)
        as u8;
    let mut v32988: u64 = v32961 << 3 as u64;
    let mut v32989: u64 = v32988.wrapping_add((*s).v84);
    let mut v32990: u64 = profile_read((*s).ctx, v32989, 8 as u64);
    let mut v32991: u8 = ((v32987 as u64) << 1 as u64)
        as u8;
    let mut v32992: u8 = v32973 as u8;
    let mut v32993: u8 = (v32992 as u64
        ^ 17 as u64 as u64) as u8;
    let mut v32994: u8 = (v32991 as u64
        & 20 as u64 as u64) as u8;
    let mut v32995: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v32996: u8 = v32995 as u8;
    let mut v32997: u8 = (v32996 as u64
        & 31 as u64 as u64) as u8;
    let mut v32998: u8 = ((v32993 as u64) << v32997 as i32)
        as u8;
    let mut v32999: u8 = ((v32998 as u64) << 1 as u64)
        as u8;
    let mut v33000: u8 = (v32999 as u64
        & 100 as u64 as u64) as u8;
    let mut v33001: u64 = v32990
        .wrapping_add(18446744072017982550 as u64 as u64);
    let mut v33002: u64 = profile_read((*s).ctx, v33001, 4 as u64);
    let mut v33003: u32 = v33002 as u32;
    let mut v33004: u32 = (v33003 as u64
        ^ 2885863631 as u64 as u64) as u32;
    let mut v33005: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v33006: u32 = v33005 as u32;
    let mut v33007: u32 = (v33004 as u64 & v33006 as u64) as u32;
    let mut v33008: u32 = ((v33007 as u64) << 1 as u64)
        as u32;
    let mut v33009: u32 = (v33008 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v33010: u32 = (v33007 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v33011: u32 = (v33010 as u64).wrapping_sub(v33009 as u64)
        as u32;
    let mut v33012: u8 = (v32987 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v33013: u8 = (v33012 as u64).wrapping_sub(v32994 as u64)
        as u8;
    let mut v33014: u8 = (v32998 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v33015: u8 = (v33014 as u64).wrapping_sub(v33000 as u64)
        as u8;
    let mut v33016: u32 = (v33011 as u64 >> 1 as u64)
        as u32;
    let mut v33017: u8 = (v33015 as u64 ^ v33013 as u64) as u8;
    let mut v33018: u8 = (v33017 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v33019: u8 = (v33018 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v33020: u32 = v33019 as u32;
    let mut v33021: u64 = v33019 as u64;
    let mut v33022: u32 = (v33020 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v33023: u32 = ((v33020 as u64) << 1 as u64)
        as u32;
    let mut v33024: u32 = (v33023 as u64
        & 500 as u64 as u64) as u32;
    let mut v33025: u32 = (v33022 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v33026: u32 = (v33025 as u64).wrapping_add(v33024 as u64)
        as u32;
    let mut v33027: u64 = v33026 as u64;
    let mut v33028: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33029: u32 = (v33016 as u64 ^ v33003 as u64) as u32;
    let mut v33030: u32 = (v33029 as u64
        ^ 2724497063 as u64 as u64) as u32;
    let mut v33031: u64 = v33021 << 2 as u64;
    let mut v33032: u64 = v33031.wrapping_add(v33028);
    profile_write((*s).ctx, v33032, 4 as u64, v33027);
    let mut v33034: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v33035: u32 = v33034 as u32;
    let mut v33036: u32 = (v33030 as u64 & v33035 as u64) as u32;
    let mut v33037: u32 = ((v33036 as u64) << 1 as u64)
        as u32;
    let mut v33038: u32 = (v33037 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v33039: u32 = (v33036 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v33040: u32 = (v33039 as u64).wrapping_sub(v33038 as u64)
        as u32;
    let mut v33041: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v33042: u32 = v33041 as u32;
    let mut v33043: u32 = (v33030 as u64 & v33042 as u64) as u32;
    let mut v33044: u32 = ((v33043 as u64) << 1 as u64)
        as u32;
    let mut v33045: u32 = (v33044 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v33046: u32 = (v33043 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v33047: u32 = (v33046 as u64).wrapping_sub(v33045 as u64)
        as u32;
    let mut v33048: u32 = (v33040 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v33049: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v33050: u32 = v33049 as u32;
    let mut v33051: u32 = (v33050 as u64
        & 31 as u64 as u64) as u32;
    let mut v33052: u32 = ((v33048 as u64) << v33051) as u32;
    let mut v33053: u32 = ((v33052 as u64) << 1 as u64)
        as u32;
    let mut v33054: u32 = (v33053 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v33055: u32 = (v33047 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v33056: u32 = (v33052 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v33057: u32 = (v33056 as u64).wrapping_sub(v33054 as u64)
        as u32;
    let mut v33058: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v33059: u32 = v33058 as u32;
    let mut v33060: u32 = (v33059 as u64
        & 31 as u64 as u64) as u32;
    let mut v33061: u32 = (v33055 as u64 >> v33060) as u32;
    let mut v33062: u32 = ((v33061 as u64) << 1 as u64)
        as u32;
    let mut v33063: u32 = (v33062 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v33064: u32 = (v33061 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v33065: u32 = (v33064 as u64).wrapping_sub(v33063 as u64)
        as u32;
    let mut v33066: u32 = (v33065 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v33067: u32 = (v33057 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v33068: u32 = (v33067 as u64 | v33066 as u64) as u32;
    let mut v33069: u32 = ((v33068 as u64) << 1 as u64)
        as u32;
    let mut v33070: u32 = (v33069 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v33071: u32 = (v33068 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v33072: u32 = (v33071 as u64).wrapping_sub(v33070 as u64)
        as u32;
    let mut v33073: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v33074: u64 = v33073 ^ (*s).v14059;
    let mut v33075: u32 = v33074 as u32;
    let mut v33076: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33077: u64 = v33031.wrapping_add(v33076);
    let mut v33078: u64 = profile_read((*s).ctx, v33077, 1 as u64);
    let mut v33079: u32 = (v33072 as u64 ^ v33075 as u64) as u32;
    let mut v33080: u32 = (v33079 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v33081: u64 = v33080 as u64;
    let mut v33082: u64 = v33078 << 2 as u64;
    let mut v33083: u64 = v33082 & 1020 as u64 as u64;
    let mut v33084: u64 = v33083.wrapping_add(v33076);
    profile_write((*s).ctx, v33084, 4 as u64, v33081);
    let mut v33086: u64 = (*s)
        .v14058
        .wrapping_add(744 as u64 as u64);
    let mut v33087: u64 = profile_read((*s).ctx, v33086, 4 as u64);
    let mut v33088: u64 = v33087 ^ (*s).v14157;
    let mut v33089: u32 = v33088 as u32;
    let mut v33090: u32 = (v33089 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v33091: u64 = v33090 as u64;
    let mut v33092: u64 = v32951
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v33092);
    let mut v33094: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v33095: u32 = (v32957 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v33096: u64 = v33031.wrapping_add(v33094);
    profile_write((*s).ctx, v33096, 4 as u64, v33091);
    let mut v33098: u64 = v33095 as i32 as u64;
    let mut v33099: u64 = v33098 << 2 as u64;
    let mut v33100: u64 = v33099.wrapping_add((*s).v61);
    let mut v33101: u64 = profile_read((*s).ctx, v33100, 4 as u64);
    let mut v33102: u64 = v33101
        & 4294967295 as u64 as u64;
    let mut v33103: u8 = ((v33102 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v33103 != 0 {
        return 145 as u32
    } else {
        (*s).v68 = 193290 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_145(mut s: *mut forward_state) -> u32 {
    let mut v33105: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v33106: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v33107: u32 = v33106 as u32;
    let mut v33108: u32 = (v33107 as u64
        & 125 as u64 as u64) as u32;
    let mut v33109: u32 = ((v33107 as u64) << 1 as u64)
        as u32;
    let mut v33110: u32 = (v33109 as u64
        & 26 as u64 as u64) as u32;
    let mut v33111: u32 = v33105 as u32;
    let mut v33112: u32 = (v33111 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v33113: u32 = (v33108 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v33114: u32 = (v33113 as u64).wrapping_sub(v33110 as u64)
        as u32;
    let mut v33115: u64 = v33112 as i32 as u64;
    let mut v33116: u32 = (v33114 as u64 >> 1 as u64)
        as u32;
    let mut v33117: u32 = (v33116 as u64
        & 127 as u64 as u64) as u32;
    let mut v33118: u32 = (v33117 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v33119: u32 = ((v33118 as u64) << 1 as u64)
        as u32;
    let mut v33120: u32 = (v33119 as u64
        & 96 as u64 as u64) as u32;
    let mut v33121: u32 = (v33118 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v33122: u32 = (v33121 as u64).wrapping_sub(v33120 as u64)
        as u32;
    let mut v33123: u32 = (v33122 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v33124: u32 = ((v33123 as u64) << 1 as u64)
        as u32;
    let mut v33125: u32 = (v33124 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v33126: u32 = (v33123 as u64).wrapping_sub(v33125 as u64)
        as u32;
    let mut v33127: u32 = (v33126 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v33128: u32 = (v33127 as u64
        ^ 428247056 as u64 as u64) as u32;
    let mut v33129: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v33130: u32 = v33129 as u32;
    let mut v33131: u32 = (v33128 as u64 & v33130 as u64) as u32;
    let mut v33132: u32 = ((v33131 as u64) << 1 as u64)
        as u32;
    let mut v33133: u32 = (v33132 as u64
        & 206 as u64 as u64) as u32;
    let mut v33134: u32 = (v33131 as u64).wrapping_sub(v33133 as u64)
        as u32;
    let mut v33135: u8 = v33134 as u8;
    let mut v33136: u8 = (v33135 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v33137: u8 = (v33136 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v33138: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v33139: u8 = v33138 as u8;
    let mut v33140: u8 = (v33139 as u64
        & 31 as u64 as u64) as u8;
    let mut v33141: u8 = (v33137 as u64 >> v33140 as i32)
        as u8;
    let mut v33142: u64 = v33115 << 3 as u64;
    let mut v33143: u64 = v33142.wrapping_add((*s).v84);
    let mut v33144: u64 = profile_read((*s).ctx, v33143, 8 as u64);
    let mut v33145: u8 = ((v33141 as u64) << 1 as u64)
        as u8;
    let mut v33146: u8 = v33127 as u8;
    let mut v33147: u8 = (v33146 as u64
        ^ 16 as u64 as u64) as u8;
    let mut v33148: u8 = (v33145 as u64
        & 20 as u64 as u64) as u8;
    let mut v33149: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v33150: u8 = v33149 as u8;
    let mut v33151: u8 = (v33150 as u64
        & 31 as u64 as u64) as u8;
    let mut v33152: u8 = ((v33147 as u64) << v33151 as i32)
        as u8;
    let mut v33153: u8 = ((v33152 as u64) << 1 as u64)
        as u8;
    let mut v33154: u8 = (v33153 as u64
        & 100 as u64 as u64) as u8;
    let mut v33155: u64 = v33144
        .wrapping_add(18446744072017982546 as u64 as u64);
    let mut v33156: u64 = profile_read((*s).ctx, v33155, 4 as u64);
    let mut v33157: u32 = v33156 as u32;
    let mut v33158: u32 = (v33157 as u64
        ^ 2885863630 as u64 as u64) as u32;
    let mut v33159: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v33160: u32 = v33159 as u32;
    let mut v33161: u32 = (v33158 as u64 & v33160 as u64) as u32;
    let mut v33162: u32 = ((v33161 as u64) << 1 as u64)
        as u32;
    let mut v33163: u32 = (v33162 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v33164: u32 = (v33161 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v33165: u32 = (v33164 as u64).wrapping_sub(v33163 as u64)
        as u32;
    let mut v33166: u8 = (v33141 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v33167: u8 = (v33166 as u64).wrapping_sub(v33148 as u64)
        as u8;
    let mut v33168: u8 = (v33152 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v33169: u8 = (v33168 as u64).wrapping_sub(v33154 as u64)
        as u8;
    let mut v33170: u32 = (v33165 as u64 >> 1 as u64)
        as u32;
    let mut v33171: u8 = (v33169 as u64 ^ v33167 as u64) as u8;
    let mut v33172: u8 = (v33171 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v33173: u8 = (v33172 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v33174: u32 = v33173 as u32;
    let mut v33175: u64 = v33173 as u64;
    let mut v33176: u32 = (v33174 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v33177: u32 = ((v33174 as u64) << 1 as u64)
        as u32;
    let mut v33178: u32 = (v33177 as u64
        & 500 as u64 as u64) as u32;
    let mut v33179: u32 = (v33176 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v33180: u32 = (v33179 as u64).wrapping_add(v33178 as u64)
        as u32;
    let mut v33181: u64 = v33180 as u64;
    let mut v33182: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33183: u32 = (v33170 as u64 ^ v33157 as u64) as u32;
    let mut v33184: u32 = (v33183 as u64
        ^ 2724497062 as u64 as u64) as u32;
    let mut v33185: u64 = v33175 << 2 as u64;
    let mut v33186: u64 = v33185.wrapping_add(v33182);
    profile_write((*s).ctx, v33186, 4 as u64, v33181);
    let mut v33188: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v33189: u32 = v33188 as u32;
    let mut v33190: u32 = (v33184 as u64 & v33189 as u64) as u32;
    let mut v33191: u32 = ((v33190 as u64) << 1 as u64)
        as u32;
    let mut v33192: u32 = (v33191 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v33193: u32 = (v33190 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v33194: u32 = (v33193 as u64).wrapping_sub(v33192 as u64)
        as u32;
    let mut v33195: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v33196: u32 = v33195 as u32;
    let mut v33197: u32 = (v33184 as u64 & v33196 as u64) as u32;
    let mut v33198: u32 = ((v33197 as u64) << 1 as u64)
        as u32;
    let mut v33199: u32 = (v33198 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v33200: u32 = (v33197 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v33201: u32 = (v33200 as u64).wrapping_sub(v33199 as u64)
        as u32;
    let mut v33202: u32 = (v33194 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v33203: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v33204: u32 = v33203 as u32;
    let mut v33205: u32 = (v33204 as u64
        & 31 as u64 as u64) as u32;
    let mut v33206: u32 = ((v33202 as u64) << v33205) as u32;
    let mut v33207: u32 = ((v33206 as u64) << 1 as u64)
        as u32;
    let mut v33208: u32 = (v33207 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v33209: u32 = (v33201 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v33210: u32 = (v33206 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v33211: u32 = (v33210 as u64).wrapping_sub(v33208 as u64)
        as u32;
    let mut v33212: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v33213: u32 = v33212 as u32;
    let mut v33214: u32 = (v33213 as u64
        & 31 as u64 as u64) as u32;
    let mut v33215: u32 = (v33209 as u64 >> v33214) as u32;
    let mut v33216: u32 = ((v33215 as u64) << 1 as u64)
        as u32;
    let mut v33217: u32 = (v33216 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v33218: u32 = (v33215 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v33219: u32 = (v33218 as u64).wrapping_sub(v33217 as u64)
        as u32;
    let mut v33220: u32 = (v33219 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v33221: u32 = (v33211 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v33222: u32 = (v33221 as u64 | v33220 as u64) as u32;
    let mut v33223: u32 = ((v33222 as u64) << 1 as u64)
        as u32;
    let mut v33224: u32 = (v33223 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v33225: u32 = (v33222 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v33226: u32 = (v33225 as u64).wrapping_sub(v33224 as u64)
        as u32;
    let mut v33227: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v33228: u64 = v33227 ^ (*s).v14059;
    let mut v33229: u32 = v33228 as u32;
    let mut v33230: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33231: u64 = v33185.wrapping_add(v33230);
    let mut v33232: u64 = profile_read((*s).ctx, v33231, 1 as u64);
    let mut v33233: u32 = (v33226 as u64 ^ v33229 as u64) as u32;
    let mut v33234: u32 = (v33233 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v33235: u64 = v33234 as u64;
    let mut v33236: u64 = v33232 << 2 as u64;
    let mut v33237: u64 = v33236 & 1020 as u64 as u64;
    let mut v33238: u64 = v33237.wrapping_add(v33230);
    profile_write((*s).ctx, v33238, 4 as u64, v33235);
    let mut v33240: u64 = (*s)
        .v14058
        .wrapping_add(748 as u64 as u64);
    let mut v33241: u64 = profile_read((*s).ctx, v33240, 4 as u64);
    let mut v33242: u64 = v33241 ^ (*s).v14157;
    let mut v33243: u32 = v33242 as u32;
    let mut v33244: u32 = (v33243 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v33245: u64 = v33244 as u64;
    let mut v33246: u64 = v33105
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v33246);
    let mut v33248: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v33249: u32 = (v33111 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v33250: u64 = v33185.wrapping_add(v33248);
    profile_write((*s).ctx, v33250, 4 as u64, v33245);
    let mut v33252: u64 = v33249 as i32 as u64;
    let mut v33253: u64 = v33252 << 2 as u64;
    let mut v33254: u64 = v33253.wrapping_add((*s).v61);
    let mut v33255: u64 = profile_read((*s).ctx, v33254, 4 as u64);
    let mut v33256: u64 = v33255
        & 4294967295 as u64 as u64;
    let mut v33257: u8 = ((v33256 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v33257 != 0 {
        return 146 as u32
    } else {
        (*s).v68 = 193442 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_146(mut s: *mut forward_state) -> u32 {
    let mut v33259: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v33260: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v33261: u32 = v33260 as u32;
    let mut v33262: u32 = (v33261 as u64
        & 126 as u64 as u64) as u32;
    let mut v33263: u32 = ((v33261 as u64) << 1 as u64)
        as u32;
    let mut v33264: u32 = (v33263 as u64
        & 24 as u64 as u64) as u32;
    let mut v33265: u32 = v33259 as u32;
    let mut v33266: u32 = (v33265 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v33267: u32 = (v33262 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v33268: u32 = (v33267 as u64).wrapping_sub(v33264 as u64)
        as u32;
    let mut v33269: u64 = v33266 as i32 as u64;
    let mut v33270: u32 = (v33268 as u64 >> 1 as u64)
        as u32;
    let mut v33271: u32 = (v33270 as u64
        & 127 as u64 as u64) as u32;
    let mut v33272: u32 = (v33271 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v33273: u32 = ((v33272 as u64) << 1 as u64)
        as u32;
    let mut v33274: u32 = (v33273 as u64
        & 96 as u64 as u64) as u32;
    let mut v33275: u32 = (v33272 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v33276: u32 = (v33275 as u64).wrapping_sub(v33274 as u64)
        as u32;
    let mut v33277: u32 = (v33276 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v33278: u32 = ((v33277 as u64) << 1 as u64)
        as u32;
    let mut v33279: u32 = (v33278 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v33280: u32 = (v33277 as u64).wrapping_sub(v33279 as u64)
        as u32;
    let mut v33281: u32 = (v33280 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v33282: u32 = (v33281 as u64
        ^ 428247059 as u64 as u64) as u32;
    let mut v33283: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v33284: u32 = v33283 as u32;
    let mut v33285: u32 = (v33282 as u64 & v33284 as u64) as u32;
    let mut v33286: u32 = ((v33285 as u64) << 1 as u64)
        as u32;
    let mut v33287: u32 = (v33286 as u64
        & 206 as u64 as u64) as u32;
    let mut v33288: u32 = (v33285 as u64).wrapping_sub(v33287 as u64)
        as u32;
    let mut v33289: u8 = v33288 as u8;
    let mut v33290: u8 = (v33289 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v33291: u8 = (v33290 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v33292: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v33293: u8 = v33292 as u8;
    let mut v33294: u8 = (v33293 as u64
        & 31 as u64 as u64) as u8;
    let mut v33295: u8 = (v33291 as u64 >> v33294 as i32)
        as u8;
    let mut v33296: u64 = v33269 << 3 as u64;
    let mut v33297: u64 = v33296.wrapping_add((*s).v84);
    let mut v33298: u64 = profile_read((*s).ctx, v33297, 8 as u64);
    let mut v33299: u8 = ((v33295 as u64) << 1 as u64)
        as u8;
    let mut v33300: u8 = v33281 as u8;
    let mut v33301: u8 = (v33300 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v33302: u8 = (v33299 as u64
        & 20 as u64 as u64) as u8;
    let mut v33303: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v33304: u8 = v33303 as u8;
    let mut v33305: u8 = (v33304 as u64
        & 31 as u64 as u64) as u8;
    let mut v33306: u8 = ((v33301 as u64) << v33305 as i32)
        as u8;
    let mut v33307: u8 = ((v33306 as u64) << 1 as u64)
        as u8;
    let mut v33308: u8 = (v33307 as u64
        & 100 as u64 as u64) as u8;
    let mut v33309: u64 = v33298
        .wrapping_add(18446744072017982542 as u64 as u64);
    let mut v33310: u64 = profile_read((*s).ctx, v33309, 4 as u64);
    let mut v33311: u32 = v33310 as u32;
    let mut v33312: u32 = (v33311 as u64
        ^ 2885863629 as u64 as u64) as u32;
    let mut v33313: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v33314: u32 = v33313 as u32;
    let mut v33315: u32 = (v33312 as u64 & v33314 as u64) as u32;
    let mut v33316: u32 = ((v33315 as u64) << 1 as u64)
        as u32;
    let mut v33317: u32 = (v33316 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v33318: u32 = (v33315 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v33319: u32 = (v33318 as u64).wrapping_sub(v33317 as u64)
        as u32;
    let mut v33320: u8 = (v33295 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v33321: u8 = (v33320 as u64).wrapping_sub(v33302 as u64)
        as u8;
    let mut v33322: u8 = (v33306 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v33323: u8 = (v33322 as u64).wrapping_sub(v33308 as u64)
        as u8;
    let mut v33324: u32 = (v33319 as u64 >> 1 as u64)
        as u32;
    let mut v33325: u8 = (v33323 as u64 ^ v33321 as u64) as u8;
    let mut v33326: u8 = (v33325 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v33327: u8 = (v33326 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v33328: u32 = v33327 as u32;
    let mut v33329: u64 = v33327 as u64;
    let mut v33330: u32 = (v33328 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v33331: u32 = ((v33328 as u64) << 1 as u64)
        as u32;
    let mut v33332: u32 = (v33331 as u64
        & 500 as u64 as u64) as u32;
    let mut v33333: u32 = (v33330 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v33334: u32 = (v33333 as u64).wrapping_add(v33332 as u64)
        as u32;
    let mut v33335: u64 = v33334 as u64;
    let mut v33336: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33337: u32 = (v33324 as u64 ^ v33311 as u64) as u32;
    let mut v33338: u32 = (v33337 as u64
        ^ 2724497061 as u64 as u64) as u32;
    let mut v33339: u64 = v33329 << 2 as u64;
    let mut v33340: u64 = v33339.wrapping_add(v33336);
    profile_write((*s).ctx, v33340, 4 as u64, v33335);
    let mut v33342: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v33343: u32 = v33342 as u32;
    let mut v33344: u32 = (v33338 as u64 & v33343 as u64) as u32;
    let mut v33345: u32 = ((v33344 as u64) << 1 as u64)
        as u32;
    let mut v33346: u32 = (v33345 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v33347: u32 = (v33344 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v33348: u32 = (v33347 as u64).wrapping_sub(v33346 as u64)
        as u32;
    let mut v33349: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v33350: u32 = v33349 as u32;
    let mut v33351: u32 = (v33338 as u64 & v33350 as u64) as u32;
    let mut v33352: u32 = ((v33351 as u64) << 1 as u64)
        as u32;
    let mut v33353: u32 = (v33352 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v33354: u32 = (v33351 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v33355: u32 = (v33354 as u64).wrapping_sub(v33353 as u64)
        as u32;
    let mut v33356: u32 = (v33348 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v33357: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v33358: u32 = v33357 as u32;
    let mut v33359: u32 = (v33358 as u64
        & 31 as u64 as u64) as u32;
    let mut v33360: u32 = ((v33356 as u64) << v33359) as u32;
    let mut v33361: u32 = ((v33360 as u64) << 1 as u64)
        as u32;
    let mut v33362: u32 = (v33361 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v33363: u32 = (v33355 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v33364: u32 = (v33360 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v33365: u32 = (v33364 as u64).wrapping_sub(v33362 as u64)
        as u32;
    let mut v33366: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v33367: u32 = v33366 as u32;
    let mut v33368: u32 = (v33367 as u64
        & 31 as u64 as u64) as u32;
    let mut v33369: u32 = (v33363 as u64 >> v33368) as u32;
    let mut v33370: u32 = ((v33369 as u64) << 1 as u64)
        as u32;
    let mut v33371: u32 = (v33370 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v33372: u32 = (v33369 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v33373: u32 = (v33372 as u64).wrapping_sub(v33371 as u64)
        as u32;
    let mut v33374: u32 = (v33373 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v33375: u32 = (v33365 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v33376: u32 = (v33375 as u64 | v33374 as u64) as u32;
    let mut v33377: u32 = ((v33376 as u64) << 1 as u64)
        as u32;
    let mut v33378: u32 = (v33377 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v33379: u32 = (v33376 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v33380: u32 = (v33379 as u64).wrapping_sub(v33378 as u64)
        as u32;
    let mut v33381: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v33382: u64 = v33381 ^ (*s).v14059;
    let mut v33383: u32 = v33382 as u32;
    let mut v33384: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33385: u64 = v33339.wrapping_add(v33384);
    let mut v33386: u64 = profile_read((*s).ctx, v33385, 1 as u64);
    let mut v33387: u32 = (v33380 as u64 ^ v33383 as u64) as u32;
    let mut v33388: u32 = (v33387 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v33389: u64 = v33388 as u64;
    let mut v33390: u64 = v33386 << 2 as u64;
    let mut v33391: u64 = v33390 & 1020 as u64 as u64;
    let mut v33392: u64 = v33391.wrapping_add(v33384);
    profile_write((*s).ctx, v33392, 4 as u64, v33389);
    let mut v33394: u64 = (*s)
        .v14058
        .wrapping_add(736 as u64 as u64);
    let mut v33395: u64 = profile_read((*s).ctx, v33394, 4 as u64);
    let mut v33396: u64 = v33395 ^ (*s).v14157;
    let mut v33397: u32 = v33396 as u32;
    let mut v33398: u32 = (v33397 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v33399: u64 = v33398 as u64;
    let mut v33400: u64 = v33259
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v33400);
    let mut v33402: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v33403: u32 = (v33265 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v33404: u64 = v33339.wrapping_add(v33402);
    profile_write((*s).ctx, v33404, 4 as u64, v33399);
    let mut v33406: u64 = v33403 as i32 as u64;
    let mut v33407: u64 = v33406 << 2 as u64;
    let mut v33408: u64 = v33407.wrapping_add((*s).v61);
    let mut v33409: u64 = profile_read((*s).ctx, v33408, 4 as u64);
    let mut v33410: u64 = v33409
        & 4294967295 as u64 as u64;
    let mut v33411: u8 = ((v33410 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v33411 != 0 {
        return 147 as u32
    } else {
        (*s).v68 = 193594 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_147(mut s: *mut forward_state) -> u32 {
    let mut v33413: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v33414: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v33415: u32 = v33414 as u32;
    let mut v33416: u32 = (v33415 as u64
        & 127 as u64 as u64) as u32;
    let mut v33417: u32 = ((v33415 as u64) << 1 as u64)
        as u32;
    let mut v33418: u32 = (v33417 as u64
        & 26 as u64 as u64) as u32;
    let mut v33419: u32 = v33413 as u32;
    let mut v33420: u32 = (v33419 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v33421: u32 = (v33416 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v33422: u32 = (v33421 as u64).wrapping_sub(v33418 as u64)
        as u32;
    let mut v33423: u64 = v33420 as i32 as u64;
    let mut v33424: u32 = (v33422 as u64 >> 1 as u64)
        as u32;
    let mut v33425: u32 = (v33424 as u64
        & 127 as u64 as u64) as u32;
    let mut v33426: u32 = (v33425 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v33427: u32 = ((v33426 as u64) << 1 as u64)
        as u32;
    let mut v33428: u32 = (v33427 as u64
        & 96 as u64 as u64) as u32;
    let mut v33429: u32 = (v33426 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v33430: u32 = (v33429 as u64).wrapping_sub(v33428 as u64)
        as u32;
    let mut v33431: u32 = (v33430 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v33432: u32 = ((v33431 as u64) << 1 as u64)
        as u32;
    let mut v33433: u32 = (v33432 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v33434: u32 = (v33431 as u64).wrapping_sub(v33433 as u64)
        as u32;
    let mut v33435: u32 = (v33434 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v33436: u32 = (v33435 as u64
        ^ 428247058 as u64 as u64) as u32;
    let mut v33437: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v33438: u32 = v33437 as u32;
    let mut v33439: u32 = (v33436 as u64 & v33438 as u64) as u32;
    let mut v33440: u32 = ((v33439 as u64) << 1 as u64)
        as u32;
    let mut v33441: u32 = (v33440 as u64
        & 206 as u64 as u64) as u32;
    let mut v33442: u32 = (v33439 as u64).wrapping_sub(v33441 as u64)
        as u32;
    let mut v33443: u8 = v33442 as u8;
    let mut v33444: u8 = (v33443 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v33445: u8 = (v33444 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v33446: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v33447: u8 = v33446 as u8;
    let mut v33448: u8 = (v33447 as u64
        & 31 as u64 as u64) as u8;
    let mut v33449: u8 = (v33445 as u64 >> v33448 as i32)
        as u8;
    let mut v33450: u64 = v33423 << 3 as u64;
    let mut v33451: u64 = v33450.wrapping_add((*s).v84);
    let mut v33452: u64 = profile_read((*s).ctx, v33451, 8 as u64);
    let mut v33453: u8 = ((v33449 as u64) << 1 as u64)
        as u8;
    let mut v33454: u8 = v33435 as u8;
    let mut v33455: u8 = (v33454 as u64
        ^ 18 as u64 as u64) as u8;
    let mut v33456: u8 = (v33453 as u64
        & 20 as u64 as u64) as u8;
    let mut v33457: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v33458: u8 = v33457 as u8;
    let mut v33459: u8 = (v33458 as u64
        & 31 as u64 as u64) as u8;
    let mut v33460: u8 = ((v33455 as u64) << v33459 as i32)
        as u8;
    let mut v33461: u8 = ((v33460 as u64) << 1 as u64)
        as u8;
    let mut v33462: u8 = (v33461 as u64
        & 100 as u64 as u64) as u8;
    let mut v33463: u64 = v33452
        .wrapping_add(18446744072017982538 as u64 as u64);
    let mut v33464: u64 = profile_read((*s).ctx, v33463, 4 as u64);
    let mut v33465: u32 = v33464 as u32;
    let mut v33466: u32 = (v33465 as u64
        ^ 2885863628 as u64 as u64) as u32;
    let mut v33467: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v33468: u32 = v33467 as u32;
    let mut v33469: u32 = (v33466 as u64 & v33468 as u64) as u32;
    let mut v33470: u32 = ((v33469 as u64) << 1 as u64)
        as u32;
    let mut v33471: u32 = (v33470 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v33472: u32 = (v33469 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v33473: u32 = (v33472 as u64).wrapping_sub(v33471 as u64)
        as u32;
    let mut v33474: u8 = (v33449 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v33475: u8 = (v33474 as u64).wrapping_sub(v33456 as u64)
        as u8;
    let mut v33476: u8 = (v33460 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v33477: u8 = (v33476 as u64).wrapping_sub(v33462 as u64)
        as u8;
    let mut v33478: u32 = (v33473 as u64 >> 1 as u64)
        as u32;
    let mut v33479: u8 = (v33477 as u64 ^ v33475 as u64) as u8;
    let mut v33480: u8 = (v33479 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v33481: u8 = (v33480 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v33482: u32 = v33481 as u32;
    let mut v33483: u64 = v33481 as u64;
    let mut v33484: u32 = (v33482 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v33485: u32 = ((v33482 as u64) << 1 as u64)
        as u32;
    let mut v33486: u32 = (v33485 as u64
        & 500 as u64 as u64) as u32;
    let mut v33487: u32 = (v33484 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v33488: u32 = (v33487 as u64).wrapping_add(v33486 as u64)
        as u32;
    let mut v33489: u64 = v33488 as u64;
    let mut v33490: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33491: u32 = (v33478 as u64 ^ v33465 as u64) as u32;
    let mut v33492: u32 = (v33491 as u64
        ^ 2724497060 as u64 as u64) as u32;
    let mut v33493: u64 = v33483 << 2 as u64;
    let mut v33494: u64 = v33493.wrapping_add(v33490);
    profile_write((*s).ctx, v33494, 4 as u64, v33489);
    let mut v33496: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v33497: u32 = v33496 as u32;
    let mut v33498: u32 = (v33492 as u64 & v33497 as u64) as u32;
    let mut v33499: u32 = ((v33498 as u64) << 1 as u64)
        as u32;
    let mut v33500: u32 = (v33499 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v33501: u32 = (v33498 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v33502: u32 = (v33501 as u64).wrapping_sub(v33500 as u64)
        as u32;
    let mut v33503: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v33504: u32 = v33503 as u32;
    let mut v33505: u32 = (v33492 as u64 & v33504 as u64) as u32;
    let mut v33506: u32 = ((v33505 as u64) << 1 as u64)
        as u32;
    let mut v33507: u32 = (v33506 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v33508: u32 = (v33505 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v33509: u32 = (v33508 as u64).wrapping_sub(v33507 as u64)
        as u32;
    let mut v33510: u32 = (v33502 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v33511: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v33512: u32 = v33511 as u32;
    let mut v33513: u32 = (v33512 as u64
        & 31 as u64 as u64) as u32;
    let mut v33514: u32 = ((v33510 as u64) << v33513) as u32;
    let mut v33515: u32 = ((v33514 as u64) << 1 as u64)
        as u32;
    let mut v33516: u32 = (v33515 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v33517: u32 = (v33509 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v33518: u32 = (v33514 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v33519: u32 = (v33518 as u64).wrapping_sub(v33516 as u64)
        as u32;
    let mut v33520: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v33521: u32 = v33520 as u32;
    let mut v33522: u32 = (v33521 as u64
        & 31 as u64 as u64) as u32;
    let mut v33523: u32 = (v33517 as u64 >> v33522) as u32;
    let mut v33524: u32 = ((v33523 as u64) << 1 as u64)
        as u32;
    let mut v33525: u32 = (v33524 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v33526: u32 = (v33523 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v33527: u32 = (v33526 as u64).wrapping_sub(v33525 as u64)
        as u32;
    let mut v33528: u32 = (v33527 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v33529: u32 = (v33519 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v33530: u32 = (v33529 as u64 | v33528 as u64) as u32;
    let mut v33531: u32 = ((v33530 as u64) << 1 as u64)
        as u32;
    let mut v33532: u32 = (v33531 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v33533: u32 = (v33530 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v33534: u32 = (v33533 as u64).wrapping_sub(v33532 as u64)
        as u32;
    let mut v33535: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v33536: u64 = v33535 ^ (*s).v14059;
    let mut v33537: u32 = v33536 as u32;
    let mut v33538: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33539: u64 = v33493.wrapping_add(v33538);
    let mut v33540: u64 = profile_read((*s).ctx, v33539, 1 as u64);
    let mut v33541: u32 = (v33534 as u64 ^ v33537 as u64) as u32;
    let mut v33542: u32 = (v33541 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v33543: u64 = v33542 as u64;
    let mut v33544: u64 = v33540 << 2 as u64;
    let mut v33545: u64 = v33544 & 1020 as u64 as u64;
    let mut v33546: u64 = v33545.wrapping_add(v33538);
    profile_write((*s).ctx, v33546, 4 as u64, v33543);
    let mut v33548: u64 = (*s)
        .v14058
        .wrapping_add(740 as u64 as u64);
    let mut v33549: u64 = profile_read((*s).ctx, v33548, 4 as u64);
    let mut v33550: u64 = v33549 ^ (*s).v14157;
    let mut v33551: u32 = v33550 as u32;
    let mut v33552: u32 = (v33551 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v33553: u64 = v33552 as u64;
    let mut v33554: u64 = v33413
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v33554);
    let mut v33556: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v33557: u32 = (v33419 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v33558: u64 = v33493.wrapping_add(v33556);
    profile_write((*s).ctx, v33558, 4 as u64, v33553);
    let mut v33560: u64 = v33557 as i32 as u64;
    let mut v33561: u64 = v33560 << 2 as u64;
    let mut v33562: u64 = v33561.wrapping_add((*s).v61);
    let mut v33563: u64 = profile_read((*s).ctx, v33562, 4 as u64);
    let mut v33564: u64 = v33563
        & 4294967295 as u64 as u64;
    let mut v33565: u8 = ((v33564 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v33565 != 0 {
        return 148 as u32
    } else {
        (*s).v68 = 193746 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_148(mut s: *mut forward_state) -> u32 {
    let mut v33567: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v33568: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v33569: u32 = v33568 as u32;
    let mut v33570: u32 = v33567 as u32;
    let mut v33571: u32 = (v33570 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v33572: u64 = v33571 as i32 as u64;
    let mut v33573: u32 = (v33569 as u64 >> 1 as u64)
        as u32;
    let mut v33574: u32 = (v33573 as u64
        & 64 as u64 as u64) as u32;
    let mut v33575: u32 = (v33574 as u64
        | 679740677 as u64 as u64) as u32;
    let mut v33576: u32 = ((v33575 as u64) << 1 as u64)
        as u32;
    let mut v33577: u32 = (v33576 as u64
        & 1073744512 as u64 as u64) as u32;
    let mut v33578: u32 = (v33575 as u64).wrapping_sub(v33577 as u64)
        as u32;
    let mut v33579: u32 = (v33578 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v33580: u32 = (v33579 as u64
        ^ 428247277 as u64 as u64) as u32;
    let mut v33581: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v33582: u32 = v33581 as u32;
    let mut v33583: u32 = (v33580 as u64 & v33582 as u64) as u32;
    let mut v33584: u32 = ((v33583 as u64) << 1 as u64)
        as u32;
    let mut v33585: u32 = (v33584 as u64
        & 196 as u64 as u64) as u32;
    let mut v33586: u32 = (v33583 as u64).wrapping_sub(v33585 as u64)
        as u32;
    let mut v33587: u8 = v33586 as u8;
    let mut v33588: u8 = (v33587 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v33589: u8 = (v33588 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v33590: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v33591: u8 = v33590 as u8;
    let mut v33592: u8 = (v33591 as u64
        & 31 as u64 as u64) as u8;
    let mut v33593: u8 = (v33589 as u64 >> v33592 as i32)
        as u8;
    let mut v33594: u64 = v33572 << 3 as u64;
    let mut v33595: u64 = v33594.wrapping_add((*s).v84);
    let mut v33596: u64 = profile_read((*s).ctx, v33595, 8 as u64);
    let mut v33597: u8 = ((v33593 as u64) << 1 as u64)
        as u8;
    let mut v33598: u8 = v33579 as u8;
    let mut v33599: u8 = (v33598 as u64
        ^ 237 as u64 as u64) as u8;
    let mut v33600: u8 = (v33597 as u64
        & 20 as u64 as u64) as u8;
    let mut v33601: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v33602: u8 = v33601 as u8;
    let mut v33603: u8 = (v33602 as u64
        & 31 as u64 as u64) as u8;
    let mut v33604: u8 = ((v33599 as u64) << v33603 as i32)
        as u8;
    let mut v33605: u8 = ((v33604 as u64) << 1 as u64)
        as u8;
    let mut v33606: u8 = (v33605 as u64
        & 100 as u64 as u64) as u8;
    let mut v33607: u64 = v33596
        .wrapping_add(18446744072017982662 as u64 as u64);
    let mut v33608: u64 = profile_read((*s).ctx, v33607, 4 as u64);
    let mut v33609: u32 = v33608 as u32;
    let mut v33610: u32 = (v33609 as u64
        ^ 2885863475 as u64 as u64) as u32;
    let mut v33611: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v33612: u32 = v33611 as u32;
    let mut v33613: u32 = (v33610 as u64 & v33612 as u64) as u32;
    let mut v33614: u32 = ((v33613 as u64) << 1 as u64)
        as u32;
    let mut v33615: u32 = (v33614 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v33616: u32 = (v33613 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v33617: u32 = (v33616 as u64).wrapping_sub(v33615 as u64)
        as u32;
    let mut v33618: u8 = (v33593 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v33619: u8 = (v33618 as u64).wrapping_sub(v33600 as u64)
        as u8;
    let mut v33620: u8 = (v33604 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v33621: u8 = (v33620 as u64).wrapping_sub(v33606 as u64)
        as u8;
    let mut v33622: u32 = (v33617 as u64 >> 1 as u64)
        as u32;
    let mut v33623: u8 = (v33621 as u64 ^ v33619 as u64) as u8;
    let mut v33624: u8 = (v33623 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v33625: u8 = (v33624 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v33626: u32 = v33625 as u32;
    let mut v33627: u64 = v33625 as u64;
    let mut v33628: u32 = (v33626 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v33629: u32 = ((v33626 as u64) << 1 as u64)
        as u32;
    let mut v33630: u32 = (v33629 as u64
        & 500 as u64 as u64) as u32;
    let mut v33631: u32 = (v33628 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v33632: u32 = (v33631 as u64).wrapping_add(v33630 as u64)
        as u32;
    let mut v33633: u64 = v33632 as u64;
    let mut v33634: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33635: u32 = (v33622 as u64 ^ v33609 as u64) as u32;
    let mut v33636: u32 = (v33635 as u64
        ^ 2724496987 as u64 as u64) as u32;
    let mut v33637: u64 = v33627 << 2 as u64;
    let mut v33638: u64 = v33637.wrapping_add(v33634);
    profile_write((*s).ctx, v33638, 4 as u64, v33633);
    let mut v33640: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v33641: u32 = v33640 as u32;
    let mut v33642: u32 = (v33636 as u64 & v33641 as u64) as u32;
    let mut v33643: u32 = ((v33642 as u64) << 1 as u64)
        as u32;
    let mut v33644: u32 = (v33643 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v33645: u32 = (v33642 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v33646: u32 = (v33645 as u64).wrapping_sub(v33644 as u64)
        as u32;
    let mut v33647: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v33648: u32 = v33647 as u32;
    let mut v33649: u32 = (v33636 as u64 & v33648 as u64) as u32;
    let mut v33650: u32 = ((v33649 as u64) << 1 as u64)
        as u32;
    let mut v33651: u32 = (v33650 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v33652: u32 = (v33649 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v33653: u32 = (v33652 as u64).wrapping_sub(v33651 as u64)
        as u32;
    let mut v33654: u32 = (v33646 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v33655: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v33656: u32 = v33655 as u32;
    let mut v33657: u32 = (v33656 as u64
        & 31 as u64 as u64) as u32;
    let mut v33658: u32 = ((v33654 as u64) << v33657) as u32;
    let mut v33659: u32 = ((v33658 as u64) << 1 as u64)
        as u32;
    let mut v33660: u32 = (v33659 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v33661: u32 = (v33653 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v33662: u32 = (v33658 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v33663: u32 = (v33662 as u64).wrapping_sub(v33660 as u64)
        as u32;
    let mut v33664: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v33665: u32 = v33664 as u32;
    let mut v33666: u32 = (v33665 as u64
        & 31 as u64 as u64) as u32;
    let mut v33667: u32 = (v33661 as u64 >> v33666) as u32;
    let mut v33668: u32 = ((v33667 as u64) << 1 as u64)
        as u32;
    let mut v33669: u32 = (v33668 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v33670: u32 = (v33667 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v33671: u32 = (v33670 as u64).wrapping_sub(v33669 as u64)
        as u32;
    let mut v33672: u32 = (v33671 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v33673: u32 = (v33663 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v33674: u32 = (v33673 as u64 | v33672 as u64) as u32;
    let mut v33675: u32 = ((v33674 as u64) << 1 as u64)
        as u32;
    let mut v33676: u32 = (v33675 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v33677: u32 = (v33674 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v33678: u32 = (v33677 as u64).wrapping_sub(v33676 as u64)
        as u32;
    let mut v33679: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v33680: u64 = v33679 ^ (*s).v14059;
    let mut v33681: u32 = v33680 as u32;
    let mut v33682: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33683: u64 = v33637.wrapping_add(v33682);
    let mut v33684: u64 = profile_read((*s).ctx, v33683, 1 as u64);
    let mut v33685: u32 = (v33678 as u64 ^ v33681 as u64) as u32;
    let mut v33686: u32 = (v33685 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v33687: u64 = v33686 as u64;
    let mut v33688: u64 = v33684 << 2 as u64;
    let mut v33689: u64 = v33688 & 1020 as u64 as u64;
    let mut v33690: u64 = v33689.wrapping_add(v33682);
    profile_write((*s).ctx, v33690, 4 as u64, v33687);
    let mut v33692: u64 = (*s)
        .v14058
        .wrapping_add(280 as u64 as u64);
    let mut v33693: u64 = profile_read((*s).ctx, v33692, 4 as u64);
    let mut v33694: u64 = v33693 ^ (*s).v14157;
    let mut v33695: u32 = v33694 as u32;
    let mut v33696: u32 = (v33695 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v33697: u64 = v33696 as u64;
    let mut v33698: u64 = v33567
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v33698);
    let mut v33700: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v33701: u32 = (v33570 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v33702: u64 = v33637.wrapping_add(v33700);
    profile_write((*s).ctx, v33702, 4 as u64, v33697);
    let mut v33704: u64 = v33701 as i32 as u64;
    let mut v33705: u64 = v33704 << 2 as u64;
    let mut v33706: u64 = v33705.wrapping_add((*s).v61);
    let mut v33707: u64 = profile_read((*s).ctx, v33706, 4 as u64);
    let mut v33708: u64 = v33707
        & 4294967295 as u64 as u64;
    let mut v33709: u8 = ((v33708 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v33709 != 0 {
        return 149 as u32
    } else {
        (*s).v68 = 193898 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_149(mut s: *mut forward_state) -> u32 {
    let mut v33711: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v33712: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v33713: u32 = v33712 as u32;
    let mut v33714: u32 = (v33713 as u64
        & 129 as u64 as u64) as u32;
    let mut v33715: u32 = ((v33713 as u64) << 1 as u64)
        as u32;
    let mut v33716: u32 = (v33715 as u64
        & 2 as u64 as u64) as u32;
    let mut v33717: u32 = v33711 as u32;
    let mut v33718: u32 = (v33717 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v33719: u32 = (v33714 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v33720: u32 = (v33719 as u64).wrapping_sub(v33716 as u64)
        as u32;
    let mut v33721: u64 = v33718 as i32 as u64;
    let mut v33722: u32 = (v33720 as u64 >> 1 as u64)
        as u32;
    let mut v33723: u32 = (v33722 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v33724: u32 = ((v33723 as u64) << 1 as u64)
        as u32;
    let mut v33725: u32 = (v33724 as u64
        & 96 as u64 as u64) as u32;
    let mut v33726: u32 = (v33723 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v33727: u32 = (v33726 as u64).wrapping_sub(v33725 as u64)
        as u32;
    let mut v33728: u32 = (v33727 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v33729: u32 = ((v33728 as u64) << 1 as u64)
        as u32;
    let mut v33730: u32 = (v33729 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v33731: u32 = (v33728 as u64).wrapping_sub(v33730 as u64)
        as u32;
    let mut v33732: u32 = (v33731 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v33733: u32 = (v33732 as u64
        ^ 428247276 as u64 as u64) as u32;
    let mut v33734: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v33735: u32 = v33734 as u32;
    let mut v33736: u32 = (v33733 as u64 & v33735 as u64) as u32;
    let mut v33737: u32 = ((v33736 as u64) << 1 as u64)
        as u32;
    let mut v33738: u32 = (v33737 as u64
        & 206 as u64 as u64) as u32;
    let mut v33739: u32 = (v33736 as u64).wrapping_sub(v33738 as u64)
        as u32;
    let mut v33740: u8 = v33739 as u8;
    let mut v33741: u8 = (v33740 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v33742: u8 = (v33741 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v33743: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v33744: u8 = v33743 as u8;
    let mut v33745: u8 = (v33744 as u64
        & 31 as u64 as u64) as u8;
    let mut v33746: u8 = (v33742 as u64 >> v33745 as i32)
        as u8;
    let mut v33747: u64 = v33721 << 3 as u64;
    let mut v33748: u64 = v33747.wrapping_add((*s).v84);
    let mut v33749: u64 = profile_read((*s).ctx, v33748, 8 as u64);
    let mut v33750: u8 = ((v33746 as u64) << 1 as u64)
        as u8;
    let mut v33751: u8 = v33732 as u8;
    let mut v33752: u8 = (v33751 as u64
        ^ 236 as u64 as u64) as u8;
    let mut v33753: u8 = (v33750 as u64
        & 20 as u64 as u64) as u8;
    let mut v33754: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v33755: u8 = v33754 as u8;
    let mut v33756: u8 = (v33755 as u64
        & 31 as u64 as u64) as u8;
    let mut v33757: u8 = ((v33752 as u64) << v33756 as i32)
        as u8;
    let mut v33758: u8 = ((v33757 as u64) << 1 as u64)
        as u8;
    let mut v33759: u8 = (v33758 as u64
        & 100 as u64 as u64) as u8;
    let mut v33760: u64 = v33749
        .wrapping_add(18446744072017982658 as u64 as u64);
    let mut v33761: u64 = profile_read((*s).ctx, v33760, 4 as u64);
    let mut v33762: u32 = v33761 as u32;
    let mut v33763: u32 = (v33762 as u64
        ^ 2885863474 as u64 as u64) as u32;
    let mut v33764: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v33765: u32 = v33764 as u32;
    let mut v33766: u32 = (v33763 as u64 & v33765 as u64) as u32;
    let mut v33767: u32 = ((v33766 as u64) << 1 as u64)
        as u32;
    let mut v33768: u32 = (v33767 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v33769: u32 = (v33766 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v33770: u32 = (v33769 as u64).wrapping_sub(v33768 as u64)
        as u32;
    let mut v33771: u8 = (v33746 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v33772: u8 = (v33771 as u64).wrapping_sub(v33753 as u64)
        as u8;
    let mut v33773: u8 = (v33757 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v33774: u8 = (v33773 as u64).wrapping_sub(v33759 as u64)
        as u8;
    let mut v33775: u32 = (v33770 as u64 >> 1 as u64)
        as u32;
    let mut v33776: u8 = (v33774 as u64 ^ v33772 as u64) as u8;
    let mut v33777: u8 = (v33776 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v33778: u8 = (v33777 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v33779: u32 = v33778 as u32;
    let mut v33780: u64 = v33778 as u64;
    let mut v33781: u32 = (v33779 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v33782: u32 = ((v33779 as u64) << 1 as u64)
        as u32;
    let mut v33783: u32 = (v33782 as u64
        & 500 as u64 as u64) as u32;
    let mut v33784: u32 = (v33781 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v33785: u32 = (v33784 as u64).wrapping_add(v33783 as u64)
        as u32;
    let mut v33786: u64 = v33785 as u64;
    let mut v33787: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33788: u32 = (v33775 as u64 ^ v33762 as u64) as u32;
    let mut v33789: u32 = (v33788 as u64
        ^ 2724496986 as u64 as u64) as u32;
    let mut v33790: u64 = v33780 << 2 as u64;
    let mut v33791: u64 = v33790.wrapping_add(v33787);
    profile_write((*s).ctx, v33791, 4 as u64, v33786);
    let mut v33793: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v33794: u32 = v33793 as u32;
    let mut v33795: u32 = (v33789 as u64 & v33794 as u64) as u32;
    let mut v33796: u32 = ((v33795 as u64) << 1 as u64)
        as u32;
    let mut v33797: u32 = (v33796 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v33798: u32 = (v33795 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v33799: u32 = (v33798 as u64).wrapping_sub(v33797 as u64)
        as u32;
    let mut v33800: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v33801: u32 = v33800 as u32;
    let mut v33802: u32 = (v33789 as u64 & v33801 as u64) as u32;
    let mut v33803: u32 = ((v33802 as u64) << 1 as u64)
        as u32;
    let mut v33804: u32 = (v33803 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v33805: u32 = (v33802 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v33806: u32 = (v33805 as u64).wrapping_sub(v33804 as u64)
        as u32;
    let mut v33807: u32 = (v33799 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v33808: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v33809: u32 = v33808 as u32;
    let mut v33810: u32 = (v33809 as u64
        & 31 as u64 as u64) as u32;
    let mut v33811: u32 = ((v33807 as u64) << v33810) as u32;
    let mut v33812: u32 = ((v33811 as u64) << 1 as u64)
        as u32;
    let mut v33813: u32 = (v33812 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v33814: u32 = (v33806 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v33815: u32 = (v33811 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v33816: u32 = (v33815 as u64).wrapping_sub(v33813 as u64)
        as u32;
    let mut v33817: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v33818: u32 = v33817 as u32;
    let mut v33819: u32 = (v33818 as u64
        & 31 as u64 as u64) as u32;
    let mut v33820: u32 = (v33814 as u64 >> v33819) as u32;
    let mut v33821: u32 = ((v33820 as u64) << 1 as u64)
        as u32;
    let mut v33822: u32 = (v33821 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v33823: u32 = (v33820 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v33824: u32 = (v33823 as u64).wrapping_sub(v33822 as u64)
        as u32;
    let mut v33825: u32 = (v33824 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v33826: u32 = (v33816 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v33827: u32 = (v33826 as u64 | v33825 as u64) as u32;
    let mut v33828: u32 = ((v33827 as u64) << 1 as u64)
        as u32;
    let mut v33829: u32 = (v33828 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v33830: u32 = (v33827 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v33831: u32 = (v33830 as u64).wrapping_sub(v33829 as u64)
        as u32;
    let mut v33832: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v33833: u64 = v33832 ^ (*s).v14059;
    let mut v33834: u32 = v33833 as u32;
    let mut v33835: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33836: u64 = v33790.wrapping_add(v33835);
    let mut v33837: u64 = profile_read((*s).ctx, v33836, 1 as u64);
    let mut v33838: u32 = (v33831 as u64 ^ v33834 as u64) as u32;
    let mut v33839: u32 = (v33838 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v33840: u64 = v33839 as u64;
    let mut v33841: u64 = v33837 << 2 as u64;
    let mut v33842: u64 = v33841 & 1020 as u64 as u64;
    let mut v33843: u64 = v33842.wrapping_add(v33835);
    profile_write((*s).ctx, v33843, 4 as u64, v33840);
    let mut v33845: u64 = (*s)
        .v14058
        .wrapping_add(284 as u64 as u64);
    let mut v33846: u64 = profile_read((*s).ctx, v33845, 4 as u64);
    let mut v33847: u64 = v33846 ^ (*s).v14157;
    let mut v33848: u32 = v33847 as u32;
    let mut v33849: u32 = (v33848 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v33850: u64 = v33849 as u64;
    let mut v33851: u64 = v33711
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v33851);
    let mut v33853: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v33854: u32 = (v33717 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v33855: u64 = v33790.wrapping_add(v33853);
    profile_write((*s).ctx, v33855, 4 as u64, v33850);
    let mut v33857: u64 = v33854 as i32 as u64;
    let mut v33858: u64 = v33857 << 2 as u64;
    let mut v33859: u64 = v33858.wrapping_add((*s).v61);
    let mut v33860: u64 = profile_read((*s).ctx, v33859, 4 as u64);
    let mut v33861: u64 = v33860
        & 4294967295 as u64 as u64;
    let mut v33862: u8 = ((v33861 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v33862 != 0 {
        return 150 as u32
    } else {
        (*s).v68 = 194050 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_150(mut s: *mut forward_state) -> u32 {
    let mut v33864: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v33865: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v33866: u32 = v33865 as u32;
    let mut v33867: u32 = v33864 as u32;
    let mut v33868: u32 = (v33867 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v33869: u64 = v33868 as i32 as u64;
    let mut v33870: u32 = (v33866 as u64 >> 1 as u64)
        as u32;
    let mut v33871: u32 = (v33870 as u64
        & 65 as u64 as u64) as u32;
    let mut v33872: u32 = (v33871 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v33873: u32 = (v33872 as u64)
        .wrapping_add(139225072 as u64 as u64) as u32;
    let mut v33874: u32 = (v33873 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v33875: u32 = ((v33874 as u64) << 1 as u64)
        as u32;
    let mut v33876: u32 = (v33875 as u64
        & 1073744512 as u64 as u64) as u32;
    let mut v33877: u32 = (v33874 as u64).wrapping_sub(v33876 as u64)
        as u32;
    let mut v33878: u32 = (v33877 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v33879: u32 = (v33878 as u64
        ^ 428247279 as u64 as u64) as u32;
    let mut v33880: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v33881: u32 = v33880 as u32;
    let mut v33882: u32 = (v33879 as u64 & v33881 as u64) as u32;
    let mut v33883: u32 = ((v33882 as u64) << 1 as u64)
        as u32;
    let mut v33884: u32 = (v33883 as u64
        & 206 as u64 as u64) as u32;
    let mut v33885: u32 = (v33882 as u64).wrapping_sub(v33884 as u64)
        as u32;
    let mut v33886: u8 = v33885 as u8;
    let mut v33887: u8 = (v33886 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v33888: u8 = (v33887 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v33889: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v33890: u8 = v33889 as u8;
    let mut v33891: u8 = (v33890 as u64
        & 31 as u64 as u64) as u8;
    let mut v33892: u8 = (v33888 as u64 >> v33891 as i32)
        as u8;
    let mut v33893: u64 = v33869 << 3 as u64;
    let mut v33894: u64 = v33893.wrapping_add((*s).v84);
    let mut v33895: u64 = profile_read((*s).ctx, v33894, 8 as u64);
    let mut v33896: u8 = ((v33892 as u64) << 1 as u64)
        as u8;
    let mut v33897: u8 = v33878 as u8;
    let mut v33898: u8 = (v33897 as u64
        ^ 239 as u64 as u64) as u8;
    let mut v33899: u8 = (v33896 as u64
        & 20 as u64 as u64) as u8;
    let mut v33900: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v33901: u8 = v33900 as u8;
    let mut v33902: u8 = (v33901 as u64
        & 31 as u64 as u64) as u8;
    let mut v33903: u8 = ((v33898 as u64) << v33902 as i32)
        as u8;
    let mut v33904: u8 = ((v33903 as u64) << 1 as u64)
        as u8;
    let mut v33905: u8 = (v33904 as u64
        & 100 as u64 as u64) as u8;
    let mut v33906: u64 = v33895
        .wrapping_add(18446744072017982654 as u64 as u64);
    let mut v33907: u64 = profile_read((*s).ctx, v33906, 4 as u64);
    let mut v33908: u32 = v33907 as u32;
    let mut v33909: u32 = (v33908 as u64
        ^ 2885863473 as u64 as u64) as u32;
    let mut v33910: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v33911: u32 = v33910 as u32;
    let mut v33912: u32 = (v33909 as u64 & v33911 as u64) as u32;
    let mut v33913: u32 = ((v33912 as u64) << 1 as u64)
        as u32;
    let mut v33914: u32 = (v33913 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v33915: u32 = (v33912 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v33916: u32 = (v33915 as u64).wrapping_sub(v33914 as u64)
        as u32;
    let mut v33917: u8 = (v33892 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v33918: u8 = (v33917 as u64).wrapping_sub(v33899 as u64)
        as u8;
    let mut v33919: u8 = (v33903 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v33920: u8 = (v33919 as u64).wrapping_sub(v33905 as u64)
        as u8;
    let mut v33921: u32 = (v33916 as u64 >> 1 as u64)
        as u32;
    let mut v33922: u8 = (v33920 as u64 ^ v33918 as u64) as u8;
    let mut v33923: u8 = (v33922 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v33924: u8 = (v33923 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v33925: u32 = v33924 as u32;
    let mut v33926: u64 = v33924 as u64;
    let mut v33927: u32 = (v33925 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v33928: u32 = ((v33925 as u64) << 1 as u64)
        as u32;
    let mut v33929: u32 = (v33928 as u64
        & 500 as u64 as u64) as u32;
    let mut v33930: u32 = (v33927 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v33931: u32 = (v33930 as u64).wrapping_add(v33929 as u64)
        as u32;
    let mut v33932: u64 = v33931 as u64;
    let mut v33933: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33934: u32 = (v33921 as u64 ^ v33908 as u64) as u32;
    let mut v33935: u32 = (v33934 as u64
        ^ 2724496985 as u64 as u64) as u32;
    let mut v33936: u64 = v33926 << 2 as u64;
    let mut v33937: u64 = v33936.wrapping_add(v33933);
    profile_write((*s).ctx, v33937, 4 as u64, v33932);
    let mut v33939: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v33940: u32 = v33939 as u32;
    let mut v33941: u32 = (v33935 as u64 & v33940 as u64) as u32;
    let mut v33942: u32 = ((v33941 as u64) << 1 as u64)
        as u32;
    let mut v33943: u32 = (v33942 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v33944: u32 = (v33941 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v33945: u32 = (v33944 as u64).wrapping_sub(v33943 as u64)
        as u32;
    let mut v33946: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v33947: u32 = v33946 as u32;
    let mut v33948: u32 = (v33935 as u64 & v33947 as u64) as u32;
    let mut v33949: u32 = ((v33948 as u64) << 1 as u64)
        as u32;
    let mut v33950: u32 = (v33949 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v33951: u32 = (v33948 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v33952: u32 = (v33951 as u64).wrapping_sub(v33950 as u64)
        as u32;
    let mut v33953: u32 = (v33945 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v33954: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v33955: u32 = v33954 as u32;
    let mut v33956: u32 = (v33955 as u64
        & 31 as u64 as u64) as u32;
    let mut v33957: u32 = ((v33953 as u64) << v33956) as u32;
    let mut v33958: u32 = ((v33957 as u64) << 1 as u64)
        as u32;
    let mut v33959: u32 = (v33958 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v33960: u32 = (v33952 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v33961: u32 = (v33957 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v33962: u32 = (v33961 as u64).wrapping_sub(v33959 as u64)
        as u32;
    let mut v33963: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v33964: u32 = v33963 as u32;
    let mut v33965: u32 = (v33964 as u64
        & 31 as u64 as u64) as u32;
    let mut v33966: u32 = (v33960 as u64 >> v33965) as u32;
    let mut v33967: u32 = ((v33966 as u64) << 1 as u64)
        as u32;
    let mut v33968: u32 = (v33967 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v33969: u32 = (v33966 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v33970: u32 = (v33969 as u64).wrapping_sub(v33968 as u64)
        as u32;
    let mut v33971: u32 = (v33970 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v33972: u32 = (v33962 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v33973: u32 = (v33972 as u64 | v33971 as u64) as u32;
    let mut v33974: u32 = ((v33973 as u64) << 1 as u64)
        as u32;
    let mut v33975: u32 = (v33974 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v33976: u32 = (v33973 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v33977: u32 = (v33976 as u64).wrapping_sub(v33975 as u64)
        as u32;
    let mut v33978: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v33979: u64 = v33978 ^ (*s).v14059;
    let mut v33980: u32 = v33979 as u32;
    let mut v33981: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v33982: u64 = v33936.wrapping_add(v33981);
    let mut v33983: u64 = profile_read((*s).ctx, v33982, 1 as u64);
    let mut v33984: u32 = (v33977 as u64 ^ v33980 as u64) as u32;
    let mut v33985: u32 = (v33984 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v33986: u64 = v33985 as u64;
    let mut v33987: u64 = v33983 << 2 as u64;
    let mut v33988: u64 = v33987 & 1020 as u64 as u64;
    let mut v33989: u64 = v33988.wrapping_add(v33981);
    profile_write((*s).ctx, v33989, 4 as u64, v33986);
    let mut v33991: u64 = (*s)
        .v14058
        .wrapping_add(272 as u64 as u64);
    let mut v33992: u64 = profile_read((*s).ctx, v33991, 4 as u64);
    let mut v33993: u64 = v33992 ^ (*s).v14157;
    let mut v33994: u32 = v33993 as u32;
    let mut v33995: u32 = (v33994 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v33996: u64 = v33995 as u64;
    let mut v33997: u64 = v33864
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v33997);
    let mut v33999: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v34000: u32 = (v33867 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v34001: u64 = v33936.wrapping_add(v33999);
    profile_write((*s).ctx, v34001, 4 as u64, v33996);
    let mut v34003: u64 = v34000 as i32 as u64;
    let mut v34004: u64 = v34003 << 2 as u64;
    let mut v34005: u64 = v34004.wrapping_add((*s).v61);
    let mut v34006: u64 = profile_read((*s).ctx, v34005, 4 as u64);
    let mut v34007: u64 = v34006
        & 4294967295 as u64 as u64;
    let mut v34008: u8 = ((v34007 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v34008 != 0 {
        return 151 as u32
    } else {
        (*s).v68 = 194202 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_151(mut s: *mut forward_state) -> u32 {
    let mut v34010: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v34011: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v34012: u32 = v34011 as u32;
    let mut v34013: u32 = (v34012 as u64
        & 131 as u64 as u64) as u32;
    let mut v34014: u32 = ((v34012 as u64) << 1 as u64)
        as u32;
    let mut v34015: u32 = (v34014 as u64
        & 2 as u64 as u64) as u32;
    let mut v34016: u32 = v34010 as u32;
    let mut v34017: u32 = (v34016 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v34018: u32 = (v34013 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v34019: u32 = (v34018 as u64).wrapping_sub(v34015 as u64)
        as u32;
    let mut v34020: u64 = v34017 as i32 as u64;
    let mut v34021: u32 = (v34019 as u64 >> 1 as u64)
        as u32;
    let mut v34022: u32 = (v34021 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v34023: u32 = ((v34022 as u64) << 1 as u64)
        as u32;
    let mut v34024: u32 = (v34023 as u64
        & 96 as u64 as u64) as u32;
    let mut v34025: u32 = (v34022 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v34026: u32 = (v34025 as u64).wrapping_sub(v34024 as u64)
        as u32;
    let mut v34027: u32 = (v34026 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v34028: u32 = ((v34027 as u64) << 1 as u64)
        as u32;
    let mut v34029: u32 = (v34028 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v34030: u32 = (v34027 as u64).wrapping_sub(v34029 as u64)
        as u32;
    let mut v34031: u32 = (v34030 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v34032: u32 = (v34031 as u64
        ^ 428247278 as u64 as u64) as u32;
    let mut v34033: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v34034: u32 = v34033 as u32;
    let mut v34035: u32 = (v34032 as u64 & v34034 as u64) as u32;
    let mut v34036: u32 = ((v34035 as u64) << 1 as u64)
        as u32;
    let mut v34037: u32 = (v34036 as u64
        & 206 as u64 as u64) as u32;
    let mut v34038: u32 = (v34035 as u64).wrapping_sub(v34037 as u64)
        as u32;
    let mut v34039: u8 = v34038 as u8;
    let mut v34040: u8 = (v34039 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v34041: u8 = (v34040 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v34042: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v34043: u8 = v34042 as u8;
    let mut v34044: u8 = (v34043 as u64
        & 31 as u64 as u64) as u8;
    let mut v34045: u8 = (v34041 as u64 >> v34044 as i32)
        as u8;
    let mut v34046: u64 = v34020 << 3 as u64;
    let mut v34047: u64 = v34046.wrapping_add((*s).v84);
    let mut v34048: u64 = profile_read((*s).ctx, v34047, 8 as u64);
    let mut v34049: u8 = ((v34045 as u64) << 1 as u64)
        as u8;
    let mut v34050: u8 = v34031 as u8;
    let mut v34051: u8 = (v34050 as u64
        ^ 238 as u64 as u64) as u8;
    let mut v34052: u8 = (v34049 as u64
        & 20 as u64 as u64) as u8;
    let mut v34053: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v34054: u8 = v34053 as u8;
    let mut v34055: u8 = (v34054 as u64
        & 31 as u64 as u64) as u8;
    let mut v34056: u8 = ((v34051 as u64) << v34055 as i32)
        as u8;
    let mut v34057: u8 = ((v34056 as u64) << 1 as u64)
        as u8;
    let mut v34058: u8 = (v34057 as u64
        & 100 as u64 as u64) as u8;
    let mut v34059: u64 = v34048
        .wrapping_add(18446744072017982650 as u64 as u64);
    let mut v34060: u64 = profile_read((*s).ctx, v34059, 4 as u64);
    let mut v34061: u32 = v34060 as u32;
    let mut v34062: u32 = (v34061 as u64
        ^ 2885863472 as u64 as u64) as u32;
    let mut v34063: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v34064: u32 = v34063 as u32;
    let mut v34065: u32 = (v34062 as u64 & v34064 as u64) as u32;
    let mut v34066: u32 = ((v34065 as u64) << 1 as u64)
        as u32;
    let mut v34067: u32 = (v34066 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v34068: u32 = (v34065 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v34069: u32 = (v34068 as u64).wrapping_sub(v34067 as u64)
        as u32;
    let mut v34070: u8 = (v34045 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v34071: u8 = (v34070 as u64).wrapping_sub(v34052 as u64)
        as u8;
    let mut v34072: u8 = (v34056 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v34073: u8 = (v34072 as u64).wrapping_sub(v34058 as u64)
        as u8;
    let mut v34074: u32 = (v34069 as u64 >> 1 as u64)
        as u32;
    let mut v34075: u8 = (v34073 as u64 ^ v34071 as u64) as u8;
    let mut v34076: u8 = (v34075 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v34077: u8 = (v34076 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v34078: u32 = v34077 as u32;
    let mut v34079: u64 = v34077 as u64;
    let mut v34080: u32 = (v34078 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v34081: u32 = ((v34078 as u64) << 1 as u64)
        as u32;
    let mut v34082: u32 = (v34081 as u64
        & 500 as u64 as u64) as u32;
    let mut v34083: u32 = (v34080 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v34084: u32 = (v34083 as u64).wrapping_add(v34082 as u64)
        as u32;
    let mut v34085: u64 = v34084 as u64;
    let mut v34086: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34087: u32 = (v34074 as u64 ^ v34061 as u64) as u32;
    let mut v34088: u32 = (v34087 as u64
        ^ 2724496984 as u64 as u64) as u32;
    let mut v34089: u64 = v34079 << 2 as u64;
    let mut v34090: u64 = v34089.wrapping_add(v34086);
    profile_write((*s).ctx, v34090, 4 as u64, v34085);
    let mut v34092: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v34093: u32 = v34092 as u32;
    let mut v34094: u32 = (v34088 as u64 & v34093 as u64) as u32;
    let mut v34095: u32 = ((v34094 as u64) << 1 as u64)
        as u32;
    let mut v34096: u32 = (v34095 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v34097: u32 = (v34094 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v34098: u32 = (v34097 as u64).wrapping_sub(v34096 as u64)
        as u32;
    let mut v34099: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v34100: u32 = v34099 as u32;
    let mut v34101: u32 = (v34088 as u64 & v34100 as u64) as u32;
    let mut v34102: u32 = ((v34101 as u64) << 1 as u64)
        as u32;
    let mut v34103: u32 = (v34102 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v34104: u32 = (v34101 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v34105: u32 = (v34104 as u64).wrapping_sub(v34103 as u64)
        as u32;
    let mut v34106: u32 = (v34098 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v34107: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v34108: u32 = v34107 as u32;
    let mut v34109: u32 = (v34108 as u64
        & 31 as u64 as u64) as u32;
    let mut v34110: u32 = ((v34106 as u64) << v34109) as u32;
    let mut v34111: u32 = ((v34110 as u64) << 1 as u64)
        as u32;
    let mut v34112: u32 = (v34111 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v34113: u32 = (v34105 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v34114: u32 = (v34110 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v34115: u32 = (v34114 as u64).wrapping_sub(v34112 as u64)
        as u32;
    let mut v34116: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v34117: u32 = v34116 as u32;
    let mut v34118: u32 = (v34117 as u64
        & 31 as u64 as u64) as u32;
    let mut v34119: u32 = (v34113 as u64 >> v34118) as u32;
    let mut v34120: u32 = ((v34119 as u64) << 1 as u64)
        as u32;
    let mut v34121: u32 = (v34120 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v34122: u32 = (v34119 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v34123: u32 = (v34122 as u64).wrapping_sub(v34121 as u64)
        as u32;
    let mut v34124: u32 = (v34123 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v34125: u32 = (v34115 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v34126: u32 = (v34125 as u64 | v34124 as u64) as u32;
    let mut v34127: u32 = ((v34126 as u64) << 1 as u64)
        as u32;
    let mut v34128: u32 = (v34127 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v34129: u32 = (v34126 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v34130: u32 = (v34129 as u64).wrapping_sub(v34128 as u64)
        as u32;
    let mut v34131: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v34132: u64 = v34131 ^ (*s).v14059;
    let mut v34133: u32 = v34132 as u32;
    let mut v34134: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34135: u64 = v34089.wrapping_add(v34134);
    let mut v34136: u64 = profile_read((*s).ctx, v34135, 1 as u64);
    let mut v34137: u32 = (v34130 as u64 ^ v34133 as u64) as u32;
    let mut v34138: u32 = (v34137 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v34139: u64 = v34138 as u64;
    let mut v34140: u64 = v34136 << 2 as u64;
    let mut v34141: u64 = v34140 & 1020 as u64 as u64;
    let mut v34142: u64 = v34141.wrapping_add(v34134);
    profile_write((*s).ctx, v34142, 4 as u64, v34139);
    let mut v34144: u64 = (*s)
        .v14058
        .wrapping_add(276 as u64 as u64);
    let mut v34145: u64 = profile_read((*s).ctx, v34144, 4 as u64);
    let mut v34146: u64 = v34145 ^ (*s).v14157;
    let mut v34147: u32 = v34146 as u32;
    let mut v34148: u32 = (v34147 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v34149: u64 = v34148 as u64;
    let mut v34150: u64 = v34010
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v34150);
    let mut v34152: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v34153: u32 = (v34016 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v34154: u64 = v34089.wrapping_add(v34152);
    profile_write((*s).ctx, v34154, 4 as u64, v34149);
    let mut v34156: u64 = v34153 as i32 as u64;
    let mut v34157: u64 = v34156 << 2 as u64;
    let mut v34158: u64 = v34157.wrapping_add((*s).v61);
    let mut v34159: u64 = profile_read((*s).ctx, v34158, 4 as u64);
    let mut v34160: u64 = v34159
        & 4294967295 as u64 as u64;
    let mut v34161: u8 = ((v34160 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v34161 != 0 {
        return 152 as u32
    } else {
        (*s).v68 = 194354 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_152(mut s: *mut forward_state) -> u32 {
    let mut v34163: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v34164: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v34165: u32 = v34164 as u32;
    let mut v34166: u32 = (v34165 as u64
        & 132 as u64 as u64) as u32;
    let mut v34167: u32 = ((v34165 as u64) << 1 as u64)
        as u32;
    let mut v34168: u32 = (v34167 as u64
        & 8 as u64 as u64) as u32;
    let mut v34169: u32 = v34163 as u32;
    let mut v34170: u32 = (v34169 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v34171: u32 = (v34166 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v34172: u32 = (v34171 as u64).wrapping_sub(v34168 as u64)
        as u32;
    let mut v34173: u64 = v34170 as i32 as u64;
    let mut v34174: u32 = (v34172 as u64 >> 1 as u64)
        as u32;
    let mut v34175: u32 = (v34174 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v34176: u32 = ((v34175 as u64) << 1 as u64)
        as u32;
    let mut v34177: u32 = (v34176 as u64
        & 96 as u64 as u64) as u32;
    let mut v34178: u32 = (v34175 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v34179: u32 = (v34178 as u64).wrapping_sub(v34177 as u64)
        as u32;
    let mut v34180: u32 = (v34179 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v34181: u32 = ((v34180 as u64) << 1 as u64)
        as u32;
    let mut v34182: u32 = (v34181 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v34183: u32 = (v34180 as u64).wrapping_sub(v34182 as u64)
        as u32;
    let mut v34184: u32 = (v34183 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v34185: u32 = (v34184 as u64
        ^ 428247273 as u64 as u64) as u32;
    let mut v34186: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v34187: u32 = v34186 as u32;
    let mut v34188: u32 = (v34185 as u64 & v34187 as u64) as u32;
    let mut v34189: u32 = ((v34188 as u64) << 1 as u64)
        as u32;
    let mut v34190: u32 = (v34189 as u64
        & 206 as u64 as u64) as u32;
    let mut v34191: u32 = (v34188 as u64).wrapping_sub(v34190 as u64)
        as u32;
    let mut v34192: u8 = v34191 as u8;
    let mut v34193: u8 = (v34192 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v34194: u8 = (v34193 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v34195: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v34196: u8 = v34195 as u8;
    let mut v34197: u8 = (v34196 as u64
        & 31 as u64 as u64) as u8;
    let mut v34198: u8 = (v34194 as u64 >> v34197 as i32)
        as u8;
    let mut v34199: u64 = v34173 << 3 as u64;
    let mut v34200: u64 = v34199.wrapping_add((*s).v84);
    let mut v34201: u64 = profile_read((*s).ctx, v34200, 8 as u64);
    let mut v34202: u8 = ((v34198 as u64) << 1 as u64)
        as u8;
    let mut v34203: u8 = v34184 as u8;
    let mut v34204: u8 = (v34203 as u64
        ^ 233 as u64 as u64) as u8;
    let mut v34205: u8 = (v34202 as u64
        & 20 as u64 as u64) as u8;
    let mut v34206: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v34207: u8 = v34206 as u8;
    let mut v34208: u8 = (v34207 as u64
        & 31 as u64 as u64) as u8;
    let mut v34209: u8 = ((v34204 as u64) << v34208 as i32)
        as u8;
    let mut v34210: u8 = ((v34209 as u64) << 1 as u64)
        as u8;
    let mut v34211: u8 = (v34210 as u64
        & 100 as u64 as u64) as u8;
    let mut v34212: u64 = v34201
        .wrapping_add(18446744072017982646 as u64 as u64);
    let mut v34213: u64 = profile_read((*s).ctx, v34212, 4 as u64);
    let mut v34214: u32 = v34213 as u32;
    let mut v34215: u32 = (v34214 as u64
        ^ 2885863479 as u64 as u64) as u32;
    let mut v34216: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v34217: u32 = v34216 as u32;
    let mut v34218: u32 = (v34215 as u64 & v34217 as u64) as u32;
    let mut v34219: u32 = ((v34218 as u64) << 1 as u64)
        as u32;
    let mut v34220: u32 = (v34219 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v34221: u32 = (v34218 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v34222: u32 = (v34221 as u64).wrapping_sub(v34220 as u64)
        as u32;
    let mut v34223: u8 = (v34198 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v34224: u8 = (v34223 as u64).wrapping_sub(v34205 as u64)
        as u8;
    let mut v34225: u8 = (v34209 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v34226: u8 = (v34225 as u64).wrapping_sub(v34211 as u64)
        as u8;
    let mut v34227: u32 = (v34222 as u64 >> 1 as u64)
        as u32;
    let mut v34228: u8 = (v34226 as u64 ^ v34224 as u64) as u8;
    let mut v34229: u8 = (v34228 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v34230: u8 = (v34229 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v34231: u32 = v34230 as u32;
    let mut v34232: u64 = v34230 as u64;
    let mut v34233: u32 = (v34231 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v34234: u32 = ((v34231 as u64) << 1 as u64)
        as u32;
    let mut v34235: u32 = (v34234 as u64
        & 500 as u64 as u64) as u32;
    let mut v34236: u32 = (v34233 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v34237: u32 = (v34236 as u64).wrapping_add(v34235 as u64)
        as u32;
    let mut v34238: u64 = v34237 as u64;
    let mut v34239: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34240: u32 = (v34227 as u64 ^ v34214 as u64) as u32;
    let mut v34241: u32 = (v34240 as u64
        ^ 2724496991 as u64 as u64) as u32;
    let mut v34242: u64 = v34232 << 2 as u64;
    let mut v34243: u64 = v34242.wrapping_add(v34239);
    profile_write((*s).ctx, v34243, 4 as u64, v34238);
    let mut v34245: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v34246: u32 = v34245 as u32;
    let mut v34247: u32 = (v34241 as u64 & v34246 as u64) as u32;
    let mut v34248: u32 = ((v34247 as u64) << 1 as u64)
        as u32;
    let mut v34249: u32 = (v34248 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v34250: u32 = (v34247 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v34251: u32 = (v34250 as u64).wrapping_sub(v34249 as u64)
        as u32;
    let mut v34252: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v34253: u32 = v34252 as u32;
    let mut v34254: u32 = (v34241 as u64 & v34253 as u64) as u32;
    let mut v34255: u32 = ((v34254 as u64) << 1 as u64)
        as u32;
    let mut v34256: u32 = (v34255 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v34257: u32 = (v34254 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v34258: u32 = (v34257 as u64).wrapping_sub(v34256 as u64)
        as u32;
    let mut v34259: u32 = (v34251 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v34260: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v34261: u32 = v34260 as u32;
    let mut v34262: u32 = (v34261 as u64
        & 31 as u64 as u64) as u32;
    let mut v34263: u32 = ((v34259 as u64) << v34262) as u32;
    let mut v34264: u32 = ((v34263 as u64) << 1 as u64)
        as u32;
    let mut v34265: u32 = (v34264 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v34266: u32 = (v34258 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v34267: u32 = (v34263 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v34268: u32 = (v34267 as u64).wrapping_sub(v34265 as u64)
        as u32;
    let mut v34269: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v34270: u32 = v34269 as u32;
    let mut v34271: u32 = (v34270 as u64
        & 31 as u64 as u64) as u32;
    let mut v34272: u32 = (v34266 as u64 >> v34271) as u32;
    let mut v34273: u32 = ((v34272 as u64) << 1 as u64)
        as u32;
    let mut v34274: u32 = (v34273 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v34275: u32 = (v34272 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v34276: u32 = (v34275 as u64).wrapping_sub(v34274 as u64)
        as u32;
    let mut v34277: u32 = (v34276 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v34278: u32 = (v34268 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v34279: u32 = (v34278 as u64 | v34277 as u64) as u32;
    let mut v34280: u32 = ((v34279 as u64) << 1 as u64)
        as u32;
    let mut v34281: u32 = (v34280 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v34282: u32 = (v34279 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v34283: u32 = (v34282 as u64).wrapping_sub(v34281 as u64)
        as u32;
    let mut v34284: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v34285: u64 = v34284 ^ (*s).v14059;
    let mut v34286: u32 = v34285 as u32;
    let mut v34287: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34288: u64 = v34242.wrapping_add(v34287);
    let mut v34289: u64 = profile_read((*s).ctx, v34288, 1 as u64);
    let mut v34290: u32 = (v34283 as u64 ^ v34286 as u64) as u32;
    let mut v34291: u32 = (v34290 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v34292: u64 = v34291 as u64;
    let mut v34293: u64 = v34289 << 2 as u64;
    let mut v34294: u64 = v34293 & 1020 as u64 as u64;
    let mut v34295: u64 = v34294.wrapping_add(v34287);
    profile_write((*s).ctx, v34295, 4 as u64, v34292);
    let mut v34297: u64 = (*s)
        .v14058
        .wrapping_add(264 as u64 as u64);
    let mut v34298: u64 = profile_read((*s).ctx, v34297, 4 as u64);
    let mut v34299: u64 = v34298 ^ (*s).v14157;
    let mut v34300: u32 = v34299 as u32;
    let mut v34301: u32 = (v34300 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v34302: u64 = v34301 as u64;
    let mut v34303: u64 = v34163
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v34303);
    let mut v34305: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v34306: u32 = (v34169 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v34307: u64 = v34242.wrapping_add(v34305);
    profile_write((*s).ctx, v34307, 4 as u64, v34302);
    let mut v34309: u64 = v34306 as i32 as u64;
    let mut v34310: u64 = v34309 << 2 as u64;
    let mut v34311: u64 = v34310.wrapping_add((*s).v61);
    let mut v34312: u64 = profile_read((*s).ctx, v34311, 4 as u64);
    let mut v34313: u64 = v34312
        & 4294967295 as u64 as u64;
    let mut v34314: u8 = ((v34313 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v34314 != 0 {
        return 153 as u32
    } else {
        (*s).v68 = 194506 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_153(mut s: *mut forward_state) -> u32 {
    let mut v34316: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v34317: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v34318: u32 = v34317 as u32;
    let mut v34319: u32 = (v34318 as u64
        & 133 as u64 as u64) as u32;
    let mut v34320: u32 = ((v34318 as u64) << 1 as u64)
        as u32;
    let mut v34321: u32 = (v34320 as u64
        & 10 as u64 as u64) as u32;
    let mut v34322: u32 = v34316 as u32;
    let mut v34323: u32 = (v34322 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v34324: u32 = (v34319 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v34325: u32 = (v34324 as u64).wrapping_sub(v34321 as u64)
        as u32;
    let mut v34326: u64 = v34323 as i32 as u64;
    let mut v34327: u32 = (v34325 as u64 >> 1 as u64)
        as u32;
    let mut v34328: u32 = (v34327 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v34329: u32 = ((v34328 as u64) << 1 as u64)
        as u32;
    let mut v34330: u32 = (v34329 as u64
        & 96 as u64 as u64) as u32;
    let mut v34331: u32 = (v34328 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v34332: u32 = (v34331 as u64).wrapping_sub(v34330 as u64)
        as u32;
    let mut v34333: u32 = (v34332 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v34334: u32 = ((v34333 as u64) << 1 as u64)
        as u32;
    let mut v34335: u32 = (v34334 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v34336: u32 = (v34333 as u64).wrapping_sub(v34335 as u64)
        as u32;
    let mut v34337: u32 = (v34336 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v34338: u32 = (v34337 as u64
        ^ 428247272 as u64 as u64) as u32;
    let mut v34339: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v34340: u32 = v34339 as u32;
    let mut v34341: u32 = (v34338 as u64 & v34340 as u64) as u32;
    let mut v34342: u32 = ((v34341 as u64) << 1 as u64)
        as u32;
    let mut v34343: u32 = (v34342 as u64
        & 206 as u64 as u64) as u32;
    let mut v34344: u32 = (v34341 as u64).wrapping_sub(v34343 as u64)
        as u32;
    let mut v34345: u8 = v34344 as u8;
    let mut v34346: u8 = (v34345 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v34347: u8 = (v34346 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v34348: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v34349: u8 = v34348 as u8;
    let mut v34350: u8 = (v34349 as u64
        & 31 as u64 as u64) as u8;
    let mut v34351: u8 = (v34347 as u64 >> v34350 as i32)
        as u8;
    let mut v34352: u64 = v34326 << 3 as u64;
    let mut v34353: u64 = v34352.wrapping_add((*s).v84);
    let mut v34354: u64 = profile_read((*s).ctx, v34353, 8 as u64);
    let mut v34355: u8 = ((v34351 as u64) << 1 as u64)
        as u8;
    let mut v34356: u8 = v34337 as u8;
    let mut v34357: u8 = (v34356 as u64
        ^ 232 as u64 as u64) as u8;
    let mut v34358: u8 = (v34355 as u64
        & 20 as u64 as u64) as u8;
    let mut v34359: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v34360: u8 = v34359 as u8;
    let mut v34361: u8 = (v34360 as u64
        & 31 as u64 as u64) as u8;
    let mut v34362: u8 = ((v34357 as u64) << v34361 as i32)
        as u8;
    let mut v34363: u8 = ((v34362 as u64) << 1 as u64)
        as u8;
    let mut v34364: u8 = (v34363 as u64
        & 100 as u64 as u64) as u8;
    let mut v34365: u64 = v34354
        .wrapping_add(18446744072017982642 as u64 as u64);
    let mut v34366: u64 = profile_read((*s).ctx, v34365, 4 as u64);
    let mut v34367: u32 = v34366 as u32;
    let mut v34368: u32 = (v34367 as u64
        ^ 2885863478 as u64 as u64) as u32;
    let mut v34369: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v34370: u32 = v34369 as u32;
    let mut v34371: u32 = (v34368 as u64 & v34370 as u64) as u32;
    let mut v34372: u32 = ((v34371 as u64) << 1 as u64)
        as u32;
    let mut v34373: u32 = (v34372 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v34374: u32 = (v34371 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v34375: u32 = (v34374 as u64).wrapping_sub(v34373 as u64)
        as u32;
    let mut v34376: u8 = (v34351 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v34377: u8 = (v34376 as u64).wrapping_sub(v34358 as u64)
        as u8;
    let mut v34378: u8 = (v34362 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v34379: u8 = (v34378 as u64).wrapping_sub(v34364 as u64)
        as u8;
    let mut v34380: u32 = (v34375 as u64 >> 1 as u64)
        as u32;
    let mut v34381: u8 = (v34379 as u64 ^ v34377 as u64) as u8;
    let mut v34382: u8 = (v34381 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v34383: u8 = (v34382 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v34384: u32 = v34383 as u32;
    let mut v34385: u64 = v34383 as u64;
    let mut v34386: u32 = (v34384 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v34387: u32 = ((v34384 as u64) << 1 as u64)
        as u32;
    let mut v34388: u32 = (v34387 as u64
        & 500 as u64 as u64) as u32;
    let mut v34389: u32 = (v34386 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v34390: u32 = (v34389 as u64).wrapping_add(v34388 as u64)
        as u32;
    let mut v34391: u64 = v34390 as u64;
    let mut v34392: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34393: u32 = (v34380 as u64 ^ v34367 as u64) as u32;
    let mut v34394: u32 = (v34393 as u64
        ^ 2724496990 as u64 as u64) as u32;
    let mut v34395: u64 = v34385 << 2 as u64;
    let mut v34396: u64 = v34395.wrapping_add(v34392);
    profile_write((*s).ctx, v34396, 4 as u64, v34391);
    let mut v34398: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v34399: u32 = v34398 as u32;
    let mut v34400: u32 = (v34394 as u64 & v34399 as u64) as u32;
    let mut v34401: u32 = ((v34400 as u64) << 1 as u64)
        as u32;
    let mut v34402: u32 = (v34401 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v34403: u32 = (v34400 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v34404: u32 = (v34403 as u64).wrapping_sub(v34402 as u64)
        as u32;
    let mut v34405: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v34406: u32 = v34405 as u32;
    let mut v34407: u32 = (v34394 as u64 & v34406 as u64) as u32;
    let mut v34408: u32 = ((v34407 as u64) << 1 as u64)
        as u32;
    let mut v34409: u32 = (v34408 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v34410: u32 = (v34407 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v34411: u32 = (v34410 as u64).wrapping_sub(v34409 as u64)
        as u32;
    let mut v34412: u32 = (v34404 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v34413: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v34414: u32 = v34413 as u32;
    let mut v34415: u32 = (v34414 as u64
        & 31 as u64 as u64) as u32;
    let mut v34416: u32 = ((v34412 as u64) << v34415) as u32;
    let mut v34417: u32 = ((v34416 as u64) << 1 as u64)
        as u32;
    let mut v34418: u32 = (v34417 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v34419: u32 = (v34411 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v34420: u32 = (v34416 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v34421: u32 = (v34420 as u64).wrapping_sub(v34418 as u64)
        as u32;
    let mut v34422: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v34423: u32 = v34422 as u32;
    let mut v34424: u32 = (v34423 as u64
        & 31 as u64 as u64) as u32;
    let mut v34425: u32 = (v34419 as u64 >> v34424) as u32;
    let mut v34426: u32 = ((v34425 as u64) << 1 as u64)
        as u32;
    let mut v34427: u32 = (v34426 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v34428: u32 = (v34425 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v34429: u32 = (v34428 as u64).wrapping_sub(v34427 as u64)
        as u32;
    let mut v34430: u32 = (v34429 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v34431: u32 = (v34421 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v34432: u32 = (v34431 as u64 | v34430 as u64) as u32;
    let mut v34433: u32 = ((v34432 as u64) << 1 as u64)
        as u32;
    let mut v34434: u32 = (v34433 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v34435: u32 = (v34432 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v34436: u32 = (v34435 as u64).wrapping_sub(v34434 as u64)
        as u32;
    let mut v34437: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v34438: u64 = v34437 ^ (*s).v14059;
    let mut v34439: u32 = v34438 as u32;
    let mut v34440: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34441: u64 = v34395.wrapping_add(v34440);
    let mut v34442: u64 = profile_read((*s).ctx, v34441, 1 as u64);
    let mut v34443: u32 = (v34436 as u64 ^ v34439 as u64) as u32;
    let mut v34444: u32 = (v34443 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v34445: u64 = v34444 as u64;
    let mut v34446: u64 = v34442 << 2 as u64;
    let mut v34447: u64 = v34446 & 1020 as u64 as u64;
    let mut v34448: u64 = v34447.wrapping_add(v34440);
    profile_write((*s).ctx, v34448, 4 as u64, v34445);
    let mut v34450: u64 = (*s)
        .v14058
        .wrapping_add(268 as u64 as u64);
    let mut v34451: u64 = profile_read((*s).ctx, v34450, 4 as u64);
    let mut v34452: u64 = v34451 ^ (*s).v14157;
    let mut v34453: u32 = v34452 as u32;
    let mut v34454: u32 = (v34453 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v34455: u64 = v34454 as u64;
    let mut v34456: u64 = v34316
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v34456);
    let mut v34458: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v34459: u32 = (v34322 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v34460: u64 = v34395.wrapping_add(v34458);
    profile_write((*s).ctx, v34460, 4 as u64, v34455);
    let mut v34462: u64 = v34459 as i32 as u64;
    let mut v34463: u64 = v34462 << 2 as u64;
    let mut v34464: u64 = v34463.wrapping_add((*s).v61);
    let mut v34465: u64 = profile_read((*s).ctx, v34464, 4 as u64);
    let mut v34466: u64 = v34465
        & 4294967295 as u64 as u64;
    let mut v34467: u8 = ((v34466 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v34467 != 0 {
        return 154 as u32
    } else {
        (*s).v68 = 194658 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_154(mut s: *mut forward_state) -> u32 {
    let mut v34469: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v34470: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v34471: u32 = v34470 as u32;
    let mut v34472: u32 = (v34471 as u64
        & 134 as u64 as u64) as u32;
    let mut v34473: u32 = ((v34471 as u64) << 1 as u64)
        as u32;
    let mut v34474: u32 = (v34473 as u64
        & 8 as u64 as u64) as u32;
    let mut v34475: u32 = v34469 as u32;
    let mut v34476: u32 = (v34475 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v34477: u32 = (v34472 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v34478: u32 = (v34477 as u64).wrapping_sub(v34474 as u64)
        as u32;
    let mut v34479: u64 = v34476 as i32 as u64;
    let mut v34480: u32 = (v34478 as u64 >> 1 as u64)
        as u32;
    let mut v34481: u32 = (v34480 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v34482: u32 = ((v34481 as u64) << 1 as u64)
        as u32;
    let mut v34483: u32 = (v34482 as u64
        & 96 as u64 as u64) as u32;
    let mut v34484: u32 = (v34481 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v34485: u32 = (v34484 as u64).wrapping_sub(v34483 as u64)
        as u32;
    let mut v34486: u32 = (v34485 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v34487: u32 = ((v34486 as u64) << 1 as u64)
        as u32;
    let mut v34488: u32 = (v34487 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v34489: u32 = (v34486 as u64).wrapping_sub(v34488 as u64)
        as u32;
    let mut v34490: u32 = (v34489 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v34491: u32 = (v34490 as u64
        ^ 428247275 as u64 as u64) as u32;
    let mut v34492: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v34493: u32 = v34492 as u32;
    let mut v34494: u32 = (v34491 as u64 & v34493 as u64) as u32;
    let mut v34495: u32 = ((v34494 as u64) << 1 as u64)
        as u32;
    let mut v34496: u32 = (v34495 as u64
        & 206 as u64 as u64) as u32;
    let mut v34497: u32 = (v34494 as u64).wrapping_sub(v34496 as u64)
        as u32;
    let mut v34498: u8 = v34497 as u8;
    let mut v34499: u8 = (v34498 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v34500: u8 = (v34499 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v34501: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v34502: u8 = v34501 as u8;
    let mut v34503: u8 = (v34502 as u64
        & 31 as u64 as u64) as u8;
    let mut v34504: u8 = (v34500 as u64 >> v34503 as i32)
        as u8;
    let mut v34505: u64 = v34479 << 3 as u64;
    let mut v34506: u64 = v34505.wrapping_add((*s).v84);
    let mut v34507: u64 = profile_read((*s).ctx, v34506, 8 as u64);
    let mut v34508: u8 = ((v34504 as u64) << 1 as u64)
        as u8;
    let mut v34509: u8 = v34490 as u8;
    let mut v34510: u8 = (v34509 as u64
        ^ 235 as u64 as u64) as u8;
    let mut v34511: u8 = (v34508 as u64
        & 20 as u64 as u64) as u8;
    let mut v34512: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v34513: u8 = v34512 as u8;
    let mut v34514: u8 = (v34513 as u64
        & 31 as u64 as u64) as u8;
    let mut v34515: u8 = ((v34510 as u64) << v34514 as i32)
        as u8;
    let mut v34516: u8 = ((v34515 as u64) << 1 as u64)
        as u8;
    let mut v34517: u8 = (v34516 as u64
        & 100 as u64 as u64) as u8;
    let mut v34518: u64 = v34507
        .wrapping_add(18446744072017982638 as u64 as u64);
    let mut v34519: u64 = profile_read((*s).ctx, v34518, 4 as u64);
    let mut v34520: u32 = v34519 as u32;
    let mut v34521: u32 = (v34520 as u64
        ^ 2885863477 as u64 as u64) as u32;
    let mut v34522: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v34523: u32 = v34522 as u32;
    let mut v34524: u32 = (v34521 as u64 & v34523 as u64) as u32;
    let mut v34525: u32 = ((v34524 as u64) << 1 as u64)
        as u32;
    let mut v34526: u32 = (v34525 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v34527: u32 = (v34524 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v34528: u32 = (v34527 as u64).wrapping_sub(v34526 as u64)
        as u32;
    let mut v34529: u8 = (v34504 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v34530: u8 = (v34529 as u64).wrapping_sub(v34511 as u64)
        as u8;
    let mut v34531: u8 = (v34515 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v34532: u8 = (v34531 as u64).wrapping_sub(v34517 as u64)
        as u8;
    let mut v34533: u32 = (v34528 as u64 >> 1 as u64)
        as u32;
    let mut v34534: u8 = (v34532 as u64 ^ v34530 as u64) as u8;
    let mut v34535: u8 = (v34534 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v34536: u8 = (v34535 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v34537: u32 = v34536 as u32;
    let mut v34538: u64 = v34536 as u64;
    let mut v34539: u32 = (v34537 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v34540: u32 = ((v34537 as u64) << 1 as u64)
        as u32;
    let mut v34541: u32 = (v34540 as u64
        & 500 as u64 as u64) as u32;
    let mut v34542: u32 = (v34539 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v34543: u32 = (v34542 as u64).wrapping_add(v34541 as u64)
        as u32;
    let mut v34544: u64 = v34543 as u64;
    let mut v34545: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34546: u32 = (v34533 as u64 ^ v34520 as u64) as u32;
    let mut v34547: u32 = (v34546 as u64
        ^ 2724496989 as u64 as u64) as u32;
    let mut v34548: u64 = v34538 << 2 as u64;
    let mut v34549: u64 = v34548.wrapping_add(v34545);
    profile_write((*s).ctx, v34549, 4 as u64, v34544);
    let mut v34551: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v34552: u32 = v34551 as u32;
    let mut v34553: u32 = (v34547 as u64 & v34552 as u64) as u32;
    let mut v34554: u32 = ((v34553 as u64) << 1 as u64)
        as u32;
    let mut v34555: u32 = (v34554 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v34556: u32 = (v34553 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v34557: u32 = (v34556 as u64).wrapping_sub(v34555 as u64)
        as u32;
    let mut v34558: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v34559: u32 = v34558 as u32;
    let mut v34560: u32 = (v34547 as u64 & v34559 as u64) as u32;
    let mut v34561: u32 = ((v34560 as u64) << 1 as u64)
        as u32;
    let mut v34562: u32 = (v34561 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v34563: u32 = (v34560 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v34564: u32 = (v34563 as u64).wrapping_sub(v34562 as u64)
        as u32;
    let mut v34565: u32 = (v34557 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v34566: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v34567: u32 = v34566 as u32;
    let mut v34568: u32 = (v34567 as u64
        & 31 as u64 as u64) as u32;
    let mut v34569: u32 = ((v34565 as u64) << v34568) as u32;
    let mut v34570: u32 = ((v34569 as u64) << 1 as u64)
        as u32;
    let mut v34571: u32 = (v34570 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v34572: u32 = (v34564 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v34573: u32 = (v34569 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v34574: u32 = (v34573 as u64).wrapping_sub(v34571 as u64)
        as u32;
    let mut v34575: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v34576: u32 = v34575 as u32;
    let mut v34577: u32 = (v34576 as u64
        & 31 as u64 as u64) as u32;
    let mut v34578: u32 = (v34572 as u64 >> v34577) as u32;
    let mut v34579: u32 = ((v34578 as u64) << 1 as u64)
        as u32;
    let mut v34580: u32 = (v34579 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v34581: u32 = (v34578 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v34582: u32 = (v34581 as u64).wrapping_sub(v34580 as u64)
        as u32;
    let mut v34583: u32 = (v34582 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v34584: u32 = (v34574 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v34585: u32 = (v34584 as u64 | v34583 as u64) as u32;
    let mut v34586: u32 = ((v34585 as u64) << 1 as u64)
        as u32;
    let mut v34587: u32 = (v34586 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v34588: u32 = (v34585 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v34589: u32 = (v34588 as u64).wrapping_sub(v34587 as u64)
        as u32;
    let mut v34590: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v34591: u64 = v34590 ^ (*s).v14059;
    let mut v34592: u32 = v34591 as u32;
    let mut v34593: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34594: u64 = v34548.wrapping_add(v34593);
    let mut v34595: u64 = profile_read((*s).ctx, v34594, 1 as u64);
    let mut v34596: u32 = (v34589 as u64 ^ v34592 as u64) as u32;
    let mut v34597: u32 = (v34596 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v34598: u64 = v34597 as u64;
    let mut v34599: u64 = v34595 << 2 as u64;
    let mut v34600: u64 = v34599 & 1020 as u64 as u64;
    let mut v34601: u64 = v34600.wrapping_add(v34593);
    profile_write((*s).ctx, v34601, 4 as u64, v34598);
    let mut v34603: u64 = (*s)
        .v14058
        .wrapping_add(256 as u64 as u64);
    let mut v34604: u64 = profile_read((*s).ctx, v34603, 4 as u64);
    let mut v34605: u64 = v34604 ^ (*s).v14157;
    let mut v34606: u32 = v34605 as u32;
    let mut v34607: u32 = (v34606 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v34608: u64 = v34607 as u64;
    let mut v34609: u64 = v34469
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v34609);
    let mut v34611: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v34612: u32 = (v34475 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v34613: u64 = v34548.wrapping_add(v34611);
    profile_write((*s).ctx, v34613, 4 as u64, v34608);
    let mut v34615: u64 = v34612 as i32 as u64;
    let mut v34616: u64 = v34615 << 2 as u64;
    let mut v34617: u64 = v34616.wrapping_add((*s).v61);
    let mut v34618: u64 = profile_read((*s).ctx, v34617, 4 as u64);
    let mut v34619: u64 = v34618
        & 4294967295 as u64 as u64;
    let mut v34620: u8 = ((v34619 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v34620 != 0 {
        return 155 as u32
    } else {
        (*s).v68 = 194810 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_155(mut s: *mut forward_state) -> u32 {
    let mut v34622: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v34623: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v34624: u32 = v34623 as u32;
    let mut v34625: u32 = (v34624 as u64
        & 135 as u64 as u64) as u32;
    let mut v34626: u32 = ((v34624 as u64) << 1 as u64)
        as u32;
    let mut v34627: u32 = (v34626 as u64
        & 10 as u64 as u64) as u32;
    let mut v34628: u32 = v34622 as u32;
    let mut v34629: u32 = (v34628 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v34630: u32 = (v34625 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v34631: u32 = (v34630 as u64).wrapping_sub(v34627 as u64)
        as u32;
    let mut v34632: u64 = v34629 as i32 as u64;
    let mut v34633: u32 = (v34631 as u64 >> 1 as u64)
        as u32;
    let mut v34634: u32 = (v34633 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v34635: u32 = ((v34634 as u64) << 1 as u64)
        as u32;
    let mut v34636: u32 = (v34635 as u64
        & 96 as u64 as u64) as u32;
    let mut v34637: u32 = (v34634 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v34638: u32 = (v34637 as u64).wrapping_sub(v34636 as u64)
        as u32;
    let mut v34639: u32 = (v34638 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v34640: u32 = ((v34639 as u64) << 1 as u64)
        as u32;
    let mut v34641: u32 = (v34640 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v34642: u32 = (v34639 as u64).wrapping_sub(v34641 as u64)
        as u32;
    let mut v34643: u32 = (v34642 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v34644: u32 = (v34643 as u64
        ^ 428247274 as u64 as u64) as u32;
    let mut v34645: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v34646: u32 = v34645 as u32;
    let mut v34647: u32 = (v34644 as u64 & v34646 as u64) as u32;
    let mut v34648: u32 = ((v34647 as u64) << 1 as u64)
        as u32;
    let mut v34649: u32 = (v34648 as u64
        & 206 as u64 as u64) as u32;
    let mut v34650: u32 = (v34647 as u64).wrapping_sub(v34649 as u64)
        as u32;
    let mut v34651: u8 = v34650 as u8;
    let mut v34652: u8 = (v34651 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v34653: u8 = (v34652 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v34654: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v34655: u8 = v34654 as u8;
    let mut v34656: u8 = (v34655 as u64
        & 31 as u64 as u64) as u8;
    let mut v34657: u8 = (v34653 as u64 >> v34656 as i32)
        as u8;
    let mut v34658: u64 = v34632 << 3 as u64;
    let mut v34659: u64 = v34658.wrapping_add((*s).v84);
    let mut v34660: u64 = profile_read((*s).ctx, v34659, 8 as u64);
    let mut v34661: u8 = ((v34657 as u64) << 1 as u64)
        as u8;
    let mut v34662: u8 = v34643 as u8;
    let mut v34663: u8 = (v34662 as u64
        ^ 234 as u64 as u64) as u8;
    let mut v34664: u8 = (v34661 as u64
        & 20 as u64 as u64) as u8;
    let mut v34665: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v34666: u8 = v34665 as u8;
    let mut v34667: u8 = (v34666 as u64
        & 31 as u64 as u64) as u8;
    let mut v34668: u8 = ((v34663 as u64) << v34667 as i32)
        as u8;
    let mut v34669: u8 = ((v34668 as u64) << 1 as u64)
        as u8;
    let mut v34670: u8 = (v34669 as u64
        & 100 as u64 as u64) as u8;
    let mut v34671: u64 = v34660
        .wrapping_add(18446744072017982634 as u64 as u64);
    let mut v34672: u64 = profile_read((*s).ctx, v34671, 4 as u64);
    let mut v34673: u32 = v34672 as u32;
    let mut v34674: u32 = (v34673 as u64
        ^ 2885863476 as u64 as u64) as u32;
    let mut v34675: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v34676: u32 = v34675 as u32;
    let mut v34677: u32 = (v34674 as u64 & v34676 as u64) as u32;
    let mut v34678: u32 = ((v34677 as u64) << 1 as u64)
        as u32;
    let mut v34679: u32 = (v34678 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v34680: u32 = (v34677 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v34681: u32 = (v34680 as u64).wrapping_sub(v34679 as u64)
        as u32;
    let mut v34682: u8 = (v34657 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v34683: u8 = (v34682 as u64).wrapping_sub(v34664 as u64)
        as u8;
    let mut v34684: u8 = (v34668 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v34685: u8 = (v34684 as u64).wrapping_sub(v34670 as u64)
        as u8;
    let mut v34686: u32 = (v34681 as u64 >> 1 as u64)
        as u32;
    let mut v34687: u8 = (v34685 as u64 ^ v34683 as u64) as u8;
    let mut v34688: u8 = (v34687 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v34689: u8 = (v34688 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v34690: u32 = v34689 as u32;
    let mut v34691: u64 = v34689 as u64;
    let mut v34692: u32 = (v34690 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v34693: u32 = ((v34690 as u64) << 1 as u64)
        as u32;
    let mut v34694: u32 = (v34693 as u64
        & 500 as u64 as u64) as u32;
    let mut v34695: u32 = (v34692 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v34696: u32 = (v34695 as u64).wrapping_add(v34694 as u64)
        as u32;
    let mut v34697: u64 = v34696 as u64;
    let mut v34698: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34699: u32 = (v34686 as u64 ^ v34673 as u64) as u32;
    let mut v34700: u32 = (v34699 as u64
        ^ 2724496988 as u64 as u64) as u32;
    let mut v34701: u64 = v34691 << 2 as u64;
    let mut v34702: u64 = v34701.wrapping_add(v34698);
    profile_write((*s).ctx, v34702, 4 as u64, v34697);
    let mut v34704: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v34705: u32 = v34704 as u32;
    let mut v34706: u32 = (v34700 as u64 & v34705 as u64) as u32;
    let mut v34707: u32 = ((v34706 as u64) << 1 as u64)
        as u32;
    let mut v34708: u32 = (v34707 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v34709: u32 = (v34706 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v34710: u32 = (v34709 as u64).wrapping_sub(v34708 as u64)
        as u32;
    let mut v34711: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v34712: u32 = v34711 as u32;
    let mut v34713: u32 = (v34700 as u64 & v34712 as u64) as u32;
    let mut v34714: u32 = ((v34713 as u64) << 1 as u64)
        as u32;
    let mut v34715: u32 = (v34714 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v34716: u32 = (v34713 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v34717: u32 = (v34716 as u64).wrapping_sub(v34715 as u64)
        as u32;
    let mut v34718: u32 = (v34710 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v34719: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v34720: u32 = v34719 as u32;
    let mut v34721: u32 = (v34720 as u64
        & 31 as u64 as u64) as u32;
    let mut v34722: u32 = ((v34718 as u64) << v34721) as u32;
    let mut v34723: u32 = ((v34722 as u64) << 1 as u64)
        as u32;
    let mut v34724: u32 = (v34723 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v34725: u32 = (v34717 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v34726: u32 = (v34722 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v34727: u32 = (v34726 as u64).wrapping_sub(v34724 as u64)
        as u32;
    let mut v34728: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v34729: u32 = v34728 as u32;
    let mut v34730: u32 = (v34729 as u64
        & 31 as u64 as u64) as u32;
    let mut v34731: u32 = (v34725 as u64 >> v34730) as u32;
    let mut v34732: u32 = ((v34731 as u64) << 1 as u64)
        as u32;
    let mut v34733: u32 = (v34732 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v34734: u32 = (v34731 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v34735: u32 = (v34734 as u64).wrapping_sub(v34733 as u64)
        as u32;
    let mut v34736: u32 = (v34735 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v34737: u32 = (v34727 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v34738: u32 = (v34737 as u64 | v34736 as u64) as u32;
    let mut v34739: u32 = ((v34738 as u64) << 1 as u64)
        as u32;
    let mut v34740: u32 = (v34739 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v34741: u32 = (v34738 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v34742: u32 = (v34741 as u64).wrapping_sub(v34740 as u64)
        as u32;
    let mut v34743: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v34744: u64 = v34743 ^ (*s).v14059;
    let mut v34745: u32 = v34744 as u32;
    let mut v34746: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34747: u64 = v34701.wrapping_add(v34746);
    let mut v34748: u64 = profile_read((*s).ctx, v34747, 1 as u64);
    let mut v34749: u32 = (v34742 as u64 ^ v34745 as u64) as u32;
    let mut v34750: u32 = (v34749 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v34751: u64 = v34750 as u64;
    let mut v34752: u64 = v34748 << 2 as u64;
    let mut v34753: u64 = v34752 & 1020 as u64 as u64;
    let mut v34754: u64 = v34753.wrapping_add(v34746);
    profile_write((*s).ctx, v34754, 4 as u64, v34751);
    let mut v34756: u64 = (*s)
        .v14058
        .wrapping_add(260 as u64 as u64);
    let mut v34757: u64 = profile_read((*s).ctx, v34756, 4 as u64);
    let mut v34758: u64 = v34757 ^ (*s).v14157;
    let mut v34759: u32 = v34758 as u32;
    let mut v34760: u32 = (v34759 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v34761: u64 = v34760 as u64;
    let mut v34762: u64 = v34622
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v34762);
    let mut v34764: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v34765: u32 = (v34628 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v34766: u64 = v34701.wrapping_add(v34764);
    profile_write((*s).ctx, v34766, 4 as u64, v34761);
    let mut v34768: u64 = v34765 as i32 as u64;
    let mut v34769: u64 = v34768 << 2 as u64;
    let mut v34770: u64 = v34769.wrapping_add((*s).v61);
    let mut v34771: u64 = profile_read((*s).ctx, v34770, 4 as u64);
    let mut v34772: u64 = v34771
        & 4294967295 as u64 as u64;
    let mut v34773: u8 = ((v34772 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v34773 != 0 {
        return 156 as u32
    } else {
        (*s).v68 = 194962 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_156(mut s: *mut forward_state) -> u32 {
    let mut v34775: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v34776: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v34777: u32 = v34776 as u32;
    let mut v34778: u32 = (v34777 as u64
        & 136 as u64 as u64) as u32;
    let mut v34779: u32 = ((v34777 as u64) << 1 as u64)
        as u32;
    let mut v34780: u32 = (v34779 as u64
        & 16 as u64 as u64) as u32;
    let mut v34781: u32 = v34775 as u32;
    let mut v34782: u32 = (v34781 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v34783: u32 = (v34778 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v34784: u32 = (v34783 as u64).wrapping_sub(v34780 as u64)
        as u32;
    let mut v34785: u64 = v34782 as i32 as u64;
    let mut v34786: u32 = (v34784 as u64 >> 1 as u64)
        as u32;
    let mut v34787: u32 = (v34786 as u64
        & 126 as u64 as u64) as u32;
    let mut v34788: u32 = (v34787 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v34789: u32 = ((v34788 as u64) << 1 as u64)
        as u32;
    let mut v34790: u32 = (v34789 as u64
        & 96 as u64 as u64) as u32;
    let mut v34791: u32 = (v34788 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v34792: u32 = (v34791 as u64).wrapping_sub(v34790 as u64)
        as u32;
    let mut v34793: u32 = (v34792 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v34794: u32 = ((v34793 as u64) << 1 as u64)
        as u32;
    let mut v34795: u32 = (v34794 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v34796: u32 = (v34793 as u64).wrapping_sub(v34795 as u64)
        as u32;
    let mut v34797: u32 = (v34796 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v34798: u32 = (v34797 as u64
        ^ 428247269 as u64 as u64) as u32;
    let mut v34799: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v34800: u32 = v34799 as u32;
    let mut v34801: u32 = (v34798 as u64 & v34800 as u64) as u32;
    let mut v34802: u32 = ((v34801 as u64) << 1 as u64)
        as u32;
    let mut v34803: u32 = (v34802 as u64
        & 206 as u64 as u64) as u32;
    let mut v34804: u32 = (v34801 as u64).wrapping_sub(v34803 as u64)
        as u32;
    let mut v34805: u8 = v34804 as u8;
    let mut v34806: u8 = (v34805 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v34807: u8 = (v34806 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v34808: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v34809: u8 = v34808 as u8;
    let mut v34810: u8 = (v34809 as u64
        & 31 as u64 as u64) as u8;
    let mut v34811: u8 = (v34807 as u64 >> v34810 as i32)
        as u8;
    let mut v34812: u64 = v34785 << 3 as u64;
    let mut v34813: u64 = v34812.wrapping_add((*s).v84);
    let mut v34814: u64 = profile_read((*s).ctx, v34813, 8 as u64);
    let mut v34815: u8 = ((v34811 as u64) << 1 as u64)
        as u8;
    let mut v34816: u8 = v34797 as u8;
    let mut v34817: u8 = (v34816 as u64
        ^ 229 as u64 as u64) as u8;
    let mut v34818: u8 = (v34815 as u64
        & 20 as u64 as u64) as u8;
    let mut v34819: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v34820: u8 = v34819 as u8;
    let mut v34821: u8 = (v34820 as u64
        & 31 as u64 as u64) as u8;
    let mut v34822: u8 = ((v34817 as u64) << v34821 as i32)
        as u8;
    let mut v34823: u8 = ((v34822 as u64) << 1 as u64)
        as u8;
    let mut v34824: u8 = (v34823 as u64
        & 100 as u64 as u64) as u8;
    let mut v34825: u64 = v34814
        .wrapping_add(18446744072017982630 as u64 as u64);
    let mut v34826: u64 = profile_read((*s).ctx, v34825, 4 as u64);
    let mut v34827: u32 = v34826 as u32;
    let mut v34828: u32 = (v34827 as u64
        ^ 2885863483 as u64 as u64) as u32;
    let mut v34829: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v34830: u32 = v34829 as u32;
    let mut v34831: u32 = (v34828 as u64 & v34830 as u64) as u32;
    let mut v34832: u32 = ((v34831 as u64) << 1 as u64)
        as u32;
    let mut v34833: u32 = (v34832 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v34834: u32 = (v34831 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v34835: u32 = (v34834 as u64).wrapping_sub(v34833 as u64)
        as u32;
    let mut v34836: u8 = (v34811 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v34837: u8 = (v34836 as u64).wrapping_sub(v34818 as u64)
        as u8;
    let mut v34838: u8 = (v34822 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v34839: u8 = (v34838 as u64).wrapping_sub(v34824 as u64)
        as u8;
    let mut v34840: u32 = (v34835 as u64 >> 1 as u64)
        as u32;
    let mut v34841: u8 = (v34839 as u64 ^ v34837 as u64) as u8;
    let mut v34842: u8 = (v34841 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v34843: u8 = (v34842 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v34844: u32 = v34843 as u32;
    let mut v34845: u64 = v34843 as u64;
    let mut v34846: u32 = (v34844 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v34847: u32 = ((v34844 as u64) << 1 as u64)
        as u32;
    let mut v34848: u32 = (v34847 as u64
        & 500 as u64 as u64) as u32;
    let mut v34849: u32 = (v34846 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v34850: u32 = (v34849 as u64).wrapping_add(v34848 as u64)
        as u32;
    let mut v34851: u64 = v34850 as u64;
    let mut v34852: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34853: u32 = (v34840 as u64 ^ v34827 as u64) as u32;
    let mut v34854: u32 = (v34853 as u64
        ^ 2724496979 as u64 as u64) as u32;
    let mut v34855: u64 = v34845 << 2 as u64;
    let mut v34856: u64 = v34855.wrapping_add(v34852);
    profile_write((*s).ctx, v34856, 4 as u64, v34851);
    let mut v34858: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v34859: u32 = v34858 as u32;
    let mut v34860: u32 = (v34854 as u64 & v34859 as u64) as u32;
    let mut v34861: u32 = ((v34860 as u64) << 1 as u64)
        as u32;
    let mut v34862: u32 = (v34861 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v34863: u32 = (v34860 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v34864: u32 = (v34863 as u64).wrapping_sub(v34862 as u64)
        as u32;
    let mut v34865: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v34866: u32 = v34865 as u32;
    let mut v34867: u32 = (v34854 as u64 & v34866 as u64) as u32;
    let mut v34868: u32 = ((v34867 as u64) << 1 as u64)
        as u32;
    let mut v34869: u32 = (v34868 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v34870: u32 = (v34867 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v34871: u32 = (v34870 as u64).wrapping_sub(v34869 as u64)
        as u32;
    let mut v34872: u32 = (v34864 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v34873: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v34874: u32 = v34873 as u32;
    let mut v34875: u32 = (v34874 as u64
        & 31 as u64 as u64) as u32;
    let mut v34876: u32 = ((v34872 as u64) << v34875) as u32;
    let mut v34877: u32 = ((v34876 as u64) << 1 as u64)
        as u32;
    let mut v34878: u32 = (v34877 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v34879: u32 = (v34871 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v34880: u32 = (v34876 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v34881: u32 = (v34880 as u64).wrapping_sub(v34878 as u64)
        as u32;
    let mut v34882: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v34883: u32 = v34882 as u32;
    let mut v34884: u32 = (v34883 as u64
        & 31 as u64 as u64) as u32;
    let mut v34885: u32 = (v34879 as u64 >> v34884) as u32;
    let mut v34886: u32 = ((v34885 as u64) << 1 as u64)
        as u32;
    let mut v34887: u32 = (v34886 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v34888: u32 = (v34885 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v34889: u32 = (v34888 as u64).wrapping_sub(v34887 as u64)
        as u32;
    let mut v34890: u32 = (v34889 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v34891: u32 = (v34881 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v34892: u32 = (v34891 as u64 | v34890 as u64) as u32;
    let mut v34893: u32 = ((v34892 as u64) << 1 as u64)
        as u32;
    let mut v34894: u32 = (v34893 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v34895: u32 = (v34892 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v34896: u32 = (v34895 as u64).wrapping_sub(v34894 as u64)
        as u32;
    let mut v34897: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v34898: u64 = v34897 ^ (*s).v14059;
    let mut v34899: u32 = v34898 as u32;
    let mut v34900: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v34901: u64 = v34855.wrapping_add(v34900);
    let mut v34902: u64 = profile_read((*s).ctx, v34901, 1 as u64);
    let mut v34903: u32 = (v34896 as u64 ^ v34899 as u64) as u32;
    let mut v34904: u32 = (v34903 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v34905: u64 = v34904 as u64;
    let mut v34906: u64 = v34902 << 2 as u64;
    let mut v34907: u64 = v34906 & 1020 as u64 as u64;
    let mut v34908: u64 = v34907.wrapping_add(v34900);
    profile_write((*s).ctx, v34908, 4 as u64, v34905);
    let mut v34910: u64 = (*s)
        .v14058
        .wrapping_add(312 as u64 as u64);
    let mut v34911: u64 = profile_read((*s).ctx, v34910, 4 as u64);
    let mut v34912: u64 = v34911 ^ (*s).v14157;
    let mut v34913: u32 = v34912 as u32;
    let mut v34914: u32 = (v34913 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v34915: u64 = v34914 as u64;
    let mut v34916: u64 = v34775
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v34916);
    let mut v34918: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v34919: u32 = (v34781 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v34920: u64 = v34855.wrapping_add(v34918);
    profile_write((*s).ctx, v34920, 4 as u64, v34915);
    let mut v34922: u64 = v34919 as i32 as u64;
    let mut v34923: u64 = v34922 << 2 as u64;
    let mut v34924: u64 = v34923.wrapping_add((*s).v61);
    let mut v34925: u64 = profile_read((*s).ctx, v34924, 4 as u64);
    let mut v34926: u64 = v34925
        & 4294967295 as u64 as u64;
    let mut v34927: u8 = ((v34926 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v34927 != 0 {
        return 157 as u32
    } else {
        (*s).v68 = 195114 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_157(mut s: *mut forward_state) -> u32 {
    let mut v34929: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v34930: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v34931: u32 = v34930 as u32;
    let mut v34932: u32 = (v34931 as u64
        & 137 as u64 as u64) as u32;
    let mut v34933: u32 = ((v34931 as u64) << 1 as u64)
        as u32;
    let mut v34934: u32 = (v34933 as u64
        & 18 as u64 as u64) as u32;
    let mut v34935: u32 = v34929 as u32;
    let mut v34936: u32 = (v34935 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v34937: u32 = (v34932 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v34938: u32 = (v34937 as u64).wrapping_sub(v34934 as u64)
        as u32;
    let mut v34939: u64 = v34936 as i32 as u64;
    let mut v34940: u32 = (v34938 as u64 >> 1 as u64)
        as u32;
    let mut v34941: u32 = (v34940 as u64
        & 127 as u64 as u64) as u32;
    let mut v34942: u32 = (v34941 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v34943: u32 = ((v34942 as u64) << 1 as u64)
        as u32;
    let mut v34944: u32 = (v34943 as u64
        & 96 as u64 as u64) as u32;
    let mut v34945: u32 = (v34942 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v34946: u32 = (v34945 as u64).wrapping_sub(v34944 as u64)
        as u32;
    let mut v34947: u32 = (v34946 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v34948: u32 = ((v34947 as u64) << 1 as u64)
        as u32;
    let mut v34949: u32 = (v34948 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v34950: u32 = (v34947 as u64).wrapping_sub(v34949 as u64)
        as u32;
    let mut v34951: u32 = (v34950 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v34952: u32 = (v34951 as u64
        ^ 428247268 as u64 as u64) as u32;
    let mut v34953: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v34954: u32 = v34953 as u32;
    let mut v34955: u32 = (v34952 as u64 & v34954 as u64) as u32;
    let mut v34956: u32 = ((v34955 as u64) << 1 as u64)
        as u32;
    let mut v34957: u32 = (v34956 as u64
        & 206 as u64 as u64) as u32;
    let mut v34958: u32 = (v34955 as u64).wrapping_sub(v34957 as u64)
        as u32;
    let mut v34959: u8 = v34958 as u8;
    let mut v34960: u8 = (v34959 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v34961: u8 = (v34960 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v34962: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v34963: u8 = v34962 as u8;
    let mut v34964: u8 = (v34963 as u64
        & 31 as u64 as u64) as u8;
    let mut v34965: u8 = (v34961 as u64 >> v34964 as i32)
        as u8;
    let mut v34966: u64 = v34939 << 3 as u64;
    let mut v34967: u64 = v34966.wrapping_add((*s).v84);
    let mut v34968: u64 = profile_read((*s).ctx, v34967, 8 as u64);
    let mut v34969: u8 = ((v34965 as u64) << 1 as u64)
        as u8;
    let mut v34970: u8 = v34951 as u8;
    let mut v34971: u8 = (v34970 as u64
        ^ 228 as u64 as u64) as u8;
    let mut v34972: u8 = (v34969 as u64
        & 20 as u64 as u64) as u8;
    let mut v34973: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v34974: u8 = v34973 as u8;
    let mut v34975: u8 = (v34974 as u64
        & 31 as u64 as u64) as u8;
    let mut v34976: u8 = ((v34971 as u64) << v34975 as i32)
        as u8;
    let mut v34977: u8 = ((v34976 as u64) << 1 as u64)
        as u8;
    let mut v34978: u8 = (v34977 as u64
        & 100 as u64 as u64) as u8;
    let mut v34979: u64 = v34968
        .wrapping_add(18446744072017982626 as u64 as u64);
    let mut v34980: u64 = profile_read((*s).ctx, v34979, 4 as u64);
    let mut v34981: u32 = v34980 as u32;
    let mut v34982: u32 = (v34981 as u64
        ^ 2885863482 as u64 as u64) as u32;
    let mut v34983: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v34984: u32 = v34983 as u32;
    let mut v34985: u32 = (v34982 as u64 & v34984 as u64) as u32;
    let mut v34986: u32 = ((v34985 as u64) << 1 as u64)
        as u32;
    let mut v34987: u32 = (v34986 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v34988: u32 = (v34985 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v34989: u32 = (v34988 as u64).wrapping_sub(v34987 as u64)
        as u32;
    let mut v34990: u8 = (v34965 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v34991: u8 = (v34990 as u64).wrapping_sub(v34972 as u64)
        as u8;
    let mut v34992: u8 = (v34976 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v34993: u8 = (v34992 as u64).wrapping_sub(v34978 as u64)
        as u8;
    let mut v34994: u32 = (v34989 as u64 >> 1 as u64)
        as u32;
    let mut v34995: u8 = (v34993 as u64 ^ v34991 as u64) as u8;
    let mut v34996: u8 = (v34995 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v34997: u8 = (v34996 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v34998: u32 = v34997 as u32;
    let mut v34999: u64 = v34997 as u64;
    let mut v35000: u32 = (v34998 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v35001: u32 = ((v34998 as u64) << 1 as u64)
        as u32;
    let mut v35002: u32 = (v35001 as u64
        & 500 as u64 as u64) as u32;
    let mut v35003: u32 = (v35000 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v35004: u32 = (v35003 as u64).wrapping_add(v35002 as u64)
        as u32;
    let mut v35005: u64 = v35004 as u64;
    let mut v35006: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35007: u32 = (v34994 as u64 ^ v34981 as u64) as u32;
    let mut v35008: u32 = (v35007 as u64
        ^ 2724496978 as u64 as u64) as u32;
    let mut v35009: u64 = v34999 << 2 as u64;
    let mut v35010: u64 = v35009.wrapping_add(v35006);
    profile_write((*s).ctx, v35010, 4 as u64, v35005);
    let mut v35012: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v35013: u32 = v35012 as u32;
    let mut v35014: u32 = (v35008 as u64 & v35013 as u64) as u32;
    let mut v35015: u32 = ((v35014 as u64) << 1 as u64)
        as u32;
    let mut v35016: u32 = (v35015 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v35017: u32 = (v35014 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v35018: u32 = (v35017 as u64).wrapping_sub(v35016 as u64)
        as u32;
    let mut v35019: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v35020: u32 = v35019 as u32;
    let mut v35021: u32 = (v35008 as u64 & v35020 as u64) as u32;
    let mut v35022: u32 = ((v35021 as u64) << 1 as u64)
        as u32;
    let mut v35023: u32 = (v35022 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v35024: u32 = (v35021 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v35025: u32 = (v35024 as u64).wrapping_sub(v35023 as u64)
        as u32;
    let mut v35026: u32 = (v35018 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v35027: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v35028: u32 = v35027 as u32;
    let mut v35029: u32 = (v35028 as u64
        & 31 as u64 as u64) as u32;
    let mut v35030: u32 = ((v35026 as u64) << v35029) as u32;
    let mut v35031: u32 = ((v35030 as u64) << 1 as u64)
        as u32;
    let mut v35032: u32 = (v35031 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v35033: u32 = (v35025 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v35034: u32 = (v35030 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v35035: u32 = (v35034 as u64).wrapping_sub(v35032 as u64)
        as u32;
    let mut v35036: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v35037: u32 = v35036 as u32;
    let mut v35038: u32 = (v35037 as u64
        & 31 as u64 as u64) as u32;
    let mut v35039: u32 = (v35033 as u64 >> v35038) as u32;
    let mut v35040: u32 = ((v35039 as u64) << 1 as u64)
        as u32;
    let mut v35041: u32 = (v35040 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v35042: u32 = (v35039 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v35043: u32 = (v35042 as u64).wrapping_sub(v35041 as u64)
        as u32;
    let mut v35044: u32 = (v35043 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v35045: u32 = (v35035 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v35046: u32 = (v35045 as u64 | v35044 as u64) as u32;
    let mut v35047: u32 = ((v35046 as u64) << 1 as u64)
        as u32;
    let mut v35048: u32 = (v35047 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v35049: u32 = (v35046 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v35050: u32 = (v35049 as u64).wrapping_sub(v35048 as u64)
        as u32;
    let mut v35051: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v35052: u64 = v35051 ^ (*s).v14059;
    let mut v35053: u32 = v35052 as u32;
    let mut v35054: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35055: u64 = v35009.wrapping_add(v35054);
    let mut v35056: u64 = profile_read((*s).ctx, v35055, 1 as u64);
    let mut v35057: u32 = (v35050 as u64 ^ v35053 as u64) as u32;
    let mut v35058: u32 = (v35057 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v35059: u64 = v35058 as u64;
    let mut v35060: u64 = v35056 << 2 as u64;
    let mut v35061: u64 = v35060 & 1020 as u64 as u64;
    let mut v35062: u64 = v35061.wrapping_add(v35054);
    profile_write((*s).ctx, v35062, 4 as u64, v35059);
    let mut v35064: u64 = (*s)
        .v14058
        .wrapping_add(316 as u64 as u64);
    let mut v35065: u64 = profile_read((*s).ctx, v35064, 4 as u64);
    let mut v35066: u64 = v35065 ^ (*s).v14157;
    let mut v35067: u32 = v35066 as u32;
    let mut v35068: u32 = (v35067 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v35069: u64 = v35068 as u64;
    let mut v35070: u64 = v34929
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v35070);
    let mut v35072: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v35073: u32 = (v34935 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v35074: u64 = v35009.wrapping_add(v35072);
    profile_write((*s).ctx, v35074, 4 as u64, v35069);
    let mut v35076: u64 = v35073 as i32 as u64;
    let mut v35077: u64 = v35076 << 2 as u64;
    let mut v35078: u64 = v35077.wrapping_add((*s).v61);
    let mut v35079: u64 = profile_read((*s).ctx, v35078, 4 as u64);
    let mut v35080: u64 = v35079
        & 4294967295 as u64 as u64;
    let mut v35081: u8 = ((v35080 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v35081 != 0 {
        return 158 as u32
    } else {
        (*s).v68 = 195266 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_158(mut s: *mut forward_state) -> u32 {
    let mut v35083: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v35084: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v35085: u32 = v35084 as u32;
    let mut v35086: u32 = (v35085 as u64
        & 138 as u64 as u64) as u32;
    let mut v35087: u32 = ((v35085 as u64) << 1 as u64)
        as u32;
    let mut v35088: u32 = (v35087 as u64
        & 16 as u64 as u64) as u32;
    let mut v35089: u32 = v35083 as u32;
    let mut v35090: u32 = (v35089 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v35091: u32 = (v35086 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v35092: u32 = (v35091 as u64).wrapping_sub(v35088 as u64)
        as u32;
    let mut v35093: u64 = v35090 as i32 as u64;
    let mut v35094: u32 = (v35092 as u64 >> 1 as u64)
        as u32;
    let mut v35095: u32 = (v35094 as u64
        & 127 as u64 as u64) as u32;
    let mut v35096: u32 = (v35095 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v35097: u32 = ((v35096 as u64) << 1 as u64)
        as u32;
    let mut v35098: u32 = (v35097 as u64
        & 96 as u64 as u64) as u32;
    let mut v35099: u32 = (v35096 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v35100: u32 = (v35099 as u64).wrapping_sub(v35098 as u64)
        as u32;
    let mut v35101: u32 = (v35100 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v35102: u32 = ((v35101 as u64) << 1 as u64)
        as u32;
    let mut v35103: u32 = (v35102 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v35104: u32 = (v35101 as u64).wrapping_sub(v35103 as u64)
        as u32;
    let mut v35105: u32 = (v35104 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v35106: u32 = (v35105 as u64
        ^ 428247271 as u64 as u64) as u32;
    let mut v35107: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v35108: u32 = v35107 as u32;
    let mut v35109: u32 = (v35106 as u64 & v35108 as u64) as u32;
    let mut v35110: u32 = ((v35109 as u64) << 1 as u64)
        as u32;
    let mut v35111: u32 = (v35110 as u64
        & 206 as u64 as u64) as u32;
    let mut v35112: u32 = (v35109 as u64).wrapping_sub(v35111 as u64)
        as u32;
    let mut v35113: u8 = v35112 as u8;
    let mut v35114: u8 = (v35113 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v35115: u8 = (v35114 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v35116: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v35117: u8 = v35116 as u8;
    let mut v35118: u8 = (v35117 as u64
        & 31 as u64 as u64) as u8;
    let mut v35119: u8 = (v35115 as u64 >> v35118 as i32)
        as u8;
    let mut v35120: u64 = v35093 << 3 as u64;
    let mut v35121: u64 = v35120.wrapping_add((*s).v84);
    let mut v35122: u64 = profile_read((*s).ctx, v35121, 8 as u64);
    let mut v35123: u8 = ((v35119 as u64) << 1 as u64)
        as u8;
    let mut v35124: u8 = v35105 as u8;
    let mut v35125: u8 = (v35124 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v35126: u8 = (v35123 as u64
        & 20 as u64 as u64) as u8;
    let mut v35127: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v35128: u8 = v35127 as u8;
    let mut v35129: u8 = (v35128 as u64
        & 31 as u64 as u64) as u8;
    let mut v35130: u8 = ((v35125 as u64) << v35129 as i32)
        as u8;
    let mut v35131: u8 = ((v35130 as u64) << 1 as u64)
        as u8;
    let mut v35132: u8 = (v35131 as u64
        & 100 as u64 as u64) as u8;
    let mut v35133: u64 = v35122
        .wrapping_add(18446744072017982622 as u64 as u64);
    let mut v35134: u64 = profile_read((*s).ctx, v35133, 4 as u64);
    let mut v35135: u32 = v35134 as u32;
    let mut v35136: u32 = (v35135 as u64
        ^ 2885863481 as u64 as u64) as u32;
    let mut v35137: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v35138: u32 = v35137 as u32;
    let mut v35139: u32 = (v35136 as u64 & v35138 as u64) as u32;
    let mut v35140: u32 = ((v35139 as u64) << 1 as u64)
        as u32;
    let mut v35141: u32 = (v35140 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v35142: u32 = (v35139 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v35143: u32 = (v35142 as u64).wrapping_sub(v35141 as u64)
        as u32;
    let mut v35144: u8 = (v35119 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v35145: u8 = (v35144 as u64).wrapping_sub(v35126 as u64)
        as u8;
    let mut v35146: u8 = (v35130 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v35147: u8 = (v35146 as u64).wrapping_sub(v35132 as u64)
        as u8;
    let mut v35148: u32 = (v35143 as u64 >> 1 as u64)
        as u32;
    let mut v35149: u8 = (v35147 as u64 ^ v35145 as u64) as u8;
    let mut v35150: u8 = (v35149 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v35151: u8 = (v35150 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v35152: u32 = v35151 as u32;
    let mut v35153: u64 = v35151 as u64;
    let mut v35154: u32 = (v35152 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v35155: u32 = ((v35152 as u64) << 1 as u64)
        as u32;
    let mut v35156: u32 = (v35155 as u64
        & 500 as u64 as u64) as u32;
    let mut v35157: u32 = (v35154 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v35158: u32 = (v35157 as u64).wrapping_add(v35156 as u64)
        as u32;
    let mut v35159: u64 = v35158 as u64;
    let mut v35160: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35161: u32 = (v35148 as u64 ^ v35135 as u64) as u32;
    let mut v35162: u32 = (v35161 as u64
        ^ 2724496977 as u64 as u64) as u32;
    let mut v35163: u64 = v35153 << 2 as u64;
    let mut v35164: u64 = v35163.wrapping_add(v35160);
    profile_write((*s).ctx, v35164, 4 as u64, v35159);
    let mut v35166: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v35167: u32 = v35166 as u32;
    let mut v35168: u32 = (v35162 as u64 & v35167 as u64) as u32;
    let mut v35169: u32 = ((v35168 as u64) << 1 as u64)
        as u32;
    let mut v35170: u32 = (v35169 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v35171: u32 = (v35168 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v35172: u32 = (v35171 as u64).wrapping_sub(v35170 as u64)
        as u32;
    let mut v35173: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v35174: u32 = v35173 as u32;
    let mut v35175: u32 = (v35162 as u64 & v35174 as u64) as u32;
    let mut v35176: u32 = ((v35175 as u64) << 1 as u64)
        as u32;
    let mut v35177: u32 = (v35176 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v35178: u32 = (v35175 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v35179: u32 = (v35178 as u64).wrapping_sub(v35177 as u64)
        as u32;
    let mut v35180: u32 = (v35172 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v35181: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v35182: u32 = v35181 as u32;
    let mut v35183: u32 = (v35182 as u64
        & 31 as u64 as u64) as u32;
    let mut v35184: u32 = ((v35180 as u64) << v35183) as u32;
    let mut v35185: u32 = ((v35184 as u64) << 1 as u64)
        as u32;
    let mut v35186: u32 = (v35185 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v35187: u32 = (v35179 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v35188: u32 = (v35184 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v35189: u32 = (v35188 as u64).wrapping_sub(v35186 as u64)
        as u32;
    let mut v35190: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v35191: u32 = v35190 as u32;
    let mut v35192: u32 = (v35191 as u64
        & 31 as u64 as u64) as u32;
    let mut v35193: u32 = (v35187 as u64 >> v35192) as u32;
    let mut v35194: u32 = ((v35193 as u64) << 1 as u64)
        as u32;
    let mut v35195: u32 = (v35194 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v35196: u32 = (v35193 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v35197: u32 = (v35196 as u64).wrapping_sub(v35195 as u64)
        as u32;
    let mut v35198: u32 = (v35197 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v35199: u32 = (v35189 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v35200: u32 = (v35199 as u64 | v35198 as u64) as u32;
    let mut v35201: u32 = ((v35200 as u64) << 1 as u64)
        as u32;
    let mut v35202: u32 = (v35201 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v35203: u32 = (v35200 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v35204: u32 = (v35203 as u64).wrapping_sub(v35202 as u64)
        as u32;
    let mut v35205: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v35206: u64 = v35205 ^ (*s).v14059;
    let mut v35207: u32 = v35206 as u32;
    let mut v35208: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35209: u64 = v35163.wrapping_add(v35208);
    let mut v35210: u64 = profile_read((*s).ctx, v35209, 1 as u64);
    let mut v35211: u32 = (v35204 as u64 ^ v35207 as u64) as u32;
    let mut v35212: u32 = (v35211 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v35213: u64 = v35212 as u64;
    let mut v35214: u64 = v35210 << 2 as u64;
    let mut v35215: u64 = v35214 & 1020 as u64 as u64;
    let mut v35216: u64 = v35215.wrapping_add(v35208);
    profile_write((*s).ctx, v35216, 4 as u64, v35213);
    let mut v35218: u64 = (*s)
        .v14058
        .wrapping_add(304 as u64 as u64);
    let mut v35219: u64 = profile_read((*s).ctx, v35218, 4 as u64);
    let mut v35220: u64 = v35219 ^ (*s).v14157;
    let mut v35221: u32 = v35220 as u32;
    let mut v35222: u32 = (v35221 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v35223: u64 = v35222 as u64;
    let mut v35224: u64 = v35083
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v35224);
    let mut v35226: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v35227: u32 = (v35089 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v35228: u64 = v35163.wrapping_add(v35226);
    profile_write((*s).ctx, v35228, 4 as u64, v35223);
    let mut v35230: u64 = v35227 as i32 as u64;
    let mut v35231: u64 = v35230 << 2 as u64;
    let mut v35232: u64 = v35231.wrapping_add((*s).v61);
    let mut v35233: u64 = profile_read((*s).ctx, v35232, 4 as u64);
    let mut v35234: u64 = v35233
        & 4294967295 as u64 as u64;
    let mut v35235: u8 = ((v35234 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v35235 != 0 {
        return 159 as u32
    } else {
        (*s).v68 = 195418 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_159(mut s: *mut forward_state) -> u32 {
    let mut v35237: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v35238: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v35239: u32 = v35238 as u32;
    let mut v35240: u32 = (v35239 as u64
        & 139 as u64 as u64) as u32;
    let mut v35241: u32 = ((v35239 as u64) << 1 as u64)
        as u32;
    let mut v35242: u32 = (v35241 as u64
        & 18 as u64 as u64) as u32;
    let mut v35243: u32 = v35237 as u32;
    let mut v35244: u32 = (v35243 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v35245: u32 = (v35240 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v35246: u32 = (v35245 as u64).wrapping_sub(v35242 as u64)
        as u32;
    let mut v35247: u64 = v35244 as i32 as u64;
    let mut v35248: u32 = (v35246 as u64 >> 1 as u64)
        as u32;
    let mut v35249: u32 = (v35248 as u64
        & 127 as u64 as u64) as u32;
    let mut v35250: u32 = (v35249 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v35251: u32 = ((v35250 as u64) << 1 as u64)
        as u32;
    let mut v35252: u32 = (v35251 as u64
        & 96 as u64 as u64) as u32;
    let mut v35253: u32 = (v35250 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v35254: u32 = (v35253 as u64).wrapping_sub(v35252 as u64)
        as u32;
    let mut v35255: u32 = (v35254 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v35256: u32 = ((v35255 as u64) << 1 as u64)
        as u32;
    let mut v35257: u32 = (v35256 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v35258: u32 = (v35255 as u64).wrapping_sub(v35257 as u64)
        as u32;
    let mut v35259: u32 = (v35258 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v35260: u32 = (v35259 as u64
        ^ 428247270 as u64 as u64) as u32;
    let mut v35261: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v35262: u32 = v35261 as u32;
    let mut v35263: u32 = (v35260 as u64 & v35262 as u64) as u32;
    let mut v35264: u32 = ((v35263 as u64) << 1 as u64)
        as u32;
    let mut v35265: u32 = (v35264 as u64
        & 206 as u64 as u64) as u32;
    let mut v35266: u32 = (v35263 as u64).wrapping_sub(v35265 as u64)
        as u32;
    let mut v35267: u8 = v35266 as u8;
    let mut v35268: u8 = (v35267 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v35269: u8 = (v35268 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v35270: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v35271: u8 = v35270 as u8;
    let mut v35272: u8 = (v35271 as u64
        & 31 as u64 as u64) as u8;
    let mut v35273: u8 = (v35269 as u64 >> v35272 as i32)
        as u8;
    let mut v35274: u64 = v35247 << 3 as u64;
    let mut v35275: u64 = v35274.wrapping_add((*s).v84);
    let mut v35276: u64 = profile_read((*s).ctx, v35275, 8 as u64);
    let mut v35277: u8 = ((v35273 as u64) << 1 as u64)
        as u8;
    let mut v35278: u8 = v35259 as u8;
    let mut v35279: u8 = (v35278 as u64
        ^ 230 as u64 as u64) as u8;
    let mut v35280: u8 = (v35277 as u64
        & 20 as u64 as u64) as u8;
    let mut v35281: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v35282: u8 = v35281 as u8;
    let mut v35283: u8 = (v35282 as u64
        & 31 as u64 as u64) as u8;
    let mut v35284: u8 = ((v35279 as u64) << v35283 as i32)
        as u8;
    let mut v35285: u8 = ((v35284 as u64) << 1 as u64)
        as u8;
    let mut v35286: u8 = (v35285 as u64
        & 100 as u64 as u64) as u8;
    let mut v35287: u64 = v35276
        .wrapping_add(18446744072017982618 as u64 as u64);
    let mut v35288: u64 = profile_read((*s).ctx, v35287, 4 as u64);
    let mut v35289: u32 = v35288 as u32;
    let mut v35290: u32 = (v35289 as u64
        ^ 2885863480 as u64 as u64) as u32;
    let mut v35291: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v35292: u32 = v35291 as u32;
    let mut v35293: u32 = (v35290 as u64 & v35292 as u64) as u32;
    let mut v35294: u32 = ((v35293 as u64) << 1 as u64)
        as u32;
    let mut v35295: u32 = (v35294 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v35296: u32 = (v35293 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v35297: u32 = (v35296 as u64).wrapping_sub(v35295 as u64)
        as u32;
    let mut v35298: u8 = (v35273 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v35299: u8 = (v35298 as u64).wrapping_sub(v35280 as u64)
        as u8;
    let mut v35300: u8 = (v35284 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v35301: u8 = (v35300 as u64).wrapping_sub(v35286 as u64)
        as u8;
    let mut v35302: u32 = (v35297 as u64 >> 1 as u64)
        as u32;
    let mut v35303: u8 = (v35301 as u64 ^ v35299 as u64) as u8;
    let mut v35304: u8 = (v35303 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v35305: u8 = (v35304 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v35306: u32 = v35305 as u32;
    let mut v35307: u64 = v35305 as u64;
    let mut v35308: u32 = (v35306 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v35309: u32 = ((v35306 as u64) << 1 as u64)
        as u32;
    let mut v35310: u32 = (v35309 as u64
        & 500 as u64 as u64) as u32;
    let mut v35311: u32 = (v35308 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v35312: u32 = (v35311 as u64).wrapping_add(v35310 as u64)
        as u32;
    let mut v35313: u64 = v35312 as u64;
    let mut v35314: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35315: u32 = (v35302 as u64 ^ v35289 as u64) as u32;
    let mut v35316: u32 = (v35315 as u64
        ^ 2724496976 as u64 as u64) as u32;
    let mut v35317: u64 = v35307 << 2 as u64;
    let mut v35318: u64 = v35317.wrapping_add(v35314);
    profile_write((*s).ctx, v35318, 4 as u64, v35313);
    let mut v35320: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v35321: u32 = v35320 as u32;
    let mut v35322: u32 = (v35316 as u64 & v35321 as u64) as u32;
    let mut v35323: u32 = ((v35322 as u64) << 1 as u64)
        as u32;
    let mut v35324: u32 = (v35323 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v35325: u32 = (v35322 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v35326: u32 = (v35325 as u64).wrapping_sub(v35324 as u64)
        as u32;
    let mut v35327: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v35328: u32 = v35327 as u32;
    let mut v35329: u32 = (v35316 as u64 & v35328 as u64) as u32;
    let mut v35330: u32 = ((v35329 as u64) << 1 as u64)
        as u32;
    let mut v35331: u32 = (v35330 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v35332: u32 = (v35329 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v35333: u32 = (v35332 as u64).wrapping_sub(v35331 as u64)
        as u32;
    let mut v35334: u32 = (v35326 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v35335: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v35336: u32 = v35335 as u32;
    let mut v35337: u32 = (v35336 as u64
        & 31 as u64 as u64) as u32;
    let mut v35338: u32 = ((v35334 as u64) << v35337) as u32;
    let mut v35339: u32 = ((v35338 as u64) << 1 as u64)
        as u32;
    let mut v35340: u32 = (v35339 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v35341: u32 = (v35333 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v35342: u32 = (v35338 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v35343: u32 = (v35342 as u64).wrapping_sub(v35340 as u64)
        as u32;
    let mut v35344: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v35345: u32 = v35344 as u32;
    let mut v35346: u32 = (v35345 as u64
        & 31 as u64 as u64) as u32;
    let mut v35347: u32 = (v35341 as u64 >> v35346) as u32;
    let mut v35348: u32 = ((v35347 as u64) << 1 as u64)
        as u32;
    let mut v35349: u32 = (v35348 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v35350: u32 = (v35347 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v35351: u32 = (v35350 as u64).wrapping_sub(v35349 as u64)
        as u32;
    let mut v35352: u32 = (v35351 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v35353: u32 = (v35343 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v35354: u32 = (v35353 as u64 | v35352 as u64) as u32;
    let mut v35355: u32 = ((v35354 as u64) << 1 as u64)
        as u32;
    let mut v35356: u32 = (v35355 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v35357: u32 = (v35354 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v35358: u32 = (v35357 as u64).wrapping_sub(v35356 as u64)
        as u32;
    let mut v35359: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v35360: u64 = v35359 ^ (*s).v14059;
    let mut v35361: u32 = v35360 as u32;
    let mut v35362: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35363: u64 = v35317.wrapping_add(v35362);
    let mut v35364: u64 = profile_read((*s).ctx, v35363, 1 as u64);
    let mut v35365: u32 = (v35358 as u64 ^ v35361 as u64) as u32;
    let mut v35366: u32 = (v35365 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v35367: u64 = v35366 as u64;
    let mut v35368: u64 = v35364 << 2 as u64;
    let mut v35369: u64 = v35368 & 1020 as u64 as u64;
    let mut v35370: u64 = v35369.wrapping_add(v35362);
    profile_write((*s).ctx, v35370, 4 as u64, v35367);
    let mut v35372: u64 = (*s)
        .v14058
        .wrapping_add(308 as u64 as u64);
    let mut v35373: u64 = profile_read((*s).ctx, v35372, 4 as u64);
    let mut v35374: u64 = v35373 ^ (*s).v14157;
    let mut v35375: u32 = v35374 as u32;
    let mut v35376: u32 = (v35375 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v35377: u64 = v35376 as u64;
    let mut v35378: u64 = v35237
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v35378);
    let mut v35380: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v35381: u32 = (v35243 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v35382: u64 = v35317.wrapping_add(v35380);
    profile_write((*s).ctx, v35382, 4 as u64, v35377);
    let mut v35384: u64 = v35381 as i32 as u64;
    let mut v35385: u64 = v35384 << 2 as u64;
    let mut v35386: u64 = v35385.wrapping_add((*s).v61);
    let mut v35387: u64 = profile_read((*s).ctx, v35386, 4 as u64);
    let mut v35388: u64 = v35387
        & 4294967295 as u64 as u64;
    let mut v35389: u8 = ((v35388 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v35389 != 0 {
        return 160 as u32
    } else {
        (*s).v68 = 195570 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_160(mut s: *mut forward_state) -> u32 {
    let mut v35391: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v35392: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v35393: u32 = v35392 as u32;
    let mut v35394: u32 = (v35393 as u64
        & 140 as u64 as u64) as u32;
    let mut v35395: u32 = ((v35393 as u64) << 1 as u64)
        as u32;
    let mut v35396: u32 = (v35395 as u64
        & 24 as u64 as u64) as u32;
    let mut v35397: u32 = v35391 as u32;
    let mut v35398: u32 = (v35397 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v35399: u32 = (v35394 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v35400: u32 = (v35399 as u64).wrapping_sub(v35396 as u64)
        as u32;
    let mut v35401: u64 = v35398 as i32 as u64;
    let mut v35402: u32 = (v35400 as u64 >> 1 as u64)
        as u32;
    let mut v35403: u32 = (v35402 as u64
        & 126 as u64 as u64) as u32;
    let mut v35404: u32 = (v35403 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v35405: u32 = ((v35404 as u64) << 1 as u64)
        as u32;
    let mut v35406: u32 = (v35405 as u64
        & 96 as u64 as u64) as u32;
    let mut v35407: u32 = (v35404 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v35408: u32 = (v35407 as u64).wrapping_sub(v35406 as u64)
        as u32;
    let mut v35409: u32 = (v35408 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v35410: u32 = ((v35409 as u64) << 1 as u64)
        as u32;
    let mut v35411: u32 = (v35410 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v35412: u32 = (v35409 as u64).wrapping_sub(v35411 as u64)
        as u32;
    let mut v35413: u32 = (v35412 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v35414: u32 = (v35413 as u64
        ^ 428247265 as u64 as u64) as u32;
    let mut v35415: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v35416: u32 = v35415 as u32;
    let mut v35417: u32 = (v35414 as u64 & v35416 as u64) as u32;
    let mut v35418: u32 = ((v35417 as u64) << 1 as u64)
        as u32;
    let mut v35419: u32 = (v35418 as u64
        & 206 as u64 as u64) as u32;
    let mut v35420: u32 = (v35417 as u64).wrapping_sub(v35419 as u64)
        as u32;
    let mut v35421: u8 = v35420 as u8;
    let mut v35422: u8 = (v35421 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v35423: u8 = (v35422 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v35424: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v35425: u8 = v35424 as u8;
    let mut v35426: u8 = (v35425 as u64
        & 31 as u64 as u64) as u8;
    let mut v35427: u8 = (v35423 as u64 >> v35426 as i32)
        as u8;
    let mut v35428: u64 = v35401 << 3 as u64;
    let mut v35429: u64 = v35428.wrapping_add((*s).v84);
    let mut v35430: u64 = profile_read((*s).ctx, v35429, 8 as u64);
    let mut v35431: u8 = ((v35427 as u64) << 1 as u64)
        as u8;
    let mut v35432: u8 = v35413 as u8;
    let mut v35433: u8 = (v35432 as u64
        ^ 225 as u64 as u64) as u8;
    let mut v35434: u8 = (v35431 as u64
        & 20 as u64 as u64) as u8;
    let mut v35435: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v35436: u8 = v35435 as u8;
    let mut v35437: u8 = (v35436 as u64
        & 31 as u64 as u64) as u8;
    let mut v35438: u8 = ((v35433 as u64) << v35437 as i32)
        as u8;
    let mut v35439: u8 = ((v35438 as u64) << 1 as u64)
        as u8;
    let mut v35440: u8 = (v35439 as u64
        & 100 as u64 as u64) as u8;
    let mut v35441: u64 = v35430
        .wrapping_add(18446744072017982614 as u64 as u64);
    let mut v35442: u64 = profile_read((*s).ctx, v35441, 4 as u64);
    let mut v35443: u32 = v35442 as u32;
    let mut v35444: u32 = (v35443 as u64
        ^ 2885863487 as u64 as u64) as u32;
    let mut v35445: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v35446: u32 = v35445 as u32;
    let mut v35447: u32 = (v35444 as u64 & v35446 as u64) as u32;
    let mut v35448: u32 = ((v35447 as u64) << 1 as u64)
        as u32;
    let mut v35449: u32 = (v35448 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v35450: u32 = (v35447 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v35451: u32 = (v35450 as u64).wrapping_sub(v35449 as u64)
        as u32;
    let mut v35452: u8 = (v35427 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v35453: u8 = (v35452 as u64).wrapping_sub(v35434 as u64)
        as u8;
    let mut v35454: u8 = (v35438 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v35455: u8 = (v35454 as u64).wrapping_sub(v35440 as u64)
        as u8;
    let mut v35456: u32 = (v35451 as u64 >> 1 as u64)
        as u32;
    let mut v35457: u8 = (v35455 as u64 ^ v35453 as u64) as u8;
    let mut v35458: u8 = (v35457 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v35459: u8 = (v35458 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v35460: u32 = v35459 as u32;
    let mut v35461: u64 = v35459 as u64;
    let mut v35462: u32 = (v35460 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v35463: u32 = ((v35460 as u64) << 1 as u64)
        as u32;
    let mut v35464: u32 = (v35463 as u64
        & 500 as u64 as u64) as u32;
    let mut v35465: u32 = (v35462 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v35466: u32 = (v35465 as u64).wrapping_add(v35464 as u64)
        as u32;
    let mut v35467: u64 = v35466 as u64;
    let mut v35468: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35469: u32 = (v35456 as u64 ^ v35443 as u64) as u32;
    let mut v35470: u32 = (v35469 as u64
        ^ 2724496983 as u64 as u64) as u32;
    let mut v35471: u64 = v35461 << 2 as u64;
    let mut v35472: u64 = v35471.wrapping_add(v35468);
    profile_write((*s).ctx, v35472, 4 as u64, v35467);
    let mut v35474: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v35475: u32 = v35474 as u32;
    let mut v35476: u32 = (v35470 as u64 & v35475 as u64) as u32;
    let mut v35477: u32 = ((v35476 as u64) << 1 as u64)
        as u32;
    let mut v35478: u32 = (v35477 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v35479: u32 = (v35476 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v35480: u32 = (v35479 as u64).wrapping_sub(v35478 as u64)
        as u32;
    let mut v35481: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v35482: u32 = v35481 as u32;
    let mut v35483: u32 = (v35470 as u64 & v35482 as u64) as u32;
    let mut v35484: u32 = ((v35483 as u64) << 1 as u64)
        as u32;
    let mut v35485: u32 = (v35484 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v35486: u32 = (v35483 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v35487: u32 = (v35486 as u64).wrapping_sub(v35485 as u64)
        as u32;
    let mut v35488: u32 = (v35480 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v35489: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v35490: u32 = v35489 as u32;
    let mut v35491: u32 = (v35490 as u64
        & 31 as u64 as u64) as u32;
    let mut v35492: u32 = ((v35488 as u64) << v35491) as u32;
    let mut v35493: u32 = ((v35492 as u64) << 1 as u64)
        as u32;
    let mut v35494: u32 = (v35493 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v35495: u32 = (v35487 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v35496: u32 = (v35492 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v35497: u32 = (v35496 as u64).wrapping_sub(v35494 as u64)
        as u32;
    let mut v35498: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v35499: u32 = v35498 as u32;
    let mut v35500: u32 = (v35499 as u64
        & 31 as u64 as u64) as u32;
    let mut v35501: u32 = (v35495 as u64 >> v35500) as u32;
    let mut v35502: u32 = ((v35501 as u64) << 1 as u64)
        as u32;
    let mut v35503: u32 = (v35502 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v35504: u32 = (v35501 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v35505: u32 = (v35504 as u64).wrapping_sub(v35503 as u64)
        as u32;
    let mut v35506: u32 = (v35505 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v35507: u32 = (v35497 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v35508: u32 = (v35507 as u64 | v35506 as u64) as u32;
    let mut v35509: u32 = ((v35508 as u64) << 1 as u64)
        as u32;
    let mut v35510: u32 = (v35509 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v35511: u32 = (v35508 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v35512: u32 = (v35511 as u64).wrapping_sub(v35510 as u64)
        as u32;
    let mut v35513: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v35514: u64 = v35513 ^ (*s).v14059;
    let mut v35515: u32 = v35514 as u32;
    let mut v35516: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35517: u64 = v35471.wrapping_add(v35516);
    let mut v35518: u64 = profile_read((*s).ctx, v35517, 1 as u64);
    let mut v35519: u32 = (v35512 as u64 ^ v35515 as u64) as u32;
    let mut v35520: u32 = (v35519 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v35521: u64 = v35520 as u64;
    let mut v35522: u64 = v35518 << 2 as u64;
    let mut v35523: u64 = v35522 & 1020 as u64 as u64;
    let mut v35524: u64 = v35523.wrapping_add(v35516);
    profile_write((*s).ctx, v35524, 4 as u64, v35521);
    let mut v35526: u64 = (*s)
        .v14058
        .wrapping_add(296 as u64 as u64);
    let mut v35527: u64 = profile_read((*s).ctx, v35526, 4 as u64);
    let mut v35528: u64 = v35527 ^ (*s).v14157;
    let mut v35529: u32 = v35528 as u32;
    let mut v35530: u32 = (v35529 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v35531: u64 = v35530 as u64;
    let mut v35532: u64 = v35391
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v35532);
    let mut v35534: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v35535: u32 = (v35397 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v35536: u64 = v35471.wrapping_add(v35534);
    profile_write((*s).ctx, v35536, 4 as u64, v35531);
    let mut v35538: u64 = v35535 as i32 as u64;
    let mut v35539: u64 = v35538 << 2 as u64;
    let mut v35540: u64 = v35539.wrapping_add((*s).v61);
    let mut v35541: u64 = profile_read((*s).ctx, v35540, 4 as u64);
    let mut v35542: u64 = v35541
        & 4294967295 as u64 as u64;
    let mut v35543: u8 = ((v35542 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v35543 != 0 {
        return 161 as u32
    } else {
        (*s).v68 = 195722 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_161(mut s: *mut forward_state) -> u32 {
    let mut v35545: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v35546: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v35547: u32 = v35546 as u32;
    let mut v35548: u32 = (v35547 as u64
        & 141 as u64 as u64) as u32;
    let mut v35549: u32 = ((v35547 as u64) << 1 as u64)
        as u32;
    let mut v35550: u32 = (v35549 as u64
        & 26 as u64 as u64) as u32;
    let mut v35551: u32 = v35545 as u32;
    let mut v35552: u32 = (v35551 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v35553: u32 = (v35548 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v35554: u32 = (v35553 as u64).wrapping_sub(v35550 as u64)
        as u32;
    let mut v35555: u64 = v35552 as i32 as u64;
    let mut v35556: u32 = (v35554 as u64 >> 1 as u64)
        as u32;
    let mut v35557: u32 = (v35556 as u64
        & 127 as u64 as u64) as u32;
    let mut v35558: u32 = (v35557 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v35559: u32 = ((v35558 as u64) << 1 as u64)
        as u32;
    let mut v35560: u32 = (v35559 as u64
        & 96 as u64 as u64) as u32;
    let mut v35561: u32 = (v35558 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v35562: u32 = (v35561 as u64).wrapping_sub(v35560 as u64)
        as u32;
    let mut v35563: u32 = (v35562 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v35564: u32 = ((v35563 as u64) << 1 as u64)
        as u32;
    let mut v35565: u32 = (v35564 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v35566: u32 = (v35563 as u64).wrapping_sub(v35565 as u64)
        as u32;
    let mut v35567: u32 = (v35566 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v35568: u32 = (v35567 as u64
        ^ 428247264 as u64 as u64) as u32;
    let mut v35569: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v35570: u32 = v35569 as u32;
    let mut v35571: u32 = (v35568 as u64 & v35570 as u64) as u32;
    let mut v35572: u32 = ((v35571 as u64) << 1 as u64)
        as u32;
    let mut v35573: u32 = (v35572 as u64
        & 206 as u64 as u64) as u32;
    let mut v35574: u32 = (v35571 as u64).wrapping_sub(v35573 as u64)
        as u32;
    let mut v35575: u8 = v35574 as u8;
    let mut v35576: u8 = (v35575 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v35577: u8 = (v35576 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v35578: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v35579: u8 = v35578 as u8;
    let mut v35580: u8 = (v35579 as u64
        & 31 as u64 as u64) as u8;
    let mut v35581: u8 = (v35577 as u64 >> v35580 as i32)
        as u8;
    let mut v35582: u64 = v35555 << 3 as u64;
    let mut v35583: u64 = v35582.wrapping_add((*s).v84);
    let mut v35584: u64 = profile_read((*s).ctx, v35583, 8 as u64);
    let mut v35585: u8 = ((v35581 as u64) << 1 as u64)
        as u8;
    let mut v35586: u8 = v35567 as u8;
    let mut v35587: u8 = (v35586 as u64
        ^ 224 as u64 as u64) as u8;
    let mut v35588: u8 = (v35585 as u64
        & 20 as u64 as u64) as u8;
    let mut v35589: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v35590: u8 = v35589 as u8;
    let mut v35591: u8 = (v35590 as u64
        & 31 as u64 as u64) as u8;
    let mut v35592: u8 = ((v35587 as u64) << v35591 as i32)
        as u8;
    let mut v35593: u8 = ((v35592 as u64) << 1 as u64)
        as u8;
    let mut v35594: u8 = (v35593 as u64
        & 100 as u64 as u64) as u8;
    let mut v35595: u64 = v35584
        .wrapping_add(18446744072017982610 as u64 as u64);
    let mut v35596: u64 = profile_read((*s).ctx, v35595, 4 as u64);
    let mut v35597: u32 = v35596 as u32;
    let mut v35598: u32 = (v35597 as u64
        ^ 2885863486 as u64 as u64) as u32;
    let mut v35599: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v35600: u32 = v35599 as u32;
    let mut v35601: u32 = (v35598 as u64 & v35600 as u64) as u32;
    let mut v35602: u32 = ((v35601 as u64) << 1 as u64)
        as u32;
    let mut v35603: u32 = (v35602 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v35604: u32 = (v35601 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v35605: u32 = (v35604 as u64).wrapping_sub(v35603 as u64)
        as u32;
    let mut v35606: u8 = (v35581 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v35607: u8 = (v35606 as u64).wrapping_sub(v35588 as u64)
        as u8;
    let mut v35608: u8 = (v35592 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v35609: u8 = (v35608 as u64).wrapping_sub(v35594 as u64)
        as u8;
    let mut v35610: u32 = (v35605 as u64 >> 1 as u64)
        as u32;
    let mut v35611: u8 = (v35609 as u64 ^ v35607 as u64) as u8;
    let mut v35612: u8 = (v35611 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v35613: u8 = (v35612 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v35614: u32 = v35613 as u32;
    let mut v35615: u64 = v35613 as u64;
    let mut v35616: u32 = (v35614 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v35617: u32 = ((v35614 as u64) << 1 as u64)
        as u32;
    let mut v35618: u32 = (v35617 as u64
        & 500 as u64 as u64) as u32;
    let mut v35619: u32 = (v35616 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v35620: u32 = (v35619 as u64).wrapping_add(v35618 as u64)
        as u32;
    let mut v35621: u64 = v35620 as u64;
    let mut v35622: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35623: u32 = (v35610 as u64 ^ v35597 as u64) as u32;
    let mut v35624: u32 = (v35623 as u64
        ^ 2724496982 as u64 as u64) as u32;
    let mut v35625: u64 = v35615 << 2 as u64;
    let mut v35626: u64 = v35625.wrapping_add(v35622);
    profile_write((*s).ctx, v35626, 4 as u64, v35621);
    let mut v35628: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v35629: u32 = v35628 as u32;
    let mut v35630: u32 = (v35624 as u64 & v35629 as u64) as u32;
    let mut v35631: u32 = ((v35630 as u64) << 1 as u64)
        as u32;
    let mut v35632: u32 = (v35631 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v35633: u32 = (v35630 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v35634: u32 = (v35633 as u64).wrapping_sub(v35632 as u64)
        as u32;
    let mut v35635: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v35636: u32 = v35635 as u32;
    let mut v35637: u32 = (v35624 as u64 & v35636 as u64) as u32;
    let mut v35638: u32 = ((v35637 as u64) << 1 as u64)
        as u32;
    let mut v35639: u32 = (v35638 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v35640: u32 = (v35637 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v35641: u32 = (v35640 as u64).wrapping_sub(v35639 as u64)
        as u32;
    let mut v35642: u32 = (v35634 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v35643: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v35644: u32 = v35643 as u32;
    let mut v35645: u32 = (v35644 as u64
        & 31 as u64 as u64) as u32;
    let mut v35646: u32 = ((v35642 as u64) << v35645) as u32;
    let mut v35647: u32 = ((v35646 as u64) << 1 as u64)
        as u32;
    let mut v35648: u32 = (v35647 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v35649: u32 = (v35641 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v35650: u32 = (v35646 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v35651: u32 = (v35650 as u64).wrapping_sub(v35648 as u64)
        as u32;
    let mut v35652: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v35653: u32 = v35652 as u32;
    let mut v35654: u32 = (v35653 as u64
        & 31 as u64 as u64) as u32;
    let mut v35655: u32 = (v35649 as u64 >> v35654) as u32;
    let mut v35656: u32 = ((v35655 as u64) << 1 as u64)
        as u32;
    let mut v35657: u32 = (v35656 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v35658: u32 = (v35655 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v35659: u32 = (v35658 as u64).wrapping_sub(v35657 as u64)
        as u32;
    let mut v35660: u32 = (v35659 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v35661: u32 = (v35651 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v35662: u32 = (v35661 as u64 | v35660 as u64) as u32;
    let mut v35663: u32 = ((v35662 as u64) << 1 as u64)
        as u32;
    let mut v35664: u32 = (v35663 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v35665: u32 = (v35662 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v35666: u32 = (v35665 as u64).wrapping_sub(v35664 as u64)
        as u32;
    let mut v35667: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v35668: u64 = v35667 ^ (*s).v14059;
    let mut v35669: u32 = v35668 as u32;
    let mut v35670: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35671: u64 = v35625.wrapping_add(v35670);
    let mut v35672: u64 = profile_read((*s).ctx, v35671, 1 as u64);
    let mut v35673: u32 = (v35666 as u64 ^ v35669 as u64) as u32;
    let mut v35674: u32 = (v35673 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v35675: u64 = v35674 as u64;
    let mut v35676: u64 = v35672 << 2 as u64;
    let mut v35677: u64 = v35676 & 1020 as u64 as u64;
    let mut v35678: u64 = v35677.wrapping_add(v35670);
    profile_write((*s).ctx, v35678, 4 as u64, v35675);
    let mut v35680: u64 = (*s)
        .v14058
        .wrapping_add(300 as u64 as u64);
    let mut v35681: u64 = profile_read((*s).ctx, v35680, 4 as u64);
    let mut v35682: u64 = v35681 ^ (*s).v14157;
    let mut v35683: u32 = v35682 as u32;
    let mut v35684: u32 = (v35683 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v35685: u64 = v35684 as u64;
    let mut v35686: u64 = v35545
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v35686);
    let mut v35688: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v35689: u32 = (v35551 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v35690: u64 = v35625.wrapping_add(v35688);
    profile_write((*s).ctx, v35690, 4 as u64, v35685);
    let mut v35692: u64 = v35689 as i32 as u64;
    let mut v35693: u64 = v35692 << 2 as u64;
    let mut v35694: u64 = v35693.wrapping_add((*s).v61);
    let mut v35695: u64 = profile_read((*s).ctx, v35694, 4 as u64);
    let mut v35696: u64 = v35695
        & 4294967295 as u64 as u64;
    let mut v35697: u8 = ((v35696 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v35697 != 0 {
        return 162 as u32
    } else {
        (*s).v68 = 195874 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_162(mut s: *mut forward_state) -> u32 {
    let mut v35699: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v35700: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v35701: u32 = v35700 as u32;
    let mut v35702: u32 = (v35701 as u64
        & 142 as u64 as u64) as u32;
    let mut v35703: u32 = ((v35701 as u64) << 1 as u64)
        as u32;
    let mut v35704: u32 = (v35703 as u64
        & 24 as u64 as u64) as u32;
    let mut v35705: u32 = v35699 as u32;
    let mut v35706: u32 = (v35705 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v35707: u32 = (v35702 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v35708: u32 = (v35707 as u64).wrapping_sub(v35704 as u64)
        as u32;
    let mut v35709: u64 = v35706 as i32 as u64;
    let mut v35710: u32 = (v35708 as u64 >> 1 as u64)
        as u32;
    let mut v35711: u32 = (v35710 as u64
        & 127 as u64 as u64) as u32;
    let mut v35712: u32 = (v35711 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v35713: u32 = ((v35712 as u64) << 1 as u64)
        as u32;
    let mut v35714: u32 = (v35713 as u64
        & 96 as u64 as u64) as u32;
    let mut v35715: u32 = (v35712 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v35716: u32 = (v35715 as u64).wrapping_sub(v35714 as u64)
        as u32;
    let mut v35717: u32 = (v35716 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v35718: u32 = ((v35717 as u64) << 1 as u64)
        as u32;
    let mut v35719: u32 = (v35718 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v35720: u32 = (v35717 as u64).wrapping_sub(v35719 as u64)
        as u32;
    let mut v35721: u32 = (v35720 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v35722: u32 = (v35721 as u64
        ^ 428247267 as u64 as u64) as u32;
    let mut v35723: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v35724: u32 = v35723 as u32;
    let mut v35725: u32 = (v35722 as u64 & v35724 as u64) as u32;
    let mut v35726: u32 = ((v35725 as u64) << 1 as u64)
        as u32;
    let mut v35727: u32 = (v35726 as u64
        & 206 as u64 as u64) as u32;
    let mut v35728: u32 = (v35725 as u64).wrapping_sub(v35727 as u64)
        as u32;
    let mut v35729: u8 = v35728 as u8;
    let mut v35730: u8 = (v35729 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v35731: u8 = (v35730 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v35732: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v35733: u8 = v35732 as u8;
    let mut v35734: u8 = (v35733 as u64
        & 31 as u64 as u64) as u8;
    let mut v35735: u8 = (v35731 as u64 >> v35734 as i32)
        as u8;
    let mut v35736: u64 = v35709 << 3 as u64;
    let mut v35737: u64 = v35736.wrapping_add((*s).v84);
    let mut v35738: u64 = profile_read((*s).ctx, v35737, 8 as u64);
    let mut v35739: u8 = ((v35735 as u64) << 1 as u64)
        as u8;
    let mut v35740: u8 = v35721 as u8;
    let mut v35741: u8 = (v35740 as u64
        ^ 227 as u64 as u64) as u8;
    let mut v35742: u8 = (v35739 as u64
        & 20 as u64 as u64) as u8;
    let mut v35743: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v35744: u8 = v35743 as u8;
    let mut v35745: u8 = (v35744 as u64
        & 31 as u64 as u64) as u8;
    let mut v35746: u8 = ((v35741 as u64) << v35745 as i32)
        as u8;
    let mut v35747: u8 = ((v35746 as u64) << 1 as u64)
        as u8;
    let mut v35748: u8 = (v35747 as u64
        & 100 as u64 as u64) as u8;
    let mut v35749: u64 = v35738
        .wrapping_add(18446744072017982606 as u64 as u64);
    let mut v35750: u64 = profile_read((*s).ctx, v35749, 4 as u64);
    let mut v35751: u32 = v35750 as u32;
    let mut v35752: u32 = (v35751 as u64
        ^ 2885863485 as u64 as u64) as u32;
    let mut v35753: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v35754: u32 = v35753 as u32;
    let mut v35755: u32 = (v35752 as u64 & v35754 as u64) as u32;
    let mut v35756: u32 = ((v35755 as u64) << 1 as u64)
        as u32;
    let mut v35757: u32 = (v35756 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v35758: u32 = (v35755 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v35759: u32 = (v35758 as u64).wrapping_sub(v35757 as u64)
        as u32;
    let mut v35760: u8 = (v35735 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v35761: u8 = (v35760 as u64).wrapping_sub(v35742 as u64)
        as u8;
    let mut v35762: u8 = (v35746 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v35763: u8 = (v35762 as u64).wrapping_sub(v35748 as u64)
        as u8;
    let mut v35764: u32 = (v35759 as u64 >> 1 as u64)
        as u32;
    let mut v35765: u8 = (v35763 as u64 ^ v35761 as u64) as u8;
    let mut v35766: u8 = (v35765 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v35767: u8 = (v35766 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v35768: u32 = v35767 as u32;
    let mut v35769: u64 = v35767 as u64;
    let mut v35770: u32 = (v35768 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v35771: u32 = ((v35768 as u64) << 1 as u64)
        as u32;
    let mut v35772: u32 = (v35771 as u64
        & 500 as u64 as u64) as u32;
    let mut v35773: u32 = (v35770 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v35774: u32 = (v35773 as u64).wrapping_add(v35772 as u64)
        as u32;
    let mut v35775: u64 = v35774 as u64;
    let mut v35776: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35777: u32 = (v35764 as u64 ^ v35751 as u64) as u32;
    let mut v35778: u32 = (v35777 as u64
        ^ 2724496981 as u64 as u64) as u32;
    let mut v35779: u64 = v35769 << 2 as u64;
    let mut v35780: u64 = v35779.wrapping_add(v35776);
    profile_write((*s).ctx, v35780, 4 as u64, v35775);
    let mut v35782: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v35783: u32 = v35782 as u32;
    let mut v35784: u32 = (v35778 as u64 & v35783 as u64) as u32;
    let mut v35785: u32 = ((v35784 as u64) << 1 as u64)
        as u32;
    let mut v35786: u32 = (v35785 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v35787: u32 = (v35784 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v35788: u32 = (v35787 as u64).wrapping_sub(v35786 as u64)
        as u32;
    let mut v35789: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v35790: u32 = v35789 as u32;
    let mut v35791: u32 = (v35778 as u64 & v35790 as u64) as u32;
    let mut v35792: u32 = ((v35791 as u64) << 1 as u64)
        as u32;
    let mut v35793: u32 = (v35792 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v35794: u32 = (v35791 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v35795: u32 = (v35794 as u64).wrapping_sub(v35793 as u64)
        as u32;
    let mut v35796: u32 = (v35788 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v35797: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v35798: u32 = v35797 as u32;
    let mut v35799: u32 = (v35798 as u64
        & 31 as u64 as u64) as u32;
    let mut v35800: u32 = ((v35796 as u64) << v35799) as u32;
    let mut v35801: u32 = ((v35800 as u64) << 1 as u64)
        as u32;
    let mut v35802: u32 = (v35801 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v35803: u32 = (v35795 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v35804: u32 = (v35800 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v35805: u32 = (v35804 as u64).wrapping_sub(v35802 as u64)
        as u32;
    let mut v35806: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v35807: u32 = v35806 as u32;
    let mut v35808: u32 = (v35807 as u64
        & 31 as u64 as u64) as u32;
    let mut v35809: u32 = (v35803 as u64 >> v35808) as u32;
    let mut v35810: u32 = ((v35809 as u64) << 1 as u64)
        as u32;
    let mut v35811: u32 = (v35810 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v35812: u32 = (v35809 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v35813: u32 = (v35812 as u64).wrapping_sub(v35811 as u64)
        as u32;
    let mut v35814: u32 = (v35813 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v35815: u32 = (v35805 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v35816: u32 = (v35815 as u64 | v35814 as u64) as u32;
    let mut v35817: u32 = ((v35816 as u64) << 1 as u64)
        as u32;
    let mut v35818: u32 = (v35817 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v35819: u32 = (v35816 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v35820: u32 = (v35819 as u64).wrapping_sub(v35818 as u64)
        as u32;
    let mut v35821: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v35822: u64 = v35821 ^ (*s).v14059;
    let mut v35823: u32 = v35822 as u32;
    let mut v35824: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35825: u64 = v35779.wrapping_add(v35824);
    let mut v35826: u64 = profile_read((*s).ctx, v35825, 1 as u64);
    let mut v35827: u32 = (v35820 as u64 ^ v35823 as u64) as u32;
    let mut v35828: u32 = (v35827 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v35829: u64 = v35828 as u64;
    let mut v35830: u64 = v35826 << 2 as u64;
    let mut v35831: u64 = v35830 & 1020 as u64 as u64;
    let mut v35832: u64 = v35831.wrapping_add(v35824);
    profile_write((*s).ctx, v35832, 4 as u64, v35829);
    let mut v35834: u64 = (*s)
        .v14058
        .wrapping_add(288 as u64 as u64);
    let mut v35835: u64 = profile_read((*s).ctx, v35834, 4 as u64);
    let mut v35836: u64 = v35835 ^ (*s).v14157;
    let mut v35837: u32 = v35836 as u32;
    let mut v35838: u32 = (v35837 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v35839: u64 = v35838 as u64;
    let mut v35840: u64 = v35699
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v35840);
    let mut v35842: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v35843: u32 = (v35705 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v35844: u64 = v35779.wrapping_add(v35842);
    profile_write((*s).ctx, v35844, 4 as u64, v35839);
    let mut v35846: u64 = v35843 as i32 as u64;
    let mut v35847: u64 = v35846 << 2 as u64;
    let mut v35848: u64 = v35847.wrapping_add((*s).v61);
    let mut v35849: u64 = profile_read((*s).ctx, v35848, 4 as u64);
    let mut v35850: u64 = v35849
        & 4294967295 as u64 as u64;
    let mut v35851: u8 = ((v35850 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v35851 != 0 {
        return 163 as u32
    } else {
        (*s).v68 = 196026 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_163(mut s: *mut forward_state) -> u32 {
    let mut v35853: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v35854: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v35855: u32 = v35854 as u32;
    let mut v35856: u32 = (v35855 as u64
        & 143 as u64 as u64) as u32;
    let mut v35857: u32 = ((v35855 as u64) << 1 as u64)
        as u32;
    let mut v35858: u32 = (v35857 as u64
        & 26 as u64 as u64) as u32;
    let mut v35859: u32 = v35853 as u32;
    let mut v35860: u32 = (v35859 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v35861: u32 = (v35856 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v35862: u32 = (v35861 as u64).wrapping_sub(v35858 as u64)
        as u32;
    let mut v35863: u64 = v35860 as i32 as u64;
    let mut v35864: u32 = (v35862 as u64 >> 1 as u64)
        as u32;
    let mut v35865: u32 = (v35864 as u64
        & 127 as u64 as u64) as u32;
    let mut v35866: u32 = (v35865 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v35867: u32 = ((v35866 as u64) << 1 as u64)
        as u32;
    let mut v35868: u32 = (v35867 as u64
        & 96 as u64 as u64) as u32;
    let mut v35869: u32 = (v35866 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v35870: u32 = (v35869 as u64).wrapping_sub(v35868 as u64)
        as u32;
    let mut v35871: u32 = (v35870 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v35872: u32 = ((v35871 as u64) << 1 as u64)
        as u32;
    let mut v35873: u32 = (v35872 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v35874: u32 = (v35871 as u64).wrapping_sub(v35873 as u64)
        as u32;
    let mut v35875: u32 = (v35874 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v35876: u32 = (v35875 as u64
        ^ 428247266 as u64 as u64) as u32;
    let mut v35877: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v35878: u32 = v35877 as u32;
    let mut v35879: u32 = (v35876 as u64 & v35878 as u64) as u32;
    let mut v35880: u32 = ((v35879 as u64) << 1 as u64)
        as u32;
    let mut v35881: u32 = (v35880 as u64
        & 206 as u64 as u64) as u32;
    let mut v35882: u32 = (v35879 as u64).wrapping_sub(v35881 as u64)
        as u32;
    let mut v35883: u8 = v35882 as u8;
    let mut v35884: u8 = (v35883 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v35885: u8 = (v35884 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v35886: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v35887: u8 = v35886 as u8;
    let mut v35888: u8 = (v35887 as u64
        & 31 as u64 as u64) as u8;
    let mut v35889: u8 = (v35885 as u64 >> v35888 as i32)
        as u8;
    let mut v35890: u64 = v35863 << 3 as u64;
    let mut v35891: u64 = v35890.wrapping_add((*s).v84);
    let mut v35892: u64 = profile_read((*s).ctx, v35891, 8 as u64);
    let mut v35893: u8 = ((v35889 as u64) << 1 as u64)
        as u8;
    let mut v35894: u8 = v35875 as u8;
    let mut v35895: u8 = (v35894 as u64
        ^ 226 as u64 as u64) as u8;
    let mut v35896: u8 = (v35893 as u64
        & 20 as u64 as u64) as u8;
    let mut v35897: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v35898: u8 = v35897 as u8;
    let mut v35899: u8 = (v35898 as u64
        & 31 as u64 as u64) as u8;
    let mut v35900: u8 = ((v35895 as u64) << v35899 as i32)
        as u8;
    let mut v35901: u8 = ((v35900 as u64) << 1 as u64)
        as u8;
    let mut v35902: u8 = (v35901 as u64
        & 100 as u64 as u64) as u8;
    let mut v35903: u64 = v35892
        .wrapping_add(18446744072017982602 as u64 as u64);
    let mut v35904: u64 = profile_read((*s).ctx, v35903, 4 as u64);
    let mut v35905: u32 = v35904 as u32;
    let mut v35906: u32 = (v35905 as u64
        ^ 2885863484 as u64 as u64) as u32;
    let mut v35907: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v35908: u32 = v35907 as u32;
    let mut v35909: u32 = (v35906 as u64 & v35908 as u64) as u32;
    let mut v35910: u32 = ((v35909 as u64) << 1 as u64)
        as u32;
    let mut v35911: u32 = (v35910 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v35912: u32 = (v35909 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v35913: u32 = (v35912 as u64).wrapping_sub(v35911 as u64)
        as u32;
    let mut v35914: u8 = (v35889 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v35915: u8 = (v35914 as u64).wrapping_sub(v35896 as u64)
        as u8;
    let mut v35916: u8 = (v35900 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v35917: u8 = (v35916 as u64).wrapping_sub(v35902 as u64)
        as u8;
    let mut v35918: u32 = (v35913 as u64 >> 1 as u64)
        as u32;
    let mut v35919: u8 = (v35917 as u64 ^ v35915 as u64) as u8;
    let mut v35920: u8 = (v35919 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v35921: u8 = (v35920 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v35922: u32 = v35921 as u32;
    let mut v35923: u64 = v35921 as u64;
    let mut v35924: u32 = (v35922 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v35925: u32 = ((v35922 as u64) << 1 as u64)
        as u32;
    let mut v35926: u32 = (v35925 as u64
        & 500 as u64 as u64) as u32;
    let mut v35927: u32 = (v35924 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v35928: u32 = (v35927 as u64).wrapping_add(v35926 as u64)
        as u32;
    let mut v35929: u64 = v35928 as u64;
    let mut v35930: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35931: u32 = (v35918 as u64 ^ v35905 as u64) as u32;
    let mut v35932: u32 = (v35931 as u64
        ^ 2724496980 as u64 as u64) as u32;
    let mut v35933: u64 = v35923 << 2 as u64;
    let mut v35934: u64 = v35933.wrapping_add(v35930);
    profile_write((*s).ctx, v35934, 4 as u64, v35929);
    let mut v35936: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v35937: u32 = v35936 as u32;
    let mut v35938: u32 = (v35932 as u64 & v35937 as u64) as u32;
    let mut v35939: u32 = ((v35938 as u64) << 1 as u64)
        as u32;
    let mut v35940: u32 = (v35939 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v35941: u32 = (v35938 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v35942: u32 = (v35941 as u64).wrapping_sub(v35940 as u64)
        as u32;
    let mut v35943: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v35944: u32 = v35943 as u32;
    let mut v35945: u32 = (v35932 as u64 & v35944 as u64) as u32;
    let mut v35946: u32 = ((v35945 as u64) << 1 as u64)
        as u32;
    let mut v35947: u32 = (v35946 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v35948: u32 = (v35945 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v35949: u32 = (v35948 as u64).wrapping_sub(v35947 as u64)
        as u32;
    let mut v35950: u32 = (v35942 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v35951: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v35952: u32 = v35951 as u32;
    let mut v35953: u32 = (v35952 as u64
        & 31 as u64 as u64) as u32;
    let mut v35954: u32 = ((v35950 as u64) << v35953) as u32;
    let mut v35955: u32 = ((v35954 as u64) << 1 as u64)
        as u32;
    let mut v35956: u32 = (v35955 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v35957: u32 = (v35949 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v35958: u32 = (v35954 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v35959: u32 = (v35958 as u64).wrapping_sub(v35956 as u64)
        as u32;
    let mut v35960: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v35961: u32 = v35960 as u32;
    let mut v35962: u32 = (v35961 as u64
        & 31 as u64 as u64) as u32;
    let mut v35963: u32 = (v35957 as u64 >> v35962) as u32;
    let mut v35964: u32 = ((v35963 as u64) << 1 as u64)
        as u32;
    let mut v35965: u32 = (v35964 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v35966: u32 = (v35963 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v35967: u32 = (v35966 as u64).wrapping_sub(v35965 as u64)
        as u32;
    let mut v35968: u32 = (v35967 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v35969: u32 = (v35959 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v35970: u32 = (v35969 as u64 | v35968 as u64) as u32;
    let mut v35971: u32 = ((v35970 as u64) << 1 as u64)
        as u32;
    let mut v35972: u32 = (v35971 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v35973: u32 = (v35970 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v35974: u32 = (v35973 as u64).wrapping_sub(v35972 as u64)
        as u32;
    let mut v35975: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v35976: u64 = v35975 ^ (*s).v14059;
    let mut v35977: u32 = v35976 as u32;
    let mut v35978: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v35979: u64 = v35933.wrapping_add(v35978);
    let mut v35980: u64 = profile_read((*s).ctx, v35979, 1 as u64);
    let mut v35981: u32 = (v35974 as u64 ^ v35977 as u64) as u32;
    let mut v35982: u32 = (v35981 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v35983: u64 = v35982 as u64;
    let mut v35984: u64 = v35980 << 2 as u64;
    let mut v35985: u64 = v35984 & 1020 as u64 as u64;
    let mut v35986: u64 = v35985.wrapping_add(v35978);
    profile_write((*s).ctx, v35986, 4 as u64, v35983);
    let mut v35988: u64 = (*s)
        .v14058
        .wrapping_add(292 as u64 as u64);
    let mut v35989: u64 = profile_read((*s).ctx, v35988, 4 as u64);
    let mut v35990: u64 = v35989 ^ (*s).v14157;
    let mut v35991: u32 = v35990 as u32;
    let mut v35992: u32 = (v35991 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v35993: u64 = v35992 as u64;
    let mut v35994: u64 = v35853
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v35994);
    let mut v35996: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v35997: u32 = (v35859 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v35998: u64 = v35933.wrapping_add(v35996);
    profile_write((*s).ctx, v35998, 4 as u64, v35993);
    let mut v36000: u64 = v35997 as i32 as u64;
    let mut v36001: u64 = v36000 << 2 as u64;
    let mut v36002: u64 = v36001.wrapping_add((*s).v61);
    let mut v36003: u64 = profile_read((*s).ctx, v36002, 4 as u64);
    let mut v36004: u64 = v36003
        & 4294967295 as u64 as u64;
    let mut v36005: u8 = ((v36004 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v36005 != 0 {
        return 164 as u32
    } else {
        (*s).v68 = 196178 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_164(mut s: *mut forward_state) -> u32 {
    let mut v36007: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v36008: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v36009: u32 = v36008 as u32;
    let mut v36010: u32 = v36007 as u32;
    let mut v36011: u32 = (v36010 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v36012: u64 = v36011 as i32 as u64;
    let mut v36013: u32 = (v36009 as u64 >> 1 as u64)
        as u32;
    let mut v36014: u32 = (v36013 as u64
        & 72 as u64 as u64) as u32;
    let mut v36015: u32 = (v36014 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v36016: u32 = (v36015 as u64)
        .wrapping_add(139225072 as u64 as u64) as u32;
    let mut v36017: u32 = (v36016 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v36018: u32 = ((v36017 as u64) << 1 as u64)
        as u32;
    let mut v36019: u32 = (v36018 as u64
        & 1073744528 as u64 as u64) as u32;
    let mut v36020: u32 = (v36017 as u64).wrapping_sub(v36019 as u64)
        as u32;
    let mut v36021: u32 = (v36020 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v36022: u32 = (v36021 as u64
        ^ 428247293 as u64 as u64) as u32;
    let mut v36023: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v36024: u32 = v36023 as u32;
    let mut v36025: u32 = (v36022 as u64 & v36024 as u64) as u32;
    let mut v36026: u32 = ((v36025 as u64) << 1 as u64)
        as u32;
    let mut v36027: u32 = (v36026 as u64
        & 206 as u64 as u64) as u32;
    let mut v36028: u32 = (v36025 as u64).wrapping_sub(v36027 as u64)
        as u32;
    let mut v36029: u8 = v36028 as u8;
    let mut v36030: u8 = (v36029 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v36031: u8 = (v36030 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v36032: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v36033: u8 = v36032 as u8;
    let mut v36034: u8 = (v36033 as u64
        & 31 as u64 as u64) as u8;
    let mut v36035: u8 = (v36031 as u64 >> v36034 as i32)
        as u8;
    let mut v36036: u64 = v36012 << 3 as u64;
    let mut v36037: u64 = v36036.wrapping_add((*s).v84);
    let mut v36038: u64 = profile_read((*s).ctx, v36037, 8 as u64);
    let mut v36039: u8 = ((v36035 as u64) << 1 as u64)
        as u8;
    let mut v36040: u8 = v36021 as u8;
    let mut v36041: u8 = (v36040 as u64
        ^ 253 as u64 as u64) as u8;
    let mut v36042: u8 = (v36039 as u64
        & 20 as u64 as u64) as u8;
    let mut v36043: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v36044: u8 = v36043 as u8;
    let mut v36045: u8 = (v36044 as u64
        & 31 as u64 as u64) as u8;
    let mut v36046: u8 = ((v36041 as u64) << v36045 as i32)
        as u8;
    let mut v36047: u8 = ((v36046 as u64) << 1 as u64)
        as u8;
    let mut v36048: u8 = (v36047 as u64
        & 100 as u64 as u64) as u8;
    let mut v36049: u64 = v36038
        .wrapping_add(18446744072017982726 as u64 as u64);
    let mut v36050: u64 = profile_read((*s).ctx, v36049, 4 as u64);
    let mut v36051: u32 = v36050 as u32;
    let mut v36052: u32 = (v36051 as u64
        ^ 2885863459 as u64 as u64) as u32;
    let mut v36053: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v36054: u32 = v36053 as u32;
    let mut v36055: u32 = (v36052 as u64 & v36054 as u64) as u32;
    let mut v36056: u32 = ((v36055 as u64) << 1 as u64)
        as u32;
    let mut v36057: u32 = (v36056 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v36058: u32 = (v36055 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v36059: u32 = (v36058 as u64).wrapping_sub(v36057 as u64)
        as u32;
    let mut v36060: u8 = (v36035 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v36061: u8 = (v36060 as u64).wrapping_sub(v36042 as u64)
        as u8;
    let mut v36062: u8 = (v36046 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v36063: u8 = (v36062 as u64).wrapping_sub(v36048 as u64)
        as u8;
    let mut v36064: u32 = (v36059 as u64 >> 1 as u64)
        as u32;
    let mut v36065: u8 = (v36063 as u64 ^ v36061 as u64) as u8;
    let mut v36066: u8 = (v36065 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v36067: u8 = (v36066 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v36068: u32 = v36067 as u32;
    let mut v36069: u64 = v36067 as u64;
    let mut v36070: u32 = (v36068 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v36071: u32 = ((v36068 as u64) << 1 as u64)
        as u32;
    let mut v36072: u32 = (v36071 as u64
        & 500 as u64 as u64) as u32;
    let mut v36073: u32 = (v36070 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v36074: u32 = (v36073 as u64).wrapping_add(v36072 as u64)
        as u32;
    let mut v36075: u64 = v36074 as u64;
    let mut v36076: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36077: u32 = (v36064 as u64 ^ v36051 as u64) as u32;
    let mut v36078: u32 = (v36077 as u64
        ^ 2724496971 as u64 as u64) as u32;
    let mut v36079: u64 = v36069 << 2 as u64;
    let mut v36080: u64 = v36079.wrapping_add(v36076);
    profile_write((*s).ctx, v36080, 4 as u64, v36075);
    let mut v36082: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v36083: u32 = v36082 as u32;
    let mut v36084: u32 = (v36078 as u64 & v36083 as u64) as u32;
    let mut v36085: u32 = ((v36084 as u64) << 1 as u64)
        as u32;
    let mut v36086: u32 = (v36085 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v36087: u32 = (v36084 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v36088: u32 = (v36087 as u64).wrapping_sub(v36086 as u64)
        as u32;
    let mut v36089: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v36090: u32 = v36089 as u32;
    let mut v36091: u32 = (v36078 as u64 & v36090 as u64) as u32;
    let mut v36092: u32 = ((v36091 as u64) << 1 as u64)
        as u32;
    let mut v36093: u32 = (v36092 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v36094: u32 = (v36091 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v36095: u32 = (v36094 as u64).wrapping_sub(v36093 as u64)
        as u32;
    let mut v36096: u32 = (v36088 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v36097: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v36098: u32 = v36097 as u32;
    let mut v36099: u32 = (v36098 as u64
        & 31 as u64 as u64) as u32;
    let mut v36100: u32 = ((v36096 as u64) << v36099) as u32;
    let mut v36101: u32 = ((v36100 as u64) << 1 as u64)
        as u32;
    let mut v36102: u32 = (v36101 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v36103: u32 = (v36095 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v36104: u32 = (v36100 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v36105: u32 = (v36104 as u64).wrapping_sub(v36102 as u64)
        as u32;
    let mut v36106: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v36107: u32 = v36106 as u32;
    let mut v36108: u32 = (v36107 as u64
        & 31 as u64 as u64) as u32;
    let mut v36109: u32 = (v36103 as u64 >> v36108) as u32;
    let mut v36110: u32 = ((v36109 as u64) << 1 as u64)
        as u32;
    let mut v36111: u32 = (v36110 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v36112: u32 = (v36109 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v36113: u32 = (v36112 as u64).wrapping_sub(v36111 as u64)
        as u32;
    let mut v36114: u32 = (v36113 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v36115: u32 = (v36105 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v36116: u32 = (v36115 as u64 | v36114 as u64) as u32;
    let mut v36117: u32 = ((v36116 as u64) << 1 as u64)
        as u32;
    let mut v36118: u32 = (v36117 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v36119: u32 = (v36116 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v36120: u32 = (v36119 as u64).wrapping_sub(v36118 as u64)
        as u32;
    let mut v36121: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v36122: u64 = v36121 ^ (*s).v14059;
    let mut v36123: u32 = v36122 as u32;
    let mut v36124: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36125: u64 = v36079.wrapping_add(v36124);
    let mut v36126: u64 = profile_read((*s).ctx, v36125, 1 as u64);
    let mut v36127: u32 = (v36120 as u64 ^ v36123 as u64) as u32;
    let mut v36128: u32 = (v36127 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v36129: u64 = v36128 as u64;
    let mut v36130: u64 = v36126 << 2 as u64;
    let mut v36131: u64 = v36130 & 1020 as u64 as u64;
    let mut v36132: u64 = v36131.wrapping_add(v36124);
    profile_write((*s).ctx, v36132, 4 as u64, v36129);
    let mut v36134: u64 = (*s)
        .v14058
        .wrapping_add(344 as u64 as u64);
    let mut v36135: u64 = profile_read((*s).ctx, v36134, 4 as u64);
    let mut v36136: u64 = v36135 ^ (*s).v14157;
    let mut v36137: u32 = v36136 as u32;
    let mut v36138: u32 = (v36137 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v36139: u64 = v36138 as u64;
    let mut v36140: u64 = v36007
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v36140);
    let mut v36142: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v36143: u32 = (v36010 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v36144: u64 = v36079.wrapping_add(v36142);
    profile_write((*s).ctx, v36144, 4 as u64, v36139);
    let mut v36146: u64 = v36143 as i32 as u64;
    let mut v36147: u64 = v36146 << 2 as u64;
    let mut v36148: u64 = v36147.wrapping_add((*s).v61);
    let mut v36149: u64 = profile_read((*s).ctx, v36148, 4 as u64);
    let mut v36150: u64 = v36149
        & 4294967295 as u64 as u64;
    let mut v36151: u8 = ((v36150 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v36151 != 0 {
        return 165 as u32
    } else {
        (*s).v68 = 196330 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_165(mut s: *mut forward_state) -> u32 {
    let mut v36153: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v36154: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v36155: u32 = v36154 as u32;
    let mut v36156: u32 = (v36155 as u64
        & 145 as u64 as u64) as u32;
    let mut v36157: u32 = ((v36155 as u64) << 1 as u64)
        as u32;
    let mut v36158: u32 = (v36157 as u64
        & 2 as u64 as u64) as u32;
    let mut v36159: u32 = v36153 as u32;
    let mut v36160: u32 = (v36159 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v36161: u32 = (v36156 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v36162: u32 = (v36161 as u64).wrapping_sub(v36158 as u64)
        as u32;
    let mut v36163: u64 = v36160 as i32 as u64;
    let mut v36164: u32 = (v36162 as u64 >> 1 as u64)
        as u32;
    let mut v36165: u32 = (v36164 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v36166: u32 = ((v36165 as u64) << 1 as u64)
        as u32;
    let mut v36167: u32 = (v36166 as u64
        & 96 as u64 as u64) as u32;
    let mut v36168: u32 = (v36165 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v36169: u32 = (v36168 as u64).wrapping_sub(v36167 as u64)
        as u32;
    let mut v36170: u32 = (v36169 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v36171: u32 = ((v36170 as u64) << 1 as u64)
        as u32;
    let mut v36172: u32 = (v36171 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v36173: u32 = (v36170 as u64).wrapping_sub(v36172 as u64)
        as u32;
    let mut v36174: u32 = (v36173 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v36175: u32 = (v36174 as u64
        ^ 428247292 as u64 as u64) as u32;
    let mut v36176: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v36177: u32 = v36176 as u32;
    let mut v36178: u32 = (v36175 as u64 & v36177 as u64) as u32;
    let mut v36179: u32 = ((v36178 as u64) << 1 as u64)
        as u32;
    let mut v36180: u32 = (v36179 as u64
        & 206 as u64 as u64) as u32;
    let mut v36181: u32 = (v36178 as u64).wrapping_sub(v36180 as u64)
        as u32;
    let mut v36182: u8 = v36181 as u8;
    let mut v36183: u8 = (v36182 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v36184: u8 = (v36183 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v36185: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v36186: u8 = v36185 as u8;
    let mut v36187: u8 = (v36186 as u64
        & 31 as u64 as u64) as u8;
    let mut v36188: u8 = (v36184 as u64 >> v36187 as i32)
        as u8;
    let mut v36189: u64 = v36163 << 3 as u64;
    let mut v36190: u64 = v36189.wrapping_add((*s).v84);
    let mut v36191: u64 = profile_read((*s).ctx, v36190, 8 as u64);
    let mut v36192: u8 = ((v36188 as u64) << 1 as u64)
        as u8;
    let mut v36193: u8 = v36174 as u8;
    let mut v36194: u8 = (v36193 as u64
        ^ 252 as u64 as u64) as u8;
    let mut v36195: u8 = (v36192 as u64
        & 20 as u64 as u64) as u8;
    let mut v36196: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v36197: u8 = v36196 as u8;
    let mut v36198: u8 = (v36197 as u64
        & 31 as u64 as u64) as u8;
    let mut v36199: u8 = ((v36194 as u64) << v36198 as i32)
        as u8;
    let mut v36200: u8 = ((v36199 as u64) << 1 as u64)
        as u8;
    let mut v36201: u8 = (v36200 as u64
        & 100 as u64 as u64) as u8;
    let mut v36202: u64 = v36191
        .wrapping_add(18446744072017982722 as u64 as u64);
    let mut v36203: u64 = profile_read((*s).ctx, v36202, 4 as u64);
    let mut v36204: u32 = v36203 as u32;
    let mut v36205: u32 = (v36204 as u64
        ^ 2885863458 as u64 as u64) as u32;
    let mut v36206: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v36207: u32 = v36206 as u32;
    let mut v36208: u32 = (v36205 as u64 & v36207 as u64) as u32;
    let mut v36209: u32 = ((v36208 as u64) << 1 as u64)
        as u32;
    let mut v36210: u32 = (v36209 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v36211: u32 = (v36208 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v36212: u32 = (v36211 as u64).wrapping_sub(v36210 as u64)
        as u32;
    let mut v36213: u8 = (v36188 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v36214: u8 = (v36213 as u64).wrapping_sub(v36195 as u64)
        as u8;
    let mut v36215: u8 = (v36199 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v36216: u8 = (v36215 as u64).wrapping_sub(v36201 as u64)
        as u8;
    let mut v36217: u32 = (v36212 as u64 >> 1 as u64)
        as u32;
    let mut v36218: u8 = (v36216 as u64 ^ v36214 as u64) as u8;
    let mut v36219: u8 = (v36218 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v36220: u8 = (v36219 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v36221: u32 = v36220 as u32;
    let mut v36222: u64 = v36220 as u64;
    let mut v36223: u32 = (v36221 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v36224: u32 = ((v36221 as u64) << 1 as u64)
        as u32;
    let mut v36225: u32 = (v36224 as u64
        & 500 as u64 as u64) as u32;
    let mut v36226: u32 = (v36223 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v36227: u32 = (v36226 as u64).wrapping_add(v36225 as u64)
        as u32;
    let mut v36228: u64 = v36227 as u64;
    let mut v36229: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36230: u32 = (v36217 as u64 ^ v36204 as u64) as u32;
    let mut v36231: u32 = (v36230 as u64
        ^ 2724496970 as u64 as u64) as u32;
    let mut v36232: u64 = v36222 << 2 as u64;
    let mut v36233: u64 = v36232.wrapping_add(v36229);
    profile_write((*s).ctx, v36233, 4 as u64, v36228);
    let mut v36235: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v36236: u32 = v36235 as u32;
    let mut v36237: u32 = (v36231 as u64 & v36236 as u64) as u32;
    let mut v36238: u32 = ((v36237 as u64) << 1 as u64)
        as u32;
    let mut v36239: u32 = (v36238 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v36240: u32 = (v36237 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v36241: u32 = (v36240 as u64).wrapping_sub(v36239 as u64)
        as u32;
    let mut v36242: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v36243: u32 = v36242 as u32;
    let mut v36244: u32 = (v36231 as u64 & v36243 as u64) as u32;
    let mut v36245: u32 = ((v36244 as u64) << 1 as u64)
        as u32;
    let mut v36246: u32 = (v36245 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v36247: u32 = (v36244 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v36248: u32 = (v36247 as u64).wrapping_sub(v36246 as u64)
        as u32;
    let mut v36249: u32 = (v36241 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v36250: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v36251: u32 = v36250 as u32;
    let mut v36252: u32 = (v36251 as u64
        & 31 as u64 as u64) as u32;
    let mut v36253: u32 = ((v36249 as u64) << v36252) as u32;
    let mut v36254: u32 = ((v36253 as u64) << 1 as u64)
        as u32;
    let mut v36255: u32 = (v36254 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v36256: u32 = (v36248 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v36257: u32 = (v36253 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v36258: u32 = (v36257 as u64).wrapping_sub(v36255 as u64)
        as u32;
    let mut v36259: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v36260: u32 = v36259 as u32;
    let mut v36261: u32 = (v36260 as u64
        & 31 as u64 as u64) as u32;
    let mut v36262: u32 = (v36256 as u64 >> v36261) as u32;
    let mut v36263: u32 = ((v36262 as u64) << 1 as u64)
        as u32;
    let mut v36264: u32 = (v36263 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v36265: u32 = (v36262 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v36266: u32 = (v36265 as u64).wrapping_sub(v36264 as u64)
        as u32;
    let mut v36267: u32 = (v36266 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v36268: u32 = (v36258 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v36269: u32 = (v36268 as u64 | v36267 as u64) as u32;
    let mut v36270: u32 = ((v36269 as u64) << 1 as u64)
        as u32;
    let mut v36271: u32 = (v36270 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v36272: u32 = (v36269 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v36273: u32 = (v36272 as u64).wrapping_sub(v36271 as u64)
        as u32;
    let mut v36274: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v36275: u64 = v36274 ^ (*s).v14059;
    let mut v36276: u32 = v36275 as u32;
    let mut v36277: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36278: u64 = v36232.wrapping_add(v36277);
    let mut v36279: u64 = profile_read((*s).ctx, v36278, 1 as u64);
    let mut v36280: u32 = (v36273 as u64 ^ v36276 as u64) as u32;
    let mut v36281: u32 = (v36280 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v36282: u64 = v36281 as u64;
    let mut v36283: u64 = v36279 << 2 as u64;
    let mut v36284: u64 = v36283 & 1020 as u64 as u64;
    let mut v36285: u64 = v36284.wrapping_add(v36277);
    profile_write((*s).ctx, v36285, 4 as u64, v36282);
    let mut v36287: u64 = (*s)
        .v14058
        .wrapping_add(348 as u64 as u64);
    let mut v36288: u64 = profile_read((*s).ctx, v36287, 4 as u64);
    let mut v36289: u64 = v36288 ^ (*s).v14157;
    let mut v36290: u32 = v36289 as u32;
    let mut v36291: u32 = (v36290 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v36292: u64 = v36291 as u64;
    let mut v36293: u64 = v36153
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v36293);
    let mut v36295: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v36296: u32 = (v36159 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v36297: u64 = v36232.wrapping_add(v36295);
    profile_write((*s).ctx, v36297, 4 as u64, v36292);
    let mut v36299: u64 = v36296 as i32 as u64;
    let mut v36300: u64 = v36299 << 2 as u64;
    let mut v36301: u64 = v36300.wrapping_add((*s).v61);
    let mut v36302: u64 = profile_read((*s).ctx, v36301, 4 as u64);
    let mut v36303: u64 = v36302
        & 4294967295 as u64 as u64;
    let mut v36304: u8 = ((v36303 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v36304 != 0 {
        return 166 as u32
    } else {
        (*s).v68 = 196482 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_166(mut s: *mut forward_state) -> u32 {
    let mut v36306: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v36307: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v36308: u32 = v36307 as u32;
    let mut v36309: u32 = v36306 as u32;
    let mut v36310: u32 = (v36309 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v36311: u64 = v36310 as i32 as u64;
    let mut v36312: u32 = (v36308 as u64 >> 1 as u64)
        as u32;
    let mut v36313: u32 = (v36312 as u64
        & 73 as u64 as u64) as u32;
    let mut v36314: u32 = (v36313 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v36315: u32 = (v36314 as u64)
        .wrapping_add(139225072 as u64 as u64) as u32;
    let mut v36316: u32 = (v36315 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v36317: u32 = ((v36316 as u64) << 1 as u64)
        as u32;
    let mut v36318: u32 = (v36317 as u64
        & 1073744528 as u64 as u64) as u32;
    let mut v36319: u32 = (v36316 as u64).wrapping_sub(v36318 as u64)
        as u32;
    let mut v36320: u32 = (v36319 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v36321: u32 = (v36320 as u64
        ^ 428247295 as u64 as u64) as u32;
    let mut v36322: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v36323: u32 = v36322 as u32;
    let mut v36324: u32 = (v36321 as u64 & v36323 as u64) as u32;
    let mut v36325: u32 = ((v36324 as u64) << 1 as u64)
        as u32;
    let mut v36326: u32 = (v36325 as u64
        & 206 as u64 as u64) as u32;
    let mut v36327: u32 = (v36324 as u64).wrapping_sub(v36326 as u64)
        as u32;
    let mut v36328: u8 = v36327 as u8;
    let mut v36329: u8 = (v36328 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v36330: u8 = (v36329 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v36331: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v36332: u8 = v36331 as u8;
    let mut v36333: u8 = (v36332 as u64
        & 31 as u64 as u64) as u8;
    let mut v36334: u8 = (v36330 as u64 >> v36333 as i32)
        as u8;
    let mut v36335: u64 = v36311 << 3 as u64;
    let mut v36336: u64 = v36335.wrapping_add((*s).v84);
    let mut v36337: u64 = profile_read((*s).ctx, v36336, 8 as u64);
    let mut v36338: u8 = ((v36334 as u64) << 1 as u64)
        as u8;
    let mut v36339: u8 = v36320 as u8;
    let mut v36340: u8 = (v36339 as u64
        ^ 255 as u64 as u64) as u8;
    let mut v36341: u8 = (v36338 as u64
        & 20 as u64 as u64) as u8;
    let mut v36342: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v36343: u8 = v36342 as u8;
    let mut v36344: u8 = (v36343 as u64
        & 31 as u64 as u64) as u8;
    let mut v36345: u8 = ((v36340 as u64) << v36344 as i32)
        as u8;
    let mut v36346: u8 = ((v36345 as u64) << 1 as u64)
        as u8;
    let mut v36347: u8 = (v36346 as u64
        & 100 as u64 as u64) as u8;
    let mut v36348: u64 = v36337
        .wrapping_add(18446744072017982718 as u64 as u64);
    let mut v36349: u64 = profile_read((*s).ctx, v36348, 4 as u64);
    let mut v36350: u32 = v36349 as u32;
    let mut v36351: u32 = (v36350 as u64
        ^ 2885863457 as u64 as u64) as u32;
    let mut v36352: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v36353: u32 = v36352 as u32;
    let mut v36354: u32 = (v36351 as u64 & v36353 as u64) as u32;
    let mut v36355: u32 = ((v36354 as u64) << 1 as u64)
        as u32;
    let mut v36356: u32 = (v36355 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v36357: u32 = (v36354 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v36358: u32 = (v36357 as u64).wrapping_sub(v36356 as u64)
        as u32;
    let mut v36359: u8 = (v36334 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v36360: u8 = (v36359 as u64).wrapping_sub(v36341 as u64)
        as u8;
    let mut v36361: u8 = (v36345 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v36362: u8 = (v36361 as u64).wrapping_sub(v36347 as u64)
        as u8;
    let mut v36363: u32 = (v36358 as u64 >> 1 as u64)
        as u32;
    let mut v36364: u8 = (v36362 as u64 ^ v36360 as u64) as u8;
    let mut v36365: u8 = (v36364 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v36366: u8 = (v36365 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v36367: u32 = v36366 as u32;
    let mut v36368: u64 = v36366 as u64;
    let mut v36369: u32 = (v36367 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v36370: u32 = ((v36367 as u64) << 1 as u64)
        as u32;
    let mut v36371: u32 = (v36370 as u64
        & 500 as u64 as u64) as u32;
    let mut v36372: u32 = (v36369 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v36373: u32 = (v36372 as u64).wrapping_add(v36371 as u64)
        as u32;
    let mut v36374: u64 = v36373 as u64;
    let mut v36375: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36376: u32 = (v36363 as u64 ^ v36350 as u64) as u32;
    let mut v36377: u32 = (v36376 as u64
        ^ 2724496969 as u64 as u64) as u32;
    let mut v36378: u64 = v36368 << 2 as u64;
    let mut v36379: u64 = v36378.wrapping_add(v36375);
    profile_write((*s).ctx, v36379, 4 as u64, v36374);
    let mut v36381: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v36382: u32 = v36381 as u32;
    let mut v36383: u32 = (v36377 as u64 & v36382 as u64) as u32;
    let mut v36384: u32 = ((v36383 as u64) << 1 as u64)
        as u32;
    let mut v36385: u32 = (v36384 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v36386: u32 = (v36383 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v36387: u32 = (v36386 as u64).wrapping_sub(v36385 as u64)
        as u32;
    let mut v36388: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v36389: u32 = v36388 as u32;
    let mut v36390: u32 = (v36377 as u64 & v36389 as u64) as u32;
    let mut v36391: u32 = ((v36390 as u64) << 1 as u64)
        as u32;
    let mut v36392: u32 = (v36391 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v36393: u32 = (v36390 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v36394: u32 = (v36393 as u64).wrapping_sub(v36392 as u64)
        as u32;
    let mut v36395: u32 = (v36387 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v36396: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v36397: u32 = v36396 as u32;
    let mut v36398: u32 = (v36397 as u64
        & 31 as u64 as u64) as u32;
    let mut v36399: u32 = ((v36395 as u64) << v36398) as u32;
    let mut v36400: u32 = ((v36399 as u64) << 1 as u64)
        as u32;
    let mut v36401: u32 = (v36400 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v36402: u32 = (v36394 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v36403: u32 = (v36399 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v36404: u32 = (v36403 as u64).wrapping_sub(v36401 as u64)
        as u32;
    let mut v36405: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v36406: u32 = v36405 as u32;
    let mut v36407: u32 = (v36406 as u64
        & 31 as u64 as u64) as u32;
    let mut v36408: u32 = (v36402 as u64 >> v36407) as u32;
    let mut v36409: u32 = ((v36408 as u64) << 1 as u64)
        as u32;
    let mut v36410: u32 = (v36409 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v36411: u32 = (v36408 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v36412: u32 = (v36411 as u64).wrapping_sub(v36410 as u64)
        as u32;
    let mut v36413: u32 = (v36412 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v36414: u32 = (v36404 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v36415: u32 = (v36414 as u64 | v36413 as u64) as u32;
    let mut v36416: u32 = ((v36415 as u64) << 1 as u64)
        as u32;
    let mut v36417: u32 = (v36416 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v36418: u32 = (v36415 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v36419: u32 = (v36418 as u64).wrapping_sub(v36417 as u64)
        as u32;
    let mut v36420: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v36421: u64 = v36420 ^ (*s).v14059;
    let mut v36422: u32 = v36421 as u32;
    let mut v36423: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36424: u64 = v36378.wrapping_add(v36423);
    let mut v36425: u64 = profile_read((*s).ctx, v36424, 1 as u64);
    let mut v36426: u32 = (v36419 as u64 ^ v36422 as u64) as u32;
    let mut v36427: u32 = (v36426 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v36428: u64 = v36427 as u64;
    let mut v36429: u64 = v36425 << 2 as u64;
    let mut v36430: u64 = v36429 & 1020 as u64 as u64;
    let mut v36431: u64 = v36430.wrapping_add(v36423);
    profile_write((*s).ctx, v36431, 4 as u64, v36428);
    let mut v36433: u64 = (*s)
        .v14058
        .wrapping_add(336 as u64 as u64);
    let mut v36434: u64 = profile_read((*s).ctx, v36433, 4 as u64);
    let mut v36435: u64 = v36434 ^ (*s).v14157;
    let mut v36436: u32 = v36435 as u32;
    let mut v36437: u32 = (v36436 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v36438: u64 = v36437 as u64;
    let mut v36439: u64 = v36306
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v36439);
    let mut v36441: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v36442: u32 = (v36309 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v36443: u64 = v36378.wrapping_add(v36441);
    profile_write((*s).ctx, v36443, 4 as u64, v36438);
    let mut v36445: u64 = v36442 as i32 as u64;
    let mut v36446: u64 = v36445 << 2 as u64;
    let mut v36447: u64 = v36446.wrapping_add((*s).v61);
    let mut v36448: u64 = profile_read((*s).ctx, v36447, 4 as u64);
    let mut v36449: u64 = v36448
        & 4294967295 as u64 as u64;
    let mut v36450: u8 = ((v36449 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v36450 != 0 {
        return 167 as u32
    } else {
        (*s).v68 = 196634 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_167(mut s: *mut forward_state) -> u32 {
    let mut v36452: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v36453: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v36454: u32 = v36453 as u32;
    let mut v36455: u32 = (v36454 as u64
        & 147 as u64 as u64) as u32;
    let mut v36456: u32 = ((v36454 as u64) << 1 as u64)
        as u32;
    let mut v36457: u32 = (v36456 as u64
        & 2 as u64 as u64) as u32;
    let mut v36458: u32 = v36452 as u32;
    let mut v36459: u32 = (v36458 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v36460: u32 = (v36455 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v36461: u32 = (v36460 as u64).wrapping_sub(v36457 as u64)
        as u32;
    let mut v36462: u64 = v36459 as i32 as u64;
    let mut v36463: u32 = (v36461 as u64 >> 1 as u64)
        as u32;
    let mut v36464: u32 = (v36463 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v36465: u32 = ((v36464 as u64) << 1 as u64)
        as u32;
    let mut v36466: u32 = (v36465 as u64
        & 96 as u64 as u64) as u32;
    let mut v36467: u32 = (v36464 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v36468: u32 = (v36467 as u64).wrapping_sub(v36466 as u64)
        as u32;
    let mut v36469: u32 = (v36468 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v36470: u32 = ((v36469 as u64) << 1 as u64)
        as u32;
    let mut v36471: u32 = (v36470 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v36472: u32 = (v36469 as u64).wrapping_sub(v36471 as u64)
        as u32;
    let mut v36473: u32 = (v36472 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v36474: u32 = (v36473 as u64
        ^ 428247294 as u64 as u64) as u32;
    let mut v36475: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v36476: u32 = v36475 as u32;
    let mut v36477: u32 = (v36474 as u64 & v36476 as u64) as u32;
    let mut v36478: u32 = ((v36477 as u64) << 1 as u64)
        as u32;
    let mut v36479: u32 = (v36478 as u64
        & 206 as u64 as u64) as u32;
    let mut v36480: u32 = (v36477 as u64).wrapping_sub(v36479 as u64)
        as u32;
    let mut v36481: u8 = v36480 as u8;
    let mut v36482: u8 = (v36481 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v36483: u8 = (v36482 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v36484: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v36485: u8 = v36484 as u8;
    let mut v36486: u8 = (v36485 as u64
        & 31 as u64 as u64) as u8;
    let mut v36487: u8 = (v36483 as u64 >> v36486 as i32)
        as u8;
    let mut v36488: u64 = v36462 << 3 as u64;
    let mut v36489: u64 = v36488.wrapping_add((*s).v84);
    let mut v36490: u64 = profile_read((*s).ctx, v36489, 8 as u64);
    let mut v36491: u8 = ((v36487 as u64) << 1 as u64)
        as u8;
    let mut v36492: u8 = v36473 as u8;
    let mut v36493: u8 = (v36492 as u64
        ^ 254 as u64 as u64) as u8;
    let mut v36494: u8 = (v36491 as u64
        & 20 as u64 as u64) as u8;
    let mut v36495: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v36496: u8 = v36495 as u8;
    let mut v36497: u8 = (v36496 as u64
        & 31 as u64 as u64) as u8;
    let mut v36498: u8 = ((v36493 as u64) << v36497 as i32)
        as u8;
    let mut v36499: u8 = ((v36498 as u64) << 1 as u64)
        as u8;
    let mut v36500: u8 = (v36499 as u64
        & 100 as u64 as u64) as u8;
    let mut v36501: u64 = v36490
        .wrapping_add(18446744072017982714 as u64 as u64);
    let mut v36502: u64 = profile_read((*s).ctx, v36501, 4 as u64);
    let mut v36503: u32 = v36502 as u32;
    let mut v36504: u32 = (v36503 as u64
        ^ 2885863456 as u64 as u64) as u32;
    let mut v36505: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v36506: u32 = v36505 as u32;
    let mut v36507: u32 = (v36504 as u64 & v36506 as u64) as u32;
    let mut v36508: u32 = ((v36507 as u64) << 1 as u64)
        as u32;
    let mut v36509: u32 = (v36508 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v36510: u32 = (v36507 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v36511: u32 = (v36510 as u64).wrapping_sub(v36509 as u64)
        as u32;
    let mut v36512: u8 = (v36487 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v36513: u8 = (v36512 as u64).wrapping_sub(v36494 as u64)
        as u8;
    let mut v36514: u8 = (v36498 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v36515: u8 = (v36514 as u64).wrapping_sub(v36500 as u64)
        as u8;
    let mut v36516: u32 = (v36511 as u64 >> 1 as u64)
        as u32;
    let mut v36517: u8 = (v36515 as u64 ^ v36513 as u64) as u8;
    let mut v36518: u8 = (v36517 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v36519: u8 = (v36518 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v36520: u32 = v36519 as u32;
    let mut v36521: u64 = v36519 as u64;
    let mut v36522: u32 = (v36520 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v36523: u32 = ((v36520 as u64) << 1 as u64)
        as u32;
    let mut v36524: u32 = (v36523 as u64
        & 500 as u64 as u64) as u32;
    let mut v36525: u32 = (v36522 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v36526: u32 = (v36525 as u64).wrapping_add(v36524 as u64)
        as u32;
    let mut v36527: u64 = v36526 as u64;
    let mut v36528: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36529: u32 = (v36516 as u64 ^ v36503 as u64) as u32;
    let mut v36530: u32 = (v36529 as u64
        ^ 2724496968 as u64 as u64) as u32;
    let mut v36531: u64 = v36521 << 2 as u64;
    let mut v36532: u64 = v36531.wrapping_add(v36528);
    profile_write((*s).ctx, v36532, 4 as u64, v36527);
    let mut v36534: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v36535: u32 = v36534 as u32;
    let mut v36536: u32 = (v36530 as u64 & v36535 as u64) as u32;
    let mut v36537: u32 = ((v36536 as u64) << 1 as u64)
        as u32;
    let mut v36538: u32 = (v36537 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v36539: u32 = (v36536 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v36540: u32 = (v36539 as u64).wrapping_sub(v36538 as u64)
        as u32;
    let mut v36541: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v36542: u32 = v36541 as u32;
    let mut v36543: u32 = (v36530 as u64 & v36542 as u64) as u32;
    let mut v36544: u32 = ((v36543 as u64) << 1 as u64)
        as u32;
    let mut v36545: u32 = (v36544 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v36546: u32 = (v36543 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v36547: u32 = (v36546 as u64).wrapping_sub(v36545 as u64)
        as u32;
    let mut v36548: u32 = (v36540 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v36549: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v36550: u32 = v36549 as u32;
    let mut v36551: u32 = (v36550 as u64
        & 31 as u64 as u64) as u32;
    let mut v36552: u32 = ((v36548 as u64) << v36551) as u32;
    let mut v36553: u32 = ((v36552 as u64) << 1 as u64)
        as u32;
    let mut v36554: u32 = (v36553 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v36555: u32 = (v36547 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v36556: u32 = (v36552 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v36557: u32 = (v36556 as u64).wrapping_sub(v36554 as u64)
        as u32;
    let mut v36558: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v36559: u32 = v36558 as u32;
    let mut v36560: u32 = (v36559 as u64
        & 31 as u64 as u64) as u32;
    let mut v36561: u32 = (v36555 as u64 >> v36560) as u32;
    let mut v36562: u32 = ((v36561 as u64) << 1 as u64)
        as u32;
    let mut v36563: u32 = (v36562 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v36564: u32 = (v36561 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v36565: u32 = (v36564 as u64).wrapping_sub(v36563 as u64)
        as u32;
    let mut v36566: u32 = (v36565 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v36567: u32 = (v36557 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v36568: u32 = (v36567 as u64 | v36566 as u64) as u32;
    let mut v36569: u32 = ((v36568 as u64) << 1 as u64)
        as u32;
    let mut v36570: u32 = (v36569 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v36571: u32 = (v36568 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v36572: u32 = (v36571 as u64).wrapping_sub(v36570 as u64)
        as u32;
    let mut v36573: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v36574: u64 = v36573 ^ (*s).v14059;
    let mut v36575: u32 = v36574 as u32;
    let mut v36576: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36577: u64 = v36531.wrapping_add(v36576);
    let mut v36578: u64 = profile_read((*s).ctx, v36577, 1 as u64);
    let mut v36579: u32 = (v36572 as u64 ^ v36575 as u64) as u32;
    let mut v36580: u32 = (v36579 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v36581: u64 = v36580 as u64;
    let mut v36582: u64 = v36578 << 2 as u64;
    let mut v36583: u64 = v36582 & 1020 as u64 as u64;
    let mut v36584: u64 = v36583.wrapping_add(v36576);
    profile_write((*s).ctx, v36584, 4 as u64, v36581);
    let mut v36586: u64 = (*s)
        .v14058
        .wrapping_add(340 as u64 as u64);
    let mut v36587: u64 = profile_read((*s).ctx, v36586, 4 as u64);
    let mut v36588: u64 = v36587 ^ (*s).v14157;
    let mut v36589: u32 = v36588 as u32;
    let mut v36590: u32 = (v36589 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v36591: u64 = v36590 as u64;
    let mut v36592: u64 = v36452
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v36592);
    let mut v36594: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v36595: u32 = (v36458 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v36596: u64 = v36531.wrapping_add(v36594);
    profile_write((*s).ctx, v36596, 4 as u64, v36591);
    let mut v36598: u64 = v36595 as i32 as u64;
    let mut v36599: u64 = v36598 << 2 as u64;
    let mut v36600: u64 = v36599.wrapping_add((*s).v61);
    let mut v36601: u64 = profile_read((*s).ctx, v36600, 4 as u64);
    let mut v36602: u64 = v36601
        & 4294967295 as u64 as u64;
    let mut v36603: u8 = ((v36602 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v36603 != 0 {
        return 168 as u32
    } else {
        (*s).v68 = 196786 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_168(mut s: *mut forward_state) -> u32 {
    let mut v36605: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v36606: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v36607: u32 = v36606 as u32;
    let mut v36608: u32 = (v36607 as u64
        & 148 as u64 as u64) as u32;
    let mut v36609: u32 = ((v36607 as u64) << 1 as u64)
        as u32;
    let mut v36610: u32 = (v36609 as u64
        & 8 as u64 as u64) as u32;
    let mut v36611: u32 = v36605 as u32;
    let mut v36612: u32 = (v36611 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v36613: u32 = (v36608 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v36614: u32 = (v36613 as u64).wrapping_sub(v36610 as u64)
        as u32;
    let mut v36615: u64 = v36612 as i32 as u64;
    let mut v36616: u32 = (v36614 as u64 >> 1 as u64)
        as u32;
    let mut v36617: u32 = (v36616 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v36618: u32 = ((v36617 as u64) << 1 as u64)
        as u32;
    let mut v36619: u32 = (v36618 as u64
        & 96 as u64 as u64) as u32;
    let mut v36620: u32 = (v36617 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v36621: u32 = (v36620 as u64).wrapping_sub(v36619 as u64)
        as u32;
    let mut v36622: u32 = (v36621 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v36623: u32 = ((v36622 as u64) << 1 as u64)
        as u32;
    let mut v36624: u32 = (v36623 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v36625: u32 = (v36622 as u64).wrapping_sub(v36624 as u64)
        as u32;
    let mut v36626: u32 = (v36625 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v36627: u32 = (v36626 as u64
        ^ 428247289 as u64 as u64) as u32;
    let mut v36628: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v36629: u32 = v36628 as u32;
    let mut v36630: u32 = (v36627 as u64 & v36629 as u64) as u32;
    let mut v36631: u32 = ((v36630 as u64) << 1 as u64)
        as u32;
    let mut v36632: u32 = (v36631 as u64
        & 206 as u64 as u64) as u32;
    let mut v36633: u32 = (v36630 as u64).wrapping_sub(v36632 as u64)
        as u32;
    let mut v36634: u8 = v36633 as u8;
    let mut v36635: u8 = (v36634 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v36636: u8 = (v36635 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v36637: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v36638: u8 = v36637 as u8;
    let mut v36639: u8 = (v36638 as u64
        & 31 as u64 as u64) as u8;
    let mut v36640: u8 = (v36636 as u64 >> v36639 as i32)
        as u8;
    let mut v36641: u64 = v36615 << 3 as u64;
    let mut v36642: u64 = v36641.wrapping_add((*s).v84);
    let mut v36643: u64 = profile_read((*s).ctx, v36642, 8 as u64);
    let mut v36644: u8 = ((v36640 as u64) << 1 as u64)
        as u8;
    let mut v36645: u8 = v36626 as u8;
    let mut v36646: u8 = (v36645 as u64
        ^ 249 as u64 as u64) as u8;
    let mut v36647: u8 = (v36644 as u64
        & 20 as u64 as u64) as u8;
    let mut v36648: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v36649: u8 = v36648 as u8;
    let mut v36650: u8 = (v36649 as u64
        & 31 as u64 as u64) as u8;
    let mut v36651: u8 = ((v36646 as u64) << v36650 as i32)
        as u8;
    let mut v36652: u8 = ((v36651 as u64) << 1 as u64)
        as u8;
    let mut v36653: u8 = (v36652 as u64
        & 100 as u64 as u64) as u8;
    let mut v36654: u64 = v36643
        .wrapping_add(18446744072017982710 as u64 as u64);
    let mut v36655: u64 = profile_read((*s).ctx, v36654, 4 as u64);
    let mut v36656: u32 = v36655 as u32;
    let mut v36657: u32 = (v36656 as u64
        ^ 2885863463 as u64 as u64) as u32;
    let mut v36658: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v36659: u32 = v36658 as u32;
    let mut v36660: u32 = (v36657 as u64 & v36659 as u64) as u32;
    let mut v36661: u32 = ((v36660 as u64) << 1 as u64)
        as u32;
    let mut v36662: u32 = (v36661 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v36663: u32 = (v36660 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v36664: u32 = (v36663 as u64).wrapping_sub(v36662 as u64)
        as u32;
    let mut v36665: u8 = (v36640 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v36666: u8 = (v36665 as u64).wrapping_sub(v36647 as u64)
        as u8;
    let mut v36667: u8 = (v36651 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v36668: u8 = (v36667 as u64).wrapping_sub(v36653 as u64)
        as u8;
    let mut v36669: u32 = (v36664 as u64 >> 1 as u64)
        as u32;
    let mut v36670: u8 = (v36668 as u64 ^ v36666 as u64) as u8;
    let mut v36671: u8 = (v36670 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v36672: u8 = (v36671 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v36673: u32 = v36672 as u32;
    let mut v36674: u64 = v36672 as u64;
    let mut v36675: u32 = (v36673 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v36676: u32 = ((v36673 as u64) << 1 as u64)
        as u32;
    let mut v36677: u32 = (v36676 as u64
        & 500 as u64 as u64) as u32;
    let mut v36678: u32 = (v36675 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v36679: u32 = (v36678 as u64).wrapping_add(v36677 as u64)
        as u32;
    let mut v36680: u64 = v36679 as u64;
    let mut v36681: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36682: u32 = (v36669 as u64 ^ v36656 as u64) as u32;
    let mut v36683: u32 = (v36682 as u64
        ^ 2724496975 as u64 as u64) as u32;
    let mut v36684: u64 = v36674 << 2 as u64;
    let mut v36685: u64 = v36684.wrapping_add(v36681);
    profile_write((*s).ctx, v36685, 4 as u64, v36680);
    let mut v36687: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v36688: u32 = v36687 as u32;
    let mut v36689: u32 = (v36683 as u64 & v36688 as u64) as u32;
    let mut v36690: u32 = ((v36689 as u64) << 1 as u64)
        as u32;
    let mut v36691: u32 = (v36690 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v36692: u32 = (v36689 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v36693: u32 = (v36692 as u64).wrapping_sub(v36691 as u64)
        as u32;
    let mut v36694: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v36695: u32 = v36694 as u32;
    let mut v36696: u32 = (v36683 as u64 & v36695 as u64) as u32;
    let mut v36697: u32 = ((v36696 as u64) << 1 as u64)
        as u32;
    let mut v36698: u32 = (v36697 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v36699: u32 = (v36696 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v36700: u32 = (v36699 as u64).wrapping_sub(v36698 as u64)
        as u32;
    let mut v36701: u32 = (v36693 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v36702: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v36703: u32 = v36702 as u32;
    let mut v36704: u32 = (v36703 as u64
        & 31 as u64 as u64) as u32;
    let mut v36705: u32 = ((v36701 as u64) << v36704) as u32;
    let mut v36706: u32 = ((v36705 as u64) << 1 as u64)
        as u32;
    let mut v36707: u32 = (v36706 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v36708: u32 = (v36700 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v36709: u32 = (v36705 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v36710: u32 = (v36709 as u64).wrapping_sub(v36707 as u64)
        as u32;
    let mut v36711: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v36712: u32 = v36711 as u32;
    let mut v36713: u32 = (v36712 as u64
        & 31 as u64 as u64) as u32;
    let mut v36714: u32 = (v36708 as u64 >> v36713) as u32;
    let mut v36715: u32 = ((v36714 as u64) << 1 as u64)
        as u32;
    let mut v36716: u32 = (v36715 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v36717: u32 = (v36714 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v36718: u32 = (v36717 as u64).wrapping_sub(v36716 as u64)
        as u32;
    let mut v36719: u32 = (v36718 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v36720: u32 = (v36710 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v36721: u32 = (v36720 as u64 | v36719 as u64) as u32;
    let mut v36722: u32 = ((v36721 as u64) << 1 as u64)
        as u32;
    let mut v36723: u32 = (v36722 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v36724: u32 = (v36721 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v36725: u32 = (v36724 as u64).wrapping_sub(v36723 as u64)
        as u32;
    let mut v36726: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v36727: u64 = v36726 ^ (*s).v14059;
    let mut v36728: u32 = v36727 as u32;
    let mut v36729: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36730: u64 = v36684.wrapping_add(v36729);
    let mut v36731: u64 = profile_read((*s).ctx, v36730, 1 as u64);
    let mut v36732: u32 = (v36725 as u64 ^ v36728 as u64) as u32;
    let mut v36733: u32 = (v36732 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v36734: u64 = v36733 as u64;
    let mut v36735: u64 = v36731 << 2 as u64;
    let mut v36736: u64 = v36735 & 1020 as u64 as u64;
    let mut v36737: u64 = v36736.wrapping_add(v36729);
    profile_write((*s).ctx, v36737, 4 as u64, v36734);
    let mut v36739: u64 = (*s)
        .v14058
        .wrapping_add(328 as u64 as u64);
    let mut v36740: u64 = profile_read((*s).ctx, v36739, 4 as u64);
    let mut v36741: u64 = v36740 ^ (*s).v14157;
    let mut v36742: u32 = v36741 as u32;
    let mut v36743: u32 = (v36742 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v36744: u64 = v36743 as u64;
    let mut v36745: u64 = v36605
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v36745);
    let mut v36747: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v36748: u32 = (v36611 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v36749: u64 = v36684.wrapping_add(v36747);
    profile_write((*s).ctx, v36749, 4 as u64, v36744);
    let mut v36751: u64 = v36748 as i32 as u64;
    let mut v36752: u64 = v36751 << 2 as u64;
    let mut v36753: u64 = v36752.wrapping_add((*s).v61);
    let mut v36754: u64 = profile_read((*s).ctx, v36753, 4 as u64);
    let mut v36755: u64 = v36754
        & 4294967295 as u64 as u64;
    let mut v36756: u8 = ((v36755 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v36756 != 0 {
        return 169 as u32
    } else {
        (*s).v68 = 196938 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_169(mut s: *mut forward_state) -> u32 {
    let mut v36758: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v36759: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v36760: u32 = v36759 as u32;
    let mut v36761: u32 = (v36760 as u64
        & 149 as u64 as u64) as u32;
    let mut v36762: u32 = ((v36760 as u64) << 1 as u64)
        as u32;
    let mut v36763: u32 = (v36762 as u64
        & 10 as u64 as u64) as u32;
    let mut v36764: u32 = v36758 as u32;
    let mut v36765: u32 = (v36764 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v36766: u32 = (v36761 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v36767: u32 = (v36766 as u64).wrapping_sub(v36763 as u64)
        as u32;
    let mut v36768: u64 = v36765 as i32 as u64;
    let mut v36769: u32 = (v36767 as u64 >> 1 as u64)
        as u32;
    let mut v36770: u32 = (v36769 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v36771: u32 = ((v36770 as u64) << 1 as u64)
        as u32;
    let mut v36772: u32 = (v36771 as u64
        & 96 as u64 as u64) as u32;
    let mut v36773: u32 = (v36770 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v36774: u32 = (v36773 as u64).wrapping_sub(v36772 as u64)
        as u32;
    let mut v36775: u32 = (v36774 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v36776: u32 = ((v36775 as u64) << 1 as u64)
        as u32;
    let mut v36777: u32 = (v36776 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v36778: u32 = (v36775 as u64).wrapping_sub(v36777 as u64)
        as u32;
    let mut v36779: u32 = (v36778 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v36780: u32 = (v36779 as u64
        ^ 428247288 as u64 as u64) as u32;
    let mut v36781: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v36782: u32 = v36781 as u32;
    let mut v36783: u32 = (v36780 as u64 & v36782 as u64) as u32;
    let mut v36784: u32 = ((v36783 as u64) << 1 as u64)
        as u32;
    let mut v36785: u32 = (v36784 as u64
        & 206 as u64 as u64) as u32;
    let mut v36786: u32 = (v36783 as u64).wrapping_sub(v36785 as u64)
        as u32;
    let mut v36787: u8 = v36786 as u8;
    let mut v36788: u8 = (v36787 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v36789: u8 = (v36788 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v36790: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v36791: u8 = v36790 as u8;
    let mut v36792: u8 = (v36791 as u64
        & 31 as u64 as u64) as u8;
    let mut v36793: u8 = (v36789 as u64 >> v36792 as i32)
        as u8;
    let mut v36794: u64 = v36768 << 3 as u64;
    let mut v36795: u64 = v36794.wrapping_add((*s).v84);
    let mut v36796: u64 = profile_read((*s).ctx, v36795, 8 as u64);
    let mut v36797: u8 = ((v36793 as u64) << 1 as u64)
        as u8;
    let mut v36798: u8 = v36779 as u8;
    let mut v36799: u8 = (v36798 as u64
        ^ 248 as u64 as u64) as u8;
    let mut v36800: u8 = (v36797 as u64
        & 20 as u64 as u64) as u8;
    let mut v36801: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v36802: u8 = v36801 as u8;
    let mut v36803: u8 = (v36802 as u64
        & 31 as u64 as u64) as u8;
    let mut v36804: u8 = ((v36799 as u64) << v36803 as i32)
        as u8;
    let mut v36805: u8 = ((v36804 as u64) << 1 as u64)
        as u8;
    let mut v36806: u8 = (v36805 as u64
        & 100 as u64 as u64) as u8;
    let mut v36807: u64 = v36796
        .wrapping_add(18446744072017982706 as u64 as u64);
    let mut v36808: u64 = profile_read((*s).ctx, v36807, 4 as u64);
    let mut v36809: u32 = v36808 as u32;
    let mut v36810: u32 = (v36809 as u64
        ^ 2885863462 as u64 as u64) as u32;
    let mut v36811: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v36812: u32 = v36811 as u32;
    let mut v36813: u32 = (v36810 as u64 & v36812 as u64) as u32;
    let mut v36814: u32 = ((v36813 as u64) << 1 as u64)
        as u32;
    let mut v36815: u32 = (v36814 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v36816: u32 = (v36813 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v36817: u32 = (v36816 as u64).wrapping_sub(v36815 as u64)
        as u32;
    let mut v36818: u8 = (v36793 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v36819: u8 = (v36818 as u64).wrapping_sub(v36800 as u64)
        as u8;
    let mut v36820: u8 = (v36804 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v36821: u8 = (v36820 as u64).wrapping_sub(v36806 as u64)
        as u8;
    let mut v36822: u32 = (v36817 as u64 >> 1 as u64)
        as u32;
    let mut v36823: u8 = (v36821 as u64 ^ v36819 as u64) as u8;
    let mut v36824: u8 = (v36823 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v36825: u8 = (v36824 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v36826: u32 = v36825 as u32;
    let mut v36827: u64 = v36825 as u64;
    let mut v36828: u32 = (v36826 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v36829: u32 = ((v36826 as u64) << 1 as u64)
        as u32;
    let mut v36830: u32 = (v36829 as u64
        & 500 as u64 as u64) as u32;
    let mut v36831: u32 = (v36828 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v36832: u32 = (v36831 as u64).wrapping_add(v36830 as u64)
        as u32;
    let mut v36833: u64 = v36832 as u64;
    let mut v36834: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36835: u32 = (v36822 as u64 ^ v36809 as u64) as u32;
    let mut v36836: u32 = (v36835 as u64
        ^ 2724496974 as u64 as u64) as u32;
    let mut v36837: u64 = v36827 << 2 as u64;
    let mut v36838: u64 = v36837.wrapping_add(v36834);
    profile_write((*s).ctx, v36838, 4 as u64, v36833);
    let mut v36840: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v36841: u32 = v36840 as u32;
    let mut v36842: u32 = (v36836 as u64 & v36841 as u64) as u32;
    let mut v36843: u32 = ((v36842 as u64) << 1 as u64)
        as u32;
    let mut v36844: u32 = (v36843 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v36845: u32 = (v36842 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v36846: u32 = (v36845 as u64).wrapping_sub(v36844 as u64)
        as u32;
    let mut v36847: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v36848: u32 = v36847 as u32;
    let mut v36849: u32 = (v36836 as u64 & v36848 as u64) as u32;
    let mut v36850: u32 = ((v36849 as u64) << 1 as u64)
        as u32;
    let mut v36851: u32 = (v36850 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v36852: u32 = (v36849 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v36853: u32 = (v36852 as u64).wrapping_sub(v36851 as u64)
        as u32;
    let mut v36854: u32 = (v36846 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v36855: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v36856: u32 = v36855 as u32;
    let mut v36857: u32 = (v36856 as u64
        & 31 as u64 as u64) as u32;
    let mut v36858: u32 = ((v36854 as u64) << v36857) as u32;
    let mut v36859: u32 = ((v36858 as u64) << 1 as u64)
        as u32;
    let mut v36860: u32 = (v36859 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v36861: u32 = (v36853 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v36862: u32 = (v36858 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v36863: u32 = (v36862 as u64).wrapping_sub(v36860 as u64)
        as u32;
    let mut v36864: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v36865: u32 = v36864 as u32;
    let mut v36866: u32 = (v36865 as u64
        & 31 as u64 as u64) as u32;
    let mut v36867: u32 = (v36861 as u64 >> v36866) as u32;
    let mut v36868: u32 = ((v36867 as u64) << 1 as u64)
        as u32;
    let mut v36869: u32 = (v36868 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v36870: u32 = (v36867 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v36871: u32 = (v36870 as u64).wrapping_sub(v36869 as u64)
        as u32;
    let mut v36872: u32 = (v36871 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v36873: u32 = (v36863 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v36874: u32 = (v36873 as u64 | v36872 as u64) as u32;
    let mut v36875: u32 = ((v36874 as u64) << 1 as u64)
        as u32;
    let mut v36876: u32 = (v36875 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v36877: u32 = (v36874 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v36878: u32 = (v36877 as u64).wrapping_sub(v36876 as u64)
        as u32;
    let mut v36879: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v36880: u64 = v36879 ^ (*s).v14059;
    let mut v36881: u32 = v36880 as u32;
    let mut v36882: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36883: u64 = v36837.wrapping_add(v36882);
    let mut v36884: u64 = profile_read((*s).ctx, v36883, 1 as u64);
    let mut v36885: u32 = (v36878 as u64 ^ v36881 as u64) as u32;
    let mut v36886: u32 = (v36885 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v36887: u64 = v36886 as u64;
    let mut v36888: u64 = v36884 << 2 as u64;
    let mut v36889: u64 = v36888 & 1020 as u64 as u64;
    let mut v36890: u64 = v36889.wrapping_add(v36882);
    profile_write((*s).ctx, v36890, 4 as u64, v36887);
    let mut v36892: u64 = (*s)
        .v14058
        .wrapping_add(332 as u64 as u64);
    let mut v36893: u64 = profile_read((*s).ctx, v36892, 4 as u64);
    let mut v36894: u64 = v36893 ^ (*s).v14157;
    let mut v36895: u32 = v36894 as u32;
    let mut v36896: u32 = (v36895 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v36897: u64 = v36896 as u64;
    let mut v36898: u64 = v36758
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v36898);
    let mut v36900: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v36901: u32 = (v36764 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v36902: u64 = v36837.wrapping_add(v36900);
    profile_write((*s).ctx, v36902, 4 as u64, v36897);
    let mut v36904: u64 = v36901 as i32 as u64;
    let mut v36905: u64 = v36904 << 2 as u64;
    let mut v36906: u64 = v36905.wrapping_add((*s).v61);
    let mut v36907: u64 = profile_read((*s).ctx, v36906, 4 as u64);
    let mut v36908: u64 = v36907
        & 4294967295 as u64 as u64;
    let mut v36909: u8 = ((v36908 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v36909 != 0 {
        return 170 as u32
    } else {
        (*s).v68 = 197090 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_170(mut s: *mut forward_state) -> u32 {
    let mut v36911: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v36912: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v36913: u32 = v36912 as u32;
    let mut v36914: u32 = (v36913 as u64
        & 150 as u64 as u64) as u32;
    let mut v36915: u32 = ((v36913 as u64) << 1 as u64)
        as u32;
    let mut v36916: u32 = (v36915 as u64
        & 8 as u64 as u64) as u32;
    let mut v36917: u32 = v36911 as u32;
    let mut v36918: u32 = (v36917 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v36919: u32 = (v36914 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v36920: u32 = (v36919 as u64).wrapping_sub(v36916 as u64)
        as u32;
    let mut v36921: u64 = v36918 as i32 as u64;
    let mut v36922: u32 = (v36920 as u64 >> 1 as u64)
        as u32;
    let mut v36923: u32 = (v36922 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v36924: u32 = ((v36923 as u64) << 1 as u64)
        as u32;
    let mut v36925: u32 = (v36924 as u64
        & 96 as u64 as u64) as u32;
    let mut v36926: u32 = (v36923 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v36927: u32 = (v36926 as u64).wrapping_sub(v36925 as u64)
        as u32;
    let mut v36928: u32 = (v36927 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v36929: u32 = ((v36928 as u64) << 1 as u64)
        as u32;
    let mut v36930: u32 = (v36929 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v36931: u32 = (v36928 as u64).wrapping_sub(v36930 as u64)
        as u32;
    let mut v36932: u32 = (v36931 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v36933: u32 = (v36932 as u64
        ^ 428247291 as u64 as u64) as u32;
    let mut v36934: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v36935: u32 = v36934 as u32;
    let mut v36936: u32 = (v36933 as u64 & v36935 as u64) as u32;
    let mut v36937: u32 = ((v36936 as u64) << 1 as u64)
        as u32;
    let mut v36938: u32 = (v36937 as u64
        & 206 as u64 as u64) as u32;
    let mut v36939: u32 = (v36936 as u64).wrapping_sub(v36938 as u64)
        as u32;
    let mut v36940: u8 = v36939 as u8;
    let mut v36941: u8 = (v36940 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v36942: u8 = (v36941 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v36943: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v36944: u8 = v36943 as u8;
    let mut v36945: u8 = (v36944 as u64
        & 31 as u64 as u64) as u8;
    let mut v36946: u8 = (v36942 as u64 >> v36945 as i32)
        as u8;
    let mut v36947: u64 = v36921 << 3 as u64;
    let mut v36948: u64 = v36947.wrapping_add((*s).v84);
    let mut v36949: u64 = profile_read((*s).ctx, v36948, 8 as u64);
    let mut v36950: u8 = ((v36946 as u64) << 1 as u64)
        as u8;
    let mut v36951: u8 = v36932 as u8;
    let mut v36952: u8 = (v36951 as u64
        ^ 251 as u64 as u64) as u8;
    let mut v36953: u8 = (v36950 as u64
        & 20 as u64 as u64) as u8;
    let mut v36954: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v36955: u8 = v36954 as u8;
    let mut v36956: u8 = (v36955 as u64
        & 31 as u64 as u64) as u8;
    let mut v36957: u8 = ((v36952 as u64) << v36956 as i32)
        as u8;
    let mut v36958: u8 = ((v36957 as u64) << 1 as u64)
        as u8;
    let mut v36959: u8 = (v36958 as u64
        & 100 as u64 as u64) as u8;
    let mut v36960: u64 = v36949
        .wrapping_add(18446744072017982702 as u64 as u64);
    let mut v36961: u64 = profile_read((*s).ctx, v36960, 4 as u64);
    let mut v36962: u32 = v36961 as u32;
    let mut v36963: u32 = (v36962 as u64
        ^ 2885863461 as u64 as u64) as u32;
    let mut v36964: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v36965: u32 = v36964 as u32;
    let mut v36966: u32 = (v36963 as u64 & v36965 as u64) as u32;
    let mut v36967: u32 = ((v36966 as u64) << 1 as u64)
        as u32;
    let mut v36968: u32 = (v36967 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v36969: u32 = (v36966 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v36970: u32 = (v36969 as u64).wrapping_sub(v36968 as u64)
        as u32;
    let mut v36971: u8 = (v36946 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v36972: u8 = (v36971 as u64).wrapping_sub(v36953 as u64)
        as u8;
    let mut v36973: u8 = (v36957 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v36974: u8 = (v36973 as u64).wrapping_sub(v36959 as u64)
        as u8;
    let mut v36975: u32 = (v36970 as u64 >> 1 as u64)
        as u32;
    let mut v36976: u8 = (v36974 as u64 ^ v36972 as u64) as u8;
    let mut v36977: u8 = (v36976 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v36978: u8 = (v36977 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v36979: u32 = v36978 as u32;
    let mut v36980: u64 = v36978 as u64;
    let mut v36981: u32 = (v36979 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v36982: u32 = ((v36979 as u64) << 1 as u64)
        as u32;
    let mut v36983: u32 = (v36982 as u64
        & 500 as u64 as u64) as u32;
    let mut v36984: u32 = (v36981 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v36985: u32 = (v36984 as u64).wrapping_add(v36983 as u64)
        as u32;
    let mut v36986: u64 = v36985 as u64;
    let mut v36987: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v36988: u32 = (v36975 as u64 ^ v36962 as u64) as u32;
    let mut v36989: u32 = (v36988 as u64
        ^ 2724496973 as u64 as u64) as u32;
    let mut v36990: u64 = v36980 << 2 as u64;
    let mut v36991: u64 = v36990.wrapping_add(v36987);
    profile_write((*s).ctx, v36991, 4 as u64, v36986);
    let mut v36993: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v36994: u32 = v36993 as u32;
    let mut v36995: u32 = (v36989 as u64 & v36994 as u64) as u32;
    let mut v36996: u32 = ((v36995 as u64) << 1 as u64)
        as u32;
    let mut v36997: u32 = (v36996 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v36998: u32 = (v36995 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v36999: u32 = (v36998 as u64).wrapping_sub(v36997 as u64)
        as u32;
    let mut v37000: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v37001: u32 = v37000 as u32;
    let mut v37002: u32 = (v36989 as u64 & v37001 as u64) as u32;
    let mut v37003: u32 = ((v37002 as u64) << 1 as u64)
        as u32;
    let mut v37004: u32 = (v37003 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v37005: u32 = (v37002 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v37006: u32 = (v37005 as u64).wrapping_sub(v37004 as u64)
        as u32;
    let mut v37007: u32 = (v36999 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v37008: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v37009: u32 = v37008 as u32;
    let mut v37010: u32 = (v37009 as u64
        & 31 as u64 as u64) as u32;
    let mut v37011: u32 = ((v37007 as u64) << v37010) as u32;
    let mut v37012: u32 = ((v37011 as u64) << 1 as u64)
        as u32;
    let mut v37013: u32 = (v37012 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v37014: u32 = (v37006 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v37015: u32 = (v37011 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v37016: u32 = (v37015 as u64).wrapping_sub(v37013 as u64)
        as u32;
    let mut v37017: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v37018: u32 = v37017 as u32;
    let mut v37019: u32 = (v37018 as u64
        & 31 as u64 as u64) as u32;
    let mut v37020: u32 = (v37014 as u64 >> v37019) as u32;
    let mut v37021: u32 = ((v37020 as u64) << 1 as u64)
        as u32;
    let mut v37022: u32 = (v37021 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v37023: u32 = (v37020 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v37024: u32 = (v37023 as u64).wrapping_sub(v37022 as u64)
        as u32;
    let mut v37025: u32 = (v37024 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v37026: u32 = (v37016 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v37027: u32 = (v37026 as u64 | v37025 as u64) as u32;
    let mut v37028: u32 = ((v37027 as u64) << 1 as u64)
        as u32;
    let mut v37029: u32 = (v37028 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v37030: u32 = (v37027 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v37031: u32 = (v37030 as u64).wrapping_sub(v37029 as u64)
        as u32;
    let mut v37032: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v37033: u64 = v37032 ^ (*s).v14059;
    let mut v37034: u32 = v37033 as u32;
    let mut v37035: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37036: u64 = v36990.wrapping_add(v37035);
    let mut v37037: u64 = profile_read((*s).ctx, v37036, 1 as u64);
    let mut v37038: u32 = (v37031 as u64 ^ v37034 as u64) as u32;
    let mut v37039: u32 = (v37038 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v37040: u64 = v37039 as u64;
    let mut v37041: u64 = v37037 << 2 as u64;
    let mut v37042: u64 = v37041 & 1020 as u64 as u64;
    let mut v37043: u64 = v37042.wrapping_add(v37035);
    profile_write((*s).ctx, v37043, 4 as u64, v37040);
    let mut v37045: u64 = (*s)
        .v14058
        .wrapping_add(320 as u64 as u64);
    let mut v37046: u64 = profile_read((*s).ctx, v37045, 4 as u64);
    let mut v37047: u64 = v37046 ^ (*s).v14157;
    let mut v37048: u32 = v37047 as u32;
    let mut v37049: u32 = (v37048 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v37050: u64 = v37049 as u64;
    let mut v37051: u64 = v36911
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v37051);
    let mut v37053: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v37054: u32 = (v36917 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v37055: u64 = v36990.wrapping_add(v37053);
    profile_write((*s).ctx, v37055, 4 as u64, v37050);
    let mut v37057: u64 = v37054 as i32 as u64;
    let mut v37058: u64 = v37057 << 2 as u64;
    let mut v37059: u64 = v37058.wrapping_add((*s).v61);
    let mut v37060: u64 = profile_read((*s).ctx, v37059, 4 as u64);
    let mut v37061: u64 = v37060
        & 4294967295 as u64 as u64;
    let mut v37062: u8 = ((v37061 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v37062 != 0 {
        return 171 as u32
    } else {
        (*s).v68 = 197242 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_171(mut s: *mut forward_state) -> u32 {
    let mut v37064: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v37065: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v37066: u32 = v37065 as u32;
    let mut v37067: u32 = (v37066 as u64
        & 151 as u64 as u64) as u32;
    let mut v37068: u32 = ((v37066 as u64) << 1 as u64)
        as u32;
    let mut v37069: u32 = (v37068 as u64
        & 10 as u64 as u64) as u32;
    let mut v37070: u32 = v37064 as u32;
    let mut v37071: u32 = (v37070 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v37072: u32 = (v37067 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v37073: u32 = (v37072 as u64).wrapping_sub(v37069 as u64)
        as u32;
    let mut v37074: u64 = v37071 as i32 as u64;
    let mut v37075: u32 = (v37073 as u64 >> 1 as u64)
        as u32;
    let mut v37076: u32 = (v37075 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v37077: u32 = ((v37076 as u64) << 1 as u64)
        as u32;
    let mut v37078: u32 = (v37077 as u64
        & 96 as u64 as u64) as u32;
    let mut v37079: u32 = (v37076 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v37080: u32 = (v37079 as u64).wrapping_sub(v37078 as u64)
        as u32;
    let mut v37081: u32 = (v37080 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v37082: u32 = ((v37081 as u64) << 1 as u64)
        as u32;
    let mut v37083: u32 = (v37082 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v37084: u32 = (v37081 as u64).wrapping_sub(v37083 as u64)
        as u32;
    let mut v37085: u32 = (v37084 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v37086: u32 = (v37085 as u64
        ^ 428247290 as u64 as u64) as u32;
    let mut v37087: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v37088: u32 = v37087 as u32;
    let mut v37089: u32 = (v37086 as u64 & v37088 as u64) as u32;
    let mut v37090: u32 = ((v37089 as u64) << 1 as u64)
        as u32;
    let mut v37091: u32 = (v37090 as u64
        & 206 as u64 as u64) as u32;
    let mut v37092: u32 = (v37089 as u64).wrapping_sub(v37091 as u64)
        as u32;
    let mut v37093: u8 = v37092 as u8;
    let mut v37094: u8 = (v37093 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v37095: u8 = (v37094 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v37096: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v37097: u8 = v37096 as u8;
    let mut v37098: u8 = (v37097 as u64
        & 31 as u64 as u64) as u8;
    let mut v37099: u8 = (v37095 as u64 >> v37098 as i32)
        as u8;
    let mut v37100: u64 = v37074 << 3 as u64;
    let mut v37101: u64 = v37100.wrapping_add((*s).v84);
    let mut v37102: u64 = profile_read((*s).ctx, v37101, 8 as u64);
    let mut v37103: u8 = ((v37099 as u64) << 1 as u64)
        as u8;
    let mut v37104: u8 = v37085 as u8;
    let mut v37105: u8 = (v37104 as u64
        ^ 250 as u64 as u64) as u8;
    let mut v37106: u8 = (v37103 as u64
        & 20 as u64 as u64) as u8;
    let mut v37107: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v37108: u8 = v37107 as u8;
    let mut v37109: u8 = (v37108 as u64
        & 31 as u64 as u64) as u8;
    let mut v37110: u8 = ((v37105 as u64) << v37109 as i32)
        as u8;
    let mut v37111: u8 = ((v37110 as u64) << 1 as u64)
        as u8;
    let mut v37112: u8 = (v37111 as u64
        & 100 as u64 as u64) as u8;
    let mut v37113: u64 = v37102
        .wrapping_add(18446744072017982698 as u64 as u64);
    let mut v37114: u64 = profile_read((*s).ctx, v37113, 4 as u64);
    let mut v37115: u32 = v37114 as u32;
    let mut v37116: u32 = (v37115 as u64
        ^ 2885863460 as u64 as u64) as u32;
    let mut v37117: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v37118: u32 = v37117 as u32;
    let mut v37119: u32 = (v37116 as u64 & v37118 as u64) as u32;
    let mut v37120: u32 = ((v37119 as u64) << 1 as u64)
        as u32;
    let mut v37121: u32 = (v37120 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v37122: u32 = (v37119 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v37123: u32 = (v37122 as u64).wrapping_sub(v37121 as u64)
        as u32;
    let mut v37124: u8 = (v37099 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v37125: u8 = (v37124 as u64).wrapping_sub(v37106 as u64)
        as u8;
    let mut v37126: u8 = (v37110 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v37127: u8 = (v37126 as u64).wrapping_sub(v37112 as u64)
        as u8;
    let mut v37128: u32 = (v37123 as u64 >> 1 as u64)
        as u32;
    let mut v37129: u8 = (v37127 as u64 ^ v37125 as u64) as u8;
    let mut v37130: u8 = (v37129 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v37131: u8 = (v37130 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v37132: u32 = v37131 as u32;
    let mut v37133: u64 = v37131 as u64;
    let mut v37134: u32 = (v37132 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v37135: u32 = ((v37132 as u64) << 1 as u64)
        as u32;
    let mut v37136: u32 = (v37135 as u64
        & 500 as u64 as u64) as u32;
    let mut v37137: u32 = (v37134 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v37138: u32 = (v37137 as u64).wrapping_add(v37136 as u64)
        as u32;
    let mut v37139: u64 = v37138 as u64;
    let mut v37140: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37141: u32 = (v37128 as u64 ^ v37115 as u64) as u32;
    let mut v37142: u32 = (v37141 as u64
        ^ 2724496972 as u64 as u64) as u32;
    let mut v37143: u64 = v37133 << 2 as u64;
    let mut v37144: u64 = v37143.wrapping_add(v37140);
    profile_write((*s).ctx, v37144, 4 as u64, v37139);
    let mut v37146: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v37147: u32 = v37146 as u32;
    let mut v37148: u32 = (v37142 as u64 & v37147 as u64) as u32;
    let mut v37149: u32 = ((v37148 as u64) << 1 as u64)
        as u32;
    let mut v37150: u32 = (v37149 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v37151: u32 = (v37148 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v37152: u32 = (v37151 as u64).wrapping_sub(v37150 as u64)
        as u32;
    let mut v37153: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v37154: u32 = v37153 as u32;
    let mut v37155: u32 = (v37142 as u64 & v37154 as u64) as u32;
    let mut v37156: u32 = ((v37155 as u64) << 1 as u64)
        as u32;
    let mut v37157: u32 = (v37156 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v37158: u32 = (v37155 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v37159: u32 = (v37158 as u64).wrapping_sub(v37157 as u64)
        as u32;
    let mut v37160: u32 = (v37152 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v37161: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v37162: u32 = v37161 as u32;
    let mut v37163: u32 = (v37162 as u64
        & 31 as u64 as u64) as u32;
    let mut v37164: u32 = ((v37160 as u64) << v37163) as u32;
    let mut v37165: u32 = ((v37164 as u64) << 1 as u64)
        as u32;
    let mut v37166: u32 = (v37165 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v37167: u32 = (v37159 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v37168: u32 = (v37164 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v37169: u32 = (v37168 as u64).wrapping_sub(v37166 as u64)
        as u32;
    let mut v37170: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v37171: u32 = v37170 as u32;
    let mut v37172: u32 = (v37171 as u64
        & 31 as u64 as u64) as u32;
    let mut v37173: u32 = (v37167 as u64 >> v37172) as u32;
    let mut v37174: u32 = ((v37173 as u64) << 1 as u64)
        as u32;
    let mut v37175: u32 = (v37174 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v37176: u32 = (v37173 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v37177: u32 = (v37176 as u64).wrapping_sub(v37175 as u64)
        as u32;
    let mut v37178: u32 = (v37177 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v37179: u32 = (v37169 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v37180: u32 = (v37179 as u64 | v37178 as u64) as u32;
    let mut v37181: u32 = ((v37180 as u64) << 1 as u64)
        as u32;
    let mut v37182: u32 = (v37181 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v37183: u32 = (v37180 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v37184: u32 = (v37183 as u64).wrapping_sub(v37182 as u64)
        as u32;
    let mut v37185: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v37186: u64 = v37185 ^ (*s).v14059;
    let mut v37187: u32 = v37186 as u32;
    let mut v37188: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37189: u64 = v37143.wrapping_add(v37188);
    let mut v37190: u64 = profile_read((*s).ctx, v37189, 1 as u64);
    let mut v37191: u32 = (v37184 as u64 ^ v37187 as u64) as u32;
    let mut v37192: u32 = (v37191 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v37193: u64 = v37192 as u64;
    let mut v37194: u64 = v37190 << 2 as u64;
    let mut v37195: u64 = v37194 & 1020 as u64 as u64;
    let mut v37196: u64 = v37195.wrapping_add(v37188);
    profile_write((*s).ctx, v37196, 4 as u64, v37193);
    let mut v37198: u64 = (*s)
        .v14058
        .wrapping_add(324 as u64 as u64);
    let mut v37199: u64 = profile_read((*s).ctx, v37198, 4 as u64);
    let mut v37200: u64 = v37199 ^ (*s).v14157;
    let mut v37201: u32 = v37200 as u32;
    let mut v37202: u32 = (v37201 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v37203: u64 = v37202 as u64;
    let mut v37204: u64 = v37064
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v37204);
    let mut v37206: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v37207: u32 = (v37070 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v37208: u64 = v37143.wrapping_add(v37206);
    profile_write((*s).ctx, v37208, 4 as u64, v37203);
    let mut v37210: u64 = v37207 as i32 as u64;
    let mut v37211: u64 = v37210 << 2 as u64;
    let mut v37212: u64 = v37211.wrapping_add((*s).v61);
    let mut v37213: u64 = profile_read((*s).ctx, v37212, 4 as u64);
    let mut v37214: u64 = v37213
        & 4294967295 as u64 as u64;
    let mut v37215: u8 = ((v37214 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v37215 != 0 {
        return 172 as u32
    } else {
        (*s).v68 = 197394 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_172(mut s: *mut forward_state) -> u32 {
    let mut v37217: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v37218: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v37219: u32 = v37218 as u32;
    let mut v37220: u32 = (v37219 as u64
        & 152 as u64 as u64) as u32;
    let mut v37221: u32 = ((v37219 as u64) << 1 as u64)
        as u32;
    let mut v37222: u32 = (v37221 as u64
        & 16 as u64 as u64) as u32;
    let mut v37223: u32 = v37217 as u32;
    let mut v37224: u32 = (v37223 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v37225: u32 = (v37220 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v37226: u32 = (v37225 as u64).wrapping_sub(v37222 as u64)
        as u32;
    let mut v37227: u64 = v37224 as i32 as u64;
    let mut v37228: u32 = (v37226 as u64 >> 1 as u64)
        as u32;
    let mut v37229: u32 = (v37228 as u64
        & 126 as u64 as u64) as u32;
    let mut v37230: u32 = (v37229 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v37231: u32 = ((v37230 as u64) << 1 as u64)
        as u32;
    let mut v37232: u32 = (v37231 as u64
        & 96 as u64 as u64) as u32;
    let mut v37233: u32 = (v37230 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v37234: u32 = (v37233 as u64).wrapping_sub(v37232 as u64)
        as u32;
    let mut v37235: u32 = (v37234 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v37236: u32 = ((v37235 as u64) << 1 as u64)
        as u32;
    let mut v37237: u32 = (v37236 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v37238: u32 = (v37235 as u64).wrapping_sub(v37237 as u64)
        as u32;
    let mut v37239: u32 = (v37238 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v37240: u32 = (v37239 as u64
        ^ 428247285 as u64 as u64) as u32;
    let mut v37241: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v37242: u32 = v37241 as u32;
    let mut v37243: u32 = (v37240 as u64 & v37242 as u64) as u32;
    let mut v37244: u32 = ((v37243 as u64) << 1 as u64)
        as u32;
    let mut v37245: u32 = (v37244 as u64
        & 206 as u64 as u64) as u32;
    let mut v37246: u32 = (v37243 as u64).wrapping_sub(v37245 as u64)
        as u32;
    let mut v37247: u8 = v37246 as u8;
    let mut v37248: u8 = (v37247 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v37249: u8 = (v37248 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v37250: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v37251: u8 = v37250 as u8;
    let mut v37252: u8 = (v37251 as u64
        & 31 as u64 as u64) as u8;
    let mut v37253: u8 = (v37249 as u64 >> v37252 as i32)
        as u8;
    let mut v37254: u64 = v37227 << 3 as u64;
    let mut v37255: u64 = v37254.wrapping_add((*s).v84);
    let mut v37256: u64 = profile_read((*s).ctx, v37255, 8 as u64);
    let mut v37257: u8 = ((v37253 as u64) << 1 as u64)
        as u8;
    let mut v37258: u8 = v37239 as u8;
    let mut v37259: u8 = (v37258 as u64
        ^ 245 as u64 as u64) as u8;
    let mut v37260: u8 = (v37257 as u64
        & 20 as u64 as u64) as u8;
    let mut v37261: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v37262: u8 = v37261 as u8;
    let mut v37263: u8 = (v37262 as u64
        & 31 as u64 as u64) as u8;
    let mut v37264: u8 = ((v37259 as u64) << v37263 as i32)
        as u8;
    let mut v37265: u8 = ((v37264 as u64) << 1 as u64)
        as u8;
    let mut v37266: u8 = (v37265 as u64
        & 100 as u64 as u64) as u8;
    let mut v37267: u64 = v37256
        .wrapping_add(18446744072017982694 as u64 as u64);
    let mut v37268: u64 = profile_read((*s).ctx, v37267, 4 as u64);
    let mut v37269: u32 = v37268 as u32;
    let mut v37270: u32 = (v37269 as u64
        ^ 2885863467 as u64 as u64) as u32;
    let mut v37271: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v37272: u32 = v37271 as u32;
    let mut v37273: u32 = (v37270 as u64 & v37272 as u64) as u32;
    let mut v37274: u32 = ((v37273 as u64) << 1 as u64)
        as u32;
    let mut v37275: u32 = (v37274 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v37276: u32 = (v37273 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v37277: u32 = (v37276 as u64).wrapping_sub(v37275 as u64)
        as u32;
    let mut v37278: u8 = (v37253 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v37279: u8 = (v37278 as u64).wrapping_sub(v37260 as u64)
        as u8;
    let mut v37280: u8 = (v37264 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v37281: u8 = (v37280 as u64).wrapping_sub(v37266 as u64)
        as u8;
    let mut v37282: u32 = (v37277 as u64 >> 1 as u64)
        as u32;
    let mut v37283: u8 = (v37281 as u64 ^ v37279 as u64) as u8;
    let mut v37284: u8 = (v37283 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v37285: u8 = (v37284 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v37286: u32 = v37285 as u32;
    let mut v37287: u64 = v37285 as u64;
    let mut v37288: u32 = (v37286 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v37289: u32 = ((v37286 as u64) << 1 as u64)
        as u32;
    let mut v37290: u32 = (v37289 as u64
        & 500 as u64 as u64) as u32;
    let mut v37291: u32 = (v37288 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v37292: u32 = (v37291 as u64).wrapping_add(v37290 as u64)
        as u32;
    let mut v37293: u64 = v37292 as u64;
    let mut v37294: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37295: u32 = (v37282 as u64 ^ v37269 as u64) as u32;
    let mut v37296: u32 = (v37295 as u64
        ^ 2724496963 as u64 as u64) as u32;
    let mut v37297: u64 = v37287 << 2 as u64;
    let mut v37298: u64 = v37297.wrapping_add(v37294);
    profile_write((*s).ctx, v37298, 4 as u64, v37293);
    let mut v37300: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v37301: u32 = v37300 as u32;
    let mut v37302: u32 = (v37296 as u64 & v37301 as u64) as u32;
    let mut v37303: u32 = ((v37302 as u64) << 1 as u64)
        as u32;
    let mut v37304: u32 = (v37303 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v37305: u32 = (v37302 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v37306: u32 = (v37305 as u64).wrapping_sub(v37304 as u64)
        as u32;
    let mut v37307: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v37308: u32 = v37307 as u32;
    let mut v37309: u32 = (v37296 as u64 & v37308 as u64) as u32;
    let mut v37310: u32 = ((v37309 as u64) << 1 as u64)
        as u32;
    let mut v37311: u32 = (v37310 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v37312: u32 = (v37309 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v37313: u32 = (v37312 as u64).wrapping_sub(v37311 as u64)
        as u32;
    let mut v37314: u32 = (v37306 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v37315: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v37316: u32 = v37315 as u32;
    let mut v37317: u32 = (v37316 as u64
        & 31 as u64 as u64) as u32;
    let mut v37318: u32 = ((v37314 as u64) << v37317) as u32;
    let mut v37319: u32 = ((v37318 as u64) << 1 as u64)
        as u32;
    let mut v37320: u32 = (v37319 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v37321: u32 = (v37313 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v37322: u32 = (v37318 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v37323: u32 = (v37322 as u64).wrapping_sub(v37320 as u64)
        as u32;
    let mut v37324: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v37325: u32 = v37324 as u32;
    let mut v37326: u32 = (v37325 as u64
        & 31 as u64 as u64) as u32;
    let mut v37327: u32 = (v37321 as u64 >> v37326) as u32;
    let mut v37328: u32 = ((v37327 as u64) << 1 as u64)
        as u32;
    let mut v37329: u32 = (v37328 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v37330: u32 = (v37327 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v37331: u32 = (v37330 as u64).wrapping_sub(v37329 as u64)
        as u32;
    let mut v37332: u32 = (v37331 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v37333: u32 = (v37323 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v37334: u32 = (v37333 as u64 | v37332 as u64) as u32;
    let mut v37335: u32 = ((v37334 as u64) << 1 as u64)
        as u32;
    let mut v37336: u32 = (v37335 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v37337: u32 = (v37334 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v37338: u32 = (v37337 as u64).wrapping_sub(v37336 as u64)
        as u32;
    let mut v37339: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v37340: u64 = v37339 ^ (*s).v14059;
    let mut v37341: u32 = v37340 as u32;
    let mut v37342: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37343: u64 = v37297.wrapping_add(v37342);
    let mut v37344: u64 = profile_read((*s).ctx, v37343, 1 as u64);
    let mut v37345: u32 = (v37338 as u64 ^ v37341 as u64) as u32;
    let mut v37346: u32 = (v37345 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v37347: u64 = v37346 as u64;
    let mut v37348: u64 = v37344 << 2 as u64;
    let mut v37349: u64 = v37348 & 1020 as u64 as u64;
    let mut v37350: u64 = v37349.wrapping_add(v37342);
    profile_write((*s).ctx, v37350, 4 as u64, v37347);
    let mut v37352: u64 = (*s)
        .v14058
        .wrapping_add(376 as u64 as u64);
    let mut v37353: u64 = profile_read((*s).ctx, v37352, 4 as u64);
    let mut v37354: u64 = v37353 ^ (*s).v14157;
    let mut v37355: u32 = v37354 as u32;
    let mut v37356: u32 = (v37355 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v37357: u64 = v37356 as u64;
    let mut v37358: u64 = v37217
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v37358);
    let mut v37360: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v37361: u32 = (v37223 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v37362: u64 = v37297.wrapping_add(v37360);
    profile_write((*s).ctx, v37362, 4 as u64, v37357);
    let mut v37364: u64 = v37361 as i32 as u64;
    let mut v37365: u64 = v37364 << 2 as u64;
    let mut v37366: u64 = v37365.wrapping_add((*s).v61);
    let mut v37367: u64 = profile_read((*s).ctx, v37366, 4 as u64);
    let mut v37368: u64 = v37367
        & 4294967295 as u64 as u64;
    let mut v37369: u8 = ((v37368 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v37369 != 0 {
        return 173 as u32
    } else {
        (*s).v68 = 197546 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_173(mut s: *mut forward_state) -> u32 {
    let mut v37371: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v37372: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v37373: u32 = v37372 as u32;
    let mut v37374: u32 = (v37373 as u64
        & 153 as u64 as u64) as u32;
    let mut v37375: u32 = ((v37373 as u64) << 1 as u64)
        as u32;
    let mut v37376: u32 = (v37375 as u64
        & 18 as u64 as u64) as u32;
    let mut v37377: u32 = v37371 as u32;
    let mut v37378: u32 = (v37377 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v37379: u32 = (v37374 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v37380: u32 = (v37379 as u64).wrapping_sub(v37376 as u64)
        as u32;
    let mut v37381: u64 = v37378 as i32 as u64;
    let mut v37382: u32 = (v37380 as u64 >> 1 as u64)
        as u32;
    let mut v37383: u32 = (v37382 as u64
        & 127 as u64 as u64) as u32;
    let mut v37384: u32 = (v37383 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v37385: u32 = ((v37384 as u64) << 1 as u64)
        as u32;
    let mut v37386: u32 = (v37385 as u64
        & 96 as u64 as u64) as u32;
    let mut v37387: u32 = (v37384 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v37388: u32 = (v37387 as u64).wrapping_sub(v37386 as u64)
        as u32;
    let mut v37389: u32 = (v37388 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v37390: u32 = ((v37389 as u64) << 1 as u64)
        as u32;
    let mut v37391: u32 = (v37390 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v37392: u32 = (v37389 as u64).wrapping_sub(v37391 as u64)
        as u32;
    let mut v37393: u32 = (v37392 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v37394: u32 = (v37393 as u64
        ^ 428247284 as u64 as u64) as u32;
    let mut v37395: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v37396: u32 = v37395 as u32;
    let mut v37397: u32 = (v37394 as u64 & v37396 as u64) as u32;
    let mut v37398: u32 = ((v37397 as u64) << 1 as u64)
        as u32;
    let mut v37399: u32 = (v37398 as u64
        & 206 as u64 as u64) as u32;
    let mut v37400: u32 = (v37397 as u64).wrapping_sub(v37399 as u64)
        as u32;
    let mut v37401: u8 = v37400 as u8;
    let mut v37402: u8 = (v37401 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v37403: u8 = (v37402 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v37404: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v37405: u8 = v37404 as u8;
    let mut v37406: u8 = (v37405 as u64
        & 31 as u64 as u64) as u8;
    let mut v37407: u8 = (v37403 as u64 >> v37406 as i32)
        as u8;
    let mut v37408: u64 = v37381 << 3 as u64;
    let mut v37409: u64 = v37408.wrapping_add((*s).v84);
    let mut v37410: u64 = profile_read((*s).ctx, v37409, 8 as u64);
    let mut v37411: u8 = ((v37407 as u64) << 1 as u64)
        as u8;
    let mut v37412: u8 = v37393 as u8;
    let mut v37413: u8 = (v37412 as u64
        ^ 244 as u64 as u64) as u8;
    let mut v37414: u8 = (v37411 as u64
        & 20 as u64 as u64) as u8;
    let mut v37415: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v37416: u8 = v37415 as u8;
    let mut v37417: u8 = (v37416 as u64
        & 31 as u64 as u64) as u8;
    let mut v37418: u8 = ((v37413 as u64) << v37417 as i32)
        as u8;
    let mut v37419: u8 = ((v37418 as u64) << 1 as u64)
        as u8;
    let mut v37420: u8 = (v37419 as u64
        & 100 as u64 as u64) as u8;
    let mut v37421: u64 = v37410
        .wrapping_add(18446744072017982690 as u64 as u64);
    let mut v37422: u64 = profile_read((*s).ctx, v37421, 4 as u64);
    let mut v37423: u32 = v37422 as u32;
    let mut v37424: u32 = (v37423 as u64
        ^ 2885863466 as u64 as u64) as u32;
    let mut v37425: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v37426: u32 = v37425 as u32;
    let mut v37427: u32 = (v37424 as u64 & v37426 as u64) as u32;
    let mut v37428: u32 = ((v37427 as u64) << 1 as u64)
        as u32;
    let mut v37429: u32 = (v37428 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v37430: u32 = (v37427 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v37431: u32 = (v37430 as u64).wrapping_sub(v37429 as u64)
        as u32;
    let mut v37432: u8 = (v37407 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v37433: u8 = (v37432 as u64).wrapping_sub(v37414 as u64)
        as u8;
    let mut v37434: u8 = (v37418 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v37435: u8 = (v37434 as u64).wrapping_sub(v37420 as u64)
        as u8;
    let mut v37436: u32 = (v37431 as u64 >> 1 as u64)
        as u32;
    let mut v37437: u8 = (v37435 as u64 ^ v37433 as u64) as u8;
    let mut v37438: u8 = (v37437 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v37439: u8 = (v37438 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v37440: u32 = v37439 as u32;
    let mut v37441: u64 = v37439 as u64;
    let mut v37442: u32 = (v37440 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v37443: u32 = ((v37440 as u64) << 1 as u64)
        as u32;
    let mut v37444: u32 = (v37443 as u64
        & 500 as u64 as u64) as u32;
    let mut v37445: u32 = (v37442 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v37446: u32 = (v37445 as u64).wrapping_add(v37444 as u64)
        as u32;
    let mut v37447: u64 = v37446 as u64;
    let mut v37448: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37449: u32 = (v37436 as u64 ^ v37423 as u64) as u32;
    let mut v37450: u32 = (v37449 as u64
        ^ 2724496962 as u64 as u64) as u32;
    let mut v37451: u64 = v37441 << 2 as u64;
    let mut v37452: u64 = v37451.wrapping_add(v37448);
    profile_write((*s).ctx, v37452, 4 as u64, v37447);
    let mut v37454: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v37455: u32 = v37454 as u32;
    let mut v37456: u32 = (v37450 as u64 & v37455 as u64) as u32;
    let mut v37457: u32 = ((v37456 as u64) << 1 as u64)
        as u32;
    let mut v37458: u32 = (v37457 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v37459: u32 = (v37456 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v37460: u32 = (v37459 as u64).wrapping_sub(v37458 as u64)
        as u32;
    let mut v37461: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v37462: u32 = v37461 as u32;
    let mut v37463: u32 = (v37450 as u64 & v37462 as u64) as u32;
    let mut v37464: u32 = ((v37463 as u64) << 1 as u64)
        as u32;
    let mut v37465: u32 = (v37464 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v37466: u32 = (v37463 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v37467: u32 = (v37466 as u64).wrapping_sub(v37465 as u64)
        as u32;
    let mut v37468: u32 = (v37460 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v37469: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v37470: u32 = v37469 as u32;
    let mut v37471: u32 = (v37470 as u64
        & 31 as u64 as u64) as u32;
    let mut v37472: u32 = ((v37468 as u64) << v37471) as u32;
    let mut v37473: u32 = ((v37472 as u64) << 1 as u64)
        as u32;
    let mut v37474: u32 = (v37473 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v37475: u32 = (v37467 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v37476: u32 = (v37472 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v37477: u32 = (v37476 as u64).wrapping_sub(v37474 as u64)
        as u32;
    let mut v37478: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v37479: u32 = v37478 as u32;
    let mut v37480: u32 = (v37479 as u64
        & 31 as u64 as u64) as u32;
    let mut v37481: u32 = (v37475 as u64 >> v37480) as u32;
    let mut v37482: u32 = ((v37481 as u64) << 1 as u64)
        as u32;
    let mut v37483: u32 = (v37482 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v37484: u32 = (v37481 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v37485: u32 = (v37484 as u64).wrapping_sub(v37483 as u64)
        as u32;
    let mut v37486: u32 = (v37485 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v37487: u32 = (v37477 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v37488: u32 = (v37487 as u64 | v37486 as u64) as u32;
    let mut v37489: u32 = ((v37488 as u64) << 1 as u64)
        as u32;
    let mut v37490: u32 = (v37489 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v37491: u32 = (v37488 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v37492: u32 = (v37491 as u64).wrapping_sub(v37490 as u64)
        as u32;
    let mut v37493: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v37494: u64 = v37493 ^ (*s).v14059;
    let mut v37495: u32 = v37494 as u32;
    let mut v37496: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37497: u64 = v37451.wrapping_add(v37496);
    let mut v37498: u64 = profile_read((*s).ctx, v37497, 1 as u64);
    let mut v37499: u32 = (v37492 as u64 ^ v37495 as u64) as u32;
    let mut v37500: u32 = (v37499 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v37501: u64 = v37500 as u64;
    let mut v37502: u64 = v37498 << 2 as u64;
    let mut v37503: u64 = v37502 & 1020 as u64 as u64;
    let mut v37504: u64 = v37503.wrapping_add(v37496);
    profile_write((*s).ctx, v37504, 4 as u64, v37501);
    let mut v37506: u64 = (*s)
        .v14058
        .wrapping_add(380 as u64 as u64);
    let mut v37507: u64 = profile_read((*s).ctx, v37506, 4 as u64);
    let mut v37508: u64 = v37507 ^ (*s).v14157;
    let mut v37509: u32 = v37508 as u32;
    let mut v37510: u32 = (v37509 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v37511: u64 = v37510 as u64;
    let mut v37512: u64 = v37371
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v37512);
    let mut v37514: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v37515: u32 = (v37377 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v37516: u64 = v37451.wrapping_add(v37514);
    profile_write((*s).ctx, v37516, 4 as u64, v37511);
    let mut v37518: u64 = v37515 as i32 as u64;
    let mut v37519: u64 = v37518 << 2 as u64;
    let mut v37520: u64 = v37519.wrapping_add((*s).v61);
    let mut v37521: u64 = profile_read((*s).ctx, v37520, 4 as u64);
    let mut v37522: u64 = v37521
        & 4294967295 as u64 as u64;
    let mut v37523: u8 = ((v37522 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v37523 != 0 {
        return 174 as u32
    } else {
        (*s).v68 = 197698 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_174(mut s: *mut forward_state) -> u32 {
    let mut v37525: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v37526: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v37527: u32 = v37526 as u32;
    let mut v37528: u32 = (v37527 as u64
        & 154 as u64 as u64) as u32;
    let mut v37529: u32 = ((v37527 as u64) << 1 as u64)
        as u32;
    let mut v37530: u32 = (v37529 as u64
        & 16 as u64 as u64) as u32;
    let mut v37531: u32 = v37525 as u32;
    let mut v37532: u32 = (v37531 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v37533: u32 = (v37528 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v37534: u32 = (v37533 as u64).wrapping_sub(v37530 as u64)
        as u32;
    let mut v37535: u64 = v37532 as i32 as u64;
    let mut v37536: u32 = (v37534 as u64 >> 1 as u64)
        as u32;
    let mut v37537: u32 = (v37536 as u64
        & 127 as u64 as u64) as u32;
    let mut v37538: u32 = (v37537 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v37539: u32 = ((v37538 as u64) << 1 as u64)
        as u32;
    let mut v37540: u32 = (v37539 as u64
        & 96 as u64 as u64) as u32;
    let mut v37541: u32 = (v37538 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v37542: u32 = (v37541 as u64).wrapping_sub(v37540 as u64)
        as u32;
    let mut v37543: u32 = (v37542 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v37544: u32 = ((v37543 as u64) << 1 as u64)
        as u32;
    let mut v37545: u32 = (v37544 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v37546: u32 = (v37543 as u64).wrapping_sub(v37545 as u64)
        as u32;
    let mut v37547: u32 = (v37546 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v37548: u32 = (v37547 as u64
        ^ 428247287 as u64 as u64) as u32;
    let mut v37549: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v37550: u32 = v37549 as u32;
    let mut v37551: u32 = (v37548 as u64 & v37550 as u64) as u32;
    let mut v37552: u32 = ((v37551 as u64) << 1 as u64)
        as u32;
    let mut v37553: u32 = (v37552 as u64
        & 206 as u64 as u64) as u32;
    let mut v37554: u32 = (v37551 as u64).wrapping_sub(v37553 as u64)
        as u32;
    let mut v37555: u8 = v37554 as u8;
    let mut v37556: u8 = (v37555 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v37557: u8 = (v37556 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v37558: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v37559: u8 = v37558 as u8;
    let mut v37560: u8 = (v37559 as u64
        & 31 as u64 as u64) as u8;
    let mut v37561: u8 = (v37557 as u64 >> v37560 as i32)
        as u8;
    let mut v37562: u64 = v37535 << 3 as u64;
    let mut v37563: u64 = v37562.wrapping_add((*s).v84);
    let mut v37564: u64 = profile_read((*s).ctx, v37563, 8 as u64);
    let mut v37565: u8 = ((v37561 as u64) << 1 as u64)
        as u8;
    let mut v37566: u8 = v37547 as u8;
    let mut v37567: u8 = (v37566 as u64
        ^ 247 as u64 as u64) as u8;
    let mut v37568: u8 = (v37565 as u64
        & 20 as u64 as u64) as u8;
    let mut v37569: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v37570: u8 = v37569 as u8;
    let mut v37571: u8 = (v37570 as u64
        & 31 as u64 as u64) as u8;
    let mut v37572: u8 = ((v37567 as u64) << v37571 as i32)
        as u8;
    let mut v37573: u8 = ((v37572 as u64) << 1 as u64)
        as u8;
    let mut v37574: u8 = (v37573 as u64
        & 100 as u64 as u64) as u8;
    let mut v37575: u64 = v37564
        .wrapping_add(18446744072017982686 as u64 as u64);
    let mut v37576: u64 = profile_read((*s).ctx, v37575, 4 as u64);
    let mut v37577: u32 = v37576 as u32;
    let mut v37578: u32 = (v37577 as u64
        ^ 2885863465 as u64 as u64) as u32;
    let mut v37579: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v37580: u32 = v37579 as u32;
    let mut v37581: u32 = (v37578 as u64 & v37580 as u64) as u32;
    let mut v37582: u32 = ((v37581 as u64) << 1 as u64)
        as u32;
    let mut v37583: u32 = (v37582 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v37584: u32 = (v37581 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v37585: u32 = (v37584 as u64).wrapping_sub(v37583 as u64)
        as u32;
    let mut v37586: u8 = (v37561 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v37587: u8 = (v37586 as u64).wrapping_sub(v37568 as u64)
        as u8;
    let mut v37588: u8 = (v37572 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v37589: u8 = (v37588 as u64).wrapping_sub(v37574 as u64)
        as u8;
    let mut v37590: u32 = (v37585 as u64 >> 1 as u64)
        as u32;
    let mut v37591: u8 = (v37589 as u64 ^ v37587 as u64) as u8;
    let mut v37592: u8 = (v37591 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v37593: u8 = (v37592 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v37594: u32 = v37593 as u32;
    let mut v37595: u64 = v37593 as u64;
    let mut v37596: u32 = (v37594 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v37597: u32 = ((v37594 as u64) << 1 as u64)
        as u32;
    let mut v37598: u32 = (v37597 as u64
        & 500 as u64 as u64) as u32;
    let mut v37599: u32 = (v37596 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v37600: u32 = (v37599 as u64).wrapping_add(v37598 as u64)
        as u32;
    let mut v37601: u64 = v37600 as u64;
    let mut v37602: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37603: u32 = (v37590 as u64 ^ v37577 as u64) as u32;
    let mut v37604: u32 = (v37603 as u64
        ^ 2724496961 as u64 as u64) as u32;
    let mut v37605: u64 = v37595 << 2 as u64;
    let mut v37606: u64 = v37605.wrapping_add(v37602);
    profile_write((*s).ctx, v37606, 4 as u64, v37601);
    let mut v37608: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v37609: u32 = v37608 as u32;
    let mut v37610: u32 = (v37604 as u64 & v37609 as u64) as u32;
    let mut v37611: u32 = ((v37610 as u64) << 1 as u64)
        as u32;
    let mut v37612: u32 = (v37611 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v37613: u32 = (v37610 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v37614: u32 = (v37613 as u64).wrapping_sub(v37612 as u64)
        as u32;
    let mut v37615: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v37616: u32 = v37615 as u32;
    let mut v37617: u32 = (v37604 as u64 & v37616 as u64) as u32;
    let mut v37618: u32 = ((v37617 as u64) << 1 as u64)
        as u32;
    let mut v37619: u32 = (v37618 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v37620: u32 = (v37617 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v37621: u32 = (v37620 as u64).wrapping_sub(v37619 as u64)
        as u32;
    let mut v37622: u32 = (v37614 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v37623: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v37624: u32 = v37623 as u32;
    let mut v37625: u32 = (v37624 as u64
        & 31 as u64 as u64) as u32;
    let mut v37626: u32 = ((v37622 as u64) << v37625) as u32;
    let mut v37627: u32 = ((v37626 as u64) << 1 as u64)
        as u32;
    let mut v37628: u32 = (v37627 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v37629: u32 = (v37621 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v37630: u32 = (v37626 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v37631: u32 = (v37630 as u64).wrapping_sub(v37628 as u64)
        as u32;
    let mut v37632: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v37633: u32 = v37632 as u32;
    let mut v37634: u32 = (v37633 as u64
        & 31 as u64 as u64) as u32;
    let mut v37635: u32 = (v37629 as u64 >> v37634) as u32;
    let mut v37636: u32 = ((v37635 as u64) << 1 as u64)
        as u32;
    let mut v37637: u32 = (v37636 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v37638: u32 = (v37635 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v37639: u32 = (v37638 as u64).wrapping_sub(v37637 as u64)
        as u32;
    let mut v37640: u32 = (v37639 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v37641: u32 = (v37631 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v37642: u32 = (v37641 as u64 | v37640 as u64) as u32;
    let mut v37643: u32 = ((v37642 as u64) << 1 as u64)
        as u32;
    let mut v37644: u32 = (v37643 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v37645: u32 = (v37642 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v37646: u32 = (v37645 as u64).wrapping_sub(v37644 as u64)
        as u32;
    let mut v37647: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v37648: u64 = v37647 ^ (*s).v14059;
    let mut v37649: u32 = v37648 as u32;
    let mut v37650: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37651: u64 = v37605.wrapping_add(v37650);
    let mut v37652: u64 = profile_read((*s).ctx, v37651, 1 as u64);
    let mut v37653: u32 = (v37646 as u64 ^ v37649 as u64) as u32;
    let mut v37654: u32 = (v37653 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v37655: u64 = v37654 as u64;
    let mut v37656: u64 = v37652 << 2 as u64;
    let mut v37657: u64 = v37656 & 1020 as u64 as u64;
    let mut v37658: u64 = v37657.wrapping_add(v37650);
    profile_write((*s).ctx, v37658, 4 as u64, v37655);
    let mut v37660: u64 = (*s)
        .v14058
        .wrapping_add(368 as u64 as u64);
    let mut v37661: u64 = profile_read((*s).ctx, v37660, 4 as u64);
    let mut v37662: u64 = v37661 ^ (*s).v14157;
    let mut v37663: u32 = v37662 as u32;
    let mut v37664: u32 = (v37663 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v37665: u64 = v37664 as u64;
    let mut v37666: u64 = v37525
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v37666);
    let mut v37668: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v37669: u32 = (v37531 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v37670: u64 = v37605.wrapping_add(v37668);
    profile_write((*s).ctx, v37670, 4 as u64, v37665);
    let mut v37672: u64 = v37669 as i32 as u64;
    let mut v37673: u64 = v37672 << 2 as u64;
    let mut v37674: u64 = v37673.wrapping_add((*s).v61);
    let mut v37675: u64 = profile_read((*s).ctx, v37674, 4 as u64);
    let mut v37676: u64 = v37675
        & 4294967295 as u64 as u64;
    let mut v37677: u8 = ((v37676 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v37677 != 0 {
        return 175 as u32
    } else {
        (*s).v68 = 197850 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_175(mut s: *mut forward_state) -> u32 {
    let mut v37679: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v37680: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v37681: u32 = v37680 as u32;
    let mut v37682: u32 = (v37681 as u64
        & 155 as u64 as u64) as u32;
    let mut v37683: u32 = ((v37681 as u64) << 1 as u64)
        as u32;
    let mut v37684: u32 = (v37683 as u64
        & 18 as u64 as u64) as u32;
    let mut v37685: u32 = v37679 as u32;
    let mut v37686: u32 = (v37685 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v37687: u32 = (v37682 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v37688: u32 = (v37687 as u64).wrapping_sub(v37684 as u64)
        as u32;
    let mut v37689: u64 = v37686 as i32 as u64;
    let mut v37690: u32 = (v37688 as u64 >> 1 as u64)
        as u32;
    let mut v37691: u32 = (v37690 as u64
        & 127 as u64 as u64) as u32;
    let mut v37692: u32 = (v37691 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v37693: u32 = ((v37692 as u64) << 1 as u64)
        as u32;
    let mut v37694: u32 = (v37693 as u64
        & 96 as u64 as u64) as u32;
    let mut v37695: u32 = (v37692 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v37696: u32 = (v37695 as u64).wrapping_sub(v37694 as u64)
        as u32;
    let mut v37697: u32 = (v37696 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v37698: u32 = ((v37697 as u64) << 1 as u64)
        as u32;
    let mut v37699: u32 = (v37698 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v37700: u32 = (v37697 as u64).wrapping_sub(v37699 as u64)
        as u32;
    let mut v37701: u32 = (v37700 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v37702: u32 = (v37701 as u64
        ^ 428247286 as u64 as u64) as u32;
    let mut v37703: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v37704: u32 = v37703 as u32;
    let mut v37705: u32 = (v37702 as u64 & v37704 as u64) as u32;
    let mut v37706: u32 = ((v37705 as u64) << 1 as u64)
        as u32;
    let mut v37707: u32 = (v37706 as u64
        & 206 as u64 as u64) as u32;
    let mut v37708: u32 = (v37705 as u64).wrapping_sub(v37707 as u64)
        as u32;
    let mut v37709: u8 = v37708 as u8;
    let mut v37710: u8 = (v37709 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v37711: u8 = (v37710 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v37712: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v37713: u8 = v37712 as u8;
    let mut v37714: u8 = (v37713 as u64
        & 31 as u64 as u64) as u8;
    let mut v37715: u8 = (v37711 as u64 >> v37714 as i32)
        as u8;
    let mut v37716: u64 = v37689 << 3 as u64;
    let mut v37717: u64 = v37716.wrapping_add((*s).v84);
    let mut v37718: u64 = profile_read((*s).ctx, v37717, 8 as u64);
    let mut v37719: u8 = ((v37715 as u64) << 1 as u64)
        as u8;
    let mut v37720: u8 = v37701 as u8;
    let mut v37721: u8 = (v37720 as u64
        ^ 246 as u64 as u64) as u8;
    let mut v37722: u8 = (v37719 as u64
        & 20 as u64 as u64) as u8;
    let mut v37723: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v37724: u8 = v37723 as u8;
    let mut v37725: u8 = (v37724 as u64
        & 31 as u64 as u64) as u8;
    let mut v37726: u8 = ((v37721 as u64) << v37725 as i32)
        as u8;
    let mut v37727: u8 = ((v37726 as u64) << 1 as u64)
        as u8;
    let mut v37728: u8 = (v37727 as u64
        & 100 as u64 as u64) as u8;
    let mut v37729: u64 = v37718
        .wrapping_add(18446744072017982682 as u64 as u64);
    let mut v37730: u64 = profile_read((*s).ctx, v37729, 4 as u64);
    let mut v37731: u32 = v37730 as u32;
    let mut v37732: u32 = (v37731 as u64
        ^ 2885863464 as u64 as u64) as u32;
    let mut v37733: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v37734: u32 = v37733 as u32;
    let mut v37735: u32 = (v37732 as u64 & v37734 as u64) as u32;
    let mut v37736: u32 = ((v37735 as u64) << 1 as u64)
        as u32;
    let mut v37737: u32 = (v37736 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v37738: u32 = (v37735 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v37739: u32 = (v37738 as u64).wrapping_sub(v37737 as u64)
        as u32;
    let mut v37740: u8 = (v37715 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v37741: u8 = (v37740 as u64).wrapping_sub(v37722 as u64)
        as u8;
    let mut v37742: u8 = (v37726 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v37743: u8 = (v37742 as u64).wrapping_sub(v37728 as u64)
        as u8;
    let mut v37744: u32 = (v37739 as u64 >> 1 as u64)
        as u32;
    let mut v37745: u8 = (v37743 as u64 ^ v37741 as u64) as u8;
    let mut v37746: u8 = (v37745 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v37747: u8 = (v37746 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v37748: u32 = v37747 as u32;
    let mut v37749: u64 = v37747 as u64;
    let mut v37750: u32 = (v37748 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v37751: u32 = ((v37748 as u64) << 1 as u64)
        as u32;
    let mut v37752: u32 = (v37751 as u64
        & 500 as u64 as u64) as u32;
    let mut v37753: u32 = (v37750 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v37754: u32 = (v37753 as u64).wrapping_add(v37752 as u64)
        as u32;
    let mut v37755: u64 = v37754 as u64;
    let mut v37756: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37757: u32 = (v37744 as u64 ^ v37731 as u64) as u32;
    let mut v37758: u32 = (v37757 as u64
        ^ 2724496960 as u64 as u64) as u32;
    let mut v37759: u64 = v37749 << 2 as u64;
    let mut v37760: u64 = v37759.wrapping_add(v37756);
    profile_write((*s).ctx, v37760, 4 as u64, v37755);
    let mut v37762: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v37763: u32 = v37762 as u32;
    let mut v37764: u32 = (v37758 as u64 & v37763 as u64) as u32;
    let mut v37765: u32 = ((v37764 as u64) << 1 as u64)
        as u32;
    let mut v37766: u32 = (v37765 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v37767: u32 = (v37764 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v37768: u32 = (v37767 as u64).wrapping_sub(v37766 as u64)
        as u32;
    let mut v37769: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v37770: u32 = v37769 as u32;
    let mut v37771: u32 = (v37758 as u64 & v37770 as u64) as u32;
    let mut v37772: u32 = ((v37771 as u64) << 1 as u64)
        as u32;
    let mut v37773: u32 = (v37772 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v37774: u32 = (v37771 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v37775: u32 = (v37774 as u64).wrapping_sub(v37773 as u64)
        as u32;
    let mut v37776: u32 = (v37768 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v37777: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v37778: u32 = v37777 as u32;
    let mut v37779: u32 = (v37778 as u64
        & 31 as u64 as u64) as u32;
    let mut v37780: u32 = ((v37776 as u64) << v37779) as u32;
    let mut v37781: u32 = ((v37780 as u64) << 1 as u64)
        as u32;
    let mut v37782: u32 = (v37781 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v37783: u32 = (v37775 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v37784: u32 = (v37780 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v37785: u32 = (v37784 as u64).wrapping_sub(v37782 as u64)
        as u32;
    let mut v37786: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v37787: u32 = v37786 as u32;
    let mut v37788: u32 = (v37787 as u64
        & 31 as u64 as u64) as u32;
    let mut v37789: u32 = (v37783 as u64 >> v37788) as u32;
    let mut v37790: u32 = ((v37789 as u64) << 1 as u64)
        as u32;
    let mut v37791: u32 = (v37790 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v37792: u32 = (v37789 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v37793: u32 = (v37792 as u64).wrapping_sub(v37791 as u64)
        as u32;
    let mut v37794: u32 = (v37793 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v37795: u32 = (v37785 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v37796: u32 = (v37795 as u64 | v37794 as u64) as u32;
    let mut v37797: u32 = ((v37796 as u64) << 1 as u64)
        as u32;
    let mut v37798: u32 = (v37797 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v37799: u32 = (v37796 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v37800: u32 = (v37799 as u64).wrapping_sub(v37798 as u64)
        as u32;
    let mut v37801: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v37802: u64 = v37801 ^ (*s).v14059;
    let mut v37803: u32 = v37802 as u32;
    let mut v37804: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37805: u64 = v37759.wrapping_add(v37804);
    let mut v37806: u64 = profile_read((*s).ctx, v37805, 1 as u64);
    let mut v37807: u32 = (v37800 as u64 ^ v37803 as u64) as u32;
    let mut v37808: u32 = (v37807 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v37809: u64 = v37808 as u64;
    let mut v37810: u64 = v37806 << 2 as u64;
    let mut v37811: u64 = v37810 & 1020 as u64 as u64;
    let mut v37812: u64 = v37811.wrapping_add(v37804);
    profile_write((*s).ctx, v37812, 4 as u64, v37809);
    let mut v37814: u64 = (*s)
        .v14058
        .wrapping_add(372 as u64 as u64);
    let mut v37815: u64 = profile_read((*s).ctx, v37814, 4 as u64);
    let mut v37816: u64 = v37815 ^ (*s).v14157;
    let mut v37817: u32 = v37816 as u32;
    let mut v37818: u32 = (v37817 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v37819: u64 = v37818 as u64;
    let mut v37820: u64 = v37679
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v37820);
    let mut v37822: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v37823: u32 = (v37685 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v37824: u64 = v37759.wrapping_add(v37822);
    profile_write((*s).ctx, v37824, 4 as u64, v37819);
    let mut v37826: u64 = v37823 as i32 as u64;
    let mut v37827: u64 = v37826 << 2 as u64;
    let mut v37828: u64 = v37827.wrapping_add((*s).v61);
    let mut v37829: u64 = profile_read((*s).ctx, v37828, 4 as u64);
    let mut v37830: u64 = v37829
        & 4294967295 as u64 as u64;
    let mut v37831: u8 = ((v37830 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v37831 != 0 {
        return 176 as u32
    } else {
        (*s).v68 = 198002 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_176(mut s: *mut forward_state) -> u32 {
    let mut v37833: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v37834: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v37835: u32 = v37834 as u32;
    let mut v37836: u32 = (v37835 as u64
        & 156 as u64 as u64) as u32;
    let mut v37837: u32 = ((v37835 as u64) << 1 as u64)
        as u32;
    let mut v37838: u32 = (v37837 as u64
        & 24 as u64 as u64) as u32;
    let mut v37839: u32 = v37833 as u32;
    let mut v37840: u32 = (v37839 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v37841: u32 = (v37836 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v37842: u32 = (v37841 as u64).wrapping_sub(v37838 as u64)
        as u32;
    let mut v37843: u64 = v37840 as i32 as u64;
    let mut v37844: u32 = (v37842 as u64 >> 1 as u64)
        as u32;
    let mut v37845: u32 = (v37844 as u64
        & 126 as u64 as u64) as u32;
    let mut v37846: u32 = (v37845 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v37847: u32 = ((v37846 as u64) << 1 as u64)
        as u32;
    let mut v37848: u32 = (v37847 as u64
        & 96 as u64 as u64) as u32;
    let mut v37849: u32 = (v37846 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v37850: u32 = (v37849 as u64).wrapping_sub(v37848 as u64)
        as u32;
    let mut v37851: u32 = (v37850 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v37852: u32 = ((v37851 as u64) << 1 as u64)
        as u32;
    let mut v37853: u32 = (v37852 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v37854: u32 = (v37851 as u64).wrapping_sub(v37853 as u64)
        as u32;
    let mut v37855: u32 = (v37854 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v37856: u32 = (v37855 as u64
        ^ 428247281 as u64 as u64) as u32;
    let mut v37857: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v37858: u32 = v37857 as u32;
    let mut v37859: u32 = (v37856 as u64 & v37858 as u64) as u32;
    let mut v37860: u32 = ((v37859 as u64) << 1 as u64)
        as u32;
    let mut v37861: u32 = (v37860 as u64
        & 206 as u64 as u64) as u32;
    let mut v37862: u32 = (v37859 as u64).wrapping_sub(v37861 as u64)
        as u32;
    let mut v37863: u8 = v37862 as u8;
    let mut v37864: u8 = (v37863 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v37865: u8 = (v37864 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v37866: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v37867: u8 = v37866 as u8;
    let mut v37868: u8 = (v37867 as u64
        & 31 as u64 as u64) as u8;
    let mut v37869: u8 = (v37865 as u64 >> v37868 as i32)
        as u8;
    let mut v37870: u64 = v37843 << 3 as u64;
    let mut v37871: u64 = v37870.wrapping_add((*s).v84);
    let mut v37872: u64 = profile_read((*s).ctx, v37871, 8 as u64);
    let mut v37873: u8 = ((v37869 as u64) << 1 as u64)
        as u8;
    let mut v37874: u8 = v37855 as u8;
    let mut v37875: u8 = (v37874 as u64
        ^ 241 as u64 as u64) as u8;
    let mut v37876: u8 = (v37873 as u64
        & 20 as u64 as u64) as u8;
    let mut v37877: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v37878: u8 = v37877 as u8;
    let mut v37879: u8 = (v37878 as u64
        & 31 as u64 as u64) as u8;
    let mut v37880: u8 = ((v37875 as u64) << v37879 as i32)
        as u8;
    let mut v37881: u8 = ((v37880 as u64) << 1 as u64)
        as u8;
    let mut v37882: u8 = (v37881 as u64
        & 100 as u64 as u64) as u8;
    let mut v37883: u64 = v37872
        .wrapping_add(18446744072017982678 as u64 as u64);
    let mut v37884: u64 = profile_read((*s).ctx, v37883, 4 as u64);
    let mut v37885: u32 = v37884 as u32;
    let mut v37886: u32 = (v37885 as u64
        ^ 2885863471 as u64 as u64) as u32;
    let mut v37887: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v37888: u32 = v37887 as u32;
    let mut v37889: u32 = (v37886 as u64 & v37888 as u64) as u32;
    let mut v37890: u32 = ((v37889 as u64) << 1 as u64)
        as u32;
    let mut v37891: u32 = (v37890 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v37892: u32 = (v37889 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v37893: u32 = (v37892 as u64).wrapping_sub(v37891 as u64)
        as u32;
    let mut v37894: u8 = (v37869 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v37895: u8 = (v37894 as u64).wrapping_sub(v37876 as u64)
        as u8;
    let mut v37896: u8 = (v37880 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v37897: u8 = (v37896 as u64).wrapping_sub(v37882 as u64)
        as u8;
    let mut v37898: u32 = (v37893 as u64 >> 1 as u64)
        as u32;
    let mut v37899: u8 = (v37897 as u64 ^ v37895 as u64) as u8;
    let mut v37900: u8 = (v37899 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v37901: u8 = (v37900 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v37902: u32 = v37901 as u32;
    let mut v37903: u64 = v37901 as u64;
    let mut v37904: u32 = (v37902 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v37905: u32 = ((v37902 as u64) << 1 as u64)
        as u32;
    let mut v37906: u32 = (v37905 as u64
        & 500 as u64 as u64) as u32;
    let mut v37907: u32 = (v37904 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v37908: u32 = (v37907 as u64).wrapping_add(v37906 as u64)
        as u32;
    let mut v37909: u64 = v37908 as u64;
    let mut v37910: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37911: u32 = (v37898 as u64 ^ v37885 as u64) as u32;
    let mut v37912: u32 = (v37911 as u64
        ^ 2724496967 as u64 as u64) as u32;
    let mut v37913: u64 = v37903 << 2 as u64;
    let mut v37914: u64 = v37913.wrapping_add(v37910);
    profile_write((*s).ctx, v37914, 4 as u64, v37909);
    let mut v37916: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v37917: u32 = v37916 as u32;
    let mut v37918: u32 = (v37912 as u64 & v37917 as u64) as u32;
    let mut v37919: u32 = ((v37918 as u64) << 1 as u64)
        as u32;
    let mut v37920: u32 = (v37919 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v37921: u32 = (v37918 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v37922: u32 = (v37921 as u64).wrapping_sub(v37920 as u64)
        as u32;
    let mut v37923: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v37924: u32 = v37923 as u32;
    let mut v37925: u32 = (v37912 as u64 & v37924 as u64) as u32;
    let mut v37926: u32 = ((v37925 as u64) << 1 as u64)
        as u32;
    let mut v37927: u32 = (v37926 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v37928: u32 = (v37925 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v37929: u32 = (v37928 as u64).wrapping_sub(v37927 as u64)
        as u32;
    let mut v37930: u32 = (v37922 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v37931: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v37932: u32 = v37931 as u32;
    let mut v37933: u32 = (v37932 as u64
        & 31 as u64 as u64) as u32;
    let mut v37934: u32 = ((v37930 as u64) << v37933) as u32;
    let mut v37935: u32 = ((v37934 as u64) << 1 as u64)
        as u32;
    let mut v37936: u32 = (v37935 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v37937: u32 = (v37929 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v37938: u32 = (v37934 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v37939: u32 = (v37938 as u64).wrapping_sub(v37936 as u64)
        as u32;
    let mut v37940: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v37941: u32 = v37940 as u32;
    let mut v37942: u32 = (v37941 as u64
        & 31 as u64 as u64) as u32;
    let mut v37943: u32 = (v37937 as u64 >> v37942) as u32;
    let mut v37944: u32 = ((v37943 as u64) << 1 as u64)
        as u32;
    let mut v37945: u32 = (v37944 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v37946: u32 = (v37943 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v37947: u32 = (v37946 as u64).wrapping_sub(v37945 as u64)
        as u32;
    let mut v37948: u32 = (v37947 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v37949: u32 = (v37939 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v37950: u32 = (v37949 as u64 | v37948 as u64) as u32;
    let mut v37951: u32 = ((v37950 as u64) << 1 as u64)
        as u32;
    let mut v37952: u32 = (v37951 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v37953: u32 = (v37950 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v37954: u32 = (v37953 as u64).wrapping_sub(v37952 as u64)
        as u32;
    let mut v37955: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v37956: u64 = v37955 ^ (*s).v14059;
    let mut v37957: u32 = v37956 as u32;
    let mut v37958: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v37959: u64 = v37913.wrapping_add(v37958);
    let mut v37960: u64 = profile_read((*s).ctx, v37959, 1 as u64);
    let mut v37961: u32 = (v37954 as u64 ^ v37957 as u64) as u32;
    let mut v37962: u32 = (v37961 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v37963: u64 = v37962 as u64;
    let mut v37964: u64 = v37960 << 2 as u64;
    let mut v37965: u64 = v37964 & 1020 as u64 as u64;
    let mut v37966: u64 = v37965.wrapping_add(v37958);
    profile_write((*s).ctx, v37966, 4 as u64, v37963);
    let mut v37968: u64 = (*s)
        .v14058
        .wrapping_add(360 as u64 as u64);
    let mut v37969: u64 = profile_read((*s).ctx, v37968, 4 as u64);
    let mut v37970: u64 = v37969 ^ (*s).v14157;
    let mut v37971: u32 = v37970 as u32;
    let mut v37972: u32 = (v37971 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v37973: u64 = v37972 as u64;
    let mut v37974: u64 = v37833
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v37974);
    let mut v37976: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v37977: u32 = (v37839 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v37978: u64 = v37913.wrapping_add(v37976);
    profile_write((*s).ctx, v37978, 4 as u64, v37973);
    let mut v37980: u64 = v37977 as i32 as u64;
    let mut v37981: u64 = v37980 << 2 as u64;
    let mut v37982: u64 = v37981.wrapping_add((*s).v61);
    let mut v37983: u64 = profile_read((*s).ctx, v37982, 4 as u64);
    let mut v37984: u64 = v37983
        & 4294967295 as u64 as u64;
    let mut v37985: u8 = ((v37984 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v37985 != 0 {
        return 177 as u32
    } else {
        (*s).v68 = 198154 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_177(mut s: *mut forward_state) -> u32 {
    let mut v37987: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v37988: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v37989: u32 = v37988 as u32;
    let mut v37990: u32 = (v37989 as u64
        & 157 as u64 as u64) as u32;
    let mut v37991: u32 = ((v37989 as u64) << 1 as u64)
        as u32;
    let mut v37992: u32 = (v37991 as u64
        & 26 as u64 as u64) as u32;
    let mut v37993: u32 = v37987 as u32;
    let mut v37994: u32 = (v37993 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v37995: u32 = (v37990 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v37996: u32 = (v37995 as u64).wrapping_sub(v37992 as u64)
        as u32;
    let mut v37997: u64 = v37994 as i32 as u64;
    let mut v37998: u32 = (v37996 as u64 >> 1 as u64)
        as u32;
    let mut v37999: u32 = (v37998 as u64
        & 127 as u64 as u64) as u32;
    let mut v38000: u32 = (v37999 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v38001: u32 = ((v38000 as u64) << 1 as u64)
        as u32;
    let mut v38002: u32 = (v38001 as u64
        & 96 as u64 as u64) as u32;
    let mut v38003: u32 = (v38000 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v38004: u32 = (v38003 as u64).wrapping_sub(v38002 as u64)
        as u32;
    let mut v38005: u32 = (v38004 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v38006: u32 = ((v38005 as u64) << 1 as u64)
        as u32;
    let mut v38007: u32 = (v38006 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v38008: u32 = (v38005 as u64).wrapping_sub(v38007 as u64)
        as u32;
    let mut v38009: u32 = (v38008 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v38010: u32 = (v38009 as u64
        ^ 428247280 as u64 as u64) as u32;
    let mut v38011: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v38012: u32 = v38011 as u32;
    let mut v38013: u32 = (v38010 as u64 & v38012 as u64) as u32;
    let mut v38014: u32 = ((v38013 as u64) << 1 as u64)
        as u32;
    let mut v38015: u32 = (v38014 as u64
        & 206 as u64 as u64) as u32;
    let mut v38016: u32 = (v38013 as u64).wrapping_sub(v38015 as u64)
        as u32;
    let mut v38017: u8 = v38016 as u8;
    let mut v38018: u8 = (v38017 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v38019: u8 = (v38018 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v38020: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v38021: u8 = v38020 as u8;
    let mut v38022: u8 = (v38021 as u64
        & 31 as u64 as u64) as u8;
    let mut v38023: u8 = (v38019 as u64 >> v38022 as i32)
        as u8;
    let mut v38024: u64 = v37997 << 3 as u64;
    let mut v38025: u64 = v38024.wrapping_add((*s).v84);
    let mut v38026: u64 = profile_read((*s).ctx, v38025, 8 as u64);
    let mut v38027: u8 = ((v38023 as u64) << 1 as u64)
        as u8;
    let mut v38028: u8 = v38009 as u8;
    let mut v38029: u8 = (v38028 as u64
        ^ 240 as u64 as u64) as u8;
    let mut v38030: u8 = (v38027 as u64
        & 20 as u64 as u64) as u8;
    let mut v38031: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v38032: u8 = v38031 as u8;
    let mut v38033: u8 = (v38032 as u64
        & 31 as u64 as u64) as u8;
    let mut v38034: u8 = ((v38029 as u64) << v38033 as i32)
        as u8;
    let mut v38035: u8 = ((v38034 as u64) << 1 as u64)
        as u8;
    let mut v38036: u8 = (v38035 as u64
        & 100 as u64 as u64) as u8;
    let mut v38037: u64 = v38026
        .wrapping_add(18446744072017982674 as u64 as u64);
    let mut v38038: u64 = profile_read((*s).ctx, v38037, 4 as u64);
    let mut v38039: u32 = v38038 as u32;
    let mut v38040: u32 = (v38039 as u64
        ^ 2885863470 as u64 as u64) as u32;
    let mut v38041: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v38042: u32 = v38041 as u32;
    let mut v38043: u32 = (v38040 as u64 & v38042 as u64) as u32;
    let mut v38044: u32 = ((v38043 as u64) << 1 as u64)
        as u32;
    let mut v38045: u32 = (v38044 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v38046: u32 = (v38043 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v38047: u32 = (v38046 as u64).wrapping_sub(v38045 as u64)
        as u32;
    let mut v38048: u8 = (v38023 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v38049: u8 = (v38048 as u64).wrapping_sub(v38030 as u64)
        as u8;
    let mut v38050: u8 = (v38034 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v38051: u8 = (v38050 as u64).wrapping_sub(v38036 as u64)
        as u8;
    let mut v38052: u32 = (v38047 as u64 >> 1 as u64)
        as u32;
    let mut v38053: u8 = (v38051 as u64 ^ v38049 as u64) as u8;
    let mut v38054: u8 = (v38053 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v38055: u8 = (v38054 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v38056: u32 = v38055 as u32;
    let mut v38057: u64 = v38055 as u64;
    let mut v38058: u32 = (v38056 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v38059: u32 = ((v38056 as u64) << 1 as u64)
        as u32;
    let mut v38060: u32 = (v38059 as u64
        & 500 as u64 as u64) as u32;
    let mut v38061: u32 = (v38058 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v38062: u32 = (v38061 as u64).wrapping_add(v38060 as u64)
        as u32;
    let mut v38063: u64 = v38062 as u64;
    let mut v38064: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38065: u32 = (v38052 as u64 ^ v38039 as u64) as u32;
    let mut v38066: u32 = (v38065 as u64
        ^ 2724496966 as u64 as u64) as u32;
    let mut v38067: u64 = v38057 << 2 as u64;
    let mut v38068: u64 = v38067.wrapping_add(v38064);
    profile_write((*s).ctx, v38068, 4 as u64, v38063);
    let mut v38070: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v38071: u32 = v38070 as u32;
    let mut v38072: u32 = (v38066 as u64 & v38071 as u64) as u32;
    let mut v38073: u32 = ((v38072 as u64) << 1 as u64)
        as u32;
    let mut v38074: u32 = (v38073 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v38075: u32 = (v38072 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v38076: u32 = (v38075 as u64).wrapping_sub(v38074 as u64)
        as u32;
    let mut v38077: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v38078: u32 = v38077 as u32;
    let mut v38079: u32 = (v38066 as u64 & v38078 as u64) as u32;
    let mut v38080: u32 = ((v38079 as u64) << 1 as u64)
        as u32;
    let mut v38081: u32 = (v38080 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v38082: u32 = (v38079 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v38083: u32 = (v38082 as u64).wrapping_sub(v38081 as u64)
        as u32;
    let mut v38084: u32 = (v38076 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v38085: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v38086: u32 = v38085 as u32;
    let mut v38087: u32 = (v38086 as u64
        & 31 as u64 as u64) as u32;
    let mut v38088: u32 = ((v38084 as u64) << v38087) as u32;
    let mut v38089: u32 = ((v38088 as u64) << 1 as u64)
        as u32;
    let mut v38090: u32 = (v38089 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v38091: u32 = (v38083 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v38092: u32 = (v38088 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v38093: u32 = (v38092 as u64).wrapping_sub(v38090 as u64)
        as u32;
    let mut v38094: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v38095: u32 = v38094 as u32;
    let mut v38096: u32 = (v38095 as u64
        & 31 as u64 as u64) as u32;
    let mut v38097: u32 = (v38091 as u64 >> v38096) as u32;
    let mut v38098: u32 = ((v38097 as u64) << 1 as u64)
        as u32;
    let mut v38099: u32 = (v38098 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v38100: u32 = (v38097 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v38101: u32 = (v38100 as u64).wrapping_sub(v38099 as u64)
        as u32;
    let mut v38102: u32 = (v38101 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v38103: u32 = (v38093 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v38104: u32 = (v38103 as u64 | v38102 as u64) as u32;
    let mut v38105: u32 = ((v38104 as u64) << 1 as u64)
        as u32;
    let mut v38106: u32 = (v38105 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v38107: u32 = (v38104 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v38108: u32 = (v38107 as u64).wrapping_sub(v38106 as u64)
        as u32;
    let mut v38109: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v38110: u64 = v38109 ^ (*s).v14059;
    let mut v38111: u32 = v38110 as u32;
    let mut v38112: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38113: u64 = v38067.wrapping_add(v38112);
    let mut v38114: u64 = profile_read((*s).ctx, v38113, 1 as u64);
    let mut v38115: u32 = (v38108 as u64 ^ v38111 as u64) as u32;
    let mut v38116: u32 = (v38115 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v38117: u64 = v38116 as u64;
    let mut v38118: u64 = v38114 << 2 as u64;
    let mut v38119: u64 = v38118 & 1020 as u64 as u64;
    let mut v38120: u64 = v38119.wrapping_add(v38112);
    profile_write((*s).ctx, v38120, 4 as u64, v38117);
    let mut v38122: u64 = (*s)
        .v14058
        .wrapping_add(364 as u64 as u64);
    let mut v38123: u64 = profile_read((*s).ctx, v38122, 4 as u64);
    let mut v38124: u64 = v38123 ^ (*s).v14157;
    let mut v38125: u32 = v38124 as u32;
    let mut v38126: u32 = (v38125 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v38127: u64 = v38126 as u64;
    let mut v38128: u64 = v37987
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v38128);
    let mut v38130: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v38131: u32 = (v37993 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v38132: u64 = v38067.wrapping_add(v38130);
    profile_write((*s).ctx, v38132, 4 as u64, v38127);
    let mut v38134: u64 = v38131 as i32 as u64;
    let mut v38135: u64 = v38134 << 2 as u64;
    let mut v38136: u64 = v38135.wrapping_add((*s).v61);
    let mut v38137: u64 = profile_read((*s).ctx, v38136, 4 as u64);
    let mut v38138: u64 = v38137
        & 4294967295 as u64 as u64;
    let mut v38139: u8 = ((v38138 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v38139 != 0 {
        return 178 as u32
    } else {
        (*s).v68 = 198306 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_178(mut s: *mut forward_state) -> u32 {
    let mut v38141: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v38142: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v38143: u32 = v38142 as u32;
    let mut v38144: u32 = (v38143 as u64
        & 158 as u64 as u64) as u32;
    let mut v38145: u32 = ((v38143 as u64) << 1 as u64)
        as u32;
    let mut v38146: u32 = (v38145 as u64
        & 24 as u64 as u64) as u32;
    let mut v38147: u32 = v38141 as u32;
    let mut v38148: u32 = (v38147 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v38149: u32 = (v38144 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v38150: u32 = (v38149 as u64).wrapping_sub(v38146 as u64)
        as u32;
    let mut v38151: u64 = v38148 as i32 as u64;
    let mut v38152: u32 = (v38150 as u64 >> 1 as u64)
        as u32;
    let mut v38153: u32 = (v38152 as u64
        & 127 as u64 as u64) as u32;
    let mut v38154: u32 = (v38153 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v38155: u32 = ((v38154 as u64) << 1 as u64)
        as u32;
    let mut v38156: u32 = (v38155 as u64
        & 96 as u64 as u64) as u32;
    let mut v38157: u32 = (v38154 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v38158: u32 = (v38157 as u64).wrapping_sub(v38156 as u64)
        as u32;
    let mut v38159: u32 = (v38158 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v38160: u32 = ((v38159 as u64) << 1 as u64)
        as u32;
    let mut v38161: u32 = (v38160 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v38162: u32 = (v38159 as u64).wrapping_sub(v38161 as u64)
        as u32;
    let mut v38163: u32 = (v38162 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v38164: u32 = (v38163 as u64
        ^ 428247283 as u64 as u64) as u32;
    let mut v38165: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v38166: u32 = v38165 as u32;
    let mut v38167: u32 = (v38164 as u64 & v38166 as u64) as u32;
    let mut v38168: u32 = ((v38167 as u64) << 1 as u64)
        as u32;
    let mut v38169: u32 = (v38168 as u64
        & 206 as u64 as u64) as u32;
    let mut v38170: u32 = (v38167 as u64).wrapping_sub(v38169 as u64)
        as u32;
    let mut v38171: u8 = v38170 as u8;
    let mut v38172: u8 = (v38171 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v38173: u8 = (v38172 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v38174: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v38175: u8 = v38174 as u8;
    let mut v38176: u8 = (v38175 as u64
        & 31 as u64 as u64) as u8;
    let mut v38177: u8 = (v38173 as u64 >> v38176 as i32)
        as u8;
    let mut v38178: u64 = v38151 << 3 as u64;
    let mut v38179: u64 = v38178.wrapping_add((*s).v84);
    let mut v38180: u64 = profile_read((*s).ctx, v38179, 8 as u64);
    let mut v38181: u8 = ((v38177 as u64) << 1 as u64)
        as u8;
    let mut v38182: u8 = v38163 as u8;
    let mut v38183: u8 = (v38182 as u64
        ^ 243 as u64 as u64) as u8;
    let mut v38184: u8 = (v38181 as u64
        & 20 as u64 as u64) as u8;
    let mut v38185: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v38186: u8 = v38185 as u8;
    let mut v38187: u8 = (v38186 as u64
        & 31 as u64 as u64) as u8;
    let mut v38188: u8 = ((v38183 as u64) << v38187 as i32)
        as u8;
    let mut v38189: u8 = ((v38188 as u64) << 1 as u64)
        as u8;
    let mut v38190: u8 = (v38189 as u64
        & 100 as u64 as u64) as u8;
    let mut v38191: u64 = v38180
        .wrapping_add(18446744072017982670 as u64 as u64);
    let mut v38192: u64 = profile_read((*s).ctx, v38191, 4 as u64);
    let mut v38193: u32 = v38192 as u32;
    let mut v38194: u32 = (v38193 as u64
        ^ 2885863469 as u64 as u64) as u32;
    let mut v38195: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v38196: u32 = v38195 as u32;
    let mut v38197: u32 = (v38194 as u64 & v38196 as u64) as u32;
    let mut v38198: u32 = ((v38197 as u64) << 1 as u64)
        as u32;
    let mut v38199: u32 = (v38198 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v38200: u32 = (v38197 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v38201: u32 = (v38200 as u64).wrapping_sub(v38199 as u64)
        as u32;
    let mut v38202: u8 = (v38177 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v38203: u8 = (v38202 as u64).wrapping_sub(v38184 as u64)
        as u8;
    let mut v38204: u8 = (v38188 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v38205: u8 = (v38204 as u64).wrapping_sub(v38190 as u64)
        as u8;
    let mut v38206: u32 = (v38201 as u64 >> 1 as u64)
        as u32;
    let mut v38207: u8 = (v38205 as u64 ^ v38203 as u64) as u8;
    let mut v38208: u8 = (v38207 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v38209: u8 = (v38208 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v38210: u32 = v38209 as u32;
    let mut v38211: u64 = v38209 as u64;
    let mut v38212: u32 = (v38210 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v38213: u32 = ((v38210 as u64) << 1 as u64)
        as u32;
    let mut v38214: u32 = (v38213 as u64
        & 500 as u64 as u64) as u32;
    let mut v38215: u32 = (v38212 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v38216: u32 = (v38215 as u64).wrapping_add(v38214 as u64)
        as u32;
    let mut v38217: u64 = v38216 as u64;
    let mut v38218: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38219: u32 = (v38206 as u64 ^ v38193 as u64) as u32;
    let mut v38220: u32 = (v38219 as u64
        ^ 2724496965 as u64 as u64) as u32;
    let mut v38221: u64 = v38211 << 2 as u64;
    let mut v38222: u64 = v38221.wrapping_add(v38218);
    profile_write((*s).ctx, v38222, 4 as u64, v38217);
    let mut v38224: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v38225: u32 = v38224 as u32;
    let mut v38226: u32 = (v38220 as u64 & v38225 as u64) as u32;
    let mut v38227: u32 = ((v38226 as u64) << 1 as u64)
        as u32;
    let mut v38228: u32 = (v38227 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v38229: u32 = (v38226 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v38230: u32 = (v38229 as u64).wrapping_sub(v38228 as u64)
        as u32;
    let mut v38231: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v38232: u32 = v38231 as u32;
    let mut v38233: u32 = (v38220 as u64 & v38232 as u64) as u32;
    let mut v38234: u32 = ((v38233 as u64) << 1 as u64)
        as u32;
    let mut v38235: u32 = (v38234 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v38236: u32 = (v38233 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v38237: u32 = (v38236 as u64).wrapping_sub(v38235 as u64)
        as u32;
    let mut v38238: u32 = (v38230 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v38239: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v38240: u32 = v38239 as u32;
    let mut v38241: u32 = (v38240 as u64
        & 31 as u64 as u64) as u32;
    let mut v38242: u32 = ((v38238 as u64) << v38241) as u32;
    let mut v38243: u32 = ((v38242 as u64) << 1 as u64)
        as u32;
    let mut v38244: u32 = (v38243 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v38245: u32 = (v38237 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v38246: u32 = (v38242 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v38247: u32 = (v38246 as u64).wrapping_sub(v38244 as u64)
        as u32;
    let mut v38248: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v38249: u32 = v38248 as u32;
    let mut v38250: u32 = (v38249 as u64
        & 31 as u64 as u64) as u32;
    let mut v38251: u32 = (v38245 as u64 >> v38250) as u32;
    let mut v38252: u32 = ((v38251 as u64) << 1 as u64)
        as u32;
    let mut v38253: u32 = (v38252 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v38254: u32 = (v38251 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v38255: u32 = (v38254 as u64).wrapping_sub(v38253 as u64)
        as u32;
    let mut v38256: u32 = (v38255 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v38257: u32 = (v38247 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v38258: u32 = (v38257 as u64 | v38256 as u64) as u32;
    let mut v38259: u32 = ((v38258 as u64) << 1 as u64)
        as u32;
    let mut v38260: u32 = (v38259 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v38261: u32 = (v38258 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v38262: u32 = (v38261 as u64).wrapping_sub(v38260 as u64)
        as u32;
    let mut v38263: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v38264: u64 = v38263 ^ (*s).v14059;
    let mut v38265: u32 = v38264 as u32;
    let mut v38266: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v38267: u64 = v38221.wrapping_add(v38266);
    let mut v38268: u64 = profile_read((*s).ctx, v38267, 1 as u64);
    let mut v38269: u32 = (v38262 as u64 ^ v38265 as u64) as u32;
    let mut v38270: u32 = (v38269 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v38271: u64 = v38270 as u64;
    let mut v38272: u64 = v38268 << 2 as u64;
    let mut v38273: u64 = v38272 & 1020 as u64 as u64;
    let mut v38274: u64 = v38273.wrapping_add(v38266);
    profile_write((*s).ctx, v38274, 4 as u64, v38271);
    let mut v38276: u64 = (*s)
        .v14058
        .wrapping_add(352 as u64 as u64);
    let mut v38277: u64 = profile_read((*s).ctx, v38276, 4 as u64);
    let mut v38278: u64 = v38277 ^ (*s).v14157;
    let mut v38279: u32 = v38278 as u32;
    let mut v38280: u32 = (v38279 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v38281: u64 = v38280 as u64;
    let mut v38282: u64 = v38141
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v38282);
    let mut v38284: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v38285: u32 = (v38147 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v38286: u64 = v38221.wrapping_add(v38284);
    profile_write((*s).ctx, v38286, 4 as u64, v38281);
    let mut v38288: u64 = v38285 as i32 as u64;
    let mut v38289: u64 = v38288 << 2 as u64;
    let mut v38290: u64 = v38289.wrapping_add((*s).v61);
    let mut v38291: u64 = profile_read((*s).ctx, v38290, 4 as u64);
    let mut v38292: u64 = v38291
        & 4294967295 as u64 as u64;
    let mut v38293: u8 = ((v38292 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v38293 != 0 {
        return 179 as u32
    } else {
        (*s).v68 = 198458 as u64 as u64;
        return 2 as u32;
    };
}
