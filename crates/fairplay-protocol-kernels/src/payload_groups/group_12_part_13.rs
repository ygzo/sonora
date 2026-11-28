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
pub(crate) unsafe fn temari_payload_block_40cd43_chunk_13(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_40cd43_state,
) -> u32 {
    let mut v18760: u64 = (*s).v18759 << 2 as u64;
    let mut v18761: u64 = v18760
        .wrapping_add(15957344182423099900 as u64);
    let mut v18762: u64 = v18761.wrapping_add((*s).v18746);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18762);
    let mut v18764: u64 = temari_payload_read_sized::<4>(ctx, v18762);
    let mut v18765: u32 = v18764 as u32;
    let mut v18766: u64 = (*s).v18758
        ^ (1234056941934155905 as u64);
    let mut v18767: u32 = (*s).v18757 << 1 as u64;
    let mut v18768: u32 = v18767 & 252u32;
    let mut v18769: u64 = v18768 as u64;
    let mut v18770: u32 = ((*s).v18599 as u64
        >> 16 as u64) as u32;
    let mut v18771: u32 = v18770 & 255u32;
    let mut v18772: u32 = v18771 ^ 232u32;
    let mut v18773: u32 = v18772 << 1 as u64;
    let mut v18774: u32 = v18773 & 496u32;
    let mut v18775: u32 = v18772.wrapping_add(247619576u32);
    let mut v18776: u32 = v18775.wrapping_sub(v18774);
    let mut v18777: u32 = v18776 ^ 107027962u32;
    let mut v18778: u32 = v18777 << 1 as u64;
    let mut v18779: u32 = v18778 & 16922294u32;
    let mut v18780: u32 = v18777.wrapping_add(1909529435u32);
    let mut v18781: u32 = v18780.wrapping_sub(v18779);
    let mut v18782: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18765 as u64
    } else {
        (v18765 as u64)
            << (8 as u64 & 31 as u64)
            | v18765 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18783: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3669);
    let mut v18784: u32 = v18783 as u32;
    let mut v18785: u32 = v18782 ^ v18784;
    let mut v18786: u32 = v18781 ^ 2037537138u32;
    let mut v18787: u64 = v18786 as u64;
    let mut v18788: u64 = v18766.wrapping_add(v18787);
    let mut v18789: u64 = v18788.wrapping_sub(v18769);
    let mut v18790: u64 = v18789 << 2 as u64;
    let mut v18791: u64 = v18790
        .wrapping_add(13510516305972927996 as u64);
    let mut v18792: u64 = v18791.wrapping_add(v18762);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18792);
    let mut v18794: u64 = temari_payload_read_sized::<4>(ctx, v18792);
    let mut v18795: u32 = v18794 as u32;
    let mut v18796: u32 = v18785 ^ v18795;
    let mut v18797: u64 = temari_payload_read_sized::<8>(ctx, (*s).v146);
    let mut v18798: u32 = v18797 as u32;
    let mut v18799: u32 = v18798 ^ 178u32;
    let mut v18800: u32 = v18799 << 1 as u64;
    let mut v18801: u32 = v18800 & 4294967194u32;
    let mut v18802: u32 = v18799.wrapping_add(665686989u32);
    let mut v18803: u32 = v18802.wrapping_sub(v18801);
    let mut v18804: u32 = v18803 ^ 112185837u32;
    let mut v18805: u32 = v18804 << 1 as u64;
    let mut v18806: u32 = v18805 & 33600868u32;
    let mut v18807: u32 = v18804.wrapping_add(100203186u32);
    let mut v18808: u32 = v18807.wrapping_sub(v18806);
    let mut v18809: u64 = v18787
        ^ (594899032008131586 as u64);
    let mut v18810: u32 = v18786 << 1 as u64;
    let mut v18811: u32 = v18810 & 266139642u32;
    let mut v18812: u64 = v18811 as u64;
    let mut v18813: u64 = v18809.wrapping_sub(v18812);
    let mut v18814: u32 = v18808 ^ 620410931u32;
    let mut v18815: u64 = v18814 as u64;
    let mut v18816: u64 = v18813.wrapping_add(v18815);
    let mut v18817: u64 = v18816 << 2 as u64;
    let mut v18818: u64 = v18792
        .wrapping_add(16067147945677025272 as u64);
    let mut v18819: u64 = v18818.wrapping_add(v18817);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18819);
    let mut v18821: u64 = temari_payload_read_sized::<4>(ctx, v18819);
    let mut v18822: u32 = v18821 as u32;
    let mut v18823: u32 = (*s).v18640 ^ 16u32;
    let mut v18824: u32 = (*s).v18536 << 1 as u64;
    let mut v18825: u32 = v18824 & 154u32;
    let mut v18826: u32 = v18823.wrapping_sub(v18825);
    let mut v18827: u32 = v18826.wrapping_add(157773u32);
    let mut v18828: u32 = v18827 ^ 43083u32;
    let mut v18829: u32 = v18828 << 1 as u64;
    let mut v18830: u32 = v18829 & 99008u32;
    let mut v18831: u32 = v18828.wrapping_add(2102976864u32);
    let mut v18832: u32 = v18831.wrapping_sub(v18830);
    let mut v18833: u64 = v18815
        ^ (101211867879932234 as u64);
    let mut v18834: u64 = v18815 << 1 as u64;
    let mut v18835: u64 = v18834
        & (5635898730 as u64);
    let mut v18836: u32 = v18832 ^ 2103058736u32;
    let mut v18837: u64 = v18836 as u64;
    let mut v18838: u64 = v18833.wrapping_add(v18837);
    let mut v18839: u64 = v18838.wrapping_sub(v18835);
    let mut v18840: u64 = v18839 << 2 as u64;
    let mut v18841: u64 = v18837
        ^ (879628663169294 as u64);
    let mut v18842: u32 = v18836 << 1 as u64;
    let mut v18843: u32 = v18842 & 67026402u32;
    let mut v18844: u64 = v18843 as u64;
    let mut v18845: u64 = v18841.wrapping_sub(v18844);
    let mut v18846: u32 = ((*s).v18599 as u64
        >> 24 as u64) as u32;
    let mut v18847: u64 = v18819
        .wrapping_add(18041896602189822680 as u64);
    let mut v18848: u64 = v18847.wrapping_add(v18840);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18848);
    let mut v18850: u32 = v18846 ^ 104u32;
    let mut v18851: u64 = v18850 as u64;
    let mut v18852: u64 = v18845.wrapping_add(v18851);
    let mut v18853: u64 = v18852 << 2 as u64;
    let mut v18854: u64 = v18853
        .wrapping_add(18443225559056874440 as u64);
    let mut v18855: u64 = v18854.wrapping_add(v18848);
    let mut v18856: u64 = temari_payload_read_sized::<4>(ctx, v18848);
    let mut v18857: u64 = v18856
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v146, v18857);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18855);
    let mut v18860: u64 = temari_payload_read_sized::<4>(ctx, v18855);
    let mut v18861: u32 = v18860 as u32;
    let mut v18862: u64 = v18851
        ^ (4040362185524811785 as u64);
    let mut v18863: u32 = v18850 << 1 as u64;
    let mut v18864: u32 = v18863 & 492u32;
    let mut v18865: u64 = v18864 as u64;
    let mut v18866: u64 = v18862.wrapping_sub(v18865);
    let mut v18867: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3450);
    let mut v18868: u32 = v18867 as u32;
    let mut v18869: u32 = (v18868 as u64 >> 16 as u64)
        as u32;
    let mut v18870: u32 = v18869 & 255u32;
    let mut v18871: u32 = v18870 ^ 210u32;
    let mut v18872: u32 = v18871 << 1 as u64;
    let mut v18873: u32 = v18872 & 40u32;
    let mut v18874: u32 = v18871.wrapping_add(1661003028u32);
    let mut v18875: u32 = v18874.wrapping_sub(v18873);
    let mut v18876: u32 = v18875 ^ 824743006u32;
    let mut v18877: u32 = v18876 << 1 as u64;
    let mut v18878: u32 = v18877 & 68168902u32;
    let mut v18879: u32 = v18876.wrapping_add(47978083u32);
    let mut v18880: u32 = v18879.wrapping_sub(v18878);
    let mut v18881: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18861 as u64
    } else {
        (v18861 as u64)
            << (8 as u64 & 31 as u64)
            | v18861 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18882: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3677);
    let mut v18883: u32 = v18882 as u32;
    let mut v18884: u32 = v18881 ^ v18883;
    let mut v18885: u32 = v18880 ^ 1358194503u32;
    let mut v18886: u64 = v18885 as u64;
    let mut v18887: u64 = v18866.wrapping_add(v18886);
    let mut v18888: u64 = v18887 << 2 as u64;
    let mut v18889: u64 = v18855
        .wrapping_add(2285295331610304476 as u64);
    let mut v18890: u64 = v18889.wrapping_add(v18888);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18890);
    let mut v18892: u64 = temari_payload_read_sized::<4>(ctx, v18890);
    let mut v18893: u32 = v18892 as u32;
    let mut v18894: u32 = v18884 ^ v18893;
    let mut v18895: u32 = (*s).v18597 & 255u32;
    let mut v18896: u32 = v18895 ^ 201u32;
    let mut v18897: u32 = (*s).v18597 << 1 as u64;
    let mut v18898: u32 = v18897 & 96u32;
    let mut v18899: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3522);
    let mut v18900: u32 = v18899 as u32;
    let mut v18901: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18900 as u64
    } else {
        (v18900 as u64)
            << (24 as u64 & 31 as u64)
            | v18900 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18902: u64 = temari_payload_read_sized::<4>(ctx, (*s).v101);
    let mut v18903: u32 = v18902 as u32;
    let mut v18904: u32 = v18901 ^ v18903;
    let mut v18905: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        (*s).v18726 as u64
    } else {
        ((*s).v18726 as u64)
            << (24 as u64 & 31 as u64)
            | (*s).v18726 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18906: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18822 as u64
    } else {
        (v18822 as u64)
            << (24 as u64 & 31 as u64)
            | v18822 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18907: u32 = (*s).v18700 ^ v18905;
    let mut v18908: u32 = v18796 ^ v18906;
    let mut v18909: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3466);
    let mut v18910: u32 = v18909 as u32;
    let mut v18911: u32 = v18910 ^ 59u32;
    let mut v18912: u32 = v18911 << 1 as u64;
    let mut v18913: u32 = v18912 & 224u32;
    let mut v18914: u32 = v18911.wrapping_add(999187312u32);
    let mut v18915: u32 = v18914.wrapping_sub(v18913);
    let mut v18916: u32 = v18915 ^ 2404212337u32;
    let mut v18917: u32 = v18916 << 1 as u64;
    let mut v18918: u32 = v18917 & 1225028680u32;
    let mut v18919: u32 = v18916.wrapping_add(4021451300u32);
    let mut v18920: u32 = v18919.wrapping_sub(v18918);
    let mut v18921: u64 = v18886
        ^ (108298736968968505 as u64);
    let mut v18922: u32 = v18885 << 1 as u64;
    let mut v18923: u32 = v18922 & 984526220u32;
    let mut v18924: u64 = v18923 as u64;
    let mut v18925: u64 = v18921.wrapping_sub(v18924);
    let mut v18926: u32 = v18920 ^ 1534150400u32;
    let mut v18927: u64 = v18926 as u64;
    let mut v18928: u64 = v18925.wrapping_add(v18927);
    let mut v18929: u64 = v18928 << 2 as u64;
    let mut v18930: u64 = v18890
        .wrapping_add(18013549125833677596 as u64);
    let mut v18931: u64 = v18930.wrapping_add(v18929);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18931);
    let mut v18933: u64 = temari_payload_read_sized::<4>(ctx, v18931);
    let mut v18934: u32 = v18933 as u32;
    let mut v18935: u64 = v18927
        ^ (82217081554796576 as u64);
    let mut v18936: u64 = v18927 << 1 as u64;
    let mut v18937: u64 = v18936
        & (8437497790 as u64);
    let mut v18938: u32 = v18896.wrapping_sub(v18898);
    let mut v18939: u32 = v18938.wrapping_add(1293443120u32);
    let mut v18940: u32 = v18939 ^ 74985522u32;
    let mut v18941: u32 = v18940 << 1 as u64;
    let mut v18942: u32 = v18941 & 272660906u32;
    let mut v18943: u32 = v18940.wrapping_add(1042431189u32);
    let mut v18944: u32 = v18943.wrapping_sub(v18942);
    let mut v18945: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18934 as u64
    } else {
        (v18934 as u64)
            << (24 as u64 & 31 as u64)
            | v18934 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18946: u32 = v18894 ^ v18945;
    let mut v18947: u64 = temari_payload_read_sized::<4>(ctx, (*s).v161);
    let mut v18948: u32 = v18947 as u32;
    let mut v18949: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18948 as u64
    } else {
        (v18948 as u64)
            << (16 as u64 & 31 as u64)
            | v18948 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18950: u32 = v18907 ^ v18949;
    let mut v18951: u64 = v18950 as u64;
    let mut v18952: u32 = v18944 ^ 2000841973u32;
    let mut v18953: u64 = v18952 as u64;
    let mut v18954: u64 = v18935.wrapping_add(v18953);
    let mut v18955: u64 = v18954.wrapping_sub(v18937);
    let mut v18956: u64 = v18955 << 2 as u64;
    let mut v18957: u64 = v18931
        .wrapping_add(18117875747490365312 as u64);
    let mut v18958: u64 = v18957.wrapping_add(v18956);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18958);
    let mut v18960: u32 = v18950 & 255u32;
    let mut v18961: u64 = v18960 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3450, v18961);
    temari_payload_write_sized::<4>(ctx, (*s).v3522, v18951);
    let mut v18964: u32 = (v18950 as u64 >> 8 as u64)
        as u32;
    let mut v18965: u32 = v18964 & 255u32;
    let mut v18966: u64 = v18965 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3466, v18966);
    let mut v18968: u64 = temari_payload_read_sized::<4>(ctx, v18958);
    let mut v18969: u32 = v18968 as u32;
    let mut v18970: u64 = v18953
        ^ (316393276791850816 as u64);
    let mut v18971: u64 = v18953 << 1 as u64;
    let mut v18972: u64 = v18971
        & (1862267262 as u64);
    let mut v18973: u64 = v18970.wrapping_sub(v18972);
    let mut v18974: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3803);
    let mut v18975: u32 = v18974 as u32;
    let mut v18976: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18975 as u64
    } else {
        (v18975 as u64)
            << (16 as u64 & 31 as u64)
            | v18975 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18977: u32 = v18904 ^ v18976;
    let mut v18978: u64 = v18977 as u64;
    let mut v18979: u64 = temari_payload_read_sized::<4>(ctx, (*s).v146);
    let mut v18980: u32 = v18979 as u32;
    let mut v18981: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18980 as u64
    } else {
        (v18980 as u64)
            << (16 as u64 & 31 as u64)
            | v18980 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18982: u32 = v18908 ^ v18981;
    let mut v18983: u64 = v18982 as u64;
    let mut v18984: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18969 as u64
    } else {
        (v18969 as u64)
            << (16 as u64 & 31 as u64)
            | v18969 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18985: u32 = v18946 ^ v18984;
    temari_payload_write_sized::<8>(ctx, (*s).v3803, v18978);
    let mut v18987: u32 = (v18977 as u64 >> 24 as u64)
        as u32;
    let mut v18988: u32 = v18987 ^ 102u32;
    let mut v18989: u64 = v18988 as u64;
    let mut v18990: u64 = v18973.wrapping_add(v18989);
    let mut v18991: u64 = v18990 << 2 as u64;
    let mut v18992: u64 = v18958
        .wrapping_add(17181170966542148352 as u64);
    let mut v18993: u64 = v18992.wrapping_add(v18991);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v18993);
    let mut v18995: u64 = temari_payload_read_sized::<4>(ctx, v18993);
    let mut v18996: u64 = v18989
        ^ (776896806020976900 as u64);
    let mut v18997: u32 = v18988 << 1 as u64;
    let mut v18998: u32 = v18997 & 502u32;
    let mut v18999: u64 = v18998 as u64;
    let mut v19000: u64 = v18996.wrapping_sub(v18999);
    let mut v19001: u32 = (v18950 as u64 >> 16 as u64)
        as u32;
    let mut v19002: u32 = v19001 & 255u32;
    let mut v19003: u32 = v19002 ^ 95u32;
    let mut v19004: u32 = v19003 << 1 as u64;
    let mut v19005: u32 = v19004 & 114u32;
    let mut v19006: u32 = v19003.wrapping_add(4076206393u32);
    let mut v19007: u32 = v19006.wrapping_sub(v19005);
    let mut v19008: u32 = v19007 ^ 1994308377u32;
    let mut v19009: u32 = v19008 << 1 as u64;
    let mut v19010: u32 = v19009 & 134611690u32;
    let mut v19011: u32 = v19008.wrapping_add(2760049013u32);
    let mut v19012: u32 = v19011.wrapping_sub(v19010);
    let mut v19013: u32 = v19012 ^ 547898228u32;
    let mut v19014: u64 = v19013 as u64;
    let mut v19015: u64 = v19000.wrapping_add(v19014);
    let mut v19016: u64 = v19015 << 2 as u64;
    let mut v19017: u64 = v18993
        .wrapping_add(15339156849625644016 as u64);
    let mut v19018: u64 = v19017.wrapping_add(v19016);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19018);
    let mut v19020: u64 = temari_payload_read_sized::<4>(ctx, v19018);
    let mut v19021: u32 = (v18982 as u64 >> 8 as u64)
        as u32;
    let mut v19022: u32 = v19021 & 255u32;
    let mut v19023: u32 = v19022 ^ 253u32;
    let mut v19024: u32 = v19023 << 1 as u64;
    let mut v19025: u32 = v19024 & 132u32;
    let mut v19026: u32 = v19023.wrapping_add(1318849858u32);
    let mut v19027: u32 = v19026.wrapping_sub(v19025);
    let mut v19028: u32 = v19027 ^ 230507896u32;
    let mut v19029: u32 = v19028 << 1 as u64;
    let mut v19030: u32 = v19029 & 67242788u32;
    let mut v19031: u32 = v19028.wrapping_add(708945298u32);
    let mut v19032: u32 = v19031.wrapping_sub(v19030);
    let mut v19033: u64 = v19014
        ^ (126250368534479136 as u64);
    let mut v19034: u32 = v19013 << 1 as u64;
    let mut v19035: u32 = v19034 & 1568341438u32;
    let mut v19036: u64 = v19035 as u64;
    let mut v19037: u64 = v19033.wrapping_sub(v19036);
    temari_payload_write_sized::<4>(ctx, (*s).v146, v18983);
    let mut v19039: u32 = (v18982 as u64 >> 16 as u64)
        as u32;
    let mut v19040: u64 = v19039 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v161, v19040);
    let mut v19042: u32 = (v18977 as u64 >> 16 as u64)
        as u32;
    let mut v19043: u64 = v19042 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v280, v19043);
    let mut v19045: u32 = (v18985 as u64 >> 16 as u64)
        as u32;
    let mut v19046: u64 = v19045 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v111, v19046);
    let mut v19048: u32 = (v18985 as u64 >> 24 as u64)
        as u32;
    let mut v19049: u64 = v19048 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v245, v19049);
    let mut v19051: u32 = v19032 ^ 1767959827u32;
    let mut v19052: u64 = v19051 as u64;
    let mut v19053: u64 = v19037.wrapping_add(v19052);
    let mut v19054: u64 = v19053 << 2 as u64;
    let mut v19055: u64 = v19018
        .wrapping_add(17941742599571635072 as u64);
    let mut v19056: u64 = v19055.wrapping_add(v19054);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19056);
    let mut v19058: u64 = temari_payload_read_sized::<4>(ctx, v19056);
    let mut v19059: u32 = v18995 as u32;
    let mut v19060: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19059 as u64
    } else {
        (v19059 as u64)
            << (8 as u64 & 31 as u64)
            | v19059 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19061: u32 = v19060 ^ 4151184725u32;
    let mut v19062: u32 = v19061 & 1970129990u32;
    let mut v19063: u32 = v19061 & 2391946169u32;
    let mut v19064: u32 = v19061 << 1 as u64;
    let mut v19065: u32 = v19064 & 402915856u32;
    let mut v19066: u32 = v19063.wrapping_add(2354023688u32);
    let mut v19067: u32 = v19066.wrapping_sub(v19065);
    let mut v19068: u32 = v19062 ^ v19067;
    let mut v19069: u32 = v19068 ^ 172854297u32;
    let mut v19070: u32 = v19069.wrapping_add(161621795u32);
    let mut v19071: u32 = v19069 << 1 as u64;
    let mut v19072: u32 = v19071 & 323243590u32;
    let mut v19073: u32 = v19070.wrapping_sub(v19072);
    let mut v19074: u32 = v19058 as u32;
    let mut v19075: u32 = v19060 & 67108864u32;
    let mut v19076: u32 = v19075 << 1 as u64;
    let mut v19077: u32 = v19075 ^ 1866203122u32;
    let mut v19078: u32 = v19076.wrapping_add(v19077);
    let mut v19079: u32 = v19078.wrapping_add(3002533984u32);
    let mut v19080: u32 = v19078.wrapping_add(2428764174u32);
    let mut v19081: u32 = v19020 as u32;
    let mut v19082: u32 = v19080 & v19081;
    let mut v19083: u32 = v19082 << 1 as u64;
    let mut v19084: u32 = v19083 & 1342177280u32;
    let mut v19085: u8 = ((v19082 == v19084) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v19086: u32 = (v18982 as u64 >> 24 as u64)
        as u32;
    let mut v19087: u32 = (v18950 as u64 >> 24 as u64)
        as u32;
    let mut v19088: u32 = 2439972932u32.wrapping_sub(v19078);
    let mut v19089: u32 = if v19085 as i32 != 0 {
        v19079
    } else {
        v19088
    };
    let mut v19090: u32 = v19089.wrapping_add(v19081);
    let mut v19091: u32 = v19090 << 1 as u64;
    let mut v19092: u32 = v19091.wrapping_add(463073116u32);
    let mut v19093: u32 = v19092 & 319539088u32;
    let mut v19094: u64 = v19052
        ^ (94575695264489984 as u64);
    let mut v19095: u64 = v19052 << 1 as u64;
    let mut v19096: u64 = v19095
        & (4273978366 as u64);
    let mut v19097: u32 = v18985 & 255u32;
    let mut v19098: u32 = v19097 ^ 183u32;
    let mut v19099: u32 = v19098 << 1 as u64;
    let mut v19100: u32 = v19099 & 170u32;
    let mut v19101: u32 = v19098.wrapping_add(781583445u32);
    let mut v19102: u32 = v19101.wrapping_sub(v19100);
    let mut v19103: u32 = v19102 ^ 243504341u32;
    let mut v19104: u32 = v19103 << 1 as u64;
    let mut v19105: u32 = v19104 & 205036u32;
    let mut v19106: u32 = v19103.wrapping_add(1256837238u32);
    let mut v19107: u32 = v19106.wrapping_sub(v19105);
    let mut v19108: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19074 as u64
    } else {
        (v19074 as u64)
            << (24 as u64 & 31 as u64)
            | v19074 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19109: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3685);
    let mut v19110: u32 = v19109 as u32;
    let mut v19111: u32 = v19090.wrapping_add(3880967030u32);
    let mut v19112: u32 = v19111.wrapping_sub(v19093);
    let mut v19113: u32 = v19107 ^ 1794916370u32;
    let mut v19114: u64 = v19113 as u64;
    let mut v19115: u64 = v19094.wrapping_add(v19114);
    let mut v19116: u64 = v19115.wrapping_sub(v19096);
    let mut v19117: u64 = v19116 << 2 as u64;
    let mut v19118: u64 = v19056
        .wrapping_add(18068441292651591680 as u64);
    let mut v19119: u64 = v19118.wrapping_add(v19117);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19119);
    let mut v19121: u64 = temari_payload_read_sized::<4>(ctx, v19119);
    let mut v19122: u32 = v19121 as u32;
    let mut v19123: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19122 as u64
    } else {
        (v19122 as u64)
            << (16 as u64 & 31 as u64)
            | v19122 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19124: u64 = temari_payload_read_sized::<8>(ctx, (*s).v364);
    let mut v19125: u64 = temari_payload_read_sized::<4>(ctx, (*s).v294);
    let mut v19126: u64 = v19125
        .wrapping_mul(10 as u64);
    let mut v19127: u64 = v19126 & (16 as u64);
    let mut v19128: u32 = v19073 ^ v19110;
    let mut v19129: u32 = v19128 ^ v19108;
    let mut v19130: u32 = v19129 ^ v19123;
    let mut v19131: u32 = v19130 ^ v19112;
    let mut v19132: u64 = v19131 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v101, v19132);
    let mut v19134: u32 = v19131 ^ 1955763245u32;
    let mut v19135: u64 = v19134 as u64;
    let mut v19136: u64 = v19124
        .wrapping_add(31 as u64);
    let mut v19137: u64 = v19136.wrapping_sub(v19127);
    let mut v19138: u64 = v19137 & (24 as u64);
    let mut v19139: u64 = v19138 ^ (8 as u64);
    let mut v19140: u64 = v19135 >> v19139;
    let mut v19141: u32 = (v18985 as u64 >> 8 as u64)
        as u32;
    let mut v19142: u32 = v19141 & 255u32;
    let mut v19143: u32 = v19142 ^ 72u32;
    let mut v19144: u32 = (v18985 as u64 >> 7 as u64)
        as u32;
    let mut v19145: u32 = v19144 & 260u32;
    let mut v19146: u64 = v19114
        ^ (2019665772393934004 as u64);
    let mut v19147: u32 = v19113 << 1 as u64;
    let mut v19148: u32 = v19147 & 2128848534u32;
    let mut v19149: u64 = v19148 as u64;
    let mut v19150: u32 = v19087 ^ 29u32;
    let mut v19151: u64 = v19150 as u64;
    let mut v19152: u64 = v19146.wrapping_add(v19151);
    let mut v19153: u64 = v19152.wrapping_sub(v19149);
    let mut v19154: u64 = v19153 << 2 as u64;
    let mut v19155: u64 = v19154
        .wrapping_add(10368080984133815600 as u64);
    let mut v19156: u64 = v19155.wrapping_add(v19119);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19156);
    let mut v19158: u64 = temari_payload_read_sized::<4>(ctx, v19156);
    let mut v19159: u32 = v19158 as u32;
    let mut v19160: u64 = v19151
        ^ (4036353366003024528 as u64);
    let mut v19161: u32 = v19150 << 1 as u64;
    let mut v19162: u32 = v19161 & 222u32;
    let mut v19163: u64 = v19162 as u64;
    let mut v19164: u64 = v19160.wrapping_sub(v19163);
    let mut v19165: u64 = temari_payload_read_sized::<1>(ctx, (*s).v161);
    let mut v19166: u32 = v19165 as u32;
    let mut v19167: u32 = v19166 & 255u32;
    let mut v19168: u32 = v19167 ^ 239u32;
    let mut v19169: u64 = temari_payload_read_sized::<4>(ctx, (*s).v146);
    let mut v19170: u32 = v19169 as u32;
    let mut v19171: u32 = (v19170 as u64 >> 15 as u64)
        as u32;
    let mut v19172: u32 = v19171 & 32u32;
    let mut v19173: u32 = v19168.wrapping_sub(v19172);
    let mut v19174: u32 = v19173.wrapping_add(241317392u32);
    let mut v19175: u32 = v19174 ^ 341996568u32;
    let mut v19176: u32 = v19173 << 1 as u64;
    let mut v19177: u32 = v19176.wrapping_add(482634784u32);
    let mut v19178: u32 = v19177 & 268435660u32;
    let mut v19179: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19159 as u64
    } else {
        (v19159 as u64)
            << (8 as u64 & 31 as u64)
            | v19159 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19180: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3693);
    let mut v19181: u32 = v19180 as u32;
    let mut v19182: u32 = v19179 ^ v19181;
    let mut v19183: u32 = v19175.wrapping_add(1293136998u32);
    let mut v19184: u32 = v19183.wrapping_sub(v19178);
    let mut v19185: u32 = v19184 ^ 1460926132u32;
    let mut v19186: u64 = v19185 as u64;
    let mut v19187: u64 = v19164.wrapping_add(v19186);
    let mut v19188: u64 = v19187 << 2 as u64;
    let mut v19189: u64 = v19156
        .wrapping_add(2301330609697453504 as u64);
    let mut v19190: u64 = v19189.wrapping_add(v19188);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19190);
    let mut v19192: u64 = temari_payload_read_sized::<4>(ctx, v19190);
    let mut v19193: u32 = v19192 as u32;
    let mut v19194: u32 = v19182 ^ v19193;
    let mut v19195: u32 = v19143.wrapping_sub(v19145);
    let mut v19196: u32 = v19195.wrapping_add(777130626u32);
    let mut v19197: u32 = v19196 ^ 475665026u32;
    let mut v19198: u32 = v19197 << 1 as u64;
    let mut v19199: u32 = v19198 & 605028618u32;
    let mut v19200: u32 = v19197.wrapping_add(530074757u32);
    let mut v19201: u32 = v19200.wrapping_sub(v19199);
    let mut v19202: u64 = v19186
        ^ (2357374992269355 as u64);
    let mut v19203: u64 = v19186 << 1 as u64;
    let mut v19204: u64 = v19203
        & (972521384 as u64);
    let mut v19205: u32 = v19201 ^ 764431421u32;
    let mut v19206: u64 = v19205 as u64;
    let mut v19207: u64 = v19202.wrapping_add(v19206);
    let mut v19208: u64 = v19207.wrapping_sub(v19204);
    let mut v19209: u64 = v19208 << 2 as u64;
    let mut v19210: u64 = v19190
        .wrapping_add(18437314573740474196 as u64);
    let mut v19211: u64 = v19210.wrapping_add(v19209);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19211);
    let mut v19213: u64 = temari_payload_read_sized::<4>(ctx, v19211);
    let mut v19214: u32 = v19213 as u32;
    let mut v19215: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3803);
    let mut v19216: u32 = v19215 as u32;
    let mut v19217: u32 = v19216 & 255u32;
    let mut v19218: u32 = v19217 ^ 1u32;
    let mut v19219: u32 = v19216 << 1 as u64;
    let mut v19220: u32 = v19219 & 332u32;
    let mut v19221: u32 = v19218.wrapping_sub(v19220);
    let mut v19222: u32 = v19221.wrapping_add(440871078u32);
    let mut v19223: u32 = v19222 ^ 207042692u32;
    let mut v19224: u32 = v19223 << 1 as u64;
    let mut v19225: u32 = v19224 & 134222002u32;
    let mut v19226: u32 = v19223.wrapping_add(202008665u32);
    let mut v19227: u32 = v19226.wrapping_sub(v19225);
    let mut v19228: u64 = v19206
        ^ (725260410340770868 as u64);
    let mut v19229: u64 = v19206 << 1 as u64;
    let mut v19230: u64 = v19229
        & (2952263574 as u64);
    let mut v19231: u64 = v19228.wrapping_sub(v19230);
    let mut v19232: u32 = v19227 ^ 437942277u32;
    let mut v19233: u64 = v19232 as u64;
    let mut v19234: u64 = v19231.wrapping_add(v19233);
    let mut v19235: u64 = v19234 << 2 as u64;
    let mut v19236: u64 = v19233
        ^ (5279859173491332 as u64);
    let mut v19237: u64 = v19233 << 1 as u64;
    let mut v19238: u64 = v19237
        & (4211079926 as u64);
    let mut v19239: u64 = v19211
        .wrapping_add(15545702432346468144 as u64);
    let mut v19240: u64 = v19239.wrapping_add(v19235);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19240);
    let mut v19242: u32 = v19086 ^ 5u32;
    let mut v19243: u64 = v19242 as u64;
    let mut v19244: u64 = v19236.wrapping_add(v19243);
    let mut v19245: u64 = v19244.wrapping_sub(v19238);
    let mut v19246: u64 = v19245 << 2 as u64;
    let mut v19247: u64 = v19240
        .wrapping_add(18425624637015586288 as u64);
    let mut v19248: u64 = v19247.wrapping_add(v19246);
    let mut v19249: u64 = temari_payload_read_sized::<4>(ctx, v19240);
    let mut v19250: u64 = v19249
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v161, v19250);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19248);
    let mut v19253: u64 = temari_payload_read_sized::<4>(ctx, v19248);
    let mut v19254: u32 = v19253 as u32;
    let mut v19255: u64 = v19243
        ^ (103587491737829377 as u64);
    let mut v19256: u32 = v19242 << 1 as u64;
    let mut v19257: u32 = v19256 & 508u32;
    let mut v19258: u64 = v19257 as u64;
    let mut v19259: u64 = v19255.wrapping_sub(v19258);
    let mut v19260: u64 = temari_payload_read_sized::<1>(ctx, (*s).v111);
    let mut v19261: u32 = v19260 as u32;
    let mut v19262: u32 = v19261 & 255u32;
    let mut v19263: u32 = v19262 ^ 85u32;
    let mut v19264: u32 = v19263 << 1 as u64;
    let mut v19265: u32 = v19264 & 230u32;
    let mut v19266: u32 = v19263.wrapping_add(24907635u32);
    let mut v19267: u32 = v19266.wrapping_sub(v19265);
    let mut v19268: u32 = v19267 ^ 12452723u32;
    let mut v19269: u32 = v19268 << 1 as u64;
    let mut v19270: u32 = v19269 & 50857112u32;
    let mut v19271: u32 = v19268.wrapping_add(498336332u32);
    let mut v19272: u32 = v19271.wrapping_sub(v19270);
    let mut v19273: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19254 as u64
    } else {
        (v19254 as u64)
            << (8 as u64 & 31 as u64)
            | v19254 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19274: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3709);
    let mut v19275: u32 = v19274 as u32;
    let mut v19276: u32 = v19273 ^ v19275;
    let mut v19277: u32 = v19272 ^ 477499071u32;
    let mut v19278: u64 = v19277 as u64;
    let mut v19279: u64 = v19259.wrapping_add(v19278);
    let mut v19280: u64 = v19279 << 2 as u64;
    let mut v19281: u64 = v19248
        .wrapping_add(18032394106758234108 as u64);
    let mut v19282: u64 = v19281.wrapping_add(v19280);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19282);
    let mut v19284: u64 = temari_payload_read_sized::<4>(ctx, v19282);
    let mut v19285: u32 = v19284 as u32;
    let mut v19286: u32 = v19276 ^ v19285;
    let mut v19287: u32 = (v19216 as u64 >> 8 as u64)
        as u32;
    let mut v19288: u32 = v19287 & 255u32;
    let mut v19289: u32 = (v19216 as u64 >> 7 as u64)
        as u32;
    let mut v19290: u32 = v19289 | 4294967201u32;
    let mut v19291: u32 = v19290.wrapping_sub(v19288);
    let mut v19292: u32 = v19291.wrapping_add(3928690991u32);
    let mut v19293: u32 = v19292 ^ 1778601131u32;
    let mut v19294: u32 = v19293 << 1 as u64;
    let mut v19295: u32 = v19294 & 1094328u32;
    let mut v19296: u32 = v19293.wrapping_add(1649301852u32);
    let mut v19297: u32 = v19296.wrapping_sub(v19295);
    let mut v19298: u64 = v19278
        ^ (3674937747086688392 as u64);
    let mut v19299: u64 = v19278 << 1 as u64;
    let mut v19300: u64 = v19299
        & (3933372142 as u64);
    let mut v19301: u32 = v19297 ^ 3798336852u32;
    let mut v19302: u64 = v19301 as u64;
    let mut v19303: u64 = v19298.wrapping_add(v19302);
    let mut v19304: u64 = v19303.wrapping_sub(v19300);
    let mut v19305: u64 = v19304 << 2 as u64;
    let mut v19306: u64 = v19282
        .wrapping_add(3746993085362798048 as u64);
    let mut v19307: u64 = v19306.wrapping_add(v19305);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19307);
    let mut v19309: u64 = temari_payload_read_sized::<4>(ctx, v19307);
    let mut v19310: u64 = v19309
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v111, v19310);
    let mut v19312: u64 = v19302
        ^ (18020515080962128 as u64);
    let mut v19313: u64 = v19302 << 1 as u64;
    let mut v19314: u64 = v19313
        & (1071382366 as u64);
    let mut v19315: u64 = v19312.wrapping_sub(v19314);
    let mut v19316: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3522);
    let mut v19317: u64 = v19316 << 1 as u64;
    let mut v19318: u64 = v19317 & (180 as u64);
    let mut v19319: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3450);
    let mut v19320: u64 = v19319
        .wrapping_add(4058039386 as u64);
    let mut v19321: u64 = v19320.wrapping_sub(v19318);
    let mut v19322: u64 = v19321
        & (4294967295 as u64);
    let mut v19323: u64 = v19322
        ^ (300182938 as u64);
    let mut v19324: u64 = v19323 << 1 as u64;
    let mut v19325: u64 = v19324
        & (2148080576 as u64);
    let mut v19326: u64 = v19323
        .wrapping_add(3524124128 as u64);
    let mut v19327: u64 = v19326.wrapping_sub(v19325);
    let mut v19328: u64 = v19140 << 1 as u64;
    let mut v19329: u64 = v19328
        & (2525956022 as u64);
    let mut v19330: u64 = v19140
        .wrapping_add(1262978011 as u64);
    let mut v19331: u64 = v19330.wrapping_sub(v19329);
    let mut v19332: u32 = v19170 & 255u32;
    let mut v19333: u64 = v19331
        ^ (1262978011 as u64);
    let mut v19334: u64 = v19138 ^ (16 as u64);
    let mut v19335: u64 = v19333 >> v19334;
    let mut v19336: u8 = v19335 as u8;
    let mut v19337: u64 = v19327
        & (4294967295 as u64);
    let mut v19338: u64 = v19337
        ^ (839480561 as u64);
    let mut v19339: u64 = v19315.wrapping_add(v19338);
    let mut v19340: u64 = v19339 << 2 as u64;
    let mut v19341: u64 = v19307
        .wrapping_add(18374662013385703104 as u64);
    let mut v19342: u64 = v19341.wrapping_add(v19340);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19342);
    let mut v19344: u64 = temari_payload_read_sized::<4>(ctx, v19342);
    let mut v19345: u64 = v19344
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3803, v19345);
    let mut v19347: u64 = v19337
        ^ (2920893261289708790 as u64);
    let mut v19348: u64 = v19338 << 1 as u64;
    let mut v19349: u64 = v19348
        & (7515123696 as u64);
    let mut v19350: u64 = temari_payload_read_sized::<8>(ctx, (*s).v245);
    let mut v19351: u32 = v19350 as u32;
    let mut v19352: u32 = v19351 ^ 89u32;
    let mut v19353: u64 = v19352 as u64;
    let mut v19354: u64 = v19347.wrapping_add(v19353);
    let mut v19355: u64 = v19354.wrapping_sub(v19349);
    let mut v19356: u64 = v19355 << 2 as u64;
    let mut v19357: u64 = v19342
        .wrapping_add(6763171027609411556 as u64);
    let mut v19358: u64 = v19357.wrapping_add(v19356);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19358);
    let mut v19360: u64 = temari_payload_read_sized::<4>(ctx, v19358);
    let mut v19361: u32 = v19360 as u32;
    let mut v19362: u64 = v19353
        ^ (1014726159344599041 as u64);
    let mut v19363: u32 = v19352 << 1 as u64;
    let mut v19364: u32 = v19363 & 4294967292u32;
    let mut v19365: u64 = v19364 as u64;
    let mut v19366: u64 = v19362.wrapping_sub(v19365);
    let mut v19367: u64 = temari_payload_read_sized::<1>(ctx, (*s).v280);
    let mut v19368: u32 = v19367 as u32;
    let mut v19369: u32 = v19368 & 255u32;
    let mut v19370: u32 = v19369 ^ 5u32;
    let mut v19371: u32 = v19370 << 1 as u64;
    let mut v19372: u32 = v19371 & 14u32;
    let mut v19373: u32 = v19370.wrapping_add(1242914055u32);
    let mut v19374: u32 = v19373.wrapping_sub(v19372);
    let mut v19375: u32 = v19374 ^ 707558719u32;
    let mut v19376: u32 = v19375 << 1 as u64;
    let mut v19377: u32 = v19376 & 134788u32;
    let mut v19378: u32 = v19375.wrapping_add(8478530u32);
    let mut v19379: u32 = v19378.wrapping_sub(v19377);
    let mut v19380: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19361 as u64
    } else {
        (v19361 as u64)
            << (8 as u64 & 31 as u64)
            | v19361 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19381: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3701);
    let mut v19382: u32 = v19381 as u32;
    let mut v19383: u32 = v19380 ^ v19382;
    let mut v19384: u32 = v19379 ^ 1622703941u32;
    let mut v19385: u64 = v19384 as u64;
    let mut v19386: u64 = v19366.wrapping_add(v19385);
    let mut v19387: u64 = v19386 << 2 as u64;
    let mut v19388: u64 = v19358
        .wrapping_add(14387839436331155452 as u64);
    let mut v19389: u64 = v19388.wrapping_add(v19387);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19389);
    let mut v19391: u64 = temari_payload_read_sized::<4>(ctx, v19389);
    let mut v19392: u32 = v19391 as u32;
    let mut v19393: u32 = v19383 ^ v19392;
    let mut v19394: u64 = v19385
        ^ (2323897015945802304 as u64);
    let mut v19395: u64 = v19385 << 1 as u64;
    let mut v19396: u64 = v19395
        & (4226521982 as u64);
    let mut v19397: u64 = v19394.wrapping_sub(v19396);
    let mut v19398: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3466);
    let mut v19399: u32 = v19398 as u32;
    let mut v19400: u32 = v19399 ^ 23u32;
    let mut v19401: u32 = v19400 << 1 as u64;
    let mut v19402: u32 = v19401 & 26u32;
    let mut v19403: u32 = v19400.wrapping_add(2911245u32);
    let mut v19404: u32 = v19403.wrapping_sub(v19402);
    let mut v19405: u32 = v19404 ^ 814109u32;
    let mut v19406: u32 = v19405 << 1 as u64;
    let mut v19407: u32 = v19406 & 4196906u32;
    let mut v19408: u32 = v19405.wrapping_add(544255253u32);
    let mut v19409: u32 = v19408.wrapping_sub(v19407);
    let mut v19410: u32 = v19409 ^ 542158165u32;
    let mut v19411: u64 = v19410 as u64;
    let mut v19412: u64 = v19397.wrapping_add(v19411);
    let mut v19413: u64 = v19412 << 2 as u64;
    let mut v19414: u64 = v19389
        .wrapping_add(9151156009926342400 as u64);
    let mut v19415: u64 = v19414.wrapping_add(v19413);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19415);
    let mut v19417: u64 = temari_payload_read_sized::<4>(ctx, v19415);
    let mut v19418: u32 = v19417 as u32;
    let mut v19419: u32 = v19332 ^ 198u32;
    let mut v19420: u32 = v19419 << 1 as u64;
    let mut v19421: u32 = v19420 & 8u32;
    let mut v19422: u32 = v19419.wrapping_add(101945604u32);
    let mut v19423: u32 = v19422.wrapping_sub(v19421);
    let mut v19424: u32 = v19423 ^ 37859624u32;
    let mut v19425: u32 = v19424 << 1 as u64;
    let mut v19426: u32 = v19425 & 268932u32;
    let mut v19427: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19418 as u64
    } else {
        (v19418 as u64)
            << (24 as u64 & 31 as u64)
            | v19418 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19428: u32 = v19424.wrapping_add(1762086210u32);
    let mut v19429: u32 = v19428.wrapping_sub(v19426);
    let mut v19430: u32 = v19393 ^ v19427;
    let mut v19431: u64 = v19411
        ^ (2469102901402863818 as u64);
    let mut v19432: u32 = v19410 << 1 as u64;
    let mut v19433: u32 = v19432 & 1878912618u32;
    let mut v19434: u64 = v19433 as u64;
    let mut v19435: u32 = v19429 ^ 1834315090u32;
    let mut v19436: u64 = v19435 as u64;
    let mut v19437: u64 = v19431.wrapping_add(v19436);
    let mut v19438: u64 = v19437.wrapping_sub(v19434);
    let mut v19439: u64 = v19438 << 2 as u64;
    let mut v19440: u64 = v19415
        .wrapping_add(8570332468098096344 as u64);
    let mut v19441: u64 = v19440.wrapping_add(v19439);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19441);
    let mut v19443: u64 = temari_payload_read_sized::<4>(ctx, v19441);
    let mut v19444: u32 = v19443 as u32;
    let mut v19445: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19444 as u64
    } else {
        (v19444 as u64)
            << (16 as u64 & 31 as u64)
            | v19444 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19446: u32 = v19430 ^ v19445;
    let mut v19447: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19214 as u64
    } else {
        (v19214 as u64)
            << (24 as u64 & 31 as u64)
            | v19214 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19448: u32 = v19446 & 255u32;
    let mut v19449: u32 = (v19446 as u64 >> 8 as u64)
        as u32;
    let mut v19450: u32 = v19449 & 255u32;
    let mut v19451: u64 = v19450 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v146, v19451);
    let mut v19453: u32 = v19194 ^ v19447;
    let mut v19454: u64 = v19436
        ^ (3548836643806976049 as u64);
    let mut v19455: u64 = v19436 << 1 as u64;
    let mut v19456: u64 = v19455
        & (1073598364 as u64);
    let mut v19457: u64 = v19454.wrapping_sub(v19456);
    let mut v19458: u8 = v19336 << 1 as u64;
    let mut v19459: u8 = v19458 & 212u8;
    let mut v19460: u8 = v19336.wrapping_add(106u8);
    let mut v19461: u8 = v19460.wrapping_sub(v19459);
    let mut v19462: u8 = v19461 ^ 156u8;
    let mut v19463: u32 = v19462 as u32;
    let mut v19464: u32 = v19463 << 1 as u64;
    let mut v19465: u32 = v19464 & 394u32;
    let mut v19466: u32 = v19463.wrapping_add(4260191941u32);
    let mut v19467: u32 = v19466.wrapping_sub(v19465);
    let mut v19468: u32 = v19467 ^ 1709265137u32;
    let mut v19469: u32 = v19468 << 1 as u64;
    let mut v19470: u32 = v19469 & 268438090u32;
    let mut v19471: u32 = v19468.wrapping_add(3913315621u32);
    let mut v19472: u32 = v19471.wrapping_sub(v19470);
    let mut v19473: u64 = temari_payload_read_sized::<4>(ctx, (*s).v161);
    let mut v19474: u32 = v19473 as u32;
    let mut v19475: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19474 as u64
    } else {
        (v19474 as u64)
            << (16 as u64 & 31 as u64)
            | v19474 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19476: u32 = v19453 ^ v19475;
    let mut v19477: u32 = v19472 ^ 1900837863u32;
    let mut v19478: u64 = v19477 as u64;
    let mut v19479: u64 = v19457.wrapping_add(v19478);
    let mut v19480: u64 = v19479 << 2 as u64;
    let mut v19481: u64 = v19480
        .wrapping_add(4251397498481647420 as u64);
    let mut v19482: u64 = v19481.wrapping_add(v19441);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19482);
    let mut v19484: u64 = temari_payload_read_sized::<4>(ctx, v19482);
    let mut v19485: u32 = v19484 as u32;
    let mut v19486: u64 = v19478
        ^ (72656464619511824 as u64);
    let mut v19487: u64 = v19478 << 1 as u64;
    let mut v19488: u64 = v19487
        & (661635038 as u64);
    let mut v19489: u64 = v19486.wrapping_sub(v19488);
    let mut v19490: u32 = (v19476 as u64 >> 16 as u64)
        as u32;
    let mut v19491: u32 = v19490 & 255u32;
    let mut v19492: u32 = v19491 ^ 239u32;
    let mut v19493: u32 = v19492 << 1 as u64;
    let mut v19494: u32 = v19493 & 398u32;
    let mut v19495: u32 = v19492.wrapping_add(1078464199u32);
    let mut v19496: u32 = v19495.wrapping_sub(v19494);
    let mut v19497: u32 = v19496 ^ 135286493u32;
    let mut v19498: u32 = v19497 << 1 as u64;
    let mut v19499: u32 = v19498 & 2426404998u32;
    let mut v19500: u32 = v19497.wrapping_add(1314075715u32);
    let mut v19501: u32 = v19500.wrapping_sub(v19499);
    let mut v19502: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19485 as u64
    } else {
        (v19485 as u64)
            << (8 as u64 & 31 as u64)
            | v19485 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19503: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3717);
    let mut v19504: u32 = v19503 as u32;
    let mut v19505: u32 = v19502 ^ v19504;
    let mut v19506: u32 = v19501 ^ 101413987u32;
    let mut v19507: u64 = v19506 as u64;
    let mut v19508: u64 = v19489.wrapping_add(v19507);
    let mut v19509: u64 = v19508 << 2 as u64;
    let mut v19510: u64 = v19482
        .wrapping_add(18156118215231504320 as u64);
    let mut v19511: u64 = v19510.wrapping_add(v19509);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19511);
    let mut v19513: u64 = temari_payload_read_sized::<4>(ctx, v19511);
    let mut v19514: u32 = v19513 as u32;
    let mut v19515: u32 = v19505 ^ v19514;
    let mut v19516: u64 = v19515 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v280, v19516);
    let mut v19518: u64 = temari_payload_read_sized::<4>(ctx, (*s).v111);
    let mut v19519: u32 = v19518 as u32;
    let mut v19520: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19519 as u64
    } else {
        (v19519 as u64)
            << (24 as u64 & 31 as u64)
            | v19519 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19521: u32 = v19286 ^ v19520;
    let mut v19522: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3803);
    let mut v19523: u32 = v19522 as u32;
    let mut v19524: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19523 as u64
    } else {
        (v19523 as u64)
            << (16 as u64 & 31 as u64)
            | v19523 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19525: u32 = v19521 ^ v19524;
    let mut v19526: u64 = v19507
        ^ (31825707933927942 as u64);
    let mut v19527: u64 = v19507 << 1 as u64;
    let mut v19528: u64 = v19527
        & (3753831410 as u64);
    let mut v19529: u64 = v19526.wrapping_sub(v19528);
    let mut v19530: u32 = (v19525 as u64 >> 8 as u64)
        as u32;
    let mut v19531: u32 = v19530 & 255u32;
    let mut v19532: u32 = v19531 ^ 80u32;
    let mut v19533: u32 = v19532 << 1 as u64;
    let mut v19534: u32 = v19533 & 366u32;
    let mut v19535: u32 = v19532.wrapping_add(1430224055u32);
    let mut v19536: u32 = v19535.wrapping_sub(v19534);
    let mut v19537: u32 = v19536 ^ 408385715u32;
    let mut v19538: u32 = v19537 << 1 as u64;
    let mut v19539: u32 = v19538 & 2587886474u32;
    let mut v19540: u32 = v19537.wrapping_add(1293951429u32);
    let mut v19541: u32 = v19540.wrapping_sub(v19539);
    let mut v19542: u32 = v19541 ^ 4728285u32;
    let mut v19543: u64 = v19542 as u64;
    let mut v19544: u64 = v19529.wrapping_add(v19543);
    let mut v19545: u64 = v19544 << 2 as u64;
    let mut v19546: u64 = v19511
        .wrapping_add(18319441241973839848 as u64);
    let mut v19547: u64 = v19546.wrapping_add(v19545);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19547);
    let mut v19549: u64 = temari_payload_read_sized::<4>(ctx, v19547);
    let mut v19550: u32 = v19549 as u32;
    let mut v19551: u32 = v19448 ^ 102u32;
    let mut v19552: u32 = v19551 << 1 as u64;
    let mut v19553: u32 = v19552 & 450u32;
    let mut v19554: u32 = v19551.wrapping_add(85168609u32);
    let mut v19555: u32 = v19554.wrapping_sub(v19553);
    let mut v19556: u32 = v19555 ^ 55673832u32;
    let mut v19557: u32 = v19556 << 1 as u64;
    let mut v19558: u32 = v19557 & 276122u32;
    let mut v19559: u32 = v19556.wrapping_add(1897323341u32);
    let mut v19560: u32 = v19559.wrapping_sub(v19558);
    let mut v19561: u64 = v19543
        ^ (1769920295264856882 as u64);
    let mut v19562: u32 = v19542 << 1 as u64;
    let mut v19563: u32 = v19562 & 1610066330u32;
    let mut v19564: u64 = v19563 as u64;
    let mut v19565: u32 = v19560 ^ 2002045227u32;
    let mut v19566: u64 = v19565 as u64;
    let mut v19567: u64 = v19561.wrapping_add(v19566);
    let mut v19568: u64 = v19567.wrapping_sub(v19564);
    let mut v19569: u64 = v19568 << 2 as u64;
    let mut v19570: u64 = v19566
        ^ (2594073937302520960 as u64);
    let mut v19571: u32 = v19565 << 1 as u64;
    let mut v19572: u32 = v19571 & 469235454u32;
    let mut v19573: u64 = v19572 as u64;
    let mut v19574: u32 = (v19476 as u64 >> 24 as u64)
        as u32;
    let mut v19575: u64 = v19547
        .wrapping_add(11367062892650124088 as u64);
    let mut v19576: u64 = v19575.wrapping_add(v19569);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19576);
    let mut v19578: u32 = v19574 ^ 92u32;
    let mut v19579: u64 = v19578 as u64;
    let mut v19580: u64 = v19570.wrapping_add(v19579);
    let mut v19581: u64 = v19580.wrapping_sub(v19573);
    let mut v19582: u64 = v19581 << 2 as u64;
    let mut v19583: u64 = v19582
        .wrapping_add(8070448324499467776 as u64);
    let mut v19584: u64 = v19583.wrapping_add(v19576);
    let mut v19585: u64 = temari_payload_read_sized::<4>(ctx, v19576);
    let mut v19586: u64 = v19585
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v161, v19586);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19584);
    let mut v19589: u64 = temari_payload_read_sized::<4>(ctx, v19584);
    let mut v19590: u32 = v19589 as u32;
    let mut v19591: u64 = v19579
        ^ (1513809830799020097 as u64);
    let mut v19592: u32 = v19578 << 1 as u64;
    let mut v19593: u32 = v19592 & 380u32;
    let mut v19594: u64 = v19593 as u64;
    let mut v19595: u64 = v19591.wrapping_sub(v19594);
    let mut v19596: u32 = (v19525 as u64 >> 16 as u64)
        as u32;
    let mut v19597: u32 = v19596 & 255u32;
    let mut v19598: u32 = v19597 ^ 249u32;
    let mut v19599: u32 = v19598 << 1 as u64;
    let mut v19600: u32 = v19599 & 14u32;
    let mut v19601: u32 = v19598.wrapping_add(2832591879u32);
    let mut v19602: u32 = v19601.wrapping_sub(v19600);
    let mut v19603: u32 = v19602 ^ 703916310u32;
    let mut v19604: u32 = v19603 << 1 as u64;
    let mut v19605: u32 = v19604 & 1904u32;
    let mut v19606: u32 = v19603.wrapping_add(3503739832u32);
    let mut v19607: u32 = v19606.wrapping_sub(v19605);
    let mut v19608: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19590 as u64
    } else {
        (v19590 as u64)
            << (8 as u64 & 31 as u64)
            | v19590 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19609: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3725);
    let mut v19610: u32 = v19609 as u32;
    let mut v19611: u32 = v19608 ^ v19610;
    let mut v19612: u32 = v19607 ^ 1375196734u32;
    let mut v19613: u64 = v19612 as u64;
    let mut v19614: u64 = v19595.wrapping_add(v19613);
    let mut v19615: u64 = v19614 << 2 as u64;
    let mut v19616: u64 = v19615
        .wrapping_add(12391504750513471228 as u64);
    let mut v19617: u64 = v19616.wrapping_add(v19584);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19617);
    let mut v19619: u64 = temari_payload_read_sized::<4>(ctx, v19617);
    let mut v19620: u32 = v19619 as u32;
    let mut v19621: u32 = v19611 ^ v19620;
    let mut v19622: u64 = temari_payload_read_sized::<4>(ctx, (*s).v101);
    let mut v19623: u64 = v19622
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3450, v19623);
    let mut v19625: u32 = v19622 as u32;
    let mut v19626: u32 = v19625 & 255u32;
    let mut v19627: u32 = (v19625 as u64 >> 8 as u64)
        as u32;
    let mut v19628: u32 = v19627 & 255u32;
    let mut v19629: u64 = temari_payload_read_sized::<8>(ctx, (*s).v146);
    let mut v19630: u32 = v19629 as u32;
    let mut v19631: u32 = v19630 ^ 69u32;
    let mut v19632: u32 = v19631 << 1 as u64;
    let mut v19633: u32 = v19632 & 4294967208u32;
    let mut v19634: u32 = v19631.wrapping_add(188209364u32);
    let mut v19635: u32 = v19634.wrapping_sub(v19633);
    let mut v19636: u32 = v19635 ^ 58644725u32;
    let mut v19637: u32 = v19636 << 1 as u64;
    let mut v19638: u32 = v19637 & 268574016u32;
    let mut v19639: u32 = v19636.wrapping_add(2022915744u32);
    let mut v19640: u32 = v19639.wrapping_sub(v19638);
    let mut v19641: u64 = v19613
        ^ (637742583124018 as u64);
    let mut v19642: u64 = v19613 << 1 as u64;
    let mut v19643: u64 = v19642
        & (4156546970 as u64);
    let mut v19644: u64 = v19641.wrapping_sub(v19643);
    let mut v19645: u32 = v19640 ^ 1893351136u32;
    let mut v19646: u64 = v19645 as u64;
    let mut v19647: u64 = v19644.wrapping_add(v19646);
    let mut v19648: u64 = v19647 << 2 as u64;
    let mut v19649: u64 = v19617
        .wrapping_add(18444193103377055544 as u64);
    let mut v19650: u64 = v19649.wrapping_add(v19648);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19650);
    let mut v19652: u64 = temari_payload_read_sized::<4>(ctx, v19650);
    let mut v19653: u64 = v19652
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3466, v19653);
    let mut v19655: u32 = v19626 ^ 43u32;
    let mut v19656: u32 = v19655 << 1 as u64;
    let mut v19657: u32 = v19656 & 482u32;
    let mut v19658: u32 = v19655.wrapping_add(7272689u32);
    let mut v19659: u32 = v19658.wrapping_sub(v19657);
    let mut v19660: u32 = v19659 ^ 170751991u32;
    let mut v19661: u32 = v19660 << 1 as u64;
    let mut v19662: u32 = v19661 & 277289194u32;
    let mut v19663: u32 = v19660.wrapping_add(222538869u32);
    let mut v19664: u32 = v19663.wrapping_sub(v19662);
    let mut v19665: u64 = v19646
        ^ (578926139893383428 as u64);
    let mut v19666: u32 = v19645 << 1 as u64;
    let mut v19667: u32 = v19666 & 1894710774u32;
    let mut v19668: u64 = v19667 as u64;
    let mut v19669: u32 = v19664 ^ 117449589u32;
    let mut v19670: u64 = v19669 as u64;
    let mut v19671: u64 = v19665.wrapping_add(v19670);
    let mut v19672: u64 = v19671.wrapping_sub(v19668);
    let mut v19673: u64 = v19672 << 2 as u64;
    let mut v19674: u64 = v19670
        ^ (2360485524646464560 as u64);
    let mut v19675: u64 = v19670 << 1 as u64;
    let mut v19676: u64 = v19675
        & (3959285662 as u64);
    let mut v19677: u64 = v19650
        .wrapping_add(16131039514136017904 as u64);
    let mut v19678: u64 = v19677.wrapping_add(v19673);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19678);
    let mut v19680: u32 = (v19525 as u64 >> 24 as u64)
        as u32;
    let mut v19681: u32 = v19680 ^ 60u32;
    let mut v19682: u64 = v19681 as u64;
    let mut v19683: u64 = v19674.wrapping_add(v19682);
    let mut v19684: u64 = v19683.wrapping_sub(v19676);
    let mut v19685: u64 = v19684 << 2 as u64;
    let mut v19686: u64 = v19685
        .wrapping_add(9004801975123693376 as u64);
    let mut v19687: u64 = v19686.wrapping_add(v19678);
    let mut v19688: u64 = temari_payload_read_sized::<4>(ctx, v19678);
    let mut v19689: u64 = v19688
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3803, v19689);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19687);
    let mut v19692: u64 = temari_payload_read_sized::<4>(ctx, v19687);
    let mut v19693: u32 = v19692 as u32;
    let mut v19694: u32 = (v19446 as u64 >> 16 as u64)
        as u32;
    let mut v19695: u32 = v19694 & 255u32;
    let mut v19696: u32 = v19695 ^ 191u32;
    let mut v19697: u32 = v19696 << 1 as u64;
    let mut v19698: u32 = v19697 & 338u32;
    let mut v19699: u32 = v19696.wrapping_add(3136546985u32);
    let mut v19700: u32 = v19699.wrapping_sub(v19698);
    let mut v19701: u32 = v19700 ^ 695462315u32;
    let mut v19702: u32 = v19701 << 1 as u64;
    let mut v19703: u32 = v19702 & 33558072u32;
    let mut v19704: u32 = v19701.wrapping_add(2837878556u32);
    let mut v19705: u32 = v19704.wrapping_sub(v19703);
    let mut v19706: u64 = v19682
        ^ (433049533027801612 as u64);
    let mut v19707: u32 = v19681 << 1 as u64;
    let mut v19708: u32 = v19707 & 486u32;
    let mut v19709: u64 = v19708 as u64;
    let mut v19710: u32 = v19705 ^ 983996121u32;
    let mut v19711: u64 = v19710 as u64;
    let mut v19712: u64 = v19706.wrapping_add(v19711);
    let mut v19713: u64 = v19712.wrapping_sub(v19709);
    let mut v19714: u64 = v19713 << 2 as u64;
    let mut v19715: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19693 as u64
    } else {
        (v19693 as u64)
            << (8 as u64 & 31 as u64)
            | v19693 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19716: u64 = v19714
        .wrapping_add(16714545941598345168 as u64);
    let mut v19717: u64 = v19716.wrapping_add(v19687);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19717);
    let mut v19719: u64 = temari_payload_read_sized::<4>(ctx, v19717);
    let mut v19720: u32 = v19719 as u32;
    let mut v19721: u32 = v19715 ^ v19720;
    let mut v19722: u64 = v19721 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v146, v19722);
    let mut v19724: u32 = v19476 & 255u32;
    let mut v19725: u32 = (v19476 as u64 >> 8 as u64)
        as u32;
    let mut v19726: u32 = v19725 & 255u32;
    let mut v19727: u64 = v19711
        ^ (2383882363328348688 as u64);
    let mut v19728: u64 = v19711 << 1 as u64;
    let mut v19729: u64 = v19728
        & (3875371998 as u64);
    let mut v19730: u64 = v19727.wrapping_sub(v19729);
    let mut v19731: u32 = v19628 ^ 206u32;
    let mut v19732: u32 = v19731 << 1 as u64;
    let mut v19733: u32 = v19732 & 418u32;
    let mut v19734: u32 = v19731.wrapping_add(227778257u32);
    let mut v19735: u32 = v19734.wrapping_sub(v19733);
    let mut v19736: u32 = v19735 ^ 26415233u32;
    let mut v19737: u32 = v19736 << 1 as u64;
    let mut v19738: u32 = v19737 & 69262u32;
    let mut v19739: u32 = v19736.wrapping_add(829589319u32);
    let mut v19740: u32 = v19739.wrapping_sub(v19738);
    let mut v19741: u32 = v19740 ^ 1030883661u32;
    let mut v19742: u64 = v19741 as u64;
    let mut v19743: u64 = v19730.wrapping_add(v19742);
    let mut v19744: u64 = v19743 << 2 as u64;
    let mut v19745: u64 = v19744
        .wrapping_add(8911214620396156864 as u64);
    let mut v19746: u64 = v19745.wrapping_add(v19717);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19746);
    let mut v19748: u64 = temari_payload_read_sized::<4>(ctx, v19746);
    let mut v19749: u64 = v19748
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v101, v19749);
    let mut v19751: u32 = v19724 ^ 61u32;
    let mut v19752: u32 = v19751 << 1 as u64;
    let mut v19753: u32 = v19752 & 182u32;
    let mut v19754: u32 = v19751.wrapping_add(17668443u32);
    let mut v19755: u32 = v19754.wrapping_sub(v19753);
    let mut v19756: u32 = v19755 ^ 42450259u32;
    let mut v19757: u32 = v19756 << 1 as u64;
    let mut v19758: u32 = v19757 & 101719128u32;
    let mut v19759: u32 = v19756.wrapping_add(996793900u32);
    let mut v19760: u32 = v19759.wrapping_sub(v19758);
    let mut v19761: u64 = v19742
        ^ (1243169487739420688 as u64);
    let mut v19762: u64 = v19742 << 1 as u64;
    let mut v19763: u64 = v19762
        & (4284481502 as u64);
    let mut v19764: u32 = v19760 ^ 954464828u32;
    let mut v19765: u64 = v19764 as u64;
    let mut v19766: u64 = v19761.wrapping_add(v19765);
    let mut v19767: u64 = v19766.wrapping_sub(v19763);
    let mut v19768: u64 = v19767 << 2 as u64;
    let mut v19769: u32 = v19525 & 255u32;
    let mut v19770: u64 = v19768
        .wrapping_add(13474066122751868864 as u64);
    let mut v19771: u64 = v19770.wrapping_add(v19746);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19771);
    let mut v19773: u64 = temari_payload_read_sized::<4>(ctx, v19771);
    let mut v19774: u64 = v19773
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3522, v19774);
    let mut v19776: u64 = v19765
        ^ (144130599525105999 as u64);
    let mut v19777: u64 = v19765 << 1 as u64;
    let mut v19778: u64 = v19777
        & (2081783136 as u64);
    let mut v19779: u32 = (v19446 as u64 >> 24 as u64)
        as u32;
    let mut v19780: u32 = v19779 ^ 1u32;
    let mut v19781: u64 = v19780 as u64;
    let mut v19782: u64 = v19776.wrapping_add(v19781);
    let mut v19783: u64 = v19782.wrapping_sub(v19778);
    let mut v19784: u64 = v19783 << 2 as u64;
    let mut v19785: u64 = v19784
        .wrapping_add(17870221675609127620 as u64);
    let mut v19786: u64 = v19785.wrapping_add(v19771);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19786);
    let mut v19788: u64 = temari_payload_read_sized::<4>(ctx, v19786);
    let mut v19789: u32 = v19788 as u32;
    let mut v19790: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3450);
    let mut v19791: u32 = v19790 as u32;
    let mut v19792: u32 = (v19791 as u64 >> 16 as u64)
        as u32;
    let mut v19793: u32 = v19792 & 255u32;
    let mut v19794: u32 = v19793 ^ 130u32;
    let mut v19795: u32 = v19794 << 1 as u64;
    let mut v19796: u32 = v19795 & 310u32;
    let mut v19797: u32 = v19794.wrapping_add(1347744411u32);
    let mut v19798: u32 = v19797.wrapping_sub(v19796);
    let mut v19799: u32 = v19798 ^ 3060978571u32;
    let mut v19800: u32 = v19799 << 1 as u64;
    let mut v19801: u32 = v19800 & 201590314u32;
    let mut v19802: u32 = v19799.wrapping_add(2269863701u32);
    let mut v19803: u32 = v19802.wrapping_sub(v19801);
    let mut v19804: u64 = v19781
        ^ (6984235459694593 as u64);
    let mut v19805: u32 = v19779 << 1 as u64;
    let mut v19806: u32 = v19805 & 508u32;
    let mut v19807: u64 = v19806 as u64;
    let mut v19808: u64 = v19804.wrapping_sub(v19807);
    let mut v19809: u32 = v19803 ^ 1634565653u32;
    let mut v19810: u64 = v19809 as u64;
    let mut v19811: u64 = v19808.wrapping_add(v19810);
    let mut v19812: u64 = v19811 << 2 as u64;
    let mut v19813: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19789 as u64
    } else {
        (v19789 as u64)
            << (8 as u64 & 31 as u64)
            | v19789 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19814: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3744);
    let mut v19815: u32 = v19814 as u32;
    let mut v19816: u32 = v19813 ^ v19815;
    let mut v19817: u64 = v19786
        .wrapping_add(18418807131870773244 as u64);
    let mut v19818: u64 = v19817.wrapping_add(v19812);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19818);
    let mut v19820: u64 = temari_payload_read_sized::<4>(ctx, v19818);
    let mut v19821: u32 = v19820 as u32;
    let mut v19822: u32 = v19816 ^ v19821;
    let mut v19823: u64 = v19822 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v3450, v19823);
    let mut v19825: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19550 as u64
    } else {
        (v19550 as u64)
            << (24 as u64 & 31 as u64)
            | v19550 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19826: u64 = temari_payload_read_sized::<4>(ctx, (*s).v280);
    let mut v19827: u32 = v19826 as u32;
    let mut v19828: u32 = v19825 ^ v19827;
    let mut v19829: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3466);
    let mut v19830: u32 = v19829 as u32;
    let mut v19831: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19830 as u64
    } else {
        (v19830 as u64)
            << (24 as u64 & 31 as u64)
            | v19830 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19832: u32 = v19621 ^ v19831;
    let mut v19833: u64 = v19810
        ^ (664572453460756165 as u64);
    let mut v19834: u64 = v19810 << 1 as u64;
    let mut v19835: u64 = v19834
        & (3488379508 as u64);
    let mut v19836: u32 = v19726 ^ 63u32;
    let mut v19837: u32 = v19836 << 1 as u64;
    let mut v19838: u32 = v19837 & 488u32;
    let mut v19839: u32 = v19836.wrapping_add(824049908u32);
    let mut v19840: u32 = v19839.wrapping_sub(v19838);
    let mut v19841: u32 = v19840 ^ 354390776u32;
    let mut v19842: u32 = v19841 << 1 as u64;
    let mut v19843: u32 = v19842 & 317618u32;
    let mut v19844: u32 = v19841.wrapping_add(168193113u32);
    let mut v19845: u32 = v19844.wrapping_sub(v19843);
    let mut v19846: u32 = v19845 ^ 772275801u32;
    let mut v19847: u64 = v19846 as u64;
    let mut v19848: u64 = v19833.wrapping_add(v19847);
    let mut v19849: u64 = v19848.wrapping_sub(v19835);
    let mut v19850: u64 = v19849 << 2 as u64;
    let mut v19851: u64 = v19818
        .wrapping_add(15788454259866526956 as u64);
    let mut v19852: u64 = v19851.wrapping_add(v19850);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19852);
    let mut v19854: u64 = temari_payload_read_sized::<4>(ctx, v19852);
    let mut v19855: u64 = v19854
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3466, v19855);
    let mut v19857: u64 = v19847
        ^ (3035567167656468560 as u64);
    let mut v19858: u32 = v19846 << 1 as u64;
    let mut v19859: u32 = v19858 & 2147401566u32;
    let mut v19860: u64 = v19859 as u64;
    let mut v19861: u64 = v19857.wrapping_sub(v19860);
    let mut v19862: u32 = v19769 ^ 109u32;
    let mut v19863: u32 = v19862 << 1 as u64;
    let mut v19864: u32 = v19863 & 126u32;
    let mut v19865: u32 = v19862.wrapping_add(16311359u32);
    let mut v19866: u32 = v19865.wrapping_sub(v19864);
    let mut v19867: u64 = temari_payload_read_sized::<4>(ctx, (*s).v161);
    let mut v19868: u32 = v19867 as u32;
    let mut v19869: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19868 as u64
    } else {
        (v19868 as u64)
            << (16 as u64 & 31 as u64)
            | v19868 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19870: u32 = v19866 ^ 4826940u32;
    let mut v19871: u32 = v19870 << 1 as u64;
    let mut v19872: u32 = v19871 & 21104276u32;
    let mut v19873: u32 = v19870.wrapping_add(14760778u32);
    let mut v19874: u32 = v19873.wrapping_sub(v19872);
    (*s).v19875 = v19828 ^ v19869;
    let mut v19876: u32 = ((*s).v19875 as u64
        >> 16 as u64) as u32;
    let mut v19877: u32 = v19876 & 255u32;
    (*s).v19878 = v19877 ^ 112u32;
    let mut v19879: u32 = (*s).v19875 & 255u32;
    let mut v19880: u64 = v19879 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v280, v19880);
    let mut v19882: u32 = ((*s).v19875 as u64 >> 8 as u64)
        as u32;
    let mut v19883: u32 = v19882 & 255u32;
    let mut v19884: u64 = v19883 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v161, v19884);
    let mut v19886: u32 = ((*s).v19875 as u64
        >> 15 as u64) as u32;
    (*s).v19887 = v19886 & 2u32;
    let mut v19888: u32 = v19874 ^ 5273622u32;
    let mut v19889: u64 = v19888 as u64;
    let mut v19890: u64 = v19861.wrapping_add(v19889);
    let mut v19891: u64 = v19890 << 2 as u64;
    let mut v19892: u64 = v19891
        .wrapping_add(6304475403083677376 as u64);
    let mut v19893: u64 = v19892.wrapping_add(v19852);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19893);
    let mut v19895: u64 = temari_payload_read_sized::<4>(ctx, v19893);
    let mut v19896: u32 = v19895 as u32;
    let mut v19897: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3803);
    let mut v19898: u32 = v19897 as u32;
    let mut v19899: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19898 as u64
    } else {
        (v19898 as u64)
            << (16 as u64 & 31 as u64)
            | v19898 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19900: u32 = v19832 ^ v19899;
    let mut v19901: u64 = v19889
        ^ (2418515188545231374 as u64);
    let mut v19902: u64 = v19889 << 1 as u64;
    let mut v19903: u64 = v19902
        & (3988769762 as u64);
    let mut v19904: u64 = v19901.wrapping_sub(v19903);
    let mut v19905: u32 = ((*s).v19875 as u64
        >> 24 as u64) as u32;
    let mut v19906: u32 = v19905 ^ 60u32;
    let mut v19907: u64 = v19906 as u64;
    let mut v19908: u64 = v19904.wrapping_add(v19907);
    let mut v19909: u64 = v19908 << 2 as u64;
    let mut v19910: u64 = v19909
        .wrapping_add(8772683319528626120 as u64);
    let mut v19911: u64 = v19910.wrapping_add(v19893);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19911);
    let mut v19913: u64 = temari_payload_read_sized::<4>(ctx, v19911);
    let mut v19914: u32 = v19913 as u32;
    let mut v19915: u64 = v19907
        ^ (563233958791277 as u64);
    let mut v19916: u32 = v19906 << 1 as u64;
    let mut v19917: u32 = v19916 & 292u32;
    let mut v19918: u64 = v19917 as u64;
    let mut v19919: u64 = v19915.wrapping_sub(v19918);
    let mut v19920: u32 = (v19900 as u64 >> 16 as u64)
        as u32;
    let mut v19921: u32 = v19920 & 255u32;
    let mut v19922: u32 = v19921 ^ 50u32;
    let mut v19923: u32 = v19922 << 1 as u64;
    let mut v19924: u32 = v19923 & 52u32;
    let mut v19925: u32 = v19922.wrapping_add(76619290u32);
    let mut v19926: u32 = v19925.wrapping_sub(v19924);
    let mut v19927: u32 = v19926 ^ 47453274u32;
    let mut v19928: u32 = v19927 << 1 as u64;
    let mut v19929: u32 = v19928 & 9044698u32;
    let mut v19930: u32 = v19927.wrapping_add(2046153069u32);
    let mut v19931: u32 = v19930.wrapping_sub(v19929);
    let mut v19932: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3760);
    let mut v19933: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3752);
    let mut v19934: u64 = v19933 ^ v19932;
    let mut v19935: u32 = v19934 as u32;
    let mut v19936: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v19914 as u64
    } else {
        (v19914 as u64)
            << (8 as u64 & 31 as u64)
            | v19914 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19937: u32 = v19936 ^ v19935;
    let mut v19938: u32 = v19931 ^ 2142297037u32;
    let mut v19939: u64 = v19938 as u64;
    let mut v19940: u64 = v19919.wrapping_add(v19939);
    let mut v19941: u64 = v19940 << 2 as u64;
    let mut v19942: u64 = v19911
        .wrapping_add(18444491137874386508 as u64);
    let mut v19943: u64 = v19942.wrapping_add(v19941);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v19943);
    let mut v19945: u64 = temari_payload_read_sized::<4>(ctx, v19943);
    let mut v19946: u32 = v19945 as u32;
    let mut v19947: u32 = v19937 ^ v19946;
    let mut v19948: u64 = v19947 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3760, v19948);
    let mut v19950: u64 = temari_payload_read_sized::<4>(ctx, (*s).v101);
    let mut v19951: u32 = v19950 as u32;
    let mut v19952: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19951 as u64
    } else {
        (v19951 as u64)
            << (24 as u64 & 31 as u64)
            | v19951 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19953: u64 = temari_payload_read_sized::<4>(ctx, (*s).v146);
    let mut v19954: u32 = v19953 as u32;
    let mut v19955: u32 = v19952 ^ v19954;
    let mut v19956: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3522);
    let mut v19957: u32 = v19956 as u32;
    let mut v19958: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19957 as u64
    } else {
        (v19957 as u64)
            << (16 as u64 & 31 as u64)
            | v19957 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19959: u32 = v19958 ^ v19955;
    let mut v19960: u32 = v19955.wrapping_sub(v19959);
    let mut v19961: u32 = v19960 << 1 as u64;
    let mut v19962: u32 = v19961 & 570776472u32;
    let mut v19963: u32 = v19960.wrapping_sub(v19962);
    let mut v19964: u32 = v19963.wrapping_add(285388236u32);
    let mut v19965: u32 = v19964 ^ 285388236u32;
    let mut v19966: u32 = v19958 ^ v19964;
    let mut v19967: u32 = v19966 ^ 4009579059u32;
    let mut v19968: u32 = v19967.wrapping_add(v19965);
    let mut v19969: u32 = v19968 << 1 as u64;
    let mut v19970: u32 = v19969.wrapping_add(2u32);
    let mut v19971: u32 = v19970 & 3288326126u32;
    let mut v19972: u32 = v19958.wrapping_mul(1073741822u32);
    let mut v19973: u32 = v19972 & 750799232u32;
    let mut v19974: u32 = v19958.wrapping_add(v19973);
    let mut v19975: u32 = 375399616u32.wrapping_sub(v19974);
    let mut v19976: u32 = v19968.wrapping_add(1644163064u32);
    let mut v19977: u32 = v19976.wrapping_sub(v19971);
    let mut v19978: u32 = v19975 ^ v19977;
    let mut v19979: u32 = v19978 ^ v19958;
    let mut v19980: u32 = v19979 ^ 2006960951u32;
    let mut v19981: u32 = v19980.wrapping_add(v19965);
    let mut v19982: u32 = v19981 << 1 as u64;
    let mut v19983: u32 = v19982 & 700386618u32;
    let mut v19984: u32 = v19981.wrapping_add(350193309u32);
    let mut v19985: u32 = v19984.wrapping_sub(v19983);
    let mut v19986: u32 = v19975 ^ v19985;
    let mut v19987: u32 = v19986 ^ 46113373u32;
    let mut v19988: u32 = v19987.wrapping_add(v19955);
    let mut v19989: u32 = v19988 << 1 as u64;
    let mut v19990: u32 = v19989 & 1656534232u32;
    let mut v19991: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3466);
    let mut v19992: u32 = v19991 as u32;
    let mut v19993: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v19992 as u64
    } else {
        (v19992 as u64)
            << (24 as u64 & 31 as u64)
            | v19992 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19994: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3450);
    let mut v19995: u32 = v19994 as u32;
    let mut v19996: u32 = v19988.wrapping_add(828267116u32);
    let mut v19997: u32 = v19996.wrapping_sub(v19990);
    let mut v19998: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v19896 as u64
    } else {
        (v19896 as u64)
            << (16 as u64 & 31 as u64)
            | v19896 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v19999: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3733);
    let mut v20000: u32 = v19999 as u32;
    (*s).v20001 = v19997 ^ v20000;
    let mut v20002: u32 = v19998 ^ v19995;
    (*s).v20003 = v20002 ^ v19993;
    let mut v20004: u32 = ((*s).v20001 as u64 >> 8 as u64)
        as u32;
    let mut v20005: u32 = v20004 & 255u32;
    let mut v20006: u32 = v20005 ^ 207u32;
    let mut v20007: u32 = v20006 << 1 as u64;
    let mut v20008: u32 = v20007 & 248u32;
    let mut v20009: u32 = v20006.wrapping_add(3985716604u32);
    let mut v20010: u32 = v20009.wrapping_sub(v20008);
    let mut v20011: u32 = v20010 ^ 1839314748u32;
    let mut v20012: u32 = v20011 << 1 as u64;
    let mut v20013: u32 = v20012 & 4196096u32;
    let mut v20014: u32 = v20011.wrapping_add(3345496960u32);
    let mut v20015: u32 = v20014.wrapping_sub(v20013);
    let mut v20016: u64 = v19939
        ^ (576769305707806770 as u64);
    let mut v20017: u32 = v19938 << 1 as u64;
    let mut v20018: u32 = v20017 & 266338202u32;
    let mut v20019: u64 = v20018 as u64;
    let mut v20020: u64 = v20016.wrapping_sub(v20019);
    let mut v20021: u32 = v20015 ^ 1196997008u32;
    let mut v20022: u64 = v20021 as u64;
    let mut v20023: u64 = v20020.wrapping_add(v20022);
    let mut v20024: u64 = v20023 << 2 as u64;
    let mut v20025: u64 = v19943
        .wrapping_add(16139666850878324536 as u64);
    let mut v20026: u64 = v20025.wrapping_add(v20024);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v20026);
    let mut v20028: u64 = temari_payload_read_sized::<4>(ctx, v20026);
    let mut v20029: u64 = v20028
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v146, v20029);
    let mut v20031: u32 = (*s).v20003 & 255u32;
    let mut v20032: u32 = v20031 ^ 50u32;
    let mut v20033: u32 = v20032 << 1 as u64;
    let mut v20034: u32 = v20033 & 140u32;
    let mut v20035: u32 = v20032.wrapping_add(123227206u32);
    let mut v20036: u32 = v20035.wrapping_sub(v20034);
    let mut v20037: u32 = v20036 ^ 192109652u32;
    let mut v20038: u32 = v20037 << 1 as u64;
    let mut v20039: u32 = v20038 & 394106u32;
    let mut v20040: u32 = v20037.wrapping_add(840370621u32);
    let mut v20041: u32 = v20040.wrapping_sub(v20039);
    let mut v20042: u64 = v20022
        ^ (1146262783281942 as u64);
    let mut v20043: u64 = v20022 << 1 as u64;
    let mut v20044: u64 = v20043
        & (3421989330 as u64);
    let mut v20045: u32 = v20041 ^ 1044126100u32;
    let mut v20046: u64 = v20045 as u64;
    let mut v20047: u64 = v20042.wrapping_add(v20046);
    let mut v20048: u64 = v20047.wrapping_sub(v20044);
    let mut v20049: u64 = v20048 << 2 as u64;
    let mut v20050: u32 = ((*s).v20003 as u64 >> 8 as u64)
        as u32;
    let mut v20051: u32 = v20050 & 255u32;
    let mut v20052: u32 = v20051 ^ 159u32;
    let mut v20053: u32 = v20052 << 1 as u64;
    let mut v20054: u32 = v20053 & 494u32;
    let mut v20055: u32 = v20052.wrapping_add(2014023671u32);
    let mut v20056: u32 = v20055.wrapping_sub(v20054);
    (*s).v20057 = v19900 & 255u32;
    let mut v20058: u32 = (v19900 as u64 >> 8 as u64)
        as u32;
    let mut v20059: u32 = v20058 & 255u32;
    let mut v20060: u64 = v20059 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3450, v20060);
    let mut v20062: u64 = v20026
        .wrapping_add(18442159022576423848 as u64);
    let mut v20063: u64 = v20062.wrapping_add(v20049);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v20063);
    let mut v20065: u64 = temari_payload_read_sized::<4>(ctx, v20063);
    let mut v20066: u64 = v20065
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v101, v20066);
    let mut v20068: u64 = v20046
        ^ (603504675866821634 as u64);
    let mut v20069: u64 = v20046 << 1 as u64;
    let mut v20070: u64 = v20069
        & (3176626170 as u64);
    let mut v20071: u32 = (v19900 as u64 >> 24 as u64)
        as u32;
    let mut v20072: u32 = v20071 ^ 14u32;
    let mut v20073: u64 = v20072 as u64;
    let mut v20074: u64 = v20068.wrapping_add(v20073);
    let mut v20075: u64 = v20074.wrapping_sub(v20070);
    let mut v20076: u64 = v20075 << 2 as u64;
    let mut v20077: u64 = v20076
        .wrapping_add(16032725370242265080 as u64);
    let mut v20078: u64 = v20077.wrapping_add(v20063);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v20078);
    let mut v20080: u64 = temari_payload_read_sized::<4>(ctx, v20078);
    let mut v20081: u32 = v20080 as u32;
    let mut v20082: u32 = ((*s).v20001 as u64
        >> 16 as u64) as u32;
    let mut v20083: u32 = v20082 & 255u32;
    let mut v20084: u32 = v20083 ^ 57u32;
    let mut v20085: u32 = v20084 << 1 as u64;
    let mut v20086: u32 = v20085 & 226u32;
    let mut v20087: u32 = v20084.wrapping_add(3567200369u32);
    let mut v20088: u32 = v20087.wrapping_sub(v20086);
    let mut v20089: u32 = v20088 ^ 2090152055u32;
    let mut v20090: u32 = v20089 << 1 as u64;
    let mut v20091: u32 = v20090 & 268713700u32;
    let mut v20092: u32 = v20089.wrapping_add(415653746u32);
    let mut v20093: u32 = v20092.wrapping_sub(v20091);
    let mut v20094: u32 = v20093 ^ 2966177778u32;
    let mut v20095: u64 = v20094 as u64;
    let mut v20096: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v20081 as u64
    } else {
        (v20081 as u64)
            << (8 as u64 & 31 as u64)
            | v20081 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v20097: u64 = v20095.wrapping_sub(v20073);
    let mut v20098: u64 = v20097 << 2 as u64;
    let mut v20099: u64 = v20098.wrapping_add(v20078);
    let mut v20100: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3768);
    let mut v20101: u32 = v20100 as u32;
    let mut v20102: u32 = v20096 ^ v20101;
    let mut v20103: u64 = v20095
        ^ (1246094128534538273 as u64);
    let mut v20104: u64 = v20095 << 1 as u64;
    let mut v20105: u64 = v20104
        & (4294930364 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v20099);
    let mut v20107: u64 = temari_payload_read_sized::<4>(ctx, v20099);
    let mut v20108: u32 = v20107 as u32;
    (*s).v20109 = v20102 ^ v20108;
    let mut v20110: u32 = v20056 ^ 440602615u32;
    let mut v20111: u32 = v20110 << 1 as u64;
    let mut v20112: u32 = v20111 & 3221321672u32;
    let mut v20113: u32 = v20110.wrapping_add(1957018596u32);
    let mut v20114: u32 = v20113.wrapping_sub(v20112);
    let mut v20115: u32 = v20114 ^ 384645920u32;
    let mut v20116: u64 = v20115 as u64;
    let mut v20117: u64 = v20103.wrapping_add(v20116);
    let mut v20118: u64 = v20117.wrapping_sub(v20105);
    let mut v20119: u64 = v20118 << 2 as u64;
    let mut v20120: u64 = v20119
        .wrapping_add(13462367559571398524 as u64);
    let mut v20121: u64 = v20120.wrapping_add(v20099);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v20121);
    let mut v20123: u64 = temari_payload_read_sized::<4>(ctx, v20121);
    let mut v20124: u64 = v20123
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3522, v20124);
    let mut v20126: u64 = v20116
        ^ (351484422648252930 as u64);
    let mut v20127: u64 = v20116 << 1 as u64;
    let mut v20128: u64 = v20127
        & (1206873082 as u64);
    let mut v20129: u64 = v20126.wrapping_sub(v20128);
    let mut v20130: u64 = temari_payload_read_sized::<8>(ctx, (*s).v280);
    let mut v20131: u32 = v20130 as u32;
    let mut v20132: u32 = v20131 ^ 152u32;
    let mut v20133: u32 = v20132 << 1 as u64;
    let mut v20134: u32 = v20133 & 172u32;
    let mut v20135: u32 = v20132.wrapping_add(1369887830u32);
    let mut v20136: u32 = v20135.wrapping_sub(v20134);
    let mut v20137: u32 = v20136 ^ 280417431u32;
    let mut v20138: u32 = v20137 << 1 as u64;
    let mut v20139: u32 = v20138 & 2181038126u32;
    let mut v20140: u32 = v20137.wrapping_add(1229174807u32);
    let mut v20141: u32 = v20140.wrapping_sub(v20139);
    let mut v20142: u32 = v20141 ^ 139704351u32;
    let mut v20143: u64 = v20142 as u64;
    let mut v20144: u64 = v20129.wrapping_add(v20143);
    let mut v20145: u64 = v20144 << 2 as u64;
    let mut v20146: u64 = v20145
        .wrapping_add(17040806383116539896 as u64);
    (*s).v20147 = v20146.wrapping_add(v20121);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, (*s).v20147);
    let mut v20149: u64 = temari_payload_read_sized::<4>(ctx, (*s).v20147);
    let mut v20150: u64 = v20149
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3803, v20150);
    (*s).v20152 = v20143 ^ (2397098687240733996 as u64);
    let mut v20153: u64 = v20143 << 1 as u64;
    (*s).v20154 = v20153 & (6424360358 as u64);
    let mut v20155: u32 = ((*s).v20001 as u64
        >> 24 as u64) as u32;
    (*s).v20156 = v20155 ^ 30u32;
    return 14 as u32;
}

