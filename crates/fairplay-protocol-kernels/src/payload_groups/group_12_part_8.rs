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
pub(crate) unsafe fn temari_payload_block_40cd43_chunk_8(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_40cd43_state,
) -> u32 {
    let mut v11690: u64 = (*s).v11689 as u64;
    let mut v11691: u64 = temari_payload_read_sized::<4>(ctx, (*s).v127);
    let mut v11692: u64 = v11691 & (31 as u64);
    let mut v11693: u64 = v11690 << v11692;
    let mut v11694: u64 = v11693
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2619, v11694);
    let mut v11696: u64 = temari_payload_read_sized::<8>(ctx, (*s).v101);
    let mut v11697: u32 = v11696 as u32;
    let mut v11698: u32 = (*s).v11679 & v11697;
    let mut v11699: u32 = v11698 << 1 as u64;
    let mut v11700: u32 = v11699 & 1552558132u32;
    let mut v11701: u32 = v11698.wrapping_add(776279066u32);
    let mut v11702: u32 = v11701.wrapping_sub(v11700);
    let mut v11703: u32 = v11702 ^ 776279066u32;
    let mut v11704: u64 = v11703 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v6138, v11704);
    let mut v11706: u64 = temari_payload_read_sized::<8>(ctx, (*s).v111);
    let mut v11707: u64 = v11706 & (31 as u64);
    let mut v11708: u64 = v11704 >> v11707;
    temari_payload_write_sized::<8>(ctx, (*s).v30, v11708);
    let mut v11710: u64 = temari_payload_read_sized::<4>(ctx, (*s).v63);
    let mut v11711: u32 = v11710 as u32;
    let mut v11712: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v11711 as u64
    } else {
        (v11711 as u64)
            << (8 as u64 & 31 as u64)
            | v11711 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11713: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        (*s).v11555 as u64
    } else {
        ((*s).v11555 as u64)
            << (24 as u64 & 31 as u64)
            | (*s).v11555 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11714: u64 = temari_payload_read_sized::<4>(ctx, (*s).v196);
    let mut v11715: u32 = v11714 as u32;
    let mut v11716: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        (*s).v11581 as u64
    } else {
        ((*s).v11581 as u64)
            << (16 as u64 & 31 as u64)
            | (*s).v11581 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v11717: u32 = v11716 ^ v11713;
    let mut v11718: u32 = v11717 ^ v11715;
    let mut v11719: u32 = v11718 ^ v11712;
    let mut v11720: u64 = v11719 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v3797, v11720);
    let mut v11722: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6822);
    let mut v11723: u32 = v11722 as u32;
    let mut v11724: u32 = v11723 << 1 as u64;
    let mut v11725: u32 = v11724 & 3769251858u32;
    let mut v11726: u32 = v11723.wrapping_sub(v11725);
    let mut v11727: u32 = v11726.wrapping_add(1884625929u32);
    let mut v11728: u64 = v11727 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6526, v11728);
    let mut v11730: u32 = v11727 ^ 1884625929u32;
    let mut v11731: u32 = v11730 | (*s).v11643;
    let mut v11732: u32 = v11731 << 1 as u64;
    let mut v11733: u32 = v11732 & 338557398u32;
    let mut v11734: u32 = v11731.wrapping_add(169278699u32);
    let mut v11735: u32 = v11734.wrapping_sub(v11733);
    let mut v11736: u64 = temari_payload_read_sized::<4>(ctx, (*s).v182);
    let mut v11737: u32 = v11736 as u32;
    let mut v11738: u32 = v11719 ^ (*s).v11389;
    let mut v11739: u32 = v11738 ^ 1907161909u32;
    let mut v11740: u64 = v11739 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v63, v11740);
    let mut v11742: u32 = v11735 ^ v11737;
    let mut v11743: u32 = v11742 ^ v11739;
    let mut v11744: u64 = v11743 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v196, v11744);
    let mut v11746: u32 = v11743 & 255u32;
    let mut v11747: u32 = (v11743 as u64 >> 8 as u64)
        as u32;
    let mut v11748: u32 = v11747 & 255u32;
    let mut v11749: u64 = v11748 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v3251, v11749);
    let mut v11751: u32 = (*s).v11444 & (*s).v11682;
    let mut v11752: u32 = (*s).v11444 & v11697;
    let mut v11753: u32 = v11752 << 1 as u64;
    let mut v11754: u32 = v11753 & 2433418822u32;
    let mut v11755: u32 = v11752.wrapping_add(1216709411u32);
    let mut v11756: u32 = v11755.wrapping_sub(v11754);
    let mut v11757: u32 = v11756 ^ 1216709411u32;
    let mut v11758: u64 = v11757 as u64;
    let mut v11759: u64 = v11758 >> (*s).v11508;
    temari_payload_write_sized::<8>(ctx, (*s).v182, v11759);
    let mut v11761: u32 = v11751 << 1 as u64;
    let mut v11762: u32 = v11761 & 634850132u32;
    let mut v11763: u32 = v11751.wrapping_add(317425066u32);
    let mut v11764: u32 = v11763.wrapping_sub(v11762);
    let mut v11765: u32 = v11764 ^ 317425066u32;
    let mut v11766: u64 = v11765 as u64;
    let mut v11767: u64 = v11766 << v11692;
    let mut v11768: u64 = v11767
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v32, v11768);
    let mut v11770: u64 = temari_payload_read_sized::<8>(ctx, (*s).v186);
    let mut v11771: u64 = temari_payload_read_sized::<8>(ctx, (*s).v198);
    let mut v11772: u64 = v11771.wrapping_add(v11770);
    let mut v11773: u32 = v11772 as u32;
    let mut v11774: u32 = v11773.wrapping_add(1725302311u32);
    let mut v11775: u64 = v11774 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v6822, v11775);
    let mut v11777: u64 = (*s).v11599
        ^ (1306078028943068160 as u64);
    let mut v11778: u64 = (*s).v11599 << 1 as u64;
    let mut v11779: u64 = v11778
        & (7378823166 as u64);
    let mut v11780: u64 = v11777.wrapping_sub(v11779);
    let mut v11781: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1165);
    let mut v11782: u64 = temari_payload_read_sized::<4>(ctx, (*s).v7273);
    let mut v11783: u32 = v11782 as u32;
    let mut v11784: u32 = (v11783 as u64 >> 16 as u64)
        as u32;
    let mut v11785: u32 = v11784 & 255u32;
    let mut v11786: u32 = v11785 ^ 164u32;
    let mut v11787: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1594);
    let mut v11788: u32 = v11787 as u32;
    let mut v11789: u32 = (v11788 as u64 >> 15 as u64)
        as u32;
    let mut v11790: u32 = v11789 & 148u32;
    let mut v11791: u32 = v11786.wrapping_sub(v11790);
    let mut v11792: u32 = v11791.wrapping_add(1346402890u32);
    let mut v11793: u32 = v11792 ^ 275282506u32;
    let mut v11794: u32 = v11793 << 1 as u64;
    let mut v11795: u32 = v11794 & 2152727430u32;
    let mut v11796: u32 = v11793.wrapping_add(1283357123u32);
    let mut v11797: u32 = v11796.wrapping_sub(v11795);
    let mut v11798: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2516);
    let mut v11799: u32 = v11798 as u32;
    let mut v11800: u32 = v11799 << 1 as u64;
    let mut v11801: u32 = v11800 & 685842474u32;
    let mut v11802: u32 = v11799.wrapping_add(342921237u32);
    let mut v11803: u32 = v11802.wrapping_sub(v11801);
    let mut v11804: u64 = temari_payload_read_sized::<8>(ctx, (*s).v6825);
    let mut v11805: u32 = v11804 as u32;
    let mut v11806: u32 = v11805 << 1 as u64;
    let mut v11807: u32 = v11806 & 315084222u32;
    let mut v11808: u32 = v11805.wrapping_add(157542111u32);
    let mut v11809: u32 = v11808.wrapping_sub(v11807);
    let mut v11810: u32 = v11803 ^ 342921237u32;
    let mut v11811: u32 = v11809 ^ 157542111u32;
    let mut v11812: u64 = v11811 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1594, v11812);
    let mut v11814: u32 = v11811 | v11810;
    let mut v11815: u32 = v11814 << 1 as u64;
    let mut v11816: u32 = v11815 & 1784726934u32;
    let mut v11817: u32 = v11814.wrapping_add(892363467u32);
    let mut v11818: u32 = v11817.wrapping_sub(v11816);
    let mut v11819: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1890);
    let mut v11820: u32 = v11819 as u32;
    let mut v11821: u32 = v11774 ^ v11820;
    let mut v11822: u64 = v11821 as u64;
    let mut v11823: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2652);
    let mut v11824: u32 = v11797 ^ 206993778u32;
    let mut v11825: u64 = v11824 as u64;
    let mut v11826: u64 = v11780.wrapping_add(v11825);
    let mut v11827: u64 = v11826 << 2 as u64;
    let mut v11828: u64 = v11781
        .wrapping_add(13222431957937278976 as u64);
    let mut v11829: u64 = v11828.wrapping_add(v11827);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v11829);
    let mut v11831: u64 = temari_payload_read_sized::<4>(ctx, v11829);
    let mut v11832: u64 = v11823 ^ v11831;
    let mut v11833: u32 = v11832 as u32;
    let mut v11834: u32 = v11818 ^ v11833;
    let mut v11835: u32 = v11834 ^ v11821;
    let mut v11836: u64 = v11835 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v198, v11836);
    let mut v11838: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1560);
    let mut v11839: u32 = v11838 as u32;
    let mut v11840: u32 = v11839 ^ 186u32;
    let mut v11841: u32 = v11840 << 1 as u64;
    let mut v11842: u32 = v11841 & 154u32;
    let mut v11843: u32 = v11840.wrapping_add(2047144013u32);
    let mut v11844: u32 = v11843.wrapping_sub(v11842);
    let mut v11845: u64 = v11825
        ^ (2096427966235058400 as u64);
    let mut v11846: u32 = v11824 << 1 as u64;
    let mut v11847: u32 = v11846 & 2126167614u32;
    let mut v11848: u64 = v11847 as u64;
    let mut v11849: u64 = v11845.wrapping_sub(v11848);
    let mut v11850: u64 = v11849 << 2 as u64;
    let mut v11851: u64 = v11829
        .wrapping_add(10061032208769318016 as u64);
    let mut v11852: u64 = v11851.wrapping_add(v11850);
    let mut v11853: u32 = v11746 ^ 78u32;
    let mut v11854: u32 = v11853 << 1 as u64;
    let mut v11855: u32 = v11854 & 14u32;
    let mut v11856: u32 = v11853.wrapping_add(2962520583u32);
    let mut v11857: u32 = v11856.wrapping_sub(v11855);
    let mut v11858: u32 = v11857 ^ 848067234u32;
    let mut v11859: u32 = v11858 << 1 as u64;
    let mut v11860: u32 = v11859 & 69207360u32;
    let mut v11861: u32 = v11858.wrapping_add(3664826016u32);
    let mut v11862: u32 = v11861.wrapping_sub(v11860);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v11852);
    let mut v11864: u32 = ((*s).v11656 as u64
        >> 22 as u64) as u32;
    let mut v11865: u32 = v11864 & 1020u32;
    let mut v11866: u32 = v11865 ^ 244u32;
    let mut v11867: u64 = v11866 as u64;
    let mut v11868: u64 = v11852.wrapping_add(v11867);
    let mut v11869: u64 = temari_payload_read_sized::<4>(ctx, v11868);
    let mut v11870: u64 = v11869
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2516, v11870);
    let mut v11872: u32 = v11862 ^ 1483263722u32;
    let mut v11873: u64 = v11872 as u64;
    let mut v11874: u64 = v11849.wrapping_add(v11873);
    let mut v11875: u64 = v11874 << 2 as u64;
    let mut v11876: u64 = v11875.wrapping_add(v11851);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v11876);
    let mut v11878: u64 = temari_payload_read_sized::<4>(ctx, v11876);
    let mut v11879: u64 = v11878
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v6825, v11879);
    let mut v11881: u64 = v11873
        ^ (586191779470024772 as u64);
    let mut v11882: u64 = v11873 << 1 as u64;
    let mut v11883: u64 = v11882
        & (1558101878 as u64);
    let mut v11884: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2479);
    let mut v11885: u32 = v11884 as u32;
    let mut v11886: u32 = (v11885 as u64 >> 16 as u64)
        as u32;
    let mut v11887: u32 = v11886 & 255u32;
    let mut v11888: u32 = v11887 ^ 205u32;
    let mut v11889: u32 = v11888 << 1 as u64;
    let mut v11890: u32 = v11889 & 2u32;
    let mut v11891: u32 = v11888.wrapping_add(2075453185u32);
    let mut v11892: u32 = v11891.wrapping_sub(v11890);
    let mut v11893: u32 = v11892 ^ 1039475712u32;
    let mut v11894: u32 = v11893 << 1 as u64;
    let mut v11895: u32 = v11894 & 134286574u32;
    let mut v11896: u32 = v11893.wrapping_add(883066487u32);
    let mut v11897: u32 = v11896.wrapping_sub(v11895);
    let mut v11898: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2455);
    let mut v11899: u32 = v11898 as u32;
    let mut v11900: u32 = v11899 << 1 as u64;
    let mut v11901: u32 = v11900 & 124012522u32;
    let mut v11902: u32 = v11899.wrapping_sub(v11901);
    let mut v11903: u32 = v11902.wrapping_add(62006261u32);
    let mut v11904: u64 = v11903 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v2652, v11904);
    let mut v11906: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2538);
    let mut v11907: u32 = v11906 as u32;
    let mut v11908: u32 = v11907 ^ 2139860479u32;
    let mut v11909: u32 = v11903 ^ 62006261u32;
    let mut v11910: u64 = v11909 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v7273, v11910);
    let mut v11912: u32 = v11907 << 1 as u64;
    let mut v11913: u32 = v11912 & 4279720958u32;
    let mut v11914: u32 = v11908.wrapping_add(2155106817u32);
    let mut v11915: u32 = v11914.wrapping_add(v11913);
    let mut v11916: u32 = v11915.wrapping_add(v11909);
    let mut v11917: u32 = v11916 << 1 as u64;
    let mut v11918: u32 = v11917 & 878721282u32;
    let mut v11919: u32 = v11897 ^ 1927496999u32;
    let mut v11920: u64 = v11919 as u64;
    let mut v11921: u64 = v11881.wrapping_add(v11873);
    let mut v11922: u64 = v11921.wrapping_sub(v11883);
    let mut v11923: u64 = v11922.wrapping_add(v11920);
    let mut v11924: u64 = v11923 << 2 as u64;
    let mut v11925: u64 = v11852
        .wrapping_add(16101976955829452528 as u64);
    let mut v11926: u64 = v11925.wrapping_add(v11924);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v11926);
    let mut v11928: u32 = v11916.wrapping_add(439360641u32);
    let mut v11929: u32 = v11928.wrapping_sub(v11918);
    let mut v11930: u64 = temari_payload_read_sized::<4>(ctx, (*s).v190);
    let mut v11931: u64 = temari_payload_read_sized::<4>(ctx, v11926);
    let mut v11932: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2076);
    let mut v11933: u64 = v11932
        & (4294967295 as u64);
    let mut v11934: u64 = v11933 ^ (54 as u64);
    let mut v11935: u64 = v11934 << 1 as u64;
    let mut v11936: u64 = v11935 & (310 as u64);
    let mut v11937: u64 = v11934
        .wrapping_add(3334191003 as u64);
    let mut v11938: u64 = v11937.wrapping_sub(v11936);
    let mut v11939: u64 = v11920
        ^ (288864351997755682 as u64);
    let mut v11940: u64 = v11920 << 1 as u64;
    let mut v11941: u64 = v11940
        & (4258069946 as u64);
    let mut v11942: u64 = v11939.wrapping_sub(v11941);
    let mut v11943: u64 = v11942 << 2 as u64;
    let mut v11944: u64 = v11926
        .wrapping_add(17291286665718528888 as u64);
    let mut v11945: u64 = v11944.wrapping_add(v11943);
    let mut v11946: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1228);
    let mut v11947: u32 = v11946 as u32;
    let mut v11948: u32 = v11947 ^ 67u32;
    let mut v11949: u32 = v11948 << 1 as u64;
    let mut v11950: u32 = v11949 & 36u32;
    let mut v11951: u32 = v11948.wrapping_add(1211343378u32);
    let mut v11952: u32 = v11951.wrapping_sub(v11950);
    let mut v11953: u32 = v11952 ^ 779805214u32;
    let mut v11954: u32 = v11953 << 1 as u64;
    let mut v11955: u32 = v11954 & 3356656794u32;
    let mut v11956: u32 = v11953.wrapping_add(1695239757u32);
    let mut v11957: u32 = v11956.wrapping_sub(v11955);
    let mut v11958: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2152);
    let mut v11959: u64 = v11958
        ^ (451392445 as u64);
    let mut v11960: u64 = v11958 << 1 as u64;
    let mut v11961: u64 = v11960
        & (902784890 as u64);
    let mut v11962: u64 = v11961.wrapping_add(v11959);
    let mut v11963: u32 = v11962 as u32;
    let mut v11964: u64 = temari_payload_read_sized::<8>(ctx, (*s).v19);
    let mut v11965: u64 = v11964
        & (4294967295 as u64);
    let mut v11966: u64 = v11965
        ^ (1709110769 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2076, v11966);
    let mut v11968: u64 = v11964
        & (3856594417 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v19, v11968);
    let mut v11970: u64 = v11968 << 1 as u64;
    let mut v11971: u64 = v11966.wrapping_add(v11970);
    let mut v11972: u32 = v11971 as u32;
    let mut v11973: u32 = v11972.wrapping_add(v11963);
    let mut v11974: u32 = v11973 << 1 as u64;
    let mut v11975: u32 = v11974.wrapping_add(4268928164u32);
    let mut v11976: u32 = v11975 & 3157053924u32;
    let mut v11977: u32 = v11973.wrapping_add(3712991044u32);
    let mut v11978: u32 = v11977.wrapping_sub(v11976);
    temari_payload_write_sized::<4>(ctx, (*s).v1890, v11822);
    let mut v11980: u64 = temari_payload_read_sized::<4>(ctx, (*s).v180);
    let mut v11981: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2381);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v11945);
    let mut v11983: u64 = v11981 >> 14 as u64;
    let mut v11984: u64 = v11983 & (1020 as u64);
    let mut v11985: u64 = v11984 ^ (600 as u64);
    let mut v11986: u64 = v11985.wrapping_add(v11945);
    let mut v11987: u64 = temari_payload_read_sized::<4>(ctx, v11986);
    let mut v11988: u32 = v11957 ^ 54660621u32;
    let mut v11989: u64 = v11988 as u64;
    let mut v11990: u64 = v11942.wrapping_add(v11989);
    let mut v11991: u64 = v11990 << 2 as u64;
    let mut v11992: u64 = v11991.wrapping_add(v11944);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v11992);
    let mut v11994: u64 = temari_payload_read_sized::<4>(ctx, v11992);
    let mut v11995: u32 = v11994 as u32;
    let mut v11996: u64 = v11989
        ^ (596726973309791304 as u64);
    let mut v11997: u64 = v11989 << 1 as u64;
    let mut v11998: u64 = v11997
        & (6173206382 as u64);
    let mut v11999: u32 = v11844 ^ 994893893u32;
    let mut v12000: u32 = v11999 << 1 as u64;
    let mut v12001: u32 = v12000 & 2181050708u32;
    let mut v12002: u32 = v11999.wrapping_add(1661024426u32);
    let mut v12003: u32 = v12002.wrapping_sub(v12001);
    let mut v12004: u32 = v12003 ^ 575219774u32;
    let mut v12005: u64 = v12004 as u64;
    let mut v12006: u64 = v11989.wrapping_add(v12005);
    let mut v12007: u64 = v12006.wrapping_add(v11996);
    let mut v12008: u64 = v12007.wrapping_sub(v11998);
    let mut v12009: u64 = v12008 << 2 as u64;
    let mut v12010: u64 = v11945
        .wrapping_add(16059836180470386400 as u64);
    let mut v12011: u64 = v12010.wrapping_add(v12009);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12011);
    let mut v12013: u64 = temari_payload_read_sized::<4>(ctx, v12011);
    let mut v12014: u32 = v12013 as u32;
    let mut v12015: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v11995 as u64
    } else {
        (v11995 as u64)
            << (16 as u64 & 31 as u64)
            | v11995 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12016: u64 = v12005
        ^ (74556442724573720 as u64);
    let mut v12017: u32 = v12004 << 1 as u64;
    let mut v12018: u32 = v12017 & 3881745358u32;
    let mut v12019: u64 = v12018 as u64;
    let mut v12020: u32 = (v11743 as u64 >> 24 as u64)
        as u32;
    let mut v12021: u32 = v12020 ^ 46u32;
    let mut v12022: u64 = v12021 as u64;
    let mut v12023: u64 = v12016.wrapping_add(v12022);
    let mut v12024: u64 = v12023.wrapping_sub(v12019);
    let mut v12025: u64 = v12024 << 2 as u64;
    let mut v12026: u64 = v12025
        .wrapping_add(18148518302811256736 as u64);
    let mut v12027: u64 = v12026.wrapping_add(v12011);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12027);
    let mut v12029: u64 = temari_payload_read_sized::<4>(ctx, v12027);
    let mut v12030: u32 = v12029 as u32;
    let mut v12031: u64 = v11938
        & (4294967295 as u64);
    let mut v12032: u64 = v12031
        ^ (1450947345 as u64);
    let mut v12033: u64 = v12032 << 1 as u64;
    let mut v12034: u64 = v12033 & (14862 as u64);
    let mut v12035: u64 = v12032
        .wrapping_add(3357760775 as u64);
    let mut v12036: u64 = v12035.wrapping_sub(v12034);
    let mut v12037: u64 = v12022
        ^ (56374320198582400 as u64);
    let mut v12038: u32 = v12021 << 1 as u64;
    let mut v12039: u32 = v12038 & 254u32;
    let mut v12040: u64 = v12039 as u64;
    let mut v12041: u64 = v12037.wrapping_sub(v12040);
    let mut v12042: u64 = v12036
        & (4294967295 as u64);
    let mut v12043: u64 = v12042
        ^ (1491294567 as u64);
    let mut v12044: u64 = v12041.wrapping_add(v12043);
    let mut v12045: u64 = v12044 << 2 as u64;
    let mut v12046: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12030 as u64
    } else {
        (v12030 as u64)
            << (8 as u64 & 31 as u64)
            | v12030 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12047: u64 = v12045
        .wrapping_add(18221246792915222016 as u64);
    let mut v12048: u64 = v12047.wrapping_add(v12027);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12048);
    let mut v12050: u64 = temari_payload_read_sized::<4>(ctx, v12048);
    let mut v12051: u32 = v12050 as u32;
    let mut v12052: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12051 as u64
    } else {
        (v12051 as u64)
            << (24 as u64 & 31 as u64)
            | v12051 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12053: u64 = v11930 ^ v11931;
    let mut v12054: u32 = v12053 as u32;
    let mut v12055: u32 = v11929 ^ v12054;
    let mut v12056: u32 = v12055 ^ v12015;
    let mut v12057: u32 = v12056 ^ v12046;
    let mut v12058: u32 = v12057 ^ v12052;
    let mut v12059: u32 = v12058 ^ v11821;
    let mut v12060: u64 = v12059 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2381, v12060);
    let mut v12062: u32 = v12059 & 255u32;
    let mut v12063: u64 = v12062 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v180, v12063);
    let mut v12065: u32 = (v12059 as u64 >> 8 as u64)
        as u32;
    let mut v12066: u32 = v12065 & 255u32;
    let mut v12067: u64 = v12066 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2455, v12067);
    temari_payload_write_sized::<4>(ctx, (*s).v2479, v12060);
    let mut v12070: u64 = temari_payload_read_sized::<8>(ctx, (*s).v235);
    let mut v12071: u64 = temari_payload_read_sized::<8>(ctx, (*s).v57);
    let mut v12072: u64 = v12071 & v12070;
    let mut v12073: u64 = v12072 << 1 as u64;
    let mut v12074: u64 = v12073
        & (2961244404 as u64);
    let mut v12075: u64 = v12072
        .wrapping_add(1480622202 as u64);
    let mut v12076: u64 = v12075.wrapping_sub(v12074);
    let mut v12077: u64 = v12076
        & (4294967295 as u64);
    let mut v12078: u64 = v12077
        ^ (1480622202 as u64);
    let mut v12079: u64 = temari_payload_read_sized::<8>(ctx, (*s).v111);
    let mut v12080: u64 = v12079 & (31 as u64);
    let mut v12081: u64 = v12078 >> v12080;
    temari_payload_write_sized::<8>(ctx, (*s).v186, v12081);
    let mut v12083: u64 = temari_payload_read_sized::<8>(ctx, (*s).v184);
    let mut v12084: u32 = v12083 as u32;
    let mut v12085: u32 = v12084 ^ 78u32;
    let mut v12086: u32 = v12085 << 1 as u64;
    let mut v12087: u32 = v12086 & 142u32;
    let mut v12088: u32 = v12085.wrapping_add(251062599u32);
    let mut v12089: u32 = v12088.wrapping_sub(v12087);
    let mut v12090: u64 = temari_payload_read_sized::<8>(ctx, (*s).v44);
    let mut v12091: u32 = v12090 as u32;
    let mut v12092: u32 = v12091 ^ 246u32;
    let mut v12093: u32 = v12092 << 1 as u64;
    let mut v12094: u32 = v12093 & 34u32;
    let mut v12095: u32 = v12092.wrapping_add(253612561u32);
    let mut v12096: u32 = v12095.wrapping_sub(v12094);
    let mut v12097: u32 = v12096 ^ 121623313u32;
    let mut v12098: u32 = v12097 << 1 as u64;
    let mut v12099: u32 = v12098 & 1042u32;
    let mut v12100: u32 = v12097.wrapping_add(114351625u32);
    let mut v12101: u32 = v12100.wrapping_sub(v12099);
    let mut v12102: u64 = v12042
        ^ (576464464241572207 as u64);
    let mut v12103: u64 = v12043 << 1 as u64;
    let mut v12104: u64 = v12103
        & (7780122606 as u64);
    let mut v12105: u64 = v12102.wrapping_sub(v12104);
    let mut v12106: u32 = v12101 ^ 250797833u32;
    let mut v12107: u64 = v12106 as u64;
    let mut v12108: u64 = v12105.wrapping_add(v12107);
    let mut v12109: u64 = v12108 << 2 as u64;
    let mut v12110: u64 = v12048
        .wrapping_add(16140886219469258720 as u64);
    let mut v12111: u64 = v12110.wrapping_add(v12109);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12111);
    let mut v12113: u64 = temari_payload_read_sized::<4>(ctx, v12111);
    let mut v12114: u32 = v12113 as u32;
    let mut v12115: u64 = v12107
        ^ (612562256831653076 as u64);
    let mut v12116: u32 = v12106 << 1 as u64;
    let mut v12117: u32 = v12116 & 3984176726u32;
    let mut v12118: u64 = v12117 as u64;
    let mut v12119: u64 = v12115.wrapping_sub(v12118);
    let mut v12120: u64 = temari_payload_read_sized::<4>(ctx, (*s).v196);
    let mut v12121: u32 = v12120 as u32;
    let mut v12122: u32 = (v12121 as u64 >> 16 as u64)
        as u32;
    let mut v12123: u32 = v12122 & 255u32;
    let mut v12124: u32 = v12123 ^ 71u32;
    let mut v12125: u32 = v12124 << 1 as u64;
    let mut v12126: u32 = v12125 & 194u32;
    let mut v12127: u32 = v12124.wrapping_add(3849805921u32);
    let mut v12128: u32 = v12127.wrapping_sub(v12126);
    let mut v12129: u32 = v12128 ^ 1467114785u32;
    let mut v12130: u32 = v12129 << 1 as u64;
    let mut v12131: u32 = v12130 & 1610636912u32;
    let mut v12132: u32 = v12129.wrapping_add(3111710520u32);
    let mut v12133: u32 = v12132.wrapping_sub(v12131);
    let mut v12134: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2446);
    let mut v12135: u64 = v12134 << 1 as u64;
    let mut v12136: u64 = v12135
        & (2192467750 as u64);
    let mut v12137: u64 = v12134.wrapping_sub(v12136);
    let mut v12138: u32 = v12137 as u32;
    let mut v12139: u32 = v12138.wrapping_add(1096233875u32);
    let mut v12140: u64 = v12139 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v44, v12140);
    let mut v12142: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2188);
    let mut v12143: u32 = v12142 as u32;
    let mut v12144: u32 = v12143 << 1 as u64;
    let mut v12145: u32 = v12144 & 2085134344u32;
    let mut v12146: u32 = v12143.wrapping_add(1042567172u32);
    let mut v12147: u32 = v12146.wrapping_sub(v12145);
    let mut v12148: u32 = v12139 ^ v11821;
    let mut v12149: u64 = v12148 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v196, v12149);
    let mut v12151: u64 = temari_payload_read_sized::<4>(ctx, (*s).v285);
    let mut v12152: u32 = v12151 as u32;
    let mut v12153: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12014 as u64
    } else {
        (v12014 as u64)
            << (24 as u64 & 31 as u64)
            | v12014 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12154: u32 = v12133 ^ 192801323u32;
    let mut v12155: u64 = v12154 as u64;
    let mut v12156: u64 = v12119.wrapping_add(v12155);
    let mut v12157: u64 = v12156 << 2 as u64;
    let mut v12158: u64 = v12111
        .wrapping_add(15996495046382939312 as u64);
    let mut v12159: u64 = v12158.wrapping_add(v12157);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12159);
    let mut v12161: u64 = temari_payload_read_sized::<4>(ctx, v12159);
    let mut v12162: u32 = v12161 as u32;
    let mut v12163: u64 = v12155
        ^ (2958416425003373440 as u64);
    let mut v12164: u64 = v12155 << 1 as u64;
    let mut v12165: u64 = v12164
        & (603740414 as u64);
    let mut v12166: u64 = temari_payload_read_sized::<8>(ctx, (*s).v178);
    let mut v12167: u32 = v12166 as u32;
    let mut v12168: u32 = (v12167 as u64 >> 24 as u64)
        as u32;
    let mut v12169: u32 = v12168 ^ 108u32;
    let mut v12170: u64 = v12169 as u64;
    let mut v12171: u64 = v12163.wrapping_add(v12170);
    let mut v12172: u64 = v12171.wrapping_sub(v12165);
    let mut v12173: u64 = v12172 << 2 as u64;
    let mut v12174: u64 = v12159
        .wrapping_add(6613078373696057856 as u64);
    let mut v12175: u64 = v12174.wrapping_add(v12173);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12175);
    let mut v12177: u64 = temari_payload_read_sized::<4>(ctx, v12175);
    let mut v12178: u32 = v12177 as u32;
    let mut v12179: u32 = v12089 ^ 83347911u32;
    let mut v12180: u32 = v12179 << 1 as u64;
    let mut v12181: u32 = v12180 & 67128954u32;
    let mut v12182: u32 = v12179.wrapping_add(48936765u32);
    let mut v12183: u32 = v12182.wrapping_sub(v12181);
    let mut v12184: u64 = v12170
        ^ (182443064355361300 as u64);
    let mut v12185: u32 = v12169 << 1 as u64;
    let mut v12186: u32 = v12185 & 470u32;
    let mut v12187: u64 = v12186 as u64;
    let mut v12188: u32 = v12183 ^ 149657469u32;
    let mut v12189: u64 = v12188 as u64;
    let mut v12190: u64 = v12184.wrapping_add(v12189);
    let mut v12191: u64 = v12190.wrapping_sub(v12187);
    let mut v12192: u64 = v12191 << 2 as u64;
    let mut v12193: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12178 as u64
    } else {
        (v12178 as u64)
            << (8 as u64 & 31 as u64)
            | v12178 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12194: u64 = v12189
        ^ (1244278998048464900 as u64);
    let mut v12195: u64 = v12189 << 1 as u64;
    let mut v12196: u64 = v12195
        & (8584642550 as u64);
    let mut v12197: u64 = v12194.wrapping_sub(v12196);
    let mut v12198: u64 = v12192
        .wrapping_add(17716971816288106416 as u64);
    let mut v12199: u64 = v12198.wrapping_add(v12175);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12199);
    let mut v12201: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2547);
    let mut v12202: u32 = v12201 as u32;
    let mut v12203: u32 = (v12202 as u64 >> 24 as u64)
        as u32;
    let mut v12204: u32 = v12203 ^ 41u32;
    let mut v12205: u64 = v12204 as u64;
    let mut v12206: u64 = v12197.wrapping_add(v12205);
    let mut v12207: u64 = v12206 << 2 as u64;
    let mut v12208: u64 = v12207
        .wrapping_add(13469628081515692016 as u64);
    let mut v12209: u64 = v12208.wrapping_add(v12199);
    let mut v12210: u64 = temari_payload_read_sized::<4>(ctx, v12199);
    let mut v12211: u32 = v12210 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12209);
    let mut v12213: u64 = temari_payload_read_sized::<4>(ctx, v12209);
    let mut v12214: u32 = v12213 as u32;
    let mut v12215: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2254);
    let mut v12216: u32 = v12215 as u32;
    let mut v12217: u32 = v12216 ^ 242u32;
    let mut v12218: u32 = v12217 << 1 as u64;
    let mut v12219: u32 = v12218 & 210u32;
    let mut v12220: u32 = v12217.wrapping_add(449815145u32);
    let mut v12221: u32 = v12220.wrapping_sub(v12219);
    let mut v12222: u32 = v12221 ^ 176940241u32;
    let mut v12223: u32 = v12222 << 1 as u64;
    let mut v12224: u32 = v12223 & 545786412u32;
    let mut v12225: u32 = v12222.wrapping_add(996947222u32);
    let mut v12226: u32 = v12225.wrapping_sub(v12224);
    let mut v12227: u64 = v12205
        ^ (36032104715339277 as u64);
    let mut v12228: u32 = v12204 << 1 as u64;
    let mut v12229: u32 = v12228 & 484u32;
    let mut v12230: u64 = v12229 as u64;
    let mut v12231: u64 = v12227.wrapping_sub(v12230);
    let mut v12232: u32 = v12226 ^ 724071186u32;
    let mut v12233: u64 = v12232 as u64;
    let mut v12234: u64 = v12231.wrapping_add(v12233);
    let mut v12235: u64 = v12234 << 2 as u64;
    let mut v12236: u64 = v12209
        .wrapping_add(18302615654848194508 as u64);
    let mut v12237: u64 = v12236.wrapping_add(v12235);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12237);
    let mut v12239: u64 = temari_payload_read_sized::<4>(ctx, v12237);
    let mut v12240: u32 = v12239 as u32;
    let mut v12241: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12240 as u64
    } else {
        (v12240 as u64)
            << (16 as u64 & 31 as u64)
            | v12240 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12242: u32 = v12153 ^ v12152;
    let mut v12243: u32 = v12242 ^ v12147;
    let mut v12244: u32 = v12243 ^ v12162;
    let mut v12245: u32 = v12244 ^ v12193;
    let mut v12246: u32 = v12245 ^ v12241;
    let mut v12247: u32 = v12246 ^ v12148;
    let mut v12248: u64 = v12247 as u64;
    let mut v12249: u32 = v12247 & 255u32;
    let mut v12250: u64 = v12249 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2254, v12250);
    let mut v12252: u32 = (v12247 as u64 >> 8 as u64)
        as u32;
    let mut v12253: u32 = v12252 & 255u32;
    temari_payload_write_sized::<4>(ctx, (*s).v2547, v12248);
    let mut v12255: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3251);
    let mut v12256: u32 = v12255 as u32;
    let mut v12257: u32 = v12256 ^ 46u32;
    let mut v12258: u32 = v12257 << 1 as u64;
    let mut v12259: u32 = v12258 & 184u32;
    let mut v12260: u32 = v12257.wrapping_add(25736284u32);
    let mut v12261: u32 = v12260.wrapping_sub(v12259);
    let mut v12262: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12114 as u64
    } else {
        (v12114 as u64)
            << (16 as u64 & 31 as u64)
            | v12114 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12263: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12214 as u64
    } else {
        (v12214 as u64)
            << (8 as u64 & 31 as u64)
            | v12214 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12264: u64 = v12233
        ^ (28508423637697028 as u64);
    let mut v12265: u32 = v12232 << 1 as u64;
    let mut v12266: u32 = v12265 & 3220175862u32;
    let mut v12267: u64 = v12266 as u64;
    let mut v12268: u64 = v12264.wrapping_sub(v12267);
    let mut v12269: u32 = v12261 ^ 37891086u32;
    let mut v12270: u32 = v12269 << 1 as u64;
    let mut v12271: u32 = v12270 & 8657936u32;
    let mut v12272: u32 = v12269.wrapping_add(1215761928u32);
    let mut v12273: u32 = v12272.wrapping_sub(v12271);
    let mut v12274: u32 = v12273 ^ 1270715904u32;
    let mut v12275: u64 = v12274 as u64;
    let mut v12276: u64 = v12268.wrapping_add(v12275);
    let mut v12277: u64 = v12276 << 2 as u64;
    let mut v12278: u64 = v12237
        .wrapping_add(18332710379158763504 as u64);
    let mut v12279: u64 = v12278.wrapping_add(v12277);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12279);
    let mut v12281: u64 = temari_payload_read_sized::<4>(ctx, v12279);
    let mut v12282: u32 = v12281 as u32;
    let mut v12283: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12282 as u64
    } else {
        (v12282 as u64)
            << (24 as u64 & 31 as u64)
            | v12282 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12284: u64 = v11980 ^ v11987;
    let mut v12285: u32 = v12284 as u32;
    let mut v12286: u32 = v11978 ^ v12285;
    let mut v12287: u32 = v12286 ^ v12262;
    let mut v12288: u32 = v12287 ^ v12263;
    let mut v12289: u32 = v12288 ^ v12283;
    let mut v12290: u32 = v12289 ^ v11821;
    let mut v12291: u32 = (v12290 as u64 >> 8 as u64)
        as u32;
    let mut v12292: u32 = v12291 & 255u32;
    let mut v12293: u32 = v12292 ^ 106u32;
    let mut v12294: u32 = (v12290 as u64 >> 7 as u64)
        as u32;
    let mut v12295: u32 = v12294 & 288u32;
    let mut v12296: u64 = temari_payload_read_sized::<4>(ctx, (*s).v270);
    let mut v12297: u64 = v12296 & v12071;
    let mut v12298: u64 = v12297 << 1 as u64;
    let mut v12299: u64 = v12298
        & (2798193640 as u64);
    let mut v12300: u64 = v12297
        .wrapping_add(1399096820 as u64);
    let mut v12301: u64 = v12300.wrapping_sub(v12299);
    let mut v12302: u64 = v12301
        ^ (1399096820 as u64);
    let mut v12303: u64 = temari_payload_read_sized::<8>(ctx, (*s).v280);
    let mut v12304: u64 = v12303 & (31 as u64);
    let mut v12305: u64 = v12302 << v12304;
    let mut v12306: u64 = v12305
        & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v285, v12306);
    let mut v12308: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2455);
    let mut v12309: u32 = v12308 as u32;
    let mut v12310: u32 = v12309 ^ 109u32;
    let mut v12311: u32 = v12310 << 1 as u64;
    let mut v12312: u32 = v12311 & 52u32;
    let mut v12313: u32 = v12310.wrapping_add(144875802u32);
    let mut v12314: u32 = v12313.wrapping_sub(v12312);
    let mut v12315: u32 = v12293.wrapping_sub(v12295);
    let mut v12316: u32 = v12315.wrapping_add(2329409680u32);
    let mut v12317: u32 = v12316 ^ 48219290u32;
    let mut v12318: u32 = v12317 << 1 as u64;
    let mut v12319: u32 = v12318 & 32300u32;
    let mut v12320: u32 = v12317.wrapping_add(4151705366u32);
    let mut v12321: u32 = v12320.wrapping_sub(v12319);
    let mut v12322: u32 = v12253 ^ 123u32;
    let mut v12323: u32 = v12322 << 1 as u64;
    let mut v12324: u32 = v12323 & 100u32;
    let mut v12325: u32 = v12322.wrapping_add(149608754u32);
    let mut v12326: u32 = v12325.wrapping_sub(v12324);
    let mut v12327: u64 = v12326 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v178, v12327);
    let mut v12329: u64 = v12275
        ^ (1484425028223008 as u64);
    let mut v12330: u32 = v12274 << 1 as u64;
    let mut v12331: u32 = v12330 & 3137241022u32;
    let mut v12332: u64 = v12331 as u64;
    let mut v12333: u64 = v12329.wrapping_sub(v12332);
    let mut v12334: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2479);
    let mut v12335: u32 = v12334 as u32;
    let mut v12336: u32 = (v12335 as u64 >> 16 as u64)
        as u32;
    let mut v12337: u32 = v12336 & 255u32;
    let mut v12338: u32 = v12337 ^ 105u32;
    let mut v12339: u32 = v12338 << 1 as u64;
    let mut v12340: u32 = v12339 & 350u32;
    let mut v12341: u32 = v12338.wrapping_add(258792111u32);
    let mut v12342: u32 = v12341.wrapping_sub(v12340);
    let mut v12343: u32 = v12342 ^ 40684175u32;
    let mut v12344: u32 = v12343 << 1 as u64;
    let mut v12345: u32 = v12344 & 436217376u32;
    let mut v12346: u32 = v12343.wrapping_add(1609848592u32);
    let mut v12347: u32 = v12346.wrapping_sub(v12345);
    let mut v12348: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3803);
    let mut v12349: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6822);
    let mut v12350: u64 = v12349 ^ v12348;
    let mut v12351: u32 = v12350 as u32;
    let mut v12352: u64 = v12350
        & (4294967295 as u64);
    let mut v12353: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1954);
    let mut v12354: u32 = v12353 as u32;
    let mut v12355: u32 = v12354 << 1 as u64;
    let mut v12356: u32 = v12355 & 1156541478u32;
    let mut v12357: u32 = v12354.wrapping_add(578270739u32);
    let mut v12358: u32 = v12357.wrapping_sub(v12356);
    let mut v12359: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1760);
    let mut v12360: u64 = v12359 << 1 as u64;
    let mut v12361: u64 = v12360
        & (2132090014 as u64);
    let mut v12362: u64 = v12359.wrapping_sub(v12361);
    let mut v12363: u32 = v12362 as u32;
    let mut v12364: u32 = v12363.wrapping_add(1066045007u32);
    let mut v12365: u64 = temari_payload_read_sized::<4>(ctx, (*s).v188);
    let mut v12366: u32 = v12347 ^ 1391740680u32;
    let mut v12367: u64 = v12366 as u64;
    let mut v12368: u64 = v12333.wrapping_add(v12367);
    let mut v12369: u64 = v12368 << 2 as u64;
    let mut v12370: u64 = v12279
        .wrapping_add(18440806373596659584 as u64);
    let mut v12371: u64 = v12370.wrapping_add(v12369);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12371);
    let mut v12373: u64 = temari_payload_read_sized::<4>(ctx, v12371);
    let mut v12374: u32 = v12373 as u32;
    let mut v12375: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2516);
    let mut v12376: u32 = v12375 as u32;
    let mut v12377: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12376 as u64
    } else {
        (v12376 as u64)
            << (8 as u64 & 31 as u64)
            | v12376 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12378: u64 = temari_payload_read_sized::<4>(ctx, (*s).v6825);
    let mut v12379: u32 = v12378 as u32;
    let mut v12380: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12379 as u64
    } else {
        (v12379 as u64)
            << (16 as u64 & 31 as u64)
            | v12379 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12381: u64 = temari_payload_read_sized::<4>(ctx, (*s).v198);
    let mut v12382: u32 = v12381 as u32;
    let mut v12383: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12211 as u64
    } else {
        (v12211 as u64)
            << (24 as u64 & 31 as u64)
            | v12211 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12384: u32 = v12377 ^ v12383;
    let mut v12385: u32 = v12384 ^ v12382;
    let mut v12386: u32 = v12385 ^ v12380;
    let mut v12387: u64 = v12386 as u64;
    let mut v12388: u64 = v12367
        ^ (4807292522479627 as u64);
    let mut v12389: u64 = v12367 << 1 as u64;
    let mut v12390: u64 = v12389
        & (4189814760 as u64);
    let mut v12391: u64 = v12388.wrapping_sub(v12390);
    let mut v12392: u64 = v12391 << 2 as u64;
    let mut v12393: u64 = v12371
        .wrapping_add(18427514903619633108 as u64);
    let mut v12394: u64 = v12393.wrapping_add(v12392);
    let mut v12395: u32 = v12314 ^ 2153230u32;
    let mut v12396: u32 = v12395 << 1 as u64;
    let mut v12397: u32 = v12396 & 17086948u32;
    let mut v12398: u32 = v12395.wrapping_add(1373068530u32);
    let mut v12399: u32 = v12398.wrapping_sub(v12397);
    let mut v12400: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1003);
    let mut v12401: u64 = v12400 << 1 as u64;
    let mut v12402: u64 = v12401
        & (3320137224 as u64);
    let mut v12403: u64 = v12400
        .wrapping_add(1660068612 as u64);
    let mut v12404: u64 = v12403.wrapping_sub(v12402);
    let mut v12405: u64 = temari_payload_read_sized::<8>(ctx, (*s).v172);
    let mut v12406: u64 = v12405 << 1 as u64;
    let mut v12407: u64 = v12406
        & (3978103440 as u64);
    let mut v12408: u64 = v12405
        .wrapping_add(1989051720 as u64);
    let mut v12409: u64 = v12408.wrapping_sub(v12407);
    let mut v12410: u64 = v12409
        ^ (1989051720 as u64);
    let mut v12411: u64 = v12404
        ^ (1660068612 as u64);
    let mut v12412: u64 = v12410 | v12411;
    let mut v12413: u64 = v12412 << 1 as u64;
    let mut v12414: u64 = v12413
        & (3172615872 as u64);
    let mut v12415: u64 = v12412.wrapping_sub(v12414);
    let mut v12416: u32 = v12415 as u32;
    let mut v12417: u32 = v12416.wrapping_add(1586307936u32);
    let mut v12418: u64 = temari_payload_read_sized::<4>(ctx, (*s).v26);
    temari_payload_write_sized::<4>(ctx, (*s).v198, v12387);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12394);
    let mut v12421: u32 = (v12386 as u64 >> 14 as u64)
        as u32;
    let mut v12422: u32 = v12421 & 1020u32;
    let mut v12423: u32 = v12422 ^ 324u32;
    let mut v12424: u64 = v12423 as u64;
    let mut v12425: u64 = v12394.wrapping_add(v12424);
    let mut v12426: u64 = temari_payload_read_sized::<4>(ctx, v12425);
    let mut v12427: u32 = v12399 ^ 1498752603u32;
    let mut v12428: u64 = v12427 as u64;
    let mut v12429: u64 = v12391.wrapping_add(v12428);
    let mut v12430: u64 = v12429 << 2 as u64;
    let mut v12431: u64 = v12430.wrapping_add(v12393);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12431);
    let mut v12433: u64 = temari_payload_read_sized::<4>(ctx, v12431);
    let mut v12434: u64 = v12433
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v172, v12434);
    let mut v12436: u64 = v12428
        ^ (2329629863099805697 as u64);
    let mut v12437: u32 = v12427 << 1 as u64;
    let mut v12438: u32 = v12437 & 4288061436u32;
    let mut v12439: u64 = v12438 as u64;
    let mut v12440: u32 = (v12290 as u64 >> 24 as u64)
        as u32;
    let mut v12441: u32 = v12440 ^ 3u32;
    let mut v12442: u64 = v12441 as u64;
    let mut v12443: u64 = v12428.wrapping_add(v12442);
    let mut v12444: u64 = v12443.wrapping_add(v12436);
    let mut v12445: u64 = v12444.wrapping_sub(v12439);
    let mut v12446: u64 = v12445 << 2 as u64;
    let mut v12447: u64 = v12446
        .wrapping_add(9128224621310328828 as u64);
    let mut v12448: u64 = v12447.wrapping_add(v12394);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12448);
    let mut v12450: u64 = temari_payload_read_sized::<4>(ctx, v12448);
    let mut v12451: u64 = v12450
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v188, v12451);
    let mut v12453: u64 = v12442
        ^ (505529059523055640 as u64);
    let mut v12454: u32 = v12441 << 1 as u64;
    let mut v12455: u32 = v12454 & 462u32;
    let mut v12456: u64 = v12455 as u64;
    let mut v12457: u32 = (v12247 as u64 >> 24 as u64)
        as u32;
    let mut v12458: u32 = v12457 ^ 34u32;
    let mut v12459: u64 = v12458 as u64;
    let mut v12460: u64 = v12453.wrapping_add(v12459);
    let mut v12461: u64 = v12460.wrapping_sub(v12456);
    let mut v12462: u64 = v12461 << 2 as u64;
    let mut v12463: u64 = v12462
        .wrapping_add(16424627835617329056 as u64);
    let mut v12464: u64 = v12463.wrapping_add(v12448);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12464);
    let mut v12466: u64 = temari_payload_read_sized::<4>(ctx, v12464);
    let mut v12467: u64 = v12466
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3251, v12467);
    let mut v12469: u32 = (v12290 as u64 >> 16 as u64)
        as u32;
    let mut v12470: u32 = v12469 & 255u32;
    let mut v12471: u32 = v12470 ^ 110u32;
    let mut v12472: u32 = v12471 << 1 as u64;
    let mut v12473: u32 = v12472 & 304u32;
    let mut v12474: u32 = v12471.wrapping_add(921727896u32);
    let mut v12475: u32 = v12474.wrapping_sub(v12473);
    let mut v12476: u32 = v12475 ^ 108327833u32;
    let mut v12477: u32 = v12476 << 1 as u64;
    let mut v12478: u32 = v12477 & 1090532698u32;
    let mut v12479: u32 = v12476.wrapping_add(749755053u32);
    let mut v12480: u32 = v12479.wrapping_sub(v12478);
    let mut v12481: u32 = v12480 ^ 473225909u32;
    let mut v12482: u64 = v12481 as u64;
    let mut v12483: u64 = v12482.wrapping_sub(v12459);
    let mut v12484: u64 = v12483 << 2 as u64;
    let mut v12485: u64 = v12484.wrapping_add(v12464);
    let mut v12486: u64 = v12482
        ^ (226773449811583888 as u64);
    let mut v12487: u64 = v12482 << 1 as u64;
    let mut v12488: u64 = v12487
        & (1861957854 as u64);
    let mut v12489: u64 = v12486.wrapping_sub(v12488);
    let mut v12490: u64 = v12489 << 2 as u64;
    let mut v12491: u64 = v12490
        .wrapping_add(17539650274463216064 as u64);
    let mut v12492: u64 = v12491.wrapping_add(v12485);
    let mut v12493: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3567);
    let mut v12494: u32 = v12493 as u32;
    let mut v12495: u32 = v12494 << 1 as u64;
    let mut v12496: u32 = v12495 & 3725435604u32;
    let mut v12497: u32 = v12494.wrapping_add(1862717802u32);
    let mut v12498: u32 = v12497.wrapping_sub(v12496);
    let mut v12499: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3738);
    let mut v12500: u64 = v12499 << 1 as u64;
    let mut v12501: u64 = v12500
        & (2318349218 as u64);
    let mut v12502: u64 = v12499.wrapping_sub(v12501);
    let mut v12503: u32 = v12502 as u32;
    let mut v12504: u32 = v12503.wrapping_add(1159174609u32);
    temari_payload_write_sized::<8>(ctx, (*s).v3803, v12352);
    let mut v12506: u64 = temari_payload_read_sized::<4>(ctx, (*s).v28);
    let mut v12507: u32 = v12506 as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12485);
    let mut v12509: u64 = temari_payload_read_sized::<4>(ctx, v12485);
    let mut v12510: u32 = v12509 as u32;
    let mut v12511: u32 = v12386 & 255u32;
    let mut v12512: u32 = v12511 ^ 137u32;
    let mut v12513: u32 = v12512 << 1 as u64;
    let mut v12514: u32 = v12513 & 468u32;
    let mut v12515: u32 = v12512.wrapping_add(1145527018u32);
    let mut v12516: u32 = v12515.wrapping_sub(v12514);
    let mut v12517: u32 = v12516 ^ 2155567851u32;
    let mut v12518: u32 = v12517 << 1 as u64;
    let mut v12519: u32 = v12518 & 2153251454u32;
    let mut v12520: u32 = v12517.wrapping_add(3798956351u32);
    let mut v12521: u32 = v12520.wrapping_sub(v12519);
    let mut v12522: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2381);
    let mut v12523: u32 = v12522 as u32;
    let mut v12524: u32 = (v12523 as u64 >> 24 as u64)
        as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12492);
    let mut v12526: u32 = v12290 << 2 as u64;
    let mut v12527: u32 = v12526 & 1020u32;
    let mut v12528: u32 = v12527 ^ 588u32;
    let mut v12529: u64 = v12528 as u64;
    let mut v12530: u64 = v12492.wrapping_add(v12529);
    let mut v12531: u64 = temari_payload_read_sized::<4>(ctx, v12530);
    let mut v12532: u64 = v12531
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v26, v12532);
    let mut v12534: u32 = v12524 ^ 71u32;
    let mut v12535: u64 = v12534 as u64;
    let mut v12536: u64 = v12535 << 2 as u64;
    let mut v12537: u64 = v12536.wrapping_add(v12492);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12537);
    let mut v12539: u64 = temari_payload_read_sized::<4>(ctx, v12537);
    let mut v12540: u32 = v12539 as u32;
    let mut v12541: u64 = v12535
        ^ (2594706841502353488 as u64);
    let mut v12542: u32 = v12534 << 1 as u64;
    let mut v12543: u32 = v12542 & 350u32;
    let mut v12544: u64 = v12543 as u64;
    let mut v12545: u32 = v12521 ^ 643004701u32;
    let mut v12546: u64 = v12545 as u64;
    let mut v12547: u64 = v12535.wrapping_add(v12546);
    let mut v12548: u64 = v12547.wrapping_add(v12541);
    let mut v12549: u64 = v12548.wrapping_sub(v12544);
    let mut v12550: u64 = v12549 << 2 as u64;
    let mut v12551: u64 = v12492
        .wrapping_add(8067916707700137664 as u64);
    let mut v12552: u64 = v12551.wrapping_add(v12550);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12552);
    let mut v12554: u64 = temari_payload_read_sized::<4>(ctx, v12552);
    let mut v12555: u32 = v12554 as u32;
    let mut v12556: u64 = v12546
        ^ (2026656331485701521 as u64);
    let mut v12557: u64 = v12546 << 1 as u64;
    let mut v12558: u64 = v12557
        & (3221173468 as u64);
    let mut v12559: u32 = v12321 ^ 2138948562u32;
    let mut v12560: u64 = v12559 as u64;
    let mut v12561: u64 = v12556.wrapping_add(v12560);
    let mut v12562: u64 = v12561.wrapping_sub(v12558);
    let mut v12563: u64 = v12562 << 2 as u64;
    let mut v12564: u64 = v12563
        .wrapping_add(10340118747766745532 as u64);
    let mut v12565: u64 = v12564.wrapping_add(v12552);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12565);
    let mut v12567: u64 = temari_payload_read_sized::<4>(ctx, v12565);
    let mut v12568: u64 = v12560
        ^ (655457406209245184 as u64);
    let mut v12569: u32 = v12559 << 1 as u64;
    let mut v12570: u32 = v12569 & 1929347070u32;
    let mut v12571: u64 = v12570 as u64;
    let mut v12572: u64 = v12568.wrapping_sub(v12571);
    let mut v12573: u64 = temari_payload_read_sized::<8>(ctx, (*s).v178);
    let mut v12574: u32 = v12573 as u32;
    let mut v12575: u32 = v12574 ^ 44670822u32;
    let mut v12576: u32 = v12575 << 1 as u64;
    let mut v12577: u32 = v12576 & 75765368u32;
    let mut v12578: u32 = v12575.wrapping_add(928422716u32);
    let mut v12579: u32 = v12578.wrapping_sub(v12577);
    let mut v12580: u32 = v12579 ^ 1024843196u32;
    let mut v12581: u64 = v12580 as u64;
    let mut v12582: u64 = v12572.wrapping_add(v12581);
    let mut v12583: u64 = v12582 << 2 as u64;
    let mut v12584: u64 = v12565
        .wrapping_add(15824914448872570880 as u64);
    let mut v12585: u64 = v12584.wrapping_add(v12583);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12585);
    let mut v12587: u64 = temari_payload_read_sized::<4>(ctx, v12585);
    let mut v12588: u64 = v12587
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3567, v12588);
    let mut v12590: u64 = v12581
        ^ (3209420840392466837 as u64);
    let mut v12591: u64 = v12581 << 1 as u64;
    let mut v12592: u64 = v12591
        & (8377580756 as u64);
    let mut v12593: u64 = v12590.wrapping_sub(v12592);
    let mut v12594: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2547);
    let mut v12595: u32 = v12594 as u32;
    let mut v12596: u32 = (v12595 as u64 >> 16 as u64)
        as u32;
    let mut v12597: u32 = v12596 & 255u32;
    let mut v12598: u32 = v12597 ^ 178u32;
    let mut v12599: u32 = v12598 << 1 as u64;
    let mut v12600: u32 = v12599 & 306u32;
    let mut v12601: u32 = v12598.wrapping_add(19162777u32);
    let mut v12602: u32 = v12601.wrapping_sub(v12600);
    let mut v12603: u32 = v12602 ^ 3949209u32;
    let mut v12604: u32 = v12603 << 1 as u64;
    let mut v12605: u32 = v12604 & 2114380u32;
    let mut v12606: u32 = v12603.wrapping_add(248625574u32);
    let mut v12607: u32 = v12606.wrapping_sub(v12605);
    let mut v12608: u64 = temari_payload_read_sized::<8>(ctx, (*s).v140);
    let mut v12609: u32 = v12608 as u32;
    let mut v12610: u32 = v12609 << 1 as u64;
    let mut v12611: u32 = v12610 & 1700994644u32;
    let mut v12612: u32 = v12609.wrapping_add(850497322u32);
    let mut v12613: u32 = v12612.wrapping_sub(v12611);
    let mut v12614: u64 = temari_payload_read_sized::<8>(ctx, (*s).v967);
    let mut v12615: u32 = v12614 as u32;
    let mut v12616: u32 = v12615 << 1 as u64;
    let mut v12617: u32 = v12616 & 3115839778u32;
    let mut v12618: u32 = v12615.wrapping_add(1557919889u32);
    let mut v12619: u32 = v12618.wrapping_sub(v12617);
    let mut v12620: u32 = v12619 ^ 1557919889u32;
    let mut v12621: u32 = v12613 ^ 850497322u32;
    let mut v12622: u32 = v12620 | v12621;
    let mut v12623: u32 = v12622 << 1 as u64;
    let mut v12624: u32 = v12623 & 3842519236u32;
    let mut v12625: u32 = v12622.wrapping_add(1921259618u32);
    let mut v12626: u32 = v12625.wrapping_sub(v12624);
    let mut v12627: u64 = temari_payload_read_sized::<4>(ctx, (*s).v61);
    let mut v12628: u32 = v12627 as u32;
    let mut v12629: u64 = temari_payload_read_sized::<4>(ctx, (*s).v172);
    let mut v12630: u32 = v12629 as u32;
    let mut v12631: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12630 as u64
    } else {
        (v12630 as u64)
            << (24 as u64 & 31 as u64)
            | v12630 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12632: u64 = temari_payload_read_sized::<4>(ctx, (*s).v188);
    let mut v12633: u32 = v12632 as u32;
    let mut v12634: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12633 as u64
    } else {
        (v12633 as u64)
            << (8 as u64 & 31 as u64)
            | v12633 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12635: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12555 as u64
    } else {
        (v12555 as u64)
            << (16 as u64 & 31 as u64)
            | v12555 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12636: u32 = v12607 ^ 264871174u32;
    let mut v12637: u64 = v12636 as u64;
    let mut v12638: u64 = v12593.wrapping_add(v12637);
    let mut v12639: u64 = v12638 << 2 as u64;
    let mut v12640: u64 = v12585
        .wrapping_add(5609060712139684268 as u64);
    let mut v12641: u64 = v12640.wrapping_add(v12639);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12641);
    let mut v12643: u64 = temari_payload_read_sized::<4>(ctx, v12641);
    let mut v12644: u32 = v12643 as u32;
    let mut v12645: u32 = v12635 ^ v12628;
    let mut v12646: u32 = v12645 ^ v12631;
    let mut v12647: u32 = v12646 ^ v12634;
    let mut v12648: u32 = v12647 ^ v12644;
    let mut v12649: u32 = v12648 ^ v12626;
    let mut v12650: u32 = v12649 ^ v12351;
    let mut v12651: u64 = v12650 as u64;
    let mut v12652: u64 = temari_payload_read_sized::<4>(ctx, (*s).v198);
    let mut v12653: u64 = v12652 >> 8 as u64;
    let mut v12654: u64 = v12653 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v967, v12654);
    let mut v12656: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12540 as u64
    } else {
        (v12540 as u64)
            << (8 as u64 & 31 as u64)
            | v12540 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    temari_payload_write_sized::<4>(ctx, (*s).v28, v12651);
    let mut v12658: u32 = v12650 & 255u32;
    let mut v12659: u64 = v12658 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v188, v12659);
    let mut v12661: u32 = (v12650 as u64 >> 8 as u64)
        as u32;
    let mut v12662: u32 = v12661 & 255u32;
    let mut v12663: u64 = v12662 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v140, v12663);
    let mut v12665: u32 = v12567 as u32;
    let mut v12666: u32 = v12665 << 2 as u64;
    let mut v12667: u32 = v12666 & 199047780u32;
    let mut v12668: u32 = v12665 << 1 as u64;
    let mut v12669: u32 = v12668.wrapping_add(99523891u32);
    let mut v12670: u32 = v12669.wrapping_sub(v12667);
    let mut v12671: u32 = v12670 & 4294966784u32;
    let mut v12672: u32 = v12671 ^ 981526528u32;
    let mut v12673: u32 = v12672 << 1 as u64;
    let mut v12674: u32 = v12673 & 763225088u32;
    let mut v12675: u32 = v12672.wrapping_add(381613035u32);
    let mut v12676: u32 = v12675.wrapping_sub(v12674);
    let mut v12677: u32 = v12676 ^ 116716523u32;
    let mut v12678: u32 = v12677 << 1 as u64;
    let mut v12679: u32 = v12678 & 1604545536u32;
    let mut v12680: u32 = v12677.wrapping_add(802273084u32);
    let mut v12681: u32 = v12680.wrapping_sub(v12679);
    let mut v12682: u32 = (v12665 as u64 >> 31 as u64)
        as u32;
    let mut v12683: u64 = v12567 << 32 as u64;
    let mut v12684: u64 = (v12683 as i64 >> 63 as u64)
        as u64;
    let mut v12685: u32 = v12684 as u32;
    let mut v12686: u32 = v12685 & 4294967294u32;
    let mut v12687: u32 = v12682.wrapping_add(18005659u32);
    let mut v12688: u32 = v12687.wrapping_add(v12686);
    let mut v12689: u32 = v12666 & 100u32;
    let mut v12690: u32 = v12668.wrapping_add(306u32);
    let mut v12691: u32 = v12690.wrapping_sub(v12689);
    let mut v12692: u32 = v12691 & 510u32;
    let mut v12693: u32 = v12692 ^ 484u32;
    let mut v12694: u32 = v12693 << 1 as u64;
    let mut v12695: u32 = v12694 & 548u32;
    let mut v12696: u32 = v12693.wrapping_add(231702290u32);
    let mut v12697: u32 = v12696.wrapping_sub(v12695);
    let mut v12698: u32 = v12697 ^ 30302018u32;
    let mut v12699: u32 = v12698 << 1 as u64;
    let mut v12700: u32 = v12699 & 134381676u32;
    let mut v12701: u32 = v12698.wrapping_add(668024887u32);
    let mut v12702: u32 = v12701.wrapping_sub(v12700);
    let mut v12703: u32 = v12688 ^ 18005659u32;
    let mut v12704: u32 = v12681 ^ 16106300u32;
    let mut v12705: u32 = v12704 | v12703;
    let mut v12706: u32 = v12705 << 1 as u64;
    let mut v12707: u32 = v12706 & 4282949522u32;
    let mut v12708: u32 = v12705.wrapping_add(2141474761u32);
    let mut v12709: u32 = v12708.wrapping_sub(v12707);
    let mut v12710: u32 = v12709 ^ 2141474761u32;
    let mut v12711: u32 = v12702 ^ 735076529u32;
    let mut v12712: u32 = v12710 | v12711;
    let mut v12713: u32 = v12712 << 1 as u64;
    let mut v12714: u32 = v12713 & 1584665558u32;
    let mut v12715: u32 = v12712.wrapping_add(792332779u32);
    let mut v12716: u32 = v12715.wrapping_sub(v12714);
    let mut v12717: u64 = v12637
        ^ (2460415242763528192 as u64);
    let mut v12718: u32 = v12636 << 1 as u64;
    let mut v12719: u32 = v12718 & 1044328446u32;
    let mut v12720: u64 = v12719 as u64;
    let mut v12721: u32 = v12652 as u32;
    let mut v12722: u32 = (v12721 as u64 >> 24 as u64)
        as u32;
    let mut v12723: u32 = v12722 ^ 104u32;
    let mut v12724: u64 = v12723 as u64;
    let mut v12725: u64 = v12717.wrapping_add(v12724);
    let mut v12726: u64 = v12725.wrapping_sub(v12720);
    let mut v12727: u64 = v12726 << 2 as u64;
    let mut v12728: u64 = v12641
        .wrapping_add(8605083102655438848 as u64);
    let mut v12729: u64 = v12728.wrapping_add(v12727);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12729);
    let mut v12731: u64 = temari_payload_read_sized::<4>(ctx, v12729);
    let mut v12732: u32 = v12731 as u32;
    let mut v12733: u64 = v12724
        ^ (725784465507618821 as u64);
    let mut v12734: u32 = v12723 << 1 as u64;
    let mut v12735: u32 = v12734 & 500u32;
    let mut v12736: u64 = v12735 as u64;
    let mut v12737: u64 = v12733.wrapping_sub(v12736);
    let mut v12738: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2254);
    let mut v12739: u32 = v12738 as u32;
    let mut v12740: u32 = v12739 ^ 223u32;
    let mut v12741: u32 = v12740 << 1 as u64;
    let mut v12742: u32 = v12741 & 330u32;
    let mut v12743: u32 = v12740.wrapping_add(1273980581u32);
    let mut v12744: u32 = v12743.wrapping_sub(v12742);
    let mut v12745: u32 = v12744 ^ 27522692u32;
    let mut v12746: u32 = v12745 << 1 as u64;
    let mut v12747: u32 = v12746 & 2493064588u32;
    let mut v12748: u32 = v12745.wrapping_add(1258264262u32);
    let mut v12749: u32 = v12748.wrapping_sub(v12747);
    let mut v12750: u32 = v12749 ^ 11732686u32;
    let mut v12751: u64 = v12750 as u64;
    let mut v12752: u64 = v12737.wrapping_add(v12751);
    let mut v12753: u64 = v12752 << 2 as u64;
    let mut v12754: u64 = v12729
        .wrapping_add(15543606211679076332 as u64);
    let mut v12755: u64 = v12754.wrapping_add(v12753);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12755);
    let mut v12757: u64 = temari_payload_read_sized::<4>(ctx, v12755);
    let mut v12758: u32 = v12757 as u32;
    let mut v12759: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12758 as u64
    } else {
        (v12758 as u64)
            << (16 as u64 & 31 as u64)
            | v12758 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12760: u32 = v12716 ^ 3014764319u32;
    let mut v12761: u32 = (if 23 as u64
        & 31 as u64 == 0 as u64
    {
        v12760 as u64
    } else {
        (v12760 as u64)
            << (23 as u64 & 31 as u64)
            | v12760 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        23 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12762: u64 = v12418 ^ v12426;
    let mut v12763: u64 = v12762 ^ v12350;
    let mut v12764: u32 = v12763 as u32;
    let mut v12765: u32 = v12417 ^ v12764;
    let mut v12766: u32 = v12765 ^ v12656;
    let mut v12767: u32 = v12766 ^ v12759;
    let mut v12768: u32 = v12767 ^ v12761;
    let mut v12769: u32 = v12768 & 255u32;
    let mut v12770: u64 = v12769 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v172, v12770);
    let mut v12772: u32 = (v12768 as u64 >> 8 as u64)
        as u32;
    let mut v12773: u32 = v12772 & 255u32;
    let mut v12774: u64 = v12773 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v61, v12774);
    let mut v12776: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3251);
    let mut v12777: u32 = v12776 as u32;
    let mut v12778: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12777 as u64
    } else {
        (v12777 as u64)
            << (8 as u64 & 31 as u64)
            | v12777 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12779: u64 = temari_payload_read_sized::<8>(ctx, (*s).v967);
    let mut v12780: u32 = v12779 as u32;
    let mut v12781: u32 = v12780 ^ 87u32;
    let mut v12782: u32 = v12781 << 1 as u64;
    let mut v12783: u32 = v12782 & 4294967244u32;
    let mut v12784: u32 = v12781.wrapping_add(2022u32);
    let mut v12785: u32 = v12784.wrapping_sub(v12783);
    let mut v12786: u64 = temari_payload_read_sized::<4>(ctx, (*s).v26);
    let mut v12787: u32 = v12786 as u32;
    let mut v12788: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12787 as u64
    } else {
        (v12787 as u64)
            << (16 as u64 & 31 as u64)
            | v12787 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12789: u64 = v12751
        ^ (295012303459631136 as u64);
    let mut v12790: u32 = v12750 << 1 as u64;
    let mut v12791: u32 = v12790 & 4292247486u32;
    let mut v12792: u64 = v12791 as u64;
    let mut v12793: u64 = v12789.wrapping_sub(v12792);
    let mut v12794: u32 = v12785 ^ 902u32;
    let mut v12795: u32 = v12794 << 1 as u64;
    let mut v12796: u32 = v12795 & 1858856894u32;
    let mut v12797: u32 = v12794.wrapping_add(929428447u32);
    let mut v12798: u32 = v12797.wrapping_sub(v12796);
    let mut v12799: u32 = v12798 ^ 929429318u32;
    let mut v12800: u64 = v12799 as u64;
    let mut v12801: u64 = v12793.wrapping_add(v12800);
    let mut v12802: u64 = v12801 << 2 as u64;
    let mut v12803: u64 = v12755
        .wrapping_add(17266694859871027072 as u64);
    let mut v12804: u64 = v12803.wrapping_add(v12802);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12804);
    let mut v12806: u64 = temari_payload_read_sized::<4>(ctx, v12804);
    let mut v12807: u32 = v12806 as u32;
    let mut v12808: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12807 as u64
    } else {
        (v12807 as u64)
            << (24 as u64 & 31 as u64)
            | v12807 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12809: u64 = v12365 ^ v12350;
    let mut v12810: u32 = v12809 as u32;
    let mut v12811: u32 = v12358 ^ v12810;
    let mut v12812: u32 = v12811 ^ v12374;
    let mut v12813: u32 = v12812 ^ v12364;
    let mut v12814: u32 = v12813 ^ v12778;
    let mut v12815: u32 = v12814 ^ v12788;
    (*s).v12816 = v12815 ^ v12808;
    let mut v12817: u32 = ((*s).v12816 as u64 >> 8 as u64)
        as u32;
    let mut v12818: u32 = v12817 & 255u32;
    let mut v12819: u32 = v12818 ^ 131u32;
    let mut v12820: u32 = v12819 << 1 as u64;
    let mut v12821: u32 = v12820 & 214u32;
    let mut v12822: u32 = v12819.wrapping_add(833609835u32);
    let mut v12823: u32 = v12822.wrapping_sub(v12821);
    let mut v12824: u64 = temari_payload_read_sized::<8>(ctx, (*s).v140);
    let mut v12825: u32 = v12824 as u32;
    let mut v12826: u32 = v12825 ^ 62u32;
    let mut v12827: u32 = v12826 << 1 as u64;
    let mut v12828: u32 = v12827 & 194u32;
    let mut v12829: u32 = v12826.wrapping_add(14466913u32);
    (*s).v12830 = v12829.wrapping_sub(v12828);
    let mut v12831: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3567);
    let mut v12832: u32 = v12831 as u32;
    let mut v12833: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v12832 as u64
    } else {
        (v12832 as u64)
            << (24 as u64 & 31 as u64)
            | v12832 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12834: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v12732 as u64
    } else {
        (v12732 as u64)
            << (8 as u64 & 31 as u64)
            | v12732 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12835: u64 = temari_payload_read_sized::<8>(ctx, (*s).v180);
    let mut v12836: u32 = v12835 as u32;
    let mut v12837: u32 = v12836 ^ 203u32;
    let mut v12838: u32 = v12837 << 1 as u64;
    let mut v12839: u32 = v12838 & 4u32;
    let mut v12840: u32 = v12837.wrapping_add(254139394u32);
    let mut v12841: u32 = v12840.wrapping_sub(v12839);
    let mut v12842: u32 = v12841 ^ 86219818u32;
    let mut v12843: u32 = v12842 << 1 as u64;
    let mut v12844: u32 = v12843 & 787484u32;
    let mut v12845: u32 = v12842.wrapping_add(293016078u32);
    let mut v12846: u32 = v12845.wrapping_sub(v12844);
    let mut v12847: u64 = v12800
        ^ (234200750707180552 as u64);
    let mut v12848: u32 = v12799 << 1 as u64;
    let mut v12849: u32 = v12848 & 4025481198u32;
    let mut v12850: u64 = v12849 as u64;
    let mut v12851: u64 = v12847.wrapping_sub(v12850);
    let mut v12852: u32 = v12846 ^ 460411405u32;
    let mut v12853: u64 = v12852 as u64;
    let mut v12854: u64 = v12851.wrapping_add(v12853);
    let mut v12855: u64 = v12854 << 2 as u64;
    let mut v12856: u64 = v12853
        ^ (1198072563090063880 as u64);
    let mut v12857: u64 = v12853 << 1 as u64;
    let mut v12858: u64 = v12857
        & (8518630382 as u64);
    let mut v12859: u64 = v12804
        .wrapping_add(17509941070880829408 as u64);
    let mut v12860: u64 = v12859.wrapping_add(v12855);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12860);
    let mut v12862: u64 = temari_payload_read_sized::<4>(ctx, v12860);
    let mut v12863: u32 = v12862 as u32;
    let mut v12864: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v12863 as u64
    } else {
        (v12863 as u64)
            << (16 as u64 & 31 as u64)
            | v12863 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v12865: u32 = v12498 ^ v12507;
    let mut v12866: u32 = v12865 ^ v12504;
    let mut v12867: u32 = v12866 ^ v12510;
    let mut v12868: u32 = v12867 ^ v12834;
    let mut v12869: u32 = v12868 ^ v12833;
    let mut v12870: u32 = v12869 ^ v12864;
    let mut v12871: u32 = v12870 ^ v12351;
    let mut v12872: u64 = v12871 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v3251, v12872);
    let mut v12874: u32 = (v12650 as u64 >> 24 as u64)
        as u32;
    let mut v12875: u32 = v12874 ^ 99u32;
    let mut v12876: u64 = v12875 as u64;
    let mut v12877: u64 = v12856.wrapping_add(v12876);
    let mut v12878: u64 = v12877.wrapping_sub(v12858);
    let mut v12879: u64 = v12878 << 2 as u64;
    let mut v12880: u64 = v12860
        .wrapping_add(13654453821349296096 as u64);
    let mut v12881: u64 = v12880.wrapping_add(v12879);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12881);
    let mut v12883: u64 = temari_payload_read_sized::<4>(ctx, v12881);
    let mut v12884: u64 = v12883
        & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v967, v12884);
    let mut v12886: u64 = v12876
        ^ (151435746737195676 as u64);
    let mut v12887: u32 = v12875 << 1 as u64;
    let mut v12888: u32 = v12887 & 198u32;
    let mut v12889: u64 = v12888 as u64;
    let mut v12890: u64 = v12886.wrapping_sub(v12889);
    let mut v12891: u32 = (v12871 as u64 >> 24 as u64)
        as u32;
    let mut v12892: u32 = v12891 ^ 59u32;
    let mut v12893: u64 = v12892 as u64;
    let mut v12894: u64 = v12890.wrapping_add(v12893);
    let mut v12895: u64 = v12894 << 2 as u64;
    let mut v12896: u64 = v12895
        .wrapping_add(17841001086760768912 as u64);
    let mut v12897: u64 = v12896.wrapping_add(v12881);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12897);
    let mut v12899: u64 = temari_payload_read_sized::<4>(ctx, v12897);
    let mut v12900: u32 = v12899 as u32;
    let mut v12901: u32 = (v12768 as u64 >> 16 as u64)
        as u32;
    let mut v12902: u32 = v12901 & 255u32;
    let mut v12903: u32 = v12902 ^ 31u32;
    let mut v12904: u32 = v12903 << 1 as u64;
    let mut v12905: u32 = v12904 & 390u32;
    let mut v12906: u32 = v12903.wrapping_add(181768643u32);
    let mut v12907: u32 = v12906.wrapping_sub(v12905);
    let mut v12908: u32 = v12907 ^ 28742949u32;
    let mut v12909: u32 = v12908 << 1 as u64;
    let mut v12910: u32 = v12909 & 268572688u32;
    let mut v12911: u32 = v12908.wrapping_add(680602632u32);
    let mut v12912: u32 = v12911.wrapping_sub(v12910);
    let mut v12913: u64 = v12893
        ^ (73642130417189381 as u64);
    let mut v12914: u32 = v12892 << 1 as u64;
    let mut v12915: u32 = v12914 & 500u32;
    let mut v12916: u64 = v12915 as u64;
    let mut v12917: u32 = v12912 ^ 603072520u32;
    let mut v12918: u64 = v12917 as u64;
    let mut v12919: u64 = v12913.wrapping_add(v12918);
    let mut v12920: u64 = v12919.wrapping_sub(v12916);
    let mut v12921: u64 = v12920 << 2 as u64;
    let mut v12922: u64 = temari_payload_read_sized::<4>(ctx, (*s).v169);
    let mut v12923: u64 = temari_payload_read_sized::<4>(ctx, (*s).v174);
    let mut v12924: u64 = v12923 ^ v12922;
    (*s).v12925 = v12924 as u32;
    let mut v12926: u64 = v12924
        & (4294967295 as u64);
    let mut v12927: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2197);
    let mut v12928: u32 = v12927 as u32;
    let mut v12929: u32 = v12928 << 1 as u64;
    let mut v12930: u32 = v12929 & 1914483484u32;
    let mut v12931: u32 = v12928.wrapping_sub(v12930);
    let mut v12932: u32 = v12931.wrapping_add(957241742u32);
    let mut v12933: u64 = v12932 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v140, v12933);
    let mut v12935: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1827);
    let mut v12936: u32 = v12935 as u32;
    let mut v12937: u32 = v12936 << 1 as u64;
    let mut v12938: u32 = v12937 & 3959943928u32;
    let mut v12939: u32 = v12936.wrapping_add(1979971964u32);
    let mut v12940: u32 = v12939.wrapping_sub(v12938);
    let mut v12941: u64 = temari_payload_read_sized::<4>(ctx, (*s).v66);
    let mut v12942: u64 = v12921
        .wrapping_add(18152175552040794092 as u64);
    let mut v12943: u64 = v12942.wrapping_add(v12897);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12943);
    let mut v12945: u64 = temari_payload_read_sized::<4>(ctx, v12943);
    let mut v12946: u32 = v12945 as u32;
    let mut v12947: u64 = v12941 ^ v12924;
    let mut v12948: u32 = v12947 as u32;
    let mut v12949: u32 = v12940 ^ v12948;
    let mut v12950: u32 = v12949 ^ v12946;
    let mut v12951: u32 = v12950 ^ v12932;
    let mut v12952: u64 = v12951 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v2547, v12952);
    let mut v12954: u64 = v12918
        ^ (1175034965701780499 as u64);
    let mut v12955: u64 = v12918 << 1 as u64;
    let mut v12956: u64 = v12955
        & (1029519320 as u64);
    let mut v12957: u64 = v12954.wrapping_sub(v12956);
    let mut v12958: u64 = v12957 << 2 as u64;
    let mut v12959: u64 = v12958
        .wrapping_add(13746604210902429620 as u64);
    let mut v12960: u64 = v12959.wrapping_add(v12943);
    let mut v12961: u64 = temari_payload_read_sized::<1>(ctx, (*s).v3251);
    let mut v12962: u32 = v12961 as u32;
    let mut v12963: u32 = v12962 & 255u32;
    let mut v12964: u32 = v12963 ^ 60u32;
    let mut v12965: u32 = v12964 << 1 as u64;
    let mut v12966: u32 = v12965 & 284u32;
    let mut v12967: u32 = v12964.wrapping_add(3781594766u32);
    let mut v12968: u32 = v12967.wrapping_sub(v12966);
    let mut v12969: u32 = v12968 ^ 1162260110u32;
    let mut v12970: u32 = v12969 << 1 as u64;
    let mut v12971: u32 = v12970 & 138412336u32;
    let mut v12972: u32 = v12969.wrapping_add(385670296u32);
    let mut v12973: u32 = v12972.wrapping_sub(v12971);
    let mut v12974: u32 = (v12768 as u64 >> 24 as u64)
        as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12960);
    let mut v12976: u32 = (*s).v12816 << 2 as u64;
    let mut v12977: u32 = v12976 & 1020u32;
    let mut v12978: u32 = v12977 ^ 364u32;
    let mut v12979: u64 = v12978 as u64;
    let mut v12980: u64 = v12960.wrapping_add(v12979);
    let mut v12981: u64 = temari_payload_read_sized::<4>(ctx, v12980);
    let mut v12982: u32 = v12981 as u32;
    let mut v12983: u32 = v12974 ^ 53u32;
    let mut v12984: u64 = v12983 as u64;
    let mut v12985: u64 = v12984 << 2 as u64;
    let mut v12986: u64 = v12960.wrapping_add(v12985);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12986);
    let mut v12988: u64 = temari_payload_read_sized::<4>(ctx, v12986);
    let mut v12989: u32 = v12988 as u32;
    let mut v12990: u32 = v12973 ^ 3000826904u32;
    let mut v12991: u64 = v12990 as u64;
    let mut v12992: u64 = v12991.wrapping_add(v12984);
    let mut v12993: u64 = v12992 << 2 as u64;
    let mut v12994: u64 = v12960.wrapping_sub(v12985);
    let mut v12995: u64 = v12994.wrapping_add(v12993);
    let mut v12996: u64 = v12991
        ^ (2774217962142458116 as u64);
    let mut v12997: u32 = v12990 << 1 as u64;
    let mut v12998: u32 = v12997 & 2046508534u32;
    let mut v12999: u64 = v12998 as u64;
    let mut v13000: u64 = v12996.wrapping_sub(v12999);
    let mut v13001: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3251);
    let mut v13002: u32 = v13001 as u32;
    let mut v13003: u32 = (v13002 as u64 >> 16 as u64)
        as u32;
    let mut v13004: u32 = v13003 & 255u32;
    let mut v13005: u32 = v13004 ^ 79u32;
    let mut v13006: u32 = v13005 << 1 as u64;
    let mut v13007: u32 = v13006 & 274u32;
    let mut v13008: u32 = v13005.wrapping_add(3699593u32);
    let mut v13009: u32 = v13008.wrapping_sub(v13007);
    let mut v13010: u32 = v13009 ^ 1856489u32;
    let mut v13011: u32 = v13010 << 1 as u64;
    let mut v13012: u32 = v13011 & 534172u32;
    let mut v13013: u32 = v13010.wrapping_add(1226183502u32);
    let mut v13014: u32 = v13013.wrapping_sub(v13012);
    let mut v13015: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2619);
    let mut v13016: u32 = v13015 as u32;
    let mut v13017: u32 = v13016 << 1 as u64;
    let mut v13018: u32 = v13017 & 2320384626u32;
    let mut v13019: u32 = v13016.wrapping_sub(v13018);
    let mut v13020: u32 = v13019.wrapping_add(1160192313u32);
    let mut v13021: u64 = v13020 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v66, v13021);
    let mut v13023: u64 = temari_payload_read_sized::<8>(ctx, (*s).v30);
    let mut v13024: u64 = v13023
        ^ (1710734815 as u64);
    let mut v13025: u64 = v13023 << 1 as u64;
    let mut v13026: u64 = v13025
        & (3421469630 as u64);
    let mut v13027: u64 = v13026.wrapping_add(v13024);
    let mut v13028: u32 = v13027 as u32;
    let mut v13029: u32 = v13020 ^ 1160192313u32;
    let mut v13030: u32 = v13028.wrapping_add(2584232481u32);
    let mut v13031: u32 = v13030.wrapping_add(v13029);
    let mut v13032: u32 = v13031 << 1 as u64;
    let mut v13033: u32 = v13032 & 1040036156u32;
    let mut v13034: u32 = v13031.wrapping_add(520018078u32);
    (*s).v13035 = v13034.wrapping_sub(v13033);
    let mut v13036: u64 = temari_payload_read_sized::<4>(ctx, (*s).v38);
    (*s).v13037 = v13036 as u32;
    (*s).v13038 = (if 16 as u64 & 31 as u64
        == 0 as u64
    {
        v12982 as u64
    } else {
        (v12982 as u64)
            << (16 as u64 & 31 as u64)
            | v12982 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v13039 = (if 8 as u64 & 31 as u64
        == 0 as u64
    {
        v12989 as u64
    } else {
        (v12989 as u64)
            << (8 as u64 & 31 as u64)
            | v12989 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v12995);
    let mut v13041: u64 = temari_payload_read_sized::<4>(ctx, v12995);
    (*s).v13042 = v13041 as u32;
    let mut v13043: u32 = v13014 ^ 1228026698u32;
    let mut v13044: u64 = v13043 as u64;
    let mut v13045: u64 = v13000.wrapping_add(v13044);
    let mut v13046: u64 = v13045 << 2 as u64;
    let mut v13047: u64 = v12995
        .wrapping_add(7349872225139719152 as u64);
    let mut v13048: u64 = v13047.wrapping_add(v13046);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, v13048);
    let mut v13050: u64 = temari_payload_read_sized::<4>(ctx, v13048);
    (*s).v13051 = v13050 as u32;
    let mut v13052: u32 = v12823 ^ 430785633u32;
    let mut v13053: u32 = v13052 << 1 as u64;
    let mut v13054: u32 = v13053 & 84362u32;
    let mut v13055: u32 = v13052.wrapping_add(399615173u32);
    let mut v13056: u32 = v13055.wrapping_sub(v13054);
    let mut v13057: u64 = v13044
        ^ (189386256789053604 as u64);
    let mut v13058: u64 = v13044 << 1 as u64;
    let mut v13059: u64 = v13058
        & (1568587446 as u64);
    let mut v13060: u32 = v13056 ^ 1070792837u32;
    let mut v13061: u64 = v13060 as u64;
    let mut v13062: u64 = v13057.wrapping_add(v13061);
    let mut v13063: u64 = v13062.wrapping_sub(v13059);
    let mut v13064: u64 = v13063 << 2 as u64;
    let mut v13065: u64 = v13048
        .wrapping_add(17689199046553337200 as u64);
    (*s).v13066 = v13065.wrapping_add(v13064);
    temari_payload_write_sized::<8>(ctx, (*s).v5996, (*s).v13066);
    let mut v13068: u64 = temari_payload_read_sized::<4>(ctx, (*s).v13066);
    (*s).v13069 = v13068 as u32;
    let mut v13070: u64 = temari_payload_read_sized::<4>(ctx, (*s).v28);
    let mut v13071: u32 = v13070 as u32;
    let mut v13072: u32 = (v13071 as u64 >> 16 as u64)
        as u32;
    let mut v13073: u32 = v13072 & 255u32;
    let mut v13074: u32 = v13073 ^ 133u32;
    let mut v13075: u32 = v13074 << 1 as u64;
    let mut v13076: u32 = v13075 & 178u32;
    let mut v13077: u32 = v13074.wrapping_add(351873113u32);
    let mut v13078: u32 = v13077.wrapping_sub(v13076);
    let mut v13079: u32 = v13078 ^ 1701390440u32;
    let mut v13080: u32 = v13079 << 1 as u64;
    let mut v13081: u32 = v13080 & 2147484672u32;
    let mut v13082: u32 = v13079.wrapping_add(1281454592u32);
    let mut v13083: u32 = v13082.wrapping_sub(v13081);
    let mut v13084: u64 = v13061
        ^ (2333304472295711340 as u64);
    let mut v13085: u64 = v13061 << 1 as u64;
    let mut v13086: u64 = v13085
        & (3220683558 as u64);
    let mut v13087: u64 = v13084.wrapping_sub(v13086);
    let mut v13088: u32 = v13083 ^ 1039233546u32;
    (*s).v13089 = v13088 as u64;
    let mut v13090: u64 = v13087.wrapping_add((*s).v13089);
    (*s).v13091 = v13090 << 2 as u64;
    let mut v13092: u64 = temari_payload_read_sized::<8>(ctx, (*s).v182);
    let mut v13093: u64 = v13092 << 1 as u64;
    let mut v13094: u64 = v13093
        & (1148588008 as u64);
    let mut v13095: u64 = v13092
        .wrapping_add(574294004 as u64);
    let mut v13096: u64 = v13095.wrapping_sub(v13094);
    let mut v13097: u64 = temari_payload_read_sized::<8>(ctx, (*s).v32);
    let mut v13098: u64 = v13097 << 1 as u64;
    let mut v13099: u64 = v13098
        & (1382352474 as u64);
    let mut v13100: u64 = v13097
        .wrapping_add(691176237 as u64);
    let mut v13101: u64 = v13100.wrapping_sub(v13099);
    let mut v13102: u64 = v13101
        ^ (691176237 as u64);
    let mut v13103: u64 = v13096
        ^ (574294004 as u64);
    let mut v13104: u64 = v13102 | v13103;
    let mut v13105: u64 = v13104 << 1 as u64;
    let mut v13106: u64 = v13105
        & (1899194828 as u64);
    let mut v13107: u64 = v13104.wrapping_sub(v13106);
    let mut v13108: u32 = v13107 as u32;
    (*s).v13109 = v13108.wrapping_add(949597414u32);
    temari_payload_write_sized::<4>(ctx, (*s).v169, v12926);
    let mut v13111: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2018);
    (*s).v13112 = v13111 as u32;
    (*s).v13113 = (if 8 as u64 & 31 as u64
        == 0 as u64
    {
        v12900 as u64
    } else {
        (v12900 as u64)
            << (8 as u64 & 31 as u64)
            | v12900 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    return 9 as u32;
}

