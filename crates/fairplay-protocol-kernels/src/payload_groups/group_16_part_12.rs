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
pub(crate) unsafe fn temari_payload_block_43ad19_chunk_12(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_43ad19_state,
) -> u32 {
    let mut v16859: u32 = (*s).v16856.wrapping_add(150095375u32);
    let mut v16860: u32 = v16859.wrapping_sub((*s).v16858);
    let mut v16861: u32 = v16860 ^ 32698158u32;
    let mut v16862: u32 = v16861 << 1 as u64;
    let mut v16863: u32 = v16862 & 33620260u32;
    let mut v16864: u32 = v16861.wrapping_add(1461294226u32);
    let mut v16865: u32 = v16864.wrapping_sub(v16863);
    let mut v16866: u32 = (*s).v16833.wrapping_add(235841663u32);
    let mut v16867: u32 = v16866.wrapping_sub((*s).v16836);
    let mut v16868: u32 = v16867 ^ 265429142u32;
    let mut v16869: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v16868 as u64
    } else {
        (v16868 as u64)
            << (24 as u64 & 31 as u64)
            | v16868 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16870: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v16871: u64 = (*s).v16771 << 2 as u64;
    let mut v16872: u64 = v16871 & (1020 as u64);
    let mut v16873: u64 = v16872 ^ (140 as u64);
    let mut v16874: u64 = v16873
        .wrapping_add(18446744072068163553 as u64);
    let mut v16875: u64 = v16874.wrapping_add(v16870);
    let mut v16876: u64 = temari_payload_read_sized::<4>(ctx, v16875);
    let mut v16877: u32 = v16876 as u32;
    let mut v16878: u32 = v16877 << 1 as u64;
    let mut v16879: u32 = v16878.wrapping_add(110784090u32);
    let mut v16880: u32 = v16879 & 220263176u32;
    let mut v16881: u32 = v16877.wrapping_add(2849878193u32);
    let mut v16882: u32 = v16881.wrapping_sub(v16880);
    let mut v16883: u32 = v16882 ^ 3197268636u32;
    let mut v16884: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v16883 as u64
    } else {
        (v16883 as u64)
            << (16 as u64 & 31 as u64)
            | v16883 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16885: u32 = (*s).v16786.wrapping_add(3726220140u32);
    let mut v16886: u32 = v16885.wrapping_sub((*s).v16789);
    let mut v16887: u32 = v16886 ^ 1042284802u32;
    let mut v16888: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v16887 as u64
    } else {
        (v16887 as u64)
            << (8 as u64 & 31 as u64)
            | v16887 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v16889: u32 = v16865 ^ 1578712541u32;
    let mut v16890: u64 = v16889 as u64;
    let mut v16891: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6408);
    let mut v16892: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v16893: u64 = v16892
        .wrapping_add(18446744071780628166 as u64);
    let mut v16894: u64 = v16890 << 2 as u64;
    let mut v16895: u64 = v16893.wrapping_add(v16894);
    let mut v16896: u64 = temari_payload_read_sized::<4>(ctx, v16895);
    let mut v16897: u64 = v16891 ^ v16896;
    let mut v16898: u32 = v16897 as u32;
    let mut v16899: u32 = v16884 ^ v16898;
    let mut v16900: u32 = v16899 ^ v16888;
    let mut v16901: u32 = v16900 ^ (*s).v16855;
    let mut v16902: u32 = v16901 ^ v16869;
    let mut v16903: u32 = v16902 ^ (*s).v16849;
    let mut v16904: u32 = v16903 ^ 1156205630u32;
    let mut v16905: u64 = temari_payload_read_sized::<8>(ctx, (*s).v933);
    let mut v16906: u32 = v16905 as u32;
    let mut v16907: u32 = if (*s).v16203 as i32 != 0 {
        v16906
    } else {
        v16904
    };
    let mut v16908: u64 = v16907 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v933, v16908);
    let mut v16910: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5389);
    let mut v16911: u32 = v16910 as u32;
    let mut v16912: u32 = (*s).v16753 ^ v16911;
    let mut v16913: u32 = v16912 ^ (*s).v16743;
    let mut v16914: u64 = v16913 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5389, v16914);
    let mut v16916: u32 = v16913 ^ 1938068936u32;
    let mut v16917: u32 = if (*s).v16203 as i32 != 0 {
        (*s).v16767
    } else {
        v16916
    };
    let mut v16918: u64 = v16917 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v7867, v16918);
    let mut v16920: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5216);
    temari_payload_write_sized::<8>(ctx, (*s).v7451, (*s).v16744);
    let mut v16922: u32 = v16920 as u32;
    let mut v16923: u32 = (*s).v16753 ^ v16922;
    let mut v16924: u32 = v16923 ^ (*s).v16743;
    let mut v16925: u64 = v16924 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5216, v16925);
    let mut v16927: u32 = v16924 ^ 2349732483u32;
    let mut v16928: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5725);
    let mut v16929: u32 = v16928 as u32;
    let mut v16930: u32 = if (*s).v16203 as i32 != 0 {
        v16904
    } else {
        v16929
    };
    let mut v16931: u64 = v16930 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5725, v16931);
    let mut v16933: u32 = if (*s).v16203 as i32 != 0 {
        v16927
    } else {
        (*s).v16760
    };
    let mut v16934: u64 = v16933 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5423, v16934);
    let mut v16936: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6714);
    let mut v16937: u32 = v16936 as u32;
    let mut v16938: u32 = (v16937 as u64 >> 8 as u64)
        as u32;
    let mut v16939: u32 = v16938 & 255u32;
    let mut v16940: u32 = v16937 & 255u32;
    let mut v16941: u32 = if (*s).v16203 as i32 != 0 {
        v16916
    } else {
        v16927
    };
    let mut v16942: u64 = v16941 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5417, v16942);
    let mut v16944: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6543);
    let mut v16945: u64 = v16944
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v928, v16945);
    let mut v16947: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5585);
    let mut v16948: u64 = v16947 ^ v16944;
    let mut v16949: u32 = v16948 as u32;
    let mut v16950: u32 = v16949 & 208836386u32;
    let mut v16951: u32 = v16950 ^ 134254850u32;
    let mut v16952: u32 = v16951 << 1 as u64;
    let mut v16953: u32 = v16952 & 417344000u32;
    let mut v16954: u32 = v16951.wrapping_add(1853641993u32);
    let mut v16955: u32 = v16954.wrapping_sub(v16953);
    let mut v16956: u64 = v16955 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6543, v16956);
    let mut v16958: u64 = temari_payload_read_sized::<4>(ctx, (*s).v761);
    let mut v16959: u64 = temari_payload_read_sized::<4>(ctx, (*s).v4638);
    let mut v16960: u64 = v16959 ^ v16958;
    let mut v16961: u64 = v16960
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v4638, v16961);
    let mut v16963: u64 = temari_payload_read_sized::<8>(ctx, (*s).v687);
    let mut v16964: u64 = v16963 ^ v16958;
    let mut v16965: u64 = v16964
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v687, v16965);
    let mut v16967: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6784);
    let mut v16968: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8694);
    let mut v16969: u64 = v16967 ^ v16968;
    let mut v16970: u64 = v16969 ^ v16958;
    let mut v16971: u64 = v16970
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v761, v16971);
    let mut v16973: u32 = v16939 ^ 158u32;
    let mut v16974: u32 = v16973 << 1 as u64;
    let mut v16975: u32 = v16974 & 366u32;
    let mut v16976: u32 = v16973.wrapping_add(169481655u32);
    let mut v16977: u32 = v16976.wrapping_sub(v16975);
    let mut v16978: u32 = v16940 ^ 158u32;
    let mut v16979: u32 = v16978 << 1 as u64;
    let mut v16980: u32 = v16979 & 292u32;
    let mut v16981: u32 = v16978.wrapping_add(1802778002u32);
    let mut v16982: u32 = v16981.wrapping_sub(v16980);
    let mut v16983: u32 = v16982 ^ 2254808832u32;
    let mut v16984: u32 = v16983 << 1 as u64;
    let mut v16985: u32 = v16984 & 402794176u32;
    let mut v16986: u32 = v16983.wrapping_add(2393576288u32);
    let mut v16987: u32 = v16986.wrapping_sub(v16985);
    let mut v16988: u32 = v16940 ^ 59u32;
    let mut v16989: u32 = v16988 << 1 as u64;
    let mut v16990: u32 = v16989 & 450u32;
    let mut v16991: u32 = v16988.wrapping_add(2132193u32);
    let mut v16992: u32 = v16991.wrapping_sub(v16990);
    let mut v16993: u32 = v16992 ^ 38076901u32;
    let mut v16994: u32 = v16993 << 1 as u64;
    let mut v16995: u32 = v16994 & 203784u32;
    let mut v16996: u32 = v16993.wrapping_add(1906023940u32);
    let mut v16997: u32 = v16996.wrapping_sub(v16995);
    let mut v16998: u32 = v16997 ^ 1946032075u32;
    let mut v16999: u64 = v16998 as u64;
    let mut v17000: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v17001: u64 = v17000
        .wrapping_add(18446744073675450582 as u64);
    let mut v17002: u64 = v16999 << 2 as u64;
    let mut v17003: u64 = v17001.wrapping_add(v17002);
    let mut v17004: u64 = temari_payload_read_sized::<4>(ctx, v17003);
    let mut v17005: u32 = v17004 as u32;
    let mut v17006: u32 = v17005 ^ 544993339u32;
    let mut v17007: u32 = v16987 ^ 1517682581u32;
    let mut v17008: u32 = v17006 & v17007;
    let mut v17009: u32 = v17008 << 1 as u64;
    let mut v17010: u32 = v17009 & 1839917110u32;
    let mut v17011: u32 = v17008.wrapping_sub(v17010);
    let mut v17012: u32 = v17006.wrapping_add(v17007);
    let mut v17013: u32 = v17012 ^ 4026261417u32;
    let mut v17014: u32 = v17012 << 1 as u64;
    let mut v17015: u32 = v17014 & 3757555538u32;
    let mut v17016: u32 = v17015.wrapping_add(v17013);
    let mut v17017: u32 = v17011 << 1 as u64;
    let mut v17018: u32 = v17017.wrapping_add(3987400758u32);
    let mut v17019: u32 = v17018 ^ 307566536u32;
    let mut v17020: u32 = v17019.wrapping_add(2u32);
    let mut v17021: u32 = v17020 ^ 4290588062u32;
    let mut v17022: u32 = v17016.wrapping_add(v17021);
    let mut v17023: u32 = v17020 << 1 as u64;
    let mut v17024: u32 = v17023 & 4286208828u32;
    let mut v17025: u32 = v17022.wrapping_add(v17024);
    let mut v17026: u32 = v17025 << 1 as u64;
    let mut v17027: u32 = v17026.wrapping_add(546170226u32);
    let mut v17028: u32 = v17027 & 1570761182u32;
    let mut v17029: u32 = v16939 ^ 57u32;
    let mut v17030: u32 = v17029 << 1 as u64;
    let mut v17031: u32 = v17030 & 490u32;
    let mut v17032: u32 = v17029.wrapping_add(1022943221u32);
    let mut v17033: u32 = v17032.wrapping_sub(v17031);
    let mut v17034: u32 = v17033 ^ 381276070u32;
    let mut v17035: u32 = v17034 << 1 as u64;
    let mut v17036: u32 = v17035 & 1141003270u32;
    let mut v17037: u32 = v17034.wrapping_add(1645029891u32);
    let mut v17038: u32 = v17037.wrapping_sub(v17036);
    let mut v17039: u32 = v16977 ^ 572184043u32;
    let mut v17040: u32 = v17039 << 1 as u64;
    let mut v17041: u32 = v17040 & 65802u32;
    let mut v17042: u32 = v17039.wrapping_add(2852997u32);
    let mut v17043: u32 = v17042.wrapping_sub(v17041);
    let mut v17044: u32 = v17038 ^ 1212955188u32;
    let mut v17045: u64 = v17044 as u64;
    let mut v17046: u32 = v17043 ^ 673925188u32;
    let mut v17047: u32 = v17046.wrapping_add(2175613183u32);
    let mut v17048: u32 = v17047 ^ 1063247735u32;
    let mut v17049: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v17050: u64 = v17049
        .wrapping_add(18446744072019234897 as u64);
    let mut v17051: u64 = v17045 << 2 as u64;
    let mut v17052: u64 = v17050.wrapping_add(v17051);
    let mut v17053: u64 = temari_payload_read_sized::<4>(ctx, v17052);
    let mut v17054: u32 = v17053 as u32;
    let mut v17055: u32 = v17047 << 1 as u64;
    let mut v17056: u32 = v17055 & 2126495470u32;
    let mut v17057: u32 = v17056.wrapping_add(v17048);
    let mut v17058: u32 = v17057.wrapping_add(v17054);
    let mut v17059: u32 = v17058 << 1 as u64;
    let mut v17060: u32 = v17059.wrapping_add(2300925728u32);
    let mut v17061: u32 = v17060 & 4131670270u32;
    let mut v17062: u32 = (v16937 as u64 >> 16 as u64)
        as u32;
    let mut v17063: u32 = v17062 & 255u32;
    let mut v17064: u32 = v17063 ^ 179u32;
    let mut v17065: u32 = v17064 << 1 as u64;
    let mut v17066: u32 = v17065 & 336u32;
    let mut v17067: u32 = v17064.wrapping_add(4157657000u32);
    let mut v17068: u32 = v17067.wrapping_sub(v17066);
    let mut v17069: u32 = v17068 ^ 1695977716u32;
    let mut v17070: u32 = v17069 << 1 as u64;
    let mut v17071: u32 = v17070 & 84469344u32;
    let mut v17072: u32 = v17069.wrapping_add(3884217136u32);
    let mut v17073: u32 = v17072.wrapping_sub(v17071);
    let mut v17074: u64 = v17073 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5590, v17074);
    let mut v17076: u32 = v17063 ^ 67u32;
    let mut v17077: u32 = v17076 << 1 as u64;
    let mut v17078: u32 = v17077 & 212u32;
    let mut v17079: u32 = v17076.wrapping_add(7915370u32);
    let mut v17080: u32 = v17079.wrapping_sub(v17078);
    let mut v17081: u32 = v17080 ^ 3786434u32;
    let mut v17082: u32 = v17081 << 1 as u64;
    let mut v17083: u32 = v17082 & 8395514u32;
    let mut v17084: u32 = v17081.wrapping_sub(v17083);
    let mut v17085: u32 = v17084.wrapping_add(1691487613u32);
    let mut v17086: u64 = v17085 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6714, v17086);
    let mut v17088: u32 = v17085 ^ 1687358466u32;
    let mut v17089: u32 = v17088 << 1 as u64;
    let mut v17090: u32 = v17089.wrapping_add(711357224u32);
    let mut v17091: u32 = v17090 & 1312758980u32;
    let mut v17092: u32 = v17088.wrapping_add(2085799926u32);
    let mut v17093: u32 = v17092.wrapping_sub(v17091);
    let mut v17094: u64 = v17093 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v7016, v17094);
    let mut v17096: u32 = (v16937 as u64 >> 24 as u64)
        as u32;
    let mut v17097: u32 = v17096 ^ 184u32;
    let mut v17098: u32 = v17097 << 1 as u64;
    let mut v17099: u32 = v17098.wrapping_add(808u32);
    let mut v17100: u32 = v17099 & 1872u32;
    let mut v17101: u32 = v17100 ^ 1979305983u32;
    let mut v17102: u32 = v17097.wrapping_add(2629769533u32);
    let mut v17103: u32 = v17102.wrapping_add(v17101);
    let mut v17104: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v17105: u32 = v17096 << 2 as u64;
    let mut v17106: u32 = v17105 ^ 980u32;
    let mut v17107: u64 = v17106 as u64;
    let mut v17108: u64 = v17107
        .wrapping_add(18446744071780628166 as u64);
    let mut v17109: u64 = v17108.wrapping_add(v17104);
    let mut v17110: u64 = temari_payload_read_sized::<4>(ctx, v17109);
    let mut v17111: u32 = v17110 as u32;
    let mut v17112: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5711);
    let mut v17113: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v17114: u64 = v17113
        .wrapping_add(18446744072068163553 as u64);
    let mut v17115: u64 = v17112 >> 22 as u64;
    let mut v17116: u64 = v17115 & (1020 as u64);
    let mut v17117: u64 = v17116 ^ (1016 as u64);
    let mut v17118: u64 = v17117.wrapping_add(v17114);
    let mut v17119: u64 = temari_payload_read_sized::<4>(ctx, v17118);
    let mut v17120: u64 = v17119 << 1 as u64;
    let mut v17121: u64 = v17120
        .wrapping_add(1184525914 as u64);
    let mut v17122: u64 = v17121
        & (1412233636 as u64);
    let mut v17123: u64 = v17119.wrapping_sub(v17122);
    let mut v17124: u32 = v17123 as u32;
    let mut v17125: u32 = v17124.wrapping_add(3445863423u32);
    let mut v17126: u32 = v17112 as u32;
    let mut v17127: u32 = v17126 & 255u32;
    let mut v17128: u32 = v17127 ^ 2111831037u32;
    let mut v17129: u32 = v17126 << 1 as u64;
    let mut v17130: u32 = v17129 & 382u32;
    let mut v17131: u32 = v17130 ^ 4u32;
    let mut v17132: u32 = v17131.wrapping_add(v17128);
    let mut v17133: u32 = v17127 ^ 112u32;
    let mut v17134: u32 = v17133 << 1 as u64;
    let mut v17135: u32 = v17134 & 130u32;
    let mut v17136: u32 = v17133.wrapping_add(2204270401u32);
    let mut v17137: u32 = v17136.wrapping_sub(v17135);
    let mut v17138: u32 = v17137 ^ 308969032u32;
    let mut v17139: u32 = v17138 << 1 as u64;
    let mut v17140: u32 = v17139 & 189846u32;
    let mut v17141: u32 = v17138.wrapping_add(2290184907u32);
    let mut v17142: u32 = v17141.wrapping_sub(v17140);
    let mut v17143: u32 = v17142 ^ 428438446u32;
    let mut v17144: u64 = v17143 as u64;
    let mut v17145: u64 = v17144 << 2 as u64;
    let mut v17146: u64 = v17145.wrapping_add(v17050);
    let mut v17147: u64 = temari_payload_read_sized::<4>(ctx, v17146);
    let mut v17148: u32 = v17147 as u32;
    let mut v17149: u32 = v17132.wrapping_add(v17148);
    let mut v17150: u32 = v17149 << 1 as u64;
    let mut v17151: u32 = v17150.wrapping_add(260018318u32);
    let mut v17152: u32 = v17151 & 432056998u32;
    let mut v17153: u32 = (v17126 as u64 >> 16 as u64)
        as u32;
    let mut v17154: u32 = v17153 & 255u32;
    let mut v17155: u32 = v17154 ^ 52u32;
    let mut v17156: u32 = (v17126 as u64 >> 15 as u64)
        as u32;
    let mut v17157: u32 = v17156 & 16u32;
    let mut v17158: u32 = v17155.wrapping_sub(v17157);
    let mut v17159: u32 = v17158.wrapping_add(9946376u32);
    let mut v17160: u32 = v17159 ^ 4183205u32;
    let mut v17161: u32 = v17160 << 1 as u64;
    let mut v17162: u32 = v17161 & 9352u32;
    let mut v17163: u32 = v17160.wrapping_add(289757764u32);
    let mut v17164: u32 = v17163.wrapping_sub(v17162);
    let mut v17165: u32 = (v17126 as u64 >> 8 as u64)
        as u32;
    let mut v17166: u32 = v17165 & 255u32;
    let mut v17167: u32 = v17166 ^ 204u32;
    let mut v17168: u32 = v17167 << 1 as u64;
    let mut v17169: u32 = v17168 & 90u32;
    let mut v17170: u32 = v17167.wrapping_add(930442797u32);
    let mut v17171: u32 = v17170.wrapping_sub(v17169);
    let mut v17172: u32 = v17171 ^ 528344637u32;
    let mut v17173: u32 = v17172 << 1 as u64;
    let mut v17174: u32 = v17173 & 1342243878u32;
    let mut v17175: u32 = v17172.wrapping_add(956805651u32);
    let mut v17176: u32 = v17175.wrapping_sub(v17174);
    let mut v17177: u32 = v17165 & 182u32;
    let mut v17178: u32 = v17177 ^ 36u32;
    let mut v17179: u32 = v17178 << 1 as u64;
    let mut v17180: u32 = v17179 & 300u32;
    let mut v17181: u32 = v17178.wrapping_add(2821892830u32);
    let mut v17182: u32 = v17181.wrapping_sub(v17180);
    let mut v17183: u32 = v17182 ^ 407063370u32;
    let mut v17184: u32 = v17183 << 1 as u64;
    let mut v17185: u32 = v17184 & 4425208u32;
    let mut v17186: u32 = v17183.wrapping_sub(v17185);
    let mut v17187: u32 = v17166 ^ 62u32;
    let mut v17188: u32 = (v17126 as u64 >> 7 as u64)
        as u32;
    let mut v17189: u32 = v17188 & 256u32;
    let mut v17190: u32 = v17187.wrapping_sub(v17189);
    let mut v17191: u32 = v17190.wrapping_add(2615337088u32);
    let mut v17192: u32 = v17191 ^ 1256382724u32;
    let mut v17193: u32 = v17192 << 1 as u64;
    let mut v17194: u32 = v17193 & 2717927902u32;
    let mut v17195: u32 = v17192.wrapping_add(3714999535u32);
    let mut v17196: u32 = v17195.wrapping_sub(v17194);
    let mut v17197: u32 = v17186 << 1 as u64;
    let mut v17198: u32 = v17197.wrapping_add(2656019962u32);
    let mut v17199: u32 = v17198 ^ 4082477217u32;
    let mut v17200: u32 = v17196 ^ 208561435u32;
    let mut v17201: u32 = v17186 << 2 as u64;
    let mut v17202: u32 = v17201.wrapping_add(480201716u32);
    let mut v17203: u32 = v17202 & 468950708u32;
    let mut v17204: u32 = v17203 ^ 424709812u32;
    let mut v17205: u32 = v17200.wrapping_add(4060491941u32);
    let mut v17206: u32 = v17205.wrapping_add(v17199);
    let mut v17207: u32 = v17206.wrapping_add(v17204);
    let mut v17208: u32 = v17198 ^ 22255620u32;
    let mut v17209: u32 = v17208.wrapping_add(2u32);
    let mut v17210: u32 = v17209 ^ 1473773052u32;
    let mut v17211: u32 = v17209 << 1 as u64;
    let mut v17212: u32 = v17211 & 2947546104u32;
    let mut v17213: u32 = v17207 ^ 3723213791u32;
    let mut v17214: u32 = v17207 << 1 as u64;
    let mut v17215: u32 = v17214 & 3151460286u32;
    let mut v17216: u32 = v17210.wrapping_add(3392947749u32);
    let mut v17217: u32 = v17216.wrapping_add(v17212);
    let mut v17218: u32 = v17217.wrapping_add(v17213);
    let mut v17219: u32 = v17218.wrapping_add(v17215);
    let mut v17220: u64 = v17219 as u64;
    let mut v17221: u64 = v17220 << 2 as u64;
    let mut v17222: u64 = v17221.wrapping_add(v17001);
    let mut v17223: u64 = temari_payload_read_sized::<4>(ctx, v17222);
    let mut v17224: u32 = v17223 as u32;
    let mut v17225: u32 = v17164 ^ 300763954u32;
    let mut v17226: u64 = v17225 as u64;
    let mut v17227: u64 = v17226 << 2 as u64;
    let mut v17228: u64 = v17227.wrapping_add(v17114);
    let mut v17229: u64 = temari_payload_read_sized::<4>(ctx, v17228);
    let mut v17230: u32 = v17229 as u32;
    let mut v17231: u32 = v17230 << 1 as u64;
    let mut v17232: u32 = v17231.wrapping_add(1184525914u32);
    let mut v17233: u32 = v17232 & 4225220646u32;
    let mut v17234: u32 = v17230.wrapping_add(557389632u32);
    let mut v17235: u32 = v17234.wrapping_sub(v17233);
    let mut v17236: u32 = v17125 ^ 4064545317u32;
    let mut v17237: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17236 as u64
    } else {
        (v17236 as u64)
            << (8 as u64 & 31 as u64)
            | v17236 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17238: u32 = v17149.wrapping_add(2493521306u32);
    let mut v17239: u32 = v17238.wrapping_sub(v17152);
    let mut v17240: u32 = v17239 ^ 2159351773u32;
    let mut v17241: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17240 as u64
    } else {
        (v17240 as u64)
            << (16 as u64 & 31 as u64)
            | v17240 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17242: u32 = v17235 ^ v17237;
    let mut v17243: u32 = v17176 ^ v17224;
    let mut v17244: u32 = v17243 ^ 1749270394u32;
    let mut v17245: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17244 as u64
    } else {
        (v17244 as u64)
            << (24 as u64 & 31 as u64)
            | v17244 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17246: u32 = v17242 ^ v17241;
    let mut v17247: u32 = v17246 ^ v17245;
    let mut v17248: u64 = temari_payload_read_sized::<8>(ctx, (*s).v928);
    let mut v17249: u32 = v17248 as u32;
    let mut v17250: u32 = v17249 & 4086130909u32;
    let mut v17251: u32 = v17250 ^ 805914776u32;
    let mut v17252: u32 = v17251 << 1 as u64;
    let mut v17253: u32 = v17252 & 101843128u32;
    let mut v17254: u32 = v17251.wrapping_add(54202462u32);
    let mut v17255: u32 = v17254.wrapping_sub(v17253);
    let mut v17256: u32 = v17255 ^ 20674670u32;
    let mut v17257: u32 = v17256 << 1 as u64;
    let mut v17258: u32 = v17257 & 269663944u32;
    let mut v17259: u32 = v17256.wrapping_add(2282348388u32);
    let mut v17260: u32 = v17259.wrapping_sub(v17258);
    let mut v17261: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5585);
    let mut v17262: u32 = v17261 as u32;
    let mut v17263: u32 = v17262 & 4086130909u32;
    let mut v17264: u32 = v17263 ^ 42805312u32;
    let mut v17265: u32 = v17264 << 1 as u64;
    let mut v17266: u32 = v17265 & 537936050u32;
    let mut v17267: u32 = v17264.wrapping_add(276313721u32);
    let mut v17268: u32 = v17267.wrapping_sub(v17266);
    let mut v17269: u32 = v17268 ^ 150476337u32;
    let mut v17270: u32 = v17269 << 1 as u64;
    let mut v17271: u32 = v17270 & 325746964u32;
    let mut v17272: u32 = v17269.wrapping_add(162873482u32);
    let mut v17273: u32 = v17272.wrapping_sub(v17271);
    let mut v17274: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6543);
    let mut v17275: u32 = v17274 as u32;
    let mut v17276: u32 = v17275 ^ 2933251737u32;
    let mut v17277: u32 = v17276 << 1 as u64;
    let mut v17278: u32 = v17277 & 4132602688u32;
    let mut v17279: u32 = v17276.wrapping_add(4213785065u32);
    let mut v17280: u32 = v17279.wrapping_sub(v17278);
    let mut v17281: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6399);
    let mut v17282: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3364);
    let mut v17283: u64 = v17282 ^ v17281;
    let mut v17284: u64 = v17283
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7029, v17284);
    let mut v17286: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5581);
    let mut v17287: u64 = v17286 ^ v17283;
    let mut v17288: u32 = v17287 as u32;
    let mut v17289: u64 = v17287
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5581, v17289);
    let mut v17291: u64 = temari_payload_read_sized::<8>(ctx, (*s).v775);
    let mut v17292: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6408);
    let mut v17293: u64 = v17292 ^ v17291;
    let mut v17294: u32 = v17293 as u32;
    let mut v17295: u64 = v17293
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v775, v17295);
    let mut v17297: u32 = v17288 ^ 1688103041u32;
    let mut v17298: u32 = v17294 ^ 2130641865u32;
    let mut v17299: u32 = v17297.wrapping_add(989534351u32);
    let mut v17300: u32 = v17299.wrapping_add(v17298);
    let mut v17301: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5579);
    let mut v17302: u32 = v17301 as u32;
    let mut v17303: u32 = v17302 << 1 as u64;
    let mut v17304: u32 = v17303 & 220119786u32;
    let mut v17305: u32 = v17302.wrapping_add(110059893u32);
    let mut v17306: u32 = v17305.wrapping_sub(v17304);
    let mut v17307: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6860);
    let mut v17308: u64 = v17307
        ^ (4278172159 as u64);
    let mut v17309: u64 = v17307 << 1 as u64;
    let mut v17310: u64 = v17309
        & (4261377022 as u64);
    let mut v17311: u64 = v17310.wrapping_add(v17308);
    let mut v17312: u32 = v17311 as u32;
    let mut v17313: u32 = v17300 ^ v17306;
    let mut v17314: u32 = v17313 ^ 1014266363u32;
    let mut v17315: u32 = v17314.wrapping_sub(v17312);
    let mut v17316: u32 = v17315.wrapping_add(4278172159u32);
    let mut v17317: u32 = v17316 ^ 3823039071u32;
    let mut v17318: u32 = v17316 << 1 as u64;
    let mut v17319: u32 = v17318 & 3351110846u32;
    let mut v17320: u32 = v17319.wrapping_add(v17317);
    let mut v17321: u32 = v17320.wrapping_add(471928225u32);
    let mut v17322: u64 = temari_payload_read_sized::<4>(ctx, (*s).v693);
    let mut v17323: u32 = v17322 as u32;
    let mut v17324: u32 = v17247 ^ v17323;
    let mut v17325: u64 = v17324 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6543, v17325);
    let mut v17327: u32 = v17324 ^ 96779015u32;
    let mut v17328: u32 = v17327.wrapping_add(1634571735u32);
    let mut v17329: u32 = v17324 ^ v17321;
    let mut v17330: u32 = v17329 ^ 4198188280u32;
    let mut v17331: u32 = v17330.wrapping_add(974167336u32);
    let mut v17332: u32 = v17331 ^ 3320799959u32;
    let mut v17333: u32 = v17320.wrapping_add(776766800u32);
    let mut v17334: u32 = v17333.wrapping_add(v17332);
    let mut v17335: u32 = v17328 ^ v17334;
    let mut v17336: u32 = v17335 ^ v17324;
    let mut v17337: u32 = v17336 ^ 2306713216u32;
    let mut v17338: u32 = v17321.wrapping_add(v17337);
    let mut v17339: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5590);
    let mut v17340: u32 = v17103 ^ v17111;
    let mut v17341: u32 = v17340 ^ v17096;
    let mut v17342: u32 = v17341 ^ 3495534598u32;
    let mut v17343: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17342 as u64
    } else {
        (v17342 as u64)
            << (8 as u64 & 31 as u64)
            | v17342 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17344: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v17345: u64 = v17344
        .wrapping_add(18446744071780628166 as u64);
    let mut v17346: u64 = v17339 << 2 as u64;
    let mut v17347: u64 = v17346
        & (17179869180 as u64);
    let mut v17348: u64 = v17347
        ^ (7869083672 as u64);
    let mut v17349: u64 = v17345.wrapping_add(v17348);
    let mut v17350: u64 = temari_payload_read_sized::<4>(ctx, v17349);
    let mut v17351: u32 = v17350 as u32;
    let mut v17352: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8679);
    let mut v17353: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6714);
    let mut v17354: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7016);
    let mut v17355: u64 = v17353 ^ v17354;
    let mut v17356: u64 = v17355 ^ v17352;
    let mut v17357: u32 = v17356 as u32;
    let mut v17358: u32 = v17058.wrapping_add(3216297999u32);
    let mut v17359: u32 = v17358.wrapping_sub(v17061);
    let mut v17360: u32 = v17359 ^ 3472429343u32;
    let mut v17361: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17360 as u64
    } else {
        (v17360 as u64)
            << (24 as u64 & 31 as u64)
            | v17360 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17362: u32 = v17025.wrapping_add(1058465704u32);
    let mut v17363: u32 = v17362.wrapping_sub(v17028);
    let mut v17364: u32 = v17363 ^ 1102354832u32;
    let mut v17365: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17364 as u64
    } else {
        (v17364 as u64)
            << (16 as u64 & 31 as u64)
            | v17364 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17366: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8844);
    let mut v17367: u32 = v17366 as u32;
    let mut v17368: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6873);
    let mut v17369: u64 = v17368 ^ v17352;
    let mut v17370: u32 = v17369 as u32;
    let mut v17371: u32 = v17370 ^ 382182721u32;
    let mut v17372: u64 = temari_payload_read_sized::<4>(ctx, (*s).v4638);
    let mut v17373: u32 = v17372 as u32;
    let mut v17374: u32 = v17373 ^ 1274530975u32;
    let mut v17375: u64 = temari_payload_read_sized::<8>(ctx, (*s).v687);
    let mut v17376: u32 = v17375 as u32;
    let mut v17377: u32 = v17376 ^ 891084255u32;
    let mut v17378: u32 = v17338 ^ 3585994743u32;
    let mut v17379: u64 = v17378 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v8694, v17379);
    let mut v17381: u32 = v17338 & 3585994743u32;
    let mut v17382: u64 = v17381 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v7893, v17382);
    let mut v17384: u32 = v17378 & 1u32;
    let mut v17385: u64 = v17384 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v7601, v17385);
    let mut v17387: u32 = v17384 << 1 as u64;
    let mut v17388: u32 = v17387 ^ 2u32;
    let mut v17389: u64 = v17388 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v8844, v17389);
    let mut v17391: u32 = v17280 ^ v17260;
    let mut v17392: u32 = v17391 ^ v17273;
    let mut v17393: u32 = v17392 ^ v17367;
    let mut v17394: u32 = v17393 ^ 13921793u32;
    let mut v17395: u64 = temari_payload_read_sized::<4>(ctx, (*s).v761);
    let mut v17396: u32 = v17395 as u32;
    let mut v17397: u32 = v17396 ^ 574029514u32;
    let mut v17398: u32 = v17388 | v17384;
    let mut v17399: u32 = v17398.wrapping_add(2101346302u32);
    let mut v17400: u64 = v17399 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v7016, v17400);
    let mut v17402: u8 = ((v17398 == 1 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v17403: u32 = if v17402 as i32 != 0 {
        v17377
    } else {
        v17394
    };
    let mut v17404: u64 = v17403 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5711, v17404);
    let mut v17406: u32 = if v17402 as i32 != 0 {
        v17374
    } else {
        v17377
    };
    let mut v17407: u64 = v17406 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v687, v17407);
    let mut v17409: u32 = if v17402 as i32 != 0 {
        v17397
    } else {
        v17374
    };
    let mut v17410: u64 = v17409 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v4638, v17410);
    let mut v17412: u32 = if v17402 as i32 != 0 {
        v17394
    } else {
        v17397
    };
    let mut v17413: u64 = v17412 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v761, v17413);
    let mut v17415: u32 = v17361 ^ v17343;
    let mut v17416: u32 = v17415 ^ v17365;
    let mut v17417: u32 = v17416 ^ v17351;
    let mut v17418: u32 = v17417 ^ v17357;
    let mut v17419: u32 = v17418 ^ 1444300626u32;
    let mut v17420: u32 = if v17402 as i32 != 0 {
        v17419
    } else {
        v17371
    };
    let mut v17421: u64 = v17420 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6784, v17421);
    let mut v17423: u64 = temari_payload_read_sized::<4>(ctx, (*s).v8664);
    let mut v17424: u64 = v17423 ^ v17352;
    let mut v17425: u32 = v17424 as u32;
    let mut v17426: u64 = temari_payload_read_sized::<8>(ctx, (*s).v683);
    let mut v17427: u64 = v17426 ^ v17352;
    let mut v17428: u32 = v17427 as u32;
    let mut v17429: u32 = v17425 ^ 2614354377u32;
    let mut v17430: u32 = v17428 ^ 325583656u32;
    let mut v17431: u32 = if v17402 as i32 != 0 {
        v17371
    } else {
        v17430
    };
    let mut v17432: u64 = v17431 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6873, v17432);
    let mut v17434: u32 = if v17402 as i32 != 0 {
        v17429
    } else {
        v17419
    };
    let mut v17435: u64 = v17434 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6714, v17435);
    let mut v17437: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6538);
    let mut v17438: u64 = v17437
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v928, v17438);
    let mut v17440: u32 = v17437 as u32;
    let mut v17441: u32 = v17440 & 255u32;
    let mut v17442: u64 = v17437 << 1 as u64;
    let mut v17443: u64 = v17442
        & (4294967294 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5590, v17443);
    let mut v17445: u64 = v17437 >> 8 as u64;
    let mut v17446: u64 = v17445 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6538, v17446);
    let mut v17448: u32 = if v17402 as i32 != 0 {
        v17430
    } else {
        v17429
    };
    let mut v17449: u64 = v17448 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v683, v17449);
    let mut v17451: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6573);
    let mut v17452: u32 = v17451 as u32;
    let mut v17453: u32 = v17452 ^ 252u32;
    let mut v17454: u32 = v17453 << 1 as u64;
    let mut v17455: u32 = v17454 & 244u32;
    let mut v17456: u32 = v17453.wrapping_add(456752250u32);
    let mut v17457: u32 = v17456.wrapping_sub(v17455);
    let mut v17458: u32 = v17452 ^ 78u32;
    let mut v17459: u32 = v17458 << 1 as u64;
    let mut v17460: u32 = v17459 & 330u32;
    let mut v17461: u32 = v17458.wrapping_add(952331429u32);
    let mut v17462: u32 = v17461.wrapping_sub(v17460);
    let mut v17463: u32 = v17462 ^ 409332885u32;
    let mut v17464: u32 = v17463 << 1 as u64;
    let mut v17465: u32 = v17464 & 855772u32;
    let mut v17466: u32 = v17463.wrapping_add(1414963054u32);
    let mut v17467: u32 = v17466.wrapping_sub(v17465);
    let mut v17468: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6548);
    let mut v17469: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v17470: u64 = v17469
        .wrapping_add(18446744073675450582 as u64);
    let mut v17471: u64 = v17468 << 2 as u64;
    let mut v17472: u64 = v17471
        & (17179869180 as u64);
    let mut v17473: u64 = v17472 ^ (944 as u64);
    let mut v17474: u64 = v17473.wrapping_add(v17470);
    let mut v17475: u64 = temari_payload_read_sized::<4>(ctx, v17474);
    let mut v17476: u64 = v17475 ^ v17468;
    let mut v17477: u32 = v17475 as u32;
    let mut v17478: u32 = (v17477 as u64 >> 26 as u64)
        as u32;
    let mut v17479: u32 = v17476 as u32;
    let mut v17480: u32 = v17479 << 6 as u64;
    let mut v17481: u32 = v17480 ^ 1776574656u32;
    let mut v17482: u32 = v17481 << 1 as u64;
    let mut v17483: u32 = v17482 & 2229003520u32;
    let mut v17484: u32 = v17481.wrapping_add(1114501791u32);
    let mut v17485: u32 = v17484.wrapping_sub(v17483);
    let mut v17486: u32 = v17485 & 3221225472u32;
    let mut v17487: u32 = v17486 ^ 1677762560u32;
    let mut v17488: u32 = v17487.wrapping_add(4241767432u32);
    let mut v17489: u32 = v17488 & 3221225472u32;
    let mut v17490: u32 = v17489 | v17478;
    let mut v17491: u32 = v17490 ^ 10u32;
    let mut v17492: u32 = v17491 & 1073741886u32;
    let mut v17493: u32 = v17478 & 16u32;
    let mut v17494: u32 = v17492 ^ v17493;
    let mut v17495: u32 = v17491.wrapping_add(2004746030u32);
    let mut v17496: u32 = v17494 << 1 as u64;
    let mut v17497: u32 = v17495.wrapping_sub(v17496);
    let mut v17498: u32 = v17482 & 721307520u32;
    let mut v17499: u32 = v17481.wrapping_add(360653778u32);
    let mut v17500: u32 = v17499.wrapping_sub(v17498);
    let mut v17501: u32 = v17500 & 1073741760u32;
    let mut v17502: u32 = v17501 ^ 140985728u32;
    let mut v17503: u32 = v17502 << 1 as u64;
    let mut v17504: u32 = v17503 & 1038233344u32;
    let mut v17505: u32 = v17502.wrapping_add(519116733u32);
    let mut v17506: u32 = v17505.wrapping_sub(v17504);
    let mut v17507: u32 = v17506 ^ 49378797u32;
    let mut v17508: u32 = v17507 << 1 as u64;
    let mut v17509: u32 = v17508 & 46798848u32;
    let mut v17510: u32 = v17507.wrapping_add(23399459u32);
    let mut v17511: u32 = v17510.wrapping_sub(v17509);
    let mut v17512: u32 = v17511 ^ 8194099u32;
    let mut v17513: u32 = v17497 ^ 2004746030u32;
    let mut v17514: u32 = v17513 | v17512;
    let mut v17515: u32 = v17514 << 1 as u64;
    let mut v17516: u32 = v17515 & 481936554u32;
    let mut v17517: u32 = v17514.wrapping_add(240968277u32);
    let mut v17518: u32 = v17517.wrapping_sub(v17516);
    let mut v17519: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6584);
    let mut v17520: u32 = v17519 as u32;
    let mut v17521: u32 = v17520 ^ 133u32;
    let mut v17522: u32 = v17521 << 1 as u64;
    let mut v17523: u32 = v17522 & 184u32;
    let mut v17524: u32 = v17521.wrapping_add(320224348u32);
    let mut v17525: u32 = v17524.wrapping_sub(v17523);
    let mut v17526: u32 = v17525 ^ 18233694u32;
    let mut v17527: u32 = v17526 << 1 as u64;
    let mut v17528: u32 = v17527 & 3914u32;
    let mut v17529: u32 = v17526.wrapping_add(1082478501u32);
    let mut v17530: u32 = v17529.wrapping_sub(v17528);
    let mut v17531: u32 = v17520 ^ 95u32;
    let mut v17532: u32 = v17531 << 1 as u64;
    let mut v17533: u32 = v17532 & 294u32;
    let mut v17534: u32 = v17531.wrapping_add(3505117331u32);
    let mut v17535: u32 = v17534.wrapping_sub(v17533);
    let mut v17536: u32 = v17535 ^ 1416566871u32;
    let mut v17537: u32 = v17536 << 1 as u64;
    let mut v17538: u32 = v17537 & 562754u32;
    let mut v17539: u32 = v17536.wrapping_add(3244186401u32);
    let mut v17540: u32 = v17539.wrapping_sub(v17538);
    let mut v17541: u32 = v17530 ^ 1384466988u32;
    let mut v17542: u32 = v17541.wrapping_add(2175613183u32);
    let mut v17543: u32 = v17542 ^ 1610610687u32;
    let mut v17544: u32 = v17540 ^ 1171954666u32;
    let mut v17545: u64 = v17544 as u64;
    let mut v17546: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v17547: u64 = v17546
        .wrapping_add(18446744072019234897 as u64);
    let mut v17548: u64 = v17545 << 2 as u64;
    let mut v17549: u64 = v17548.wrapping_add(v17547);
    let mut v17550: u64 = temari_payload_read_sized::<4>(ctx, v17549);
    let mut v17551: u32 = v17550 as u32;
    let mut v17552: u32 = v17543.wrapping_add(v17551);
    let mut v17553: u32 = v17542 << 1 as u64;
    let mut v17554: u32 = v17553 & 3221221374u32;
    let mut v17555: u32 = v17552.wrapping_add(v17554);
    let mut v17556: u32 = v17555 << 1 as u64;
    let mut v17557: u32 = v17556.wrapping_add(1206199824u32);
    let mut v17558: u32 = v17557 & 4214534220u32;
    let mut v17559: u32 = v17457 ^ 53553786u32;
    let mut v17560: u32 = v17559 << 1 as u64;
    let mut v17561: u32 = v17560 & 805349952u32;
    let mut v17562: u32 = v17559.wrapping_add(2091152672u32);
    let mut v17563: u32 = v17562.wrapping_sub(v17561);
    let mut v17564: u32 = v17563 ^ 1689002794u32;
    let mut v17565: u64 = v17564 as u64;
    let mut v17566: u64 = v17565 << 2 as u64;
    let mut v17567: u64 = v17566.wrapping_add(v17470);
    let mut v17568: u64 = temari_payload_read_sized::<4>(ctx, v17567);
    let mut v17569: u32 = v17568 as u32;
    let mut v17570: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6639);
    let mut v17571: u32 = v17570 as u32;
    let mut v17572: u32 = v17571 ^ 117u32;
    let mut v17573: u32 = v17572 << 1 as u64;
    let mut v17574: u32 = v17573 & 44u32;
    let mut v17575: u32 = v17572.wrapping_add(104701462u32);
    let mut v17576: u32 = v17575.wrapping_sub(v17574);
    let mut v17577: u32 = v17576 ^ 41292382u32;
    let mut v17578: u32 = v17577 << 1 as u64;
    let mut v17579: u32 = v17578 & 8455560u32;
    let mut v17580: u32 = v17577.wrapping_add(149213892u32);
    let mut v17581: u32 = v17580.wrapping_sub(v17579);
    let mut v17582: u32 = v17571 ^ 123u32;
    let mut v17583: u32 = v17582 << 1 as u64;
    let mut v17584: u32 = v17583 & 4294967174u32;
    let mut v17585: u32 = v17582.wrapping_add(2207256259u32);
    let mut v17586: u32 = v17585.wrapping_sub(v17584);
    let mut v17587: u32 = v17586 ^ 11553991u32;
    let mut v17588: u32 = v17587 << 1 as u64;
    let mut v17589: u32 = v17588 & 71304014u32;
    let mut v17590: u32 = v17587.wrapping_add(2389093799u32);
    let mut v17591: u32 = v17590.wrapping_sub(v17589);
    let mut v17592: u32 = v17581 ^ 212819672u32;
    let mut v17593: u64 = v17592 as u64;
    let mut v17594: u32 = v17591 ^ 222752679u32;
    let mut v17595: u32 = v17594.wrapping_add(2175613183u32);
    let mut v17596: u32 = v17595 ^ 734608831u32;
    let mut v17597: u64 = v17593 << 2 as u64;
    let mut v17598: u64 = v17597.wrapping_add(v17547);
    let mut v17599: u64 = temari_payload_read_sized::<4>(ctx, v17598);
    let mut v17600: u32 = v17599 as u32;
    let mut v17601: u32 = v17596.wrapping_add(v17600);
    let mut v17602: u32 = v17595 << 1 as u64;
    let mut v17603: u32 = v17602 & 1469217662u32;
    let mut v17604: u32 = v17601.wrapping_add(v17603);
    let mut v17605: u32 = v17604 << 1 as u64;
    let mut v17606: u32 = v17605.wrapping_add(2958203536u32);
    let mut v17607: u32 = v17606 & 2472523428u32;
    let mut v17608: u32 = v17467 ^ v17569;
    let mut v17609: u32 = v17608 ^ 3434705244u32;
    let mut v17610: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17609 as u64
    } else {
        (v17609 as u64)
            << (24 as u64 & 31 as u64)
            | v17609 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17611: u32 = v17604.wrapping_add(2715363482u32);
    let mut v17612: u32 = v17611.wrapping_sub(v17607);
    let mut v17613: u32 = v17555.wrapping_add(2710367022u32);
    let mut v17614: u32 = v17613.wrapping_sub(v17558);
    let mut v17615: u32 = v17614 ^ 2229400317u32;
    let mut v17616: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17615 as u64
    } else {
        (v17615 as u64)
            << (16 as u64 & 31 as u64)
            | v17615 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17617: u32 = v17518 ^ 4074859778u32;
    let mut v17618: u32 = (if 2 as u64
        & 31 as u64 == 0 as u64
    {
        v17617 as u64
    } else {
        (v17617 as u64)
            << (2 as u64 & 31 as u64)
            | v17617 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        2 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17619: u64 = temari_payload_read_sized::<4>(ctx, (*s).v900);
    let mut v17620: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5727);
    let mut v17621: u32 = v17620 as u32;
    let mut v17622: u64 = v17620 ^ v17619;
    let mut v17623: u32 = v17622 as u32;
    let mut v17624: u32 = v17623 ^ 3176958765u32;
    let mut v17625: u64 = v17624 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v900, v17625);
    let mut v17627: u32 = v17610 ^ v17621;
    let mut v17628: u32 = v17627 ^ v17616;
    let mut v17629: u32 = v17628 ^ v17612;
    let mut v17630: u32 = v17629 ^ v17618;
    let mut v17631: u32 = v17630 ^ 1062311300u32;
    let mut v17632: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7016);
    let mut v17633: u64 = v17632
        & (4294967295 as u64);
    let mut v17634: u8 = ((v17633
        == (2101346303 as u64)) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v17635: u32 = if v17634 as i32 != 0 {
        v17624
    } else {
        v17631
    };
    let mut v17636: u64 = v17635 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6639, v17636);
    let mut v17638: u32 = (v17440 as u64 >> 16 as u64)
        as u32;
    let mut v17639: u32 = v17638 & 255u32;
    let mut v17640: u32 = v17639 ^ 53u32;
    let mut v17641: u32 = v17640 << 1 as u64;
    let mut v17642: u32 = v17641 & 240u32;
    let mut v17643: u32 = v17640.wrapping_add(4286873976u32);
    let mut v17644: u32 = v17643.wrapping_sub(v17642);
    let mut v17645: u32 = v17644 ^ 2009907579u32;
    let mut v17646: u32 = v17645 << 1 as u64;
    let mut v17647: u32 = v17646 & 9438122u32;
    let mut v17648: u32 = v17645.wrapping_add(644809173u32);
    let mut v17649: u32 = v17648.wrapping_sub(v17647);
    let mut v17650: u32 = v17639 ^ 521133676u32;
    let mut v17651: u32 = v17649 << 2 as u64;
    let mut v17652: u32 = v17651 ^ 3097298108u32;
    let mut v17653: u64 = v17652 as u64;
    let mut v17654: u64 = v17547.wrapping_add(v17653);
    let mut v17655: u64 = temari_payload_read_sized::<4>(ctx, v17654);
    let mut v17656: u32 = v17655 as u32;
    let mut v17657: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6538);
    let mut v17658: u32 = v17657 as u32;
    let mut v17659: u32 = v17658 ^ 54u32;
    let mut v17660: u32 = v17659 << 1 as u64;
    let mut v17661: u32 = v17660 & 124u32;
    let mut v17662: u32 = v17659.wrapping_add(1340341310u32);
    let mut v17663: u32 = v17662.wrapping_sub(v17661);
    let mut v17664: u32 = (v17440 as u64 >> 15 as u64)
        as u32;
    let mut v17665: u32 = v17664 & 508u32;
    let mut v17666: u32 = v17665 ^ 292u32;
    let mut v17667: u32 = v17666.wrapping_add(v17650);
    let mut v17668: u32 = v17667.wrapping_add(v17656);
    let mut v17669: u32 = v17668 << 1 as u64;
    let mut v17670: u32 = v17669.wrapping_add(1293928976u32);
    let mut v17671: u32 = v17670 & 1897561346u32;
    let mut v17672: u32 = v17441 ^ 58u32;
    let mut v17673: u32 = v17672 << 1 as u64;
    let mut v17674: u32 = v17673 & 348u32;
    let mut v17675: u32 = v17672.wrapping_add(3133102u32);
    let mut v17676: u32 = v17675.wrapping_sub(v17674);
    let mut v17677: u32 = v17676 ^ 1023668u32;
    let mut v17678: u32 = v17677 << 1 as u64;
    let mut v17679: u32 = v17678 & 4195850u32;
    let mut v17680: u32 = v17677.wrapping_add(488933125u32);
    let mut v17681: u32 = v17680.wrapping_sub(v17679);
    let mut v17682: u64 = temari_payload_read_sized::<8>(ctx, (*s).v928);
    let mut v17683: u32 = v17682 as u32;
    let mut v17684: u32 = (v17683 as u64 >> 24 as u64)
        as u32;
    let mut v17685: u32 = v17684 ^ 2145361550u32;
    let mut v17686: u32 = (v17440 as u64 >> 23 as u64)
        as u32;
    let mut v17687: u32 = v17686 & 506u32;
    let mut v17688: u32 = v17687 ^ 226u32;
    let mut v17689: u32 = v17688.wrapping_add(2149605635u32);
    let mut v17690: u32 = v17689.wrapping_add(v17685);
    let mut v17691: u64 = v17690 as u64;
    let mut v17692: u64 = v17691
        .wrapping_mul(2863311531 as u64);
    let mut v17693: u64 = v17692 >> 33 as u64;
    let mut v17694: u32 = v17693 as u32;
    let mut v17695: u32 = v17694 & 2147483640u32;
    let mut v17696: u32 = v17695.wrapping_mul(4294967293u32);
    let mut v17697: u32 = v17696.wrapping_add(v17690);
    let mut v17698: u64 = v17438
        ^ (1879048192 as u64);
    let mut v17699: u64 = v17698
        .wrapping_mul(2863311531 as u64);
    let mut v17700: u64 = v17699 >> 60 as u64;
    let mut v17701: u32 = v17700 as u32;
    let mut v17702: u32 = v17701.wrapping_mul(24u32);
    let mut v17703: u32 = v17701 << 4 as u64;
    let mut v17704: u32 = v17703 & 16u32;
    let mut v17705: u32 = v17702.wrapping_sub(v17704);
    let mut v17706: u32 = v17441 ^ 4225664359u32;
    let mut v17707: u32 = v17681 ^ 486856603u32;
    let mut v17708: u64 = v17707 as u64;
    let mut v17709: u64 = v17708 << 2 as u64;
    let mut v17710: u64 = v17709.wrapping_add(v17547);
    let mut v17711: u64 = temari_payload_read_sized::<4>(ctx, v17710);
    let mut v17712: u32 = v17711 as u32;
    let mut v17713: u32 = v17706.wrapping_add(v17712);
    let mut v17714: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5590);
    let mut v17715: u32 = v17714 as u32;
    let mut v17716: u32 = v17715 & 270u32;
    let mut v17717: u32 = v17716 ^ 256u32;
    let mut v17718: u32 = v17713.wrapping_add(v17717);
    let mut v17719: u32 = v17697 ^ 400159726u32;
    let mut v17720: u32 = v17705.wrapping_add(139u32);
    let mut v17721: u32 = v17720 & 248u32;
    let mut v17722: u32 = v17721 ^ 2143022583u32;
    let mut v17723: u32 = v17697 << 1 as u64;
    let mut v17724: u32 = v17723 & 28u32;
    let mut v17725: u32 = v17720 << 1 as u64;
    let mut v17726: u32 = v17725 & 240u32;
    let mut v17727: u32 = v17726 ^ 16u32;
    let mut v17728: u32 = v17727.wrapping_add(v17722);
    let mut v17729: u32 = v17728.wrapping_add(v17719);
    let mut v17730: u32 = v17729.wrapping_add(v17724);
    let mut v17731: u32 = v17730 << 1 as u64;
    let mut v17732: u32 = v17731.wrapping_add(3503570214u32);
    let mut v17733: u32 = v17732 & 3452229854u32;
    let mut v17734: u32 = v17730.wrapping_sub(v17733);
    let mut v17735: u32 = v17734.wrapping_add(3477900034u32);
    let mut v17736: u32 = v17735 ^ 1726114865u32;
    let mut v17737: u64 = v17736 as u64;
    let mut v17738: u32 = v17735 ^ 1726114927u32;
    let mut v17739: u32 = v17738.wrapping_add(2175613183u32);
    let mut v17740: u32 = v17739 ^ 201152861u32;
    let mut v17741: u64 = v17737 << 2 as u64;
    let mut v17742: u64 = v17741.wrapping_add(v17547);
    let mut v17743: u64 = temari_payload_read_sized::<4>(ctx, v17742);
    let mut v17744: u32 = v17743 as u32;
    let mut v17745: u32 = v17740.wrapping_add(v17744);
    let mut v17746: u32 = v17718 << 1 as u64;
    let mut v17747: u32 = v17746.wrapping_add(327318782u32);
    let mut v17748: u32 = v17747 & 1930546214u32;
    let mut v17749: u32 = v17739 << 1 as u64;
    let mut v17750: u32 = v17749 & 402305722u32;
    let mut v17751: u32 = v17745.wrapping_add(v17750);
    let mut v17752: u32 = v17751 << 1 as u64;
    let mut v17753: u32 = v17752.wrapping_add(4025115476u32);
    let mut v17754: u32 = v17753 & 3954662266u32;
    let mut v17755: u32 = v17658 ^ 178u32;
    let mut v17756: u32 = v17755 << 1 as u64;
    let mut v17757: u32 = v17756 & 126u32;
    let mut v17758: u32 = v17755.wrapping_add(114671935u32);
    let mut v17759: u32 = v17758.wrapping_sub(v17757);
    let mut v17760: u32 = v17759 ^ 173399549u32;
    let mut v17761: u32 = v17760 << 1 as u64;
    let mut v17762: u32 = v17761 & 268447188u32;
    let mut v17763: u32 = v17760.wrapping_add(1247647466u32);
    let mut v17764: u32 = v17763.wrapping_sub(v17762);
    let mut v17765: u32 = v17663 ^ 111378000u32;
    let mut v17766: u32 = v17765 << 1 as u64;
    let mut v17767: u32 = v17766 & 41945212u32;
    let mut v17768: u32 = v17765.wrapping_add(335295550u32);
    let mut v17769: u32 = v17768.wrapping_sub(v17767);
    let mut v17770: u32 = v17769 ^ 1522316936u32;
    let mut v17771: u64 = v17770 as u64;
    let mut v17772: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v17773: u64 = v17772
        .wrapping_add(18446744073675450582 as u64);
    let mut v17774: u64 = v17771 << 2 as u64;
    let mut v17775: u64 = v17774.wrapping_add(v17773);
    let mut v17776: u64 = temari_payload_read_sized::<4>(ctx, v17775);
    let mut v17777: u32 = v17776 as u32;
    let mut v17778: u32 = v17718.wrapping_add(1128932498u32);
    let mut v17779: u32 = v17778.wrapping_sub(v17748);
    let mut v17780: u32 = v17779 ^ 4291511045u32;
    let mut v17781: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17780 as u64
    } else {
        (v17780 as u64)
            << (16 as u64 & 31 as u64)
            | v17780 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17782: u32 = v17668.wrapping_add(522003337u32);
    let mut v17783: u32 = v17782.wrapping_sub(v17671);
    let mut v17784: u32 = v17764 ^ v17777;
    let mut v17785: u32 = v17784 ^ 4028135038u32;
    let mut v17786: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17785 as u64
    } else {
        (v17785 as u64)
            << (24 as u64 & 31 as u64)
            | v17785 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17787: u32 = v17751.wrapping_add(3989888871u32);
    let mut v17788: u32 = v17787.wrapping_sub(v17754);
    let mut v17789: u32 = v17788 ^ 3911727563u32;
    let mut v17790: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17789 as u64
    } else {
        (v17789 as u64)
            << (8 as u64 & 31 as u64)
            | v17789 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17791: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5727);
    let mut v17792: u32 = v17791 as u32;
    let mut v17793: u32 = v17783 ^ v17786;
    let mut v17794: u32 = v17793 ^ v17781;
    let mut v17795: u32 = v17794 ^ v17790;
    let mut v17796: u32 = v17795 ^ v17792;
    let mut v17797: u32 = v17796 ^ 3123918123u32;
    let mut v17798: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7016);
    let mut v17799: u64 = v17798
        & (4294967295 as u64);
    let mut v17800: u8 = ((v17799
        == (2101346303 as u64)) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v17801: u32 = if v17800 as i32 != 0 {
        v17631
    } else {
        v17797
    };
    let mut v17802: u64 = v17801 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6548, v17802);
    let mut v17804: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6629);
    let mut v17805: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v17806: u64 = v17805
        .wrapping_add(18446744072068163553 as u64);
    let mut v17807: u64 = v17804 << 2 as u64;
    let mut v17808: u64 = v17807 & (1020 as u64);
    let mut v17809: u64 = v17808 ^ (268 as u64);
    let mut v17810: u64 = v17806.wrapping_add(v17809);
    let mut v17811: u64 = temari_payload_read_sized::<4>(ctx, v17810);
    let mut v17812: u64 = v17804 >> 24 as u64;
    let mut v17813: u64 = v17812 & (255 as u64);
    let mut v17814: u64 = v17813 << 2 as u64;
    let mut v17815: u64 = v17814 ^ (16 as u64);
    let mut v17816: u64 = v17815.wrapping_add(v17773);
    let mut v17817: u64 = temari_payload_read_sized::<4>(ctx, v17816);
    let mut v17818: u32 = v17817 as u32;
    let mut v17819: u32 = v17818 << 1 as u64;
    let mut v17820: u32 = v17819 & 4096u32;
    let mut v17821: u32 = v17818 & 2048u32;
    let mut v17822: u8 = ((v17821 == v17820) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v17823: u32 = v17813 as u32;
    let mut v17824: u64 = v17811 << 1 as u64;
    let mut v17825: u64 = v17824
        .wrapping_add(1184525914 as u64);
    let mut v17826: u64 = v17825
        & (1146150424 as u64);
    let mut v17827: u64 = v17811.wrapping_sub(v17826);
    let mut v17828: u32 = v17827 as u32;
    let mut v17829: u32 = v17828.wrapping_add(3312821817u32);
    let mut v17830: u32 = v17829 ^ 958283229u32;
    let mut v17831: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v17830 as u64
    } else {
        (v17830 as u64)
            << (16 as u64 & 31 as u64)
            | v17830 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17832: u32 = v17818 ^ 544993339u32;
    let mut v17833: u32 = (if v17822 as i32 != 0 {
        4096 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v17834: u32 = v17833.wrapping_add(v17832);
    let mut v17835: u32 = v17834 << 1 as u64;
    let mut v17836: u32 = v17835.wrapping_add(4294963200u32);
    let mut v17837: u32 = v17836 & 3352395862u32;
    let mut v17838: u32 = v17834.wrapping_add(1676195883u32);
    let mut v17839: u32 = v17838.wrapping_sub(v17837);
    let mut v17840: u32 = v17804 as u32;
    let mut v17841: u32 = (v17840 as u64 >> 16 as u64)
        as u32;
    let mut v17842: u32 = v17841 & 255u32;
    let mut v17843: u32 = v17842 ^ 8u32;
    let mut v17844: u32 = (v17840 as u64 >> 8 as u64)
        as u32;
    let mut v17845: u32 = v17844 & 255u32;
    let mut v17846: u32 = (v17840 as u64 >> 15 as u64)
        as u32;
    let mut v17847: u32 = v17846 & 2u32;
    let mut v17848: u32 = v17845 ^ 45u32;
    let mut v17849: u32 = v17848 << 1 as u64;
    let mut v17850: u32 = v17849 & 508u32;
    let mut v17851: u32 = v17848.wrapping_add(24852478u32);
    let mut v17852: u32 = v17851.wrapping_sub(v17850);
    let mut v17853: u32 = v17845 ^ 204u32;
    let mut v17854: u32 = v17853 << 1 as u64;
    let mut v17855: u32 = v17854 & 304u32;
    let mut v17856: u32 = v17853.wrapping_add(927317144u32);
    let mut v17857: u32 = v17856.wrapping_sub(v17855);
    let mut v17858: u32 = v17857 ^ 324876697u32;
    let mut v17859: u32 = v17858 << 1 as u64;
    let mut v17860: u32 = v17859 & 1116704u32;
    let mut v17861: u32 = v17858.wrapping_sub(v17860);
    let mut v17862: u32 = v17861.wrapping_add(1269531920u32);
    let mut v17863: u32 = v17862 ^ 1874002076u32;
    let mut v17864: u32 = v17863 << 1 as u64;
    let mut v17865: u32 = v17864.wrapping_add(711357224u32);
    let mut v17866: u32 = v17865 & 863815116u32;
    let mut v17867: u32 = v17863.wrapping_add(1861327994u32);
    let mut v17868: u32 = v17867.wrapping_sub(v17866);
    let mut v17869: u32 = v17852 ^ 15425210u32;
    let mut v17870: u32 = v17869 << 1 as u64;
    let mut v17871: u32 = v17870 & 16835142u32;
    let mut v17872: u32 = v17869.wrapping_add(686354723u32);
    let mut v17873: u32 = v17872.wrapping_sub(v17871);
    let mut v17874: u32 = v17873 ^ 695769158u32;
    let mut v17875: u64 = v17874 as u64;
    let mut v17876: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    (*s).v17877 = v17876
        .wrapping_add(18446744071780628166 as u64);
    let mut v17878: u64 = v17875 << 2 as u64;
    let mut v17879: u64 = v17878.wrapping_add((*s).v17877);
    let mut v17880: u64 = temari_payload_read_sized::<4>(ctx, v17879);
    let mut v17881: u32 = v17880 as u32;
    let mut v17882: u32 = v17843.wrapping_sub(v17847);
    let mut v17883: u32 = v17882.wrapping_add(1366841857u32);
    let mut v17884: u32 = v17883 ^ 299769409u32;
    let mut v17885: u32 = v17884 << 1 as u64;
    let mut v17886: u32 = v17885 & 2164296124u32;
    let mut v17887: u32 = v17884.wrapping_add(1254718686u32);
    let mut v17888: u32 = v17887.wrapping_sub(v17886);
    let mut v17889: u32 = v17842 ^ 108u32;
    let mut v17890: u32 = v17889 << 1 as u64;
    let mut v17891: u32 = v17890 & 482u32;
    let mut v17892: u32 = v17889.wrapping_add(1155120881u32);
    let mut v17893: u32 = v17892.wrapping_sub(v17891);
    let mut v17894: u32 = v17893 ^ 653310693u32;
    let mut v17895: u32 = v17894 << 1 as u64;
    let mut v17896: u32 = v17895 & 1146097366u32;
    let mut v17897: u32 = v17894.wrapping_add(917018475u32);
    let mut v17898: u32 = v17897.wrapping_sub(v17896);
    let mut v17899: u32 = v17898 ^ 1417778045u32;
    let mut v17900: u64 = v17899 as u64;
    let mut v17901: u64 = v17900 << 2 as u64;
    let mut v17902: u64 = v17901.wrapping_add(v17773);
    let mut v17903: u64 = temari_payload_read_sized::<4>(ctx, v17902);
    let mut v17904: u32 = v17839 ^ v17823;
    let mut v17905: u32 = v17904 ^ 4091591741u32;
    let mut v17906: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v17905 as u64
    } else {
        (v17905 as u64)
            << (8 as u64 & 31 as u64)
            | v17905 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17907: u32 = v17868 ^ v17881;
    let mut v17908: u32 = v17907 ^ v17862;
    let mut v17909: u32 = v17908 ^ 4121853136u32;
    let mut v17910: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v17909 as u64
    } else {
        (v17909 as u64)
            << (24 as u64 & 31 as u64)
            | v17909 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v17911: u64 = v17791 ^ v17903;
    let mut v17912: u32 = v17911 as u32;
    let mut v17913: u32 = v17888 ^ v17912;
    let mut v17914: u32 = v17913 ^ v17831;
    let mut v17915: u32 = v17914 ^ v17906;
    let mut v17916: u32 = v17915 ^ v17910;
    let mut v17917: u32 = v17916 ^ 406899338u32;
    let mut v17918: u64 = temari_payload_read_sized::<4>(ctx, (*s).v900);
    let mut v17919: u32 = v17918 as u32;
    let mut v17920: u32 = if v17800 as i32 != 0 {
        v17917
    } else {
        v17919
    };
    let mut v17921: u64 = v17920 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v900, v17921);
    let mut v17923: u32 = if v17800 as i32 != 0 {
        v17797
    } else {
        v17917
    };
    let mut v17924: u64 = v17923 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5590, v17924);
    let mut v17926: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5065);
    let mut v17927: u32 = v17926 as u32;
    let mut v17928: u32 = v17927 ^ 1518044493u32;
    let mut v17929: u32 = v17928 & 4094370699u32;
    let mut v17930: u32 = v17928 << 1 as u64;
    let mut v17931: u32 = v17930 & 3222405140u32;
    let mut v17932: u32 = v17929.wrapping_add(1613322254u32);
    let mut v17933: u32 = v17932.wrapping_sub(v17931);
    let mut v17934: u32 = v17928 & 4094370707u32;
    let mut v17935: u32 = v17934 ^ v17933;
    let mut v17936: u32 = v17935 ^ 807557383u32;
    let mut v17937: u32 = v17936 << 1 as u64;
    let mut v17938: u32 = v17937 & 24u32;
    let mut v17939: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6391);
    let mut v17940: u64 = v17939
        & (4294967295 as u64);
    let mut v17941: u64 = v17940
        ^ (2980311087 as u64);
    let mut v17942: u32 = v17936.wrapping_add(28u32);
    let mut v17943: u32 = v17942.wrapping_sub(v17938);
    let mut v17944: u32 = v17943 & 31u32;
    let mut v17945: u32 = v17944 ^ 29u32;
    let mut v17946: u64 = v17945 as u64;
    let mut v17947: u64 = v17941 >> v17946;
    let mut v17948: u64 = v17947 << 1 as u64;
    let mut v17949: u64 = v17948
        & (3450530474 as u64);
    let mut v17950: u64 = v17947
        .wrapping_add(1725265237 as u64);
    let mut v17951: u64 = v17950.wrapping_sub(v17949);
    let mut v17952: u64 = v17951
        & (4294967295 as u64);
    let mut v17953: u64 = v17952
        ^ (1725265237 as u64);
    let mut v17954: u32 = v17944 ^ 5u32;
    let mut v17955: u64 = v17954 as u64;
    let mut v17956: u64 = v17953 >> v17955;
    let mut v17957: u8 = v17956 as u8;
    let mut v17958: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6386);
    let mut v17959: u64 = v17958
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v928, v17959);
    let mut v17961: u64 = v17958 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5727, v17961);
    let mut v17963: u32 = v17958 as u32;
    let mut v17964: u32 = (v17963 as u64 >> 8 as u64)
        as u32;
    let mut v17965: u32 = v17964 & 255u32;
    let mut v17966: u32 = v17939 as u32;
    let mut v17967: u32 = v17966 & 255u32;
    let mut v17968: u32 = (v17966 as u64 >> 8 as u64)
        as u32;
    let mut v17969: u32 = v17968 & 255u32;
    let mut v17970: u32 = (v17966 as u64 >> 16 as u64)
        as u32;
    let mut v17971: u32 = v17970 & 255u32;
    let mut v17972: u32 = v17969 ^ 162u32;
    let mut v17973: u32 = v17972 << 1 as u64;
    let mut v17974: u32 = v17973 & 74u32;
    let mut v17975: u32 = v17972.wrapping_add(316289829u32);
    let mut v17976: u32 = v17975.wrapping_sub(v17974);
    let mut v17977: u32 = v17965 ^ 5u32;
    let mut v17978: u32 = v17977 << 1 as u64;
    let mut v17979: u32 = v17978 & 46u32;
    let mut v17980: u32 = v17977.wrapping_add(2677725975u32);
    let mut v17981: u32 = v17980.wrapping_sub(v17979);
    let mut v17982: u64 = v17959 >> 24 as u64;
    let mut v17983: u32 = v17982 as u32;
    let mut v17984: u32 = v17983 ^ 66u32;
    let mut v17985: u32 = v17984 << 1 as u64;
    let mut v17986: u32 = v17985.wrapping_add(808u32);
    let mut v17987: u32 = v17986 & 1242u32;
    let mut v17988: u32 = v17987 ^ 2143023103u32;
    let mut v17989: u32 = v17984.wrapping_add(3218949122u32);
    let mut v17990: u32 = v17989.wrapping_add(v17988);
    let mut v17991: u8 = v17957 << 1 as u64;
    let mut v17992: u8 = v17991 & 96u8;
    let mut v17993: u8 = v17957.wrapping_add(48u8);
    let mut v17994: u8 = v17993.wrapping_sub(v17992);
    let mut v17995: u32 = v17990 ^ v17983;
    let mut v17996: u32 = v17995 & 134807817u32;
    let mut v17997: u32 = v17996 ^ 134938625u32;
    let mut v17998: u32 = v17997 << 1 as u64;
    let mut v17999: u32 = v17998 & 393730u32;
    let mut v18000: u32 = v17997.wrapping_add(67631941u32);
    let mut v18001: u32 = v18000.wrapping_sub(v17999);
    let mut v18002: u32 = v18001 ^ 136801221u32;
    let mut v18003: u32 = v18002 << 1 as u64;
    let mut v18004: u32 = v18003 & 506801924u32;
    let mut v18005: u32 = v18002.wrapping_add(2132473826u32);
    let mut v18006: u32 = v18005.wrapping_sub(v18004);
    let mut v18007: u32 = v17995 & 8402678u32;
    let mut v18008: u32 = v18007 ^ 14694084u32;
    let mut v18009: u32 = v18008 << 1 as u64;
    let mut v18010: u32 = v18009 & 25183556u32;
    let mut v18011: u32 = v18008.wrapping_add(1222288034u32);
    let mut v18012: u32 = v18011.wrapping_sub(v18010);
    let mut v18013: u32 = v18012 ^ 2858033326u32;
    let mut v18014: u32 = v18013 << 1 as u64;
    let mut v18015: u32 = v18014 & 29823100u32;
    let mut v18016: u32 = v18013.wrapping_add(2431879230u32);
    let mut v18017: u32 = v18016.wrapping_sub(v18015);
    let mut v18018: u64 = v17982 << 2 as u64;
    let mut v18019: u64 = v18018 ^ (60 as u64);
    let mut v18020: u64 = v18019.wrapping_add((*s).v17877);
    let mut v18021: u64 = temari_payload_read_sized::<4>(ctx, v18020);
    let mut v18022: u32 = v18021 as u32;
    let mut v18023: u32 = v18022 & 888454902u32;
    let mut v18024: u32 = v18023 ^ 342921328u32;
    let mut v18025: u32 = v18024 << 1 as u64;
    let mut v18026: u32 = v18025 & 1235238028u32;
    let mut v18027: u32 = v18024.wrapping_add(4023393870u32);
    let mut v18028: u32 = v18027.wrapping_sub(v18026);
    let mut v18029: u32 = v18028 ^ 2111314886u32;
    let mut v18030: u32 = v18029 << 1 as u64;
    let mut v18031: u32 = v18030 & 1643879624u32;
    let mut v18032: u32 = v18029.wrapping_add(821939812u32);
    let mut v18033: u32 = v18032.wrapping_sub(v18031);
    let mut v18034: u32 = v18022 & 3406512393u32;
    let mut v18035: u32 = v18034 ^ 3389521921u32;
    let mut v18036: u32 = v18035 << 1 as u64;
    let mut v18037: u32 = v18036 & 370541058u32;
    let mut v18038: u32 = v18035.wrapping_add(3144629091u32);
    let mut v18039: u32 = v18038.wrapping_sub(v18037);
    let mut v18040: u32 = v18039 ^ 997157745u32;
    let mut v18041: u32 = v18040 << 1 as u64;
    let mut v18042: u32 = v18041 & 3191781942u32;
    let mut v18043: u32 = v18040.wrapping_add(1600126363u32);
    let mut v18044: u32 = v18043.wrapping_sub(v18042);
    let mut v18045: u32 = v18033 ^ v18017;
    let mut v18046: u32 = v18045 ^ 3230070618u32;
    let mut v18047: u32 = v18044 ^ v18006;
    let mut v18048: u32 = v18047 ^ 644844266u32;
    let mut v18049: u32 = v18048 | v18046;
    let mut v18050: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5727);
    let mut v18051: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    (*s).v18052 = v18051
        .wrapping_add(18446744072068163553 as u64);
    let mut v18053: u64 = v18050 << 2 as u64;
    let mut v18054: u64 = v18053
        & (17179869180 as u64);
    let mut v18055: u64 = v18054 ^ (536 as u64);
    let mut v18056: u64 = v18055.wrapping_add((*s).v18052);
    let mut v18057: u64 = temari_payload_read_sized::<4>(ctx, v18056);
    let mut v18058: u32 = v18057 as u32;
    let mut v18059: u32 = v18058 << 1 as u64;
    let mut v18060: u32 = v18059.wrapping_add(1184525914u32);
    let mut v18061: u32 = v18060 & 3043085934u32;
    let mut v18062: u32 = v18058.wrapping_add(4261289572u32);
    let mut v18063: u32 = v18062.wrapping_sub(v18061);
    let mut v18064: u32 = v17976 ^ 1087043685u32;
    let mut v18065: u32 = v18064 << 1 as u64;
    let mut v18066: u32 = v18065 & 69245124u32;
    let mut v18067: u32 = v18064.wrapping_add(171396194u32);
    let mut v18068: u32 = v18067.wrapping_sub(v18066);
    let mut v18069: u32 = v18068 ^ 1478985510u32;
    let mut v18070: u64 = v18069 as u64;
    let mut v18071: u64 = v18070 << 2 as u64;
    let mut v18072: u64 = v18071.wrapping_add((*s).v18052);
    let mut v18073: u64 = temari_payload_read_sized::<4>(ctx, v18072);
    let mut v18074: u64 = v18073 << 1 as u64;
    let mut v18075: u64 = v18074
        .wrapping_add(110784090 as u64);
    let mut v18076: u64 = v18075
        & (264857756 as u64);
    let mut v18077: u64 = v18073.wrapping_sub(v18076);
    let mut v18078: u32 = v18077 as u32;
    let mut v18079: u32 = v18078.wrapping_add(2872175483u32);
    let mut v18080: u32 = v17967 ^ 33u32;
    let mut v18081: u32 = v18080 << 1 as u64;
    let mut v18082: u32 = v18081 & 228u32;
    let mut v18083: u32 = v18080.wrapping_add(214591858u32);
    let mut v18084: u32 = v18083.wrapping_sub(v18082);
    let mut v18085: u32 = v18084 ^ 116939252u32;
    let mut v18086: u32 = v18085 << 1 as u64;
    let mut v18087: u32 = v18086 & 274993766u32;
    let mut v18088: u32 = v18085.wrapping_sub(v18087);
    let mut v18089: u32 = v18088.wrapping_add(696224051u32);
    let mut v18090: u32 = v18089 ^ 592296390u32;
    let mut v18091: u32 = v18090 << 1 as u64;
    let mut v18092: u32 = v18091.wrapping_add(711357224u32);
    let mut v18093: u32 = v18092 & 1478842782u32;
    let mut v18094: u32 = v18090.wrapping_add(2168841827u32);
    let mut v18095: u32 = v18094.wrapping_sub(v18093);
    let mut v18096: u32 = v17967 ^ 153u32;
    let mut v18097: u32 = v18096 << 1 as u64;
    let mut v18098: u32 = v18097 & 244u32;
    let mut v18099: u32 = v18096.wrapping_add(267130u32);
    let mut v18100: u32 = v18099.wrapping_sub(v18098);
    let mut v18101: u32 = v18100 ^ 137044u32;
    let mut v18102: u32 = v18101 << 1 as u64;
    let mut v18103: u32 = v18102 & 8952u32;
    let mut v18104: u32 = v18101.wrapping_add(1371599228u32);
    let mut v18105: u32 = v18104.wrapping_sub(v18103);
    let mut v18106: u32 = v18105 ^ 1371993556u32;
    let mut v18107: u64 = v18106 as u64;
    let mut v18108: u64 = v18107 << 2 as u64;
    let mut v18109: u64 = v18108.wrapping_add((*s).v17877);
    let mut v18110: u64 = temari_payload_read_sized::<4>(ctx, v18109);
    let mut v18111: u32 = v18110 as u32;
    let mut v18112: u8 = v17994 ^ 199u8;
    let mut v18113: u32 = v18112 as u32;
    let mut v18114: u32 = v18113 << 1 as u64;
    let mut v18115: u32 = v18114 & 42u32;
    let mut v18116: u32 = v18113.wrapping_add(27823637u32);
    let mut v18117: u32 = v18116.wrapping_sub(v18115);
    let mut v18118: u32 = v18117 ^ 14157360u32;
    let mut v18119: u32 = v18118 << 1 as u64;
    let mut v18120: u32 = v18119 & 39912518u32;
    let mut v18121: u32 = v18118.wrapping_add(1169921571u32);
    let mut v18122: u32 = v18121.wrapping_sub(v18120);
    let mut v18123: u64 = temari_payload_read_sized::<4>(ctx, (*s).v928);
    let mut v18124: u32 = v18063 ^ 425151457u32;
    let mut v18125: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18124 as u64
    } else {
        (v18124 as u64)
            << (16 as u64 & 31 as u64)
            | v18124 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18126: u64 = v18123 >> 14 as u64;
    let mut v18127: u64 = v18126 & (1020 as u64);
    let mut v18128: u64 = v18127 ^ (484 as u64);
    let mut v18129: u64 = v18128.wrapping_add((*s).v18052);
    let mut v18130: u64 = temari_payload_read_sized::<4>(ctx, v18129);
    let mut v18131: u32 = v18130 as u32;
    let mut v18132: u32 = v18131 << 1 as u64;
    let mut v18133: u32 = v18132.wrapping_add(1184525914u32);
    let mut v18134: u32 = v18133 & 2855586028u32;
    let mut v18135: u32 = v18131.wrapping_add(4167539619u32);
    let mut v18136: u32 = v18135.wrapping_sub(v18134);
    let mut v18137: u32 = v18122 ^ 1154162180u32;
    let mut v18138: u64 = v18137 as u64;
    let mut v18139: u64 = v18138 << 2 as u64;
    let mut v18140: u64 = v18139.wrapping_add((*s).v18052);
    let mut v18141: u64 = temari_payload_read_sized::<4>(ctx, v18140);
    let mut v18142: u32 = v18141 as u32;
    let mut v18143: u32 = v18142 << 1 as u64;
    let mut v18144: u32 = v18143.wrapping_add(1184525914u32);
    let mut v18145: u32 = v18144 & 2653101790u32;
    let mut v18146: u32 = v18142.wrapping_add(4066297500u32);
    let mut v18147: u32 = v18146.wrapping_sub(v18145);
    let mut v18148: u32 = v18079 ^ 1671899966u32;
    let mut v18149: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18148 as u64
    } else {
        (v18148 as u64)
            << (24 as u64 & 31 as u64)
            | v18148 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18150: u32 = v18147 ^ 1797247603u32;
    let mut v18151: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18150 as u64
    } else {
        (v18150 as u64)
            << (8 as u64 & 31 as u64)
            | v18150 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18152: u32 = v17965 ^ 167u32;
    let mut v18153: u32 = v18152 << 1 as u64;
    let mut v18154: u32 = v18153 & 308u32;
    let mut v18155: u32 = v18152.wrapping_add(499848858u32);
    let mut v18156: u32 = v18155.wrapping_sub(v18154);
    let mut v18157: u32 = v18156 ^ 208343579u32;
    let mut v18158: u32 = v18157 << 1 as u64;
    let mut v18159: u32 = v18158 & 587203424u32;
    let mut v18160: u32 = v18157.wrapping_sub(v18159);
    let mut v18161: u32 = v18160.wrapping_add(399096240u32);
    let mut v18162: u32 = v18161 ^ 107593138u32;
    let mut v18163: u32 = v18162 << 1 as u64;
    let mut v18164: u32 = v18163.wrapping_add(711357224u32);
    let mut v18165: u32 = v18164 & 591815158u32;
    let mut v18166: u32 = v18162.wrapping_add(1725328015u32);
    let mut v18167: u32 = v18166.wrapping_sub(v18165);
    let mut v18168: u32 = v17981 ^ 1100274487u32;
    let mut v18169: u32 = v18168 << 1 as u64;
    let mut v18170: u32 = v18169 & 2818840524u32;
    let mut v18171: u32 = v18168.wrapping_add(1977875430u32);
    let mut v18172: u32 = v18171.wrapping_sub(v18170);
    let mut v18173: u32 = v18172 ^ 2884500394u32;
    let mut v18174: u64 = v18173 as u64;
    let mut v18175: u64 = v18174 << 2 as u64;
    let mut v18176: u64 = v18175.wrapping_add((*s).v17877);
    let mut v18177: u64 = temari_payload_read_sized::<4>(ctx, v18176);
    let mut v18178: u32 = v18177 as u32;
    let mut v18179: u32 = v18167 ^ v18178;
    let mut v18180: u32 = v18179 ^ v18161;
    let mut v18181: u32 = v18180 ^ 2392088815u32;
    let mut v18182: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v18181 as u64
    } else {
        (v18181 as u64)
            << (24 as u64 & 31 as u64)
            | v18181 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18183: u32 = v17971 ^ 222u32;
    let mut v18184: u32 = v18183 << 1 as u64;
    let mut v18185: u32 = v18184 & 342u32;
    let mut v18186: u32 = v18183.wrapping_add(526909611u32);
    let mut v18187: u32 = v18186.wrapping_sub(v18185);
    let mut v18188: u32 = v18187 ^ 2917796091u32;
    let mut v18189: u32 = v18188 << 1 as u64;
    let mut v18190: u32 = v18189 & 1678052014u32;
    let mut v18191: u32 = v18188.wrapping_sub(v18190);
    let mut v18192: u32 = v18191.wrapping_add(4150429015u32);
    let mut v18193: u32 = v18192 ^ 1172344076u32;
    let mut v18194: u32 = v18193 << 1 as u64;
    let mut v18195: u32 = v18194.wrapping_add(2858840872u32);
    let mut v18196: u32 = v18195 & 4284035470u32;
    let mut v18197: u32 = v18193.wrapping_add(3571438171u32);
    let mut v18198: u32 = v18197.wrapping_sub(v18196);
    let mut v18199: u32 = v18192 ^ 1172344129u32;
    let mut v18200: u64 = v18199 as u64;
    let mut v18201: u64 = v18200 << 2 as u64;
    let mut v18202: u64 = v18201.wrapping_add((*s).v17877);
    let mut v18203: u64 = temari_payload_read_sized::<4>(ctx, v18202);
    let mut v18204: u32 = v18203 as u32;
    let mut v18205: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v18049 as u64
    } else {
        (v18049 as u64)
            << (8 as u64 & 31 as u64)
            | v18049 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v18206: u32 = v18095 ^ v18111;
    let mut v18207: u32 = v18206 ^ v18089;
    let mut v18208: u32 = v18207 ^ 1390170284u32;
    let mut v18209: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v18208 as u64
    } else {
        (v18208 as u64)
            << (16 as u64 & 31 as u64)
            | v18208 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v18210 = temari_payload_read_sized::<4>(ctx, (*s).v923);
    let mut v18211: u32 = (*s).v18210 as u32;
    let mut v18212: u32 = v18149 ^ v18204;
    let mut v18213: u32 = v18212 ^ v18198;
    let mut v18214: u32 = v18213 ^ v18151;
    let mut v18215: u32 = v18214 ^ v18209;
    let mut v18216: u32 = v18215 ^ v18192;
    let mut v18217: u32 = v18216 ^ v18211;
    let mut v18218: u32 = v18217 ^ 3963979446u32;
    let mut v18219: u32 = v18218.wrapping_add(1u32);
    let mut v18220: u32 = v18219 ^ 4269531131u32;
    let mut v18221: u32 = v18217 ^ 108647393u32;
    let mut v18222: u32 = v18220.wrapping_add(v18221);
    let mut v18223: u32 = v18219 << 1 as u64;
    let mut v18224: u32 = v18223 & 4244094966u32;
    let mut v18225: u32 = v18222.wrapping_add(v18224);
    let mut v18226: u32 = v18225 << 1 as u64;
    let mut v18227: u32 = v18226.wrapping_add(50872330u32);
    let mut v18228: u32 = v18227 & 1672471358u32;
    let mut v18229: u32 = v18225.wrapping_add(861671844u32);
    let mut v18230: u32 = v18229.wrapping_sub(v18228);
    let mut v18231: u32 = v18230 ^ 3458731631u32;
    let mut v18232: u32 = v18231.wrapping_add(v18221);
    let mut v18233: u32 = v18232 << 1 as u64;
    let mut v18234: u32 = v18233 & 2993494646u32;
    let mut v18235: u32 = v18232.wrapping_sub(v18234);
    let mut v18236: u32 = v18125 ^ v18136;
    let mut v18237: u32 = v18236 ^ v18182;
    let mut v18238: u32 = v18237 ^ v18205;
    let mut v18239: u32 = v18238 ^ v18211;
    (*s).v18240 = v18239 ^ 3451478691u32;
    (*s).v18241 = v18235.wrapping_add(1496747323u32);
    (*s).v18242 = temari_payload_read_sized::<4>(ctx, (*s).v7016);
    return 13 as u32;
}

