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
pub(crate) unsafe fn temari_payload_block_423036_chunk_4(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_423036_state,
) -> u32 {
    let mut v5708: u32 = (*s).v5684.wrapping_add(3297461412u32);
    let mut v5709: u32 = v5708.wrapping_add((*s).v5686);
    let mut v5710: u32 = v5709.wrapping_add((*s).v5688);
    let mut v5711: u32 = v5710.wrapping_add((*s).v5696);
    let mut v5712: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5711 as u64
    } else {
        (v5711 as u64)
            << (8 as u64 & 31 as u64)
            | v5711 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5713: u32 = (*s).v5654 ^ v5712;
    let mut v5714: u32 = v5713 ^ (*s).v5707;
    let mut v5715: u32 = v5714 ^ (*s).v5600;
    let mut v5716: u64 = v5715 as u64;
    (*s).v5717 = (*s)
        .v7
        .wrapping_add(18446744073709550992 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5717, v5716);
    let mut v5719: u32 = v5715 ^ 3355739399u32;
    let mut v5720: u32 = v5719 ^ (*s).v5606;
    let mut v5721: u64 = v5720 as u64;
    (*s).v5722 = (*s)
        .v7
        .wrapping_add(18446744073709551352 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5722, v5721);
    let mut v5724: u32 = v5719 ^ (*s).v5605;
    let mut v5725: u64 = v5724 as u64;
    (*s).v5726 = (*s)
        .v7
        .wrapping_add(18446744073709551064 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5726, v5725);
    let mut v5728: u32 = (*s).v5610 ^ 408578118u32;
    let mut v5729: u32 = v5724 ^ 513518236u32;
    let mut v5730: u64 = v5729 as u64;
    (*s).v5731 = (*s)
        .v7
        .wrapping_add(18446744073709550704 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5731, v5730);
    let mut v5733: u32 = v5729 ^ v5728;
    let mut v5734: u32 = v5733 & 255u32;
    let mut v5735: u64 = v5734 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v868, v5735);
    let mut v5737: u32 = (v5733 as u64 >> 8 as u64)
        as u32;
    let mut v5738: u32 = v5737 & 255u32;
    let mut v5739: u64 = v5738 as u64;
    let mut v5740: u32 = (v5733 as u64 >> 16 as u64)
        as u32;
    let mut v5741: u32 = v5740 & 255u32;
    let mut v5742: u64 = v5741 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v884, v5742);
    let mut v5744: u32 = v5741 ^ 226u32;
    let mut v5745: u32 = v5744 << 1 as u64;
    let mut v5746: u32 = v5745 & 66u32;
    let mut v5747: u32 = v5744.wrapping_add(1486774305u32);
    let mut v5748: u32 = v5747.wrapping_sub(v5746);
    let mut v5749: u32 = v5748 ^ 475625761u32;
    let mut v5750: u32 = v5749 << 1 as u64;
    let mut v5751: u32 = v5750 & 151258368u32;
    let mut v5752: u32 = v5749.wrapping_add(95076992u32);
    let mut v5753: u32 = v5752.wrapping_sub(v5751);
    let mut v5754: u32 = v5734 ^ 152u32;
    let mut v5755: u32 = v5754 << 1 as u64;
    let mut v5756: u32 = v5755 & 486u32;
    let mut v5757: u32 = v5754.wrapping_add(190439667u32);
    let mut v5758: u32 = v5757.wrapping_sub(v5756);
    let mut v5759: u32 = v5758 ^ 22651507u32;
    let mut v5760: u32 = v5759 << 1 as u64;
    let mut v5761: u32 = v5760 & 268489390u32;
    let mut v5762: u32 = v5759.wrapping_add(1291807063u32);
    let mut v5763: u32 = v5762.wrapping_sub(v5761);
    temari_payload_write_sized::<8>(ctx, (*s).v1476, v5739);
    let mut v5765: u32 = v5738 ^ 163u32;
    let mut v5766: u32 = v5765 << 1 as u64;
    let mut v5767: u32 = v5766 & 332u32;
    let mut v5768: u32 = v5765.wrapping_add(581908902u32);
    let mut v5769: u32 = v5768.wrapping_sub(v5767);
    let mut v5770: u32 = v5769 ^ 40503735u32;
    let mut v5771: u32 = v5770 << 1 as u64;
    let mut v5772: u32 = v5771 & 17329784u32;
    let mut v5773: u32 = v5770.wrapping_sub(v5772);
    let mut v5774: u32 = v5773.wrapping_add(9369404u32);
    let mut v5775: u64 = v5774 as u64;
    (*s).v5776 = (*s)
        .v7
        .wrapping_add(18446744073709551216 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5776, v5775);
    let mut v5778: u32 = v5738 ^ 114u32;
    let mut v5779: u32 = v5778 << 1 as u64;
    let mut v5780: u32 = v5779 & 126u32;
    let mut v5781: u32 = v5778.wrapping_add(1283087935u32);
    let mut v5782: u32 = v5781.wrapping_sub(v5780);
    let mut v5783: u32 = v5782 ^ 1012954303u32;
    let mut v5784: u32 = v5783 << 1 as u64;
    let mut v5785: u32 = v5784 & 538985436u32;
    let mut v5786: u32 = v5783.wrapping_add(483669486u32);
    let mut v5787: u32 = v5786.wrapping_sub(v5785);
    let mut v5788: u32 = v5753 ^ 1097718609u32;
    let mut v5789: u64 = v5788 as u64;
    let mut v5790: u64 = v5789 << 2 as u64;
    let mut v5791: u64 = v5790.wrapping_add((*s).v5569);
    let mut v5792: u64 = temari_payload_read_sized::<4>(ctx, v5791);
    let mut v5793: u32 = v5792 as u32;
    let mut v5794: u32 = v5793 ^ 92954447u32;
    let mut v5795: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5794 as u64
    } else {
        (v5794 as u64)
            << (16 as u64 & 31 as u64)
            | v5794 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5796: u32 = v5763 ^ 1191127984u32;
    let mut v5797: u64 = v5796 as u64;
    let mut v5798: u64 = v5797 << 2 as u64;
    let mut v5799: u64 = v5798.wrapping_add((*s).v5569);
    let mut v5800: u64 = temari_payload_read_sized::<4>(ctx, v5799);
    let mut v5801: u32 = v5800 as u32;
    let mut v5802: u32 = (v5733 as u64 >> 24 as u64)
        as u32;
    let mut v5803: u64 = v5802 as u64;
    (*s).v5804 = (*s)
        .v7
        .wrapping_add(18446744073709551312 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5804, v5803);
    let mut v5806: u32 = v5802 << 2 as u64;
    let mut v5807: u32 = v5806 ^ 892u32;
    let mut v5808: u64 = v5807 as u64;
    let mut v5809: u64 = (*s).v5698.wrapping_add(v5808);
    let mut v5810: u64 = temari_payload_read_sized::<4>(ctx, v5809);
    let mut v5811: u32 = v5810 as u32;
    let mut v5812: u32 = v5802 ^ v5811;
    let mut v5813: u32 = v5812 ^ 1419849990u32;
    let mut v5814: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5813 as u64
    } else {
        (v5813 as u64)
            << (24 as u64 & 31 as u64)
            | v5813 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5815: u32 = v5787 ^ 1825447869u32;
    let mut v5816: u64 = v5815 as u64;
    let mut v5817: u64 = v5816 << 2 as u64;
    let mut v5818: u64 = v5817.wrapping_add((*s).v5698);
    let mut v5819: u64 = temari_payload_read_sized::<4>(ctx, v5818);
    let mut v5820: u32 = v5819 as u32;
    let mut v5821: u32 = v5774 ^ v5820;
    let mut v5822: u32 = v5821 ^ 1961555702u32;
    let mut v5823: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5822 as u64
    } else {
        (v5822 as u64)
            << (8 as u64 & 31 as u64)
            | v5822 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5824: u32 = v5795 ^ v5801;
    let mut v5825: u32 = v5824 ^ v5814;
    let mut v5826: u32 = v5825 ^ v5823;
    let mut v5827: u32 = v5826 ^ v5715;
    let mut v5828: u64 = v5827 as u64;
    (*s).v5829 = (*s)
        .v7
        .wrapping_add(18446744073709550936 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5829, v5828);
    let mut v5831: u32 = v5827 ^ 2212645399u32;
    let mut v5832: u32 = v5831 ^ v5720;
    let mut v5833: u64 = v5832 as u64;
    (*s).v5834 = (*s)
        .v7
        .wrapping_add(18446744073709551072 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5834, v5833);
    (*s).v5836 = (*s)
        .v7
        .wrapping_add(18446744073709551272 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5836, v5833);
    let mut v5838: u32 = v5832 & 255u32;
    let mut v5839: u64 = v5838 as u64;
    (*s).v5840 = (*s)
        .v7
        .wrapping_add(18446744073709551192 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5840, v5839);
    let mut v5842: u32 = (v5832 as u64 >> 8 as u64)
        as u32;
    let mut v5843: u32 = v5842 & 255u32;
    let mut v5844: u64 = v5843 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2036, v5844);
    let mut v5846: u32 = v5832 ^ 978034309u32;
    let mut v5847: u64 = v5846 as u64;
    (*s).v5848 = (*s)
        .v7
        .wrapping_add(18446744073709551240 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5848, v5847);
    let mut v5850: u32 = v5846 ^ v5728;
    let mut v5851: u32 = v5850 & 255u32;
    let mut v5852: u64 = v5851 as u64;
    (*s).v5853 = (*s)
        .v7
        .wrapping_add(18446744073709550896 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5853, v5852);
    let mut v5855: u32 = v5851 ^ 46u32;
    let mut v5856: u32 = v5855 << 1 as u64;
    let mut v5857: u32 = v5856 & 22u32;
    let mut v5858: u32 = v5855.wrapping_add(3232868619u32);
    let mut v5859: u32 = v5858.wrapping_sub(v5857);
    let mut v5860: u32 = v5859 ^ 1085466947u32;
    let mut v5861: u32 = v5860 << 1 as u64;
    let mut v5862: u32 = v5861 & 399762u32;
    let mut v5863: u32 = v5860.wrapping_add(1424694473u32);
    let mut v5864: u32 = v5863.wrapping_sub(v5862);
    let mut v5865: u32 = v5864 ^ 3571997876u32;
    let mut v5866: u64 = v5865 as u64;
    let mut v5867: u64 = v5866 << 2 as u64;
    let mut v5868: u64 = v5867.wrapping_add((*s).v5569);
    let mut v5869: u64 = temari_payload_read_sized::<4>(ctx, v5868);
    let mut v5870: u32 = v5869 as u32;
    let mut v5871: u32 = v5870 ^ 2985355783u32;
    let mut v5872: u32 = v5871 << 1 as u64;
    let mut v5873: u32 = v5872.wrapping_add(4024299824u32);
    let mut v5874: u32 = v5873 & 3360469524u32;
    let mut v5875: u32 = v5871.wrapping_add(3692384674u32);
    let mut v5876: u32 = v5875.wrapping_sub(v5874);
    let mut v5877: u32 = v5870 ^ 3323859600u32;
    let mut v5878: u32 = v5877 << 1 as u64;
    let mut v5879: u32 = v5878.wrapping_add(2u32);
    let mut v5880: u32 = v5879 & 1265179934u32;
    let mut v5881: u32 = v5877.wrapping_add(632589968u32);
    let mut v5882: u32 = v5881.wrapping_sub(v5880);
    let mut v5883: u32 = v5882 ^ v5876;
    let mut v5884: u32 = v5883 ^ v5870;
    let mut v5885: u32 = v5884 ^ 2020817642u32;
    let mut v5886: u32 = v5885 << 1 as u64;
    let mut v5887: u32 = v5886.wrapping_add(1876816174u32);
    let mut v5888: u32 = v5887 & 1692320642u32;
    let mut v5889: u32 = v5885.wrapping_add(2858310232u32);
    let mut v5890: u32 = v5889.wrapping_sub(v5888);
    let mut v5891: u32 = (v5850 as u64 >> 16 as u64)
        as u32;
    let mut v5892: u64 = v5891 as u64;
    (*s).v5893 = (*s)
        .v7
        .wrapping_add(18446744073709550864 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5893, v5892);
    let mut v5895: u32 = v5891 & 255u32;
    let mut v5896: u64 = v5895 as u64;
    (*s).v5897 = (*s)
        .v7
        .wrapping_add(18446744073709550888 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v5897, v5896);
    let mut v5899: u32 = v5895 ^ 180u32;
    let mut v5900: u32 = v5899 << 1 as u64;
    let mut v5901: u32 = v5900 & 442u32;
    let mut v5902: u32 = v5899.wrapping_add(910032093u32);
    let mut v5903: u32 = v5902.wrapping_sub(v5901);
    let mut v5904: u32 = v5903 ^ 372637143u32;
    let mut v5905: u32 = v5904 << 1 as u64;
    let mut v5906: u32 = v5905 & 1073742142u32;
    let mut v5907: u32 = v5904.wrapping_add(824285343u32);
    let mut v5908: u32 = v5907.wrapping_sub(v5906);
    let mut v5909: u32 = (v5850 as u64 >> 8 as u64)
        as u32;
    let mut v5910: u32 = v5909 & 255u32;
    let mut v5911: u64 = v5910 as u64;
    (*s).v5912 = (*s)
        .v7
        .wrapping_add(18446744073709550664 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5912, v5911);
    let mut v5914: u32 = v5910 ^ 141u32;
    let mut v5915: u32 = v5914 << 1 as u64;
    let mut v5916: u32 = v5915 & 272u32;
    let mut v5917: u32 = v5914.wrapping_add(784264u32);
    let mut v5918: u32 = v5917.wrapping_sub(v5916);
    let mut v5919: u32 = (v5850 as u64 >> 24 as u64)
        as u32;
    let mut v5920: u64 = v5919 as u64;
    (*s).v5921 = (*s)
        .v7
        .wrapping_add(18446744073709550952 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5921, v5920);
    let mut v5923: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    let mut v5924: u64 = v5923
        .wrapping_add(18446744072575991625 as u64);
    let mut v5925: u32 = v5919 << 2 as u64;
    let mut v5926: u32 = v5925 ^ 512u32;
    let mut v5927: u64 = v5926 as u64;
    let mut v5928: u64 = v5924.wrapping_add(v5927);
    let mut v5929: u64 = temari_payload_read_sized::<4>(ctx, v5928);
    let mut v5930: u32 = v5929 as u32;
    let mut v5931: u32 = v5930 ^ 2656530292u32;
    let mut v5932: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5931 as u64
    } else {
        (v5931 as u64)
            << (24 as u64 & 31 as u64)
            | v5931 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5933: u32 = v5918 ^ 242624u32;
    let mut v5934: u32 = v5933 << 1 as u64;
    let mut v5935: u32 = v5934 & 7832u32;
    let mut v5936: u32 = v5933.wrapping_add(519188300u32);
    let mut v5937: u32 = v5936.wrapping_sub(v5935);
    let mut v5938: u32 = v5908 ^ 287938966u32;
    let mut v5939: u64 = v5938 as u64;
    let mut v5940: u64 = v5939 << 2 as u64;
    let mut v5941: u64 = v5940.wrapping_add(v5924);
    let mut v5942: u64 = temari_payload_read_sized::<4>(ctx, v5941);
    let mut v5943: u32 = v5942 as u32;
    let mut v5944: u32 = v5943 ^ 2656530292u32;
    let mut v5945: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5944 as u64
    } else {
        (v5944 as u64)
            << (16 as u64 & 31 as u64)
            | v5944 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5946: u32 = v5945 ^ v5932;
    let mut v5947: u32 = v5946 ^ v5890;
    let mut v5948: u32 = v5937 ^ 519728115u32;
    let mut v5949: u64 = v5948 as u64;
    let mut v5950: u64 = temari_payload_read_sized::<8>(ctx, (*s).v870);
    let mut v5951: u64 = v5950
        .wrapping_add(18446744072491186574 as u64);
    let mut v5952: u64 = v5949 << 2 as u64;
    let mut v5953: u64 = v5951.wrapping_add(v5952);
    let mut v5954: u64 = temari_payload_read_sized::<4>(ctx, v5953);
    let mut v5955: u32 = v5954 as u32;
    let mut v5956: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v5955 as u64
    } else {
        (v5955 as u64)
            << (18 as u64 & 31 as u64)
            | v5955 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5957: u32 = (v5956 as u64 >> 2 as u64)
        as u32;
    let mut v5958: u32 = (v5956 as u64 >> 1 as u64)
        as u32;
    let mut v5959: u32 = v5958 & 487322418u32;
    let mut v5960: u32 = v5957.wrapping_add(243661209u32);
    let mut v5961: u32 = v5960.wrapping_sub(v5959);
    let mut v5962: u32 = v5961 & 801342987u32;
    let mut v5963: u32 = v5962 ^ 67339777u32;
    let mut v5964: u32 = v5963 << 1 as u64;
    let mut v5965: u32 = v5964 & 1359285264u32;
    let mut v5966: u32 = v5963.wrapping_add(3903782556u32);
    let mut v5967: u32 = v5966.wrapping_sub(v5965);
    let mut v5968: u32 = v5967 ^ 1654975508u32;
    let mut v5969: u32 = v5968 << 1 as u64;
    let mut v5970: u32 = v5969 & 1578622066u32;
    let mut v5971: u32 = v5968.wrapping_add(2936794681u32);
    let mut v5972: u32 = v5971.wrapping_sub(v5970);
    let mut v5973: u32 = v5956 ^ v5972;
    let mut v5974: u32 = v5973 ^ 1390920326u32;
    let mut v5975: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5974 as u64
    } else {
        (v5974 as u64)
            << (8 as u64 & 31 as u64)
            | v5974 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5976: u32 = v5947 ^ v5975;
    let mut v5977: u32 = v5976 ^ v5831;
    let mut v5978: u64 = v5977 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v799, v5978);
    let mut v5980: u32 = v5850 ^ 177435515u32;
    let mut v5981: u32 = v5977 ^ 2101587544u32;
    let mut v5982: u32 = v5981 ^ v5729;
    let mut v5983: u64 = v5982 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v306, v5983);
    let mut v5985: u32 = v5982 ^ 1353420960u32;
    let mut v5986: u32 = v5985 ^ v5980;
    let mut v5987: u32 = v5986 & 255u32;
    let mut v5988: u64 = v5987 as u64;
    (*s).v5989 = (*s)
        .v7
        .wrapping_add(18446744073709551224 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5989, v5988);
    let mut v5991: u32 = (v5986 as u64 >> 8 as u64)
        as u32;
    let mut v5992: u32 = v5991 & 255u32;
    let mut v5993: u64 = v5992 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2049, v5993);
    let mut v5995: u32 = (v5986 as u64 >> 16 as u64)
        as u32;
    let mut v5996: u32 = v5995 & 255u32;
    let mut v5997: u64 = v5996 as u64;
    (*s).v5998 = (*s)
        .v7
        .wrapping_add(18446744073709550576 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v5998, v5997);
    let mut v6000: u32 = v5987 ^ 158u32;
    let mut v6001: u32 = v6000 << 1 as u64;
    let mut v6002: u32 = v6001 & 230u32;
    let mut v6003: u32 = v6000.wrapping_add(1559053171u32);
    let mut v6004: u32 = v6003.wrapping_sub(v6002);
    let mut v6005: u32 = v5987 ^ 78u32;
    let mut v6006: u32 = v6005 << 1 as u64;
    let mut v6007: u32 = v6006 & 244u32;
    let mut v6008: u32 = v6005.wrapping_add(2147728762u32);
    let mut v6009: u32 = v6008.wrapping_sub(v6007);
    let mut v6010: u32 = v6009 ^ 2504570u32;
    let mut v6011: u32 = v6010 << 1 as u64;
    let mut v6012: u32 = v6011 & 592468u32;
    let mut v6013: u32 = v6010.wrapping_add(3964048682u32);
    let mut v6014: u32 = v6013.wrapping_sub(v6012);
    let mut v6015: u32 = v5992 ^ 132u32;
    let mut v6016: u32 = v6015 << 1 as u64;
    let mut v6017: u32 = v6016 & 232u32;
    let mut v6018: u32 = v6015.wrapping_add(23500148u32);
    let mut v6019: u32 = v6018.wrapping_sub(v6017);
    let mut v6020: u32 = v6019 ^ 74380924u32;
    let mut v6021: u32 = v6020 << 1 as u64;
    let mut v6022: u32 = v6021 & 4012u32;
    let mut v6023: u32 = v6020.wrapping_add(2049345494u32);
    let mut v6024: u32 = v6023.wrapping_sub(v6022);
    let mut v6025: u32 = v5996 ^ 117u32;
    let mut v6026: u32 = v6025 << 1 as u64;
    let mut v6027: u32 = v6026 & 434u32;
    let mut v6028: u32 = v6025.wrapping_add(135534297u32);
    let mut v6029: u32 = v6028.wrapping_sub(v6027);
    let mut v6030: u32 = v6029 ^ 567285481u32;
    let mut v6031: u32 = v6030 << 1 as u64;
    let mut v6032: u32 = v6031 & 1376257358u32;
    let mut v6033: u32 = v6030.wrapping_add(792161959u32);
    let mut v6034: u32 = v6033.wrapping_sub(v6032);
    let mut v6035: u32 = (v5986 as u64 >> 24 as u64)
        as u32;
    let mut v6036: u64 = v6035 as u64;
    (*s).v6037 = (*s)
        .v7
        .wrapping_add(18446744073709551168 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6037, v6036);
    let mut v6039: u32 = v6035 << 2 as u64;
    let mut v6040: u32 = v6039 ^ 360u32;
    let mut v6041: u64 = v6040 as u64;
    let mut v6042: u64 = (*s).v5569.wrapping_add(v6041);
    let mut v6043: u64 = temari_payload_read_sized::<4>(ctx, v6042);
    let mut v6044: u32 = v6043 as u32;
    let mut v6045: u32 = v6044 ^ 92954447u32;
    let mut v6046: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6045 as u64
    } else {
        (v6045 as u64)
            << (24 as u64 & 31 as u64)
            | v6045 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6047: u32 = v6014 ^ 1818435518u32;
    let mut v6048: u64 = v6047 as u64;
    let mut v6049: u64 = v6048 << 2 as u64;
    let mut v6050: u64 = v6049.wrapping_add((*s).v5698);
    let mut v6051: u64 = temari_payload_read_sized::<4>(ctx, v6050);
    let mut v6052: u32 = v6051 as u32;
    let mut v6053: u32 = v6046 ^ v6052;
    let mut v6054: u32 = v6024 ^ 2133779532u32;
    let mut v6055: u64 = v6054 as u64;
    let mut v6056: u64 = v6055 << 2 as u64;
    let mut v6057: u64 = v6056.wrapping_add(v5924);
    let mut v6058: u64 = temari_payload_read_sized::<4>(ctx, v6057);
    let mut v6059: u32 = v6058 as u32;
    let mut v6060: u32 = v6059 ^ 2656530292u32;
    let mut v6061: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6060 as u64
    } else {
        (v6060 as u64)
            << (8 as u64 & 31 as u64)
            | v6060 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6062: u32 = v6053 ^ v6061;
    let mut v6063: u32 = v6034 ^ 116616737u32;
    let mut v6064: u64 = v6063 as u64;
    let mut v6065: u64 = v6064 << 2 as u64;
    let mut v6066: u64 = v6065.wrapping_add((*s).v5569);
    let mut v6067: u64 = temari_payload_read_sized::<4>(ctx, v6066);
    let mut v6068: u32 = v6067 as u32;
    let mut v6069: u32 = v6068 ^ 92954447u32;
    let mut v6070: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6069 as u64
    } else {
        (v6069 as u64)
            << (16 as u64 & 31 as u64)
            | v6069 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6071: u32 = v6062 ^ v6070;
    let mut v6072: u32 = v6004 ^ 347427698u32;
    let mut v6073: u32 = v6072 << 1 as u64;
    let mut v6074: u32 = v6073 & 2419111612u32;
    let mut v6075: u32 = v6072.wrapping_add(2042256222u32);
    let mut v6076: u32 = v6075.wrapping_sub(v6074);
    let mut v6077: u32 = v6071 ^ v6076;
    let mut v6078: u32 = v6077 ^ v5981;
    let mut v6079: u64 = v6078 as u64;
    (*s).v6080 = (*s)
        .v7
        .wrapping_add(18446744073709551232 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6080, v6079);
    let mut v6082: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5848);
    let mut v6083: u32 = v6082 as u32;
    let mut v6084: u32 = v5981 ^ v6083;
    let mut v6085: u64 = v6084 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v875, v6085);
    let mut v6087: u32 = v6078 ^ 2501673043u32;
    let mut v6088: u64 = v6087 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v669, v6088);
    let mut v6090: u32 = v6087 ^ v6084;
    let mut v6091: u64 = v6090 as u64;
    (*s).v6092 = (*s)
        .v7
        .wrapping_add(18446744073709550792 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6092, v6091);
    let mut v6094: u32 = v6090 ^ 2811672449u32;
    let mut v6095: u32 = v6094 ^ v5985;
    let mut v6096: u64 = v6095 as u64;
    let mut v6097: u32 = v6094 ^ v5980;
    let mut v6098: u64 = v6097 as u64;
    let mut v6099: u32 = v6097 & 255u32;
    let mut v6100: u64 = v6099 as u64;
    (*s).v6101 = (*s)
        .v7
        .wrapping_add(18446744073709550824 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6101, v6100);
    let mut v6103: u32 = v6099 ^ 36u32;
    let mut v6104: u32 = v6103 << 1 as u64;
    let mut v6105: u32 = v6104 & 336u32;
    let mut v6106: u32 = v6103.wrapping_add(16816040u32);
    let mut v6107: u32 = v6106.wrapping_sub(v6105);
    let mut v6108: u32 = v6107 ^ 5412786u32;
    let mut v6109: u32 = v6108 << 1 as u64;
    let mut v6110: u32 = v6109 & 277364u32;
    let mut v6111: u32 = v6108.wrapping_add(245595578u32);
    let mut v6112: u32 = v6111.wrapping_sub(v6110);
    let mut v6113: u32 = v6112 ^ 1933552560u32;
    let mut v6114: u32 = v6113 << 1 as u64;
    let mut v6115: u32 = v6114.wrapping_add(107106924u32);
    let mut v6116: u32 = v6115 & 1551434398u32;
    let mut v6117: u32 = v6113.wrapping_add(2976754309u32);
    let mut v6118: u32 = v6117.wrapping_sub(v6116);
    let mut v6119: u32 = v6099 ^ 72u32;
    let mut v6120: u32 = v6119 << 1 as u64;
    let mut v6121: u32 = v6120 & 168u32;
    let mut v6122: u32 = v6119.wrapping_add(5399124u32);
    let mut v6123: u32 = v6122.wrapping_sub(v6121);
    let mut v6124: u32 = v6123 ^ 8790u32;
    let mut v6125: u32 = v6124 << 1 as u64;
    let mut v6126: u32 = v6125 & 2097374u32;
    let mut v6127: u32 = v6124.wrapping_sub(v6126);
    let mut v6128: u32 = v6127.wrapping_add(76843119u32);
    let mut v6129: u32 = (v6097 as u64 >> 8 as u64)
        as u32;
    let mut v6130: u32 = v6129 & 255u32;
    let mut v6131: u64 = v6130 as u64;
    (*s).v6132 = (*s)
        .v7
        .wrapping_add(18446744073709550672 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6132, v6131);
    let mut v6134: u32 = v6130 ^ 156u32;
    let mut v6135: u32 = v6134 << 1 as u64;
    let mut v6136: u32 = v6135 & 38u32;
    let mut v6137: u32 = v6134.wrapping_sub(v6136);
    let mut v6138: u32 = v6137.wrapping_add(866416147u32);
    let mut v6139: u32 = v6138 ^ 27686475u32;
    let mut v6140: u32 = v6137 << 1 as u64;
    let mut v6141: u32 = v6140.wrapping_add(659090470u32);
    let mut v6142: u32 = v6141 & 536871688u32;
    let mut v6143: u32 = v6139.wrapping_add(487893380u32);
    let mut v6144: u32 = v6143.wrapping_sub(v6142);
    let mut v6145: u32 = v6144 ^ 790014265u32;
    let mut v6146: u64 = v6145 as u64;
    let mut v6147: u64 = v6146 << 2 as u64;
    let mut v6148: u64 = v6147.wrapping_add(v5924);
    let mut v6149: u64 = temari_payload_read_sized::<4>(ctx, v6148);
    let mut v6150: u32 = v6149 as u32;
    let mut v6151: u32 = v6150 ^ 2656530292u32;
    let mut v6152: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6151 as u64
    } else {
        (v6151 as u64)
            << (8 as u64 & 31 as u64)
            | v6151 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6153: u32 = v6128 ^ 80136328u32;
    let mut v6154: u64 = v6153 as u64;
    let mut v6155: u64 = v6154 << 2 as u64;
    let mut v6156: u64 = v6155.wrapping_add((*s).v5698);
    let mut v6157: u64 = temari_payload_read_sized::<4>(ctx, v6156);
    let mut v6158: u32 = v6157 as u32;
    let mut v6159: u32 = v6152 ^ v6158;
    let mut v6160: u64 = temari_payload_read_sized::<4>(ctx, (*s).v306);
    let mut v6161: u64 = v6160 & (4294967295 as u64);
    (*s).v6162 = (*s)
        .v7
        .wrapping_add(18446744073709551048 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6162, v6161);
    (*s).v6164 = (*s)
        .v7
        .wrapping_add(18446744073709551104 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6164, v6161);
    let mut v6166: u64 = v6160 >> 8 as u64;
    let mut v6167: u64 = v6166 & (255 as u64);
    (*s).v6168 = (*s)
        .v7
        .wrapping_add(18446744073709551256 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6168, v6167);
    let mut v6170: u64 = v6160 & (255 as u64);
    (*s).v6171 = (*s)
        .v7
        .wrapping_add(18446744073709550968 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6171, v6170);
    let mut v6173: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v6174: u32 = v6173 as u32;
    let mut v6175: u32 = v6159 ^ v6174;
    let mut v6176: u32 = v6128 ^ 4214830884u32;
    let mut v6177: u32 = v6176 << 1 as u64;
    let mut v6178: u32 = v6177.wrapping_add(2u32);
    let mut v6179: u32 = v6178 & 629394022u32;
    let mut v6180: u32 = v6176.wrapping_add(314697012u32);
    let mut v6181: u32 = v6180.wrapping_sub(v6179);
    let mut v6182: u32 = (v6097 as u64 >> 16 as u64)
        as u32;
    let mut v6183: u32 = v6182 & 255u32;
    let mut v6184: u64 = v6183 as u64;
    (*s).v6185 = (*s)
        .v7
        .wrapping_add(18446744073709550776 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6185, v6184);
    let mut v6187: u32 = v6183 ^ 6u32;
    let mut v6188: u32 = v6187 << 1 as u64;
    let mut v6189: u32 = v6188 & 250u32;
    let mut v6190: u32 = v6187.wrapping_add(3724825725u32);
    let mut v6191: u32 = v6190.wrapping_sub(v6189);
    let mut v6192: u32 = v6191 ^ 1594291839u32;
    let mut v6193: u32 = v6192 << 1 as u64;
    let mut v6194: u32 = v6193 & 18510u32;
    let mut v6195: u32 = v6192.wrapping_add(1981359143u32);
    let mut v6196: u32 = v6195.wrapping_sub(v6194);
    let mut v6197: u32 = v6183 ^ 4294967184u32;
    let mut v6198: u32 = v6197.wrapping_add(129136640u32);
    let mut v6199: u32 = v6198 ^ 64120415u32;
    let mut v6200: u32 = v6199 << 1 as u64;
    let mut v6201: u32 = v6200 & 146809520u32;
    let mut v6202: u32 = v6199.wrapping_add(234060632u32);
    let mut v6203: u32 = v6202.wrapping_sub(v6201);
    let mut v6204: u32 = v6203 ^ 160655893u32;
    let mut v6205: u64 = v6204 as u64;
    let mut v6206: u64 = v6205 << 2 as u64;
    let mut v6207: u64 = v6206.wrapping_add((*s).v5698);
    let mut v6208: u64 = temari_payload_read_sized::<4>(ctx, v6207);
    let mut v6209: u32 = v6208 as u32;
    let mut v6210: u32 = v6118 ^ v6181;
    let mut v6211: u32 = v6210 ^ v6128;
    let mut v6212: u32 = v6211 ^ 943434919u32;
    let mut v6213: u32 = v6212 << 1 as u64;
    let mut v6214: u32 = v6213.wrapping_add(107106922u32);
    let mut v6215: u32 = v6214 & 1136905670u32;
    let mut v6216: u32 = v6212.wrapping_add(2769489944u32);
    let mut v6217: u32 = v6216.wrapping_sub(v6215);
    (*s).v6218 = (*s)
        .v7
        .wrapping_add(18446744073709550840 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6218, v6098);
    let mut v6220: u32 = (v6097 as u64 >> 24 as u64)
        as u32;
    let mut v6221: u64 = v6220 as u64;
    (*s).v6222 = (*s)
        .v7
        .wrapping_add(18446744073709550856 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6222, v6221);
    let mut v6224: u64 = temari_payload_read_sized::<8>(ctx, (*s).v870);
    let mut v6225: u64 = v6224
        .wrapping_add(18446744072491186574 as u64);
    let mut v6226: u32 = v6220 << 2 as u64;
    let mut v6227: u32 = v6226 ^ 344u32;
    let mut v6228: u64 = v6227 as u64;
    let mut v6229: u64 = v6225.wrapping_add(v6228);
    let mut v6230: u64 = temari_payload_read_sized::<4>(ctx, v6229);
    let mut v6231: u32 = v6230 as u32;
    let mut v6232: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v6231 as u64
    } else {
        (v6231 as u64)
            << (18 as u64 & 31 as u64)
            | v6231 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6233: u32 = (v6232 as u64 >> 2 as u64)
        as u32;
    let mut v6234: u32 = (v6232 as u64 >> 1 as u64)
        as u32;
    let mut v6235: u32 = v6234 & 339009710u32;
    let mut v6236: u32 = v6233.wrapping_add(706375767u32);
    let mut v6237: u32 = v6236.wrapping_sub(v6235);
    let mut v6238: u32 = v6237 & 801342987u32;
    let mut v6239: u32 = v6238 ^ 197198856u32;
    let mut v6240: u32 = v6239 << 1 as u64;
    let mut v6241: u32 = v6240 & 142936086u32;
    let mut v6242: u32 = v6239.wrapping_add(1147069455u32);
    let mut v6243: u32 = v6242.wrapping_sub(v6241);
    let mut v6244: u32 = v6243 ^ 85958671u32;
    let mut v6245: u32 = v6244 << 1 as u64;
    let mut v6246: u32 = v6245 & 1762953324u32;
    let mut v6247: u32 = v6244.wrapping_add(881476662u32);
    let mut v6248: u32 = v6247.wrapping_sub(v6246);
    let mut v6249: u32 = v6196 ^ v6209;
    let mut v6250: u32 = v6249 ^ 2746922872u32;
    let mut v6251: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6250 as u64
    } else {
        (v6250 as u64)
            << (16 as u64 & 31 as u64)
            | v6250 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6252: u32 = v6232 ^ v6248;
    let mut v6253: u32 = v6252 ^ 694959106u32;
    let mut v6254: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6253 as u64
    } else {
        (v6253 as u64)
            << (24 as u64 & 31 as u64)
            | v6253 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6255: u32 = v6175 ^ v6254;
    let mut v6256: u32 = v6255 ^ v6251;
    let mut v6257: u32 = v6256 ^ v6217;
    let mut v6258: u64 = v6257 as u64;
    (*s).v6259 = (*s)
        .v7
        .wrapping_add(18446744073709551000 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6259, v6258);
    let mut v6261: u32 = v6257 ^ v6090;
    let mut v6262: u64 = v6261 as u64;
    let mut v6263: u32 = v6261 ^ 891559240u32;
    let mut v6264: u64 = v6263 as u64;
    (*s).v6265 = (*s)
        .v7
        .wrapping_add(18446744073709551336 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6265, v6264);
    let mut v6267: u32 = v6263 ^ v6095;
    let mut v6268: u64 = v6267 as u64;
    (*s).v6269 = (*s)
        .v7
        .wrapping_add(18446744073709550880 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6269, v6268);
    (*s).v6271 = (*s)
        .v7
        .wrapping_add(18446744073709550768 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6271, v6096);
    let mut v6273: u32 = v6267 ^ v6097;
    let mut v6274: u64 = v6273 as u64;
    (*s).v6275 = (*s)
        .v7
        .wrapping_add(18446744073709550848 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6275, v6274);
    let mut v6277: u32 = v6273 ^ 2155296730u32;
    let mut v6278: u64 = v6277 as u64;
    let mut v6279: u32 = (v6277 as u64 >> 24 as u64)
        as u32;
    let mut v6280: u64 = v6279 as u64;
    (*s).v6281 = (*s)
        .v7
        .wrapping_add(18446744073709550760 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6281, v6280);
    let mut v6283: u32 = v6279 << 2 as u64;
    let mut v6284: u32 = v6283 ^ 932u32;
    let mut v6285: u64 = v6284 as u64;
    let mut v6286: u64 = v6225.wrapping_add(v6285);
    let mut v6287: u64 = temari_payload_read_sized::<4>(ctx, v6286);
    let mut v6288: u32 = v6287 as u32;
    let mut v6289: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v6288 as u64
    } else {
        (v6288 as u64)
            << (18 as u64 & 31 as u64)
            | v6288 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6290: u32 = (v6289 as u64 >> 2 as u64)
        as u32;
    let mut v6291: u32 = (v6289 as u64 >> 1 as u64)
        as u32;
    let mut v6292: u32 = v6291 & 761431398u32;
    let mut v6293: u32 = v6290.wrapping_add(380715699u32);
    let mut v6294: u32 = v6293.wrapping_sub(v6292);
    let mut v6295: u32 = v6294 & 801342987u32;
    let mut v6296: u32 = v6295 ^ 134381579u32;
    let mut v6297: u32 = v6296 << 1 as u64;
    let mut v6298: u32 = v6297 & 419823636u32;
    let mut v6299: u32 = v6296.wrapping_add(211503338u32);
    let mut v6300: u32 = v6299.wrapping_sub(v6298);
    let mut v6301: u32 = v6300 ^ 101837486u32;
    let mut v6302: u32 = v6301 << 1 as u64;
    let mut v6303: u32 = v6302 & 3666299986u32;
    let mut v6304: u32 = v6301.wrapping_add(1834217385u32);
    let mut v6305: u32 = v6304.wrapping_sub(v6303);
    let mut v6306: u32 = (v6277 as u64 >> 8 as u64)
        as u32;
    let mut v6307: u32 = v6306 & 255u32;
    let mut v6308: u64 = v6307 as u64;
    (*s).v6309 = (*s)
        .v7
        .wrapping_add(18446744073709550648 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6309, v6308);
    let mut v6311: u32 = v6307 ^ 245u32;
    let mut v6312: u32 = v6311 << 1 as u64;
    let mut v6313: u32 = v6312 & 182u32;
    let mut v6314: u32 = v6311.wrapping_add(1107582811u32);
    let mut v6315: u32 = v6314.wrapping_sub(v6313);
    let mut v6316: u32 = v6315 ^ 35020635u32;
    let mut v6317: u32 = v6316 << 1 as u64;
    let mut v6318: u32 = v6317 & 2159804u32;
    let mut v6319: u32 = v6316.wrapping_add(221346398u32);
    let mut v6320: u32 = v6319.wrapping_sub(v6318);
    temari_payload_write_sized::<4>(ctx, (*s).v669, v6278);
    let mut v6322: u32 = v6277 & 255u32;
    let mut v6323: u64 = v6322 as u64;
    (*s).v6324 = (*s)
        .v7
        .wrapping_add(18446744073709550696 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6324, v6323);
    let mut v6326: u32 = v6322 ^ 189u32;
    let mut v6327: u32 = v6326 << 1 as u64;
    let mut v6328: u32 = v6327 & 308u32;
    let mut v6329: u32 = v6326.wrapping_add(36979866u32);
    let mut v6330: u32 = v6329.wrapping_sub(v6328);
    let mut v6331: u32 = v6330 ^ 3474312u32;
    let mut v6332: u32 = v6331 << 1 as u64;
    let mut v6333: u32 = v6332 & 67240394u32;
    let mut v6334: u32 = v6331.wrapping_add(1396121829u32);
    let mut v6335: u32 = v6334.wrapping_sub(v6333);
    let mut v6336: u32 = (v6277 as u64 >> 16 as u64)
        as u32;
    let mut v6337: u32 = v6336 & 255u32;
    let mut v6338: u64 = v6337 as u64;
    (*s).v6339 = (*s)
        .v7
        .wrapping_add(18446744073709550800 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6339, v6338);
    let mut v6341: u32 = v6337 ^ 136u32;
    let mut v6342: u32 = v6341 << 1 as u64;
    let mut v6343: u32 = v6342 & 360u32;
    let mut v6344: u32 = v6341.wrapping_add(1462812596u32);
    let mut v6345: u32 = v6344.wrapping_sub(v6343);
    let mut v6346: u32 = v6336 << 30 as u64;
    let mut v6347: u32 = 1912238343u32.wrapping_sub(v6346);
    let mut v6348: u32 = v6347 ^ 1912238343u32;
    let mut v6349: u32 = (v6277 as u64 >> 18 as u64)
        as u32;
    let mut v6350: u32 = v6349 & 63u32;
    let mut v6351: u32 = v6350 ^ 34u32;
    let mut v6352: u32 = v6351 << 1 as u64;
    let mut v6353: u32 = v6352 & 108u32;
    let mut v6354: u32 = v6351.wrapping_add(784354294u32);
    let mut v6355: u32 = v6354.wrapping_sub(v6353);
    let mut v6356: u32 = v6320 ^ 1294170805u32;
    let mut v6357: u64 = v6356 as u64;
    let mut v6358: u64 = v6357 << 2 as u64;
    let mut v6359: u64 = v6358.wrapping_add(v6225);
    let mut v6360: u64 = temari_payload_read_sized::<4>(ctx, v6359);
    let mut v6361: u32 = v6360 as u32;
    let mut v6362: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v6361 as u64
    } else {
        (v6361 as u64)
            << (18 as u64 & 31 as u64)
            | v6361 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6363: u32 = (v6362 as u64 >> 2 as u64)
        as u32;
    let mut v6364: u32 = (v6362 as u64 >> 1 as u64)
        as u32;
    let mut v6365: u32 = v6364 & 655030392u32;
    let mut v6366: u32 = v6355 | v6348;
    let mut v6367: u32 = v6366 ^ 784354294u32;
    let mut v6368: u32 = v6367 << 1 as u64;
    let mut v6369: u32 = v6368 & 517045064u32;
    let mut v6370: u32 = v6367.wrapping_add(258522532u32);
    let mut v6371: u32 = v6370.wrapping_sub(v6369);
    let mut v6372: u32 = v6371 ^ 2165561603u32;
    let mut v6373: u32 = (if 2 as u64
        & 31 as u64 == 0 as u64
    {
        v6372 as u64
    } else {
        (v6372 as u64)
            << (2 as u64 & 31 as u64)
            | v6372 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        2 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6374: u32 = v6373 ^ 971870925u32;
    let mut v6375: u64 = v6374 as u64;
    let mut v6376: u64 = v6375 << 2 as u64;
    let mut v6377: u64 = v6376.wrapping_add((*s).v5698);
    let mut v6378: u64 = temari_payload_read_sized::<4>(ctx, v6377);
    let mut v6379: u32 = v6378 as u32;
    let mut v6380: u32 = v6289 ^ v6305;
    let mut v6381: u32 = v6380 ^ 339671002u32;
    let mut v6382: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6381 as u64
    } else {
        (v6381 as u64)
            << (24 as u64 & 31 as u64)
            | v6381 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6383: u32 = v6363.wrapping_add(864386108u32);
    let mut v6384: u32 = v6383.wrapping_sub(v6365);
    let mut v6385: u32 = v6384 & 801342987u32;
    let mut v6386: u32 = v6385 ^ 650348034u32;
    let mut v6387: u32 = v6386 << 1 as u64;
    let mut v6388: u32 = v6387 & 1182793750u32;
    let mut v6389: u32 = v6386.wrapping_add(4081869243u32);
    let mut v6390: u32 = v6389.wrapping_sub(v6388);
    let mut v6391: u32 = v6335 ^ 1362520056u32;
    let mut v6392: u64 = v6391 as u64;
    let mut v6393: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    let mut v6394: u64 = v6393
        .wrapping_add(18446744072575991625 as u64);
    let mut v6395: u64 = v6392 << 2 as u64;
    let mut v6396: u64 = v6395.wrapping_add(v6394);
    let mut v6397: u64 = temari_payload_read_sized::<4>(ctx, v6396);
    let mut v6398: u32 = v6397 as u32;
    let mut v6399: u32 = v6382 ^ v6398;
    let mut v6400: u32 = v6390 ^ 1711698099u32;
    let mut v6401: u32 = v6400 << 1 as u64;
    let mut v6402: u32 = v6401 & 629149676u32;
    let mut v6403: u32 = v6400.wrapping_add(2463377398u32);
    let mut v6404: u32 = v6403.wrapping_sub(v6402);
    let mut v6405: u32 = v6345 ^ v6379;
    let mut v6406: u32 = v6405 ^ 59870782u32;
    let mut v6407: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6406 as u64
    } else {
        (v6406 as u64)
            << (16 as u64 & 31 as u64)
            | v6406 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6408: u32 = v6362 ^ v6404;
    let mut v6409: u32 = v6408 ^ 2142801099u32;
    let mut v6410: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6409 as u64
    } else {
        (v6409 as u64)
            << (8 as u64 & 31 as u64)
            | v6409 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6411: u32 = v6399 ^ v6410;
    let mut v6412: u32 = v6411 ^ v6407;
    let mut v6413: u32 = v6412 ^ v6257;
    let mut v6414: u64 = v6413 as u64;
    let mut v6415: u32 = (v6413 as u64 >> 8 as u64)
        as u32;
    let mut v6416: u32 = v6415 & 255u32;
    let mut v6417: u32 = v6416 ^ 139u32;
    (*s).v6418 = (*s)
        .v7
        .wrapping_add(18446744073709551176 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6418, v6414);
    (*s).v6420 = (*s)
        .v7
        .wrapping_add(18446744073709550912 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6420, v6414);
    let mut v6422: u32 = v6413 & 255u32;
    let mut v6423: u64 = v6422 as u64;
    (*s).v6424 = (*s)
        .v7
        .wrapping_add(18446744073709551200 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6424, v6423);
    let mut v6426: u32 = (v6413 as u64 >> 7 as u64)
        as u32;
    let mut v6427: u32 = v6426 & 64u32;
    let mut v6428: u64 = temari_payload_read_sized::<8>(ctx, (*s).v92);
    let mut v6429: u64 = v6428 << 32 as u64;
    let mut v6430: u64 = v6429
        .wrapping_add(18446703288700108800 as u64);
    let mut v6431: u64 = (v6430 as i64 >> 29 as u64)
        as u64;
    let mut v6432: u64 = v6431.wrapping_add((*s).v35);
    let mut v6433: u64 = temari_payload_read_sized::<8>(ctx, v6432);
    temari_payload_write_sized::<8>(ctx, (*s).v306, v6433);
    (*s).v6435 = (*s)
        .v7
        .wrapping_add(18446744073709550736 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6435, v6262);
    (*s).v6437 = (*s)
        .v7
        .wrapping_add(18446744073709550728 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6437, v6262);
    (*s).v6439 = (*s)
        .v7
        .wrapping_add(18446744073709550688 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6439, v6262);
    let mut v6441: u32 = (v6261 as u64 >> 8 as u64)
        as u32;
    let mut v6442: u32 = v6441 & 255u32;
    let mut v6443: u64 = v6442 as u64;
    (*s).v6444 = (*s)
        .v7
        .wrapping_add(18446744073709550600 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6444, v6443);
    let mut v6446: u64 = v6433
        .wrapping_add(18446744073371355086 as u64);
    let mut v6447: u32 = (v6261 as u64 >> 22 as u64)
        as u32;
    let mut v6448: u32 = v6447 & 1020u32;
    let mut v6449: u32 = v6448 ^ 12u32;
    let mut v6450: u64 = v6449 as u64;
    let mut v6451: u64 = v6446.wrapping_add(v6450);
    let mut v6452: u64 = temari_payload_read_sized::<4>(ctx, v6451);
    let mut v6453: u64 = v6452 & (4294967295 as u64);
    (*s).v6454 = (*s)
        .v7
        .wrapping_add(18446744073709550680 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6454, v6453);
    let mut v6456: u64 = temari_payload_read_sized::<4>(ctx, (*s).v875);
    let mut v6457: u64 = v6456 & (4294967295 as u64);
    let mut v6458: u64 = v6456 & (255 as u64);
    (*s).v6459 = (*s)
        .v7
        .wrapping_add(18446744073709550744 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6459, v6458);
    (*s).v6461 = (*s)
        .v7
        .wrapping_add(18446744073709550656 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6461, v6457);
    let mut v6463: u64 = v6456 >> 8 as u64;
    let mut v6464: u64 = v6463 & (255 as u64);
    (*s).v6465 = (*s)
        .v7
        .wrapping_add(18446744073709550304 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6465, v6464);
    (*s).v6467 = (*s)
        .v7
        .wrapping_add(18446744073709550616 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6467, v6457);
    let mut v6469: u64 = temari_payload_read_sized::<4>(ctx, (*s).v799);
    let mut v6470: u64 = v6469 & (4294967295 as u64);
    let mut v6471: u32 = v6469 as u32;
    let mut v6472: u32 = (v6471 as u64 >> 8 as u64)
        as u32;
    let mut v6473: u32 = v6472 & 255u32;
    let mut v6474: u32 = v6473 ^ 21u32;
    (*s).v6475 = (*s)
        .v7
        .wrapping_add(18446744073709550928 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6475, v6470);
    let mut v6477: u64 = v6469 & (255 as u64);
    (*s).v6478 = (*s)
        .v7
        .wrapping_add(18446744073709550544 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6478, v6477);
    (*s).v6480 = (*s)
        .v7
        .wrapping_add(18446744073709550640 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6480, v6470);
    let mut v6482: u32 = (v6471 as u64 >> 7 as u64)
        as u32;
    let mut v6483: u32 = v6482 & 324u32;
    let mut v6484: u32 = v6413 ^ 652411899u32;
    let mut v6485: u64 = v6484 as u64;
    (*s).v6486 = (*s)
        .v7
        .wrapping_add(18446744073709550560 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6486, v6485);
    let mut v6488: u32 = v6484 ^ v6095;
    let mut v6489: u64 = v6488 as u64;
    let mut v6490: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v6491: u32 = v6490 as u32;
    let mut v6492: u32 = v6488 ^ v6491;
    (*s).v6493 = (*s)
        .v7
        .wrapping_add(18446744073709551032 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6493, v6489);
    let mut v6495: u32 = v6492 & 255u32;
    let mut v6496: u64 = v6495 as u64;
    (*s).v6497 = (*s)
        .v7
        .wrapping_add(18446744073709550376 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6497, v6496);
    let mut v6499: u32 = v6495 ^ 109u32;
    let mut v6500: u32 = v6499 << 1 as u64;
    let mut v6501: u32 = v6500 & 312u32;
    let mut v6502: u32 = v6499.wrapping_add(3794045852u32);
    let mut v6503: u32 = v6502.wrapping_sub(v6501);
    let mut v6504: u32 = v6503 ^ 1615233944u32;
    let mut v6505: u32 = v6504 << 1 as u64;
    let mut v6506: u32 = v6505 & 8655608u32;
    let mut v6507: u32 = v6504.wrapping_add(4116183420u32);
    let mut v6508: u32 = v6507.wrapping_sub(v6506);
    let mut v6509: u32 = (v6492 as u64 >> 8 as u64)
        as u32;
    let mut v6510: u32 = v6509 & 255u32;
    let mut v6511: u64 = v6510 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2074, v6511);
    let mut v6513: u32 = v6510 ^ 98u32;
    let mut v6514: u32 = v6513 << 1 as u64;
    let mut v6515: u32 = v6514 & 318u32;
    let mut v6516: u32 = v6513.wrapping_add(124385183u32);
    let mut v6517: u32 = v6516.wrapping_sub(v6515);
    let mut v6518: u32 = v6517 ^ 55440830u32;
    let mut v6519: u32 = v6518 << 1 as u64;
    let mut v6520: u32 = v6519 & 4727836u32;
    let mut v6521: u32 = v6518.wrapping_add(23589390u32);
    let mut v6522: u32 = v6521.wrapping_sub(v6520);
    let mut v6523: u32 = (v6492 as u64 >> 24 as u64)
        as u32;
    let mut v6524: u64 = v6523 as u64;
    (*s).v6525 = (*s)
        .v7
        .wrapping_add(18446744073709550488 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6525, v6524);
    let mut v6527: u32 = v6523 << 2 as u64;
    let mut v6528: u32 = v6527 ^ 676u32;
    let mut v6529: u64 = v6528 as u64;
    let mut v6530: u64 = v6225.wrapping_add(v6529);
    let mut v6531: u64 = temari_payload_read_sized::<4>(ctx, v6530);
    let mut v6532: u32 = v6531 as u32;
    let mut v6533: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v6532 as u64
    } else {
        (v6532 as u64)
            << (18 as u64 & 31 as u64)
            | v6532 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6534: u32 = (v6533 as u64 >> 2 as u64)
        as u32;
    let mut v6535: u32 = (v6533 as u64 >> 1 as u64)
        as u32;
    let mut v6536: u32 = v6535 & 796640736u32;
    let mut v6537: u32 = v6534.wrapping_add(935191280u32);
    let mut v6538: u32 = v6537.wrapping_sub(v6536);
    let mut v6539: u32 = v6538 & 801342987u32;
    let mut v6540: u32 = v6539 ^ 209913354u32;
    let mut v6541: u32 = v6540 << 1 as u64;
    let mut v6542: u32 = v6541 & 436339712u32;
    let mut v6543: u32 = v6540.wrapping_add(218459120u32);
    let mut v6544: u32 = v6543.wrapping_sub(v6542);
    let mut v6545: u32 = v6544 ^ 84242424u32;
    let mut v6546: u32 = v6545 << 1 as u64;
    let mut v6547: u32 = v6546 & 1199387670u32;
    let mut v6548: u32 = v6545.wrapping_add(599694335u32);
    let mut v6549: u32 = v6548.wrapping_sub(v6547);
    let mut v6550: u32 = (v6492 as u64 >> 16 as u64)
        as u32;
    let mut v6551: u32 = v6550 & 255u32;
    let mut v6552: u64 = v6551 as u64;
    (*s).v6553 = (*s)
        .v7
        .wrapping_add(18446744073709550328 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6553, v6552);
    let mut v6555: u32 = v6551 ^ 78u32;
    let mut v6556: u32 = v6555 << 1 as u64;
    let mut v6557: u32 = v6556 & 440u32;
    let mut v6558: u32 = v6555.wrapping_add(1688284380u32);
    let mut v6559: u32 = v6558.wrapping_sub(v6557);
    let mut v6560: u32 = v6559 ^ 875443676u32;
    let mut v6561: u32 = v6560 << 1 as u64;
    let mut v6562: u32 = v6561 & 17180384u32;
    let mut v6563: u32 = v6560.wrapping_add(546517872u32);
    let mut v6564: u32 = v6563.wrapping_sub(v6562);
    let mut v6565: u32 = v6564 ^ 1880894025u32;
    let mut v6566: u64 = v6565 as u64;
    let mut v6567: u64 = v6566 << 2 as u64;
    let mut v6568: u64 = v6567.wrapping_add(v6225);
    let mut v6569: u64 = temari_payload_read_sized::<4>(ctx, v6568);
    let mut v6570: u32 = v6569 as u32;
    let mut v6571: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v6570 as u64
    } else {
        (v6570 as u64)
            << (18 as u64 & 31 as u64)
            | v6570 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6572: u32 = (v6571 as u64 >> 2 as u64)
        as u32;
    let mut v6573: u32 = (v6571 as u64 >> 1 as u64)
        as u32;
    let mut v6574: u32 = v6573 & 74241740u32;
    let mut v6575: u32 = v6572.wrapping_add(37120870u32);
    let mut v6576: u32 = v6575.wrapping_sub(v6574);
    let mut v6577: u32 = v6576 & 801342987u32;
    let mut v6578: u32 = v6577 ^ 230819337u32;
    let mut v6579: u32 = v6578 << 1 as u64;
    let mut v6580: u32 = v6579 & 84017174u32;
    let mut v6581: u32 = v6578.wrapping_add(43596283u32);
    let mut v6582: u32 = v6581.wrapping_sub(v6580);
    let mut v6583: u32 = v6582 ^ 4790523u32;
    let mut v6584: u32 = v6583 << 1 as u64;
    let mut v6585: u32 = v6584 & 111091508u32;
    let mut v6586: u32 = v6583.wrapping_add(55545754u32);
    let mut v6587: u32 = v6586.wrapping_sub(v6585);
    let mut v6588: u32 = v6508 ^ 2000024041u32;
    let mut v6589: u64 = v6588 as u64;
    let mut v6590: u32 = v6522 ^ 88338583u32;
    let mut v6591: u64 = v6590 as u64;
    let mut v6592: u64 = v6591 << 2 as u64;
    let mut v6593: u64 = v6592.wrapping_add(v6394);
    let mut v6594: u64 = temari_payload_read_sized::<4>(ctx, v6593);
    let mut v6595: u32 = v6594 as u32;
    let mut v6596: u32 = v6595 ^ 2656530292u32;
    let mut v6597: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6596 as u64
    } else {
        (v6596 as u64)
            << (8 as u64 & 31 as u64)
            | v6596 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6598: u64 = temari_payload_read_sized::<8>(ctx, (*s).v677);
    let mut v6599: u64 = v6598
        .wrapping_add(18446744072473874778 as u64);
    let mut v6600: u64 = v6589 << 2 as u64;
    let mut v6601: u64 = v6599.wrapping_add(v6600);
    let mut v6602: u64 = temari_payload_read_sized::<4>(ctx, v6601);
    let mut v6603: u32 = v6602 as u32;
    let mut v6604: u32 = v6597 ^ v6603;
    let mut v6605: u32 = v6533 ^ v6549;
    let mut v6606: u32 = v6605 ^ 2111316930u32;
    let mut v6607: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6606 as u64
    } else {
        (v6606 as u64)
            << (24 as u64 & 31 as u64)
            | v6606 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6608: u32 = v6604 ^ v6607;
    let mut v6609: u32 = v6571 ^ v6587;
    let mut v6610: u32 = v6609 ^ 1933284014u32;
    let mut v6611: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6610 as u64
    } else {
        (v6610 as u64)
            << (16 as u64 & 31 as u64)
            | v6610 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6612: u32 = v6608 ^ v6611;
    let mut v6613: u32 = v6488 ^ 3800751956u32;
    let mut v6614: u64 = v6613 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v799, v6614);
    let mut v6616: u32 = v6612 ^ v6484;
    let mut v6617: u64 = v6616 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v875, v6617);
    let mut v6619: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6265);
    let mut v6620: u32 = v6619 as u32;
    let mut v6621: u32 = v6612 ^ v6620;
    let mut v6622: u64 = v6621 as u64;
    (*s).v6623 = (*s)
        .v7
        .wrapping_add(18446744073709550296 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6623, v6622);
    (*s).v6625 = (*s)
        .v7
        .wrapping_add(18446744073709550312 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6625, v6622);
    let mut v6627: u32 = v6621 & 255u32;
    let mut v6628: u64 = v6627 as u64;
    (*s).v6629 = (*s)
        .v7
        .wrapping_add(18446744073709550360 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6629, v6628);
    let mut v6631: u32 = (v6621 as u64 >> 8 as u64)
        as u32;
    let mut v6632: u32 = v6631 & 255u32;
    let mut v6633: u64 = v6632 as u64;
    (*s).v6634 = (*s)
        .v7
        .wrapping_add(18446744073709550480 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6634, v6633);
    let mut v6636: u32 = v6621 ^ 148274523u32;
    let mut v6637: u64 = v6636 as u64;
    (*s).v6638 = (*s)
        .v7
        .wrapping_add(18446744073709550368 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6638, v6637);
    let mut v6640: u32 = v6636 ^ v6613;
    let mut v6641: u64 = v6640 as u64;
    (*s).v6642 = (*s)
        .v7
        .wrapping_add(18446744073709550456 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6642, v6641);
    let mut v6644: u32 = v6640 ^ v6492;
    let mut v6645: u64 = v6644 as u64;
    let mut v6646: u32 = (v6644 as u64 >> 8 as u64)
        as u32;
    let mut v6647: u32 = v6646 & 255u32;
    let mut v6648: u64 = temari_payload_read_sized::<8>(ctx, (*s).v795);
    let mut v6649: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2074);
    let mut v6650: u32 = v6649 as u32;
    let mut v6651: u32 = v6650 ^ 193u32;
    let mut v6652: u32 = v6651 << 1 as u64;
    let mut v6653: u32 = v6652 & 324u32;
    let mut v6654: u32 = v6651.wrapping_add(3141408418u32);
    let mut v6655: u32 = v6654.wrapping_sub(v6653);
    let mut v6656: u64 = v6655 as u64;
    (*s).v6657 = (*s)
        .v7
        .wrapping_add(18446744073709550512 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6657, v6656);
    let mut v6659: u32 = v6417.wrapping_sub(v6427);
    let mut v6660: u32 = v6659.wrapping_add(20222752u32);
    let mut v6661: u32 = v6660 ^ 3445232u32;
    let mut v6662: u32 = v6661 << 1 as u64;
    let mut v6663: u32 = v6662 & 33560066u32;
    let mut v6664: u32 = v6661.wrapping_add(57051905u32);
    let mut v6665: u32 = v6664.wrapping_sub(v6663);
    let mut v6666: u64 = v6665 as u64;
    (*s).v6667 = (*s)
        .v7
        .wrapping_add(18446744073709550472 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6667, v6666);
    let mut v6669: u64 = temari_payload_read_sized::<8>(ctx, (*s).v92);
    let mut v6670: u64 = v6669 << 32 as u64;
    let mut v6671: u64 = v6670
        .wrapping_add(18446701175576199168 as u64);
    let mut v6672: u64 = (v6671 as i64 >> 29 as u64)
        as u64;
    let mut v6673: u64 = v6672.wrapping_add((*s).v35);
    let mut v6674: u64 = temari_payload_read_sized::<8>(ctx, v6673);
    temari_payload_write_sized::<8>(ctx, (*s).v2074, v6674);
    let mut v6676: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2036);
    let mut v6677: u64 = v6674
        .wrapping_add(18446744073708570810 as u64);
    let mut v6678: u64 = v6676 << 2 as u64;
    let mut v6679: u64 = v6678
        & (17179869180 as u64);
    let mut v6680: u64 = v6679 ^ (592 as u64);
    let mut v6681: u64 = v6677.wrapping_add(v6680);
    (*s).v6682 = temari_payload_read_sized::<4>(ctx, v6681);
    let mut v6683: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6444);
    let mut v6684: u32 = v6683 as u32;
    let mut v6685: u32 = v6684 ^ 192u32;
    let mut v6686: u32 = v6685 << 1 as u64;
    let mut v6687: u32 = v6686 & 148u32;
    let mut v6688: u32 = v6685.wrapping_add(7892810u32);
    let mut v6689: u32 = v6688.wrapping_sub(v6687);
    let mut v6690: u64 = v6689 as u64;
    (*s).v6691 = (*s)
        .v7
        .wrapping_add(18446744073709550496 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6691, v6690);
    let mut v6693: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6168);
    let mut v6694: u64 = temari_payload_read_sized::<8>(ctx, (*s).v306);
    let mut v6695: u64 = v6694
        .wrapping_add(18446744073371355086 as u64);
    let mut v6696: u64 = v6693 << 2 as u64;
    let mut v6697: u64 = v6696
        & (17179869180 as u64);
    let mut v6698: u64 = v6697 ^ (228 as u64);
    let mut v6699: u64 = v6695.wrapping_add(v6698);
    let mut v6700: u64 = temari_payload_read_sized::<4>(ctx, v6699);
    let mut v6701: u64 = v6700 & (4294967295 as u64);
    let mut v6702: u64 = v6701 ^ (380011853 as u64);
    (*s).v6703 = (*s)
        .v7
        .wrapping_add(18446744073709550336 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6703, v6702);
    let mut v6705: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2049);
    let mut v6706: u32 = v6705 as u32;
    let mut v6707: u32 = v6706 ^ 142u32;
    let mut v6708: u32 = v6707 << 1 as u64;
    let mut v6709: u32 = v6708 & 230u32;
    let mut v6710: u32 = v6707.wrapping_add(25929075u32);
    let mut v6711: u32 = v6710.wrapping_sub(v6709);
    let mut v6712: u64 = v6711 as u64;
    (*s).v6713 = (*s)
        .v7
        .wrapping_add(18446744073709550464 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6713, v6712);
    let mut v6715: u32 = v6474.wrapping_sub(v6483);
    let mut v6716: u32 = v6715.wrapping_add(10132386u32);
    let mut v6717: u32 = v6716 ^ 35314466u32;
    let mut v6718: u32 = v6717 << 1 as u64;
    let mut v6719: u32 = v6718 & 39222u32;
    let mut v6720: u32 = v6717.wrapping_add(340393115u32);
    let mut v6721: u32 = v6720.wrapping_sub(v6719);
    let mut v6722: u64 = v6721 as u64;
    (*s).v6723 = (*s)
        .v7
        .wrapping_add(18446744073709550520 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v6723, v6722);
    let mut v6725: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6465);
    let mut v6726: u32 = v6725 as u32;
    let mut v6727: u32 = v6726 ^ 56u32;
    let mut v6728: u32 = v6727 << 1 as u64;
    let mut v6729: u32 = v6728 & 4294967280u32;
    let mut v6730: u32 = v6727.wrapping_add(6677240u32);
    let mut v6731: u32 = v6730.wrapping_sub(v6729);
    let mut v6732: u64 = v6731 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6444, v6732);
    let mut v6734: u32 = (v6644 as u64 >> 16 as u64)
        as u32;
    let mut v6735: u32 = v6734 & 255u32;
    let mut v6736: u32 = v6735 ^ 70u32;
    let mut v6737: u32 = v6736 << 1 as u64;
    let mut v6738: u32 = v6737 & 158u32;
    let mut v6739: u32 = v6736.wrapping_add(26791503u32);
    let mut v6740: u32 = v6739.wrapping_sub(v6738);
    let mut v6741: u32 = v6740 ^ 10011819u32;
    let mut v6742: u32 = v6741 << 1 as u64;
    let mut v6743: u32 = v6742 & 1532u32;
    let mut v6744: u32 = v6741.wrapping_add(378939134u32);
    let mut v6745: u32 = v6744.wrapping_sub(v6743);
    let mut v6746: u32 = v6745 ^ 395717700u32;
    let mut v6747: u64 = v6746 as u64;
    let mut v6748: u64 = v6747 << 2 as u64;
    let mut v6749: u64 = v6748.wrapping_add(v6225);
    let mut v6750: u64 = temari_payload_read_sized::<4>(ctx, v6749);
    let mut v6751: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1476);
    let mut v6752: u32 = v6751 as u32;
    let mut v6753: u32 = v6752 ^ 100u32;
    let mut v6754: u32 = v6753 << 1 as u64;
    let mut v6755: u32 = v6754 & 8u32;
    let mut v6756: u32 = v6753.wrapping_add(406313732u32);
    let mut v6757: u32 = v6756.wrapping_sub(v6755);
    let mut v6758: u64 = v6757 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v795, v6758);
    let mut v6760: u32 = v6647 ^ 216u32;
    let mut v6761: u32 = v6760 << 1 as u64;
    let mut v6762: u32 = v6761 & 240u32;
    let mut v6763: u32 = v6760.wrapping_add(1916411768u32);
    let mut v6764: u32 = v6763.wrapping_sub(v6762);
    let mut v6765: u32 = v6764 ^ 527921124u32;
    let mut v6766: u32 = v6765 << 1 as u64;
    let mut v6767: u32 = v6766 & 2425564202u32;
    let mut v6768: u32 = v6765.wrapping_add(1517917717u32);
    let mut v6769: u32 = v6768.wrapping_sub(v6767);
    let mut v6770: u32 = v6644 & 255u32;
    temari_payload_write_sized::<4>(ctx, (*s).v669, v6645);
    let mut v6772: u32 = v6770 ^ 187u32;
    let mut v6773: u32 = v6772 << 1 as u64;
    let mut v6774: u32 = v6773 & 214u32;
    let mut v6775: u32 = v6772.wrapping_add(369451883u32);
    let mut v6776: u32 = v6775.wrapping_sub(v6774);
    let mut v6777: u32 = v6769 ^ 926213845u32;
    let mut v6778: u64 = v6777 as u64;
    let mut v6779: u64 = temari_payload_read_sized::<8>(ctx, (*s).v677);
    let mut v6780: u64 = v6778 << 2 as u64;
    let mut v6781: u64 = v6780
        .wrapping_add(18446744072473874778 as u64);
    let mut v6782: u64 = v6781.wrapping_add(v6779);
    let mut v6783: u64 = temari_payload_read_sized::<4>(ctx, v6782);
    let mut v6784: u32 = v6776 ^ 1042347u32;
    let mut v6785: u32 = v6784 << 1 as u64;
    let mut v6786: u32 = v6785 & 67389360u32;
    let mut v6787: u32 = v6784.wrapping_add(710108120u32);
    let mut v6788: u32 = v6787.wrapping_sub(v6786);
    let mut v6789: u32 = v6788 ^ 1012525027u32;
    let mut v6790: u64 = v6789 as u64;
    let mut v6791: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    let mut v6792: u64 = v6791
        .wrapping_add(18446744072914961278 as u64);
    let mut v6793: u64 = v6790 << 2 as u64;
    let mut v6794: u64 = v6792.wrapping_add(v6793);
    let mut v6795: u64 = temari_payload_read_sized::<4>(ctx, v6794);
    let mut v6796: u32 = (v6644 as u64 >> 24 as u64)
        as u32;
    let mut v6797: u32 = v6796 << 2 as u64;
    let mut v6798: u32 = v6797 ^ 792u32;
    let mut v6799: u64 = v6798 as u64;
    let mut v6800: u64 = v6792.wrapping_add(v6799);
    let mut v6801: u64 = temari_payload_read_sized::<4>(ctx, v6800);
    let mut v6802: u64 = temari_payload_read_sized::<4>(ctx, (*s).v875);
    let mut v6803: u32 = v6770 ^ 233u32;
    let mut v6804: u32 = v6803 << 1 as u64;
    let mut v6805: u32 = v6804 & 392u32;
    let mut v6806: u32 = v6803.wrapping_add(109935556u32);
    let mut v6807: u32 = v6806.wrapping_sub(v6805);
    let mut v6808: u32 = v6807 ^ 21199172u32;
    let mut v6809: u32 = v6808 << 1 as u64;
    let mut v6810: u32 = v6809 & 151520104u32;
    let mut v6811: u32 = v6808.wrapping_add(480625076u32);
    let mut v6812: u32 = v6811.wrapping_sub(v6810);
    let mut v6813: u64 = v6670
        .wrapping_add(18446700290812936192 as u64);
    let mut v6814: u64 = (v6813 as i64 >> 29 as u64)
        as u64;
    let mut v6815: u64 = v6814.wrapping_add((*s).v35);
    (*s).v6816 = temari_payload_read_sized::<8>(ctx, v6815);
    let mut v6817: u32 = v6812 ^ 460047132u32;
    let mut v6818: u64 = v6817 as u64;
    (*s).v6819 = (*s)
        .v6816
        .wrapping_add(18446744072575239942 as u64);
    let mut v6820: u64 = v6818 << 2 as u64;
    let mut v6821: u64 = (*s).v6819.wrapping_add(v6820);
    let mut v6822: u64 = temari_payload_read_sized::<4>(ctx, v6821);
    let mut v6823: u64 = v6822 & (4294967294 as u64);
    let mut v6824: u32 = v6783 as u32;
    let mut v6825: u32 = v6824 ^ 92954447u32;
    (*s).v6826 = (if 8 as u64 & 31 as u64
        == 0 as u64
    {
        v6825 as u64
    } else {
        (v6825 as u64)
            << (8 as u64 & 31 as u64)
            | v6825 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v6827 = v6795 as u32;
    (*s).v6828 = v6802 as u32;
    let mut v6829: u32 = v6801 as u32;
    let mut v6830: u32 = v6796 ^ v6829;
    let mut v6831: u32 = v6830 ^ 1419850015u32;
    (*s).v6832 = (if 24 as u64 & 31 as u64
        == 0 as u64
    {
        v6831 as u64
    } else {
        (v6831 as u64)
            << (24 as u64 & 31 as u64)
            | v6831 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6833: u32 = v6770 ^ 50u32;
    let mut v6834: u32 = v6833 << 1 as u64;
    let mut v6835: u32 = v6834 & 224u32;
    let mut v6836: u32 = v6833.wrapping_add(2613339760u32);
    let mut v6837: u32 = v6836.wrapping_sub(v6835);
    let mut v6838: u32 = v6837 ^ 290351664u32;
    let mut v6839: u32 = v6838 << 1 as u64;
    let mut v6840: u32 = v6839 & 285218982u32;
    let mut v6841: u32 = v6838.wrapping_add(1771375699u32);
    (*s).v6842 = v6841.wrapping_sub(v6840);
    let mut v6843: u32 = v6750 as u32;
    let mut v6844: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v6843 as u64
    } else {
        (v6843 as u64)
            << (18 as u64 & 31 as u64)
            | v6843 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6845: u32 = (v6844 as u64 >> 2 as u64)
        as u32;
    let mut v6846: u32 = (v6844 as u64 >> 1 as u64)
        as u32;
    let mut v6847: u32 = v6846 & 480577374u32;
    let mut v6848: u32 = v6845.wrapping_add(240288687u32);
    let mut v6849: u32 = v6848.wrapping_sub(v6847);
    let mut v6850: u32 = v6849 & 801342987u32;
    let mut v6851: u32 = v6850 ^ 616695298u32;
    let mut v6852: u32 = v6851 << 1 as u64;
    let mut v6853: u32 = v6852 & 1225133076u32;
    let mut v6854: u32 = v6851.wrapping_add(616248942u32);
    let mut v6855: u32 = v6854.wrapping_sub(v6853);
    let mut v6856: u32 = v6855 ^ 103529070u32;
    let mut v6857: u32 = v6856 << 1 as u64;
    let mut v6858: u32 = v6857 & 563033136u32;
    let mut v6859: u32 = v6856.wrapping_add(281533336u32);
    let mut v6860: u32 = v6859.wrapping_sub(v6858);
    let mut v6861: u64 = v6648 & (4294967295 as u64);
    let mut v6862: u64 = v6861 ^ (169 as u64);
    let mut v6863: u64 = v6862 << 1 as u64;
    let mut v6864: u64 = v6863 & (314 as u64);
    let mut v6865: u64 = v6862.wrapping_sub(v6864);
    let mut v6866: u32 = v6865 as u32;
    let mut v6867: u32 = v6866.wrapping_add(952082333u32);
    let mut v6868: u32 = v6647 ^ 124u32;
    let mut v6869: u32 = v6868 << 1 as u64;
    let mut v6870: u32 = v6869 & 118u32;
    let mut v6871: u32 = v6868.wrapping_add(1566144315u32);
    let mut v6872: u32 = v6871.wrapping_sub(v6870);
    let mut v6873: u64 = v6822 << 32 as u64;
    let mut v6874: u64 = v6823 | v6873;
    let mut v6875: u64 = v6874 >> 1 as u64;
    let mut v6876: u32 = v6875 as u32;
    let mut v6877: u32 = v6844 ^ v6860;
    let mut v6878: u32 = v6877 ^ 1706290094u32;
    (*s).v6879 = (if 16 as u64 & 31 as u64
        == 0 as u64
    {
        v6878 as u64
    } else {
        (v6878 as u64)
            << (16 as u64 & 31 as u64)
            | v6878 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6880: u32 = v6872 ^ 425342467u32;
    let mut v6881: u32 = v6880 << 1 as u64;
    let mut v6882: u32 = v6881 & 2282101512u32;
    let mut v6883: u32 = v6880.wrapping_add(1711484292u32);
    let mut v6884: u32 = v6883.wrapping_sub(v6882);
    let mut v6885: u64 = temari_payload_read_sized::<8>(ctx, (*s).v306);
    (*s).v6886 = v6885
        .wrapping_add(18446744073371355086 as u64);
    let mut v6887: u32 = v6797 ^ 728u32;
    let mut v6888: u64 = v6887 as u64;
    let mut v6889: u64 = (*s).v6886.wrapping_add(v6888);
    let mut v6890: u64 = temari_payload_read_sized::<4>(ctx, v6889);
    let mut v6891: u32 = v6890 as u32;
    let mut v6892: u32 = v6891 ^ 2840394934u32;
    let mut v6893: u32 = v6884 ^ 570453062u32;
    let mut v6894: u64 = v6893 as u64;
    let mut v6895: u64 = v6894 << 2 as u64;
    let mut v6896: u64 = (*s).v6886.wrapping_add(v6895);
    let mut v6897: u64 = temari_payload_read_sized::<4>(ctx, v6896);
    let mut v6898: u32 = v6897 as u32;
    let mut v6899: u32 = v6898 ^ 4057217841u32;
    let mut v6900: u32 = v6735 ^ 198u32;
    let mut v6901: u32 = v6900 << 1 as u64;
    let mut v6902: u32 = v6901 & 4u32;
    let mut v6903: u32 = v6900.wrapping_add(2538025986u32);
    let mut v6904: u32 = v6903.wrapping_sub(v6902);
    let mut v6905: u32 = v6904 ^ 520568166u32;
    let mut v6906: u32 = v6905 << 1 as u64;
    let mut v6907: u32 = v6906 & 276828240u32;
    let mut v6908: u32 = v6905.wrapping_add(2085685288u32);
    let mut v6909: u32 = v6908.wrapping_sub(v6907);
    let mut v6910: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6899 as u64
    } else {
        (v6899 as u64)
            << (24 as u64 & 31 as u64)
            | v6899 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6911: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6892 as u64
    } else {
        (v6892 as u64)
            << (8 as u64 & 31 as u64)
            | v6892 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6912: u32 = v6876 ^ 3459246187u32;
    let mut v6913: u32 = (if 1 as u64
        & 31 as u64 == 0 as u64
    {
        v6912 as u64
    } else {
        (v6912 as u64)
            << (1 as u64 & 31 as u64)
            | v6912 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        1 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6914: u32 = v6913 ^ 1560871407u32;
    let mut v6915: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6914 as u64
    } else {
        (v6914 as u64)
            << (16 as u64 & 31 as u64)
            | v6914 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6916: u32 = v6909 ^ 4094755285u32;
    let mut v6917: u64 = v6916 as u64;
    let mut v6918: u64 = v6917 << 2 as u64;
    let mut v6919: u64 = (*s).v6819.wrapping_add(v6918);
    let mut v6920: u64 = temari_payload_read_sized::<4>(ctx, v6919);
    let mut v6921: u32 = v6920 as u32;
    let mut v6922: u32 = v6911 ^ v6921;
    let mut v6923: u32 = v6922 ^ v6910;
    let mut v6924: u32 = v6923 ^ v6915;
    let mut v6925: u64 = v6924 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2036, v6925);
    let mut v6927: u32 = v6867 ^ 430940033u32;
    let mut v6928: u32 = v6927 << 1 as u64;
    let mut v6929: u32 = v6928 & 2181138u32;
    let mut v6930: u32 = v6927.wrapping_add(242656265u32);
    let mut v6931: u32 = v6930.wrapping_sub(v6929);
    let mut v6932: u32 = v6931 ^ 795255994u32;
    let mut v6933: u64 = v6932 as u64;
    let mut v6934: u64 = v6933 << 2 as u64;
    let mut v6935: u64 = (*s).v6819.wrapping_add(v6934);
    let mut v6936: u64 = temari_payload_read_sized::<4>(ctx, v6935);
    let mut v6937: u32 = v6936 as u32;
    let mut v6938: u32 = v6937 ^ 2007693141u32;
    let mut v6939: u64 = v6670
        .wrapping_add(18446703980189843456 as u64);
    let mut v6940: u64 = (v6939 as i64 >> 29 as u64)
        as u64;
    let mut v6941: u64 = v6940.wrapping_add((*s).v35);
    (*s).v6942 = temari_payload_read_sized::<8>(ctx, v6941);
    let mut v6943: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2114);
    (*s).v6944 = (*s)
        .v6942
        .wrapping_add(18446744073016577005 as u64);
    let mut v6945: u64 = v6943 << 2 as u64;
    let mut v6946: u64 = v6945
        & (17179869180 as u64);
    let mut v6947: u64 = v6946 ^ (472 as u64);
    let mut v6948: u64 = v6947.wrapping_add((*s).v6944);
    let mut v6949: u64 = temari_payload_read_sized::<4>(ctx, v6948);
    let mut v6950: u32 = v6949 as u32;
    let mut v6951: u32 = v6950 << 1 as u64;
    let mut v6952: u32 = v6951.wrapping_add(2293262426u32);
    let mut v6953: u32 = v6952 & 3918484508u32;
    let mut v6954: u32 = v6950.wrapping_add(3105873467u32);
    let mut v6955: u32 = v6954.wrapping_sub(v6953);
    let mut v6956: u64 = temari_payload_read_sized::<8>(ctx, (*s).v881);
    let mut v6957: u32 = v6956 as u32;
    let mut v6958: u32 = v6957 ^ 24u32;
    let mut v6959: u32 = v6958 << 1 as u64;
    let mut v6960: u32 = v6959 & 302u32;
    let mut v6961: u32 = v6958.wrapping_add(23984791u32);
    let mut v6962: u32 = v6961.wrapping_sub(v6960);
    let mut v6963: u32 = v6962 ^ 67221751u32;
    let mut v6964: u32 = v6963 << 1 as u64;
    let mut v6965: u32 = v6964 & 43548706u32;
    let mut v6966: u32 = v6963.wrapping_add(693039121u32);
    let mut v6967: u32 = v6966.wrapping_sub(v6965);
    let mut v6968: u32 = v6967 ^ 740471491u32;
    let mut v6969: u64 = v6968 as u64;
    let mut v6970: u64 = v6969 << 2 as u64;
    let mut v6971: u64 = v6970.wrapping_add((*s).v6886);
    let mut v6972: u64 = temari_payload_read_sized::<4>(ctx, v6971);
    let mut v6973: u32 = v6972 as u32;
    let mut v6974: u32 = v6973 ^ 4268374699u32;
    let mut v6975: u32 = v6955 ^ 3996661945u32;
    let mut v6976: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6975 as u64
    } else {
        (v6975 as u64)
            << (8 as u64 & 31 as u64)
            | v6975 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6977: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6938 as u64
    } else {
        (v6938 as u64)
            << (24 as u64 & 31 as u64)
            | v6938 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6978: u64 = temari_payload_read_sized::<8>(ctx, (*s).v679);
    let mut v6979: u32 = v6978 as u32;
    let mut v6980: u32 = v6979 ^ 137u32;
    let mut v6981: u32 = v6980 << 1 as u64;
    let mut v6982: u32 = v6981 & 330u32;
    let mut v6983: u32 = v6980.wrapping_add(318951589u32);
    let mut v6984: u32 = v6983.wrapping_sub(v6982);
    let mut v6985: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6974 as u64
    } else {
        (v6974 as u64)
            << (16 as u64 & 31 as u64)
            | v6974 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6986: u32 = v6984 ^ 1839125157u32;
    let mut v6987: u32 = v6986 << 1 as u64;
    let mut v6988: u32 = v6987 & 2771924554u32;
    let mut v6989: u32 = v6986.wrapping_add(1409137445u32);
    let mut v6990: u32 = v6989.wrapping_sub(v6988);
    let mut v6991: u32 = v6990 ^ 761379213u32;
    let mut v6992: u64 = v6991 as u64;
    let mut v6993: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2074);
    (*s).v6994 = v6993
        .wrapping_add(18446744073708570810 as u64);
    let mut v6995: u64 = v6992 << 2 as u64;
    let mut v6996: u64 = v6995.wrapping_add((*s).v6994);
    let mut v6997: u64 = temari_payload_read_sized::<4>(ctx, v6996);
    let mut v6998: u32 = v6997 as u32;
    let mut v6999: u32 = (v6998 as u64 >> 4 as u64)
        as u32;
    let mut v7000: u32 = v6999 & 203275924u32;
    let mut v7001: u32 = v7000 ^ 592916u32;
    let mut v7002: u32 = v7001 << 1 as u64;
    let mut v7003: u32 = v7002 & 1211648u32;
    let mut v7004: u32 = v7001.wrapping_add(622499u32);
    let mut v7005: u32 = v7004.wrapping_sub(v7003);
    let mut v7006: u32 = v7005 ^ 360381u32;
    let mut v7007: u32 = v7006 << 1 as u64;
    let mut v7008: u32 = v7007 & 135179784u32;
    let mut v7009: u32 = v7006.wrapping_add(67589925u32);
    let mut v7010: u32 = v7009.wrapping_sub(v7008);
    let mut v7011: u32 = v6985 ^ v6977;
    let mut v7012: u32 = v7011 ^ v6976;
    let mut v7013: u32 = v7012 ^ v7010;
    let mut v7014: u32 = v7013 ^ v6998;
    let mut v7015: u64 = v7014 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6168, v7015);
    let mut v7017: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6657);
    let mut v7018: u32 = v7017 as u32;
    let mut v7019: u32 = v7018 ^ 468618784u32;
    let mut v7020: u32 = v7019 << 1 as u64;
    let mut v7021: u32 = v7020 & 1082135620u32;
    let mut v7022: u32 = v7019.wrapping_add(3041553954u32);
    let mut v7023: u32 = v7022.wrapping_sub(v7021);
    let mut v7024: u32 = v7023 ^ 362477121u32;
    let mut v7025: u64 = v7024 as u64;
    let mut v7026: u64 = v7025 << 2 as u64;
    let mut v7027: u64 = v7026.wrapping_add((*s).v6994);
    let mut v7028: u64 = temari_payload_read_sized::<4>(ctx, v7027);
    (*s).v7029 = v7028 as u32;
    let mut v7030: u64 = v7028 >> 4 as u64;
    let mut v7031: u64 = v7030 & (203275924 as u64);
    let mut v7032: u64 = v7031 ^ (135304192 as u64);
    let mut v7033: u64 = v7028 >> 3 as u64;
    let mut v7034: u64 = v7033 & (529448 as u64);
    let mut v7035: u64 = v7032.wrapping_sub(v7034);
    let mut v7036: u64 = v7035
        .wrapping_add(56888127 as u64);
    let mut v7037: u64 = v7036 & (4294967292 as u64);
    let mut v7038: u64 = v7037 ^ (24448828 as u64);
    let mut v7039: u64 = v7038 << 1 as u64;
    let mut v7040: u64 = v7039 & (413601104 as u64);
    let mut v7041: u64 = v7038.wrapping_sub(v7040);
    let mut v7042: u32 = v7041 as u32;
    (*s).v7043 = v7042.wrapping_add(1012106920u32);
    let mut v7044: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6420);
    let mut v7045: u64 = v7044 >> 22 as u64;
    let mut v7046: u64 = v7045 & (1020 as u64);
    let mut v7047: u64 = v7046 ^ (444 as u64);
    let mut v7048: u64 = v7047.wrapping_add((*s).v6819);
    let mut v7049: u64 = temari_payload_read_sized::<4>(ctx, v7048);
    let mut v7050: u32 = v7049 as u32;
    let mut v7051: u32 = v7050 ^ 4038918908u32;
    let mut v7052: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6418);
    let mut v7053: u32 = v7052 as u32;
    let mut v7054: u32 = (v7053 as u64 >> 16 as u64)
        as u32;
    let mut v7055: u32 = v7054 & 255u32;
    let mut v7056: u32 = v7055 ^ 225u32;
    let mut v7057: u32 = v7056 << 1 as u64;
    let mut v7058: u32 = v7057 & 362u32;
    let mut v7059: u32 = v7056.wrapping_add(3495526069u32);
    let mut v7060: u32 = v7059.wrapping_sub(v7058);
    let mut v7061: u32 = v7060 ^ 1348042430u32;
    let mut v7062: u32 = v7061 << 1 as u64;
    let mut v7063: u32 = v7062 & 532u32;
    let mut v7064: u32 = v7061.wrapping_add(4022256906u32);
    let mut v7065: u32 = v7064.wrapping_sub(v7063);
    let mut v7066: u32 = v7065 ^ 1874773447u32;
    let mut v7067: u64 = v7066 as u64;
    let mut v7068: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v7051 as u64
    } else {
        (v7051 as u64)
            << (8 as u64 & 31 as u64)
            | v7051 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v7069: u64 = v7067 << 2 as u64;
    let mut v7070: u64 = v7069.wrapping_add((*s).v6886);
    let mut v7071: u64 = temari_payload_read_sized::<4>(ctx, v7070);
    let mut v7072: u32 = v7071 as u32;
    let mut v7073: u32 = v7068 ^ v7072;
    let mut v7074: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6553);
    let mut v7075: u32 = v7074 as u32;
    let mut v7076: u32 = v7075 ^ 240u32;
    let mut v7077: u32 = v7076 << 1 as u64;
    let mut v7078: u32 = v7077 & 118u32;
    let mut v7079: u32 = v7076.wrapping_add(40381499u32);
    let mut v7080: u32 = v7079.wrapping_sub(v7078);
    let mut v7081: u32 = v7080 ^ 136847383u32;
    let mut v7082: u32 = v7081 << 1 as u64;
    let mut v7083: u32 = v7082 & 335549650u32;
    let mut v7084: u32 = v7081.wrapping_add(507210345u32);
    let mut v7085: u32 = v7084.wrapping_sub(v7083);
    let mut v7086: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6424);
    let mut v7087: u32 = v7086 as u32;
    let mut v7088: u32 = v7087 ^ 202u32;
    let mut v7089: u32 = v7088 << 1 as u64;
    let mut v7090: u32 = v7089 & 52u32;
    let mut v7091: u32 = v7088.wrapping_add(496191770u32);
    let mut v7092: u32 = v7091.wrapping_sub(v7090);
    let mut v7093: u32 = v7092 ^ 261574042u32;
    let mut v7094: u32 = v7093 << 1 as u64;
    let mut v7095: u32 = v7094 & 603980492u32;
    let mut v7096: u32 = v7093.wrapping_add(2048643430u32);
    let mut v7097: u32 = v7096.wrapping_sub(v7095);
    let mut v7098: u32 = v7097 ^ 1746916734u32;
    let mut v7099: u64 = v7098 as u64;
    let mut v7100: u64 = v7099 << 2 as u64;
    let mut v7101: u64 = v7100.wrapping_add((*s).v6819);
    let mut v7102: u64 = temari_payload_read_sized::<4>(ctx, v7101);
    let mut v7103: u32 = v7102 as u32;
    let mut v7104: u32 = v7103 ^ 3678885582u32;
    let mut v7105: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6497);
    let mut v7106: u32 = v7105 as u32;
    let mut v7107: u32 = v7106 ^ 202u32;
    let mut v7108: u32 = v7107 << 1 as u64;
    let mut v7109: u32 = v7108 & 4294967214u32;
    let mut v7110: u32 = v7107.wrapping_add(887652311u32);
    let mut v7111: u32 = v7110.wrapping_sub(v7109);
    let mut v7112: u32 = v7111 ^ 497843798u32;
    let mut v7113: u32 = v7112 << 1 as u64;
    let mut v7114: u32 = v7113 & 34016848u32;
    let mut v7115: u32 = v7112.wrapping_add(352552744u32);
    let mut v7116: u32 = v7115.wrapping_sub(v7114);
    let mut v7117: u32 = v7116 ^ 1011320549u32;
    let mut v7118: u64 = v7117 as u64;
    let mut v7119: u64 = v7118 << 2 as u64;
    let mut v7120: u64 = v7119.wrapping_add((*s).v6819);
    let mut v7121: u64 = temari_payload_read_sized::<4>(ctx, v7120);
    let mut v7122: u32 = v7121 as u32;
    (*s).v7123 = v7122 ^ 950368659u32;
    let mut v7124: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v7104 as u64
    } else {
        (v7104 as u64)
            << (16 as u64 & 31 as u64)
            | v7104 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v7125 = v7073 ^ v7124;
    let mut v7126: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6525);
    let mut v7127: u64 = v7126 << 2 as u64;
    let mut v7128: u64 = v7127
        & (17179869180 as u64);
    let mut v7129: u64 = v7128 ^ (952 as u64);
    let mut v7130: u64 = v7129.wrapping_add((*s).v6819);
    let mut v7131: u64 = temari_payload_read_sized::<4>(ctx, v7130);
    let mut v7132: u32 = v7131 as u32;
    let mut v7133: u32 = v7132 ^ 1746380011u32;
    (*s).v7134 = (if 8 as u64 & 31 as u64
        == 0 as u64
    {
        v7133 as u64
    } else {
        (v7133 as u64)
            << (8 as u64 & 31 as u64)
            | v7133 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v7135 = v7085 ^ 343631562u32;
    return 5 as u32;
}

