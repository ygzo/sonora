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
pub(crate) unsafe fn temari_payload_block_43ad19_chunk_4(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_43ad19_state,
) -> u32 {
    let mut v5682: u32 = (*s).v5671 ^ (*s).v5681;
    let mut v5683: u32 = v5682 ^ 2198557291u32;
    let mut v5684: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5683 as u64
    } else {
        (v5683 as u64)
            << (24 as u64 & 31 as u64)
            | v5683 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5685: u32 = (*s).v5629 ^ 3985925210u32;
    let mut v5686: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5685 as u64
    } else {
        (v5685 as u64)
            << (8 as u64 & 31 as u64)
            | v5685 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5687: u32 = (*s).v5658 ^ 304729268u32;
    let mut v5688: u64 = v5687 as u64;
    let mut v5689: u64 = v5688 << 2 as u64;
    let mut v5690: u64 = v5689.wrapping_add((*s).v5620);
    let mut v5691: u64 = temari_payload_read_sized::<4>(ctx, v5690);
    let mut v5692: u32 = v5691 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v933, (*s).v5619);
    let mut v5694: u32 = v5692 << 1 as u64;
    let mut v5695: u32 = v5694.wrapping_add(348540114u32);
    let mut v5696: u32 = v5695 & 3649582090u32;
    let mut v5697: u32 = v5692.wrapping_add(4146544750u32);
    let mut v5698: u32 = v5697.wrapping_sub(v5696);
    let mut v5699: u32 = (*s).v5670 ^ (*s).v5664;
    let mut v5700: u32 = v5699 ^ 3849686763u32;
    let mut v5701: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5700 as u64
    } else {
        (v5700 as u64)
            << (16 as u64 & 31 as u64)
            | v5700 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5702: u32 = v5701 ^ v5686;
    let mut v5703: u32 = v5702 ^ v5698;
    let mut v5704: u32 = v5703 ^ v5684;
    let mut v5705: u32 = v5704 ^ (*s).v5572;
    let mut v5706: u64 = v5705 as u64;
    let mut v5707: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5423);
    let mut v5708: u32 = v5707 as u32;
    let mut v5709: u32 = (*s).v5576 ^ v5708;
    let mut v5710: u64 = v5709 as u64;
    (*s).v5711 = (*s)
        .v6
        .wrapping_add(18446744073709550216 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5711, v5710);
    (*s).v5713 = (*s)
        .v6
        .wrapping_add(18446744073709550520 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5713, v5706);
    let mut v5715: u32 = v5705 ^ v5709;
    let mut v5716: u64 = v5715 as u64;
    (*s).v5717 = (*s)
        .v6
        .wrapping_add(18446744073709550576 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5717, v5716);
    let mut v5719: u32 = v5715 ^ 4185227397u32;
    let mut v5720: u64 = v5719 as u64;
    let mut v5721: u32 = v5719 ^ (*s).v5592;
    let mut v5722: u64 = v5721 as u64;
    (*s).v5723 = (*s)
        .v6
        .wrapping_add(18446744073709550304 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5723, v5722);
    (*s).v5725 = (*s)
        .v6
        .wrapping_add(18446744073709551008 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5725, v5720);
    (*s).v5727 = (*s)
        .v6
        .wrapping_add(18446744073709551208 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5727, v5720);
    (*s).v5729 = (*s)
        .v6
        .wrapping_add(18446744073709551176 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5729, v5720);
    let mut v5731: u32 = (v5719 as u64 >> 8 as u64)
        as u32;
    let mut v5732: u32 = v5731 & 255u32;
    let mut v5733: u64 = v5732 as u64;
    (*s).v5734 = (*s)
        .v6
        .wrapping_add(18446744073709551016 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5734, v5733);
    let mut v5736: u32 = v5719 ^ (*s).v5440;
    let mut v5737: u32 = (v5736 as u64 >> 16 as u64)
        as u32;
    let mut v5738: u32 = v5737 & 255u32;
    let mut v5739: u64 = v5738 as u64;
    (*s).v5740 = (*s)
        .v6
        .wrapping_add(18446744073709550600 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5740, v5739);
    let mut v5742: u32 = v5738 ^ 180u32;
    let mut v5743: u32 = v5742 << 1 as u64;
    let mut v5744: u32 = v5743 & 470u32;
    let mut v5745: u32 = v5742.wrapping_add(3677264619u32);
    let mut v5746: u32 = v5745.wrapping_sub(v5744);
    let mut v5747: u32 = v5746 ^ 233725926u32;
    let mut v5748: u32 = v5747 << 1 as u64;
    let mut v5749: u32 = v5748 & 2290092474u32;
    let mut v5750: u32 = v5747.wrapping_add(1282155741u32);
    let mut v5751: u32 = v5750.wrapping_sub(v5749);
    let mut v5752: u32 = v5751 ^ 2595021086u32;
    let mut v5753: u64 = v5752 as u64;
    let mut v5754: u64 = v5753 << 2 as u64;
    let mut v5755: u64 = v5754.wrapping_add((*s).v5356);
    let mut v5756: u64 = temari_payload_read_sized::<4>(ctx, v5755);
    let mut v5757: u32 = v5756 as u32;
    let mut v5758: u64 = v5756 << 1 as u64;
    let mut v5759: u64 = v5758 & (4294967294 as u64);
    let mut v5760: u64 = v5759 ^ (2946973482 as u64);
    let mut v5761: u64 = v5760 << 1 as u64;
    let mut v5762: u64 = v5761 & (3512408424 as u64);
    let mut v5763: u64 = v5760.wrapping_sub(v5762);
    let mut v5764: u32 = v5763 as u32;
    let mut v5765: u32 = v5764.wrapping_add(1756204212u32);
    let mut v5766: u32 = v5736 & 255u32;
    let mut v5767: u64 = v5766 as u64;
    (*s).v5768 = (*s)
        .v6
        .wrapping_add(18446744073709550544 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5768, v5767);
    let mut v5770: u32 = v5766 ^ 123u32;
    let mut v5771: u32 = v5770 << 1 as u64;
    let mut v5772: u32 = v5771 & 364u32;
    let mut v5773: u32 = v5770.wrapping_add(1045385654u32);
    let mut v5774: u32 = v5773.wrapping_sub(v5772);
    let mut v5775: u32 = v5774 ^ 492198274u32;
    let mut v5776: u32 = v5775 << 1 as u64;
    let mut v5777: u32 = v5776 & 68296852u32;
    let mut v5778: u32 = v5775.wrapping_add(447287370u32);
    let mut v5779: u32 = v5778.wrapping_sub(v5777);
    let mut v5780: u32 = (v5736 as u64 >> 8 as u64)
        as u32;
    let mut v5781: u32 = v5780 & 255u32;
    let mut v5782: u64 = v5781 as u64;
    (*s).v5783 = (*s)
        .v6
        .wrapping_add(18446744073709550328 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5783, v5782);
    let mut v5785: u32 = v5781 ^ 222u32;
    let mut v5786: u32 = v5785 << 1 as u64;
    let mut v5787: u32 = v5786 & 322u32;
    let mut v5788: u32 = v5785.wrapping_add(2074138017u32);
    let mut v5789: u32 = v5788.wrapping_sub(v5787);
    let mut v5790: u32 = v5789 ^ 232802249u32;
    let mut v5791: u32 = v5790 << 1 as u64;
    let mut v5792: u32 = v5791 & 1744899082u32;
    let mut v5793: u32 = v5790.wrapping_add(892331525u32);
    let mut v5794: u32 = v5793.wrapping_sub(v5792);
    let mut v5795: u32 = v5779 ^ 967841907u32;
    let mut v5796: u64 = v5795 as u64;
    let mut v5797: u64 = temari_payload_read_sized::<8>(ctx, (*s).v897);
    let mut v5798: u64 = v5797
        .wrapping_add(18446744072338387142 as u64);
    let mut v5799: u64 = v5796 << 2 as u64;
    let mut v5800: u64 = v5799.wrapping_add(v5798);
    let mut v5801: u64 = temari_payload_read_sized::<4>(ctx, v5800);
    let mut v5802: u32 = v5801 as u32;
    let mut v5803: u32 = v5794 ^ 1131377841u32;
    let mut v5804: u64 = v5803 as u64;
    let mut v5805: u64 = v5804 << 2 as u64;
    let mut v5806: u64 = v5805.wrapping_add((*s).v5620);
    let mut v5807: u64 = temari_payload_read_sized::<4>(ctx, v5806);
    let mut v5808: u64 = v5807 << 1 as u64;
    let mut v5809: u64 = v5808
        .wrapping_add(348540114 as u64);
    let mut v5810: u64 = v5809 & (1325237950 as u64);
    let mut v5811: u64 = v5807.wrapping_sub(v5810);
    let mut v5812: u32 = v5811 as u32;
    let mut v5813: u32 = v5812.wrapping_add(2984372680u32);
    let mut v5814: u32 = v5813 ^ 3157739570u32;
    let mut v5815: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5814 as u64
    } else {
        (v5814 as u64)
            << (8 as u64 & 31 as u64)
            | v5814 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5816: u64 = v5801 << 32 as u64;
    let mut v5817: u64 = (v5816 as i64 >> 32 as u64)
        as u64;
    let mut v5818: u64 = v5817 ^ (1058325080 as u64);
    let mut v5819: u64 = v5818.wrapping_mul(v5818);
    let mut v5820: u64 = v5819 << 1 as u64;
    let mut v5821: u64 = v5820 & (12185712 as u64);
    let mut v5822: u64 = v5819.wrapping_sub(v5821);
    let mut v5823: u64 = v5822 << 4 as u64;
    let mut v5824: u64 = v5823
        .wrapping_add(97485696 as u64);
    let mut v5825: u64 = v5824 & (4294967280 as u64);
    let mut v5826: u64 = v5825 ^ (97485696 as u64);
    let mut v5827: u64 = v5826 << 1 as u64;
    let mut v5828: u64 = v5827 & (3755309024 as u64);
    let mut v5829: u64 = v5826.wrapping_sub(v5828);
    let mut v5830: u32 = v5829 as u32;
    let mut v5831: u32 = v5830.wrapping_add(1877654526u32);
    let mut v5832: u32 = (v5736 as u64 >> 24 as u64)
        as u32;
    let mut v5833: u64 = v5832 as u64;
    (*s).v5834 = (*s)
        .v6
        .wrapping_add(18446744073709550488 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5834, v5833);
    let mut v5836: u32 = v5832 << 2 as u64;
    let mut v5837: u32 = v5836 ^ 136u32;
    let mut v5838: u64 = v5837 as u64;
    let mut v5839: u64 = (*s).v5356.wrapping_add(v5838);
    let mut v5840: u64 = temari_payload_read_sized::<4>(ctx, v5839);
    let mut v5841: u32 = v5840 as u32;
    let mut v5842: u32 = v5841 << 1 as u64;
    let mut v5843: u32 = v5842 ^ 2946973482u32;
    let mut v5844: u32 = v5843 << 1 as u64;
    let mut v5845: u32 = v5844 & 29841524u32;
    let mut v5846: u32 = v5843.wrapping_add(14920763u32);
    let mut v5847: u32 = v5846.wrapping_sub(v5845);
    let mut v5848: u32 = v5765 ^ v5757;
    let mut v5849: u32 = v5848 ^ 3634904155u32;
    let mut v5850: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5849 as u64
    } else {
        (v5849 as u64)
            << (16 as u64 & 31 as u64)
            | v5849 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5851: u32 = v5847 ^ v5841;
    let mut v5852: u32 = v5851 ^ 2967870676u32;
    let mut v5853: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5852 as u64
    } else {
        (v5852 as u64)
            << (24 as u64 & 31 as u64)
            | v5852 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5854: u32 = v5850 ^ v5802;
    let mut v5855: u32 = v5854 ^ v5815;
    let mut v5856: u32 = v5855 ^ v5853;
    let mut v5857: u32 = v5856 ^ v5831;
    let mut v5858: u32 = v5857 ^ v5705;
    let mut v5859: u64 = v5858 as u64;
    (*s).v5860 = (*s)
        .v6
        .wrapping_add(18446744073709551336 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5860, v5859);
    let mut v5862: u32 = v5719 ^ v5858;
    let mut v5863: u64 = v5862 as u64;
    (*s).v5864 = (*s)
        .v6
        .wrapping_add(18446744073709551248 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5864, v5863);
    let mut v5866: u32 = v5862 ^ 663237522u32;
    let mut v5867: u32 = v5866 ^ v5721;
    let mut v5868: u64 = v5867 as u64;
    (*s).v5869 = (*s)
        .v6
        .wrapping_add(18446744073709550336 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5869, v5868);
    let mut v5871: u32 = v5867 ^ 2022751769u32;
    let mut v5872: u64 = v5871 as u64;
    (*s).v5873 = (*s)
        .v6
        .wrapping_add(18446744073709551200 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5873, v5872);
    let mut v5875: u32 = v5871 ^ v5736;
    let mut v5876: u32 = v5875 & 255u32;
    let mut v5877: u64 = v5876 as u64;
    (*s).v5878 = (*s)
        .v6
        .wrapping_add(18446744073709550360 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5878, v5877);
    let mut v5880: u32 = (v5875 as u64 >> 8 as u64)
        as u32;
    let mut v5881: u32 = v5880 & 255u32;
    let mut v5882: u64 = v5881 as u64;
    (*s).v5883 = (*s)
        .v6
        .wrapping_add(18446744073709550480 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5883, v5882);
    let mut v5885: u32 = (v5875 as u64 >> 16 as u64)
        as u32;
    let mut v5886: u64 = v5885 as u64;
    (*s).v5887 = (*s)
        .v6
        .wrapping_add(18446744073709550296 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5887, v5886);
    let mut v5889: u32 = v5885 << 2 as u64;
    let mut v5890: u32 = v5889 ^ 138436u32;
    let mut v5891: u32 = v5890 << 1 as u64;
    let mut v5892: u32 = v5891 & 184u32;
    let mut v5893: u32 = v5890.wrapping_add(93u32);
    let mut v5894: u32 = v5893.wrapping_sub(v5892);
    let mut v5895: u32 = (v5875 as u64 >> 22 as u64)
        as u32;
    let mut v5896: u32 = v5895 & 3u32;
    let mut v5897: u32 = (v5875 as u64 >> 21 as u64)
        as u32;
    let mut v5898: u32 = v5897 | 4294967291u32;
    let mut v5899: u32 = v5898.wrapping_sub(v5896);
    let mut v5900: u32 = v5899.wrapping_add(354265186u32);
    let mut v5901: u32 = v5900 ^ 764750173u32;
    let mut v5902: u32 = v5901 << 1 as u64;
    let mut v5903: u32 = v5902 & 1091633176u32;
    let mut v5904: u32 = v5901.wrapping_add(612999244u32);
    let mut v5905: u32 = v5904.wrapping_sub(v5903);
    let mut v5906: u32 = v5894 & 252u32;
    let mut v5907: u32 = v5906 ^ 32u32;
    let mut v5908: u32 = v5907 << 1 as u64;
    let mut v5909: u32 = v5908 & 336u32;
    let mut v5910: u32 = v5907.wrapping_add(3492369835u32);
    let mut v5911: u32 = v5910.wrapping_sub(v5909);
    let mut v5912: u32 = v5911 ^ 1896436217u32;
    let mut v5913: u32 = v5912 << 1 as u64;
    let mut v5914: u32 = v5913 & 33557388u32;
    let mut v5915: u32 = v5912.wrapping_add(1230767559u32);
    let mut v5916: u32 = v5915.wrapping_sub(v5914);
    let mut v5917: u32 = v5905 ^ 469836108u32;
    let mut v5918: u32 = v5916 ^ 3900441065u32;
    let mut v5919: u32 = v5918 | v5917;
    let mut v5920: u32 = v5919 << 1 as u64;
    let mut v5921: u32 = v5920 & 1363024912u32;
    let mut v5922: u32 = v5919.wrapping_add(681512456u32);
    let mut v5923: u32 = v5922.wrapping_sub(v5921);
    let mut v5924: u32 = v5919 << 6 as u64;
    let mut v5925: u32 = v5924.wrapping_add(164u32);
    let mut v5926: u32 = v5925 & 192u32;
    let mut v5927: u32 = v5926 ^ 1107300435u32;
    let mut v5928: u32 = v5927 << 1 as u64;
    let mut v5929: u32 = v5928 & 128u32;
    let mut v5930: u32 = v5927.wrapping_add(827687268u32);
    let mut v5931: u32 = v5930.wrapping_sub(v5929);
    let mut v5932: u32 = (v5923 as u64 >> 2 as u64)
        as u32;
    let mut v5933: u32 = v5931 ^ 1934987639u32;
    let mut v5934: u32 = v5932 ^ 170378169u32;
    let mut v5935: u32 = v5933 | v5934;
    let mut v5936: u32 = v5935 << 1 as u64;
    let mut v5937: u32 = v5936 & 541724528u32;
    let mut v5938: u32 = v5935.wrapping_add(270862264u32);
    let mut v5939: u32 = v5938.wrapping_sub(v5937);
    let mut v5940: u32 = v5939 ^ 270862196u32;
    let mut v5941: u64 = v5940 as u64;
    let mut v5942: u64 = v5941 << 2 as u64;
    let mut v5943: u64 = v5942.wrapping_add((*s).v5356);
    let mut v5944: u64 = temari_payload_read_sized::<4>(ctx, v5943);
    let mut v5945: u32 = v5944 as u32;
    let mut v5946: u32 = v5945 << 1 as u64;
    let mut v5947: u32 = v5946 ^ 2946973482u32;
    let mut v5948: u32 = v5947 << 1 as u64;
    let mut v5949: u32 = v5948 & 756657936u32;
    let mut v5950: u32 = v5947.wrapping_add(378328969u32);
    let mut v5951: u32 = v5950.wrapping_sub(v5949);
    let mut v5952: u32 = (v5875 as u64 >> 24 as u64)
        as u32;
    let mut v5953: u64 = v5952 as u64;
    (*s).v5954 = (*s)
        .v6
        .wrapping_add(18446744073709550312 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5954, v5953);
    let mut v5956: u32 = v5952 << 2 as u64;
    let mut v5957: u32 = v5956 ^ 220u32;
    let mut v5958: u64 = v5957 as u64;
    let mut v5959: u64 = v5798.wrapping_add(v5958);
    let mut v5960: u64 = temari_payload_read_sized::<4>(ctx, v5959);
    let mut v5961: u32 = v5960 as u32;
    let mut v5962: u64 = v5960 << 32 as u64;
    let mut v5963: u64 = (v5962 as i64 >> 32 as u64)
        as u64;
    let mut v5964: u64 = v5963 ^ (1058325080 as u64);
    let mut v5965: u64 = v5964.wrapping_mul(v5964);
    let mut v5966: u64 = v5965 << 1 as u64;
    let mut v5967: u64 = v5966 & (31608276 as u64);
    let mut v5968: u64 = v5965.wrapping_sub(v5967);
    let mut v5969: u32 = v5968 as u32;
    let mut v5970: u32 = v5969 << 4 as u64;
    let mut v5971: u32 = v5970.wrapping_add(2400349856u32);
    let mut v5972: u32 = v5971 ^ 1892385119u32;
    let mut v5973: u32 = v5971 << 1 as u64;
    let mut v5974: u32 = v5973 & 4289978336u32;
    let mut v5975: u32 = v5974 ^ 505470272u32;
    let mut v5976: u32 = v5975.wrapping_add(v5972);
    let mut v5977: u32 = v5976.wrapping_add(2494465u32);
    let mut v5978: u32 = v5961 ^ 1415198420u32;
    let mut v5979: u32 = v5977.wrapping_add(v5978);
    let mut v5980: u32 = v5961 ^ 1415198416u32;
    let mut v5981: u32 = v5977 & v5980;
    let mut v5982: u32 = v5981 << 1 as u64;
    let mut v5983: u32 = v5982 & 1975309510u32;
    let mut v5984: u32 = v5981.wrapping_sub(v5983);
    let mut v5985: u32 = v5979 ^ 4294699775u32;
    let mut v5986: u32 = v5979 << 1 as u64;
    let mut v5987: u32 = v5986 & 4294432254u32;
    let mut v5988: u32 = v5984 << 1 as u64;
    let mut v5989: u32 = v5988.wrapping_add(4122793158u32);
    let mut v5990: u32 = v5989 ^ 172174136u32;
    let mut v5991: u32 = v5990.wrapping_add(2u32);
    let mut v5992: u32 = v5991 ^ 4261347293u32;
    let mut v5993: u32 = v5991 << 1 as u64;
    let mut v5994: u32 = v5993 & 4227727288u32;
    let mut v5995: u32 = v5985.wrapping_add(33887524u32);
    let mut v5996: u32 = v5995.wrapping_add(v5987);
    let mut v5997: u32 = v5996.wrapping_add(v5992);
    let mut v5998: u32 = v5997.wrapping_add(v5994);
    let mut v5999: u32 = v5881 ^ 223u32;
    let mut v6000: u32 = v5999 << 1 as u64;
    let mut v6001: u32 = v6000 & 162u32;
    let mut v6002: u32 = v5999.wrapping_add(483425105u32);
    let mut v6003: u32 = v6002.wrapping_sub(v6001);
    let mut v6004: u32 = v6003 ^ 80870224u32;
    let mut v6005: u32 = v6004 << 1 as u64;
    let mut v6006: u32 = v6005 & 536940592u32;
    let mut v6007: u32 = v6004.wrapping_sub(v6006);
    let mut v6008: u32 = v6007.wrapping_add(805894168u32);
    let mut v6009: u32 = v5876 ^ 251u32;
    let mut v6010: u32 = v6009 << 1 as u64;
    let mut v6011: u32 = v6010 & 406u32;
    let mut v6012: u32 = v6009.wrapping_add(3290365899u32);
    let mut v6013: u32 = v6012.wrapping_sub(v6011);
    let mut v6014: u32 = v6007 << 1 as u64;
    let mut v6015: u32 = v6014.wrapping_add(1611788336u32);
    let mut v6016: u32 = v6015 ^ 1343418776u32;
    let mut v6017: u32 = v6016 << 1 as u64;
    let mut v6018: u32 = v6017 & 112u32;
    let mut v6019: u32 = v6016.wrapping_sub(v6018);
    let mut v6020: u32 = v6019.wrapping_add(121u32);
    let mut v6021: u32 = v6008 ^ 671709388u32;
    let mut v6022: u32 = v6021.wrapping_add(58u32);
    let mut v6023: u32 = v6022 ^ 1050181052u32;
    let mut v6024: u32 = v6022 << 1 as u64;
    let mut v6025: u32 = v6024 & 2100362104u32;
    let mut v6026: u32 = v6020 & 116u32;
    let mut v6027: u32 = v6026 ^ 2152038593u32;
    let mut v6028: u32 = v6020 << 1 as u64;
    let mut v6029: u32 = v6028 & 136u32;
    let mut v6030: u32 = v6029 ^ 4294967167u32;
    let mut v6031: u32 = v6023.wrapping_add(1092747668u32);
    let mut v6032: u32 = v6031.wrapping_add(v6025);
    let mut v6033: u32 = v6032.wrapping_add(v6027);
    let mut v6034: u32 = v6033.wrapping_add(v6030);
    let mut v6035: u64 = v6034 as u64;
    let mut v6036: u64 = temari_payload_read_sized::<8>(ctx, (*s).v693);
    let mut v6037: u64 = v6036
        .wrapping_add(18446744072237523098 as u64);
    let mut v6038: u64 = v6035 << 2 as u64;
    let mut v6039: u64 = v6038.wrapping_add(v6037);
    let mut v6040: u64 = temari_payload_read_sized::<4>(ctx, v6039);
    let mut v6041: u32 = v6040 as u32;
    let mut v6042: u32 = v6013 ^ 1159642088u32;
    let mut v6043: u32 = v6042 << 1 as u64;
    let mut v6044: u32 = v6043 & 433712u32;
    let mut v6045: u32 = v6042.wrapping_add(1318801176u32);
    let mut v6046: u32 = v6045.wrapping_sub(v6044);
    let mut v6047: u32 = v6046 ^ 3483044802u32;
    let mut v6048: u64 = v6047 as u64;
    let mut v6049: u64 = v6048 << 2 as u64;
    let mut v6050: u64 = v6049.wrapping_add((*s).v5356);
    let mut v6051: u64 = temari_payload_read_sized::<4>(ctx, v6050);
    let mut v6052: u32 = v6051 as u32;
    let mut v6053: u32 = v6052 << 1 as u64;
    let mut v6054: u32 = v6053 ^ 2946973482u32;
    let mut v6055: u32 = v6054 << 1 as u64;
    let mut v6056: u32 = v6055 & 2969219324u32;
    let mut v6057: u32 = v6054.wrapping_add(1484609662u32);
    let mut v6058: u32 = v6057.wrapping_sub(v6056);
    let mut v6059: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5998 as u64
    } else {
        (v5998 as u64)
            << (24 as u64 & 31 as u64)
            | v5998 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6060: u32 = v5951 ^ v5945;
    let mut v6061: u32 = v6060 ^ 2794022758u32;
    let mut v6062: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6061 as u64
    } else {
        (v6061 as u64)
            << (16 as u64 & 31 as u64)
            | v6061 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6063: u32 = v6008 ^ v6041;
    let mut v6064: u32 = v6063 ^ 2869045990u32;
    let mut v6065: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6064 as u64
    } else {
        (v6064 as u64)
            << (8 as u64 & 31 as u64)
            | v6064 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6066: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5860);
    let mut v6067: u64 = v6066 ^ v6051;
    let mut v6068: u32 = v6067 as u32;
    let mut v6069: u32 = v6062 ^ v6068;
    let mut v6070: u32 = v6069 ^ v6058;
    let mut v6071: u32 = v6070 ^ v6059;
    let mut v6072: u32 = v6071 ^ v6065;
    let mut v6073: u64 = v6072 as u64;
    let mut v6074: u32 = v6072 ^ v5866;
    let mut v6075: u64 = v6074 as u64;
    (*s).v6076 = (*s)
        .v6
        .wrapping_add(18446744073709550624 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6076, v6073);
    (*s).v6078 = (*s)
        .v6
        .wrapping_add(18446744073709550464 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6078, v6075);
    let mut v6080: u32 = v6074 ^ 1093228463u32;
    let mut v6081: u32 = v6080 ^ v5736;
    let mut v6082: u32 = v6081 & 255u32;
    let mut v6083: u64 = v6082 as u64;
    (*s).v6084 = (*s)
        .v6
        .wrapping_add(18446744073709551048 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6084, v6083);
    let mut v6086: u32 = v6082 ^ 117u32;
    let mut v6087: u32 = v6086 << 1 as u64;
    let mut v6088: u32 = v6087 & 336u32;
    let mut v6089: u32 = v6086.wrapping_add(360426664u32);
    let mut v6090: u32 = v6089.wrapping_sub(v6088);
    let mut v6091: u32 = v6090 ^ 763275682u32;
    let mut v6092: u32 = v6091 << 1 as u64;
    let mut v6093: u32 = v6092 & 537004020u32;
    let mut v6094: u32 = v6091.wrapping_add(400804858u32);
    let mut v6095: u32 = v6094.wrapping_sub(v6093);
    let mut v6096: u32 = (v6081 as u64 >> 16 as u64)
        as u32;
    let mut v6097: u32 = v6096 & 255u32;
    let mut v6098: u64 = v6097 as u64;
    (*s).v6099 = (*s)
        .v6
        .wrapping_add(18446744073709551104 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6099, v6098);
    let mut v6101: u32 = v6097 ^ 46u32;
    let mut v6102: u32 = v6101 << 1 as u64;
    let mut v6103: u32 = v6102 & 308u32;
    let mut v6104: u32 = v6101.wrapping_add(1620632986u32);
    let mut v6105: u32 = v6104.wrapping_sub(v6103);
    let mut v6106: u32 = v6105 ^ 816440523u32;
    let mut v6107: u32 = v6106 << 1 as u64;
    let mut v6108: u32 = v6107 & 2149715962u32;
    let mut v6109: u32 = v6106.wrapping_add(1323153405u32);
    let mut v6110: u32 = v6109.wrapping_sub(v6108);
    let mut v6111: u32 = v6095 ^ 803655193u32;
    let mut v6112: u64 = v6111 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v775, (*s).v5355);
    let mut v6114: u64 = v6112 << 2 as u64;
    let mut v6115: u64 = v6114.wrapping_add((*s).v5356);
    let mut v6116: u64 = temari_payload_read_sized::<4>(ctx, v6115);
    let mut v6117: u32 = v6116 as u32;
    let mut v6118: u32 = v6117 << 1 as u64;
    let mut v6119: u32 = v6118 ^ 2946973482u32;
    let mut v6120: u32 = v6119 << 1 as u64;
    let mut v6121: u32 = v6120 & 3528683488u32;
    let mut v6122: u32 = v6119.wrapping_add(1764341745u32);
    let mut v6123: u32 = v6122.wrapping_sub(v6121);
    let mut v6124: u32 = v6123 ^ 4294538605u32;
    let mut v6125: u32 = v6117 ^ 4077928055u32;
    let mut v6126: u32 = v6124 & v6125;
    let mut v6127: u32 = v6126 << 1 as u64;
    let mut v6128: u32 = v6127 & 365772326u32;
    let mut v6129: u32 = v6126.wrapping_sub(v6128);
    let mut v6130: u32 = v6124.wrapping_add(v6125);
    let mut v6131: u32 = v6130 ^ 1869953531u32;
    let mut v6132: u32 = v6130 << 1 as u64;
    let mut v6133: u32 = v6132 & 3739907062u32;
    let mut v6134: u32 = v6133.wrapping_add(v6131);
    let mut v6135: u32 = v6129 << 1 as u64;
    let mut v6136: u32 = v6135.wrapping_add(2513255974u32);
    let mut v6137: u32 = v6136 ^ 1781711320u32;
    let mut v6138: u32 = v6137.wrapping_add(2u32);
    let mut v6139: u32 = v6138 ^ 4194269631u32;
    let mut v6140: u32 = v6134.wrapping_add(v6139);
    let mut v6141: u32 = v6138 << 1 as u64;
    let mut v6142: u32 = v6141 & 4093571964u32;
    let mut v6143: u32 = v6140.wrapping_add(v6142);
    let mut v6144: u32 = v6143 << 1 as u64;
    let mut v6145: u32 = v6144.wrapping_add(756455564u32);
    let mut v6146: u32 = v6145 & 1662747392u32;
    let mut v6147: u32 = (v6081 as u64 >> 8 as u64)
        as u32;
    let mut v6148: u32 = v6147 & 255u32;
    let mut v6149: u64 = v6148 as u64;
    (*s).v6150 = (*s)
        .v6
        .wrapping_add(18446744073709550656 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6150, v6149);
    let mut v6152: u32 = v6148 ^ 132u32;
    let mut v6153: u32 = v6152 << 1 as u64;
    let mut v6154: u32 = v6153 & 140u32;
    let mut v6155: u32 = v6152.wrapping_add(10212422u32);
    let mut v6156: u32 = v6155.wrapping_sub(v6154);
    let mut v6157: u32 = v6156 ^ 1261774u32;
    let mut v6158: u32 = v6157 << 1 as u64;
    let mut v6159: u32 = v6158 & 75154u32;
    let mut v6160: u32 = v6157.wrapping_add(992074441u32);
    let mut v6161: u32 = v6160.wrapping_sub(v6159);
    let mut v6162: u32 = v6110 ^ 518829646u32;
    let mut v6163: u64 = v6162 as u64;
    let mut v6164: u64 = v6163 << 2 as u64;
    let mut v6165: u64 = v6164.wrapping_add((*s).v5356);
    let mut v6166: u64 = temari_payload_read_sized::<4>(ctx, v6165);
    let mut v6167: u32 = v6166 as u32;
    let mut v6168: u32 = v6167 << 1 as u64;
    let mut v6169: u32 = v6168 ^ 2946973482u32;
    let mut v6170: u32 = v6169 << 1 as u64;
    let mut v6171: u32 = v6170 & 2242043852u32;
    let mut v6172: u32 = v6169.wrapping_add(1121021926u32);
    let mut v6173: u32 = v6172.wrapping_sub(v6171);
    let mut v6174: u32 = (v6081 as u64 >> 24 as u64)
        as u32;
    let mut v6175: u64 = v6174 as u64;
    (*s).v6176 = (*s)
        .v6
        .wrapping_add(18446744073709551056 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6176, v6175);
    let mut v6178: u32 = v6174 << 2 as u64;
    let mut v6179: u32 = v6178 ^ 368u32;
    let mut v6180: u64 = v6179 as u64;
    let mut v6181: u64 = v6037.wrapping_add(v6180);
    let mut v6182: u64 = temari_payload_read_sized::<4>(ctx, v6181);
    let mut v6183: u32 = v6182 as u32;
    let mut v6184: u32 = v6174 ^ v6183;
    let mut v6185: u32 = v6184 ^ 2198557260u32;
    let mut v6186: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6185 as u64
    } else {
        (v6185 as u64)
            << (24 as u64 & 31 as u64)
            | v6185 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6187: u32 = v6161 ^ 1000951321u32;
    let mut v6188: u64 = v6187 as u64;
    let mut v6189: u32 = v6173 ^ v6167;
    let mut v6190: u32 = v6189 ^ 4074037001u32;
    let mut v6191: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6190 as u64
    } else {
        (v6190 as u64)
            << (16 as u64 & 31 as u64)
            | v6190 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6192: u64 = v6188 << 2 as u64;
    let mut v6193: u64 = v6192.wrapping_add(v5798);
    let mut v6194: u64 = temari_payload_read_sized::<4>(ctx, v6193);
    let mut v6195: u32 = v6194 as u32;
    let mut v6196: u64 = v6194 << 32 as u64;
    let mut v6197: u64 = (v6196 as i64 >> 32 as u64)
        as u64;
    let mut v6198: u64 = v6197 ^ (1058325080 as u64);
    let mut v6199: u64 = v6198.wrapping_mul(v6198);
    let mut v6200: u64 = v6199 << 1 as u64;
    let mut v6201: u64 = v6200 & (106435952 as u64);
    let mut v6202: u64 = v6199.wrapping_sub(v6201);
    let mut v6203: u32 = v6202 as u32;
    let mut v6204: u32 = v6203 << 4 as u64;
    let mut v6205: u32 = v6204.wrapping_add(2998971264u32);
    let mut v6206: u32 = v6205 ^ 2998971264u32;
    let mut v6207: u32 = v6206 << 1 as u64;
    let mut v6208: u32 = v6207 & 2926780256u32;
    let mut v6209: u32 = v6206.wrapping_add(1463390132u32);
    let mut v6210: u32 = v6209.wrapping_sub(v6208);
    let mut v6211: u32 = v6210 ^ v6195;
    let mut v6212: u32 = v6211 ^ 56867168u32;
    let mut v6213: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6212 as u64
    } else {
        (v6212 as u64)
            << (8 as u64 & 31 as u64)
            | v6212 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6214: u32 = v6213 ^ v6191;
    let mut v6215: u32 = v6143.wrapping_add(3357085126u32);
    let mut v6216: u32 = v6215.wrapping_sub(v6146);
    let mut v6217: u32 = v6214 ^ v6216;
    let mut v6218: u32 = v6217 ^ v6186;
    let mut v6219: u32 = v6218 ^ v6072;
    let mut v6220: u64 = v6219 as u64;
    let mut v6221: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5873);
    let mut v6222: u32 = v6221 as u32;
    let mut v6223: u32 = v6080 ^ v6222;
    let mut v6224: u64 = v6223 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v5873, v6224);
    let mut v6226: u32 = v6219 ^ v6080;
    let mut v6227: u64 = v6226 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v900, v6227);
    let mut v6229: u32 = v6226 ^ 3070484730u32;
    let mut v6230: u32 = v6229 ^ v6223;
    let mut v6231: u64 = v6230 as u64;
    let mut v6232: u32 = v6230 ^ v6081;
    let mut v6233: u64 = v6232 as u64;
    (*s).v6234 = (*s)
        .v6
        .wrapping_add(18446744073709550568 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6234, v6231);
    let mut v6236: u32 = (v6232 as u64 >> 24 as u64)
        as u32;
    let mut v6237: u64 = v6236 as u64;
    (*s).v6238 = (*s)
        .v6
        .wrapping_add(18446744073709550456 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6238, v6237);
    let mut v6240: u32 = v6236 << 2 as u64;
    let mut v6241: u32 = v6240 ^ 520u32;
    let mut v6242: u64 = v6241 as u64;
    let mut v6243: u64 = v6037.wrapping_add(v6242);
    let mut v6244: u64 = temari_payload_read_sized::<4>(ctx, v6243);
    let mut v6245: u32 = v6244 as u32;
    let mut v6246: u32 = v6245 ^ 4174214976u32;
    let mut v6247: u32 = v6236 ^ 2076583378u32;
    let mut v6248: u32 = v6247 & v6246;
    let mut v6249: u32 = v6247.wrapping_add(v6246);
    let mut v6250: u32 = (v6232 as u64 >> 8 as u64)
        as u32;
    let mut v6251: u32 = v6250 & 255u32;
    let mut v6252: u64 = v6251 as u64;
    (*s).v6253 = (*s)
        .v6
        .wrapping_add(18446744073709550496 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6253, v6252);
    let mut v6255: u32 = v6251 ^ 172u32;
    let mut v6256: u32 = (v6232 as u64 >> 7 as u64)
        as u32;
    let mut v6257: u32 = v6256 & 6u32;
    let mut v6258: u32 = v6255.wrapping_sub(v6257);
    let mut v6259: u32 = v6258.wrapping_add(124675u32);
    let mut v6260: u32 = v6259 ^ 35587u32;
    let mut v6261: u32 = v6260 << 1 as u64;
    let mut v6262: u32 = v6261 & 145534u32;
    let mut v6263: u32 = v6260.wrapping_add(776805439u32);
    let mut v6264: u32 = v6263.wrapping_sub(v6262);
    let mut v6265: u32 = v6251 ^ 54u32;
    let mut v6266: u32 = v6265 << 1 as u64;
    let mut v6267: u32 = v6266 & 76u32;
    let mut v6268: u32 = v6265.wrapping_add(3060695590u32);
    let mut v6269: u32 = v6268.wrapping_sub(v6267);
    let mut v6270: u32 = v6269 ^ 614678778u32;
    let mut v6271: u32 = v6270 << 1 as u64;
    let mut v6272: u32 = v6271 & 553681062u32;
    let mut v6273: u32 = v6270.wrapping_add(480403539u32);
    let mut v6274: u32 = v6273.wrapping_sub(v6272);
    let mut v6275: u32 = v6274 ^ 2389680679u32;
    let mut v6276: u64 = v6275 as u64;
    let mut v6277: u64 = v6276 << 2 as u64;
    let mut v6278: u64 = v6277.wrapping_add(v6037);
    let mut v6279: u64 = temari_payload_read_sized::<4>(ctx, v6278);
    let mut v6280: u32 = v6279 as u32;
    let mut v6281: u32 = v6248 << 1 as u64;
    let mut v6282: u32 = v6281 & 386681368u32;
    let mut v6283: u32 = v6248.wrapping_sub(v6282);
    let mut v6284: u32 = v6249 ^ 2146958333u32;
    let mut v6285: u32 = v6249 << 1 as u64;
    let mut v6286: u32 = v6285 & 4293916666u32;
    let mut v6287: u32 = v6283 << 1 as u64;
    let mut v6288: u32 = v6287.wrapping_add(2537541144u32);
    let mut v6289: u32 = v6288 ^ 1757426150u32;
    let mut v6290: u32 = v6289.wrapping_add(2u32);
    let mut v6291: u32 = v6290 ^ 4276874221u32;
    let mut v6292: u32 = v6290 << 1 as u64;
    let mut v6293: u32 = v6292 & 4258781144u32;
    let mut v6294: u32 = v6284.wrapping_add(2166102038u32);
    let mut v6295: u32 = v6294.wrapping_add(v6286);
    let mut v6296: u32 = v6295.wrapping_add(v6291);
    let mut v6297: u32 = v6296.wrapping_add(v6293);
    let mut v6298: u32 = (v6232 as u64 >> 16 as u64)
        as u32;
    let mut v6299: u32 = v6298 & 255u32;
    let mut v6300: u64 = v6299 as u64;
    (*s).v6301 = (*s)
        .v6
        .wrapping_add(18446744073709550368 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6301, v6300);
    let mut v6303: u32 = v6299 ^ 43u32;
    let mut v6304: u32 = v6303 << 1 as u64;
    let mut v6305: u32 = v6304 & 118u32;
    let mut v6306: u32 = v6303.wrapping_add(481459003u32);
    let mut v6307: u32 = v6306.wrapping_sub(v6305);
    let mut v6308: u32 = v6307 ^ 782646043u32;
    let mut v6309: u32 = v6308 << 1 as u64;
    let mut v6310: u32 = v6309 & 1613272812u32;
    let mut v6311: u32 = v6308.wrapping_add(901151606u32);
    let mut v6312: u32 = v6311.wrapping_sub(v6310);
    let mut v6313: u32 = v6312 ^ 128072642u32;
    let mut v6314: u64 = v6313 as u64;
    let mut v6315: u64 = v6314 << 2 as u64;
    let mut v6316: u64 = v6315.wrapping_add(v5798);
    let mut v6317: u64 = temari_payload_read_sized::<4>(ctx, v6316);
    let mut v6318: u32 = v6317 as u32;
    let mut v6319: u64 = v6317 << 32 as u64;
    let mut v6320: u64 = (v6319 as i64 >> 32 as u64)
        as u64;
    let mut v6321: u64 = v6320 ^ (1058325080 as u64);
    let mut v6322: u64 = v6321.wrapping_mul(v6321);
    let mut v6323: u64 = v6322 << 1 as u64;
    let mut v6324: u64 = v6323 & (159682580 as u64);
    let mut v6325: u64 = v6322.wrapping_sub(v6324);
    let mut v6326: u32 = v6325 as u32;
    let mut v6327: u32 = v6326 << 4 as u64;
    let mut v6328: u32 = v6327.wrapping_add(1277460640u32);
    let mut v6329: u32 = v6328 ^ 1277460640u32;
    let mut v6330: u32 = v6329 & 905469488u32;
    let mut v6331: u32 = v6328 & 546849296u32;
    let mut v6332: u32 = v6330 ^ v6331;
    let mut v6333: u32 = v6329.wrapping_add(358620198u32);
    let mut v6334: u32 = v6332 << 1 as u64;
    let mut v6335: u32 = v6333.wrapping_sub(v6334);
    let mut v6336: u32 = v6232 & 255u32;
    let mut v6337: u64 = v6336 as u64;
    (*s).v6338 = (*s)
        .v6
        .wrapping_add(18446744073709550472 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6338, v6337);
    (*s).v6340 = (*s)
        .v6
        .wrapping_add(18446744073709550512 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6340, v6233);
    let mut v6342: u32 = v6336 ^ 232u32;
    let mut v6343: u32 = v6342 << 1 as u64;
    let mut v6344: u32 = v6343 & 102u32;
    let mut v6345: u32 = v6342.wrapping_add(1324032051u32);
    let mut v6346: u32 = v6345.wrapping_sub(v6344);
    let mut v6347: u32 = v6346 ^ 373634323u32;
    let mut v6348: u32 = v6347 << 1 as u64;
    let mut v6349: u32 = v6348 & 811336820u32;
    let mut v6350: u32 = v6347.wrapping_add(993985082u32);
    let mut v6351: u32 = v6350.wrapping_sub(v6349);
    let mut v6352: u32 = v6264 ^ v6280;
    let mut v6353: u32 = v6352 ^ 2907120157u32;
    let mut v6354: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6353 as u64
    } else {
        (v6353 as u64)
            << (8 as u64 & 31 as u64)
            | v6353 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6355: u32 = v6351 ^ 1670453174u32;
    let mut v6356: u64 = v6355 as u64;
    let mut v6357: u64 = v6356 << 2 as u64;
    let mut v6358: u64 = v6357.wrapping_add(v5798);
    let mut v6359: u64 = temari_payload_read_sized::<4>(ctx, v6358);
    let mut v6360: u32 = v6359 as u32;
    let mut v6361: u64 = v6359 << 32 as u64;
    let mut v6362: u64 = (v6361 as i64 >> 32 as u64)
        as u64;
    let mut v6363: u64 = v6362 ^ (1058325080 as u64);
    let mut v6364: u64 = v6363.wrapping_mul(v6363);
    let mut v6365: u64 = v6364 << 1 as u64;
    let mut v6366: u64 = v6365 & (248726924 as u64);
    let mut v6367: u64 = v6364.wrapping_sub(v6366);
    let mut v6368: u32 = v6367 as u32;
    let mut v6369: u32 = v6368 << 4 as u64;
    let mut v6370: u32 = v6369.wrapping_add(4137299040u32);
    let mut v6371: u32 = v6370 ^ 4137299040u32;
    let mut v6372: u32 = v6371 << 1 as u64;
    let mut v6373: u32 = v6372 & 805747328u32;
    let mut v6374: u32 = v6371.wrapping_add(402873668u32);
    let mut v6375: u32 = v6374.wrapping_sub(v6373);
    let mut v6376: u32 = v6375 ^ v6360;
    let mut v6377: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6297 as u64
    } else {
        (v6297 as u64)
            << (24 as u64 & 31 as u64)
            | v6297 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6378: u32 = v6335 ^ v6318;
    let mut v6379: u32 = v6378 ^ 1094331122u32;
    let mut v6380: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6379 as u64
    } else {
        (v6379 as u64)
            << (16 as u64 & 31 as u64)
            | v6379 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6381: u32 = v6376 ^ v6380;
    let mut v6382: u32 = v6381 ^ v6354;
    let mut v6383: u32 = v6382 ^ v6377;
    let mut v6384: u32 = v6383 ^ v6219;
    let mut v6385: u64 = v6384 as u64;
    (*s).v6386 = (*s)
        .v6
        .wrapping_add(18446744073709550752 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6386, v6385);
    let mut v6388: u32 = v6384 ^ 927970600u32;
    let mut v6389: u32 = v6388 ^ v6229;
    let mut v6390: u64 = v6389 as u64;
    (*s).v6391 = (*s)
        .v6
        .wrapping_add(18446744073709550712 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6391, v6390);
    let mut v6393: u32 = v6389 ^ 3234691300u32;
    let mut v6394: u32 = v6230 ^ 311723332u32;
    let mut v6395: u32 = v6393 ^ v6394;
    let mut v6396: u64 = v6395 as u64;
    (*s).v6397 = (*s)
        .v6
        .wrapping_add(18446744073709551408 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6397, v6396);
    (*s).v6399 = (*s)
        .v6
        .wrapping_add(18446744073709550960 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6399, v6396);
    let mut v6401: u32 = v6395 & 255u32;
    let mut v6402: u64 = v6401 as u64;
    (*s).v6403 = (*s)
        .v6
        .wrapping_add(18446744073709550936 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6403, v6402);
    let mut v6405: u32 = (v6395 as u64 >> 8 as u64)
        as u32;
    let mut v6406: u32 = v6405 & 255u32;
    let mut v6407: u64 = v6406 as u64;
    (*s).v6408 = (*s)
        .v6
        .wrapping_add(18446744073709550976 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6408, v6407);
    let mut v6410: u32 = v6395 ^ v6232;
    let mut v6411: u32 = v6410 & 255u32;
    let mut v6412: u64 = v6411 as u64;
    (*s).v6413 = (*s)
        .v6
        .wrapping_add(18446744073709551024 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6413, v6412);
    let mut v6415: u32 = v6411 ^ 187u32;
    let mut v6416: u32 = v6415 << 1 as u64;
    let mut v6417: u32 = v6416 & 240u32;
    let mut v6418: u32 = v6415.wrapping_add(1462074232u32);
    let mut v6419: u32 = v6418.wrapping_sub(v6417);
    let mut v6420: u32 = v6419 ^ 253033342u32;
    let mut v6421: u32 = v6420 << 1 as u64;
    let mut v6422: u32 = v6421 & 4391634u32;
    let mut v6423: u32 = v6420.wrapping_add(31961449u32);
    let mut v6424: u32 = v6423.wrapping_sub(v6422);
    let mut v6425: u32 = (v6410 as u64 >> 24 as u64)
        as u32;
    let mut v6426: u64 = v6425 as u64;
    (*s).v6427 = (*s)
        .v6
        .wrapping_add(18446744073709551080 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6427, v6426);
    let mut v6429: u32 = v6424 ^ 1507209536u32;
    let mut v6430: u64 = v6429 as u64;
    let mut v6431: u64 = temari_payload_read_sized::<8>(ctx, (*s).v933);
    let mut v6432: u64 = v6431
        .wrapping_add(18446744073657387105 as u64);
    let mut v6433: u32 = v6425 << 2 as u64;
    let mut v6434: u32 = v6433 ^ 940u32;
    let mut v6435: u64 = v6434 as u64;
    let mut v6436: u64 = v6432.wrapping_add(v6435);
    let mut v6437: u64 = temari_payload_read_sized::<4>(ctx, v6436);
    let mut v6438: u32 = v6437 as u32;
    let mut v6439: u32 = v6438 << 1 as u64;
    let mut v6440: u32 = v6439.wrapping_add(348540114u32);
    let mut v6441: u32 = v6440 & 676142280u32;
    let mut v6442: u32 = v6438.wrapping_add(2659824845u32);
    let mut v6443: u32 = v6442.wrapping_sub(v6441);
    let mut v6444: u32 = v6443 ^ 2406417673u32;
    let mut v6445: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6444 as u64
    } else {
        (v6444 as u64)
            << (24 as u64 & 31 as u64)
            | v6444 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6446: u64 = v6430 << 2 as u64;
    let mut v6447: u64 = v6446.wrapping_add(v5798);
    let mut v6448: u64 = temari_payload_read_sized::<4>(ctx, v6447);
    let mut v6449: u32 = v6448 as u32;
    let mut v6450: u32 = v6445 ^ v6449;
    let mut v6451: u64 = v6448 << 32 as u64;
    let mut v6452: u64 = (v6451 as i64 >> 32 as u64)
        as u64;
    let mut v6453: u64 = v6452 ^ (1058325080 as u64);
    let mut v6454: u64 = v6453.wrapping_mul(v6453);
    let mut v6455: u64 = v6454 << 1 as u64;
    let mut v6456: u64 = v6455 & (243882546 as u64);
    let mut v6457: u64 = v6454.wrapping_sub(v6456);
    let mut v6458: u32 = v6457 as u32;
    let mut v6459: u32 = v6458 << 4 as u64;
    let mut v6460: u32 = v6459.wrapping_add(4098544016u32);
    let mut v6461: u32 = v6460 ^ 4098544016u32;
    let mut v6462: u32 = v6461 << 1 as u64;
    let mut v6463: u32 = v6462 & 3921631520u32;
    let mut v6464: u32 = v6461.wrapping_add(1960815766u32);
    let mut v6465: u32 = v6464.wrapping_sub(v6463);
    let mut v6466: u32 = (v6410 as u64 >> 16 as u64)
        as u32;
    let mut v6467: u32 = v6466 & 255u32;
    let mut v6468: u64 = v6467 as u64;
    (*s).v6469 = (*s)
        .v6
        .wrapping_add(18446744073709551000 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6469, v6468);
    let mut v6471: u32 = v6467 ^ 78u32;
    let mut v6472: u32 = v6471 << 1 as u64;
    let mut v6473: u32 = v6472 & 158u32;
    let mut v6474: u32 = v6471.wrapping_add(539615567u32);
    let mut v6475: u32 = v6474.wrapping_sub(v6473);
    let mut v6476: u32 = v6475 ^ 203805507u32;
    let mut v6477: u32 = v6476 << 1 as u64;
    let mut v6478: u32 = v6477 & 1343752594u32;
    let mut v6479: u32 = v6476.wrapping_add(998098121u32);
    let mut v6480: u32 = v6479.wrapping_sub(v6478);
    let mut v6481: u32 = v6480 ^ 393344554u32;
    let mut v6482: u64 = v6481 as u64;
    let mut v6483: u64 = v6482 << 2 as u64;
    let mut v6484: u64 = v6483.wrapping_add(v6432);
    let mut v6485: u64 = temari_payload_read_sized::<4>(ctx, v6484);
    let mut v6486: u32 = v6485 as u32;
    let mut v6487: u32 = v6486 << 1 as u64;
    let mut v6488: u32 = v6487.wrapping_add(348540114u32);
    let mut v6489: u32 = v6488 & 2097617056u32;
    let mut v6490: u32 = v6486.wrapping_add(3370562233u32);
    let mut v6491: u32 = v6490.wrapping_sub(v6489);
    let mut v6492: u32 = v6491 ^ 2781480765u32;
    let mut v6493: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6492 as u64
    } else {
        (v6492 as u64)
            << (16 as u64 & 31 as u64)
            | v6492 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6494: u32 = v6450 ^ v6493;
    let mut v6495: u32 = v6494 ^ v6465;
    let mut v6496: u32 = (v6410 as u64 >> 8 as u64)
        as u32;
    let mut v6497: u32 = v6496 & 255u32;
    let mut v6498: u64 = v6497 as u64;
    (*s).v6499 = (*s)
        .v6
        .wrapping_add(18446744073709550800 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6499, v6498);
    let mut v6501: u32 = v6497 ^ 28u32;
    let mut v6502: u32 = (v6410 as u64 >> 7 as u64)
        as u32;
    let mut v6503: u32 = v6502 & 68u32;
    let mut v6504: u32 = v6501.wrapping_sub(v6503);
    let mut v6505: u32 = v6504.wrapping_add(45882146u32);
    let mut v6506: u32 = v6505 ^ 12440159u32;
    let mut v6507: u32 = v6506 << 1 as u64;
    let mut v6508: u32 = v6507 & 67114980u32;
    let mut v6509: u32 = v6506.wrapping_add(1929251826u32);
    let mut v6510: u32 = v6509.wrapping_sub(v6508);
    let mut v6511: u32 = v6510 ^ 1895809602u32;
    let mut v6512: u64 = v6511 as u64;
    let mut v6513: u64 = v6512 << 2 as u64;
    let mut v6514: u64 = v6513.wrapping_add(v5798);
    let mut v6515: u64 = temari_payload_read_sized::<4>(ctx, v6514);
    let mut v6516: u32 = v6515 as u32;
    let mut v6517: u64 = v6515 << 32 as u64;
    let mut v6518: u64 = (v6517 as i64 >> 32 as u64)
        as u64;
    let mut v6519: u64 = v6518 ^ (1058325080 as u64);
    let mut v6520: u64 = v6519.wrapping_mul(v6519);
    let mut v6521: u64 = v6520 << 1 as u64;
    let mut v6522: u64 = v6521 & (258817220 as u64);
    let mut v6523: u64 = v6520.wrapping_sub(v6522);
    let mut v6524: u32 = v6523 as u32;
    let mut v6525: u32 = v6524 << 4 as u64;
    let mut v6526: u32 = v6525.wrapping_add(2070537760u32);
    let mut v6527: u32 = v6526 ^ 2070537760u32;
    let mut v6528: u32 = v6527 << 1 as u64;
    let mut v6529: u32 = v6528 & 2944436736u32;
    let mut v6530: u32 = v6527.wrapping_add(1472218377u32);
    let mut v6531: u32 = v6530.wrapping_sub(v6529);
    let mut v6532: u32 = v6531 ^ v6516;
    let mut v6533: u32 = v6532 ^ 60453853u32;
    let mut v6534: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6533 as u64
    } else {
        (v6533 as u64)
            << (8 as u64 & 31 as u64)
            | v6533 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6535: u32 = v6495 ^ v6534;
    let mut v6536: u32 = v6535 ^ v6388;
    let mut v6537: u64 = v6536 as u64;
    (*s).v6538 = (*s)
        .v6
        .wrapping_add(18446744073709550264 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6538, v6537);
    let mut v6540: u32 = v6536 ^ 812112404u32;
    let mut v6541: u32 = v6540 ^ v6394;
    let mut v6542: u64 = v6541 as u64;
    (*s).v6543 = (*s)
        .v6
        .wrapping_add(18446744073709551240 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6543, v6542);
    let mut v6545: u32 = v6410 ^ v6541;
    let mut v6546: u32 = (v6545 as u64 >> 24 as u64)
        as u32;
    let mut v6547: u64 = v6546 as u64;
    (*s).v6548 = (*s)
        .v6
        .wrapping_add(18446744073709550592 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6548, v6547);
    let mut v6550: u32 = v6546 << 1 as u64;
    let mut v6551: u32 = v6550 ^ 102u32;
    let mut v6552: u32 = v6551 << 1 as u64;
    let mut v6553: u32 = v6552 & 240u32;
    let mut v6554: u32 = v6551.wrapping_add(248u32);
    let mut v6555: u32 = v6554.wrapping_sub(v6553);
    let mut v6556: u32 = v6555 & 254u32;
    let mut v6557: u32 = v6556 ^ 118u32;
    let mut v6558: u32 = v6557 << 1 as u64;
    let mut v6559: u32 = v6558 & 232u32;
    let mut v6560: u32 = v6557.wrapping_add(363949429u32);
    let mut v6561: u32 = v6560.wrapping_sub(v6559);
    let mut v6562: u32 = v6561 ^ 212954105u32;
    let mut v6563: u32 = v6562 << 1 as u64;
    let mut v6564: u32 = v6563 & 301993144u32;
    let mut v6565: u32 = v6562.wrapping_add(1762428509u32);
    let mut v6566: u32 = v6565.wrapping_sub(v6564);
    let mut v6567: u32 = v6545 & 255u32;
    let mut v6568: u64 = v6567 as u64;
    let mut v6569: u32 = v6545 << 1 as u64;
    let mut v6570: u32 = (v6545 as u64 >> 8 as u64)
        as u32;
    let mut v6571: u32 = v6570 & 255u32;
    let mut v6572: u64 = v6571 as u64;
    (*s).v6573 = (*s)
        .v6
        .wrapping_add(18446744073709550896 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6573, v6572);
    let mut v6575: u32 = (v6545 as u64 >> 31 as u64)
        as u32;
    let mut v6576: u32 = v6566 ^ 1879867487u32;
    let mut v6577: u32 = v6576 | v6575;
    let mut v6578: u32 = v6577 & 535687167u32;
    let mut v6579: u32 = v6576 & 178257928u32;
    let mut v6580: u32 = v6578 ^ v6579;
    let mut v6581: u32 = v6580 << 1 as u64;
    let mut v6582: u32 = v6577.wrapping_sub(v6581);
    let mut v6583: u32 = v6582.wrapping_add(357429239u32);
    (*s).v6584 = (*s)
        .v6
        .wrapping_add(18446744073709550552 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6584, v6568);
    let mut v6586: u32 = v6567 ^ 99u32;
    let mut v6587: u32 = v6569 & 56u32;
    let mut v6588: u32 = v6586.wrapping_sub(v6587);
    let mut v6589: u32 = v6588.wrapping_add(2957852u32);
    let mut v6590: u32 = v6589 ^ 946748u32;
    let mut v6591: u32 = v6590 << 1 as u64;
    let mut v6592: u32 = v6591 & 4228128u32;
    let mut v6593: u32 = v6590.wrapping_add(434653712u32);
    let mut v6594: u32 = v6593.wrapping_sub(v6592);
    let mut v6595: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6573);
    let mut v6596: u32 = v6595 as u32;
    let mut v6597: u32 = v6596 ^ 131u32;
    let mut v6598: u32 = v6597 << 1 as u64;
    let mut v6599: u32 = v6598 & 4294967250u32;
    let mut v6600: u32 = v6597.wrapping_add(193373161u32);
    let mut v6601: u32 = v6600.wrapping_sub(v6599);
    let mut v6602: u32 = v6601 ^ 121014845u32;
    let mut v6603: u32 = v6602 << 1 as u64;
    let mut v6604: u32 = v6603 & 287316532u32;
    let mut v6605: u32 = v6602.wrapping_add(1234275610u32);
    let mut v6606: u32 = v6605.wrapping_sub(v6604);
    let mut v6607: u32 = v6594 ^ 432741024u32;
    let mut v6608: u64 = v6607 as u64;
    let mut v6609: u32 = v6606 ^ 1159832721u32;
    let mut v6610: u64 = v6609 as u64;
    let mut v6611: u64 = v6610 << 2 as u64;
    let mut v6612: u64 = v6611.wrapping_add(v6432);
    let mut v6613: u64 = temari_payload_read_sized::<4>(ctx, v6612);
    let mut v6614: u32 = v6613 as u32;
    let mut v6615: u32 = v6614 << 1 as u64;
    let mut v6616: u32 = v6615.wrapping_add(348540114u32);
    let mut v6617: u32 = v6616 & 1103111738u32;
    let mut v6618: u32 = v6614.wrapping_add(2873309574u32);
    let mut v6619: u32 = v6618.wrapping_sub(v6617);
    let mut v6620: u32 = v6619 ^ 3148454000u32;
    let mut v6621: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6620 as u64
    } else {
        (v6620 as u64)
            << (8 as u64 & 31 as u64)
            | v6620 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6622: u64 = v6608 << 2 as u64;
    let mut v6623: u64 = v6622.wrapping_add(v6037);
    let mut v6624: u64 = temari_payload_read_sized::<4>(ctx, v6623);
    let mut v6625: u32 = v6624 as u32;
    let mut v6626: u32 = v6621 ^ v6625;
    let mut v6627: u32 = v6393 ^ v6540;
    let mut v6628: u64 = v6627 as u64;
    (*s).v6629 = (*s)
        .v6
        .wrapping_add(18446744073709550816 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6629, v6628);
    let mut v6631: u32 = v6567 ^ 193u32;
    let mut v6632: u32 = v6631 << 1 as u64;
    let mut v6633: u32 = v6632 & 254u32;
    let mut v6634: u32 = v6631.wrapping_add(20696191u32);
    let mut v6635: u32 = v6634.wrapping_sub(v6633);
    let mut v6636: u32 = (v6545 as u64 >> 16 as u64)
        as u32;
    let mut v6637: u32 = v6636 & 255u32;
    let mut v6638: u64 = v6637 as u64;
    (*s).v6639 = (*s)
        .v6
        .wrapping_add(18446744073709550720 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6639, v6638);
    let mut v6641: u32 = v6637 ^ 182u32;
    let mut v6642: u32 = v6641 << 1 as u64;
    let mut v6643: u32 = v6642 & 480u32;
    let mut v6644: u32 = v6641.wrapping_add(1694019568u32);
    let mut v6645: u32 = v6644.wrapping_sub(v6643);
    let mut v6646: u32 = v6645 ^ 636927824u32;
    let mut v6647: u32 = v6646 << 1 as u64;
    let mut v6648: u32 = v6647 & 34610480u32;
    let mut v6649: u32 = v6646.wrapping_add(927534744u32);
    let mut v6650: u32 = v6649.wrapping_sub(v6648);
    let mut v6651: u32 = v6637 ^ 206u32;
    let mut v6652: u32 = v6651 << 1 as u64;
    let mut v6653: u32 = v6652 & 8u32;
    let mut v6654: u32 = v6651.wrapping_add(339685892u32);
    let mut v6655: u32 = v6654.wrapping_sub(v6653);
    let mut v6656: u32 = v6655 ^ 1679790788u32;
    let mut v6657: u32 = v6656 << 1 as u64;
    let mut v6658: u32 = v6657 & 541131362u32;
    let mut v6659: u32 = v6656.wrapping_add(455591217u32);
    let mut v6660: u32 = v6659.wrapping_sub(v6658);
    let mut v6661: u32 = v6660 ^ 1795646805u32;
    let mut v6662: u64 = v6661 as u64;
    let mut v6663: u64 = v6662 << 2 as u64;
    let mut v6664: u64 = v6663.wrapping_add(v6037);
    let mut v6665: u64 = temari_payload_read_sized::<4>(ctx, v6664);
    let mut v6666: u32 = v6665 as u32;
    let mut v6667: u32 = v6635 ^ 5860413u32;
    let mut v6668: u32 = v6667 << 1 as u64;
    let mut v6669: u32 = v6668 & 38031078u32;
    let mut v6670: u32 = v6667.wrapping_add(254699379u32);
    let mut v6671: u32 = v6670.wrapping_sub(v6669);
    let mut v6672: u32 = v6583 << 7 as u64;
    let mut v6673: u32 = v6672 & 128u32;
    let mut v6674: u32 = 647234033u32.wrapping_sub(v6673);
    let mut v6675: u32 = v6674 ^ 126096361u32;
    let mut v6676: u32 = v6675 << 1 as u64;
    let mut v6677: u32 = v6676 & 33555760u32;
    let mut v6678: u32 = v6675.wrapping_add(1193668541u32);
    let mut v6679: u32 = v6678.wrapping_sub(v6677);
    let mut v6680: u32 = (v6583 as u64 >> 1 as u64)
        as u32;
    let mut v6681: u32 = v6679 ^ 1714814373u32;
    let mut v6682: u32 = v6680 ^ 178714548u32;
    let mut v6683: u32 = v6681 | v6682;
    let mut v6684: u32 = v6683 << 1 as u64;
    let mut v6685: u32 = v6684 & 301246356u32;
    let mut v6686: u32 = v6683.wrapping_add(1224365002u32);
    let mut v6687: u32 = v6686.wrapping_sub(v6685);
    let mut v6688: u32 = v6687 ^ 1224364965u32;
    let mut v6689: u64 = v6688 as u64;
    let mut v6690: u64 = v6689 << 2 as u64;
    let mut v6691: u64 = v6690.wrapping_add(v6432);
    let mut v6692: u64 = temari_payload_read_sized::<4>(ctx, v6691);
    let mut v6693: u32 = v6692 as u32;
    let mut v6694: u32 = v6693 << 1 as u64;
    let mut v6695: u32 = v6694.wrapping_add(348540114u32);
    let mut v6696: u32 = v6695 & 3235219658u32;
    let mut v6697: u32 = v6693.wrapping_add(3939363534u32);
    let mut v6698: u32 = v6697.wrapping_sub(v6696);
    let mut v6699: u32 = v6650 ^ v6666;
    let mut v6700: u32 = v6699 ^ 4115418356u32;
    let mut v6701: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6700 as u64
    } else {
        (v6700 as u64)
            << (16 as u64 & 31 as u64)
            | v6700 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6702: u32 = v6698 ^ 4213395208u32;
    let mut v6703: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6702 as u64
    } else {
        (v6702 as u64)
            << (24 as u64 & 31 as u64)
            | v6702 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6704: u32 = v6626 ^ v6703;
    let mut v6705: u32 = v6704 ^ v6671;
    let mut v6706: u32 = v6705 ^ v6701;
    let mut v6707: u32 = v6706 ^ v6540;
    let mut v6708: u64 = v6707 as u64;
    (*s).v6709 = (*s)
        .v6
        .wrapping_add(18446744073709550688 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6709, v6708);
    let mut v6711: u32 = v6707 ^ 415653776u32;
    let mut v6712: u32 = v6711 ^ v6627;
    let mut v6713: u64 = v6712 as u64;
    (*s).v6714 = (*s)
        .v6
        .wrapping_add(18446744073709551192 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6714, v6713);
    let mut v6716: u32 = v6712 ^ v6410;
    let mut v6717: u64 = v6716 as u64;
    let mut v6718: u32 = v6716 & 255u32;
    let mut v6719: u64 = v6718 as u64;
    (*s).v6720 = (*s)
        .v6
        .wrapping_add(18446744073709551040 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6720, v6719);
    let mut v6722: u32 = v6718 ^ 49u32;
    let mut v6723: u32 = v6722 << 1 as u64;
    let mut v6724: u32 = v6723 & 154u32;
    let mut v6725: u32 = v6722.wrapping_add(837126989u32);
    let mut v6726: u32 = v6725.wrapping_sub(v6724);
    let mut v6727: u32 = v6726 ^ 468028011u32;
    let mut v6728: u32 = v6727 << 1 as u64;
    let mut v6729: u32 = v6728 & 1342184584u32;
    let mut v6730: u32 = v6727.wrapping_add(1026240068u32);
    let mut v6731: u32 = v6730.wrapping_sub(v6729);
    let mut v6732: u32 = (v6716 as u64 >> 8 as u64)
        as u32;
    let mut v6733: u32 = v6732 & 255u32;
    let mut v6734: u64 = v6733 as u64;
    (*s).v6735 = (*s)
        .v6
        .wrapping_add(18446744073709550776 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6735, v6734);
    let mut v6737: u32 = v6733 ^ 63u32;
    let mut v6738: u32 = v6737 << 1 as u64;
    let mut v6739: u32 = v6738 & 286u32;
    let mut v6740: u32 = v6737.wrapping_add(537121423u32);
    let mut v6741: u32 = v6740.wrapping_sub(v6739);
    let mut v6742: u32 = v6741 ^ 4444937u32;
    let mut v6743: u32 = v6742 << 1 as u64;
    let mut v6744: u32 = v6743 & 1073743602u32;
    let mut v6745: u32 = v6742.wrapping_add(1813590905u32);
    let mut v6746: u32 = v6745.wrapping_sub(v6744);
    let mut v6747: u32 = v6731 ^ 388706056u32;
    let mut v6748: u64 = v6747 as u64;
    let mut v6749: u64 = temari_payload_read_sized::<8>(ctx, (*s).v775);
    let mut v6750: u64 = v6749
        .wrapping_add(18446744073218305093 as u64);
    let mut v6751: u64 = v6748 << 2 as u64;
    let mut v6752: u64 = v6751.wrapping_add(v6750);
    let mut v6753: u64 = temari_payload_read_sized::<4>(ctx, v6752);
    let mut v6754: u32 = v6753 as u32;
    let mut v6755: u64 = v6753 << 1 as u64;
    let mut v6756: u64 = v6755 & (4294967294 as u64);
    let mut v6757: u64 = v6756 ^ (2946973482 as u64);
    let mut v6758: u64 = v6757 << 1 as u64;
    let mut v6759: u64 = v6758 & (2113613660 as u64);
    let mut v6760: u64 = v6757.wrapping_sub(v6759);
    let mut v6761: u32 = v6760 as u32;
    let mut v6762: u32 = v6761.wrapping_add(1056806831u32);
    let mut v6763: u32 = v6746 ^ 1280914003u32;
    let mut v6764: u64 = v6763 as u64;
    let mut v6765: u64 = v6764 << 2 as u64;
    let mut v6766: u64 = v6765.wrapping_add(v5798);
    let mut v6767: u64 = temari_payload_read_sized::<4>(ctx, v6766);
    let mut v6768: u32 = v6767 as u32;
    let mut v6769: u64 = v6767 << 32 as u64;
    let mut v6770: u64 = (v6769 as i64 >> 32 as u64)
        as u64;
    let mut v6771: u64 = v6770 ^ (1058325080 as u64);
    let mut v6772: u64 = v6771.wrapping_mul(v6771);
    let mut v6773: u64 = v6772 << 1 as u64;
    let mut v6774: u64 = v6773 & (80006620 as u64);
    let mut v6775: u64 = v6772.wrapping_sub(v6774);
    let mut v6776: u32 = v6775 as u32;
    let mut v6777: u32 = v6776 << 4 as u64;
    let mut v6778: u32 = v6777.wrapping_add(640052960u32);
    let mut v6779: u32 = v6778 ^ 640052960u32;
    let mut v6780: u32 = v6779 << 1 as u64;
    let mut v6781: u32 = v6780 & 2381230208u32;
    let mut v6782: u32 = v6779.wrapping_add(1190615105u32);
    let mut v6783: u32 = v6782.wrapping_sub(v6781);
    (*s).v6784 = (*s)
        .v6
        .wrapping_add(18446744073709550120 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6784, v6717);
    let mut v6786: u32 = (v6716 as u64 >> 24 as u64)
        as u32;
    let mut v6787: u64 = v6786 as u64;
    (*s).v6788 = (*s)
        .v6
        .wrapping_add(18446744073709550880 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6788, v6787);
    let mut v6790: u32 = v6786 << 2 as u64;
    let mut v6791: u32 = v6790 ^ 240u32;
    let mut v6792: u64 = v6791 as u64;
    let mut v6793: u64 = v6432.wrapping_add(v6792);
    let mut v6794: u64 = temari_payload_read_sized::<4>(ctx, v6793);
    let mut v6795: u64 = v6794 << 1 as u64;
    let mut v6796: u64 = v6795
        .wrapping_add(80104658 as u64);
    let mut v6797: u64 = v6796 & (168132562 as u64);
    let mut v6798: u64 = v6794.wrapping_sub(v6797);
    let mut v6799: u32 = v6798 as u32;
    let mut v6800: u32 = v6799.wrapping_add(2405819986u32);
    let mut v6801: u32 = (v6716 as u64 >> 16 as u64)
        as u32;
    let mut v6802: u32 = v6801 & 255u32;
    let mut v6803: u64 = v6802 as u64;
    (*s).v6804 = (*s)
        .v6
        .wrapping_add(18446744073709550888 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6804, v6803);
    let mut v6806: u32 = v6802 ^ 234u32;
    let mut v6807: u32 = v6806 << 1 as u64;
    let mut v6808: u32 = v6807 & 52u32;
    let mut v6809: u32 = v6806.wrapping_add(438077466u32);
    let mut v6810: u32 = v6809.wrapping_sub(v6808);
    let mut v6811: u32 = v6810 ^ 2318699038u32;
    let mut v6812: u32 = v6811 << 1 as u64;
    let mut v6813: u32 = v6812 & 541071260u32;
    let mut v6814: u32 = v6811.wrapping_add(3686247374u32);
    let mut v6815: u32 = v6814.wrapping_sub(v6813);
    let mut v6816: u32 = v6815 ^ 1268754814u32;
    let mut v6817: u64 = v6816 as u64;
    let mut v6818: u64 = v6817 << 2 as u64;
    let mut v6819: u64 = v6818.wrapping_add(v5798);
    let mut v6820: u64 = temari_payload_read_sized::<4>(ctx, v6819);
    let mut v6821: u32 = v6820 as u32;
    let mut v6822: u64 = v6820 << 32 as u64;
    let mut v6823: u64 = (v6822 as i64 >> 32 as u64)
        as u64;
    let mut v6824: u64 = v6823 ^ (1058325080 as u64);
    let mut v6825: u64 = v6824.wrapping_mul(v6824);
    let mut v6826: u64 = v6825 << 1 as u64;
    let mut v6827: u64 = v6826 & (189247134 as u64);
    let mut v6828: u64 = v6825.wrapping_sub(v6827);
    let mut v6829: u32 = v6828 as u32;
    let mut v6830: u32 = v6829 << 4 as u64;
    let mut v6831: u32 = v6830.wrapping_add(1513977072u32);
    let mut v6832: u32 = v6831 ^ 1513977072u32;
    let mut v6833: u32 = v6832 << 1 as u64;
    let mut v6834: u32 = v6833 & 2728645728u32;
    let mut v6835: u32 = v6832.wrapping_add(1364322876u32);
    let mut v6836: u32 = v6835.wrapping_sub(v6834);
    let mut v6837: u32 = v6800 ^ 2655728772u32;
    let mut v6838: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6837 as u64
    } else {
        (v6837 as u64)
            << (24 as u64 & 31 as u64)
            | v6837 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6839: u32 = v6783 ^ v6768;
    let mut v6840: u32 = v6839 ^ 313355925u32;
    let mut v6841: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6840 as u64
    } else {
        (v6840 as u64)
            << (8 as u64 & 31 as u64)
            | v6840 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6842: u32 = v6836 ^ v6821;
    let mut v6843: u32 = v6842 ^ 84663528u32;
    let mut v6844: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6843 as u64
    } else {
        (v6843 as u64)
            << (16 as u64 & 31 as u64)
            | v6843 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6845: u32 = v6762 ^ v6754;
    let mut v6846: u32 = v6845 ^ v6838;
    let mut v6847: u32 = v6846 ^ v6841;
    let mut v6848: u32 = v6847 ^ v6844;
    let mut v6849: u32 = v6848 ^ v6711;
    let mut v6850: u64 = v6849 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v687, v6850);
    let mut v6852: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3364);
    let mut v6853: u32 = v6852 as u32;
    let mut v6854: u64 = v6852 & (4294967295 as u64);
    (*s).v6855 = (*s)
        .v6
        .wrapping_add(18446744073709550824 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6855, v6854);
    (*s).v6857 = (*s)
        .v6
        .wrapping_add(18446744073709550672 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6857, v6854);
    let mut v6859: u64 = v6852 & (255 as u64);
    (*s).v6860 = (*s)
        .v6
        .wrapping_add(18446744073709550704 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6860, v6859);
    let mut v6862: u64 = v6852 >> 8 as u64;
    let mut v6863: u64 = v6862 & (255 as u64);
    (*s).v6864 = (*s)
        .v6
        .wrapping_add(18446744073709550744 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6864, v6863);
    let mut v6866: u32 = v6853 << 1 as u64;
    let mut v6867: u32 = v6866 ^ 4073004022u32;
    let mut v6868: u32 = v6867 << 1 as u64;
    let mut v6869: u32 = v6868 & 44u32;
    let mut v6870: u32 = v6867.wrapping_add(278u32);
    let mut v6871: u32 = v6870.wrapping_sub(v6869);
    let mut v6872: u64 = v6871 as u64;
    (*s).v6873 = (*s)
        .v6
        .wrapping_add(18446744073709550664 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6873, v6872);
    let mut v6875: u64 = temari_payload_read_sized::<8>(ctx, (*s).v923);
    let mut v6876: u32 = v6875 as u32;
    let mut v6877: u32 = v6876 ^ 188u32;
    let mut v6878: u32 = v6877 << 1 as u64;
    let mut v6879: u32 = v6878 & 4294967178u32;
    let mut v6880: u32 = v6877.wrapping_add(153029061u32);
    let mut v6881: u32 = v6880.wrapping_sub(v6879);
    let mut v6882: u32 = v6876 ^ 84u32;
    let mut v6883: u32 = v6882 << 1 as u64;
    let mut v6884: u32 = v6883 & 4294967168u32;
    let mut v6885: u32 = v6882.wrapping_sub(v6884);
    let mut v6886: u32 = v6885 ^ 32u32;
    let mut v6887: u32 = v6885 << 1 as u64;
    let mut v6888: u32 = v6887.wrapping_add(384u32);
    let mut v6889: u32 = v6888 & 546u32;
    let mut v6890: u32 = v6881 ^ 24841676u32;
    let mut v6891: u32 = v6890 << 1 as u64;
    let mut v6892: u32 = v6891 & 13108918u32;
    let mut v6893: u32 = v6890.wrapping_add(1676976987u32);
    let mut v6894: u32 = v6893.wrapping_sub(v6892);
    let mut v6895: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v6896: u32 = v6895 as u32;
    let mut v6897: u32 = v6896 ^ 35u32;
    let mut v6898: u32 = v6897 << 1 as u64;
    let mut v6899: u32 = v6898 & 4294967204u32;
    let mut v6900: u32 = v6897.wrapping_add(105861842u32);
    let mut v6901: u32 = v6900.wrapping_sub(v6899);
    let mut v6902: u32 = v6901 ^ 197470738u32;
    let mut v6903: u32 = v6902 << 1 as u64;
    let mut v6904: u32 = v6903 & 17871642u32;
    let mut v6905: u32 = v6902.wrapping_sub(v6904);
    let mut v6906: u32 = v6905.wrapping_add(587061645u32);
    let mut v6907: u32 = v6886.wrapping_add(1727071697u32);
    let mut v6908: u32 = v6907.wrapping_sub(v6889);
    let mut v6909: u32 = v6894 ^ 1804642095u32;
    let mut v6910: u64 = v6909 as u64;
    let mut v6911: u64 = v6910 << 2 as u64;
    let mut v6912: u64 = v6911.wrapping_add(v6037);
    let mut v6913: u64 = temari_payload_read_sized::<4>(ctx, v6912);
    let mut v6914: u32 = v6913 as u32;
    let mut v6915: u32 = v6905 << 1 as u64;
    let mut v6916: u32 = v6915.wrapping_add(1174123290u32);
    let mut v6917: u32 = v6916 ^ 1592738810u32;
    let mut v6918: u32 = v6917 << 1 as u64;
    let mut v6919: u32 = v6918 & 64u32;
    let mut v6920: u32 = v6917.wrapping_add(33u32);
    let mut v6921: u32 = v6920.wrapping_sub(v6919);
    let mut v6922: u32 = v6906 ^ 796369405u32;
    let mut v6923: u32 = v6922.wrapping_add(58u32);
    let mut v6924: u32 = v6923 ^ 637494427u32;
    let mut v6925: u32 = v6923 << 1 as u64;
    let mut v6926: u32 = v6925 & 1274988854u32;
    let mut v6927: u32 = v6921 & 116u32;
    let mut v6928: u32 = v6927 ^ 2181214755u32;
    let mut v6929: u32 = v6927 << 1 as u64;
    let mut v6930: u32 = v6929 ^ 4294967231u32;
    let mut v6931: u32 = v6924.wrapping_add(1476258147u32);
    let mut v6932: u32 = v6931.wrapping_add(v6926);
    let mut v6933: u32 = v6932.wrapping_add(v6928);
    let mut v6934: u32 = v6933.wrapping_add(v6930);
    let mut v6935: u64 = v6934 as u64;
    let mut v6936: u64 = v6935 << 2 as u64;
    let mut v6937: u64 = v6936.wrapping_add(v6037);
    let mut v6938: u64 = temari_payload_read_sized::<4>(ctx, v6937);
    let mut v6939: u32 = v6938 as u32;
    let mut v6940: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v6941: u32 = v6940 as u32;
    let mut v6942: u32 = v6941 ^ 108u32;
    let mut v6943: u32 = v6942 << 1 as u64;
    let mut v6944: u32 = v6943 & 4294967252u32;
    let mut v6945: u32 = v6942.wrapping_add(60870890u32);
    let mut v6946: u32 = v6945.wrapping_sub(v6944);
    let mut v6947: u32 = v6946 ^ 27971818u32;
    let mut v6948: u32 = v6947 << 1 as u64;
    let mut v6949: u32 = v6948 & 14448u32;
    let mut v6950: u32 = v6947.wrapping_add(482638904u32);
    let mut v6951: u32 = v6950.wrapping_sub(v6949);
    let mut v6952: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v6953: u64 = v6952 << 2 as u64;
    let mut v6954: u64 = v6953
        & (17179869180 as u64);
    let mut v6955: u64 = v6954 ^ (608 as u64);
    let mut v6956: u64 = v6955.wrapping_add(v6750);
    let mut v6957: u64 = temari_payload_read_sized::<4>(ctx, v6956);
    let mut v6958: u32 = v6957 as u32;
    let mut v6959: u32 = v6958 << 1 as u64;
    let mut v6960: u32 = v6959 ^ 2946973482u32;
    let mut v6961: u32 = v6960 << 1 as u64;
    let mut v6962: u32 = v6961 & 650045388u32;
    let mut v6963: u32 = v6960.wrapping_add(325022694u32);
    let mut v6964: u32 = v6963.wrapping_sub(v6962);
    let mut v6965: u32 = v6908 ^ v6914;
    let mut v6966: u32 = v6965 ^ 3858388852u32;
    let mut v6967: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6966 as u64
    } else {
        (v6966 as u64)
            << (8 as u64 & 31 as u64)
            | v6966 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6968: u64 = temari_payload_read_sized::<4>(ctx, (*s).v796);
    let mut v6969: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5389);
    let mut v6970: u64 = v6969 ^ v6968;
    let mut v6971: u32 = v6906 ^ v6939;
    let mut v6972: u32 = v6971 ^ 2893870039u32;
    let mut v6973: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6972 as u64
    } else {
        (v6972 as u64)
            << (16 as u64 & 31 as u64)
            | v6972 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6974: u32 = v6951 ^ 516848837u32;
    let mut v6975: u64 = v6974 as u64;
    let mut v6976: u64 = v6975 << 2 as u64;
    let mut v6977: u64 = v6976.wrapping_add(v6037);
    let mut v6978: u64 = temari_payload_read_sized::<4>(ctx, v6977);
    let mut v6979: u32 = v6964 ^ v6958;
    let mut v6980: u32 = v6979 ^ 2740634377u32;
    let mut v6981: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6980 as u64
    } else {
        (v6980 as u64)
            << (24 as u64 & 31 as u64)
            | v6980 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6982: u64 = v6978 ^ v6970;
    let mut v6983: u32 = v6982 as u32;
    let mut v6984: u32 = v6967 ^ v6983;
    let mut v6985: u32 = v6984 ^ v6973;
    let mut v6986: u32 = v6985 ^ v6981;
    let mut v6987: u64 = v6986 as u64;
    let mut v6988: u64 = temari_payload_read_sized::<4>(ctx, (*s).v683);
    let mut v6989: u8 = v6988 as u8;
    let mut v6990: u8 = v6989 & 1u8;
    let mut v6991: u8 = v6990 ^ 77u8;
    let mut v6992: u8 = v6990 << 1 as u64;
    let mut v6993: u8 = v6992 ^ 130u8;
    let mut v6994: u8 = v6991.wrapping_sub(v6993);
    (*s).v6995 = (*s)
        .v6
        .wrapping_add(18446744073709550872 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6995, v6987);
    (*s).v6997 = (*s)
        .v6
        .wrapping_add(18446744073709550832 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6997, v6987);
    let mut v6999: u32 = v6986 & 255u32;
    let mut v7000: u64 = v6999 as u64;
    (*s).v7001 = (*s)
        .v6
        .wrapping_add(18446744073709550448 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7001, v7000);
    let mut v7003: u32 = (v6986 as u64 >> 8 as u64)
        as u32;
    let mut v7004: u32 = v7003 & 255u32;
    let mut v7005: u64 = v7004 as u64;
    (*s).v7006 = (*s)
        .v6
        .wrapping_add(18446744073709550272 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7006, v7005);
    let mut v7008: u32 = v6986 ^ 430189800u32;
    let mut v7009: u64 = v7008 as u64;
    (*s).v7010 = (*s)
        .v6
        .wrapping_add(18446744073709551272 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7010, v7009);
    let mut v7012: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5216);
    let mut v7013: u32 = v7012 as u32;
    let mut v7014: u32 = v7008 ^ v7013;
    let mut v7015: u64 = v7014 as u64;
    (*s).v7016 = (*s)
        .v6
        .wrapping_add(18446744073709551232 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7016, v7015);
    let mut v7018: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5427);
    let mut v7019: u32 = v7018 as u32;
    let mut v7020: u32 = v7014 ^ v7019;
    let mut v7021: u64 = v7020 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v923, v7021);
    let mut v7023: u64 = temari_payload_read_sized::<8>(ctx, (*s).v5417);
    let mut v7024: u32 = v7023 as u32;
    let mut v7025: u32 = v7020 ^ v7024;
    let mut v7026: u64 = v7025 as u64;
    let mut v7027: u32 = v7025 & 255u32;
    let mut v7028: u64 = v7027 as u64;
    (*s).v7029 = (*s)
        .v6
        .wrapping_add(18446744073709550736 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7029, v7028);
    (*s).v7031 = (*s)
        .v6
        .wrapping_add(18446744073709551312 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7031, v7026);
    let mut v7033: u32 = (v7025 as u64 >> 8 as u64)
        as u32;
    let mut v7034: u32 = v7033 & 255u32;
    let mut v7035: u64 = v7034 as u64;
    (*s).v7036 = (*s)
        .v6
        .wrapping_add(18446744073709550912 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7036, v7035);
    temari_payload_write_sized::<4>(ctx, (*s).v4572, v7026);
    let mut v7039: u32 = (v7025 as u64 >> 24 as u64)
        as u32;
    let mut v7040: u64 = v7039 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v5417, v7040);
    let mut v7042: u32 = v7039 << 2 as u64;
    let mut v7043: u32 = v7042 ^ 644u32;
    let mut v7044: u64 = v7043 as u64;
    let mut v7045: u64 = v6750.wrapping_add(v7044);
    let mut v7046: u64 = temari_payload_read_sized::<4>(ctx, v7045);
    let mut v7047: u64 = v7046 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v4455, v7047);
    let mut v7049: u64 = v7046 ^ (2629566171 as u64);
    let mut v7050: u8 = v6994.wrapping_add(97u8);
    let mut v7051: u64 = v7050 as u64;
    let mut v7052: u64 = v7051 | (134750464 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v683, v7052);
    let mut v7054: u8 = v7050 ^ 44u8;
    let mut v7055: u64 = v7054 as u64;
    (*s).v7056 = v7049 << v7055;
    (*s).v7057 = (*s)
        .v6
        .wrapping_add(18446744073709550240 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7057, v6220);
    (*s).v7059 = (*s)
        .v6
        .wrapping_add(18446744073709550144 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7059, v6220);
    let mut v7061: u32 = v6219 & 255u32;
    let mut v7062: u64 = v7061 as u64;
    (*s).v7063 = (*s)
        .v6
        .wrapping_add(18446744073709550344 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7063, v7062);
    let mut v7065: u32 = (v6219 as u64 >> 8 as u64)
        as u32;
    let mut v7066: u32 = v7065 & 255u32;
    let mut v7067: u64 = v7066 as u64;
    (*s).v7068 = (*s)
        .v6
        .wrapping_add(18446744073709550040 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v7068, v7067);
    (*s).v7070 = (*s)
        .v6
        .wrapping_add(18446744073709550848 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v7070, v6220);
    let mut v7072: u64 = temari_payload_read_sized::<4>(ctx, (*s).v900);
    let mut v7073: u64 = v7072 & (4294967295 as u64);
    (*s).v7074 = v7073 ^ (981682055 as u64);
    (*s).v7075 = (*s).v7074 as u32;
    let mut v7076: u32 = ((*s).v7075 as u64 >> 8 as u64)
        as u32;
    (*s).v7077 = v7076 & 255u32;
    let mut v7078: u32 = (*s).v7077 ^ 31u32;
    let mut v7079: u32 = v7078 << 1 as u64;
    let mut v7080: u32 = v7079 & 140u32;
    let mut v7081: u32 = v7078.wrapping_add(2488985158u32);
    (*s).v7082 = v7081.wrapping_sub(v7080);
    let mut v7083: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6543);
    let mut v7084: u32 = v7083 as u32;
    let mut v7085: u32 = (v7084 as u64 >> 8 as u64)
        as u32;
    (*s).v7086 = v7085 & 255u32;
    let mut v7087: u32 = (*s).v7086 ^ 124u32;
    let mut v7088: u32 = v7087 << 1 as u64;
    let mut v7089: u32 = v7088 & 88u32;
    let mut v7090: u32 = v7087.wrapping_add(192805164u32);
    (*s).v7091 = v7090.wrapping_sub(v7089);
    let mut v7092: u64 = temari_payload_read_sized::<8>(ctx, (*s).v790);
    (*s).v7093 = v7092 << 32 as u64;
    let mut v7094: u64 = (*s)
        .v7093
        .wrapping_add(18446700677359992832 as u64);
    let mut v7095: u64 = (v7094 as i64 >> 29 as u64)
        as u64;
    let mut v7096: u64 = v7095.wrapping_add((*s).v34);
    let mut v7097: u64 = temari_payload_read_sized::<8>(ctx, v7096);
    temari_payload_write_sized::<8>(ctx, (*s).v796, v7097);
    let mut v7099: u64 = v7097
        .wrapping_add(18446744072068163553 as u64);
    let mut v7100: u64 = (*s).v7074 << 2 as u64;
    let mut v7101: u64 = v7100 & (1020 as u64);
    let mut v7102: u64 = v7101 ^ (572 as u64);
    let mut v7103: u64 = v7099.wrapping_add(v7102);
    let mut v7104: u64 = temari_payload_read_sized::<4>(ctx, v7103);
    let mut v7105: u64 = v7104 << 1 as u64;
    let mut v7106: u64 = v7105
        .wrapping_add(1184525914 as u64);
    let mut v7107: u64 = v7106 & (3473802484 as u64);
    let mut v7108: u64 = v7104.wrapping_sub(v7107);
    let mut v7109: u32 = v7108 as u32;
    (*s).v7110 = v7109.wrapping_add(181680551u32);
    let mut v7111: u32 = ((*s).v7075 as u64 >> 16 as u64)
        as u32;
    (*s).v7112 = v7111 & 255u32;
    let mut v7113: u32 = (*s).v7112 ^ 156u32;
    let mut v7114: u32 = v7113 << 1 as u64;
    let mut v7115: u32 = v7114 & 402u32;
    let mut v7116: u32 = v7113.wrapping_add(3432217033u32);
    let mut v7117: u32 = v7116.wrapping_sub(v7115);
    let mut v7118: u32 = v7117 ^ 1284831625u32;
    let mut v7119: u32 = v7118 << 1 as u64;
    let mut v7120: u32 = v7119 & 723858u32;
    let mut v7121: u32 = v7118.wrapping_add(4009596361u32);
    (*s).v7122 = v7121.wrapping_sub(v7120);
    (*s).v7123 = (*s)
        .v7093
        .wrapping_add(18446704594370166784 as u64);
    return 5 as u32;
}

