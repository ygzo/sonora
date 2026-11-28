#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_3ddd70_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_3ddd70_chunk_4(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_3ddd70_state,
) -> u32 {
    let mut v5805: u32 = (*s).v5804 & 335544992u32;
    let mut v5806: u32 = (*s).v5803.wrapping_add(442728784u32);
    let mut v5807: u32 = v5806.wrapping_sub(v5805);
    let mut v5808: u32 = (*s).v5795 & 255u32;
    let mut v5809: u64 = temari_payload_read_sized::<4>(ctx, (*s).v5779);
    let mut v5810: u64 = v5809 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v920, v5810);
    let mut v5812: u32 = (*s).v5794 ^ 591643524u32;
    let mut v5813: u64 = v5812 as u64;
    let mut v5814: u64 = v5813 << 2 as u64;
    let mut v5815: u64 = v5814.wrapping_add((*s).v5781);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5815);
    let mut v5817: u64 = temari_payload_read_sized::<4>(ctx, v5815);
    let mut v5818: u32 = v5817 as u32;
    let mut v5819: u64 = v5813 << 1 as u64;
    let mut v5820: u64 = v5819 & (4291268606 as u64);
    let mut v5821: u64 = v5813
        ^ (1154399274006231040 as u64);
    let mut v5822: u32 = v5807 ^ 276530266u32;
    let mut v5823: u64 = v5822 as u64;
    let mut v5824: u64 = v5813.wrapping_add(v5823);
    let mut v5825: u64 = v5824.wrapping_add(v5821);
    let mut v5826: u64 = v5825.wrapping_sub(v5820);
    let mut v5827: u64 = v5826 << 2 as u64;
    let mut v5828: u64 = v5823 << 1 as u64;
    let mut v5829: u64 = v5828 & (2617244666 as u64);
    let mut v5830: u64 = v5823
        ^ (1203590437227463170 as u64);
    let mut v5831: u64 = (*s)
        .v5781
        .wrapping_add(13829146977684627456 as u64);
    let mut v5832: u64 = v5831.wrapping_add(v5827);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5832);
    let mut v5834: u32 = v5808 ^ 40u32;
    let mut v5835: u32 = v5834 << 1 as u64;
    let mut v5836: u32 = v5835 & 362u32;
    let mut v5837: u32 = v5834.wrapping_add(20581301u32);
    let mut v5838: u32 = v5837.wrapping_sub(v5836);
    let mut v5839: u32 = v5838 ^ 2818675u32;
    let mut v5840: u32 = v5839 << 1 as u64;
    let mut v5841: u32 = v5840 & 2235620u32;
    let mut v5842: u32 = v5839.wrapping_add(3763826u32);
    let mut v5843: u32 = v5842.wrapping_sub(v5841);
    let mut v5844: u32 = v5843 ^ 19425146u32;
    let mut v5845: u64 = v5844 as u64;
    let mut v5846: u64 = v5830.wrapping_add(v5845);
    let mut v5847: u64 = v5846.wrapping_sub(v5829);
    let mut v5848: u64 = v5847 << 2 as u64;
    let mut v5849: u64 = v5848
        .wrapping_add(13632382324799698936 as u64);
    let mut v5850: u64 = v5849.wrapping_add(v5832);
    let mut v5851: u64 = temari_payload_read_sized::<4>(ctx, v5832);
    let mut v5852: u32 = v5851 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5850);
    let mut v5854: u64 = temari_payload_read_sized::<4>(ctx, v5850);
    let mut v5855: u32 = v5854 as u32;
    let mut v5856: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5855 as u64
    } else {
        (v5855 as u64)
            << (16 as u64 & 31 as u64)
            | v5855 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5857: u32 = (*s).v5622 ^ v5856;
    let mut v5858: u64 = v5857 as u64;
    let mut v5859: u32 = v5857 & 255u32;
    let mut v5860: u32 = (v5857 as u64 >> 8 as u64)
        as u32;
    let mut v5861: u32 = v5860 & 255u32;
    let mut v5862: u64 = v5861 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1807, v5862);
    temari_payload_write_sized::<4>(ctx, (*s).v871, v5858);
    let mut v5865: u64 = temari_payload_read_sized::<4>(ctx, (*s).v969);
    let mut v5866: u32 = v5865 as u32;
    let mut v5867: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5866 as u64
    } else {
        (v5866 as u64)
            << (24 as u64 & 31 as u64)
            | v5866 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5868: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5818 as u64
    } else {
        (v5818 as u64)
            << (16 as u64 & 31 as u64)
            | v5818 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5869: u32 = (*s).v5615 ^ v5868;
    let mut v5870: u32 = v5869 ^ v5867;
    let mut v5871: u64 = v5870 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v925, v5871);
    let mut v5873: u32 = (v5870 as u64 >> 8 as u64)
        as u32;
    let mut v5874: u32 = v5873 & 255u32;
    let mut v5875: u64 = v5874 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1281, v5875);
    let mut v5877: u32 = v5870 & 255u32;
    let mut v5878: u64 = v5845
        ^ (3494863681804900736 as u64);
    let mut v5879: u32 = v5844 << 1 as u64;
    let mut v5880: u32 = v5879 & 2000014590u32;
    let mut v5881: u64 = v5880 as u64;
    let mut v5882: u64 = v5878.wrapping_sub(v5881);
    let mut v5883: u32 = (if 24 as u64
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
    let mut v5884: u32 = (*s).v5738 ^ (*s).v5744;
    let mut v5885: u32 = v5884 ^ (*s).v5743;
    let mut v5886: u32 = v5885 ^ (*s).v5751;
    let mut v5887: u32 = v5886 ^ v5883;
    let mut v5888: u32 = (v5887 as u64 >> 8 as u64)
        as u32;
    let mut v5889: u32 = v5888 & 255u32;
    let mut v5890: u32 = v5889 ^ 208u32;
    let mut v5891: u32 = v5890 << 1 as u64;
    let mut v5892: u32 = v5891 & 126u32;
    let mut v5893: u32 = v5890.wrapping_add(4679999u32);
    let mut v5894: u32 = v5893.wrapping_sub(v5892);
    let mut v5895: u32 = v5894 ^ 2615582u32;
    let mut v5896: u32 = v5895 << 1 as u64;
    let mut v5897: u32 = v5896 & 67820u32;
    let mut v5898: u32 = v5895.wrapping_add(739873910u32);
    let mut v5899: u32 = v5898.wrapping_sub(v5897);
    let mut v5900: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v5901: u32 = v5900 as u32;
    let mut v5902: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5901 as u64
    } else {
        (v5901 as u64)
            << (8 as u64 & 31 as u64)
            | v5901 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v5903: u32 = (*s).v5763 ^ (*s).v5759;
    let mut v5904: u32 = v5903 ^ (*s).v5762;
    let mut v5905: u32 = v5904 ^ (*s).v5768;
    let mut v5906: u32 = v5905 ^ v5902;
    let mut v5907: u64 = v5906 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v920, v5907);
    let mut v5909: u32 = v5899 ^ 746132594u32;
    let mut v5910: u64 = v5909 as u64;
    let mut v5911: u64 = v5882.wrapping_add(v5910);
    let mut v5912: u64 = v5911 << 2 as u64;
    let mut v5913: u64 = v5910 << 1 as u64;
    let mut v5914: u64 = v5913 & (3181377302 as u64);
    let mut v5915: u64 = v5910
        ^ (217721045366342772 as u64);
    let mut v5916: u32 = (v5857 as u64 >> 24 as u64)
        as u32;
    let mut v5917: u64 = v5850
        .wrapping_add(4467289346489948672 as u64);
    let mut v5918: u64 = v5917.wrapping_add(v5912);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5918);
    let mut v5920: u32 = v5916 ^ 110u32;
    let mut v5921: u64 = v5920 as u64;
    let mut v5922: u64 = v5915.wrapping_add(v5921);
    let mut v5923: u64 = v5922.wrapping_sub(v5914);
    let mut v5924: u64 = v5923 << 2 as u64;
    let mut v5925: u32 = v5859 ^ 234u32;
    let mut v5926: u32 = v5925 << 1 as u64;
    let mut v5927: u32 = v5926 & 190u32;
    let mut v5928: u32 = v5925.wrapping_add(3933283679u32);
    let mut v5929: u32 = v5928.wrapping_sub(v5927);
    let mut v5930: u32 = v5929 ^ 1647588669u32;
    let mut v5931: u32 = v5930 << 1 as u64;
    let mut v5932: u32 = v5931 & 8772u32;
    let mut v5933: u32 = v5930.wrapping_add(1142984994u32);
    let mut v5934: u32 = v5933.wrapping_sub(v5932);
    let mut v5935: u64 = v5921
        ^ (587922725084598529 as u64);
    let mut v5936: u32 = v5920 << 1 as u64;
    let mut v5937: u32 = v5936 & 508u32;
    let mut v5938: u64 = v5937 as u64;
    let mut v5939: u64 = v5935.wrapping_sub(v5938);
    let mut v5940: u64 = temari_payload_read_sized::<4>(ctx, v5918);
    let mut v5941: u32 = v5940 as u32;
    let mut v5942: u64 = v5918
        .wrapping_add(17575859892244180528 as u64);
    let mut v5943: u64 = v5942.wrapping_add(v5924);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5943);
    let mut v5945: u32 = v5934 ^ 3429204394u32;
    let mut v5946: u64 = v5945 as u64;
    let mut v5947: u64 = v5939.wrapping_add(v5946);
    let mut v5948: u64 = v5947 << 2 as u64;
    let mut v5949: u64 = v5946 << 1 as u64;
    let mut v5950: u64 = v5949 & (1876950010 as u64);
    let mut v5951: u64 = v5946
        ^ (74376747664015874 as u64);
    let mut v5952: u64 = v5951.wrapping_sub(v5950);
    let mut v5953: u64 = temari_payload_read_sized::<4>(ctx, v5943);
    let mut v5954: u32 = v5953 as u32;
    let mut v5955: u64 = v5948
        .wrapping_add(16095053173371157500 as u64);
    let mut v5956: u64 = v5955.wrapping_add(v5943);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5956);
    let mut v5958: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1807);
    let mut v5959: u32 = v5958 as u32;
    let mut v5960: u32 = v5959 ^ 75u32;
    let mut v5961: u32 = v5960 << 1 as u64;
    let mut v5962: u32 = v5961 & 30u32;
    let mut v5963: u32 = v5960.wrapping_add(2472248847u32);
    let mut v5964: u32 = v5963.wrapping_sub(v5962);
    let mut v5965: u32 = v5964 ^ 1407042702u32;
    let mut v5966: u32 = v5965 << 1 as u64;
    let mut v5967: u32 = v5966 & 262566u32;
    let mut v5968: u32 = v5965.wrapping_add(610938067u32);
    let mut v5969: u32 = v5968.wrapping_sub(v5967);
    let mut v5970: u32 = v5969 ^ 3840700115u32;
    let mut v5971: u64 = v5970 as u64;
    let mut v5972: u64 = v5952.wrapping_add(v5971);
    let mut v5973: u64 = v5972 << 2 as u64;
    let mut v5974: u64 = v5971
        ^ (2451542708435591184 as u64);
    let mut v5975: u32 = v5970 << 1 as u64;
    let mut v5976: u32 = v5975 & 2147401694u32;
    let mut v5977: u64 = v5976 as u64;
    let mut v5978: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v5979: u64 = v5978 >> 24 as u64;
    let mut v5980: u64 = temari_payload_read_sized::<4>(ctx, v5956);
    let mut v5981: u32 = v5980 as u32;
    let mut v5982: u64 = v5956
        .wrapping_add(18149237083053488120 as u64);
    let mut v5983: u64 = v5982.wrapping_add(v5973);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5983);
    let mut v5985: u64 = v5979 & (255 as u64);
    let mut v5986: u64 = v5985 ^ (113 as u64);
    let mut v5987: u64 = v5974.wrapping_add(v5986);
    let mut v5988: u64 = v5987.wrapping_sub(v5977);
    let mut v5989: u64 = v5988 << 2 as u64;
    let mut v5990: u64 = temari_payload_read_sized::<4>(ctx, v5983);
    let mut v5991: u64 = v5990 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v969, v5991);
    let mut v5993: u64 = v5986 << 2 as u64;
    let mut v5994: u64 = v5983
        .wrapping_add(8640573239967186880 as u64);
    let mut v5995: u64 = v5994.wrapping_add(v5989);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v5995);
    let mut v5997: u64 = v5995.wrapping_sub(v5993);
    let mut v5998: u64 = temari_payload_read_sized::<4>(ctx, (*s).v871);
    let mut v5999: u32 = v5998 as u32;
    let mut v6000: u32 = (v5999 as u64 >> 16 as u64)
        as u32;
    let mut v6001: u32 = v6000 & 255u32;
    let mut v6002: u32 = v6001 ^ 63u32;
    let mut v6003: u32 = v6002 << 1 as u64;
    let mut v6004: u32 = v6003 & 458u32;
    let mut v6005: u32 = v6002.wrapping_add(11943397u32);
    let mut v6006: u32 = v6005.wrapping_sub(v6004);
    let mut v6007: u32 = v6006 ^ 1457645u32;
    let mut v6008: u32 = v6007 << 1 as u64;
    let mut v6009: u32 = v6008 & 16779910u32;
    let mut v6010: u32 = v6007.wrapping_add(2043309379u32);
    let mut v6011: u32 = v6010.wrapping_sub(v6009);
    let mut v6012: u32 = (v5870 as u64 >> 24 as u64)
        as u32;
    let mut v6013: u64 = temari_payload_read_sized::<4>(ctx, v5995);
    let mut v6014: u32 = v6013 as u32;
    let mut v6015: u32 = v6012 ^ 14u32;
    let mut v6016: u64 = v6015 as u64;
    let mut v6017: u64 = v6016 << 2 as u64;
    let mut v6018: u64 = v5997.wrapping_add(v6017);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6018);
    let mut v6020: u64 = temari_payload_read_sized::<4>(ctx, v6018);
    let mut v6021: u64 = v6020 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1807, v6021);
    let mut v6023: u64 = v6016
        ^ (434598772797112833 as u64);
    let mut v6024: u32 = v6015 << 1 as u64;
    let mut v6025: u32 = v6024 & 508u32;
    let mut v6026: u64 = v6025 as u64;
    let mut v6027: u32 = v6011 ^ 2037017894u32;
    let mut v6028: u64 = v6027 as u64;
    let mut v6029: u64 = v6023.wrapping_add(v6016);
    let mut v6030: u64 = v6029.wrapping_sub(v6026);
    let mut v6031: u64 = v6030.wrapping_add(v6028);
    let mut v6032: u64 = v6031 << 2 as u64;
    let mut v6033: u64 = v6028 << 1 as u64;
    let mut v6034: u64 = v6033 & (535535422 as u64);
    let mut v6035: u64 = v6028
        ^ (108685625163133024 as u64);
    let mut v6036: u64 = v6035.wrapping_sub(v6034);
    let mut v6037: u64 = v5997
        .wrapping_add(16708348982521100284 as u64);
    let mut v6038: u64 = v6037.wrapping_add(v6032);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6038);
    let mut v6040: u64 = temari_payload_read_sized::<1>(ctx, (*s).v920);
    let mut v6041: u32 = v6040 as u32;
    let mut v6042: u32 = v6041 & 255u32;
    let mut v6043: u32 = v6042 ^ 89u32;
    let mut v6044: u32 = v6043 << 1 as u64;
    let mut v6045: u32 = v6044 & 340u32;
    let mut v6046: u32 = v6043.wrapping_sub(v6045);
    let mut v6047: u32 = v6046.wrapping_add(638103210u32);
    let mut v6048: u32 = v6047 ^ 69774922u32;
    let mut v6049: u32 = v6046 << 1 as u64;
    let mut v6050: u32 = v6049.wrapping_add(68246868u32);
    let mut v6051: u32 = v6050 & 67109194u32;
    let mut v6052: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v5941 as u64
    } else {
        (v5941 as u64)
            << (24 as u64 & 31 as u64)
            | v5941 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6053: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549616 as u64);
    let mut v6054: u64 = temari_payload_read_sized::<4>(ctx, v6053);
    let mut v6055: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1759);
    let mut v6056: u64 = v6055 ^ v6054;
    let mut v6057: u32 = v6056 as u32;
    let mut v6058: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6014 as u64
    } else {
        (v6014 as u64)
            << (8 as u64 & 31 as u64)
            | v6014 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6059: u64 = temari_payload_read_sized::<4>(ctx, v6038);
    let mut v6060: u32 = v6059 as u32;
    let mut v6061: u32 = v6058 ^ v6052;
    let mut v6062: u32 = v6061 ^ v6057;
    let mut v6063: u32 = v6062 ^ v6060;
    let mut v6064: u64 = v6063 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v871, v6064);
    let mut v6066: u32 = v6048.wrapping_add(177229989u32);
    let mut v6067: u32 = v6066.wrapping_sub(v6051);
    let mut v6068: u32 = v6067 ^ 682643616u32;
    let mut v6069: u64 = v6068 as u64;
    let mut v6070: u64 = v6036.wrapping_add(v6069);
    let mut v6071: u64 = v6070 << 2 as u64;
    let mut v6072: u64 = v6038
        .wrapping_add(18012001573057019520 as u64);
    let mut v6073: u64 = v6072.wrapping_add(v6071);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6073);
    let mut v6075: u64 = temari_payload_read_sized::<4>(ctx, v6073);
    let mut v6076: u32 = v6075 as u32;
    let mut v6077: u32 = (v6076 as u64 >> 16 as u64)
        as u32;
    let mut v6078: u32 = (v6076 as u64 >> 15 as u64)
        as u32;
    let mut v6079: u32 = v6078 & 16572u32;
    let mut v6080: u32 = v6076 << 16 as u64;
    let mut v6081: u32 = v6076 << 17 as u64;
    let mut v6082: u32 = v6081 & 1397882880u32;
    let mut v6083: u64 = v6069 << 1 as u64;
    let mut v6084: u64 = v6083 & (3967808190 as u64);
    let mut v6085: u64 = v6069
        ^ (39302197917255328 as u64);
    let mut v6086: u32 = (v5887 as u64 >> 16 as u64)
        as u32;
    let mut v6087: u32 = v6086 & 255u32;
    let mut v6088: u32 = v6087 ^ 132u32;
    let mut v6089: u32 = (v5887 as u64 >> 15 as u64)
        as u32;
    let mut v6090: u32 = v6089 & 192u32;
    let mut v6091: u32 = v6088.wrapping_sub(v6090);
    let mut v6092: u32 = v6091.wrapping_add(172672864u32);
    let mut v6093: u32 = v6092 ^ 41068064u32;
    let mut v6094: u32 = v6093 << 1 as u64;
    let mut v6095: u32 = v6094 & 1111390u32;
    let mut v6096: u32 = v6093.wrapping_add(604699311u32);
    let mut v6097: u32 = v6096.wrapping_sub(v6095);
    let mut v6098: u64 = temari_payload_read_sized::<4>(ctx, (*s).v925);
    let mut v6099: u32 = v6098 as u32;
    let mut v6100: u32 = (v6099 as u64 >> 16 as u64)
        as u32;
    let mut v6101: u32 = v6100 & 255u32;
    let mut v6102: u32 = v6101 ^ 79u32;
    let mut v6103: u32 = v6102 << 1 as u64;
    let mut v6104: u32 = v6103 & 224u32;
    let mut v6105: u32 = v6102.wrapping_add(1015121008u32);
    let mut v6106: u32 = v6105.wrapping_sub(v6104);
    let mut v6107: u32 = v6106 ^ 3667635284u32;
    let mut v6108: u32 = v6107 << 1 as u64;
    let mut v6109: u32 = v6108 & 2281968452u32;
    let mut v6110: u32 = v6107.wrapping_add(3446065570u32);
    let mut v6111: u32 = v6110.wrapping_sub(v6109);
    let mut v6112: u32 = v6097 ^ 741514123u32;
    let mut v6113: u64 = v6112 as u64;
    let mut v6114: u64 = v6085.wrapping_add(v6113);
    let mut v6115: u64 = v6114.wrapping_sub(v6084);
    let mut v6116: u64 = v6115 << 2 as u64;
    let mut v6117: u64 = v6113 << 1 as u64;
    let mut v6118: u64 = v6117 & (2139025146 as u64);
    let mut v6119: u64 = v6113
        ^ (1873505417523398786 as u64);
    let mut v6120: u64 = v6119.wrapping_sub(v6118);
    let mut v6121: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v5954 as u64
    } else {
        (v5954 as u64)
            << (8 as u64 & 31 as u64)
            | v5954 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6122: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549656 as u64);
    let mut v6123: u64 = temari_payload_read_sized::<4>(ctx, v6122);
    let mut v6124: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1937);
    let mut v6125: u64 = v6124 ^ v6123;
    let mut v6126: u32 = v6125 as u32;
    let mut v6127: u64 = v6073
        .wrapping_add(18289535282040530304 as u64);
    let mut v6128: u64 = v6127.wrapping_add(v6116);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6128);
    let mut v6130: u64 = temari_payload_read_sized::<4>(ctx, v6128);
    let mut v6131: u32 = v6130 as u32;
    let mut v6132: u32 = v6111 ^ 729604403u32;
    let mut v6133: u64 = v6132 as u64;
    let mut v6134: u64 = v6120.wrapping_add(v6133);
    let mut v6135: u64 = v6134 << 2 as u64;
    let mut v6136: u32 = v6080.wrapping_add(698983016u32);
    let mut v6137: u32 = v6136.wrapping_sub(v6082);
    let mut v6138: u32 = v6077.wrapping_add(895426654u32);
    let mut v6139: u32 = v6138.wrapping_sub(v6079);
    let mut v6140: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1281);
    let mut v6141: u32 = v6140 as u32;
    let mut v6142: u32 = v6141 ^ 211u32;
    let mut v6143: u32 = v6142 << 1 as u64;
    let mut v6144: u32 = v6143 & 4294967282u32;
    let mut v6145: u32 = v6142.wrapping_add(2310738681u32);
    let mut v6146: u32 = v6145.wrapping_sub(v6144);
    let mut v6147: u32 = v6146 ^ 146518361u32;
    let mut v6148: u32 = v6147 << 1 as u64;
    let mut v6149: u32 = v6148 & 33638020u32;
    let mut v6150: u32 = v6147.wrapping_add(2177753922u32);
    let mut v6151: u32 = v6150.wrapping_sub(v6149);
    let mut v6152: u64 = v6133 << 1 as u64;
    let mut v6153: u64 = v6152 & (3151756124 as u64);
    let mut v6154: u64 = v6133
        ^ (153871503213068881 as u64);
    let mut v6155: u64 = v6154.wrapping_sub(v6153);
    let mut v6156: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v5981 as u64
    } else {
        (v5981 as u64)
            << (16 as u64 & 31 as u64)
            | v5981 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6157: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549664 as u64);
    let mut v6158: u64 = temari_payload_read_sized::<4>(ctx, v6157);
    let mut v6159: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549688 as u64);
    let mut v6160: u64 = temari_payload_read_sized::<4>(ctx, v6159);
    let mut v6161: u64 = v6160 ^ v6158;
    (*s).v6162 = (*s)
        .v6
        .wrapping_add(18446744073709550328 as u64);
    let mut v6163: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6162);
    let mut v6164: u64 = v6161 ^ v6163;
    let mut v6165: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1927);
    let mut v6166: u64 = v6164 ^ v6165;
    let mut v6167: u32 = v6166 as u32;
    let mut v6168: u32 = v6156 ^ v6167;
    let mut v6169: u64 = v6128
        .wrapping_add(10952722403615956472 as u64);
    let mut v6170: u64 = v6169.wrapping_add(v6135);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6170);
    let mut v6172: u64 = temari_payload_read_sized::<4>(ctx, v6170);
    let mut v6173: u32 = v6172 as u32;
    let mut v6174: u32 = v6168 ^ v6173;
    let mut v6175: u32 = v6151 ^ 13451274u32;
    let mut v6176: u64 = v6175 as u64;
    let mut v6177: u64 = v6155.wrapping_add(v6176);
    let mut v6178: u64 = v6177 << 2 as u64;
    let mut v6179: u64 = v6176 << 1 as u64;
    let mut v6180: u64 = v6179 & (4944395774 as u64);
    let mut v6181: u64 = v6176
        ^ (1733886236317532416 as u64);
    let mut v6182: u32 = (v5887 as u64 >> 24 as u64)
        as u32;
    let mut v6183: u64 = v6170
        .wrapping_add(17831258060857276092 as u64);
    let mut v6184: u64 = v6183.wrapping_add(v6178);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6184);
    let mut v6186: u32 = v6182 ^ 113u32;
    let mut v6187: u64 = v6186 as u64;
    let mut v6188: u64 = v6181.wrapping_add(v6187);
    let mut v6189: u64 = v6188.wrapping_sub(v6180);
    let mut v6190: u64 = v6189 << 2 as u64;
    let mut v6191: u32 = v5877 ^ 117u32;
    let mut v6192: u32 = v6191 << 1 as u64;
    let mut v6193: u32 = v6192 & 210u32;
    let mut v6194: u32 = v6191.wrapping_add(565771881u32);
    let mut v6195: u32 = v6194.wrapping_sub(v6193);
    let mut v6196: u32 = v6195 ^ 29013352u32;
    let mut v6197: u32 = v6196 << 1 as u64;
    let mut v6198: u32 = v6197 & 37688u32;
    let mut v6199: u32 = v6196.wrapping_add(518343068u32);
    let mut v6200: u32 = v6199.wrapping_sub(v6198);
    let mut v6201: u64 = v6187
        ^ (1152996413668858010 as u64);
    let mut v6202: u32 = v6186 << 1 as u64;
    let mut v6203: u32 = v6202 & 202u32;
    let mut v6204: u64 = v6203 as u64;
    let mut v6205: u64 = v6201.wrapping_sub(v6204);
    let mut v6206: u32 = v5887 & 255u32;
    let mut v6207: u64 = temari_payload_read_sized::<4>(ctx, v6184);
    let mut v6208: u32 = v6207 as u32;
    let mut v6209: u64 = v6184
        .wrapping_add(11511199128439421952 as u64);
    let mut v6210: u64 = v6209.wrapping_add(v6190);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6210);
    let mut v6212: u32 = v6200 ^ 1055326812u32;
    let mut v6213: u64 = v6212 as u64;
    let mut v6214: u64 = v6205.wrapping_add(v6213);
    let mut v6215: u64 = v6214 << 2 as u64;
    let mut v6216: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v6217: u32 = v6216 as u32;
    let mut v6218: u32 = (v6217 as u64 >> 8 as u64)
        as u32;
    let mut v6219: u32 = v6218 & 255u32;
    let mut v6220: u32 = v6219 ^ 2155959281u32;
    let mut v6221: u32 = v6220 << 1 as u64;
    let mut v6222: u32 = v6221 & 132550u32;
    let mut v6223: u32 = v6220.wrapping_add(3726486243u32);
    let mut v6224: u32 = v6223.wrapping_sub(v6222);
    let mut v6225: u64 = v6213 << 1 as u64;
    let mut v6226: u64 = v6225 & (3183451770 as u64);
    let mut v6227: u64 = v6213
        ^ (1587766259320107202 as u64);
    let mut v6228: u64 = v6227.wrapping_sub(v6226);
    let mut v6229: u64 = temari_payload_read_sized::<4>(ctx, v6210);
    let mut v6230: u32 = v6229 as u32;
    let mut v6231: u64 = v6215
        .wrapping_add(13834758419034119576 as u64);
    let mut v6232: u64 = v6231.wrapping_add(v6210);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6232);
    let mut v6234: u32 = v6224 ^ 1587345895u32;
    let mut v6235: u64 = v6234 as u64;
    let mut v6236: u64 = v6228.wrapping_add(v6235);
    let mut v6237: u64 = v6236 << 2 as u64;
    let mut v6238: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6230 as u64
    } else {
        (v6230 as u64)
            << (8 as u64 & 31 as u64)
            | v6230 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6239: u32 = v6174 ^ v6238;
    let mut v6240: u64 = v6239 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v925, v6240);
    let mut v6242: u32 = v6206 ^ 250u32;
    let mut v6243: u32 = v6242 << 1 as u64;
    let mut v6244: u32 = v6243 & 34u32;
    let mut v6245: u32 = v6242.wrapping_add(18108433u32);
    let mut v6246: u32 = v6245.wrapping_sub(v6244);
    let mut v6247: u32 = v6246 ^ 44915991u32;
    let mut v6248: u32 = v6247 << 1 as u64;
    let mut v6249: u32 = v6248 & 120589356u32;
    let mut v6250: u32 = v6247.wrapping_add(803128854u32);
    let mut v6251: u32 = v6250.wrapping_sub(v6249);
    let mut v6252: u64 = v6235 << 1 as u64;
    let mut v6253: u64 = v6252 & (4277231532 as u64);
    let mut v6254: u64 = v6235
        ^ (44002609971286057 as u64);
    let mut v6255: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v6256: u64 = temari_payload_read_sized::<4>(ctx, v6232);
    let mut v6257: u64 = v6256 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v920, v6257);
    let mut v6259: u64 = v6232
        .wrapping_add(12095679036429122808 as u64);
    let mut v6260: u64 = v6259.wrapping_add(v6237);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6260);
    let mut v6262: u32 = v6251 ^ 744999766u32;
    let mut v6263: u64 = v6262 as u64;
    let mut v6264: u64 = v6254.wrapping_add(v6263);
    let mut v6265: u64 = v6264.wrapping_sub(v6253);
    let mut v6266: u64 = v6265 << 2 as u64;
    let mut v6267: u32 = v6255 as u32;
    let mut v6268: u32 = (v6267 as u64 >> 16 as u64)
        as u32;
    let mut v6269: u32 = v6268 & 255u32;
    let mut v6270: u32 = v6269 ^ 241u32;
    let mut v6271: u32 = v6270 << 1 as u64;
    let mut v6272: u32 = v6271 & 404u32;
    let mut v6273: u32 = v6270.wrapping_add(1659707850u32);
    let mut v6274: u32 = v6273.wrapping_sub(v6272);
    let mut v6275: u32 = v6274 ^ 544809434u32;
    let mut v6276: u32 = v6275 << 1 as u64;
    let mut v6277: u32 = v6276 & 17329614u32;
    let mut v6278: u32 = v6275.wrapping_add(11351783u32);
    let mut v6279: u32 = v6278.wrapping_sub(v6277);
    let mut v6280: u64 = v6263 << 1 as u64;
    let mut v6281: u64 = v6280 & (970979870 as u64);
    let mut v6282: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6208 as u64
    } else {
        (v6208 as u64)
            << (24 as u64 & 31 as u64)
            | v6208 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6283: u64 = v6263
        ^ (463889454978826992 as u64);
    let mut v6284: u64 = v6283.wrapping_sub(v6281);
    let mut v6285: u32 = v6137 ^ v6121;
    let mut v6286: u32 = v6285 ^ v6139;
    let mut v6287: u32 = v6286 ^ v6126;
    let mut v6288: u32 = v6287 ^ v6131;
    let mut v6289: u32 = v6288 ^ v6282;
    let mut v6290: u32 = v6289 & 255u32;
    let mut v6291: u32 = v6290 ^ 136u32;
    let mut v6292: u32 = (v6289 as u64 >> 8 as u64)
        as u32;
    let mut v6293: u32 = v6292 & 255u32;
    let mut v6294: u64 = v6293 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1281, v6294);
    let mut v6296: u32 = v6289 << 1 as u64;
    let mut v6297: u32 = v6296 & 236u32;
    let mut v6298: u64 = temari_payload_read_sized::<4>(ctx, v6260);
    let mut v6299: u32 = v6298 as u32;
    let mut v6300: u64 = v6260
        .wrapping_add(18270733633824407388 as u64);
    let mut v6301: u64 = v6300.wrapping_add(v6266);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6301);
    let mut v6303: u32 = v6279 ^ 1111045862u32;
    let mut v6304: u64 = v6303 as u64;
    let mut v6305: u64 = v6284.wrapping_add(v6304);
    let mut v6306: u64 = v6305 << 2 as u64;
    let mut v6307: u64 = v6304 << 1 as u64;
    let mut v6308: u64 = v6307 & (4261179246 as u64);
    let mut v6309: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v6310: u32 = v6309 as u32;
    let mut v6311: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6310 as u64
    } else {
        (v6310 as u64)
            << (16 as u64 & 31 as u64)
            | v6310 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6312: u64 = v6304
        ^ (1531646227521849416 as u64);
    let mut v6313: u64 = v6312.wrapping_sub(v6308);
    let mut v6314: u64 = temari_payload_read_sized::<4>(ctx, v6301);
    let mut v6315: u32 = v6314 as u32;
    let mut v6316: u64 = v6301
        .wrapping_add(16591186253794243648 as u64);
    let mut v6317: u64 = v6316.wrapping_add(v6306);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6317);
    let mut v6319: u64 = temari_payload_read_sized::<4>(ctx, (*s).v871);
    let mut v6320: u32 = v6319 as u32;
    let mut v6321: u32 = v6311 ^ v6320;
    let mut v6322: u32 = (v6321 as u64 >> 8 as u64)
        as u32;
    let mut v6323: u32 = v6322 & 255u32;
    let mut v6324: u32 = v6323 ^ 114u32;
    let mut v6325: u32 = v6324 << 1 as u64;
    let mut v6326: u32 = v6325 & 122u32;
    let mut v6327: u32 = v6324.wrapping_add(2042292029u32);
    let mut v6328: u32 = v6327.wrapping_sub(v6326);
    let mut v6329: u32 = v6328 ^ 699983805u32;
    let mut v6330: u32 = v6329 << 1 as u64;
    let mut v6331: u32 = v6330 & 536873990u32;
    let mut v6332: u32 = v6329.wrapping_add(877463043u32);
    let mut v6333: u32 = v6332.wrapping_sub(v6331);
    let mut v6334: u64 = temari_payload_read_sized::<4>(ctx, (*s).v969);
    let mut v6335: u32 = v6334 as u32;
    let mut v6336: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6335 as u64
    } else {
        (v6335 as u64)
            << (24 as u64 & 31 as u64)
            | v6335 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6337: u32 = v6321 & 255u32;
    let mut v6338: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549936 as u64);
    let mut v6339: u64 = temari_payload_read_sized::<4>(ctx, v6338);
    let mut v6340: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1929);
    let mut v6341: u64 = v6340 ^ v6339;
    let mut v6342: u32 = v6341 as u32;
    let mut v6343: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1807);
    let mut v6344: u32 = v6343 as u32;
    let mut v6345: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6344 as u64
    } else {
        (v6344 as u64)
            << (8 as u64 & 31 as u64)
            | v6344 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6346: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6315 as u64
    } else {
        (v6315 as u64)
            << (16 as u64 & 31 as u64)
            | v6315 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6347: u64 = temari_payload_read_sized::<4>(ctx, v6317);
    let mut v6348: u32 = v6347 as u32;
    let mut v6349: u32 = v6336 ^ v6346;
    let mut v6350: u32 = v6349 ^ v6342;
    let mut v6351: u32 = v6350 ^ v6345;
    let mut v6352: u32 = v6351 ^ v6348;
    let mut v6353: u64 = v6352 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v2129, v6353);
    let mut v6355: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6299 as u64
    } else {
        (v6299 as u64)
            << (24 as u64 & 31 as u64)
            | v6299 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6356: u64 = temari_payload_read_sized::<4>(ctx, (*s).v925);
    let mut v6357: u32 = v6356 as u32;
    let mut v6358: u32 = v6355 ^ v6357;
    let mut v6359: u64 = v6358 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v871, v6359);
    let mut v6361: u32 = v6333 ^ 1682900499u32;
    let mut v6362: u64 = v6361 as u64;
    let mut v6363: u64 = v6313.wrapping_add(v6362);
    let mut v6364: u64 = v6363 << 2 as u64;
    let mut v6365: u64 = v6362 << 1 as u64;
    let mut v6366: u64 = v6365 & (2136699822 as u64);
    let mut v6367: u64 = v6362
        ^ (3458941398832793128 as u64);
    let mut v6368: u64 = v6317
        .wrapping_add(12320159163622153952 as u64);
    let mut v6369: u64 = v6368.wrapping_add(v6364);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6369);
    let mut v6371: u32 = (v6289 as u64 >> 24 as u64)
        as u32;
    let mut v6372: u32 = v6371 ^ 29u32;
    let mut v6373: u64 = v6372 as u64;
    let mut v6374: u64 = v6367.wrapping_add(v6373);
    let mut v6375: u64 = v6374.wrapping_sub(v6366);
    let mut v6376: u64 = v6375 << 2 as u64;
    let mut v6377: u64 = v6373
        ^ (1173223524704915584 as u64);
    let mut v6378: u32 = v6372 << 1 as u64;
    let mut v6379: u32 = v6378 & 254u32;
    let mut v6380: u64 = v6379 as u64;
    let mut v6381: u64 = v6377.wrapping_sub(v6380);
    let mut v6382: u64 = temari_payload_read_sized::<4>(ctx, v6369);
    let mut v6383: u32 = v6382 as u32;
    let mut v6384: u64 = v6369
        .wrapping_add(4610978478378379104 as u64);
    let mut v6385: u64 = v6384.wrapping_add(v6376);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6385);
    let mut v6387: u32 = (v6352 as u64 >> 16 as u64)
        as u32;
    let mut v6388: u32 = v6387 & 255u32;
    let mut v6389: u32 = v6388 ^ 196u32;
    let mut v6390: u32 = v6389 << 1 as u64;
    let mut v6391: u32 = v6390 & 492u32;
    let mut v6392: u32 = v6389.wrapping_add(280859126u32);
    let mut v6393: u32 = v6392.wrapping_sub(v6391);
    let mut v6394: u32 = v6393 ^ 1084831995u32;
    let mut v6395: u32 = v6394 << 1 as u64;
    let mut v6396: u32 = v6395 & 2149677768u32;
    let mut v6397: u32 = v6394.wrapping_add(1195031908u32);
    let mut v6398: u32 = v6397.wrapping_sub(v6396);
    let mut v6399: u32 = v6337 ^ 175u32;
    let mut v6400: u32 = v6399 << 1 as u64;
    let mut v6401: u32 = v6400 & 442u32;
    let mut v6402: u32 = v6399.wrapping_add(1397211869u32);
    let mut v6403: u32 = v6402.wrapping_sub(v6401);
    let mut v6404: u32 = v6403 ^ 40288981u32;
    let mut v6405: u32 = v6404 << 1 as u64;
    let mut v6406: u32 = v6405 & 37750342u32;
    let mut v6407: u32 = v6404.wrapping_add(90847011u32);
    let mut v6408: u32 = v6407.wrapping_sub(v6406);
    let mut v6409: u32 = v6398 ^ 388895764u32;
    let mut v6410: u64 = v6409 as u64;
    let mut v6411: u64 = v6381.wrapping_add(v6410);
    let mut v6412: u64 = v6411 << 2 as u64;
    let mut v6413: u64 = v6410 << 1 as u64;
    let mut v6414: u64 = v6413 & (2468716534 as u64);
    let mut v6415: u64 = v6410
        ^ (2684185184582840324 as u64);
    let mut v6416: u64 = temari_payload_read_sized::<4>(ctx, v6385);
    let mut v6417: u32 = v6416 as u32;
    let mut v6418: u64 = v6385
        .wrapping_add(13753849974889889280 as u64);
    let mut v6419: u64 = v6418.wrapping_add(v6412);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6419);
    let mut v6421: u32 = v6408 ^ 1414215473u32;
    let mut v6422: u64 = v6421 as u64;
    let mut v6423: u64 = v6415.wrapping_add(v6422);
    let mut v6424: u64 = v6423.wrapping_sub(v6414);
    let mut v6425: u64 = v6424 << 2 as u64;
    let mut v6426: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6383 as u64
    } else {
        (v6383 as u64)
            << (24 as u64 & 31 as u64)
            | v6383 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6427: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549888 as u64);
    let mut v6428: u64 = temari_payload_read_sized::<8>(ctx, v6427);
    let mut v6429: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1896);
    let mut v6430: u64 = v6429 ^ v6428;
    let mut v6431: u32 = v6430 as u32;
    let mut v6432: u32 = v6426 ^ v6431;
    let mut v6433: u64 = temari_payload_read_sized::<4>(ctx, v6419);
    let mut v6434: u32 = v6433 as u32;
    let mut v6435: u32 = v6432 ^ v6434;
    let mut v6436: u64 = v6435 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v920, v6436);
    let mut v6438: u32 = (v6321 as u64 >> 16 as u64)
        as u32;
    let mut v6439: u32 = v6438 & 255u32;
    let mut v6440: u32 = v6439 ^ 66u32;
    let mut v6441: u32 = v6440 << 1 as u64;
    let mut v6442: u32 = v6441 & 498u32;
    let mut v6443: u32 = v6440.wrapping_add(1001436409u32);
    let mut v6444: u32 = v6443.wrapping_sub(v6442);
    let mut v6445: u32 = v6444 ^ 397541365u32;
    let mut v6446: u32 = v6445 << 1 as u64;
    let mut v6447: u32 = v6446 & 37482u32;
    let mut v6448: u32 = v6445.wrapping_add(1383262517u32);
    let mut v6449: u32 = v6448.wrapping_sub(v6447);
    let mut v6450: u64 = v6422
        ^ (1224979186830042145 as u64);
    let mut v6451: u32 = v6421 << 1 as u64;
    let mut v6452: u32 = v6451 & 1870608316u32;
    let mut v6453: u64 = v6452 as u64;
    let mut v6454: u64 = v6419
        .wrapping_add(7710003335378190320 as u64);
    let mut v6455: u64 = v6454.wrapping_add(v6425);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6455);
    let mut v6457: u32 = v6449 ^ 2121507543u32;
    let mut v6458: u64 = v6457 as u64;
    let mut v6459: u64 = v6450.wrapping_add(v6458);
    let mut v6460: u64 = v6459.wrapping_sub(v6453);
    let mut v6461: u64 = v6460 << 2 as u64;
    let mut v6462: u64 = v6458 << 1 as u64;
    let mut v6463: u64 = v6462 & (2061498108 as u64);
    let mut v6464: u64 = v6458
        ^ (1180893665649755265 as u64);
    let mut v6465: u64 = v6464.wrapping_sub(v6463);
    let mut v6466: u64 = temari_payload_read_sized::<4>(ctx, v6455);
    let mut v6467: u32 = v6466 as u32;
    let mut v6468: u64 = v6461
        .wrapping_add(13546827326389383036 as u64);
    let mut v6469: u64 = v6468.wrapping_add(v6455);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6469);
    let mut v6471: u64 = v6465 << 2 as u64;
    let mut v6472: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549952 as u64);
    let mut v6473: u64 = temari_payload_read_sized::<8>(ctx, v6472);
    let mut v6474: u64 = temari_payload_read_sized::<4>(ctx, (*s).v862);
    let mut v6475: u64 = v6474 ^ v6473;
    let mut v6476: u64 = temari_payload_read_sized::<4>(ctx, v6469);
    let mut v6477: u64 = v6475 ^ v6476;
    let mut v6478: u64 = v6477 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v969, v6478);
    let mut v6480: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1281);
    let mut v6481: u32 = v6480 as u32;
    let mut v6482: u32 = v6481 ^ 249u32;
    let mut v6483: u32 = v6482 << 1 as u64;
    let mut v6484: u32 = v6483 & 214u32;
    let mut v6485: u32 = v6482.wrapping_add(593536875u32);
    let mut v6486: u32 = v6485.wrapping_sub(v6484);
    let mut v6487: u32 = v6486 ^ 2204157803u32;
    let mut v6488: u32 = v6487 << 1 as u64;
    let mut v6489: u32 = v6488 & 50084u32;
    let mut v6490: u32 = v6487.wrapping_add(28598738u32);
    let mut v6491: u32 = v6490.wrapping_sub(v6489);
    let mut v6492: u64 = v6471
        .wrapping_add(13723169411110530556 as u64);
    let mut v6493: u64 = v6492.wrapping_add(v6469);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6493);
    let mut v6495: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549632 as u64);
    let mut v6496: u64 = temari_payload_read_sized::<4>(ctx, v6495);
    let mut v6497: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1539);
    let mut v6498: u64 = v6497 ^ v6496;
    let mut v6499: u32 = (v6289 as u64 >> 14 as u64)
        as u32;
    let mut v6500: u32 = v6499 & 1020u32;
    let mut v6501: u32 = v6500 ^ 132u32;
    let mut v6502: u64 = v6501 as u64;
    let mut v6503: u64 = v6493.wrapping_add(v6502);
    let mut v6504: u64 = temari_payload_read_sized::<4>(ctx, v6503);
    let mut v6505: u64 = v6498 ^ v6504;
    let mut v6506: u64 = v6505 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2161, v6506);
    let mut v6508: u64 = temari_payload_read_sized::<4>(ctx, (*s).v871);
    let mut v6509: u32 = v6508 as u32;
    let mut v6510: u32 = (v6509 as u64 >> 16 as u64)
        as u32;
    let mut v6511: u32 = v6510 & 255u32;
    let mut v6512: u32 = v6511 ^ 144u32;
    let mut v6513: u32 = (v6509 as u64 >> 15 as u64)
        as u32;
    let mut v6514: u32 = v6513 & 14u32;
    let mut v6515: u32 = v6512.wrapping_sub(v6514);
    let mut v6516: u32 = v6515.wrapping_add(1088007u32);
    let mut v6517: u32 = v6516 ^ 39559u32;
    let mut v6518: u32 = v6517 << 1 as u64;
    let mut v6519: u32 = v6518 & 2098052u32;
    let mut v6520: u32 = v6517.wrapping_add(219656642u32);
    let mut v6521: u32 = v6520.wrapping_sub(v6519);
    let mut v6522: u32 = v6491 ^ 2712928736u32;
    let mut v6523: u64 = v6522 as u64;
    let mut v6524: u64 = v6523 << 2 as u64;
    let mut v6525: u64 = v6524.wrapping_add(v6493);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6525);
    let mut v6527: u64 = temari_payload_read_sized::<4>(ctx, v6525);
    let mut v6528: u64 = v6527 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1807, v6528);
    let mut v6530: u64 = v6523 << 1 as u64;
    let mut v6531: u64 = v6530 & (8010813422 as u64);
    let mut v6532: u64 = v6523
        ^ (291052423357814792 as u64);
    let mut v6533: u32 = v6521 ^ 218608026u32;
    let mut v6534: u64 = v6533 as u64;
    let mut v6535: u64 = v6532.wrapping_add(v6523);
    let mut v6536: u64 = v6535.wrapping_sub(v6531);
    let mut v6537: u64 = v6536.wrapping_add(v6534);
    let mut v6538: u64 = v6537 << 2 as u64;
    let mut v6539: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2129);
    let mut v6540: u32 = v6539 as u32;
    let mut v6541: u32 = v6540 & 255u32;
    let mut v6542: u32 = v6541 ^ 115u32;
    let mut v6543: u32 = v6542 << 1 as u64;
    let mut v6544: u32 = v6543 & 132u32;
    let mut v6545: u32 = v6542.wrapping_add(487169090u32);
    let mut v6546: u32 = v6545.wrapping_sub(v6544);
    let mut v6547: u32 = v6546 ^ 260873287u32;
    let mut v6548: u32 = v6547 << 1 as u64;
    let mut v6549: u32 = v6548 & 17304546u32;
    let mut v6550: u32 = v6547.wrapping_add(78949873u32);
    let mut v6551: u32 = v6550.wrapping_sub(v6549);
    let mut v6552: u64 = v6534 << 1 as u64;
    let mut v6553: u64 = v6552 & (4259123070 as u64);
    let mut v6554: u64 = v6534
        ^ (79587608028608576 as u64);
    let mut v6555: u64 = v6554.wrapping_sub(v6553);
    let mut v6556: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6417 as u64
    } else {
        (v6417 as u64)
            << (8 as u64 & 31 as u64)
            | v6417 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6557: u64 = v6493
        .wrapping_add(17282534380278292448 as u64);
    let mut v6558: u64 = v6557.wrapping_add(v6538);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6558);
    let mut v6560: u32 = v6551 ^ 372354529u32;
    let mut v6561: u64 = v6560 as u64;
    let mut v6562: u64 = v6555.wrapping_add(v6561);
    let mut v6563: u64 = v6562 << 2 as u64;
    let mut v6564: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6467 as u64
    } else {
        (v6467 as u64)
            << (16 as u64 & 31 as u64)
            | v6467 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6565: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549584 as u64);
    let mut v6566: u64 = temari_payload_read_sized::<4>(ctx, v6565);
    let mut v6567: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1890);
    let mut v6568: u64 = v6567 ^ v6566;
    let mut v6569: u32 = v6568 as u32;
    let mut v6570: u64 = temari_payload_read_sized::<4>(ctx, v6558);
    let mut v6571: u32 = v6570 as u32;
    let mut v6572: u32 = (v6509 as u64 >> 8 as u64)
        as u32;
    let mut v6573: u32 = v6572 & 255u32;
    let mut v6574: u32 = v6573 ^ 103u32;
    let mut v6575: u32 = v6574 << 1 as u64;
    let mut v6576: u32 = v6575 & 354u32;
    let mut v6577: u32 = v6574.wrapping_add(254459313u32);
    let mut v6578: u32 = v6577.wrapping_sub(v6576);
    let mut v6579: u32 = v6578 ^ 2812329243u32;
    let mut v6580: u32 = v6579 << 1 as u64;
    let mut v6581: u32 = v6580 & 1343490106u32;
    let mut v6582: u32 = v6579.wrapping_add(2860487709u32);
    let mut v6583: u32 = v6582.wrapping_sub(v6581);
    let mut v6584: u64 = v6561
        ^ (624921042387211665 as u64);
    let mut v6585: u32 = v6560 << 1 as u64;
    let mut v6586: u32 = v6585 & 1873794268u32;
    let mut v6587: u64 = v6586 as u64;
    let mut v6588: u64 = v6558
        .wrapping_add(18128393641595117312 as u64);
    let mut v6589: u64 = v6588.wrapping_add(v6563);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6589);
    let mut v6591: u32 = v6583 ^ 49648733u32;
    let mut v6592: u64 = v6591 as u64;
    let mut v6593: u64 = v6584.wrapping_add(v6592);
    let mut v6594: u64 = v6593.wrapping_sub(v6587);
    let mut v6595: u64 = v6594 << 2 as u64;
    let mut v6596: u64 = v6592 << 1 as u64;
    let mut v6597: u64 = v6596 & (1878642482 as u64);
    let mut v6598: u64 = v6592
        ^ (2378184287049685094 as u64);
    let mut v6599: u32 = (v6540 as u64 >> 24 as u64)
        as u32;
    let mut v6600: u64 = temari_payload_read_sized::<4>(ctx, v6589);
    let mut v6601: u32 = v6600 as u32;
    let mut v6602: u64 = v6589
        .wrapping_add(15947059904160704956 as u64);
    let mut v6603: u64 = v6602.wrapping_add(v6595);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6603);
    let mut v6605: u32 = v6599 ^ 55u32;
    let mut v6606: u64 = v6605 as u64;
    let mut v6607: u64 = v6598.wrapping_add(v6606);
    let mut v6608: u64 = v6607.wrapping_sub(v6597);
    let mut v6609: u64 = v6608 << 2 as u64;
    let mut v6610: u64 = v6606
        ^ (3461614483150209033 as u64);
    let mut v6611: u32 = v6605 << 1 as u64;
    let mut v6612: u32 = v6611 & 492u32;
    let mut v6613: u64 = v6612 as u64;
    let mut v6614: u32 = (v6321 as u64 >> 24 as u64)
        as u32;
    let mut v6615: u64 = temari_payload_read_sized::<4>(ctx, v6603);
    let mut v6616: u32 = v6615 as u32;
    let mut v6617: u64 = v6609
        .wrapping_add(8934006925510811240 as u64);
    let mut v6618: u64 = v6617.wrapping_add(v6603);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6618);
    let mut v6620: u32 = v6614 ^ 92u32;
    let mut v6621: u64 = v6620 as u64;
    let mut v6622: u64 = v6610.wrapping_add(v6621);
    let mut v6623: u64 = v6622.wrapping_sub(v6613);
    let mut v6624: u64 = v6623 << 2 as u64;
    let mut v6625: u64 = v6621
        ^ (40673212568440836 as u64);
    let mut v6626: u32 = v6620 << 1 as u64;
    let mut v6627: u32 = v6626 & 502u32;
    let mut v6628: u64 = v6627 as u64;
    let mut v6629: u64 = v6625.wrapping_sub(v6628);
    let mut v6630: u64 = temari_payload_read_sized::<4>(ctx, v6618);
    let mut v6631: u64 = v6630 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2070, v6631);
    let mut v6633: u64 = v6624
        .wrapping_add(4600286141108715484 as u64);
    let mut v6634: u64 = v6633.wrapping_add(v6618);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6634);
    let mut v6636: u32 = v6291.wrapping_sub(v6297);
    let mut v6637: u32 = v6636.wrapping_add(138634358u32);
    let mut v6638: u32 = v6637 ^ 54748942u32;
    let mut v6639: u32 = v6638 << 1 as u64;
    let mut v6640: u32 = v6639 & 268435696u32;
    let mut v6641: u32 = v6638.wrapping_add(1011810424u32);
    let mut v6642: u32 = v6641.wrapping_sub(v6640);
    let mut v6643: u32 = (v6509 as u64 >> 24 as u64)
        as u32;
    let mut v6644: u32 = v6643 ^ 30u32;
    let mut v6645: u64 = v6644 as u64;
    let mut v6646: u64 = v6629.wrapping_add(v6645);
    let mut v6647: u64 = v6646 << 2 as u64;
    let mut v6648: u64 = v6645
        ^ (297299184095103024 as u64);
    let mut v6649: u32 = v6644 << 1 as u64;
    let mut v6650: u32 = v6649 & 414u32;
    let mut v6651: u64 = v6650 as u64;
    let mut v6652: u32 = v6509 & 255u32;
    let mut v6653: u32 = v6652 ^ 48u32;
    let mut v6654: u32 = v6509 << 1 as u64;
    let mut v6655: u32 = v6654 & 414u32;
    let mut v6656: u64 = temari_payload_read_sized::<4>(ctx, v6634);
    let mut v6657: u32 = v6656 as u32;
    let mut v6658: u64 = v6647
        .wrapping_add(18284051223435788272 as u64);
    let mut v6659: u64 = v6658.wrapping_add(v6634);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6659);
    let mut v6661: u32 = v6642 ^ 927925240u32;
    let mut v6662: u64 = v6661 as u64;
    let mut v6663: u64 = v6648.wrapping_add(v6662);
    let mut v6664: u64 = v6663.wrapping_sub(v6651);
    let mut v6665: u64 = v6664 << 2 as u64;
    let mut v6666: u64 = v6662 << 1 as u64;
    let mut v6667: u64 = v6666 & (3221157598 as u64);
    let mut v6668: u64 = v6662
        ^ (2161808240642393232 as u64);
    let mut v6669: u64 = v6668.wrapping_sub(v6667);
    let mut v6670: u64 = temari_payload_read_sized::<4>(ctx, v6659);
    let mut v6671: u32 = v6670 as u32;
    let mut v6672: u64 = v6665
        .wrapping_add(17257547337329139520 as u64);
    let mut v6673: u64 = v6672.wrapping_add(v6659);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6673);
    let mut v6675: u32 = v6653.wrapping_sub(v6655);
    let mut v6676: u32 = v6675.wrapping_add(61639631u32);
    let mut v6677: u32 = v6676 ^ 31499077u32;
    let mut v6678: u32 = v6677 << 1 as u64;
    let mut v6679: u32 = v6678 & 8930530u32;
    let mut v6680: u32 = v6677.wrapping_add(542384753u32);
    let mut v6681: u32 = v6680.wrapping_sub(v6679);
    let mut v6682: u32 = v6681 ^ 572000881u32;
    let mut v6683: u64 = v6682 as u64;
    let mut v6684: u64 = v6669.wrapping_add(v6683);
    let mut v6685: u64 = v6684 << 2 as u64;
    let mut v6686: u64 = v6683 << 1 as u64;
    let mut v6687: u64 = v6686 & (4225625522 as u64);
    let mut v6688: u64 = v6683
        ^ (75296802572667174 as u64);
    let mut v6689: u64 = v6688.wrapping_sub(v6687);
    let mut v6690: u32 = (v6540 as u64 >> 8 as u64)
        as u32;
    let mut v6691: u32 = v6690 & 255u32;
    let mut v6692: u64 = temari_payload_read_sized::<4>(ctx, v6673);
    let mut v6693: u32 = v6692 as u32;
    let mut v6694: u64 = v6685
        .wrapping_add(9799511111139978688 as u64);
    let mut v6695: u64 = v6694.wrapping_add(v6673);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6695);
    let mut v6697: u32 = v6691 ^ 186u32;
    let mut v6698: u32 = v6697 << 1 as u64;
    let mut v6699: u32 = v6698 & 166u32;
    let mut v6700: u32 = v6697.wrapping_add(999776339u32);
    let mut v6701: u32 = v6700.wrapping_sub(v6699);
    let mut v6702: u32 = v6701 ^ 462636585u32;
    let mut v6703: u32 = v6702 << 1 as u64;
    let mut v6704: u32 = v6703 & 15984u32;
    let mut v6705: u32 = v6702.wrapping_add(1465032504u32);
    let mut v6706: u32 = v6705.wrapping_sub(v6704);
    let mut v6707: u32 = v6706 ^ 2002172220u32;
    let mut v6708: u64 = v6707 as u64;
    let mut v6709: u64 = v6689.wrapping_add(v6708);
    let mut v6710: u64 = v6709 << 2 as u64;
    let mut v6711: u64 = v6710
        .wrapping_add(18145556863418882920 as u64);
    let mut v6712: u64 = v6711.wrapping_add(v6695);
    let mut v6713: u64 = temari_payload_read_sized::<4>(ctx, v6695);
    let mut v6714: u64 = v6713 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v871, v6714);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6712);
    let mut v6717: u64 = temari_payload_read_sized::<4>(ctx, v6712);
    let mut v6718: u32 = v6717 as u32;
    let mut v6719: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6718 as u64
    } else {
        (v6718 as u64)
            << (24 as u64 & 31 as u64)
            | v6718 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6720: u32 = v6564 ^ v6556;
    let mut v6721: u32 = v6720 ^ v6569;
    let mut v6722: u32 = v6721 ^ v6571;
    let mut v6723: u32 = v6722 ^ v6719;
    let mut v6724: u64 = v6723 as u64;
    let mut v6725: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6601 as u64
    } else {
        (v6601 as u64)
            << (16 as u64 & 31 as u64)
            | v6601 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6726: u32 = (v6723 as u64 >> 8 as u64)
        as u32;
    let mut v6727: u32 = v6726 & 255u32;
    let mut v6728: u32 = v6723 & 255u32;
    let mut v6729: u64 = v6728 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v925, v6729);
    temari_payload_write_sized::<4>(ctx, (*s).v1281, v6724);
    let mut v6732: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2161);
    let mut v6733: u32 = v6732 as u32;
    let mut v6734: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6616 as u64
    } else {
        (v6616 as u64)
            << (24 as u64 & 31 as u64)
            | v6616 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6735: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6657 as u64
    } else {
        (v6657 as u64)
            << (8 as u64 & 31 as u64)
            | v6657 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6736: u32 = v6734 ^ v6725;
    let mut v6737: u32 = v6736 ^ v6735;
    let mut v6738: u32 = v6737 ^ v6733;
    let mut v6739: u64 = v6738 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v2090, v6739);
    let mut v6741: u32 = (v6738 as u64 >> 8 as u64)
        as u32;
    let mut v6742: u32 = v6741 & 255u32;
    let mut v6743: u64 = v6742 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2161, v6743);
    let mut v6745: u32 = v6738 & 255u32;
    let mut v6746: u64 = v6745 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2129, v6746);
    let mut v6748: u64 = temari_payload_read_sized::<8>(ctx, (*s).v973);
    let mut v6749: u64 = v6748 << 1 as u64;
    let mut v6750: u64 = (773425920 as u64)
        .wrapping_sub(v6749);
    let mut v6751: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1807);
    let mut v6752: u32 = v6751 as u32;
    let mut v6753: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v6752 as u64
    } else {
        (v6752 as u64)
            << (24 as u64 & 31 as u64)
            | v6752 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6754: u64 = v6750 & (924369436 as u64);
    let mut v6755: u64 = v6754.wrapping_add(v6748);
    let mut v6756: u64 = v6755 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2101, v6756);
    let mut v6758: u64 = temari_payload_read_sized::<4>(ctx, (*s).v969);
    let mut v6759: u32 = v6758 as u32;
    let mut v6760: u32 = v6753 ^ v6759;
    let mut v6761: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2070);
    let mut v6762: u32 = v6761 as u32;
    let mut v6763: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6762 as u64
    } else {
        (v6762 as u64)
            << (8 as u64 & 31 as u64)
            | v6762 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6764: u32 = v6760 ^ v6763;
    let mut v6765: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v6671 as u64
    } else {
        (v6671 as u64)
            << (8 as u64 & 31 as u64)
            | v6671 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6766: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v6767: u32 = v6766 as u32;
    let mut v6768: u64 = v6708
        ^ (99149562866844160 as u64);
    let mut v6769: u32 = v6707 << 1 as u64;
    let mut v6770: u32 = v6769 & 1801419774u32;
    let mut v6771: u64 = v6770 as u64;
    let mut v6772: u64 = v6768.wrapping_sub(v6771);
    let mut v6773: u64 = v6772 << 2 as u64;
    let mut v6774: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6693 as u64
    } else {
        (v6693 as u64)
            << (16 as u64 & 31 as u64)
            | v6693 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6775: u64 = v6773
        .wrapping_add(18050145822242174976 as u64);
    let mut v6776: u64 = v6775.wrapping_add(v6712);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v6776);
    let mut v6778: u32 = v6774 ^ v6765;
    let mut v6779: u32 = v6778 ^ v6767;
    let mut v6780: u64 = v6779 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v920, v6780);
    let mut v6782: u32 = (v6779 as u64 >> 16 as u64)
        as u32;
    let mut v6783: u32 = v6782 & 255u32;
    let mut v6784: u32 = v6783 ^ 119u32;
    let mut v6785: u32 = v6784 << 1 as u64;
    let mut v6786: u32 = v6785 & 250u32;
    let mut v6787: u32 = v6784.wrapping_add(1170189949u32);
    let mut v6788: u32 = v6787.wrapping_sub(v6786);
    let mut v6789: u32 = v6788 ^ 87494012u32;
    let mut v6790: u32 = v6789 << 1 as u64;
    let mut v6791: u32 = v6790 & 2165309938u32;
    let mut v6792: u32 = v6789.wrapping_add(1705842937u32);
    let mut v6793: u32 = v6792.wrapping_sub(v6791);
    let mut v6794: u32 = v6793 ^ 623229947u32;
    let mut v6795: u64 = v6794 as u64;
    (*s).v6796 = (*s)
        .v6
        .wrapping_add(18446744073709549176 as u64);
    let mut v6797: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6796);
    let mut v6798: u64 = v6795 << 2 as u64;
    let mut v6799: u64 = v6798.wrapping_add(v6797);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v6799);
    let mut v6801: u64 = temari_payload_read_sized::<4>(ctx, v6799);
    let mut v6802: u64 = v6795 << 1 as u64;
    let mut v6803: u64 = v6802 & (2533357118 as u64);
    let mut v6804: u64 = v6795
        ^ (2571556487620986080 as u64);
    let mut v6805: u32 = v6727 ^ 243u32;
    let mut v6806: u32 = v6805 << 1 as u64;
    let mut v6807: u32 = v6806 & 400u32;
    let mut v6808: u32 = v6805.wrapping_add(335657672u32);
    let mut v6809: u32 = v6808.wrapping_sub(v6807);
    let mut v6810: u32 = v6809 ^ 109146816u32;
    let mut v6811: u32 = v6810 << 1 as u64;
    let mut v6812: u32 = v6811 & 536908578u32;
    let mut v6813: u32 = v6810.wrapping_add(410545553u32);
    let mut v6814: u32 = v6813.wrapping_sub(v6812);
    let mut v6815: u32 = v6814 ^ 184067457u32;
    let mut v6816: u64 = v6815 as u64;
    let mut v6817: u64 = v6795.wrapping_add(v6816);
    let mut v6818: u64 = v6817.wrapping_add(v6804);
    let mut v6819: u64 = v6818.wrapping_sub(v6803);
    let mut v6820: u64 = v6819 << 2 as u64;
    let mut v6821: u64 = v6797
        .wrapping_add(8160518123225607296 as u64);
    let mut v6822: u64 = v6821.wrapping_add(v6820);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v6822);
    (*s).v6824 = (*s)
        .v6
        .wrapping_add(18446744073709550864 as u64);
    let mut v6825: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6824);
    let mut v6826: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1864);
    let mut v6827: u64 = temari_payload_read_sized::<4>(ctx, v6822);
    let mut v6828: u64 = v6827 ^ v6826;
    let mut v6829: u64 = v6801 & (4278190080 as u64);
    let mut v6830: u64 = v6816
        ^ (2594073523475488801 as u64);
    let mut v6831: u64 = v6816 << 1 as u64;
    let mut v6832: u64 = v6831 & (2952708028 as u64);
    let mut v6833: u64 = v6830.wrapping_sub(v6832);
    let mut v6834: u64 = v6801 << 32 as u64;
    let mut v6835: u64 = v6834 | v6829;
    let mut v6836: u64 = v6835 >> 24 as u64;
    let mut v6837: u64 = v6833 << 2 as u64;
    let mut v6838: u64 = v6837
        .wrapping_add(8070449979807596412 as u64);
    let mut v6839: u64 = v6838.wrapping_add(v6822);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v6839);
    let mut v6841: u32 = (v6723 as u64 >> 22 as u64)
        as u32;
    let mut v6842: u32 = v6841 & 1020u32;
    let mut v6843: u32 = v6842 ^ 404u32;
    let mut v6844: u64 = v6843 as u64;
    let mut v6845: u64 = v6839.wrapping_add(v6844);
    let mut v6846: u64 = temari_payload_read_sized::<4>(ctx, v6845);
    let mut v6847: u64 = temari_payload_read_sized::<4>(ctx, (*s).v871);
    let mut v6848: u32 = v6847 as u32;
    let mut v6849: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v6848 as u64
    } else {
        (v6848 as u64)
            << (16 as u64 & 31 as u64)
            | v6848 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v6850: u32 = v6764 ^ v6849;
    let mut v6851: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2090);
    let mut v6852: u32 = v6851 as u32;
    let mut v6853: u32 = (v6852 as u64 >> 16 as u64)
        as u32;
    let mut v6854: u32 = v6853 & 255u32;
    let mut v6855: u32 = v6854 ^ 203u32;
    let mut v6856: u32 = v6855 << 1 as u64;
    let mut v6857: u32 = v6856 & 352u32;
    let mut v6858: u32 = v6855.wrapping_add(3873450160u32);
    let mut v6859: u32 = v6858.wrapping_sub(v6857);
    let mut v6860: u32 = v6859 ^ 1706322032u32;
    let mut v6861: u32 = v6860 << 1 as u64;
    let mut v6862: u32 = v6861 & 67145010u32;
    let mut v6863: u32 = v6860.wrapping_add(1845745305u32);
    let mut v6864: u32 = v6863.wrapping_sub(v6862);
    let mut v6865: u32 = v6864 ^ 3981940379u32;
    let mut v6866: u64 = v6865 as u64;
    let mut v6867: u64 = v6866 << 2 as u64;
    let mut v6868: u64 = v6867.wrapping_add(v6839);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v6868);
    let mut v6870: u64 = temari_payload_read_sized::<4>(ctx, v6868);
    let mut v6871: u64 = v6870 & (4278190080 as u64);
    let mut v6872: u64 = v6866
        ^ (128071115015754240 as u64);
    let mut v6873: u64 = v6866 << 1 as u64;
    let mut v6874: u64 = v6873 & (922672126 as u64);
    let mut v6875: u64 = v6846 << 32 as u64;
    let mut v6876: u64 = v6846 & (4294901760 as u64);
    let mut v6877: u64 = v6875 | v6876;
    let mut v6878: u64 = v6877 >> 16 as u64;
    let mut v6879: u64 = v6870 << 32 as u64;
    let mut v6880: u64 = v6879 | v6871;
    let mut v6881: u64 = v6880 >> 24 as u64;
    let mut v6882: u32 = (v6738 as u64 >> 24 as u64)
        as u32;
    let mut v6883: u32 = v6882 ^ 64u32;
    let mut v6884: u64 = v6883 as u64;
    let mut v6885: u64 = v6866.wrapping_add(v6884);
    let mut v6886: u64 = v6885.wrapping_add(v6872);
    let mut v6887: u64 = v6886.wrapping_sub(v6874);
    let mut v6888: u64 = v6887 << 2 as u64;
    let mut v6889: u64 = v6884
        ^ (145257069557125124 as u64);
    let mut v6890: u32 = v6883 << 1 as u64;
    let mut v6891: u32 = v6890 & 502u32;
    let mut v6892: u64 = v6891 as u64;
    let mut v6893: u64 = v6889.wrapping_sub(v6892);
    let mut v6894: u64 = v6839
        .wrapping_add(17934459613646534656 as u64);
    let mut v6895: u64 = v6894.wrapping_add(v6888);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v6895);
    let mut v6897: u32 = (v6850 as u64 >> 8 as u64)
        as u32;
    let mut v6898: u32 = v6897 & 255u32;
    let mut v6899: u32 = v6898 ^ 152u32;
    let mut v6900: u32 = (v6850 as u64 >> 7 as u64)
        as u32;
    let mut v6901: u32 = v6900 & 196u32;
    let mut v6902: u32 = v6899.wrapping_sub(v6901);
    let mut v6903: u32 = v6902.wrapping_add(3736891746u32);
    let mut v6904: u32 = v6903 ^ 171733474u32;
    let mut v6905: u32 = v6904 << 1 as u64;
    let mut v6906: u32 = v6905 & 553651372u32;
    let mut v6907: u32 = v6904.wrapping_add(3015673430u32);
    let mut v6908: u32 = v6907.wrapping_sub(v6906);
    let mut v6909: u32 = v6908 ^ 1732216438u32;
    let mut v6910: u64 = v6909 as u64;
    let mut v6911: u64 = v6893.wrapping_add(v6910);
    let mut v6912: u64 = v6911 << 2 as u64;
    let mut v6913: u64 = temari_payload_read_sized::<4>(ctx, v6895);
    let mut v6914: u64 = v6912
        .wrapping_add(17865715795481051120 as u64);
    let mut v6915: u64 = v6914.wrapping_add(v6895);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v6915);
    let mut v6917: u64 = temari_payload_read_sized::<8>(ctx, (*s).v920);
    let mut v6918: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1856);
    let mut v6919: u64 = temari_payload_read_sized::<4>(ctx, v6915);
    let mut v6920: u64 = v6913 & (4294901760 as u64);
    let mut v6921: u32 = v6917 as u32;
    let mut v6922: u32 = v6921 & 255u32;
    let mut v6923: u32 = v6922 ^ 192u32;
    let mut v6924: u32 = v6921 << 1 as u64;
    let mut v6925: u32 = v6924 & 66u32;
    let mut v6926: u32 = v6923.wrapping_sub(v6925);
    let mut v6927: u32 = v6926.wrapping_add(3316257u32);
    let mut v6928: u32 = v6927 ^ 1289829u32;
    let mut v6929: u32 = v6928 << 1 as u64;
    let mut v6930: u32 = v6929 & 26106u32;
    let mut v6931: u32 = v6928.wrapping_add(558265085u32);
    let mut v6932: u32 = v6931.wrapping_sub(v6930);
    let mut v6933: u64 = v6910
        ^ (577832943218805008 as u64);
    let mut v6934: u64 = v6910 << 1 as u64;
    let mut v6935: u64 = v6934 & (3487133150 as u64);
    let mut v6936: u64 = v6933.wrapping_sub(v6935);
    let mut v6937: u64 = v6913 << 32 as u64;
    let mut v6938: u64 = v6937 | v6920;
    let mut v6939: u64 = v6938 >> 16 as u64;
    let mut v6940: u32 = v6932 ^ 560416503u32;
    let mut v6941: u64 = v6940 as u64;
    let mut v6942: u64 = v6936.wrapping_add(v6941);
    let mut v6943: u64 = v6942 << 2 as u64;
    let mut v6944: u64 = v6943
        .wrapping_add(16135412300834331584 as u64);
    let mut v6945: u64 = v6944.wrapping_add(v6915);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v6945);
    let mut v6947: u64 = temari_payload_read_sized::<4>(ctx, v6945);
    let mut v6948: u64 = v6941 << 1 as u64;
    let mut v6949: u64 = v6948 & (3713519534 as u64);
    let mut v6950: u64 = v6941
        ^ (295148834316884008 as u64);
    let mut v6951: u32 = (v6850 as u64 >> 24 as u64)
        as u32;
    let mut v6952: u32 = v6951 ^ 106u32;
    let mut v6953: u64 = v6952 as u64;
    let mut v6954: u64 = v6950.wrapping_add(v6953);
    let mut v6955: u64 = v6954.wrapping_sub(v6949);
    let mut v6956: u64 = v6955 << 2 as u64;
    let mut v6957: u64 = v6945
        .wrapping_add(17266148736442015584 as u64);
    let mut v6958: u64 = v6957.wrapping_add(v6956);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v6958);
    let mut v6960: u64 = temari_payload_read_sized::<4>(ctx, v6958);
    let mut v6961: u64 = v6960 & (4294901760 as u64);
    let mut v6962: u64 = v6947 << 32 as u64;
    let mut v6963: u64 = v6947 & (4294967040 as u64);
    let mut v6964: u64 = v6962 | v6963;
    let mut v6965: u64 = v6964 >> 8 as u64;
    let mut v6966: u64 = v6828 ^ v6881;
    let mut v6967: u64 = v6966 ^ v6965;
    let mut v6968: u64 = v6960 << 32 as u64;
    let mut v6969: u64 = v6968 | v6961;
    let mut v6970: u64 = v6969 >> 16 as u64;
    let mut v6971: u64 = v6967 ^ v6970;
    let mut v6972: u64 = v6825 ^ v6971;
    let mut v6973: u64 = v6972 & (4294967295 as u64);
    let mut v6974: u64 = v6973 ^ (2441703162 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v973, v6974);
    let mut v6976: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2161);
    let mut v6977: u32 = v6976 as u32;
    let mut v6978: u32 = v6977 ^ 140u32;
    let mut v6979: u32 = v6978 << 1 as u64;
    let mut v6980: u32 = v6979 & 94u32;
    let mut v6981: u32 = v6978.wrapping_add(183087u32);
    let mut v6982: u32 = v6981.wrapping_sub(v6980);
    let mut v6983: u32 = v6982 ^ 50155u32;
    let mut v6984: u32 = v6983 << 1 as u64;
    let mut v6985: u32 = v6984 & 262956u32;
    let mut v6986: u32 = v6983.wrapping_add(54751638u32);
    let mut v6987: u32 = v6986.wrapping_sub(v6985);
    let mut v6988: u64 = v6953
        ^ (779703863472357488 as u64);
    let mut v6989: u32 = v6952 << 1 as u64;
    let mut v6990: u32 = v6989 & 286u32;
    let mut v6991: u64 = v6990 as u64;
    let mut v6992: u64 = v6988.wrapping_sub(v6991);
    let mut v6993: u32 = v6987 ^ 54622598u32;
    let mut v6994: u64 = v6993 as u64;
    let mut v6995: u64 = v6992.wrapping_add(v6994);
    let mut v6996: u64 = v6995 << 2 as u64;
    let mut v6997: u64 = v6994
        ^ (633652641808387 as u64);
    let mut v6998: u32 = v6993 << 1 as u64;
    let mut v6999: u32 = v6998 & 2126479352u32;
    let mut v7000: u64 = v6999 as u64;
    let mut v7001: u64 = v6997.wrapping_sub(v7000);
    let mut v7002: u64 = v6958
        .wrapping_add(15327928619820121664 as u64);
    let mut v7003: u64 = v7002.wrapping_add(v6996);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v7003);
    let mut v7005: u64 = v7001 << 2 as u64;
    let mut v7006: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1858);
    let mut v7007: u64 = temari_payload_read_sized::<4>(ctx, v7003);
    let mut v7008: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1281);
    let mut v7009: u64 = v7003
        .wrapping_add(18444209463142318068 as u64);
    let mut v7010: u64 = v7009.wrapping_add(v7005);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v7010);
    let mut v7012: u64 = temari_payload_read_sized::<8>(ctx, (*s).v925);
    let mut v7013: u64 = v7012 << 2 as u64;
    let mut v7014: u64 = v7013
        & (17179869180 as u64);
    let mut v7015: u64 = v7014 ^ (112 as u64);
    let mut v7016: u64 = v7010.wrapping_add(v7015);
    let mut v7017: u64 = temari_payload_read_sized::<4>(ctx, v7016);
    let mut v7018: u64 = v7017 & (4294967040 as u64);
    let mut v7019: u32 = v7008 as u32;
    let mut v7020: u32 = (v7019 as u64 >> 16 as u64)
        as u32;
    let mut v7021: u32 = v7020 & 255u32;
    let mut v7022: u32 = v7021 ^ 88u32;
    let mut v7023: u32 = v7022 << 1 as u64;
    let mut v7024: u32 = v7023 & 460u32;
    let mut v7025: u32 = v7022.wrapping_add(764360422u32);
    let mut v7026: u32 = v7025.wrapping_sub(v7024);
    let mut v7027: u32 = v7026 ^ 219100262u32;
    let mut v7028: u32 = v7027 << 1 as u64;
    let mut v7029: u32 = v7028 & 1090520856u32;
    let mut v7030: u32 = v7027.wrapping_add(1837353868u32);
    let mut v7031: u32 = v7030.wrapping_sub(v7029);
    let mut v7032: u64 = v7007 ^ v7006;
    let mut v7033: u64 = v7017 << 32 as u64;
    let mut v7034: u64 = v7033 | v7018;
    let mut v7035: u64 = v7034 >> 8 as u64;
    let mut v7036: u64 = v7032 ^ v7035;
    let mut v7037: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2129);
    let mut v7038: u32 = v7031 ^ 1292093892u32;
    let mut v7039: u64 = v7038 as u64;
    let mut v7040: u64 = v7001.wrapping_add(v7039);
    let mut v7041: u64 = v7040 << 2 as u64;
    let mut v7042: u64 = v7041.wrapping_add(v7009);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v7042);
    let mut v7044: u64 = temari_payload_read_sized::<4>(ctx, v7042);
    let mut v7045: u64 = v7044 & (4278190080 as u64);
    let mut v7046: u64 = v7039
        ^ (1370220874399618176 as u64);
    let mut v7047: u64 = v7039 << 1 as u64;
    let mut v7048: u64 = v7047 & (3140212478 as u64);
    let mut v7049: u32 = v7037 as u32;
    let mut v7050: u32 = v7049 ^ 74u32;
    let mut v7051: u32 = v7050 << 1 as u64;
    let mut v7052: u32 = v7051 & 366u32;
    let mut v7053: u32 = v7050.wrapping_add(2617765047u32);
    let mut v7054: u32 = v7053.wrapping_sub(v7052);
    let mut v7055: u32 = v7054 ^ 461857821u32;
    let mut v7056: u32 = v7055 << 1 as u64;
    let mut v7057: u32 = v7056 & 251729348u32;
    let mut v7058: u32 = v7055.wrapping_add(127183586u32);
    let mut v7059: u32 = v7058.wrapping_sub(v7057);
    let mut v7060: u64 = v7044 << 32 as u64;
    let mut v7061: u64 = v7060 | v7045;
    let mut v7062: u64 = v7061 >> 24 as u64;
    let mut v7063: u32 = v7059 ^ 2148803302u32;
    let mut v7064: u64 = v7063 as u64;
    let mut v7065: u64 = v7046.wrapping_add(v7039);
    let mut v7066: u64 = v7065.wrapping_add(v7064);
    let mut v7067: u64 = v7066.wrapping_sub(v7048);
    let mut v7068: u64 = v7067 << 2 as u64;
    let mut v7069: u64 = v7010
        .wrapping_add(12965860576111078912 as u64);
    let mut v7070: u64 = v7069.wrapping_add(v7068);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v7070);
    let mut v7072: u64 = temari_payload_read_sized::<4>(ctx, v7070);
    let mut v7073: u64 = v7072 & (4294967040 as u64);
    let mut v7074: u64 = v7072 << 32 as u64;
    let mut v7075: u64 = v7074 | v7073;
    let mut v7076: u64 = v7075 >> 8 as u64;
    let mut v7077: u64 = v6878 ^ v6836;
    let mut v7078: u64 = v7077 ^ v6918;
    let mut v7079: u64 = v7078 ^ v6919;
    let mut v7080: u64 = v7079 ^ v7076;
    let mut v7081: u64 = v6825 ^ v7080;
    let mut v7082: u64 = v7081 & (4294967295 as u64);
    let mut v7083: u64 = v7082 ^ (2441703162 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v969, v7083);
    let mut v7085: u64 = v7064 << 1 as u64;
    let mut v7086: u64 = v7085 & (8187079358 as u64);
    let mut v7087: u64 = v7064
        ^ (599066986449832608 as u64);
    let mut v7088: u32 = v6850 & 255u32;
    let mut v7089: u32 = v7088 ^ 90u32;
    let mut v7090: u32 = v7089 << 1 as u64;
    let mut v7091: u32 = v7090 & 192u32;
    let mut v7092: u32 = v7089.wrapping_add(3225293664u32);
    let mut v7093: u32 = v7092.wrapping_sub(v7091);
    let mut v7094: u32 = v7093 ^ 1538790u32;
    let mut v7095: u32 = v7094 << 1 as u64;
    let mut v7096: u32 = v7095 & 1075056u32;
    let mut v7097: u32 = v7094.wrapping_add(2514269112u32);
    let mut v7098: u32 = v7097.wrapping_sub(v7096);
    let mut v7099: u32 = v7098 ^ 1442175721u32;
    let mut v7100: u64 = v7099 as u64;
    let mut v7101: u64 = v7087.wrapping_add(v7100);
    let mut v7102: u64 = v7101.wrapping_sub(v7086);
    let mut v7103: u64 = v7102 << 2 as u64;
    let mut v7104: u64 = v7070
        .wrapping_add(16050476127910221184 as u64);
    let mut v7105: u64 = v7104.wrapping_add(v7103);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v7105);
    let mut v7107: u64 = temari_payload_read_sized::<8>(ctx, (*s).v920);
    let mut v7108: u64 = temari_payload_read_sized::<4>(ctx, v7105);
    let mut v7109: u64 = v7108 & (4294967040 as u64);
    let mut v7110: u32 = v7107 as u32;
    let mut v7111: u32 = (v7110 as u64 >> 8 as u64)
        as u32;
    let mut v7112: u32 = v7111 & 255u32;
    let mut v7113: u32 = v7112 ^ 92u32;
    let mut v7114: u32 = v7113 << 1 as u64;
    let mut v7115: u32 = v7114 & 384u32;
    let mut v7116: u32 = v7113.wrapping_add(4266790336u32);
    let mut v7117: u32 = v7116.wrapping_sub(v7115);
    let mut v7118: u32 = v7117 ^ 1707085201u32;
    let mut v7119: u32 = v7118 << 1 as u64;
    let mut v7120: u32 = v7119 & 889192806u32;
    let mut v7121: u32 = v7118.wrapping_add(3666440371u32);
    let mut v7122: u32 = v7121.wrapping_sub(v7120);
    let mut v7123: u64 = v7100
        ^ (56879940016144384 as u64);
    let mut v7124: u64 = v7100 << 1 as u64;
    let mut v7125: u64 = v7124 & (3908829182 as u64);
    let mut v7126: u64 = v7123.wrapping_sub(v7125);
    let mut v7127: u64 = v7108 << 32 as u64;
    let mut v7128: u64 = v7127 | v7109;
    let mut v7129: u64 = v7128 >> 8 as u64;
    let mut v7130: u32 = v7122 ^ 1092317335u32;
    let mut v7131: u64 = v7130 as u64;
    let mut v7132: u64 = v7126.wrapping_add(v7131);
    let mut v7133: u64 = v7132 << 2 as u64;
    let mut v7134: u64 = v7131
        ^ (725365841520313024 as u64);
    let mut v7135: u32 = v7130 << 1 as u64;
    let mut v7136: u32 = v7135 & 2012576382u32;
    let mut v7137: u64 = v7136 as u64;
    let mut v7138: u64 = v7105
        .wrapping_add(18219224313644974080 as u64);
    let mut v7139: u64 = v7138.wrapping_add(v7133);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v7139);
    let mut v7141: u32 = (v6850 as u64 >> 16 as u64)
        as u32;
    let mut v7142: u32 = v7141 & 255u32;
    let mut v7143: u32 = v7142 ^ 139u32;
    let mut v7144: u32 = v7143 << 1 as u64;
    let mut v7145: u32 = v7144 & 118u32;
    let mut v7146: u32 = v7143.wrapping_add(1653693755u32);
    let mut v7147: u32 = v7146.wrapping_sub(v7145);
    let mut v7148: u32 = v7147 ^ 582843890u32;
    let mut v7149: u32 = v7148 << 1 as u64;
    let mut v7150: u32 = v7149 & 1068894u32;
    let mut v7151: u32 = v7148.wrapping_add(144228271u32);
    let mut v7152: u32 = v7151.wrapping_sub(v7150);
    let mut v7153: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1867);
    let mut v7154: u64 = temari_payload_read_sized::<4>(ctx, v7139);
    let mut v7155: u64 = v7062 ^ v6939;
    let mut v7156: u64 = v7155 ^ v7153;
    let mut v7157: u64 = v7156 ^ v7129;
    let mut v7158: u64 = v7157 ^ v7154;
    let mut v7159: u32 = v7158 as u32;
    let mut v7160: u32 = v7152 ^ 1219796879u32;
    let mut v7161: u64 = v7160 as u64;
    let mut v7162: u64 = v7134.wrapping_add(v7161);
    let mut v7163: u64 = v7162.wrapping_sub(v7137);
    let mut v7164: u64 = v7163 << 2 as u64;
    let mut v7165: u64 = v7161 << 1 as u64;
    let mut v7166: u64 = v7165 & (3220946552 as u64);
    let mut v7167: u64 = v7161
        ^ (288247968874766531 as u64);
    let mut v7168: u64 = v7167.wrapping_sub(v7166);
    let mut v7169: u64 = temari_payload_read_sized::<8>(ctx, (*s).v920);
    let mut v7170: u64 = v7169 >> 24 as u64;
    let mut v7171: u64 = v7139
        .wrapping_add(15545280707628299520 as u64);
    let mut v7172: u64 = v7171.wrapping_add(v7164);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v7172);
    let mut v7174: u64 = v7170 & (255 as u64);
    let mut v7175: u64 = v7174 ^ (46 as u64);
    let mut v7176: u64 = v7168.wrapping_add(v7175);
    let mut v7177: u64 = v7176 << 2 as u64;
    let mut v7178: u64 = temari_payload_read_sized::<4>(ctx, v7172);
    let mut v7179: u64 = v7175 << 2 as u64;
    let mut v7180: u64 = v7177
        .wrapping_add(17293752198210485492 as u64);
    let mut v7181: u64 = v7180.wrapping_add(v7172);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v7181);
    let mut v7183: u64 = v7181.wrapping_sub(v7179);
    let mut v7184: u64 = temari_payload_read_sized::<4>(ctx, v7181);
    temari_payload_write_sized::<8>(ctx, (*s).v6796, v7183);
    let mut v7186: u32 = v7159 ^ 2064712008u32;
    let mut v7187: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549472 as u64);
    let mut v7188: u64 = temari_payload_read_sized::<4>(ctx, v7187);
    let mut v7189: u32 = v7188 as u32;
    let mut v7190: u32 = v7186 & v7189;
    let mut v7191: u32 = v7190 << 1 as u64;
    let mut v7192: u32 = v7191 & 945023910u32;
    let mut v7193: u32 = v7190.wrapping_sub(v7192);
    let mut v7194: u64 = v7184 & (4294901760 as u64);
    let mut v7195: u64 = v7178 << 32 as u64;
    let mut v7196: u64 = v7178 & (4278190080 as u64);
    let mut v7197: u64 = v7195 | v7196;
    let mut v7198: u64 = v7197 >> 24 as u64;
    let mut v7199: u64 = v7036 ^ v7198;
    let mut v7200: u64 = v7184 << 32 as u64;
    let mut v7201: u64 = v7200 | v7194;
    let mut v7202: u64 = v7201 >> 16 as u64;
    let mut v7203: u64 = v7199 ^ v7202;
    let mut v7204: u64 = v6825 ^ v7203;
    let mut v7205: u64 = v7204 & (4294967295 as u64);
    let mut v7206: u64 = v7205 ^ (2441703162 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1807, v7206);
    let mut v7208: u32 = v7186.wrapping_add(v7189);
    let mut v7209: u32 = v7208 ^ 3351412639u32;
    let mut v7210: u32 = v7208 << 1 as u64;
    let mut v7211: u32 = v7210 & 2407857982u32;
    let mut v7212: u32 = v7211.wrapping_add(v7209);
    let mut v7213: u32 = v7193 << 1 as u64;
    let mut v7214: u32 = v7213.wrapping_add(3092507558u32);
    let mut v7215: u32 = v7214 ^ 1202459736u32;
    let mut v7216: u32 = v7215.wrapping_add(2u32);
    let mut v7217: u32 = v7216 ^ 3686726399u32;
    let mut v7218: u32 = v7212.wrapping_add(v7217);
    let mut v7219: u32 = v7216 << 1 as u64;
    let mut v7220: u32 = v7219 & 3078485500u32;
    let mut v7221: u32 = v7218.wrapping_add(v7220);
    let mut v7222: u32 = v7221 << 1 as u64;
    let mut v7223: u32 = v7222.wrapping_add(3103591108u32);
    let mut v7224: u32 = v7223 & 3675911864u32;
    let mut v7225: u32 = v7221.wrapping_sub(v7224);
    let mut v7226: u64 = v7225 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v871, v7226);
    let mut v7228: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2101);
    let mut v7229: u32 = v7228 as u32;
    let mut v7230: u32 = 848897678u32.wrapping_sub(v7229);
    let mut v7231: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549576 as u64);
    let mut v7232: u64 = temari_payload_read_sized::<4>(ctx, v7231);
    let mut v7233: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2029);
    let mut v7234: u64 = v7233 ^ v7232;
    let mut v7235: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1010);
    let mut v7236: u32 = v7235 as u32;
    (*s).v7237 = v7234 ^ v7235;
    (*s).v7238 = (*s).v7237 as u32;
    let mut v7239: u32 = v7236 ^ 1910711856u32;
    let mut v7240: u32 = v7230 ^ 1845267761u32;
    let mut v7241: u32 = v7239.wrapping_add(v7240);
    let mut v7242: u32 = v7241 ^ 4261134151u32;
    let mut v7243: u32 = v7241 << 1 as u64;
    let mut v7244: u32 = v7243 & 4227301006u32;
    let mut v7245: u32 = v7244.wrapping_add(v7242);
    let mut v7246: u32 = v7245 << 1 as u64;
    let mut v7247: u32 = v7246.wrapping_add(3118615136u32);
    let mut v7248: u32 = v7247 & 4224879474u32;
    let mut v7249: u32 = v7245.wrapping_add(3671747305u32);
    (*s).v7250 = v7249.wrapping_sub(v7248);
    (*s).v7251 = temari_payload_read_sized::<4>(ctx, (*s).v1276);
    return 5 as u32;
}

