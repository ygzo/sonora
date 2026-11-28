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
pub(super) unsafe fn forward_block_71(mut s: *mut forward_state) -> u32 {
    let mut v21780: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v21781: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v21782: u32 = v21781 as u32;
    let mut v21783: u32 = (v21782 as u64
        & 51 as u64 as u64) as u32;
    let mut v21784: u32 = ((v21782 as u64) << 1 as u64)
        as u32;
    let mut v21785: u32 = (v21784 as u64
        & 2 as u64 as u64) as u32;
    let mut v21786: u32 = v21780 as u32;
    let mut v21787: u32 = (v21786 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v21788: u32 = (v21783 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v21789: u32 = (v21788 as u64).wrapping_sub(v21785 as u64)
        as u32;
    let mut v21790: u64 = v21787 as i32 as u64;
    let mut v21791: u32 = (v21789 as u64 >> 1 as u64)
        as u32;
    let mut v21792: u32 = (v21791 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v21793: u32 = ((v21792 as u64) << 1 as u64)
        as u32;
    let mut v21794: u32 = (v21793 as u64
        & 96 as u64 as u64) as u32;
    let mut v21795: u32 = (v21792 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v21796: u32 = (v21795 as u64).wrapping_sub(v21794 as u64)
        as u32;
    let mut v21797: u32 = (v21796 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v21798: u32 = ((v21797 as u64) << 1 as u64)
        as u32;
    let mut v21799: u32 = (v21798 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v21800: u32 = (v21797 as u64).wrapping_sub(v21799 as u64)
        as u32;
    let mut v21801: u32 = (v21800 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v21802: u32 = (v21801 as u64
        ^ 428247134 as u64 as u64) as u32;
    let mut v21803: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v21804: u32 = v21803 as u32;
    let mut v21805: u32 = (v21802 as u64 & v21804 as u64) as u32;
    let mut v21806: u32 = ((v21805 as u64) << 1 as u64)
        as u32;
    let mut v21807: u32 = (v21806 as u64
        & 206 as u64 as u64) as u32;
    let mut v21808: u32 = (v21805 as u64).wrapping_sub(v21807 as u64)
        as u32;
    let mut v21809: u8 = v21808 as u8;
    let mut v21810: u8 = (v21809 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v21811: u8 = (v21810 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v21812: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v21813: u8 = v21812 as u8;
    let mut v21814: u8 = (v21813 as u64
        & 31 as u64 as u64) as u8;
    let mut v21815: u8 = (v21811 as u64 >> v21814 as i32)
        as u8;
    let mut v21816: u64 = v21790 << 3 as u64;
    let mut v21817: u64 = v21816.wrapping_add((*s).v84);
    let mut v21818: u64 = profile_read((*s).ctx, v21817, 8 as u64);
    let mut v21819: u8 = ((v21815 as u64) << 1 as u64)
        as u8;
    let mut v21820: u8 = v21801 as u8;
    let mut v21821: u8 = (v21820 as u64
        ^ 94 as u64 as u64) as u8;
    let mut v21822: u8 = (v21819 as u64
        & 20 as u64 as u64) as u8;
    let mut v21823: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v21824: u8 = v21823 as u8;
    let mut v21825: u8 = (v21824 as u64
        & 31 as u64 as u64) as u8;
    let mut v21826: u8 = ((v21821 as u64) << v21825 as i32)
        as u8;
    let mut v21827: u8 = ((v21826 as u64) << 1 as u64)
        as u8;
    let mut v21828: u8 = (v21827 as u64
        & 100 as u64 as u64) as u8;
    let mut v21829: u64 = v21818
        .wrapping_add(18446744072017982330 as u64 as u64);
    let mut v21830: u64 = profile_read((*s).ctx, v21829, 4 as u64);
    let mut v21831: u32 = v21830 as u32;
    let mut v21832: u32 = (v21831 as u64
        ^ 2885863552 as u64 as u64) as u32;
    let mut v21833: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v21834: u32 = v21833 as u32;
    let mut v21835: u32 = (v21832 as u64 & v21834 as u64) as u32;
    let mut v21836: u32 = ((v21835 as u64) << 1 as u64)
        as u32;
    let mut v21837: u32 = (v21836 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v21838: u32 = (v21835 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v21839: u32 = (v21838 as u64).wrapping_sub(v21837 as u64)
        as u32;
    let mut v21840: u8 = (v21815 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v21841: u8 = (v21840 as u64).wrapping_sub(v21822 as u64)
        as u8;
    let mut v21842: u8 = (v21826 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v21843: u8 = (v21842 as u64).wrapping_sub(v21828 as u64)
        as u8;
    let mut v21844: u32 = (v21839 as u64 >> 1 as u64)
        as u32;
    let mut v21845: u8 = (v21843 as u64 ^ v21841 as u64) as u8;
    let mut v21846: u8 = (v21845 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v21847: u8 = (v21846 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v21848: u32 = v21847 as u32;
    let mut v21849: u64 = v21847 as u64;
    let mut v21850: u32 = (v21848 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v21851: u32 = ((v21848 as u64) << 1 as u64)
        as u32;
    let mut v21852: u32 = (v21851 as u64
        & 500 as u64 as u64) as u32;
    let mut v21853: u32 = (v21850 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v21854: u32 = (v21853 as u64).wrapping_add(v21852 as u64)
        as u32;
    let mut v21855: u64 = v21854 as u64;
    let mut v21856: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21857: u32 = (v21844 as u64 ^ v21831 as u64) as u32;
    let mut v21858: u32 = (v21857 as u64
        ^ 2724497128 as u64 as u64) as u32;
    let mut v21859: u64 = v21849 << 2 as u64;
    let mut v21860: u64 = v21859.wrapping_add(v21856);
    profile_write((*s).ctx, v21860, 4 as u64, v21855);
    let mut v21862: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v21863: u32 = v21862 as u32;
    let mut v21864: u32 = (v21858 as u64 & v21863 as u64) as u32;
    let mut v21865: u32 = ((v21864 as u64) << 1 as u64)
        as u32;
    let mut v21866: u32 = (v21865 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v21867: u32 = (v21864 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v21868: u32 = (v21867 as u64).wrapping_sub(v21866 as u64)
        as u32;
    let mut v21869: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v21870: u32 = v21869 as u32;
    let mut v21871: u32 = (v21858 as u64 & v21870 as u64) as u32;
    let mut v21872: u32 = ((v21871 as u64) << 1 as u64)
        as u32;
    let mut v21873: u32 = (v21872 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v21874: u32 = (v21871 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v21875: u32 = (v21874 as u64).wrapping_sub(v21873 as u64)
        as u32;
    let mut v21876: u32 = (v21868 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v21877: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v21878: u32 = v21877 as u32;
    let mut v21879: u32 = (v21878 as u64
        & 31 as u64 as u64) as u32;
    let mut v21880: u32 = ((v21876 as u64) << v21879) as u32;
    let mut v21881: u32 = ((v21880 as u64) << 1 as u64)
        as u32;
    let mut v21882: u32 = (v21881 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v21883: u32 = (v21875 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v21884: u32 = (v21880 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v21885: u32 = (v21884 as u64).wrapping_sub(v21882 as u64)
        as u32;
    let mut v21886: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v21887: u32 = v21886 as u32;
    let mut v21888: u32 = (v21887 as u64
        & 31 as u64 as u64) as u32;
    let mut v21889: u32 = (v21883 as u64 >> v21888) as u32;
    let mut v21890: u32 = ((v21889 as u64) << 1 as u64)
        as u32;
    let mut v21891: u32 = (v21890 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v21892: u32 = (v21889 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v21893: u32 = (v21892 as u64).wrapping_sub(v21891 as u64)
        as u32;
    let mut v21894: u32 = (v21893 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v21895: u32 = (v21885 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v21896: u32 = (v21895 as u64 | v21894 as u64) as u32;
    let mut v21897: u32 = ((v21896 as u64) << 1 as u64)
        as u32;
    let mut v21898: u32 = (v21897 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v21899: u32 = (v21896 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v21900: u32 = (v21899 as u64).wrapping_sub(v21898 as u64)
        as u32;
    let mut v21901: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v21902: u64 = v21901 ^ (*s).v14059;
    let mut v21903: u32 = v21902 as u32;
    let mut v21904: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v21905: u64 = v21859.wrapping_add(v21904);
    let mut v21906: u64 = profile_read((*s).ctx, v21905, 1 as u64);
    let mut v21907: u32 = (v21900 as u64 ^ v21903 as u64) as u32;
    let mut v21908: u32 = (v21907 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v21909: u64 = v21908 as u64;
    let mut v21910: u64 = v21906 << 2 as u64;
    let mut v21911: u64 = v21910 & 1020 as u64 as u64;
    let mut v21912: u64 = v21911.wrapping_add(v21904);
    profile_write((*s).ctx, v21912, 4 as u64, v21909);
    let mut v21914: u64 = (*s)
        .v14058
        .wrapping_add(980 as u64 as u64);
    let mut v21915: u64 = profile_read((*s).ctx, v21914, 4 as u64);
    let mut v21916: u64 = v21915 ^ (*s).v14157;
    let mut v21917: u32 = v21916 as u32;
    let mut v21918: u32 = (v21917 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v21919: u64 = v21918 as u64;
    let mut v21920: u64 = v21780
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v21920);
    let mut v21922: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v21923: u32 = (v21786 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v21924: u64 = v21859.wrapping_add(v21922);
    profile_write((*s).ctx, v21924, 4 as u64, v21919);
    let mut v21926: u64 = v21923 as i32 as u64;
    let mut v21927: u64 = v21926 << 2 as u64;
    let mut v21928: u64 = v21927.wrapping_add((*s).v61);
    let mut v21929: u64 = profile_read((*s).ctx, v21928, 4 as u64);
    let mut v21930: u64 = v21929
        & 4294967295 as u64 as u64;
    let mut v21931: u8 = ((v21930 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v21931 != 0 {
        return 72 as u32
    } else {
        (*s).v68 = 182194 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_72(mut s: *mut forward_state) -> u32 {
    let mut v21933: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v21934: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v21935: u32 = v21934 as u32;
    let mut v21936: u32 = (v21935 as u64
        & 52 as u64 as u64) as u32;
    let mut v21937: u32 = ((v21935 as u64) << 1 as u64)
        as u32;
    let mut v21938: u32 = (v21937 as u64
        & 8 as u64 as u64) as u32;
    let mut v21939: u32 = v21933 as u32;
    let mut v21940: u32 = (v21939 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v21941: u32 = (v21936 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v21942: u32 = (v21941 as u64).wrapping_sub(v21938 as u64)
        as u32;
    let mut v21943: u64 = v21940 as i32 as u64;
    let mut v21944: u32 = (v21942 as u64 >> 1 as u64)
        as u32;
    let mut v21945: u32 = (v21944 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v21946: u32 = ((v21945 as u64) << 1 as u64)
        as u32;
    let mut v21947: u32 = (v21946 as u64
        & 96 as u64 as u64) as u32;
    let mut v21948: u32 = (v21945 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v21949: u32 = (v21948 as u64).wrapping_sub(v21947 as u64)
        as u32;
    let mut v21950: u32 = (v21949 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v21951: u32 = ((v21950 as u64) << 1 as u64)
        as u32;
    let mut v21952: u32 = (v21951 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v21953: u32 = (v21950 as u64).wrapping_sub(v21952 as u64)
        as u32;
    let mut v21954: u32 = (v21953 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v21955: u32 = (v21954 as u64
        ^ 428247129 as u64 as u64) as u32;
    let mut v21956: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v21957: u32 = v21956 as u32;
    let mut v21958: u32 = (v21955 as u64 & v21957 as u64) as u32;
    let mut v21959: u32 = ((v21958 as u64) << 1 as u64)
        as u32;
    let mut v21960: u32 = (v21959 as u64
        & 206 as u64 as u64) as u32;
    let mut v21961: u32 = (v21958 as u64).wrapping_sub(v21960 as u64)
        as u32;
    let mut v21962: u8 = v21961 as u8;
    let mut v21963: u8 = (v21962 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v21964: u8 = (v21963 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v21965: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v21966: u8 = v21965 as u8;
    let mut v21967: u8 = (v21966 as u64
        & 31 as u64 as u64) as u8;
    let mut v21968: u8 = (v21964 as u64 >> v21967 as i32)
        as u8;
    let mut v21969: u64 = v21943 << 3 as u64;
    let mut v21970: u64 = v21969.wrapping_add((*s).v84);
    let mut v21971: u64 = profile_read((*s).ctx, v21970, 8 as u64);
    let mut v21972: u8 = ((v21968 as u64) << 1 as u64)
        as u8;
    let mut v21973: u8 = v21954 as u8;
    let mut v21974: u8 = (v21973 as u64
        ^ 89 as u64 as u64) as u8;
    let mut v21975: u8 = (v21972 as u64
        & 20 as u64 as u64) as u8;
    let mut v21976: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v21977: u8 = v21976 as u8;
    let mut v21978: u8 = (v21977 as u64
        & 31 as u64 as u64) as u8;
    let mut v21979: u8 = ((v21974 as u64) << v21978 as i32)
        as u8;
    let mut v21980: u8 = ((v21979 as u64) << 1 as u64)
        as u8;
    let mut v21981: u8 = (v21980 as u64
        & 100 as u64 as u64) as u8;
    let mut v21982: u64 = v21971
        .wrapping_add(18446744072017982326 as u64 as u64);
    let mut v21983: u64 = profile_read((*s).ctx, v21982, 4 as u64);
    let mut v21984: u32 = v21983 as u32;
    let mut v21985: u32 = (v21984 as u64
        ^ 2885863559 as u64 as u64) as u32;
    let mut v21986: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v21987: u32 = v21986 as u32;
    let mut v21988: u32 = (v21985 as u64 & v21987 as u64) as u32;
    let mut v21989: u32 = ((v21988 as u64) << 1 as u64)
        as u32;
    let mut v21990: u32 = (v21989 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v21991: u32 = (v21988 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v21992: u32 = (v21991 as u64).wrapping_sub(v21990 as u64)
        as u32;
    let mut v21993: u8 = (v21968 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v21994: u8 = (v21993 as u64).wrapping_sub(v21975 as u64)
        as u8;
    let mut v21995: u8 = (v21979 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v21996: u8 = (v21995 as u64).wrapping_sub(v21981 as u64)
        as u8;
    let mut v21997: u32 = (v21992 as u64 >> 1 as u64)
        as u32;
    let mut v21998: u8 = (v21996 as u64 ^ v21994 as u64) as u8;
    let mut v21999: u8 = (v21998 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v22000: u8 = (v21999 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v22001: u32 = v22000 as u32;
    let mut v22002: u64 = v22000 as u64;
    let mut v22003: u32 = (v22001 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v22004: u32 = ((v22001 as u64) << 1 as u64)
        as u32;
    let mut v22005: u32 = (v22004 as u64
        & 500 as u64 as u64) as u32;
    let mut v22006: u32 = (v22003 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v22007: u32 = (v22006 as u64).wrapping_add(v22005 as u64)
        as u32;
    let mut v22008: u64 = v22007 as u64;
    let mut v22009: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22010: u32 = (v21997 as u64 ^ v21984 as u64) as u32;
    let mut v22011: u32 = (v22010 as u64
        ^ 2724497135 as u64 as u64) as u32;
    let mut v22012: u64 = v22002 << 2 as u64;
    let mut v22013: u64 = v22012.wrapping_add(v22009);
    profile_write((*s).ctx, v22013, 4 as u64, v22008);
    let mut v22015: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v22016: u32 = v22015 as u32;
    let mut v22017: u32 = (v22011 as u64 & v22016 as u64) as u32;
    let mut v22018: u32 = ((v22017 as u64) << 1 as u64)
        as u32;
    let mut v22019: u32 = (v22018 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v22020: u32 = (v22017 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v22021: u32 = (v22020 as u64).wrapping_sub(v22019 as u64)
        as u32;
    let mut v22022: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v22023: u32 = v22022 as u32;
    let mut v22024: u32 = (v22011 as u64 & v22023 as u64) as u32;
    let mut v22025: u32 = ((v22024 as u64) << 1 as u64)
        as u32;
    let mut v22026: u32 = (v22025 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v22027: u32 = (v22024 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v22028: u32 = (v22027 as u64).wrapping_sub(v22026 as u64)
        as u32;
    let mut v22029: u32 = (v22021 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v22030: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v22031: u32 = v22030 as u32;
    let mut v22032: u32 = (v22031 as u64
        & 31 as u64 as u64) as u32;
    let mut v22033: u32 = ((v22029 as u64) << v22032) as u32;
    let mut v22034: u32 = ((v22033 as u64) << 1 as u64)
        as u32;
    let mut v22035: u32 = (v22034 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v22036: u32 = (v22028 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v22037: u32 = (v22033 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v22038: u32 = (v22037 as u64).wrapping_sub(v22035 as u64)
        as u32;
    let mut v22039: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v22040: u32 = v22039 as u32;
    let mut v22041: u32 = (v22040 as u64
        & 31 as u64 as u64) as u32;
    let mut v22042: u32 = (v22036 as u64 >> v22041) as u32;
    let mut v22043: u32 = ((v22042 as u64) << 1 as u64)
        as u32;
    let mut v22044: u32 = (v22043 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v22045: u32 = (v22042 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v22046: u32 = (v22045 as u64).wrapping_sub(v22044 as u64)
        as u32;
    let mut v22047: u32 = (v22046 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v22048: u32 = (v22038 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v22049: u32 = (v22048 as u64 | v22047 as u64) as u32;
    let mut v22050: u32 = ((v22049 as u64) << 1 as u64)
        as u32;
    let mut v22051: u32 = (v22050 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v22052: u32 = (v22049 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v22053: u32 = (v22052 as u64).wrapping_sub(v22051 as u64)
        as u32;
    let mut v22054: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v22055: u64 = v22054 ^ (*s).v14059;
    let mut v22056: u32 = v22055 as u32;
    let mut v22057: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22058: u64 = v22012.wrapping_add(v22057);
    let mut v22059: u64 = profile_read((*s).ctx, v22058, 1 as u64);
    let mut v22060: u32 = (v22053 as u64 ^ v22056 as u64) as u32;
    let mut v22061: u32 = (v22060 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v22062: u64 = v22061 as u64;
    let mut v22063: u64 = v22059 << 2 as u64;
    let mut v22064: u64 = v22063 & 1020 as u64 as u64;
    let mut v22065: u64 = v22064.wrapping_add(v22057);
    profile_write((*s).ctx, v22065, 4 as u64, v22062);
    let mut v22067: u64 = (*s)
        .v14058
        .wrapping_add(968 as u64 as u64);
    let mut v22068: u64 = profile_read((*s).ctx, v22067, 4 as u64);
    let mut v22069: u64 = v22068 ^ (*s).v14157;
    let mut v22070: u32 = v22069 as u32;
    let mut v22071: u32 = (v22070 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v22072: u64 = v22071 as u64;
    let mut v22073: u64 = v21933
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v22073);
    let mut v22075: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v22076: u32 = (v21939 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v22077: u64 = v22012.wrapping_add(v22075);
    profile_write((*s).ctx, v22077, 4 as u64, v22072);
    let mut v22079: u64 = v22076 as i32 as u64;
    let mut v22080: u64 = v22079 << 2 as u64;
    let mut v22081: u64 = v22080.wrapping_add((*s).v61);
    let mut v22082: u64 = profile_read((*s).ctx, v22081, 4 as u64);
    let mut v22083: u64 = v22082
        & 4294967295 as u64 as u64;
    let mut v22084: u8 = ((v22083 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v22084 != 0 {
        return 73 as u32
    } else {
        (*s).v68 = 182346 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_73(mut s: *mut forward_state) -> u32 {
    let mut v22086: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v22087: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v22088: u32 = v22087 as u32;
    let mut v22089: u32 = (v22088 as u64
        & 53 as u64 as u64) as u32;
    let mut v22090: u32 = ((v22088 as u64) << 1 as u64)
        as u32;
    let mut v22091: u32 = (v22090 as u64
        & 10 as u64 as u64) as u32;
    let mut v22092: u32 = v22086 as u32;
    let mut v22093: u32 = (v22092 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v22094: u32 = (v22089 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v22095: u32 = (v22094 as u64).wrapping_sub(v22091 as u64)
        as u32;
    let mut v22096: u64 = v22093 as i32 as u64;
    let mut v22097: u32 = (v22095 as u64 >> 1 as u64)
        as u32;
    let mut v22098: u32 = (v22097 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v22099: u32 = ((v22098 as u64) << 1 as u64)
        as u32;
    let mut v22100: u32 = (v22099 as u64
        & 96 as u64 as u64) as u32;
    let mut v22101: u32 = (v22098 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v22102: u32 = (v22101 as u64).wrapping_sub(v22100 as u64)
        as u32;
    let mut v22103: u32 = (v22102 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v22104: u32 = ((v22103 as u64) << 1 as u64)
        as u32;
    let mut v22105: u32 = (v22104 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v22106: u32 = (v22103 as u64).wrapping_sub(v22105 as u64)
        as u32;
    let mut v22107: u32 = (v22106 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v22108: u32 = (v22107 as u64
        ^ 428247128 as u64 as u64) as u32;
    let mut v22109: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v22110: u32 = v22109 as u32;
    let mut v22111: u32 = (v22108 as u64 & v22110 as u64) as u32;
    let mut v22112: u32 = ((v22111 as u64) << 1 as u64)
        as u32;
    let mut v22113: u32 = (v22112 as u64
        & 206 as u64 as u64) as u32;
    let mut v22114: u32 = (v22111 as u64).wrapping_sub(v22113 as u64)
        as u32;
    let mut v22115: u8 = v22114 as u8;
    let mut v22116: u8 = (v22115 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v22117: u8 = (v22116 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v22118: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v22119: u8 = v22118 as u8;
    let mut v22120: u8 = (v22119 as u64
        & 31 as u64 as u64) as u8;
    let mut v22121: u8 = (v22117 as u64 >> v22120 as i32)
        as u8;
    let mut v22122: u64 = v22096 << 3 as u64;
    let mut v22123: u64 = v22122.wrapping_add((*s).v84);
    let mut v22124: u64 = profile_read((*s).ctx, v22123, 8 as u64);
    let mut v22125: u8 = ((v22121 as u64) << 1 as u64)
        as u8;
    let mut v22126: u8 = v22107 as u8;
    let mut v22127: u8 = (v22126 as u64
        ^ 88 as u64 as u64) as u8;
    let mut v22128: u8 = (v22125 as u64
        & 20 as u64 as u64) as u8;
    let mut v22129: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v22130: u8 = v22129 as u8;
    let mut v22131: u8 = (v22130 as u64
        & 31 as u64 as u64) as u8;
    let mut v22132: u8 = ((v22127 as u64) << v22131 as i32)
        as u8;
    let mut v22133: u8 = ((v22132 as u64) << 1 as u64)
        as u8;
    let mut v22134: u8 = (v22133 as u64
        & 100 as u64 as u64) as u8;
    let mut v22135: u64 = v22124
        .wrapping_add(18446744072017982322 as u64 as u64);
    let mut v22136: u64 = profile_read((*s).ctx, v22135, 4 as u64);
    let mut v22137: u32 = v22136 as u32;
    let mut v22138: u32 = (v22137 as u64
        ^ 2885863558 as u64 as u64) as u32;
    let mut v22139: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v22140: u32 = v22139 as u32;
    let mut v22141: u32 = (v22138 as u64 & v22140 as u64) as u32;
    let mut v22142: u32 = ((v22141 as u64) << 1 as u64)
        as u32;
    let mut v22143: u32 = (v22142 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v22144: u32 = (v22141 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v22145: u32 = (v22144 as u64).wrapping_sub(v22143 as u64)
        as u32;
    let mut v22146: u8 = (v22121 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v22147: u8 = (v22146 as u64).wrapping_sub(v22128 as u64)
        as u8;
    let mut v22148: u8 = (v22132 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v22149: u8 = (v22148 as u64).wrapping_sub(v22134 as u64)
        as u8;
    let mut v22150: u32 = (v22145 as u64 >> 1 as u64)
        as u32;
    let mut v22151: u8 = (v22149 as u64 ^ v22147 as u64) as u8;
    let mut v22152: u8 = (v22151 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v22153: u8 = (v22152 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v22154: u32 = v22153 as u32;
    let mut v22155: u64 = v22153 as u64;
    let mut v22156: u32 = (v22154 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v22157: u32 = ((v22154 as u64) << 1 as u64)
        as u32;
    let mut v22158: u32 = (v22157 as u64
        & 500 as u64 as u64) as u32;
    let mut v22159: u32 = (v22156 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v22160: u32 = (v22159 as u64).wrapping_add(v22158 as u64)
        as u32;
    let mut v22161: u64 = v22160 as u64;
    let mut v22162: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22163: u32 = (v22150 as u64 ^ v22137 as u64) as u32;
    let mut v22164: u32 = (v22163 as u64
        ^ 2724497134 as u64 as u64) as u32;
    let mut v22165: u64 = v22155 << 2 as u64;
    let mut v22166: u64 = v22165.wrapping_add(v22162);
    profile_write((*s).ctx, v22166, 4 as u64, v22161);
    let mut v22168: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v22169: u32 = v22168 as u32;
    let mut v22170: u32 = (v22164 as u64 & v22169 as u64) as u32;
    let mut v22171: u32 = ((v22170 as u64) << 1 as u64)
        as u32;
    let mut v22172: u32 = (v22171 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v22173: u32 = (v22170 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v22174: u32 = (v22173 as u64).wrapping_sub(v22172 as u64)
        as u32;
    let mut v22175: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v22176: u32 = v22175 as u32;
    let mut v22177: u32 = (v22164 as u64 & v22176 as u64) as u32;
    let mut v22178: u32 = ((v22177 as u64) << 1 as u64)
        as u32;
    let mut v22179: u32 = (v22178 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v22180: u32 = (v22177 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v22181: u32 = (v22180 as u64).wrapping_sub(v22179 as u64)
        as u32;
    let mut v22182: u32 = (v22174 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v22183: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v22184: u32 = v22183 as u32;
    let mut v22185: u32 = (v22184 as u64
        & 31 as u64 as u64) as u32;
    let mut v22186: u32 = ((v22182 as u64) << v22185) as u32;
    let mut v22187: u32 = ((v22186 as u64) << 1 as u64)
        as u32;
    let mut v22188: u32 = (v22187 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v22189: u32 = (v22181 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v22190: u32 = (v22186 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v22191: u32 = (v22190 as u64).wrapping_sub(v22188 as u64)
        as u32;
    let mut v22192: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v22193: u32 = v22192 as u32;
    let mut v22194: u32 = (v22193 as u64
        & 31 as u64 as u64) as u32;
    let mut v22195: u32 = (v22189 as u64 >> v22194) as u32;
    let mut v22196: u32 = ((v22195 as u64) << 1 as u64)
        as u32;
    let mut v22197: u32 = (v22196 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v22198: u32 = (v22195 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v22199: u32 = (v22198 as u64).wrapping_sub(v22197 as u64)
        as u32;
    let mut v22200: u32 = (v22199 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v22201: u32 = (v22191 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v22202: u32 = (v22201 as u64 | v22200 as u64) as u32;
    let mut v22203: u32 = ((v22202 as u64) << 1 as u64)
        as u32;
    let mut v22204: u32 = (v22203 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v22205: u32 = (v22202 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v22206: u32 = (v22205 as u64).wrapping_sub(v22204 as u64)
        as u32;
    let mut v22207: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v22208: u64 = v22207 ^ (*s).v14059;
    let mut v22209: u32 = v22208 as u32;
    let mut v22210: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22211: u64 = v22165.wrapping_add(v22210);
    let mut v22212: u64 = profile_read((*s).ctx, v22211, 1 as u64);
    let mut v22213: u32 = (v22206 as u64 ^ v22209 as u64) as u32;
    let mut v22214: u32 = (v22213 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v22215: u64 = v22214 as u64;
    let mut v22216: u64 = v22212 << 2 as u64;
    let mut v22217: u64 = v22216 & 1020 as u64 as u64;
    let mut v22218: u64 = v22217.wrapping_add(v22210);
    profile_write((*s).ctx, v22218, 4 as u64, v22215);
    let mut v22220: u64 = (*s)
        .v14058
        .wrapping_add(972 as u64 as u64);
    let mut v22221: u64 = profile_read((*s).ctx, v22220, 4 as u64);
    let mut v22222: u64 = v22221 ^ (*s).v14157;
    let mut v22223: u32 = v22222 as u32;
    let mut v22224: u32 = (v22223 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v22225: u64 = v22224 as u64;
    let mut v22226: u64 = v22086
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v22226);
    let mut v22228: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v22229: u32 = (v22092 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v22230: u64 = v22165.wrapping_add(v22228);
    profile_write((*s).ctx, v22230, 4 as u64, v22225);
    let mut v22232: u64 = v22229 as i32 as u64;
    let mut v22233: u64 = v22232 << 2 as u64;
    let mut v22234: u64 = v22233.wrapping_add((*s).v61);
    let mut v22235: u64 = profile_read((*s).ctx, v22234, 4 as u64);
    let mut v22236: u64 = v22235
        & 4294967295 as u64 as u64;
    let mut v22237: u8 = ((v22236 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v22237 != 0 {
        return 74 as u32
    } else {
        (*s).v68 = 182498 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_74(mut s: *mut forward_state) -> u32 {
    let mut v22239: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v22240: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v22241: u32 = v22240 as u32;
    let mut v22242: u32 = (v22241 as u64
        & 54 as u64 as u64) as u32;
    let mut v22243: u32 = ((v22241 as u64) << 1 as u64)
        as u32;
    let mut v22244: u32 = (v22243 as u64
        & 8 as u64 as u64) as u32;
    let mut v22245: u32 = v22239 as u32;
    let mut v22246: u32 = (v22245 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v22247: u32 = (v22242 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v22248: u32 = (v22247 as u64).wrapping_sub(v22244 as u64)
        as u32;
    let mut v22249: u64 = v22246 as i32 as u64;
    let mut v22250: u32 = (v22248 as u64 >> 1 as u64)
        as u32;
    let mut v22251: u32 = (v22250 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v22252: u32 = ((v22251 as u64) << 1 as u64)
        as u32;
    let mut v22253: u32 = (v22252 as u64
        & 96 as u64 as u64) as u32;
    let mut v22254: u32 = (v22251 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v22255: u32 = (v22254 as u64).wrapping_sub(v22253 as u64)
        as u32;
    let mut v22256: u32 = (v22255 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v22257: u32 = ((v22256 as u64) << 1 as u64)
        as u32;
    let mut v22258: u32 = (v22257 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v22259: u32 = (v22256 as u64).wrapping_sub(v22258 as u64)
        as u32;
    let mut v22260: u32 = (v22259 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v22261: u32 = (v22260 as u64
        ^ 428247131 as u64 as u64) as u32;
    let mut v22262: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v22263: u32 = v22262 as u32;
    let mut v22264: u32 = (v22261 as u64 & v22263 as u64) as u32;
    let mut v22265: u32 = ((v22264 as u64) << 1 as u64)
        as u32;
    let mut v22266: u32 = (v22265 as u64
        & 206 as u64 as u64) as u32;
    let mut v22267: u32 = (v22264 as u64).wrapping_sub(v22266 as u64)
        as u32;
    let mut v22268: u8 = v22267 as u8;
    let mut v22269: u8 = (v22268 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v22270: u8 = (v22269 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v22271: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v22272: u8 = v22271 as u8;
    let mut v22273: u8 = (v22272 as u64
        & 31 as u64 as u64) as u8;
    let mut v22274: u8 = (v22270 as u64 >> v22273 as i32)
        as u8;
    let mut v22275: u64 = v22249 << 3 as u64;
    let mut v22276: u64 = v22275.wrapping_add((*s).v84);
    let mut v22277: u64 = profile_read((*s).ctx, v22276, 8 as u64);
    let mut v22278: u8 = ((v22274 as u64) << 1 as u64)
        as u8;
    let mut v22279: u8 = v22260 as u8;
    let mut v22280: u8 = (v22279 as u64
        ^ 91 as u64 as u64) as u8;
    let mut v22281: u8 = (v22278 as u64
        & 20 as u64 as u64) as u8;
    let mut v22282: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v22283: u8 = v22282 as u8;
    let mut v22284: u8 = (v22283 as u64
        & 31 as u64 as u64) as u8;
    let mut v22285: u8 = ((v22280 as u64) << v22284 as i32)
        as u8;
    let mut v22286: u8 = ((v22285 as u64) << 1 as u64)
        as u8;
    let mut v22287: u8 = (v22286 as u64
        & 100 as u64 as u64) as u8;
    let mut v22288: u64 = v22277
        .wrapping_add(18446744072017982318 as u64 as u64);
    let mut v22289: u64 = profile_read((*s).ctx, v22288, 4 as u64);
    let mut v22290: u32 = v22289 as u32;
    let mut v22291: u32 = (v22290 as u64
        ^ 2885863557 as u64 as u64) as u32;
    let mut v22292: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v22293: u32 = v22292 as u32;
    let mut v22294: u32 = (v22291 as u64 & v22293 as u64) as u32;
    let mut v22295: u32 = ((v22294 as u64) << 1 as u64)
        as u32;
    let mut v22296: u32 = (v22295 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v22297: u32 = (v22294 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v22298: u32 = (v22297 as u64).wrapping_sub(v22296 as u64)
        as u32;
    let mut v22299: u8 = (v22274 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v22300: u8 = (v22299 as u64).wrapping_sub(v22281 as u64)
        as u8;
    let mut v22301: u8 = (v22285 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v22302: u8 = (v22301 as u64).wrapping_sub(v22287 as u64)
        as u8;
    let mut v22303: u32 = (v22298 as u64 >> 1 as u64)
        as u32;
    let mut v22304: u8 = (v22302 as u64 ^ v22300 as u64) as u8;
    let mut v22305: u8 = (v22304 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v22306: u8 = (v22305 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v22307: u32 = v22306 as u32;
    let mut v22308: u64 = v22306 as u64;
    let mut v22309: u32 = (v22307 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v22310: u32 = ((v22307 as u64) << 1 as u64)
        as u32;
    let mut v22311: u32 = (v22310 as u64
        & 500 as u64 as u64) as u32;
    let mut v22312: u32 = (v22309 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v22313: u32 = (v22312 as u64).wrapping_add(v22311 as u64)
        as u32;
    let mut v22314: u64 = v22313 as u64;
    let mut v22315: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22316: u32 = (v22303 as u64 ^ v22290 as u64) as u32;
    let mut v22317: u32 = (v22316 as u64
        ^ 2724497133 as u64 as u64) as u32;
    let mut v22318: u64 = v22308 << 2 as u64;
    let mut v22319: u64 = v22318.wrapping_add(v22315);
    profile_write((*s).ctx, v22319, 4 as u64, v22314);
    let mut v22321: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v22322: u32 = v22321 as u32;
    let mut v22323: u32 = (v22317 as u64 & v22322 as u64) as u32;
    let mut v22324: u32 = ((v22323 as u64) << 1 as u64)
        as u32;
    let mut v22325: u32 = (v22324 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v22326: u32 = (v22323 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v22327: u32 = (v22326 as u64).wrapping_sub(v22325 as u64)
        as u32;
    let mut v22328: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v22329: u32 = v22328 as u32;
    let mut v22330: u32 = (v22317 as u64 & v22329 as u64) as u32;
    let mut v22331: u32 = ((v22330 as u64) << 1 as u64)
        as u32;
    let mut v22332: u32 = (v22331 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v22333: u32 = (v22330 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v22334: u32 = (v22333 as u64).wrapping_sub(v22332 as u64)
        as u32;
    let mut v22335: u32 = (v22327 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v22336: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v22337: u32 = v22336 as u32;
    let mut v22338: u32 = (v22337 as u64
        & 31 as u64 as u64) as u32;
    let mut v22339: u32 = ((v22335 as u64) << v22338) as u32;
    let mut v22340: u32 = ((v22339 as u64) << 1 as u64)
        as u32;
    let mut v22341: u32 = (v22340 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v22342: u32 = (v22334 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v22343: u32 = (v22339 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v22344: u32 = (v22343 as u64).wrapping_sub(v22341 as u64)
        as u32;
    let mut v22345: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v22346: u32 = v22345 as u32;
    let mut v22347: u32 = (v22346 as u64
        & 31 as u64 as u64) as u32;
    let mut v22348: u32 = (v22342 as u64 >> v22347) as u32;
    let mut v22349: u32 = ((v22348 as u64) << 1 as u64)
        as u32;
    let mut v22350: u32 = (v22349 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v22351: u32 = (v22348 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v22352: u32 = (v22351 as u64).wrapping_sub(v22350 as u64)
        as u32;
    let mut v22353: u32 = (v22352 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v22354: u32 = (v22344 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v22355: u32 = (v22354 as u64 | v22353 as u64) as u32;
    let mut v22356: u32 = ((v22355 as u64) << 1 as u64)
        as u32;
    let mut v22357: u32 = (v22356 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v22358: u32 = (v22355 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v22359: u32 = (v22358 as u64).wrapping_sub(v22357 as u64)
        as u32;
    let mut v22360: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v22361: u64 = v22360 ^ (*s).v14059;
    let mut v22362: u32 = v22361 as u32;
    let mut v22363: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22364: u64 = v22318.wrapping_add(v22363);
    let mut v22365: u64 = profile_read((*s).ctx, v22364, 1 as u64);
    let mut v22366: u32 = (v22359 as u64 ^ v22362 as u64) as u32;
    let mut v22367: u32 = (v22366 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v22368: u64 = v22367 as u64;
    let mut v22369: u64 = v22365 << 2 as u64;
    let mut v22370: u64 = v22369 & 1020 as u64 as u64;
    let mut v22371: u64 = v22370.wrapping_add(v22363);
    profile_write((*s).ctx, v22371, 4 as u64, v22368);
    let mut v22373: u64 = (*s)
        .v14058
        .wrapping_add(960 as u64 as u64);
    let mut v22374: u64 = profile_read((*s).ctx, v22373, 4 as u64);
    let mut v22375: u64 = v22374 ^ (*s).v14157;
    let mut v22376: u32 = v22375 as u32;
    let mut v22377: u32 = (v22376 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v22378: u64 = v22377 as u64;
    let mut v22379: u64 = v22239
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v22379);
    let mut v22381: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v22382: u32 = (v22245 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v22383: u64 = v22318.wrapping_add(v22381);
    profile_write((*s).ctx, v22383, 4 as u64, v22378);
    let mut v22385: u64 = v22382 as i32 as u64;
    let mut v22386: u64 = v22385 << 2 as u64;
    let mut v22387: u64 = v22386.wrapping_add((*s).v61);
    let mut v22388: u64 = profile_read((*s).ctx, v22387, 4 as u64);
    let mut v22389: u64 = v22388
        & 4294967295 as u64 as u64;
    let mut v22390: u8 = ((v22389 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v22390 != 0 {
        return 75 as u32
    } else {
        (*s).v68 = 182650 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_75(mut s: *mut forward_state) -> u32 {
    let mut v22392: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v22393: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v22394: u32 = v22393 as u32;
    let mut v22395: u32 = (v22394 as u64
        & 55 as u64 as u64) as u32;
    let mut v22396: u32 = ((v22394 as u64) << 1 as u64)
        as u32;
    let mut v22397: u32 = (v22396 as u64
        & 10 as u64 as u64) as u32;
    let mut v22398: u32 = v22392 as u32;
    let mut v22399: u32 = (v22398 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v22400: u32 = (v22395 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v22401: u32 = (v22400 as u64).wrapping_sub(v22397 as u64)
        as u32;
    let mut v22402: u64 = v22399 as i32 as u64;
    let mut v22403: u32 = (v22401 as u64 >> 1 as u64)
        as u32;
    let mut v22404: u32 = (v22403 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v22405: u32 = ((v22404 as u64) << 1 as u64)
        as u32;
    let mut v22406: u32 = (v22405 as u64
        & 96 as u64 as u64) as u32;
    let mut v22407: u32 = (v22404 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v22408: u32 = (v22407 as u64).wrapping_sub(v22406 as u64)
        as u32;
    let mut v22409: u32 = (v22408 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v22410: u32 = ((v22409 as u64) << 1 as u64)
        as u32;
    let mut v22411: u32 = (v22410 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v22412: u32 = (v22409 as u64).wrapping_sub(v22411 as u64)
        as u32;
    let mut v22413: u32 = (v22412 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v22414: u32 = (v22413 as u64
        ^ 428247130 as u64 as u64) as u32;
    let mut v22415: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v22416: u32 = v22415 as u32;
    let mut v22417: u32 = (v22414 as u64 & v22416 as u64) as u32;
    let mut v22418: u32 = ((v22417 as u64) << 1 as u64)
        as u32;
    let mut v22419: u32 = (v22418 as u64
        & 206 as u64 as u64) as u32;
    let mut v22420: u32 = (v22417 as u64).wrapping_sub(v22419 as u64)
        as u32;
    let mut v22421: u8 = v22420 as u8;
    let mut v22422: u8 = (v22421 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v22423: u8 = (v22422 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v22424: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v22425: u8 = v22424 as u8;
    let mut v22426: u8 = (v22425 as u64
        & 31 as u64 as u64) as u8;
    let mut v22427: u8 = (v22423 as u64 >> v22426 as i32)
        as u8;
    let mut v22428: u64 = v22402 << 3 as u64;
    let mut v22429: u64 = v22428.wrapping_add((*s).v84);
    let mut v22430: u64 = profile_read((*s).ctx, v22429, 8 as u64);
    let mut v22431: u8 = ((v22427 as u64) << 1 as u64)
        as u8;
    let mut v22432: u8 = v22413 as u8;
    let mut v22433: u8 = (v22432 as u64
        ^ 90 as u64 as u64) as u8;
    let mut v22434: u8 = (v22431 as u64
        & 20 as u64 as u64) as u8;
    let mut v22435: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v22436: u8 = v22435 as u8;
    let mut v22437: u8 = (v22436 as u64
        & 31 as u64 as u64) as u8;
    let mut v22438: u8 = ((v22433 as u64) << v22437 as i32)
        as u8;
    let mut v22439: u8 = ((v22438 as u64) << 1 as u64)
        as u8;
    let mut v22440: u8 = (v22439 as u64
        & 100 as u64 as u64) as u8;
    let mut v22441: u64 = v22430
        .wrapping_add(18446744072017982314 as u64 as u64);
    let mut v22442: u64 = profile_read((*s).ctx, v22441, 4 as u64);
    let mut v22443: u32 = v22442 as u32;
    let mut v22444: u32 = (v22443 as u64
        ^ 2885863556 as u64 as u64) as u32;
    let mut v22445: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v22446: u32 = v22445 as u32;
    let mut v22447: u32 = (v22444 as u64 & v22446 as u64) as u32;
    let mut v22448: u32 = ((v22447 as u64) << 1 as u64)
        as u32;
    let mut v22449: u32 = (v22448 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v22450: u32 = (v22447 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v22451: u32 = (v22450 as u64).wrapping_sub(v22449 as u64)
        as u32;
    let mut v22452: u8 = (v22427 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v22453: u8 = (v22452 as u64).wrapping_sub(v22434 as u64)
        as u8;
    let mut v22454: u8 = (v22438 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v22455: u8 = (v22454 as u64).wrapping_sub(v22440 as u64)
        as u8;
    let mut v22456: u32 = (v22451 as u64 >> 1 as u64)
        as u32;
    let mut v22457: u8 = (v22455 as u64 ^ v22453 as u64) as u8;
    let mut v22458: u8 = (v22457 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v22459: u8 = (v22458 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v22460: u32 = v22459 as u32;
    let mut v22461: u64 = v22459 as u64;
    let mut v22462: u32 = (v22460 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v22463: u32 = ((v22460 as u64) << 1 as u64)
        as u32;
    let mut v22464: u32 = (v22463 as u64
        & 500 as u64 as u64) as u32;
    let mut v22465: u32 = (v22462 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v22466: u32 = (v22465 as u64).wrapping_add(v22464 as u64)
        as u32;
    let mut v22467: u64 = v22466 as u64;
    let mut v22468: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22469: u32 = (v22456 as u64 ^ v22443 as u64) as u32;
    let mut v22470: u32 = (v22469 as u64
        ^ 2724497132 as u64 as u64) as u32;
    let mut v22471: u64 = v22461 << 2 as u64;
    let mut v22472: u64 = v22471.wrapping_add(v22468);
    profile_write((*s).ctx, v22472, 4 as u64, v22467);
    let mut v22474: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v22475: u32 = v22474 as u32;
    let mut v22476: u32 = (v22470 as u64 & v22475 as u64) as u32;
    let mut v22477: u32 = ((v22476 as u64) << 1 as u64)
        as u32;
    let mut v22478: u32 = (v22477 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v22479: u32 = (v22476 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v22480: u32 = (v22479 as u64).wrapping_sub(v22478 as u64)
        as u32;
    let mut v22481: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v22482: u32 = v22481 as u32;
    let mut v22483: u32 = (v22470 as u64 & v22482 as u64) as u32;
    let mut v22484: u32 = ((v22483 as u64) << 1 as u64)
        as u32;
    let mut v22485: u32 = (v22484 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v22486: u32 = (v22483 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v22487: u32 = (v22486 as u64).wrapping_sub(v22485 as u64)
        as u32;
    let mut v22488: u32 = (v22480 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v22489: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v22490: u32 = v22489 as u32;
    let mut v22491: u32 = (v22490 as u64
        & 31 as u64 as u64) as u32;
    let mut v22492: u32 = ((v22488 as u64) << v22491) as u32;
    let mut v22493: u32 = ((v22492 as u64) << 1 as u64)
        as u32;
    let mut v22494: u32 = (v22493 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v22495: u32 = (v22487 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v22496: u32 = (v22492 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v22497: u32 = (v22496 as u64).wrapping_sub(v22494 as u64)
        as u32;
    let mut v22498: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v22499: u32 = v22498 as u32;
    let mut v22500: u32 = (v22499 as u64
        & 31 as u64 as u64) as u32;
    let mut v22501: u32 = (v22495 as u64 >> v22500) as u32;
    let mut v22502: u32 = ((v22501 as u64) << 1 as u64)
        as u32;
    let mut v22503: u32 = (v22502 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v22504: u32 = (v22501 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v22505: u32 = (v22504 as u64).wrapping_sub(v22503 as u64)
        as u32;
    let mut v22506: u32 = (v22505 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v22507: u32 = (v22497 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v22508: u32 = (v22507 as u64 | v22506 as u64) as u32;
    let mut v22509: u32 = ((v22508 as u64) << 1 as u64)
        as u32;
    let mut v22510: u32 = (v22509 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v22511: u32 = (v22508 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v22512: u32 = (v22511 as u64).wrapping_sub(v22510 as u64)
        as u32;
    let mut v22513: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v22514: u64 = v22513 ^ (*s).v14059;
    let mut v22515: u32 = v22514 as u32;
    let mut v22516: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22517: u64 = v22471.wrapping_add(v22516);
    let mut v22518: u64 = profile_read((*s).ctx, v22517, 1 as u64);
    let mut v22519: u32 = (v22512 as u64 ^ v22515 as u64) as u32;
    let mut v22520: u32 = (v22519 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v22521: u64 = v22520 as u64;
    let mut v22522: u64 = v22518 << 2 as u64;
    let mut v22523: u64 = v22522 & 1020 as u64 as u64;
    let mut v22524: u64 = v22523.wrapping_add(v22516);
    profile_write((*s).ctx, v22524, 4 as u64, v22521);
    let mut v22526: u64 = (*s)
        .v14058
        .wrapping_add(964 as u64 as u64);
    let mut v22527: u64 = profile_read((*s).ctx, v22526, 4 as u64);
    let mut v22528: u64 = v22527 ^ (*s).v14157;
    let mut v22529: u32 = v22528 as u32;
    let mut v22530: u32 = (v22529 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v22531: u64 = v22530 as u64;
    let mut v22532: u64 = v22392
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v22532);
    let mut v22534: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v22535: u32 = (v22398 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v22536: u64 = v22471.wrapping_add(v22534);
    profile_write((*s).ctx, v22536, 4 as u64, v22531);
    let mut v22538: u64 = v22535 as i32 as u64;
    let mut v22539: u64 = v22538 << 2 as u64;
    let mut v22540: u64 = v22539.wrapping_add((*s).v61);
    let mut v22541: u64 = profile_read((*s).ctx, v22540, 4 as u64);
    let mut v22542: u64 = v22541
        & 4294967295 as u64 as u64;
    let mut v22543: u8 = ((v22542 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v22543 != 0 {
        return 76 as u32
    } else {
        (*s).v68 = 182802 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_76(mut s: *mut forward_state) -> u32 {
    let mut v22545: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v22546: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v22547: u32 = v22546 as u32;
    let mut v22548: u32 = (v22547 as u64
        & 56 as u64 as u64) as u32;
    let mut v22549: u32 = ((v22547 as u64) << 1 as u64)
        as u32;
    let mut v22550: u32 = (v22549 as u64
        & 16 as u64 as u64) as u32;
    let mut v22551: u32 = v22545 as u32;
    let mut v22552: u32 = (v22551 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v22553: u32 = (v22548 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v22554: u32 = (v22553 as u64).wrapping_sub(v22550 as u64)
        as u32;
    let mut v22555: u64 = v22552 as i32 as u64;
    let mut v22556: u32 = (v22554 as u64 >> 1 as u64)
        as u32;
    let mut v22557: u32 = (v22556 as u64
        & 126 as u64 as u64) as u32;
    let mut v22558: u32 = (v22557 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v22559: u32 = ((v22558 as u64) << 1 as u64)
        as u32;
    let mut v22560: u32 = (v22559 as u64
        & 96 as u64 as u64) as u32;
    let mut v22561: u32 = (v22558 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v22562: u32 = (v22561 as u64).wrapping_sub(v22560 as u64)
        as u32;
    let mut v22563: u32 = (v22562 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v22564: u32 = ((v22563 as u64) << 1 as u64)
        as u32;
    let mut v22565: u32 = (v22564 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v22566: u32 = (v22563 as u64).wrapping_sub(v22565 as u64)
        as u32;
    let mut v22567: u32 = (v22566 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v22568: u32 = (v22567 as u64
        ^ 428247125 as u64 as u64) as u32;
    let mut v22569: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v22570: u32 = v22569 as u32;
    let mut v22571: u32 = (v22568 as u64 & v22570 as u64) as u32;
    let mut v22572: u32 = ((v22571 as u64) << 1 as u64)
        as u32;
    let mut v22573: u32 = (v22572 as u64
        & 206 as u64 as u64) as u32;
    let mut v22574: u32 = (v22571 as u64).wrapping_sub(v22573 as u64)
        as u32;
    let mut v22575: u8 = v22574 as u8;
    let mut v22576: u8 = (v22575 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v22577: u8 = (v22576 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v22578: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v22579: u8 = v22578 as u8;
    let mut v22580: u8 = (v22579 as u64
        & 31 as u64 as u64) as u8;
    let mut v22581: u8 = (v22577 as u64 >> v22580 as i32)
        as u8;
    let mut v22582: u64 = v22555 << 3 as u64;
    let mut v22583: u64 = v22582.wrapping_add((*s).v84);
    let mut v22584: u64 = profile_read((*s).ctx, v22583, 8 as u64);
    let mut v22585: u8 = ((v22581 as u64) << 1 as u64)
        as u8;
    let mut v22586: u8 = v22567 as u8;
    let mut v22587: u8 = (v22586 as u64
        ^ 85 as u64 as u64) as u8;
    let mut v22588: u8 = (v22585 as u64
        & 20 as u64 as u64) as u8;
    let mut v22589: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v22590: u8 = v22589 as u8;
    let mut v22591: u8 = (v22590 as u64
        & 31 as u64 as u64) as u8;
    let mut v22592: u8 = ((v22587 as u64) << v22591 as i32)
        as u8;
    let mut v22593: u8 = ((v22592 as u64) << 1 as u64)
        as u8;
    let mut v22594: u8 = (v22593 as u64
        & 100 as u64 as u64) as u8;
    let mut v22595: u64 = v22584
        .wrapping_add(18446744072017982310 as u64 as u64);
    let mut v22596: u64 = profile_read((*s).ctx, v22595, 4 as u64);
    let mut v22597: u32 = v22596 as u32;
    let mut v22598: u32 = (v22597 as u64
        ^ 2885863563 as u64 as u64) as u32;
    let mut v22599: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v22600: u32 = v22599 as u32;
    let mut v22601: u32 = (v22598 as u64 & v22600 as u64) as u32;
    let mut v22602: u32 = ((v22601 as u64) << 1 as u64)
        as u32;
    let mut v22603: u32 = (v22602 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v22604: u32 = (v22601 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v22605: u32 = (v22604 as u64).wrapping_sub(v22603 as u64)
        as u32;
    let mut v22606: u8 = (v22581 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v22607: u8 = (v22606 as u64).wrapping_sub(v22588 as u64)
        as u8;
    let mut v22608: u8 = (v22592 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v22609: u8 = (v22608 as u64).wrapping_sub(v22594 as u64)
        as u8;
    let mut v22610: u32 = (v22605 as u64 >> 1 as u64)
        as u32;
    let mut v22611: u8 = (v22609 as u64 ^ v22607 as u64) as u8;
    let mut v22612: u8 = (v22611 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v22613: u8 = (v22612 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v22614: u32 = v22613 as u32;
    let mut v22615: u64 = v22613 as u64;
    let mut v22616: u32 = (v22614 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v22617: u32 = ((v22614 as u64) << 1 as u64)
        as u32;
    let mut v22618: u32 = (v22617 as u64
        & 500 as u64 as u64) as u32;
    let mut v22619: u32 = (v22616 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v22620: u32 = (v22619 as u64).wrapping_add(v22618 as u64)
        as u32;
    let mut v22621: u64 = v22620 as u64;
    let mut v22622: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22623: u32 = (v22610 as u64 ^ v22597 as u64) as u32;
    let mut v22624: u32 = (v22623 as u64
        ^ 2724497123 as u64 as u64) as u32;
    let mut v22625: u64 = v22615 << 2 as u64;
    let mut v22626: u64 = v22625.wrapping_add(v22622);
    profile_write((*s).ctx, v22626, 4 as u64, v22621);
    let mut v22628: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v22629: u32 = v22628 as u32;
    let mut v22630: u32 = (v22624 as u64 & v22629 as u64) as u32;
    let mut v22631: u32 = ((v22630 as u64) << 1 as u64)
        as u32;
    let mut v22632: u32 = (v22631 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v22633: u32 = (v22630 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v22634: u32 = (v22633 as u64).wrapping_sub(v22632 as u64)
        as u32;
    let mut v22635: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v22636: u32 = v22635 as u32;
    let mut v22637: u32 = (v22624 as u64 & v22636 as u64) as u32;
    let mut v22638: u32 = ((v22637 as u64) << 1 as u64)
        as u32;
    let mut v22639: u32 = (v22638 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v22640: u32 = (v22637 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v22641: u32 = (v22640 as u64).wrapping_sub(v22639 as u64)
        as u32;
    let mut v22642: u32 = (v22634 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v22643: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v22644: u32 = v22643 as u32;
    let mut v22645: u32 = (v22644 as u64
        & 31 as u64 as u64) as u32;
    let mut v22646: u32 = ((v22642 as u64) << v22645) as u32;
    let mut v22647: u32 = ((v22646 as u64) << 1 as u64)
        as u32;
    let mut v22648: u32 = (v22647 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v22649: u32 = (v22641 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v22650: u32 = (v22646 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v22651: u32 = (v22650 as u64).wrapping_sub(v22648 as u64)
        as u32;
    let mut v22652: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v22653: u32 = v22652 as u32;
    let mut v22654: u32 = (v22653 as u64
        & 31 as u64 as u64) as u32;
    let mut v22655: u32 = (v22649 as u64 >> v22654) as u32;
    let mut v22656: u32 = ((v22655 as u64) << 1 as u64)
        as u32;
    let mut v22657: u32 = (v22656 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v22658: u32 = (v22655 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v22659: u32 = (v22658 as u64).wrapping_sub(v22657 as u64)
        as u32;
    let mut v22660: u32 = (v22659 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v22661: u32 = (v22651 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v22662: u32 = (v22661 as u64 | v22660 as u64) as u32;
    let mut v22663: u32 = ((v22662 as u64) << 1 as u64)
        as u32;
    let mut v22664: u32 = (v22663 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v22665: u32 = (v22662 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v22666: u32 = (v22665 as u64).wrapping_sub(v22664 as u64)
        as u32;
    let mut v22667: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v22668: u64 = v22667 ^ (*s).v14059;
    let mut v22669: u32 = v22668 as u32;
    let mut v22670: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22671: u64 = v22625.wrapping_add(v22670);
    let mut v22672: u64 = profile_read((*s).ctx, v22671, 1 as u64);
    let mut v22673: u32 = (v22666 as u64 ^ v22669 as u64) as u32;
    let mut v22674: u32 = (v22673 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v22675: u64 = v22674 as u64;
    let mut v22676: u64 = v22672 << 2 as u64;
    let mut v22677: u64 = v22676 & 1020 as u64 as u64;
    let mut v22678: u64 = v22677.wrapping_add(v22670);
    profile_write((*s).ctx, v22678, 4 as u64, v22675);
    let mut v22680: u64 = (*s)
        .v14058
        .wrapping_add(1016 as u64 as u64);
    let mut v22681: u64 = profile_read((*s).ctx, v22680, 4 as u64);
    let mut v22682: u64 = v22681 ^ (*s).v14157;
    let mut v22683: u32 = v22682 as u32;
    let mut v22684: u32 = (v22683 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v22685: u64 = v22684 as u64;
    let mut v22686: u64 = v22545
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v22686);
    let mut v22688: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v22689: u32 = (v22551 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v22690: u64 = v22625.wrapping_add(v22688);
    profile_write((*s).ctx, v22690, 4 as u64, v22685);
    let mut v22692: u64 = v22689 as i32 as u64;
    let mut v22693: u64 = v22692 << 2 as u64;
    let mut v22694: u64 = v22693.wrapping_add((*s).v61);
    let mut v22695: u64 = profile_read((*s).ctx, v22694, 4 as u64);
    let mut v22696: u64 = v22695
        & 4294967295 as u64 as u64;
    let mut v22697: u8 = ((v22696 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v22697 != 0 {
        return 77 as u32
    } else {
        (*s).v68 = 182954 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_77(mut s: *mut forward_state) -> u32 {
    let mut v22699: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v22700: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v22701: u32 = v22700 as u32;
    let mut v22702: u32 = (v22701 as u64
        & 57 as u64 as u64) as u32;
    let mut v22703: u32 = ((v22701 as u64) << 1 as u64)
        as u32;
    let mut v22704: u32 = (v22703 as u64
        & 18 as u64 as u64) as u32;
    let mut v22705: u32 = v22699 as u32;
    let mut v22706: u32 = (v22705 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v22707: u32 = (v22702 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v22708: u32 = (v22707 as u64).wrapping_sub(v22704 as u64)
        as u32;
    let mut v22709: u64 = v22706 as i32 as u64;
    let mut v22710: u32 = (v22708 as u64 >> 1 as u64)
        as u32;
    let mut v22711: u32 = (v22710 as u64
        & 127 as u64 as u64) as u32;
    let mut v22712: u32 = (v22711 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v22713: u32 = ((v22712 as u64) << 1 as u64)
        as u32;
    let mut v22714: u32 = (v22713 as u64
        & 96 as u64 as u64) as u32;
    let mut v22715: u32 = (v22712 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v22716: u32 = (v22715 as u64).wrapping_sub(v22714 as u64)
        as u32;
    let mut v22717: u32 = (v22716 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v22718: u32 = ((v22717 as u64) << 1 as u64)
        as u32;
    let mut v22719: u32 = (v22718 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v22720: u32 = (v22717 as u64).wrapping_sub(v22719 as u64)
        as u32;
    let mut v22721: u32 = (v22720 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v22722: u32 = (v22721 as u64
        ^ 428247124 as u64 as u64) as u32;
    let mut v22723: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v22724: u32 = v22723 as u32;
    let mut v22725: u32 = (v22722 as u64 & v22724 as u64) as u32;
    let mut v22726: u32 = ((v22725 as u64) << 1 as u64)
        as u32;
    let mut v22727: u32 = (v22726 as u64
        & 206 as u64 as u64) as u32;
    let mut v22728: u32 = (v22725 as u64).wrapping_sub(v22727 as u64)
        as u32;
    let mut v22729: u8 = v22728 as u8;
    let mut v22730: u8 = (v22729 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v22731: u8 = (v22730 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v22732: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v22733: u8 = v22732 as u8;
    let mut v22734: u8 = (v22733 as u64
        & 31 as u64 as u64) as u8;
    let mut v22735: u8 = (v22731 as u64 >> v22734 as i32)
        as u8;
    let mut v22736: u64 = v22709 << 3 as u64;
    let mut v22737: u64 = v22736.wrapping_add((*s).v84);
    let mut v22738: u64 = profile_read((*s).ctx, v22737, 8 as u64);
    let mut v22739: u8 = ((v22735 as u64) << 1 as u64)
        as u8;
    let mut v22740: u8 = v22721 as u8;
    let mut v22741: u8 = (v22740 as u64
        ^ 84 as u64 as u64) as u8;
    let mut v22742: u8 = (v22739 as u64
        & 20 as u64 as u64) as u8;
    let mut v22743: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v22744: u8 = v22743 as u8;
    let mut v22745: u8 = (v22744 as u64
        & 31 as u64 as u64) as u8;
    let mut v22746: u8 = ((v22741 as u64) << v22745 as i32)
        as u8;
    let mut v22747: u8 = ((v22746 as u64) << 1 as u64)
        as u8;
    let mut v22748: u8 = (v22747 as u64
        & 100 as u64 as u64) as u8;
    let mut v22749: u64 = v22738
        .wrapping_add(18446744072017982306 as u64 as u64);
    let mut v22750: u64 = profile_read((*s).ctx, v22749, 4 as u64);
    let mut v22751: u32 = v22750 as u32;
    let mut v22752: u32 = (v22751 as u64
        ^ 2885863562 as u64 as u64) as u32;
    let mut v22753: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v22754: u32 = v22753 as u32;
    let mut v22755: u32 = (v22752 as u64 & v22754 as u64) as u32;
    let mut v22756: u32 = ((v22755 as u64) << 1 as u64)
        as u32;
    let mut v22757: u32 = (v22756 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v22758: u32 = (v22755 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v22759: u32 = (v22758 as u64).wrapping_sub(v22757 as u64)
        as u32;
    let mut v22760: u8 = (v22735 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v22761: u8 = (v22760 as u64).wrapping_sub(v22742 as u64)
        as u8;
    let mut v22762: u8 = (v22746 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v22763: u8 = (v22762 as u64).wrapping_sub(v22748 as u64)
        as u8;
    let mut v22764: u32 = (v22759 as u64 >> 1 as u64)
        as u32;
    let mut v22765: u8 = (v22763 as u64 ^ v22761 as u64) as u8;
    let mut v22766: u8 = (v22765 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v22767: u8 = (v22766 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v22768: u32 = v22767 as u32;
    let mut v22769: u64 = v22767 as u64;
    let mut v22770: u32 = (v22768 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v22771: u32 = ((v22768 as u64) << 1 as u64)
        as u32;
    let mut v22772: u32 = (v22771 as u64
        & 500 as u64 as u64) as u32;
    let mut v22773: u32 = (v22770 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v22774: u32 = (v22773 as u64).wrapping_add(v22772 as u64)
        as u32;
    let mut v22775: u64 = v22774 as u64;
    let mut v22776: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22777: u32 = (v22764 as u64 ^ v22751 as u64) as u32;
    let mut v22778: u32 = (v22777 as u64
        ^ 2724497122 as u64 as u64) as u32;
    let mut v22779: u64 = v22769 << 2 as u64;
    let mut v22780: u64 = v22779.wrapping_add(v22776);
    profile_write((*s).ctx, v22780, 4 as u64, v22775);
    let mut v22782: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v22783: u32 = v22782 as u32;
    let mut v22784: u32 = (v22778 as u64 & v22783 as u64) as u32;
    let mut v22785: u32 = ((v22784 as u64) << 1 as u64)
        as u32;
    let mut v22786: u32 = (v22785 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v22787: u32 = (v22784 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v22788: u32 = (v22787 as u64).wrapping_sub(v22786 as u64)
        as u32;
    let mut v22789: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v22790: u32 = v22789 as u32;
    let mut v22791: u32 = (v22778 as u64 & v22790 as u64) as u32;
    let mut v22792: u32 = ((v22791 as u64) << 1 as u64)
        as u32;
    let mut v22793: u32 = (v22792 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v22794: u32 = (v22791 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v22795: u32 = (v22794 as u64).wrapping_sub(v22793 as u64)
        as u32;
    let mut v22796: u32 = (v22788 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v22797: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v22798: u32 = v22797 as u32;
    let mut v22799: u32 = (v22798 as u64
        & 31 as u64 as u64) as u32;
    let mut v22800: u32 = ((v22796 as u64) << v22799) as u32;
    let mut v22801: u32 = ((v22800 as u64) << 1 as u64)
        as u32;
    let mut v22802: u32 = (v22801 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v22803: u32 = (v22795 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v22804: u32 = (v22800 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v22805: u32 = (v22804 as u64).wrapping_sub(v22802 as u64)
        as u32;
    let mut v22806: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v22807: u32 = v22806 as u32;
    let mut v22808: u32 = (v22807 as u64
        & 31 as u64 as u64) as u32;
    let mut v22809: u32 = (v22803 as u64 >> v22808) as u32;
    let mut v22810: u32 = ((v22809 as u64) << 1 as u64)
        as u32;
    let mut v22811: u32 = (v22810 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v22812: u32 = (v22809 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v22813: u32 = (v22812 as u64).wrapping_sub(v22811 as u64)
        as u32;
    let mut v22814: u32 = (v22813 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v22815: u32 = (v22805 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v22816: u32 = (v22815 as u64 | v22814 as u64) as u32;
    let mut v22817: u32 = ((v22816 as u64) << 1 as u64)
        as u32;
    let mut v22818: u32 = (v22817 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v22819: u32 = (v22816 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v22820: u32 = (v22819 as u64).wrapping_sub(v22818 as u64)
        as u32;
    let mut v22821: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v22822: u64 = v22821 ^ (*s).v14059;
    let mut v22823: u32 = v22822 as u32;
    let mut v22824: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22825: u64 = v22779.wrapping_add(v22824);
    let mut v22826: u64 = profile_read((*s).ctx, v22825, 1 as u64);
    let mut v22827: u32 = (v22820 as u64 ^ v22823 as u64) as u32;
    let mut v22828: u32 = (v22827 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v22829: u64 = v22828 as u64;
    let mut v22830: u64 = v22826 << 2 as u64;
    let mut v22831: u64 = v22830 & 1020 as u64 as u64;
    let mut v22832: u64 = v22831.wrapping_add(v22824);
    profile_write((*s).ctx, v22832, 4 as u64, v22829);
    let mut v22834: u64 = (*s)
        .v14058
        .wrapping_add(1020 as u64 as u64);
    let mut v22835: u64 = profile_read((*s).ctx, v22834, 4 as u64);
    let mut v22836: u64 = v22835 ^ (*s).v14157;
    let mut v22837: u32 = v22836 as u32;
    let mut v22838: u32 = (v22837 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v22839: u64 = v22838 as u64;
    let mut v22840: u64 = v22699
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v22840);
    let mut v22842: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v22843: u32 = (v22705 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v22844: u64 = v22779.wrapping_add(v22842);
    profile_write((*s).ctx, v22844, 4 as u64, v22839);
    let mut v22846: u64 = v22843 as i32 as u64;
    let mut v22847: u64 = v22846 << 2 as u64;
    let mut v22848: u64 = v22847.wrapping_add((*s).v61);
    let mut v22849: u64 = profile_read((*s).ctx, v22848, 4 as u64);
    let mut v22850: u64 = v22849
        & 4294967295 as u64 as u64;
    let mut v22851: u8 = ((v22850 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v22851 != 0 {
        return 78 as u32
    } else {
        (*s).v68 = 183106 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_78(mut s: *mut forward_state) -> u32 {
    let mut v22853: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v22854: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v22855: u32 = v22854 as u32;
    let mut v22856: u32 = (v22855 as u64
        & 58 as u64 as u64) as u32;
    let mut v22857: u32 = ((v22855 as u64) << 1 as u64)
        as u32;
    let mut v22858: u32 = (v22857 as u64
        & 16 as u64 as u64) as u32;
    let mut v22859: u32 = v22853 as u32;
    let mut v22860: u32 = (v22859 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v22861: u32 = (v22856 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v22862: u32 = (v22861 as u64).wrapping_sub(v22858 as u64)
        as u32;
    let mut v22863: u64 = v22860 as i32 as u64;
    let mut v22864: u32 = (v22862 as u64 >> 1 as u64)
        as u32;
    let mut v22865: u32 = (v22864 as u64
        & 127 as u64 as u64) as u32;
    let mut v22866: u32 = (v22865 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v22867: u32 = ((v22866 as u64) << 1 as u64)
        as u32;
    let mut v22868: u32 = (v22867 as u64
        & 96 as u64 as u64) as u32;
    let mut v22869: u32 = (v22866 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v22870: u32 = (v22869 as u64).wrapping_sub(v22868 as u64)
        as u32;
    let mut v22871: u32 = (v22870 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v22872: u32 = ((v22871 as u64) << 1 as u64)
        as u32;
    let mut v22873: u32 = (v22872 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v22874: u32 = (v22871 as u64).wrapping_sub(v22873 as u64)
        as u32;
    let mut v22875: u32 = (v22874 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v22876: u32 = (v22875 as u64
        ^ 428247127 as u64 as u64) as u32;
    let mut v22877: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v22878: u32 = v22877 as u32;
    let mut v22879: u32 = (v22876 as u64 & v22878 as u64) as u32;
    let mut v22880: u32 = ((v22879 as u64) << 1 as u64)
        as u32;
    let mut v22881: u32 = (v22880 as u64
        & 206 as u64 as u64) as u32;
    let mut v22882: u32 = (v22879 as u64).wrapping_sub(v22881 as u64)
        as u32;
    let mut v22883: u8 = v22882 as u8;
    let mut v22884: u8 = (v22883 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v22885: u8 = (v22884 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v22886: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v22887: u8 = v22886 as u8;
    let mut v22888: u8 = (v22887 as u64
        & 31 as u64 as u64) as u8;
    let mut v22889: u8 = (v22885 as u64 >> v22888 as i32)
        as u8;
    let mut v22890: u64 = v22863 << 3 as u64;
    let mut v22891: u64 = v22890.wrapping_add((*s).v84);
    let mut v22892: u64 = profile_read((*s).ctx, v22891, 8 as u64);
    let mut v22893: u8 = ((v22889 as u64) << 1 as u64)
        as u8;
    let mut v22894: u8 = v22875 as u8;
    let mut v22895: u8 = (v22894 as u64
        ^ 87 as u64 as u64) as u8;
    let mut v22896: u8 = (v22893 as u64
        & 20 as u64 as u64) as u8;
    let mut v22897: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v22898: u8 = v22897 as u8;
    let mut v22899: u8 = (v22898 as u64
        & 31 as u64 as u64) as u8;
    let mut v22900: u8 = ((v22895 as u64) << v22899 as i32)
        as u8;
    let mut v22901: u8 = ((v22900 as u64) << 1 as u64)
        as u8;
    let mut v22902: u8 = (v22901 as u64
        & 100 as u64 as u64) as u8;
    let mut v22903: u64 = v22892
        .wrapping_add(18446744072017982302 as u64 as u64);
    let mut v22904: u64 = profile_read((*s).ctx, v22903, 4 as u64);
    let mut v22905: u32 = v22904 as u32;
    let mut v22906: u32 = (v22905 as u64
        ^ 2885863561 as u64 as u64) as u32;
    let mut v22907: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v22908: u32 = v22907 as u32;
    let mut v22909: u32 = (v22906 as u64 & v22908 as u64) as u32;
    let mut v22910: u32 = ((v22909 as u64) << 1 as u64)
        as u32;
    let mut v22911: u32 = (v22910 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v22912: u32 = (v22909 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v22913: u32 = (v22912 as u64).wrapping_sub(v22911 as u64)
        as u32;
    let mut v22914: u8 = (v22889 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v22915: u8 = (v22914 as u64).wrapping_sub(v22896 as u64)
        as u8;
    let mut v22916: u8 = (v22900 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v22917: u8 = (v22916 as u64).wrapping_sub(v22902 as u64)
        as u8;
    let mut v22918: u32 = (v22913 as u64 >> 1 as u64)
        as u32;
    let mut v22919: u8 = (v22917 as u64 ^ v22915 as u64) as u8;
    let mut v22920: u8 = (v22919 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v22921: u8 = (v22920 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v22922: u32 = v22921 as u32;
    let mut v22923: u64 = v22921 as u64;
    let mut v22924: u32 = (v22922 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v22925: u32 = ((v22922 as u64) << 1 as u64)
        as u32;
    let mut v22926: u32 = (v22925 as u64
        & 500 as u64 as u64) as u32;
    let mut v22927: u32 = (v22924 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v22928: u32 = (v22927 as u64).wrapping_add(v22926 as u64)
        as u32;
    let mut v22929: u64 = v22928 as u64;
    let mut v22930: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22931: u32 = (v22918 as u64 ^ v22905 as u64) as u32;
    let mut v22932: u32 = (v22931 as u64
        ^ 2724497121 as u64 as u64) as u32;
    let mut v22933: u64 = v22923 << 2 as u64;
    let mut v22934: u64 = v22933.wrapping_add(v22930);
    profile_write((*s).ctx, v22934, 4 as u64, v22929);
    let mut v22936: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v22937: u32 = v22936 as u32;
    let mut v22938: u32 = (v22932 as u64 & v22937 as u64) as u32;
    let mut v22939: u32 = ((v22938 as u64) << 1 as u64)
        as u32;
    let mut v22940: u32 = (v22939 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v22941: u32 = (v22938 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v22942: u32 = (v22941 as u64).wrapping_sub(v22940 as u64)
        as u32;
    let mut v22943: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v22944: u32 = v22943 as u32;
    let mut v22945: u32 = (v22932 as u64 & v22944 as u64) as u32;
    let mut v22946: u32 = ((v22945 as u64) << 1 as u64)
        as u32;
    let mut v22947: u32 = (v22946 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v22948: u32 = (v22945 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v22949: u32 = (v22948 as u64).wrapping_sub(v22947 as u64)
        as u32;
    let mut v22950: u32 = (v22942 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v22951: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v22952: u32 = v22951 as u32;
    let mut v22953: u32 = (v22952 as u64
        & 31 as u64 as u64) as u32;
    let mut v22954: u32 = ((v22950 as u64) << v22953) as u32;
    let mut v22955: u32 = ((v22954 as u64) << 1 as u64)
        as u32;
    let mut v22956: u32 = (v22955 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v22957: u32 = (v22949 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v22958: u32 = (v22954 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v22959: u32 = (v22958 as u64).wrapping_sub(v22956 as u64)
        as u32;
    let mut v22960: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v22961: u32 = v22960 as u32;
    let mut v22962: u32 = (v22961 as u64
        & 31 as u64 as u64) as u32;
    let mut v22963: u32 = (v22957 as u64 >> v22962) as u32;
    let mut v22964: u32 = ((v22963 as u64) << 1 as u64)
        as u32;
    let mut v22965: u32 = (v22964 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v22966: u32 = (v22963 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v22967: u32 = (v22966 as u64).wrapping_sub(v22965 as u64)
        as u32;
    let mut v22968: u32 = (v22967 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v22969: u32 = (v22959 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v22970: u32 = (v22969 as u64 | v22968 as u64) as u32;
    let mut v22971: u32 = ((v22970 as u64) << 1 as u64)
        as u32;
    let mut v22972: u32 = (v22971 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v22973: u32 = (v22970 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v22974: u32 = (v22973 as u64).wrapping_sub(v22972 as u64)
        as u32;
    let mut v22975: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v22976: u64 = v22975 ^ (*s).v14059;
    let mut v22977: u32 = v22976 as u32;
    let mut v22978: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v22979: u64 = v22933.wrapping_add(v22978);
    let mut v22980: u64 = profile_read((*s).ctx, v22979, 1 as u64);
    let mut v22981: u32 = (v22974 as u64 ^ v22977 as u64) as u32;
    let mut v22982: u32 = (v22981 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v22983: u64 = v22982 as u64;
    let mut v22984: u64 = v22980 << 2 as u64;
    let mut v22985: u64 = v22984 & 1020 as u64 as u64;
    let mut v22986: u64 = v22985.wrapping_add(v22978);
    profile_write((*s).ctx, v22986, 4 as u64, v22983);
    let mut v22988: u64 = (*s)
        .v14058
        .wrapping_add(1008 as u64 as u64);
    let mut v22989: u64 = profile_read((*s).ctx, v22988, 4 as u64);
    let mut v22990: u64 = v22989 ^ (*s).v14157;
    let mut v22991: u32 = v22990 as u32;
    let mut v22992: u32 = (v22991 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v22993: u64 = v22992 as u64;
    let mut v22994: u64 = v22853
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v22994);
    let mut v22996: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v22997: u32 = (v22859 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v22998: u64 = v22933.wrapping_add(v22996);
    profile_write((*s).ctx, v22998, 4 as u64, v22993);
    let mut v23000: u64 = v22997 as i32 as u64;
    let mut v23001: u64 = v23000 << 2 as u64;
    let mut v23002: u64 = v23001.wrapping_add((*s).v61);
    let mut v23003: u64 = profile_read((*s).ctx, v23002, 4 as u64);
    let mut v23004: u64 = v23003
        & 4294967295 as u64 as u64;
    let mut v23005: u8 = ((v23004 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v23005 != 0 {
        return 79 as u32
    } else {
        (*s).v68 = 183258 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_79(mut s: *mut forward_state) -> u32 {
    let mut v23007: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v23008: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v23009: u32 = v23008 as u32;
    let mut v23010: u32 = (v23009 as u64
        & 59 as u64 as u64) as u32;
    let mut v23011: u32 = ((v23009 as u64) << 1 as u64)
        as u32;
    let mut v23012: u32 = (v23011 as u64
        & 18 as u64 as u64) as u32;
    let mut v23013: u32 = v23007 as u32;
    let mut v23014: u32 = (v23013 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v23015: u32 = (v23010 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v23016: u32 = (v23015 as u64).wrapping_sub(v23012 as u64)
        as u32;
    let mut v23017: u64 = v23014 as i32 as u64;
    let mut v23018: u32 = (v23016 as u64 >> 1 as u64)
        as u32;
    let mut v23019: u32 = (v23018 as u64
        & 127 as u64 as u64) as u32;
    let mut v23020: u32 = (v23019 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v23021: u32 = ((v23020 as u64) << 1 as u64)
        as u32;
    let mut v23022: u32 = (v23021 as u64
        & 96 as u64 as u64) as u32;
    let mut v23023: u32 = (v23020 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v23024: u32 = (v23023 as u64).wrapping_sub(v23022 as u64)
        as u32;
    let mut v23025: u32 = (v23024 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v23026: u32 = ((v23025 as u64) << 1 as u64)
        as u32;
    let mut v23027: u32 = (v23026 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v23028: u32 = (v23025 as u64).wrapping_sub(v23027 as u64)
        as u32;
    let mut v23029: u32 = (v23028 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v23030: u32 = (v23029 as u64
        ^ 428247126 as u64 as u64) as u32;
    let mut v23031: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v23032: u32 = v23031 as u32;
    let mut v23033: u32 = (v23030 as u64 & v23032 as u64) as u32;
    let mut v23034: u32 = ((v23033 as u64) << 1 as u64)
        as u32;
    let mut v23035: u32 = (v23034 as u64
        & 206 as u64 as u64) as u32;
    let mut v23036: u32 = (v23033 as u64).wrapping_sub(v23035 as u64)
        as u32;
    let mut v23037: u8 = v23036 as u8;
    let mut v23038: u8 = (v23037 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v23039: u8 = (v23038 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v23040: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v23041: u8 = v23040 as u8;
    let mut v23042: u8 = (v23041 as u64
        & 31 as u64 as u64) as u8;
    let mut v23043: u8 = (v23039 as u64 >> v23042 as i32)
        as u8;
    let mut v23044: u64 = v23017 << 3 as u64;
    let mut v23045: u64 = v23044.wrapping_add((*s).v84);
    let mut v23046: u64 = profile_read((*s).ctx, v23045, 8 as u64);
    let mut v23047: u8 = ((v23043 as u64) << 1 as u64)
        as u8;
    let mut v23048: u8 = v23029 as u8;
    let mut v23049: u8 = (v23048 as u64
        ^ 86 as u64 as u64) as u8;
    let mut v23050: u8 = (v23047 as u64
        & 20 as u64 as u64) as u8;
    let mut v23051: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v23052: u8 = v23051 as u8;
    let mut v23053: u8 = (v23052 as u64
        & 31 as u64 as u64) as u8;
    let mut v23054: u8 = ((v23049 as u64) << v23053 as i32)
        as u8;
    let mut v23055: u8 = ((v23054 as u64) << 1 as u64)
        as u8;
    let mut v23056: u8 = (v23055 as u64
        & 100 as u64 as u64) as u8;
    let mut v23057: u64 = v23046
        .wrapping_add(18446744072017982298 as u64 as u64);
    let mut v23058: u64 = profile_read((*s).ctx, v23057, 4 as u64);
    let mut v23059: u32 = v23058 as u32;
    let mut v23060: u32 = (v23059 as u64
        ^ 2885863560 as u64 as u64) as u32;
    let mut v23061: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v23062: u32 = v23061 as u32;
    let mut v23063: u32 = (v23060 as u64 & v23062 as u64) as u32;
    let mut v23064: u32 = ((v23063 as u64) << 1 as u64)
        as u32;
    let mut v23065: u32 = (v23064 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v23066: u32 = (v23063 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v23067: u32 = (v23066 as u64).wrapping_sub(v23065 as u64)
        as u32;
    let mut v23068: u8 = (v23043 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v23069: u8 = (v23068 as u64).wrapping_sub(v23050 as u64)
        as u8;
    let mut v23070: u8 = (v23054 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v23071: u8 = (v23070 as u64).wrapping_sub(v23056 as u64)
        as u8;
    let mut v23072: u32 = (v23067 as u64 >> 1 as u64)
        as u32;
    let mut v23073: u8 = (v23071 as u64 ^ v23069 as u64) as u8;
    let mut v23074: u8 = (v23073 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v23075: u8 = (v23074 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v23076: u32 = v23075 as u32;
    let mut v23077: u64 = v23075 as u64;
    let mut v23078: u32 = (v23076 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v23079: u32 = ((v23076 as u64) << 1 as u64)
        as u32;
    let mut v23080: u32 = (v23079 as u64
        & 500 as u64 as u64) as u32;
    let mut v23081: u32 = (v23078 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v23082: u32 = (v23081 as u64).wrapping_add(v23080 as u64)
        as u32;
    let mut v23083: u64 = v23082 as u64;
    let mut v23084: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23085: u32 = (v23072 as u64 ^ v23059 as u64) as u32;
    let mut v23086: u32 = (v23085 as u64
        ^ 2724497120 as u64 as u64) as u32;
    let mut v23087: u64 = v23077 << 2 as u64;
    let mut v23088: u64 = v23087.wrapping_add(v23084);
    profile_write((*s).ctx, v23088, 4 as u64, v23083);
    let mut v23090: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v23091: u32 = v23090 as u32;
    let mut v23092: u32 = (v23086 as u64 & v23091 as u64) as u32;
    let mut v23093: u32 = ((v23092 as u64) << 1 as u64)
        as u32;
    let mut v23094: u32 = (v23093 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v23095: u32 = (v23092 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v23096: u32 = (v23095 as u64).wrapping_sub(v23094 as u64)
        as u32;
    let mut v23097: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v23098: u32 = v23097 as u32;
    let mut v23099: u32 = (v23086 as u64 & v23098 as u64) as u32;
    let mut v23100: u32 = ((v23099 as u64) << 1 as u64)
        as u32;
    let mut v23101: u32 = (v23100 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v23102: u32 = (v23099 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v23103: u32 = (v23102 as u64).wrapping_sub(v23101 as u64)
        as u32;
    let mut v23104: u32 = (v23096 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v23105: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v23106: u32 = v23105 as u32;
    let mut v23107: u32 = (v23106 as u64
        & 31 as u64 as u64) as u32;
    let mut v23108: u32 = ((v23104 as u64) << v23107) as u32;
    let mut v23109: u32 = ((v23108 as u64) << 1 as u64)
        as u32;
    let mut v23110: u32 = (v23109 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v23111: u32 = (v23103 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v23112: u32 = (v23108 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v23113: u32 = (v23112 as u64).wrapping_sub(v23110 as u64)
        as u32;
    let mut v23114: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v23115: u32 = v23114 as u32;
    let mut v23116: u32 = (v23115 as u64
        & 31 as u64 as u64) as u32;
    let mut v23117: u32 = (v23111 as u64 >> v23116) as u32;
    let mut v23118: u32 = ((v23117 as u64) << 1 as u64)
        as u32;
    let mut v23119: u32 = (v23118 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v23120: u32 = (v23117 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v23121: u32 = (v23120 as u64).wrapping_sub(v23119 as u64)
        as u32;
    let mut v23122: u32 = (v23121 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v23123: u32 = (v23113 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v23124: u32 = (v23123 as u64 | v23122 as u64) as u32;
    let mut v23125: u32 = ((v23124 as u64) << 1 as u64)
        as u32;
    let mut v23126: u32 = (v23125 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v23127: u32 = (v23124 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v23128: u32 = (v23127 as u64).wrapping_sub(v23126 as u64)
        as u32;
    let mut v23129: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v23130: u64 = v23129 ^ (*s).v14059;
    let mut v23131: u32 = v23130 as u32;
    let mut v23132: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23133: u64 = v23087.wrapping_add(v23132);
    let mut v23134: u64 = profile_read((*s).ctx, v23133, 1 as u64);
    let mut v23135: u32 = (v23128 as u64 ^ v23131 as u64) as u32;
    let mut v23136: u32 = (v23135 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v23137: u64 = v23136 as u64;
    let mut v23138: u64 = v23134 << 2 as u64;
    let mut v23139: u64 = v23138 & 1020 as u64 as u64;
    let mut v23140: u64 = v23139.wrapping_add(v23132);
    profile_write((*s).ctx, v23140, 4 as u64, v23137);
    let mut v23142: u64 = (*s)
        .v14058
        .wrapping_add(1012 as u64 as u64);
    let mut v23143: u64 = profile_read((*s).ctx, v23142, 4 as u64);
    let mut v23144: u64 = v23143 ^ (*s).v14157;
    let mut v23145: u32 = v23144 as u32;
    let mut v23146: u32 = (v23145 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v23147: u64 = v23146 as u64;
    let mut v23148: u64 = v23007
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v23148);
    let mut v23150: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v23151: u32 = (v23013 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v23152: u64 = v23087.wrapping_add(v23150);
    profile_write((*s).ctx, v23152, 4 as u64, v23147);
    let mut v23154: u64 = v23151 as i32 as u64;
    let mut v23155: u64 = v23154 << 2 as u64;
    let mut v23156: u64 = v23155.wrapping_add((*s).v61);
    let mut v23157: u64 = profile_read((*s).ctx, v23156, 4 as u64);
    let mut v23158: u64 = v23157
        & 4294967295 as u64 as u64;
    let mut v23159: u8 = ((v23158 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v23159 != 0 {
        return 80 as u32
    } else {
        (*s).v68 = 183410 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_80(mut s: *mut forward_state) -> u32 {
    let mut v23161: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v23162: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v23163: u32 = v23162 as u32;
    let mut v23164: u32 = (v23163 as u64
        & 60 as u64 as u64) as u32;
    let mut v23165: u32 = ((v23163 as u64) << 1 as u64)
        as u32;
    let mut v23166: u32 = (v23165 as u64
        & 24 as u64 as u64) as u32;
    let mut v23167: u32 = v23161 as u32;
    let mut v23168: u32 = (v23167 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v23169: u32 = (v23164 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v23170: u32 = (v23169 as u64).wrapping_sub(v23166 as u64)
        as u32;
    let mut v23171: u64 = v23168 as i32 as u64;
    let mut v23172: u32 = (v23170 as u64 >> 1 as u64)
        as u32;
    let mut v23173: u32 = (v23172 as u64
        & 126 as u64 as u64) as u32;
    let mut v23174: u32 = (v23173 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v23175: u32 = ((v23174 as u64) << 1 as u64)
        as u32;
    let mut v23176: u32 = (v23175 as u64
        & 96 as u64 as u64) as u32;
    let mut v23177: u32 = (v23174 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v23178: u32 = (v23177 as u64).wrapping_sub(v23176 as u64)
        as u32;
    let mut v23179: u32 = (v23178 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v23180: u32 = ((v23179 as u64) << 1 as u64)
        as u32;
    let mut v23181: u32 = (v23180 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v23182: u32 = (v23179 as u64).wrapping_sub(v23181 as u64)
        as u32;
    let mut v23183: u32 = (v23182 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v23184: u32 = (v23183 as u64
        ^ 428247121 as u64 as u64) as u32;
    let mut v23185: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v23186: u32 = v23185 as u32;
    let mut v23187: u32 = (v23184 as u64 & v23186 as u64) as u32;
    let mut v23188: u32 = ((v23187 as u64) << 1 as u64)
        as u32;
    let mut v23189: u32 = (v23188 as u64
        & 206 as u64 as u64) as u32;
    let mut v23190: u32 = (v23187 as u64).wrapping_sub(v23189 as u64)
        as u32;
    let mut v23191: u8 = v23190 as u8;
    let mut v23192: u8 = (v23191 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v23193: u8 = (v23192 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v23194: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v23195: u8 = v23194 as u8;
    let mut v23196: u8 = (v23195 as u64
        & 31 as u64 as u64) as u8;
    let mut v23197: u8 = (v23193 as u64 >> v23196 as i32)
        as u8;
    let mut v23198: u64 = v23171 << 3 as u64;
    let mut v23199: u64 = v23198.wrapping_add((*s).v84);
    let mut v23200: u64 = profile_read((*s).ctx, v23199, 8 as u64);
    let mut v23201: u8 = ((v23197 as u64) << 1 as u64)
        as u8;
    let mut v23202: u8 = v23183 as u8;
    let mut v23203: u8 = (v23202 as u64
        ^ 81 as u64 as u64) as u8;
    let mut v23204: u8 = (v23201 as u64
        & 20 as u64 as u64) as u8;
    let mut v23205: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v23206: u8 = v23205 as u8;
    let mut v23207: u8 = (v23206 as u64
        & 31 as u64 as u64) as u8;
    let mut v23208: u8 = ((v23203 as u64) << v23207 as i32)
        as u8;
    let mut v23209: u8 = ((v23208 as u64) << 1 as u64)
        as u8;
    let mut v23210: u8 = (v23209 as u64
        & 100 as u64 as u64) as u8;
    let mut v23211: u64 = v23200
        .wrapping_add(18446744072017982294 as u64 as u64);
    let mut v23212: u64 = profile_read((*s).ctx, v23211, 4 as u64);
    let mut v23213: u32 = v23212 as u32;
    let mut v23214: u32 = (v23213 as u64
        ^ 2885863567 as u64 as u64) as u32;
    let mut v23215: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v23216: u32 = v23215 as u32;
    let mut v23217: u32 = (v23214 as u64 & v23216 as u64) as u32;
    let mut v23218: u32 = ((v23217 as u64) << 1 as u64)
        as u32;
    let mut v23219: u32 = (v23218 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v23220: u32 = (v23217 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v23221: u32 = (v23220 as u64).wrapping_sub(v23219 as u64)
        as u32;
    let mut v23222: u8 = (v23197 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v23223: u8 = (v23222 as u64).wrapping_sub(v23204 as u64)
        as u8;
    let mut v23224: u8 = (v23208 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v23225: u8 = (v23224 as u64).wrapping_sub(v23210 as u64)
        as u8;
    let mut v23226: u32 = (v23221 as u64 >> 1 as u64)
        as u32;
    let mut v23227: u8 = (v23225 as u64 ^ v23223 as u64) as u8;
    let mut v23228: u8 = (v23227 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v23229: u8 = (v23228 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v23230: u32 = v23229 as u32;
    let mut v23231: u64 = v23229 as u64;
    let mut v23232: u32 = (v23230 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v23233: u32 = ((v23230 as u64) << 1 as u64)
        as u32;
    let mut v23234: u32 = (v23233 as u64
        & 500 as u64 as u64) as u32;
    let mut v23235: u32 = (v23232 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v23236: u32 = (v23235 as u64).wrapping_add(v23234 as u64)
        as u32;
    let mut v23237: u64 = v23236 as u64;
    let mut v23238: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23239: u32 = (v23226 as u64 ^ v23213 as u64) as u32;
    let mut v23240: u32 = (v23239 as u64
        ^ 2724497127 as u64 as u64) as u32;
    let mut v23241: u64 = v23231 << 2 as u64;
    let mut v23242: u64 = v23241.wrapping_add(v23238);
    profile_write((*s).ctx, v23242, 4 as u64, v23237);
    let mut v23244: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v23245: u32 = v23244 as u32;
    let mut v23246: u32 = (v23240 as u64 & v23245 as u64) as u32;
    let mut v23247: u32 = ((v23246 as u64) << 1 as u64)
        as u32;
    let mut v23248: u32 = (v23247 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v23249: u32 = (v23246 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v23250: u32 = (v23249 as u64).wrapping_sub(v23248 as u64)
        as u32;
    let mut v23251: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v23252: u32 = v23251 as u32;
    let mut v23253: u32 = (v23240 as u64 & v23252 as u64) as u32;
    let mut v23254: u32 = ((v23253 as u64) << 1 as u64)
        as u32;
    let mut v23255: u32 = (v23254 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v23256: u32 = (v23253 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v23257: u32 = (v23256 as u64).wrapping_sub(v23255 as u64)
        as u32;
    let mut v23258: u32 = (v23250 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v23259: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v23260: u32 = v23259 as u32;
    let mut v23261: u32 = (v23260 as u64
        & 31 as u64 as u64) as u32;
    let mut v23262: u32 = ((v23258 as u64) << v23261) as u32;
    let mut v23263: u32 = ((v23262 as u64) << 1 as u64)
        as u32;
    let mut v23264: u32 = (v23263 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v23265: u32 = (v23257 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v23266: u32 = (v23262 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v23267: u32 = (v23266 as u64).wrapping_sub(v23264 as u64)
        as u32;
    let mut v23268: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v23269: u32 = v23268 as u32;
    let mut v23270: u32 = (v23269 as u64
        & 31 as u64 as u64) as u32;
    let mut v23271: u32 = (v23265 as u64 >> v23270) as u32;
    let mut v23272: u32 = ((v23271 as u64) << 1 as u64)
        as u32;
    let mut v23273: u32 = (v23272 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v23274: u32 = (v23271 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v23275: u32 = (v23274 as u64).wrapping_sub(v23273 as u64)
        as u32;
    let mut v23276: u32 = (v23275 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v23277: u32 = (v23267 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v23278: u32 = (v23277 as u64 | v23276 as u64) as u32;
    let mut v23279: u32 = ((v23278 as u64) << 1 as u64)
        as u32;
    let mut v23280: u32 = (v23279 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v23281: u32 = (v23278 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v23282: u32 = (v23281 as u64).wrapping_sub(v23280 as u64)
        as u32;
    let mut v23283: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v23284: u64 = v23283 ^ (*s).v14059;
    let mut v23285: u32 = v23284 as u32;
    let mut v23286: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23287: u64 = v23241.wrapping_add(v23286);
    let mut v23288: u64 = profile_read((*s).ctx, v23287, 1 as u64);
    let mut v23289: u32 = (v23282 as u64 ^ v23285 as u64) as u32;
    let mut v23290: u32 = (v23289 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v23291: u64 = v23290 as u64;
    let mut v23292: u64 = v23288 << 2 as u64;
    let mut v23293: u64 = v23292 & 1020 as u64 as u64;
    let mut v23294: u64 = v23293.wrapping_add(v23286);
    profile_write((*s).ctx, v23294, 4 as u64, v23291);
    let mut v23296: u64 = (*s)
        .v14058
        .wrapping_add(1000 as u64 as u64);
    let mut v23297: u64 = profile_read((*s).ctx, v23296, 4 as u64);
    let mut v23298: u64 = v23297 ^ (*s).v14157;
    let mut v23299: u32 = v23298 as u32;
    let mut v23300: u32 = (v23299 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v23301: u64 = v23300 as u64;
    let mut v23302: u64 = v23161
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v23302);
    let mut v23304: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v23305: u32 = (v23167 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v23306: u64 = v23241.wrapping_add(v23304);
    profile_write((*s).ctx, v23306, 4 as u64, v23301);
    let mut v23308: u64 = v23305 as i32 as u64;
    let mut v23309: u64 = v23308 << 2 as u64;
    let mut v23310: u64 = v23309.wrapping_add((*s).v61);
    let mut v23311: u64 = profile_read((*s).ctx, v23310, 4 as u64);
    let mut v23312: u64 = v23311
        & 4294967295 as u64 as u64;
    let mut v23313: u8 = ((v23312 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v23313 != 0 {
        return 81 as u32
    } else {
        (*s).v68 = 183562 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_81(mut s: *mut forward_state) -> u32 {
    let mut v23315: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v23316: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v23317: u32 = v23316 as u32;
    let mut v23318: u32 = (v23317 as u64
        & 61 as u64 as u64) as u32;
    let mut v23319: u32 = ((v23317 as u64) << 1 as u64)
        as u32;
    let mut v23320: u32 = (v23319 as u64
        & 26 as u64 as u64) as u32;
    let mut v23321: u32 = v23315 as u32;
    let mut v23322: u32 = (v23321 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v23323: u32 = (v23318 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v23324: u32 = (v23323 as u64).wrapping_sub(v23320 as u64)
        as u32;
    let mut v23325: u64 = v23322 as i32 as u64;
    let mut v23326: u32 = (v23324 as u64 >> 1 as u64)
        as u32;
    let mut v23327: u32 = (v23326 as u64
        & 127 as u64 as u64) as u32;
    let mut v23328: u32 = (v23327 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v23329: u32 = ((v23328 as u64) << 1 as u64)
        as u32;
    let mut v23330: u32 = (v23329 as u64
        & 96 as u64 as u64) as u32;
    let mut v23331: u32 = (v23328 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v23332: u32 = (v23331 as u64).wrapping_sub(v23330 as u64)
        as u32;
    let mut v23333: u32 = (v23332 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v23334: u32 = ((v23333 as u64) << 1 as u64)
        as u32;
    let mut v23335: u32 = (v23334 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v23336: u32 = (v23333 as u64).wrapping_sub(v23335 as u64)
        as u32;
    let mut v23337: u32 = (v23336 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v23338: u32 = (v23337 as u64
        ^ 428247120 as u64 as u64) as u32;
    let mut v23339: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v23340: u32 = v23339 as u32;
    let mut v23341: u32 = (v23338 as u64 & v23340 as u64) as u32;
    let mut v23342: u32 = ((v23341 as u64) << 1 as u64)
        as u32;
    let mut v23343: u32 = (v23342 as u64
        & 206 as u64 as u64) as u32;
    let mut v23344: u32 = (v23341 as u64).wrapping_sub(v23343 as u64)
        as u32;
    let mut v23345: u8 = v23344 as u8;
    let mut v23346: u8 = (v23345 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v23347: u8 = (v23346 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v23348: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v23349: u8 = v23348 as u8;
    let mut v23350: u8 = (v23349 as u64
        & 31 as u64 as u64) as u8;
    let mut v23351: u8 = (v23347 as u64 >> v23350 as i32)
        as u8;
    let mut v23352: u64 = v23325 << 3 as u64;
    let mut v23353: u64 = v23352.wrapping_add((*s).v84);
    let mut v23354: u64 = profile_read((*s).ctx, v23353, 8 as u64);
    let mut v23355: u8 = ((v23351 as u64) << 1 as u64)
        as u8;
    let mut v23356: u8 = v23337 as u8;
    let mut v23357: u8 = (v23356 as u64
        ^ 80 as u64 as u64) as u8;
    let mut v23358: u8 = (v23355 as u64
        & 20 as u64 as u64) as u8;
    let mut v23359: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v23360: u8 = v23359 as u8;
    let mut v23361: u8 = (v23360 as u64
        & 31 as u64 as u64) as u8;
    let mut v23362: u8 = ((v23357 as u64) << v23361 as i32)
        as u8;
    let mut v23363: u8 = ((v23362 as u64) << 1 as u64)
        as u8;
    let mut v23364: u8 = (v23363 as u64
        & 100 as u64 as u64) as u8;
    let mut v23365: u64 = v23354
        .wrapping_add(18446744072017982290 as u64 as u64);
    let mut v23366: u64 = profile_read((*s).ctx, v23365, 4 as u64);
    let mut v23367: u32 = v23366 as u32;
    let mut v23368: u32 = (v23367 as u64
        ^ 2885863566 as u64 as u64) as u32;
    let mut v23369: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v23370: u32 = v23369 as u32;
    let mut v23371: u32 = (v23368 as u64 & v23370 as u64) as u32;
    let mut v23372: u32 = ((v23371 as u64) << 1 as u64)
        as u32;
    let mut v23373: u32 = (v23372 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v23374: u32 = (v23371 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v23375: u32 = (v23374 as u64).wrapping_sub(v23373 as u64)
        as u32;
    let mut v23376: u8 = (v23351 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v23377: u8 = (v23376 as u64).wrapping_sub(v23358 as u64)
        as u8;
    let mut v23378: u8 = (v23362 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v23379: u8 = (v23378 as u64).wrapping_sub(v23364 as u64)
        as u8;
    let mut v23380: u32 = (v23375 as u64 >> 1 as u64)
        as u32;
    let mut v23381: u8 = (v23379 as u64 ^ v23377 as u64) as u8;
    let mut v23382: u8 = (v23381 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v23383: u8 = (v23382 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v23384: u32 = v23383 as u32;
    let mut v23385: u64 = v23383 as u64;
    let mut v23386: u32 = (v23384 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v23387: u32 = ((v23384 as u64) << 1 as u64)
        as u32;
    let mut v23388: u32 = (v23387 as u64
        & 500 as u64 as u64) as u32;
    let mut v23389: u32 = (v23386 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v23390: u32 = (v23389 as u64).wrapping_add(v23388 as u64)
        as u32;
    let mut v23391: u64 = v23390 as u64;
    let mut v23392: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23393: u32 = (v23380 as u64 ^ v23367 as u64) as u32;
    let mut v23394: u32 = (v23393 as u64
        ^ 2724497126 as u64 as u64) as u32;
    let mut v23395: u64 = v23385 << 2 as u64;
    let mut v23396: u64 = v23395.wrapping_add(v23392);
    profile_write((*s).ctx, v23396, 4 as u64, v23391);
    let mut v23398: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v23399: u32 = v23398 as u32;
    let mut v23400: u32 = (v23394 as u64 & v23399 as u64) as u32;
    let mut v23401: u32 = ((v23400 as u64) << 1 as u64)
        as u32;
    let mut v23402: u32 = (v23401 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v23403: u32 = (v23400 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v23404: u32 = (v23403 as u64).wrapping_sub(v23402 as u64)
        as u32;
    let mut v23405: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v23406: u32 = v23405 as u32;
    let mut v23407: u32 = (v23394 as u64 & v23406 as u64) as u32;
    let mut v23408: u32 = ((v23407 as u64) << 1 as u64)
        as u32;
    let mut v23409: u32 = (v23408 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v23410: u32 = (v23407 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v23411: u32 = (v23410 as u64).wrapping_sub(v23409 as u64)
        as u32;
    let mut v23412: u32 = (v23404 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v23413: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v23414: u32 = v23413 as u32;
    let mut v23415: u32 = (v23414 as u64
        & 31 as u64 as u64) as u32;
    let mut v23416: u32 = ((v23412 as u64) << v23415) as u32;
    let mut v23417: u32 = ((v23416 as u64) << 1 as u64)
        as u32;
    let mut v23418: u32 = (v23417 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v23419: u32 = (v23411 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v23420: u32 = (v23416 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v23421: u32 = (v23420 as u64).wrapping_sub(v23418 as u64)
        as u32;
    let mut v23422: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v23423: u32 = v23422 as u32;
    let mut v23424: u32 = (v23423 as u64
        & 31 as u64 as u64) as u32;
    let mut v23425: u32 = (v23419 as u64 >> v23424) as u32;
    let mut v23426: u32 = ((v23425 as u64) << 1 as u64)
        as u32;
    let mut v23427: u32 = (v23426 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v23428: u32 = (v23425 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v23429: u32 = (v23428 as u64).wrapping_sub(v23427 as u64)
        as u32;
    let mut v23430: u32 = (v23429 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v23431: u32 = (v23421 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v23432: u32 = (v23431 as u64 | v23430 as u64) as u32;
    let mut v23433: u32 = ((v23432 as u64) << 1 as u64)
        as u32;
    let mut v23434: u32 = (v23433 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v23435: u32 = (v23432 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v23436: u32 = (v23435 as u64).wrapping_sub(v23434 as u64)
        as u32;
    let mut v23437: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v23438: u64 = v23437 ^ (*s).v14059;
    let mut v23439: u32 = v23438 as u32;
    let mut v23440: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23441: u64 = v23395.wrapping_add(v23440);
    let mut v23442: u64 = profile_read((*s).ctx, v23441, 1 as u64);
    let mut v23443: u32 = (v23436 as u64 ^ v23439 as u64) as u32;
    let mut v23444: u32 = (v23443 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v23445: u64 = v23444 as u64;
    let mut v23446: u64 = v23442 << 2 as u64;
    let mut v23447: u64 = v23446 & 1020 as u64 as u64;
    let mut v23448: u64 = v23447.wrapping_add(v23440);
    profile_write((*s).ctx, v23448, 4 as u64, v23445);
    let mut v23450: u64 = (*s)
        .v14058
        .wrapping_add(1004 as u64 as u64);
    let mut v23451: u64 = profile_read((*s).ctx, v23450, 4 as u64);
    let mut v23452: u64 = v23451 ^ (*s).v14157;
    let mut v23453: u32 = v23452 as u32;
    let mut v23454: u32 = (v23453 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v23455: u64 = v23454 as u64;
    let mut v23456: u64 = v23315
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v23456);
    let mut v23458: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v23459: u32 = (v23321 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v23460: u64 = v23395.wrapping_add(v23458);
    profile_write((*s).ctx, v23460, 4 as u64, v23455);
    let mut v23462: u64 = v23459 as i32 as u64;
    let mut v23463: u64 = v23462 << 2 as u64;
    let mut v23464: u64 = v23463.wrapping_add((*s).v61);
    let mut v23465: u64 = profile_read((*s).ctx, v23464, 4 as u64);
    let mut v23466: u64 = v23465
        & 4294967295 as u64 as u64;
    let mut v23467: u8 = ((v23466 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v23467 != 0 {
        return 82 as u32
    } else {
        (*s).v68 = 183714 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_82(mut s: *mut forward_state) -> u32 {
    let mut v23469: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v23470: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v23471: u32 = v23470 as u32;
    let mut v23472: u32 = (v23471 as u64
        & 62 as u64 as u64) as u32;
    let mut v23473: u32 = ((v23471 as u64) << 1 as u64)
        as u32;
    let mut v23474: u32 = (v23473 as u64
        & 24 as u64 as u64) as u32;
    let mut v23475: u32 = v23469 as u32;
    let mut v23476: u32 = (v23475 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v23477: u32 = (v23472 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v23478: u32 = (v23477 as u64).wrapping_sub(v23474 as u64)
        as u32;
    let mut v23479: u64 = v23476 as i32 as u64;
    let mut v23480: u32 = (v23478 as u64 >> 1 as u64)
        as u32;
    let mut v23481: u32 = (v23480 as u64
        & 127 as u64 as u64) as u32;
    let mut v23482: u32 = (v23481 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v23483: u32 = ((v23482 as u64) << 1 as u64)
        as u32;
    let mut v23484: u32 = (v23483 as u64
        & 96 as u64 as u64) as u32;
    let mut v23485: u32 = (v23482 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v23486: u32 = (v23485 as u64).wrapping_sub(v23484 as u64)
        as u32;
    let mut v23487: u32 = (v23486 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v23488: u32 = ((v23487 as u64) << 1 as u64)
        as u32;
    let mut v23489: u32 = (v23488 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v23490: u32 = (v23487 as u64).wrapping_sub(v23489 as u64)
        as u32;
    let mut v23491: u32 = (v23490 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v23492: u32 = (v23491 as u64
        ^ 428247123 as u64 as u64) as u32;
    let mut v23493: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v23494: u32 = v23493 as u32;
    let mut v23495: u32 = (v23492 as u64 & v23494 as u64) as u32;
    let mut v23496: u32 = ((v23495 as u64) << 1 as u64)
        as u32;
    let mut v23497: u32 = (v23496 as u64
        & 206 as u64 as u64) as u32;
    let mut v23498: u32 = (v23495 as u64).wrapping_sub(v23497 as u64)
        as u32;
    let mut v23499: u8 = v23498 as u8;
    let mut v23500: u8 = (v23499 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v23501: u8 = (v23500 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v23502: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v23503: u8 = v23502 as u8;
    let mut v23504: u8 = (v23503 as u64
        & 31 as u64 as u64) as u8;
    let mut v23505: u8 = (v23501 as u64 >> v23504 as i32)
        as u8;
    let mut v23506: u64 = v23479 << 3 as u64;
    let mut v23507: u64 = v23506.wrapping_add((*s).v84);
    let mut v23508: u64 = profile_read((*s).ctx, v23507, 8 as u64);
    let mut v23509: u8 = ((v23505 as u64) << 1 as u64)
        as u8;
    let mut v23510: u8 = v23491 as u8;
    let mut v23511: u8 = (v23510 as u64
        ^ 83 as u64 as u64) as u8;
    let mut v23512: u8 = (v23509 as u64
        & 20 as u64 as u64) as u8;
    let mut v23513: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v23514: u8 = v23513 as u8;
    let mut v23515: u8 = (v23514 as u64
        & 31 as u64 as u64) as u8;
    let mut v23516: u8 = ((v23511 as u64) << v23515 as i32)
        as u8;
    let mut v23517: u8 = ((v23516 as u64) << 1 as u64)
        as u8;
    let mut v23518: u8 = (v23517 as u64
        & 100 as u64 as u64) as u8;
    let mut v23519: u64 = v23508
        .wrapping_add(18446744072017982286 as u64 as u64);
    let mut v23520: u64 = profile_read((*s).ctx, v23519, 4 as u64);
    let mut v23521: u32 = v23520 as u32;
    let mut v23522: u32 = (v23521 as u64
        ^ 2885863565 as u64 as u64) as u32;
    let mut v23523: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v23524: u32 = v23523 as u32;
    let mut v23525: u32 = (v23522 as u64 & v23524 as u64) as u32;
    let mut v23526: u32 = ((v23525 as u64) << 1 as u64)
        as u32;
    let mut v23527: u32 = (v23526 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v23528: u32 = (v23525 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v23529: u32 = (v23528 as u64).wrapping_sub(v23527 as u64)
        as u32;
    let mut v23530: u8 = (v23505 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v23531: u8 = (v23530 as u64).wrapping_sub(v23512 as u64)
        as u8;
    let mut v23532: u8 = (v23516 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v23533: u8 = (v23532 as u64).wrapping_sub(v23518 as u64)
        as u8;
    let mut v23534: u32 = (v23529 as u64 >> 1 as u64)
        as u32;
    let mut v23535: u8 = (v23533 as u64 ^ v23531 as u64) as u8;
    let mut v23536: u8 = (v23535 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v23537: u8 = (v23536 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v23538: u32 = v23537 as u32;
    let mut v23539: u64 = v23537 as u64;
    let mut v23540: u32 = (v23538 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v23541: u32 = ((v23538 as u64) << 1 as u64)
        as u32;
    let mut v23542: u32 = (v23541 as u64
        & 500 as u64 as u64) as u32;
    let mut v23543: u32 = (v23540 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v23544: u32 = (v23543 as u64).wrapping_add(v23542 as u64)
        as u32;
    let mut v23545: u64 = v23544 as u64;
    let mut v23546: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23547: u32 = (v23534 as u64 ^ v23521 as u64) as u32;
    let mut v23548: u32 = (v23547 as u64
        ^ 2724497125 as u64 as u64) as u32;
    let mut v23549: u64 = v23539 << 2 as u64;
    let mut v23550: u64 = v23549.wrapping_add(v23546);
    profile_write((*s).ctx, v23550, 4 as u64, v23545);
    let mut v23552: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v23553: u32 = v23552 as u32;
    let mut v23554: u32 = (v23548 as u64 & v23553 as u64) as u32;
    let mut v23555: u32 = ((v23554 as u64) << 1 as u64)
        as u32;
    let mut v23556: u32 = (v23555 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v23557: u32 = (v23554 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v23558: u32 = (v23557 as u64).wrapping_sub(v23556 as u64)
        as u32;
    let mut v23559: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v23560: u32 = v23559 as u32;
    let mut v23561: u32 = (v23548 as u64 & v23560 as u64) as u32;
    let mut v23562: u32 = ((v23561 as u64) << 1 as u64)
        as u32;
    let mut v23563: u32 = (v23562 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v23564: u32 = (v23561 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v23565: u32 = (v23564 as u64).wrapping_sub(v23563 as u64)
        as u32;
    let mut v23566: u32 = (v23558 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v23567: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v23568: u32 = v23567 as u32;
    let mut v23569: u32 = (v23568 as u64
        & 31 as u64 as u64) as u32;
    let mut v23570: u32 = ((v23566 as u64) << v23569) as u32;
    let mut v23571: u32 = ((v23570 as u64) << 1 as u64)
        as u32;
    let mut v23572: u32 = (v23571 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v23573: u32 = (v23565 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v23574: u32 = (v23570 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v23575: u32 = (v23574 as u64).wrapping_sub(v23572 as u64)
        as u32;
    let mut v23576: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v23577: u32 = v23576 as u32;
    let mut v23578: u32 = (v23577 as u64
        & 31 as u64 as u64) as u32;
    let mut v23579: u32 = (v23573 as u64 >> v23578) as u32;
    let mut v23580: u32 = ((v23579 as u64) << 1 as u64)
        as u32;
    let mut v23581: u32 = (v23580 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v23582: u32 = (v23579 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v23583: u32 = (v23582 as u64).wrapping_sub(v23581 as u64)
        as u32;
    let mut v23584: u32 = (v23583 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v23585: u32 = (v23575 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v23586: u32 = (v23585 as u64 | v23584 as u64) as u32;
    let mut v23587: u32 = ((v23586 as u64) << 1 as u64)
        as u32;
    let mut v23588: u32 = (v23587 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v23589: u32 = (v23586 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v23590: u32 = (v23589 as u64).wrapping_sub(v23588 as u64)
        as u32;
    let mut v23591: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v23592: u64 = v23591 ^ (*s).v14059;
    let mut v23593: u32 = v23592 as u32;
    let mut v23594: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23595: u64 = v23549.wrapping_add(v23594);
    let mut v23596: u64 = profile_read((*s).ctx, v23595, 1 as u64);
    let mut v23597: u32 = (v23590 as u64 ^ v23593 as u64) as u32;
    let mut v23598: u32 = (v23597 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v23599: u64 = v23598 as u64;
    let mut v23600: u64 = v23596 << 2 as u64;
    let mut v23601: u64 = v23600 & 1020 as u64 as u64;
    let mut v23602: u64 = v23601.wrapping_add(v23594);
    profile_write((*s).ctx, v23602, 4 as u64, v23599);
    let mut v23604: u64 = (*s)
        .v14058
        .wrapping_add(992 as u64 as u64);
    let mut v23605: u64 = profile_read((*s).ctx, v23604, 4 as u64);
    let mut v23606: u64 = v23605 ^ (*s).v14157;
    let mut v23607: u32 = v23606 as u32;
    let mut v23608: u32 = (v23607 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v23609: u64 = v23608 as u64;
    let mut v23610: u64 = v23469
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v23610);
    let mut v23612: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v23613: u32 = (v23475 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v23614: u64 = v23549.wrapping_add(v23612);
    profile_write((*s).ctx, v23614, 4 as u64, v23609);
    let mut v23616: u64 = v23613 as i32 as u64;
    let mut v23617: u64 = v23616 << 2 as u64;
    let mut v23618: u64 = v23617.wrapping_add((*s).v61);
    let mut v23619: u64 = profile_read((*s).ctx, v23618, 4 as u64);
    let mut v23620: u64 = v23619
        & 4294967295 as u64 as u64;
    let mut v23621: u8 = ((v23620 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v23621 != 0 {
        return 83 as u32
    } else {
        (*s).v68 = 183866 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_83(mut s: *mut forward_state) -> u32 {
    let mut v23623: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v23624: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v23625: u32 = v23624 as u32;
    let mut v23626: u32 = (v23625 as u64
        & 63 as u64 as u64) as u32;
    let mut v23627: u32 = ((v23625 as u64) << 1 as u64)
        as u32;
    let mut v23628: u32 = (v23627 as u64
        & 26 as u64 as u64) as u32;
    let mut v23629: u32 = v23623 as u32;
    let mut v23630: u32 = (v23629 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v23631: u32 = (v23626 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v23632: u32 = (v23631 as u64).wrapping_sub(v23628 as u64)
        as u32;
    let mut v23633: u64 = v23630 as i32 as u64;
    let mut v23634: u32 = (v23632 as u64 >> 1 as u64)
        as u32;
    let mut v23635: u32 = (v23634 as u64
        & 127 as u64 as u64) as u32;
    let mut v23636: u32 = (v23635 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v23637: u32 = ((v23636 as u64) << 1 as u64)
        as u32;
    let mut v23638: u32 = (v23637 as u64
        & 96 as u64 as u64) as u32;
    let mut v23639: u32 = (v23636 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v23640: u32 = (v23639 as u64).wrapping_sub(v23638 as u64)
        as u32;
    let mut v23641: u32 = (v23640 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v23642: u32 = ((v23641 as u64) << 1 as u64)
        as u32;
    let mut v23643: u32 = (v23642 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v23644: u32 = (v23641 as u64).wrapping_sub(v23643 as u64)
        as u32;
    let mut v23645: u32 = (v23644 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v23646: u32 = (v23645 as u64
        ^ 428247122 as u64 as u64) as u32;
    let mut v23647: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v23648: u32 = v23647 as u32;
    let mut v23649: u32 = (v23646 as u64 & v23648 as u64) as u32;
    let mut v23650: u32 = ((v23649 as u64) << 1 as u64)
        as u32;
    let mut v23651: u32 = (v23650 as u64
        & 206 as u64 as u64) as u32;
    let mut v23652: u32 = (v23649 as u64).wrapping_sub(v23651 as u64)
        as u32;
    let mut v23653: u8 = v23652 as u8;
    let mut v23654: u8 = (v23653 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v23655: u8 = (v23654 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v23656: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v23657: u8 = v23656 as u8;
    let mut v23658: u8 = (v23657 as u64
        & 31 as u64 as u64) as u8;
    let mut v23659: u8 = (v23655 as u64 >> v23658 as i32)
        as u8;
    let mut v23660: u64 = v23633 << 3 as u64;
    let mut v23661: u64 = v23660.wrapping_add((*s).v84);
    let mut v23662: u64 = profile_read((*s).ctx, v23661, 8 as u64);
    let mut v23663: u8 = ((v23659 as u64) << 1 as u64)
        as u8;
    let mut v23664: u8 = v23645 as u8;
    let mut v23665: u8 = (v23664 as u64
        ^ 82 as u64 as u64) as u8;
    let mut v23666: u8 = (v23663 as u64
        & 20 as u64 as u64) as u8;
    let mut v23667: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v23668: u8 = v23667 as u8;
    let mut v23669: u8 = (v23668 as u64
        & 31 as u64 as u64) as u8;
    let mut v23670: u8 = ((v23665 as u64) << v23669 as i32)
        as u8;
    let mut v23671: u8 = ((v23670 as u64) << 1 as u64)
        as u8;
    let mut v23672: u8 = (v23671 as u64
        & 100 as u64 as u64) as u8;
    let mut v23673: u64 = v23662
        .wrapping_add(18446744072017982282 as u64 as u64);
    let mut v23674: u64 = profile_read((*s).ctx, v23673, 4 as u64);
    let mut v23675: u32 = v23674 as u32;
    let mut v23676: u32 = (v23675 as u64
        ^ 2885863564 as u64 as u64) as u32;
    let mut v23677: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v23678: u32 = v23677 as u32;
    let mut v23679: u32 = (v23676 as u64 & v23678 as u64) as u32;
    let mut v23680: u32 = ((v23679 as u64) << 1 as u64)
        as u32;
    let mut v23681: u32 = (v23680 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v23682: u32 = (v23679 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v23683: u32 = (v23682 as u64).wrapping_sub(v23681 as u64)
        as u32;
    let mut v23684: u8 = (v23659 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v23685: u8 = (v23684 as u64).wrapping_sub(v23666 as u64)
        as u8;
    let mut v23686: u8 = (v23670 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v23687: u8 = (v23686 as u64).wrapping_sub(v23672 as u64)
        as u8;
    let mut v23688: u32 = (v23683 as u64 >> 1 as u64)
        as u32;
    let mut v23689: u8 = (v23687 as u64 ^ v23685 as u64) as u8;
    let mut v23690: u8 = (v23689 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v23691: u8 = (v23690 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v23692: u32 = v23691 as u32;
    let mut v23693: u64 = v23691 as u64;
    let mut v23694: u32 = (v23692 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v23695: u32 = ((v23692 as u64) << 1 as u64)
        as u32;
    let mut v23696: u32 = (v23695 as u64
        & 500 as u64 as u64) as u32;
    let mut v23697: u32 = (v23694 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v23698: u32 = (v23697 as u64).wrapping_add(v23696 as u64)
        as u32;
    let mut v23699: u64 = v23698 as u64;
    let mut v23700: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23701: u32 = (v23688 as u64 ^ v23675 as u64) as u32;
    let mut v23702: u32 = (v23701 as u64
        ^ 2724497124 as u64 as u64) as u32;
    let mut v23703: u64 = v23693 << 2 as u64;
    let mut v23704: u64 = v23703.wrapping_add(v23700);
    profile_write((*s).ctx, v23704, 4 as u64, v23699);
    let mut v23706: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v23707: u32 = v23706 as u32;
    let mut v23708: u32 = (v23702 as u64 & v23707 as u64) as u32;
    let mut v23709: u32 = ((v23708 as u64) << 1 as u64)
        as u32;
    let mut v23710: u32 = (v23709 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v23711: u32 = (v23708 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v23712: u32 = (v23711 as u64).wrapping_sub(v23710 as u64)
        as u32;
    let mut v23713: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v23714: u32 = v23713 as u32;
    let mut v23715: u32 = (v23702 as u64 & v23714 as u64) as u32;
    let mut v23716: u32 = ((v23715 as u64) << 1 as u64)
        as u32;
    let mut v23717: u32 = (v23716 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v23718: u32 = (v23715 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v23719: u32 = (v23718 as u64).wrapping_sub(v23717 as u64)
        as u32;
    let mut v23720: u32 = (v23712 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v23721: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v23722: u32 = v23721 as u32;
    let mut v23723: u32 = (v23722 as u64
        & 31 as u64 as u64) as u32;
    let mut v23724: u32 = ((v23720 as u64) << v23723) as u32;
    let mut v23725: u32 = ((v23724 as u64) << 1 as u64)
        as u32;
    let mut v23726: u32 = (v23725 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v23727: u32 = (v23719 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v23728: u32 = (v23724 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v23729: u32 = (v23728 as u64).wrapping_sub(v23726 as u64)
        as u32;
    let mut v23730: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v23731: u32 = v23730 as u32;
    let mut v23732: u32 = (v23731 as u64
        & 31 as u64 as u64) as u32;
    let mut v23733: u32 = (v23727 as u64 >> v23732) as u32;
    let mut v23734: u32 = ((v23733 as u64) << 1 as u64)
        as u32;
    let mut v23735: u32 = (v23734 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v23736: u32 = (v23733 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v23737: u32 = (v23736 as u64).wrapping_sub(v23735 as u64)
        as u32;
    let mut v23738: u32 = (v23737 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v23739: u32 = (v23729 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v23740: u32 = (v23739 as u64 | v23738 as u64) as u32;
    let mut v23741: u32 = ((v23740 as u64) << 1 as u64)
        as u32;
    let mut v23742: u32 = (v23741 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v23743: u32 = (v23740 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v23744: u32 = (v23743 as u64).wrapping_sub(v23742 as u64)
        as u32;
    let mut v23745: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v23746: u64 = v23745 ^ (*s).v14059;
    let mut v23747: u32 = v23746 as u32;
    let mut v23748: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23749: u64 = v23703.wrapping_add(v23748);
    let mut v23750: u64 = profile_read((*s).ctx, v23749, 1 as u64);
    let mut v23751: u32 = (v23744 as u64 ^ v23747 as u64) as u32;
    let mut v23752: u32 = (v23751 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v23753: u64 = v23752 as u64;
    let mut v23754: u64 = v23750 << 2 as u64;
    let mut v23755: u64 = v23754 & 1020 as u64 as u64;
    let mut v23756: u64 = v23755.wrapping_add(v23748);
    profile_write((*s).ctx, v23756, 4 as u64, v23753);
    let mut v23758: u64 = (*s)
        .v14058
        .wrapping_add(996 as u64 as u64);
    let mut v23759: u64 = profile_read((*s).ctx, v23758, 4 as u64);
    let mut v23760: u64 = v23759 ^ (*s).v14157;
    let mut v23761: u32 = v23760 as u32;
    let mut v23762: u32 = (v23761 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v23763: u64 = v23762 as u64;
    let mut v23764: u64 = v23623
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v23764);
    let mut v23766: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v23767: u32 = (v23629 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v23768: u64 = v23703.wrapping_add(v23766);
    profile_write((*s).ctx, v23768, 4 as u64, v23763);
    let mut v23770: u64 = v23767 as i32 as u64;
    let mut v23771: u64 = v23770 << 2 as u64;
    let mut v23772: u64 = v23771.wrapping_add((*s).v61);
    let mut v23773: u64 = profile_read((*s).ctx, v23772, 4 as u64);
    let mut v23774: u64 = v23773
        & 4294967295 as u64 as u64;
    let mut v23775: u8 = ((v23774 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v23775 != 0 {
        return 84 as u32
    } else {
        (*s).v68 = 184018 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_84(mut s: *mut forward_state) -> u32 {
    let mut v23777: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v23778: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v23779: u32 = v23778 as u32;
    let mut v23780: u32 = v23777 as u32;
    let mut v23781: u32 = (v23780 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v23782: u64 = v23781 as i32 as u64;
    let mut v23783: u32 = (v23779 as u64 >> 1 as u64)
        as u32;
    let mut v23784: u32 = (v23783 as u64
        & 32 as u64 as u64) as u32;
    let mut v23785: u32 = (v23784 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v23786: u32 = ((v23785 as u64) << 1 as u64)
        as u32;
    let mut v23787: u32 = (v23786 as u64
        & 64 as u64 as u64) as u32;
    let mut v23788: u32 = (v23785 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v23789: u32 = (v23788 as u64).wrapping_sub(v23787 as u64)
        as u32;
    let mut v23790: u32 = (v23789 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v23791: u32 = ((v23790 as u64) << 1 as u64)
        as u32;
    let mut v23792: u32 = (v23791 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v23793: u32 = (v23790 as u64).wrapping_sub(v23792 as u64)
        as u32;
    let mut v23794: u32 = (v23793 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v23795: u32 = (v23794 as u64
        ^ 428247085 as u64 as u64) as u32;
    let mut v23796: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v23797: u32 = v23796 as u32;
    let mut v23798: u32 = (v23795 as u64 & v23797 as u64) as u32;
    let mut v23799: u32 = ((v23798 as u64) << 1 as u64)
        as u32;
    let mut v23800: u32 = (v23799 as u64
        & 206 as u64 as u64) as u32;
    let mut v23801: u32 = (v23798 as u64).wrapping_sub(v23800 as u64)
        as u32;
    let mut v23802: u8 = v23801 as u8;
    let mut v23803: u8 = (v23802 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v23804: u8 = (v23803 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v23805: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v23806: u8 = v23805 as u8;
    let mut v23807: u8 = (v23806 as u64
        & 31 as u64 as u64) as u8;
    let mut v23808: u8 = (v23804 as u64 >> v23807 as i32)
        as u8;
    let mut v23809: u64 = v23782 << 3 as u64;
    let mut v23810: u64 = v23809.wrapping_add((*s).v84);
    let mut v23811: u64 = profile_read((*s).ctx, v23810, 8 as u64);
    let mut v23812: u8 = ((v23808 as u64) << 1 as u64)
        as u8;
    let mut v23813: u8 = v23794 as u8;
    let mut v23814: u8 = (v23813 as u64
        ^ 45 as u64 as u64) as u8;
    let mut v23815: u8 = (v23812 as u64
        & 20 as u64 as u64) as u8;
    let mut v23816: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v23817: u8 = v23816 as u8;
    let mut v23818: u8 = (v23817 as u64
        & 31 as u64 as u64) as u8;
    let mut v23819: u8 = ((v23814 as u64) << v23818 as i32)
        as u8;
    let mut v23820: u8 = ((v23819 as u64) << 1 as u64)
        as u8;
    let mut v23821: u8 = (v23820 as u64
        & 100 as u64 as u64) as u8;
    let mut v23822: u64 = v23811
        .wrapping_add(18446744072017982406 as u64 as u64);
    let mut v23823: u64 = profile_read((*s).ctx, v23822, 4 as u64);
    let mut v23824: u32 = v23823 as u32;
    let mut v23825: u32 = (v23824 as u64
        ^ 2885863667 as u64 as u64) as u32;
    let mut v23826: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v23827: u32 = v23826 as u32;
    let mut v23828: u32 = (v23825 as u64 & v23827 as u64) as u32;
    let mut v23829: u32 = ((v23828 as u64) << 1 as u64)
        as u32;
    let mut v23830: u32 = (v23829 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v23831: u32 = (v23828 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v23832: u32 = (v23831 as u64).wrapping_sub(v23830 as u64)
        as u32;
    let mut v23833: u8 = (v23808 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v23834: u8 = (v23833 as u64).wrapping_sub(v23815 as u64)
        as u8;
    let mut v23835: u8 = (v23819 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v23836: u8 = (v23835 as u64).wrapping_sub(v23821 as u64)
        as u8;
    let mut v23837: u32 = (v23832 as u64 >> 1 as u64)
        as u32;
    let mut v23838: u8 = (v23836 as u64 ^ v23834 as u64) as u8;
    let mut v23839: u8 = (v23838 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v23840: u8 = (v23839 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v23841: u32 = v23840 as u32;
    let mut v23842: u64 = v23840 as u64;
    let mut v23843: u32 = (v23841 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v23844: u32 = ((v23841 as u64) << 1 as u64)
        as u32;
    let mut v23845: u32 = (v23844 as u64
        & 500 as u64 as u64) as u32;
    let mut v23846: u32 = (v23843 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v23847: u32 = (v23846 as u64).wrapping_add(v23845 as u64)
        as u32;
    let mut v23848: u64 = v23847 as u64;
    let mut v23849: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23850: u32 = (v23837 as u64 ^ v23824 as u64) as u32;
    let mut v23851: u32 = (v23850 as u64
        ^ 2724497051 as u64 as u64) as u32;
    let mut v23852: u64 = v23842 << 2 as u64;
    let mut v23853: u64 = v23852.wrapping_add(v23849);
    profile_write((*s).ctx, v23853, 4 as u64, v23848);
    let mut v23855: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v23856: u32 = v23855 as u32;
    let mut v23857: u32 = (v23851 as u64 & v23856 as u64) as u32;
    let mut v23858: u32 = ((v23857 as u64) << 1 as u64)
        as u32;
    let mut v23859: u32 = (v23858 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v23860: u32 = (v23857 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v23861: u32 = (v23860 as u64).wrapping_sub(v23859 as u64)
        as u32;
    let mut v23862: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v23863: u32 = v23862 as u32;
    let mut v23864: u32 = (v23851 as u64 & v23863 as u64) as u32;
    let mut v23865: u32 = ((v23864 as u64) << 1 as u64)
        as u32;
    let mut v23866: u32 = (v23865 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v23867: u32 = (v23864 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v23868: u32 = (v23867 as u64).wrapping_sub(v23866 as u64)
        as u32;
    let mut v23869: u32 = (v23861 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v23870: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v23871: u32 = v23870 as u32;
    let mut v23872: u32 = (v23871 as u64
        & 31 as u64 as u64) as u32;
    let mut v23873: u32 = ((v23869 as u64) << v23872) as u32;
    let mut v23874: u32 = ((v23873 as u64) << 1 as u64)
        as u32;
    let mut v23875: u32 = (v23874 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v23876: u32 = (v23868 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v23877: u32 = (v23873 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v23878: u32 = (v23877 as u64).wrapping_sub(v23875 as u64)
        as u32;
    let mut v23879: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v23880: u32 = v23879 as u32;
    let mut v23881: u32 = (v23880 as u64
        & 31 as u64 as u64) as u32;
    let mut v23882: u32 = (v23876 as u64 >> v23881) as u32;
    let mut v23883: u32 = ((v23882 as u64) << 1 as u64)
        as u32;
    let mut v23884: u32 = (v23883 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v23885: u32 = (v23882 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v23886: u32 = (v23885 as u64).wrapping_sub(v23884 as u64)
        as u32;
    let mut v23887: u32 = (v23886 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v23888: u32 = (v23878 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v23889: u32 = (v23888 as u64 | v23887 as u64) as u32;
    let mut v23890: u32 = ((v23889 as u64) << 1 as u64)
        as u32;
    let mut v23891: u32 = (v23890 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v23892: u32 = (v23889 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v23893: u32 = (v23892 as u64).wrapping_sub(v23891 as u64)
        as u32;
    let mut v23894: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v23895: u64 = v23894 ^ (*s).v14059;
    let mut v23896: u32 = v23895 as u32;
    let mut v23897: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v23898: u64 = v23852.wrapping_add(v23897);
    let mut v23899: u64 = profile_read((*s).ctx, v23898, 1 as u64);
    let mut v23900: u32 = (v23893 as u64 ^ v23896 as u64) as u32;
    let mut v23901: u32 = (v23900 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v23902: u64 = v23901 as u64;
    let mut v23903: u64 = v23899 << 2 as u64;
    let mut v23904: u64 = v23903 & 1020 as u64 as u64;
    let mut v23905: u64 = v23904.wrapping_add(v23897);
    profile_write((*s).ctx, v23905, 4 as u64, v23902);
    let mut v23907: u64 = (*s)
        .v14058
        .wrapping_add(536 as u64 as u64);
    let mut v23908: u64 = profile_read((*s).ctx, v23907, 4 as u64);
    let mut v23909: u64 = v23908 ^ (*s).v14157;
    let mut v23910: u32 = v23909 as u32;
    let mut v23911: u32 = (v23910 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v23912: u64 = v23911 as u64;
    let mut v23913: u64 = v23777
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v23913);
    let mut v23915: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v23916: u32 = (v23780 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v23917: u64 = v23852.wrapping_add(v23915);
    profile_write((*s).ctx, v23917, 4 as u64, v23912);
    let mut v23919: u64 = v23916 as i32 as u64;
    let mut v23920: u64 = v23919 << 2 as u64;
    let mut v23921: u64 = v23920.wrapping_add((*s).v61);
    let mut v23922: u64 = profile_read((*s).ctx, v23921, 4 as u64);
    let mut v23923: u64 = v23922
        & 4294967295 as u64 as u64;
    let mut v23924: u8 = ((v23923 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v23924 != 0 {
        return 85 as u32
    } else {
        (*s).v68 = 184170 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_85(mut s: *mut forward_state) -> u32 {
    let mut v23926: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v23927: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v23928: u32 = v23927 as u32;
    let mut v23929: u32 = (v23928 as u64
        & 65 as u64 as u64) as u32;
    let mut v23930: u32 = ((v23928 as u64) << 1 as u64)
        as u32;
    let mut v23931: u32 = (v23930 as u64
        & 2 as u64 as u64) as u32;
    let mut v23932: u32 = v23926 as u32;
    let mut v23933: u32 = (v23932 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v23934: u32 = (v23929 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v23935: u32 = (v23934 as u64).wrapping_sub(v23931 as u64)
        as u32;
    let mut v23936: u64 = v23933 as i32 as u64;
    let mut v23937: u32 = (v23935 as u64 >> 1 as u64)
        as u32;
    let mut v23938: u32 = (v23937 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v23939: u32 = ((v23938 as u64) << 1 as u64)
        as u32;
    let mut v23940: u32 = (v23939 as u64
        & 96 as u64 as u64) as u32;
    let mut v23941: u32 = (v23938 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v23942: u32 = (v23941 as u64).wrapping_sub(v23940 as u64)
        as u32;
    let mut v23943: u32 = (v23942 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v23944: u32 = ((v23943 as u64) << 1 as u64)
        as u32;
    let mut v23945: u32 = (v23944 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v23946: u32 = (v23943 as u64).wrapping_sub(v23945 as u64)
        as u32;
    let mut v23947: u32 = (v23946 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v23948: u32 = (v23947 as u64
        ^ 428247084 as u64 as u64) as u32;
    let mut v23949: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v23950: u32 = v23949 as u32;
    let mut v23951: u32 = (v23948 as u64 & v23950 as u64) as u32;
    let mut v23952: u32 = ((v23951 as u64) << 1 as u64)
        as u32;
    let mut v23953: u32 = (v23952 as u64
        & 206 as u64 as u64) as u32;
    let mut v23954: u32 = (v23951 as u64).wrapping_sub(v23953 as u64)
        as u32;
    let mut v23955: u8 = v23954 as u8;
    let mut v23956: u8 = (v23955 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v23957: u8 = (v23956 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v23958: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v23959: u8 = v23958 as u8;
    let mut v23960: u8 = (v23959 as u64
        & 31 as u64 as u64) as u8;
    let mut v23961: u8 = (v23957 as u64 >> v23960 as i32)
        as u8;
    let mut v23962: u64 = v23936 << 3 as u64;
    let mut v23963: u64 = v23962.wrapping_add((*s).v84);
    let mut v23964: u64 = profile_read((*s).ctx, v23963, 8 as u64);
    let mut v23965: u8 = ((v23961 as u64) << 1 as u64)
        as u8;
    let mut v23966: u8 = v23947 as u8;
    let mut v23967: u8 = (v23966 as u64
        ^ 44 as u64 as u64) as u8;
    let mut v23968: u8 = (v23965 as u64
        & 20 as u64 as u64) as u8;
    let mut v23969: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v23970: u8 = v23969 as u8;
    let mut v23971: u8 = (v23970 as u64
        & 31 as u64 as u64) as u8;
    let mut v23972: u8 = ((v23967 as u64) << v23971 as i32)
        as u8;
    let mut v23973: u8 = ((v23972 as u64) << 1 as u64)
        as u8;
    let mut v23974: u8 = (v23973 as u64
        & 100 as u64 as u64) as u8;
    let mut v23975: u64 = v23964
        .wrapping_add(18446744072017982402 as u64 as u64);
    let mut v23976: u64 = profile_read((*s).ctx, v23975, 4 as u64);
    let mut v23977: u32 = v23976 as u32;
    let mut v23978: u32 = (v23977 as u64
        ^ 2885863666 as u64 as u64) as u32;
    let mut v23979: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v23980: u32 = v23979 as u32;
    let mut v23981: u32 = (v23978 as u64 & v23980 as u64) as u32;
    let mut v23982: u32 = ((v23981 as u64) << 1 as u64)
        as u32;
    let mut v23983: u32 = (v23982 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v23984: u32 = (v23981 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v23985: u32 = (v23984 as u64).wrapping_sub(v23983 as u64)
        as u32;
    let mut v23986: u8 = (v23961 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v23987: u8 = (v23986 as u64).wrapping_sub(v23968 as u64)
        as u8;
    let mut v23988: u8 = (v23972 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v23989: u8 = (v23988 as u64).wrapping_sub(v23974 as u64)
        as u8;
    let mut v23990: u32 = (v23985 as u64 >> 1 as u64)
        as u32;
    let mut v23991: u8 = (v23989 as u64 ^ v23987 as u64) as u8;
    let mut v23992: u8 = (v23991 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v23993: u8 = (v23992 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v23994: u32 = v23993 as u32;
    let mut v23995: u64 = v23993 as u64;
    let mut v23996: u32 = (v23994 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v23997: u32 = ((v23994 as u64) << 1 as u64)
        as u32;
    let mut v23998: u32 = (v23997 as u64
        & 500 as u64 as u64) as u32;
    let mut v23999: u32 = (v23996 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v24000: u32 = (v23999 as u64).wrapping_add(v23998 as u64)
        as u32;
    let mut v24001: u64 = v24000 as u64;
    let mut v24002: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24003: u32 = (v23990 as u64 ^ v23977 as u64) as u32;
    let mut v24004: u32 = (v24003 as u64
        ^ 2724497050 as u64 as u64) as u32;
    let mut v24005: u64 = v23995 << 2 as u64;
    let mut v24006: u64 = v24005.wrapping_add(v24002);
    profile_write((*s).ctx, v24006, 4 as u64, v24001);
    let mut v24008: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v24009: u32 = v24008 as u32;
    let mut v24010: u32 = (v24004 as u64 & v24009 as u64) as u32;
    let mut v24011: u32 = ((v24010 as u64) << 1 as u64)
        as u32;
    let mut v24012: u32 = (v24011 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v24013: u32 = (v24010 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v24014: u32 = (v24013 as u64).wrapping_sub(v24012 as u64)
        as u32;
    let mut v24015: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v24016: u32 = v24015 as u32;
    let mut v24017: u32 = (v24004 as u64 & v24016 as u64) as u32;
    let mut v24018: u32 = ((v24017 as u64) << 1 as u64)
        as u32;
    let mut v24019: u32 = (v24018 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v24020: u32 = (v24017 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v24021: u32 = (v24020 as u64).wrapping_sub(v24019 as u64)
        as u32;
    let mut v24022: u32 = (v24014 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v24023: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v24024: u32 = v24023 as u32;
    let mut v24025: u32 = (v24024 as u64
        & 31 as u64 as u64) as u32;
    let mut v24026: u32 = ((v24022 as u64) << v24025) as u32;
    let mut v24027: u32 = ((v24026 as u64) << 1 as u64)
        as u32;
    let mut v24028: u32 = (v24027 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v24029: u32 = (v24021 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v24030: u32 = (v24026 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v24031: u32 = (v24030 as u64).wrapping_sub(v24028 as u64)
        as u32;
    let mut v24032: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v24033: u32 = v24032 as u32;
    let mut v24034: u32 = (v24033 as u64
        & 31 as u64 as u64) as u32;
    let mut v24035: u32 = (v24029 as u64 >> v24034) as u32;
    let mut v24036: u32 = ((v24035 as u64) << 1 as u64)
        as u32;
    let mut v24037: u32 = (v24036 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v24038: u32 = (v24035 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v24039: u32 = (v24038 as u64).wrapping_sub(v24037 as u64)
        as u32;
    let mut v24040: u32 = (v24039 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v24041: u32 = (v24031 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v24042: u32 = (v24041 as u64 | v24040 as u64) as u32;
    let mut v24043: u32 = ((v24042 as u64) << 1 as u64)
        as u32;
    let mut v24044: u32 = (v24043 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v24045: u32 = (v24042 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v24046: u32 = (v24045 as u64).wrapping_sub(v24044 as u64)
        as u32;
    let mut v24047: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v24048: u64 = v24047 ^ (*s).v14059;
    let mut v24049: u32 = v24048 as u32;
    let mut v24050: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24051: u64 = v24005.wrapping_add(v24050);
    let mut v24052: u64 = profile_read((*s).ctx, v24051, 1 as u64);
    let mut v24053: u32 = (v24046 as u64 ^ v24049 as u64) as u32;
    let mut v24054: u32 = (v24053 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v24055: u64 = v24054 as u64;
    let mut v24056: u64 = v24052 << 2 as u64;
    let mut v24057: u64 = v24056 & 1020 as u64 as u64;
    let mut v24058: u64 = v24057.wrapping_add(v24050);
    profile_write((*s).ctx, v24058, 4 as u64, v24055);
    let mut v24060: u64 = (*s)
        .v14058
        .wrapping_add(540 as u64 as u64);
    let mut v24061: u64 = profile_read((*s).ctx, v24060, 4 as u64);
    let mut v24062: u64 = v24061 ^ (*s).v14157;
    let mut v24063: u32 = v24062 as u32;
    let mut v24064: u32 = (v24063 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v24065: u64 = v24064 as u64;
    let mut v24066: u64 = v23926
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v24066);
    let mut v24068: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v24069: u32 = (v23932 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v24070: u64 = v24005.wrapping_add(v24068);
    profile_write((*s).ctx, v24070, 4 as u64, v24065);
    let mut v24072: u64 = v24069 as i32 as u64;
    let mut v24073: u64 = v24072 << 2 as u64;
    let mut v24074: u64 = v24073.wrapping_add((*s).v61);
    let mut v24075: u64 = profile_read((*s).ctx, v24074, 4 as u64);
    let mut v24076: u64 = v24075
        & 4294967295 as u64 as u64;
    let mut v24077: u8 = ((v24076 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v24077 != 0 {
        return 86 as u32
    } else {
        (*s).v68 = 184322 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_86(mut s: *mut forward_state) -> u32 {
    let mut v24079: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v24080: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v24081: u32 = v24080 as u32;
    let mut v24082: u32 = v24079 as u32;
    let mut v24083: u32 = (v24082 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v24084: u64 = v24083 as i32 as u64;
    let mut v24085: u32 = (v24081 as u64 >> 1 as u64)
        as u32;
    let mut v24086: u32 = (v24085 as u64
        & 33 as u64 as u64) as u32;
    let mut v24087: u32 = (v24086 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v24088: u32 = ((v24087 as u64) << 1 as u64)
        as u32;
    let mut v24089: u32 = (v24088 as u64
        & 64 as u64 as u64) as u32;
    let mut v24090: u32 = (v24087 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v24091: u32 = (v24090 as u64).wrapping_sub(v24089 as u64)
        as u32;
    let mut v24092: u32 = (v24091 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v24093: u32 = ((v24092 as u64) << 1 as u64)
        as u32;
    let mut v24094: u32 = (v24093 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v24095: u32 = (v24092 as u64).wrapping_sub(v24094 as u64)
        as u32;
    let mut v24096: u32 = (v24095 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v24097: u32 = (v24096 as u64
        ^ 428247087 as u64 as u64) as u32;
    let mut v24098: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v24099: u32 = v24098 as u32;
    let mut v24100: u32 = (v24097 as u64 & v24099 as u64) as u32;
    let mut v24101: u32 = ((v24100 as u64) << 1 as u64)
        as u32;
    let mut v24102: u32 = (v24101 as u64
        & 206 as u64 as u64) as u32;
    let mut v24103: u32 = (v24100 as u64).wrapping_sub(v24102 as u64)
        as u32;
    let mut v24104: u8 = v24103 as u8;
    let mut v24105: u8 = (v24104 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v24106: u8 = (v24105 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v24107: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v24108: u8 = v24107 as u8;
    let mut v24109: u8 = (v24108 as u64
        & 31 as u64 as u64) as u8;
    let mut v24110: u8 = (v24106 as u64 >> v24109 as i32)
        as u8;
    let mut v24111: u64 = v24084 << 3 as u64;
    let mut v24112: u64 = v24111.wrapping_add((*s).v84);
    let mut v24113: u64 = profile_read((*s).ctx, v24112, 8 as u64);
    let mut v24114: u8 = ((v24110 as u64) << 1 as u64)
        as u8;
    let mut v24115: u8 = v24096 as u8;
    let mut v24116: u8 = (v24115 as u64
        ^ 47 as u64 as u64) as u8;
    let mut v24117: u8 = (v24114 as u64
        & 20 as u64 as u64) as u8;
    let mut v24118: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v24119: u8 = v24118 as u8;
    let mut v24120: u8 = (v24119 as u64
        & 31 as u64 as u64) as u8;
    let mut v24121: u8 = ((v24116 as u64) << v24120 as i32)
        as u8;
    let mut v24122: u8 = ((v24121 as u64) << 1 as u64)
        as u8;
    let mut v24123: u8 = (v24122 as u64
        & 100 as u64 as u64) as u8;
    let mut v24124: u64 = v24113
        .wrapping_add(18446744072017982398 as u64 as u64);
    let mut v24125: u64 = profile_read((*s).ctx, v24124, 4 as u64);
    let mut v24126: u32 = v24125 as u32;
    let mut v24127: u32 = (v24126 as u64
        ^ 2885863665 as u64 as u64) as u32;
    let mut v24128: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v24129: u32 = v24128 as u32;
    let mut v24130: u32 = (v24127 as u64 & v24129 as u64) as u32;
    let mut v24131: u32 = ((v24130 as u64) << 1 as u64)
        as u32;
    let mut v24132: u32 = (v24131 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v24133: u32 = (v24130 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v24134: u32 = (v24133 as u64).wrapping_sub(v24132 as u64)
        as u32;
    let mut v24135: u8 = (v24110 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v24136: u8 = (v24135 as u64).wrapping_sub(v24117 as u64)
        as u8;
    let mut v24137: u8 = (v24121 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v24138: u8 = (v24137 as u64).wrapping_sub(v24123 as u64)
        as u8;
    let mut v24139: u32 = (v24134 as u64 >> 1 as u64)
        as u32;
    let mut v24140: u8 = (v24138 as u64 ^ v24136 as u64) as u8;
    let mut v24141: u8 = (v24140 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v24142: u8 = (v24141 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v24143: u32 = v24142 as u32;
    let mut v24144: u64 = v24142 as u64;
    let mut v24145: u32 = (v24143 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v24146: u32 = ((v24143 as u64) << 1 as u64)
        as u32;
    let mut v24147: u32 = (v24146 as u64
        & 500 as u64 as u64) as u32;
    let mut v24148: u32 = (v24145 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v24149: u32 = (v24148 as u64).wrapping_add(v24147 as u64)
        as u32;
    let mut v24150: u64 = v24149 as u64;
    let mut v24151: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24152: u32 = (v24139 as u64 ^ v24126 as u64) as u32;
    let mut v24153: u32 = (v24152 as u64
        ^ 2724497049 as u64 as u64) as u32;
    let mut v24154: u64 = v24144 << 2 as u64;
    let mut v24155: u64 = v24154.wrapping_add(v24151);
    profile_write((*s).ctx, v24155, 4 as u64, v24150);
    let mut v24157: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v24158: u32 = v24157 as u32;
    let mut v24159: u32 = (v24153 as u64 & v24158 as u64) as u32;
    let mut v24160: u32 = ((v24159 as u64) << 1 as u64)
        as u32;
    let mut v24161: u32 = (v24160 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v24162: u32 = (v24159 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v24163: u32 = (v24162 as u64).wrapping_sub(v24161 as u64)
        as u32;
    let mut v24164: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v24165: u32 = v24164 as u32;
    let mut v24166: u32 = (v24153 as u64 & v24165 as u64) as u32;
    let mut v24167: u32 = ((v24166 as u64) << 1 as u64)
        as u32;
    let mut v24168: u32 = (v24167 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v24169: u32 = (v24166 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v24170: u32 = (v24169 as u64).wrapping_sub(v24168 as u64)
        as u32;
    let mut v24171: u32 = (v24163 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v24172: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v24173: u32 = v24172 as u32;
    let mut v24174: u32 = (v24173 as u64
        & 31 as u64 as u64) as u32;
    let mut v24175: u32 = ((v24171 as u64) << v24174) as u32;
    let mut v24176: u32 = ((v24175 as u64) << 1 as u64)
        as u32;
    let mut v24177: u32 = (v24176 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v24178: u32 = (v24170 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v24179: u32 = (v24175 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v24180: u32 = (v24179 as u64).wrapping_sub(v24177 as u64)
        as u32;
    let mut v24181: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v24182: u32 = v24181 as u32;
    let mut v24183: u32 = (v24182 as u64
        & 31 as u64 as u64) as u32;
    let mut v24184: u32 = (v24178 as u64 >> v24183) as u32;
    let mut v24185: u32 = ((v24184 as u64) << 1 as u64)
        as u32;
    let mut v24186: u32 = (v24185 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v24187: u32 = (v24184 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v24188: u32 = (v24187 as u64).wrapping_sub(v24186 as u64)
        as u32;
    let mut v24189: u32 = (v24188 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v24190: u32 = (v24180 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v24191: u32 = (v24190 as u64 | v24189 as u64) as u32;
    let mut v24192: u32 = ((v24191 as u64) << 1 as u64)
        as u32;
    let mut v24193: u32 = (v24192 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v24194: u32 = (v24191 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v24195: u32 = (v24194 as u64).wrapping_sub(v24193 as u64)
        as u32;
    let mut v24196: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v24197: u64 = v24196 ^ (*s).v14059;
    let mut v24198: u32 = v24197 as u32;
    let mut v24199: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24200: u64 = v24154.wrapping_add(v24199);
    let mut v24201: u64 = profile_read((*s).ctx, v24200, 1 as u64);
    let mut v24202: u32 = (v24195 as u64 ^ v24198 as u64) as u32;
    let mut v24203: u32 = (v24202 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v24204: u64 = v24203 as u64;
    let mut v24205: u64 = v24201 << 2 as u64;
    let mut v24206: u64 = v24205 & 1020 as u64 as u64;
    let mut v24207: u64 = v24206.wrapping_add(v24199);
    profile_write((*s).ctx, v24207, 4 as u64, v24204);
    let mut v24209: u64 = (*s)
        .v14058
        .wrapping_add(528 as u64 as u64);
    let mut v24210: u64 = profile_read((*s).ctx, v24209, 4 as u64);
    let mut v24211: u64 = v24210 ^ (*s).v14157;
    let mut v24212: u32 = v24211 as u32;
    let mut v24213: u32 = (v24212 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v24214: u64 = v24213 as u64;
    let mut v24215: u64 = v24079
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v24215);
    let mut v24217: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v24218: u32 = (v24082 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v24219: u64 = v24154.wrapping_add(v24217);
    profile_write((*s).ctx, v24219, 4 as u64, v24214);
    let mut v24221: u64 = v24218 as i32 as u64;
    let mut v24222: u64 = v24221 << 2 as u64;
    let mut v24223: u64 = v24222.wrapping_add((*s).v61);
    let mut v24224: u64 = profile_read((*s).ctx, v24223, 4 as u64);
    let mut v24225: u64 = v24224
        & 4294967295 as u64 as u64;
    let mut v24226: u8 = ((v24225 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v24226 != 0 {
        return 87 as u32
    } else {
        (*s).v68 = 184474 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_87(mut s: *mut forward_state) -> u32 {
    let mut v24228: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v24229: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v24230: u32 = v24229 as u32;
    let mut v24231: u32 = (v24230 as u64
        & 67 as u64 as u64) as u32;
    let mut v24232: u32 = ((v24230 as u64) << 1 as u64)
        as u32;
    let mut v24233: u32 = (v24232 as u64
        & 2 as u64 as u64) as u32;
    let mut v24234: u32 = v24228 as u32;
    let mut v24235: u32 = (v24234 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v24236: u32 = (v24231 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v24237: u32 = (v24236 as u64).wrapping_sub(v24233 as u64)
        as u32;
    let mut v24238: u64 = v24235 as i32 as u64;
    let mut v24239: u32 = (v24237 as u64 >> 1 as u64)
        as u32;
    let mut v24240: u32 = (v24239 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v24241: u32 = ((v24240 as u64) << 1 as u64)
        as u32;
    let mut v24242: u32 = (v24241 as u64
        & 96 as u64 as u64) as u32;
    let mut v24243: u32 = (v24240 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v24244: u32 = (v24243 as u64).wrapping_sub(v24242 as u64)
        as u32;
    let mut v24245: u32 = (v24244 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v24246: u32 = ((v24245 as u64) << 1 as u64)
        as u32;
    let mut v24247: u32 = (v24246 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v24248: u32 = (v24245 as u64).wrapping_sub(v24247 as u64)
        as u32;
    let mut v24249: u32 = (v24248 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v24250: u32 = (v24249 as u64
        ^ 428247086 as u64 as u64) as u32;
    let mut v24251: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v24252: u32 = v24251 as u32;
    let mut v24253: u32 = (v24250 as u64 & v24252 as u64) as u32;
    let mut v24254: u32 = ((v24253 as u64) << 1 as u64)
        as u32;
    let mut v24255: u32 = (v24254 as u64
        & 206 as u64 as u64) as u32;
    let mut v24256: u32 = (v24253 as u64).wrapping_sub(v24255 as u64)
        as u32;
    let mut v24257: u8 = v24256 as u8;
    let mut v24258: u8 = (v24257 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v24259: u8 = (v24258 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v24260: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v24261: u8 = v24260 as u8;
    let mut v24262: u8 = (v24261 as u64
        & 31 as u64 as u64) as u8;
    let mut v24263: u8 = (v24259 as u64 >> v24262 as i32)
        as u8;
    let mut v24264: u64 = v24238 << 3 as u64;
    let mut v24265: u64 = v24264.wrapping_add((*s).v84);
    let mut v24266: u64 = profile_read((*s).ctx, v24265, 8 as u64);
    let mut v24267: u8 = ((v24263 as u64) << 1 as u64)
        as u8;
    let mut v24268: u8 = v24249 as u8;
    let mut v24269: u8 = (v24268 as u64
        ^ 46 as u64 as u64) as u8;
    let mut v24270: u8 = (v24267 as u64
        & 20 as u64 as u64) as u8;
    let mut v24271: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v24272: u8 = v24271 as u8;
    let mut v24273: u8 = (v24272 as u64
        & 31 as u64 as u64) as u8;
    let mut v24274: u8 = ((v24269 as u64) << v24273 as i32)
        as u8;
    let mut v24275: u8 = ((v24274 as u64) << 1 as u64)
        as u8;
    let mut v24276: u8 = (v24275 as u64
        & 100 as u64 as u64) as u8;
    let mut v24277: u64 = v24266
        .wrapping_add(18446744072017982394 as u64 as u64);
    let mut v24278: u64 = profile_read((*s).ctx, v24277, 4 as u64);
    let mut v24279: u32 = v24278 as u32;
    let mut v24280: u32 = (v24279 as u64
        ^ 2885863664 as u64 as u64) as u32;
    let mut v24281: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v24282: u32 = v24281 as u32;
    let mut v24283: u32 = (v24280 as u64 & v24282 as u64) as u32;
    let mut v24284: u32 = ((v24283 as u64) << 1 as u64)
        as u32;
    let mut v24285: u32 = (v24284 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v24286: u32 = (v24283 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v24287: u32 = (v24286 as u64).wrapping_sub(v24285 as u64)
        as u32;
    let mut v24288: u8 = (v24263 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v24289: u8 = (v24288 as u64).wrapping_sub(v24270 as u64)
        as u8;
    let mut v24290: u8 = (v24274 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v24291: u8 = (v24290 as u64).wrapping_sub(v24276 as u64)
        as u8;
    let mut v24292: u32 = (v24287 as u64 >> 1 as u64)
        as u32;
    let mut v24293: u8 = (v24291 as u64 ^ v24289 as u64) as u8;
    let mut v24294: u8 = (v24293 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v24295: u8 = (v24294 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v24296: u32 = v24295 as u32;
    let mut v24297: u64 = v24295 as u64;
    let mut v24298: u32 = (v24296 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v24299: u32 = ((v24296 as u64) << 1 as u64)
        as u32;
    let mut v24300: u32 = (v24299 as u64
        & 500 as u64 as u64) as u32;
    let mut v24301: u32 = (v24298 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v24302: u32 = (v24301 as u64).wrapping_add(v24300 as u64)
        as u32;
    let mut v24303: u64 = v24302 as u64;
    let mut v24304: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24305: u32 = (v24292 as u64 ^ v24279 as u64) as u32;
    let mut v24306: u32 = (v24305 as u64
        ^ 2724497048 as u64 as u64) as u32;
    let mut v24307: u64 = v24297 << 2 as u64;
    let mut v24308: u64 = v24307.wrapping_add(v24304);
    profile_write((*s).ctx, v24308, 4 as u64, v24303);
    let mut v24310: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v24311: u32 = v24310 as u32;
    let mut v24312: u32 = (v24306 as u64 & v24311 as u64) as u32;
    let mut v24313: u32 = ((v24312 as u64) << 1 as u64)
        as u32;
    let mut v24314: u32 = (v24313 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v24315: u32 = (v24312 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v24316: u32 = (v24315 as u64).wrapping_sub(v24314 as u64)
        as u32;
    let mut v24317: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v24318: u32 = v24317 as u32;
    let mut v24319: u32 = (v24306 as u64 & v24318 as u64) as u32;
    let mut v24320: u32 = ((v24319 as u64) << 1 as u64)
        as u32;
    let mut v24321: u32 = (v24320 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v24322: u32 = (v24319 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v24323: u32 = (v24322 as u64).wrapping_sub(v24321 as u64)
        as u32;
    let mut v24324: u32 = (v24316 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v24325: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v24326: u32 = v24325 as u32;
    let mut v24327: u32 = (v24326 as u64
        & 31 as u64 as u64) as u32;
    let mut v24328: u32 = ((v24324 as u64) << v24327) as u32;
    let mut v24329: u32 = ((v24328 as u64) << 1 as u64)
        as u32;
    let mut v24330: u32 = (v24329 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v24331: u32 = (v24323 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v24332: u32 = (v24328 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v24333: u32 = (v24332 as u64).wrapping_sub(v24330 as u64)
        as u32;
    let mut v24334: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v24335: u32 = v24334 as u32;
    let mut v24336: u32 = (v24335 as u64
        & 31 as u64 as u64) as u32;
    let mut v24337: u32 = (v24331 as u64 >> v24336) as u32;
    let mut v24338: u32 = ((v24337 as u64) << 1 as u64)
        as u32;
    let mut v24339: u32 = (v24338 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v24340: u32 = (v24337 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v24341: u32 = (v24340 as u64).wrapping_sub(v24339 as u64)
        as u32;
    let mut v24342: u32 = (v24341 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v24343: u32 = (v24333 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v24344: u32 = (v24343 as u64 | v24342 as u64) as u32;
    let mut v24345: u32 = ((v24344 as u64) << 1 as u64)
        as u32;
    let mut v24346: u32 = (v24345 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v24347: u32 = (v24344 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v24348: u32 = (v24347 as u64).wrapping_sub(v24346 as u64)
        as u32;
    let mut v24349: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v24350: u64 = v24349 ^ (*s).v14059;
    let mut v24351: u32 = v24350 as u32;
    let mut v24352: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24353: u64 = v24307.wrapping_add(v24352);
    let mut v24354: u64 = profile_read((*s).ctx, v24353, 1 as u64);
    let mut v24355: u32 = (v24348 as u64 ^ v24351 as u64) as u32;
    let mut v24356: u32 = (v24355 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v24357: u64 = v24356 as u64;
    let mut v24358: u64 = v24354 << 2 as u64;
    let mut v24359: u64 = v24358 & 1020 as u64 as u64;
    let mut v24360: u64 = v24359.wrapping_add(v24352);
    profile_write((*s).ctx, v24360, 4 as u64, v24357);
    let mut v24362: u64 = (*s)
        .v14058
        .wrapping_add(532 as u64 as u64);
    let mut v24363: u64 = profile_read((*s).ctx, v24362, 4 as u64);
    let mut v24364: u64 = v24363 ^ (*s).v14157;
    let mut v24365: u32 = v24364 as u32;
    let mut v24366: u32 = (v24365 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v24367: u64 = v24366 as u64;
    let mut v24368: u64 = v24228
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v24368);
    let mut v24370: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v24371: u32 = (v24234 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v24372: u64 = v24307.wrapping_add(v24370);
    profile_write((*s).ctx, v24372, 4 as u64, v24367);
    let mut v24374: u64 = v24371 as i32 as u64;
    let mut v24375: u64 = v24374 << 2 as u64;
    let mut v24376: u64 = v24375.wrapping_add((*s).v61);
    let mut v24377: u64 = profile_read((*s).ctx, v24376, 4 as u64);
    let mut v24378: u64 = v24377
        & 4294967295 as u64 as u64;
    let mut v24379: u8 = ((v24378 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v24379 != 0 {
        return 88 as u32
    } else {
        (*s).v68 = 184626 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_88(mut s: *mut forward_state) -> u32 {
    let mut v24381: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v24382: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v24383: u32 = v24382 as u32;
    let mut v24384: u32 = (v24383 as u64
        & 68 as u64 as u64) as u32;
    let mut v24385: u32 = ((v24383 as u64) << 1 as u64)
        as u32;
    let mut v24386: u32 = (v24385 as u64
        & 8 as u64 as u64) as u32;
    let mut v24387: u32 = v24381 as u32;
    let mut v24388: u32 = (v24387 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v24389: u32 = (v24384 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v24390: u32 = (v24389 as u64).wrapping_sub(v24386 as u64)
        as u32;
    let mut v24391: u64 = v24388 as i32 as u64;
    let mut v24392: u32 = (v24390 as u64 >> 1 as u64)
        as u32;
    let mut v24393: u32 = (v24392 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v24394: u32 = ((v24393 as u64) << 1 as u64)
        as u32;
    let mut v24395: u32 = (v24394 as u64
        & 96 as u64 as u64) as u32;
    let mut v24396: u32 = (v24393 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v24397: u32 = (v24396 as u64).wrapping_sub(v24395 as u64)
        as u32;
    let mut v24398: u32 = (v24397 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v24399: u32 = ((v24398 as u64) << 1 as u64)
        as u32;
    let mut v24400: u32 = (v24399 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v24401: u32 = (v24398 as u64).wrapping_sub(v24400 as u64)
        as u32;
    let mut v24402: u32 = (v24401 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v24403: u32 = (v24402 as u64
        ^ 428247081 as u64 as u64) as u32;
    let mut v24404: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v24405: u32 = v24404 as u32;
    let mut v24406: u32 = (v24403 as u64 & v24405 as u64) as u32;
    let mut v24407: u32 = ((v24406 as u64) << 1 as u64)
        as u32;
    let mut v24408: u32 = (v24407 as u64
        & 206 as u64 as u64) as u32;
    let mut v24409: u32 = (v24406 as u64).wrapping_sub(v24408 as u64)
        as u32;
    let mut v24410: u8 = v24409 as u8;
    let mut v24411: u8 = (v24410 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v24412: u8 = (v24411 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v24413: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v24414: u8 = v24413 as u8;
    let mut v24415: u8 = (v24414 as u64
        & 31 as u64 as u64) as u8;
    let mut v24416: u8 = (v24412 as u64 >> v24415 as i32)
        as u8;
    let mut v24417: u64 = v24391 << 3 as u64;
    let mut v24418: u64 = v24417.wrapping_add((*s).v84);
    let mut v24419: u64 = profile_read((*s).ctx, v24418, 8 as u64);
    let mut v24420: u8 = ((v24416 as u64) << 1 as u64)
        as u8;
    let mut v24421: u8 = v24402 as u8;
    let mut v24422: u8 = (v24421 as u64
        ^ 41 as u64 as u64) as u8;
    let mut v24423: u8 = (v24420 as u64
        & 20 as u64 as u64) as u8;
    let mut v24424: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v24425: u8 = v24424 as u8;
    let mut v24426: u8 = (v24425 as u64
        & 31 as u64 as u64) as u8;
    let mut v24427: u8 = ((v24422 as u64) << v24426 as i32)
        as u8;
    let mut v24428: u8 = ((v24427 as u64) << 1 as u64)
        as u8;
    let mut v24429: u8 = (v24428 as u64
        & 100 as u64 as u64) as u8;
    let mut v24430: u64 = v24419
        .wrapping_add(18446744072017982390 as u64 as u64);
    let mut v24431: u64 = profile_read((*s).ctx, v24430, 4 as u64);
    let mut v24432: u32 = v24431 as u32;
    let mut v24433: u32 = (v24432 as u64
        ^ 2885863671 as u64 as u64) as u32;
    let mut v24434: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v24435: u32 = v24434 as u32;
    let mut v24436: u32 = (v24433 as u64 & v24435 as u64) as u32;
    let mut v24437: u32 = ((v24436 as u64) << 1 as u64)
        as u32;
    let mut v24438: u32 = (v24437 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v24439: u32 = (v24436 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v24440: u32 = (v24439 as u64).wrapping_sub(v24438 as u64)
        as u32;
    let mut v24441: u8 = (v24416 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v24442: u8 = (v24441 as u64).wrapping_sub(v24423 as u64)
        as u8;
    let mut v24443: u8 = (v24427 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v24444: u8 = (v24443 as u64).wrapping_sub(v24429 as u64)
        as u8;
    let mut v24445: u32 = (v24440 as u64 >> 1 as u64)
        as u32;
    let mut v24446: u8 = (v24444 as u64 ^ v24442 as u64) as u8;
    let mut v24447: u8 = (v24446 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v24448: u8 = (v24447 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v24449: u32 = v24448 as u32;
    let mut v24450: u64 = v24448 as u64;
    let mut v24451: u32 = (v24449 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v24452: u32 = ((v24449 as u64) << 1 as u64)
        as u32;
    let mut v24453: u32 = (v24452 as u64
        & 500 as u64 as u64) as u32;
    let mut v24454: u32 = (v24451 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v24455: u32 = (v24454 as u64).wrapping_add(v24453 as u64)
        as u32;
    let mut v24456: u64 = v24455 as u64;
    let mut v24457: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24458: u32 = (v24445 as u64 ^ v24432 as u64) as u32;
    let mut v24459: u32 = (v24458 as u64
        ^ 2724497055 as u64 as u64) as u32;
    let mut v24460: u64 = v24450 << 2 as u64;
    let mut v24461: u64 = v24460.wrapping_add(v24457);
    profile_write((*s).ctx, v24461, 4 as u64, v24456);
    let mut v24463: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v24464: u32 = v24463 as u32;
    let mut v24465: u32 = (v24459 as u64 & v24464 as u64) as u32;
    let mut v24466: u32 = ((v24465 as u64) << 1 as u64)
        as u32;
    let mut v24467: u32 = (v24466 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v24468: u32 = (v24465 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v24469: u32 = (v24468 as u64).wrapping_sub(v24467 as u64)
        as u32;
    let mut v24470: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v24471: u32 = v24470 as u32;
    let mut v24472: u32 = (v24459 as u64 & v24471 as u64) as u32;
    let mut v24473: u32 = ((v24472 as u64) << 1 as u64)
        as u32;
    let mut v24474: u32 = (v24473 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v24475: u32 = (v24472 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v24476: u32 = (v24475 as u64).wrapping_sub(v24474 as u64)
        as u32;
    let mut v24477: u32 = (v24469 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v24478: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v24479: u32 = v24478 as u32;
    let mut v24480: u32 = (v24479 as u64
        & 31 as u64 as u64) as u32;
    let mut v24481: u32 = ((v24477 as u64) << v24480) as u32;
    let mut v24482: u32 = ((v24481 as u64) << 1 as u64)
        as u32;
    let mut v24483: u32 = (v24482 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v24484: u32 = (v24476 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v24485: u32 = (v24481 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v24486: u32 = (v24485 as u64).wrapping_sub(v24483 as u64)
        as u32;
    let mut v24487: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v24488: u32 = v24487 as u32;
    let mut v24489: u32 = (v24488 as u64
        & 31 as u64 as u64) as u32;
    let mut v24490: u32 = (v24484 as u64 >> v24489) as u32;
    let mut v24491: u32 = ((v24490 as u64) << 1 as u64)
        as u32;
    let mut v24492: u32 = (v24491 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v24493: u32 = (v24490 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v24494: u32 = (v24493 as u64).wrapping_sub(v24492 as u64)
        as u32;
    let mut v24495: u32 = (v24494 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v24496: u32 = (v24486 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v24497: u32 = (v24496 as u64 | v24495 as u64) as u32;
    let mut v24498: u32 = ((v24497 as u64) << 1 as u64)
        as u32;
    let mut v24499: u32 = (v24498 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v24500: u32 = (v24497 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v24501: u32 = (v24500 as u64).wrapping_sub(v24499 as u64)
        as u32;
    let mut v24502: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v24503: u64 = v24502 ^ (*s).v14059;
    let mut v24504: u32 = v24503 as u32;
    let mut v24505: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24506: u64 = v24460.wrapping_add(v24505);
    let mut v24507: u64 = profile_read((*s).ctx, v24506, 1 as u64);
    let mut v24508: u32 = (v24501 as u64 ^ v24504 as u64) as u32;
    let mut v24509: u32 = (v24508 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v24510: u64 = v24509 as u64;
    let mut v24511: u64 = v24507 << 2 as u64;
    let mut v24512: u64 = v24511 & 1020 as u64 as u64;
    let mut v24513: u64 = v24512.wrapping_add(v24505);
    profile_write((*s).ctx, v24513, 4 as u64, v24510);
    let mut v24515: u64 = (*s)
        .v14058
        .wrapping_add(520 as u64 as u64);
    let mut v24516: u64 = profile_read((*s).ctx, v24515, 4 as u64);
    let mut v24517: u64 = v24516 ^ (*s).v14157;
    let mut v24518: u32 = v24517 as u32;
    let mut v24519: u32 = (v24518 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v24520: u64 = v24519 as u64;
    let mut v24521: u64 = v24381
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v24521);
    let mut v24523: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v24524: u32 = (v24387 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v24525: u64 = v24460.wrapping_add(v24523);
    profile_write((*s).ctx, v24525, 4 as u64, v24520);
    let mut v24527: u64 = v24524 as i32 as u64;
    let mut v24528: u64 = v24527 << 2 as u64;
    let mut v24529: u64 = v24528.wrapping_add((*s).v61);
    let mut v24530: u64 = profile_read((*s).ctx, v24529, 4 as u64);
    let mut v24531: u64 = v24530
        & 4294967295 as u64 as u64;
    let mut v24532: u8 = ((v24531 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v24532 != 0 {
        return 89 as u32
    } else {
        (*s).v68 = 184778 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_89(mut s: *mut forward_state) -> u32 {
    let mut v24534: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v24535: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v24536: u32 = v24535 as u32;
    let mut v24537: u32 = (v24536 as u64
        & 69 as u64 as u64) as u32;
    let mut v24538: u32 = ((v24536 as u64) << 1 as u64)
        as u32;
    let mut v24539: u32 = (v24538 as u64
        & 10 as u64 as u64) as u32;
    let mut v24540: u32 = v24534 as u32;
    let mut v24541: u32 = (v24540 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v24542: u32 = (v24537 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v24543: u32 = (v24542 as u64).wrapping_sub(v24539 as u64)
        as u32;
    let mut v24544: u64 = v24541 as i32 as u64;
    let mut v24545: u32 = (v24543 as u64 >> 1 as u64)
        as u32;
    let mut v24546: u32 = (v24545 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v24547: u32 = ((v24546 as u64) << 1 as u64)
        as u32;
    let mut v24548: u32 = (v24547 as u64
        & 96 as u64 as u64) as u32;
    let mut v24549: u32 = (v24546 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v24550: u32 = (v24549 as u64).wrapping_sub(v24548 as u64)
        as u32;
    let mut v24551: u32 = (v24550 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v24552: u32 = ((v24551 as u64) << 1 as u64)
        as u32;
    let mut v24553: u32 = (v24552 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v24554: u32 = (v24551 as u64).wrapping_sub(v24553 as u64)
        as u32;
    let mut v24555: u32 = (v24554 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v24556: u32 = (v24555 as u64
        ^ 428247080 as u64 as u64) as u32;
    let mut v24557: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v24558: u32 = v24557 as u32;
    let mut v24559: u32 = (v24556 as u64 & v24558 as u64) as u32;
    let mut v24560: u32 = ((v24559 as u64) << 1 as u64)
        as u32;
    let mut v24561: u32 = (v24560 as u64
        & 206 as u64 as u64) as u32;
    let mut v24562: u32 = (v24559 as u64).wrapping_sub(v24561 as u64)
        as u32;
    let mut v24563: u8 = v24562 as u8;
    let mut v24564: u8 = (v24563 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v24565: u8 = (v24564 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v24566: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v24567: u8 = v24566 as u8;
    let mut v24568: u8 = (v24567 as u64
        & 31 as u64 as u64) as u8;
    let mut v24569: u8 = (v24565 as u64 >> v24568 as i32)
        as u8;
    let mut v24570: u64 = v24544 << 3 as u64;
    let mut v24571: u64 = v24570.wrapping_add((*s).v84);
    let mut v24572: u64 = profile_read((*s).ctx, v24571, 8 as u64);
    let mut v24573: u8 = ((v24569 as u64) << 1 as u64)
        as u8;
    let mut v24574: u8 = v24555 as u8;
    let mut v24575: u8 = (v24574 as u64
        ^ 40 as u64 as u64) as u8;
    let mut v24576: u8 = (v24573 as u64
        & 20 as u64 as u64) as u8;
    let mut v24577: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v24578: u8 = v24577 as u8;
    let mut v24579: u8 = (v24578 as u64
        & 31 as u64 as u64) as u8;
    let mut v24580: u8 = ((v24575 as u64) << v24579 as i32)
        as u8;
    let mut v24581: u8 = ((v24580 as u64) << 1 as u64)
        as u8;
    let mut v24582: u8 = (v24581 as u64
        & 100 as u64 as u64) as u8;
    let mut v24583: u64 = v24572
        .wrapping_add(18446744072017982386 as u64 as u64);
    let mut v24584: u64 = profile_read((*s).ctx, v24583, 4 as u64);
    let mut v24585: u32 = v24584 as u32;
    let mut v24586: u32 = (v24585 as u64
        ^ 2885863670 as u64 as u64) as u32;
    let mut v24587: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v24588: u32 = v24587 as u32;
    let mut v24589: u32 = (v24586 as u64 & v24588 as u64) as u32;
    let mut v24590: u32 = ((v24589 as u64) << 1 as u64)
        as u32;
    let mut v24591: u32 = (v24590 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v24592: u32 = (v24589 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v24593: u32 = (v24592 as u64).wrapping_sub(v24591 as u64)
        as u32;
    let mut v24594: u8 = (v24569 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v24595: u8 = (v24594 as u64).wrapping_sub(v24576 as u64)
        as u8;
    let mut v24596: u8 = (v24580 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v24597: u8 = (v24596 as u64).wrapping_sub(v24582 as u64)
        as u8;
    let mut v24598: u32 = (v24593 as u64 >> 1 as u64)
        as u32;
    let mut v24599: u8 = (v24597 as u64 ^ v24595 as u64) as u8;
    let mut v24600: u8 = (v24599 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v24601: u8 = (v24600 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v24602: u32 = v24601 as u32;
    let mut v24603: u64 = v24601 as u64;
    let mut v24604: u32 = (v24602 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v24605: u32 = ((v24602 as u64) << 1 as u64)
        as u32;
    let mut v24606: u32 = (v24605 as u64
        & 500 as u64 as u64) as u32;
    let mut v24607: u32 = (v24604 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v24608: u32 = (v24607 as u64).wrapping_add(v24606 as u64)
        as u32;
    let mut v24609: u64 = v24608 as u64;
    let mut v24610: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24611: u32 = (v24598 as u64 ^ v24585 as u64) as u32;
    let mut v24612: u32 = (v24611 as u64
        ^ 2724497054 as u64 as u64) as u32;
    let mut v24613: u64 = v24603 << 2 as u64;
    let mut v24614: u64 = v24613.wrapping_add(v24610);
    profile_write((*s).ctx, v24614, 4 as u64, v24609);
    let mut v24616: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v24617: u32 = v24616 as u32;
    let mut v24618: u32 = (v24612 as u64 & v24617 as u64) as u32;
    let mut v24619: u32 = ((v24618 as u64) << 1 as u64)
        as u32;
    let mut v24620: u32 = (v24619 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v24621: u32 = (v24618 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v24622: u32 = (v24621 as u64).wrapping_sub(v24620 as u64)
        as u32;
    let mut v24623: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v24624: u32 = v24623 as u32;
    let mut v24625: u32 = (v24612 as u64 & v24624 as u64) as u32;
    let mut v24626: u32 = ((v24625 as u64) << 1 as u64)
        as u32;
    let mut v24627: u32 = (v24626 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v24628: u32 = (v24625 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v24629: u32 = (v24628 as u64).wrapping_sub(v24627 as u64)
        as u32;
    let mut v24630: u32 = (v24622 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v24631: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v24632: u32 = v24631 as u32;
    let mut v24633: u32 = (v24632 as u64
        & 31 as u64 as u64) as u32;
    let mut v24634: u32 = ((v24630 as u64) << v24633) as u32;
    let mut v24635: u32 = ((v24634 as u64) << 1 as u64)
        as u32;
    let mut v24636: u32 = (v24635 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v24637: u32 = (v24629 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v24638: u32 = (v24634 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v24639: u32 = (v24638 as u64).wrapping_sub(v24636 as u64)
        as u32;
    let mut v24640: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v24641: u32 = v24640 as u32;
    let mut v24642: u32 = (v24641 as u64
        & 31 as u64 as u64) as u32;
    let mut v24643: u32 = (v24637 as u64 >> v24642) as u32;
    let mut v24644: u32 = ((v24643 as u64) << 1 as u64)
        as u32;
    let mut v24645: u32 = (v24644 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v24646: u32 = (v24643 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v24647: u32 = (v24646 as u64).wrapping_sub(v24645 as u64)
        as u32;
    let mut v24648: u32 = (v24647 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v24649: u32 = (v24639 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v24650: u32 = (v24649 as u64 | v24648 as u64) as u32;
    let mut v24651: u32 = ((v24650 as u64) << 1 as u64)
        as u32;
    let mut v24652: u32 = (v24651 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v24653: u32 = (v24650 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v24654: u32 = (v24653 as u64).wrapping_sub(v24652 as u64)
        as u32;
    let mut v24655: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v24656: u64 = v24655 ^ (*s).v14059;
    let mut v24657: u32 = v24656 as u32;
    let mut v24658: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24659: u64 = v24613.wrapping_add(v24658);
    let mut v24660: u64 = profile_read((*s).ctx, v24659, 1 as u64);
    let mut v24661: u32 = (v24654 as u64 ^ v24657 as u64) as u32;
    let mut v24662: u32 = (v24661 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v24663: u64 = v24662 as u64;
    let mut v24664: u64 = v24660 << 2 as u64;
    let mut v24665: u64 = v24664 & 1020 as u64 as u64;
    let mut v24666: u64 = v24665.wrapping_add(v24658);
    profile_write((*s).ctx, v24666, 4 as u64, v24663);
    let mut v24668: u64 = (*s)
        .v14058
        .wrapping_add(524 as u64 as u64);
    let mut v24669: u64 = profile_read((*s).ctx, v24668, 4 as u64);
    let mut v24670: u64 = v24669 ^ (*s).v14157;
    let mut v24671: u32 = v24670 as u32;
    let mut v24672: u32 = (v24671 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v24673: u64 = v24672 as u64;
    let mut v24674: u64 = v24534
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v24674);
    let mut v24676: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v24677: u32 = (v24540 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v24678: u64 = v24613.wrapping_add(v24676);
    profile_write((*s).ctx, v24678, 4 as u64, v24673);
    let mut v24680: u64 = v24677 as i32 as u64;
    let mut v24681: u64 = v24680 << 2 as u64;
    let mut v24682: u64 = v24681.wrapping_add((*s).v61);
    let mut v24683: u64 = profile_read((*s).ctx, v24682, 4 as u64);
    let mut v24684: u64 = v24683
        & 4294967295 as u64 as u64;
    let mut v24685: u8 = ((v24684 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v24685 != 0 {
        return 90 as u32
    } else {
        (*s).v68 = 184930 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_90(mut s: *mut forward_state) -> u32 {
    let mut v24687: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v24688: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v24689: u32 = v24688 as u32;
    let mut v24690: u32 = (v24689 as u64
        & 70 as u64 as u64) as u32;
    let mut v24691: u32 = ((v24689 as u64) << 1 as u64)
        as u32;
    let mut v24692: u32 = (v24691 as u64
        & 8 as u64 as u64) as u32;
    let mut v24693: u32 = v24687 as u32;
    let mut v24694: u32 = (v24693 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v24695: u32 = (v24690 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v24696: u32 = (v24695 as u64).wrapping_sub(v24692 as u64)
        as u32;
    let mut v24697: u64 = v24694 as i32 as u64;
    let mut v24698: u32 = (v24696 as u64 >> 1 as u64)
        as u32;
    let mut v24699: u32 = (v24698 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v24700: u32 = ((v24699 as u64) << 1 as u64)
        as u32;
    let mut v24701: u32 = (v24700 as u64
        & 96 as u64 as u64) as u32;
    let mut v24702: u32 = (v24699 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v24703: u32 = (v24702 as u64).wrapping_sub(v24701 as u64)
        as u32;
    let mut v24704: u32 = (v24703 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v24705: u32 = ((v24704 as u64) << 1 as u64)
        as u32;
    let mut v24706: u32 = (v24705 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v24707: u32 = (v24704 as u64).wrapping_sub(v24706 as u64)
        as u32;
    let mut v24708: u32 = (v24707 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v24709: u32 = (v24708 as u64
        ^ 428247083 as u64 as u64) as u32;
    let mut v24710: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v24711: u32 = v24710 as u32;
    let mut v24712: u32 = (v24709 as u64 & v24711 as u64) as u32;
    let mut v24713: u32 = ((v24712 as u64) << 1 as u64)
        as u32;
    let mut v24714: u32 = (v24713 as u64
        & 206 as u64 as u64) as u32;
    let mut v24715: u32 = (v24712 as u64).wrapping_sub(v24714 as u64)
        as u32;
    let mut v24716: u8 = v24715 as u8;
    let mut v24717: u8 = (v24716 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v24718: u8 = (v24717 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v24719: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v24720: u8 = v24719 as u8;
    let mut v24721: u8 = (v24720 as u64
        & 31 as u64 as u64) as u8;
    let mut v24722: u8 = (v24718 as u64 >> v24721 as i32)
        as u8;
    let mut v24723: u64 = v24697 << 3 as u64;
    let mut v24724: u64 = v24723.wrapping_add((*s).v84);
    let mut v24725: u64 = profile_read((*s).ctx, v24724, 8 as u64);
    let mut v24726: u8 = ((v24722 as u64) << 1 as u64)
        as u8;
    let mut v24727: u8 = v24708 as u8;
    let mut v24728: u8 = (v24727 as u64
        ^ 43 as u64 as u64) as u8;
    let mut v24729: u8 = (v24726 as u64
        & 20 as u64 as u64) as u8;
    let mut v24730: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v24731: u8 = v24730 as u8;
    let mut v24732: u8 = (v24731 as u64
        & 31 as u64 as u64) as u8;
    let mut v24733: u8 = ((v24728 as u64) << v24732 as i32)
        as u8;
    let mut v24734: u8 = ((v24733 as u64) << 1 as u64)
        as u8;
    let mut v24735: u8 = (v24734 as u64
        & 100 as u64 as u64) as u8;
    let mut v24736: u64 = v24725
        .wrapping_add(18446744072017982382 as u64 as u64);
    let mut v24737: u64 = profile_read((*s).ctx, v24736, 4 as u64);
    let mut v24738: u32 = v24737 as u32;
    let mut v24739: u32 = (v24738 as u64
        ^ 2885863669 as u64 as u64) as u32;
    let mut v24740: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v24741: u32 = v24740 as u32;
    let mut v24742: u32 = (v24739 as u64 & v24741 as u64) as u32;
    let mut v24743: u32 = ((v24742 as u64) << 1 as u64)
        as u32;
    let mut v24744: u32 = (v24743 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v24745: u32 = (v24742 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v24746: u32 = (v24745 as u64).wrapping_sub(v24744 as u64)
        as u32;
    let mut v24747: u8 = (v24722 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v24748: u8 = (v24747 as u64).wrapping_sub(v24729 as u64)
        as u8;
    let mut v24749: u8 = (v24733 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v24750: u8 = (v24749 as u64).wrapping_sub(v24735 as u64)
        as u8;
    let mut v24751: u32 = (v24746 as u64 >> 1 as u64)
        as u32;
    let mut v24752: u8 = (v24750 as u64 ^ v24748 as u64) as u8;
    let mut v24753: u8 = (v24752 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v24754: u8 = (v24753 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v24755: u32 = v24754 as u32;
    let mut v24756: u64 = v24754 as u64;
    let mut v24757: u32 = (v24755 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v24758: u32 = ((v24755 as u64) << 1 as u64)
        as u32;
    let mut v24759: u32 = (v24758 as u64
        & 500 as u64 as u64) as u32;
    let mut v24760: u32 = (v24757 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v24761: u32 = (v24760 as u64).wrapping_add(v24759 as u64)
        as u32;
    let mut v24762: u64 = v24761 as u64;
    let mut v24763: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24764: u32 = (v24751 as u64 ^ v24738 as u64) as u32;
    let mut v24765: u32 = (v24764 as u64
        ^ 2724497053 as u64 as u64) as u32;
    let mut v24766: u64 = v24756 << 2 as u64;
    let mut v24767: u64 = v24766.wrapping_add(v24763);
    profile_write((*s).ctx, v24767, 4 as u64, v24762);
    let mut v24769: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v24770: u32 = v24769 as u32;
    let mut v24771: u32 = (v24765 as u64 & v24770 as u64) as u32;
    let mut v24772: u32 = ((v24771 as u64) << 1 as u64)
        as u32;
    let mut v24773: u32 = (v24772 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v24774: u32 = (v24771 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v24775: u32 = (v24774 as u64).wrapping_sub(v24773 as u64)
        as u32;
    let mut v24776: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v24777: u32 = v24776 as u32;
    let mut v24778: u32 = (v24765 as u64 & v24777 as u64) as u32;
    let mut v24779: u32 = ((v24778 as u64) << 1 as u64)
        as u32;
    let mut v24780: u32 = (v24779 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v24781: u32 = (v24778 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v24782: u32 = (v24781 as u64).wrapping_sub(v24780 as u64)
        as u32;
    let mut v24783: u32 = (v24775 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v24784: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v24785: u32 = v24784 as u32;
    let mut v24786: u32 = (v24785 as u64
        & 31 as u64 as u64) as u32;
    let mut v24787: u32 = ((v24783 as u64) << v24786) as u32;
    let mut v24788: u32 = ((v24787 as u64) << 1 as u64)
        as u32;
    let mut v24789: u32 = (v24788 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v24790: u32 = (v24782 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v24791: u32 = (v24787 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v24792: u32 = (v24791 as u64).wrapping_sub(v24789 as u64)
        as u32;
    let mut v24793: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v24794: u32 = v24793 as u32;
    let mut v24795: u32 = (v24794 as u64
        & 31 as u64 as u64) as u32;
    let mut v24796: u32 = (v24790 as u64 >> v24795) as u32;
    let mut v24797: u32 = ((v24796 as u64) << 1 as u64)
        as u32;
    let mut v24798: u32 = (v24797 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v24799: u32 = (v24796 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v24800: u32 = (v24799 as u64).wrapping_sub(v24798 as u64)
        as u32;
    let mut v24801: u32 = (v24800 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v24802: u32 = (v24792 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v24803: u32 = (v24802 as u64 | v24801 as u64) as u32;
    let mut v24804: u32 = ((v24803 as u64) << 1 as u64)
        as u32;
    let mut v24805: u32 = (v24804 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v24806: u32 = (v24803 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v24807: u32 = (v24806 as u64).wrapping_sub(v24805 as u64)
        as u32;
    let mut v24808: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v24809: u64 = v24808 ^ (*s).v14059;
    let mut v24810: u32 = v24809 as u32;
    let mut v24811: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24812: u64 = v24766.wrapping_add(v24811);
    let mut v24813: u64 = profile_read((*s).ctx, v24812, 1 as u64);
    let mut v24814: u32 = (v24807 as u64 ^ v24810 as u64) as u32;
    let mut v24815: u32 = (v24814 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v24816: u64 = v24815 as u64;
    let mut v24817: u64 = v24813 << 2 as u64;
    let mut v24818: u64 = v24817 & 1020 as u64 as u64;
    let mut v24819: u64 = v24818.wrapping_add(v24811);
    profile_write((*s).ctx, v24819, 4 as u64, v24816);
    let mut v24821: u64 = (*s)
        .v14058
        .wrapping_add(512 as u64 as u64);
    let mut v24822: u64 = profile_read((*s).ctx, v24821, 4 as u64);
    let mut v24823: u64 = v24822 ^ (*s).v14157;
    let mut v24824: u32 = v24823 as u32;
    let mut v24825: u32 = (v24824 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v24826: u64 = v24825 as u64;
    let mut v24827: u64 = v24687
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v24827);
    let mut v24829: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v24830: u32 = (v24693 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v24831: u64 = v24766.wrapping_add(v24829);
    profile_write((*s).ctx, v24831, 4 as u64, v24826);
    let mut v24833: u64 = v24830 as i32 as u64;
    let mut v24834: u64 = v24833 << 2 as u64;
    let mut v24835: u64 = v24834.wrapping_add((*s).v61);
    let mut v24836: u64 = profile_read((*s).ctx, v24835, 4 as u64);
    let mut v24837: u64 = v24836
        & 4294967295 as u64 as u64;
    let mut v24838: u8 = ((v24837 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v24838 != 0 {
        return 91 as u32
    } else {
        (*s).v68 = 185082 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_91(mut s: *mut forward_state) -> u32 {
    let mut v24840: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v24841: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v24842: u32 = v24841 as u32;
    let mut v24843: u32 = (v24842 as u64
        & 71 as u64 as u64) as u32;
    let mut v24844: u32 = ((v24842 as u64) << 1 as u64)
        as u32;
    let mut v24845: u32 = (v24844 as u64
        & 10 as u64 as u64) as u32;
    let mut v24846: u32 = v24840 as u32;
    let mut v24847: u32 = (v24846 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v24848: u32 = (v24843 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v24849: u32 = (v24848 as u64).wrapping_sub(v24845 as u64)
        as u32;
    let mut v24850: u64 = v24847 as i32 as u64;
    let mut v24851: u32 = (v24849 as u64 >> 1 as u64)
        as u32;
    let mut v24852: u32 = (v24851 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v24853: u32 = ((v24852 as u64) << 1 as u64)
        as u32;
    let mut v24854: u32 = (v24853 as u64
        & 96 as u64 as u64) as u32;
    let mut v24855: u32 = (v24852 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v24856: u32 = (v24855 as u64).wrapping_sub(v24854 as u64)
        as u32;
    let mut v24857: u32 = (v24856 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v24858: u32 = ((v24857 as u64) << 1 as u64)
        as u32;
    let mut v24859: u32 = (v24858 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v24860: u32 = (v24857 as u64).wrapping_sub(v24859 as u64)
        as u32;
    let mut v24861: u32 = (v24860 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v24862: u32 = (v24861 as u64
        ^ 428247082 as u64 as u64) as u32;
    let mut v24863: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v24864: u32 = v24863 as u32;
    let mut v24865: u32 = (v24862 as u64 & v24864 as u64) as u32;
    let mut v24866: u32 = ((v24865 as u64) << 1 as u64)
        as u32;
    let mut v24867: u32 = (v24866 as u64
        & 206 as u64 as u64) as u32;
    let mut v24868: u32 = (v24865 as u64).wrapping_sub(v24867 as u64)
        as u32;
    let mut v24869: u8 = v24868 as u8;
    let mut v24870: u8 = (v24869 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v24871: u8 = (v24870 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v24872: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v24873: u8 = v24872 as u8;
    let mut v24874: u8 = (v24873 as u64
        & 31 as u64 as u64) as u8;
    let mut v24875: u8 = (v24871 as u64 >> v24874 as i32)
        as u8;
    let mut v24876: u64 = v24850 << 3 as u64;
    let mut v24877: u64 = v24876.wrapping_add((*s).v84);
    let mut v24878: u64 = profile_read((*s).ctx, v24877, 8 as u64);
    let mut v24879: u8 = ((v24875 as u64) << 1 as u64)
        as u8;
    let mut v24880: u8 = v24861 as u8;
    let mut v24881: u8 = (v24880 as u64
        ^ 42 as u64 as u64) as u8;
    let mut v24882: u8 = (v24879 as u64
        & 20 as u64 as u64) as u8;
    let mut v24883: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v24884: u8 = v24883 as u8;
    let mut v24885: u8 = (v24884 as u64
        & 31 as u64 as u64) as u8;
    let mut v24886: u8 = ((v24881 as u64) << v24885 as i32)
        as u8;
    let mut v24887: u8 = ((v24886 as u64) << 1 as u64)
        as u8;
    let mut v24888: u8 = (v24887 as u64
        & 100 as u64 as u64) as u8;
    let mut v24889: u64 = v24878
        .wrapping_add(18446744072017982378 as u64 as u64);
    let mut v24890: u64 = profile_read((*s).ctx, v24889, 4 as u64);
    let mut v24891: u32 = v24890 as u32;
    let mut v24892: u32 = (v24891 as u64
        ^ 2885863668 as u64 as u64) as u32;
    let mut v24893: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v24894: u32 = v24893 as u32;
    let mut v24895: u32 = (v24892 as u64 & v24894 as u64) as u32;
    let mut v24896: u32 = ((v24895 as u64) << 1 as u64)
        as u32;
    let mut v24897: u32 = (v24896 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v24898: u32 = (v24895 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v24899: u32 = (v24898 as u64).wrapping_sub(v24897 as u64)
        as u32;
    let mut v24900: u8 = (v24875 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v24901: u8 = (v24900 as u64).wrapping_sub(v24882 as u64)
        as u8;
    let mut v24902: u8 = (v24886 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v24903: u8 = (v24902 as u64).wrapping_sub(v24888 as u64)
        as u8;
    let mut v24904: u32 = (v24899 as u64 >> 1 as u64)
        as u32;
    let mut v24905: u8 = (v24903 as u64 ^ v24901 as u64) as u8;
    let mut v24906: u8 = (v24905 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v24907: u8 = (v24906 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v24908: u32 = v24907 as u32;
    let mut v24909: u64 = v24907 as u64;
    let mut v24910: u32 = (v24908 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v24911: u32 = ((v24908 as u64) << 1 as u64)
        as u32;
    let mut v24912: u32 = (v24911 as u64
        & 500 as u64 as u64) as u32;
    let mut v24913: u32 = (v24910 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v24914: u32 = (v24913 as u64).wrapping_add(v24912 as u64)
        as u32;
    let mut v24915: u64 = v24914 as u64;
    let mut v24916: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24917: u32 = (v24904 as u64 ^ v24891 as u64) as u32;
    let mut v24918: u32 = (v24917 as u64
        ^ 2724497052 as u64 as u64) as u32;
    let mut v24919: u64 = v24909 << 2 as u64;
    let mut v24920: u64 = v24919.wrapping_add(v24916);
    profile_write((*s).ctx, v24920, 4 as u64, v24915);
    let mut v24922: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v24923: u32 = v24922 as u32;
    let mut v24924: u32 = (v24918 as u64 & v24923 as u64) as u32;
    let mut v24925: u32 = ((v24924 as u64) << 1 as u64)
        as u32;
    let mut v24926: u32 = (v24925 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v24927: u32 = (v24924 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v24928: u32 = (v24927 as u64).wrapping_sub(v24926 as u64)
        as u32;
    let mut v24929: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v24930: u32 = v24929 as u32;
    let mut v24931: u32 = (v24918 as u64 & v24930 as u64) as u32;
    let mut v24932: u32 = ((v24931 as u64) << 1 as u64)
        as u32;
    let mut v24933: u32 = (v24932 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v24934: u32 = (v24931 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v24935: u32 = (v24934 as u64).wrapping_sub(v24933 as u64)
        as u32;
    let mut v24936: u32 = (v24928 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v24937: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v24938: u32 = v24937 as u32;
    let mut v24939: u32 = (v24938 as u64
        & 31 as u64 as u64) as u32;
    let mut v24940: u32 = ((v24936 as u64) << v24939) as u32;
    let mut v24941: u32 = ((v24940 as u64) << 1 as u64)
        as u32;
    let mut v24942: u32 = (v24941 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v24943: u32 = (v24935 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v24944: u32 = (v24940 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v24945: u32 = (v24944 as u64).wrapping_sub(v24942 as u64)
        as u32;
    let mut v24946: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v24947: u32 = v24946 as u32;
    let mut v24948: u32 = (v24947 as u64
        & 31 as u64 as u64) as u32;
    let mut v24949: u32 = (v24943 as u64 >> v24948) as u32;
    let mut v24950: u32 = ((v24949 as u64) << 1 as u64)
        as u32;
    let mut v24951: u32 = (v24950 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v24952: u32 = (v24949 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v24953: u32 = (v24952 as u64).wrapping_sub(v24951 as u64)
        as u32;
    let mut v24954: u32 = (v24953 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v24955: u32 = (v24945 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v24956: u32 = (v24955 as u64 | v24954 as u64) as u32;
    let mut v24957: u32 = ((v24956 as u64) << 1 as u64)
        as u32;
    let mut v24958: u32 = (v24957 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v24959: u32 = (v24956 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v24960: u32 = (v24959 as u64).wrapping_sub(v24958 as u64)
        as u32;
    let mut v24961: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v24962: u64 = v24961 ^ (*s).v14059;
    let mut v24963: u32 = v24962 as u32;
    let mut v24964: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v24965: u64 = v24919.wrapping_add(v24964);
    let mut v24966: u64 = profile_read((*s).ctx, v24965, 1 as u64);
    let mut v24967: u32 = (v24960 as u64 ^ v24963 as u64) as u32;
    let mut v24968: u32 = (v24967 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v24969: u64 = v24968 as u64;
    let mut v24970: u64 = v24966 << 2 as u64;
    let mut v24971: u64 = v24970 & 1020 as u64 as u64;
    let mut v24972: u64 = v24971.wrapping_add(v24964);
    profile_write((*s).ctx, v24972, 4 as u64, v24969);
    let mut v24974: u64 = (*s)
        .v14058
        .wrapping_add(516 as u64 as u64);
    let mut v24975: u64 = profile_read((*s).ctx, v24974, 4 as u64);
    let mut v24976: u64 = v24975 ^ (*s).v14157;
    let mut v24977: u32 = v24976 as u32;
    let mut v24978: u32 = (v24977 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v24979: u64 = v24978 as u64;
    let mut v24980: u64 = v24840
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v24980);
    let mut v24982: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v24983: u32 = (v24846 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v24984: u64 = v24919.wrapping_add(v24982);
    profile_write((*s).ctx, v24984, 4 as u64, v24979);
    let mut v24986: u64 = v24983 as i32 as u64;
    let mut v24987: u64 = v24986 << 2 as u64;
    let mut v24988: u64 = v24987.wrapping_add((*s).v61);
    let mut v24989: u64 = profile_read((*s).ctx, v24988, 4 as u64);
    let mut v24990: u64 = v24989
        & 4294967295 as u64 as u64;
    let mut v24991: u8 = ((v24990 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v24991 != 0 {
        return 92 as u32
    } else {
        (*s).v68 = 185234 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_92(mut s: *mut forward_state) -> u32 {
    let mut v24993: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v24994: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v24995: u32 = v24994 as u32;
    let mut v24996: u32 = (v24995 as u64
        & 72 as u64 as u64) as u32;
    let mut v24997: u32 = ((v24995 as u64) << 1 as u64)
        as u32;
    let mut v24998: u32 = (v24997 as u64
        & 16 as u64 as u64) as u32;
    let mut v24999: u32 = v24993 as u32;
    let mut v25000: u32 = (v24999 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v25001: u32 = (v24996 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v25002: u32 = (v25001 as u64).wrapping_sub(v24998 as u64)
        as u32;
    let mut v25003: u64 = v25000 as i32 as u64;
    let mut v25004: u32 = (v25002 as u64 >> 1 as u64)
        as u32;
    let mut v25005: u32 = (v25004 as u64
        & 126 as u64 as u64) as u32;
    let mut v25006: u32 = (v25005 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v25007: u32 = ((v25006 as u64) << 1 as u64)
        as u32;
    let mut v25008: u32 = (v25007 as u64
        & 96 as u64 as u64) as u32;
    let mut v25009: u32 = (v25006 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v25010: u32 = (v25009 as u64).wrapping_sub(v25008 as u64)
        as u32;
    let mut v25011: u32 = (v25010 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v25012: u32 = ((v25011 as u64) << 1 as u64)
        as u32;
    let mut v25013: u32 = (v25012 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v25014: u32 = (v25011 as u64).wrapping_sub(v25013 as u64)
        as u32;
    let mut v25015: u32 = (v25014 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v25016: u32 = (v25015 as u64
        ^ 428247077 as u64 as u64) as u32;
    let mut v25017: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v25018: u32 = v25017 as u32;
    let mut v25019: u32 = (v25016 as u64 & v25018 as u64) as u32;
    let mut v25020: u32 = ((v25019 as u64) << 1 as u64)
        as u32;
    let mut v25021: u32 = (v25020 as u64
        & 206 as u64 as u64) as u32;
    let mut v25022: u32 = (v25019 as u64).wrapping_sub(v25021 as u64)
        as u32;
    let mut v25023: u8 = v25022 as u8;
    let mut v25024: u8 = (v25023 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v25025: u8 = (v25024 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v25026: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v25027: u8 = v25026 as u8;
    let mut v25028: u8 = (v25027 as u64
        & 31 as u64 as u64) as u8;
    let mut v25029: u8 = (v25025 as u64 >> v25028 as i32)
        as u8;
    let mut v25030: u64 = v25003 << 3 as u64;
    let mut v25031: u64 = v25030.wrapping_add((*s).v84);
    let mut v25032: u64 = profile_read((*s).ctx, v25031, 8 as u64);
    let mut v25033: u8 = ((v25029 as u64) << 1 as u64)
        as u8;
    let mut v25034: u8 = v25015 as u8;
    let mut v25035: u8 = (v25034 as u64
        ^ 37 as u64 as u64) as u8;
    let mut v25036: u8 = (v25033 as u64
        & 20 as u64 as u64) as u8;
    let mut v25037: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v25038: u8 = v25037 as u8;
    let mut v25039: u8 = (v25038 as u64
        & 31 as u64 as u64) as u8;
    let mut v25040: u8 = ((v25035 as u64) << v25039 as i32)
        as u8;
    let mut v25041: u8 = ((v25040 as u64) << 1 as u64)
        as u8;
    let mut v25042: u8 = (v25041 as u64
        & 100 as u64 as u64) as u8;
    let mut v25043: u64 = v25032
        .wrapping_add(18446744072017982374 as u64 as u64);
    let mut v25044: u64 = profile_read((*s).ctx, v25043, 4 as u64);
    let mut v25045: u32 = v25044 as u32;
    let mut v25046: u32 = (v25045 as u64
        ^ 2885863675 as u64 as u64) as u32;
    let mut v25047: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v25048: u32 = v25047 as u32;
    let mut v25049: u32 = (v25046 as u64 & v25048 as u64) as u32;
    let mut v25050: u32 = ((v25049 as u64) << 1 as u64)
        as u32;
    let mut v25051: u32 = (v25050 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v25052: u32 = (v25049 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v25053: u32 = (v25052 as u64).wrapping_sub(v25051 as u64)
        as u32;
    let mut v25054: u8 = (v25029 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v25055: u8 = (v25054 as u64).wrapping_sub(v25036 as u64)
        as u8;
    let mut v25056: u8 = (v25040 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v25057: u8 = (v25056 as u64).wrapping_sub(v25042 as u64)
        as u8;
    let mut v25058: u32 = (v25053 as u64 >> 1 as u64)
        as u32;
    let mut v25059: u8 = (v25057 as u64 ^ v25055 as u64) as u8;
    let mut v25060: u8 = (v25059 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v25061: u8 = (v25060 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v25062: u32 = v25061 as u32;
    let mut v25063: u64 = v25061 as u64;
    let mut v25064: u32 = (v25062 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v25065: u32 = ((v25062 as u64) << 1 as u64)
        as u32;
    let mut v25066: u32 = (v25065 as u64
        & 500 as u64 as u64) as u32;
    let mut v25067: u32 = (v25064 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v25068: u32 = (v25067 as u64).wrapping_add(v25066 as u64)
        as u32;
    let mut v25069: u64 = v25068 as u64;
    let mut v25070: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25071: u32 = (v25058 as u64 ^ v25045 as u64) as u32;
    let mut v25072: u32 = (v25071 as u64
        ^ 2724497043 as u64 as u64) as u32;
    let mut v25073: u64 = v25063 << 2 as u64;
    let mut v25074: u64 = v25073.wrapping_add(v25070);
    profile_write((*s).ctx, v25074, 4 as u64, v25069);
    let mut v25076: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v25077: u32 = v25076 as u32;
    let mut v25078: u32 = (v25072 as u64 & v25077 as u64) as u32;
    let mut v25079: u32 = ((v25078 as u64) << 1 as u64)
        as u32;
    let mut v25080: u32 = (v25079 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v25081: u32 = (v25078 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v25082: u32 = (v25081 as u64).wrapping_sub(v25080 as u64)
        as u32;
    let mut v25083: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v25084: u32 = v25083 as u32;
    let mut v25085: u32 = (v25072 as u64 & v25084 as u64) as u32;
    let mut v25086: u32 = ((v25085 as u64) << 1 as u64)
        as u32;
    let mut v25087: u32 = (v25086 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v25088: u32 = (v25085 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v25089: u32 = (v25088 as u64).wrapping_sub(v25087 as u64)
        as u32;
    let mut v25090: u32 = (v25082 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v25091: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v25092: u32 = v25091 as u32;
    let mut v25093: u32 = (v25092 as u64
        & 31 as u64 as u64) as u32;
    let mut v25094: u32 = ((v25090 as u64) << v25093) as u32;
    let mut v25095: u32 = ((v25094 as u64) << 1 as u64)
        as u32;
    let mut v25096: u32 = (v25095 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v25097: u32 = (v25089 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v25098: u32 = (v25094 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v25099: u32 = (v25098 as u64).wrapping_sub(v25096 as u64)
        as u32;
    let mut v25100: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v25101: u32 = v25100 as u32;
    let mut v25102: u32 = (v25101 as u64
        & 31 as u64 as u64) as u32;
    let mut v25103: u32 = (v25097 as u64 >> v25102) as u32;
    let mut v25104: u32 = ((v25103 as u64) << 1 as u64)
        as u32;
    let mut v25105: u32 = (v25104 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v25106: u32 = (v25103 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v25107: u32 = (v25106 as u64).wrapping_sub(v25105 as u64)
        as u32;
    let mut v25108: u32 = (v25107 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v25109: u32 = (v25099 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v25110: u32 = (v25109 as u64 | v25108 as u64) as u32;
    let mut v25111: u32 = ((v25110 as u64) << 1 as u64)
        as u32;
    let mut v25112: u32 = (v25111 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v25113: u32 = (v25110 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v25114: u32 = (v25113 as u64).wrapping_sub(v25112 as u64)
        as u32;
    let mut v25115: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v25116: u64 = v25115 ^ (*s).v14059;
    let mut v25117: u32 = v25116 as u32;
    let mut v25118: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25119: u64 = v25073.wrapping_add(v25118);
    let mut v25120: u64 = profile_read((*s).ctx, v25119, 1 as u64);
    let mut v25121: u32 = (v25114 as u64 ^ v25117 as u64) as u32;
    let mut v25122: u32 = (v25121 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v25123: u64 = v25122 as u64;
    let mut v25124: u64 = v25120 << 2 as u64;
    let mut v25125: u64 = v25124 & 1020 as u64 as u64;
    let mut v25126: u64 = v25125.wrapping_add(v25118);
    profile_write((*s).ctx, v25126, 4 as u64, v25123);
    let mut v25128: u64 = (*s)
        .v14058
        .wrapping_add(568 as u64 as u64);
    let mut v25129: u64 = profile_read((*s).ctx, v25128, 4 as u64);
    let mut v25130: u64 = v25129 ^ (*s).v14157;
    let mut v25131: u32 = v25130 as u32;
    let mut v25132: u32 = (v25131 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v25133: u64 = v25132 as u64;
    let mut v25134: u64 = v24993
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v25134);
    let mut v25136: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v25137: u32 = (v24999 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v25138: u64 = v25073.wrapping_add(v25136);
    profile_write((*s).ctx, v25138, 4 as u64, v25133);
    let mut v25140: u64 = v25137 as i32 as u64;
    let mut v25141: u64 = v25140 << 2 as u64;
    let mut v25142: u64 = v25141.wrapping_add((*s).v61);
    let mut v25143: u64 = profile_read((*s).ctx, v25142, 4 as u64);
    let mut v25144: u64 = v25143
        & 4294967295 as u64 as u64;
    let mut v25145: u8 = ((v25144 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v25145 != 0 {
        return 93 as u32
    } else {
        (*s).v68 = 185386 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_93(mut s: *mut forward_state) -> u32 {
    let mut v25147: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v25148: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v25149: u32 = v25148 as u32;
    let mut v25150: u32 = (v25149 as u64
        & 73 as u64 as u64) as u32;
    let mut v25151: u32 = ((v25149 as u64) << 1 as u64)
        as u32;
    let mut v25152: u32 = (v25151 as u64
        & 18 as u64 as u64) as u32;
    let mut v25153: u32 = v25147 as u32;
    let mut v25154: u32 = (v25153 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v25155: u32 = (v25150 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v25156: u32 = (v25155 as u64).wrapping_sub(v25152 as u64)
        as u32;
    let mut v25157: u64 = v25154 as i32 as u64;
    let mut v25158: u32 = (v25156 as u64 >> 1 as u64)
        as u32;
    let mut v25159: u32 = (v25158 as u64
        & 127 as u64 as u64) as u32;
    let mut v25160: u32 = (v25159 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v25161: u32 = ((v25160 as u64) << 1 as u64)
        as u32;
    let mut v25162: u32 = (v25161 as u64
        & 96 as u64 as u64) as u32;
    let mut v25163: u32 = (v25160 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v25164: u32 = (v25163 as u64).wrapping_sub(v25162 as u64)
        as u32;
    let mut v25165: u32 = (v25164 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v25166: u32 = ((v25165 as u64) << 1 as u64)
        as u32;
    let mut v25167: u32 = (v25166 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v25168: u32 = (v25165 as u64).wrapping_sub(v25167 as u64)
        as u32;
    let mut v25169: u32 = (v25168 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v25170: u32 = (v25169 as u64
        ^ 428247076 as u64 as u64) as u32;
    let mut v25171: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v25172: u32 = v25171 as u32;
    let mut v25173: u32 = (v25170 as u64 & v25172 as u64) as u32;
    let mut v25174: u32 = ((v25173 as u64) << 1 as u64)
        as u32;
    let mut v25175: u32 = (v25174 as u64
        & 206 as u64 as u64) as u32;
    let mut v25176: u32 = (v25173 as u64).wrapping_sub(v25175 as u64)
        as u32;
    let mut v25177: u8 = v25176 as u8;
    let mut v25178: u8 = (v25177 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v25179: u8 = (v25178 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v25180: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v25181: u8 = v25180 as u8;
    let mut v25182: u8 = (v25181 as u64
        & 31 as u64 as u64) as u8;
    let mut v25183: u8 = (v25179 as u64 >> v25182 as i32)
        as u8;
    let mut v25184: u64 = v25157 << 3 as u64;
    let mut v25185: u64 = v25184.wrapping_add((*s).v84);
    let mut v25186: u64 = profile_read((*s).ctx, v25185, 8 as u64);
    let mut v25187: u8 = ((v25183 as u64) << 1 as u64)
        as u8;
    let mut v25188: u8 = v25169 as u8;
    let mut v25189: u8 = (v25188 as u64
        ^ 36 as u64 as u64) as u8;
    let mut v25190: u8 = (v25187 as u64
        & 20 as u64 as u64) as u8;
    let mut v25191: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v25192: u8 = v25191 as u8;
    let mut v25193: u8 = (v25192 as u64
        & 31 as u64 as u64) as u8;
    let mut v25194: u8 = ((v25189 as u64) << v25193 as i32)
        as u8;
    let mut v25195: u8 = ((v25194 as u64) << 1 as u64)
        as u8;
    let mut v25196: u8 = (v25195 as u64
        & 100 as u64 as u64) as u8;
    let mut v25197: u64 = v25186
        .wrapping_add(18446744072017982370 as u64 as u64);
    let mut v25198: u64 = profile_read((*s).ctx, v25197, 4 as u64);
    let mut v25199: u32 = v25198 as u32;
    let mut v25200: u32 = (v25199 as u64
        ^ 2885863674 as u64 as u64) as u32;
    let mut v25201: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v25202: u32 = v25201 as u32;
    let mut v25203: u32 = (v25200 as u64 & v25202 as u64) as u32;
    let mut v25204: u32 = ((v25203 as u64) << 1 as u64)
        as u32;
    let mut v25205: u32 = (v25204 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v25206: u32 = (v25203 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v25207: u32 = (v25206 as u64).wrapping_sub(v25205 as u64)
        as u32;
    let mut v25208: u8 = (v25183 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v25209: u8 = (v25208 as u64).wrapping_sub(v25190 as u64)
        as u8;
    let mut v25210: u8 = (v25194 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v25211: u8 = (v25210 as u64).wrapping_sub(v25196 as u64)
        as u8;
    let mut v25212: u32 = (v25207 as u64 >> 1 as u64)
        as u32;
    let mut v25213: u8 = (v25211 as u64 ^ v25209 as u64) as u8;
    let mut v25214: u8 = (v25213 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v25215: u8 = (v25214 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v25216: u32 = v25215 as u32;
    let mut v25217: u64 = v25215 as u64;
    let mut v25218: u32 = (v25216 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v25219: u32 = ((v25216 as u64) << 1 as u64)
        as u32;
    let mut v25220: u32 = (v25219 as u64
        & 500 as u64 as u64) as u32;
    let mut v25221: u32 = (v25218 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v25222: u32 = (v25221 as u64).wrapping_add(v25220 as u64)
        as u32;
    let mut v25223: u64 = v25222 as u64;
    let mut v25224: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25225: u32 = (v25212 as u64 ^ v25199 as u64) as u32;
    let mut v25226: u32 = (v25225 as u64
        ^ 2724497042 as u64 as u64) as u32;
    let mut v25227: u64 = v25217 << 2 as u64;
    let mut v25228: u64 = v25227.wrapping_add(v25224);
    profile_write((*s).ctx, v25228, 4 as u64, v25223);
    let mut v25230: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v25231: u32 = v25230 as u32;
    let mut v25232: u32 = (v25226 as u64 & v25231 as u64) as u32;
    let mut v25233: u32 = ((v25232 as u64) << 1 as u64)
        as u32;
    let mut v25234: u32 = (v25233 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v25235: u32 = (v25232 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v25236: u32 = (v25235 as u64).wrapping_sub(v25234 as u64)
        as u32;
    let mut v25237: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v25238: u32 = v25237 as u32;
    let mut v25239: u32 = (v25226 as u64 & v25238 as u64) as u32;
    let mut v25240: u32 = ((v25239 as u64) << 1 as u64)
        as u32;
    let mut v25241: u32 = (v25240 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v25242: u32 = (v25239 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v25243: u32 = (v25242 as u64).wrapping_sub(v25241 as u64)
        as u32;
    let mut v25244: u32 = (v25236 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v25245: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v25246: u32 = v25245 as u32;
    let mut v25247: u32 = (v25246 as u64
        & 31 as u64 as u64) as u32;
    let mut v25248: u32 = ((v25244 as u64) << v25247) as u32;
    let mut v25249: u32 = ((v25248 as u64) << 1 as u64)
        as u32;
    let mut v25250: u32 = (v25249 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v25251: u32 = (v25243 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v25252: u32 = (v25248 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v25253: u32 = (v25252 as u64).wrapping_sub(v25250 as u64)
        as u32;
    let mut v25254: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v25255: u32 = v25254 as u32;
    let mut v25256: u32 = (v25255 as u64
        & 31 as u64 as u64) as u32;
    let mut v25257: u32 = (v25251 as u64 >> v25256) as u32;
    let mut v25258: u32 = ((v25257 as u64) << 1 as u64)
        as u32;
    let mut v25259: u32 = (v25258 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v25260: u32 = (v25257 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v25261: u32 = (v25260 as u64).wrapping_sub(v25259 as u64)
        as u32;
    let mut v25262: u32 = (v25261 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v25263: u32 = (v25253 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v25264: u32 = (v25263 as u64 | v25262 as u64) as u32;
    let mut v25265: u32 = ((v25264 as u64) << 1 as u64)
        as u32;
    let mut v25266: u32 = (v25265 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v25267: u32 = (v25264 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v25268: u32 = (v25267 as u64).wrapping_sub(v25266 as u64)
        as u32;
    let mut v25269: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v25270: u64 = v25269 ^ (*s).v14059;
    let mut v25271: u32 = v25270 as u32;
    let mut v25272: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25273: u64 = v25227.wrapping_add(v25272);
    let mut v25274: u64 = profile_read((*s).ctx, v25273, 1 as u64);
    let mut v25275: u32 = (v25268 as u64 ^ v25271 as u64) as u32;
    let mut v25276: u32 = (v25275 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v25277: u64 = v25276 as u64;
    let mut v25278: u64 = v25274 << 2 as u64;
    let mut v25279: u64 = v25278 & 1020 as u64 as u64;
    let mut v25280: u64 = v25279.wrapping_add(v25272);
    profile_write((*s).ctx, v25280, 4 as u64, v25277);
    let mut v25282: u64 = (*s)
        .v14058
        .wrapping_add(572 as u64 as u64);
    let mut v25283: u64 = profile_read((*s).ctx, v25282, 4 as u64);
    let mut v25284: u64 = v25283 ^ (*s).v14157;
    let mut v25285: u32 = v25284 as u32;
    let mut v25286: u32 = (v25285 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v25287: u64 = v25286 as u64;
    let mut v25288: u64 = v25147
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v25288);
    let mut v25290: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v25291: u32 = (v25153 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v25292: u64 = v25227.wrapping_add(v25290);
    profile_write((*s).ctx, v25292, 4 as u64, v25287);
    let mut v25294: u64 = v25291 as i32 as u64;
    let mut v25295: u64 = v25294 << 2 as u64;
    let mut v25296: u64 = v25295.wrapping_add((*s).v61);
    let mut v25297: u64 = profile_read((*s).ctx, v25296, 4 as u64);
    let mut v25298: u64 = v25297
        & 4294967295 as u64 as u64;
    let mut v25299: u8 = ((v25298 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v25299 != 0 {
        return 94 as u32
    } else {
        (*s).v68 = 185538 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_94(mut s: *mut forward_state) -> u32 {
    let mut v25301: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v25302: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v25303: u32 = v25302 as u32;
    let mut v25304: u32 = (v25303 as u64
        & 74 as u64 as u64) as u32;
    let mut v25305: u32 = ((v25303 as u64) << 1 as u64)
        as u32;
    let mut v25306: u32 = (v25305 as u64
        & 16 as u64 as u64) as u32;
    let mut v25307: u32 = v25301 as u32;
    let mut v25308: u32 = (v25307 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v25309: u32 = (v25304 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v25310: u32 = (v25309 as u64).wrapping_sub(v25306 as u64)
        as u32;
    let mut v25311: u64 = v25308 as i32 as u64;
    let mut v25312: u32 = (v25310 as u64 >> 1 as u64)
        as u32;
    let mut v25313: u32 = (v25312 as u64
        & 127 as u64 as u64) as u32;
    let mut v25314: u32 = (v25313 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v25315: u32 = ((v25314 as u64) << 1 as u64)
        as u32;
    let mut v25316: u32 = (v25315 as u64
        & 96 as u64 as u64) as u32;
    let mut v25317: u32 = (v25314 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v25318: u32 = (v25317 as u64).wrapping_sub(v25316 as u64)
        as u32;
    let mut v25319: u32 = (v25318 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v25320: u32 = ((v25319 as u64) << 1 as u64)
        as u32;
    let mut v25321: u32 = (v25320 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v25322: u32 = (v25319 as u64).wrapping_sub(v25321 as u64)
        as u32;
    let mut v25323: u32 = (v25322 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v25324: u32 = (v25323 as u64
        ^ 428247079 as u64 as u64) as u32;
    let mut v25325: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v25326: u32 = v25325 as u32;
    let mut v25327: u32 = (v25324 as u64 & v25326 as u64) as u32;
    let mut v25328: u32 = ((v25327 as u64) << 1 as u64)
        as u32;
    let mut v25329: u32 = (v25328 as u64
        & 206 as u64 as u64) as u32;
    let mut v25330: u32 = (v25327 as u64).wrapping_sub(v25329 as u64)
        as u32;
    let mut v25331: u8 = v25330 as u8;
    let mut v25332: u8 = (v25331 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v25333: u8 = (v25332 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v25334: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v25335: u8 = v25334 as u8;
    let mut v25336: u8 = (v25335 as u64
        & 31 as u64 as u64) as u8;
    let mut v25337: u8 = (v25333 as u64 >> v25336 as i32)
        as u8;
    let mut v25338: u64 = v25311 << 3 as u64;
    let mut v25339: u64 = v25338.wrapping_add((*s).v84);
    let mut v25340: u64 = profile_read((*s).ctx, v25339, 8 as u64);
    let mut v25341: u8 = ((v25337 as u64) << 1 as u64)
        as u8;
    let mut v25342: u8 = v25323 as u8;
    let mut v25343: u8 = (v25342 as u64
        ^ 39 as u64 as u64) as u8;
    let mut v25344: u8 = (v25341 as u64
        & 20 as u64 as u64) as u8;
    let mut v25345: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v25346: u8 = v25345 as u8;
    let mut v25347: u8 = (v25346 as u64
        & 31 as u64 as u64) as u8;
    let mut v25348: u8 = ((v25343 as u64) << v25347 as i32)
        as u8;
    let mut v25349: u8 = ((v25348 as u64) << 1 as u64)
        as u8;
    let mut v25350: u8 = (v25349 as u64
        & 100 as u64 as u64) as u8;
    let mut v25351: u64 = v25340
        .wrapping_add(18446744072017982366 as u64 as u64);
    let mut v25352: u64 = profile_read((*s).ctx, v25351, 4 as u64);
    let mut v25353: u32 = v25352 as u32;
    let mut v25354: u32 = (v25353 as u64
        ^ 2885863673 as u64 as u64) as u32;
    let mut v25355: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v25356: u32 = v25355 as u32;
    let mut v25357: u32 = (v25354 as u64 & v25356 as u64) as u32;
    let mut v25358: u32 = ((v25357 as u64) << 1 as u64)
        as u32;
    let mut v25359: u32 = (v25358 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v25360: u32 = (v25357 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v25361: u32 = (v25360 as u64).wrapping_sub(v25359 as u64)
        as u32;
    let mut v25362: u8 = (v25337 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v25363: u8 = (v25362 as u64).wrapping_sub(v25344 as u64)
        as u8;
    let mut v25364: u8 = (v25348 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v25365: u8 = (v25364 as u64).wrapping_sub(v25350 as u64)
        as u8;
    let mut v25366: u32 = (v25361 as u64 >> 1 as u64)
        as u32;
    let mut v25367: u8 = (v25365 as u64 ^ v25363 as u64) as u8;
    let mut v25368: u8 = (v25367 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v25369: u8 = (v25368 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v25370: u32 = v25369 as u32;
    let mut v25371: u64 = v25369 as u64;
    let mut v25372: u32 = (v25370 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v25373: u32 = ((v25370 as u64) << 1 as u64)
        as u32;
    let mut v25374: u32 = (v25373 as u64
        & 500 as u64 as u64) as u32;
    let mut v25375: u32 = (v25372 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v25376: u32 = (v25375 as u64).wrapping_add(v25374 as u64)
        as u32;
    let mut v25377: u64 = v25376 as u64;
    let mut v25378: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25379: u32 = (v25366 as u64 ^ v25353 as u64) as u32;
    let mut v25380: u32 = (v25379 as u64
        ^ 2724497041 as u64 as u64) as u32;
    let mut v25381: u64 = v25371 << 2 as u64;
    let mut v25382: u64 = v25381.wrapping_add(v25378);
    profile_write((*s).ctx, v25382, 4 as u64, v25377);
    let mut v25384: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v25385: u32 = v25384 as u32;
    let mut v25386: u32 = (v25380 as u64 & v25385 as u64) as u32;
    let mut v25387: u32 = ((v25386 as u64) << 1 as u64)
        as u32;
    let mut v25388: u32 = (v25387 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v25389: u32 = (v25386 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v25390: u32 = (v25389 as u64).wrapping_sub(v25388 as u64)
        as u32;
    let mut v25391: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v25392: u32 = v25391 as u32;
    let mut v25393: u32 = (v25380 as u64 & v25392 as u64) as u32;
    let mut v25394: u32 = ((v25393 as u64) << 1 as u64)
        as u32;
    let mut v25395: u32 = (v25394 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v25396: u32 = (v25393 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v25397: u32 = (v25396 as u64).wrapping_sub(v25395 as u64)
        as u32;
    let mut v25398: u32 = (v25390 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v25399: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v25400: u32 = v25399 as u32;
    let mut v25401: u32 = (v25400 as u64
        & 31 as u64 as u64) as u32;
    let mut v25402: u32 = ((v25398 as u64) << v25401) as u32;
    let mut v25403: u32 = ((v25402 as u64) << 1 as u64)
        as u32;
    let mut v25404: u32 = (v25403 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v25405: u32 = (v25397 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v25406: u32 = (v25402 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v25407: u32 = (v25406 as u64).wrapping_sub(v25404 as u64)
        as u32;
    let mut v25408: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v25409: u32 = v25408 as u32;
    let mut v25410: u32 = (v25409 as u64
        & 31 as u64 as u64) as u32;
    let mut v25411: u32 = (v25405 as u64 >> v25410) as u32;
    let mut v25412: u32 = ((v25411 as u64) << 1 as u64)
        as u32;
    let mut v25413: u32 = (v25412 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v25414: u32 = (v25411 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v25415: u32 = (v25414 as u64).wrapping_sub(v25413 as u64)
        as u32;
    let mut v25416: u32 = (v25415 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v25417: u32 = (v25407 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v25418: u32 = (v25417 as u64 | v25416 as u64) as u32;
    let mut v25419: u32 = ((v25418 as u64) << 1 as u64)
        as u32;
    let mut v25420: u32 = (v25419 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v25421: u32 = (v25418 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v25422: u32 = (v25421 as u64).wrapping_sub(v25420 as u64)
        as u32;
    let mut v25423: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v25424: u64 = v25423 ^ (*s).v14059;
    let mut v25425: u32 = v25424 as u32;
    let mut v25426: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25427: u64 = v25381.wrapping_add(v25426);
    let mut v25428: u64 = profile_read((*s).ctx, v25427, 1 as u64);
    let mut v25429: u32 = (v25422 as u64 ^ v25425 as u64) as u32;
    let mut v25430: u32 = (v25429 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v25431: u64 = v25430 as u64;
    let mut v25432: u64 = v25428 << 2 as u64;
    let mut v25433: u64 = v25432 & 1020 as u64 as u64;
    let mut v25434: u64 = v25433.wrapping_add(v25426);
    profile_write((*s).ctx, v25434, 4 as u64, v25431);
    let mut v25436: u64 = (*s)
        .v14058
        .wrapping_add(560 as u64 as u64);
    let mut v25437: u64 = profile_read((*s).ctx, v25436, 4 as u64);
    let mut v25438: u64 = v25437 ^ (*s).v14157;
    let mut v25439: u32 = v25438 as u32;
    let mut v25440: u32 = (v25439 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v25441: u64 = v25440 as u64;
    let mut v25442: u64 = v25301
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v25442);
    let mut v25444: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v25445: u32 = (v25307 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v25446: u64 = v25381.wrapping_add(v25444);
    profile_write((*s).ctx, v25446, 4 as u64, v25441);
    let mut v25448: u64 = v25445 as i32 as u64;
    let mut v25449: u64 = v25448 << 2 as u64;
    let mut v25450: u64 = v25449.wrapping_add((*s).v61);
    let mut v25451: u64 = profile_read((*s).ctx, v25450, 4 as u64);
    let mut v25452: u64 = v25451
        & 4294967295 as u64 as u64;
    let mut v25453: u8 = ((v25452 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v25453 != 0 {
        return 95 as u32
    } else {
        (*s).v68 = 185690 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_95(mut s: *mut forward_state) -> u32 {
    let mut v25455: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v25456: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v25457: u32 = v25456 as u32;
    let mut v25458: u32 = (v25457 as u64
        & 75 as u64 as u64) as u32;
    let mut v25459: u32 = ((v25457 as u64) << 1 as u64)
        as u32;
    let mut v25460: u32 = (v25459 as u64
        & 18 as u64 as u64) as u32;
    let mut v25461: u32 = v25455 as u32;
    let mut v25462: u32 = (v25461 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v25463: u32 = (v25458 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v25464: u32 = (v25463 as u64).wrapping_sub(v25460 as u64)
        as u32;
    let mut v25465: u64 = v25462 as i32 as u64;
    let mut v25466: u32 = (v25464 as u64 >> 1 as u64)
        as u32;
    let mut v25467: u32 = (v25466 as u64
        & 127 as u64 as u64) as u32;
    let mut v25468: u32 = (v25467 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v25469: u32 = ((v25468 as u64) << 1 as u64)
        as u32;
    let mut v25470: u32 = (v25469 as u64
        & 96 as u64 as u64) as u32;
    let mut v25471: u32 = (v25468 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v25472: u32 = (v25471 as u64).wrapping_sub(v25470 as u64)
        as u32;
    let mut v25473: u32 = (v25472 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v25474: u32 = ((v25473 as u64) << 1 as u64)
        as u32;
    let mut v25475: u32 = (v25474 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v25476: u32 = (v25473 as u64).wrapping_sub(v25475 as u64)
        as u32;
    let mut v25477: u32 = (v25476 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v25478: u32 = (v25477 as u64
        ^ 428247078 as u64 as u64) as u32;
    let mut v25479: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v25480: u32 = v25479 as u32;
    let mut v25481: u32 = (v25478 as u64 & v25480 as u64) as u32;
    let mut v25482: u32 = ((v25481 as u64) << 1 as u64)
        as u32;
    let mut v25483: u32 = (v25482 as u64
        & 206 as u64 as u64) as u32;
    let mut v25484: u32 = (v25481 as u64).wrapping_sub(v25483 as u64)
        as u32;
    let mut v25485: u8 = v25484 as u8;
    let mut v25486: u8 = (v25485 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v25487: u8 = (v25486 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v25488: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v25489: u8 = v25488 as u8;
    let mut v25490: u8 = (v25489 as u64
        & 31 as u64 as u64) as u8;
    let mut v25491: u8 = (v25487 as u64 >> v25490 as i32)
        as u8;
    let mut v25492: u64 = v25465 << 3 as u64;
    let mut v25493: u64 = v25492.wrapping_add((*s).v84);
    let mut v25494: u64 = profile_read((*s).ctx, v25493, 8 as u64);
    let mut v25495: u8 = ((v25491 as u64) << 1 as u64)
        as u8;
    let mut v25496: u8 = v25477 as u8;
    let mut v25497: u8 = (v25496 as u64
        ^ 38 as u64 as u64) as u8;
    let mut v25498: u8 = (v25495 as u64
        & 20 as u64 as u64) as u8;
    let mut v25499: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v25500: u8 = v25499 as u8;
    let mut v25501: u8 = (v25500 as u64
        & 31 as u64 as u64) as u8;
    let mut v25502: u8 = ((v25497 as u64) << v25501 as i32)
        as u8;
    let mut v25503: u8 = ((v25502 as u64) << 1 as u64)
        as u8;
    let mut v25504: u8 = (v25503 as u64
        & 100 as u64 as u64) as u8;
    let mut v25505: u64 = v25494
        .wrapping_add(18446744072017982362 as u64 as u64);
    let mut v25506: u64 = profile_read((*s).ctx, v25505, 4 as u64);
    let mut v25507: u32 = v25506 as u32;
    let mut v25508: u32 = (v25507 as u64
        ^ 2885863672 as u64 as u64) as u32;
    let mut v25509: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v25510: u32 = v25509 as u32;
    let mut v25511: u32 = (v25508 as u64 & v25510 as u64) as u32;
    let mut v25512: u32 = ((v25511 as u64) << 1 as u64)
        as u32;
    let mut v25513: u32 = (v25512 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v25514: u32 = (v25511 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v25515: u32 = (v25514 as u64).wrapping_sub(v25513 as u64)
        as u32;
    let mut v25516: u8 = (v25491 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v25517: u8 = (v25516 as u64).wrapping_sub(v25498 as u64)
        as u8;
    let mut v25518: u8 = (v25502 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v25519: u8 = (v25518 as u64).wrapping_sub(v25504 as u64)
        as u8;
    let mut v25520: u32 = (v25515 as u64 >> 1 as u64)
        as u32;
    let mut v25521: u8 = (v25519 as u64 ^ v25517 as u64) as u8;
    let mut v25522: u8 = (v25521 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v25523: u8 = (v25522 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v25524: u32 = v25523 as u32;
    let mut v25525: u64 = v25523 as u64;
    let mut v25526: u32 = (v25524 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v25527: u32 = ((v25524 as u64) << 1 as u64)
        as u32;
    let mut v25528: u32 = (v25527 as u64
        & 500 as u64 as u64) as u32;
    let mut v25529: u32 = (v25526 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v25530: u32 = (v25529 as u64).wrapping_add(v25528 as u64)
        as u32;
    let mut v25531: u64 = v25530 as u64;
    let mut v25532: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25533: u32 = (v25520 as u64 ^ v25507 as u64) as u32;
    let mut v25534: u32 = (v25533 as u64
        ^ 2724497040 as u64 as u64) as u32;
    let mut v25535: u64 = v25525 << 2 as u64;
    let mut v25536: u64 = v25535.wrapping_add(v25532);
    profile_write((*s).ctx, v25536, 4 as u64, v25531);
    let mut v25538: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v25539: u32 = v25538 as u32;
    let mut v25540: u32 = (v25534 as u64 & v25539 as u64) as u32;
    let mut v25541: u32 = ((v25540 as u64) << 1 as u64)
        as u32;
    let mut v25542: u32 = (v25541 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v25543: u32 = (v25540 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v25544: u32 = (v25543 as u64).wrapping_sub(v25542 as u64)
        as u32;
    let mut v25545: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v25546: u32 = v25545 as u32;
    let mut v25547: u32 = (v25534 as u64 & v25546 as u64) as u32;
    let mut v25548: u32 = ((v25547 as u64) << 1 as u64)
        as u32;
    let mut v25549: u32 = (v25548 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v25550: u32 = (v25547 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v25551: u32 = (v25550 as u64).wrapping_sub(v25549 as u64)
        as u32;
    let mut v25552: u32 = (v25544 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v25553: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v25554: u32 = v25553 as u32;
    let mut v25555: u32 = (v25554 as u64
        & 31 as u64 as u64) as u32;
    let mut v25556: u32 = ((v25552 as u64) << v25555) as u32;
    let mut v25557: u32 = ((v25556 as u64) << 1 as u64)
        as u32;
    let mut v25558: u32 = (v25557 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v25559: u32 = (v25551 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v25560: u32 = (v25556 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v25561: u32 = (v25560 as u64).wrapping_sub(v25558 as u64)
        as u32;
    let mut v25562: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v25563: u32 = v25562 as u32;
    let mut v25564: u32 = (v25563 as u64
        & 31 as u64 as u64) as u32;
    let mut v25565: u32 = (v25559 as u64 >> v25564) as u32;
    let mut v25566: u32 = ((v25565 as u64) << 1 as u64)
        as u32;
    let mut v25567: u32 = (v25566 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v25568: u32 = (v25565 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v25569: u32 = (v25568 as u64).wrapping_sub(v25567 as u64)
        as u32;
    let mut v25570: u32 = (v25569 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v25571: u32 = (v25561 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v25572: u32 = (v25571 as u64 | v25570 as u64) as u32;
    let mut v25573: u32 = ((v25572 as u64) << 1 as u64)
        as u32;
    let mut v25574: u32 = (v25573 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v25575: u32 = (v25572 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v25576: u32 = (v25575 as u64).wrapping_sub(v25574 as u64)
        as u32;
    let mut v25577: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v25578: u64 = v25577 ^ (*s).v14059;
    let mut v25579: u32 = v25578 as u32;
    let mut v25580: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25581: u64 = v25535.wrapping_add(v25580);
    let mut v25582: u64 = profile_read((*s).ctx, v25581, 1 as u64);
    let mut v25583: u32 = (v25576 as u64 ^ v25579 as u64) as u32;
    let mut v25584: u32 = (v25583 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v25585: u64 = v25584 as u64;
    let mut v25586: u64 = v25582 << 2 as u64;
    let mut v25587: u64 = v25586 & 1020 as u64 as u64;
    let mut v25588: u64 = v25587.wrapping_add(v25580);
    profile_write((*s).ctx, v25588, 4 as u64, v25585);
    let mut v25590: u64 = (*s)
        .v14058
        .wrapping_add(564 as u64 as u64);
    let mut v25591: u64 = profile_read((*s).ctx, v25590, 4 as u64);
    let mut v25592: u64 = v25591 ^ (*s).v14157;
    let mut v25593: u32 = v25592 as u32;
    let mut v25594: u32 = (v25593 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v25595: u64 = v25594 as u64;
    let mut v25596: u64 = v25455
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v25596);
    let mut v25598: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v25599: u32 = (v25461 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v25600: u64 = v25535.wrapping_add(v25598);
    profile_write((*s).ctx, v25600, 4 as u64, v25595);
    let mut v25602: u64 = v25599 as i32 as u64;
    let mut v25603: u64 = v25602 << 2 as u64;
    let mut v25604: u64 = v25603.wrapping_add((*s).v61);
    let mut v25605: u64 = profile_read((*s).ctx, v25604, 4 as u64);
    let mut v25606: u64 = v25605
        & 4294967295 as u64 as u64;
    let mut v25607: u8 = ((v25606 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v25607 != 0 {
        return 96 as u32
    } else {
        (*s).v68 = 185842 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_96(mut s: *mut forward_state) -> u32 {
    let mut v25609: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v25610: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v25611: u32 = v25610 as u32;
    let mut v25612: u32 = (v25611 as u64
        & 76 as u64 as u64) as u32;
    let mut v25613: u32 = ((v25611 as u64) << 1 as u64)
        as u32;
    let mut v25614: u32 = (v25613 as u64
        & 24 as u64 as u64) as u32;
    let mut v25615: u32 = v25609 as u32;
    let mut v25616: u32 = (v25615 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v25617: u32 = (v25612 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v25618: u32 = (v25617 as u64).wrapping_sub(v25614 as u64)
        as u32;
    let mut v25619: u64 = v25616 as i32 as u64;
    let mut v25620: u32 = (v25618 as u64 >> 1 as u64)
        as u32;
    let mut v25621: u32 = (v25620 as u64
        & 126 as u64 as u64) as u32;
    let mut v25622: u32 = (v25621 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v25623: u32 = ((v25622 as u64) << 1 as u64)
        as u32;
    let mut v25624: u32 = (v25623 as u64
        & 96 as u64 as u64) as u32;
    let mut v25625: u32 = (v25622 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v25626: u32 = (v25625 as u64).wrapping_sub(v25624 as u64)
        as u32;
    let mut v25627: u32 = (v25626 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v25628: u32 = ((v25627 as u64) << 1 as u64)
        as u32;
    let mut v25629: u32 = (v25628 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v25630: u32 = (v25627 as u64).wrapping_sub(v25629 as u64)
        as u32;
    let mut v25631: u32 = (v25630 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v25632: u32 = (v25631 as u64
        ^ 428247073 as u64 as u64) as u32;
    let mut v25633: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v25634: u32 = v25633 as u32;
    let mut v25635: u32 = (v25632 as u64 & v25634 as u64) as u32;
    let mut v25636: u32 = ((v25635 as u64) << 1 as u64)
        as u32;
    let mut v25637: u32 = (v25636 as u64
        & 206 as u64 as u64) as u32;
    let mut v25638: u32 = (v25635 as u64).wrapping_sub(v25637 as u64)
        as u32;
    let mut v25639: u8 = v25638 as u8;
    let mut v25640: u8 = (v25639 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v25641: u8 = (v25640 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v25642: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v25643: u8 = v25642 as u8;
    let mut v25644: u8 = (v25643 as u64
        & 31 as u64 as u64) as u8;
    let mut v25645: u8 = (v25641 as u64 >> v25644 as i32)
        as u8;
    let mut v25646: u64 = v25619 << 3 as u64;
    let mut v25647: u64 = v25646.wrapping_add((*s).v84);
    let mut v25648: u64 = profile_read((*s).ctx, v25647, 8 as u64);
    let mut v25649: u8 = ((v25645 as u64) << 1 as u64)
        as u8;
    let mut v25650: u8 = v25631 as u8;
    let mut v25651: u8 = (v25650 as u64
        ^ 33 as u64 as u64) as u8;
    let mut v25652: u8 = (v25649 as u64
        & 20 as u64 as u64) as u8;
    let mut v25653: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v25654: u8 = v25653 as u8;
    let mut v25655: u8 = (v25654 as u64
        & 31 as u64 as u64) as u8;
    let mut v25656: u8 = ((v25651 as u64) << v25655 as i32)
        as u8;
    let mut v25657: u8 = ((v25656 as u64) << 1 as u64)
        as u8;
    let mut v25658: u8 = (v25657 as u64
        & 100 as u64 as u64) as u8;
    let mut v25659: u64 = v25648
        .wrapping_add(18446744072017982358 as u64 as u64);
    let mut v25660: u64 = profile_read((*s).ctx, v25659, 4 as u64);
    let mut v25661: u32 = v25660 as u32;
    let mut v25662: u32 = (v25661 as u64
        ^ 2885863679 as u64 as u64) as u32;
    let mut v25663: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v25664: u32 = v25663 as u32;
    let mut v25665: u32 = (v25662 as u64 & v25664 as u64) as u32;
    let mut v25666: u32 = ((v25665 as u64) << 1 as u64)
        as u32;
    let mut v25667: u32 = (v25666 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v25668: u32 = (v25665 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v25669: u32 = (v25668 as u64).wrapping_sub(v25667 as u64)
        as u32;
    let mut v25670: u8 = (v25645 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v25671: u8 = (v25670 as u64).wrapping_sub(v25652 as u64)
        as u8;
    let mut v25672: u8 = (v25656 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v25673: u8 = (v25672 as u64).wrapping_sub(v25658 as u64)
        as u8;
    let mut v25674: u32 = (v25669 as u64 >> 1 as u64)
        as u32;
    let mut v25675: u8 = (v25673 as u64 ^ v25671 as u64) as u8;
    let mut v25676: u8 = (v25675 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v25677: u8 = (v25676 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v25678: u32 = v25677 as u32;
    let mut v25679: u64 = v25677 as u64;
    let mut v25680: u32 = (v25678 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v25681: u32 = ((v25678 as u64) << 1 as u64)
        as u32;
    let mut v25682: u32 = (v25681 as u64
        & 500 as u64 as u64) as u32;
    let mut v25683: u32 = (v25680 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v25684: u32 = (v25683 as u64).wrapping_add(v25682 as u64)
        as u32;
    let mut v25685: u64 = v25684 as u64;
    let mut v25686: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25687: u32 = (v25674 as u64 ^ v25661 as u64) as u32;
    let mut v25688: u32 = (v25687 as u64
        ^ 2724497047 as u64 as u64) as u32;
    let mut v25689: u64 = v25679 << 2 as u64;
    let mut v25690: u64 = v25689.wrapping_add(v25686);
    profile_write((*s).ctx, v25690, 4 as u64, v25685);
    let mut v25692: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v25693: u32 = v25692 as u32;
    let mut v25694: u32 = (v25688 as u64 & v25693 as u64) as u32;
    let mut v25695: u32 = ((v25694 as u64) << 1 as u64)
        as u32;
    let mut v25696: u32 = (v25695 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v25697: u32 = (v25694 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v25698: u32 = (v25697 as u64).wrapping_sub(v25696 as u64)
        as u32;
    let mut v25699: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v25700: u32 = v25699 as u32;
    let mut v25701: u32 = (v25688 as u64 & v25700 as u64) as u32;
    let mut v25702: u32 = ((v25701 as u64) << 1 as u64)
        as u32;
    let mut v25703: u32 = (v25702 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v25704: u32 = (v25701 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v25705: u32 = (v25704 as u64).wrapping_sub(v25703 as u64)
        as u32;
    let mut v25706: u32 = (v25698 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v25707: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v25708: u32 = v25707 as u32;
    let mut v25709: u32 = (v25708 as u64
        & 31 as u64 as u64) as u32;
    let mut v25710: u32 = ((v25706 as u64) << v25709) as u32;
    let mut v25711: u32 = ((v25710 as u64) << 1 as u64)
        as u32;
    let mut v25712: u32 = (v25711 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v25713: u32 = (v25705 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v25714: u32 = (v25710 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v25715: u32 = (v25714 as u64).wrapping_sub(v25712 as u64)
        as u32;
    let mut v25716: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v25717: u32 = v25716 as u32;
    let mut v25718: u32 = (v25717 as u64
        & 31 as u64 as u64) as u32;
    let mut v25719: u32 = (v25713 as u64 >> v25718) as u32;
    let mut v25720: u32 = ((v25719 as u64) << 1 as u64)
        as u32;
    let mut v25721: u32 = (v25720 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v25722: u32 = (v25719 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v25723: u32 = (v25722 as u64).wrapping_sub(v25721 as u64)
        as u32;
    let mut v25724: u32 = (v25723 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v25725: u32 = (v25715 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v25726: u32 = (v25725 as u64 | v25724 as u64) as u32;
    let mut v25727: u32 = ((v25726 as u64) << 1 as u64)
        as u32;
    let mut v25728: u32 = (v25727 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v25729: u32 = (v25726 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v25730: u32 = (v25729 as u64).wrapping_sub(v25728 as u64)
        as u32;
    let mut v25731: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v25732: u64 = v25731 ^ (*s).v14059;
    let mut v25733: u32 = v25732 as u32;
    let mut v25734: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25735: u64 = v25689.wrapping_add(v25734);
    let mut v25736: u64 = profile_read((*s).ctx, v25735, 1 as u64);
    let mut v25737: u32 = (v25730 as u64 ^ v25733 as u64) as u32;
    let mut v25738: u32 = (v25737 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v25739: u64 = v25738 as u64;
    let mut v25740: u64 = v25736 << 2 as u64;
    let mut v25741: u64 = v25740 & 1020 as u64 as u64;
    let mut v25742: u64 = v25741.wrapping_add(v25734);
    profile_write((*s).ctx, v25742, 4 as u64, v25739);
    let mut v25744: u64 = (*s)
        .v14058
        .wrapping_add(552 as u64 as u64);
    let mut v25745: u64 = profile_read((*s).ctx, v25744, 4 as u64);
    let mut v25746: u64 = v25745 ^ (*s).v14157;
    let mut v25747: u32 = v25746 as u32;
    let mut v25748: u32 = (v25747 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v25749: u64 = v25748 as u64;
    let mut v25750: u64 = v25609
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v25750);
    let mut v25752: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v25753: u32 = (v25615 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v25754: u64 = v25689.wrapping_add(v25752);
    profile_write((*s).ctx, v25754, 4 as u64, v25749);
    let mut v25756: u64 = v25753 as i32 as u64;
    let mut v25757: u64 = v25756 << 2 as u64;
    let mut v25758: u64 = v25757.wrapping_add((*s).v61);
    let mut v25759: u64 = profile_read((*s).ctx, v25758, 4 as u64);
    let mut v25760: u64 = v25759
        & 4294967295 as u64 as u64;
    let mut v25761: u8 = ((v25760 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v25761 != 0 {
        return 97 as u32
    } else {
        (*s).v68 = 185994 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_97(mut s: *mut forward_state) -> u32 {
    let mut v25763: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v25764: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v25765: u32 = v25764 as u32;
    let mut v25766: u32 = (v25765 as u64
        & 77 as u64 as u64) as u32;
    let mut v25767: u32 = ((v25765 as u64) << 1 as u64)
        as u32;
    let mut v25768: u32 = (v25767 as u64
        & 26 as u64 as u64) as u32;
    let mut v25769: u32 = v25763 as u32;
    let mut v25770: u32 = (v25769 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v25771: u32 = (v25766 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v25772: u32 = (v25771 as u64).wrapping_sub(v25768 as u64)
        as u32;
    let mut v25773: u64 = v25770 as i32 as u64;
    let mut v25774: u32 = (v25772 as u64 >> 1 as u64)
        as u32;
    let mut v25775: u32 = (v25774 as u64
        & 127 as u64 as u64) as u32;
    let mut v25776: u32 = (v25775 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v25777: u32 = ((v25776 as u64) << 1 as u64)
        as u32;
    let mut v25778: u32 = (v25777 as u64
        & 96 as u64 as u64) as u32;
    let mut v25779: u32 = (v25776 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v25780: u32 = (v25779 as u64).wrapping_sub(v25778 as u64)
        as u32;
    let mut v25781: u32 = (v25780 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v25782: u32 = ((v25781 as u64) << 1 as u64)
        as u32;
    let mut v25783: u32 = (v25782 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v25784: u32 = (v25781 as u64).wrapping_sub(v25783 as u64)
        as u32;
    let mut v25785: u32 = (v25784 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v25786: u32 = (v25785 as u64
        ^ 428247072 as u64 as u64) as u32;
    let mut v25787: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v25788: u32 = v25787 as u32;
    let mut v25789: u32 = (v25786 as u64 & v25788 as u64) as u32;
    let mut v25790: u32 = ((v25789 as u64) << 1 as u64)
        as u32;
    let mut v25791: u32 = (v25790 as u64
        & 206 as u64 as u64) as u32;
    let mut v25792: u32 = (v25789 as u64).wrapping_sub(v25791 as u64)
        as u32;
    let mut v25793: u8 = v25792 as u8;
    let mut v25794: u8 = (v25793 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v25795: u8 = (v25794 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v25796: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v25797: u8 = v25796 as u8;
    let mut v25798: u8 = (v25797 as u64
        & 31 as u64 as u64) as u8;
    let mut v25799: u8 = (v25795 as u64 >> v25798 as i32)
        as u8;
    let mut v25800: u64 = v25773 << 3 as u64;
    let mut v25801: u64 = v25800.wrapping_add((*s).v84);
    let mut v25802: u64 = profile_read((*s).ctx, v25801, 8 as u64);
    let mut v25803: u8 = ((v25799 as u64) << 1 as u64)
        as u8;
    let mut v25804: u8 = v25785 as u8;
    let mut v25805: u8 = (v25804 as u64
        ^ 32 as u64 as u64) as u8;
    let mut v25806: u8 = (v25803 as u64
        & 20 as u64 as u64) as u8;
    let mut v25807: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v25808: u8 = v25807 as u8;
    let mut v25809: u8 = (v25808 as u64
        & 31 as u64 as u64) as u8;
    let mut v25810: u8 = ((v25805 as u64) << v25809 as i32)
        as u8;
    let mut v25811: u8 = ((v25810 as u64) << 1 as u64)
        as u8;
    let mut v25812: u8 = (v25811 as u64
        & 100 as u64 as u64) as u8;
    let mut v25813: u64 = v25802
        .wrapping_add(18446744072017982354 as u64 as u64);
    let mut v25814: u64 = profile_read((*s).ctx, v25813, 4 as u64);
    let mut v25815: u32 = v25814 as u32;
    let mut v25816: u32 = (v25815 as u64
        ^ 2885863678 as u64 as u64) as u32;
    let mut v25817: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v25818: u32 = v25817 as u32;
    let mut v25819: u32 = (v25816 as u64 & v25818 as u64) as u32;
    let mut v25820: u32 = ((v25819 as u64) << 1 as u64)
        as u32;
    let mut v25821: u32 = (v25820 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v25822: u32 = (v25819 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v25823: u32 = (v25822 as u64).wrapping_sub(v25821 as u64)
        as u32;
    let mut v25824: u8 = (v25799 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v25825: u8 = (v25824 as u64).wrapping_sub(v25806 as u64)
        as u8;
    let mut v25826: u8 = (v25810 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v25827: u8 = (v25826 as u64).wrapping_sub(v25812 as u64)
        as u8;
    let mut v25828: u32 = (v25823 as u64 >> 1 as u64)
        as u32;
    let mut v25829: u8 = (v25827 as u64 ^ v25825 as u64) as u8;
    let mut v25830: u8 = (v25829 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v25831: u8 = (v25830 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v25832: u32 = v25831 as u32;
    let mut v25833: u64 = v25831 as u64;
    let mut v25834: u32 = (v25832 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v25835: u32 = ((v25832 as u64) << 1 as u64)
        as u32;
    let mut v25836: u32 = (v25835 as u64
        & 500 as u64 as u64) as u32;
    let mut v25837: u32 = (v25834 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v25838: u32 = (v25837 as u64).wrapping_add(v25836 as u64)
        as u32;
    let mut v25839: u64 = v25838 as u64;
    let mut v25840: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25841: u32 = (v25828 as u64 ^ v25815 as u64) as u32;
    let mut v25842: u32 = (v25841 as u64
        ^ 2724497046 as u64 as u64) as u32;
    let mut v25843: u64 = v25833 << 2 as u64;
    let mut v25844: u64 = v25843.wrapping_add(v25840);
    profile_write((*s).ctx, v25844, 4 as u64, v25839);
    let mut v25846: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v25847: u32 = v25846 as u32;
    let mut v25848: u32 = (v25842 as u64 & v25847 as u64) as u32;
    let mut v25849: u32 = ((v25848 as u64) << 1 as u64)
        as u32;
    let mut v25850: u32 = (v25849 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v25851: u32 = (v25848 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v25852: u32 = (v25851 as u64).wrapping_sub(v25850 as u64)
        as u32;
    let mut v25853: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v25854: u32 = v25853 as u32;
    let mut v25855: u32 = (v25842 as u64 & v25854 as u64) as u32;
    let mut v25856: u32 = ((v25855 as u64) << 1 as u64)
        as u32;
    let mut v25857: u32 = (v25856 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v25858: u32 = (v25855 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v25859: u32 = (v25858 as u64).wrapping_sub(v25857 as u64)
        as u32;
    let mut v25860: u32 = (v25852 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v25861: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v25862: u32 = v25861 as u32;
    let mut v25863: u32 = (v25862 as u64
        & 31 as u64 as u64) as u32;
    let mut v25864: u32 = ((v25860 as u64) << v25863) as u32;
    let mut v25865: u32 = ((v25864 as u64) << 1 as u64)
        as u32;
    let mut v25866: u32 = (v25865 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v25867: u32 = (v25859 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v25868: u32 = (v25864 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v25869: u32 = (v25868 as u64).wrapping_sub(v25866 as u64)
        as u32;
    let mut v25870: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v25871: u32 = v25870 as u32;
    let mut v25872: u32 = (v25871 as u64
        & 31 as u64 as u64) as u32;
    let mut v25873: u32 = (v25867 as u64 >> v25872) as u32;
    let mut v25874: u32 = ((v25873 as u64) << 1 as u64)
        as u32;
    let mut v25875: u32 = (v25874 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v25876: u32 = (v25873 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v25877: u32 = (v25876 as u64).wrapping_sub(v25875 as u64)
        as u32;
    let mut v25878: u32 = (v25877 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v25879: u32 = (v25869 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v25880: u32 = (v25879 as u64 | v25878 as u64) as u32;
    let mut v25881: u32 = ((v25880 as u64) << 1 as u64)
        as u32;
    let mut v25882: u32 = (v25881 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v25883: u32 = (v25880 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v25884: u32 = (v25883 as u64).wrapping_sub(v25882 as u64)
        as u32;
    let mut v25885: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v25886: u64 = v25885 ^ (*s).v14059;
    let mut v25887: u32 = v25886 as u32;
    let mut v25888: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25889: u64 = v25843.wrapping_add(v25888);
    let mut v25890: u64 = profile_read((*s).ctx, v25889, 1 as u64);
    let mut v25891: u32 = (v25884 as u64 ^ v25887 as u64) as u32;
    let mut v25892: u32 = (v25891 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v25893: u64 = v25892 as u64;
    let mut v25894: u64 = v25890 << 2 as u64;
    let mut v25895: u64 = v25894 & 1020 as u64 as u64;
    let mut v25896: u64 = v25895.wrapping_add(v25888);
    profile_write((*s).ctx, v25896, 4 as u64, v25893);
    let mut v25898: u64 = (*s)
        .v14058
        .wrapping_add(556 as u64 as u64);
    let mut v25899: u64 = profile_read((*s).ctx, v25898, 4 as u64);
    let mut v25900: u64 = v25899 ^ (*s).v14157;
    let mut v25901: u32 = v25900 as u32;
    let mut v25902: u32 = (v25901 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v25903: u64 = v25902 as u64;
    let mut v25904: u64 = v25763
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v25904);
    let mut v25906: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v25907: u32 = (v25769 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v25908: u64 = v25843.wrapping_add(v25906);
    profile_write((*s).ctx, v25908, 4 as u64, v25903);
    let mut v25910: u64 = v25907 as i32 as u64;
    let mut v25911: u64 = v25910 << 2 as u64;
    let mut v25912: u64 = v25911.wrapping_add((*s).v61);
    let mut v25913: u64 = profile_read((*s).ctx, v25912, 4 as u64);
    let mut v25914: u64 = v25913
        & 4294967295 as u64 as u64;
    let mut v25915: u8 = ((v25914 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v25915 != 0 {
        return 98 as u32
    } else {
        (*s).v68 = 186146 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_98(mut s: *mut forward_state) -> u32 {
    let mut v25917: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v25918: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v25919: u32 = v25918 as u32;
    let mut v25920: u32 = (v25919 as u64
        & 78 as u64 as u64) as u32;
    let mut v25921: u32 = ((v25919 as u64) << 1 as u64)
        as u32;
    let mut v25922: u32 = (v25921 as u64
        & 24 as u64 as u64) as u32;
    let mut v25923: u32 = v25917 as u32;
    let mut v25924: u32 = (v25923 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v25925: u32 = (v25920 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v25926: u32 = (v25925 as u64).wrapping_sub(v25922 as u64)
        as u32;
    let mut v25927: u64 = v25924 as i32 as u64;
    let mut v25928: u32 = (v25926 as u64 >> 1 as u64)
        as u32;
    let mut v25929: u32 = (v25928 as u64
        & 127 as u64 as u64) as u32;
    let mut v25930: u32 = (v25929 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v25931: u32 = ((v25930 as u64) << 1 as u64)
        as u32;
    let mut v25932: u32 = (v25931 as u64
        & 96 as u64 as u64) as u32;
    let mut v25933: u32 = (v25930 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v25934: u32 = (v25933 as u64).wrapping_sub(v25932 as u64)
        as u32;
    let mut v25935: u32 = (v25934 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v25936: u32 = ((v25935 as u64) << 1 as u64)
        as u32;
    let mut v25937: u32 = (v25936 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v25938: u32 = (v25935 as u64).wrapping_sub(v25937 as u64)
        as u32;
    let mut v25939: u32 = (v25938 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v25940: u32 = (v25939 as u64
        ^ 428247075 as u64 as u64) as u32;
    let mut v25941: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v25942: u32 = v25941 as u32;
    let mut v25943: u32 = (v25940 as u64 & v25942 as u64) as u32;
    let mut v25944: u32 = ((v25943 as u64) << 1 as u64)
        as u32;
    let mut v25945: u32 = (v25944 as u64
        & 206 as u64 as u64) as u32;
    let mut v25946: u32 = (v25943 as u64).wrapping_sub(v25945 as u64)
        as u32;
    let mut v25947: u8 = v25946 as u8;
    let mut v25948: u8 = (v25947 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v25949: u8 = (v25948 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v25950: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v25951: u8 = v25950 as u8;
    let mut v25952: u8 = (v25951 as u64
        & 31 as u64 as u64) as u8;
    let mut v25953: u8 = (v25949 as u64 >> v25952 as i32)
        as u8;
    let mut v25954: u64 = v25927 << 3 as u64;
    let mut v25955: u64 = v25954.wrapping_add((*s).v84);
    let mut v25956: u64 = profile_read((*s).ctx, v25955, 8 as u64);
    let mut v25957: u8 = ((v25953 as u64) << 1 as u64)
        as u8;
    let mut v25958: u8 = v25939 as u8;
    let mut v25959: u8 = (v25958 as u64
        ^ 35 as u64 as u64) as u8;
    let mut v25960: u8 = (v25957 as u64
        & 20 as u64 as u64) as u8;
    let mut v25961: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v25962: u8 = v25961 as u8;
    let mut v25963: u8 = (v25962 as u64
        & 31 as u64 as u64) as u8;
    let mut v25964: u8 = ((v25959 as u64) << v25963 as i32)
        as u8;
    let mut v25965: u8 = ((v25964 as u64) << 1 as u64)
        as u8;
    let mut v25966: u8 = (v25965 as u64
        & 100 as u64 as u64) as u8;
    let mut v25967: u64 = v25956
        .wrapping_add(18446744072017982350 as u64 as u64);
    let mut v25968: u64 = profile_read((*s).ctx, v25967, 4 as u64);
    let mut v25969: u32 = v25968 as u32;
    let mut v25970: u32 = (v25969 as u64
        ^ 2885863677 as u64 as u64) as u32;
    let mut v25971: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v25972: u32 = v25971 as u32;
    let mut v25973: u32 = (v25970 as u64 & v25972 as u64) as u32;
    let mut v25974: u32 = ((v25973 as u64) << 1 as u64)
        as u32;
    let mut v25975: u32 = (v25974 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v25976: u32 = (v25973 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v25977: u32 = (v25976 as u64).wrapping_sub(v25975 as u64)
        as u32;
    let mut v25978: u8 = (v25953 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v25979: u8 = (v25978 as u64).wrapping_sub(v25960 as u64)
        as u8;
    let mut v25980: u8 = (v25964 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v25981: u8 = (v25980 as u64).wrapping_sub(v25966 as u64)
        as u8;
    let mut v25982: u32 = (v25977 as u64 >> 1 as u64)
        as u32;
    let mut v25983: u8 = (v25981 as u64 ^ v25979 as u64) as u8;
    let mut v25984: u8 = (v25983 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v25985: u8 = (v25984 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v25986: u32 = v25985 as u32;
    let mut v25987: u64 = v25985 as u64;
    let mut v25988: u32 = (v25986 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v25989: u32 = ((v25986 as u64) << 1 as u64)
        as u32;
    let mut v25990: u32 = (v25989 as u64
        & 500 as u64 as u64) as u32;
    let mut v25991: u32 = (v25988 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v25992: u32 = (v25991 as u64).wrapping_add(v25990 as u64)
        as u32;
    let mut v25993: u64 = v25992 as u64;
    let mut v25994: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v25995: u32 = (v25982 as u64 ^ v25969 as u64) as u32;
    let mut v25996: u32 = (v25995 as u64
        ^ 2724497045 as u64 as u64) as u32;
    let mut v25997: u64 = v25987 << 2 as u64;
    let mut v25998: u64 = v25997.wrapping_add(v25994);
    profile_write((*s).ctx, v25998, 4 as u64, v25993);
    let mut v26000: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v26001: u32 = v26000 as u32;
    let mut v26002: u32 = (v25996 as u64 & v26001 as u64) as u32;
    let mut v26003: u32 = ((v26002 as u64) << 1 as u64)
        as u32;
    let mut v26004: u32 = (v26003 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v26005: u32 = (v26002 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v26006: u32 = (v26005 as u64).wrapping_sub(v26004 as u64)
        as u32;
    let mut v26007: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v26008: u32 = v26007 as u32;
    let mut v26009: u32 = (v25996 as u64 & v26008 as u64) as u32;
    let mut v26010: u32 = ((v26009 as u64) << 1 as u64)
        as u32;
    let mut v26011: u32 = (v26010 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v26012: u32 = (v26009 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v26013: u32 = (v26012 as u64).wrapping_sub(v26011 as u64)
        as u32;
    let mut v26014: u32 = (v26006 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v26015: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v26016: u32 = v26015 as u32;
    let mut v26017: u32 = (v26016 as u64
        & 31 as u64 as u64) as u32;
    let mut v26018: u32 = ((v26014 as u64) << v26017) as u32;
    let mut v26019: u32 = ((v26018 as u64) << 1 as u64)
        as u32;
    let mut v26020: u32 = (v26019 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v26021: u32 = (v26013 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v26022: u32 = (v26018 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v26023: u32 = (v26022 as u64).wrapping_sub(v26020 as u64)
        as u32;
    let mut v26024: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v26025: u32 = v26024 as u32;
    let mut v26026: u32 = (v26025 as u64
        & 31 as u64 as u64) as u32;
    let mut v26027: u32 = (v26021 as u64 >> v26026) as u32;
    let mut v26028: u32 = ((v26027 as u64) << 1 as u64)
        as u32;
    let mut v26029: u32 = (v26028 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v26030: u32 = (v26027 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v26031: u32 = (v26030 as u64).wrapping_sub(v26029 as u64)
        as u32;
    let mut v26032: u32 = (v26031 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v26033: u32 = (v26023 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v26034: u32 = (v26033 as u64 | v26032 as u64) as u32;
    let mut v26035: u32 = ((v26034 as u64) << 1 as u64)
        as u32;
    let mut v26036: u32 = (v26035 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v26037: u32 = (v26034 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v26038: u32 = (v26037 as u64).wrapping_sub(v26036 as u64)
        as u32;
    let mut v26039: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v26040: u64 = v26039 ^ (*s).v14059;
    let mut v26041: u32 = v26040 as u32;
    let mut v26042: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26043: u64 = v25997.wrapping_add(v26042);
    let mut v26044: u64 = profile_read((*s).ctx, v26043, 1 as u64);
    let mut v26045: u32 = (v26038 as u64 ^ v26041 as u64) as u32;
    let mut v26046: u32 = (v26045 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v26047: u64 = v26046 as u64;
    let mut v26048: u64 = v26044 << 2 as u64;
    let mut v26049: u64 = v26048 & 1020 as u64 as u64;
    let mut v26050: u64 = v26049.wrapping_add(v26042);
    profile_write((*s).ctx, v26050, 4 as u64, v26047);
    let mut v26052: u64 = (*s)
        .v14058
        .wrapping_add(544 as u64 as u64);
    let mut v26053: u64 = profile_read((*s).ctx, v26052, 4 as u64);
    let mut v26054: u64 = v26053 ^ (*s).v14157;
    let mut v26055: u32 = v26054 as u32;
    let mut v26056: u32 = (v26055 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v26057: u64 = v26056 as u64;
    let mut v26058: u64 = v25917
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v26058);
    let mut v26060: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v26061: u32 = (v25923 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v26062: u64 = v25997.wrapping_add(v26060);
    profile_write((*s).ctx, v26062, 4 as u64, v26057);
    let mut v26064: u64 = v26061 as i32 as u64;
    let mut v26065: u64 = v26064 << 2 as u64;
    let mut v26066: u64 = v26065.wrapping_add((*s).v61);
    let mut v26067: u64 = profile_read((*s).ctx, v26066, 4 as u64);
    let mut v26068: u64 = v26067
        & 4294967295 as u64 as u64;
    let mut v26069: u8 = ((v26068 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v26069 != 0 {
        return 99 as u32
    } else {
        (*s).v68 = 186298 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_99(mut s: *mut forward_state) -> u32 {
    let mut v26071: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v26072: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v26073: u32 = v26072 as u32;
    let mut v26074: u32 = (v26073 as u64
        & 79 as u64 as u64) as u32;
    let mut v26075: u32 = ((v26073 as u64) << 1 as u64)
        as u32;
    let mut v26076: u32 = (v26075 as u64
        & 26 as u64 as u64) as u32;
    let mut v26077: u32 = v26071 as u32;
    let mut v26078: u32 = (v26077 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v26079: u32 = (v26074 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v26080: u32 = (v26079 as u64).wrapping_sub(v26076 as u64)
        as u32;
    let mut v26081: u64 = v26078 as i32 as u64;
    let mut v26082: u32 = (v26080 as u64 >> 1 as u64)
        as u32;
    let mut v26083: u32 = (v26082 as u64
        & 127 as u64 as u64) as u32;
    let mut v26084: u32 = (v26083 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v26085: u32 = ((v26084 as u64) << 1 as u64)
        as u32;
    let mut v26086: u32 = (v26085 as u64
        & 96 as u64 as u64) as u32;
    let mut v26087: u32 = (v26084 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v26088: u32 = (v26087 as u64).wrapping_sub(v26086 as u64)
        as u32;
    let mut v26089: u32 = (v26088 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v26090: u32 = ((v26089 as u64) << 1 as u64)
        as u32;
    let mut v26091: u32 = (v26090 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v26092: u32 = (v26089 as u64).wrapping_sub(v26091 as u64)
        as u32;
    let mut v26093: u32 = (v26092 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v26094: u32 = (v26093 as u64
        ^ 428247074 as u64 as u64) as u32;
    let mut v26095: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v26096: u32 = v26095 as u32;
    let mut v26097: u32 = (v26094 as u64 & v26096 as u64) as u32;
    let mut v26098: u32 = ((v26097 as u64) << 1 as u64)
        as u32;
    let mut v26099: u32 = (v26098 as u64
        & 206 as u64 as u64) as u32;
    let mut v26100: u32 = (v26097 as u64).wrapping_sub(v26099 as u64)
        as u32;
    let mut v26101: u8 = v26100 as u8;
    let mut v26102: u8 = (v26101 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v26103: u8 = (v26102 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v26104: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v26105: u8 = v26104 as u8;
    let mut v26106: u8 = (v26105 as u64
        & 31 as u64 as u64) as u8;
    let mut v26107: u8 = (v26103 as u64 >> v26106 as i32)
        as u8;
    let mut v26108: u64 = v26081 << 3 as u64;
    let mut v26109: u64 = v26108.wrapping_add((*s).v84);
    let mut v26110: u64 = profile_read((*s).ctx, v26109, 8 as u64);
    let mut v26111: u8 = ((v26107 as u64) << 1 as u64)
        as u8;
    let mut v26112: u8 = v26093 as u8;
    let mut v26113: u8 = (v26112 as u64
        ^ 34 as u64 as u64) as u8;
    let mut v26114: u8 = (v26111 as u64
        & 20 as u64 as u64) as u8;
    let mut v26115: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v26116: u8 = v26115 as u8;
    let mut v26117: u8 = (v26116 as u64
        & 31 as u64 as u64) as u8;
    let mut v26118: u8 = ((v26113 as u64) << v26117 as i32)
        as u8;
    let mut v26119: u8 = ((v26118 as u64) << 1 as u64)
        as u8;
    let mut v26120: u8 = (v26119 as u64
        & 100 as u64 as u64) as u8;
    let mut v26121: u64 = v26110
        .wrapping_add(18446744072017982346 as u64 as u64);
    let mut v26122: u64 = profile_read((*s).ctx, v26121, 4 as u64);
    let mut v26123: u32 = v26122 as u32;
    let mut v26124: u32 = (v26123 as u64
        ^ 2885863676 as u64 as u64) as u32;
    let mut v26125: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v26126: u32 = v26125 as u32;
    let mut v26127: u32 = (v26124 as u64 & v26126 as u64) as u32;
    let mut v26128: u32 = ((v26127 as u64) << 1 as u64)
        as u32;
    let mut v26129: u32 = (v26128 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v26130: u32 = (v26127 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v26131: u32 = (v26130 as u64).wrapping_sub(v26129 as u64)
        as u32;
    let mut v26132: u8 = (v26107 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v26133: u8 = (v26132 as u64).wrapping_sub(v26114 as u64)
        as u8;
    let mut v26134: u8 = (v26118 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v26135: u8 = (v26134 as u64).wrapping_sub(v26120 as u64)
        as u8;
    let mut v26136: u32 = (v26131 as u64 >> 1 as u64)
        as u32;
    let mut v26137: u8 = (v26135 as u64 ^ v26133 as u64) as u8;
    let mut v26138: u8 = (v26137 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v26139: u8 = (v26138 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v26140: u32 = v26139 as u32;
    let mut v26141: u64 = v26139 as u64;
    let mut v26142: u32 = (v26140 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v26143: u32 = ((v26140 as u64) << 1 as u64)
        as u32;
    let mut v26144: u32 = (v26143 as u64
        & 500 as u64 as u64) as u32;
    let mut v26145: u32 = (v26142 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v26146: u32 = (v26145 as u64).wrapping_add(v26144 as u64)
        as u32;
    let mut v26147: u64 = v26146 as u64;
    let mut v26148: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26149: u32 = (v26136 as u64 ^ v26123 as u64) as u32;
    let mut v26150: u32 = (v26149 as u64
        ^ 2724497044 as u64 as u64) as u32;
    let mut v26151: u64 = v26141 << 2 as u64;
    let mut v26152: u64 = v26151.wrapping_add(v26148);
    profile_write((*s).ctx, v26152, 4 as u64, v26147);
    let mut v26154: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v26155: u32 = v26154 as u32;
    let mut v26156: u32 = (v26150 as u64 & v26155 as u64) as u32;
    let mut v26157: u32 = ((v26156 as u64) << 1 as u64)
        as u32;
    let mut v26158: u32 = (v26157 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v26159: u32 = (v26156 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v26160: u32 = (v26159 as u64).wrapping_sub(v26158 as u64)
        as u32;
    let mut v26161: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v26162: u32 = v26161 as u32;
    let mut v26163: u32 = (v26150 as u64 & v26162 as u64) as u32;
    let mut v26164: u32 = ((v26163 as u64) << 1 as u64)
        as u32;
    let mut v26165: u32 = (v26164 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v26166: u32 = (v26163 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v26167: u32 = (v26166 as u64).wrapping_sub(v26165 as u64)
        as u32;
    let mut v26168: u32 = (v26160 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v26169: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v26170: u32 = v26169 as u32;
    let mut v26171: u32 = (v26170 as u64
        & 31 as u64 as u64) as u32;
    let mut v26172: u32 = ((v26168 as u64) << v26171) as u32;
    let mut v26173: u32 = ((v26172 as u64) << 1 as u64)
        as u32;
    let mut v26174: u32 = (v26173 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v26175: u32 = (v26167 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v26176: u32 = (v26172 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v26177: u32 = (v26176 as u64).wrapping_sub(v26174 as u64)
        as u32;
    let mut v26178: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v26179: u32 = v26178 as u32;
    let mut v26180: u32 = (v26179 as u64
        & 31 as u64 as u64) as u32;
    let mut v26181: u32 = (v26175 as u64 >> v26180) as u32;
    let mut v26182: u32 = ((v26181 as u64) << 1 as u64)
        as u32;
    let mut v26183: u32 = (v26182 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v26184: u32 = (v26181 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v26185: u32 = (v26184 as u64).wrapping_sub(v26183 as u64)
        as u32;
    let mut v26186: u32 = (v26185 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v26187: u32 = (v26177 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v26188: u32 = (v26187 as u64 | v26186 as u64) as u32;
    let mut v26189: u32 = ((v26188 as u64) << 1 as u64)
        as u32;
    let mut v26190: u32 = (v26189 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v26191: u32 = (v26188 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v26192: u32 = (v26191 as u64).wrapping_sub(v26190 as u64)
        as u32;
    let mut v26193: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v26194: u64 = v26193 ^ (*s).v14059;
    let mut v26195: u32 = v26194 as u32;
    let mut v26196: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26197: u64 = v26151.wrapping_add(v26196);
    let mut v26198: u64 = profile_read((*s).ctx, v26197, 1 as u64);
    let mut v26199: u32 = (v26192 as u64 ^ v26195 as u64) as u32;
    let mut v26200: u32 = (v26199 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v26201: u64 = v26200 as u64;
    let mut v26202: u64 = v26198 << 2 as u64;
    let mut v26203: u64 = v26202 & 1020 as u64 as u64;
    let mut v26204: u64 = v26203.wrapping_add(v26196);
    profile_write((*s).ctx, v26204, 4 as u64, v26201);
    let mut v26206: u64 = (*s)
        .v14058
        .wrapping_add(548 as u64 as u64);
    let mut v26207: u64 = profile_read((*s).ctx, v26206, 4 as u64);
    let mut v26208: u64 = v26207 ^ (*s).v14157;
    let mut v26209: u32 = v26208 as u32;
    let mut v26210: u32 = (v26209 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v26211: u64 = v26210 as u64;
    let mut v26212: u64 = v26071
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v26212);
    let mut v26214: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v26215: u32 = (v26077 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v26216: u64 = v26151.wrapping_add(v26214);
    profile_write((*s).ctx, v26216, 4 as u64, v26211);
    let mut v26218: u64 = v26215 as i32 as u64;
    let mut v26219: u64 = v26218 << 2 as u64;
    let mut v26220: u64 = v26219.wrapping_add((*s).v61);
    let mut v26221: u64 = profile_read((*s).ctx, v26220, 4 as u64);
    let mut v26222: u64 = v26221
        & 4294967295 as u64 as u64;
    let mut v26223: u8 = ((v26222 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v26223 != 0 {
        return 100 as u32
    } else {
        (*s).v68 = 186450 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_100(mut s: *mut forward_state) -> u32 {
    let mut v26225: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v26226: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v26227: u32 = v26226 as u32;
    let mut v26228: u32 = v26225 as u32;
    let mut v26229: u32 = (v26228 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v26230: u64 = v26229 as i32 as u64;
    let mut v26231: u32 = (v26227 as u64 >> 1 as u64)
        as u32;
    let mut v26232: u32 = (v26231 as u64
        & 40 as u64 as u64) as u32;
    let mut v26233: u32 = (v26232 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v26234: u32 = ((v26233 as u64) << 1 as u64)
        as u32;
    let mut v26235: u32 = (v26234 as u64
        & 64 as u64 as u64) as u32;
    let mut v26236: u32 = (v26233 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v26237: u32 = (v26236 as u64).wrapping_sub(v26235 as u64)
        as u32;
    let mut v26238: u32 = (v26237 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v26239: u32 = ((v26238 as u64) << 1 as u64)
        as u32;
    let mut v26240: u32 = (v26239 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v26241: u32 = (v26238 as u64).wrapping_sub(v26240 as u64)
        as u32;
    let mut v26242: u32 = (v26241 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v26243: u32 = (v26242 as u64
        ^ 428247101 as u64 as u64) as u32;
    let mut v26244: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v26245: u32 = v26244 as u32;
    let mut v26246: u32 = (v26243 as u64 & v26245 as u64) as u32;
    let mut v26247: u32 = ((v26246 as u64) << 1 as u64)
        as u32;
    let mut v26248: u32 = (v26247 as u64
        & 206 as u64 as u64) as u32;
    let mut v26249: u32 = (v26246 as u64).wrapping_sub(v26248 as u64)
        as u32;
    let mut v26250: u8 = v26249 as u8;
    let mut v26251: u8 = (v26250 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v26252: u8 = (v26251 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v26253: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v26254: u8 = v26253 as u8;
    let mut v26255: u8 = (v26254 as u64
        & 31 as u64 as u64) as u8;
    let mut v26256: u8 = (v26252 as u64 >> v26255 as i32)
        as u8;
    let mut v26257: u64 = v26230 << 3 as u64;
    let mut v26258: u64 = v26257.wrapping_add((*s).v84);
    let mut v26259: u64 = profile_read((*s).ctx, v26258, 8 as u64);
    let mut v26260: u8 = ((v26256 as u64) << 1 as u64)
        as u8;
    let mut v26261: u8 = v26242 as u8;
    let mut v26262: u8 = (v26261 as u64
        ^ 61 as u64 as u64) as u8;
    let mut v26263: u8 = (v26260 as u64
        & 20 as u64 as u64) as u8;
    let mut v26264: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v26265: u8 = v26264 as u8;
    let mut v26266: u8 = (v26265 as u64
        & 31 as u64 as u64) as u8;
    let mut v26267: u8 = ((v26262 as u64) << v26266 as i32)
        as u8;
    let mut v26268: u8 = ((v26267 as u64) << 1 as u64)
        as u8;
    let mut v26269: u8 = (v26268 as u64
        & 100 as u64 as u64) as u8;
    let mut v26270: u64 = v26259
        .wrapping_add(18446744072017982470 as u64 as u64);
    let mut v26271: u64 = profile_read((*s).ctx, v26270, 4 as u64);
    let mut v26272: u32 = v26271 as u32;
    let mut v26273: u32 = (v26272 as u64
        ^ 2885863651 as u64 as u64) as u32;
    let mut v26274: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v26275: u32 = v26274 as u32;
    let mut v26276: u32 = (v26273 as u64 & v26275 as u64) as u32;
    let mut v26277: u32 = ((v26276 as u64) << 1 as u64)
        as u32;
    let mut v26278: u32 = (v26277 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v26279: u32 = (v26276 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v26280: u32 = (v26279 as u64).wrapping_sub(v26278 as u64)
        as u32;
    let mut v26281: u8 = (v26256 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v26282: u8 = (v26281 as u64).wrapping_sub(v26263 as u64)
        as u8;
    let mut v26283: u8 = (v26267 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v26284: u8 = (v26283 as u64).wrapping_sub(v26269 as u64)
        as u8;
    let mut v26285: u32 = (v26280 as u64 >> 1 as u64)
        as u32;
    let mut v26286: u8 = (v26284 as u64 ^ v26282 as u64) as u8;
    let mut v26287: u8 = (v26286 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v26288: u8 = (v26287 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v26289: u32 = v26288 as u32;
    let mut v26290: u64 = v26288 as u64;
    let mut v26291: u32 = (v26289 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v26292: u32 = ((v26289 as u64) << 1 as u64)
        as u32;
    let mut v26293: u32 = (v26292 as u64
        & 500 as u64 as u64) as u32;
    let mut v26294: u32 = (v26291 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v26295: u32 = (v26294 as u64).wrapping_add(v26293 as u64)
        as u32;
    let mut v26296: u64 = v26295 as u64;
    let mut v26297: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26298: u32 = (v26285 as u64 ^ v26272 as u64) as u32;
    let mut v26299: u32 = (v26298 as u64
        ^ 2724497035 as u64 as u64) as u32;
    let mut v26300: u64 = v26290 << 2 as u64;
    let mut v26301: u64 = v26300.wrapping_add(v26297);
    profile_write((*s).ctx, v26301, 4 as u64, v26296);
    let mut v26303: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v26304: u32 = v26303 as u32;
    let mut v26305: u32 = (v26299 as u64 & v26304 as u64) as u32;
    let mut v26306: u32 = ((v26305 as u64) << 1 as u64)
        as u32;
    let mut v26307: u32 = (v26306 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v26308: u32 = (v26305 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v26309: u32 = (v26308 as u64).wrapping_sub(v26307 as u64)
        as u32;
    let mut v26310: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v26311: u32 = v26310 as u32;
    let mut v26312: u32 = (v26299 as u64 & v26311 as u64) as u32;
    let mut v26313: u32 = ((v26312 as u64) << 1 as u64)
        as u32;
    let mut v26314: u32 = (v26313 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v26315: u32 = (v26312 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v26316: u32 = (v26315 as u64).wrapping_sub(v26314 as u64)
        as u32;
    let mut v26317: u32 = (v26309 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v26318: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v26319: u32 = v26318 as u32;
    let mut v26320: u32 = (v26319 as u64
        & 31 as u64 as u64) as u32;
    let mut v26321: u32 = ((v26317 as u64) << v26320) as u32;
    let mut v26322: u32 = ((v26321 as u64) << 1 as u64)
        as u32;
    let mut v26323: u32 = (v26322 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v26324: u32 = (v26316 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v26325: u32 = (v26321 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v26326: u32 = (v26325 as u64).wrapping_sub(v26323 as u64)
        as u32;
    let mut v26327: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v26328: u32 = v26327 as u32;
    let mut v26329: u32 = (v26328 as u64
        & 31 as u64 as u64) as u32;
    let mut v26330: u32 = (v26324 as u64 >> v26329) as u32;
    let mut v26331: u32 = ((v26330 as u64) << 1 as u64)
        as u32;
    let mut v26332: u32 = (v26331 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v26333: u32 = (v26330 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v26334: u32 = (v26333 as u64).wrapping_sub(v26332 as u64)
        as u32;
    let mut v26335: u32 = (v26334 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v26336: u32 = (v26326 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v26337: u32 = (v26336 as u64 | v26335 as u64) as u32;
    let mut v26338: u32 = ((v26337 as u64) << 1 as u64)
        as u32;
    let mut v26339: u32 = (v26338 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v26340: u32 = (v26337 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v26341: u32 = (v26340 as u64).wrapping_sub(v26339 as u64)
        as u32;
    let mut v26342: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v26343: u64 = v26342 ^ (*s).v14059;
    let mut v26344: u32 = v26343 as u32;
    let mut v26345: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26346: u64 = v26300.wrapping_add(v26345);
    let mut v26347: u64 = profile_read((*s).ctx, v26346, 1 as u64);
    let mut v26348: u32 = (v26341 as u64 ^ v26344 as u64) as u32;
    let mut v26349: u32 = (v26348 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v26350: u64 = v26349 as u64;
    let mut v26351: u64 = v26347 << 2 as u64;
    let mut v26352: u64 = v26351 & 1020 as u64 as u64;
    let mut v26353: u64 = v26352.wrapping_add(v26345);
    profile_write((*s).ctx, v26353, 4 as u64, v26350);
    let mut v26355: u64 = (*s)
        .v14058
        .wrapping_add(600 as u64 as u64);
    let mut v26356: u64 = profile_read((*s).ctx, v26355, 4 as u64);
    let mut v26357: u64 = v26356 ^ (*s).v14157;
    let mut v26358: u32 = v26357 as u32;
    let mut v26359: u32 = (v26358 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v26360: u64 = v26359 as u64;
    let mut v26361: u64 = v26225
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v26361);
    let mut v26363: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v26364: u32 = (v26228 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v26365: u64 = v26300.wrapping_add(v26363);
    profile_write((*s).ctx, v26365, 4 as u64, v26360);
    let mut v26367: u64 = v26364 as i32 as u64;
    let mut v26368: u64 = v26367 << 2 as u64;
    let mut v26369: u64 = v26368.wrapping_add((*s).v61);
    let mut v26370: u64 = profile_read((*s).ctx, v26369, 4 as u64);
    let mut v26371: u64 = v26370
        & 4294967295 as u64 as u64;
    let mut v26372: u8 = ((v26371 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v26372 != 0 {
        return 101 as u32
    } else {
        (*s).v68 = 186602 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_101(mut s: *mut forward_state) -> u32 {
    let mut v26374: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v26375: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v26376: u32 = v26375 as u32;
    let mut v26377: u32 = (v26376 as u64
        & 81 as u64 as u64) as u32;
    let mut v26378: u32 = ((v26376 as u64) << 1 as u64)
        as u32;
    let mut v26379: u32 = (v26378 as u64
        & 2 as u64 as u64) as u32;
    let mut v26380: u32 = v26374 as u32;
    let mut v26381: u32 = (v26380 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v26382: u32 = (v26377 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v26383: u32 = (v26382 as u64).wrapping_sub(v26379 as u64)
        as u32;
    let mut v26384: u64 = v26381 as i32 as u64;
    let mut v26385: u32 = (v26383 as u64 >> 1 as u64)
        as u32;
    let mut v26386: u32 = (v26385 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v26387: u32 = ((v26386 as u64) << 1 as u64)
        as u32;
    let mut v26388: u32 = (v26387 as u64
        & 96 as u64 as u64) as u32;
    let mut v26389: u32 = (v26386 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v26390: u32 = (v26389 as u64).wrapping_sub(v26388 as u64)
        as u32;
    let mut v26391: u32 = (v26390 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v26392: u32 = ((v26391 as u64) << 1 as u64)
        as u32;
    let mut v26393: u32 = (v26392 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v26394: u32 = (v26391 as u64).wrapping_sub(v26393 as u64)
        as u32;
    let mut v26395: u32 = (v26394 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v26396: u32 = (v26395 as u64
        ^ 428247100 as u64 as u64) as u32;
    let mut v26397: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v26398: u32 = v26397 as u32;
    let mut v26399: u32 = (v26396 as u64 & v26398 as u64) as u32;
    let mut v26400: u32 = ((v26399 as u64) << 1 as u64)
        as u32;
    let mut v26401: u32 = (v26400 as u64
        & 206 as u64 as u64) as u32;
    let mut v26402: u32 = (v26399 as u64).wrapping_sub(v26401 as u64)
        as u32;
    let mut v26403: u8 = v26402 as u8;
    let mut v26404: u8 = (v26403 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v26405: u8 = (v26404 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v26406: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v26407: u8 = v26406 as u8;
    let mut v26408: u8 = (v26407 as u64
        & 31 as u64 as u64) as u8;
    let mut v26409: u8 = (v26405 as u64 >> v26408 as i32)
        as u8;
    let mut v26410: u64 = v26384 << 3 as u64;
    let mut v26411: u64 = v26410.wrapping_add((*s).v84);
    let mut v26412: u64 = profile_read((*s).ctx, v26411, 8 as u64);
    let mut v26413: u8 = ((v26409 as u64) << 1 as u64)
        as u8;
    let mut v26414: u8 = v26395 as u8;
    let mut v26415: u8 = (v26414 as u64
        ^ 60 as u64 as u64) as u8;
    let mut v26416: u8 = (v26413 as u64
        & 20 as u64 as u64) as u8;
    let mut v26417: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v26418: u8 = v26417 as u8;
    let mut v26419: u8 = (v26418 as u64
        & 31 as u64 as u64) as u8;
    let mut v26420: u8 = ((v26415 as u64) << v26419 as i32)
        as u8;
    let mut v26421: u8 = ((v26420 as u64) << 1 as u64)
        as u8;
    let mut v26422: u8 = (v26421 as u64
        & 100 as u64 as u64) as u8;
    let mut v26423: u64 = v26412
        .wrapping_add(18446744072017982466 as u64 as u64);
    let mut v26424: u64 = profile_read((*s).ctx, v26423, 4 as u64);
    let mut v26425: u32 = v26424 as u32;
    let mut v26426: u32 = (v26425 as u64
        ^ 2885863650 as u64 as u64) as u32;
    let mut v26427: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v26428: u32 = v26427 as u32;
    let mut v26429: u32 = (v26426 as u64 & v26428 as u64) as u32;
    let mut v26430: u32 = ((v26429 as u64) << 1 as u64)
        as u32;
    let mut v26431: u32 = (v26430 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v26432: u32 = (v26429 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v26433: u32 = (v26432 as u64).wrapping_sub(v26431 as u64)
        as u32;
    let mut v26434: u8 = (v26409 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v26435: u8 = (v26434 as u64).wrapping_sub(v26416 as u64)
        as u8;
    let mut v26436: u8 = (v26420 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v26437: u8 = (v26436 as u64).wrapping_sub(v26422 as u64)
        as u8;
    let mut v26438: u32 = (v26433 as u64 >> 1 as u64)
        as u32;
    let mut v26439: u8 = (v26437 as u64 ^ v26435 as u64) as u8;
    let mut v26440: u8 = (v26439 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v26441: u8 = (v26440 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v26442: u32 = v26441 as u32;
    let mut v26443: u64 = v26441 as u64;
    let mut v26444: u32 = (v26442 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v26445: u32 = ((v26442 as u64) << 1 as u64)
        as u32;
    let mut v26446: u32 = (v26445 as u64
        & 500 as u64 as u64) as u32;
    let mut v26447: u32 = (v26444 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v26448: u32 = (v26447 as u64).wrapping_add(v26446 as u64)
        as u32;
    let mut v26449: u64 = v26448 as u64;
    let mut v26450: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26451: u32 = (v26438 as u64 ^ v26425 as u64) as u32;
    let mut v26452: u32 = (v26451 as u64
        ^ 2724497034 as u64 as u64) as u32;
    let mut v26453: u64 = v26443 << 2 as u64;
    let mut v26454: u64 = v26453.wrapping_add(v26450);
    profile_write((*s).ctx, v26454, 4 as u64, v26449);
    let mut v26456: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v26457: u32 = v26456 as u32;
    let mut v26458: u32 = (v26452 as u64 & v26457 as u64) as u32;
    let mut v26459: u32 = ((v26458 as u64) << 1 as u64)
        as u32;
    let mut v26460: u32 = (v26459 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v26461: u32 = (v26458 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v26462: u32 = (v26461 as u64).wrapping_sub(v26460 as u64)
        as u32;
    let mut v26463: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v26464: u32 = v26463 as u32;
    let mut v26465: u32 = (v26452 as u64 & v26464 as u64) as u32;
    let mut v26466: u32 = ((v26465 as u64) << 1 as u64)
        as u32;
    let mut v26467: u32 = (v26466 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v26468: u32 = (v26465 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v26469: u32 = (v26468 as u64).wrapping_sub(v26467 as u64)
        as u32;
    let mut v26470: u32 = (v26462 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v26471: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v26472: u32 = v26471 as u32;
    let mut v26473: u32 = (v26472 as u64
        & 31 as u64 as u64) as u32;
    let mut v26474: u32 = ((v26470 as u64) << v26473) as u32;
    let mut v26475: u32 = ((v26474 as u64) << 1 as u64)
        as u32;
    let mut v26476: u32 = (v26475 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v26477: u32 = (v26469 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v26478: u32 = (v26474 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v26479: u32 = (v26478 as u64).wrapping_sub(v26476 as u64)
        as u32;
    let mut v26480: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v26481: u32 = v26480 as u32;
    let mut v26482: u32 = (v26481 as u64
        & 31 as u64 as u64) as u32;
    let mut v26483: u32 = (v26477 as u64 >> v26482) as u32;
    let mut v26484: u32 = ((v26483 as u64) << 1 as u64)
        as u32;
    let mut v26485: u32 = (v26484 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v26486: u32 = (v26483 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v26487: u32 = (v26486 as u64).wrapping_sub(v26485 as u64)
        as u32;
    let mut v26488: u32 = (v26487 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v26489: u32 = (v26479 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v26490: u32 = (v26489 as u64 | v26488 as u64) as u32;
    let mut v26491: u32 = ((v26490 as u64) << 1 as u64)
        as u32;
    let mut v26492: u32 = (v26491 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v26493: u32 = (v26490 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v26494: u32 = (v26493 as u64).wrapping_sub(v26492 as u64)
        as u32;
    let mut v26495: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v26496: u64 = v26495 ^ (*s).v14059;
    let mut v26497: u32 = v26496 as u32;
    let mut v26498: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26499: u64 = v26453.wrapping_add(v26498);
    let mut v26500: u64 = profile_read((*s).ctx, v26499, 1 as u64);
    let mut v26501: u32 = (v26494 as u64 ^ v26497 as u64) as u32;
    let mut v26502: u32 = (v26501 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v26503: u64 = v26502 as u64;
    let mut v26504: u64 = v26500 << 2 as u64;
    let mut v26505: u64 = v26504 & 1020 as u64 as u64;
    let mut v26506: u64 = v26505.wrapping_add(v26498);
    profile_write((*s).ctx, v26506, 4 as u64, v26503);
    let mut v26508: u64 = (*s)
        .v14058
        .wrapping_add(604 as u64 as u64);
    let mut v26509: u64 = profile_read((*s).ctx, v26508, 4 as u64);
    let mut v26510: u64 = v26509 ^ (*s).v14157;
    let mut v26511: u32 = v26510 as u32;
    let mut v26512: u32 = (v26511 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v26513: u64 = v26512 as u64;
    let mut v26514: u64 = v26374
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v26514);
    let mut v26516: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v26517: u32 = (v26380 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v26518: u64 = v26453.wrapping_add(v26516);
    profile_write((*s).ctx, v26518, 4 as u64, v26513);
    let mut v26520: u64 = v26517 as i32 as u64;
    let mut v26521: u64 = v26520 << 2 as u64;
    let mut v26522: u64 = v26521.wrapping_add((*s).v61);
    let mut v26523: u64 = profile_read((*s).ctx, v26522, 4 as u64);
    let mut v26524: u64 = v26523
        & 4294967295 as u64 as u64;
    let mut v26525: u8 = ((v26524 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v26525 != 0 {
        return 102 as u32
    } else {
        (*s).v68 = 186754 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_102(mut s: *mut forward_state) -> u32 {
    let mut v26527: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v26528: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v26529: u32 = v26528 as u32;
    let mut v26530: u32 = v26527 as u32;
    let mut v26531: u32 = (v26530 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v26532: u64 = v26531 as i32 as u64;
    let mut v26533: u32 = (v26529 as u64 >> 1 as u64)
        as u32;
    let mut v26534: u32 = (v26533 as u64
        & 41 as u64 as u64) as u32;
    let mut v26535: u32 = (v26534 as u64
        ^ 47 as u64 as u64) as u32;
    let mut v26536: u32 = ((v26535 as u64) << 1 as u64)
        as u32;
    let mut v26537: u32 = (v26536 as u64
        & 64 as u64 as u64) as u32;
    let mut v26538: u32 = (v26535 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v26539: u32 = (v26538 as u64).wrapping_sub(v26537 as u64)
        as u32;
    let mut v26540: u32 = (v26539 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v26541: u32 = ((v26540 as u64) << 1 as u64)
        as u32;
    let mut v26542: u32 = (v26541 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v26543: u32 = (v26540 as u64).wrapping_sub(v26542 as u64)
        as u32;
    let mut v26544: u32 = (v26543 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v26545: u32 = (v26544 as u64
        ^ 428247103 as u64 as u64) as u32;
    let mut v26546: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v26547: u32 = v26546 as u32;
    let mut v26548: u32 = (v26545 as u64 & v26547 as u64) as u32;
    let mut v26549: u32 = ((v26548 as u64) << 1 as u64)
        as u32;
    let mut v26550: u32 = (v26549 as u64
        & 206 as u64 as u64) as u32;
    let mut v26551: u32 = (v26548 as u64).wrapping_sub(v26550 as u64)
        as u32;
    let mut v26552: u8 = v26551 as u8;
    let mut v26553: u8 = (v26552 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v26554: u8 = (v26553 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v26555: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v26556: u8 = v26555 as u8;
    let mut v26557: u8 = (v26556 as u64
        & 31 as u64 as u64) as u8;
    let mut v26558: u8 = (v26554 as u64 >> v26557 as i32)
        as u8;
    let mut v26559: u64 = v26532 << 3 as u64;
    let mut v26560: u64 = v26559.wrapping_add((*s).v84);
    let mut v26561: u64 = profile_read((*s).ctx, v26560, 8 as u64);
    let mut v26562: u8 = ((v26558 as u64) << 1 as u64)
        as u8;
    let mut v26563: u8 = v26544 as u8;
    let mut v26564: u8 = (v26563 as u64
        ^ 63 as u64 as u64) as u8;
    let mut v26565: u8 = (v26562 as u64
        & 20 as u64 as u64) as u8;
    let mut v26566: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v26567: u8 = v26566 as u8;
    let mut v26568: u8 = (v26567 as u64
        & 31 as u64 as u64) as u8;
    let mut v26569: u8 = ((v26564 as u64) << v26568 as i32)
        as u8;
    let mut v26570: u8 = ((v26569 as u64) << 1 as u64)
        as u8;
    let mut v26571: u8 = (v26570 as u64
        & 100 as u64 as u64) as u8;
    let mut v26572: u64 = v26561
        .wrapping_add(18446744072017982462 as u64 as u64);
    let mut v26573: u64 = profile_read((*s).ctx, v26572, 4 as u64);
    let mut v26574: u32 = v26573 as u32;
    let mut v26575: u32 = (v26574 as u64
        ^ 2885863649 as u64 as u64) as u32;
    let mut v26576: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v26577: u32 = v26576 as u32;
    let mut v26578: u32 = (v26575 as u64 & v26577 as u64) as u32;
    let mut v26579: u32 = ((v26578 as u64) << 1 as u64)
        as u32;
    let mut v26580: u32 = (v26579 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v26581: u32 = (v26578 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v26582: u32 = (v26581 as u64).wrapping_sub(v26580 as u64)
        as u32;
    let mut v26583: u8 = (v26558 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v26584: u8 = (v26583 as u64).wrapping_sub(v26565 as u64)
        as u8;
    let mut v26585: u8 = (v26569 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v26586: u8 = (v26585 as u64).wrapping_sub(v26571 as u64)
        as u8;
    let mut v26587: u32 = (v26582 as u64 >> 1 as u64)
        as u32;
    let mut v26588: u8 = (v26586 as u64 ^ v26584 as u64) as u8;
    let mut v26589: u8 = (v26588 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v26590: u8 = (v26589 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v26591: u32 = v26590 as u32;
    let mut v26592: u64 = v26590 as u64;
    let mut v26593: u32 = (v26591 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v26594: u32 = ((v26591 as u64) << 1 as u64)
        as u32;
    let mut v26595: u32 = (v26594 as u64
        & 500 as u64 as u64) as u32;
    let mut v26596: u32 = (v26593 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v26597: u32 = (v26596 as u64).wrapping_add(v26595 as u64)
        as u32;
    let mut v26598: u64 = v26597 as u64;
    let mut v26599: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26600: u32 = (v26587 as u64 ^ v26574 as u64) as u32;
    let mut v26601: u32 = (v26600 as u64
        ^ 2724497033 as u64 as u64) as u32;
    let mut v26602: u64 = v26592 << 2 as u64;
    let mut v26603: u64 = v26602.wrapping_add(v26599);
    profile_write((*s).ctx, v26603, 4 as u64, v26598);
    let mut v26605: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v26606: u32 = v26605 as u32;
    let mut v26607: u32 = (v26601 as u64 & v26606 as u64) as u32;
    let mut v26608: u32 = ((v26607 as u64) << 1 as u64)
        as u32;
    let mut v26609: u32 = (v26608 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v26610: u32 = (v26607 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v26611: u32 = (v26610 as u64).wrapping_sub(v26609 as u64)
        as u32;
    let mut v26612: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v26613: u32 = v26612 as u32;
    let mut v26614: u32 = (v26601 as u64 & v26613 as u64) as u32;
    let mut v26615: u32 = ((v26614 as u64) << 1 as u64)
        as u32;
    let mut v26616: u32 = (v26615 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v26617: u32 = (v26614 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v26618: u32 = (v26617 as u64).wrapping_sub(v26616 as u64)
        as u32;
    let mut v26619: u32 = (v26611 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v26620: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v26621: u32 = v26620 as u32;
    let mut v26622: u32 = (v26621 as u64
        & 31 as u64 as u64) as u32;
    let mut v26623: u32 = ((v26619 as u64) << v26622) as u32;
    let mut v26624: u32 = ((v26623 as u64) << 1 as u64)
        as u32;
    let mut v26625: u32 = (v26624 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v26626: u32 = (v26618 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v26627: u32 = (v26623 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v26628: u32 = (v26627 as u64).wrapping_sub(v26625 as u64)
        as u32;
    let mut v26629: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v26630: u32 = v26629 as u32;
    let mut v26631: u32 = (v26630 as u64
        & 31 as u64 as u64) as u32;
    let mut v26632: u32 = (v26626 as u64 >> v26631) as u32;
    let mut v26633: u32 = ((v26632 as u64) << 1 as u64)
        as u32;
    let mut v26634: u32 = (v26633 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v26635: u32 = (v26632 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v26636: u32 = (v26635 as u64).wrapping_sub(v26634 as u64)
        as u32;
    let mut v26637: u32 = (v26636 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v26638: u32 = (v26628 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v26639: u32 = (v26638 as u64 | v26637 as u64) as u32;
    let mut v26640: u32 = ((v26639 as u64) << 1 as u64)
        as u32;
    let mut v26641: u32 = (v26640 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v26642: u32 = (v26639 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v26643: u32 = (v26642 as u64).wrapping_sub(v26641 as u64)
        as u32;
    let mut v26644: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v26645: u64 = v26644 ^ (*s).v14059;
    let mut v26646: u32 = v26645 as u32;
    let mut v26647: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26648: u64 = v26602.wrapping_add(v26647);
    let mut v26649: u64 = profile_read((*s).ctx, v26648, 1 as u64);
    let mut v26650: u32 = (v26643 as u64 ^ v26646 as u64) as u32;
    let mut v26651: u32 = (v26650 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v26652: u64 = v26651 as u64;
    let mut v26653: u64 = v26649 << 2 as u64;
    let mut v26654: u64 = v26653 & 1020 as u64 as u64;
    let mut v26655: u64 = v26654.wrapping_add(v26647);
    profile_write((*s).ctx, v26655, 4 as u64, v26652);
    let mut v26657: u64 = (*s)
        .v14058
        .wrapping_add(592 as u64 as u64);
    let mut v26658: u64 = profile_read((*s).ctx, v26657, 4 as u64);
    let mut v26659: u64 = v26658 ^ (*s).v14157;
    let mut v26660: u32 = v26659 as u32;
    let mut v26661: u32 = (v26660 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v26662: u64 = v26661 as u64;
    let mut v26663: u64 = v26527
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v26663);
    let mut v26665: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v26666: u32 = (v26530 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v26667: u64 = v26602.wrapping_add(v26665);
    profile_write((*s).ctx, v26667, 4 as u64, v26662);
    let mut v26669: u64 = v26666 as i32 as u64;
    let mut v26670: u64 = v26669 << 2 as u64;
    let mut v26671: u64 = v26670.wrapping_add((*s).v61);
    let mut v26672: u64 = profile_read((*s).ctx, v26671, 4 as u64);
    let mut v26673: u64 = v26672
        & 4294967295 as u64 as u64;
    let mut v26674: u8 = ((v26673 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v26674 != 0 {
        return 103 as u32
    } else {
        (*s).v68 = 186906 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_103(mut s: *mut forward_state) -> u32 {
    let mut v26676: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v26677: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v26678: u32 = v26677 as u32;
    let mut v26679: u32 = (v26678 as u64
        & 83 as u64 as u64) as u32;
    let mut v26680: u32 = ((v26678 as u64) << 1 as u64)
        as u32;
    let mut v26681: u32 = (v26680 as u64
        & 2 as u64 as u64) as u32;
    let mut v26682: u32 = v26676 as u32;
    let mut v26683: u32 = (v26682 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v26684: u32 = (v26679 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v26685: u32 = (v26684 as u64).wrapping_sub(v26681 as u64)
        as u32;
    let mut v26686: u64 = v26683 as i32 as u64;
    let mut v26687: u32 = (v26685 as u64 >> 1 as u64)
        as u32;
    let mut v26688: u32 = (v26687 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v26689: u32 = ((v26688 as u64) << 1 as u64)
        as u32;
    let mut v26690: u32 = (v26689 as u64
        & 96 as u64 as u64) as u32;
    let mut v26691: u32 = (v26688 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v26692: u32 = (v26691 as u64).wrapping_sub(v26690 as u64)
        as u32;
    let mut v26693: u32 = (v26692 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v26694: u32 = ((v26693 as u64) << 1 as u64)
        as u32;
    let mut v26695: u32 = (v26694 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v26696: u32 = (v26693 as u64).wrapping_sub(v26695 as u64)
        as u32;
    let mut v26697: u32 = (v26696 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v26698: u32 = (v26697 as u64
        ^ 428247102 as u64 as u64) as u32;
    let mut v26699: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v26700: u32 = v26699 as u32;
    let mut v26701: u32 = (v26698 as u64 & v26700 as u64) as u32;
    let mut v26702: u32 = ((v26701 as u64) << 1 as u64)
        as u32;
    let mut v26703: u32 = (v26702 as u64
        & 206 as u64 as u64) as u32;
    let mut v26704: u32 = (v26701 as u64).wrapping_sub(v26703 as u64)
        as u32;
    let mut v26705: u8 = v26704 as u8;
    let mut v26706: u8 = (v26705 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v26707: u8 = (v26706 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v26708: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v26709: u8 = v26708 as u8;
    let mut v26710: u8 = (v26709 as u64
        & 31 as u64 as u64) as u8;
    let mut v26711: u8 = (v26707 as u64 >> v26710 as i32)
        as u8;
    let mut v26712: u64 = v26686 << 3 as u64;
    let mut v26713: u64 = v26712.wrapping_add((*s).v84);
    let mut v26714: u64 = profile_read((*s).ctx, v26713, 8 as u64);
    let mut v26715: u8 = ((v26711 as u64) << 1 as u64)
        as u8;
    let mut v26716: u8 = v26697 as u8;
    let mut v26717: u8 = (v26716 as u64
        ^ 62 as u64 as u64) as u8;
    let mut v26718: u8 = (v26715 as u64
        & 20 as u64 as u64) as u8;
    let mut v26719: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v26720: u8 = v26719 as u8;
    let mut v26721: u8 = (v26720 as u64
        & 31 as u64 as u64) as u8;
    let mut v26722: u8 = ((v26717 as u64) << v26721 as i32)
        as u8;
    let mut v26723: u8 = ((v26722 as u64) << 1 as u64)
        as u8;
    let mut v26724: u8 = (v26723 as u64
        & 100 as u64 as u64) as u8;
    let mut v26725: u64 = v26714
        .wrapping_add(18446744072017982458 as u64 as u64);
    let mut v26726: u64 = profile_read((*s).ctx, v26725, 4 as u64);
    let mut v26727: u32 = v26726 as u32;
    let mut v26728: u32 = (v26727 as u64
        ^ 2885863648 as u64 as u64) as u32;
    let mut v26729: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v26730: u32 = v26729 as u32;
    let mut v26731: u32 = (v26728 as u64 & v26730 as u64) as u32;
    let mut v26732: u32 = ((v26731 as u64) << 1 as u64)
        as u32;
    let mut v26733: u32 = (v26732 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v26734: u32 = (v26731 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v26735: u32 = (v26734 as u64).wrapping_sub(v26733 as u64)
        as u32;
    let mut v26736: u8 = (v26711 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v26737: u8 = (v26736 as u64).wrapping_sub(v26718 as u64)
        as u8;
    let mut v26738: u8 = (v26722 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v26739: u8 = (v26738 as u64).wrapping_sub(v26724 as u64)
        as u8;
    let mut v26740: u32 = (v26735 as u64 >> 1 as u64)
        as u32;
    let mut v26741: u8 = (v26739 as u64 ^ v26737 as u64) as u8;
    let mut v26742: u8 = (v26741 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v26743: u8 = (v26742 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v26744: u32 = v26743 as u32;
    let mut v26745: u64 = v26743 as u64;
    let mut v26746: u32 = (v26744 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v26747: u32 = ((v26744 as u64) << 1 as u64)
        as u32;
    let mut v26748: u32 = (v26747 as u64
        & 500 as u64 as u64) as u32;
    let mut v26749: u32 = (v26746 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v26750: u32 = (v26749 as u64).wrapping_add(v26748 as u64)
        as u32;
    let mut v26751: u64 = v26750 as u64;
    let mut v26752: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26753: u32 = (v26740 as u64 ^ v26727 as u64) as u32;
    let mut v26754: u32 = (v26753 as u64
        ^ 2724497032 as u64 as u64) as u32;
    let mut v26755: u64 = v26745 << 2 as u64;
    let mut v26756: u64 = v26755.wrapping_add(v26752);
    profile_write((*s).ctx, v26756, 4 as u64, v26751);
    let mut v26758: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v26759: u32 = v26758 as u32;
    let mut v26760: u32 = (v26754 as u64 & v26759 as u64) as u32;
    let mut v26761: u32 = ((v26760 as u64) << 1 as u64)
        as u32;
    let mut v26762: u32 = (v26761 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v26763: u32 = (v26760 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v26764: u32 = (v26763 as u64).wrapping_sub(v26762 as u64)
        as u32;
    let mut v26765: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v26766: u32 = v26765 as u32;
    let mut v26767: u32 = (v26754 as u64 & v26766 as u64) as u32;
    let mut v26768: u32 = ((v26767 as u64) << 1 as u64)
        as u32;
    let mut v26769: u32 = (v26768 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v26770: u32 = (v26767 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v26771: u32 = (v26770 as u64).wrapping_sub(v26769 as u64)
        as u32;
    let mut v26772: u32 = (v26764 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v26773: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v26774: u32 = v26773 as u32;
    let mut v26775: u32 = (v26774 as u64
        & 31 as u64 as u64) as u32;
    let mut v26776: u32 = ((v26772 as u64) << v26775) as u32;
    let mut v26777: u32 = ((v26776 as u64) << 1 as u64)
        as u32;
    let mut v26778: u32 = (v26777 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v26779: u32 = (v26771 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v26780: u32 = (v26776 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v26781: u32 = (v26780 as u64).wrapping_sub(v26778 as u64)
        as u32;
    let mut v26782: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v26783: u32 = v26782 as u32;
    let mut v26784: u32 = (v26783 as u64
        & 31 as u64 as u64) as u32;
    let mut v26785: u32 = (v26779 as u64 >> v26784) as u32;
    let mut v26786: u32 = ((v26785 as u64) << 1 as u64)
        as u32;
    let mut v26787: u32 = (v26786 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v26788: u32 = (v26785 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v26789: u32 = (v26788 as u64).wrapping_sub(v26787 as u64)
        as u32;
    let mut v26790: u32 = (v26789 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v26791: u32 = (v26781 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v26792: u32 = (v26791 as u64 | v26790 as u64) as u32;
    let mut v26793: u32 = ((v26792 as u64) << 1 as u64)
        as u32;
    let mut v26794: u32 = (v26793 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v26795: u32 = (v26792 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v26796: u32 = (v26795 as u64).wrapping_sub(v26794 as u64)
        as u32;
    let mut v26797: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v26798: u64 = v26797 ^ (*s).v14059;
    let mut v26799: u32 = v26798 as u32;
    let mut v26800: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26801: u64 = v26755.wrapping_add(v26800);
    let mut v26802: u64 = profile_read((*s).ctx, v26801, 1 as u64);
    let mut v26803: u32 = (v26796 as u64 ^ v26799 as u64) as u32;
    let mut v26804: u32 = (v26803 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v26805: u64 = v26804 as u64;
    let mut v26806: u64 = v26802 << 2 as u64;
    let mut v26807: u64 = v26806 & 1020 as u64 as u64;
    let mut v26808: u64 = v26807.wrapping_add(v26800);
    profile_write((*s).ctx, v26808, 4 as u64, v26805);
    let mut v26810: u64 = (*s)
        .v14058
        .wrapping_add(596 as u64 as u64);
    let mut v26811: u64 = profile_read((*s).ctx, v26810, 4 as u64);
    let mut v26812: u64 = v26811 ^ (*s).v14157;
    let mut v26813: u32 = v26812 as u32;
    let mut v26814: u32 = (v26813 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v26815: u64 = v26814 as u64;
    let mut v26816: u64 = v26676
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v26816);
    let mut v26818: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v26819: u32 = (v26682 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v26820: u64 = v26755.wrapping_add(v26818);
    profile_write((*s).ctx, v26820, 4 as u64, v26815);
    let mut v26822: u64 = v26819 as i32 as u64;
    let mut v26823: u64 = v26822 << 2 as u64;
    let mut v26824: u64 = v26823.wrapping_add((*s).v61);
    let mut v26825: u64 = profile_read((*s).ctx, v26824, 4 as u64);
    let mut v26826: u64 = v26825
        & 4294967295 as u64 as u64;
    let mut v26827: u8 = ((v26826 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v26827 != 0 {
        return 104 as u32
    } else {
        (*s).v68 = 187058 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_104(mut s: *mut forward_state) -> u32 {
    let mut v26829: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v26830: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v26831: u32 = v26830 as u32;
    let mut v26832: u32 = (v26831 as u64
        & 84 as u64 as u64) as u32;
    let mut v26833: u32 = ((v26831 as u64) << 1 as u64)
        as u32;
    let mut v26834: u32 = (v26833 as u64
        & 8 as u64 as u64) as u32;
    let mut v26835: u32 = v26829 as u32;
    let mut v26836: u32 = (v26835 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v26837: u32 = (v26832 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v26838: u32 = (v26837 as u64).wrapping_sub(v26834 as u64)
        as u32;
    let mut v26839: u64 = v26836 as i32 as u64;
    let mut v26840: u32 = (v26838 as u64 >> 1 as u64)
        as u32;
    let mut v26841: u32 = (v26840 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v26842: u32 = ((v26841 as u64) << 1 as u64)
        as u32;
    let mut v26843: u32 = (v26842 as u64
        & 96 as u64 as u64) as u32;
    let mut v26844: u32 = (v26841 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v26845: u32 = (v26844 as u64).wrapping_sub(v26843 as u64)
        as u32;
    let mut v26846: u32 = (v26845 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v26847: u32 = ((v26846 as u64) << 1 as u64)
        as u32;
    let mut v26848: u32 = (v26847 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v26849: u32 = (v26846 as u64).wrapping_sub(v26848 as u64)
        as u32;
    let mut v26850: u32 = (v26849 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v26851: u32 = (v26850 as u64
        ^ 428247097 as u64 as u64) as u32;
    let mut v26852: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v26853: u32 = v26852 as u32;
    let mut v26854: u32 = (v26851 as u64 & v26853 as u64) as u32;
    let mut v26855: u32 = ((v26854 as u64) << 1 as u64)
        as u32;
    let mut v26856: u32 = (v26855 as u64
        & 206 as u64 as u64) as u32;
    let mut v26857: u32 = (v26854 as u64).wrapping_sub(v26856 as u64)
        as u32;
    let mut v26858: u8 = v26857 as u8;
    let mut v26859: u8 = (v26858 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v26860: u8 = (v26859 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v26861: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v26862: u8 = v26861 as u8;
    let mut v26863: u8 = (v26862 as u64
        & 31 as u64 as u64) as u8;
    let mut v26864: u8 = (v26860 as u64 >> v26863 as i32)
        as u8;
    let mut v26865: u64 = v26839 << 3 as u64;
    let mut v26866: u64 = v26865.wrapping_add((*s).v84);
    let mut v26867: u64 = profile_read((*s).ctx, v26866, 8 as u64);
    let mut v26868: u8 = ((v26864 as u64) << 1 as u64)
        as u8;
    let mut v26869: u8 = v26850 as u8;
    let mut v26870: u8 = (v26869 as u64
        ^ 57 as u64 as u64) as u8;
    let mut v26871: u8 = (v26868 as u64
        & 20 as u64 as u64) as u8;
    let mut v26872: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v26873: u8 = v26872 as u8;
    let mut v26874: u8 = (v26873 as u64
        & 31 as u64 as u64) as u8;
    let mut v26875: u8 = ((v26870 as u64) << v26874 as i32)
        as u8;
    let mut v26876: u8 = ((v26875 as u64) << 1 as u64)
        as u8;
    let mut v26877: u8 = (v26876 as u64
        & 100 as u64 as u64) as u8;
    let mut v26878: u64 = v26867
        .wrapping_add(18446744072017982454 as u64 as u64);
    let mut v26879: u64 = profile_read((*s).ctx, v26878, 4 as u64);
    let mut v26880: u32 = v26879 as u32;
    let mut v26881: u32 = (v26880 as u64
        ^ 2885863655 as u64 as u64) as u32;
    let mut v26882: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v26883: u32 = v26882 as u32;
    let mut v26884: u32 = (v26881 as u64 & v26883 as u64) as u32;
    let mut v26885: u32 = ((v26884 as u64) << 1 as u64)
        as u32;
    let mut v26886: u32 = (v26885 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v26887: u32 = (v26884 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v26888: u32 = (v26887 as u64).wrapping_sub(v26886 as u64)
        as u32;
    let mut v26889: u8 = (v26864 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v26890: u8 = (v26889 as u64).wrapping_sub(v26871 as u64)
        as u8;
    let mut v26891: u8 = (v26875 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v26892: u8 = (v26891 as u64).wrapping_sub(v26877 as u64)
        as u8;
    let mut v26893: u32 = (v26888 as u64 >> 1 as u64)
        as u32;
    let mut v26894: u8 = (v26892 as u64 ^ v26890 as u64) as u8;
    let mut v26895: u8 = (v26894 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v26896: u8 = (v26895 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v26897: u32 = v26896 as u32;
    let mut v26898: u64 = v26896 as u64;
    let mut v26899: u32 = (v26897 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v26900: u32 = ((v26897 as u64) << 1 as u64)
        as u32;
    let mut v26901: u32 = (v26900 as u64
        & 500 as u64 as u64) as u32;
    let mut v26902: u32 = (v26899 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v26903: u32 = (v26902 as u64).wrapping_add(v26901 as u64)
        as u32;
    let mut v26904: u64 = v26903 as u64;
    let mut v26905: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26906: u32 = (v26893 as u64 ^ v26880 as u64) as u32;
    let mut v26907: u32 = (v26906 as u64
        ^ 2724497039 as u64 as u64) as u32;
    let mut v26908: u64 = v26898 << 2 as u64;
    let mut v26909: u64 = v26908.wrapping_add(v26905);
    profile_write((*s).ctx, v26909, 4 as u64, v26904);
    let mut v26911: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v26912: u32 = v26911 as u32;
    let mut v26913: u32 = (v26907 as u64 & v26912 as u64) as u32;
    let mut v26914: u32 = ((v26913 as u64) << 1 as u64)
        as u32;
    let mut v26915: u32 = (v26914 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v26916: u32 = (v26913 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v26917: u32 = (v26916 as u64).wrapping_sub(v26915 as u64)
        as u32;
    let mut v26918: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v26919: u32 = v26918 as u32;
    let mut v26920: u32 = (v26907 as u64 & v26919 as u64) as u32;
    let mut v26921: u32 = ((v26920 as u64) << 1 as u64)
        as u32;
    let mut v26922: u32 = (v26921 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v26923: u32 = (v26920 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v26924: u32 = (v26923 as u64).wrapping_sub(v26922 as u64)
        as u32;
    let mut v26925: u32 = (v26917 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v26926: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v26927: u32 = v26926 as u32;
    let mut v26928: u32 = (v26927 as u64
        & 31 as u64 as u64) as u32;
    let mut v26929: u32 = ((v26925 as u64) << v26928) as u32;
    let mut v26930: u32 = ((v26929 as u64) << 1 as u64)
        as u32;
    let mut v26931: u32 = (v26930 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v26932: u32 = (v26924 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v26933: u32 = (v26929 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v26934: u32 = (v26933 as u64).wrapping_sub(v26931 as u64)
        as u32;
    let mut v26935: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v26936: u32 = v26935 as u32;
    let mut v26937: u32 = (v26936 as u64
        & 31 as u64 as u64) as u32;
    let mut v26938: u32 = (v26932 as u64 >> v26937) as u32;
    let mut v26939: u32 = ((v26938 as u64) << 1 as u64)
        as u32;
    let mut v26940: u32 = (v26939 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v26941: u32 = (v26938 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v26942: u32 = (v26941 as u64).wrapping_sub(v26940 as u64)
        as u32;
    let mut v26943: u32 = (v26942 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v26944: u32 = (v26934 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v26945: u32 = (v26944 as u64 | v26943 as u64) as u32;
    let mut v26946: u32 = ((v26945 as u64) << 1 as u64)
        as u32;
    let mut v26947: u32 = (v26946 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v26948: u32 = (v26945 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v26949: u32 = (v26948 as u64).wrapping_sub(v26947 as u64)
        as u32;
    let mut v26950: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v26951: u64 = v26950 ^ (*s).v14059;
    let mut v26952: u32 = v26951 as u32;
    let mut v26953: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v26954: u64 = v26908.wrapping_add(v26953);
    let mut v26955: u64 = profile_read((*s).ctx, v26954, 1 as u64);
    let mut v26956: u32 = (v26949 as u64 ^ v26952 as u64) as u32;
    let mut v26957: u32 = (v26956 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v26958: u64 = v26957 as u64;
    let mut v26959: u64 = v26955 << 2 as u64;
    let mut v26960: u64 = v26959 & 1020 as u64 as u64;
    let mut v26961: u64 = v26960.wrapping_add(v26953);
    profile_write((*s).ctx, v26961, 4 as u64, v26958);
    let mut v26963: u64 = (*s)
        .v14058
        .wrapping_add(584 as u64 as u64);
    let mut v26964: u64 = profile_read((*s).ctx, v26963, 4 as u64);
    let mut v26965: u64 = v26964 ^ (*s).v14157;
    let mut v26966: u32 = v26965 as u32;
    let mut v26967: u32 = (v26966 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v26968: u64 = v26967 as u64;
    let mut v26969: u64 = v26829
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v26969);
    let mut v26971: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v26972: u32 = (v26835 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v26973: u64 = v26908.wrapping_add(v26971);
    profile_write((*s).ctx, v26973, 4 as u64, v26968);
    let mut v26975: u64 = v26972 as i32 as u64;
    let mut v26976: u64 = v26975 << 2 as u64;
    let mut v26977: u64 = v26976.wrapping_add((*s).v61);
    let mut v26978: u64 = profile_read((*s).ctx, v26977, 4 as u64);
    let mut v26979: u64 = v26978
        & 4294967295 as u64 as u64;
    let mut v26980: u8 = ((v26979 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v26980 != 0 {
        return 105 as u32
    } else {
        (*s).v68 = 187210 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_105(mut s: *mut forward_state) -> u32 {
    let mut v26982: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v26983: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v26984: u32 = v26983 as u32;
    let mut v26985: u32 = (v26984 as u64
        & 85 as u64 as u64) as u32;
    let mut v26986: u32 = ((v26984 as u64) << 1 as u64)
        as u32;
    let mut v26987: u32 = (v26986 as u64
        & 10 as u64 as u64) as u32;
    let mut v26988: u32 = v26982 as u32;
    let mut v26989: u32 = (v26988 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v26990: u32 = (v26985 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v26991: u32 = (v26990 as u64).wrapping_sub(v26987 as u64)
        as u32;
    let mut v26992: u64 = v26989 as i32 as u64;
    let mut v26993: u32 = (v26991 as u64 >> 1 as u64)
        as u32;
    let mut v26994: u32 = (v26993 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v26995: u32 = ((v26994 as u64) << 1 as u64)
        as u32;
    let mut v26996: u32 = (v26995 as u64
        & 96 as u64 as u64) as u32;
    let mut v26997: u32 = (v26994 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v26998: u32 = (v26997 as u64).wrapping_sub(v26996 as u64)
        as u32;
    let mut v26999: u32 = (v26998 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v27000: u32 = ((v26999 as u64) << 1 as u64)
        as u32;
    let mut v27001: u32 = (v27000 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v27002: u32 = (v26999 as u64).wrapping_sub(v27001 as u64)
        as u32;
    let mut v27003: u32 = (v27002 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v27004: u32 = (v27003 as u64
        ^ 428247096 as u64 as u64) as u32;
    let mut v27005: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v27006: u32 = v27005 as u32;
    let mut v27007: u32 = (v27004 as u64 & v27006 as u64) as u32;
    let mut v27008: u32 = ((v27007 as u64) << 1 as u64)
        as u32;
    let mut v27009: u32 = (v27008 as u64
        & 206 as u64 as u64) as u32;
    let mut v27010: u32 = (v27007 as u64).wrapping_sub(v27009 as u64)
        as u32;
    let mut v27011: u8 = v27010 as u8;
    let mut v27012: u8 = (v27011 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v27013: u8 = (v27012 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v27014: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v27015: u8 = v27014 as u8;
    let mut v27016: u8 = (v27015 as u64
        & 31 as u64 as u64) as u8;
    let mut v27017: u8 = (v27013 as u64 >> v27016 as i32)
        as u8;
    let mut v27018: u64 = v26992 << 3 as u64;
    let mut v27019: u64 = v27018.wrapping_add((*s).v84);
    let mut v27020: u64 = profile_read((*s).ctx, v27019, 8 as u64);
    let mut v27021: u8 = ((v27017 as u64) << 1 as u64)
        as u8;
    let mut v27022: u8 = v27003 as u8;
    let mut v27023: u8 = (v27022 as u64
        ^ 56 as u64 as u64) as u8;
    let mut v27024: u8 = (v27021 as u64
        & 20 as u64 as u64) as u8;
    let mut v27025: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v27026: u8 = v27025 as u8;
    let mut v27027: u8 = (v27026 as u64
        & 31 as u64 as u64) as u8;
    let mut v27028: u8 = ((v27023 as u64) << v27027 as i32)
        as u8;
    let mut v27029: u8 = ((v27028 as u64) << 1 as u64)
        as u8;
    let mut v27030: u8 = (v27029 as u64
        & 100 as u64 as u64) as u8;
    let mut v27031: u64 = v27020
        .wrapping_add(18446744072017982450 as u64 as u64);
    let mut v27032: u64 = profile_read((*s).ctx, v27031, 4 as u64);
    let mut v27033: u32 = v27032 as u32;
    let mut v27034: u32 = (v27033 as u64
        ^ 2885863654 as u64 as u64) as u32;
    let mut v27035: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v27036: u32 = v27035 as u32;
    let mut v27037: u32 = (v27034 as u64 & v27036 as u64) as u32;
    let mut v27038: u32 = ((v27037 as u64) << 1 as u64)
        as u32;
    let mut v27039: u32 = (v27038 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v27040: u32 = (v27037 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v27041: u32 = (v27040 as u64).wrapping_sub(v27039 as u64)
        as u32;
    let mut v27042: u8 = (v27017 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v27043: u8 = (v27042 as u64).wrapping_sub(v27024 as u64)
        as u8;
    let mut v27044: u8 = (v27028 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v27045: u8 = (v27044 as u64).wrapping_sub(v27030 as u64)
        as u8;
    let mut v27046: u32 = (v27041 as u64 >> 1 as u64)
        as u32;
    let mut v27047: u8 = (v27045 as u64 ^ v27043 as u64) as u8;
    let mut v27048: u8 = (v27047 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v27049: u8 = (v27048 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v27050: u32 = v27049 as u32;
    let mut v27051: u64 = v27049 as u64;
    let mut v27052: u32 = (v27050 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v27053: u32 = ((v27050 as u64) << 1 as u64)
        as u32;
    let mut v27054: u32 = (v27053 as u64
        & 500 as u64 as u64) as u32;
    let mut v27055: u32 = (v27052 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v27056: u32 = (v27055 as u64).wrapping_add(v27054 as u64)
        as u32;
    let mut v27057: u64 = v27056 as u64;
    let mut v27058: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27059: u32 = (v27046 as u64 ^ v27033 as u64) as u32;
    let mut v27060: u32 = (v27059 as u64
        ^ 2724497038 as u64 as u64) as u32;
    let mut v27061: u64 = v27051 << 2 as u64;
    let mut v27062: u64 = v27061.wrapping_add(v27058);
    profile_write((*s).ctx, v27062, 4 as u64, v27057);
    let mut v27064: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v27065: u32 = v27064 as u32;
    let mut v27066: u32 = (v27060 as u64 & v27065 as u64) as u32;
    let mut v27067: u32 = ((v27066 as u64) << 1 as u64)
        as u32;
    let mut v27068: u32 = (v27067 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v27069: u32 = (v27066 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v27070: u32 = (v27069 as u64).wrapping_sub(v27068 as u64)
        as u32;
    let mut v27071: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v27072: u32 = v27071 as u32;
    let mut v27073: u32 = (v27060 as u64 & v27072 as u64) as u32;
    let mut v27074: u32 = ((v27073 as u64) << 1 as u64)
        as u32;
    let mut v27075: u32 = (v27074 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v27076: u32 = (v27073 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v27077: u32 = (v27076 as u64).wrapping_sub(v27075 as u64)
        as u32;
    let mut v27078: u32 = (v27070 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v27079: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v27080: u32 = v27079 as u32;
    let mut v27081: u32 = (v27080 as u64
        & 31 as u64 as u64) as u32;
    let mut v27082: u32 = ((v27078 as u64) << v27081) as u32;
    let mut v27083: u32 = ((v27082 as u64) << 1 as u64)
        as u32;
    let mut v27084: u32 = (v27083 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v27085: u32 = (v27077 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v27086: u32 = (v27082 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v27087: u32 = (v27086 as u64).wrapping_sub(v27084 as u64)
        as u32;
    let mut v27088: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v27089: u32 = v27088 as u32;
    let mut v27090: u32 = (v27089 as u64
        & 31 as u64 as u64) as u32;
    let mut v27091: u32 = (v27085 as u64 >> v27090) as u32;
    let mut v27092: u32 = ((v27091 as u64) << 1 as u64)
        as u32;
    let mut v27093: u32 = (v27092 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v27094: u32 = (v27091 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v27095: u32 = (v27094 as u64).wrapping_sub(v27093 as u64)
        as u32;
    let mut v27096: u32 = (v27095 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v27097: u32 = (v27087 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v27098: u32 = (v27097 as u64 | v27096 as u64) as u32;
    let mut v27099: u32 = ((v27098 as u64) << 1 as u64)
        as u32;
    let mut v27100: u32 = (v27099 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v27101: u32 = (v27098 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v27102: u32 = (v27101 as u64).wrapping_sub(v27100 as u64)
        as u32;
    let mut v27103: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v27104: u64 = v27103 ^ (*s).v14059;
    let mut v27105: u32 = v27104 as u32;
    let mut v27106: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27107: u64 = v27061.wrapping_add(v27106);
    let mut v27108: u64 = profile_read((*s).ctx, v27107, 1 as u64);
    let mut v27109: u32 = (v27102 as u64 ^ v27105 as u64) as u32;
    let mut v27110: u32 = (v27109 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v27111: u64 = v27110 as u64;
    let mut v27112: u64 = v27108 << 2 as u64;
    let mut v27113: u64 = v27112 & 1020 as u64 as u64;
    let mut v27114: u64 = v27113.wrapping_add(v27106);
    profile_write((*s).ctx, v27114, 4 as u64, v27111);
    let mut v27116: u64 = (*s)
        .v14058
        .wrapping_add(588 as u64 as u64);
    let mut v27117: u64 = profile_read((*s).ctx, v27116, 4 as u64);
    let mut v27118: u64 = v27117 ^ (*s).v14157;
    let mut v27119: u32 = v27118 as u32;
    let mut v27120: u32 = (v27119 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v27121: u64 = v27120 as u64;
    let mut v27122: u64 = v26982
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v27122);
    let mut v27124: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v27125: u32 = (v26988 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v27126: u64 = v27061.wrapping_add(v27124);
    profile_write((*s).ctx, v27126, 4 as u64, v27121);
    let mut v27128: u64 = v27125 as i32 as u64;
    let mut v27129: u64 = v27128 << 2 as u64;
    let mut v27130: u64 = v27129.wrapping_add((*s).v61);
    let mut v27131: u64 = profile_read((*s).ctx, v27130, 4 as u64);
    let mut v27132: u64 = v27131
        & 4294967295 as u64 as u64;
    let mut v27133: u8 = ((v27132 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v27133 != 0 {
        return 106 as u32
    } else {
        (*s).v68 = 187362 as u64 as u64;
        return 2 as u32;
    };
}
#[inline]
pub(super) unsafe fn forward_block_106(mut s: *mut forward_state) -> u32 {
    let mut v27135: u64 = profile_read((*s).ctx, (*s).v28, 8 as u64);
    let mut v27136: u64 = profile_read((*s).ctx, (*s).v1398, 4 as u64);
    let mut v27137: u32 = v27136 as u32;
    let mut v27138: u32 = (v27137 as u64
        & 86 as u64 as u64) as u32;
    let mut v27139: u32 = ((v27137 as u64) << 1 as u64)
        as u32;
    let mut v27140: u32 = (v27139 as u64
        & 8 as u64 as u64) as u32;
    let mut v27141: u32 = v27135 as u32;
    let mut v27142: u32 = (v27141 as u64)
        .wrapping_add(4294957497 as u64 as u64) as u32;
    let mut v27143: u32 = (v27138 as u64)
        .wrapping_add(13 as u64 as u64) as u32;
    let mut v27144: u32 = (v27143 as u64).wrapping_sub(v27140 as u64)
        as u32;
    let mut v27145: u64 = v27142 as i32 as u64;
    let mut v27146: u32 = (v27144 as u64 >> 1 as u64)
        as u32;
    let mut v27147: u32 = (v27146 as u64
        ^ 41 as u64 as u64) as u32;
    let mut v27148: u32 = ((v27147 as u64) << 1 as u64)
        as u32;
    let mut v27149: u32 = (v27148 as u64
        & 96 as u64 as u64) as u32;
    let mut v27150: u32 = (v27147 as u64)
        .wrapping_add(139225136 as u64 as u64) as u32;
    let mut v27151: u32 = (v27150 as u64).wrapping_sub(v27149 as u64)
        as u32;
    let mut v27152: u32 = (v27151 as u64
        ^ 550006042 as u64 as u64) as u32;
    let mut v27153: u32 = ((v27152 as u64) << 1 as u64)
        as u32;
    let mut v27154: u32 = (v27153 as u64
        & 1073748688 as u64 as u64) as u32;
    let mut v27155: u32 = (v27152 as u64).wrapping_sub(v27154 as u64)
        as u32;
    let mut v27156: u32 = (v27155 as u64)
        .wrapping_add(822250856 as u64 as u64) as u32;
    let mut v27157: u32 = (v27156 as u64
        ^ 428247099 as u64 as u64) as u32;
    let mut v27158: u64 = profile_read((*s).ctx, (*s).v427, 4 as u64);
    let mut v27159: u32 = v27158 as u32;
    let mut v27160: u32 = (v27157 as u64 & v27159 as u64) as u32;
    let mut v27161: u32 = ((v27160 as u64) << 1 as u64)
        as u32;
    let mut v27162: u32 = (v27161 as u64
        & 206 as u64 as u64) as u32;
    let mut v27163: u32 = (v27160 as u64).wrapping_sub(v27162 as u64)
        as u32;
    let mut v27164: u8 = v27163 as u8;
    let mut v27165: u8 = (v27164 as u64)
        .wrapping_add(231 as u64 as u64) as u8;
    let mut v27166: u8 = (v27165 as u64
        ^ 231 as u64 as u64) as u8;
    let mut v27167: u64 = profile_read((*s).ctx, (*s).v681, 8 as u64);
    let mut v27168: u8 = v27167 as u8;
    let mut v27169: u8 = (v27168 as u64
        & 31 as u64 as u64) as u8;
    let mut v27170: u8 = (v27166 as u64 >> v27169 as i32)
        as u8;
    let mut v27171: u64 = v27145 << 3 as u64;
    let mut v27172: u64 = v27171.wrapping_add((*s).v84);
    let mut v27173: u64 = profile_read((*s).ctx, v27172, 8 as u64);
    let mut v27174: u8 = ((v27170 as u64) << 1 as u64)
        as u8;
    let mut v27175: u8 = v27156 as u8;
    let mut v27176: u8 = (v27175 as u64
        ^ 59 as u64 as u64) as u8;
    let mut v27177: u8 = (v27174 as u64
        & 20 as u64 as u64) as u8;
    let mut v27178: u64 = profile_read((*s).ctx, (*s).v527, 8 as u64);
    let mut v27179: u8 = v27178 as u8;
    let mut v27180: u8 = (v27179 as u64
        & 31 as u64 as u64) as u8;
    let mut v27181: u8 = ((v27176 as u64) << v27180 as i32)
        as u8;
    let mut v27182: u8 = ((v27181 as u64) << 1 as u64)
        as u8;
    let mut v27183: u8 = (v27182 as u64
        & 100 as u64 as u64) as u8;
    let mut v27184: u64 = v27173
        .wrapping_add(18446744072017982446 as u64 as u64);
    let mut v27185: u64 = profile_read((*s).ctx, v27184, 4 as u64);
    let mut v27186: u32 = v27185 as u32;
    let mut v27187: u32 = (v27186 as u64
        ^ 2885863653 as u64 as u64) as u32;
    let mut v27188: u64 = profile_read((*s).ctx, (*s).v822, 4 as u64);
    let mut v27189: u32 = v27188 as u32;
    let mut v27190: u32 = (v27187 as u64 & v27189 as u64) as u32;
    let mut v27191: u32 = ((v27190 as u64) << 1 as u64)
        as u32;
    let mut v27192: u32 = (v27191 as u64
        & 966343072 as u64 as u64) as u32;
    let mut v27193: u32 = (v27190 as u64)
        .wrapping_add(483171536 as u64 as u64) as u32;
    let mut v27194: u32 = (v27193 as u64).wrapping_sub(v27192 as u64)
        as u32;
    let mut v27195: u8 = (v27170 as u64)
        .wrapping_add(10 as u64 as u64) as u8;
    let mut v27196: u8 = (v27195 as u64).wrapping_sub(v27177 as u64)
        as u8;
    let mut v27197: u8 = (v27181 as u64)
        .wrapping_add(50 as u64 as u64) as u8;
    let mut v27198: u8 = (v27197 as u64).wrapping_sub(v27183 as u64)
        as u8;
    let mut v27199: u32 = (v27194 as u64 >> 1 as u64)
        as u32;
    let mut v27200: u8 = (v27198 as u64 ^ v27196 as u64) as u8;
    let mut v27201: u8 = (v27200 as u64 ^ (*s).v14089 as u64) as u8;
    let mut v27202: u8 = (v27201 as u64
        ^ 19 as u64 as u64) as u8;
    let mut v27203: u32 = v27202 as u32;
    let mut v27204: u64 = v27202 as u64;
    let mut v27205: u32 = (v27203 as u64
        ^ 4260888570 as u64 as u64) as u32;
    let mut v27206: u32 = ((v27203 as u64) << 1 as u64)
        as u32;
    let mut v27207: u32 = (v27206 as u64
        & 500 as u64 as u64) as u32;
    let mut v27208: u32 = (v27205 as u64)
        .wrapping_add(34078726 as u64 as u64) as u32;
    let mut v27209: u32 = (v27208 as u64).wrapping_add(v27207 as u64)
        as u32;
    let mut v27210: u64 = v27209 as u64;
    let mut v27211: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27212: u32 = (v27199 as u64 ^ v27186 as u64) as u32;
    let mut v27213: u32 = (v27212 as u64
        ^ 2724497037 as u64 as u64) as u32;
    let mut v27214: u64 = v27204 << 2 as u64;
    let mut v27215: u64 = v27214.wrapping_add(v27211);
    profile_write((*s).ctx, v27215, 4 as u64, v27210);
    let mut v27217: u64 = profile_read((*s).ctx, (*s).v466, 4 as u64);
    let mut v27218: u32 = v27217 as u32;
    let mut v27219: u32 = (v27213 as u64 & v27218 as u64) as u32;
    let mut v27220: u32 = ((v27219 as u64) << 1 as u64)
        as u32;
    let mut v27221: u32 = (v27220 as u64
        & 641651556 as u64 as u64) as u32;
    let mut v27222: u32 = (v27219 as u64)
        .wrapping_add(320825778 as u64 as u64) as u32;
    let mut v27223: u32 = (v27222 as u64).wrapping_sub(v27221 as u64)
        as u32;
    let mut v27224: u64 = profile_read((*s).ctx, (*s).v780, 4 as u64);
    let mut v27225: u32 = v27224 as u32;
    let mut v27226: u32 = (v27213 as u64 & v27225 as u64) as u32;
    let mut v27227: u32 = ((v27226 as u64) << 1 as u64)
        as u32;
    let mut v27228: u32 = (v27227 as u64
        & 504693462 as u64 as u64) as u32;
    let mut v27229: u32 = (v27226 as u64)
        .wrapping_add(252346731 as u64 as u64) as u32;
    let mut v27230: u32 = (v27229 as u64).wrapping_sub(v27228 as u64)
        as u32;
    let mut v27231: u32 = (v27223 as u64
        ^ 320825778 as u64 as u64) as u32;
    let mut v27232: u64 = profile_read((*s).ctx, (*s).v363, 8 as u64);
    let mut v27233: u32 = v27232 as u32;
    let mut v27234: u32 = (v27233 as u64
        & 31 as u64 as u64) as u32;
    let mut v27235: u32 = ((v27231 as u64) << v27234) as u32;
    let mut v27236: u32 = ((v27235 as u64) << 1 as u64)
        as u32;
    let mut v27237: u32 = (v27236 as u64
        & 1594688098 as u64 as u64) as u32;
    let mut v27238: u32 = (v27230 as u64
        ^ 252346731 as u64 as u64) as u32;
    let mut v27239: u32 = (v27235 as u64)
        .wrapping_add(797344049 as u64 as u64) as u32;
    let mut v27240: u32 = (v27239 as u64).wrapping_sub(v27237 as u64)
        as u32;
    let mut v27241: u64 = profile_read((*s).ctx, (*s).v1836, 4 as u64);
    let mut v27242: u32 = v27241 as u32;
    let mut v27243: u32 = (v27242 as u64
        & 31 as u64 as u64) as u32;
    let mut v27244: u32 = (v27238 as u64 >> v27243) as u32;
    let mut v27245: u32 = ((v27244 as u64) << 1 as u64)
        as u32;
    let mut v27246: u32 = (v27245 as u64
        & 1610327912 as u64 as u64) as u32;
    let mut v27247: u32 = (v27244 as u64)
        .wrapping_add(805163956 as u64 as u64) as u32;
    let mut v27248: u32 = (v27247 as u64).wrapping_sub(v27246 as u64)
        as u32;
    let mut v27249: u32 = (v27248 as u64
        ^ 805163956 as u64 as u64) as u32;
    let mut v27250: u32 = (v27240 as u64
        ^ 797344049 as u64 as u64) as u32;
    let mut v27251: u32 = (v27250 as u64 | v27249 as u64) as u32;
    let mut v27252: u32 = ((v27251 as u64) << 1 as u64)
        as u32;
    let mut v27253: u32 = (v27252 as u64
        & 3995413402 as u64 as u64) as u32;
    let mut v27254: u32 = (v27251 as u64)
        .wrapping_add(1997706701 as u64 as u64) as u32;
    let mut v27255: u32 = (v27254 as u64).wrapping_sub(v27253 as u64)
        as u32;
    let mut v27256: u64 = profile_read((*s).ctx, (*s).v674, 4 as u64);
    let mut v27257: u64 = v27256 ^ (*s).v14059;
    let mut v27258: u32 = v27257 as u32;
    let mut v27259: u64 = profile_read((*s).ctx, (*s).v51, 8 as u64);
    let mut v27260: u64 = v27214.wrapping_add(v27259);
    let mut v27261: u64 = profile_read((*s).ctx, v27260, 1 as u64);
    let mut v27262: u32 = (v27255 as u64 ^ v27258 as u64) as u32;
    let mut v27263: u32 = (v27262 as u64
        ^ 138583004 as u64 as u64) as u32;
    let mut v27264: u64 = v27263 as u64;
    let mut v27265: u64 = v27261 << 2 as u64;
    let mut v27266: u64 = v27265 & 1020 as u64 as u64;
    let mut v27267: u64 = v27266.wrapping_add(v27259);
    profile_write((*s).ctx, v27267, 4 as u64, v27264);
    let mut v27269: u64 = (*s)
        .v14058
        .wrapping_add(576 as u64 as u64);
    let mut v27270: u64 = profile_read((*s).ctx, v27269, 4 as u64);
    let mut v27271: u64 = v27270 ^ (*s).v14157;
    let mut v27272: u32 = v27271 as u32;
    let mut v27273: u32 = (v27272 as u64
        ^ 3328351725 as u64 as u64) as u32;
    let mut v27274: u64 = v27273 as u64;
    let mut v27275: u64 = v27135
        & 4294967295 as u64 as u64;
    profile_write((*s).ctx, (*s).v28, 8 as u64, v27275);
    let mut v27277: u64 = profile_read((*s).ctx, (*s).v53, 8 as u64);
    let mut v27278: u32 = (v27141 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v27279: u64 = v27214.wrapping_add(v27277);
    profile_write((*s).ctx, v27279, 4 as u64, v27274);
    let mut v27281: u64 = v27278 as i32 as u64;
    let mut v27282: u64 = v27281 << 2 as u64;
    let mut v27283: u64 = v27282.wrapping_add((*s).v61);
    let mut v27284: u64 = profile_read((*s).ctx, v27283, 4 as u64);
    let mut v27285: u64 = v27284
        & 4294967295 as u64 as u64;
    let mut v27286: u8 = ((v27285 == 0 as u64 as u64)
        as i32 as u8 as i32 & 1 as i32)
        as u8;
    if v27286 != 0 {
        return 107 as u32
    } else {
        (*s).v68 = 187514 as u64 as u64;
        return 2 as u32;
    };
}
